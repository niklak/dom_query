use bit_set::BitSet;
use std::cell::Ref;

use super::parser::parse_selector_list;
use super::selector::{Combinator, MiniSelector};
use crate::node::{NodeId, NodeRef, TreeNode, child_nodes, descendant_nodes};

fn collect_matching_descendants(
    nodes: &Ref<'_, Vec<TreeNode>>,
    current_node_id: &NodeId,
    selector: &MiniSelector,
    descend_into_matches: bool,
    results: &mut Vec<NodeId>,
    pending: &mut Vec<NodeId>,
) {
    // Walk with `first_child`/`next_sibling` and a stack of pending siblings instead of recursion,
    // so deep trees do not overflow the stack. The stack is reused across calls.
    pending.clear();
    let mut next = nodes[current_node_id.value()].first_child;
    loop {
        let Some(child_id) = next else {
            match pending.pop() {
                Some(sibling) => next = Some(sibling),
                None => break,
            }
            continue;
        };
        let tree_node = &nodes[child_id.value()];
        next = tree_node.next_sibling;
        if !tree_node.is_element() {
            continue;
        }
        let matched = selector.match_tree_node(tree_node);

        if matched {
            results.push(child_id);
        }

        // Skip below a match only when a descendant step follows: that step finds the inner
        // matches from the outer node ('div' in 'div p', but not in 'div > p').
        if !matched || descend_into_matches {
            if let Some(sibling) = next {
                pending.push(sibling);
            }
            next = tree_node.first_child;
        }
    }
}

/// Returns `ids` once each in document order. With `outermost`, drops nodes inside another one
/// of them: a following descendant step finds their matches from the outer node anyway.
fn restore_document_order(
    nodes: &Ref<'_, Vec<TreeNode>>,
    root: &NodeId,
    ids: &[NodeId],
    outermost: bool,
) -> Vec<NodeId> {
    let found: BitSet = ids.iter().map(|id| id.value()).collect();
    let mut ordered = Vec::with_capacity(ids.len());
    let descendants = descendant_nodes(Ref::clone(nodes), root);

    if !outermost {
        ordered.extend(descendants.filter(|id| found.contains(id.value())));
        return ordered;
    }

    let mut inside = BitSet::new();
    for id in descendants {
        let id_val = id.value();
        let in_found = found.contains(id_val);
        let in_outer = nodes[id_val]
            .parent
            .is_some_and(|p| inside.contains(p.value()));
        if in_found || in_outer {
            inside.insert(id_val);
        }
        if in_found && !in_outer {
            ordered.push(id);
        }
    }
    ordered
}

fn find_descendants<'a, 'b>(
    node: &'b NodeRef,
    path: &'a str,
) -> Result<Vec<NodeRef<'b>>, nom::Err<nom::error::Error<&'a str>>> {
    let tree = node.tree;
    let nodes = tree.nodes.borrow();
    // Start with the provided node ID as the initial working set
    let mut stack = vec![node.id];
    let mut iter_stack = Vec::new();
    // Whether the working set may hold nested nodes, and whether it may be out of document order.
    let mut nested = false;
    let mut unordered = false;

    // Parse the CSS selector list and process each selector sequentially
    let (_, selectors) = parse_selector_list(path)?;

    for (idx, sel) in selectors.iter().enumerate() {
        let next_is_descendant = selectors
            .get(idx + 1)
            .is_some_and(|s| matches!(s.combinator, Combinator::Descendant));
        let descend_into_matches = !next_is_descendant;
        let mut new_stack = vec![];

        match sel.combinator {
            Combinator::Descendant => {
                for node_id in &stack {
                    collect_matching_descendants(
                        &nodes,
                        node_id,
                        sel,
                        descend_into_matches,
                        &mut new_stack,
                        &mut iter_stack,
                    );
                }
            }
            Combinator::Child => {
                for node_id in &stack {
                    let matched_nodes = child_nodes(Ref::clone(&nodes), node_id, false)
                        .filter_map(|id| nodes.get(id.value()))
                        .filter(|t| t.is_element() && sel.match_tree_node(t))
                        .map(|t| t.id);
                    new_stack.extend(matched_nodes);
                }
            }
            Combinator::Adjacent => {
                for node_id in &stack {
                    let node = NodeRef::new(*node_id, tree);
                    if let Some(next_sibling) = node.next_element_sibling() {
                        if sel.match_node(&next_sibling) {
                            new_stack.push(next_sibling.id);
                        }
                    }
                }
            }
            Combinator::Sibling => {
                // A walk stops at a sibling an earlier walk reached: the rest was already covered.
                let mut walked = BitSet::new();
                for node_id in &stack {
                    let node = NodeRef::new(*node_id, tree);
                    let mut next_sibling = node.next_element_sibling();
                    while let Some(next) = next_sibling {
                        if !walked.insert(next.id.value()) {
                            break;
                        }
                        next_sibling = next.next_element_sibling();
                        if sel.match_node(&next) {
                            new_stack.push(next.id);
                        }
                    }
                }
            }
        }
        stack = new_stack;
        // A descendant step from disjoint roots emits document order; any other step keeps the
        // disorder of its input, which is the nestedness of the previous step.
        if matches!(sel.combinator, Combinator::Descendant) {
            nested = descend_into_matches;
            unordered = false;
        } else {
            unordered = nested;
        }
        // Drop inner matches before a descendant step, or it walks them again for each ancestor.
        if nested && next_is_descendant && stack.len() > 1 {
            stack = restore_document_order(&nodes, &node.id, &stack, true);
            nested = false;
            unordered = false;
        }
    }
    if unordered && stack.len() > 1 {
        stack = restore_document_order(&nodes, &node.id, &stack, false);
    }
    Ok(stack
        .into_iter()
        .map(|node_id| NodeRef::new(node_id, tree))
        .collect())
}

