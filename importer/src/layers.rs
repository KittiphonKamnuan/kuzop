//! Hand corrections that survive every import.
//!
//!   source/edits.toml   exact text replacements in pages that come from Medium
//!   source/alts.toml    alt texts for pictures that have none on Medium
//!   source/tags.toml    tags for stories without any, and one name per topic (`alias`)
//!
//! They are read only: the importer applies them and never writes them.

use super::*;
use std::collections::BTreeSet;

/// image id -> language code -> text
pub type AltTexts = BTreeMap<String, BTreeMap<String, String>>;

#[derive(Deserialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct Edit {
    pub id: String,
    pub lang: String,
    pub find: String,
    pub replace: String,
    /// why, and where the right value comes from
    #[allow(dead_code)]
    pub note: String,
}

#[derive(Deserialize, Default)]
#[serde(deny_unknown_fields)]
struct EditFile {
    #[serde(default)]
    edit: Vec<Edit>,
}

#[derive(Deserialize, Default)]
pub struct TagFile {
    /// tag on Medium -> tag on the site
    #[serde(default)]
    alias: BTreeMap<String, String>,
    /// slug -> tags, for posts that Medium has none for
    #[serde(flatten)]
    pub stories: BTreeMap<String, Vec<String>>,
}

impl TagFile {
    /// The tags under the names the site uses, each of them once.
    pub fn canonical(&self, tags: &[String]) -> Vec<String> {
        let mut out: Vec<String> = Vec::new();
        for t in tags {
            let t = self.alias.get(t).unwrap_or(t);
            if !out.contains(t) {
                out.push(t.clone());
            }
        }
        out
    }
}

#[derive(Default)]
pub struct Layers {
    pub edits: Vec<Edit>,
    pub alts: AltTexts,
    pub tags: TagFile,
}

/// What `apply_edits` found for one edit.
#[derive(Debug, PartialEq, Clone, Copy)]
pub enum Outcome {
    Applied,
    /// the corrected text is already there
    Present,
    Missing,
}

impl Layers {
    pub fn load(root: &Path) -> Res<Self> {
        let read = |name: &str| -> Res<String> {
            let p = root.join("source").join(name);
            Ok(if p.exists() {
                fs::read_to_string(p)?
            } else {
                String::new()
            })
        };
        let edits = toml::from_str::<EditFile>(&read("edits.toml")?)
            .map_err(|e| format!("source/edits.toml: {e}"))?
            .edit;
        for e in &edits {
            if e.find.is_empty() || !matches!(e.lang.as_str(), "th" | "en") {
                return Err(format!(
                    "source/edits.toml: entry for {} needs a find text and lang \"th\" or \"en\"",
                    e.id
                )
                .into());
            }
        }
        let alts: AltTexts =
            toml::from_str(&read("alts.toml")?).map_err(|e| format!("source/alts.toml: {e}"))?;
        if let Some((id, _)) = alts
            .iter()
            .find(|(_, t)| t.keys().any(|l| !matches!(l.as_str(), "th" | "en")))
        {
            return Err(format!("source/alts.toml: {id} may only have th and en").into());
        }
        let tags: TagFile =
            toml::from_str(&read("tags.toml")?).map_err(|e| format!("source/tags.toml: {e}"))?;
        if let Some((from, to)) = tags
            .alias
            .iter()
            .find(|(_, to)| to.is_empty() || tags.alias.contains_key(*to))
        {
            return Err(format!(
                "source/tags.toml: alias {from} = \"{to}\" must name a tag that is not an alias itself"
            )
            .into());
        }
        Ok(Self { edits, alts, tags })
    }

    /// Apply the corrections for this post to title, description, headline and body.
    /// Returns (index of the edit, outcome).
    pub fn apply_edits(
        &self,
        fm: &mut FrontMatter,
        body: &mut String,
        id: &str,
        lang: Lang,
    ) -> Res<Vec<(usize, Outcome)>> {
        let mut out = Vec::new();
        let before = (fm.description.clone(), body.clone());
        for (i, e) in self.edits.iter().enumerate() {
            if e.id != id || e.lang != lang.code() {
                continue;
            }
            let mut hits = 0;
            let mut present = false;
            let mut fix = |s: &mut String| {
                present |= !e.replace.is_empty() && s.contains(&e.replace);
                let (new, n) = replace_text(s, &e.find, &e.replace);
                hits += n;
                *s = new;
            };
            fix(&mut fm.title);
            if let Some(d) = fm.description.as_mut() {
                fix(d);
            }
            if let Some(h) = fm.extra.headline.as_mut() {
                fix(h);
            }
            fix(body);
            fm.description.take_if(|d| d.trim().is_empty());
            out.push((
                i,
                match (hits, present) {
                    (0, true) => Outcome::Present,
                    (0, false) => Outcome::Missing,
                    _ => Outcome::Applied,
                },
            ));
        }
        if before != (fm.description.clone(), body.clone()) {
            let wpm = wpm(lang);
            let old = translation::normalize(&before.1, before.0.as_deref(), wpm)?;
            let new = translation::normalize(body, fm.description.as_deref(), wpm)?;
            *body = new.body;
            fm.extra.headings = new.headings;
            fm.extra.word_count = (fm.extra.word_count + new.words).saturating_sub(old.words);
            fm.extra.reading_minutes = minutes(fm.extra.word_count, lang);
        }
        Ok(out)
    }

