# Mordant Architecture

> **Version:** 0.13.0 (Python and Rust crates in lockstep)
> **Rust crate:** mordant v0.13.0, powered by the [rushdown](https://github.com/yuin/rushdown) Rust library by Yusuke Inuzuka (CommonMark 0.31.2 + GFM)
> **Bindings:** PyO3 0.29 (Python 3.11+)  
> **Tests:** 1288 Python tests plus the full Rust unit/integration/spec suite (all engines)

---

## 1. Overview

Mordant is a fast CommonMark + GFM Markdown parser and renderer — available as a native Rust library on [crates.io](https://crates.io/crates/mordant), powered by the [rushdown](https://github.com/yuin/rushdown) Rust library by Yusuke Inuzuka, and as Python bindings via `pip install mordant`. Both are built on the same core crate and share its version number. It provides:

- **Single-call parse + render:** `markdown_to_html("# Hello")`
- **AST access:** `parse("# Hello")` returns a `Document` with full tree traversal
- **YAML frontmatter:** Metadata extraction via `yaml-peg`
- **GFM support:** Tables, task lists, strikethrough (linkify disabled by default; enable with `GfmOptions.all()`)
- **Emoji support:** Shortcode-based emoji rendering (`:joy:`, `:heart:`, etc.)
- **Diagram support:** Mermaid diagram rendering from code blocks (server SVG / client ESM / hybrid, plus standalone Rust `render_mermaid_svg` with panic-safe error handling)
- **Footnote support:** PHP Markdown Extra style footnotes (`[^1]`, `[^named]`)
- **Lint engine:** 25 rules (MD001, MD009, MD012, MD024, MD025, MD040, MD042, MD045, MD047, MD010, MD018–MD021, MD030, MD031, MD032, MD033, MD034, MD036, MD037, MD038, MD039, MD041, MD043, MD044, MD046, MD048, MD049) with diagnostics, fix engine, config, and suppression
- **Batch API:** `lint_many()` / `fix_many()` for parallel file processing via `rayon`
- **Chunking engine:** `MarkdownChunker` — lazy, low-copy AST-based chunk iterator yielding **bare chunks** (no heading prefix), with `get_chunks()`, `get_all_chunks()`, `get_chunks_with_context()`, `get_bare_chunks()`, `ExtractedChunk` (with `block_type`/`start_offset`/`end_offset`), `get_delimiter()`, `compute_overlap_payloads()`
- **CLI:** `python -m mordant` with `--fix`, `--dry-run`, `--format` (human/json/github), `--config`, `--enable`, `--disable`
- **GIL release:** Parse, render, and batch lint/fix operations run without the GIL for multi-threaded parallelism
- **Syntax highlighting:** `Highlighter` class with `Attribute`/`Class` modes via syntect-assets (bat's syntaxes/themes)
- **Theme system:** `add_custom_theme()` for VSCode JSON and Sublime `.tmTheme` files (Rust also `register_custom_theme()` and prebuilt `register_syntect_theme()`); `list_themes()` and `list_syntaxes()` for introspection
- **Rule introspection:** `lint_rules()` returns `RuleMetadata` for all 25 lint rules
- **Document methods:** `doc.lint()` and `doc.fix()` for linting/fixing already-parsed documents
- **CJK line-break control:** Rust `html::Options::line_break_strategy` with `SimpleEastAsian`, `CssText3`, and `Custom` strategies

---

## 2. Repository Layout

```
mordant/                          # Monorepo: core Rust crate + Python bindings
├── src/                          # Core crate — parser, renderer, all engines
│   ├── lib.rs                    # Public API: markdown_to_html_string, new_markdown_to_html; cfg-gated engine modules
│   ├── ast.rs                    # Arena, NodeRef, KindData (24 node kinds)
│   ├── parser/                   # Block + inline parsers, extensions
│   ├── renderer/                 # HTML renderer, BuiltinNodesRenderer
│   ├── text.rs                   # Index, Value, Lines, BasicReader
│   ├── context.rs                # Type-safe KV store for parser/renderer
│   ├── scanner/                  # re2c-generated scanners (HTML, URLs, etc.)
│   ├── error.rs                  # Error types
│   ├── meta.rs                   # [meta] YAML frontmatter parser extension + tests
│   ├── emoji.rs                  # [emoji] Emoji shortcode inline parser + renderer + tests
│   ├── footnote.rs               # [footnotes] Footnote AST data + parser/renderer extensions
│   ├── linter.rs                 # [linter] 25 MD rules, fix engine (re-parse loop), config, suppressions + tests
│   ├── diagram.rs                # [diagram] Mermaid parser/renderer (server SVG / client ESM / hybrid), standalone render_mermaid_svg, shared panic-catching SVG helper
│   ├── mermaid_theme.rs          # [diagram] syntect → Mermaid theme derivation + tests
│   ├── chunker.rs                # [chunker] MarkdownChunker engine, TextSource (owned/mmap) + tests
│   ├── math.rs                   # [math] KaTeX rendering, fenced + inline math extensions + tests
│   ├── highlighter.rs            # [highlighter] syntect highlighting, process-global theme/syntax registries (RwLock), register_syntect_theme/register_custom_theme/custom syntax registration, detection + tests
│   └── vscode_theme.rs           # [highlighter] VSCode JSON/JSONC theme converter
├── Cargo.toml                    # Core crate: optional deps per feature (yaml-peg, katex-rs,
│                                 #   mermaid-rs-renderer, syntect, memmap2, ...)
│
mordant-py/                       # PyO3 Python bindings (thin shim layer over the core crate)
├── Cargo.toml                    # pyo3 0.29, mordant (path dep, all features), rayon, serde, serde_json
├── src/
│   ├── lib.rs                    # Module entry, markdown_to_html(), parse(), lint(), fix(), lint_many(), fix_many(), lint_rules(), GIL detach
│   ├── document.rs               # Document wrapper (Arena + source + root_ref), doc.lint(), doc.fix()
│   ├── node.rs                   # Node wrapper, kind-specific properties (incl. emoji/diagram props)
│   ├── walker.rs                 # DFS/BFS AST walker
│   ├── options.rs                # ParseOptions, RenderOptions, GfmOptions, ArenaOptions
│   ├── errors.rs                 # MordantError Python exception type
│   ├── meta.rs                   # Shim: re-exports core mordant::meta
│   ├── emoji.rs                  # Shim: re-exports core mordant::emoji + PyEmoji option classes
│   ├── diagram.rs                # Shim: re-exports core mordant::diagram/mermaid_theme + PyDiagram option classes, wires the syntax-theme lookup
│   ├── linter.rs                 # Shim: Diagnostic/FixResult/LintConfig/LintOptions/RuleMetadata pyclasses + lint_many/fix_many (rayon batch)
│   ├── chunker.rs                # Shim: ExtractedChunk/MarkdownChunker pyclasses over core engine (GIL released for parsing)
│   ├── math.rs                   # Shim: render_math() pyfunction + MathRendererOptions pyclass
│   ├── highlighter.rs            # Shim: Highlighter/HighlightingMode pyclasses, add_custom_theme(), add_custom_syntax(), list_themes(), list_syntaxes(), detect_language(), theme_background() pyfunctions
│   ├── mermaid_theme.rs          # Shim: re-exports core mordant::mermaid_theme
│   ├── vscode_theme.rs           # Shim: re-exports core mordant::vscode_theme
│   └── themes.rs                 # Theme loading utilities
├── mordant/
│   ├── __init__.py               # Python re-exports: lint, fix, lint_many, fix_many, lint_rules, RuleMetadata, Diagnostic, FixResult, Highlighter, HighlightingMode, add_custom_theme, list_themes, list_syntaxes, Document, Node, Walker, MarkdownChunker
│   └── __main__.py               # CLI: argparse, formatters (human/json/github), config loading, glob expansion, exit codes
├── mordant/themes/               # 21 embedded themes (.tmTheme + .json)
├── tests/
│   ├── test_core.py              # 14 tests: basic CommonMark rendering
│   ├── test_ast.py               # 61 tests: Document, Node, Walker, metadata
│   ├── test_gfm.py               # 9 tests: GFM extensions
│   ├── test_options.py           # 17 tests: options propagation
│   ├── test_meta.py              # 41 tests: YAML frontmatter + thematic break conflict
│   ├── test_emoji.py             # 29 tests: emoji rendering, blacklist, templates, AST access
│   ├── test_diagram.py           # 17 tests: Mermaid diagram rendering, options, AST access
│   ├── test_footnote.py          # 25 tests: Footnote rendering, options, AST access, interoperability
│   ├── test_commonmark_spec.py   # 652 spec cases: full CommonMark 0.31.2 spec
│   ├── test_lint.py              # 133 tests: 25 rules + fixer + config + CLI + batch API
│   ├── test_highlighting.py      # 18 tests: theme loading, Highlighter class, markdown highlighting, add_custom_theme, list_syntaxes
│   ├── test_vscode_theme.py      # 11 tests: VSCode JSON theme parsing, registration, highlighting, markdown rendering
│   └── test_chunker.py           # 37 tests: chunker iteration, heading context, file I/O, edge cases
└── benchmarks/                   # Performance benchmarks vs. python-markdown, mistune, markdown-it-py

pyproject/                        # Python package project (setuptools/pip install)
```

---

## 3. Rust Core (mordant) Architecture

### 3.1. Parsing Pipeline

```
Markdown String
    │
    ▼
┌──────────────┐
│ BasicReader   │  ──►  text::Reader<'a> trait
│ (line/pos)    │       • peek_byte(), peek_line_bytes()
└──────────────┘       • advance(), advance_line()
    │
    ▼
┌──────────────┐
│  Parser       │  ──►  parser::Parser
│  (blocks)     │       • parse(reader) → (Arena, NodeRef)
│               │       • add_block_parser() / add_inline_parser()
│  Phase 1:     │       • add_ast_transformer() (post-block/inline)
│  Block        │       • add_paragraph_transformer() (para → list/table)
│  Parsing      │
└──────────────┘
    │
    ▼
┌──────────────┐
│  Parser       │  ──►  parser::Parser::parse_block()
│  (inline)     │       • Walk each block's source lines
│               │       • Run inline parsers (code spans, links, etc.)
│  Phase 2:     │       • process_delimiters() for emphasis/strong
│  Inline       │
│  Parsing      │
└──────────────┘
    │
    ▼
┌──────────────┐
│  AST          │  ──►  ast::Arena + ast::NodeRef(root)
│  Transformers │       • Link reference resolution
│               │       • Paragraph→List/Table transforms
│               │       • Diagram code block → Diagram node
└──────────────┘
```

### 3.2. Rendering Pipeline

```
Arena + NodeRef(root)
    │
    ▼
┌──────────────┐
│  Renderer     │  ──►  renderer::html::Renderer<'r, W>
│  (AST walk)   │       • render(writer, source, arena, node_ref)
│               │       • WalkStatus: Continue / Stop / SkipChildren
└──────────────┘
    │
    ▼
┌──────────────┐
│  Builtin      │  ──►  BuiltinNodesRenderer<W>
│  Node Render  │       • render_paragraph() → "<p>...</p>"
│  (each kind)  │       • render_heading() → "<h1>...</h1>"
│               │       • render_link() → "<a href=...>...</a>"
│  24+ kinds    │       • render_image() → "<img ...>"
│               │       • render_code_block() → "<pre><code>...</code></pre>"
│               │       • render_table() → "<table><thead>...</thead>..."
│               │       • render_strikethrough() → "<del>...</del>"
│               │       • render_diagram() → "<div class=\"mermaid\"><svg>...</svg></div>" (server mode)
└──────────────┘
    │
    ▼
┌──────────────┐
│  Post-Render  │  ──►  DiagramPostRenderHook (injects Mermaid.js ESM script only in client/hybrid mode)
│  Hook         │       • Server mode: no script tag (diagrams rendered server-side, themed via render_with_options)
│               │       • Client/hybrid: injects mermaid.initialize(...) — native theme (`theme:'<name>'`) or derived (`theme:'base'` + themeVariables)
└──────────────┘
    │
    ▼
W: TextWrite (String by default)
```

### 3.3. Key Design Patterns

1. **Arena-based allocation** — All AST nodes live in an `Arena` (vector of `Option<Node>`), accessed by `NodeRef` (cell + id). Nodes are never freed individually; the arena is dropped after rendering.

2. **Source-indexed strings** — Text content is stored as `text::Index` (byte offsets into source) or `text::Value::String`. This avoids copying and enables fast access via `index.str(source)`.

3. **Trait-based extension** — Parsers and renderers are plugged in via `ParserExtension` / `RendererExtension` traits, enabling custom AST kinds, parsers, and renderers without modifying core code.

4. **Priority-based parser dispatch** — Block parsers are indexed by first byte (0–255) and priority. Inline parsers similarly indexed. This enables O(1) lookup for common triggers.

5. **NodeKindRegistry** — Dynamic registration of custom node kinds via `NodeKindRegistry::register<T>()`, returning a `NodeKindId` used for runtime type checking and downcasting.

6. **Context key-value store** — `Context` holds type-safe KV pairs (`ContextKey<T>`) for passing data between parser phases, hooks, and renderers (e.g., tight-list detection, custom ID generation, diagram presence tracking).

7. **Boundary-character trait** — `InlineChars` exposes the first and last visible characters of inline nodes and extension data, so line-break strategies and other consumers can inspect rendered boundaries without duplicating node-kind logic.

### 3.4. AST Node Kinds (28 total: 24 built-in + 4 extension)

| Kind | Type | Key Fields |
|------|------|------------|
| Document | block | `meta: Metadata` (YAML frontmatter) |
| Paragraph | block | source lines |
| Heading | block | `level: u8`, `heading_kind` (Atx/Setext) |
| ThematicBreak | block | — |
| CodeBlock | block | `info: Option<Value>`, `value: Lines`, `code_block_kind` |
| Blockquote | block | source lines |
| List | block | `marker: u8`, `is_tight: bool`, `start: u32`, `list_kind`, `marker_width` |
| ListItem | block | `offset: usize`, `task: Option<Task>` |
| HtmlBlock | block | `html_block_kind`, `value: Lines` |
| Text | inline | `value: Value`, `qualifiers: TextQualifier` |
| CodeSpan | inline | `value: CodeSpanValue` |
| Emphasis | inline | — |
| Strong | inline | — |
| Link | inline | `destination: Value`, `title: Option<MultilineValue>`, `link_kind`, `link_reference` |
| Image | inline | `destination: Value`, `title: Option<MultilineValue>`, `image_kind` |
| RawHtml | inline | `value: MultilineValue`, `raw_html_kind` |
| LinkReferenceDefinition | block | `label`, `destination`, `title` |
| Table | block | — |
| TableHeader | block | — |
| TableBody | block | — |
| TableRow | block | — |
| TableCell | block | `alignment: TableCellAlignment` |
| Strikethrough | inline | — |
| Diagram | block | `diagram_type: DiagramType`, `value: Lines` |
| FootnoteReference | inline | `label: Value`, `index: usize`, `ref_index: usize` |
| FootnoteDefinition | block | `label: Value`, `index: usize`, `references: Vec<usize>` |
| DefinitionList | block | — |
| DefinitionTerm | block | — |
| DefinitionDescription | block | — |
| FencedDiv | block | `fence_length: usize` |
| Extension | any | `Box<dyn ExtensionData>` |

### 3.5. Parser Options

| Option | Default | Description |
|--------|---------|-------------|
| `attributes` | false | Parse node attributes |
| `auto_heading_ids` | false | Auto-generate heading IDs |
| `without_default_parsers` | false | Disable default parsers |
| `arena` | `ArenaOptions` | Arena allocation settings (`initial_size: 1024`) |
| `escaped_space` | false | Treat `\` as space escape |
| `id_generator` | None | Custom node ID generator (`GenerateNodeId`) |
| `engines` | `Engines::default()` | Runtime engine switches (all compiled-in engines except highlighting) |
| `math_options` | `MathParserOptions` | Inline/block math options (`inline_math: true`, `display_math: true`) |

### 3.6. GFM Parser Options

| Option | Default | Description |
|--------|---------|-------------|
| `linkify` | `LinkifyOptions` | GFM autolink configuration |
| `linkify.allowed_protocols` | `["http","https","ftp","mailto"]` | Allowed URL protocols |
| `linkify.url_scanner` | default | URL detection function |
| `linkify.www_scanner` | default | www-prefixed URL detection |
| `linkify.email_scanner` | default | Email detection |

### 3.7. HTML Renderer Options

| Option | Default | Description |
|--------|---------|-------------|
| `hard_wraps` | false | Soft line breaks → `<br>` |
| `xhtml` | false | XHTML style (`<br />`) |
| `allows_unsafe` | false | Allow raw HTML, unsafe link destinations, and unsafe extension attributes (`style`, `srcdoc`, dangerous URL values) |
| `escaped_space` | false | Don't render backslash-escaped space |
| `engines` | `Engines::default()` | Runtime engine switches (all compiled-in engines except highlighting) |
| `attribute_filters` | `Option<Rc<AttributeFilters>>` | Filters for rendering node attributes (per-kind `AsciiWordSet`) |
| `line_break_strategy` | None | Soft-line-break policy: `SimpleEastAsian`, `CssText3`, or `Custom(SoftLineBreakFn)`; `hard_wraps` takes precedence |

**Soft line-break strategies.** When `line_break_strategy` is set, the HTML renderer calls its `soft_line_break(last, first)` decision for each soft break, where `last`/`first` come from neighboring inline nodes' `InlineChars` boundaries. `SimpleEastAsian` suppresses a break between two East Asian wide characters, `CssText3` follows CSS Text Module Level 3 with CJK enhancements, and `Custom` delegates to a user function. Rendering falls back to normal newline output when unset.

**New in 0.12:** parser caching, simple-link fast path, unified linkify scanning, and deep-nesting optimizations; chunker source-offset sorting and range guards; and dependency updates listed in §11.1.

**New in 0.13:** Rust `highlighter::register_syntect_theme(name, theme)` inserts or replaces a prebuilt `syntect::highlighting::Theme` in the process-global `RwLock`-protected theme registry, immediately available to resolve/highlighting functions, themed HTML rendering, and Mermaid theme derivation. Rust `diagram::render_mermaid_svg(source, theme)` returns a bare `<svg>...</svg>` document (optionally deriving Mermaid colors from a Syntect theme) and converts renderer failures and panics into descriptive `Err` values. The diagram HTML renderer's server and hybrid modes now share the same internal panic-catching SVG helper, falling back safely to `<pre class="mermaid">` instead of unwinding.

**Diagram theming.** `DiagramHtmlRendererOptions(theme="<name>")` derives Mermaid colors from a code-highlighting (syntect) theme. The name resolves as a union: built-in mermaid presets (`modern`/`mermaid_default`/`dark`/`forest`/`neutral`) are used natively; any syntect theme is derived into a custom `base` theme (`derive_mermaid_theme` in `mermaid_theme.rs`). A `theme=` kwarg on `markdown_to_html` fans out to both code highlighting and diagrams, with explicit per-param args taking precedence. An explicit `engines=` set is authoritative for enablement: legacy `theme=` enables highlighting only when no explicit engine set was supplied.

### 3.8. Parser Priority Constants

| Constant | Value | Parser |
|----------|-------|--------|
| `PRIORITY_SETTEXT_HEADING` | 100 | SetextHeadingParser |
| `PRIORITY_THEMATIC_BREAK` | 200 | ThematicBreakParser |
| `PRIORITY_LIST` | 300 | ListParser |
| `PRIORITY_LIST_ITEM` | 400 | ListItemParser |
| `PRIORITY_INDENTED_CODE_BLOCK` | 500 | IndentedCodeBlockParser |
| `PRIORITY_ATX_HEADING` | 600 | AtxHeadingParser |
| `PRIORITY_FENCED_CODE_BLOCK` | 700 | FencedCodeBlockParser |
| `PRIORITY_BLOCKQUOTE` | 800 | BlockquoteParser |
| `PRIORITY_HTML_BLOCK` | 900 | HtmlBlockParser |
| `PRIORITY_PARAGRAPH` | 1000 | ParagraphParser |
| `PRIORITY_CODE_SPAN` | 100 | CodeSpanParser |
| `PRIORITY_LINK` | 200 | LinkParser |
| `PRIORITY_AUTO_LINK` | 300 | AutoLinkParser |
| `PRIORITY_RAW_HTML` | 400 | RawHtmlParser |
| `PRIORITY_EMPHASIS` | 500 | EmphasisParser |

### 3.9. GFM Extension Functions

| Function | Description |
|----------|-------------|
| `gfm(options: GfmOptions)` | Full GFM (tables + linkify + strikethrough + task lists) |
| `gfm_table()` | GFM tables only |
| `gfm_linkify(options: LinkifyOptions)` | GFM autolink only |
| `gfm_strikethrough()` | GFM strikethrough only |
| `gfm_task_list_item()` | GFM task list items only |

### 3.10. Parser Struct

| Method | Description |
|--------|-------------|
| `Parser::with_options(opts)` | Create parser with options |
| `Parser::with_extensions(opts, ext)` | Create parser with extension |
| `add_block_parser<T, O, R, F>(f, copt, priority)` | Register a block parser |
| `add_inline_parser<T, O, R, F>(f, copt, priority)` | Register an inline parser |
| `add_ast_transformer<T, O, R, F>(f, copt, priority)` | Register an AST transformer |
| `add_paragraph_transformer<T, O, R, F>(f, copt, priority)` | Register a paragraph transformer |
| `parse(reader)` | Parse → `(Arena, NodeRef)` |

---

## 4. Python Bindings Architecture

### 4.1. Module Structure

The bindings are a thin shim layer: every engine lives in the core crate behind
a cargo feature; each binding module re-exports its engine and keeps only the
PyO3 surface (pyclasses, pyfunctions, GIL handling).

```
mordant-py/src/
├── lib.rs          # PyO3 module entry, core API, GIL detach logic
├── document.rs     # Document wrapper (Arena + source + root_ref)
├── node.rs         # Node wrapper, kind-specific properties (incl. emoji/diagram props)
├── walker.rs       # DFS/BFS AST walker
├── options.rs      # ParseOptions, RenderOptions, GfmOptions, ArenaOptions
├── errors.rs       # MordantError Python exception
├── meta.rs         # Shim → core mordant::meta
├── emoji.rs        # Shim → core mordant::emoji + option pyclasses
├── footnote.rs     # Shim → core mordant::footnote + option pyclasses
├── diagram.rs      # Shim → core mordant::diagram + option pyclasses, theme-lookup wiring
├── chunker.rs      # Shim → core mordant::chunker (ExtractedChunk/MarkdownChunker pyclasses)
├── math.rs         # Shim → core mordant::math (render_math pyfunction, options pyclass)
├── linter.rs       # Shim → core mordant::linter (Diagnostic/FixResult/LintOptions/RuleMetadata,
│                   #   LintConfig Deref wrapper, rayon batch helpers)
└── highlighter.rs  # Shim → core mordant::highlighter (Highlighter pyclass, theme pyfunctions)
```

### 4.2. Module Registration

The `mordant` module (via `#[pymodule]`) registers:

| Class | Source |
|-------|--------|
| `ParseOptions` | `options.rs` |
| `RenderOptions` | `options.rs` |
| `GfmOptions` | `options.rs` |
| `GfmFeature` | `options.rs` |
| `ArenaOptions` | `options.rs` |
| `LintOptions` | `linter.rs` |
| `LintConfig` | `linter.rs` |
| `RuleParams` | `linter.rs` |
| `RuleMetadata` | `linter.rs` |
| `Diagnostic` | `linter.rs` |
| `FixResult` | `linter.rs` |
| `EmojiParserOptions` | `emoji.rs` |
| `EmojiHtmlRendererOptions` | `emoji.rs` |
| `DiagramParserOptions` | `diagram.rs` |
| `DiagramHtmlRendererOptions` | `diagram.rs` |
| `FootnoteHtmlRendererOptions` | `footnote.rs` |
| `Highlighter` | `highlighter.rs` |
| `HighlightingMode` | `highlighter.rs` |
| `ExtractedChunk` | `chunker.rs` |
| `MarkdownChunker` | `chunker.rs` |
| `Document` | `document.rs` |
| `Node` | `node.rs` |
| `Walker` | `walker.rs` |

| Function | Source |
|----------|--------|
| `markdown_to_html(source, gfm, parse_opts, render_opts, emoji_parse_opts, emoji_render_opts, diagram_parse_opts, diagram_render_opts, footnote_render_opts, highlighting_theme, highlighting_mode, theme)` | `lib.rs` |
| `parse(source, gfm, parse_opts, emoji_opts, diagram_opts)` | `lib.rs` |
| `lint(source, gfm, parse_opts, emoji_opts, diagram_opts, lint_opts, lint_config)` | `lib.rs` |
| `fix(source, gfm, parse_opts, emoji_opts, diagram_opts, lint_opts, default_language, lint_config)` | `lib.rs` |
| `lint_rules()` | `lib.rs` |
| `lint_many(files, lint_config)` | `lib.rs` |
| `fix_many(files, lint_config, default_language)` | `lib.rs` |
| `add_custom_theme(name, content)` | `highlighter.rs` |
| `add_custom_syntax(content, name)` | `highlighter.rs` |
| `list_themes()` | `highlighter.rs` |
| `list_syntaxes()` | `highlighter.rs` |
| `detect_language(code)` | `highlighter.rs` |
| `theme_background(name)` | `highlighter.rs` |
| `render_math(latex, display, output)` | `math.rs` |

### 4.3. GIL Management

Parse and render operations release the GIL via `Python::detach()`:

```rust
// In lib.rs — markdown_to_html()
py.detach(move || {
    parse_and_render(source, gfm, &parse_cfg, &render_cfg)
}).map_err(|e| pyo3::exceptions::PyValueError::new_err(e))

// In lib.rs — parse()
let (arena, root_ref) = py.detach(move || {
    parse_only(source, gfm, &parse_cfg)
});
```

This enables true parallelism across threads: mordant scales ~4.0x linearly with thread count, while pure-Python parsers show ~1.1x (GIL-bound).

### 4.4. Internal Build Functions (lib.rs)

| Function | Description |
|----------|-------------|
| `build_parser(gfm, parse_cfg)` | Constructs `mordant::parser::Parser` with options + meta + emoji + diagram + math + GFM extensions |
| `build_renderer(render_cfg)` | Constructs `mordant::renderer::html::Renderer` with render options + emoji + diagram + math + footnote extensions |
| `parse_and_render(source, gfm, parse_cfg, render_cfg)` | Parse + render to HTML string (runs without GIL) |
| `parse_only(source, gfm, parse_cfg)` | Parse only, returns `(Arena, NodeRef)` (runs without GIL) |
| `parse_config_from(parse_opts, emoji_opts, diagram_opts)` | Build `ParseConfig` from Python option objects |

### 4.5. Memory Model

```
Document (Python object)
├── arena: Rc<RefCell<Arena>>    # Shared arena via Rc for Node/Walker sharing
├── source: Rc<str>              # Shared source string (refcount bump, no deep copy)
└── root_ref: NodeRef            # Root of AST tree

Node (Python object)
├── arena: Rc<RefCell<Arena>>    # Shared reference to same arena
├── node_ref: NodeRef            # Pointer into arena
└── source: Rc<str>              # Shared source string (refcount bump on navigation)

Walker (Python object)
├── arena: Rc<RefCell<Arena>>    # Shared reference to same arena
├── source: Rc<str>              # Shared source string (refcount bump)
├── mode: String                 # "depth" or "breadth"
├── stack: Vec<NodeRef>          # DFS stack
└── queue: Vec<NodeRef>          # BFS queue

MarkdownChunker (Python object)
├── source: String               # Owned source string
├── nodes: Vec<NodeInfo>         # (block_type, start, end) for top-level nodes
├── index: usize                 # Current iteration position
└── current_header: Option<(usize, usize)>  # Byte range of last heading context

ExtractedChunk (Python object)
├── text: String                 # Block content (trim_end applied)
├── block_type: BlockType        # Heading, Paragraph, CodeBlock, List, Table, Blockquote, Diagram, Other
├── start_offset: usize          # Byte offset in source (inclusive)
└── end_offset: usize            # Byte offset in source (exclusive)

BlockType (Rust enum, exposed via ExtractedChunk.block_type)
├── Heading
├── Paragraph
├── CodeBlock
├── List
├── Table
├── Blockquote
├── Diagram
└── Other
```

`source` is shared via `Rc<str>` across all three classes. Every `Node` created during navigation or walking bumps the refcount instead of deep-copying the source. When `Document` is garbage-collected, the `Rc` reference count drops to 0, freeing the Arena and all AST nodes.

### 4.6. Plain-Rust Config Structs

Options are converted to plain-Rust structs before GIL detach:

```rust
#[derive(Clone)]
struct ParseConfig {
    attributes: bool,
    auto_heading_ids: bool,
    escaped_space: bool,
    meta_table: bool,
    engines: Engines,
    emoji_options: EmojiParserOptions,
    diagram_options: DiagramParserOptions,
    math_options: MathParserOptions,
}

#[derive(Clone)]
struct RenderConfig {
    hard_wraps: bool,
    xhtml: bool,
    allows_unsafe: bool,
    escaped_space: bool,
    engines: Engines,
    emoji_options: EmojiHtmlRendererOptions,
    diagram_options: DiagramHtmlRendererOptions,
    footnote_options: FootnoteHtmlRendererOptions,
    math_options: MathRendererOptions,
    math_inline_options: MathInlineRendererOptions,
    highlighting_options: Option<HighlightingRendererOptions>,
}
```

These are `Send` and have no Python references, so they are safe to use inside `py.detach()`.

---

## 5. Python Binding Classes

### 5.1. ParseOptions

| Field | Type | Default | Description |
|-------|------|---------|-------------|
| `smart` | bool | false | Smart parsing mode |
| `attributes` | bool | false | Parse node attributes |
| `auto_heading_ids` | bool | false | Auto-generate heading IDs |
| `escaped_space` | bool | false | Treat `\` as space escape |
| `meta_table` | bool | false | Enable YAML frontmatter (`meta.rs`) |
| `engines` | `Engines` | `Engines::default()` | Runtime engine switches; shared with the renderer unless explicitly set |

### 5.2. RenderOptions

| Field | Type | Default | Description |
|-------|------|---------|-------------|
| `hard_wraps` | bool | false | Soft line breaks → `<br>` |
| `xhtml` | bool | false | XHTML style (`<br />`) |
| `allows_unsafe` | bool | false | Allow raw HTML, unsafe destinations, and unsafe extension attributes (`style`, `srcdoc`, dangerous URL values) |
| `escaped_space` | bool | false | Don't render backslash-escaped space |
| `engines` | `Engines` | inherited / `Engines::default()` | Runtime engine switches; a set supplied here or on `ParseOptions` is used for both sides |
| `emoji` | `EmojiHtmlRendererOptions` | None | Emoji renderer options |
| `diagram` | `DiagramHtmlRendererOptions` | None | Mermaid diagram renderer options |
| `footnote` | `FootnoteHtmlRendererOptions` | None | Footnote renderer options |
| `math` | `MathRendererOptions` | None | Math renderer options |
| `highlighter` | `HighlighterOptions` | None | Syntax highlighting options; implies the highlighter engine unless an explicit engine set disables it |

Nested options are stored as shared Python objects, so in-place mutation
(`opts.highlighter.theme = ...`) is reflected in later calls. Legacy top-level
kwargs remain accepted as deprecated overrides; removal is planned for a future release.

### 5.3. GfmOptions

```python
import mordant

# Default: tables + strikethrough + task lists (linkify disabled)
opts = mordant.GfmOptions()
opts.has(mordant.GfmFeature.Table)        # True
opts.has(mordant.GfmFeature.Strikethrough) # True
opts.has(mordant.GfmFeature.TaskList)      # True
opts.has(mordant.GfmFeature.Linkify)       # False

# All features (including linkify)
opts = mordant.GfmOptions.all()

# None
opts = mordant.GfmOptions.none()

# Granular feature selection
opts = mordant.GfmOptions(features=[
    mordant.GfmFeature.Table,
    mordant.GfmFeature.Strikethrough,
])
```

| Classmethod | Description |
|-------------|-------------|
| `GfmOptions.all()` | Enable all features (tables, strikethrough, task lists, linkify) |
| `GfmOptions.none()` | Disable all GFM features |
| `GfmOptions(features=[...])` | Enable specific features |

| Attribute/Method | Return Type | Description |
|------------------|-------------|-------------|
| `features` | `list[GfmFeature]` | Enabled GFM feature list |
| `has(feature)` | `bool` | Check if a specific feature is enabled |

### 5.3.1. GfmFeature Enum

| Value | Description |
|-------|-------------|
| `GfmFeature.Table` | GFM tables |
| `GfmFeature.Strikethrough` | GFM strikethrough (`~~text~~`) |
| `GfmFeature.TaskList` | GFM task list items (`- [ ]`) |
| `GfmFeature.Linkify` | GFM autolink (auto-convert URLs) |

### 5.4. render_math() — Standalone Math Rendering

```python
import mordant

# Standalone math rendering (no parse/render options needed)
result = mordant.render_math(r"\int_0^\infty e^{-x^2} dx", display=True, output="both")
```

```python
import mordant

# Parse options for math
parse_opts = mordant.ParseOptions()

# Render options for math
render_opts = mordant.RenderOptions()

# Standalone math rendering
result = mordant.render_math(r"\int_0^\infty e^{-x^2} dx", display=True, output="both")
```

| Function | Return Type | Description |
|----------|-------------|-------------|
| `render_math(latex, display=False, output="both")` | `str` | Render LaTeX to KaTeX markup (GIL released) |

| Parameter | Type | Default | Description |
|-----------|------|---------|-------------|
| `latex` | `str` | — | LaTeX expression to render |
| `display` | `bool` | `False` | `True` for display mode (`$$...$$`), `False` for inline (`$...$`) |
| `output` | `str` | `"both"` | Output format: `"both"` (HTML+MathML), `"html"`, or `"mathml"` |

**Output formats:**

| Format | Description | Requires |
|--------|-------------|----------|
| `"both"` (default) | Styled HTML + MathML | KaTeX CSS + web fonts |
| `"html"` | Styled HTML only | KaTeX CSS + web fonts |
| `"mathml"` | Semantic MathML only | MathML-capable browser |

### 5.5. ArenaOptions

| Field | Type | Default | Description |
|-------|------|---------|-------------|
| `initial_size` | usize | 1024 | Initial arena capacity |

### 5.5. Document

| Attribute/Method | Return Type | Description |
|------------------|-------------|-------------|
| `source` | str | Raw markdown source string |
| `kind` | str | Always `"Document"` |
| `type` | str | Always `"block"` |
| `children` | list[Node] | Direct child nodes |
| `metadata` | dict | YAML frontmatter as dict (raises `ValueError` on parse error) |
| `text` | str | Concatenated text of all children |
| `walk(mode)` | Walker | Create DFS/BFS walker (`"depth"` or `"breadth"`) |
| `__repr__()` | str | `"<Document source_len=N>"` |

### 5.6. Node

| Attribute/Method | Return Type | Description |
|------------------|-------------|-------------|
| `kind` | str | Node kind name (e.g. `"Heading"`, `"Paragraph"`, `"Text"`, `"Diagram"`) |
| `type` | str | `"block"` or `"inline"` |
| `parent` | Node\|None | Parent node, or None for document root |
| `children` | list[Node] | Child nodes |
| `next_sibling` | Node\|None | Next sibling, or None |
| `previous_sibling` | Node\|None | Previous sibling, or None |
| `has_children` | bool | True if node has children |
| `text` | str | Resolved text content (recursive) |
| `attributes` | dict | HTML attributes as dict |
| `level` | int\|None | Heading level (1-6) for Heading nodes |
| `destination` | str\|None | Link/image destination URL |
| `title` | str\|None | Link/image title |
| `language` | str\|None | Code block language |
| `code` | str | Code block content |
| `alignment` | str\|None | Table cell alignment (`"left"`, `"center"`, `"right"`, `"none"`) |
| `is_tight` | bool\|None | List tightness (no blank lines between items) |
| `start` | int\|None | Ordered list starting number (0 for unordered) |
| `marker` | str\|None | List marker character (`'-'`, `'+'`, `'.'`, `')'`) |
| `is_task` | bool\|None | Whether list item is a task list item |
| `task_status` | str\|None | Task status (`"active"` or `"completed"`) |
| `line` | int\|None | Source line number (0-indexed) |
| `emoji` | str\|None | Unicode emoji character for emoji nodes |
| `shortcode` | str\|None | Shortcode name for emoji nodes (e.g. `"joy"`) |
| `name` | str\|None | Full name for emoji nodes (e.g. `"grinning face with smiling eyes"`) |
| `diagram_type` | str\|None | Diagram type for diagram nodes (e.g. `"mermaid"`) |
| `diagram_value` | str | Diagram source content for diagram nodes |
| `footnote_label` | str\|None | Footnote label for `FootnoteReference`/`FootnoteDefinition` nodes |
| `footnote_index` | int\|None | Footnote index (1-based) for `FootnoteReference`/`FootnoteDefinition` nodes |
| `footnote_references` | list[int]\|None | List of reference indices for `FootnoteDefinition` nodes |
| `__repr__()` | str | `"<Node kind=N ref=R>"` |

### 5.7. Walker

| Method | Return Type | Description |
|--------|-------------|-------------|
| `__iter__()` | Walker | Returns self (iterator protocol) |
| `__next__()` | Node\|None | Next node in traversal order |

### 5.8. EmojiParserOptions

| Field | Type | Default | Description |
|-------|------|---------|-------------|
| `blacklist` | str\|None | None | Comma-separated shortcodes to ignore (e.g. `"joy,heart"`) |

```python
opts = mordant.EmojiParserOptions(blacklist="joy,heart")
html = mordant.markdown_to_html(":joy: :heart:", emoji_parse_opts=opts)
# ':joy:' passes through as-is (blacklisted)
# :heart: renders as ❤️
```

### 5.9. EmojiHtmlRendererOptions

| Field | Type | Default | Description |
|-------|------|---------|-------------|
| `template` | str\|None | None | Custom template: `{emoji}`, `{shortcode}`, `{name}` |

```python
opts = mordant.EmojiHtmlRendererOptions(template='<img src="https://cdn.example.com/{shortcode}.png" />')
html = mordant.markdown_to_html(":joy:", emoji_render_opts=opts)
# '<img src="https://cdn.example.com/joy.png" />'
```

### 5.10. DiagramParserOptions

| Field | Type | Default | Description |
|-------|------|---------|-------------|
| `mermaid_enabled` | bool | true | Enable/disable Mermaid diagram transformation |

```python
opts = mordant.DiagramParserOptions(mermaid_enabled=False)
html = mordant.markdown_to_html("```mermaid\ngraph LR\nA --- B\n```", diagram_parse_opts=opts)
# Renders as regular <pre><code>...</code></pre> (not a diagram)
```

### 5.11. DiagramHtmlRendererOptions

| Field | Type | Default | Description |
|-------|------|---------|-------------|
| `render_mode` | str | `"server"` | `"server"` (inline SVG, no CDN), `"client"` (legacy, Mermaid.js ESM), `"hybrid"` (try server, fallback to client) |
| `mermaid_url` | str\|None | `https://cdn.jsdelivr.net/npm/mermaid@latest/dist/mermaid.esm.min.mjs` | URL to Mermaid.js ESM module (client/hybrid only) |
| `theme` | str\|None | `None` | Theme name for the diagram. A syntect (code-highlighting) theme name derives Mermaid colors; a built-in mermaid name (`modern`/`dark`/`forest`/`neutral`) is used natively. `None` = legacy behavior |

```python
# Server mode (default): inline SVG, no CDN dependency
opts = mordant.DiagramHtmlRendererOptions(render_mode="server")
html = mordant.markdown_to_html("```mermaid\ngraph LR\nA --- B\n```", diagram_render_opts=opts)
# Output: <div class="mermaid"><svg>...</svg></div>

# Client mode (legacy): raw <pre> + script tag
opts = mordant.DiagramHtmlRendererOptions(render_mode="client")
html = mordant.markdown_to_html("```mermaid\ngraph LR\nA --- B\n```", diagram_render_opts=opts)
# Output: <pre class="mermaid">...</pre> + <script type="module">...</script>

# Custom CDN URL (only matters for client/hybrid fallback)
opts = mordant.DiagramHtmlRendererOptions(
    render_mode="hybrid",
    mermaid_url="https://cdn.example.com/mermaid.mjs"
)

# Themed diagram — color scheme derived from a code-highlighting theme
opts = mordant.DiagramHtmlRendererOptions(render_mode="server", theme="Dracula")
html = mordant.markdown_to_html("```mermaid\ngraph LR\nA --- B\n```", diagram_render_opts=opts)
# Server SVG uses Dracula's palette; client mode injects mermaid.initialize + themeVariables

# Single `theme=` kwarg themes BOTH code and diagrams
html = mordant.markdown_to_html("# T\n```mermaid\ngraph LR\nA---B\n```\n```python\nx=1\n```", theme="Dracula")
```

### 5.12. Highlighter

| Field | Type | Default | Description |
|-------|------|---------|-------------|
| `theme` | str | `"InspiredGitHub"` | Theme name for syntax highlighting |
| `mode` | str | `"Attribute"` | `"Attribute"` (inline `style`) or `"Class"` (CSS `class`) |

```python
hl = mordant.Highlighter(theme="Dracula", mode="Attribute")
html = hl.highlight("python", "def hello(): pass")
```

### 5.13. HighlightingMode

| Value | Description |
|-------|-------------|
| `Attribute` | Inline `style` attributes (default) |
| `Class` | CSS `class` attributes |

### 5.12. FootnoteHtmlRendererOptions

```python
import mordant

# Basic usage — footnotes are enabled by default (no parser options; disable via the engine flag)
md = "Text with footnote.[^1]\n\n[^1]: The footnote."
html = mordant.markdown_to_html(md)
# Contains <sup id="fnref:1"><a href="#fn:1" class="footnote-ref">1</a></sup>
# Contains <div class="footnotes" role="doc-endnotes"><ol><li id="fn:1">...</li></ol></div>
```

| Field | Type | Default | Description |
|-------|------|---------|-------------|
| `link_class` | `str` | `"footnote-ref"` | CSS class for footnote reference links |
| `backlink_class` | `str` | `"footnote-backref"` | CSS class for backlink (return to text) links |
| `backlink_html` | `str` | `"&#x21a9;&#xfe0e;"` | HTML for backlink character |
| `id_prefix` | `str\|None` | `None` | Prefix for footnote IDs |

```python
# Custom classes
opts = mordant.FootnoteHtmlRendererOptions(
    link_class="my-ref",
    backlink_class="my-back",
)
html = mordant.markdown_to_html("Text[^1]", footnote_render_opts=opts)
# class="my-ref" and class="my-back"

# Custom backlink
opts = mordant.FootnoteHtmlRendererOptions(backlink_html="↑ back")

# Custom ID prefix
opts = mordant.FootnoteHtmlRendererOptions(id_prefix="note-")
# id="note-fnref:1", href="#note-fn:1"
```

### 5.13. MordantError

| Attribute/Method | Return Type | Description |
|------------------|-------------|-------------|
| `message` | str | Error message |
| `__str__()` | str | Same as message |
### 5.14. MarkdownChunker

Lazy, low-copy chunking iterator over the mordant AST. Yields **bare chunks** (no heading prefix) as `str`. Headings update a "current header" context; body blocks are yielded without any prefix — OKF injects context at embed time.

| Constructor / Method | Return Type | Description |
|----------------------|-------------|-------------|
| `MarkdownChunker(text)` | — | Build from Python string. Parses immediately; GIL released during parsing. |
| `MarkdownChunker.from_file(path)` | — | Read `path`, validate UTF-8, own bytes as `String`. Safe path. |
| `MarkdownChunker.from_file_mmap(path)` | — | Zero-copy variant that memory-maps `path`. **Safety invariant:** caller MUST NOT modify/truncate the file while chunker is alive. |
| `__iter__()` | MarkdownChunker | Returns self (iterator protocol). |
| `__next__()` | str \| None | Advance to next block chunk (bare, no prefix), or `None` (→ `StopIteration`). |
| `current_header` | str \| None | Current heading context (last top-level heading seen), or `None`. |
| `node_count` | int | Number of top-level nodes extracted (with a source position). |
| `get_chunks()` | list[ExtractedChunk] | All body chunks as `ExtractedChunk` objects (no heading prefix, headings skipped). |
| `get_all_chunks()` | list[ExtractedChunk] | All chunks **including** headings as separate chunks with `block_type="Heading"`. |
| `get_chunks_with_context()` | list[ExtractedChunk] | Body chunks with heading prefix (e.g., `"# Title\n\nParagraph"`). |
| `get_bare_chunks()` | list[str] | All body chunks as bare `str` (equivalent to iterating the chunker). |
| `get_delimiter(prev, curr)` | str (static) | Type-aware delimiter for reconstruction: `List→List: "\n"`, `Blockquote→Blockquote: "\n> "`, else `"\n\n"`. |
| `compute_overlap_payloads(overlap_words)` | list[dict] | Overlap payloads for embedding: `{"chunk:0": "text", "chunk:1": "tail\n\nnext"}`. |

**Chunking behaviour:**

| Node Kind | Yielded? | Context Update |
|-----------|----------|----------------|
| Heading | No (not yielded by `__next__`) | Updates `current_header` |
| Paragraph | Yes | Bare chunk, no prefix |
| CodeBlock | Yes | Bare chunk, no prefix |
| List | Yes | Bare chunk, no prefix |
| Table | Yes | Bare chunk, no prefix |
| Blockquote | Yes | Bare chunk, no prefix |
| Diagram | Yes | Bare chunk, no prefix |
| ThematicBreak / HtmlBlock / LinkRefDef | No (skipped) | Does NOT reset heading context |

**ExtractedChunk** — returned by `get_chunks()`, `get_all_chunks()`, `get_chunks_with_context()`:

| Property | Type | Description |
|----------|------|-------------|
| `text` | str | Block content (trim_end applied) |
| `block_type` | str | One of: `"Heading"`, `"Paragraph"`, `"CodeBlock"`, `"List"`, `"Table"`, `"Blockquote"`, `"Diagram"`, `"Other"` |
| `start_offset` | int | Byte offset in original source (inclusive) |
| `end_offset` | int | Byte offset in original source (exclusive) |

**Memory model:** The `Arena` is dropped immediately after extraction; only `(block_type, start, end)` is retained. Peak memory ≈ source + ~24 bytes per top-level node.

**Example — bare chunks (no heading prefix):**

```python
chunker = mordant.MarkdownChunker("# Section\n\nPara one\n\n## Sub\n\nPara two")
chunks = list(chunker)
# chunks[0] == "Para one"          ← bare, no heading prefix
# chunks[1] == "Para two"          ← bare, no heading prefix

# current_header still tracks the last heading seen
assert chunker.current_header == "## Sub"
```

**Example — get_chunks() with metadata:**

```python
chunker = mordant.MarkdownChunker("# Title\n\nPara one")
for chunk in chunker.get_chunks():
    print(chunk.block_type, chunk.text, chunk.start_offset, chunk.end_offset)
# Paragraph Para one 9 17
```

**Example — get_all_chunks() includes headings:**

```python
chunker = mordant.MarkdownChunker("# Title\n\nPara one\n\n## Sub\n\nPara two")
for chunk in chunker.get_all_chunks():
    print(chunk.block_type, chunk.text)
# Heading # Title
# Paragraph Para one
# Heading ## Sub
# Paragraph Para two
```

**Example — get_chunks_with_context() with heading prefix:**

```python
chunker = mordant.MarkdownChunker("# Title\n\nPara one\n\n## Sub\n\nPara two")
for chunk in chunker.get_chunks_with_context():
    print(chunk.text)
# # Title\n\nPara one
# ## Sub\n\nPara two
```

**Example — get_delimiter() for reconstruction:**

```python
# List → List: single newline (items belong together)
mordant.MarkdownChunker.get_delimiter("List", "List")  # "\n"

# Blockquote → Blockquote: re-attach quote marker
mordant.MarkdownChunker.get_delimiter("Blockquote", "Blockquote")  # "\n> "

# Everything else: paragraph break
mordant.MarkdownChunker.get_delimiter("Paragraph", "CodeBlock")  # "\n\n"
```

**Example — compute_overlap_payloads() for embedding:**

```python
chunker = mordant.MarkdownChunker("# Title\n\nFirst para second para third para.\n\n## Sub\n\nMore text here.")
payloads = chunker.compute_overlap_payloads(2)
# [{"chunk:0": "First para second para third para."},
#  {"chunk:1": "third  para.\n\nMore text here."}]
# Tail of chunk 0 prepended to chunk 1 for context continuity
```

**Example — from_file:**

```python
chunker = mordant.MarkdownChunker.from_file("/path/to/doc.md")
for chunk in chunker:
    print(chunk)  # bare chunks, no heading prefix
```

**Example — from_file_mmap (zero-copy):**

```python
chunker = mordant.MarkdownChunker.from_file_mmap("/path/to/large.md")
chunks = list(chunker)
# Zero-copy: the file is memory-mapped, no full read into Python memory
```

**Example — nested headings don't leak:**

```python
# A heading inside a blockquote must never become the context prefix
chunker = mordant.MarkdownChunker("# Outer\n\n> # Nested\n\n> Quote text.")
chunks = list(chunker)
# current_header is "# Outer" (not "# Nested" which is nested inside blockquote)
assert chunker.current_header == "# Outer"
```
---

## 6. YAML Frontmatter (meta.rs)

### 6.1. Parser Design

The meta parser is a mordant `BlockParser` extension with priority `PRIORITY_SETTEXT_HEADING - 100`:

```
Trigger: first byte `-`
Priority: ~0 (before setext heading at priority ~100)
```

**Critical: Thematic break conflict resolution**

The meta parser uses lookahead in `open()` to distinguish `---` (thematic break) from `---\nkey: value` (frontmatter):

| Input | Result |
|-------|--------|
| `---` alone | Thematic break (not consumed) |
| `-----` (5 dashes) | Thematic break |
| `---\n` + empty/whitespace | Thematic break |
| `---\n` + plain text (no colon) | Thematic break + setext heading |
| `---\n` + YAML-like content | Frontmatter consumed |

YAML-like content is detected by checking if the first line after `---` contains a colon, starts with `- ` (list), or starts with `|` / `>` (block scalar). Also checks for `---` and `...` document markers.

### 6.2. YAML Parsing

Uses `yaml-peg` v1.0.9 (PEG-based YAML subset):

| YAML Type | Rust Meta Type | Python Type |
|-----------|----------------|-------------|
| `null` | `Meta::Null` | `None` |
| `true`/`false` | `Meta::Bool` | `bool` |
| `42` | `Meta::Int` | `int` |
| `3.14` | `Meta::Float` | `float` |
| `"hello"` | `Meta::String` | `str` |
| `[a, b]` | `Meta::Sequence` | `list` |
| `{k: v}` | `Meta::Mapping` | `dict` |

**Limitations:** No YAML anchors/aliases support. Parse errors are inserted as HTML comments in the AST; Python raises `ValueError` on `doc.metadata` access.

### 6.3. MetaParserOptions

| Field | Type | Default | Description |
|-------|------|---------|-------------|
| `table` | bool | false | Render metadata as HTML table in AST |

### 6.4. Meta Parser Architecture

```
MetaParser (BlockParser)
├── trigger() → b"-"
├── open() → Option<(NodeRef, State)>
│   └── Validates frontmatter, creates CodeBlock node, stores in Context
├── cont() → Option<State>
│   └── Accumulates source lines until closing ---
└── close() → ()

MetaAstTransformer (AstTransformer)
├── transform()
│   └── Extracts YAML from CodeBlock, parses with yaml-peg
│   └── Inserts metadata into Document node
│   └── Optionally renders as HTML table node
└── render_meta_as_table()
    └── Creates Table → TableHeader → TableRow → TableCell tree
```

### 6.5. Meta Parser Tests (41 tests in `test_meta.py`)

- Simple frontmatter, no frontmatter, thematic break not consumed
- Five dashes not consumed, nested mapping, sequence
- All scalar types, empty frontmatter, dash in string
- Thematic break with blank line, multiple keys
- Original mordant-meta test cases, table option

---

## 7. Extension System

### 7.0. Runtime engine switches

Every engine is compiled into the default crate build and the Python wheel.
`mordant::Engines` (re-exported from `mordant::extensions`) and
`mordant.Engines` (Python) are simple flag sets: `all()`, `none()`,
`only([...])`, `without([...])`. Both Rust types are `#[non_exhaustive]`;
construct them with the helpers and mutate flags with `set()`/`without()`.
An engine runs only when its cargo feature was compiled in **and** its flag
is set. The flags live on `parser::Options::engines` and
`html::Options::engines`; `markdown_to_html_string_with_options()` composes
the matching extensions. Syntax highlighting is the one flag off in the
defaults (0.10 emitted plain `<pre><code>` by default); pass `Engines.all()`
to enable it.

New in 0.11: `definition_list.rs` (paragraph transformer → `<dl>`; term must
be the first paragraph line, definitions are single-paragraph/inline only),
`fenced_div.rs` (container block parser → `<div>`; a closing fence has at least
as many colons as the opener, and body lines are child blocks), and
`link_attributes.rs` (AST transformer attaching a trailing `{...}` list to
links/images by merging adjacent text nodes; `href`/`src` are ignored and
`style` requires `allows_unsafe` for those extensions; the older attributes
extension keeps its 0.10 behavior). The crate-internal `parser_extensions()`
in `src/lib.rs` is the single engine-gated factory also used by the chunker;
it is not a public API. Div and definition-list attributes reuse the
paragraph attribute filter until dedicated filters are added in a future release.

New in 0.12: `ast::InlineChars` is part of the `ExtensionData` supertraits, so
custom inline extension nodes provide boundary characters for line-break
strategies (built-in block extensions use the default child-scanning methods).


### 7.1. Custom Block Parser

```rust
pub trait BlockParser {
    fn open(&self, arena: &mut Arena, parent: NodeRef, reader: &mut BasicReader, ctx: &mut Context)
        -> Option<(NodeRef, State)>;
    fn cont(&self, arena: &mut Arena, node: NodeRef, reader: &mut BasicReader, ctx: &mut Context)
        -> Option<State>;
    fn close(&self, arena: &mut Arena, node: NodeRef, reader: &mut BasicReader, ctx: &mut Context);
    fn trigger(&self) -> &[u8];
    fn can_accept_indented_line(&self) -> bool;
    fn can_interrupt_paragraph(&self) -> bool;
}
```

### 7.2. Custom Inline Parser

```rust
pub trait InlineParser {
    fn trigger(&self) -> &[u8];
    fn parse(&self, arena: &mut Arena, parent_ref: NodeRef, reader: &mut BlockReader, ctx: &mut Context)
        -> Option<NodeRef>;
    fn close_block(&self, arena: &mut Arena, node: NodeRef, reader: &mut BlockReader, ctx: &mut Context);
}
```

### 7.3. Custom AST Transformer

```rust
pub trait AstTransformer {
    fn transform(&self, arena: &mut Arena, doc_ref: NodeRef, reader: &mut BasicReader, ctx: &mut Context);
}
```

### 7.4. Custom Paragraph Transformer

```rust
pub trait ParagraphTransformer {
    fn transform(&self, arena: &mut Arena, paragraph_ref: NodeRef, ctx: &mut Context);
}
```

### 7.5. Custom Node Renderer

```rust
pub trait NodeRenderer<'r, W: TextWrite> {
    fn register_node_renderer_fn(self, nrr: &mut impl NodeRendererRegistry<'r, W>);
}
```

### 7.6. Extension Wrappers

| Type | Wraps |
|------|-------|
| `AnyBlockParser` | `Box<dyn BlockParser>` |
| `AnyInlineParser` | `Box<dyn InlineParser>` |
| `AnyAstTransformer` | `Box<dyn AstTransformer>` |
| `AnyParagraphTransformer` | `Box<dyn ParagraphTransformer>` |

### 7.7. Parser Extension System

```rust
pub trait ParserExtension {
    fn apply(self, parser: &mut Parser);
    fn and<R>(self, other: R) -> ChainedParserExtension<Self, R>;
}

pub struct ParserExtensionFn<T: FnOnce(&mut Parser)>;
pub struct ChainedParserExtension<T, U>;
```

### 7.8. Renderer Extension System

```rust
pub trait RendererExtension<'r, W: TextWrite> {
    fn apply(self, renderer: &mut Renderer<'r, W>);
    fn and<R>(self, other: R) -> ChainedRendererExtension<Self, R>;
}

pub struct EmptyRendererExtension;
pub const NO_EXTENSIONS: EmptyRendererExtension;
pub struct ChainedRendererExtension<T, U>;
pub struct RendererExtensionFn<T>;
pub const fn renderer_extension<'r, W, T>(f: T) -> RendererExtensionFn<T>
    where T: FnOnce(&mut Renderer<'r, W>)
```

### 7.9. Extension Factory Helpers

```rust
pub fn parser_extension<T: FnOnce(&mut Parser)>(f: T) -> ParserExtensionFn<T>
pub fn gfm(options: GfmOptions) -> ...          // full GFM
pub fn gfm_table() -> ...                       // GFM tables only
pub fn gfm_strikethrough() -> ...               // GFM strikethrough only
pub fn gfm_task_list_item() -> ...              // GFM task lists only
pub fn gfm_linkify(options: LinkifyOptions) -> ...  // GFM autolink
pub fn paragraph_renderer(opts: ParagraphRendererOptions) -> impl RendererExtension<'r, W>
```

---

## 7.10. Emoji Extension (mordant-emoji)

The emoji extension provides shortcode-based emoji rendering (`:joy:`, `:heart:`, etc.) via an inline parser and HTML renderer.

### 7.10.1. EmojiParserOptions

| Field | Type | Default | Description |
|-------|------|---------|-------------|
| `blacklist` | Vec\<String\> | `[]` | Shortcodes to skip during parsing |

### 7.10.2. EmojiHtmlRendererOptions

| Field | Type | Default | Description |
|-------|------|---------|-------------|
| `template` | Option\<String\> | `None` | Custom render template: `{emoji}`, `{shortcode}`, `{name}` |

### 7.10.3. EmojiInlineParser

The emoji inline parser is a mordant `InlineParser` that triggers on `:` and parses emoji shortcodes:

```rust
struct EmojiInlineParser {
    options: EmojiParserOptions,
}

impl EmojiInlineParser {
    fn trigger(&self) -> &[u8]      // ":"
    fn parse(&self, ...) -> Option<NodeRef>
    fn close_block(&self, ...) -> ()
    fn is_blacklisted(&self, shortcode: &str) -> bool
}
```

**Parsing flow:**
1. Trigger on `:` character
2. Look ahead for `shortcode:` pattern
3. Check blacklist — if blacklisted, pass through as-is
4. Look up shortcode in `emojis` crate database (v0.8.0)
5. If found, create `Extension` node with `EmojiData`
6. If not found, pass through as literal `:shortcode:`

### 7.10.4. EmojiData (Extension Node)

Emojis are stored as `Extension` AST nodes containing `EmojiData`:

| Field | Type | Description |
|-------|------|-------------|
| `emoji` | String | Unicode emoji character (e.g. `"😀"`) |
| `shortcode` | String | Shortcode name (e.g. `"joy"`) |
| `name` | String | Full name (e.g. `"grinning face with smiling eyes"`) |

### 7.10.5. EmojiHtmlRenderer

The emoji HTML renderer converts `EmojiData` nodes to HTML:

| Template | Output |
|----------|--------|
| `None` (default) | Unicode character: `<p>😀</p>` |
| `"<img src=\"{shortcode}.png\">" ` | `<img src="joy.png">` |
| `"{name} emoji"` | `grinning face with smiling eyes emoji` |

### 7.10.6. Emoji Extension Registration

```rust
// In lib.rs — build_parser()
let emoji_ext = emoji_parser_extension(parse_cfg.emoji_options.clone());
let parser_ext = meta_ext.and(emoji_ext);

// In lib.rs — build_renderer()
let emoji_ext = emoji_html_renderer_extension(render_cfg.emoji_options.clone());
```

### 7.10.7. Emoji Extension Tests

**Rust unit tests** (in `mordant-py/src/emoji.rs`):
- `test_emoji_basic` — Basic emoji rendering
- `test_emoji_not_exists` — Invalid shortcode passes through
- `test_emoji_blacklist` — Blacklist prevents parsing
- `test_emoji_render_unicode` — Unicode rendering
- `test_emoji_render_template` — Custom HTML template
- `test_emoji_render_template_name` — Template with {name}
- `test_emoji_inside_code_span` — Emojis in code spans not parsed
- `test_emoji_multiple` — Multiple emojis
- `test_emoji_emoji_data` — Emoji node data access

**Python tests** (in `mordant-py/tests/test_emoji.py`):
- Basic rendering, multiple emojis, paragraph text
- Code span/block protection
- Invalid shortcodes, empty shortcodes
- Blacklist (single, multiple, empty, whitespace)
- Custom HTML templates (default, custom, name, emoji, unknown)
- AST node access (emoji, shortcode, name properties)
- Integration with frontmatter, GFM, attributes, auto heading IDs
- Edge cases (empty string, no colon, partial colon, reverse colon, mixed)

---

## 7.11. Diagram Extension (mordant-diagram)

The diagram extension provides Mermaid diagram rendering from fenced code blocks via an AST transformer and HTML renderer.

### 7.11.1. DiagramParserOptions

| Field | Type | Default | Description |
|-------|------|---------|-------------|
| `mermaid` | `MermaidParserOptions` | `enabled: true` | Mermaid diagram parsing configuration |

### 7.11.2. DiagramHtmlRendererOptions

| Field | Type | Default | Description |
|-------|------|---------|-------------|
| `mermaid` | `MermaidHtmlRenderingOptions` | `Client(...)` | Mermaid rendering configuration |

### 7.11.3. DiagramAstTransformer

The diagram extension uses an AST transformer (priority 100) that runs after block/inline parsing to convert Mermaid code blocks into `Diagram` nodes:

```rust
struct DiagramAstTransformer {
    options: DiagramParserOptions,
}

impl AstTransformer for DiagramAstTransformer {
    fn transform(&self, arena: &mut Arena, doc_ref: NodeRef, reader: &mut BasicReader, ctx: &mut Context) {
        // 1. Recursively walk AST to find CodeBlock nodes with language == "mermaid"
        // 2. For each match, create a Diagram node with the code block's value
        // 3. Replace the CodeBlock in its parent with the Diagram node
    }
}
```

**Transformation flow:**
1. `collect_mermaid_blocks()` recursively walks the AST
2. Matches `CodeBlock` nodes where `language_str(source) == "mermaid"`
3. Creates `Diagram` node with `DiagramType::Mermaid`
4. Copies the code block's `Lines` value to the diagram node
5. Replaces the `CodeBlock` in its parent with the `Diagram` node

### 7.11.4. Diagram Node

Diagrams are stored as `Extension` AST nodes containing `Diagram`:

| Field | Type | Description |
|-------|------|-------------|
| `diagram_type` | `DiagramType` | `DiagramType::Mermaid` |
| `value` | `Lines` | Diagram source content |

### 7.11.5. DiagramHtmlRenderer

The diagram HTML renderer converts `Diagram` nodes to HTML. Depending on
`render_mode`:

- **Server (default):** emits `<div class="mermaid"><svg>...</svg></div>` using
  `mermaid-rs-renderer`. Renderer errors and panics are caught through the shared
  internal `render_mermaid_svg_with_theme` helper and fall back to safe source
  output: `<pre class="mermaid">...</pre>`.
- **Client (legacy):** emits `<pre class="mermaid">...</pre>` and flags the
  post-render hook to inject the Mermaid.js ESM script.
- **Hybrid:** tries server SVG rendering first; on renderer error or panic it
  falls back to client-side `<pre class="mermaid">` output with script injection.

```html
<pre class="mermaid">
graph LR
    A --- B
</pre>
```

**Standalone Rust helper (0.13).** `diagram::render_mermaid_svg(source:
&str, theme: Option<&syntect::highlighting::Theme>) -> Result<String, String>`
renders Mermaid source directly to a bare `<svg>...</svg>` document with no
HTML wrapper. `Some(theme)` derives colors with `derive_mermaid_theme`; `None`
uses the renderer default. It wraps failures and panics with `catch_unwind`,
returning descriptive `Err` strings instead of unwinding. Requires the
`diagram` feature (which provides `syntect`).

### 7.11.6. DiagramPostRenderHook

After all rendering completes, the post-render hook checks if any diagrams were rendered. If so, it injects a single Mermaid.js ESM script tag:

```html
<script type="module">
import mermaid from 'https://cdn.jsdelivr.net/npm/mermaid@latest/dist/mermaid.esm.min.mjs';
</script>
```

The hook uses a `ContextKey<BoolValue>` to track whether diagrams were rendered, ensuring only one script tag is injected regardless of how many diagrams are in the document.

### 7.11.7. Diagram Extension Registration

```rust
// In lib.rs — build_parser()
let diagram_ext = diagram_parser_extension(parse_cfg.diagram_options.clone());
let parser_ext = meta_ext.and(emoji_ext).and(diagram_ext);

// In lib.rs — build_renderer()
let diagram_ext = diagram_html_renderer_extension(render_cfg.diagram_options.clone());
mordant_lib::renderer::html::Renderer::with_extensions(opts, emoji_ext.and(diagram_ext))
```

### 7.11.8. Diagram Extension Tests (17 tests in `test_diagram.py`)

- Basic rendering: `<pre class="mermaid">`, script injection, content preservation
- Options: `mermaid_enabled=False`, custom `mermaid_url`, default URL
- AST access: `Diagram` node kind, `diagram_type`, `diagram_value`
- Multiple diagrams: multiple `<pre>` blocks, single script tag
- Mixed content: diagrams with headings, paragraphs, lists
- Edge cases: empty block, special HTML chars, GFM mode, frontmatter integration

---

### 7.14. Footnote Extension (mordant-footnote)

The footnote extension provides PHP Markdown Extra style footnotes via an inline parser, block parser, and HTML renderer with post-render hook. Footnotes are enabled by default; they have no parser options of their own, and are disabled with the `footnotes` engine flag or by omitting the `footnotes` cargo feature.

**Syntax:**

```markdown
That's some text with a footnote.[^1]
That's some text with a named footnote.[^hello]

[^1]: The footnote.

[^hello]: The named footnote.
```

**Expected HTML output:**

```html
<p>That's some text with a footnote.<sup id="fnref:1"><a href="#fn:1" class="footnote-ref" role="doc-noteref">1</a></sup></p>
<p>That's some text with a named footnote.<sup id="fnref:2"><a href="#fn:2" class="footnote-ref" role="doc-noteref">hello</a></sup></p>

<div class="footnotes" role="doc-endnotes">
<hr>
<ol>
<li id="fn:1">The footnote.&#160;<a href="#fnref:1" class="footnote-backref" role="doc-backlink">&#x21a9;&#xfe0e;</a></li>
<li id="fn:2">The named footnote.&#160;<a href="#fnref:2" class="footnote-backref" role="doc-backlink">&#x21a9;&#xfe0e;</a></li>
</ol>
</div>
```

#### 7.14.1. Parser Design

| Component | Type | Priority | Trigger | Description |
|-----------|------|----------|---------|-------------|
| `FootnoteDefinitionParser` | BlockParser | `PRIORITY_LIST + 100` | `[` | Parses `[^label]:` definition blocks |
| `FootnoteReferenceParser` | InlineParser | `PRIORITY_LINK - 100` | `![` | Parses `[^label]` references |

The inline parser uses trigger `![` (two chars) to avoid conflicts with image syntax `![alt]`. It checks for `^` after `[`.

**Context keys:**
- `FOOTNOTE_LIST` — stores `FootnoteDefinitions` list
- `REFERENCE_LIST` — stores `Vec<NodeRef>` of references
- `FOOTNOTE_RENDER` — render flag for post-render hook

#### 7.14.2. AST Nodes

| Kind | Type | Key Fields | Description |
|------|------|------------|-------------|
| `FootnoteReference` | inline | `label: Value`, `index: usize`, `ref_index: usize` | Inline footnote marker `[^1]` |
| `FootnoteDefinition` | block | `label: Value`, `index: usize`, `references: Vec<usize>` | Footnote definition block `[^1]:` |

Both are stored as `Extension` AST nodes containing `KindData::Extension(Box::new(e))`.

#### 7.14.3. Node Properties

```python
import mordant

md = "Ref [^1] and [^hello].\n\n[^1]: First.\n\n[^hello]: Second."
doc = mordant.parse(md)

for node in doc.walk("depth"):
    if node.kind == "FootnoteReference":
        print(node.footnote_label)   # "1" or "hello"
        print(node.footnote_index)   # 1 or 2
    elif node.kind == "FootnoteDefinition":
        print(node.footnote_label)   # "1" or "hello"
        print(node.footnote_index)   # 1 or 2
        print(node.footnote_references)  # [1] or [2]

# Non-footnote nodes return None
heading = doc.children[0]
assert heading.footnote_label is None
assert heading.footnote_index is None
assert heading.footnote_references is None
```

#### 7.14.4. Renderer

The footnote HTML renderer converts `FootnoteReference` nodes to `<sup><a>` elements and `FootnoteDefinition` nodes to `<li>` elements. A post-render hook (priority 500) renders the `<div class="footnotes">` block at the end of the document if any footnotes were referenced.

#### 7.14.5. Options

The footnote extension has no parser options of its own — it is enabled by the `footnotes` engine flag (and the matching cargo feature). The renderer accepts `FootnoteHtmlRendererOptions` for customizing CSS classes, backlink HTML, and ID prefixes.

#### 7.14.6. Footnote Extension Registration

```rust
// In lib.rs — build_parser()
let footnote_ext = footnote_parser_extension();
let parser_ext = meta_ext.and(emoji_ext).and(diagram_ext).and(math_ext).and(gfm_ext).and(footnote_ext);

// In lib.rs — build_renderer()
let footnote_ext = footnote_html_renderer_extension(render_cfg.footnote_options.clone());
let base_ext = emoji_ext.and(diagram_ext).and(math_fence_ext).and(math_inline_ext).and(footnote_ext);
```

#### 7.14.7. Footnote Extension Tests

**Python tests** (in `mordant-py/tests/test_footnote.py`): 25 tests covering basic rendering, custom options, AST node properties, extension interoperability (GFM, emoji, math, diagram, frontmatter, highlighting), and edge cases.

---

## 8. Linter Module

### 8.1. Architecture Overview

```
Source String
    │
    ▼
┌──────────────┐
│  Mordant     │  ──►  (Arena, NodeRef)
│  Parser       │       Parse-only (no render)
└──────────────┘
    │
    ▼
┌──────────────┐
│  AST          │  ──►  Collected struct (headings, links, code_blocks, etc.)
│  Traversal    │       Single DFS walk collecting rule-relevant data
│  (build())    │
└──────────────┘
    │
    ▼
┌──────────────┐
│  Rule         │  ──►  25 lint rules, each a function(Collected, &mut Vec<Violation>)
│  Engine       │       MD001, MD003, MD009, MD010, MD012, MD013,
│               │       MD018–MD022, MD024, MD025, MD026,
│               │       MD031, MD032, MD034, MD040, MD042,
│               │       MD045–MD050
└──────────────┘
    │
    ▼
┌──────────────┐
│  Diagnostics  │  ──►  Diagnostic { rule, name, message, line, severity, column, span, fix }
│  Output       │       Fixable flag derived from fix field
└──────────────┘
    │
    ▼
┌──────────────┐
│  Fix Engine   │  ──►  run_fix_with_parser(source, parser) → FixOutcome
│               │       Iterates (max 10): parse fresh → lint → apply current
│               │       pass's FixOps (ReplaceLine/DeleteLine/EnsureFinalNewline/
│               │       SetCodeLanguage) → repeat; re-lints output for `remaining`
└──────────────┘
```

### 8.2. Rule Catalog

| ID | Name | Fixable | Description |
|----|------|---------|-------------|
| MD001 | heading-increment | no | Headings increment by 1 |
| MD003 | heading-style | no | Heading style consistency |
| MD009 | no-trailing-spaces | yes | No trailing whitespace |
| MD010 | no-hard-tabs | yes | No hard tabs (spaces preferred) |
| MD012 | no-multiple-blanks | yes | No multiple blank lines |
| MD013 | line-length | no | Lines should not exceed max length |
| MD018 | atx-spacing | no | ATX heading space after # |
| MD019 | atx-closing-spaces | no | ATX leaf headings no closing # |
| MD020 | atx-closing-spaces | no | ATX heading space before closing # |
| MD021 | atx-heading-space | no | Multiple spaces inside ATX heading |
| MD022 | heading-blank-lines | yes | Headings should have blank lines around them |
| MD024 | no-duplicate-heading | no | No duplicate headings |
| MD025 | single-h1 | no | Single H1 per document |
| MD026 | no-trailing-punctuation | yes | Headings should not end with trailing punctuation |
| MD031 | fenced-code-blocks-working | yes | Fenced code blocks should have blank lines around them |
| MD032 | indented-code-block | no | Indented code blocks should have blank lines around them |
| MD034 | no-bare-urls | no | Bare URLs should be in angle brackets |
| MD040 | fenced-code-language | yes | Fenced code blocks should specify a language |
| MD042 | no-empty-links | no | Links should have a non-empty destination |
| MD045 | no-alt-text | no | Images should have alternate text |
| MD046 | code-block-indentation | no | Fenced code blocks should use 4-space indentation |
| MD047 | single-trailing-newline | yes | Files should end with a single trailing newline |
| MD048 | fenced-code-block-punctuation | no | Fenced code blocks should use backticks, not tildes |
| MD049 | emphasis-style | no | Emphasis style consistency |
| MD050 | strong-style | no | Strong style consistency |

### 8.3. Configuration System

Rules are configured via `LintConfig` / `RuleParams`:

| Class | Description |
|-------|-------------|
| `LintConfig` | `disable: list[str]`, `enable: list[str] | None`, `params: RuleParams`, `suppressions` |
| `LintOptions` | Legacy: `disable`, `enable` |
| `RuleParams` | `heading_style`, `line_length`, `line_length_ignore_threshold`, `spaces_per_tab`, `siblings_only`, `default_language` |

### 8.4. Suppression System

Inline suppression comments are parsed at lint time:

```markdown
<!-- markdownlint-disable MD001 -->
# H1

### H3 jump

<!-- markdownlint-enable MD001 -->
<!-- markdownlint-disable-next-line MD009 -->
```

### 8.5. Python Bindings

| Class | Description |
|-------|-------------|
| `Diagnostic` | `rule`, `name`, `message`, `line`, `severity`, `column`, `span`, `fixable` |
| `FixResult` | `output`, `fixed`, `unfixable`, `remaining` |
| `LintConfig` | `disable`, `enable`, `params`, `suppressions` |
| `RuleParams` | `heading_style`, `line_length`, `spaces_per_tab`, etc. |
| `RuleMetadata` | `id`, `name`, `description`, `fixable`, `default_params` |

### 8.6. Python API

```python
# Lint
mordant.lint(source, parse_opts=None, lint_opts=None, lint_config=None) -> list[Diagnostic]

# Fix
mordant.fix(source, parse_opts=None, lint_opts=None, default_language=None, lint_config=None) -> FixResult

# Batch (parallel)
mordant.lint_many(files, lint_config=None) -> list[tuple[str, list[Diagnostic]]]
mordant.fix_many(files, lint_config=None, default_language=None) -> list[tuple[str, FixResult]]

# Introspection
mordant.lint_rules() -> list[RuleMetadata]
```

### 8.7. Batch API

Uses `rayon` for thread-parallel processing. GIL is released via `py.detach()` for the entire batch.

### 8.8. Phase 8 Accuracy Polish

- **R8.1**: `collect_text()` handles `KindData::Extension` nodes by downcasting to `EmojiData` — emoji shortcode headings now correctly compared by MD024
- **R8.2**: `build()` extracts `title` from YAML frontmatter metadata — MD025 respects frontmatter title
- **R8.3**: Canonical heading anchors (lowercase, hyphenated, no special chars) generated during AST traversal — MD042 validates `#fragment` links against known anchors

---

### 8.9. Fix-loop soundness (0.10.1)

The AST holds byte offsets into the source it was parsed from, so a
previously parsed `Arena` must never be reused after `apply_fixes` changes
the source — stale offsets read out of bounds (`get_unchecked`). The fix
engine therefore re-parses the current source with the caller-supplied
parser on every iteration (`run_fix_with_parser` /
`run_fix_with_parser_and_params`) and applies only that pass's fixes (fix
line numbers refer to the source they were reported against). The legacy
`run_fix` / `run_fix_with_params` entry points keep their signature but use
the passed AST for the first pass only, re-parsing with a default parser
thereafter. Python `fix()`, `fix_many()`, and `Document.fix()` all go
through the re-parsing engine (`Document` retains its parse config to
rebuild the identical parser).

## 9. Highlighting & Theme System

### 9.1. Architecture

```
Source Code
    │
    ▼
┌──────────────┐
│  Highlighter│  ──►  syntect HighlighterSet
│  (theme, mode)│       Theme: InspiredGitHub / Dracula / GitHub / ...
│               │       Mode: Attribute (inline style) | Class (CSS class)
└──────────────┘
    │
    ▼
┌──────────────┐
│  highlight()  │  ──►  HTML with style/class attributes
│  (language,   │       Uses syntect-assets (bat's syntaxes/themes)
│   code)       │       ~198 languages, 60+ themes
└──────────────┘
```

### 9.2. Theme Sources

| Source | Location | Format |
|--------|----------|--------|
| **Embedded** | `mordant/themes/` (package, 55 files) | `.tmTheme` + `.json` |
| **User** | `~/.mordant/themes/` or `%APPDATA%/mordant/themes/` | `.tmTheme` + `.json` |
| **Built-in** | `syntect-assets` | Syntect format |
| **Runtime registry** | In-memory `RwLock<ThemeSet>` (`THEME_SET`) | `register_custom_theme` / `register_syntect_theme` |

### 9.3. VSCode JSON Theme Support

```python
vscode_theme = '''{
    "name": "My Theme",
    "type": "dark",
    "tokenColors": [
        {"scope": "comment", "settings": {"foreground": "#888888"}}
    ]
}'''
mordant.add_custom_theme("my-vscode", vscode_theme)
```

JSONC (with comments) is supported via `jsonc-parser`. Failed loads print warnings but don't crash.

### 9.4. Python Bindings

| Class | Description |
|-------|-------------|
| `Highlighter` | `theme` (default: `"InspiredGitHub"`), `mode` (`"Attribute"` or `"Class"`) |
| `HighlightingMode` | `Attribute` (inline style), `Class` (CSS class) |

| Function | Description |
|----------|-------------|
| `add_custom_theme(name, content)` | Register a theme from JSON or XML content |
| `list_themes()` | List all available themes |
| `list_syntaxes()` | List all available syntax languages (~198) |

### 9.5. Rust Theme Registry and Prebuilt Themes (0.13)

The core crate keeps themes in a process-global `RwLock<ThemeSet>`
(`THEME_SET`). Highlighting and resolution take a read lock; registration takes
a write lock, so replacements are visible to subsequent calls. In addition to
`register_custom_theme(name, content)` (VSCode JSON / `.tmTheme` content),
`highlighter::register_syntect_theme(name: &str, theme: Theme)` inserts or
deterministically replaces a prebuilt `syntect::highlighting::Theme` under
`name`. Registered themes are available to `resolve_theme`, `highlight_code`,
`highlight_spans`, themed HTML rendering, and Mermaid theme derivation, and are
visible through `list_themes()` and `theme_background()`. Requires the
`highlighter` feature. The Python API is unchanged in 0.13 (Python uses
`add_custom_theme` for serialized themes).

---

## 7.12. Math Extension (KaTeX)

The math extension provides LaTeX math rendering via the pure-Rust `katex-rs` 0.4.1 crate (KaTeX 0.18.5; accepted range `>=0.4.1, <0.5.0`). It supports fenced code blocks (` ```math `, ` ```latex `) and inline math (`$...$`, `$$...$$`). `KATEX_VERSION` reports the bundled CSS version.

### 7.12.1. Efficiency Model

- `KatexContext` (font metrics, symbol tables, function/environment registries) is expensive to build but `Send + Sync`. Built **once** in a `LazyLock` and shared read-only across all renders and threads.
- Rendered markup is **memoized** on `(display, output, latex)`: documents repeat formulas and rendering is the costly step. `Arc<str>` makes cache hits cheap.
- Rendering is pure-Rust CPU work, so it runs with the GIL released.

### 7.12.2. Output Formats

| Format | Description | Requires |
|--------|-------------|----------|
| `"both"` (default) | Styled HTML + MathML | KaTeX CSS + web fonts |
| `"html"` | Styled HTML only | KaTeX CSS + web fonts |
| `"mathml"` | Semantic MathML only | MathML-capable browser |

### 7.12.3. MathParserOptions

| Field | Type | Default | Description |
|-------|------|---------|-------------|
| `inline_math` | bool | true | Enable `$...$` inline math |
| `display_math` | bool | true | Enable `$$...$$` block math |

### 7.12.4. MathData (Extension Node)

Math expressions are stored as `Extension` AST nodes containing `MathData`:

| Field | Type | Description |
|-------|------|-------------|
| `latex` | String | Raw LaTeX source (without delimiters) |
| `display` | bool | `True` for `$$...$$`, `False` for `$...$` |

### 7.12.5. Math HTML Renderer

The math HTML renderer converts `MathData` nodes and fenced code blocks to KaTeX markup:

```python
import mordant

# Fenced math block
md = "```math\\n\\int_0^\\infty e^{-x^2} dx\\n```"
html = mordant.markdown_to_html(md)
# Contains <span class="katex">...</span>

# Standalone render_math
result = mordant.render_math(r"\int_0^\infty e^{-x^2} dx", display=True, output="both")
```

### 7.12.6. Math Extension Registration

```rust
// In lib.rs — build_parser()
let math_ext = math_parser_extension(parse_cfg.math_options.clone());
let parser_ext = meta_ext.and(emoji_ext).and(diagram_ext).and(math_ext);

// In lib.rs — build_renderer()
let math_ext = math_html_renderer_extension(math::MathRendererOptions::default());
let math_inline_ext = math_inline_html_renderer_extension(math::MathInlineRendererOptions::default());
```

### 7.12.7. Math Extension Tests (37 tests in `test_math.py`)

- **Level 1 (fenced blocks):** ` ```math `, ` ```latex `, katex class output, display mode, multiple blocks, complex expressions, subscripts/superscripts, Greek letters
- **Standalone `render_math()`:** inline/display mode, output formats (both/html/mathml), case-insensitive output, invalid output raises ValueError, caching, different display/output produce different output
- **Level 2 (inline math):** `$...$` inline, `$$...$$` block, multiple expressions, mixed with emphasis, inside lists
- **Integration:** math with code highlighting, math with emoji, GFM mode with math, math doesn't break regular code blocks, parse options with math

### 7.12.8. Embedded KaTeX CSS

The library embeds KaTeX 0.18.5 minified CSS (~24KB) as a Rust constant
(`math::KATEX_CSS`) and exposes it to Python as `mordant.KATEX_CSS`.

- **Purpose:** Consumers rendering `"both"` or `"html"` output must load KaTeX CSS
  for correct positioning of the nested `<span>` elements. Without CSS the spans
  render as a vertical stack of characters.
- **Access:** `mordant.KATEX_CSS` returns the full minified CSS string.
- **Usage:** Inject into the page's `<head>` as a `<style>` block. The CSS includes
  `@font-face` rules referencing KaTeX web fonts (`fonts/KaTeX_Main-Regular.woff2`,
  etc.) — for full offline rendering serve those fonts or use a CDN.
- **MathML fallback:** `"mathml"` output renders correctly in Chromium ≥ 109
  (QtWebEngine) with **no CSS or fonts needed**.

### 7.12.9. Math Renderer Options

The `math_renderer_opts` parameter on `markdown_to_html()` controls the output
format for ALL math in the document (fenced ` ```math `, inline `$...$`, block `$$...$$`).

- **Python class:** `mordant.MathRendererOptions(output="both")`
- **Output formats:** `"both"` (default, HTML+MathML), `"html"` (KaTeX only), `"mathml"` (MathML only)
- **Implementation:** The output format is threaded through both the fence renderer
  (`MathRendererOptions`) and the inline renderer (`MathInlineRendererOptions`) via
  `RenderConfig`. The highlighter's math branch (Bug A fix) also reads the same
  output format from `HighlightingRendererOptions.math_options`.
- **md_viewer.py:** A "Math:" combo box in the toolbar lets users switch between
  `"both"`, `"html"`, and `"mathml"` at runtime.

---

## 8. Error Handling

### 8.1. Rust Error Types

| Error | Description |
|-------|-------------|
| `Error::InvalidNodeRef` | Invalid node reference |
| `Error::InvalidNodeOperation` | Invalid node operation |
| `Error::Io` | I/O error with optional source |
| `CallbackError<E>` | Wraps `Internal(Error)` or `Callback(E)` |

### 8.2. Python Exception Mapping

| Rust Error | Python Exception |
|------------|------------------|
| `mordant::Error::InvalidNodeRef` | `ValueError` |
| `mordant::Error::InvalidNodeOperation` | `ValueError` |
| `mordant::Error::Io` | `ValueError` |
| YAML parse error (in AST) | `ValueError` on `doc.metadata` access |

### 8.3. MordantError Class

```python
class MordantError(Exception):
    """Base exception for all mordant errors."""
    def __init__(self, message: str)
    @property
    def message(self) -> str
    def __str__(self) -> str
```

### 8.4. Error Conversion Helper

```rust
pub fn mordant_err_to_pyerr(err: mordant_lib::Error) -> PyErr
```

---

## 9. Context System

### 9.1. Context Struct

```rust
pub struct Context {
    // Internal vector of AnyValue
}

impl Context {
    fn new() -> Self
    fn initialize(registry: &ContextKeyRegistry)
    fn insert<T: AnyValueSpec>(key: ContextKey<T>, value: T::Item)
    fn get<T: AnyValueSpec>(key: ContextKey<T>) -> Option<&T::Item>
    fn get_mut<T: AnyValueSpec>(key: ContextKey<T>) -> Option<&mut T::Item>
    fn remove<T: AnyValueSpec>(key: ContextKey<T>) -> Option<T::Item>
}
```

### 9.2. Context Key Types

| Type | Purpose |
|------|---------|
| `UsizeValue` | Store usize values |
| `StringValue` | Store String values |
| `ObjectValue` | Store boxed trait objects |
| `NodeRefValue` | Store NodeRef values (used by meta parser) |
| `IntegerValue` | Store integer values |
| `NumberValue` | Store number values |
| `BoolValue` | Store boolean values (used by diagram to track diagram presence) |

### 9.3. ContextKey Registry

```rust
pub struct ContextKeyRegistry {
    // Internal registry for unique key IDs
}

impl ContextKeyRegistry {
    fn create<T: AnyValueSpec>() -> ContextKey<T>
    fn get_or_create<T: AnyValueSpec>(key: &str) -> ContextKey<T>
}
```

---

## 10. Theme Loading

### 10.1. Theme Sources

Themes are loaded from three sources, in priority order:

| Source | Location | Format | Description |
|--------|----------|--------|-------------|
| **Embedded** | `mordant/themes/` (package) | `.tmTheme` (Sublime XML) + `.json` (VSCode) | Bundled with the package, loaded at import time |
| **User** | `~/.mordant/themes/` | `.tmTheme` (Sublime XML) + `.json` (VSCode) | User themes in home directory, loaded at module init |
| **AppData** | `%APPDATA%/mordant/themes/` (Windows) | `.tmTheme` (Sublime XML) + `.json` (VSCode) | User themes in AppData, loaded at module init |
| **Built-in** | `syntect-assets` (bat's themes) | Syntect format | Loaded via `load_builtin_themes()` at Rust level |

### 10.2. User Theme Loading

User themes are loaded from `~/.mordant/themes/` (or `%APPDATA%/mordant/themes/` on Windows) during module initialization:

```rust
// In src/highlighter.rs — load_custom_themes()
let home_dir = std::env::var("HOME")
    .or(std::env::var("USERPROFILE"))
    .or(std::env::var("APPDATA"))
    .unwrap_or(".".to_string());

let user_themes_home = PathBuf::from(&home_dir).join(".mordant").join("themes");
let user_themes_appdata = PathBuf::from(&home_dir).join("AppData").join("Roaming").join("mordant").join("themes");
```

The scanner supports two formats:

| Extension | Format | Parser |
|-----------|--------|--------|
| `.tmTheme` | Sublime Text XML (plist) | `ThemeSet::load_from_reader()` |
| `.json` | VSCode JSON theme | `vscode_theme_to_syntect()` via `parse_vscode_theme_jsonc()` |

JSON themes are parsed through the same VSCode theme conversion pipeline as `add_custom_theme()`:
1. `is_vscode_json_theme()` — detect JSON format
2. `parse_vscode_theme_jsonc()` — parse JSONC (with comments)
3. `vscode_theme_to_syntect()` — convert to syntect theme

Failed loads print a warning to stderr but don't crash.

### 10.3. add_custom_theme()

The `add_custom_theme(name, content)` function accepts both formats:

```python
# VSCode JSON theme
with open("my_theme.json") as f:
    mordant.add_custom_theme("my-vscode", f.read())

# Sublime .tmTheme XML
with open("my_theme.tmTheme") as f:
    mordant.add_custom_theme("my-sublime", f.read())
```

Auto-detection logic:
1. Try `is_vscode_json_theme()` → parse as VSCode JSON
2. Try `is_plist_xml_theme()` → parse as Sublime XML
3. Try plist XML fallback
4. Try VSCode JSON fallback

Rust-only (0.13): `register_syntect_theme(name, theme)` registers a prebuilt
`syntect::highlighting::Theme` directly in the same global registry, replacing
any existing theme with that name. See §9.5.

### 10.4. Built-in Themes

Built-in themes are loaded from `syntect-assets` (bat's updated themes) via `load_builtin_themes()` at the Rust level. These are pre-compiled syntect themes and don't require format detection.

## 11. Build & Distribution

### 11.1. Dependencies

**Core crate (`mordant` on crates.io)** — engines and their optional dependencies are wired
together by cargo features; see the feature table in the [README](../README.md#rust-crate).
Supported minimal configurations are `default-features = false, features = ["std"]`
(std parser/renderer core) and `features = ["no-std"]` (embedded parser core).
The `no-std` feature is a compatibility alias; `definition-list`, `fenced-div`
and `link-attributes` require `std`, so a `no-std` + extension hybrid compiles
but is not a supported embedded configuration. This will be inverted to a
`std` feature in a future release.

| Dependency | Version | Purpose | Feature |
|------------|---------|---------|---------|
| `yaml-peg` | 1.0.9 | YAML frontmatter parsing | `meta` |
| `emojis` | 0.9.1 | Emoji shortcode database (1,500+ emojis) | *(always compiled)* |
| `katex-rs` | 0.4.1 (KaTeX 0.18.5) | LaTeX math rendering | `math` |
| `mermaid-rs-renderer` | 0.3 | Server-side Mermaid SVG rendering | `diagram` |
| `syntect` | 5.3.0 | Syntax highlighting / theme model | `highlighter`, `diagram` |
| `syntect-assets` | 0.23.6 | bat's updated syntaxes/themes | `highlighter` |
| `jsonc-parser` | 0.34.2 | VSCode JSON theme parsing (JSONC) | `highlighter` |
| `serde` | 1.0 | Serialization (VSCode theme structs) | `highlighter` |
| `memmap2` | 0.9 | Zero-copy file mmap | `chunker` |
| `hashbrown` | 0.17.2 | Parser core | default/no-std |
| `phf`/`memchr`/`bitflags` | — (phf 0.14.0) | Parser core | default/no-std |

**Python bindings (`mordant-py`)**

| Dependency | Version | Purpose |
|------------|---------|---------|
| `mordant` | 0.13.0 (path dep, all features) | Core crate |
| `pyo3` | 0.29 | Python bindings |
| `rayon` | 1.10 | Parallel batch lint/fix |

### 11.2. Build Commands

```bash
# Build Python extension
cd mordant-py
cargo build --release

# Run core Rust tests (all engines; avoid --all-features, which
# also enables pprof/no-std)
cargo test --features meta,emoji,footnotes,linter,diagram,chunker,math,highlighter,definition-list,fenced-div,link-attributes

# Run Python tests
python -m pytest tests/ -v

# Run benchmarks
cd benchmarks
python benchmarks.py              # All fixtures, 50 iterations
python benchmarks.py -f medium -n 100  # Specific fixture, custom count
python benchmarks.py -o results.json  # Save JSON
```

### 11.3. Benchmarks (single-threaded, 50 iterations)

| Fixture | mordant | mistune | markdown-it-py | python-markdown |
|---------|---------|---------|----------------|-----------------|
| Small (400B) | **0.039ms** | 0.430ms | 0.475ms | 2.301ms |
| Medium (5.4KB) | **0.155ms** | 2.448ms | 3.940ms | 6.455ms |
| Large (26.7KB) | **0.410ms** | 8.611ms | 16.743ms | 31.304ms |
| Data (202KB) | **2.763ms** | 38.152ms | 65.736ms | 621.295ms |

### 11.4. Multi-threaded Scaling (4 threads, medium fixture)

| Library | 1-thread | 4-threads | Scaling |
|---------|----------|-----------|---------|
| **mordant** | ~1,000 docs/s | ~4,000 docs/s | **4.0x** |
| python-markdown | ~59 docs/s | ~257 docs/s | 4.35x |
| mistune | ~133 docs/s | ~542 docs/s | 4.07x |
| markdown-it-py | ~83 docs/s | ~337 docs/s | 4.06x |

---

## 12. Comparison with Existing Libraries

| Library | AST Access | GFM | Speed | Extensibility |
|---------|------------|-----|-------|---------------|
| **mordant** | Full AST | ✅ | ⭐⭐⭐⭐⭐ | ✅ (Rust extensions) |
| python-markdown | Token list | Partial | ⭐⭐ | ✅ (extensions) |
| mistune | AST | ✅ | ⭐⭐⭐⭐ | Partial |
| markdown-it-py | AST | ✅ | ⭐⭐⭐⭐⭐ | ✅ |
| CommonMark (pure) | AST | ❌ | ⭐⭐ | ✅ |

---

## 13. File Reference

| File | Lines | Purpose |
|------|-------|---------|
| **Rust Core** | | |
| `src/lib.rs` | ~600 | Module entry, core API, lint_rules(), lint_many(), fix_many(), GIL detach |
| `src/ast.rs` | 3,281 | AST types: Node, NodeRef, Arena, KindData (25 variants) |
| `src/parser/mod.rs` | 2,660 | Parser struct, options, extensions, GFM |
| `src/parser/attribute.rs` | ~100 | Attribute parser |
| `src/parser/paragraph.rs` | 87 | Paragraph parser |
| `src/parser/blockquote.rs` | ~100 | Blockquote parser |
| `src/parser/code_block.rs` | ~200 | Fenced + indented code block parsers |
| `src/parser/heading.rs` | 369 | ATX + Setext heading parsers |
| `src/parser/thematic_break.rs` | 82 | Thematic break parser |
| `src/parser/list.rs` | 451 | List + list item parsers |
| `src/parser/html_block.rs` | 124 | HTML block parser |
| `src/parser/table.rs` | 369 | Table parser + AST transformer |
| `src/parser/linkify.rs` | 217 | GFM autolink parser |
| `src/parser/code_span.rs` | ~100 | Code span parser |
| `src/parser/raw_html.rs` | 45 | Raw HTML parser |
| `src/parser/delimiter.rs` | 189 | Delimiter processing for emphasis |
| `src/parser/emphasis.rs` | 56 | Emphasis parser |
| `src/parser/link.rs` | 438 | Link parser |
| `src/parser/link_ref.rs` | 190 | Link reference resolution |
| `src/parser/auto_link.rs` | ~100 | Auto-link parser |
| `src/parser/strikethrough.rs` | 62 | Strikethrough parser |
| `src/parser/task_list_item.rs` | 61 | Task list item paragraph transformer |
| `src/parser/*.rs` | ~5,500 | Individual block/inline parsers (9 block + 6 inline + helpers) |
| `src/renderer/mod.rs` | 1,453 | Renderer base, NodeKindRegistry, hooks, Context |
| `src/renderer/html.rs` | 1,464 | HTML renderer, BuiltinNodesRenderer (24+ render methods), Writer, SafeStr |
| `src/text.rs` | 1,707 | Index, Value, MultilineValue, Lines, Segment, Reader, BasicReader, BlockReader |
| `src/context.rs` | 606 | Context key-value store, key types |
| `src/scanner/mod.rs` | 603 | re2c-generated HTML/URL scanners |
| `src/scanner/scanner_gen.rs` | 8,996 | re2c-generated scanner code |
| `src/util.rs` | 2,205 | StringMap, TinyVec, escape functions, AsciiWordSet, Prioritized |
| `src/error.rs` | 200 | Error types, CallbackError |
| **Core Engine Modules** (cargo features) | | |
| `src/meta.rs` | 655 | `[meta]` YAML frontmatter parser + unit tests |
| `src/emoji.rs` | 509 | `[emoji]` Emoji shortcode inline parser + renderer |
| `src/footnote.rs` | 749 | `[footnotes]` Footnote parsers, HTML renderer, post-render hook |
| `src/linter.rs` | 1,804 | `[linter]` 25 rules, diagnostics, fix engine, config, suppression |
| `src/diagram.rs` | 554 | `[diagram]` Mermaid parser/renderer (server/client/hybrid) + themes |
| `src/mermaid_theme.rs` | 461 | `[diagram]` syntect → Mermaid theme derivation + tests |
| `src/chunker.rs` | 673 | `[chunker]` MarkdownChunker engine, owned/mmap sources + tests |
| `src/math.rs` | 653 | `[math]` KaTeX rendering, fenced + inline math extensions + tests |
| `src/highlighter.rs` | 813 | `[highlighter]` syntect highlighting, theme registry, detection + tests |
| `src/vscode_theme.rs` | 302 | `[highlighter]` VSCode JSON/JSONC theme converter |
| **Python Bindings** (thin shim layer) | | |
| `mordant-py/src/lib.rs` | ~500 | PyO3 module, core API, lint/fix/batch API, GIL detach |
| `mordant-py/src/document.rs` | 183 | Document wrapper, metadata, walk |
| `mordant-py/src/node.rs` | 437 | Node wrapper, kind-specific properties (emoji/diagram/footnote/heading/code) |
| `mordant-py/src/walker.rs` | 105 | AST walker (DFS/BFS) |
| `mordant-py/src/options.rs` | 143 | ParseOptions, RenderOptions, GfmOptions, ArenaOptions |
| `mordant-py/src/errors.rs` | 33 | Python exception types |
| `mordant-py/src/meta.rs` | 6 | Shim: re-exports core mordant::meta |
| `mordant-py/src/emoji.rs` | 73 | Shim: option pyclasses over core mordant::emoji |
| `mordant-py/src/diagram.rs` | 94 | Shim: option pyclasses over core mordant::diagram, theme-lookup wiring |
| `mordant-py/src/footnote.rs` | 86 | Shim: option pyclasses over core mordant::footnote |
| `mordant-py/src/linter.rs` | 468 | Shim: Diagnostic/FixResult/LintConfig/LintOptions/RuleMetadata pyclasses, rayon batch helpers |
| `mordant-py/src/chunker.rs` | 238 | Shim: ExtractedChunk/MarkdownChunker pyclasses over core engine |
| `mordant-py/src/math.rs` | 53 | Shim: render_math() pyfunction + MathRendererOptions pyclass |
| `mordant-py/src/highlighter.rs` | 87 | Shim: Highlighter pyclass + theme pyfunctions |
| `mordant-py/mordant/__init__.py` | ~100 | Python re-exports: lint, fix, lint_many, fix_many, Diagnostic, FixResult, etc. |
| `mordant-py/mordant/__main__.py` | ~300 | CLI: argparse, formatters (human/json/github), config loading, glob expansion || **Tests** | | |
| `mordant-py/tests/test_core.py` | 14 | Basic CommonMark rendering |
| `mordant-py/tests/test_ast.py` | 61 | Document, Node, Walker, metadata |
| `mordant-py/tests/test_gfm.py` | 9 | GFM extensions |
| `mordant-py/tests/test_options.py` | 17 | Options propagation |
| `mordant-py/tests/test_meta.py` | 41 | YAML frontmatter + thematic break conflict |
| `mordant-py/tests/test_emoji.py` | 29 | Emoji rendering, blacklist, templates, AST access |
| `mordant-py/tests/test_diagram.py` | 17 | Mermaid diagram rendering, options, AST access |
| `mordant-py/tests/test_footnote.py` | 25 | Footnote rendering, options, AST access, interoperability |
| `mordant-py/tests/test_commonmark_spec.py` | 652 | Full CommonMark 0.31.2 spec |
| `mordant-py/tests/test_lint.py` | 133 | 25 rules + fixer + config + CLI + batch API + Phase 8 emoji/frontmatter/fragment anchors |
| `mordant-py/tests/test_chunker.py` | 37 | chunker iteration, heading context, file I/O, edge cases |

---

## 13. Linter Module

The linter module provides a 25-rule Markdown linting engine with diagnostics, fix engine, configuration, suppression, and batch processing. It operates on the parsed AST to detect issues and produce actionable diagnostics.

### 13.1. Architecture Overview

```
Source String
    │
    ▼
┌──────────────┐
│  Mordant     │  ──►  (Arena, NodeRef)
│  Parser       │       Parse-only (no render)
└──────────────┘
    │
    ▼
┌──────────────┐
│  AST          │  ──►  Collected struct (headings, links, code_blocks, etc.)
│  Traversal    │       Single DFS walk collecting rule-relevant data
│  (build())    │
└──────────────┘
    │
    ▼
┌──────────────┐
│  Rule         │  ──►  25 lint rules, each a function(Collected, &mut Vec<Violation>)
│  Engine       │       MD001 (heading-increment), MD009 (no-trailing-spaces),
│               │       MD012 (no-multiple-blanks), MD024 (no-duplicate-heading),
│               │       MD025 (single-h1), MD040 (fenced-code-language),
│               │       MD042 (no-empty-links), MD045 (no-alt-text),
│               │       MD047 (single-trailing-newline), MD010 (no-hard-tabs),
│               │       MD018/MD019/MD020/MD021 (atx/setext spacing),
│               │       MD030/MD031 (proper list spacing), MD032 (bq-spaces),
│               │       MD033/MD034 (no-unbalanced), MD036/MD037/MD038/MD039,
│               │       MD041 (no-repeated), MD043 (no-html), MD044 (no-dup-id),
│               │       MD046 (no-inline-html), MD048 (no-hard-tabs-alt), MD049
└──────────────┘
    │
    ▼
┌──────────────┐
│  Diagnostics  │  ──►  Diagnostic { rule, name, message, line, severity, column, span, fix }
│  Output       │       Fixable flag derived from fix field
└──────────────┘
    │
    ▼
┌──────────────┐
│  Fix Engine   │  ──►  run_fix_with_parser(source, parser) → FixOutcome
│               │       Iterates (max 10): parse fresh → lint → apply current
│               │       pass's FixOps (ReplaceLine/DeleteLine/EnsureFinalNewline/
│               │       SetCodeLanguage) → repeat; re-lints output for `remaining`
└──────────────┘
```

### 13.2. Diagnostic Model

```rust
struct Diagnostic {
    rule: String,         // e.g., "MD001"
    name: String,         // e.g., "heading-increment"
    message: String,      // Human-readable description
    line: Option<usize>,  // Source line number (1-indexed)
    severity: Severity,   // Severity::Warning | Severity::Error | Severity::Info
    column: Option<usize>,// Byte offset within line
    span: Option<(usize, usize)>, // [start_byte, end_byte) in source
    fix: Option<FixOp>,   // Auto-fix operation (None if not fixable)
}
```

### 13.3. Fix Model

```rust
// Line-oriented edits (0-indexed lines); deletions win over replacements.
enum FixOp {
    ReplaceLine { line: usize, text: String },
    DeleteLine { line: usize },
    EnsureFinalNewline,
    SetCodeLanguage { line: usize },  // applied only with default_language
}

struct FixOutcome {
    output: String,             // fixed source
    fixed: Vec<Violation>,      // diagnostics corrected (across passes)
    unfixable: Vec<Violation>,  // diagnostics needing manual attention
    remaining: Vec<Violation>,  // re-lint of output
}
```

The fix loop re-parses on every pass (see §8.9) — a previously parsed
`Arena` is never reused after edits change the source.

### 13.4. Configuration System

Rules are configured via `LintConfig` / `RuleParams`:

```rust
struct RuleParams {
    heading_style: String,           // MD003: "consistent" | "atx" | "setext"
    line_length: usize,              // MD013: max line length (default 80)
    line_length_ignore_threshold: usize,  // MD013: ignore lines below this
    spaces_per_tab: usize,           // MD010: spaces per tab (default 4)
    siblings_only: bool,             // MD024: only compare sibling headings
    default_language: Option<String>, // MD040: default language for fixes
}

struct LintConfig {
    disable: Vec<String>,            // Rule IDs to disable
    enable: Option<Vec<String>>,     // If set, only these rules run
    _enabled_when_default_false: Option<Vec<String>>,
    suppressions: Vec<SuppressionDirective>,  // Parsed from inline comments
    params: RuleParams,              // Per-rule parameters
}
```

### 13.5. Suppression System

Inline suppression comments are parsed at lint time:

```markdown
<!-- markdownlint-disable MD001 -->
# H1

### H3 jump

<!-- markdownlint-enable MD001 -->

<!-- markdownlint-disable-next-line MD009 -->
```

The `SuppressionDirective` struct captures line number, affected rules (or all if unspecified), and action (`disable`, `enable`, `disable-next-line`).

### 13.6. Batch API

Uses `rayon` for thread-parallel processing of multiple files:

```rust
fn lint_many(files: Vec<(String, String)>, cfg: &LintConfig) -> Vec<(String, Vec<Violation>)>
fn fix_many(files: Vec<(String, String)>, cfg: &LintConfig, default_language: Option<&str>) -> Vec<(String, FixOutcome)>
```

- Each file is processed independently on a separate rayon thread
- GIL is released via `py.detach()` for the entire batch operation
- Returns `[(filename, diagnostics), ...]` or `[(filename, FixOutcome), ...]`

### 13.7. Collected Data Structure

Single DFS walk collects all rule-relevant data:

```rust
struct Collected {
    headings: Vec<HeadingInfo>,   // level, line, text
    links: Vec<LinkInfo>,         // destination, line
    images: Vec<ImageInfo>,       // alt, line
    code_blocks: Vec<CodeBlockInfo>, // language, fenced, line
    code_regions: Vec<CodeRegion>,   // start, end, fenced — for line-based rules
    // Phase 8 additions:
    frontmatter_title: Option<String>,  // Extracted from YAML frontmatter
    heading_anchors: Vec<String>,       // Canonical slug anchors for fragment validation
}
```

### 13.8. Phase 8 Accuracy Polish

- **R8.1**: `collect_text()` handles `KindData::Extension` nodes by downcasting to `EmojiData` — emoji shortcode headings now correctly compared by MD024
- **R8.2**: `build()` extracts `title` from YAML frontmatter metadata — MD025 respects frontmatter title
- **R8.3**: Canonical heading anchors (lowercase, hyphenated, no special chars) generated during AST traversal — MD042 validates `#fragment` links against known anchors

### 13.9. Rule Catalog

| ID | Name | Source | Fixable | Description |
|----|------|--------|---------|-------------|
| MD001 | heading-increment | AST | no | Headings increment by 1 |
| MD003 | heading-style | AST | no | Heading style consistency |
| MD009 | no-trailing-spaces | line | yes | No trailing whitespace |
| MD010 | no-hard-tabs | line | yes | No hard tabs (spaces preferred) |
| MD012 | no-multiple-blanks | line | yes | No multiple blank lines |
| MD013 | line-length | line | no | Lines should not exceed max length |
| MD018 | atx-spacing | line | no | ATX heading space after # |
| MD019 | atx-closing-spaces | line | no | ATX leaf headings no closing # |
| MD020 | atx-spacing | line | no | ATX heading space before closing # |
| MD021 | atx-heading-space | line | no | Multiple spaces inside ATX heading |
| MD022 | heading-blank-lines | AST | yes | Headings should have blank lines around them |
| MD024 | no-duplicate-heading | AST | no | No duplicate headings |
| MD025 | single-h1 | AST | no | Single H1 per document |
| MD026 | no-trailing-punctuation | AST | yes | Headings should not end with trailing punctuation |
| MD031 | fenced-code-blocks-working | AST | yes | Fenced code blocks should have blank lines around them |
| MD032 | indented-code-block | AST | no | Indented code blocks should have blank lines around them |
| MD034 | no-bare-urls | AST | no | Bare URLs should be in angle brackets |
| MD040 | fenced-code-language | AST | yes | Fenced code blocks should specify a language |
| MD042 | no-empty-links | AST | no | Links should have a non-empty destination |
| MD045 | no-alt-text | AST | no | Images should have alternate text |
| MD046 | code-block-indentation | AST | no | Fenced code blocks should use 4-space indentation |
| MD047 | single-trailing-newline | line | yes | Files should end with a single trailing newline |
| MD048 | fenced-code-block-punctuation | AST | no | Fenced code blocks should use backticks, not tildes |
| MD049 | emphasis-style | AST | no | Emphasis style consistency |
| MD050 | strong-style | AST | no | Strong style consistency |

### 13.10. Python Bindings — Linter Classes

#### Diagnostic

| Attribute | Type | Description |
|-----------|------|-------------|
| `rule` | `str` | Rule ID (e.g., `"MD001"`) |
| `name` | `str` | Rule name (e.g., `"heading-increment"`) |
| `message` | `str` | Human-readable description |
| `line` | `int \| None` | Source line number (1-indexed) |
| `severity` | `str` | `"warning"` or `"error"` |
| `column` | `int \| None` | Byte offset within line |
| `span` | `tuple[int, int] \| None` | `[start_byte, end_byte)` in source |
| `fixable` | `bool` | True if diagnostic has an auto-fix (ReplaceLine, DeleteLine, EnsureFinalNewline) |

#### FixResult

| Attribute | Type | Description |
|-----------|------|-------------|
| `output` | `str` | Fixed source text |
| `fixed` | `list[Diagnostic]` | Diagnostics that were auto-corrected |
| `unfixable` | `list[Diagnostic]` | Diagnostics that could not be auto-fixed |
| `remaining` | `list[Diagnostic]` | Diagnostics remaining after re-linting output |

#### LintConfig

| Attribute | Type | Default | Description |
|-----------|------|---------|-------------|
| `disable` | `list[str]` | `[]` | Rule IDs to disable |
| `enable` | `list[str] \| None` | `None` | If set, ONLY these rules run |
| `suppressions` | `list[SuppressionDirective]` | `[]` | Parsed from inline comments |
| `params` | `RuleParams` | defaults | Per-rule parameters |

#### RuleParams

| Attribute | Type | Default | Description |
|-----------|------|---------|-------------|
| `heading_style` | `str` | `"consistent"` | MD003: heading style |
| `line_length` | `int` | `80` | MD013: max line length |
| `line_length_ignore_threshold` | `int` | `0` | MD013: ignore lines below this |
| `spaces_per_tab` | `int` | `4` | MD010: spaces per tab |
| `siblings_only` | `bool` | `False` | MD024: only compare sibling headings |
| `default_language` | `str \| None` | `None` | MD040: default language for fixes |

#### LintOptions

| Attribute | Type | Default | Description |
|-----------|------|---------|-------------|
| `disable` | `list[str]` | `[]` | Rule IDs to disable |
| `enable` | `list[str] \| None` | `None` | If set, only these rules run |

#### FixOp (internal, not exposed to Python)

| Variant | Fields | Description |
|---------|--------|-------------|
| `ReplaceLine` | `line: int, text: str` | Replace entire line content |
| `DeleteLine` | `line: int` | Delete entire line |
| `EnsureFinalNewline` | — | Ensure document ends with single newline |
| `SetCodeLanguage` | `line: int` | Insert language on fence line |

#### Severity (internal, not exposed to Python)

| Value | Description |
|-------|-------------|
| `Warning` | Warning severity |
| `Error` | Error severity |

#### SuppressionDirective (internal)

| Attribute | Type | Description |
|-----------|------|-------------|
| `line` | `int` | 0-indexed line number |
| `rules` | `list[str] \| None` | Affected rules (None = all) |
| `action` | `str` | `"disable"`, `"enable"`, `"disable-next-line"` |

### 13.11. Python API

```python
import mordant

# Lint a single document
diagnostics = mordant.lint("# Hello\n\n### Jump\n")
# [Diagnostic(rule='MD001', name='heading-increment', ...)]

# Lint with options
diagnostics = mordant.lint(
    "# Hello\n\n### Jump\n",
    parse_opts=mordant.ParseOptions(meta_table=True),
    lint_opts=mordant.LintOptions(disable=["MD040"]),
    lint_config=mordant.LintConfig(
        disable=["MD040"],
        enable=None,
        params=mordant.RuleParams(heading_style="atx", spaces_per_tab=4),
    ),
)

# Fix a single document
result = mordant.fix("# Title  \n\n\nText")
print(result.output)       # Fixed source
print(result.fixed)        # Diagnostics that were auto-corrected
print(result.unfixable)    # Diagnostics that could not be fixed
print(result.remaining)    # Diagnostics remaining after re-linting

# Fix with options
result = mordant.fix(
    "content",
    parse_opts=mordant.ParseOptions(meta_table=True),
    lint_opts=mordant.LintOptions(disable=["MD040"]),
    default_language="python",
    lint_config=mordant.LintConfig(
        disable=["MD040"],
        params=mordant.RuleParams(default_language="python"),
    ),
)

# Batch lint (parallel)
results = mordant.lint_many([
    ("file1.md", "# Hello\n"),
    ("file2.md", "# Hi\n"),
])
# [("file1.md", [Diagnostic(...)]), ("file2.md", [])]

# Batch fix (parallel)
results = mordant.fix_many([
    ("file1.md", "trailing   \n"),
    ("file2.md", "more trailing  \n"),
])
# [("file1.md", FixResult(output='trailing\n', fixed=[...], unfixable=[], remaining=[])), ...]
```

### 13.12. CLI Usage

```bash
# Basic lint
python -m mordant file1.md file2.md

# Fix in place
python -m mordant --fix file.md

# Dry run (show what would be fixed)
python -m mordant --fix --dry-run file.md

# Output format
python -m mordant --format human file.md    # Default
python -m mordant --format json file.md     # JSON array
python -m mordant --format github file.md   # GitHub Actions annotations

# Config file
python -m mordant --config .markdownlint.json file.md

# Enable/disable specific rules
python -m mordant --enable MD001,MD009 file.md
python -m mordant --disable MD040 file.md

# Default language for code blocks
python -m mordant --fix --default-language python file.md

# Glob patterns
python -m mordant "*.md"

# Directory recursion
python -m mordant ./docs/

# Exit codes
# 0 = no issues found
# 1 = issues found
```

### 13.13. Output Formats

**Human** (default):
```
file.md:1:1 MD001 [warning] heading-increment: Heading incremented by more than 1
file.md:5:1 MD042 [warning] no-empty-links: Link has an empty destination
```

**JSON**:
```json
[
  {
    "file": "file.md",
    "rule": "MD001",
    "name": "heading-increment",
    "message": "Heading incremented by more than 1",
    "line": 1,
    "severity": "warning",
    "column": 1
  }
]
```

**GitHub Actions**:
```
::warning file=file.md,line=1,col=1::MD001: heading-increment - Heading incremented by more than 1
```

---

## Appendix A: Macro Reference (Rust Core)

| Macro | Purpose |
|-------|---------|
| `matches_kind!(arena, ref, Kind)` | Check if node is a given kind |
| `as_kind_data!(arena, ref, Kind)` | Downcast to kind-specific data |
| `as_kind_data_mut!(arena, ref, Kind)` | Mutable downcast |
| `as_type_data!(arena, ref, Block)` | Downcast to type-specific data |
| `as_type_data_mut!(arena, ref, Block)` | Mutable type downcast |
| `matches_extension_kind!(arena, ref, T)` | Check extension kind |
| `as_extension_data!(arena, ref, T)` | Downcast extension data |
| `as_extension_data_mut!(arena, ref, T)` | Mutable extension downcast |
| `md_ast!(arena, Root => { children })` | Build AST programmatically |
| `node_path!(arena, start, method1, method2)` | Traverse node path |

---

## Appendix B: Built-in Block Parsers

| Parser | Priority | Trigger |
|--------|----------|---------|
| `HtmlBlockParser` | 900 | HTML tags |
| `BlockquoteParser` | 800 | `>` |
| `FencedCodeBlockParser` | 700 | ` ``` ` |
| `AtxHeadingParser` | 600 | `#`–`######` |
| `IndentedCodeBlockParser` | 500 | 4+ spaces indent |
| `ListParser` | 300 | `-`, `+`, `*`, `1.`, etc. |
| `ListItemParser` | 400 | Nested list items |
| `ThematicBreakParser` | 200 | `---`, `***`, `___` |
| `SetextHeadingParser` | 100 | `===` / `---` underlines |
| `ParagraphParser` | 1000 | Default fallback |

---

## Appendix C: Built-in Inline Parsers

| Parser | Priority | Trigger |
|--------|----------|---------|
| `CodeSpanParser` | 100 | `` ` `` |
| `LinkParser` | 200 | `[`, `]`, `(`, `)` |
| `AutoLinkParser` | 300 | URLs, emails |
| `RawHtmlParser` | 400 | `<`, `!` |
| `EmphasisParser` | 500 | `*`, `_` |

---

## Appendix D: Node Type System

```
Node
├── type_data: TypeData (Block | Inline)
│   └── Block: source lines, parent/child/sibling relations
│   └── Inline: child nodes (for rich inline like Link, Emphasis)
└── kind_data: KindData (25 variants)
    └── Document, Paragraph, Heading, ThematicBreak, CodeBlock
    └── Blockquote, List, ListItem, HtmlBlock
    └── Text, CodeSpan, Emphasis, Strong, Link, Image, RawHtml
    └── LinkReferenceDefinition, Table, TableHeader, TableBody, TableRow, TableCell
    └── Strikethrough, Diagram, Extension
```

---

## Appendix E: Text Module Types

| Type | Description |
|------|-------------|
| `Value` | Text value enum (Index, String, etc.) |
| `Index` | Byte offset pair (start, end) into source |
| `MultilineValue` | Multi-line text value (Empty, Segments, String) |
| `Lines` | Collection of lines (Empty, Segments, String) |
| `Segment` | Source segment with byte offset |
| `Block` | Array of `Segment` |
| `BlockExt` | Extension trait for `Block` |
| `Reader<'a>` | Reader trait |
| `BasicReader<'a>` | Basic line-based reader |
| `BlockReader<'a>` | Block-level reader for inline parsing |
| `EOS` | End-of-string marker (0xff) |

---

## Appendix F: Util Module Types

| Type | Description |
|------|-------------|
| `StringMap<V>` | String-keyed map (hashbrown or std) |
| `TinyVec<T>` | Small-vector optimization |
| `Prioritized<T>` | Priority-value pair |
| `AsciiWordSet` | Set of ASCII words for attribute filtering |
| `AsciiWordSetOptions` | Options for word set construction |
| `CowByteBuffer<'a>` | Cow-based byte buffer |
| `EscapeUrlOptions` | URL escaping configuration |
| `SafeStr` | Trait for safe string escaping |
| `escape_html()` | HTML entity escaping |
| `escape_url()` | URL escaping |
| `look_up_html5_entity_by_name()` | HTML5 entity lookup |
| `resolve_entity_references()` | Entity reference resolution |
| `resolve_numeric_references()` | Numeric reference resolution |
| `is_space()`, `is_punct()` | Character classification |
| `trim_left()`, `trim_right()` | Trim functions |
| `unescape_puncts()` | Punctuation unescaping |
| `to_link_reference()` | Link reference normalization |
| `collapse_spaces()` | Space collapsing |

---

## Appendix G: Scanner Module

| File | Description |
|------|-------------|
| `scanner/mod.rs` | Scanner trait and public API |
| `scanner/scanner_gen.rs` | re2c-generated HTML tag, URL, entity scanners |

Key scanners: HTML tag detection, URL detection, entity reference detection.
