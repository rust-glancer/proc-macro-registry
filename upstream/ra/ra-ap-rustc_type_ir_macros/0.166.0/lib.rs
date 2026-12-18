use ra_ap_rustc_type_ir_macros::{
    GenericTypeVisitable, Lift_Generic, TypeFoldable_Generic, TypeVisitable_Generic,
};
use rustc_type_ir::{Interner, lift::Lift};

#[derive(Clone, GenericTypeVisitable, TypeFoldable_Generic, TypeVisitable_Generic, Lift_Generic)]
pub struct Term<I: Interner> {
    ty: I::Ty,
}

// Both Term<I> and the lifted Term<J> need Debug, even if the interner lacks it.
impl<I: Interner> std::fmt::Debug for Term<I> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Term").field("ty", &self.ty).finish()
    }
}

#[derive(Clone, Debug, TypeVisitable_Generic, TypeFoldable_Generic)]
pub enum State<I: Interner + std::fmt::Debug> {
    Ready(Term<I>),
    Empty,
}

pub fn check<I: Interner + std::fmt::Debug, J: Interner>(
    term: Term<I>,
    state: State<I>,
    interner: J,
) where
    I::Ty: Lift<J, Lifted = J::Ty>,
{
    fn foldable<I: Interner, T: rustc_type_ir::TypeFoldable<I>>(_: T) {}
    foldable::<I, _>(state);
    let _: Term<J> = term.lift_to_interner(interner);
}
