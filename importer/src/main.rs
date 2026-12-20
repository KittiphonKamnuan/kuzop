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
#[command(name = "kuzop-import", about = "Import Medium RSS stories into Zola content")]
struct Args {
    /// Read the RSS feed from a local file instead of fetching it.
    #[arg(long)]
    feed: Option<PathBuf>,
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
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct Pair {
    en: String,
    th: String,
}

// ---------------- front matter ----------------

#[derive(Serialize)]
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

#[derive(Serialize)]
struct Taxonomies {
    tags: Vec<String>,
}

#[derive(Serialize)]
struct Extra {
    medium_url: String,
    post_id: String,
    story_id: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    twin_slug: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    twin_post_id: Option<String>,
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
    headings: Vec<Heading>,
    images: Vec<ImageMeta>,
}

#[derive(Serialize, Clone)]
struct Heading {
    id: String,
    level: u8,
    text: String,
}

#[derive(Serialize, Clone)]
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
    let root = args.root.clone();
    let mut report = Report::default();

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
    let total = raw.len();
    let prefix = format!("https://medium.com/@{}/", args.author_handle);
    let mut items = Vec::new();
    let mut filtered = 0usize;
    for r in raw {
        if r.creator != args.author_name || !r.link.starts_with(&prefix) {
            filtered += 1;
            println!("skip (not by @{}): creator={:?} link={}", args.author_handle, r.creator, r.link);
            continue;
        }
        items.push(to_item(r)?);
    }
    let n_en = items.iter().filter(|i| i.lang == Lang::En).count();
    println!(
        "items: {total} in feed, {} kept by author filter, {filtered} skipped (en {n_en}, th {})",
        items.len(),
        items.len() - n_en
    );

    let pairs = resolve_pairs(&root, &items, args.force, &mut report)?;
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

    println!("\npair check (nearest pubDate of opposite language; verify topics match):");
    for (sid, en, th) in &stories {
        match (en, th) {
            (Some(e), Some(t)) => {
                let dt = (e.published - t.published).num_seconds().abs();
                println!("  {sid}  dt={dt}s");
                println!("    en {}  {}", e.post_id, e.title);
                println!("    th {}  {}", t.post_id, t.title);
            }
            _ => {
                let only = en.or(*th).unwrap();
                println!("  {sid}  single ({}) {}", only.lang.code(), only.title);
            }
        }
    }

