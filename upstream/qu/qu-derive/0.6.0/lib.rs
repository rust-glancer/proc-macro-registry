mod minimal {
    use qu::ick_use::{event, Level, Result};

    #[qu::ick]
    fn main() -> Result {
        Ok(())
    }
}

mod asynchronous {
    use qu::ick_use::{event, Clap, Level, Result};

    #[derive(Clap)]
    struct Options {
        #[arg(long)]
        name: Option<String>,
    }

    #[qu::ick(default_log_level = debug)]
    async fn main(mut options: Options) -> Result {
        let _ = options.name.take();
        Ok(())
    }
}
