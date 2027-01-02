use std::str::FromStr;

use symbol_table::{Direction, SymbolTable};
use value::Value;

use crate::{
    intrinsic_functions::FunctionCodes,
    runtime::{Job, Stack},
};

use super::Kind1Optional;

impl<'a> Job<'a> {
    pub fn fn_intrinsic_asm(
        function: FunctionCodes,
        stack: &mut Stack,

        symbol_table: &mut SymbolTable,
    ) -> anyhow::Result<()> {
        let value = match function {
            FunctionCodes::Data => {
                let var = stack.pop_var();
                let data = symbol_table.data(&var);
                data.into()
            }
            FunctionCodes::Order(kind) => {
                let direction = match kind {
                    Kind1Optional::Default => Direction::Forward,
                    Kind1Optional::One => {
                        let direction = stack.pop_val()?;
                        if direction == Value::from_str("-1").unwrap() {
                            Direction::Backward
                        } else {
                            Direction::Forward
                        }
                    }
                };
                let var = stack.pop_bound();
                let order = symbol_table.order(&var, direction);
                order.unwrap_or_default()
            }
            FunctionCodes::Query(kind) => {
                let direction = match kind {
                    Kind1Optional::Default => Direction::Forward,
                    Kind1Optional::One => {
                        let direction = stack.pop_val()?;
                        if direction == Value::from_str("-1").unwrap() {
                            Direction::Backward
                        } else {
                            Direction::Forward
                        }
                    }
                };
                let var = stack.pop_bound();
                let query = symbol_table.query(&var, direction);
                query.map_or(Value::empty(), |x| x.to_string().parse().unwrap())
            }
            FunctionCodes::Justify(kind) => {
                //
                let arg_2 = match kind {
                    Kind1Optional::Default => None,
                    Kind1Optional::One => Some(stack.pop_val()?),
                };
                let arg_1 = stack.pop_val()?;
                let value = stack.pop_val()?;
                value.justify(arg_1.into(), arg_2.map(|x| x.into()))
            }
            _ => todo!("not yet supported"),
        };
        stack.push_val(value);
        Ok(())
    }
}
