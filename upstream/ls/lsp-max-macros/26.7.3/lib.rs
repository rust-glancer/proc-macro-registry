use lsp_max::jsonrpc::Result;
use lsp_max::lsp_types::{InitializeParams, InitializeResult};
use lsp_max::{ClientSocket, LanguageServer, LspService};

pub struct Backend;

#[lsp_max::async_trait]
impl LanguageServer for Backend {
    async fn initialize(&self, _: InitializeParams) -> Result<InitializeResult> {
        Ok(InitializeResult::default())
    }

    async fn shutdown(&self) -> Result<()> {
        Ok(())
    }
}

pub fn service() -> (LspService<Backend>, ClientSocket) {
    LspService::new(|_| Backend)
}
