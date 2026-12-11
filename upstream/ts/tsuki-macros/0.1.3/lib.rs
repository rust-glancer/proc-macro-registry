#[derive(tsuki::FromStr)]
pub enum Mode {
    Windowed,
    FullScreen,
}

pub struct UserData;

#[tsuki::class(associated_data = ())]
impl UserData {
    fn name(
        &self,
        _cx: &tsuki::context::Context<(), tsuki::context::Args>,
    ) -> Result<(), Box<dyn std::error::Error>> {
        Ok(())
    }
}
