// Zero-dependency RGBA8888 software framebuffer, sprite blitter, and 3x5 bitmap font renderer.

use crate::math::{clamp_f32, lerp_color, Color};

#[derive(Clone)]
pub struct Sprite {
    pub w: usize,
    pub h: usize,
    pub px: Vec<Color>,
}

impl Sprite {
    pub fn new(w: usize, h: usize) -> Self {
        Self { w, h, px: vec![Color::TRANSPARENT; w * h] }
    }

    #[inline]
    pub fn rect(&mut self, x: i32, y: i32, w: i32, h: i32, c: Color) {
        let x0 = x.max(0) as usize;
        let y0 = y.max(0) as usize;
        let x1 = (x + w).min(self.w as i32).max(0) as usize;
        let y1 = (y + h).min(self.h as i32).max(0) as usize;
        for yy in y0..y1 {
            let row = yy * self.w;
            for xx in x0..x1 {
                self.px[row + xx] = c;
            }
        }
    }

    pub fn from_rows(rows: &[&str], pal: impl Fn(char) -> Option<Color>) -> Self {
        let h = rows.len();
        let w = if h > 0 { rows[0].len() } else { 0 };
        let mut s = Self::new(w, h);
        for (y, row) in rows.iter().enumerate() {
            for (x, ch) in row.chars().enumerate() {
                if let Some(c) = pal(ch) {
                    s.px[y * w + x] = c;
                }
            }
        }
        s
    }

    pub fn flip_x(&self) -> Self {
        let mut out = Self::new(self.w, self.h);
        for y in 0..self.h {
            for x in 0..self.w {
                out.px[y * self.w + (self.w - 1 - x)] = self.px[y * self.w + x];
            }
        }
        out
    }
}

pub struct Framebuffer {
    pub w: usize,
    pub h: usize,
    pub data: Vec<u8>,
}

impl Framebuffer {
    pub fn new(w: usize, h: usize) -> Self {
        Self { w, h, data: vec![0u8; w * h * 4] }
    }

    #[inline]
    pub fn clear(&mut self, c: Color) {
        for chunk in self.data.chunks_exact_mut(4) {
            chunk[0] = c.r;
            chunk[1] = c.g;
            chunk[2] = c.b;
            chunk[3] = 255;
        }
    }

    #[inline]
    pub fn blend_px(&mut self, x: i32, y: i32, c: Color) {
        if x < 0 || y < 0 || x >= self.w as i32 || y >= self.h as i32 || c.a == 0 {
            return;
        }
        let i = ((y as usize) * self.w + (x as usize)) * 4;
        if c.a == 255 {
            self.data[i] = c.r;
            self.data[i + 1] = c.g;
            self.data[i + 2] = c.b;
            self.data[i + 3] = 255;
        } else {
            let a = c.a as u32;
            let ia = 255 - a;
            self.data[i] = ((c.r as u32 * a + self.data[i] as u32 * ia) / 255) as u8;
            self.data[i + 1] = ((c.g as u32 * a + self.data[i + 1] as u32 * ia) / 255) as u8;
            self.data[i + 2] = ((c.b as u32 * a + self.data[i + 2] as u32 * ia) / 255) as u8;
            self.data[i + 3] = 255;
        }
    }

    #[inline]
    pub fn fill_rect(&mut self, x: i32, y: i32, w: i32, h: i32, c: Color) {
        if c.a == 0 || w <= 0 || h <= 0 {
            return;
        }
        let x0 = x.max(0) as usize;
        let y0 = y.max(0) as usize;
        let x1 = (x + w).min(self.w as i32).max(0) as usize;
        let y1 = (y + h).min(self.h as i32).max(0) as usize;
        if x0 >= x1 || y0 >= y1 {
            return;
        }
        if c.a == 255 {
            for yy in y0..y1 {
                let mut i = (yy * self.w + x0) * 4;
                for _ in x0..x1 {
                    self.data[i] = c.r;
                    self.data[i + 1] = c.g;
                    self.data[i + 2] = c.b;
                    self.data[i + 3] = 255;
                    i += 4;
                }
            }
        } else {
            let a = c.a as u32;
            let ia = 255 - a;
            let cr = c.r as u32 * a;
            let cg = c.g as u32 * a;
            let cb = c.b as u32 * a;
            for yy in y0..y1 {
                let mut i = (yy * self.w + x0) * 4;
                for _ in x0..x1 {
                    self.data[i] = ((cr + self.data[i] as u32 * ia) / 255) as u8;
                    self.data[i + 1] = ((cg + self.data[i + 1] as u32 * ia) / 255) as u8;
                    self.data[i + 2] = ((cb + self.data[i + 2] as u32 * ia) / 255) as u8;
                    self.data[i + 3] = 255;
                    i += 4;
                }
            }
        }
    }

