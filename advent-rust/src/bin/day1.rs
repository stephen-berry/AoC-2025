fn main() {
    let content = std::fs::read_to_string("advent-rust/input.txt").expect("Should be able to read");
    let mut dial: i32 = 50;
    let mut count: u32 = 0;
    for line in content.lines() {
        let turn_full: u32 = line[1..].parse::<u32>().expect("Expected u32");
        let turn: u32 = turn_full % 100;
        let added_count = turn_full / 100;
        count += added_count;
        if added_count > 0 {
            println!("turn added {added_count} to count");
        }
        if line.starts_with("R") {
            dial += turn as i32;
            if dial >= 100 {
                if dial != 100 {
                    println!("R clicked over at turn {turn}");
                    count += 1;
                }
                dial -= 100;
            }
        } else {
            dial -= turn as i32;
            if dial < 0 {
                if dial + turn as i32 != 0 {
                    println!("L clicked over at turn {turn}");
                    count += 1;
                }
                dial += 100;
            }
        }
        if dial == 0 {
            println!("dial is 0");
            count += 1
        }
    }
    println!("The secret code is {count}!");
}
