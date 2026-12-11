use letclone::clone;

pub struct Source {
    pub label: String,
}

pub fn capture(source: &Source, owner: String) -> (String, String) {
    clone!(source.label, owner);
    (label, owner)
}

pub fn extend(label: String) -> String {
    clone!(mut label);
    label.push('!');
    label
}

pub fn tuple(pair: &(String,)) -> String {
    clone!(pair.0);
    field_0
}
