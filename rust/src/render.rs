// Full 400x240 RGBA software renderer matching Night Scape's Vice City visual style.

use crate::art::{build_player_sprites, item_icon_index};
use crate::data::*;
use crate::fb::{wrap_text, Framebuffer};
use crate::game::{crop_stage, fmt_time, in_bounds, Crop, FishPhase, Game, MapData, Mode, Obj, ObjKind};
use crate::math::{clamp_f32, hash, Color};

fn panel(fb: &mut Framebuffer, x: i32, y: i32, w: i32, h: i32) {
    fb.fill_rect(x - 2, y - 2, w + 4, h + 4, Color::hex(0x1b0b33));
    fb.fill_rect(x - 1, y - 1, w + 2, h + 2, Color::hex(0xff3e9d));
    fb.fill_rect(x, y, w, h, Color::hex(0xfff0e6));
    fb.fill_rect(x, y + h - 2, w, 2, Color::hex(0xf2c8d8));
    fb.fill_rect(x, y, w, 1, Color::hex(0x00e5ff));
}

fn draw_pixel_heart(fb: &mut Framebuffer, x: i32, y: i32, filled: bool) {
    let c = if filled { Color::hex(0xff3e9d) } else { Color::hex(0xdec0d0) };
    let hi = if filled { Color::hex(0xff9ecb) } else { Color::hex(0xf0dce6) };
    fb.fill_rect(x + 1, y, 2, 1, c);
    fb.fill_rect(x + 4, y, 2, 1, c);
    fb.fill_rect(x, y + 1, 7, 2, c);
    fb.fill_rect(x + 1, y + 3, 5, 1, c);
    fb.fill_rect(x + 2, y + 4, 3, 1, c);
    fb.fill_rect(x + 3, y + 5, 1, 1, c);
    fb.fill_rect(x + 1, y + 1, 1, 1, hi);
}

fn draw_crop(fb: &mut Framebuffer, x: i32, y: i32, c: Crop, tick: u32) {
    let st = crop_stage(c);
    let l1 = Color::hex(0x1f7a6d);
    let l2 = Color::hex(0x4ad9b4);
    if st == 0 {
        fb.fill_rect(x + 5, y + 9, 1, 1, Color::hex(0xffd180));
        fb.fill_rect(x + 9, y + 10, 1, 1, Color::hex(0xffd180));
        fb.fill_rect(x + 7, y + 12, 1, 1, Color::hex(0xe09a72));
        return;
    }
    if st == 1 {
        fb.fill_rect(x + 7, y + 8, 1, 5, l1);
        fb.fill_rect(x + 5, y + 7, 2, 1, l2);
        fb.fill_rect(x + 8, y + 6, 2, 1, l2);
        return;
    }
    if c.id == CropId::Blueberry && st >= 3 {
        fb.fill_rect(x + 3, y + 4, 10, 9, l1);
        fb.fill_rect(x + 4, y + 3, 8, 2, l2);
        fb.fill_rect(x + 2, y + 6, 3, 4, l2);
        fb.fill_rect(x + 11, y + 6, 3, 4, l2);
        fb.fill_rect(x + 5, y + 5, 6, 3, l2);
        if st == 4 {
            for (a, b) in [(4, 6), (8, 5), (11, 8), (6, 9), (9, 10), (3, 9)] {
                fb.fill_rect(x + a, y + b, 2, 2, Color::hex(0x2d7be8));
                fb.fill_rect(x + a, y + b, 1, 1, Color::hex(0x7cf7ff));
            }
        }
        return;
    }
    if st == 2 {
        fb.fill_rect(x + 7, y + 6, 2, 7, l1);
        fb.fill_rect(x + 4, y + 6, 3, 2, l2);
        fb.fill_rect(x + 9, y + 4, 3, 2, l2);
        fb.fill_rect(x + 5, y + 3, 2, 2, l2);
        return;
    }
    fb.fill_rect(x + 7, y + 4, 2, 9, l1);
    fb.fill_rect(x + 3, y + 5, 4, 3, l2);
    fb.fill_rect(x + 9, y + 3, 4, 3, l2);
    fb.fill_rect(x + 5, y + 1, 3, 3, l2);
    fb.fill_rect(x + 4, y + 9, 3, 2, l1);
    fb.fill_rect(x + 9, y + 8, 3, 2, l1);
    if st == 4 {
        match c.id {
            CropId::Parsnip => {
                fb.fill_rect(x + 5, y + 10, 6, 4, c.id.col());
                fb.fill_rect(x + 6, y + 14, 4, 1, c.id.dark());
                fb.fill_rect(x + 7, y + 1, 2, 1, Color::hex(0xffe9c2));
            }
            CropId::Potato => {
                fb.fill_rect(x + 4, y + 2, 2, 2, Color::hex(0xff9ecb));
                fb.fill_rect(x + 10, y + 3, 2, 2, Color::hex(0xff9ecb));
                fb.fill_rect(x + 5, y + 2, 1, 1, Color::hex(0xff3e9d));
                fb.fill_rect(x + 4, y + 11, 4, 3, c.id.col());
                fb.fill_rect(x + 9, y + 11, 3, 3, c.id.col());
            }
            CropId::Cauliflower => {
                fb.fill_rect(x + 3, y + 4, 10, 7, Color::hex(0xfff2eb));
                fb.fill_rect(x + 4, y + 3, 8, 1, Color::hex(0xffe6dc));
                fb.fill_rect(x + 5, y + 5, 1, 1, Color::hex(0xd99aa5));
                fb.fill_rect(x + 9, y + 6, 1, 1, Color::hex(0xd99aa5));
                fb.fill_rect(x + 7, y + 8, 1, 1, Color::hex(0xd99aa5));
            }
            CropId::Blueberry => {}
        }
        if ((tick >> 4) % 6) == 0 {
            fb.fill_rect(x + 12, y + 1, 1, 1, Color::hex(0x00e5ff));
        }
    }
}

