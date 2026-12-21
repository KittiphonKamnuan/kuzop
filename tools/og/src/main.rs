//! kuzop-og: render one Open Graph image (1200x630 PNG) per article and language.
//!
//! Layout and rules: design/DESIGN.md R3.1, template design/og-template.svg.
//! Output (gitignored, generated at build/publish time):
//!   <out>/<lang>/<slug>-<hash12>.png   hash = sha256 of everything that affects the pixels
//!   <out>/manifest.json                { "th": { "<slug>": "/og/th/<slug>-<hash>.png" }, "en": {...} }
//! templates/partials/head.html reads the manifest with load_data and emits og:image.

use std::collections::{BTreeMap, HashMap};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::sync::Arc;

use chrono::{DateTime, Datelike, FixedOffset};
use clap::Parser;
use icu_segmenter::WordSegmenter;
use icu_segmenter::options::WordBreakInvariantOptions;
use resvg::{tiny_skia, usvg};
use sha2::{Digest, Sha256};

/// Bump when the rendering code changes in a way that changes pixels.
const GEN_VERSION: &str = "kuzop-og 2";

const TITLE_X: f32 = 80.0;
const TITLE_TOP: f32 = 160.0;
const TITLE_MAX_W: f32 = 1040.0;
const MAX_LINES: usize = 3;
const SIZES_TH: [f32; 3] = [60.0, 54.0, 48.0];
const SIZES_EN: [f32; 3] = [64.0, 56.0, 50.0];
const LH_TH: f32 = 1.4;
const LH_EN: f32 = 1.18;
const ELLIPSIS: &str = "\u{2026}";
const FAMILY: &str = "IBM Plex Sans Thai";
/// Bangkok, UTC+7 (no DST): dates on the image match the site's dates.
const TZ_SECS: i32 = 7 * 3600;

#[derive(Parser)]
#[command(name = "kuzop-og", about = "Render per-article Open Graph images")]
struct Args {
    /// Site root (contains config.toml, content/, design/).
    #[arg(long, default_value = ".")]
    root: PathBuf,
    /// Directory with plex-thai-400.ttf and plex-thai-600.ttf (made by tools/og/fonts.py).
    #[arg(long)]
    fonts: PathBuf,
    /// SVG template, relative to --root.
    #[arg(long, default_value = "design/og-template.svg")]
    template: PathBuf,
    /// Output directory, relative to --root.
    #[arg(long, default_value = "static/og")]
    out: PathBuf,
    /// Optional cache of rendered PNGs by hash, shared between builds.
    #[arg(long)]
    cache: Option<PathBuf>,
}

type Res<T> = Result<T, Box<dyn std::error::Error>>;

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("error: {e}");
            ExitCode::FAILURE
        }
    }
}

// ---------------- site data ----------------

struct SiteText {
    th_months: Vec<String>,
    th_year_offset: i32,
    nobreak: Vec<String>,
    readtime: HashMap<String, (String, String)>,
}

fn load_site_text(config: &str) -> Res<SiteText> {
    let v: toml::Table = config.parse()?;
    let extra = v
        .get("extra")
        .and_then(|e| e.as_table())
        .ok_or("config.toml: no [extra]")?;
    let strs = |key: &str| -> Vec<String> {
        extra
            .get(key)
            .and_then(|a| a.as_array())
            .map(|a| {
                a.iter()
                    .filter_map(|s| s.as_str().map(str::to_string))
                    .collect()
            })
            .unwrap_or_default()
    };
    let th_months = strs("th_months");
    if th_months.len() != 12 {
        return Err("config.toml: extra.th_months must have 12 entries".into());
    }
    let tr = |t: Option<&toml::Value>| -> (String, String) {
        let get = |k: &str| {
            t.and_then(|t| t.get(k))
                .and_then(|s| s.as_str())
                .unwrap_or("")
                .to_string()
        };
        (get("readtime_a"), get("readtime_b"))
    };
    let mut readtime = HashMap::new();
    readtime.insert("th".to_string(), tr(v.get("translations")));
    readtime.insert(
        "en".to_string(),
        tr(v.get("languages")
            .and_then(|l| l.get("en"))
            .and_then(|e| e.get("translations"))),
    );
    Ok(SiteText {
        th_months,
        th_year_offset: extra
            .get("th_year_offset")
            .and_then(|x| x.as_integer())
            .unwrap_or(0) as i32,
        nobreak: strs("og_nobreak"),
        readtime,
    })
}

