//! Puts the parts of a file name together.

use crate::split::{split, split_text, stem, Bracket, Token};
use crate::words::{self, Kind, Number};
use crate::Parsed;

#[derive(Debug, Clone, Copy, PartialEq)]
enum Inside {
    Release,
    Checksum,
    Year(u32),
    Season(u32),
    Number,
    /// A Japanese quote: the episode's title.
    Quote,
    /// The group, the title or a part of it.
    Text,
}

fn inside(b: &Bracket) -> Inside {
    if b.open == '「' {
        return Inside::Quote;
    }
    let Some(first) = b.words.first() else { return Inside::Release };
    if b.words.len() == 1 {
        if words::checksum(first) {
            return Inside::Checksum;
        }
        if let Some(y) = words::year(first) {
            return Inside::Year(y);
        }
        if words::number(first).is_some()
            || words::marked_episode(first).is_some()
            || matches!(words::season_episode(first), Some((_, Some(_))))
        {
            return Inside::Number;
        }
    }
    if let [n, of, last] = b.words.as_slice() {
        if words::clean(of) == "of" && words::number(n).is_some() && words::number(last).is_some() {
            return Inside::Number;
        }
    }
    let list: Vec<Token> = b.words.iter().cloned().map(Token::Word).collect();
    if let Some((n, len)) = season_at(&list, 0) {
        if len == list.len() {
            return Inside::Season(n);
        }
    }
    let kinds = || b.words.iter().map(|w| words::kind(w));
    if kinds().any(|k| k == Kind::Release) || kinds().all(|k| k != Kind::Title) {
        return Inside::Release;
    }
    Inside::Text
}

fn is_text_bracket(t: &Token) -> bool {
    matches!(t, Token::Bracket(b) if b.open == '[' && inside(b) == Inside::Text)
}

fn word(t: Option<&Token>) -> Option<&str> {
    match t {
        Some(Token::Word(w)) => Some(w),
        _ => None,
    }
}

/// The season written at `i` and how many words it takes.
fn season_at(tokens: &[Token], i: usize) -> Option<(u32, usize)> {
    let w = word(tokens.get(i))?;
    let next = word(tokens.get(i + 1));
    if let Some((n, 's')) = words::counted(w) {
        return Some((n, 1));
    }
    if w.starts_with(['s', 'S']) {
        if let Some((n, None)) = words::season_episode(w) {
            return Some((n, 1));
        }
    }
    if words::season_word(w) {
        let n = words::number(next?).filter(|n| !n.decimal)?.text.parse().ok()?;
        return (n < 100).then_some((n, 2));
    }
    match next {
        Some(s) if words::season_word(s) => Some((words::ordinal(w)?, 2)),
        _ => None,
    }
}

/// Where the episode is: tokens from `start` up to `end`. An opening or
/// ending has no number.
struct Found {
    start: usize,
    end: usize,
    number: Option<Number>,
}

struct Reader<'a> {
    tokens: &'a [Token],
    season: Vec<bool>,
    /// The first release word: the title ends here at the latest.
    limit: usize,
}

