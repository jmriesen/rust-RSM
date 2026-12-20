use std::{
    collections::HashMap,
    iter::{from_fn, repeat_n},
};

use symbol_table::{Ident, MVar, SymbolTable, key::Path};
use thiserror::Error;
use value::Value;

use crate::{
    commands::{r#for::ForFrame, quit::QuitCodes},
    routine::CompiledRoutine,
    runtime::{
        Job, MumpsRuntimeError, RuntimeError, Stack, StackValue, program_counter::ProgramCounter,
    },
};

use super::{ArgKind, CallAsm, ExtrinsicFunctionCall};

pub const MAX_DO_FRAMES: usize = 127;

#[derive(Error, PartialEq, Debug)]
pub enum QuitExitErrors {
    #[error("QUIT with an argument required")]
    ExpectedArgument,
    #[error("QUIT with an argument not allowed")]
    ExpectedArgumentLess,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DoFrameKind {
    //Run,
    //Job,
    Do,
    DoArgLess,
    Extrinsic,
    //Xecute,
}

#[derive(Debug)]
pub(crate) struct DoFrame<'a> {
    pub(crate) routine: &'a CompiledRoutine,
    pub(crate) pc: Vec<ProgramCounter<'a>>,
    // Metadata for all for loops.
    pub(crate) for_stack: Vec<ForFrame>,
    /// Stores the last result of the most resent if predicate.
    /// Used by else.
    pub(crate) test: bool,

    /// How indented are we.
    pub line_level: u16,
    /// How this frame was started
    kind: DoFrameKind,
}
impl<'a> DoFrame<'a> {
    pub fn pc(&mut self) -> &mut ProgramCounter<'a> {
        self.pc.last_mut().unwrap()
    }
}

// Attempts to build an argument list based on a parameter list signature.
fn build_arguments(
    number_of_arguments_passed: u8,
    parameters: &Option<Vec<Ident>>,
    stack: &mut Stack,
) -> Result<Vec<(Ident, StackValue)>, RuntimeError> {
    let parameter_list_defined = parameters.is_some();

    let arguments_passed =
        from_fn(|| Some(stack.pop().unwrap())).take(number_of_arguments_passed as usize);

    let expected_numb_parameters = parameters.as_ref().map(|x| x.len()).unwrap_or(0);
    let num_missing_arguments =
        expected_numb_parameters as isize - number_of_arguments_passed as isize;

    if num_missing_arguments.is_negative() {
        //We supplied too many arguments
        for _ in arguments_passed {
            //Pulling off arguments that were passed.
        }
        if parameter_list_defined {
            Err(MumpsRuntimeError::ToManyArgumentsPassed.into())
        } else {
            Err(MumpsRuntimeError::NoParameterListDefined.into())
        }
    } else {
        let arguments = parameters
            .iter()
            .flatten()
            .rev()
            .cloned()
            //NOTE: we know that parameter list will always run out first due to number_of_undefined_arguments>=0.
            .zip(
                repeat_n(StackValue::VarUndefined, num_missing_arguments as usize)
                    .chain(arguments_passed),
            );
        Ok(arguments.collect())
    }
}

pub fn push_do_frame<'a>(
    routine: &'a CompiledRoutine,
    symbol_table: &mut SymbolTable,
    stack: &mut Vec<DoFrame<'a>>,
    pc: ProgramCounter<'a>,
    arguments: Vec<(Ident, StackValue)>,
    kind: DoFrameKind,
) -> Result<(), MumpsRuntimeError> {
    if kind == DoFrameKind::DoArgLess {
        // DoArgLess by their vary nature can't have arguments.
        // If this is ever tripped then there is a bug in the interpreter.
        assert_eq!(arguments, vec![])
    }
    if stack.len() >= MAX_DO_FRAMES {
        Err(MumpsRuntimeError::DoStackOverflow)
    } else {
        symbol_table.push_new_frame();
        stack.push(DoFrame {
            routine,
            pc:vec![pc],
            for_stack: vec![],
            test: stack.last().is_some_and(|x| x.test),
            kind,
            line_level:match kind{
                DoFrameKind::DoArgLess => {
                    stack.last().expect("The only time the stack is empty is if we are starting a new job, and in that case line_level_zero should have been set.").line_level + 1
                },
                DoFrameKind::Do | DoFrameKind::Extrinsic => 0,
            }
        });
        initialize_arguments(symbol_table, arguments)?;
        Ok(())
    }
}

