use std::collections::{HashSet, LinkedList, VecDeque};

pub struct SolutionDay6 {
    graph: Vec<LinkedList<usize>>,
    corners: Vec<usize>,
}

impl SolutionDay6 {
    pub fn new(input: &str) -> Self {
        let mut graph: Vec<LinkedList<usize>> = Vec::new();
        for line in input.lines() {
            let (node, neighbours) = line.split_once('-').unwrap();
            let node: usize = node.parse().unwrap();
            for neighbour in neighbours.split(',') {
                let neighbour: usize = neighbour.parse().unwrap();
                let size_needed = node.max(neighbour) + 1;
                if graph.len() < size_needed {
                    graph.resize(size_needed, LinkedList::new());
                }
                graph[node].push_back(neighbour);
                graph[neighbour].push_back(node);
            }
        }
        let corners: Vec<usize> = (0..graph.len())
            .filter(|&node| graph[node].len() == 2)
            .collect();
        assert_eq!(
            corners.len(),
            4,
            "expected exactly 4 corners, found {corners:?}"
        );
        Self { graph, corners }
    }

    pub fn solve1(&self) -> i64 {
        let mut distances: Vec<(usize, Vec<usize>)> = Vec::new();
        for i in 0..self.corners.len() {
            for j in (i + 1)..self.corners.len() {
                let first = self.corners[i];
                let second = self.corners[j];
                let (meetings, distance) =
                    self.find_meeting_points_and_shortest_path(first, second);
                distances.push((distance, meetings));
            }
        }
        distances.sort_by(|a, b| b.0.cmp(&a.0));
        let longest = distances[0].0;
        let longest_meetings: Vec<&Vec<usize>> = distances
            .iter()
            .filter(|(distance, _)| *distance == longest)
            .map(|(_, meetings)| meetings)
            .collect();
        assert_eq!(longest_meetings.len(), 2);
        let shared_meeting = longest_meetings[0]
            .iter()
            .find(|meeting| longest_meetings[1].contains(meeting))
            .expect("the two longest paths share no meeting point");
        *shared_meeting as i64
    }

    pub fn solve2(&self) -> (i64, i64) {
        let largest = self.graph.len() - 1;
        let size = (largest as f64).sqrt() as usize;
        let grid: Vec<Vec<i64>> = vec![vec![0; size]; size];
        let mut paths: Vec<Vec<usize>> = Vec::new();
        for i in 0..self.corners.len() {
            for j in (i + 1)..self.corners.len() {
                paths.push(self.shortest_path(self.corners[i], self.corners[j]));
            }
        }
        paths.sort_by_key(|path| path.len());
        let shortest_paths: Vec<Vec<usize>> = paths.into_iter().take(4).collect();

        let mut corner_set: HashSet<usize> = HashSet::new();
        for path in &shortest_paths {
            corner_set.insert(path[0]);
            corner_set.insert(*path.last().unwrap());
        }

        let mut graphs_to_complete: Vec<Vec<Vec<i64>>> = Vec::new();
        for &corner in &corner_set {
            let mut edges: Vec<Vec<usize>> = shortest_paths
                .iter()
                .filter(|path| path.contains(&corner))
                .cloned()
                .collect();
            for edge in &mut edges {
                if *edge.last().unwrap() == corner {
                    edge.reverse();
                }
            }

            let mut first_grid = vec![vec![0; size]; size];
            let mut second_grid = vec![vec![0; size]; size];
            for (k, &node) in edges[0].iter().enumerate() {
                first_grid[0][k] = node as i64;
                second_grid[k][0] = node as i64;
            }
            for (k, &node) in edges[1].iter().enumerate() {
                first_grid[k][0] = node as i64;
                second_grid[0][k] = node as i64;
            }

            graphs_to_complete.push(first_grid);
            graphs_to_complete.push(second_grid);
        }

        let completed_graphs: Vec<Vec<Vec<i64>>> = graphs_to_complete
            .into_iter()
            .map(|graph| self.complete_graph(graph))
            .collect();
        let correct_graph = completed_graphs
            .iter()
            .find(|graph| {
                let Some((row_1, col_1)) = Self::position_of(graph, 1) else {
                    return false;
                };
                let row_offset = 47 - row_1;
                let col_offset = 30 - col_1;
                Self::position_of(graph, 2) == Some((29 - row_offset, 59 - col_offset))
                    && Self::position_of(graph, 3) == Some((56 - row_offset, 35 - col_offset))
            })
            .expect("no graph matches the light positions");
        let (row_1, col_1) = Self::position_of(correct_graph, 1).unwrap();
        let row_offset = 47 - row_1;
        let col_offset = 30 - col_1;
        let (row, col) = Self::position_of(correct_graph, 2026).expect("2026 is not in the graph");
        (row + row_offset, col + col_offset)
    }

