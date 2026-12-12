//! Hardware Test: checks a 3DS's buttons, Circle Pad and C-stick, touchscreen,
//! screens, speakers and cameras.
#![no_std]

extern crate alloc;

use aurora::math::{atan2, cos, sin, sqrt};
use aurora::{camera, music, system, *};

aurora::main!(main);

const BG: Color = Color(0x15171D);
const PANEL: Color = Color(0x252935);
const EDGE: Color = Color(0x3A4050);
const TEXT: Color = Color(0xECEFF5);
const DIM: Color = Color(0x8A91A3);
const ACCENT: Color = Color(0x58C8DE);
const GOOD: Color = Color(0x5CD68A);
const WARN: Color = Color(0xF0B04A);
const BAD: Color = Color(0xF06A6A);

const TAB_H: i32 = 24;
const TABS: [&str; 6] = ["Buttons", "Sticks", "Touch", "Screens", "Sound", "Camera"];

fn tab_bar(b: Screen, current: usize, t: &Touch) -> Option<usize> {
    let w = 320 / TABS.len() as i32;
    let mut picked = None;
    b.rect(0, 0, 320, TAB_H, PANEL);
    for (i, name) in TABS.iter().enumerate() {
        let x = i as i32 * w;
        if i == current {
            b.rect(x, 0, w, TAB_H, EDGE);
            b.rect(x, TAB_H - 3, w, 3, ACCENT);
        }
        b.print(x + (w - Font::Small.width(name)) / 2, 6, Font::Small, if i == current { TEXT } else { DIM }, name);
        if t.tapped(x, 0, w, TAB_H) {
            picked = Some(i);
        }
    }
    picked
}

/// A button on the bottom screen; true when tapped.
#[allow(clippy::too_many_arguments)]
fn button(b: Screen, t: &Touch, x: i32, y: i32, w: i32, h: i32, label: &str, on: bool) -> bool {
    let pressed = t.held_in(x, y, w, h);
    b.round_rect(x, y, w, h, 6, if on || pressed { ACCENT } else { PANEL });
    let c = if on || pressed { BG } else { TEXT };
    b.print(x + (w - Font::Regular.width(label)) / 2, y + (h - 14) / 2, Font::Regular, c, label);
    t.tapped(x, y, w, h)
}

fn centered(s: Screen, y: i32, font: Font, color: Color, text: &str) {
    s.print((s.width() - font.width(text)) / 2, y, font, color, text);
}

// ---- Buttons ----

const BUTTONS: [(Keys, &str); 14] = [
    (Keys::A, "A"),
    (Keys::B, "B"),
    (Keys::X, "X"),
    (Keys::Y, "Y"),
    (Keys::UP, "Up"),
    (Keys::DOWN, "Down"),
    (Keys::LEFT, "Left"),
    (Keys::RIGHT, "Right"),
    (Keys::L, "L"),
    (Keys::R, "R"),
    (Keys::ZL, "ZL"),
    (Keys::ZR, "ZR"),
    (Keys::START, "START"),
    (Keys::SELECT, "SELECT"),
];

struct Buttons {
    presses: [u32; 14],
    /// Pressed again within a few frames of letting go: a worn contact.
    bounces: [u32; 14],
    last_up: [u32; 14],
}

impl Buttons {
    fn new() -> Buttons {
        Buttons { presses: [0; 14], bounces: [0; 14], last_up: [0; 14] }
    }

    fn update(&mut self, frame: u32, down: Keys, up: Keys) {
        for (i, (k, _)) in BUTTONS.iter().enumerate() {
            if down.contains(*k) {
                self.presses[i] += 1;
                if self.last_up[i] != 0 && frame - self.last_up[i] <= 3 {
                    self.bounces[i] += 1;
                }
            }
            if up.contains(*k) {
                self.last_up[i] = frame;
            }
        }
    }

