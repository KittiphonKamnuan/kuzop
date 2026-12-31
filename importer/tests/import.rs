//! Runs the real binary on small throwaway sites. No network: pictures come from the image cache
//! or fail on a closed local port.

use std::collections::BTreeMap;
use std::fs;
use std::path::PathBuf;
use std::process::Command;

const EN: &str = "This is an English article used to test the importer with enough words.";
const TH: &str = "นี่คือบทความภาษาไทยสำหรับทดสอบระบบนำเข้า มีเนื้อหายาวพอสมควร";

struct Post {
    id: String,
    title: String,
    slug: String,
    html: String,
    day: u32,
    updated_day: u32,
}

fn post(id: &str, title: &str, slug: &str, text: &str, day: u32) -> Post {
    Post {
        id: id.into(),
        title: title.into(),
        slug: slug.into(),
        html: format!("<p>{text}</p><h3>Part A</h3><p>{text} A</p>"),
        day,
        updated_day: day,
    }
}

/// A true twin pair: same links and terms, different language.
fn pair(n: u32, day: u32) -> [Post; 2] {
    let links: String = (0..4)
        .map(|i| format!(r#"<p><a href="https://s{n}.example/{i}">s{n}-term{i} s{n}-v{i}</a></p>"#))
        .collect();
    let mut en = post(
        &format!("e{n:011x}"),
        &format!("English story {n}"),
        &format!("english-story-number-{n}"),
        EN,
        day,
    );
    let mut th = post(
        &format!("f{n:011x}"),
        &format!("บทความ {n} ทดสอบ"),
        "th",
        TH,
        day,
    );
    en.html += &links;
    th.html += &links;
    [en, th]
}

fn img(id: &str, alt: &str) -> String {
    format!(r#"<p><img src="http://127.0.0.1:9/max/1024/{id}.png" alt="{alt}"></p>"#)
}

fn feed(posts: &[&Post]) -> String {
    let items: String = posts
        .iter()
        .map(|p| {
            format!(
                r#"<item><title><![CDATA[{}]]></title><link>https://medium.com/@Kittiphon_Kamnuan/{}-{}?source=rss</link><guid isPermaLink="false">https://medium.com/p/{}</guid><category><![CDATA[rust]]></category><dc:creator><![CDATA[Kittiphon Kamnuan]]></dc:creator><pubDate>{:02} Jan 2026 10:00:00 GMT</pubDate><atom:updated>2026-01-{:02}T10:00:00.000Z</atom:updated><content:encoded><![CDATA[{}]]></content:encoded></item>"#,
                p.title, p.slug, p.id, p.id, p.day, p.updated_day, p.html
            )
        })
        .collect();
    format!(
        r#"<?xml version="1.0"?><rss xmlns:content="http://purl.org/rss/1.0/modules/content/" xmlns:dc="http://purl.org/dc/elements/1.1/" xmlns:atom="http://www.w3.org/2005/Atom" version="2.0"><channel>{items}</channel></rss>"#
    )
}

struct Site {
    root: PathBuf,
    report: serde_json::Value,
}

impl Site {
    fn new(name: &str) -> Self {
        let root = std::env::temp_dir().join(format!("kuzop-import-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(root.join("source")).unwrap();
        fs::create_dir_all(root.join("content/posts")).unwrap();
        fs::create_dir_all(root.join("cache")).unwrap();
        let s = Self {
            root,
            report: serde_json::Value::Null,
        };
        s.write("source/pairs.json", "{}\n");
        s.write("source/slugs.json", "{}\n");
        s
    }

    fn write(&self, rel: &str, text: &str) {
        fs::write(self.root.join(rel), text).unwrap();
    }

    fn read(&self, rel: &str) -> String {
        fs::read_to_string(self.root.join(rel)).unwrap_or_else(|e| panic!("{rel}: {e}"))
    }

    fn has(&self, rel: &str) -> bool {
        self.root.join(rel).exists()
    }

    fn cmd(&self, args: &[&str]) -> i32 {
        let out = Command::new(env!("CARGO_BIN_EXE_kuzop-import"))
            .args(args)
            .current_dir(&self.root)
            .output()
            .unwrap();
        println!("{}", String::from_utf8_lossy(&out.stdout));
        println!("{}", String::from_utf8_lossy(&out.stderr));
        out.status.code().unwrap()
    }

    fn import_xml(&mut self, xml: &str) -> i32 {
        self.write("feed.xml", xml);
        let rc = self.cmd(&[
            "--feed",
            "feed.xml",
            "--hold-unpaired-minutes",
            "120",
            "--report",
            "report.json",
            "--image-cache",
            "cache",
        ]);
        self.report = serde_json::from_str(&self.read("report.json")).unwrap();
        rc
    }

    fn import(&mut self, posts: &[&Post]) -> i32 {
        self.import_xml(&feed(posts))
    }

    /// Everything the importer may write.
    fn files(&self) -> BTreeMap<String, Vec<u8>> {
        fn go(dir: PathBuf, root: &PathBuf, out: &mut BTreeMap<String, Vec<u8>>) {
            for e in fs::read_dir(dir).into_iter().flatten() {
                let p = e.unwrap().path();
                if p.is_dir() {
                    go(p, root, out);
                } else {
                    let rel = p.strip_prefix(root).unwrap().display().to_string();
                    out.insert(rel, fs::read(&p).unwrap());
                }
            }
        }
        let mut out = BTreeMap::new();
        for d in ["source", "content", "static"] {
            go(self.root.join(d), &self.root, &mut out);
        }
        out
    }

    fn list(&self, key: &str) -> Vec<String> {
        self.report[key]
            .as_array()
            .unwrap()
            .iter()
            .map(|v| v.as_str().map_or_else(|| v.to_string(), str::to_string))
            .collect()
    }

    fn cached_picture(&self, id: &str) {
        let name = format!("cache/{}.png", id.replace('*', "_"));
        image::RgbImage::new(1, 1)
            .save(self.root.join(name))
            .unwrap();
    }
}

impl Drop for Site {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.root);
    }
}

#[test]
fn a_half_that_left_the_feed_changes_nothing() {
    let mut s = Site::new("window");
    let pairs: Vec<[Post; 2]> = (1..=5).map(|n| pair(n, n)).collect();
    let all: Vec<&Post> = pairs.iter().flatten().collect();
    assert_eq!(s.import(&all), 0);
    assert!(s.read("source/pairs.json").contains("f00000000005"));
    let before = s.files();
    // one half of the oldest pair, then the whole pair, leaves the feed
    for gone in [1, 2] {
        assert_eq!(s.import(&all[gone..]), 0);
        assert_eq!(s.files(), before);
        assert!(s.list("written").is_empty());
    }
    let new = post(
        "a00000000009",
        "A brand new story",
        "brand-new-story-here",
        EN,
        9,
    );
    let mut later = vec![&new];
    later.extend(&all[2..]);
    assert_eq!(s.import(&later), 0);
    let mut after = s.files();
    after.retain(|k, v| before.get(k) != Some(v));
    let changed: Vec<&str> = after.keys().map(String::as_str).collect();
    assert_eq!(
        changed,
        [
            "content/posts/brand-new-story-here/index.en.md",
            "source/imported.json",
            "source/slugs.json"
        ]
    );
}

#[test]
fn an_unusable_feed_fails_and_writes_nothing() {
    let mut s = Site::new("badfeed");
    let [en, th] = pair(1, 1);
    let good = feed(&[&en, &th]);
    let before = s.files();
    for bad in [
        "",
        "<!DOCTYPE html><html><head><title>Just a moment...</title></head><body>x</body></html>",
        &good[..good.len() - 40],
        &good[..good.len() / 2],
        r#"<rss version="2.0"><channel><title>x</title></channel></rss>"#,
    ] {
        assert_eq!(s.import_xml(bad), 1);
        assert_eq!(s.report["fatal"]["kind"], "feed");
        assert_eq!(s.report["fatal"]["transient"], true);
        assert_eq!(s.files(), before);
    }
    assert_eq!(s.import_xml(&good), 0);
}

#[test]
fn one_bad_story_does_not_stop_the_others() {
    let mut s = Site::new("bad");
    let good = post(
        "a00000000001",
        "A good story here",
        "a-good-story-here",
        EN,
        1,
    );
    let mut evil = post(
        "a00000000002",
        "An escaping story",
        "..%2F..%2F..%2Fescape",
        EN,
        2,
    );
    let mut broken = post(
        "a00000000003",
        "A story with a picture",
        "a-story-with-picture",
        EN,
        3,
    );
    broken.html += &img("1*AAAAAAAAAAAAAA", "");
    broken.html += &img("1*BBBBBBBBBBBBBB", "");
    s.cached_picture("1*AAAAAAAAAAAAAA");
    assert_eq!(s.import(&[&good, &evil, &broken]), 3);
    assert!(s.has("content/posts/a-good-story-here/index.en.md"));
    assert!(!s.has("content/posts/a-story-with-picture"));
    assert!(!s.root.parent().unwrap().join("escape").exists());
    // nothing about the failed stories is remembered, so the next run treats them as new
    let slugs = s.read("source/slugs.json");
    assert!(slugs.contains("a00000000001") && !slugs.contains("a00000000003"));
    let kinds: Vec<(String, bool)> = s.report["problems"]
        .as_array()
        .unwrap()
        .iter()
        .map(|p| {
            (
                p["kind"].as_str().unwrap().into(),
                p["transient"].as_bool().unwrap(),
            )
        })
        .collect();
    assert_eq!(kinds, [("feed-item".into(), false), ("image".into(), true)]);
    // the picture that did arrive is still there for the retry
    assert!(s.has("cache/1_AAAAAAAAAAAAAA.png"));
    s.cached_picture("1*BBBBBBBBBBBBBB");
    evil.slug = "a-fixed-story-link".into();
    assert_eq!(s.import(&[&good, &evil, &broken]), 0);
    assert!(s.has("content/posts/a-story-with-picture/img/1_BBBBBBBBBBBBBB.png"));
    assert!(s.has("content/posts/a-fixed-story-link/index.en.md"));
}

#[test]
fn a_story_is_held_while_its_twin_cannot_be_read() {
    let mut s = Site::new("halfbad");
    let [mut en, th] = pair(1, 1);
    en.slug = "a%2Fb".into();
    assert_eq!(s.import(&[&en, &th]), 3);
    assert_eq!(s.list("held"), std::slice::from_ref(&th.id));
    assert!(s.files().keys().all(|f| !f.starts_with("content/")));
    en.slug = "a-readable-slug-now".into();
    assert_eq!(s.import(&[&en, &th]), 0);
    assert!(s.has("content/posts/a-readable-slug-now/index.md"));
    assert!(s.has("content/posts/a-readable-slug-now/index.en.md"));
}

#[test]
fn words_in_a_title_are_not_a_result() {
    let mut s = Site::new("title");
    let p = post(
        "a00000000001",
        "Why most AI pilots FAILED and SKIPPED production",
        "why-most-ai-pilots-failed",
        EN,
        1,
    );
    assert_eq!(s.import(&[&p]), 0);
    assert!(s.report["fatal"].is_null() && s.list("problems").is_empty());
}

#[test]
fn pairing_two_published_stories_by_hand_takes_one_run() {
    let mut s = Site::new("join");
    let mut th = post("444444444444", "บทความไทย Rust 2026 guide", "th", TH, 1);
    th.html += &img("1*AAAAAAAAAAAAAA", "");
    s.cached_picture("1*AAAAAAAAAAAAAA");
    let en = post(
        "555555555555",
        "Its English twin",
        "its-english-twin-arrives",
        EN,
        3,
    );
    assert_eq!(s.import(&[&en, &th]), 0);
    let old = "rust-2026-guide";
    assert_eq!(s.cmd(&["new-translation", old]), 0);
    assert!(s.has(&format!("content/posts/{old}/index.en.md")));

    s.write(
        "source/pairs.json",
        r#"{"555555555555":{"en":"555555555555","th":"444444444444"}}"#,
    );
    // also when both posts have left the feed
    let other = post(
        "a00000000001",
        "Another story",
        "another-story-is-here",
        EN,
        9,
    );
    assert_eq!(s.import(&[&other]), 0);
    let dir = "content/posts/its-english-twin-arrives";
    assert!(!s.has(&format!("content/posts/{old}")));
    assert!(s.has(&format!("{dir}/img/1_AAAAAAAAAAAAAA.png")));
    let page = s.read(&format!("{dir}/index.md"));
    assert!(page.contains(r#"slug = "its-english-twin-arrives""#));
    assert!(page.contains(r#"story_id = "555555555555""#));
    assert!(page.contains(r#"twin_post_id = "555555555555""#));
    let page = s.read(&format!("{dir}/index.en.md"));
    assert!(page.contains(r#"twin_post_id = "444444444444""#) && !page.contains("translated"));
    for (rel, to) in [
        ("static/posts", "/posts/its-english-twin-arrives/"),
        ("static/en/posts", "/en/posts/its-english-twin-arrives/"),
    ] {
        assert!(
            s.read(&format!("{rel}/{old}/index.html"))
                .contains(&format!("url={to}"))
        );
    }
    assert!(!s.read("source/slugs.json").contains("444444444444"));

    // stable, also with both posts back in the feed
    let before = s.files();
    assert_eq!(s.import(&[&other]), 0);
    assert_eq!(s.import(&[&other, &en, &th]), 0);
    assert_eq!(s.files(), before);
}

#[test]
fn a_wrong_pair_can_be_taken_apart_and_paired_right() {
    let mut s = Site::new("swap");
    let en = post(
        "555555555555",
        "Laravel story",
        "the-laravel-story-in-english",
        EN,
        3,
    );
    let mut wrong = post("666666666666", "มัลแวร์ npm 5400 report", "th", TH, 3);
    wrong.html += &img("1*CCCCCCCCCCCCCC", "");
    s.cached_picture("1*CCCCCCCCCCCCCC");
    let right = post("444444444444", "เรื่อง Laravel rust compile", "th", TH, 2);
    s.write(
        "source/pairs.json",
        r#"{"555555555555":{"en":"555555555555","th":"666666666666"}}"#,
    );
    assert_eq!(s.import(&[&en, &wrong, &right]), 0);
    let kept = "content/posts/the-laravel-story-in-english";
    assert!(s.read(&format!("{kept}/index.md")).contains("666666666666"));

    s.write(
        "source/pairs.json",
        r#"{"555555555555":{"en":"555555555555","th":"444444444444"}}"#,
    );
    let other = post(
        "a00000000001",
        "Another story",
        "another-story-is-here",
        EN,
        9,
    );
    assert_eq!(s.import(&[&other]), 0);
    assert!(
        s.read(&format!("{kept}/index.md"))
            .contains(r#"post_id = "444444444444""#)
    );
    assert!(!s.has(&format!("{kept}/img")));
    let own = "content/posts/npm-5400-report";
    assert!(
        s.read(&format!("{own}/index.md"))
            .contains(r#"twin_slug = """#)
    );
    assert!(s.has(&format!("{own}/img/1_CCCCCCCCCCCCCC.png")));
    assert!(s.has("static/posts/laravel-rust-compile/index.html"));
    // the kept address has a page, so it is no redirect
    assert!(!s.has("static/posts/the-laravel-story-in-english"));
    let before = s.files();
    assert_eq!(s.import(&[&other, &en, &wrong, &right]), 0);
    assert_eq!(s.files(), before);
}

#[test]
fn mistakes_in_the_pairs_file_are_named() {
    let mut s = Site::new("pairsfile");
    let [en, th] = pair(1, 1);
    assert_eq!(s.import(&[&en, &th]), 0);
    assert_eq!(s.list("auto_pairs").len(), 1);
    let before = s.files();
    assert_eq!(s.import(&[&en, &th]), 0);
    assert!(s.list("auto_pairs").is_empty());
    let (e, t) = (&en.id, &th.id);
    for (file, says) in [
        (
            format!(r#"{{"{e}":{{"en":"{e}","th":"{t}"}},"x":{{"en":"x","th":"{t}"}}}}"#),
            "more than one place",
        ),
        (format!(r#"{{"{t}":{{"en":"{t}","th":"{e}"}}}}"#), "swapped"),
    ] {
        s.write("source/pairs.json", &file);
        assert_eq!(s.import(&[&en, &th]), 1);
        assert!(
            s.report["fatal"]["message"]
                .as_str()
                .unwrap()
                .contains(says)
        );
        s.write(
            "source/pairs.json",
            std::str::from_utf8(&before["source/pairs.json"]).unwrap(),
        );
        assert_eq!(s.files(), before);
    }
}

#[test]
fn a_page_changed_by_hand_is_never_overwritten() {
    let mut s = Site::new("hand");
    let mut p = post(
        "888888888888",
        "Edited in both places",
        "edited-in-both-places",
        EN,
        1,
    );
    let mut q = post(
        "999999999999",
        "Edited on Medium only",
        "edited-on-medium-only",
        EN,
        1,
    );
    assert_eq!(s.import(&[&p, &q]), 0);
    let rel = "content/posts/edited-in-both-places/index.en.md";
    let fixed = s.read(rel).replace("Part A</h3>", "Part A (by hand)</h3>");
    s.write(rel, &fixed);
    // nothing new on Medium: just a note
    assert_eq!(s.import(&[&p, &q]), 0);
    assert_eq!(s.read(rel), fixed);
    assert!(s.list("notes")[0].contains(rel));
    // edited on Medium: kept, and somebody has to look
    p.html += "<p>new on Medium</p>";
    q.html += "<p>new on Medium</p>";
    (p.updated_day, q.updated_day) = (5, 5);
    assert_eq!(s.import(&[&p, &q]), 3);
    assert_eq!(s.read(rel), fixed);
    assert_eq!(s.report["problems"][0]["kind"], "medium-edit");
    assert!(s.list("problems")[0].contains(rel));
    assert!(
        s.read("content/posts/edited-on-medium-only/index.en.md")
            .contains("new on Medium")
    );
    // the documented way out: drop the page's record
    let mut done: serde_json::Value =
        serde_json::from_str(&s.read("source/imported.json")).unwrap();
    done["pages"]
        .as_object_mut()
        .unwrap()
        .remove("edited-in-both-places/index.en.md");
    s.write("source/imported.json", &done.to_string());
    assert_eq!(s.import(&[&p, &q]), 0);
    assert!(s.read(rel).contains("new on Medium"));
}

#[test]
fn corrections_survive_every_import() {
    let mut s = Site::new("edits");
    let mut en = post(
        "888888888888",
        "Costs 5x less",
        "a-story-about-costs",
        EN,
        1,
    );
    en.html = format!(
        "<p>It is 5x cheaper &amp; faster.</p><h3>Why 5x</h3><p>{EN}</p>{}{}",
        img("1*AAAAAAAAAAAAAA", ""),
        img("1*BBBBBBBBBBBBBB", "from Medium")
    );
    let mut th = post("777777777777", "เรื่อง Rust one two", "th", TH, 4);
    th.html += &img("1*AAAAAAAAAAAAAA", "");
    s.cached_picture("1*AAAAAAAAAAAAAA");
    s.cached_picture("1*BBBBBBBBBBBBBB");
    let other = post(
        "a00000000001",
        "Another story",
        "another-story-is-here",
        EN,
        9,
    );
    assert_eq!(s.import(&[&en, &th]), 0);
    assert_eq!(s.cmd(&["new-translation", "rust-one-two"]), 0);
    let page = "content/posts/a-story-about-costs/index.en.md";
    let tr = "content/posts/rust-one-two/index.en.md";

    // added while the posts are in the feed, or after they left it: the same page
    let edits = r#"
[[edit]]
id = "888888888888"
lang = "en"
find = "5x"
replace = "about 1.7 (not 5x)"
note = "price list"

[[edit]]
id = "888888888888"
lang = "en"
find = "never there"
replace = "nor this"
note = "gone from Medium"
"#;
    let alts = |text: &str| {
        format!(
            "[\"1*AAAAAAAAAAAAAA\"]\nth = \"ตาราง\"\nen = \"{text}\"\n[\"1*BBBBBBBBBBBBBB\"]\nen = \"ours\"\n"
        )
    };
    let start = s.files();
    let mut results = Vec::new();
    for posts in [vec![&other, &en, &th], vec![&other]] {
        for (k, v) in &start {
            fs::write(s.root.join(k), v).unwrap();
        }
        s.write("source/edits.toml", edits);
        s.write("source/alts.toml", &alts("A \\\"table\\\" of prices"));
        assert_eq!(s.import(&posts), 0);
        let text = s.read(page);
        assert_eq!(text.matches("about 1.7 (not 5x)").count(), 4, "{text}");
        assert!(text.contains(r#"title = "Costs about 1.7 (not 5x) less""#));
        assert!(text.contains(r#"<h3 id="why-about-1-7-not-5x">"#));
        assert!(text.contains(r#"alt="A &quot;table&quot; of prices""#));
        assert!(text.contains(r#"alt="from Medium""#) && !text.contains("ours"));
        assert!(
            s.read(tr)
                .contains(r#"alt="A &quot;table&quot; of prices""#)
        );
        assert!(
            s.read("content/posts/rust-one-two/index.md")
                .contains(r#"alt="ตาราง""#)
        );
        assert!(s.list("notes").iter().any(|n| n.contains("never there")));
        let before = s.files();
        assert_eq!(s.import(&[&other]), 0);
        assert_eq!(s.import(&[&other, &en, &th]), 0);
        assert_eq!(s.files(), before);
        results.push(text);
    }
    assert_eq!(results[0], results[1]);

    // a better alt text replaces ours everywhere
    s.write("source/alts.toml", &alts("Price list"));
    assert_eq!(s.import(&[&other]), 0);
    for f in [page, tr] {
        assert!(s.read(f).contains(r#"alt="Price list""#), "{f}");
        assert!(!s.read(f).contains("of prices"));
    }
    // a newer edit on Medium comes in with the corrections on top
    en.html += "<p>Still 5x.</p>";
    en.updated_day = 8;
    assert_eq!(s.import(&[&other, &en]), 0);
    assert!(s.read(page).contains("Still about 1.7 (not 5x)."));

    s.write("source/edits.toml", "[[edit]]\nid = 1\n");
    let before = s.files();
    assert_eq!(s.import(&[&other]), 1);
    assert_eq!(s.report["fatal"]["transient"], false);
    assert_eq!(s.files(), before);
}

#[test]
fn translation_commands_leave_medium_pages_alone() {
    let mut s = Site::new("finalize");
    let [en, th] = pair(1, 1);
    let single = post("777777777777", "เรื่อง Rust one two", "th", TH, 1);
    assert_eq!(s.import(&[&en, &th, &single]), 0);
    let before = s.files();
    assert_eq!(
        s.cmd(&["finalize-translation", "english-story-number-1"]),
        1
    );
    assert_eq!(
        s.cmd(&["finalize-translation", "../posts/english-story-number-1"]),
        1
    );
    assert_eq!(s.files(), before);
    // a corrected Thai page with the same correction in the translation passes the check
    assert_eq!(s.cmd(&["new-translation", "rust-one-two"]), 0);
    let (page, tr) = (
        "content/posts/rust-one-two/index.md",
        "content/posts/rust-one-two/index.en.md",
    );
    let text = s
        .read(tr)
        .replace(TH, EN)
        .replace("เรื่อง Rust", "The Rust story");
    s.write(tr, &text);
    s.write(
        "source/edits.toml",
        "[[edit]]\nid = \"777777777777\"\nlang = \"th\"\nfind = \"Part A\"\nreplace = \"<em>Part</em> B\"\nnote = \"\"\n",
    );
    assert_eq!(s.import(&[&single]), 0);
    assert!(s.read(page).contains("<em>Part</em> B"));
    assert_eq!(s.cmd(&["check-translation", "rust-one-two"]), 1);
    s.write(tr, &s.read(tr).replace("Part A", "<em>Part</em> B"));
    assert_eq!(s.cmd(&["finalize-translation", "rust-one-two"]), 0);
    assert_eq!(s.cmd(&["check-translation", "rust-one-two"]), 0);
    let before = s.files();
    assert_eq!(s.import(&[&single]), 0);
    assert_eq!(s.files(), before);
}

#[test]
fn stories_the_site_cannot_show_are_reported() {
    let mut s = Site::new("refused");
    let good = post(
        "a00000000001",
        "A good story here",
        "a-good-story-here",
        &format!("{EN} It quotes 東京 and Łódź."),
        1,
    );
    let empty = post("a00000000002", "\u{200b} ", "no-title-story-here", EN, 2);
    let japanese = post(
        "a00000000003",
        "Claude Code入門",
        "claude-code-for-beginners",
        "この記事ではClaude CodeとRustを使ってWebアプリケーションを作る方法を説明します。",
        3,
    );
    // foreign text in a code block does not count
    let mut code = post(
        "a00000000004",
        "A story with code",
        "a-story-with-code",
        EN,
        4,
    );
    code.html += "<pre>この記事ではウェブアプリケーションを作る方法を説明します。この記事ではウェブアプリケーションを作る方法を説明します</pre>";
    assert_eq!(s.import(&[&good, &empty, &japanese, &code]), 3);
    let problems = s.list("problems");
    assert_eq!(problems.len(), 2, "{problems:?}");
    assert!(problems[0].contains("a00000000002") && problems[0].contains("title is empty"));
    assert!(problems[1].contains("a00000000003") && problems[1].contains("neither Thai nor"));
    let mut slugs: Vec<String> = fs::read_dir(s.root.join("content/posts"))
        .unwrap()
        .map(|e| e.unwrap().file_name().into_string().unwrap())
        .collect();
    slugs.sort();
    assert_eq!(slugs, ["a-good-story-here", "a-story-with-code"]);
    // a published story stays as it is when its new version cannot be used
    let before = s.read("content/posts/a-good-story-here/index.en.md");
    let mut blank = post("a00000000001", "", "a-good-story-here", EN, 1);
    blank.updated_day = 8;
    assert_eq!(s.import(&[&blank, &code]), 3);
    assert_eq!(
        s.read("content/posts/a-good-story-here/index.en.md"),
        before
    );
}

#[test]
fn unusual_markup_is_kept_readable_and_reported() {
    let mut s = Site::new("markup");
    s.cached_picture("1*AAAAAAAAAAAAAA");
    let mut p = post(
        "a00000000001",
        "Unusual markup",
        "unusual-markup-in-a-story",
        EN,
        1,
    );
    let cover =
        r#"<figure><img src="http://127.0.0.1:9/max/1024/1*AAAAAAAAAAAAAA.png" alt="x"></figure>"#;
    p.html = format!(
        r#"<p>See <a href="https://example.org/docs">the docs</a> and <code>npm i</code></p>{cover}<p>{EN}</p><h5>Main</h5><table><tr><td>cellA</td><td>cellB</td></tr></table><iframe src="https://player.vimeo.com/video/1"></iframe>"#
    );
    // a plain first line is still the subtitle
    let mut q = post(
        "a00000000002",
        "Plain first line",
        "plain-first-line-story",
        EN,
        1,
    );
    q.html = format!("<p>A plain <em>subtitle</em></p>{cover}<p>{EN}</p>");
    assert_eq!(s.import(&[&p, &q]), 0);
    let text = s.read("content/posts/unusual-markup-in-a-story/index.en.md");
    assert!(!text.contains("description ="), "{text}");
    assert!(
        text.contains(r#"<a href="https://example.org/docs">the docs</a> and <code>npm i</code>"#)
    );
    assert!(text.contains(r#"<h4 id="section-main">Main</h4><ul><li>cellA | cellB</li></ul>"#));
    assert!(text.contains(r#"<a href="https://player.vimeo.com/video/1">"#));
    let notes = s.list("notes");
    assert_eq!(notes.len(), 3, "{notes:?}");
    assert!(notes.iter().all(|n| n.contains("a00000000001")));
    assert!(
        s.read("content/posts/plain-first-line-story/index.en.md")
            .contains(r#"description = "A plain subtitle""#)
    );
    let before = s.files();
    assert_eq!(s.import(&[&p, &q]), 0);
    assert_eq!(s.files(), before);
}

#[test]
fn one_tag_per_topic() {
    let mut s = Site::new("tags");
    let old = post(
        "a00000000001",
        "An old story here",
        "an-old-story-is-here",
        EN,
        1,
    );
    let thai = post("777777777777", "เรื่อง Rust one two", "th", TH, 1);
    let new = post(
        "a00000000002",
        "A new story here",
        "a-new-story-is-here",
        EN,
        9,
    );
    // the tags a post has on Medium
    let xml = |posts: &[&Post]| {
        feed(posts).replace(
            "<category><![CDATA[rust]]></category>",
            "<category>llm</category><category>rust</category><category>large-language-models</category>",
        )
    };
    assert_eq!(s.import_xml(&xml(&[&old, &thai])), 0);
    assert_eq!(s.cmd(&["new-translation", "rust-one-two"]), 0);
    let pages = [
        "content/posts/an-old-story-is-here/index.en.md",
        "content/posts/rust-one-two/index.md",
        "content/posts/rust-one-two/index.en.md",
        "content/posts/a-new-story-is-here/index.en.md",
    ];
    assert!(s.read(pages[0]).contains(r#""llm", "rust", "large"#));

    s.write(
        "source/tags.toml",
        "alias = { llm = \"large-language-models\" }\nsome-story = [\"llm\"]\n",
    );
    // the old stories have left the feed
    assert_eq!(s.import_xml(&xml(&[&new])), 0);
    for p in pages {
        let text = s.read(p);
        assert!(
            text.contains("tags = [\"large-language-models\", \"rust\"]\n"),
            "{p}: {text}"
        );
    }
    let before = s.files();
    assert_eq!(s.import_xml(&xml(&[&new, &old, &thai])), 0);
    assert_eq!(s.files(), before);

    s.write("source/tags.toml", "alias = { a = \"b\", b = \"a\" }\n");
    assert_eq!(s.import_xml(&xml(&[&new])), 1);
}

#[test]
fn our_alt_wins_only_on_a_hand_translation() {
    let mut s = Site::new("trans-alt");
    s.cached_picture("1*AAAAAAAAAAAAAA");
    s.cached_picture("1*BBBBBBBBBBBBBB");
    let mut th = post("777777777777", "เรื่อง Rust one two", "th", TH, 1);
    let pictures = img("1*AAAAAAAAAAAAAA", "from Medium") + &img("1*BBBBBBBBBBBBBB", "kept");
    th.html += &pictures;
    let mut en = post(
        "888888888888",
        "An English story",
        "an-english-story-here",
        EN,
        4,
    );
    en.html += &pictures;
    assert_eq!(s.import(&[&th, &en]), 0);
    assert_eq!(s.cmd(&["new-translation", "rust-one-two"]), 0);
    s.write(
        "source/alts.toml",
        "[\"1*AAAAAAAAAAAAAA\"]\nen = \"Table, headings in Thai\"\n",
    );
    let tr = "content/posts/rust-one-two/index.en.md";
    let ours = r#"alt="Table, headings in Thai""#;
    let both = [r#"alt="from Medium""#, r#"alt="kept""#];
    assert_eq!(s.import(&[&th, &en]), 0);
    let text = s.read(tr);
    assert!(text.contains(ours) && text.contains(both[1]) && !text.contains(both[0]));
    for page in [
        "content/posts/rust-one-two/index.md",
        "content/posts/an-english-story-here/index.en.md",
    ] {
        let text = s.read(page);
        assert!(both.iter().all(|a| text.contains(a)) && !text.contains(ours));
    }
    // the translation commands keep it
    s.write(
        tr,
        &text.replace(TH, EN).replace("เรื่อง Rust", "The Rust story"),
    );
    assert_eq!(s.cmd(&["finalize-translation", "rust-one-two"]), 0);
    assert!(s.read(tr).contains(ours));
    assert_eq!(s.cmd(&["check-translation", "rust-one-two"]), 0);
    let before = s.files();
    assert_eq!(s.import(&[&th, &en]), 0);
    assert_eq!(s.files(), before);
}

#[test]
fn a_correction_can_remove_the_subtitle_and_a_link() {
    let mut s = Site::new("remove");
    s.cached_picture("1*AAAAAAAAAAAAAA");
    let mut p = post(
        "888888888888",
        "About a launch",
        "about-a-launch-today",
        EN,
        1,
    );
    let html = format!(
        r#"<p>5 February 2026</p><figure><img src="http://127.0.0.1:9/max/1024/1*AAAAAAAAAAAAAA.png" alt="x"></figure><p>{EN} <a href="https://gone.example/">Gone</a></p>"#
    );
    p.html = html.clone();
    assert_eq!(s.import(&[&p]), 0);
    let page = "content/posts/about-a-launch-today/index.en.md";
    assert!(s.read(page).contains(r#"description = "5 February 2026""#));
    s.write(
        "source/edits.toml",
        r#"
[[edit]]
id = "888888888888"
lang = "en"
find = "5 February 2026"
replace = ""
note = "not a subtitle"

[[edit]]
id = "888888888888"
lang = "en"
find = '<a href="https://gone.example/">Gone</a>'
replace = "Gone"
note = "404"
"#,
    );
    let other = post(
        "a00000000001",
        "Another story",
        "another-story-is-here",
        EN,
        9,
    );
    let right = |s: &Site| {
        let text = s.read(page);
        assert!(
            !text.contains("description") && !text.contains("February"),
            "{text}"
        );
        assert!(text.contains("words. Gone</p>"), "{text}");
    };
    assert_eq!(s.import(&[&other]), 0);
    right(&s);
    let before = s.files();
    assert_eq!(s.import(&[&other, &p]), 0);
    assert_eq!(s.files(), before);
    // edited on Medium since, with the old text still in it
    p.html = html + "<p>One more line.</p>";
    p.updated_day = 8;
    assert_eq!(s.import(&[&other, &p]), 0);
    right(&s);
    assert!(s.read(page).contains("One more line."));
}

/// The feed item of a member-only story: a description, but no content:encoded.
fn without_body(xml: &str) -> String {
    let (head, rest) = xml.split_once("<content:encoded>").unwrap();
    let (_, tail) = rest.split_once("</content:encoded>").unwrap();
    format!("{head}<description><![CDATA[<p>The first few words&#8230;</p>]]></description>{tail}")
}

#[test]
fn a_feed_item_without_a_body_never_becomes_or_replaces_a_page() {
    let mut s = Site::new("nobody");
    let mut free = post(
        "a00000000001",
        "A story that was free",
        "a-story-that-was-free",
        EN,
        1,
    );
    let new = post(
        "a00000000002",
        "A members only story",
        "a-members-only-story",
        EN,
        2,
    );
    let other = post(
        "a00000000003",
        "Another good story",
        "another-good-story-here",
        EN,
        3,
    );
    let rc = s.import_xml(&without_body(&feed(&[&new])));
    assert_eq!(rc, 3);
    assert!(!s.has("content/posts/a-members-only-story"));
    assert_eq!(s.report["problems"][0]["transient"], false);
    assert_eq!(s.import(&[&free, &other]), 0);
    let before = s.files();
    // the same version without its text: the page is all there is to know
    assert_eq!(s.import_xml(&without_body(&feed(&[&free]))), 0);
    assert_eq!(s.files(), before);
    // edited since, and the feed has only the description
    free.updated_day = 9;
    assert_eq!(s.import_xml(&without_body(&feed(&[&free]))), 3);
    assert_eq!(s.report["problems"][0]["id"], "a00000000001");
    assert_eq!(s.files(), before);
    // a tracking pixel alone is no body either
    free.html = r#"<img src="https://medium.com/_/stat?event=post.clientViewed" width="1">"#.into();
    assert_eq!(s.import(&[&free]), 3);
    assert_eq!(s.files(), before);
}

#[test]
fn a_story_removed_by_hand_stays_removed() {
    let mut s = Site::new("takedown");
    let single = post(
        "a00000000001",
        "A story to take down",
        "a-story-to-take-down",
        EN,
        1,
    );
    let kept = post(
        "a00000000002",
        "A story that stays",
        "a-story-that-stays-here",
        EN,
        2,
    );
    let [en, th] = pair(1, 3);
    let all = [&single, &kept, &en, &th];
    assert_eq!(s.import(&all), 0);
    let remove = |s: &Site, rel: &str| fs::remove_file(s.root.join(rel)).unwrap();
    let single_page = "content/posts/a-story-to-take-down/index.en.md";
    let en_page = "content/posts/english-story-number-1/index.en.md";
    let th_page = "content/posts/english-story-number-1/index.md";

    fs::remove_dir_all(s.root.join("content/posts/a-story-to-take-down")).unwrap();
    for run in 0..2 {
        assert_eq!(s.import(&all), 0, "run {run}");
        assert!(!s.has(single_page));
        assert!(
            s.list("notes")
                .iter()
                .any(|n| n.contains("a00000000001: taken down"))
        );
        assert!(
            s.read("source/imported.json")
                .contains("a-story-to-take-down/index.en.md")
        );
        assert!(s.read("source/slugs.json").contains("a00000000001"));
    }
    // one half of a pair: the other one stays, without a link to it
    remove(&s, en_page);
    for _ in 0..2 {
        assert_eq!(s.import(&all), 0);
        assert!(!s.has(en_page));
        assert!(s.read(th_page).contains("twin_slug = \"\""));
    }
    // both halves
    remove(&s, th_page);
    assert_eq!(s.import(&all), 0);
    assert!(!s.has(th_page) && !s.has(en_page));
    assert!(s.read("source/pairs.json").contains(&th.id));
    let down = s.files();
    assert_eq!(s.import(&all), 0);
    assert_eq!(s.files(), down);

    // deleting the record brings it back, and so does --force
    let records: String = s
        .read("source/imported.json")
        .lines()
        .filter(|l| !l.contains("a-story-to-take-down/"))
        .collect::<Vec<_>>()
        .join("\n")
        .replace(",\n  }", "\n  }");
    s.write("source/imported.json", &records);
    assert_eq!(s.import(&all), 0);
    assert!(s.has(single_page) && !s.has(th_page));
    // for sync.sh: stories on a page or taken down need no alert
    for id in [&single.id, &kept.id, &en.id, &th.id] {
        assert!(s.list("settled").contains(id), "{id}");
    }
    assert_eq!(s.cmd(&["--feed", "feed.xml", "--force"]), 0);
    assert!(s.has(th_page) && s.has(en_page));
    assert!(
        s.read(th_page)
            .contains(&format!("twin_post_id = \"{}\"", en.id))
    );
}

#[test]
fn a_thai_story_removed_with_its_translation_stays_removed() {
    let mut s = Site::new("takedown-tr");
    let th = post("f0000000000a", "บทความ ทดสอบ การถอด", "th", TH, 1);
    assert_eq!(s.import(&[&th]), 0);
    let slug = "f0000000000a";
    assert!(s.read("source/slugs.json").contains(slug));
    assert_eq!(s.cmd(&["new-translation", slug]), 0);
    assert_eq!(s.import(&[&th]), 0);
    fs::remove_dir_all(s.root.join("content/posts").join(slug)).unwrap();
    for _ in 0..2 {
        assert_eq!(s.import(&[&th]), 0);
        assert!(!s.has(&format!("content/posts/{slug}/index.md")));
    }
}

#[test]
fn pictures_are_whole_and_usable_by_the_build() {
    let mut s = Site::new("pictures");
    let mut p = post(
        "a00000000001",
        "A story with two pictures",
        "a-story-with-two-pictures",
        EN,
        1,
    );
    p.html += &(img("1*cut", "cut") + &img("1*gray", "gray"));
    let gray = image::GrayImage::from_fn(40, 30, |x, y| image::Luma([(x * y % 251) as u8]));
    gray.save(s.root.join("cache/1_gray.png")).unwrap();
    s.cached_picture("1*cut");
    let whole = s.root.join("cache/1_cut.png");
    let bytes = fs::read(&whole).unwrap();
    fs::write(&whole, &bytes[..bytes.len() / 2]).unwrap();
    // the broken file is thrown away and downloaded again, which fails here (closed port)
    assert_eq!(s.import(&[&p]), 3);
    assert_eq!(s.report["problems"][0]["kind"], "image");
    assert_eq!(s.report["problems"][0]["transient"], true);
    assert!(!whole.exists() && !s.has("content/posts/a-story-with-two-pictures"));

    s.cached_picture("1*cut");
    assert_eq!(s.import(&[&p]), 0);
    let dir = s.root.join("content/posts/a-story-with-two-pictures/img");
    let color = |f: &str| image::open(dir.join(f)).unwrap().color();
    assert_eq!(color("1_gray.png"), image::ColorType::Rgb8);
    let rgb = fs::read(dir.join("1_cut.png")).unwrap();
    assert_eq!(rgb, bytes, "a picture that needs nothing keeps its bytes");
    let before = s.files();
    assert_eq!(s.import(&[&p]), 0);
    assert_eq!(s.files(), before);

    // in the story's folder: a picture to convert is converted, a broken one fetched again
    gray.save(dir.join("1_gray.png")).unwrap();
    assert_eq!(s.import(&[&p]), 0);
    assert_eq!(s.files(), before);
    fs::write(dir.join("1_cut.png"), &bytes[..bytes.len() / 2]).unwrap();
    assert_eq!(s.import(&[&p]), 3);
    s.cached_picture("1*cut");
    assert_eq!(s.import(&[&p]), 0);
    assert_eq!(s.files(), before);
}

#[test]
fn a_hand_translation_stays_marked_until_somebody_updates_it() {
    let mut s = Site::new("outdated");
    let mut th = post("f0000000000b", "บทความ ทดสอบ คำแปล", "th", TH, 1);
    th.html += &img("1*pic", "");
    s.cached_picture("1*pic");
    assert_eq!(s.import(&[&th]), 0);
    let slug = "f0000000000b";
    let en = format!("content/posts/{slug}/index.en.md");
    assert_eq!(s.cmd(&["new-translation", slug]), 0);
    let outdated = |s: &Site| s.list("outdated_translations") == [slug];
    // learned as it is, and worth one commit
    assert_eq!(s.import(&[&th]), 0);
    assert!(!outdated(&s) && s.list("written") == ["source/imported.json"]);
    assert!(s.read("source/imported.json").contains("\"translations\""));
    assert_eq!(s.import(&[&th]), 0);
    assert!(s.list("written").is_empty());

    // only the Thai title changes
    th.title = "บทความ ทดสอบ คำแปล แก้แล้ว".into();
    th.updated_day = 3;
    for run in 0..3 {
        assert_eq!(s.import(&[&th]), 0);
        assert!(outdated(&s), "run {run}");
        assert!(
            s.list("notes")
                .iter()
                .any(|n| n.contains("Thai original changed"))
        );
    }
    // what the importer itself puts on the English page does not count as an update
    s.write(
        "source/alts.toml",
        "[\"1*pic\"]\nen = \"A picture\"\nth = \"รูป\"\n",
    );
    s.write("source/tags.toml", "[alias]\nrust = \"rustlang\"\n");
    for _ in 0..2 {
        assert_eq!(s.import(&[&th]), 0);
        assert!(s.read(&en).contains("A picture") && s.read(&en).contains("rustlang"));
        assert!(outdated(&s));
    }
    // changed by hand
    s.write(&en, &s.read(&en).replace("Part A", "Part one"));
    assert_eq!(s.import(&[&th]), 0);
    assert!(!outdated(&s));
    assert_eq!(s.import(&[&th]), 0);
    assert!(!outdated(&s));

    // or looked at and found good: finalize-translation
    th.html += "<p>เพิ่มเติม</p>";
    th.updated_day = 4;
    assert_eq!(s.import(&[&th]), 0);
    assert!(outdated(&s));
    assert_eq!(s.cmd(&["finalize-translation", slug]), 0);
    assert_eq!(s.import(&[&th]), 0);
    assert!(!outdated(&s));

    // gone with the translation
    fs::remove_file(s.root.join(&en)).unwrap();
    assert_eq!(s.import(&[&th]), 0);
    assert!(!s.read("source/imported.json").contains("\"translations\""));
}

#[test]
fn moved_slugs_are_listed_under_the_slug_they_have_now() {
    let mut s = Site::new("moved");
    let [en, th] = pair(1, 1);
    let mut th = th;
    th.title = "ทดสอบ old thai slug words".into();
    let other = post(
        "a00000000002",
        "A story that stays",
        "a-story-that-stays-here",
        EN,
        2,
    );
    // a move made before the file existed: only its redirect page tells
    fs::create_dir_all(s.root.join("static/posts/a-very-old-slug")).unwrap();
    s.write(
        "static/posts/a-very-old-slug/index.html",
        r#"<meta http-equiv="refresh" content="0; url=/posts/old-thai-slug-words/">"#,
    );
    s.write("source/pairs.json", "{}\n");
    // imported apart, then paired by hand
    let mut apart = th.html.clone();
    apart.truncate(apart.find("<h3>").unwrap());
    let alone = Post {
        html: apart,
        ..post(&th.id, &th.title, "th", TH, 1)
    };
    assert_eq!(s.import(&[&alone, &en, &other]), 0);
    let moved = |s: &Site| -> BTreeMap<String, String> {
        serde_json::from_str(&s.read("source/moved.json")).unwrap()
    };
    assert_eq!(moved(&s)["a-very-old-slug"], "old-thai-slug-words");
    assert!(
        s.has("content/posts/old-thai-slug-words/index.md"),
        "{:?}",
        s.files().keys()
    );
    s.write(
        "source/pairs.json",
        &format!(r#"{{"{0}":{{"en":"{0}","th":"{1}"}}}}"#, en.id, th.id),
    );
    assert_eq!(s.import(&[&th, &en, &other]), 0);
    let now = "english-story-number-1";
    assert_eq!(moved(&s)["old-thai-slug-words"], now);
    assert_eq!(moved(&s)["a-very-old-slug"], now);
    let before = s.files();
    assert_eq!(s.import(&[&th, &en, &other]), 0);
    assert_eq!(s.files(), before);
    // the old slug has a page again: not a former one any more
    s.write("source/pairs.json", "{}\n");
    s.write(
        "source/moved.json",
        r#"{"a-story-that-stays-here":"english-story-number-1","gone":"a-story-that-stays-here"}"#,
    );
    assert_eq!(s.import(&[&th, &en, &other]), 0);
    assert!(!moved(&s).contains_key("a-story-that-stays-here"));
    assert_eq!(moved(&s)["gone"], "a-story-that-stays-here");
}
