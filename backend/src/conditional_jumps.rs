use serde::{Deserialize, Serialize};

use crate::byte_code::JumpOffset;
#[derive(Clone, Copy, Serialize, Deserialize, Debug)]
pub enum JumpCodes {
    Conditional,
    Unconditional,
}
#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct Jump {
    pub r#type: JumpCodes,
    pub target: JumpOffset,
}
