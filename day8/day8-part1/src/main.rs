fn main() {
    let input: String = std::fs::read_to_string("../input.txt").expect("Failed to read input file");
    let input_lines : Vec<&str> = input.lines().collect();
    if input_lines.len() < 3 {
        panic!("Incorrect number of lines ! ");
    }
    let mut password = input_lines.get(0).expect("Password not found").to_string().split(": ").last().expect(": Not found").to_string();
    let password_start : usize = input_lines.get(1).expect("Password start not found").split(": ").last().expect("': ' not found").parse().expect("Number not found for start of password");
    let password_length : usize = input_lines.get(2).expect("Password length not found").split(": ").last().expect("': ' not found").parse().expect("Number not found for number of lines");
    println!("Seed : {}, length : {}, start : {}", password, password_length, password_start);
    let mut i = 0;
    while password.len() < password_start+password_length {
        let str_to_push: Option<&str> = password.get(i..i + i+1);
        if str_to_push.is_none() {
            panic!("str_to_push impossible : {} - {}, current length {}", i, i+i, password.len());
        }
        println!("{} : push {}", i, str_to_push.unwrap().chars().rev().collect::<String>());
        password.push_str(&str_to_push.unwrap().chars().rev().collect::<String>());
        i+=1;
    }
    println!("{}", password);
    println!("{:?}", password.get(password_start-1..password_start+password_length-1));

}
