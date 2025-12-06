static mut roll_char: char = char::to_ascii_lowercase(&'@');
static mut empty_char: char = char::to_ascii_lowercase(&'.');
static mut e: u32 = 5;

fn main() {
    let content = std::fs::read_to_string("day4-test.txt").expect("Should be able to read");
    //need content as a 2d array
    let mut grid: Vec<String> = Vec::new();
    can_access(&grid, 0, 0);
    for row in content.lines() {
        let row_as_string: String = row.to_string();
        row_as_string.chars();
        grid.push(row_as_string);
    }
}

/*
* Checks all 8 (if existing) adjacent blocks of [row, col]
* to see if they have the 'roll_char' or 'empty_char'
*/
fn can_access(grid: &Vec<String>, row: u32, col: u32) -> bool {
    return false;
}

/*
* Will return '.' if incompatible pos
*/
fn get_char_at_pos_of_string(string: &String, pos: usize) {}
