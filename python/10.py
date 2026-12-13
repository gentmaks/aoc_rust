"""
Gent Maksutaj
Day 10 in python
"""

from dataclasses import dataclass, field
import sys
import collections
import math

type Coord = tuple[int, int]

DIRS = [(1, 0), (0, 1), (-1, 0), (0, -1)]


@dataclass
class Region:
    tally: int = 0
    sources: list[Coord] = field(default_factory=list)
    targets: set[Coord] = field(default_factory=set)
    seen: set[Coord] = field(default_factory=set)
    obstacles: set[Coord] = field(default_factory=set)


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


regions: list[Region] = [
    region_init(reg) for reg in sys.stdin.read().strip().split("\n\n")
]


def main():
    print(len(regions))
    print(f"Solution to part 1 is: {solve1()}")
    print(f"Solution to part 2 is: {solve2()}")


def solve1():
    for region in regions:
        for start_r, start_c in region.sources:
            bfs(start_r, start_c, region)
    return math.prod(region.tally for region in regions)


def solve2():
    return 0


if __name__ == "__main__":
    main()
