use std::collections::HashSet;

/**
 * Quicker function to convert a usize to an octal usize
 * format! function will create a string but we will need to convert to usize after
 */
fn to_octal(mut n: usize) -> usize {
    let mut result = 0;
    let mut multiplier = 1;

    while n > 0 {
        result += (n % 8) * multiplier;
        n /= 8;
        multiplier *= 10;
    }

    result
}

/**
 * Execute one instruction for the microwave
 */
fn execute_instruction(instruction: &str, current_value: usize) -> Result<usize, String> {
    // empty instruction
    if instruction.is_empty() {
        return Ok(current_value);
    }
    // single number instruction
    if instruction.len() == 1 {
        return instruction
            .parse::<usize>()
            .map(|value| current_value * 10 + value)
            .map_err(|_| "Invalid number".to_string());
    }
    // exact equal instruction
    let result_fixed_string = match instruction {
        "oct" => Ok(to_octal(current_value.clone())),
        "bksp" => Ok(current_value / 10),
        _ => Err("No valid instruction found".to_string()),
    };
    if result_fixed_string.is_err() {
        // replace instruction
        if instruction.contains("->") {
            let char1 = instruction.chars().nth(0).unwrap();
            let char2 = instruction.chars().nth(instruction.len() - 1).unwrap();
            return current_value
                .to_string()
                .chars()
                .map(|c| if c == char1 { char2 } else { c })
                .collect::<String>()
                .parse::<usize>()
                .map_err(|_| "Invalid number".to_string());
        }
        // instruction that ends with a number
        let num_str = instruction
            .chars()
            .last()
            .ok_or("Invalid number".to_string())?;
        let current_number = num_str
            .to_string()
            .parse::<usize>()
            .map_err(|_| format!("Impossible to read number from string {}", num_str));
        if current_number.is_err() {
            return result_fixed_string;
        }
        if instruction.contains('*') {
            return Ok(current_value * current_number?);
        } else if instruction.contains('/') {
            return Ok(current_value / current_number?);
        } else {
            return result_fixed_string;
        }
    } else {
        return result_fixed_string;
    }
}

fn execute_all_instruction(
    instruction_sets: &Vec<&str>,
    current_value: usize,
    remaining_instruction: usize,
    results: &mut HashSet<usize>,
) {
    if remaining_instruction == 0 {
        results.insert(current_value);
    } else {
        for i in instruction_sets {
            let next_value = execute_instruction(i, current_value);
            if next_value.is_err() {
                panic!(
                    "error when executing the instruction {} with value {} : {:?}",
                    i, current_value, next_value
                );
            } else {
                execute_all_instruction(
                    instruction_sets,
                    next_value.unwrap(),
                    remaining_instruction - 1,
                    results,
                );
            }
        }
    }
}

fn main() {
    let input: String = std::fs::read_to_string("../input.txt").expect("Failed to read input file");
    // Replace the [] since ' ' is already spliting the possible instruction
    let binding: String = input.replace('[', "").replace(']', "");
    let mut possible_input = binding.split(' ').collect::<Vec<&str>>();
    // empty instruction that does nothing
    possible_input.push("");
    // Using hashset to only store distinct values
    let mut possible_values = HashSet::new();
    execute_all_instruction(&possible_input, 0, 3, &mut possible_values);
    // facultative sort to print all the number
    let mut results: Vec<usize> = possible_values.iter().copied().collect();
    results.sort();
    println!("{:?}", results);
    let mut sum = 0;
    for i in results {
        sum += i;
    }
    println!("sum : {}", sum);
}
