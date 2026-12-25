use crate::{ByteCode, Compile};
use ir::Line;

use super::{LineAsm, Start};

impl Compile for Line {
    type Context = u16;

    fn compile(&self, bite_code: &mut ByteCode, line_numb: &Self::Context) {
        bite_code.push_asm(LineAsm::Start(Start {
            line_numb: *line_numb,
            level: self.level,
        }));
        self.commands.compile(bite_code, &());
        bite_code.push_asm(LineAsm::End);
    }
}
