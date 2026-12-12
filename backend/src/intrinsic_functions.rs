use crate::{
    Compile,
    byte_code::{ByteCode, EncoderExt, JumpOffset},
    conditional_jumps::{Jump, JumpCodes},
    expression::ExpressionContext,
    macros,
    runtime::{LegacyEncoding, StackAssembally, TEMP},
    variable::VarContext,
};
use ir::{
    Expression, IntrinsicFunction,
    expression::NumberLiteral,
    intrinsic_functions::{Function, SelectTerm, VarFunction},
};
use serde::{Deserialize, Serialize};
use value::Value;

macros::OpCodes!(
FunctionCodes {
    Char = 102,
    View = 135,
    Ascii = 100,
    Extract = 104,
    Find = 107,
    Fnumber = 109,
    Justify = 113,
    Length = 115,
    Piece = 121,
    Random = 128,
    Reverse = 129,
    Stack = 130,
    Text = 132,
    Translate = 133,
    //Var functions
    QLength = 124,
    QSubscript = 125,
    Data = 103,
    Get = 111,
    Increment = 98,
    Name = 117,
    Order = 119,
    Query = 126,
}
);

#[derive(Debug, Serialize, Deserialize)]
pub struct FunctionAsm {
    pub code: FunctionCodes,
    pub num_optional_args: u8,
}

impl LegacyEncoding for FunctionAsm {
    fn decode(decoder: &mut crate::runtime::program_counter::AssemblyDecoder<'_>) -> Option<Self> {
        Some(Self {
            code: LegacyEncoding::decode(decoder)?,
            num_optional_args: decoder.consume_n::<1>()[0],
        })
    }

    fn encode(&self, decoder: &mut crate::byte_code::ByteCode) {
        self.code.encode(decoder);
        decoder.push_raw(self.num_optional_args)
    }
}

impl<const REQUIRED: usize, const OPTIONAL: usize> Compile for Function<REQUIRED, OPTIONAL> {
    type Context = FunctionCodes;
    fn compile(&self, comp: &mut ByteCode, kind: &FunctionCodes) {
        let required_args = self.required.iter();
        let optional_args = self.optional.iter().filter_map(|x| x.as_ref());
        for arg in required_args.chain(optional_args.clone()) {
            arg.compile(comp, &ExpressionContext::Eval);
        }
        comp.push_asm(StackAssembally::FunctionAsm(FunctionAsm {
            code: *kind,
            num_optional_args: optional_args.count() as u8,
        }));
    }
}

impl<const REQUIRED: usize, const OPTIONAL: usize> Compile for VarFunction<REQUIRED, OPTIONAL> {
    type Context = (VarContext, FunctionCodes);
    fn compile(&self, comp: &mut ByteCode, (context, fn_code_base): &Self::Context) {
        self.variable.compile(comp, context);
        self.function.compile(comp, fn_code_base);
    }
}
const ERROR_CODE_OP: u8 = 2;
const NO_TRUE_CONDITION_IN_SELECT: i16 = 4_i16;

