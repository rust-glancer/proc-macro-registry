use easy_proc::ArgumentList;

#[derive(ArgumentList)]
pub struct Flags {
    pub name: syn::LitStr,
    #[argument(presence)]
    pub verbose: bool,
}

pub fn parse(attribute: &syn::Attribute) -> Flags {
    Flags::parse_arguments(attribute)
}
