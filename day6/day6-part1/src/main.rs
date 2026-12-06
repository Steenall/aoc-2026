use std::collections::HashMap;

fn main() {
    let input: String = std::fs::read_to_string("../input.txt").expect("Failed to read input file");
    let mut map: HashMap<u16, Vec<u16>> = HashMap::new();
    for line in input.lines() {
        let initial_split = line.split('-').collect::<Vec<&str>>();
        if initial_split.len() != 2 {
            panic!("Wrong number '-' on line : {}", line);
        }
        let main_light: u16 = initial_split[0]
            .parse()
            .expect("Impossible to read light id");
        for i in initial_split[1].split(',') {
            let id_connected_light: u16 = i.parse().expect("A connected light is not readable");
            map.entry(main_light).or_default().push(id_connected_light);
            map.entry(id_connected_light).or_default().push(main_light);
        }
    }
    // take a random 2 value node (corner), it will be the top left corner
    let corner = map
        .iter()
        .find_map(|(key, val)| if val.len() == 2 { Some(key) } else { None })
        .expect("Impossible to find a corner of the grid");

    // We create the grid with the corner on the top left and prepare to fill it starting with line 0, column 1
    println!("Choosen corner : {}", corner);
    
    let number_of_elements = map.len();
    let grid_size = number_of_elements.isqrt();
    let mut grid = vec![0; number_of_elements];
    grid[0] = *corner;
    let mut current_index = 1;
    let mut already_in_the_grid = vec![*corner];

    while current_index < number_of_elements {
        //println!("{}", current_index);
        let current_line = current_index / grid_size;
        let current_column = current_index % grid_size;
        let mut linked_ids_left: Vec<u16> = vec![];
        let mut linked_ids_top: Vec<u16> = vec![];
        if current_line != 0 {
            linked_ids_top = map
                .get(&grid[current_index - grid_size])
                .expect("id not found in map")
                .iter()
                .copied()
                .collect();
        }
        if current_column != 0 {
            linked_ids_left = map
                .get(&grid[current_index - 1])
                .expect("id not found in map")
                .into_iter()
                .copied()
                .collect();
        }
        //println!("{:?} {:?}", linked_ids_top, linked_ids_left);
        if !linked_ids_top.is_empty() && !linked_ids_left.is_empty() {
            //println!("Normal");
            // We just find which id is in both list
            let mut value_opt = None;
            for id in linked_ids_top.iter().copied() {
                if linked_ids_left.contains(&id) && !already_in_the_grid.contains(&id) {
                    value_opt = Some(id);
                    break;
                }
            }

            if let Some(value) = value_opt {
                grid[current_index] = value;
            } else {
                panic!("No valid id found for id {current_index} with candidates : {linked_ids_top:?} and {linked_ids_left:?}")
            }
        } else {
            let linked_ids = if linked_ids_top.is_empty() {
                linked_ids_left
            } else {
                linked_ids_top
            };
            //println!("Side");
            // It's a side, we take the one that has less than 4 light connected to it or a random one (only for the id 1). We order by ascending order to find it
            let mut possible_values: Vec<u16> = linked_ids
                .into_iter()
                .filter(|idx| !already_in_the_grid.contains(idx))
                .collect();
            possible_values.sort_by(|a, b| {
                map.get(a)
                    .expect("Impossible id found")
                    .len()
                    .cmp(&map.get(b).expect("Impossible id found").len())
            });
            //println!("{:?}", possible_values);
            let value = *possible_values.first().expect("No possible values");
            grid[current_index] = value;
        }
        already_in_the_grid.push(grid[current_index]);
        //println!("Choose : {}", grid[current_index]);
        current_index += 1;
    }
    /*for i in 0..grid_size {
        for j in 0..grid_size {
            print!("{}", grid[i * grid_size + j]);
        }
        println!();
    }*/
    println!("center value : {}", grid[number_of_elements / 2]);
}
