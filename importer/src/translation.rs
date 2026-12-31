//! Hand translations of Thai-only stories (docs/TRANSLATION.md).
//!
//! A translation is `content/posts/<slug>/index.en.md` with `extra.translated = true`.
//! The importer never reports it as skipped and never overwrites it, except when Medium
//! later publishes a real EN twin (then the Medium version replaces it, see main.rs).
//!
//!   kuzop-import new-translation <slug>       copy the Thai page as a starting point
//!   kuzop-import finalize-translation <slug>  normalize the body, heading ids, headings,
//!                                              word count and reading time, front matter
//!   kuzop-import check-translation <slug>     validate against the Thai original

use super::*;

/// `twin_post_id` of a Thai page whose EN twin is a hand translation.
pub const TWIN_SENTINEL: &str = "translation";

#[derive(clap::Subcommand)]
#[allow(clippy::enum_variant_names)] // the command names read as plain verbs + "translation"
pub enum Cmd {
    /// Create content/posts/<slug>/index.en.md from the Thai page (to be translated).
    NewTranslation {
        slug: String,
        #[arg(long, default_value = ".")]
        root: PathBuf,
    },
    /// Normalize a translated index.en.md and fill its computed front matter.
    FinalizeTranslation {
        slug: String,
        #[arg(long, default_value = ".")]
        root: PathBuf,
    },
    /// Validate a translated index.en.md against the Thai original (exit 1 on errors).
    CheckTranslation {
        slug: String,
        #[arg(long, default_value = ".")]
        root: PathBuf,
    },
}

pub fn run(cmd: &Cmd) -> Res<ExitCode> {
    match cmd {
        Cmd::NewTranslation { slug, root } => new_translation(root, slug),
        Cmd::FinalizeTranslation { slug, root } => finalize(root, slug),
        Cmd::CheckTranslation { slug, root } => check(root, slug),
    }
}

// ---------------- files ----------------

pub fn split_page(s: &str) -> Option<(&str, &str)> {
    let rest = s.strip_prefix("+++\n")?;
    let (fm, body) = rest.split_once("\n+++\n")?;
    Some((fm, body.trim_matches('\n')))
}

struct Pages {
    slug: String,
    dir: PathBuf,
    th_fm: FrontMatter,
    th_body: String,
}

fn load_thai(root: &Path, slug: &str) -> Res<Pages> {
    if !is_path_component(slug) {
        return Err(format!("not a story slug: {slug:?}").into());
    }
    let dir = root.join("content/posts").join(slug);
    let s = fs::read_to_string(dir.join("index.md"))
        .map_err(|e| format!("{}: {e}", dir.join("index.md").display()))?;
    let (fm, body) = split_page(&s).ok_or("Thai index.md: no +++ front matter")?;
    Ok(Pages {
        th_fm: toml::from_str(fm)?,
        th_body: body.to_string(),
        slug: slug.to_string(),
        dir,
    })
}

fn today() -> Res<toml::value::Datetime> {
    let now: DateTime<Utc> = std::time::SystemTime::now().into();
    Ok(now.format("%Y-%m-%d").to_string().parse()?)
}

fn write_page(path: &Path, fm: &FrontMatter, body: &str) -> Res<()> {
    fs::write(
        path,
        format!("+++\n{}+++\n\n{}\n", toml::to_string(fm)?, body),
    )?;
    Ok(())
}