fn draw_obj_low(fb: &mut Framebuffer, o: Obj, x: i32, y: i32) {
    match o.kind {
        ObjKind::Rock => {
            fb.fill_rect(x + 2, y + 12, 12, 3, Color::rgba(26, 12, 46, 115));
            fb.fill_rect(x + 3, y + 6, 10, 8, Color::hex(0x6e5c82));
            fb.fill_rect(x + 4, y + 5, 7, 1, Color::hex(0x8c74a3));
            fb.fill_rect(x + 4, y + 6, 5, 2, Color::hex(0xc99ab5));
            fb.fill_rect(x + 4, y + 6, 2, 1, Color::hex(0xffd180));
            fb.fill_rect(x + 3, y + 13, 10, 1, Color::hex(0x3b2852));
            fb.fill_rect(x + 11, y + 8, 2, 5, Color::hex(0x4c3663));
        }
        ObjKind::Twig => {
            fb.fill_rect(x + 3, y + 11, 10, 2, Color::rgba(26, 12, 46, 90));
            fb.fill_rect(x + 3, y + 10, 10, 2, Color::hex(0x693448));
            fb.fill_rect(x + 3, y + 10, 10, 1, Color::hex(0xb8717c));
            fb.fill_rect(x + 5, y + 8, 2, 2, Color::hex(0x693448));
            fb.fill_rect(x + 9, y + 12, 3, 1, Color::hex(0x3b1830));
            fb.fill_rect(x + 11, y + 8, 1, 2, Color::hex(0xb8717c));
        }
        ObjKind::Weed => {
            fb.fill_rect(x + 3, y + 12, 10, 2, Color::hex(0x143d3d));
            fb.fill_rect(x + 4, y + 8, 2, 6, Color::hex(0x1f6e64));
            fb.fill_rect(x + 7, y + 5, 2, 9, Color::hex(0x2b917d));
            fb.fill_rect(x + 10, y + 9, 2, 5, Color::hex(0x1f6e64));
            fb.fill_rect(x + 7, y + 5, 2, 1, Color::hex(0xff5ea2));
            fb.fill_rect(x + 4, y + 8, 1, 1, Color::hex(0x57e3be));
            fb.fill_rect(x + 11, y + 9, 1, 1, Color::hex(0xffd180));
        }
        ObjKind::Shell => {
            fb.fill_rect(x + 3, y + 12, 10, 2, Color::rgba(26, 12, 46, 76));
            fb.fill_rect(x + 4, y + 8, 8, 4, Color::hex(0xff7eb6));
            fb.fill_rect(x + 5, y + 6, 6, 3, Color::hex(0xff9ecb));
            fb.fill_rect(x + 6, y + 5, 4, 2, Color::hex(0xffd180));
            fb.fill_rect(x + 5, y + 8, 1, 4, Color::hex(0xd9367d));
            fb.fill_rect(x + 8, y + 7, 1, 5, Color::hex(0xd9367d));
            fb.fill_rect(x + 10, y + 8, 1, 4, Color::hex(0xd9367d));
        }
        ObjKind::Shroom => {
            fb.fill_rect(x + 4, y + 12, 8, 2, Color::rgba(26, 12, 46, 90));
            fb.fill_rect(x + 6, y + 8, 4, 5, Color::hex(0xffe6dc));
            fb.fill_rect(x + 7, y + 8, 1, 5, Color::hex(0xc99ab5));
            fb.fill_rect(x + 4, y + 5, 8, 4, Color::hex(0xff3e9d));
            fb.fill_rect(x + 5, y + 4, 6, 1, Color::hex(0xff7eb6));
            fb.fill_rect(x + 5, y + 6, 2, 1, Color::hex(0x00e5ff));
            fb.fill_rect(x + 9, y + 5, 2, 1, Color::hex(0x00e5ff));
            fb.fill_rect(x + 8, y + 7, 1, 1, Color::hex(0xffd180));
        }
        ObjKind::Crystal => {
            fb.fill_rect(x + 3, y + 12, 10, 3, Color::rgba(26, 12, 46, 115));
            fb.fill_rect(x + 7, y + 2, 2, 4, Color::hex(0x7cf7ff));
            fb.fill_rect(x + 6, y + 4, 4, 8, Color::hex(0x00e5ff));
            fb.fill_rect(x + 4, y + 7, 3, 6, Color::hex(0xff3e9d));
            fb.fill_rect(x + 9, y + 6, 3, 7, Color::hex(0xb84aff));
            fb.fill_rect(x + 7, y + 5, 1, 5, Color::hex(0xffffff));
            fb.fill_rect(x + 5, y + 8, 1, 3, Color::hex(0xffb3d6));
        }
        ObjKind::Tree => {}
    }
}

fn darkness(time: i32) -> f32 {
    if time < 960 { 0.0 }
    else if time < 1200 { (time - 960) as f32 / 240.0 * 0.36 }
    else { (0.36 + (time - 1200) as f32 / 240.0 * 0.28).min(0.64) }
}

pub fn render_game(g: &mut Game) {
    if g.mode == Mode::Summary {
        draw_summary(g);
        return;
    }
    if g.mode == Mode::Title {
        let s = (g.tick as f32 * 0.002).sin() * 0.5 + 0.5;
        g.cam_x = (s * (MW as i32 * T - VW as i32) as f32).round() as i32;
        g.cam_y = 60;
    }
    g.fb.clear(Color::hex(0x160b2c));
    draw_world(g);
    draw_atmosphere(g);
    if g.mode == Mode::Title {
        draw_title(g);
        if g.mode == Mode::Saves { draw_saves(g); }
        return;
    }
    draw_hud(g);
    match g.mode {
        Mode::Fishing => draw_fishing(g),
        Mode::Shop => draw_shop(g),
        Mode::Quests => draw_quests(g),
        Mode::Saves => draw_saves(g),
        Mode::Char => draw_char_creator(g),
        Mode::Npc => draw_npc_dialog(g),
        Mode::Dialog => draw_dialog(g),
        _ => {}
    }
}