    fn draw(&mut self, held: Keys, new3ds: bool, t: &Touch) {
        let s = Screen::Top;
        let lit = |k: Keys| held.contains(k);
        let tested = |i: usize| self.presses[i] > 0;
        let state = |i: usize| {
            if lit(BUTTONS[i].0) {
                ACCENT
            } else if self.bounces[i] > 0 {
                WARN
            } else if tested(i) {
                Color(0x2E5A45)
            } else {
                PANEL
            }
        };
        // The console's outline.
        s.round_rect(30, 34, 340, 196, 18, Color(0x1D2028));
        // Shoulders.
        s.round_rect(30, 20, 80, 20, 8, state(8));
        s.print(62, 23, Font::Small, TEXT, "L");
        s.round_rect(290, 20, 80, 20, 8, state(9));
        s.print(325, 23, Font::Small, TEXT, "R");
        if new3ds {
            s.round_rect(114, 20, 50, 16, 6, state(10));
            s.print(130, 21, Font::Small, TEXT, "ZL");
            s.round_rect(236, 20, 50, 16, 6, state(11));
            s.print(251, 21, Font::Small, TEXT, "ZR");
        }
        // D-pad.
        let (dx, dy) = (100, 150);
        s.rect(dx - 13, dy - 13, 26, 26, PANEL);
        s.rect(dx - 13, dy - 45, 26, 32, state(4));
        s.rect(dx - 13, dy + 13, 26, 32, state(5));
        s.rect(dx - 45, dy - 13, 32, 26, state(6));
        s.rect(dx + 13, dy - 13, 32, 26, state(7));
        // Face buttons.
        let (fx, fy) = (300, 150);
        for (i, ox, oy, name) in [(0usize, 36, 0, "A"), (1, 0, 36, "B"), (2, 0, -36, "X"), (3, -36, 0, "Y")] {
            s.circle(fx + ox, fy + oy, 17, state(i));
            s.print(fx + ox - Font::Bold.width(name) / 2, fy + oy - 7, Font::Bold, TEXT, name);
        }
        // START and SELECT.
        s.round_rect(160, 200, 36, 12, 6, state(13));
        s.print(156, 214, Font::Small, DIM, "SELECT");
        s.round_rect(206, 200, 36, 12, 6, state(12));
        s.print(206, 214, Font::Small, DIM, "START");
        // Held now, in the middle.
        let names: Vec<&str> = held.names().filter(|n| !n.starts_with("Pad") && !n.starts_with("Stick") && *n != "Touch").collect();
        centered(s, 80, Font::Title, if names.is_empty() { DIM } else { TEXT }, &if names.is_empty() { "Press each button".into() } else { names.join(" + ") });
        let count = if new3ds { 14 } else { 12 };
        let done = (0..14).filter(|&i| (new3ds || !(10..=11).contains(&i)) && tested(i)).count();
        centered(s, 110, Font::Regular, if done == count { GOOD } else { DIM }, &format!("{done} of {count} tested"));

        let b = Screen::Bottom;
        b.print(10, 32, Font::Bold, TEXT, "Presses");
        for (i, (_, name)) in BUTTONS.iter().enumerate() {
            if !new3ds && (10..=11).contains(&i) {
                continue;
            }
            let (x, y) = (10 + (i as i32 % 4) * 76, 54 + (i as i32 / 4) * 30);
            b.round_rect(x, y, 70, 24, 5, if lit(BUTTONS[i].0) { ACCENT } else { PANEL });
            let c = if lit(BUTTONS[i].0) { BG } else if self.bounces[i] > 0 { WARN } else if tested(i) { GOOD } else { DIM };
            b.print(x + 6, y + 6, Font::Small, c, name);
            let n = format!("{}", self.presses[i]);
            b.print(x + 64 - Font::Small.width(&n), y + 6, Font::Small, c, &n);
        }
        let bounced: u32 = self.bounces.iter().sum();
        if bounced > 0 {
            b.print(10, 176, Font::Small, WARN, "Orange: pressed twice in a blink, a sign of a");
            b.print(10, 189, Font::Small, WARN, "worn contact. One press should count once.");
        } else {
            b.print(10, 176, Font::Small, DIM, "One press should count once. A button that");
            b.print(10, 189, Font::Small, DIM, "counts twice turns orange.");
        }
        if button(b, t, 240, 206, 70, 26, "Reset", false) {
            *self = Buttons::new();
        }
    }
}

