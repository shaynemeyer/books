//! Chapter 14: just enough XML to read XMP metadata. This is not a general
//! XML parser: it reads elements, attributes, text, CDATA and character
//! references, resolves namespace prefixes, and skips comments, processing
//! instructions and DOCTYPE declarations without expanding anything.

use std::collections::HashMap;

pub const NS_RDF: &str = "http://www.w3.org/1999/02/22-rdf-syntax-ns#";
pub const NS_XML: &str = "http://www.w3.org/XML/1998/namespace";
pub const NS_DC: &str = "http://purl.org/dc/elements/1.1/";
pub const NS_XMP: &str = "http://ns.adobe.com/xap/1.0/";
pub const NS_PDF: &str = "http://ns.adobe.com/pdf/1.3/";

/// Limits that keep hostile metadata cheap to read.
const MAX_DEPTH: usize = crate::limits::XMP_DEPTH;
const MAX_NODES: usize = crate::limits::XMP_NODES;

#[derive(Debug, Clone, PartialEq)]
pub struct Element {
    /// Namespace URI ("" when there is none) and local name.
    pub ns: String,
    pub name: String,
    pub attrs: Vec<(String, String, String)>,
    pub children: Vec<Node>,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Node {
    Element(Element),
    Text(String),
}

impl Element {
    pub fn text(&self) -> String {
        self.children
            .iter()
            .map(|c| match c {
                Node::Text(t) => t.clone(),
                Node::Element(e) => e.text(),
            })
            .collect()
    }

    pub fn elements(&self) -> impl Iterator<Item = &Element> {
        self.children.iter().filter_map(|c| match c {
            Node::Element(e) => Some(e),
            Node::Text(_) => None,
        })
    }

    pub fn attr(&self, ns: &str, name: &str) -> Option<&str> {
        self.attrs.iter().find(|(n, l, _)| n == ns && l == name).map(|(_, _, v)| v.as_str())
    }
}

/// Parse an XML document into its root element.
pub fn parse_xml(text: &str) -> Result<Element, String> {
    let mut p = XmlParser { s: text.as_bytes(), i: 0, nodes: 0 };
    let mut scopes = vec![HashMap::from([("xml".to_string(), NS_XML.to_string())])];
    loop {
        p.skip_misc()?;
        if p.i >= p.s.len() {
            return Err("no root element".into());
        }
        if p.s[p.i] == b'<' {
            return p.element(&mut scopes, 0);
        }
        p.i += 1; // stray text before the root is ignored
    }
}

struct XmlParser<'a> {
    s: &'a [u8],
    i: usize,
    nodes: usize,
}

