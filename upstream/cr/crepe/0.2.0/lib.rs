use crepe::crepe;

crepe! {
    @input
    pub struct Edge(pub u32, pub u32);

    @output
    pub struct Reachable(pub u32, pub u32);

    @output
    pub struct Source(pub u32);

    Reachable(a, b) <- Edge(a, b);
    Reachable(a, c) <- Reachable(a, b), Edge(b, c);
    Source(a) <- Edge(a, _);
}

pub fn exercise() {
    let edges = [Edge(1, 2), Edge(2, 3)];
    let mut runtime = Crepe::new();
    runtime.extend(&edges);
    runtime.extend([Edge(3, 4)]);

    let (reachable, sources) = runtime.run();
    assert!(reachable.contains(&Reachable(1, 4)));
    assert!(sources.contains(&Source(2)));
}
