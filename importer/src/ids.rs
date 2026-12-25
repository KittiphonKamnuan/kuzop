//! Heading ids. They share the page with the ids of the templates, so those are never used.

use super::*;

/// Every id in templates/ and static/js/. A test compares this list with the files.
#[rustfmt::skip]
const RESERVED: &[&str] = &[
    "ac-code", "ac-code-err", "ac-del", "ac-del-err", "ac-email", "ac-email-err", "ac-name",
    "ac-name-err", "ac-nl", "ac-rec-hint", "cm-h", "feed", "foryou", "front", "fs-pop",
    "i-arrow-left", "i-arrow-right", "i-brand-facebook", "i-brand-line", "i-brand-x", "i-calendar",
    "i-check", "i-clap", "i-clock", "i-copy", "i-ellipsis", "i-eye", "i-languages", "i-link",
    "i-list", "i-log-in", "i-log-out", "i-mail", "i-message-circle", "i-moon", "i-search",
    "i-share", "i-sun", "i-sun-moon", "i-trash-2", "i-user", "i-x", "kbd-help-h", "main",
    "more-in-thai", "newest", "nl-email", "nl-h", "pn-h", "pop", "q0", "related-h", "share-h", "share-pop",
    "short-h", "st-day", "tab-foryou", "tab-latest", "tab-popular",
];

/// Ids that end in a number: `cl-1`, `srch-list-1`, `srch-1-2`.
const RESERVED_PREFIXES: &[&str] = &["cl-", "srch-"];

fn is_reserved(id: &str) -> bool {
    RESERVED.contains(&id) || RESERVED_PREFIXES.iter().any(|p| id.starts_with(p))
}

/// Thai-safe slug of the heading text, unique on the page with -2, -3 ... An id of the page
/// itself gets "section-" in front.
fn heading_id(text: &str, used: &mut HashSet<String>) -> String {
    let base = match slugify(text) {
        s if s.is_empty() => "section".to_string(),
        s => s,
    };
    let mut k = 1;
    loop {
        let mut id = if k == 1 {
            base.clone()
        } else {
            format!("{base}-{k}")
        };
        if is_reserved(&id) {
            id = format!("section-{id}");
        }
        if used.insert(id.clone()) {
            return id;
        }
        k += 1;
    }
}

/// Give every h3 and h4 its id and list them.
pub fn assign_heading_ids(root: &Handle) -> Vec<Heading> {
    let mut headings = Vec::new();
    let mut used = HashSet::new();
    walk(root, &mut |n| {
        let level = match el_name(n) {
            Some("h3") => 3,
            Some("h4") => 4,
            _ => return,
        };
        let text = norm_ws(&text_of(n));
        let id = heading_id(&text, &mut used);
        set_attrs(n, vec![mk_attr("id", &id)]);
        headings.push(Heading { id, level, text });
    });
    headings
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The ids a template or script sets: id="x", id='x', .id = "x" and setAttribute("id", "x").
    /// Of a computed id only the fixed beginning is returned.
    fn ids_in(source: &str) -> Vec<String> {
        let mut out = Vec::new();
        for (i, _) in source.match_indices("id") {
            let before = source[..i].chars().next_back();
            if before.is_some_and(|c| c.is_alphanumeric() || matches!(c, '-' | '_')) {
                continue;
            }
            let rest = source[i + 2..].trim_start_matches(['"', '\'']).trim_start();
            let Some(rest) = rest.strip_prefix(['=', ',']) else {
                continue;
            };
            let Some(value) = rest.trim_start().strip_prefix(['"', '\'']) else {
                continue;
            };
            let end = value
                .find(|c: char| !(c.is_alphanumeric() || matches!(c, '-' | '_')))
                .unwrap_or(value.len());
            if end > 0 {
                out.push(value[..end].to_string());
            }
        }
        out
    }

    fn files(dir: &Path, out: &mut Vec<PathBuf>) {
        for e in fs::read_dir(dir).unwrap() {
            let p = e.unwrap().path();
            if p.is_dir() {
                files(&p, out);
            } else {
                out.push(p);
            }
        }
    }

    #[test]
    fn every_id_of_the_templates_is_reserved() {
        assert_eq!(
            ids_in(
                r#"<a data-id="no" id="one"><i id='cl-{{ x }}'>b.id = "two"; e.setAttribute("id", "three") "id": q.slug x.id === "no""#
            ),
            ["one", "cl-", "two", "three"]
        );
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
        let mut list = Vec::new();
        files(&root.join("templates"), &mut list);
        files(&root.join("static/js"), &mut list);
        let mut seen = 0;
        for f in list {
            for id in ids_in(&fs::read_to_string(&f).unwrap()) {
                seen += 1;
                assert!(
                    is_reserved(&id),
                    "{} uses id \"{id}\": add it to RESERVED in importer/src/ids.rs",
                    f.display()
                );
            }
        }
        assert!(seen > 60, "{seen}");
    }

    #[test]
    fn a_heading_never_takes_an_id_of_the_page() {
        let mut used = HashSet::new();
        let mut id = |t: &str| heading_id(t, &mut used);
        assert_eq!(id("Main"), "section-main");
        assert_eq!(id("Main"), "main-2");
        assert_eq!(id("Section main"), "section-main-2");
        assert_eq!(id("Nl h"), "section-nl-h");
        assert_eq!(id("CL"), "cl");
        assert_eq!(id("CL"), "section-cl-2");
        assert_eq!(id("?!"), "section");
        assert_eq!(id("Why it matters"), "why-it-matters");
        for r in RESERVED {
            assert!(!is_reserved(&format!("section-{r}")));
        }
    }
}
