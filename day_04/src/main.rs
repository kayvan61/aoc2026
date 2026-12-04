use std::fs::File;
use std::io::{BufRead, BufReader};

fn read_file(f_name: &str) -> Vec<Vec<u8>> {
  let file = File::open(f_name).unwrap();
  let mut reader = BufReader::new(file);
  let mut line = String::new();
  let mut res = vec!();

  while reader.read_line(&mut line).unwrap() > 0 {
    res.push(line.trim_end().bytes().collect());
    line.clear();
  }

  res
}

fn match_subseq(code: &[u8], inst: &[u8]) -> bool {
    if inst.is_empty() || code.len() < inst.len() {
        return false;
    }

    let mut chunks = code.chunks_exact(inst.len());
    for chunk in &mut chunks {
        if !chunk.iter().zip(inst).all(|(&c, &t)| (c == b'?') | (c == t)) {
            return false;
        }
    }

    chunks
        .remainder()
        .iter()
        .zip(inst)
        .all(|(&c, &t)| (c == b'?') | (c == t))
}

fn find_sequence(code: &Vec<u8>, instrs: &mut Vec<u8>, cur_idx: usize, best: &mut u32) -> u32 {
    let cur_len = instrs.len() as u32;
    if cur_len >= *best {
        return *best;
    }
    
    if match_subseq(code, &instrs) {
        *best = cur_len;
        return cur_len;
    }

    if cur_idx >= code.len() {
        return *best;
    }
    
    match code[cur_idx] {
        b'?' => {
            for option in b"roygbv" {
                if cur_len + 1 >= *best {
                    break;
                }
                instrs.push(*option);
                find_sequence(code, instrs, cur_idx+1, best);
                instrs.pop();
            }
            *best
        },
        c => {
            instrs.push(c);
            let l = find_sequence(code, instrs, cur_idx+1, best);
            instrs.pop();
            l
        },
    }
}

fn seq_of_len_exists(code: &Vec<u8>, length: usize) -> bool {
    let mut proposed_seq = vec![b'?'; length];
    for (i, &c) in code.iter().enumerate() {
        if code[i] == b'?' {
            continue;
        }
        if proposed_seq[i % length] == b'?' {
            proposed_seq[i % length] = c;
        }
        else if proposed_seq[i % length] != c {
            return false;
        }
    }
    true
}

fn directly_find_sequence(code: &Vec<u8>) -> u32 {
    for seq_len in 1..=code.len() {
        if seq_of_len_exists(code, seq_len) {
            return seq_len as u32;
        }
    }
    code.len() as u32
}

fn main() {
    let fname = "input.txt";
    
    let puzzle = read_file(fname);
    let sum : u32 = puzzle.into_iter().map(|i| {
        let mut len = i.len() as u32;
        find_sequence(&i, &mut Vec::new(), 0, &mut len)
    }).sum();
    println!("{:?}", sum);

    let puzzle = read_file(fname);
    let sum : u32 = puzzle.into_iter().map(|i| {
        directly_find_sequence(&i)
    }).sum();
    println!("{:?}", sum);

    let puzzle = read_file(fname).into_iter().fold(Vec::new(), |mut acc, x| {acc.extend(x); acc});
    println!("{:?}", directly_find_sequence(&puzzle))
}
