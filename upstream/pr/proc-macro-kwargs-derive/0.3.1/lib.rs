use proc_macro_kwargs::MacroKeywordArgs;

#[derive(MacroKeywordArgs)]
pub struct BuildArgs {
    pub name: String,
    #[kwarg(optional)]
    pub count: usize,
}

pub fn parse(input: &str) -> syn::Result<BuildArgs> {
    syn::parse_str(input)
}
