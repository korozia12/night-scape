// Complete Night Scape simulation engine (zero external deps, shared by WASM & native).

use crate::art::{build_player_sprites, Assets, CharStyle};
use crate::data::*;
use crate::fb::{Framebuffer, Sprite};
use crate::math::{clamp_f32, clamp_i32, Rng};

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum Mode {
    Title,
    Play,
    Char,
    Saves,
    Fishing,
    Npc,
    Dialog,
    Shop,
    Quests,
    Summary,
}

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum ObjKind {
    Tree,
    Weed,
    Rock,
    Twig,
    Shell,
    Shroom,
    Crystal,
}

impl ObjKind {
    pub fn code(self) -> u8 {
        self as u8 + 1
    }
    pub fn from_code(c: u8) -> Option<Self> {
        Some(match c {
            1 => ObjKind::Tree,
            2 => ObjKind::Weed,
            3 => ObjKind::Rock,
            4 => ObjKind::Twig,
            5 => ObjKind::Shell,
            6 => ObjKind::Shroom,
            7 => ObjKind::Crystal,
            _ => return None,
        })
    }
}

#[derive(Copy, Clone, Debug)]
pub struct Obj {
    pub kind: ObjKind,
    pub hp: i32,
    pub v: usize,
    pub shake: i32,
}

#[derive(Copy, Clone, Debug)]
pub struct Crop {
    pub id: CropId,
    pub d: i32,
}

#[derive(Copy, Clone, Debug)]
pub struct Soil {
    pub w: bool,
    pub c: Option<Crop>,
}

#[derive(Clone)]
pub struct MapData {
    pub id: MapId,
    pub ground: [u8; MW * MH],
    pub stat: [bool; MW * MH],
    pub obj: Vec<Option<Obj>>,
    pub soil: Vec<Option<Soil>>,
}

impl MapData {
    #[inline]
    pub fn idx(x: i32, y: i32) -> usize {
        (y as usize) * MW + (x as usize)
    }

    pub fn new_ground(id: MapId) -> Self {
        let base = if id == MapId::Beach { G_SAND } else { G_GRASS };
        let mut ground = [base; MW * MH];
        let mut stat = [false; MW * MH];
        for y in 0..MH as i32 {
            for x in 0..MW as i32 {
                if y == 0 || x <= 1 || x >= MW as i32 - 2 || y >= MH as i32 - 2 {
                    ground[Self::idx(x, y)] = G_FOREST;
                }
            }
        }
        match id {
            MapId::Farm => {
                for y in 0..MH as i32 {
                    for x in 0..MW as i32 {
                        let dx = (x as f32 - 32.0) / 5.5;
                        let dy = (y as f32 - 23.0) / 3.8;
                        if dx * dx + dy * dy < 1.0 {
                            ground[Self::idx(x, y)] = G_WATER;
                        }
                        let in_house = x >= HOUSE_X && x < HOUSE_X + HOUSE_W && y >= HOUSE_Y && y < HOUSE_Y + HOUSE_H;
                        let in_shop = x >= SHOP_X && x < SHOP_X + SHOP_W && y >= SHOP_Y && y < SHOP_Y + SHOP_H;
                        if in_house || in_shop {
                            stat[Self::idx(x, y)] = true;
                        }
                    }
                }
                stat[Self::idx(BIN_X, BIN_Y)] = true;
                for x in 5..MW as i32 { ground[Self::idx(x, 7)] = G_PATH; }
                ground[Self::idx(HOUSE_DOOR_X, 6)] = G_PATH;
                ground[Self::idx(SHOP_DOOR_X, 6)] = G_PATH;
                ground[Self::idx(BIN_X, 6)] = G_PATH;
                for y in 8..=23 { ground[Self::idx(25, y)] = G_PATH; }
                for y in 8..MH as i32 { ground[Self::idx(19, y)] = G_PATH; }
                for y in 7..=15 { ground[Self::idx(4, y)] = G_PATH; }
                for x in 0..=4 { ground[Self::idx(x, 15)] = G_PATH; }
                for y in DOCK_Y..DOCK_Y + DOCK_H {
                    for x in DOCK_X..DOCK_X + DOCK_W {
                        ground[Self::idx(x, y)] = G_DOCK;
                    }
                }
                for y in 6..=8 { ground[Self::idx(38, y)] = G_PATH; ground[Self::idx(39, y)] = G_PATH; }
                for x in 18..=20 { ground[Self::idx(x, 30)] = G_PATH; ground[Self::idx(x, 31)] = G_PATH; }
                for y in 14..=16 { ground[Self::idx(0, y)] = G_PATH; ground[Self::idx(1, y)] = G_PATH; }
            }
            MapId::Beach => {
                for y in 1..=5 { for x in 2..MW as i32 - 2 { ground[Self::idx(x, y)] = G_GRASS; } }
                for y in 15..MH as i32 { for x in 2..MW as i32 - 2 { ground[Self::idx(x, y)] = G_WATER; } }
                for x in 0..=32 { ground[Self::idx(x, 7)] = G_PATH; }
                for y in 7..=14 { ground[Self::idx(19, y)] = G_PATH; }
                for y in 14..=24 { for x in 18..=21 { ground[Self::idx(x, y)] = G_DOCK; } }
                for y in 6..=8 { ground[Self::idx(0, y)] = G_PATH; ground[Self::idx(1, y)] = G_PATH; }
            }
            MapId::Woods => {
                for y in 0..=22 { ground[Self::idx(19, y)] = G_PATH; }
                for y in 19..=27 {
                    for x in 11..=26 {
                        let dx = (x as f32 - 18.5) / 7.0;
                        let dy = (y as f32 - 23.5) / 3.8;
                        if dx * dx + dy * dy < 1.0 { ground[Self::idx(x, y)] = G_WATER; }
                    }
                }
                for y in 19..=22 { for x in 17..=19 { ground[Self::idx(x, y)] = G_DOCK; } }
                for x in 18..=20 { ground[Self::idx(x, 0)] = G_PATH; ground[Self::idx(x, 1)] = G_PATH; }
            }
            MapId::Quarry => {
                for x in 12..MW as i32 { ground[Self::idx(x, 15)] = G_PATH; }
                for y in 19..=25 {
                    for x in 7..=14 {
                        let dx = (x as f32 - 10.5) / 3.5;
                        let dy = (y as f32 - 22.0) / 2.8;
                        if dx * dx + dy * dy < 1.0 { ground[Self::idx(x, y)] = G_WATER; }
                    }
                }
                for y in 14..=16 { ground[Self::idx(38, y)] = G_PATH; ground[Self::idx(39, y)] = G_PATH; }
            }
        }
        for sg in map_signs(id) {
            stat[Self::idx(sg.x, sg.y)] = true;
        }
        Self { id, ground, stat, obj: vec![None; MW * MH], soil: vec![None; MW * MH] }
    }

    pub fn can_place_obj(&self, x: i32, y: i32) -> bool {
        if !in_bounds(x, y) { return false; }
        let idx = Self::idx(x, y);
        let gg = self.ground[idx];
        if self.id == MapId::Beach {
            if gg != G_SAND && gg != G_GRASS { return false; }
        } else if gg != G_GRASS {
            return false;
        }
        if self.stat[idx] || self.obj[idx].is_some() || self.soil[idx].is_some() {
            return false;
        }
        match self.id {
            MapId::Farm => !(y >= 5 && y <= 8 && x >= 3 && x <= 39)
                && !(x >= 24 && x <= 26 && y >= 7 && y <= 24)
                && !(x >= 18 && x <= 20 && y >= 7)
                && !(y >= 14 && y <= 16 && x <= 5),
            MapId::Beach => !(y >= 6 && y <= 8 && x <= 32) && !(x >= 17 && x <= 22 && y >= 7 && y <= 14),
            MapId::Woods => !(x >= 17 && x <= 21 && y <= 22),
            MapId::Quarry => !(y >= 14 && y <= 16 && x >= 11),
        }
    }

    pub fn populate(&mut self, rng: &mut Rng) {
        self.obj.fill(None);
        self.soil.fill(None);
        for y in 1..MH as i32 {
            for x in 0..MW as i32 {
                if !self.can_place_obj(x, y) { continue; }
                let idx = Self::idx(x, y);
                let r = rng.next_f32();
                match self.id {
                    MapId::Farm => {
                        let farm = x >= 2 && x <= 25 && y >= 9 && y <= 29;
                        let starter = x >= 4 && x <= 10 && y >= 9 && y <= 12;
                        if starter { continue; }
                        if farm {
                            if r < 0.05 { self.obj[idx] = Some(Obj { kind: ObjKind::Tree, hp: 5, v: rng.range_usize(2), shake: 0 }); }
                            else if r < 0.14 { self.obj[idx] = Some(Obj { kind: ObjKind::Weed, hp: 1, v: 0, shake: 0 }); }
                            else if r < 0.20 { self.obj[idx] = Some(Obj { kind: ObjKind::Rock, hp: 1, v: 0, shake: 0 }); }
                            else if r < 0.25 { self.obj[idx] = Some(Obj { kind: ObjKind::Twig, hp: 1, v: 0, shake: 0 }); }
                        } else if r < 0.26 {
                            self.obj[idx] = Some(Obj { kind: ObjKind::Tree, hp: 5, v: rng.range_usize(2), shake: 0 });
                        } else if r < 0.32 {
                            self.obj[idx] = Some(Obj { kind: ObjKind::Weed, hp: 1, v: 0, shake: 0 });
                        }
                    }
                    MapId::Beach => {
                        if self.ground[idx] == G_GRASS && r < 0.24 {
                            self.obj[idx] = Some(Obj { kind: ObjKind::Tree, hp: 5, v: 1, shake: 0 });
                        } else if self.ground[idx] == G_SAND && r < 0.06 {
                            self.obj[idx] = Some(Obj { kind: ObjKind::Shell, hp: 1, v: 0, shake: 0 });
                        } else if self.ground[idx] == G_SAND && r < 0.09 {
                            self.obj[idx] = Some(Obj { kind: ObjKind::Twig, hp: 1, v: 0, shake: 0 });
                        }
                    }
                    MapId::Woods => {
                        if r < 0.28 { self.obj[idx] = Some(Obj { kind: ObjKind::Tree, hp: 5, v: rng.range_usize(2), shake: 0 }); }
                        else if r < 0.38 { self.obj[idx] = Some(Obj { kind: ObjKind::Weed, hp: 1, v: 0, shake: 0 }); }
                        else if r < 0.44 { self.obj[idx] = Some(Obj { kind: ObjKind::Twig, hp: 1, v: 0, shake: 0 }); }
                        else if r < 0.49 { self.obj[idx] = Some(Obj { kind: ObjKind::Shroom, hp: 1, v: 0, shake: 0 }); }
                    }
                    MapId::Quarry => {
                        if r < 0.26 { self.obj[idx] = Some(Obj { kind: ObjKind::Rock, hp: 1, v: 0, shake: 0 }); }
                        else if r < 0.35 { self.obj[idx] = Some(Obj { kind: ObjKind::Crystal, hp: 1, v: 0, shake: 0 }); }
                    }
                }
            }
        }
    }
}

#[derive(Copy, Clone, Debug)]
pub struct InvSlot {
    pub id: ItemId,
    pub n: i32,
}

#[derive(Copy, Clone, Debug, Default)]
pub struct QuestState {
    pub p: i32,
    pub done: bool,
    pub claimed: bool,
}

