"""
Gent Maksutaj
Day 9 in python
"""

import sys

grid = []

COST = {
    "|": 2,
    "-": 3,
    "F": 5,
    "7": 7,
    "L": 11,
    "J": 13,
}

# for our bitmask msb -> left-constrained, lsb -> right-constrained (flipped)
DIRS = [(1, 0), (0, 1), (-1, 0), (0, -1)]


def main():
    populate_board()
    print(f"Solution to part 1 is: {solve1()}")
    # print(f"Solution to part 2 is: {solve2()}")


# General API
def populate_board():
    with sys.stdin as f:
        for line in f:
            grid.append([ch for ch in line if ch != "\n"])


def solve1() -> int:
    """
    Step 1: Keep looping over grid until no more deductions can be made
        On each loop iteration check 2 sided limitations for each cell
            F is constrained from the top and left hand side and itself contraints the right hand side and the bottom for other cells

    Step 2: Loop over the grid one final time and tally up the costs of each non-empty, non-obstacle cell
    """
    while True:
        deductions = 0
        for r in range(len(grid)):
            for c in range(len(grid[0])):
                if grid[r][c] == ".":
                    grid[r][c], ok = get_shape(grid, r, c)
                    if ok:
                        deductions += 1
        if not deductions:
            break
    tally = 0
    for r in range(len(grid)):
        for c in range(len(grid[0])):
            trace = grid[r][c]
            if trace not in COST:
                continue
            delta = COST[grid[r][c]] * (1 + r + (c * 1000))
            tally += delta
    for row in grid:
        print("".join(row))
    return tally


# API for part 1
def get_shape(grid: list[list[str]], row: int, col: int) -> tuple[str, bool]:
    blocked_mask = 0
    connected_mask = 0
    for i, (dx, dy) in enumerate(DIRS):
        new_row, new_col = row + dx, col + dy
        if out_of_bounds(grid, new_row, new_col):
            blocked_mask |= 1 << i
            continue
        land = grid[new_row][new_col]
        match i:
            case 0:
                blocked_mask |= (land in ["-", "F", "7", "#"]) << i
                connected_mask |= (land in ["|", "L", "J"]) << i
            case 1:
                blocked_mask |= (land in ["|", "F", "#", "L"]) << i
                connected_mask |= (land in ["-", "7", "J"]) << i
            case 2:
                blocked_mask |= (land in ["-", "J", "L", "#"]) << i
                connected_mask |= (land in ["|", "F", "7"]) << i
            case 3:
                blocked_mask |= (land in ["|", "J", "#", "7"]) << i
                connected_mask |= (land in ["-", "F", "L"]) << i

    if connected_mask.bit_count() == 2:
        match connected_mask:
            case 0b0011:
                return "F", True
            case 0b0101:
                return "|", True
            case 0b0110:
                return "L", True
            case 0b1001:
                return "7", True
            case 0b1010:
                return "-", True
            case 0b1100:
                return "J", True

    if blocked_mask.bit_count() == 2:
        match blocked_mask:
            case 0b0011:  # down + right
                return "J", True
            case 0b0101:  # down + up
                return "-", True
            case 0b0110:  # right + up
                return "7", True
            case 0b1001:  # down + left
                return "L", True
            case 0b1010:  # right + left
                return "|", True
            case 0b1100:  # up + left
                return "F", True
    return ".", False


def out_of_bounds(grid: list[list[str]], row: int, col: int) -> bool:
    return row < 0 or row >= len(grid) or col < 0 or col >= len(grid[0])


def solve2() -> int:
    return 0

    """
    
    start:
    
    F-7#F7
    L.....
    F..JF.
    L..7..
    F.....
    L-J#LJ
    
    finish:

    F-7#F7
    L.....
    F..JF.
    L..7..
    F.....
    L-J#LJ

    """


if __name__ == "__main__":
    main()
