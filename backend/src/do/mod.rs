use serde::{Deserialize, Serialize};
use symbol_table::Ident;

mod compile;
pub mod runtime;
#[derive(Clone, Copy)]
pub enum ExtrinsicFunctionContext {
    Eval,
    Do,
}

#[derive(Clone, Copy, Serialize, Deserialize, Debug)]
pub enum ArgumentCodes {
    VarUndefined,
    ByRef,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct ExtrinsicFunctionCall {
    pub tag: Option<Ident>,
    pub routine: Option<Ident>,
    pub number_of_arguments_passed: u8,
    pub return_value_expected: bool,
}
