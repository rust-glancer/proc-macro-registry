pub mod model {
    use databake::Bake;

    #[derive(Bake)]
    #[databake(path = crate::model)]
    pub struct Entry<'a, T>
    where
        T: Clone,
    {
        pub name: &'a str,
        pub value: T,
    }

    #[derive(Bake)]
    #[databake(path = crate::model)]
    pub enum Choice {
        Label(&'static str),
        Empty,
    }
}
