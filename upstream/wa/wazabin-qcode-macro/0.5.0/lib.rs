#[derive(qcode::LangRef)]
#[langref(category = "Memory")]
pub enum Mnemonic {
    #[langref(syntax = "load", example = "load ram")]
    Load,
    #[langref(category = "Other", syntax = "call")]
    Call,
}

pub fn program(mut context: qcode::context::Context) {
    qcode::qcode!(
        context,
        "
        fn foo:
            <entry>
                return at 0;
        "
    );
}

#[derive(qcode::LangRef)]
#[langref(category = "Memory", syntax = "store")]
pub struct Store;
