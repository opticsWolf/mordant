//! Diagram extension for mordant (core).
//!
//! Parses ```mermaid code blocks and renders them as Mermaid diagrams.
//! Pure-Rust engine; the PyO3 option wrappers live in mordant-py/src/diagram.rs.
//! Supports three rendering modes:
//! - **server**: Server-side SVG rendering via mermaid-rs-renderer (default).
//!   No CDN dependency. On render failure, falls back to raw <pre> output.
//! - **client**: Client-side rendering via Mermaid.js ESM module.
//!   Outputs raw <pre> blocks + a <script type="module"> tag.
//! - **hybrid**: Try server-side rendering; fall back to client-side
//!   (Mermaid.js ESM) if server rendering fails.

use crate::ast::{Arena, InlineChars, KindData, NodeKind, NodeRef, NodeType, PrettyPrint, WalkStatus, pp_indent};
use crate::parser::{self, AnyAstTransformer, AstTransformer, ParserOptions};
use crate::renderer::{self, html, PostRender, Render, RenderNode, TextWrite, NodeRendererRegistry, BoxRenderNode, NodeRenderer, RendererOptions};
use crate::renderer::html::{RendererExtension, RendererExtensionFn};

use crate::text::{Lines, Reader};
use crate::context::{BoolValue, ContextKey, ContextKeyRegistry};
use crate::{as_extension_data, as_extension_data_mut, as_kind_data, matches_kind, Result};
use std::fmt;
use std::fmt::Write as FmtWrite;
use std::rc::Rc;
use std::cell::RefCell;
use std::collections::HashMap;
use core::any::TypeId;

use crate::mermaid_theme::{derive_mermaid_theme, MermaidThemeSpec};
use mermaid_rs_renderer::theme::Theme as MermaidRsTheme;
use mermaid_rs_renderer::{LayoutConfig, RenderOptions};

// ---------------------------------------------------------------------------
// AST Node Data
// ---------------------------------------------------------------------------

/// Diagram node data stored in the arena.
#[derive(Debug)]
pub struct Diagram {
    diagram_type: DiagramType,
    value: Lines,
}

/// An enum representing the type of a diagram.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum DiagramType {
    #[default]
    Mermaid,
}

impl Diagram {
    pub fn new(diagram_type: DiagramType) -> Self {
        Self {
            diagram_type,
            value: Lines::default(),
        }
    }

    pub fn diagram_type(&self) -> DiagramType {
        self.diagram_type
    }

    pub fn value(&self) -> &Lines {
        &self.value
    }

    pub fn set_value(&mut self, value: impl Into<Lines>) {
        self.value = value.into();
    }
}

impl NodeKind for Diagram {
    fn typ(&self) -> NodeType {
        NodeType::LeafBlock
    }

    fn kind_name(&self) -> &'static str {
        "Diagram"
    }
}

impl PrettyPrint for Diagram {
    fn pretty_print(&self, w: &mut dyn FmtWrite, source: &str, level: usize) -> fmt::Result {
        writeln!(w, "{}DiagramType: {:?}", pp_indent(level), self.diagram_type())?;
        write!(w, "{}Value: ", pp_indent(level))?;
        writeln!(w, "[ ")?;
        for line in self.value.iter(source) {
            write!(w, "{}{}", pp_indent(level + 1), line)?;
        }
        writeln!(w)?;
        writeln!(w, "{}]", pp_indent(level))
    }
}

impl InlineChars for Diagram {}

impl From<Diagram> for KindData {
    fn from(d: Diagram) -> Self {
        KindData::Extension(Box::new(d))
    }
}

// ---------------------------------------------------------------------------
// Parser Options
// ---------------------------------------------------------------------------

/// Options for the diagram parser.
#[derive(Debug, Clone, Default)]
pub struct DiagramParserOptions {
    #[allow(dead_code)]
    pub mermaid: MermaidParserOptions,
}

/// Options for the Mermaid diagram parser.
#[derive(Debug, Clone)]
pub struct MermaidParserOptions {
    #[allow(dead_code)]
    pub enabled: bool,
}

impl ParserOptions for DiagramParserOptions {}

impl Default for MermaidParserOptions {
    fn default() -> Self {
        Self { enabled: true }
    }
}

