#[derive(serde::Deserialize, serde::Serialize, ankurah::Property)]
pub struct Label(String);

#[derive(ankurah::Model)]
pub struct Note {
    title: String,
}

pub fn title(note: &NoteView) -> Result<String, ankurah::property::PropertyError> {
    note.title()
}
