//! Short interface sounds, synthesized on the fly: a tap for a press, a rise and fall for a
//! toggle, two notes up for success. Nothing to load: each cue is a few oscillators, a filter and
//! an envelope, rendered to samples when it plays and sent to the system's audio output (Web
//! Audio in the browser, AudioToolbox on macOS and iOS, `PlaySound` on Windows, PulseAudio on
//! Linux, where it stays silent if PulseAudio isn't there).
//!
//! ```ignore
//! use crate::ui::sound::{Sound, SoundExt};
//!
//! // From any handler:
//! Sound::Success.play(cx);
//! // Or on any element, played when the mouse goes down on it:
//! div().id("row").sound(Sound::Select)
//! ```
//!
//! Cues follow [`set_sound_volume`] and [`set_sound_muted`], which [`SoundToggle`] flips. Each
//! play is detuned and softened by a small random amount so repeats don't sound mechanical.

use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Duration;

use gpui::{App, ElementId, Global, InteractiveElement, IntoElement, MouseButton, RenderOnce, Styled, Window};

use crate::icons::{icon, VOLUME_2, VOLUME_OFF};
use crate::theme::ActiveTheme;
use crate::ui::button::{Button, ButtonSize, ButtonVariant};

/// A named interface cue.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Sound {
    /// Any button press: a short bright click.
    Tap,
    /// A menu row, tab or option. Pitch it by position with [`row_pitch`].
    Select,
    /// A press that deletes or can't be undone: lower and heavier than [`Sound::Tap`].
    Destructive,
    /// A switch or checkbox turning on: rises.
    ToggleOn,
    /// A switch or checkbox turning off: falls.
    ToggleOff,
    /// A dialog, popover, accordion or menu arriving.
    Open,
    /// A surface leaving.
    Close,
    /// A press that finishes and shuts a surface, also played on unmute.
    Swoosh,
    /// Grabbing a slider or stepping a value.
    Tick,
    /// Each value a slider drag passes through, the quietest cue. [`SliderSound`] plays it.
    SliderTick,
    /// Each digit typed into a one-time code. Pitch it by position with [`digit_pitch`].
    Key,
    /// Two notes going up.
    Success,
    /// Two notes going down.
    Error,
    /// The same note twice.
    Warning,
    /// Copying to the clipboard: two clicks.
    Copy,
    /// A soft chime, such as a theme change or an arriving message.
    Notification,
    /// Clearing a field or removing a chip.
    Chirp,
    /// Running a command from a palette.
    Command,
    /// A press that won't be answered, such as a disabled control.
    Blocked,
}

impl Sound {
    /// Every cue, in the order the docs list them.
    pub const ALL: [Sound; 19] = [
        Sound::Tap,
        Sound::Select,
        Sound::Destructive,
        Sound::ToggleOn,
        Sound::ToggleOff,
        Sound::Open,
        Sound::Close,
        Sound::Swoosh,
        Sound::Tick,
        Sound::SliderTick,
        Sound::Key,
        Sound::Success,
        Sound::Error,
        Sound::Warning,
        Sound::Copy,
        Sound::Notification,
        Sound::Chirp,
        Sound::Command,
        Sound::Blocked,
    ];

