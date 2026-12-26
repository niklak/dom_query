# Changelog

All notable changes to the `dom_query` crate will be documented in this file.

## [Unreleased]

### Fixed
- `formatted_text` no longer emits two blank lines after a block that already ended its last line (`ul`, `ol`, `table`, or a trailing `br`); the separator is one blank line, as for other blocks.

## [0.30.1] - 2026-12-20

### Fixed
- `NodeRef::find_descendants` no longer misses the matches of a `>`, `+` or `~` step that sit inside an earlier match (`div > p` in `<div><div><p>`), and returns each once, in document order. A `~` step no longer rescans the siblings for every element.

### Changed
- `NodeRef::try_find_descendants` returns an error for a selector that starts with `+` or `~`, and `NodeRef::find_descendants` returns nothing for it: those matches are not descendants.
- Removed the custom allocator and the `alloc_cat` WASM-only dev dependency.

## [0.30.0] - 2026-11-19

### Added
- Added `NodeRef::is_ascii_empty` to check whether a text node is an empty or contains only  ASCII whitespace characters.
- **Markdown**: write `<del>`, `<s>` and `<strike>` as `~~` strikethrough; the formatting was dropped.
- **Markdown**: write a checkbox that starts a list item as a task list marker, `[ ]` or `[x]`.
- **Markdown**: move tests into a separate module (`src/serializing/md/tests.rs`).

### Changed
- **Markdown**: emphasis, link, heading, list and quote writers reuse scratch buffers instead of allocating a new `String` each, about a third fewer allocations per call. No output changes.
- **Markdown**: inline `<code>` no longer copies its text to inspect it, and a `<pre>` holding a single text node no longer copies that text.
- **Markdown**: introduce a narrow `MDHost` trait for the serializer, so per-element modules depend on tree access and traversal primitives instead of `MDSerializer`. No public API or output changes.
- **Markdown**: speed up emphasis by searching for a newline before searching for a blank line; most runs hold none.
- **Markdown**: a table that holds another table no longer collects every descendant `<tr>` before falling back to text, so a chain of nested tables no longer takes quadratic time and memory. No output changes.
- **Markdown**: checking whether a list item writes text no longer copies its text nodes.
- **Markdown**: speed up text escaping by replacing the linear `ALWAYS_ESCAPED`/`LINE_START_ESCAPED` byte-slice lookups with `matches!` predicates, and by checking ordered-list markers on bytes. No public API changes.
- **Markdown**: with the default skip list, compare tag names as interned atoms instead of strings; the check runs on every element. About 20% faster on 100,000 `<span>`s and 2% on `rustwiki.html`.
- **Markdown**: a link destination with nothing to escape is no longer copied.
- **Markdown**: write table cells straight into the output instead of joining each row into a temporary `String` first.
- **Markdown**: write through a `BlockWriter` and an `InlineWriter` instead of writing first and then trimming, re-indenting or re-reading the output. The separator between blocks, the space an `<svg>` or `<option>` leaves and an emphasis run are owed until the next visible content shows what they should be, and list items and quotes are written in place. About 18% fewer instructions per call on `rustwiki.html` and 50% on a flat list of 5,000 items, and the time no longer grows with the square of the list and quote nesting depth. The module denies `clippy::string_slice`, `clippy::indexing_slicing` and `clippy::arithmetic_side_effects`, so it has no `[]` indexing or slicing and no unchecked integer arithmetic.
- **Markdown**: the writer rewrite changes some output that CommonMark renders the same: an item that holds a blank line is followed by one, which only spells out a list that was already loose; two `<br>` in a paragraph or list item give a blank line instead of a line of spaces; a doubled blank line before a table is one; a list inside emphasis written as HTML blocks sits at its item's content column.
- **Markdown**: other output changes render differently. A list item with no `<p>` no longer gets the blank line that made its list loose: after text that follows a code block or rule, before a list nested in a `<dl>`, and when its first block is a list, which now goes on the marker line (`- - a`). A link label drops its trailing space (`[T](/p)`). In a table cell, a trailing `<br>` inside emphasis is dropped and a `<p>` inside emphasis gets a run of its own. Malformed nestings change too: a stray `<li>` inside emphasis is written as `**a**` on a new line instead of an HTML block of its own, and text after a table inside emphasis starts a new line.
- `Selection::children`, `parent`, `ancestors`, `next_sibling`, `prev_sibling`, `add`, `add_matcher`, `add_selection`, `filter_selection` and `is_selection` track the nodes already collected in a bit set instead of scanning the result for each node; they took quadratic time in the size of the selection. No output changes.

