fn check_square(map: &Vec<Vec<bool>>, i: usize, j: usize) -> i32 {
    let mut count = 0;
    let max_distance = std::cmp::min(map.len() - i, map[i].len() - j);
    for distance in 1..max_distance {
        if map[i + distance][j] && map[i][j + distance] && map[i + distance][j + distance] {
            count += 1;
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
