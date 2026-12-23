use crate::theme::{self, fonts, radius, type_scale};
use crate::Message;
use iced::widget::{canvas, container, row, space, text};
use iced::{mouse, Alignment, Background, Border, Color, Element, Length, Point, Rectangle, Renderer, Size, Theme};

/// Crisp status badge with pulsing indicator square.
pub struct StatusBadge<'a> {
    label: &'a str,
    color: Color,
    pulse: f32,
    pulsing: bool,
}

impl<'a> StatusBadge<'a> {
    pub fn new(label: &'a str, color: Color) -> Self {
        Self {
            label,
            color,
            pulse: 1.0,
            pulsing: false,
        }
    }

    pub fn pulsing(mut self, pulse: f32) -> Self {
        self.pulse = pulse;
        self.pulsing = true;
        self
    }

    pub fn view(self) -> Element<'a, Message> {
        let color = self.color;
        let dot_alpha = if self.pulsing {
            0.28 + 0.72 * self.pulse
        } else {
            1.0
        };
        let fill_alpha = if self.pulsing {
            0.08 + 0.08 * self.pulse
        } else {
            0.10
        };

        container(
            row![
                container(space().width(7.0).height(7.0)).style(move |_| container::Style {
                    background: Some(Background::Color(theme::with_alpha(color, dot_alpha))),
                    border: Border {
                        radius: radius::SM.into(),
                        ..Default::default()
                    },
                    ..Default::default()
                }),
                text(self.label.to_uppercase())
                    .font(fonts::MONO_BOLD)
                    .size(type_scale::MICRO)
                    .color(color),
            ]
            .spacing(8)
            .align_y(Alignment::Center),
        )
        .padding([5, 10])
        .style(move |_theme: &Theme| container::Style {
            background: Some(Background::Color(theme::with_alpha(color, fill_alpha))),
            border: Border {
                color,
                width: 1.25,
                radius: radius::SM.into(),
            },
            ..Default::default()
        })
        .into()
    }
}

/// Angled-stripe progress bar with subtle moving highlight notch.
pub struct AnimatedProgressBar {
    phase: f32,
    sweep: f32,
    color: Color,
    width: f32,
}

impl AnimatedProgressBar {
    pub fn new(sweep: f32, color: Color) -> Self {
        Self {
            phase: sweep * 4.0,
            sweep,
            color,
            width: 280.0,
        }
    }

    pub fn phase(mut self, phase: f32) -> Self {
        self.phase = phase;
        self
    }

    pub fn width(mut self, width: f32) -> Self {
        self.width = width;
        self
    }

    pub fn view(self) -> Element<'static, Message> {
        canvas(ProgressCanvas {
            phase: self.phase,
            sweep: self.sweep,
            color: self.color,
        })
        .width(Length::Fixed(self.width))
        .height(Length::Fixed(12.0))
        .into()
    }
}

struct ProgressCanvas {
    phase: f32,
    sweep: f32,
    color: Color,
}

impl canvas::Program<Message> for ProgressCanvas {
    type State = ();

    fn draw(
        &self,
        _state: &Self::State,
        renderer: &Renderer,
        _theme: &Theme,
        bounds: Rectangle,
        _cursor: mouse::Cursor,
    ) -> Vec<canvas::Geometry> {
        let p = theme::palette();
        let mut frame = canvas::Frame::new(renderer, bounds.size());

        let track = canvas::Path::rectangle(Point::ORIGIN, bounds.size());
        frame.fill(&track, p.bg_elevated);

        let stripe_step = 12.0;
        let offset = (self.phase * 34.0) % stripe_step;
        let mut sx = -stripe_step + offset;
        while sx < bounds.width + stripe_step {
            let stripe = canvas::Path::new(|b| {
                b.move_to(Point::new(sx, bounds.height));
                b.line_to(Point::new(sx + 5.0, 0.0));
                b.line_to(Point::new(sx + 9.0, 0.0));
                b.line_to(Point::new(sx + 4.0, bounds.height));
                b.close();
            });
            frame.fill(&stripe, theme::with_alpha(p.bg_ink, 0.12));
            sx += stripe_step;
        }

        let bar_w = (bounds.width * 0.34).max(36.0);
        let travel = bounds.width - bar_w;
        let t = if self.sweep < 0.5 {
            self.sweep * 2.0
        } else {
            (1.0 - self.sweep) * 2.0
        };
        let x = travel * t;
        let slant = 5.0;

        let indicator = canvas::Path::new(|b| {
            b.move_to(Point::new(x, bounds.height));
            b.line_to(Point::new((x + slant).min(bounds.width), 0.0));
            b.line_to(Point::new((x + bar_w).min(bounds.width), 0.0));
            b.line_to(Point::new((x + bar_w - slant).max(0.0), bounds.height));
            b.close();
        });
        frame.fill(&indicator, self.color);

        frame.stroke(
            &track,
            canvas::Stroke::default()
                .with_color(p.border_strong)
                .with_width(1.25),
        );

        vec![frame.into_geometry()]
    }
}

