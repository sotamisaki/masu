//! Mermaid diagrams, drawn in-process by merman.
//!
//! The output is SVG with plain `<text>` labels, measured and drawn with the
//! document's own fonts, so it depends on nothing outside the binary and the
//! project. Anything that could not be drawn is an error: a diagram is never
//! silently left incomplete.

use crate::fonts::FontFile;
use merman::svg::SvgPipeline;
use merman::{
    MermaidConfig, MermaidEngine, OperationControl, RenderOutput, RenderRequest, Renderer,
    SourcePresentationConfig, SvgRequest,
};
use std::fmt::Write;
use typst::text::{Font, FontStyle};

/// Mermaid's own default limit on the length of one diagram.
pub const MAX_SOURCE: usize = 50_000;
pub const MAX_DIAGRAMS: usize = 200;

/// Label size inside the diagram, in SVG units.
const LABEL_PX: f64 = 14.0;
/// Flowcharts take larger units, so that their fixed gaps and frames are
/// smaller beside the words.
const FLOW_LABEL_PX: f64 = 16.0;
/// Printed label size relative to the body text.
const LABEL_SCALE: f64 = 0.9;

pub struct Style<'a> {
    /// The text font and the CJK font, in fallback order.
    pub families: [&'a str; 2],
    /// Body text size of the document, in points.
    pub body_pt: f64,
    pub text_color: &'a str,
}

pub struct Rendered {
    pub drawing: Drawing,
    /// A flowchart drawn once more with tighter spacing and wrapped labels,
    /// for a place where the first would print its labels too small.
    pub narrow: Option<Drawing>,
    /// Size the labels print at when the drawing is not scaled down.
    pub label_pt: f64,
}

pub struct Drawing {
    pub svg: String,
    /// Width at which labels print at their intended size, in points.
    pub width_pt: f64,
    /// Height divided by width.
    pub ratio: f64,
}

/// Whether the diagram is a flowchart, the one kind whose spacing is ours to set.
fn is_flowchart(source: &str) -> bool {
    let mut lines = source.lines().map(str::trim).peekable();
    if lines.peek() == Some(&"---") {
        lines.next();
        lines.by_ref().find(|l| *l == "---");
    }
    lines
        .find(|l| !l.is_empty() && !l.starts_with("%%"))
        .and_then(|l| l.split([' ', ';']).next())
        .is_some_and(|kind| matches!(kind, "flowchart" | "graph" | "flowchart-elk"))
}

/// What a diagram asks for that cannot be drawn offline.
pub fn unsupported_feature(source: &str) -> Option<&'static str> {
    let architecture = source.lines().any(|l| l.trim_start().starts_with("architecture"));
    for line in source.lines().map(str::trim).filter(|l| !l.starts_with("%%")) {
        if line.contains("@{") && (line.contains("img:") || line.contains("icon:")) {
            return Some("image and icon shapes are not supported");
        }
        if line.contains(":fa-") || line.starts_with("::icon(") {
            return Some("icon fonts such as Font Awesome are not supported");
        }
        if architecture && external_icon(line) {
            return Some("only the `cloud`, `database`, `disk`, `internet` and `server` icons are available");
        }
    }
    None
}

/// Whether an architecture `service` or `group` names an icon that is not built
/// in, which would otherwise be drawn as a question mark.
fn external_icon(line: &str) -> bool {
    let Some(rest) = line.strip_prefix("service ").or_else(|| line.strip_prefix("group ")) else {
        return false;
    };
    let head = rest.split('[').next().unwrap_or("");
    let Some(icon) = head.split_once('(').and_then(|(_, r)| r.split_once(')')) else { return false };
    !["cloud", "database", "disk", "internet", "server"].contains(&icon.0.trim())
}

/// Measures lines of text with the fonts that will draw them.
struct Measure {
    fonts: Vec<Font>,
    families: [String; 2],
}

impl Measure {
    /// Whether `c` can only be drawn by the CJK font.
    fn needs_cjk(&self, c: char) -> bool {
        !c.is_ascii() && !self.covers(&self.families[0], c) && self.covers(&self.families[1], c)
    }

