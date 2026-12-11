use repr_discriminant::ReprDiscriminant;

#[derive(ReprDiscriminant)]
#[repr(i16)]
pub enum Entry<T>
where
    T: Clone,
{
    Stop = -1,
    Save(T) = 2,
}

pub fn tag(entry: &Entry<String>) -> i16 {
    let inherent = entry.discriminant();
    assert_eq!(inherent, ReprDiscriminant::repr_discriminant(entry));
    inherent
}
