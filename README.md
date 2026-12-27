<div align="center">

<img src="assets/echidna.png" width="128" alt="Echidna drinking tea">

# Echidna

**Reads the title, season and episode from anime file names.**

Named after the Witch of Greed, who wants to know everything.<br>
This one only wants to know what you're watching.

![Rust](https://img.shields.io/badge/rust-1.82+-555?style=flat-square&logo=rust&logoColor=white)
![Dependencies](https://img.shields.io/badge/dependencies-0-3a9d6e?style=flat-square)
[![License](https://img.shields.io/badge/license-MIT-555?style=flat-square)](LICENSE)

```
[Group] Spy x Family S2 - 07v2 (1080p) [1A2B3C4D].mkv
```

| Title | Season | Episode | Group | Resolution |
|:---:|:---:|:---:|:---:|:---:|
| **Spy x Family** | **2** | **7** | Group | 1080p |

</div>

## Features

- **Reads messy names**: fansubs, web releases, Blu-rays, Japanese and Chinese names, and files you renamed yourself
- **Careful with numbers**: *86*, *22-7*, *Mob Psycho 100* and *Kaiju No. 8* keep the number in their title
- **Small and fast**: no dependencies, and a name takes a few millionths of a second
- **Hard to break**: tested with 200,000 scrambled names

## Quick start

Add it to your `Cargo.toml`:

```toml
[dependencies]
echidna = { git = "https://github.com/hyuzipt/Echidna" }
```

Then give it a file name:

```rust
let file = echidna::parse("[Group] Spy x Family S2 - 07v2 (1080p) [1A2B3C4D].mkv");

assert_eq!(file.title, "Spy x Family");
assert_eq!(file.season, Some(2));
assert_eq!(file.episode.as_deref(), Some("7"));
```

## What you get

| Field | Example | |
|---|---|---|
| `title` | `Spy x Family` | Without the season and year |
| `season` | `2` | `0` for specials |
| `episode` | `7` | Also `0` and `14.5`. The first one if the file has several |
| `year` | `2019` | |
| `episode_title` | `Ballad of Fallen Angels` | |
| `group` | `Group` | |
| `resolution` | `1080p` | `1920x1080` becomes `1080p` too |

A field is empty or `None` when the name doesn't say it.

<details>
<summary><b>Names it understands</b></summary>

<br>

```
[Group] Show - 05v2 (1080p) [A1B2C3D4].mkv
Show.S01E03.Episode.Title.1080p.WEB-DL.AAC2.0.H.264-GROUP.mkv
Show (1998) - S01E05 - Episode Title (1080p BluRay x265 Group).mkv
[Group]_Show_2nd_Season_-_07_[1280x720].mkv
[字幕组][Show][05][1080P].mp4
ショー 第05話「タイトル」.mp4
05 - Show.mkv
show 5.mp4
```

</details>

## What even a witch can't know

- **What isn't in the name**: Echidna doesn't open files or look anything up. The title stays the way the file writes it.
- **What the 2 in `Show 2.mkv` means**: it could be the episode or the second movie. Echidna reads it as the episode.
- **Batches**: it's made for single files, not for the names of whole seasons.

## It read a name wrong?

[Open an issue](https://github.com/hyuzipt/Echidna/issues) with the full file name. Or add the name with the right answer to [`tests/names.txt`](tests/names.txt) and run `cargo test`. A fix should help with a way of naming files, not with just one show.

## Thanks

To [Habari](https://github.com/5rahim/habari), which showed how well this can work. Echidna is written from scratch and shares no code with it.

Made for [Koushin](https://github.com/hyuzipt/Koushin), which shows the anime you're watching on Discord and AniList. [MIT licensed](LICENSE).
