"""
Day 7: Solving part 2 using Z3 SMT solver inspired from /r/aoc day 7 megathread

Requires:
    set up venv
    pip install z3-solver
"""

import sys
from z3 import Or, RatNumRef, Real, Solver, sat, unsat


def solve_part2(lines: list[str]) -> tuple[int, int]:
    solver = Solver()
    xs = {}
    ys = {}

    def coord(name: str):
        if name not in xs:
            xs[name] = Real(f"{name}_x")
            ys[name] = Real(f"{name}_y")
        return xs[name], ys[name]

    for line in lines:
        chunks = line.split()
        name = chunks[0]
        x, y = coord(name)

        if chunks[2] == "at":
            fixed_x, fixed_y = map(int, chunks[3].split(","))
            solver.add(x == fixed_x, y == fixed_y)

        elif chunks[2] == "between":
            left_x, left_y = coord(chunks[3])
            right_x, right_y = coord(chunks[5])

            # 2 * midpoint = left + right avoids division while allowing halves.
            solver.add(2 * x == left_x + right_x)
            solver.add(2 * y == left_y + right_y)

        else:
            dx, dy = map(int, chunks[2].split(","))
            from_x, from_y = coord(chunks[4])

            solver.add(x == from_x + dx)
            solver.add(y == from_y + dy)

    if solver.check() != sat:
        raise ValueError("the statements have no consistent solution")

    model = solver.model()
    target_x = model.eval(xs["X"])
    target_y = model.eval(ys["X"])

    # had to add this for formatter to not complain
    if not isinstance(target_x, RatNumRef) or not isinstance(target_y, RatNumRef):
        raise ValueError("Z3 did not assign rational coordinates to X")

    solver.push()
    solver.add(Or(xs["X"] != target_x, ys["X"] != target_y))
    if solver.check() != unsat:
        raise ValueError("X is not uniquely determined")
    solver.pop()

    if target_x.denominator_as_long() != 1 or target_y.denominator_as_long() != 1:
        raise ValueError(f"X has a non-integer coordinate: ({target_x}, {target_y})")

    return target_x.numerator_as_long(), target_y.numerator_as_long()


def main():
    lines = [line.strip() for line in sys.stdin if line.strip()]
    x, y = solve_part2(lines)
    print(f"Part 2: ({x}, {y})")


if __name__ == "__main__":
    main()
