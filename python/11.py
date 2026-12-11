"""
Gent Maksutaj
Day 11 in python
"""

import math
import sys


def main():
    instr = []
    with sys.stdin as f:
        for line in f:
            instr.append(line)
    print(f"Solution to part 1 is: {solve1(instr)}")
    print(f"Solution to part 2 is: {solve2(instr)}")


def solve1(instr: list[str]) -> int:
    start = 2026
    for line in instr:
        chunks = line.split()
        # print(f"start: {start}, chunks: {chunks}")
        print(chunks)
        # no conditional branch
        if len(chunks) == 5:
            if chunks[3] == "+":
                start += int(chunks[4])
            else:
                start = int(chunks[2]) - start
        # conditional branch
        else:
            l_op, r_op = start, int(chunks[8])
            if chunks[7] == "<" and l_op < r_op:
                if chunks[3] == "+":
                    start += int(chunks[4])
                else:
                    start = int(chunks[2]) - start
            elif chunks[7] == ">" and l_op > r_op:
                if chunks[3] == "+":
                    start += int(chunks[4])
                    continue
                start = int(chunks[2]) - start
    return start


def solve2(instr: list[str]) -> int:
    return 0


if __name__ == "__main__":
    main()
