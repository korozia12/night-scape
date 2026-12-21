// Procedural pixel-art baker matching Night Scape's Vice City sunset palette.

use crate::data::*;
use crate::fb::Sprite;
use crate::math::{hash, Color};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CharStyle {
    pub skin: usize,
    pub style: usize,
    pub hair: usize,
    pub shirt: usize,
    pub trim: usize,
    pub pants: usize,
    pub shoes: usize,
}

impl Default for CharStyle {
    fn default() -> Self {
        Self { skin: 0, style: 0, hair: 0, shirt: 0, trim: 0, pants: 0, shoes: 0 }
    }
}

impl CharStyle {
    pub fn sanitize(mut self) -> Self {
        self.skin %= CHAR_SKIN.len();
        self.style %= CHAR_STYLES.len();
        self.hair %= CHAR_HAIR.len();
        self.shirt %= CHAR_SHIRT.len();
        self.trim %= CHAR_TRIM.len();
        self.pants %= CHAR_PANTS.len();
        self.shoes %= CHAR_SHOES.len();
        self
    }

    pub fn field(&self, idx: usize) -> usize {
        match idx {
            0 => self.skin,
            1 => self.style,
            2 => self.hair,
            3 => self.shirt,
            4 => self.trim,
            5 => self.pants,
            _ => self.shoes,
        }
    }

    pub fn step(&mut self, idx: usize, dir: i32) {
        let len = match idx {
            0 => CHAR_SKIN.len(),
            1 => CHAR_STYLES.len(),
            2 => CHAR_HAIR.len(),
            3 => CHAR_SHIRT.len(),
            4 => CHAR_TRIM.len(),
            5 => CHAR_PANTS.len(),
            _ => CHAR_SHOES.len(),
        } as i32;
        let cur = self.field(idx) as i32;
        let next = ((cur + dir) % len + len) % len;
        match idx {
            0 => self.skin = next as usize,
            1 => self.style = next as usize,
            2 => self.hair = next as usize,
            3 => self.shirt = next as usize,
            4 => self.trim = next as usize,
            5 => self.pants = next as usize,
            _ => self.shoes = next as usize,
        }
    }
}

pub struct Assets {
    pub grass: [Sprite; 4],
    pub path: Sprite,
    pub sand: [Sprite; 2],
    pub quarry: [Sprite; 2],
    pub forest: [Sprite; 2],
    pub water: [Sprite; 2],
    pub soil: Sprite,
    pub soil_w: Sprite,
    pub canopy: [Sprite; 2],
    pub house: Sprite,
    pub shop: Sprite,
    pub bin: Sprite,
    pub dock: Sprite,
    pub sign: Sprite,
    pub lily: Sprite,
    pub lotus: Sprite,
    pub scarlett: [[Sprite; 3]; 4],
    pub scarlett_portrait: Sprite,
    pub icons: Vec<Sprite>,
}

const HAIR_DOWN: [[&str; 7]; 4] = [
    ["....hhhh....", "...hhhhhh...", "..hhhhhhhh..", "..hssssssh..", "..ssessess..", "..ssssssss..", "...ssssss..."],
    ["..h.h..h.h..", ".hhhhhhhhh..", "..hhhhhhhh..", "..hssssssh..", "..ssessess..", "..ssssssss..", "...ssssss..."],
    ["...hhhhhh...", "..hhhhhhhh..", ".hhhhhhhhhh.", ".hhsssssshh.", ".hhssessshh.", ".hhsssssshh.", "..hssssssh.."],
    ["...TTTTTT...", "..TTTTTTTT..", ".TTTTTTTTTT.", "..hssssssh..", "..ssessess..", "..ssssssss..", "...ssssss..."],
];
const HAIR_UP: [[&str; 7]; 4] = [
    ["....hhhh....", "...hhhhhh...", "..hhhhhhhh..", "..hhhhhhhh..", "..hhhhhhhh..", "..shhhhhhs..", "...ssssss..."],
    ["..h.h..h.h..", ".hhhhhhhhh..", "..hhhhhhhh..", "..hhhhhhhh..", "..hhhhhhhh..", "..shhhhhhs..", "...ssssss..."],
    ["...hhhhhh...", "..hhhhhhhh..", ".hhhhhhhhhh.", ".hhhhhhhhhh.", ".hhhhhhhhhh.", ".hhhhhhhhhh.", "..hhhhhhhh.."],
    ["...TTTTTT...", "..TTTTTTTT..", ".TTTTTTTTTT.", "..hhhhhhhh..", "..hhhhhhhh..", "..shhhhhhs..", "...ssssss..."],
];
const HAIR_SIDE: [[&str; 7]; 4] = [
    ["....hhhh....", "...hhhhhh...", "..hhhhhhhh..", "..hhhhssss..", "..hhhssess..", "..hhssssss..", "...hsssss..."],
    ["..h.h..h....", ".hhhhhhhh...", "..hhhhhhhh..", "..hhhhssss..", "..hhhssess..", "..hhssssss..", "...hsssss..."],
    ["...hhhhhh...", "..hhhhhhhh..", ".hhhhhhhhh..", ".hhhhhssss..", ".hhhhssess..", ".hhhssssss..", ".hhhsssss..."],
    ["...TTTTTT...", "..TTTTTTTT..", ".TTTTTTTTTT.", "..hhhhssss..", "..hhhssess..", "..hhssssss..", "...hsssss..."],
];
const BODY: [&str; 6] = ["..tttttttt..", ".tttttttttt.", ".sTttttttTs.", ".spppppppps.", "..pppppppp..", "..ppp..ppp.."];
const SIDE_BODY: [&str; 6] = ["...tttttt...", "...tttttt...", "...tTttss...", "...pppppp...", "...pppppp...", "...pp..pp..."];
const FB_LEGS: [[&str; 3]; 3] = [
    ["..ppp..ppp..", "..bbb..bbb..", "..bbb..bbb.."],
    ["..ppp...pp..", "..bbb...bb..", "........bb.."],
    ["..pp...ppp..", "..bb...bbb..", "..bb........"],
];
const SIDE_LEGS: [[&str; 3]; 3] = [
    ["...pp..pp...", "...bb..bb...", "...bb..bbb.."],
    ["..pp....pp..", "..bb....bb..", ".bb......bb."],
    ["....pppp....", "....bbbb....", "....bbbbb..."],
];

