import math
from collections import defaultdict


class Graph:
    def __init__(self) -> None:
        self.adj: dict[str, set[str]] = defaultdict(set)

    def add_node(self, node: str) -> None:
        _ = self.adj[node]

    def add_edge(self, u: str, v: str) -> None:
        self.adj[u].add(v)
        self.adj[v].add(u)

    def neighbors(self, u: str) -> list[str]:
        return list(self.adj.get(u, ()))

    def isEgge(self, u: str) -> bool:
        return len(set(self.adj.get(u, ()))) == 2

    def isBorder(self, u: str) -> bool:
        return len(set(self.adj.get(u, ()))) == 3

    def isInner(self, u: str) -> bool:
        return len(set(self.adj.get(u, ()))) == 4

    def nodes(self) -> list[str]:
        return list(self.adj.keys())

    def __len__(self) -> int:
        return len(self.adj)

    def __contains__(self, node: object) -> bool:
        return node in self.adj


def print_grid(rows: list[list[str]]) -> None:
    if not rows:
        return

    # Format each cell to a consistent width so '|' lines up cleanly
    width = max(len(val) for row in rows for val in row)
    cell_sep = " - "
    connector_sep = "   "

    for r_idx, row in enumerate(rows):
        formatted_cells = [f"{val:>{width}}" for val in row]
        print(cell_sep.join(formatted_cells))

        if r_idx < len(rows) - 1:
            # Place '|' centered above/below each number's column
            pipes = [f"{'|':^{width}}" for _ in row]
            print(connector_sep.join(pipes))


def calcFirstRow(g: Graph, node: str, orientation='r'):
    row = [node]
    currentNode = node
    lastNode = node
    neighbors = g.neighbors(currentNode)
    nextLine = neighbors[0 if orientation == 'r' else 1]
    currentNode = neighbors[1 if orientation == 'r' else 0]
    while g.isBorder(currentNode):
        row.append(currentNode)
        for node in g.neighbors(currentNode):
            if node == lastNode:
                continue
            if g.isEgge(node):
                lastNode = currentNode
                currentNode = node
                break
            if g.isBorder(node):
                lastNode = currentNode
                currentNode = node
                break
            else:
                continue
    row.append(currentNode)
    return row, nextLine


def calcInnerRow(g: Graph, node: str, prevRow: list[str]):
    row = [node]
    currentNode = node
    nextLine = ''
    prevNode = node
    for iNode in g.neighbors(currentNode):
        if prevRow[0] == iNode:
            continue
        if g.isBorder(iNode) or g.isEgge(iNode):
            nextLine = iNode
    for i in range(1, len(prevRow)):
        for iNode in g.neighbors(currentNode):
            if iNode == prevNode:
                continue
            if iNode == prevRow[i - 1]:
                continue
            if g.neighbors(iNode).__contains__(prevRow[i]):
                prevNode = currentNode
                currentNode = iNode
                row.append(currentNode)
                break
    return row, nextLine


def calcLastRow(g: Graph, node: str, rowBefore: str):
    row = [node]
    currentNode = node
    lastNode = node
    for iNode in g.neighbors(currentNode):
        if iNode != rowBefore:
            currentNode = iNode
    while g.isBorder(currentNode):
        row.append(currentNode)
        for node in g.neighbors(currentNode):
            if node == lastNode:
                continue
            if g.isEgge(node):
                lastNode = currentNode
                currentNode = node
                break
            if g.isBorder(node):
                lastNode = currentNode
                currentNode = node
                break
            else:
                continue
    row.append(currentNode)
    return row


def calcGrid(g, currentNode, orientation='r'):
    row, nextRow = calcFirstRow(g, currentNode, orientation)
    rows = [row]
    while g.isBorder(nextRow):
        currentNode = nextRow
        row, nextRow = calcInnerRow(g, currentNode, row)
        rows.append(row)
    row = calcLastRow(g, nextRow, row[0])
    rows.append(row)
    return rows


def getOffset(toSearch, x, y, rows: list[list[str]]):
    for iRow, row in enumerate(rows):
        for iChar, char in enumerate(row):
            if char == toSearch:
                return x - iRow, y - iChar


def getPosition(toSearch, rows: list[list[str]]):
    for iRow, row in enumerate(rows):
        for iChar, char in enumerate(row):
            if char == toSearch:
                return iRow, iChar


def part1():
    g = Graph()
    with open("example1.txt", "r", encoding="utf-8") as file:
        for line in file:
            leftNode = line.strip('\n').split('-')[0]
            rightNodes = line.strip('\n').split('-')[1].split(',')
            for rightNode in rightNodes:
                g.add_edge(leftNode, rightNode)
    currentNode = ''
    for node in g.nodes():
        if len(g.neighbors(node)) == 2:
            currentNode = node

    rows = calcGrid(g, currentNode)
    print_grid(rows)

    return rows[math.floor(len(rows[0]) / 2)][math.floor(len(rows) / 2)]


def part2(coords=[47, 30, 29, 59, 56, 35], search="2026"):
    g = Graph()
    with open("example1.txt", "r", encoding="utf-8") as file:
        for line in file:
            leftNode = line.strip('\n').split('-')[0]
            rightNodes = line.strip('\n').split('-')[1].split(',')
            for rightNode in rightNodes:
                g.add_edge(leftNode, rightNode)
    corners = []
    for node in g.nodes():
        if g.isEgge(node):
            corners.append(node)
    orientations = ['r', 'l']

    for corner in corners:
        for orientation in orientations:
            rows = calcGrid(g, corner, orientation)
            offsetX, offsetY = getOffset('1', coords[0], coords[1], rows)
            try:
                if rows[coords[2] - offsetX][coords[3] - offsetY] == '2' and rows[coords[4] - offsetX][
                    coords[5] - offsetY] == '3':
                    x, y = getPosition(search, rows)
                    print_grid(rows)
                    return f"{x + offsetX},{y + offsetY}"
            except:
                continue
    print("Nothing found")


if __name__ == '__main__':
    print("Part 1:")
    print(part1())
    print("Part 2:")
    print(part2([11, 20, 10, 22, 12, 20], '7'))
