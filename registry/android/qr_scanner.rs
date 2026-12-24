//! A Material 3 QR code scanner: a full-screen camera view with corner brackets that tilt and snap
//! to a code once it's read, then a bottom sheet with what it says. An Ethereum address (or an
//! `ethereum:` payment link) is titled as one, with Use address and Scan again; anything else is a
//! QR code. The camera only reads codes: nothing is recorded or saved.
//!
//! Before Android's own prompt, a page says what the camera is for. If the answer is no, the
//! scanner says the camera is off and opens the app's page in Settings.
//!
//! Camera2 and the ZXing decoder live in a Java class, `dev.hyuskui.qr.HyuskuiQrScanner`, that your
//! Gradle app compiles with `com.google.zxing:core:3.5.3`. Rust polls it for frames and codes on
//! GPUI's thread. See /docs/android/qr-scanner for the Java file and the Gradle and manifest lines.
//! Off Android (the docs' web previews), or with [`QrScanner::demo`], it scans a drawn sample code.

use std::{rc::Rc, sync::Arc, time::Duration};

use gpui::{
    canvas, div, img, linear_color_stop, linear_gradient, point, prelude::*, px, size, App, AsyncApp, ElementId,
    FontWeight, LineCap, LineJoin, ObjectFit, PathBuilder, PathStyle, Pixels, Point, RenderImage,
    SharedString, Size, StrokeOptions, Subscription, Task, Window,
};

use crate::android::kit::{clock, colors, modal_focus, on_back, safe_area, symbols, text, Colors, Motion, TypeScale, SPRING};
use crate::android::top_app_bar::icon_button;
use crate::icons::icon;
use crate::ui::onchain::{payment_address, Address};

/// Material Symbols' `qr_code_scanner`, `videocam_off` (filled) and `flashlight_on` (filled).
pub const QR_CODE_SCANNER: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 48 48"><path fill="black" d="M19 13V19H13V13H19ZM22 10H10V22H22V10ZM19 29V35H13V29H19ZM22 26H10V38H22V26ZM35 13V19H29V13H35ZM38 10H26V22H38V10ZM26 26H29V29H26V26ZM29 29H32V32H29V29ZM32 26H35V29H32V26ZM26 32H29V35H26V32ZM29 35H32V38H29V35ZM32 32H35V35H32V32ZM35 29H38V32H35V29ZM35 35H38V38H35V35ZM44 14H40V8H34V4H44V14ZM44 44V34H40V40H34V44H44ZM4 44H14V40H8V34H4V44ZM4 4V14H8V8H14V4H4Z"/></svg>"#;
pub const VIDEOCAM_OFF: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 48 48"><path fill="black" d="M44 35L36 27V30.35L13.65 8H32C33.1 8 34.0417 8.39167 34.825 9.175C35.6083 9.95833 36 10.9 36 12V21L44 13V35ZM41.1 46.7L1.3 6.9L4.1 4.1L43.9 43.9L41.1 46.7ZM8 8L36 36C36 37.1 35.6083 38.0417 34.825 38.825C34.0417 39.6083 33.1 40 32 40H8C6.9 40 5.95833 39.6083 5.175 38.825C4.39167 38.0417 4 37.1 4 36V12C4 10.9 4.39167 9.95833 5.175 9.175C5.95833 8.39167 6.9 8 8 8Z"/></svg>"#;
pub const FLASHLIGHT: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24"><path fill="black" d="M8 22V11L6 8V2H18V8L16 11V22H8ZM12 15.5C11.5833 15.5 11.2292 15.3542 10.9375 15.0625C10.6458 14.7708 10.5 14.4167 10.5 14C10.5 13.5833 10.6458 13.2292 10.9375 12.9375C11.2292 12.6458 11.5833 12.5 12 12.5C12.4167 12.5 12.7708 12.6458 13.0625 12.9375C13.3542 13.2292 13.5 13.5833 13.5 14C13.5 14.4167 13.3542 14.7708 13.0625 15.0625C12.7708 15.3542 12.4167 15.5 12 15.5ZM8 5H16V4H8V5ZM16 7H8V7.4L10 10.4V20H14V10.4L16 7.4V7Z"/></svg>"#;

/// Side of the resting viewfinder, where the brackets wait for a code.
const VIEWFINDER: f32 = 260.0;
/// How far down the screen the viewfinder's center sits.
const VIEWFINDER_Y: f32 = 0.485;
/// The brackets around a found code reach this far past it, as a share of its size.
const OUTSET: f32 = 1.32;
const BRACKET: f32 = 42.0;
const BRACKET_RADIUS: f32 = 18.0;
const HOLE_RADIUS: f32 = 24.0;
/// How long the demo camera takes to "find" its sample code.
const DEMO_FIND: Duration = Duration::from_millis(1600);
const DEMO_ADDRESS: &str = "0x71C7656EC7ab88b098defB751B7401B5f6d8976F";

type Handler = Rc<dyn Fn(&mut Window, &mut App)>;
type UseHandler = Rc<dyn Fn(&Scan, &mut Window, &mut App)>;

/// A code the scanner read.
#[derive(Clone, Debug, PartialEq)]
pub struct Scan {
    /// Everything the code says, as read.
    pub text: SharedString,
    /// The address to pay, when the code is an Ethereum address or an `ethereum:` payment link.
    pub address: Option<Address>,
}

impl Scan {
    pub fn new(text: impl Into<SharedString>) -> Self {
        let text = text.into();
        let address = payment_address(&text);
        Self { text, address }
    }

