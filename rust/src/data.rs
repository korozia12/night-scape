// Static game definitions matching Night Scape JS edition (4 maps, crops, fish, quests, char creator, Scarlett).

use crate::math::Color;

pub const VW: usize = 400;
pub const VH: usize = 240;
pub const T: i32 = 16;
pub const MW: usize = 40;
pub const MH: usize = 32;

pub const G_GRASS: u8 = 0;
pub const G_PATH: u8 = 1;
pub const G_WATER: u8 = 2;
pub const G_FOREST: u8 = 3;
pub const G_DOCK: u8 = 4;
pub const G_SAND: u8 = 5;

pub const HOUSE_X: i32 = 3;
pub const HOUSE_Y: i32 = 1;
pub const HOUSE_W: i32 = 6;
pub const HOUSE_H: i32 = 5;
pub const HOUSE_DOOR_X: i32 = 5;
pub const HOUSE_DOOR_Y: i32 = 5;

pub const SHOP_X: i32 = 27;
pub const SHOP_Y: i32 = 2;
pub const SHOP_W: i32 = 5;
pub const SHOP_H: i32 = 4;
pub const SHOP_DOOR_X: i32 = 29;
pub const SHOP_DOOR_Y: i32 = 5;

pub const BIN_X: i32 = 10;
pub const BIN_Y: i32 = 5;

pub const DOCK_X: i32 = 26;
pub const DOCK_Y: i32 = 22;
pub const DOCK_W: i32 = 5;
pub const DOCK_H: i32 = 2;

pub const FISH_SIGN_X: i32 = 25;
pub const FISH_SIGN_Y: i32 = 21;

pub const DIRS: [(i32, i32); 4] = [(0, 1), (0, -1), (-1, 0), (1, 0)]; // down, up, left, right
pub const DARK: Color = Color::hex(0x261138);
pub const MAX_E: i32 = 120;
pub const SLOTS: usize = 16;
pub const SLOT_COUNT: usize = 3;

// Audio SFX IDs pushed to the ring buffer for the host shell
pub const SFX_TILL: u8 = 1;
pub const SFX_WATER: u8 = 2;
pub const SFX_CHOP: u8 = 3;
pub const SFX_FALL: u8 = 4;
pub const SFX_PICK: u8 = 5;
pub const SFX_CUT: u8 = 6;
pub const SFX_PLANT: u8 = 7;
pub const SFX_HARVEST: u8 = 8;
pub const SFX_COIN: u8 = 9;
pub const SFX_SHIP: u8 = 10;
pub const SFX_EAT: u8 = 11;
pub const SFX_ERROR: u8 = 12;
pub const SFX_SELECT: u8 = 13;
pub const SFX_SLEEP: u8 = 14;
pub const SFX_MORNING: u8 = 15;
pub const SFX_CAST: u8 = 16;
pub const SFX_BITE: u8 = 17;
pub const SFX_CATCH: u8 = 18;
pub const SFX_MISS: u8 = 19;

// Input key bitmask (passed from WASM/native host)
pub const K_UP: u32 = 1 << 0;
pub const K_DOWN: u32 = 1 << 1;
pub const K_LEFT: u32 = 1 << 2;
pub const K_RIGHT: u32 = 1 << 3;
pub const K_USE: u32 = 1 << 4;
pub const K_ESC: u32 = 1 << 5;
pub const K_SHIFT: u32 = 1 << 6;
pub const K_J: u32 = 1 << 7;
pub const K_L: u32 = 1 << 8;
pub const K_U: u32 = 1 << 9;
pub const K_K: u32 = 1 << 10;
pub const K_Q: u32 = 1 << 11;
pub const K_E: u32 = 1 << 12;
pub const K_R: u32 = 1 << 13;
pub const K_Y: u32 = 1 << 14;
pub const K_N: u32 = 1 << 15;
pub const K_X: u32 = 1 << 16;

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum MapId {
    Farm = 0,
    Beach = 1,
    Woods = 2,
    Quarry = 3,
}

