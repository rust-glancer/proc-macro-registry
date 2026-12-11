use eventcore::{
    Command, CommandStreams, ModelCommand, ModelEffect, ModelEvent, ModelInput, ModelOutput,
    ModelReadModel, ModelState, StreamId, StreamIdentity, mapping, model,
};

#[derive(Command)]
pub struct RawCommand {
    #[stream]
    id: StreamId,
}

#[derive(StreamIdentity)]
pub struct Key(StreamId);

#[derive(ModelInput)]
pub struct Input {
    #[model(origin)]
    count: u32,
}

#[derive(ModelCommand)]
pub struct Update {
    #[stream]
    id: Key,
    count: u32,
}

#[derive(ModelEvent)]
pub enum Event {
    Started,
    Changed(u32),
}

#[derive(ModelEffect)]
pub enum Effect {
    None,
}

#[derive(ModelOutput)]
pub struct Output {
    count: u32,
}

#[derive(ModelReadModel)]
pub struct View {
    count: u32,
}

#[derive(ModelState)]
pub struct State {
    #[model(default)]
    count: u32,
}

mapping! {
    ToUpdate: Input.count => Update.count using copy;
}

pub fn trait_witness(raw: &RawCommand, update: &Update, key: &Key) -> model::Modeled<State> {
    let _ = raw.stream_declarations();
    let _ = update.stream_declarations();
    let _ = model::StreamIdentity::as_stream_id(key);
    let _ = ToUpdate::apply(&Input { count: 1 });
    <State as model::ModelState>::initial()
}
