// crates/sheaf-query/src/syntax/ast.rs — represent match restrict emit
// FILE-032. Depends on nothing. Plain data: parser builds it, TIR lowers it,
// validator checks it. Discrete literal maps are ordered pairs (insertion
// order preserved for canonical class hashing downstream).
use super::topological_ast::TopoStmt;
#[derive(Clone, Debug, PartialEq)]
pub enum Lit {
    Int(i64),
    Float(f64),
    Str(String),
    Bool(bool),
    /// A missing or absent value. The stored cell may omit the field, or the
    /// program may write NULL for it (G12, M02).
    Null,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum CmpOp {
    Eq,
    Ne,
    Gt,
    Lt,
    Ge,
    Le,
}

/// Arithmetic operators for the scalar expression surface (G10, G11).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ArithOp {
    Add,
    Sub,
    Mul,
    Div,
}

/// A scalar expression tree. It holds a path, a literal, an arithmetic node, a
/// comparison between two expressions, an IS NULL test, a LIKE test, or an
/// aggregate call. The executor lowers it to `model::Expr`.
#[derive(Clone, Debug, PartialEq)]
pub enum RichExpr {
    Path(Vec<String>),
    Literal(Lit),
    Cmp { left: Box<RichExpr>, op: CmpOp, right: Box<RichExpr> },
    Arith { left: Box<RichExpr>, op: ArithOp, right: Box<RichExpr> },
    IsNull { operand: Box<RichExpr>, negated: bool },
    Like { operand: Box<RichExpr>, pattern: String, negated: bool, case_insensitive: bool },
    /// An aggregate call used in HAVING. The executor resolves it against the
    /// emitted aggregate column of the same name (G04).
    Agg(AggFn, Vec<String>),
}

#[derive(Clone, Debug, PartialEq)]
pub enum Expr {
    And(Box<Expr>, Box<Expr>),
    Or(Box<Expr>, Box<Expr>),
    Not(Box<Expr>),
    Cmp { path: Vec<String>, op: CmpOp, lit: Lit },
    /// The scalar expression surface. One node keeps the existing walkers
    /// small while it carries paths, arithmetic, null tests, LIKE, and
    /// aggregate calls.
    Rich(Box<RichExpr>),
}

#[derive(Clone, Debug, PartialEq)]
pub struct CellDef {
    pub name: String,
    pub dim: u8,
    pub discrete_fields: Vec<String>,
    pub cont_dim: usize,
}