/// Point the Thai page at its translation exactly as the importer would (twin_slug = slug,
/// twin_post_id = TWIN_SENTINEL), so the next import run finds nothing to change.
fn link_thai(root: &Path, p: &Pages) -> Res<()> {
    let path = p.dir.join("index.md");
    let src = fs::read_to_string(&path)?;
    let (fm, body) = split_page(&src).ok_or("Thai index.md: no +++ front matter")?;
    let mut th: FrontMatter = toml::from_str(fm)?;
    th.extra.twin_slug = th.slug.clone();
    th.extra.twin_post_id = TWIN_SENTINEL.to_string();
    let out = format!("+++\n{}+++\n\n{}\n", toml::to_string(&th)?, body);
    if out != src {
        // still the importer's page, so its record moves along
        let rel = pages::page_rel(&p.slug, Lang::Th);
        if let Some(mut done) = Imported::load(root)?
            && let Some(mut r) = done.get(&rel)
            && r.page == pages::content_hash(&src)
        {
            r.page = pages::content_hash(&out);
            done.set(&rel, &r);
            done.save(root)?;
        }
        fs::write(&path, out)?;
        println!(
            "updated {}: twin_post_id = \"{TWIN_SENTINEL}\"",
            path.display()
        );
    }
    Ok(())
}

// ---------------- is it still up to date? ----------------

/// What a page says: title, description and body, without alt texts.
fn text_hash(fm: &FrontMatter, body: &str) -> String {
    let body = plan::without_alts(body.trim_matches('\n'));
    pages::content_hash(&format!("{:?}", (&fm.title, &fm.description, body)))
}

/// Update `imported.translations` after an import and return (slug, Thai post id) of the hand
/// translations whose Thai page says something else than when the two last matched, while the
/// English text was not touched by hand. `before` are the pages as the import found them: what the
/// importer itself changes on the English page neither raises nor clears this.
pub fn follow(
    imported: &mut Imported,
    before: &[pages::DiskPage],
    now: &[pages::DiskPage],
    unreadable: bool,
) -> Vec<String> {
    let id_of = |p: &pages::DiskPage| p.fm.extra.translation_source_post_id.clone();
    let mut records = BTreeMap::new();
    let mut outdated = Vec::new();
    for en in now.iter().filter(|p| p.translated) {
        let Some(id) = id_of(en) else { continue };
        let Some(th) = now
            .iter()
            .find(|p| !p.translated && p.slug == en.slug && p.fm.extra.post_id == id)
        else {
            continue;
        };
        let (th_now, en_now) = (text_hash(&th.fm, &th.body), text_hash(&en.fm, &en.body));
        let found = before
            .iter()
            .find(|p| p.translated && id_of(p).as_ref() == Some(&id))
            .map(|p| text_hash(&p.fm, &p.body));
        let matched = match imported
            .translations
            .get(&id)
            .and_then(|r| r.split_once(' '))
        {
            Some((th_was, en_was)) if found.as_deref() == Some(en_was) && th_now != th_was => {
                outdated.push(en.slug.clone());
                th_was.to_string()
            }
            _ => th_now,
        };
        records.insert(id, format!("{matched} {en_now}"));
    }
    if unreadable {
        // a page that cannot be read now may be one of these: forget nothing
        for (id, r) in &imported.translations {
            records.entry(id.clone()).or_insert_with(|| r.clone());
        }
    }
    imported.translations = records;
    outdated
}

/// The translation as it is now matches its Thai page.
fn record_match(root: &Path, p: &Pages, en: &FrontMatter, en_body: &str) -> Res<()> {
    if let Some(mut done) = Imported::load(root)? {
        let thai = fs::read_to_string(p.dir.join("index.md"))?;
        let (fm, body) = split_page(&thai).ok_or("Thai index.md: no +++ front matter")?;
        done.translations.insert(
            p.th_fm.extra.post_id.clone(),
            format!(
                "{} {}",
                text_hash(&toml::from_str(fm)?, body),
                text_hash(en, en_body)
            ),
        );
        done.save(root)?;
    }
    Ok(())
}

// ---------------- new ----------------