impl MapId {
    pub const ALL: [MapId; 4] = [MapId::Farm, MapId::Beach, MapId::Woods, MapId::Quarry];

    pub fn name(self) -> &'static str {
        match self {
            MapId::Farm => "VICE FARM",
            MapId::Beach => "VICE BEACH",
            MapId::Woods => "PALMETTO WOODS",
            MapId::Quarry => "NEON QUARRY",
        }
    }

    pub fn sub(self) -> &'static str {
        match self {
            MapId::Farm => "Home",
            MapId::Beach => "Ocean Pier & Shells",
            MapId::Woods => "Timber & Shrooms",
            MapId::Quarry => "Stone & Crystals",
        }
    }

    pub fn slug(self) -> &'static str {
        match self {
            MapId::Farm => "farm",
            MapId::Beach => "beach",
            MapId::Woods => "woods",
            MapId::Quarry => "quarry",
        }
    }

    pub fn from_slug(s: &str) -> MapId {
        match s {
            "beach" => MapId::Beach,
            "woods" => MapId::Woods,
            "quarry" => MapId::Quarry,
            _ => MapId::Farm,
        }
    }
}

pub struct MapExit {
    pub x0: i32,
    pub x1: i32,
    pub y0: i32,
    pub y1: i32,
    pub to: MapId,
    pub tx: i32,
    pub ty: i32,
    pub dir: usize,
}

pub fn map_exits(id: MapId) -> &'static [MapExit] {
    match id {
        MapId::Farm => &[
            MapExit { x0: 38, x1: 39, y0: 6, y1: 8, to: MapId::Beach, tx: 2, ty: 7, dir: 3 },
            MapExit { x0: 18, x1: 20, y0: 30, y1: 31, to: MapId::Woods, tx: 19, ty: 2, dir: 0 },
            MapExit { x0: 0, x1: 1, y0: 14, y1: 16, to: MapId::Quarry, tx: 37, ty: 15, dir: 2 },
        ],
        MapId::Beach => &[
            MapExit { x0: 0, x1: 1, y0: 6, y1: 8, to: MapId::Farm, tx: 37, ty: 7, dir: 2 },
        ],
        MapId::Woods => &[
            MapExit { x0: 18, x1: 20, y0: 0, y1: 1, to: MapId::Farm, tx: 19, ty: 29, dir: 1 },
        ],
        MapId::Quarry => &[
            MapExit { x0: 38, x1: 39, y0: 14, y1: 16, to: MapId::Farm, tx: 2, ty: 15, dir: 3 },
        ],
    }
}

pub struct MapSign {
    pub x: i32,
    pub y: i32,
    pub label: &'static str,
    pub msg: &'static str,
}

pub fn map_signs(id: MapId) -> &'static [MapSign] {
    match id {
        MapId::Farm => &[
            MapSign { x: FISH_SIGN_X, y: FISH_SIGN_Y, label: "FISH", msg: "Fishing Dock: Equip the Rod & press Space at water!" },
            MapSign { x: 35, y: 6, label: "BEACH>", msg: "East Trail -> Vice Beach (ocean pier & coral shells)" },
            MapSign { x: 20, y: 28, label: "WOODS", msg: "South Trail -> Palmetto Woods (trees & glow shrooms)" },
            MapSign { x: 3, y: 14, label: "<QUARRY", msg: "West Trail -> Neon Quarry (rocks & neon crystals)" },
        ],
        MapId::Beach => &[
            MapSign { x: 4, y: 6, label: "<FARM", msg: "West Trail -> Vice Farm" },
            MapSign { x: 17, y: 13, label: "PIER", msg: "Ocean Pier: Great spot for catching rare fish!" },
        ],
        MapId::Woods => &[
            MapSign { x: 21, y: 3, label: "FARM^", msg: "North Trail -> Vice Farm" },
        ],
        MapId::Quarry => &[
            MapSign { x: 35, y: 14, label: "FARM>", msg: "East Trail -> Vice Farm" },
        ],
    }
}

