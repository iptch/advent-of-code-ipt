# aoc_template.py

import pathlib
import sys

val = {"r": 0, "o": 1, "y": 2, "g": 3, "b": 4, "v": 5}

def dist(n):
    return ((n - 1) % 6) + 1

def travel(program):
    sum = dist(val[program[0]] - val["r"])

    for i in range(1, len(program)):
        sum += dist(val[program[i]] - val[program[i-1]])

    return sum

def parse(puzzle_input):
    """Parse input."""

    return puzzle_input

def part1(data):
    """Solve part 1."""

    return travel(data)

def part2(data):
    """Solve part 2."""

    sortkeys = {"r": 6, "o": 1, "y": 2, "g": 3, "b": 4, "v": 5}
    program = sorted(data, key=sortkeys.get, reverse=True)

    return travel(program)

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