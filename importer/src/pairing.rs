//! Which Thai and English posts are the same story.
//!
//! Two posts published close together are often different stories, so time alone never pairs them:
//! they must also share nearly all their distinctive terms, or most of them together with a picture
//! or most of the links. What many posts have in common (a banner, footer links, everyday words)
//! does not count, and a picture or link alone never decides.

use super::*;

/// Max distance between twins for automatic pairing of new stories.
pub const AUTO_PAIR_MAX_SECS: i64 = 2 * 3600;

/// Twins share all or nearly all links; different stories share almost none.
const MIN_LINKS: usize = 3;
const LINK_SHARE: f64 = 0.5;
/// Latin words and numbers stay as they are in a Thai text. Real twins share at least 89% of
/// them, different stories by the same author at most 43% (measured on the stories of 2026,
/// without the everyday words).
const MIN_TERMS: usize = 25;
const TERM_SHARE: f64 = 0.8;
/// Enough together with a shared picture or shared links.
const MIN_TERMS_SUPPORTED: usize = 5;
const TERM_SHARE_SUPPORTED: f64 = 0.7;
/// A picture or link on more posts than this belongs to the author, not to the story.
const MAX_USES: usize = 2;
/// Words in more than this share of the posts are everyday words. Needs some posts to tell.
const COMMON_TERM: f64 = 0.25;
const MIN_POSTS_FOR_COMMON: usize = 20;

/// What a post can be recognized by, whatever its language.
pub struct Evidence {
    pictures: HashSet<String>,
    links: HashSet<String>,
    terms: HashSet<String>,
}

impl Evidence {
    pub fn new(title: &str, html: &str) -> Self {
        let links = html
            .split("href=\"")
            .skip(1)
            .filter_map(|s| s.split('"').next())
            .filter(|u| u.starts_with("http"))
            .map(|u| u.trim_end_matches('/').to_string())
            .collect();
        let text = format!("{title} {}", strip_tags(html));
        let terms = text
            .split(|c: char| {
                !(c.is_ascii_alphanumeric() || matches!(c, '.' | ',' | '_' | '+' | '-'))
            })
            .map(|w| {
                w.trim_matches(['.', ',', '_', '+', '-'])
                    .to_ascii_lowercase()
            })
            .filter(|w| w.len() > 1)
            .collect();
        Self {
            pictures: image_ids(html).into_iter().map(str::to_string).collect(),
            links,
            terms,
        }
    }
}

fn overlap(a: &HashSet<String>, b: &HashSet<String>) -> (usize, f64) {
    let n = a.intersection(b).count();
    (n, n as f64 / a.len().min(b.len()).max(1) as f64)
}

pub fn same_story(a: &Evidence, b: &Evidence) -> bool {
    let (links, link_share) = overlap(&a.links, &b.links);
    let (terms, term_share) = overlap(&a.terms, &b.terms);
    let supported =
        !a.pictures.is_disjoint(&b.pictures) || (links >= MIN_LINKS && link_share >= LINK_SHARE);
    (terms >= MIN_TERMS && term_share >= TERM_SHARE)
        || (supported && terms >= MIN_TERMS_SUPPORTED && term_share >= TERM_SHARE_SUPPORTED)
}

/// Medium image ids in a post ("1*AbC..."). Twins are often published with the same pictures.
fn image_ids(html: &str) -> HashSet<&str> {
    html.split(['/', '"', '?'])
        .filter(|p| {
            p.split_once('*')
                .is_some_and(|(n, id)| matches!(n, "0" | "1" | "2") && id.len() > 10)
        })
        .collect()
}

/// Leave out what says nothing about a single story because many posts have it.
pub fn keep_distinctive(all: &mut [Evidence]) {
    fn uses<'a>(sets: impl Iterator<Item = &'a HashSet<String>>) -> HashMap<String, usize> {
        let mut n = HashMap::new();
        for w in sets.flatten() {
            *n.entry(w.clone()).or_default() += 1;
        }
        n
    }
    let pictures = uses(all.iter().map(|e| &e.pictures));
    let links = uses(all.iter().map(|e| &e.links));
    let terms = uses(all.iter().map(|e| &e.terms));
    let max_terms = if all.len() < MIN_POSTS_FOR_COMMON {
        usize::MAX
    } else {
        (all.len() as f64 * COMMON_TERM) as usize
    };
    for e in all {
        e.pictures.retain(|p| pictures[p] <= MAX_USES);
        e.links.retain(|l| links[l] <= MAX_USES);
        e.terms.retain(|t| terms[t] <= max_terms);
    }
}

fn all_evidence(items: &[Item]) -> HashMap<&str, Evidence> {
    let mut all: Vec<Evidence> = items
        .iter()
        .map(|i| Evidence::new(&i.title, &i.html))
        .collect();
    keep_distinctive(&mut all);
    items.iter().map(|i| i.post_id.as_str()).zip(all).collect()
}

fn gap(a: &Item, b: &Item) -> i64 {
    (a.published - b.published).num_seconds().abs()
}

/// Bootstrap pairing (only used when source/pairs.json does not exist yet): the nearest post of
/// the opposite language that is the same story, at most 24h apart.
pub fn auto_pair(items: &[Item]) -> BTreeMap<String, Pair> {
    let evidence = all_evidence(items);
    let mut cands = Vec::new();
    for e in items.iter().filter(|i| i.lang == Lang::En) {
        for t in items.iter().filter(|i| i.lang == Lang::Th) {
            let d = gap(e, t);
            if d <= 24 * 3600
                && same_story(&evidence[e.post_id.as_str()], &evidence[t.post_id.as_str()])
            {
                cands.push((d, e, t));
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

/// New TH/EN twins that can be paired without a human: opposite language, at most `max_secs`
/// apart, the same story by evidence, and each is the other's only such candidate. `fresh` are the
/// new unpaired posts, `items` all posts.
pub fn unambiguous_pairs<'a>(
    fresh: &[&'a Item],
    items: &[Item],
    max_secs: i64,
) -> Vec<(&'a Item, &'a Item, i64)> {
    if fresh.len() < 2 {
        return Vec::new();
    }
    let evidence = all_evidence(items);
    let only_twin = |a: &Item| -> Option<&'a Item> {
        let mut near = fresh.iter().copied().filter(|b| {
            b.lang != a.lang
                && gap(a, b) <= max_secs
                && same_story(&evidence[a.post_id.as_str()], &evidence[b.post_id.as_str()])
        });
        let first = near.next()?;
        near.next().is_none().then_some(first)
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

/// List possible EN/TH twins among stories that have no pair (opposite language, <= 7 days apart).
pub fn print_pair_candidates(singles: &[&Half]) -> Vec<String> {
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
        return Vec::new();
    }
    println!(
        "pair candidates among unpaired stories (NOT applied; add to source/pairs.json to pair):"
    );
    c.iter()
        .map(|(d, e, t)| {
            let line = format!(
                "dt={:.1}h  en {} {}  |  th {} {}",
                *d as f64 / 3600.0,
                e.id,
                e.title,
                t.id,
                t.title
            );
            println!("  {line}");
            line
        })
        .collect()
}