impl Reader<'_> {
    fn word(&self, i: usize) -> Option<&str> {
        word(self.tokens.get(i))
    }

    fn is_dash(&self, i: usize) -> bool {
        matches!(self.tokens.get(i), Some(Token::Dash))
    }

    /// Probably a word of the title.
    fn is_text(&self, i: usize) -> bool {
        self.word(i).is_some() && !self.season[i]
    }

    /// The title can also be in a bracket.
    fn text_before(&self, i: usize) -> bool {
        (0..i).any(|j| self.is_text(j) || is_text_bracket(&self.tokens[j]))
    }

    /// Nothing but a dash, a bracket, a release word or the end comes next.
    fn ends_at(&self, i: usize) -> bool {
        i >= self.limit || self.word(i).is_none_or(|w| words::kind_with_group(w) != Kind::Title)
    }

    fn episode_number(&self, i: usize) -> Option<Number> {
        // 1999 is a year, not an episode (no shit)
        let n = words::number(self.word(i).filter(|_| !self.season[i])?)?;
        (n.padded || n.text.split('.').next()?.parse::<u32>().ok()? < 1900).then_some(n)
    }

    // there are like 500 ways to write "episode 5" and i hate every single one
    /// Tries the obvious ones first (S01E05), then random numbers last
    fn find(&self, season: &mut Option<u32>) -> Option<Found> {
        let all = 0..self.tokens.len();
        let one = |i: usize, number| {
            Some(Found {
                start: i,
                end: i + 1,
                number,
            })
        };

        // S01E05, 1x05, NCOP
        for i in all.clone() {
            let w = match &self.tokens[i] {
                Token::Word(w) => w,
                Token::Bracket(b) if b.words.len() == 1 && b.open != '「' => &b.words[0],
                _ => continue,
            };
            if let Some((s, Some(n))) = words::season_episode(w) {
                *season = Some(s);
                return one(i, Some(n));
            }
            if let Some(s) = words::extra(w) {
                *season = s.or(*season);
                return one(i, None);
            }
        }
        // Episode 5, Ep05, #5, 第5話
        for i in all.clone() {
            let w = match &self.tokens[i] {
                Token::Word(w) => w,
                Token::Bracket(b) if b.words.len() == 1 && b.open != '「' => &b.words[0],
                _ => continue,
            };
            if let Some(n) = words::marked_episode(w) {
                return one(i, Some(n));
            }
            if words::episode_word(w) {
                if let Some(n) = self.episode_number(i + 1) {
                    return Some(Found {
                        start: i,
                        end: i + 2,
                        number: Some(n),
                    });
                }
            }
            // S2 E7
            if i > 0 && self.season[i - 1] {
                if let Some(n) = w.strip_prefix(['e', 'E']).and_then(words::number) {
                    return one(i, Some(n));
                }
            }
        }
        // Show - 05
        let after_dash = |i: &usize| {
            let i = *i;
            i > 0 && (self.is_dash(i - 1) || self.word(i - 1).is_some_and(|w| w.ends_with('-'))) && self.text_or_bracket_before(i - 1)
        };
        let dashed: Vec<(usize, Number)> = all
            .clone()
            .filter(after_dash)
            .filter_map(|i| Some((i, self.episode_number(i)?)))
            .collect();
        for before_limit in [true, false] {
            let list = || dashed.iter().filter(|(i, _)| (*i < self.limit) == before_limit);
            // "Show - 05 - 100 Ways to Die": the last one with nothing after it.
            let best = list().rfind(|(i, _)| self.ends_at(i + 1)).or_else(|| list().next());
            if let Some((i, n)) = best {
                return one(*i, Some(n.clone()));
            }
        }
        // [05]
        let bracket = |open: fn(char) -> bool| {
            all.clone().find_map(|i| match &self.tokens[i] {
                Token::Bracket(b) if open(b.open) && inside(b) == Inside::Number => Some((i, words::number(&b.words[0])?)),
                _ => None,
            })
        };
        if let Some((i, n)) = bracket(|c| c != '(') {
            return one(i, Some(n));
        }
        // Show 05
        let stop = (0..self.limit)
            .find(|&i| matches!(self.tokens[i], Token::Bracket(_)) && self.text_before(i))
            .unwrap_or(self.limit);
        if let Some(i) = (0..stop).rev().find(|&i| self.is_text(i)) {
            let title_number = i > 0 && self.word(i - 1).is_some_and(words::keeps_number);
            if let Some(n) = self
                .episode_number(i)
                .filter(|n| !title_number && (!n.decimal || n.padded || n.text.len() > 3))
            {
                if self.text_before(i) {
                    return one(i, Some(n));
                }
            }
            // Show-05
            if let Some((left, right)) = self.word(i).and_then(|w| w.rsplit_once('-')) {
                if let Some(n) = words::number(right).filter(|_| right.len() > 1 && left.ends_with(char::is_alphabetic)) {
                    if n.padded || !self.text_before(i) {
                        return one(i, Some(n));
                    }
                }
            }
        }
        if let Some((i, n)) = bracket(|c| c == '(') {
            return one(i, Some(n));
        }
        // Show 05 The Title
        for i in 1..stop {
            if let Some(n) = self
                .episode_number(i)
                .filter(|n| (n.padded && n.text.len() < 3 || n.version) && self.text_before(i))
            {
                if !self.word(i - 1).is_some_and(words::keeps_number) {
                    return one(i, Some(n));
                }
            }
        }
        // 05 - Show, 05. Show, 05 Show
        let first = self.word(0)?;
        let n = self.episode_number(0)?;
        if self.is_dash(1) || first.ends_with('.') || n.padded {
            return one(0, Some(n));
        }
        None
    }

    fn text_or_bracket_before(&self, i: usize) -> bool {
        self.text_before(i) || (0..i).any(|j| matches!(self.tokens[j], Token::Bracket(_))) || i == 0
    }
}

