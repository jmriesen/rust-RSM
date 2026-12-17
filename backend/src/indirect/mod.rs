use serde::{Deserialize, Serialize};

mod compile;
mod runtime;

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct IndirectVar;
