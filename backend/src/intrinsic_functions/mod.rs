use ir::intrinsic_functions::Function;
use serde::{Deserialize, Serialize};

use crate::runtime::MumpsRuntimeError;

#[derive(Debug, Serialize, Deserialize, Clone)]
#[allow(dead_code)]
/// Placeholder instruction.
/// Used to hold instructions that have not yet been implemented
pub struct TriggerError(pub(crate) MumpsRuntimeError);

#[derive(Serialize, Deserialize, Clone, Copy, Debug)]
pub enum Kind1Optional {
    Default,
    One,
}
fn kind1<const N: usize>(function: &Function<N, 1>) -> Kind1Optional {
    match function.optional.iter().filter(|x| x.is_some()).count() {
        0 => Kind1Optional::Default,
        1 => Kind1Optional::One,
        _ => unreachable!(),
    }
}

#[derive(Serialize, Deserialize, Clone, Copy, Debug)]
pub enum FunctionCodes {
    Char(u8),
    View,
    Ascii,
    Extract,
    Find,
    Fnumber,
    Justify,
    Length,
    Piece,
    Random,
    Reverse,
    Stack,
    Text,
    Translate,
    //Var functions
    QLength,
    QSubscript,
    Data,
    Get,
    Increment,
    Name,
    Order(Kind1Optional),
    Query(Kind1Optional),
}
mod compile;
mod runtime;

#[cfg(test)]
mod test {
    use ir::{Expression, IntrinsicFunction, expression::StringLiteral};

    use crate::{Compile, byte_code};

    fn exps() -> std::iter::Repeat<Expression> {
        let exps = std::iter::repeat(Expression::String(ir::Spanned {
            inner: StringLiteral("0".parse().unwrap()),
            span: (0..0).into(),
        }));
        exps
    }
    #[test]
    #[should_panic]
    fn max_number_of_args_pluse_1() {
        IntrinsicFunction::Char {
            args: exps().take(255).collect(),
        }
        .compile(&mut byte_code::ByteCode::new(), &());
    }

    #[test]
    fn max_number_of_args() {
        IntrinsicFunction::Char {
            args: exps().take(254).collect(),
        }
        .compile(&mut byte_code::ByteCode::new(), &());
    }
}
