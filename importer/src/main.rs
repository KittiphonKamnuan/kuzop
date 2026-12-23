//! kuzop-import: import Medium RSS stories into Zola content for kuzop.com.
//!
//! Output (relative to --root, default "."):
//!   source/pairs.json                         { "<enPostId>": { "en": "<id>", "th": "<id>" } }
//!   content/posts/<slug>/index.md             Thai page (Zola default language)
//!   content/posts/<slug>/index.en.md          English page
//!   content/posts/<slug>/img/<file>           images, shared by both languages
//!
//! Image src in the page body is page-relative: `img/<file>`. See README.md.

use std::collections::{BTreeMap, HashMap, HashSet};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::rc::Rc;
use std::thread::sleep;
use std::time::Duration;

use chrono::{DateTime, SecondsFormat, Utc};
use clap::Parser;
use html5ever::serialize::{SerializeOpts, TraversalScope, serialize};
use html5ever::tendril::TendrilSink;
use html5ever::{Attribute, LocalName, ParseOpts, QualName, local_name, ns, parse_fragment};
use icu_segmenter::WordSegmenter;
use icu_segmenter::options::WordBreakInvariantOptions;
use markup5ever_rcdom::{Handle, NodeData, RcDom, SerializableHandle};
use quick_xml::events::Event;
use serde::{Deserialize, Serialize};

mod translation;

const UA: &str = "Mozilla/5.0 (X11; Linux x86_64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/131.0.0.0 Safari/537.36";

/// Reading speed in words per minute, words counted with ICU4X word segmentation
/// (dictionary mode, so Thai is split into words).
/// EN: 238 wpm (Brysbaert 2019 average silent reading speed, English non-fiction).
/// TH: the ICU Thai dictionary splits text into short units (e.g. "เครื่องมือ" -> "เครื่อง|มือ"),
/// so Thai counts run higher than English counts for the same article. The Thai rate is
/// calibrated so TH/EN twins in the 2026-12-21 feed snapshot get about the same minutes.
const WPM_EN: f64 = 238.0;
const WPM_TH: f64 = 280.0;

const IMAGE_DELAY: Duration = Duration::from_millis(300);
const DECK_MAX_CHARS: usize = 320;
const MAX_IMAGE_BYTES: u64 = 50 * 1024 * 1024;

#[derive(Parser)]
#[command(
    name = "kuzop-import",
    about = "Import Medium RSS stories into Zola content"
)]
#[command(args_conflicts_with_subcommands = true)]
struct Args {
    #[command(subcommand)]
    cmd: Option<translation::Cmd>,
    /// Read the RSS feed from a local file instead of fetching it.
    #[arg(long)]
    feed: Option<PathBuf>,
    /// Medium export folder with the posts' HTML files (e.g. source/medium-export-2026-12-21/posts).
    #[arg(long)]
    export: Option<PathBuf>,
    /// Do not read any RSS feed (export only).
    #[arg(long)]
    no_rss: bool,
    /// Overwrite files whose content differs from the importer output, re-download images.
    #[arg(long)]
    force: bool,
    /// Site root (contains content/ and source/).
    #[arg(long, default_value = ".")]
    root: PathBuf,
    /// Medium handle of the only author whose stories are imported (without "@").
    #[arg(long, default_value = "Kittiphon_Kamnuan")]
    author_handle: String,
    /// Display name the feed must carry in dc:creator.
    #[arg(long, default_value = "Kittiphon Kamnuan")]
    author_name: String,
    /// Hold back a NEW single-language story younger than this many minutes, so its
    /// twin (usually published minutes later) can arrive and be paired first. 0 = off.
    #[arg(long, default_value_t = 0)]
    hold_unpaired_minutes: i64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Lang {
    En,
    Th,
}

impl Lang {
    fn code(self) -> &'static str {
        match self {
            Lang::En => "en",
            Lang::Th => "th",
        }
    }
}

#[derive(Debug, Default)]
struct RawItem {
    title: String,
    link: String,
    guid: String,
    creator: String,
    pub_date: String,
    updated: String,
    categories: Vec<String>,
    html: String,
}

#[derive(Debug, Clone)]
struct Item {
    post_id: String,
    title: String,
    lang: Lang,
    medium_url: String,
    url_slug: String,
    published: DateTime<Utc>,
    updated: Option<DateTime<Utc>>,
    tags: Vec<String>,
    html: String,
    /// export only: the story subtitle (section data-field="subtitle")
    subtitle: Option<String>,
    source: &'static str,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct Pair {
    en: String,
    th: String,
}

// ---------------- front matter ----------------

#[derive(Serialize, Deserialize)]
struct FrontMatter {
    title: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    description: Option<String>,
    date: toml::value::Datetime,
    #[serde(skip_serializing_if = "Option::is_none")]
    updated: Option<toml::value::Datetime>,
    slug: String,
    taxonomies: Taxonomies,
    extra: Extra,
}

#[derive(Serialize, Deserialize)]
struct Taxonomies {
    #[serde(default)]
    tags: Vec<String>,
}