// ---- Circle Pad and C-stick ----

const BINS: usize = 48;

struct Stick {
    trail: Vec<(i32, i32)>,
    /// The farthest the stick reached, by direction.
    reach: [f32; BINS],
    max: (i32, i32),
}

impl Stick {
    fn new() -> Stick {
        Stick { trail: Vec::new(), reach: [0.0; BINS], max: (0, 0) }
    }

    fn update(&mut self, x: i32, y: i32) {
        self.trail.push((x, y));
        if self.trail.len() > 90 {
            self.trail.remove(0);
        }
        let r = sqrt((x * x + y * y) as f32);
        if r > 8.0 {
            let a = atan2(y as f32, x as f32);
            let bin = ((a / (2.0 * core::f32::consts::PI) + 1.0) * BINS as f32) as usize % BINS;
            self.reach[bin] = self.reach[bin].max(r);
        }
        self.max = (self.max.0.max(x.abs()), self.max.1.max(y.abs()));
    }

    /// The share of directions reached, and the average reach there (0..1).
    fn coverage(&self) -> (usize, f32) {
        let hit: Vec<f32> = self.reach.iter().copied().filter(|r| *r > 0.0).collect();
        let avg = if hit.is_empty() { 0.0 } else { hit.iter().sum::<f32>() / hit.len() as f32 / 127.0 };
        (hit.len(), avg)
    }

    fn draw(&self, s: Screen, cx: i32, cy: i32, now: Option<(i32, i32)>, name: &str) {
        const R: i32 = 74;
        let k = R as f32 / 127.0;
        s.print(cx - Font::Bold.width(name) / 2, 6, Font::Bold, TEXT, name);
        let Some((x, y)) = now else {
            s.circle_outline(cx, cy, R, EDGE);
            centered_at(s, cx, cy - 8, Font::Small, DIM, "Not on this console");
            centered_at(s, cx, cy + 6, Font::Small, DIM, "(New 3DS only)");
            return;
        };
        s.circle(cx, cy, R, Color(0x1D2028));
        s.circle_outline(cx, cy, R, EDGE);
        s.circle_outline(cx, cy, R / 2, Color(0x2A2E39));
        s.line(cx - R, cy, cx + R, cy, Color(0x2A2E39));
        s.line(cx, cy - R, cx, cy + R, Color(0x2A2E39));
        // Where it has reached, all round.
        for i in 0..BINS {
            let j = (i + 1) % BINS;
            if self.reach[i] > 0.0 && self.reach[j] > 0.0 {
                let p = |n: usize| {
                    let a = (n as f32 + 0.5) / BINS as f32 * 2.0 * core::f32::consts::PI;
                    (cx + (cos(a) * self.reach[n] * k) as i32, cy - (sin(a) * self.reach[n] * k) as i32)
                };
                let (a, b) = (p(i), p(j));
                s.line(a.0, a.1, b.0, b.1, GOOD);
            }
        }
        for w in self.trail.windows(2) {
            let (a, b) = (w[0], w[1]);
            s.line(cx + (a.0 as f32 * k) as i32, cy - (a.1 as f32 * k) as i32, cx + (b.0 as f32 * k) as i32, cy - (b.1 as f32 * k) as i32, Color(0x3D7F8E));
        }
        let (px, py) = (cx + (x as f32 * k) as i32, cy - (y as f32 * k) as i32);
        s.circle(px, py, 6, ACCENT);
        let at_rest = x == 0 && y == 0;
        let r = sqrt((x * x + y * y) as f32) / 127.0 * 100.0;
        centered_at(s, cx, cy + R + 8, Font::Small, TEXT, &format!("x {x:>4}   y {y:>4}   {r:.0}%"));
        centered_at(s, cx, cy + R + 22, Font::Small, if at_rest { GOOD } else { DIM }, if at_rest { "Centred" } else { "Moved" });
    }
}

