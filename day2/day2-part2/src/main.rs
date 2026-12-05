fn main() {
    let input = std::fs::read_to_string("../input.txt").expect("Failed to read input file");
    let base_path = "roygbv";
    let path_length = base_path.len();
    let mut count = 0;
    let mut current_index = 0;
    let mut counts = vec![0; base_path.len()];
    for c in base_path.chars() {
        counts[current_index] = input.matches(c).count();
        current_index += 1;
    }
    println!("Counts: {:?}", counts);
    // Order of letters to check, first r since we start with r, then the rest of base_path in reverse
    let path_to_check = "rvbgyo";
    // The distance between two letters that aren't the same
    let mut path_to_add = 0;
    for c in path_to_check.chars() {
        // Number of occurrences of the letter in the input
        let counts_for_char = counts[base_path.find(c).unwrap()];
        if counts_for_char == 0 {
            println!("No letter {} in input", c);
            // We check for a lower distance to add
            path_to_add -= 1;
        } else {
            // If we are on the first letter, then we add 6 since we are already on the first letter
            if path_to_add == 0 {
                path_to_add = 6;
            }
            count += path_length * (counts_for_char - 1) + path_to_add;
            println!(
                "{} + {} for letter {}",
                path_length * (counts_for_char - 1),
                path_to_add,
                c
            );
            // Reset the distance to add for the next letter
            path_to_add = 5;
        }
    }
    println!("Count: {}", count);
}
