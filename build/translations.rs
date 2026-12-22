//! Finds missing translations. `build.rs` stops the build for each one, and `tests/translations.rs`
//! tests the search itself.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};

use serde_json::Value;

pub type Messages = BTreeMap<String, Value>;

/// Each missing or wrong translation of the application in `root`.
pub fn check(root: &Path, page_groups: &[&str], framework_errors: &[(&str, &str)]) -> Vec<String> {
    let languages = root.join("resources/lang");
    let english = match read_messages(&languages.join("en.json")) {
        Ok(english) => english,
        Err(problem) => return vec![problem],
    };
    let relative = |path: &Path| path.strip_prefix(root).unwrap_or(path).display().to_string();
    let mut found = Vec::new();

    // A folder holds `validation.json`, which the package checks against its own texts.
    for path in files(&languages) {
        if path.parent() != Some(&languages) || path.extension().is_none_or(|extension| extension != "json") {
            continue;
        }

        match read_messages(&path) {
            Ok(other) => {
                let name = relative(&path);
                found.extend(
                    differences(&english, &other)
                        .into_iter()
                        .map(|problem| format!("{name}: {problem}")),
                );
            }
            Err(problem) => found.push(problem),
        }
    }

    for directory in ["src", "resources/js"] {
        for path in files(&root.join(directory)) {
            let extension = path.extension().and_then(|extension| extension.to_str());
            let rust = extension == Some("rs");
            // `lang.ts` defines the client functions.
            let page = matches!(extension, Some("ts" | "tsx")) && !path.ends_with("resources/js/lang.ts");

            if !rust && !page {
                continue;
            }

            let name = relative(&path);
            let source = fs::read_to_string(&path).unwrap();
            found.extend(problems(&name, &source, &english));

            if page {
                found.extend(unshared(&name, &source, page_groups));
            } else {
                found.extend(
                    form_keys(&source)
                        .into_iter()
                        .collect::<BTreeSet<_>>()
                        .into_iter()
                        .filter(|key| !english.contains_key(key))
                        .map(|key| format!("{name}: a form needs `{key}` in en.json")),
                );
            }
        }
    }

    found.extend(
        framework_errors
            .iter()
            .map(|(rule, _)| format!("validation.{rule}"))
            .filter(|key| !english.contains_key(key))
            .map(|key| format!("the framework needs `{key}` in en.json")),
    );

    found
}

pub fn read_messages(path: &Path) -> Result<Messages, String> {
    fs::read_to_string(path)
        .map_err(|error| error.to_string())
        .and_then(|text| serde_json::from_str(&text).map_err(|error| error.to_string()))
        .map_err(|error| format!("{}: {error}", path.display()))
}

/// Each file in a folder and in its folders, in a fixed order.
pub fn files(directory: &Path) -> Vec<PathBuf> {
    let mut entries: Vec<PathBuf> = fs::read_dir(directory)
        .unwrap()
        .map(|entry| entry.unwrap().path())
        .collect();
    entries.sort();

    entries
        .into_iter()
        .flat_map(|path| if path.is_dir() { files(&path) } else { vec![path] })
        .collect()
}

/// The `:name` placeholders of a text, or of the forms of a plural text.
fn placeholders(message: &Value) -> BTreeSet<&str> {
    match message {
        Value::String(text) => text
            .split(':')
            .skip(1)
            .map(|after| {
                let end = after.find(|c: char| !c.is_ascii_alphanumeric() && c != '_');

                &after[..end.unwrap_or(after.len())]
            })
            .filter(|name| name.starts_with(|c: char| c.is_ascii_lowercase()))
            .collect(),
        Value::Object(forms) => forms.values().flat_map(placeholders).collect(),
        _ => BTreeSet::new(),
    }
}

/// Keys that one file lacks, and texts whose placeholders differ.
pub fn differences(english: &Messages, other: &Messages) -> Vec<String> {
    english
        .keys()
        .chain(other.keys())
        .collect::<BTreeSet<_>>()
        .into_iter()
        .filter_map(|key| match (english.get(key), other.get(key)) {
            (Some(source), Some(translation)) => (source.is_object() != translation.is_object()
                || placeholders(source) != placeholders(translation))
            .then(|| format!("`{key}` does not match the English text")),
            (Some(_), None) => Some(format!("`{key}` is missing")),
            _ => Some(format!("`{key}` is not in en.json")),
        })
        .collect()
}

/// Translation calls that name a missing key, or pass other parameters than the text has.
pub fn problems(file: &str, source: &str, english: &Messages) -> Vec<String> {
    // The function, the position of its parameters, and whether it chooses a plural form.
    let functions: &[(&str, Option<usize>, bool)] = if file.ends_with(".rs") {
        &[
            ("trans", None, false),
            ("trans_with", Some(1), false),
            ("trans_choice", Some(2), true),
        ]
    } else {
        &[("t", Some(1), false), ("tc", Some(2), true)]
    };
    let mut found = Vec::new();

    for &(function, position, plural) in functions {
        for arguments in calls(source, function) {
            let Some(key) = arguments.first().and_then(|argument| literal(argument)) else {
                found.push(format!("{file}: `{function}` needs a literal key"));
                continue;
            };
            let Some(message) = english.get(key) else {
                found.push(format!("{file}: `{key}` is not in en.json"));
                continue;
            };

            if message.is_object() != plural {
                found.push(format!("{file}: `{function}` is the wrong function for `{key}`"));
                continue;
            }

            let mut passed = position
                .and_then(|position| arguments.get(position))
                .map_or_else(BTreeSet::new, |list| parameter_names(list));
            let mut expected = placeholders(message);

            if plural {
                passed.remove("count");
                expected.remove("count");
            }

            if passed != expected {
                found.push(format!(
                    "{file}: `{key}` has the parameters {expected:?}, but the call passes {passed:?}"
                ));
            }
        }
    }

    found
}

