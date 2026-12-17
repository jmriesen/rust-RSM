use crate::runtime::{StackAssembally, program_counter::ProgramCounter};
use serde::{Deserialize, Serialize};
use std::{
    fmt::{Debug, Formatter},
    ops::{Add, AddAssign},
};

pub struct ByteCode(pub(crate) Vec<StackAssembally>);

#[cfg_attr(test, mutants::skip)]
impl Debug for ByteCode {
    #[cfg_attr(test, mutants::skip)]
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        f.debug_tuple("BiteCode")
            .field(&ProgramCounter::new(self))
            .finish()
    }
}

#[derive(Debug, PartialEq, Eq, PartialOrd, Ord, Clone, Copy, Serialize, Deserialize, Hash)]
pub struct Location(pub usize);
#[derive(Debug, PartialEq, Eq, PartialOrd, Ord, Clone, Copy, Serialize, Deserialize)]
pub struct JumpOffset(pub i16);

impl Add<JumpOffset> for Location {
    type Output = Location;
    fn add(self, rhs: JumpOffset) -> Self::Output {
        Location(
            usize::try_from(
                isize::try_from(self.0).expect("jump pointer overflow issue.") + isize::from(rhs.0),
            )
            .expect("jump pointer overflow issue."),
        )
    }
}

impl AddAssign<JumpOffset> for Location {
    fn add_assign(&mut self, rhs: JumpOffset) {
        *self = *self + rhs;
    }
}

impl Default for ByteCode {
    fn default() -> Self {
        Self::new()
    }
}

impl ByteCode {
    pub fn new() -> Self {
        Self(Vec::new())
    }

    pub fn current_location(&self) -> Location {
        Location(self.0.len())
    }

    pub fn push_asm(&mut self, asm: impl Into<StackAssembally>) {
        self.0.push(asm.into());
    }

    pub fn len(&self) -> usize {
        self.0.len()
    }
    pub fn append(&mut self, other: ByteCode) {
        self.0.extend(other.0);
    }
    #[cfg_attr(test, mutants::skip)]
    pub(crate) fn write(
        &self,
        f: &mut Formatter<'_>,
        extra: impl FnMut(&mut Formatter<'_>, Location) -> std::fmt::Result,
    ) -> std::fmt::Result {
        write_byte_code(f, &self.0, extra)
    }
}
#[cfg_attr(test, mutants::skip)]
pub(crate) fn write_byte_code(
    f: &mut Formatter<'_>,
    byte_code: &[StackAssembally],
    mut extra: impl FnMut(&mut Formatter<'_>, Location) -> std::fmt::Result,
) -> std::fmt::Result {
    for (index, instruction) in byte_code
        .iter()
        .enumerate()
        .map(|(index, ins)| (Location(index), ins))
    {
        extra(f, index)?;
        write!(f, "{instruction} ")?
    }
    Ok(())
}
