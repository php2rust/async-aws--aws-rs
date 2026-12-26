//! The `SimpleXMLElement` reads that `AsyncAws` does on XML responses: a
//! child by name (`$xml->Name`), how many there are (`->count()`) and the
//! string cast, over a php-dom document.
//!
//! Upstream: none

use php2rs_compatibility_tools::dom;
use php2rs_compatibility_tools::dom::{Document, LoadOptions, NodeId, NodeType};

/// `new \SimpleXMLElement($content)`: the document, or the message of the
/// first libxml error PHP would raise as a warning.
pub fn parse(content: &[u8]) -> Result<Document, String> {
    match dom::load_xml(content, LoadOptions::default()) {
        Ok(loaded) => match (loaded.document, loaded.errors.first()) {
            (Some(document), None) => Ok(document),
            (_, Some(error)) => Err(format!(
                "SimpleXMLElement::__construct(): Entity: line {}: parser error : {}",
                error.line,
                error.message.trim_end()
            )),
            (None, None) => Err("String could not be parsed as XML".to_owned()),
        },
        Err(error) => Err(error.to_string()),
    }
}

/// A `SimpleXMLElement`: an element of a document, or the empty element
/// PHP gives for a child that does not exist.
#[derive(Debug, Clone, Copy)]
pub struct Element<'a> {
    document: &'a Document,
    nodes: Option<(NodeId, usize)>,
}

/// `(null !== $v = $xml->Name[0]) ? (string) $v : null`.
#[must_use]
pub fn text(element: &Element<'_>, name: &str) -> Option<String> {
    let child = element.child(name);
    child.exists().then(|| child.text())
}

impl<'a> Element<'a> {
    /// The document element.
    #[must_use]
    pub fn root(document: &'a Document) -> Self {
        Self {
            document,
            nodes: document.document_element().map(|id| (id, 1)),
        }
    }

    /// The element node, when it exists.
    #[must_use]
    pub fn node(&self) -> Option<NodeId> {
        self.nodes.map(|(id, _)| id)
    }

    /// `$element->Name`: the first child element called `name`, which
    /// stands for all of them (see [`Self::count`] and [`Self::all`]).
    #[must_use]
    pub fn child(&self, name: &str) -> Self {
        let found = self
            .node()
            .map_or_default(|id| self.named_children(id, name));
        Self {
            document: self.document,
            nodes: found.first().map(|first| (*first, found.len())),
        }
    }

    /// `$element->Name->count()`: how many elements of that name there are.
    #[must_use]
    pub fn count(&self) -> usize {
        self.nodes.map_or(0, |(_, count)| count)
    }

    /// `isset($element->Name)`.
    #[must_use]
    pub const fn exists(&self) -> bool {
        self.nodes.is_some()
    }

    /// `foreach ($element->Name as $item)`: every element of that name.
    #[must_use]
    pub fn all(&self) -> Vec<Self> {
        let Some(id) = self.node() else {
            return Vec::new();
        };
        let name = self.document.node_name(id);
        let siblings = self
            .document
            .parent(id)
            .map_or_else(|| vec![id], |parent| self.named_children(parent, name));
        siblings
            .into_iter()
            .map(|node| Self {
                document: self.document,
                nodes: Some((node, 1)),
            })
            .collect()
    }

    /// `$element->children()`: the child elements of this one.
    #[must_use]
    pub fn children(&self) -> Vec<Self> {
        let Some(id) = self.node() else {
            return Vec::new();
        };
        self.document
            .children(id)
            .iter()
            .filter(|child| self.document.node_type(**child) == NodeType::Element)
            .map(|child| Self {
                document: self.document,
                nodes: Some((*child, 1)),
            })
            .collect()
    }

    /// `$element->getName()`.
    #[must_use]
    pub fn name(&self) -> &'a str {
        self.node().map_or("", |id| self.document.node_name(id))
    }

    /// `(string) $element` (`__toString()`): the text of its own text and
    /// CDATA children; `''` for a missing element.
    #[must_use]
    pub fn text(&self) -> String {
        let Some(id) = self.node() else {
            return String::new();
        };
        self.document
            .children(id)
            .iter()
            .filter(|child| {
                matches!(
                    self.document.node_type(**child),
                    NodeType::Text | NodeType::CData
                )
            })
            .map(|child| self.document.node_value(*child).unwrap_or_default())
            .collect()
    }

    fn named_children(&self, id: NodeId, name: &str) -> Vec<NodeId> {
        self.document
            .children(id)
            .iter()
            .copied()
            .filter(|child| {
                self.document.node_type(*child) == NodeType::Element
                    && self.document.node_name(*child) == name
            })
            .collect()
    }
}
