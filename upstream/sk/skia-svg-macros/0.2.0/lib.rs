use skia_svg_macros::attrs;

pub struct Probe {
    width: u32,
    label: String,
}

#[allow(non_snake_case)]
mod sb {
    use super::Probe;

    pub fn C_Probe_getWidth(probe: &Probe) -> *const u32 {
        &probe.width
    }

    pub fn C_Probe_setWidth(probe: &mut Probe, value: u32) {
        probe.width = value;
    }

    pub fn C_Probe_hasLabel(probe: &Probe) -> bool {
        !probe.label.is_empty()
    }

    pub fn C_Probe_getLabel(probe: &Probe) -> *const String {
        &probe.label
    }

    pub fn C_Probe_setLabel(probe: &mut Probe, value: &String) {
        probe.label = value.clone();
    }
}

impl Probe {
    fn native(&self) -> &Self {
        self
    }

    fn native_mut(&mut self) -> &mut Self {
        self
    }

    attrs! {
        Probe => {
            *width: u32 [get(value => value), set(value => value)],
        }
    }

    attrs! {
        Probe => {
            label?: String [get(value => value), set(&value => value)],
        }
    }
}

pub fn change(probe: &mut Probe, value: String) -> Option<&String> {
    probe.set_width(probe.width() + 1);
    probe.set_label(&value);
    probe.label()
}
