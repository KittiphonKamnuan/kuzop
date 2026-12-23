# kuzop.com design spec (v1, 2026-12-21)

Owner: Design. Audience: Dev-A (importer), Dev-B (site), Test.
Companion file: `design/wireframe.html` (static, no external fonts or scripts; open in any browser and resize).

Stack note (PO decision 2026-12-21): site generator is Zola (Tera templates), search is Pagefind. This spec
stays framework-agnostic CSS; Zola/Pagefind specifics are in sections 9-13.

Goal: a calm, Medium-like long-form reading experience for bilingual (TH default, EN at `/en/`) articles,
with its own identity ("kuzop"), static-first, and a small set of reader features that add delight without weight.

Content is the PO's own writing. Nothing in this spec changes wording. UI chrome strings (labels such as
"Contents", "Copy") are proposals in section 6 and can be changed by the PO.

---

## 0. Research notes: Medium's reading experience

Medium blocks scripted access (403), and this session was not permitted to fetch medium.com pages, so live
computed styles were NOT re-measured tonight. Values below combine public third-party write-ups with the
designer's prior inspection of medium.com article pages (2023-2025). Treat them as reference targets, not as
copied specs. Confidence: H = several sources agree, M = single source or prior inspection only.

| Element | Medium (reference) | Conf. | kuzop decision |
|---|---|---|---|
| Body face | Serif (Source Serif Pro in the reading column; earlier "Medium Content Serif", Georgia fallback) | H | Source Serif 4 (OFL) + Noto Serif Thai |
| UI / heading face | Sans (Sohne, commercial) | H | IBM Plex Sans Thai (OFL; includes Latin) |
| Body size / line-height desktop | 20px / 32px, letter-spacing -0.003em (older: 21px / 1.58) | M-H | 20px / 1.6 EN, 20px / 1.8 TH |
| Body size / line-height mobile | 18px / 28px | M-H | 18px / 1.56 EN, 18px / 1.8 TH |
| Paragraph gap | about 1.7em net desktop, about 1.1em net mobile (margin-top 2.14em minus line-trim) | M | 32px desktop, 24px mobile |
| Content column | 680px max, 24px side gutters (700px in an older write-up) | H | 680px measure, 24px gutters |
| Title | Sans bold 42px / 52px, -0.011em; mobile 32px / 38px | M | same sizes, weight 600 |
| Subtitle (deck) | Sans 22px / 28px, gray; mobile 20px / 24px | M | same sizes, muted color |
| Big subheading (RSS `h3`) | Sans bold 24px / 30px, about 1.95em top margin; mobile 20px / 24px | M | 24px / 30px, 48px top |
| Small subheading (RSS `h4`) | Sans bold 20px / 24px | M | 20px / 26px |
| Byline | 44px round avatar, name + "Follow", "N min read · date" 14px gray | M | 44px avatar, name, meta. No Follow |
| Figure | Image at column width (wide/full-bleed options), caption sans 14px gray centered, about 10px gap | M | column width desktop, bleed on mobile |
| Blockquote | 3px dark left rule, about 20px indent, serif italic | M | same idea, our colors |
| Pullquote | Larger serif, gray, centered or indented | M | not used by feed; spec kept small |
| Code block | Light gray box, mono about 16px, generous padding, horizontal scroll | M | 15px mono, 1.6 lh, scroll + copy |
| Inline code | Light gray pill, mono about 75% | M | 0.875em, surface bg |
| Links in body | Same color as text, underlined | H | text color, thin underline, accent on hover |
| Separator | Three spaced dots, centered | H | three dots (CSS), not an image |
| Read time | about 265 WPM + 12s for first image, 11s second, minus 1s each down to 3s | H | same formula EN; segmenter-based for TH (4.4) |
| Breakpoints | 552 / 728 / 904 / 1080 px | M | 552 / 728 / 1080 / 1232 |
| Header | 57px tall, hides on scroll down, reappears on scroll up | M | 56px, static in P1, hide-on-scroll P2 |
| Home card | Title sans bold 20px (16 mobile), deck 16px gray 2-line clamp, thumbnail right 160x107 (80x53 mobile), meta 13px | M | section 2.6 |

Sources:
- Medium Help Center, "Read time": https://help.medium.com/hc/en-us/articles/214991667-Read-time
- Yihui Xie, "Terrible Medium" (body 21px / 1.58, Medium Content Serif, Georgia fallback): https://yihui.org/en/2018/11/terrible-medium/
- "An in-depth (?) look into good text layouts" (700px, 21px / 33.18px, 18px mobile): https://uxdesign.cc/an-in-depth-look-into-good-text-blog-layouts-8773788c5b2c
- Design.md write-ups of Medium (Sohne UI, Source Serif in reading column, GT Super display): https://www.webdesignhot.com/design.md/medium/ and https://www.shadcn.io/design/medium
- Adobe, Source Serif Pro renamed Source Serif 4 with optical sizes: https://blog.adobe.com/en/publish/2021/03/04/source-serif-gets-optical-sizes
- Fonts In Use, Medium 2012 / 2015: https://www.fontsinuse.com/uses/2575/medium-com-2012

### Real-content inventory (measured from `.claude/feed-2026-12-21.xml`)

| Article (EN / TH) | h3 | pre | figure | figcaption | blockquote | ul / ol | EN words | TH non-space chars |
|---|---|---|---|---|---|---|---|---|
| AI-built UI looks the same | 42 / 42 | 5 / 5 | 7 / 7 | 0 / 0 | 0 / 0 | 24+1 | 4839 | 23442 |
| AI agent computer use | 31 / 31 | 2 / 2 | 7 / 7 | 0 / 0 | 1 / 1 | 21+1 | 4980 | 25229 |
| Cryptography weaknesses | 34 / 33 | 5 / 5 | 7 / 7 | 0 / 0 | 0 / 0 | 26+0 | 4569 | 23887 |
| Exchange Online failure | 38 / 38 | 0 / 0 | 7 / 7 | 0 / 6 | 0 / 0 | 23+0 | 3757 | 18623 |
| Claude Fable 5.2 | 43 / 43 | 0 / 0 | 7 / 7 | 0 / 0 | 0 / 0 | 21+0 | 3196 | 16680 |

Findings that affect design:
- h3 count is 31-43 per article (not 75). All headings are flat `h3`, though some are clearly sub-sections
  ("TLS", "SSH", "JWT" under "What developers should do now"). TOC is a flat list; it must scroll on its own.
- No `h4`, no inline `<code>`, no `<hr>` in the current feed. Spec them anyway (future posts).
- `<pre>`: lines up to 78 chars, line breaks are `<br>`, leading spaces carry YAML indentation, Thai comments
  appear inside code (`# ใช้เฉพาะ action หลัก`). Never wrap or re-indent; horizontal scroll.
