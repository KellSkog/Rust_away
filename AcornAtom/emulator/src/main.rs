/*  The graphics of Acorn Atom on the RPI 1 is achived via the Linux fb0 device
    to which a descriptor fd is opened and used to get a pointer to U8 video memory mem.
    Views fb_u8 and fb_16 are created to access the video memory as bytes and
    16 bit pixels:
    $ kmsprint Connector 0 (35) HDMI-A-1 (connected) Encoder 0 (34) TMDS Crtc 3 (97) 1920x1080@60.00 148.500 1920/88/44/148/+ 1080/4/5/36/+ 60 (60.00) P|D Plane 3 (86) fb-id: 670 (crtcs: 3) 0,0 1920x1080 -> 0,0 1920x1080 (XR24 AR24 AB24 XB24 RX24 RA24 BX24 BA24 RG16 BG16 AR15 XR15 RG24 BG24 YU16 YV16 YU24 YV24 YU12 YV12 NV12 NV21 NV16 NV61 RGB8 BGR8 XR12 AR12 XB12 AB12 BX12 BA12 RX12 RA12) FB 670 1920x1080 RG16

    FB 670 1920x1080 RG16 -> fb-id 670 with 16 bit pixel mode (it's RGB565)

    With the Atom screen being 256*192 and console 32*16, 256/32=8, 192/16=12 so a
    8*12 font fits and can be directly drawn on the U16 frame buffer using offsets.

    fb_u6:
    0                                           1919
    1920                                        3839
    .
    .
    2,071,680                               2,073,599

    From cursor position (cx=15, cy=7) we get 256x192 relative by
    cx*8, cy*12 > px=120, py=84
    at (cx, cy) we iterate over a character:
    for y= 0..12
        put_pixel_row(FONT[char + y], cx, cy);
*/

use libc::{close, mmap, munmap, open, MAP_SHARED, O_RDWR, PROT_READ, PROT_WRITE};
use std::ffi::CString;
use std::ptr;
use std::slice;
use std::thread;
use std::time::Duration;

const FB_PATH: &str = "/dev/fb0";

const WIDTH: usize = 1920;
const HEIGHT: usize = 1080;

const BYTES_PER_PIXEL: usize = 2;
const ATOM_WIDTH: usize = 256;
const ATOM_HEIGHT: usize = 192;
const FB_SIZE: usize = WIDTH * ATOM_HEIGHT * BYTES_PER_PIXEL;
const FRAMEBUFFER_SIZE: usize = WIDTH * HEIGHT * BYTES_PER_PIXEL;

const OFFSET_X: usize = 100; //WIDTH - ATOM_WIDTH; // 1664
const OFFSET_Y: usize = 100;

const BLACK: u16 = 0x0;
const RED: u16 = 0xF800;
const GREEN: u16 = 0x07E0;
const BLUE: u16 = 0x001F;
const WHITE: u16 = 0xFFFF;

const FONT_WIDTH: usize = 8;
const FONT_HEIGHT: usize = 12;

const FONT_6847: [u8; 64 * 12] = [
    0, 0, 0, 0x1C, 0x22, 0x2, 0x1A, 0x2A, 0x2A, 0x1C, 0, 0, // @
    0, 0, 0, 0x8, 0x14, 0x22, 0x22, 0x3E, 0x22, 0x22, 0, 0, // A
    0, 0, 0, 0b00111100, 0b00010010, 0b00010010, 0b00011100, 0b00010010, 0b00010010, 0b00111100, 0, 0, // B
    0, 0, 0, 0b00011100, 0b00100010, 0b00100000, 0b00100000, 0b00100000, 0b00100010, 0b00011100, 0, 0, // C
    0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
    0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
    0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
    0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
    0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
    0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
    
    0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, // J
    0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
    0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
    0, 0, 0, 0b00100010, 0b00110110, 0b00101010, 0b00101010, 0b00100010, 0b00100010, 0b00100010, 0, 0, // M
    0, 0, 0, 0b00100010, 0b00110010, 0b00101010, 0b00100110, 0b00100010, 0b00100010, 0b00100010, 0, 0, // N
    0, 0, 0, 0b00111110, 0b00100010, 0b00100010, 0b00100010, 0b00100010, 0b00100010, 0b00111110, 0, 0, // O
    0, 0, 0, 0b00111100, 0b00111010, 0b00111010, 0b00111100, 0b00100000, 0b00100000, 0b00100000, 0, 0, // P
    0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
    0, 0, 0, 0b00111100, 0b00100010, 0b00100010, 0b00111100, 0b00101000, 0b00100100, 0b00100010, 0, 0, // R
    0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,

    0, 0, 0, 0b00111110, 0b00001000, 0b00001000, 0b00001000, 0b00001000, 0b00001000, 0b00001000, 0, 0, // T
    0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
    0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
    0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
    0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
    0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
    0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, // Z
    0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
    0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
    0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,

    0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, // ^
    0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
    0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, // ' '
    0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, // !
    0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
    0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
    0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
    0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
    0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
    0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,

    0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, // (
    0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
    0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
    0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
    0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
    0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
    0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
    0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
    0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
    0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, // 1

    0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, // 2
    0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
    0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
    0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
    0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
    0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
    0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
    0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
    0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
    0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, // ;

    0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, // <
    0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
    0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
    0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, // ?
];

