//! One story at a time: work out in memory what its files must look like, then write all of it or
//! nothing. A story that fails keeps the files it has and does not stop the others.

use super::pages::{
    BrokenPage, DiskPage, Imported, Move, Record, content_hash, page_rel, write_file,
};
use super::*;

/// One language of a story: from the feed or the export, from the page on disk, or both.
pub struct Half<'a> {
    pub id: String,
    pub lang: Lang,
    pub title: String,
    pub url_slug: String,
    pub published: DateTime<Utc>,
    pub item: Option<&'a Item>,
    pub page: Option<&'a DiskPage>,
}

impl<'a> Half<'a> {
    pub fn new(lang: Lang, item: Option<&'a Item>, page: Option<&'a DiskPage>) -> Option<Self> {
        let (id, title, url_slug, published) = match (item, page) {
            (Some(i), _) => (
                i.post_id.clone(),
                i.title.clone(),
                i.url_slug.clone(),
                i.published,
            ),
            (None, Some(p)) => {
                let id = p.fm.extra.post_id.clone();
                (
                    id.clone(),
                    p.fm.title.clone(),
                    url_slug(&p.fm.extra.medium_url, &id).unwrap_or_default(),
                    p.fm.date.to_string().parse().ok()?,
                )
            }
            _ => return None,
        };
        Some(Self {
            id,
            lang,
            title,
            url_slug,
            published,
            item,
            page,
        })
    }
}

pub struct Story<'a> {
    pub sid: String,
    pub en: Option<Half<'a>>,
    pub th: Option<Half<'a>>,
}

impl<'a> Story<'a> {
    /// Thai first, as the pages are written.
    pub fn halves(&self) -> impl Iterator<Item = &Half<'a>> {
        self.th.iter().chain(self.en.iter())
    }

    /// The half that names the story: English when there is one.
    pub fn main(&self) -> &Half<'a> {
        self.en
            .as_ref()
            .or(self.th.as_ref())
            .expect("a story has a half")
    }

    pub fn is_pair(&self) -> bool {
        self.en.is_some() && self.th.is_some()
    }
}

pub struct Ctx<'a> {
    pub root: &'a Path,
    pub force: bool,
    pub cache: Option<&'a Path>,
    pub agent: ureq::Agent,
    pub segmenter: icu_segmenter::WordSegmenterBorrowed<'static>,
    pub pages: &'a [DiskPage],
    pub imported: &'a Imported,
    pub layers: &'a Layers,
    /// slug -> tags, for posts without tags on Medium
    pub tags: &'a BTreeMap<String, Vec<String>>,
}

pub struct SummaryRow {
    pub sid: String,
    pub lang: &'static str,
    pub title: String,
    pub images: usize,
    pub words: u32,
    pub minutes: u32,
    pub source: &'static str,
}

#[derive(Default)]
pub struct Plan {
    /// path -> content, only files that change
    pub writes: BTreeMap<String, String>,
    pub images: BTreeMap<String, Vec<u8>>,
    /// pages that leave their old path (another story may write there)
    pub removes: Vec<String>,
    pub moves: Vec<Move>,
    /// path -> what the importer knows about the page now (None: it was not written by the importer)
    pub records: Vec<(String, Option<Record>)>,
    pub unchanged: Vec<String>,
    pub notes: Vec<String>,
    pub problems: Vec<Problem>,
    pub edits_seen: HashSet<usize>,
    /// pictures on the pages of this story
    pub image_ids: Vec<String>,
    pub summary: Vec<SummaryRow>,
    pub pixels: usize,
    pub refs: usize,
    pub downloaded: usize,
    pub reused: usize,
    pub translations: usize,
}

/// A page being worked on.
#[derive(Clone)]
struct Draft {
    fm: FrontMatter,
    body: String,
    text: String,
}

impl Draft {
    fn new(fm: FrontMatter, body: String) -> Res<Self> {
        let text = render_page(&fm, &body)?;
        Ok(Self { fm, body, text })
    }
}

/// A new alt text does not make a translation outdated.
fn without_alts(body: &str) -> String {
    let mut parts = body.split(" alt=\"");
    let mut out = parts.next().unwrap_or("").to_string();
    for p in parts {
        out.push_str(p.split_once('"').map_or("", |x| x.1));
    }
    out
}

