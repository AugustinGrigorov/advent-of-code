pub struct SolutionDay2 {
    path: Vec<char>,
}

impl SolutionDay2 {
    pub fn new(input: &str) -> Self {
        let path: Vec<char> = input.trim().chars().collect();
        Self { path }
    }

    pub fn solve1(&self) -> i64 {
        let mut path = vec!['r'];
        path.extend(&self.path);
        path.windows(2)
            .map(|pair| {
                let diff = Self::color_value(pair[1]) - Self::color_value(pair[0]);
                if diff <= 0 {
                    diff + 6
                } else {
                    diff
                }
            })
            .sum()
    }

    pub fn solve2(&self) -> i64 {
        let mut counts = [0i64; 6];
        self.path
            .iter()
            .for_each(|&c| counts[Self::color_value(c) as usize] += 1);
        let mut total = counts.iter().map(|&n| n * 6).sum::<i64>();

        let mut step = 0;
        for &n in &counts {
            if n == 0 {
                step += 1;
            } else {
                total -= step;
                step = 1;
            }
        }

        total
    }

    fn color_value(c: char) -> i64 {
        match c {
            'r' => 0,
            'o' => 1,
            'y' => 2,
            'g' => 3,
            'b' => 4,
            'v' => 5,
            _ => panic!("unknown color {}", c),
        }
    }
}
