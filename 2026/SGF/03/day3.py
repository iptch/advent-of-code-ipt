from pathlib import Path

def load_lines(path: Path) -> list[str]:
    with path.open("r", encoding="utf-8") as file:
        return [line.rstrip("\r\n") for line in file]


def part1():
    forest = load_lines(Path("example1.txt"))
    counter = 0
    for line_idx, line in enumerate(forest):
        for char_idx, char in enumerate(line):
            if char == '.':
                continue
            n = min((len(line) - char_idx), (len(forest) - line_idx))
            for i in range(1, n):
                if forest[line_idx + i][char_idx] == '#' and forest[line_idx][char_idx + i] == '#' and \
                        forest[line_idx + i][char_idx + i] == '#':
                    counter += 1
    return counter


def part2():
    forest = load_lines(Path("example1.txt"))
    counter = 0
    for line_idx, line in enumerate(forest):
        for char_idx, char in enumerate(line):
            n = min((len(line) - char_idx), (len(forest) - line_idx))
            for size in range(1, n):
                for rotation in range(0, size):
                    if (forest[line_idx + rotation][char_idx] == "#" and forest[line_idx + size][char_idx + rotation] == '#'
                            and forest[line_idx][char_idx + size - rotation] == '#' and forest[line_idx + size - rotation][char_idx + size] == '#'):
                        counter += 1
    return counter


if __name__ == '__main__':
    print(part1())
    print(part2())
