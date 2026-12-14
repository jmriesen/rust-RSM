use crate::{
    Compile, byte_code::ByteCode, extrinsic_function::ExtrinsicFunctionContext,
    runtime::StackAssembally,
};
use ir::commands::r#do::Do;
use serde::{Deserialize, Serialize};
#[derive(Clone, Copy, Serialize, Deserialize, Debug)]
pub struct DoArgLess;
impl Compile for Do {
    type Context = ();
    fn compile(&self, bite_code: &mut ByteCode, _: &()) {
        match self {
            Do::ArgumentLess => bite_code.push_asm(StackAssembally::DoArgLess(DoArgLess)),
            Do::FunctionCall(x) => x.compile(bite_code, &ExtrinsicFunctionContext::Do),
        }
    }
}
