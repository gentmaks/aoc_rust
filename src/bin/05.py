"""
Gent Maksutaj
Day 5 in python
"""

import sys


# [/3] [1->9] [oct] [*5] [2] [0->9] [3] [bksp] [*9]
ops = [i for i in range(9)]


def div_by_3(curr):
    return curr // 3


def swap_1_9(curr):
    return int(str(curr).replace("1", "9"))


def octal(curr):
    return int(oct(curr)[2:])


def mult_by_5(curr):
    return curr * 5


def append_2(curr):
    return curr * 10 + 2


def swap_0_9(curr):
    return int(str(curr).replace("0", "9"))


def append_3(curr):
    return curr * 10 + 3


def backspace(curr):
    return curr // 10


def mult_by_9(curr):
    return curr * 9


ops = list(range(9))

fn_mapper = {
    0: div_by_3,
    1: swap_1_9,
    2: octal,
    3: mult_by_5,
    4: append_2,
    5: swap_0_9,
    6: append_3,
    7: backspace,
    8: mult_by_9,
}


def main():
    permutations = generate_permutations()
    seen = set()
    for perm in permutations:
        hit = 0
        for op in perm:
            hit = apply_op(op, hit)
        seen.add(hit)
    print(sum(seen))


def generate_permutations():
    res = []
    curr = []

    def dfs():
        res.append(curr[:])
        if len(curr) == 3:
            return

        for op in ops:
            curr.append(op)
            dfs()
            curr.pop()

    dfs()
    return res


def apply_op(op: int, curr: int) -> int:
    return fn_mapper[op](curr)


if __name__ == "__main__":
    main()