pub fn updated(fm: &FrontMatter) -> Option<DateTime<Utc>> {
    fm.updated
        .as_ref()
        .unwrap_or(&fm.date)
        .to_string()
        .parse()
        .ok()
}

/// The page on disk with the address and twin it must have now. A page that needs no change keeps
/// its bytes.
fn readdress(p: &DiskPage, sid: &str, slug: &str, twin: &(String, String)) -> Res<Draft> {
    let mut fm = p.fm.clone();
    fm.slug = slug.to_string();
    fm.extra.story_id = sid.to_string();
    fm.extra.twin_slug = twin.0.clone();
    fm.extra.twin_post_id = twin.1.clone();
    let same = fm.slug == p.fm.slug
        && fm.extra.story_id == p.fm.extra.story_id
        && fm.extra.twin_slug == p.fm.extra.twin_slug
        && fm.extra.twin_post_id == p.fm.extra.twin_post_id;
    if same {
        return Ok(Draft {
            fm,
            body: p.body.clone(),
            text: p.raw.clone(),
        });
    }
    Draft::new(fm, p.body.clone())
}

impl Ctx<'_> {
    /// The hand translation that belongs to this Thai page.
    fn translation_of(&self, th: &Half) -> Option<&DiskPage> {
        let slug = &th.page?.slug;
        self.pages.iter().find(|p| {
            p.translated
                && p.slug == *slug
                && p.fm.extra.translation_source_post_id.as_deref() == Some(th.id.as_str())
        })
    }

    pub fn plan(&self, story: &Story, slug: &str) -> Result<Plan, Problem> {
        let fail = |e: Box<dyn std::error::Error>| Problem::new(&story.sid, "story", e.to_string());
        let mut plan = Plan::default();
        let translation = story.th.as_ref().and_then(|t| self.translation_of(t));

        for half in story.halves() {
            let other = match half.lang {
                Lang::Th => story.en.as_ref(),
                Lang::En => story.th.as_ref(),
            };
            let twin = match other {
                Some(o) => (slug.to_string(), o.id.clone()),
                None if translation.is_some() => {
                    (slug.to_string(), translation::TWIN_SENTINEL.to_string())
                }
                None => (String::new(), String::new()),
            };
            let new_text = self
                .plan_page(story, half, slug, &twin, &mut plan)
                .map_err(|e| match e.downcast::<Problem>() {
                    Ok(p) => *p,
                    Err(e) => fail(e),
                })?;
            if let Some(p) = half.page
                && translation.is_some()
                && half.lang == Lang::Th
                && without_alts(&new_text.body) != without_alts(&p.body)
                && story.en.is_none()
            {
                plan.notes.push(format!(
                    "check the hand translation {}: its Thai original changed",
                    page_rel(slug, Lang::En)
                ));
            }
        }

        if let (Some(tr), Some(th)) = (translation, &story.th) {
            if let Some(en) = &story.en {
                // a real Medium EN twin replaces the hand translation
                println!(
                    "translation: replacing hand translation {} with the Medium EN twin {}",
                    tr.rel(),
                    en.id
                );
                if tr.slug != slug {
                    plan.removes.push(tr.rel());
                    plan.moves
                        .push((Lang::En, tr.slug.clone(), slug.into(), en.title.clone()));
                }
            } else {
                plan.translations += 1;
                self.plan_translation(story, th, tr, slug, &mut plan)
                    .map_err(fail)?;
            }
        }
        Ok(plan)
    }

    /// A hand translation follows its Thai page and gets missing alt texts; nothing else changes.
    fn plan_translation(
        &self,
        story: &Story,
        th: &Half,
        tr: &DiskPage,
        slug: &str,
        plan: &mut Plan,
    ) -> Res<()> {
        let mut d = readdress(tr, &story.sid, slug, &(slug.to_string(), th.id.clone()))?;
        self.layer_tags(&mut d)?;
        self.layer_alts(&mut d, Lang::En, true)?;
        let rel = page_rel(slug, Lang::En);
        if tr.slug != slug {
            plan.removes.push(tr.rel());
            plan.moves
                .push((Lang::En, tr.slug.clone(), slug.into(), tr.fm.title.clone()));
        }
        if d.text != tr.raw || tr.slug != slug {
            plan.writes.insert(rel, d.text);
        }
        for (i, e) in self.layers.edits.iter().enumerate() {
            if e.id == th.id && e.lang == "en" {
                plan.edits_seen.insert(i);
                plan.notes.push(format!(
                    "edits.toml: {} en is a hand translation; correct {} itself",
                    e.id,
                    page_rel(slug, Lang::En)
                ));
            }
        }
        Ok(())
    }

    /// One tag per topic (`alias` in source/tags.toml).
    fn layer_tags(&self, d: &mut Draft) -> Res<()> {
        let tags = self.layers.tags.canonical(&d.fm.taxonomies.tags);
        if tags != d.fm.taxonomies.tags {
            d.fm.taxonomies.tags = tags;
            d.text = render_page(&d.fm, &d.body)?;
        }
        Ok(())
    }

    fn layer_alts(&self, d: &mut Draft, lang: Lang, from_disk: bool) -> Res<()> {
        let before = (
            d.body.clone(),
            d.fm.extra.images.clone(),
            d.fm.extra.cover_alt.clone(),
        );
        let ours: &[&AltTexts] = if from_disk {
            &[&self.imported.alts]
        } else {
            &[]
        };
        self.layers.fill_alts(&mut d.fm, &mut d.body, lang, ours)?;
        if before
            != (
                d.body.clone(),
                d.fm.extra.images.clone(),
                d.fm.extra.cover_alt.clone(),
            )
        {
            d.text = render_page(&d.fm, &d.body)?;
        }
        Ok(())
    }

    /// Put the hand corrections of source/edits.toml and source/alts.toml on a page.
    fn layer(&self, d: &mut Draft, half: &Half, from_disk: bool, plan: &mut Plan) -> Res<()> {
        self.layer_tags(d)?;
        for (i, outcome) in self
            .layers
            .apply_edits(&mut d.fm, &mut d.body, &half.id, half.lang)?
        {
            plan.edits_seen.insert(i);
            let e = &self.layers.edits[i];
            let short: String = e.find.chars().take(60).collect();
            let what = format!("edits.toml: {} {} \"{short}\"", e.id, e.lang);
            match outcome {
                Outcome::Applied => d.text = render_page(&d.fm, &d.body)?,
                // on a page kept from disk this is the edit made earlier
                Outcome::Present if from_disk => {}
                Outcome::Present => plan.notes.push(format!(
                    "{what}: already right on Medium, the entry can be removed"
                )),
                Outcome::Missing if from_disk && e.replace.is_empty() => {}
                Outcome::Missing => plan
                    .notes
                    .push(format!("{what}: text not found, not applied")),
            }
        }
        self.layer_alts(d, half.lang, from_disk)
    }

    /// Decide what one page must contain. Returns the draft that will be on disk.
    fn plan_page(
        &self,
        story: &Story,
        half: &Half,
        slug: &str,
        twin: &(String, String),
        plan: &mut Plan,
    ) -> Res<Draft> {
        let rel = page_rel(slug, half.lang);
        let old_rel = half.page.map(|p| p.rel());
        let record = old_rel.as_deref().and_then(|r| self.imported.get(r));
        let base = half
            .page
            .map(|p| readdress(p, &story.sid, slug, twin))
            .transpose()?;
        // changed by hand since the importer wrote it (unknown without a record)
        let by_hand = match (half.page, &record) {
            (Some(p), Some(r)) => r.page != content_hash(&p.raw),
            _ => false,
        };

        let mut source_name = "page";
        let mut new_record = record.clone();
        let mut chosen: Option<Draft> = None;
        let mut newer = false;

        if let Some(it) = half.item {
            source_name = it.source;
            let source = content_hash(&format!("{}\n{:?}\n{}", it.title, it.subtitle, it.html));
            newer = it.source != "export"
                && base.as_ref().is_some_and(|b| {
                    updated(&b.fm).is_some_and(|old| it.updated.unwrap_or(it.published) > old)
                });
            let known_source = record.as_ref().and_then(|r| r.source.as_ref());
            // The feed lists only the newest posts and the export is older than the feed: a source
            // that is neither newer nor the one the page came from has nothing to add.
            let stale = !self.force && !newer && known_source.is_some_and(|s| *s != source);
            if base.is_none() || !stale {
                let mut plain = self.render_item(story, half, it, slug, twin, plan)?;
                if let Some(b) = &base {
                    if it.source == "export" && b.fm.updated.is_some() {
                        // metadata only the feed has
                        plain.fm.updated = b.fm.updated;
                        plain.fm.taxonomies.tags = b.fm.taxonomies.tags.clone();
                    } else if plain.fm.taxonomies.tags.is_empty() {
                        plain.fm.taxonomies.tags = b.fm.taxonomies.tags.clone();
                    }
                    plain.text = render_page(&plain.fm, &plain.body)?;
                }
                let mut notes = Plan::default();
                let mut full = plain.clone();
                self.layer(&mut full, half, false, &mut notes)?;
                let written = |source: &String, d: &Draft| {
                    Some(Record {
                        page: content_hash(&d.text),
                        source: Some(source.clone()),
                    })
                };
                let take = match &base {
                    None => true,
                    Some(b) if b.text == full.text => true,
                    Some(_) if self.force => true,
                    // the source did not change: a correction, a tag or the importer did
                    Some(b) if b.text == plain.text => true,
                    Some(_) if by_hand => false,
                    Some(_) if newer => {
                        println!("updated on Medium: {} {}", it.post_id, it.title);
                        true
                    }
                    Some(_) => record.is_some() && known_source == Some(&source),
                };
                if take {
                    new_record = written(&source, &full);
                    plan.notes.append(&mut notes.notes);
                    plan.edits_seen.extend(notes.edits_seen);
                    chosen = Some(full);
                }
            }
        }

        let draft = match chosen {
            Some(d) => d,
            None => {
                let mut d = base.ok_or("no source and no page")?;
                self.layer(&mut d, half, true, plan)?;
                self.move_images(half, slug, &d, plan)?;
                if by_hand && newer {
                    plan.problems.push(Problem::new(
                        &half.id,
                        "medium-edit",
                        format!(
                            "{rel} was changed by hand and its story was edited on Medium since; \
                             the page was kept. Move the hand change to source/edits.toml, then \
                             delete the page's line in source/imported.json to take the Medium version"
                        ),
                    ));
                } else if by_hand || (record.is_none() && half.item.is_some()) {
                    plan.notes
                        .push(format!("kept {rel}: changed outside the importer"));
                }
                if let Some(r) = new_record.as_mut().filter(|_| !by_hand) {
                    r.page = content_hash(&d.text);
                }
                d
            }
        };

        if let (Some(p), Some(old)) = (half.page, &old_rel)
            && *old != rel
        {
            plan.removes.push(old.clone());
            plan.moves.push((
                half.lang,
                p.slug.clone(),
                slug.to_string(),
                draft.fm.title.clone(),
            ));
            plan.notes.push(format!("moved {old} to {rel}"));
        }
        if half.page.is_some_and(|p| p.raw == draft.text) && old_rel.as_ref() == Some(&rel) {
            plan.unchanged.push(rel.clone());
        } else {
            plan.writes.insert(rel.clone(), draft.text.clone());
        }
        plan.records.push((rel, new_record));
        plan.image_ids
            .extend(draft.fm.extra.images.iter().map(|i| i.id.clone()));
        plan.summary.push(SummaryRow {
            sid: story.sid.clone(),
            lang: half.lang.code(),
            title: draft.fm.title.clone(),
            images: draft.fm.extra.images.len(),
            words: draft.fm.extra.word_count,
            minutes: draft.fm.extra.reading_minutes,
            source: source_name,
        });
        Ok(draft)
    }

    /// Folders that may already have a picture of this story.
    fn image_dirs(&self, story: &Story, slug: &str) -> Vec<PathBuf> {
        let mut v = vec![slug.to_string()];
        for h in story.halves() {
            if let Some(p) = h.page
                && !v.contains(&p.slug)
            {
                v.push(p.slug.clone());
            }
        }
        v.iter()
            .map(|s| self.root.join("content/posts").join(s).join("img"))
            .collect()
    }

    /// A page kept from disk takes its pictures along when it moves.
    fn move_images(&self, half: &Half, slug: &str, d: &Draft, plan: &mut Plan) -> Res<()> {
        let Some(p) = half.page.filter(|p| p.slug != slug) else {
            return Ok(());
        };
        let posts = self.root.join("content/posts");
        for i in &d.fm.extra.images {
            if !posts.join(slug).join("img").join(&i.file).exists() {
                let from = posts.join(&p.slug).join("img").join(&i.file);
                let bytes = fs::read(&from).map_err(|e| format!("{}: {e}", from.display()))?;
                plan.images
                    .insert(format!("content/posts/{slug}/img/{}", i.file), bytes);
            }
        }
        Ok(())
    }

    /// The page as the feed or the export has it, without hand corrections.
    fn render_item(
        &self,
        story: &Story,
        half: &Half,
        it: &Item,
        slug: &str,
        twin: &(String, String),
        plan: &mut Plan,
    ) -> Res<Draft> {
        let pr = process_html(&it.html, &it.title);
        for n in &pr.notes {
            plan.notes
                .push(format!("{} \"{}\": {n}", it.post_id, it.title));
        }
        plan.pixels += it.html.matches("medium.com/_/stat").count();
        plan.refs += pr.images.len();

        let dirs = self.image_dirs(story, slug);
        let mut resolved: HashMap<String, (String, u32, u32)> = HashMap::new();
        for (i, r) in pr.images.iter().enumerate() {
            let is_cover = pr.cover_index == Some(i);
            if resolved.contains_key(&r.id) {
                continue;
            }
            let img = find_image(&self.agent, &dirs, self.cache, r, is_cover, self.force).map_err(
                |e| Problem {
                    transient: true,
                    ..Problem::new(&story.sid, "image", e.to_string())
                },
            )?;
            match img.origin {
                Origin::Downloaded => plan.downloaded += 1,
                _ => plan.reused += 1,
            }
            if let Some(bytes) = img.bytes {
                plan.images
                    .insert(format!("content/posts/{slug}/img/{}", img.file), bytes);
            }
            resolved.insert(r.id.clone(), (img.file, img.width, img.height));
        }

        let mut images: Vec<ImageMeta> = Vec::new();
        for (node, r) in pr.image_nodes.iter().zip(&pr.images) {
            let (file, w, h) = &resolved[&r.id];
            let src = format!("img/{file}");
            set_img_attrs(node, &src, &r.alt, *w, *h);
            if !images.iter().any(|i| i.id == r.id) {
                images.push(ImageMeta {
                    id: r.id.clone(),
                    file: file.clone(),
                    src,
                    width: *w,
                    height: *h,
                    alt: r.alt.clone(),
                    original_url: r.original_url.clone(),
                });
            }
        }
        let cover = pr.cover_index.map(|i| {
            let r = &pr.images[i];
            let (file, w, h) = &resolved[&r.id];
            (format!("img/{file}"), *w, *h, r.alt.clone())
        });

        let body = serialize_body(&pr.root)?;
        let text = format!(
            "{}\n{}",
            pr.deck.clone().unwrap_or_default(),
            text_of(&pr.root)
        );
        let words = count_words(&self.segmenter, &text);

        // export subtitle: used only when it is a real subtitle. Medium auto-fills it from the
        // first paragraph (often cut with an ellipsis); then it repeats the body and is dropped.
        let description = pr.deck.clone().or_else(|| {
            it.subtitle.clone().filter(|st| {
                let squash = |x: &str| x.chars().filter(|c| !c.is_whitespace()).collect::<String>();
                let core = st.trim_end_matches(['\u{2026}', '.', ' ']);
                !core.is_empty() && !squash(&text).contains(&squash(core))
            })
        });
        let fm = FrontMatter {
            title: it.title.clone(),
            description,
            date: toml_dt(&it.published)?,
            updated: it.updated.as_ref().map(toml_dt).transpose()?,
            slug: slug.to_string(),
            taxonomies: Taxonomies {
                tags: if it.tags.is_empty() {
                    self.tags.get(slug).cloned().unwrap_or_default()
                } else {
                    it.tags.clone()
                },
            },
            extra: Extra {
                medium_url: it.medium_url.clone(),
                post_id: it.post_id.clone(),
                story_id: story.sid.clone(),
                twin_slug: twin.0.clone(),
                twin_post_id: twin.1.clone(),
                reading_minutes: minutes(words, half.lang),
                word_count: words,
                cover: cover.as_ref().map(|c| c.0.clone()),
                cover_width: cover.as_ref().map(|c| c.1),
                cover_height: cover.as_ref().map(|c| c.2),
                cover_alt: cover.as_ref().map(|c| c.3.clone()),
                headline: pr.headline.clone(),
                headings: pr.headings.clone(),
                images,
                translated: None,
                translated_from: None,
                translation_source_post_id: None,
                translated_at: None,
            },
        };
        Draft::new(fm, body)
    }
}