fn new_translation(root: &Path, slug: &str) -> Res<ExitCode> {
    let p = load_thai(root, slug)?;
    let en = p.dir.join("index.en.md");
    if en.exists() {
        return Err(format!("{} already exists", en.display()).into());
    }
    link_thai(root, &p)?;
    let mut fm = p.th_fm;
    let th_id = fm.extra.post_id.clone();
    fm.extra.twin_slug = fm.slug.clone();
    fm.extra.twin_post_id = th_id.clone();
    fm.extra.translated = Some(true);
    fm.extra.translated_from = Some("th".into());
    fm.extra.translation_source_post_id = Some(th_id);
    fm.extra.translated_at = Some(today()?);
    write_page(&en, &fm, &p.th_body)?;
    println!(
        "created {} (a copy of the Thai page). Translate title, description, headline and the body text,\nthen run: kuzop-import finalize-translation {slug} && kuzop-import check-translation {slug}",
        en.display()
    );
    Ok(ExitCode::SUCCESS)
}

// ---------------- finalize ----------------

pub fn parse_body(html: &str) -> (RcDom, Handle) {
    let dom = parse_fragment(
        RcDom::default(),
        ParseOpts::default(),
        QualName::new(None, ns!(html), local_name!("body")),
        vec![],
        false,
    )
    .one(html.to_string());
    let root = dom.document.children.borrow()[0].clone();
    (dom, root)
}

pub struct Normalized {
    pub body: String,
    pub headings: Vec<Heading>,
    pub words: u32,
    pub minutes: u32,
}

pub fn normalize(body: &str, description: Option<&str>, wpm: f64) -> Res<Normalized> {
    let (_dom, root, _) = markup::clean_dom(body);
    root.children.borrow_mut().retain(
        |c| !matches!(&c.data, NodeData::Text { contents } if contents.borrow().trim().is_empty()),
    );
    let headings = ids::assign_heading_ids(&root);
    let text = format!("{}\n{}", description.unwrap_or(""), text_of(&root));
    let seg = WordSegmenter::new_dictionary(WordBreakInvariantOptions::default());
    let words = count_words(&seg, &text);
    let minutes = ((words as f64 / wpm).round() as u32).max(1);
    Ok(Normalized {
        body: serialize_body(&root)?,
        headings,
        words,
        minutes,
    })
}

fn finalize(root: &Path, slug: &str) -> Res<ExitCode> {
    let p = load_thai(root, slug)?;
    let en_path = p.dir.join("index.en.md");
    let s = fs::read_to_string(&en_path)?;
    let (fm, body) = split_page(&s).ok_or("index.en.md: no +++ front matter")?;
    let en: FrontMatter = toml::from_str(fm)?;
    if en.extra.translated != Some(true) {
        return Err(format!(
            "{} is not a hand translation (extra.translated is not true); nothing changed",
            en_path.display()
        )
        .into());
    }
    let n = normalize(body, en.description.as_deref(), WPM_EN)?;
    link_thai(root, &p)?;
    let th = p.th_fm.clone();
    let th_id = th.extra.post_id.clone();
    let mut body = n.body;
    // alt texts: what the translation has, else the Thai page's; ours come in English
    let mut images = th.extra.images;
    for i in &mut images {
        if let Some(e) = en
            .extra
            .images
            .iter()
            .find(|e| e.id == i.id && !e.alt.is_empty())
        {
            i.alt = e.alt.clone();
        }
    }
    let mut out = FrontMatter {
        title: en.title,
        description: en.description,
        date: th.date,
        updated: th.updated,
        slug: th.slug.clone(),
        taxonomies: th.taxonomies,
        extra: Extra {
            medium_url: th.extra.medium_url,
            post_id: th_id.clone(),
            story_id: th.extra.story_id,
            twin_slug: th.slug,
            twin_post_id: th_id.clone(),
            reading_minutes: n.minutes,
            word_count: n.words,
            cover: th.extra.cover,
            cover_width: th.extra.cover_width,
            cover_height: th.extra.cover_height,
            cover_alt: en.extra.cover_alt.or(th.extra.cover_alt),
            headline: en.extra.headline,
            headings: n.headings,
            images,
            translated: Some(true),
            translated_from: Some("th".into()),
            translation_source_post_id: Some(th_id),
            translated_at: Some(match en.extra.translated_at {
                Some(d) => d,
                None => today()?,
            }),
        },
    };
    let layers = Layers::load(root)?;
    let last = Imported::load(root)?.unwrap_or_default().alts;
    layers.fill_alts(&mut out, &mut body, Lang::En, &[&layers.alts, &last])?;
    write_page(&en_path, &out, &body)?;
    record_match(root, &p, &out, &body)?;
    println!(
        "finalized {}: {} words, {} min, {} headings",
        en_path.display(),
        n.words,
        n.minutes,
        out.extra.headings.len()
    );
    Ok(ExitCode::SUCCESS)
}

