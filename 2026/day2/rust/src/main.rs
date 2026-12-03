static INSTRUCTIONS: std::sync::LazyLock<Vec<char>> =
    std::sync::LazyLock::new(|| vec!['r', 'o', 'y', 'g', 'b', 'v']);
static MAP: std::sync::LazyLock<std::collections::HashMap<char, i64>> =
    std::sync::LazyLock::new(|| {
        std::collections::HashMap::from([
            ('r', 0),
            ('o', 1),
            ('y', 2),
            ('g', 3),
            ('b', 4),
            ('v', 5),
        ])
    });

fn get_distance(from: char, to: char) -> i64 {
    let diff = MAP.get(&to).unwrap() - MAP.get(&from).unwrap();
    if diff <= 0 {
        i64::try_from(MAP.len()).unwrap() + diff
    } else {
        diff
    }
}

fn solve_part_1(content: Vec<char>) {
    let mut total_distance: i64 = 0;
    let mut current_inst = 'r';
    for inst in content {
        total_distance += get_distance(current_inst, inst);
        current_inst = inst;
    }

    println!("Solution part 1: {total_distance}");
}

fn solve_part_2(content: Vec<char>) {
    let mut content = content.clone();
    let mut current_inst = 'r';
    let mut total_jum: i64 = 0;
    while !content.is_empty() {
        // determine which char would have the highest jump
        let (highest_jump_code, _) = INSTRUCTIONS
            .iter()
            .enumerate()
            .reduce(|(a_code, a_inst), (b_code, b_inst)| {
                if get_distance(current_inst, *a_inst) > get_distance(current_inst, *b_inst) {
                    (a_code, a_inst)
                } else {
                    (b_code, b_inst)
                }
            })
            .unwrap();

        // iterate downwards from that one trying to find the higherst jump
        for candidat_inst in INSTRUCTIONS[0..=highest_jump_code]
            .iter()
            .rev()
            .chain(INSTRUCTIONS[highest_jump_code + 1..].iter().rev())
        {
            match content.iter().position(|e| e == candidat_inst) {
                Some(idx) => {
                    total_jum += get_distance(current_inst, *candidat_inst);
                    current_inst = *candidat_inst;
                    content.swap_remove(idx);
                    break;
                }
                None => {
                    continue;
                }
            }
        }
    }

    println!("Solution part 2: {total_jum}");
}

fn main() {
    let content = std::fs::read_to_string("../input.txt").unwrap();
    let content: Vec<char> = content.trim().chars().collect();
    solve_part_1(content.clone());
    solve_part_2(content);
}
