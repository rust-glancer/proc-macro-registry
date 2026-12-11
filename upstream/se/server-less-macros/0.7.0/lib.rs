pub struct App;

#[server_less::cli]
impl App {
    fn list(&self, _limit: usize) {}
}