    /// The font that draws `c`: the text font, the CJK font, then any other. In
    /// a line that mixes scripts the CJK font comes first, as `assign_cjk` draws it.
    fn font(&self, c: char, weight: u16, mixed: bool) -> Option<&Font> {
        let pick = |family: &str| {
            self.fonts
                .iter()
                .filter(|f| {
                    let info = f.info();
                    info.family.eq_ignore_ascii_case(family)
                        && info.variant.style == FontStyle::Normal
                        && info.coverage.contains(c as u32)
                })
                .min_by_key(|f| f.info().variant.weight.to_number().abs_diff(weight))
        };
        let [text_font, cjk] = &self.families;
        let order = if mixed { [cjk, text_font] } else { [text_font, cjk] };
        order
            .into_iter()
            .find_map(|family| pick(family))
            .or_else(|| self.fonts.iter().find(|f| f.info().coverage.contains(c as u32)))
    }

    fn covers(&self, family: &str, c: char) -> bool {
        self.fonts
            .iter()
            .any(|f| f.info().family.eq_ignore_ascii_case(family) && f.info().coverage.contains(c as u32))
    }

    /// Names the CJK font on every run of a line that holds characters the text
    /// font cannot draw. Inside an SVG, Typst shapes the whole line with each
    /// run's font and, where that font lacks a character, takes a fallback of
    /// its own for the entire run: Latin words beside Japanese would come out
    /// in whichever face it finds first. A line with no such character keeps
    /// the text font.
    fn assign_cjk(&self, svg: &str) -> String {
        let open = format!(
            "<tspan style=\"font-family:'{}'\">",
            self.families[1].replace('&', "&amp;").replace('<', "&lt;")
        );
        // A line starts where the text is given a place of its own.
        let starts_line = |tag: &str| {
            tag.starts_with("<text ")
                || tag == "<text>"
                || (tag.starts_with("<tspan ") && tag.contains(" x=\""))
        };
        let next_tag = |from: &str| from.find('>').map_or(from.len(), |i| i + 1);
        let mixed = |mut rest: &str| {
            while !rest.is_empty() {
                if rest.starts_with('<') {
                    let tag = &rest[..next_tag(rest)];
                    if tag.starts_with("</text>") || starts_line(tag) {
                        return false;
                    }
                    rest = &rest[tag.len()..];
                } else {
                    let end = rest.find('<').unwrap_or(rest.len());
                    if rest[..end].chars().any(|c| self.needs_cjk(c)) {
                        return true;
                    }
                    rest = &rest[end..];
                }
            }
            false
        };
        let mut out = String::with_capacity(svg.len());
        let mut in_text = 0usize;
        let mut line_is_mixed = false;
        let mut rest = svg;
        while !rest.is_empty() {
            if rest.starts_with('<') {
                let tag = &rest[..next_tag(rest)];
                if tag.starts_with("</text>") {
                    in_text = in_text.saturating_sub(1);
                } else if (tag.starts_with("<text ") || tag == "<text>") && !tag.ends_with("/>") {
                    in_text += 1;
                }
                out.push_str(tag);
                rest = &rest[tag.len()..];
                if in_text > 0 && starts_line(tag) {
                    line_is_mixed = mixed(rest);
                }
                continue;
            }
            let end = rest.find('<').unwrap_or(rest.len());
            let (chunk, tail) = rest.split_at(end);
            rest = tail;
            if in_text > 0 && line_is_mixed {
                out.push_str(&open);
                out.push_str(chunk);
                out.push_str("</tspan>");
            } else {
                out.push_str(chunk);
            }
        }
        out
    }