pub fn build_player_sprites(c: CharStyle) -> [[Sprite; 3]; 4] {
    let c = c.sanitize();
    let pal = |ch: char| -> Option<Color> {
        Some(match ch {
            'h' => CHAR_HAIR[c.hair],
            's' => CHAR_SKIN[c.skin],
            'e' => Color::hex(0x190c26),
            't' => CHAR_SHIRT[c.shirt],
            'T' => CHAR_TRIM[c.trim],
            'p' => CHAR_PANTS[c.pants],
            'b' => CHAR_SHOES[c.shoes],
            _ => return None,
        })
    };
    let st = c.style;
    let build = |head: &[&str; 7], body: &[&str; 6], legs: &[&str; 3]| -> Sprite {
        let mut rows: Vec<&str> = Vec::with_capacity(16);
        rows.extend_from_slice(head);
        rows.extend_from_slice(body);
        rows.extend_from_slice(legs);
        Sprite::from_rows(&rows, pal)
    };
    let down = [build(&HAIR_DOWN[st], &BODY, &FB_LEGS[0]), build(&HAIR_DOWN[st], &BODY, &FB_LEGS[1]), build(&HAIR_DOWN[st], &BODY, &FB_LEGS[2])];
    let up = [build(&HAIR_UP[st], &BODY, &FB_LEGS[0]), build(&HAIR_UP[st], &BODY, &FB_LEGS[1]), build(&HAIR_UP[st], &BODY, &FB_LEGS[2])];
    let right = [build(&HAIR_SIDE[st], &SIDE_BODY, &SIDE_LEGS[0]), build(&HAIR_SIDE[st], &SIDE_BODY, &SIDE_LEGS[1]), build(&HAIR_SIDE[st], &SIDE_BODY, &SIDE_LEGS[2])];
    let left = [right[0].flip_x(), right[1].flip_x(), right[2].flip_x()];
    [down, up, left, right]
}

fn build_scarlett_sprites() -> [[Sprite; 3]; 4] {
    let h_down = ["...hHHHHh...", "..hHHHHHHh..", ".hHHHHHHHHh.", ".hhsssssshh.", ".hhsesseshh.", ".dhsssssshd.", ".ddssssssdd."];
    let h_up = ["...hHHHHh...", "..hHHHHHHh..", ".hHHHHHHHHh.", ".hHHHHHHHHh.", ".hHHHHHHHHh.", ".dhHHHHHHhd.", ".ddhhhhhhdd."];
    let h_side = ["...hHHHHh...", "..hHHHHHHh..", ".hHHHHHHHh..", ".hhHHHssss..", ".dhhHssess..", ".ddhssssss..", ".ddhsssss..."];
    let s_body = ["..ttTwwTtt..", ".tttTwwTttt.", ".sTttttttTs.", ".spppppppps.", "..pppppppp..", "..ppp..ppp.."];
    let s_side = ["...ttTwt....", "...ttTwt....", "...tTttss...", "...pppppp...", "...pppppp...", "...pp..pp..."];
    let pal = |ch: char| -> Option<Color> {
        Some(match ch {
            'h' => Color::hex(0xc91c4e),
            'H' => Color::hex(0xff3b6b),
            'd' => Color::hex(0x7d1035),
            's' => Color::hex(0xffd0ba),
            'e' => Color::hex(0x190c26),
            't' => Color::hex(0xd92659),
            'T' => Color::hex(0x00e5ff),
            'w' => Color::hex(0xfff0e6),
            'p' => Color::hex(0x26174a),
            'b' => Color::hex(0xff8e72),
            _ => return None,
        })
    };
    let build = |head: &[&str; 7], body: &[&str; 6], legs: &[&str; 3]| -> Sprite {
        let mut rows: Vec<&str> = Vec::with_capacity(16);
        rows.extend_from_slice(head);
        rows.extend_from_slice(body);
        rows.extend_from_slice(legs);
        Sprite::from_rows(&rows, pal)
    };
    let down = [build(&h_down, &s_body, &FB_LEGS[0]), build(&h_down, &s_body, &FB_LEGS[1]), build(&h_down, &s_body, &FB_LEGS[2])];
    let up = [build(&h_up, &s_body, &FB_LEGS[0]), build(&h_up, &s_body, &FB_LEGS[1]), build(&h_up, &s_body, &FB_LEGS[2])];
    let right = [build(&h_side, &s_side, &SIDE_LEGS[0]), build(&h_side, &s_side, &SIDE_LEGS[1]), build(&h_side, &s_side, &SIDE_LEGS[2])];
    let left = [right[0].flip_x(), right[1].flip_x(), right[2].flip_x()];
    [down, up, left, right]
}

