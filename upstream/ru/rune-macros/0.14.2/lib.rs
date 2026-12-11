use rune::ast::{OptionSpanned as MaybeSpan, Span, Spanned as NodeSpan};
use rune::macros::{quote as quote_rune, MacroContext, ToTokens as RuneTokens, TokenStream};
use rune::parse::Parse as ParseRune;
use rune::runtime::ToConstValue as ConstRune;
use rune::{
    attribute_macro as RuneAttribute, function as RuneFunction, hash as rune_hash,
    item as rune_item, macro_ as RuneMacro, module as RuneModule, Any as RuneObject,
    FromValue as ReadRune, ToValue as WriteRune,
};

#[derive(RuneObject, ConstRune)]
pub struct Constant {
    #[rune(get, copy)]
    pub value: i64,
}

#[derive(Debug, PartialEq, ReadRune, WriteRune)]
pub struct Point {
    pub x: i64,
}

#[derive(NodeSpan)]
pub struct Positioned {
    #[rune(span)]
    pub location: Span,
    pub other: Span,
}

#[derive(MaybeSpan)]
pub struct OptionalPosition {
    pub location: Option<Span>,
}

#[derive(ParseRune, RuneTokens)]
pub struct Syntax {
    pub ident: rune::ast::Ident,
}

#[RuneFunction(keep)]
pub fn echo(value: i64) -> i64 {
    value
}

#[RuneMacro]
fn empty_macro(
    _: &mut MacroContext<'_, '_, '_>,
    _: &TokenStream,
) -> rune::compile::Result<TokenStream> {
    Ok(TokenStream::new())
}

#[RuneAttribute]
fn empty_attribute(
    _: &mut MacroContext<'_, '_, '_>,
    _: &TokenStream,
    _: &TokenStream,
) -> rune::compile::Result<TokenStream> {
    Ok(TokenStream::new())
}

#[RuneModule(::demo)]
pub fn build_module() -> Result<rune::Module, rune::ContextError> {
    let mut module = rune::Module::from_meta(module_meta)?;
    module.function_meta(echo__meta)?;
    module.macro_meta(empty_macro)?;
    module.macro_meta(empty_attribute)?;
    Ok(module)
}

pub const HASH: rune::Hash = rune_hash!(::demo::Constant);
pub static ITEM: &rune::Item = rune_item!(::demo::Constant);

pub fn quoted() -> rune::macros::Quote<'static> {
    quote_rune!(123)
}

#[test]
fn the_facade_exposes_the_rust_traits_and_metadata() {
    let point = Point { x: 5 };
    let read = Point::from_value(point.to_value().unwrap()).unwrap();
    assert_eq!(read, Point { x: 5 });
    assert_eq!(
        Positioned {
            location: Span::empty(),
            other: Span::empty(),
        }
        .span(),
        Span::empty()
    );
    assert!(OptionalPosition { location: None }.option_span().is_none());
    assert!(Constant { value: 2 }.to_const_value().is_ok());
    assert_eq!(echo(3), 3);
    assert!(build_module().is_ok());
}
