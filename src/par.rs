use crate::{PResult, Parser};

pub fn tag<'a>(tag: &'a str) -> impl Parser<'a, &'a str> {
    struct Tag<'a>(&'a str);
    impl<'a> Parser<'a, &'a str> for Tag<'_> {
        fn parse(&self, input: &'a str) -> PResult<&'a str, &'a str> {
            if let Some(rest) = input.strip_prefix(self.0) {
                Ok((&input[..self.0.len()], rest))
            } else {
                Err(format!("Expected {}", self.0))
            }
        }
    }

    Tag(tag)
}

pub trait MatchChar {
    fn matches(&self, c: char) -> bool;
}

impl MatchChar for char {
    fn matches(&self, c: char) -> bool {
        c == *self
    }
}

impl<F> MatchChar for F
where
    F: Fn(char) -> bool,
{
    fn matches(&self, c: char) -> bool {
        self(c)
    }
}

pub fn char<'a>(c: impl MatchChar) -> impl Parser<'a, char> {
    struct Char<M>(M);
    impl<'a, M> Parser<'a, char> for Char<M>
    where
        M: MatchChar,
    {
        fn parse(&self, input: &'a str) -> PResult<char, &'a str> {
            if let Some(c) = input.chars().next() {
                if self.0.matches(c) {
                    Ok((c, &input[c.len_utf8()..]))
                } else {
                    Err(format!("Unexpecterd char '{}'", c))
                }
            } else {
                Err("Unexpected EOF".to_string())
            }
        }
    }

    Char(c)
}

pub fn matches<'a>(c: impl MatchChar) -> impl Parser<'a, &'a str> {
    struct Matches<M>(M);
    impl<'a, M> Parser<'a, &'a str> for Matches<M>
    where
        M: MatchChar,
    {
        fn parse(&self, input: &'a str) -> PResult<&'a str, &'a str> {
            let index = input.find(|c| !self.0.matches(c)).unwrap_or(input.len());
            Ok((&input[..index], &input[index..]))
        }
    }

    Matches(c)
}

pub fn space0<'a>() -> impl Parser<'a, &'a str> {
    matches(|c: char| c.is_whitespace())
}
