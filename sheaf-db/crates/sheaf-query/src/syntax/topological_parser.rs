// Timestamp: 2026-12-11_17-00-40 +05:30
// Remote: origin https://github.com/nithin12342/shelf-db.git
// Branch: combined-stack-feature-improvement
// Base commit: e7d7915914fabaded4238696437cf34f020d8991
//
// topological_parser - recursive descent for the six topological statements.
// It reuses the existing token helpers and the dotted-path rule. Every
// failure carries the line and column of the offending token.

use super::ast::Stmt;
use super::lexer::Tok;
use super::parser::{is_kw, ParseError, Parser};
use super::topological_ast::TopoStmt;

pub(super) fn parse_topological_stmt(parser: &mut Parser) -> Result<Stmt, ParseError> {
    let statement = match parser.peek() {
        Some(token) if is_kw(&token.tok, "FRONTIER") => {
            parser.bump();
            parser.eat_kw("BFS")?;
            let source = parser.eat_ident()?;
            parser.eat_kw("DEPTH")?;
            let depth = parser.eat_int()?.max(0) as usize;
            TopoStmt::FrontierBfs { source, depth }
        }
        Some(token) if is_kw(&token.tok, "PULLBACK") => {
            parser.bump();
            parser.eat_kw("JOIN")?;
            let left = parser.parse_path()?.join(".");
            parser.eat_kw("WITH")?;
            let right = parser.parse_path()?.join(".");
            TopoStmt::PullbackJoin { left, right }
        }
        Some(token) if is_kw(&token.tok, "GLUE") => {
            parser.bump();
            parser.eat_kw("SECTIONS")?;
            let a = parser.parse_path()?.join(".");
            parser.eat_kw("WITH")?;
            let b = parser.parse_path()?.join(".");
            TopoStmt::GlueSections { a, b }
        }
        Some(token) if is_kw(&token.tok, "SAMPLE") => {
            parser.bump();
            parser.eat_kw("BY")?;
            TopoStmt::SampleBy { interval: parser.eat_int()? }
        }
        Some(token) if is_kw(&token.tok, "LATEST") => {
            parser.bump();
            parser.eat_kw("ON")?;
            TopoStmt::LatestOn { key: parser.parse_path()?.join(".") }
        }
        Some(token) if is_kw(&token.tok, "ASOF") => {
            parser.bump();
            parser.eat_kw("JOIN")?;
            let left = parser.parse_path()?.join(".");
            parser.eat_kw("WITH")?;
            let right = parser.parse_path()?.join(".");
            TopoStmt::AsOfJoin { left, right }
        }
        _ => return parser.err("FRONTIER, PULLBACK, GLUE, SAMPLE, LATEST, or ASOF"),
    };
    parser.eat(&Tok::Semi, "';'")?;
    Ok(Stmt::Topological(statement))
}