#[derive(Clone, Debug)]
pub struct Scarlett {
    pub pts: i32,
    pub talked_today: bool,
    pub gifted_today: bool,
    pub gifts_count: i32,
    pub met: bool,
    pub reward3: bool,
    pub reward5: bool,
    pub map: MapId,
    pub x: f32,
    pub y: f32,
    pub dir: usize,
    pub anim: u32,
    pub moving: bool,
    pub wait_t: i32,
    pub tx: f32,
    pub ty: f32,
    pub line_idx: usize,
}

impl Default for Scarlett {
    fn default() -> Self {
        Self {
            pts: 0,
            talked_today: false,
            gifted_today: false,
            gifts_count: 0,
            met: false,
            reward3: false,
            reward5: false,
            map: MapId::Farm,
            x: (14 * T + 8) as f32,
            y: (7 * T + 12) as f32,
            dir: 0,
            anim: 0,
            moving: false,
            wait_t: 90,
            tx: (14 * T + 8) as f32,
            ty: (7 * T + 12) as f32,
            line_idx: 0,
        }
    }
}

#[derive(Clone, Debug)]
pub struct NpcDialog {
    pub text: String,
    pub tag: &'static str,
}

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum FishPhase {
    Cast,
    Wait,
    Bite,
    Reel,
}

#[derive(Clone, Debug)]
pub struct FishState {
    pub phase: FishPhase,
    pub t: i32,
    pub bob_x: f32,
    pub bob_y: f32,
    pub wait: i32,
    pub bite_t: i32,
    pub fish_id: FishId,
    pub bar_y: f32,
    pub bar_v: f32,
    pub fish_y: f32,
    pub fish_target: f32,
    pub progress: f32,
    pub holding: bool,
}

#[derive(Clone, Debug)]
pub struct Particle {
    pub x: f32,
    pub y: f32,
    pub vx: f32,
    pub vy: f32,
    pub life: i32,
    pub g: f32,
    pub col: crate::math::Color,
    pub txt: Option<String>,
}

#[derive(Clone, Debug)]
pub struct Toast {
    pub txt: String,
    pub life: i32,
}

#[derive(Clone, Debug)]
pub struct Bug {
    pub x: f32,
    pub y: f32,
    pub t: u32,
    pub vx: f32,
    pub vy: f32,
    pub col: crate::math::Color,
}

#[derive(Clone, Debug)]
pub struct Drop {
    pub x: f32,
    pub y: f32,
    pub v: f32,
}

#[derive(Clone, Debug)]
pub struct PondFish {
    pub x: f32,
    pub y: f32,
    pub t: f32,
}

#[derive(Clone, Debug)]
pub struct SummaryLine {
    pub id: ItemId,
    pub n: i32,
    pub g: i32,
}

#[derive(Clone, Debug)]
pub struct Summary {
    pub day: i32,
    pub lines: Vec<SummaryLine>,
    pub total: i32,
}

#[derive(Clone, Debug)]
pub struct ShopItem {
    pub id: ItemId,
    pub name: &'static str,
    pub price: i32,
    pub desc: &'static str,
    pub is_leave: bool,
}

#[derive(Clone, Debug)]
pub struct SlotMeta {
    pub slot: usize,
    pub day: i32,
    pub time: i32,
    pub gold: i32,
    pub map: MapId,
    pub char_style: CharStyle,
    pub quests_done: usize,
}

#[inline]
pub fn in_bounds(x: i32, y: i32) -> bool {
    x >= 0 && y >= 0 && x < MW as i32 && y < MH as i32
}

#[inline]
pub fn crop_stage(c: Crop) -> i32 {
    let days = c.id.days();
    if c.d >= days { 4 } else { ((c.d as f32 / days as f32) * 4.0).floor().min(3.0) as i32 }
}

pub fn fmt_time(m: i32) -> String {
    let h24 = (m / 60).rem_euclid(24);
    let mm = m.rem_euclid(60);
    let ap = if h24 < 12 { "AM" } else { "PM" };
    let h = if h24 % 12 == 0 { 12 } else { h24 % 12 };
    format!("{h}:{mm:02} {ap}")
}

pub struct Game {
    pub fb: Framebuffer,
    pub assets: Assets,
    pub player_spr: [[Sprite; 3]; 4],
    pub char_style: CharStyle,
    pub rng: Rng,

    pub mode: Mode,
    pub cur_map: MapId,
    pub maps: [MapData; 4],

    pub inv: [Option<InvSlot>; SLOTS],
    pub sel: usize,
    pub gold: i32,
    pub energy: i32,
    pub day: i32,
    pub time: i32,
    pub time_acc: i32,
    pub rain: bool,
    pub can_max: i32,
    pub can_water: i32,
    pub shipped: Vec<(ItemId, i32)>,
    pub quests: [QuestState; 9],
    pub scarlett: Scarlett,

    pub px: f32,
    pub py: f32,
    pub pdir: usize,
    pub panim: u32,
    pub pmoving: bool,
    pub tool_t: i32,
    pub tool_id: Option<ItemId>,

    pub cam_x: i32,
    pub cam_y: i32,
    pub tick: u32,
    pub passed_out: bool,
    pub penalty: i32,

    pub active_slot: usize,
    pub save_sel: usize,
    pub save_flash: i32,
    pub auto_save_acc: i32,
    pub char_sel: usize,
    pub char_from_new: bool,
    pub shop_sel: usize,
    pub quest_sel: usize,
    pub dlg_sel: usize,
    pub npc_sel: usize,
    pub npc_dialog: Option<NpcDialog>,
    pub summary: Option<Summary>,
    pub fish_state: Option<FishState>,

    pub parts: Vec<Particle>,
    pub toasts: Vec<Toast>,
    pub bugs: Vec<Bug>,
    pub drops: Vec<Drop>,
    pub pond_fish: [Vec<PondFish>; 4],

    pub keys: u32,
    pub pressed: u32,
    pub mouse_x: f32,
    pub mouse_y: f32,
    pub mouse_active: bool,

    // Host bridge queues
    pub sfx_queue: Vec<u8>,
    pub save_dirty: Option<(usize, bool)>, // (slot, show_msg)
    pub request_load_slot: Option<usize>,
    pub request_delete_slot: Option<usize>,
    pub slot_exists: [bool; SLOT_COUNT],
    pub slot_meta: [Option<SlotMeta>; SLOT_COUNT],
}

impl Game {
    pub fn new(seed: u64) -> Self {
        let mut rng = Rng::new(seed);
        let assets = Assets::build();
        let char_style = CharStyle::default();
        let player_spr = build_player_sprites(char_style);
        let maps = Self::build_all_maps(&mut rng);
        let bug_cols = [
            crate::math::Color::hex(0xff3e9d),
            crate::math::Color::hex(0x00e5ff),
            crate::math::Color::hex(0xffd180),
            crate::math::Color::hex(0xff9ecb),
        ];
        let bugs = (0..10)
            .map(|_| Bug {
                x: 64.0 + rng.next_f32() * 500.0,
                y: 140.0 + rng.next_f32() * 300.0,
                t: rng.range_i32(100) as u32,
                vx: 0.0,
                vy: 0.0,
                col: bug_cols[rng.range_usize(4)],
            })
            .collect();
        let pond_fish = [
            (0..5).map(|i| PondFish { x: (30.0 + (i % 3) as f32 * 2.2) * T as f32, y: (21.0 + (i / 3) as f32 * 4.0) * T as f32, t: (i * 40) as f32 }).collect(),
            (0..8).map(|i| PondFish { x: (7.0 + i as f32 * 3.8) * T as f32, y: (20.0 + (i % 3) as f32 * 3.5) * T as f32, t: (i * 33) as f32 }).collect(),
            (0..4).map(|i| PondFish { x: (15.0 + i as f32 * 2.2) * T as f32, y: (23.0 + (i % 2) as f32 * 2.0) * T as f32, t: (i * 45) as f32 }).collect(),
            (0..3).map(|i| PondFish { x: (9.0 + i as f32 * 1.8) * T as f32, y: (21.0 + (i % 2) as f32 * 2.0) * T as f32, t: (i * 50) as f32 }).collect(),
        ];

        let mut g = Self {
            fb: Framebuffer::new(VW, VH),
            assets,
            player_spr,
            char_style,
            rng,
            mode: Mode::Title,
            cur_map: MapId::Farm,
            maps,
            inv: [None; SLOTS],
            sel: 0,
            gold: 500,
            energy: MAX_E,
            day: 1,
            time: 360,
            time_acc: 0,
            rain: false,
            can_max: 40,
            can_water: 40,
            shipped: Vec::new(),
            quests: [QuestState::default(); 9],
            scarlett: Scarlett::default(),
            px: (HOUSE_DOOR_X * T + 8) as f32,
            py: ((HOUSE_DOOR_Y + 1) * T + 12) as f32,
            pdir: 0,
            panim: 0,
            pmoving: false,
            tool_t: 0,
            tool_id: None,
            cam_x: 0,
            cam_y: 0,
            tick: 0,
            passed_out: false,
            penalty: 0,
            active_slot: 1,
            save_sel: 0,
            save_flash: 0,
            auto_save_acc: 0,
            char_sel: 0,
            char_from_new: false,
            shop_sel: 0,
            quest_sel: 0,
            dlg_sel: 0,
            npc_sel: 0,
            npc_dialog: None,
            summary: None,
            fish_state: None,
            parts: Vec::new(),
            toasts: Vec::new(),
            bugs,
            drops: Vec::new(),
            pond_fish,
            keys: 0,
            pressed: 0,
            mouse_x: 0.0,
            mouse_y: 0.0,
            mouse_active: false,
            sfx_queue: Vec::new(),
            save_dirty: None,
            request_load_slot: None,
            request_delete_slot: None,
            slot_exists: [false; SLOT_COUNT],
            slot_meta: [None, None, None],
        };
        g.give_starter_items();
        g.place_scarlett_for_schedule();
        g
    }

    fn build_all_maps(rng: &mut Rng) -> [MapData; 4] {
        let mut m = [
            MapData::new_ground(MapId::Farm),
            MapData::new_ground(MapId::Beach),
            MapData::new_ground(MapId::Woods),
            MapData::new_ground(MapId::Quarry),
        ];
        for map in &mut m { map.populate(rng); }
        m
    }

    fn give_starter_items(&mut self) {
        self.inv = [None; SLOTS];
        let tools = [ItemId::Hoe, ItemId::Can, ItemId::Axe, ItemId::Pick, ItemId::Scythe, ItemId::Rod];
        for (i, id) in tools.iter().enumerate() { self.inv[i] = Some(InvSlot { id: *id, n: 1 }); }
        self.inv[6] = Some(InvSlot { id: ItemId::SeedParsnip, n: 15 });
    }

    pub fn sfx(&mut self, id: u8) {
        if self.sfx_queue.len() < 32 { self.sfx_queue.push(id); }
    }

    pub fn toast(&mut self, txt: impl Into<String>) {
        self.toasts.push(Toast { txt: txt.into(), life: 200 });
        if self.toasts.len() > 4 { self.toasts.remove(0); }
    }

    pub fn float_text(&mut self, txt: impl Into<String>, x: f32, y: f32, col: crate::math::Color) {
        self.parts.push(Particle { x, y, vx: 0.0, vy: -0.4, life: 50, g: 0.0, col, txt: Some(txt.into()) });
    }

