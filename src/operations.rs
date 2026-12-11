use std::fmt::{Display, Formatter};

#[derive(Debug, Clone)]
pub enum BinOp {
    Add,
    Sub,
    Mul,
    Div,
    Mod
}

impl Display for BinOp {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        match self {
            BinOp::Add => f.write_str("Add"),
            BinOp::Sub => f.write_str("Sub"),
            BinOp::Mul => f.write_str("Mul"),
            BinOp::Div => f.write_str("Div"),
            BinOp::Mod => f.write_str("Mod"),
        }
    }
}

#[derive(Debug, Clone)]
pub enum UnaryOp {
    Negate,
    Plus,
    PreDec,
    PreInc,
    PostDec,
    PostInc,
}

impl Display for UnaryOp {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        match self {
            UnaryOp::Negate  => f.write_str("Negate"),
            UnaryOp::Plus    => f.write_str("Plus"),
            UnaryOp::PreDec  => f.write_str("PreDec"),
            UnaryOp::PreInc  => f.write_str("PreInc"),
            UnaryOp::PostDec => f.write_str("PostDec"),
            UnaryOp::PostInc => f.write_str("PostInc"),
        }
    }
}