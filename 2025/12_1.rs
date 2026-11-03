fn main() {
    let lines: Vec<String> = std::io::stdin().lines().map(|l| l.unwrap()).collect();

    let mut packages: Vec<Vec<Vec<bool>>> = Vec::new();
    let mut i = 0;
    loop {
        if lines[i].contains("x") { break; }
        // i = id
        let mut v = Vec::new();
        v.push(lines[i+1].chars().map(|c| c == '#').collect());
        v.push(lines[i+2].chars().map(|c| c == '#').collect());
        v.push(lines[i+3].chars().map(|c| c == '#').collect());
        // i+4 = ''
        packages.push(v);
        i += 5;
    }

    let mut possible = 0;

    for k in i..lines.len() {
        let (size, nums) = lines[k].split_once(": ").unwrap();
        let (w, h) = size.split_once("x").unwrap();
        let area: i32 = w.parse::<i32>().unwrap() * h.parse::<i32>().unwrap();
        let boxes: i32 = nums.split(" ")
            .map(|n| n.parse::<i32>().unwrap() * 3 * 3)
            .sum();
        // println!("{} {}", boxes, area);
        if boxes <= area {
            possible += 1;
        }
    }

    println!("{}", possible);
}