pub fn map_lilies(id: MapId) -> &'static [(i32, i32)] {
    match id {
        MapId::Farm => &[(33, 21), (35, 22), (34, 25), (29, 25), (31, 20), (36, 24)],
        MapId::Beach => &[],
        MapId::Woods => &[(14, 22), (21, 24), (19, 25)],
        MapId::Quarry => &[(10, 22), (12, 21)],
    }
}

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum ItemId {
    Hoe, Can, Axe, Pick, Scythe, Rod,
    Wood, Stone, Fiber,
    Shell, Shroom, Crystal, Salad,
    Parsnip, Potato, Cauliflower, Blueberry,
    SeedParsnip, SeedPotato, SeedCauliflower, SeedBlueberry,
    Carp, Sunfish, Perch, Trout, Bass,
    UpgradeCan,
}

impl ItemId {
    pub fn name(self) -> &'static str {
        match self {
            ItemId::Hoe => "Hoe",
            ItemId::Can => "Watering Can",
            ItemId::Axe => "Axe",
            ItemId::Pick => "Pickaxe",
            ItemId::Scythe => "Scythe",
            ItemId::Rod => "Fishing Rod",
            ItemId::Wood => "Wood",
            ItemId::Stone => "Stone",
            ItemId::Fiber => "Fiber",
            ItemId::Shell => "Coral Shell",
            ItemId::Shroom => "Glow Shroom",
            ItemId::Crystal => "Neon Crystal",
            ItemId::Salad => "Salad",
            ItemId::Parsnip => "Parsnip",
            ItemId::Potato => "Potato",
            ItemId::Cauliflower => "Cauliflower",
            ItemId::Blueberry => "Blueberry",
            ItemId::SeedParsnip => "Parsnip Seeds",
            ItemId::SeedPotato => "Potato Seeds",
            ItemId::SeedCauliflower => "Cauliflower Seeds",
            ItemId::SeedBlueberry => "Blueberry Seeds",
            ItemId::Carp => "Carp",
            ItemId::Sunfish => "Sunfish",
            ItemId::Perch => "Perch",
            ItemId::Trout => "Trout",
            ItemId::Bass => "Bass",
            ItemId::UpgradeCan => "Large Watering Can",
        }
    }

    pub fn slug(self) -> &'static str {
        match self {
            ItemId::Hoe => "hoe",
            ItemId::Can => "can",
            ItemId::Axe => "axe",
            ItemId::Pick => "pick",
            ItemId::Scythe => "scythe",
            ItemId::Rod => "rod",
            ItemId::Wood => "wood",
            ItemId::Stone => "stone",
            ItemId::Fiber => "fiber",
            ItemId::Shell => "shell",
            ItemId::Shroom => "shroom",
            ItemId::Crystal => "crystal",
            ItemId::Salad => "salad",
            ItemId::Parsnip => "parsnip",
            ItemId::Potato => "potato",
            ItemId::Cauliflower => "cauliflower",
            ItemId::Blueberry => "blueberry",
            ItemId::SeedParsnip => "seed_parsnip",
            ItemId::SeedPotato => "seed_potato",
            ItemId::SeedCauliflower => "seed_cauliflower",
            ItemId::SeedBlueberry => "seed_blueberry",
            ItemId::Carp => "carp",
            ItemId::Sunfish => "sunfish",
            ItemId::Perch => "perch",
            ItemId::Trout => "trout",
            ItemId::Bass => "bass",
            ItemId::UpgradeCan => "upgrade",
        }
    }

    pub fn from_slug(s: &str) -> Option<ItemId> {
        Some(match s {
            "hoe" => ItemId::Hoe,
            "can" => ItemId::Can,
            "axe" => ItemId::Axe,
            "pick" => ItemId::Pick,
            "scythe" => ItemId::Scythe,
            "rod" => ItemId::Rod,
            "wood" => ItemId::Wood,
            "stone" => ItemId::Stone,
            "fiber" => ItemId::Fiber,
            "shell" => ItemId::Shell,
            "shroom" => ItemId::Shroom,
            "crystal" => ItemId::Crystal,
            "salad" => ItemId::Salad,
            "parsnip" => ItemId::Parsnip,
            "potato" => ItemId::Potato,
            "cauliflower" => ItemId::Cauliflower,
            "blueberry" => ItemId::Blueberry,
            "seed_parsnip" => ItemId::SeedParsnip,
            "seed_potato" => ItemId::SeedPotato,
            "seed_cauliflower" => ItemId::SeedCauliflower,
            "seed_blueberry" => ItemId::SeedBlueberry,
            "carp" => ItemId::Carp,
            "sunfish" => ItemId::Sunfish,
            "perch" => ItemId::Perch,
            "trout" => ItemId::Trout,
            "bass" => ItemId::Bass,
            _ => return None,
        })
    }

    pub fn is_tool(self) -> bool {
        matches!(self, ItemId::Hoe | ItemId::Can | ItemId::Axe | ItemId::Pick | ItemId::Scythe | ItemId::Rod)
    }

    pub fn sell(self) -> i32 {
        match self {
            ItemId::Wood | ItemId::Stone => 2,
            ItemId::Fiber => 1,
            ItemId::Shell => 35,
            ItemId::Shroom => 40,
            ItemId::Crystal => 75,
            ItemId::Salad => 55,
            ItemId::Parsnip => 35,
            ItemId::Potato => 80,
            ItemId::Cauliflower => 175,
            ItemId::Blueberry => 50,
            ItemId::SeedParsnip => 10,
            ItemId::SeedPotato => 25,
            ItemId::SeedCauliflower => 40,
            ItemId::SeedBlueberry => 40,
            ItemId::Carp => 30,
            ItemId::Sunfish => 45,
            ItemId::Perch => 55,
            ItemId::Trout => 85,
            ItemId::Bass => 120,
            _ => 0,
        }
    }

    pub fn food(self) -> i32 {
        match self {
            ItemId::Shell => 15,
            ItemId::Shroom => 30,
            ItemId::Salad => 60,
            ItemId::Parsnip => 25,
            ItemId::Potato => 30,
            ItemId::Cauliflower => 50,
            ItemId::Blueberry => 15,
            ItemId::Carp => 20,
            ItemId::Sunfish => 25,
            ItemId::Perch => 30,
            ItemId::Trout => 40,
            ItemId::Bass => 50,
            _ => 0,
        }
    }

    pub fn seed_crop(self) -> Option<CropId> {
        match self {
            ItemId::SeedParsnip => Some(CropId::Parsnip),
            ItemId::SeedPotato => Some(CropId::Potato),
            ItemId::SeedCauliflower => Some(CropId::Cauliflower),
            ItemId::SeedBlueberry => Some(CropId::Blueberry),
            _ => None,
        }
    }
}

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum CropId {
    Parsnip = 0,
    Potato = 1,
    Cauliflower = 2,
    Blueberry = 3,
}

