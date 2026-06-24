#![no_main]

use uefi::boot::{self, MemoryType, OpenProtocolAttributes, OpenProtocolParams, ScopedProtocol};
use uefi::mem::memory_map::MemoryMap;
use uefi::prelude::*;
use uefi::proto::console::gop::GraphicsOutput;

static mut NEXT_PAGE: u64 = 0;
const PAGE_COUNT: usize = 1024;
static mut BITMAP: [u8; PAGE_COUNT] = [0; PAGE_COUNT];
static mut BASE_ADDR: u64 = 0;
static mut HEAP_START: u64 = 0;
static mut HEAP_OFFSET: u64 = 0;

struct Window {
    title: &'static str,
    x: usize,
    y: usize,
    width: usize,
    height: usize,
}

fn alloc_page() -> Option<u64> {
    unsafe {
        for i in 0..PAGE_COUNT {
            if BITMAP[i] == 0 {
                BITMAP[i] = 1;

                return Some(BASE_ADDR + (i as u64 * 0x1000));
            }
        }
    }

    None
}

fn free_page(addr: u64) {
    unsafe {
        let page = ((addr - BASE_ADDR) / 0x1000) as usize;

        if page < PAGE_COUNT {
            BITMAP[page] = 0;
        }
    }
}

fn heap_alloc(size: u64) -> Option<u64> {
    unsafe {
        let addr = HEAP_START + HEAP_OFFSET;

        HEAP_OFFSET += size;

        Some(addr)
    }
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
}

#[entry]
fn main() -> Status {
    uefi::println!("OxideOS booted");

    let gop_handle = boot::get_handle_for_protocol::<GraphicsOutput>().unwrap();
    let image_handle = boot::image_handle();

    let mut gop: ScopedProtocol<GraphicsOutput> = unsafe {
        boot::open_protocol(
            OpenProtocolParams {
                handle: gop_handle,
                agent: image_handle,
                controller: None,
            },
            OpenProtocolAttributes::GetProtocol,
        )
        .unwrap()
    };

    let mode = gop.current_mode_info();
    let (width, height) = mode.resolution();
    let stride = mode.stride();

    uefi::println!("Resolution: {}x{}", width, height);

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

    let heap_page = alloc_page().unwrap();

    unsafe {
        HEAP_START = heap_page;
        HEAP_OFFSET = 0;
    }

    uefi::println!("Heap Start: 0x{:x}", heap_page);

    let memory_map = boot::memory_map(MemoryType::LOADER_DATA).unwrap();

    let mut count = 0;
    let mut usable_count = 0;
    let mut usable_pages: u64 = 0;
    let mut first_page: Option<u64> = None;

    for desc in memory_map.entries() {
        count += 1;

        if desc.ty == MemoryType::CONVENTIONAL {
            usable_count += 1;
            usable_pages += desc.page_count;

            if first_page.is_none() {
                first_page = Some(desc.phys_start);
            }
        }
    }

    uefi::println!("Memory Regions: {}", count);
    uefi::println!("Usable Regions: {}", usable_count);
    uefi::println!("Usable Memory: {} MB", usable_pages * 4096 / 1024 / 1024);

    if let Some(addr) = first_page {
        uefi::println!("First Usable Page: 0x{:x}", addr);

        unsafe {
            NEXT_PAGE = addr;
        }
    }
    if let Some(addr) = first_page {
        unsafe {
            BASE_ADDR = addr;
        }
    }

    let p1 = alloc_page().unwrap();
    let p2 = alloc_page().unwrap();
    let p3 = alloc_page().unwrap();

    uefi::println!("P1=0x{:x}", p1);
    uefi::println!("P2=0x{:x}", p2);
    uefi::println!("P3=0x{:x}", p3);

    free_page(p2);

    let p4 = alloc_page().unwrap();

    uefi::println!("P4=0x{:x}", p4);

    let page = alloc_page().unwrap();

    uefi::println!("Allocated page: 0x{:x}", page);

    unsafe {
        let ptr = page as *mut u64;

        *ptr = 12345;
    }

    unsafe {
        let ptr = page as *mut u64;

        let value = *ptr;

        uefi::println!("Read value: {}", value);
    }

    let a = heap_alloc(16).unwrap();
    let b = heap_alloc(32).unwrap();
    let c = heap_alloc(64).unwrap();

    uefi::println!("A=0x{:x}", a);
    uefi::println!("B=0x{:x}", b);
    uefi::println!("C=0x{:x}", c);

    let ptr = heap_alloc(8).unwrap();

    uefi::println!("Heap Ptr = 0x{:x}", ptr);
    unsafe {
        *(ptr as *mut u64) = 999;
    }
    unsafe {
        let value = *(ptr as *mut u64);

        uefi::println!("Value = {}", value);
    }

    // let windows = [
    //     Window {
    //         title: "Terminal",
    //         x: 100,
    //         y: 100,
    //         width: 400,
    //         height: 300,
    //     },
    //     Window {
    //         title: "FileManager",
    //         x: 250,
    //         y: 180,
    //         width: 300,
    //         height: 200,
    //     },
    //     Window {
    //         title: "Settings",
    //         x: 500,
    //         y: 120,
    //         width: 250,
    //         height: 250,
    //     },
    // ];

    // for w in &windows {
    //     draw_window_struct(fb_ptr, stride, w);
    // }

    loop {}
}
