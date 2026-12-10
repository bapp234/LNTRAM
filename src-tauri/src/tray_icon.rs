use tauri::image::Image;

const SIZE: usize = 32;

/// 5x7 crisp bitmap glyphs for digits 0-9 (each row uses lowest 5 bits, MSB on left).
const DIGITS: [[u8; 7]; 10] = [
    [0b01110, 0b10001, 0b10011, 0b10101, 0b11001, 0b10001, 0b01110], // 0
    [0b00100, 0b01100, 0b00100, 0b00100, 0b00100, 0b00100, 0b01110], // 1
    [0b01110, 0b10001, 0b00001, 0b00110, 0b01000, 0b10000, 0b11111], // 2
    [0b11110, 0b00001, 0b00001, 0b01110, 0b00001, 0b00001, 0b11110], // 3
    [0b00010, 0b00110, 0b01010, 0b10010, 0b11111, 0b00010, 0b00010], // 4
    [0b11111, 0b10000, 0b11110, 0b00001, 0b00001, 0b10001, 0b01110], // 5
    [0b01110, 0b10000, 0b11110, 0b10001, 0b10001, 0b10001, 0b01110], // 6
    [0b11111, 0b00001, 0b00010, 0b00100, 0b01000, 0b01000, 0b01000], // 7
    [0b01110, 0b10001, 0b10001, 0b01110, 0b10001, 0b10001, 0b01110], // 8
    [0b01110, 0b10001, 0b10001, 0b01111, 0b00001, 0b00001, 0b01110], // 9
];

fn set_px(buf: &mut [u8], x: usize, y: usize, rgba: [u8; 4]) {
    if x >= SIZE || y >= SIZE {
        return;
    }
    let idx = (y * SIZE + x) * 4;
    buf[idx..idx + 4].copy_from_slice(&rgba);
}

fn draw_digit(buf: &mut [u8], digit: usize, ox: usize, oy: usize, scale: usize, color: [u8; 4]) {
    let glyph = DIGITS[digit.min(9)];
    for (row_idx, &bits) in glyph.iter().enumerate() {
        for col in 0..5 {
            if (bits & (1 << (4 - col))) != 0 {
                for sy in 0..scale {
                    for sx in 0..scale {
                        set_px(buf, ox + col * scale + sx, oy + row_idx * scale + sy, color);
                    }
                }
            }
        }
    }
}

/// Renders a crisp 32x32 RGBA tray icon displaying the current RAM percentage (0..99).
pub fn render_ram_percent_icon(pct: u32) -> Image<'static> {
    let clamped = pct.min(99);
    let mut buf = vec![0u8; SIZE * SIZE * 4];

    let accent: [u8; 4] = if clamped >= 85 {
        [224, 90, 102, 255] // red
    } else if clamped >= 70 {
        [226, 163, 54, 255] // amber
    } else {
        [56, 184, 124, 255] // green
    };
    let bg: [u8; 4] = [20, 23, 29, 255];
    let fg: [u8; 4] = [248, 250, 252, 255];

    // Fill dark badge + colored bottom bar & top/side thin border
    for y in 1..(SIZE - 1) {
        for x in 1..(SIZE - 1) {
            let is_corner = (x == 1 || x == SIZE - 2) && (y == 1 || y == SIZE - 2);
            if is_corner {
                continue;
            }
            if y >= SIZE - 5 {
                set_px(&mut buf, x, y, accent);
            } else if x == 1 || x == SIZE - 2 || y == 1 {
                set_px(&mut buf, x, y, [52, 58, 70, 255]);
            } else {
                set_px(&mut buf, x, y, bg);
            }
        }
    }

    // Draw 2-digit percentage (scale 2 -> each digit 10x14, total width 22px, centered)
    let tens = (clamped / 10) as usize;
    let ones = (clamped % 10) as usize;
    if tens > 0 {
        draw_digit(&mut buf, tens, 5, 7, 2, fg);
        draw_digit(&mut buf, ones, 17, 7, 2, fg);
    } else {
        draw_digit(&mut buf, ones, 11, 7, 2, fg);
    }

    Image::new_owned(buf, SIZE as u32, SIZE as u32)
}
