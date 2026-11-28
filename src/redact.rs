use regex::{Regex, RegexBuilder};
use crate::config::RuleConfig;

pub struct CompiledRule {
    pub name: String,
    pub regex: Regex,
    pub replace: String,
    pub literal: bool,
}

pub fn compile(rules: &[RuleConfig]) -> Vec<CompiledRule> {
    rules
        .iter()
        .filter(|r| !r.disabled)
        .filter_map(|r| {
            let pattern = if r.literal { regex::escape(&r.pattern) } else { r.pattern.clone() };
            match RegexBuilder::new(&pattern).case_insensitive(r.ignore_case).build() {
                Ok(regex) => Some(CompiledRule {
                    name: r.name.clone(),
                    regex,
                    replace: r.replace.clone(),
                    literal: r.literal,
                }),
                Err(e) => {
                    tracing::error!("Rule '{}' skipped: {e}", r.name);
                    None
                }
            }
        })
        .collect()
}

pub fn redact(text: &str, rules: &[CompiledRule]) -> String {
    let mut out = text.to_string();
    for r in rules {
        out = if r.literal {
            r.regex.replace_all(&out, regex::NoExpand(&r.replace)).into_owned()
        } else {
            r.regex.replace_all(&out, r.replace.as_str()).into_owned()
        };
    }
    out
}