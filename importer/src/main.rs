//! kuzop-import: import Medium RSS stories into Zola content for kuzop.com.
//!
//! Output (relative to --root, default "."):
//!   source/pairs.json                         { "<enPostId>": { "en": "<id>", "th": "<id>" } }
//!   content/posts/<slug>/index.md             Thai page (Zola default language)
//!   content/posts/<slug>/index.en.md          English page
//!   content/posts/<slug>/img/<file>           images, shared by both languages
//!   source/imported.json                      what the importer last wrote (finds hand changes)
//!   static/{,en/}posts/<slug>/index.html      redirect from an address a page has left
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
use markup5ever_rcdom::{Handle, Node, NodeData, RcDom, SerializableHandle};
use quick_xml::events::Event;
use serde::{Deserialize, Serialize};

mod ids;
mod layers;
mod markup;
mod pages;
mod pairing;
mod pictures;
mod plan;
mod translation;

use layers::{AltTexts, Layers, Outcome};
use pages::{Imported, load_pages, read_json, write_file};
use pairing::{auto_pair, print_pair_candidates, unambiguous_pairs};
use plan::{Ctx, Half, Story};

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
    /// Write a machine-readable result here (also when the import fails).
    #[arg(long)]
    report: Option<PathBuf>,
    /// Keep downloaded images here until their story is written, so a retry does not start over.
    #[arg(long)]
    image_cache: Option<PathBuf>,
}

/// Exit code when some stories were left as they are; everything else was imported.
const EXIT_PARTIAL: u8 = 3;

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

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
struct Pair {
    en: String,
    th: String,
}

// ---------------- front matter ----------------

#[derive(Serialize, Deserialize, Clone)]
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

#[derive(Serialize, Deserialize, Clone)]
struct Taxonomies {
    #[serde(default)]
    tags: Vec<String>,
}

#[derive(Serialize, Deserialize, Clone)]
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

/// Something that needs another try (`transient`) or a person. It never stops the other stories.
#[derive(Serialize, Debug, Clone)]
struct Problem {
    /// post or story id
    id: String,
    kind: &'static str,
    transient: bool,
    message: String,
}

impl Problem {
    fn new(id: &str, kind: &'static str, message: String) -> Self {
        Self {
            id: id.to_string(),
            kind,
            transient: false,
            message: norm_ws(&message),
        }
    }
}

impl std::fmt::Display for Problem {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{} ({}): {}", self.id, self.kind, self.message)
    }
}

impl std::error::Error for Problem {}

/// The result, printed as text and written as JSON with --report.
#[derive(Default, Serialize)]
struct Report {
    /// the import stopped and wrote nothing
    fatal: Option<Problem>,
    /// stories left as they are
    problems: Vec<Problem>,
    /// post and story ids that need no alert any more: on a page, in the feed or the export (also
    /// when held back), or taken down. sync.sh keeps the alert of any other story it had one for.
    settled: std::collections::BTreeSet<String>,
    /// slugs of hand translations whose Thai original changed
    outdated_translations: Vec<String>,
    written: Vec<String>,
    removed: Vec<String>,
    unchanged: usize,
    notes: Vec<String>,
    held: Vec<String>,
    /// possible twins that a person may add to source/pairs.json
    candidates: Vec<String>,
    /// pairs the importer made by itself in this run, for a person to look at
    auto_pairs: Vec<String>,
}

fn main() -> ExitCode {
    let args = Args::parse();
    if let Some(cmd) = &args.cmd {
        return translation::run(cmd).unwrap_or_else(|e| {
            eprintln!("error: {e}");
            ExitCode::FAILURE
        });
    }
    let mut report = Report::default();
    let mut code = match run(&args, &mut report) {
        Ok(()) if report.problems.is_empty() => ExitCode::SUCCESS,
        Ok(()) => ExitCode::from(EXIT_PARTIAL),
        Err(e) => {
            eprintln!("error: {e}");
            report.fatal = Some(match e.downcast::<Problem>() {
                Ok(p) => *p,
                Err(e) => Problem::new("", "import", e.to_string()),
            });
            ExitCode::FAILURE
        }
    };
    if let Some(file) = &args.report {
        let saved = serde_json::to_string_pretty(&report)
            .map_err(Into::into)
            .and_then(|s| write_file(file, (s + "\n").as_bytes()));
        if let Err(e) = saved {
            eprintln!("error: report {}: {e}", file.display());
            code = ExitCode::FAILURE;
        }
    }
    code
}

type Res<T> = Result<T, Box<dyn std::error::Error>>;

/// The feed items, or an error that says the feed cannot be used (worth another try later).
fn load_feed(args: &Args) -> Res<Vec<RawItem>> {
    let xml = match &args.feed {
        Some(p) => {
            println!("feed: {}", p.display());
            fs::read_to_string(args.root.join(p)).or_else(|_| fs::read_to_string(p))?
        }
        None => {
            let url = format!("https://medium.com/feed/@{}", args.author_handle);
            println!("feed: {url}");
            String::from_utf8(http_get(&url)?.0)?
        }
    };
    parse_feed(&xml)
}

/// A feed item that could not be read: post id when known, title, HTML.
struct BadItem {
    post_id: String,
    title: String,
    html: String,
}