impl NodeRef<'_> {
    /// Finds all descendant elements of this node that match the given CSS selector.
    ///
    /// The method returns a vector of descendant `NodeRef` elements that match the selector.
    /// The elements are returned in the order they appear in the document tree.
    /// This method uses [`MiniSelector`] for matching elements—please note its limitations.
    ///
    /// # Experimental
    /// This method is experimental and may change in the future.
    ///
    /// # Arguments
    ///
    /// * `css_path` - The CSS selector used to match descendant elements.
    ///
    /// # Returns
    ///
    /// A vector of descendant `NodeRef` elements matching the selector.
    pub fn find_descendants(&self, css_path: &str) -> Vec<NodeRef<'_>> {
        self.try_find_descendants(css_path).unwrap_or_default()
    }

    /// Finds all descendant elements of this node that match the given CSS selector.
    ///
    /// The method returns a vector of descendant `NodeRef` elements that match the selector.
    /// The elements are returned in the order they appear in the document tree.
    /// This method uses [`MiniSelector`] for matching elements—please note its limitations.
    ///
    /// # Experimental
    /// This method is experimental and may change in the future.
    ///
    /// # Arguments
    ///
    /// * `css_path` - The CSS selector used to match descendant elements.
    ///
    /// # Returns
    ///
    /// A vector of descendant `NodeRef` elements matching the selector.
    ///
    /// # Errors
    ///
    /// Returns an error if the CSS selector is invalid, or if it starts with a `+` or `~`
    /// combinator, whose matches lie outside this node.
    pub fn try_find_descendants<'a>(
        &self,
        css_path: &'a str,
    ) -> Result<Vec<NodeRef<'_>>, nom::Err<nom::error::Error<&'a str>>> {
        find_descendants(self, css_path)
    }

    /// Checks if this node matches the given CSS selector.
    ///
    /// This method uses [`MiniSelector`] for matching elements—please note its limitations.
    /// It is faster than [`NodeRef::is`] method but has limitations.
    ///
    /// # Arguments
    ///
    /// * `css_sel` - The CSS selector used to match this node.
    ///
    /// # Returns
    ///
    /// `true` if this node matches the given CSS selector, `false` otherwise.
    pub fn mini_is(&self, css_sel: &str) -> bool {
        MiniSelector::new(css_sel).is_ok_and(|sel| self.mini_match(&sel))
    }

    /// Checks if this node matches the given CSS selector.
    ///
    /// This method uses the given [`MiniSelector`] for matching elements.
    /// It is faster than [`NodeRef::is_match`] method but has limitations.
    ///
    /// # Arguments
    ///
    /// * `matcher` - The `MiniSelector` used to match this node.
    ///
    /// # Returns
    ///
    /// `true` if this node matches the given CSS selector, `false` otherwise.
    pub fn mini_match(&self, matcher: &MiniSelector) -> bool {
        matcher.match_node(self)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Document, NodeId};

    #[cfg(target_arch = "wasm32")]
    use wasm_bindgen_test::*;

    #[test]
    fn test_names() {
        let sel = r"body td a";
        let parsed = parse_selector_list(sel).unwrap();
        assert_eq!(parsed.1.len(), 3);
    }

    #[cfg_attr(not(target_arch = "wasm32"), test)]
    #[cfg_attr(target_arch = "wasm32", wasm_bindgen_test)]
    fn test_node_find_descendants() {
        let html_contents = include_str!("../../test-pages/hacker_news.html");
        let doc = Document::from(html_contents);
        let a_sel = doc.select(r#"body td.title a[href^="https://"]"#);
        let expected_ids: Vec<NodeId> = a_sel.nodes().iter().map(|n| n.id).collect();

        let root = doc.root();
        let got_ids: Vec<NodeId> = root
            .find_descendants(r#"body td.title a[href^="https://"]"#)
            .iter()
            .map(|n| n.id)
            .collect();

        assert_eq!(got_ids, expected_ids);

        let a_sel = doc.select("a");
        let expected_ids: Vec<NodeId> = a_sel.nodes().iter().map(|n| n.id).collect();
        let got_ids_a: Vec<NodeId> = root.find_descendants("a").iter().map(|n| n.id).collect();
        assert_eq!(got_ids_a, expected_ids);

        let len_fin_ne = root.find_descendants("body td p").len();
        assert_eq!(len_fin_ne, 0);
        let len_sel_ne = doc.select("body td p").length();
        assert_eq!(len_sel_ne, 0);
    }

    #[cfg_attr(not(target_arch = "wasm32"), test)]
    #[cfg_attr(target_arch = "wasm32", wasm_bindgen_test)]
    fn test_node_find_descendants_deep() {
        const DEPTH: usize = 50_000;
        let doc = Document::from("<body></body>");
        let mut current = doc.body().unwrap();
        for _ in 0..DEPTH {
            let div = doc.tree.new_element("div");
            // Build directly: checked append_child walks the full ancestor chain per level.
            doc.tree.append_child_of(&current.id, &div.id);
            current = div;
        }
        let p = doc.tree.new_element("p");
        current.append_child(&p);

        let root = doc.root();
        let found = root.find_descendants("body p");
        assert_eq!(found.len(), 1);
        assert_eq!(found[0].id, p.id);
        assert_eq!(root.find_descendants("div > div p").len(), 1);
    }

    #[cfg_attr(not(target_arch = "wasm32"), test)]
    #[cfg_attr(target_arch = "wasm32", wasm_bindgen_test)]
    fn test_node_find_descendant_combinators() {
        let html_contents = include_str!("../../test-pages/hacker_news.html");
        let doc = Document::from(html_contents);
        let selectors = [
            "body td.title a",
            "body td.title > a",
            "body td.title a + span",
            "body td.title a ~ span",
            "body tr td a",
            "body td a[href]",
        ];

        for sel in selectors {
            let a_sel = doc.select(sel);
            let expected_ids: Vec<NodeId> = a_sel.nodes().iter().map(|n| n.id).collect();
            let root = doc.root();
            let got_ids: Vec<NodeId> = root.find_descendants(sel).iter().map(|n| n.id).collect();
            assert_eq!(got_ids, expected_ids);
        }
    }

    #[cfg_attr(not(target_arch = "wasm32"), test)]
    #[cfg_attr(target_arch = "wasm32", wasm_bindgen_test)]
    fn test_node_find_descendants_combinator_after_nested_match() {
        let contents = r#"<div id="a"><p id="p0">y</p><div id="b"><p id="p1">x</p><p id="p2">z</p></div><p id="p3">w</p></div>
            <ul id="u"><li id="l1">1</li><li id="l2">2<ul><li id="l3">3</li><li id="l4">4</li></ul></li><li id="l5">5</li></ul>
            <div id="c"><div id="d"><div id="e"><i></i><p id="p4">v</p></div><p id="p5">u</p></div><p id="p6">t</p></div>"#;
        let doc = Document::from(contents);
        let selectors = [
            "div > p",
            "div > div > p",
            "div > div p",
            "div div > p",
            "div > div ~ p",
            "div div ~ p",
            "ul + div p",
            "ul > li",
            "ul li + li",
            "ul > li ~ li",
            "ul li ~ li",
            "li > ul > li",
            "div > div + p",
        ];
        let root = doc.root();
        for sel in selectors {
            let expected_ids: Vec<NodeId> = doc.select(sel).nodes().iter().map(|n| n.id).collect();
            let got_ids: Vec<NodeId> = root.find_descendants(sel).iter().map(|n| n.id).collect();
            assert!(!expected_ids.is_empty(), "{sel}");
            assert_eq!(got_ids, expected_ids, "{sel}");
        }
    }

    #[cfg_attr(not(target_arch = "wasm32"), test)]
    #[cfg_attr(target_arch = "wasm32", wasm_bindgen_test)]
    fn test_node_find_descendants_leading_combinator() {
        let contents = r#"<main><div id="a"></div><p id="p1"><span id="s1"></span><span id="s2"></span></p><p id="p2"><span id="s3"></span></p></main>"#;
        let doc = Document::from(contents);
        let a = doc.select_single("#a").nodes()[0];
        for sel in ["+ p > span", "~ p > span", "~ p ~ p", "~ p span > i"] {
            assert!(a.try_find_descendants(sel).is_err(), "{sel}");
            assert!(a.find_descendants(sel).is_empty(), "{sel}");
        }
    }

    #[cfg_attr(not(target_arch = "wasm32"), test)]
    #[cfg_attr(target_arch = "wasm32", wasm_bindgen_test)]
    fn test_node_snap_match() {
        let contents = r#"<div>
            <a id="main-link" class="link text-center bg-blue-400 border" href="https://example.com/main-page/" target>Example</a>
            <a class="other-link" href="https://example.com/another-page/">Another Example</a>
        </div>"#;
        let doc = Document::fragment(contents);
        let link_sel = doc.select_single(r"a[id]");
        let link_node = link_sel.nodes().first().unwrap();
        assert!(!link_node.mini_is(r#"a[href="//example.com"]"#));
        assert!(link_node.mini_is(r#"a[href^="https://"]"#));
        assert!(link_node.mini_is(r#"a[href$="/"]"#));
        assert!(link_node.mini_is(r#"a[href*="example.com"]"#));
        assert!(link_node.mini_is(r#"a[id|="main"]"#));
        assert!(link_node.mini_is(r#"a[class~="border"]"#));
        assert!(link_node.mini_is(r#"[class *= "blue-400 bord"]"#));
        assert!(!link_node.mini_is(r#"[class *= "glue-400 bord"]"#));
        assert!(link_node.mini_is(r"#main-link"));
        assert!(!link_node.mini_is(r"#link"));
        assert!(!link_node.mini_is(r#"a[target="_blank"]"#));
        assert!(link_node.mini_is(r"a[target]"));
        assert!(!link_node.mini_is(r#"a[href^="https://"][href*="examplxe"][href$="/"]"#));
        assert!(link_node.mini_is(r#"a[href^="https://"][href*="example"][href$="/"]"#));

        let another_sel = doc.select_single(r"a.other-link");
        let another_link_node = another_sel.nodes().first().unwrap();
        let text_node = another_link_node.first_child().unwrap();

        assert!(!another_link_node.mini_is(r"#main-link"));
        assert!(!text_node.mini_is(r"#main-link"));
    }

    #[cfg_attr(not(target_arch = "wasm32"), test)]
    #[cfg_attr(target_arch = "wasm32", wasm_bindgen_test)]
    fn test_underscore_in_names() {
        // The first element has the part of each name before the `_`.
        let contents = r#"<main><my id="main" class="nav" data="1"></my><my_tag id="main_nav" class="nav__item _active" data_id="1"><b></b></my_tag></main>"#;
        let doc = Document::from(contents);
        let root = doc.root();
        let cut = doc.select_single("#main").nodes()[0];
        let full = doc.select_single("#main_nav").nodes()[0];
        for sel in [
            "my_tag",
            "#main_nav",
            ".nav__item",
            ".nav__item._active",
            "[data_id]",
        ] {
            assert!(full.mini_is(sel), "{sel}");
            assert!(!cut.mini_is(sel), "{sel}");
            let got_ids: Vec<NodeId> = root.find_descendants(sel).iter().map(|n| n.id).collect();
            assert_eq!(got_ids, [full.id], "{sel}");
        }
        assert_eq!(root.find_descendants("main > .nav__item b").len(), 1);
    }
}
