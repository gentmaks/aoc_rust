"""
Gent Makstuaj
Day 4 in python
"""

import sys


def main():
    barcodes = []
    with sys.stdin as f:
        for line in f:
            pattern = [ch for ch in line.strip()]
            barcodes.append(pattern)
    print(f"Solution to part 1 is: {solve1(barcodes)}")
    print(f"Solution to part 2 is: {solve2(barcodes)}")


def solve1(barcodes: list[list[str]]) -> int:
    count = 0
    for barcode in barcodes:
        for i in range(len(barcode)):
            prefix = barcode[: i + 1]
            suffix = barcode[i + 1 :]
            for k, sym in enumerate(suffix):
                p_code = prefix[k % len(prefix)]
                s_code = sym
                if s_code == "?":
                    continue
                if p_code == "?":
                    prefix[k % len(prefix)] = s_code
                    continue
                if p_code == s_code:
                    continue
                break
            else:
                count += len(prefix)
                break
    return count


def solve2(barcodes: list[list[str]]) -> int:
    merged = []
    for barcode in barcodes:
        merged.extend(barcode)
    return solve1([merged])


if __name__ == "__main__":
    main()