### Fixed
- **Markdown**: decide the space an `<svg>` or `<option>` leaves from the visible characters on both sides, through emphasis and link markup: `<p>a<svg></svg><b>.</b></p>` gives `a<strong>.</strong>` instead of `a **.**`, and `<p><b>(</b><svg></svg>x</p>` gives `<strong>(</strong>x` instead of `<strong>(</strong> x`.
- **Markdown**: decide `**` or `<strong>` for an emphasis run from the character that follows it in the output, instead of walking the DOM for it, and write the edge spaces and hard breaks of a run outside its delimiters in the `<strong>` form too.
- `Selection::filter_selection` returns an empty selection when given an empty one; it returned the selection unchanged.
- **Markdown**: keep text that follows a nested list inside its list item; it was written at column zero, outside the list.
- **Markdown**: text directly inside a list ends its line before the next item, so `<ul>Partei<li>a</li></ul>` no longer gives `Partei- a`, which lost the list.
- **Markdown**: in a list item, text after a code block or block quote, and a heading, rule, list or quote after a table, follows it on the next line (after an empty `>` line for a quote); the blank line written before made the list loose.
- **Markdown**: a `<div>` of inline content in a list item no longer makes the list loose (`<li><div>a</div></li>` gave `- a` followed by a blank line), and a `<p>` inside a `<span>` or other inline element now does, so its paragraph is kept.
- **Markdown**: write a list that directly follows one of the same type (also across wrappers and empty elements) with `*` or `)` markers; with the same marker the two became one loose list.
- **Markdown**: a `<li>` outside a list starts its own line, so `<b>x:</b><li>y</li>` gives `**x:**\ny` instead of `**x:**y`, which showed the asterisks.
- `NodeRef::find` and `NodeRef::find_descendants` no longer recurse per DOM level, so deeply nested documents no longer overflow the stack.
- **Markdown**: checking whether a list item has visible text no longer recurses per DOM level, so a nested list followed by deeply nested inline content no longer overflows the stack.
- Selector matching no longer treats the document node as an element: `:root` (and `:scope` outside a scoped query) now matches `<html>` instead of the document node, and `* > html` or `:root > html` no longer match.
- `:checked`, `:disabled` and `:enabled` match form controls from their markup (`checked`, `selected`, `disabled`, a disabled `<fieldset>`); they never matched, so `input:not(:disabled)` also returned disabled inputs.
- **Markdown**: move all leading spaces of an emphasis run outside its delimiter, not just the first: `<strong> <i></i> a</strong>` gave `** a**`, which shows the asterisks.
- **Markdown**: move a non-breaking space (or other Unicode whitespace) at the edge of an emphasis run outside its delimiter too: `<strong>Note:&nbsp;</strong>a` gave `<strong>Note:\u{a0}</strong>a` and now gives `**Note:**\u{a0}a`.
- **Markdown**: a `<br>` at the end of emphasis is written after the closing delimiter, `<b>C<br></b>d` as `**C**  \nd`, instead of falling back to `<strong>C  \n</strong>d`.
- **Markdown**: write emphasis as `<em>`/`<strong>` when a `*` run next to punctuation could not open or close it (`<em>a.</em>b`), instead of leaving literal asterisks.
- **Markdown**: a line or paragraph separator (U+2028, U+2029), U+0085 or a vertical tab next to emphasis no longer counts as whitespace, as in CommonMark: `a\u{2028}<em>.b</em>` gave `a\u{2028}*.b*`, which cmark shows with literal asterisks.
- **Markdown**: emphasis around paragraphs (`<em><p>a</p></em>`) is written as a run in each paragraph, `*a*`; the html fallback put `<em>` and `</em>` on lines of their own, where they rendered as raw html blocks around an unemphasized paragraph.
- **Markdown**: emphasis holding `<br><br>` is split at that blank line, so `<em>a<br><br>b</em>` becomes `*a*\n\n*b*` instead of showing literal markers or raw tags.
- **Markdown**: emphasis holding a list, code block or other non-paragraph block writes `<em>` and `</em>` on lines of their own between blank lines: `<em><ul><li>a</li></ul></em>` gave `<em>- a\n\n</em>`, which lost the list and closed the tag outside the paragraph that opened it, and `<b><ul><li>a</li></ul>y</b>` showed literal `**`.
- **Markdown**: a `<br>` at the start of emphasis is written before the opening delimiter, `x<b><br>a</b>` as `x  \n**a**`; the `<strong>  \n` fallback, at the start of a line, began a raw html block that kept Markdown inside it (a link) from rendering.
- **Markdown**: deeply nested lists, block quotes, tables, headings, links and emphasis no longer overflow the stack; past 128 nested levels each is written as its plain content.
- **Markdown**: bold after a `***` run that an italic closes is no longer merged into it: `<em>b <strong>c</strong></em> <strong>d</strong>` gave `*b **c* d**`, which lost the bold.
- **Markdown**: escape an ampersand that starts a character reference (`&ouml;`, `&#246;`, `&#x26;`) as `&amp;`, so literal entity text is not decoded on a Markdown round-trip.
- **Markdown**: link labels are always serialized as Markdown, so emphasis and code in a link are no longer flattened to plain text, and whitespace-only or edge whitespace labels (including a leading space in plain text) are preserved.
- **Markdown**: a code block language keeps non-ASCII letters and `;` (`föö`, `;`) instead of being cut to ASCII alphanumerics; other punctuation is still dropped and the label is capped at 64 characters.
- **Markdown**: write `<legend>` as a block, so the caption of a `<fieldset>` no longer runs into the field after it: `<legend>a</legend><label>b</label>` gave `ab`.
- **Markdown**: write `<header>`, `<footer>`, `<main>`, `<nav>`, `<aside>`, `<address>`, `<details>`, `<summary>` and `<hgroup>` as blocks, so their text no longer runs into the text around them; in a list item they are unwrapped like a `<div>`.
- **Markdown**: the options of a `<select>` are written apart from each other and from the text around it, so `<select><option>a</option><option>b</option></select>` no longer comes out as `ab`; the space goes only before a following word, so none is added before punctuation or at the end of a link label.
- **Markdown**: text after a link whose content ends with a block (`<a href="u"><p>x</p></a>y`) starts a new paragraph instead of being glued to the link.
- **Markdown**: text before a link whose content starts with a block (`x<a href="u"><h3>T</h3></a>`) ends its paragraph instead of being glued to the link.
- **Markdown**: an empty element at the start or end of a link (`x<a href="u"><span></span><p>T</p></a>`) no longer hides the block next to it, so the text around the link still gets its own paragraph.
- **Markdown**: a list item at the start or end of a link counts as a block, so links wrapping menu items (`<a href="/a"><li>A</li></a><a href="/b"><li>B</li></a>`) are written as separate paragraphs instead of `[A](/a)[B](/b)`.
- **Markdown**: a backslash before a pipe in inline code inside a table cell is kept; GFM drops one before `|` even in code, so `<code>a\|b</code>` came back as `<code>a|b</code>`.
- **Markdown**: keep a heading on one line: a `<br>` inside it is written as inline `<br>` and a block inside it is joined with a space, so the rest of the heading no longer escapes into a paragraph.
- **Markdown**: a `<blockquote>` in a table cell keeps its text joined with `<br>`, instead of writing `>` lines that split the row.
- **Markdown**: a table written as text (rows of different widths) keeps a space between its cells, so `<td>a</td><td>b</td>` no longer comes out as `ab`.
- **Markdown**: a table written as text ends as its own block, and its `<caption>` is its own line, so `<caption>Cap</caption>` and text after the table no longer join the first and last rows (`Capa b`, `cx`).
- **Markdown**: a GFM table's `<caption>` (its first element child, as the HTML standard requires) is written as a paragraph before the table, keeping its formatting; it was dropped.
- **Markdown**: a `<br>` at the end of a row or `<caption>` of a table written as text, or of a `<li>` outside a list, merges with the line's own break instead of leaving a blank line that split the text into two paragraphs; an empty row or item no longer leaves one either.
- **Markdown**: a link without `href` writes its contents in place, instead of trimming the text around them: `<h1><a name="x"></a>Title</h1>` gave `#Title` (a paragraph, not a heading), `<a>foo </a>bar` gave `foobar`, and blocks inside it wrote a blank line in a table cell.
- **Markdown**: an empty link destination is written as `<>`, so a title after it is no longer read as the destination: `<a href="" title="t">x</a>` gave `[x]( "t")`, a link to `"t"`, or literal text when the title had a space.
- **Markdown**: a literal backtick right before inline code no longer gets a separating space; inline code ending with a backslash is padded instead, so a following code span stays apart.
- **Markdown**: a `<br>` inside a `<pre>` block is written as a line break, so its lines are no longer glued together.
- **Markdown**: a `<script>`, `<style>` or other skipped tag inside `<pre>` is dropped, as elsewhere; its text was written into the code block, and a line break in it turned inline `<code>` into a code block.
- **Markdown**: the line before a fenced code block keeps no trailing space: `<div>a <pre>x</pre></div>` gave `a ` on the line before the fence.
- **Markdown**: an `<svg>` is a word boundary, so an icon between two words no longer joins them: `a<svg><title>Icon</title></svg>b` gave `aIconb`, and an icon with no title `ab`. Like a `<select>` option, it adds no space when text with closing punctuation follows the icon directly (an element that starts with punctuation still gets one) or after an opening bracket, and a space at the end of a link label or emphasis goes after it.
- **Markdown**: blocks inside inline `<code>` are joined with a space, so `<code><p>a</p><p>b</p></code>` gives `` `a b` `` instead of `` `ab` ``.
- **Markdown**: a `<pre>` or multi-line `<code>` in a table cell is written as one code span per line joined with `<br>`, instead of a fence that split the row and turned the rest of the document into code.
- **Markdown**: in a table cell, a list item that starts with a block inside an inline element, or with an empty block, keeps its text on the marker line: `<li><span><div>a</div></span></li>` gave `+<br>a`.
- **Markdown**: write table column alignment (a header cell's `text-align` style or `align` attribute) as `:--`, `:-:` or `--:` in the delimiter row.
- **Markdown**: an empty element, or an `<input>` that starts no task, is no longer a written neighbor: it hid a list item's `<p>` or split a list.
- **Markdown**: a checkbox followed by inline content that starts with a block, a nested list or a multi-line `<code>`, such as `<label><div>Get</div></label>`, starts no task; its marker was left alone on the item's first line. A block inside a link label or a code span is written on the marker line, so it keeps the task: `<input type="checkbox" checked><a href="/u"><div>Go</div></a>` gives `- [x] [Go](/u)`.
- **Markdown**: keep a list tight when it ends in a rule, a table, an empty list or item, or when a wrapper stands between it and the next block.
- **Markdown**: write `<figure>`, `<figcaption>`, `<dt>` and `<dd>` as blocks, so a caption or definition no longer runs into the text before it; a `<dl>` or `<figure>` nested in a list item keeps its content inside the item.
- **Markdown**: separate a block that follows inline text in a list item with a blank line, so the two are no longer one paragraph; a nested list still starts on the next line to keep the parent list tight, and so does any block that can interrupt a paragraph (heading, rule, fence or list).
- **Markdown**: write a rule inside a list item as `***` on its own line, so a tight list stays tight; the `---` it used to write needed a blank line before it, which made the list loose.
- **Markdown**: a list whose last item ends in a `<p>` is written loose, as one with a `<p>` in an earlier item already was, so the paragraph keeps its `<p>`: `<li><h1>a</h1></li><li><p>z</p></li>` gave a tight list.
- **Markdown**: a nested list in a list item no longer ends with a blank line where no text could continue it (before another list, a heading, quote or code block, or at the end of the item), so the outer list stays tight.
- **Markdown**: write a table inside a list item as a table indented to the item's content column; its rows used to leave the list.
- **Markdown**: write an empty heading in a list item as `- ##`; its own `##` was taken for a closing sequence and escaped to literal `\##` text.
- **Markdown**: indent every line a list item's content breaks onto to the item's content column, so a hard break or a block in a wrapper no longer ends the item.
- **Markdown**: move a list item's first content to the line after its marker when the two would read as a rule: nested empty lists gave `- - -` and a rule after a `*` marker gave `* ***`, so the items were lost.
- **Markdown**: write a list item's first content on its marker line when the blocks before it are empty, instead of leaving a blank marker line.

## [0.29.0] - 2026-10-23

### Added
- `checked-node-mutations` feature (disabled by default): `NodeRef` mutation methods also ignore ancestor moves, including ancestors anywhere in the moved sibling run. Self moves are always ignored.
- `NodeIdProver::tree`, which reports the tree that owns the node id; it returns `None` by default, and `&NodeRef` returns its tree.
- **Markdown**: CommonMark and GFM spec roundtrip tests for markdown serialization.
- `Tree::len`, a method that returns the total number of nodes in the `Tree`, including detached nodes.

### Fixed
- `NodeRef` mutation methods now ignore a node from another document instead of using its id in the wrong arena and corrupting the tree. The check compares tree identity by pointer and is always enabled; raw `&NodeId` providers carry no tree and cannot be checked.
- `NodeRef` mutation methods now ignore self moves in all builds; with `checked-node-mutations`, they also ignore ancestor moves instead of detaching nodes and corrupting the tree.
- `append_selection`, `replace_with_selection` and `NodeRef::to_fragment` no longer drop the contents of a `<template>` when the template itself is the copied node.
- `Tree::validate` now catches nodes that name a parent but are missing from that parent's child list.
- `NodeRef::wrap_html` no longer leaves unused fragment nodes pointing at an unrelated live node as their parent when the fragment is not a single element.
- `Tree::reparent_children_of` now appends the moved children after the new parent's existing children instead of replacing them, and leaves the tree untouched when the target node does not exist.
- `NodeRef::append_children` and `NodeRef::prepend_children` no longer loop forever when the moved node is already a child of the target node; the run is collected before any node is moved.
- `append_html`, `set_html`, `before_html`, `after_html` and `replace_with_html` no longer lose the content that the parser foster-parents out of a `<table>` (text or elements written directly inside it), on both `NodeRef` and `Selection`.
- `replace_with_html` on table elements (`td`, `th`, `tr`, etc.) now parses the replacement in the parent's table context, so a `<td>` or `<tr>` in the new HTML is no longer stripped to plain text, on both `NodeRef` and `Selection`.
- `NodeRef::unwrap_node` no longer drops the parent's children that precede the unwrapped node; every child of the parent is kept.
- `NodeRef::normalize` and `NodeRef::strip_elements` no longer recurse per DOM level, so deeply nested documents no longer overflow the stack; both now do a single pass under one borrow instead of per-node `NodeRef` calls, which is also faster. `normalize` now keeps the first text node of a merged run, as the DOM Standard does, instead of the last.
- **Markdown**: properly escape HTML entities (quotes, ampersands, and `&nbsp;`) in md link destinations to align with `html5ever` behavior.
- **Markdown**: keep a heading's `#` marker inside a list item, and keep text that follows a block in a list item inside the item; the text was written at column zero, which ended the list and ran into the next item's marker.
- **Markdown**: keep blocks inside a list item's `<div>`, `<section>` or `<article>` inside the item; they were written at column zero, which left the item empty and ended the list.
- **Markdown**: no blank line after a code block or block quote that ends a list item, or before a code block that follows one; the blank line made the list loose (every item wrapped in `<p>`).
- **Markdown**: write a table that has only a header row as a table instead of plain text.
- **Markdown**: keep a row-header `<th>` in its own row instead of moving it into the table's header row.
- **Markdown**: join block children of a table cell with `<br>` and drop a trailing `<br>` from a cell.
- **Markdown**: write a nested list on the line after its parent item's text instead of after a blank line, which made the parent list loose (every item wrapped in `<p>`).
- **Markdown**: escape a trailing run of `#` in a heading, which was dropped as the ATX closing sequence, and a line of only `=`, which turned the line above it into a setext heading.
- **Markdown**: write a blank line between a list and text that follows it; on the next line the text became part of the last list item.
- **Markdown**: keep `<blockquote>` inside its list item by indenting every line to the item's content column; previously the quote's `>` markers were dropped and its text ended the list.
- **Markdown**: ignore an HTML comment between a list item's blocks; it indented the next block by four more spaces, turning it into a code block, and after a last block it left a whitespace line that made the list loose.
- **Markdown**: keep a nested list's items in the list when the parent item holds paragraphs; they were written as paragraphs outside it, after a stray marker, and a tight nested list got a hard break and turned loose.
- **Markdown**: keep `<pre>` code blocks inside their list item by indenting every line to the item's content column; previously the fence started at column zero and ended the list.
- **Markdown**: keep `<hr>` inside its list item as an indented `---` on its own line; the rule was dropped.
- **Markdown**: indent a nested list item's later paragraphs to that item's content column, so they no longer move out to the parent item.
- **Markdown**: write a link whose text is only whitespace as a space instead of `[ ](url)`.
- **Markdown**: keep spaces at the edges of inline `<code>` and whitespace-only `<code>`, padding the span so parsers don't strip them; whitespace around a line break at an edge is still trimmed as source indentation.
- **Markdown**: keep non-breaking spaces (`&nbsp;`) instead of collapsing them like ASCII whitespace.
- **Markdown**: honor `ol start` and `li value`; ordered list markers now increment instead of every item being `1. `.
- **Markdown**: escape an ordered-list marker split across nodes (`<span>1</span>. text`).
- Fixed a panic during trailing whitespace trimming on block elements containing multi-byte whitespace characters (e.g., `&nbsp;`).
- **Markdown**: lengthen fenced code blocks whose content contains a fence-length backtick line.
- **Markdown**: write an empty code block without a blank line inside, which parsed back as a block holding one line break.
- **Markdown**: wrap inline `<code>` content containing backticks in a longer delimiter run instead of backslash-escaping the backticks (backslash escapes are not interpreted inside code spans).
- **Markdown**: join the blocks inside a link that wraps an image with spaces, without heading, list or quote markers; a blank line inside `[...]` broke the link.
- **Markdown**: make link destinations and image alt/title text survive parsing: angle-wrap destinations with spaces, line endings, `<`, or unbalanced parens; escape `[`/`]` in alt text and `"` in titles.
- **Markdown**: fall back to the first `srcset` URL, then `data-src`, for images without `src`.
- **Markdown**: serialize linked images (`<a><img></a>`) as `[![alt](src)](href)` instead of dropping them.
- **Markdown**: escape a `!` right before a link, so `Wow!<a>` no longer becomes image syntax.
- **Markdown**: move boundary whitespace of emphasis elements outside the delimiter run, so `<strong>text </strong>` no longer serializes as `**text **` (which renderers display as literal asterisks).
- **Markdown**: escape only Markdown-significant punctuation, per position; prose punctuation like `.`, `,`, `!`, `(`, `)`, `{`, `}` is no longer backslash-escaped.
- **Markdown**: escape `~` in text; a `~~~` line opened a code fence and `~~x~~` rendered as strikethrough.
- **Markdown**: emit a separator cell for empty table header cells, so tables with empty `<th>` are recognized by renderers.

### Changed
- **Markdown**: split the serializer into per-element modules (`link`, `image`, `table`, `list`, `code`, `emphasis`, `quote`) with element-specific helpers next to them; shared text utilities stay in `text_utils`. No public API or output changes.
- Optimize `AncestorNodes` by tracking the remaining depth in a single `u32`, reducing its size and per-step work. No public API changes.
- Optimize `NodeRef::formatted_text` performance by using `String` buffer instead of `StrTendril`. No public API changes.
- `Selection::select` visits each node once when the selection's nodes are nested in one another; a subtree shared by nested roots was traversed again for each root.
- Store `NodeId` as a `NonZeroU32` (index + 1), so `Option<NodeId>` takes 4 bytes instead of 16. This halves `TreeNode` (160 to 80 bytes) and shrinks `NodeData` (72 to 56 bytes), cutting parsed document memory by about 30%. A tree can now hold at most `u32::MAX - 1` nodes. No public API changes.
- **Markdown**: improve serialization performance by using `String` instead of `StrTendril`. No public API changes.
- `Matcher` matches a list of bare type selectors (`p`, `ul,ol`) by comparing local names instead of running the full selector matcher on every element; a single-root select with such a list reads each node once through its iterator's borrow. No public API changes.
- Update dependencies:
  - `html5ever`: 0.39.0 -> 0.40.1
  - `selectors`: 0.38.0 -> 0.41.0
  - `cssparser`: 0.37.0 -> 0.38.0
  - `hashbrown`: 0.16.1 -> 0.17.1
  - `bit-set`: 0.8.0 -> 0.11.1
- set rust edition to 2024
- set msrv to 1.85
- refactor code for rust 1.85 compatibility

## [0.28.0] - 2026-05-18

### Changed
- Update dependencies:
  - `html5ever`: 0.38.0 -> 0.39.0
  - `selectors`: 0.36.0 -> 0.38.0
  - `cssparser`: 0.36.0 -> 0.37.0
  - `hashbrown`: 0.16.0 -> 0.16.1
- Refactor internal `Selection` tree access logic. No public API changes.
- Applied selected Clippy suggestions (pedantic and nursery) to improve code quality. 
- **Markdown**: moved `NodeRef::md` and `Document::md` implementations to a dedicated `serializing/md` 
submodule to improve code organization. No public API changes.

## [0.27.0] - 2026-03-17

### Added
- Implemented `Tree::new_element_qualname`, which allows to create a new element with specific `html5ever::QualName`.

### Changed
- Improved performance of `Element::add_class` for both empty and pre-existing class attributes.
- `Element::remove_class` now uses a `Vec`-based approach to remove classes, preserving the original order and improving performance.

### Fixed
- Fixed incorrect namespace in `Tree::new_element` that caused manually created void elements 
to serialize with closing tags (elements created during parsing were not affected).


## [0.26.0] - 2026-03-09

### Changed
- Update dependencies:
  - `html5ever`: 0.36.1 -> 0.38.0
  - `tendril`: 0.4.3 -> 0.5.0
  - `selectors`: 0.35.0 -> 0.36.0


- Refactor internal `TreeNodeOps` methods. No functional changes.

### Fixed
- `NodeRef::immediate_text` now returns text for text nodes, not just immediate text of elements.

## [0.25.1] - 2026-01-18

### Changed
- Rollback of dependencies (the reason descibed in [#168](https://github.com/niklak/dom_query/pull/168)):
    - `html5ever`: 0.37.1 -> 0.36.1
    - `tendril`: 0.5.0 -> 0.4.3
- Revert code changes related to `html5ever` and `tendril` compatibility.

## [0.25.0] - 2026-01-17

### Added
- **Markdown**: handle block elements inside list elements (ul, ol).

### Changed
- Update dependencies:
  - `selectors`: 0.33.0 -> 0.35.0
  - `html5ever`: 0.36.1 -> 0.37.1
  - `tendril`: 0.4.3 -> 0.5.0

- Refactored code to be compatible with the latest changes in `html5ever` and `tendril`.
- Change internal code structure for `markdown` feature.

## [0.24.0] - 2025-11-21

### Added
- Added a benchmark for `Selection`.
- Added a benchmark for `NodeRef::normalized_char_count`.
- Added a *parsing* benchmark for `Document::from`.
- Added a benchmark for `Document::html`.

### Changed
- Change internal implementation of `NodeRef::find` method.
- Expose `TreeNode`.
- Update dependencies:
  - `selectors`: 0.31.1 -> 0.33.0
  - `cssparser`: 0.35.0 -> 0.36.0
  - `html5ever`: 0.35.0 -> 0.36.1

## [0.23.1] - 2025-10-12

### Added
- **Markdown**: `MDSerializer::find_code_language` now uses `MDSerializer::find_code_language_css_class` as a fallback when it fails to detect the `code` language from the ancestors (by @justahero).

### Fixed
- **Markdown**: Escape double quotes in `title` attributes of `<a>` elements (by @justahero).

### Changed
- `markdown` is a default crate feature.

## [0.23.0] - 2025-09-28

### Added
- Implemented `Element::attr_ref` method which returns an `&str` reference to the attribute value by `html5ever::LocalName`.
- Re-exported `html5ever::LocalName` and `html5ever::local_name`.
- **Markdown**: Enhanced `<pre>`-block parsing by checking its associated `data-lang` and `data-language` attributes (by @justahero)
- **Markdown**: Multiline `<code>` blocks are now parsed as `<pre>` blocks (by @justahero).
### Changed
- Revised `NodeRef::find_descendants` (requires `mini_selector` feature). This method now supports `Adjacent (+)` and `Sibling (~)` combinators.

### Fixed
- **Markdown**: fixed block element linebreak handling.

## [0.22.0] - 2025-09-03

### Added
- Implemented `Tree::is_mathml_annotation_xml_integration_point` method, which checks whether a node is a MathML annotation XML integration point.

### Changed
- Updated dependencies:
  - `foldhash`: 0.1.5 -> 0.2.0
  - `hashbrown`: 0.15.3 -> 0.16.0 (features unchanged)
- Refactored `dom_tree::helpers::normalized_char_count`.
- Set MSRV to 1.75.

## [0.21.0] - 2025-08-20

### Added
- Introduced `Tree::head` and `Tree::body` methods, which return `None` if the corresponding element is absent (e.g., fragments typically lack `<head>`/`<body>`). Added equivalent `Document::head` and `Document::body` methods.

### Fixed
- Revised `Document::create_element`. Now the `template` element precedes its `Fragment`, allowing HTML trees with templates to be merged more predictably.
- Skip merging trees (and all related operations) when the main tree is empty (e.g., a document created via `Document::default()`).

### Changed
- Minor refactor of `TreeNode::adjust` method; no functional or API changes.

## [0.20.2] - 2025-08-10

### Fixed
- Fixed `TreeNode::adjust` behavior, now considering that another tree may contain `template` elements.

## [0.20.1] - 2025-08-05

### Changed
- Refactored `TreeNodeOps::normalized_char_count`, `TreeNodeOps::text_of` and `NodeRef::has_text` methods to use iterator-based traversal.
- Refactored `NodeRef::is_nonempty_text`.

## [0.20.0] - 2025-08-01

### Added
- Introduced the `Selection::select_matcher_iter` method, which returns an iterator over all nodes matching the given matcher, without collecting them into a result vector. Useful for read-only operations.


### Changed
- `NodeRef` implements `Copy` trait.
- Minor code refactoring.

## [0.19.2] - 2025-07-08

### Changed
- Updated the dependencies:
  - `selectors` from 0.27.0 to 0.30.0
  - `html5ever` from 0.31.0 to 0.35.0

## [0.19.1] - 2025-05-21

### Fixed

- Fixed the behavior of `NodeRef::to_fragment` when the node is an `<html>` element or the root itself.

## [0.19.0] - 2025-05-20

### Added
- Introduced `Tree::html_root` and `Document::html_root` methods to get the root element (`<html>`) node of a document.
- Implemented the `NodeRef::to_fragment` method to create a full copy of a node's contents as a `Document` fragment.

### Removed
- Deprecated methods removed for clarity and maintenance: `Tree::append_prev_sibling_of`, `NodeRef::append_prev_sibling`, `NodeRef::append_prev_siblings`, `Selection::next`.

## [0.18.0] - 2025-04-26

### Added
- Introduced `NodeRef::wrap_node`, `NodeRef::wrap_html`, and `NodeRef::unwrap_node` methods, allowing a node to be wrapped with another node or HTML fragment, and unwrapped (by @phayes).
- Introduced `Tree::validate`, a method for performing comprehensive integrity checks on node relationships, links, and cycles within the DOM tree (by @phayes).

### Changed
- Updated `selectors` dependency to version 0.27.0.
- Updated `cssparser` dependency to version 0.35.0.
- Updated `html5ever` dependency to version 0.31.0.
- Improved `mini_selector::Attribute`: attribute values can now be enclosed in either double or single quotes, or left unquoted.
- Changed `entities::Attr` visibility to `pub`.
- `TreeNodeOps::append_child_of` and `TreeNodeOps::prepend_child_of` now internally call `TreeNodeOps::remove_from_parent` on the new child to ensure it is safely detached from the tree before being reattached. This guarantees that the node has no lingering references (parent or siblings).

### Fixed
- Fixed `template` serialization in `NodeRef::html` and `NodeRef::inner_html` methods.

## [0.17.0] - 2025-03-31

### Added
- Introduced the `NodeRef::strip_elements(&[&str])` method, which removes matched elements while retaining their children in the document tree.
- Introduced the `Selection::strip_elements(&[&str])` method, which performs the same operation as `NodeRef::strip_elements(&[&str])` but for every node in the `Selection`.
- Introduced the `NodeRef::retain_attrs` method, which allows retaining only the specified attributes of a node.
- Introduced the `Selection::retain_attrs` method, which performs the same operation as `NodeRef::retain_attrs` but for every node in the `Selection`.

## [0.16.0] - 2025-03-09

### Added
- `NodeRef::element_ref` method, which returns a reference to the underlying `Element` if the node is an element node.
- `NodeRef::qual_name_ref` method, which returns a reference to the qualified name of the node.
- `NodeRef::has_name` method, which checks if the node is an element with the given local name.
- `NodeRef::is_nonempty_text` method, which checks if the node is a non-empty text node.

### Changed

- Revised internal code related to element matching. Now, if there is only one root node, `DescendantMatches` (based on `DescendantNodes`) will be used as the internal iterator, which provides a faster approach and doesn't require an additional check for result duplicates. In the other case, `Matches` will be used, which, as previously, performs a check for duplicates.
- Revised `<NodeRef as selectors::Element>::is_link`, which now always returns `false` since its effect on matching elements is unclear and it adds some overhead.

## [0.15.2] - 2025-03-06

### Fixed
- Fixed another issue where `DescendantNodes` could traverse beyond the initial node when iterating over descendants, affecting `NodeRef::descendants` and `NodeRef::descendants_it`, e.g., when the tree had been modified.

## [0.15.1] - 2025-03-02

### Fixed
- Improved `markdown` serialization for `NodeRef`:
  - No longer adds `\n\n\` after elements that require a newline at the end if `\n\n` is already present.
  - Now avoids encoding strings inside `code` elements, except for the \` character.

## [0.15.0] - 2025-03-01

### Added
- Implemented the `markdown` feature, which allows serializing a `Document` or `NodeRef` into Markdown text using the `md()` method.
- Implemented the `mini_selector` feature, providing a lightweight and faster alternative for element matching with limited CSS selector support.
This includes `NodeRef` additional methods: `find_descendants`, `try_find_descendants`, `mini_is`, and `mini_match`.

### Fixed
-  `Selection::select` now returns nodes in ascending order if there were multiple underlying root nodes. If there was only one root node, it still returns nodes in ascending order, just as before.

## [0.14.0] - 2025-02-16

### Added
- Implemented the `Node::id_attr` and `Node::class` methods, which return the `id` and `class` attributes of the node, respectively. `The Selection::id` and `Selection::class` methods do the same for the **first** node in the selection.

### Changed
- Use `bit_set::BitSet` instead of `foldhash::HashSet` for the `Matches::next` method. Since it is necessary to ensure there are no duplicates in the `Matches` result, and this check needs to be as cheap as possible, `bit-set` was chosen.
- Revised the `NodeRef::formatted_text` implementation: moved related code to a separate module, extended the formatting logic, and added more test cases.

### Fixed
- Issue where `DescendantNodes` could traverse beyond the initial node when iterating over descendants. This affected `NodeRef::descendants` and `NodeRef::descendants_it`.

## [0.13.3] - 2025-02-07

## Fixed
- Improved `NodeRef::formatted_text` behavior.

## [0.13.2] - 2025-02-04

### Changed
- Updated `html5ever` dependency to version 0.29.1.


### Fixed
- Fixed `NodeRef::find` to correctly collect nodes when there is only one item in the path slice.

## [0.13.1] - 2025-02-02

### Fixed
- Corrected `NodeRef::normalized_char_count` behavior for various cases.


## [0.13.0] - 2025-02-02

### Added
- Implemented `NodeRef::normalized_char_count` which estimates the number of characters in the text of descendant nodes as if the total string were normalized.
- Implemented `Document::formatted_text`, `Selection::formatted_text`, and `NodeRef::formatted_text`, which return formatted text of the document, selection, or node respectively.

## [0.12.0] - 2025-01-16

### Added

- Implemented `NodeRef::is_match` and `NodeRef::is` methods, which allow checking if a node matches
a given matcher (`&Matcher`) or selector (`&str`) without creating a `Selection` object.
- Implemented `Tree::base_uri`, a quick method that returns the base URI of the document based on the `href` attribute of the `<base>` element. `Document::base_uri` and `NodeRef::base_uri` provide the same functionality. Inspired by [Node: baseURI property]( https://developer.mozilla.org/en-US/docs/Web/API/Node/baseURI).
- `NodeRef::find` an experimental method to find all descendant elements of a node that match a given path. It is much faster than `Selection::select` method.

### Changed

- `Selection`'s internal code changes aimed at reducing calls to `RefCell::borrow` and `RefCell::borrow_mut`.
- Internal code changes in `Matches` aimed at increasing selection performance.

## [0.11.0] - 2024-12-10

### Added
- Implemented the `atomic` feature which switches `NodeData` from using `StrTendril` to `Tendril<tendril::fmt::UTF8, tendril::Atomic>`.
This allows `NodeData` and all ascending structures, including `Document`, to implement the `Send` trait.
- Implemented `Selection::set_text` method, which sets the content of each node in the selection to specified content.
- Implemented `NodeRef::insert_siblings_after` method, which allows inserting a node and its siblings after the selected node.
- Implemented `NodeRef::before_html` method, which allows inserting contents of an HTML fragment before the selected node.
`Selection::before_html` does the same thing for the **every** node inside selection.
- Implemented `NodeRef::after_html` method, which allows inserting contents of an HTML fragment after the selected node.
`Selection::after_html` does the same thing for the **every** node inside selection.
- Implemented `Selection::prepend_selection` method, which prepends nodes from another selection to the nodes in the current selection.

### Changed
- Internal code changes aimed at reducing calls to `RefCell::borrow` and `RefCell::borrow_mut`.


## [0.10.0] - 2024-11-25

### Changed

- `NodeRef::append_prev_sibling` is deprecated, please use `NodeRef::insert_before` instead.
- `NodeRef::append_prev_siblings` is deprecated, please use `NodeRef::insert_siblings_before` instead.
- `Tree::append_prev_sibling_of` is deprecated, please use `Tree::insert_before_of` instead.
- `Document::from` and `Document::fragment` now call `html5ever::parse_document` with the `tree_builder` option `scripting_enabled` set to `false`.
This allows querying into the `noscript` element.

### Added
- Implemented `Ord` trait for `NodeId`
- Implemented `NodeRef::insert_after` method, which allows to insert a node after the selected node.
- Implemented `NodeRef::descendants_it` method, which allows iterating over all descendants of a node.
- Implemented `NodeRef::descendants` method, which returns a vector of all descendants of a node.
- Implemented `NodeRef::normalize` method, which merges adjacent text nodes and removes empty text nodes.
`Document::normalize` does the same thing, but across all the document.

### Fixed
- `Document::text` method now returns the text content, whereas previously it returned an empty string.

## [0.9.1] - 2024-11-10

### Fixed
- Hide visibility of `Tree::nodes`, which was accidentally exposed in the previous version.


## [0.9.0] - 2024-11-09

### Changed

- Using `Tree::merge_with_fn` instead of `Tree::merge` to reduce code duplication.
- `Tree::child_ids_of_it` now require `rev` argument. Set `true` to iterate children in reverse order.
- `NodeRef::children_it` now require `rev` argument. Set `true` to iterate children in reverse order.
- Improved internal logic of `Selection::append_selection` and `Selection::replace_with_selection`.

### Added
- Introduced new `NodeRef::prepend_child` method, that inserts a child at the beginning of node content.
- Introduced new `NodeRef::prepend_children` method, that inserts a child and its siblings at the beginning of the node content.
- Introduced new `NodeRef::prepend_html` method, that parses html string and inserts its parsed nodes at the beginning of the node content.
- Introduced new `Selection::prepend_html` method, which parses an HTML string and inserts its parsed nodes at the beginning of the content of all matched nodes.
- Introduced new selection methods: `Selection::add_selection`, `Selection:add_matcher`, `Selection::add` and `Selection::try_add` to extend current selection with other selections.

### Fixed
- Fixed `Selection::append_selection` to work with selections with multiple nodes and selections from another tree.
- Fixed `Selection::replace_with_selection` to work with selections with multiple nodes and selections from another tree.
- Fixed `Node::append_child`, `Node::append_children`, `Node::prepend_child`, and `Node::prepend_children`: these methods now internally remove the child/children from their previous parent node before attachment.
- Critical fix for `NodeRef::first_element_child`: Previously, due to a logic error, the method checked the node itself instead of its child nodes. This could have caused:
  - Incorrect element selection in DOM traversal
  - Unexpected behavior in code relying on first element child detection
  - Note: Code that depends on this method's behavior should be reviewed after upgrading

## [0.8.0] - 2024-11-03

### Changed
- Simplified `Node::has_text`.
- Replaced generic types with the concrete type `NodeData`, simplifying code and improving readability without affecting the public API.
- Replaced implementations for `Node` with implementations for `NodeRef`. `Node` is just an alias for `NodeRef`.
- Simplified internal logic of `Selection::replace_with_html`, `Selection::set_html`,
`Selection::append_html`, `Node::set_html`, `Node::append_html`, and `Node::replace_with_html` by using `Tree::merge`.

### Added
- Added `Selection::filter` , `Selection::filter_matcher` and `Selection::try_filter` methods that filter a current selection.
- Added `Selection::filter_selection` method that filters a current selection with another selection.
- Added `NodeRef::replace_with` method that allows to replace a node with another one.
- Added `NodeRef::replace_with_html` method that allows to replace a node with a new node created from the given HTML.
- Added `NodeIdProver` trait and implementations for `NodeRef` and `Node`. Which allows to call some node functions with a `&NodeRef` and `&NodeId`.
Previously these functions required `NodeId` as a parameter.
- Added a new pseudo-class `:only-text` that allows selecting a node with no child elements except a single **text** child node.
- Added the `NodeRef::set_text` method, which sets the text content of a node, replacing any existing content.
- Added `NodeRef::append_prev_siblings` method, which allows to prepend other nodes and their siblings before the selected node.

### Fixed
- Fixed `<NodeRef<'a> as selectors::Element>::is_empty` to correctly handle line breaks, whitespace, and ensure only elements pass the check.

### Removed
- Removed `Tree::append_children_from_another_tree` method.
- Removed `Tree::append_prev_siblings_from_another_tree` method.
- Removed `Node::append_children_from_another_tree` method.
- Removed `Node::append_prev_siblings_from_another_tree` method.

## [0.7.0] - 2024-10-27

### Changed
- Exposed `Matcher::match_element` since it can be useful outside the crate.
- Changed `impl<'a> selectors::Element for Node<'a>::opaque` to work with `:has` pseudo-element from `selectors` crate.
- Switched to `:has` implementation from `selectors` crate.
- Internal changes due to switch to `selectors` v0.26.0 switch.
- `Selection` methods that required `&mut` now doesn't require `&mut`, finally.
- Improve performance for `Document::from`, `Selection::select` and others.
- Switched from using `rustc-hash` to `foldhash`.

### Added
- Added `Node::ancestors` method, that allows to get all or limited number of ancestors of a node.
- Added `From<Vec<NodeRef<'a, NodeData>>> for Selection<'a>`
- Enable support for `:is()` and `:where()` pseudo-classes.
- Added `Node::element_children` method that returns children nodes, that are `node_data::Element`s.
- Added `Node::children_it` method that returns an iterator over children nodes.
- Added `Node::ancestors_it` method that returns an iterator over ancestors nodes.
- Added `Tree:child_ids_of` and `Tree:child_ids_of_it` methods that returns ids of the child nodes as vec and as iterator respectively.
- Added `Tree:ancestor_ids_of` and `Tree:ancestor_ids_of_it` methods that returns ids of the ancestor nodes as vec and as iterator respectively.
- Added `Node::immediate_text` method returns text of the node without it's descendants.
`Selection::immediate_text` does the same thing for the **every** node inside selection.

## [0.6.0] - 2024-10-19

### Changed
- Exposed `Document::tree`.
- `Selection` methods that required `&mut` now doesn't require `&mut`.
- Changed the project structure, now modules are divided based on the `struct` implementations.

### Added
- Added `Node::append_html` and `Node::set_html` methods for creating children nodes of a single selected node.
- Added `Tree<NodeData>::new_element`, an easy way to create an empty element with a given name.
- Added `NodeRef::last_child`.
- Added `Node::has_attr` method, which returns `true` if an attribute exists on the node element.
`Selection::has_attr` does the same thing for the **first** node inside selection.
- Added `Node::remove_all_attrs` method for removing all attributes of a node.
`Selection::remove_all_attrs` does the same thing for the **every** node inside selection.
- Added `Node::remove_attrs` method, a convenient way to remove multiple attributes from the node element.
`Selection::remove_attrs` does the same thing for the **every** node inside selection.
- Added `Node::rename` method, which allows to change node's name.
`Selection::rename` does the same thing for the **every** node inside selection.


## [0.5.0] - 2024-10-10

### Added
- Added `select_single_matcher` and `select_single` methods for `Document` and `Selection`.
- Added `Document::fragment` which allows to create a document fragment.

### Changed
- Update documentation
- *A small breaking change*: `From` implementation for `Document`, now it is based on `Into<StrTendril>` and because of that, previous `From<&String>` implementation will not work anymore (they are in config). If your code consumes `&String`, you should use `String::as_str()` instead.
- Refactored the code (`NodeData::Element`).

## [0.4.2] - 2024-10-05

### Removed
- Removed a `readability` examples and related dev-dependencies.

### Added
- Added `Selection::inner_html`, `Selection::try_html`, and `Selection::try_inner` methods.
- Added more examples and doc-tests.

### Changed
- Improved the documentation.

## [0.4.1] - 2024-10-04

### Fixed
- Fixed `Iterator::next` for `Matches`

### Added
- Added doc-tests

## [0.4.0] - 2024-10-01

### Changed
- Update dependencies.
- Refactor code due to major changes in html5ever 0.29.0


## [0.3.6] - 2024-07-19

### Changed
- Update dependencies.

## [0.3.5] - 2024-04-04

### Changed
- Update dependencies.

## [0.3.4] - 2024-02-17

### Added
- Add support for `:has-text` and `:contains` pseudo-classes, which allow to search elements by their text contents. Some example are [here](./tests/pseudo-class.rs).

## [0.3.3] - 2024-02-10

### Fixed
- Fix `:has` selector name comparison. Previously `:has` behavior worked, even if pseudo-class just started from `:has`.

## [0.3.2] - 2024-01-19

### Added

- add `InnerNode<NodeData>.is_comment`.

### Changed

- expose `dom_tree::NodeData`.
- minor adjustments.
- revise `matcher::Matcher` usage, now `selection::Selection`'s underlying `select` methods uses `matcher::Matcher` reference if it possible.
- `css::CssString` now wraps `String` instead of `StrTendril`. Because `StrTendril` can't be shared between multiple threads without mutex.

## [0.3.1] - 2024-01-03

### Changed

- Minor refactoring.

### Fixed

- Fix spelling.

## [0.3.0] - 2023-12-31

### Changed

- Refactor dom_tree.rs -- remove internal macro, revise some functions for better performance.
- Improve performance for some functions inside, traversal.rs (switching from  hashmaps to vecs).
- Add optional feature `hashbrown` -- which replace standard `HashSet` and `HashMap` with it's own implementation.

## [0.2.1] - 2023-12-30

### Changed

- `CssString` now wraps a `StrTendril` instead of a `String`.
- Use `rustc_hash::FxHashSet` instead of `std::collections::HashSet`.
- Use `rustc_hash::FxHashMap` instead of `std::collections::HashMap`.

## [0.2.0] - 2023-12-26

### Changed

- Replace unsafe code with safe code.
