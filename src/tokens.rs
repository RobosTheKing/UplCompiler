use std::fmt::{Display, Formatter};
use logos::Logos;

// 1. Define your Tokens using Logos
#[derive(Logos, Clone, Debug)]
#[logos(skip r"[ \t\n\f]+")] // Automatically skip whitespace
#[repr(u16)]
pub enum Token<'src> {
    #[token("=")]
    Equals,
    #[token(";")]
    Semicolon,
    #[token("+")]
    Plus,
    #[token("++")]
    PlusPlus,
    #[token("-")]
    Minus,
    #[token("--")]
    MinusMinus,
    #[token("*")]
    Asterisk,
    #[token("/")]
    ForwardSlash,
    #[token("%")]
    Percent,

    #[token("(")]
    OpenParen,
    #[token(")")]
    CloseParen,
    #[token("[")]
    OpenBracket,
    #[token("]")]
    CloseBracket,
    #[token("{")]
    OpenBrace,
    #[token("}")]
    CloseBrace,

    #[token("let")]
    Let,
    #[token("true")]
    True,
    #[token("false")]
    False,
    #[token("if")]
    If,

    #[regex("[a-zA-Z_][a-zA-Z0-9_]*", |lex| lex.slice())]
    Ident(&'src str),

    #[regex("[0-9]+", |lex| lex.slice().parse::<i64>().unwrap())]
    Int(i64),

    /// Fallback error token for bad lexing characters
    Error,
    /// end of file
    End
}

impl<'src> PartialEq for Token<'src> {
    fn eq(&self, other: &Self) -> bool {
        core::mem::discriminant(self) == core::mem::discriminant(other)
    }
}

impl<'src> Eq for Token<'src> {}

impl<'src> Display for Token<'src> {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        let text = match self {
            Token::Let => "let",
            Token::Equals => "=",
            Token::Semicolon => ";",
            Token::Plus => "+",
            Token::Minus => "-",
            Token::Asterisk => "*",
            Token::ForwardSlash => "/",
            Token::Percent => "%",
            Token::Error => "ERROR",
            Token::OpenParen => "(",
            Token::CloseParen => ")",
            Token::OpenBracket => "[",
            Token::CloseBracket => "]",
            Token::OpenBrace => "{",
            Token::CloseBrace => "}",
            Token::End => "end of file",
            Token::Int(num) => return write!(f, "int({})", num),
            Token::Ident(name) => return write!(f, "ident({})", name),
            Token::PlusPlus => "++",
            Token::MinusMinus => "--",
            Token::True => "true",
            Token::False => "false",
            Token::If => "if",
        };
        f.write_str(text)
    }
}