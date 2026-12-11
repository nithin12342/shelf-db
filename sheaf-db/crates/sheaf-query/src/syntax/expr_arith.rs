// Timestamp: 2026-12-06_18-35-37 +05:30
// Remote: origin https://github.com/nithin12342/shelf-db.git
// Branch: combined-stack-feature-improvement
// Base commit: fcd58fa0e74ed7dcb33ab1d4a089732cffc16a39
//
// expr_arith.rs - parse the scalar expression surface.
// FILE-031d. Depends on FILE-030 (tokens) + FILE-032 (AST shapes).
// This file adds arithmetic precedence, field-to-field comparison, IS NULL,
// LIKE, and aggregate calls for HAVING (G04, G09, G10, G11, G12). The boolean
// layer stays in expr_parser.rs; this file reads one predicate at a time.
use super::ast::{AggFn, ArithOp, CmpOp, Expr, RichExpr};
use super::lexer::Tok;
use super::parser::{is_kw, ParseError, Parser};

impl Parser {
    /// Read one predicate. The left side is an arithmetic expression, and the
    /// right side is another arithmetic expression for a comparison.
    pub(super) fn parse_predicate(&mut self) -> Result<RichExpr, ParseError> {
        let left = self.parse_add()?;
        self.parse_predicate_tail(left)
    }

    /// Read the operator and the right side of a predicate that already has a
    /// left side. EMIT uses this form after it reads one path.
    pub(super) fn parse_predicate_tail(
        &mut self,
        left: RichExpr,
    ) -> Result<RichExpr, ParseError> {
        let op = match self.peek() {
            Some(s) => match &s.tok {
                Tok::Eq => Some(CmpOp::Eq),
                Tok::Ne => Some(CmpOp::Ne),
                Tok::Gt => Some(CmpOp::Gt),
                Tok::Lt => Some(CmpOp::Lt),
                Tok::Ge => Some(CmpOp::Ge),
                Tok::Le => Some(CmpOp::Le),
                _ => None,
            },
            None => None,
        };
        if let Some(op) = op {
            self.bump();
            let right = self.parse_add()?;
            return Ok(RichExpr::Cmp {
                left: Box::new(left),
                op,
                right: Box::new(right),
            });
        }
        if matches!(self.peek().map(|s| &s.tok), Some(s) if is_kw(s, "IS")) {
            self.bump();
            let negated = if matches!(self.peek().map(|s| &s.tok), Some(s) if is_kw(s, "NOT")) {
                self.bump();
                true
            } else {
                false
            };
            self.eat_kw("NULL")?;
            return Ok(RichExpr::IsNull {
                operand: Box::new(left),
                negated,
            });
        }
        // `x NOT LIKE y` and `x NOT ILIKE y` negate the substring test.
        let (negated, case_insensitive) = if matches!(self.peek().map(|s| &s.tok), Some(s) if is_kw(s, "NOT"))
            && matches!(self.peek_next(), Some(s) if is_kw(s, "LIKE") || is_kw(s, "ILIKE"))
        {
            self.bump();
            let ci = matches!(self.peek().map(|s| &s.tok), Some(s) if is_kw(s, "ILIKE"));
            (true, ci)
        } else if matches!(self.peek().map(|s| &s.tok), Some(s) if is_kw(s, "LIKE")) {
            (false, false)
        } else if matches!(self.peek().map(|s| &s.tok), Some(s) if is_kw(s, "ILIKE")) {
            (false, true)
        } else {
            return Ok(left);
        };
        self.bump();
        let pattern = match self.peek().map(|s| &s.tok) {
            Some(Tok::Str(v)) => {
                let v = v.clone();
                self.bump();
                v
            }
            _ => return self.err("a string LIKE pattern"),
        };
        Ok(RichExpr::Like {
            operand: Box::new(left),
            pattern,
            negated,
            case_insensitive,
        })
    }

    fn parse_add(&mut self) -> Result<RichExpr, ParseError> {
        let left = self.parse_mul()?;
        self.parse_add_from(left)
    }

