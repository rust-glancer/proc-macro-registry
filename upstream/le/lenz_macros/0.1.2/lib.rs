use lenz::Lenz;

#[derive(Lenz)]
pub struct Packet<T: Copy> {
    pub value: T,
}