// ---------------------------------------------------------------------------
// Render Mode
// ---------------------------------------------------------------------------

/// How Mermaid diagrams are rendered in HTML output.
#[derive(Debug, Clone, Default, PartialEq)]
pub enum RenderMode {
    /// Server-side SVG rendering via mermaid-rs-renderer.
    /// No CDN dependency. On render failure, outputs raw <pre> (debug mode).
    #[default]
    Server,
    /// Client-side rendering via Mermaid.js ESM module.
    /// Outputs raw <pre> blocks + <script type="module"> tag.
    Client,
    /// Try server-side rendering first; fall back to client-side
    /// (Mermaid.js ESM) if server rendering fails.
    Hybrid,
}

// ---------------------------------------------------------------------------
// Renderer Options
// ---------------------------------------------------------------------------

/// Options for the diagram HTML renderer.
#[derive(Debug, Clone, Default)]
pub struct DiagramHtmlRendererOptions {
    pub mermaid: MermaidHtmlRenderingOptions,
}

impl RendererOptions for DiagramHtmlRendererOptions {}

/// Options for the Mermaid diagram HTML renderer.
#[derive(Debug, Clone)]
pub struct MermaidHtmlRenderingOptions {
    /// How to render diagrams.
    pub render_mode: RenderMode,
    /// URL to the Mermaid JavaScript module (only used for Client/Hybrid fallback).
    pub mermaid_url: String,
    /// Resolved Mermaid theme spec (native mermaid preset or derived syntect theme).
    /// `None` (default) keeps legacy behavior.
    pub theme_spec: MermaidThemeSpec,
}

impl Default for MermaidHtmlRenderingOptions {
    fn default() -> Self {
        Self {
            render_mode: RenderMode::Server,
            mermaid_url: "https://cdn.jsdelivr.net/npm/mermaid@latest/dist/mermaid.esm.min.mjs".to_string(),
            theme_spec: MermaidThemeSpec::None,
        }
    }
}

// ---------------------------------------------------------------------------
// AST Transformer
// ---------------------------------------------------------------------------

#[derive(Debug)]
struct DiagramAstTransformer {
    options: DiagramParserOptions,
}

impl DiagramAstTransformer {
    pub fn with_options(options: DiagramParserOptions) -> Self {
        Self { options }
    }
}

impl AstTransformer for DiagramAstTransformer {
    fn transform(
        &self,
        arena: &mut Arena,
        doc_ref: NodeRef,
        reader: &mut crate::text::BasicReader,
        _ctx: &mut parser::Context,
    ) {
        let source = reader.source();
        let mut target_codes: Vec<NodeRef> = Vec::new();

        // Collect code blocks with mermaid language using recursive walk
        DiagramAstTransformer::collect_mermaid_blocks(arena, doc_ref, source, &mut target_codes, &self.options);

        // Replace mermaid code blocks with Diagram nodes
        for code_ref in target_codes {
            let _code_block = as_kind_data!(arena[code_ref], CodeBlock);
            let lines = _code_block.value().clone();
            let diagram = arena.new_node(Diagram::new(DiagramType::Mermaid));
            as_extension_data_mut!(arena, diagram, Diagram).set_value(lines);
            // Copy source position from original code block so the chunker
            // can slice the raw source correctly.
            if let Some(pos) = arena[code_ref].pos() {
                arena[diagram].set_pos(pos);
            }
            arena[code_ref]
                .parent()
                .unwrap()
                .replace_child(arena, code_ref, diagram);
        }
    }
}

impl DiagramAstTransformer {
    fn collect_mermaid_blocks(
        arena: &Arena,
        node_ref: NodeRef,
        source: &str,
        target_codes: &mut Vec<NodeRef>,
        options: &DiagramParserOptions,
    ) {
        if matches_kind!(arena[node_ref], CodeBlock) {
            let code_block = as_kind_data!(arena[node_ref], CodeBlock);
            if let Some(lang) = code_block.language_str(source) {
                if lang == "mermaid" && options.mermaid.enabled {
                    target_codes.push(node_ref);
                }
            }
        }

        // Recurse into children
        let mut child = arena[node_ref].first_child();
        while let Some(child_ref) = child {
            DiagramAstTransformer::collect_mermaid_blocks(arena, child_ref, source, target_codes, options);
            child = arena[child_ref].next_sibling();
        }
    }
}

