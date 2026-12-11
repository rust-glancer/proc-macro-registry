#[derive(serde::Serialize, serde::Deserialize, batpak::EventPayload)]
#[batpak(category = 14, type_id = 5, version = 3)]
pub struct Change {
    pub n: usize,
}

#[derive(Default, batpak::EventSourced)]
#[batpak(input = batpak::event::JsonValueInput, cache_version = 3)]
#[batpak(event = Change, handler = apply)]
pub struct Model {
    pub n: usize,
}

impl Model {
    fn apply(&mut self, change: &Change) {
        self.n = change.n;
    }
}

#[derive(batpak::MultiEventReactor)]
#[batpak(input = batpak::event::JsonValueInput, error = std::io::Error)]
#[batpak(event = Change, handler = react)]
pub struct Reactor {}

impl Reactor {
    fn react(
        &mut self,
        _event: &batpak::event::StoredEvent<Change>,
        _out: &mut batpak::store::ReactionBatch,
        _at_least_once: Option<&batpak::store::AtLeastOnce>,
    ) -> Result<(), std::io::Error> {
        Ok(())
    }
}

#[syncbat::operation(
    descriptor = ECHO,
    register = register_echo,
    register_item = make_echo,
    name = "echo",
    effect = Compute,
    input_schema = "schema.echo.input.v1",
    output_schema = "schema.echo.output.v1",
    receipt_kind = "receipt.echo.v1",
)]
fn echo(bytes: &[u8], _cx: &mut syncbat::Ctx<'_>) -> syncbat::HandlerResult {
    Ok(bytes.to_vec())
}

#[derive(batpak_macros::AllVariants)]
pub enum Format {
    Json = 3,
    Raw = 0,
}

pub const FORMATS: [Format; 2] = Format::ALL;
