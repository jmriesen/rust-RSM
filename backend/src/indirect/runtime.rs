use frontend::parser::{self, Parser};
use ir::{
    Variable,
    variable::{Ident, VariableType},
};

use crate::{
    ByteCode, Compile,
    r#do::runtime::DoFrame,
    runtime::{Job, MumpsRuntimeError, RuntimeError, Stack, program_counter::ProgramCounter},
    variable::Kind,
};

impl<'a> Job<'a> {
    //WARNING: This does not do proper error handling.
    // Proper error handling has not been fully worked out yet so this does some janky stuff to
    // make sure stack is reset to a valid state for the next instruction.
    // Errors at the moment should be considered undefined behavior until I can get around to
    // implementing a comprehensive framework.
    pub(crate) fn indrect_asm(
        stack: &mut Stack,
        do_frame: &mut DoFrame,
    ) -> Result<(), RuntimeError> {
        let string = stack.pop_val()?;
        let exp_parser = parser::expression().boxed();
        let var_parser = parser::variable(exp_parser);
        //TODO- CLean up error handling.
        //
        let parser_result = var_parser
            .parse(
                core::str::from_utf8(string.content())
                    .map_err(|x| RuntimeError::StackMachine(x.into()))?,
            )
            .into_result()
            //TODO: Give more specific error message
            //IE $NonexistentVarError
            .map_err(|_| Variable {
                var_type: VariableType::Named {
                    name: Ident("Dummy_VAR_REMOVE_FROM_INTERPR".into()),
                    globle_ident: None,
                },
                subscripts: vec![],
            });
        let ir = match &parser_result {
            Ok(x) => &x.inner,
            Err(x) => x,
        };

        let mut byte_code = ByteCode::new();
        ir.compile(&mut byte_code, &Kind::Bound);
        let pc = ProgramCounter::new_indirect(byte_code);
        do_frame.pc.push(pc);

        parser_result
            .map(|_| ())
            .map_err(|_| MumpsRuntimeError::ExpressionSyntax.into())
    }
}
