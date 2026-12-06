use std::collections::HashMap;
use std::collections::VecDeque;

type Graph = HashMap<u32, Vec<u32>>;

fn parse_input(input: &str) -> Graph {
    input.lines().fold(Graph::new(), |mut graph, line| {
        let mut parts = line.split(['-', ','])
            .map(|n| n.parse().unwrap());

        let a = parts.next().unwrap();
        for b in parts {
            graph.entry(a).or_default().push(b);
            graph.entry(b).or_default().push(a);
        }

        graph
    })
}

fn distance_map(graph: &Graph, start: u32) -> HashMap<u32, i32> {
    let mut dist = HashMap::from([(start, 0)]);
    let mut queue = VecDeque::from([(start, 0)]);

    while let Some((node, node_dist)) = queue.pop_front() {
        for &succ in &graph[&node] {
            dist.entry(succ).or_insert_with(|| {
                queue.push_back((succ, node_dist + 1));
                node_dist + 1
            });
        }
    }

    dist
}

fn position_map(graph: &Graph) -> (HashMap<u32, (i32, i32)>, i32) {
    let (&c0, _) = graph.iter()
        .find(|(_, e)| e.len() == 2)
        .unwrap();

    let c0_dists = distance_map(graph, c0);

    let (&c1, _) = graph.iter()
        .filter(|&(&n, e)| n != c0 && e.len() == 2)
        .min_by_key(|(n, _)| c0_dists[n])
        .unwrap();

    let c1_dists = distance_map(graph, c1);

    let max = c0_dists[&c1];
    let pos = c0_dists.iter()
        .map(|(&n, d0)| {
            let d1 = c1_dists[&n];
            let x = (d0 - d1 + max) / 2;
            let y = (d0 + d1 - max) / 2;
            (n, (x, y))
        })
        .collect();

    (pos, max)
}

fn symmetries((x, y): (i32, i32), max: i32) -> [(i32, i32); 8] {
    [
        (      x,       y),
        (      y, max - x),
        (max - x, max - y),
        (max - y,       x),
        (      y,       x),
        (      x, max - y),
        (max - y, max - x),
        (max - x,       y),
    ]
}

fn part_1(input: String) -> u32 {
    let graph = parse_input(&input);
    let (pos, max) = position_map(&graph);
    
    pos.iter()
        .find(|&(_, &p)| p == (max / 2, max / 2))
        .map(|(&n, _)| n)
        .unwrap()
}

fn part_2(input: String) -> String {
    let graph = parse_input(&input);
    let (pos, max) = position_map(&graph);

    let s1 = symmetries(pos[&1], max);
    let s2 = symmetries(pos[&2], max);
    let s3 = symmetries(pos[&3], max);
    let sk = symmetries(pos[&2026], max);

    for i in 0..8 {
        let (x1, y1) = s1[i];
        let (mut x2, mut y2) = s2[i];
        let (mut x3, mut y3) = s3[i];
        let (mut xk, mut yk) = sk[i];

        (x2, y2) = (x2 - x1 + 47, y2 - y1 + 30);
        (x3, y3) = (x3 - x1 + 47, y3 - y1 + 30);
        (xk, yk) = (xk - x1 + 47, yk - y1 + 30);

        if (x2, y2) == (29, 59) && (x3, y3) == (56, 35) {
            return format!("{xk},{yk}");
        }
    }

    panic!()
}

aoc::main!();