fn put_pixel_row(fb: &mut [u16], symbol: u8, px: usize, py: usize) {
    // px, py are 256x192 pixel references
    for pixel in (0..8) {
        let index:usize = (OFFSET_Y + py) * WIDTH + (OFFSET_X + px + pixel);
        if symbol & (1 << pixel) == 0 {
            fb[index] = BLACK;
        } else {
            fb[index] = WHITE;
        }
    }
}
fn test_hdmi() -> std::io::Result<()> {
    let path = CString::new(FB_PATH).unwrap();
    
    let fd: c_int = unsafe {
        let fd = open(path.as_ptr(), O_RDWR);

        if fd < 0 {
            panic!("Failed to open {}", FB_PATH);
        }
        fd
    };
    let framebuffer: &mut [u16] = unsafe {
    let mem = mmap(ptr::null_mut(),
            FRAMEBUFFER_SIZE,
            PROT_READ | PROT_WRITE,
            MAP_SHARED,
            fd,
            0,);
    if mem == libc::MAP_FAILED {
            close(fd);
            panic!("mmap() failed");
        }

    std::slice::from_raw_parts_mut(
        mem as *mut u16,
        FRAMEBUFFER_SIZE,
    )
    };

    let backup = framebuffer.to_vec();
    let row: usize = 8;
        let col: usize = 16;

        for (col_offset, symbol) in [1, 3, 15, 18, 14, 32, 1, 20, 15, 13].into_iter().enumerate(){
            for y in 0..12 { // Glyph row
                put_pixel_row(&mut *framebuffer, FONT_6847[symbol * 12 + y].reverse_bits(), (col + col_offset) * FONT_WIDTH, row * FONT_HEIGHT + y);
            }
        }

        // println!("Sleeping for 5 seconds...");
        thread::sleep(Duration::from_secs(5));

        println!("Restoring framebuffer...");

        framebuffer.copy_from_slice(&backup);

        munmap(mem, FRAMEBUFFER_SIZE);
        close(fd);

    // unsafe {
    //     let fd = open(path.as_ptr(), O_RDWR);

    //     if fd < 0 {
    //         panic!("Failed to open {}", FB_PATH);
    //     }

    //     let mem = mmap(
    //         ptr::null_mut(),
    //         FRAMEBUFFER_SIZE,
    //         PROT_READ | PROT_WRITE,
    //         MAP_SHARED,
    //         fd,
    //         0,
    //     );

    //     if mem == libc::MAP_FAILED {
    //         close(fd);
    //         panic!("mmap() failed");
    //     }

    //     let fb_u8 =
    //         slice::from_raw_parts_mut(mem as *mut u8, FRAMEBUFFER_SIZE);

    //     let backup = fb_u8.to_vec();

    //     let fb_u16 =
    //         slice::from_raw_parts_mut(mem as *mut u16, WIDTH * HEIGHT);

    //     let row: usize = 8;
    //     let col: usize = 16;

    //     for (col_offset, symbol) in [1, 3, 15, 18, 14, 32, 1, 20, 15, 13].into_iter().enumerate(){
    //         for y in 0..12 { // Glyph row
    //             put_pixel_row(&mut *fb_u16, FONT_6847[symbol * 12 + y].reverse_bits(), (col + col_offset) * FONT_WIDTH, row * FONT_HEIGHT + y);
    //         }
    //     }

    //     // println!("Sleeping for 5 seconds...");
    //     thread::sleep(Duration::from_secs(5));

    //     println!("Restoring framebuffer...");

    //     fb_u8.copy_from_slice(&backup);

    //     munmap(mem, FRAMEBUFFER_SIZE);
    //     close(fd);
    // }

    println!("Done.");

    Ok(())
}

fn main() {
    // let res: std::io::Result<()> = test_hdmi();

    let mut ram = system::Ram{ram: [0u8; 0x10000]};
    let mut vdg = system::Vdg6847{reg :[0u8; 0x100], col: 0, row: 0};
    let mut via = system::Via6522{reg :[0u8; 0x100]};
    let mut pia = system::Pia8255{reg :[0u8; 0x100]};
    let mut bus = system::Bus::new(&mut ram, &mut vdg, &mut pia, &mut via);
    let mut cpu = cpu6502::Cpu::new(&mut bus);
    // let start = Instant::now();
    for _i in 0..260 { // Timed to 49 us on RPi 1 => 188 ns/instr. :-)
        cpu6502::decode();
    } // PC now 0xFF5B
    // println!(
    //         "Executed 260 instructions in {:.3?} us",
    //         start.elapsed().as_micros()
    //     );

    thread::sleep(Duration::from_secs(5));

        println!("Restoring framebuffer...");

        fb_u8.copy_from_slice(&backup);

        munmap(mem, FRAMEBUFFER_SIZE);
        close(fd);
    println!("PC {:04X} Acc: {:02X}, X: {:02X}, Y: {:02X}", cpu.pc, cpu.a, cpu.x, cpu.y);
}
