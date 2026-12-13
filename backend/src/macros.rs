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
pub enum StackAssembally {
    $($instruction($instruction),)*
    }


$(impl StackAssemblyTrait for $instruction{})*

    /*
    impl<'a> Iterator for ProgramCounter<'a> {
            type Item = StackAssembally;
            fn next(&mut self) -> Option<StackAssembally> {
                if self.has_next(){
                    None
                }else{
                    Some(
                        //Starting with none so that everything follows the same pattern.
                        None
                        $(.or_else(|| self.try_decode().map(StackAssembally::$instruction)))*
                            .expect("Provided source was invalid/corrupted")
                    )
                }
            }
        }
    }
*/
}}
pub(crate) use StackAssembally;
