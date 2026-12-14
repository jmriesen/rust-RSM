use crate::{
    Compile,
    byte_code::{ByteCode, JumpOffset},
    conditional_jumps::{Jump, JumpCodes},
    expression::ExpressionContext,
    runtime::{StackAssembally, TEMP},
    variable::VarContext,
};
use ir::{
    Expression, IntrinsicFunction,
    expression::NumberLiteral,
    intrinsic_functions::{Function, SelectTerm, VarFunction},
};
use serde::{Deserialize, Serialize};
use value::Value;

#[derive(Serialize, Deserialize, Clone, Copy, Debug)]
pub enum Kind1Optional {
    Default,
    One,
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
    Query,
}

impl<const REQUIRED: usize, const OPTIONAL: usize> Compile for Function<REQUIRED, OPTIONAL> {
    type Context = FunctionCodes;
    fn compile(&self, comp: &mut ByteCode, kind: &FunctionCodes) {
        let required_args = self.required.iter();
        let optional_args = self.optional.iter().filter_map(|x| x.as_ref());
        dbg!(&required_args);
        dbg!(&optional_args);
        for arg in required_args.chain(optional_args.clone()) {
            dbg!(arg);
            arg.compile(comp, &ExpressionContext::Eval);
        }
        dbg!(&comp);
        comp.push_asm(kind);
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
                    comp.push_asm(FunctionCodes::Char(
                        args.len()
                            .try_into()
                            .expect("max arguments should be <u8::max"),
                    ));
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
            IntrinsicFunction::Order(function) => function.compile(
                comp,
                &(
                    VarContext::BuildNullable,
                    FunctionCodes::Order(
                        match function
                            .function
                            .optional
                            .iter()
                            .filter(|x| x.is_some())
                            .count()
                        {
                            0 => Kind1Optional::Default,
                            1 => Kind1Optional::One,
                            _ => unreachable!(),
                        },
                    ),
                ),
            ),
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
