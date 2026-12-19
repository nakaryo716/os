use core::fmt;

use crate::serial::SerialPort;

pub fn global_print(args: fmt::Arguments) {
    let mut sp = unsafe { SerialPort::new_for_com1() };
    fmt::write(&mut sp, args).unwrap();
}

#[macro_export]
macro_rules! print {
    ($($arg:tt)*) => ($crate::print::global_print(format_args!($($arg)*)));
}

#[macro_export]
macro_rules! println {
    () => {
        $crate::print!("\n")
    };

    ($($arg:tt)*) => {
        $crate::print!("{}\n", format_args!($($arg)*))
    };
}

#[macro_export]
macro_rules! info {
    ($($arg:tt)*) => {
        $crate::print!("[INFO] {}:{}: {}\n", file!(), line!(), format_args!($($arg)*))
    };
}

#[macro_export]
macro_rules! warn {
    ($($arg:tt)*) => {
        $crate::print!("[WARN] {}:{}: {}\n", file!(), line!(), format_args!($($arg)*))
    };
}

#[macro_export]
macro_rules! error {
    ($($arg:tt)*) => {
        $crate::print!("[ERROR] {}:{}: {}\n", file!(), line!(), format_args!($($arg)*))
    };
}
