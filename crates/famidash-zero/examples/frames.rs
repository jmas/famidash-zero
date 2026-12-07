//! Renders frames from the ROM for review. Not part of the app.
use std::io::BufWriter;

use famidash_zero::core::{self, Core, HEIGHT, WIDTH};

fn clock(core: &mut Core, n: usize, pad: u8) {
    for _ in 0..n {
        core.run(pad).expect("frame");
    }
}

fn dump(core: &Core, path: &str) {
    std::fs::write(path, core.ram()).expect("ram");
}

fn save(core: &Core, path: &str) {
    let colors = core::colors();
    let f = std::fs::File::create(path).expect("png");
    let mut enc = png::Encoder::new(BufWriter::new(f), WIDTH as u32, HEIGHT as u32);
    enc.set_color(png::ColorType::Rgba);
    enc.set_depth(png::BitDepth::Eight);
    let mut w = enc.write_header().expect("header");
    let mut data = vec![0u8; WIDTH * HEIGHT * 4];
    for y in 0..HEIGHT {
        for x in 0..WIDTH {
            let c = colors[core.pixel(x, y)];
            let o = (y * WIDTH + x) * 4;
            data[o] = ((c >> 11) as u8 & 0x1F) << 3;
            data[o + 1] = ((c >> 5) as u8 & 0x3F) << 2;
            data[o + 2] = (c as u8 & 0x1F) << 3;
            data[o + 3] = 0xFF;
        }
    }
    w.write_image_data(&data).expect("pixels");
    println!("{path}");
}

fn press(core: &mut Core, pad: u8, n: usize, after: usize) {
    clock(core, n, pad);
    clock(core, after, 0);
}

fn main() {
    let rom = std::env::args()
        .nth(1)
        .unwrap_or_else(|| "/tmp/rom/famidash.nes".into());
    let dir = std::env::args()
        .nth(2)
        .unwrap_or_else(|| "/tmp/fam-frames".into());
    std::fs::create_dir_all(&dir).expect("dir");
    let skip: usize = std::env::args()
        .nth(3)
        .and_then(|s| s.parse().ok())
        .unwrap_or(0);
    let bytes = std::fs::read(rom).expect("rom");
    let mut core = Core::new(&bytes).expect("core");
    if let Some(save) = std::env::args().nth(4) {
        let data = std::fs::read(save).expect("save");
        core.load_save(&data);
        println!("loaded {} save bytes", data.len());
    }
    clock(&mut core, 1200, 0);
    save(&core, &format!("{dir}/00-safety.png"));
    dump(&core, &format!("{dir}/00-safety.ram"));
    press(&mut core, core::START, 6, 1600);
    save(&core, &format!("{dir}/01-menu.png"));
    dump(&core, &format!("{dir}/01-menu.ram"));
    press(&mut core, core::START, 6, 90);
    save(&core, &format!("{dir}/02-select.png"));
    dump(&core, &format!("{dir}/02-select.ram"));
    for _ in 0..skip {
        press(&mut core, core::RIGHT, 4, 30);
    }
    if skip > 0 {
        save(&core, &format!("{dir}/02b-later-select.png"));
    }
    press(&mut core, core::A, 6, 120);
    save(&core, &format!("{dir}/03-level.png"));
    dump(&core, &format!("{dir}/03-level.ram"));
    clock(&mut core, 60, core::A);
    save(&core, &format!("{dir}/04-jump.png"));
    if let Some(save) = core.save() {
        std::fs::write(format!("{dir}/famidash-zero.sav"), &save).expect("save");
        println!("save {} bytes", save.len());
    }
}
