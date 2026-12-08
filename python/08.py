"""
Gent Maksutaj
Day 8 in python
"""

import math
import sys


def main():
    reqs = []
    with sys.stdin as f:
        for line in f:
            reqs.append(line)
    print(f"Solution to part 1 is: {solve1(reqs)}")
    print(f"Solution to part 2 is: {solve2(reqs)}")


def solve1(reqs: list[str]) -> str:
    # turn into array to make this cheaper computationally since strings immutable
    seed = [ch for ch in reqs[0].split()[-1]]
    print("######################")
    print(f"seed: {seed}")
    print("######################")
    start = int(reqs[1].split()[-1])
    length = int(reqs[2].split()[-1])
    _it = 1
    while len(seed) < start + length:
        extra = seed[_it - 1 : 2 * _it - 1][::-1]
        seed.extend([ch for ch in extra])
        print(f"it: {_it}, extra: {extra}, new: {seed}")
        _it += 1
    return "".join(seed[start - 1 : start + length - 1])


def letter_at(seed: str, position: int) -> str:
    while position >= len(seed):
        distance_past_seed = position - len(seed)
        completed_steps = (math.isqrt(8 * distance_past_seed + 1) - 1) // 2
        completed_length = completed_steps * (completed_steps + 1) // 2
        offset = distance_past_seed - completed_length

        position = 2 * completed_steps - offset

    return seed[position]


def solve2(reqs: list[str]) -> str:
    seed = reqs[0].split()[-1]
    start = int(reqs[1].split()[-1])
    length = int(reqs[2].split()[-1])

    start += 100_000_000_000_000
    return "".join(
        letter_at(seed, position) for position in range(start - 1, start - 1 + length)
    )


if __name__ == "__main__":
    main()
