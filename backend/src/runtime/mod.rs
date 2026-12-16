use crate::{
    commands::{
        r#do::DoArgLess,
        r#for::{ForEnd, ForFrame, ForMetaData, ForParameterType},
        r#if::IfElse,
        kill::KillInstruction,
        new::NewStackAsm,
        quit::QuitCodes,
        set::SetCodes,
        write::WriteCodes,
    },
    conditional_jumps::{Jump, JumpCodes},
    extrinsic_function::{ArgmentCodes, ExtrinsicFunctionCall},
    intrinsic_functions::{FunctionCodes, Kind1Optional},
    line_info::{EndLine, StartLine},
    operators::{BinaryApply, UnaryApply},
    routine::CompiledRoutine,
    runtime::{
        do_calls::{DoFrameKind, QuitExitErrors, push_do_frame},
        program_counter::ProgramCounter,
    },
    variable::{BuildVarInstructions, LoadVar, PushVar, PushVarArg},
};
use anyhow::Context;
use ir::{
    IntrinsicVar,
    commands::NewKind,
    operators::{Binary, Unary},
};
use serde::{Deserialize, Serialize};
use std::{cmp::Ordering, collections::HashMap, fmt::Debug, str::FromStr};
use symbol_table::{
    CreationError, Direction, Ident, MVar, SymbolTable,
    key::{Path, PathBound, PathType},
};
use thiserror::Error;
use value::Value;
mod do_calls;
pub mod program_counter;
const MAX_DO_FRAMES: usize = 127;

