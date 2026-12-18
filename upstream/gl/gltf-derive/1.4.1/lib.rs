use gltf_derive::Validate as ValidateFields;
use validation::Validate;

// This derive runs inside gltf-json and looks for these items at the crate root.
pub use gltf_json::{validation, Path, Root};

#[derive(ValidateFields)]
pub struct Node<T = u32>
where
    T: Validate,
{
    pub child_nodes: Vec<T>,
    pub name: Option<String>,
}

#[derive(ValidateFields)]
pub struct Empty;

#[derive(ValidateFields)]
#[gltf(validate_hook = "check_camera")]
pub struct Camera {
    pub perspective: Option<f32>,
}

fn check_camera<P, R>(camera: &Camera, _root: &Root, path: P, report: &mut R)
where
    P: Fn() -> Path,
    R: FnMut(&dyn Fn() -> Path, validation::Error),
{
    if camera.perspective.is_none() {
        report(&path, validation::Error::Missing);
    }
}

pub fn validate_node(node: &Node, root: &Root) {
    let mut report = |_: &dyn Fn() -> Path, _: validation::Error| {};
    node.validate(root, Path::new, &mut report);
    Empty.validate(root, Path::new, &mut report);
    Camera { perspective: None }.validate(root, Path::new, &mut report);
}
