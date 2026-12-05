fn check_square(map: &Vec<Vec<bool>>, i: usize, j: usize) -> i32 {
    let mut count = 0;
    let max_distance_x = map.len() - i;
    let max_distance_y = map[i].len() - j;
    for x in 0..max_distance_x {
        for y in 0..max_distance_y {
            if x == 0 {
                continue;
            }
            // if top right
            if y <= i && j + x < map[i].len() && map[i + x][j + y] {
                // check bottom corners
                let x_bottom_left = i - y;
                let y_bottom_left = j + x;
                let x_bottom_right = x_bottom_left + x;
                let y_bottom_right = y_bottom_left + y;
                if x_bottom_right < map.len()
                    && y_bottom_right < map[i].len()
                    && map[x_bottom_right][y_bottom_right]
                    && x_bottom_left < map.len()
                    && y_bottom_left < map[i].len()
                    && map[x_bottom_left][y_bottom_left]
                {
                    //println!("Square {},{} - {},{} - {},{} - {},{} distance : {};{}", i, j, i + x, j + y, x_bottom_left, y_bottom_left, x_bottom_right, y_bottom_right, x, y);
                    count += 1;
                }
            }
        }
    }
    count
}

fn main() {
    let input = std::fs::read_to_string("../input.txt").expect("Failed to read input file");
    let map: Vec<Vec<bool>> = input
        .lines()
        .map(|line| line.chars().map(|c| c == '#').collect())
        .collect();
    let mut count = 0;
    for i in 0..map.len() {
        for j in 0..map[i].len() {
            if map[i][j] {
                count += check_square(&map, i, j);
            }
        }
    }
    println!("Number of squares: {}", count);
}
