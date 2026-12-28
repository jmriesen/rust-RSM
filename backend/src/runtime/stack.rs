use anyhow::{Context, Result, anyhow};
use symbol_table::key::PathBound;

use symbol_table::key::Path;

use symbol_table::MVar;

#[derive(Debug, PartialEq, Clone)]
pub enum StackValue {
    Value(value::Value),
    Var(MVar<Path>),
    Bound(MVar<PathBound>),
    VarUndefined,
}

#[derive(Debug, PartialEq)]
pub struct Stack(Vec<StackValue>);

impl Stack {
    pub fn new() -> Self {
        Self(Vec::new())
    }
    pub fn push_val(&mut self, value: value::Value) {
        self.0.push(StackValue::Value(value))
    }

    pub fn push_var(&mut self, value: MVar<Path>) {
        self.0.push(StackValue::Var(value))
    }
    pub fn push_bound(&mut self, bound: MVar<PathBound>) {
        self.0.push(StackValue::Bound(bound))
    }
    pub fn push_var_undefined(&mut self) {
        self.0.push(StackValue::VarUndefined)
    }
    #[track_caller]
    pub fn pop_val(&mut self) -> Result<value::Value> {
        self.pop()
            .map(|x| match x {
                StackValue::Value(value) => Ok(value),
                _ => Err(anyhow::anyhow!("Top value was not a value")),
            })
            .context("Was expecting a value to be on the stack")?
    }
    #[track_caller]
    pub fn pop_var(&mut self) -> MVar<Path> {
        match self.0.pop() {
            Some(StackValue::Var(value)) => value,
            Some(_) => panic!("Top of stack was not a mumps var"),
            None => panic!("Tried to pop empty Stack"),
        }
    }
    #[track_caller]
    pub fn pop_bound(&mut self) -> MVar<PathBound> {
        match self.0.pop() {
            Some(StackValue::Bound(value)) => value,
            Some(_) => panic!("Top of stack was not a mumps var bound"),
            None => panic!("Tried to pop empty Stack"),
        }
    }

    #[track_caller]
    pub(crate) fn pop(&mut self) -> Result<StackValue> {
        self.0.pop().ok_or(anyhow!("Tried to pop empty Stack"))
    }

    pub(crate) fn drain(&mut self, number_of_items: usize) -> impl Iterator<Item = StackValue> {
        self.0.drain((self.0.len() - number_of_items)..)
    }

    pub(crate) fn len(&self) -> usize {
        self.0.len()
    }
    pub(crate) fn truncate(&mut self, size: usize) {
        self.0.truncate(size);
    }
}
