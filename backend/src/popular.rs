//! Popular stories: windowed ranking with a 60 second in-process cache.
//!
//! score = views + 5 * clappers, where `clappers` is the number of distinct visitors who
//! clapped in the window (not the clap count, so one enthusiastic reader giving 50
//! claps cannot dominate). Ties: more views first, then story id.

use std::collections::HashMap;
use std::sync::Mutex;
use std::time::{Duration, Instant};

use serde::Serialize;

use crate::AppState;
use crate::db::{self, Window};
use crate::stories::StoryMeta;

pub const DEFAULT_LIMIT: usize = 10;
pub const MAX_LIMIT: usize = 50;
pub const CLAPPER_WEIGHT: i64 = 5;
/// With fewer qualifying stories than this the response is `[]`, so the client can
/// fall back to "latest" instead of showing a near-empty popular list.
pub const MIN_STORIES: usize = 3;
const TTL: Duration = Duration::from_secs(60);
/// Rows fetched before language filtering.
const FETCH_CAP: i64 = 500;

#[derive(Clone, Debug, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct PopularItem {
    pub story_id: String,
    pub views: i64,
    pub claps: i64,
    pub score: i64,
}

type Key = (&'static str, Window, usize);

#[derive(Default)]
pub struct PopularCache {
    map: Mutex<HashMap<Key, (Instant, Vec<PopularItem>)>>,
}

impl PopularCache {
    fn get(&self, key: &Key) -> Option<Vec<PopularItem>> {
        let map = self.map.lock().unwrap_or_else(|e| e.into_inner());
        map.get(key)
            .filter(|(at, _)| at.elapsed() < TTL)
            .map(|(_, v)| v.clone())
    }

    fn put(&self, key: Key, v: Vec<PopularItem>) {
        let mut map = self.map.lock().unwrap_or_else(|e| e.into_inner());
        map.retain(|_, (at, _)| at.elapsed() < TTL);
        map.insert(key, (Instant::now(), v));
    }
}

/// True when the story has a version in `lang`. Stories without any language
/// metadata (plain id lists) count as available in both.
pub fn available_in(meta: &StoryMeta, lang: &str) -> bool {
    let th = meta.url_th.is_some() || meta.title_th.is_some();
    let en = meta.url_en.is_some() || meta.title_en.is_some();
    if !th && !en {
        return true;
    }
    if lang == "en" { en } else { th }
}

/// Ranks pre-aggregated rows: keeps known stories in `lang`, applies the score,
/// truncates to `limit`, and returns `[]` when fewer than [`MIN_STORIES`] qualify.
pub fn rank<F>(
    rows: Vec<(String, i64, i64, i64)>,
    lookup: F,
    lang: &str,
    limit: usize,
) -> Vec<PopularItem>
where
    F: Fn(&str) -> Option<StoryMeta>,
{
    let mut items: Vec<PopularItem> = rows
        .into_iter()
        .filter(|(id, ..)| lookup(id).is_some_and(|m| available_in(&m, lang)))
        .map(|(story_id, views, claps, clappers)| PopularItem {
            story_id,
            views,
            claps,
            score: views + CLAPPER_WEIGHT * clappers,
        })
        .filter(|it| it.score > 0)
        .collect();
    items.sort_by(|a, b| {
        b.score
            .cmp(&a.score)
            .then(b.views.cmp(&a.views))
            .then(a.story_id.cmp(&b.story_id))
    });
    if items.len() < MIN_STORIES {
        return Vec::new();
    }
    items.truncate(limit);
    items
}

pub async fn get(
    st: &AppState,
    lang: &'static str,
    window: Window,
    limit: usize,
) -> Result<Vec<PopularItem>, sqlx::Error> {
    let key = (lang, window, limit);
    if let Some(v) = st.popular.get(&key) {
        return Ok(v);
    }
    let rows = db::popular(&st.db, window, FETCH_CAP).await?;
    let out = rank(rows, |id| st.stories.get(id), lang, limit);
    st.popular.put(key, out.clone());
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn meta(id: &str, th: bool, en: bool) -> StoryMeta {
        StoryMeta {
            id: id.into(),
            url_th: th.then(|| format!("/posts/{id}/")),
            url_en: en.then(|| format!("/en/posts/{id}/")),
            ..Default::default()
        }
    }

    #[test]
    fn ranks_filters_and_falls_back() {
        let stories: HashMap<String, StoryMeta> = [
            meta("a", true, true),
            meta("b", true, false),
            meta("c", true, true),
            meta("d", false, true),
            meta("e", true, true),
        ]
        .into_iter()
        .map(|m| (m.id.clone(), m))
        .collect();
        let lookup = |id: &str| stories.get(id).cloned();
        let rows = vec![
            ("a".into(), 10, 50, 1),    // 15
            ("b".into(), 12, 0, 0),     // 12
            ("c".into(), 2, 6, 2),      // 12, fewer views than b
            ("d".into(), 100, 0, 0),    // en only
            ("gone".into(), 999, 0, 0), // not in stories file
            ("e".into(), 0, 0, 0),      // no activity
        ];
        let th = rank(rows.clone(), lookup, "th", 10);
        let ids: Vec<&str> = th.iter().map(|i| i.story_id.as_str()).collect();
        assert_eq!(ids, ["a", "b", "c"]);
        assert_eq!(th[0].score, 15);
        assert_eq!(rank(rows.clone(), lookup, "th", 2).len(), 2);
        // en: d, a, c qualify.
        let en: Vec<String> = rank(rows.clone(), lookup, "en", 10)
            .into_iter()
            .map(|i| i.story_id)
            .collect();
        assert_eq!(en, ["d", "a", "c"]);
        // Sparse data -> [] so the client falls back to latest.
        assert!(rank(rows[..2].to_vec(), lookup, "th", 10).is_empty());
    }

    #[test]
    fn plain_ids_are_bilingual() {
        assert!(available_in(
            &StoryMeta {
                id: "x".into(),
                ..Default::default()
            },
            "en"
        ));
        assert!(!available_in(&meta("x", true, false), "en"));
    }

    #[test]
    fn serializes_camel_case() {
        let v = serde_json::to_value(PopularItem {
            story_id: "a".into(),
            views: 1,
            claps: 2,
            score: 3,
        })
        .unwrap();
        assert_eq!(
            v,
            serde_json::json!({"storyId": "a", "views": 1, "claps": 2, "score": 3})
        );
    }
}
