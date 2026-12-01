use std::collections::HashMap;

pub struct SolutionDay1 {
    counts: HashMap<i64, i64>,
}

impl SolutionDay1 {
    pub fn new(input: &str) -> Self {
        let mut counts: HashMap<i64, i64> = HashMap::new();
        for line in input.lines() {
            *counts.entry(line.trim().parse().unwrap()).or_insert(0) += 1;
        }

        Self { counts }
    }

    pub fn solve1(&self) -> i64 {
        let mut sorted: Vec<(&i64, &i64)> = self.counts.iter().collect();
        sorted.sort_unstable_by(|a, b| b.1.cmp(a.1));

        Self::product_of_top3(&sorted)
    }

    pub fn solve2(&self) -> i64 {
        let mut sorted: Vec<(&i64, &i64)> = self.counts.iter().collect();
        sorted.sort_unstable_by(|a, b| a.1.cmp(b.1));

        Self::product_of_top3(&sorted)
    }

    fn product_of_top3(sorted: &[(&i64, &i64)]) -> i64 {
        sorted.iter().take(3).map(|(id, _)| **id).product()
    }
}
