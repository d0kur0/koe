use anyhow::Result;
use cosmic_text::{
    Attrs, Buffer, Color, Family, FontSystem, Metrics, Shaping, Style, SwashCache, Weight,
};
use koe_core::{
    config::{Config, Position},
    state::{OverlayState, Phase},
};
use koe_platform::window::Rect;
use std::sync::Arc;
use tiny_skia::{FillRule, Paint, PathBuilder, Pixmap, Transform};
use winit::{
    dpi::PhysicalSize,
    event_loop::ActiveEventLoop,
    window::{Window, WindowLevel},
};
const W: u32 = 520;
const H: u32 = 166;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Hit {
    Retry,
    Close,
    Body,
}

const RETRY_X: f32 = 341.;
const CLOSE_X: f32 = 464.;
fn hit(x: f32, y: f32) -> Option<Hit> {
    if !(20. ..500.).contains(&x) || !(0. ..42.).contains(&y) {
        return None;
    }
    if (7. ..35.).contains(&y) {
        if (RETRY_X..RETRY_X + 117.).contains(&x) {
            return Some(Hit::Retry);
        }
        if (CLOSE_X..CLOSE_X + 28.).contains(&x) {
            return Some(Hit::Close);
        }
    }
    Some(Hit::Body)
}
#[test]
fn retry_hit_test() {
    assert_eq!(hit(350., 20.), Some(Hit::Retry));
    assert_eq!(hit(480., 14.), Some(Hit::Close));
    assert_eq!(hit(460., 20.), Some(Hit::Body));
    assert_eq!(hit(345., 35.), Some(Hit::Body));
    assert_eq!(hit(480., 43.), None);
}
fn color(v: u32) -> Color {
    Color::rgb((v >> 16) as _, (v >> 8) as _, v as _)
}
fn blend(pixel: &mut [u8], c: Color) {
    use std::sync::LazyLock;
    static LINEAR: LazyLock<[f32; 256]> = LazyLock::new(|| {
        std::array::from_fn(|i| {
            let v = i as f32 / 255.;
            if v <= 0.04045 {
                v / 12.92
            } else {
                ((v + 0.055) / 1.055).powf(2.4)
            }
        })
    });
    static SRGB: LazyLock<[u8; 4096]> = LazyLock::new(|| {
        std::array::from_fn(|i| {
            let v = i as f32 / 4095.;
            let x = if v <= 0.0031308 {
                12.92 * v
            } else {
                1.055 * v.powf(1. / 2.4) - 0.055
            };
            (x * 255.).round() as u8
        })
    });
    let mut a = c.a() as f32 / 255.;
    if a == 0. {
        return;
    }
    let da = pixel[3] as f32 / 255.;
    if c.g() > 150 && (pixel[1] as f32) < 100. * da {
        a += 0.08 * a * (1. - a)
    }
    let rest = da * (1. - a);
    let alpha = a + rest;
    for (v, src) in pixel[..3].iter_mut().zip([c.r(), c.g(), c.b()]) {
        let dst = (*v as f32 / da).round() as u8;
        let linear = (LINEAR[src as usize] * a + LINEAR[dst as usize] * rest) / alpha;
        *v = (SRGB[(linear * 4095.).round() as usize] as f32 * alpha).round() as u8;
    }
    pixel[3] = (alpha * 255.).round() as u8;
}
fn round(p: &mut Pixmap, x: f32, y: f32, w: f32, h: f32, r: f32, c: u32, alpha: u8) {
    let scale = p.width() as f32 / W as f32;
    let mut b = PathBuilder::new();
    let d = r * 0.448;
    b.move_to(x + r, y);
    b.line_to(x + w - r, y);
    b.cubic_to(x + w - d, y, x + w, y + d, x + w, y + r);
    b.line_to(x + w, y + h - r);
    b.cubic_to(x + w, y + h - d, x + w - d, y + h, x + w - r, y + h);
    b.line_to(x + r, y + h);
    b.cubic_to(x + d, y + h, x, y + h - d, x, y + h - r);
    b.line_to(x, y + r);
    b.cubic_to(x, y + d, x + d, y, x + r, y);
    b.close();
    let mut paint = Paint::default();
    paint.set_color_rgba8((c >> 16) as _, (c >> 8) as _, c as _, alpha);
    let path = b.finish().unwrap();
    let transform = Transform::from_scale(scale, scale);
    p.fill_path(&path, &paint, FillRule::Winding, transform, None);
    if c == 0x1b1d27 || c == 0xfcfcff {
        paint.set_color_rgba8(
            if c == 0x1b1d27 { 255 } else { 15 },
            if c == 0x1b1d27 { 255 } else { 23 },
            if c == 0x1b1d27 { 255 } else { 42 },
            36,
        );
        p.stroke_path(
            &path,
            &paint,
            &tiny_skia::Stroke {
                width: 1. / scale,
                ..Default::default()
            },
            transform,
            None,
        );
    }
}
fn font_system() -> FontSystem {
    FontSystem::new_with_fonts(
        crate::fonts::ALL
            .into_iter()
            .map(|bytes| cosmic_text::fontdb::Source::Binary(Arc::new(bytes))),
    )
}
pub struct Pill {
    interactive: bool,
    hover: Option<Hit>,
    top: f32,
    window: Arc<Window>,
    fonts: FontSystem,
    cache: SwashCache,
    scale: f32,
    width: f32,
    height: f32,
    #[cfg(all(not(windows), not(target_os = "macos")))]
    surface: softbuffer::Surface<Arc<Window>, Arc<Window>>,
}
impl Pill {
    pub fn new(el: &ActiveEventLoop) -> Result<Self> {
        let a = Window::default_attributes()
            .with_title("Koe · 声")
            .with_visible(false)
            .with_active(false)
            .with_decorations(false)
            .with_resizable(false)
            .with_transparent(true)
            .with_window_level(WindowLevel::AlwaysOnTop)
            .with_inner_size(PhysicalSize::new(W, H));
        #[cfg(windows)]
        let a = {
            use winit::platform::windows::WindowAttributesExtWindows;
            a.with_skip_taskbar(true)
        };
        #[cfg(target_os = "linux")]
        let a = {
            use winit::platform::x11::{WindowAttributesExtX11, WindowType};
            a.with_override_redirect(true)
                .with_x11_window_type(vec![WindowType::Notification])
        };
        let window = Arc::new(el.create_window(a)?);
        let _ = window.set_cursor_hittest(false);
        #[cfg(target_os = "macos")]
        unsafe {
            use objc::{
                class,
                msg_send,
                runtime::{Object, NO, YES},
                sel, sel_impl,
            };
            use winit::raw_window_handle::{HasWindowHandle, RawWindowHandle};
            if let RawWindowHandle::AppKit(h) = window.window_handle()?.as_raw() {
                let view = h.ns_view.as_ptr() as *mut Object;
                let ns: *mut Object = msg_send![view, window];
                let clear: *mut Object = msg_send![class!(NSColor), clearColor];
                let _: () = msg_send![ns,setIgnoresMouseEvents:YES];
                let _: () = msg_send![ns,setLevel:25isize];
                let _: () = msg_send![ns,setOpaque:NO];
                let _: () = msg_send![ns,setBackgroundColor:clear];
                let _: () = msg_send![ns,setHidesOnDeactivate:NO];
                let _: () = msg_send![view,setWantsLayer:YES];
                let layer: *mut Object = msg_send![view, layer];
                let cg: *mut Object = msg_send![clear, CGColor];
                let _: () = msg_send![layer, setOpaque:NO];
                let _: () = msg_send![layer, setBackgroundColor:cg];
            }
        }
        #[cfg(all(not(windows), not(target_os = "macos")))]
        let surface = {
            let context =
                softbuffer::Context::new(window.clone()).map_err(|e| anyhow::anyhow!("{e}"))?;
            softbuffer::Surface::new(&context, window.clone())
                .map_err(|e| anyhow::anyhow!("{e}"))?
        };
        let fonts = font_system();
        Ok(Self {
            interactive: false,
            hover: None,
            top: 0.,
            window,
            fonts,
            cache: SwashCache::new(),
            scale: 1.,
            width: 260.,
            height: 42.,
            #[cfg(all(not(windows), not(target_os = "macos")))]
            surface,
        })
    }
    fn interactive(&mut self, active: bool) {
        if self.interactive == active {
            return;
        }
        self.interactive = active;
        self.hover = None;
        let _ = self.window.set_cursor_hittest(active);
        #[cfg(target_os = "macos")]
        unsafe {
            use objc::{
                msg_send,
                runtime::{Object, NO, YES},
                sel, sel_impl,
            };
            use winit::raw_window_handle::{HasWindowHandle, RawWindowHandle};
            if let Ok(handle) = self.window.window_handle() {
                if let RawWindowHandle::AppKit(h) = handle.as_raw() {
                    let view = h.ns_view.as_ptr() as *mut Object;
                    let ns: *mut Object = msg_send![view, window];
                    let ignores = if active { NO } else { YES };
                    let _: () = msg_send![ns,setIgnoresMouseEvents:ignores];
                }
            }
        }
    }
    pub fn accepts(&self, id: winit::window::WindowId) -> bool {
        self.interactive && self.window.id() == id
    }
    pub fn hovered(&self) -> Option<Hit> {
        self.hover
    }
    pub fn pointer(&mut self, pos: Option<winit::dpi::PhysicalPosition<f64>>) -> bool {
        let next =
            pos.and_then(|p| hit(p.x as f32 / self.scale, p.y as f32 / self.scale - self.top));
        self.window
            .set_cursor(if matches!(next, Some(Hit::Retry | Hit::Close)) {
                winit::window::CursorIcon::Pointer
            } else {
                winit::window::CursorIcon::Default
            });
        std::mem::replace(&mut self.hover, next) != next
    }
    pub fn hide(&mut self) {
        self.interactive(false);
        // Win32 visibility is set by SetWindowPos, outside winit's cached flags.
        #[cfg(windows)]
        {
            use windows_sys::Win32::UI::WindowsAndMessaging::{ShowWindow, SW_HIDE};
            use winit::raw_window_handle::{HasWindowHandle, RawWindowHandle};
            if let Ok(handle) = self.window.window_handle() {
                if let RawWindowHandle::Win32(raw) = handle.as_raw() {
                    unsafe {
                        ShowWindow(raw.hwnd.get() as _, SW_HIDE);
                    }
                }
            }
        }
        #[cfg(not(windows))]
        self.window.set_visible(false);
        self.width = 260.;
        self.height = 42.
    }
    pub fn set_scale(&mut self, monitor: Option<Rect>, requested: Option<f32>) {
        let active = monitor.and_then(|r| {
            self.window.available_monitors().find(|m| {
                let p = m.position();
                let size = m.size();
                let (x, y) = ((r.left + r.right) / 2, (r.top + r.bottom) / 2);
                x >= p.x && y >= p.y && x < p.x + size.width as i32 && y < p.y + size.height as i32
            })
        });
        self.scale = requested
            .unwrap_or_else(|| {
                active.map_or_else(|| self.window.scale_factor(), |m| m.scale_factor()) as f32
            })
            .clamp(1., 3.);
    }
    fn buffer(&mut self, size: f32, line: f32, spans: &[(&str, Attrs<'_>)]) -> Buffer {
        let mut b = Buffer::new(
            &mut self.fonts,
            Metrics::new(size * self.scale, line * self.scale),
        );
        b.set_size(&mut self.fonts, Some(444. * self.scale), None);
        b.set_rich_text(
            &mut self.fonts,
            spans.iter().cloned(),
            &Attrs::new(),
            Shaping::Advanced,
            None,
        );
        b.shape_until_scroll(&mut self.fonts, false);
        b
    }
    fn draw(
        &mut self,
        p: &mut Pixmap,
        b: &Buffer,
        x: i32,
        y: i32,
        top: i32,
        bottom: i32,
        right: i32,
    ) {
        let [x, y, top, bottom, right] =
            [x, y, top, bottom, right].map(|v| (v as f32 * self.scale).round() as i32);
        let (width, height) = (p.width() as i32, p.height() as i32);
        b.draw(
            &mut self.fonts,
            &mut self.cache,
            Color::rgb(255, 255, 255),
            |dx, dy, w, h, c| {
                for j in 0..h as i32 {
                    for i in 0..w as i32 {
                        let (px, py) = (x + dx + i, y + dy + j);
                        if px >= 0
                            && px < right.min(width)
                            && py >= top.max(0)
                            && py < bottom.min(height)
                        {
                            let start = ((py * width + px) * 4) as usize;
                            let pixel = &mut p.data_mut()[start..start + 4];
                            blend(pixel, c);
                        }
                    }
                }
            },
        )
    }
    fn label(
        &mut self,
        p: &mut Pixmap,
        text: &str,
        x: i32,
        y: i32,
        c: u32,
        mono: bool,
        width: i32,
    ) {
        let attrs = Attrs::new()
            .family(if mono {
                Family::Name("JetBrains Mono")
            } else {
                Family::Name("Inter")
            })
            .weight(Weight::SEMIBOLD)
            .color(color(c));
        let b = self.buffer(13., 20., &[(text, attrs)]);
        self.draw(p, &b, x, y, y, y + 20, x + width)
    }
    pub fn frame(&mut self, s: &OverlayState, c: &Config, dark: bool, instant: bool) -> Pixmap {
        let (bg, fg, sub, tail, chip, indigo) = if dark {
            (0x1b1d27, 0xf5f6fb, 0xb7bdce, 0x9399b1, 0x323441, 0xbcb5ff)
        } else {
            (0xfcfcff, 0x1b1b2b, 0x505568, 0x717589, 0xe9eaf3, 0x5541ba)
        };
        let mut p = Pixmap::new(
            (W as f32 * self.scale).round() as u32,
            (H as f32 * self.scale).round() as u32,
        )
        .unwrap();
        let live = matches!(s.phase, Phase::Listening | Phase::Finishing);
        let badge = if c.overlay.show_window_ctx && live {
            &s.badge[..]
        } else {
            ""
        };
        let trimmed = |v: &str| {
            v.chars()
                .rev()
                .take(350)
                .collect::<Vec<_>>()
                .into_iter()
                .rev()
                .collect::<String>()
        };
        let a = trimmed(&s.committed);
        let b = trimmed(&s.partial);
        let t = trimmed(&s.tail);
        let body = live && !(a.is_empty() && b.is_empty() && t.is_empty());
        let attr = Attrs::new().family(Family::Name("Inter"));
        let open = format!("{}{}", if a.is_empty() { "" } else { " " }, b);
        let tail_text = format!(
            "{}{}",
            if a.is_empty() && b.is_empty() {
                ""
            } else {
                " "
            },
            t
        );
        let buffer = self.buffer(
            16.,
            22.,
            &[
                (&a, attr.clone().weight(Weight::MEDIUM).color(color(fg))),
                (&open, attr.clone().color(color(sub))),
                (&tail_text, attr.color(color(tail)).style(Style::Italic)),
            ],
        );
        let lines = if body {
            buffer.layout_runs().count()
        } else {
            0
        };
        let downloading = s.phase == Phase::DownloadingModels;
        let desired_h = if downloading {
            58.
        } else if body {
            52. + 22. * lines.min(4) as f32
        } else {
            42.
        };
        let badge_w = if badge.is_empty() {
            0.
        } else {
            (badge.chars().count() as f32 * 8. + 20.).min(205.)
        };
        let retry = s.phase == Phase::Error && s.retry_entry_id.is_some();
        self.interactive(retry);
        let desired_w = if s.phase == Phase::Polishing {
            154.
        } else if retry {
            480.
        } else if downloading {
            330.
        } else if body {
            480.
        } else if !live {
            (s.message.chars().count() as f32 * 8. + 64.).clamp(260., 480.)
        } else {
            (230. + badge_w).max(260.)
        };
        let k = if instant { 1. } else { 0.38 };
        self.width += (desired_w - self.width) * k;
        self.height += (desired_h - self.height) * k;
        let (w, h) = (self.width.round(), self.height.round());
        let x = ((W as f32 - w) * 0.5).round();
        let y = if c.overlay.position == Position::BottomCenter {
            H as f32 - h - 14.
        } else {
            12.
        };
        self.top = y;
        for i in (1..=12).rev() {
            let d = i as f32;
            round(
                &mut p,
                x - d,
                y - d + 2.,
                w + 2. * d,
                h + 2. * d,
                21. + d,
                0x08091a,
                ((13 - i) * 2) as u8,
            )
        }
        round(&mut p, x, y, w, h, 21., bg, 255);
        let l = x as i32;
        let top = y as i32;
        if live {
            round(&mut p, x + 16., y + 17., 8., 8., 4., 0xff485f, 255);
            for (i, level) in s.bands.iter().enumerate() {
                let height = 4. + level * 18.;
                round(
                    &mut p,
                    x + 36. + 6. * i as f32,
                    y + 21. - height / 2.,
                    3.,
                    height,
                    1.5,
                    fg,
                    255,
                )
            }
            round(&mut p, x + 76., y + 10., 38., 22., 8., chip, 255);
            self.label(
                &mut p,
                &c.language.to_uppercase(),
                l + 85,
                top + 11,
                fg,
                false,
                29,
            );
            let right = (x + w) as i32;
            if !badge.is_empty() {
                let bw = badge_w.min(w - 224.);
                round(
                    &mut p,
                    x + 122.,
                    y + 10.,
                    bw,
                    22.,
                    8.,
                    if dark { 0x373152 } else { 0xeeeaff },
                    255,
                );
                self.label(
                    &mut p,
                    badge,
                    l + 131,
                    top + 11,
                    indigo,
                    false,
                    bw as i32 - 14,
                )
            }
            if c.overlay.show_timer {
                self.label(
                    &mut p,
                    &format!(
                        "{:02}:{:02}.{}",
                        s.elapsed / 60000,
                        s.elapsed / 1000 % 60,
                        s.elapsed / 100 % 10
                    ),
                    right - 77,
                    top + 11,
                    sub,
                    true,
                    72,
                )
            }
            if body {
                self.draw(
                    &mut p,
                    &buffer,
                    l + 18,
                    top + 40 - lines.saturating_sub(4) as i32 * 22,
                    top + 40,
                    top + h as i32 - 9,
                    right - 16,
                )
            }
        } else {
            if downloading {
                round(&mut p, x + 16., y + 17., 8., 8., 4., 0xf5a623, 255);
                self.label(
                    &mut p,
                    &s.message,
                    l + 34,
                    top + 11,
                    fg,
                    false,
                    w as i32 - 102,
                );
                let n = s.download_progress.unwrap_or(0.).clamp(0., 1.);
                let text = if s.download_progress.is_some() {
                    format!("{:.0}%", 100. * n)
                } else {
                    "…".into()
                };
                self.label(&mut p, &text, l + w as i32 - 54, top + 11, sub, true, 48);
                round(&mut p, x + 17., y + 38., w - 34., 4., 2., chip, 255);
                if n > 0. {
                    let len = (w - 34.) * n;
                    round(
                        &mut p,
                        x + 17.,
                        y + 38.,
                        len,
                        4.,
                        2f32.min(len / 2.),
                        0x7c6ef6,
                        255,
                    );
                }
                return p;
            }
            if s.phase == Phase::Polishing {
                // The bundled faces have no ✦ (U+2726). Render it at the pill's DPI.
                let accent = if dark { 0x7c6ef6 } else { 0x5b4ce0 };
                let (cx, cy) = (x + 24., y + 21.);
                let mut star = PathBuilder::new();
                star.move_to(cx, cy - 7.);
                star.quad_to(cx + 1., cy - 1., cx + 7., cy);
                star.quad_to(cx + 1., cy + 1., cx, cy + 7.);
                star.quad_to(cx - 1., cy + 1., cx - 7., cy);
                star.quad_to(cx - 1., cy - 1., cx, cy - 7.);
                star.close();
                let mut paint = Paint::default();
                paint.set_color_rgba8((accent >> 16) as _, (accent >> 8) as _, accent as _, 255);
                p.fill_path(
                    &star.finish().unwrap(),
                    &paint,
                    FillRule::Winding,
                    Transform::from_scale(self.scale, self.scale),
                    None,
                );
                self.label(
                    &mut p,
                    "Полировка…",
                    l + 37,
                    top + 11,
                    accent,
                    false,
                    w as i32 - 55,
                );
                return p;
            }
            if retry {
                let mut message = s.message.chars();
                let mut short = message.by_ref().take(35).collect::<String>();
                if message.next().is_some() {
                    short.push('…');
                }
                self.label(&mut p, "!", l + 17, top + 11, 0xf45c63, false, 12);
                self.label(&mut p, &short, l + 32, top + 11, fg, false, 279);
                round(
                    &mut p,
                    RETRY_X,
                    y + 7.,
                    117.,
                    28.,
                    14.,
                    if self.hover == Some(Hit::Retry) {
                        0x7763f2
                    } else {
                        0x5b4ce0
                    },
                    255,
                );
                self.label(
                    &mut p,
                    "Повторить",
                    RETRY_X as i32 + 32,
                    top + 11,
                    0xffffff,
                    false,
                    82,
                );
                if self.hover == Some(Hit::Close) {
                    round(&mut p, CLOSE_X, y + 7., 28., 28., 14., chip, 255);
                }
                // Draw the two symbols independently of OS fallback fonts.
                let mut icons = PathBuilder::new();
                let (cx, cy) = (RETRY_X + 18., y + 21.);
                icons.move_to(cx + 5., cy - 3.);
                icons.cubic_to(cx + 1., cy - 9., cx - 6., cy - 5., cx - 6., cy);
                icons.cubic_to(cx - 6., cy + 7., cx + 4., cy + 9., cx + 6., cy + 1.);
                icons.move_to(cx + 5., cy - 7.);
                icons.line_to(cx + 5., cy - 2.);
                icons.line_to(cx, cy - 2.);
                let x = CLOSE_X + 14.;
                icons.move_to(x - 4., cy - 4.);
                icons.line_to(x + 4., cy + 4.);
                icons.move_to(x + 4., cy - 4.);
                icons.line_to(x - 4., cy + 4.);
                let mut paint = Paint::default();
                paint.set_color_rgba8(255, 255, 255, 255);
                if !dark {
                    // Give the white cross a contrasting background on light surfaces.
                    round(
                        &mut p,
                        CLOSE_X,
                        y + 7.,
                        28.,
                        28.,
                        14.,
                        if self.hover == Some(Hit::Close) {
                            0x52566b
                        } else {
                            0x84899e
                        },
                        255,
                    );
                }
                p.stroke_path(
                    &icons.finish().unwrap(),
                    &paint,
                    &tiny_skia::Stroke {
                        width: 1.6,
                        line_cap: tiny_skia::LineCap::Round,
                        ..Default::default()
                    },
                    Transform::from_scale(self.scale, self.scale),
                    None,
                );
                return p;
            }
            let green = if dark { 0x63e2ac } else { 0x087952 };
            let col = if s.phase == Phase::Error {
                0xf45c63
            } else {
                green
            };
            self.label(
                &mut p,
                if s.phase == Phase::Error { "!" } else { "✓" },
                l + 18,
                top + 11,
                col,
                false,
                20,
            );
            self.label(
                &mut p,
                &s.message,
                l + 42,
                top + 11,
                col,
                false,
                w as i32 - 54,
            )
        }
        p
    }
    pub fn show(&mut self, p: &Pixmap, monitor: Option<Rect>, position: Position) -> Result<()> {
        let r = monitor.unwrap_or_else(|| {
            let m = self
                .window
                .primary_monitor()
                .or_else(|| self.window.current_monitor());
            if let Some(m) = m {
                let s = m.size();
                let o = m.position();
                Rect {
                    left: o.x,
                    top: o.y,
                    right: o.x + s.width as i32,
                    bottom: o.y + s.height as i32,
                }
            } else {
                Rect {
                    left: 0,
                    top: 0,
                    right: 1280,
                    bottom: 720,
                }
            }
        });
        let x = (r.left + r.right - p.width() as i32) / 2;
        let (top_inset, bottom_inset) = screen_insets();
        let bottom_gap = if cfg!(target_os = "macos") {
            ((34. + bottom_inset) * self.scale).round() as i32
        } else {
            (34. * self.scale) as i32
        };
        let top_gap = if cfg!(target_os = "macos") {
            ((36. + top_inset) * self.scale).round() as i32
        } else {
            (36. * self.scale) as i32
        };
        let y = if position == Position::BottomCenter {
            r.bottom - p.height() as i32 - bottom_gap
        } else {
            r.top + top_gap
        };
        #[cfg(windows)]
        layer(&self.window, p, x, y, self.interactive)?;
        #[cfg(target_os = "macos")]
        self.show_macos(p, x, y)?;
        #[cfg(all(not(windows), not(target_os = "macos")))]
        {
            self.window
                .set_outer_position(winit::dpi::PhysicalPosition::new(x, y));
            let size = PhysicalSize::new(p.width(), p.height());
            if self.window.inner_size() != size {
                let _ = self.window.request_inner_size(size);
            }
            self.window.set_visible(true);
            self.surface
                .resize(p.width().try_into()?, p.height().try_into()?)
                .map_err(|e| anyhow::anyhow!("{e}"))?;
            let mut buf = self
                .surface
                .buffer_mut()
                .map_err(|e| anyhow::anyhow!("{e}"))?;
            for (v, px) in buf.iter_mut().zip(p.data().chunks_exact(4)) {
                *v = u32::from_le_bytes([px[2], px[1], px[0], px[3]])
            }
            buf.present().map_err(|e| anyhow::anyhow!("{e}"))?
        }
        Ok(())
    }
    #[cfg(target_os = "macos")]
    fn show_macos(&mut self, p: &Pixmap, x: i32, y: i32) -> Result<()> {
        use core_graphics::{
            color_space::CGColorSpace, data_provider::CGDataProvider, image::CGImage,
        };
        use foreign_types::ForeignType;
        use objc::{
            class, msg_send,
            runtime::{Object, YES},
            sel, sel_impl,
        };
        use winit::raw_window_handle::{HasWindowHandle, RawWindowHandle};
        self.window
            .set_outer_position(winit::dpi::PhysicalPosition::new(x, y));
        let size = PhysicalSize::new(p.width(), p.height());
        if self.window.inner_size() != size {
            let _ = self.window.request_inner_size(size);
        }
        self.window.set_visible(true);
        let data = Arc::new(p.data().to_vec());
        let provider = CGDataProvider::from_buffer(data);
        let color_space = CGColorSpace::create_device_rgb();
        let image = CGImage::new(
            p.width() as usize,
            p.height() as usize,
            8,
            32,
            p.width() as usize * 4,
            &color_space,
            core_graphics::image::CGImageAlphaInfo::CGImageAlphaPremultipliedLast as u32,
            &provider,
            false,
            0,
        );
        let RawWindowHandle::AppKit(h) = self.window.window_handle()?.as_raw() else {
            anyhow::bail!("AppKit")
        };
        let view = h.ns_view.as_ptr() as *mut Object;
        let layer: *mut Object = unsafe { msg_send![view, layer] };
        anyhow::ensure!(!layer.is_null(), "CALayer");
        unsafe {
            let _: () = msg_send![class!(CATransaction), begin];
            let _: () = msg_send![class!(CATransaction), setDisableActions:YES];
            let _: () = msg_send![layer, setContentsScale:self.scale as f64];
            let _: () = msg_send![layer, setContents:image.as_ptr()];
            let _: () = msg_send![class!(CATransaction), commit];
        }
        Ok(())
    }
}
#[cfg(target_os = "macos")]
fn screen_insets() -> (f32, f32) {
    use core_graphics::geometry::CGRect;
    use objc::{class, msg_send, runtime::Object, sel, sel_impl};
    unsafe {
        // Match winit's primary_monitor() (CGDisplay::main / menu-bar screen).
        let screens: *mut Object = msg_send![class!(NSScreen), screens];
        if screens.is_null() {
            return (0., 0.)
        }
        let screen: *mut Object = msg_send![screens, firstObject];
        if screen.is_null() {
            return (0., 0.)
        }
        let frame: CGRect = msg_send![screen, frame];
        let visible: CGRect = msg_send![screen, visibleFrame];
        let bottom = (visible.origin.y - frame.origin.y).max(0.) as f32;
        let top = ((frame.origin.y + frame.size.height)
            - (visible.origin.y + visible.size.height))
            .max(0.) as f32;
        (top, bottom)
    }
}
#[cfg(not(target_os = "macos"))]
fn screen_insets() -> (f32, f32) {
    (0., 0.)
}
#[cfg(windows)]
fn layer(window: &Window, p: &Pixmap, x: i32, y: i32, interactive: bool) -> Result<()> {
    use std::ptr::null_mut;
    use windows_sys::Win32::{
        Foundation::{POINT, SIZE},
        Graphics::Gdi::*,
        UI::WindowsAndMessaging::*,
    };
    use winit::raw_window_handle::{HasWindowHandle, RawWindowHandle};
    let RawWindowHandle::Win32(raw) = window.window_handle()?.as_raw() else {
        anyhow::bail!("HWND")
    };
    unsafe {
        let hwnd = raw.hwnd.get() as *mut _;
        let styles = GetWindowLongW(hwnd, GWL_EXSTYLE) as u32;
        let wanted = (styles & !WS_EX_TRANSPARENT)
            | WS_EX_LAYERED
            | WS_EX_NOACTIVATE
            | if interactive { 0 } else { WS_EX_TRANSPARENT }
            | WS_EX_TOPMOST
            | WS_EX_TOOLWINDOW;
        if styles != wanted {
            SetWindowLongW(hwnd, GWL_EXSTYLE, wanted as i32);
        }
        let dc = CreateCompatibleDC(null_mut());
        anyhow::ensure!(!dc.is_null(), "CreateCompatibleDC");
        let mut info: BITMAPINFO = std::mem::zeroed();
        info.bmiHeader = BITMAPINFOHEADER {
            biSize: std::mem::size_of::<BITMAPINFOHEADER>() as _,
            biWidth: p.width() as _,
            biHeight: -(p.height() as i32),
            biPlanes: 1,
            biBitCount: 32,
            biCompression: BI_RGB,
            ..std::mem::zeroed()
        };
        let mut bits = null_mut();
        let bmp = CreateDIBSection(dc, &info, DIB_RGB_COLORS, &mut bits, null_mut(), 0);
        if bmp.is_null() {
            DeleteDC(dc);
            anyhow::bail!("CreateDIBSection")
        }
        let prev = SelectObject(dc, bmp);
        for (dest, px) in
            std::slice::from_raw_parts_mut(bits as *mut [u8; 4], (p.width() * p.height()) as usize)
                .iter_mut()
                .zip(p.data().chunks_exact(4))
        {
            *dest = [px[2], px[1], px[0], px[3]]
        }
        let blend = BLENDFUNCTION {
            BlendOp: AC_SRC_OVER as _,
            BlendFlags: 0,
            SourceConstantAlpha: 255,
            AlphaFormat: AC_SRC_ALPHA as _,
        };
        let ok = UpdateLayeredWindow(
            hwnd,
            null_mut(),
            &POINT { x, y },
            &SIZE {
                cx: p.width() as _,
                cy: p.height() as _,
            },
            dc,
            &POINT { x: 0, y: 0 },
            0,
            &blend,
            ULW_ALPHA,
        );
        let err = std::io::Error::last_os_error();
        SelectObject(dc, prev);
        DeleteObject(bmp);
        DeleteDC(dc);
        if ok == 0 {
            return Err(err.into());
        }
        anyhow::ensure!(
            SetWindowPos(
                hwnd,
                HWND_TOPMOST,
                x,
                y,
                p.width() as _,
                p.height() as _,
                SWP_NOACTIVATE | SWP_SHOWWINDOW
            ) != 0,
            "SetWindowPos"
        );
    }
    Ok(())
}
#[test]
fn shaped_faces() {
    let mut fonts = font_system();
    for (family, weight, style, expected) in [
        ("Inter", Weight::SEMIBOLD, Style::Normal, "Inter-SemiBold"),
        ("Inter", Weight::NORMAL, Style::Normal, "Inter-Regular"),
        ("Inter", Weight::MEDIUM, Style::Normal, "Inter-Medium"),
        ("Inter", Weight::NORMAL, Style::Italic, "Inter-Italic"),
        (
            "JetBrains Mono",
            Weight::SEMIBOLD,
            Style::Normal,
            "JetBrainsMono-SemiBold",
        ),
    ] {
        let mut b = Buffer::new(&mut fonts, Metrics::new(26., 40.));
        let attrs = Attrs::new()
            .family(Family::Name(family))
            .weight(weight)
            .style(style);
        b.set_rich_text(
            &mut fonts,
            [("00:03.2", attrs)],
            &Attrs::new(),
            Shaping::Advanced,
            None,
        );
        b.shape_until_scroll(&mut fonts, false);
        let id = b.layout_runs().next().unwrap().glyphs[0].font_id;
        assert_eq!(fonts.db().face(id).unwrap().post_script_name, expected);
    }
}
#[test]
fn premultiplied_blend() {
    let mut pixel = [0; 4];
    blend(&mut pixel, Color::rgba(255, 128, 0, 128));
    assert_eq!(pixel, [128, 64, 0, 128]);
    blend(&mut pixel, Color::rgba(0, 255, 255, 128));
    assert_eq!(pixel[3], 192);
    assert!(pixel[..3].iter().all(|&c| c <= 192));
}
