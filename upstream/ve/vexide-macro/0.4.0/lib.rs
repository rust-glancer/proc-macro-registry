use vexide::prelude::*;
use vexide::program::{CodeSignature, ProgramOptions, ProgramOwner, ProgramType};
use vexide::startup::banner::themes::THEME_SYNTHWAVE;

static CODE: CodeSignature = CodeSignature::new(
    ProgramType::User,
    ProgramOwner::Partner,
    ProgramOptions::empty(),
);

#[vexide::main(banner(enabled = true, theme = THEME_SYNTHWAVE), code_sig = CODE)]
async fn main(_: Peripherals) {}

#[cfg(test)]
mod tests {
    use super::Peripherals;

    #[vexide::test]
    async fn with_runtime(_: Peripherals) {}
}
