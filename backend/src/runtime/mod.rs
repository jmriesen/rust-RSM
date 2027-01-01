use crate::{
    ByteCode, Compile,
    byte_code::write_byte_code,
    commands::{
        r#for::{ForAsm, ForFrame},
        r#if::IfElse,
        kill::KillInstruction,
        new::NewStackAsm,
        quit::QuitCodes,
        set::SetCodes,
        write::WriteCodes,
    },
    conditional_jumps::{Jump, JumpCodes},
    r#do::{
        CallAsm,
        runtime::{DoFrame, DoSource, QuitExitErrors, push_do_frame},
    },
    indirect::IndirectVar,
    intrinsic_functions::{FunctionCodes, TriggerError},
    line::LineAsm::{self},
    operators::{BinaryApply, UnaryApply},
    routine::Workspace,
    runtime::program_counter::ProgramCounter,
    variable::VarAsm,
};
use anyhow::anyhow;
use frontend::parser::Parser;
use ir::{
    IntrinsicVar,
    commands::NewKind,
    operators::{Binary, Unary},
};
use serde::{Deserialize, Serialize};
use std::{
    fmt::{Debug, Display, Formatter},
    io::Write,
};
use symbol_table::{CreationError, Ident, SymbolTable};
use thiserror::Error;
use value::Value;
pub mod program_counter;
mod stack;
use crate::r#do::runtime::MAX_DO_FRAMES;
pub use stack::{Stack, StackValue};

/// On of the standard defined mumps errors
#[derive(Error, PartialEq, Debug, Serialize, Deserialize, Clone)]
pub(crate) enum MumpsRuntimeError {
    #[error("Undefined Index variable")]
    UndefinedIndexVariable,
    #[error("Not yet supported {}",.0)]
    #[allow(unused)]
    NotYetSupported(String),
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
    #[error("Expression syntax error")]
    ExpressionSyntax,
    #[error("No true condition in $SELECT")]
    NoTrueInSelect,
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

pub struct Job<'a> {
    workspace: &'a Workspace,
    /// Stack of values
    stack: stack::Stack,
    symbol_table: SymbolTable,
    /// Do Stack
    call_stack: Vec<DoFrame<'a>>,

    error: Option<MumpsRuntimeError>,
    //
    x: u16,
    y: u16,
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
    VarAsm,

    Binary,
    Unary,
    Value,

    LineAsm,
    EndCommand,
    NoOpCode,

    ForAsm,
    IfElse,

    Jump,

    SetCodes,
    WriteCodes,
    KillInstruction,
    QuitCodes,
    NewStackAsm,

    CallAsm,
    FunctionCodes,
    IntrinsicVar,

    IndirectVar,

    TriggerError,
    TEMP,

}

#[cfg_attr(test, mutants::skip)]
impl Display for StackAssembally {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        match self {
            StackAssembally::LineAsm(x) => write!(f, "{x}"),
            StackAssembally::Value(_) => write!(f, "Val"),
            StackAssembally::Binary(_) => write!(f, "OpB"),
            StackAssembally::Unary(_) => write!(f, "OpU"),
            StackAssembally::SetCodes(_) => write!(f, "Set"),
            StackAssembally::WriteCodes(_) => write!(f, "Write"),
            StackAssembally::ForAsm(x) => write!(f, "{x}"),
            StackAssembally::VarAsm(x) => write!(f, "{x}"),
            StackAssembally::CallAsm(x) => write!(f, "{x}"),
            StackAssembally::FunctionCodes(_) => write!(f, "FnIn"),
            StackAssembally::EndCommand(_) => write!(f, "*"),
            StackAssembally::NoOpCode(_) => write!(f, ""),
            StackAssembally::IfElse(_) => write!(f, "IfElse"),
            StackAssembally::KillInstruction(_) => write!(f, "Kill"),
            StackAssembally::QuitCodes(_) => write!(f, "Quit"),
            StackAssembally::Jump(_) => write!(f, "Jump"),
            StackAssembally::IntrinsicVar(_) => write!(f, "VarIn"),
            StackAssembally::NewStackAsm(_) => write!(f, "New"),
            StackAssembally::IndirectVar(_) => write!(f, "IndV"),
            StackAssembally::TriggerError(_) => write!(f, "error"),
            StackAssembally::TEMP(x) => f.write_str(&format!("UNKNOWN {}", x.0)),
        }?;
        Ok(())
    }
}
#[cfg_attr(test, mutants::skip)]
impl<'a> Display for Job<'a> {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        let current_stack = self
            .call_stack
            .last()
            .expect("Must be a call stack since we did not exit cleanly");
        let pc_location = current_stack.pc.last().unwrap().current_location();
        let var_name = |f: &mut Formatter<'_>, location| {
            if location == pc_location {
                write!(f, "----><-----")?
            }
            Ok(())
        };
        // Check if in a routine or indirect
        if current_stack.pc.len() == 1 {
            self.workspace
                .routine(&current_stack.routine)
                .unwrap()
                .write(f, var_name)
        } else {
            write_byte_code(f, &current_stack.pc.last().unwrap().source, var_name)
        }
    }
}