    /// The words of a message in a sequence diagram may stand on a lifeline:
    /// those of a message to itself always do, and those of a long one often.
    /// A white ground behind each keeps the line out of the letters.
    fn ground_messages(&self, svg: &str) -> String {
        let attribute = |tag: &str, name: &str| {
            let value = &tag[tag.find(&format!(" {name}=\""))? + name.len() + 3..];
            value[..value.find('"')?].parse::<f64>().ok()
        };
        let mut out = String::with_capacity(svg.len());
        let mut rest = svg;
        while let Some(start) = rest.find("<text ") {
            let (before, text) = rest.split_at(start);
            out.push_str(before);
            let tag = &text[..text.find('>').map_or(text.len(), |i| i + 1)];
            let words = text[tag.len()..].split('<').next().unwrap_or("");
            if let (true, false, Some(x), Some(y)) = (
                tag.contains("class=\"messageText\""),
                words.is_empty(),
                attribute(tag, "x"),
                attribute(tag, "y"),
            ) {
                // Messages are set at 16 units, one line to an element. Kana
                // and kanji stand taller than Latin letters, so their ground
                // reaches higher.
                let (size, height) = (16.0, 18.0);
                let rise = if words.chars().any(|c| self.needs_cjk(c)) { 2.0 } else { 0.0 };
                let width = self.width(words, size, false) + 4.0;
                let _ = write!(
                    out,
                    "<rect x=\"{:.2}\" y=\"{:.2}\" width=\"{width:.2}\" height=\"{}\" fill=\"#ffffff\" stroke=\"none\"/>",
                    x - width / 2.0,
                    y + size - height / 2.0 - rise,
                    height + rise,
                );
            }
            out.push_str(tag);
            rest = &text[tag.len()..];
        }
        out.push_str(rest);
        out
    }

    fn width(&self, text: &str, size: f64, bold: bool) -> f64 {
        let weight = if bold { 700 } else { 400 };
        let mut em = 0.0;
        let mixed = text.chars().any(|c| self.needs_cjk(c));
        let mut last: Option<(&Font, ttf_parser::Face)> = None;
        for c in text.chars() {
            let advance = self.font(c, weight, mixed).and_then(|font| {
                if !matches!(&last, Some((f, _)) if std::ptr::eq(*f, font)) {
                    last = Some((font, ttf_parser::Face::parse(font.data(), font.index()).ok()?));
                }
                let (_, face) = last.as_ref()?;
                let units = face.glyph_hor_advance(face.glyph_index(c)?)?;
                Some(f64::from(units) / f64::from(face.units_per_em()))
            });
            em += advance.unwrap_or(1.0);
        }
        em * size
    }
}

/// How close a flowchart is drawn. Other diagrams are only drawn `Open`.
#[derive(Clone, Copy)]
enum Tightness {
    Open,
    Narrow,
    Narrower,
}

