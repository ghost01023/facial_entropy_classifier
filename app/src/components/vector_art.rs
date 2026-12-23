use crate::theme;
use crate::Message;
use iced::widget::canvas;
use iced::{mouse, Color, Element, Length, Point, Rectangle, Renderer, Size, Theme};

/// Crisp horizontal hairline divider with a crimson lead bar, traveling subtle pulse, and right ticks.
pub struct VectorRule {
    accent: Color,
    height: f32,
    phase: f32,
}

impl VectorRule {
    pub fn new(accent: Color) -> Self {
        Self {
            accent,
            height: 8.0,
            phase: 0.0,
        }
    }

    pub fn animated(mut self, phase: f32) -> Self {
        self.phase = phase;
        self
    }

    pub fn view(self) -> Element<'static, Message> {
        canvas(RuleCanvas {
            accent: self.accent,
            phase: self.phase,
        })
        .width(Length::Fill)
        .height(Length::Fixed(self.height))
        .into()
    }
}

struct RuleCanvas {
    accent: Color,
    phase: f32,
}

impl canvas::Program<Message> for RuleCanvas {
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
        let y = bounds.height * 0.5;

        let line = canvas::Path::line(Point::new(0.0, y), Point::new(bounds.width, y));
        frame.stroke(
            &line,
            canvas::Stroke::default()
                .with_color(p.border_strong)
                .with_width(1.0),
        );

        let lead_w = (bounds.width * 0.14).clamp(32.0, 84.0);
        frame.fill(
            &canvas::Path::rectangle(Point::new(0.0, y - 1.5), Size::new(lead_w, 3.0)),
            self.accent,
        );

        // Subtle traveling crimson dot pulse along the divider
        let glint_t = (self.phase * 0.30) % 1.0;
        let glint_w = 42.0;
        let gx = (bounds.width + glint_w) * glint_t - glint_w;
        let x0 = gx.max(0.0);
        let w0 = (gx + glint_w).min(bounds.width) - x0;
        if w0 > 0.0 {
            frame.fill(
                &canvas::Path::rectangle(Point::new(x0, y - 1.25), Size::new(w0, 2.5)),
                theme::with_alpha(self.accent, 0.55),
            );
        }

        // Three small angled slashes at far right
        for i in 0..3 {
            let x = bounds.width - 8.0 - (i as f32 * 8.0);
            if x > lead_w + 16.0 {
                let slash = canvas::Path::new(|b| {
                    b.move_to(Point::new(x, bounds.height - 1.0));
                    b.line_to(Point::new(x + 4.0, 1.0));
                    b.line_to(Point::new(x + 6.5, 1.0));
                    b.line_to(Point::new(x + 2.5, bounds.height - 1.0));
                    b.close();
                });
                let pulse = ((self.phase * 2.2 - i as f32 * 0.6).sin() + 1.0) * 0.5;
                let color = if i == 0 {
                    theme::with_alpha(self.accent, 0.55 + 0.45 * pulse)
                } else {
                    theme::with_alpha(p.bg_ink, 0.45 + 0.40 * pulse)
                };
                frame.fill(&slash, color);
            }
        }

        vec![frame.into_geometry()]
    }
}

/// Calm, atmospheric Vectorheart backdrop: drifting architectural bands, delicate
/// vector needles, and subtle orbiting registration crosshairs (no harsh bright scrims).
pub struct VectorBackdrop {
    pub phase: f32,
}

impl VectorBackdrop {
    pub fn view(self) -> Element<'static, Message> {
        canvas(BackdropCanvas { phase: self.phase })
            .width(Length::Fill)
            .height(Length::Fill)
            .into()
    }
}

struct BackdropCanvas {
    phase: f32,
}

impl canvas::Program<Message> for BackdropCanvas {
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

        // Subtle drifting diagonal ghost bands
        let drift_x = (self.phase * 0.22).sin() * 24.0;
        let band_1 = canvas::Path::new(|b| {
            b.move_to(Point::new(w * 0.54 + drift_x, 0.0));
            b.line_to(Point::new(w * 0.70 + drift_x, 0.0));
            b.line_to(Point::new(w * 0.36 + drift_x, h));
            b.line_to(Point::new(w * 0.20 + drift_x, h));
            b.close();
        });
        frame.fill(&band_1, theme::with_alpha(p.bg_ghost_vector, 0.52));

        let band_2 = canvas::Path::new(|b| {
            b.move_to(Point::new(w * 0.76 - drift_x * 0.6, 0.0));
            b.line_to(Point::new(w * 0.82 - drift_x * 0.6, 0.0));
            b.line_to(Point::new(w * 0.48 - drift_x * 0.6, h));
            b.line_to(Point::new(w * 0.42 - drift_x * 0.6, h));
            b.close();
        });
        frame.fill(&band_2, theme::with_alpha(p.bg_ghost_vector, 0.40));

