use echidna::{parse, Parsed};

/// The list has a title, season, episode, year and file name on each line. It
/// explains itself.
const NAMES: &str = include_str!("names.txt");

fn plain(s: &str) -> String {
    s.chars().filter(|c| c.is_alphanumeric()).flat_map(char::to_lowercase).collect()
}

fn names() -> impl Iterator<Item = Vec<&'static str>> {
    NAMES
        .lines()
        .filter(|l| !l.is_empty() && !l.starts_with('#'))
        .map(|l| l.split('|').map(str::trim).collect())
}

#[test]
fn reads_every_name_in_the_list() {
    let mut wrong = Vec::new();
    for f in names() {
        let p = parse(f[4]);
        let got = (plain(&p.title), p.season, p.episode.unwrap_or_default(), p.year);
        let want = (plain(f[0]), f[1].parse().ok(), f[2].to_string(), f[3].parse().ok());
        if got != want {
            wrong.push(format!("{}\n  got  {got:?}\n  want {want:?}", f[4]));
        }
    }
    assert!(wrong.is_empty(), "\n{}", wrong.join("\n"));
}

#[test]
fn every_name_is_in_the_list_once() {
    let mut seen = std::collections::HashSet::new();
    for f in names() {
        assert_eq!(f.len(), 5, "{f:?}");
        assert!(seen.insert(f[4]), "{} is in the list twice", f[4]);
    }
}

#[test]
fn details() {
    for (name, group, resolution, episode_title) in [
        ("[Kumo] Show - 05 (1080p) [ABCD1234].mkv", "Kumo", "1080p", ""),
        (
            "Show.S01E03.Meowys.Whereabouts.1080p.CR.WEB-DL.AAC2.0.H.264-HOSHI.mkv",
            "HOSHI",
            "1080p",
            "Meowys Whereabouts",
        ),
        ("Show.S01E03.720p.WEB.x264-HOSHI.mkv", "HOSHI", "720p", ""),
        (
            "Show (1998) - S01E05 - Ballad of Fallen Angels (1080p BluRay x265 Hoshi).mkv",
            "Hoshi",
            "1080p",
            "Ballad of Fallen Angels",
        ),
        (
            "Show (2009) - S01E64 [Bluray-1080p][FLAC 2.0][x264]-Hoshi.mkv",
            "Hoshi",
            "1080p",
            "",
        ),
        (
            "Show (2023) - S01E11 - 011 - Winter in the North [WEBDL-1080p].mkv",
            "",
            "1080p",
            "Winter in the North",
        ),
        (
            "Show - S01E02v3 - (BD 1920x1080 HEVC 10-bit Opus) [Dual Audio] [Hoshi].mkv",
            "Hoshi",
            "1080p",
            "",
        ),
        ("Show - 10 [1080p] [Hoshi].mkv", "Hoshi", "1080p", ""),
        ("Show_Ep07_A_Reunion_[1080p,BluRay,x264]_-_HOSHI.mkv", "HOSHI", "1080p", "A Reunion"),
        ("[Kumo] Show - 05 of 25 [720p].mkv", "Kumo", "720p", ""),
        ("[Kumo] Show - 24 END [4K].mkv", "Kumo", "2160p", ""),
        ("ショー 第05話「死者の幻影」.mp4", "", "", "死者の幻影"),
        ("Show - 02 - 100 Ways to Die.mkv", "", "", "100 Ways to Die"),
        ("naruto 5.mp4", "", "", ""),
    ] {
        let p = parse(name);
        assert_eq!(
            (p.group.as_str(), p.resolution.as_str(), p.episode_title.as_str()),
            (group, resolution, episode_title),
            "{name}"
        );
    }
}

#[test]
fn openings_are_not_episodes() {
    for name in [
        "Show.S01EDv12.1080p.BluRay-HOSHI.mkv",
        "Show.S01NCEDv1.BluRay.mkv",
        "[Kumo] Show - NCOP1 [BD].mkv",
        "[Kumo] Show S01 - NCED [BD].mkv",
    ] {
        let p = parse(name);
        assert_eq!((p.title.as_str(), p.episode), ("Show", None), "{name}");
    }
}

#[test]
fn folders_are_ignored() {
    assert_eq!(parse(r"D:\Anime\Other - 03\[Kumo] Show - 05.mkv"), parse("[Kumo] Show - 05.mkv"));
    assert_eq!(parse("/anime/Other/[Kumo] Show - 05.mkv"), parse("[Kumo] Show - 05"));
}

#[test]
fn nothing_to_read() {
    for name in ["", " ", ".mkv", "[]", "()", "-", "- -.mkv", "[", "]", "「", "/"] {
        assert_eq!(parse(name), Parsed::default(), "{name:?}");
    }
}

/// Broken names must never crash it: it runs inside other programs.
#[test]
fn survives_anything() {
    let mut seed = 0x2545_f491_4f6c_dd1d_u64;
    let mut random = move |n: usize| {
        seed ^= seed << 13;
        seed ^= seed >> 7;
        seed ^= seed << 17;
        (seed % n.max(1) as u64) as usize
    };
    let odd: Vec<char> = "[](){}「」『』【】-–_~. #'0123456789sSeExXvV第話期季十二é\u{301}İßﾊ🎌\u{0}\u{3000}\t％"
        .chars()
        .collect();
    let all: Vec<Vec<char>> = names().map(|f| f[4].chars().collect()).collect();
    for round in 0..200_000 {
        let mut name = all[round % all.len()].clone();
        for _ in 0..=random(6) {
            let at = random(name.len());
            match random(4) {
                0 => drop(name.splice(at..(at + random(12)).min(name.len()), [])),
                1 => name.insert(at, odd[random(odd.len())]),
                2 => name.truncate(at + 1),
                _ => {
                    let other = &all[random(all.len())];
                    let from = random(other.len());
                    name.splice(at..at, other[from..(from + random(15)).min(other.len())].iter().copied());
                }
            }
            if name.is_empty() {
                break;
            }
        }
        let name: String = name.into_iter().collect();
        let p = parse(&name);
        assert_eq!(p.title, p.title.trim(), "{name:?}");
        if let Some(e) = &p.episode {
            assert!(e.parse::<f32>().is_ok(), "{name:?}: episode {e:?}");
        }
    }
    // Very long ones shouldn't take long either.
    for part in ["[", "[a]", "- 05 ", "S01E01", "第1話", "a.", "((", "05-06.", "[05]"] {
        parse(&part.repeat(2000));
    }
}