impl<'a> Job<'a> {
    pub fn new(routine: Ident, workspace: &'a Workspace) -> Self {
        let mut symbol_table = SymbolTable::default();
        symbol_table.push_new_frame();
        let mut job = Self {
            workspace,
            stack: stack::Stack::new(),
            symbol_table,
            error: None,
            call_stack: vec![],
            x: 0,
            y: 0,
        };
        push_do_frame(
            routine.clone(),
            &mut job.symbol_table,
            &mut job.call_stack,
            workspace.routine(&routine).unwrap().beginning_of_file(),
            vec![],
            DoSource::Do,
            &job.stack,
        )
        .expect("Can't error if no arguments were provided");
        job
    }

    pub fn run(&mut self, screen: &mut impl Write) -> anyhow::Result<()> {
        while {
            match self.run_inner(screen) {
                //Exit without error.
                Ok(()) => false,
                Err(RuntimeError::StackMachine(x)) => Err(x)?,
                Err(RuntimeError::Mumps(runtime_error)) => {
                    self.error = Some(runtime_error);
                    let current_do = self.call_stack.last_mut().unwrap();
                    current_do.for_stack = vec![];
                    self.stack.truncate(current_do.value_stack_initial_size);
                    use std::iter::{once, repeat_n};
                    let error_recovery: String =
                    // ```
                    // ls Quit:$Quit "" Quit  eol.
                    // ```
                    once(" ")
                        .chain(repeat_n(".", current_do.line_level as usize))
                            .chain(once("Quit:$Quit \"\" Quit\n"))
                            .collect();
                    let ast = frontend::parser::line_parser()
                        .parse(&error_recovery)
                        .unwrap();
                    let mut code = ByteCode::new();
                    ast.compile(&mut code, &0);
                    current_do.pc.push(ProgramCounter::new_indirect(code));

                    // Reenter after handling error.
                    true
                }
            }
        } {}
        Ok(())
    }