    /// The cue's name in camelCase, like `toggleOn`.
    pub fn name(self) -> &'static str {
        match self {
            Sound::Tap => "tap",
            Sound::Select => "select",
            Sound::Destructive => "destructive",
            Sound::ToggleOn => "toggleOn",
            Sound::ToggleOff => "toggleOff",
            Sound::Open => "open",
            Sound::Close => "close",
            Sound::Swoosh => "swoosh",
            Sound::Tick => "tick",
            Sound::SliderTick => "sliderTick",
            Sound::Key => "key",
            Sound::Success => "success",
            Sound::Error => "error",
            Sound::Warning => "warning",
            Sound::Copy => "copy",
            Sound::Notification => "notification",
            Sound::Chirp => "chirp",
            Sound::Command => "command",
            Sound::Blocked => "blocked",
        }
    }

    /// Plays the cue, unless sound is muted.
    pub fn play(self, cx: &mut App) {
        play(self, cx);
    }

    /// Plays the cue shifted by `cents` (100 to a semitone), unless sound is muted.
    pub fn play_detuned(self, cents: f32, cx: &mut App) {
        play_detuned(self, cents, cx);
    }

    /// How far each play may drift from the written pitch, in cents either way.
    fn jitter(self) -> f32 {
        match self {
            Sound::Tap => 26.0,
            Sound::Select => 22.0,
            Sound::ToggleOn | Sound::ToggleOff | Sound::Swoosh => 14.0,
            Sound::Open | Sound::Close | Sound::SliderTick => 10.0,
            Sound::Tick => 18.0,
            Sound::Key => 20.0,
            Sound::Destructive => 12.0,
            Sound::Blocked => 30.0,
            Sound::Chirp => 24.0,
            Sound::Command => 8.0,
            Sound::Copy => 6.0,
            Sound::Notification => 3.0,
            Sound::Success | Sound::Error | Sound::Warning => 5.0,
        }
    }

    fn layers(self) -> &'static [synth::Layer] {
        use synth::{Filter::*, Layer, Wave::*};
        // A const per cue, so each lives in the binary instead of being rebuilt on every play.
        macro_rules! layers {
            ($($layer:expr),* $(,)?) => {{
                const LAYERS: &[Layer] = &[$($layer),*];
                LAYERS
            }};
        }
        match self {
            Sound::Tap => layers![Layer::new(Sine, 1300.0, 0.2, 0.0, 0.015).release(0.005).fm(0.5, 100.0)],
            Sound::Select => layers![Layer::new(Triangle, 900.0, 0.26, 0.001, 0.055).sweep(780.0)],
            Sound::ToggleOn => layers![Layer::new(Sine, 520.0, 0.3, 0.002, 0.085).sweep(880.0)],
            Sound::ToggleOff => layers![Layer::new(Sine, 780.0, 0.28, 0.002, 0.085).sweep(420.0)],
            Sound::Open => layers![Layer::new(Triangle, 320.0, 0.24, 0.006, 0.13).sweep(620.0).filter(Lowpass(2600.0))],
            Sound::Close => layers![Layer::new(Triangle, 560.0, 0.22, 0.004, 0.11).sweep(300.0).filter(Lowpass(2200.0))],
            Sound::Tick => layers![Layer::new(Square, 1400.0, 0.1, 0.0, 0.014).filter(Lowpass(3000.0))],
            Sound::SliderTick => layers![
                Layer::new(WhiteNoise, 0.0, 0.19, 0.0, 0.02).release(0.006).filter(Bandpass(3000.0, 4.0)),
                Layer::new(Sine, 700.0, 0.09, 0.0, 0.012).release(0.004),
            ],
            Sound::Destructive => layers![
                Layer::new(Triangle, 300.0, 0.32, 0.002, 0.12).sweep(170.0).filter(Lowpass(1400.0)),
                Layer::new(BrownNoise, 0.0, 0.06, 0.0, 0.05).filter(Bandpass(700.0, 1.1)),
            ],
            Sound::Key => layers![
                Layer::new(Sine, 1000.0, 0.14, 0.001, 0.028).sweep(900.0),
                Layer::new(WhiteNoise, 0.0, 0.035, 0.0, 0.01).filter(Bandpass(3200.0, 2.0)),
            ],
            Sound::Success => layers![
                Layer::new(Triangle, 784.0, 0.22, 0.004, 0.16),
                Layer::new(Triangle, 1175.0, 0.18, 0.004, 0.22).delay(0.075),
            ],
            Sound::Error => layers![
                Layer::new(Triangle, 300.0, 0.26, 0.003, 0.13).filter(Lowpass(1200.0)),
                Layer::new(Triangle, 224.0, 0.24, 0.003, 0.2).filter(Lowpass(1000.0)).delay(0.09),
            ],
            Sound::Warning => layers![
                Layer::new(Triangle, 622.0, 0.2, 0.003, 0.14).filter(Lowpass(2800.0)),
                Layer::new(Triangle, 622.0, 0.17, 0.003, 0.18).filter(Lowpass(2800.0)).delay(0.085),
            ],
            Sound::Copy => layers![
                Layer::new(Sine, 1200.0, 0.16, 0.0, 0.015).release(0.006),
                Layer::new(Sine, 1400.0, 0.14, 0.0, 0.015).release(0.006).delay(0.04),
            ],
            Sound::Notification => layers![
                Layer::new(Triangle, 523.0, 0.14, 0.008, 0.3).sustain(0.03).release(0.12),
                Layer::new(Triangle, 784.0, 0.12, 0.008, 0.25).sustain(0.02).release(0.1).delay(0.12),
            ],
            Sound::Swoosh => layers![Layer::new(Sine, 300.0, 0.12, 0.008, 0.12).sweep(2000.0).release(0.04)],
            Sound::Chirp => layers![Layer::new(Sine, 1200.0, 0.08, 0.0, 0.03).sweep(1500.0).release(0.01)],
            Sound::Command => layers![
                Layer::new(Triangle, 1046.0, 0.2, 0.001, 0.075).sweep(784.0),
                Layer::new(Sine, 1568.0, 0.06, 0.001, 0.045).delay(0.018),
            ],
            Sound::Blocked => layers![Layer::new(Sine, 180.0, 0.16, 0.004, 0.06).filter(Lowpass(700.0))],
        }
    }
}

