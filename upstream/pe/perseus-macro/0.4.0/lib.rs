use perseus::{ReactiveState, UnreactiveState};
use serde::{Deserialize, Serialize};

#[derive(Clone, Serialize, Deserialize, ReactiveState)]
pub struct State {
    pub count: u32,
}

#[derive(Clone, Serialize, Deserialize, UnreactiveState)]
pub struct Settings {
    pub name: String,
}

#[perseus::engine_only_fn]
pub fn build_value() -> u32 {
    1
}

#[perseus::browser_only_fn]
pub fn browser_value() -> u32 {
    2
}

#[perseus::auto_scope]
pub fn view_state(
    cx: sycamore::prelude::Scope,
    state: &StatePerseusRxIntermediate,
) -> sycamore::prelude::View<G> {
    let _ = (cx, state);
    unimplemented!()
}

mod export {
    #[perseus::main_export]
    fn app<G: sycamore::prelude::Html>() -> perseus::prelude::PerseusApp<G> {
        unimplemented!()
    }
}

mod engine {
    #[perseus::engine_main]
    async fn start() {}
}

#[cfg(client)]
mod browser {
    #[perseus::browser_main]
    fn start() -> perseus::client::ClientReturn {
        Ok(())
    }
}

#[perseus::test]
async fn page_loads(_client: &mut fantoccini::Client) -> Result<(), fantoccini::error::CmdError> {
    Ok(())
}

mod universal {
    #[cfg(engine)]
    async fn serve(
        _turbine: &'static perseus::turbine::Turbine<
            perseus::stores::FsMutableStore,
            perseus::i18n::FsTranslationsManager,
        >,
        _options: perseus::server::ServerOptions,
        _address: (String, u16),
    ) {
    }

    #[perseus::main(serve)]
    fn app<G: sycamore::prelude::Html>() -> perseus::prelude::PerseusApp<G> {
        unimplemented!()
    }
}
