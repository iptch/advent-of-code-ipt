COLOR_MAPPING = {'r': 0, 'o': 1, 'y': 2, 'g': 3, 'b': 4, 'v': 5}

def countGap(pointer, char):
    return (COLOR_MAPPING[char] - COLOR_MAPPING[pointer] - 1) % 6 + 1

def part1():
    counter = 0
    pointer = 'r'
    with open("example1.txt", "r", encoding="utf-8") as file:
        for line in file:
            for char in line:
                counter += countGap(pointer, char)
                pointer = char
    return counter

def part2():
    countNumbers = {'r': 0, 'v': 0, 'b': 0, 'g': 0, 'y': 0, 'o': 0}
    with open("example1.txt", "r", encoding="utf-8") as file:
        for line in file:
            for char in line:
                countNumbers[char] += 1
    counter = 0
    pointer = 'r'
    for char, count in countNumbers.items():
        if count > 0:
            counter += countGap(pointer, char) + (count - 1) * 6
            pointer = char
    return counter

if __name__ == '__main__':
    print(part1())
    print(part2())

