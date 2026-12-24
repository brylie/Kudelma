# The Güiro, Taken Out Before 0.1

- **Kind:** research snapshot. It says what we knew on its date, and it is not kept up to date.
- **Date:** 2026-12-24.
- **Question:** what must a scraped instrument do better than the first güiro, and what of that work is worth keeping?
- **Decision:** Brylie asked to take the güiro out before the 0.1 release, because it is one of the worst sounding models. It can come back later, as the start of a family of scraped instruments, such as a washboard.
- **Where the code is:** the last commit with it is `9e9207c55`, in `crates/loom-dsp/src/shaken.rs` (`Stick`, `scrape`, and `GUIRO`) and `crates/loom-modules/src/acoustic/shaker.rs`. The drawing of the stick and its notches is in `crates/loom-canvas/src/face/body.rs` at the same commit.

## How it worked

A stick ran over notches, and each notch knocked it once. Each knock woke the same four modes of a gourd.

| Part | Value | Where it came from |
|---|---|---|
| Modes | 2100, 4350, 1150, and 6900 Hz, which ring for 20, 10, 30, and 5 ms, at levels 1, 0.6, 0.3, and 0.25 | The first two lie near two regions of a listening test (S. Lakatos and others, *Acoustics Research Letters Online*, 2000). The rest are our own. |
| Notched part | 0.25 m long, with 5 mm between notches | Our own |
| Stroke | 0.6 m/s at a steady speed, reached with a time constant of 12 ms | Our own |
| Loudness of a knock | Grows with the force, and with the root of the speed | K. van den Doel and others, *Proc. SIGGRAPH*, 2001 |
| Change from knock to knock | Up to 30% in loudness, at random. None in time, and none in tone. | Our own |

Motion moved the stick over the notches, and a gate drew it from one end to the other.

## What Brylie heard

- 2026-12-17: "really interesting". 2026-12-18: "still good".
- 2026-12-24: one of the worst sounding models, not to be published as it is.

The [listening review of 2026-12-19](2026-12-19-acoustic-instrument-listening-review.md) heard "a pitched grunt" that stands over the rhythm.

## The likely cause

At 0.6 m/s over notches 5 mm apart, the stick knocks 120 times a second. The knocks are evenly spaced and all wake the same modes, so the ear joins them into a low tone at 120 Hz. A real scrape is less even: the hand speeds up and slows down, and no two notches are alike. This cause is worked out from the numbers. Nobody has yet changed them one at a time and listened.

## What to try when it comes back

1. **A hand that speeds up and slows down** within a stroke, so the knocks never settle on one pitch.
2. **Notches that differ** in distance, in depth, and in the tones they wake.
3. **A place along the gourd,** so the tone changes from one end to the other.
4. **Two directions,** as the recordings at the University of Iowa have: a stroke away from the player, and one towards them.
5. **A comparison with recordings.** The reference list named a medium scrape from the Versilian Community Sample Library, `Guiro_Med_rr1_Mid.wav`, which is CC0. It lasts longer than ours did.

## One model for a family

The güiro, the washboard, and the ratchet all have something that crosses ridges. What differs is the ridges, what crosses them, and the body that rings. So one model of a scrape may serve all of them. This is an idea, and it is not tested. Each instrument should sound right by itself before they share a module, or the group decides how they sound.

The catalogue entry is MT-ACOUS-16, [Scraped](../product/module-catalogue/acoustic-instruments.md).
