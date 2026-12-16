use super::{Kind, VarAsm};
use crate::runtime::{Job, Stack};
use symbol_table::{MVar, SymbolTable, key::PathType};

#[cfg_attr(test, mutants::skip)]
impl std::fmt::Display for VarAsm {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self.kind {
            Kind::Eval => write!(f, "VarE"),
            Kind::Var => write!(f, "VarC"),
            Kind::Bound => write!(f, "VarB"),
        }
    }
}

impl<'a> Job<'a> {
    pub(crate) fn build_var<K: PathType>(
        r_values: &mut Stack,
        var: VarAsm,
    ) -> anyhow::Result<MVar<K>> {
        let mut subscripts = vec![];
        for _ in 0..var.subscripts {
            subscripts.push(r_values.pop_val()?);
        }
        subscripts.reverse();
        Ok(MVar::new(var.name, K::new(subscripts.iter()).unwrap()))
    }
    pub fn var_asm(
        asm: VarAsm,
        stack: &mut Stack,
        symbol_table: &mut SymbolTable,
    ) -> anyhow::Result<()> {
        match asm.kind {
            Kind::Eval => {
                let var = Self::build_var(stack, asm)?;
                let val = symbol_table.get(&var).unwrap_or_default();
                stack.push_val(val);
            }
            Kind::Var => {
                let l_value = Self::build_var(stack, asm)?;
                stack.push_var(l_value);
            }
            Kind::Bound => {
                let bound = Self::build_var(stack, asm)?;
                stack.push_bound(bound);
            }
        }
        Ok(())
    }
}