fn build_scarlett_portrait() -> Sprite {
    let mut s = Sprite::new(24, 24);
    s.rect(0, 0, 24, 9, Color::hex(0x2a124a));
    s.rect(0, 9, 24, 8, Color::hex(0x6b2069));
    s.rect(0, 17, 24, 7, Color::hex(0xff6e7f));
    s.rect(2, 3, 2, 1, Color::hex(0xffd180));
    s.rect(19, 5, 2, 1, Color::hex(0x00e5ff));
    // flowing crimson back hair
    s.rect(4, 3, 16, 17, Color::hex(0x7d1035));
    s.rect(5, 2, 14, 16, Color::hex(0xc91c4e));
    s.rect(6, 1, 12, 5, Color::hex(0xff3b6b));
    s.rect(8, 2, 8, 2, Color::hex(0xff7a9c));
    // neck & Vice jacket
    s.rect(10, 15, 4, 3, Color::hex(0xe8ae96));
    s.rect(4, 18, 16, 6, Color::hex(0xd92659));
    s.rect(5, 17, 14, 2, Color::hex(0xd92659));
    s.rect(9, 17, 6, 7, Color::hex(0xfff0e6));
    s.rect(8, 17, 1, 7, Color::hex(0x00e5ff));
    s.rect(15, 17, 1, 7, Color::hex(0x00e5ff));
    s.rect(5, 19, 2, 4, Color::hex(0xa61743));
    s.rect(17, 19, 2, 4, Color::hex(0xa61743));
    // face
    s.rect(7, 6, 10, 9, Color::hex(0xffd0ba));
    s.rect(8, 14, 8, 2, Color::hex(0xffd0ba));
    s.rect(7, 11, 1, 2, Color::hex(0xff9eb0));
    s.rect(16, 11, 1, 2, Color::hex(0xff9eb0));
    // bangs & side locks
    s.rect(6, 4, 12, 3, Color::hex(0xff3b6b));
    s.rect(7, 5, 3, 2, Color::hex(0xff7a9c));
    s.rect(14, 5, 3, 2, Color::hex(0xc91c4e));
    s.rect(5, 6, 2, 13, Color::hex(0xc91c4e));
    s.rect(17, 6, 2, 13, Color::hex(0xc91c4e));
    s.rect(6, 6, 1, 9, Color::hex(0xff3b6b));
    s.rect(17, 7, 1, 8, Color::hex(0xff3b6b));
    // eyes & smile
    s.rect(8, 9, 2, 2, Color::hex(0x190c26));
    s.rect(14, 9, 2, 2, Color::hex(0x190c26));
    s.rect(8, 9, 1, 1, Color::hex(0x7cf7ff));
    s.rect(14, 9, 1, 1, Color::hex(0x7cf7ff));
    s.rect(10, 13, 4, 1, Color::hex(0xc9347e));
    s.rect(9, 12, 1, 1, Color::hex(0xe89886));
    s.rect(14, 12, 1, 1, Color::hex(0xe89886));
    s
}

pub fn item_icon_index(id: ItemId) -> usize {
    id as usize
}

fn draw_handle(s: &mut Sprite) {
    for i in 0..8 {
        s.rect(2 + i, 10 - i, 1, 1, Color::hex(0x8a5a2b));
        s.rect(2 + i, 11 - i, 1, 1, Color::hex(0x5e3a1a));
    }
}

fn make_fish_icon(col: Color, fin: Color) -> Sprite {
    let mut s = Sprite::new(12, 12);
    s.rect(2, 4, 6, 4, col);
    s.rect(3, 3, 4, 6, col);
    s.rect(8, 5, 2, 2, col);
    s.rect(9, 3, 2, 2, fin);
    s.rect(9, 7, 2, 2, fin);
    s.rect(4, 2, 3, 1, fin);
    s.rect(5, 9, 2, 1, fin);
    s.rect(3, 4, 2, 1, Color::hex(0xffffff));
    s.rect(3, 5, 1, 1, Color::hex(0x1f1f24));
    s.rect(1, 5, 1, 2, col);
    s
}

fn make_seed_icon(col: Color, dark: Color) -> Sprite {
    let mut s = Sprite::new(12, 12);
    s.rect(2, 1, 8, 10, Color::hex(0xe9d8a6));
    s.rect(2, 1, 8, 2, dark);
    s.rect(4, 5, 4, 4, col);
    s.rect(5, 4, 2, 1, Color::hex(0x5fb34a));
    s.rect(2, 10, 8, 1, Color::hex(0xb9a477));
    s.rect(9, 1, 1, 10, Color::hex(0xcdb985));
    s
}

