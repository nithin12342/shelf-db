// Timestamp: 2026-12-06_18-30-00 +05:30
// Remote: origin https://github.com/nithin12342/shelf-db.git
// Branch: combined-stack-feature-improvement
// Base commit: fcd58fa0e74ed7dcb33ab1d4a089732cffc16a39
//
// emit_parser.rs - parse the EMIT SECTION list.
//
// The list holds four item kinds: a boundary solve value (SECTION_ENERGY or
// COHOMOLOGY_STATE), an aggregate call, a plain field path, and a scalar
// expression. The scalar expression surface covers field-to-field compare,
// arithmetic, IS NULL, and LIKE (G04, G09, G10, G11, G12, G44).

use super::ast::{AggFn, EmitItem, Expr, RichExpr};
use super::lexer::Tok;
use super::parser::{is_kw, ParseError, Parser};

impl Parser {
    /// Read the body of `EMIT SECTION { ... }`, including the braces.
    pub(super) fn parse_emit_list(&mut self) -> Result<Vec<EmitItem>, ParseError> {
        self.eat(&Tok::LBrace, "'{'")?;
        let mut emit = Vec::new();
        if !matches!(self.peek().map(|s| &s.tok), Some(Tok::RBrace)) {
            loop {
                emit.push(self.parse_emit_item()?);
                if matches!(self.peek().map(|s| &s.tok), Some(Tok::Comma)) {
                    self.bump();
                } else {
                    break;
                }
            }
        }
        self.eat(&Tok::RBrace, "'}'")?;
        Ok(emit)
    }

    fn parse_emit_item(&mut self) -> Result<EmitItem, ParseError> {
        match self.peek() {
            Some(s) => match &s.tok {
                Tok::Ident(v) if v == "SECTION_ENERGY" => {
                    self.bump();
                    Ok(EmitItem::SectionEnergy)
                }
                Tok::Ident(v) if v == "COHOMOLOGY_STATE" => {
                    self.bump();
                    Ok(EmitItem::CohomologyState)
                }
                Tok::Ident(v) if AggFn::from_name(v).is_some()
                    && matches!(self.peek_next(), Some(Tok::LParen)) =>
                {
                    self.parse_aggregate_or_expression()
                }
                Tok::Int(_) | Tok::Float(_) | Tok::Str(_) | Tok::Bool(_) => {
                    Ok(EmitItem::Expr(self.parse_or()?))
                }
                s if is_kw(s, "NULL") => Ok(EmitItem::Expr(self.parse_or()?)),
                _ => self.parse_field_or_expression(),
            },
            None => self.err("emit item"),
        }
    }

    /// A path is a plain field unless an arithmetic or predicate operator
    /// follows it (G09, G10, G11, G12, G44).
    fn parse_field_or_expression(&mut self) -> Result<EmitItem, ParseError> {
        let path = self.parse_path()?;
        match self.parse_path_tail(path.clone())? {
            Some(expr) => Ok(EmitItem::Expr(expr)),
            None => Ok(EmitItem::Field(path)),
        }
    }

    /// Read `NAME( [DISTINCT] path [, quantile] )`. A bare call is an
    /// aggregate emit item. A call that an operator follows starts a scalar
    /// expression, for example `SUM(r.x) / COUNT(r.y)` (G04, G06, G34).
    fn parse_aggregate_or_expression(&mut self) -> Result<EmitItem, ParseError> {
        let (function, path) = self.parse_aggregate_parts()?;
        let arithmetic = matches!(
            self.peek().map(|s| &s.tok),
            Some(Tok::Plus | Tok::Minus | Tok::Star | Tok::Slash)
        );
        let predicate = matches!(
            self.peek().map(|s| &s.tok),
            Some(Tok::Eq | Tok::Ne | Tok::Gt | Tok::Lt | Tok::Ge | Tok::Le)
        ) || matches!(self.peek().map(|s| &s.tok), Some(s) if is_kw(s, "IS") || is_kw(s, "LIKE") || is_kw(s, "ILIKE"));
        if !arithmetic && !predicate {
            return Ok(EmitItem::Aggregate(function, path));
        }
        let left = RichExpr::Agg(function, path);
        let value = if arithmetic {
            self.parse_add_from(left)?
        } else {
            left
        };
        let tail = self.parse_predicate_tail(value)?;
        Ok(EmitItem::Expr(Expr::Rich(Box::new(tail))))
    }

    fn parse_aggregate_parts(&mut self) -> Result<(AggFn, Vec<String>), ParseError> {
        let name = match self.peek().map(|s| &s.tok) {
            Some(Tok::Ident(name)) => name.clone(),
            _ => return self.err("an aggregate function"),
        };
        let mut function = AggFn::from_name(&name).ok_or_else(|| ParseError {
            line: self.span_here().line,
            col: self.span_here().col,
            expected: "an aggregate function".to_string(),
            found: name.clone(),
        })?;
        self.bump();
        self.eat(&Tok::LParen, "'('")?;
        if matches!(self.peek().map(|s| &s.tok), Some(s) if is_kw(s, "DISTINCT")) {
            self.bump();
            if matches!(function, AggFn::Count) {
                function = AggFn::CountDistinct;
            } else {
                return self.err("DISTINCT only inside COUNT");
            }
        }
        let path = self.parse_path()?;
        if matches!(self.peek().map(|s| &s.tok), Some(Tok::Comma)) {
            self.bump();
            let q = self.eat_number()?;
            if !(0.0..=1.0).contains(&q) {
                return self.err("a quantile in [0, 1]");
            }
            if matches!(function, AggFn::Quantile(_)) {
                function = AggFn::Quantile(q);
            } else {
                return self.err("a quantile only after QUANTILE");
            }
        }
        self.eat(&Tok::RParen, "')'")?;
        Ok((function, path))
    }
}
