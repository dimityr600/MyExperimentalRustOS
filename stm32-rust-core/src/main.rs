#![no_std]
#![no_main]

use core::panic::PanicInfo;

#[unsafe(no_mangle)]
#[unsafe(link_section = ".text.Reset_Handler")]
pub extern "C" fn Reset_Handler() -> ! {
    unsafe extern "C" {
        unsafe static mut _sdata: u32;
        unsafe static mut _edata: u32;
        unsafe static mut _sidata: u32;
        unsafe static mut _sbss: u32;
        unsafe static mut _ebss: u32;        
    }
    unsafe {
        let mut src = _sidata as *const u32;
        let mut dest = _sdata as *mut u32;
        while dest < _edata as *mut u32 {
            core::ptr::write_volatile(dest, core::ptr::read_volatile(src));
            dest = dest.add(1);
            src = src.add(1);
        }

        let mut bss = _sbss as *mut u32;
        while bss < _ebss as *mut u32 {
            core::ptr::write_volatile(bss, 0);
            bss = bss.add(1);
        }
    }

    main();

}

#[panic_handler]
fn panic(_info: &PanicInfo) -> ! {
    loop {}
}

#[unsafe(no_mangle)]
pub extern "C" fn main() -> ! {
    const RCC_AHB1ENR: *mut u32 = 0x4002_3830 as *mut u32;
    const GPIOD_MODER: *mut u32 = 0x4002_0C00 as *mut u32;
    const GPIOD_BSSR: *mut u32 = 0x4002_0C18 as *mut u32;

    unsafe{
        core::ptr::write_volatile(RCC_AHB1ENR, core::ptr::read_volatile(RCC_AHB1ENR) | (1 << 3));
        let mut moder = core::ptr::read_volatile(GPIOD_MODER);
        moder &= !(0b11 << 24);
        moder |= 0b01 << 24;
        core::ptr::write_volatile(GPIOD_MODER, moder);
    }
    loop {
        unsafe {
            core::ptr::write_volatile(GPIOD_BSSR, 1 << 12);
        }

        for _ in 0..1_000_000 {
            core::hint::spin_loop();
        }
        unsafe {
            core::ptr::write_volatile(GPIOD_BSSR, 1 << (12 + 16));
        }
    }
}
