pub fn props_for(admin: bool, name: String) -> (inertia::Props, String) {
    let count = 3;
    let props = inertia::props! {
        name,
        "item-count" => count,
        if admin {
            count,
            "admin" => true,
        },
    };
    (props, name)
}