/// Plays `sound`, unless sound is muted.
pub fn play(sound: Sound, cx: &mut App) {
    play_detuned(sound, 0.0, cx);
}

/// Plays `sound` shifted by `cents` (100 to a semitone), unless sound is muted. Use it with
/// [`row_pitch`], [`digit_pitch`] or [`value_pitch`] so neighboring rows, digits and values
/// sound apart.
pub fn play_detuned(sound: Sound, cents: f32, cx: &mut App) {
    let settings = settings(cx);
    if settings.muted || settings.volume <= 0.0 {
        return;
    }
    let cue = synth::Cue {
        cents: cents + (random() * 2.0 - 1.0) * sound.jitter(),
        velocity: 0.9 + random() * 0.1,
        volume: settings.volume,
    };
    output::play(sound.layers(), cue);
}

/// The pitch for the row at `index` of a menu or list, in cents: each row a little higher than
/// the one above, up to the eighth.
pub fn row_pitch(index: usize) -> f32 {
    index.min(7) as f32 * 55.0
}

/// The pitch for a keystroke in a one-time code, in cents, from how many digits are `filled`
/// after it: each digit a little higher than the last. Pass `deleting` when a digit was erased,
/// which drops the pitch.
pub fn digit_pitch(filled: usize, deleting: bool) -> f32 {
    filled as f32 * 45.0 - if deleting { 260.0 } else { 0.0 }
}

/// The pitch for a value `fraction` of the way along a slider's track (0 to 1), in cents: up to
/// an octave and a half across the track.
pub fn value_pitch(fraction: f32) -> f32 {
    fraction.clamp(0.0, 1.0) * 900.0
}

/// Mutes or unmutes every cue in the app. Unmuting plays [`Sound::Swoosh`].
pub fn set_sound_muted(muted: bool, cx: &mut App) {
    let was = settings(cx).muted;
    cx.global_mut::<SoundSettings>().muted = muted;
    if was && !muted {
        play(Sound::Swoosh, cx);
    }
}

/// Whether cues are muted.
pub fn sound_muted(cx: &App) -> bool {
    cx.try_global::<SoundSettings>().map_or(false, |settings| settings.muted)
}

/// Sets the volume of every cue, from 0 (silent) to 1. Starts at 0.5.
pub fn set_sound_volume(volume: f32, cx: &mut App) {
    settings(cx);
    cx.global_mut::<SoundSettings>().volume = if volume.is_finite() { volume.clamp(0.0, 1.0) } else { 0.5 };
}

/// The volume cues play at, from 0 to 1.
pub fn sound_volume(cx: &App) -> f32 {
    cx.try_global::<SoundSettings>().map_or(DEFAULT_VOLUME, |settings| settings.volume)
}

const DEFAULT_VOLUME: f32 = 0.5;

struct SoundSettings {
    muted: bool,
    volume: f32,
}

impl Global for SoundSettings {}

fn settings(cx: &mut App) -> &SoundSettings {
    if cx.try_global::<SoundSettings>().is_none() {
        cx.set_global(SoundSettings { muted: false, volume: DEFAULT_VOLUME });
    }
    cx.global::<SoundSettings>()
}

/// Adds a cue to any interactive element, played when the left mouse button goes down on it,
/// before any click handler runs.
pub trait SoundExt: InteractiveElement + Sized {
    fn sound(self, sound: Sound) -> Self {
        self.on_mouse_down(MouseButton::Left, move |_, _, cx| play(sound, cx))
    }

    /// Like [`SoundExt::sound`], shifted by `cents`, such as a [`row_pitch`].
    fn sound_detuned(self, sound: Sound, cents: f32) -> Self {
        self.on_mouse_down(MouseButton::Left, move |_, _, cx| play_detuned(sound, cents, cx))
    }
}

impl<E: InteractiveElement> SoundExt for E {}

/// The ticks of a slider drag: [`Sound::Tick`] when the thumb is grabbed, then a
/// [`Sound::SliderTick`] pitched by position for each step the value moves, at most one every
/// 28ms so a fast drag doesn't blur. Keep one in the view that owns the slider.
#[derive(Default)]
pub struct SliderSound {
    value: Option<f32>,
    last_tick: Option<Duration>,
}

impl SliderSound {
    pub fn new() -> Self {
        Self::default()
    }

    /// Call when the thumb is grabbed.
    pub fn grab(&mut self, value: f32, cx: &mut App) {
        self.value = Some(value);
        play(Sound::Tick, cx);
    }

