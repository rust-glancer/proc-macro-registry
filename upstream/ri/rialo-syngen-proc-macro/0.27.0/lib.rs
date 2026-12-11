use rialo_syngen_proc_macro::syngen;

pub struct Wrapper(pub syn::Ident);

syngen! {
    @returns(Wrapper)
    @action(Wrapper(value))
    Root ::= value:@syn(Ident);
}
