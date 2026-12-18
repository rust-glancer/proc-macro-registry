use relm4::{WidgetTemplate, gtk};

pub fn label(text: &str) -> gtk::Label {
    relm4::view! {
        label = gtk::Label { set_label: text, }
    }
    label
}

#[relm4::widget_template(pub)]
impl WidgetTemplate for Title {
    view! {
        label = gtk::Label { set_label: "Example", }
    }
}

relm4::new_action_group!(TestActions, "test");
relm4::new_stateless_action!(Close, TestActions, "close");

pub fn menu() -> gtk::gio::Menu {
    relm4_macros::menu! {
        main_menu: { "Close" => Close, }
    }
    main_menu
}
