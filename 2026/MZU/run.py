from timeit import default_timer as timer
from aocd import get_data

DAY = 3
PART = 'b'

def main():
    print(f'Advent of Code 2026 --- Day {DAY} --- Part {PART}')
    data = get_data(day=DAY, year=2026).splitlines()
    puzzle_module = __import__(f'puzzle_{DAY}')
    puzzle_function = getattr(puzzle_module, PART)
    print(f'RESULT: {str(puzzle_function(data))}')

if __name__ == '__main__':
    start = timer()
    main()
    print(f"Completed in {timer() - start} sec")