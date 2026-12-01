use std::fs::File;
use std::io::{BufRead, BufReader};
use std::collections::HashMap;

fn read_file(f_name: &str) -> Vec<i32> {
  let file = File::open(f_name).unwrap();
  let mut reader = BufReader::new(file);
  let mut line = String::new();
  let mut res = vec!();

  while reader.read_line(&mut line).unwrap() > 0 {
    res.push(line.trim_end().parse().unwrap());
    line.clear();
  }

  res
}

fn find_mode<'a, I>(nums: I) -> Option<i32> 
where
  I: IntoIterator<Item = &'a i32>
{
  let mut counts = HashMap::new();
  let mut max_count = 0;
  let mut max_val = None;
  for &i in nums {
    let count = counts.entry(i).or_insert(0);
    *count += 1;
    if *count > max_count {
      max_count = *count;
      max_val = Some(i);
    }
  }
  max_val
}

fn find_least_common<'a, I>(nums: I) -> Option<i32> 
where
  I: IntoIterator<Item = &'a i32>
{
  let mut counts = HashMap::new();
  for &i in nums {
    let count = counts.entry(i).or_insert(0);
    *count += 1;
  }

  let mut least = None;
  let mut least_count = 0;
  for (val, occurance) in &counts {
    match least {
      None => {
        least = Some(*val);
        least_count = *occurance;
      },
      Some(x) => {
        if *occurance < least_count {
          least = Some(*val);
          least_count = *occurance;
        }
      }
    }
  }
  
  least
}

fn find_three_modes(nums: Vec<i32>) -> Option<(i32, i32, i32)> {
  let m1 = find_mode(&nums)?;
  let m2 = find_mode(nums.iter().filter(|&&x| x != m1))?;
  let m3 = find_mode(nums.iter().filter(|&&x| x != m1 && x != m2))?;
  Some((m1, m2, m3))
}

fn find_three_uncommon(nums: Vec<i32>) -> Option<(i32, i32, i32)> {
  let m1 = find_least_common(&nums)?;
  let m2 = find_least_common(nums.iter().filter(|&&x| x != m1))?;
  let m3 = find_least_common(nums.iter().filter(|&&x| x != m1 && x != m2))?;
  Some((m1, m2, m3))
}

fn main() {
  let nums = read_file("input.txt");
  let Some((x, y, z)) = find_three_modes(nums.clone()) else {panic!("not three modes")};
  println!("{:?}", x * y * z);

  let Some((x, y, z)) = find_three_uncommon(nums) else {panic!("not three modes")};
  println!("{:?}", x * y * z);
}