fn draw_world(g: &mut Game) {
    let m = &g.maps[g.cur_map as usize];
    let cam_x = g.cam_x;
    let cam_y = g.cam_y;
    let tx0 = (cam_x / T).max(0);
    let ty0 = (cam_y / T).max(0);
    let tx1 = (tx0 + (VW as i32 / T) + 1).min(MW as i32 - 1);
    let ty1 = (ty0 + (VH as i32 / T) + 1).min(MH as i32 - 1);
    let wf = ((g.tick >> 5) % 2) as i32;

    for y in ty0..=ty1 {
        for x in tx0..=tx1 {
            let idx = MapData::idx(x, y);
            let gr = m.ground[idx];
            let sx = x * T - cam_x;
            let sy = y * T - cam_y;
            match gr {
                G_GRASS => {
                    if g.cur_map == MapId::Quarry {
                        let v = if hash(x, y) < 0.5 { 0 } else { 1 };
                        g.fb.blit(&g.assets.quarry[v], sx, sy);
                    } else {
                        let v = if hash(x, y) < 0.08 { 3 } else { (hash(y, x) * 3.0) as usize };
                        g.fb.blit(&g.assets.grass[v.min(3)], sx, sy);
                    }
                }
                G_SAND => {
                    let v = if hash(x, y) < 0.25 { 1 } else { 0 };
                    g.fb.blit(&g.assets.sand[v], sx, sy);
                }
                G_PATH => g.fb.blit(&g.assets.path, sx, sy),
                G_FOREST => {
                    let v = if hash(x, y) < 0.5 { 0 } else { 1 };
                    g.fb.blit(&g.assets.forest[v], sx, sy);
                }
                G_DOCK => {
                    g.fb.blit(&g.assets.dock, sx, sy);
                    if in_bounds(x, y + 1) && m.ground[MapData::idx(x, y + 1)] == G_WATER {
                        g.fb.fill_rect(sx + 1, sy + T - 1, 3, 5, Color::hex(0x381830));
                        g.fb.fill_rect(sx + T - 4, sy + T - 1, 3, 5, Color::hex(0x381830));
                        g.fb.fill_rect(sx + 1, sy + T + 3, 3, 1, Color::rgba(0, 229, 255, 115));
                        g.fb.fill_rect(sx + T - 4, sy + T + 3, 3, 1, Color::rgba(0, 229, 255, 115));
                    }
                    let edge = (g.cur_map == MapId::Farm && x == DOCK_X + DOCK_W - 1 && (y == DOCK_Y || y == DOCK_Y + DOCK_H - 1))
                        || (g.cur_map == MapId::Beach && y == 24 && (x == 18 || x == 21))
                        || (g.cur_map == MapId::Woods && y == 22 && (x == 17 || x == 19));
                    if edge {
                        g.fb.fill_rect(sx + T - 3, sy - 6, 3, 10, Color::hex(0x4f2242));
                        g.fb.fill_rect(sx + T - 3, sy - 6, 3, 2, Color::hex(0x00e5ff));
                        g.fb.fill_rect(sx + T - 2, sy - 5, 1, 1, Color::hex(0xffd180));
                    }
                }
                G_WATER => {
                    let v = ((wf + x + y) & 1) as usize;
                    g.fb.blit(&g.assets.water[v], sx, sy);
                    let foam = if wf != 0 { Color::hex(0xbffaff) } else { Color::hex(0x85f2ff) };
                    let shore = |nx: i32, ny: i32| !in_bounds(nx, ny) || !matches!(m.ground[MapData::idx(nx, ny)], G_WATER | G_DOCK);
                    if shore(x, y - 1) {
                        g.fb.fill_rect(sx, sy, T, 2, Color::hex(0xf2b89e));
                        g.fb.fill_rect(sx, sy + 2, T, 1, foam);
                        g.fb.fill_rect(sx, sy + 3, T, 1, Color::hex(0x066d85));
                    }
                    if shore(x, y + 1) {
                        g.fb.fill_rect(sx, sy + T - 1, T, 1, Color::hex(0xf2b89e));
                        g.fb.fill_rect(sx, sy + T - 2, T, 1, foam);
                    }
                    if shore(x - 1, y) {
                        g.fb.fill_rect(sx, sy, 1, T, Color::hex(0xf2b89e));
                        g.fb.fill_rect(sx + 1, sy, 1, T, foam);
                    }
                    if shore(x + 1, y) {
                        g.fb.fill_rect(sx + T - 1, sy, 1, T, Color::hex(0xf2b89e));
                        g.fb.fill_rect(sx + T - 2, sy, 1, T, foam);
                    }
                }
                _ => {}
            }
            if let Some(s) = m.soil[idx] {
                g.fb.blit(if s.w { &g.assets.soil_w } else { &g.assets.soil }, sx, sy);
                if let Some(c) = s.c { draw_crop(&mut g.fb, sx, sy, c, g.tick); }
            }
            if let Some(o) = m.obj[idx] {
                if o.kind != ObjKind::Tree { draw_obj_low(&mut g.fb, o, sx, sy); }
            }
        }
    }

    // lily pads & lotus flowers
    for (idx, &(lx, ly)) in map_lilies(g.cur_map).iter().enumerate() {
        if in_bounds(lx, ly) && m.ground[MapData::idx(lx, ly)] == G_WATER {
            let spr = if idx % 3 == 0 { &g.assets.lotus } else { &g.assets.lily };
            g.fb.blit(spr, lx * T + 3 - cam_x, ly * T + 3 - cam_y);
        }
    }

    // swimming fish shadows
    for f in &g.pond_fish[g.cur_map as usize] {
        let fx = (f.x + (g.tick as f32 * 0.015 + f.t).sin() * 14.0).round() as i32 - cam_x;
        let fy = (f.y + (g.tick as f32 * 0.012 + f.t).cos() * 8.0).round() as i32 - cam_y;
        if fx > -8 && fy > -8 && fx < VW as i32 + 8 && fy < VH as i32 + 8 {
            let tx = (fx + cam_x) / T;
            let ty = (fy + cam_y) / T;
            if in_bounds(tx, ty) && m.ground[MapData::idx(tx, ty)] == G_WATER {
                g.fb.fill_rect(fx - 3, fy - 1, 6, 3, Color::rgba(18, 22, 68, 115));
                let dir = if (g.tick as f32 * 0.015 + f.t).cos() >= 0.0 { -4 } else { 3 };
                g.fb.fill_rect(fx + dir, fy, 1, 2, Color::rgba(18, 22, 68, 115));
            }
        }
    }

    // exit trail pulse markers
    let pulse = ((0.4 + (g.tick as f32 * 0.12).sin() * 0.25) * 255.0) as u8;
    for ex in map_exits(g.cur_map) {
        let mx = ((ex.x0 + ex.x1 + 1) as f32 * 0.5 * T as f32).round() as i32 - cam_x;
        let my = ((ex.y0 + ex.y1 + 1) as f32 * 0.5 * T as f32).round() as i32 - cam_y;
        g.fb.fill_rect(mx - 4, my - 4, 8, 8, Color::rgba(0, 229, 255, pulse));
    }

    // target highlight
    if g.mode == Mode::Play && g.tool_t == 0 {
        let (ttx, tty) = g.target_tile();
        let a = ((0.55 + (g.tick as f32 * 0.15).sin() * 0.3) * 255.0) as u8;
        g.fb.stroke_rect(ttx * T - cam_x, tty * T - cam_y, T, T, 1, Color::rgba(0, 229, 255, a));
    }

    // y-sorted tall entities
    enum DrawItem {
        Tree(i32, i32, usize, i32),
        House,
        Shop,
        Bin,
        Sign(i32, i32, &'static str),
        Scarlett,
        Player,
    }
    let mut items: Vec<(f32, DrawItem)> = Vec::with_capacity(64);
    for y in (ty0 - 1).max(0)..=(ty1 + 2).min(MH as i32 - 1) {
        for x in (tx0 - 1).max(0)..=(tx1 + 1).min(MW as i32 - 1) {
            if let Some(o) = m.obj[MapData::idx(x, y)] {
                if o.kind == ObjKind::Tree {
                    items.push((((y + 1) * T) as f32, DrawItem::Tree(x, y, o.v.min(1), o.shake)));
                }
            }
        }
    }
    if g.cur_map == MapId::Farm {
        items.push((((HOUSE_Y + HOUSE_H) * T) as f32, DrawItem::House));
        items.push((((SHOP_Y + SHOP_H) * T) as f32, DrawItem::Shop));
        items.push((((BIN_Y + 1) * T) as f32, DrawItem::Bin));
    }
    for sg in map_signs(g.cur_map) {
        items.push((((sg.y + 1) * T) as f32, DrawItem::Sign(sg.x, sg.y, sg.label)));
    }
    if g.scarlett.map == g.cur_map {
        items.push((g.scarlett.y, DrawItem::Scarlett));
    }
    if g.mode != Mode::Title {
        items.push((g.py, DrawItem::Player));
    }
    items.sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap_or(std::cmp::Ordering::Equal));

    for (_, it) in items {
        match it {
            DrawItem::Tree(tx, ty, v, shake) => {
                let x = tx * T - cam_x;
                let y = ty * T - cam_y;
                let sx = if shake > 0 { ((shake as f32 * 1.3).sin() * 1.5).round() as i32 } else { 0 };
                g.fb.fill_rect(x + 1, y + 12, 14, 4, Color::rgba(26, 10, 48, 96));
                g.fb.fill_rect(x + 6, y + 2, 4, 13, Color::hex(0x4f2745));
                g.fb.fill_rect(x + 6, y + 2, 1, 13, Color::hex(0xb06478));
                g.fb.fill_rect(x + 5, y + 14, 6, 2, Color::hex(0x2d1230));
                g.fb.blit(&g.assets.canopy[v], x - 6 + sx, y - 22);
            }
            DrawItem::House => {
                g.fb.blit(&g.assets.house, HOUSE_X * T - cam_x, HOUSE_Y * T - cam_y);
            }
            DrawItem::Shop => {
                let sx = SHOP_X * T - cam_x;
                let sy = SHOP_Y * T - cam_y;
                g.fb.blit(&g.assets.shop, sx, sy);
                g.fb.text("SHOP", sx + 40, sy + 3, 1, Color::hex(0x00e5ff), 0, Some(Color::hex(0xff3e9d)));
            }
            DrawItem::Bin => {
                g.fb.blit(&g.assets.bin, BIN_X * T - cam_x, BIN_Y * T - cam_y);
            }
            DrawItem::Sign(sgx, sgy, label) => {
                let sx = sgx * T - cam_x;
                let sy = sgy * T - cam_y;
                g.fb.blit(&g.assets.sign, sx, sy);
                g.fb.text(label, sx + 8, sy - 6, 1, Color::hex(0x00e5ff), 0, Some(DARK));
            }
            DrawItem::Scarlett => {
                let x = g.scarlett.x.round() as i32 - cam_x;
                let y = g.scarlett.y.round() as i32 - cam_y;
                g.fb.fill_rect(x - 5, y - 2, 10, 3, Color::rgba(26, 10, 48, 102));
                let frame = if g.scarlett.moving { if ((g.scarlett.anim / 12) % 2) == 1 { 1 } else { 2 } } else { 0 };
                g.fb.blit(&g.assets.scarlett[g.scarlett.dir][frame], x - 6, y - 16);
                if g.mode == Mode::Play {
                    let dist = (g.px - g.scarlett.x).hypot(g.py - g.scarlett.y);
                    let bob = (g.tick as f32 * 0.1).sin().round() as i32;
                    if dist < 64.0 {
                        g.fb.text("SCARLETT", x, y - 24, 1, Color::hex(0xff9ecb), 0, Some(DARK));
                        if dist < 34.0 {
                            let prompt = if g.held_gift_item().is_some() && !g.scarlett.gifted_today { "SPACE: TALK / GIFT" } else { "SPACE: TALK" };
                            g.fb.text(prompt, x, y - 31, 1, Color::hex(0x7cf7ff), 0, Some(DARK));
                        }
                    } else if !g.scarlett.talked_today {
                        draw_pixel_heart(&mut g.fb, x - 3, y - 24 + bob, true);
                    }
                }
            }
            DrawItem::Player => {
                let x = g.px.round() as i32 - cam_x;
                let y = g.py.round() as i32 - cam_y;
                g.fb.fill_rect(x - 5, y - 2, 10, 3, Color::rgba(26, 10, 48, 102));
                let frame = if g.pmoving { if ((g.panim / 9) % 2) == 1 { 1 } else { 2 } } else { 0 };
                let behind = g.tool_t > 0 && g.pdir == 1;
                let draw_tool = |fb: &mut Framebuffer, tid: ItemId| {
                    let up = g.tool_t > 8;
                    let (ox, oy) = match g.pdir {
                        0 => (-6, if up { -14 } else { -4 }),
                        1 => (-6, if up { -30 } else { -22 }),
                        2 => (if up { -14 } else { -18 }, -14),
                        _ => (if up { 2 } else { 6 }, -14),
                    };
                    let icon = &g.assets.icons[item_icon_index(tid)];
                    if g.pdir == 2 { fb.blit_flip(icon, x + ox, y + oy); } else { fb.blit(icon, x + ox, y + oy); }
                };
                if behind {
                    if let Some(tid) = g.tool_id { draw_tool(&mut g.fb, tid); }
                }
                g.fb.blit(&g.player_spr[g.pdir][frame], x - 6, y - 16);
                if g.tool_t > 0 && !behind {
                    if let Some(tid) = g.tool_id { draw_tool(&mut g.fb, tid); }
                }
            }
        }
    }

    // fishing line & bobber
    if let Some(fs) = &g.fish_state {
        let px = g.px.round() as i32 - cam_x;
        let py = (g.py - 10.0).round() as i32 - cam_y;
        let (txo, tyo) = match g.pdir { 0 => (4, 2), 1 => (4, -8), 2 => (-10, -4), _ => (10, -4) };
        let (bxo, _) = match g.pdir { 2 => (-2, 2), _ => (2, 2) };
        let bob_dip = if fs.phase == FishPhase::Bite { if g.tick % 8 < 4 { 2 } else { 0 } } else { (g.tick as f32 * 0.1).sin().round() as i32 };
        let bx = fs.bob_x.round() as i32 - cam_x;
        let by = fs.bob_y.round() as i32 - cam_y + bob_dip;
        g.fb.draw_line(px + bxo, py + 2, px + txo, py + tyo, Color::hex(0xff9e7d), 2);
        g.fb.draw_line(px + txo, py + tyo, bx, by, Color::rgba(255, 245, 250, 230), 1);
        let rr = ((g.tick >> 2) % 10) as i32;
        let ra = ((0.65 - rr as f32 * 0.06).max(0.05) * 255.0) as u8;
        g.fb.stroke_rect(bx - rr, by - rr / 2, rr * 2 + 1, rr + 1, 1, Color::rgba(110, 242, 255, ra));
        g.fb.fill_rect(bx - 2, by - 2, 4, 3, Color::hex(0xff3e9d));
        g.fb.fill_rect(bx - 2, by - 2, 4, 1, Color::hex(0xffffff));
        if fs.phase == FishPhase::Bite {
            g.fb.fill_rect(px - 2, py - 22, 4, 7, Color::hex(0xffd180));
            g.fb.fill_rect(px - 2, py - 13, 4, 2, Color::hex(0xffd180));
            g.fb.fill_rect(px - 1, py - 21, 2, 5, DARK);
            g.fb.fill_rect(px - 1, py - 12, 2, 1, DARK);
            g.fb.text("!", px, py - 28, 2, Color::hex(0xffd180), 0, Some(Color::hex(0xff3e9d)));
        }
    }

    // particles & floating text
    for p in &g.parts {
        let px = p.x.round() as i32 - cam_x;
        let py = p.y.round() as i32 - cam_y;
        if let Some(txt) = &p.txt {
            g.fb.text(txt, px, py, 1, p.col, 0, Some(DARK));
        } else {
            g.fb.fill_rect(px, py, 2, 2, p.col);
        }
    }
}

