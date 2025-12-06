use std::vec;

use itertools::Itertools;

fn main() {
    let mut sum = 0;
    let content_delim = ",";
    let id_delim = "-";
    let content = std::fs::read_to_string("inputs/day2-input.txt").expect("Should be able to read");
    for id in content.split(content_delim) {
        let mut split_ids = id.split(id_delim);
        let first_id = split_ids.next();
        let second_id = split_ids.next();
        if let Some(first) = first_id {
            let first_parsed = first
                .trim()
                .parse::<i64>()
                .expect("Start ID should be a i64.");
            if let Some(second) = second_id {
                let second_parsed = second
                    .trim()
                    .parse::<i64>()
                    .expect("Start ID should be a i64.");
                println!("Searching for invalids between {first_parsed} and {second_parsed}");
                sum += sum_of_invalids_for(first_parsed, second_parsed);
            }
        }
    }
    println!("The total sum of invalid IDs is {sum}");
}

fn sum_of_invalids_for(begin: i64, end: i64) -> i64 {
    let mut sum: i64 = 0;
    for i in begin..end {
        if is_invalid_part2(i.to_string()) {
            sum += i;
        }
    }
    return sum;
}

fn is_invalid(str: String) -> bool {
    if str.len() % 2 == 0 {
        let (str1, str2) = string_split_evenly(str.as_str());
        if let Some(first) = str1 {
            if let Some(second) = str2 {
                if first.eq(second) {
                    println!("Match was for {str}");
                    return true;
                }
            }
        }
    }
    return false;
}

// part 1
fn string_split_evenly(str: &str) -> (Option<&str>, Option<&str>) {
    let len: usize = str.len();
    let midpoint = len / 2;
    let first: &str = &str[..midpoint];
    let second: &str = &str[midpoint..];
    return (Some(first), Some(second));
}

// part 2
fn is_invalid_part2(str: String) -> bool {
    let vec: Vec<Vec<String>> = string_split_evenly_part2(str.as_str());
    for split_vec in vec {
        if split_vec.iter().all(|x| x == &split_vec[0]) {
            println!("Was true for {:?}", split_vec);
            return true;
        }
    }
    return false;
}

// part 2
fn string_split_evenly_part2(str: &str) -> Vec<Vec<String>> {
    let mut results = Vec::new();
    let len: usize = str.len();
    for n in 1..len {
        if len % n as usize == 0 {
            results.push(
                str.chars()
                    .chunks(n as usize)
                    .into_iter()
                    .map(|chunk| chunk.collect::<String>())
                    .collect(),
            );
        }
    }
    return results;
}