fn initialize_arguments(
    symbol_table: &mut SymbolTable,
    arguments: Vec<(Ident, StackValue)>,
) -> Result<(), MumpsRuntimeError> {
    Ok(for (var, value) in arguments {
        match value {
            StackValue::Value(value) => {
                symbol_table.new_var([var.clone()])?;
                symbol_table.set(&MVar::new(var, Path::empty()), &value)?;
            }
            StackValue::Var(mvar) => {
                can_be_passed_by_reference(&mvar)
                    .ok_or(MumpsRuntimeError::CommandSyntaxError)
                    .expect("Parser should have caught this error.");
                symbol_table.connect_and_new(mvar.name, var)?;
            }
            StackValue::VarUndefined => {
                symbol_table.new_var([var])?;
            }
            StackValue::Bound(_) => {
                unreachable!("A bound should never be pushed onto the stack as an argument")
            }
        }
    })
}

/// Only "Normal" variables can be passed by reference.
//Exempting from mutation testing because this check "should always" return true.
//Anything that would fail this "should have been" caught by the parser.
#[cfg_attr(test, mutants::skip)]
fn can_be_passed_by_reference(var: &MVar<Path>) -> bool {
    var.key == Path::empty() && var.user_class_identification_is_local_var()
}

impl<'a> Job<'a> {
    pub(crate) fn quit(
        quit_codes: QuitCodes,
        stack: &mut Stack,
        symbol_table: &mut SymbolTable,
        call_stack: &mut Vec<DoFrame<'a>>,
    ) -> Result<(), QuitExitErrors> {
        let do_frame = call_stack.last_mut().unwrap();
        let kind = do_frame.kind;

        let result = if let Some(for_frame) = do_frame.for_stack.pop() {
            do_frame.pc().jump(for_frame.r#break);
            match quit_codes {
                QuitCodes::WithoutArg => Ok(()),
                QuitCodes::WithArg => Err(QuitExitErrors::ExpectedArgumentLess),
            }
        } else {
            call_stack.pop();
            symbol_table.pop_new_frame();
            match kind {
                DoFrameKind::Do | DoFrameKind::DoArgLess => match quit_codes {
                    QuitCodes::WithoutArg => Ok(()),
                    QuitCodes::WithArg => Err(QuitExitErrors::ExpectedArgumentLess),
                },
                DoFrameKind::Extrinsic => match quit_codes {
                    QuitCodes::WithoutArg => Err(QuitExitErrors::ExpectedArgument),
                    QuitCodes::WithArg => Ok(()),
                },
            }
        };
        //Adding or removing a value to fix the stack.
        match result {
            Ok(()) => {}
            Err(QuitExitErrors::ExpectedArgument) => {
                stack.push_val(Value::empty());
            }
            Err(QuitExitErrors::ExpectedArgumentLess) => {
                stack.pop_val().unwrap();
            }
        }
        result
    }

    pub(crate) fn call_extrinsic_function(
        workspace: &'a HashMap<Ident, CompiledRoutine>,
        symbol_table: &mut SymbolTable,
        call_stack: &mut Vec<DoFrame<'a>>,
        stack: &mut Stack,
        call: ExtrinsicFunctionCall,
    ) -> Result<(), RuntimeError> {
        let routine = if let Some(routine) = call.routine {
            workspace
                .get(&routine)
                .ok_or(MumpsRuntimeError::CouldNotFindTagOrCouldNotFindRoutine)
        } else {
            Ok(call_stack.last().unwrap().routine)
        }?;

        let (pc, parameters) = routine
            .tag(call.tag.as_ref())
            .ok_or(MumpsRuntimeError::CouldNotFindTagOrCouldNotFindRoutine)?;
        let arguments = build_arguments(call.number_of_arguments_passed, parameters, stack)?;
        push_do_frame(
            routine,
            symbol_table,
            call_stack,
            pc,
            arguments,
            if call.return_value_expected {
                DoFrameKind::Extrinsic
            } else {
                DoFrameKind::Do
            },
        )?;
        Ok(())
    }
    pub(crate) fn call_asm(
        asm: CallAsm,
        call_stack: &mut Vec<DoFrame<'a>>,
        symbol_table: &mut SymbolTable,
        stack: &mut Stack,
        workspace: &'a HashMap<Ident, CompiledRoutine>,
    ) -> Result<(), RuntimeError> {
        let do_frame = call_stack.last_mut().unwrap();
        match asm {
            CallAsm::DoArgLess => {
                let mut pc = do_frame.pc().clone();
                pc.advance_to_next_line();
                push_do_frame(
                    do_frame.routine,
                    symbol_table,
                    call_stack,
                    pc,
                    vec![],
                    DoFrameKind::DoArgLess,
                )
                .expect("Can't error if no arguments were provided");
            }
            CallAsm::ExtrinsicFunctionCall(call) => {
                Self::call_extrinsic_function(workspace, symbol_table, call_stack, stack, call)?
            }
            CallAsm::LoadArg(argment_codes) => {
                match argment_codes {
                    ArgKind::VarUndefined => stack.push_var_undefined(),
                    ArgKind::ByRef => { /*Already build/on the stack*/ }
                }
            }
        }
        Ok(())
    }
}