impl CropId {
    pub fn days(self) -> i32 {
        match self {
            CropId::Parsnip => 4,
            CropId::Potato => 6,
            CropId::Cauliflower => 10,
            CropId::Blueberry => 8,
        }
    }

    pub fn regrow(self) -> i32 {
        match self {
            CropId::Blueberry => 3,
            _ => 0,
        }
    }

    pub fn yield_qty(self) -> i32 {
        match self {
            CropId::Blueberry => 3,
            _ => 1,
        }
    }

    pub fn item(self) -> ItemId {
        match self {
            CropId::Parsnip => ItemId::Parsnip,
            CropId::Potato => ItemId::Potato,
            CropId::Cauliflower => ItemId::Cauliflower,
            CropId::Blueberry => ItemId::Blueberry,
        }
    }

    pub fn col(self) -> Color {
        match self {
            CropId::Parsnip => Color::hex(0xf1dc8f),
            CropId::Potato => Color::hex(0xc99555),
            CropId::Cauliflower => Color::hex(0xf4f1e0),
            CropId::Blueberry => Color::hex(0x4d6be0),
        }
    }

    pub fn dark(self) -> Color {
        match self {
            CropId::Parsnip => Color::hex(0xc9a94f),
            CropId::Potato => Color::hex(0x93643a),
            CropId::Cauliflower => Color::hex(0xbdb594),
            CropId::Blueberry => Color::hex(0x2f45a8),
        }
    }