    /// The sheet's title: "Ethereum address" or "QR code".
    pub fn title(&self) -> &'static str {
        if self.address.is_some() { "Ethereum address" } else { "QR code" }
    }

    /// What the sheet shows: the checksummed address, or the text.
    pub fn display(&self) -> SharedString {
        match &self.address {
            Some(address) => address.checksummed().into(),
            None => self.text.clone(),
        }
    }
}

#[derive(IntoElement)]
pub struct QrScanner {
    id: ElementId,
    demo: bool,
    haptics: bool,
    on_use: Option<UseHandler>,
    on_close: Option<Handler>,
}

impl QrScanner {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self { id: id.into(), demo: !cfg!(target_os = "android"), haptics: true, on_use: None, on_close: None }
    }

    /// Scans a drawn sample code instead of the camera, for previews and screenshots. On by default
    /// off Android, where there is no camera to use.
    pub fn demo(mut self, demo: bool) -> Self {
        self.demo = demo || !cfg!(target_os = "android");
        self
    }

    /// Plays the success haptic when a code is read, through `crate::ui::haptics`. On by default.
    pub fn haptics(mut self, haptics: bool) -> Self {
        self.haptics = haptics;
        self
    }

    /// Called by the sheet's Use button with what was read.
    pub fn on_use(mut self, handler: impl Fn(&Scan, &mut Window, &mut App) + 'static) -> Self {
        self.on_use = Some(Rc::new(handler));
        self
    }

    /// Called by the close button and by Back.
    pub fn on_close(mut self, handler: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_close = Some(Rc::new(handler));
        self
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Access {
    Granted,
    NotAsked,
    /// Android said no but would ask again.
    AskAgain,
    Denied,
    NoCamera,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Phase {
    Permission,
    Asking,
    Scanning,
    Detected,
    CameraOff,
    NoCamera,
}

/// A frame for the preview: upright BGRA pixels.
struct Frame {
    width: u32,
    height: u32,
    bgra: Vec<u8>,
}

struct Found {
    scan: Scan,
    /// The code's corners on screen, clockwise from its top-left.
    corners: [Point<f32>; 4],
}

struct ScannerState {
    camera: Camera,
    phase: Phase,
    image: Option<Arc<RenderImage>>,
    /// The last frame's size, to map a code's corners from frame to screen.
    frame_size: Size<f32>,
    found: Option<Found>,
    snap: Motion,
    sheet: Motion,
    torch: bool,
    light_bars: bool,
    /// The theme is dark, so the app's own status bar icons are light.
    dark: bool,
    started_at: Duration,
    poll: Option<Task<()>>,
    _activation: Subscription,
}

impl Drop for ScannerState {
    fn drop(&mut self) {
        self.camera.stop();
        // Hand the status bar back as the theme has it.
        if self.light_bars != self.dark {
            set_light_bars(self.dark);
        }
    }
}

impl RenderOnce for QrScanner {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let demo = self.demo;
        let state = window.use_keyed_state(self.id.clone(), cx, |window, cx| ScannerState {
            // Android leaves the camera open behind another app, with its privacy dot showing;
            // close it when the app leaves the screen. The next frame back opens it again.
            _activation: cx.observe_window_activation(window, |s: &mut ScannerState, window, _| {
                if window.is_window_active() {
                    window.refresh();
                } else if s.camera.running() {
                    s.camera.stop();
                    s.torch = false;
                    s.started_at = Duration::ZERO;
                }
            }),
            camera: Camera::new(demo),
            phase: Phase::Permission,
            image: None,
            frame_size: size(1.0, 1.0),
            found: None,
            snap: Motion::new(0.0),
            sheet: Motion::new(0.0),
            torch: false,
            light_bars: false,
            dark: false,
            started_at: Duration::ZERO,
            poll: None,
        });
        let now = clock(cx);
        let viewport = window.viewport_size();
        let view = size(f32::from(viewport.width), f32::from(viewport.height));
        let dark = crate::android::kit::is_dark(crate::theme::ActiveTheme::theme(cx));

        // Move between phases and take the camera's newest frame and code.
        let (stale, moving, wait, read) = state.update(cx, |s, _| {
            let scanning = s.phase == Phase::Scanning;
            let (stale, moving, wait) = s.step(now, view);
            (stale, moving, wait, scanning && s.phase == Phase::Detected)
        });
        if read && self.haptics {
            crate::ui::haptics::notification(crate::ui::haptics::Notification::Success, cx);
        }
        for image in stale {
            window.drop_image(image).ok();
        }
        if moving {
            window.request_animation_frame();
        }
        if let Some(wait) = wait {
            poll_after(&state, wait, window, cx);
        }

        let (phase, light) = {
            let s = state.read(cx);
            (s.phase, matches!(s.phase, Phase::Scanning | Phase::Detected))
        };
        state.update(cx, |s, _| {
            // Light status bar icons over the camera; the theme's again on the other pages.
            let want = light || dark;
            if s.light_bars != want || s.dark != dark {
                s.light_bars = want;
                s.dark = dark;
                set_light_bars(want);
            }
        });

        let focus = modal_focus((self.id.clone(), "focus"), true, window, cx);
        let close = self.on_close.clone();
        let page = match phase {
            Phase::Scanning | Phase::Detected => camera_page(&self, &state, view, window, cx).into_any_element(),
            Phase::Permission | Phase::Asking => message_page(
                &self,
                &state,
                QR_CODE_SCANNER,
                "Scan QR codes",
                "The camera is used only to read QR codes. Nothing is recorded or saved.",
                Some("Continue"),
                window,
                cx,
            )
            .into_any_element(),
            Phase::CameraOff => message_page(
                &self,
                &state,
                VIDEOCAM_OFF,
                "Camera access is off",
                "To scan QR codes, allow camera access in Settings.",
                Some("Open settings"),
                window,
                cx,
            )
            .into_any_element(),
            Phase::NoCamera => message_page(
                &self,
                &state,
                VIDEOCAM_OFF,
                "No camera",
                "This device has no camera to scan QR codes with.",
                None,
                window,
                cx,
            )
            .into_any_element(),
        };

        // Back closes the sheet first, then the scanner.
        let back: Handler = {
            let state = state.clone();
            Rc::new(move |window: &mut Window, cx: &mut App| {
                if state.read(cx).phase == Phase::Detected {
                    state.update(cx, |s, _| s.scan_again());
                    window.refresh();
                } else if let Some(close) = close.as_ref() {
                    close(window, cx);
                }
            })
        };
        on_back(
            div()
                .id(self.id.clone())
                .track_focus(&focus)
                .relative()
                .size_full()
                .overflow_hidden()
                .font_family(text::FONT)
                .child(page),
            Some(back),
        )
    }
}

impl ScannerState {
    /// Advances the scanner one frame. Returns images to free, whether to draw again next frame,
    /// and how long to wait before checking again when nothing is moving.
    fn step(&mut self, now: Duration, view: Size<f32>) -> (Vec<Arc<RenderImage>>, bool, Option<Duration>) {
        let mut stale = Vec::new();
        let mut wait = None;
        match self.phase {
            Phase::Permission | Phase::CameraOff => match self.camera.access() {
                Access::Granted => self.begin(now),
                Access::NoCamera => self.phase = Phase::NoCamera,
                Access::NotAsked => self.phase = Phase::Permission,
                // Coming back from Settings with the camera on starts scanning.
                Access::AskAgain | Access::Denied => {
                    if self.phase == Phase::Permission {
                        self.phase = Phase::CameraOff;
                    }
                    wait = Some(Duration::from_millis(500));
                }
            },
            Phase::Asking => {
                if self.camera.asking() {
                    wait = Some(Duration::from_millis(100));
                } else {
                    match self.camera.access() {
                        Access::Granted => self.begin(now),
                        Access::NoCamera => self.phase = Phase::NoCamera,
                        _ => self.phase = Phase::CameraOff,
                    }
                }
            }
            _ => {}
        }
        if self.phase == Phase::Scanning {
            // Android takes the camera away when the app leaves the screen; take it back.
            if !self.camera.running() && now.saturating_sub(self.started_at) > Duration::from_secs(1) {
                self.started_at = now;
                self.camera.start(now);
            }
            if let Some(frame) = self.camera.frame() {
                self.frame_size = size(frame.width as f32, frame.height as f32);
                if let Some(image) = render_image(frame) {
                    stale.extend(self.image.replace(image));
                }
            }
            if let Some((text, corners)) = self.camera.code(now, view) {
                // Freeze on the frame the code was read from, so the brackets land on it.
                if let Some(frame) = self.camera.code_frame() {
                    self.frame_size = size(frame.width as f32, frame.height as f32);
                    if let Some(image) = render_image(frame) {
                        stale.extend(self.image.replace(image));
                    }
                }
                let frame = if self.camera.demo { view } else { self.frame_size };
                let corners = clockwise(corners.map(|p| cover(p, frame, view)));
                self.found = Some(Found { scan: Scan::new(text), corners });
                self.phase = Phase::Detected;
                self.snap.animate_with(100.0, SPRING);
                self.sheet.animate_with(100.0, SPRING);
            }
        }
        let snapping = self.snap.tick(now);
        let sliding = self.sheet.tick(now);
        let moving = self.phase == Phase::Scanning || snapping || sliding;
        (stale, moving, wait)
    }

    fn begin(&mut self, now: Duration) {
        self.phase = Phase::Scanning;
        self.started_at = now;
        self.camera.start(now);
    }

    fn scan_again(&mut self) {
        self.found = None;
        self.phase = Phase::Scanning;
        self.snap.animate_with(0.0, SPRING);
        self.sheet.animate_with(0.0, SPRING);
        self.camera.resume();
    }

    fn set_torch(&mut self, on: bool) {
        self.torch = on;
        self.camera.set_torch(on);
    }
}

/// Redraws the window after `wait`, for phases that only change when the outside world does: the
/// system prompt closing, or the camera turned on in Settings.
fn poll_after(state: &gpui::Entity<ScannerState>, wait: Duration, window: &mut Window, cx: &mut App) {
    if state.read(cx).poll.is_some() {
        return;
    }
    let handle = window.window_handle();
    let entity = state.downgrade();
    let task = cx.spawn(async move |cx: &mut AsyncApp| {
        cx.background_executor().timer(wait).await;
        entity.update(cx, |s, _| s.poll = None).ok();
        handle.update(cx, |_, window, _| window.refresh()).ok();
    });
    state.update(cx, |s, _| s.poll = Some(task));
}

/// Maps a point given as fractions of a `frame` drawn to cover `view` (centered, cropped) onto
/// the view.
fn cover(p: Point<f32>, frame: Size<f32>, view: Size<f32>) -> Point<f32> {
    let scale = (view.width / frame.width).max(view.height / frame.height);
    let offset = point((view.width - frame.width * scale) / 2.0, (view.height - frame.height * scale) / 2.0);
    point(offset.x + p.x * frame.width * scale, offset.y + p.y * frame.height * scale)
}

#[cfg(target_os = "android")]
fn render_image(frame: Frame) -> Option<Arc<RenderImage>> {
    let buffer = image::RgbaImage::from_raw(frame.width, frame.height, frame.bgra)?;
    Some(Arc::new(RenderImage::new(vec![image::Frame::new(buffer)])))
}

#[cfg(not(target_os = "android"))]
fn render_image(_: Frame) -> Option<Arc<RenderImage>> {
    None
}

/// The corners in clockwise order on screen, whichever way the decoder listed them (AVFoundation
/// goes counter-clockwise), so the brackets don't fold through the middle as they snap.
fn clockwise(c: [Point<f32>; 4]) -> [Point<f32>; 4] {
    let area: f32 = (0..4).map(|i| c[i].x * c[(i + 1) % 4].y - c[(i + 1) % 4].x * c[i].y).sum();
    // Screen y points down, so clockwise corners add up to a positive area.
    if area < 0.0 { [c[0], c[3], c[2], c[1]] } else { c }
}

fn lerp(a: Point<f32>, b: Point<f32>, t: f32) -> Point<f32> {
    point(a.x + (b.x - a.x) * t, a.y + (b.y - a.y) * t)
}

fn resting(view: Size<f32>) -> [Point<f32>; 4] {
    let (cx, cy, h) = (view.width / 2.0, view.height * VIEWFINDER_Y, VIEWFINDER / 2.0);
    [point(cx - h, cy - h), point(cx + h, cy - h), point(cx + h, cy + h), point(cx - h, cy + h)]
}

/// The brackets' corners now: resting, snapped around the found code, or on the way between.
fn bracket_corners(state: &ScannerState, view: Size<f32>) -> [Point<f32>; 4] {
    let rest = resting(view);
    let t = (state.snap.value() / 100.0).max(0.0);
    let Some(found) = &state.found else { return rest };
    let center = found.corners.iter().fold(point(0.0, 0.0), |a, p| point(a.x + p.x / 4.0, a.y + p.y / 4.0));
    let around = found.corners.map(|p| point(center.x + (p.x - center.x) * OUTSET, center.y + (p.y - center.y) * OUTSET));
    // Match each resting corner to the nearest code corner, so a code held upside down doesn't
    // send the brackets spinning around it.
    let start = (0..4)
        .min_by(|&a, &b| {
            let d = |k: usize| (0..4).map(|i| dist(rest[i], around[(i + k) % 4])).sum::<f32>();
            d(a).total_cmp(&d(b))
        })
        .unwrap_or(0);
    std::array::from_fn(|i| lerp(rest[i], around[(i + start) % 4], t))
}

fn dist(a: Point<f32>, b: Point<f32>) -> f32 {
    ((a.x - b.x).powi(2) + (a.y - b.y).powi(2)).sqrt()
}

fn unit(from: Point<f32>, to: Point<f32>) -> Point<f32> {
    let d = dist(from, to).max(0.001);
    point((to.x - from.x) / d, (to.y - from.y) / d)
}

fn at(p: Point<f32>) -> Point<Pixels> {
    point(px(p.x), px(p.y))
}

fn along(p: Point<f32>, dir: Point<f32>, by: f32) -> Point<f32> {
    point(p.x + dir.x * by, p.y + dir.y * by)
}

/// The dimming over the camera, with a rounded hole where the brackets are.
fn scrim_path(view: Size<f32>, quad: [Point<f32>; 4], origin: Point<Pixels>) -> Option<gpui::Path> {
    let mut path = PathBuilder::fill();
    path.translate(origin);
    path.add_polygon(
        &[at(point(0.0, 0.0)), at(point(view.width, 0.0)), at(point(view.width, view.height)), at(point(0.0, view.height))],
        true,
    );
    for i in 0..4 {
        let (p, next, prev) = (quad[i], quad[(i + 1) % 4], quad[(i + 3) % 4]);
        let r = HOLE_RADIUS.min(dist(p, next) / 2.0).min(dist(p, prev) / 2.0);
        let from = along(p, unit(p, prev), r);
        let to = along(p, unit(p, next), r);
        if i == 0 {
            path.move_to(at(from));
        } else {
            path.line_to(at(from));
        }
        path.curve_to(at(to), at(p));
    }
    path.close();
    path.build().ok()
}

/// Four rounded corner brackets on a quad.
fn bracket_path(quad: [Point<f32>; 4], origin: Point<Pixels>) -> Option<gpui::Path> {
    let mut path = PathBuilder::stroke(px(4.0)).with_style(PathStyle::Stroke(StrokeOptions {
        line_width: 4.0,
        line_cap: LineCap::Round,
        line_join: LineJoin::Round,
        ..Default::default()
    }));
    path.translate(origin);
    for i in 0..4 {
        let (p, next, prev) = (quad[i], quad[(i + 1) % 4], quad[(i + 3) % 4]);
        let arm = BRACKET.min(dist(p, next) * 0.4).min(dist(p, prev) * 0.4);
        let r = BRACKET_RADIUS.min(arm);
        let (a, b) = (unit(p, prev), unit(p, next));
        path.move_to(at(along(p, a, arm)));
        path.line_to(at(along(p, a, r)));
        path.curve_to(at(along(p, b, r)), at(p));
        path.line_to(at(along(p, b, arm)));
    }
    path.build().ok()
}

fn camera_page(
    scanner: &QrScanner,
    state: &gpui::Entity<ScannerState>,
    view: Size<f32>,
    window: &mut Window,
    cx: &mut App,
) -> impl IntoElement {
    // The camera pages are dark whatever the theme, like the camera itself.
    let c = Colors::dark();
    let insets = safe_area(window, cx);
    let s = state.read(cx);
    let quad = bracket_corners(s, view);
    let t = (s.snap.value() / 100.0).clamp(0.0, 1.0);
    let scrim = gpui::black().opacity(0.55 + 0.07 * t);
    let detected = s.phase == Phase::Detected;
    let sheet = (s.sheet.value() / 100.0).clamp(0.0, 1.1);
    let has_torch = s.camera.has_torch();
    let torch = s.torch;
    let demo = s.camera.demo;
    let image = s.image.clone();
    let found = s.found.as_ref().map(|f| f.scan.clone());
    let close = scanner.on_close.clone();

    let backdrop = if demo {
        demo_scene(view).into_any_element()
    } else {
        div()
            .absolute()
            .inset_0()
            .bg(gpui::black())
            .when_some(image, |this, image| this.child(img(image).size_full().object_fit(ObjectFit::Cover)))
            .into_any_element()
    };

    let mut page = div()
        .relative()
        .size_full()
        .bg(gpui::black())
        .text_color(c.on_surface)
        .child(backdrop)
        .child(
            canvas(
                move |_, _, _| (),
                move |bounds, _, window, _| {
                    if let Some(path) = scrim_path(view, quad, bounds.origin) {
                        window.paint_path(path, scrim);
                    }
                    if let Some(path) = bracket_path(quad, bounds.origin) {
                        window.paint_path(path, gpui::white());
                    }
                },
            )
            .absolute()
            .inset_0(),
        )
        .child(
            div()
                .absolute()
                .top(insets.top)
                .left_0()
                .right_0()
                .h(px(64.0))
                .px(px(4.0))
                .flex()
                .items_center()
                .gap(px(4.0))
                .child(icon_button("qr-close", symbols::CLOSE, c.on_surface, move |window, cx| {
                    if let Some(close) = close.as_ref() {
                        close(window, cx);
                    }
                }))
                .child(div().text_size(px(22.0)).line_height(px(28.0)).font_weight(FontWeight::MEDIUM).child("Scan QR code")),
        );

    if !detected {
        let hint_top = view.height * VIEWFINDER_Y + VIEWFINDER / 2.0 + 28.0;
        page = page.child(
            div()
                .absolute()
                .left_0()
                .right_0()
                .top(px(hint_top))
                .flex()
                .justify_center()
                .type_scale(text::BODY_LARGE)
                .child("Point your camera at a QR code"),
        );
        if has_torch {
            let state = state.clone();
            page = page.child(
                div().absolute().left_0().right_0().bottom(insets.bottom + px(56.0)).flex().justify_center().child(
                    div()
                        .id("qr-torch")
                        .size(px(56.0))
                        .rounded_full()
                        .flex()
                        .items_center()
                        .justify_center()
                        .cursor_pointer()
                        .bg(if torch { c.primary } else { c.secondary_container })
                        .active(|s| s.opacity(0.88))
                        .child(
                            icon(FLASHLIGHT)
                                .size(px(24.0))
                                .text_color(if torch { c.on_primary } else { c.on_secondary_container }),
                        )
                        .on_click(move |_, window, cx| {
                            state.update(cx, |s, _| s.set_torch(!torch));
                            window.refresh();
                        }),
                ),
            );
        }
    }

    if let Some(scan) = found {
        page = page.child(result_sheet(scanner, state, &scan, sheet, insets.bottom, &c));
    }
    page
}

fn result_sheet(
    scanner: &QrScanner,
    state: &gpui::Entity<ScannerState>,
    scan: &Scan,
    shown: f32,
    bottom: Pixels,
    c: &Colors,
) -> impl IntoElement {
    let on_use = scanner.on_use.clone();
    let use_scan = scan.clone();
    let again = state.clone();
    let label = if scan.address.is_some() { "Use address" } else { "Use code" };
    div()
        .id("qr-sheet")
        .occlude()
        .absolute()
        .left_0()
        .right_0()
        .bottom(px(-(1.0 - shown) * 400.0))
        .rounded_t(px(28.0))
        .bg(c.surface_container_low)
        .pb(bottom + px(32.0))
        .flex()
        .flex_col()
        .items_center()
        .child(div().h(px(36.0)).flex().justify_center().pt(px(16.0)).child(
            div().w(px(32.0)).h(px(4.0)).rounded(px(2.0)).bg(c.on_surface_variant),
        ))
        .child(
            div()
                .w_full()
                .px(px(24.0))
                .pt(px(8.0))
                .pb(px(24.0))
                .flex()
                .flex_col()
                .gap(px(8.0))
                .child(div().type_scale(text::HEADLINE_SMALL).text_color(c.on_surface).child(scan.title()))
                .child(
                    // A long link shouldn't push the sheet off the top.
                    div().type_scale(text::BODY_LARGE).text_color(c.on_surface_variant).line_clamp(6).child(scan.display()),
                ),
        )
        .child(
            div()
                .w_full()
                .px(px(16.0))
                .flex()
                .flex_col()
                .items_center()
                .gap(px(8.0))
                .child(filled_button("qr-use", label, c, move |window, cx| {
                    if let Some(on_use) = on_use.as_ref() {
                        on_use(&use_scan, window, cx);
                    }
                }))
                .child(crate::android::kit::text_button("qr-again", "Scan again", c.primary, move |window, cx| {
                    again.update(cx, |s, _| s.scan_again());
                    window.refresh();
                })),
        )
}

/// A medium filled button: a 56dp pill in the primary color.
fn filled_button(
    id: &'static str,
    label: &'static str,
    c: &Colors,
    handler: impl Fn(&mut Window, &mut App) + 'static,
) -> impl IntoElement {
    div()
        .id(id)
        .h(px(56.0))
        .px(px(24.0))
        .rounded_full()
        .flex()
        .items_center()
        .justify_center()
        .cursor_pointer()
        .bg(c.primary)
        .text_color(c.on_primary)
        .type_scale(text::TITLE_MEDIUM)
        .font_weight(FontWeight::MEDIUM)
        .active(|s| s.opacity(0.9))
        .child(label)
        .on_click(move |_, window, cx| handler(window, cx))
}

fn message_page(
    scanner: &QrScanner,
    state: &gpui::Entity<ScannerState>,
    symbol: &'static [u8],
    title: &'static str,
    body: &'static str,
    action: Option<&'static str>,
    window: &mut Window,
    cx: &mut App,
) -> impl IntoElement {
    let c = colors(cx);
    let insets = safe_area(window, cx);
    let close = scanner.on_close.clone();
    let phase = state.read(cx).phase;
    let state = state.clone();
    div()
        .size_full()
        .bg(c.surface)
        .text_color(c.on_surface)
        .flex()
        .flex_col()
        .pt(insets.top)
        .pb(insets.bottom)
        .child(div().flex_none().h(px(64.0)).px(px(4.0)).flex().items_center().gap(px(4.0)).child(icon_button(
            "qr-close",
            symbols::CLOSE,
            c.on_surface,
            move |window, cx| {
                if let Some(close) = close.as_ref() {
                    close(window, cx);
                }
            },
        )).child(div().text_size(px(22.0)).line_height(px(28.0)).font_weight(FontWeight::MEDIUM).child("Scan QR code")))
        .child(
            div()
                .flex_1()
                .flex()
                .flex_col()
                .items_center()
                .justify_center()
                .px(px(32.0))
                .pb(px(96.0))
                .gap(px(16.0))
                .child(icon(symbol).size(px(48.0)).text_color(c.on_surface_variant))
                .child(div().type_scale(text::HEADLINE_SMALL).text_center().child(title))
                .child(div().type_scale(text::BODY_MEDIUM).text_center().text_color(c.on_surface_variant).child(body))
                .when_some(action, |this, label| {
                    this.child(div().h(px(8.0))).child(filled_button("qr-action", label, &c, move |window, cx| {
                        state.update(cx, |s, _| match phase {
                            Phase::Permission => {
                                s.phase = Phase::Asking;
                                s.camera.request();
                            }
                            _ => s.camera.open_settings(),
                        });
                        window.refresh();
                    }))
                }),
        )
}

/// What the demo camera "sees": a dim room and a card with a sample code, tilted a little.
fn demo_scene(view: Size<f32>) -> impl IntoElement {
    div()
        .absolute()
        .inset_0()
        .bg(linear_gradient(139.0, linear_color_stop(gpui::rgb(0x3b3833), 0.14), linear_color_stop(gpui::rgb(0x121214), 0.86)))
        .child(
            canvas(
                move |_, _, _| (),
                move |bounds, _, window, _| {
                    let (card, code) = demo_card(view);
                    let mut fill = PathBuilder::fill();
                    fill.translate(bounds.origin);
                    fill.add_polygon(&card.map(at), true);
                    if let Ok(path) = fill.build() {
                        window.paint_path(path, gpui::rgb(0xedebe3));
                    }
                    let Ok(qr) = hyuskui_qrcode::QrCode::encode_text(DEMO_ADDRESS, hyuskui_qrcode::Ecc::Medium) else {
                        return;
                    };
                    let n = qr.size();
                    let mut modules = PathBuilder::fill();
                    modules.translate(bounds.origin);
                    let cell = |x: f32, y: f32| {
                        let (u, v) = (x / n as f32, y / n as f32);
                        let top = lerp(code[0], code[1], u);
                        let bottom = lerp(code[3], code[2], u);
                        at(lerp(top, bottom, v))
                    };
                    for y in 0..n {
                        for x in 0..n {
                            if qr.module(x, y) {
                                let (x, y) = (x as f32, y as f32);
                                modules.add_polygon(&[cell(x, y), cell(x + 1.0, y), cell(x + 1.0, y + 1.0), cell(x, y + 1.0)], true);
                            }
                        }
                    }
                    if let Ok(path) = modules.build() {
                        window.paint_path(path, gpui::black());
                    }
                },
            )
            .absolute()
            .inset_0(),
        )
}

/// The demo card's and its code's corners on screen, clockwise from the top-left.
fn demo_card(view: Size<f32>) -> ([Point<f32>; 4], [Point<f32>; 4]) {
    let center = point(view.width / 2.0, view.height * VIEWFINDER_Y);
    let angle = 4.0_f32.to_radians();
    let square = |side: f32| -> [Point<f32>; 4] {
        let h = side / 2.0;
        [(-h, -h), (h, -h), (h, h), (-h, h)].map(|(x, y)| {
            point(center.x + x * angle.cos() - y * angle.sin(), center.y + x * angle.sin() + y * angle.cos())
        })
    };
    (square(205.0), square(175.0))
}

fn set_light_bars(light: bool) {
    #[cfg(target_os = "android")]
    {
        let icons = if light { gpui_mobile::StatusBarContentStyle::Light } else { gpui_mobile::StatusBarContentStyle::Dark };
        gpui_mobile::set_system_chrome_with_navigation_bar_style(
            &gpui_mobile::SystemChromeStyle { status_bar_style: icons, ..Default::default() },
            icons,
        );
    }
    #[cfg(not(target_os = "android"))]
    let _ = light;
}

/// The camera: the Java helper on Android, or the demo's drawn code.
struct Camera {
    demo: bool,
    /// Demo only: whether the prompt was answered, and when scanning started.
    demo_granted: bool,
    demo_since: Option<Duration>,
}

impl Camera {
    fn new(demo: bool) -> Self {
        Self { demo, demo_granted: false, demo_since: None }
    }

    fn access(&self) -> Access {
        if self.demo {
            return if self.demo_granted { Access::Granted } else { Access::NotAsked };
        }
        match native::access() {
            Some(0) => Access::Granted,
            Some(1) => Access::NotAsked,
            Some(2) => Access::AskAgain,
            Some(3) => Access::Denied,
            // No Java helper in the build reads as no camera, not as permission granted.
            _ => Access::NoCamera,
        }
    }

    fn request(&mut self) {
        if self.demo {
            self.demo_granted = true;
        } else {
            native::request_access();
        }
    }

    fn asking(&self) -> bool {
        !self.demo && native::asking()
    }

    fn open_settings(&self) {
        if !self.demo {
            native::open_settings();
        }
    }

    fn start(&mut self, now: Duration) {
        if self.demo {
            self.demo_since = Some(now);
        } else {
            native::start();
        }
    }

    /// Looks for codes again after one was read.
    fn resume(&mut self) {
        if self.demo {
            self.demo_since = None;
        } else {
            native::resume();
        }
    }

    fn stop(&mut self) {
        if !self.demo {
            native::stop();
        }
    }

    fn running(&self) -> bool {
        self.demo || native::running()
    }

    /// The demo shows the torch button too, so previews look like a phone with a flash.
    fn has_torch(&self) -> bool {
        self.demo || native::has_torch()
    }

    fn set_torch(&self, on: bool) {
        if !self.demo {
            native::set_torch(on);
        }
    }

    fn frame(&mut self) -> Option<Frame> {
        if self.demo { None } else { native::take_frame() }
    }

    fn code_frame(&mut self) -> Option<Frame> {
        if self.demo { None } else { native::take_code_frame() }
    }

    /// A code read since the last call, with its corners as fractions of the frame (of the view,
    /// for the demo).
    fn code(&mut self, now: Duration, view: Size<f32>) -> Option<(String, [Point<f32>; 4])> {
        if self.demo {
            let since = *self.demo_since.get_or_insert(now);
            if now.saturating_sub(since) < DEMO_FIND {
                return None;
            }
            self.demo_since = Some(Duration::MAX);
            let (_, code) = demo_card(view);
            return Some((DEMO_ADDRESS.into(), code.map(|p| point(p.x / view.width, p.y / view.height))));
        }
        native::take_code()
    }
}

#[cfg(target_os = "android")]
mod native {
    use gpui::{point, Point};
    use gpui_mobile::android::jni as host;
    use jni::objects::{JByteArray, JValueOwned};
    use jni::signature::MethodSignature;
    use jni::strings::JNIStr;
    use jni::{jni_sig, jni_str, JValue};

    use super::Frame;

    const CLASS: &str = "dev.hyuskui.qr.HyuskuiQrScanner";

    /// Calls a static method of the Java helper, with the Activity first when `with_activity`.
    fn call<T: Default>(
        name: &JNIStr,
        signature: &MethodSignature,
        with_activity: bool,
        extra: Option<JValue>,
        read: impl FnOnce(&mut jni::Env, JValueOwned) -> Result<T, String>,
    ) -> T {
        let result = host::with_env(|env| {
            // Polled every frame, so free each call's local references as it returns.
            env.with_local_frame(8, |env| -> jni::errors::Result<Result<T, String>> {
                Ok((|| {
                    let class = host::find_app_class(env, CLASS)?;
                    let activity = host::activity(env)?;
                    let mut args = Vec::new();
                    if with_activity {
                        args.push(JValue::Object(&activity));
                    }
                    args.extend(extra);
                    let value = env.call_static_method(&class, name, signature, &args).map_err(|e| {
                        env.exception_clear();
                        e.to_string()
                    })?;
                    read(env, value)
                })())
            })
            .map_err(|e| e.to_string())?
        });
        result.unwrap_or_else(|e| {
            log::error!("QR scanner: {e}. Is HyuskuiQrScanner.java in the app?");
            T::default()
        })
    }

    pub fn access() -> Option<i32> {
        call(jni_str!("access"), &jni_sig!("(Landroid/app/Activity;)I"), true, None, |_, v| {
            v.i().map(Some).map_err(|e| e.to_string())
        })
    }

    pub fn request_access() {
        call(jni_str!("requestAccess"), &jni_sig!("(Landroid/app/Activity;)V"), true, None, |_, _| Ok(()))
    }

    pub fn open_settings() {
        call(jni_str!("openSettings"), &jni_sig!("(Landroid/app/Activity;)V"), true, None, |_, _| Ok(()))
    }

    pub fn start() -> bool {
        call(jni_str!("start"), &jni_sig!("(Landroid/app/Activity;)Z"), true, None, |_, v| {
            v.z().map_err(|e| e.to_string())
        })
    }

    pub fn stop() {
        call(jni_str!("stop"), &jni_sig!("()V"), false, None, |_, _| Ok(()))
    }

    pub fn resume() {
        call(jni_str!("resume"), &jni_sig!("()V"), false, None, |_, _| Ok(()))
    }

    fn flag(name: &JNIStr) -> bool {
        call(name, &jni_sig!("()Z"), false, None, |_, v| v.z().map_err(|e| e.to_string()))
    }

    pub fn asking() -> bool {
        flag(jni_str!("asking"))
    }

    pub fn running() -> bool {
        flag(jni_str!("running"))
    }

    pub fn has_torch() -> bool {
        flag(jni_str!("hasTorch"))
    }

    pub fn set_torch(on: bool) {
        call(jni_str!("setTorch"), &jni_sig!("(Z)V"), false, Some(JValue::Bool(on)), |_, _| Ok(()))
    }

    pub fn take_frame() -> Option<Frame> {
        bytes(jni_str!("takeFrame"))
    }

    pub fn take_code_frame() -> Option<Frame> {
        bytes(jni_str!("takeCodeFrame"))
    }

    fn bytes(name: &JNIStr) -> Option<Frame> {
        let bytes = call(name, &jni_sig!("()[B"), false, None, |env, v| {
            let object = v.l().map_err(|e| e.to_string())?;
            if object.is_null() {
                return Ok(None);
            }
            let array = unsafe { JByteArray::from_raw(env, object.into_raw()) };
            env.convert_byte_array(&array).map(Some).map_err(|e| e.to_string())
        })?;
        nv21_to_bgra(&bytes)
    }

    pub fn take_code() -> Option<(String, [Point<f32>; 4])> {
        let text = call(jni_str!("takeCode"), &jni_sig!("()Ljava/lang/String;"), false, None, |env, v| {
            let object = v.l().map_err(|e| e.to_string())?;
            Ok((!object.is_null()).then(|| host::get_string(env, &object)))
        })?;
        let (text, corners) = text.rsplit_once('\n')?;
        let n: Vec<f32> = corners.split(' ').filter_map(|s| s.parse().ok()).collect();
        let [x0, y0, x1, y1, x2, y2, x3, y3] = n[..] else { return None };
        Some((text.to_string(), [point(x0, y0), point(x1, y1), point(x2, y2), point(x3, y3)]))
    }

/// Turns the Java helper's NV21 frame upright and into BGRA, the order GPUI's images use.
    fn nv21_to_bgra(bytes: &[u8]) -> Option<Frame> {
        let int = |at: usize| i32::from_be_bytes([bytes[at], bytes[at + 1], bytes[at + 2], bytes[at + 3]]);
        if bytes.len() < 12 {
            return None;
        }
        let (w, h, rotation) = (int(0) as usize, int(4) as usize, int(8));
        let pixels = &bytes[12..];
        if w == 0 || h == 0 || pixels.len() < w * h * 3 / 2 {
            return None;
        }
        let (y_plane, vu) = pixels.split_at(w * h);
        let (out_w, out_h) = if rotation % 180 == 0 { (w, h) } else { (h, w) };
        let mut bgra = vec![0u8; out_w * out_h * 4];
        for oy in 0..out_h {
            for ox in 0..out_w {
                // The source pixel that lands here once the frame is turned clockwise by `rotation`.
                let (sx, sy) = match rotation {
                    90 => (oy, h - 1 - ox),
                    180 => (w - 1 - ox, h - 1 - oy),
                    270 => (w - 1 - oy, ox),
                    _ => (ox, oy),
                };
                let y = y_plane[sy * w + sx] as i32 - 16;
                let at = (sy / 2) * w + (sx & !1);
                let v = vu[at] as i32 - 128;
                let u = vu[at + 1] as i32 - 128;
                // BT.601 limited range, in fixed point.
                let c = 298 * y.max(0);
                let r = (c + 409 * v + 128) >> 8;
                let g = (c - 100 * u - 208 * v + 128) >> 8;
                let b = (c + 516 * u + 128) >> 8;
                let o = (oy * out_w + ox) * 4;
                bgra[o] = b.clamp(0, 255) as u8;
                bgra[o + 1] = g.clamp(0, 255) as u8;
                bgra[o + 2] = r.clamp(0, 255) as u8;
                bgra[o + 3] = 255;
            }
        }
        Some(Frame { width: out_w as u32, height: out_h as u32, bgra })
    }
}

/// Off Android there's no Java helper; only the demo camera runs.
#[cfg(not(target_os = "android"))]
mod native {
    use gpui::Point;

    use super::Frame;

    pub fn access() -> Option<i32> {
        None
    }
    pub fn request_access() {}
    pub fn open_settings() {}
    pub fn start() -> bool {
        false
    }
    pub fn stop() {}
    pub fn resume() {}
    pub fn asking() -> bool {
        false
    }
    pub fn running() -> bool {
        false
    }
    pub fn has_torch() -> bool {
        false
    }
    pub fn set_torch(_: bool) {}
    pub fn take_frame() -> Option<Frame> {
        None
    }
    pub fn take_code_frame() -> Option<Frame> {
        None
    }
    pub fn take_code() -> Option<(String, [Point<f32>; 4])> {
        None
    }
}