fn centered_at(s: Screen, cx: i32, y: i32, font: Font, color: Color, text: &str) {
    s.print(cx - font.width(text) / 2, y, font, color, text);
}

struct Sticks {
    pad: Stick,
    cstick: Stick,
}

impl Sticks {
    fn draw(&mut self, t: &Touch) {
        let pad = circle_pad();
        let cs = c_stick();
        self.pad.update(pad.0, pad.1);
        if let Some(c) = cs {
            self.cstick.update(c.0, c.1);
        }
        let s = Screen::Top;
        self.pad.draw(s, 100, 112, Some(pad), "Circle Pad");
        self.cstick.draw(s, 300, 112, cs, "C-stick");

        let b = Screen::Bottom;
        let mut y = 34;
        for (name, st, there) in [("Circle Pad", &self.pad, true), ("C-stick", &self.cstick, cs.is_some())] {
            if !there {
                continue;
            }
            let (dirs, avg) = st.coverage();
            b.print(10, y, Font::Bold, TEXT, name);
            let full = dirs == BINS;
            let line = if dirs == 0 {
                "Roll it slowly round its edge.".to_string()
            } else if !full {
                format!("Round the edge: {} of {} directions so far", dirs, BINS)
            } else {
                format!("Reaches {:.0}% of full range on average", avg * 100.0)
            };
            b.print(10, y + 18, Font::Small, if full && avg >= 0.85 { GOOD } else if full { WARN } else { DIM }, &line);
            y += 44;
        }
        b.print(10, y, Font::Small, DIM, "Let go: both should read 0, 0 (Centred).");
        b.print(10, y + 13, Font::Small, DIM, "A stick that doesn't is drifting. The green line");
        b.print(10, y + 26, Font::Small, DIM, "is how far it reaches; it should be a circle.");
        if button(b, t, 240, 206, 70, 26, "Reset", false) {
            self.pad = Stick::new();
            self.cstick = Stick::new();
        }
    }
}

// ---- Touch ----

const POINTS: [(i32, i32); 9] = [(24, 48), (160, 48), (296, 48), (24, 120), (160, 120), (296, 120), (24, 192), (160, 192), (296, 192)];

struct TouchTest {
    targets: bool,
    lines: Vec<(i16, i16, i16, i16)>,
    last: Option<(i32, i32)>,
    hits: Vec<(i32, i32)>,
    samples: u32,
}