impl From<DiagramAstTransformer> for AnyAstTransformer {
    fn from(t: DiagramAstTransformer) -> Self {
        AnyAstTransformer::Extension(Box::new(t))
    }
}

// ---------------------------------------------------------------------------
// Renderer
// ---------------------------------------------------------------------------

const HAS_MERMAID_DIAGRAM: &str = "mordant-diagram-hmd";

/// Precomputed Mermaid theme for rendering (avoids per-node re-derivation).
struct ResolvedMermaidTheme {
    rs_theme: MermaidRsTheme,
    client_vars: HashMap<String, String>,
    /// `Some(name)` => client uses `theme: name` (native preset, no themeVariables).
    /// `None` => client uses `theme: 'base'` + derived `themeVariables`.
    client_native_name: Option<String>,
}

struct DiagramHtmlRenderer<W: TextWrite> {
    _phantom: core::marker::PhantomData<W>,
    _options: DiagramHtmlRendererOptions,
    writer: html::Writer,
    has_mermaid_diagram: ContextKey<BoolValue>,
    resolved: Option<ResolvedMermaidTheme>,
}

/// Render Mermaid source to a standalone SVG string with no HTML wrapper.
///
/// - `Some(theme)` derives Mermaid colors from the supplied Syntect code theme
///   via [`derive_mermaid_theme`], matching the themed HTML diagram renderer.
/// - `None` uses the renderer's default theme (`mermaid_rs_renderer::render`),
///   matching the unthemed HTML diagram renderer.
///
/// The return value is a bare `<svg ...>...</svg>` document suitable for direct
/// SVG consumers (no `<div class="mermaid">` wrapper and no surrounding HTML).
/// Invalid Mermaid syntax or a renderer failure returns a descriptive `Err`;
/// this function does not panic on malformed input.
///
/// # Example
/// ```no_run
/// use mordant::diagram::render_mermaid_svg;
///
/// let svg = render_mermaid_svg("flowchart TD\n    A[Start] --> B[Done]", None)
///     .expect("valid Mermaid source");
/// assert!(svg.contains("<svg"));
/// ```
pub fn render_mermaid_svg(
    source: &str,
    theme: Option<&syntect::highlighting::Theme>,
) -> std::result::Result<String, String> {
    match theme {
        Some(syn_theme) => {
            let scheme = derive_mermaid_theme(syn_theme);
            render_mermaid_svg_with_theme(source, Some(&scheme.rs_theme))
        }
        None => render_mermaid_svg_with_theme(source, None),
    }
}

/// Internal Mermaid SVG rendering shared by the standalone helper and the HTML
/// diagram renderer. Converts renderer failures and panics into `Err` so
/// untrusted diagram source cannot unwind into callers.
fn render_mermaid_svg_with_theme(
    source: &str,
    theme: Option<&MermaidRsTheme>,
) -> std::result::Result<String, String> {
    let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| match theme {
        Some(theme) => mermaid_rs_renderer::render_with_options(
            source,
            RenderOptions {
                theme: theme.clone(),
                layout: LayoutConfig::default(),
            },
        ),
        None => mermaid_rs_renderer::render(source),
    }));
    match result {
        Ok(Ok(svg)) => Ok(svg),
        Ok(Err(err)) => Err(format!("Failed to render Mermaid diagram: {err}")),
        Err(_) => Err("Mermaid renderer panicked while rendering diagram".to_string()),
    }
}

fn resolve_for_render(spec: &MermaidThemeSpec) -> Option<ResolvedMermaidTheme> {
    match spec {
        MermaidThemeSpec::Native { theme, name } => Some(ResolvedMermaidTheme {
            rs_theme: theme.clone(),
            client_vars: HashMap::new(),
            client_native_name: Some(name.clone()),
        }),
        MermaidThemeSpec::Derived(syn) => {
            let s = derive_mermaid_theme(syn);
            Some(ResolvedMermaidTheme {
                rs_theme: s.rs_theme,
                client_vars: s.client_vars,
                client_native_name: None,
            })
        }
        MermaidThemeSpec::None => None,
    }
}