    pub fn fill_rect_alpha(&mut self, x: i32, y: i32, w: i32, h: i32, c: Color, alpha_mul: f32) {
        let a = (c.a as f32 * clamp_f32(alpha_mul, 0.0, 1.0)) as u8;
        self.fill_rect(x, y, w, h, Color::rgba(c.r, c.g, c.b, a));
    }

    pub fn stroke_rect(&mut self, x: i32, y: i32, w: i32, h: i32, thick: i32, c: Color) {
        self.fill_rect(x, y, w, thick, c);
        self.fill_rect(x, y + h - thick, w, thick, c);
        self.fill_rect(x, y, thick, h, c);
        self.fill_rect(x + w - thick, y, thick, h, c);
    }

    pub fn vgrad3(&mut self, x: i32, y: i32, w: i32, h: i32, c0: Color, c1: Color, stop1: f32, c2: Color) {
        if h <= 0 {
            return;
        }
        let hf = h as f32;
        for dy in 0..h {
            let t = dy as f32 / hf;
            let col = if t < stop1 {
                lerp_color(c0, c1, if stop1 > 0.0 { t / stop1 } else { 0.0 })
            } else {
                lerp_color(c1, c2, if stop1 < 1.0 { (t - stop1) / (1.0 - stop1) } else { 1.0 })
            };
            self.fill_rect(x, y + dy, w, 1, col);
        }
    }

    pub fn vgrad2(&mut self, x: i32, y: i32, w: i32, h: i32, c0: Color, c1: Color) {
        self.vgrad3(x, y, w, h, c0, c1, 1.0, c1);
    }

    pub fn draw_line(&mut self, mut x0: i32, mut y0: i32, x1: i32, y1: i32, c: Color, thick: i32) {
        let dx = (x1 - x0).abs();
        let sx = if x0 < x1 { 1 } else { -1 };
        let dy = -(y1 - y0).abs();
        let sy = if y0 < y1 { 1 } else { -1 };
        let mut err = dx + dy;
        loop {
            if thick <= 1 {
                self.blend_px(x0, y0, c);
            } else {
                self.fill_rect(x0, y0, thick, thick, c);
            }
            if x0 == x1 && y0 == y1 {
                break;
            }
            let e2 = 2 * err;
            if e2 >= dy { err += dy; x0 += sx; }
            if e2 <= dx { err += dx; y0 += sy; }
        }
    }

    pub fn blit(&mut self, spr: &Sprite, dx: i32, dy: i32) {
        self.blit_scaled(spr, dx, dy, 1);
    }

    pub fn blit_flip(&mut self, spr: &Sprite, dx: i32, dy: i32) {
        for sy in 0..spr.h {
            let py = dy + sy as i32;
            if py < 0 || py >= self.h as i32 { continue; }
            let row = sy * spr.w;
            for sx in 0..spr.w {
                let c = spr.px[row + (spr.w - 1 - sx)];
                if c.a > 0 {
                    self.blend_px(dx + sx as i32, py, c);
                }
            }
        }
    }

    pub fn blit_scaled(&mut self, spr: &Sprite, dx: i32, dy: i32, scale: i32) {
        if scale <= 1 {
            for sy in 0..spr.h {
                let py = dy + sy as i32;
                if py < 0 || py >= self.h as i32 { continue; }
                let row = sy * spr.w;
                for sx in 0..spr.w {
                    let c = spr.px[row + sx];
                    if c.a > 0 {
                        self.blend_px(dx + sx as i32, py, c);
                    }
                }
            }
        } else {
            for sy in 0..spr.h {
                let row = sy * spr.w;
                for sx in 0..spr.w {
                    let c = spr.px[row + sx];
                    if c.a > 0 {
                        self.fill_rect(dx + sx as i32 * scale, dy + sy as i32 * scale, scale, scale, c);
                    }
                }
            }
        }
    }

