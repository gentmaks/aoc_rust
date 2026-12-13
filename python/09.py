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


class UnionFind:
    def __init__(self, count: int):
        self.parent = list(range(count))
        self.size = [1] * count

    def find(self, item: int) -> int:
        if self.parent[item] != item:
            self.parent[item] = self.find(self.parent[item])
        return self.parent[item]

    def connected(self, first: int, second: int) -> bool:
        return self.find(first) == self.find(second)

    def component_size(self, item: int) -> int:
        return self.size[self.find(item)]

    def union(self, first: int, second: int) -> bool:
        first, second = self.find(first), self.find(second)
        if first == second:
            return False
        if self.size[first] < self.size[second]:
            first, second = second, first
        self.parent[second] = first
        self.size[first] += self.size[second]
        return True


def main():
    populate_board()
    print(f"Solution to part 1 is: {solve1()}")
    print(f"Solution to part 2 is: {solve2()}")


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
    """Fully repair the board as one closed loop.

    A trace tile is represented by its selected edges to adjacent tiles.  Every
    non-obstruction tile must have exactly two selected edges.  That alone
    permits several disjoint loops, so the additional Part 2 rule is that an
    edge may not close a loop until its component contains every trace tile.
    """
    rows, cols = len(grid), len(grid[0])
    vertex_count = rows * cols

    # Direction indexes use DIRS: down, right, up, left.
    trace_directions = {
        "|": {0, 2},
        "-": {1, 3},
        "F": {0, 1},
        "7": {0, 3},
        "L": {1, 2},
        "J": {2, 3},
    }
    shape_for_directions = {
        frozenset({0, 1}): "F",
        frozenset({0, 2}): "|",
        frozenset({0, 3}): "7",
        frozenset({1, 2}): "L",
        frozenset({1, 3}): "-",
        frozenset({2, 3}): "J",
    }

    def position(row: int, col: int) -> int:
        return row * cols + col

    def make_edge(first: int, second: int) -> tuple[int, int]:
        """Give an undirected edge one canonical dictionary key."""
        return (first, second) if first < second else (second, first)

    vertices = [
        position(row, col)
        for row in range(rows)
        for col in range(cols)
        if grid[row][col] != "#"
    ]

    # Each possible edge is selected (1), forbidden (-1), or undecided (0).
    edge_state: dict[tuple[int, int], int] = {}
    incident_edges: list[list[tuple[int, int]]] = [[] for _ in range(vertex_count)]

    # Only examine down and right so each undirected grid edge is created once.
    for row in range(rows):
        for col in range(cols):
            if grid[row][col] == "#":
                continue

            for row_delta, col_delta in DIRS[:2]:
                next_row, next_col = row + row_delta, col + col_delta
                if (
                    0 <= next_row < rows
                    and 0 <= next_col < cols
                    and grid[next_row][next_col] != "#"
                ):
                    current = position(row, col)
                    neighbor = position(next_row, next_col)
                    current_edge = make_edge(current, neighbor)
                    edge_state[current_edge] = 0
                    incident_edges[current].append(current_edge)
                    incident_edges[neighbor].append(current_edge)

    def force_edge(current_edge: tuple[int, int], state: int) -> bool:
        """Set an edge's state, detecting conflicting deductions."""
        old_state = edge_state[current_edge]
        if old_state == state:
            return False
        if old_state != 0:
            raise ValueError("contradictory trace constraints")
        edge_state[current_edge] = state
        return True

    # Known tiles say exactly which of their four possible edges are on/off.
    for row in range(rows):
        for col in range(cols):
            tile = grid[row][col]
            if tile not in trace_directions:
                continue

            current = position(row, col)
            for direction, (row_delta, col_delta) in enumerate(DIRS):
                next_row, next_col = row + row_delta, col + col_delta
                required_state = 1 if direction in trace_directions[tile] else -1

                if (
                    out_of_bounds(grid, next_row, next_col)
                    or grid[next_row][next_col] == "#"
                ):
                    if required_state == 1:
                        raise ValueError("a trace points outside the board or into #")
                    continue

                force_edge(
                    make_edge(current, position(next_row, next_col)), required_state
                )

    while True:
        changed = False

        # Degree rule: every trace cell has exactly two selected incident edges.
        for vertex in vertices:
            selected = sum(edge_state[edge] == 1 for edge in incident_edges[vertex])
            undecided = [
                edge for edge in incident_edges[vertex] if edge_state[edge] == 0
            ]

            if selected > 2 or selected + len(undecided) < 2:
                raise ValueError("this board cannot form a degree-two circuit")

            if selected == 2:
                for current_edge in undecided:
                    changed |= force_edge(current_edge, -1)
            elif selected + len(undecided) == 2:
                for current_edge in undecided:
                    changed |= force_edge(current_edge, 1)

        # Rebuild the selected-edge components after this round of deductions.
        components = UnionFind(vertex_count)
        for (first, second), state in edge_state.items():
            if state == 1:
                components.union(first, second)

        # A selected edge within one partial component makes a premature cycle.
        # It would permanently isolate that loop from all remaining vertices.
        for current_edge, state in edge_state.items():
            if state != 0:
                continue
            first, second = current_edge
            if components.connected(first, second) and components.component_size(
                first
            ) < len(vertices):
                changed |= force_edge(current_edge, -1)

        if not changed:
            break

    if any(state == 0 for state in edge_state.values()):
        raise ValueError("deduction stopped before every trace was determined")

    # Convert every trace cell's two selected directions back into a glyph.
    for row in range(rows):
        for col in range(cols):
            if grid[row][col] == "#":
                continue

            current = position(row, col)
            directions = set()
            for direction, (row_delta, col_delta) in enumerate(DIRS):
                next_row, next_col = row + row_delta, col + col_delta
                if (
                    out_of_bounds(grid, next_row, next_col)
                    or grid[next_row][next_col] == "#"
                ):
                    continue
                current_edge = make_edge(current, position(next_row, next_col))
                if edge_state[current_edge] == 1:
                    directions.add(direction)

            grid[row][col] = shape_for_directions[frozenset(directions)]

    return sum(
        COST[grid[row][col]] * (1 + row + col * 1000)
        for row in range(rows)
        for col in range(cols)
        if grid[row][col] in COST
    )


if __name__ == "__main__":
    main()