impl<W: TextWrite> DiagramHtmlRenderer<W> {
    fn new(
        html_opts: html::Options,
        options: DiagramHtmlRendererOptions,
        reg: Rc<RefCell<ContextKeyRegistry>>,
    ) -> Self {
        let has_mermaid_diagram = reg
            .borrow_mut()
            .get_or_create::<BoolValue>(HAS_MERMAID_DIAGRAM);
        let resolved = resolve_for_render(&options.mermaid.theme_spec);
        Self {
            _phantom: core::marker::PhantomData,
            _options: options,
            writer: html::Writer::with_options(html_opts),
            has_mermaid_diagram,
            resolved,
        }
    }
}

impl<W: TextWrite> RenderNode<W> for DiagramHtmlRenderer<W> {
    fn render_node<'a>(
        &self,
        w: &mut W,
        source: &'a str,
        arena: &'a Arena,
        node_ref: NodeRef,
        entering: bool,
        ctx: &mut renderer::Context,
    ) -> Result<WalkStatus> {
        let kd = as_extension_data!(arena, node_ref, Diagram);
        if entering {
            let diagram_value: String = {
                let mut buf = String::new();
                for line in kd.value().iter(source) {
                    buf.push_str(&line);
                }
                buf
            };
            let mode = &self._options.mermaid.render_mode;

            match mode {
                RenderMode::Server => {
                    let rendered = match &self.resolved {
                        Some(r) => render_mermaid_svg_with_theme(&diagram_value, Some(&r.rs_theme)),
                        None => render_mermaid_svg_with_theme(&diagram_value, None),
                    };
                    match rendered {
                        Ok(svg) => {
                            self.writer
                                .write_html(w, &format!("<div class=\"mermaid\">{}</div>", svg))?;
                        }
                        Err(_) => {
                            self.writer.write_safe_str(w, "<pre class=\"mermaid\">\n")?;
                            for line in kd.value().iter(source) {
                                self.writer.raw_write(w, &line)?;
                            }
                            self.writer.write_safe_str(w, "</pre>\n")?;
                        }
                    }
                }

                RenderMode::Client => {
                    // Pure client-side: output raw <pre> and flag for script injection
                    ctx.insert(self.has_mermaid_diagram, true);
                    self.writer.write_safe_str(w, "<pre class=\"mermaid\">\n")?;
                    for line in kd.value().iter(source) {
                        self.writer.raw_write(w, &line)?;
                    }
                }

                RenderMode::Hybrid => {
                    let rendered = match &self.resolved {
                        Some(r) => {
                            render_mermaid_svg_with_theme(&diagram_value, Some(&r.rs_theme)).ok()
                        }
                        None => render_mermaid_svg_with_theme(&diagram_value, None).ok(),
                    };
                    match rendered {
                        Some(svg) => {
                            self.writer.write_html(w, &format!("<div class=\"mermaid\">{}</div>", svg))?;
                        }
                        None => {
                            // Server failed — fall back to client-side
                            ctx.insert(self.has_mermaid_diagram, true);
                            self.writer.write_safe_str(w, "<pre class=\"mermaid\">\n")?;
                            for line in kd.value().iter(source) {
                                self.writer.raw_write(w, &line)?;
                            }
                        }
                    }
                }
            }
        } else {
            // Exiting node — close the appropriate tag
            let mode = &self._options.mermaid.render_mode;
            match mode {
                RenderMode::Server => self.writer.write_safe_str(w, "</div>\n")?,
                RenderMode::Client | RenderMode::Hybrid => self.writer.write_safe_str(w, "</pre>\n")?,
            }
        }
        Ok(WalkStatus::Continue)
    }
}

struct DiagramPostRenderHook<W: TextWrite> {
    _phantom: core::marker::PhantomData<W>,
    writer: html::Writer,
    options: DiagramHtmlRendererOptions,
    has_mermaid_diagram: ContextKey<BoolValue>,
    resolved: Option<ResolvedMermaidTheme>,
}

impl<W: TextWrite> DiagramPostRenderHook<W> {
    pub fn new(
        html_opts: html::Options,
        options: DiagramHtmlRendererOptions,
        reg: Rc<RefCell<ContextKeyRegistry>>,
    ) -> Self {
        let has_mermaid_diagram = reg
            .borrow_mut()
            .get_or_create::<BoolValue>(HAS_MERMAID_DIAGRAM);
        let resolved = resolve_for_render(&options.mermaid.theme_spec);
        Self {
            _phantom: core::marker::PhantomData,
            writer: html::Writer::with_options(html_opts),
            options,
            has_mermaid_diagram,
            resolved,
        }
    }
}

