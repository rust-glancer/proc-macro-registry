quilkin_macros::include_proto!("status");
quilkin_macros::include_proto!("quilkin.filters.debug.v1alpha1");

pub fn types(local: status::Status, debug: quilkin::filters::debug::v1alpha1::Status) {
    let _ = (local, debug);
}
