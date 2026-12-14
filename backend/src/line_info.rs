use ir::Line;
use serde::{Deserialize, Serialize};

use crate::{ByteCode, Compile, runtime::StackAssembally};

#[derive(Clone, Copy, Serialize, Deserialize, Debug)]
pub struct EndLine;

impl Compile for Line {
    type Context = u16;

    fn compile(&self, bite_code: &mut ByteCode, line_numb: &Self::Context) {
        bite_code.push_asm(StackAssembally::StartLine(StartLine {
            line_numb: *line_numb,
            level: self.level,
        }));
        //NOTE: I have decided to change the bite code layout compared to the original C code.
        //In the ordinal C the line level/check is part of the stack machine instructions.
        //In this version it will be unconditional included as part of the line encoding.
        self.commands.compile(bite_code, &());
        bite_code.push_asm(StackAssembally::EndLine(EndLine));
    }
}

#[derive(Debug, Deserialize, Serialize, Clone)]
pub struct StartLine {
    pub line_numb: u16,
    pub level: u16,
}
