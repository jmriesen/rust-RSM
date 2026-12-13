macro_rules! OpCode {
    ($name:ident=$code:expr) => {
        #[derive(Debug, serde::Deserialize, serde::Serialize, Clone)]
        pub struct $name;
    };
}
pub(crate) use OpCode;
macro_rules! OpCodes {
    (
$name:ident{
    $($var:ident=$code:expr,)*
}
) => {
        #[derive(Debug,serde::Deserialize, serde::Serialize,Copy,Clone)]
        pub enum $name {
            $($var = $code,)*
        }
}
}
pub(crate) use OpCodes;

macro_rules! OpCodesForeign {
    ($name:ident{
        $($var:ident=>$code:expr,)*
}) => {};
}
pub(crate) use OpCodesForeign;

macro_rules! StackAssembally{
    (
        $($instruction:ident,)*
) => {

#[derive(Debug,serde::Deserialize, serde::Serialize,Clone)]
/// A single stack machine instruction
pub enum StackAssembally {
    $($instruction($instruction),)*
    }
}}
pub(crate) use StackAssembally;
