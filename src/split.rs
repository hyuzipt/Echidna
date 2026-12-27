//! Cuts a file name into words, dashes and brackets.

use crate::words::{self, Kind};

#[derive(Debug, Clone, PartialEq)]
pub enum Token {
    Word(String),
    /// A dash on its own, between two parts of the name.
    Dash,
    Bracket(Bracket),
}

#[derive(Debug, Clone, PartialEq)]
pub struct Bracket {
    /// The opening one: `[`, `(`, `{` or a Japanese quote.
    pub open: char,
    pub text: String,
    pub words: Vec<String>,
}

const EXTENSIONS: &[&str] = &[
    "mkv", "mp4", "avi", "m4v", "webm", "mov", "ts", "m2ts", "mts", "wmv", "ogm", "rmvb", "rm", "flv", "mpg", "mpeg", "vob", "divx", "3gp",
    "ass", "srt",
];

/// The name without its folder and extension.
pub fn stem(name: &str) -> &str {
    let name = name.rsplit(['/', '\\']).next().unwrap_or(name).trim();
    match name.rsplit_once('.') {
        Some((stem, ext)) if EXTENSIONS.contains(&ext.to_ascii_lowercase().as_str()) => stem,
        _ => name,
    }
}

/// Full width characters are the same as the normal ones.
fn normal(c: char) -> char {
    match c {
        '\u{3000}' | '\u{a0}' | '_' | '\t' => ' ',
        '【' => '[',
        '】' => ']',
        '『' => '「',
        '』' => '」',
        '–' | '—' | '−' => '-',
        '〜' => '~',
        '\u{ff01}'..='\u{ff5e}' => char::from_u32(c as u32 - 0xfee0).unwrap_or(c),
        _ => c,
    }
}

fn closing(open: char) -> Option<char> {
    match open {
        '[' => Some(']'),
        '(' => Some(')'),
        '{' => Some('}'),
        '「' => Some('」'),
        _ => None,
    }
}

pub fn split(stem: &str) -> Vec<Token> {
    let chars: Vec<char> = stem.chars().map(normal).collect();
    let mut tokens = Vec::new();
    let mut text = String::new();
    let mut i = 0;
    while i < chars.len() {
        let c = chars[i];
        let Some(close) = closing(c) else {
            // A closing bracket that was never opened only separates.
            text.push(if matches!(c, ']' | ')' | '}' | '」') { ' ' } else { c });
            i += 1;
            continue;
        };
        split_text(&text, &mut tokens);
        text.clear();
        // Up to the bracket that closes this one, or the end of the name.
        let mut depth = 1;
        let mut start = i + 1;
        while chars.get(start) == Some(&c) && !balanced(&chars[i..], c, close) {
            start += 1; // "[[Group]" opens one too many
        }
        i = start;
        while i < chars.len() {
            if chars[i] == c {
                depth += 1;
            } else if chars[i] == close {
                depth -= 1;
                if depth == 0 {
                    break;
                }
            }
            i += 1;
        }
        let inside: String = chars[start..i.min(chars.len())].iter().collect();
        i += 1;
        tokens.push(Token::Bracket(Bracket {
            open: c,
            words: bracket_words(&inside),
            text: inside.trim().to_string(),
        }));
    }
    split_text(&text, &mut tokens);
    tokens
}

/// Every bracket that opens also closes.
fn balanced(chars: &[char], open: char, close: char) -> bool {
    let count = |c| chars.iter().filter(|&&x| x == c).count();
    count(open) <= count(close)
}

fn bracket_words(text: &str) -> Vec<String> {
    let text: String = text
        .chars()
        .map(|c| if matches!(c, ',' | '|' | '/' | '+' | '&') { ' ' } else { c })
        .collect();
    let mut tokens = Vec::new();
    split_text(&text, &mut tokens);
    tokens
        .into_iter()
        .filter_map(|t| if let Token::Word(w) = t { Some(w) } else { None })
        .collect()
}

/// Cuts text without brackets into words and dashes.
pub fn split_text(text: &str, tokens: &mut Vec<Token>) {
    let chars: Vec<char> = text.trim().chars().collect();
    let dots_are_spaces = {
        let inner = |i: usize| i > 0 && i + 1 < chars.len() && chars[i - 1] != ' ' && chars[i + 1] != ' ';
        let dots = (0..chars.len()).filter(|&i| chars[i] == '.' && inner(i)).count();
        dots > chars.iter().filter(|&&c| c == ' ').count()
    };
    let mut word = String::new();
    for (i, &c) in chars.iter().enumerate() {
        if c == ' ' || c == '.' && dots_are_spaces && !keep_dot(&chars, i) {
            push(&mut word, tokens);
        } else {
            word.push(c);
        }
    }
    push(&mut word, tokens);
}

