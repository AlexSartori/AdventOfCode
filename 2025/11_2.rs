use std::collections::HashMap;

fn dfs_cnt(
        graph: &Vec<Vec<bool>>, from: usize, to: usize, cache: &mut HashMap<usize, u64>
    ) -> u64 {
    
    if from == to {
        1
    } else if cache.contains_key(&from) {
        cache[&from]
    } else {
        let mut sum = 0u64;

        for (id, v) in graph[from].iter().enumerate() {
            if *v {
                sum += dfs_cnt(graph, id, to, cache);
            }
        }

        cache.insert(from, sum);
        sum
    }
}

fn main() {
    const N: usize = 600;
    let mut next_id: usize = 0;
    let mut graph = vec![vec![false;N];N];
    let mut str2id: HashMap<String, usize> = HashMap::new();
    
    for line in std::io::stdin().lines() {
        let l = line.unwrap();
        let (src, outs) = l.split_once(": ").unwrap();
        
        let src_id = match str2id.get(src) {
            Some(i) => *i,
            None => {
                str2id.insert(src.to_owned(), next_id);
                next_id += 1;
                str2id[src]
            }
        };

        for o in outs.split(" ") {
            let o_id = match str2id.get(o) {
                Some(i) => *i,
                None => {
                    str2id.insert(o.to_owned(), next_id);
                    next_id += 1;
                    str2id[o]
                }
            };

            graph[src_id][o_id] = true;
        }
    }

    let dac2out = dfs_cnt(
        &graph, str2id["dac"], str2id["out"], &mut HashMap::new()
    );
    println!("DAC -> OUT = {}", dac2out);

    let fft2dac = dfs_cnt(
        &graph, str2id["fft"], str2id["dac"], &mut HashMap::new()
    );
    println!("FFT -> DAC = {}", fft2dac);

    let svr2fft = dfs_cnt(
        &graph, str2id["svr"], str2id["fft"], &mut HashMap::new()
    );
    println!("SVR -> FFT = {}", svr2fft);

    println!("\nSVR -> FFT -> DAC -> OUT = {}", svr2fft * fft2dac * dac2out);
}