#![allow(private_interfaces)]
mod compile;
mod runtime;
use std::fmt::Display;

pub use runtime::ForFrame;
use serde::{Deserialize, Serialize};

use crate::byte_code::JumpOffset;

macro_rules! ForAsm{
    (
        $($instruction:ident,)*
) => {

#[derive(Debug,serde::Deserialize, serde::Serialize,Clone)]
/// A single stack machine instruction
pub enum ForAsm{
    $($instruction($instruction),)*
}
    $(
    impl From<$instruction> for ForAsm{
        fn from(value: $instruction) -> Self {
            Self::$instruction(value)
        }
        }
    )*
    $(
    impl From<&$instruction> for ForAsm{
        fn from(value: &$instruction) -> Self {
            Self::$instruction(value.clone())
        }
        }
    )*
}}

#[derive(Debug, Serialize, Deserialize, Clone)]
struct MetaData {
    loop_body: JumpOffset,
    r#break: JumpOffset,
    kind: Kind,
}

#[derive(Clone, Copy, Serialize, Deserialize, Debug)]
enum Kind {
    ArgumentLess,
    Arguments,
}

#[derive(Clone, Copy, Serialize, Deserialize, Debug)]
enum Arg {
    Value,
    Unbounded,
    Bounded,
}

#[derive(Clone, Copy, Serialize, Deserialize, Debug)]
struct End;

ForAsm!(MetaData, Arg, End,);

#[cfg_attr(test, mutants::skip)]
impl Display for ForAsm {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ForAsm::MetaData(_) => write!(f, "For("),
            ForAsm::Arg(_) => write!(f, "ForKind"),
            ForAsm::End(_) => write!(f, ")For"),
        }
    }
}