/// Page calls for a key in a group that pages do not get.
fn unshared(file: &str, source: &str, page_groups: &[&str]) -> Vec<String> {
    ["t", "tc"]
        .into_iter()
        .flat_map(|function| calls(source, function))
        .filter_map(|arguments| literal(arguments.first()?))
        .filter(|key| !page_groups.contains(&key.split('.').next().unwrap_or(key)))
        .map(|key| format!("{file}: add the group of `{key}` to PAGE_TEXT_GROUPS"))
        .collect()
}

/// The texts that the forms in a file need: a name for each field, and a message for each rule and
/// for the type of each field.
pub fn form_keys(source: &str) -> Vec<String> {
    let mut keys = Vec::new();

    for marker in ["#[laravel::input]", "#[laravel::query]"] {
        for (at, _) in source.match_indices(marker) {
            let Some((_, body)) = source[at..].split_once('{') else {
                continue;
            };
            let body = body.split_once("\n}").map_or(body, |(body, _)| body);
            // The lines since the last field. A long attribute spans more than one.
            let mut attributes = String::new();

            for line in body.lines().map(str::trim) {
                let field = line.strip_prefix("pub ").and_then(|field| field.split_once(':'));
                let Some((name, kind)) = field else {
                    attributes.push_str(line);
                    continue;
                };

                keys.push(format!("validation.attributes.{name}"));
                for arguments in calls(&attributes, "validate") {
                    keys.extend(arguments.iter().flat_map(|rule| rule_keys(rule)));
                }
                keys.push(type_key(kind.trim().trim_end_matches(',')));
                attributes.clear();
            }
        }
    }

    keys
}

fn rule_keys(rule: &str) -> Vec<String> {
    let name = rule.split('(').next().unwrap_or(rule);
    // `password` stands for the rules that `PasswordRule` sets in `src/app.rs`.
    let names: &[&str] = match name {
        "password" => &[
            "min_length",
            "max_length",
            "max_bytes",
            "password_letters",
            "password_mixed_case",
            "password_numbers",
        ],
        _ => &[name],
    };

    names.iter().map(|name| format!("validation.{name}")).collect()
}

fn type_key(kind: &str) -> String {
    let kind = kind
        .strip_prefix("Option<")
        .and_then(|inner| inner.strip_suffix('>'))
        .unwrap_or(kind);
    let name = match kind {
        "String" | "Password" => "string",
        "bool" => "boolean",
        "u8" | "u16" | "u32" | "u64" | "i8" | "i16" | "i32" | "i64" => "integer",
        "f32" | "f64" => "numeric",
        _ => panic!("add the message for the type `{kind}` to `type_key` in build/translations.rs"),
    };

    format!("validation.{name}")
}

/// The arguments of each `function(...)` call.
fn calls<'a>(source: &'a str, function: &str) -> Vec<Vec<&'a str>> {
    let opening = format!("{function}(");

    source
        .match_indices(&opening)
        .filter(|(at, _)| !source[..*at].ends_with(|c: char| c.is_alphanumeric() || c == '_'))
        .map(|(at, _)| list_items(&source[at + opening.len()..]))
        .collect()
}

/// Splits a list at its top-level commas, up to the bracket that closes it.
fn list_items(source: &str) -> Vec<&str> {
    let (mut depth, mut start, mut quote, mut escaped) = (0, 0, None, false);
    let mut items = Vec::new();

    for (at, c) in source.char_indices() {
        if let Some(open) = quote {
            if c == open && !escaped {
                quote = None;
            }

            escaped = c == '\\' && !escaped;
            continue;
        }

        match c {
            '\'' | '"' | '`' => quote = Some(c),
            '(' | '[' | '{' => depth += 1,
            ')' | ']' | '}' if depth == 0 => {
                items.push(&source[start..at]);
                break;
            }
            ')' | ']' | '}' => depth -= 1,
            ',' if depth == 0 => {
                items.push(&source[start..at]);
                start = at + 1;
            }
            _ => {}
        }
    }

    items
        .into_iter()
        .map(str::trim)
        .filter(|item| !item.is_empty())
        .collect()
}

fn literal(argument: &str) -> Option<&str> {
    ['\'', '"']
        .into_iter()
        .find_map(|quote| argument.strip_prefix(quote)?.strip_suffix(quote))
}

/// The names in `{ a: 1, b }` or in `&[("a", &1), ("b", &b)]`.
fn parameter_names(list: &str) -> BTreeSet<&str> {
    if list == "()" {
        return BTreeSet::new();
    }

    let Some(open) = list.find(['{', '[']) else {
        return BTreeSet::from([list]);
    };

    list_items(&list[open + 1..])
        .into_iter()
        .map(|item| match item.strip_prefix('(') {
            Some(pair) => list_items(pair).first().and_then(|name| literal(name)).unwrap_or(item),
            None => item.split(':').next().unwrap_or(item).trim(),
        })
        .collect()
}
