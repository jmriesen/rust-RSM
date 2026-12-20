use serde::{Deserialize, Serialize};
use std::fmt::{Display, Formatter};

mod compile;
mod runtime;

#[derive(Clone, Copy, Serialize, Deserialize, Debug)]
pub enum LineAsm {
    End,
    Start(Start),
}

#[derive(Debug, Deserialize, Serialize, Clone, Copy)]
pub struct Start {
    pub line_numb: u16,
    pub level: u16,
}

#[cfg_attr(test, mutants::skip)]
impl Display for LineAsm {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Start(Start { line_numb, level }) => {
                write!(f, "\t{line_numb:>2}:{level}")
            }
            Self::End => write!(f, "\n"),
        }
    }
}
