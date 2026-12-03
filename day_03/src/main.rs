use std::fs::File;
use std::io::{BufRead, BufReader};

type Verts = Vec<Vec<usize>>;
type Points = Vec<(i32, i32)>;

fn read_file(f_name: &str) -> Vec<Vec<char>> {
  let file = File::open(f_name).unwrap();
  let mut reader = BufReader::new(file);
  let mut line = String::new();
  let mut res = vec!();

  while reader.read_line(&mut line).unwrap() > 0 {
    res.push(line.trim_end().chars().collect());
    line.clear();
  }

  res
}

fn find_all_verts(board: &Vec<Vec<char>>) -> Verts {
  let mut ret = Verts::new();
  for (r, row) in board.iter().enumerate() {
    ret.push(Vec::new());
    for (c, ele) in row.iter().enumerate() {
      if *ele == '#' {
        ret[r].push(c);
      }
    }
  }
  ret
}

fn find_all_points(board: &Vec<Vec<char>>) -> Points {
  let mut ret = Points::new();
  for (r, row) in board.iter().enumerate() {
    for (c, ele) in row.iter().enumerate() {
      if *ele == '#' {
        ret.push((r as i32, c as i32));
      }
    }
  }
  ret
}


fn count_aligned_squares(verts: &Verts) -> u32 {
  let mut ret = 0;
  for row in 0..verts.len() {
    for (col_idx, col) in verts[row].iter().enumerate() {
      for second_col in &verts[row][col_idx+1..] {
        // check (row_2, col) and (row_2, col_2)
        // we know (row, col) and (row, col_2) exists already
        let distance = second_col - col;
        let col_2 = col + distance;
        let row_2 = row + distance;
        if row_2 < verts.len() {
          let square = verts[row_2].contains(col) && verts[row_2].contains(&col_2);
          if square {
            ret += 1;
          }
        }
      }
    }
  }
  ret
}

fn count_unaligned_squares(points: &Points) -> u32 {
  let mut ret = 0;
  for p1 in points {
    for p2 in points {
      if p1 == p2 {
        continue;
      }
      let (x1, y1) = p1.clone();
      let (x2, y2) = p2.clone();
      let dx = x2 - x1;
      let dy = y2 - y1;

      // the cw (dy, -dx)
      {
        let cw_vec = (dy, -dx);
        let p3 = (p1.0 + cw_vec.0, p1.1 + cw_vec.1);
        let p4 = (p2.0 + cw_vec.0, p2.1 + cw_vec.1);
        if points.binary_search(&p3).is_ok() && points.binary_search(&p4).is_ok() {
          ret += 1;
        }
      }
      
      // the ccw (-dy, dx)
      {
        let ccw_vec = (-dy, dx);
        let p3 = (p1.0 + ccw_vec.0, p1.1 + ccw_vec.1);
        let p4 = (p2.0 + ccw_vec.0, p2.1 + ccw_vec.1);
        if points.binary_search(&p3).is_ok() && points.binary_search(&p4).is_ok() {
          ret += 1;
        }
      }
    }
  }
  ret / 8
}

fn main() {
  let board = read_file("input.txt");
  let verts = find_all_verts(&board);
  let mut points = find_all_points(&board);
  points.sort();
  println!("{:?}", count_aligned_squares(&verts));
  println!("{:?}", count_unaligned_squares(&points));
}
