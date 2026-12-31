//! Allow-list of story ids loaded from the static site's stories JSON file.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::{Arc, RwLock};
use std::time::Duration;

use serde::Deserialize;

use crate::recommend::Model;

pub const MAX_ID_LEN: usize = 200;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct StoryMeta {
    pub id: String,
    pub title_th: Option<String>,
    pub title_en: Option<String>,
    pub url_th: Option<String>,
    pub url_en: Option<String>,
    pub desc_th: Option<String>,
    pub desc_en: Option<String>,
    pub tags: Vec<String>,
    /// Publication time, unix seconds.
    pub date: Option<i64>,
    pub minutes: Option<u32>,
    /// Cover thumbnails, 160, 320 and 640 px wide.
    pub thumb: Vec<String>,
    /// Ids this story had before (its slug changed), so it is not emailed as a new one.
    pub former: Vec<String>,
}

/// The stories and the similarity model built from them, always replaced together.
#[derive(Debug, Default)]
pub struct Catalog {
    pub stories: HashMap<String, StoryMeta>,
    pub model: Model,
}

/// Syntactic check applied before any lookup: `[A-Za-z0-9][A-Za-z0-9_-]{0,199}`.
pub fn valid_id(id: &str) -> bool {
    !id.is_empty()
        && id.len() <= MAX_ID_LEN
        && id.as_bytes()[0].is_ascii_alphanumeric()
        && id
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')
}

#[derive(Deserialize)]
#[serde(untagged)]
enum Localized {
    One(String),
    Map {
        th: Option<String>,
        en: Option<String>,
    },
}

impl Localized {
    fn split(self) -> (Option<String>, Option<String>) {
        match self {
            Localized::One(s) => (Some(s.clone()), Some(s)),
            Localized::Map { th, en } => (th, en),
        }
    }
}

#[derive(Deserialize)]
#[serde(untagged)]
#[allow(clippy::large_enum_variant)] // short-lived parse result, a few dozen items
enum Item {
    Id(String),
    Obj {
        id: String,
        title: Option<Localized>,
        url: Option<Localized>,
        desc: Option<Localized>,
        #[serde(default)]
        tags: Vec<String>,
        date: Option<i64>,
        minutes: Option<u32>,
        #[serde(default)]
        thumb: Vec<String>,
        #[serde(default)]
        former: Vec<String>,
    },
}

#[derive(Deserialize)]
#[serde(untagged)]
enum Doc {
    List(Vec<Item>),
    Wrapped { stories: Vec<Item> },
}

/// Parses `["id", ...]`, `[{"id": ..., "title": ..., "url": ...}, ...]`, or
/// `{"stories": [...]}`. `title` / `url` may be a string or `{"th": ..., "en": ...}`.
pub fn parse(json: &str) -> Result<HashMap<String, StoryMeta>, String> {
    let doc: Doc = serde_json::from_str(json).map_err(|e| format!("invalid stories JSON: {e}"))?;
    let items = match doc {
        Doc::List(v) => v,
        Doc::Wrapped { stories } => stories,
    };
    let mut out = HashMap::with_capacity(items.len());
    for item in items {
        let meta = match item {
            Item::Id(id) => StoryMeta {
                id,
                ..Default::default()
            },
            Item::Obj {
                id,
                title,
                url,
                desc,
                tags,
                date,
                minutes,
                thumb,
                former,
            } => {
                let (title_th, title_en) = title.map(Localized::split).unwrap_or_default();
                let (url_th, url_en) = url.map(Localized::split).unwrap_or_default();
                let (desc_th, desc_en) = desc.map(Localized::split).unwrap_or_default();
                StoryMeta {
                    id,
                    title_th,
                    title_en,
                    url_th,
                    url_en,
                    desc_th,
                    desc_en,
                    tags,
                    date,
                    minutes,
                    thumb,
                    former,
                }
            }
        };
        if !valid_id(&meta.id) {
            tracing::warn!(id = %meta.id.chars().take(60).collect::<String>(), "skipping invalid story id");
            continue;
        }
        out.insert(meta.id.clone(), meta);
    }
    Ok(out)
}

pub fn load_file(path: &Path) -> Result<HashMap<String, StoryMeta>, String> {
    let s = std::fs::read_to_string(path)
        .map_err(|e| format!("cannot read {}: {e}", path.display()))?;
    parse(&s)
}

fn load_catalog(path: &Path) -> Result<Arc<Catalog>, String> {
    let stories = load_file(path)?;
    // STORIES_FILE sits at the root of the published site, next to the article pages.
    let model = Model::build(&stories, path.parent());
    Ok(Arc::new(Catalog { stories, model }))
}

#[derive(Clone)]
pub struct StoryStore {
    path: Option<PathBuf>,
    inner: Arc<RwLock<Arc<Catalog>>>,
}

impl StoryStore {
    pub fn load(path: &Path) -> Result<Self, String> {
        Ok(Self {
            path: Some(path.to_path_buf()),
            inner: Arc::new(RwLock::new(load_catalog(path)?)),
        })
    }

    pub fn from_ids<I: IntoIterator<Item = S>, S: Into<String>>(ids: I) -> Self {
        let map = ids
            .into_iter()
            .map(|s| {
                let id = s.into();
                (
                    id.clone(),
                    StoryMeta {
                        id,
                        ..Default::default()
                    },
                )
            })
            .collect();
        Self::from_stories(map)
    }

