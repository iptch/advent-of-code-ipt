SAMPLE_DATA_A = [
    ".##..",
    ".##.#",
    ".....",
    "#.##.",
    "..##."
]

SAMPLE_DATA_B = [
    "#######",
    "#######",
    "#######",
    "#######",
    "#######",
    "#######",
    "#######"
]

SAMPLE_RESULT_A = 2
SAMPLE_RESULT_B = 196

def a(lines):
    squares = 0
    for r, line in enumerate(lines):
        for c, t in enumerate(line):
            if t == '#':
                squares += count_even_squares(r, c, lines)
    return squares


def count_even_squares(r, c, lines):
    squares = 0
    max_square_size = min(len(lines) - r, len(lines[0]) - c)
    for rr, cc in zip(range(r + 1, r + max_square_size), range(c + 1, c + max_square_size)):
        if all(t == '#' for t in [lines[r][cc], lines[rr][c], lines[rr][cc]]):
            squares += 1
    return squares


def b(lines):
    squares = 0
    for r, line in enumerate(lines):
        for c, t in enumerate(line):
            if t == '#':
                squares += count_all_squares(r, c, lines)
    return squares


def count_all_squares(r, c, lines):
    squares = 0
    max_square_size = len(lines)
    for ri in range(max_square_size):
        for ci in range(max_square_size):
            if ci == 0:
                continue
            rr, cc = r + ri, c + ci
            try:
                if rr < 0 or cc < 0 or lines[rr][cc] != '#':
                    continue
                rr, cc = rr + ci, cc - ri
                if rr < 0 or cc < 0 or lines[rr][cc] != '#':
                    continue
                rr, cc = rr - ri, cc - ci
                if rr >= 0 and cc >= 0 and lines[rr][cc] == '#':
                    squares += 1
            except IndexError:
                continue
    return squares