    pub fn slug(self) -> &'static str {
        match self {
            CropId::Parsnip => "parsnip",
            CropId::Potato => "potato",
            CropId::Cauliflower => "cauliflower",
            CropId::Blueberry => "blueberry",
        }
    }

    pub fn from_slug(s: &str) -> Option<CropId> {
        Some(match s {
            "parsnip" => CropId::Parsnip,
            "potato" => CropId::Potato,
            "cauliflower" => CropId::Cauliflower,
            "blueberry" => CropId::Blueberry,
            _ => return None,
        })
    }
}

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum FishId {
    Carp = 0,
    Sunfish = 1,
    Perch = 2,
    Trout = 3,
    Bass = 4,
}

impl FishId {
    pub const ALL: [FishId; 5] = [FishId::Carp, FishId::Sunfish, FishId::Perch, FishId::Trout, FishId::Bass];

    pub fn item(self) -> ItemId {
        match self {
            FishId::Carp => ItemId::Carp,
            FishId::Sunfish => ItemId::Sunfish,
            FishId::Perch => ItemId::Perch,
            FishId::Trout => ItemId::Trout,
            FishId::Bass => ItemId::Bass,
        }
    }

    pub fn weight(self) -> f32 {
        match self {
            FishId::Carp => 35.0,
            FishId::Sunfish => 28.0,
            FishId::Perch => 20.0,
            FishId::Trout => 12.0,
            FishId::Bass => 5.0,
        }
    }

    pub fn speed(self) -> f32 {
        match self {
            FishId::Carp => 0.45,
            FishId::Sunfish => 0.65,
            FishId::Perch => 0.85,
            FishId::Trout => 1.05,
            FishId::Bass => 1.35,
        }
    }

    pub fn erratic(self) -> f32 {
        match self {
            FishId::Carp => 0.015,
            FishId::Sunfish => 0.025,
            FishId::Perch => 0.032,
            FishId::Trout => 0.04,
            FishId::Bass => 0.055,
        }
    }

    pub fn col(self) -> Color {
        match self {
            FishId::Carp => Color::hex(0xb89460),
            FishId::Sunfish => Color::hex(0xe8b948),
            FishId::Perch => Color::hex(0x79a85a),
            FishId::Trout => Color::hex(0xd98872),
            FishId::Bass => Color::hex(0x5a8f6a),
        }
    }

    pub fn fin(self) -> Color {
        match self {
            FishId::Carp => Color::hex(0x7d5f36),
            FishId::Sunfish => Color::hex(0xd97a36),
            FishId::Perch => Color::hex(0xe07a3f),
            FishId::Trout => Color::hex(0x8a5248),
            FishId::Bass => Color::hex(0x365c42),
        }
    }
}

pub struct QuestDef {
    pub id: &'static str,
    pub name: &'static str,
    pub desc: &'static str,
    pub goal: i32,
    pub reward: i32,
}

