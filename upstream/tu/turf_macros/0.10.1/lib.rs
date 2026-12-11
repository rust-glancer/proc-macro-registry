pub mod file {
    turf::style_sheet!("styles.scss");
}

pub mod inline {
    turf::inline_style_sheet! {
        .button { color: red; }
    }
}
