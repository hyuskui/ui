//! An iOS QR code scanner: a full-screen camera view with corner brackets that tilt and snap to a
//! code once it's read, then a sheet with what it says. An Ethereum address (or an `ethereum:`
//! payment link) is titled as one, with Use Address and Scan again; anything else is a QR code.
//! The camera only reads codes: nothing is recorded or saved.
//!
//! Before iOS's own prompt, a page says what the camera is for. If the answer is no, the scanner
//! says the camera is off and opens the app's page in Settings.
//!
//! AVFoundation lives in a small Swift file, `HyuskuiQrScanner.swift`, that your build.rs compiles
//! with swiftc and links; Rust polls it for frames and codes on GPUI's thread. Your Info.plist needs
//! `NSCameraUsageDescription`. See /docs/ios/qr-scanner for the Swift file and the build.rs lines.
//! Off iOS (the docs' web previews), or with [`QrScanner::demo`], it scans a drawn sample code.

use std::{rc::Rc, sync::Arc, time::Duration};

use gpui::{
    canvas, div, img, linear_color_stop, linear_gradient, point, prelude::*, px, rgb, size, App, AsyncApp,
    ElementId, FontWeight, Hsla, LineCap, LineJoin, ObjectFit, PathBuilder, PathStyle, Pixels, Point, RenderImage,
    SharedString, Size, StrokeOptions, Task, Window,
};

use crate::icons::icon;
use crate::ios::kit::{clock, safe_area, system, text, Motion, SPRING};
use crate::theme::ActiveTheme;
use crate::ui::onchain::{payment_address, Address};

/// SF Symbols' `xmark`, `flashlight.off.fill`, `qrcode.viewfinder` and `video.slash`, as paths.
pub const XMARK: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 14 14"><path fill="black" d="M10.675 3.33083L7 7.00583L3.325 3.33083L2.5025 4.15333L6.1775 7.82833L2.5025 11.5033L3.325 12.3258L7 8.65083L10.675 12.3258L11.4975 11.5033L7.8225 7.82833L11.4975 4.15333L10.675 3.33083Z"/></svg>"#;
pub const FLASHLIGHT: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="black" stroke-width="1.7"><path stroke-linejoin="round" d="M7.5 2.75H16.5V6.25L14.25 9.75V20.25C14.25 20.6478 14.092 21.0294 13.8107 21.3107C13.5294 21.592 13.1478 21.75 12.75 21.75H11.25C10.8522 21.75 10.4706 21.592 10.1893 21.3107C9.90804 21.0294 9.75 20.6478 9.75 20.25V9.75L7.5 6.25V2.75Z"/><path d="M7.5 6.25H16.5"/><path fill="black" stroke="none" d="M12 14.75C12.6904 14.75 13.25 14.1904 13.25 13.5C13.25 12.8096 12.6904 12.25 12 12.25C11.3096 12.25 10.75 12.8096 10.75 13.5C10.75 14.1904 11.3096 14.75 12 14.75Z"/></svg>"#;
pub const QRCODE_VIEWFINDER: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 56 56"><path fill="black" d="M22.1667 15.1667V22.1667H15.1667V15.1667H22.1667ZM25.6667 11.6667H11.6667V25.6667H25.6667V11.6667ZM22.1667 33.8333V40.8333H15.1667V33.8333H22.1667ZM25.6667 30.3333H11.6667V44.3333H25.6667V30.3333ZM40.8333 15.1667V22.1667H33.8333V15.1667H40.8333ZM44.3333 11.6667H30.3333V25.6667H44.3333V11.6667ZM30.3333 30.3333H33.8333V33.8333H30.3333V30.3333ZM33.8333 33.8333H37.3333V37.3333H33.8333V33.8333ZM37.3333 30.3333H40.8333V33.8333H37.3333V30.3333ZM30.3333 37.3333H33.8333V40.8333H30.3333V37.3333ZM33.8333 40.8333H37.3333V44.3333H33.8333V40.8333ZM37.3333 37.3333H40.8333V40.8333H37.3333V37.3333ZM40.8333 33.8333H44.3333V37.3333H40.8333V33.8333ZM40.8333 40.8333H44.3333V44.3333H40.8333V40.8333ZM51.3333 16.3333H46.6667V9.33333H39.6667V4.66667H51.3333V16.3333ZM51.3333 51.3333V39.6667H46.6667V46.6667H39.6667V51.3333H51.3333ZM4.66667 51.3333H16.3333V46.6667H9.33333V39.6667H4.66667V51.3333ZM4.66667 4.66667V16.3333H9.33333V9.33333H16.3333V4.66667H4.66667Z"/></svg>"#;
pub const VIDEO_SLASH: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 56 56" fill="none" stroke="black" stroke-width="3"><path d="M11 16H33C35.7614 16 38 18.2386 38 21V35C38 37.7614 35.7614 40 33 40H11C8.23858 40 6 37.7614 6 35V21C6 18.2386 8.23858 16 11 16Z"/><path stroke-linejoin="round" d="M38 24.5L49 18V38L38 31.5"/><path stroke-linecap="round" d="M8 8L48 48"/></svg>"#;

