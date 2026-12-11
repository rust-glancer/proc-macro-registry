use fframes::{svgr, Svgr};

pub fn witness(width: u32) -> (Svgr<'static>, Svgr<'static>) {
    let background = svgr!(<rect width="12" height="20" />);
    let rendered = svgr!(<rect height="20" width={width} />);
    let children = svgr!(<g>{rendered}</g>);
    (background, children)
}
