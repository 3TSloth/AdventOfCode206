use std::fs::File;
use std::path::Path;
use std::{
    collections::VecDeque,
    io::{BufReader, Read},
};

fn main() {
    let file = open_problem_input_file("problem2input.txt");
    //let mut temp_buff = String::new();
    let mut temp_buff = Vec::new();

    file.read_to_end(&mut temp_buff);
    temp_buff.reverse();

    let mut buffer = VecDeque::from(temp_buff);

    let pattern = vec![
        String::from("r"),
        String::from("o"),
        String::from("y"),
        String::from("g"),
        String::from("b"),
        String::from("v"),
    ];

    let mut total_distance = 0;

    let mut current = 0;
    let mut scout = 0;

    let mut target = match buffer.pop_front() {
        Some(target) => String::from(target),
        None => {
            panic!("No target to search for.");
        }
    };

    while buffer.len() > 0 {
        let distance = 0;
        scout += 1;

        while pattern[scout] != target {}
    }
}

pub fn open_problem_input_file(filename: &str) -> BufReader<File> {
    let file_path = Path::new("../advent2026/problem_inputs").join(filename);
    let file = File::open(file_path).expect("File path is invalid.");
    BufReader::new(file)
}