#[derive(Debug)]
struct PageInfo {
    lang: String,
    slug: String,
    title: String,
    date: DateTime<FixedOffset>,
    minutes: i64,
}

fn read_page(path: &Path, lang: &str) -> Res<PageInfo> {
    let s = fs::read_to_string(path)?;
    let fm = s
        .strip_prefix("+++\n")
        .and_then(|r| r.split_once("\n+++"))
        .map(|(f, _)| f)
        .ok_or_else(|| format!("{}: no +++ front matter", path.display()))?;
    let v: toml::Table = fm.parse()?;
    let extra = v.get("extra").and_then(|e| e.as_table());
    let headline = extra
        .and_then(|e| e.get("headline"))
        .and_then(|h| h.as_str())
        .filter(|h| !h.is_empty());
    let title = headline
        .or_else(|| v.get("title").and_then(|t| t.as_str()))
        .ok_or_else(|| format!("{}: no title", path.display()))?
        .to_string();
    let date = v
        .get("date")
        .map(|d| d.to_string())
        .ok_or_else(|| format!("{}: no date", path.display()))?;
    let date = DateTime::parse_from_rfc3339(date.trim_matches('"'))?
        .with_timezone(&FixedOffset::east_opt(TZ_SECS).unwrap());
    let slug = match v.get("slug").and_then(|s| s.as_str()) {
        Some(s) => s.to_string(),
        None => path
            .parent()
            .and_then(|p| p.file_name())
            .unwrap()
            .to_string_lossy()
            .into_owned(),
    };
    let minutes = extra
        .and_then(|e| e.get("reading_minutes"))
        .and_then(|m| m.as_integer())
        .unwrap_or(1);
    Ok(PageInfo {
        lang: lang.to_string(),
        slug,
        title,
        date,
        minutes,
    })
}

const EN_MONTHS: [&str; 12] = [
    "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
];

fn meta_line(p: &PageInfo, site: &SiteText) -> String {
    let d = p.date;
    let date = if p.lang == "th" {
        format!(
            "{} {} {}",
            d.day(),
            site.th_months[d.month0() as usize],
            d.year() + site.th_year_offset
        )
    } else {
        format!(
            "{} {}, {}",
            EN_MONTHS[d.month0() as usize],
            d.day(),
            d.year()
        )
    };
    let (a, b) = site.readtime.get(&p.lang).cloned().unwrap_or_default();
    format!("{date} \u{b7} {a}{}{b}", p.minutes)
}

// ---------------- title cleanup ----------------

/// Characters the OG fonts (IBM Plex Sans Thai) cannot draw and that would render as a
/// missing-glyph box: emoji and pictographs, variation selectors, ZWJ, keycap combiner,
/// regional indicators and emoji tag characters.
fn is_unrenderable(c: char) -> bool {
    matches!(c as u32,
        0x1F000..=0x1FAFF   // emoji, pictographs, regional indicators, symbols
        | 0x2600..=0x27BF   // misc symbols, dingbats
        | 0x2B00..=0x2BFF   // arrows and symbols used as emoji
        | 0xFE00..=0xFE0F   // variation selectors
        | 0x200D            // zero width joiner
        | 0x20E3            // combining enclosing keycap
        | 0xE0020..=0xE007F // tag characters
    )
}

/// Title as drawn on the image: unrenderable characters removed, spaces collapsed.
/// The page's og:image:alt keeps the full original title.
fn image_title(title: &str) -> String {
    let kept: String = title.chars().filter(|c| !is_unrenderable(*c)).collect();
    kept.split_whitespace().collect::<Vec<_>>().join(" ")
}

// ---------------- line breaking ----------------

#[derive(Debug, Clone, PartialEq)]
struct Token {
    text: String,
    space_after: bool,
}

const OPENERS: &[char] = &['\u{201C}', '\u{2018}', '(', '[', '"', '\''];

