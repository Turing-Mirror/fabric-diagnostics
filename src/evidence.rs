use crate::{Evidence, Operation};

/// Normalized matching text is separate from Detail.text, which always stays verbatim.
pub(crate) struct FailureText {
    lines: Vec<String>,
}

impl FailureText {
    pub fn new(e: &Evidence) -> Self {
        let scoped = current_stage_lines(e);
        let recovered = crate::rules::faiss::recovered_lines(&scoped);
        let lines = scoped
            .into_iter()
            .enumerate()
            .filter_map(|(i, line)| {
                if recovered[i] || is_metadata(&line) {
                    None
                } else {
                    Some(line)
                }
            })
            .collect();
        Self { lines }
    }

    pub fn has(&self, needle: &str) -> bool {
        self.lines.iter().any(|line| bounded(line, needle))
    }

    pub fn any(&self, needles: &[&str]) -> bool {
        needles.iter().any(|needle| self.has(needle))
    }

    pub fn exception(&self, expected: &str) -> bool {
        self.lines.iter().any(|line| {
            let head = line.split_once(':').map_or(line.as_str(), |(head, _)| head);
            let head = head.trim().strip_prefix("[error] ").unwrap_or(head.trim());
            head == expected || head.rsplit('.').next() == Some(expected)
        })
    }

    pub fn os_error(&self, e: &Evidence) -> Option<i32> {
        e.os_error.or_else(|| {
            self.number(&["winerror", "os error"])
                .and_then(|n| i32::try_from(n).ok())
        })
    }

    pub fn http_status(&self, e: &Evidence) -> Option<u16> {
        e.http_status.or_else(|| {
            self.number(&["http status", "status", "http"])
                .and_then(|n| u16::try_from(n).ok())
        })
    }

    fn number(&self, prefixes: &[&str]) -> Option<u32> {
        for line in &self.lines {
            for prefix in prefixes {
                for (at, _) in line.match_indices(prefix) {
                    if !boundary_before(line, at) {
                        continue;
                    }
                    let rest = &line[at + prefix.len()..];
                    if !rest.starts_with([' ', ':', '=']) {
                        continue;
                    }
                    let rest = rest.trim_start_matches([' ', ':', '=']);
                    let digits = rest.bytes().take_while(u8::is_ascii_digit).count();
                    if digits == 0 {
                        continue;
                    }
                    let suffix = &rest[digits..];
                    if suffix.chars().next().is_some_and(word)
                        || (suffix.starts_with('.')
                            && suffix.as_bytes().get(1).is_some_and(u8::is_ascii_digit))
                    {
                        continue;
                    }
                    if let Ok(number) = rest[..digits].parse() {
                        return Some(number);
                    }
                }
            }
        }
        None
    }
}

fn current_stage_lines(e: &Evidence) -> Vec<String> {
    if let (Some(stage), Some(text_stage)) = (&e.stage, &e.context.text_stage) {
        if !stage.eq_ignore_ascii_case(text_stage) {
            return Vec::new();
        }
    }
    let mut stage_matches = true;
    let mut lines = Vec::new();
    for line in e.text.lines() {
        let mut line = line.trim();
        if let Some(rest) = line.strip_prefix("[stage=") {
            if let Some((stage, remainder)) = rest.split_once(']') {
                stage_matches = e
                    .stage
                    .as_deref()
                    .is_none_or(|expected| expected.eq_ignore_ascii_case(stage));
                line = remainder.trim();
            }
        }
        if stage_matches && !line.is_empty() {
            lines.push(line.to_ascii_lowercase());
        }
    }
    lines
}

fn is_metadata(line: &str) -> bool {
    [
        "info:",
        "info ",
        "[info]",
        "warning:",
        "warning ",
        "[warning]",
        "debug:",
        "[debug]",
        "[warn]",
        "warn:",
        "filename:",
        "filename=",
        "path:",
        "path=",
        "input:",
        "input=",
        "user input:",
        "request:",
        "parameters:",
        "context:",
        "file \"",
        "raise ",
        "assert ",
        "print(",
        "return ",
        "if ",
        "traceback (",
    ]
    .iter()
    .any(|prefix| line.starts_with(prefix))
        || line.starts_with('"')
        || line.starts_with('\'')
        || line.starts_with('/')
        || line.as_bytes().get(1) == Some(&b':')
}

fn word(c: char) -> bool {
    c.is_ascii_alphanumeric() || c == '_'
}

fn boundary_before(text: &str, at: usize) -> bool {
    text[..at].chars().next_back().is_none_or(|c| !word(c))
}

pub(crate) fn bounded(text: &str, needle: &str) -> bool {
    text.match_indices(needle).any(|(at, _)| {
        let first_is_word = needle.chars().next().is_some_and(word);
        let last_is_word = needle.chars().next_back().is_some_and(word);
        (!first_is_word || boundary_before(text, at))
            && (!last_is_word
                || text[at + needle.len()..]
                    .chars()
                    .next()
                    .is_none_or(|c| !word(c)))
    })
}

pub(crate) fn operation(e: &Evidence, op: Operation, stages: &[&str]) -> bool {
    match e.context.operation {
        Some(actual) => actual == op,
        None => e.stage_is(stages),
    }
}
