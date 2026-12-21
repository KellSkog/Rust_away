use libc::{
    c_void, close, mmap, munmap, open,
    MAP_FAILED, MAP_SHARED,
    O_RDWR,
    PROT_READ, PROT_WRITE,
};
use std::ptr;

const BASIC_ROM: &[u8; 4096] = include_bytes!("../Atom_Basic.rom"); // 0xC000
const FP_ROM: &[u8; 4096] = include_bytes!("../Atom_FloatingPoint.rom"); // 0xD000
const COS_ROM: &[u8; 4096] = include_bytes!("../Atom_Kernel.rom"); // 0xF000

/* VIA:
Register: Address: Name:
Data Register B              #B800  DB
Data Register A              #B801  DA
Data Direction Register B    #B802  DDRB
Data Direction Register A    #B803  DDRA
Timer 1 low counter, latch   #B804  T1CL
Timer 1 high counter         #B805  T1CH
Timer 1 low latch            #B806  T1LL
Timer 1 high latch           #B807  T1LH
Timer 2 low counter, latch   #B808  T2CL
Timer 2 high counter         #B809  T2CH
Shift Register               #B80A  SR
Auxiliary Control Register   #B80B  ACR
Peripheral Control Register  #B80C  PCR
Interrupt Flag Register      #B80D  IFR
Interrupt Enable Register    #B80E  IER
Data Register A              #B80F  DA
*/
/* PIA
The 8255 Programmable Peripheral Interface Adapter contains three
8-bit ports, and all but one of these lines is used by the ATOM.
Port A - #B000
    Output bits: Function:
    0 - 3 Keyboard row
    4 - 7 Graphics mode
Port B - #B001
    Input bits: Function:
    0 - 5 Keyboard column
    6 CTRL key (low when pressed)
    7 SHIFT keys (low when pressed)
Port C - #B002
    Output bits: Function:
    0 Tape output
    1 Enable 2.4 kHz to cassette output
    2 Loudspeaker
    3 Not used
    Input bits: Function:
    4 2.4 kHz input
    5 Cassette input
    6 REPT key (low when pressed)
    7 60 Hz sync signal (low during flyback)
The port C output lines, bits 0 to 3, may be used for user
applications when the cassette interface is not being used.
*/
pub struct Ram {
    pub ram: [u8; 0x10000]
}
impl Ram {
    pub fn read(&self, index: usize) -> u8 {
        return self.ram[index];
    }
    pub fn write(&mut self, index: usize, data: u8) {
        self.ram[index] = data;
    }
}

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
const FRAMEBUFFER_SIZE: usize = 1920 * 1080 * 2;
const FB_PATH: &str = "/dev/fb0";
pub struct Vdg6847<'a> {
    pub reg: [u8;0x10],
    pub fb16: &'a mut [u16],
    pub col: usize,
    pub row: usize,
    mem: *mut c_void,
}
impl<'a> Vdg6847<'a> {
    pub fn new() -> Self {
        let path = std::ffi::CString::new(FB_PATH).unwrap();
        let mut fd: i32;
        let mem: *mut c_void;
        let mut fb16: & mut [u16];
        unsafe {
            fd = open(path.as_ptr(), O_RDWR);
            if fd < 0 {
                panic!("Failed to open {}", FB_PATH);
            }

            mem = mmap(
                ptr::null_mut(),
                FRAMEBUFFER_SIZE,
                PROT_READ | PROT_WRITE,
                MAP_SHARED,
                fd,
                0,
            );

            if mem == MAP_FAILED {
                close(fd);
                panic!("mmap() failed");
            }
            fb = std::slice::from_raw_parts_mut(
                mem as *mut u16,
                FRAMEBUFFER_SIZE,
            )
        }

            Vdg6847 {
                reg : [0;0x10],
                fb16 : fb,
                col : 0,
                row : 0,
                mem,
            };
        }
    }
    pub fn read(&self, index: usize) -> u8 {
        return self.reg[index];
    }
    pub fn write(&mut self, index: usize, data: u8) {
        self.reg[index] = data;
    }
    // pub fn put_pixel_row(symbol: u8, px: usize, py: usize) {
    // // px, py are 256x192 pixel references
    //     for pixel in (0..8) {
    //         let index:usize = (OFFSET_Y + py) * WIDTH + (OFFSET_X + px + pixel);
    //         if symbol & (1 << pixel) == 0 {
    //             fb[index] = BLACK;
    //         } else {
    //             fb[index] = WHITE;
    //         }
    //     }
    // }
}
impl<'a> Drop for Vdg6847<'a> {
    fn drop(&mut self) {
        unsafe {
            if self.mem != MAP_FAILED && !self.mem.is_null() {
                let _ = munmap(self.mem, self.size);
            }

            if self.fd >= 0 {
                let _ = close(self.fd);
            }
        }
    }
}

pub struct Via6522 {
    pub reg: [u8;0x100]
}
impl Via6522 {
    pub fn read(&self, index: usize) -> u8 {
        return self.reg[index];
    }
    pub fn write(&mut self, index: usize, data: u8) {
        self.reg[index] = data;
    }
}

pub struct Pia8255 {
    pub reg: [u8;0x100]
}
impl Pia8255 {
    pub fn read(&self, index: usize) -> u8 {
        return self.reg[index];
    }
    pub fn write(&mut self, index: usize, data: u8) {
        self.reg[index] = data;
    }
}

pub struct Bus<'a> { 
    /* implicit elided lifetime not allowed here
    A Bus contains a reference to a Ram etc., and those references must remain valid for some lifetime we'll call 'a.
    The Bus cannot live longer than the Ram it references. */
    ram: &'a mut Ram,
    vdg: &'a mut Vdg6847<'a>,
    pia: &'a mut Pia8255,
    via: &'a mut Via6522,
}
impl<'a> Bus<'a> {
    pub fn new(ram: &'a mut Ram, vdg: &'a mut Vdg6847, pia: &'a mut Pia8255, via: &'a mut Via6522) -> Self {
        Self { ram, vdg, pia, via }
    }

    pub fn read(&self, adr: usize) -> u8 {
        match adr {
            0x0800..0x0900 => self.vdg.read(adr - 0x0800),

            0xC000..0xD000 => BASIC_ROM[adr - 0xC000],
            0xD000..0xE000 => FP_ROM[adr - 0xD000],
            0xF000..0x10000 => COS_ROM[adr - 0xF000],
            _ => self.ram.read(adr),
        }
    }
    pub fn write(&mut self, adr: usize, data: u8) {
        match adr {
            0x0800..0x0900 => {
                self.vdg.write(adr - 0x0800, data)
            }
            _ => self.ram.write(adr, data),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn basic_rom() {
        let mut ram = Ram{ram: [0u8; 0x10000]};
        let mut vdg = Vdg6847{reg :[0u8; 0x100]};
        let mut via = Via6522{reg :[0u8; 0x100]};
        let mut bus = Bus::new(&mut ram, &mut vdg, &mut via);
        assert_eq!(bus.read(0xF000), 0x50);
    }
    #[test]
    fn vdg() {
        let mut ram = Ram{ram: [0u8; 0x10000]};
        let mut vdg = Vdg6847{reg :[0u8; 0x100]};
        let mut via = Via6522{reg :[0u8; 0x100]};
        let mut bus = Bus::new(&mut ram, &mut vdg, &mut via);
        assert_eq!(bus.read(0xF000), 0x50);
        bus.write(0x800, 0x42);
        assert_eq!(bus.read(0x800), 0x42);
    }
}