impl TouchTest {
    fn draw(&mut self, t: &Touch) {
        let b = Screen::Bottom;
        let s = Screen::Top;
        let area = |x: i32, y: i32| (TAB_H + 2..204).contains(&y) && (0..320).contains(&x);
        if !self.targets {
            if t.held && area(t.x, t.y) {
                if let Some((lx, ly)) = self.last {
                    if self.lines.len() < 30000 {
                        self.lines.push((lx as i16, ly as i16, t.x as i16, t.y as i16));
                    }
                } else {
                    self.lines.push((t.x as i16, t.y as i16, t.x as i16, t.y as i16));
                }
                self.last = Some((t.x, t.y));
                self.samples += 1;
            } else {
                self.last = None;
            }
            for &(x0, y0, x1, y1) in &self.lines {
                b.line(x0 as i32, y0 as i32, x1 as i32, y1 as i32, ACCENT);
            }
            s.print(12, 12, Font::Title, TEXT, "Touch: drawing");
            for (i, line) in [
                "Draw slow lines across the whole bottom screen,",
                "and into every corner. A gap or a jump in a line",
                "is a spot the touchscreen doesn't read well.",
                "",
                "Targets measures how far off a tap lands.",
            ]
            .iter()
            .enumerate()
            {
                s.print(12, 50 + i as i32 * 16, Font::Small, DIM, line);
            }
            if t.held {
                s.print(12, 150, Font::Bold, TEXT, &format!("x {}   y {}", t.x, t.y));
            }
            s.print(12, 172, Font::Small, DIM, &format!("{} points read", self.samples));
        } else {
            let n = self.hits.len();
            if n < POINTS.len() {
                let (px, py) = POINTS[n];
                b.circle_outline(px, py, 10, ACCENT);
                b.line(px - 16, py, px + 16, py, ACCENT);
                b.line(px, py - 16, px, py + 16, ACCENT);
                if t.down && area(t.x, t.y) {
                    self.hits.push((t.x - px, t.y - py));
                }
                s.print(12, 12, Font::Title, TEXT, "Touch: targets");
                s.print(12, 50, Font::Small, DIM, "Tap the middle of each cross with the stylus,");
                s.print(12, 66, Font::Small, DIM, "as exactly as you can.");
                s.print(12, 96, Font::Bold, TEXT, &format!("Target {} of {}", n + 1, POINTS.len()));
            } else {
                // Results: each tap's miss, drawn three times bigger.
                let dist = |&(dx, dy): &(i32, i32)| sqrt((dx * dx + dy * dy) as f32);
                let avg = self.hits.iter().map(dist).sum::<f32>() / n as f32;
                let worst = self.hits.iter().map(dist).fold(0.0, f32::max);
                for (i, &(px, py)) in POINTS.iter().enumerate() {
                    let (dx, dy) = self.hits[i];
                    b.line(px - 6, py, px + 6, py, DIM);
                    b.line(px, py - 6, px, py + 6, DIM);
                    b.line(px, py, px + dx * 3, py + dy * 3, if dist(&(dx, dy)) > 6.0 { WARN } else { GOOD });
                    b.circle(px + dx * 3, py + dy * 3, 3, if dist(&(dx, dy)) > 6.0 { WARN } else { GOOD });
                }
                let good = avg <= 4.0 && worst <= 8.0;
                s.print(12, 12, Font::Title, TEXT, "Touch: results");
                s.print(12, 56, Font::Bold, if good { GOOD } else { WARN }, &format!("Off by {avg:.1} px on average, {worst:.1} px at most"));
                s.print(12, 80, Font::Small, DIM, "The lines on the bottom screen show each miss,");
                s.print(12, 96, Font::Small, DIM, "three times bigger. Misses all the same way mean");
                s.print(12, 112, Font::Small, DIM, "the touchscreen needs calibrating (System");
                s.print(12, 128, Font::Small, DIM, "Settings); a few pixels by hand is normal.");
            }
        }
        b.rect(0, 204, 320, 36, BG);
        if button(b, t, 8, 208, 96, 26, "Draw", !self.targets) {
            self.targets = false;
            self.last = None;
        }
        if button(b, t, 112, 208, 96, 26, "Targets", self.targets) {
            self.targets = true;
            self.hits.clear();
        }
        if button(b, t, 216, 208, 96, 26, if self.targets { "Again" } else { "Clear" }, false) {
            self.lines.clear();
            self.hits.clear();
            self.samples = 0;
        }
    }
}

// ---- Screens ----

const PATTERNS: [&str; 10] = ["White", "Black", "Red", "Green", "Blue", "Grey", "Grey steps", "Colour bars", "Checkerboard", "Grid"];

