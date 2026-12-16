use crate::{
    Compile, StackAssembally,
    byte_code::ByteCode,
    runtime::{Job, Stack, TEMP},
};
use ir::{
    Variable,
    variable::{Env, GlobleIdent, VariableType},
};
use serde::{Deserialize, Serialize};
use symbol_table::{Ident, MVar, SymbolTable, key::PathType};
use value::Value;

#[derive(Debug, Deserialize, Serialize, Clone, Copy)]
pub enum Kind {
    Eval,
    Var,
    Bound,
}

pub enum VarCodes {
    Named = 0,
    //Global
    Global = 128,
    Naked = 252,
    GlobalUci = 253,
    GlobalUciEnv = 254,
    IndirectVariable = 255,
}

const INDIRECT_VAR: u8 = 66;
impl Compile for Variable {
    type Context = Kind;
    //Remove this eventually, currently required since the new encoding is technically redundant.
    //However I want to move towards the new encoding in general.
    #[cfg_attr(test, mutants::skip)]
    fn compile(&self, comp: &mut ByteCode, context: &Kind) {
        use crate::expression::ExpressionContext;
        use VariableType as E;
        match &self.var_type {
            E::Named {
                globle_ident: None | Some(GlobleIdent { user_class: None }),
                ..
            } => {}
            E::Named {
                globle_ident:
                    Some(GlobleIdent {
                        user_class: Some(user_class),
                    }),
                ..
            } => {
                user_class.uci.compile(comp, &ExpressionContext::Eval);
                if let Some(Env(env)) = &user_class.env {
                    env.compile(comp, &ExpressionContext::Eval);
                }
            }
            E::NakedVariable => {}
            E::IndirectVariable { expression } => {
                expression.compile(comp, &ExpressionContext::Eval);
                comp.push_asm(StackAssembally::TEMP(TEMP(INDIRECT_VAR)));
            }
        }

        self.subscripts.compile(comp, &ExpressionContext::Eval);

        let op_code = match &self.var_type {
            E::Named {
                globle_ident: None, ..
            } => VarCodes::Named,
            E::Named {
                globle_ident: Some(GlobleIdent { user_class: None }),
                ..
            } => VarCodes::Global,
            E::Named {
                globle_ident:
                    Some(GlobleIdent {
                        user_class: Some(user_class),
                    }),
                ..
            } => {
                if user_class.env.is_none() {
                    VarCodes::GlobalUci
                } else {
                    VarCodes::GlobalUciEnv
                }
            }
            E::NakedVariable => VarCodes::Naked,
            E::IndirectVariable { .. } => VarCodes::IndirectVariable,
        } as u8;
        let mut old_encoding = || {
            let mut push_old = |value| {
                comp.push_asm(StackAssembally::TEMP(TEMP(value)));
            };
            //TOOD: remove branch eventually
            push_old(*context as u8);
            //Use a slightly more compact format if all we have to worry about is subscripts
            if matches!(
                self.var_type,
                E::Named {
                    globle_ident: None | Some(GlobleIdent { user_class: None }),
                    ..
                }
            ) {
                push_old(op_code + self.subscripts.len() as u8);
            } else {
                push_old(op_code);
                push_old(self.subscripts.len() as u8);
            }
            if let E::Named { name, .. } = &self.var_type {
                comp.push_asm(Value::new(name.0.clone().into_bytes()));
            };
        };
        if let VariableType::Named {
            name,
            globle_ident: None,
        } = &self.var_type
        {
            let name = symbol_table::Ident::try_from(name.0.as_str()).unwrap();

            comp.push_asm(VarAsm {
                name,
                //"Only supporting named variables right now."),
                subscripts: self.subscripts.len(),
                kind: match context {
                    Kind::Eval => Kind::Eval,
                    Kind::Var => Kind::Var,
                    Kind::Bound => Kind::Bound,
                },
            });
        } else {
            old_encoding()
        }
    }
}

#[derive(Debug, Deserialize, Serialize, Clone)]
pub struct VarAsm {
    kind: Kind,
    name: Ident,
    subscripts: usize,
}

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
    fn build_var<K: PathType>(r_values: &mut Stack, var: VarAsm) -> anyhow::Result<MVar<K>> {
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
