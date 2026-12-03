fn main() {
    let content = std::fs::read_to_string("../input.txt").unwrap();
    let content = content.trim();

    let map: std::collections::HashMap<char, i64> = std::collections::HashMap::from([
        ('r', 0),
        ('o', 1),
        ('y', 2),
        ('g', 3),
        ('b', 4),
        ('v', 5),
    ]);

    let mut total_distance: i64 = 0;
    let mut current_inst = 'r';
    for inst in content.chars() {
        let diff = map.get(&inst).unwrap() - map.get(&current_inst).unwrap();
        if diff <= 0 {
            total_distance += i64::try_from(map.len()).unwrap() + diff;
        } else {
            total_distance += diff;
        }
        current_inst = inst;
    }

    println!("{total_distance}");
}