// ---------------- all stories together ----------------

/// Drop plans that would write over a page that stays where it is (its own story failed, or the
/// file cannot be read). Dropping one can block another, so repeat until nothing changes.
pub fn drop_blocked(
    plans: &mut Vec<(String, Plan)>,
    pages: &[DiskPage],
    broken: &[BrokenPage],
    report: &mut Report,
) {
    loop {
        let leaving: HashSet<&String> = plans.iter().flat_map(|(_, p)| &p.removes).collect();
        let blocks = |rel: &String, new: &String| {
            broken.iter().any(|b| b.0 == *rel)
                || (!leaving.contains(rel)
                    && pages
                        .iter()
                        .any(|d| d.rel() == *rel && !same_post(new, &d.raw)))
        };
        let blocked = plans.iter().enumerate().find_map(|(i, (_, p))| {
            let (rel, _) = p.writes.iter().find(|(rel, new)| blocks(rel, new))?;
            Some((i, rel.clone()))
        });
        let Some((i, rel)) = blocked else { return };
        let (sid, _) = plans.remove(i);
        report.problems.push(Problem::new(
            &sid,
            "story",
            format!("{rel} belongs to another page that could not be moved or read"),
        ));
    }
}

/// True when both pages are the same post, or the second is a hand translation being replaced.
fn same_post(new: &str, old: &str) -> bool {
    let fm = |s: &str| {
        translation::split_page(s).and_then(|(f, _)| toml::from_str::<FrontMatter>(f).ok())
    };
    match (fm(new), fm(old)) {
        (Some(n), Some(o)) => {
            n.extra.post_id == o.extra.post_id
                || (o.extra.translated == Some(true) && n.extra.twin_post_id == o.extra.post_id)
        }
        _ => false,
    }
}

