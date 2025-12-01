use crate::Parser;

pub fn tag<'a>(tag: &'a str) -> impl Parser<'a, Output = &'a str> {
    move |input: &'a str| {
        if let Some(rest) = input.strip_prefix(tag) {
            Ok((&input[..tag.len()], rest))
        } else {
            Err(format!("Expected {}", tag))
        }
    }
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

pub fn char<'a>(matcher: impl MatchChar) -> impl Parser<'a, Output = char> {
    move |input: &'a str| {
        if let Some(c) = input.chars().next() {
            if matcher.matches(c) {
                Ok((c, &input[c.len_utf8()..]))
            } else {
                Err(format!("Unexpecterd char '{}'", c))
            }
        } else {
            Err("Unexpected EOF".to_string())
        }
    }
}

pub fn matches<'a>(matcher: impl MatchChar) -> impl Parser<'a, Output = &'a str> {
    move |input: &'a str| {
        let index = input.find(|c| !matcher.matches(c)).unwrap_or(input.len());
        Ok((&input[..index], &input[index..]))
    }
}

pub fn space0<'a>() -> impl Parser<'a, Output = &'a str> {
    matches(|c: char| c.is_whitespace())
}
