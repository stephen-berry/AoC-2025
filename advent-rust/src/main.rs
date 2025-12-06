use std::array;

fn main() {
    let content = std::fs::read_to_string("day4-test.txt").expect("Should be able to read");
    //need content as a 2d array
    let mut grid: [char; 0];
    can_access(0, 0);
    for row in content.lines() {
        let row_as_string: String = row.to_string();
        //grid.append(row_as_string);
    }
}

fn can_access(row: u32, col: u32) -> bool {
    return false;
}