pub const QUEST_DEFS: [QuestDef; 9] = [
    QuestDef { id: "till_soil",      name: "First Furrows",  desc: "Till 4 soil tiles",      goal: 4,   reward: 120 },
    QuestDef { id: "plant_seeds",    name: "Vice Harvest",   desc: "Plant 4 seeds",          goal: 4,   reward: 100 },
    QuestDef { id: "chop_wood",      name: "Timber Run",     desc: "Collect 10 Wood",        goal: 10,  reward: 150 },
    QuestDef { id: "first_catch",    name: "Dockside Catch", desc: "Catch 2 fish",           goal: 2,   reward: 180 },
    QuestDef { id: "visit_beach",    name: "Boardwalk Trip", desc: "Visit Vice Beach",       goal: 1,   reward: 100 },
    QuestDef { id: "forage_shells",  name: "Shell Hunter",   desc: "Collect 3 Coral Shells", goal: 3,   reward: 200 },
    QuestDef { id: "forage_shrooms", name: "Neon Forager",   desc: "Collect 3 Glow Shrooms", goal: 3,   reward: 220 },
    QuestDef { id: "mine_crystals",  name: "Crystal Rush",   desc: "Mine 3 Neon Crystals",   goal: 3,   reward: 300 },
    QuestDef { id: "ship_gold",      name: "Big Payday",     desc: "Earn 500G shipping",     goal: 500, reward: 350 },
];

pub const CHAR_SKIN: [Color; 6] = [
    Color::hex(0xf5b99b), Color::hex(0xffd5c2), Color::hex(0xd99870),
    Color::hex(0xb56e4b), Color::hex(0x874c32), Color::hex(0x5c3120),
];
pub const CHAR_HAIR: [Color; 7] = [
    Color::hex(0x3a1b2e), Color::hex(0xff3e9d), Color::hex(0x00e5ff),
    Color::hex(0xffd180), Color::hex(0xd9534f), Color::hex(0x7b4aff),
    Color::hex(0xf5e6e0),
];
pub const CHAR_STYLES: [&str; 4] = ["SHORT", "SPIKY", "LONG", "CAP"];
pub const CHAR_SHIRT: [Color; 7] = [
    Color::hex(0x00c4cc), Color::hex(0xff3e9d), Color::hex(0xff7b54),
    Color::hex(0xffd180), Color::hex(0x3d2a6e), Color::hex(0xfff0e6),
    Color::hex(0x3ec7a5),
];
pub const CHAR_TRIM: [Color; 6] = [
    Color::hex(0xff5296), Color::hex(0x00e5ff), Color::hex(0xffd180),
    Color::hex(0xff7b54), Color::hex(0x9b59ff), Color::hex(0xffffff),
];
pub const CHAR_PANTS: [Color; 6] = [
    Color::hex(0x2d2054), Color::hex(0x1f162e), Color::hex(0xd9a48f),
    Color::hex(0x5c2d5c), Color::hex(0x2b598a), Color::hex(0x1d6e64),
];
pub const CHAR_SHOES: [Color; 5] = [
    Color::hex(0xff7b54), Color::hex(0xfff0e6), Color::hex(0x00e5ff),
    Color::hex(0xff3e9d), Color::hex(0x3a1b2e),
];

pub const CHAR_ROW_LABELS: [&str; 7] = [
    "SKIN", "HAIR STYLE", "HAIR COLOR", "SHIRT", "ACCENT", "PANTS", "SHOES",
];

pub const SEASONS: [&str; 4] = ["SPRING", "SUMMER", "FALL", "WINTER"];
pub const WEEK: [&str; 7] = ["MON", "TUE", "WED", "THU", "FRI", "SAT", "SUN"];

pub const SCARLETT_MAX_PTS: i32 = 250;

pub fn scarlett_is_loved(id: ItemId) -> bool {
    matches!(id, ItemId::Shell | ItemId::Crystal | ItemId::Shroom | ItemId::Blueberry | ItemId::Bass)
}

pub fn scarlett_is_liked(id: ItemId) -> bool {
    matches!(
        id,
        ItemId::Salad | ItemId::Cauliflower | ItemId::Trout | ItemId::Sunfish
        | ItemId::Parsnip | ItemId::Potato | ItemId::Perch | ItemId::Carp
    )
}

