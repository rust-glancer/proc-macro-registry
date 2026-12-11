pub mod grammar {
    pub struct Foo;

    #[allow(non_camel_case_types)]
    pub enum __RecursaVisitEvent<'visit, 'input> {
        __RecursaTarget_3_Foo(&'visit Foo),
        Other(&'input ()),
    }

    pub struct __RecursaVisitEvents<'input>(core::marker::PhantomData<&'input ()>);

    impl<'input> recursa::__private::VisitEventFamily for __RecursaVisitEvents<'input> {
        type Event<'visit>
            = __RecursaVisitEvent<'visit, 'input>
        where
            Self: 'visit;
    }
}

#[derive(recursa::TotalVisitor)]
#[total_visitor(dispatch = [grammar::Foo], error = core::convert::Infallible)]
pub struct Walk;

impl recursa::Visitor<grammar::Foo> for Walk {
    type Error = core::convert::Infallible;
}
