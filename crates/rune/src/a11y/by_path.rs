//! Elements as assistive technology names them, found and acted on by their path, keyed or not.

use accesskit::{ActionData, ActionRequest};

use super::tree::{element_id, link_id, split_id, sub_link};
use crate::runtime::{HashMap, Runtime, RuntimeCore};

/// An element as assistive technology reads it ([`Runtime::accessible_elements`]).
#[derive(Clone, Debug, PartialEq)]
pub struct AccessibleElement {
    /// Its path in [`Runtime::elements`]; a text's link is `"<text's path>#link-<k>"`.
    pub path: String,
    /// The AccessKit role, as `"list-box-option"` for an element of role `"option"`.
    pub role: String,
    /// What a reader hears it called: its label, its text, or the text inside it.
    pub name: Option<String>,
}

impl RuntimeCore {
    /// Each element in [`Runtime::accessibility_tree`], keyed or not, with the role and name
    /// [`Runtime::accessibility_json`] prints for it, so a tool that names an element as the
    /// tree does finds it in [`Runtime::elements`] by its path.
    pub fn accessible_elements(&self) -> Vec<AccessibleElement> {
        let tree = self.accessibility_tree();
        let paths: HashMap<u64, &str> = self.tree.nodes.iter().map(|n| (n.id.0, n.path.as_str())).collect();
        super::dump::roles_and_names(&tree).into_iter().filter_map(|(id, role, name)| {
            let (node, sub) = split_id(id);
            let path = paths.get(&node.0)?;
            let path = match sub_link(sub) {
                Some(k) => format!("{path}#link-{k}"),
                None if sub == 0 => (*path).to_owned(),
                None => return None,
            };
            Some(AccessibleElement { path, role, name })
        }).collect()
    }

    /// [`Runtime::accessibility_action`] for the element at `path`, keyed or not, as
    /// [`Runtime::elements`] and [`Runtime::accessible_elements`] list it.
    pub fn accessibility_action_at(&mut self, path: &str, action: accesskit::Action, data: Option<ActionData>) -> bool {
        let (node, link) = match path.split_once("#link-") {
            Some((text, k)) => match k.parse() {
                Ok(k) => (text, Some(k)),
                Err(_) => return false,
            },
            None => (path, None),
        };
        let Some(id) = self.tree.nodes.iter().find(|n| n.path == node).map(|n| n.id) else { return false };
        let target_node = link.map_or(element_id(id), |k| link_id(id, k));
        self.a11y_action(&ActionRequest { action, target_tree: accesskit::TreeId::ROOT, target_node, data })
    }
}

impl<S: 'static> Runtime<S> {
    /// [`RuntimeCore::accessible_elements`].
    pub fn accessible_elements(&self) -> Vec<AccessibleElement> { self.core().accessible_elements() }

    /// [`RuntimeCore::accessibility_action_at`].
    pub fn accessibility_action_at(&mut self, path: &str, action: accesskit::Action, data: Option<ActionData>) -> bool {
        self.core_mut().accessibility_action_at(path, action, data)
    }
}

#[cfg(test)]
#[path = "fork_by_path_tests.rs"]
mod fork_tests;
