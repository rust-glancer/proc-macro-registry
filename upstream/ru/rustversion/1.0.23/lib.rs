pub const ENABLED: bool = rustversion::cfg!(all(stable, since(1.80)));
const _: [(); 1] = [(); rustversion::cfg!(all()) as usize];
const _: [(); 0] = [(); rustversion::cfg!(any()) as usize];
