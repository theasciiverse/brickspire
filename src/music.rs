//! Music, synthesised like the effects: one endless source on the mixer,
//! steered every frame by the game (the approach Moraen's `music.rs` takes).
//!
//! All the tunes are our own, written below in a small notation:
//!
//! - **The Lamplighter's Song** (F major): the title, quietly, as the stars go
//!   out; the map between towers, slower and sparser; and the ending, with the
//!   whole band, once every star shines again.
//! - **A theme for each tower**: the Old Keep (A minor, stately), the Ivy Tower
//!   (G major, a flute among the leaves), the Bell Tower (D mixolydian, played on
//!   bells), the Sea Tower (E dorian, rolling, with the sea under it) and the
//!   Brickspire (C minor, driving).
//! - **The balcony fight** while a mini-boss lives, and **the roof fight** on the
//!   roofs: two fight tunes, each moved into the key of the tower it is fought on.
//!
//! A tune is eight bars that go round with changes, so a long floor doesn't
//! hear the same thing over and over: the second pass adds an octave over the
//! lead, the third drops the lead for a breakdown on the arpeggio, the fourth
//! plays it all again. The music ducks under jingles and pauses, fades between
//! tunes, and is silent with the sound off (m) or the music off (b).

use std::f32::consts::TAU;
use std::sync::{Arc, Mutex};

pub const SR: u32 = 44_100;
const SRF: f32 = SR as f32;
/// The whole band's level on the mixer.
const MASTER: f32 = 0.32;

/// Which tune: the towers count from 0 (the Old Keep).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Tune {
    #[default]
    Silent,
    Title,
    Interlude,
    Ending,
    Tower(usize),
    Balcony(usize),
    Roof(usize),
}

/// What the game tells the music, every frame.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Ctrl {
    pub tune: Tune,
    /// 1 normally, lower under a jingle or while paused.
    pub level: f32,
    pub muted: bool,
}

impl Default for Ctrl {
    fn default() -> Ctrl {
        Ctrl { tune: Tune::Silent, level: 1.0, muted: false }
    }
}