// ---------------- check ----------------

#[derive(Default, Debug)]
struct Findings {
    errors: Vec<String>,
    warnings: Vec<String>,
}

fn is_thai(c: char) -> bool {
    ('\u{0E00}'..='\u{0E7F}').contains(&c)
}

/// Thai runs in `text`: (run, quoted). A run counts as quoted when it sits inside curly or
/// straight double quotes or parentheses (proper nouns kept in Thai on purpose).
fn thai_runs(text: &str) -> Vec<(String, bool)> {
    let mut out = Vec::new();
    let chars: Vec<(usize, char)> = text.char_indices().collect();
    let mut i = 0;
    while i < chars.len() {
        if !is_thai(chars[i].1) {
            i += 1;
            continue;
        }
        let start = chars[i].0;
        while i < chars.len() && (is_thai(chars[i].1) || chars[i].1 == ' ') {
            i += 1;
        }
        let end = if i < chars.len() {
            chars[i].0
        } else {
            text.len()
        };
        let run = text[start..end].trim_end().to_string();
        let before = &text[..start];
        let after = &text[end..];
        let last_open = before.rfind(['\u{201C}', '\u{2018}', '(']);
        let last_close = before.rfind(['\u{201D}', '\u{2019}', ')']);
        let curly = match (last_open, last_close) {
            (Some(o), Some(c)) => o > c,
            (Some(_), None) => true,
            _ => false,
        } && after.contains(['\u{201D}', '\u{2019}', ')']);
        let straight = before.matches('"').count() % 2 == 1 && after.contains('"');
        out.push((run, curly || straight));
    }
    out
}

fn scan_thai(what: &str, text: &str, f: &mut Findings) {
    for (run, quoted) in thai_runs(text) {
        if quoted {
            f.warnings
                .push(format!("{what}: Thai kept in quotes: \"{run}\""));
        } else {
            f.errors
                .push(format!("{what}: untranslated Thai: \"{run}\""));
        }
    }
}

fn outer_html(h: &Handle) -> String {
    let mut out = Vec::new();
    let opts = SerializeOpts {
        traversal_scope: TraversalScope::IncludeNode,
        ..Default::default()
    };
    let _ = serialize(&mut out, &SerializableHandle::from(h.clone()), opts);
    String::from_utf8_lossy(&out).into_owned()
}

fn attrs_for_compare(h: &Handle) -> Vec<(String, String)> {
    let name = el_name(h).unwrap_or("");
    let mut v: Vec<(String, String)> = match &h.data {
        NodeData::Element { attrs, .. } => attrs
            .borrow()
            .iter()
            .map(|a| (a.name.local.to_string(), a.value.to_string()))
            .filter(|(k, _)| {
                !(matches!(name, "h3" | "h4") && k == "id") && !(name == "img" && k == "alt")
            })
            .collect(),
        _ => vec![],
    };
    v.sort();
    v
}

fn elements(h: &Handle) -> Vec<Handle> {
    h.children
        .borrow()
        .iter()
        .filter(|c| el_name(c).is_some())
        .cloned()
        .collect()
}

