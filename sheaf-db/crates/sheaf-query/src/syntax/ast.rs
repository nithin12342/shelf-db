// crates/sheaf-query/src/syntax/ast.rs — represent match restrict emit
// FILE-032. Depends on nothing. Plain data: parser builds it, TIR lowers it,
// validator checks it. Discrete literal maps are ordered pairs (insertion
// order preserved for canonical class hashing downstream).
#[derive(Clone, Debug, PartialEq)]
pub enum Lit {
    Int(i64),
    Float(f64),
    Str(String),
    Bool(bool),
}

#[derive(Clone, Debug, PartialEq)]
pub enum CmpOp {
    Eq,
    Ne,
    Gt,
    Lt,
    Ge,
    Le,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Expr {
    And(Box<Expr>, Box<Expr>),
    Or(Box<Expr>, Box<Expr>),
    Not(Box<Expr>),
    Cmp { path: Vec<String>, op: CmpOp, lit: Lit },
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
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AggFn {
    Avg,
    Sum,
    Min,
    Max,
    Count,
    Last,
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
            _ => None,
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum EmitItem {
    Field(Vec<String>),
    Aggregate(AggFn, Vec<String>),
    SectionEnergy,
    CohomologyState,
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
    /// Sort keys in declaration order. Each key is a dotted output path and an
    /// ascending flag. An empty list keeps insertion order (G01, G03, G58).
    pub order_by: Vec<(Vec<String>, bool)>,
    /// Row window after the sort: (offset, count). None returns every row (G02).
    pub limit: Option<(usize, usize)>,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Stmt {
    DefineCell(CellDef),
    DefineMorphism(MorphDef),
    InsertCell(InsertCell),
    InsertHyper(InsertHyper),
    Query(Query),
}

#[derive(Clone, Debug, PartialEq)]
pub struct Program {
    pub stmts: Vec<Stmt>,
}
