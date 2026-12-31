# Translating a Thai-only story into English

Every story on kuzop.com is published in Thai and English. Stories that the author wrote only in Thai on
Medium get a hand translation. This guide is for translators. The importer keeps translations safe: it
never overwrites them and never reports them as skipped, unless Medium later publishes a real English
version of the same story; then the Medium version replaces the translation automatically (the URL stays
the same).

## The rules

1. **Faithful translation.** Translate meaning and tone, sentence by sentence. Do not add, drop,
   summarize or "improve" anything. Numbers, dates, names and claims stay exactly as in the Thai text.
2. **Same HTML structure.** The body is HTML. Translate text only. Every tag stays where it is, in the
   same order and nesting: `p`, `h3`, `h4`, `ul`, `ol`, `li`, `blockquote`, `figure`, `figcaption`,
   `img`, `pre`, `code`, `a`, `strong`, `em`, `hr`. Do not merge or split paragraphs or list items,
   do not add or remove bold/italic.
3. **Attributes are untouchable.** Every `href`, `src`, `width`, `height` stays byte-identical.
   Exceptions: heading `id`s (regenerated in English by the tool) and image `alt` text (may be translated;
   an `en` text for the picture in `source/alts.toml` replaces it on every import).
4. **Code is untouchable.** Everything inside `<pre>` and `<code>` stays byte-identical, including
   comments and Thai text inside code.
5. **Keep names as they are.** Product, company, project and people names (npm, pnpm, Claude Code,
   Anthropic, Shai-Hulud...) and technical terms the Thai text already writes in English
   (Monorepo, Hard Links, CI/CD...) stay in English as written.
6. **No Thai left in the text**, except a Thai word you deliberately quote (for example explaining a
   Thai name): put it in quotes “...” and the checker reports it as a warning, not an error.
7. **Translate the title, the description (deck) and the headline** in the front matter if the Thai
   page has them. Do not edit any other front matter by hand: the tool fills it.
8. Emoji in the text stay where they are.

## Workflow

All commands run in Docker from the site root (no host installs). Build the importer once:

```sh
docker run --rm -u 1000:1000 -e CARGO_HOME=/cargo -v kuzop-cargo:/cargo \
  -v "$PWD":/site -w /site/importer rust:1.100.1-slim cargo build --release --locked
alias kimp='docker run --rm -u 1000:1000 -v "$PWD":/site -w /site rust:1.100.1-slim importer/target/release/kuzop-import'
```

1. `kimp new-translation <slug>` creates `content/posts/<slug>/index.en.md` as a copy of the Thai page
   with the translation fields set, and points the Thai page at it.
2. Translate `title`, `description` (if present), `extra.headline` (if present) and the body text in
   `index.en.md`. The body is one long line; any editor works, line breaks between tags are fine.
3. `kimp finalize-translation <slug>` (only for pages with `translated = true`; it refuses a page that came
   from Medium) normalizes the body (same cleaning as the importer, one line),
   gives headings English ids, and recomputes `extra.headings`, `word_count` and `reading_minutes`.
   It copies every structural field (date, slug, tags, Medium URL, cover, images) from the Thai page.
4. `kimp check-translation <slug>` validates. Exit code 0 means no errors. Fix every `ERROR` and run
   steps 3 and 4 again. Read every `warning`.
5. Build the site and read the page at `/en/posts/<slug>/`.
6. Commit `content/posts/<slug>/index.en.md` and `content/posts/<slug>/index.md` together (and
   `source/imported.json` when step 3 changed it).

## When the Thai original changes later

The translation is not updated by itself. The importer keeps, in `source/imported.json`, what the Thai and
the English text (title, description, body without picture alt texts) said when they last matched. While the
Thai text differs from that and the English page has not been changed by hand, every import says "check the
hand translation" and the sync keeps an alert `translation-<slug>` open. To close it, either

- update `index.en.md` by hand (then steps 3 to 6), or
- read the Thai change, find that the English page is still right, run `kimp finalize-translation <slug>`
  and commit `source/imported.json` (it records the present state).

Removing the translation closes it too.

What `check-translation` verifies:

- front matter: `translated = true`, `translated_from = "th"`, `translation_source_post_id` = Thai
  post id, `translated_at` set, title present, description/headline present exactly when the Thai page has
  them, and date, updated, slug, tags, Medium URL, post/story ids, twin fields, cover and images equal to the
  Thai page;
- the body element skeleton is identical to the Thai body (tags, order, nesting);
- every attribute is identical (except heading `id` and image `alt`);
- every `<pre>` and `<code>` is byte-identical;
- `extra.headings` match the body headings, and heading ids are English;
- `word_count` / `reading_minutes` match the body, and the body is normalized;
- no Thai script in the title, description, headline or body text outside code (quoted Thai = warning).

## File format

`content/posts/<slug>/index.en.md` sits next to the Thai `index.md` and shares its `img/` folder.
Full example (the pilot, shortened body):

```toml
+++
title = "npm vs pnpm: Which One Should You Choose?"
date = 2026-02-17T14:24:27Z
slug = "npm-vs-pnpm"

[taxonomies]
tags = ["npm", "pnpm", "cicd", "programmer", "developer"]

[extra]
medium_url = "https://medium.com/@Kittiphon_Kamnuan/...-ac9ad5998a9e"   # the THAI Medium original
post_id = "ac9ad5998a9e"                  # Thai post id
story_id = "ac9ad5998a9e"
twin_slug = "npm-vs-pnpm"
twin_post_id = "ac9ad5998a9e"             # points to the Thai page
reading_minutes = 2                        # computed by finalize-translation
word_count = 576                           # computed by finalize-translation
images = []                                # copied from the Thai page
translated = true
translated_from = "th"
translation_source_post_id = "ac9ad5998a9e"
translated_at = 2026-12-21

[[extra.headings]]                         # computed by finalize-translation
id = "1-disk-space-who-comes-out-on-top"
level = 3
text = "1. “Disk space”: who comes out on top? 📦"
+++

<p>If you are a developer who has suffered through a gigantic <code>node_modules</code> folder, ...</p><h3 id="1-disk-space-who-comes-out-on-top">1. “Disk space”: who comes out on top? 📦</h3><ul><li>...</li></ul>
```

The Thai `index.md` of a translated story carries `twin_slug = "<slug>"` and
`twin_post_id = "translation"` (set by the tool; the importer writes the same values, so imports stay
at "0 written").

Optional fields, present only when the Thai page has them: `description`, `updated`, `extra.headline`,
`extra.cover`, `cover_width`, `cover_height`, `cover_alt`.

## On the site

The English page shows "Translated from the Thai original, first published on Medium" under the byline,
links to the Thai page, is indexed normally, has `hreflang` links like any twin, and its JSON-LD carries
`translationOfWork` (the Thai page carries `workTranslation`).