    pub fn bits(&mut self, x: f32, y: f32, col: crate::math::Color, n: usize, spread: f32) {
        for _ in 0..n {
            let vx = (self.rng.next_f32() - 0.5) * spread * 2.0;
            let vy = -self.rng.next_f32() * 2.0;
            let life = 18 + self.rng.range_i32(12);
            self.parts.push(Particle { x, y, vx, vy, life, g: 0.12, col, txt: None });
        }
    }

    pub fn rebuild_player_sprites(&mut self, style: CharStyle) {
        self.char_style = style.sanitize();
        self.player_spr = build_player_sprites(self.char_style);
    }

    pub fn has_any_save(&self) -> bool {
        self.slot_exists.iter().any(|&e| e)
    }

    pub fn new_game(&mut self, slot: usize, keep_char: bool) {
        self.active_slot = slot.clamp(1, SLOT_COUNT);
        if !keep_char {
            self.rebuild_player_sprites(CharStyle::default());
        }
        self.maps = Self::build_all_maps(&mut self.rng);
        self.quests = [QuestState::default(); 9];
        self.give_starter_items();
        self.sel = 0;
        self.gold = 500;
        self.energy = MAX_E;
        self.day = 1;
        self.time = 360;
        self.time_acc = 0;
        self.rain = false;
        self.can_max = 40;
        self.can_water = 40;
        self.shipped.clear();
        self.fish_state = None;
        self.parts.clear();
        self.toasts.clear();
        self.place_player_at_door();
        self.scarlett = Scarlett::default();
        self.place_scarlett_for_schedule();
        self.npc_dialog = None;
        self.mark_save(true);
    }

    pub fn mark_save(&mut self, show_msg: bool) {
        self.save_flash = 110;
        self.save_dirty = Some((self.active_slot, show_msg));
        if show_msg {
            self.toast(format!("Saved to Slot {}.", self.active_slot));
        }
    }

    pub fn place_player_at_door(&mut self) {
        self.cur_map = MapId::Farm;
        self.px = (HOUSE_DOOR_X * T + 8) as f32;
        self.py = ((HOUSE_DOOR_Y + 1) * T + 12) as f32;
        self.pdir = 0;
        self.tool_t = 0;
    }

    pub fn switch_map(&mut self, id: MapId, tx: i32, ty: i32, dir: usize) {
        self.cur_map = id;
        self.px = (tx * T + 8) as f32;
        self.py = (ty * T + 12) as f32;
        self.pdir = dir;
        self.tool_t = 0;
        self.parts.clear();
        self.update_camera();
        self.toast(format!("{} — {}", id.name(), id.sub()));
        if id == MapId::Beach {
            self.add_quest_progress("visit_beach", 1);
        }
        self.mark_save(false);
        self.sfx(SFX_SELECT);
    }

    pub fn ready_quests(&self) -> usize {
        self.quests.iter().filter(|q| q.done && !q.claimed).count()
    }

    pub fn add_quest_progress(&mut self, id: &str, amt: i32) {
        if let Some((i, def)) = QUEST_DEFS.iter().enumerate().find(|(_, d)| d.id == id) {
            if self.quests[i].done { return; }
            self.quests[i].p = (self.quests[i].p + amt).min(def.goal);
            if self.quests[i].p >= def.goal {
                self.quests[i].done = true;
                self.toast(format!("Quest Complete: {}! (J to claim)", def.name));
                self.sfx(SFX_CATCH);
            }
        }
    }

    pub fn claim_quest(&mut self, idx: usize) {
        if idx >= QUEST_DEFS.len() { return; }
        let def = &QUEST_DEFS[idx];
        let q = &mut self.quests[idx];
        if !q.done || q.claimed { return; }
        q.claimed = true;
        self.gold += def.reward;
        self.toast(format!("Claimed +{}G for {}!", def.reward, def.name));
        let (px, py) = (self.px, self.py);
        self.float_text(format!("+{}G", def.reward), px, py - 24.0, crate::math::Color::hex(0xffd180));
        self.sfx(SFX_COIN);
        self.mark_save(false);
    }

    pub fn give(&mut self, id: ItemId, n: i32) -> bool {
        if !id.is_tool() {
            for s in self.inv.iter_mut().flatten() {
                if s.id == id {
                    s.n += n;
                    let (px, py) = (self.px, self.py);
                    self.float_text(format!("+{} {}", n, id.name()), px, py - 20.0, crate::math::Color::hex(0xfff3a0));
                    self.track_item_quest(id, n);
                    return true;
                }
            }
        }
        if let Some(slot) = self.inv.iter_mut().find(|s| s.is_none()) {
            *slot = Some(InvSlot { id, n });
            let (px, py) = (self.px, self.py);
            self.float_text(format!("+{} {}", n, id.name()), px, py - 20.0, crate::math::Color::hex(0xfff3a0));
            self.track_item_quest(id, n);
            true
        } else {
            self.toast("Your inventory is full!");
            self.sfx(SFX_ERROR);
            false
        }
    }

    fn track_item_quest(&mut self, id: ItemId, n: i32) {
        match id {
            ItemId::Wood => self.add_quest_progress("chop_wood", n),
            ItemId::Shell => self.add_quest_progress("forage_shells", n),
            ItemId::Shroom => self.add_quest_progress("forage_shrooms", n),
            ItemId::Crystal => self.add_quest_progress("mine_crystals", n),
            _ => {}
        }
    }

    pub fn take_selected(&mut self, n: i32) {
        if let Some(s) = self.inv[self.sel].as_mut() {
            s.n -= n;
            if s.n <= 0 { self.inv[self.sel] = None; }
        }
    }

    #[inline]
    pub fn cur_map_ref(&self) -> &MapData { &self.maps[self.cur_map as usize] }

    #[inline]
    pub fn cur_map_mut(&mut self) -> &mut MapData { &mut self.maps[self.cur_map as usize] }

    pub fn solid(&self, x: i32, y: i32) -> bool {
        if !in_bounds(x, y) { return true; }
        let m = self.cur_map_ref();
        let idx = MapData::idx(x, y);
        let g = m.ground[idx];
        g == G_WATER || g == G_FOREST || m.stat[idx] || m.obj[idx].is_some()
    }

    pub fn blocked(&self, px: f32, py: f32) -> bool {
        let x0 = ((px - 5.0) / T as f32).floor() as i32;
        let x1 = ((px + 4.0) / T as f32).floor() as i32;
        let y0 = ((py - 5.0) / T as f32).floor() as i32;
        let y1 = ((py - 1.0) / T as f32).floor() as i32;
        for y in y0..=y1 {
            for x in x0..=x1 {
                if self.solid(x, y) { return true; }
            }
        }
        if self.scarlett.map == self.cur_map && (px - self.scarlett.x).abs() < 10.0 && (py - self.scarlett.y).abs() < 8.0 {
            return true;
        }
        false
    }

    pub fn player_tile(&self) -> (i32, i32) {
        ((self.px / T as f32).floor() as i32, ((self.py - 3.0) / T as f32).floor() as i32)
    }

    pub fn target_tile(&self) -> (i32, i32) {
        let (ptx, pty) = self.player_tile();
        if self.mouse_active {
            let mx = ((self.mouse_x + self.cam_x as f32) / T as f32).floor() as i32;
            let my = ((self.mouse_y + self.cam_y as f32) / T as f32).floor() as i32;
            if (mx - ptx).abs() <= 1 && (my - pty).abs() <= 1 && !(mx == ptx && my == pty) {
                return (mx, my);
            }
        }
        let d = DIRS[self.pdir];
        (ptx + d.0, pty + d.1)
    }

    pub fn face_toward(&mut self, tx: i32, ty: i32) {
        let (ptx, pty) = self.player_tile();
        let dx = tx - ptx;
        let dy = ty - pty;
        if dx != 0 && dx.abs() >= dy.abs() { self.pdir = if dx > 0 { 3 } else { 2 }; }
        else if dy != 0 { self.pdir = if dy > 0 { 0 } else { 1 }; }
    }

    // ---------------------------------------------------------------- Scarlett NPC
    pub fn scarlett_hearts(&self) -> i32 {
        (self.scarlett.pts / 50).clamp(0, 5)
    }

