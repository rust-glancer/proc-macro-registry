mod commands {
    clawless::commands!();

    mod status {
        use clawless::prelude::{
            Args, CommandResult, Context, artifact, clap, command, detail, message,
        };

        #[derive(Debug, Args)]
        pub struct StatusArgs {
            #[arg(long)]
            full: bool,
        }

        #[command(alias = "s")]
        pub async fn status(args: StatusArgs, context: Context) -> CommandResult {
            message!("Status");
            detail!("Full output is {}", args.full);
            artifact!("complete");
            Ok(())
        }
    }

    mod dashboard {
        use clawless::prelude::{Args, CommandResult, Context, application, clap};
        use clawless::tui::projection::Projection;

        #[derive(Debug, Args)]
        pub struct DashboardArgs {}

        #[application]
        pub async fn dashboard(
            _args: DashboardArgs,
            _context: Context,
            _projection: Projection,
        ) -> CommandResult {
            Ok(())
        }
    }
}

clawless::main!();
