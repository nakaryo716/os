#![no_std]
#![no_main]
#![feature(offset_of)]

use core::{fmt::Write, panic::PanicInfo};

use wasabi::{
    error,
    graphics::{draw_test_pattern, fill_rect, Bitmap},
    info,
    init::init_basic_runtime,
    println,
    qemu::{exit_qemu, QemuExitCode},
    serial::SerialPort,
    uefi::{init_vram, EfiHandle, EfiSystemTable, MemoryType, VramTextWriter},
    x86::halt,
};

#[no_mangle]
fn efi_main(image_handle: EfiHandle, efi_system_table: &EfiSystemTable) {
    let mut sp = unsafe { SerialPort::new_for_com1() };
    sp.init();
    info!("Booting OS...");
    println!("image_handle: {:#018X}", image_handle);
    println!("efi_systemtable: {:#p}", efi_system_table);

    let mut vram = init_vram(efi_system_table).expect("failed to init vram");

    let vw = vram.width();
    let vh = vram.height();
    fill_rect(&mut vram, 0x000000, 0, 0, vw, vh).expect("fill_rect failed");

    draw_test_pattern(&mut vram);
    let mut w = VramTextWriter::new(&mut vram);

    let memory_map = init_basic_runtime(image_handle, efi_system_table);

    let mut total_memory_pages = 0;
    for e in memory_map.iter() {
        if e.memory_type() != MemoryType::CONVENTIONAL_MEMORY {
            continue;
        }
        total_memory_pages += e.number_of_pages();
        writeln!(w, "{e:?}").unwrap();
    }

    let total_memory_size_mib = total_memory_pages * 4096 / 1024 / 1024;
    writeln!(
        w,
        "Total:{total_memory_pages:?}pages={total_memory_size_mib:?}MiB"
    )
    .unwrap();

    writeln!(w, "Hello, Non-UEFI world!").unwrap();
    loop {
        halt()
    }
}

#[panic_handler]
fn panic(info: &PanicInfo) -> ! {
    error!("PANIC: {info}");
    exit_qemu(QemuExitCode::Fail);
}
