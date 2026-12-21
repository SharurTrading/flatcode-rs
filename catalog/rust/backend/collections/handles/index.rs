modules! {
    "backend.generational_slots@0.1.0" => "generational_slots.rs" {
        binding: stringify!(use app_components::generational_slots::GenerationalSlots;),
        interface: "GenerationalSlots<T>::default(), insert(value)->SlotHandle, get(handle), get_mut(handle), remove(handle)->Option<T>",
        name: "Generational slots",
        purpose: "Store reusable indexed slots with nonrepeating per-slot generations.",
        assumption: "Handles are valid only within their originating collection; exhausted-generation slots are retired. Values remain uniquely owned by the slot collection.",
        example: "GenerationalSlots::default()",
        requires: &[],
        aliases: &["generational slots"],
    }
}