#[derive(Serialize, Deserialize)]
struct Extra {
    medium_url: String,
    post_id: String,
    story_id: String,
    /// "" when the story has no twin (language toggle hidden)
    twin_slug: String,
    twin_post_id: String,
    reading_minutes: u32,
    word_count: u32,
    #[serde(skip_serializing_if = "Option::is_none")]
    cover: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    cover_width: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    cover_height: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    cover_alt: Option<String>,
    /// full headline when Medium's title field is a shortened form of it
    #[serde(skip_serializing_if = "Option::is_none")]
    headline: Option<String>,
    #[serde(default)]
    headings: Vec<Heading>,
    #[serde(default)]
    images: Vec<ImageMeta>,
    /// Hand translations (docs/TRANSLATION.md): true on an index.en.md translated from Thai.
    #[serde(skip_serializing_if = "Option::is_none")]
    translated: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    translated_from: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    translation_source_post_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    translated_at: Option<toml::value::Datetime>,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
struct Heading {
    id: String,
    level: u8,
    text: String,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
struct ImageMeta {
    id: String,
    file: String,
    src: String,
    width: u32,
    height: u32,
    alt: String,
    original_url: String,
}

// ---------------- reporting ----------------

#[derive(Default)]
struct Report {
    written: Vec<String>,
    unchanged: Vec<String>,
    skipped: Vec<String>,
    downloaded: usize,
    reused: usize,
    translations: usize,
    refs: usize,
    pixels: usize,
}

fn main() -> ExitCode {
    match run() {
        Ok(code) => code,
        Err(e) => {
            eprintln!("error: {e}");
            ExitCode::FAILURE
        }
    }
}

type Res<T> = Result<T, Box<dyn std::error::Error>>;

fn run() -> Res<ExitCode> {
    let args = Args::parse();
    if let Some(cmd) = &args.cmd {
        return translation::run(cmd);
    }
    let root = args.root.clone();
    let mut report = Report::default();

    let prefix = format!("https://medium.com/@{}/", args.author_handle);

    // ---- RSS source
    let mut rss_items: Vec<Item> = Vec::new();
    let mut rss_total = 0usize;
    let mut filtered = 0usize;
    if !args.no_rss {
        let xml = match &args.feed {
            Some(p) => {
                println!("feed: {}", p.display());
                fs::read_to_string(root.join(p)).or_else(|_| fs::read_to_string(p))?
            }
            None => {
                let url = format!("https://medium.com/feed/@{}", args.author_handle);
                println!("feed: {url}");
                String::from_utf8(http_get(&url)?.0)?
            }
        };
        let raw = parse_feed(&xml)?;
        rss_total = raw.len();
        for r in raw {
            if r.creator != args.author_name || !r.link.starts_with(&prefix) {
                filtered += 1;
                println!(
                    "skip rss (not by @{}): creator={:?} link={}",
                    args.author_handle, r.creator, r.link
                );
                continue;
            }
            rss_items.push(to_item(r)?);
        }
        println!(
            "rss: {rss_total} items, {} kept, {filtered} skipped by author filter",
            rss_items.len()
        );
    }

    // ---- export source
    let mut export_items: Vec<Item> = Vec::new();
    let mut export_stats = ExportStats::default();
    if let Some(dir) = &args.export {
        let dir = if root.join(dir).is_dir() {
            root.join(dir)
        } else {
            dir.clone()
        };
        println!("export: {}", dir.display());
        let mut files: Vec<PathBuf> = fs::read_dir(&dir)?
            .filter_map(|e| e.ok().map(|e| e.path()))
            .filter(|p| p.extension().is_some_and(|x| x == "html"))
            .collect();
        files.sort();
        for f in files {
            let name = f.file_name().unwrap().to_string_lossy().into_owned();
            export_stats.files += 1;
            if name.starts_with("draft_") {
                export_stats.drafts += 1;
                println!("skip export (draft, never imported): {name}");
                continue;
            }
            match parse_export_file(&f, &args, &prefix) {
                Ok(ExportOutcome::Item(it)) => export_items.push(*it),
                Ok(ExportOutcome::Skip(why)) => {
                    export_stats.skipped += 1;
                    println!("skip export ({why}): {name}");
                }
                Err(e) => {
                    export_stats.failed.push(format!("{name}: {e}"));
                    eprintln!("FAILED to parse export file {name}: {e}");
                }
            }
        }
        println!(
            "export: {} files, {} published posts parsed, {} drafts skipped, {} skipped by filter, {} failed",
            export_stats.files,
            export_items.len(),
            export_stats.drafts,
            export_stats.skipped,
            export_stats.failed.len()
        );
    }

    // ---- merge (one item per postId)
    let mut merged: BTreeMap<String, Item> = BTreeMap::new();
    for it in export_items {
        merged.insert(it.post_id.clone(), it);
    }
    let mut merge_notes = Vec::new();
    for r in rss_items {
        match merged.remove(&r.post_id) {
            None => {
                merged.insert(r.post_id.clone(), r);
            }
            Some(mut e) => {
                // export carries no "updated" time; its freshness is its publish time
                let rss_newer = r.updated.is_some_and(|u| u > e.published);
                if rss_newer {
                    merge_notes.push(format!(
                        "{}: rss (atom:updated newer than export)",
                        r.post_id
                    ));
                    let mut r = r;
                    r.subtitle = e.subtitle.take();
                    merged.insert(r.post_id.clone(), r);
                } else {
                    merge_notes.push(format!("{}: export (rss not newer)", e.post_id));
                    // metadata only the feed has
                    e.updated = r.updated;
                    e.tags = r.tags;
                    e.source = "export+rss";
                    merged.insert(e.post_id.clone(), e);
                }
            }
        }
    }
    let mut items: Vec<Item> = merged.into_values().collect();
    items.sort_by(|a, b| {
        a.published
            .cmp(&b.published)
            .then_with(|| a.post_id.cmp(&b.post_id))
    });
    let total = rss_total + export_stats.files;
    let n_en = items.iter().filter(|i| i.lang == Lang::En).count();
    println!(
        "items after merge: {} (en {n_en}, th {})",
        items.len(),
        items.len() - n_en
    );
    for n in &merge_notes {
        println!("  merged {n}");
    }

    let slugs_file = root.join("source").join("slugs.json");
    let known: HashSet<String> = if slugs_file.exists() {
        serde_json::from_str::<BTreeMap<String, String>>(&fs::read_to_string(&slugs_file)?)?
            .into_keys()
            .collect()
    } else {
        HashSet::new()
    };
    // tags for posts that Medium has none for: slug -> tags (kept by hand)
    let tags_file = root.join("source").join("tags.toml");
    let extra_tags: BTreeMap<String, Vec<String>> = if tags_file.exists() {
        toml::from_str(&fs::read_to_string(&tags_file)?)?
    } else {
        BTreeMap::new()
    };
    let pairs = resolve_pairs(&root, &items, &known, args.force, &mut report)?;
    let by_id: HashMap<&str, &Item> = items.iter().map(|i| (i.post_id.as_str(), i)).collect();

    // stories: (story id, en, th)
    let mut stories: Vec<(String, Option<&Item>, Option<&Item>)> = Vec::new();
    let mut in_pair = HashSet::new();
    for (sid, p) in &pairs {
        let en = by_id.get(p.en.as_str()).copied();
        let th = by_id.get(p.th.as_str()).copied();
        if en.is_none() && th.is_none() {
            continue;
        }
        in_pair.insert(p.en.clone());
        in_pair.insert(p.th.clone());
        stories.push((sid.clone(), en, th));
    }
    for it in &items {
        if !in_pair.contains(&it.post_id) {
            match it.lang {
                Lang::En => stories.push((it.post_id.clone(), Some(it), None)),
                Lang::Th => stories.push((it.post_id.clone(), None, Some(it))),
            }
        }
    }
    let story_date =
        |s: &(String, Option<&Item>, Option<&Item>)| s.1.or(s.2).map(|i| i.published).unwrap();
    stories.sort_by(|a, b| {
        story_date(a)
            .cmp(&story_date(b))
            .then_with(|| a.0.cmp(&b.0))
    });

    // hold back new single-language stories that are still waiting for their twin
    let now: DateTime<Utc> = std::time::SystemTime::now().into();
    let mut held = Vec::new();
    stories.retain(|s| {
        let hold = should_hold(s, &known, now, args.hold_unpaired_minutes);
        if hold {
            let it = s.1.or(s.2).unwrap();
            println!(
                "held (new single-language story younger than {} min, waiting for a twin): {} {}",
                args.hold_unpaired_minutes, it.post_id, it.title
            );
            held.push(it.post_id.clone());
        }
        !hold
    });

    let slugs = resolve_slugs(&root, &stories, args.force, &mut report)?;

    println!("\npairs (source/pairs.json; verify topics match):");
    for (sid, en, th) in &stories {
        if let (Some(e), Some(t)) = (en, th) {
            let dt = (e.published - t.published).num_seconds().abs();
            println!("  {sid}  dt={dt}s");
            println!("    en {}  {}", e.post_id, e.title);
            println!("    th {}  {}", t.post_id, t.title);
        }
    }
    let singles: Vec<&Item> = stories
        .iter()
        .filter(|s| s.1.is_none() || s.2.is_none())
        .map(|s| s.1.or(s.2).unwrap())
        .collect();
    print_pair_candidates(&singles);

    let agent: ureq::Agent = ureq::Agent::config_builder()
        .timeout_global(Some(Duration::from_secs(60)))
        .build()
        .into();
    let segmenter = WordSegmenter::new_dictionary(WordBreakInvariantOptions::default());
    let mut failures: Vec<String> = Vec::new();
    let mut summary: Vec<(String, &'static str, String, usize, u32, u32, &'static str)> =
        Vec::new();

    for (sid, en, th) in &stories {
        let slug = slugs[sid].clone();
        let page_dir = root.join("content").join("posts").join(&slug);
        let langs: Vec<&Item> = [*th, *en].into_iter().flatten().collect();

        let mut processed: Vec<(&Item, Processed)> = Vec::new();
        for it in &langs {
            report.pixels += it.html.matches("medium.com/_/stat").count();
            processed.push((it, process_html(&it.html, &it.title)));
        }

        // union of images across both languages; twins share one folder
        let mut order: Vec<String> = Vec::new();
        let mut wanted: HashMap<String, (ImgRef, bool)> = HashMap::new();
        for (_, pr) in &processed {
            for (i, r) in pr.images.iter().enumerate() {
                report.refs += 1;
                let is_cover = pr.cover_index == Some(i);
                let e = wanted.entry(r.id.clone()).or_insert_with(|| {
                    order.push(r.id.clone());
                    (r.clone(), false)
                });
                e.1 |= is_cover;
            }
        }

        let mut resolved: HashMap<String, (String, u32, u32)> = HashMap::new();
        let mut story_failed = false;
        for id in &order {
            let (r, is_cover) = &wanted[id];
            match ensure_image(
                &agent,
                &page_dir.join("img"),
                r,
                *is_cover,
                args.force,
                &mut report,
            ) {
                Ok(v) => {
                    resolved.insert(id.clone(), v);
                }
                Err(e) => {
                    story_failed = true;
                    failures.push(format!("{sid}: {e}"));
                }
            }
        }
        if story_failed {
            continue;
        }

        // a hand translation (extra.translated = true) stands in for a missing Medium EN twin
        let en_path = page_dir.join("index.en.md");
        let translated_en = translation::is_translation(&en_path);
        if translated_en && en.is_none() {
            report.translations += 1;
        }
        for (it, pr) in &processed {
            let twin = langs.iter().find(|o| o.post_id != it.post_id);
            let (twin_slug, twin_post_id) = match twin {
                Some(t) => (slug.clone(), t.post_id.clone()),
                None if translated_en && it.lang == Lang::Th => {
                    (slug.clone(), translation::TWIN_SENTINEL.to_string())
                }
                None => (String::new(), String::new()),
            };
            let mut images: Vec<ImageMeta> = Vec::new();
            let mut seen = HashSet::new();
            for (node, r) in pr.image_nodes.iter().zip(&pr.images) {
                let (file, w, h) = &resolved[&r.id];
                let src = format!("img/{file}");
                set_img_attrs(node, &src, &r.alt, *w, *h);
                if seen.insert(r.id.clone()) {
                    images.push(ImageMeta {
                        id: r.id.clone(),
                        file: file.clone(),
                        src: src.clone(),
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
            let words = count_words(&segmenter, &text);
            let wpm = if it.lang == Lang::Th { WPM_TH } else { WPM_EN };
            let minutes = ((words as f64 / wpm).round() as u32).max(1);

            // export subtitle: used only when it is a real subtitle. Medium auto-fills it from the
            // first paragraph (often cut with an ellipsis); then it repeats the body and is dropped.
            let description = pr.deck.clone().or_else(|| {
                it.subtitle.clone().filter(|st| {
                    let squash =
                        |x: &str| x.chars().filter(|c| !c.is_whitespace()).collect::<String>();
                    let core = st.trim_end_matches(['\u{2026}', '.', ' ']);
                    !core.is_empty() && !squash(&text).contains(&squash(core))
                })
            });
            let mut fm = FrontMatter {
                title: it.title.clone(),
                description,
                date: toml_dt(&it.published)?,
                updated: it.updated.as_ref().map(toml_dt).transpose()?,
                slug: slug.clone(),
                taxonomies: Taxonomies {
                    tags: if it.tags.is_empty() {
                        extra_tags.get(&slug).cloned().unwrap_or_default()
                    } else {
                        it.tags.clone()
                    },
                },
                extra: Extra {
                    medium_url: it.medium_url.clone(),
                    post_id: it.post_id.clone(),
                    story_id: sid.clone(),
                    twin_slug,
                    twin_post_id,
                    reading_minutes: minutes,
                    word_count: words,
                    cover: cover.as_ref().map(|c| c.0.clone()),
                    cover_width: cover.as_ref().map(|c| c.1),
                    cover_height: cover.as_ref().map(|c| c.2),
                    cover_alt: cover.as_ref().map(|c| c.3.clone()),
                    headline: pr.headline.clone(),
                    headings: pr.headings.clone(),
                    images: images.clone(),
                    translated: None,
                    translated_from: None,
                    translation_source_post_id: None,
                    translated_at: None,
                },
            };
            let file = match it.lang {
                Lang::Th => "index.md",
                Lang::En => "index.en.md",
            };
            // The feed lists only the newest posts. Once a post drops out of it only the export is
            // left, which is older and has less metadata than the page written from the feed.
            if it.source == "export"
                && !args.force
                && let Ok(disk) = fs::read_to_string(page_dir.join(file))
                && keep_feed_version(&mut fm, &body, &disk)
            {
                report.unchanged.push(
                    page_dir
                        .join(file)
                        .strip_prefix(&root)?
                        .display()
                        .to_string(),
                );
                summary.push((
                    sid.clone(),
                    it.lang.code(),
                    it.title.clone(),
                    images.len(),
                    words,
                    minutes,
                    it.source,
                ));
                continue;
            }
            let page = render_page(&fm, &body)?;
            // a real Medium EN twin replaces a hand translation; the Thai page of that story
            // changes too (twin and story ids), so both are rewritten
            let replace = translated_en && en.is_some();
            if replace && it.lang == Lang::En {
                println!(
                    "translation: replacing hand translation {} with the Medium EN twin {}",
                    en_path.strip_prefix(&root).unwrap_or(&en_path).display(),
                    it.post_id
                );
            }
            // edited on Medium since the last import: the feed's version replaces the page
            let edited = it.source != "export"
                && fs::read_to_string(page_dir.join(file))
                    .is_ok_and(|disk| disk != page && edited_on_medium(&fm, &disk));
            if edited {
                println!("updated on Medium: {} {}", it.post_id, it.title);
                if translated_en && en.is_none() {
                    println!(
                        "  check the hand translation {}: its Thai original changed",
                        en_path.strip_prefix(&root).unwrap_or(&en_path).display()
                    );
                }
            }
            write_tracked(
                &root,
                &page_dir.join(file),
                &page,
                args.force || replace || edited,
                &mut report,
            )?;
            summary.push((
                sid.clone(),
                it.lang.code(),
                it.title.clone(),
                images.len(),
                words,
                minutes,
                it.source,
            ));
        }
    }

    // ---------------- summary ----------------
    println!("\nsummary:");
    println!(
        "  {:<12}  {:<4}  {:<10}  {:>4}  {:>5}  {:>3}  title",
        "story", "lang", "source", "imgs", "words", "min"
    );
    for (sid, lang, title, imgs, words, min, src) in &summary {
        println!("  {sid:<12}  {lang:<4}  {src:<10}  {imgs:>4}  {words:>5}  {min:>3}  {title}");
    }
    let th_pages = summary.iter().filter(|r| r.1 == "th").count();
    println!(
        "\nstories: {} ({} pages: th {th_pages}, en {}; {} with TH/EN twin)",
        stories.len(),
        summary.len(),
        summary.len() - th_pages,
        stories
            .iter()
            .filter(|s| s.1.is_some() && s.2.is_some())
            .count()
    );
    println!(
        "author filter: {total} inputs (rss {rss_total}, export files {}), {filtered} rss + {} export skipped (creator != {:?} or link not under {prefix}); {} drafts never imported",
        export_stats.files, export_stats.skipped, args.author_name, export_stats.drafts
    );
    println!(
        "images: {} content <img> refs, {} downloaded, {} already on disk, {} tracking pixels removed",
        report.refs, report.downloaded, report.reused, report.pixels
    );
    println!(
        "files: {} written, {} unchanged, {} skipped",
        report.written.len(),
        report.unchanged.len(),
        report.skipped.len()
    );
    for f in &report.written {
        println!("  written  {f}");
    }
    if !held.is_empty() {
        println!(
            "held: {} new story(ies) not written yet: {}",
            held.len(),
            held.join(", ")
        );
    }
    if report.translations > 0 {
        println!(
            "translations: {} hand-translated EN page(s) kept as is",
            report.translations
        );
    }
    for f in &report.skipped {
        println!("  SKIPPED  {f} (differs from importer output; re-run with --force to overwrite)");
    }
    if !export_stats.failed.is_empty() {
        eprintln!(
            "\nFAILED to parse {} export file(s):",
            export_stats.failed.len()
        );
        for f in &export_stats.failed {
            eprintln!("  {f}");
        }
    }
    if !failures.is_empty() || !export_stats.failed.is_empty() {
        if failures.is_empty() {
            return Ok(ExitCode::FAILURE);
        }
        eprintln!(
            "\nFAILED: {} image(s) could not be downloaded; pages for those stories were not written:",
            failures.len()
        );
        for f in &failures {
            eprintln!("  {f}");
        }
        return Ok(ExitCode::FAILURE);
    }
    Ok(ExitCode::SUCCESS)
}

// ---------------- feed ----------------

fn parse_feed(xml: &str) -> Res<Vec<RawItem>> {
    let mut reader = quick_xml::Reader::from_str(xml);
    let mut items = Vec::new();
    let mut cur: Option<RawItem> = None;
    let mut field: Option<String> = None;
    let mut buf = String::new();
    loop {
        match reader.read_event()? {
            Event::Start(e) => {
                let name = e.name().as_ref().to_string();
                if name == "item" {
                    cur = Some(RawItem::default());
                } else if cur.is_some() && field.is_none() {
                    field = Some(name);
                    buf.clear();
                }
            }
            Event::Text(t) => {
                if field.is_some() {
                    buf.push_str(&t.xml10_content());
                }
            }
            Event::CData(t) => {
                if field.is_some() {
                    buf.push_str(&t.xml10_content());
                }
            }
            Event::GeneralRef(r) => {
                if field.is_some() {
                    if r.is_char_ref() {
                        if let Some(c) = r.resolve_char_ref()? {
                            buf.push(c);
                        }
                    } else {
                        let n = r.into_inner();
                        buf.push_str(match n.as_ref() {
                            "amp" => "&",
                            "lt" => "<",
                            "gt" => ">",
                            "quot" => "\"",
                            "apos" => "'",
                            other => return Err(format!("unknown XML entity &{other};").into()),
                        });
                    }
                }
            }
            Event::End(e) => {
                let name = e.name().as_ref().to_string();
                if name == "item" {
                    if let Some(it) = cur.take() {
                        items.push(it);
                    }
                    field = None;
                } else if field.as_deref() == Some(name.as_str()) {
                    if let Some(it) = cur.as_mut() {
                        let v = buf.trim().to_string();
                        match name.as_str() {
                            "title" => it.title = v,
                            "link" => it.link = v,
                            "guid" => it.guid = v,
                            "dc:creator" => it.creator = v,
                            "pubDate" => it.pub_date = v,
                            "atom:updated" => it.updated = v,
                            "category" => it.categories.push(v),
                            "content:encoded" => it.html = v,
                            _ => {}
                        }
                    }
                    field = None;
                }
            }
            Event::Eof => break,
            _ => {}
        }
    }
    Ok(items)
}

fn to_item(r: RawItem) -> Res<Item> {
    let post_id = r
        .guid
        .split("medium.com/p/")
        .nth(1)
        .map(|s| s.trim_end_matches('/').to_string())
        .filter(|s| !s.is_empty() && s.chars().all(|c| c.is_ascii_hexdigit()))
        .ok_or_else(|| format!("item without medium.com/p/<id> guid: {}", r.title))?;
    let medium_url = r.link.split('?').next().unwrap_or("").to_string();
    let last = medium_url.rsplit('/').next().unwrap_or("");
    let last = percent_encoding::percent_decode_str(last)
        .decode_utf8()?
        .into_owned();
    let url_slug = last
        .strip_suffix(&format!("-{post_id}"))
        .map(str::to_string)
        .unwrap_or_else(|| slugify(&r.title));
    let published = DateTime::parse_from_rfc2822(&r.pub_date)?.with_timezone(&Utc);
    let updated = if r.updated.is_empty() {
        None
    } else {
        Some(DateTime::parse_from_rfc3339(&r.updated)?.with_timezone(&Utc))
    };
    Ok(Item {
        lang: detect_item_lang(&r.title, &r.html),
        post_id,
        title: r.title,
        medium_url,
        url_slug,
        published,
        updated,
        tags: r.categories,
        html: r.html,
        subtitle: None,
        source: "rss",
    })
}

fn is_thai(c: char) -> bool {
    ('\u{0E00}'..='\u{0E7F}').contains(&c)
}

/// th when the title is Thai, or when the prose (body without code blocks) is Thai.
/// Some Thai posts have all-Latin titles ("Claude Opus 4.7"); code blocks are English
/// in every language, so they are left out.
fn detect_item_lang(title: &str, html: &str) -> Lang {
    if detect_lang(title) == Lang::Th {
        return Lang::Th;
    }
    let mut prose = String::new();
    let mut rest = html;
    while let Some(i) = rest.find("<pre") {
        prose.push_str(&rest[..i]);
        rest = match rest[i..].find("</pre>") {
            Some(j) => &rest[i + j + 6..],
            None => "",
        };
    }
    prose.push_str(rest);
    detect_lang(&strip_tags(&prose))
}

/// Rough tag stripper, only used for language detection.
fn strip_tags(html: &str) -> String {
    let mut out = String::with_capacity(html.len());
    let mut in_tag = false;
    for c in html.chars() {
        match c {
            '<' => in_tag = true,
            '>' => {
                in_tag = false;
                out.push(' ');
            }
            _ if !in_tag => out.push(c),
            _ => {}
        }
    }
    out
}

/// Language from the share of Thai characters among letters in title + body text:
/// >= 30% Thai -> th (Thai articles mix in many English technical terms).
fn detect_lang(title: &str) -> Lang {
    let letters = title
        .chars()
        .filter(|c| c.is_alphabetic() || is_thai(*c))
        .count();
    let thai = title.chars().filter(|c| is_thai(*c)).count();
    if letters > 0 && thai as f64 / letters as f64 >= 0.3 {
        Lang::Th
    } else {
        Lang::En
    }
}

/// Thai-safe slug: keep letters, digits and Thai characters (incl. combining vowel/tone marks).
fn slugify(text: &str) -> String {
    let mut out = String::new();
    let mut dash = false;
    for c in text.chars().flat_map(char::to_lowercase) {
        if c == '\'' || c == '\u{2019}' {
            continue;
        }
        let keep = c.is_alphanumeric()
            || (is_thai(c) && !matches!(c, '\u{0E3F}' | '\u{0E4F}' | '\u{0E5A}' | '\u{0E5B}'));
        if keep {
            if dash && !out.is_empty() {
                out.push('-');
            }
            dash = false;
            out.push(c);
        } else {
            dash = true;
        }
    }
    out
}

fn toml_dt(d: &DateTime<Utc>) -> Res<toml::value::Datetime> {
    Ok(d.to_rfc3339_opts(SecondsFormat::Secs, true).parse()?)
}

// ---------------- pairing ----------------

/// Bootstrap pairing (only used when source/pairs.json does not exist yet):
/// nearest pubDate of the opposite language, at most 24h apart.
fn auto_pair(items: &[&Item]) -> BTreeMap<String, Pair> {
    let mut cands = Vec::new();
    for e in items.iter().filter(|i| i.lang == Lang::En) {
        for t in items.iter().filter(|i| i.lang == Lang::Th) {
            let d = (e.published - t.published).num_seconds().abs();
            if d <= 24 * 3600 {
                cands.push((d, *e, *t));
            }
        }
    }
    cands.sort_by(|a, b| a.0.cmp(&b.0).then_with(|| a.1.post_id.cmp(&b.1.post_id)));
    let mut used = HashSet::new();
    let mut pairs = BTreeMap::new();
    for (_, e, t) in cands {
        if used.contains(&e.post_id) || used.contains(&t.post_id) {
            continue;
        }
        used.insert(e.post_id.clone());
        used.insert(t.post_id.clone());
        pairs.insert(
            e.post_id.clone(),
            Pair {
                en: e.post_id.clone(),
                th: t.post_id.clone(),
            },
        );
    }
    pairs
}

/// source/pairs.json is authoritative once it exists: nothing is added automatically,
/// possible new pairs are only listed (see print_pair_candidates).
/// Max distance between twins for automatic pairing of new stories.
const AUTO_PAIR_MAX_SECS: i64 = 2 * 3600;

/// Medium image ids in a post ("1*AbC..."). Twins are published with the same pictures.
fn image_ids(html: &str) -> HashSet<&str> {
    html.split(['/', '"', '?'])
        .filter(|p| {
            p.split_once('*')
                .is_some_and(|(n, id)| matches!(n, "0" | "1" | "2") && id.len() > 10)
        })
        .collect()
}

/// New TH/EN twins that can be paired without a human: both stories are new (no slug yet),
/// unpaired, opposite language, at most `max_secs` apart, and each is the other's only candidate.
/// With several candidates, only those that share a picture count.
fn unambiguous_pairs<'a>(
    items: &[&'a Item],
    known: &HashSet<String>,
    max_secs: i64,
) -> Vec<(&'a Item, &'a Item, i64)> {
    let fresh: Vec<&Item> = items
        .iter()
        .copied()
        .filter(|i| !known.contains(&i.post_id))
        .collect();
    let gap = |a: &Item, b: &Item| (a.published - b.published).num_seconds().abs();
    let only_twin = |a: &Item| -> Option<&'a Item> {
        let mut near: Vec<&Item> = fresh
            .iter()
            .copied()
            .filter(|b| b.lang != a.lang && gap(a, b) <= max_secs)
            .collect();
        if near.len() > 1 {
            let mine = image_ids(&a.html);
            near.retain(|b| !mine.is_disjoint(&image_ids(&b.html)));
        }
        (near.len() == 1).then(|| near[0])
    };
    fresh
        .iter()
        .copied()
        .filter(|i| i.lang == Lang::En)
        .filter_map(|e| {
            let t = only_twin(e)?;
            (only_twin(t)?.post_id == e.post_id).then(|| (e, t, gap(e, t)))
        })
        .collect()
}

fn resolve_pairs(
    root: &Path,
    items: &[Item],
    known: &HashSet<String>,
    force: bool,
    report: &mut Report,
) -> Res<BTreeMap<String, Pair>> {
    let file = root.join("source").join("pairs.json");
    if file.exists() {
        let mut pairs: BTreeMap<String, Pair> = serde_json::from_str(&fs::read_to_string(&file)?)?;
        println!(
            "pairs.json: existing file is authoritative ({} pairs)",
            pairs.len()
        );
        let paired: HashSet<&str> = pairs
            .values()
            .flat_map(|p| [p.en.as_str(), p.th.as_str()])
            .collect();
        let unpaired: Vec<&Item> = items
            .iter()
            .filter(|i| !paired.contains(i.post_id.as_str()))
            .collect();
        let new_pairs = unambiguous_pairs(&unpaired, known, AUTO_PAIR_MAX_SECS);
        if !new_pairs.is_empty() {
            for (e, t, dt) in &new_pairs {
                println!(
                    "pairs.json: auto-added unambiguous pair en {} th {} (dt={dt}s)",
                    e.post_id, t.post_id
                );
                pairs.insert(
                    e.post_id.clone(),
                    Pair {
                        en: e.post_id.clone(),
                        th: t.post_id.clone(),
                    },
                );
            }
            // append-only update of an importer-managed file: existing entries are kept as they are
            fs::write(&file, serde_json::to_string_pretty(&pairs)? + "\n")?;
            report.written.push("source/pairs.json".into());
        }
        return Ok(pairs);
    }
    let all: Vec<&Item> = items.iter().collect();
    let pairs = auto_pair(&all);
    let s = serde_json::to_string_pretty(&pairs)? + "\n";
    write_tracked(root, &file, &s, force, report)?;
    println!(
        "pairs.json: created with {} auto pairs (nearest pubDate, <= 24h)",
        pairs.len()
    );
    Ok(pairs)
}

fn should_hold(
    s: &(String, Option<&Item>, Option<&Item>),
    known: &HashSet<String>,
    now: DateTime<Utc>,
    minutes: i64,
) -> bool {
    if minutes <= 0 || known.contains(&s.0) || (s.1.is_some() && s.2.is_some()) {
        return false;
    }
    let it = s.1.or(s.2).unwrap();
    (now - it.published).num_minutes() < minutes
}

/// List possible EN/TH twins among stories that have no pair (opposite language, <= 7 days apart).
fn print_pair_candidates(singles: &[&Item]) {
    let mut c = Vec::new();
    for e in singles.iter().filter(|i| i.lang == Lang::En) {
        for t in singles.iter().filter(|i| i.lang == Lang::Th) {
            let d = (e.published - t.published).num_seconds().abs();
            if d <= 7 * 24 * 3600 {
                c.push((d, *e, *t));
            }
        }
    }
    c.sort_by_key(|a| a.0);
    if c.is_empty() {
        println!("pair candidates among unpaired stories (opposite language, <= 7 days): none");
        return;
    }
    println!(
        "pair candidates among unpaired stories (NOT applied; add to source/pairs.json to pair):"
    );
    for (d, e, t) in c {
        println!(
            "  dt={:.1}h  en {} {}  |  th {} {}",
            d as f64 / 3600.0,
            e.post_id,
            e.title,
            t.post_id,
            t.title
        );
    }
}

// ---------------- slugs ----------------

/// ASCII slug from the Latin words of a (Thai) title: runs of [a-z0-9], lowercased,
/// joined with "-", cut at 60 characters on a word boundary.
fn ascii_slug(title: &str) -> String {
    let mut out = String::new();
    for tok in title
        .split(|c: char| !c.is_ascii_alphanumeric())
        .filter(|t| !t.is_empty())
        .map(|t| t.to_ascii_lowercase())
    {
        if out.len() + tok.len() + 1 > 60 && !out.is_empty() {
            break;
        }
        if !out.is_empty() {
            out.push('-');
        }
        out.push_str(&tok);
    }
    out
}

/// source/slugs.json { "<storyId>": "<slug>" } is authoritative: existing entries never change,
/// new stories get a slug and are appended, so URLs stay stable across re-imports.
/// Rule for new stories:
///   1. story has an English version -> English Medium URL slug minus the post id
///   2. Thai only -> ascii_slug(title); if it has fewer than 3 words or 8 characters
///      (too vague to be unique, e.g. "ai-agent"), append "-<postId>"
///   3. on collision with an existing slug, append "-<postId>"
fn resolve_slugs(
    root: &Path,
    stories: &[(String, Option<&Item>, Option<&Item>)],
    force: bool,
    report: &mut Report,
) -> Res<BTreeMap<String, String>> {
    let file = root.join("source").join("slugs.json");
    let mut map: BTreeMap<String, String> = if file.exists() {
        serde_json::from_str(&fs::read_to_string(&file)?)?
    } else {
        BTreeMap::new()
    };
    let mut used: HashSet<String> = map.values().cloned().collect();
    let mut added = 0;
    for (sid, en, th) in stories {
        if map.contains_key(sid) {
            continue;
        }
        // a Thai-only story that later got a Medium EN twin keeps its URL (and its folder,
        // where a hand translation may be replaced by the Medium EN version)
        if let Some(old) = th.and_then(|t| map.get(&t.post_id).cloned()) {
            println!(
                "slugs.json: story {sid} keeps the slug of its Thai story {}: {old}",
                th.unwrap().post_id
            );
            map.insert(sid.clone(), old);
            added += 1;
            continue;
        }
        let mut slug = match (en, th) {
            (Some(e), _) if e.url_slug.is_ascii() && !e.url_slug.is_empty() => e.url_slug.clone(),
            (Some(e), _) => ascii_slug(&e.title),
            (None, Some(t)) => ascii_slug(&t.title),
            _ => unreachable!(),
        };
        if slug.split('-').filter(|w| !w.is_empty()).count() < 3 || slug.len() < 8 {
            slug = if slug.is_empty() {
                sid.clone()
            } else {
                format!("{slug}-{sid}")
            };
        }
        if used.contains(&slug) {
            slug = format!("{slug}-{sid}");
        }
        used.insert(slug.clone());
        map.insert(sid.clone(), slug);
        added += 1;
    }
    if !file.exists() {
        let s = serde_json::to_string_pretty(&map)? + "\n";
        write_tracked(root, &file, &s, force, report)?;
    } else if added > 0 {
        // append-only update of an importer-managed file: existing slugs never change
        fs::write(&file, serde_json::to_string_pretty(&map)? + "\n")?;
        report.written.push("source/slugs.json".into());
    }
    println!("slugs.json: {} slugs ({added} new)", map.len());
    Ok(map)
}

// ---------------- export source ----------------

#[derive(Default)]
struct ExportStats {
    files: usize,
    drafts: usize,
    skipped: usize,
    failed: Vec<String>,
}

enum ExportOutcome {
    Item(Box<Item>),
    Skip(String),
}

fn has_class(h: &Handle, class: &str) -> bool {
    attr(h, "class").is_some_and(|c| c.split_whitespace().any(|x| x == class))
}

fn find_first(h: &Handle, pred: &dyn Fn(&Handle) -> bool) -> Option<Handle> {
    for c in h.children.borrow().iter() {
        if pred(c) {
            return Some(c.clone());
        }
        if let Some(x) = find_first(c, pred) {
            return Some(x);
        }
    }
    None
}

fn find_all(h: &Handle, pred: &dyn Fn(&Handle) -> bool, out: &mut Vec<Handle>) {
    for c in h.children.borrow().iter() {
        if pred(c) {
            out.push(c.clone());
        }
        find_all(c, pred, out);
    }
}

fn norm_ws(s: &str) -> String {
    s.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn parse_export_file(path: &Path, args: &Args, prefix: &str) -> Res<ExportOutcome> {
    let html = fs::read_to_string(path)?;
    let dom = html5ever::parse_document(RcDom::default(), ParseOpts::default()).one(html);
    let doc = dom.document.clone();

    let title = find_first(&doc, &|n| {
        el_name(n) == Some("h1") && has_class(n, "p-name")
    })
    .or_else(|| find_first(&doc, &|n| el_name(n) == Some("title")))
    .map(|n| norm_ws(&text_of(&n)))
    .filter(|t| !t.is_empty())
    .ok_or("no title")?;
    let subtitle = find_first(&doc, &|n| {
        el_name(n) == Some("section") && attr(n, "data-field").as_deref() == Some("subtitle")
    })
    .map(|n| norm_ws(&text_of(&n)))
    .filter(|t| !t.is_empty());

    let author = find_first(&doc, &|n| {
        el_name(n) == Some("a") && has_class(n, "p-author")
    });
    let (author_name, author_href) = match &author {
        Some(a) => (norm_ws(&text_of(a)), attr(a, "href").unwrap_or_default()),
        None => (String::new(), String::new()),
    };
    let expected_href = format!("https://medium.com/@{}", args.author_handle);
    if author_name != args.author_name || author_href.trim_end_matches('/') != expected_href {
        return Ok(ExportOutcome::Skip(format!(
            "author {author_name:?} {author_href}"
        )));
    }

    let Some(published) = find_first(&doc, &|n| {
        el_name(n) == Some("time") && has_class(n, "dt-published")
    })
    .and_then(|n| attr(&n, "datetime")) else {
        return Ok(ExportOutcome::Skip(
            "no dt-published, not a published post".into(),
        ));
    };
    let published = DateTime::parse_from_rfc3339(&published)?.with_timezone(&Utc);

    let canonical = find_first(&doc, &|n| {
        el_name(n) == Some("a") && has_class(n, "p-canonical")
    })
    .and_then(|n| attr(&n, "href"))
    .ok_or("no canonical link")?;
    let medium_url = canonical.split('?').next().unwrap_or("").to_string();
    if !medium_url.starts_with(prefix) {
        return Ok(ExportOutcome::Skip(format!(
            "canonical not under {prefix}: {medium_url}"
        )));
    }
    let hex_suffix = |s: &str| -> Option<String> {
        let id = s.rsplit('-').next()?;
        (id.len() >= 10 && id.chars().all(|c| c.is_ascii_hexdigit())).then(|| id.to_string())
    };
    let stem = path
        .file_stem()
        .unwrap_or_default()
        .to_string_lossy()
        .into_owned();
    let post_id = hex_suffix(&medium_url)
        .or_else(|| hex_suffix(&stem))
        .ok_or("no post id")?;
    let last = medium_url.rsplit('/').next().unwrap_or("");
    let last = percent_encoding::percent_decode_str(last)
        .decode_utf8()?
        .into_owned();
    let url_slug = last
        .strip_suffix(&format!("-{post_id}"))
        .map(str::to_string)
        .unwrap_or_default();

    let mut tags = Vec::new();
    let mut tag_nodes = Vec::new();
    find_all(
        &doc,
        &|n| el_name(n) == Some("a") && has_class(n, "p-tag"),
        &mut tag_nodes,
    );
    for t in &tag_nodes {
        if let Some(h) = attr(t, "href")
            && let Some(slug) = h.split("/tag/").nth(1)
        {
            tags.push(slug.trim_end_matches('/').to_string());
        }
    }

    let body = find_first(&doc, &|n| {
        el_name(n) == Some("section") && attr(n, "data-field").as_deref() == Some("body")
    })
    .ok_or("no body section")?;

    // the title paragraph: dropped when it repeats the title (as the RSS feed does)
    if let Some(t) = find_first(&body, &|n| has_class(n, "graf--title"))
        && norm_ws(&text_of(&t)) == title
    {
        detach(&t);
    }
    // the divider of the first section is decoration; later dividers are section breaks (<hr>)
    if let Some(first) = find_first(&body, &|n| {
        el_name(n) == Some("section") && has_class(n, "section--first")
    }) && let Some(d) = find_first(&first, &|n| {
        el_name(n) == Some("div") && has_class(n, "section-divider")
    }) {
        detach(&d);
    }
    // images: same Medium CDN rendition as the RSS feed (max/1024 -> fit:1024)
    let mut imgs = Vec::new();
    find_all(&body, &|n| el_name(n) == Some("img"), &mut imgs);
    for i in &imgs {
        let src = attr(i, "src").unwrap_or_default();
        let id = attr(i, "data-image-id")
            .unwrap_or_else(|| src.rsplit('/').next().unwrap_or("").to_string());
        let alt = attr(i, "alt").unwrap_or_default();
        set_attrs(
            i,
            vec![
                mk_attr(
                    "src",
                    &format!("https://cdn-images-1.medium.com/max/1024/{id}"),
                ),
                mk_attr("alt", &alt),
            ],
        );
    }
    // code block language -> data-lang, only when the author set it explicitly
    // (data-code-block-mode="2"; mode "1" is Medium's auto-detection and often wrong)
    let mut pres = Vec::new();
    find_all(&body, &|n| el_name(n) == Some("pre"), &mut pres);
    for p in &pres {
        let explicit = attr(p, "data-code-block-mode").as_deref() == Some("2");
        let lang = attr(p, "data-code-block-lang").filter(|_| explicit);
        set_attrs(
            p,
            lang.map(|l| vec![mk_attr("data-lang", &l)])
                .unwrap_or_default(),
        );
    }

    let mut out = Vec::new();
    let opts = SerializeOpts {
        traversal_scope: TraversalScope::ChildrenOnly(None),
        ..Default::default()
    };
    serialize(&mut out, &SerializableHandle::from(body.clone()), opts)?;
    let body_html = String::from_utf8(out)?;
    drop(dom);

    Ok(ExportOutcome::Item(Box::new(Item {
        post_id,
        lang: detect_item_lang(&title, &body_html),
        title,
        medium_url,
        url_slug,
        published,
        updated: None,
        tags,
        html: body_html,
        subtitle,
        source: "export",
    })))
}

fn detach(node: &Handle) {
    let parent = node.parent.take().and_then(|w| w.upgrade());
    if let Some(p) = parent {
        remove_child(&p, node);
    }
}

// ---------------- HTML ----------------

#[derive(Clone, Debug)]
struct ImgRef {
    id: String,
    seg: String,
    ext: String,
    alt: String,
    original_url: String,
}

struct Processed {
    headline: Option<String>,
    // keep the RcDom alive: dropping it empties every descendant node
    _dom: RcDom,
    root: Handle,
    deck: Option<String>,
    headings: Vec<Heading>,
    image_nodes: Vec<Handle>,
    images: Vec<ImgRef>,
    cover_index: Option<usize>,
}

fn sanitize(html: &str) -> String {
    let tags: HashSet<&str> = [
        "p",
        "h1",
        "h2",
        "h3",
        "h4",
        "figure",
        "figcaption",
        "img",
        "pre",
        "br",
        "blockquote",
        "ul",
        "ol",
        "li",
        "a",
        "strong",
        "em",
        "b",
        "i",
        "u",
        "s",
        "code",
        "sup",
        "sub",
        "hr",
        "iframe",
    ]
    .into_iter()
    .collect();
    let clean_content: HashSet<&str> = [
        "script", "style", "object", "noscript", "template", "svg", "math", "textarea", "select",
    ]
    .into_iter()
    .collect();
    let schemes: HashSet<&str> = ["http", "https", "mailto"].into_iter().collect();
    ammonia::Builder::empty()
        .tags(tags)
        .clean_content_tags(clean_content)
        .add_tag_attributes("a", &["href"])
        .add_tag_attributes("img", &["src", "alt", "width", "height"])
        .add_tag_attributes("iframe", &["src", "width", "height"])
        .add_tag_attributes("pre", &["data-lang"])
        .attribute_filter(|el, at, v| {
            // only YouTube embeds survive (Medium exports video embeds as YouTube iframes)
            if el == "iframe" && at == "src" && !v.starts_with("https://www.youtube.com/embed/") {
                None
            } else {
                Some(v.into())
            }
        })
        .url_schemes(schemes)
        .url_relative(ammonia::UrlRelative::PassThrough)
        .link_rel(None)
        .strip_comments(true)
        .clean(html)
        .to_string()
}

fn el_name(h: &Handle) -> Option<&str> {
    match &h.data {
        NodeData::Element { name, .. } => Some(&name.local),
        _ => None,
    }
}

fn attr(h: &Handle, key: &str) -> Option<String> {
    match &h.data {
        NodeData::Element { attrs, .. } => attrs
            .borrow()
            .iter()
            .find(|a| &*a.name.local == key)
            .map(|a| a.value.to_string()),
        _ => None,
    }
}

fn mk_attr(key: &str, value: &str) -> Attribute {
    Attribute {
        name: QualName::new(None, ns!(), LocalName::from(key)),
        value: value.into(),
    }
}

fn set_attrs(h: &Handle, list: Vec<Attribute>) {
    if let NodeData::Element { attrs, .. } = &h.data {
        *attrs.borrow_mut() = list;
    }
}

fn set_img_attrs(h: &Handle, src: &str, alt: &str, w: u32, ht: u32) {
    set_attrs(
        h,
        vec![
            mk_attr("src", src),
            mk_attr("alt", alt),
            mk_attr("width", &w.to_string()),
            mk_attr("height", &ht.to_string()),
        ],
    );
}

fn text_of(h: &Handle) -> String {
    let mut s = String::new();
    fn go(h: &Handle, s: &mut String) {
        match &h.data {
            NodeData::Text { contents } => s.push_str(&contents.borrow()),
            NodeData::Element { name, .. } if name.local == local_name!("br") => s.push('\n'),
            _ => {}
        }
        for c in h.children.borrow().iter() {
            go(c, s);
        }
    }
    go(h, &mut s);
    s
}

fn walk(h: &Handle, f: &mut dyn FnMut(&Handle)) {
    let kids: Vec<Handle> = h.children.borrow().clone();
    for c in &kids {
        f(c);
        walk(c, f);
    }
}

fn remove_child(parent: &Handle, child: &Handle) {
    parent
        .children
        .borrow_mut()
        .retain(|c| !Rc::ptr_eq(c, child));
}

fn img_ref(src: &str, alt: &str) -> ImgRef {
    let seg = src
        .split('?')
        .next()
        .unwrap_or("")
        .rsplit('/')
        .next()
        .unwrap_or("")
        .to_string();
    let (id, ext) = match seg.rfind('.') {
        Some(i) => (seg[..i].to_string(), seg[i + 1..].to_ascii_lowercase()),
        None => (seg.clone(), String::new()),
    };
    ImgRef {
        id,
        seg,
        ext,
        alt: alt.to_string(),
        original_url: src.to_string(),
    }
}

fn process_html(html: &str, title: &str) -> Processed {
    let clean = sanitize(html);
    let dom = parse_fragment(
        RcDom::default(),
        ParseOpts::default(),
        QualName::new(None, ns!(html), local_name!("body")),
        vec![],
        false,
    )
    .one(clean);
    // fragment parsing puts the nodes under a single <html> element
    let root = dom.document.children.borrow()[0].clone();

    // tracking pixels (also any image left without src)
    let mut doomed: Vec<(Handle, Handle)> = Vec::new();
    collect_pixels(&root, &mut doomed);
    for (p, c) in doomed {
        remove_child(&p, &c);
    }
    let mut empties: Vec<Handle> = Vec::new();
    find_all(
        &root,
        &|n| el_name(n) == Some("iframe") && attr(n, "src").is_none(),
        &mut empties,
    );
    for n in &empties {
        detach(n);
    }
    let mut figs: Vec<Handle> = Vec::new();
    find_all(&root, &|n| el_name(n) == Some("figure"), &mut figs);
    for f in &figs {
        let has_media =
            find_first(f, &|n| matches!(el_name(n), Some("img") | Some("iframe"))).is_some();
        if !has_media && text_of(f).trim().is_empty() {
            detach(f);
        }
    }
    root.children.borrow_mut().retain(
        |c| !matches!(&c.data, NodeData::Text { contents } if contents.borrow().trim().is_empty()),
    );

    let elements = |r: &Handle| -> Vec<Handle> {
        r.children
            .borrow()
            .iter()
            .filter(|c| el_name(c).is_some())
            .cloned()
            .collect()
    };

    // headline: Medium's title field is often a shortened form of the headline paragraph.
    // A leading heading whose text starts with the title and is longer is the full headline:
    // kept verbatim in extra.headline and removed from the body (it is not a deck).
    let mut headline = None;
    if let Some(first) = elements(&root).first()
        && matches!(
            el_name(first),
            Some("h1") | Some("h2") | Some("h3") | Some("h4")
        )
    {
        let t = norm_ws(&text_of(first));
        let short = norm_ws(title);
        let short = short.trim_end_matches([':', '.', '!', '?', '\u{2026}', ' ']);
        if !short.is_empty() && t.len() > norm_ws(title).len() && t.starts_with(short) {
            headline = Some(t);
            remove_child(&root, first);
        }
    }

    // deck: first block before the first <figure>, if it is a short p or h3
    let mut deck = None;
    let blocks = elements(&root);
    let first_fig = blocks.iter().position(|b| el_name(b) == Some("figure"));
    if let (Some(first), Some(fi)) = (blocks.first(), first_fig)
        && fi > 0
        && matches!(el_name(first), Some("p") | Some("h3"))
    {
        let t = text_of(first).trim().to_string();
        if !t.is_empty() && t.chars().count() <= DECK_MAX_CHARS {
            deck = Some(t);
            remove_child(&root, first);
        }
    }

    // headings
    let mut headings = Vec::new();
    let mut used = HashSet::new();
    walk(&root, &mut |n| {
        let level = match el_name(n) {
            Some("h3") => 3,
            Some("h4") => 4,
            _ => return,
        };
        let text = text_of(n).split_whitespace().collect::<Vec<_>>().join(" ");
        let base = {
            let s = slugify(&text);
            if s.is_empty() {
                "section".to_string()
            } else {
                s
            }
        };
        let mut id = base.clone();
        let mut k = 2;
        while used.contains(&id) {
            id = format!("{base}-{k}");
            k += 1;
        }
        used.insert(id.clone());
        set_attrs(n, vec![mk_attr("id", &id)]);
        headings.push(Heading { id, level, text });
    });

    // images, document order; cover = first image inside the first top-level figure
    let mut image_nodes = Vec::new();
    walk(&root, &mut |n| {
        if el_name(n) == Some("img") && attr(n, "src").is_some() {
            image_nodes.push(n.clone());
        }
    });
    let images: Vec<ImgRef> = image_nodes
        .iter()
        .map(|n| {
            img_ref(
                &attr(n, "src").unwrap(),
                &attr(n, "alt").unwrap_or_default(),
            )
        })
        .collect();
    let mut cover_index = None;
    if let Some(fig) = elements(&root)
        .into_iter()
        .find(|b| el_name(b) == Some("figure"))
    {
        let mut first_img: Option<Handle> = None;
        walk(&fig, &mut |n| {
            if first_img.is_none() && el_name(n) == Some("img") && attr(n, "src").is_some() {
                first_img = Some(n.clone());
            }
        });
        if let Some(fi) = first_img {
            cover_index = image_nodes.iter().position(|n| Rc::ptr_eq(n, &fi));
        }
    }

    Processed {
        headline,
        _dom: dom,
        root,
        deck,
        headings,
        image_nodes,
        images,
        cover_index,
    }
}

fn collect_pixels(h: &Handle, out: &mut Vec<(Handle, Handle)>) {
    for c in h.children.borrow().iter() {
        if el_name(c) == Some("img") {
            let src = attr(c, "src").unwrap_or_default();
            if src.is_empty() || src.contains("medium.com/_/stat") {
                out.push((h.clone(), c.clone()));
                continue;
            }
        }
        collect_pixels(c, out);
    }
}

const BLOCK_START: &[&str] = &[
    "p",
    "h1",
    "h2",
    "h3",
    "h4",
    "figure",
    "ul",
    "ol",
    "blockquote",
    "pre",
    "hr",
    "iframe",
];

/// Serialize the body as one line of raw HTML that Zola passes through untouched:
/// - one CommonMark HTML block (starts with a block tag, contains no blank line),
/// - no Zola shortcode delimiters ({{ {% {#).
fn serialize_body(root: &Handle) -> Res<String> {
    let first_ok = root
        .children
        .borrow()
        .iter()
        .find(|c| !matches!(&c.data, NodeData::Text { contents } if contents.borrow().trim().is_empty()))
        .and_then(el_name)
        .map(|n| BLOCK_START.contains(&n))
        .unwrap_or(true);
    let mut out = Vec::new();
    let opts = SerializeOpts {
        traversal_scope: TraversalScope::ChildrenOnly(None),
        ..Default::default()
    };
    serialize(&mut out, &SerializableHandle::from(root.clone()), opts)?;
    let mut s = String::from_utf8(out)?;
    s = s
        .replace("\r\n", "\n")
        .replace('\r', "\n")
        .replace('\n', "&#10;");
    s = s
        .replace("{{", "&#123;{")
        .replace("{%", "&#123;%")
        .replace("{#", "&#123;#");
    if !first_ok {
        s = format!("<div>{s}</div>");
    }
    Ok(s)
}

fn count_words(seg: &icu_segmenter::WordSegmenterBorrowed<'static>, text: &str) -> u32 {
    let mut n = 0;
    let it = seg.segment_str(text).iter_with_word_type();
    // the word type returned with a breakpoint describes the segment that ends there
    for (_, wt) in it {
        if wt.is_word_like() {
            n += 1;
        }
    }
    n
}

// ---------------- images ----------------

fn http_get(url: &str) -> Res<(Vec<u8>, String)> {
    let agent: ureq::Agent = ureq::Agent::config_builder()
        .timeout_global(Some(Duration::from_secs(60)))
        .build()
        .into();
    get_with(&agent, url)
}

fn get_with(agent: &ureq::Agent, url: &str) -> Res<(Vec<u8>, String)> {
    let mut resp = agent.get(url).header("User-Agent", UA).call()?;
    let ct = resp
        .headers()
        .get("content-type")
        .and_then(|v| v.to_str().ok())
        .unwrap_or("")
        .split(';')
        .next()
        .unwrap_or("")
        .trim()
        .to_string();
    let body = resp
        .body_mut()
        .with_config()
        .limit(MAX_IMAGE_BYTES)
        .read_to_vec()?;
    Ok((body, ct))
}

fn fetch_image(agent: &ureq::Agent, url: &str) -> Res<(Vec<u8>, String)> {
    let mut last = String::new();
    for attempt in 1..=2 {
        match get_with(agent, url) {
            Ok((b, ct)) if ct.starts_with("image/") && !b.is_empty() => return Ok((b, ct)),
            Ok((_, ct)) => last = format!("not an image ({ct})"),
            Err(e) => last = e.to_string(),
        }
        if attempt == 1 {
            sleep(Duration::from_secs(1));
        }
    }
    Err(format!("{url}: {last}").into())
}

fn file_stem(id: &str) -> String {
    // '*' is not filename/URL friendly; Medium ids otherwise use [A-Za-z0-9_-]
    id.replace('*', "_")
}

fn ext_for(r: &ImgRef, ct: &str) -> String {
    if !r.ext.is_empty() {
        return r.ext.clone();
    }
    match ct {
        "image/png" => "png",
        "image/jpeg" => "jpg",
        "image/gif" => "gif",
        "image/webp" => "webp",
        _ => "bin",
    }
    .to_string()
}

fn ensure_image(
    agent: &ureq::Agent,
    dir: &Path,
    r: &ImgRef,
    is_cover: bool,
    force: bool,
    report: &mut Report,
) -> Res<(String, u32, u32)> {
    fs::create_dir_all(dir)?;
    let stem = file_stem(&r.id);
    if !force {
        let mut existing: Vec<String> = fs::read_dir(dir)?
            .filter_map(|e| e.ok())
            .map(|e| e.file_name().to_string_lossy().into_owned())
            .filter(|f| f.rsplit_once('.').map(|(s, _)| s) == Some(stem.as_str()))
            .collect();
        existing.sort();
        if let Some(f) = existing.into_iter().next() {
            let bytes = fs::read(dir.join(&f))?;
            let sz = imagesize::blob_size(&bytes).map_err(|e| format!("{f}: {e}"))?;
            report.reused += 1;
            return Ok((f, sz.width as u32, sz.height as u32));
        }
    }
    let mut urls = Vec::new();
    if is_cover {
        urls.push(format!(
            "https://cdn-images-1.medium.com/v2/resize:fit:1600/{}",
            r.seg
        ));
    }
    urls.push(r.original_url.clone()); // 301 -> /v2/resize:fit:1024/<seg>
    let mut errors = Vec::new();
    for u in &urls {
        sleep(IMAGE_DELAY);
        match fetch_image(agent, u) {
            Ok((bytes, ct)) => {
                let sz = imagesize::blob_size(&bytes).map_err(|e| format!("{u}: {e}"))?;
                let file = format!("{stem}.{}", ext_for(r, &ct));
                fs::write(dir.join(&file), &bytes)?;
                report.downloaded += 1;
                return Ok((file, sz.width as u32, sz.height as u32));
            }
            Err(e) => errors.push(e.to_string()),
        }
    }
    Err(format!("image download failed: {}", errors.join(" | ")).into())
}

// ---------------- writing ----------------

fn render_page(fm: &FrontMatter, body: &str) -> Res<String> {
    Ok(format!("+++\n{}+++\n\n{}\n", toml::to_string(fm)?, body))
}

/// For a post known only from the export: takes over what the feed told us earlier (update time,
/// tag order). True when the page on disk was written from the feed and is still right about its
/// twin, so it must stay as it is.
fn keep_feed_version(fm: &mut FrontMatter, body: &str, disk: &str) -> bool {
    let old = disk
        .strip_prefix("+++\n")
        .and_then(|r| r.split_once("\n+++\n"))
        .and_then(|(f, _)| toml::from_str::<FrontMatter>(f).ok());
    let Some(old) = old.filter(|o| o.updated.is_some() && o.extra.post_id == fm.extra.post_id)
    else {
        return false;
    };
    fm.updated = old.updated;
    fm.taxonomies.tags = old.taxonomies.tags.clone();
    let same = render_page(fm, body).is_ok_and(|p| p == disk);
    let same_twin = old.extra.twin_slug == fm.extra.twin_slug
        && old.extra.twin_post_id == fm.extra.twin_post_id;
    if !same && same_twin {
        println!(
            "  kept  {} (the feed had a newer version than the export)",
            fm.slug
        );
    }
    same || same_twin
}

/// True when the feed has a newer edit of this post than the page on disk. A page that differs
/// without a newer edit time was changed by hand or by a new importer: that still needs a human.
fn edited_on_medium(fm: &FrontMatter, disk: &str) -> bool {
    let time = |f: &FrontMatter| {
        f.updated
            .as_ref()
            .unwrap_or(&f.date)
            .to_string()
            .parse::<DateTime<Utc>>()
            .ok()
    };
    let old = disk
        .strip_prefix("+++\n")
        .and_then(|r| r.split_once("\n+++\n"))
        .and_then(|(f, _)| toml::from_str::<FrontMatter>(f).ok())
        .filter(|o| o.extra.post_id == fm.extra.post_id);
    match (time(fm), old.as_ref().and_then(time)) {
        (Some(new), Some(old)) => new > old,
        _ => false,
    }
}

fn write_tracked(
    root: &Path,
    file: &Path,
    content: &str,
    force: bool,
    report: &mut Report,
) -> Res<()> {
    let rel = file
        .strip_prefix(root)
        .unwrap_or(file)
        .display()
        .to_string();
    if file.exists() {
        let cur = fs::read_to_string(file)?;
        if cur == content {
            report.unchanged.push(rel);
            return Ok(());
        }
        if !force {
            report.skipped.push(rel);
            return Ok(());
        }
    }
    if let Some(p) = file.parent() {
        fs::create_dir_all(p)?;
    }
    fs::write(file, content)?;
    report.written.push(rel);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn page_from_the_feed_survives_leaving_the_feed() {
        const FM: &str = r#"title = "t"
date = 2026-02-01T10:00:00Z
slug = "s"

[taxonomies]
tags = ["a", "b"]

[extra]
medium_url = "https://medium.com/@x/t"
post_id = "p1"
story_id = "p1"
twin_slug = ""
twin_post_id = ""
reading_minutes = 1
word_count = 1
headings = []
images = []
"#;
        let export = || toml::from_str::<FrontMatter>(FM).unwrap();
        let mut feed = export();
        feed.updated = Some("2026-02-01T10:05:00Z".parse().unwrap());
        feed.taxonomies.tags = vec!["b".into(), "a".into()];
        let disk = render_page(&feed, "<p>x</p>").unwrap();
        // Same text, or text edited on Medium after the export: the page stays.
        assert!(keep_feed_version(&mut export(), "<p>x</p>", &disk));
        assert!(keep_feed_version(&mut export(), "<p>old</p>", &disk));
        // A twin appeared: rewrite, but with the feed's metadata.
        let mut fm = export();
        fm.extra.twin_slug = "s".into();
        assert!(!keep_feed_version(&mut fm, "<p>x</p>", &disk));
        assert_eq!(fm.taxonomies.tags, ["b", "a"]);
        assert!(fm.updated.is_some());
        // A page that never came from the feed is not protected.
        let plain = render_page(&export(), "<p>x</p>").unwrap();
        assert!(!keep_feed_version(&mut export(), "<p>edited</p>", &plain));
    }

    #[test]
    fn only_a_newer_medium_edit_replaces_a_page() {
        const FM: &str = r#"title = "t"
date = 2026-02-01T10:00:00Z
updated = 2026-02-01T10:05:00Z
slug = "s"

[taxonomies]
tags = []

[extra]
medium_url = "https://medium.com/@x/t"
post_id = "p1"
story_id = "p1"
twin_slug = ""
twin_post_id = ""
reading_minutes = 1
word_count = 1
headings = []
images = []
"#;
        let old = toml::from_str::<FrontMatter>(FM).unwrap();
        let disk = render_page(&old, "<p>x</p>").unwrap();
        let mut fm = toml::from_str::<FrontMatter>(FM).unwrap();
        assert!(!edited_on_medium(&fm, &disk));
        fm.updated = Some("2026-02-01T09:00:00Z".parse().unwrap());
        assert!(!edited_on_medium(&fm, &disk));
        fm.updated = Some("2026-02-03T00:00:00Z".parse().unwrap());
        assert!(edited_on_medium(&fm, &disk));
        fm.extra.post_id = "other".into();
        assert!(!edited_on_medium(&fm, &disk));
        assert!(!edited_on_medium(&fm, "not a page"));
    }

    fn item(id: &str, lang: Lang, published: &str) -> Item {
        Item {
            post_id: id.to_string(),
            title: format!("title {id}"),
            lang,
            medium_url: format!("https://medium.com/@x/t-{id}"),
            url_slug: format!("t-{id}"),
            published: DateTime::parse_from_rfc3339(published)
                .unwrap()
                .with_timezone(&Utc),
            updated: None,
            tags: vec![],
            html: String::new(),
            subtitle: None,
            source: "rss",
        }
    }

    fn body_of(html: &str, title: &str) -> (Processed, String) {
        let pr = process_html(html, title);
        let body = serialize_body(&pr.root).unwrap();
        (pr, body)
    }

    #[test]
    fn slugify_keeps_thai_and_drops_punctuation() {
        assert_eq!(slugify("TL;DR"), "tl-dr");
        assert_eq!(
            slugify("Story one: Anthropic\u{2019}s lattice papers"),
            "story-one-anthropics-lattice-papers"
        );
        assert_eq!(
            slugify("หน้าตาแบบไหนที่ใครเห็นก็รู้ว่า AI ทำ"),
            "หน้าตาแบบไหนที่ใครเห็นก็รู้ว่า-ai-ทำ"
        );
        assert_eq!(slugify("  ?!  "), "");
    }

    #[test]
    fn ascii_slug_uses_latin_words_only() {
        assert_eq!(ascii_slug("เจาะลึก Claude Opus 4.8:"), "claude-opus-4-8");
        assert_eq!(ascii_slug("เลือกใครดีระหว่าง npm vs pnpm"), "npm-vs-pnpm");
        assert_eq!(ascii_slug("ภาษาไทยล้วน"), "");
        let long = ascii_slug(&"word ".repeat(40));
        assert!(long.len() <= 60 && !long.ends_with('-'));
    }

    #[test]
    fn language_detection() {
        assert_eq!(
            detect_item_lang("ทำไมเว็บที่ AI สร้างถึงหน้าตาเหมือนกันหมด", "<p>x</p>"),
            Lang::Th
        );
        assert_eq!(
            detect_item_lang(
                "Claude Opus 4.7",
                "<p>สรุปอัปเดตใหญ่ที่เปลี่ยน AI ให้กลายเป็นเพื่อนร่วมงาน</p>"
            ),
            Lang::Th
        );
        assert_eq!(
            detect_item_lang(
                "Why Every AI-Built UI Looks the Same",
                "<p>The causes and the debate.</p>"
            ),
            Lang::En
        );
        // code blocks do not count
        assert_eq!(
            detect_item_lang(
                "Hello",
                "<p>Plain English prose here.</p><pre>ข้อความภาษาไทยในโค้ดยาวมากมายหลายบรรทัด</pre>"
            ),
            Lang::En
        );
    }

    #[test]
    fn unambiguous_pair_rules() {
        let none = HashSet::new();
        let e = item("e1", Lang::En, "2026-12-20T18:37:34Z");
        let t = item("t1", Lang::Th, "2026-12-20T18:37:14Z");
        let pairs = unambiguous_pairs(&[&e, &t], &none, AUTO_PAIR_MAX_SECS);
        assert_eq!(pairs.len(), 1);
        assert_eq!(
            (
                pairs[0].0.post_id.as_str(),
                pairs[0].1.post_id.as_str(),
                pairs[0].2
            ),
            ("e1", "t1", 20)
        );

        // two Thai candidates: ambiguous
        let t2 = item("t2", Lang::Th, "2026-12-20T19:00:00Z");
        assert!(unambiguous_pairs(&[&e, &t, &t2], &none, AUTO_PAIR_MAX_SECS).is_empty());

        // two Thai candidates, one with the same picture: the picture decides
        let with_img = |mut i: Item, id: &str| {
            i.html = format!(r#"<img src="https://cdn-images-1.medium.com/max/1024/1*{id}.png">"#);
            i
        };
        let e_img = with_img(e.clone(), "DjKvTqppUHzeE_E6jz1VGQ");
        let t_img = with_img(t.clone(), "DjKvTqppUHzeE_E6jz1VGQ");
        let t2_img = with_img(t2.clone(), "JzsmxVgBbgyYrQJFfMPRJA");
        let pairs = unambiguous_pairs(&[&e_img, &t2_img, &t_img], &none, AUTO_PAIR_MAX_SECS);
        assert_eq!(pairs.len(), 1);
        assert_eq!(pairs[0].1.post_id, "t1");

        // more than 2h apart
        let far = item("t3", Lang::Th, "2026-12-20T21:00:00Z");
        assert!(unambiguous_pairs(&[&e, &far], &none, AUTO_PAIR_MAX_SECS).is_empty());

        // an already published story is never re-paired automatically
        let known: HashSet<String> = ["t1".to_string()].into_iter().collect();
        assert!(unambiguous_pairs(&[&e, &t], &known, AUTO_PAIR_MAX_SECS).is_empty());
    }

    #[test]
    fn thai_story_keeps_its_slug_when_an_en_twin_arrives() {
        let root = std::env::temp_dir().join(format!("kuzop-slugs-{}", std::process::id()));
        fs::create_dir_all(root.join("source")).unwrap();
        fs::write(
            root.join("source/slugs.json"),
            r#"{ "th1": "thai-story-slug" }"#,
        )
        .unwrap();
        let th = item("th1", Lang::Th, "2026-12-01T00:00:00Z");
        let en = item("en1", Lang::En, "2026-12-03T00:00:00Z");
        let stories = vec![("en1".to_string(), Some(&en), Some(&th))];
        let mut report = Report::default();
        let map = resolve_slugs(&root, &stories, false, &mut report).unwrap();
        assert_eq!(map["en1"], "thai-story-slug");
        assert_eq!(map["th1"], "thai-story-slug");
        fs::remove_dir_all(&root).unwrap();
    }

    #[test]
    fn bootstrap_auto_pair_limits_to_24h() {
        let e = item("e1", Lang::En, "2026-12-20T00:00:00Z");
        let t = item("t1", Lang::Th, "2026-12-22T00:00:00Z");
        assert!(auto_pair(&[&e, &t]).is_empty());
        let t_near = item("t2", Lang::Th, "2026-12-20T01:00:00Z");
        assert_eq!(auto_pair(&[&e, &t, &t_near]).len(), 1);
    }

    #[test]
    fn hold_young_new_singles_only() {
        let now = DateTime::parse_from_rfc3339("2026-12-21T12:00:00Z")
            .unwrap()
            .with_timezone(&Utc);
        let young = item("y", Lang::Th, "2026-12-21T11:30:00Z");
        let old = item("o", Lang::Th, "2026-12-21T09:00:00Z");
        let none = HashSet::new();
        assert!(should_hold(
            &("y".into(), None, Some(&young)),
            &none,
            now,
            120
        ));
        assert!(!should_hold(
            &("o".into(), None, Some(&old)),
            &none,
            now,
            120
        ));
        assert!(!should_hold(
            &("y".into(), None, Some(&young)),
            &none,
            now,
            0
        ));
        let known: HashSet<String> = ["y".to_string()].into_iter().collect();
        assert!(!should_hold(
            &("y".into(), None, Some(&young)),
            &known,
            now,
            120
        ));
        let en = item("e", Lang::En, "2026-12-21T11:31:00Z");
        assert!(!should_hold(
            &("e".into(), Some(&en), Some(&young)),
            &none,
            now,
            120
        ));
    }

    #[test]
    fn sanitizer_removes_tracking_scripts_and_handlers() {
        let html = r#"<figure><img src="https://cdn-images-1.medium.com/max/1024/1*abc.png" alt=""></figure><p onclick="x()">Hi <script>alert(1)</script><a href="javascript:alert(1)">bad</a> <a href="https://ok.example/">ok</a></p><img src="https://medium.com/_/stat?event=post.clientViewed" width="1" height="1" alt=""><iframe src="https://evil.example/"></iframe><iframe src="https://www.youtube.com/embed/xyz"></iframe>"#;
        let (pr, body) = body_of(html, "t");
        assert!(
            !body.contains("onclick") && !body.contains("<script") && !body.contains("javascript:")
        );
        assert!(!body.contains("_/stat") && !body.contains("evil.example"));
        assert!(
            body.contains(r#"<a href="https://ok.example/">ok</a>"#),
            "{body}"
        );
        assert!(body.contains("https://www.youtube.com/embed/xyz"));
        assert_eq!(pr.images.len(), 1);
        assert_eq!(pr.images[0].id, "1*abc");
        assert_eq!(pr.cover_index, Some(0));
    }

    #[test]
    fn heading_ids_deck_and_headline() {
        let html = "<h3>Full Title: and the rest of the headline</h3><p>Short deck line</p><figure><img src=\"https://x/1*a.png\"></figure><h3>สรุป</h3><p>x</p><h3>สรุป</h3><h4>TL;DR</h4>";
        let (pr, body) = body_of(html, "Full Title:");
        assert_eq!(
            pr.headline.as_deref(),
            Some("Full Title: and the rest of the headline")
        );
        assert_eq!(pr.deck.as_deref(), Some("Short deck line"));
        let ids: Vec<&str> = pr.headings.iter().map(|h| h.id.as_str()).collect();
        assert_eq!(ids, ["สรุป", "สรุป-2", "tl-dr"]);
        assert_eq!(pr.headings[2].level, 4);
        assert!(body.starts_with("<figure>"));
        assert!(body.contains(r#"<h3 id="สรุป-2">"#));
    }

    #[test]
    fn body_is_one_line_without_shortcodes() {
        let (_, body) = body_of("<p>a {{ b }} {% c %}</p><pre>line1\nline2</pre>", "t");
        assert!(!body.contains('\n'));
        assert!(!body.contains("{{") && !body.contains("{%"));
        assert!(body.contains("&#10;"));
    }
}