/// The first release word that has a title in front of it, and the vague
/// ones right before it.
fn release_start(tokens: &[Token]) -> usize {
    let is = |i: usize, k: Kind| word(tokens.get(i)).is_some_and(|w| words::kind_with_group(w) == k);
    // H 264
    let codec = |i: usize| {
        word(tokens.get(i)).is_some_and(|w| w.eq_ignore_ascii_case("h") || w.eq_ignore_ascii_case("x"))
            && word(tokens.get(i + 1)).is_some_and(|w| w.starts_with("264") || w.starts_with("265"))
    };
    let first = tokens.iter().position(|t| matches!(t, Token::Word(_))).unwrap_or(0);
    let start = (first + 1..tokens.len())
        .find(|&i| is(i, Kind::Release) || codec(i))
        .unwrap_or(tokens.len());
    let mut limit = start;
    if start < tokens.len() {
        while limit > first + 1 && is(limit - 1, Kind::Maybe) {
            limit -= 1;
        }
    }
    // "05 END" and "2021 Final" are over at the number, "Gintama The Final" isn't.
    let mut i = limit;
    while i > first + 1 && (is(i - 1, Kind::Status) || is(i - 1, Kind::Maybe)) {
        i -= 1;
    }
    if i < limit
        && i > first
        && word(tokens.get(i - 1)).is_some_and(|w| words::number(w).is_some() || matches!(words::season_episode(w), Some((_, Some(_)))))
    {
        limit = i;
    }
    limit
}