/// Write every plan. Returns the addresses that moved.
pub fn apply(
    root: &Path,
    plans: &[(String, Plan)],
    imported: &mut Imported,
    report: &mut Report,
) -> Res<Vec<Move>> {
    let mut written: HashSet<&String> = HashSet::new();
    for (_, p) in plans {
        for (rel, bytes) in &p.images {
            write_file(&root.join(rel), bytes)?;
        }
        for (rel, text) in &p.writes {
            write_file(&root.join(rel), text.as_bytes())?;
            written.insert(rel);
            report.written.push(rel.clone());
        }
    }
    let mut left: Vec<&str> = Vec::new();
    for rel in plans.iter().flat_map(|(_, p)| &p.removes) {
        if !written.contains(rel) {
            fs::remove_file(root.join(rel))?;
            report.removed.push(rel.clone());
        }
        imported.remove(rel);
        if let Some(dir) = rel.rsplit_once('/').map(|x| x.0)
            && !left.contains(&dir)
        {
            left.push(dir);
        }
    }
    for dir in left {
        clean_folder(root, dir, report)?;
    }
    for (rel, r) in plans.iter().flat_map(|(_, p)| &p.records) {
        match r {
            Some(r) => imported.set(rel, r),
            None => imported.remove(rel),
        }
    }
    Ok(plans.iter().flat_map(|(_, p)| p.moves.clone()).collect())
}

/// After a page left a folder: delete the pictures no remaining page uses, and the folder itself
/// when nothing else is in it.
fn clean_folder(root: &Path, dir: &str, report: &mut Report) -> Res<()> {
    let path = root.join(dir);
    let mut pages = String::new();
    for f in ["index.md", "index.en.md"] {
        pages += &fs::read_to_string(path.join(f)).unwrap_or_default();
    }
    let img = path.join("img");
    let mut files: Vec<String> = fs::read_dir(&img)
        .into_iter()
        .flatten()
        .filter_map(|e| e.ok())
        .map(|e| e.file_name().to_string_lossy().into_owned())
        .collect();
    files.sort();
    for f in files {
        if !pages.contains(&format!("img/{f}\"")) {
            fs::remove_file(img.join(&f))?;
            report.removed.push(format!("{dir}/img/{f}"));
        }
    }
    let _ = fs::remove_dir(&img); // only when empty
    if pages.is_empty() && fs::remove_dir(&path).is_err() {
        report.notes.push(format!(
            "{dir} has no page any more but other files; left there"
        ));
    }
    Ok(())
}
