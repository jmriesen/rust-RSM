use serde::{Deserialize, Serialize};
use symbol_table::Ident;

mod compile;
mod runtime;

#[derive(Debug, Deserialize, Serialize, Clone)]
pub struct VarAsm {
    kind: Kind,
    name: Ident,
    subscripts: usize,
}

#[derive(Debug, Deserialize, Serialize, Clone, Copy)]
pub enum Kind {
    Eval,
    Var,
    Bound,
}
