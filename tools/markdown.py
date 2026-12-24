#!/usr/bin/env python3
"""Write a Markdown copy of every story and llms-full.txt into a built site.

usage: markdown.py <repo root> <built site>

/posts/<slug>/ also gets /posts/<slug>.md (English: /en/posts/<slug>.md) for readers and AI
assistants that prefer plain text. The wording comes from content/ unchanged; only markup differs.
Standard library only.
"""
import re
import sys
import tomllib
from html.parser import HTMLParser
from pathlib import Path
from urllib.parse import urljoin

BASE = "https://kuzop.com"
TEXT = {
    "th": {"source": "ที่มา", "author": "ผู้เขียน", "date": "เผยแพร่", "first": "เผยแพร่ครั้งแรกบน Medium",
           "points": "สรุปสั้น ๆ", "video": "วิดีโอ", "image": "ภาพ"},
    "en": {"source": "Source", "author": "Author", "date": "Published", "first": "First published on Medium",
           "points": "In short", "video": "Video", "image": "Image"},
}


class Markdown(HTMLParser):
    """The importer's small set of tags to Markdown."""

    def __init__(self, url, lang):
        super().__init__(convert_charrefs=True)
        self.url, self.t = url, TEXT[lang]
        self.blocks, self.buf = [], []
        self.lists, self.quote, self.pre, self.links = [], 0, False, []
        self.prefix = ""

    def flush(self):
        text = "".join(self.buf)
        self.buf = []
        if self.pre:
            return
        text = re.sub(r"[ \t\r\f\v\n]+", " ", text).replace(" \x00 ", "\x00").strip()
        text = re.sub(r" ?\x00 ?", "  \n", text).strip()
        if not text:
            return
        pad = "    " * max(len(self.lists) - 1, 0)
        lead = self.prefix or (pad + "    " if self.lists else "")
        text = lead + text.replace("\n", "\n" + " " * len(lead))
        if self.quote:
            text = "\n".join("> " + x for x in text.split("\n"))
        tight = bool(self.lists) and bool(self.prefix)
        self.blocks.append((tight, text))
        self.prefix = ""

    def handle_starttag(self, tag, attrs):
        a = dict(attrs)
        if tag in ("p", "figure", "figcaption", "hr", "h2", "h3", "h4", "h5", "ul", "ol", "li", "blockquote", "pre", "iframe"):
            self.flush()
        if tag in ("h2", "h3", "h4", "h5"):
            self.prefix = {"h2": "## ", "h3": "## ", "h4": "### ", "h5": "#### "}[tag]
        elif tag in ("ul", "ol"):
            self.lists.append([tag, 0])
        elif tag == "li" and self.lists:
            top = self.lists[-1]
            top[1] += 1
            self.prefix = "    " * (len(self.lists) - 1) + (f"{top[1]}. " if top[0] == "ol" else "- ")
        elif tag == "blockquote":
            self.quote += 1
        elif tag == "pre":
            self.pre = True
        elif tag == "br":
            self.buf.append("\n" if self.pre else "\x00")
        elif tag == "hr":
            self.blocks.append((False, "---"))
        elif self.pre:
            return
        elif tag == "strong":
            self.buf.append("**")
        elif tag == "em":
            self.buf.append("*")
        elif tag == "code":
            self.buf.append("`")
        elif tag == "a":
            self.links.append(urljoin(self.url, a.get("href") or ""))
            self.buf.append("[")
        elif tag == "img":
            self.buf.append(f"![{a.get('alt') or self.t['image']}]({urljoin(self.url, a.get('src') or '')})")
        elif tag == "iframe" and a.get("src"):
            self.blocks.append((False, f"[{self.t['video']}]({a['src']})"))

    def handle_endtag(self, tag):
        if tag == "pre":
            code = "".join(self.buf).strip("\n")
            self.buf, self.pre = [], False
            fence = "`" * max(3, max((len(x) for x in re.findall(r"`+", code)), default=0) + 1)
            self.blocks.append((False, f"{fence}\n{code}\n{fence}"))
        elif tag in ("p", "figure", "figcaption", "h2", "h3", "h4", "h5", "li"):
            self.flush()
            self.prefix = ""
        elif tag in ("ul", "ol"):
            self.flush()
            self.lists and self.lists.pop()
        elif tag == "blockquote":
            self.flush()
            self.quote -= 1
        elif self.pre:
            return
        elif tag == "strong":
            self.buf.append("**")
        elif tag == "em":
            self.buf.append("*")
        elif tag == "code":
            self.buf.append("`")
        elif tag == "a" and self.links:
            self.buf.append(f"]({self.links.pop()})")

    def handle_data(self, data):
        self.buf.append(data)

    def text(self):
        self.close()
        self.flush()
        out = ""
        for i, (tight, block) in enumerate(self.blocks):
            out += ("" if i == 0 else "\n" if tight and self.blocks[i - 1][0] else "\n\n") + block
        return out


def story(path, lang, sums):
    _, front, body = path.read_text("utf-8").split("+++", 2)
    meta = tomllib.loads(front)
    ex, t = meta.get("extra", {}), TEXT[lang]
    url = f"{BASE}{'' if lang == 'th' else '/en'}/posts/{meta['slug']}/"
    md = Markdown(url, lang)
    md.feed(body)
    s = sums.get(path.parent.name, {})
    head = [f"# {ex.get('headline') or meta['title']}", ""]
    about = s.get(lang) or meta.get("description")
    if about:
        head += [f"> {about}", ""]
    head += [f"- {t['source']}: {url}", f"- {t['author']}: Kittiphon Kamnuan", f"- {t['date']}: {meta['date']:%Y-%m-%d}"]
    if ex.get("medium_url") and not ex.get("translated"):
        head.append(f"- {t['first']}: {ex['medium_url']}")
    if s.get(lang + "_points"):
        head += ["", f"## {t['points']}", ""] + [f"- {x}" for x in s[lang + "_points"]]
    return meta, "\n".join(head) + "\n\n" + md.text() + "\n"


def main():
    root, site = Path(sys.argv[1]), Path(sys.argv[2])
    sums = tomllib.loads((root / "data/summaries.toml").read_text("utf-8"))
    for lang, name, sub in (("th", "index.md", ""), ("en", "index.en.md", "en/")):
        done = []
        for path in root.glob(f"content/posts/*/{name}"):
            meta, text = story(path, lang, sums)
            page = site / sub / "posts" / meta["slug"]
            if not (page / "index.html").is_file():  # drafts are not published
                continue
            page.with_name(meta["slug"] + ".md").write_text(text, "utf-8")
            done.append((meta["date"], text))
        done.sort(key=lambda x: x[0], reverse=True)
        full = "\n\n---\n\n".join(x[1].strip() for x in done)
        (site / sub / "llms-full.txt").write_text(full + "\n", "utf-8")
        print(f"markdown: {lang} {len(done)} stories, llms-full.txt {len(full.encode()) // 1024} KB")


if __name__ == "__main__":
    main()