/// Greyscale, thin frames and dark connectors, in line with the figure guidance
/// in docs/themes.md.
fn config(style: &Style, px: f64, tightness: Tightness) -> MermaidConfig {
    let (wrap, padding, nodes, ranks) = match tightness {
        // Wide enough that short Japanese labels are not broken mid-word; the
        // tighter drawings still hold seven characters.
        Tightness::Open => (270, 6, 24, 40),
        Tightness::Narrow => (112, 4, 24, 32),
        Tightness::Narrower => (112, 2, 16, 16),
    };
    let family = format!("\"{}\", \"{}\"", style.families[0], style.families[1]);
    let text = style.text_color;
    let (fill, soft, frame, line, ground) = ("#f4f4f4", "#fafafa", "#8c8c8c", "#555555", "#ffffff");
    let mut vars = serde_json::json!({
        "fontFamily": family,
        "fontSize": format!("{px}px"),
        "background": ground,
        "primaryColor": fill,
        "primaryTextColor": text,
        "primaryBorderColor": frame,
        "secondaryColor": soft,
        "secondaryTextColor": text,
        "secondaryBorderColor": frame,
        "tertiaryColor": soft,
        "tertiaryTextColor": text,
        "tertiaryBorderColor": frame,
        "lineColor": line,
        "textColor": text,
        "mainBkg": fill,
        "nodeBorder": frame,
        "clusterBkg": soft,
        "clusterBorder": frame,
        "titleColor": text,
        "edgeLabelBackground": ground,
        "actorBkg": fill,
        "actorBorder": frame,
        "actorTextColor": text,
        "actorLineColor": frame,
        "signalColor": line,
        "signalTextColor": text,
        "labelBoxBkgColor": fill,
        "labelBoxBorderColor": frame,
        "labelTextColor": text,
        "loopTextColor": text,
        "noteBkgColor": soft,
        "noteBorderColor": frame,
        "noteTextColor": text,
        "activationBkgColor": fill,
    });
    let charts = serde_json::json!({
        "activationBorderColor": frame,
        "sectionBkgColor": fill,
        "altSectionBkgColor": ground,
        "sectionBkgColor2": fill,
        "taskBkgColor": "#d9d9d9",
        "taskBorderColor": line,
        "taskTextColor": text,
        "taskTextDarkColor": text,
        "taskTextLightColor": text,
        "taskTextOutsideColor": text,
        "activeTaskBkgColor": fill,
        "activeTaskBorderColor": line,
        "doneTaskBkgColor": soft,
        "doneTaskBorderColor": frame,
        "critBkgColor": "#c4c4c4",
        "critBorderColor": "#222222",
        "todayLineColor": line,
        "gridColor": "#d0d0d0",
        "pieStrokeColor": ground,
        "pieStrokeWidth": "1px",
        "pieOuterStrokeColor": frame,
        "pieOuterStrokeWidth": "1px",
        "pieOpacity": "1",
        "pieTitleTextSize": "16px",
        "pieSectionTextColor": text,
    });
    let greys = ["#d4d4d4", "#e6e6e6", "#c2c2c2", "#f0f0f0", "#b4b4b4", "#dddddd"];
    let map = vars.as_object_mut().expect("an object literal");
    if let serde_json::Value::Object(charts) = charts {
        map.extend(charts);
    }
    for i in 0..12 {
        let grey = greys[i % greys.len()];
        map.insert(format!("pie{}", i + 1), grey.into());
        map.insert(format!("cScale{i}"), grey.into());
        map.insert(format!("cScaleLabel{i}"), text.into());
        map.insert(format!("cScaleInv{i}"), frame.into());
    }
    MermaidConfig::from_value(serde_json::json!({
        "theme": "base",
        "fontFamily": family,
        "themeVariables": vars,
        "htmlLabels": false,
        // Every unit of empty space makes the labels print smaller once the
        // chart is fitted to the page, so boxes take the width of their text
        // and stand closer than in a browser.
        "flowchart": {
            "htmlLabels": false,
            "wrappingWidth": wrap,
            "minNodeWidth": 0,
            "padding": padding,
            "nodeSpacing": nodes,
            "rankSpacing": ranks,
            "diagramPadding": 2,
        },
        // A chart narrow enough that its labels survive fitting the page.
        "gantt": {
            "useWidth": 640,
            "fontSize": LABEL_PX,
            "sectionFontSize": LABEL_PX,
            "barHeight": 24,
            "barGap": 6,
            "topPadding": 56,
            "leftPadding": 80,
        },
    }))
}

/// Width and height from the root element's `viewBox`.
fn view_box(svg: &str) -> Option<(f64, f64)> {
    let root = &svg[svg.find("<svg")?..];
    let root = &root[..root.find('>')?];
    let value = &root[root.find("viewBox=\"")? + 9..];
    let mut parts = value[..value.find('"')?].split_whitespace().skip(2).map(str::parse::<f64>);
    let (w, h) = (parts.next()?.ok()?, parts.next()?.ok()?);
    (w.is_finite() && h.is_finite() && w > 0.0 && h > 0.0).then_some((w, h))
}

/// Mermaid lays a half transparent ground under the label of a line, so that
/// the line shows through the words. On paper the ground has to hide it.
fn mask_labels(svg: &str) -> String {
    let mut out = String::with_capacity(svg.len());
    for rule in svg.split_inclusive('}') {
        let ground = rule.contains("edgeLabel") || rule.contains("relationshipLabelBox");
        match rule.find("opacity:0.").filter(|_| ground) {
            Some(at) => {
                let value = &rule[at + "opacity:".len()..];
                let end = value.find([';', '}']).unwrap_or(value.len());
                out.push_str(&rule[..at]);
                out.push_str("opacity:1");
                out.push_str(&value[end..]);
            }
            None => out.push_str(rule),
        }
    }
    out
}

