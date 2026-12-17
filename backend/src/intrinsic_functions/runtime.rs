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
        match function {
            FunctionCodes::Data => {
                let var = stack.pop_var();
                let data = symbol_table.data(&var);
                stack.push_val(data.into());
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
                stack.push_val(order.unwrap_or_default());
            }
            FunctionCodes::Query => {
                /*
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
                */
                let var = stack.pop_bound();
                let query = symbol_table.query(&var, Direction::Forward);
                stack.push_val(query.map_or(Value::empty(), |x| x.to_string().parse().unwrap()));
            }
            _ => todo!("not yet supported"),
        }
        Ok(())
    }
}
