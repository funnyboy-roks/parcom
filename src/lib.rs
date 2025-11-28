pub mod com;
pub mod par;

type PResult<T, Rest> = Result<(T, Rest), String>;

pub trait Parser<'a, T>: Sized {
    // fn parse<'a, 'b: 'a>(&'b self, input: &'a str) -> PResult<T, &'a str>;
    fn parse(&self, input: &'a str) -> PResult<T, &'a str>;
}

impl<'a, T, P> Parser<'a, T> for &P
where
    P: Parser<'a, T>,
{
    fn parse(&self, input: &'a str) -> PResult<T, &'a str> {
        (*self).parse(input)
    }
}

impl<'a, T> Parser<'a, T> for fn(&'a str) -> PResult<T, &'a str> {
    fn parse(&self, input: &'a str) -> PResult<T, &'a str> {
        self(input)
    }
}

#[test]
fn test_fn() {
    use com::*;
    use par::*;

    // let _ = dbg!(tag("world").parse("hello world"));
    // let _ = dbg!(tag("hi").parse("hihihihi"));
    // let _ = dbg!(optional(tag("hi")).parse("hello world"));
    let _ = dbg!(seq((tag("hello"), tag("world"))).parse("helloworld"));
}
