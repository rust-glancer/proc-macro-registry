use varienum::VariantsVec;

#[derive(VariantsVec)]
pub enum Mode {
    #[description = "Ready to start."]
    Ready,
    Waiting,
}