    pub fn scarlett_rank(&self) -> &'static str {
        let h = self.scarlett_hearts();
        if h >= 5 { "BESTIE" }
        else if h >= 3 { "CLOSE FRIEND" }
        else if h >= 1 { "FRIEND" }
        else if self.scarlett.met { "NEIGHBOR" }
        else { "NEW" }
    }

    pub fn scarlett_schedule_map(&self) -> MapId {
        if !self.rain && self.time >= 780 && self.time < 1080 { MapId::Beach } else { MapId::Farm }
    }

    pub fn place_scarlett_for_schedule(&mut self) {
        let target = self.scarlett_schedule_map();
        self.scarlett.map = target;
        let (tx, ty) = if target == MapId::Beach { (19, 11) }
            else if self.rain { (25, 7) }
            else { (14, 7) };
        self.scarlett.x = (tx * T + 8) as f32;
        self.scarlett.y = (ty * T + 12) as f32;
        self.scarlett.tx = self.scarlett.x;
        self.scarlett.ty = self.scarlett.y;
        self.scarlett.dir = 0;
        self.scarlett.moving = false;
        self.scarlett.anim = 0;
        self.scarlett.wait_t = 70 + self.rng.range_i32(90);
    }

    fn scarlett_face_player(&mut self) {
        let dx = self.px - self.scarlett.x;
        let dy = self.py - self.scarlett.y;
        if dx.abs() >= dy.abs() { self.scarlett.dir = if dx >= 0.0 { 3 } else { 2 }; }
        else { self.scarlett.dir = if dy >= 0.0 { 0 } else { 1 }; }
    }

    pub fn held_gift_item(&self) -> Option<ItemId> {
        let s = self.inv[self.sel]?;
        if s.id.is_tool() { None } else { Some(s.id) }
    }

    pub fn npc_actions(&self) -> Vec<(u8, String)> {
        let mut acts = Vec::new();
        if let Some(g) = self.held_gift_item() {
            if !self.scarlett.gifted_today {
                acts.push((0, format!("GIFT {}", g.name().to_ascii_uppercase())));
            }
        }
        acts.push((1, "CHAT".to_string()));
        acts.push((2, "BYE".to_string()));
        acts
    }

    fn pick_scarlett_line(&mut self) -> &'static str {
        if !self.scarlett.met { return SCARLETT_INTRO; }
        let pool: &[&str] = if self.rain {
            &SCARLETT_RAIN
        } else if self.scarlett.map == MapId::Beach {
            &SCARLETT_BEACH
        } else {
            let h = self.scarlett_hearts();
            if h >= 4 { &SCARLETT_FARM_HIGH }
            else if h >= 2 { &SCARLETT_FARM_MID }
            else { &SCARLETT_FARM_LOW }
        };
        let line = pool[self.scarlett.line_idx % pool.len()];
        self.scarlett.line_idx += 1;
        line
    }

    fn add_scarlett_friendship(&mut self, pts: i32) -> Option<&'static str> {
        let before = self.scarlett_hearts();
        self.scarlett.pts = clamp_i32(self.scarlett.pts + pts, 0, SCARLETT_MAX_PTS);
        let after = self.scarlett_hearts();
        if pts > 0 {
            let (sx, sy) = (self.scarlett.x, self.scarlett.y);
            self.bits(sx, sy - 12.0, crate::math::Color::hex(0xff3e9d), 8, 1.2);
            let txt = if after > before { format!("HEART UP! ({after}/5)") } else { "+FRIENDSHIP".to_string() };
            self.float_text(txt, sx, sy - 22.0, crate::math::Color::hex(0xff9ecb));
            if after > before {
                self.toast(format!("Scarlett reached {} {}!", after, if after == 1 { "Heart" } else { "Hearts" }));
                self.sfx(SFX_CATCH);
            }
        }
        let h = self.scarlett_hearts();
        if h >= 3 && !self.scarlett.reward3 {
            self.scarlett.reward3 = true;
            self.give(ItemId::SeedBlueberry, 3);
            self.sfx(SFX_COIN);
            return Some("WE'RE GOOD FRIENDS NOW! HERE, TAKE 3 BLUEBERRY SEEDS ON ME - THEY REGROW AFTER HARVEST!");
        }
        if h >= 5 && !self.scarlett.reward5 {
            self.scarlett.reward5 = true;
            self.gold += 250;
            self.give(ItemId::Salad, 2);
            let (px, py) = (self.px, self.py);
            self.float_text("+250G", px, py - 28.0, crate::math::Color::hex(0xffd180));
            self.sfx(SFX_CATCH);
            return Some("5 HEARTS! YOU'RE MY BEST FRIEND IN NIGHT SCAPE! HERE'S 250G AND 2 SALADS FOR THE ROAD!");
        }
        None
    }

    pub fn open_scarlett_dialog(&mut self) {
        self.scarlett_face_player();
        self.scarlett.moving = false;
        self.scarlett.anim = 0;
        let mut line = self.pick_scarlett_line();
        self.scarlett.met = true;
        if !self.scarlett.talked_today {
            self.scarlett.talked_today = true;
            if let Some(bonus) = self.add_scarlett_friendship(15) {
                line = bonus;
            } else {
                self.sfx(SFX_SELECT);
            }
            self.mark_save(false);
        } else {
            self.sfx(SFX_SELECT);
        }
        let tag = if self.scarlett.map == MapId::Beach { "VICE BEACH" } else { "VICE FARM" };
        self.npc_dialog = Some(NpcDialog { text: line.to_string(), tag });
        self.npc_sel = 0;
        self.mode = Mode::Npc;
    }

    pub fn gift_scarlett(&mut self) {
        let g = match self.held_gift_item() {
            Some(g) if !self.scarlett.gifted_today => g,
            _ => return,
        };
        self.take_selected(1);
        self.scarlett.gifted_today = true;
        self.scarlett.gifts_count += 1;
        let (pts, mut line, tag) = if scarlett_is_loved(g) {
            self.sfx(SFX_CATCH);
            let (sx, sy) = (self.scarlett.x, self.scarlett.y);
            self.bits(sx, sy - 12.0, crate::math::Color::hex(0x00e5ff), 10, 1.5);
            (45, scarlett_love_line(g), "LOVED GIFT!")
        } else if scarlett_is_liked(g) {
            self.sfx(SFX_COIN);
            let ln = if self.rng.next_f32() < 0.5 {
                "OH, FOR ME? THIS IS REALLY THOUGHTFUL OF YOU. THANKS!"
            } else {
                "NICE! FRESH FROM YOUR FARM AND WATERS. I REALLY LIKE THIS!"
            };
            (25, ln, "LIKED GIFT!")
        } else {
            self.sfx(SFX_SELECT);
            let ln = if self.rng.next_f32() < 0.5 {
                "HAHA, THANKS I GUESS! I'M NOT MUCH OF A BUILDER, BUT IT'S THE THOUGHT THAT COUNTS!"
            } else {
                "HMM, INTERESTING GIFT! MAYBE SAVE THOSE FOR YOUR OWN FARM NEXT TIME, HAHA."
            };
            (5, ln, "GIFTED")
        };
        if let Some(bonus) = self.add_scarlett_friendship(pts) {
            line = bonus;
        }
        self.npc_dialog = Some(NpcDialog { text: line.to_string(), tag });
        self.npc_sel = 0;
        self.mark_save(false);
    }

    pub fn run_npc_action(&mut self, code: u8) {
        match code {
            0 => self.gift_scarlett(),
            1 => {
                let line = self.pick_scarlett_line();
                let tag = if self.scarlett.map == MapId::Beach { "VICE BEACH" } else { "VICE FARM" };
                self.npc_dialog = Some(NpcDialog { text: line.to_string(), tag });
                self.sfx(SFX_SELECT);
            }
            _ => {
                self.mode = Mode::Play;
                self.sfx(SFX_SELECT);
            }
        }
    }

    pub fn is_scarlett_at(&self, tx: i32, ty: i32) -> bool {
        if self.scarlett.map != self.cur_map { return false; }
        let cx = (tx * T + 8) as f32;
        let cy = (ty * T + 8) as f32;
        let dt = (self.scarlett.x - cx).hypot((self.scarlett.y - 4.0) - cy);
        let dp = (self.scarlett.x - self.px).hypot(self.scarlett.y - self.py);
        dt <= 15.0 && dp <= 34.0
    }

    fn update_scarlett(&mut self) {
        let sched = self.scarlett_schedule_map();
        if self.scarlett.map != sched {
            self.place_scarlett_for_schedule();
        }
        if self.scarlett.map != self.cur_map || self.mode == Mode::Npc {
            self.scarlett.moving = false;
            self.scarlett.anim = 0;
            return;
        }
        let dp = (self.px - self.scarlett.x).hypot(self.py - self.scarlett.y);
        if self.mode == Mode::Play && dp < 24.0 {
            self.scarlett.moving = false;
            self.scarlett.anim = 0;
            self.scarlett_face_player();
            return;
        }
        if self.scarlett.wait_t > 0 {
            self.scarlett.wait_t -= 1;
            self.scarlett.moving = false;
            self.scarlett.anim = 0;
            if self.scarlett.wait_t == 0 {
                let (gx, gy) = if self.scarlett.map == MapId::Beach {
                    const SPOTS: [(i32, i32); 6] = [(19, 8), (19, 10), (19, 12), (19, 13), (16, 7), (22, 7)];
                    SPOTS[self.rng.range_usize(SPOTS.len())]
                } else if self.rain {
                    const SPOTS: [(i32, i32); 3] = [(24, 7), (25, 7), (26, 7)];
                    SPOTS[self.rng.range_usize(SPOTS.len())]
                } else {
                    const SPOTS: [(i32, i32); 7] = [(12, 7), (14, 7), (17, 7), (20, 7), (23, 7), (25, 7), (25, 9)];
                    SPOTS[self.rng.range_usize(SPOTS.len())]
                };
                self.scarlett.tx = (gx * T + 8) as f32;
                self.scarlett.ty = (gy * T + 12) as f32;
            }
            return;
        }
        let dx = self.scarlett.tx - self.scarlett.x;
        let dy = self.scarlett.ty - self.scarlett.y;
        if dx.hypot(dy) < 1.5 {
            self.scarlett.x = self.scarlett.tx;
            self.scarlett.y = self.scarlett.ty;
            self.scarlett.moving = false;
            self.scarlett.anim = 0;
            self.scarlett.wait_t = 110 + self.rng.range_i32(170);
            return;
        }
        let sp = 0.55f32;
        let (mut vx, mut vy) = (0.0f32, 0.0f32);
        if dx.abs() > 1.5 {
            vx = dx.signum() * sp.min(dx.abs());
            self.scarlett.dir = if vx > 0.0 { 3 } else { 2 };
        } else {
            vy = dy.signum() * sp.min(dy.abs());
            self.scarlett.dir = if vy > 0.0 { 0 } else { 1 };
        }
        let nx = self.scarlett.x + vx;
        let ny = self.scarlett.y + vy;
        let ntx = (nx / T as f32).floor() as i32;
        let nty = ((ny - 3.0) / T as f32).floor() as i32;
        let hits_p = self.mode == Mode::Play && (nx - self.px).hypot(ny - self.py) < 15.0;
        if !self.solid(ntx, nty) && !hits_p {
            self.scarlett.x = nx;
            self.scarlett.y = ny;
            self.scarlett.moving = true;
            self.scarlett.anim += 1;
        } else {
            self.scarlett.moving = false;
            self.scarlett.anim = 0;
            self.scarlett.wait_t = 60 + self.rng.range_i32(80);
        }
    }

    // ---------------------------------------------------------------- Actions
    pub fn shop_list(&self) -> Vec<ShopItem> {
        let mut l = vec![
            ShopItem { id: ItemId::SeedParsnip, name: "Parsnip Seeds", price: 20, desc: "4 days", is_leave: false },
            ShopItem { id: ItemId::SeedPotato, name: "Potato Seeds", price: 50, desc: "6 days", is_leave: false },
            ShopItem { id: ItemId::SeedCauliflower, name: "Cauliflower Seeds", price: 80, desc: "10 days", is_leave: false },
            ShopItem { id: ItemId::SeedBlueberry, name: "Blueberry Seeds", price: 80, desc: "8 days, regrows", is_leave: false },
            ShopItem { id: ItemId::Salad, name: "Salad", price: 120, desc: "+60 energy", is_leave: false },
        ];
        if self.can_max < 70 {
            l.push(ShopItem { id: ItemId::UpgradeCan, name: "Large Watering Can", price: 600, desc: "holds 70 water", is_leave: false });
        }
        l.push(ShopItem { id: ItemId::Hoe, name: "Leave", price: 0, desc: "", is_leave: true });
        l
    }

    pub fn buy(&mut self, item: &ShopItem, mut qty: i32) {
        if item.is_leave { self.mode = Mode::Play; return; }
        if item.id == ItemId::UpgradeCan { qty = 1; }
        if self.gold < item.price * qty {
            self.toast("Not enough gold.");
            self.sfx(SFX_ERROR);
            return;
        }
        if item.id == ItemId::UpgradeCan {
            self.can_max = 70;
            self.can_water = 70;
            self.gold -= item.price;
            self.sfx(SFX_COIN);
            self.toast("Your watering can now holds 70!");
            self.shop_sel = 0;
            return;
        }
        if self.give(item.id, qty) {
            self.gold -= item.price * qty;
            self.sfx(SFX_COIN);
        }
    }

    pub fn do_action(&mut self, tx: i32, ty: i32) {
        if self.tool_t > 0 { return; }
        if self.is_scarlett_at(tx, ty) {
            self.open_scarlett_dialog();
            return;
        }
        if self.cur_map == MapId::Farm {
            if tx == HOUSE_DOOR_X && ty == HOUSE_DOOR_Y { self.mode = Mode::Dialog; self.dlg_sel = 0; self.sfx(SFX_SELECT); return; }
            if tx == SHOP_DOOR_X && ty == SHOP_DOOR_Y { self.mode = Mode::Shop; self.shop_sel = 0; self.sfx(SFX_SELECT); return; }
        }
        if let Some(sg) = map_signs(self.cur_map).iter().find(|s| s.x == tx && s.y == ty) {
            self.toast(sg.msg);
            self.sfx(SFX_SELECT);
            return;
        }
        let slot = self.inv[self.sel];
        if self.cur_map == MapId::Farm && tx == BIN_X && ty == BIN_Y {
            if let Some(s) = slot {
                if !s.id.is_tool() && s.id.sell() > 0 {
                    self.shipped.push((s.id, s.n));
                    self.toast(format!("Shipped {} {}", s.n, s.id.name()));
                    self.inv[self.sel] = None;
                    self.sfx(SFX_SHIP);
                    self.bits((BIN_X * T + 8) as f32, (BIN_Y * T + 4) as f32, crate::math::Color::hex(0xb07a40), 6, 1.4);
                    return;
                }
            }
            self.toast("Hold an item to ship it.");
            self.sfx(SFX_ERROR);
            return;
        }
        if !in_bounds(tx, ty) { return; }
        let idx = MapData::idx(tx, ty);
        let s = self.cur_map_ref().soil[idx];
        let o = self.cur_map_ref().obj[idx];

        if let Some(soil) = s {
            if let Some(crop) = soil.c {
                if crop_stage(crop) == 4 {
                    if self.give(crop.id.item(), crop.id.yield_qty()) {
                        let m = self.cur_map_mut();
                        if crop.id.regrow() > 0 {
                            m.soil[idx] = Some(Soil { w: soil.w, c: Some(Crop { id: crop.id, d: crop.id.days() - crop.id.regrow() }) });
                        } else {
                            m.soil[idx] = Some(Soil { w: soil.w, c: None });
                        }
                        self.sfx(SFX_HARVEST);
                        self.bits((tx * T + 8) as f32, (ty * T + 6) as f32, crop.id.col(), 8, 1.4);
                    }
                    return;
                }
            }
        }
        if let Some(obj) = o {
            if obj.kind == ObjKind::Shell || obj.kind == ObjKind::Shroom {
                let item = if obj.kind == ObjKind::Shell { ItemId::Shell } else { ItemId::Shroom };
                let col = if obj.kind == ObjKind::Shell { crate::math::Color::hex(0xff7eb6) } else { crate::math::Color::hex(0x00e5ff) };
                if self.give(item, 1) {
                    self.cur_map_mut().obj[idx] = None;
                    self.sfx(SFX_HARVEST);
                    self.bits((tx * T + 8) as f32, (ty * T + 8) as f32, col, 8, 1.4);
                }
                return;
            }
            if obj.kind == ObjKind::Weed {
                if let Some(sl) = slot {
                    if sl.id.is_tool() {
                        self.tool_t = 16;
                        self.tool_id = Some(sl.id);
                        self.cur_map_mut().obj[idx] = None;
                        self.sfx(SFX_CUT);
                        self.bits((tx * T + 8) as f32, (ty * T + 8) as f32, crate::math::Color::hex(0x3ec7a5), 8, 1.4);
                        if self.rng.next_f32() < 0.6 { self.give(ItemId::Fiber, 1); }
                        return;
                    }
                }
            }
        }
        let sl = match slot { Some(s) => s, None => return };
        if sl.id.is_tool() {
            self.use_tool(sl.id, tx, ty, s, o);
        } else if let Some(crop_id) = sl.id.seed_crop() {
            if let Some(soil) = s {
                if soil.c.is_none() {
                    self.cur_map_mut().soil[idx] = Some(Soil { w: soil.w, c: Some(Crop { id: crop_id, d: 0 }) });
                    self.take_selected(1);
                    self.sfx(SFX_PLANT);
                    self.bits((tx * T + 8) as f32, (ty * T + 10) as f32, crate::math::Color::hex(0x5e3a1a), 4, 0.6);
                    self.add_quest_progress("plant_seeds", 1);
                }
            } else {
                self.toast("Seeds need tilled soil. Use the hoe first.");
                self.sfx(SFX_ERROR);
            }
        } else if sl.id.food() > 0 {
            if self.energy >= MAX_E {
                self.toast("You're not hungry right now.");
                return;
            }
            let f = sl.id.food();
            self.energy = (self.energy + f).min(MAX_E);
            let (px, py) = (self.px, self.py);
            self.float_text(format!("+{f} ENERGY"), px, py - 20.0, crate::math::Color::hex(0x9df59d));
            self.toast(format!("Ate {}.", sl.id.name()));
            self.take_selected(1);
            self.sfx(SFX_EAT);
        }
    }

    fn use_tool(&mut self, id: ItemId, tx: i32, ty: i32, s: Option<Soil>, o: Option<Obj>) {
        let cost = match id {
            ItemId::Hoe | ItemId::Axe | ItemId::Pick => 2,
            ItemId::Can => 1,
            ItemId::Rod => 4,
            _ => 0,
        };
        if cost > 0 && self.energy < cost {
            self.toast("You're too exhausted. Eat something or sleep.");
            self.sfx(SFX_ERROR);
            return;
        }
        let idx = MapData::idx(tx, ty);
        let g = self.cur_map_ref().ground[idx];
        let cx = (tx * T + 8) as f32;
        let cy = (ty * T + 8) as f32;
        if id == ItemId::Rod {
            if g == G_WATER {
                self.energy = (self.energy - cost).max(0);
                self.start_fishing(tx, ty);
            } else {
                self.tool_t = 16;
                self.tool_id = Some(id);
                self.toast("Cast your rod into water.");
                self.sfx(SFX_ERROR);
            }
            return;
        }
        self.tool_t = 16;
        self.tool_id = Some(id);
        let mut used = false;
        match id {
            ItemId::Hoe => {
                if g == G_GRASS && self.cur_map != MapId::Quarry && o.is_none() && s.is_none() && !self.cur_map_ref().stat[idx] {
                    let rain = self.rain;
                    self.cur_map_mut().soil[idx] = Some(Soil { w: rain, c: None });
                    used = true;
                    self.sfx(SFX_TILL);
                    self.bits(cx, cy, crate::math::Color::hex(0x633045), 6, 1.4);
                    self.add_quest_progress("till_soil", 1);
                }
            }
            ItemId::Can => {
                if g == G_WATER {
                    self.can_water = self.can_max;
                    self.sfx(SFX_WATER);
                    self.toast("Watering can refilled.");
                    self.bits(cx, cy, crate::math::Color::hex(0x7cf7ff), 10, 1.4);
                } else if let Some(mut soil) = s {
                    if self.can_water <= 0 {
                        self.toast("Your can is empty. Refill it at water.");
                        self.sfx(SFX_ERROR);
                    } else {
                        self.can_water -= 1;
                        soil.w = true;
                        self.cur_map_mut().soil[idx] = Some(soil);
                        used = true;
                        self.sfx(SFX_WATER);
                        self.bits(cx, cy, crate::math::Color::hex(0x00e5ff), 8, 0.8);
                    }
                }
            }
            ItemId::Axe => {
                if let Some(mut obj) = o {
                    if obj.kind == ObjKind::Tree {
                        obj.hp -= 1;
                        obj.shake = 14;
                        used = true;
                        self.sfx(SFX_CHOP);
                        self.bits(cx, cy, crate::math::Color::hex(0xb06478), 5, 1.4);
                        if obj.hp <= 0 {
                            self.cur_map_mut().obj[idx] = None;
                            self.sfx(SFX_FALL);
                            self.bits(cx, cy - 12.0, crate::math::Color::hex(0x3ec7a5), 16, 2.0);
                            let qty = 5 + self.rng.range_i32(4);
                            self.give(ItemId::Wood, qty);
                        } else {
                            self.cur_map_mut().obj[idx] = Some(obj);
                        }
                    } else if obj.kind == ObjKind::Twig {
                        self.cur_map_mut().obj[idx] = None;
                        used = true;
                        self.sfx(SFX_CHOP);
                        self.bits(cx, cy, crate::math::Color::hex(0xb8717c), 6, 1.4);
                        self.give(ItemId::Wood, 1);
                    }
                }
            }
            ItemId::Pick => {
                if let Some(obj) = o {
                    if obj.kind == ObjKind::Rock {
                        self.cur_map_mut().obj[idx] = None;
                        used = true;
                        self.sfx(SFX_PICK);
                        self.bits(cx, cy, crate::math::Color::hex(0xc99ab5), 8, 1.4);
                        let q = if self.rng.next_f32() < 0.3 { 2 } else { 1 };
                        self.give(ItemId::Stone, q);
                    } else if obj.kind == ObjKind::Crystal {
                        self.cur_map_mut().obj[idx] = None;
                        used = true;
                        self.sfx(SFX_PICK);
                        self.bits(cx, cy, crate::math::Color::hex(0x00e5ff), 12, 1.8);
                        self.give(ItemId::Crystal, 1);
                        if self.rng.next_f32() < 0.4 { self.give(ItemId::Stone, 1); }
                    }
                } else if let Some(soil) = s {
                    if soil.c.is_none() {
                        self.cur_map_mut().soil[idx] = None;
                        used = true;
                        self.sfx(SFX_TILL);
                    }
                }
            }
            _ => {}
        }
        if used { self.energy = (self.energy - cost).max(0); }
    }

    fn pick_fish(&mut self) -> FishId {
        let mut total = 0.0f32;
        for f in FishId::ALL {
            let w = if self.cur_map == MapId::Beach && matches!(f, FishId::Bass | FishId::Trout) { f.weight() * 2.5 } else { f.weight() };
            total += w;
        }
        let mut r = self.rng.next_f32() * total;
        for f in FishId::ALL {
            let w = if self.cur_map == MapId::Beach && matches!(f, FishId::Bass | FishId::Trout) { f.weight() * 2.5 } else { f.weight() };
            r -= w;
            if r <= 0.0 { return f; }
        }
        FishId::Carp
    }

    fn start_fishing(&mut self, tx: i32, ty: i32) {
        self.face_toward(tx, ty);
        let d = DIRS[self.pdir];
        let (mut bx, mut by) = (tx, ty);
        if in_bounds(tx + d.0, ty + d.1) && self.cur_map_ref().ground[MapData::idx(tx + d.0, ty + d.1)] == G_WATER {
            bx = tx + d.0;
            by = ty + d.1;
        }
        let wait = 85 + self.rng.range_i32(145);
        self.fish_state = Some(FishState {
            phase: FishPhase::Cast,
            t: 18,
            bob_x: (bx * T + 8) as f32,
            bob_y: (by * T + 8) as f32,
            wait,
            bite_t: 0,
            fish_id: FishId::Carp,
            bar_y: 60.0,
            bar_v: 0.0,
            fish_y: 50.0,
            fish_target: 35.0,
            progress: 0.3,
            holding: false,
        });
        self.mode = Mode::Fishing;
        self.sfx(SFX_CAST);
    }

    fn end_fishing(&mut self, msg: Option<&str>) {
        if let Some(m) = msg { self.toast(m); }
        self.fish_state = None;
        self.mode = Mode::Play;
    }

    fn update_fishing(&mut self) {
        if (self.pressed & K_ESC) != 0 { self.end_fishing(None); return; }
        let p_use = (self.pressed & K_USE) != 0;
        let up_held = (self.keys & K_USE) != 0;

        let mut phase_event = 0u8;
        let mut bob_pos = (0.0, 0.0);
        let mut caught_fish: Option<FishId> = None;

        if let Some(fs) = self.fish_state.as_mut() {
            fs.t += 1;
            bob_pos = (fs.bob_x, fs.bob_y);
            match fs.phase {
                FishPhase::Cast => {
                    if fs.t >= 30 {
                        fs.phase = FishPhase::Wait;
                        fs.t = 0;
                        phase_event = 1;
                    }
                }
                FishPhase::Wait => {
                    if p_use {
                        phase_event = 2;
                    } else if fs.t >= fs.wait {
                        fs.phase = FishPhase::Bite;
                        fs.t = 0;
                        fs.bite_t = 80;
                        phase_event = 3;
                    }
                }
                FishPhase::Bite => {
                    fs.bite_t -= 1;
                    if p_use {
                        fs.phase = FishPhase::Reel;
                        fs.t = 0;
                        fs.bar_y = 58.0;
                        fs.bar_v = 0.0;
                        fs.fish_y = 52.0;
                        fs.fish_target = (20 + self.rng.range_i32(50)) as f32;
                        fs.progress = 0.32;
                        phase_event = 4;
                    } else if fs.bite_t <= 0 {
                        phase_event = 5;
                    }
                }
                FishPhase::Reel => {
                    let up = up_held || fs.holding;
                    const TRACK: f32 = 88.0;
                    const BAR_H: f32 = 22.0;
                    fs.bar_v += if up { -0.18 } else { 0.14 };
                    fs.bar_v = clamp_f32(fs.bar_v, -2.2, 2.2);
                    fs.bar_y += fs.bar_v;
                    if fs.bar_y < 0.0 { fs.bar_y = 0.0; fs.bar_v = (fs.bar_v * -0.2).max(0.0); }
                    if fs.bar_y > TRACK - BAR_H { fs.bar_y = TRACK - BAR_H; fs.bar_v = (fs.bar_v * -0.2).min(0.0); }

                    if self.rng.next_f32() < fs.fish_id.erratic() || (fs.fish_y - fs.fish_target).abs() < 2.0 {
                        fs.fish_target = (4 + self.rng.range_i32((TRACK - 14.0) as i32)) as f32;
                    }
                    let diff = fs.fish_target - fs.fish_y;
                    fs.fish_y += clamp_f32(diff * 0.08, -fs.fish_id.speed(), fs.fish_id.speed());
                    fs.fish_y = clamp_f32(fs.fish_y, 2.0, TRACK - 8.0);

                    let inside = fs.fish_y + 3.0 >= fs.bar_y && fs.fish_y + 3.0 <= fs.bar_y + BAR_H;
                    fs.progress = clamp_f32(fs.progress + if inside { 0.0085 } else { -0.0055 }, 0.0, 1.0);
                    if fs.progress >= 1.0 {
                        caught_fish = Some(fs.fish_id);
                        phase_event = 6;
                    } else if fs.progress <= 0.0 {
                        phase_event = 7;
                    }
                }
            }
        }
        match phase_event {
            1 => self.bits(bob_pos.0, bob_pos.1, crate::math::Color::hex(0xbfe6ff), 8, 1.0),
            2 => { self.sfx(SFX_MISS); self.end_fishing(Some("Reeled in too early.")); }
            3 => {
                let fid = self.pick_fish();
                if let Some(fs) = self.fish_state.as_mut() { fs.fish_id = fid; }
                self.sfx(SFX_BITE);
                self.bits(bob_pos.0, bob_pos.1, crate::math::Color::hex(0xffffff), 10, 1.4);
            }
            4 => self.sfx(SFX_SELECT),
            5 => { self.sfx(SFX_MISS); self.end_fishing(Some("The fish got away...")); }
            6 => {
                if let Some(fid) = caught_fish {
                    let name = fid.item().name();
                    if self.give(fid.item(), 1) {
                        self.toast(format!("Caught a {name}!"));
                        let (px, py) = (self.px, self.py);
                        self.float_text(format!("CAUGHT {name}!"), px, py - 26.0, crate::math::Color::hex(0xffe066));
                        self.add_quest_progress("first_catch", 1);
                    }
                    self.bits(bob_pos.0, bob_pos.1, fid.col(), 12, 1.8);
                    self.sfx(SFX_CATCH);
                }
                self.end_fishing(None);
            }
            7 => { self.sfx(SFX_MISS); self.end_fishing(Some("The fish escaped!")); }
            _ => {}
        }
    }

    pub fn go_to_bed(&mut self, out: bool) {
        self.passed_out = out;
        self.penalty = 0;
        if out {
            self.penalty = ((self.gold as f32 * 0.1).floor() as i32).min(1000);
            self.gold -= self.penalty;
        }
        let mut lines: Vec<SummaryLine> = Vec::new();
        for &(id, n) in &self.shipped {
            if let Some(l) = lines.iter_mut().find(|l| l.id == id) {
                l.n += n;
                l.g += id.sell() * n;
            } else {
                lines.push(SummaryLine { id, n, g: id.sell() * n });
            }
        }
        let total: i32 = lines.iter().map(|l| l.g).sum();
        self.gold += total;
        if total > 0 { self.add_quest_progress("ship_gold", total); }
        self.summary = Some(Summary { day: self.day, lines, total });
        self.mode = Mode::Summary;
        self.sfx(SFX_SLEEP);
    }

    pub fn start_new_day(&mut self) {
        self.day += 1;
        self.time = 360;
        self.time_acc = 0;
        self.energy = if self.passed_out { MAX_E / 2 } else { MAX_E };
        let was_rain = self.rain;
        self.rain = self.day > 2 && self.rng.next_f32() < if was_rain { 0.35 } else { 0.2 };
        let rain = self.rain;
        for m in &mut self.maps {
            for s in m.soil.iter_mut().flatten() {
                if s.w {
                    if let Some(c) = s.c.as_mut() { c.d += 1; }
                }
                s.w = rain;
            }
            let mut n = if m.id == MapId::Farm { 3 + self.rng.range_i32(5) } else { 3 + self.rng.range_i32(4) };
            for _ in 0..160 {
                if n <= 0 { break; }
                let x = 2 + self.rng.range_i32(MW as i32 - 4);
                let y = 2 + self.rng.range_i32(MH as i32 - 4);
                if !m.can_place_obj(x, y) { continue; }
                let idx = MapData::idx(x, y);
                let r = self.rng.next_f32();
                match m.id {
                    MapId::Farm => { m.obj[idx] = Some(Obj { kind: if r < 0.8 { ObjKind::Weed } else { ObjKind::Twig }, hp: 1, v: 0, shake: 0 }); }
                    MapId::Beach if m.ground[idx] == G_SAND => { m.obj[idx] = Some(Obj { kind: ObjKind::Shell, hp: 1, v: 0, shake: 0 }); }
                    MapId::Woods => { m.obj[idx] = Some(Obj { kind: if r < 0.65 { ObjKind::Shroom } else { ObjKind::Twig }, hp: 1, v: 0, shake: 0 }); }
                    MapId::Quarry => { m.obj[idx] = Some(Obj { kind: if r < 0.5 { ObjKind::Crystal } else { ObjKind::Rock }, hp: 1, v: 0, shake: 0 }); }
                    _ => continue,
                }
                n -= 1;
            }
        }
        self.shipped.clear();
        self.place_player_at_door();
        self.scarlett.talked_today = false;
        self.scarlett.gifted_today = false;
        self.place_scarlett_for_schedule();
        self.parts.clear();
        self.mode = Mode::Play;
        self.mark_save(false);
        self.sfx(SFX_MORNING);
        if self.rain {
            self.toast("It's raining today. Your crops are watered!");
        } else {
            self.toast("Good morning! Game saved.");
        }
        if self.passed_out {
            self.toast(format!("You passed out and lost {}G.", self.penalty));
        }
    }

    pub fn update_camera(&mut self) {
        self.cam_x = (self.px - VW as f32 * 0.5).clamp(0.0, (MW as i32 * T - VW as i32) as f32).round() as i32;
        self.cam_y = (self.py - 8.0 - VH as f32 * 0.5).clamp(0.0, (MH as i32 * T - VH as i32) as f32).round() as i32;
    }

    pub fn click(&mut self, x: f32, y: f32) {
        match self.mode {
            Mode::Title => { self.pressed |= K_USE; }
            Mode::Summary => { self.start_new_day(); }
            Mode::Char => {
                const CX: f32 = 68.0; const CY: f32 = 24.0; const CW: f32 = 264.0; const CH: f32 = 192.0;
                if x < CX || x > CX + CW || y < CY || y > CY + CH { self.finish_char(); return; }
                let by = CY + CH - 24.0;
                if y >= by && y < by + 16.0 {
                    if x >= CX + 14.0 && x <= CX + 86.0 { self.random_char(); return; }
                    if x >= CX + CW - 110.0 && x <= CX + CW - 14.0 { self.finish_char(); return; }
                }
                let rx = CX + 100.0;
                for i in 0..CHAR_ROW_LABELS.len() {
                    let ry = CY + 26.0 + i as f32 * 19.0;
                    if y >= ry && y < ry + 16.0 && x >= rx {
                        self.char_sel = i;
                        let mut st = self.char_style;
                        st.step(i, if x < rx + 76.0 { -1 } else { 1 });
                        self.rebuild_player_sprites(st);
                        self.sfx(SFX_SELECT);
                    }
                }
            }
            Mode::Saves => {
                const SX: f32 = 70.0; const SY: f32 = 38.0; const SW: f32 = 260.0; const SH: f32 = 164.0;
                if x < SX || x > SX + SW || y < SY || y > SY + SH {
                    self.mode = if self.has_any_save() || self.day > 1 { Mode::Play } else { Mode::Title };
                    return;
                }
                for i in 0..SLOT_COUNT {
                    let ry = SY + 24.0 + i as f32 * 36.0;
                    if y >= ry && y < ry + 32.0 {
                        self.save_sel = i;
                        let slot = i + 1;
                        if self.slot_exists[i] && x >= SX + SW - 36.0 && x <= SX + SW - 8.0 {
                            self.request_delete_slot = Some(slot);
                            self.sfx(SFX_SELECT);
                        } else {
                            self.open_or_create_slot(slot);
                        }
                        return;
                    }
                }
            }
            Mode::Fishing => {
                if let Some(fs) = self.fish_state.as_mut() {
                    if fs.phase == FishPhase::Reel { fs.holding = true; }
                    else { self.pressed |= K_USE; }
                }
            }
            Mode::Npc => {
                const NX: f32 = 18.0; const NY: f32 = 158.0; const NW: f32 = 364.0; const NH: f32 = 76.0;
                if x < NX || x > NX + NW || y < NY || y > NY + NH { self.mode = Mode::Play; self.sfx(SFX_SELECT); return; }
                let acts = self.npc_actions();
                let by = NY + NH - 17.0;
                let mut bx = NX + 68.0;
                for (i, (code, label)) in acts.iter().enumerate() {
                    let bw = (label.len() as f32 * 4.0 + 14.0).max(40.0);
                    if x >= bx && x <= bx + bw && y >= by && y <= by + 13.0 {
                        self.npc_sel = i;
                        self.run_npc_action(*code);
                        return;
                    }
                    bx += bw + 6.0;
                }
            }
            Mode::Dialog => {
                let py = VH as f32 - 64.0;
                if y >= py + 22.0 && y < py + 34.0 {
                    if x < VW as f32 * 0.5 { self.go_to_bed(false); } else { self.mode = Mode::Play; }
                }
            }
            Mode::Shop => {
                const SX: f32 = 90.0; const SY: f32 = 24.0; const SW: f32 = 220.0; const SH: f32 = 184.0;
                if x < SX || x > SX + SW || y < SY || y > SY + SH { self.mode = Mode::Play; return; }
                let list = self.shop_list();
                let i = ((y - SY - 22.0) / 18.0).floor() as i32;
                if i >= 0 && (i as usize) < list.len() {
                    self.shop_sel = i as usize;
                    let item = list[i as usize].clone();
                    self.buy(&item, 1);
                }
            }
            Mode::Quests => {
                const QX: f32 = 64.0; const QY: f32 = 18.0; const QW: f32 = 272.0; const QH: f32 = 204.0;
                if x < QX || x > QX + QW || y < QY || y > QY + QH { self.mode = Mode::Play; return; }
                let i = ((y - QY - 22.0) / 19.0).floor() as i32;
                if i >= 0 && (i as usize) < QUEST_DEFS.len() {
                    self.quest_sel = i as usize;
                    self.claim_quest(i as usize);
                }
            }
            Mode::Play => {
                if x >= 6.0 && x <= 62.0 && y >= 22.0 && y <= 36.0 {
                    self.mode = Mode::Quests;
                    self.sfx(SFX_SELECT);
                    return;
                }
                let hb_x0 = (VW as f32 - SLOTS as f32 * 18.0) * 0.5;
                let hb_y0 = VH as f32 - 20.0;
                if y >= hb_y0 && y < hb_y0 + 18.0 {
                    let i = ((x - hb_x0) / 18.0).floor() as i32;
                    if i >= 0 && (i as usize) < SLOTS {
                        self.sel = i as usize;
                        self.sfx(SFX_SELECT);
                        return;
                    }
                }
                let wx = x + self.cam_x as f32;
                let wy = y + self.cam_y as f32;
                if self.scarlett.map == self.cur_map {
                    let dp = (self.scarlett.x - self.px).hypot(self.scarlett.y - self.py);
                    if dp <= 36.0 && wx >= self.scarlett.x - 10.0 && wx <= self.scarlett.x + 10.0 && wy >= self.scarlett.y - 20.0 && wy <= self.scarlett.y + 4.0 {
                        let (stx, sty) = ((self.scarlett.x / T as f32).floor() as i32, ((self.scarlett.y - 3.0) / T as f32).floor() as i32);
                        self.face_toward(stx, sty);
                        self.open_scarlett_dialog();
                        return;
                    }
                }
                let tx = (wx / T as f32).floor() as i32;
                let ty = (wy / T as f32).floor() as i32;
                let (ptx, pty) = self.player_tile();
                if (tx - ptx).abs() <= 1 && (ty - pty).abs() <= 1 && !(tx == ptx && ty == pty) {
                    self.face_toward(tx, ty);
                    self.do_action(tx, ty);
                }
            }
        }
    }

    pub fn random_char(&mut self) {
        let st = CharStyle {
            skin: self.rng.range_usize(CHAR_SKIN.len()),
            style: self.rng.range_usize(CHAR_STYLES.len()),
            hair: self.rng.range_usize(CHAR_HAIR.len()),
            shirt: self.rng.range_usize(CHAR_SHIRT.len()),
            trim: self.rng.range_usize(CHAR_TRIM.len()),
            pants: self.rng.range_usize(CHAR_PANTS.len()),
            shoes: self.rng.range_usize(CHAR_SHOES.len()),
        };
        self.rebuild_player_sprites(st);
        self.sfx(SFX_SELECT);
    }

    pub fn finish_char(&mut self) {
        self.mark_save(true);
        self.mode = Mode::Play;
        if self.char_from_new {
            self.char_from_new = false;
            self.toast("Welcome to Night Scape!");
        } else {
            self.toast(format!("Style saved to Slot {}.", self.active_slot));
        }
        self.sfx(SFX_COIN);
    }

    pub fn open_or_create_slot(&mut self, slot: usize) {
        let slot = slot.clamp(1, SLOT_COUNT);
        if self.slot_exists[slot - 1] {
            self.request_load_slot = Some(slot);
        } else {
            self.new_game(slot, false);
            self.char_from_new = true;
            self.char_sel = 0;
            self.mode = Mode::Char;
            self.sfx(SFX_SELECT);
        }
    }

    pub fn step(&mut self) {
        self.tick = self.tick.wrapping_add(1);
        if self.save_flash > 0 { self.save_flash -= 1; }
        self.update_parts();

        let p = self.pressed;
        let p_use = (p & K_USE) != 0;
        let p_up = (p & K_UP) != 0;
        let p_down = (p & K_DOWN) != 0;
        let p_left = (p & K_LEFT) != 0;
        let p_right = (p & K_RIGHT) != 0;
        let p_esc = (p & K_ESC) != 0;

        match self.mode {
            Mode::Title => {
                self.update_scarlett();
                if (p & K_L) != 0 {
                    self.save_sel = self.active_slot.saturating_sub(1);
                    self.mode = Mode::Saves;
                    self.sfx(SFX_SELECT);
                } else if p_use {
                    if let Some(idx) = self.slot_exists.iter().position(|&e| e) {
                        self.request_load_slot = Some(idx + 1);
                    } else {
                        self.new_game(1, false);
                        self.char_from_new = true;
                        self.char_sel = 0;
                        self.mode = Mode::Char;
                        self.sfx(SFX_SELECT);
                    }
                } else if (p & K_N) != 0 {
                    self.new_game(1, false);
                    self.char_from_new = true;
                    self.char_sel = 0;
                    self.mode = Mode::Char;
                    self.sfx(SFX_SELECT);
                }
            }
            Mode::Char => {
                if p_up { self.char_sel = (self.char_sel + CHAR_ROW_LABELS.len() - 1) % CHAR_ROW_LABELS.len(); self.sfx(SFX_SELECT); }
                if p_down { self.char_sel = (self.char_sel + 1) % CHAR_ROW_LABELS.len(); self.sfx(SFX_SELECT); }
                if p_left { let mut s = self.char_style; s.step(self.char_sel, -1); self.rebuild_player_sprites(s); self.sfx(SFX_SELECT); }
                if p_right { let mut s = self.char_style; s.step(self.char_sel, 1); self.rebuild_player_sprites(s); self.sfx(SFX_SELECT); }
                if (p & K_R) != 0 { self.random_char(); }
                if p_esc || (p & K_U) != 0 || p_use { self.finish_char(); }
            }
            Mode::Saves => {
                if p_up { self.save_sel = (self.save_sel + SLOT_COUNT - 1) % SLOT_COUNT; self.sfx(SFX_SELECT); }
                if p_down { self.save_sel = (self.save_sel + 1) % SLOT_COUNT; self.sfx(SFX_SELECT); }
                if p_esc || (p & K_L) != 0 { self.mode = Mode::Play; self.sfx(SFX_SELECT); }
                else if p_use { self.open_or_create_slot(self.save_sel + 1); }
            }
            Mode::Summary => {
                if p_use { self.start_new_day(); }
            }
            Mode::Fishing => {
                self.update_fishing();
                self.update_bugs();
                self.tick_clock();
                self.update_toasts();
            }
            Mode::Npc => {
                let acts = self.npc_actions();
                if !acts.is_empty() {
                    self.npc_sel = self.npc_sel.min(acts.len() - 1);
                    if p_left { self.npc_sel = (self.npc_sel + acts.len() - 1) % acts.len(); self.sfx(SFX_SELECT); }
                    if p_right { self.npc_sel = (self.npc_sel + 1) % acts.len(); self.sfx(SFX_SELECT); }
                    if p_esc || (p & K_X) != 0 { self.mode = Mode::Play; self.sfx(SFX_SELECT); }
                    else if p_use { self.run_npc_action(acts[self.npc_sel].0); }
                }
                self.update_toasts();
            }
            Mode::Dialog => {
                if p_left || p_right { self.dlg_sel ^= 1; self.sfx(SFX_SELECT); }
                if (p & K_Y) != 0 { self.go_to_bed(false); }
                else if (p & K_N) != 0 || p_esc { self.mode = Mode::Play; }
                else if p_use {
                    if self.dlg_sel == 0 { self.go_to_bed(false); } else { self.mode = Mode::Play; }
                }
            }
            Mode::Shop => {
                let list = self.shop_list();
                if p_up { self.shop_sel = (self.shop_sel + list.len() - 1) % list.len(); self.sfx(SFX_SELECT); }
                if p_down { self.shop_sel = (self.shop_sel + 1) % list.len(); self.sfx(SFX_SELECT); }
                self.shop_sel = self.shop_sel.min(list.len() - 1);
                if p_esc || (p & K_X) != 0 { self.mode = Mode::Play; }
                else if p_use {
                    let qty = if (self.keys & K_SHIFT) != 0 { 5 } else { 1 };
                    let item = list[self.shop_sel].clone();
                    self.buy(&item, qty);
                }
            }
            Mode::Quests => {
                if p_up { self.quest_sel = (self.quest_sel + QUEST_DEFS.len() - 1) % QUEST_DEFS.len(); self.sfx(SFX_SELECT); }
                if p_down { self.quest_sel = (self.quest_sel + 1) % QUEST_DEFS.len(); self.sfx(SFX_SELECT); }
                if p_esc || (p & K_J) != 0 || (p & K_X) != 0 { self.mode = Mode::Play; self.sfx(SFX_SELECT); }
                else if p_use { self.claim_quest(self.quest_sel); }
            }
            Mode::Play => {
                if (p & K_J) != 0 { self.mode = Mode::Quests; self.sfx(SFX_SELECT); self.pressed = 0; return; }
                if (p & K_L) != 0 { self.save_sel = self.active_slot.saturating_sub(1); self.mode = Mode::Saves; self.sfx(SFX_SELECT); self.pressed = 0; return; }
                if (p & K_U) != 0 { self.char_from_new = false; self.char_sel = 0; self.mode = Mode::Char; self.sfx(SFX_SELECT); self.pressed = 0; return; }
                if (p & K_K) != 0 { self.mark_save(true); self.sfx(SFX_SELECT); }
                self.auto_save_acc += 1;
                if self.auto_save_acc >= 1800 { self.auto_save_acc = 0; self.mark_save(false); }
                if (p & K_Q) != 0 { self.sel = (self.sel + SLOTS - 1) % SLOTS; self.sfx(SFX_SELECT); }
                if (p & K_E) != 0 { self.sel = (self.sel + 1) % SLOTS; self.sfx(SFX_SELECT); }

                if self.tool_t > 0 { self.tool_t -= 1; }
                let (mut dx, mut dy) = (0i32, 0i32);
                if self.tool_t == 0 {
                    dx = ((self.keys & K_RIGHT) != 0) as i32 - ((self.keys & K_LEFT) != 0) as i32;
                    dy = ((self.keys & K_DOWN) != 0) as i32 - ((self.keys & K_UP) != 0) as i32;
                }
                self.pmoving = dx != 0 || dy != 0;
                if self.pmoving {
                    if dx != 0 { self.pdir = if dx > 0 { 3 } else { 2 }; }
                    else { self.pdir = if dy > 0 { 0 } else { 1 }; }
                    let sp = if dx != 0 && dy != 0 { 1.3 / std::f32::consts::SQRT_2 } else { 1.3 };
                    let nx = self.px + dx as f32 * sp;
                    if !self.blocked(nx, self.py) { self.px = nx; }
                    let ny = self.py + dy as f32 * sp;
                    if !self.blocked(self.px, ny) { self.py = ny; }
                    self.panim += 1;
                    let (ptx, pty) = self.player_tile();
                    if let Some(ex) = map_exits(self.cur_map).iter().find(|e| ptx >= e.x0 && ptx <= e.x1 && pty >= e.y0 && pty <= e.y1) {
                        self.switch_map(ex.to, ex.tx, ex.ty, ex.dir);
                        self.pressed = 0;
                        return;
                    }
                } else {
                    self.panim = 0;
                }
                if p_use {
                    let (tx, ty) = self.target_tile();
                    self.do_action(tx, ty);
                }
                for o in self.cur_map_mut().obj.iter_mut().flatten() {
                    if o.shake > 0 { o.shake -= 1; }
                }
                self.tick_clock();
                self.update_scarlett();
                self.update_camera();
                self.update_toasts();
                self.update_bugs();
            }
        }
        self.pressed = 0;
    }

    fn tick_clock(&mut self) {
        self.time_acc += 1;
        if self.time_acc >= 210 {
            self.time_acc = 0;
            self.time += 10;
            if self.time == 1440 { self.toast("It's getting very late. Head to bed!"); }
            if self.time >= 1560 {
                self.fish_state = None;
                self.toast("You passed out from exhaustion...");
                self.go_to_bed(true);
            }
        }
    }

    fn update_parts(&mut self) {
        for p in &mut self.parts {
            p.x += p.vx;
            p.y += p.vy;
            p.vy += p.g;
            p.life -= 1;
        }
        self.parts.retain(|p| p.life > 0);
    }

    fn update_toasts(&mut self) {
        for t in &mut self.toasts { t.life -= 1; }
        self.toasts.retain(|t| t.life > 0);
    }

    fn update_bugs(&mut self) {
        for b in &mut self.bugs {
            b.t = b.t.wrapping_add(1);
            b.vx = clamp_f32(b.vx + (self.rng.next_f32() - 0.5) * 0.1, -0.5, 0.5);
            b.vy = clamp_f32(b.vy + (self.rng.next_f32() - 0.5) * 0.1, -0.4, 0.4);
            b.x += b.vx;
            b.y += b.vy;
            if b.x < 40.0 || b.x > (MW as i32 * T - 40) as f32 { b.vx = -b.vx; }
            if b.y < 40.0 || b.y > (MH as i32 * T - 40) as f32 { b.vy = -b.vy; }
        }
    }

    // Compact zero-dependency save format (text line-based, instant parse!)
    pub fn serialize_save(&self) -> String {
        let mut s = String::with_capacity(2048);
        s.push_str("NS2\n");
        let c = self.char_style;
        s.push_str(&format!(
            "H {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {}\n",
            self.cur_map.slug(), self.px, self.py, self.pdir,
            self.day, self.time, self.time_acc, self.gold, self.sel,
            self.can_max, self.can_water, self.rain as u8, self.energy,
            c.skin, c.style, c.hair, c.shirt, c.trim, c.pants, c.shoes,
            self.scarlett.pts, self.scarlett.talked_today as u8, self.scarlett.gifted_today as u8
        ));
        s.push_str(&format!(
            "SC {} {} {} {}\n",
            self.scarlett.gifts_count, self.scarlett.met as u8, self.scarlett.reward3 as u8, self.scarlett.reward5 as u8
        ));
        s.push_str("I");
        for sl in &self.inv {
            match sl {
                Some(it) => s.push_str(&format!(" {}:{}", it.id.slug(), it.n)),
                None => s.push_str(" _"),
            }
        }
        s.push('\n');
        s.push_str("Q");
        for q in &self.quests {
            s.push_str(&format!(" {}:{}:{}", q.p, q.done as u8, q.claimed as u8));
        }
        s.push('\n');
        s.push_str("SH");
        for (id, n) in &self.shipped {
            s.push_str(&format!(" {}:{}", id.slug(), n));
        }
        s.push('\n');
        for m in &self.maps {
            s.push_str(&format!("M {}\n", m.id.slug()));
            for y in 0..MH as i32 {
                for x in 0..MW as i32 {
                    let idx = MapData::idx(x, y);
                    if let Some(o) = m.obj[idx] {
                        s.push_str(&format!("O {} {} {} {} {}\n", x, y, o.kind.code(), o.hp, o.v));
                    }
                    if let Some(sl) = m.soil[idx] {
                        if let Some(cr) = sl.c {
                            s.push_str(&format!("S {} {} {} {} {}\n", x, y, sl.w as u8, cr.id.slug(), cr.d));
                        } else {
                            s.push_str(&format!("S {} {} {} _ 0\n", x, y, sl.w as u8));
                        }
                    }
                }
            }
        }
        s
    }

    pub fn deserialize_save(&mut self, slot: usize, data: &str) -> bool {
        let mut lines = data.lines();
        if lines.next() != Some("NS2") { return false; }
        let mut maps = Self::build_all_maps(&mut self.rng);
        for m in &mut maps { m.obj.fill(None); m.soil.fill(None); }
        let mut cur_m: usize = 0;

        for line in lines {
            let parts: Vec<&str> = line.split_whitespace().collect();
            if parts.is_empty() { continue; }
            match parts[0] {
                "H" if parts.len() >= 24 => {
                    self.cur_map = MapId::from_slug(parts[1]);
                    self.px = parts[2].parse().unwrap_or(self.px);
                    self.py = parts[3].parse().unwrap_or(self.py);
                    self.pdir = parts[4].parse().unwrap_or(0).min(3);
                    self.day = parts[5].parse().unwrap_or(1);
                    self.time = parts[6].parse().unwrap_or(360);
                    self.time_acc = parts[7].parse().unwrap_or(0);
                    self.gold = parts[8].parse().unwrap_or(500);
                    self.sel = parts[9].parse::<usize>().unwrap_or(0).min(SLOTS - 1);
                    self.can_max = parts[10].parse().unwrap_or(40);
                    self.can_water = parts[11].parse().unwrap_or(40);
                    self.rain = parts[12] == "1";
                    self.energy = parts[13].parse().unwrap_or(MAX_E);
                    let st = CharStyle {
                        skin: parts[14].parse().unwrap_or(0),
                        style: parts[15].parse().unwrap_or(0),
                        hair: parts[16].parse().unwrap_or(0),
                        shirt: parts[17].parse().unwrap_or(0),
                        trim: parts[18].parse().unwrap_or(0),
                        pants: parts[19].parse().unwrap_or(0),
                        shoes: parts[20].parse().unwrap_or(0),
                    };
                    self.rebuild_player_sprites(st);
                    self.scarlett = Scarlett::default();
                    self.scarlett.pts = clamp_i32(parts[21].parse().unwrap_or(0), 0, SCARLETT_MAX_PTS);
                    self.scarlett.talked_today = parts[22] == "1";
                    self.scarlett.gifted_today = parts[23] == "1";
                }
                "SC" if parts.len() >= 5 => {
                    self.scarlett.gifts_count = parts[1].parse().unwrap_or(0);
                    self.scarlett.met = parts[2] == "1";
                    self.scarlett.reward3 = parts[3] == "1";
                    self.scarlett.reward5 = parts[4] == "1";
                }
                "I" => {
                    self.inv = [None; SLOTS];
                    for (i, tok) in parts[1..].iter().enumerate().take(SLOTS) {
                        if *tok != "_" {
                            let mut kv = tok.split(':');
                            if let (Some(id_s), Some(n_s)) = (kv.next(), kv.next()) {
                                if let Some(id) = ItemId::from_slug(id_s) {
                                    self.inv[i] = Some(InvSlot { id, n: n_s.parse().unwrap_or(1) });
                                }
                            }
                        }
                    }
                }
                "Q" => {
                    self.quests = [QuestState::default(); 9];
                    for (i, tok) in parts[1..].iter().enumerate().take(9) {
                        let mut kv = tok.split(':');
                        if let (Some(p_s), Some(d_s), Some(c_s)) = (kv.next(), kv.next(), kv.next()) {
                            self.quests[i] = QuestState {
                                p: p_s.parse().unwrap_or(0),
                                done: d_s == "1",
                                claimed: c_s == "1",
                            };
                        }
                    }
                }
                "SH" => {
                    self.shipped.clear();
                    for tok in &parts[1..] {
                        let mut kv = tok.split(':');
                        if let (Some(id_s), Some(n_s)) = (kv.next(), kv.next()) {
                            if let Some(id) = ItemId::from_slug(id_s) {
                                self.shipped.push((id, n_s.parse().unwrap_or(1)));
                            }
                        }
                    }
                }
                "M" if parts.len() >= 2 => {
                    cur_m = MapId::from_slug(parts[1]) as usize;
                }
                "O" if parts.len() >= 6 => {
                    let x: i32 = parts[1].parse().unwrap_or(-1);
                    let y: i32 = parts[2].parse().unwrap_or(-1);
                    let kind_c: u8 = parts[3].parse().unwrap_or(0);
                    let hp: i32 = parts[4].parse().unwrap_or(1);
                    let v: usize = parts[5].parse().unwrap_or(0);
                    if in_bounds(x, y) {
                        if let Some(kind) = ObjKind::from_code(kind_c) {
                            maps[cur_m].obj[MapData::idx(x, y)] = Some(Obj { kind, hp, v, shake: 0 });
                        }
                    }
                }
                "S" if parts.len() >= 6 => {
                    let x: i32 = parts[1].parse().unwrap_or(-1);
                    let y: i32 = parts[2].parse().unwrap_or(-1);
                    let w = parts[3] == "1";
                    let crop = if parts[4] == "_" {
                        None
                    } else {
                        CropId::from_slug(parts[4]).map(|id| Crop { id, d: parts[5].parse().unwrap_or(0) })
                    };
                    if in_bounds(x, y) {
                        maps[cur_m].soil[MapData::idx(x, y)] = Some(Soil { w, c: crop });
                    }
                }
                _ => {}
            }
        }
        self.maps = maps;
        self.active_slot = slot.clamp(1, SLOT_COUNT);
        self.fish_state = None;
        self.npc_dialog = None;
        self.place_scarlett_for_schedule();
        self.update_camera();
        self.sync_current_slot_meta();
        true
    }

    pub fn sync_current_slot_meta(&mut self) {
        let i = self.active_slot.saturating_sub(1);
        if i < SLOT_COUNT {
            self.slot_exists[i] = true;
            self.slot_meta[i] = Some(SlotMeta {
                slot: self.active_slot,
                day: self.day,
                time: self.time,
                gold: self.gold,
                map: self.cur_map,
                char_style: self.char_style,
                quests_done: self.quests.iter().filter(|q| q.claimed).count(),
            });
        }
    }

    pub fn set_slot_meta_from_save(&mut self, slot: usize, data: &str) {
        if slot == 0 || slot > SLOT_COUNT { return; }
        let mut lines = data.lines();
        if lines.next() != Some("NS2") { return; }
        let mut meta = SlotMeta {
            slot,
            day: 1,
            time: 360,
            gold: 500,
            map: MapId::Farm,
            char_style: CharStyle::default(),
            quests_done: 0,
        };
        for line in lines {
            let parts: Vec<&str> = line.split_whitespace().collect();
            if parts.first() == Some(&"H") && parts.len() >= 21 {
                meta.map = MapId::from_slug(parts[1]);
                meta.day = parts[5].parse().unwrap_or(1);
                meta.time = parts[6].parse().unwrap_or(360);
                meta.gold = parts[8].parse().unwrap_or(500);
                meta.char_style = CharStyle {
                    skin: parts[14].parse().unwrap_or(0),
                    style: parts[15].parse().unwrap_or(0),
                    hair: parts[16].parse().unwrap_or(0),
                    shirt: parts[17].parse().unwrap_or(0),
                    trim: parts[18].parse().unwrap_or(0),
                    pants: parts[19].parse().unwrap_or(0),
                    shoes: parts[20].parse().unwrap_or(0),
                }.sanitize();
            } else if parts.first() == Some(&"Q") {
                meta.quests_done = parts[1..].iter().filter(|t| t.ends_with(":1")).count();
                break;
            }
        }
        self.slot_exists[slot - 1] = true;
        self.slot_meta[slot - 1] = Some(meta);
    }
}
