use crevice::{
    glsl::GlslStruct as GpuDeclaration, std140::AsStd140 as Layout140,
    std430::AsStd430 as Layout430,
};

#[derive(GpuDeclaration, Layout140, Layout430)]
pub struct Point {
    x: f32,
    y: f32,
}

#[test]
fn generated_layout_types_and_fields_are_visible() {
    use crevice::{glsl::GlslStruct, std140::Std140, std430::Std430};
    let point = Point { x: 2.0, y: 3.0 };
    let std140: Std140Point = point.as_std140();
    let std430: Std430Point = point.as_std430();
    assert_eq!(std140.as_bytes().len(), 16);
    assert_eq!(std430.as_bytes().len(), 8);
    assert_eq!(Std140Point::ALIGNMENT, 16);
    assert_eq!(Std430Point::ALIGNMENT, 4);
    assert_eq!(Point::FIELDS[0].name, "x");
}