fn build_icons() -> Vec<Sprite> {
    let met = Color::hex(0xa3acb6);
    let metd = Color::hex(0x5f6770);
    let metl = Color::hex(0xe2e7eb);

    let mut hoe = Sprite::new(12, 12);
    draw_handle(&mut hoe);
    hoe.rect(7, 1, 4, 2, met); hoe.rect(9, 3, 2, 3, met); hoe.rect(9, 6, 2, 1, metd); hoe.rect(7, 1, 4, 1, metl);

    let mut can = Sprite::new(12, 12);
    can.rect(2, 4, 7, 6, Color::hex(0x5b8fc4)); can.rect(3, 5, 2, 2, Color::hex(0x9cc6ec));
    can.rect(4, 1, 4, 1, Color::hex(0x3d6690)); can.rect(3, 2, 1, 2, Color::hex(0x3d6690)); can.rect(8, 2, 1, 2, Color::hex(0x3d6690));
    can.rect(9, 5, 1, 2, Color::hex(0x5b8fc4)); can.rect(10, 4, 1, 1, Color::hex(0x5b8fc4)); can.rect(11, 3, 1, 1, Color::hex(0x5b8fc4));
    can.rect(2, 10, 7, 1, Color::hex(0x3d6690));

    let mut axe = Sprite::new(12, 12);
    draw_handle(&mut axe);
    axe.rect(6, 1, 4, 4, met); axe.rect(5, 2, 1, 3, metl); axe.rect(9, 1, 1, 4, metd);

    let mut pick = Sprite::new(12, 12);
    draw_handle(&mut pick);
    pick.rect(4, 2, 2, 1, met); pick.rect(6, 1, 4, 1, metl); pick.rect(10, 2, 1, 2, met);
    pick.rect(3, 3, 1, 1, metd); pick.rect(11, 4, 1, 1, metd);

    let mut scythe = Sprite::new(12, 12);
    draw_handle(&mut scythe);
    scythe.rect(3, 1, 7, 1, metl); scythe.rect(1, 2, 4, 1, met); scythe.rect(0, 3, 2, 1, metd); scythe.rect(9, 1, 2, 2, metd);

    let mut rod = Sprite::new(12, 12);
    for i in 0..8 {
        rod.rect(1 + i, 10 - i, 1, 1, Color::hex(0x8a5a2b));
        if i < 3 { rod.rect(1 + i, 11 - i, 1, 1, Color::hex(0x5e3a1a)); }
    }
    rod.rect(9, 2, 2, 1, Color::hex(0xc29c62)); rod.rect(10, 3, 1, 5, Color::hex(0xdceaf5));
    rod.rect(9, 8, 2, 2, Color::hex(0xe04f3f)); rod.rect(9, 8, 1, 1, Color::hex(0xffffff));

    let mut wood = Sprite::new(12, 12);
    wood.rect(1, 4, 10, 5, Color::hex(0x8a5a2b)); wood.rect(1, 4, 10, 1, Color::hex(0xb07a40));
    wood.rect(9, 4, 2, 5, Color::hex(0xd9a866)); wood.rect(10, 6, 1, 1, Color::hex(0x8a5a2b)); wood.rect(1, 8, 10, 1, Color::hex(0x5e3a1a));

    let mut stone = Sprite::new(12, 12);
    stone.rect(2, 5, 8, 5, Color::hex(0x8d8d94)); stone.rect(3, 4, 5, 1, Color::hex(0x8d8d94));
    stone.rect(3, 5, 3, 2, Color::hex(0xb9b9c0)); stone.rect(2, 9, 8, 1, Color::hex(0x5d5d66));

    let mut fiber = Sprite::new(12, 12);
    fiber.rect(3, 2, 1, 8, Color::hex(0x5fa83f)); fiber.rect(5, 1, 1, 9, Color::hex(0x7cc44f));
    fiber.rect(7, 3, 1, 7, Color::hex(0x5fa83f)); fiber.rect(9, 2, 1, 8, Color::hex(0x7cc44f));
    fiber.rect(2, 8, 9, 2, Color::hex(0xc9a94f));

    let mut shell = Sprite::new(12, 12);
    shell.rect(2, 6, 8, 4, Color::hex(0xff7eb6)); shell.rect(3, 4, 6, 3, Color::hex(0xff9ecb));
    shell.rect(4, 3, 4, 2, Color::hex(0xffd180)); shell.rect(3, 6, 1, 4, Color::hex(0xd9367d));
    shell.rect(6, 5, 1, 5, Color::hex(0xd9367d)); shell.rect(8, 6, 1, 4, Color::hex(0xd9367d));
    shell.rect(4, 10, 4, 1, Color::hex(0xffd180));

    let mut shroom = Sprite::new(12, 12);
    shroom.rect(4, 6, 4, 5, Color::hex(0xffe6dc)); shroom.rect(5, 6, 1, 5, Color::hex(0xc99ab5));
    shroom.rect(2, 3, 8, 4, Color::hex(0xff3e9d)); shroom.rect(3, 2, 6, 1, Color::hex(0xff7eb6));
    shroom.rect(3, 4, 2, 1, Color::hex(0x00e5ff)); shroom.rect(7, 3, 2, 1, Color::hex(0x00e5ff));
    shroom.rect(6, 5, 1, 1, Color::hex(0xffd180));

    let mut crystal = Sprite::new(12, 12);
    crystal.rect(5, 1, 2, 3, Color::hex(0x7cf7ff)); crystal.rect(4, 3, 4, 6, Color::hex(0x00e5ff));
    crystal.rect(3, 5, 2, 4, Color::hex(0xff3e9d)); crystal.rect(7, 4, 2, 5, Color::hex(0xb84aff));
    crystal.rect(5, 4, 1, 4, Color::hex(0xffffff)); crystal.rect(4, 9, 4, 2, Color::hex(0x2d1545));

    let mut salad = Sprite::new(12, 12);
    salad.rect(2, 4, 8, 3, Color::hex(0x5fb34a)); salad.rect(3, 3, 3, 2, Color::hex(0x7cd45f));
    salad.rect(6, 4, 2, 2, Color::hex(0xe04f3f)); salad.rect(1, 7, 10, 3, Color::hex(0xefe9d8));
    salad.rect(2, 10, 8, 1, Color::hex(0xb9b19a));

    let mut parsnip = Sprite::new(12, 12);
    parsnip.rect(4, 1, 1, 3, Color::hex(0x5fb34a)); parsnip.rect(6, 0, 1, 4, Color::hex(0x4f9d3f)); parsnip.rect(8, 1, 1, 3, Color::hex(0x5fb34a));
    parsnip.rect(4, 4, 5, 2, CropId::Parsnip.col()); parsnip.rect(5, 6, 3, 2, CropId::Parsnip.col());
    parsnip.rect(5, 8, 2, 2, CropId::Parsnip.col()); parsnip.rect(6, 10, 1, 1, CropId::Parsnip.col());
    parsnip.rect(7, 5, 1, 3, CropId::Parsnip.dark());

    let mut potato = Sprite::new(12, 12);
    potato.rect(2, 4, 8, 6, CropId::Potato.col()); potato.rect(3, 3, 6, 1, CropId::Potato.col());
    potato.rect(3, 10, 6, 1, CropId::Potato.dark()); potato.rect(4, 6, 1, 1, CropId::Potato.dark());
    potato.rect(7, 7, 1, 1, CropId::Potato.dark()); potato.rect(3, 4, 2, 1, Color::hex(0xe0b57a));

    let mut cauliflower = Sprite::new(12, 12);
    cauliflower.rect(1, 6, 10, 4, Color::hex(0x5fa83f)); cauliflower.rect(2, 2, 8, 5, CropId::Cauliflower.col());
    cauliflower.rect(3, 1, 6, 1, CropId::Cauliflower.col()); cauliflower.rect(4, 3, 1, 1, CropId::Cauliflower.dark());
    cauliflower.rect(7, 4, 1, 1, CropId::Cauliflower.dark()); cauliflower.rect(5, 5, 1, 1, CropId::Cauliflower.dark());

    let mut blueberry = Sprite::new(12, 12);
    let bc = CropId::Blueberry.col();
    blueberry.rect(5, 1, 2, 1, Color::hex(0x5fb34a)); blueberry.rect(4, 2, 4, 4, bc);
    blueberry.rect(2, 5, 4, 4, bc); blueberry.rect(6, 6, 4, 4, bc);
    blueberry.rect(5, 3, 1, 1, Color::hex(0x9fb4ff)); blueberry.rect(3, 6, 1, 1, Color::hex(0x9fb4ff)); blueberry.rect(7, 7, 1, 1, Color::hex(0x9fb4ff));

    let mut upgrade = Sprite::new(12, 12);
    upgrade.rect(2, 4, 7, 6, Color::hex(0xd08a3a)); upgrade.rect(3, 5, 2, 2, Color::hex(0xf2c48a));
    upgrade.rect(4, 1, 4, 1, Color::hex(0x8f5520)); upgrade.rect(3, 2, 1, 2, Color::hex(0x8f5520)); upgrade.rect(8, 2, 1, 2, Color::hex(0x8f5520));
    upgrade.rect(9, 5, 1, 2, Color::hex(0xd08a3a)); upgrade.rect(10, 4, 1, 1, Color::hex(0xd08a3a)); upgrade.rect(11, 3, 1, 1, Color::hex(0xd08a3a));
    upgrade.rect(2, 10, 7, 1, Color::hex(0x8f5520));

    // Order must match ItemId enum discriminant order!
    vec![
        hoe, can, axe, pick, scythe, rod,
        wood, stone, fiber,
        shell, shroom, crystal, salad,
        parsnip, potato, cauliflower, blueberry,
        make_seed_icon(CropId::Parsnip.col(), CropId::Parsnip.dark()),
        make_seed_icon(CropId::Potato.col(), CropId::Potato.dark()),
        make_seed_icon(CropId::Cauliflower.col(), CropId::Cauliflower.dark()),
        make_seed_icon(CropId::Blueberry.col(), CropId::Blueberry.dark()),
        make_fish_icon(FishId::Carp.col(), FishId::Carp.fin()),
        make_fish_icon(FishId::Sunfish.col(), FishId::Sunfish.fin()),
        make_fish_icon(FishId::Perch.col(), FishId::Perch.fin()),
        make_fish_icon(FishId::Trout.col(), FishId::Trout.fin()),
        make_fish_icon(FishId::Bass.col(), FishId::Bass.fin()),
        upgrade,
    ]
}