/// Side of the resting viewfinder, where the brackets wait for a code.
const VIEWFINDER: f32 = 260.0;
/// How far down the screen the viewfinder's center sits.
const VIEWFINDER_Y: f32 = 0.48;
/// The brackets around a found code reach this far past it, as a share of its size.
const OUTSET: f32 = 1.32;
const BRACKET: f32 = 42.0;
const BRACKET_RADIUS: f32 = 18.0;
const HOLE_RADIUS: f32 = 24.0;
/// How long the demo camera takes to "find" its sample code.
const DEMO_FIND: Duration = Duration::from_millis(1600);
const DEMO_ADDRESS: &str = "0x71C7656EC7ab88b098defB751B7401B5f6d8976F";
const MONO: &str = "Geist Mono";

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

    /// The sheet's title: "Ethereum Address" or "QR Code".
    pub fn title(&self) -> &'static str {
        if self.address.is_some() { "Ethereum Address" } else { "QR Code" }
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
        Self { id: id.into(), demo: !cfg!(target_os = "ios"), haptics: true, on_use: None, on_close: None }
    }

    /// Scans a drawn sample code instead of the camera, for previews and screenshots. On by default
    /// off iOS, where there is no camera to use.
    pub fn demo(mut self, demo: bool) -> Self {
        self.demo = demo || !cfg!(target_os = "ios");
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

    /// Called by the close button.
    pub fn on_close(mut self, handler: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_close = Some(Rc::new(handler));
        self
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Access {
    Granted,
    NotAsked,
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
    started_at: Duration,
    poll: Option<Task<()>>,
}

impl Drop for ScannerState {
    fn drop(&mut self) {
        self.camera.stop();
    }
}

impl RenderOnce for QrScanner {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let demo = self.demo;
        let state = window.use_keyed_state(self.id.clone(), cx, |_, _| ScannerState {
            camera: Camera::new(demo),
            phase: Phase::Permission,
            image: None,
            frame_size: size(1.0, 1.0),
            found: None,
            snap: Motion::new(0.0),
            sheet: Motion::new(0.0),
            torch: false,
            started_at: Duration::ZERO,
            poll: None,
        });
        let now = clock(cx);
        let viewport = window.viewport_size();
        let view = size(f32::from(viewport.width), f32::from(viewport.height));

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

        let phase = state.read(cx).phase;
        let page = match phase {
            Phase::Scanning | Phase::Detected => camera_page(&self, &state, view, window, cx).into_any_element(),
            Phase::Permission | Phase::Asking => message_page(
                &self,
                &state,
                QRCODE_VIEWFINDER,
                "Scan QR codes",
                "The camera is used only to read QR codes. Nothing is recorded or saved.",
                Some("Continue"),
                view,
                window,
                cx,
            )
            .into_any_element(),
            Phase::CameraOff => message_page(
                &self,
                &state,
                VIDEO_SLASH,
                "Camera access is off",
                "To scan QR codes, turn on Camera for this app in Settings.",
                Some("Open Settings"),
                view,
                window,
                cx,
            )
            .into_any_element(),
            Phase::NoCamera => message_page(
                &self,
                &state,
                VIDEO_SLASH,
                "No camera",
                "This device has no camera to scan QR codes with.",
                None,
                view,
                window,
                cx,
            )
            .into_any_element(),
        };

        div().id(self.id.clone()).relative().size_full().overflow_hidden().child(page)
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
                Access::Denied => {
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
            // iOS stops the camera while the app is in the background; take it back.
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

#[cfg(target_os = "ios")]
fn render_image(frame: Frame) -> Option<Arc<RenderImage>> {
    let buffer = image::RgbaImage::from_raw(frame.width, frame.height, frame.bgra)?;
    Some(Arc::new(RenderImage::new(vec![image::Frame::new(buffer)])))
}

#[cfg(not(target_os = "ios"))]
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

/// A 30pt round button with an `xmark`, the way iOS closes full-screen covers.
fn close_button(id: &'static str, background: Hsla, color: Hsla, close: Option<Handler>) -> impl IntoElement {
    div()
        .id(id)
        .size(px(30.0))
        .rounded_full()
        .flex()
        .items_center()
        .justify_center()
        .cursor_pointer()
        .bg(background)
        .text_color(color)
        .active(|s| s.opacity(0.6))
        .child(icon(XMARK).size(px(14.0)).text_color(color))
        .on_click(move |_, window, cx| {
            if let Some(close) = close.as_ref() {
                close(window, cx);
            }
        })
}

fn camera_page(
    scanner: &QrScanner,
    state: &gpui::Entity<ScannerState>,
    view: Size<f32>,
    window: &mut Window,
    cx: &mut App,
) -> impl IntoElement {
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
    let white = gpui::white();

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
        .text_color(white)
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
                .top(insets.top + px(8.0))
                .left_0()
                .right_0()
                .h(px(30.0))
                .flex()
                .items_center()
                .justify_center()
                .text_size(px(text::BODY))
                .font_weight(FontWeight::SEMIBOLD)
                .child("Scan QR Code")
                .child(div().absolute().left(px(20.0)).top_0().child(close_button(
                    "qr-close",
                    white.opacity(0.2),
                    white,
                    scanner.on_close.clone(),
                ))),
        );

    if !detected {
        let hint_top = view.height * VIEWFINDER_Y + VIEWFINDER / 2.0 + 24.0;
        page = page.child(
            div().absolute().left_0().right_0().top(px(hint_top)).flex().justify_center().child(
                div()
                    .px(px(14.0))
                    .py(px(7.0))
                    .rounded_full()
                    .bg(gpui::black().opacity(0.5))
                    .text_size(px(text::SUBHEADLINE))
                    .child("Point at a QR code"),
            ),
        );
        if has_torch {
            let state = state.clone();
            page = page.child(
                div().absolute().left_0().right_0().bottom(insets.bottom + px(28.0)).flex().justify_center().child(
                    div()
                        .id("qr-torch")
                        .size(px(56.0))
                        .rounded_full()
                        .flex()
                        .items_center()
                        .justify_center()
                        .cursor_pointer()
                        .bg(if torch { white } else { white.opacity(0.2) })
                        .active(|s| s.opacity(0.7))
                        .child(icon(FLASHLIGHT).size(px(24.0)).text_color(if torch { gpui::black() } else { white }))
                        .on_click(move |_, window, cx| {
                            state.update(cx, |s, _| s.set_torch(!torch));
                            window.refresh();
                        }),
                ),
            );
        }
    }

    if let Some(scan) = found {
        page = page.child(result_sheet(scanner, state, &scan, sheet, insets.bottom, cx));
    }
    page
}

fn result_sheet(
    scanner: &QrScanner,
    state: &gpui::Entity<ScannerState>,
    scan: &Scan,
    shown: f32,
    bottom: Pixels,
    cx: &mut App,
) -> impl IntoElement {
    let theme = cx.theme();
    let on_use = scanner.on_use.clone();
    let use_scan = scan.clone();
    let again = state.clone();
    let blue = system::blue();
    let label = if scan.address.is_some() { "Use Address" } else { "Use Code" };
    div()
        .id("qr-sheet")
        .occlude()
        .absolute()
        .left_0()
        .right_0()
        .bottom(px(-(1.0 - shown) * 400.0))
        .rounded_t(px(38.0))
        .bg(theme.background)
        .pt(px(24.0))
        .px(px(24.0))
        .pb(bottom + px(8.0))
        .flex()
        .flex_col()
        .gap(px(8.0))
        .child(
            div()
                .absolute()
                .top(px(5.0))
                .left_0()
                .right_0()
                .flex()
                .justify_center()
                .child(div().w(px(36.0)).h(px(5.0)).rounded_full().bg(rgb(0xc7c7cc))),
        )
        .child(
            div()
                .text_size(px(22.0))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(theme.foreground)
                .child(scan.title()),
        )
        .child(
            div()
                .font_family(MONO)
                .text_size(px(text::SUBHEADLINE))
                .line_height(px(20.0))
                .text_color(theme.muted_foreground)
                // A long link shouldn't push the sheet off the top.
                .line_clamp(6)
                .child(scan.display()),
        )
        .child(div().h(px(12.0)))
        .child(pill("qr-use", label, blue, gpui::white(), move |window, cx| {
            if let Some(on_use) = on_use.as_ref() {
                on_use(&use_scan, window, cx);
            }
        }))
        .child(pill("qr-again", "Scan again", rgb(0x767680).into(), blue, move |window, cx| {
            again.update(cx, |s, _| s.scan_again());
            window.refresh();
        }))
}

/// A large rounded button. A gray `background` is drawn at iOS's 12% fill.
fn pill(
    id: &'static str,
    label: &'static str,
    background: Hsla,
    color: Hsla,
    handler: impl Fn(&mut Window, &mut App) + 'static,
) -> impl IntoElement {
    let fill = if background.s < 0.1 { background.opacity(0.12) } else { background };
    div()
        .id(id)
        .w_full()
        .h(px(50.0))
        .rounded_full()
        .flex()
        .items_center()
        .justify_center()
        .cursor_pointer()
        .bg(fill)
        .text_color(color)
        .text_size(px(text::BODY))
        .font_weight(FontWeight::SEMIBOLD)
        .active(|s| s.opacity(0.7))
        .child(label)
        .on_click(move |_, window, cx| handler(window, cx))
}

#[allow(clippy::too_many_arguments)]
fn message_page(
    scanner: &QrScanner,
    state: &gpui::Entity<ScannerState>,
    symbol: &'static [u8],
    title: &'static str,
    body: &'static str,
    action: Option<&'static str>,
    view: Size<f32>,
    window: &mut Window,
    cx: &mut App,
) -> impl IntoElement {
    let theme = cx.theme().clone();
    let insets = safe_area(window, cx);
    let phase = state.read(cx).phase;
    let state = state.clone();
    div()
        .relative()
        .size_full()
        .bg(theme.background)
        .text_color(theme.foreground)
        // The prompt comes straight after this page, so it has no way out of its own; the others
        // can close.
        .when(phase != Phase::Permission && phase != Phase::Asking, |this| {
            this.child(div().absolute().top(insets.top + px(8.0)).left(px(20.0)).child(close_button(
                "qr-close",
                theme.foreground.opacity(0.05),
                theme.foreground,
                scanner.on_close.clone(),
            )))
        })
        .child(
            div()
                .absolute()
                .left_0()
                .right_0()
                .top(px(view.height * 0.3))
                .px(px(40.0))
                .flex()
                .flex_col()
                .items_center()
                .gap(px(12.0))
                .child(icon(symbol).size(px(56.0)).text_color(theme.muted_foreground))
                .child(div().h(px(4.0)))
                .child(div().text_size(px(22.0)).font_weight(FontWeight::SEMIBOLD).text_center().child(title))
                .child(
                    div()
                        .text_size(px(text::SUBHEADLINE))
                        .line_height(px(20.0))
                        .text_center()
                        .text_color(theme.muted_foreground)
                        .child(body),
                )
                .when_some(action, |this, label| {
                    this.child(div().h(px(12.0))).child(div().w(px(200.0)).child(pill(
                        "qr-action",
                        label,
                        system::blue(),
                        gpui::white(),
                        move |window, cx| {
                            state.update(cx, |s, _| match phase {
                                Phase::Permission => {
                                    s.phase = Phase::Asking;
                                    s.camera.request();
                                }
                                _ => s.camera.open_settings(),
                            });
                            window.refresh();
                        },
                    )))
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

/// The camera: the Swift helper on iOS, or the demo's drawn code.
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

#[cfg(target_os = "ios")]
mod native {
    use std::ffi::{c_char, CStr};

    use gpui::{point, Point};

    use super::Frame;

    unsafe extern "C" {
        fn hyuskui_qr_access() -> i32;
        fn hyuskui_qr_request();
        fn hyuskui_qr_asking() -> bool;
        fn hyuskui_qr_open_settings();
        fn hyuskui_qr_start() -> bool;
        fn hyuskui_qr_stop();
        fn hyuskui_qr_running() -> bool;
        fn hyuskui_qr_resume();
        fn hyuskui_qr_has_torch() -> bool;
        fn hyuskui_qr_set_torch(on: bool);
        fn hyuskui_qr_take_frame(width: *mut u32, height: *mut u32) -> *mut u8;
        fn hyuskui_qr_take_code_frame(width: *mut u32, height: *mut u32) -> *mut u8;
        fn hyuskui_qr_take_code() -> *mut c_char;
        fn hyuskui_qr_free_frame(pixels: *mut u8);
        fn hyuskui_qr_free(text: *mut c_char);
    }

    pub fn access() -> Option<i32> {
        Some(unsafe { hyuskui_qr_access() })
    }
    pub fn request_access() {
        unsafe { hyuskui_qr_request() }
    }
    pub fn open_settings() {
        unsafe { hyuskui_qr_open_settings() }
    }
    pub fn start() -> bool {
        unsafe { hyuskui_qr_start() }
    }
    pub fn stop() {
        unsafe { hyuskui_qr_stop() }
    }
    pub fn resume() {
        unsafe { hyuskui_qr_resume() }
    }
    pub fn asking() -> bool {
        unsafe { hyuskui_qr_asking() }
    }
    pub fn running() -> bool {
        unsafe { hyuskui_qr_running() }
    }
    pub fn has_torch() -> bool {
        unsafe { hyuskui_qr_has_torch() }
    }
    pub fn set_torch(on: bool) {
        unsafe { hyuskui_qr_set_torch(on) }
    }

    fn frame(take: unsafe extern "C" fn(*mut u32, *mut u32) -> *mut u8) -> Option<Frame> {
        let (mut width, mut height) = (0u32, 0u32);
        let pixels = unsafe { take(&mut width, &mut height) };
        if pixels.is_null() {
            return None;
        }
        let len = width as usize * height as usize * 4;
        // The Swift side allocated exactly width * height * 4 bytes; copy them and free its buffer.
        let bgra = unsafe { std::slice::from_raw_parts(pixels, len) }.to_vec();
        unsafe { hyuskui_qr_free_frame(pixels) };
        Some(Frame { width, height, bgra })
    }

    pub fn take_frame() -> Option<Frame> {
        frame(hyuskui_qr_take_frame)
    }

    pub fn take_code_frame() -> Option<Frame> {
        frame(hyuskui_qr_take_code_frame)
    }

    pub fn take_code() -> Option<(String, [Point<f32>; 4])> {
        let raw = unsafe { hyuskui_qr_take_code() };
        if raw.is_null() {
            return None;
        }
        let text = unsafe { CStr::from_ptr(raw) }.to_string_lossy().into_owned();
        unsafe { hyuskui_qr_free(raw) };
        let (text, corners) = text.rsplit_once('\n')?;
        let n: Vec<f32> = corners.split(' ').filter_map(|s| s.parse().ok()).collect();
        let [x0, y0, x1, y1, x2, y2, x3, y3] = n[..] else { return None };
        Some((text.to_string(), [point(x0, y0), point(x1, y1), point(x2, y2), point(x3, y3)]))
    }
}

/// Off iOS there's no Swift helper; only the demo camera runs.
#[cfg(not(target_os = "ios"))]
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