    fn position_of(graph: &Vec<Vec<i64>>, id: i64) -> Option<(i64, i64)> {
        for (row, cells) in graph.iter().enumerate() {
            if let Some(col) = cells.iter().position(|&cell| cell == id) {
                return Some((row as i64, col as i64));
            }
        }
        None
    }

    fn complete_graph(&self, mut graph: Vec<Vec<i64>>) -> Vec<Vec<i64>> {
        for row in 1..graph.len() {
            for col in 1..graph.len() {
                let above = graph[row - 1][col] as usize;
                let before = graph[row][col - 1] as usize;
                let above_before = graph[row - 1][col - 1] as usize;

                let candidates: Vec<usize> = self.graph[above]
                    .iter()
                    .copied()
                    .filter(|&neighbour| neighbour != above_before)
                    .collect();
                for &neighbour in &self.graph[before] {
                    if neighbour != above_before && candidates.contains(&neighbour) {
                        graph[row][col] = neighbour as i64;
                    }
                }
            }
        }
        graph
    }

    fn shortest_path(&self, start: usize, goal: usize) -> Vec<usize> {
        let mut parent: Vec<Option<usize>> = vec![None; self.graph.len()];
        let mut visited = HashSet::from([start]);
        let mut queue = VecDeque::from([start]);
        while let Some(node) = queue.pop_front() {
            if node == goal {
                let mut path = Vec::new();
                let mut current = Some(goal);
                while let Some(step) = current {
                    path.push(step);
                    current = parent[step];
                }
                path.reverse();
                return path;
            }
            for &next in &self.graph[node] {
                if visited.insert(next) {
                    parent[next] = Some(node);
                    queue.push_back(next);
                }
            }
        }
        panic!("no path from {start} to {goal}");
    }

    fn find_meeting_points_and_shortest_path(
        &self,
        start: usize,
        goal: usize,
    ) -> (Vec<usize>, usize) {
        if start == goal {
            return (vec![start], 0);
        }
        let mut visited_from_start = HashSet::from([start]);
        let mut visited_from_goal = HashSet::from([goal]);
        let mut distance_from_start = 0;
        let mut distance_from_goal = 0;
        let mut frontier_from_start = VecDeque::from([start]);
        let mut frontier_from_goal = VecDeque::from([goal]);

        while !frontier_from_start.is_empty() && !frontier_from_goal.is_empty() {
            let meetings = if distance_from_start <= distance_from_goal {
                self.expand_level(
                    &mut frontier_from_start,
                    &mut visited_from_start,
                    &mut distance_from_start,
                    &visited_from_goal,
                )
            } else {
                self.expand_level(
                    &mut frontier_from_goal,
                    &mut visited_from_goal,
                    &mut distance_from_goal,
                    &visited_from_start,
                )
            };

            if !meetings.is_empty() {
                return (meetings, distance_from_start + distance_from_goal);
            }
        }
        panic!("no path from {start} to {goal}");
    }

    fn expand_level(
        &self,
        frontier: &mut VecDeque<usize>,
        visited: &mut HashSet<usize>,
        distance: &mut usize,
        other_visited: &HashSet<usize>,
    ) -> Vec<usize> {
        *distance += 1;
        let mut meetings = Vec::new();
        for _ in 0..frontier.len() {
            let node = frontier.pop_front().unwrap();
            for &next in &self.graph[node] {
                if !visited.insert(next) {
                    continue;
                }
                if other_visited.contains(&next) {
                    meetings.push(next);
                }
                frontier.push_back(next);
            }
        }
        meetings
    }
}
