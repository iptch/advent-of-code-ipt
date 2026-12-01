# aoc_template.py

import pathlib
import sys

def parse(puzzle_input):
    """Parse input."""

    return puzzle_input.splitlines()

def part1(data):
    """Solve part 1."""
    num = {}

    for i in data:
        num[i] = data.count(i)

    counts = dict(sorted(num.items(), key=lambda item: item[1]))
    top3 = list(counts.keys())[-3:]

    result = 1
    for j in top3:
        result *= int(j)

    return result

def part2(data):
    """Solve part 2."""
    num = {}

    for i in data:
        num[i] = data.count(i)

    counts = dict(sorted(num.items(), key=lambda item: item[1]))
    top3 = list(counts.keys())[:3]

    result = 1
    for j in top3:
        result *= int(j)

    return result

def solve(puzzle_input):
    """Solve the puzzle for the given input."""
    data = parse(puzzle_input)
    solution1 = part1(data)
    solution2 = part2(data)

    return solution1, solution2

if __name__ == "__main__":
    for path in sys.argv[1:]:
        print(f"{path}:")
        puzzle_input = pathlib.Path(path).read_text().strip()
        solutions = solve(puzzle_input)
        print("\n".join(str(solution) for solution in solutions))