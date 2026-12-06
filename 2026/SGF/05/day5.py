import math

def mul(a, b):
    return a * b

def div(a, b):
    return math.floor(a / b)

def oct(a):
    return int(format(a, "o"))

def bksp(a):
    return math.floor(a / 10)

def append(a, b):
    return a * 10 + b

def rep(a, b: str, c: str):
    return int(str(a).replace(b, c))

def calc(acc, op: str):
    if op == "oct":
        return oct(acc)
    elif op == "bksp":
        return bksp(acc)
    elif op.__contains__('*'):
        return mul(acc, int(op.strip('*')))
    elif op.__contains__('/'):
        return div(acc, int(op.strip('/')))
    elif op.__contains__("->"):
        return rep(acc, op.split("->")[0], op.split("->")[1])
    else:
        return append(acc, int(op))

def getNextAccs(acc, operations: list[str], results: set[str]):
    accs = set()
    for operation in operations:
        result = calc(acc, operation)
        if result < 10000:
            accs.add(result)
            results.add(result)
    return accs

def part1(operations: list[str]):
    results = set()
    for first in operations:
        for second in operations:
            for third in operations:
                results.add(calc(calc(calc(0, first), second), third))
    acc = 0
    for result in results:
        acc += result
    return acc


def part2(operations: list[str]):
    results = set()
    resultSizeBefore = len(results)
    accs = getNextAccs(0, operations, results)
    resultSizeAfter = len(results)
    depth = 1
    while resultSizeAfter > resultSizeBefore:
        resultSizeBefore = len(results)
        depth += 1
        newAccs = set()
        for acc in accs:
            newAccs = newAccs.union(getNextAccs(acc, operations, results))
        accs = newAccs
        resultSizeAfter = len(results)
    acc = 0
    for result in results:
        acc += result
    return acc



if __name__ == '__main__':
    operations = []
    with open("example1.txt", "r", encoding="utf-8") as file:
        for line in file:
            for op in line.split(' '):
                operations.append(op.strip('[]'))
    print(part1(operations))
    print(part2(operations))
