use glory::display::{Field, Template};
use glory::{Runtime, Widget, field, template, view, widget};

#[widget]
pub fn Title(label: String) -> impl Widget {
    glory::ui::button().label(label)
}

pub fn typed_widget(label: String) -> impl Widget {
    Title::default().label(label)
}

const LABEL: Field = Field::new("label");
pub static SLOT: Template = template!(<field slot={LABEL}/>);
pub static STATIC: Template = template!(<div class="profile">"hello"</div>);

pub fn field_read() -> String {
    struct Data {
        label: String,
    }
    let runtime = Runtime::new();
    let scope = runtime.scope();
    let value = scope.cage(Data {
        label: "hello".into(),
    });
    struct Holder<T> {
        inner: T,
    }
    let holder = Holder { inner: value };
    let label = field!(holder.inner.label);
    let _ = view!(<span>{label}</span>);
    holder.inner.with(|data| data.label.clone())
}
