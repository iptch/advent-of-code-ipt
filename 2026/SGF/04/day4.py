from pathlib import Path

def getShortestSequence(input):
    for size in range(1, len(input) + 1):
        sequence = list('?' * size)
        sequencePointer = 0
        failed = False
        for char in input.strip():
            if char != '?' and sequence[sequencePointer] == '?':
                sequence[sequencePointer] = char
            elif char != '?' and sequence[sequencePointer] != char:
                failed = True
                break
            sequencePointer = (sequencePointer + 1) % size
        if failed == False:
            return size
    return 1000




def part1():
    counter = 0
    with open("example1.txt", "r", encoding="utf-8") as file:
        for line in file:
            counter += getShortestSequence(line)
    return counter


def part2():
    text = Path("example1.txt").read_text(encoding="utf-8")
    single_line = "".join(text.splitlines())
    return getShortestSequence(single_line)


if __name__ == '__main__':
    print(part1())
    print(part2())