fn run(args: &Args, report: &mut Report) -> Res<()> {
    let root = args.root.as_path();
    let prefix = format!("https://medium.com/@{}/", args.author_handle);

    // ---- RSS source
    let mut rss_items: Vec<Item> = Vec::new();
    let mut bad_items: Vec<BadItem> = Vec::new();
    // feed items without a body: they never become or replace a page
    let mut no_body: Vec<Item> = Vec::new();
    let mut rss_total = 0usize;
    let mut filtered = 0usize;
    if !args.no_rss {
        let feed_error = |message: String| Problem {
            transient: true,
            ..Problem::new("", "feed", message)
        };
        let raw = load_feed(args).map_err(|e| feed_error(format!("feed not usable: {e}")))?;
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
            let bad = BadItem {
                post_id: post_id_of(&r.guid).unwrap_or_default(),
                title: r.title.clone(),
                html: r.html.clone(),
            };
            match to_item(r) {
                Ok(i) if has_body(&i.html) => rss_items.push(i),
                Ok(i) => no_body.push(i),
                Err(e) => {
                    report.problems.push(Problem::new(
                        &bad.post_id,
                        "feed-item",
                        format!("\"{}\": {e}", bad.title),
                    ));
                    bad_items.push(bad);
                }
            }
        }
        if filtered == rss_total {
            return Err(feed_error(format!("no feed item is by @{}", args.author_handle)).into());
        }
        println!(
            "rss: {rss_total} items, {} kept, {filtered} skipped by author filter",
            rss_items.len() + no_body.len()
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
            match parse_export_file(&f, args, &prefix) {
                Ok(ExportOutcome::Item(it)) => export_items.push(*it),
                Ok(ExportOutcome::Skip(why)) => {
                    export_stats.skipped += 1;
                    println!("skip export ({why}): {name}");
                }
                Err(e) => {
                    export_stats.failed += 1;
                    report.problems.push(Problem::new(
                        name.trim_end_matches(".html").rsplit('-').next().unwrap(),
                        "export-file",
                        format!("{name}: {e}"),
                    ));
                }
            }
        }
        println!(
            "export: {} files, {} published posts parsed, {} drafts skipped, {} skipped by filter, {} failed",
            export_stats.files,
            export_items.len(),
            export_stats.drafts,
            export_stats.skipped,
            export_stats.failed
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

    // ---- what the site has now
    let source = root.join("source");
    let layers = Layers::load(root)?;
    let old_slugs: Option<BTreeMap<String, String>> = read_json(&source.join("slugs.json"))?;
    let old_pairs: Option<BTreeMap<String, Pair>> = read_json(&source.join("pairs.json"))?;
    let (disk, broken) = load_pages(root)?;
    for (rel, e) in &broken {
        report
            .problems
            .push(Problem::new(rel, "page", format!("{rel}: {e}")));
    }
    let old_imported = Imported::load(root)?;
    let imported = old_imported.clone().unwrap_or_else(|| {
        // first run with this file: the pages are taken as the importer's own
        let mut i = Imported::default();
        for p in disk.iter().filter(|p| !p.translated) {
            let page = pages::content_hash(&p.raw);
            i.set(&p.rel(), &pages::Record { page, source: None });
        }
        i
    });
    let on_disk: HashMap<&str, &pages::DiskPage> = disk
        .iter()
        .filter(|p| !p.translated)
        .map(|p| (p.fm.extra.post_id.as_str(), p))
        .collect();
    let known: HashSet<String> = old_slugs
        .iter()
        .flat_map(|m| m.keys().cloned())
        .chain(on_disk.keys().map(|k| k.to_string()))
        .collect();

    // ---- stories taken down by hand: they stay down until --force or the record is deleted
    let taken = if args.force {
        BTreeMap::new()
    } else {
        taken_down(
            root,
            &imported,
            old_slugs.as_ref(),
            old_pairs.as_ref(),
            &on_disk,
        )
    };
    items.retain(|i| !taken.contains_key(&i.post_id));
    no_body.retain(|i| !taken.contains_key(&i.post_id));
    for (id, key) in &taken {
        report.notes.push(format!(
            "{id}: taken down (content/posts/{key} was removed), not imported; to bring it back, \
             delete its line in source/imported.json or run with --force"
        ));
    }

    // ---- feed items without a body: nothing to do when the story is already here in full
    for r in no_body {
        let changed = r.updated.unwrap_or(r.published);
        let exported = items.iter_mut().find(|i| i.post_id == r.post_id);
        let have = match on_disk.get(r.post_id.as_str()) {
            Some(p) => plan::updated(&p.fm),
            None => exported.as_ref().map(|e| e.published),
        };
        if have.is_none_or(|have| changed > have) {
            report.problems.push(Problem::new(
                &r.post_id,
                "feed-item",
                format!(
                    "\"{}\": the feed has no full text of this story (a member-only story?); \
                     what the site has was kept",
                    r.title
                ),
            ));
        } else if let Some(e) = exported {
            // metadata only the feed has
            e.updated = r.updated;
            e.tags = r.tags;
            e.source = "export+rss";
        }
    }

    // ---- stories
    if let Some(old) = &old_pairs {
        check_pairs(old, &items, &on_disk, &taken)?;
    }
    let pairs = resolve_pairs(old_pairs.as_ref(), &items, &known);
    for p in pairs.values() {
        if old_pairs.as_ref().is_none_or(|o| !o.contains_key(&p.en)) {
            let title = |id: &str| items.iter().find(|i| i.post_id == id).map(|i| &*i.title);
            report.auto_pairs.push(format!(
                "en {} {} | th {} {}",
                p.en,
                title(&p.en).unwrap_or_default(),
                p.th,
                title(&p.th).unwrap_or_default()
            ));
        }
    }
    let mut stories = build_stories(&items, &on_disk, &pairs);

    // hold back new single-language stories that are still waiting for their twin
    let now: DateTime<Utc> = std::time::SystemTime::now().into();
    stories.retain(|s| {
        if known.contains(&s.sid) || s.is_pair() {
            return true;
        }
        let half = s.main();
        let twin_unreadable = bad_items.iter().any(|b| {
            pairs
                .values()
                .any(|p| [&p.en, &p.th].contains(&&b.post_id) && [&p.en, &p.th].contains(&&half.id))
                || half.item.is_some_and(|i| {
                    pairing::same_story(
                        &pairing::Evidence::new(&i.title, &i.html),
                        &pairing::Evidence::new(&b.title, &b.html),
                    )
                })
        });
        let hold = twin_unreadable || should_hold(s, &known, now, args.hold_unpaired_minutes);
        if hold {
            let why = if twin_unreadable {
                "its twin in the feed could not be read".to_string()
            } else {
                format!(
                    "new single-language story younger than {} min, waiting for a twin",
                    args.hold_unpaired_minutes
                )
            };
            println!("held ({why}): {} {}", half.id, half.title);
            report.held.push(half.id.clone());
        }
        !hold
    });

    let mut slugs = resolve_slugs(root, old_slugs.as_ref(), &stories, report);
    stories.retain(|s| slugs.contains_key(&s.sid));

    println!("\npairs (source/pairs.json; verify topics match):");
    for s in &stories {
        if let (Some(e), Some(t)) = (&s.en, &s.th) {
            let dt = (e.published - t.published).num_seconds().abs();
            println!("  {}  dt={dt}s", s.sid);
            println!("    en {}  {}", e.id, e.title);
            println!("    th {}  {}", t.id, t.title);
        }
    }
    let singles: Vec<&Half> = stories
        .iter()
        .filter(|s| !s.is_pair())
        .map(|s| s.main())
        .collect();
    report.candidates = print_pair_candidates(&singles);

    // ---- plan every story, then write
    let ctx = Ctx {
        root,
        force: args.force,
        cache: args.image_cache.as_deref(),
        agent: ureq::Agent::config_builder()
            .timeout_global(Some(Duration::from_secs(60)))
            .build()
            .into(),
        segmenter: WordSegmenter::new_dictionary(WordBreakInvariantOptions::default()),
        pages: &disk,
        imported: &imported,
        layers: &layers,
        tags: &layers.tags.stories,
    };
    let mut plans: Vec<(String, plan::Plan)> = Vec::new();
    for s in &stories {
        match ctx.plan(s, &slugs[&s.sid]) {
            Ok(p) => plans.push((s.sid.clone(), p)),
            Err(p) => report.problems.push(p),
        }
    }
    plan::drop_blocked(&mut plans, &disk, &broken, report);

    let mut new_imported = imported.clone();
    let moves = plan::apply(root, &plans, &mut new_imported, report)?;
    pages::update_redirects(root, &moves, report)?;
    pages::update_moved(root, &moves, report)?;

    let now_pages = load_pages(root)?.0;
    report.settled = now_pages
        .iter()
        .flat_map(|p| [&p.fm.extra.post_id, &p.fm.extra.story_id])
        .chain(items.iter().map(|i| &i.post_id))
        .chain(taken.keys())
        .cloned()
        .collect();
    report.outdated_translations =
        translation::follow(&mut new_imported, &disk, &now_pages, !broken.is_empty());
    for slug in &report.outdated_translations {
        report.notes.push(format!(
            "check the hand translation {}: its Thai original changed",
            pages::page_rel(slug, Lang::En)
        ));
    }

    // slugs and pairs: only what belongs to stories that are really there
    let done: HashSet<&String> = plans.iter().map(|(sid, _)| sid).collect();
    let was = old_slugs.clone().unwrap_or_default();
    slugs.retain(|sid, _| done.contains(sid) || was.contains_key(sid));
    for s in stories.iter().filter(|s| done.contains(&s.sid)) {
        for h in s.halves().filter(|h| h.id != s.sid) {
            // the story moved to its twin's address; the old one is a redirect now
            if slugs.get(&h.id).is_some_and(|old| *old != slugs[&s.sid]) {
                let old = slugs.remove(&h.id).unwrap_or_default();
                println!("slugs.json: dropped {} ({old})", h.id);
            }
        }
    }
    println!("slugs.json: {} slugs", slugs.len());
    save_json(
        root,
        "source/slugs.json",
        old_slugs.as_ref(),
        &slugs,
        report,
    )?;
    let had = old_pairs.clone().unwrap_or_default();
    let mut pairs = pairs;
    pairs.retain(|sid, _| done.contains(sid) || had.contains_key(sid));
    save_json(
        root,
        "source/pairs.json",
        old_pairs.as_ref(),
        &pairs,
        report,
    )?;

    let used: std::collections::BTreeSet<String> = disk
        .iter()
        .flat_map(|p| p.fm.extra.images.iter().map(|i| i.id.clone()))
        .chain(plans.iter().flat_map(|(_, p)| p.image_ids.clone()))
        .collect();
    if report.problems.is_empty() {
        new_imported.alts = layers.used_alts(&used);
    }
    let same = old_imported.is_some_and(|o| {
        o.alts == new_imported.alts
            && o.page_hashes() == new_imported.page_hashes()
            && o.translations == new_imported.translations
    });
    let worth_saving = !same || !report.written.is_empty();
    if worth_saving && Imported::load(root)?.as_ref() != Some(&new_imported) {
        new_imported.save(root)?;
        report.written.push("source/imported.json".into());
    }
    if let Some(cache) = &args.image_cache {
        for rel in plans.iter().flat_map(|(_, p)| p.images.keys()) {
            let _ = fs::remove_file(cache.join(rel.rsplit('/').next().unwrap_or("")));
        }
    }

    // ---------------- summary ----------------
    let seen: HashSet<usize> = plans
        .iter()
        .flat_map(|(_, p)| p.edits_seen.clone())
        .collect();
    let failed: HashSet<&String> = report.problems.iter().map(|p| &p.id).collect();
    for (i, e) in layers.edits.iter().enumerate() {
        if !seen.contains(&i) && !failed.contains(&e.id) {
            report
                .notes
                .push(format!("edits.toml: no {} page of post {}", e.lang, e.id));
        }
    }
    for id in layers.alts.keys().filter(|id| !used.contains(*id)) {
        report
            .notes
            .push(format!("alts.toml: no page uses picture {id}"));
    }
    println!("\nsummary:");
    println!(
        "  {:<12}  {:<4}  {:<10}  {:>4}  {:>5}  {:>3}  title",
        "story", "lang", "source", "imgs", "words", "min"
    );
    let (mut n_th, mut n_pages) = (0, 0);
    let mut sums = [0usize; 5];
    for (_, p) in &mut plans {
        for r in &p.summary {
            println!(
                "  {:<12}  {:<4}  {:<10}  {:>4}  {:>5}  {:>3}  {}",
                r.sid, r.lang, r.source, r.images, r.words, r.minutes, r.title
            );
            n_pages += 1;
            n_th += usize::from(r.lang == "th");
        }
        for (a, b) in
            sums.iter_mut()
                .zip([p.refs, p.downloaded, p.reused, p.pixels, p.translations])
        {
            *a += b;
        }
        report.unchanged += p.unchanged.len();
        report.notes.append(&mut p.notes);
        report.problems.append(&mut p.problems);
    }
    println!(
        "\nstories: {} ({n_pages} pages: th {n_th}, en {}; {} with TH/EN twin)",
        stories.len(),
        n_pages - n_th,
        stories.iter().filter(|s| s.is_pair()).count()
    );
    println!(
        "author filter: {total} inputs (rss {rss_total}, export files {}), {filtered} rss + {} export skipped (creator != {:?} or link not under {prefix}); {} drafts never imported",
        export_stats.files, export_stats.skipped, args.author_name, export_stats.drafts
    );
    println!(
        "images: {} content <img> refs, {} downloaded, {} already on disk, {} tracking pixels removed",
        sums[0], sums[1], sums[2], sums[3]
    );
    println!(
        "files: {} written, {} removed, {} unchanged, {} problem(s)",
        report.written.len(),
        report.removed.len(),
        report.unchanged,
        report.problems.len()
    );
    for f in &report.written {
        println!("  written  {f}");
    }
    for f in &report.removed {
        println!("  removed  {f}");
    }
    if !report.held.is_empty() {
        println!(
            "held: {} new story(ies) not written yet: {}",
            report.held.len(),
            report.held.join(", ")
        );
    }
    if sums[4] > 0 {
        println!("translations: {} hand-translated EN page(s) kept", sums[4]);
    }
    for n in &report.notes {
        println!("  note  {n}");
    }
    for p in &report.problems {
        println!("  PROBLEM  {p}");
    }
    Ok(())
}

/// Write an importer-managed JSON file when its content changed.
fn save_json<T: Serialize + PartialEq + Default>(
    root: &Path,
    rel: &str,
    old: Option<&T>,
    new: &T,
    report: &mut Report,
) -> Res<()> {
    if old != Some(new) {
        let s = serde_json::to_string_pretty(new)? + "\n";
        write_file(&root.join(rel), s.as_bytes())?;
        report.written.push(rel.into());
    }
    Ok(())
}

// ---------------- feed ----------------

fn parse_feed(xml: &str) -> Res<Vec<RawItem>> {
    let mut reader = quick_xml::Reader::from_str(xml);
    let mut items = Vec::new();
    let mut cur: Option<RawItem> = None;
    let mut field: Option<String> = None;
    let mut buf = String::new();
    let mut open: Vec<String> = Vec::new();
    let mut root_seen = false;
    loop {
        match reader.read_event()? {
            Event::Start(e) => {
                let name = e.name().as_ref().to_string();
                if open.is_empty() {
                    if name != "rss" || root_seen {
                        return Err(format!("not an RSS feed (root element <{name}>)").into());
                    }
                    root_seen = true;
                }
                open.push(name.clone());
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
                open.pop();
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
    if let Some(name) = open.last() {
        return Err(format!("the feed is cut off inside <{name}>").into());
    }
    if items.is_empty() {
        return Err("the feed has no items".into());
    }
    Ok(items)
}

/// The slug part of a Medium post URL: last path segment, decoded, without the post id.
/// It becomes a folder name, so anything that is not one plain path component is refused.
fn url_slug(medium_url: &str, post_id: &str) -> Res<String> {
    let last = medium_url.rsplit('/').next().unwrap_or("");
    let last = percent_encoding::percent_decode_str(last)
        .decode_utf8()?
        .into_owned();
    let slug = last
        .strip_suffix(&format!("-{post_id}"))
        .unwrap_or_default();
    if !slug.is_empty() && !is_path_component(slug) {
        return Err(format!("unsafe slug in the post link: {slug:?}").into());
    }
    Ok(slug.to_string())
}

/// One plain folder name: no separators, no leading dot, no control characters.
fn is_path_component(s: &str) -> bool {
    !s.is_empty()
        && !s.starts_with('.')
        && !s.contains(['/', '\\'])
        && !s.chars().any(char::is_control)
}

/// What a slug in source/slugs.json may look like (it is also part of URLs).
fn is_slug(s: &str) -> bool {
    is_path_component(s)
        && s.len() <= 200
        && s.chars()
            .all(|c| c.is_alphanumeric() || is_thai(c) || matches!(c, '-' | '_' | '.'))
}

fn post_id_of(guid: &str) -> Option<String> {
    guid.split("medium.com/p/")
        .nth(1)
        .map(|s| s.trim_end_matches('/').to_string())
        .filter(|s| !s.is_empty() && s.chars().all(|c| c.is_ascii_hexdigit()))
}

fn to_item(r: RawItem) -> Res<Item> {
    let post_id = post_id_of(&r.guid)
        .ok_or_else(|| format!("item without medium.com/p/<id> guid: {}", r.title))?;
    let medium_url = r.link.split('?').next().unwrap_or("").to_string();
    let url_slug = match url_slug(&medium_url, &post_id)? {
        s if s.is_empty() => slugify(&r.title),
        s => s,
    };
    check_story(&r.title, &r.html)?;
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

/// Text, a picture or an embed. The feed may give only a description (no content:encoded), which
/// must not become an empty page.
fn has_body(html: &str) -> bool {
    let (_dom, root, _) = markup::clean_dom(html);
    let mut pixels = Vec::new();
    collect_pixels(&root, &mut pixels);
    for (p, c) in pixels {
        remove_child(&p, &c);
    }
    !text_of(&root).trim().is_empty()
        || find_first(&root, &|n| matches!(el_name(n), Some("img" | "iframe"))).is_some()
}

/// Least share of Thai and basic Latin (a-z) letters in a story. The published stories have at
/// least 99.9%; Japanese with many English terms has about half, Vietnamese about 70%.
const MIN_KNOWN_LETTERS: f64 = 0.8;

/// Refuse a story the site cannot show: without a title, or in a language it has no edition for.
/// (French or German use nearly the same letters as English and are not noticed.)
fn check_story(title: &str, html: &str) -> Res<()> {
    let invisible = |c: char| {
        c.is_whitespace()
            || c.is_control()
            || matches!(
                c,
                '\u{AD}' | '\u{200B}'..='\u{200F}' | '\u{2060}' | '\u{FEFF}'
            )
    };
    if title.chars().all(invisible) {
        return Err("the title is empty".into());
    }
    let (_dom, root) = translation::parse_body(html);
    let mut code = Vec::new();
    find_all(
        &root,
        &|n| matches!(el_name(n), Some("pre" | "code" | "script" | "style")),
        &mut code,
    );
    code.iter().for_each(detach);
    let text = format!("{title} {}", text_of(&root));
    let letters = text.chars().filter(|c| c.is_alphabetic() || is_thai(*c));
    let (mut all, mut known) = (0, 0);
    for c in letters {
        all += 1;
        known += usize::from(c.is_ascii() || is_thai(c));
    }
    let share = known as f64 / f64::from(all.max(1));
    if all > 0 && share < MIN_KNOWN_LETTERS {
        return Err(format!(
            "neither Thai nor English: only {:.0}% of the letters outside code are Thai or Latin",
            share * 100.0
        )
        .into());
    }
    Ok(())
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

// ---------------- stories ----------------

/// Posts whose page the importer wrote (it is in source/imported.json) but which is gone, and which
/// are on no other page: somebody removed them. post id -> the removed file under content/posts/.
/// The record only has the path, so slugs.json and pairs.json say which post it was.
fn taken_down(
    root: &Path,
    imported: &Imported,
    slugs: Option<&BTreeMap<String, String>>,
    pairs: Option<&BTreeMap<String, Pair>>,
    on_disk: &HashMap<&str, &pages::DiskPage>,
) -> BTreeMap<String, String> {
    let mut out = BTreeMap::new();
    for key in imported.pages.keys() {
        let Some((slug, file)) = key.split_once('/') else {
            continue;
        };
        if root.join("content/posts").join(key).exists() {
            continue;
        }
        for (sid, _) in slugs.into_iter().flatten().filter(|(_, s)| *s == slug) {
            let id = match pairs.and_then(|p| p.get(sid)) {
                Some(p) if file == "index.md" => &p.th,
                Some(p) => &p.en,
                None => sid,
            };
            if !on_disk.contains_key(id.as_str()) {
                out.insert(id.clone(), key.clone());
            }
        }
    }
    out
}

/// source/pairs.json is written by hand too: say what is wrong with it before using it.
fn check_pairs(
    pairs: &BTreeMap<String, Pair>,
    items: &[Item],
    on_disk: &HashMap<&str, &pages::DiskPage>,
    taken: &BTreeMap<String, String>,
) -> Res<()> {
    let fail = |m: String| Err(Problem::new("", "pairs", format!("source/pairs.json: {m}")).into());
    let mut seen = HashSet::new();
    for p in pairs.values() {
        for id in [&p.en, &p.th] {
            if !seen.insert(id) {
                return fail(format!("post {id} is in more than one place"));
            }
        }
        let lang = |id: &str| {
            let item = items.iter().find(|i| i.post_id == id).map(|i| i.lang);
            item.or(on_disk.get(id).map(|d| d.lang))
        };
        if (lang(&p.en), lang(&p.th)) == (Some(Lang::Th), Some(Lang::En)) {
            return fail(format!("en {} and th {} are swapped", p.en, p.th));
        }
        for id in [&p.en, &p.th] {
            if lang(id).is_none() && !taken.contains_key(id) {
                println!("WARNING: source/pairs.json: post {id} is not known (a typing error?)");
            }
        }
    }
    Ok(())
}

/// source/pairs.json is authoritative once it exists. New stories are added to it only when they
/// are clearly the same story (see pairing.rs); other possible twins are only listed.
fn resolve_pairs(
    old: Option<&BTreeMap<String, Pair>>,
    items: &[Item],
    known: &HashSet<String>,
) -> BTreeMap<String, Pair> {
    let Some(old) = old else {
        let pairs = auto_pair(items);
        println!("pairs.json: created with {} auto pairs", pairs.len());
        return pairs;
    };
    let mut pairs = old.clone();
    println!(
        "pairs.json: existing file is authoritative ({} pairs)",
        pairs.len()
    );
    let paired: HashSet<&str> = old
        .values()
        .flat_map(|p| [p.en.as_str(), p.th.as_str()])
        .collect();
    let fresh: Vec<&Item> = items
        .iter()
        .filter(|i| !paired.contains(i.post_id.as_str()) && !known.contains(&i.post_id))
        .collect();
    for (e, t, dt) in unambiguous_pairs(&fresh, items, pairing::AUTO_PAIR_MAX_SECS) {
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
    pairs
}

/// Every story of the feed, the export and the site. A half that is only on the site (it left the
/// feed and is not in the export) still belongs to its story.
fn build_stories<'a>(
    items: &'a [Item],
    on_disk: &HashMap<&str, &'a pages::DiskPage>,
    pairs: &BTreeMap<String, Pair>,
) -> Vec<Story<'a>> {
    let by_id: HashMap<&str, &Item> = items.iter().map(|i| (i.post_id.as_str(), i)).collect();
    let half = |id: &str, role: Option<Lang>| {
        let (item, page) = (by_id.get(id).copied(), on_disk.get(id).copied());
        let lang = role
            .or(page.map(|p| p.lang))
            .or(item.map(|i| i.lang))
            .unwrap_or(Lang::En);
        Half::new(lang, item, page)
    };
    let mut stories: Vec<Story> = Vec::new();
    let mut in_pair: HashSet<&str> = HashSet::new();
    for (sid, p) in pairs {
        let en = half(&p.en, Some(Lang::En));
        let th = half(&p.th, Some(Lang::Th));
        if en.is_none() && th.is_none() {
            continue;
        }
        in_pair.extend([p.en.as_str(), p.th.as_str()]);
        stories.push(Story {
            sid: sid.clone(),
            en,
            th,
        });
    }
    let mut ids: Vec<&str> = by_id.keys().chain(on_disk.keys()).copied().collect();
    ids.sort_unstable();
    ids.dedup();
    for id in ids.into_iter().filter(|i| !in_pair.contains(i)) {
        let Some(h) = half(id, None) else { continue };
        let (en, th) = match h.lang {
            Lang::En => (Some(h), None),
            Lang::Th => (None, Some(h)),
        };
        stories.push(Story {
            sid: id.to_string(),
            en,
            th,
        });
    }
    stories.sort_by(|a, b| {
        a.main()
            .published
            .cmp(&b.main().published)
            .then_with(|| a.sid.cmp(&b.sid))
    });
    stories
}

fn should_hold(s: &Story, known: &HashSet<String>, now: DateTime<Utc>, minutes: i64) -> bool {
    if minutes <= 0 || known.contains(&s.sid) || s.is_pair() {
        return false;
    }
    (now - s.main().published).num_minutes() < minutes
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
///   3. on collision with an existing slug or a redirect, append "-<postId>"
///
/// Stories whose slug cannot be used are reported and left out of the map.
fn resolve_slugs(
    root: &Path,
    old: Option<&BTreeMap<String, String>>,
    stories: &[Story],
    report: &mut Report,
) -> BTreeMap<String, String> {
    let mut map = old.cloned().unwrap_or_default();
    let mut used: HashSet<String> = map.values().cloned().collect();
    used.extend(pages::dir_names(&root.join("content/posts")));
    used.extend(pages::redirect_slugs(root));
    for s in stories {
        if map.contains_key(&s.sid) {
            continue;
        }
        // a Thai-only story that later got a Medium EN twin keeps its URL (and its folder,
        // where a hand translation may be replaced by the Medium EN version)
        if let Some((th, old)) =
            s.th.as_ref()
                .and_then(|t| Some((t, map.get(&t.id).cloned()?)))
        {
            println!(
                "slugs.json: story {} keeps the slug of its Thai story {}: {old}",
                s.sid, th.id
            );
            map.insert(s.sid.clone(), old);
            continue;
        }
        // the entry was lost but the story is still where it was
        if let Some(p) = s
            .halves()
            .filter_map(|h| h.page)
            .find(|p| p.fm.extra.story_id == s.sid)
        {
            map.insert(s.sid.clone(), p.slug.clone());
            continue;
        }
        let half = s.main();
        let mut slug = match half.lang {
            Lang::En if half.url_slug.is_ascii() && is_slug(&half.url_slug) => {
                half.url_slug.clone()
            }
            _ => ascii_slug(&half.title),
        };
        if slug.split('-').filter(|w| !w.is_empty()).count() < 3 || slug.len() < 8 {
            slug = if slug.is_empty() {
                s.sid.clone()
            } else {
                format!("{slug}-{}", s.sid)
            };
        }
        if used.contains(&slug) {
            slug = format!("{slug}-{}", s.sid);
        }
        used.insert(slug.clone());
        map.insert(s.sid.clone(), slug);
    }
    // the slug is a folder name and part of the URL, also when it was typed by hand
    let mut taken: HashMap<String, String> = HashMap::new();
    let posts = root.join("content/posts");
    for s in stories {
        let slug = map[&s.sid].clone();
        let outside = || {
            let dir = posts.join(&slug).canonicalize().ok();
            dir.is_some_and(|d| posts.canonicalize().is_ok_and(|p| d.parent() != Some(&p)))
        };
        let why = if !is_slug(&slug) || outside() {
            format!("slug {slug:?} cannot be a folder in content/posts")
        } else if let Some(other) = taken.insert(slug.clone(), s.sid.clone()) {
            format!("slug {slug:?} is also used by story {other}")
        } else {
            continue;
        };
        report.problems.push(Problem::new(&s.sid, "slug", why));
        map.remove(&s.sid);
    }
    map
}

// ---------------- export source ----------------

#[derive(Default)]
struct ExportStats {
    files: usize,
    drafts: usize,
    skipped: usize,
    failed: usize,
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
    let url_slug = url_slug(&medium_url, &post_id)?;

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
    check_story(&title, &body_html)?;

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
    /// markup that was changed or removed because the site cannot show it
    notes: Vec<String>,
}

/// Only for `markup::clean_dom`, which deals with the headings, tables and embeds left in here.
fn sanitize(html: &str) -> String {
    let tags: HashSet<&str> = [
        "p",
        "h1",
        "h2",
        "h3",
        "h4",
        "h5",
        "h6",
        "table",
        "caption",
        "thead",
        "tbody",
        "tfoot",
        "tr",
        "th",
        "td",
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

fn set_attr(h: &Handle, key: &str, value: &str) {
    if let NodeData::Element { attrs, .. } = &h.data {
        let mut attrs = attrs.borrow_mut();
        match attrs.iter_mut().find(|a| &*a.name.local == key) {
            Some(a) => a.value = value.into(),
            None => attrs.push(mk_attr(key, value)),
        }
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
    let (dom, root, notes) = markup::clean_dom(html);

    // tracking pixels (also any image left without src)
    let mut doomed: Vec<(Handle, Handle)> = Vec::new();
    collect_pixels(&root, &mut doomed);
    for (p, c) in doomed {
        remove_child(&p, &c);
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

    // deck: first block before the first <figure>, if it is a short p or h3. It becomes plain text,
    // so a block with a link or code stays in the body.
    let mut deck = None;
    let blocks = elements(&root);
    let first_fig = blocks.iter().position(|b| el_name(b) == Some("figure"));
    if let (Some(first), Some(fi)) = (blocks.first(), first_fig)
        && fi > 0
        && matches!(el_name(first), Some("p") | Some("h3"))
        && find_first(first, &|n| matches!(el_name(n), Some("a" | "code"))).is_none()
    {
        let t = text_of(first).trim().to_string();
        if !t.is_empty() && t.chars().count() <= DECK_MAX_CHARS {
            deck = Some(t);
            remove_child(&root, first);
        }
    }

    let headings = ids::assign_heading_ids(&root);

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
        notes,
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

fn wpm(lang: Lang) -> f64 {
    match lang {
        Lang::Th => WPM_TH,
        Lang::En => WPM_EN,
    }
}

fn minutes(words: u32, lang: Lang) -> u32 {
    ((words as f64 / wpm(lang)).round() as u32).max(1)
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

enum Origin {
    Kept,
    Downloaded,
}

struct Image {
    file: String,
    width: u32,
    height: u32,
    origin: Origin,
    /// set when the file still has to be written to the story's folder
    bytes: Option<Vec<u8>>,
}

/// Width and height of a picture that is whole, and its new bytes when it had to be converted.
fn check_image(bytes: &[u8]) -> Res<(u32, u32, Option<Vec<u8>>)> {
    let size = imagesize::blob_size(bytes)?;
    Ok((
        size.width as u32,
        size.height as u32,
        pictures::check(bytes)?,
    ))
}

/// An image of a story: from its folder (`dirs[0]`), another folder of the same story, the
/// download cache, or Medium.
fn find_image(
    agent: &ureq::Agent,
    dirs: &[PathBuf],
    cache: Option<&Path>,
    r: &ImgRef,
    is_cover: bool,
    force: bool,
) -> Res<Image> {
    let stem = file_stem(&r.id);
    if !is_path_component(&stem) {
        return Err(format!("unsafe image name {stem:?}").into());
    }
    if !force {
        for (i, dir) in dirs.iter().map(PathBuf::as_path).chain(cache).enumerate() {
            let mut existing: Vec<String> = fs::read_dir(dir)
                .into_iter()
                .flatten()
                .filter_map(|e| e.ok())
                .map(|e| e.file_name().to_string_lossy().into_owned())
                .filter(|f| f.rsplit_once('.').map(|(s, _)| s) == Some(stem.as_str()))
                .collect();
            existing.sort();
            let Some(file) = existing.into_iter().next() else {
                continue;
            };
            let bytes = fs::read(dir.join(&file))?;
            let (width, height, converted) = match check_image(&bytes) {
                Ok(ok) => ok,
                Err(e) => {
                    println!("downloading again: {}: {e}", dir.join(&file).display());
                    if Some(dir) == cache {
                        fs::remove_file(dir.join(&file))?;
                    }
                    continue;
                }
            };
            return Ok(Image {
                file,
                width,
                height,
                origin: Origin::Kept,
                bytes: converted.or_else(|| (i > 0).then_some(bytes)),
            });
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
                // a broken download does not get into the cache
                let (width, height, converted) = match check_image(&bytes) {
                    Ok(ok) => ok,
                    Err(e) => {
                        errors.push(format!("{u}: {e}"));
                        continue;
                    }
                };
                let bytes = converted.unwrap_or(bytes);
                let file = format!("{stem}.{}", ext_for(r, &ct));
                if let Some(dir) = cache {
                    write_file(&dir.join(&file), &bytes)?;
                }
                return Ok(Image {
                    file,
                    width,
                    height,
                    origin: Origin::Downloaded,
                    bytes: Some(bytes),
                });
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

#[cfg(test)]
mod tests {
    use super::*;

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

    fn single(i: &Item) -> Story<'_> {
        let h = Half::new(i.lang, Some(i), None);
        let (en, th) = match i.lang {
            Lang::En => (h, None),
            Lang::Th => (None, h),
        };
        Story {
            sid: i.post_id.clone(),
            en,
            th,
        }
    }

    #[test]
    fn unambiguous_pair_rules() {
        const MAX: i64 = pairing::AUTO_PAIR_MAX_SECS;
        let about = |mut i: Item, links: &[&str]| {
            i.html = links
                .iter()
                .map(|l| format!(r#"<a href="https://{l}.example/a">{l}-term {l}-word</a>"#))
                .collect();
            i
        };
        let rust = ["one", "two", "three", "four"];
        let e = about(item("e1", Lang::En, "2026-12-20T18:37:34Z"), &rust);
        let t = about(item("t1", Lang::Th, "2026-12-20T18:37:14Z"), &rust);
        let run = |v: &[&Item]| -> Vec<(String, String, i64)> {
            let all: Vec<Item> = v.iter().map(|i| (*i).clone()).collect();
            unambiguous_pairs(v, &all, MAX)
                .iter()
                .map(|(e, t, d)| (e.post_id.clone(), t.post_id.clone(), *d))
                .collect()
        };
        assert_eq!(run(&[&e, &t]), [("e1".into(), "t1".into(), 20)]);

        // published together but about something else: never paired by time alone
        let t2 = about(
            item("t2", Lang::Th, "2026-12-20T18:40:00Z"),
            &["five", "six", "seven", "eight"],
        );
        assert!(run(&[&e, &t2]).is_empty());
        assert_eq!(run(&[&e, &t2, &t]).len(), 1);

        // two posts about the same thing: ambiguous
        let t3 = about(item("t3", Lang::Th, "2026-12-20T19:00:00Z"), &rust);
        assert!(run(&[&e, &t, &t3]).is_empty());

        // the same footer links on two different stories
        let mut footer = t.clone();
        footer.html = footer
            .html
            .replace("-term", "-else")
            .replace("-word", "-more");
        assert!(run(&[&e, &footer]).is_empty());

        // a shared picture helps when the words agree, never alone, and not a banner
        let with_img = |mut i: Item| {
            i.html = i.html.replace("href", "title")
                + r#"<img src="https://cdn-images-1.medium.com/max/1024/1*DjKvTqppUHzeE_E6jz1VGQ.png">"#;
            i
        };
        let (e_img, t_img, t2_img) = (
            with_img(e.clone()),
            with_img(t.clone()),
            with_img(t2.clone()),
        );
        assert_eq!(run(&[&e_img, &t_img]).len(), 1);
        assert!(run(&[&e_img, &t2_img]).is_empty());
        assert!(run(&[&e_img, &t_img, &t2_img]).is_empty());

        // more than 2h apart
        let far = about(item("t4", Lang::Th, "2026-12-20T21:00:00Z"), &rust);
        assert!(run(&[&e, &far]).is_empty());

        // without a pairs file the limit is 24h, with the same evidence
        assert_eq!(auto_pair(&[e.clone(), far.clone(), t2.clone()]).len(), 1);
        let next_week = about(item("t5", Lang::Th, "2026-12-27T21:00:00Z"), &rust);
        assert!(auto_pair(&[e.clone(), next_week]).is_empty());
    }

    #[test]
    fn everyday_words_do_not_make_a_pair() {
        let everyday: String = (0..40).map(|n| format!("everyday{n} ")).collect();
        let mut items: Vec<Item> = (0..30)
            .map(|n| {
                let lang = if n == 1 { Lang::Th } else { Lang::En };
                let mut i = item(&format!("p{n}"), lang, "2026-12-20T18:00:00Z");
                let own: String = (0..60).map(|w| format!("own{n}x{w} ")).collect();
                i.html = if n == 1 {
                    everyday.clone()
                } else {
                    everyday.clone() + &own
                };
                i
            })
            .collect();
        let run = |v: &[Item]| unambiguous_pairs(&[&v[0], &v[1]], v, 3600).len();
        assert_eq!(run(&items), 0);
        items[1].html = items[0].html.clone();
        assert_eq!(run(&items), 1);
    }

    /// The twins published until December 2026, and every other combination of these stories.
    #[test]
    fn real_twins_are_told_from_other_stories() {
        const TWINS: [(&str, &str); 12] = [
            ("08b58a0c94c7", "b27c9d74f333"),
            ("09f661549048", "6b193854cc61"),
            ("1ed2782dbfc5", "67500e629ca8"),
            ("41a23370c1d8", "520b0f9793b1"),
            ("42a829c7ffe9", "7d4be364be93"),
            ("46df209b45d7", "f50ab06ab00c"),
            ("56fee0bd7aa3", "d666ff014d69"),
            ("64402f763380", "1acbc59a2046"),
            ("9cde63adfa37", "4ca06c822043"),
            ("b729188bf3a9", "6b5f0ce9975e"),
            ("cc98b9f6810b", "80adb726e2a4"),
            ("e6e7cd561240", "eafa5cfd63e9"),
        ];
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
        let (pages, broken) = load_pages(&root).unwrap();
        assert!(broken.is_empty(), "{broken:?}");
        let published: Vec<&pages::DiskPage> = pages.iter().filter(|p| !p.translated).collect();
        let mut evidence: Vec<pairing::Evidence> = published
            .iter()
            .map(|p| {
                let pictures: String =
                    p.fm.extra
                        .images
                        .iter()
                        .map(|i| format!(r#"<img src="{}">"#, i.original_url))
                        .collect();
                pairing::Evidence::new(&p.fm.title, &format!("{}{pictures}", p.body))
            })
            .collect();
        pairing::keep_distinctive(&mut evidence);
        let posts: Vec<(&str, Lang, &pairing::Evidence)> = published
            .iter()
            .zip(&evidence)
            .map(|(p, e)| (p.fm.extra.post_id.as_str(), p.lang, e))
            .collect();
        let (mut twins, mut others) = (0, 0);
        for (e, _, a) in posts.iter().filter(|p| p.1 == Lang::En) {
            for (t, _, b) in posts.iter().filter(|p| p.1 == Lang::Th) {
                if TWINS.contains(&(*e, *t)) {
                    assert!(pairing::same_story(a, b), "twins refused: {e} {t}");
                    twins += 1;
                } else if TWINS.iter().any(|x| x.0 == *e) {
                    assert!(!pairing::same_story(a, b), "wrong pair accepted: {e} {t}");
                    others += 1;
                }
            }
        }
        assert_eq!(twins, TWINS.len());
        assert!(others > 500, "{others}");
    }

    #[test]
    fn thai_story_keeps_its_slug_when_an_en_twin_arrives() {
        let root = std::env::temp_dir().join(format!("kuzop-slugs-{}", std::process::id()));
        let th = item("th1", Lang::Th, "2026-12-01T00:00:00Z");
        let en = item("en1", Lang::En, "2026-12-03T00:00:00Z");
        let old = [("th1".to_string(), "thai-story-slug".to_string())].into();
        let stories = [Story {
            sid: "en1".into(),
            en: Half::new(Lang::En, Some(&en), None),
            th: Half::new(Lang::Th, Some(&th), None),
        }];
        let map = resolve_slugs(&root, Some(&old), &stories, &mut Report::default());
        assert_eq!(map["en1"], "thai-story-slug");
        assert_eq!(map["th1"], "thai-story-slug");
    }

    #[test]
    fn a_slug_is_one_plain_folder_name() {
        let link = |last: &str| format!("https://medium.com/@x/{last}");
        let id = "abc123def456";
        assert_eq!(
            url_slug(&link("a-good-story-abc123def456"), id).unwrap(),
            "a-good-story"
        );
        assert_eq!(url_slug(&link("abc123def456"), id).unwrap(), "");
        for bad in [
            "..%2F..%2Fescape",
            "a%2Fb",
            "a%5Cb",
            "..",
            ".hidden",
            "a%00b",
            "a%0Ab",
        ] {
            assert!(
                url_slug(&link(&format!("{bad}-abc123def456")), id).is_err(),
                "{bad}"
            );
        }
        assert!(is_slug("claude-opus-4-8") && is_slug("เรื่องที่-1"));
        assert!(!is_slug("a/b") && !is_slug("..") && !is_slug("") && !is_slug("a b"));

        // typed by hand in slugs.json
        let en = item("en1", Lang::En, "2026-12-03T00:00:00Z");
        let old = [("en1".to_string(), "../../escape".to_string())].into();
        let mut report = Report::default();
        let map = resolve_slugs(
            Path::new("/nonexistent"),
            Some(&old),
            &[single(&en)],
            &mut report,
        );
        assert!(!map.contains_key("en1"));
        assert_eq!(report.problems[0].kind, "slug");
    }

    #[test]
    fn a_feed_must_be_complete_rss() {
        let rss = |items: &str| format!("<rss version=\"2.0\"><channel>{items}</channel></rss>");
        let one = "<item><title>a</title></item>";
        assert_eq!(parse_feed(&rss(one)).unwrap().len(), 1);
        assert!(parse_feed("").is_err());
        assert!(parse_feed(&rss("")).is_err());
        assert!(parse_feed("<!DOCTYPE html><html><body>Just a moment</body></html>").is_err());
        let whole = rss(&format!("{one}{one}"));
        for cut in [whole.len() - 5, whole.len() - 12, whole.len() - 30] {
            assert!(parse_feed(&whole[..cut]).is_err(), "{}", &whole[..cut]);
        }
    }

    #[test]
    fn hold_young_new_singles_only() {
        let now = DateTime::parse_from_rfc3339("2026-12-21T12:00:00Z")
            .unwrap()
            .with_timezone(&Utc);
        let young = item("y", Lang::Th, "2026-12-21T11:30:00Z");
        let old = item("o", Lang::Th, "2026-12-21T09:00:00Z");
        let none = HashSet::new();
        assert!(should_hold(&single(&young), &none, now, 120));
        assert!(!should_hold(&single(&old), &none, now, 120));
        assert!(!should_hold(&single(&young), &none, now, 0));
        let known: HashSet<String> = ["y".to_string()].into_iter().collect();
        assert!(!should_hold(&single(&young), &known, now, 120));
        let en = item("e", Lang::En, "2026-12-21T11:31:00Z");
        let pair = Story {
            sid: "e".into(),
            en: Half::new(Lang::En, Some(&en), None),
            th: Half::new(Lang::Th, Some(&young), None),
        };
        assert!(!should_hold(&pair, &none, now, 120));
    }

    #[test]
    fn sanitizer_removes_tracking_scripts_and_handlers() {
        let html = r#"<figure><img src="https://cdn-images-1.medium.com/max/1024/1*abc.png" alt=""></figure><p onclick="x()">Hi <script>alert(1)</script><a href="javascript:alert(1)">bad</a> <a href="https://ok.example/">ok</a></p><img src="https://medium.com/_/stat?event=post.clientViewed" width="1" height="1" alt=""><iframe src="https://evil.example/"></iframe><iframe src="https://www.youtube.com/embed/xyz"></iframe>"#;
        let (pr, body) = body_of(html, "t");
        assert!(
            !body.contains("onclick") && !body.contains("<script") && !body.contains("javascript:")
        );
        assert!(!body.contains("_/stat") && !body.contains("<iframe src=\"https://evil.example"));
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
