#[derive(shoulda::Shoulda)]
pub struct Point {
    pub x: f32,
    pub y: f32,
}

#[test]
fn captures_input() {
    let expected = 5;
    let _input = shoulda::expr_internal!(expected);
}
