use serde::{Deserialize, Serialize};

use crate::{byte_code::JumpOffset, macros::OpCodes};
OpCodes! {
    JumpCodes {
        Conditional = 5,
        Unconditional = 172,
}}
#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct Jump {
    pub r#type: JumpCodes,
    pub target: JumpOffset,
}
