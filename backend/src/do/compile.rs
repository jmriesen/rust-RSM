use ir::{
    ExtrinsicFunction,
    extrinsic_function::{Args, Location},
};
use symbol_table::Ident;

use crate::{
    Compile, byte_code::ByteCode, r#do::CallAsm, expression::ExpressionContext, variable::Kind,
};

use super::{ArgKind, ExtrinsicFunctionCall, ExtrinsicFunctionContext, runtime::DoSource};

impl Compile for ExtrinsicFunction {
    type Context = ExtrinsicFunctionContext;
    fn compile(&self, comp: &mut ByteCode, context: &ExtrinsicFunctionContext) {
        for arg in &self.arguments {
            match arg {
                Args::VarUndefined => comp.push_asm(CallAsm::LoadArg(ArgKind::VarUndefined)),
                Args::ByRef(variable) => {
                    variable.compile(comp, &Kind::Var);
                    comp.push_asm(CallAsm::LoadArg(ArgKind::ByRef))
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
        comp.push_asm(CallAsm::Do(Some((
            ExtrinsicFunctionCall {
                tag,
                routine,
                //TODO: Context should be passed separably
                number_of_arguments_passed: self.arguments.len() as u8,
            },
            match context {
                ExtrinsicFunctionContext::Eval => DoSource::Extrinsic,
                ExtrinsicFunctionContext::Do => DoSource::Do,
            },
        ))));
    }
}
