use ir::commands::r#for::{For, ForKind};
use serde::{Deserialize, Serialize};

use crate::{
    Compile,
    byte_code::{ByteCode, JumpOffset},
    expression::ExpressionContext,
    runtime::{EndCommand, NoOpCode, StackAssembally},
    variable::VarContext,
};
#[derive(Clone, Copy, Serialize, Deserialize, Debug)]
pub enum ForParameterType {
    Value,
    Unbounded,
    Bounded,
}
#[derive(Clone, Copy, Serialize, Deserialize, Debug)]
pub enum ForStart {
    ArgumentLess,
    // NOTE: Same as VarContext::For IMPORTANT
    Arguments,
}
#[derive(Clone, Copy, Serialize, Deserialize, Debug)]
pub struct ForEnd;

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct ForMetaData {
    pub loop_body: JumpOffset,
    pub r#break: JumpOffset,
    pub kind: ForStart,
}

impl Compile for For {
    type Context = ();
    /*
     * NOTE I have changed the format from the original C code's to make it easier to encode/decode
     */
    fn compile(&self, bite_code: &mut ByteCode, _: &()) {
        //Loop Body
        let mut loop_body_byte_code = ByteCode::new();
        self.commands.compile(&mut loop_body_byte_code, &());
        //Inserting an extra `EndCommand` command (probably not needed)
        loop_body_byte_code.push_asm(StackAssembally::EndCommand(EndCommand));
        //Insert end off loop logic
        loop_body_byte_code.push_asm(StackAssembally::ForEnd(ForEnd));

        // Arguments
        let mut args_byte_code = ByteCode::new();
        match &self.kind {
            ForKind::VarLoop {
                variable,
                arguments,
            } => {
                variable.compile(bite_code, &VarContext::Build);
                //-----
                for range in arguments {
                    range
                        .start
                        .compile(&mut args_byte_code, &ExpressionContext::Eval);

                    if let Some((inc, end)) = &range.increment_end {
                        inc.compile(&mut args_byte_code, &ExpressionContext::Eval);

                        if let Some(end) = end {
                            end.compile(&mut args_byte_code, &ExpressionContext::Eval);
                        }
                    }

                    args_byte_code.push_asm(StackAssembally::ForParameterType(
                        match range.increment_end {
                            None => ForParameterType::Value,
                            Some((_, None)) => ForParameterType::Unbounded,
                            Some((_, Some(_))) => ForParameterType::Bounded,
                        },
                    ));
                }
            }
            ForKind::Infinite => {}
        }
        bite_code.push_asm(StackAssembally::ForMetaData(ForMetaData {
            loop_body: JumpOffset(args_byte_code.len() as i16),
            r#break: JumpOffset(args_byte_code.len() as i16 + loop_body_byte_code.len() as i16),
            kind: match self.kind {
                ForKind::Infinite => ForStart::ArgumentLess,
                ForKind::VarLoop { .. } => ForStart::Arguments,
            },
        }));
        bite_code.append(args_byte_code);
        bite_code.append(loop_body_byte_code);

        bite_code.push_asm(StackAssembally::NoOpCode(NoOpCode));
    }
}
