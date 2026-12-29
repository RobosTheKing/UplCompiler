use std::cmp::{max, min};
use std::assert_matches;
use std::marker::PhantomData;
use logos::Span;
use crate::operations::{AssignmentOp, BinOp, UnaryOp};
use crate::parser::ParseError;

pub trait AstVisitor<R, D>
where
    D: VisitorData
{
    fn visit_error(&mut self, visitor: (), data: D) -> R;
    fn visit_binary(&mut self, visitor: &Binary, data: D) -> R;
    fn visit_grouping(&mut self, visitor: &Grouping, data: D) -> R;
    fn visit_literal(&mut self, visitor: &Literal, data: D) -> R;
    fn visit_ident(&mut self, visitor: &Ident, data: D) -> R;
    fn visit_unary(&mut self, visitor: &Unary, data: D) -> R;
    fn visit_expr_stmt(&mut self, visitor: &ExprStmt, data: D) -> R;
    fn visit_block(&mut self, visitor: &Block, data: D) -> R;
    fn visit_assign(&mut self, visitor: &Assign, data: D) -> R;
    fn visit_if(&mut self, visitor: &If, data: D) -> R;
}

pub trait VisitorData {
    fn set_span(&mut self, _span: Span) {}
}

pub trait Accept<'src, R, D>
where
    D: VisitorData
{
    fn accept<V: AstVisitor<R, D>>(&self, visitor: &mut V, data: D) -> R;
}

#[derive(Debug, Clone)]
pub enum LiteralValue {
    String(String),
    Number(i64),
    Bool(bool)
}

#[derive(Debug, Clone)]
pub struct Expr<'src> {
    kind: ExprKind<'src>,
    span: Span,
}

impl<'src> Expr<'src> {
    pub fn literal(val: i64, span: Span) -> Self {
        Expr {
            kind: ExprKind::Literal(Literal { value: LiteralValue::Number(val), _p: PhantomData }),
            span
        }
    }


    ///
    ///
    /// # Arguments
    ///
    /// * `op`: operator
    /// * `operand`: operand
    /// * `span`: the span of the operator
    ///
    /// returns: Expr
    ///
    ///
    pub fn unary(op: UnaryOp, operand: Expr<'src>, span: Span) -> Self {
        let start = min(span.start, operand.span.start);
        let end = max(span.end, operand.span.end);
        Expr {
            kind: ExprKind::Unary(Unary { op, right: Box::new(operand)}),
            span: start..end
        }
    }

    pub fn grouping(expression: Expr<'src>, span_start: Span, span_end: Span) -> Self {
        Expr {
            kind: ExprKind::Grouping(Grouping { expression: Box::new(expression) } ),
            span: span_start.start..span_end.end
        }
    }

    pub fn assign(target: Expr<'src>, op: AssignmentOp, val: Expr<'src>) -> Self {
        let span = target.span.start..val.span.end;
        Expr {
            kind: ExprKind::Assign(Assign { target: Box::new(target), op, val: Box::new(val), _p: PhantomData}),
            span
        }

    }

    pub fn binary(left: Expr<'src>, op: BinOp, right: Expr<'src>) -> Self {
        let span = left.span.start..right.span.end;
        Expr {
            kind: ExprKind::Binary(Binary { left: Box::new(left), op, right: Box::new(right), }),
            span
        }
    }

    pub fn ident(name: &'src str, span: Span) -> Self {
        Expr {
            kind: ExprKind::Ident(Ident { name }),
            span
        }
    }

    /// Creates a block expression
    ///
    /// # Arguments
    ///
    /// * `stmts`: the statements inside the block
    /// * `tail`: the return of the block
    /// * `start_span`: the span of the opening bracket
    /// * `end_span`: the span of the closing bracket
    ///
    /// returns: Expr
    ///
    /// # Examples
    ///
    /// ```
    ///
    /// ```
    pub fn block(stmts: Vec<Stmt<'src>>, tail: Option<Expr<'src>>, start_span: Span, end_span: Span) -> Self {
        Expr {
            kind: ExprKind::Block(Block { stmts, tail: tail.map(Box::new) }),
            span: start_span.start..end_span.end
        }
    }