#[derive(Clone, Debug, PartialEq)]
pub struct MorphDef {
    pub name: String,
    pub from_type: String,
    pub to_type: String,
    pub proj_fields: Vec<(String, String)>,
    pub matrix: Vec<Vec<f64>>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct InsertCell {
    pub type_name: String,
    pub id: u64,
    pub discrete: Vec<(String, Lit)>,
    pub stalk: Vec<f32>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct CellRef {
    pub type_name: String,
    pub id: u64,
}

#[derive(Clone, Debug, PartialEq)]
pub struct InsertHyper {
    pub type_name: String,
    pub id: u64,
    pub boundary: Vec<CellRef>,
    pub discrete: Vec<(String, Lit)>,
    pub stalk: Vec<f32>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct SolveParams {
    pub regularization: f64,
    pub max_iterations: usize,
    pub energy_threshold: f64,
}

/// Aggregate functions over matched hypercell sections.
/// LAST returns the value of the final matched section in scan order.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum AggFn {
    Avg,
    Sum,
    Min,
    Max,
    Count,
    Last,
    /// COUNT(DISTINCT x): the size of the non-null value set (G06).
    CountDistinct,
    /// MEDIAN(x): the 0.5 quantile with linear interpolation (G34).
    Median,
    /// STDDEV(x): the sample standard deviation (G34).
    StdDev,
    /// QUANTILE(x, q): the q quantile with linear interpolation (G34).
    Quantile(f64),
}

impl AggFn {
    pub fn name(self) -> &'static str {
        match self {
            Self::Avg => "AVG",
            Self::Sum => "SUM",
            Self::Min => "MIN",
            Self::Max => "MAX",
            Self::Count => "COUNT",
            Self::Last => "LAST",
            Self::CountDistinct => "COUNT_DISTINCT",
            Self::Median => "MEDIAN",
            Self::StdDev => "STDDEV",
            Self::Quantile(_) => "QUANTILE",
        }
    }

    /// The output column label for one aggregate over one path. HAVING uses
    /// the same label to resolve a finished aggregate value (G04).
    pub fn column_name(self, path: &[String]) -> String {
        match self {
            Self::Quantile(q) => format!("QUANTILE({},{q})", path.join(".")),
            _ => format!("{}({})", self.name(), path.join(".")),
        }
    }

    pub fn from_name(name: &str) -> Option<Self> {
        match name {
            "AVG" => Some(Self::Avg),
            "SUM" => Some(Self::Sum),
            "MIN" => Some(Self::Min),
            "MAX" => Some(Self::Max),
            "COUNT" => Some(Self::Count),
            "LAST" => Some(Self::Last),
            "COUNT_DISTINCT" => Some(Self::CountDistinct),
            "MEDIAN" => Some(Self::Median),
            "STDDEV" => Some(Self::StdDev),
            "QUANTILE" => Some(Self::Quantile(0.5)),
            _ => None,
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum EmitItem {
    Field(Vec<String>),
    Aggregate(AggFn, Vec<String>),
    /// An aggregate over a scalar expression, for example
    /// `SUM(r.l_extendedprice * (1.0 - r.l_discount))`. The executor folds the
    /// expression for each candidate row and labels the column `SUM(exprN)`.
    AggregateExpr(AggFn, Box<RichExpr>),
    /// An emitted scalar expression, for example `r.price * r.quantity`
    /// (G10). The executor labels it `exprN` in emit order.
    Expr(Expr),
    SectionEnergy,
    CohomologyState,
}

impl EmitItem {
    /// Stable output column label for an expression aggregate in emit order.
    pub fn aggregate_expr_column(function: AggFn, ordinal: usize) -> String {
        format!("{}(expr{ordinal})", function.name())
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Query {
    pub hyper_var: String,
    pub hyper_type: String,
    pub overs: Vec<(String, String)>,
    pub where_clause: Option<Expr>,
    pub restrict: Option<Vec<String>>,
    /// Group keys in declaration order. An empty list with no aggregate emit
    /// item keeps the per-section output of the harmonic path.
    pub group_by: Vec<Vec<String>>,
    pub solve: SolveParams,
    pub emit: Vec<EmitItem>,
    /// Post-fold filter over a finished group row (G04). The executor applies
    /// it after the aggregate fold and before ORDER BY.
    pub having: Option<Expr>,
    /// Sort keys in declaration order. Each key is a dotted output path and an
    /// ascending flag. An empty list keeps insertion order (G01, G03, G58).
    pub order_by: Vec<(Vec<String>, bool)>,
    /// Row window after the sort: (offset, count). None returns every row (G02).
    pub limit: Option<(usize, usize)>,
}

#[derive(Clone, Debug, PartialEq)]
// The Query variant holds the full statement tree. Boxing it would change
// every pattern that returns `&Query`, so the size gap stays with a note.
#[allow(clippy::large_enum_variant)]
pub enum Stmt {
    DefineCell(CellDef),
    DefineMorphism(MorphDef),
    InsertCell(InsertCell),
    InsertHyper(InsertHyper),
    Query(Query),
    /// A first-class topological operator statement, evaluated after the
    /// DEFINE and INSERT prefix of the same program.
    Topological(TopoStmt),
}

#[derive(Clone, Debug, PartialEq)]
pub struct Program {
    pub stmts: Vec<Stmt>,
}
