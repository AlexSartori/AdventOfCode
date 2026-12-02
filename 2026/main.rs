mod day02;

fn main() {
    let input = std::io::stdin().lines();
    let lines = input.map(|l| l.unwrap());
    let res = day02::part_two(lines);
    println!("{}", res);
}
