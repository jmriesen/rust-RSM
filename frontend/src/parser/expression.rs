use std::{array::from_fn, str::FromStr};

use chumsky::{prelude::*, text::digits};
use ir::{
    Expression::{self},
    ExternalCalls, IntrinsicFunction, IntrinsicVar, Spanned,
    expression::{NumberLiteral, StringLiteral},
    intrinsic_functions::{Function, SelectTerm, VarArg, VarFunction},
    operators::{Binary, Unary},
};
use value::{Number, Value};

use crate::ParsingError;

use super::{args_list, parse_extrinsic_function, peek, variable, variable::identifier};

use super::Extra;
fn str_literal<'src>() -> impl Parser<'src, &'src str, Spanned<StringLiteral>, Extra<'src>> {
    choice((
        none_of("\"").ignored(),
        just("\"").then(just("\"")).ignored(),
    ))
    .repeated()
    .collect::<Vec<_>>()
    .delimited_by(just('"'), just('"'))
    .to_slice()
    .map(|x: &str| {
        let striped = x
            .strip_prefix('\"')
            .unwrap()
            .strip_suffix('\"')
            .unwrap()
            .to_owned()
            .replace("\"\"", "\"");
        StringLiteral(Value::from_str(&striped).unwrap())
    })
    .spanned()
    .map(Spanned::from)
    .labelled("String Literal")
    .as_terminal()
}

fn number<'src>() -> impl Parser<'src, &'src str, Spanned<NumberLiteral>, Extra<'src>> {
    choice((
        digits(10)
            .then(just(".").then(digits(10)).or_not())
            .to_slice(),
        just(".").then(digits(10)).to_slice(),
    ))
    .map(|x: &str| NumberLiteral(Number::from_str(x).unwrap()))
    .spanned()
    .map(Spanned::from)
    .labelled("String Literal")
    .as_terminal()
}

fn op_u_code<'src>() -> impl Parser<'src, &'src str, Unary, Extra<'src>> {
    choice((
        //
        just("+").to(Unary::Plus),
        just("-").to(Unary::Minus),
        just("'").to(Unary::Not),
    ))
}
fn op_b_code<'src>() -> impl Parser<'src, &'src str, Binary, Extra<'src>> {
    choice((
        //
        just("+").to(Binary::Add),
        just("-").to(Binary::Sub),
        just("=").to(Binary::Equal),
        just("\\").to(Binary::IntDivide),
        just("_").to(Binary::Concatenate),
        // Indirect pattern matching is handle just like any other binary expression.
        //
        // Note We do want to consume the indirect marker as what follows is just the expression to
        // evaluate.
        //NOTE: literal patterns are handled differently
        // Indirect patterns are handle like any other binary expression (after we remove the
        // indirect marker.
        pattern_match_op_code().then_ignore(just("@")),
    ))
}

fn pattern_match_op_code<'src>() -> impl Parser<'src, &'src str, Binary, Extra<'src>> {
    choice((
        //
        just("?").to(Binary::Pattern),
        just("'?").to(Binary::NotPattern),
    ))
}

pub fn pattern<'src>() -> impl Parser<'src, &'src str, &'src str, Extra<'src>> {
    let repetition = choice((
        // between
        text::int(10).then(just(".")).then(text::int(10)).ignored(),
        // at most
        just(".").then(text::int(10)).ignored(),
        // at least
        text::int(10).then(just(".")).ignored(),
        // exact number
        text::int(10).ignored(),
        // any number
        just(".").ignored(),
    ));
    let codes = one_of("ACELNPUA").ignored();

    recursive(|pat| {
        let atom = choice((
            //normal
            codes.ignored(),
            str_literal().ignored(),
            pat
                //Or-ing
                .separated_by(just(","))
                //Note Not using `args_list` parser due to the at_least call
                .at_least(1)
                //Grouping
                .delimited_by(just('('), just(')')),
        ));
        let atom = atom.boxed();
        repetition.then(atom).repeated().at_least(1).to_slice()
    })
}

