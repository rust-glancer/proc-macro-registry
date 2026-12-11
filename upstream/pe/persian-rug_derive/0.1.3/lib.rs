use persian_rug::{constraints, contextual, persian_rug, Context, Mutator, Proxy};

#[contextual(Store)]
pub struct Entry(pub u64);

#[persian_rug]
#[derive(Default)]
pub struct Store {
    #[table]
    pub entries: Entry,
}

#[contextual(C)]
pub struct Item<C: Context>(std::marker::PhantomData<C>);

pub struct Link<C: Context> {
    pub item: Proxy<Item<C>>,
}

#[constraints(context = C, access(Item<C>))]
impl<C> Link<C> {
    pub fn store<M: Mutator<Context = C>>(item: Item<C>, mut context: M) -> Self {
        Self {
            item: context.add(item),
        }
    }
}
