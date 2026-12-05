fn create_pattern_for_size(line: &str, size: usize) -> Option<String> {
    let mut pattern = String::new();
    //println!("Creating pattern for line: {} with size: {}", line, size);
    for i in 0..size {
        // char ' ' is used for a jocker char, can be replaced by the neighboring char
        let mut current_suggestion_char_in_pattern = ' ';
        //println!("Line: {}/{}", i, size);
        for j in (i..line.len()).step_by(size) {
            //println!("Char: {}", i*size+j);
            let current_char = line.chars().nth(j).unwrap();
            if current_char != '?' {
                if current_suggestion_char_in_pattern == ' '
                    || current_suggestion_char_in_pattern == current_char
                {
                    current_suggestion_char_in_pattern = current_char;
                } else {
                    //eprintln!("Conflict found at position {} : {} - {}", j, current_suggestion_char_in_pattern, current_char);
                    return None;
                }
            }
        }
        pattern.push(current_suggestion_char_in_pattern);
    }
    Some(pattern)
}

fn main() {
    let input: String = std::fs::read_to_string("../input.txt").expect("Failed to read input file");
    let mut count = 0;
    for line in input.lines() {
        println!("Processing line: {}", line);
        let mut resulting_pattern = line.to_string();
        let mut pattern_length = 1;
        while pattern_length <= line.len() {
            if let Some(pattern) = create_pattern_for_size(&resulting_pattern, pattern_length) {
                resulting_pattern = pattern;
                break;
            }
            pattern_length += 1;
        }
        count += pattern_length;
        println!(
            "Line: {}, Pattern Length: {}, Resulting pattern: {}",
            line, pattern_length, resulting_pattern
        );
    }
    println!("Number of instructions: {}", count);
}
