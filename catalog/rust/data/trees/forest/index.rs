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
    "data.forest_heights@0.1.0" => "forest_heights.rs" {
        binding: stringify!(use app_components::forest_heights::forest_heights;),
        interface: "forest_heights(parents: &[Option<usize>]) -> Option<Vec<usize>>",
        name: "Forest heights",
        purpose: "Calculate each node's maximal distance to a descendant leaf.",
        assumption: "Leaves have height zero; every parent chain must form a valid acyclic forest.",
        example: "forest_heights(&parents)",
        requires: &["data.forest_preorder@0.1.0"],
        aliases: &["forest heights"],
    }
    "data.forest_postorder@0.1.0" => "forest_postorder.rs" {
        binding: stringify!(use app_components::forest_postorder::forest_postorder;),
        interface: "forest_postorder(parents: &[Option<usize>]) -> Option<Vec<usize>>",
        name: "Forest postorder",
        purpose: "Visit every child before its parent, preserving ascending sibling and root ordering.",
        assumption: "Parents must form a valid zero-based forest.",
        example: "forest_postorder(&parents)",
        requires: &[],
        aliases: &["forest postorder"],
    }
    "data.forest_path_between@0.1.0" => "forest_path_between.rs" {
        binding: stringify!(use app_components::forest_path_between::forest_path_between;),
        interface: "forest_path_between(parents:&[Option<usize>],from:usize,to:usize)->Result<Option<Vec<usize>>,AncestorError>",
        name: "Forest path between",
        purpose: "Find the unique path between two nodes in a parent-index forest.",
        assumption: "Path includes both endpoints and their lowest common ancestor exactly once. Unrelated trees yield a valid absent result; unknown nodes or invalid parent graphs return typed errors.",
        example: "forest_path_between(&parents, from, to)",
        requires: &["data.lowest_common_ancestor@0.1.0"],
        aliases: &["forest path between"],
    }
    "data.forest_leaf_paths@0.1.0" => "forest_leaf_paths.rs" {
        binding: stringify!(use app_components::forest_leaf_paths::forest_leaf_paths;),
        interface: "forest_leaf_paths(parents: &[Option<usize>], max_path_nodes: usize) -> Option<Vec<Vec<usize>>>",
        name: "Forest leaf paths",
        purpose: "Enumerate root-to-leaf paths in preorder, subject to a total output-node budget.",
        assumption: "Node indexes form a valid parent forest; each leaf produces one inclusive root-to-leaf path.",
        example: "forest_leaf_paths(&parents, max_path_nodes)",
        requires: &["data.forest_preorder@0.1.0"],
        aliases: &["forest leaf paths"],
    }
    "data.hierarchical_rollup@0.1.0" => "hierarchical_rollup.rs" {
        binding: stringify!(use app_components::hierarchical_rollup::hierarchical_rollup_u64;),
        interface: "hierarchical_rollup_u64(parents, values) -> Result<Vec<u64>, RollupError>, hierarchical_rollup_i128(parents, values) -> Result<Vec<i128>, RollupError>",
        name: "Checked forest rollup",
        purpose: "Sum node values bottom-up through a validated parent-index forest using checked arithmetic.",
        assumption: "Parent links must form an acyclic forest matching values.len(). Children accumulate sequentially in ascending child-index postorder so intermediate i128 sums must fit.",
        example: "hierarchical_rollup_u64(&parents, &own_values)",
        requires: &["data.forest_postorder@0.1.0"],
        aliases: &["tree aggregation", "subtree sum", "org rollup", "budget rollup"],
    }
    "data.forest_diff@0.1.0" => "forest_diff.rs" {
        binding: stringify!(use app_components::forest_diff::forest_diff;),
        interface: "forest_diff<K: Ord + Clone>(before: &BTreeMap<K, Option<K>>, after: &BTreeMap<K, Option<K>>) -> ForestDiff<K>",
        name: "Stable-ID forest diff",
        purpose: "Compare two stable-ID parent maps and report added, removed, reparented, and unchanged counts and lists in ascending key order.",
        assumption: "None represents a root node. Does not validate acyclicity of either parent map.",
        example: "Detect moved, added, and deleted categories between two tree snapshots.",
        requires: &[],
        aliases: &[
            "tree diff",
            "hierarchy diff",
            "reparented nodes",
            "parent map diff",
        ],
    }
    "data.forest_flatten_rows@0.1.0" => "forest_flatten_rows.rs" {
        binding: stringify!(use app_components::forest_flatten_rows::forest_flatten_rows;),
        interface: "forest_flatten_rows(parents: &[Option<usize>], collapsed: &[bool]) -> Option<Vec<FlattenedForestRow>>",
        name: "Flattened collapsible forest rows",
        purpose: "Flatten a collapsible parent-index forest into virtual-table-ready rows carrying node, depth, has_children, is_expanded, and is_last_sibling.",
        assumption: "Parents must form an acyclic zero-based forest matching collapsed.len(). is_expanded equals !collapsed[node].",
        example: "Build render rows with tree connector metadata for a virtualized tree view.",
        requires: &["data.forest_preorder@0.1.0"],
        aliases: &[
            "tree table rows",
            "flatten hierarchy",
            "virtual tree view",
            "is_last_sibling",
        ],
    }
}