/// Draws one diagram. `index` keeps element ids apart between diagrams.
pub fn render(source: &str, index: usize, style: &Style, files: &[FontFile]) -> Result<Rendered, String> {
    let flowchart = is_flowchart(source);
    let px = if flowchart { FLOW_LABEL_PX } else { LABEL_PX };
    let label_pt = style.body_pt * LABEL_SCALE;
    let drawing = draw(source, index, style, files, px, Tightness::Open)?;
    // Only worth keeping when it is clearly narrower.
    let narrow = if flowchart {
        // Closer ranks narrow some charts and widen others, as the layout then
        // places the line labels differently: take whichever came out narrowest.
        let tight = draw(source, index, style, files, px, Tightness::Narrow)?;
        let closer = draw(source, index, style, files, px, Tightness::Narrower)?;
        let tight = if closer.width_pt < tight.width_pt { closer } else { tight };
        (tight.width_pt < drawing.width_pt * 0.95).then_some(tight)
    } else {
        None
    };
    Ok(Rendered { drawing, narrow, label_pt })
}

fn draw(
    source: &str,
    index: usize,
    style: &Style,
    files: &[FontFile],
    px: f64,
    tightness: Tightness,
) -> Result<Drawing, String> {
    let measure = std::sync::Arc::new(Measure {
        fonts: files.iter().flat_map(|f| f.fonts.clone()).collect(),
        families: style.families.map(str::to_string),
    });
    let measurer = measure.clone();
    let engine = MermaidEngine::new()
        .with_site_config(SourcePresentationConfig::from_config(config(style, px, tightness)));
    let renderer = Renderer::new().with_presentation_engine(engine);
    let mut request = SvgRequest::default();
    request.environment = request.environment.with_line_width_measurer(move |text, text_style| {
        let bold = text_style
            .font_weight
            .as_deref()
            .is_some_and(|w| w.starts_with("bold") || w.parse::<u16>().is_ok_and(|n| n >= 600));
        Some(measurer.width(text, text_style.font_size, bold))
    });
    request.options.diagram_id = Some(format!("masu-diagram-{index}"));
    // Plain SVG text only: no HTML labels, scripts or external resources.
    request.pipeline = Some(SvgPipeline::resvg_safe());
    let output = renderer
        .render(RenderRequest::svg(source, OperationControl::new(), request))
        .map_err(|e| e.to_string())?;
    let RenderOutput::Svg(Some(svg)) = output else {
        return Err("no Mermaid diagram type was recognised".into());
    };
    let svg = measure.assign_cjk(&measure.ground_messages(&mask_labels(svg.svg())));
    if svg.contains("<image") {
        return Err("the diagram embeds an image, which is not supported".into());
    }
    let (w, h) = view_box(&svg).ok_or("the diagram has no size")?;
    let pt_per_unit = style.body_pt * LABEL_SCALE / px;
    Ok(Drawing { svg, width_pt: w * pt_per_unit, ratio: h / w })
}

#[cfg(test)]
mod tests {
    use super::{is_flowchart, mask_labels, unsupported_feature};

    #[test]
    fn flowcharts_are_told_from_other_diagrams() {
        assert!(is_flowchart("%% note\n\nflowchart LR\n a-->b"));
        assert!(is_flowchart("---\ntitle: T\n---\ngraph TD;\n a-->b"));
        assert!(!is_flowchart("sequenceDiagram\n a->>b: graph"));
    }

    #[test]
    fn grounds_under_line_labels_are_opaque() {
        let css = "#d .edgeLabel rect{opacity:0.5;fill:#fff;}#d .box{opacity:0.5;}\
                   #d .relationshipLabelBox{fill:#fff;opacity:0.7}";
        assert_eq!(
            mask_labels(css),
            "#d .edgeLabel rect{opacity:1;fill:#fff;}#d .box{opacity:0.5;}\
             #d .relationshipLabelBox{fill:#fff;opacity:1}"
        );
    }

    #[test]
    fn features_that_would_be_lost_are_refused() {
        for source in [
            "flowchart TD\n A@{ img: \"x.png\" }",
            "flowchart TD\n A@{ icon: \"fa:user\" }",
            "flowchart TD\n A[\"fa:fa-car\"]",
            "mindmap\n root\n  ::icon(fa fa-book)",
            "architecture-beta\n service a(logos:aws)[A]",
        ] {
            assert!(unsupported_feature(source).is_some(), "{source}");
        }
        for source in ["flowchart TD\n A[images: 2] --> B", "architecture-beta\n group g(cloud)[G]"] {
            assert_eq!(unsupported_feature(source), None, "{source}");
        }
    }
}
