use std::collections::HashMap;

pub struct SolutionDay3 {
    grid: Vec<Vec<char>>,
}

impl SolutionDay3 {
    pub fn new(input: &str) -> Self {
        let grid = input.lines().map(|line| line.chars().collect()).collect();
        Self { grid }
    }

    pub fn solve1(&self) -> i64 {
        let mut count = 0;
        for (row, line) in self.grid.iter().enumerate() {
            for left in 0..line.len() {
                if line[left] != '#' {
                    continue;
                }
                for right in (left + 1)..line.len() {
                    if line[right] != '#' {
                        continue;
                    }
                    let below = row + (right - left);
                    if self.is_hash(below, left) && self.is_hash(below, right) {
                        count += 1;
                    }
                }
            }
        }
        count
    }

    pub fn solve2(&self) -> i64 {
        let mut points: Vec<(usize, usize)> = Vec::new();
        for (y, line) in self.grid.iter().enumerate() {
            for (x, &c) in line.iter().enumerate() {
                if c == '#' {
                    points.push((x, y));
                }
            }
        }

        let mut distances: HashMap<(usize, usize), HashMap<usize, Vec<(usize, usize)>>> =
            HashMap::new();
        for &a in &points {
            let by_distance = distances.entry(a).or_default();
            for &b in &points {
                if a == b {
                    continue;
                }
                by_distance
                    .entry(Self::squared_distance(a, b))
                    .or_default()
                    .push(b);
            }
        }

        let mut count = 0;
        for (&a, by_distance) in &distances {
            for (&dist, at_dist) in by_distance {
                for &b in at_dist {
                    for &c in &distances[&b][&dist] {
                        if c == a {
                            continue;
                        }
                        for &d in &distances[&c][&dist] {
                            if d != b
                                && Self::squared_distance(d, a) == dist
                                && Self::squared_distance(a, c) == Self::squared_distance(b, d)
                            {
                                count += 1;
                            }
                        }
                    }
                }
            }
        }
        // each square is found 8 times: 4 starting corners x 2 directions
        count / 8
    }

    fn squared_distance(a: (usize, usize), b: (usize, usize)) -> usize {
        let dx = a.0.abs_diff(b.0);
        let dy = a.1.abs_diff(b.1);
        dx * dx + dy * dy
    }

    fn is_hash(&self, row: usize, col: usize) -> bool {
        self.grid.get(row).and_then(|line| line.get(col)) == Some(&'#')
    }
}