/// On of the standard defined mumps errors
#[derive(Error, PartialEq, Debug)]
pub(crate) enum MumpsRuntimeError {
    #[error("Undefined Index variable")]
    UndefinedIndexVariable,
    #[error("Not yet supported {}",.0)]
    #[allow(unused)]
    NotYetSupported(&'static str),
    #[error("Too few formal parameters")]
    ToManyArgumentsPassed,
    #[error("Line must have a formal list")]
    NoParameterListDefined,
    #[error("Invalid line reference (line not found)")]
    CouldNotFindTagOrCouldNotFindRoutine,
    #[error("Command syntax error")]
    CommandSyntaxError,
    #[error("Command syntax error")]
    SymbolTableError(#[from] CreationError),
    #[error("DO stack overflow (max {MAX_DO_FRAMES})")]
    DoStackOverflow,
    #[error(transparent)]
    QuitError(#[from] QuitExitErrors),
}

/// Anything that could go wrong during runtime.
/// Includes Mumps errors that occur during runtime and errors in the underlying stack machine.
#[derive(Error, Debug)]
pub(crate) enum RuntimeError {
    #[error(transparent)]
    StackMachine(#[from] anyhow::Error),
    #[error(transparent)]
    Mumps(#[from] MumpsRuntimeError),
}

#[derive(Debug)]
pub(crate) struct DoFrame<'a> {
    routine: &'a CompiledRoutine,
    pc: ProgramCounter<'a>,
    // Metadata for all for loops.
    for_stack: Vec<ForFrame>,
    /// Stores the last result of the most resent if predicate.
    /// Used by else.
    test: bool,

    /// How indented are we.
    line_level: u16,
    /// How this frame was started
    kind: DoFrameKind,
}

#[derive(Debug, PartialEq, Clone)]
enum StackValue {
    Value(value::Value),
    Var(MVar<Path>),
    Bound(MVar<PathBound>),
    VarUndefined,
}
mod stack;
pub use stack::Stack;

pub struct Job<'a> {
    workspace: &'a HashMap<Ident, CompiledRoutine>,
    //TODO: Replace with a proper output device later.
    pub buffer: String,
    /// Stack of values
    stack: stack::Stack,
    symbol_table: SymbolTable,
    /// Do Stack
    call_stack: Vec<DoFrame<'a>>,

    error: Option<MumpsRuntimeError>,
}

#[derive(Clone, Copy, Serialize, Deserialize, Debug)]
pub struct EndCommand;
#[derive(Clone, Copy, Serialize, Deserialize, Debug)]
pub struct NoOpCode;

#[derive(Debug, Serialize, Deserialize, Clone)]
#[allow(dead_code)]
/// Placeholder instruction.
/// Used to hold instructions that have not yet been implemented
pub struct TEMP(pub u8);

macro_rules! StackAssembally{
    (
        $($instruction:ident,)*
) => {

#[derive(Debug,serde::Deserialize, serde::Serialize,Clone)]
/// A single stack machine instruction
pub enum StackAssembally {
    $($instruction($instruction),)*
}
    $(
    impl From<$instruction> for StackAssembally {
        fn from(value: $instruction) -> Self {
            Self::$instruction(value)
        }
        }
    )*
    $(
    impl From<&$instruction> for StackAssembally {
        fn from(value: &$instruction) -> Self {
            Self::$instruction(value.clone())
        }
        }
    )*
}}

StackAssembally! {
    LoadVar,
    PushVarArg,
    SetCodes,
    Value,
    WriteCodes,
    Binary,
    Unary,
    EndLine,
    StartLine,
    EndCommand,
    ForMetaData,
    ForParameterType,
    ForEnd,
    NoOpCode,
    IfElse,
    KillInstruction,
    PushVar,
    QuitCodes,
    Jump,
    DoArgLess,
    IntrinsicVar,
    NewStackAsm,
    ExtrinsicFunctionCall,
    FunctionCodes,
    ArgmentCodes,
    TEMP,
}
impl std::fmt::Display for StackAssembally {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            StackAssembally::StartLine(StartLine { line_numb, level }) => {
                write!(f, "\t{line_numb:>2}:{level}")
            }
            StackAssembally::EndLine(_) => write!(f, "\n"),
            StackAssembally::Value(_) => write!(f, "Val"),
            StackAssembally::Binary(_) => write!(f, "OpB"),
            StackAssembally::Unary(_) => write!(f, "OpU"),
            StackAssembally::PushVar(_) => write!(f, "PushVar"),
            StackAssembally::PushVarArg(_) => write!(f, "PushVarArg"),
            StackAssembally::SetCodes(_) => write!(f, "Set"),
            StackAssembally::WriteCodes(_) => write!(f, "Write"),
            StackAssembally::ForMetaData(_) => write!(f, "For("),
            StackAssembally::ForParameterType(_) => write!(f, "ForType"),
            StackAssembally::ForEnd(_) => write!(f, ")For"),
            StackAssembally::FunctionCodes(_) => write!(f, "FnIn"),
            StackAssembally::EndCommand(_) => write!(f, "*"),
            StackAssembally::NoOpCode(_) => write!(f, ""),
            StackAssembally::TEMP(_) => f.write_str("UNKNOWN"),
            StackAssembally::LoadVar(_) => write!(f, "Load"),
            StackAssembally::IfElse(_) => write!(f, "IfElse"),
            StackAssembally::KillInstruction(_) => write!(f, "Kill"),
            StackAssembally::QuitCodes(_) => write!(f, "Quit"),
            StackAssembally::Jump(_) => write!(f, "Jump"),
            StackAssembally::DoArgLess(_) => write!(f, "Do"),
            StackAssembally::IntrinsicVar(_) => write!(f, "VarIn"),
            StackAssembally::NewStackAsm(_) => write!(f, "New"),
            StackAssembally::ExtrinsicFunctionCall(_) => write!(f, "Fn"),
            StackAssembally::ArgmentCodes(_) => write!(f, "Arg"),
        }?;
        Ok(())
    }
}
impl<'a> std::fmt::Display for Job<'a> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let current_stack = self
            .call_stack
            .last()
            .expect("Must be a call stack since we did not exit cleanly");
        let pc_location = current_stack.pc.current_location();
        current_stack.routine.write(f, |f, location| {
            if location == pc_location {
                write!(f, "----><-----")?
            }
            Ok(())
        })
    }
}

