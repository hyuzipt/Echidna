//! Knows what single words mean.

/// How sure it is that a word describes the release.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    /// Always about the release: 1080p, BluRay, x264.
    Release,
    /// Only next to other release words: WEB, Dual, CR.
    Maybe,
    /// Only after an episode or year: END, Final, Canon Cut.
    Status,
    Title,
}

const RELEASE: &[&str] = &[
    // where it's from
    "bd",
    "bdrip",
    "bdremux",
    "bdmv",
    "bluray",
    "blu-ray",
    "bdbox",
    "brrip",
    "dvd",
    "dvdrip",
    "dvd-r",
    "dvd5",
    "dvd9",
    "webrip",
    "web-rip",
    "web-dl",
    "webdl",
    "hdtv",
    "hdtvrip",
    "tvrip",
    "hdrip",
    "vhsrip",
    "remux",
    // picture
    "4k",
    "uhd",
    "x264",
    "x265",
    "x.264",
    "x.265",
    "h264",
    "h265",
    "h.264",
    "h.265",
    "hevc",
    "avc",
    "av1",
    "vp9",
    "xvid",
    "divx",
    "10bit",
    "10-bit",
    "10bits",
    "8bit",
    "8-bit",
    "hi10",
    "hi10p",
    "hi444pp",
    "hi444",
    "yuv420p10",
    "hdr",
    "hdr10",
    "hdr10+",
    "ma10p",
    "main10",
    // sound
    "aac",
    "flac",
    "ac3",
    "eac3",
    "e-ac-3",
    "ddp",
    "dts",
    "dts-hd",
    "dts-es",
    "truehd",
    "mp3",
    "lpcm",
    "dd+",
    "dualaudio",
    "dual-audio",
    "multi-audio",
    "2ch",
    "5.1ch",
    // subtitles
    "multisub",
    "multisubs",
    "multi-sub",
    "multi-subs",
    "vostfr",
    "softsub",
    "softsubs",
    "hardsub",
    "hardsubs",
    "eng-sub",
    "engsub",
    "engsubs",
    "eng-subs",
    "subbed",
    "dubbed",
    "english-dub",
];

const MAYBE: &[&str] = &[
    "web",
    "opus",
    "vorbis",
    "atmos",
    "dd",
    "dv",
    "sdr",
    "hd",
    "fhd",
    "sd",
    "hq",
    "pcm",
    "dual",
    "audio",
    "multi",
    "multiple",
    "subtitle",
    "subtitles",
    "sub",
    "subs",
    "dub",
    "raw",
    "raws",
    "eng",
    "english",
    "jpn",
    "jap",
    "japanese",
    "ita",
    "fre",
    "french",
    "ger",
    "german",
    "spa",
    "spanish",
    "vf",
    "cr",
    "amzn",
    "nf",
    "dsnp",
    "hulu",
    "funi",
    "hidive",
    "hidi",
    "adn",
    "abema",
    "baha",
    "bilibili",
    "b-global",
    "remastered",
    "remaster",
    "repack",
    "proper",
    "rerip",
    "uncensored",
    "uncut",
    "censored",
    "unrated",
    "extended",
    "batch",
    "bits",
    "bit",
    "internal",
    "limited",
    "10",
    "tv",
    "10bit",
];

const STATUS: &[&str] = &["end", "fin", "final", "complete", "canon", "cut", "director's", "directors", "of"];

pub fn kind(word: &str) -> Kind {
    let w = clean(word);
    if resolution(&w).is_some() || RELEASE.contains(&w.as_str()) {
        return Kind::Release;
    }
    // FLAC2.0, DDP5.1, Opus2.0
    let sound = w.trim_end_matches(|c: char| c.is_ascii_digit() || c == '.');
    if sound.len() < w.len()
        && matches!(
            sound,
            "aac" | "flac" | "ddp" | "dd" | "dd+" | "ac3" | "eac" | "opus" | "dts" | "truehd" | "lpcm" | "dts-hd"
        )
    {
        return Kind::Release;
    }
    if MAYBE.contains(&w.as_str()) || version(&w) {
        return Kind::Maybe;
    }
    if STATUS.contains(&w.as_str()) {
        return Kind::Status;
    }
    Kind::Title
}

/// Like `kind`, but sees x264 in "x264-Group" too.
pub fn kind_with_group(word: &str) -> Kind {
    match (kind(word), word.rsplit_once('-')) {
        (Kind::Title, Some((left, _))) if !left.is_empty() => match kind(left) {
            Kind::Release => Kind::Release,
            _ if matches!(left, "264" | "265") => Kind::Maybe,
            _ => Kind::Title,
        },
        (k, _) => k,
    }
}

