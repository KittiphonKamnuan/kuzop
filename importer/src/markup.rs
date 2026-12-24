//! Story HTML the site can show: the sanitizer's output, with the few things that have no style
//! on the site turned into something readable instead of being dropped.

use super::*;
use std::cell::RefCell;

const YOUTUBE: &str = "https://www.youtube.com/embed/";

/// Elements that are removed with everything in them (or leave nothing to read).
const REMOVED: &[&str] = &[
    "script", "style", "object", "embed", "video", "audio", "svg", "math", "canvas", "form",
];

/// Sanitize story HTML and make all of it showable. Returns the document (keep it alive: dropping
/// it empties every node), the element that holds the blocks, and what a person should look at.
pub fn clean_dom(html: &str) -> (RcDom, Handle, Vec<String>) {
    let mut notes = Vec::new();
    let lower = html.to_ascii_lowercase();
    for name in REMOVED {
        let open = format!("<{name}");
        let n = lower
            .match_indices(&open)
            .filter(|(i, _)| !lower[i + open.len()..].starts_with(|c: char| c.is_alphanumeric()))
            .count();
        if n > 0 {
            notes.push(format!("{n} <{name}> removed, the site cannot show it"));
        }
    }
    let (dom, root) = translation::parse_body(&sanitize(html));
    plain_frames(&root, &mut notes);
    plain_headings(&root, &mut notes);
    plain_tables(&root, &mut notes);
    (dom, root, notes)
}

fn all(root: &Handle, names: &[&str]) -> Vec<Handle> {
    let mut v = Vec::new();
    find_all(
        root,
        &|n| el_name(n).is_some_and(|e| names.contains(&e)),
        &mut v,
    );
    v
}

fn element(name: &str, attrs: Vec<Attribute>, children: Vec<Handle>) -> Handle {
    let e = Node::new(NodeData::Element {
        name: QualName::new(None, ns!(html), LocalName::from(name)),
        attrs: RefCell::new(attrs),
        template_contents: RefCell::new(None),
        mathml_annotation_xml_integration_point: false,
    });
    for c in &children {
        c.parent.set(Some(Rc::downgrade(&e)));
    }
    *e.children.borrow_mut() = children;
    e
}

fn text(s: &str) -> Handle {
    Node::new(NodeData::Text {
        contents: RefCell::new(s.into()),
    })
}

fn parent_of(node: &Handle) -> Option<Handle> {
    let weak = node.parent.take();
    let parent = weak.as_ref().and_then(|w| w.upgrade());
    node.parent.set(weak);
    parent
}

fn replace(node: &Handle, new: Vec<Handle>) {
    let Some(parent) = parent_of(node) else {
        return;
    };
    for n in &new {
        n.parent.set(Some(Rc::downgrade(&parent)));
    }
    let mut kids = parent.children.borrow_mut();
    if let Some(i) = kids.iter().position(|c| Rc::ptr_eq(c, node)) {
        kids.splice(i..=i, new);
    }
}

/// YouTube stays a player; any other embed (gist, Vimeo ...) becomes a link to its address.
fn plain_frames(root: &Handle, notes: &mut Vec<String>) {
    for f in all(root, &["iframe"]) {
        let src = attr(&f, "src").unwrap_or_default();
        if src.starts_with(YOUTUBE) {
            continue;
        }
        let url = match src.strip_prefix("//") {
            Some(rest) => format!("https://{rest}"),
            None => src,
        };
        if !url.starts_with("https://") && !url.starts_with("http://") {
            notes.push("an embed without a web address was removed".into());
            detach(&f);
            continue;
        }
        notes.push(format!(
            "an embed the site cannot show is now a link: {url}"
        ));
        let link = || element("a", vec![mk_attr("href", &url)], vec![text(&url)]);
        let new = match parent_of(&f).as_ref().and_then(|p| el_name(p)) {
            Some("a") => text(&url),
            Some("html" | "figure" | "blockquote" | "li") => element("p", vec![], vec![link()]),
            _ => link(),
        };
        replace(&f, vec![new]);
    }
}

/// The site has two heading levels in a story, h3 and h4.
fn plain_headings(root: &Handle, notes: &mut Vec<String>) {
    let found = all(root, &["h5", "h6"]);
    if !found.is_empty() {
        notes.push(format!("{} h5/h6 heading(s) shown as h4", found.len()));
    }
    for h in found {
        let kids = h.children.take();
        replace(&h, vec![element("h4", vec![], kids)]);
    }
}