impl Compile for IntrinsicFunction {
    type Context = ();
    fn compile(&self, comp: &mut ByteCode, _: &()) {
        match self {
            IntrinsicFunction::Select { terms } => {
                //NOTE: We work from back to front since we need to know the size of the blocks we
                //are skipping over.
                //
                // So we start with the no mach found error condition then move on to the Nth term
                // then (N-1)th, (N-2)th ext.
                //

                // Error could not find case.
                let mut tail = ByteCode::new();
                tail.push_asm(StackAssembally::TEMP(TEMP(ERROR_CODE_OP)));
                let errm4 = (-(NO_TRUE_CONDITION_IN_SELECT)).to_le_bytes();

                for i in errm4 {
                    tail.push_asm(StackAssembally::TEMP(TEMP(i)));
                }
                // Nth -> (N-1)th, (N-2)th, ext
                for SelectTerm { condition, value } in terms.iter().rev() {
                    let mut body = ByteCode::new();
                    value.compile(&mut body, &ExpressionContext::Eval);
                    body.push_asm(StackAssembally::Jump(Jump {
                        r#type: JumpCodes::Unconditional,
                        target: JumpOffset(tail.len() as i16),
                    }));

                    let mut term = ByteCode::new();
                    condition.compile(&mut term, &ExpressionContext::Eval);
                    term.push_asm(StackAssembally::Jump(Jump {
                        r#type: JumpCodes::Conditional,
                        target: JumpOffset(body.len() as i16),
                    }));
                    term.append(body);
                    term.append(tail);
                    tail = term;
                }
                comp.append(tail);
            }
            IntrinsicFunction::Char { args } => {
                if args.len() > 254 {
                    panic!("Char has too many args");
                } else {
                    for arg in args {
                        arg.compile(comp, &ExpressionContext::Eval);
                    }
                    comp.push_asm(StackAssembally::TEMP(TEMP(FunctionCodes::Char as u8)));
                    comp.push_asm(StackAssembally::TEMP(TEMP(args.len() as u8)));
                }
            }
            IntrinsicFunction::View(function) => function.compile(comp, &(FunctionCodes::View)),
            IntrinsicFunction::Ascii(function) => function.compile(comp, &(FunctionCodes::Ascii)),
            IntrinsicFunction::Extract(function) => {
                function.compile(comp, &(FunctionCodes::Extract))
            }
            IntrinsicFunction::Find(function) => function.compile(comp, &(FunctionCodes::Find)),
            IntrinsicFunction::Fnumber(function) => {
                function.compile(comp, &(FunctionCodes::Fnumber))
            }
            IntrinsicFunction::Justify(function) => {
                function.compile(comp, &(FunctionCodes::Justify))
            }
            IntrinsicFunction::Length(function) => function.compile(comp, &(FunctionCodes::Length)),
            IntrinsicFunction::Piece(function) => function.compile(comp, &(FunctionCodes::Piece)),
            IntrinsicFunction::Random(function) => function.compile(comp, &(FunctionCodes::Random)),
            IntrinsicFunction::Reverse(function) => {
                function.compile(comp, &(FunctionCodes::Reverse))
            }
            IntrinsicFunction::Stack(function) => function.compile(comp, &(FunctionCodes::Stack)),
            IntrinsicFunction::Text(function) => function.compile(comp, &(FunctionCodes::Text)),
            IntrinsicFunction::Translate(function) => {
                function.compile(comp, &(FunctionCodes::Translate))
            }
            IntrinsicFunction::QLength(function) => {
                function.compile(comp, &(VarContext::Eval, FunctionCodes::QLength))
            }
            IntrinsicFunction::QSubscript(function) => {
                function.compile(comp, &(VarContext::Eval, FunctionCodes::QSubscript))
            }
            IntrinsicFunction::Data(function) => {
                function.compile(comp, &(VarContext::Build, FunctionCodes::Data))
            }
            IntrinsicFunction::Get(function) => {
                function.compile(comp, &(VarContext::Build, FunctionCodes::Get))
            }
            IntrinsicFunction::Increment(function) => {
                function.compile(comp, &(VarContext::Build, FunctionCodes::Increment))
            }
            IntrinsicFunction::Name(function) => {
                function.compile(comp, &(VarContext::BuildNullable, FunctionCodes::Name))
            }
            IntrinsicFunction::Order(function) => {
                function.compile(comp, &(VarContext::BuildNullable, FunctionCodes::Order))
            }
            IntrinsicFunction::Query(function) => {
                function.compile(comp, &(VarContext::BuildNullable, FunctionCodes::Query))
            }
            IntrinsicFunction::Next(function) => {
                //Next is just an Order with a hard coded argument
                use std::str::FromStr;
                let two = Expression::Number(ir::Spanned {
                    inner: NumberLiteral(Value::from_str("2").unwrap().into()),
                    span: (0..0).into(),
                });
                IntrinsicFunction::Order(VarFunction {
                    variable: function.variable.clone(),
                    function: Function {
                        required: [],
                        optional: [Some(two); 1],
                    },
                })
                .compile(comp, &());
            }
        }
    }
}

#[cfg(test)]
mod test {
    use ir::{Expression, expression::StringLiteral};

    use crate::{Compile, byte_code};

    use super::IntrinsicFunction;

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