    let agent: ureq::Agent = ureq::Agent::config_builder()
        .timeout_global(Some(Duration::from_secs(60)))
        .build()
        .into();
    let segmenter = WordSegmenter::new_dictionary(WordBreakInvariantOptions::default());
    let mut failures: Vec<String> = Vec::new();
    let mut summary: Vec<(String, &'static str, String, usize, u32, u32)> = Vec::new();

    for (sid, en, th) in &stories {
        let slug = match (en, th) {
            (Some(e), _) => e.url_slug.clone(),
            (None, Some(t)) => t.url_slug.clone(),
            _ => unreachable!(),
        };
        let page_dir = root.join("content").join("posts").join(&slug);
        let langs: Vec<&Item> = [*th, *en].into_iter().flatten().collect();

        let mut processed: Vec<(&Item, Processed)> = Vec::new();
        for it in &langs {
            report.pixels += it.html.matches("medium.com/_/stat").count();
            processed.push((it, process_html(&it.html)));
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
            match ensure_image(&agent, &page_dir.join("img"), r, *is_cover, args.force, &mut report) {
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

        for (it, pr) in &processed {
            let twin = langs.iter().find(|o| o.post_id != it.post_id);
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
            let text = format!("{}\n{}", pr.deck.clone().unwrap_or_default(), text_of(&pr.root));
            let words = count_words(&segmenter, &text);
            let wpm = if it.lang == Lang::Th { WPM_TH } else { WPM_EN };
            let minutes = ((words as f64 / wpm).round() as u32).max(1);

            let fm = FrontMatter {
                title: it.title.clone(),
                description: pr.deck.clone(),
                date: toml_dt(&it.published)?,
                updated: it.updated.as_ref().map(toml_dt).transpose()?,
                slug: slug.clone(),
                taxonomies: Taxonomies { tags: it.tags.clone() },
                extra: Extra {
                    medium_url: it.medium_url.clone(),
                    post_id: it.post_id.clone(),
                    story_id: sid.clone(),
                    twin_slug: twin.map(|_| slug.clone()),
                    twin_post_id: twin.map(|t| t.post_id.clone()),
                    reading_minutes: minutes,
                    word_count: words,
                    cover: cover.as_ref().map(|c| c.0.clone()),
                    cover_width: cover.as_ref().map(|c| c.1),
                    cover_height: cover.as_ref().map(|c| c.2),
                    cover_alt: cover.as_ref().map(|c| c.3.clone()),
                    headings: pr.headings.clone(),
                    images: images.clone(),
                },
            };
            let page = format!("+++\n{}+++\n\n{}\n", toml::to_string(&fm)?, body);
            let file = match it.lang {
                Lang::Th => "index.md",
                Lang::En => "index.en.md",
            };
            write_tracked(&root, &page_dir.join(file), &page, args.force, &mut report)?;
            summary.push((sid.clone(), it.lang.code(), it.title.clone(), images.len(), words, minutes));
        }
    }

    // ---------------- summary ----------------
    println!("\nsummary:");
    println!("  {:<12}  {:<4}  {:>4}  {:>5}  {:>3}  title", "story", "lang", "imgs", "words", "min");
    for (sid, lang, title, imgs, words, min) in &summary {
        println!("  {sid:<12}  {lang:<4}  {imgs:>4}  {words:>5}  {min:>3}  {title}");
    }
    println!(
        "\nauthor filter: {total} items in feed, {} kept, {filtered} skipped (creator != {:?} or link not under {prefix})",
        items.len(),
        args.author_name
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
    for f in &report.skipped {
        println!("  SKIPPED  {f} (differs from importer output; re-run with --force to overwrite)");
    }
    if !failures.is_empty() {
        eprintln!("\nFAILED: {} image(s) could not be downloaded; pages for those stories were not written:", failures.len());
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
    let last = percent_encoding::percent_decode_str(last).decode_utf8()?.into_owned();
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
        lang: detect_lang(&r.title),
        post_id,
        title: r.title,
        medium_url,
        url_slug,
        published,
        updated,
        tags: r.categories,
        html: r.html,
    })
}

fn is_thai(c: char) -> bool {
    ('\u{0E00}'..='\u{0E7F}').contains(&c)
}

fn detect_lang(title: &str) -> Lang {
    let letters = title.chars().filter(|c| c.is_alphabetic() || is_thai(*c)).count();
    let thai = title.chars().filter(|c| is_thai(*c)).count();
    if letters > 0 && thai as f64 / letters as f64 >= 0.3 { Lang::Th } else { Lang::En }
}

/// Thai-safe slug: keep letters, digits and Thai characters (incl. combining vowel/tone marks).
fn slugify(text: &str) -> String {
    let mut out = String::new();
    let mut dash = false;
    for c in text.chars().flat_map(char::to_lowercase) {
        if c == '\'' || c == '\u{2019}' {
            continue;
        }
        let keep = c.is_alphanumeric() || (is_thai(c) && !matches!(c, '\u{0E3F}' | '\u{0E4F}' | '\u{0E5A}' | '\u{0E5B}'));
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

fn auto_pair(items: &[&Item]) -> BTreeMap<String, Pair> {
    let mut cands = Vec::new();
    for e in items.iter().filter(|i| i.lang == Lang::En) {
        for t in items.iter().filter(|i| i.lang == Lang::Th) {
            cands.push(((e.published - t.published).num_seconds().abs(), *e, *t));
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
        pairs.insert(e.post_id.clone(), Pair { en: e.post_id.clone(), th: t.post_id.clone() });
    }
    pairs
}

fn resolve_pairs(root: &Path, items: &[Item], force: bool, report: &mut Report) -> Res<BTreeMap<String, Pair>> {
    let file = root.join("source").join("pairs.json");
    let existing = file.exists();
    let mut pairs: BTreeMap<String, Pair> = if existing {
        serde_json::from_str(&fs::read_to_string(&file)?)?
    } else {
        BTreeMap::new()
    };
    let paired: HashSet<String> = pairs.values().flat_map(|p| [p.en.clone(), p.th.clone()]).collect();
    let rest: Vec<&Item> = items.iter().filter(|i| !paired.contains(&i.post_id)).collect();
    let added = auto_pair(&rest);
    let n_added = added.len();
    pairs.extend(added);
    if !existing || n_added > 0 {
        let s = serde_json::to_string_pretty(&pairs)? + "\n";
        write_tracked(root, &file, &s, force, report)?;
    }
    if existing {
        println!(
            "pairs.json: existing file is authoritative{}",
            if n_added > 0 { format!(", {n_added} new pair(s) added") } else { String::new() }
        );
    }
    Ok(pairs)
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
        "p", "h1", "h2", "h3", "h4", "figure", "figcaption", "img", "pre", "br", "blockquote", "ul", "ol",
        "li", "a", "strong", "em", "b", "i", "u", "s", "code", "sup", "sub", "hr",
    ]
    .into_iter()
    .collect();
    let clean_content: HashSet<&str> =
        ["script", "style", "iframe", "object", "noscript", "template", "svg", "math", "textarea", "select"]
            .into_iter()
            .collect();
    let schemes: HashSet<&str> = ["http", "https", "mailto"].into_iter().collect();
    ammonia::Builder::empty()
        .tags(tags)
        .clean_content_tags(clean_content)
        .add_tag_attributes("a", &["href"])
        .add_tag_attributes("img", &["src", "alt", "width", "height"])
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
        NodeData::Element { attrs, .. } => {
            attrs.borrow().iter().find(|a| &*a.name.local == key).map(|a| a.value.to_string())
        }
        _ => None,
    }
}

fn mk_attr(key: &str, value: &str) -> Attribute {
    Attribute { name: QualName::new(None, ns!(), LocalName::from(key)), value: value.into() }
}

fn set_attrs(h: &Handle, list: Vec<Attribute>) {
    if let NodeData::Element { attrs, .. } = &h.data {
        *attrs.borrow_mut() = list;
    }
}

fn set_img_attrs(h: &Handle, src: &str, alt: &str, w: u32, ht: u32) {
    set_attrs(
        h,
        vec![mk_attr("src", src), mk_attr("alt", alt), mk_attr("width", &w.to_string()), mk_attr("height", &ht.to_string())],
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
    parent.children.borrow_mut().retain(|c| !Rc::ptr_eq(c, child));
}

fn img_ref(src: &str, alt: &str) -> ImgRef {
    let seg = src.split('?').next().unwrap_or("").rsplit('/').next().unwrap_or("").to_string();
    let (id, ext) = match seg.rfind('.') {
        Some(i) => (seg[..i].to_string(), seg[i + 1..].to_ascii_lowercase()),
        None => (seg.clone(), String::new()),
    };
    ImgRef { id, seg, ext, alt: alt.to_string(), original_url: src.to_string() }
}

fn process_html(html: &str) -> Processed {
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

    let elements = |r: &Handle| -> Vec<Handle> {
        r.children.borrow().iter().filter(|c| el_name(c).is_some()).cloned().collect()
    };

    // deck: first block before the first <figure>, if it is a short p or h3
    let mut deck = None;
    let blocks = elements(&root);
    let first_fig = blocks.iter().position(|b| el_name(b) == Some("figure"));
    if let (Some(first), Some(fi)) = (blocks.first(), first_fig) {
        if fi > 0 && matches!(el_name(first), Some("p") | Some("h3")) {
            let t = text_of(first).trim().to_string();
            if !t.is_empty() && t.chars().count() <= DECK_MAX_CHARS {
                deck = Some(t);
                remove_child(&root, first);
            }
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
            if s.is_empty() { "section".to_string() } else { s }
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
        .map(|n| img_ref(&attr(n, "src").unwrap(), &attr(n, "alt").unwrap_or_default()))
        .collect();
    let mut cover_index = None;
    if let Some(fig) = elements(&root).into_iter().find(|b| el_name(b) == Some("figure")) {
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

    Processed { _dom: dom, root, deck, headings, image_nodes, images, cover_index }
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

const BLOCK_START: &[&str] = &["p", "h1", "h2", "h3", "h4", "figure", "ul", "ol", "blockquote", "pre", "hr"];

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
    let opts = SerializeOpts { traversal_scope: TraversalScope::ChildrenOnly(None), ..Default::default() };
    serialize(&mut out, &SerializableHandle::from(root.clone()), opts)?;
    let mut s = String::from_utf8(out)?;
    s = s.replace("\r\n", "\n").replace('\r', "\n").replace('\n', "&#10;");
    s = s.replace("{{", "&#123;{").replace("{%", "&#123;%").replace("{#", "&#123;#");
    if !first_ok {
        s = format!("<div>{s}</div>");
    }
    Ok(s)
}

fn count_words(seg: &icu_segmenter::WordSegmenterBorrowed<'static>, text: &str) -> u32 {
    let mut n = 0;
    let mut it = seg.segment_str(text).iter_with_word_type();
    // the word type returned with a breakpoint describes the segment that ends there
    while let Some((_, wt)) = it.next() {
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
    let body = resp.body_mut().with_config().limit(MAX_IMAGE_BYTES).read_to_vec()?;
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
        urls.push(format!("https://cdn-images-1.medium.com/v2/resize:fit:1600/{}", r.seg));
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

fn write_tracked(root: &Path, file: &Path, content: &str, force: bool, report: &mut Report) -> Res<()> {
    let rel = file.strip_prefix(root).unwrap_or(file).display().to_string();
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
