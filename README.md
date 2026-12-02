<div align="center">

# Lucid

**A small, native YouTube Music client for Windows, macOS and Linux. Rust + Tauri, ad-free, no Electron.**

<p align="center">
  <a href="https://github.com/mahie-cs/Lucid-desktop/releases/latest"><img alt="GitHub Release" src="https://img.shields.io/github/v/release/mahie-cs/Lucid-desktop?display_name=release&style=for-the-badge&color=00c466"></a>
  <img alt="License" src="https://img.shields.io/github/license/mahie-cs/Lucid-desktop?style=for-the-badge&color=1881cc">
  <br>
  <img alt="Windows" src="https://img.shields.io/badge/Windows-0078D6?style=for-the-badge&logoColor=white">
  <img alt="macOS" src="https://img.shields.io/badge/macOS-000000?style=for-the-badge&logo=apple&logoColor=white">
  <img alt="Linux" src="https://img.shields.io/badge/Linux-FCC624?style=for-the-badge&logo=linux&logoColor=black">
  <img alt="Tauri 2" src="https://img.shields.io/badge/Tauri_2-24C8D8?style=for-the-badge&logo=tauri&logoColor=white">
  <img alt="Rust" src="https://img.shields.io/badge/Rust-000000?style=for-the-badge&logo=rust&logoColor=white">
</p>

</div>

Lucid talks directly to YouTube's internal API and plays audio through libmpv: no bundled browser
runtime, no backend server of its own, no ads in the audio. It aims to stay light and quiet: one
player, two themes and an accent colour, and the features you actually reach for.

