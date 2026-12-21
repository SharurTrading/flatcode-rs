modules! {
    "data.forest_depths@0.1.0" => "forest_depths.rs" {
        binding: stringify!(use app_components::forest_depths::forest_depths;),
        interface: "forest_depths(parents: &[Option<usize>]) -> Option<Vec<usize>>",
        name: "Tree depth by node",
        purpose: "Determine every node's depth in a parent-index forest.",
        assumption: "Parent indexes must be valid and acyclic; roots have depth zero; node numbering need not follow depth.",
        example: "forest_depths(&parents)",
        requires: &[],
        aliases: &["hierarchy levels", "tree indentation"],
    }
    "data.forest_move_subtree@0.1.0" => "forest_move_subtree.rs" {
        binding: stringify!(use app_components::forest_move_subtree::forest_move_subtree;),
        interface: "forest_move_subtree(parents: &mut [Option<usize>], node: usize, destination: Option<usize>) -> bool",
        name: "Move a subtree without cycles",
        purpose: "Move an existing node and its subtree to a new parent while preserving forest acyclicity.",
        assumption: "Returns false without mutating when the forest or node is invalid or the proposed parent is inside its own subtree.",
        example: "forest_move_subtree(&mut parents, folder, Some(destination))",
        requires: &["data.forest_depths@0.1.0"],
        aliases: &["reparent tree node", "move folder"],
    }
    "data.forest_preorder@0.1.0" => "forest_preorder.rs" {
        binding: stringify!(use app_components::forest_preorder::forest_preorder;),
        interface: "forest_preorder(parents: &[Option<usize>]) -> Option<Vec<usize>>",
        name: "Parent-first forest traversal",
        purpose: "Visit every node in a parent-index forest before its children.",
        assumption: "Roots and siblings are visited in ascending node-index order; cycles and invalid endpoints are rejected.",
        example: "forest_preorder(&parents)",
        requires: &[],
        aliases: &["tree preorder", "hierarchy traversal"],
    }
    "data.forest_root_labels@0.1.0" => "forest_root_labels.rs" {
        binding: stringify!(use app_components::forest_root_labels::forest_root_labels;),
        interface: "forest_root_labels(parents: &[Option<usize>]) -> Option<Vec<usize>>",
        name: "Root of each tree node",
        purpose: "Label every node with its root node index.",
        assumption: "Parents must form a valid forest; output order corresponds to original node indexes.",
        example: "forest_root_labels(&parents)",
        requires: &["data.forest_preorder@0.1.0"],
        aliases: &["owning root", "group by root"],
    }
    "data.forest_subtree_sizes@0.1.0" => "forest_subtree_sizes.rs" {
        binding: stringify!(use app_components::forest_subtree_sizes::forest_subtree_sizes;),
        interface: "forest_subtree_sizes(parents: &[Option<usize>]) -> Option<Vec<usize>>",
        name: "Subtree sizes including each root",
        purpose: "Count nodes in every subtree including its root.",
        assumption: "Parents must form an acyclic forest; node indexes may be arbitrary.",
        example: "forest_subtree_sizes(&parents)",
        requires: &["data.forest_preorder@0.1.0"],
        aliases: &["count descendants", "subtree node counts"],
    }
    "data.forest_subtree_spans@0.1.0" => "forest_subtree_spans.rs" {
        binding: stringify!(use app_components::forest_subtree_spans::forest_subtree_spans;),
        interface: "forest_subtree_spans(parents: &[Option<usize>]) -> Option<Vec<std::ops::Range<usize>>>",
        name: "Subtree ranges in preorder",
        purpose: "Return each subtree's contiguous range in deterministic forest preorder.",
        assumption: "Preorder uses ascending root and sibling indexes; each range includes the subtree root.",
        example: "forest_subtree_spans(&parents)",
        requires: &["data.forest_preorder@0.1.0", "data.forest_subtree_sizes@0.1.0"],
        aliases: &["subtree interval", "tree selection range"],
    }
    "data.lowest_common_ancestor@0.1.0" => "lowest_common_ancestor.rs" {
        binding: stringify!(use app_components::lowest_common_ancestor::lowest_common_ancestor;),
        interface: "lowest_common_ancestor(parents: &[Option<usize>], left: usize, right: usize) -> Result<Option<usize>, AncestorError>",
        name: "Nearest common ancestor",
        purpose: "Find the nearest ancestor shared by two nodes in a validated parent-index forest.",
        assumption: "Unknown nodes and invalid parent links are errors. Disjoint trees yield Ok(None).",
        example: "lowest_common_ancestor(&parents, left, right)",
        requires: &["data.forest_depths@0.1.0"],
        aliases: &["LCA", "shared ancestor"],
    }
    "data.visible_forest_nodes@0.1.0" => "visible_forest_nodes.rs" {
        binding: stringify!(use app_components::visible_forest_nodes::visible_forest_nodes;),
        interface: "visible_forest_nodes(parents: &[Option<usize>], collapsed: &[bool]) -> Option<Vec<usize>>",
        name: "Visible rows of a collapsible tree",
        purpose: "Return nodes visible in an expanded-or-collapsed hierarchical forest.",
        assumption: "Each node has one collapse flag; collapsed nodes remain visible but hide all descendants; parent indexes must form a forest.",
        example: "visible_forest_nodes(&parents, &collapsed)",
        requires: &["data.forest_preorder@0.1.0"],
        aliases: &["tree view rows", "collapsed folders"],
    }
}
