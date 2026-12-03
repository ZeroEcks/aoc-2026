use std::{
    fs::{self, File},
    io::BufReader,
};

fn input_path(day: u8) -> String {
    format!("inputs/{day}")
}

pub(crate) fn read_input(day: u8) -> BufReader<File> {
    BufReader::new(File::open(input_path(day)).expect("error reading input"))
}

pub(crate) fn read_input_to_string(day: u8) -> String {
    fs::read_to_string(input_path(day)).expect("Cant read input")
}
