---
name: choreography
description: Teach the cats of Jogakbo the real choreography of a song, from its first beat to its last one, following a dance video. Use when somebody asks for the dance of a song ("add the dance of Gee", "replica el baile de esta canción", "이 노래 안무 추가해 줘"), or says that a choreography does not look like its video or does not go with the beat.
---

# The choreography of a song

The result is a file of poses, each one with its beat, that looks like the video when both are side by side.
`src/tiles/pet/dance/choreography/what_is_love/` is the finished example: read it before starting.

## Before starting

- **Which video.** Ask for the link if there is none. The best one is a dance practice with a still camera and the whole
  group in sight, **mirrored**: left and right are those of whoever looks. If it is not mirrored, swap them.
- **The video must be the recording.** Its clock is the one of the song. If it has an introduction, the poses only
  match that video: tell the user, and measure how much later it starts.
- **The video is only looked at.** It is played in its own player; it is not downloaded and no sound is kept. The photos show
  real people: they stay in a temporary folder, are never committed, published or sent, and are deleted at the end.
- Needed: Node 22 or later, ffmpeg, Rust, and Edge or Chrome (`BROWSER_PATH` if it is in another place). On Windows, Node has to be
  the one of Windows, not one inside WSL.

`$DIR` is a temporary folder for the song, outside of the repository. `$S` is `.claude/skills/choreography/scripts`.

## 1. The beat

```sh
node $S/video.mjs info   VIDEO_ID $DIR     # title and length
node $S/video.mjs listen VIDEO_ID $DIR     # lasts as long as the song; only its loudness is read
node $S/tempo.mjs $DIR                     # candidates
node $S/tempo.mjs $DIR 170                 # exact, close to the chosen one
```

The half and the double of the tempo score high too: choose the one with which the dancers change of pose every beat
or half beat. In the list of every 15 s, the first beat has to be the same, or half a beat later. If it moves little by
little, the tempo is not exact; if it jumps, the song changes of tempo and `Choreography` does not support that yet.

## 2. The photos

```sh
node $S/video.mjs photos VIDEO_ID $DIR BPM FIRST
```

One for each half beat, `h_0000.jpg` being the first beat. It can be stopped and goes on where it was. Look at **all**
of the song, in sheets of 28 or so, and write down what the one in the middle and those at the sides do. Do not guess
steps that were not seen, nor repeat the chorus without checking that it is the same.

## 3. The poses

1. **The song.** In `src/tiles/music/signature.rs`: its variant, title and artist in `SONGS`, its style, the words of its hook, and
   when they are first sung (`first_hook`) and its `length`. With these two it is known where any recording is. In `src/tiles/pet/dance/signatures.rs`:
   `choreography`, and `costume` if the group is not dressed alike.
2. **What is still made for one song.** `first_hook`, `length`, `choreography` and the tests of `choreography/mod.rs` were written
   for "What is Love?". With the second song, turn them into a `match` and make the tests go through all the
   choreographies. Move `what_is_love/poses.rs` to `choreography/poses.rs`, which is a vocabulary for all of them.
3. **The steps.** A folder for the song and a file for each part (verse, chorus...), as `section` or, when it is danced again
   later, `again`. The times are **beats, never seconds**. Use `all` when the three do the same, and `around`, `with_sides` or `each` when they
   do not.

What makes it look like the video, from the most important to the least:

- **Where they look**: front, side or back. A turn that is missing is seen more than any arm.
- **The silhouette**: arms up, open or on the hips; crouching, kneeling or jumping; which leg goes out.
- **What each one does**, when they are in a row or one after the other.
- **The gesture that everybody knows**, held for as long as in the video.

Arms are short: less than 11 pixels, or 13 in profile. A test checks it. Do not make them longer to reach: bring the pose closer.

## 4. Compare, and again

```sh
bash $S/compare.sh $DIR "TITLE" "ARTIST" BPM FIRST NAME FROM COUNT [EVERY] [CROP]
```

It leaves sheets with the video above and the cats below, at the same beats. Look at the chorus at every half beat and at the
rest at least at every beat. Correct and repeat until all of them match, and **only then** say that it is ready. `CATS=1` for a soloist.

## 5. The real case

Drawings that match are not enough: the first time, the choreography did not even start with the video in the browser.

- Test `Signature::new` with the exact title and channel of the video, and `part` with its length and without lyrics.
- Run `cargo fmt`, `cargo clippy --all-targets` and `cargo test`.
- Play the real video and look at the dock: the poses have to change with the beat. If they are always late or early,
  adjust `UNTIL_SEEN` in `choreography/mod.rs`. It is shared by all the songs, so check another one too.
- Look at the device itself: a mirror on another screen adds its own delay.

Add the song to the three READMEs. Delete `$DIR`. Install, commit or publish only if the user asks for it, and
tell them which parts of the song match less.
