"""
Gent Maksutaj
Day 10 in python
"""

from dataclasses import dataclass, field
import sys
import collections
import math
import heapq

type Coord = tuple[int, int]

DIRS = [(1, 0), (0, 1), (-1, 0), (0, -1)]


@dataclass
class Region:
    tally: int = 0
    sources: list[Coord] = field(default_factory=list)
    targets: set[Coord] = field(default_factory=set)
    seen: set[Coord] = field(default_factory=set)
    obstacles: set[Coord] = field(default_factory=set)

    def clear(self):
        self.seen.clear()
        self.tally = 0


# API for part 1
def region_init(region_text: str) -> Region:
    region = Region()
    for r, line in enumerate(region_text.split()):
        for c, char in enumerate(line):
            if char == "#":
                region.obstacles.add((r, c))
            elif char == "@":
                region.sources.append((r, c))
            elif char == "S":
                region.targets.add((r, c))
    return region


def generate_regions() -> list[Region]:
    return [region_init(reg) for reg in sys.stdin.read().strip().split("\n\n")]


def bfs(row: int, col: int, region: Region):
    q = collections.deque([(row, col, 0)])
    while q:
        curr_r, curr_c, dist = q.popleft()
        region.seen.add((curr_r, curr_c))
        if (curr_r, curr_c) in region.targets:
            region.tally += dist
            return
        for dr, dc in DIRS:
            new_r, new_c = curr_r + dr, curr_c + dc
            if (new_r, new_c) in region.obstacles or (new_r, new_c) in region.seen:
                continue
            q.append((new_r, new_c, dist + 1))


regions: list[Region] = generate_regions()

"""
# API for part 2
Idea for part 2 is being able to prune the search space based on how close we are
to the target for each of the collection of points. Can use astar with simple
heuristic function, where we use a min-heap to pop the points based on
the max distance of any given point
"""


def astar(region: Region):
    dist = {}

    for r, c in region.targets:
        q = collections.deque([(r, c, 0)])
        while q:
            curr_r, curr_c, d = q.popleft()
            region.seen.add((curr_r, curr_c))
            dist[(curr_r, curr_c)] = d
            for dr, dc in DIRS:
                new_r, new_c = curr_r + dr, curr_c + dc
                if (new_r, new_c) in region.seen or (new_r, new_c) in region.obstacles:
                    continue
                q.append((new_r, new_c, d + 1))

    def h(pts: list[Coord]):
        return max(dist[(r, c)] for r, c in pts)

    pq = [(h(region.sources), region.sources, 0)]
    seen = set()
    while pq:
        _, pts, d = heapq.heappop(pq)
        pts = tuple(pts)
        if pts in seen:
            continue
        if all(p in region.targets for p in pts):
            region.tally += d
            return
        seen.add(pts)
        for dr, dc in DIRS:
            npts = []
            for r, c in pts:
                new_r, new_c = r + dr, c + dc
                if (new_r, new_c) in region.obstacles:
                    npts.append((r, c))
                else:
                    npts.append((new_r, new_c))
            npts = tuple(npts)
            if npts in seen:
                continue
            heapq.heappush(pq, (d + 1 + h(npts), npts, d + 1))
    raise Exception("Should not reach this")  # guard for type-checker


def main():
    print(f"Solution to part 1 is: {solve1()}")
    for region in regions:
        region.clear()
    print(f"Solution to part 2 is: {solve2()}")


def solve1():
    for region in regions:
        for start_r, start_c in region.sources:
            bfs(start_r, start_c, region)
    return math.prod(region.tally for region in regions)


def solve2():
    for i, region in enumerate(regions):
        astar(region)
    return math.prod(region.tally for region in regions)


if __name__ == "__main__":
    main()