fn draw_atmosphere(g: &mut Game) {
    let dk = darkness(g.time);
    let night = dk > 0.22;
    if dk < 0.25 && !g.rain {
        g.fb.vgrad2(0, 0, VW as i32, VH as i32, Color::rgba(255, 158, 100, 20), Color::rgba(255, 62, 157, 10));
    }
    for b in &g.bugs {
        let x = b.x.round() as i32 - g.cam_x;
        let y = b.y.round() as i32 - g.cam_y;
        if x < -4 || y < -4 || x > VW as i32 || y > VH as i32 { continue; }
        if night {
            if (b.t as f32 * 0.05).sin() > 0.0 {
                let alt = b.t % 2 == 0;
                g.fb.fill_rect(x - 1, y - 1, 3, 3, if alt { Color::rgba(0, 229, 255, 82) } else { Color::rgba(255, 62, 157, 82) });
                g.fb.fill_rect(x, y, 1, 1, if alt { Color::hex(0x9effff) } else { Color::hex(0xffb3d6) });
            }
        } else if !g.rain {
            let f = ((b.t >> 3) % 2) as i32;
            g.fb.fill_rect(x - 2, y - f, 2, 2 - f, b.col);
            g.fb.fill_rect(x + 1, y - f, 2, 2 - f, b.col);
            g.fb.fill_rect(x, y, 1, 2, DARK);
        }
    }
    if g.rain {
        g.fb.fill_rect(0, 0, VW as i32, VH as i32, Color::rgba(30, 16, 64, 71));
        while g.drops.len() < 140 {
            g.drops.push(crate::game::Drop {
                x: g.rng.next_f32() * (VW as f32 + 60.0),
                y: -10.0 - g.rng.next_f32() * VH as f32,
                v: 4.0 + g.rng.next_f32() * 2.0,
            });
        }
        for d in &mut g.drops {
            d.y += d.v;
            d.x -= d.v * 0.3;
            if d.y > VH as f32 { d.y = -8.0; d.x = g.rng.next_f32() * (VW as f32 + 60.0); }
            g.fb.fill_rect(d.x.round() as i32, d.y.round() as i32, 1, 4, Color::rgba(130, 240, 255, 148));
        }
    }
    if dk > 0.0 {
        if g.time < 1200 {
            let a = ((g.time - 960) as f32 / 240.0 * 0.42).min(0.42);
            g.fb.vgrad3(
                0, 0, VW as i32, VH as i32,
                Color::rgba(255, 120, 90, (a * 0.55 * 255.0) as u8),
                Color::rgba(255, 58, 150, (a * 0.65 * 255.0) as u8),
                0.55,
                Color::rgba(42, 14, 76, (a * 1.1 * 255.0).min(255.0) as u8),
            );
        } else {
            g.fb.vgrad3(
                0, 0, VW as i32, VH as i32,
                Color::rgba(20, 8, 48, (dk * 255.0) as u8),
                Color::rgba(46, 16, 74, (dk * 0.92 * 255.0) as u8),
                0.65,
                Color::rgba(120, 24, 96, (dk * 0.55 * 255.0) as u8),
            );
        }
        let glow = (dk * 2.2).min(1.0);
        if g.cur_map == MapId::Farm {
            let wins = [
                (HOUSE_X * T + 12, HOUSE_Y * T + 50, 16, 14, Color::hex(0xffb464), Color::hex(0xffde91)),
                (HOUSE_X * T + 66, HOUSE_Y * T + 50, 16, 14, Color::hex(0xffb464), Color::hex(0xffde91)),
                (SHOP_X * T + 6, SHOP_Y * T + 30, 12, 10, Color::hex(0x00e5ff), Color::hex(0x96faff)),
                (SHOP_X * T + 62, SHOP_Y * T + 30, 12, 10, Color::hex(0xff3e9d), Color::hex(0xffaad7)),
            ];
            for (wx, wy, w, h, outer, inner) in wins {
                let x = wx - g.cam_x;
                let y = wy - g.cam_y;
                g.fb.fill_rect_alpha(x - 9, y - 7, w + 18, h + 22, outer, 0.14 * glow);
                g.fb.fill_rect_alpha(x - 3, y - 2, w + 6, h + 10, outer, 0.2 * glow);
                g.fb.fill_rect_alpha(x, y, w, h, inner, 0.88 * glow);
            }
        }
        let lanterns: &[(i32, i32)] = match g.cur_map {
            MapId::Farm => &[((DOCK_X + DOCK_W - 1) * T + T - 2, DOCK_Y * T - 4), ((DOCK_X + DOCK_W - 1) * T + T - 2, (DOCK_Y + DOCK_H - 1) * T - 4)],
            MapId::Beach => &[(18 * T + T - 2, 24 * T - 4), (21 * T + T - 2, 24 * T - 4)],
            MapId::Woods => &[(17 * T + T - 2, 22 * T - 4), (19 * T + T - 2, 22 * T - 4)],
            MapId::Quarry => &[],
        };
        for &(lx, ly) in lanterns {
            let x = lx - g.cam_x;
            let y = ly - g.cam_y;
            g.fb.fill_rect_alpha(x - 10, y - 8, 21, 19, Color::hex(0x00e5ff), 0.18 * glow);
            g.fb.fill_rect_alpha(x - 5, y - 4, 11, 11, Color::hex(0x00e5ff), 0.32 * glow);
            g.fb.fill_rect_alpha(x - 1, y - 1, 3, 3, Color::hex(0xffebbe), 0.95 * glow);
        }
    }
}

