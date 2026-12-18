use oxc_allocator::{CloneIn, Dummy, GetAddress, TakeIn, UnstableAddress};
use oxc_ast_macros::ast as node;
use oxc_estree::ESTree;
use oxc_span::{Atom, ContentEq, GetSpan, GetSpanMut, Span};

// The trait names are checked here. OXC supplies their implementations
// in separate generated modules.
#[node(visit)]
#[derive(Debug, Clone)]
#[generate_derive(
    CloneIn,
    Dummy,
    TakeIn,
    GetSpan,
    GetSpanMut,
    ContentEq,
    ESTree,
    UnstableAddress
)]
pub struct IdentifierName<'a> {
    pub span: Span,
    #[estree(json_safe)]
    pub name: Atom<'a>,
}

#[node]
#[generate_derive(GetAddress, GetSpan)]
pub enum Expression<'a> {
    Name(IdentifierName<'a>) = 0,
    Missing = 1,
}

#[node]
#[builder(default)]
#[clone_in(default)]
#[content_eq(skip)]
#[estree(skip)]
pub struct ReferenceId(u32);

#[node(foreign = Flags)]
pub struct FlagsAlias(pub u8);

pub fn copy_name<'a>(e: &Expression<'a>) -> Option<IdentifierName<'a>> {
    match e {
        Expression::Name(name) => Some(name.clone()),
        Expression::Missing => None,
    }
}