pub fn shared() -> Arc<Mutex<Ctrl>> {
    Arc::new(Mutex::new(Ctrl::default()))
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Lead {
    Square,
    Tri,
    Flute,
    Bell,
}

/// A tune and its arrangement. Patterns are 16 sixteenths, one bar.
struct Song {
    bpm: f32,
    /// One chord a bar: `Am`, `F`, `C#m`, `Bb`.
    chords: &'static str,
    /// Notes as `pitch:sixteenths` (`A4:4`, `Bb5:2`, `r:4` a rest), eight bars.
    melody: &'static str,
    lead: Lead,
    lead_vol: f32,
    /// `R` root, `O` octave, `5` fifth, `.` nothing.
    bass: &'static str,
    /// `a` the next chord tone, up and round.
    arp: &'static str,
    kick: &'static str,
    snare: &'static str,
    hat: &'static str,
    /// Held chords under everything.
    pad: bool,
    /// The sea breathing under the tune.
    sea: bool,
    /// Change from pass to pass (octave, breakdown); off for quiet tunes.
    vary: bool,
}

// The Lamplighter's Song: F major, eight bars.
const LAMP_CHORDS: &str = "F C Dm Bb F Bb C F";
const LAMP_MELODY: &str = "A4:4 C5:4 F5:6 E5:2 \
                           D5:4 C5:4 G4:8 \
                           A4:4 D5:4 F5:4 E5:2 D5:2 \
                           D5:8 C5:4 Bb4:4 \
                           A4:4 C5:4 F5:4 A5:4 \
                           G5:6 F5:2 D5:8 \
                           E5:4 G5:4 C5:4 E5:4 \
                           F5:12 r:4";

const NONE: &str = "................";

const TITLE: Song = Song {
    bpm: 84.0,
    chords: LAMP_CHORDS,
    melody: LAMP_MELODY,
    lead: Lead::Flute,
    lead_vol: 0.20,
    bass: "R.......5.......",
    arp: "a...a...a...a...",
    kick: NONE,
    snare: NONE,
    hat: NONE,
    pad: true,
    sea: false,
    vary: false,
};

const INTERLUDE: Song = Song {
    bpm: 72.0,
    chords: LAMP_CHORDS,
    melody: LAMP_MELODY,
    lead: Lead::Bell,
    lead_vol: 0.16,
    bass: "R...............",
    arp: NONE,
    kick: NONE,
    snare: NONE,
    hat: NONE,
    pad: true,
    sea: false,
    vary: false,
};

const ENDING: Song = Song {
    bpm: 96.0,
    chords: LAMP_CHORDS,
    melody: LAMP_MELODY,
    lead: Lead::Square,
    lead_vol: 0.17,
    bass: "R.R.O...R.R.5...",
    arp: "a.a.a.a.a.a.a.a.",
    kick: "x.......x.x.....",
    snare: "....x.......x...",
    hat: "x.x.x.x.x.x.x.x.",
    pad: true,
    sea: false,
    vary: true,
};

const TOWERS: [Song; 5] = [
    // the Old Keep: A minor, stately
    Song {
        bpm: 112.0,
        chords: "Am Am F G Am Am Dm E",
        melody: "A4:4 E5:4 A4:2 B4:2 C5:4 \
                 B4:4 A4:4 G4:4 E4:4 \
                 F4:4 A4:4 C5:4 F5:4 \
                 E5:6 D5:2 B4:8 \
                 A4:4 E5:4 A5:4 G5:2 E5:2 \
                 F5:4 E5:4 D5:4 C5:4 \
                 D5:4 F5:4 A5:4 F5:4 \
                 E5:8 G#4:4 B4:4",
        lead: Lead::Square,
        lead_vol: 0.15,
        bass: "R...R...R.O.R...",
        arp: "..a...a...a...a.",
        kick: "x.......x.......",
        snare: "....x.......x...",
        hat: "x.x.x.x.x.x.x.x.",
        pad: false,
        sea: false,
        vary: true,
    },
    // the Ivy Tower: G major, a flute among the leaves
    Song {
        bpm: 100.0,
        chords: "G C G D Em C D G",
        melody: "B4:2 D5:2 G5:4 F#5:2 E5:2 D5:4 \
                 E5:4 C5:4 G4:4 C5:4 \
                 B4:4 D5:4 G5:6 A5:2 \
                 F#5:8 D5:4 A4:4 \
                 G5:2 F#5:2 E5:4 B4:4 E5:4 \
                 G5:4 E5:4 C5:4 E5:4 \
                 D5:2 E5:2 F#5:4 A5:4 F#5:4 \
                 G5:12 r:4",
        lead: Lead::Flute,
        lead_vol: 0.20,
        bass: "R.....5.R.....5.",
        arp: "a.a.a.a.a.a.a.a.",
        kick: "x.........x.....",
        snare: NONE,
        hat: "..x...x...x...x.",
        pad: true,
        sea: false,
        vary: true,
    },
    // the Bell Tower: D mixolydian, on bells
    Song {
        bpm: 120.0,
        chords: "D D C G D C G D",
        melody: "D5:4 F#5:4 A5:4 F#5:4 \
                 G5:4 F#5:4 E5:8 \
                 E5:4 G5:4 C6:4 G5:4 \
                 B5:6 A5:2 G5:8 \
                 A5:4 F#5:4 D5:4 F#5:4 \
                 E5:4 C5:4 G5:8 \
                 D5:4 G5:4 B5:4 A5:4 \
                 D6:8 A5:8",
        lead: Lead::Bell,
        lead_vol: 0.15,
        bass: "R...5...R...5...",
        arp: NONE,
        kick: "x.......x.......",
        snare: "....x.......x...",
        hat: "x...x...x...x...",
        pad: true,
        sea: false,
        vary: true,
    },
    // the Sea Tower: E dorian, rolling, the sea under it
    Song {
        bpm: 96.0,
        chords: "Em A Em D C D Em Em",
        melody: "E5:6 F#5:2 G5:8 \
                 A5:4 G5:4 F#5:4 E5:4 \
                 B4:6 C#5:2 D5:8 \
                 F#5:4 E5:4 D5:8 \
                 E5:4 G5:4 C6:6 B5:2 \
                 A5:4 F#5:4 D5:8 \
                 G5:4 F#5:4 E5:4 D5:4 \
                 E5:12 r:4",
        lead: Lead::Tri,
        lead_vol: 0.20,
        bass: "R.......R.....5.",
        arp: "aaaaaaaaaaaaaaaa",
        kick: "x.........x.....",
        snare: NONE,
        hat: NONE,
        pad: false,
        sea: true,
        vary: true,
    },
    // the Brickspire: C minor, driving
    Song {
        bpm: 132.0,
        chords: "Cm Cm Ab Bb Cm Cm Fm G",
        melody: "C5:2 C5:2 G5:4 Eb5:4 C5:4 \
                 D5:2 Eb5:2 F5:4 Eb5:4 D5:4 \
                 C5:2 Eb5:2 Ab5:4 G5:4 Eb5:4 \
                 F5:4 D5:4 Bb4:8 \
                 C5:2 C5:2 G5:4 C6:4 Bb5:4 \
                 Ab5:4 G5:4 F5:4 Eb5:4 \
                 F5:4 Ab5:4 C6:4 Ab5:4 \
                 G5:8 B4:4 D5:4",
        lead: Lead::Square,
        lead_vol: 0.14,
        bass: "R.O.R.O.R.O.R.O.",
        arp: "..a...a...a...a.",
        kick: "x...x...x...x...",
        snare: "....x.......x..x",
        hat: "xxxxxxxxxxxxxxxx",
        pad: false,
        sea: false,
        vary: true,
    },
];

/// The balcony fight, written in A minor and moved to each tower's key.
const BALCONY: Song = Song {
    bpm: 140.0,
    chords: "Am Am Bb Am Am Am F E",
    melody: "A4:2 r:2 A4:2 C5:2 E5:4 D#5:4 \
             E5:2 r:2 E5:2 D5:2 C5:4 B4:4 \
             Bb4:2 r:2 Bb4:2 D5:2 F5:4 E5:4 \
             A4:8 r:8 \
             A5:2 r:2 A5:2 G5:2 E5:4 C5:4 \
             D5:2 E5:2 F5:2 E5:2 D5:4 C5:4 \
             F5:4 E5:4 D5:4 C5:4 \
             B4:8 G#4:8",
    lead: Lead::Square,
    lead_vol: 0.14,
    bass: "RRO.RRO.RRO.RRO.",
    arp: NONE,
    kick: "x..x..x.x..x..x.",
    snare: "....x.......x...",
    hat: "x.x.x.x.x.x.x.x.",
    pad: false,
    sea: false,
    vary: true,
};

/// The roof fight, written in D minor and moved to each tower's key.
const ROOF: Song = Song {
    bpm: 150.0,
    chords: "Dm Bb C Dm Dm Bb Gm A",
    melody: "D5:4 A4:4 D5:2 E5:2 F5:4 \
             Bb5:6 A5:2 F5:8 \
             G5:4 E5:4 C5:4 E5:4 \
             D5:4 F5:4 A5:8 \
             D6:4 C6:4 A5:4 F5:4 \
             Bb5:4 A5:4 G5:4 F5:4 \
             G5:4 Bb5:4 D6:4 Bb5:4 \
             A5:8 C#5:8",
    lead: Lead::Square,
    lead_vol: 0.14,
    bass: "R.R.O.R.R.R.O.5.",
    arp: "a.a.a.a.a.a.a.a.",
    kick: "x...x...x...x...",
    snare: "....x..x....x...",
    hat: "xxxxxxxxxxxxxxxx",
    pad: true,
    sea: false,
    vary: true,
};

/// Each tower's fights, moved by this many semitones from where they are written
/// (near each tower's own key, kept within a few steps so nothing sits too high).
const FIGHT_SHIFT: [i32; 5] = [0, -2, 5, -5, 3];

impl Tune {
    fn song(self) -> Option<(&'static Song, i32)> {
        Some(match self {
            Tune::Silent => return None,
            Tune::Title => (&TITLE, 0),
            Tune::Interlude => (&INTERLUDE, 0),
            Tune::Ending => (&ENDING, 0),
            Tune::Tower(t) => (&TOWERS[t % 5], 0),
            Tune::Balcony(t) => (&BALCONY, FIGHT_SHIFT[t % 5]),
            Tune::Roof(t) => (&ROOF, FIGHT_SHIFT[t % 5]),
        })
    }

    /// The tonic of the major pentatonic the music sits in (the relative major for
    /// a minor tune), as a pitch class: the bricks broken in a row climb it.
    pub fn key(self) -> Option<i32> {
        let (song, shift) = self.song()?;
        let first = song.chords.split_whitespace().next()?;
        let (root, minor) = chord(first);
        let major = if minor { root + 3 } else { root };
        // a mixolydian tune's pentatonic is its own major's: D mixolydian keeps D
        Some((major + shift).rem_euclid(12))
    }
}

/// `C`, `F#`, `Bb` (and an octave digit, for notes) to MIDI.
fn pitch(s: &str) -> Option<i32> {
    let mut c = s.chars();
    let base = match c.next()? {
        'C' => 0,
        'D' => 2,
        'E' => 4,
        'F' => 5,
        'G' => 7,
        'A' => 9,
        'B' => 11,
        _ => return None,
    };
    let rest: String = c.collect();
    let (acc, oct) = if let Some(r) = rest.strip_prefix('#') {
        (1, r)
    } else if let Some(r) = rest.strip_prefix('b') {
        (-1, r)
    } else {
        (0, rest.as_str())
    };
    let oct: i32 = if oct.is_empty() { 3 } else { oct.parse().ok()? };
    Some(12 * (oct + 1) + base + acc)
}

/// A chord symbol to its root (MIDI, octave 3) and whether it is minor.
fn chord(s: &str) -> (i32, bool) {
    let minor = s.ends_with('m');
    let root = pitch(s.trim_end_matches('m')).unwrap_or(48);
    (root, minor)
}

/// The melody as (start sixteenth, MIDI or None for a rest, length).
fn notes(melody: &str) -> Vec<(u32, Option<i32>, u32)> {
    let mut at = 0;
    let mut out = Vec::new();
    for tok in melody.split_whitespace() {
        let (p, d) = tok.split_once(':').unwrap_or((tok, "4"));
        let d: u32 = d.parse().unwrap_or(4);
        out.push((at, if p == "r" { None } else { pitch(p) }, d));
        at += d;
    }
    out
}

fn midi(n: i32) -> f32 {
    440.0 * 2f32.powf((n as f32 - 69.0) / 12.0)
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Inst {
    Lead(Lead),
    Bass,
    Arp,
    Pad,
    Kick,
    Snare,
    Hat,
}

struct Voice {
    inst: Inst,
    freq: f32,
    phase: f32,
    /// Samples since it started, and how long the note is held.
    age: f32,
    len: f32,
    vol: f32,
    noise: u32,
    lp: f32,
    /// How much goes to the echo.
    send: f32,
}

impl Voice {
    fn new(inst: Inst, freq: f32, len: f32, vol: f32, seed: u32) -> Voice {
        let send = match inst {
            Inst::Lead(_) => 0.35,
            Inst::Arp => 0.25,
            _ => 0.0,
        };
        Voice { inst, freq, phase: 0.0, age: 0.0, len, vol, noise: seed | 1, lp: 0.0, send }
    }

    fn white(&mut self) -> f32 {
        self.noise ^= self.noise << 13;
        self.noise ^= self.noise >> 17;
        self.noise ^= self.noise << 5;
        (self.noise as f32 / u32::MAX as f32) * 2.0 - 1.0
    }

    /// The tail after the note is let go, in samples.
    fn release(&self) -> f32 {
        SRF * match self.inst {
            Inst::Lead(Lead::Bell) => 1.6,
            Inst::Lead(_) => 0.08,
            Inst::Bass => 0.06,
            Inst::Arp => 0.0,
            Inst::Pad => 0.5,
            Inst::Kick => 0.0,
            Inst::Snare => 0.0,
            Inst::Hat => 0.0,
        }
    }

    fn done(&self) -> bool {
        let tail = match self.inst {
            Inst::Arp => 0.25 * SRF,
            Inst::Kick => 0.3 * SRF,
            Inst::Snare => 0.2 * SRF,
            Inst::Hat => 0.06 * SRF,
            Inst::Lead(Lead::Bell) => 1.6 * SRF,
            _ => self.len + self.release(),
        };
        self.age >= tail
    }

    /// The held-note envelope: `attack` seconds up, held, then the release.
    fn held(&self, attack: f32) -> f32 {
        let a = (self.age / (attack * SRF)).min(1.0);
        if self.age < self.len {
            a
        } else {
            a * (1.0 - (self.age - self.len) / self.release().max(1.0)).max(0.0)
        }
    }

    fn sample(&mut self) -> f32 {
        let t = self.age / SRF;
        let x = match self.inst {
            Inst::Lead(Lead::Square) => {
                self.phase = (self.phase + self.freq / SRF).fract();
                let sq = if self.phase < 0.5 { 0.5 } else { -0.5 };
                // a soft square: the corners rounded off
                self.lp += (sq - self.lp) * 0.25;
                self.lp * self.held(0.006)
            }
            Inst::Lead(Lead::Tri) => {
                self.phase = (self.phase + self.freq / SRF).fract();
                (1.0 - 4.0 * (self.phase - 0.5).abs()) * self.held(0.01)
            }
            Inst::Lead(Lead::Flute) => {
                // vibrato coming in after a moment, a breath on the attack
                let vib = 1.0 + 0.006 * (TAU * 5.2 * t).sin() * ((t - 0.15) / 0.2).clamp(0.0, 1.0);
                self.phase = (self.phase + self.freq * vib / SRF).fract();
                let p = self.phase * TAU;
                let breath = self.white() * 0.08 * (-t * 30.0).exp();
                ((p.sin() + 0.15 * (2.0 * p).sin()) * 0.9 + breath) * self.held(0.03)
            }
            Inst::Lead(Lead::Bell) => {
                // inharmonic partials, each dying at its own rate
                const P: [(f32, f32, f32); 4] = [(1.0, 1.0, 2.2), (2.0, 0.45, 3.5), (2.76, 0.3, 5.0), (5.4, 0.12, 9.0)];
                let strike = (t / 0.002).min(1.0);
                P.iter().map(|&(m, a, d)| (TAU * self.freq * m * t).sin() * a * (-t * d).exp()).sum::<f32>() * strike * 0.8
            }
            Inst::Bass => {
                self.phase = (self.phase + self.freq / SRF).fract();
                let tri = 1.0 - 4.0 * (self.phase - 0.5).abs();
                let sq = if self.phase < 0.5 { 0.3 } else { -0.3 };
                (tri + sq * (-t * 12.0).exp()) * self.held(0.004)
            }
            Inst::Arp => {
                self.phase = (self.phase + self.freq / SRF).fract();
                let sq = if self.phase < 0.25 { 0.6 } else { -0.2 };
                self.lp += (sq - self.lp) * 0.3;
                self.lp * (t / 0.002).min(1.0) * (-t * 16.0).exp()
            }
            Inst::Pad => {
                // two triangles a little apart, slow to swell
                self.phase = (self.phase + self.freq / SRF).fract();
                let a = 1.0 - 4.0 * (self.phase - 0.5).abs();
                let b = (TAU * self.freq * 1.004 * t).sin();
                (a * 0.6 + b * 0.4) * self.held(0.35)
            }
            Inst::Kick => {
                let f = 45.0 + 85.0 * (-t * 30.0).exp();
                self.phase = (self.phase + f / SRF).fract();
                (self.phase * TAU).sin() * (-t * 14.0).exp()
            }
            Inst::Snare => {
                let n = self.white();
                (n * 0.7 * (-t * 22.0).exp() + (TAU * 190.0 * t).sin() * 0.4 * (-t * 35.0).exp()) * 0.8
            }
            Inst::Hat => {
                let n = self.white();
                self.lp += (n - self.lp) * 0.5;
                (n - self.lp) * (-t * 70.0).exp()
            }
        };
        self.age += 1.0;
        x * self.vol
    }
}

/// The band: one endless source on the mixer.
pub struct Band {
    ctrl: Arc<Mutex<Ctrl>>,
    /// What is playing, and how loud (fading in and out between tunes).
    tune: Tune,
    fade: f32,
    level: f32,
    /// Samples into the current sixteenth, and sixteenths since the tune began.
    in_step: f32,
    step: u64,
    melody: Vec<(u32, Option<i32>, u32)>,
    voices: Vec<Voice>,
    delay: Vec<f32>,
    at: usize,
    seed: u32,
    sea_lp: f32,
    sea_lp2: f32,
    sea_t: f32,
    /// Read the control every so often, not every sample.
    countdown: u32,
    want: Ctrl,
}

impl Band {
    pub fn new(ctrl: Arc<Mutex<Ctrl>>) -> Band {
        Band {
            ctrl,
            tune: Tune::Silent,
            fade: 0.0,
            level: 0.0,
            in_step: 0.0,
            step: 0,
            melody: Vec::new(),
            voices: Vec::new(),
            delay: vec![0.0; SR as usize],
            at: 0,
            seed: 0x9e37_79b9,
            sea_lp: 0.0,
            sea_lp2: 0.0,
            sea_t: 0.0,
            countdown: 0,
            want: Ctrl::default(),
        }
    }

    fn rand(&mut self) -> u32 {
        self.seed ^= self.seed << 13;
        self.seed ^= self.seed >> 17;
        self.seed ^= self.seed << 5;
        self.seed
    }

    fn start(&mut self, tune: Tune) {
        self.tune = tune;
        self.step = 0;
        self.in_step = 0.0;
        self.voices.clear();
        self.melody = tune.song().map(|(s, _)| notes(s.melody)).unwrap_or_default();
    }

    /// Everything that starts on sixteenth `self.step`.
    fn trigger(&mut self) {
        let Some((song, shift)) = self.tune.song() else { return };
        let step_len = SRF * 60.0 / song.bpm / 4.0;
        let chords: Vec<&str> = song.chords.split_whitespace().collect();
        let bars = chords.len() as u64;
        let total = bars * 16;
        let s = self.step % total;
        let pass = self.step / total;
        let bar = (s / 16) as usize;
        let i = (s % 16) as usize;
        let (root, minor) = chord(chords[bar]);
        let root = root + shift;
        let third = if minor { 3 } else { 4 };
        let tones = [0, third, 7, 12];
        let at = |p: &str| p.as_bytes().get(i).copied().unwrap_or(b'.');
        // the second pass doubles the lead an octave up, the third is a breakdown
        // without it; then round again
        let (octave, breakdown) = if song.vary { (pass % 4 == 1, pass % 4 == 2) } else { (false, false) };

        if !breakdown {
            let starting: Vec<(i32, u32)> = self.melody.iter().filter(|n| n.0 as u64 == s).filter_map(|&(_, p, len)| p.map(|p| (p, len))).collect();
            for (p, len) in starting {
                {
                    let n = p + shift;
                    let hold = len as f32 * step_len * 0.9;
                    let seed = self.rand();
                    self.voices.push(Voice::new(Inst::Lead(song.lead), midi(n), hold, song.lead_vol, seed));
                    if octave {
                        self.voices.push(Voice::new(Inst::Lead(song.lead), midi(n + 12), hold, song.lead_vol * 0.35, seed ^ 7));
                    }
                }
            }
        }
        let bass = match at(song.bass) {
            b'R' => Some(0),
            b'O' => Some(12),
            b'5' => Some(7),
            _ => None,
        };
        if let Some(b) = bass {
            self.voices.push(Voice::new(Inst::Bass, midi(root - 12 + b), step_len * 1.8, 0.2, 0));
        }
        let arp_on = at(song.arp) == b'a' || (breakdown && i.is_multiple_of(2));
        if arp_on {
            let k = (s as usize / if breakdown { 2 } else { 1 }) % 4;
            let vol = if breakdown { 0.11 } else { 0.07 };
            self.voices.push(Voice::new(Inst::Arp, midi(root + 24 + tones[k]), step_len, vol, 0));
        }
        if song.pad && i == 0 {
            for (k, &t) in tones[..3].iter().enumerate() {
                self.voices.push(Voice::new(Inst::Pad, midi(root + 12 + t), step_len * 15.5, 0.045, k as u32));
            }
        }
        if at(song.kick) == b'x' {
            self.voices.push(Voice::new(Inst::Kick, 0.0, 0.0, 0.45, 0));
        }
        if at(song.snare) == b'x' {
            let seed = self.rand();
            self.voices.push(Voice::new(Inst::Snare, 0.0, 0.0, 0.16, seed));
        }
        if at(song.hat) == b'x' {
            let seed = self.rand();
            let accent = if i.is_multiple_of(4) { 0.07 } else { 0.04 };
            self.voices.push(Voice::new(Inst::Hat, 0.0, 0.0, accent, seed));
        }
    }

    pub fn sample(&mut self) -> f32 {
        if self.countdown == 0 {
            self.countdown = 256;
            if let Ok(c) = self.ctrl.lock() {
                self.want = *c;
            }
        }
        self.countdown -= 1;

        // fade out the old tune before the new one starts from its top
        if self.want.tune != self.tune {
            self.fade -= 1.0 / (0.5 * SRF);
            if self.fade <= 0.0 || self.tune == Tune::Silent {
                self.fade = 0.0;
                self.start(self.want.tune);
            }
        } else {
            self.fade = (self.fade + 1.0 / (0.3 * SRF)).min(1.0);
        }
        let target = if self.want.muted { 0.0 } else { self.want.level.clamp(0.0, 1.0) };
        self.level += (target - self.level) * (1.0 / (0.15 * SRF));

        let Some((song, _)) = self.tune.song() else { return 0.0 };
        let step_len = SRF * 60.0 / song.bpm / 4.0;
        if self.in_step <= 0.0 {
            self.trigger();
            self.in_step += step_len;
            self.step += 1;
        }
        self.in_step -= 1.0;

        let mut dry = 0.0;
        let mut send = 0.0;
        for v in &mut self.voices {
            let x = v.sample();
            dry += x;
            send += x * v.send;
        }
        self.voices.retain(|v| !v.done());

        if song.sea {
            // waves: low-passed noise swelling and falling about every seven seconds
            self.sea_t += 1.0 / SRF;
            let n = {
                let r = self.rand();
                (r as f32 / u32::MAX as f32) * 2.0 - 1.0
            };
            let swell = 0.5 - 0.5 * (TAU * self.sea_t / 7.0).cos();
            let c = 0.02 + 0.05 * swell;
            self.sea_lp += (n - self.sea_lp) * c;
            self.sea_lp2 += (self.sea_lp - self.sea_lp2) * c;
            dry += self.sea_lp2 * (0.15 + 0.6 * swell);
        }

        // a dotted-eighth echo on the lead and arpeggio
        let len = ((step_len * 3.0) as usize).clamp(1, self.delay.len() - 1);
        let back = (self.at + self.delay.len() - len) % self.delay.len();
        let echo = self.delay[back];
        self.delay[self.at] = send + echo * 0.35;
        self.at = (self.at + 1) % self.delay.len();

        // well under the effects, which peak about 0.2 to 0.3
        ((dry + echo * 0.4) * MASTER * self.fade * self.level).clamp(-1.0, 1.0)
    }
}

impl Iterator for Band {
    type Item = f32;
    fn next(&mut self) -> Option<f32> {
        Some(self.sample())
    }
}

impl rodio::Source for Band {
    fn current_span_len(&self) -> Option<usize> {
        None
    }
    fn channels(&self) -> rodio::ChannelCount {
        std::num::NonZero::new(1).unwrap()
    }
    fn sample_rate(&self) -> rodio::SampleRate {
        std::num::NonZero::new(SR).unwrap()
    }
    fn total_duration(&self) -> Option<std::time::Duration> {
        None
    }
}

/// Render `secs` of a tune, for tests and `--music-wav`.
pub fn render(tune: Tune, secs: f32) -> Vec<f32> {
    let mut band = Band::new(Arc::new(Mutex::new(Ctrl { tune, level: 1.0, muted: false })));
    (0..(secs * SRF) as usize).map(|_| band.sample()).collect()
}

/// Write mono 16-bit WAV.
pub fn write_wav(path: &str, samples: &[f32]) -> std::io::Result<()> {
    let data: Vec<u8> = samples.iter().flat_map(|x| ((x.clamp(-1.0, 1.0) * 32767.0) as i16).to_le_bytes()).collect();
    let mut out = Vec::with_capacity(44 + data.len());
    out.extend_from_slice(b"RIFF");
    out.extend_from_slice(&(36 + data.len() as u32).to_le_bytes());
    out.extend_from_slice(b"WAVEfmt ");
    out.extend_from_slice(&16u32.to_le_bytes());
    out.extend_from_slice(&1u16.to_le_bytes());
    out.extend_from_slice(&1u16.to_le_bytes());
    out.extend_from_slice(&SR.to_le_bytes());
    out.extend_from_slice(&(SR * 2).to_le_bytes());
    out.extend_from_slice(&2u16.to_le_bytes());
    out.extend_from_slice(&16u16.to_le_bytes());
    out.extend_from_slice(b"data");
    out.extend_from_slice(&(data.len() as u32).to_le_bytes());
    out.extend_from_slice(&data);
    std::fs::write(path, out)
}

/// A tune by name, for `--music-wav`: title, interlude, ending, tower1..5,
/// balcony1..5, roof1..5.
pub fn tune_named(name: &str) -> Option<Tune> {
    let num = |p: &str| name.strip_prefix(p).and_then(|n| n.parse::<usize>().ok()).filter(|&n| (1..=5).contains(&n)).map(|n| n - 1);
    Some(match name {
        "title" => Tune::Title,
        "interlude" => Tune::Interlude,
        "ending" => Tune::Ending,
        _ => {
            if let Some(t) = num("tower") {
                Tune::Tower(t)
            } else if let Some(t) = num("balcony") {
                Tune::Balcony(t)
            } else if let Some(t) = num("roof") {
                Tune::Roof(t)
            } else {
                return None;
            }
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rms(s: &[f32]) -> f32 {
        (s.iter().map(|x| x * x).sum::<f32>() / s.len().max(1) as f32).sqrt()
    }

    fn all() -> Vec<Tune> {
        let mut v = vec![Tune::Title, Tune::Interlude, Tune::Ending];
        for t in 0..5 {
            v.extend([Tune::Tower(t), Tune::Balcony(t), Tune::Roof(t)]);
        }
        v
    }

    #[test]
    fn every_melody_fills_its_bars_and_parses() {
        for s in [&TITLE, &INTERLUDE, &ENDING, &BALCONY, &ROOF].into_iter().chain(TOWERS.iter()) {
            let bars = s.chords.split_whitespace().count() as u32;
            let ns = notes(s.melody);
            let len: u32 = ns.iter().map(|n| n.2).sum();
            assert_eq!(len, bars * 16, "melody {:?}", &s.melody[..20]);
            for tok in s.melody.split_whitespace() {
                let p = tok.split(':').next().unwrap();
                assert!(p == "r" || pitch(p).is_some(), "bad note {tok}");
            }
            for c in s.chords.split_whitespace() {
                assert!(pitch(c.trim_end_matches('m')).is_some(), "bad chord {c}");
            }
            for p in [s.bass, s.arp, s.kick, s.snare, s.hat] {
                assert_eq!(p.len(), 16, "pattern {p}");
            }
        }
    }

    #[test]
    fn every_tune_plays_in_range_and_is_heard() {
        for tune in all() {
            let s = render(tune, 6.0);
            assert!(s.iter().all(|x| x.is_finite() && x.abs() <= 1.0), "{tune:?}");
            let peak = s.iter().fold(0.0f32, |m, x| m.max(x.abs()));
            let loud = rms(&s[SR as usize..]);
            // under the effects (which peak about 0.2 to 0.3) but clearly there
            assert!(loud > 0.015 && loud < 0.08, "{tune:?} rms {loud}");
            assert!(peak < 0.4, "{tune:?} too loud a peak: {peak}");
        }
    }

    #[test]
    fn silence_and_mute_are_silent() {
        assert!(rms(&render(Tune::Silent, 1.0)) < 1e-6);
        let mut band = Band::new(Arc::new(Mutex::new(Ctrl { tune: Tune::Tower(0), level: 1.0, muted: true })));
        let s: Vec<f32> = (0..SR as usize * 2).map(|_| band.sample()).collect();
        assert!(rms(&s) < 1e-4);
    }

    #[test]
    fn a_new_tune_fades_in_after_the_old_fades_out() {
        let ctrl = Arc::new(Mutex::new(Ctrl { tune: Tune::Tower(0), level: 1.0, muted: false }));
        let mut band = Band::new(ctrl.clone());
        for _ in 0..SR * 2 {
            band.sample();
        }
        ctrl.lock().unwrap().tune = Tune::Roof(0);
        let mut switched = None;
        for i in 0..SR as usize {
            band.sample();
            if band.tune == Tune::Roof(0) {
                switched = Some(i);
                break;
            }
        }
        let at = switched.expect("never switched") as f32 / SRF;
        assert!((0.3..0.7).contains(&at), "switched after {at} s");
    }

    #[test]
    fn keys_for_the_brick_runs() {
        assert_eq!(Tune::Title.key(), Some(5)); // F
        assert_eq!(Tune::Tower(0).key(), Some(0)); // A minor: C
        assert_eq!(Tune::Tower(2).key(), Some(2)); // D
        assert_eq!(Tune::Tower(4).key(), Some(3)); // C minor: Eb
        assert_eq!(Tune::Silent.key(), None);
    }
}