impl<W: TextWrite> PostRender<W> for DiagramPostRenderHook<W> {
    fn post_render(
        &self,
        w: &mut W,
        _source: &str,
        _arena: &Arena,
        _node_ref: NodeRef,
        _render: &dyn Render<W>,
        ctx: &mut renderer::Context,
    ) -> Result<()> {
        // Never inject script tag in server mode
        if self.options.mermaid.render_mode == RenderMode::Server {
            return Ok(());
        }

        // Client or Hybrid mode: inject Mermaid.js script only if at least
        // one diagram fell back to <pre> (flagged by has_mermaid_diagram).
        if *ctx.get(self.has_mermaid_diagram).unwrap_or(&false) {
            let url = &self.options.mermaid.mermaid_url;
            match &self.resolved {
                // Native mermaid theme: let mermaid.js apply it directly.
                Some(r) if r.client_native_name.is_some() => {
                    let name = r.client_native_name.as_ref().unwrap();
                    self.writer.write_html(
                        w,
                        &format!(
                            r#"<script type="module">
import mermaid from '{}';
mermaid.initialize({{ startOnLoad: true, theme: '{}' }});
</script>
"#,
                            url, name
                        ),
                    )?;
                }
                // Derived syntect theme: custom "base" theme + themeVariables.
                Some(r) => {
                    let vars = serde_json::to_string(&r.client_vars)
                        .unwrap_or_else(|_| " {}".to_string());
                    self.writer.write_html(
                        w,
                        &format!(
                            r#"<script type="module">
import mermaid from '{}';
mermaid.initialize({{ startOnLoad: true, theme: 'base', themeVariables: {} }});
</script>
"#,
                            url, vars
                        ),
                    )?;
                }
                // Legacy: bare import, no initialize.
                None => {
                    self.writer.write_html(
                        w,
                        &format!(
                            r#"<script type="module">
import mermaid from '{}';
</script>
"#,
                            url
                        ),
                    )?;
                }
            }
        }
        Ok(())
    }
}

impl<'cb, W> NodeRenderer<'cb, W> for DiagramHtmlRenderer<W>
where
    W: TextWrite + 'cb,
{
    fn register_node_renderer_fn(self, nrr: &mut impl NodeRendererRegistry<'cb, W>) {
        nrr.register_node_renderer_fn(TypeId::of::<Diagram>(), BoxRenderNode::new(self));
    }
}

// ---------------------------------------------------------------------------
// Extension Functions
// ---------------------------------------------------------------------------

/// Returns a parser extension that parses diagrams.
pub fn diagram_parser_extension(options: impl Into<DiagramParserOptions>) -> impl parser::ParserExtension {
    parser::ParserExtensionFn::new(|p: &mut parser::Parser| {
        p.add_ast_transformer(DiagramAstTransformer::with_options, options.into(), 100);
    })
}

