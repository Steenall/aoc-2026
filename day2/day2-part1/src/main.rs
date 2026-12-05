fn main() {
    let input = std::fs::read_to_string("../input.txt").expect("Failed to read input file");
    let base_path = "roygbv";
    let mut count = 0;
    let mut current_index = 0;
    for i in input.chars() {
        if !base_path.contains(i) {
            eprintln!("Invalid character: {}", i);
            break;
        }
        let idx_char_path = base_path.find(i).unwrap();
        if idx_char_path < current_index {
            count += (6 - current_index) + idx_char_path;
        } else if idx_char_path > current_index {
            count += idx_char_path - current_index;
        } else {
            count += 6;
        }
        current_index = idx_char_path;
    }
    println!("Count: {}", count);
}