fn build_grass(v: i32) -> Sprite {
    let mut s = Sprite::new(16, 16);
    s.rect(0, 0, 16, 16, Color::hex(0x23786a));
    for i in 0..10 {
        let x = (hash(v, i) * 15.0) as i32;
        let y = (hash(i, v + 9) * 14.0) as i32;
        s.rect(x, y, 1, 2, Color::hex(0x1a5c54));
        s.rect(x + 1, y + 1, 1, 1, Color::hex(0x1a5c54));
    }
    for i in 0..7 {
        let x = (hash(v + 3, i) * 15.0) as i32;
        let y = (hash(i + 7, v) * 15.0) as i32;
        s.rect(x, y, 1, 1, if i % 3 == 0 { Color::hex(0x4ac9a3) } else { Color::hex(0x2f9982) });
    }
    if v == 2 {
        s.rect(10, 4, 2, 1, Color::hex(0x36ad8f));
        s.rect(11, 3, 1, 1, Color::hex(0x6ce6be));
        s.rect(3, 11, 2, 1, Color::hex(0x164d47));
    }
    if v == 3 {
        s.rect(4, 5, 1, 1, Color::hex(0xffd180));
        s.rect(3, 5, 1, 1, Color::hex(0xff5ea2)); s.rect(5, 5, 1, 1, Color::hex(0xff5ea2));
        s.rect(4, 4, 1, 1, Color::hex(0xff9ecb)); s.rect(4, 6, 1, 1, Color::hex(0xd9367d));
        s.rect(11, 10, 1, 1, Color::hex(0xff6e7f)); s.rect(10, 10, 1, 1, Color::hex(0xffd180));
        s.rect(12, 10, 1, 1, Color::hex(0xfff0c2)); s.rect(11, 9, 1, 1, Color::hex(0xffd180));
        s.rect(11, 11, 1, 1, Color::hex(0xd94c62));
    }
    s
}

