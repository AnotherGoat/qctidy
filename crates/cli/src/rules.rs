use std::collections::BTreeMap;
use std::io::{self, Write};
use std::process::ExitCode;

use anstream::{AutoStream, ColorChoice};
use anstyle::{AnsiColor, Color, Style};
use qctidy::{RuleCategory, RuleMetadata, fixer};
use serde::Serialize;

use crate::arguments::{OutputFormat, RulesArguments};
use crate::output;

const CATEGORY: Style = Style::new()
    .bold()
    .fg_color(Some(Color::Ansi(AnsiColor::Green)));
const CODE: Style = Style::new().fg_color(Some(Color::Ansi(AnsiColor::Cyan)));
const DESCRIPTION: Style = Style::new().dimmed();

/// Run the `rules` command.
pub(crate) fn run(arguments: &RulesArguments, color: ColorChoice) -> ExitCode {
    match arguments.output_format() {
        OutputFormat::Json => write_json(),
        OutputFormat::Human => write_human(color),
    }

    ExitCode::SUCCESS
}

fn write_human(color: ColorChoice) {
    let rules_by_category = group_rules();

    let code_width = rules_by_category
        .values()
        .flat_map(|entry| &entry.1)
        .map(|metadata| metadata.code().len())
        .max()
        .unwrap_or(0);

    let mut stdout = AutoStream::new(io::stdout(), color);

    for (index, (category_code, (category, rules))) in rules_by_category.into_iter().enumerate() {
        if index > 0 {
            let _blank_result = writeln!(stdout);
        }

        let _category_result = writeln!(
            stdout,
            "{}",
            output::paint(CATEGORY, &format!("{category_code} ({category})"))
        );

        for metadata in rules {
            let padded_code = format!("{:<code_width$}", metadata.code());

            let _rule_result = writeln!(
                stdout,
                "  {}  {}",
                output::paint(CODE, &padded_code),
                output::paint(DESCRIPTION, metadata.description()),
            );
        }
    }
}

fn write_json() {
    let report = json_report();
    let json = serde_json::to_string_pretty(&report).expect("rules report should serialize");

    let _json_result = writeln!(io::stdout(), "{json}");
}

/// Build the machine-readable report of the available rules.
pub(crate) fn json_report() -> JsonRulesReport {
    JsonRulesReport {
        categories: group_rules()
            .into_iter()
            .map(|(code, (category, rules))| JsonCategory {
                code,
                name: category.to_string(),
                rules: rules
                    .into_iter()
                    .map(|metadata| JsonRule {
                        code: metadata.code(),
                        name: metadata.name(),
                        description: metadata.description(),
                    })
                    .collect(),
            })
            .collect(),
    }
}

fn group_rules() -> BTreeMap<&'static str, (RuleCategory, Vec<RuleMetadata>)> {
    let mut rules_by_category: BTreeMap<&'static str, (RuleCategory, Vec<RuleMetadata>)> =
        BTreeMap::new();

    for metadata in fixer::default_rules() {
        let category = metadata.category();

        rules_by_category
            .entry(category.code())
            .or_insert_with(|| (category, Vec::new()))
            .1
            .push(metadata);
    }

    rules_by_category
}

/// Machine-readable report for the `rules` command.
#[derive(Debug, Serialize)]
pub(crate) struct JsonRulesReport {
    categories: Vec<JsonCategory>,
}

#[derive(Debug, Serialize)]
struct JsonCategory {
    code: &'static str,
    name: String,
    rules: Vec<JsonRule>,
}

#[derive(Debug, Serialize)]
struct JsonRule {
    code: &'static str,
    name: &'static str,
    description: &'static str,
}
