use std::fs::File;
use std::io::{BufRead, BufReader};

fn read_file(f_name: &str) -> String {
  let file = File::open(f_name).unwrap();
  let mut reader = BufReader::new(file);
  let mut line = String::new();

  reader.read_line(&mut line).unwrap();
  line.truncate(line.trim_end().len());
  line
}

fn step(cur_pos: char, next_pos: char) -> u32 {
  let tape = "roygbvroygbv";
  let Some(start) = tape.find(cur_pos) else {panic!("at an illegal pos")};
  let Some(end) = tape[(start+1)..].find(next_pos) else {panic!("at an illegal pos")};
  (end+1) as u32
}

fn run_prog(prog: &str) -> u32 {
  let mut cur_pos = 'r';
  let mut cur_dist = 0;
  for pos in prog.chars() {
    let dist = step(cur_pos, pos);
    cur_dist += dist;
    cur_pos = pos;
  }
  cur_dist
}

// sort program into
// r, v, b, g, y, o
fn sort_prog(prog: &str) -> String {
  let order = "rvbgyo";
  let mut temp = prog.chars().collect::<Vec<_>>();
  temp.sort_by(|a, b| {
    let pos_a = order.find(*a).unwrap();
    let pos_b = order.find(*b).unwrap();
    pos_a.cmp(&pos_b)
  });
  temp.into_iter().collect()
}

fn main() {
  let nums = read_file("input.txt");
  println!("{:?}", nums);
  let dist = run_prog(&nums);
  println!("{:?}", dist);
  let dist = run_prog(&sort_prog(&nums));
  println!("{:?}", dist);
}
