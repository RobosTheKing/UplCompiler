use std::marker::PhantomData;
use crate::operations::{BinOp, UnaryOp};

#[derive(Debug, Clone)]
pub enum LiteralValue {
    String(String),
    Number(i64),
    Nil,
}

#[derive(Debug, Clone)]
pub enum Expr<'src> {
    Error,
    Binary(Binary<'src>),
    Grouping(Grouping<'src>),
    Literal(Literal<'src>),
    Ident(Ident<'src>),
    Unary(Unary<'src>),
    Let(Let<'src>)
}

impl<'src> Expr<'src> {
    pub fn literal(val: i64) -> Self {
        Expr::Literal(Literal { value: LiteralValue::Number(val), _p: PhantomData })
    }
    
    pub fn unary(op: UnaryOp, operand: Expr<'src>) -> Self {
        Expr::Unary(Unary { op, right: Box::new(operand)})
    }
    
    pub fn binary(left: Expr<'src>, op: BinOp, right: Expr<'src>) -> Self {
        Expr::Binary(Binary {
            left: Box::new(left),
            op,
            right: Box::new(right),
        })
    }

    pub fn ident(name: String) -> Self {
        Expr::Ident(Ident { name, _p: PhantomData })
    }
}

#[derive(Debug, Clone)]
pub struct Binary<'src> {
    pub left: ExprBox<'src>,
    pub op: BinOp,
    pub right: ExprBox<'src>,
}

#[derive(Debug, Clone)]
pub struct Grouping<'src> {
    pub expression: ExprBox<'src>,
}

#[derive(Debug, Clone)]
pub struct Literal<'src> {
    pub value: LiteralValue,
    _p: PhantomData<&'src ()>
}

#[derive(Debug, Clone)]
pub struct Ident<'src> {
    pub name: String,

    _p: PhantomData<&'src ()>
}

#[derive(Debug, Clone)]
pub struct Unary<'src> {
    pub op: UnaryOp,
    pub right: ExprBox<'src>,
}

#[derive(Debug, Clone)]
pub struct Let<'src> {
    pub name: String,
    pub val: ExprBox<'src>,
    _p: PhantomData<&'src ()>
}

impl<'src> Let<'src> {
    pub fn new(name: String, expr: Expr<'src>) -> Self {
        Let { name, val: Box::new(expr), _p: PhantomData }
    }
}

pub trait AstVisitor<R, D> {
    fn visit_error(&mut self, visitor: (), data: D) -> R;
    fn visit_binary(&mut self, visitor: &Binary, data: D) -> R;
    fn visit_grouping(&mut self, visitor: &Grouping, data: D) -> R;
    fn visit_literal(&mut self, visitor: &Literal, data: D) -> R;
    fn visit_ident(&mut self, visitor: &Ident, data: D) -> R;
    fn visit_unary(&mut self, visitor: &Unary, data: D) -> R;
    fn visit_let(&mut self, visitor: &Let, data: D) -> R;
}
pub trait _Accept<R, D> {
    fn accept<V: AstVisitor<R, D>>(&self, visitor: &mut V, data: D) -> R;
}
impl<'src, R, D> _Accept<R, D> for Expr<'src> {
    fn accept<V: AstVisitor<R, D>>(&self, visitor: &mut V, data: D) -> R {
        match self {
            Expr::Error => visitor.visit_error((), data),
            Expr::Binary(x) => visitor.visit_binary(x, data),
            Expr::Grouping(x) => visitor.visit_grouping(x, data),
            Expr::Literal(x) => visitor.visit_literal(x, data),
            Expr::Ident(x) => visitor.visit_ident(x, data),
            Expr::Unary(x) => visitor.visit_unary(x, data),
            Expr::Let(x) => visitor.visit_let(x, data),
        }
    }
}
impl<'src, R, D> _Accept<R, D> for Binary<'src> {
    fn accept<V: AstVisitor<R, D>>(&self, visitor: &mut V, data: D) -> R {
        visitor.visit_binary(self, data)
    }
}
impl<'src, R, D> _Accept<R, D> for Grouping<'src> {
    fn accept<V: AstVisitor<R, D>>(&self, visitor: &mut V, data: D) -> R {
        visitor.visit_grouping(self, data)
    }
}
impl<'src, R, D> _Accept<R, D> for Literal<'src> {
    fn accept<V: AstVisitor<R, D>>(&self, visitor: &mut V, data: D) -> R {
        visitor.visit_literal(self, data)
    }
}
impl<'src, R, D> _Accept<R, D> for Unary<'src> {
    fn accept<V: AstVisitor<R, D>>(&self, visitor: &mut V, data: D) -> R {
        visitor.visit_unary(self, data)
    }
}

impl<'src, R, D> _Accept<R, D> for Let<'src> {
    fn accept<V: AstVisitor<R, D>>(&self, visitor: &mut V, data: D) -> R {
        visitor.visit_let(self, data)
    }
}


type ExprBox<'src> = Box<Expr<'src>>;
