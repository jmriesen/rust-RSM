use crate::{Compile, byte_code::ByteCode, macros::OpCodesForeign, variable::VarContext};
use ir::commands::{New, NewKind};
use serde::{Deserialize, Serialize};

OpCodesForeign!(NewKind{
    Inclusive => 164,
    Exclusive => 165,
});

impl Compile for New {
    type Context = ();
    fn compile(&self, byte_code: &mut ByteCode, _: &()) {
        self.vars.compile(byte_code, &VarContext::Build);
        byte_code.push_asm(crate::runtime::StackAssembally::NewStackAsm(NewStackAsm {
            kind: self.kind.clone(),
            number_of_variables: self.vars.len() as u8,
        }));
    }
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct NewStackAsm {
    pub kind: NewKind,
    pub number_of_variables: u8,
}