// just name ur files normally i'm begging u
fn read_tokens(tokens: &[Token]) -> Parsed {
    let mut out = Parsed::default();
    let mut r = Reader {
        tokens,
        season: vec![false; tokens.len()],
        limit: release_start(tokens),
    };

    let mut i = 0;
    while i < tokens.len() {
        let found = match &tokens[i] {
            Token::Bracket(b) => match inside(b) {
                Inside::Season(n) => Some((n, 1)),
                _ => None,
            },
            _ if i < r.limit && r.text_before(i) => season_at(tokens, i),
            _ => None,
        };
        match found {
            Some((n, len)) => {
                out.season = out.season.or(Some(n));
                r.season[i..i + len].fill(true);
                i += len;
            }
            None => i += 1,
        }
    }

    let found = r.find(&mut out.season);
    let mut from = 0;
    let mut to = r.limit;
    if let Some(f) = &found {
        out.episode = f.number.as_ref().map(|n| n.text.clone());
        if r.text_before(f.start) || f.start > 0 && !matches!(tokens[0], Token::Word(_)) {
            to = to.min(f.start);
        } else if f.number.is_some() && words::number(r.word(f.start).unwrap_or("")).is_some() {
            from = f.end; // 05 - Show
        } else {
            to = to.min(f.start);
        }
    }
    // Show-05
    let stuck = found
        .as_ref()
        .and_then(|f| r.word(f.start))
        .filter(|w| words::number(w).is_none())
        .and_then(|w| w.rsplit_once('-'));
    let stuck = stuck.filter(|(left, right)| {
        words::number(right).is_some()
            && words::season_episode(left).is_none()
            && words::marked_episode(left).is_none()
            && left.ends_with(char::is_alphabetic)
    });

    // The title: words, and brackets with one word like (Not).
    let mut title: Vec<&str> = Vec::new();
    for i in from..to {
        match &tokens[i] {
            _ if r.season[i] => {}
            Token::Word(w) => title.push(w),
            Token::Dash => {
                if title.last().is_some_and(|l| *l != "-") {
                    title.push("-");
                }
            }
            Token::Bracket(b) if title.is_empty() => {
                if let Inside::Year(y) = inside(b) {
                    out.year = Some(y);
                }
            }
            Token::Bracket(b) => match inside(b) {
                Inside::Text if b.open == '(' && b.words.len() == 1 && (found.is_some() || (i + 1..to).any(|j| r.is_text(j))) => {
                    title.push(&b.text);
                }
                Inside::Text | Inside::Season(_) => {}
                Inside::Year(y) => {
                    out.year = Some(y);
                    break;
                }
                _ => break,
            },
        }
    }
    if let Some((left, _)) = stuck {
        title.push(left);
    }
    trim_dashes(&mut title);
    while title.len() > 1 && title.last().is_some_and(|w| words::after_title(w)) {
        title.pop();
        trim_dashes(&mut title);
    }
    // "膽大黨 Dandadan": the same title twice
    let chinese = title.iter().take_while(|w| words::chinese(w)).count();
    if title[chinese..]
        .first()
        .is_some_and(|w| w.starts_with(|c: char| c.is_ascii_alphabetic()))
        && title[chinese..].iter().all(|w| w.is_ascii())
    {
        title.drain(..chinese);
    }
    if let [first @ .., last] = title.as_slice() {
        if let Some(y) = words::year(last).filter(|_| !first.is_empty()) {
            out.year = out.year.or(Some(y));
            title.pop();
            trim_dashes(&mut title);
        }
    }
    if out.year.is_none() {
        out.year = tokens.iter().find_map(|t| match t {
            Token::Bracket(b) => match inside(b) {
                Inside::Year(y) => Some(y),
                _ => None,
            },
            _ => None,
        });
    }
    out.title = title
        .iter()
        .map(|w| if from > 0 { w.trim_start_matches('.') } else { w })
        .collect::<Vec<_>>()
        .join(" ")
        .trim_matches([' ', ',', ':'])
        .to_string();

    if let Some(f) = found.filter(|f| from == 0 && f.number.is_some()) {
        out.episode_title = episode_title(&r, f.end);
    }
    out
}

fn trim_dashes(title: &mut Vec<&str>) {
    while title.last() == Some(&"-") {
        title.pop();
    }
}

fn episode_title(r: &Reader, start: usize) -> String {
    let mut list: Vec<&str> = Vec::new();
    let mut i = start;
    // "- 011 -" is the number counted over all seasons, "of 25" how many there are.
    if r.is_dash(i) && r.episode_number(i + 1).is_some() && r.is_dash(i + 2) {
        i += 2;
    }
    if r.word(i) == Some("of") && r.episode_number(i + 1).is_some() {
        i += 2;
    }
    while i < r.tokens.len() {
        match &r.tokens[i] {
            Token::Bracket(b) if b.open == '「' => return b.text.clone(),
            Token::Bracket(b) if b.open == '(' && b.words.len() == 1 && inside(b) == Inside::Number && list.is_empty() => {}
            Token::Word(w) if i < r.limit => list.push(w),
            Token::Dash if i < r.limit => {
                if !list.is_empty() {
                    list.push("-");
                }
            }
            _ => break,
        }
        i += 1;
    }
    trim_dashes(&mut list);
    if list.iter().all(|w| words::kind(w) != Kind::Title) {
        return String::new();
    }
    list.join(" ")
}

