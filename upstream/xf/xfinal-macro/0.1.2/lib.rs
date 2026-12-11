use rust_xfinal::EndPoint;

pub fn fixture_endpoint() -> EndPoint {
    xfinal_macro::end_point!(192.0.2.1:8080)
}
