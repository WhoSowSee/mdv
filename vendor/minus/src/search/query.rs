use regex::{Regex, RegexBuilder};
use regex_syntax::ast::{self, Ast, ClassSetItem, Visitor, parse::Parser};
use std::convert::Infallible;

/// Ignores case for patterns with at least one literal and no uppercase literals.
pub(crate) fn compile_query(query: &str) -> Option<Regex> {
    let ast = Parser::new().parse(query).ok()?;
    let Ok(ignore_case) = ast::visit(&ast, LiteralCase::default());

    RegexBuilder::new(query)
        .case_insensitive(ignore_case)
        .build()
        .ok()
}

#[derive(Default)]
struct LiteralCase {
    has_literal: bool,
    has_uppercase: bool,
}

impl LiteralCase {
    const fn record(&mut self, c: char) {
        self.has_literal = true;
        self.has_uppercase |= c.is_uppercase();
    }
}

impl Visitor for LiteralCase {
    type Output = bool;
    type Err = Infallible;

    fn finish(self) -> Result<bool, Infallible> {
        Ok(self.has_literal && !self.has_uppercase)
    }

    fn visit_pre(&mut self, node: &Ast) -> Result<(), Infallible> {
        if let Ast::Literal(literal) = node {
            self.record(literal.c);
        }
        Ok(())
    }

    fn visit_class_set_item_pre(&mut self, item: &ClassSetItem) -> Result<(), Infallible> {
        match item {
            ClassSetItem::Literal(literal) => self.record(literal.c),
            ClassSetItem::Range(range) => {
                self.record(range.start.c);
                self.record(range.end.c);
            }
            _ => {}
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::compile_query;

    #[test]
    fn smart_case_distinguishes_literals_from_regex_syntax() {
        for (pattern, text, expected) in [
            ("ошибка42", "ОШИБКА42", true),
            ("ОшибКа", "Ошибка", false),
            (r"error\S*", "ERROR_23", true),
            (r"error\p{Letter}+", "ERRORabc", true),
            (r"(?P<Code>error)", "ERROR", true),
            (r"(?x)error # TODO", "ERROR", true),
            (r"error[A-z]", "ERRORA", false),
            (r"error[0-Z]", "ERRORA", false),
            (r"[a-z]", "A", true),
            (r"[A]bc", "abc", false),
            (r"\x45rror", "error", false),
            (r"\\S", r"\s", false),
            (r"\p{Lu}+", "hello", false),
            ("(?-i)error", "ERROR", false),
            ("(?i)Error", "ERROR", true),
            ("(?i:HTTP)error", "httpERROR", false),
        ] {
            let regex = compile_query(pattern).unwrap();
            assert_eq!(regex.is_match(text), expected, "{pattern} on {text}");
        }
    }

    #[test]
    fn rejects_incomplete_and_unknown_patterns() {
        for pattern in [r"[", r"\p{Invalid}"] {
            assert!(compile_query(pattern).is_none(), "{pattern}");
        }
    }
}