    fn run_inner(&mut self, screen: &mut impl Write) -> Result<(), RuntimeError> {
        Ok(while let Some(do_frame) = self.call_stack.last_mut() {
            if let Some(instruction) = do_frame.pc().next().cloned() {
                match instruction {
                    StackAssembally::WriteCodes(write_codes) => match write_codes {
                        WriteCodes::Bang => {
                            write!(screen, "\r\n").unwrap();
                            self.x = 0;
                            self.y += 1;
                        }
                        WriteCodes::Clear => {
                            //Erase display
                            write!(screen, "\x1b[2J").unwrap();
                            //Place cursor at 0,0
                            write!(screen, "\x1b[H").unwrap();
                            //TODO: Deal with the non TTY case
                        }
                        WriteCodes::Tab => {
                            let value = self.stack.pop_val()?;
                            let target_col: u16 = core::str::from_utf8(value.content())
                                .unwrap()
                                .parse()
                                .unwrap();
                            while self.x < target_col {
                                screen.write(b" ").unwrap();

                                self.x += 1;
                            }
                        }

                        WriteCodes::Expression => {
                            let value = self.stack.pop_val()?;
                            let data = value.content();
                            screen.write(data).unwrap();
                            self.x += data.len() as u16;
                        }
                    },
                    StackAssembally::Value(value) => {
                        self.stack.push_val(value.clone());
                    }
                    StackAssembally::Binary(op) => {
                        let second = self.stack.pop_val()?;
                        let first = self.stack.pop_val()?;
                        self.stack.push_val(op.apply(first, second));
                    }
                    StackAssembally::Unary(op) => {
                        let value = self.stack.pop_val()?;
                        self.stack.push_val(op.apply(value));
                    }
                    StackAssembally::LineAsm(line) => {
                        Self::line_asm(line, &mut self.call_stack, &mut self.symbol_table)?
                    }
                    StackAssembally::ForAsm(asm) => Self::for_asm(
                        asm,
                        &mut self.stack,
                        &mut do_frame.for_stack,
                        &mut do_frame.pc.last_mut().unwrap(),
                        &mut self.symbol_table,
                    )?,
                    StackAssembally::VarAsm(asm) => {
                        Self::var_asm(asm, &mut self.stack, &mut self.symbol_table)?
                    }
                    StackAssembally::EndCommand(_) | StackAssembally::NoOpCode(_) => {}
                    StackAssembally::CallAsm(asm) => Self::call_asm(
                        asm,
                        &mut self.call_stack,
                        &mut self.symbol_table,
                        &mut self.stack,
                        self.workspace,
                    )?,
                    StackAssembally::SetCodes(code) => match code {
                        SetCodes::Var => {
                            let var = self.stack.pop_var();
                            let val = self.stack.pop_val()?;
                            self.symbol_table.set(&var, &val).unwrap();
                        }
                    },
                    StackAssembally::TEMP { .. } => {
                        Err(anyhow!("Tried to run unknown stack command"))?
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
                                &mut do_frame.pc.last_mut().unwrap(),
                            )?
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

                    StackAssembally::QuitCodes(quit_codes) => {
                        Self::quit(quit_codes, &mut self.symbol_table, &mut self.call_stack)
                            .map_err(|x| MumpsRuntimeError::from(x))?;
                    }
                    StackAssembally::Jump(jump) => {
                        let should_jump = match jump.r#type {
                            JumpCodes::Conditional => !bool::from(self.stack.pop_val()?),
                            JumpCodes::Unconditional => true,
                        };
                        if should_jump {
                            do_frame.pc().jump_offset(jump.target)
                        }
                    }
                    StackAssembally::IntrinsicVar(var) => 
                    self.stack.push_val(
                    match var {
                        IntrinsicVar::Test => {
                            do_frame.test.into()
                        }
                        IntrinsicVar::Quit => {
                            do_frame.return_value_expected().into()
                        }
                        IntrinsicVar::StackVar => {
                            //NOTE: The first "do stack" was not actually created by a do (it is the
                            //REPL) the -1 accounts for that.
                            //This value can also be thought of as the index of the current stack.
                            let depth = self.call_stack.len() - 1;
                            depth.to_string().as_str().try_into().expect("Mumps string support larger numbers then max stack depth. (by a lot)")
                        }
                        IntrinsicVar::X => {
                            self.x.to_string().as_str().try_into().expect("Mumps string support larger numbers then max stack depth. (by a lot)")
                        },
                        IntrinsicVar::Y => {
                            self.y.to_string().as_str().try_into().expect("Mumps string support larger numbers then max stack depth. (by a lot)")
                        },
                        _ => Err(anyhow!("var not yet implemented:{var:?}"))?,
                    }),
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
                    StackAssembally::FunctionCodes(function) => {
                        Self::fn_intrinsic_asm(function, &mut self.stack, &mut self.symbol_table)?
                    }

                    StackAssembally::IndirectVar(_) => {
                        Self::indrect_asm(&mut self.stack, do_frame)?
                    }
                    StackAssembally::TriggerError(TriggerError(error)) => Err(error)?,
                }
            } else {
                //Pop the current program counter location.
                //Note could be multiple if indirection was used.
                do_frame.pc.pop();
                if do_frame.pc.is_empty() {
                    self.call_stack.pop();
                    self.symbol_table.pop_new_frame();
                }
            }
        })
    }

    /// Exit the current line.
    /// This handles the case where we are in a for loop.
    pub(crate) fn exit_line(
        for_stack: &mut Vec<ForFrame>,
        symbol_table: &mut SymbolTable,
        pc: &mut ProgramCounter<'_>,
    ) -> Result<(), RuntimeError> {
        if !for_stack.is_empty() {
            Self::check_condition_and_increment(for_stack, symbol_table, pc)
        } else {
            pc.advance_to_next_line();
            Ok(())
        }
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
        routine::Workspace,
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
        let source = Workspace(HashMap::from_iter(test_file.routine.iter().map(
            |(name, source)| {
                (
                    Ident::try_from(name.as_str()).unwrap(),
                    compile_routine(source),
                )
            },
        )));

        let mut terminal = vt100::Parser::default();
        //Make parser really large to prevent output from getting truncated.
        terminal.set_size(1000.try_into().unwrap(), 1000.try_into().unwrap());

        let mut job = Job::new(
            Ident::try_from(test_file.routine[0].0.as_str()).unwrap(),
            &source,
        );
        job.run(&mut terminal)
            .with_context(|| format!("\n{job}"))
            .unwrap();

        //Adding end marker so vt100 does not strip trailing new lines.

        assert_eq!(
            terminal.screen().contents(),
            //Content strips trailing newlines.
            //Grumble Grumble Grumble
            //They are technically making an unwanted change to the
            //emulators behavior.
            //Grumble Grumble Grumble
            //But it is not worth trying to extract the string without the trimming.
            //(I tried and wasted 2 hours)
            //May report it upstream and ask them to remove the unwanted deviation.
            //For now modifying expected value to match
            test_file.output.trim_end_matches("\n")
        );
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
