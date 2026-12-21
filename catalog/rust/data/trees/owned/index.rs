modules! {
    "data.owned_forest@0.1.0" => "owned_forest.rs" {
        binding: stringify!(use app_components::owned_forest::OwnedForest;),
        interface: "OwnedForest<T>::new(max_nodes), insert(parent:Option<NodeId>,value)->Result<NodeId,ForestInsertError<T>>, move_subtree(node,parent)->Result<(),ForestMoveError>, parent(), children(), roots(), get(), get_mut()",
        name: "Owned forest",
        purpose: "Own an append-only hierarchy with stable typed node identities and validated parent changes.",
        assumption: "Node handles belong to one forest; child order follows insertion or move order; moving a parent retains all descendants.",
        example: "OwnedForest::new(max_nodes)",
        requires: &[],
        aliases: &["owned forest"],
    }
}
