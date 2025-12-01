use crate::Parser;

mod sealed {
    pub trait Sealed {}
}

pub fn repeat0<'a, T>(parser: impl Parser<'a, Output = T>) -> impl Parser<'a, Output = Vec<T>> {
    repeat::<0, _>(parser)
}

pub fn repeat1<'a, T>(parser: impl Parser<'a, Output = T>) -> impl Parser<'a, Output = Vec<T>> {
    repeat::<1, _>(parser)
}

pub fn repeat<'a, const N: usize, T>(
    parser: impl Parser<'a, Output = T>,
) -> impl Parser<'a, Output = Vec<T>> {
    move |input| {
        let mut out = Vec::new();
        let mut rest: &str = input;
        while let Ok((value, nrest)) = parser.parse(rest) {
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

pub fn optional<'a, T>(parser: impl Parser<'a, Output = T>) -> impl Parser<'a, Output = Option<T>> {
    move |input| {
        if let Ok((t, rest)) = parser.parse(input) {
            Ok((Some(t), rest))
        } else {
            Ok((None, input))
        }
    }
}

pub fn left<'a, L>(
    left: impl Parser<'a, Output = L>,
    right: impl Parser<'a>,
) -> impl Parser<'a, Output = L> {
    move |input| {
        let (left, rest) = left.parse(input)?;
        let (_, rest) = right.parse(rest)?;
        Ok((left, rest))
    }
}

pub fn right<'a, R>(
    left: impl Parser<'a>,
    right: impl Parser<'a, Output = R>,
) -> impl Parser<'a, Output = R> {
    move |input| {
        let (_, rest) = left.parse(input)?;
        let (right, rest) = right.parse(rest)?;
        Ok((right, rest))
    }
}

pub fn delimited<'a, M>(
    l: impl Parser<'a>,
    m: impl Parser<'a, Output = M>,
    r: impl Parser<'a>,
) -> impl Parser<'a, Output = M> {
    right(l, left(m, r))
}

pub fn list<'a, T>(
    separator: impl Parser<'a>,
    value: impl Parser<'a, Output = T>,
) -> impl Parser<'a, Output = Vec<T>> {
    move |input| {
        let mut out = Vec::new();
        let mut rest: &str = input;
        loop {
            #[allow(clippy::collapsible_else_if)]
            if out.is_empty() {
                if let Ok((value, nrest)) = value.parse(rest) {
                    out.push(value);
                    rest = nrest;
                } else {
                    break;
                }
            } else {
                if let Ok((_, nrest)) = separator.parse(rest) {
                    let (value, nrest) = value.parse(nrest)?;
                    out.push(value);
                    rest = nrest;
                } else {
                    break;
                }
            }
        }
        Ok((out, rest))
    }
}

mod seq_impl {
    use super::sealed::Sealed;
    use crate::{PResult, Parser};

    pub struct Seq<P>(pub(crate) P);
    pub trait Parsers<T>: Sealed {}

    macro_rules! impl_seq {
        ($($parser: ident => $var: ident),+$(,)?) => {
            impl<'a, $($parser),+, $($var),+> Parser<'a> for Seq<($($parser,)+)>
            where
                $($parser: Parser<'a, Output = $var>),+
            {
                type Output = ($($var,)+);

                #[allow(non_snake_case)]
                fn parse(&self, input: &'a str) -> PResult<($($var,)+), &'a str> {
                    let rest = input;
                    let ($($var,)+) = &self.0;
                    $(let ($var, rest) = $var.parse(rest)?;)+
                    Ok((($($var,)+), rest))
                }
            }

            impl<'a, $($parser),+> Sealed for ($($parser,)+)
            where
                $($parser: Parser<'a>),+
            {}

            impl<'a, $($parser),+, $($var),+> Parsers<($($var,)+)> for ($($parser,)+)
            where
                $($parser: Parser<'a, Output = $var>),+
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
}

pub fn seq<'a, P, T>(parser: P) -> impl Parser<'a, Output = T>
where
    P: seq_impl::Parsers<T>,
    seq_impl::Seq<P>: Parser<'a, Output = T>,
{
    seq_impl::Seq(parser)
}

mod or_impl {
    use super::sealed::Sealed;
    use crate::{PResult, Parser};

    pub struct Or<P>(pub(crate) P);
    pub trait Parsers<T>: Sealed {}

    macro_rules! impl_or {
        ($($parser: ident),+$(,)?) => {
            impl<'a, T, $($parser),+> Parser<'a> for Or<($($parser,)+)>
            where
                $($parser: Parser<'a, Output = T>),+
            {
                type Output = T;

                #[allow(non_snake_case)]
                fn parse(&self, input: &'a str) -> PResult<Self::Output, &'a str> {
                    let ($($parser,)+) = &self.0;
                    $(
                        if let Ok(v) = $parser.parse(input) {
                            return Ok(v)
                        }
                    )+
                    Err(format!("Expected value"))
                }
            }

            impl<'a, T, $($parser),+> Parsers<T> for ($($parser,)+)
            where
                $($parser: Parser<'a, Output = T>),+
            {
            }
        };
    }

    impl_or! { A }
    impl_or! { A, B }
    impl_or! { A, B, C }
    impl_or! { A, B, C, D }
    impl_or! { A, B, C, D, E }
    impl_or! { A, B, C, D, E, F }
    impl_or! { A, B, C, D, E, F, G }
    impl_or! { A, B, C, D, E, F, G, H }
    impl_or! { A, B, C, D, E, F, G, H, I }
    impl_or! { A, B, C, D, E, F, G, H, I, J }
    impl_or! { A, B, C, D, E, F, G, H, I, J, K }
    impl_or! { A, B, C, D, E, F, G, H, I, J, K, L }
}

pub fn or<'a, P, T>(parser: P) -> impl Parser<'a, Output = T>
where
    P: or_impl::Parsers<T>,
    or_impl::Or<P>: Parser<'a, Output = T>,
{
    or_impl::Or(parser)
}