- Every article has 7 figures of 1024px PNG; first figure directly after the deck acts as the hero.
- Medium put `&nbsp;` before the last word of many headings (widow control). Keep it; do not strip.
- Blockquote content is wrapped entirely in `<em>` (and contains a link).
- Last sections are "References" lists with long source titles and domains: needs `overflow-wrap: anywhere`.
- Deck detection (for Dev-A), three patterns seen:
  1. first block `<p><em>...</em></p>` (most articles) -> deck;
  2. first block `<h3>` that is not the title (computer-use EN + TH) -> deck;
  3. first block `<h3>` that repeats a longer form of the title, followed by `<p><em>` (crypto EN). The feed
     `<title>` is cut at the first sentence ("...Protects the Internet."), while the `h3` holds the full title.
     Recommendation: render that `h3` as the H1 (it is the PO's full title, wording unchanged) and the next
     `<p><em>` as deck. PM to confirm.
  In all cases the deck is removed from the body and rendered in the article header (2.3).
- Publish times are GMT and cross midnight in Bangkok (20 Dec 18:37 GMT = 21 Dec 01:37 ICT). Format both
  languages in one timezone (Asia/Bangkok) so a TH/EN twin never shows different dates.

---

## 1. Design tokens (paste-ready)

Breakpoints cannot be read from custom properties inside `@media`; they are listed as comments and must be
written as literal values in media queries.

```css
/* ========== kuzop tokens v1 ========== */
/* Breakpoints (use literally in @media):
   --bp-sm: 552px   larger card thumbnail, card deck shown
   --bp-md: 728px   desktop type scale; 680 column + 2 x 24 gutter fits exactly
   --bp-lg: 1080px  wider header, story-card thumbnail 160px
   --bp-xl: 1232px  TOC side rail appears (680 + 2 x (240 rail + 32 gap) + gutters) */

:root {
  color-scheme: light;

  /* ---- Color: light ---- */
  --c-bg: #FFFFFF;
  --c-surface: #F6F5F2;        /* code blocks, inline code, hovers, placeholders */
  --c-text: #222120;           /* 16.07:1 on bg, 14.74:1 on surface */
  --c-text-muted: #6B6863;     /* 5.55:1 on bg, 5.09:1 on surface */
  --c-border: #E7E5E1;         /* decorative separators only (1.26:1, not for controls) */
  --c-control: #8C8984;        /* control outlines and icons: 3.48:1 on bg (WCAG 1.4.11 needs 3:1) */
  --c-accent: #B4441C;         /* terracotta. 5.55:1 on bg; white on accent 5.55:1 */
  --c-link-line: #B9B6B0;      /* underline color of body links (decoration, text stays --c-text) */
  --c-selection: #FBE3D6;      /* text on selection 13.06:1 */
  --c-focus: var(--c-accent);
  --c-overlay: rgb(20 19 18 / 0.94);  /* lightbox backdrop */
  --c-progress: var(--c-accent);

  /* ---- Font stacks ---- */
  /* Latin glyphs come from the first family; Thai code points fall through to the Thai family via
     unicode-range (Source Serif 4 / latin subset has no Thai). Same stacks work for both languages. */
  --font-serif: "Source Serif 4", "Noto Serif Thai", Georgia, Cambria, "Times New Roman",
                "Thonburi", "Leelawadee UI", serif;
  --font-sans: "IBM Plex Sans Thai", system-ui, -apple-system, "Segoe UI", Roboto,
               "Thonburi", "Leelawadee UI", "Noto Sans Thai", sans-serif;
  --font-mono: ui-monospace, "SFMono-Regular", "SF Mono", Menlo, Consolas, "Liberation Mono",
               "IBM Plex Sans Thai", monospace;   /* Thai comments in code fall back to Plex Sans Thai */

  /* ---- Type scale: mobile first (360-727px) ---- */
  --fs-body: 18px;     --lh-body: 1.56;    /* 28px */
  --fs-title: 32px;    --lh-title: 1.19;   /* 38px */
  --fs-deck: 20px;     --lh-deck: 1.3;     /* 26px */
  --fs-h3: 20px;       --lh-h3: 1.25;      /* 25px */
  --fs-h4: 18px;       --lh-h4: 1.33;
  --fs-card-title: 18px; --lh-card-title: 1.3;
  --fs-card-deck: 15px;  --lh-card-deck: 1.45;
  --fs-ui: 14px;       --lh-ui: 1.43;      /* 20px: byline name, buttons, toc */
  --fs-meta: 13px;     --lh-meta: 1.54;    /* 20px: dates, read time */
  --fs-caption: 14px;  --lh-caption: 1.45;
  --fs-code: 14px;     --lh-code: 1.6;
  --fs-wordmark: 22px;

  --ls-body: -0.003em;
  --ls-title: -0.011em;
  --ls-head: -0.016em;
  --ls-ui: 0;

  --fw-regular: 400;
  --fw-bold: 700;      /* serif strong */
  --fw-head: 600;      /* all sans headings and title */

  /* ---- Spacing (4px base) ---- */
  --sp-1: 4px;  --sp-2: 8px;  --sp-3: 12px; --sp-4: 16px; --sp-5: 20px;
  --sp-6: 24px; --sp-7: 32px; --sp-8: 40px; --sp-9: 48px; --sp-10: 56px;
  --sp-11: 64px; --sp-12: 80px; --sp-13: 96px;

  /* Flow rhythm inside the article body */
  --flow-p: 24px;          /* gap between paragraphs, lists, pre */
  --flow-h3: 40px;         /* space above h3 */
  --flow-after-h: 8px;     /* space between a heading and the next block */
  --flow-figure: 32px;     /* space above and below figures */

  /* ---- Layout ---- */
  --measure: 680px;
  --measure-home: 680px;
  --gutter: 24px;
  --header-h: 56px;
  --toc-w: 240px;
  --toc-gap: 32px;
  --avatar: 44px;
  --thumb-w: 80px;  --thumb-h: 54px;

  /* ---- Radii ---- */
  --r-xs: 2px;      /* inline code */
  --r-sm: 4px;      /* code blocks, thumbnails, buttons */
  --r-md: 8px;      /* popovers, toast */
  --r-pill: 999px;  /* TH|EN toggle, tags */
  --r-round: 50%;   /* avatar */

  /* ---- Motion ---- */
  --dur-fast: 120ms;
  --dur-base: 200ms;
  --ease: cubic-bezier(0.2, 0, 0, 1);

  /* ---- Elevation (only overlays have shadows; cards use borders) ---- */
  --shadow-pop: 0 2px 4px rgb(0 0 0 / 0.06), 0 8px 24px rgb(0 0 0 / 0.12);
}

/* Desktop type scale */
@media (min-width: 728px) {
  :root {
    --fs-body: 20px;     --lh-body: 1.6;     /* 32px */
    --fs-title: 42px;    --lh-title: 1.24;   /* 52px */
    --fs-deck: 22px;     --lh-deck: 1.27;    /* 28px */
    --fs-h3: 24px;       --lh-h3: 1.25;      /* 30px */
    --fs-h4: 20px;       --lh-h4: 1.3;
    --fs-card-title: 20px; --lh-card-title: 1.25;
    --fs-card-deck: 16px;  --lh-card-deck: 1.5;
    --fs-code: 15px;
    --flow-p: 32px;
    --flow-h3: 48px;
    --flow-after-h: 12px;
    --flow-figure: 40px;
  }
}
@media (max-width: 359px) { :root { --gutter: 20px; } }
@media (min-width: 552px) { :root { --thumb-w: 112px; --thumb-h: 75px; } }
@media (min-width: 1080px) { :root { --thumb-w: 160px; --thumb-h: 107px; } }

/* ---- Thai overrides: taller lines, no negative tracking ---- */
:lang(th) {
  --lh-body: 1.8;        /* 18px -> 32.4px, 20px -> 36px */
  --lh-title: 1.35;
  --lh-deck: 1.5;
  --lh-h3: 1.45;
  --lh-h4: 1.5;
  --lh-card-title: 1.45;
  --lh-card-deck: 1.65;
  --lh-ui: 1.6;
  --lh-meta: 1.6;
  --lh-caption: 1.6;
  --lh-code: 1.7;        /* Thai comments in pre have stacked marks */
  --ls-body: 0;
  --ls-title: 0;
  --ls-head: 0;
}

/* ---- Dark theme: system preference unless user forced light ---- */
@media (prefers-color-scheme: dark) {
  :root:not([data-theme="light"]) {
    color-scheme: dark;
    --c-bg: #141312;
    --c-surface: #1E1D1B;
    --c-text: #E9E6E0;          /* 14.90:1 on bg, 13.52:1 on surface */
    --c-text-muted: #A6A29B;    /* 7.30:1 on bg, 6.63:1 on surface */
    --c-border: #34322F;
    --c-control: #77736D;       /* 3.94:1 on bg */
    --c-accent: #F0895F;        /* 7.47:1 on bg; bg-colored text on accent 7.47:1 */
    --c-link-line: #6A6660;
    --c-selection: #5A2C1A;     /* text on selection 9.32:1 */
    --c-overlay: rgb(0 0 0 / 0.94);
    --shadow-pop: 0 2px 4px rgb(0 0 0 / 0.4), 0 8px 24px rgb(0 0 0 / 0.6);
  }
}
/* ---- Dark theme: manual toggle ---- */
:root[data-theme="dark"] {
  color-scheme: dark;
  --c-bg: #141312;
  --c-surface: #1E1D1B;
  --c-text: #E9E6E0;
  --c-text-muted: #A6A29B;
  --c-border: #34322F;
  --c-control: #77736D;
  --c-accent: #F0895F;
  --c-link-line: #6A6660;
  --c-selection: #5A2C1A;
  --c-overlay: rgb(0 0 0 / 0.94);
  --shadow-pop: 0 2px 4px rgb(0 0 0 / 0.4), 0 8px 24px rgb(0 0 0 / 0.6);
}
```

### 1.1 Measured contrast (WCAG 2.x relative luminance, computed with a script tonight)

| Pair | Light | Dark | Requirement |
|---|---|---|---|
| text on bg | 16.07 | 14.90 | 4.5 AA |
| text on surface (code) | 14.74 | 13.52 | 4.5 AA |
| muted on bg (meta, deck, caption) | 5.55 | 7.30 | 4.5 AA |
| muted on surface | 5.09 | 6.63 | 4.5 AA |
| accent on bg (hover link, active TOC) | 5.55 | 7.47 | 4.5 AA |
| bg-colored text on accent (filled button) | 5.55 | 7.47 | 4.5 AA |
| control outline on bg | 3.48 | 3.94 | 3.0 non-text |
| text on selection | 13.06 | 9.32 | 4.5 AA |
| border on bg | 1.26 | 1.45 | decorative only, never the sole indicator of a control |

### 1.2 Base rules that must accompany the tokens (Thai-critical)

```css
html { -webkit-text-size-adjust: 100%; text-size-adjust: 100%; }
body {
  background: var(--c-bg); color: var(--c-text);
  font-family: var(--font-serif);
  overflow-wrap: break-word;        /* long URLs / tokens in references */
  word-break: normal;               /* NEVER break-all: it splits Thai words and Latin words mid-word */
  line-break: auto;
  text-rendering: optimizeLegibility;
  -webkit-font-smoothing: antialiased;
}
.prose li, .prose p { overflow-wrap: anywhere; }  /* only where long unbroken strings occur */
.prose p { text-wrap: pretty; }                   /* progressive; ignored where unsupported */
h1, h2, h3, .card-title { text-wrap: balance; }
::selection { background: var(--c-selection); }

:lang(th) {
  font-synthesis-style: none;       /* Thai has no italic face: keep Thai upright, Latin in <em> still italic */
  text-underline-offset: 0.3em;     /* keep underline below sara u / sara uu (U+0E38, U+0E39) */
  hyphens: manual;
}
:lang(en) { hyphens: manual; }      /* no auto-hyphenation; Medium does not hyphenate either */
```

Thai line-breaking notes:
- Thai has no spaces between words. Chromium, WebKit and Gecko all break Thai with dictionary-based
  segmentation by default, which is exactly what we want. Do not use `word-break: break-all` or
  `keep-all`, do not insert `<wbr>` or zero-width spaces, and do not use `text-align: justify`
  (Thai justification spreads gaps unevenly and looks broken).
- `<html lang="th">` on TH pages and `lang="en"` on EN pages are mandatory: line-break dictionaries,
  `:lang(th)` tokens, screen readers and hyphenation all key off it. On an EN page, Thai strings in chrome
  (the "ไทย" toggle label) get `lang="th"`; on a TH page, the "EN" label gets `lang="en"`.
- `text-wrap: balance` on Thai headings works with dictionary breaks and avoids one-word last lines.
- Mixed lines (Thai with "hybrid key exchange", "TLS, SSH, JWT", "CVE-2026–97631") render Latin in
  Source Serif 4 and Thai in Noto Serif Thai. With line-height 1.8 the taller Thai stack (tone marks above
  upper vowels) does not collide with the line above at 18-20px. Checked visually in the wireframe render
  using locally installed Noto Serif Thai; not checked on iOS/Windows.

---

## 2. Components

All sizes are CSS px. "M" = mobile 360-414px wide, "D" = desktop >= 1024px. Between 414 and 1024 values
follow the token breakpoints (type switches at 728px).

### 2.1 Page shell

- `<body>`: single column. Content wrapper `max-width: calc(var(--measure) + 2 * var(--gutter)); margin-inline: auto; padding-inline: var(--gutter)`.
- Order: skip link -> progress bar (article only) -> header -> main -> footer.
- Skip link "Skip to content" / "ข้ามไปยังเนื้อหา": visually hidden until focused, then fixed top-left 8px, `--c-accent` bg, bg-colored text, 14px sans 600, padding 8px 12px, radius 4px.
- Focus ring everywhere: `outline: 2px solid var(--c-focus); outline-offset: 2px;` on `:focus-visible` only.

### 2.2 Header

| | M | D |
|---|---|---|
| Height | 56px | 56px |
| Inner width | full width minus 2x24 gutter | max 1192px centered (wider than reading column, like Medium) |
| Bottom border | 1px `--c-border` | same |
| Left | wordmark (2.11) 22px | wordmark 22px |
| Right | search button, TH\|EN toggle, theme button (each icon 20px in a 40x40 hit area) | same + 16px gap; search shows a `Ctrl K` / `⌘K` hint chip (13px mono, muted) |
| Position | static in P1 (P2: hide on scroll down, show on scroll up, `position: sticky`) | same |

TH|EN toggle (segmented, global):
- Pill container: height 32px, radius `--r-pill`, 1px `--c-control` border, padding 2px.
- Two segments, each min-width 40px, 14px sans 600, letter-spacing 0.02em. Labels: "ไทย" and "EN".
- Active segment: `--c-text` bg, `--c-bg` text, `aria-current="true"`. Inactive: transparent, `--c-text-muted`, hover `--c-text`.
- Both are `<a hreflang>` links: on an article they go to the twin article URL; on home to `/` and `/en/`.
  If a twin does not exist, the inactive segment links to that language's home and gets `title` text
  ("No English version yet" / "ยังไม่มีฉบับภาษาไทย").
- Hit area: whole segment, at least 32x40 including padding on M (meets 24x24 WCAG 2.2 target minimum).

Theme button: 40x40 transparent button, 20px stroke icon (sun/moon, inline SVG, 1.5px stroke,
`currentColor`), `aria-label` "Switch theme" / "สลับธีม", `aria-pressed` not used; it cycles
auto -> light -> dark -> auto and shows a tooltip-like `title` with the current mode.

### 2.3 Article header

Vertical order and spacing (top of `<main>` to body start):

| Block | M | D |
|---|---|---|
| Space above breadcrumb (12), breadcrumb -> title 24px | 24px | 40px |
| Title `h1` | sans 600, `--fs-title` 32/38 (TH lh 1.35), `--ls-title` | 42/52 (TH lh 1.35) |
| Title -> deck | 8px | 12px |
| Deck (`p.deck`) | sans 400, 20/26 (TH 1.5), `--c-text-muted`, not italic even if source is `<em>` | 22/28 (TH 1.5) |
| Deck -> byline | 24px | 32px |
| Byline row | 44px avatar + 12px gap + two text lines | same |
| Byline -> action bar | 24px | 32px |
| Action bar | 48px tall, 1px `--c-border` top and bottom | same |
| Action bar -> notice | 16px | 16px |
| Notice line | 13px sans muted | same |
| Notice -> TOC disclosure (< 1232px) | 24px | 24px |
| -> hero figure / body | 32px | 40px |

Deck: rendered once, in the header; removed from the body. Keep the PO's `<em>` element for semantics but
override `font-style: normal` on `.deck em` (the deck is already distinguished by size and color; italic
sans at 22px is noisy, and Thai cannot be italic). Wording unchanged.

Byline block:
- Avatar: 44x44 circle. P1 uses the author image if the importer downloads it from the feed channel
  `<image>` (it is the PO's own avatar), else an initials disc "KK": `--c-surface` bg, 1px `--c-border`,
  sans 600 16px `--c-text`.
- Line 1: author name, sans 500 15px `--c-text` (links to home of the same language).
- Line 2: meta, 13px sans `--c-text-muted`: `{read time} · {date}` e.g. "18 min read · Dec 9, 2026" /
  "อ่าน 18 นาที · 9 ธ.ค. 2026". Middle dot U+00B7 with spaces. `<time datetime="2026-12-09">`.
- No Follow button, no member star.

Action bar (replaces Medium's clap/response bar). Left group: TOC button (only < 1232px, scrolls to the
disclosure and opens it). Right group, 8px gaps, each 40x40 icon button, `--c-text-muted`, hover `--c-text`:
1. language twin link (text button, not icon): "Read in English" / "อ่านฉบับภาษาไทย", 14px sans, underline on hover;
2. font size "Aa" (P2);
3. copy link (P1; icon + `aria-label` "Copy link" / "คัดลอกลิงก์"; on success a 2s toast, 2.13).

### 2.4 "Originally published on Medium" notice

- Placement 1 (top): one line under the action bar. 13px sans `--c-text-muted`, no box, no icon color:
  `Originally published on <a>Medium</a>` / `เผยแพร่ครั้งแรกบน <a>Medium</a>`; link goes to the article's
  canonical Medium URL (strip the `?source=rss...` query), underlined with `--c-link-line`, `rel="noopener"`.
- Placement 2 (end of article, before tags): same text plus date, 14px sans muted, top border 1px, padding 24px 0.
- Must not use Medium's logo, wordmark, green or typefaces. Text only.
- When `CANONICAL_MODE=medium`, `<link rel="canonical">` points to Medium (decision D1); the notice is shown
  in both modes.

### 2.5 Article body (`.prose`)

Base: `font-family: var(--font-serif); font-size: var(--fs-body); line-height: var(--lh-body); letter-spacing: var(--ls-body); color: var(--c-text);`
Flow: every direct child gets `margin-block: 0`; spacing is set by `* + *` rules below.

| Element | M | D | Notes |
|---|---|---|---|
| `p + p`, `p + ul`, `ul + p`, etc. | 24px top | 32px top | `--flow-p` |
| `strong` | serif 700 | same | Thai bold from Noto Serif Thai 700 |
| `em` | serif italic (Latin), Thai upright | same | `font-synthesis-style: none` on `:lang(th)` |
| `a` | color inherit; `text-decoration: underline 1px var(--c-link-line); text-underline-offset: 0.18em` (TH 0.3em) | same | hover/focus: decoration-color `--c-accent`, color `--c-accent`; visited same as link |
| `h3` | sans 600 20/25 (TH lh 1.45), top 40px, `scroll-margin-top: 24px` | 24/30, top 48px | next sibling top margin 8px (M) / 12px (D) |
| `h4` | sans 600 18/24, top 32px | 20/26, top 32px | not in feed yet |
| `ul`, `ol` | padding-left 28px; `li + li` top 12px; marker `--c-text` | padding-left 30px; `li + li` 14px | `ol` markers in sans 600 tabular figures; `li > strong:first-child` lead-ins stay bold serif |
| Nested list | top 12px, padding-left 24px | same | |
| `hr` | no rule line; `::before` with content "• • •" (U+2022 separated by spaces), 20px, letter-spacing 0.6em, centered, `--c-text-muted`, margin 48px auto | margin 56px auto | `role="separator"` implicit |
| `blockquote` | serif 400, inherits size, `border-left: 3px solid var(--c-text)`, padding-left 20px, margin-left 0 | padding-left 23px, margin-left -26px (hangs the rule into the gutter, like Medium) | Content already `<em>`: Latin italic, Thai upright. Links inside keep underline |
| `.pullquote` (future) | serif 400 italic 24/34, `--c-text-muted`, padding-left 20px, no border | 28/40, margin 48px 0 | Only if importer ever sees Medium pullquote markup |
| inline `code` | `--font-mono` 0.875em, `--c-surface` bg, padding 0.1em 0.35em, radius 2px | same | `overflow-wrap: anywhere` |
| `pre` | see 2.5.1 | | |
| `figure` | see 2.5.2 | | |

Heading anchors (P1, zero JS): importer gives each `h3` an id (2.5.3). On hover/focus of the heading, a `#`
link appears in the left gutter (D only, 24px wide, `--c-text-muted`, sans 400), `aria-label` "Link to this
section" / "ลิงก์ไปยังหัวข้อนี้". On M it is hidden; long-press is not needed.

#### 2.5.1 Code block (`pre`)

| | M | D |
|---|---|---|
| Width | full-bleed: `margin-inline: calc(-1 * var(--gutter))`, radius 0 | column width (680), radius 4px |
| Background | `--c-surface` | same |
| Padding | 16px 24px (24px left so text aligns with body text column) | 20px 24px |
| Font | `--font-mono` 14px / 1.6 (TH page 1.7) | 15px / 1.6 (TH 1.7) |
| Tab size | `tab-size: 2` | same |
| Overflow | `white-space: pre; overflow-x: auto; overscroll-behavior-x: contain` | same |
| Edge hint | when scrollable, a 24px right-edge fade (`mask-image: linear-gradient(to left, transparent, #000 24px)`) applied via scroll-driven animation or JS class `.is-scrollable` | same |
| Copy button | lives in a 36px toolbar strip on top of the block (same `--c-surface` bg, 1px `--c-border` bottom, right-aligned, 4px from the right edge), never overlaid on code: the wireframe render showed an overlaid button hides the end of one-line commands on mobile. Button 28px tall, sans 13px 600, `--c-text-muted`, 1px `--c-control` border, radius 4px, bg `--c-bg`. Server-rendered with `hidden`; JS removes `hidden` (strip height is constant, so no layout shift) | same; strip radius 4px 4px 0 0 |
| Spacing | 24px above/below | 32px |

The `<br>` line breaks must be preserved as line breaks (importer may convert `<br>` to `\n` inside `pre`;
either renders identically with `white-space: pre`). Do not syntax-highlight in P1 (content is YAML, shell,
nginx config and prose prompts; highlighting would mislead).

#### 2.5.2 Figure, image, caption

| | M | D |
|---|---|---|
| Image width | full-bleed: `margin-inline: calc(-1 * var(--gutter)); width: calc(100% + 2 * var(--gutter))` | 100% of column (680px). Source is 1024px wide, so 1.5x density on D |
| Aspect / CLS | `width` and `height` attributes from the real file (importer reads PNG header); `height: auto` | same |
| Spacing | 32px above/below | 40px |
| Loading | first figure: `loading="eager" fetchpriority="high"`; rest `loading="lazy" decoding="async"` | same |
| Caption | sans 14/20 (TH lh 1.6) `--c-text-muted`, centered, margin-top 12px, max-width 680, padding-inline gutter on M | same |
| Cursor | `zoom-in` when lightbox JS is loaded (P1 feature F6) | same |
| Dark mode | no filter on images (screenshots must stay faithful); add `outline: 1px solid var(--c-border); outline-offset: -1px` in dark only so white PNG edges do not glow into the page | |
| alt | kept as `alt=""` exactly as source (D5). Lightbox trigger button gets its own label ("Enlarge image" / "ขยายภาพ") so the control is announced even though the image is decorative | |

#### 2.5.3 Heading ids (for TOC, anchors, keyboard nav)

- EN: slugify text (lowercase ASCII, `&nbsp;` to space, non-alphanumerics to `-`, collapse, trim), dedupe with `-2`, `-3`.
- TH: Thai slugs become long percent-encoded URLs, so use `s1`, `s2`, ... by order. Same scheme may be used for EN for symmetry (simpler, and lets twin links keep the same `#sN` when structures match). Recommendation: `sN` for both.
- Every `h3` gets `tabindex="-1"` only when targeted by keyboard nav (JS), not in markup.

### 2.6 Home / list page

Structure (top to bottom): header -> intro -> story list -> footer.

Intro block:

| | M | D |
|---|---|---|
| Space above | 40px | 64px |
| Name `h1` | sans 600 28/34 (TH 1.35) | 36/44 |
| Bio | serif 18/1.56 (TH 1.8) `--c-text-muted`, max 2-3 lines; placeholder text until PO supplies (D6) | 20/1.6 |
| Links row | 14px sans: "Medium", "RSS", language switch; 16px gaps | same |
| Space below, then 1px `--c-border` | 32px | 48px |

Story card (`article.card`, entire card is one link on the title; thumbnail link `tabindex="-1" aria-hidden`):

| | M (360-551) | M+ (552-1079) | D (>= 1080) |
|---|---|---|---|
| Layout | grid: text left, thumb right top-aligned, 16px gap | same, 24px gap | same, 48px gap |
| Padding | 24px 0, bottom border 1px `--c-border` (none on last) | 28px 0 | 32px 0 |
| Title | sans 600 18/23 (TH 1.45), 3-line clamp | 20/25 | 20/25 |
| Deck | hidden < 552px (Medium hides it on narrow cards; title + meta are enough) | sans 400 16/24 (TH 1.65) `--c-text-muted`, 2-line clamp, margin-top 8px | same |
| Meta | 13px sans muted: `date · read time`, margin-top 12px | same | same |
| Thumbnail | 80x54, `object-fit: cover`, radius 2px, `--c-surface` bg while loading | 112x75 | 160x107 |
| Thumbnail source | first figure of the article (hero), a 320px-wide derivative if the importer can make one (else the 1024 file, `loading="lazy"`) | | |
| Hover (pointer devices) | title underline 1px `--c-link-line` offset 0.18em | | |

Card meta strings: "Dec 9, 2026 · 18 min read" / "9 ธ.ค. 2026 · อ่าน 18 นาที".
Sort newest first. With only 5 pairs, no pagination; add "Older stories on Medium" link at list end.

### 2.7 TOC (Contents)

Two presentations of the same list (built at build time from `h3`s):

D >= 1232px, side rail:
- `position: sticky; top: 32px` inside a left grid column of 240px, 32px gap to the column; `max-height: calc(100vh - 64px); overflow-y: auto; overscroll-behavior: contain`; thin scrollbar.
- Appears starting at the first `h3` (rail starts beside the body, not the header).
- Label "Contents" / "สารบัญ": sans 600 12px uppercase (EN only; Thai has no case), letter-spacing 0.08em, `--c-text-muted`, margin-bottom 12px.
- Items: sans 400 14px / 20px (TH 13.5px / 1.6), `--c-text-muted`, padding 4px 0 4px 12px, 2px left border transparent; current item (scrollspy) `--c-text`, weight 600, left border `--c-accent`. Long items wrap; no ellipsis (Thai ellipsis cuts mid-word).
- Rail auto-scrolls to keep the active item visible (JS, `scrollIntoView({block: "nearest"})` on the rail only, never on the page).

< 1232px, disclosure:
- `<details class="toc">` after the notice line. `<summary>`: "Contents (34)" / "สารบัญ (33)", sans 600 14px, 44px tall, chevron rotates on open; 1px border top and bottom.
- Open list: same item style, 15px on M for tap comfort, each item min-height 40px, max-height 60vh with scroll.
- Selecting an item closes the disclosure (JS; without JS it stays open, harmless).
- `h3` `scroll-margin-top: 24px` (no sticky header in P1; if P2 makes the header sticky, use 80px).

### 2.8 End of article

Order after the last body block: 64px space -> tags row (P2) -> Medium notice (placement 2) -> language twin
card -> "More from kuzop" (2-3 related cards, P2; P1 shows previous/next story) -> footer.
- Language twin card: 1px `--c-border` box, radius 4px, padding 20px 24px, sans 14px muted label
  "Also available in English" / "มีฉบับภาษาไทยด้วย" (written in the target language) + twin title sans 600 18/24 (lang attr of the twin).
- Prev/next: two-column grid on D (gap 24px), stacked on M; each: label 13px muted ("Previous" / "ก่อนหน้า",
  "Next" / "ถัดไป") + title sans 600 16/22.

### 2.9 Footer

| | M | D |
|---|---|---|
| Top margin | 64px | 96px |
| Border | 1px `--c-border` top | same |
| Padding | 32px gutter | 40px, max 1192 centered |
| Content | wordmark 18px; line 2: 13px muted "© 2026 Kittiphon Kamnuan"; links row: Home, RSS, Medium, ไทย / EN | wordmark left, links right on one line |
| Links | 13px sans, `--c-text-muted`, underline on hover, 16px gaps, 44px tall tap rows on M | |

### 2.10 404

- Same header/footer. Main centered, max 480px, 96px top space (64 M).
- "404" in serif 400 96px / 1 (72px M), `--c-text-muted`.
- Bilingual, both visible (language unknown): `<p lang="th">ไม่พบหน้านี้</p>` sans 600 24/1.45, then
  `<p lang="en">Page not found</p>` sans 600 20/1.3 muted.
- Two links, 16px sans: "กลับหน้าแรก" -> `/`, "Back to home" -> `/en/`. Optional: list the 3 newest titles of each language.
- `noindex`. Served with HTTP 404 by the web server (Dev to configure).

### 2.11 Wordmark and favicon (own identity)

Wordmark, pure CSS (no image, no web font beyond the sans already loaded):

```html
<a class="wordmark" href="/" aria-label="kuzop home">kuzop<span class="wordmark-dot" aria-hidden="true"></span></a>
```
```css
.wordmark { font-family: var(--font-sans); font-weight: 600; font-size: var(--fs-wordmark);
  letter-spacing: -0.03em; color: var(--c-text); text-decoration: none; line-height: 1; }
.wordmark-dot { display: inline-block; width: 0.22em; height: 0.22em; margin-left: 0.06em;
  background: var(--c-accent); border-radius: 1px; vertical-align: baseline; }
```

A lowercase "kuzop" with a terracotta square full stop. The square is the identity element (progress bar,
active TOC rule, focus ring share the accent). On the EN home the `aria-label` is "kuzop home"; on TH
"หน้าแรก kuzop".

Favicon (`/favicon.svg`, about 300 bytes; also export 32px PNG and 180px apple-touch from it):

```svg
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 32 32">
  <rect width="32" height="32" rx="7" fill="#222120"/>
  <path d="M11 7v18M11 18.5 19.5 10M14.2 15.3 21 25" fill="none" stroke="#FFFFFF"
        stroke-width="3" stroke-linecap="square"/>
  <rect x="22" y="21" width="4" height="4" fill="#F0895F"/>
</svg>
```

### 2.12 Reading progress bar

- `position: fixed; top: 0; left: 0; height: 3px; width: 100%; transform-origin: 0 50%; background: var(--c-progress); z-index: 20;`
- Tracks the article body only (0% at body start, 100% at body end), not the footer.
- `prefers-reduced-motion`: still shown (it is not decorative motion; it tracks user scroll), no transition easing.

### 2.13 Toast

Bottom center, 16px from bottom (plus `env(safe-area-inset-bottom)`), `--c-text` bg, `--c-bg` text, sans 14px,
padding 10px 16px, radius 8px, `--shadow-pop`, `role="status"`, auto-hide after 2s; max one at a time.

---

## 3. Fonts

All OFL-1.1. Self-host woff2 only (every target browser supports woff2; skip the `.woff` fallbacks fontsource
also ships). Fetch inside Docker from npm (`npm pack @fontsource/<name>@<version>` then copy
`files/*.woff2`), or from the same files on jsDelivr. Versions and sizes verified tonight against the npm
registry and jsDelivr (`HEAD` content-length).

| Role | Family | Package @ version | Files (subset-weight-style) | Size |
|---|---|---|---|---|
| Body Latin | Source Serif 4 | `@fontsource/source-serif-4@5.3.2` | `source-serif-4-latin-400-normal.woff2` | 19.6 KB |
| | | | `source-serif-4-latin-400-italic.woff2` | 19.6 KB |
| | | | `source-serif-4-latin-700-normal.woff2` | 21.2 KB |
| Body Thai | Noto Serif Thai | `@fontsource/noto-serif-thai@5.3.1` | `noto-serif-thai-thai-400-normal.woff2` | 9.6 KB |
| | | | `noto-serif-thai-thai-700-normal.woff2` | 10.3 KB |
| UI + headings (Latin + Thai) | IBM Plex Sans Thai | `@fontsource/ibm-plex-sans-thai@5.3.1` | `ibm-plex-sans-thai-latin-400-normal.woff2` | 17.3 KB |
| | | | `ibm-plex-sans-thai-latin-600-normal.woff2` | 18.5 KB |
| | | | `ibm-plex-sans-thai-thai-400-normal.woff2` | 11.5 KB |
| | | | `ibm-plex-sans-thai-thai-600-normal.woff2` | 11.5 KB |
| Code | system mono stack | none | none | 0 |

Totals: all 9 files 139 KB. Typical EN article page loads Latin serif 400/700/italic + Plex latin 400/600 +
Plex thai 400 (for the "ไทย" toggle) = about 108 KB. Typical TH article page loads all 9 files
(Latin terms appear in every Thai paragraph). Fonts are cached across pages.

`@font-face` rules: copy fontsource's per-subset blocks (they carry the correct `unicode-range`), point `src`
at our `/fonts/` path, woff2 only, `font-display: swap` for all faces. Subsets `latin-ext`, `cyrillic-ext` and
`vietnamese` are not needed (feed uses only ASCII, curly quotes, en/em dash, middle dot, which the `latin`
subset covers: U+2000-206F is in its range). If a future article uses latin-ext characters, the system
fallback renders them; add `latin-ext` then.

Preload (in `<head>`, `crossorigin` required even for same-origin fonts):
- EN pages: `source-serif-4-latin-400-normal.woff2`.
- TH pages: `noto-serif-thai-thai-400-normal.woff2` and `source-serif-4-latin-400-normal.woff2`.
- No more than 2 preloads; headings swap in quickly from the small Plex files.

Pairing rationale and the candidates evaluated:

| Candidate | Style | Verdict |
|---|---|---|
| Noto Serif Thai | Looped, modulated strokes; designed in the Noto system to harmonize with Latin serifs | Chosen for Thai body. Loops aid long-form reading; stroke contrast sits next to Source Serif 4 without looking like a different weight. 9.6 KB per weight |
| IBM Plex Sans Thai | Loopless modern sans, has matching Latin (IBM Plex Sans) in the same family | Chosen for UI and headings. One family covers both scripts in titles that mix Thai and Latin ("Claude Fable 5.2 คุ้มไหม?"), so mixed headings have one consistent rhythm |
| Noto Sans Thai | Loopless, neutral | Good, but its Latin partner (Noto Sans) is plain next to a serif body; Plex has more character. Kept as system fallback |
| Sarabun | Looped sans, government standard | Very readable, but reads as "official document"; no serif contrast with headings |
| Anuphan | Loopless, geometric, compact (7.3 KB) | Nice for UI, Latin partner not bundled; mixed headings would pair two families |
| Bai Jamjuree | Squared techno sans | Too stylized for 40-minute reads |
| Source Serif 4 (Latin) | Transitional serif with optical sizes; open successor of Source Serif Pro | Chosen for Latin body. Closest open-licensed reading feel to Medium's column without copying Medium's commercial faces (Sohne, GT Super) |

Thai italic: none of the Thai families ship italics. `font-synthesis-style: none` under `:lang(th)` keeps Thai
upright inside `<em>` while Latin words in the same `<em>` still use the real Source Serif 4 italic.

Not checked: rendering on Windows (ClearType) and iOS Safari; fallback-metric matching (`size-adjust`,
`ascent-override`) to reduce layout shift on swap. Recommend measuring CLS after the first build and adding
fallback `@font-face` overrides in P2 if CLS > 0.05.

---

## 4. Reader features (prioritized)

Rules: static site, no framework. All feature JS ships as one `reader.js` (`defer`, module-free, ES2020),
target <= 6 KB gzip for P1 + P2 combined, plus a 0.4 KB inline `<head>` script for theme (prevents a flash).
Everything degrades to a working page with JS off. Respect `prefers-reduced-motion` (no smooth scroll).
Labels are bilingual from a small dictionary keyed by `<html lang>`.

| # | Feature | Pri | JS | Budget (min+gzip) |
|---|---|---|---|---|
| F1 | Estimated reading time | P1 | no (build) | 0 |
| F2 | Table of contents + scrollspy | P1 | progressive | 0.9 KB |
| F3 | Reading progress bar | P1 | no (CSS), tiny JS fallback | 0.3 KB fallback |
| F4 | Dark mode (auto + toggle) | P1 | yes | 0.4 KB inline + 0.2 KB |
| F5 | Code block copy button | P1 | yes | 0.5 KB |
| F6 | Image zoom / lightbox | P1 | yes | 0.8 KB |
| F7 | Language twin switch + copy link | P1 | link: no; copy: yes | 0.2 KB |
| F8 | Continue reading where you left off | P2 | yes | 0.8 KB |
| F9 | Font size control | P2 | yes | 0.4 KB |
| F10 | Highlight-to-share (text fragment link) | P2 | yes | 0.9 KB |
| F11 | Related stories, tags, prev/next | P2 (prev/next P1) | no (build) | 0 |
| F12 | Keyboard navigation | P2 | yes | 0.6 KB |
| F13 | Hide-on-scroll sticky header | P2 | yes | 0.3 KB |
| F14 | Print stylesheet | P2 | no | 0.5 KB CSS |

### F1 Estimated reading time (P1, build time, 0 JS)
- EN: words / 265 WPM + image time (12s first image, 11s second, minus 1s each, floor 3s), round up to whole
  minutes, minimum 1. Same as Medium's published rule.
- TH: count words with `Intl.Segmenter("th", { granularity: "word" })` in Node (full ICU is default in Node
  official images), counting segments where `isWordLike`; Latin words in Thai text are counted by the same
  segmenter. Use 265 WPM + image time. Calibrate: for each twin pair, TH minutes should be within +/-25% of EN;
  if consistently off, tune the TH rate (expected range 200-300 segmented words per minute). Do not use
  "characters / N", Thai character counts vary with spelling of vowels and tone marks.
- Expected EN example: crypto article 4569 words, 7 images -> 17.2 + 1.05 = 18.3 -> "18 min read" (Medium rounds; use `Math.round`, min 1).
- Shown in byline meta and card meta.

### F2 TOC + scrollspy (P1)
- Build: list of `h3` with ids (2.5.3) rendered as `<nav aria-label="Contents|สารบัญ">` in both presentations (2.7). Works with JS off (plain anchors).
- JS: one `IntersectionObserver` on all `h3` with `rootMargin: "0px 0px -70% 0px"`; the last heading above that line is current; set `aria-current="location"` on its TOC link. With 30-45 headings this is cheap.
- On click in the disclosure: close `details`, let the browser jump (no smooth scroll if reduced motion), update `history.replaceState` hash.
- Edge: first screen before any `h3` -> no item active.

### F3 Reading progress bar (P1)
- CSS-only where supported:
  `@supports (animation-timeline: view()) { .progress { animation: grow linear both; animation-timeline: view(block); animation-range: entry 100% exit 0%; } }`
  with the timeline bound to the article body via `view-timeline` on `.prose` and `timeline-scope` on `body`
  (simplest robust alternative: `animation-timeline: scroll(root)` for whole-page progress).
  `@keyframes grow { from { transform: scaleX(0) } to { transform: scaleX(1) } }`
- Fallback (Firefox, older Safari): 0.3 KB JS, passive scroll listener + `requestAnimationFrame`, sets `transform: scaleX()`.
- `aria-hidden="true"` (decorative; progress is also conveyed by the scrollbar).

### F4 Dark mode (P1)
- Default: follow `prefers-color-scheme` (tokens 1). Toggle cycles auto -> light -> dark; store in `localStorage["kz-theme"]` (wrapped in try/catch; works without storage).
- Inline head script (before CSS paint) sets `document.documentElement.dataset.theme` if a stored value exists. Under 400 bytes.
- `<meta name="color-scheme" content="light dark">` and two `<meta name="theme-color">` with media queries (#FFFFFF / #141312).
- Transition: none on theme change (avoids flashing all elements); instant swap.

### F5 Code copy (P1)
- Button is server-rendered in the code toolbar strip with the `hidden` attribute; JS un-hides it (no dead button without JS, no layout shift).
- Copies `pre.innerText` (keeps `<br>` as newlines and leading spaces). `navigator.clipboard.writeText`, fallback to selecting the text.
- Label "Copy" / "คัดลอก" -> "Copied" / "คัดลอกแล้ว" for 2s; `aria-live="polite"` on the button label.

### F6 Image zoom / lightbox (P1)
- JS wraps each body `img` in a `<button class="zoom" aria-label="Enlarge image|ขยายภาพ">`.
- Click opens one shared native `<dialog>` (`showModal()`), backdrop `--c-overlay`, image at natural size up
  to `min(100vw - 32px, 1024px)` wide and `100vh - 32px` high, centered, `object-fit: contain`; figcaption
  shown below in 14px light text if present.
- Close: Esc (native), click anywhere, close button top-right 44x44 ("Close" / "ปิด"). Focus returns to the trigger (native dialog behavior).
- No pinch-zoom library: on mobile the dialog image can be pinch-zoomed by the browser (do not set `user-scalable=no` anywhere).
- Without JS: images are plain; nothing breaks.

### F7 Language twin + copy link (P1)
- Twin URL known at build time; rendered in header toggle, action bar and end card. `<link rel="alternate" hreflang="th|en|x-default">` in head.
- Copy link copies the canonical kuzop URL (without hash); toast "Link copied" / "คัดลอกลิงก์แล้ว".

### F8 Continue reading (P2)
- Save `{slug: {p: scrollPercentOfBody, h: currentHeadingId, t: timestamp}}` in `localStorage["kz-progress"]`, throttled to once per 2s and on `pagehide`. Keep at most 30 entries (drop oldest). Do not save when p < 5% or > 95% (95%+ = mark finished).
- On return (p between 5% and 95%), show a non-blocking bar fixed at the bottom (toast position, 2.13; never inserted inline, to avoid layout shift): "Continue from '{heading text}'?" / "อ่านต่อจาก '{heading text}'?" with buttons "Continue" / "อ่านต่อ" and a close icon. Never auto-jump.
- Home cards: a 2px accent line at the card bottom showing p, and "Finished" / "อ่านจบแล้ว" in meta when done.

### F9 Font size control (P2)
- "Aa" button opens a small popover (radius 8px, `--shadow-pop`) with 3 options: S / M / L. Sets
  `--fs-body` to 17/18/20 px on M and 18/20/22 px on D via `data-size` on `<html>`; line-heights are
  unitless so Thai stays at 1.8. Persist in `localStorage["kz-size"]`. Applies to `.prose` only.

### F10 Highlight to share (P2)
- When the user selects 3-300 characters inside `.prose`, show a floating pill 8px above the selection
  (`--c-text` bg, `--c-bg` text, sans 13px): "Copy link to quote" / "คัดลอกลิงก์ข้อความนี้".
- Builds a Text Fragment URL `{canonical}#:~:text={encodeURIComponent(start)},{encodeURIComponent(end)}`
  (prefix/suffix 4-6 words; for Thai use 8-12 characters of start and end since there are no spaces).
- Hidden on touch devices where the native selection menu already offers share (detect `pointer: coarse`).

### F11 Related, tags, prev/next (prev/next P1, rest P2)
- Prev/next by date within the same language (P1).
- Tags from feed `<category>` (lowercase slugs such as `post-quantum-cryptography`); two articles have no categories, so tags are optional. Display as pills at article end: sans 13px, `--c-surface` bg, radius pill, padding 4px 12px. Tag pages `/tag/<slug>/` and `/en/tag/<slug>/` (P2).
- Related: top 3 by shared tags, ties by recency, excluding self; fall back to newest.

### F12 Keyboard navigation (P2)
- `j` / `k`: next / previous `h3` (focus heading with `tabindex=-1`, update hash). `t`: open TOC disclosure or focus the rail. `l`: switch to twin language. `d`: cycle theme. `?`: small help dialog listing keys.
- Ignore when focus is in an input/textarea or when any modifier key is held. Single-letter shortcuts can collide with screen-reader or voice-control commands (WCAG 2.1.4), so the help dialog offers "Disable shortcuts" / "ปิดคีย์ลัด", stored in localStorage.

### F13 Hide-on-scroll header (P2)
- Header `position: sticky; top: 0`, hides (`translateY(-100%)`, 200ms) after 64px of downward scroll, reappears on any upward scroll of 8px+. Never hides while focus is inside it. Reduced motion: no transition.
- When enabled, `h3 { scroll-margin-top: 80px }`.

### F14 Print (P2, CSS only)
- Hide header, action bar, TOC, toast, progress, footer links. Body serif 11pt / 1.5 (TH 1.7), black on white, show link URLs after external links in body (`a[href^="http"]::after { content: " (" attr(href) ")" }`) except in References lists where the domain is already in the text.

Out of scope for now (P3 ideas): client-side search with a prebuilt JSON index; "series" grouping (needs PO metadata); listen/TTS; newsletter.

---

## 5. What we deliberately do not copy from Medium

- No Medium logo, wordmark, "M" mark, Medium green, Sohne or GT Super, and no layout that could be mistaken for a medium.com page. The site is "kuzop" with its own wordmark (2.11). Medium is mentioned only in plain text in the "Originally published on Medium" notice.
- No paywall, member-only star, metered "stories left" banner, sign-in or sign-up modals, "Get the app" bars.
- No claps, responses, bookmark-to-list, highlights counter, follower counts, "Follow" button or follow nags.
- No "More from Medium" or algorithmic recommendations from outside this site.
- No sticky bottom bars covering text on mobile.
- No third-party trackers or embeds by default; images are local (D2).
- No dark patterns on the Medium link: it is a normal link, not a pop-up.
- No avatar-heavy social proof; the byline is name, date, read time.

---

## 6. UI strings (proposals; PO may change)

| Key | EN | TH |
|---|---|---|
| skip | Skip to content | ข้ามไปยังเนื้อหา |
| lang.th / lang.en | ไทย / EN | ไทย / EN |
| twin (written in the TARGET language: a TH page shows "Read in English", an EN page shows "อ่านฉบับภาษาไทย") | Read in English | อ่านฉบับภาษาไทย |
| twin.card (target language, same rule) | Also available in English | มีฉบับภาษาไทยด้วย |
| notice | Originally published on Medium | เผยแพร่ครั้งแรกบน Medium |
| readtime | {n} min read | อ่าน {n} นาที |
| date format | Dec 9, 2026 (`en-US`, Asia/Bangkok) | 9 ธ.ค. 2026 (`th-TH-u-ca-gregory`, Asia/Bangkok) |
| toc | Contents | สารบัญ |
| copy / copied | Copy / Copied | คัดลอก / คัดลอกแล้ว |
| copylink / done | Copy link / Link copied | คัดลอกลิงก์ / คัดลอกลิงก์แล้ว |
| zoom / close | Enlarge image / Close | ขยายภาพ / ปิด |
| theme | Switch theme | สลับธีม |
| prev / next | Previous / Next | ก่อนหน้า / ถัดไป |
| continue | Continue from "{h}"? / Continue | อ่านต่อจาก "{h}"? / อ่านต่อ |
| finished | Finished | อ่านจบแล้ว |
| 404 | Page not found / Back to home | ไม่พบหน้านี้ / กลับหน้าแรก |
| older | Older stories on Medium | บทความก่อนหน้านี้บน Medium |

Date note: the Thai Exchange article body uses Buddhist-era years (2569) in its own text; UI dates use the
Gregorian year for both languages so twins match. PO may switch TH UI dates to `th-TH` (Buddhist calendar).

---

## 7. Open questions for PM / PO

1. Primary tag per article for the breadcrumb (12) and Thai display names for tags.
2. Crypto EN article: use the body `h3` (full title) as H1 instead of the truncated feed `<title>`? (Design recommends yes.)
3. Author avatar: download the feed channel image (PO's Medium avatar) or use the "KK" initials disc?
4. TH UI dates: Gregorian (2026) or Buddhist era (2569)?
5. Bio text for the home intro (D6 placeholder until supplied).

## 9. Images: responsive variants (Zola `resize_image`)

All feed images are 1024px wide PNG (screenshots and diagrams with text). Never upscale: no variant wider than
the source. Zola generates variants at build time; keep the original PNG as the `<img src>` fallback.

| Use | Display size | srcset widths | `sizes` | Crop |
|---|---|---|---|---|
| Body figure | M: 100vw (bleed, up to 414px; 2x/3x DPR = 828-1242) / D: 680px (2x = 1360) | 480, 720, 1024 | `(min-width: 728px) 680px, 100vw` | none (`fit_width`) |
| Hero (first figure) | same as body figure | 480, 720, 1024 | same | none |
| Card thumbnail | 80x54 / 112x75 / 160x107 | 160, 320 (3:2 crop) | `(min-width: 1080px) 160px, (min-width: 552px) 112px, 80px` | `fill` 3:2, center |
| Twin / prev-next cards | no image in P1 | | | |
| OG image | 1200x630, generated (section 11) | single file | n/a | |

If a future source is wider than 1024, add 1400 (and use the larger widths only up to the source width).

Format:
- `<picture>`: `<source type="image/avif">` only if the pinned Zola version supports AVIF output, then
  `<source type="image/webp">`, then `<img src="original.png">`.
- Text-heavy screenshots: WebP quality 85 (lossy at lower quality blurs small UI text). The importer/build
  should compare lossless WebP vs lossy q85 on a sample and keep whichever is smaller for this content;
  record the choice in config. AVIF quality about 60 (AVIF q scale differs) if used.
- Every `<img>` carries `width` and `height` of the original (1024 x H) so the browser reserves the box
  (aspect ratio) before load: zero layout shift. Thumbnails carry their rendered 3:2 size.
- Hero: `loading="eager" fetchpriority="high" decoding="async"`. It is the likely LCP element on mobile
  (full-bleed under the header); the title is the likely LCP on desktop. Do not lazy-load the hero.
- Everything else: `loading="lazy" decoding="async"`.
- `alt` stays exactly as source (`alt=""`, decision D5).

## 10. Core Web Vitals and font loading

Targets (field, 75th percentile, mobile): LCP < 2.0s, CLS < 0.05, INP < 100ms. Lab check with Lighthouse
mobile profile on each template (home, article TH, article EN, tag, search, 404).

Render path:
- One stylesheet, linked in `<head>`, target <= 14 KB gzip (fits the first round trip). Zola may inline it
  instead; either is fine, but do not split into many files.
- No render-blocking external JS. Only inline script allowed in `<head>` is the theme script (F4, <= 400 B).
  `reader.js` is `defer`. Pagefind JS loads only when search opens (13).
- No third-party origins on article pages (fonts, images, scripts all same-origin).

Layout-shift rules (each was checked against the components above):
- Images: `width`/`height` attributes (9). Thumbnails fixed box.
- Fonts: fallback metric overrides below, so the swap from fallback to web font does not reflow lines.
- JS-revealed UI never changes layout: code copy button sits in a fixed-height server-rendered strip; toast, continue-reading bar, highlight pill, lightbox.
  The image zoom wrapper is a `display: block` button with no padding or border (same box as the image).
- TOC disclosure, breadcrumb, notice and action bar are server-rendered, never injected.
- Reserve the header height (56px) in CSS; theme toggle icon swap must not change button width.

### 10.1 Font budget and subsetting

First-view font bytes, woff2, from section 3 (files are only downloaded when text on the page uses them):
- TH article: up to 9 files = 139 KB (<= 150 KB budget). EN article: about 108 KB.
- The italic (19.6 KB) is only fetched on pages with `<em>` in Latin text; most first views will not need it
  above the fold.

Unicode ranges (use fontsource's ranges as-is):
- Latin subset: `U+0000-00FF, U+0131, U+0152-0153, U+02BB-02BC, U+02C6, U+02DA, U+02DC, U+0304, U+0308, U+0329, U+2000-206F, U+20AC, U+2122, U+2191, U+2193, U+2212, U+2215, U+FEFF, U+FFFD`
- Thai subset: `U+02D7, U+0303, U+0331, U+0E01-0E5B, U+200C-200D, U+25CC`
  (copy the exact strings from the package CSS of the pinned version; above is from 5.3.x tonight).

Optional P2 tightening (only if the budget is ever exceeded): subset the Latin files further with
`pyftsubset` (fontTools) inside an official `python` Docker image to ASCII + Latin-1 + General Punctuation +
U+20AC, `--flavor=woff2 --layout-features='kern,liga,calt,ccmp,locl,mark,mkmk'`. Keep `mark`/`mkmk`/`ccmp`
on Thai files if ever re-subset: Thai tone marks and vowels depend on them.

### 10.2 Fallback metric overrides (computed tonight)

Formula (same as next/font and fontaine): `size-adjust = (webAvgWidth / webUPM) / (fallbackAvgWidth / fallbackUPM)`,
`ascent-override = webAscent / webUPM / size-adjust`, `descent-override = |webDescent| / webUPM / size-adjust`.
Metrics source: `@capsizecss/metrics@4.5.0` (per-subset `xWidthAvg`, so Thai fallbacks are matched on Thai
glyph widths and Latin fallbacks on Latin widths). Thonburi (Apple) and Leelawadee UI (Windows) metrics
are not in that collection; Tahoma (has Thai, ships with Windows and macOS) and Noto Sans Thai (Android,
Linux) are used instead.

Because body and headings use explicit line-heights, `size-adjust` is what prevents reflow; the
ascent/descent overrides matter only for elements with `line-height: normal` (buttons, inputs). Include both.

```css
/* Fallback faces: local() fonts with metrics bent to match the web fonts.
   Each has the same unicode-range as the web face it stands in for. */
@font-face { font-family: "Source Serif 4 Fallback"; src: local("Georgia");
  size-adjust: 107.45%; ascent-override: 96.42%; descent-override: 31.18%; line-gap-override: 0%;
  unicode-range: U+0000-00FF, U+0131, U+0152-0153, U+02BB-02BC, U+02C6, U+02DA, U+02DC, U+0304, U+0308, U+0329, U+2000-206F, U+20AC, U+2122, U+2191, U+2193, U+2212, U+2215, U+FEFF, U+FFFD; }
@font-face { font-family: "Source Serif 4 Fallback TNR"; src: local("Times New Roman");
  size-adjust: 117.91%; ascent-override: 87.87%; descent-override: 28.41%; line-gap-override: 0%;
  unicode-range: U+0000-00FF, U+0131, U+0152-0153, U+02BB-02BC, U+02C6, U+02DA, U+02DC, U+0304, U+0308, U+0329, U+2000-206F, U+20AC, U+2122, U+2191, U+2193, U+2212, U+2215, U+FEFF, U+FFFD; }

@font-face { font-family: "Noto Serif Thai Fallback"; src: local("Tahoma");
  size-adjust: 102.04%; ascent-override: 104.27%; descent-override: 52.33%; line-gap-override: 0%;
  unicode-range: U+02D7, U+0303, U+0331, U+0E01-0E5B, U+200C-200D, U+25CC; }
@font-face { font-family: "Noto Serif Thai Fallback NS"; src: local("Noto Sans Thai"), local("NotoSansThai-Regular");
  size-adjust: 106.34%; ascent-override: 100.05%; descent-override: 50.21%; line-gap-override: 0%;
  unicode-range: U+02D7, U+0303, U+0331, U+0E01-0E5B, U+200C-200D, U+25CC; }

@font-face { font-family: "Plex Sans Thai Fallback"; src: local("Arial");
  size-adjust: 101.17%; ascent-override: 110.31%; descent-override: 52.78%; line-gap-override: 0%;
  unicode-range: U+0000-00FF, U+0131, U+0152-0153, U+02BB-02BC, U+02C6, U+02DA, U+02DC, U+0304, U+0308, U+0329, U+2000-206F, U+20AC, U+2122, U+2191, U+2193, U+2212, U+2215, U+FEFF, U+FFFD; }
@font-face { font-family: "Plex Sans Thai Fallback"; src: local("Tahoma");
  size-adjust: 100.43%; ascent-override: 111.12%; descent-override: 53.17%; line-gap-override: 0%;
  unicode-range: U+02D7, U+0303, U+0331, U+0E01-0E5B, U+200C-200D, U+25CC; }
@font-face { font-family: "Plex Sans Thai Fallback NS"; src: local("Noto Sans Thai"), local("NotoSansThai-Regular");
  size-adjust: 104.66%; ascent-override: 106.63%; descent-override: 51.02%; line-gap-override: 0%;
  unicode-range: U+02D7, U+0303, U+0331, U+0E01-0E5B, U+200C-200D, U+25CC; }
```

Updated stacks (replace the three stacks in section 1 with these):

```css
--font-serif: "Source Serif 4", "Noto Serif Thai", "Source Serif 4 Fallback", "Source Serif 4 Fallback TNR",
              "Noto Serif Thai Fallback", "Noto Serif Thai Fallback NS", Georgia, serif;
--font-sans:  "IBM Plex Sans Thai", "Plex Sans Thai Fallback", "Plex Sans Thai Fallback NS",
              system-ui, -apple-system, "Segoe UI", Roboto, sans-serif;
--font-mono:  ui-monospace, "SFMono-Regular", "SF Mono", Menlo, Consolas, "Liberation Mono",
              "IBM Plex Sans Thai", monospace;
```

Alternative Segoe UI values for the sans Latin fallback (if Windows CLS measures worse with Arial):
`size-adjust: 101.72%; ascent-override: 109.71%; descent-override: 52.50%`.
Not verified: actual CLS impact on real devices; measure after the first build (Lighthouse + WebPageTest on a
Windows and an Android profile) and adjust.

## 11. Open Graph image (1200x630, generated per article and per language)

Zola cannot rasterize templates. Recommended pipeline (Dev decides): build step renders an SVG template per
article with `resvg` (Rust CLI, renders text with fonts loaded from a directory) to PNG. `resvg` does not
wrap text, so line breaks must be computed before rendering: Thai with `Intl.Segmenter("th", {granularity:
"word"})` (or the Rust `icu_segmenter` crate), Latin by spaces, measured with the font's advance widths, or
approximated by character budget per line and verified visually.

Fonts for the OG renderer: static TTF from the Google Fonts repo (OFL), `github.com/google/fonts`:
`ofl/ibmplexsansthai/IBMPlexSansThai-SemiBold.ttf`, `ofl/ibmplexsansthai/IBMPlexSansThai-Regular.ttf`
(both scripts in one family). woff2 is not accepted by resvg's font loader.

Layout (pixels, 1200x630 canvas):

| Element | Spec |
|---|---|
| Background | `#FFFFFF`; 12px accent band `#B4441C` along the left edge (x 0-12) |
| Safe area | 80px left/right, 64px top/bottom. Keep all text inside x 80-1120, y 64-566 (survives 1.91:1 and center crops; square crops will cut the right side only, wordmark and title start stay visible) |
| Wordmark | top-left at (80, 64): "kuzop" IBM Plex Sans Thai SemiBold 40px, `#222120`, letter-spacing -1.2px, followed by a 9x9 accent square on the baseline |
| Title | from y 168, IBM Plex Sans Thai SemiBold, `#222120`. EN 64px / line 76px, max 4 lines; TH 60px / line 86px (1.45), max 3 lines. If it does not fit, step down to 54px (EN) / 50px (TH) once; if still too long, truncate at a word boundary with an ellipsis (Thai: segmenter boundary) |
| Byline | bottom-left, baseline at y 566: avatar circle 56px (or "KK" disc `#F6F5F2` with SemiBold 22px), 16px gap, author name Regular 28px `#222120`, then " · " and date Regular 28px `#6B6863` |
| Site URL | bottom-right, right-aligned at x 1120, baseline y 566: "kuzop.com" Regular 28px `#6B6863` |
| Hero image | none in P1 (screenshots are unreadable at OG size and make text placement fragile) |
| Language | TH article OG uses the TH title and TH date format; EN uses EN |

Output: `/og/<lang>/<slug>.png`, about 40-80 KB (PNG, flat colors). Meta tags per article:
`og:title`, `og:description` (= deck), `og:image` (absolute URL), `og:image:width` 1200, `og:image:height` 630,
`og:image:alt` (= title), `og:type` article, `og:locale` th_TH / en_US with `og:locale:alternate`,
`article:published_time`, `article:tag` per tag, `twitter:card` summary_large_image.
Home and tag pages use one static site OG image built from the same template with the title
"Kittiphon Kamnuan" and the site tagline.

## 12. Breadcrumb (matches BreadcrumbList structured data)

Path: Home > Tag > Article. Primary tag per article: from a config map (PO/PM decide); fallback = first
category in alphabetical order (deterministic, identical for both twins). Two current articles have no
categories: their path is Home > Article.

Visual:

| | M | D |
|---|---|---|
| Position | above the title, inside the article header; 24px above title (replaces the 32/48px top space: space above breadcrumb is 24px M / 40px D) | same |
| Type | sans 400 13px / 20px (TH 1.6), `--c-text-muted` | same |
| Items | `หน้าแรก` / `Home` link -> tag link (display name) -> current article | same |
| Separator | "›" (U+203A), `aria-hidden="true"`, 8px margin each side, `--c-control` | same |
| Current item | visually hidden (`.sr-only`), because the H1 directly below shows it; still in the DOM so the visible trail and the markup describe the same path | shown, single line, `max-width: 32ch; overflow: hidden; text-overflow: ellipsis; white-space: nowrap`, `aria-current="page"`, not a link |
| Links | no underline; underline on hover/focus; tap height 32px on M via padding | |

Markup:

```html
<nav aria-label="Breadcrumb|เส้นทาง" class="breadcrumb">
  <ol>
    <li><a href="/">หน้าแรก</a></li>
    <li><a href="/tag/cybersecurity/">Cybersecurity</a></li>
    <li aria-current="page"><span>AI เจอจุดอ่อนในการเข้ารหัส...</span></li>
  </ol>
</nav>
```

JSON-LD (one per article page, names and URLs identical to the visible trail; last item without `item` is
allowed but include it for clarity):

```json
{
  "@context": "https://schema.org",
  "@type": "BreadcrumbList",
  "itemListElement": [
    { "@type": "ListItem", "position": 1, "name": "หน้าแรก", "item": "https://kuzop.com/" },
    { "@type": "ListItem", "position": 2, "name": "Cybersecurity", "item": "https://kuzop.com/tag/cybersecurity/" },
    { "@type": "ListItem", "position": 3, "name": "<full article title>", "item": "https://kuzop.com/<slug>/" }
  ]
}
```

Tag display names: EN from slug in Title Case with a small override map (e.g. `microsoft-365` ->
"Microsoft 365", `ai-policy` -> "AI Policy", `anthropics` stays as given). TH display names need a PO-approved
map; until then TH pages show the EN display name (acceptable, these are technical terms).
Also emit `BlogPosting` JSON-LD (headline, description = deck, image = OG image, datePublished, author,
inLanguage, `isBasedOn` / `sameAs` = Medium URL) and `hreflang` alternates; outside the visual scope of this spec.

## 13. Search (Pagefind)

Facts (Pagefind docs, https://pagefind.app/docs/multilingual/): Pagefind reads `<html lang>` and builds a
separate index per language; in the browser it loads the index matching the page's `lang`. Thai is segmented
(no stemming) and requires the extended build, which is the default `npx pagefind` binary; in a Rust-only
Docker build use the `pagefind_extended` release binary. Pagefind 1.5.0 introduced a Component UI that replaces
the old Default UI (`pagefind-ui.js`).

Indexing scope:
- Article pages: `data-pagefind-body` on the element wrapping H1 + deck + `.prose`. Everything else on the page
  (header, breadcrumb, TOC, action bar, notice, end cards, footer) is outside it, so it is not indexed.
- Pages without `data-pagefind-body` (home, tag, search, 404) are then excluded automatically.
- `data-pagefind-meta`: `title` (H1), `image` (320px thumbnail URL), `image_alt` empty, `date` (ISO).
- `data-pagefind-filter="tag"` on each tag value (hidden element inside the body wrapper).
- `data-pagefind-sort="date"` on the `<time>`.
- Headings have ids (2.5.3), so Pagefind sub-results deep-link to sections (`#s12`).
- Disable Zola's built-in search index (`build_search_index = false`).

UI: one component in two placements, built on the Pagefind JS API (`pagefind.js`, `search()` and
`debouncedSearch()`) with our own markup, so typography, Thai labels and tokens match the site. The 1.5
Component UI is acceptable only if it can be fully restyled with our tokens; Dev's call.

Placement A, modal (all pages):
- Open: header search button, `Ctrl K` / `⌘K`, or `/` (when focus is not in a text field). Native `<dialog>`.
- Pagefind JS and index are loaded on first open only (dynamic `import("/pagefind/pagefind.js")`); call
  `pagefind.preload()` on pointer hover / focus of the search button to hide latency.
- D: dialog `width: min(640px, 100vw - 32px)`, top 12vh, radius 8px, `--c-bg`, `--shadow-pop`, max-height 70vh
  with the result list scrolling. Backdrop `rgb(0 0 0 / 0.4)` light, `rgb(0 0 0 / 0.6)` dark.
- M: full screen (`width: 100vw; height: 100dvh; border-radius: 0`), input pinned at top.
- Input row: 56px tall, search icon 20px at left 16px, input sans 18px (prevents iOS zoom: must be >= 16px),
  no border, bottom border 1px `--c-border`; placeholder "ค้นหาบทความ" / "Search stories"; close button
  "Esc" chip on D, "ปิด" / "Close" text button on M.
- Results: debounce 150ms, start at 2 characters (Thai words are often 2 characters). Up to 8 results, then
  "Show more" / "แสดงเพิ่ม". Each result (padding 12px 16px, hover/active bg `--c-surface`):
  title sans 600 16/22 (TH 1.45) `--c-text`; meta 13px muted (date · tag); excerpt serif 15/1.6 (TH 1.8)
  `--c-text-muted`, 2-line clamp, matches in `<mark>` (bg `--c-selection`, color inherit, no padding);
  up to 2 sub-results (section headings) indented 16px, 14px sans, with "#" glyph, linking to the anchor.
- Keyboard: Up/Down moves the active result (`aria-activedescendant` on the input, listbox semantics), Enter
  opens, Esc closes and returns focus to the trigger.
- States: empty input shows 3 newest stories of the current language as suggestions. No results:
  "ไม่พบผลลัพธ์สำหรับ “{q}”" / "No results for “{q}”" plus a link "ค้นในฉบับภาษาอังกฤษ" / "Search the Thai edition"
  pointing to the other language's search page with the same `q`. Error/offline: "ค้นหาไม่ได้ในขณะนี้" /
  "Search is unavailable right now".
- Language: searches the current page's language index only (Pagefind default). Cross-language via the link above.
- Live region: result count announced politely ("พบ 4 บทความ" / "4 stories found").

Placement B, page `/search/` and `/en/search/` (shareable, used by the no-results cross-language link and as
the `SearchAction` target in `WebSite` JSON-LD: `https://kuzop.com/search/?q={search_term_string}`):
- Same component rendered inline under a page H1 "ค้นหา" / "Search", input autofocused, reads and writes `?q=`
  via `history.replaceState`.
- Without JS: the page shows the input inside a GET form and a notice "ต้องเปิด JavaScript เพื่อค้นหา" /
  "Search needs JavaScript", plus the full article list as a fallback.
- `noindex` on search pages.

Budget: our search glue <= 2 KB gzip, loaded on demand (not part of `reader.js`). Pagefind's own JS, WASM and
index chunks load on first search; they are not on the first-view critical path.

New UI strings: search, placeholder, no results, cross-language link, unavailable, results count, show more,
breadcrumb Home (`หน้าแรก` / `Home`), breadcrumb nav label (`เส้นทาง` / `Breadcrumb`).

## 14. Verification status

Verified tonight:
- Feed inventory numbers (section 0) by parsing the snapshot XML.
- Font package versions and licenses via npm registry; woff2 sizes via jsDelivr content-length.
- Contrast ratios via a script implementing the WCAG 2.x formula.
- Font fallback overrides computed from `@capsizecss/metrics@4.5.0` values (not measured on devices).
- Pagefind multilingual / Thai segmentation behavior from its docs (not run tonight).
- Wireframe rendered with Chromium from the official `mcr.microsoft.com/playwright:v1.61.1-noble` image (offline,
  host Noto Thai fonts mounted read-only) at 375px and 1280px, light and dark: no horizontal overflow at 375px
  (scrollWidth 360 = viewport minus scrollbar), Thai stacked marks do not collide at the Thai line-heights,
  mixed Thai + Latin italic in blockquote renders Latin italic / Thai upright. That render led to one change:
  the code copy button moved from an overlay to a toolbar strip (2.5.1).
- Not verified in the render: sticky TOC rail while scrolling (capture method used a tall iframe), scrollspy,
  progress bar animation.

Not verified:
- Medium's current live CSS values (blocked); table in section 0 is reference-grade only.
- Rendering with the real web fonts (wireframe uses locally installed Noto Serif Thai / system fonts, no Source Serif 4 or Plex).
- iOS Safari, Windows, Firefox rendering; screen-reader behavior; scroll-driven animation support matrix at build time.
- JS byte budgets are estimates for hand-written vanilla code, not measured.

---

## R3 (2026-12-21): OG image, feed look, article tools, print

Scope: extends sections 1-14; nothing here restyles existing components. Home is out of scope (Dev-B).
All values use existing tokens from `assets/site.css`; no new color tokens are introduced.

Tokens used in R3: `--c-bg`, `--c-surface`, `--c-text`, `--c-text-muted`, `--c-border`, `--c-control`,
`--c-accent`, `--c-focus`, `--c-link-line`, `--c-selection`, `--c-backdrop`, `--shadow-pop`, `--ease`,
`--font-serif`, `--font-sans`, `--font-mono`, `--fs-body`, `--lh-body`, `--lh-ui`, `--lh-meta`, `--measure`, `--gutter`.
New (layout only, not color): `--fs-body-step` (R3.3.3).
Existing classes reused: `.actions`, `.icon-btn`, `.toast`, `.btn`, `.btn-ghost`, `.kbd`, `.code`, `.code-bar`,
`.nl`, `.comments`, `.clap`, `.box`, `.prevnext`, `.lightbox`/`.sdlg` (dialog pattern).

### R3.1 Open Graph image (supersedes section 11 layout details)

Files: `design/og-template.svg` (template), `design/og-examples/og-th-longest.{svg,png}`,
`design/og-examples/og-en-longest.{svg,png}` (worst cases; PNGs rendered by Chromium 149 from the SVGs).

Default variant: typographic only (no cover). Reasons, from the content: 4 posts have no cover; most covers
are screenshots or diagrams whose text is illegible at feed-card size (shown at about 500x260 in X/LINE/Facebook);
a cover behind or beside the title cuts the title width from 1040px to about 640px, which forces truncation
on most Thai titles; one fixed palette guarantees AA contrast without per-image checks. Cover variant
(not default, per-article opt-in `extra.og_cover = true`): cover `fill`-cropped to 400x630 on the right
(x 800-1200), title width 680px, same type scale.

Canvas 1200x630, light only. Safe area x 80-1120, y 64-566.

| Element | Spec | Contrast |
|---|---|---|
| Background | `#FFFFFF` | |
| Accent band | rect x 0, w 12, full height, `#B4441C` (decorative) | n/a |
| Wordmark | "kuzop", Plex Sans Thai 600, 40px, letter-spacing -1.2px, `#222120`, x 80, baseline 104; square 9x9 rx 1 `#B4441C` at x 190, y 95 | 16.07:1 |
| Title | Plex Sans Thai 600, `#222120`, x 80, max width 1040, max 3 lines, top-aligned: baseline(i) = 160 + size + i * lh | 16.07:1 |
| Title sizes (step-down) | TH: 60, 54, 48px, lh = 1.4 x size. EN: 64, 56, 50px, lh = 1.18 x size. Use the largest size that fits in 3 lines | |
| Truncation | only at the smallest size: drop whole words from line 3 until `line3 + "…"` (U+2026) fits; strip trailing space/punctuation before the ellipsis | |
| Rule | line y 478.5, x 80-1120, 1px `#E7E5E1` (decorative) | n/a |
| Avatar | circle cx 108, cy 538, r 28, fill `#F6F5F2`, 1px `#E7E5E1`; initials "KK" 600 22px centered, baseline 546 (or the author photo clipped to the circle once `author_photo` is set) | 14.7:1 |
| Author | 600 28px `#222120`, x 152, baseline 530 | 16.07:1 |
| Meta | 400 24px `#6B6863`, x 152, baseline 566: `{date} · {reading time}` in page language, same strings as the site (`4 มิ.ย. 2026 · อ่าน 8 นาที`, `Dec 9, 2026 · 19 min read`), date in Asia/Bangkok | 5.55:1 |
| Site | "kuzop.com" 400 24px `#6B6863`, right-aligned at x 1120, baseline 566 | 5.55:1 |

Line breaking (mandatory, word-based):
1. Segment with a word segmenter (`Intl.Segmenter(lang, {granularity: "word"})`, or Rust `icu_segmenter`
   WordSegmenter with the Thai dictionary). Never break by characters.
2. Merge non-word segments into the previous token (closing punctuation `: , . ! ?` and `”`), and opening
   quotes/brackets `“ ‘ ( [` into the next token. Spaces are break opportunities and are trimmed at line ends.
3. Protect a small no-break lexicon where the dictionary splits loanwords. Found tonight: `เอเจนต์`
   (Chromium ICU splits it as `เอ|เจนต์`). Keep the list in config (`extra.og_nobreak`) and extend it when a bad
   break is seen.
4. Greedy fill with real advance widths of the self-hosted fonts (measure with the same font files used to
   render). Fonts: only `static/fonts/ibm-plex-sans-thai-{latin,thai}-{400,600}-normal.woff2`. resvg/usvg do not
   read woff2: decompress to TTF at build time (fontTools `woff2.decompress`, inside an official python image) or
   render with headless Chromium, which reads woff2 directly.

Worst cases from `content/` (computed with Chromium 149 + the self-hosted woff2, results in the example files):

| Case | Chars | Result |
|---|---|---|
| TH longest: `grafana-tempo-3-0` "ผ่าสถาปัตยกรรม Grafana Tempo 3.0: ..." | 136 | 48px, 3 lines, truncated after "ลง" (dropped "3 เท่า!"); widths 924/957/1021 px |
| EN longest: crypto `headline` "AI Found Weaknesses ... Should Do Now" | 127 | 50px, 3 lines, truncated after "Do" (dropped "Now"); widths 981/1007/1017 px |
| Lexicon check: `ai-f86037e55545` (IBM Bob) | 129 | 48px, 3 lines, no truncation, "เอเจนต์" kept whole |

Output `/og/{lang}/{slug}.png` (examples are about 62-64 KB). `og:image:alt` = the full, untruncated title.

### R3.2 Feed look in a browser (atom.xml, rss.xml)

Finding (tested tonight in the Playwright image): Chrome for Testing 149 no longer runs XSLT; a feed with only
`<?xml-stylesheet type="text/xsl"?>` shows "This document cannot be formatted as intended" plus raw XML.
Firefox (Playwright build) still applies XSLT. With two processing instructions, XSL first and CSS second,
Chromium applied the CSS and Firefox applied the XSL. So ship both, in this order, in `templates/atom.xml` and
`templates/rss.xml`:

```xml
<?xml-stylesheet href="/feed.xsl" type="text/xsl"?>
<?xml-stylesheet href="/feed.css" type="text/css"?>
```
WebKit/Safari not tested.

A) XSL path (`/feed.xsl`, one stylesheet matching both `atom:feed` and `rss/channel`; output `method="html"`,
`<html lang>` from the feed's `xml:lang` / `<language>`; inline a copy of the token block, not a link to
site.css, so the stylesheet is self-contained). Layout, single column `max-width: calc(var(--measure) + 2 * var(--gutter))`:

| Block | Spec |
|---|---|
| Top bar | wordmark (same `.wordmark` rules) linking to the site home of the feed's language; 56px, 1px `--c-border` bottom |
| Explainer box | margin 32px 0; padding 20px 24px; `--c-surface` bg; radius 8px; sans 15px / `--lh-ui`. Heading 600 18px. Both languages always shown, feed language first: TH "นี่คือฟีด (RSS/Atom)" + "คัดลอก URL ด้านล่างไปวางในแอปอ่านฟีด เช่น Feedly, Inoreader หรือ NetNewsWire เพื่อรับบทความใหม่อัตโนมัติ"; EN "This is a feed (RSS/Atom)" + "Copy the URL below into your feed reader (Feedly, Inoreader, NetNewsWire...) to get new stories automatically." The EN copy uses `lang="en"`, the TH copy `lang="th"` |
| URL copy box | row: read-only input (`--font-mono` 14px, height 44px, 1px `--c-control`, radius 4px, `--c-bg`, `flex:1`, value = feed self URL) + `.btn` "คัดลอก / Copy" 44px. JS (`/js/feed.js`, under 0.5 KB, referenced from the XSL output) copies and sets the label to "คัดลอกแล้ว / Copied" for 2s. Without JS: input is selectable, button hidden |
| Entries | `<ol>` no bullets; each item padding 20px 0, 1px `--c-border` bottom; title sans 600 18px / 1.45 (TH) / 1.3 (EN) linking to the article; meta 13px `--c-text-muted` (date formatted from `updated`/`pubDate`, first 10 chars ISO is acceptable in XSL 1.0); summary serif 16px / `--lh-body`, `--c-text-muted`, 3-line clamp |
| Footer | link back "กลับไปที่ kuzop.com / Back to kuzop.com", 14px sans, 44px tap height |
| Mobile | gutters `--gutter`; copy row wraps (input full width, button below, full width) under 420px |
| Dark | `prefers-color-scheme: dark` uses the existing dark token values |

B) CSS path (`/feed.css`, plain CSS on the XML elements, no links clickable, no JS):
- `feed, channel { display:block; max-width: 680px; margin: 0 auto; padding: 24px var(--gutter); font: 16px/1.6 var(--font-sans); }`
- Explainer via `feed::before` / `channel::before` with `content:` (EN + TH strings above in one block, `white-space: pre-line`), styled like the explainer box.
- Show `feed > title`, `entry > title`, `entry > updated`, `entry > summary` (and RSS `item > title`, `pubDate`, `description`); hide `id, link, author, category, content, generator, icon, logo, rights` (`display:none`). Show the feed URL with `feed > link[rel="self"]::after { content: attr(href); }` as selectable mono text.
- Note for Dev: `content:encoded` / Atom `content` hold full HTML; always hide them in CSS mode.

### R3.3 Article tools

General: all controls are `button` elements (or links for X/Facebook/LINE), min target 40x40 (44 on mobile),
focus `outline: 2px solid var(--c-focus); outline-offset: 2px` on `:focus-visible`. Popovers and dialogs use
`--c-bg`, 1px `--c-border`, radius 8px, `--shadow-pop`. Motion: 120ms opacity/transform with `--ease`; none under
`prefers-reduced-motion: reduce` (the global rule already clamps durations). Dark mode: inherits tokens; no
per-component colors. Strings are proposals (section 6 rules apply).

#### R3.3.1 Share bar
Placement: in the existing `.actions` right group (replace the single copy-link button) and repeated at the
article end above `.nl` as a labelled row "แชร์บทความนี้ / Share this story" (13px muted label, 8px gap).
- Desktop (>= 728px): icon buttons 40x40, 4px gaps, order: Web Share (only if `navigator.share` exists; hidden
  otherwise), Copy link, X, Facebook, LINE.
- Mobile (< 728px): in `.actions` show only Web Share (if supported) else Copy link, plus a "..." overflow
  button that opens a small popover listing Copy link, X, Facebook, LINE as 44px rows (icon 20px + label
  14px sans). At the article end the full row is shown, wrapping.
- Links (plain `<a target="_blank" rel="noopener noreferrer">`, no SDKs, no third-party scripts or pixels):
  X `https://x.com/intent/post?text={title}&url={url}`; Facebook `https://www.facebook.com/sharer/sharer.php?u={url}`;
  LINE `https://social-plugins.line.me/lineit/share?url={url}`. `{url}` = canonical kuzop URL, URL-encoded.
- Icons: 20px stroke icons in `currentColor`, `--c-text-muted`, hover `--c-text`; brand marks drawn as simple
  monochrome glyphs (no brand colors). Each has `aria-label`: "แชร์ไปที่ X / Share on X" etc.
- Copy link success: existing `.toast` "คัดลอกลิงก์แล้ว / Link copied".

#### R3.3.2 Highlight-to-share popover
- Trigger: selection of 3-300 characters fully inside `.prose` (mouseup / keyup / selectionchange debounced 150ms).
  Not shown for `pointer: coarse` (native selection menu covers it) and not inside `pre`.
- Position: `position: absolute`, centered above the selection rect, 8px gap; flips below when closer than
  56px to the viewport top. Arrow 8px (rotated square, same bg).
- Look: pill, `--c-text` bg, `--c-bg` text (16.07:1 light / 14.90:1 dark), height 36px, radius 999px, padding
  0 4px, buttons 13px sans 600, 32px tall, 12px horizontal padding, 1px separator `--c-text-muted` between.
- Buttons: "คัดลอกพร้อมลิงก์ / Copy quote" copies `“{quote}”\n{canonical}#:~:text={encoded}` (text-fragment
  rules as F10); "แชร์ / Share" uses `navigator.share({ text: quote, url })` when available, else opens the
  share popover (R3.3.1).
- Dismiss: Esc, click outside, selection cleared, scroll > 40px. `role="toolbar"`, `aria-label` "แชร์ข้อความที่เลือก / Share selection";
  focus stays in the text (do not steal focus); keyboard users reach it with Tab right after the selection
  (insert it after the selection's block in DOM order).

#### R3.3.3 Font size control
- "Aa" icon button in `.actions` (before share). Opens a popover (anchored below, right-aligned, width 200px,
  padding 8px) with a 3-option segmented control: "เล็ก / S", "ปกติ / M", "ใหญ่ / L" (each 40px tall, sans 14px
  600; active segment `--c-text` bg / `--c-bg` text, like the TH|EN toggle), `role="radiogroup"`.
- Effect: `html[data-size]` sets `--fs-body-step`; `.prose { font-size: calc(var(--fs-body) + var(--fs-body-step, 0px)) }`.
  S = -2px, M = 0, L = +2px (mobile 16/18/20, desktop 18/20/22). Line-heights are unitless, Thai stays 1.8.
- Persist `localStorage["kz-size"]` (try/catch); applied by the existing inline theme script before paint
  (add 1 line) so there is no layout shift on load.

#### R3.3.4 Continue-reading chip
- Saved state per article as F8 (`localStorage["kz-progress"]`, keyed by `data-story`).
- Shown once on load when saved progress is 5-95% and the page was opened without a hash.
- Fixed chip, bottom center (toast position: `bottom: calc(16px + env(safe-area-inset-bottom))`), height 44px,
  radius 999px, `--c-text` bg, `--c-bg` text, sans 14px: "อ่านต่อจาก: {heading} / Continue: {heading}"
  (heading truncated to 32 characters at a word boundary) + close button 32px "x" icon, `aria-label` "ปิด / Dismiss".
- Click scrolls to the saved heading (instant if reduced motion), then hides. Auto-hides after 8s or on first
  user scroll of 200px. `role="status"` for the announcement; it never moves layout (fixed).
- Does not appear together with a toast: toast waits until the chip is gone.

#### R3.3.5 Keyboard shortcut help ("?")
- `?` (Shift+/) when not typing opens a native `<dialog class="kbd-help">` (pattern of `.sdlg`: width
  min(480px, 100vw - 32px), margin 12vh auto, radius 8px, `--c-backdrop` backdrop; full screen under 728px).
- Content: title "คีย์ลัด / Keyboard shortcuts" 600 18px; a two-column list (`<dl>`), keys rendered with the
  existing `.kbd` style (forced `display:inline-block` here), descriptions 14px sans:
  `/` or `Ctrl K` search; `j` / `k` next / previous section; `t` contents; `a` font size; `s` share; `l` other
  language; `d` theme; `?` this help; `Esc` close.
- Footer: checkbox "ปิดคีย์ลัดตัวอักษร / Turn off single-key shortcuts" (`localStorage["kz-keys"]="off"`,
  WCAG 2.1.4); `Ctrl K` and `Esc` always work.
- Focus goes to the dialog title on open, returns to the previously focused element on close.

### R3.4 Print stylesheet (replaces the current `@media print` block)

```css
@page { margin: 18mm 16mm 20mm; }
@media print {
  .site-header, .skip, .progress, .actions, .share, .hl-pop, .fs-pop, .resume-chip, .kbd-help, .toc, .toc-rail,
  .breadcrumb, .notice, .clap, .end-claps, .views, .nl, .comments, .box, .prevnext, .twin-card, .tags,
  .code-bar, .anchor, .toast, .lightbox, .sdlg, .yt-play, .site-footer { display: none !important; }
  html, body { background: #fff !important; color: #000 !important; }
  .art-head .title { font: 600 22pt/1.25 var(--font-sans); margin: 0; }
  .art-head .title:lang(th) { line-height: 1.4; }
  .art-head .deck-lg { font: 13pt/1.4 var(--font-sans); color: #333; }
  .art-head::after { content: "kuzop.com  " attr(data-canonical); display: block; margin-top: 6pt;
    font: 9pt/1.4 var(--font-mono); color: #333; }            /* Dev: add data-canonical="{{ page.permalink }}" on .art-head */
  .wrap, .prose { max-width: none; padding: 0; margin: 0; }
  .prose { font: 11pt/1.55 var(--font-serif); }
  .prose:lang(th) { line-height: 1.75; }
  .prose a[href^="http"]:not([href*="kuzop.com"])::after { content: " (" attr(href) ")"; font: 8.5pt var(--font-mono);
    color: #333; overflow-wrap: anywhere; }
  .prose a[href^="#"]::after, .prose a:has(img)::after { content: none; }
  h2, h3, h4 { break-after: avoid; page-break-after: avoid; }
  figure, pre, .code, blockquote, img, table { break-inside: avoid; page-break-inside: avoid; }
  pre { white-space: pre-wrap; overflow: visible; border: 0.5pt solid #999; background: #fff !important; font-size: 8.5pt; }
  img { max-width: 100% !important; margin: 0 !important; }
  .yt { width: 100%; margin: 0; background: none; color: #000; border: 0.5pt solid #999; }
  .yt::after { content: attr(href); font: 8.5pt var(--font-mono); }
  p, li { orphans: 3; widows: 3; }
}
```
Notes: `pre-wrap` in print only (screen stays `pre`), so long YAML lines are not cut off on paper. Class names
`.share, .hl-pop, .fs-pop, .resume-chip, .kbd-help` are the names Dev should use for the R3.3 components.

### R3.5 R3 verification

Verified: OG worst-case layouts computed and rendered in `mcr.microsoft.com/playwright:v1.61.1-noble`
(Chromium 149) with the repo's woff2 files (PNGs committed next to the SVGs); XSL vs CSS feed behavior in that
image's Chromium 149 and Firefox build (test files in the session scratchpad, not committed).
Not verified: resvg output (template not run through resvg); Safari/WebKit feed rendering; share URLs on
the real X/Facebook/LINE apps; the article tools (specs only, no code); print output on paper or PDF.

## 15. Home feed v2 (2026-12-21, PO request: "varied, Reddit-like, not a uniform list")

Applies to `/` and `/en/` (and their `/page/N/`). Article pages are unchanged.

Layout:
- Mobile (< 1080px): one column. Intro (name + bio, bio reserves 2 lines below 728px so the font swap cannot shift it),
  sort tabs, feed, then the sidebar boxes stacked below the feed.
- Desktop (>= 1080px): CSS grid `minmax(0,1fr) 300px`, 56px gap, max 1192px. The feed itself is a 2-column grid
  from 728px (`grid-auto-flow: row dense`); no JS layout.

Card types (`templates/components.html` `feedcard`), chosen deterministically by position, so builds are stable:

| Position (page 1) | Position (page 2+) | Type | Content |
|---|---|---|---|
| 0 | - | lead (full width) | 16:9 cover (720/1080 webp, the only `fetchpriority="high"` image), tag chip, title (26/28-34px), deck clamp 3 lines, meta |
| 1-4 | 0-3 | medium (half width from 728px) | 16:9 cover (400/720 webp, lazy), chip, title, deck clamp 2, meta |
| after 4 | - | tag clusters (full width, `--c-surface` box) | top `home_clusters` tags by count, 3 newest stories each not already shown above |
| every 4th from 5 | every 4th from 4 | wide (full width) | text left, 3:2 thumbnail right (same as the old card) |
| others | others | compact (half width from 728px) | chip, title, meta; no image |

A story without a cover always renders as compact. Meta row: date, reading time, "TH/EN" when a twin exists,
then views/claps from `/api/stats` (hidden until the API answers).

Typography: card titles are never clamped (Thai tone marks of a hidden line paint into the last visible line,
QA D2). Decks are clamped with `-webkit-line-clamp` plus `max-height: lines x line-height`, and no padding.

Sort tabs: "ล่าสุด / ยอดนิยม" ("Latest / Popular"), `role="tablist"`. Latest is the server-rendered feed and works
without JS. Popular stays hidden until `/api/stats` answers; on click, site.js loads `/stories.json`, fetches stats
for every story in the page language (chunks of 50), ranks by `views + 5 x claps`, and renders the top 20 as a
numbered list. Any failure returns to Latest and hides the tab. Pagination ("Newer / Older") is plain links.

Sidebar: About kuzop (text + Medium, RSS, all stories, other language), Popular tags (top 12 by count, fixed
2-column grid cells so a font swap cannot reflow them), Quick reads (reading time <= `home_quick_max` minutes, up
to 6; hidden when none, e.g. EN today), newsletter (hidden until the API answers). EN page 1 keeps "More in Thai"
(compact cards, `lang="th"`) below the feed.

Config (`config.toml [extra]`): `home_quick_max`, `home_clusters`; stories per page: `paginate_by` in
`content/_index*.md` (14).

Performance notes (QA R3, 2026-12-22): 14 stories per page and 1 tag cluster keep the home DOM near 300
nodes; the home uses only IBM Plex Sans Thai (the bio is sans), so it preloads Plex 600 + 400 of the page
script and loads no serif files; feed titles do not use `text-wrap: balance`; the stacked mobile sidebar uses
`content-visibility: auto` (nothing but the footer sits below it). Thai/English typography tokens are set on
`[lang]` elements only (values inherit), not on every element via `:lang()`.

---

## 17. UI refresh (2026-12-22)

Replaces the home layout of section 15 and the article-end order of section 2. Tokens, fonts and accent are unchanged.

| Finding (measured on the old build) | Guidance | Change |
|---|---|---|
| 1 story title visible in the first 1280x900 screen | NN/g homepage principle 3: reveal content through examples | Front block: one lead and three stories beside it (4 titles visible) |
| Home H1 was only the author's name | NN/g homepage principle 2: say what the site is | H1 is the tagline, the author is the byline |
| 13 font sizes on home, 70% of text items under 14px | One scale; Thai needs larger small text | 6 sizes, nothing under 14px |
| Mixed card shapes below the lead | NN/g cards: fixed positions scan faster | Rows (text left, thumbnail right), two image pairs for rhythm |
| 756px between the last paragraph and related stories (922px on phones) | NN/g related content: nothing between the article and related links, 5 to 7 links, clear label | Related directly after claps and share, 6 stories, "Keep reading"; tags, twin, newsletter follow |
| No way to browse by topic from the header | Topic navigation is standard on the tech blogs reviewed | `extra.nav_topics`: header from 1080px, chip strip on home below that |
| Raw, cut-off tag slugs | Speak the reader's language | `extra.tag_names`, with a title-case fallback |
| White covers melted into the page | - | 1px ring on every cover, slightly dimmed in dark mode |
| Same "because you read" line on every card | - | One heading per reason |

Rules to keep: one radius (`--r`, 8px) for media, inputs and buttons; meta text shows date and reading time, plus views where
there is room; claps only on the article and in Popular; related tiles are 3 columns from 728px and rows below.

References: nngroup.com/articles/homepage-design-principles, /cards-component, /related-content-pageviews;
baymard.com/blog/line-length-readability (article lines measured 73 to 81 characters in Thai, 65 to 72 in English).

## 18. Icons (2026-12-23)

Goal: controls and small meta information carry a clear, consistent line icon, so readers recognise an action at a glance. Icons never decorate.

**Family and source.** Lucide 1.96.0 (ISC; lucide-static, npm integrity and licence text in `static/icons/LICENSE-LUCIDE.txt`). Lucide has no clapping hands
(its thumbs-up means "like"), and no X, Facebook or LINE marks, so `clap`, `brand-x`, `brand-facebook` and `brand-line` are drawn for this site in
`tools/icons/sprite.py`, on the same 24 px grid with round caps and the shared stroke. The clap is the earlier hand-drawn hand with two fingers and three sparks.

**Sprite and how to add an icon.** One inline sprite, `templates/partials/icons.html`, included once after `<body>` in `partials/top.html`
(generated, never edited by hand; about 1.6 KB gzip). Groups limit what a page pays for: `core` (every page), `article`, `account` (login, settings),
`comments` (only when giscus is configured). To add an icon: add `<lucide name> <group>` to `tools/icons/icons.txt`, unpack lucide-static 1.96.0,
run `python3 -I tools/icons/sprite.py <dir>/icons`, use `<svg class="i" aria-hidden="true"><use href="#i-name"/></svg>`. JS builds the same markup with
`window.kzIcon(name, sizeClass)` (site.js). Symbols carry no colour, stroke or size; CSS does.

**Stroke.** `--icon-sw: 1.75` for every icon at every size (one weight, not one per size); `--icon-sw-bold: 2.25` only for the pressed clap.
Round caps and joins, `fill:none`, `stroke:currentColor`.

**Size scale.** 16 px (`.i-s`, next to 14 px text: meta, buttons, small labels), 20 px (`.i`, default: icon buttons), 24 px (`.i-l`, image lightbox close).
Icon-only controls are 40x40 from 728 px and 44x44 below; a small icon inside a text button never shrinks the 44 px height. Gap between icon and text: 4 px in meta,
6 px in clap and buttons, 8 px in headings. In meta lines the icon is vertically centred on the text (`vertical-align:-3px`); server and JS rendering use the same markup (`.mi`, `.stat`).

**Colour.** Icons follow the text colour of their control: `--c-text` for controls (`--c-accent` on hover and when pressed), `--c-text-muted` for meta.
Both pass 3:1 against `--c-bg` in light and dark (light and dark: text 16.1:1 and 14.9:1, muted 5.5:1 and 7.3:1, accent 5.5:1 and 7.5:1; the accent on the pressed fill 4.5:1 and 4.7:1).

**Where icons are used.** Header: search, theme (auto, light, dark), account. Article: copy link (turns into a check for 1.6 s), Web Share, X, Facebook, LINE,
more share options, clap (top bar, article end, Popular list), contents list, language twin, previous and next, selection toolbar (copy, share), code copy (turns into a check),
resume chip and keyboard help close, image lightbox close. Meta: clock before reading time, calendar before the date, eye before views. Lists: pager arrows. Forms: mail
(newsletter, send code), log-in, check (save), log-out, trash (delete account), search. Search dialog: search and close.

**Where they are not used.** Navigation links, tags, language switch (text, TH | EN), the "Aa" text-size button (the letters are the icon), headings, body text,
feeds, llms.txt, JSON-LD, print and search excerpts (the sprite and every `.i` are `display:none` in print, `data-pagefind-ignore` keeps the sprite out of the index).
No bookmark, back-to-top or menu icons: those features do not exist. Nothing about comments shows while giscus is off.

**Label rules.** Every icon-only control has `aria-label` and `title` in the page language (Thai and English); the icon itself is `aria-hidden`. Controls with a visible label
(clap, share and copy link from 728 px, code copy, buttons) use that text as the name and add no `aria-label`, so the name and the visible text can never differ. If JS changes a label
(code copy, clap), it changes the text node, not the button, so the icon stays. Counts in cards use the icon and the number; the words are in a `sr-only` span.

**Pressed state (clap).** Not colour alone: the label changes to "Clapped" / "ปรบมือแล้ว", the hands are filled with `--c-selection`, the stroke is heavier (`--icon-sw-bold`), the
colour is `--c-accent`, and `aria-pressed="true"`. Up to 50 claps per reader stay possible (repeat presses; the "+N" bubble shows the count). The text slot is as wide as the longest state
(pressed label and a four-digit count), left aligned right after the icon, so the button never changes width. The 0.3 s pop of the icon runs only under `prefers-reduced-motion: no-preference`.

**Checks.** `git grep` for emoji finds none; icon-only targets are at least 44x44 below 728 px (the 16 px icons in text buttons sit in 44 px high buttons); the sprite adds about 1 KB gzip to each page and the
scripts about 0.7 KB.