fn build_canopy(v: i32) -> Sprite {
    let mut s = Sprite::new(28, 28);
    let blobs = [(14i32, 15i32, 12i32), (8, 12, 7), (20, 11, 7), (14, 7, 7)];
    for y in 0..28i32 {
        for x in 0..28i32 {
            let mut inside = false;
            for &(bx, by, r) in &blobs {
                if (x - bx) * (x - bx) + (y - by) * (y - by) < r * r { inside = true; }
            }
            if !inside { continue; }
            let mut shade = if v == 1 { Color::hex(0x1e6e64) } else { Color::hex(0x1b635e) };
            if y > 19 || x > 22 { shade = Color::hex(0x241a4a); }
            else if y > 16 { shade = Color::hex(0x1a424d); }
            else if (x - 10) * (x - 10) + (y - 7) * (y - 7) < 34 { shade = Color::hex(0x3ec7a5); }
            if y < 6 && x > 7 && x < 19 { shade = Color::hex(0xff9e7d); }
            s.rect(x, y, 1, 1, shade);
        }
    }
    for i in 0..10 {
        let lx = 5 + (hash(v, i + 90) * 18.0) as i32;
        let ly = 4 + (hash(i + 90, v) * 14.0) as i32;
        s.rect(lx, ly, 1, 1, if i < 3 { Color::hex(0xffd180) } else { Color::hex(0x57e3be) });
    }
    if v == 1 {
        for &(bx, by) in &[(8, 14), (18, 11), (14, 18), (11, 9), (20, 16)] {
            s.rect(bx, by, 2, 2, Color::hex(0xff3e9d));
            s.rect(bx, by, 1, 1, Color::hex(0xffb3d6));
        }
    }
    s
}

fn build_house() -> Sprite {
    let mut s = Sprite::new(96, 80);
    s.rect(4, 38, 88, 42, Color::hex(0xf5c7b8));
    let mut y = 42;
    while y < 76 { s.rect(4, y, 88, 1, Color::hex(0xe0a294)); y += 5; }
    s.rect(4, 38, 4, 38, Color::hex(0xffe6dc));
    s.rect(88, 38, 4, 38, Color::hex(0xd48e87));
    s.rect(4, 38, 88, 2, Color::hex(0x00d9e6));
    s.rect(4, 74, 88, 2, Color::hex(0x00b4c4));
    s.rect(4, 76, 88, 4, Color::hex(0x3a2254));
    s.rect(4, 76, 88, 1, Color::hex(0x68408a));
    for ry in 6..42i32 {
        let inset = (((26 - ry) as f32) * 0.5).round().max(0.0) as i32;
        let col = if ry % 5 == 0 { Color::hex(0x781f52) }
            else if ry < 14 { Color::hex(0xff5ea2) }
            else if ry < 28 { Color::hex(0xd6367d) }
            else { Color::hex(0xa82665) };
        s.rect(inset, ry, 96 - inset * 2, 1, col);
        if ry % 5 == 2 {
            let mut tx = inset + 2;
            while tx < 94 - inset { s.rect(tx, ry, 2, 1, Color::hex(0xff9ec4)); tx += 8; }
        }
    }
    s.rect(0, 40, 96, 3, Color::hex(0x4f1238));
    s.rect(10, 6, 76, 2, Color::hex(0xffd180));
    s.rect(72, 0, 10, 16, Color::hex(0x5e244f));
    s.rect(72, 0, 10, 2, Color::hex(0xff8e72));
    s.rect(74, 5, 2, 2, Color::hex(0x8c3b6f));
    s.rect(78, 10, 2, 2, Color::hex(0x3d1636));
    s.rect(33, 49, 15, 3, Color::hex(0xff3e9d));
    s.rect(34, 49, 13, 1, Color::hex(0xff9ec4));
    s.rect(34, 52, 13, 28, Color::hex(0x3d1e4d));
    s.rect(35, 53, 11, 26, Color::hex(0x00a6b8));
    s.rect(40, 53, 1, 26, Color::hex(0x007587));
    s.rect(36, 55, 3, 9, Color::hex(0x23d9eb));
    s.rect(42, 55, 3, 9, Color::hex(0x23d9eb));
    s.rect(44, 67, 2, 2, Color::hex(0xffd180));
    s.rect(31, 78, 19, 2, Color::hex(0xffd180));
    for wx in [12, 66] {
        s.rect(wx - 2, 48, 20, 18, Color::hex(0x3a1b4f));
        s.rect(wx - 1, 49, 18, 16, Color::hex(0xff3e9d));
        s.rect(wx, 50, 16, 14, Color::hex(0x24e1f2));
        s.rect(wx, 50, 16, 4, Color::hex(0xa6f9ff));
        s.rect(wx + 7, 50, 2, 14, Color::hex(0x3a1b4f));
        s.rect(wx, 56, 16, 2, Color::hex(0x3a1b4f));
        s.rect(wx - 2, 65, 20, 3, Color::hex(0x4f2766));
        for i in 0..5 {
            s.rect(wx + i * 4, 63, 2, 2, if i % 2 == 1 { Color::hex(0xff3e9d) } else { Color::hex(0xffd180) });
        }
        s.rect(wx + 1, 64, 1, 1, Color::hex(0x3ec7a5));
        s.rect(wx + 9, 64, 1, 1, Color::hex(0x3ec7a5));
    }
    s
}