        // Subtle flying Vectorheart needles
        draw_flying_needles(&mut frame, w, h, self.phase, 0.42);

        // Corner registration crosshairs with small orbiting accent dot
        let crosshairs = [(w - 28.0, 24.0), (24.0, h - 24.0), (w - 28.0, h - 24.0)];
        let stroke = canvas::Stroke::default()
            .with_color(theme::with_alpha(p.bg_ink, 0.28))
            .with_width(1.0);
        for (idx, (cx, cy)) in crosshairs.iter().enumerate() {
            frame.stroke(
                &canvas::Path::line(Point::new(cx - 6.0, *cy), Point::new(cx + 6.0, *cy)),
                stroke,
            );
            frame.stroke(
                &canvas::Path::line(Point::new(*cx, cy - 6.0), Point::new(*cx, cy + 6.0)),
                stroke,
            );
            let angle = self.phase * 0.75 + idx as f32 * 2.1;
            frame.fill(
                &canvas::Path::circle(
                    Point::new(cx + angle.cos() * 10.0, cy + angle.sin() * 10.0),
                    1.6,
                ),
                theme::with_alpha(p.accent, 0.55),
            );
        }

        vec![frame.into_geometry()]
    }
}

/// Delicate ambient overlay for the Overview screen (no overpowering diagonal flash scrim).
pub struct HeroLiveOverlay {
    pub phase: f32,
}

impl HeroLiveOverlay {
    pub fn view(self) -> Element<'static, Message> {
        canvas(HeroOverlayCanvas { phase: self.phase })
            .width(Length::Fill)
            .height(Length::Fill)
            .into()
    }
}

struct HeroOverlayCanvas {
    phase: f32,
}

impl canvas::Program<Message> for HeroOverlayCanvas {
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

        // Subtle drifting ghost needles in open negative space
        draw_flying_needles(&mut frame, w, h, self.phase, 0.35);

        // Animated micro-parallelogram cadence in top-right corner
        for i in 0..5 {
            let cycle = (self.phase * 0.55 + i as f32 * 0.2) % 1.0;
            let alpha = (cycle * std::f32::consts::PI).sin().max(0.0) * 0.55;
            let bx = w - 110.0 + (i as f32) * 14.0;
            let by = 28.0;
            let block = canvas::Path::new(|b| {
                b.move_to(Point::new(bx, by + 11.0));
                b.line_to(Point::new(bx + 5.0, by));
                b.line_to(Point::new(bx + 10.0, by));
                b.line_to(Point::new(bx + 5.0, by + 11.0));
                b.close();
            });
            let color = if i % 2 == 0 {
                theme::with_alpha(p.accent, alpha)
            } else {
                theme::with_alpha(p.bg_ink, alpha)
            };
            frame.fill(&block, color);
        }

        vec![frame.into_geometry()]
    }
}

fn draw_flying_needles(frame: &mut canvas::Frame, w: f32, h: f32, phase: f32, max_alpha: f32) {
    let p = theme::palette();
    let specs: [(f32, f32, f32, f32, f32, bool); 6] = [
        (0.10, 0.22, 95.0, 2.0, 0.14, true),
        (0.28, 0.12, 68.0, 1.4, 0.20, false),
        (0.50, 0.31, 82.0, 1.8, 0.12, true),
        (0.68, 0.08, 60.0, 1.4, 0.22, false),
        (0.80, 0.26, 98.0, 2.0, 0.16, true),
        (0.92, 0.38, 74.0, 1.6, 0.15, true),
    ];

    for (idx, (x_frac, speed_offset, len, thick, speed, is_red)) in specs.into_iter().enumerate() {
        let t = (phase * speed + speed_offset + idx as f32 * 0.15) % 1.0;
        let alpha = (t * std::f32::consts::PI).sin().max(0.0) * max_alpha;
        let travel = 200.0;
        let x = w * x_frac + (t - 0.5) * travel * 0.52;
        let y = h * (0.95 - t * 0.90);
        let dx = len * 0.52;
        let dy = len * 0.85;

        let needle = canvas::Path::new(|b| {
            b.move_to(Point::new(x, y));
            b.line_to(Point::new(x + dx, y - dy));
            b.line_to(Point::new(x + dx + thick, y - dy));
            b.line_to(Point::new(x + thick, y));
            b.close();
        });
        let color = if is_red {
            theme::with_alpha(p.accent, alpha)
        } else {
            theme::with_alpha(p.bg_ink, alpha * 0.7)
        };
        frame.fill(&needle, color);
    }
}

