use ir::intrinsic_functions::VarArg;

use crate::{ByteCode, Compile, expression::ExpressionContext, variable::Kind};

use super::IndirectVar;

impl Compile for VarArg {
    type Context = Kind;

    fn compile(&self, byte_code: &mut ByteCode, context: &Self::Context) {
        match self {
            VarArg::Direct(variable) => variable.compile(byte_code, context),
            VarArg::Indirect(expression) => {
                expression.compile(byte_code, &ExpressionContext::Eval);
                byte_code.push_asm(IndirectVar);
            }
        }
    }
}
