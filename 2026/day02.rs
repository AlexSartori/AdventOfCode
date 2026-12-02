use std::collections::HashMap;

// The waypoints appear in a repeating pattern of six colors: red (r), orange (o), yellow (y), green (g), blue (b), and violet (v)
// -> roygbv
pub fn part_one(mut lines: impl Iterator<Item = String>) -> usize {
    let program = lines.next().unwrap();

    let waypoints = &['r', 'o', 'y', 'g', 'b', 'v'];
    let mut distance = 0usize;

    program.chars().for_each(|c| {
        loop {
            distance += 1;
            if waypoints[distance % waypoints.len()] == c {
                break;
            }
        }
    });

    distance
}

pub fn part_two(mut lines: impl Iterator<Item = String>) -> usize {
    let mut program = HashMap::<char, usize>::new();
    
    lines.next().unwrap().chars().for_each(|c| {
        program.insert(
            c,
            program.get(&c).unwrap_or(&0) + 1
        );
    });
    
    let mut dist = 0_usize;
    let order = &['o', 'y', 'g', 'b', 'v', 'r'];
    let mut curr_pi = order.len() - 1;
    let mut prev_pi = curr_pi;

    loop {
        let wp = order[curr_pi];

        if let Some(n) = program.get(&wp) {
            let wp_prev = order[prev_pi];
            dist += 6 * n - (prev_pi - curr_pi);
            println!("WP: {}->{} x{}, dist: d + {} - {} = {}",
                wp_prev, wp, n, 6*n, prev_pi - curr_pi, dist);
            prev_pi = curr_pi;
        }
        
        if curr_pi == 0 { break; }
        curr_pi -= 1;
    }
    
    dist
}