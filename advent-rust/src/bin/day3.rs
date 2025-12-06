fn main() {
    part_two_main();
}

fn part_one_main() {
    let mut total_joltage: u32 = 0;
    let content = std::fs::read_to_string("inputs/day3-input.txt").expect("Should be able to read");
    let mut total_joltage: u32 = 0;
    for bank in content.split("\n") {
        if bank.len() > 0 {
            let (battery_one, battery_two_start) = find_battery_one_from(&bank);
            println!("Battery One: {battery_one}");
            let battery_two = find_battery_two_from(&bank, battery_two_start);
            println!("Battery Two: {battery_two}");
            let joltage = battery_one.to_string() + battery_two.to_string().as_str();
            total_joltage += joltage.parse::<u32>().expect("Expected u32 parsing.");
        }
    }
    println!("Total Joltage: {total_joltage}");
}

fn find_battery_one_from(bank: &str) -> (char, usize) {
    let mut current: u32 = 9;
    loop {
        let mut bank_chars = bank.chars();
        for i in 0..bank.len() - 1 {
            let ch = bank_chars.next().expect("Expected char from bank!");
            if ch.eq(&u32_to_char(current)) {
                return (ch, i + 1);
            }
        }
        current -= 1;
        if current <= 0 {
            break;
        }
    }

    return ('0', bank.len());
}

fn find_battery_two_from(bank: &str, start_index: usize) -> char {
    let mut current = 9;
    loop {
        let mut bank_chars = bank.chars().skip(start_index);
        for i in start_index..bank.len() {
            let ch = bank_chars.next().expect("Expected char from bank!");
            if ch.eq(&u32_to_char(current)) {
                return ch;
            }
        }
        current -= 1;
        if current <= 0 {
            break;
        }
    }

    return '0';
}

fn part_two_main() {
    let content = std::fs::read_to_string("day3-input.txt").expect("Should be able to read");
    let mut total_joltage: u64 = 0;
    for bank in content.split("\n") {
        let mut next_x_index = 0;
        let mut joltage: String = String::new();
        if bank.len() > 0 {
            for i in 0..12 {
                let mut battery_char: char;
                (battery_char, next_x_index) = part_2_find_battery_x_from(i, &bank, next_x_index);
                println!(
                    "part_2_find result: x({i}), next_x({next_x_index}), battery({battery_char})"
                );
                joltage.push_str(battery_char.to_string().as_str());
            }
            println!("{joltage}");
            total_joltage += joltage.parse::<u64>().expect("Expected u32 parsing.");
        }
    }
    println!("Total Joltage: {total_joltage}");
}

fn part_2_find_battery_x_from(x: usize, bank: &str, start_index: usize) -> (char, usize) {
    let mut current = 9;
    loop {
        let mut bank_chars = bank.chars().skip(start_index);
        for i in start_index..bank.len() - (12 as usize - (x + 1)) {
            let ch = bank_chars.next().expect("Expected char from bank!");
            if ch.eq(&u32_to_char(current)) {
                return (ch, i + 1);
            }
        }
        current -= 1;
        if current <= 0 {
            break;
        }
    }

    return ('0', 0);
}

/*
* method will assume u32 is a single digit positive number cuz lazy
*/
fn u32_to_char(num: u32) -> char {
    let base = 10;
    let ch: char = char::from_digit(num, base).expect("should convert to char (but didn't)!");
    return ch;
}
