# WGA – Advent of Code

Python solutions to [Advent of Code](https://adventofcode.com/), one folder per day (`01`–`12`). `templates/` holds a clean copy to start a new day from.

## Each day's folder

| File | What it is |
|---|---|
| `aoc_template.py` | The solution: fill in `parse`, `part1`, `part2` |
| `test_aoc_template.py` | pytest tests against the examples |
| `example1.txt` … `example3.txt` | Paste the puzzle's example inputs here |
| `input.txt` | Your personal puzzle input (download it from the site) |

## Run the tests

From inside the day's folder:

```sh
pytest            # run all tests
pytest -v         # show each test by name
pytest -k part1   # only the part 1 tests
```

The tests are marked `@pytest.mark.skip` to start with. To turn one on, delete its `skip` line and replace `...` with the expected answer from the puzzle text.

## Run the script

```sh
python3 aoc_template.py input.txt                  # your real input
python3 aoc_template.py example1.txt input.txt     # several files at once
```

It prints the file name, then the answer to part 1, then the answer to part 2.

## Start a new day

```sh
cp -R templates 13
```

## Setup (if a new machine)

```sh
brew install python pytest
```
