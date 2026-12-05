pub struct SolutionDay4 {
    lines: Vec<Vec<char>>,
}

impl SolutionDay4 {
    pub fn new(input: &str) -> Self {
        Self {
            lines: input.lines().map(|line| line.chars().collect()).collect(),
        }
    }

    pub fn solve1(&self) -> i64 {
        self.lines
            .iter()
            .map(|line| Self::shortest_pattern_length(line))
            .sum()
    }

    pub fn solve2(&self) -> i64 {
        Self::shortest_pattern_length(&self.lines.concat())
    }

    fn shortest_pattern_length(mut line: &[char]) -> i64 {
        while let ['?', rest @ ..] = line {
            line = rest;
        }
        while let [rest @ .., '?'] = line {
            line = rest;
        }
        if line.is_empty() {
            return 1;
        }
        let shortest = (1..line.len())
            .find(|&length| Self::pattern_fits(line, length))
            .unwrap_or(line.len());
        shortest as i64
    }

    fn pattern_fits(line: &[char], length: usize) -> bool {
        (0..length).all(|offset| {
            let mut reference_letter = '?';
            line[offset..]
                .iter()
                .step_by(length)
                .all(|&letter| match (reference_letter, letter) {
                    (_, '?') => true,
                    ('?', _) => {
                        reference_letter = letter;
                        true
                    }
                    (reference, letter) => reference == letter,
                })
        })
    }
}