impl XmlParser<'_> {
    fn starts(&self, p: &str) -> bool {
        self.s[self.i..].starts_with(p.as_bytes())
    }

    fn skip_to(&mut self, end: &str) -> Result<(), String> {
        let rest = &self.s[self.i..];
        let pos = rest.windows(end.len()).position(|w| w == end.as_bytes()).ok_or(format!("unclosed, expected {end}"))?;
        self.i += pos + end.len();
        Ok(())
    }

    /// Whitespace, comments, processing instructions and DOCTYPE.
    fn skip_misc(&mut self) -> Result<(), String> {
        loop {
            while self.i < self.s.len() && self.s[self.i].is_ascii_whitespace() {
                self.i += 1;
            }
            if self.starts("<?") {
                self.skip_to("?>")?;
            } else if self.starts("<!--") {
                self.skip_to("-->")?;
            } else if self.starts("<!DOCTYPE") {
                self.skip_to(">")?; // no internal subsets, no entity expansion
            } else {
                return Ok(());
            }
        }
    }

    fn name(&mut self) -> String {
        let start = self.i;
        while self.i < self.s.len() && !matches!(self.s[self.i], b' ' | b'\t' | b'\r' | b'\n' | b'/' | b'>' | b'=') {
            self.i += 1;
        }
        String::from_utf8_lossy(&self.s[start..self.i]).into_owned()
    }

    fn ws(&mut self) {
        while self.i < self.s.len() && self.s[self.i].is_ascii_whitespace() {
            self.i += 1;
        }
    }

    fn element(&mut self, scopes: &mut Vec<HashMap<String, String>>, depth: usize) -> Result<Element, String> {
        self.nodes += 1;
        if depth > MAX_DEPTH || self.nodes > MAX_NODES {
            return Err("XML too deep or too large".into());
        }
        self.i += 1; // '<'
        let qname = self.name();
        let mut raw_attrs = Vec::new();
        let mut scope = HashMap::new();
        let self_closing;
        loop {
            self.ws();
            match self.s.get(self.i) {
                None => return Err("unclosed start tag".into()),
                Some(b'/') if self.s.get(self.i + 1) == Some(&b'>') => {
                    self.i += 2;
                    self_closing = true;
                    break;
                }
                Some(b'>') => {
                    self.i += 1;
                    self_closing = false;
                    break;
                }
                _ => {
                    let an = self.name();
                    self.ws();
                    if self.s.get(self.i) != Some(&b'=') {
                        return Err(format!("attribute {an} has no value"));
                    }
                    self.i += 1;
                    self.ws();
                    let q = *self.s.get(self.i).ok_or("unclosed attribute")?;
                    if q != b'"' && q != b'\'' {
                        return Err("unquoted attribute".into());
                    }
                    self.i += 1;
                    let start = self.i;
                    while self.i < self.s.len() && self.s[self.i] != q {
                        self.i += 1;
                    }
                    let value = unescape(&String::from_utf8_lossy(&self.s[start..self.i]));
                    self.i += 1;
                    if an == "xmlns" {
                        scope.insert(String::new(), value);
                    } else if let Some(prefix) = an.strip_prefix("xmlns:") {
                        scope.insert(prefix.to_string(), value);
                    } else {
                        raw_attrs.push((an, value));
                    }
                }
            }
        }
        scopes.push(scope);
        let resolve = |scopes: &[HashMap<String, String>], q: &str, is_attr: bool| -> (String, String) {
            let (prefix, local) = match q.split_once(':') {
                Some((p, l)) => (p, l),
                // Unprefixed attributes have no namespace.
                None if is_attr => return (String::new(), q.to_string()),
                None => ("", q),
            };
            let ns = scopes.iter().rev().find_map(|s| s.get(prefix)).cloned().unwrap_or_default();
            (ns, local.to_string())
        };
        let (ns, name) = resolve(scopes, &qname, false);
        let attrs = raw_attrs
            .into_iter()
            .map(|(q, v)| {
                let (n, l) = resolve(scopes, &q, true);
                (n, l, v)
            })
            .collect();
        let mut children = Vec::new();
        if !self_closing {
            loop {
                if self.i >= self.s.len() {
                    return Err(format!("<{qname}> is not closed"));
                }
                if self.starts("</") {
                    self.skip_to(">")?;
                    break;
                } else if self.starts("<!--") || self.starts("<?") {
                    self.skip_misc()?;
                } else if self.starts("<![CDATA[") {
                    self.i += 9;
                    let start = self.i;
                    self.skip_to("]]>")?;
                    children.push(Node::Text(String::from_utf8_lossy(&self.s[start..self.i - 3]).into_owned()));
                } else if self.s[self.i] == b'<' {
                    children.push(Node::Element(self.element(scopes, depth + 1)?));
                } else {
                    let start = self.i;
                    while self.i < self.s.len() && self.s[self.i] != b'<' {
                        self.i += 1;
                    }
                    children.push(Node::Text(unescape(&String::from_utf8_lossy(&self.s[start..self.i]))));
                }
            }
        }
        scopes.pop();
        Ok(Element { ns, name, attrs, children })
    }
}

/// The five predefined entities and numeric character references.
fn unescape(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut rest = s;
    while let Some(amp) = rest.find('&') {
        out.push_str(&rest[..amp]);
        rest = &rest[amp..];
        let Some(semi) = rest.find(';') else { break };
        let ent = &rest[1..semi];
        let c = match ent {
            "lt" => Some('<'),
            "gt" => Some('>'),
            "amp" => Some('&'),
            "quot" => Some('"'),
            "apos" => Some('\''),
            _ => ent
                .strip_prefix("#x")
                .map(|h| u32::from_str_radix(h, 16).ok())
                .or_else(|| ent.strip_prefix('#').map(|d| d.parse().ok()))
                .flatten()
                .and_then(char::from_u32),
        };
        match c {
            Some(c) => {
                out.push(c);
                rest = &rest[semi + 1..];
            }
            None => {
                out.push('&');
                rest = &rest[1..];
            }
        }
    }
    out.push_str(rest);
    out
}