/// Lower case, without punctuation around it.
pub fn clean(word: &str) -> String {
    word.trim_matches(|c: char| matches!(c, ',' | '.' | ':' | ';' | '(' | ')' | '\'' | '"'))
        .to_lowercase()
}

fn digits(s: &str) -> bool {
    !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit())
}

/// v2
pub fn version(w: &str) -> bool {
    w.strip_prefix(['v', 'V']).is_some_and(|n| n.len() <= 2 && digits(n))
}

pub fn resolution(word: &str) -> Option<String> {
    let w = clean(word);
    if w == "4k" || w == "uhd" {
        return Some("2160p".into());
    }
    if let Some(n) = w.strip_suffix(['p', 'i']) {
        return ((3..=4).contains(&n.len()) && digits(n)).then(|| w.clone());
    }
    let (a, b) = w.split_once(['x', '×'])?;
    ((3..=4).contains(&a.len()) && (3..=4).contains(&b.len()) && digits(a) && digits(b)).then(|| format!("{b}p"))
}

/// Years a show can be from. Yamato 2199 isn't from 2199.
pub fn year(word: &str) -> Option<u32> {
    let y = if word.len() == 4 && digits(word) {
        word.parse().ok()?
    } else {
        return None;
    };
    (1950..=2035).contains(&y).then_some(y)
}

pub fn checksum(word: &str) -> bool {
    word.len() == 8 && word.bytes().all(|b| b.is_ascii_hexdigit())
}

/// An episode number and how it was written.
#[derive(Debug, Clone, PartialEq)]
pub struct Number {
    pub text: String,
    /// Written with a zero in front, so it's surely an episode.
    pub padded: bool,
    pub decimal: bool,
    /// It has a version (05v2), so it's surely an episode.
    pub version: bool,
}

/// 5, 05, 05v2, 14.5, 01-02, 24END
pub fn number(word: &str) -> Option<Number> {
    let w = word.trim_matches([',', ':', ';', '.', '\'']).to_ascii_lowercase();
    let len = w.bytes().take_while(u8::is_ascii_digit).count();
    if !(1..=4).contains(&len) {
        return None;
    }
    let (whole, mut rest) = w.split_at(len);
    let mut n = Number {
        text: whole.trim_start_matches('0').to_string(),
        padded: len > 1 && whole.starts_with('0'),
        decimal: false,
        version: false,
    };
    if n.text.is_empty() {
        n.text.push('0');
    }
    if let Some(r) = rest.strip_prefix('.') {
        let d = r.bytes().take_while(u8::is_ascii_digit).count();
        if d == 0 || d > 2 {
            return None;
        }
        n.text = format!("{}.{}", n.text, &r[..d]);
        n.decimal = true;
        rest = &r[d..];
    }
    if let Some(r) = rest.strip_prefix('v') {
        let d = r.bytes().take_while(u8::is_ascii_digit).count();
        if d == 0 {
            return None;
        }
        n.version = true;
        rest = &r[d..];
    }
    // Half an episode: 09a
    if len > 1 && matches!(rest, "a" | "b") {
        rest = "";
    }
    // Several episodes: 01-02, but not 22-7 or 1-2.
    if let Some(r) = rest.strip_prefix(['-', '~']) {
        let last = r.split('v').next().unwrap_or(r);
        if len < 2 || last.len() < len || !digits(last) || last.parse::<u32>().ok()? <= whole.parse::<u32>().ok()? {
            return None;
        }
        rest = "";
    }
    matches!(rest, "" | "end" | "fin").then_some(n)
}

/// S01E05, 1x05 or S2: season, and the episode if it's there.
pub fn season_episode(word: &str) -> Option<(u32, Option<Number>)> {
    let w = word.trim_matches([',', ':', ';', '.']).to_ascii_lowercase();
    let (s, rest) = match w.strip_prefix('s') {
        Some(r) => r.split_at(r.bytes().take_while(u8::is_ascii_digit).count()),
        None => {
            let (s, e) = w.split_once('x')?;
            if !(1..=2).contains(&s.len()) || !digits(s) || s == "0" || e.bytes().take_while(u8::is_ascii_digit).count() < 2 {
                return None;
            }
            return Some((s.parse().ok()?, Some(number(e)?)));
        }
    };
    if !(1..=2).contains(&s.len()) {
        return None;
    }
    let season = s.parse().ok()?;
    if rest.is_empty() {
        return Some((season, None));
    }
    let e = rest
        .strip_prefix("ep")
        .or_else(|| rest.strip_prefix('e'))
        .or_else(|| rest.strip_prefix("-e"))?;
    // Several episodes: E01E02, E01-E02
    let end = e.find(['e', '-']).unwrap_or(e.len());
    Some((season, Some(number(&e[..end])?)))
}

