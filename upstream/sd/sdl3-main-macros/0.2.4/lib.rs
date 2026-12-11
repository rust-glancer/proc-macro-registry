mod simple {
    #[sdl3_main::main]
    fn run() {}
}

mod callbacks {
    use sdl3_main::AppResult;

    pub struct App;

    #[sdl3_main::app_impl]
    impl App {
        fn app_init() -> Option<()> {
            Some(())
        }

        fn app_iterate() -> AppResult {
            AppResult::Continue
        }

        fn app_event() -> AppResult {
            AppResult::Success
        }
    }
}
