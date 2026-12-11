use std::collections::HashMap;
use std::fs::File;
use std::io::BufRead;
use std::io::BufReader;

use std::path::Path;

fn main() {
    let file = open_problem_input_file("problem1input.txt");
    match find_three_most_or_least_frequent_ids(file, true) {
        Ok(final_three_ids) => {
            let constructed_id = final_three_ids[0] * final_three_ids[1] * final_three_ids[2];
            println!("Constructed id is: {constructed_id}");
        }
        Err(_) => {
            panic!("Error when attempting to find the three most common ids.");
        }
    };

    let file = open_problem_input_file("problem1input.txt");
    match find_three_most_or_least_frequent_ids(file, false) {
        Ok(final_three_ids) => {
            let constructed_id = final_three_ids[0] * final_three_ids[1] * final_three_ids[2];
            println!("Constructed id is: {constructed_id}");
        }
        Err(_) => {
            panic!("Error when attempting to find the three least common ids.");
        }
    };
}

pub fn open_problem_input_file(filename: &str) -> BufReader<File> {
    let file_path = Path::new("../advent2026/problem_inputs").join(filename);
    let file = File::open(file_path).expect("File path is invalid.");
    BufReader::new(file)
}

pub fn find_three_most_or_least_frequent_ids<R: BufRead>(
    mut reader: R,
    most_frequent: bool,
) -> Result<Vec<usize>, ()> {
    let mut hashmap: HashMap<usize, usize> = HashMap::new();
    let mut buffer = String::new();

    const MINIMUM_LENGTH: usize = 3;

    loop {
        match reader.read_line(&mut buffer) {
            Ok(num_bytes_read) => {
                if num_bytes_read == 0 {
                    println!("End of file reached.");
                    let mut collection: Vec<(usize, usize)> = hashmap.into_iter().collect();

                    if most_frequent {
                        collection.sort_by(|(key, value), (other_key, other_value)| {
                            other_value.cmp(value).then_with(|| key.cmp(other_key))
                        });
                    } else {
                        collection.sort_by(|(key, value), (other_key, other_value)| {
                            value.cmp(other_value).then_with(|| other_key.cmp(key))
                        });
                    }

                    if collection.len() < MINIMUM_LENGTH {
                        panic!(
                            "Final collection length is less than the minimum required {MINIMUM_LENGTH}"
                        )
                    } else {
                        let mut final_three_ids = Vec::new();
                        final_three_ids.push(collection[0].0);
                        final_three_ids.push(collection[1].0);
                        final_three_ids.push(collection[2].0);

                        return Ok(final_three_ids);
                    }
                } else {
                    let number: usize = buffer
                        .trim()
                        .parse()
                        .expect("Error when attempting to parse number.");

                    if !hashmap.contains_key(&number) {
                        hashmap.insert(number, 0);
                        buffer.clear();
                    } else {
                        let previous_value = hashmap
                            .get(&number)
                            .expect("Previous value should exist but was *not* found.");
                        hashmap.insert(number, previous_value + 1);
                        buffer.clear();
                    }
                }
            }
            Err(_) => {
                eprintln!("Error while attempting to read line.");
                return Err(());
            }
        };
    }
}

#[cfg(test)]

mod tests {
    use super::*;

    #[test]
    #[should_panic]
    fn input_file_does_not_exist() {
        open_problem_input_file("");
    }

    #[test]
    #[should_panic]
    #[warn(unused)]
    fn less_than_minimum_numbers_required_to_create_id() {
        let mock_input = "10\n20\n";

        let _result = find_three_most_or_least_frequent_ids(mock_input.as_bytes(), true);
    }

    #[test]
    fn has_minimum_numbers_required_to_create_id() {
        let mock_input = "10\n20\n30";
        let mock_result = vec![10, 20, 30];

        assert_eq!(
            find_three_most_or_least_frequent_ids(mock_input.as_bytes(), true),
            Ok(mock_result),
        );
    }

    #[test]
    fn expected_most_frequent_happy_path() {
        let mock_input = "10\n20\n30\n10\n10\n20";
        let mock_result = vec![10, 20, 30];

        assert_eq!(
            find_three_most_or_least_frequent_ids(mock_input.as_bytes(), true),
            Ok(mock_result),
        );
    }
    #[test]
    fn expected_least_frequent_happy_path() {
        let mock_input = "10\n20\n30\n10\n10\n20";
        let mock_result = vec![30, 20, 10];

        assert_eq!(
            find_three_most_or_least_frequent_ids(mock_input.as_bytes(), false),
            Ok(mock_result),
        );
    }
}
