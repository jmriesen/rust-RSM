use crate::{Compile, runtime::StackAssembally};
use ir::commands::set::Set;
use serde::{Deserialize, Serialize};

use crate::{byte_code::ByteCode, expression::ExpressionContext, variable::VarContext};
#[derive(Clone, Copy, Serialize, Deserialize, Debug)]
pub enum SetCodes {
    Var,
    //EXTRACT = 42,
    //PIECE = 43 ,
}

impl Compile for Set {
    type Context = ();
    fn compile(&self, comp: &mut ByteCode, _: &()) {
        self.value.compile(comp, &ExpressionContext::Eval);
        self.variable.compile(comp, &VarContext::Build);
        comp.push_asm(StackAssembally::SetCodes(SetCodes::Var));
    }
}