pub fn read(name: &str) -> Parsed {
    let mut tokens = split(stem(name));
    // random shit in front of the group: "37 [Group] Show"
    if let [Token::Word(_), group, Token::Word(w), ..] = tokens.as_slice() {
        if is_text_bracket(group) && words::number(w).is_none() {
            tokens.remove(0);
        }
    }

    // [Group] in front, but not in [Title][05]
    let group = match tokens.as_slice() {
        [Token::Bracket(_), Token::Bracket(n), ..] if inside(n) == Inside::Number => None,
        [Token::Bracket(b), _, ..] if inside(b) == Inside::Text => Some(b),
        _ => None,
    };
    let body = &tokens[group.is_some() as usize..];
    let mut out = read_tokens(body);
    let mut group = group.map(|b| b.text.clone());

    // [Group][Title][05]: the title is in a bracket too.
    if out.title.is_empty() {
        let is_text = |t: &Token| matches!(t, Token::Bracket(b) if inside(b) == Inside::Text);
        // Of [膽大黨][Dandadan][05] the second one
        let before_episode = body
            .iter()
            .take_while(|t| !matches!(t, Token::Bracket(b) if inside(b) == Inside::Number));
        let latin = before_episode
            .enumerate()
            .filter(|(_, t)| is_text(t))
            .find(|(_, t)| matches!(t, Token::Bracket(b) if !b.words.iter().any(|w| words::chinese(w))));
        let opened = match latin.map(|(i, _)| i).or_else(|| body.iter().position(is_text)) {
            Some(i) => Some((body, i)),
            None if group.take().is_some() => Some((&tokens[..], 0)), // [Title] - 05
            None => None,
        };
        if let Some((list, i)) = opened {
            if let Token::Bracket(b) = &list[i] {
                let mut flat = list[..i].to_vec();
                split_text(&b.text, &mut flat);
                flat.extend_from_slice(&list[i + 1..]);
                out = read_tokens(&flat);
            }
        }
    }

    out.group = group.unwrap_or_else(|| group_at_end(&tokens, &out));
    out.resolution = tokens
        .iter()
        .find_map(|t| match t {
            Token::Word(w) => w.split('-').find_map(words::resolution),
            Token::Bracket(b) => b.words.iter().flat_map(|w| w.split('-')).find_map(words::resolution),
            Token::Dash => None,
        })
        .unwrap_or_default();
    out
}

/// x264-Group, [1080p] - Group, [Group] at the end or (1080p x265 Group)
fn group_at_end(tokens: &[Token], out: &Parsed) -> String {
    let release = |t: &Token| match t {
        Token::Word(w) => words::kind_with_group(w) == Kind::Release || w.starts_with("264-") || w.starts_with("265-"),
        Token::Bracket(b) => matches!(inside(b), Inside::Release),
        Token::Dash => false,
    };
    let Some(first) = tokens.iter().position(release) else {
        return String::new();
    };
    let after = &tokens[first..];
    for (i, t) in after.iter().enumerate().rev() {
        match t {
            Token::Word(w) => {
                if i > 0 && matches!(after[i - 1], Token::Dash) || w.starts_with('-') {
                    return w.trim_start_matches('-').to_string();
                }
                if let Some((_, g)) = w
                    .rsplit_once('-')
                    .filter(|(_, g)| !g.is_empty() && words::kind(w) == Kind::Title && words::kind(g) == Kind::Title)
                {
                    return g.to_string();
                }
            }
            Token::Bracket(b) if inside(b) == Inside::Text && b.text != out.title && b.open != '(' => return b.text.clone(),
            _ => {}
        }
    }
    // The last word in the last bracket
    let last = after.iter().rev().find_map(|t| match t {
        Token::Bracket(b) if inside(b) == Inside::Release => b.words.last(),
        _ => None,
    });
    last.filter(|w| words::kind(w) == Kind::Title && words::number(w).is_none())
        .cloned()
        .unwrap_or_default()
}
