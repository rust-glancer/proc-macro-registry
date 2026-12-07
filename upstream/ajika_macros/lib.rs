#[ajika::interned(name = "model-witness-files")]
pub struct FileId { path: String }

#[ajika::input(key = u32, durability = High)]
pub struct Settings { #[input(arc)] names: Vec<String> }

pub fn accessors(interner: &ajika::Interner, db: &ajika::Db<'_>, update: &mut ajika::InputUpdate) -> ajika::Result<()> {
    let id = FileId::new(interner, String::new())?;
    let _: String = FileId::from_raw(id.as_raw()).path(interner)?;
    let settings = Settings::at(1);
    settings.set_names(update, Vec::new())?;
    let _: std::sync::Arc<Vec<String>> = settings.names(db)?;
    Ok(())
}
