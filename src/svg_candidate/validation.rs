//! Independent XML/geometry admission for a deliberately narrow static SVG subset.
use std::collections::BTreeSet;
use std::str::FromStr;
use anyhow::{Context, Result, bail, ensure};
use roxmltree::{Document, Node, ParsingOptions};
use serde_json::json;
use super::model::SvgFacts;

const SVG: &str = "http://www.w3.org/2000/svg";
const XML: &str = "http://www.w3.org/XML/1998/namespace";
const XLINK: &str = "http://www.w3.org/1999/xlink";
const MAX_NODES: u32 = 100_000;

pub fn inspect(bytes: &[u8]) -> Result<SvgFacts> {
    let text = std::str::from_utf8(bytes).context("SVG must be UTF-8")?;
    ensure!(!text.contains("<!DOCTYPE"), "DTD declarations are outside the SVG profile");
    let doc = Document::parse_with_options(text, ParsingOptions {
        allow_dtd: false, nodes_limit: MAX_NODES, entity_resolver: None,
    }).context("invalid or unsupported SVG XML")?;
    let root = doc.root_element();
    ensure!(root.tag_name().namespace() == Some(SVG) && root.tag_name().name() == "svg",
        "root must be an SVG-namespace svg element");
    let width = viewport_length(root.attribute("width").context("explicit width required")?)?;
    let height = viewport_length(root.attribute("height").context("explicit height required")?)?;
    let vb = numbers(root.attribute("viewBox").context("explicit viewBox required")?)?;
    ensure!(vb.len() == 4 && vb[2] > 0.0 && vb[3] > 0.0, "viewBox needs four finite numbers and positive extent");
    for (origin, extent) in [(vb[0], vb[2]), (vb[1], vb[3])] {
        let minimum = origin as f32;
        let maximum = minimum + extent as f32;
        ensure!(maximum.is_finite() && maximum > minimum,
            "viewBox extent collapses in the declared renderer's f32 domain");
    }
    ensure!((1024.0_f64 * (height / width)).ceil() * 1024.0 * 4.0 <= 32.0 * 1024.0 * 1024.0,
        "declared comparison viewport exceeds decoded byte ceiling");
    let mut ids = BTreeSet::new();
    let mut references = BTreeSet::new();
    let mut canonical = blake3::Hasher::new();
    canonical.update(b"optiflow.svg-static-semantic.v1\0");
    let mut semantic_bytes = 0;
    let mut edges = BTreeSet::new();
    let mut metadata_bytes = 0;
    let mut metadata_nodes = 0;
    let mut count = 0;
    for node in doc.root().descendants().filter(|node| !node.is_root()) {
        count += 1;
        let depth = node.ancestors().filter(Node::is_element).count();
        ensure!(depth <= 64, "SVG nesting exceeds the profile");
        let protected = node.ancestors().any(|parent| {
            parent.is_element() && parent.tag_name().namespace() == Some(SVG)
                && matches!(parent.tag_name().name(), "title" | "desc" | "metadata")
        });
        if node.is_element() {
            let name = node.tag_name().name();
            ensure!(!matches!(name, "script" | "foreignObject"), "active content is outside the SVG profile");
            let metadata = node.ancestors().any(|parent| {
                parent.is_element() && parent.tag_name().namespace() == Some(SVG)
                    && parent.tag_name().name() == "metadata"
            });
            if metadata { metadata_element(node)?; }
            if !metadata {
                ensure!(node.tag_name().namespace() == Some(SVG), "unknown drawing namespace");
                ensure!(matches!(name,
                    "svg" | "g" | "defs" | "path" | "rect" | "circle" | "ellipse" | "line"
                    | "polyline" | "polygon" | "linearGradient" | "radialGradient" | "stop"
                    | "clipPath" | "mask" | "use" | "title" | "desc"), "unsupported SVG element {name}");
                ensure!(name != "svg" || node == root, "nested viewports are outside the SVG profile");
                if matches!(name, "title" | "desc") {
                    ensure!(node.children().all(|child| child.is_text() || child.is_comment()),
                        "accessibility descriptions must be plain text");
                }
            }
            if metadata {
                metadata_nodes += 1;
                ensure!(metadata_nodes <= 2048, "metadata node ceiling exceeded");
                if name == "metadata" && node.tag_name().namespace() == Some(SVG) {
                    metadata_bytes += node.range().len();
                    ensure!(metadata_bytes <= 256 * 1024, "metadata byte ceiling exceeded");
                }
            }
            ensure!(node.attributes().len() <= 128, "SVG attribute count exceeds profile");
            let mut node_references = BTreeSet::new();
            let mut attributes = Vec::new();
            for attr in node.attributes() {
                let name = attr.name();
                let value = attr.value();
                ensure!(!name.to_ascii_lowercase().starts_with("on"), "event attributes are unsupported");
                if name == "id" && (attr.namespace().is_none() || attr.namespace() == Some(XML)) {
                    ensure!(!value.is_empty() && !value.chars().any(char::is_whitespace), "invalid SVG id");
                    ensure!(ids.insert(value.to_owned()), "duplicate SVG id");
                }
                if !metadata {
                    attribute(name, attr.namespace(), value, &mut node_references)?;
                } else {
                    ensure!(matches!(attr.namespace(), None | Some(XML)
                        | Some("http://www.w3.org/1999/02/22-rdf-syntax-ns#")
                        | Some("http://purl.org/dc/elements/1.1/")
                        | Some("http://creativecommons.org/ns#")), "unsupported metadata attribute namespace");
                }
                attributes.push((attr.namespace().unwrap_or(""), name, value));
            }
            attributes.sort_unstable();
            references.extend(node_references.iter().cloned());
            for ancestor in node.ancestors().filter(Node::is_element) {
                if let Some(attr) = ancestor.attributes().find(|attr| attr.name() == "id"
                    && (attr.namespace().is_none() || attr.namespace() == Some(XML))) {
                    let id = attr.value();
                    for target in &node_references {
                        ensure!(edges.len() < 100_000, "SVG reference graph exceeds profile");
                        edges.insert((id.to_owned(), target.clone()));
                    }
                }
            }
            let parent = node.parent_element();
            let mut namespaces = Vec::new();
            ensure!(node.namespaces().len() <= 32, "SVG namespace count exceeds profile");
            for ns in node.namespaces() {
                ensure!(ns.name().unwrap_or("").len() <= 128 && ns.uri().len() <= 512,
                    "SVG namespace binding exceeds profile");
                let inherited = parent.is_some_and(|parent| parent.namespaces()
                    .any(|old| old.name() == ns.name() && old.uri() == ns.uri()));
                if !inherited { namespaces.push((ns.name().unwrap_or(""), ns.uri())); }
            }
            namespaces.sort_unstable();
            record(&mut canonical, &mut semantic_bytes,
                &json!([depth, "element", node.tag_name().namespace(), name, attributes, namespaces]))?;
        } else if node.is_comment() {
            record(&mut canonical, &mut semantic_bytes, &json!([depth, "comment", node.text().unwrap_or("")]))?;
        } else if node.is_text() {
            let value = node.text().unwrap_or("");
            if protected {
                record(&mut canonical, &mut semantic_bytes, &json!([depth, "text", value]))?;
            } else {
                ensure!(value.trim().is_empty(), "drawing text/fonts are outside the SVG profile");
            }
        } else {
            bail!("processing instructions are outside the SVG profile");
        }
    }
    ensure!(references.iter().all(|reference| ids.contains(reference)), "unresolved local SVG/ARIA reference");
    acyclic(&ids, &edges)?;
    Ok(SvgFacts {
        width, height, view_box: [vb[0], vb[1], vb[2], vb[3]], nodes: count,
        ids: ids.into_iter().collect(), references: references.into_iter().collect(),
        semantic_blake3: canonical.finalize().to_hex().to_string(),
    })
}
pub fn compare(source: &SvgFacts, candidate: &SvgFacts) -> Result<()> {
    ensure!(source.width == candidate.width && source.height == candidate.height
        && source.view_box == candidate.view_box, "SVG viewport/dimensions changed");
    ensure!(source.ids == candidate.ids && source.references == candidate.references,
        "SVG IDs or local reference graph changed");
    ensure!(source.semantic_blake3 == candidate.semantic_blake3,
        "SVG semantic geometry, namespaces, metadata, accessibility, or license comments changed");
    Ok(())
}
fn bounded(value: f64) -> Result<f64> {
    ensure!(value.is_finite() && value.abs() <= 1_000_000_000.0
        && (value == 0.0 || value as f32 != 0.0), "SVG number exceeds finite renderer geometry bound");
    Ok(value)
}
fn viewport_length(value: &str) -> Result<f64> {
    let length = svgtypes::Length::from_str(value)?;
    ensure!(matches!(length.unit, svgtypes::LengthUnit::None | svgtypes::LengthUnit::Px),
        "viewport dimensions must be explicit pixels");
    let number = bounded(length.number)?;
    ensure!(number >= 1.0 && number <= 16_384.0 && number.fract() == 0.0,
        "viewport dimension must be an integral pixel size within the profile");
    Ok(number)
}
fn numbers(value: &str) -> Result<Vec<f64>> {
    let mut result = Vec::new();
    for number in svgtypes::NumberListParser::from(value.trim()) {
        ensure!(result.len() < 100_000, "SVG number list exceeds profile");
        result.push(bounded(number?)?);
    }
    ensure!(!result.is_empty(), "empty SVG number list");
    Ok(result)
}
fn local(value: &str, references: &mut BTreeSet<String>) -> Result<()> {
    let id = value.strip_prefix('#').context("external SVG resources are unsupported")?;
    ensure!(!id.is_empty() && !id.chars().any(|c| c.is_whitespace() || c.is_control()),
        "invalid local SVG reference");
    references.insert(id.to_owned());
    Ok(())
}
fn attribute(name: &str, namespace: Option<&str>, value: &str, references: &mut BTreeSet<String>) -> Result<()> {
    if namespace == Some(XML) && matches!(name, "lang" | "space" | "id") { return Ok(()); }
    if name == "href" && (namespace.is_none() || namespace == Some(XLINK)) {
        return local(value, references);
    }
    ensure!(namespace.is_none(), "unknown drawing attribute namespace");
    match name {
        "id" | "role" | "aria-label" | "aria-hidden" | "focusable" | "version" => {}
        "aria-labelledby" | "aria-describedby" => {
            ensure!(!value.trim().is_empty(), "empty ARIA reference");
            for id in value.split_whitespace() { local(&format!("#{id}"), references)?; }
        }
        "viewBox" => { ensure!(numbers(value)?.len() == 4, "invalid viewBox length"); }
        "preserveAspectRatio" => { let _ = svgtypes::AspectRatio::from_str(value)?; }
        "transform" | "gradientTransform" => {
            let t = svgtypes::Transform::from_str(value)?;
            for n in [t.a, t.b, t.c, t.d, t.e, t.f] { bounded(n)?; }
        }
        "d" => path(value)?,
        "points" => { let n = numbers(value)?; ensure!(n.len() >= 4 && n.len() % 2 == 0, "invalid point pairs"); }
        "stroke-dasharray" if value == "none" => {}
        "stroke-dasharray" => { ensure!(numbers(value)?.iter().all(|n| *n >= 0.0), "negative dash length"); }
        "x" | "y" | "x1" | "x2" | "y1" | "y2" | "cx" | "cy" | "r" | "rx" | "ry"
        | "width" | "height" | "stroke-width" | "stroke-dashoffset" | "offset" => {
            let n = svgtypes::Length::from_str(value)?;
            ensure!(matches!(n.unit, svgtypes::LengthUnit::None | svgtypes::LengthUnit::Px | svgtypes::LengthUnit::Percent),
                "font/physical geometry units are outside the SVG profile");
            bounded(n.number)?;
            if matches!(name, "r" | "rx" | "ry" | "width" | "height" | "stroke-width") {
                ensure!(n.number >= 0.0, "negative geometric extent");
            }
        }
        "opacity" | "fill-opacity" | "stroke-opacity" | "stop-opacity" => {
            let n = bounded(svgtypes::Number::from_str(value)?.0)?;
            ensure!((0.0..=1.0).contains(&n), "opacity is outside zero to one");
        }
        "pathLength" => { ensure!(bounded(svgtypes::Number::from_str(value)?.0)? >= 0.0, "negative pathLength"); }
        "stroke-miterlimit" => { ensure!(bounded(svgtypes::Number::from_str(value)?.0)? >= 1.0, "miter limit below one"); }
        "fill" | "stroke" | "stop-color" | "color" => {
            if value == "none" || value == "currentColor" { return Ok(()); }
            if let Some(iri) = value.strip_prefix("url(").and_then(|s| s.strip_suffix(')')) {
                local(iri, references)?;
            } else { let _ = svgtypes::Color::from_str(value)?; }
        }
        "clip-path" | "mask" => {
            if value != "none" {
                let iri = value.strip_prefix("url(").and_then(|s| s.strip_suffix(')')).context("unsupported resource value")?;
                local(iri, references)?;
            }
        }
        "fill-rule" | "clip-rule" => ensure!(matches!(value, "nonzero" | "evenodd"), "unsupported fill rule"),
        "stroke-linecap" => ensure!(matches!(value, "butt" | "round" | "square"), "unsupported line cap"),
        "stroke-linejoin" => ensure!(matches!(value, "miter" | "round" | "bevel"), "unsupported line join"),
        "display" => ensure!(matches!(value, "inline" | "none"), "unsupported display"),
        "visibility" => ensure!(matches!(value, "visible" | "hidden" | "collapse"), "unsupported visibility"),
        "gradientUnits" | "clipPathUnits" | "maskUnits" | "maskContentUnits" =>
            ensure!(matches!(value, "objectBoundingBox" | "userSpaceOnUse"), "unsupported resource units"),
        "spreadMethod" => ensure!(matches!(value, "pad" | "reflect" | "repeat"), "unsupported gradient spread"),
        "shape-rendering" => ensure!(matches!(value, "auto" | "optimizeSpeed" | "crispEdges" | "geometricPrecision"), "unsupported shape rendering"),
        _ if name.starts_with("data-") => {}
        _ => bail!("unsupported SVG attribute {name}"),
    }
    Ok(())
}
fn path(value: &str) -> Result<()> {
    use svgtypes::PathSegment as P;
    let mut count = 0;
    for segment in svgtypes::PathParser::from(value) {
        count += 1;
        ensure!(count <= 100_000, "SVG path exceeds segment ceiling");
        let segment = segment?;
        ensure!(count != 1 || matches!(segment, P::MoveTo { .. }), "path must begin with moveto");
        let coordinates: Vec<f64> = match segment {
            P::MoveTo { x, y, .. } | P::LineTo { x, y, .. } | P::SmoothQuadratic { x, y, .. } => vec![x,y],
            P::HorizontalLineTo { x, .. } => vec![x],
            P::VerticalLineTo { y, .. } => vec![y],
            P::CurveTo { x1,y1,x2,y2,x,y,.. } => vec![x1,y1,x2,y2,x,y],
            P::SmoothCurveTo { x2,y2,x,y,.. } => vec![x2,y2,x,y],
            P::Quadratic { x1,y1,x,y,.. } => vec![x1,y1,x,y],
            P::EllipticalArc { rx,ry,x_axis_rotation,x,y,.. } => {
                ensure!(rx >= 0.0 && ry >= 0.0, "negative arc radius");
                vec![rx,ry,x_axis_rotation,x,y]
            }
            P::ClosePath { .. } => vec![],
        };
        for coordinate in coordinates { bounded(coordinate)?; }
    }
    ensure!(count > 0, "empty path is outside profile");
    Ok(())
}

