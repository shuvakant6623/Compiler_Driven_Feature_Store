use crate::lexer::token::Keyword;

pub fn lookup_keyword(keyword: &str) -> Option<Keyword> {
    match keyword {
        "FEATURE" | "FROM" | "JOIN" | "ON" => Some(Keyword::Structural),
        "WINDOW" | "GROUP_BY" | "AGGREGATION" | "FILTER" => Some(Keyword::Property),
        "SUM" | "COUNT" | "AVG" | "MIN" | "MAX" => Some(Keyword::Aggregation),
        "AND" | "OR" | "NOT" => Some(Keyword::Connector),
        _ => None,
    }
}
