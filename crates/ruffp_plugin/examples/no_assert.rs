//! Report every assert statement, including those nested in functions.
use std::error::Error;

use ruffp_plugin::ast::Stmt;
use ruffp_plugin::ast::statement_visitor::{self, StatementVisitor};
use ruffp_plugin::{Check, Finding};

struct NoAssert(Vec<Finding>);

impl<'a> StatementVisitor<'a> for NoAssert {
    fn visit_stmt(&mut self, stmt: &'a Stmt) {
        if let Stmt::Assert(_) = stmt {
            self.0
                .push(Finding::new("DEMO001", "Use an explicit check", stmt));
        }
        statement_visitor::walk_stmt(self, stmt);
    }
}

fn check(file: &Check) -> Vec<Finding> {
    let mut checker = NoAssert(Vec::new());
    checker.visit_body(file.parse().suite());
    checker.0
}

fn main() -> Result<(), Box<dyn Error>> {
    ruffp_plugin::run(check)
}