/// Returns a renderer extension that renders diagrams in HTML.
pub fn diagram_html_renderer_extension<'cb, W>(
    options: impl Into<DiagramHtmlRendererOptions>,
) -> impl RendererExtension<'cb, W>
where
    W: TextWrite + 'cb,
{
    RendererExtensionFn::new(move |r: &mut html::Renderer<'cb, W>| {
        let options = options.into();
        r.add_post_render_hook(DiagramPostRenderHook::new, options.clone(), 500);
        r.add_node_renderer(DiagramHtmlRenderer::new, options);
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::str::FromStr;
    use syntect::highlighting::{
        Color, ScopeSelectors, StyleModifier, Theme, ThemeItem, ThemeSettings,
    };

    fn test_theme(bg: (u8, u8, u8), line: (u8, u8, u8), string_color: (u8, u8, u8)) -> Theme {
        let color = |(r, g, b)| Color { r, g, b, a: 0xff };
        let item = |scope: &str, rgb| ThemeItem {
            scope: ScopeSelectors::from_str(scope).expect("valid scope selector"),
            style: StyleModifier {
                foreground: Some(color(rgb)),
                ..Default::default()
            },
        };
        Theme {
            name: Some("Diagram Test Theme".to_string()),
            author: None,
            settings: ThemeSettings {
                background: Some(color(bg)),
                foreground: Some(color((0xee, 0xee, 0xee))),
                ..Default::default()
            },
            scopes: vec![item("keyword", line), item("string", string_color)],
        }
    }

    #[test]
    fn render_mermaid_svg_returns_bare_svg() {
        let source = "flowchart TD\n    A[Start] --> B[Done]";
        let svg = render_mermaid_svg(source, None).expect("valid flowchart should render");
        assert!(
            svg.trim_start().starts_with("<svg"),
            "bare svg root expected: {svg}"
        );
        assert!(svg.contains("</svg>"), "svg should be closed");
        assert_eq!(svg.matches("<svg").count(), 1, "single svg root expected");
        assert!(!svg.contains("<div"), "no HTML wrapper expected: {svg}");
        assert!(
            !svg.contains("class=\"mermaid\""),
            "no mermaid wrapper class expected"
        );
    }

    #[test]
    fn render_mermaid_svg_applies_syntect_theme_colors() {
        let source = "flowchart LR\n    A[Alpha] --> B[Beta]";
        let first_theme = test_theme((0x11, 0x22, 0x33), (0xaa, 0x11, 0x22), (0x22, 0xbb, 0x33));
        let second_theme = test_theme((0x44, 0x55, 0x66), (0x12, 0x99, 0xcc), (0xcc, 0x88, 0x11));

        let first_scheme = derive_mermaid_theme(&first_theme);
        let second_scheme = derive_mermaid_theme(&second_theme);

        let first_svg =
            render_mermaid_svg(source, Some(&first_theme)).expect("themed flowchart should render");
        let second_svg = render_mermaid_svg(source, Some(&second_theme))
            .expect("themed flowchart should render");

        assert!(
            first_svg.contains(&first_scheme.rs_theme.background),
            "first background {} should appear in SVG",
            first_scheme.rs_theme.background
        );
        assert!(
            first_svg.contains(&first_scheme.rs_theme.line_color),
            "first line color {} should appear in SVG",
            first_scheme.rs_theme.line_color
        );
        assert!(
            second_svg.contains(&second_scheme.rs_theme.background),
            "second background {} should appear in SVG",
            second_scheme.rs_theme.background
        );
        assert!(
            second_svg.contains(&second_scheme.rs_theme.line_color),
            "second line color {} should appear in SVG",
            second_scheme.rs_theme.line_color
        );
        assert_ne!(
            first_svg, second_svg,
            "different themes should produce different SVG"
        );
        assert_ne!(
            first_scheme.rs_theme.background, second_scheme.rs_theme.background,
            "test themes should derive different backgrounds"
        );
    }

    #[test]
    fn render_mermaid_svg_invalid_source_returns_err() {
        let invalid = "this is definitely not a mermaid diagram";
        let err = render_mermaid_svg(invalid, None)
            .expect_err("invalid Mermaid source should fail");
        assert!(!err.is_empty(), "error should explain the failure: {err}");
        assert!(
            err.to_lowercase().contains("mermaid") || err.to_lowercase().contains("unexpected"),
            "error should be descriptive: {err}"
        );

        let themed_err = render_mermaid_svg(
            invalid,
            Some(&test_theme((0, 0, 0), (0xff, 0, 0), (0, 0xff, 0))),
        );
        assert!(
            themed_err.is_err(),
            "malformed source should not panic and should error"
        );
    }

    #[test]
    fn mermaid_fence_is_plain_code_without_diagram_parser() {
        let mut out = String::new();
        let f = crate::new_markdown_to_html(
            crate::parser::Options::default(),
            html::Options::default(),
            crate::parser::NO_EXTENSIONS,
            html::NO_EXTENSIONS,
        );
        f(&mut out, "```mermaid\nflowchart TD\n    A --> B\n```").unwrap();
        assert!(
            out.contains("language-mermaid"),
            "without the diagram parser, mermaid stays a normal code block: {out}"
        );
        assert!(
            !out.contains("<svg"),
            "no SVG should be emitted without the diagram renderer"
        );
    }
}
