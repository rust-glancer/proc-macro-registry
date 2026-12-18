use syn_match::path_match;

pub fn witness(path: &syn::Path) -> &'static str {
    path_match!(
        path,
        ::std::string::String => "owned",
        str => "borrowed",
        _ => "other",
    )
}
