extern crate core;

mod ast;
mod operations;
mod print_ast;
mod generate_dll;
mod tokens;

use crate::tokens::Token;
use crate::ast::{Expr, Let};
use chumsky::input::{Stream, ValueInput};
use chumsky::prelude::*;
use logos::Logos;
use ariadne;
use ariadne::{Color, ColorGenerator, Fmt, Label, Report, ReportKind, Source};
use crate::operations::{BinOp, UnaryOp};
use crate::print_ast::PrintAst;

fn main() {
    let src_name = "src";
    let src = "let var =  a ++-+ b * 3 -- o;";

    let token_iter = Token::lexer(src)
        .spanned()
        .map(|(tok, span)| {
            match tok {
                Ok(t) => (t, span),
                Err(()) => (Token::Error, span.into()),
            }
        });

    let token_stream = Stream::from_iter(token_iter)
        .map((src.len()..src.len()).into(), |(t, s)| (t, s.into()));

    let parser_result = parser().parse(token_stream).into_result();

    match parser_result {
        Ok(output) => {
            PrintAst::print(&output);
        }
        Err(errors) => {
            for err in errors {
                let mut colors = ColorGenerator::new();

                let a = colors.next();
                let b = colors.next();
                let out = Color::Fixed(81);

                Report::build(ReportKind::Error, (src_name, err.span().into_range()))
                    .with_code(0)
                    .with_message(format!("Unexpected token"))
                    .with_label(
                        Label::new((src_name, err.span().into_range()))
                            .with_message(&err)
                            .with_color(a),
                    )
                    .with_note(format!("{}", "aaa".fg(out)))
                    .finish()
                    .print((src_name, Source::from(&src)))
                    .unwrap();
            }
        }
    }
}


macro_rules! labelled_choice {
    ($($parser:expr),*;$label:expr) => {
        choice((
            $(
                $parser,
            )*
        )).labelled($label)
    };
}

macro_rules! op {
    ($($parser:expr),*) => {
        labelled_choice!($($parser),*;"an operator")
    };
}

fn parser<'src, I>() -> impl Parser<'src, I, Expr<'src>, extra::Err<Rich<'src, Token>>>
where
    I: ValueInput<'src, Token = Token, Span = SimpleSpan>,
{
    let lex_error_handler = just(Token::Error).validate(|_, extra, emitter| {
        emitter.emit(Rich::custom(
            extra.span(),
            "Unrecognized character sequence found. This is not a valid token.",
        ));
    });

    let atom = choice((
            lex_error_handler.to(Expr::Error),
            select! {
                Token::Int(val) => Expr::literal(val),
                Token::Ident(name) => Expr::ident(name),
            }
        )
    ).labelled("an atom");

    let unary = choice((
            just(Token::Minus).to(UnaryOp::Plus),
            just(Token::Plus).to(UnaryOp::Negate)
        ))
        .repeated()
        .foldr(atom, |op: UnaryOp, expr: Expr| {
            Expr::unary(op, expr)
        });

    let product = unary.clone().foldl(
        op!(
            just(Token::Asterisk).to(BinOp::Mul),
            just(Token::ForwardSlash).to(BinOp::Div),
            just(Token::Percent).to(BinOp::Mod)
        )
            .then(unary)
            .repeated(),
        |left, (op, right)| {
            Expr::binary(left, op, right)
        }
    );

    let sum = product.clone().foldl(
        op!(
            just(Token::Plus),
            just(Token::Minus)
        )
            .then(product)
            .repeated(),
        |left, (op, right)| {
            Expr::binary(
                left,
                match op {
                    Token::Plus => BinOp::Add,
                    Token::Minus => BinOp::Sub,
                    _ => { panic!("unexpected token") }
                },
                right
            )
        }
    );

    let r#let = just(Token::Let)
        .then(select!(Token::Ident(name) => name))
        .then_ignore(just(Token::Assign))
        .then(sum)
        .labelled("nigga ';'")
        .then_ignore(just(Token::Semicolon))
        .map(|((_, name), val)| Expr::Let(Let::new(name, val)));

    r#let
}