import sys

def highestNumber(counts):
    top3Numbers = [(-1, -1),(-1, -1),(-1, -1)]
    for number, count in counts.items():
        currentNumber = number
        currentCount = count
        for i, (topNumber, topCount) in list(enumerate(top3Numbers)):
            if currentCount > topCount:
                top3Numbers[i] = (currentNumber, currentCount)
                currentNumber = topNumber
                currentCount = topCount
    return top3Numbers

def smallestNumber(counts):
    top3Numbers = [(-1, sys.maxsize),(-1, sys.maxsize),(-1, sys.maxsize)]
    for number, count in counts.items():
        currentNumber = number
        currentCount = count
        for i, (topNumber, topCount) in list(enumerate(top3Numbers)):
            if currentCount < topCount:
                top3Numbers[i] = (currentNumber, currentCount)
                currentNumber = topNumber
                currentCount = topCount
    return top3Numbers

def part1():
    counts = {}
    with open("example1.txt", "r", encoding="utf-8") as file:
        for line in file:
            number = int(line.strip())
            counts[number] = counts.get(number, 0) + 1


    top3Numbers = smallestNumber(counts)
    return top3Numbers[0][0] * top3Numbers[1][0] * top3Numbers[2][0]

def part2():
    counts = {}
    with open("example1.txt", "r", encoding="utf-8") as file:
        for line in file:
            number = int(line.strip())
            counts[number] = counts.get(number, 0) + 1


    top3Numbers = highestNumber(counts)
    return top3Numbers[0][0] * top3Numbers[1][0] * top3Numbers[2][0]

if __name__ == '__main__':
    print(part1())
    print(part2())