fn build_shop() -> Sprite {
    let mut s = Sprite::new(80, 64);
    s.rect(2, 22, 76, 42, Color::hex(0xffe0cc));
    let mut y = 26;
    while y < 60 { s.rect(2, y, 76, 1, Color::hex(0xe8b9a5)); y += 5; }
    s.rect(2, 60, 76, 4, Color::hex(0x341e4d));
    s.rect(2, 60, 76, 1, Color::hex(0x00d9e6));
    s.rect(0, 0, 80, 10, Color::hex(0x2a1242));
    s.rect(0, 8, 80, 2, Color::hex(0xff3e9d));
    s.rect(0, 0, 80, 1, Color::hex(0x00e5ff));
    let mut x = 0;
    while x < 80 {
        let odd = (x / 8) % 2 == 1;
        let c = if odd { Color::hex(0xfff2e6) } else { Color::hex(0xff3e9d) };
        s.rect(x, 10, 8, 12, c);
        s.rect(x + 1, 22, 6, 1, c);
        s.rect(x + 2, 23, 4, 1, c);
        s.rect(x, 21, 8, 1, if odd { Color::hex(0xe0b8b0) } else { Color::hex(0xb81d6d) });
        x += 8;
    }
    for wx in [6, 62] {
        s.rect(wx - 1, 29, 14, 12, Color::hex(0x2d1545));
        s.rect(wx, 30, 12, 10, Color::hex(0x1ad9eb));
        s.rect(wx + 1, 31, 4, 2, Color::hex(0xc2fcff));
        s.rect(wx + 2, 37, 8, 2, Color::hex(0xff7eb6));
    }
    s.rect(22, 44, 36, 20, Color::hex(0x4f275c));
    s.rect(22, 44, 36, 3, Color::hex(0xff8e72));
    s.rect(22, 47, 36, 1, Color::hex(0xffd180));
    s.rect(22, 63, 36, 1, Color::hex(0x261030));
    s.rect(26, 39, 6, 5, Color::hex(0xff3e9d));
    s.rect(34, 38, 6, 6, Color::hex(0xffd180));
    s.rect(43, 40, 8, 4, Color::hex(0x00e5ff));
    s.rect(52, 39, 4, 5, Color::hex(0x57e3be));
    s.rect(24, 1, 32, 9, Color::hex(0x190b2e));
    s.rect(25, 2, 30, 7, Color::hex(0x2d1545));
    s.rect(25, 2, 30, 1, Color::hex(0x00e5ff));
    s.rect(25, 8, 30, 1, Color::hex(0xff3e9d));
    s
}