fn pattern(s: Screen, n: usize) {
    let w = s.width();
    match n {
        0 => s.clear(Color::WHITE),
        1 => s.clear(Color::BLACK),
        2 => s.clear(Color::RED),
        3 => s.clear(Color::GREEN),
        4 => s.clear(Color::BLUE),
        5 => s.clear(Color::rgb(128, 128, 128)),
        6 => {
            for i in 0..32 {
                let v = (i * 255 / 31) as u8;
                s.rect(i * w / 32, 0, w / 32 + 1, 240, Color::rgb(v, v, v));
            }
        }
        7 => {
            let bars = [0xFFFFFF, 0xFFFF00, 0x00FFFF, 0x00FF00, 0xFF00FF, 0xFF0000, 0x0000FF, 0x000000];
            for (i, c) in bars.iter().enumerate() {
                s.rect(i as i32 * w / 8, 0, w / 8 + 1, 240, Color(*c));
            }
        }
        8 => {
            s.clear(Color::BLACK);
            let fb = s.framebuffer();
            for x in 0..w {
                for y in 0..240 {
                    if (x + y) % 2 == 0 {
                        let i = ((x * 240 + 239 - y) * 3) as usize;
                        unsafe {
                            *fb.add(i) = 255;
                            *fb.add(i + 1) = 255;
                            *fb.add(i + 2) = 255;
                        }
                    }
                }
            }
            s.mark();
        }
        _ => {
            s.clear(Color::BLACK);
            for x in (0..w).step_by(20) {
                s.line(x, 0, x, 239, Color::WHITE);
            }
            for y in (0..240).step_by(20) {
                s.line(0, y, w - 1, y, Color::WHITE);
            }
            s.line(w - 1, 0, w - 1, 239, Color::WHITE);
            s.line(0, 239, w - 1, 239, Color::WHITE);
        }
    }
}

struct Screens {
    showing: Option<usize>,
}

impl Screens {
    /// True while a pattern fills both screens (no tab bar then).
    fn draw(&mut self, t: &Touch, down: Keys) -> bool {
        if let Some(n) = self.showing {
            pattern(Screen::Top, n);
            pattern(Screen::Bottom, n);
            if t.down || down.intersects(Keys::A | Keys::RIGHT | Keys::R) {
                self.showing = if n + 1 < PATTERNS.len() { Some(n + 1) } else { None };
            } else if down.intersects(Keys::LEFT | Keys::L) && n > 0 {
                self.showing = Some(n - 1);
            } else if down.contains(Keys::B) {
                self.showing = None;
            }
            return self.showing.is_some();
        }
        let s = Screen::Top;
        s.print(12, 12, Font::Title, TEXT, "Screens");
        for (i, line) in [
            "Fills both screens with each pattern in turn.",
            "",
            "Look for dead pixels (dots that stay black or",
            "a colour), uneven backlight, banding in Grey",
            "steps, and blurry lines in the Grid.",
            "",
            "Tap or A: next     L or Left: back     B: stop",
        ]
        .iter()
        .enumerate()
        {
            s.print(12, 50 + i as i32 * 16, Font::Small, DIM, line);
        }
        let b = Screen::Bottom;
        if button(b, t, 60, 40, 200, 34, "Start", false) {
            self.showing = Some(0);
        }
        for (i, name) in PATTERNS.iter().enumerate() {
            let (x, y) = (10 + (i as i32 % 2) * 152, 88 + (i as i32 / 2) * 28);
            if button(b, t, x, y, 148, 24, name, false) {
                self.showing = Some(i);
            }
        }
        false
    }
}

// ---- Sound ----

struct Sound {
    playing: Option<usize>,
    volume: u8,
}

const SOUNDS: [(&str, &str); 4] = [("Left", "romfs:/left.qoa"), ("Right", "romfs:/right.qoa"), ("Both", "romfs:/both.qoa"), ("Sweep", "romfs:/sweep.qoa")];

