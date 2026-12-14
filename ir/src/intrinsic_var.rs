#[derive(
    Clone, Debug, PartialEq, Eq, derive_visitor::Drive, serde::Serialize, serde::Deserialize, Copy,
)]
pub enum IntrinsicVar {
    Device,
    Ecode,
    Estack,
    Etrap,
    Horolog,
    Io,
    Job,
    Key,
    Principal,
    Quit,
    Reference,
    Storage,
    StackVar,
    System,
    Test,
    X,
    Y,
}
