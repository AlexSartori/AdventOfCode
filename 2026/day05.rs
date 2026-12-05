use std::{collections::HashSet, fmt::Debug, ops::{Mul, MulAssign}};

use crate::day05::Button::*;

#[derive(Debug,Copy,Clone)]
enum Button {
    Append(u8),
    Multiply(u8),
    FloorDiv(u8),
    Substitute(u8, u8),
    Octal,
    Backspace
}

impl From<&str> for Button {
    fn from(value_raw: &str) -> Self {
        let val = &value_raw[1..value_raw.len()-1];
        
        if val == "bksp" {
            Backspace
        } else if val =="oct" {
            Octal
        } else if val.contains("->") {
            Substitute(num_at(&val, 0), num_at(&val, val.len() - 1))
        } else if val.starts_with('*') {
            Multiply(num_at(&val, 1))
        } else if val.starts_with('/') {
            FloorDiv(num_at(&val, 1))
        } else {
            Append(num_at(&val, 0))
        }
    }
}

impl Button {
    fn apply_to(&self, display: &mut u64) {
        match self {
            Append(n) => *display = (*display * 10) + (*n as u64),
            Multiply(n) => *display = *display * *n as u64,
            FloorDiv(n) => *display = display.div_euclid(*n as u64),
            Substitute(a, b) => { 
                let s = format!("{display}")
                    .replace(&a.to_string(), &b.to_string());
                *display = s.parse().unwrap();
            },
            Octal => *display = format!("{display:o}").parse().unwrap(),
            Backspace => *display = display.div_euclid(10),
            _ => panic!()
        }
    }
}

fn num_at(str: &str, pos: usize) -> u8 {
    str.chars().nth(pos).unwrap() as u8 - '0' as u8
}

pub fn part_one(mut lines: impl Iterator<Item = String>) -> u64 {
    let buttons: Vec<Button> = lines
        .nth(0).unwrap()
        .split(' ')
        .map(Button::from)
        .collect();
    
    let max_presses = 3;
    let mut seq = Vec::new();
    let mut results = HashSet::new();
    backtrack_buttons_one(&buttons, &mut seq, max_presses, &mut results);

    let res_vec = Vec::from_iter(results.into_iter());
    res_vec.into_iter().reduce(|acc, x| acc + x).unwrap()
}

fn backtrack_buttons_one(buttons: &Vec<Button>, curr_seq: &mut Vec<Button>, max_presses: usize, results: &mut HashSet<u64>) {
    let k = curr_seq.len();
    if k == max_presses { return; }

    let mut tmp_display = 0u64;
    curr_seq.iter().for_each(|b| b.apply_to(&mut tmp_display));

    for &b in buttons {
        curr_seq.push(b);

        let mut new_disp = tmp_display.clone();
        b.apply_to(&mut new_disp);
        if !results.contains(&new_disp) {
            results.insert(new_disp);
        }

        backtrack_buttons_one(&buttons, curr_seq, max_presses, results);

        curr_seq.pop();

    }
}


pub fn part_two(mut lines: impl Iterator<Item = String>) -> u64 {
    let buttons: Vec<Button> = lines
        .nth(0).unwrap()
        .split(' ')
        .map(Button::from)
        .collect();
    
    let max_n = 9999;
    let mut seq = Vec::new();
    let mut results = HashSet::new();
    backtrack_buttons_two(&buttons, &mut seq, max_n, &mut results);

    let res_vec = Vec::from_iter(results.into_iter());
    res_vec.into_iter().reduce(|acc, x| acc + x).unwrap()
}


fn backtrack_buttons_two(buttons: &Vec<Button>, curr_seq: &mut Vec<Button>, max_n: u64, results: &mut HashSet<u64>) {
    let mut curr_display = 0u64;
    curr_seq.iter().for_each(|b| b.apply_to(&mut curr_display));

    for &b in buttons {
        curr_seq.push(b);

        let mut new_disp = curr_display.clone();
        b.apply_to(&mut new_disp);
        
        if new_disp > max_n {
            curr_seq.pop();
            continue;
        }

        if results.contains(&new_disp) {
            curr_seq.pop();
            continue;
        } else {
            results.insert(new_disp);
        }

        backtrack_buttons_two(&buttons, curr_seq, max_n, results);

        curr_seq.pop();

    }
}