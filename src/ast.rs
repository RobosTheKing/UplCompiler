use crate::operations::{BinOp, UnaryOp};

pub enum LiteralValue {
    String(String),
    Number(f64),
    Nil,
}

pub enum Expr {
    Empty,
    Binary(Binary),
    Grouping(Grouping),
    Literal(Literal),
    Unary(Unary),
}
pub struct Binary {
    pub left: ExprBox,
    pub op: BinOp,
    pub right: ExprBox,
}
pub struct Grouping {
    pub expression: ExprBox,
}
pub struct Literal {
    pub value: LiteralValue,
}
pub struct Unary {
    pub op: UnaryOp,
    pub right: ExprBox,
}
pub trait AstVisitor<R, D> {
    fn visit_binary(&mut self, visitor: &Binary, data: D) -> R;
    fn visit_grouping(&mut self, visitor: &Grouping, data: D) -> R;
    fn visit_literal(&mut self, visitor: &Literal, data: D) -> R;
    fn visit_unary(&mut self, visitor: &Unary, data: D) -> R;
}
pub trait Accept<R, D> {
    fn accept<V: AstVisitor<R, D>>(&self, visitor: &mut V, data: D) -> R;
}
impl<R, D> Accept<R, D> for Expr {
    fn accept<V: AstVisitor<R, D>>(&self, visitor: &mut V, data: D) -> R {
        match self {
            Expr::Empty => {
                todo!("Cannot visit empty.")
            },
            Expr::Binary(x) => visitor.visit_binary(x, data),
            Expr::Grouping(x) => visitor.visit_grouping(x, data),
            Expr::Literal(x) => visitor.visit_literal(x,data),
            Expr::Unary(x) => visitor.visit_unary(x, data),
        }
    }
}
impl<R, D> Accept<R, D> for Binary {
    fn accept<V: AstVisitor<R, D>>(&self, visitor: &mut V, data: D) -> R {
        visitor.visit_binary(self, data)
    }
}
impl<R, D> Accept<R, D> for Grouping {
    fn accept<V: AstVisitor<R, D>>(&self, visitor: &mut V, data: D) -> R {
        visitor.visit_grouping(self, data)
    }
}
impl<R, D> Accept<R, D> for Literal {
    fn accept<V: AstVisitor<R, D>>(&self, visitor: &mut V, data: D) -> R {
        visitor.visit_literal(self, data)
    }
}
impl<R, D> Accept<R, D> for Unary {
    fn accept<V: AstVisitor<R, D>>(&self, visitor: &mut V, data: D) -> R {
        visitor.visit_unary(self, data)
    }
}
type ExprBox = Box<Expr>;