    pub fn text(&mut self, s: &str, x: i32, y: i32, scale: i32, col: Color, align: i8, shadow: Option<Color>) -> i32 {
        let len = s.chars().count() as i32;
        let w = (len * 4 * scale - scale).max(0);
        let mut ox = x;
        if align == 0 { ox -= w / 2; }
        else if align > 0 { ox -= w; }

        if let Some(sh) = shadow {
            self.draw_text_raw(s, ox + scale.max(1), y + scale.max(1), scale, sh);
        }
        self.draw_text_raw(s, ox, y, scale, col);
        w
    }

    fn draw_text_raw(&mut self, s: &str, ox: i32, oy: i32, scale: i32, col: Color) {
        for (i, ch) in s.chars().enumerate() {
            let up = ch.to_ascii_uppercase();
            if let Some(bits) = glyph(up) {
                let gx = ox + (i as i32) * 4 * scale;
                for p in 0..15 {
                    if (bits >> (14 - p)) & 1 == 1 {
                        self.fill_rect(gx + (p % 3) * scale, oy + (p / 3) * scale, scale, scale, col);
                    }
                }
            }
        }
    }
}

pub fn glyph(ch: char) -> Option<u16> {
    Some(match ch {
        '0' => 0b111_101_101_101_111,
        '1' => 0b010_110_010_010_111,
        '2' => 0b111_001_111_100_111,
        '3' => 0b111_001_011_001_111,
        '4' => 0b101_101_111_001_001,
        '5' => 0b111_100_111_001_111,
        '6' => 0b111_100_111_101_111,
        '7' => 0b111_001_010_010_010,
        '8' => 0b111_101_111_101_111,
        '9' => 0b111_101_111_001_111,
        'A' => 0b010_101_111_101_101,
        'B' => 0b110_101_110_101_110,
        'C' => 0b011_100_100_100_011,
        'D' => 0b110_101_101_101_110,
        'E' => 0b111_100_110_100_111,
        'F' => 0b111_100_110_100_100,
        'G' => 0b011_100_101_101_011,
        'H' => 0b101_101_111_101_101,
        'I' => 0b111_010_010_010_111,
        'J' => 0b001_001_001_101_010,
        'K' => 0b101_101_110_101_101,
        'L' => 0b100_100_100_100_111,
        'M' => 0b101_111_111_101_101,
        'N' => 0b110_101_101_101_101,
        'O' => 0b010_101_101_101_010,
        'P' => 0b110_101_110_100_100,
        'Q' => 0b010_101_101_110_011,
        'R' => 0b110_101_110_101_101,
        'S' => 0b011_100_010_001_110,
        'T' => 0b111_010_010_010_010,
        'U' => 0b101_101_101_101_111,
        'V' => 0b101_101_101_101_010,
        'W' => 0b101_101_111_111_101,
        'X' => 0b101_101_010_101_101,
        'Y' => 0b101_101_010_010_010,
        'Z' => 0b111_001_010_100_111,
        ':' => 0b000_010_000_010_000,
        '-' => 0b000_000_111_000_000,
        '!' => 0b010_010_010_000_010,
        '.' => 0b000_000_000_000_010,
        '+' => 0b000_010_111_010_000,
        '/' => 0b001_001_010_100_100,
        '?' => 0b111_001_010_000_010,
        '\'' => 0b010_010_000_000_000,
        ',' => 0b000_000_000_010_100,
        '(' => 0b010_100_100_100_010,
        ')' => 0b010_001_001_001_010,
        '>' => 0b100_010_001_010_100,
        '<' => 0b001_010_100_010_001,
        '=' => 0b000_111_000_111_000,
        '%' => 0b101_001_010_100_101,
        '*' => 0b000_101_010_101_000,
        _ => return None,
    })
}

pub fn wrap_text(s: &str, max_chars: usize) -> Vec<String> {
    let mut lines = Vec::new();
    let mut cur = String::new();
    for w in s.split_whitespace() {
        let wu = w.to_ascii_uppercase();
        if cur.is_empty() {
            cur = wu;
        } else if cur.len() + 1 + wu.len() <= max_chars {
            cur.push(' ');
            cur.push_str(&wu);
        } else {
            lines.push(cur);
            cur = wu;
        }
    }
    if !cur.is_empty() {
        lines.push(cur);
    }
    lines
}
