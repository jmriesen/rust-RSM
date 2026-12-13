use ir::commands::kill::{Kill, KillType};
use serde::{Deserialize, Serialize};

use crate::{Compile, macros::OpCodesForeign, variable::VarContext};

OpCodesForeign! {
    KillType{
        Inclusive => 166,
        Exclusive => 167,
    }
}

impl Compile for Kill {
    type Context = ();

    fn compile(&self, bite_code: &mut crate::ByteCode, _context: &Self::Context) {
        self.variables.compile(bite_code, &VarContext::Build);
        bite_code.push_asm(crate::runtime::StackAssembally::KillInstruction(
            KillInstruction {
                r#type: self.r#type,
                number_of_variables: self.variables.len() as u8,
            },
        ));
    }
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct KillInstruction {
    pub r#type: KillType,
    pub number_of_variables: u8,
}
