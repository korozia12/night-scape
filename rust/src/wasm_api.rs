// Zero-overhead C-ABI exports for WebAssembly (wasm32-unknown-unknown).

use crate::data::*;
use crate::game::{Game, Mode};
use crate::render::render_game;

static mut GAME: Option<Game> = None;
static mut SAVE_BUF: Vec<u8> = Vec::new();
static mut LOAD_BUF: Vec<u8> = Vec::new();

#[inline]
fn game_mut() -> &'static mut Game {
    unsafe { GAME.as_mut().expect("ns_init not called") }
}

#[no_mangle]
pub extern "C" fn ns_init(seed: u32) {
    unsafe {
        GAME = Some(Game::new(seed as u64 ^ 0x5EED_CAFE_BABE_1234));
    }
}

#[no_mangle]
pub extern "C" fn ns_width() -> u32 { VW as u32 }

#[no_mangle]
pub extern "C" fn ns_height() -> u32 { VH as u32 }

#[no_mangle]
pub extern "C" fn ns_step() { game_mut().step(); }

#[no_mangle]
pub extern "C" fn ns_render() { render_game(game_mut()); }

#[no_mangle]
pub extern "C" fn ns_fb_ptr() -> *const u8 { game_mut().fb.data.as_ptr() }

#[no_mangle]
pub extern "C" fn ns_fb_len() -> u32 { game_mut().fb.data.len() as u32 }

#[no_mangle]
pub extern "C" fn ns_set_keys(mask: u32) { game_mut().keys = mask; }

#[no_mangle]
pub extern "C" fn ns_press(bit: u32) { game_mut().pressed |= bit; }

#[no_mangle]
pub extern "C" fn ns_select_slot(slot: u32) {
    let g = game_mut();
    if (slot as usize) < SLOTS && g.mode == Mode::Play {
        g.sel = slot as usize;
        g.sfx(SFX_SELECT);
    }
}

#[no_mangle]
pub extern "C" fn ns_wheel(dir: i32) {
    let g = game_mut();
    if g.mode == Mode::Play {
        let step = if dir > 0 { 1 } else { SLOTS - 1 };
        g.sel = (g.sel + step) % SLOTS;
        g.sfx(SFX_SELECT);
    }
}

#[no_mangle]
pub extern "C" fn ns_mouse_move(x: f32, y: f32, active: u32) {
    let g = game_mut();
    g.mouse_x = x;
    g.mouse_y = y;
    g.mouse_active = active != 0;
}

#[no_mangle]
pub extern "C" fn ns_mouse_up() {
    let g = game_mut();
    if let Some(fs) = g.fish_state.as_mut() { fs.holding = false; }
}

#[no_mangle]
pub extern "C" fn ns_click(x: f32, y: f32) {
    let g = game_mut();
    g.mouse_x = x;
    g.mouse_y = y;
    g.click(x, y);
}

#[no_mangle]
pub extern "C" fn ns_btn_save() {
    let g = game_mut();
    if g.mode != Mode::Title { g.mark_save(true); g.sfx(SFX_SELECT); }
    else { g.toast("Start or load a save first."); }
}

#[no_mangle]
pub extern "C" fn ns_btn_saves() {
    let g = game_mut();
    g.save_sel = g.active_slot.saturating_sub(1);
    g.mode = Mode::Saves;
    g.sfx(SFX_SELECT);
}

#[no_mangle]
pub extern "C" fn ns_btn_style() {
    let g = game_mut();
    if g.mode != Mode::Title {
        g.char_from_new = false;
        g.char_sel = 0;
        g.mode = Mode::Char;
        g.sfx(SFX_SELECT);
    } else {
        g.toast("Start or load a save first.");
    }
}

#[no_mangle]
pub extern "C" fn ns_btn_new() {
    let g = game_mut();
    let slot = g.active_slot;
    g.new_game(slot, false);
    g.char_from_new = true;
    g.char_sel = 0;
    g.mode = Mode::Char;
    g.sfx(SFX_SELECT);
}

#[no_mangle]
pub extern "C" fn ns_active_slot() -> u32 { game_mut().active_slot as u32 }

#[no_mangle]
pub extern "C" fn ns_mode() -> u32 { game_mut().mode as u32 }

#[no_mangle]
pub extern "C" fn ns_is_night() -> u32 { (game_mut().time >= 1200) as u32 }

#[no_mangle]
pub extern "C" fn ns_pop_sfx() -> u32 {
    let g = game_mut();
    if g.sfx_queue.is_empty() { 0 } else { g.sfx_queue.remove(0) as u32 }
}

#[no_mangle]
pub extern "C" fn ns_take_save_dirty() -> u32 {
    let g = game_mut();
    if let Some((slot, _)) = g.save_dirty.take() {
        let s = g.serialize_save();
        unsafe { SAVE_BUF = s.into_bytes(); }
        g.sync_current_slot_meta();
        slot as u32
    } else {
        0
    }
}

#[no_mangle]
pub extern "C" fn ns_save_buf_ptr() -> *const u8 { unsafe { SAVE_BUF.as_ptr() } }

#[no_mangle]
pub extern "C" fn ns_save_buf_len() -> u32 { unsafe { SAVE_BUF.len() as u32 } }

#[no_mangle]
pub extern "C" fn ns_take_load_req() -> u32 { game_mut().request_load_slot.take().unwrap_or(0) as u32 }

#[no_mangle]
pub extern "C" fn ns_take_delete_req() -> u32 { game_mut().request_delete_slot.take().unwrap_or(0) as u32 }

#[no_mangle]
pub extern "C" fn ns_alloc_load_buf(len: u32) -> *mut u8 {
    unsafe {
        LOAD_BUF.clear();
        LOAD_BUF.resize(len as usize, 0);
        LOAD_BUF.as_mut_ptr()
    }
}

#[no_mangle]
pub extern "C" fn ns_apply_load(slot: u32) -> u32 {
    let g = game_mut();
    let ok = unsafe {
        match core::str::from_utf8(&LOAD_BUF) {
            Ok(s) => g.deserialize_save(slot as usize, s),
            Err(_) => false,
        }
    };
    if ok {
        g.toast(format!("Loaded Slot {} (Day {}).", g.active_slot, g.day));
        g.mode = Mode::Play;
        g.sfx(SFX_SELECT);
        1
    } else {
        0
    }
}

#[no_mangle]
pub extern "C" fn ns_set_slot_meta(slot: u32) {
    let g = game_mut();
    unsafe {
        if let Ok(s) = core::str::from_utf8(&LOAD_BUF) {
            g.set_slot_meta_from_save(slot as usize, s);
        }
    }
}

#[no_mangle]
pub extern "C" fn ns_clear_slot_meta(slot: u32) {
    let g = game_mut();
    let i = slot.saturating_sub(1) as usize;
    if i < SLOT_COUNT {
        g.slot_exists[i] = false;
        g.slot_meta[i] = None;
        g.toast(format!("Deleted Slot {slot}."));
    }
}
