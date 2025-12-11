use std::fs;
use std::time::Instant;

type Point = (i64, i64);
type Edge = (Point, Point);

fn read_tiles(input: &str) -> Vec<Point> {
    input
        .lines()
        .map(|line| {
            let mut parts = line.split(',');
            (
                parts.next().unwrap().parse().unwrap(),
                parts.next().unwrap().parse().unwrap(),
            )
        })
        .collect()
}

fn calc_area(a: &Point, b: &Point) -> i64 {
    let width = (a.0 - b.0).abs() + 1;
    let length = (a.1 - b.1).abs() + 1;
    width * length
}

fn find_the_largest_area(input: &str) -> i64 {
    let red_tiles = read_tiles(input);

    let n = red_tiles.len();
    let mut largest_area: i64 = 0;

    for i in 0..n {
        for j in (i + 1)..n {
            let area = calc_area(&red_tiles[i], &red_tiles[j]);
            if area > largest_area {
                largest_area = area;
            }
        }
    }
    largest_area
}

fn make_edges(tiles: &[Point]) -> Vec<Edge> {
    let mut edges = vec![];
    let n = tiles.len();
    for i in 1..n {
        edges.push((tiles[i - 1], tiles[i]));
    }
    edges.push((tiles[n - 1], tiles[0]));
    edges
}

fn is_point_on_edge(p: &Point, e: &Edge) -> bool {
    let a = e.0;
    let b = e.1;
    let cross = (b.0 - a.0) * (p.1 - a.1) - (b.1 - a.1) * (p.0 - a.0);
    if cross != 0 {
        return false;
    }
    (p.0 >= a.0.min(b.0) && p.0 <= a.0.max(b.0)) && (p.1 >= a.1.min(b.1) && p.1 <= a.1.max(b.1))
}

fn is_point_in_polygon(point: &Point, edges: &[Edge]) -> bool {
    let mut inside = false;
    for edge in edges {
        if is_point_on_edge(point, edge) {
            return true;
        }
        if (edge.0.1 > point.1) == (edge.1.1 > point.1) || edge.0 == edge.1 {
            continue;
        }
        if point.0 < (edge.1.0 - edge.0.0) * (point.1 - edge.0.1) / (edge.1.1 - edge.0.1) + edge.0.0
        {
            inside = !inside;
        }
    }
    inside
}

fn get_orientation(ax: i64, ay: i64, bx: i64, by: i64, cx: i64, cy: i64) -> i64 {
    let v = (bx - ax) * (cy - ay) - (by - ay) * (cx - ax);
    v.signum()
}

fn do_edges_intersect(edge_a: &Edge, edge_b: &Edge) -> bool {
    let a1 = edge_a.0;
    let a2 = edge_a.1;
    let b1 = edge_b.0;
    let b2 = edge_b.1;

    let o1 = get_orientation(a1.0, a1.1, a2.0, a2.1, b1.0, b1.1);
    let o2 = get_orientation(a1.0, a1.1, a2.0, a2.1, b2.0, b2.1);
    let o3 = get_orientation(b1.0, b1.1, b2.0, b2.1, a1.0, a1.1);
    let o4 = get_orientation(b1.0, b1.1, b2.0, b2.1, a2.0, a2.1);

    o1 * o2 < 0 && o3 * o4 < 0
}

fn fits_in_polygon(edges: &[Edge], corner_a: &Point, corner_b: &Point) -> bool {
    let corners = [
        *corner_a,
        (corner_a.0, corner_b.1),
        *corner_b,
        (corner_b.0, corner_a.1),
    ];
    if !corners
        .iter()
        .all(|&point| is_point_in_polygon(&point, edges))
    {
        return false;
    }

    let rect_edges = make_edges(&corners);
    edges.iter().all(|&edge_a| {
        rect_edges
            .iter()
            .all(|&edge_b| !do_edges_intersect(&edge_a, &edge_b))
    })
}

fn find_the_largest_area_in_constraints(input: &str) -> i64 {
    let red_tiles = read_tiles(input);
    let edges = make_edges(&red_tiles);
    let n = red_tiles.len();

    let mut candidates: Vec<_> = (0..n)
        .flat_map(|i| (i + 1..n).map(move |j| (i, j)))
        .collect();
    candidates.sort_by_key(|(i, j)| std::cmp::Reverse(calc_area(&red_tiles[*i], &red_tiles[*j])));

    for (i, j) in candidates {
        if fits_in_polygon(&edges, &red_tiles[i], &red_tiles[j]) {
            return calc_area(&red_tiles[i], &red_tiles[j]);
        }
    }
    0
}

fn part_1(input: &str) {
    let start = Instant::now();
    let result = find_the_largest_area(input);
    let duration = start.elapsed();
    println!("Part 1 took: {:?}\n", duration);

    println!("Result Part 1: {result}\n");
}

fn part_2(input: &str) {
    let start = Instant::now();
    let result = find_the_largest_area_in_constraints(input);
    let duration = start.elapsed();
    println!("Part 2 took: {:?}\n", duration);
    println!("Result Part 2: {result}\n");
}

fn main() {
    let input = fs::read_to_string("inputs/day_9/input.txt").unwrap();

    part_1(&input);

    part_2(&input);
}
