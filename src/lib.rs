//! Reads what an anime file name says: the show, season, episode and a few
//! details about the release.
//!
//! It only looks at the name: no files are opened and nothing is looked up.
//!
//! ```
//! let file = echidna::parse("[Group] Spy x Family S2 - 07v2 (1080p) [1A2B3C4D].mkv");
//!
//! assert_eq!(file.title, "Spy x Family");
//! assert_eq!(file.season, Some(2));
//! assert_eq!(file.episode.as_deref(), Some("7"));
//! assert_eq!(file.group, "Group");
//! assert_eq!(file.resolution, "1080p");
//! ```
//!
//! How it works:
//!
//! 1. `split` cuts the name into words, dashes and brackets.
//! 2. `words` knows which words describe the release (1080p, BluRay, ...).
//!    The first of them ends the part with the title.
//! 3. `read` looks for the episode, from the clearest way to write it
//!    (S01E05) to the vaguest (a number at the end). What's in front of it is
//!    the title.

mod read;
mod split;
mod words;

/// What a file name says. Empty or `None` means it doesn't say.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct Parsed {
    /// The show's name without season and year. Words that make it another
    /// entry on AniList stay in it (OVA, Part 2, IV).
    pub title: String,
    /// 0 for specials (S00E01).
    pub season: Option<u32>,
    /// Without leading zeros: "5", "0" or "14.5". The first one if the file
    /// has several.
    pub episode: Option<String>,
    pub year: Option<u32>,
    pub episode_title: String,
    pub group: String,
    /// By height: "1080p", also for 1920x1080.
    pub resolution: String,
}

// echidna is the goat
/// Reads a file name. A folder in front of it is ignored.
pub fn parse(name: &str) -> Parsed {
    read::read(name)
}
