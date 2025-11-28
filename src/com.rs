use std::marker::PhantomData;

use crate::{PResult, Parser};

pub fn repeat0<'a, T>(parser: impl Parser<'a, T>) -> impl Parser<'a, Vec<T>> {
    repeat::<0, _>(parser)
}

pub fn repeat1<'a, T>(parser: impl Parser<'a, T>) -> impl Parser<'a, Vec<T>> {
    repeat::<1, _>(parser)
}

pub fn repeat<'a, const N: usize, T>(parser: impl Parser<'a, T>) -> impl Parser<'a, Vec<T>> {
    struct Repeat<const N: usize, P, T>(P, PhantomData<T>);

    impl<'a, const N: usize, P, T> Parser<'a, Vec<T>> for Repeat<N, P, T>
    where
        P: Parser<'a, T>,
    {
        fn parse(&self, input: &'a str) -> PResult<Vec<T>, &'a str> {
            let mut out = Vec::new();
            let mut rest: &str = input;
            while let Ok((value, nrest)) = self.0.parse(rest) {
                out.push(value);
                rest = nrest;
            }
            if out.len() < N {
                Err(format!(
                    "Expected at least {} items, found {}",
                    N,
                    out.len()
                ))
            } else {
                Ok((out, rest))
            }
        }
    }

    Repeat::<N, _, _>(parser, PhantomData)
}

pub fn optional<'a, T>(parser: impl Parser<'a, T>) -> impl Parser<'a, Option<T>> {
    struct Optional<P>(P);

    impl<'a, P, T> Parser<'a, Option<T>> for Optional<P>
    where
        P: Parser<'a, T>,
    {
        fn parse(&self, input: &'a str) -> PResult<Option<T>, &'a str> {
            if let Ok((t, rest)) = self.0.parse(input) {
                Ok((Some(t), rest))
            } else {
                Ok((None, input))
            }
        }
    }

    Optional(parser)
}

pub struct Seq<P>(P);

pub trait Parsers<T> {}

macro_rules! impl_seq {
    ($($parser: ident => $var: ident),+$(,)?) => {
        impl<'a, $($parser),+, $($var),+> Parser<'a, ($($var,)+)> for Seq<($($parser,)+)>
        where
            $($parser: Parser<'a, $var>),+
        {
            #[allow(non_snake_case)]
            fn parse(&self, input: &'a str) -> PResult<($($var,)+), &'a str> {
                let rest = input;
                let ($($var,)+) = &self.0;
                $(let ($var, rest) = $var.parse(rest)?;)+
                Ok((($($var,)+), rest))
            }
        }

        impl<'a, $($parser),+, $($var),+> Parsers<($($var,)+)> for ($($parser,)+)
        where
            $($parser: Parser<'a, $var>),+
        {
        }
    };
}

impl_seq! { PA => A }
impl_seq! { PA => A, PB => B }
impl_seq! { PA => A, PB => B, PC => C }
impl_seq! { PA => A, PB => B, PC => C, PD => D }
impl_seq! { PA => A, PB => B, PC => C, PD => D, PE => E }
impl_seq! { PA => A, PB => B, PC => C, PD => D, PE => E, PF => F }
impl_seq! { PA => A, PB => B, PC => C, PD => D, PE => E, PF => F, PG => G }
impl_seq! { PA => A, PB => B, PC => C, PD => D, PE => E, PF => F, PG => G, PH => H }
impl_seq! { PA => A, PB => B, PC => C, PD => D, PE => E, PF => F, PG => G, PH => H, PI => I }
impl_seq! { PA => A, PB => B, PC => C, PD => D, PE => E, PF => F, PG => G, PH => H, PI => I, PJ => J }
impl_seq! { PA => A, PB => B, PC => C, PD => D, PE => E, PF => F, PG => G, PH => H, PI => I, PJ => J, PK => K }
impl_seq! { PA => A, PB => B, PC => C, PD => D, PE => E, PF => F, PG => G, PH => H, PI => I, PJ => J, PK => K, PL => L }

pub fn seq<'a, P, T>(parser: P) -> impl Parser<'a, T>
where
    P: Parsers<T>,
    Seq<P>: Parser<'a, T>,
{
    Seq(parser)
}