/// Crisp brand mark with subtle animated pulse across the double chevrons.
pub struct VectorBrandMark {
    pub phase: f32,
}

impl VectorBrandMark {
    pub fn view(self) -> Element<'static, Message> {
        canvas(BrandCanvas { phase: self.phase })
            .width(Length::Fixed(34.0))
            .height(Length::Fixed(22.0))
            .into()
    }
}

struct BrandCanvas {
    phase: f32,
}

impl canvas::Program<Message> for BrandCanvas {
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
        let h = bounds.height;
        let mid = h * 0.5;
        let nudge = ((self.phase * 1.8).sin() + 1.0) * 0.8;

        let c1 = canvas::Path::new(|b| {
            b.move_to(Point::new(1.0 + nudge * 0.4, 2.0));
            b.line_to(Point::new(8.5 + nudge * 0.4, 2.0));
            b.line_to(Point::new(16.0 + nudge * 0.4, mid));
            b.line_to(Point::new(8.5 + nudge * 0.4, h - 2.0));
            b.line_to(Point::new(1.0 + nudge * 0.4, h - 2.0));
            b.line_to(Point::new(8.5 + nudge * 0.4, mid));
            b.close();
        });
        frame.fill(&c1, p.accent);

        let c2 = canvas::Path::new(|b| {
            b.move_to(Point::new(15.5 + nudge, 2.0));
            b.line_to(Point::new(23.0 + nudge, 2.0));
            b.line_to(Point::new(30.5 + nudge, mid));
            b.line_to(Point::new(23.0 + nudge, h - 2.0));
            b.line_to(Point::new(15.5 + nudge, h - 2.0));
            b.line_to(Point::new(23.0 + nudge, mid));
            b.close();
        });
        frame.fill(&c2, p.bg_ink);

        vec![frame.into_geometry()]
    }
}

/// Continuously rotating optical aperture reticle for empty media drop stages.
pub struct VectorReticleGraphic {
    pub accent: Color,
    pub phase: f32,
}

impl VectorReticleGraphic {
    pub fn view(self) -> Element<'static, Message> {
        canvas(ReticleCanvas {
            accent: self.accent,
            phase: self.phase,
        })
        .width(Length::Fixed(112.0))
        .height(Length::Fixed(112.0))
        .into()
    }
}

struct ReticleCanvas {
    accent: Color,
    phase: f32,
}

impl canvas::Program<Message> for ReticleCanvas {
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
        let cx = w * 0.5;
        let cy = h * 0.5;
        let pulse = ((self.phase * 2.0).sin() + 1.0) * 0.5;

        for i in 0..12 {
            let angle = self.phase * 0.55 + i as f32 * (std::f32::consts::TAU / 12.0);
            let r_in = 34.0;
            let r_out = if i % 3 == 0 { 44.0 } else { 39.0 };
            let p1 = Point::new(cx + angle.cos() * r_in, cy + angle.sin() * r_in);
            let p2 = Point::new(cx + angle.cos() * r_out, cy + angle.sin() * r_out);
            let color = if i % 3 == 0 { self.accent } else { p.bg_ink };
            frame.stroke(
                &canvas::Path::line(p1, p2),
                canvas::Stroke::default()
                    .with_color(color)
                    .with_width(if i % 3 == 0 { 2.0 } else { 1.2 }),
            );
        }

        frame.stroke(
            &canvas::Path::circle(Point::new(cx, cy), 19.0 + pulse * 4.0),
            canvas::Stroke::default()
                .with_color(self.accent)
                .with_width(1.6),
        );

        let b = 12.0;
        let m = 5.0 + pulse * 2.5;
        let bracket_stroke = canvas::Stroke::default()
            .with_color(p.bg_ink)
            .with_width(1.8);
        for (px, py, dx, dy) in [
            (m, m, b, b),
            (w - m, m, -b, b),
            (m, h - m, b, -b),
            (w - m, h - m, -b, -b),
        ] {
            frame.stroke(
                &canvas::Path::line(Point::new(px, py), Point::new(px + dx, py)),
                bracket_stroke,
            );
            frame.stroke(
                &canvas::Path::line(Point::new(px, py), Point::new(px, py + dy)),
                bracket_stroke,
            );
        }

        let orbit_a = -self.phase * 1.25;
        frame.fill(
            &canvas::Path::circle(
                Point::new(cx + orbit_a.cos() * 27.0, cy + orbit_a.sin() * 27.0),
                2.4,
            ),
            self.accent,
        );
        frame.fill(&canvas::Path::circle(Point::new(cx, cy), 3.0), p.bg_ink);

        vec![frame.into_geometry()]
    }
}