/// Element skeleton, attributes (except heading ids and img alt) and code must match.
fn compare_trees(th: &Handle, en: &Handle, path: &str, f: &mut Findings) {
    let a = elements(th);
    let b = elements(en);
    let names = |v: &[Handle]| -> Vec<String> {
        v.iter()
            .map(|x| el_name(x).unwrap_or("").to_string())
            .collect()
    };
    if names(&a) != names(&b) {
        f.errors.push(format!(
            "{path}: element structure differs: Thai [{}] vs EN [{}]",
            names(&a).join(" "),
            names(&b).join(" ")
        ));
        return;
    }
    for (i, (x, y)) in a.iter().zip(&b).enumerate() {
        let name = el_name(x).unwrap_or("");
        let here = format!("{path}/{name}[{i}]");
        if attrs_for_compare(x) != attrs_for_compare(y) {
            f.errors.push(format!(
                "{here}: attributes differ: Thai {:?} vs EN {:?}",
                attrs_for_compare(x),
                attrs_for_compare(y)
            ));
        }
        if matches!(name, "pre" | "code") {
            if outer_html(x) != outer_html(y) {
                f.errors.push(format!(
                    "{here}: code must stay byte-identical to the Thai original"
                ));
            }
            continue;
        }
        compare_trees(x, y, &here, f);
    }
}

fn scan_text_nodes(h: &Handle, f: &mut Findings) {
    for c in h.children.borrow().iter() {
        match &c.data {
            NodeData::Text { contents } => scan_thai("body", &contents.borrow(), f),
            NodeData::Element { .. } => {
                if matches!(el_name(c), Some("pre") | Some("code")) {
                    continue;
                }
                if let Some(alt) = attr(c, "alt").filter(|a| a.chars().any(is_thai)) {
                    f.warnings.push(format!("img alt has Thai text: \"{alt}\""));
                }
                scan_text_nodes(c, f);
            }
            _ => {}
        }
    }
}

