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
                panic!(
                    "No valid id found for id {current_index} with candidates : {linked_ids_top:?} and {linked_ids_left:?}"
                )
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

    // The real coordinate on the aoc day 6 page, using f64 for later 2d coordinate transformation
    let real_coordinate_id_1 = (47.0, 30.0);
    let real_coordinate_id_2 = (29.0, 59.0);
    let real_coordinate_id_3 = (56.0, 35.0);

    // part 2, find current orientation
    let mut coordinate_id_1_opt = None;
    let mut coordinate_id_2_opt = None;
    let mut coordinate_id_3_opt = None;
    let mut coordinate_id_2026_opt = None;
    for (idx, value) in grid.iter().enumerate() {
        if *value == 1 {
            coordinate_id_1_opt =
                Some((idx as f64 / grid_size as f64, idx as f64 % grid_size as f64));
        } else if *value == 2 {
            coordinate_id_2_opt =
                Some((idx as f64 / grid_size as f64, idx as f64 % grid_size as f64));
        } else if *value == 3 {
            coordinate_id_3_opt =
                Some((idx as f64 / grid_size as f64, idx as f64 % grid_size as f64));
        } else if *value == 2026 {
            coordinate_id_2026_opt =
                Some((idx as f64 / grid_size as f64, idx as f64 % grid_size as f64));
        }
    }
    let coordinate_id_1 = coordinate_id_1_opt.expect("ID 1 not found in grid");
    let coordinate_id_2 = coordinate_id_2_opt.expect("ID 2 not found in grid");
    let coordinate_id_3 = coordinate_id_3_opt.expect("ID 3 not found in grid");
    let coordinate_id_2026 = coordinate_id_2026_opt.expect("ID 2026 not found in grid");

    // 2D coordinate transformation using Cramer's rule https://fr.wikipedia.org/wiki/R%C3%A8gle_de_Cramer
    // AI was used to understand how to apply this solution
    let det = coordinate_id_1.0 * (coordinate_id_2.1 - coordinate_id_3.1)
        + coordinate_id_2.0 * (coordinate_id_3.1 - coordinate_id_1.1)
        + coordinate_id_3.0 * (coordinate_id_1.1 - coordinate_id_2.1);

    // Cramer's rule divides by `det`.
    // A very small determinant would make the calculated coordinates unstable.
    if det.abs() < 1e-10 {
        panic!("Reference points do not define a stable coordinate transform");
    }

    // Just didn't want to create a 11 parameter function or a struct for it
    let solve = |v1: f64, v2: f64, v3: f64| {
        let a = (v1 * (coordinate_id_2.1 - coordinate_id_3.1)
            + v2 * (coordinate_id_3.1 - coordinate_id_1.1)
            + v3 * (coordinate_id_1.1 - coordinate_id_2.1))
            / det;

        let b = (v1 * (coordinate_id_3.0 - coordinate_id_2.0)
            + v2 * (coordinate_id_1.0 - coordinate_id_3.0)
            + v3 * (coordinate_id_2.0 - coordinate_id_1.0))
            / det;

        let c = (v1
            * (coordinate_id_2.0 * coordinate_id_3.1 - coordinate_id_3.0 * coordinate_id_2.1)
            + v2 * (coordinate_id_3.0 * coordinate_id_1.1 - coordinate_id_1.0 * coordinate_id_3.1)
            + v3 * (coordinate_id_1.0 * coordinate_id_2.1 - coordinate_id_2.0 * coordinate_id_1.1))
            / det;

        (a, b, c)
    };

    let (a, b, c) = solve(
        real_coordinate_id_1.0,
        real_coordinate_id_2.0,
        real_coordinate_id_3.0,
    );
    let (d, e, f) = solve(
        real_coordinate_id_1.1,
        real_coordinate_id_2.1,
        real_coordinate_id_3.1,
    );

    let real_coordinate_2026 = (
        a * coordinate_id_2026.0 + b * coordinate_id_2026.1 + c,
        d * coordinate_id_2026.0 + e * coordinate_id_2026.1 + f,
    );
    // might have small approximation error (for example, with this input, i'm getting 42.99 which mean 43)
    println!("Real coordinate 2026 : {:?}", real_coordinate_2026);
}