fn draw_hud(g: &mut Game) {
    let name = g.cur_map.name();
    let bw = name.len() as i32 * 4 + 10;
    panel(&mut g.fb, 6, 5, bw, 13);
    g.fb.text(name, 11, 9, 1, DARK, -1, None);

    let rdy = g.ready_quests();
    panel(&mut g.fb, 6, 22, 54, 13);
    g.fb.text("QUESTS (J)", 11, 26, 1, if rdy > 0 { Color::hex(0xc9347e) } else { DARK }, -1, None);
    if rdy > 0 && ((g.tick >> 4) % 2) == 0 {
        g.fb.fill_rect(55, 20, 7, 8, Color::hex(0xff3e9d));
        g.fb.text("!", 58, 21, 1, Color::hex(0xffd180), 0, None);
    }
    if g.save_flash > 0 {
        panel(&mut g.fb, 6, 39, 44, 11);
        g.fb.text(&format!("SAVED S{}", g.active_slot), 10, 42, 1, Color::hex(0x0097a7), -1, None);
    }

    // clock
    let cx = VW as i32 - 80;
    let cy = 5;
    let cw = 74;
    panel(&mut g.fb, cx, cy, cw, 34);
    let season = SEASONS[((g.day - 1) / 28).rem_euclid(4) as usize];
    let dom = (g.day - 1).rem_euclid(28) + 1;
    let wk = WEEK[(g.day - 1).rem_euclid(7) as usize];
    g.fb.text(&format!("{season} {dom}"), cx + 4, cy + 4, 1, DARK, -1, None);
    g.fb.text(wk, cx + cw - 4, cy + 4, 1, Color::hex(0xc9347e), 1, None);
    if g.rain {
        g.fb.fill_rect(cx + 4, cy + 14, 9, 4, Color::hex(0x7b6fa8));
        g.fb.fill_rect(cx + 6, cy + 12, 5, 2, Color::hex(0x7b6fa8));
        g.fb.fill_rect(cx + 5, cy + 19, 1, 2, Color::hex(0x00d9e6));
        g.fb.fill_rect(cx + 9, cy + 19, 1, 2, Color::hex(0x00d9e6));
    } else if g.time < 1140 {
        g.fb.fill_rect(cx + 5, cy + 13, 7, 7, Color::hex(0xff6e7f));
        g.fb.fill_rect(cx + 4, cy + 14, 9, 5, Color::hex(0xff6e7f));
        g.fb.fill_rect(cx + 6, cy + 14, 3, 2, Color::hex(0xffd180));
    } else {
        g.fb.fill_rect(cx + 5, cy + 13, 6, 7, Color::hex(0xc2f7ff));
        g.fb.fill_rect(cx + 8, cy + 13, 4, 5, Color::hex(0xfff0e6));
    }
    g.fb.text(&fmt_time(g.time), cx + cw - 4, cy + 15, 1, if g.time >= 1440 { Color::hex(0xe0245e) } else { DARK }, 1, None);
    g.fb.fill_rect(cx + 3, cy + 23, cw - 6, 9, Color::hex(0xf2c8d8));
    g.fb.fill_rect(cx + 5, cy + 25, 5, 5, Color::hex(0xffbe3d));
    g.fb.fill_rect(cx + 7, cy + 26, 1, 3, Color::hex(0xd96b43));
    g.fb.text(&format!("{}G", g.gold), cx + cw - 5, cy + 25, 1, DARK, 1, None);

    // energy bar
    let ex = VW as i32 - 14;
    let ey = VH as i32 - 78;
    let eh = 56;
    panel(&mut g.fb, ex, ey, 8, eh);
    let r = clamp_f32(g.energy as f32 / MAX_E as f32, 0.0, 1.0);
    let fh = ((eh - 2) as f32 * r).round() as i32;
    let (c0, c1) = if r > 0.5 { (Color::hex(0x00e5ff), Color::hex(0x3ec7a5)) }
        else if r > 0.2 { (Color::hex(0xffd180), Color::hex(0xff6e7f)) }
        else { (Color::hex(0xff3e9d), Color::hex(0xb81d6d)) };
    g.fb.vgrad2(ex + 1, ey + eh - 1 - fh, 6, fh, c0, c1);
    g.fb.text("E", ex + 4, ey - 9, 1, Color::hex(0x00e5ff), 0, Some(DARK));

    // hotbar
    let hb_x0 = (VW as i32 - SLOTS as i32 * 18) / 2;
    let hb_y0 = VH as i32 - 20;
    panel(&mut g.fb, hb_x0 - 1, hb_y0 - 1, SLOTS as i32 * 18, 18);
    for i in 0..SLOTS {
        let x = hb_x0 + i as i32 * 18;
        let y = hb_y0;
        g.fb.fill_rect(x, y, 16, 16, Color::hex(0xe8c0d4));
        g.fb.fill_rect(x + 1, y + 1, 14, 14, Color::hex(0xfff5f0));
        if let Some(s) = g.inv[i] {
            g.fb.blit(&g.assets.icons[item_icon_index(s.id)], x + 2, y + 2);
            if s.id == ItemId::Can {
                g.fb.fill_rect(x + 2, y + 14, 12, 1, DARK);
                let fw = (12.0 * g.can_water as f32 / g.can_max.max(1) as f32).round() as i32;
                g.fb.fill_rect(x + 2, y + 14, fw, 1, Color::hex(0x00e5ff));
            }
            if !s.id.is_tool() && s.n > 1 {
                g.fb.text(&s.n.to_string(), x + 16, y + 10, 1, Color::hex(0xffffff), 1, Some(DARK));
            }
        }
        if i == g.sel {
            g.fb.stroke_rect(x, y, 16, 16, 2, Color::hex(0x00e5ff));
        }
    }
    if let Some(s) = g.inv[g.sel] {
        let label = if s.id == ItemId::Can {
            format!("{} {}/{}", s.id.name(), g.can_water, g.can_max)
        } else if !s.id.is_tool() && s.id.sell() > 0 {
            format!("{} - {}G", s.id.name(), s.id.sell())
        } else {
            s.id.name().to_string()
        };
        g.fb.text(&label, VW as i32 / 2, hb_y0 - 10, 1, Color::hex(0xffffff), 0, Some(Color::hex(0x2a1a10)));
    }

    // toasts
    for (i, t) in g.toasts.iter().enumerate() {
        let y = hb_y0 - 22 - (g.toasts.len() - 1 - i) as i32 * 9;
        let a = ((t.life as f32 / 40.0).min(1.0) * 155.0) as u8;
        let w = t.txt.len() as i32 * 4 + 6;
        g.fb.fill_rect(4, y - 2, w, 9, Color::rgba(30, 20, 12, a));
        g.fb.text(&t.txt, 7, y, 1, Color::hex(0xfff3d6), -1, None);
    }
}

