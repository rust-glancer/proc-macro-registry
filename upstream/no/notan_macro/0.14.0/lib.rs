use notan::app::AppState;
use notan::prelude::ShaderSource;

#[derive(notan::AppState)]
pub struct State {
    count: u32,
}

#[notan::uniform]
pub struct Params {
    pub gain: f32,
}

#[notan::notan_main]
fn start() -> Result<(), String> {
    Ok(())
}

notan::handler!(Update<&mut S> -> u32);
notan::handler_once!(Finish<&S> -> u32);

const VERTEX: ShaderSource = notan::vertex_shader! {
    "#version 450\nvoid main() { gl_Position = vec4(0.0, 0.0, 0.0, 1.0); }"
};
const FRAGMENT: ShaderSource = notan::fragment_shader! {
    "#version 450\nlayout(location = 0) out vec4 color;\nvoid main() { color = vec4(1.0); }"
};
const INCLUDED_VERTEX: ShaderSource = notan::include_vertex_shader!("shaders/witness.vert");
const INCLUDED_FRAGMENT: ShaderSource = notan::include_fragment_shader!("shaders/witness.frag");

pub fn exercise() {
    let mut state = State { count: 0 };
    let callback = UpdateHandler::<State, &mut State>::callback(|state: &mut State| {
        state.count += 1;
        state.count
    });
    assert_eq!(callback.exec(&mut state), 1);

    let callback = FinishHandler::<State, &State>::callback(|state: &State| state.count);
    assert_eq!(callback.exec(&state), 1);

    let _: [ShaderSource; 4] = [VERTEX, FRAGMENT, INCLUDED_VERTEX, INCLUDED_FRAGMENT];
}
