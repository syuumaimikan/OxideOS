#![no_main]

mod font;

use uefi::boot::{self, OpenProtocolAttributes, OpenProtocolParams, ScopedProtocol};
use uefi::prelude::*;
use uefi::proto::console::gop::GraphicsOutput;

struct Window {
    title: &'static str,
    x: usize,
    y: usize,
    width: usize,
    height: usize,
}

fn put_pixel(fb_ptr: *mut u8, stride: usize, x: usize, y: usize, r: u8, g: u8, b: u8) {
    let offset = (y * stride + x) * 4;

    unsafe {
        *fb_ptr.add(offset + 0) = b;
        *fb_ptr.add(offset + 1) = g;
        *fb_ptr.add(offset + 2) = r;
        *fb_ptr.add(offset + 3) = 0;
    }
}

fn draw_rect(
    fb_ptr: *mut u8,
    stride: usize,
    x: usize,
    y: usize,
    w: usize,
    h: usize,
    r: u8,
    g: u8,
    b: u8,
) {
    for yy in y..(y + h) {
        for xx in x..(x + w) {
            put_pixel(fb_ptr, stride, xx, yy, r, g, b);
        }
    }
}

fn draw_window(fb_ptr: *mut u8, stride: usize, x: usize, y: usize, w: usize, h: usize) {
    draw_rect(fb_ptr, stride, x, y, w, h, 220, 220, 220);
    draw_rect(fb_ptr, stride, x, y, w, 24, 40, 80, 200);
    // 枠線
    draw_rect(fb_ptr, stride, x, y, w, 2, 0, 0, 0);
    draw_rect(fb_ptr, stride, x, y + h - 2, w, 2, 0, 0, 0);
    draw_rect(fb_ptr, stride, x, y, 2, h, 0, 0, 0);
    draw_rect(fb_ptr, stride, x + w - 2, y, 2, h, 0, 0, 0);
}

fn draw_window_struct(fb_ptr: *mut u8, stride: usize, window: &Window) {
    draw_window(
        fb_ptr,
        stride,
        window.x,
        window.y,
        window.width,
        window.height,
    );

    draw_text(fb_ptr, stride, window.x + 8, window.y + 8, window.title);
}

fn draw_char_t(fb_ptr: *mut u8, stride: usize, x: usize, y: usize) {
    let bitmap = [
        0b11111111, 0b00011000, 0b00011000, 0b00011000, 0b00011000, 0b00011000, 0b00011000,
        0b00000000,
    ];

    for (row, bits) in bitmap.iter().enumerate() {
        for col in 0..8 {
            if bits & (1 << (7 - col)) != 0 {
                put_pixel(fb_ptr, stride, x + col, y + row, 255, 255, 255);
            }
        }
    }
}

fn draw_char(fb_ptr: *mut u8, stride: usize, x: usize, y: usize, ch: char) {
    let bitmap = match ch {
        'T' => &font::FONT_T,
        'e' => &font::FONT_E,
        'r' => &font::FONT_R,
        _ => return,
    };

    for (row, bits) in bitmap.iter().enumerate() {
        for col in 0..8 {
            if bits & (1 << (7 - col)) != 0 {
                put_pixel(fb_ptr, stride, x + col, y + row, 255, 255, 255);
            }
        }
    }
}

fn draw_text(fb_ptr: *mut u8, stride: usize, x: usize, y: usize, text: &str) {
    let mut cursor_x = x;

    for ch in text.chars() {
        draw_char(fb_ptr, stride, cursor_x, y, ch);

        cursor_x += 8;
    }
}

#[entry]
fn main() -> Status {
    uefi::println!("OxideOS booted");

    let gop_handle = match boot::get_handle_for_protocol::<GraphicsOutput>() {
        Ok(handle) => {
            uefi::println!("GOP handle OK");
            handle
        }
        Err(e) => {
            uefi::println!("GOP handle Error: {:?}", e.status());
            loop {}
        }
    };

    let image_handle = boot::image_handle();

    let mut gop: ScopedProtocol<GraphicsOutput> = unsafe {
        match boot::open_protocol(
            OpenProtocolParams {
                handle: gop_handle,
                agent: image_handle,
                controller: None,
            },
            OpenProtocolAttributes::GetProtocol,
        ) {
            Ok(gop) => {
                uefi::println!("GOP open OK");
                gop
            }
            Err(e) => {
                uefi::println!("GOP open Error: {:?}", e.status());
                loop {}
            }
        }
    };

    let mode = gop.current_mode_info();
    let (width, height) = mode.resolution();

    uefi::println!("Resolution: {}x{}", width, height);

    let stride = mode.stride();

    let mut fb = gop.frame_buffer();

    uefi::println!("Framebuffer size: {} bytes", fb.size());

    let fb_size = fb.size();
    let fb_ptr = fb.as_mut_ptr();

    unsafe {
        for i in (0..fb_size).step_by(4) {
            *fb_ptr.add(i + 0) = 255;
            *fb_ptr.add(i + 1) = 0;
            *fb_ptr.add(i + 2) = 0;
            *fb_ptr.add(i + 3) = 0;
        }
    }

    let windows = [
        Window {
            title: "Ter",
            x: 100,
            y: 100,
            width: 400,
            height: 300,
        },
    ];

    for w in &windows {
        draw_window_struct(fb_ptr, stride, w);
    }

    loop {}
}
