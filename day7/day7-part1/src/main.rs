use std::collections::HashMap;

#[derive(Debug)]
struct InstructionBetween {
    id_first: String,
    id_second: String,
}

#[derive(Debug)]
struct InstructionExact {
    coordinate: (i16,i16),
}

#[derive(Debug)]
struct InstructionFrom {
    id_target: String,
    coordinate: (i16,i16),
}

impl InstructionExact {
    fn new(coordinate: &str) -> Self {
        let (x, y) = coordinate
            .split_once(',')
            .expect("Coordinate must contain two comma-separated values");
        Self {
            coordinate: (
                x.parse().expect("Invalid x coordinate"),
                y.parse().expect("Invalid y coordinate"),
            ),
        }
    }
}


impl InstructionFrom {
    fn new(id_target: &str, coordinate: &str) -> Self {
        let normalized_coordinate = coordinate.replace("+", "");
        let (x, y) = normalized_coordinate
            .split_once(',')
            .expect("Coordinate must contain two comma-separated values");
        Self {
            id_target: id_target.to_string(),
            coordinate: (
                x.parse().expect("Invalid x coordinate"),
                y.parse().expect("Invalid y coordinate"),
            ),
        }
    }
}


impl InstructionBetween {
    fn new(id_first: &str, id_second: &str) -> Self {
        Self {
            id_first: id_first.to_string(),
            id_second: id_second.to_string(),
        }
    }
}

trait Instruction: std::fmt::Debug {
    fn requiered_id(&self) -> Vec<String>;
    fn apply(&self, coordinates_to_use : Vec<(i16,i16)>) -> (i16,i16);
    fn get_capacity_vector_coordinate_to_use(&self) -> usize;
}

impl Instruction for InstructionBetween {
    fn requiered_id(&self) -> Vec<String> {
        return vec![self.id_first.clone(), self.id_second.clone()];
    }
    fn apply(&self, coordinates_to_use : Vec<(i16,i16)>) -> (i16,i16) {
        if coordinates_to_use.len() != 2 {
            panic!("InstructionBetween need two coordinates to get it's coordinate");
        }
        // Coordinates not in negative, so just using abs is safe
        return (
            (coordinates_to_use[0].0 + coordinates_to_use[1].0) /2,
            (coordinates_to_use[0].1 + coordinates_to_use[1].1) /2,
        )
    }
    fn get_capacity_vector_coordinate_to_use(&self) -> usize {
        return 2;
    }
}

impl Instruction for InstructionFrom {
    fn requiered_id(&self) -> Vec<String> {
        return vec![self.id_target.clone()];
    }
    fn apply(&self, coordinates_to_use : Vec<(i16,i16)>) -> (i16,i16) {
        if coordinates_to_use.len() != 1 {
            panic!("InstructionBetween need two coordinates to get it's coordinate");
        }
        return (
            coordinates_to_use[0].0 + self.coordinate.0,
            coordinates_to_use[0].1 + self.coordinate.1
        )
    }
    fn get_capacity_vector_coordinate_to_use(&self) -> usize {
        return 1;
    }
}
impl Instruction for InstructionExact {
    fn requiered_id(&self) -> Vec<String> {
        return Vec::with_capacity(0);
    }
    fn apply(&self, _coordinates_to_use : Vec<(i16,i16)>) -> (i16,i16) {
        return self.coordinate;
    }
    fn get_capacity_vector_coordinate_to_use(&self) -> usize {
        return 0;
    }
}

fn resolve_tree(instructions : &HashMap<String, Box<dyn Instruction>>, id : &String) -> (i16,i16) {
    let instruction = instructions.get(id).expect(format!("Instruction not found {}", id).as_str());
    let mut coordinates_to_use = Vec::with_capacity(instruction.get_capacity_vector_coordinate_to_use());
    for requiered_id in instruction.requiered_id() {
        coordinates_to_use.push(resolve_tree(instructions, &requiered_id));
    }
    instruction.apply(coordinates_to_use)
}

fn main() {
    let input: String = std::fs::read_to_string("../input.txt").expect("Failed to read input file");
    let mut instruction_map: HashMap<String, Box<dyn Instruction>> =
        HashMap::with_capacity(input.lines().count());
    for line in input.lines() {
        let instruction_line_parts : Vec<&str> = line.split(" ").collect();
        let id = instruction_line_parts.get(0).expect("First id should be available").to_string();
        let opt_instruction_2 = instruction_line_parts.get(2);
        if let Some(instruction2) = opt_instruction_2 && instruction2 == &"at" {
            if instruction_line_parts.len() != 4 {
                panic!("Invalid instruction from {}, {} in split", line, instruction_line_parts.len());
            }
            instruction_map.insert(id.clone(), Box::new(InstructionExact::new(instruction_line_parts[3])));
        } else if let Some(instruction2) = opt_instruction_2 && instruction2 == &"between" {
            if instruction_line_parts.len() != 6 {
                panic!("Invalid instruction from {}, {} in split", line, instruction_line_parts.len());
            }
            instruction_map.insert(id.clone(), Box::new(InstructionBetween::new(instruction_line_parts[3], instruction_line_parts[5])));

        } else if let Some(instruction3) = instruction_line_parts.get(3) && instruction3 == &"from" {
            if instruction_line_parts.len() != 5 {
                panic!("Invalid instruction from {}, {} in split", line, instruction_line_parts.len());
            }
            instruction_map.insert(id.clone(), Box::new(InstructionFrom::new(instruction_line_parts[4], instruction_line_parts[2])));

        } else {
            eprintln!("Command impossible to resolve : {}", line);
        }
    }
    //println!("{:?}", instruction_map);
    println!("{:?}", resolve_tree(&instruction_map, &String::from("SHOVEL")));
}
