//! Pages already on disk, the record of what the importer last wrote, and address redirects.

use super::*;

/// A page file under content/posts/.
pub struct DiskPage {
    /// folder name
    pub slug: String,
    pub lang: Lang,
    pub fm: FrontMatter,
    pub body: String,
    pub raw: String,
    /// hand translation (docs/TRANSLATION.md)
    pub translated: bool,
}

impl DiskPage {
    pub fn rel(&self) -> String {
        page_rel(&self.slug, self.lang)
    }
}

pub fn page_rel(slug: &str, lang: Lang) -> String {
    let file = match lang {
        Lang::Th => "index.md",
        Lang::En => "index.en.md",
    };
    format!("content/posts/{slug}/{file}")
}

/// (path, reason) of a page that cannot be read.
pub type BrokenPage = (String, String);

pub fn load_pages(root: &Path) -> Res<(Vec<DiskPage>, Vec<BrokenPage>)> {
    let mut pages = Vec::new();
    let mut broken = Vec::new();
    for slug in dir_names(&root.join("content/posts")) {
        for lang in [Lang::Th, Lang::En] {
            let rel = page_rel(&slug, lang);
            let path = root.join(&rel);
            if !path.exists() {
                continue;
            }
            let raw = fs::read_to_string(&path)?;
            let parsed = translation::split_page(&raw)
                .ok_or_else(|| "no +++ front matter".to_string())
                .and_then(|(fm, body)| {
                    toml::from_str::<FrontMatter>(fm)
                        .map(|fm| (fm, body.to_string()))
                        .map_err(|e| norm_ws(&e.to_string()))
                });
            match parsed {
                Ok((fm, body)) => pages.push(DiskPage {
                    slug: slug.clone(),
                    lang,
                    translated: fm.extra.translated == Some(true),
                    fm,
                    body,
                    raw,
                }),
                Err(e) => broken.push((rel, e)),
            }
        }
    }
    Ok((pages, broken))
}

/// Sorted names of the folders in `dir` (empty when it does not exist).
pub fn dir_names(dir: &Path) -> Vec<String> {
    let mut v: Vec<String> = fs::read_dir(dir)
        .into_iter()
        .flatten()
        .filter_map(|e| e.ok())
        .filter(|e| e.path().is_dir())
        .map(|e| e.file_name().to_string_lossy().into_owned())
        .collect();
    v.sort();
    v
}

/// Write through a temporary file, so a killed run never leaves half a file behind.
pub fn write_file(path: &Path, bytes: &[u8]) -> Res<()> {
    let dir = path.parent().ok_or("path without parent")?;
    fs::create_dir_all(dir)?;
    let name = path.file_name().unwrap_or_default().to_string_lossy();
    let tmp = dir.join(format!(".{name}.tmp"));
    fs::write(&tmp, bytes)?;
    fs::rename(&tmp, path)?;
    Ok(())
}

// ---------------- what the importer last wrote ----------------

/// FNV-1a, 64 bit: only has to notice that a file was changed.
pub fn content_hash(s: &str) -> String {
    let h = s.bytes().fold(0xcbf2_9ce4_8422_2325_u64, |h, b| {
        (h ^ u64::from(b)).wrapping_mul(0x0100_0000_01b3)
    });
    format!("{h:016x}")
}

/// source/imported.json: how a page looked when the importer last wrote it. A page that no longer
/// matches was changed by hand.
#[derive(Serialize, Deserialize, Default, Clone, PartialEq)]
pub struct Imported {
    /// alt texts from source/alts.toml that are on the pages now: image id -> language -> text
    #[serde(default)]
    pub alts: AltTexts,
    /// "<slug>/index.md" -> "<hash of the page> <hash of the Medium source, when known>"
    #[serde(default)]
    pub pages: BTreeMap<String, String>,
    /// hand translations: Thai post id -> "<hash of the Thai text> <hash of the English text>" as
    /// they were when the two last matched (translation::follow)
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub translations: BTreeMap<String, String>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Record {
    pub page: String,
    pub source: Option<String>,
}

impl Imported {
    fn file(root: &Path) -> PathBuf {
        root.join("source/imported.json")
    }

    /// None when the file does not exist yet.
    pub fn load(root: &Path) -> Res<Option<Self>> {
        read_json(&Self::file(root))
    }

    pub fn save(&self, root: &Path) -> Res<()> {
        let s = serde_json::to_string_pretty(self)? + "\n";
        write_file(&Self::file(root), s.as_bytes())
    }

    fn key(rel: &str) -> &str {
        rel.strip_prefix("content/posts/").unwrap_or(rel)
    }

    pub fn get(&self, rel: &str) -> Option<Record> {
        let v = self.pages.get(Self::key(rel))?;
        let (page, source) = match v.split_once(' ') {
            Some((p, s)) => (p, Some(s.to_string())),
            None => (v.as_str(), None),
        };
        Some(Record {
            page: page.to_string(),
            source,
        })
    }

    pub fn set(&mut self, rel: &str, r: &Record) {
        let v = match &r.source {
            Some(s) => format!("{} {s}", r.page),
            None => r.page.clone(),
        };
        self.pages.insert(Self::key(rel).to_string(), v);
    }

    pub fn remove(&mut self, rel: &str) {
        self.pages.remove(Self::key(rel));
    }