impl Assets {
    pub fn build() -> Self {
        let mut path = Sprite::new(16, 16);
        path.rect(0, 0, 16, 16, Color::hex(0xe0a994));
        for i in 0..10 {
            path.rect((hash(i, 3) * 14.0) as i32, (hash(5, i) * 14.0) as i32, 2, 1,
                if i % 2 == 1 { Color::hex(0xc98878) } else { Color::hex(0xf2c7b3) });
        }
        path.rect(2, 2, 4, 3, Color::hex(0xd49480)); path.rect(2, 2, 3, 1, Color::hex(0xf7d6c6)); path.rect(3, 5, 3, 1, Color::hex(0xa86c63));
        path.rect(9, 8, 5, 4, Color::hex(0xd99a85)); path.rect(9, 8, 4, 1, Color::hex(0xf7d6c6)); path.rect(10, 12, 4, 1, Color::hex(0xa86c63));
        path.rect(6, 13, 2, 1, Color::hex(0xffe0c7)); path.rect(13, 3, 1, 1, Color::hex(0xfff0e6));

        let build_sand = |v: i32| {
            let mut s = Sprite::new(16, 16);
            s.rect(0, 0, 16, 16, Color::hex(0xf0b89e));
            for i in 0..8 {
                s.rect((hash(v + 5, i) * 15.0) as i32, (hash(i + 2, v) * 15.0) as i32, 2, 1,
                    if i % 2 == 1 { Color::hex(0xe09a86) } else { Color::hex(0xffd8be) });
            }
            if v == 1 { s.rect(5, 11, 1, 1, Color::hex(0xff7eb6)); s.rect(12, 4, 2, 1, Color::hex(0xfff0e6)); }
            s
        };

        let build_quarry = |v: i32| {
            let mut s = Sprite::new(16, 16);
            s.rect(0, 0, 16, 16, Color::hex(0x3a224d));
            for i in 0..8 {
                s.rect((hash(v + 11, i) * 13.0) as i32, (hash(i, v + 13) * 13.0) as i32, 3, 2,
                    if i % 2 == 1 { Color::hex(0x2b163b) } else { Color::hex(0x52306b) });
            }
            s.rect(2, 4, 2, 1, Color::hex(0x6b3e82));
            s.rect(11, 11, 1, 1, if v == 1 { Color::hex(0x00e5ff) } else { Color::hex(0xff3e9d) });
            s
        };

        let build_forest = |v: i32| {
            let mut s = Sprite::new(16, 16);
            s.rect(0, 0, 16, 16, Color::hex(0x1a1138));
            for i in 0..12 {
                let x = (hash(v + 20, i) * 13.0) as i32;
                let y = (hash(i, v + 30) * 13.0) as i32;
                s.rect(x, y, 4, 3, Color::hex(0x261a4f));
                s.rect(x + 1, y, 2, 1, Color::hex(0x1d5c5c));
                s.rect(x, y + 2, 3, 1, Color::hex(0x130b29));
            }
            for i in 0..4 {
                let x = (hash(v + 40, i) * 14.0) as i32;
                let y = (hash(i, v + 50) * 14.0) as i32;
                s.rect(x, y, 1, 1, if i == 0 { Color::hex(0xff5ea2) } else { Color::hex(0x35a89b) });
            }
            s
        };

        let build_water = |v: i32| {
            let mut s = Sprite::new(16, 16);
            s.rect(0, 0, 16, 16, Color::hex(0x089bb5));
            s.rect(0, 0, 16, 1, Color::hex(0x078ca6));
            for i in 0..4 {
                let x = (((hash(v + 60, i) * 12.0) as i32) + v * 4) % 12;
                let y = (hash(i, v + 70) * 13.0) as i32 + 1;
                s.rect(x, y, 5, 1, if i == 0 { Color::hex(0x6ef2ff) } else { Color::hex(0x26cfe3) });
                if i == 1 { s.rect(x + 1, y + 1, 2, 1, Color::hex(0xff9ec4)); }
            }
            s
        };

        let mut soil = Sprite::new(16, 16);
        soil.rect(0, 0, 16, 16, Color::hex(0x633045)); soil.rect(0, 0, 16, 1, Color::hex(0x854358));
        for y in (3..16).step_by(4) { soil.rect(1, y, 14, 1, Color::hex(0x471e32)); soil.rect(1, y - 1, 14, 1, Color::hex(0x783c52)); }
        soil.rect(3, 5, 1, 1, Color::hex(0x9e5c6b)); soil.rect(11, 9, 1, 1, Color::hex(0x9e5c6b)); soil.rect(6, 13, 1, 1, Color::hex(0x361425));

        let mut soil_w = Sprite::new(16, 16);
        soil_w.rect(0, 0, 16, 16, Color::hex(0x381930)); soil_w.rect(0, 0, 16, 1, Color::hex(0x4d2340));
        for y in (3..16).step_by(4) { soil_w.rect(1, y, 14, 1, Color::hex(0x240e21)); soil_w.rect(2, y - 1, 12, 1, Color::hex(0x4c3057)); }
        soil_w.rect(5, 5, 2, 1, Color::hex(0x5cd6e6)); soil_w.rect(10, 11, 1, 1, Color::hex(0x5cd6e6));

        let mut bin = Sprite::new(16, 16);
        bin.rect(1, 5, 14, 11, Color::hex(0x5c2d5c)); bin.rect(1, 5, 14, 1, Color::hex(0x9c5286));
        bin.rect(0, 2, 16, 4, Color::hex(0xff8e72)); bin.rect(0, 2, 16, 1, Color::hex(0xffd180)); bin.rect(0, 5, 16, 1, Color::hex(0xb84c52));
        bin.rect(1, 10, 14, 1, Color::hex(0x36163b)); bin.rect(7, 7, 2, 2, Color::hex(0x00e5ff)); bin.rect(1, 15, 14, 1, Color::hex(0x210c26));

        let mut dock = Sprite::new(16, 16);
        dock.rect(0, 0, 16, 16, Color::hex(0xb87a6b));
        for y in (0..16).step_by(4) { dock.rect(0, y, 16, 1, Color::hex(0xe6b199)); dock.rect(0, y + 3, 16, 1, Color::hex(0x5e3145)); }
        dock.rect(2, 1, 1, 1, DARK); dock.rect(13, 1, 1, 1, DARK); dock.rect(2, 9, 1, 1, DARK); dock.rect(13, 9, 1, 1, DARK);
        dock.rect(7, 2, 1, 1, Color::hex(0xffd180)); dock.rect(10, 12, 1, 1, Color::hex(0xffd180));

        let mut sign = Sprite::new(16, 16);
        sign.rect(7, 9, 2, 7, Color::hex(0x3d1c45)); sign.rect(2, 2, 12, 8, DARK); sign.rect(3, 3, 10, 6, Color::hex(0xff6e9c));
        sign.rect(4, 4, 8, 1, DARK); sign.rect(4, 6, 6, 1, DARK); sign.rect(2, 2, 12, 1, Color::hex(0x00e5ff));

        let mut lily = Sprite::new(10, 10);
        lily.rect(2, 2, 6, 6, Color::hex(0x1f8a75)); lily.rect(1, 3, 8, 4, Color::hex(0x1f8a75)); lily.rect(3, 1, 4, 8, Color::hex(0x1f8a75));
        lily.rect(2, 2, 3, 2, Color::hex(0x4ad9b4)); lily.rect(5, 5, 4, 2, Color::hex(0x089bb5)); lily.rect(7, 4, 2, 1, Color::hex(0x089bb5));

        let mut lotus = Sprite::new(10, 10);
        lotus.rect(2, 2, 6, 6, Color::hex(0x1f8a75)); lotus.rect(1, 3, 8, 4, Color::hex(0x1f8a75)); lotus.rect(3, 1, 4, 8, Color::hex(0x1f8a75));
        lotus.rect(3, 3, 4, 3, Color::hex(0xff3e9d)); lotus.rect(4, 2, 2, 2, Color::hex(0xffb3d6)); lotus.rect(4, 4, 2, 1, Color::hex(0xffd180));

        Self {
            grass: [build_grass(0), build_grass(1), build_grass(2), build_grass(3)],
            path,
            sand: [build_sand(0), build_sand(1)],
            quarry: [build_quarry(0), build_quarry(1)],
            forest: [build_forest(0), build_forest(1)],
            water: [build_water(0), build_water(1)],
            soil,
            soil_w,
            canopy: [build_canopy(0), build_canopy(1)],
            house: build_house(),
            shop: build_shop(),
            bin,
            dock,
            sign,
            lily,
            lotus,
            scarlett: build_scarlett_sprites(),
            scarlett_portrait: build_scarlett_portrait(),
            icons: build_icons(),
        }
    }
}
