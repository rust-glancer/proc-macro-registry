use std::marker::PhantomData;
use transit_model_procmacro::GetCorresponding;

type Idx<T> = PhantomData<T>;
type IdxSet<T> = Vec<Idx<T>>;

#[derive(GetCorresponding)]
pub struct Model {}

pub struct Origin;
pub struct Destination;

impl GetCorresponding<Destination> for IdxSet<Origin> {
    fn get_corresponding(&self, _: &Model) -> IdxSet<Destination> {
        vec![PhantomData; self.len()]
    }
}

pub fn lookup(model: &Model) -> IdxSet<Destination> {
    model.get_corresponding_from_idx::<Origin, Destination>(PhantomData)
}
