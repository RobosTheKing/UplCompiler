use crate::ast::{Block, Expr, Stmt};
use crate::operations::{AssignmentOp, BinOp, UnaryOp};
use crate::token_iter::{SpannedToken, TokenIter};
use crate::tokens::Token;
use logos::Span;
use std::error::Error;
use std::fmt::{Debug, Display, Formatter};

pub struct Parser<'src, T> {
    token_iter: TokenIter<'src, T>
}

#[derive(Debug)]
pub enum ParseError<'src> {
    UnexpectedToken { expected: Token<'src>, found: Token<'src>, span: Span },
    NotPrimary(usize),
    UnexpectedEOF,
}

impl<'src> Display for ParseError<'src> {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        match self {
            ParseError::NotPrimary(loc) => write!(f, "expected primary token at location {}", loc),
            ParseError::UnexpectedEOF => write!(f, "unexpected end of file"),
            ParseError::UnexpectedToken { expected, found, span } => write!(f, "unexpected token {} at {} expected {}", found, span.start, expected),
        }
    }
}

impl<'src> Error for ParseError<'src> {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            ParseError::NotPrimary(_) => None,
            ParseError::UnexpectedEOF => None,
            ParseError::UnexpectedToken { .. } => None,
        }
    }
}

macro_rules! binary_expr_fn {
    (
        $fn_name:ident, $next_fn:ident,
        $($token:ident => $op:ident),+ $(,)?
    ) => {
        fn $fn_name(&mut self) -> Result<Expr<'src>, ParseError<'src>> {
            let mut expr = self.$next_fn()?;

            while self.token_iter.match_token(&[$(Token::$token,)+]) {
                let (op, _) = self.token_iter.next().unwrap();
                let right = self.$next_fn()?;
                expr = Expr::binary(
                    expr,
                    match op {
                        $(
                            Token::$token => BinOp::$op,
                        )+
                        _ => unreachable!(),
                    },
                    right
                );
            }

            Ok(expr)
        }
    };
}

impl<'src, T> Parser<'src, T>
where
    T: Iterator<Item=SpannedToken<'src>>,
{
    pub fn new(token_iter: TokenIter<'src, T>) -> Self {
        Parser::<'src> { token_iter }
    }
    
    pub fn parse_stmt(&mut self) -> Result<Stmt<'src>, ParseError<'src>> {
        let expr = self.parse_expr()?;
        let semicolon_span = self.token_iter.expect(Token::Semicolon)?;
        Ok(Stmt::expr_stmt(expr, semicolon_span))
    }

    pub fn parse_expr(&mut self) -> Result<Expr<'src>, ParseError<'src>> {
        self.parse_assignment()
    }

    fn parse_assignment(&mut self) -> Result<Expr<'src>, ParseError<'src>> {
        let expr = self.parse_add()?;

        if !self.token_iter.match_token(&[Token::Equals]) {
            return Ok(expr);
        }

        let (op, _) = self.token_iter.next().unwrap();

        let value = self.parse_assignment()?;

        Ok(Expr::assign(
            expr,
            match op {
                Token::Equals => AssignmentOp::Normal,
                _ => unreachable!()
            },
            value
        ))
    }

    binary_expr_fn!(
        parse_add, parse_mul,
        Plus  => Add,
        Minus => Sub,
    );

    binary_expr_fn!(
        parse_mul, parse_unary,
        Asterisk  => Mul,
        ForwardSlash => Div,
    );

    fn parse_unary(&mut self) -> Result<Expr<'src>, ParseError<'src>> {
        if self.token_iter.match_token(&[Token::Plus, Token::Minus, Token::PlusPlus, Token::MinusMinus]) {
            let (op, span) = self.token_iter.next().unwrap();
            let right = self.parse_unary()?;
            Ok(Expr::unary(
                match op {
                    Token::Plus => UnaryOp::Plus,
                    Token::PlusPlus => UnaryOp::PreInc,
                    Token::Minus => UnaryOp::Negate,
                    Token::MinusMinus => UnaryOp::PreDec,
                    _ => unreachable!()
                },
                right,
                span
            ))
        } else {
            self.parse_postfix()
        }
    }

    fn parse_postfix(&mut self) -> Result<Expr<'src>, ParseError<'src>> {
        let mut expr = self.parse_primary()?;

        if let Token::Semicolon = self.token_iter.current().unwrap().0 { return Ok(expr); }

        loop {
            match self.token_iter.peek_next().cloned() {
                Some((Token::PlusPlus, span)) => {
                    self.token_iter.next();
                    expr = Expr::unary(UnaryOp::PostInc, expr, span)
                }
                Some((Token::MinusMinus, span)) => {
                    self.token_iter.next();
                    expr = Expr::unary(UnaryOp::PostDec, expr, span)
                }
                Some(_) => break,
                None => break
            }
        }

        Ok(expr)
    }

    fn parse_primary(&mut self) -> Result<Expr<'src>, ParseError<'src>> {
        match self.token_iter.next() {
            Some((Token::Ident(name), span)) => {
                Ok(Expr::ident(name, span))
            }
            Some((Token::Int(num), span)) => {
                Ok(Expr::literal(num, span))
            }
            Some((Token::OpenParen, span_start)) => {
                let expr = self.parse_expr()?;
                let span_end = self.token_iter.expect(Token::CloseParen)?;
                Ok(Expr::grouping(expr, span_start, span_end))
            }
            Some((Token::If, span)) => self.parse_if(span),
            Some((_, span)) => Err(ParseError::NotPrimary(span.start)),
            None => Err(ParseError::UnexpectedEOF)
        }
    }

    pub fn parse_block(&mut self) -> Result<Block<'src>, ParseError<'src>> {
        todo!("parse_block")
    }

    fn parse_if(&self, span: Span) -> Result<Expr<'src>, ParseError<'src>> {
        todo!()
    }
}