    /// Page hashes only: a newly learned source hash alone is not worth a commit.
    pub fn page_hashes(&self) -> BTreeMap<&str, &str> {
        self.pages
            .iter()
            .map(|(k, v)| (k.as_str(), v.split(' ').next().unwrap_or("")))
            .collect()
    }
}

/// Read a JSON file; None when it does not exist.
pub fn read_json<T: serde::de::DeserializeOwned>(file: &Path) -> Res<Option<T>> {
    if !file.exists() {
        return Ok(None);
    }
    let v = serde_json::from_str(&fs::read_to_string(file)?)
        .map_err(|e| format!("{}: {e}", file.display()))?;
    Ok(Some(v))
}

// ---------------- redirects ----------------

fn address(lang: Lang, slug: &str) -> String {
    match lang {
        Lang::Th => format!("/posts/{slug}/"),
        Lang::En => format!("/en/posts/{slug}/"),
    }
}

fn redirect_dir(lang: Lang) -> &'static str {
    match lang {
        Lang::Th => "static/posts",
        Lang::En => "static/en/posts",
    }
}

/// Slugs that answer with a redirect today; a new story must not take them.
pub fn redirect_slugs(root: &Path) -> Vec<String> {
    [Lang::Th, Lang::En]
        .into_iter()
        .flat_map(|l| dir_names(&root.join(redirect_dir(l))))
        .collect()
}

fn html_escape(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

fn redirect_page(lang: Lang, slug: &str, title: &str) -> String {
    let to = address(lang, slug);
    let title = html_escape(title);
    let (code, head, desc, link) = match lang {
        Lang::Th => (
            "th",
            "บทความนี้ย้ายที่แล้ว",
            format!("บทความเรื่อง {title} ย้ายไปอยู่ที่ลิงก์ใหม่"),
            "บทความนี้ย้ายไปที่ลิงก์ใหม่",
        ),
        Lang::En => (
            "en",
            "This story has moved",
            format!("The story {title} has moved to a new link"),
            "This story has moved to a new link",
        ),
    };
    format!(
        r#"<!doctype html>
<html lang="{code}">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>{head} - kuzop.com</title>
<meta name="description" content="{desc}">
<meta name="robots" content="noindex">
<link rel="canonical" href="https://kuzop.com{to}">
<meta http-equiv="refresh" content="0; url={to}">
</head>
<body>
<p><a href="{to}">{link}</a></p>
</body>
</html>
"#
    )
}

/// A page that left its address: (language, old slug, new slug, title).
pub type Move = (Lang, String, String, String);

/// Leave a redirect at every address a page moved away from, keep older redirects pointing at the
/// final address, and drop redirects from addresses that have a page again.
pub fn update_redirects(root: &Path, moves: &[Move], report: &mut Report) -> Res<()> {
    let has_page = |lang: Lang, slug: &str| root.join(page_rel(slug, lang)).exists();
    for lang in [Lang::Th, Lang::En] {
        for slug in dir_names(&root.join(redirect_dir(lang))) {
            let rel = format!("{}/{slug}/index.html", redirect_dir(lang));
            let Ok(old) = fs::read_to_string(root.join(&rel)) else {
                continue;
            };
            if !old.contains("http-equiv=\"refresh\"") {
                continue;
            }
            if has_page(lang, &slug) {
                fs::remove_dir_all(root.join(redirect_dir(lang)).join(&slug))?;
                report.removed.push(rel);
                continue;
            }
            let mut new = old.clone();
            for (l, from, to, _) in moves {
                if *l == lang && !has_page(lang, from) {
                    new = new.replace(&address(lang, from), &address(lang, to));
                }
            }
            if new != old {
                write_file(&root.join(&rel), new.as_bytes())?;
                report.written.push(rel);
            }
        }
    }
    for (lang, from, to, title) in moves {
        if from == to || has_page(*lang, from) {
            continue;
        }
        let rel = format!("{}/{from}/index.html", redirect_dir(*lang));
        write_file(&root.join(&rel), redirect_page(*lang, to, title).as_bytes())?;
        report.written.push(rel);
    }
    Ok(())
}

/// source/moved.json { "<old slug>": "<slug now>" }: the newsletter knows stories by their slug, and
/// one that moved (paired by hand) is not a new story. An old slug that has a page again is dropped.
pub fn update_moved(root: &Path, moves: &[Move], report: &mut Report) -> Res<()> {
    let has_page = |slug: &str| {
        [Lang::Th, Lang::En]
            .iter()
            .any(|l| root.join(page_rel(slug, *l)).exists())
    };
    let old: Option<BTreeMap<String, String>> = read_json(&root.join("source/moved.json"))?;
    let mut map = old.clone().unwrap_or_default();
    if old.is_none() {
        // the moves made before this file existed are in the redirect pages
        for lang in [Lang::Th, Lang::En] {
            let prefix = format!("url={}/", address(lang, "").trim_end_matches('/'));
            for slug in dir_names(&root.join(redirect_dir(lang))) {
                let file = root.join(redirect_dir(lang)).join(&slug).join("index.html");
                let page = fs::read_to_string(file).unwrap_or_default();
                if let Some((_, rest)) = page.split_once(&prefix)
                    && let Some((to, _)) = rest.split_once("/\"")
                {
                    map.insert(slug, to.to_string());
                }
            }
        }
    }
    for (_, from, to, _) in moves.iter().filter(|m| m.1 != m.2) {
        map.insert(from.clone(), to.clone());
    }
    map.retain(|from, _| !has_page(from));
    // always the slug the story has now, also after it moved twice
    let steps = map.clone();
    for to in map.values_mut() {
        for _ in 0..steps.len() {
            match steps.get(to.as_str()) {
                Some(next) => to.clone_from(next),
                None => break,
            }
        }
    }
    map.retain(|from, to| from != to);
    if old.is_none() && map.is_empty() {
        return Ok(());
    }
    save_json(root, "source/moved.json", old.as_ref(), &map, report)
}