fn draw_title(g: &mut Game) {
    g.fb.vgrad3(0, 0, VW as i32, VH as i32, Color::rgba(20, 8, 48, 148), Color::rgba(138, 34, 114, 87), 0.55, Color::rgba(255, 110, 127, 71));
    g.fb.text("NIGHT", VW as i32 / 2, 50, 5, Color::hex(0xffd180), 0, Some(Color::hex(0xff2e93)));
    g.fb.text("SCAPE", VW as i32 / 2, 82, 5, Color::hex(0x3ef2ff), 0, Some(Color::hex(0x3a1868)));
    let has = g.has_any_save();
    if ((g.tick >> 5) % 2) == 0 {
        g.fb.text(if has { "PRESS SPACE OR TAP TO CONTINUE" } else { "PRESS SPACE OR TAP TO START" }, VW as i32 / 2, 132, 1, Color::hex(0xfff0e6), 0, Some(DARK));
    }
    let slots_msg = if has { format!("PRESS L FOR SAVE SLOTS (ACTIVE: S{})", g.active_slot) } else { "PRESS L FOR SAVE SLOTS".to_string() };
    g.fb.text(&slots_msg, VW as i32 / 2, 146, 1, Color::hex(0xff9ecb), 0, Some(DARK));
    g.fb.text("RUST/WASM ENGINE - INSTANT LAUNCH", VW as i32 / 2, 170, 1, Color::hex(0x7cf7ff), 0, Some(DARK));
}

fn draw_fishing(g: &mut Game) {
    let fs = match &g.fish_state { Some(f) => f, None => return };
    if fs.phase == FishPhase::Wait {
        g.fb.text("WAITING...", VW as i32 / 2, 18, 1, Color::hex(0x7cf7ff), 0, Some(DARK));
        return;
    }
    if fs.phase == FishPhase::Bite {
        g.fb.text("HIT! PRESS SPACE!", VW as i32 / 2, 18, 1, Color::hex(0xffd180), 0, Some(Color::hex(0xff3e9d)));
        return;
    }
    if fs.phase != FishPhase::Reel { return; }
    const TRACK: i32 = 88;
    const BAR_H: i32 = 22;
    let px = (g.px.round() as i32 - g.cam_x + 20).clamp(12, VW as i32 - 52);
    let py = (g.py.round() as i32 - g.cam_y - 62).clamp(12, VH as i32 - 134);
    panel(&mut g.fb, px, py, 30, TRACK + 14);
    g.fb.fill_rect(px + 4, py + 7, 14, TRACK, Color::hex(0x180d33));
    g.fb.fill_rect(px + 5, py + 8, 12, TRACK - 2, Color::hex(0x075c78));
    let inside = fs.fish_y + 3.0 >= fs.bar_y && fs.fish_y + 3.0 <= fs.bar_y + BAR_H as f32;
    g.fb.fill_rect(px + 5, py + 7 + fs.bar_y.round() as i32, 12, BAR_H, if inside { Color::hex(0x00e5ff) } else { Color::hex(0x2fb3a3) });
    g.fb.fill_rect(px + 6, py + 8 + fs.bar_y.round() as i32, 3, BAR_H - 2, if inside { Color::hex(0xc2fcff) } else { Color::hex(0x7cf7ff) });
    let fy = py + 7 + fs.fish_y.round() as i32;
    g.fb.fill_rect(px + 7, fy - 1, 8, 8, DARK);
    g.fb.fill_rect(px + 8, fy, 6, 6, fs.fish_id.col());
    g.fb.fill_rect(px + 9, fy + 1, 2, 1, Color::hex(0xffffff));
    g.fb.fill_rect(px + 13, fy + 2, 2, 2, fs.fish_id.fin());
    g.fb.fill_rect(px + 21, py + 7, 6, TRACK, DARK);
    let ph = (TRACK as f32 * fs.progress).round() as i32;
    let pc = if fs.progress > 0.65 { Color::hex(0x00e5ff) } else if fs.progress > 0.3 { Color::hex(0xffd180) } else { Color::hex(0xff3e9d) };
    g.fb.fill_rect(px + 22, py + 7 + TRACK - ph, 4, ph, pc);
    g.fb.text("HOLD SPACE / CLICK", VW as i32 / 2, VH as i32 - 40, 1, Color::hex(0xfff0e6), 0, Some(DARK));
}

fn draw_shop(g: &mut Game) {
    let (x, y, w, h) = (90, 24, 220, 184);
    let list = g.shop_list();
    g.fb.fill_rect(0, 0, VW as i32, VH as i32, Color::rgba(0, 0, 0, 102));
    panel(&mut g.fb, x, y, w, h);
    g.fb.text("GENERAL STORE", x + 6, y + 6, 1, DARK, -1, None);
    g.fb.text(&format!("{}G", g.gold), x + w - 6, y + 6, 1, Color::hex(0x8a5a2b), 1, None);
    g.fb.fill_rect(x + 4, y + 15, w - 8, 1, Color::hex(0xd9b77e));
    for (i, it) in list.iter().enumerate() {
        let ry = y + 22 + i as i32 * 18;
        if i == g.shop_sel {
            g.fb.fill_rect(x + 4, ry - 1, w - 8, 17, Color::hex(0xffe9b8));
            g.fb.fill_rect(x + 4, ry - 1, 2, 17, Color::hex(0xe04f3f));
        }
        if it.is_leave {
            g.fb.text("LEAVE", x + 26, ry + 5, 1, DARK, -1, None);
            continue;
        }
        g.fb.blit(&g.assets.icons[item_icon_index(it.id)], x + 9, ry + 2);
        g.fb.text(it.name, x + 26, ry + 2, 1, DARK, -1, None);
        if !it.desc.is_empty() { g.fb.text(it.desc, x + 26, ry + 9, 1, Color::hex(0x9a7650), -1, None); }
        let pcol = if g.gold >= it.price { DARK } else { Color::hex(0xc0392b) };
        g.fb.text(&format!("{}G", it.price), x + w - 8, ry + 5, 1, pcol, 1, None);
    }
    g.fb.text("SPACE: BUY  SHIFT+SPACE: BUY 5  ESC: LEAVE", x + w / 2, y + h - 9, 1, Color::hex(0x8a5a2b), 0, None);
}