    /// Fold addition and subtraction onto a left side that the caller already
    /// read. Multiplication and division bind tighter than addition.
    pub(super) fn parse_add_from(
        &mut self,
        mut left: RichExpr,
    ) -> Result<RichExpr, ParseError> {
        loop {
            let op = match self.peek().map(|s| &s.tok) {
                Some(Tok::Plus) => ArithOp::Add,
                Some(Tok::Minus) => ArithOp::Sub,
                Some(Tok::Star) => ArithOp::Mul,
                Some(Tok::Slash) => ArithOp::Div,
                _ => break,
            };
            self.bump();
            let right = if matches!(op, ArithOp::Mul | ArithOp::Div) {
                self.parse_primary()?
            } else {
                self.parse_mul()?
            };
            left = RichExpr::Arith {
                left: Box::new(left),
                op,
                right: Box::new(right),
            };
        }
        Ok(left)
    }

    fn parse_mul(&mut self) -> Result<RichExpr, ParseError> {
        let mut left = self.parse_primary()?;
        loop {
            let op = match self.peek().map(|s| &s.tok) {
                Some(Tok::Star) => ArithOp::Mul,
                Some(Tok::Slash) => ArithOp::Div,
                _ => break,
            };
            self.bump();
            let right = self.parse_primary()?;
            left = RichExpr::Arith {
                left: Box::new(left),
                op,
                right: Box::new(right),
            };
        }
        Ok(left)
    }

    fn parse_primary(&mut self) -> Result<RichExpr, ParseError> {
        match self.peek() {
            Some(s) if matches!(&s.tok, Tok::LParen) => {
                self.bump();
                let inner = self.parse_or()?;
                self.eat(&Tok::RParen, "')'")?;
                match inner {
                    Expr::Rich(inner) => Ok(*inner),
                    _ => self.err("a scalar expression inside parentheses"),
                }
            }
            Some(s)
                if matches!(&s.tok, Tok::Int(_) | Tok::Float(_) | Tok::Str(_) | Tok::Bool(_))
                    || matches!(&s.tok, Tok::Kw(k) if k == "NULL") =>
            {
                Ok(RichExpr::Literal(self.eat_lit()?))
            }
            Some(s) if matches!(&s.tok, Tok::Ident(_)) => {
                if let Some(Tok::Ident(name)) = self.peek().map(|s| &s.tok) {
                    let name = name.clone();
                    if AggFn::from_name(&name).is_some()
                        && matches!(self.peek_next(), Some(Tok::LParen))
                    {
                        return self.parse_aggregate_call(&name);
                    }
                }
                Ok(RichExpr::Path(self.parse_path()?))
            }
            _ => self.err("a field path, a literal, or a scalar expression"),
        }
    }

    fn parse_aggregate_call(&mut self, name: &str) -> Result<RichExpr, ParseError> {
        let mut function = AggFn::from_name(name).ok_or_else(|| ParseError {
            line: self.span_here().line,
            col: self.span_here().col,
            expected: "an aggregate function".to_string(),
            found: name.to_string(),
        })?;
        self.bump();
        self.eat(&Tok::LParen, "'('")?;
        if matches!(self.peek().map(|s| &s.tok), Some(s) if is_kw(s, "DISTINCT")) {
            self.bump();
            if !matches!(function, AggFn::Count) {
                return self.err("DISTINCT only inside COUNT");
            }
            function = AggFn::CountDistinct;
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
        Ok(RichExpr::Agg(function, path))
    }

    /// Read what follows one path in an EMIT list. The result is None when the
    /// path is a plain field, and Some when the item is an expression.
    pub(super) fn parse_path_tail(
        &mut self,
        path: Vec<String>,
    ) -> Result<Option<Expr>, ParseError> {
        let arithmetic = matches!(
            self.peek().map(|s| &s.tok),
            Some(Tok::Plus | Tok::Minus | Tok::Star | Tok::Slash)
        );
        let predicate = matches!(
            self.peek().map(|s| &s.tok),
            Some(Tok::Eq | Tok::Ne | Tok::Gt | Tok::Lt | Tok::Ge | Tok::Le)
        ) || matches!(self.peek().map(|s| &s.tok), Some(s) if is_kw(s, "IS") || is_kw(s, "LIKE") || is_kw(s, "ILIKE"));
        if !arithmetic && !predicate {
            return Ok(None);
        }
        let left = if arithmetic {
            self.parse_add_from(RichExpr::Path(path))?
        } else {
            RichExpr::Path(path)
        };
        let tail = self.parse_predicate_tail(left)?;
        Ok(Some(Expr::Rich(Box::new(tail))))
    }
}
