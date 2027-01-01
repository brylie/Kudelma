# Playing separate drums

The player wants to shorten a whole stroke in one move and close an open hat
on the beat. Public listings for [Kick](https://library.vcvrack.com/4ms-ROMplers/Kick)
and [Closed Hat](https://library.vcvrack.com/4ms-ROMplers/ClosedHat) in the VCV
Library illustrate direct control of decay and velocity. We used the listings
only. The panel and the mapping to physical controls come from our player's
request and our own models.

- The [Global Education Center's guide with Les Percussions de Guinée](https://www.globaleducationcenter.org/uploads/5/4/4/6/54461425/djembe_traditions.pdf)
  and [Weedie Braimah's lesson description](https://www.youtube.com/watch?v=xYFOw_PSmGM)
  distinguish bass, tone and slap. The fingers can give two very different
  strokes near the same edge.
- [Acoustic and modal analysis of an African djembe drum](https://lanfrica.com/en/record/acoustic-and-modal-analysis-of-an-african-djembe-drum)
  puts the air resonance near 75 Hz. The [Redlands percussion slides](https://bulldog2.redlands.edu/FacultyFolder/eric_hill/Phys107/Presentations/Percussion.pdf)
  give a range of 300 to 420 Hz for the tone. We picked 350 Hz and estimated
  how long the modes ring. These numbers describe one possible tuning.
- [Fletcher on hand claps](https://www.acoustics.asn.au/journal/2013/2013_41_2_Fletcher_paper.pdf)
  relates the lower resonance to cupped palms. We use a short noise burst in
  two bands, with more contacts for a group of hands.
- [Perrin and colleagues on cymbal modes](https://www.ioa.org.uk/system/files/proceedings/r_perrin_gm_swallowe_sa_zietlow_tr_moore_the_normal_modes_of_cymbals.pdf)
  describe pairs of modes. The ride uses a close pair for the bell.
  Neither the crash nor the ride is a fit to a particular recording.
- [Ghaffari on tabla strokes](https://www.ejournal.music.du.ac.in/pdf/2023/Tabla%20and%20Tombak%20-%20Fakhroddin%20Ghaffari.pdf)
  describes differences between schools. We model four sounds, two on each
  head. [The physics of Indian drums](https://ed.iitm.ac.in/~raman/drums.pdf)
  explains how the load brings modes near integer ratios. The treble drum
  can follow the player's tonic. We estimate the bass drum's mode splits.
- [CongaPlace on the Cuban bongo pair](https://www.mycongaplace.com/cp/instrument/view.php?id_s=2&lang=E)
  distinguishes open and muted touches and the higher macho and lower hembra.
  We start the two a fifth apart. Both tunings are adjustable.

## Listening against CC0 strokes

The first Tom sounded hollow, Rim like a distant knock. The single
cymbals had isolated tones and little sense of a stroke. Several hand
drums lacked a sustained low note. We compared them with single hits
from the following sources. The instruments generate their own sound.
No sample data is in the models.

- [Big Rusty Drums](https://shop.karoryfer.com/pages/free-big-rusty-drums)
  by Karoryfer Samples, [CC0](https://github.com/sfzinstruments/karoryfer.big-rusty-drums/blob/f07ce00df34a46b6b08375be56fe116cf15782bc/LICENSE).
  Close channels, first take. The table uses t14_vl6, cr_vl5 and rd_vl10.
  The rim click t14_rc_vl5 and snare rimshot sn_rims_vl6 illustrate two
  other ways to hit a hoop. The ride bell rd_bl_vl4 has peaks near
  2.4, 4.54 and 4.68 kHz. We estimate the split of the lowest pair.
- [Versilian Community Sample Library](https://versilian-studios.com/vcsl/),
  CC0, 1.2.2-RC. Snare4_Xstick_v2_rr1_Mid, Clap_rr2, SoloClap_vl4,
  Timpani4_Hit_v4_rr1_Sum, HDrumL_Hit_v3_rr1_Sum, Darbuka_1_hit_vl2_rr1
  and BongoH and BongoL Hit1_v3_rr1_Mid. The cross-stick and darbuka
  are related sounds. The modelled Rim also strikes the head.
- [Ninad_P's tabla Na](https://freesound.org/people/Ninad_P/sounds/418377/),
  CC0. We used the public MP3 preview to check the balance of the lower
  modes only. The other three strokes are estimates.

### Checks for a change in tone

The test reads the first 100 ms of a full stroke at 48 kHz, with Variation
at zero. Sum the squared amplitudes in each octave from a zero-padded
8192-point FFT. The gap is the first band in dB minus the second.
The recorded hit starts when its absolute level first reaches 2% of its
peak. We averaged the channels before measuring and kept the recorded pitch.
These broad checks can catch a missing part of the sound. They cannot
tell whether a particular stroke feels right.

| Voice | Octave centres in Hz | Recorded gap in dB | Model gap in dB |
|---|---|---:|---:|
| Tom | 125 and 500 | 8 | 10 |
| Rim | 500 and 4000 | 3 | -4 |
| Clap | 2000 and 500 | 10 | 12 |
| Crash | 500 and 2000 | 12 | 13 |
| Ride | 8000 and 2000 | 12 | 13 |
| Timpani | 500 and 2000 | 10 | 9 |
| Frame Drum | 125 and 500 | 10 | 12 |
| Hand Drum | 125 and 1000 | 18 | 17 |

We measured the low Timpani mode in `Timpani4_Hit_v4_rr1_Sum.wav` at
48 kHz. We took two 200 ms Hann windows starting 200 and 800 ms after
onset. The strongest peak between 161 and 189 Hz, near 170 Hz, fell
25.72 dB in 600 ms. At that rate a 60 dB drop takes 1.40 s. The model
takes 1.45 s.

The two recorded open bongos lose 28 and 26 dB between the first 10 ms
and the 150 to 250 ms window. The models lose about 21 and 20 dB.
The player asked for more body. We kept the lower modes alive a little
longer. The muted touches still stop them quickly.

For listening we matched the first 200 ms by K-weighted RMS. The
recordings have room sound and different tunings. The synthetic Rim has
a shorter tail. Crash still sustains more of its initial energy than the
close microphone captures. The modes and contact noise are estimates,
even where a few octave levels agree.
