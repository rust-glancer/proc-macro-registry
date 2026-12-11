use sigil_stitch::code_block::CodeBlock;
use sigil_stitch::error::SigilStitchError;
use sigil_stitch::prelude::sigil_quote;

pub fn check() -> Result<CodeBlock, SigilStitchError> {
    sigil_quote!(TypeScript { const number = 5; const title = "hello"; })
}
