fn main() {
    let input = std::fs::read_to_string("../input.txt").expect("Failed to read input file");
    let mut map_num: std::collections::HashMap<u32, u32> = std::collections::HashMap::new();
    for i in input.lines() {
        let num = i.parse::<u32>().unwrap();
        map_num
            .entry(num)
            .and_modify(|e| {
                *e += 1;
            })
            .or_insert(1);
    }
    // order by value
    let mut vec_num: Vec<(u32, u32)> = map_num.into_iter().collect();
    vec_num.sort_by(|a, b| b.1.cmp(&a.1));
    println!(
        "Result : {}*{}*{}={}",
        vec_num[0].0,
        vec_num[1].0,
        vec_num[2].0,
        vec_num[0].0 * vec_num[1].0 * vec_num[2].0
    );
}