fn check_pages(th_fm: &FrontMatter, th_body: &str, en_src: &str) -> Findings {
    let mut f = Findings::default();
    let Some((fm, en_body)) = split_page(en_src) else {
        f.errors.push("index.en.md: no +++ front matter".into());
        return f;
    };
    let en: FrontMatter = match toml::from_str(fm) {
        Ok(v) => v,
        Err(e) => {
            f.errors.push(format!("front matter: {e}"));
            return f;
        }
    };
    let x = &en.extra;
    let t = &th_fm.extra;
    let mut need = |ok: bool, msg: &str| {
        if !ok {
            f.errors.push(format!("front matter: {msg}"));
        }
    };
    need(x.translated == Some(true), "extra.translated must be true");
    need(
        x.translated_from.as_deref() == Some("th"),
        "extra.translated_from must be \"th\"",
    );
    need(
        x.translation_source_post_id.as_deref() == Some(t.post_id.as_str()),
        "extra.translation_source_post_id must be the Thai post id",
    );
    need(x.translated_at.is_some(), "extra.translated_at is missing");
    need(!en.title.trim().is_empty(), "title is empty");
    need(
        en.description.is_some() == th_fm.description.is_some(),
        "description must exist exactly when the Thai page has one",
    );
    need(
        x.headline.is_some() == t.headline.is_some(),
        "extra.headline must exist exactly when the Thai page has one",
    );
    need(
        en.date.to_string() == th_fm.date.to_string(),
        "date must equal the Thai date",
    );
    need(
        en.updated.map(|d| d.to_string()) == th_fm.updated.map(|d| d.to_string()),
        "updated must equal the Thai value",
    );
    need(en.slug == th_fm.slug, "slug must equal the Thai slug");
    need(
        en.taxonomies.tags == th_fm.taxonomies.tags,
        "tags must equal the Thai tags",
    );
    need(
        x.medium_url == t.medium_url,
        "extra.medium_url must be the Thai Medium URL",
    );
    need(
        x.post_id == t.post_id,
        "extra.post_id must be the Thai post id",
    );
    need(
        x.story_id == t.story_id,
        "extra.story_id must equal the Thai story id",
    );
    need(
        x.twin_slug == th_fm.slug && x.twin_post_id == t.post_id,
        "extra.twin_slug/twin_post_id must point to the Thai page",
    );
    need(
        x.cover == t.cover && x.cover_width == t.cover_width && x.cover_height == t.cover_height,
        "cover fields must equal the Thai page",
    );
    // alt texts are language specific
    let no_alt = |v: &[ImageMeta]| -> Vec<ImageMeta> {
        v.iter()
            .cloned()
            .map(|i| ImageMeta {
                alt: String::new(),
                ..i
            })
            .collect()
    };
    need(
        no_alt(&x.images) == no_alt(&t.images),
        "extra.images must equal the Thai page (except alt)",
    );
    scan_thai("title", &en.title, &mut f);
    if let Some(d) = &en.description {
        scan_thai("description", d, &mut f);
    }
    if let Some(h) = &x.headline {
        scan_thai("headline", h, &mut f);
    }

    let (_d1, th_root) = parse_body(th_body);
    let (_d2, en_root) = parse_body(en_body);
    compare_trees(&th_root, &en_root, "body", &mut f);
    scan_text_nodes(&en_root, &mut f);

    // headings listed in the front matter must match the body
    let mut body_heads = Vec::new();
    walk(&en_root, &mut |n| {
        let level = match el_name(n) {
            Some("h3") => 3,
            Some("h4") => 4,
            _ => return,
        };
        body_heads.push(Heading {
            id: attr(n, "id").unwrap_or_default(),
            level,
            text: norm_ws(&text_of(n)),
        });
    });
    if body_heads != x.headings {
        f.errors.push(
            "extra.headings do not match the body headings (run finalize-translation)".into(),
        );
    }
    for h in &body_heads {
        if h.id.is_empty() || h.id.chars().any(is_thai) {
            f.errors.push(format!(
                "heading \"{}\" needs an English id (run finalize-translation)",
                h.text
            ));
        }
    }
    // computed fields
    if let Ok(n) = normalize(en_body, en.description.as_deref(), WPM_EN) {
        if n.words != x.word_count || n.minutes != x.reading_minutes {
            f.errors.push(format!(
                "word_count/reading_minutes are {}/{}, expected {}/{} (run finalize-translation)",
                x.word_count, x.reading_minutes, n.words, n.minutes
            ));
        }
        if n.body != en_body {
            f.errors
                .push("body is not normalized (run finalize-translation)".into());
        }
    }
    f
}