This is the desktop app. The Android app is [Lucid](https://github.com/mahie-cs/Lucid).

Lucid desktop is free software, a fork of [Limusic](https://github.com/SimoHypers/limusic) by
SimoHypers, which grew out of a desktop rebuild of the playback engine behind
[Metrolist](https://github.com/mostafaalagamy/Metrolist). See [Credits](#credits) and
[Changes from Limusic](#changes-from-limusic).

---

## Features

**Listening**

- Ad-free, straight from YouTube's API
- Gapless, with loudness normalization
- Radio and automix keep the queue going
- Music videos, live radio and podcasts
- Tempo, pitch and reverb, with presets
- Your own local files too
- One player, with a wavy seek bar

**Lyrics**

- Synced, word by word where the source has it
- Duets, background vocals and translations
- Eight sources, in the order you choose
- Karaoke takes the vocals out, on your computer

**Your library**

- **Sign in with Google** on a first page of rolling pictures, with your YouTube Music account, and several accounts at once
- Playlists, likes, saved albums and artists, uploads
- Create, edit and reorder playlists
- **Remove from playlist**: a song's menu inside one of your playlists says Remove from *the playlist's name*
- History in YouTube Music's own day buckets
- Search that previews as you type

**Together**

- Listen Together rooms with friends
- Link [Lucid for Android](https://github.com/mahie-cs/Lucid) and move the music between them (Play Anywhere)

**On your desktop**

- Mini player and fullscreen theater mode
- Tray icon, optional start on login
- Media keys and now playing on every OS
- `Ctrl+K` to search, `Ctrl+H` for every shortcut
- **Light, Dark or System**, with one accent colour you choose
- Self-updating builds

---

## Changes from Limusic

Lucid desktop is Limusic with less in it. The aim is to match [Lucid for Android](https://github.com/mahie-cs/Lucid).

- **Renamed** to Lucid, with a new logo, identifier `com.lucid.desktop` and its own update feed.
- **Two themes.** Light, Dark or System, plus an accent colour. The preset themes, adaptive colours from the cover, Material You and Matugen, wallust and pywal, and the animated ambient light are gone.
- **One player.** The Classic layout is the only one, replacing the redesigned layout and its settings.
- **A sign-in page.** Signed out, Lucid shows a welcome page with rolling pictures and Continue with Google instead of the app.
- **Remove from *playlist name*** in a song's menu.
- **Terms and Conditions** are read from [TERMS.md](TERMS.md) in this repository and shown in the app, from the welcome page and from Settings ▸ About.
- **Removed:** the Limusic Lyrics service and lyric editor, Last.fm and ListenBrainz scrobbling, Discord Rich Presence, comments, listening stats, the Limusic website, and the Discord and donation links.
- **Kept:** Karaoke, Listen Together and Play Anywhere (still on the relay inherited from Limusic), and all the lyrics sources except Limusic's own.
- **No downloads.** Lucid desktop has no offline downloads and none are planned.

---

## Karaoke

Karaoke takes the vocals out of a song right on your computer, using AI models from
[Ultimate Vocal Remover](https://github.com/Anjok07/ultimatevocalremovergui). Nothing is uploaded.
It is still marked experimental while it's being tuned.

Turn it on with the switch under the lyrics. The first time, Lucid asks before downloading a model
(Light, Balanced or Best, swappable later in **Settings ▸ Playback ▸ Karaoke**) and the runtime that
runs it. After that the playing song and the next two are prepared in the background, and the vocals
drop out the moment a song is ready. Prepared songs are kept on disk up to a size you choose.

Light and Balanced keep up with playback on a processor; Best is meant for a graphics card. The
**Processor** setting picks one: on Windows Auto uses the graphics card through DirectML, on Linux
it's an opt-in through Vulkan, and on Apple Silicon an opt-in through CoreML. Songs over 15 minutes
keep their vocals, and karaoke is off while a proxy is set.

---

## Listen Together

Synced listening with friends. Everyone streams their own audio from YouTube; the room only relays
play/pause, seeks, track changes and the queue. Rooms have join codes and the host approves every
join and every track suggestion.

Rooms run on a relay inherited from Limusic by default, not one run by this project. To host your
own:

```bash
cargo run -p sync-server        # plain WebSocket on 0.0.0.0:8080
```

Front it with something that terminates TLS (Tailscale Funnel, Cloudflare Tunnel), then paste the
`wss://` URL into the Listen Together panel in the app.

---

## Building from Source

Fedora:

```bash
sudo dnf install mpv-libs mpv-libs-devel webkit2gtk4.1-devel \
  gcc gcc-c++ make openssl-devel librsvg2-devel
cd ui && pnpm install && cd ..
cargo tauri build
```

Windows and macOS instructions live in [docs/BUILD-PLATFORMS.md](docs/BUILD-PLATFORMS.md).

Release builds are signed for the updater. Generate your own key with `cargo tauri signer generate`,
put the public key in `src-tauri/tauri.conf.json` (`plugins.updater.pubkey`) and the private key in
the `TAURI_SIGNING_PRIVATE_KEY` secret.

---

## How It Works, Briefly

- A pure Rust crate speaks YouTube's InnerTube API, impersonating several official client identities
  and falling back between them when one fails.
- YouTube's stream URLs are protected by obfuscated JavaScript (the signature cipher and the `n`
  parameter) and by BotGuard attestation. Lucid runs that JavaScript where it expects to run, in a
  real webview, hidden, and never lets any of it touch the UI process.
- Audio goes through libmpv: gapless transitions, an on-disk cache, and loudness normalization from
  YouTube's own metadata.
- The UI is a SvelteKit SPA that only ever talks to the Rust core. It never contacts YouTube itself.

---

## Credits

- [Limusic](https://github.com/SimoHypers/limusic) by SimoHypers and its contributors, which this
  project is a fork of
- [Metrolist](https://github.com/mostafaalagamy/Metrolist), whose playback engine Limusic was first
  rebuilt from
- [Ultimate Vocal Remover](https://github.com/Anjok07/ultimatevocalremovergui) by Anjok07 and aufr33,
  for the Karaoke models

---

## Disclaimer

This project is not affiliated with, funded, authorized, endorsed by, or in any way associated with
YouTube, Google LLC, or any of their affiliates and subsidiaries, nor with the authors of Limusic.

All trademarks, service marks, and intellectual property rights referenced in this project belong to
their respective owners.

---

## License

[GPL-3.0](LICENSE). See also the [Terms and Conditions](TERMS.md).

Karaoke uses the UVR-MDX-NET-Inst_HQ_3, UVR-MDX-NET-Inst_Main and UVR_MDXNET_3_9662 models from
[Ultimate Vocal Remover](https://github.com/Anjok07/ultimatevocalremovergui) by Anjok07 and aufr33 (MIT)
and, on Windows, ONNX Runtime and DirectML from Microsoft. See
[THIRD-PARTY-NOTICES.md](THIRD-PARTY-NOTICES.md).
