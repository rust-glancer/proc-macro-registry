use yew_callbacks::Callbacks;

#[derive(Callbacks)]
pub enum Message {
    Reset,
    Click(#[curry] usize),
}