/// Ep05, E05, #5 or 第5話
pub fn marked_episode(word: &str) -> Option<Number> {
    let w = word.trim_matches([',', ':', ';', '.']).to_lowercase();
    if let Some((n, 'e')) = counted(&w) {
        return number(&n.to_string());
    }
    for (mark, least) in [("episode", 1), ("eps", 1), ("ep", 1), ("e", 2), ("#", 1)] {
        if let Some(r) = w.strip_prefix(mark) {
            let r = r.trim_start_matches('.');
            if r.bytes().take_while(u8::is_ascii_digit).count() >= least {
                let end = r.find("-e").unwrap_or(r.len());
                return number(&r[..end]);
            }
        }
    }
    None
}

/// Words that say an episode number follows.
pub fn episode_word(word: &str) -> bool {
    matches!(
        clean(word).as_str(),
        "episode" | "ep" | "eps" | "episodio" | "episódio" | "capitulo" | "capítulo" | "folge" | "#"
    )
}

/// S01ED, NCOP1: an opening or ending, not an episode.
pub fn extra(word: &str) -> Option<Option<u32>> {
    let w = word.to_ascii_lowercase();
    let (season, rest) = match w.strip_prefix('s') {
        Some(r) if r.starts_with(|c: char| c.is_ascii_digit()) => {
            let n = r.bytes().take_while(u8::is_ascii_digit).count();
            (r[..n].parse().ok(), &r[n..])
        }
        _ => (None, w.as_str()),
    };
    let plain = rest.strip_prefix("nc");
    if season.is_none() && plain.is_none() {
        return None;
    }
    let rest = plain.unwrap_or(rest);
    let rest = rest.strip_prefix("op").or_else(|| rest.strip_prefix("ed"))?;
    let rest = rest.trim_start_matches(|c: char| c.is_ascii_digit());
    (rest.is_empty() || rest.len() == 1 || version(rest)).then_some(season)
}

/// 第5話 is (5, 'e') and 第2期 is (2, 's').
pub fn counted(word: &str) -> Option<(u32, char)> {
    let last = word.chars().next_back().filter(|&c| crate::split::is_counter(c))?;
    let n = word[..word.len() - last.len_utf8()].trim_start_matches('第');
    let n = if digits(n) { n.parse().ok()? } else { kanji(n)? };
    Some((n, if matches!(last, '期' | '季') { 's' } else { 'e' }))
}

/// 1 to 99
fn kanji(s: &str) -> Option<u32> {
    let one = |s: &str| "一二三四五六七八九".chars().position(|c| s.chars().eq([c])).map(|i| i as u32 + 1);
    match s.split_once('十') {
        None => one(s),
        Some((a, b)) => Some(if a.is_empty() { 10 } else { one(a)? * 10 } + if b.is_empty() { 0 } else { one(b)? }),
    }
}

/// 2nd, second
pub fn ordinal(word: &str) -> Option<u32> {
    let w = clean(word);
    const NAMES: &[&str] = &[
        "first", "second", "third", "fourth", "fifth", "sixth", "seventh", "eighth", "ninth", "tenth",
    ];
    if let Some(i) = NAMES.iter().position(|n| *n == w) {
        return Some(i as u32 + 1);
    }
    let n = ["st", "nd", "rd", "th"].iter().find_map(|e| w.strip_suffix(e))?;
    if n.len() <= 2 && digits(n) {
        n.parse().ok()
    } else {
        None
    }
}

pub fn season_word(word: &str) -> bool {
    matches!(clean(word).as_str(), "season" | "saison" | "temporada" | "staffel" | "cour")
}

/// Words that can follow the title and are never the end of one.
pub fn after_title(word: &str) -> bool {
    matches!(
        clean(word).as_str(),
        "hd" | "fhd" | "remaster" | "remastered" | "uncensored" | "uncut" | "dub" | "sub" | "subs" | "raw" | "raws" | "batch" | "multi"
    )
}

/// Chinese, which AniList doesn't know. Japanese has other letters too.
pub fn chinese(word: &str) -> bool {
    let han = |c: char| matches!(c, '\u{3400}'..='\u{9fff}');
    word.chars().any(han) && word.chars().all(|c| han(c) || !c.is_alphabetic())
}

/// A number after one of these belongs to the title: Movie 3, Kaiju No. 8.
pub fn keeps_number(word: &str) -> bool {
    matches!(
        clean(word).as_str(),
        "movie" | "film" | "no" | "part" | "vol" | "volume" | "gekijouban" | "chapter" | "the" | "type" | "act"
    )
}
