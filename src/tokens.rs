use std::fmt::{Display, Formatter};
use chumsky::combinator::To;
use logos::Logos;

// 1. Define your Tokens using Logos
#[derive(Logos, Clone, Debug, PartialEq)]
#[logos(skip r"[ \t\n\f]+")] // Automatically skip whitespace
pub enum Token {
    #[token("let")]
    Let,
    #[token("=")]
    Assign,
    #[token(";")]
    Semicolon,
    #[token("+")]
    Plus,
    #[token("-")]
    Minus,
    #[token("*")]
    Asterisk,
    #[token("/")]
    ForwardSlash,
    #[token("%")]
    Percent,


    #[regex("[a-zA-Z_][a-zA-Z0-9_]*", |lex| lex.slice().to_string())]
    Ident(String),

    #[regex("[0-9]+", |lex| lex.slice().parse::<i64>().unwrap())]
    Int(i64),

    // Fallback error token for bad lexing characters
    Error,
}

impl Display for Token {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        match self {
            Token::Let => f.write_str("let"),
            Token::Assign => f.write_str("="),
            Token::Semicolon => f.write_str(";"),
            Token::Plus => f.write_str("+"),
            Token::Minus => f.write_str("-"),
            Token::Asterisk => f.write_str("*"),
            Token::ForwardSlash => f.write_str("/"),
            Token::Percent => f.write_str("%"),
            Token::Ident(name) => f.write_str(format!("ident({})", name).as_str()),
            Token::Int(num) => f.write_str(format!("int({})", num).as_str()),
            Token::Error => f.write_str("ERROR"),
        }
    }
}