    /// Creates an if expression
    ///
    /// # Arguments
    ///
    /// * `if_span`: span of the if token
    /// * `cond`: condition expression
    /// * `body`: body of the if expression
    /// * `else_expr`: the else branch
    ///
    /// returns: Result<Expr, ParseError>
    ///
    /// # Examples
    ///
    /// ```
    ///
    /// ```
    pub fn if_expr(if_span: Span, cond: Expr<'src>, body: Expr<'src>, else_expr: Option<Expr<'src>>) -> Result<Self, ParseError<'src>> {
        if matches!(&body.kind, ExprKind::Block(_)) {
            return Err(todo!("add NotABlock"));
        }
        if matches!(&else_expr, Some(Expr { kind: ExprKind::Block(_) | ExprKind::If(_), span: _ }) | None) {
            return Err(todo!("add UnexpectedExpression"));
        }

        let span = if_span.start..if let Some(expr) = &else_expr { expr.span.end } else { (&body).span.end };
        Ok(Expr {
            kind: ExprKind::If(
                If {
                    cond: Box::new(cond),
                    body: Box::new(body),
                    else_expr: else_expr.map(Box::new),
                }
            ),
            span
        })
    }
}

impl<'src, R, D> Accept<'src, R, D> for Expr<'src>
where
    D: VisitorData
{
    fn accept<V: AstVisitor<R, D>>(&self, visitor: &mut V, mut data: D) -> R {
        data.set_span(self.span.clone());
        self.kind.accept(visitor, data)
    }
}

#[derive(Debug, Clone)]
pub enum ExprKind<'src> {
    Error,
    Binary(Binary<'src>),
    Grouping(Grouping<'src>),
    Literal(Literal<'src>),
    Ident(Ident<'src>),
    Unary(Unary<'src>),
    Assign(Assign<'src>),
    Block(Block<'src>),
    If(If<'src>),
}

#[derive(Debug, Clone)]
pub struct Binary<'src> {
    pub left: ExprBox<'src>,
    pub op: BinOp,
    pub right: ExprBox<'src>,
}

impl<'src, R, D> Accept<'src, R, D> for Binary<'src>
where
    D: VisitorData
{
    fn accept<V: AstVisitor<R, D>>(&self, visitor: &mut V, data: D) -> R {
        visitor.visit_binary(self, data)
    }
}

#[derive(Debug, Clone)]
pub struct Grouping<'src> {
    pub expression: ExprBox<'src>,
}

impl<'src, R, D> Accept<'src, R, D> for Grouping<'src>
where
    D: VisitorData
{
    fn accept<V: AstVisitor<R, D>>(&self, visitor: &mut V, data: D) -> R {
        visitor.visit_grouping(self, data)
    }
}

#[derive(Debug, Clone)]
pub struct Literal<'src> {
    pub value: LiteralValue,
    _p: PhantomData<&'src ()>
}

impl<'src, R, D> Accept<'src, R, D> for Literal<'src>
where
    D: VisitorData
{
    fn accept<V: AstVisitor<R, D>>(&self, visitor: &mut V, data: D) -> R {
        visitor.visit_literal(self, data)
    }
}

#[derive(Debug, Clone)]
pub struct Ident<'src> {
    pub name: &'src str,
}

impl<'src, R, D> Accept<'src, R, D> for Ident<'src>
where
    D: VisitorData
{
    fn accept<V: AstVisitor<R, D>>(&self, visitor: &mut V, data: D) -> R {
        visitor.visit_ident(self, data)
    }
}
#[derive(Debug, Clone)]
pub struct Unary<'src> {
    pub op: UnaryOp,
    pub right: ExprBox<'src>,
}
impl<'src, R, D> Accept<'src, R, D> for Unary<'src>
where
    D: VisitorData
{
    fn accept<V: AstVisitor<R, D>>(&self, visitor: &mut V, data: D) -> R {
        visitor.visit_unary(self, data)
    }
}
#[derive(Debug, Clone)]
pub struct Assign<'src> {
    pub target: ExprBox<'src>,
    pub op: AssignmentOp,
    pub val: ExprBox<'src>,
    _p: PhantomData<&'src ()>
}

impl<'src, R, D> Accept<'src, R, D> for Assign<'src>
where
    D: VisitorData
{
    fn accept<V: AstVisitor<R, D>>(&self, visitor: &mut V, data: D) -> R {
        visitor.visit_assign(self, data)
    }
}

#[derive(Debug, Clone)]
pub struct Block<'src> {
    pub stmts: Vec<Stmt<'src>>,
    pub tail: Option<ExprBox<'src>>,
}

impl<'src, R, D> Accept<'src, R, D> for Block<'src>
where
    D: VisitorData
{
    fn accept<V: AstVisitor<R, D>>(&self, visitor: &mut V, data: D) -> R {
        visitor.visit_block(self, data)
    }
}

#[derive(Debug, Clone)]
pub struct If<'src> {
    pub cond: ExprBox<'src>,
    pub body: ExprBox<'src>,
    pub else_expr: Option<ExprBox<'src>>,
}