pub fn expression<'src>() -> impl Parser<'src, &'src str, Expression, Extra<'src>> {
    recursive(|expr| {
        let expr = expr.boxed();
        let atom = choice((
            //Note: must either terminate or move the cursor before a recursive call.
            //To do otherwise will result in infinite recursion.
            external_calls(expr.clone()),
            expr.clone().delimited_by(just("("), just(")")),
            variable(expr.clone()).map(Expression::Variable),
            just("@")
                .ignore_then(expr.clone())
                .map(|x| Expression::InderectExpression(Box::new(x))),
            str_literal().map(Expression::String),
            number().map(Expression::Number),
            intrinsic_fn(expr.clone()).map(|x| Expression::IntrinsicFunction(Box::new(x))),
            just("$$")
                .ignore_then(parse_extrinsic_function(expr.clone()))
                .map(Expression::ExtrinsicFunction),
            intrinsic_var().map(Expression::IntrinsicVar),
        ))
        .labelled("expression atom")
        .as_terminal()
        .boxed();

        let unary = op_u_code()
            .repeated()
            //NOTE: Use of atom hear instead of expression is important.
            //if we used expression parsing order could be messed up.
            //-a+b should be (-1)+(b)
            //If I used expression here I would get -(a+b)
            .foldr(atom.clone(), |op_code, expression| {
                Expression::UnaryExpression {
                    op_code,
                    expresstion: Box::new(expression),
                }
            })
            .boxed();
        // Handle operator cases.
        // Note: To prevent infinite recursion operators are applied to atoms not expressions.
        // If the first thing we do to parse a binary expression is try and parse another (binary)
        // expression we are in for infinite recursion.
        // `atom` is guarantied to move the cursor before trying to recurs.
        //
        //NOTE: This also handles the atom case (no trailing operator + atom) since the first
        //argument to fold matches on zero repetitions

        unary
            .clone()
            .foldl(
                choice((
                    // First check for edge case of pattern matching
                    pattern_match_op_code()
                        // If indirect use standard parsing.
                        .then_ignore(peek(just("@")).not())
                        .then(
                            //If not indirect use pattern syntax pattern
                            pattern()
                                .map(|x| StringLiteral(Value::from_str(x).unwrap()))
                                .spanned()
                                .map(Spanned::from)
                                .map(Expression::String),
                        ),
                    op_b_code().then(unary.clone()),
                ))
                .repeated(),
                |lhs, (op, rhs)| Expression::BinaryExpression {
                    left: Box::new(lhs),
                    op_code: op,
                    right: Box::new(rhs),
                },
            )
            .boxed()
    })
    .labelled("expression")
}

pub fn intrinsic_var<'src>() -> impl Parser<'src, &'src str, IntrinsicVar, Extra<'src>> {
    just("$").ignore_then(identifier().filter_map(|x| {
        //
        match x.to_lowercase().as_str() {
            "sy" | "system" => Some(IntrinsicVar::System),
            "ec" | "ecode" => Some(IntrinsicVar::Ecode),
            "st" | "stack" => Some(IntrinsicVar::StackVar),
            "es" | "estack" => Some(IntrinsicVar::Estack),
            "et" | "etrap" => Some(IntrinsicVar::Etrap),
            "t" | "test" => Some(IntrinsicVar::Test),
            "d" | "device" => Some(IntrinsicVar::Device),
            "h" | "horolog" => Some(IntrinsicVar::Horolog),
            "i" | "io" => Some(IntrinsicVar::Io),
            "j" | "job" => Some(IntrinsicVar::Job),
            "k" | "key" => Some(IntrinsicVar::Key),
            "p" | "principal" => Some(IntrinsicVar::Principal),
            "q" | "quit" => Some(IntrinsicVar::Quit),
            "r" | "reference" => Some(IntrinsicVar::Reference),
            "s" | "storage" => Some(IntrinsicVar::Storage),
            "x" => Some(IntrinsicVar::X),
            "y" => Some(IntrinsicVar::Y),
            _ => None,
        }
    }))
}