pub fn scarlett_love_line(id: ItemId) -> &'static str {
    match id {
        ItemId::Shell => "A CORAL SHELL?! IT'S GORGEOUS! THANK YOU SO MUCH, I'LL KEEP IT ON MY SHELF!",
        ItemId::Crystal => "WHOA, A REAL NEON CRYSTAL! IT GLOWS JUST LIKE THE SKYLINE AT DUSK. I LOVE IT!",
        ItemId::Shroom => "A GLOW SHROOM FROM PALMETTO WOODS! YOU REALLY KNOW WHAT I LOVE!",
        ItemId::Blueberry => "FRESH BLUEBERRIES! SWEET AND VIBRANT - MY ABSOLUTE FAVORITE TREAT!",
        ItemId::Bass => "YOU CAUGHT A BASS FOR ME?! THAT'S LEGENDARY! THANKS A TON!",
        _ => "OH! I ABSOLUTELY LOVE THIS! THANK YOU SO MUCH!",
    }
}

pub const SCARLETT_INTRO: &str =
    "HEY THERE! I'M SCARLETT. WELCOME TO VICE FARM! I STROLL THIS PATH IN THE MORNING AND HANG OUT AT VICE BEACH IN THE AFTERNOON. DROP BY ANYTIME!";

pub const SCARLETT_RAIN: [&str; 2] = [
    "TROPICAL RAIN ALWAYS MAKES THE NEON REFLECT ON THE PATH. AT LEAST YOUR CROPS GET WATERED FOR FREE!",
    "STAYING NEAR THE SHOP AWNING TODAY. RAINY DAYS ARE GREAT FOR FISHING IF YOU DON'T MIND WET BOOTS!",
];

pub const SCARLETT_BEACH: [&str; 4] = [
    "THE OCEAN BREEZE AT VICE BEACH IS UNBEATABLE! KEEP AN EYE OUT FOR CORAL SHELLS IN THE SAND.",
    "TRY CASTING YOUR ROD FROM THE PIER! THE TURQUOISE WATER OUT HERE IS PACKED WITH BIG FISH.",
    "EVERY AFTERNOON I COME DOWN HERE TO WATCH THE TIDE. GLAD YOU MADE THE TRIP OVER!",
    "BEACH SUNSETS ARE EVEN BETTER WHEN YOU STOP BY. HAVE YOU CAUGHT A BASS OFF THE PIER YET?",
];

pub const SCARLETT_FARM_LOW: [&str; 3] = [
    "NICE TO SEE THIS FARM COMING BACK TO LIFE! THE GENERAL STORE JUST EAST OF HERE HAS FRESH SEEDS.",
    "IF YOU HEAD EAST PAST THE SHOP YOU'LL HIT VICE BEACH. I LOVE WATCHING THE WAVES THERE AFTER 1 PM.",
    "PALMETTO WOODS TO THE SOUTH HAS GLOW SHROOMS, AND NEON QUARRY TO THE WEST IS FULL OF CRYSTALS!",
];

pub const SCARLETT_FARM_MID: [&str; 3] = [
    "LOOKING GOOD OUT HERE, FARMER! I HEARD BLUEBERRIES KEEP REGROWING ONCE THEY'RE MATURE.",
    "FUN TIP: RARE BASS AND TROUT BITE WAY MORE OFTEN OFF THE OCEAN PIER AT VICE BEACH!",
    "YOU ALWAYS BRING GOOD ENERGY TO THE COAST. GOT ANY CORAL SHELLS OR NEON CRYSTALS LATELY?",
];

pub const SCARLETT_FARM_HIGH: [&str; 3] = [
    "YOU'VE TURNED VICE FARM INTO THE BEST SPOT ON THE WHOLE COAST. SUNSET HITS DIFFERENT HERE!",
    "BEST NEIGHBOR EVER! WHENEVER YOU NEED A BREAK FROM TILLING, CATCH ME DOWN BY THE PIER.",
    "I SAVED THE FRONT ROW OF THIS SUNSET FOR US. NOTHING BEATS NIGHT SCAPE WITH A GOOD FRIEND!",
];
