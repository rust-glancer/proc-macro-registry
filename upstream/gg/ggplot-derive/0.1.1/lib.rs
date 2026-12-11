#[derive(ggplot_derive::Merge)]
pub struct Line {
    title: Option<String>,
    width: Option<f64>,
}

pub fn title() -> String {
    let mut line = Line {
        title: None,
        width: None,
    }
    .with_width(2.0);
    line.set_title("line".to_owned());
    line.get_title()
}