fn acyclic(ids: &BTreeSet<String>, edges: &BTreeSet<(String, String)>) -> Result<()> {
    use std::collections::{BTreeMap, VecDeque};
    let mut indegrees: BTreeMap<_, usize> = ids.iter().cloned().map(|id| (id, 0)).collect();
    let mut outgoing: BTreeMap<&str, Vec<&str>> = BTreeMap::new();
    for (from, to) in edges {
        *indegrees.get_mut(to).context("unknown SVG reference")? += 1;
        outgoing.entry(from).or_default().push(to);
    }
    let mut ready: VecDeque<_> = indegrees.iter().filter(|(_, n)| **n == 0).map(|(id, _)| id.clone()).collect();
    let mut visited = 0;
    while let Some(id) = ready.pop_front() {
        visited += 1;
        for target in outgoing.get(id.as_str()).into_iter().flatten() {
            let degree = indegrees.get_mut(*target).context("unknown SVG reference")?;
            *degree -= 1;
            if *degree == 0 { ready.push_back((*target).to_owned()); }
        }
    }
    ensure!(visited == ids.len(), "cyclic SVG resource/ARIA reference graph is unsupported");
    Ok(())
}

fn record(hasher: &mut blake3::Hasher, total: &mut usize, value: &serde_json::Value) -> Result<()> {
    let bytes = serde_json::to_vec(value)?;
    *total = total.checked_add(bytes.len()).context("SVG canonical byte count overflow")?;
    ensure!(*total <= 16 * 1024 * 1024, "SVG canonical semantic byte ceiling exceeded");
    hasher.update(&(bytes.len() as u64).to_le_bytes());
    hasher.update(&bytes);
    Ok(())
}
fn metadata_element(node: Node<'_, '_>) -> Result<()> {
    let tag = node.tag_name();
    let name = tag.name();
    let allowed = match tag.namespace() {
        Some(SVG) | None => matches!(name, "metadata" | "license" | "creator" | "rights"
            | "description" | "title" | "source" | "provenance" | "record"),
        Some("http://www.w3.org/1999/02/22-rdf-syntax-ns#") =>
            matches!(name, "RDF" | "Description" | "Seq" | "Bag" | "Alt" | "li" | "value"),
        Some("http://purl.org/dc/elements/1.1/") => matches!(name, "title" | "creator" | "subject"
            | "description" | "publisher" | "contributor" | "date" | "type" | "format" | "identifier"
            | "source" | "language" | "relation" | "coverage" | "rights"),
        Some("http://creativecommons.org/ns#") => matches!(name, "Work" | "License" | "license"
            | "permits" | "requires" | "prohibits" | "attributionName" | "attributionURL" | "useGuidelines"),
        _ => false,
    };
    ensure!(allowed, "metadata accepts data-only SVG/RDF/DC/CC records, not active/resource elements");
    Ok(())
}
