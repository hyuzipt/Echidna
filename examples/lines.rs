//! Reads file names from the input, one per line, and writes what they say:
//! title, season, episode, year, group, resolution and episode title with
//! tabs in between.
//!
//! cargo run --release --example lines < names.txt

use std::io::{self, BufRead, Write};

fn main() -> io::Result<()> {
    let mut out = io::BufWriter::new(io::stdout().lock());
    for line in io::stdin().lock().lines() {
        let p = echidna::parse(&line?);
        let number = |n: Option<u32>| n.map(|n| n.to_string()).unwrap_or_default();
        writeln!(
            out,
            "{}\t{}\t{}\t{}\t{}\t{}\t{}",
            p.title,
            number(p.season),
            p.episode.unwrap_or_default(),
            number(p.year),
            p.group,
            p.resolution,
            p.episode_title
        )?;
    }
    out.flush()
}