    /// Call with each new value. `step` is the slider's step, so a value that moved less than a
    /// step stays quiet.
    pub fn update(&mut self, value: f32, min: f32, max: f32, step: f32, cx: &mut App) {
        let Some(from) = self.value else {
            self.value = Some(value);
            return;
        };
        let step = if step > 0.0 { step } else { (max - min).abs() / 100.0 };
        if step <= 0.0 || ((value - from).abs() / step).round() < 1.0 {
            return;
        }
        self.value = Some(value);
        let now = elapsed(cx);
        if self.last_tick.is_some_and(|last| now.saturating_sub(last) < Duration::from_millis(28)) {
            return;
        }
        self.last_tick = Some(now);
        let fraction = if max > min { (value - min) / (max - min) } else { 0.0 };
        play_detuned(Sound::SliderTick, value_pitch(fraction), cx);
    }

    /// Call when the thumb is let go.
    pub fn release(&mut self) {
        self.value = None;
    }
}

struct SoundClock(Box<dyn Fn(&App) -> Duration>);

impl Global for SoundClock {}

/// Time since the first call, from GPUI's clock, which works in the browser too.
fn elapsed(cx: &mut App) -> Duration {
    if cx.try_global::<SoundClock>().is_none() {
        let epoch = cx.background_executor().now();
        cx.set_global(SoundClock(Box::new(move |cx: &App| {
            cx.background_executor().now().saturating_duration_since(epoch)
        })));
    }
    (cx.global::<SoundClock>().0)(cx)
}

/// A uniform random number in [0, 1): enough to vary cues, from a counter so it needs no clock.
fn random() -> f32 {
    static STATE: AtomicU64 = AtomicU64::new(0x9E37_79B9_7F4A_7C15);
    let mut z = STATE.fetch_add(0x9E37_79B9_7F4A_7C15, Ordering::Relaxed).wrapping_add(0x9E37_79B9_7F4A_7C15);
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^= z >> 31;
    (z >> 40) as f32 / (1u64 << 24) as f32
}

/// A ghost icon button that mutes and unmutes every cue.
#[derive(IntoElement)]
pub struct SoundToggle {
    id: ElementId,
    size: ButtonSize,
}

impl SoundToggle {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self { id: id.into(), size: ButtonSize::Sm }
    }

    pub fn size(mut self, size: ButtonSize) -> Self {
        self.size = size;
        self
    }
}

impl RenderOnce for SoundToggle {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let muted = sound_muted(cx);
        let color = cx.theme().foreground;
        Button::new(self.id, "")
            .variant(ButtonVariant::Ghost)
            .size(self.size)
            .icon_only()
            .leading(icon(if muted { VOLUME_OFF } else { VOLUME_2 }).text_color(color))
            .on_click(move |_, window, cx| {
                set_sound_muted(!muted, cx);
                window.refresh();
            })
    }
}

/// Renders cues to samples. Plain Rust, no GPUI.
mod synth {
    use std::f32::consts::TAU;

    #[derive(Clone, Copy)]
    pub enum Wave {
        Sine,
        Triangle,
        Square,
        WhiteNoise,
        BrownNoise,
    }

    #[derive(Clone, Copy)]
    pub enum Filter {
        /// Cutoff in Hz.
        Lowpass(f32),
        /// Center in Hz, and Q.
        Bandpass(f32, f32),
    }

    /// One voice of a cue. Times are in seconds, `gain` is the envelope's peak.
    #[derive(Clone, Copy)]
    pub struct Layer {
        wave: Wave,
        from: f32,
        to: f32,
        /// Modulator frequency as a ratio of `from`, and its depth in Hz.
        fm: Option<(f32, f32)>,
        filter: Option<Filter>,
        gain: f32,
        attack: f32,
        decay: f32,
        /// A level, as a fraction of `gain`, not a time.
        sustain: f32,
        release: f32,
        delay: f32,
    }

    impl Layer {
        pub const fn new(wave: Wave, frequency: f32, gain: f32, attack: f32, decay: f32) -> Self {
            Self {
                wave,
                from: frequency,
                to: frequency,
                fm: None,
                filter: None,
                gain,
                attack,
                decay,
                sustain: 0.0,
                release: 0.0,
                delay: 0.0,
            }
        }

        /// Glides the pitch exponentially to `to` over the envelope.
        pub const fn sweep(self, to: f32) -> Self {
            Self { to, ..self }
        }

        pub const fn fm(self, ratio: f32, depth: f32) -> Self {
            Self { fm: Some((ratio, depth)), ..self }
        }

        pub const fn filter(self, filter: Filter) -> Self {
            Self { filter: Some(filter), ..self }
        }

        pub const fn sustain(self, sustain: f32) -> Self {
            Self { sustain, ..self }
        }

