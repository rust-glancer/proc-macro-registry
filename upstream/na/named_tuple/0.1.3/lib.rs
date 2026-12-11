use named_tuple::named_tuple;

named_tuple! {
    pub struct Endpoint {
        pub host: String,
        pub port: u16,
    }
}

named_tuple! {
    #[derive(Clone, Copy)]
    pub struct Point<'a> {
        pub name: &'a str,
        pub x: u16,
    }
}

named_tuple! {
    pub struct Pair(pub key, pub value);
}

pub fn example() -> (String, u16, u16) {
    let mut endpoint = Endpoint::new("localhost".into(), 80);
    endpoint.set_port(443);
    let pair = Pair::new("loopback", *endpoint.port());
    let point = Point::new(pair.key(), *pair.value());
    (endpoint.host().clone(), *endpoint.port(), point.x())
}