/// The site has no table style, and a table does not fit a phone: one list item per row, the cells
/// separated by a bar.
fn plain_tables(root: &Handle, notes: &mut Vec<String>) {
    let mut found = all(root, &["table"]);
    if !found.is_empty() {
        notes.push(format!("{} table(s) shown as a list of rows", found.len()));
    }
    // a table inside a cell first
    found.reverse();
    for t in found {
        let mut new = Vec::new();
        for c in all(&t, &["caption"]) {
            let bold = element("strong", vec![], c.children.take());
            new.push(element("p", vec![], vec![bold]));
        }
        let mut rows = Vec::new();
        for tr in all(&t, &["tr"]) {
            if norm_ws(&text_of(&tr)).is_empty() && all(&tr, &["img"]).is_empty() {
                continue;
            }
            let mut line = Vec::new();
            for cell in all(&tr, &["td", "th"]) {
                if !line.is_empty() {
                    line.push(text(" | "));
                }
                let content = inline(&cell);
                if el_name(&cell) == Some("th") {
                    line.push(element("strong", vec![], content));
                } else {
                    line.extend(content);
                }
            }
            rows.push(element("li", vec![], line));
        }
        if !rows.is_empty() {
            new.push(element("ul", vec![], rows));
        }
        replace(&t, new);
    }
}

/// The content of a table cell without the paragraphs around it.
fn inline(cell: &Handle) -> Vec<Handle> {
    let mut out: Vec<Handle> = Vec::new();
    for c in cell.children.take() {
        if el_name(&c) == Some("p") {
            if !out.is_empty() {
                out.push(text(" "));
            }
            out.extend(c.children.take());
        } else {
            out.push(c);
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn clean(html: &str) -> (String, Vec<String>) {
        let (_dom, root, notes) = clean_dom(html);
        let body = serialize_body(&root).unwrap();
        // a page is cleaned again when it gets a correction
        let (_dom, root, again) = clean_dom(&body);
        assert_eq!(serialize_body(&root).unwrap(), body);
        assert!(again.is_empty(), "{again:?}");
        (body, notes)
    }

    #[test]
    fn small_headings_stay_headings() {
        let (body, notes) = clean("<h5>One <em>x</em></h5><p>a</p><h6>Two</h6>");
        assert_eq!(body, "<h4>One <em>x</em></h4><p>a</p><h4>Two</h4>");
        assert_eq!(notes.len(), 1);
    }

    #[test]
    fn table_cells_do_not_run_together() {
        let (body, notes) = clean(
            "<table><caption>Prices</caption><thead><tr><th>Model</th><th>Price</th></tr></thead><tbody>\
             <tr><td><p>Opus</p></td><td><a href=\"https://a.example/\">$5</a></td></tr><tr><td></td></tr></tbody></table>",
        );
        assert_eq!(
            body,
            "<p><strong>Prices</strong></p><ul><li><strong>Model</strong> | <strong>Price</strong></li>\
             <li>Opus | <a href=\"https://a.example/\">$5</a></li></ul>"
        );
        assert_eq!(notes.len(), 1);
        let (body, _) = clean(
            "<table><tr><td>a</td><td><table><tr><td>b</td><td>c</td></tr></table></td></tr></table>",
        );
        assert_eq!(body, "<ul><li>a | <ul><li>b | c</li></ul></li></ul>");
    }

    #[test]
    fn unknown_embeds_become_links() {
        let (body, notes) = clean(
            r#"<figure><iframe src="https://gist.github.com/x/1?a=1&amp;b=2" onload="x()">y</iframe><figcaption>Code</figcaption></figure><p>See <iframe src="//player.vimeo.com/video/1"></iframe></p>"#,
        );
        assert_eq!(
            body,
            r#"<figure><p><a href="https://gist.github.com/x/1?a=1&amp;b=2">https://gist.github.com/x/1?a=1&amp;b=2</a></p><figcaption>Code</figcaption></figure><p>See <a href="https://player.vimeo.com/video/1">https://player.vimeo.com/video/1</a></p>"#
        );
        assert_eq!(notes.len(), 2);
        let tube = r#"<figure><iframe src="https://www.youtube.com/embed/xyz" width="7"></iframe></figure>"#;
        assert_eq!(clean(tube), (tube.to_string(), vec![]));
        for bad in ["javascript:alert(1)", "data:text/html,x", "/local", ""] {
            let (body, notes) = clean(&format!(r#"<p>a</p><iframe src="{bad}"></iframe>"#));
            assert_eq!(body, "<p>a</p>");
            assert_eq!(notes.len(), 1);
        }
    }

    #[test]
    fn scripts_and_styles_are_still_removed() {
        let (body, notes) = clean(
            r#"<p onclick="x()" style="color:red">a</p><script src="https://gist.github.com/x.js"></script><style>p{}</style><table onclick="x()"><tr><td style="x">b</td></tr></table>"#,
        );
        assert_eq!(body, "<p>a</p><ul><li>b</li></ul>");
        assert_eq!(notes.len(), 3, "{notes:?}");
    }
}