    /// A fixed list without article text (tests).
    pub fn from_stories(stories: HashMap<String, StoryMeta>) -> Self {
        let model = Model::build(&stories, None);
        Self {
            path: None,
            inner: Arc::new(RwLock::new(Arc::new(Catalog { stories, model }))),
        }
    }

    pub fn catalog(&self) -> Arc<Catalog> {
        self.inner.read().unwrap_or_else(|e| e.into_inner()).clone()
    }

    pub fn contains(&self, id: &str) -> bool {
        valid_id(id) && self.catalog().stories.contains_key(id)
    }

    pub fn get(&self, id: &str) -> Option<StoryMeta> {
        self.catalog().stories.get(id).cloned()
    }

    /// `ids` and every other id their stories have or had.
    pub fn with_former(&self, ids: &[String]) -> Vec<String> {
        let cat = self.catalog();
        let mut out = ids.to_vec();
        for m in cat.stories.values() {
            let mut all = std::iter::once(&m.id).chain(&m.former);
            if all.any(|x| ids.contains(x)) {
                out.extend(std::iter::once(&m.id).chain(&m.former).cloned());
            }
        }
        out.sort();
        out.dedup();
        out
    }

    /// All known story ids, sorted.
    pub fn ids(&self) -> Vec<String> {
        let mut v: Vec<String> = self.catalog().stories.keys().cloned().collect();
        v.sort();
        v
    }

    /// True when `path` ("/x/y/") is a page of the published site. Always true for fixed lists (tests).
    pub fn page_exists(&self, path: &str) -> bool {
        let Some(root) = self.path.as_deref().and_then(Path::parent) else {
            return true;
        };
        root.join(path.trim_start_matches('/'))
            .join("index.html")
            .is_file()
    }

    pub fn len(&self) -> usize {
        self.catalog().stories.len()
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    /// Re-reads the file; keeps the previous list on error.
    pub fn reload(&self) -> Result<usize, String> {
        let Some(path) = &self.path else {
            return Ok(self.len());
        };
        let catalog = load_catalog(path)?;
        let n = catalog.stories.len();
        *self.inner.write().unwrap_or_else(|e| e.into_inner()) = catalog;
        Ok(n)
    }

    /// Reloads every 5 minutes and on SIGHUP.
    pub fn spawn_reloader(&self) {
        let store = self.clone();
        tokio::spawn(async move {
            let mut tick = tokio::time::interval(Duration::from_secs(300));
            tick.tick().await;
            #[cfg(unix)]
            let mut hup =
                tokio::signal::unix::signal(tokio::signal::unix::SignalKind::hangup()).ok();
            loop {
                #[cfg(unix)]
                {
                    match hup.as_mut() {
                        Some(h) => {
                            tokio::select! {
                                _ = tick.tick() => {}
                                _ = h.recv() => { tracing::info!("SIGHUP: reloading stories"); }
                            }
                        }
                        None => {
                            tick.tick().await;
                        }
                    }
                }
                #[cfg(not(unix))]
                tick.tick().await;
                let before = store.len();
                match store.reload() {
                    Ok(n) if n != before => tracing::info!(stories = n, "stories reloaded"),
                    Ok(_) => tracing::debug!("stories unchanged in size"),
                    Err(e) => {
                        tracing::error!(error = %e, "stories reload failed; keeping previous list")
                    }
                }
            }
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn id_validation() {
        assert!(valid_id("why-every-ai-built-ui-looks-the-same"));
        assert!(valid_id("cc98b9f6810b"));
        assert!(!valid_id(""));
        assert!(!valid_id("-lead"));
        assert!(!valid_id("a/b"));
        assert!(!valid_id("a b"));
        assert!(!valid_id("ไทย"));
        assert!(!valid_id(&"a".repeat(201)));
        assert!(valid_id(&"a".repeat(200)));
    }

    #[test]
    fn parses_all_shapes() {
        let m = parse(r#"["a","b","bad id"]"#).unwrap();
        assert_eq!(m.len(), 2);
        let m = parse(
            r#"{"stories":[{"id":"x","title":{"th":"ไทย","en":"Eng"},"url":{"th":"/posts/x/","en":"/en/posts/x/"}},{"id":"y","title":"Same"}]}"#,
        )
        .unwrap();
        let x = &m["x"];
        assert_eq!(x.title_th.as_deref(), Some("ไทย"));
        assert_eq!(x.url_en.as_deref(), Some("/en/posts/x/"));
        assert_eq!(m["y"].title_en.as_deref(), Some("Same"));
        assert!(parse("{").is_err());
        assert!(parse(r#"{"nope":1}"#).is_err());
        let m = parse(r#"[{"id":"new","former":["old"]},{"id":"x"}]"#).unwrap();
        assert_eq!(m["new"].former, ["old"]);
        assert!(m["x"].former.is_empty());
        let s = StoryStore::from_stories(m);
        assert_eq!(s.with_former(&["old".into()]), ["new", "old"]);
        assert_eq!(s.with_former(&["new".into()]), ["new", "old"]);
    }

    #[test]
    fn store_lookup() {
        let s = StoryStore::from_ids(["a", "b"]);
        assert!(s.contains("a"));
        assert!(!s.contains("c"));
        assert!(!s.contains("a/../b"));
    }
}
