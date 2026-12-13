use ir::{
    ExtrinsicFunction,
    extrinsic_function::{Args, Location},
};
use serde::{Deserialize, Serialize};
use symbol_table::Ident;

use super::Compile;
use crate::{
    byte_code::ByteCode, expression::ExpressionContext, macros::OpCodes, runtime::StackAssembally,
    variable::VarContext,
};
#[derive(Clone, Copy)]
pub enum ExtrinsicFunctionContext {
    Eval = 0b10000001,
    Do = 0,
}

OpCodes! {
    ArgmentCodes {
        VarUndefined = 169,
        ByRef = 168,
}
}

OpCodes!(
    CallCode {
        Tag = 141,
        Routine = 142,
        TagRoutine = 143,
    }
);
//                       Mask Bits 76543210
const ARGUMENTS_MASK: u8 = /* */ 0b01111111;
const RETURN_EXP_MASK: u8 = /**/ 0b10000000;

impl Compile for ExtrinsicFunction {
    type Context = ExtrinsicFunctionContext;
    fn compile(&self, comp: &mut ByteCode, context: &ExtrinsicFunctionContext) {
        for arg in &self.arguments {
            match arg {
                Args::VarUndefined => {
                    comp.push_asm(StackAssembally::ArgmentCodes(ArgmentCodes::VarUndefined))
                }
                Args::ByRef(variable) => {
                    variable.compile(comp, &VarContext::Build);
                    comp.push_asm(StackAssembally::ArgmentCodes(ArgmentCodes::ByRef))
                }
                Args::Expression(expression) => expression.compile(comp, &ExpressionContext::Eval),
            }
        }

        // Location
        let (tag, routine): (Option<&str>, Option<&str>) = match &self.location {
            Location::Tag(tag) => (Some(&tag.0), None),
            Location::Routine(routine) => (None, Some(&routine.0)),
            Location::TagRoutine(tag, routine) => (Some(&tag.0), Some(&routine.0)),
        };
        let routine = routine.map(|ident| Ident::try_from(ident).unwrap());
        let tag = tag.map(|ident| Ident::try_from(ident).unwrap());
        comp.push_asm(StackAssembally::ExtrinsicFunctionCall(
            ExtrinsicFunctionCall {
                tag,
                routine,
                //TODO: Context should be passed separably
                number_of_arguments_passed: self.arguments.len() as u8,
                return_value_expected: match context {
                    ExtrinsicFunctionContext::Eval => true,
                    ExtrinsicFunctionContext::Do => false,
                },
            },
        ));
    }
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct ExtrinsicFunctionCall {
    pub tag: Option<Ident>,
    routine: Option<Ident>,
    pub number_of_arguments_passed: u8,
    pub return_value_expected: bool,
}
