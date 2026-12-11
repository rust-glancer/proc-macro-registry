#[ajika::interned(name = "expander-witness-files")]
pub struct FileId { path: String }

#[ajika::input(key = u32, durability = High)]
pub struct Settings {
    #[input(arc, initialize = Settings::load_names)]
    names: Vec<String>,
}

impl Settings {
    fn load_names(_: &u32, _: &dyn ajika::InputInit) -> ajika::Result<Vec<String>> {
        Ok(Vec::new())
    }
}

pub fn accessors(interner: &ajika::Interner, db: &ajika::Db<'_>, update: &mut ajika::InputUpdate) -> ajika::Result<()> {
    let id = FileId::new(interner, String::new())?;
    let _: String = FileId::from_raw(id.as_raw()).path(interner)?;
    let settings = Settings::at(1);
    settings.set_names(update, Vec::new())?;
    let _: std::sync::Arc<Vec<String>> = settings.names(db)?;
    Ok(())
}

type Complex<A, B> = (A, B);

struct Policies;
impl Policies {
    fn choose(_: &u8) -> ajika::Durability { ajika::Durability::High }
}

#[ajika::input(key = Complex<u16, u8>, durability = High)]
pub struct Overrides {
    #[input(durability = Medium)]
    setting: bool,
    #[input(durability = Policies::choose)]
    counter: u8,
}

pub type InputPayload = u32;

#[ajika::input(key = u32, durability = Low)]
pub struct DocumentInput {
    payload: InputPayload,
}

pub fn read_payload(input: &DocumentInput, db: &ajika::Db<'_>) -> ajika::Result<InputPayload> {
    input.payload(db)
}