pub fn external_calls<'src>(
    exp: impl Parser<'src, &'src str, Expression, Extra<'src>>,
) -> impl Parser<'src, &'src str, Expression, Extra<'src>> {
    just("$&")
        .ignore_then(
            identifier().filter_map(|x| match x.to_uppercase().as_str() {
                "%DIRECTORY" => Some(ExternalCalls::Directory),
                "%HOST" => Some(ExternalCalls::Host),
                "%FILE" => Some(ExternalCalls::File),
                "%ERRMSG" => Some(ExternalCalls::ErrMsg),
                "%OPCOM" => Some(ExternalCalls::OpCom),
                "%SIGNAL" => Some(ExternalCalls::Signal),
                "%SPAWN" => Some(ExternalCalls::Spawn),
                "%VERSION" => Some(ExternalCalls::Version),
                "%ZWRITE" => Some(ExternalCalls::Zwrite),
                "E" => Some(ExternalCalls::E),
                "PASCHK" => Some(ExternalCalls::Paschk),
                "V" => Some(ExternalCalls::V),
                "X" => Some(ExternalCalls::XCallX),
                "XRSM" => Some(ExternalCalls::Xrsm),
                "%SETENV" => Some(ExternalCalls::SetEnv),
                "%GETENV" => Some(ExternalCalls::GetEnv),
                "%ROUCHK" => Some(ExternalCalls::RouChk),
                "%FORK" => Some(ExternalCalls::Fork),
                "%IC" => Some(ExternalCalls::IC),
                "%WAIT" => Some(ExternalCalls::Wait),
                "DEBUG" => Some(ExternalCalls::Debug),
                "%COMPRESS" => Some(ExternalCalls::Compress),
                _ => None,
            }),
        )
        .then(args_list(exp))
        .map(|(op_code, args)| Expression::ExternalCalls { args, op_code })
}

struct Output<T> {
    value: T,
    err: Option<crate::ParsingError>,
}
impl<T> Output<T> {
    fn map<U>(self, map: impl FnOnce(T) -> U) -> Output<U> {
        Output {
            value: map(self.value),
            err: self.err,
        }
    }
}
impl<T> Output<Output<T>> {
    fn flatten(self) -> Output<T> {
        Output {
            value: self.value.value,
            err: self.err,
        }
    }
}

pub fn intrinsic_fn<'src>(
    exp: impl Parser<'src, &'src str, Expression, Extra<'src>> + Clone,
) -> impl Parser<'src, &'src str, IntrinsicFunction, Extra<'src>> {
    choice((intrinsic_fn_normal(exp.clone()), select(exp))).validate(|output, extra, emiter| {
        if let Some(msg) = output.err {
            emiter.emit(Rich::custom(extra.span(), msg));
        }
        output.value
    })
}

fn intrinsic_fn_normal<'src>(
    exp: impl Parser<'src, &'src str, Expression, Extra<'src>> + Clone,
) -> impl Parser<'src, &'src str, Output<IntrinsicFunction>, Extra<'src>> {
    just("$").ignore_then(
        identifier()
            .then(args_list(exp))
            //I want to keep parsing If I get the number of arguments wrong.
            //I don't want to keep parsing if I got the function wrong.
            .filter_map(|(name, args)| match name.to_lowercase().as_str() {
                //Variable functions
                "d" | "data" => Some(init_var_fn(IntrinsicFunction::Data, args)),
                "ql" | "qlength" => Some(init_var_fn(IntrinsicFunction::QLength, args)),
                "g" | "get" => Some(init_var_fn(IntrinsicFunction::Get, args)),
                "i" | "increment" => Some(init_var_fn(IntrinsicFunction::Increment, args)),
                "q" | "query" => Some(init_var_fn(IntrinsicFunction::Query, args)),
                "o" | "order" => Some(init_var_fn(IntrinsicFunction::Order, args)),
                "qs" | "qsubscript" => Some(init_var_fn(IntrinsicFunction::QSubscript, args)),
                "na" | "name" => Some(init_var_fn(IntrinsicFunction::Name, args)),
                "n" | "next" => Some(init_var_fn(IntrinsicFunction::Next, args)),
                // None Variable functions
                "v" | "view" => Some(init_fn(IntrinsicFunction::View, args)),
                "t" | "text" => Some(init_fn(IntrinsicFunction::Text, args)),
                "tr" | "translate" => Some(init_fn(IntrinsicFunction::Translate, args)),
                "f" | "find" => Some(init_fn(IntrinsicFunction::Find, args)),
                "fn" | "fnumber" => Some(init_fn(IntrinsicFunction::Fnumber, args)),
                "r" | "random" => Some(init_fn(IntrinsicFunction::Random, args)),
                "p" | "piece" => Some(init_fn(IntrinsicFunction::Piece, args)),
                "j" | "justify" => Some(init_fn(IntrinsicFunction::Justify, args)),
                "e" | "extract" => Some(init_fn(IntrinsicFunction::Extract, args)),
                "a" | "ascii" => Some(init_fn(IntrinsicFunction::Ascii, args)),
                "re" | "reverse" => Some(init_fn(IntrinsicFunction::Reverse, args)),
                "c" | "char" => Some(Output {
                    value: IntrinsicFunction::Char { args },
                    err: None,
                }),
                "l" | "length" => Some(init_fn(IntrinsicFunction::Length, args)),
                "st" | "stack" => Some(init_fn(IntrinsicFunction::Stack, args)),

                _ => None,
            }),
    )
}

