// Day 6 of advent of code in rust

use aoc_rust::read_input;
use std::collections::HashMap;
use std::collections::VecDeque;

#[derive(Clone, Copy)]
struct Coord {
    x: i64,
    y: i64,
}

fn main() {
    let input = read_input(6);
    let part1 = solve_part1(&input);
    let part2 = solve_part2(&input);

    println!("Part 1: {part1}");
    println!("Part 2: ({}, {})", part2.x, part2.y);
}

fn solve_part1(input: &str) -> i64 {
    let mut graph: HashMap<String, Vec<String>> = HashMap::new();
    let mut valence: HashMap<String, i64> = HashMap::new();
    for line in input.lines() {
        let (from, destinations) = line.split_once('-').expect("expected `from-to1,to2,...`");

        for to in destinations.split(',') {
            graph
                .entry(from.to_owned())
                .or_default()
                .push(to.to_owned());

            graph
                .entry(to.to_owned())
                .or_default()
                .push(from.to_owned());

            *valence.entry(from.to_owned()).or_default() += 1;
            *valence.entry(to.to_owned()).or_default() += 1;
        }
    }

    // Can perform topo-sort to peel off the vertices with valence 2 (which would be the corner
    // vertices of our square). This would make it so that we process the square layer by layer
    // starting from the outer one, until we are left with the single last element processed from
    // our deque, which is precisely the center of the square
    let mut queue: VecDeque<String> = valence
        .iter()
        .filter(|&(_, &degree)| degree == 2)
        .map(|(vertex, _)| vertex.clone())
        .collect();
    let mut last_processed = None;

    while let Some(vertex) = queue.pop_front() {
        last_processed = Some(vertex.clone());

        for neighbour in &graph[&vertex] {
            let degree = valence
                .get_mut(neighbour)
                .expect("every graph vertex must have a valence");
            *degree -= 1;

            if *degree == 2 {
                queue.push_back(neighbour.clone());
            }
        }
    }

    last_processed
        .expect("expected a non-empty grid")
        .parse()
        .expect("vertex identifiers must be integers")
}

