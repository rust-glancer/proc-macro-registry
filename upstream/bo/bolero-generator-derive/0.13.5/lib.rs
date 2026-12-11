use bolero_generator::TypeGenerator;

#[derive(TypeGenerator)]
pub struct Data<T> {
    value: T,
    #[generator(4..10)]
    count: u64,
}
