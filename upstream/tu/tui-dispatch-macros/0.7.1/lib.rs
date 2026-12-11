#[derive(Clone, Debug, tui_dispatch::Action)]
pub enum AppAction {
    Reset,
    Load(String),
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash, tui_dispatch::BindingContext)]
pub enum Context {
    Home,
    Search,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash, tui_dispatch::ComponentId)]
pub enum Component {
    Feed,
}

#[derive(tui_dispatch::FeatureFlags)]
pub struct Flags {
    #[flag(default = true)]
    pub shortcuts: bool,
}

#[derive(tui_dispatch::DebugState)]
pub struct State {
    pub active: bool,
}