    /// Fill empty alts of the page's pictures. An alt is only replaced when it is empty or when it
    /// is one of `ours` (a text this file put there earlier); an alt from Medium always stays.
    /// A hand translation has no alt of its own from Medium, only what it took over from the Thai
    /// page, so there an entry for its language always wins.
    pub fn fill_alts(
        &self,
        fm: &mut FrontMatter,
        body: &mut String,
        lang: Lang,
        ours: &[&AltTexts],
    ) -> Res<()> {
        let translated = fm.extra.translated == Some(true);
        let want = |id: &str, current: &str| -> Option<String> {
            let entry = self.alts.get(id).and_then(|t| t.get(lang.code()));
            let is_ours = |a: &&AltTexts| {
                a.get(id)
                    .is_some_and(|t| t.values().any(|v| v.as_str() == current))
            };
            let wins = translated && entry.is_some();
            if !current.is_empty() && !wins && !ours.iter().any(is_ours) {
                return None;
            }
            let new = entry.cloned().unwrap_or_default();
            (new != current).then_some(new)
        };
        let srcs: HashMap<String, String> = fm
            .extra
            .images
            .iter()
            .filter(|i| self.alts.contains_key(&i.id) || ours.iter().any(|a| a.contains_key(&i.id)))
            .map(|i| (i.src.clone(), i.id.clone()))
            .collect();
        if srcs.is_empty() {
            return Ok(());
        }
        for i in &mut fm.extra.images {
            if let Some(alt) = want(&i.id, &i.alt) {
                i.alt = alt;
            }
        }
        if let Some(id) = fm.extra.cover.as_ref().and_then(|c| srcs.get(c))
            && let Some(alt) = want(id, fm.extra.cover_alt.as_deref().unwrap_or(""))
        {
            fm.extra.cover_alt = Some(alt);
        }
        let (_dom, root) = translation::parse_body(body);
        let mut changed = false;
        walk(&root, &mut |n| {
            if el_name(n) != Some("img") {
                return;
            }
            let Some(id) = attr(n, "src").and_then(|s| srcs.get(&s)) else {
                return;
            };
            if let Some(alt) = want(id, &attr(n, "alt").unwrap_or_default()) {
                set_attr(n, "alt", &alt);
                changed = true;
            }
        });
        if changed {
            *body = serialize_body(&root)?;
        }
        Ok(())
    }

    /// The part of alts.toml whose pictures are used on a page.
    pub fn used_alts(&self, image_ids: &BTreeSet<String>) -> AltTexts {
        self.alts
            .iter()
            .filter(|(id, _)| image_ids.contains(*id))
            .map(|(id, t)| (id.clone(), t.clone()))
            .collect()
    }
}

/// Replace `find`, leaving places alone that already have the corrected text (it may contain
/// `find`), so applying an edit twice changes nothing.
fn replace_text(s: &str, find: &str, replace: &str) -> (String, usize) {
    if !replace.contains(find) {
        return (s.replace(find, replace), s.matches(find).count());
    }
    let mut hits = 0;
    let parts: Vec<String> = s
        .split(replace)
        .map(|p| {
            hits += p.matches(find).count();
            p.replace(find, replace)
        })
        .collect();
    (parts.join(replace), hits)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_correction_is_applied_once() {
        let (a, n) = replace_text("costs 5x less", "5x", "about 5x");
        assert_eq!((a.as_str(), n), ("costs about 5x less", 1));
        assert_eq!(replace_text(&a, "5x", "about 5x"), (a.clone(), 0));
        assert_eq!(replace_text("a b a", "a", ""), (" b ".to_string(), 2));
    }
}
