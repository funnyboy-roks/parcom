pub mod com;
pub mod par;

pub type PResult<T, Rest> = Result<(T, Rest), String>;

pub trait Parser<'a>: Sized {
    type Output;

    // fn parse<'a, 'b: 'a>(&'b self, input: &'a str) -> PResult<T, &'a str>;
    fn parse(&self, input: &'a str) -> PResult<Self::Output, &'a str>;

    fn map<F, U>(self, f: F) -> impl Parser<'a, Output = U>
    where
        F: Fn(Self::Output) -> U,
    {
        struct Mapper<P, F>(P, F);

        impl<'a, P, F, U> Parser<'a> for Mapper<P, F>
        where
            P: Parser<'a>,
            F: Fn(P::Output) -> U,
        {
            type Output = U;

            fn parse(&self, input: &'a str) -> PResult<U, &'a str> {
                let (t, rest) = self.0.parse(input)?;
                Ok(((self.1)(t), rest))
            }
        }

        Mapper(self, f)
    }
}

impl<'a, F, T> Parser<'a> for F
where
    F: Fn(&'a str) -> PResult<T, &'a str>,
{
    type Output = T;

    fn parse(&self, input: &'a str) -> PResult<Self::Output, &'a str> {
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
    let _ = dbg!(delimited(tag("x"), matches('c'), tag("x")).parse("xacccccx"));
}