/// Word tokens for line breaking (DESIGN.md R3.1): word segmentation (Thai dictionary),
/// punctuation glued to its word, spaces as break opportunities, and no breaks inside
/// words of the no-break lexicon.
fn tokenize(text: &str, nobreak: &[String]) -> Vec<Token> {
    let seg = WordSegmenter::new_dictionary(WordBreakInvariantOptions::default());
    let mut protected: Vec<(usize, usize)> = Vec::new();
    for w in nobreak.iter().filter(|w| !w.is_empty()) {
        let mut from = 0;
        while let Some(i) = text[from..].find(w.as_str()) {
            protected.push((from + i, from + i + w.len()));
            from += i + w.len();
        }
    }
    let inside = |p: usize| protected.iter().any(|&(a, b)| a < p && p < b);

    let mut tokens: Vec<Token> = Vec::new();
    let mut prefix = String::new();
    let mut open = false; // the last token can still take more text
    let mut prev = 0;
    for (pos, wt) in seg.segment_str(text).iter_with_word_type() {
        if pos == 0 {
            continue;
        }
        let s = &text[prev..pos];
        let start = prev;
        prev = pos;
        if s.chars().all(char::is_whitespace) {
            if let Some(t) = tokens.last_mut() {
                t.space_after = true;
            }
            open = false;
            continue;
        }
        let glue = open && inside(start);
        if wt.is_word_like() || glue {
            if glue {
                let t = tokens.last_mut().unwrap();
                t.text.push_str(s);
            } else {
                tokens.push(Token {
                    text: format!("{prefix}{s}"),
                    space_after: false,
                });
                prefix.clear();
            }
            open = true;
        } else if s.chars().all(|c| OPENERS.contains(&c)) {
            prefix.push_str(s);
        } else if let (true, Some(t)) = (open, tokens.last_mut()) {
            t.text.push_str(s);
        } else {
            tokens.push(Token {
                text: format!("{prefix}{s}"),
                space_after: false,
            });
            prefix.clear();
            open = true;
        }
    }
    if !prefix.is_empty() {
        tokens.push(Token {
            text: prefix,
            space_after: false,
        });
    }
    tokens
}

fn join(tokens: &[Token]) -> String {
    let mut s = String::new();
    for (i, t) in tokens.iter().enumerate() {
        s.push_str(&t.text);
        if t.space_after && i + 1 < tokens.len() {
            s.push(' ');
        }
    }
    s
}

trait Measure {
    fn width(&mut self, text: &str, size: f32) -> f32;
}

/// Greedy fill. Returns the lines as token slices.
fn fill(tokens: &[Token], size: f32, m: &mut dyn Measure) -> Vec<Vec<Token>> {
    let mut lines: Vec<Vec<Token>> = Vec::new();
    let mut cur: Vec<Token> = Vec::new();
    for t in tokens {
        let mut cand = cur.clone();
        cand.push(t.clone());
        if cur.is_empty() || m.width(&join(&cand), size) <= TITLE_MAX_W {
            cur = cand;
        } else {
            lines.push(std::mem::take(&mut cur));
            cur.push(t.clone());
        }
    }
    if !cur.is_empty() {
        lines.push(cur);
    }
    lines
}

fn trim_for_ellipsis(s: &str) -> &str {
    s.trim_end_matches(|c: char| c.is_whitespace() || ",.:;!?-\u{2013}\u{2014}\u{00B7}".contains(c))
}

/// Pick the largest size that fits in MAX_LINES; at the smallest size truncate line 3
/// at a word boundary with an ellipsis. Returns (size, line strings, truncated).
fn layout(
    title: &str,
    lang: &str,
    nobreak: &[String],
    m: &mut dyn Measure,
) -> (f32, Vec<String>, bool) {
    let tokens = tokenize(title, nobreak);
    let sizes: &[f32] = if lang == "th" { &SIZES_TH } else { &SIZES_EN };
    for &size in sizes {
        let lines = fill(&tokens, size, m);
        if lines.len() <= MAX_LINES {
            return (size, lines.iter().map(|l| join(l)).collect(), false);
        }
    }
    let size = *sizes.last().unwrap();
    let lines = fill(&tokens, size, m);
    let mut out: Vec<String> = lines[..MAX_LINES - 1].iter().map(|l| join(l)).collect();
    let mut last = lines[MAX_LINES - 1].clone();
    loop {
        let cand = format!("{}{ELLIPSIS}", trim_for_ellipsis(&join(&last)));
        if last.len() <= 1 || m.width(&cand, size) <= TITLE_MAX_W {
            out.push(cand);
            break;
        }
        last.pop();
    }
    (size, out, true)
}

