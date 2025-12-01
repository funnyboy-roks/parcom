use std::collections::HashMap;

use parcom::{
    PResult, Parser,
    com::{delimited, list, or, seq},
    par::{char, matches, tag},
};

#[derive(Debug)]
pub enum JsonValue {
    Null,
    Bool(bool),
    String(String),
    Array(Vec<JsonValue>),
    Object(HashMap<String, JsonValue>),
}

struct JsonValueParser;

impl JsonValueParser {
    fn parse_string<'a>() -> impl Parser<'a, Output = String> {
        delimited(char('"'), matches(|c| c != '"'), char('"')).map(|s| s.into())
    }
}

impl<'a> Parser<'a> for JsonValueParser {
    type Output = JsonValue;

    fn parse(&self, input: &'a str) -> PResult<Self::Output, &'a str> {
        or((
            tag("null").map(|_| JsonValue::Null),
            tag("true").map(|_| JsonValue::Bool(true)),
            tag("false").map(|_| JsonValue::Bool(false)),
            Self::parse_string().map(JsonValue::String),
            delimited(char('['), list(char(','), JsonValueParser), char(']')).map(JsonValue::Array),
            delimited(
                char('{'),
                list(
                    char(','),
                    seq((Self::parse_string(), char(':'), JsonValueParser)),
                ),
                char('}'),
            )
            .map(|a| JsonValue::Object(a.into_iter().map(|(k, _, v)| (k, v)).collect())),
        ))
        .parse(input)
    }
}

fn main() {
    // dbg!(JsonValueParser.parse("null")).unwrap();
    // dbg!(JsonValueParser.parse("true")).unwrap();
    // dbg!(JsonValueParser.parse("false")).unwrap();
    // dbg!(JsonValueParser.parse("\"hello world\"")).unwrap();
    dbg!(JsonValueParser.parse(r#"{"hello":"world","foo":["bar",true,false,null,"baz"]}"#))
        .unwrap();
}
