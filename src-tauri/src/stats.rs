//! The favourite-artists tally behind Home's "Familiar artists", worked out from the play counts
//! the database keeps (`Db::top_songs`).

use std::collections::HashMap;

use innertube::SongItem;
use serde::Serialize;

use crate::local;

/// Past this length a video is a stream, a VOD, a podcast episode or an hour-long mix, not a song.
/// It still counts as time listened, but never as a song, an artist or an album: an evening of a
/// streamer's VODs made the streamer a top artist, and a podcast's byline ("Sep 14") another.
/// Audio tracks and files are songs at any length (an album's twenty-minute closer is one).
const LONGEST_VIDEO_SONG_SECS: i64 = 15 * 60;

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TopSong {
    pub song: SongItem,
    pub plays: i64,
    pub secs: i64,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TopArtist {
    pub name: String,
    /// Their channel (`UC…`), or a local artist's page (`LOCALARTIST:…`). `None` when neither.
    pub id: Option<String>,
    /// The cover of their most-heard song in the window, for when there's no photo to show.
    pub thumbnail: Option<String>,
    pub plays: i64,
    pub secs: i64,
}

/// Home's Familiar Artists (#497): the `n` most played artists in `songs` (the rows of
/// [`Listening::songs`]), counted exactly as the stats page counts them. Home used to keep a tally
/// of its own, bumped as each song started, so skips and every launch counted there and not here.
pub fn top_artists(songs: Vec<(String, i64, i64, i64)>, n: usize) -> Vec<TopArtist> {
    let mut songs: Vec<TopSong> =
        parse(songs).into_iter().map(|(s, _)| s).filter(|s| is_song(&s.song)).collect();
    songs.sort_by(|a, b| b.secs.cmp(&a.secs).then(b.plays.cmp(&a.plays)));
    let mut artists = tally_artists(&songs);
    // By plays, where the stats page goes by time: a poster shows only its play count.
    artists.sort_by(|a, b| b.plays.cmp(&a.plays).then(b.secs.cmp(&a.secs)));
    artists.truncate(n);
    artists
}

/// The rows whose song still parses, each with its first play ever.
fn parse(rows: Vec<(String, i64, i64, i64)>) -> Vec<(TopSong, i64)> {
    rows.into_iter()
        .filter_map(|(json, plays, secs, first)| {
            Some((TopSong { song: serde_json::from_str(&json).ok()?, plays, secs }, first))
        })
        .collect()
}

/// Every artist credited on `songs`. One row per lowercased name, so the same artist from a YouTube
/// song and from a file is one row, and per id, so a channel credited under two names (a renamed
/// or localized credit) is one too. `songs` come most heard first: each artist takes its picture
/// from the first.
fn tally_artists(songs: &[TopSong]) -> Vec<TopArtist> {
    let mut out: Vec<TopArtist> = Vec::new();
    // Names lowercased, ids as they are: a lowercased name can't pass for a `UC…` id.
    let mut row: HashMap<String, usize> = HashMap::new();
    for s in songs {
        for (id, name) in credits(&s.song) {
            let key = name.to_lowercase();
            let i = match id.as_ref().and_then(|id| row.get(id)).or_else(|| row.get(&key)) {
                Some(&i) => i,
                None => {
                    out.push(TopArtist {
                        name,
                        id: None,
                        thumbnail: s.song.thumbnail.clone(),
                        plays: 0,
                        secs: 0,
                    });
                    out.len() - 1
                }
            };
            let a = &mut out[i];
            a.plays += s.plays;
            a.secs += s.secs;
            if a.id.is_none() {
                a.id = id;
            }
            row.insert(key, i);
            if let Some(id) = &a.id {
                row.insert(id.clone(), i);
            }
        }
    }
    out
}

/// Whether a play counts as a song. See [`LONGEST_VIDEO_SONG_SECS`]. A video of unknown length is
/// given the benefit of the doubt.
fn is_song(s: &SongItem) -> bool {
    !s.is_video
        || crate::state::parse_duration_ms(s.duration.as_deref()) <= LONGEST_VIDEO_SONG_SECS * 1000
}

/// Who a song counts toward: every artist its credit links (a collab counts for each of them), or
/// else the lead name of the plain credit, pointed at a local file's artist page where it is one.
fn credits(s: &SongItem) -> Vec<(Option<String>, String)> {
    let linked: Vec<_> = s
        .artist_runs
        .iter()
        .filter_map(|r| Some((Some(r.id.clone()?), r.text.trim().to_owned())))
        .collect();
    if !linked.is_empty() {
        return linked;
    }
    let name = local::primary_artist(&s.artists);
    if name.is_empty() || name == local::UNKNOWN_ARTIST {
        return Vec::new();
    }
    let id = if local::is_local_song(&s.video_id) {
        Some(format!("{}{name}", local::ARTIST_PREFIX))
    } else {
        s.artist_id.clone()
    };
    vec![(id, name.to_owned())]
}

#[cfg(test)]
mod tests {
    use super::*;
    use innertube::models::metadata::ArtistRun;

    fn song(id: &str, artists: &str, runs: &[(&str, Option<&str>)]) -> String {
        serde_json::to_string(&SongItem {
            video_id: id.into(),
            title: id.into(),
            artists: artists.into(),
            artist_runs: runs
                .iter()
                .map(|(t, id)| ArtistRun { text: (*t).into(), id: id.map(Into::into) })
                .collect(),
            // Like `local::to_song`: a file names its album but links none.
            album: Some("Album".into()),
            album_id: (!local::is_local_song(id)).then(|| "MPREalbum".into()),
            ..Default::default()
        })
        .unwrap()
    }

    /// Home's posters (#497) rank by plays and carry the stats page's counts, collabs included.
    #[test]
    fn familiar_artists_rank_by_plays() {
        let songs = vec![
            (
                song("a", "X & Y", &[("X", Some("UCx")), (" & ", None), ("Y", Some("UCy"))]),
                2,
                900,
                0,
            ),
            (song("b", "Y", &[("Y", Some("UCy"))]), 5, 100, 0),
            ("not a song".into(), 9, 9, 0),
        ];
        let top: Vec<_> =
            top_artists(songs.clone(), 5).into_iter().map(|a| (a.name, a.plays)).collect();
        assert_eq!(top, [("Y".to_owned(), 7), ("X".to_owned(), 2)], "X has the time, Y the plays");
        assert_eq!(top_artists(songs, 1).len(), 1, "capped at n");

        let renamed = vec![
            (song("c", "Ye", &[("Ye", Some("UCk"))]), 3, 30, 0),
            (song("d", "Kanye West", &[("Kanye West", Some("UCk"))]), 2, 20, 0),
        ];
        let top = top_artists(renamed, 5);
        assert_eq!((top.len(), top[0].plays), (1, 5), "one channel under two names is one artist");
    }

}