// ---------------- rendering ----------------

fn esc(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

struct Renderer {
    resolver: usvg::FontdbResolver,
    cache: HashMap<(u32, String), f32>,
}

impl Renderer {
    fn new(fonts: &Path) -> Res<Self> {
        let mut db = usvg::fontdb::Database::new();
        for w in ["400", "600"] {
            db.load_font_data(fs::read(fonts.join(format!("plex-thai-{w}.ttf")))?);
        }
        let families: Vec<String> = db
            .faces()
            .flat_map(|f| f.families.iter().map(|(n, _)| n.clone()))
            .collect();
        if !families.iter().any(|f| f == FAMILY) {
            return Err(format!(
                "fonts in {} do not provide family {FAMILY:?}: {families:?}",
                fonts.display()
            )
            .into());
        }
        db.set_sans_serif_family(FAMILY);
        let db = Arc::new(db);
        Ok(Renderer {
            resolver: usvg::FontdbResolver::new(move || db),
            cache: HashMap::new(),
        })
    }

    fn tree(&self, svg: &str) -> Res<usvg::Tree> {
        let opt = usvg::Options {
            font_family: FAMILY.to_string(),
            ..Default::default()
        };
        let resolvers = usvg::Resolvers {
            font: &self.resolver,
            ..Default::default()
        };
        Ok(usvg::Tree::from_str(svg, &opt, &resolvers)?)
    }

    fn png(&self, svg: &str) -> Res<Vec<u8>> {
        let tree = self.tree(svg)?;
        let size = tree.size().to_int_size();
        let mut pixmap = tiny_skia::Pixmap::new(size.width(), size.height()).ok_or("bad size")?;
        resvg::render(&tree, tiny_skia::Transform::default(), &mut pixmap.as_mut());
        Ok(pixmap.encode_png()?)
    }
}

impl Measure for Renderer {
    /// Ink extent from the pen start, as rendered by usvg with the same fonts.
    fn width(&mut self, text: &str, size: f32) -> f32 {
        let key = (size.to_bits(), text.to_string());
        if let Some(w) = self.cache.get(&key) {
            return *w;
        }
        let svg = format!(
            r#"<svg xmlns="http://www.w3.org/2000/svg" width="4000" height="200"><text x="0" y="100" font-family="{FAMILY}" font-weight="600" font-size="{size}">{}</text></svg>"#,
            esc(text)
        );
        let w = self
            .tree(&svg)
            .ok()
            .and_then(|t| t.root().abs_bounding_box().map(|b| b.right()))
            .unwrap_or(f32::MAX);
        self.cache.insert(key, w);
        w
    }
}

fn fill_template(template: &str, lang: &str, size: f32, lines: &[String], meta: &str) -> String {
    let lh = size * if lang == "th" { LH_TH } else { LH_EN };
    let tspans: String = lines
        .iter()
        .enumerate()
        .map(|(i, l)| {
            let y = TITLE_TOP + size + i as f32 * lh;
            format!(r#"<tspan x="{TITLE_X}" y="{y:.2}">{}</tspan>"#, esc(l))
        })
        .collect();
    template
        .replace("{{LANG}}", lang)
        .replace("{{SIZE}}", &format!("{size}"))
        .replace("{{META}}", &esc(meta))
        .replace("{{LINES}}", &tspans)
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

// ---------------- main ----------------

fn run() -> Res<()> {
    let args = Args::parse();
    let root = &args.root;
    let site = load_site_text(&fs::read_to_string(root.join("config.toml"))?)?;
    let template = fs::read_to_string(root.join(&args.template))?;
    for ph in ["{{LANG}}", "{{SIZE}}", "{{META}}", "{{LINES}}"] {
        if !template.contains(ph) {
            return Err(format!("template has no {ph} placeholder").into());
        }
    }
    let mut font_hash = Sha256::new();
    for w in ["400", "600"] {
        font_hash.update(fs::read(args.fonts.join(format!("plex-thai-{w}.ttf")))?);
    }
    let font_hash = font_hash.finalize();
    let mut r = Renderer::new(&args.fonts)?;

    let mut pages = Vec::new();
    let mut dirs: Vec<PathBuf> = fs::read_dir(root.join("content/posts"))?
        .filter_map(|e| e.ok().map(|e| e.path()))
        .filter(|p| p.is_dir())
        .collect();
    dirs.sort();
    for d in &dirs {
        for (file, lang) in [("index.md", "th"), ("index.en.md", "en")] {
            let p = d.join(file);
            if p.exists() {
                pages.push(read_page(&p, lang)?);
            }
        }
    }

    let out = root.join(&args.out);
    let mut manifest: BTreeMap<String, BTreeMap<String, String>> = BTreeMap::new();
    let (mut rendered, mut reused, mut truncated) = (0, 0, 0);
    let mut max_bytes = 0u64;
    for p in &pages {
        let (size, lines, cut) = layout(&image_title(&p.title), &p.lang, &site.nobreak, &mut r);
        truncated += cut as usize;
        let svg = fill_template(&template, &p.lang, size, &lines, &meta_line(p, &site));
        let mut h = Sha256::new();
        h.update(GEN_VERSION.as_bytes());
        h.update(font_hash);
        h.update(svg.as_bytes());
        let hash = hex(&h.finalize())[..12].to_string();
        let name = format!("{}-{hash}.png", p.slug);
        let dir = out.join(&p.lang);
        fs::create_dir_all(&dir)?;
        let target = dir.join(&name);
        if !target.exists() {
            let cached = args.cache.as_ref().map(|c| c.join(format!("{hash}.png")));
            match cached.as_ref().filter(|c| c.exists()) {
                Some(c) => {
                    fs::copy(c, &target)?;
                    reused += 1;
                }
                None => {
                    let png = r.png(&svg)?;
                    fs::write(&target, &png)?;
                    if let Some(c) = &cached {
                        fs::create_dir_all(c.parent().unwrap())?;
                        fs::write(c, &png)?;
                    }
                    rendered += 1;
                }
            }
        } else {
            reused += 1;
        }
        max_bytes = max_bytes.max(fs::metadata(&target)?.len());
        manifest.entry(p.lang.clone()).or_default().insert(
            p.slug.clone(),
            format!(
                "/{}/{}/{name}",
                args.out.file_name().unwrap().to_string_lossy(),
                p.lang
            ),
        );
        println!(
            "{} {:<3} {:>2}px {} line(s){}  {}",
            p.lang,
            "",
            size,
            lines.len(),
            if cut { " truncated" } else { "" },
            name
        );
    }

    // remove stale generated images (pattern <slug>-<12 hex>.png only)
    let mut removed = 0;
    for (lang, files) in &manifest {
        let keep: Vec<&str> = files
            .values()
            .map(|f| f.rsplit('/').next().unwrap())
            .collect();
        for e in fs::read_dir(out.join(lang))? {
            let name = e?.file_name().to_string_lossy().into_owned();
            let generated = name.len() > 17
                && name.ends_with(".png")
                && name[name.len() - 17..name.len() - 4].starts_with('-')
                && name[name.len() - 16..name.len() - 4]
                    .chars()
                    .all(|c| c.is_ascii_hexdigit());
            if generated && !keep.contains(&name.as_str()) {
                fs::remove_file(out.join(lang).join(&name))?;
                removed += 1;
            }
        }
    }
    fs::write(
        out.join("manifest.json"),
        serde_json::to_string_pretty(&manifest)? + "\n",
    )?;
    println!(
        "og: {} pages, {rendered} rendered, {reused} reused, {truncated} truncated titles, {removed} stale removed, largest {} bytes",
        pages.len(),
        max_bytes
    );
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 10 px per char: deterministic stand-in for font metrics.
    struct Fixed;
    impl Measure for Fixed {
        fn width(&mut self, text: &str, size: f32) -> f32 {
            text.chars().count() as f32 * size / 6.0
        }
    }

    fn texts(t: &[Token]) -> Vec<&str> {
        t.iter().map(|t| t.text.as_str()).collect()
    }

    #[test]
    fn image_title_drops_emoji_and_collapses_spaces() {
        assert_eq!(
            image_title("🚀 เปรียบเทียบ Performance: NestJS vs Actix-web vs Gin vs FastAPI"),
            "เปรียบเทียบ Performance: NestJS vs Actix-web vs Gin vs FastAPI"
        );
        // ZWJ sequence, variation selector, keycap, flag
        assert_eq!(
            image_title("a 👩\u{200D}💻 b ❤\u{FE0F} c 1\u{FE0F}\u{20E3} d 🇹🇭 e"),
            "a b c 1 d e"
        );
        // Thai, Latin punctuation and typographic quotes are kept
        let t = "หมดยุค AI ช่วยแค่เติมโค้ด! เจาะลึก “IBM Bob” — 2.5 เท่า…";
        assert_eq!(image_title(t), t);
    }

    #[test]
    fn tokens_glue_punctuation_and_keep_spaces() {
        let t = tokenize("Grafana Tempo 3.0: “AI” (test)", &[]);
        assert_eq!(texts(&t), ["Grafana", "Tempo", "3.0:", "“AI”", "(test)"]);
        assert!(t[0].space_after && t[2].space_after && !t[4].space_after);
    }

    #[test]
    fn thai_is_split_into_words_not_characters() {
        let t = tokenize("ผ่าสถาปัตยกรรม Grafana", &[]);
        assert!(t.len() >= 3, "{t:?}");
        assert_eq!(join(&t), "ผ่าสถาปัตยกรรม Grafana");
        for tok in &t {
            // no token starts with a Thai combining mark
            let c = tok.text.chars().next().unwrap();
            assert!(
                !('\u{0E31}'..='\u{0E3A}').contains(&c) && !('\u{0E47}'..='\u{0E4E}').contains(&c),
                "{t:?}"
            );
        }
    }

    #[test]
    fn nobreak_lexicon_is_respected() {
        let lex = vec!["เอเจนต์".to_string()];
        let t = tokenize("เอเจนต์คู่ใจนักพัฒนา", &lex);
        assert!(t.iter().any(|x| x.text.starts_with("เอเจนต์")), "{t:?}");
        assert!(!t.iter().any(|x| x.text == "เอ"), "{t:?}");
    }

    #[test]
    fn step_down_then_truncate_with_ellipsis() {
        let mut m = Fixed;
        let (size, lines, cut) = layout("short title", "en", &[], &mut m);
        assert_eq!((size, lines.len(), cut), (64.0, 1, false));
        let long = "word ".repeat(200);
        let (size, lines, cut) = layout(long.trim(), "en", &[], &mut m);
        assert_eq!((size, lines.len(), cut), (50.0, 3, true));
        assert!(lines[2].ends_with(ELLIPSIS) && !lines[2].contains(" \u{2026}"));
        assert!(m.width(&lines[2], 50.0) <= TITLE_MAX_W);
    }

    #[test]
    fn meta_lines_match_site_strings() {
        let site = load_site_text(
            r#"
[translations]
readtime_a = "อ่าน "
readtime_b = " นาที"
[languages.en.translations]
readtime_a = ""
readtime_b = " min read"
[extra]
th_year_offset = 0
th_months = ["ม.ค.","ก.พ.","มี.ค.","เม.ย.","พ.ค.","มิ.ย.","ก.ค.","ส.ค.","ก.ย.","ต.ค.","พ.ย.","ธ.ค."]
"#,
        )
        .unwrap();
        let tz = FixedOffset::east_opt(TZ_SECS).unwrap();
        // 2026-06-03 20:00 UTC is 4 June in Bangkok
        let d = DateTime::parse_from_rfc3339("2026-06-03T20:00:00Z")
            .unwrap()
            .with_timezone(&tz);
        let th = PageInfo {
            lang: "th".into(),
            slug: "s".into(),
            title: "t".into(),
            date: d,
            minutes: 8,
        };
        assert_eq!(meta_line(&th, &site), "4 มิ.ย. 2026 · อ่าน 8 นาที");
        let en = PageInfo {
            lang: "en".into(),
            minutes: 19,
            ..th
        };
        assert_eq!(meta_line(&en, &site), "Jun 4, 2026 · 19 min read");
    }
}
