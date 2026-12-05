mod day05;

fn main() {
    let input = std::io::stdin().lines();
    let lines = input.map(|l| l.unwrap());
    let res = day05::part_two(lines);
    println!("{}", res);
}