fn init_var_fn<const REQUIRED: usize, const OPTIONAL: usize, T>(
    variant: fn(VarFunction<REQUIRED, OPTIONAL>) -> IntrinsicFunction,
    args: T,
) -> Output<IntrinsicFunction>
where
    T: IntoIterator<Item = Expression>,
    T::IntoIter: ExactSizeIterator,
{
    let mut args = args.into_iter();
    //TODO: Clean up all this spanning stuff.
    let var = match args.next() {
        Some(Expression::Variable(var)) => Output {
            value: Spanned {
                inner: VarArg::Direct(var.inner),
                span: var.span,
            },
            err: None,
        },
        Some(Expression::InderectExpression(exp)) => Output {
            value: Spanned {
                inner: VarArg::Indirect(*exp),
                span: (0..0).into(),
            },
            err: None,
        },
        _ => Output {
            value: Spanned {
                inner: VarArg::Direct(variable::dummy_variable()),
                span: (0..0).into(),
            },
            err: Some(crate::ParsingError::FunctionArgMustBeVariable),
        },
    };
    var.map(|var| {
        map_args(args).map(move |args| {
            variant(VarFunction {
                variable: var,
                function: args,
            })
        })
    })
    .flatten()
}

fn init_fn<const REQUIRED: usize, const OPTIONAL: usize, T>(
    variant: fn(Function<REQUIRED, OPTIONAL>) -> IntrinsicFunction,
    args: T,
) -> Output<IntrinsicFunction>
where
    T: IntoIterator<Item = Expression>,
    T::IntoIter: ExactSizeIterator,
{
    map_args(args).map(variant)
}

//Lets parse any number a variable and then validate to report an error.
fn map_args<'src, const REQUIRED: usize, const OPTIONAL: usize, T>(
    args: T,
) -> Output<Function<REQUIRED, OPTIONAL>>
where
    T: IntoIterator<Item = Expression>,
    T::IntoIter: ExactSizeIterator,
{
    let args = args.into_iter();
    let err = if args.len() < REQUIRED {
        Some(ParsingError::FunctionExpectsMoreArguments)
    } else if REQUIRED + OPTIONAL < args.len() {
        Some(ParsingError::FunctionExpectsFewerArguments)
    } else {
        None
    };
    let mut iter = args.into_iter();
    Output {
        value: Function {
            //Fill with placeholder arguments so we can keep parsing
            required: from_fn(|_| {
                iter.next().unwrap_or(Expression::String(Spanned {
                    inner: StringLiteral(Value::empty()),
                    span: (0..0).into(),
                }))
            }),
            optional: from_fn(|_| iter.next()),
        },
        err,
    }
}

fn select<'src>(
    exp: impl Parser<'src, &'src str, Expression, Extra<'src>> + Clone,
) -> impl Parser<'src, &'src str, Output<IntrinsicFunction>, Extra<'src>> {
    let condition = exp.clone();
    let value = exp;
    just("$").ignore_then(
        identifier()
            .then(args_list(
                condition
                    .then_ignore(just(":"))
                    .then(value)
                    .map(|(condition, value)| SelectTerm { condition, value }),
            ))
            .filter_map(|(name, terms)| match name.to_lowercase().as_str() {
                "s" | "select" => Some(Output {
                    value: IntrinsicFunction::Select { terms },
                    err: None,
                }),
                _ => None,
            }),
    )
}