/// Live 28-bar 512-d embedding / nearest-neighbor comparison visualizer.
pub struct NearestNeighborVisualizer {
    pub phase: f32,
    pub active: bool,
    pub accent: Color,
    pub width: f32,
    pub height: f32,
}

impl NearestNeighborVisualizer {
    pub fn view(self) -> Element<'static, Message> {
        canvas(VectorBarsCanvas {
            phase: self.phase,
            active: self.active,
            accent: self.accent,
        })
        .width(if self.width > 0.0 {
            Length::Fixed(self.width)
        } else {
            Length::Fill
        })
        .height(Length::Fixed(self.height))
        .into()
    }
}

struct VectorBarsCanvas {
    phase: f32,
    active: bool,
    accent: Color,
}

impl canvas::Program<Message> for VectorBarsCanvas {
    type State = ();

    fn draw(
        &self,
        _state: &Self::State,
        renderer: &Renderer,
        _theme: &Theme,
        bounds: Rectangle,
        _cursor: mouse::Cursor,
    ) -> Vec<canvas::Geometry> {
        let p = theme::palette();
        let mut frame = canvas::Frame::new(renderer, bounds.size());

        let bg = canvas::Path::rectangle(Point::ORIGIN, bounds.size());
        frame.fill(&bg, p.bg_elevated);

        let bars = 28usize;
        let gap = 3.0;
        let pad_x = 8.0;
        let pad_y = 6.0;
        let avail_w = (bounds.width - pad_x * 2.0 - gap * (bars - 1) as f32).max(10.0);
        let bar_w = avail_w / bars as f32;
        let max_h = (bounds.height - pad_y * 2.0).max(6.0);

        let sweep_idx = ((self.phase * 1.45) % 1.0) * bars as f32;

        for i in 0..bars {
            let fi = i as f32;
            let amp = if self.active {
                let w1 = (self.phase * 5.8 + fi * 0.55).sin() * 0.5 + 0.5;
                let w2 = (self.phase * 2.9 - fi * 0.85).cos() * 0.5 + 0.5;
                0.20 + 0.80 * (w1 * 0.65 + w2 * 0.35)
            } else {
                0.15 + 0.20 * ((self.phase * 1.2 + fi * 0.35).sin() * 0.5 + 0.5)
            };

            let bh = max_h * amp;
            let x = pad_x + fi * (bar_w + gap);
            let y = bounds.height - pad_y - bh;

            let dist = (fi - sweep_idx).abs();
            let color = if self.active && dist < 2.2 {
                self.accent
            } else if self.active && dist < 4.5 {
                theme::mix(p.bg_ink, self.accent, 0.45)
            } else {
                theme::with_alpha(p.bg_ink, if self.active { 0.78 } else { 0.30 })
            };

            frame.fill(
                &canvas::Path::rectangle(Point::new(x, y), Size::new(bar_w.max(2.0), bh)),
                color,
            );
        }

        let thresh_y = bounds.height - pad_y - max_h * 0.62;
        frame.stroke(
            &canvas::Path::line(Point::new(0.0, thresh_y), Point::new(bounds.width, thresh_y)),
            canvas::Stroke::default()
                .with_color(theme::with_alpha(self.accent, 0.55))
                .with_width(1.0),
        );

        frame.stroke(
            &bg,
            canvas::Stroke::default()
                .with_color(p.border_strong)
                .with_width(1.0),
        );

        vec![frame.into_geometry()]
    }
}

/// Refined biometric preview overlay — NO overpowering diagonal highlight!
/// 1. Smooth shutter-curtain reveal whenever an image is added or changed.
/// 2. Perimeter border progress trace + delicate 1.5px horizontal scan hairline while scanning.
/// 3. Subtle breathing corner brackets.
pub struct ScanHudOverlay {
    pub phase: f32,
    pub active: bool,
    pub reveal_progress: f32,
    pub accent: Color,
}

impl ScanHudOverlay {
    pub fn view(self) -> Element<'static, Message> {
        canvas(ScanHudCanvas {
            phase: self.phase,
            active: self.active,
            reveal_progress: self.reveal_progress,
            accent: self.accent,
        })
        .width(Length::Fill)
        .height(Length::Fill)
        .into()
    }
}

struct ScanHudCanvas {
    phase: f32,
    active: bool,
    reveal_progress: f32,
    accent: Color,
}

impl canvas::Program<Message> for ScanHudCanvas {
    type State = ();

