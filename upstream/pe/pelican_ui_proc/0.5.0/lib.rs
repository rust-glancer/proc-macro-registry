use pelican_ui::drawable::Shape;
use pelican_ui::layouts::UniformExpand;
use pelican_ui::{Component, Context, Plugin};

#[derive(Component, Debug)]
pub struct View {
    layout: UniformExpand,
    children: Vec<Shape>,
    badge: Option<Box<Shape>>,
    #[skip]
    count: u32,
}

#[derive(pelican_ui_proc::Plugin)]
pub struct Selection;

pub fn child_count(view: &View) -> usize {
    view.children().len()
}
