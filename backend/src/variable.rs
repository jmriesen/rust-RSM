use crate::{Compile, StackAssembally, byte_code::ByteCode, runtime::TEMP};
use ir::{
    Variable,
    variable::{Env, GlobleIdent, VariableType},
};
use serde::{Deserialize, Serialize};
use symbol_table::Ident;

#[derive(Clone, Copy)]
pub enum VarContext {
    Eval = 61_isize,
    Build = 62_isize,
    BuildNullable = 63_isize,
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
    type Context = VarContext;
    //Remove this eventually, currently required since the new encoding is technically redundant.
    //However I want to move towards the new encoding in general.
    #[cfg_attr(test, mutants::skip)]
    fn compile(&self, comp: &mut ByteCode, context: &VarContext) {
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

        /* Leaving here for reference this is how the old (C compatible encoding worked)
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
                        symbol_table::Ident::try_from(name.0.as_str())
                            .unwrap()
                            .encode(comp);
                    };
                };
        */
        if let VariableType::Named {
            name,
            globle_ident: None,
        } = &self.var_type
        {
            let name = symbol_table::Ident::try_from(name.0.as_str()).unwrap();

            let var = BuildVarInstructions {
                name,
                //"Only supporting named variables right now."),
                subscripts: self.subscripts.len(),
            };
            match context {
                VarContext::Eval => comp.push_asm(StackAssembally::LoadVar(LoadVar { var })),
                VarContext::Build => comp.push_asm(StackAssembally::PushVar(PushVar { var })),
                _ => {
                    eprintln!("No longer supported");
                    //old_encoding(),
                }
            }
        } else {
            eprintln!("No longer supported");
            //old_encoding()
        }
    }
}

#[derive(Debug, Deserialize, Serialize, Clone)]
pub struct BuildVarInstructions {
    pub name: Ident,
    pub subscripts: usize,
}

#[derive(Debug, Deserialize, Serialize, Clone)]
pub struct LoadVar {
    pub var: BuildVarInstructions,
}

#[derive(Debug, Deserialize, Serialize, Clone)]
pub struct PushVar {
    pub var: BuildVarInstructions,
}