impl<'a> Job<'a> {
    pub fn new(routine: Ident, workspace: &'a HashMap<Ident, CompiledRoutine>) -> Self {
        let mut symbol_table = SymbolTable::default();
        symbol_table.push_new_frame();
        let routine = workspace.get(&routine).unwrap();
        let mut job = Self {
            workspace,
            buffer: String::new(),
            stack: stack::Stack::new(),
            symbol_table,
            error: None,
            call_stack: vec![],
        };
        push_do_frame(
            routine,
            &mut job.symbol_table,
            &mut job.call_stack,
            routine.beginning_of_file(),
            vec![],
            DoFrameKind::Do,
        )
        .expect("Can't error if no arguments were provided");
        job
    }
    pub fn run(&mut self) -> anyhow::Result<()> {
        while let Some(do_frame) = self.call_stack.last_mut() {
            if let Some(instruction) = do_frame.pc.next().cloned() {
                match instruction {
                    StackAssembally::Value(value) => {
                        self.stack.push_val(value.clone());
                    }
                    StackAssembally::WriteCodes(write_codes) => match write_codes {
                        WriteCodes::Bang => self.buffer.push('\n'),
                        WriteCodes::Clear => todo!(),
                        WriteCodes::Tab => todo!(),
                        WriteCodes::Expression => {
                            let value = self.stack.pop_val()?;
                            self.buffer
                                .push_str(core::str::from_utf8(value.content()).unwrap());
                        }
                    },
                    StackAssembally::Binary(op) => {
                        let second = self.stack.pop_val()?;
                        let first = self.stack.pop_val()?;
                        self.stack.push_val(op.apply(first, second));
                    }
                    StackAssembally::Unary(op) => {
                        let value = self.stack.pop_val()?;
                        self.stack.push_val(op.apply(value));
                    }
                    StackAssembally::StartLine(line_info) => {
                        match line_info.level.cmp(&do_frame.line_level) {
                            Ordering::Less => {
                                self.call_stack.pop();
                                self.symbol_table.pop_new_frame();
                            }
                            Ordering::Equal => { /*continue*/ }
                            Ordering::Greater => {
                                do_frame.pc.advance_to_next_line();
                            }
                        }
                    }
                    StackAssembally::EndLine(_) | StackAssembally::EndCommand(_) => {}
                    StackAssembally::DoArgLess(_) => {
                        let mut pc = do_frame.pc.clone();
                        pc.advance_to_next_line();
                        push_do_frame(
                            do_frame.routine,
                            &mut self.symbol_table,
                            &mut self.call_stack,
                            pc,
                            vec![],
                            DoFrameKind::DoArgLess,
                        )
                        .expect("Can't error if no arguments were provided");
                    }
                    StackAssembally::ExtrinsicFunctionCall(call) => {
                        match Self::call_extrinsic_function(
                            self.workspace,
                            &mut self.symbol_table,
                            &mut self.call_stack,
                            &mut self.stack,
                            call,
                        ) {
                            Ok(()) => (),
                            Err(RuntimeError::StackMachine(x)) => Err(x)?,
                            Err(RuntimeError::Mumps(runtime_error)) => {
                                self.error = Some(runtime_error)
                            }
                        }
                    }
                    StackAssembally::ForMetaData(meta_data) => {
                        Self::initialize_for_loop(
                            do_frame.pc.current_location(),
                            &mut do_frame.for_stack,
                            &mut self.stack,
                            meta_data,
                        );
                    }
                    StackAssembally::ForParameterType(r#type) => {
                        Self::initialize_for_range(
                            &mut do_frame.for_stack,
                            r#type,
                            &mut self.symbol_table,
                            &mut self.stack,
                            &mut do_frame.pc,
                        )?;
                    }
                    StackAssembally::ForEnd(_for_end) => {
                        Self::loop_condition_check_slash_increment(
                            &mut do_frame.for_stack,
                            &mut self.symbol_table,
                            &mut do_frame.pc,
                            &mut self.error,
                        );
                    }
                    StackAssembally::NoOpCode(_no_op_code) => {}
                    StackAssembally::LoadVar(load_var) => {
                        let var = Self::build_var(&mut self.stack, load_var.var)?;
                        let val = self.symbol_table.get(&var).unwrap_or_default();
                        self.stack.push_val(val);
                    }
                    StackAssembally::SetCodes(code) => match code {
                        SetCodes::Var => {
                            let var = self.stack.pop_var();
                            let val = self.stack.pop_val()?;
                            self.symbol_table.set(&var, &val).unwrap();
                        }
                    },
                    StackAssembally::TEMP { .. } => {
                        panic!("Tried to run unknown stack command")
                    }
                    StackAssembally::IfElse(command) => {
                        use IfElse as E;
                        if let E::If = command {
                            let condition = self.stack.pop_val()?;
                            do_frame.test = bool::from(condition);
                        }
                        if match command {
                            E::IfNoArgs | E::If => !do_frame.test,
                            E::Else => do_frame.test,
                        } {
                            Self::exit_line(
                                &mut do_frame.for_stack,
                                &mut self.symbol_table,
                                &mut do_frame.pc,
                                &mut self.error,
                            );
                        };
                    }
                    StackAssembally::KillInstruction(kill) => {
                        use ir::commands::kill::KillType as E;
                        let mut l_values = vec![];
                        for _ in 0..kill.number_of_variables {
                            l_values.push(self.stack.pop_var());
                        }
                        match kill.r#type {
                            E::Inclusive => {
                                for var in l_values {
                                    self.symbol_table.kill(&var);
                                }
                            }
                            E::Exclusive => {
                                let names: Vec<_> = l_values.into_iter().map(|x| x.name).collect();
                                self.symbol_table.keep(&names);
                            }
                        }
                    }
                    StackAssembally::PushVar(push_var) => {
                        let l_value = Self::build_var(&mut self.stack, push_var.var)?;
                        self.stack.push_var(l_value);
                    }
                    StackAssembally::QuitCodes(quit_codes) => {
                        let result = Self::quit(
                            quit_codes,
                            &mut self.stack,
                            &mut self.symbol_table,
                            &mut self.call_stack,
                        );
                        self.error = self.error.take().or(result.err().map(|x| x.into()));
                    }
                    StackAssembally::Jump(jump) => {
                        let should_jump = match jump.r#type {
                            JumpCodes::Conditional => !bool::from(self.stack.pop_val()?),
                            JumpCodes::Unconditional => {
                                // Should just be "true", but leaving as unimplemented!() until I have a
                                // test case that uses this.
                                unimplemented!()
                            }
                        };
                        if should_jump {
                            do_frame.pc.jump_offset(jump.target)
                        }
                    }
                    StackAssembally::IntrinsicVar(var) => match var {
                        IntrinsicVar::Test => {
                            self.stack.push_val(do_frame.test.into());
                        }
                        _ => {
                            todo!()
                        }
                    },
                    StackAssembally::NewStackAsm(new) => {
                        let NewStackAsm {
                            number_of_variables,
                            kind,
                        } = new;

                        let vars = self
                            .stack
                            .drain(number_of_variables as usize)
                            .map(|x| match x {
                                StackValue::Var(mvar) => mvar,
                                _ => {
                                    panic!("Tried to new something that was not a variable")
                                }
                            })
                            .map(|x| x.name);

                        match kind {
                            NewKind::Inclusive => self.symbol_table.new_var(vars).unwrap(),
                            NewKind::Exclusive => self.symbol_table.new_all_but(vars).unwrap(),
                        }
                    }
                    StackAssembally::FunctionCodes(function) => match function {
                        FunctionCodes::Data => {
                            let var = self.stack.pop_var();
                            let data = self.symbol_table.data(&var);
                            self.stack.push_val(data.into());
                        }
                        FunctionCodes::Order(kind) => {
                            let direction = match kind {
                                Kind1Optional::Default => Direction::Forward,
                                Kind1Optional::One => {
                                    let direction = self.stack.pop_val()?;
                                    if direction == Value::from_str("-1").unwrap() {
                                        Direction::Backward
                                    } else {
                                        Direction::Forward
                                    }
                                }
                            };
                            let var = self.stack.pop_bound();
                            let order = self.symbol_table.order(&var, direction);
                            self.stack.push_val(order.unwrap_or_default());
                        }
                        _ => todo!("not yet supported"),
                    },
                    StackAssembally::ArgmentCodes(argment_codes) => {
                        match argment_codes {
                            ArgmentCodes::VarUndefined => {
                                self.stack.push_var_undefined();
                            }
                            ArgmentCodes::ByRef => { /*Already build/on the stack*/ }
                        }
                    }
                    StackAssembally::PushVarArg(bound) => {
                        let bound = Self::build_var(&mut self.stack, bound.var)?;
                        self.stack.push_bound(bound);
                    }
                }
            } else {
                self.call_stack.pop();
                self.symbol_table.pop_new_frame();
            }
        }
        Ok(())
    }

    /// Exit the current line.
    /// This handles the case where we are in a for loop.
    pub(crate) fn exit_line(
        for_stack: &mut Vec<ForFrame>,
        symbol_table: &mut SymbolTable,
        pc: &mut ProgramCounter<'_>,
        error: &mut Option<MumpsRuntimeError>,
    ) {
        if !for_stack.is_empty() {
            Self::loop_condition_check_slash_increment(for_stack, symbol_table, pc, error);
        } else {
            pc.advance_to_next_line();
        }
    }

    pub fn build_var<K: PathType>(
        r_values: &mut stack::Stack,
        var: BuildVarInstructions,
    ) -> anyhow::Result<MVar<K>> {
        let mut subscripts = vec![];
        for _ in 0..var.subscripts {
            subscripts.push(r_values.pop_val()?);
        }
        subscripts.reverse();
        Ok(MVar::new(var.name, K::new(subscripts.iter()).unwrap()))
    }
}

