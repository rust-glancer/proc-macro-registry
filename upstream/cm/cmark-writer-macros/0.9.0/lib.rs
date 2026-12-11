use cmark_writer::writer::{BlockWriterProxy, HtmlWriteResult, HtmlWriter};
use cmark_writer::{coded_error, custom_node, structure_error, WriteResult};

#[derive(Clone, Debug, PartialEq)]
#[custom_node(block = true, html_impl = true)]
pub struct Note {
    pub text: String,
}

impl Note {
    fn write_custom(&self, _writer: &mut BlockWriterProxy) -> WriteResult<()> {
        Ok(())
    }

    fn write_html_custom(&self, _writer: &mut HtmlWriter) -> HtmlWriteResult<()> {
        Ok(())
    }
}

#[structure_error(format = "Problem: {}")]
pub struct Structure(pub &'static str);

#[coded_error]
pub struct Coded(pub String, pub String);