fn check(root: &Path, slug: &str) -> Res<ExitCode> {
    let p = load_thai(root, slug)?;
    let en_path = p.dir.join("index.en.md");
    let src = fs::read_to_string(&en_path)?;
    let f = check_pages(&p.th_fm, &p.th_body, &src);
    for w in &f.warnings {
        println!("warning: {w}");
    }
    for e in &f.errors {
        println!("ERROR: {e}");
    }
    println!(
        "check-translation {slug}: {} error(s), {} warning(s)",
        f.errors.len(),
        f.warnings.len()
    );
    Ok(if f.errors.is_empty() {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    const TH_FM: &str = r#"title = "ทดสอบ"
description = "คำโปรย"
date = 2026-02-01T10:00:00Z
slug = "test-story"

[taxonomies]
tags = ["ai"]

[extra]
medium_url = "https://medium.com/@x/t-abc123def456"
post_id = "abc123def456"
story_id = "abc123def456"
twin_slug = ""
twin_post_id = ""
reading_minutes = 1
word_count = 10
headings = []
images = []
"#;
    const TH_BODY: &str = r#"<h3 id="หัวข้อ">หัวข้อ</h3><p>ข้อความ <a href="https://example.com/">ลิงก์</a></p><pre>npm i x</pre>"#;

    fn en_page(body: &str, extra: &str) -> String {
        let fm: FrontMatter = toml::from_str(TH_FM).unwrap();
        let n = normalize(body, Some("A deck"), WPM_EN).unwrap();
        let mut fm = fm;
        fm.title = "Test".into();
        fm.description = Some("A deck".into());
        fm.extra.twin_slug = fm.slug.clone();
        fm.extra.twin_post_id = fm.extra.post_id.clone();
        fm.extra.translated = Some(true);
        fm.extra.translated_from = Some("th".into());
        fm.extra.translation_source_post_id = Some(fm.extra.post_id.clone());
        fm.extra.translated_at = Some("2026-12-22".parse().unwrap());
        fm.extra.headings = n.headings;
        fm.extra.word_count = n.words;
        fm.extra.reading_minutes = n.minutes;
        format!(
            "+++\n{}{extra}+++\n\n{}\n",
            toml::to_string(&fm).unwrap(),
            n.body
        )
    }

    fn run_check(body: &str) -> Findings {
        let th: FrontMatter = toml::from_str(TH_FM).unwrap();
        check_pages(&th, TH_BODY, &en_page(body, ""))
    }

    #[test]
    fn faithful_translation_passes() {
        let f = run_check(
            r#"<h3>Heading</h3><p>Text <a href="https://example.com/">link</a></p><pre>npm i x</pre>"#,
        );
        assert!(f.errors.is_empty(), "{f:?}");
    }

    #[test]
    fn changed_link_structure_and_code_fail() {
        let f = run_check(
            r#"<h3>Heading</h3><p>Text <a href="https://other.example/">link</a></p><pre>npm i x</pre>"#,
        );
        assert!(
            f.errors.iter().any(|e| e.contains("attributes differ")),
            "{f:?}"
        );
        let f = run_check(r#"<h3>Heading</h3><p>Text link</p><pre>npm i x</pre>"#);
        assert!(
            f.errors.iter().any(|e| e.contains("structure differs")),
            "{f:?}"
        );
        let f = run_check(
            r#"<h3>Heading</h3><p>Text <a href="https://example.com/">link</a></p><pre>npm install x</pre>"#,
        );
        assert!(
            f.errors.iter().any(|e| e.contains("byte-identical")),
            "{f:?}"
        );
    }

    #[test]
    fn thai_left_in_text_is_an_error_unless_quoted() {
        let f = run_check(
            r#"<h3>Heading</h3><p>Text ข้อความ <a href="https://example.com/">link</a></p><pre>npm i x</pre>"#,
        );
        assert!(
            f.errors.iter().any(|e| e.contains("untranslated Thai")),
            "{f:?}"
        );
        let f = run_check(
            r#"<h3>Heading</h3><p>The word “สวัสดี” means hello <a href="https://example.com/">link</a></p><pre>npm i x</pre>"#,
        );
        assert!(f.errors.is_empty(), "{f:?}");
        assert!(f.warnings.iter().any(|w| w.contains("สวัสดี")), "{f:?}");
    }

    #[test]
    fn heading_ids_are_english_and_listed() {
        let n = normalize(
            "<h3>Why it matters</h3><p>x</p><h3>Why it matters</h3>",
            None,
            WPM_EN,
        )
        .unwrap();
        let ids: Vec<&str> = n.headings.iter().map(|h| h.id.as_str()).collect();
        assert_eq!(ids, ["why-it-matters", "why-it-matters-2"]);
        assert!(n.body.contains(r#"<h3 id="why-it-matters-2">"#));
    }

    #[test]
    fn stale_computed_fields_are_reported() {
        let th: FrontMatter = toml::from_str(TH_FM).unwrap();
        let body = r#"<h3>Heading</h3><p>Text <a href="https://example.com/">link</a></p><pre>npm i x</pre>"#;
        let page = en_page(body, "").replace("word_count = ", "word_count = 9");
        let f = check_pages(&th, TH_BODY, &page);
        assert!(f.errors.iter().any(|e| e.contains("word_count")), "{f:?}");
    }
}
