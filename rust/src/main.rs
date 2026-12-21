// Native desktop CLI runner & fast-launch benchmark for Night Scape (zero external deps).
// Supports:
//   night-scape            -> prints cold-start & frame benchmark + interactive smoke check
//   night-scape --bench    -> runs 600 simulation+render frames and prints timing stats
//   night-scape --serve    -> launches a zero-dep local HTTP server on :8080 for the WASM web build

use std::env;
use std::fs;
use std::io::{Read, Write};
use std::net::TcpListener;
use std::path::Path;
use std::time::Instant;

use night_scape::data::{K_RIGHT, K_USE, MapId};
use night_scape::game::{Game, Mode};
use night_scape::render::render_game;

fn run_bench(frames: u32) {
    let t0 = Instant::now();
    let mut game = Game::new(0x1234_5678);
    let init_ms = t0.elapsed().as_secs_f64() * 1000.0;

    // Enter Vice Farm gameplay
    game.new_game(1, false);
    game.mode = Mode::Play;
    game.update_camera();

    let t1 = Instant::now();
    for _ in 0..frames {
        game.step();
        render_game(&mut game);
    }
    let elapsed = t1.elapsed().as_secs_f64() * 1000.0;
    let per_frame = elapsed / frames as f64;
    let fps = 1000.0 / per_frame;

    // Quick Scarlett interaction smoke check
    game.px = game.scarlett.x - 16.0;
    game.py = game.scarlett.y;
    game.pdir = 3;
    game.pressed |= K_USE;
    game.step();
    let talked = game.mode == Mode::Npc && game.scarlett.talked_today;
    let save_len = game.serialize_save().len();

    println!("Night Scape v2.0 (Rust Native Runner)");
    println!("  Cold init time : {init_ms:.3} ms");
    println!("  Rendered frames: {frames} (400x240 RGBA software framebuffer)");
    println!("  Avg frame time : {per_frame:.3} ms ({fps:.1} FPS headroom)");
    println!("  Map/Scarlett   : {:?}, hearts={}/5, talk_ok={talked}", game.cur_map, game.scarlett_hearts());
    println!("  Save size      : {save_len} bytes (NS2 compact format)");

    // Test round-trip save/load
    let raw = game.serialize_save();
    let mut g2 = Game::new(99);
    let ok = g2.deserialize_save(1, &raw);
    assert!(ok, "Save round-trip failed!");
    assert_eq!(g2.cur_map, MapId::Farm);
    assert_eq!(g2.scarlett.talked_today, true);
    assert_eq!(g2.scarlett.pts, 15);

    // Quick move right check
    g2.mode = Mode::Play;
    g2.keys |= K_RIGHT;
    g2.step();
    println!("  Save round-trip: OK (scarlett pts={})", g2.scarlett.pts);
}

fn serve_dir(port: u16) {
    let addr = format!("127.0.0.1:{port}");
    let listener = TcpListener::bind(&addr).expect("failed to bind HTTP server");
    println!("Night Scape Rust/WASM server listening at http://{addr}/play.html");
    for stream in listener.incoming().flatten() {
        let mut s = stream;
        let mut buf = [0u8; 2048];
        let n = s.read(&mut buf).unwrap_or(0);
        if n == 0 { continue; }
        let req = String::from_utf8_lossy(&buf[..n]);
        let path_raw = req.lines().next().and_then(|l| l.split_whitespace().nth(1)).unwrap_or("/");
        let clean = path_raw.split('?').next().unwrap_or("/");
        let rel = if clean == "/" { "play.html" } else { clean.trim_start_matches('/') };
        if rel.contains("..") { continue; }
        let p = Path::new(rel);
        if let Ok(bytes) = fs::read(p) {
            let ct = match p.extension().and_then(|e| e.to_str()).unwrap_or("") {
                "html" => "text/html; charset=utf-8",
                "wasm" => "application/wasm",
                "js" => "application/javascript",
                "jpg" | "jpeg" => "image/jpeg",
                "png" => "image/png",
                "zip" => "application/zip",
                "txt" => "text/plain; charset=utf-8",
                _ => "application/octet-stream",
            };
            let hdr = format!("HTTP/1.1 200 OK\r\nContent-Type: {ct}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n", bytes.len());
            let _ = s.write_all(hdr.as_bytes());
            let _ = s.write_all(&bytes);
        } else {
            let _ = s.write_all(b"HTTP/1.1 404 Not Found\r\nContent-Length: 9\r\nConnection: close\r\n\r\nNot Found");
        }
    }
}

fn main() {
    let args: Vec<String> = env::args().collect();
    if args.iter().any(|a| a == "--serve") {
        let port = args.iter().position(|a| a == "--port").and_then(|i| args.get(i + 1)).and_then(|s| s.parse().ok()).unwrap_or(8080);
        serve_dir(port);
    } else if args.iter().any(|a| a == "--bench") {
        run_bench(600);
    } else {
        run_bench(120);
        println!("Tip: run with --bench for 600-frame benchmark or --serve [--port 8080] to host the WASM build.");
    }
}