/// In a name that has dots instead of spaces, some dots are still dots:
/// 07.5, AAC2.0 and N.H.K.
fn keep_dot(chars: &[char], i: usize) -> bool {
    let at = |j: usize| chars.get(j).copied();
    let before = |n: usize| i.checked_sub(n).and_then(at);
    let letter = |c: Option<char>| c.is_some_and(|c| c.is_ascii_uppercase());
    let edge = |c: Option<char>| !c.is_some_and(char::is_alphanumeric);
    if before(1).is_some_and(|c| c.is_ascii_digit()) && at(i + 1).is_some_and(|c| c.is_ascii_digit()) {
        let digits = chars[..i].iter().rev().take_while(|c| c.is_ascii_digit()).count();
        let after = at(i + 2);
        return digits <= 3 && (edge(after) || after == Some('v'));
    }
    let single = letter(before(1)) && edge(before(2));
    let next_single = letter(at(i + 1)) && edge(at(i + 2));
    let after_acronym = before(2) == Some('.') && letter(before(3)) && edge(before(4));
    single && (next_single || after_acronym && edge(at(i + 1)))
}

fn push(word: &mut String, tokens: &mut Vec<Token>) {
    let w = std::mem::take(word);
    if w.is_empty() {
        return;
    }
    if w.chars().all(|c| c == '-') {
        tokens.push(Token::Dash);
        return;
    }
    // "Show -05"
    if let Some(rest) = w.strip_prefix('-') {
        if rest.starts_with(|c: char| c.is_ascii_digit()) && !tokens.is_empty() {
            tokens.push(Token::Dash);
            tokens.push(Token::Word(rest.to_string()));
            return;
        }
    }
    // "05.DVD" and "Show-ep1" are two words
    let glued = |(a, b): &(&str, &str)| {
        !a.is_empty()
            && words::kind(&w) != Kind::Release
            && (words::kind(b) == Kind::Release && w[a.len()..].starts_with('.') || marks_episode(b) && !marks_episode(a))
    };
    if let Some((a, b)) = w.rsplit_once(['.', '-']).filter(glued) {
        push(&mut a.to_string(), tokens);
        tokens.push(Token::Word(b.to_string()));
        return;
    }
    // "10 v2" is 10v2
    if words::version(&w) {
        if let Some(Token::Word(last)) = tokens.last_mut() {
            if words::number(last).is_some_and(|n| !n.version) {
                last.push_str(&w);
                return;
            }
        }
    }
    // 第05話 can be stuck to the words around it.
    if let Some((start, end)) = find_counter(&w) {
        for part in [&w[..start], &w[start..end], &w[end..]] {
            if !part.is_empty() {
                tokens.push(Token::Word(part.to_string()));
            }
        }
        return;
    }
    // OVA3 is OVA 3
    let low = w.to_ascii_lowercase();
    // S01P02 is S01 Part 2
    if let Some((s, p)) = low.split_once('p') {
        if matches!(words::season_episode(s), Some((_, None))) && s.starts_with('s') && words::number(p).is_some() {
            for part in [&w[..s.len()], "Part", p.trim_start_matches('0')] {
                tokens.push(Token::Word(part.to_string()));
            }
            return;
        }
    }
    for kind in ["ova", "oad", "ona", "sp"] {
        if low
            .strip_prefix(kind)
            .is_some_and(|n| !n.is_empty() && n.len() <= 2 && n.bytes().all(|b| b.is_ascii_digit()))
        {
            tokens.push(Token::Word(w[..kind.len()].to_string()));
            tokens.push(Token::Word(w[kind.len()..].to_string()));
            return;
        }
    }
    tokens.push(Token::Word(w));
}

/// S01E05 or ep05
fn marks_episode(w: &str) -> bool {
    matches!(words::season_episode(w), Some((_, Some(_)))) || words::marked_episode(w).is_some()
}

/// Where "第5話", "5話" or "第二季" is in a word.
fn find_counter(w: &str) -> Option<(usize, usize)> {
    let end = w.char_indices().find_map(|(i, c)| {
        let e = i + c.len_utf8();
        (is_counter(c) && counter_start(&w[..i]).is_some()).then_some(e)
    })?;
    let last = w[..end].char_indices().next_back()?.0;
    Some((counter_start(&w[..last])?, end))
}

pub fn is_counter(c: char) -> bool {
    matches!(c, '話' | '话' | '集' | '回' | '期' | '季')
}

fn counter_start(before: &str) -> Option<usize> {
    let number = |c: char| c.is_ascii_digit() || "一二三四五六七八九十".contains(c);
    let text = before.trim_end_matches(number);
    if text.len() == before.len() {
        return None;
    }
    if let Some(t) = text.strip_suffix('第') {
        return Some(t.len());
    }
    // Without 第 only a real number counts.
    before[text.len()..].starts_with(|c: char| c.is_ascii_digit()).then_some(text.len())
}
