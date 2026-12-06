use std::collections::HashSet;

pub struct SolutionDay5 {
    buttons: Vec<Box<dyn Fn(i64) -> i64>>,
}

impl SolutionDay5 {
    pub fn new(input: &str) -> Self {
        let mut buttons: Vec<Box<dyn Fn(i64) -> i64>> = Vec::new();
        for v in input.split_whitespace() {
            if v.contains("->") {
                let to_replace = v.chars().nth(1).unwrap().to_digit(10).unwrap() as i64;
                let replace_with = v.chars().nth(4).unwrap().to_digit(10).unwrap() as i64;
                buttons.push(Box::new(move |x| {
                    x.to_string()
                        .replace(&to_replace.to_string(), &replace_with.to_string())
                        .parse()
                        .unwrap()
                }));
            } else if v.contains('*') {
                let a = v.chars().nth(2).unwrap().to_digit(10).unwrap() as i64;
                buttons.push(Box::new(move |x| x * a));
            } else if v.contains('/') {
                let a = v.chars().nth(2).unwrap().to_digit(10).unwrap() as i64;
                buttons.push(Box::new(move |x| x / a));
            } else if v == "[oct]" {
                buttons.push(Box::new(|x| format!("{x:o}").parse().unwrap()));
            } else if v == "[bksp]" {
                buttons.push(Box::new(|x| x / 10));
            } else {
                let a = v.chars().nth(1).unwrap().to_digit(10).unwrap() as i64;
                buttons.push(Box::new(move |x| {
                    if x == 0 { a } else { format!("{x}{a}").parse().unwrap() }
                }));
            }
        }
        Self { buttons }
    }

    pub fn solve1(&self) -> i64 {
        let mut seen = HashSet::new();
        for first in &self.buttons {
            for second in &self.buttons {
                for third in &self.buttons {
                    let mut value = 0;
                    value = first(value);
                    seen.insert(value);
                    value = second(value);
                    seen.insert(value);
                    value = third(value);
                    seen.insert(value);
                }
            }
        }
        seen.iter().sum()
    }

    pub fn solve2(&self) -> i64 {
        let mut seen = HashSet::new();
        self.explore(0, &mut seen);
        seen.iter().sum()
    }

    fn explore(&self, value: i64, seen: &mut HashSet<i64>) {
        for button in &self.buttons {
            let result = button(value);
            if result == 0 || result > 9999 {
                continue;
            }
            if seen.insert(result) && result < 9999 {
                self.explore(result, seen);
            }
        }
    }
}