// ------------------------------------------------------------------- XMP

/// One XMP property: its namespace, name and value(s). An array (rdf:Seq,
/// rdf:Bag) has several values; a language alternative (rdf:Alt) gives the
/// x-default value first.
#[derive(Debug, Clone, PartialEq)]
pub struct Property {
    pub ns: String,
    pub name: String,
    pub values: Vec<String>,
}

/// Every simple, array and alternative property in every rdf:Description,
/// whether written as a child element or as an attribute.
pub fn properties(xml: &str) -> Result<Vec<Property>, String> {
    let root = parse_xml(xml)?;
    let mut out = Vec::new();
    collect(&root, &mut out);
    Ok(out)
}

fn collect(e: &Element, out: &mut Vec<Property>) {
    if e.ns == NS_RDF && e.name == "Description" {
        for (ns, name, value) in &e.attrs {
            if ns != NS_RDF && ns != NS_XML && !ns.is_empty() {
                out.push(Property { ns: ns.clone(), name: name.clone(), values: vec![value.clone()] });
            }
        }
        for p in e.elements() {
            out.push(Property { ns: p.ns.clone(), name: p.name.clone(), values: values_of(p) });
        }
        return;
    }
    for c in e.elements() {
        collect(c, out);
    }
}

fn values_of(p: &Element) -> Vec<String> {
    let container = p.elements().find(|c| c.ns == NS_RDF && matches!(c.name.as_str(), "Alt" | "Seq" | "Bag"));
    match container {
        None => p.attr(NS_RDF, "resource").map_or_else(|| vec![p.text().trim().to_string()], |r| vec![r.to_string()]),
        Some(c) => {
            let mut items: Vec<(bool, String)> = c
                .elements()
                .filter(|li| li.ns == NS_RDF && li.name == "li")
                .map(|li| (li.attr(NS_XML, "lang") == Some("x-default"), li.text().trim().to_string()))
                .collect();
            if c.name == "Alt" {
                items.sort_by_key(|(default, _)| !default); // x-default first
            }
            items.into_iter().map(|(_, v)| v).collect()
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn namespaces_not_prefixes() {
        // The prefix is "xap" here but the namespace is XMP's.
        let x = r#"<x:xmpmeta xmlns:x="adobe:ns:meta/"><rdf:RDF xmlns:rdf="http://www.w3.org/1999/02/22-rdf-syntax-ns#">
          <rdf:Description rdf:about="" xmlns:xap="http://ns.adobe.com/xap/1.0/" xap:CreatorTool="Tool &amp; Co"/>
          <rdf:Description rdf:about="" xmlns:dc="http://purl.org/dc/elements/1.1/">
            <dc:title><rdf:Alt><rdf:li xml:lang="fr">Titre</rdf:li><rdf:li xml:lang="x-default">Title</rdf:li></rdf:Alt></dc:title>
            <dc:creator><rdf:Seq><rdf:li>A</rdf:li><rdf:li>B</rdf:li></rdf:Seq></dc:creator>
          </rdf:Description></rdf:RDF></x:xmpmeta>"#;
        let p = properties(x).unwrap();
        assert_eq!(p[0], Property { ns: NS_XMP.into(), name: "CreatorTool".into(), values: vec!["Tool & Co".into()] });
        assert_eq!(p[1].values, vec!["Title", "Titre"]);
        assert_eq!(p[2].values, vec!["A", "B"]);
    }

    #[test]
    fn hostile_xml_is_refused_cheaply() {
        let deep = "<a>".repeat(10_000);
        assert!(parse_xml(&deep).is_err());
        assert!(parse_xml("<a b=c/>").is_err());
        assert_eq!(unescape("&#x41;&#66;&bogus;"), "AB&bogus;");
    }
}