        pub const fn release(self, release: f32) -> Self {
            Self { release, ..self }
        }

        pub const fn delay(self, delay: f32) -> Self {
            Self { delay, ..self }
        }

        fn envelope_length(&self) -> f32 {
            self.attack + self.decay + self.release
        }

        /// The envelope at `t` seconds into the layer, from 0 to 1. Decays are exponential with a
        /// time constant of a third of their length, so each is about 95% done when it ends.
        fn envelope(&self, t: f32) -> f32 {
            const FLOOR: f32 = 0.0001;
            if t < self.attack {
                return FLOOR + (1.0 - FLOOR) * t / self.attack;
            }
            let t = t - self.attack;
            let fall = |t: f32, length: f32| if length > 0.0 { (-3.0 * t / length).exp() } else { 0.0 };
            if self.sustain <= 0.0 {
                return fall(t, self.decay);
            }
            let level = self.sustain.max(FLOOR);
            if t < self.decay {
                return level + (1.0 - level) * fall(t, self.decay);
            }
            let held = level + (1.0 - level) * fall(self.decay, self.decay);
            if self.release > 0.0 { held * fall(t - self.decay, self.release) } else { held }
        }
    }

    /// How a play differs from the written cue.
    #[derive(Clone, Copy)]
    pub struct Cue {
        /// Pitch shift in cents.
        pub cents: f32,
        /// 0 to 1: scales loudness and, below 1, darkens the filters.
        pub velocity: f32,
        /// 0 to 1.
        pub volume: f32,
    }

    /// How long each layer keeps sounding after its envelope, as the fade's last few percent.
    const TAIL: f32 = 0.1;

    /// Renders `layers` to mono samples at `sample_rate`, in [-1, 1].
    pub fn render(layers: &[Layer], cue: Cue, sample_rate: f32, mut noise: impl FnMut() -> f32) -> Vec<f32> {
        let length = layers.iter().map(|layer| layer.delay + layer.envelope_length() + TAIL).fold(0.0, f32::max);
        let mut out = vec![0.0f32; (length * sample_rate).ceil() as usize];
        let pitch = (cue.cents / 1200.0).exp2();
        let peak_scale = cue.volume * cue.velocity;
        let filter_scale = if cue.velocity < 1.0 { 0.5 + 0.5 * cue.velocity } else { 1.0 };

        for layer in layers {
            let start = (layer.delay * sample_rate) as usize;
            let sweep = layer.envelope_length();
            let samples = ((sweep + TAIL) * sample_rate) as usize;
            let fade = (0.005 * sample_rate) as usize;
            let mut filter = layer.filter.map(|filter| Biquad::new(filter, filter_scale, sample_rate));
            let (mut phase, mut mod_phase, mut brown) = (0.0f32, 0.0f32, 0.0f32);
            let peak = layer.gain * peak_scale;

            for i in 0..samples {
                let Some(slot) = out.get_mut(start + i) else { break };
                let t = i as f32 / sample_rate;
                let mut frequency = if layer.to == layer.from || sweep <= 0.0 {
                    layer.from
                } else {
                    layer.from * (layer.to.max(1.0) / layer.from).powf((t / sweep).min(1.0))
                } * pitch;
                if let Some((ratio, depth)) = layer.fm {
                    frequency += depth * (TAU * mod_phase).sin();
                    mod_phase = (mod_phase + layer.from * ratio / sample_rate).fract();
                }
                let mut sample = match layer.wave {
                    Wave::Sine => (TAU * phase).sin(),
                    Wave::Triangle => 1.0 - 4.0 * ((phase + 0.25).fract() - 0.5).abs(),
                    Wave::Square => {
                        if phase < 0.5 {
                            1.0
                        } else {
                            -1.0
                        }
                    }
                    Wave::WhiteNoise => noise() * 2.0 - 1.0,
                    Wave::BrownNoise => {
                        brown = (brown + 0.02 * (noise() * 2.0 - 1.0)) / 1.02;
                        brown * 3.5
                    }
                };
                phase = (phase + frequency / sample_rate).rem_euclid(1.0);
                if let Some(filter) = &mut filter {
                    sample = filter.process(sample);
                }
                let mut gain = peak * layer.envelope(t);
                if samples - i < fade {
                    gain *= (samples - i) as f32 / fade as f32;
                }
                *slot += sample * gain;
            }
        }

        for sample in &mut out {
            *sample = if sample.is_finite() { sample.clamp(-1.0, 1.0) } else { 0.0 };
        }
        out
    }

