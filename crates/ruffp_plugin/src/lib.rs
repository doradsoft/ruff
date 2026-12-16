//! The ruffp checker protocol. Each invocation handles one Python source file.
use std::error::Error;
use std::io;

pub use ruff_python_ast as ast;
pub use ruff_python_parser as parser;
pub use ruff_text_size::{Ranged, TextRange};
use serde::{Deserialize, Serialize};

/// A request from the host. New operations can use a separate method name.
#[derive(Serialize, Deserialize)]
#[serde(tag = "method")]
pub enum Request {
    #[serde(rename = "check/v1")]
    Check(Check),
}

/// The exact text being checked, including unsaved stdin or the result of Ruff fixes.
#[derive(Serialize, Deserialize)]
pub struct Check {
    pub path: String,
    pub source: String,
    pub source_type: ast::PySourceType,
}

impl Check {
    /// Parses this file with Ruff's error-tolerant parser.
    pub fn parse(&self) -> parser::Parsed<ast::ModModule> {
        parser::parse_unchecked_source(&self.source, self.source_type)
    }
}

/// A finding with a half-open UTF-8 byte range in the request source.
#[derive(Serialize, Deserialize)]
pub struct Finding {
    pub code: String,
    pub message: String,
    pub start: u32,
    pub end: u32,
}

impl Finding {
    /// Highlights the given AST node or text range.
    pub fn new(code: &str, message: impl Into<String>, node: impl Ranged) -> Self {
        Self {
            code: code.to_owned(),
            message: message.into(),
            start: node.start().into(),
            end: node.end().into(),
        }
    }
}

/// Reads a single request from stdin and writes the checker's findings to stdout.
/// Send logs to stderr so stdout contains only the response.
pub fn run(check: impl FnOnce(&Check) -> Vec<Finding>) -> Result<(), Box<dyn Error>> {
    let Request::Check(request) = serde_json::from_reader(io::stdin().lock())?;
    serde_json::to_writer(io::stdout().lock(), &check(&request))?;
    Ok(())
}