fn solve_part2(input: &str) -> Coord {
    let mut graph: HashMap<String, Vec<String>> = HashMap::new();
    for line in input.lines() {
        let (from, destinations) = line.split_once('-').expect("expected `from-to1,to2,...`");

        for to in destinations.split(',') {
            graph
                .entry(from.to_owned())
                .or_default()
                .push(to.to_owned());

            graph
                .entry(to.to_owned())
                .or_default()
                .push(from.to_owned());
        }
    }

    /*

    // Initial idea: Performing Bfs from Vertex with id 2026 to get the Manhattan distance to all
    // points in the square. This will give us the shortest distance between this point and points
    // with ids in {1, 2, 3}. Once we get those distances we can bruteforce all points that are
    // reachable from our source points in exactly those distances so:
    // 1 -> d_1 -> {set of points reacheable from 1 with d1}
    // 2 -> d_2 -> -||-
    // 3 -> d_3 -> -||-
    // After marking all of these points, just one singular point will be marked 3 times, and the
    // coordinates of this point will be the exact coordinates of the vertex with id 2016

    let mut distances: HashMap<String, i64> = HashMap::new();
    let mut queue: VecDeque<String> = VecDeque::from(["2026".to_owned()]);
    // Getting the distances from 2016 to all other vertices
    while let Some(vertex) = queue.pop_front() {
        let distance = *distances.get(&vertex).unwrap_or(&0);

        for neighbour in &graph[&vertex] {
            if !distances.contains_key(neighbour) {
                distances.insert(neighbour.clone(), distance + 1);
                queue.push_back(neighbour.clone());
            }
        }
    }
    let first_three_distances = ["1", "2", "3"]
        .iter()
        .map(|&id| {
            *distances
                .get(id)
                .expect("expected vertex with id 1, 2 or 3 to be reachable from 2016")
        })
        .collect::<Vec<_>>();
    let first_three_coords = [
        Coord { x: 47, y: 30 },
        Coord { x: 29, y: 59 },
        Coord { x: 56, y: 35 },
    ];
    let mut hit: HashMap<(i64, i64), i64> = HashMap::new();
    for (i, coord) in first_three_coords.iter().enumerate() {
        let distance = first_three_distances[i];
        for x in (coord.x - distance)..=(coord.x + distance) {
            for y in (coord.y - distance)..=(coord.y + distance) {
                if (x - coord.x).abs() + (y - coord.y).abs() == distance {
                    *hit.entry((x, y)).or_default() += 1;
                }
            }
        }
    }
    println!("{:?}", hit);
    */

    // The four vertices with degree two are the corners of the square. We can pick one corner as
    // the origin (0, 0), and the two corners one side-length away as the x and y directions.
    let corners = graph
        .iter()
        .filter(|(_, neighbours)| neighbours.len() == 2)
        .map(|(vertex, _)| vertex.clone())
        .collect::<Vec<_>>();
    assert_eq!(corners.len(), 4, "expected exactly four grid corners");

    // BFS anon function
    let bfs_distances = |source: &str| {
        let mut distances: HashMap<String, i64> = HashMap::from([(source.to_owned(), 0)]);
        let mut queue: VecDeque<String> = VecDeque::from([source.to_owned()]);

        while let Some(vertex) = queue.pop_front() {
            let distance = distances[&vertex];

            for neighbour in &graph[&vertex] {
                if !distances.contains_key(neighbour) {
                    distances.insert(neighbour.clone(), distance + 1);
                    queue.push_back(neighbour.clone());
                }
            }
        }

        distances
    };

    let origin_corner = corners[0].clone();
    let origin_distances = bfs_distances(&origin_corner);
    let side_length = corners
        .iter()
        .map(|corner| origin_distances[corner])
        .max()
        .expect("expected at least one corner")
        / 2;
    let adjacent_corners = corners
        .iter()
        .filter(|corner| origin_distances[*corner] == side_length)
        .collect::<Vec<_>>();
    assert_eq!(adjacent_corners.len(), 2, "expected two adjacent corners");

    let x_distances = bfs_distances(adjacent_corners[0]);
    let y_distances = bfs_distances(adjacent_corners[1]);

    // If the selected corners are (0, 0), (side_length, 0), and (0, side_length), then:
    //
    //   distance_from_origin = x + y
    //   distance_from_x_corner = side_length - x + y
    //   distance_from_y_corner = x + side_length - y
    //
    // Solving those equations gives this vertex's local grid coordinate.

    let local_coord = |vertex: &str| Coord {
        x: (origin_distances[vertex] - x_distances[vertex] + side_length) / 2,
        y: (origin_distances[vertex] - y_distances[vertex] + side_length) / 2,
    };

    let first_three_local_coords = [local_coord("1"), local_coord("2"), local_coord("3")];
    let first_three_coords = [
        Coord { x: 47, y: 30 },
        Coord { x: 29, y: 59 },
        Coord { x: 56, y: 35 },
    ];

    // The local grid may be flipped and/or have its axes swapped. We can try all eight square
    // symmetries, compute the translation from light 1, and retain the one matching lights 2/3.
    // Thinking of this problem in terms of the dihedral group D4, helped me see the 8 symmetries
    // of the square and how to implmenet them in code.

    for swap_axes in [false, true] {
        for flip_x in [-1, 1] {
            for flip_y in [-1, 1] {
                let orient = |coord: Coord| {
                    if swap_axes {
                        Coord {
                            x: flip_x * coord.y,
                            y: flip_y * coord.x,
                        }
                    } else {
                        Coord {
                            x: flip_x * coord.x,
                            y: flip_y * coord.y,
                        }
                    }
                };

                let oriented_first = orient(first_three_local_coords[0]);
                let translation = Coord {
                    x: first_three_coords[0].x - oriented_first.x,
                    y: first_three_coords[0].y - oriented_first.y,
                };
                let matches_all_anchors = first_three_local_coords
                    .iter()
                    .zip(first_three_coords.iter())
                    .all(|(&local, &expected)| {
                        let oriented = orient(local);
                        oriented.x + translation.x == expected.x
                            && oriented.y + translation.y == expected.y
                    });

                if matches_all_anchors {
                    let target = orient(local_coord("2026"));
                    return Coord {
                        x: target.x + translation.x,
                        y: target.y + translation.y,
                    };
                }
            }
        }
    }

    panic!("no flip/rotation matched the coordinates of lights 1, 2, and 3");
}