    /// An RBJ biquad, with Q read the way Web Audio reads it: in dB for a lowpass (1 by
    /// default), as a plain ratio for a bandpass.
    struct Biquad {
        b: [f32; 3],
        a: [f32; 2],
        x: [f32; 2],
        y: [f32; 2],
    }

    impl Biquad {
        fn new(filter: Filter, scale: f32, sample_rate: f32) -> Self {
            let (frequency, lowpass, q) = match filter {
                Filter::Lowpass(frequency) => (frequency, true, 1.0),
                Filter::Bandpass(frequency, q) => (frequency, false, q),
            };
            let frequency = (frequency * scale).clamp(10.0, sample_rate * 0.45);
            let w0 = std::f32::consts::TAU * frequency / sample_rate;
            let (sin, cos) = w0.sin_cos();
            let (b, alpha) = if lowpass {
                let alpha = sin / (2.0 * 10f32.powf(q / 20.0));
                ([(1.0 - cos) / 2.0, 1.0 - cos, (1.0 - cos) / 2.0], alpha)
            } else {
                let alpha = sin / (2.0 * q);
                ([alpha, 0.0, -alpha], alpha)
            };
            let a0 = 1.0 + alpha;
            Self { b: b.map(|b| b / a0), a: [-2.0 * cos / a0, (1.0 - alpha) / a0], x: [0.0; 2], y: [0.0; 2] }
        }

        fn process(&mut self, x: f32) -> f32 {
            let y = self.b[0] * x + self.b[1] * self.x[0] + self.b[2] * self.x[1]
                - self.a[0] * self.y[0]
                - self.a[1] * self.y[1];
            self.x = [x, self.x[0]];
            self.y = [y, self.y[0]];
            y
        }
    }
}

/// Sends rendered cues to the system's audio output. A failure anywhere stays silent.
mod output {
    use super::synth::{render, Cue, Layer};

    fn noise() -> f32 {
        super::random()
    }

    #[cfg(all(target_arch = "wasm32", target_os = "unknown"))]
    pub fn play(layers: &'static [Layer], cue: Cue) {
        use js_sys::{Array, Float32Array, Function, Reflect};
        use js_sys::wasm_bindgen::{JsCast, JsValue};

        thread_local! {
            static CONTEXT: std::cell::OnceCell<Option<JsValue>> = const { std::cell::OnceCell::new() };
        }

        fn call(target: &JsValue, method: &str, args: &[JsValue]) -> Option<JsValue> {
            let function: Function = Reflect::get(target, &method.into()).ok()?.dyn_into().ok()?;
            function.apply(target, &args.iter().collect::<Array>()).ok()
        }

        // Browsers create the context suspended until a user gesture; cues come from one.
        let Some(context) = CONTEXT.with(|cell| {
            cell.get_or_init(|| {
                let global = js_sys::global();
                let class = Reflect::get(&global, &"AudioContext".into())
                    .ok()
                    .filter(|class| class.is_function())
                    .or_else(|| Reflect::get(&global, &"webkitAudioContext".into()).ok())?;
                Reflect::construct(class.dyn_ref::<Function>()?, &Array::new()).ok()
            })
            .clone()
        }) else {
            return;
        };

        if Reflect::get(&context, &"state".into()).ok().and_then(|state| state.as_string()).as_deref() != Some("running") {
            call(&context, "resume", &[]);
        }
        let Some(rate) = Reflect::get(&context, &"sampleRate".into()).ok().and_then(|rate| rate.as_f64()) else {
            return;
        };
        let samples = render(layers, cue, rate as f32, noise);
        let (Some(buffer), Ok(destination)) = (
            call(&context, "createBuffer", &[1.into(), (samples.len() as u32).into(), rate.into()]),
            Reflect::get(&context, &"destination".into()),
        ) else {
            return;
        };
        call(&buffer, "copyToChannel", &[Float32Array::from(samples.as_slice()).into(), 0.into()]);
        let Some(source) = call(&context, "createBufferSource", &[]) else { return };
        if Reflect::set(&source, &"buffer".into(), &buffer).is_err() {
            return;
        }
        call(&source, "connect", &[destination]);
        call(&source, "start", &[]);
    }