    fn draw(
        &self,
        _state: &Self::State,
        renderer: &Renderer,
        _theme: &Theme,
        bounds: Rectangle,
        _cursor: mouse::Cursor,
    ) -> Vec<canvas::Geometry> {
        let p = theme::palette();
        let mut frame = canvas::Frame::new(renderer, bounds.size());
        let w = bounds.width;
        let h = bounds.height;

        // 1. Shutter-curtain reveal transition (0.0 = covered -> 1.0 = fully open)
        if self.reveal_progress < 0.995 {
            let covered_ratio = (1.0 - self.reveal_progress).clamp(0.0, 1.0);
            let panel_h = h * covered_ratio * 0.52;
            // Top & bottom shutter leaves parting smoothly from center
            frame.fill(
                &canvas::Path::rectangle(Point::ORIGIN, Size::new(w, panel_h)),
                p.bg_surface,
            );
            frame.fill(
                &canvas::Path::rectangle(Point::new(0.0, h - panel_h), Size::new(w, panel_h)),
                p.bg_surface,
            );
            // Crisp crimson leading edges on both shutter leaves
            frame.fill(
                &canvas::Path::rectangle(Point::new(0.0, (panel_h - 2.0).max(0.0)), Size::new(w, 2.0)),
                self.accent,
            );
            frame.fill(
                &canvas::Path::rectangle(Point::new(0.0, h - panel_h), Size::new(w, 2.0)),
                self.accent,
            );
        }

        // 2. Refined, non-overpowering scanning effects
        if self.active {
            // Perimeter progress trace racing around the 4 frame borders
            let perim = 2.0 * (w + h);
            let head = ((self.phase * 0.55) % 1.0) * perim;
            let seg = (perim * 0.18).max(80.0);
            draw_perimeter_trace(&mut frame, w, h, head, seg, self.accent);

            // Delicate horizontal hairline scan beam with whisper-soft 18px tail
            let cycle = (self.phase * 0.95) % 2.0;
            let going_down = cycle < 1.0;
            let t = if going_down { cycle } else { 2.0 - cycle };
            let sy = t * (h - 20.0) + 10.0;

            let tail_h = 18.0;
            let y_tail = if going_down { (sy - tail_h).max(0.0) } else { sy };
            frame.fill(
                &canvas::Path::rectangle(Point::new(8.0, y_tail), Size::new((w - 16.0).max(0.0), tail_h)),
                theme::with_alpha(self.accent, 0.08),
            );
            frame.fill(
                &canvas::Path::rectangle(Point::new(8.0, sy - 0.75), Size::new((w - 16.0).max(0.0), 1.5)),
                theme::with_alpha(self.accent, 0.85),
            );

            // Gentle breathing corner brackets
            let pulse = ((self.phase * 3.0).sin() + 1.0) * 0.5;
            let inset = 10.0 + pulse * 3.5;
            let blen = 22.0;
            let bs = canvas::Stroke::default()
                .with_color(self.accent)
                .with_width(2.2);
            for (px, py, dx, dy) in [
                (inset, inset, blen, blen),
                (w - inset, inset, -blen, blen),
                (inset, h - inset, blen, -blen),
                (w - inset, h - inset, -blen, -blen),
            ] {
                frame.stroke(
                    &canvas::Path::line(Point::new(px, py), Point::new(px + dx, py)),
                    bs,
                );
                frame.stroke(
                    &canvas::Path::line(Point::new(px, py), Point::new(px, py + dy)),
                    bs,
                );
            }
        } else {
            // Minimal subtle static-plus-breathing corner registration ticks
            let m = 9.0;
            let len = 10.0;
            let alpha = 0.35 + 0.20 * ((self.phase * 1.4).sin() + 1.0) * 0.5;
            let s = canvas::Stroke::default()
                .with_color(theme::with_alpha(p.bg_ink, alpha))
                .with_width(1.25);
            for (px, py, dx, dy) in [
                (m, m, len, len),
                (w - m, m, -len, len),
                (m, h - m, len, -len),
                (w - m, h - m, -len, -len),
            ] {
                frame.stroke(
                    &canvas::Path::line(Point::new(px, py), Point::new(px + dx, py)),
                    s,
                );
                frame.stroke(
                    &canvas::Path::line(Point::new(px, py), Point::new(px, py + dy)),
                    s,
                );
            }
        }

        vec![frame.into_geometry()]
    }
}

fn draw_perimeter_trace(
    frame: &mut canvas::Frame,
    w: f32,
    h: f32,
    start: f32,
    length: f32,
    color: Color,
) {
    let perim = 2.0 * (w + h);
    let steps = 16;
    let stroke = canvas::Stroke::default().with_color(color).with_width(3.0);
    for i in 0..steps {
        let d0 = (start + (i as f32 / steps as f32) * length) % perim;
        let d1 = (start + ((i + 1) as f32 / steps as f32) * length) % perim;
        let p0 = point_on_perimeter(w, h, d0);
        let p1 = point_on_perimeter(w, h, d1);
        if (p0.x - p1.x).abs() < w * 0.9 && (p0.y - p1.y).abs() < h * 0.9 {
            frame.stroke(&canvas::Path::line(p0, p1), stroke);
        }
    }
}

fn point_on_perimeter(w: f32, h: f32, dist: f32) -> Point {
    let d = dist.max(0.0);
    if d < w {
        Point::new(d, 1.5)
    } else if d < w + h {
        Point::new(w - 1.5, d - w)
    } else if d < 2.0 * w + h {
        Point::new(w - (d - w - h), h - 1.5)
    } else {
        Point::new(1.5, (h - (d - 2.0 * w - h)).max(0.0))
    }
}
