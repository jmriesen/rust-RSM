use std::fmt::{Display, Formatter};

use serde::{Deserialize, Serialize};
use symbol_table::Ident;

mod compile;
pub mod runtime;
#[derive(Clone, Copy, Serialize, Deserialize, Debug)]
pub enum ExtrinsicFunctionContext {
    Eval,
    Do,
}

#[derive(Clone, Copy, Serialize, Deserialize, Debug)]
pub enum ArgKind {
    VarUndefined,
    ByRef,
}

#[derive(Clone, Serialize, Deserialize, Debug)]
pub enum CallAsm {
    LoadArg(ArgKind),
    DoArgLess,
    ExtrinsicFunctionCall(ExtrinsicFunctionCall),
}

#[cfg_attr(test, mutants::skip)]
impl Display for CallAsm {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::DoArgLess => write!(f, "Do"),
            Self::ExtrinsicFunctionCall(_) => write!(f, "Fn"),
            Self::LoadArg(_) => write!(f, "Arg"),
        }
    }
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct ExtrinsicFunctionCall {
    tag: Option<Ident>,
    routine: Option<Ident>,
    number_of_arguments_passed: u8,
    return_value_expected: bool,
}
