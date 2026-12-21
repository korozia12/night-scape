// Fast deterministic math, color, and PRNG utilities (zero external deps).

#[inline]
pub fn clamp_f32(v: f32, a: f32, b: f32) -> f32 {
    if v < a { a } else if v > b { b } else { v }
}

#[inline]
pub fn clamp_i32(v: i32, a: i32, b: i32) -> i32 {
    if v < a { a } else if v > b { b } else { v }
}

#[inline]
pub fn hash(a: i32, b: i32) -> f32 {
    let mut h = (a.wrapping_mul(374_761_393u32 as i32) as u32)
        .wrapping_add(b.wrapping_mul(668_265_263u32 as i32) as u32);
    h = (h ^ (h >> 13)).wrapping_mul(1_274_126_177);
    ((h ^ (h >> 16)) as f32) / 4_294_967_296.0
}

#[derive(Clone, Debug)]
pub struct Rng {
    state: u64,
}

impl Rng {
    pub fn new(seed: u64) -> Self {
        Self { state: if seed == 0 { 0x9E37_79B9_7F4A_7C15 } else { seed } }
    }

    pub fn reseed(&mut self, seed: u64) {
        self.state = if seed == 0 { 0xA5A5_A5A5_5A5A_5A5A } else { seed };
    }

    #[inline]
    pub fn next_u64(&mut self) -> u64 {
        let mut x = self.state;
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.state = x;
        x
    }

    #[inline]
    pub fn next_f32(&mut self) -> f32 {
        ((self.next_u64() >> 40) as u32) as f32 / (1u32 << 24) as f32
    }

    #[inline]
    pub fn range_usize(&mut self, n: usize) -> usize {
        if n == 0 { 0 } else { (self.next_u64() as usize) % n }
    }

    #[inline]
    pub fn range_i32(&mut self, n: i32) -> i32 {
        if n <= 0 { 0 } else { (self.next_u64() as usize % n as usize) as i32 }
    }
}

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct Color {
    pub r: u8,
    pub g: u8,
    pub b: u8,
    pub a: u8,
}

impl Color {
    #[inline]
    pub const fn rgb(r: u8, g: u8, b: u8) -> Self {
        Self { r, g, b, a: 255 }
    }

    #[inline]
    pub const fn rgba(r: u8, g: u8, b: u8, a: u8) -> Self {
        Self { r, g, b, a }
    }

    #[inline]
    pub const fn hex(h: u32) -> Self {
        Self {
            r: ((h >> 16) & 0xFF) as u8,
            g: ((h >> 8) & 0xFF) as u8,
            b: (h & 0xFF) as u8,
            a: 255,
        }
    }

    #[inline]
    pub const fn hex_a(h: u32, a: u8) -> Self {
        Self {
            r: ((h >> 16) & 0xFF) as u8,
            g: ((h >> 8) & 0xFF) as u8,
            b: (h & 0xFF) as u8,
            a,
        }
    }

    pub const TRANSPARENT: Color = Color::rgba(0, 0, 0, 0);
}

#[inline]
pub fn lerp_color(a: Color, b: Color, t: f32) -> Color {
    let t = clamp_f32(t, 0.0, 1.0);
    Color {
        r: (a.r as f32 + (b.r as f32 - a.r as f32) * t) as u8,
        g: (a.g as f32 + (b.g as f32 - a.g as f32) * t) as u8,
        b: (a.b as f32 + (b.b as f32 - a.b as f32) * t) as u8,
        a: (a.a as f32 + (b.a as f32 - a.a as f32) * t) as u8,
    }
}
