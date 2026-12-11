#[derive(vgi_rpc::VgiArrow)]
#[vgi_arrow(name = "Grid point")]
pub struct Point {
    pub x: f64,
    pub label: Option<String>,
}

#[derive(serde::Serialize, serde::Deserialize, vgi_rpc::StreamState)]
#[stream_state(rebuild = "crate::rebuild")]
pub struct State {
    pub index: usize,
}

fn rebuild(state: &mut State) {
    state.index %= 8;
}