impl Sound {
    fn draw(&mut self, t: &Touch) {
        let s = Screen::Top;
        let b = Screen::Bottom;
        s.print(12, 12, Font::Title, TEXT, "Speakers");
        if !music::available() {
            s.print(12, 56, Font::Regular, WARN, "Sound only works when the app is opened");
            s.print(12, 74, Font::Regular, WARN, "from the Home Menu.");
            return;
        }
        if self.playing.is_some() && !music::is_playing() {
            self.playing = None;
        }
        // The two speakers, lit by what plays.
        let on = |side: usize| match self.playing {
            Some(2) | Some(3) => true,
            Some(p) => p == side,
            None => false,
        };
        for (side, x) in [(0usize, 70), (1, 330)] {
            s.circle(x, 110, 34, if on(side) { ACCENT } else { PANEL });
            s.circle(x, 110, 14, if on(side) { Color(0x2B7C8C) } else { EDGE });
            centered_at(s, x, 152, Font::Bold, if on(side) { TEXT } else { DIM }, if side == 0 { "Left" } else { "Right" });
        }
        if let Some(p) = self.playing {
            let (pos, len) = (music::position(), music::length().max(0.01));
            s.rect(120, 108, 160, 6, PANEL);
            s.rect(120, 108, (160.0 * (pos / len).min(1.0)) as i32, 6, ACCENT);
            if p == 3 {
                // The sweep's pitch now: 60 Hz to 12 kHz.
                let hz = 60.0 * aurora::math::pow(200.0, (pos / 8.0).min(1.0));
                centered(s, 124, Font::Small, TEXT, &format!("{hz:.0} Hz"));
            }
        }
        for (i, line) in [
            "Left and Right should come only from that side.",
            "The sweep should rise smoothly; rattles or buzzing",
            "at some pitches mean a damaged speaker. Turn the",
            "volume slider up, or try headphones.",
        ]
        .iter()
        .enumerate()
        {
            s.print(12, 176 + i as i32 * 14, Font::Small, DIM, line);
        }
        for (i, (name, path)) in SOUNDS.iter().enumerate() {
            let x = 10 + i as i32 * 76;
            if button(b, t, x, 40, 70, 40, name, self.playing == Some(i)) {
                if self.playing == Some(i) {
                    music::stop();
                    self.playing = None;
                } else if music::play_once(path).is_ok() {
                    music::set_volume(self.volume);
                    self.playing = Some(i);
                }
            }
        }
        b.print(10, 100, Font::Bold, TEXT, &format!("Volume {}%", self.volume));
        if button(b, t, 10, 122, 70, 32, "-", false) {
            self.volume = self.volume.saturating_sub(10);
            music::set_volume(self.volume);
        }
        if button(b, t, 86, 122, 70, 32, "+", false) {
            self.volume = (self.volume + 10).min(100);
            music::set_volume(self.volume);
        }
        if button(b, t, 240, 122, 70, 32, "Stop", false) {
            music::stop();
            self.playing = None;
        }
    }

    fn leave(&mut self) {
        if self.playing.take().is_some() {
            music::stop();
        }
    }
}

// ---- Camera ----

struct Cam {
    which: Option<camera::Camera>,
    error: Option<String>,
    frames: u32,
    fps: u32,
    second: u64,
    saved: Option<String>,
}

impl Cam {
    fn start(&mut self, which: camera::Camera) {
        camera::stop();
        self.which = None;
        self.error = None;
        if !camera::allowed() {
            self.error = Some("The camera is turned off in Settings.".into());
            return;
        }
        match camera::start(which) {
            Ok(()) => {
                self.which = Some(which);
                self.frames = camera::frame_number();
                self.second = system::micros();
            }
            Err(e) => self.error = Some(e.to_string()),
        }
    }

