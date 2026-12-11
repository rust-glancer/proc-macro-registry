use moxy::token::{ToTokenStream, TokenStream};

#[derive(moxy::ToTokens)]
#[moxy(template { const ID: u8 = 7; })]
pub struct Output;

pub fn tokens() -> TokenStream {
    Output.to_token_stream()
}

macro_rules! forward {
    ($item:item) => {
        $item
    };
}

#[moxy::apply(forward)]
pub fn build() {}
