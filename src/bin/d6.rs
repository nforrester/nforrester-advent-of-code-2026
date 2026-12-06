use std::fs;
use std::collections::{HashMap, HashSet, VecDeque};

type Id = u64;
type Network = HashMap<Id, HashSet<Id>>;

fn add_conns_unidirectional(network: &mut Network, from: Id, tos: impl Iterator<Item=Id>) {
    if let Some(net_tos) = network.get_mut(&from) {
        for to in tos {
            net_tos.insert(to);
        }
    } else {
        let mut net_tos = HashSet::new();
        for to in tos {
            net_tos.insert(to);
        }
        network.insert(from, net_tos);
    }
}

fn add_conns<I: Iterator<Item=Id>>(network: &mut Network, from: Id, tos: impl Fn() -> I) {
    add_conns_unidirectional(network, from, tos());
    for to in tos() {
        add_conns_unidirectional(network, to, [from].into_iter());
    }
}

fn parse_network(input: &str) -> Network {
    let mut network = Network::new();
    for line in input.lines() {
        let mut line = line.split('-');
        let a = line.next().unwrap().parse().unwrap();
        let bs: Vec<_> = line.next().unwrap().split(',').map(|b| b.parse().unwrap()).collect();
        assert!(line.next() == None);
        add_conns(&mut network, a, || bs.iter().map(|id| *id));
    }
    network
}

fn part1(network: &Network) -> Id {
    let mut corners = HashSet::new();
    for (from, tos) in network {
        let l = tos.len();
        assert!(l >= 2 && l <= 4);
        if tos.len() == 2 {
            corners.insert(from);
        }
    }
    let corners = corners;
    assert!(corners.len() == 4);

    let mut to_visit: VecDeque<_> = corners.iter().map(|light| *light).collect();
    let mut visit_queued: HashSet<_> = corners.iter().map(|light| *light).collect();
    let mut last_visited = None;
    while let Some(light) = to_visit.pop_front() {
        last_visited = Some(light);
        for to in network.get(light).unwrap() {
            if visit_queued.insert(to) {
                to_visit.push_back(to);
            }
        }
    }
    *last_visited.unwrap()
}

fn distance_to_edge(network: &Network, edge: &HashSet<Id>, light: Id) -> i64 {
    let mut to_visit: VecDeque<_> = [(light, 0)].into_iter().collect();
    let mut visit_queued: HashSet<_> = [light].into_iter().collect();
    while let Some((light, hops)) = to_visit.pop_front() {
        if edge.contains(&light) {
            return hops;
        }
        for to in network.get(&light).unwrap() {
            let to = *to;
            if visit_queued.insert(to) {
                to_visit.push_back((to, hops+1));
            }
        }
    }
    panic!("what");
}

fn part2(network: &Network) -> (i64, i64) {
    let mut first_corner = None;
    for (from, tos) in network {
        if tos.len() == 2 {
            first_corner = Some(from);
            break
        }
    }
    let first_corner = *first_corner.unwrap();

    let mut edges: Vec<HashSet<Id>> = vec![];
    {
        let mut prev = first_corner;
        let mut this = *network.get(&first_corner).unwrap().iter().next().unwrap();
        edges.push([prev, this].into_iter().collect());
        loop {
            let num_edges = edges.len();
            let tos = network.get(&this).unwrap();
            let next = *tos.iter().filter(|to| **to != prev && network.get(&to).unwrap().len() < 4).next().unwrap();
            edges.get_mut(num_edges-1).unwrap().insert(next);
            prev = this;
            this = next;
            if this == first_corner {
                break;
            }
            if network.get(&this).unwrap().len() == 2 {
                edges.push([this].into_iter().collect());
            }
        }
    }
    let edges = edges;
    assert!(edges.len() == 4);

    let edge_pairs = [
        (&edges[0], &edges[1]),
        (&edges[1], &edges[2]),
        (&edges[2], &edges[3]),
        (&edges[3], &edges[0]),
        (&edges[3], &edges[2]),
        (&edges[2], &edges[1]),
        (&edges[1], &edges[0]),
        (&edges[0], &edges[3]),
    ];
    let mut left_edge = None;
    let mut top_edge = None;
    let mut left_edge_x = None;
    let mut top_edge_y = None;
    for (possible_left, possible_top) in edge_pairs {
        let d1l = distance_to_edge(network, possible_left, 1);
        let d2l = distance_to_edge(network, possible_left, 2);
        let d3l = distance_to_edge(network, possible_left, 3);

        let d1t = distance_to_edge(network, possible_top, 1);
        let d2t = distance_to_edge(network, possible_top, 2);
        let d3t = distance_to_edge(network, possible_top, 3);

        let x1 = 47;
        let x2 = 29;
        let x3 = 56;

        let y1 = 30;
        let y2 = 59;
        let y3 = 35;

        let a = d1l - d2l == x1 - x2;
        let b = d1t - d2t == y1 - y2;
        let c = d1l - d3l == x1 - x3;
        let d = d1t - d3t == y1 - y3;

        if a && b && c && d {
            left_edge = Some(possible_left);
            top_edge = Some(possible_top);
            left_edge_x = Some(x1 - d1l);
            top_edge_y = Some(y1 - d1t);
            break;
        }
    }
    let left_edge = left_edge.unwrap();
    let top_edge = top_edge.unwrap();
    let left_edge_x = left_edge_x.unwrap();
    let top_edge_y = top_edge_y.unwrap();
    let target = 2026;
    (left_edge_x + distance_to_edge(network, left_edge, target),
     top_edge_y + distance_to_edge(network, top_edge, target))
}

fn main() {
    let input = fs::read_to_string("dat/d6.txt").unwrap();
    let network = parse_network(&input);
    println!("{}", part1(&network));
    println!("{:?}", part2(&network));
}
