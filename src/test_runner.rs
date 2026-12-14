use core::{any::type_name, fmt::Write, panic::PanicInfo};

use crate::{
    qemu::{exit_qemu, QemuExitCode},
    serial::SerialPort,
};

pub trait TestTable {
    fn run(&self, writer: &mut SerialPort);
}

impl<T> TestTable for T
where
    T: Fn(),
{
    fn run(&self, writer: &mut SerialPort) {
        writeln!(writer, "[RUNNING] >>> {}", type_name::<T>()).unwrap();
        self();
        writeln!(writer, "[PASS] <<< {}", type_name::<T>()).unwrap();
    }
}

pub fn test_runner(tests: &[&dyn TestTable]) -> ! {
    let mut sw = unsafe { SerialPort::new_for_com1() };

    writeln!(sw, "Running {} tests", tests.len()).unwrap();
    tests.iter().for_each(|test| test.run(&mut sw));
    writeln!(sw, "Completed {} tests!", tests.len()).unwrap();

    exit_qemu(QemuExitCode::Success)
}

#[panic_handler]
fn panic(panic_info: &PanicInfo) -> ! {
    let mut sw = unsafe { SerialPort::new_for_com1() };
    writeln!(sw, "PANIC during test {:?}", panic_info).unwrap();
    exit_qemu(QemuExitCode::Fail)
}