impl<'src, R, D> Accept<'src, R, D> for If<'src>
where
    D: VisitorData
{
    fn accept<V: AstVisitor<R, D>>(&self, visitor: &mut V, data: D) -> R {
        visitor.visit_if(self, data)
    }
}

impl<'src, R, D> Accept<'src, R, D> for ExprKind<'src>
where
    D: VisitorData
{
    fn accept<V: AstVisitor<R, D>>(&self, visitor: &mut V, data: D) -> R {
        match self {
            ExprKind::Error => visitor.visit_error((), data),
            ExprKind::Binary(x) => visitor.visit_binary(x, data),
            ExprKind::Grouping(x) => visitor.visit_grouping(x, data),
            ExprKind::Literal(x) => visitor.visit_literal(x, data),
            ExprKind::Ident(x) => visitor.visit_ident(x, data),
            ExprKind::Unary(x) => visitor.visit_unary(x, data),
            ExprKind::Assign(x) => visitor.visit_assign(x, data),
            ExprKind::Block(x) => visitor.visit_block(x, data),
            ExprKind::If(x) => visitor.visit_if(x, data),
        }
    }
}

type ExprBox<'src> = Box<Expr<'src>>;

#[derive(Debug, Clone)]
pub struct Stmt<'src> {
    kind: StmtKind<'src>,
    span: Span
}

impl<'src> Stmt<'src> {

    /// Creates an expression statement.
    ///
    /// # Arguments
    ///
    /// * `expr`: the expression
    /// * `span`: span of the semicolon
    ///
    /// returns: Stmt
    ///
    /// # Examples
    ///
    /// ```
    ///
    /// ```
    pub fn expr_stmt(expr: Expr<'src>, span: Span) -> Self {
        let span = expr.span.start..span.end;
        Self {
            kind: StmtKind::ExprStmt(ExprStmt { expr: Box::new(expr) }),
            span
        }
    }
}

impl<'src, R, D> Accept<'src, R, D> for Stmt<'src>
where
    D: VisitorData
{
    fn accept<V: AstVisitor<R, D>>(&self, visitor: &mut V, mut data: D) -> R {
        data.set_span(self.span.clone());
        self.kind.accept(visitor, data)
    }
}

#[derive(Debug, Clone)]
pub enum StmtKind<'src> {
    ExprStmt(ExprStmt<'src>)
}

impl<'src, R, D> Accept<'src, R, D> for StmtKind<'src>
where
    D: VisitorData
{
    fn accept<V: AstVisitor<R, D>>(&self, visitor: &mut V, data: D) -> R {
        match self {
            StmtKind::ExprStmt(x) => visitor.visit_expr_stmt(x, data)
        }
    }
}

#[derive(Debug, Clone)]
pub struct ExprStmt<'src> {
    pub expr: ExprBox<'src>
}

impl<'src, R, D> Accept<'src, R, D> for ExprStmt<'src>
where
    D: VisitorData
{
    fn accept<V: AstVisitor<R, D>>(&self, visitor: &mut V, data: D) -> R {
        visitor.visit_expr_stmt(self, data)
    }
}

type StmtBox<'src> = Box<Stmt<'src>>;