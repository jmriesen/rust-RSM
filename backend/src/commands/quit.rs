use ir::commands::Quit;
use serde::{Deserialize, Serialize};

use crate::{
    Compile, byte_code::ByteCode, expression::ExpressionContext, runtime::StackAssembally,
};
#[derive(Clone, Copy, Serialize, Deserialize, Debug, PartialEq, Eq)]
pub enum QuitCodes {
    WithoutArg,
    WithArg,
}
impl Compile for Quit {
    type Context = ();
    fn compile(&self, byte_code: &mut ByteCode, _: &()) {
        match &self.0 {
            Some(arg) => {
                arg.compile(byte_code, &ExpressionContext::Eval);
                byte_code.push_asm(StackAssembally::QuitCodes(QuitCodes::WithArg));
            }
            None => byte_code.push_asm(StackAssembally::QuitCodes(QuitCodes::WithoutArg)),
        }
    }
}