fn draw_quests(g: &mut Game) {
    let (x, y, w, h) = (64, 18, 272, 204);
    g.fb.fill_rect(0, 0, VW as i32, VH as i32, Color::rgba(18, 8, 44, 132));
    panel(&mut g.fb, x, y, w, h);
    let done_n = g.quests.iter().filter(|q| q.claimed).count();
    g.fb.text("QUEST JOURNAL", x + 8, y + 6, 1, DARK, -1, None);
    g.fb.text(&format!("{done_n}/{} CLAIMED", QUEST_DEFS.len()), x + w - 8, y + 6, 1, Color::hex(0xc9347e), 1, None);
    g.fb.fill_rect(x + 4, y + 15, w - 8, 1, Color::hex(0xff3e9d));
    for (i, def) in QUEST_DEFS.iter().enumerate() {
        let st = g.quests[i];
        let ry = y + 22 + i as i32 * 19;
        if i == g.quest_sel {
            g.fb.fill_rect(x + 4, ry - 1, w - 8, 18, Color::hex(0xffe3f1));
            g.fb.fill_rect(x + 4, ry - 1, 2, 18, Color::hex(0x00e5ff));
        }
        g.fb.text(def.name, x + 9, ry + 1, 1, if st.claimed { Color::hex(0x8c6e85) } else { DARK }, -1, None);
        g.fb.text(&format!("{} ({}/{})", def.desc, st.p, def.goal), x + 9, ry + 9, 1, if st.claimed { Color::hex(0xa88ca3) } else { Color::hex(0x7a4f6e) }, -1, None);
        g.fb.fill_rect(x + w - 98, ry + 11, 40, 3, Color::hex(0xe8c0d4));
        let pw = (40.0 * st.p as f32 / def.goal as f32).round() as i32;
        g.fb.fill_rect(x + w - 98, ry + 11, pw, 3, if st.done { Color::hex(0x00e5ff) } else { Color::hex(0xff3e9d) });
        if st.claimed {
            g.fb.text("DONE", x + w - 8, ry + 5, 1, Color::hex(0x0097a7), 1, None);
        } else if st.done {
            let bc = if ((g.tick >> 4) % 2) == 0 { Color::hex(0xff3e9d) } else { Color::hex(0xc9347e) };
            g.fb.fill_rect(x + w - 48, ry + 3, 41, 10, bc);
            g.fb.text("CLAIM", x + w - 27, ry + 5, 1, Color::hex(0xfff0e6), 0, None);
        } else {
            g.fb.text(&format!("{}G", def.reward), x + w - 8, ry + 5, 1, Color::hex(0xc9347e), 1, None);
        }
    }
    g.fb.text("SPACE / CLICK: CLAIM   J / ESC: CLOSE", x + w / 2, y + h - 8, 1, Color::hex(0x7a4f6e), 0, None);
}

fn draw_saves(g: &mut Game) {
    let (x, y, w, h) = (70, 38, 260, 164);
    g.fb.fill_rect(0, 0, VW as i32, VH as i32, Color::rgba(18, 8, 44, 148));
    panel(&mut g.fb, x, y, w, h);
    g.fb.text("SAVE SLOTS", x + 8, y + 7, 1, DARK, -1, None);
    g.fb.text(&format!("ACTIVE: S{}", g.active_slot), x + w - 8, y + 7, 1, Color::hex(0xc9347e), 1, None);
    g.fb.fill_rect(x + 4, y + 17, w - 8, 1, Color::hex(0xff3e9d));
    for i in 0..SLOT_COUNT {
        let slot = i + 1;
        let ry = y + 24 + i as i32 * 36;
        if i == g.save_sel {
            g.fb.fill_rect(x + 6, ry, w - 12, 32, Color::hex(0xffe3f1));
            g.fb.fill_rect(x + 6, ry, 2, 32, Color::hex(0x00e5ff));
        } else {
            g.fb.fill_rect(x + 6, ry, w - 12, 32, Color::hex(0xf7e6ee));
        }
        if let Some(meta) = &g.slot_meta[i] {
            let sprs = build_player_sprites(meta.char_style);
            g.fb.fill_rect(x + 11, ry + 5, 22, 22, DARK);
            g.fb.fill_rect(x + 12, ry + 6, 20, 20, Color::hex(0x3c1e59));
            g.fb.blit(&sprs[0][0], x + 16, ry + 8);
            let star = if slot == g.active_slot { " *" } else { "" };
            g.fb.text(&format!("SLOT {slot}{star}"), x + 39, ry + 5, 1, DARK, -1, None);
            g.fb.text(&format!("DAY {}  {}  {}G", meta.day, fmt_time(meta.time), meta.gold), x + 39, ry + 14, 1, Color::hex(0xc9347e), -1, None);
            g.fb.text(&format!("{}  Q:{}/{}", meta.map.name(), meta.quests_done, QUEST_DEFS.len()), x + 39, ry + 23, 1, Color::hex(0x7a4f6e), -1, None);
            g.fb.fill_rect(x + w - 36, ry + 10, 26, 12, Color::hex(0xe0245e));
            g.fb.text("DEL", x + w - 23, ry + 13, 1, Color::hex(0xfff0e6), 0, None);
        } else {
            g.fb.text(&format!("SLOT {slot} - EMPTY"), x + 13, ry + 8, 1, Color::hex(0x8c6e85), -1, None);
            g.fb.text("PRESS SPACE / CLICK TO START", x + 13, ry + 19, 1, Color::hex(0x0097a7), -1, None);
        }
    }
    g.fb.text("SPACE / CLICK: LOAD OR NEW   L / ESC: CLOSE", x + w / 2, y + h - 10, 1, Color::hex(0x7a4f6e), 0, None);
}

fn draw_char_creator(g: &mut Game) {
    let (x, y, w, h) = (68, 24, 264, 192);
    g.fb.fill_rect(0, 0, VW as i32, VH as i32, Color::rgba(18, 8, 44, 153));
    panel(&mut g.fb, x, y, w, h);
    let title = if g.char_from_new { format!("CREATE CHARACTER - SLOT {}", g.active_slot) } else { format!("CHARACTER STYLE - SLOT {}", g.active_slot) };
    g.fb.text(&title, x + 10, y + 7, 1, DARK, -1, None);
    g.fb.fill_rect(x + 4, y + 17, w - 8, 1, Color::hex(0xff3e9d));

    let (px, py, pw, ph) = (x + 14, y + 28, 72, 114);
    g.fb.fill_rect(px - 1, py - 1, pw + 2, ph + 2, Color::hex(0x1b0b33));
    g.fb.vgrad3(px, py, pw, ph, Color::hex(0x2a124a), Color::hex(0x6b2069), 0.65, Color::hex(0xff6e7f));
    g.fb.fill_rect(px + 12, py + 88, 48, 3, Color::hex(0x00e5ff));
    g.fb.fill_rect(px + 20, py + 84, 32, 5, Color::rgba(0, 0, 0, 90));
    let dir_seq = [0usize, 3, 1, 2];
    let pdir = dir_seq[((g.tick / 90) % 4) as usize];
    let pframe = if ((g.tick / 14) % 2) == 1 { 1 } else { 2 };
    g.fb.blit_scaled(&g.player_spr[pdir][pframe], px + 18, py + 28, 3);
    g.fb.text(&format!("SLOT {}", g.active_slot), px + pw / 2, py + 98, 1, Color::hex(0xfff0e6), 0, Some(DARK));

    let rx = x + 100;
    for (i, label) in CHAR_ROW_LABELS.iter().enumerate() {
        let ry = y + 26 + i as i32 * 19;
        let active = i == g.char_sel;
        if active {
            g.fb.fill_rect(rx - 4, ry - 1, 158, 16, Color::hex(0xffe3f1));
            g.fb.fill_rect(rx - 4, ry - 1, 2, 16, Color::hex(0x00e5ff));
        }
        g.fb.text(label, rx + 2, ry + 5, 1, if active { DARK } else { Color::hex(0x5a3a5e) }, -1, None);
        g.fb.text("<", rx + 68, ry + 5, 1, Color::hex(0xc9347e), 0, None);
        let idx = g.char_style.field(i);
        if i == 1 {
            g.fb.text(CHAR_STYLES[idx], rx + 106, ry + 5, 1, DARK, 0, None);
        } else {
            let sw = match i {
                0 => CHAR_SKIN[idx],
                2 => CHAR_HAIR[idx],
                3 => CHAR_SHIRT[idx],
                4 => CHAR_TRIM[idx],
                5 => CHAR_PANTS[idx],
                _ => CHAR_SHOES[idx],
            };
            g.fb.fill_rect(rx + 84, ry + 2, 44, 10, DARK);
            g.fb.fill_rect(rx + 85, ry + 3, 42, 8, sw);
        }
        g.fb.text(">", rx + 144, ry + 5, 1, Color::hex(0xc9347e), 0, None);
    }

    let by = y + h - 24;
    g.fb.fill_rect(x + 14, by, 72, 15, DARK);
    g.fb.fill_rect(x + 15, by + 1, 70, 13, Color::hex(0x5c2d7a));
    g.fb.text("RANDOM (R)", x + 50, by + 5, 1, Color::hex(0xfff0e6), 0, None);

    g.fb.fill_rect(x + w - 110, by, 96, 15, DARK);
    g.fb.fill_rect(x + w - 109, by + 1, 94, 13, Color::hex(0xff3e9d));
    g.fb.text(if g.char_from_new { "START FARM" } else { "SAVE STYLE" }, x + w - 62, by + 5, 1, Color::hex(0xfff0e6), 0, None);
}