    #[cfg(any(target_os = "macos", target_os = "ios"))]
    pub fn play(layers: &'static [Layer], cue: Cue) {
        use std::ffi::c_void;
        use std::ptr::null_mut;

        const RATE: f64 = 48_000.0;

        #[repr(C)]
        struct StreamDescription {
            sample_rate: f64,
            format_id: u32,
            format_flags: u32,
            bytes_per_packet: u32,
            frames_per_packet: u32,
            bytes_per_frame: u32,
            channels_per_frame: u32,
            bits_per_channel: u32,
            reserved: u32,
        }

        #[repr(C)]
        struct QueueBuffer {
            capacity: u32,
            data: *mut c_void,
            byte_size: u32,
            user_data: *mut c_void,
            packet_description_capacity: u32,
            packet_descriptions: *mut c_void,
            packet_description_count: u32,
        }

        type Queue = *mut c_void;
        type Callback = extern "C" fn(*mut c_void, Queue, *mut QueueBuffer);

        #[link(name = "AudioToolbox", kind = "framework")]
        unsafe extern "C" {
            fn AudioQueueNewOutput(
                format: *const StreamDescription,
                callback: Callback,
                user_data: *mut c_void,
                run_loop: *mut c_void,
                run_loop_mode: *const c_void,
                flags: u32,
                queue: *mut Queue,
            ) -> i32;
            fn AudioQueueAllocateBuffer(queue: Queue, capacity: u32, buffer: *mut *mut QueueBuffer) -> i32;
            fn AudioQueueEnqueueBuffer(queue: Queue, buffer: *mut QueueBuffer, packets: u32, descriptions: *const c_void) -> i32;
            fn AudioQueueStart(queue: Queue, start_time: *const c_void) -> i32;
            fn AudioQueueDispose(queue: Queue, immediate: u8) -> i32;
        }

        extern "C" fn played(_: *mut c_void, _: Queue, _: *mut QueueBuffer) {}

        let samples = render(layers, cue, RATE as f32, noise);
        let seconds = samples.len() as f64 / RATE;
        // The queue plays on AudioToolbox's own thread; this one only waits to dispose of it.
        std::thread::spawn(move || {
            let format = StreamDescription {
                sample_rate: RATE,
                format_id: u32::from_be_bytes(*b"lpcm"),
                // Float, packed.
                format_flags: 1 | 8,
                bytes_per_packet: 4,
                frames_per_packet: 1,
                bytes_per_frame: 4,
                channels_per_frame: 1,
                bits_per_channel: 32,
                reserved: 0,
            };
            let bytes = (samples.len() * 4) as u32;
            // SAFETY: every pointer passed is valid for the call, the buffer is written only
            // within the capacity AudioToolbox allocated, and the queue is disposed once, after
            // it has had time to play.
            unsafe {
                let mut queue: Queue = null_mut();
                if AudioQueueNewOutput(&format, played, null_mut(), null_mut(), std::ptr::null(), 0, &mut queue) != 0 {
                    return;
                }
                let mut buffer: *mut QueueBuffer = null_mut();
                if AudioQueueAllocateBuffer(queue, bytes, &mut buffer) == 0 && !buffer.is_null() {
                    std::ptr::copy_nonoverlapping(samples.as_ptr(), (*buffer).data as *mut f32, samples.len());
                    (*buffer).byte_size = bytes;
                    if AudioQueueEnqueueBuffer(queue, buffer, 0, std::ptr::null()) == 0
                        && AudioQueueStart(queue, std::ptr::null()) == 0
                    {
                        std::thread::sleep(std::time::Duration::from_secs_f64(seconds + 0.25));
                    }
                }
                AudioQueueDispose(queue, 1);
            }
        });
    }

    #[cfg(windows)]
    pub fn play(layers: &'static [Layer], cue: Cue) {
        use std::sync::Mutex;

        const RATE: u32 = 44_100;
        const SND_ASYNC: u32 = 0x0001;
        const SND_NODEFAULT: u32 = 0x0002;
        const SND_MEMORY: u32 = 0x0004;

        #[link(name = "winmm")]
        unsafe extern "system" {
            fn PlaySoundW(sound: *const u8, module: *mut std::ffi::c_void, flags: u32) -> i32;
        }

        // PlaySound reads the bytes while it plays, after returning, so the last few stay alive.
        // It plays one sound at a time: a new cue cuts off the one before.
        static RECENT: Mutex<Vec<Vec<u8>>> = Mutex::new(Vec::new());

        let samples = render(layers, cue, RATE as f32, noise);
        let data = (samples.len() * 2) as u32;
        let mut wav = Vec::with_capacity(44 + data as usize);
        wav.extend_from_slice(b"RIFF");
        wav.extend_from_slice(&(36 + data).to_le_bytes());
        wav.extend_from_slice(b"WAVEfmt ");
        wav.extend_from_slice(&16u32.to_le_bytes());
        wav.extend_from_slice(&1u16.to_le_bytes()); // PCM
        wav.extend_from_slice(&1u16.to_le_bytes()); // mono
        wav.extend_from_slice(&RATE.to_le_bytes());
        wav.extend_from_slice(&(RATE * 2).to_le_bytes());
        wav.extend_from_slice(&2u16.to_le_bytes());
        wav.extend_from_slice(&16u16.to_le_bytes());
        wav.extend_from_slice(b"data");
        wav.extend_from_slice(&data.to_le_bytes());
        for sample in samples {
            wav.extend_from_slice(&((sample * i16::MAX as f32) as i16).to_le_bytes());
        }

        let Ok(mut recent) = RECENT.lock() else { return };
        // SAFETY: the bytes are a complete WAV file and stay in `RECENT` past this cue's end.
        unsafe { PlaySoundW(wav.as_ptr(), std::ptr::null_mut(), SND_MEMORY | SND_ASYNC | SND_NODEFAULT) };
        recent.push(wav);
        if recent.len() > 4 {
            recent.remove(0);
        }
    }

