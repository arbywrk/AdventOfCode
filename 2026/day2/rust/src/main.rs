const COLORS: &[char; 6] = &['r', 'o', 'y', 'g', 'b', 'v'];

fn get_distance(from: usize, to: usize) -> usize {
    (to + COLORS.len() - from - 1) % COLORS.len() + 1
}

fn solve_part_1(program: &[usize]) -> usize {
    let mut distance: usize = 0;
    let mut last_waypoint = 0;
    for &next_waypoint in program {
        distance += get_distance(last_waypoint, next_waypoint);
        last_waypoint = next_waypoint;
    }
    distance
}

fn solve_part_2(program: &[usize]) -> usize {
    let mut waypoint_freq = [0usize; COLORS.len()];
    for &waypoint in program {
        waypoint_freq[waypoint] += 1;
    }

    let mut distance: usize = 0;
    let mut last_waypoint: usize = 0;
    for _ in 0..program.len() {
        let next_waypoint = (0..COLORS.len())
            .map(|offset| (last_waypoint + COLORS.len() - offset) % COLORS.len())
            .find(|&waypoint| waypoint_freq[waypoint] > 0)
            .unwrap();

        distance += get_distance(last_waypoint, next_waypoint);
        waypoint_freq[next_waypoint] -= 1;
        last_waypoint = next_waypoint;
    }
    distance
}

fn main() {
    let program = std::fs::read_to_string("../input.txt").unwrap();
    let program: Vec<usize> = program
        .trim()
        .chars()
        .map(|color| COLORS.iter().position(|&c| c == color).unwrap())
        .collect();
    println!("Solution part 1: {}", solve_part_1(&program));
    println!("Solution part 2: {}", solve_part_2(&program));
}