fn draw_npc_dialog(g: &mut Game) {
    let dlg = match &g.npc_dialog { Some(d) => d, None => return };
    let (x, y, w, h) = (18, 158, 364, 76);
    panel(&mut g.fb, x, y, w, h);
    let px = x + 8;
    let py = y + 7;
    g.fb.fill_rect(px - 2, py - 2, 52, 52, Color::hex(0x1b0b33));
    g.fb.fill_rect(px - 1, py - 1, 50, 50, Color::hex(0x00e5ff));
    g.fb.blit_scaled(&g.assets.scarlett_portrait, px, py, 2);
    let hearts = g.scarlett_hearts();
    for i in 0..5 {
        draw_pixel_heart(&mut g.fb, px + 2 + i * 9, py + 53, i < hearts);
    }

    let rx = x + 68;
    g.fb.text(&format!("SCARLETT - {}", g.scarlett_rank()), rx, y + 7, 1, Color::hex(0xc9347e), -1, None);
    g.fb.text(dlg.tag, x + w - 8, y + 7, 1, Color::hex(0x0097a7), 1, None);
    g.fb.fill_rect(rx, y + 15, w - 76, 1, Color::hex(0xff3e9d));

    for (i, ln) in wrap_text(&dlg.text, 68).iter().take(4).enumerate() {
        g.fb.text(ln, rx, y + 20 + i as i32 * 8, 1, DARK, -1, None);
    }

    let acts = g.npc_actions();
    let sel = g.npc_sel.min(acts.len().saturating_sub(1));
    let by = y + h - 17;
    let mut bx = rx;
    for (i, (_, label)) in acts.iter().enumerate() {
        let bw = (label.len() as i32 * 4 + 14).max(40);
        let active = i == sel;
        g.fb.fill_rect(bx, by, bw, 13, if active { Color::hex(0x1b0b33) } else { Color::hex(0xd9b5c8) });
        g.fb.fill_rect(bx + 1, by + 1, bw - 2, 11, if active { Color::hex(0xff3e9d) } else { Color::hex(0xf7e1ec) });
        if active { g.fb.fill_rect(bx + 1, by + 1, bw - 2, 1, Color::hex(0x00e5ff)); }
        g.fb.text(label, bx + bw / 2, by + 4, 1, if active { Color::hex(0xfff0e6) } else { DARK }, 0, None);
        bx += bw + 6;
    }
    if g.scarlett.gifted_today {
        g.fb.text("GIFTED TODAY", x + w - 8, y + h - 13, 1, Color::hex(0x8c5e7d), 1, None);
    }
}

fn draw_dialog(g: &mut Game) {
    let (x, y, w, h) = (40, VH as i32 - 64, VW as i32 - 80, 38);
    panel(&mut g.fb, x, y, w, h);
    g.fb.text("GO TO BED FOR THE NIGHT?", x + w / 2, y + 7, 1, DARK, 0, None);
    for (i, o) in ["YES", "NO"].iter().enumerate() {
        let bx = if i == 0 { x + w / 4 } else { x + w * 3 / 4 };
        if g.dlg_sel == i {
            g.fb.fill_rect(bx - 18, y + 20, 36, 12, Color::hex(0xffe9b8));
            g.fb.text(">", bx - 14, y + 23, 1, Color::hex(0xe04f3f), -1, None);
        }
        g.fb.text(o, bx, y + 23, 1, DARK, 0, None);
    }
}

fn draw_summary(g: &mut Game) {
    g.fb.vgrad3(0, 0, VW as i32, VH as i32, Color::hex(0x14082e), Color::hex(0x3a145c), 0.6, Color::hex(0xc9347e));
    for i in 0..65i32 {
        if (g.tick as f32 * 0.05 + i as f32).sin() > -0.3 {
            let col = if i % 5 == 0 { Color::hex(0x00e5ff) } else if i % 3 == 0 { Color::hex(0xffb3d6) } else { Color::hex(0xfff0e6) };
            g.fb.fill_rect((hash(i, 1) * VW as f32) as i32, (hash(1, i) * VH as f32 * 0.65) as i32, 1, 1, col);
        }
    }
    let sum = match &g.summary { Some(s) => s, None => return };
    let (x, y, w, h) = (90, 24, 220, 188);
    panel(&mut g.fb, x, y, w, h);
    g.fb.text(&format!("END OF DAY {}", sum.day), x + w / 2, y + 7, 2, DARK, 0, None);
    g.fb.text("SHIPPED ITEMS", x + 8, y + 26, 1, Color::hex(0xc9347e), -1, None);
    let mut ly = y + 36;
    if sum.lines.is_empty() {
        g.fb.text("NOTHING SHIPPED TODAY", x + w / 2, ly + 4, 1, Color::hex(0x8c5e7d), 0, None);
    }
    for l in sum.lines.iter().take(8) {
        g.fb.blit(&g.assets.icons[item_icon_index(l.id)], x + 8, ly - 3);
        g.fb.text(&format!("{} X{}", l.id.name(), l.n), x + 24, ly, 1, DARK, -1, None);
        g.fb.text(&format!("{}G", l.g), x + w - 8, ly, 1, DARK, 1, None);
        ly += 14;
    }
    g.fb.fill_rect(x + 6, y + h - 46, w - 12, 1, Color::hex(0xff3e9d));
    g.fb.text("TOTAL EARNED", x + 8, y + h - 40, 1, DARK, -1, None);
    g.fb.text(&format!("{}G", sum.total), x + w - 8, y + h - 40, 1, Color::hex(0x0097a7), 1, None);
    if g.passed_out {
        g.fb.text(&format!("PASSED OUT: -{}G", g.penalty), x + w / 2, y + h - 28, 1, Color::hex(0xe0245e), 0, None);
    }
    if ((g.tick >> 5) % 2) == 0 {
        g.fb.text("PRESS SPACE OR TAP TO CONTINUE", x + w / 2, y + h - 14, 1, Color::hex(0xc9347e), 0, None);
    }
}