#[cfg(test)]
mod test {
    use std::{
        collections::HashMap,
        fs::{self},
        path::PathBuf,
    };

    use crate::{
        compile_routine,
        runtime::{Job, stack},
    };
    use anyhow::Context;
    use frontend::{
        parser::{Parser, test_file},
        print_errors,
    };
    use rstest::rstest;
    use symbol_table::Ident;

    fn run_code_check_output(content: &str) {
        let (format, errors) = test_file().parse(&content).into_output_errors();
        print_errors(&errors, &content);
        let test_file = format.unwrap();
        let source = HashMap::from_iter(test_file.routine.iter().map(|(name, source)| {
            (
                Ident::try_from(name.as_str()).unwrap(),
                compile_routine(source),
            )
        }));
        /*
                for (name, routine) in &source {
                    println!("{name}");
                    println!("{routine}");
                }
        */
        let mut job = Job::new(
            Ident::try_from(test_file.routine[0].0.as_str()).unwrap(),
            &source,
        );
        job.run().with_context(|| format!("\n{job}")).unwrap();

        assert_eq!(job.buffer, test_file.output);
        // All values must be used if they were added
        assert_eq!(job.stack, stack::Stack::new());
        // We should exit all the do stacks
        assert!(job.call_stack.is_empty());

        let error_message = job.error.map(|x| x.to_string()).unwrap_or_default();
        assert_eq!(error_message, test_file.runtime_error);
    }

    #[rstest]
    fn runtime_tests(#[files("tests/*/*.test")] file: PathBuf) {
        let content = fs::read_to_string(file).unwrap();
        run_code_check_output(&content);
    }

    #[rstest]
    fn runtime_errors(#[files("tests/*/runtime_errors/*.test")] file: PathBuf) {
        let content = fs::read_to_string(file).unwrap();
        run_code_check_output(&content)
    }

    #[rstest]
    fn syntax_errors(#[files("tests/*/syntax_errors/*.test")] file: PathBuf) {
        let content = fs::read_to_string(file).unwrap();
        let (format, errors) = test_file().parse(&content).into_output_errors();
        print_errors(&errors, &content);
        assert_eq!(
            errors.iter().map(|x| x.to_string()).collect::<String>(),
            format.unwrap().syntax_error
        );
    }
}
