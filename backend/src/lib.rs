pub use byte_code::ByteCode;
use ir::Spanned;

pub mod byte_code;
pub mod commands;
mod conditional_jumps;
pub mod expression;
pub mod extrinsic_function;
pub mod intrinsic_functions;
mod line_info;
pub mod operators;
mod routine;
pub use routine::compile_routine;
pub mod indirect;
pub mod runtime;
pub mod value;
pub mod variable;

/// Transforms the given Type into stack assembly and appends it to the given ByteCode
trait Compile {
    type Context;
    fn compile(&self, byte_code: &mut ByteCode, context: &Self::Context);
}

impl<T, C> Compile for Vec<T>
where
    T: Compile,
    T: Compile<Context = C>,
{
    type Context = C;
    fn compile(&self, bite_code: &mut ByteCode, context: &Self::Context) {
        for term in self {
            term.compile(bite_code, context)
        }
    }
}

impl<T, C> Compile for Option<T>
where
    T: Compile,
    T: Compile<Context = C>,
{
    type Context = C;
    fn compile(&self, bite_code: &mut ByteCode, context: &Self::Context) {
        if let Some(inner) = self {
            inner.compile(bite_code, context)
        }
    }
}
impl<T, C> Compile for Spanned<T>
where
    T: Compile,
    T: Compile<Context = C>,
{
    type Context = C;
    fn compile(&self, bite_code: &mut ByteCode, context: &Self::Context) {
        self.inner.compile(bite_code, context)
    }
}

use crate::runtime::StackAssembally;
