use crate::parser::ParseError;
use crate::tokens::Token;
use logos::Span;
use std::collections::VecDeque;

pub type SpannedToken<'src> = (Token<'src>, Span);

pub struct TokenIter<'src, I> {
    prev: Option<SpannedToken<'src>>,
    current: Option<SpannedToken<'src>>,
    look_ahead: VecDeque<SpannedToken<'src>>,
    look_ahead_amount: usize,
    token_iter: I,
}

impl<'src, I> TokenIter<'src, I>
where
    I: Iterator<Item = SpannedToken<'src>>,
{
    pub fn new(token_iter: I, look_ahead_amount: usize) -> Self {
        let mut this = Self {
            prev: None,
            current: None,
            look_ahead: VecDeque::with_capacity(look_ahead_amount + 1),
            look_ahead_amount,
            token_iter,
        };
        this.fill();
        this
    }

    fn fill(&mut self) {
        while self.look_ahead.len() < self.look_ahead_amount {
            match self.token_iter.next() {
                Some(tok) => self.look_ahead.push_back(tok),
                None => break,
            }
        }
    }
    
    
    ///  Checks if the next token is what is expected, when it is returns the span of that token, otherwise returns UnexpectedToken error
    /// 
    /// # Arguments 
    /// 
    /// * `expected`: The token expected to be there
    /// 
    /// returns: Result<Range<usize>, ParseError> 
    /// 
    /// # Examples 
    /// 
    /// ```
    /// // TODO: add examples
    /// ```
    pub fn expect(&mut self, expected: Token<'src>) -> Result<Span, ParseError<'src>> {
        let next_token = self.next();
        
        match next_token {
            Some((token, span)) => {
                if token == expected {
                    Ok(span)
                } else {
                    Err(ParseError::UnexpectedToken { expected, found: token, span })
                }
            }
            None => Err(ParseError::UnexpectedEOF)
        }
    }

    pub fn previous(&self) -> Option<&SpannedToken<'src>> {
        self.prev.as_ref()
    }

    pub fn current(&self) -> Option<&SpannedToken<'src>> {
        self.current.as_ref()
    }

    pub fn peek_next(&self) -> Option<&SpannedToken<'src>> {
        self.peek(0)
    }

    pub fn peek(&self, amount: usize) -> Option<&SpannedToken<'src>> {
        self.look_ahead.get(amount)
    }

    pub fn match_token(&mut self, tokens: &[Token]) -> bool {
        if let Some((token, _)) = self.peek_next() {
            tokens.contains(&token)
        } else {
            false
        }
    }
}

impl<'src, I> Iterator for TokenIter<'src, I>
where
    I: Iterator<Item = SpannedToken<'src>>,
{
    type Item = SpannedToken<'src>;

    fn next(&mut self) -> Option<Self::Item> {
        let consumed = self.look_ahead.pop_front()?;
        self.fill();
        self.prev = self.current.replace(consumed.clone());
        Some(consumed)
    }
}

pub trait TokenIterExt<'src>: Iterator<Item = SpannedToken<'src>> + Sized {
    fn token_iter(self, look_ahead_amount: usize) -> TokenIter<'src, Self> {
        TokenIter::new(self, look_ahead_amount)
    }
}

impl<'src, I: Iterator<Item = SpannedToken<'src>>> TokenIterExt<'src> for I {}