    fn draw(&mut self, t: &Touch) {
        let s = Screen::Top;
        let b = Screen::Bottom;
        if self.which.is_some() && camera::ready() && camera::draw(s, 40) {
            if system::micros() - self.second >= 1_000_000 {
                let n = camera::frame_number();
                self.fps = n.wrapping_sub(self.frames);
                self.frames = n;
                self.second = system::micros();
            }
            s.rect_blend(40, 0, 320, 16, Color::BLACK, 150);
            s.print(46, 2, Font::Small, TEXT, &format!("{} fps", self.fps));
        } else {
            s.print(12, 12, Font::Title, TEXT, "Cameras");
            let msg = self.error.as_deref().unwrap_or(if self.which.is_some() { "Starting..." } else { "Pick a camera below." });
            s.print(12, 56, Font::Regular, if self.error.is_some() { WARN } else { DIM }, msg);
        }
        let front = self.which == Some(camera::Camera::Front);
        let outer = self.which == Some(camera::Camera::Back);
        if button(b, t, 10, 40, 146, 40, "Inner (front)", front) {
            self.start(camera::Camera::Front);
        }
        if button(b, t, 164, 40, 146, 40, "Outer (back)", outer) {
            self.start(camera::Camera::Back);
        }
        b.print(10, 96, Font::Small, DIM, "The picture should be sharp, with natural");
        b.print(10, 109, Font::Small, DIM, "colours and no lines or dead spots.");
        if self.which.is_some() && button(b, t, 10, 140, 146, 32, "Save photo", false) {
            let path = format!("{}/photo-{}.bmp", system::app_dir(), system::micros() / 1000);
            self.saved = Some(match camera::save_bmp(&path) {
                Ok(()) => format!("Saved {}", &path[path.rfind('/').map_or(0, |i| i + 1)..]),
                Err(e) => e.to_string(),
            });
        }
        if self.which.is_some() && button(b, t, 164, 140, 146, 32, "Stop", false) {
            self.leave();
        }
        if let Some(m) = &self.saved {
            b.print(10, 182, Font::Small, GOOD, m);
        }
    }

    fn leave(&mut self) {
        if self.which.take().is_some() {
            camera::stop();
        }
    }
}

// ---- The app ----

fn main() {
    let new3ds = c_stick().is_some();
    let mut tab = 0usize;
    let mut buttons = Buttons::new();
    let mut sticks = Sticks { pad: Stick::new(), cstick: Stick::new() };
    let mut touch_test = TouchTest { targets: false, lines: Vec::new(), last: None, hits: Vec::new(), samples: 0 };
    let mut screens = Screens { showing: None };
    let mut sound = Sound { playing: None, volume: 80 };
    let mut cam = Cam { which: None, error: None, frames: 0, fps: 0, second: 0, saved: None };
    let mut frame = 0u32;
    let mut start_held = 0u32;
    while app_loop() {
        frame += 1;
        let (down, held, up) = (keys_down(), keys_held(), keys_up());
        let t = touch();
        buttons.update(frame, down, up);
        // Hold START to quit; a quick press is still tested.
        start_held = if held.contains(Keys::START) { start_held + 1 } else { 0 };
        if start_held > 90 {
            break;
        }
        Screen::Top.clear(BG);
        Screen::Bottom.clear(BG);
        let full = match tab {
            0 => {
                buttons.draw(held, new3ds, &t);
                false
            }
            1 => {
                sticks.draw(&t);
                false
            }
            2 => {
                touch_test.draw(&t);
                false
            }
            3 => screens.draw(&t, down),
            4 => {
                sound.draw(&t);
                false
            }
            _ => {
                cam.draw(&t);
                false
            }
        };
        if full {
            continue;
        }
        if let Some(n) = tab_bar(Screen::Bottom, tab, &t)
            && n != tab {
                sound.leave();
                cam.leave();
                tab = n;
            }
        if start_held > 0 {
            let w = (start_held * 320 / 90) as i32;
            Screen::Bottom.rect(0, TAB_H, w, 3, BAD);
            Screen::Top.rect_blend(0, 226, 400, 14, Color::BLACK, 160);
            centered(Screen::Top, 227, Font::Small, TEXT, "Keep holding START to quit");
        }
    }
    sound.leave();
    cam.leave();
}
