use std::{collections::HashMap, sync::Arc};

use ajika as runtime;

#[ajika::interned(name = "expander-witness-files")]
pub struct FileId { path: String }

pub fn path_for_file<'db>(
    db: &ajika::Db<'db>,
    files: &ajika::Output<HashMap<FileId, String>>,
    id: FileId,
) -> ajika::Result<Option<&'db String>> {
    let paths = files.value_ref(db)?;
    Ok(paths.get(&id))
}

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

#[ajika::output(crate = runtime)]
pub struct FileDeclarations {
    items: Vec<u32>,
    #[output(optional, name = "source")]
    text: String,
    revision: Option<u32>,
}

fn validate_file(_: &FileDeclarations) -> ajika::Result<()> {
    Ok(())
}

#[ajika::query(validate = validate_file, name = "file")]
pub fn file_declarations(db: &ajika::Db<'_>, id: u32) -> ajika::Result<FileDeclarations> {
    let values = vec![id];
    FileDeclarations::new(db, values, Some(Arc::new(id.to_string())), Some(id))
}

#[ajika::query(forward)]
pub fn shared_items(db: &ajika::Db<'_>, id: u32) -> ajika::Result<Arc<Vec<u32>>> {
    file_declarations(db, id)?.items.value(db)
}

type Shared<T> = ajika::Result<Arc<T>>;

#[runtime::query(crate = runtime)]
impl FileDeclarations {
    #[query(forward, returns(ref))]
    pub fn borrowed_items(db: &ajika::Db<'_>, id: u32) -> Shared<Vec<u32>> {
        shared_items(db, id)
    }

    pub fn has_source(&self) -> bool {
        self.text.is_some()
    }
}

#[ajika::query(transient, returns(ref), crate = runtime)]
pub fn item_count(db: &runtime::Db<'_>, id: u32) -> runtime::Result<usize> {
    let declarations = file_declarations(db, id)?;
    let items = declarations.items.value_ref(db)?;
    Ok(items.len())
}

pub fn check_outputs<'db>(db: &ajika::Db<'db>, id: u32) -> ajika::Result<()> {
    let parts: Arc<FileDeclarations> = file_declarations(db, id)?;
    let _ = parts.has_source();
    let _: &ajika::Output<Vec<u32>> = &parts.items;
    let _: &Option<ajika::Output<String>> = &parts.text;
    let _: &ajika::Output<Option<u32>> = &parts.revision;
    let _: Arc<Vec<u32>> = shared_items(db, id)?;
    let borrowed = FileDeclarations::borrowed_items(db, id)?;
    let _: &'db Vec<u32> = borrowed;
    let count = item_count(db, id)?;
    let _: &'db usize = count;
    Ok(())
}

mod custom {
    type Result<T> = ajika::Result<Vec<T>>;

    #[ajika::query]
    pub fn selected(db: &ajika::Db<'_>, id: u32) -> Result<u32> {
        Ok(vec![id])
    }
}

pub fn indirect(db: &ajika::Db<'_>, id: u32) -> ajika::Result<()> {
    let stored = db.query::<item_count>(id)?;
    let _: Arc<usize> = stored;
    let file = db.query_ref::<file_declarations>(id)?;
    let values = file.items.value_ref(db)?;
    let _: &Vec<u32> = values;
    let alias = custom::selected(db, id)?;
    let _: Arc<Vec<u32>> = alias;
    let shared = db.query::<shared_items>(id)?;
    let _: Arc<Vec<u32>> = shared;
    Ok(())
}
