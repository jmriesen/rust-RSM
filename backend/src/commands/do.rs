use crate::{
    Compile,
    byte_code::ByteCode,
    r#do::{CallAsm, ExtrinsicFunctionContext},
};
use ir::commands::r#do::Do;
impl Compile for Do {
    type Context = ();
    fn compile(&self, bite_code: &mut ByteCode, _: &()) {
        match self {
            Do::ArgumentLess => bite_code.push_asm(CallAsm::DoArgLess),
            Do::FunctionCall(x) => x.compile(bite_code, &ExtrinsicFunctionContext::Do),
        }
    }
}
