extern crate core;

mod ast;
mod operations;
mod print_ast;
mod generate_dll;
mod tokens;
mod parser;
mod token_iter;

use crate::parser::Parser;
use crate::print_ast::PrintAst;
use crate::token_iter::TokenIterExt;
use crate::tokens::Token;
use logos::Logos;
use std::iter::once;


fn main() {
    let src = include_str!("test.upl");

    let token_iter = Token::lexer(src)
        .spanned()
        .map(|(tok, span)| {
            match tok {
                Ok(t) => (t, span),
                Err(()) => (Token::Error, span.into()),
            }
        })
        .chain(once((Token::End, src.len()..src.len())))
        .token_iter(5);

    let mut parser = Parser::new(token_iter);

    let expr = parser.parse_stmt();

    match expr {
        Ok(output) => {
            PrintAst::print_stmt(&output);
        }
        Err(error) => {
            println!("{}", error);
        }
    }
}
