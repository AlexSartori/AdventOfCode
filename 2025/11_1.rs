use std::collections::{HashMap, VecDeque};

fn count_paths(graph: &HashMap<String, Vec<String>>) -> i32 {
    let mut n_paths = 0i32;
    let mut frontier: VecDeque<&str> = VecDeque::new();
    frontier.push_back("you");

    while let Some(n) = frontier.pop_front() {
        if n == "out" {
            n_paths += 1;
        } else {
            graph[n].iter().for_each(
                |v| frontier.push_back(v)
            );
        }
    }

    n_paths
}

fn main() {
    let mut graph: HashMap<String, Vec<String>> = HashMap::new();
    
    for line in std::io::stdin().lines() {
        let l = line.unwrap();
        let (src, outs) = l.split_once(": ").unwrap();
        
        if !graph.contains_key(src) {
            graph.insert(String::from(src), Vec::new());
        }

        for o in outs.split(" ") {
            graph.get_mut(src).unwrap().push(String::from(o));
        }
    }

    println!("{}", count_paths(&graph));
}