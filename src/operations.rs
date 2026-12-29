use strum_macros::Display;

#[derive(Debug, Clone, Display)]
pub enum BinOp {
    Add,
    Sub,
    Mul,
    Div,
    Mod
}

#[derive(Debug, Clone, Display)]
pub enum UnaryOp {
    Negate,
    Plus,
    PreDec,
    PreInc,
    PostDec,
    PostInc,
}

#[derive(Debug, Clone, Display)]
pub enum AssignmentOp {
    Normal,
    Add,
    Sub,
    Mul,
    Div,
    Mod
}