    #[cfg(all(unix, not(any(target_os = "macos", target_os = "ios")), not(target_arch = "wasm32")))]
    pub fn play(layers: &'static [Layer], cue: Cue) {
        use std::ffi::{c_char, c_int, c_void};
        use std::sync::OnceLock;

        const RATE: u32 = 48_000;

        #[repr(C)]
        struct SampleSpec {
            format: c_int,
            rate: u32,
            channels: u8,
        }

        type New = unsafe extern "C" fn(
            *const c_char,
            *const c_char,
            c_int,
            *const c_char,
            *const c_char,
            *const SampleSpec,
            *const c_void,
            *const c_void,
            *mut c_int,
        ) -> *mut c_void;
        type Write = unsafe extern "C" fn(*mut c_void, *const c_void, usize, *mut c_int) -> c_int;
        type Drain = unsafe extern "C" fn(*mut c_void, *mut c_int) -> c_int;
        type Free = unsafe extern "C" fn(*mut c_void);

        unsafe extern "C" {
            fn dlopen(path: *const c_char, flags: c_int) -> *mut c_void;
            fn dlsym(library: *mut c_void, name: *const c_char) -> *mut c_void;
        }

        struct Pulse {
            new: New,
            write: Write,
            drain: Drain,
            free: Free,
        }

        // PulseAudio (or PipeWire's stand-in for it) is loaded at run time, so the app still
        // starts, silently, on a system without it.
        static PULSE: OnceLock<Option<Pulse>> = OnceLock::new();
        let Some(pulse) = PULSE.get_or_init(|| {
            // SAFETY: the library and symbol names are NUL-terminated, and each symbol is cast to
            // its documented libpulse-simple signature.
            unsafe {
                let library = dlopen(c"libpulse-simple.so.0".as_ptr(), 2);
                if library.is_null() {
                    return None;
                }
                let symbol = |name: &std::ffi::CStr| {
                    let symbol = dlsym(library, name.as_ptr());
                    (!symbol.is_null()).then_some(symbol)
                };
                Some(Pulse {
                    new: std::mem::transmute::<*mut c_void, New>(symbol(c"pa_simple_new")?),
                    write: std::mem::transmute::<*mut c_void, Write>(symbol(c"pa_simple_write")?),
                    drain: std::mem::transmute::<*mut c_void, Drain>(symbol(c"pa_simple_drain")?),
                    free: std::mem::transmute::<*mut c_void, Free>(symbol(c"pa_simple_free")?),
                })
            }
        }) else {
            return;
        };

        let samples = render(layers, cue, RATE as f32, noise);
        std::thread::spawn(move || {
            // PA_SAMPLE_FLOAT32LE, PA_STREAM_PLAYBACK.
            let spec = SampleSpec { format: 5, rate: RATE, channels: 1 };
            let (no_server, no_device) = (std::ptr::null(), std::ptr::null());
            let (default_map, default_buffering) = (std::ptr::null(), std::ptr::null());
            // SAFETY: the strings are NUL-terminated, `spec` outlives the call, and the
            // connection is freed once, after draining.
            unsafe {
                let stream = (pulse.new)(
                    no_server,
                    c"hyuskui".as_ptr(),
                    1,
                    no_device,
                    c"sound".as_ptr(),
                    &spec,
                    default_map,
                    default_buffering,
                    std::ptr::null_mut(),
                );
                if stream.is_null() {
                    return;
                }
                if (pulse.write)(stream, samples.as_ptr() as *const c_void, samples.len() * 4, std::ptr::null_mut()) == 0 {
                    (pulse.drain)(stream, std::ptr::null_mut());
                }
                (pulse.free)(stream);
            }
        });
    }

    #[cfg(not(any(
        all(target_arch = "wasm32", target_os = "unknown"),
        target_os = "macos",
        target_os = "ios",
        windows,
        all(unix, not(any(target_os = "macos", target_os = "ios")), not(target_arch = "wasm32"))
    )))]
    pub fn play(_layers: &'static [Layer], _cue: Cue) {}
}
