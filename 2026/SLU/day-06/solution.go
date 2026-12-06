package main

import (
	"fmt"
	"maps"
	"slices"
	"strconv"
	"strings"
)

// lines splits the puzzle input into lines.
func lines(input string) []string {
	return strings.Split(input, "\n")
}

type Node struct {
	connections map[int]int
}

func (n *Node) AddConnection(newID int) {
	if n.connections == nil {
		n.connections = make(map[int]int)
	}
	n.connections[newID] = 0
}

func (n Node) GetConnections() []int {
	return slices.Collect(maps.Keys(n.connections))
}

func Part1(input string) int {
	allNodes := make(map[int]Node)
	for _, line := range lines(input) {
		firstSplit := strings.Split(line, "-")
		startPoint, _ := strconv.Atoi(firstSplit[0])
		newConnections := strings.Split(firstSplit[1], ",")

		startNode := allNodes[startPoint]

		for _, connect := range newConnections {
			iC, _ := strconv.Atoi(connect)
			startNode.AddConnection(iC)
			reverse := allNodes[iC]
			reverse.AddConnection(startPoint)
			allNodes[iC] = reverse
		}
		allNodes[startPoint] = startNode
	}

	for len(allNodes) > 1 {
		toDelete := []int{}
		for ID, node := range allNodes {
			if len(node.connections) != 4 {
				toDelete = append(toDelete, ID)
			}
		}

		if len(toDelete) == 0 {
			break
		}
		for _, del := range toDelete {
			node := allNodes[del]
			for otherSideID := range node.connections {
				delete(allNodes[otherSideID].connections, del)
			}
			delete(allNodes, del)
		}
	}
	fmt.Println(allNodes)
	return slices.Collect(maps.Keys(allNodes))[0]
}

func savePos(mapGrid *[4][2]int, ID int, x int, y int) {
	var pos int
	switch ID {
	case 1:
		pos = 0
	case 2:
		pos = 1
	case 3:
		pos = 2
	case 2026:
		pos = 3
	default:
		return
	}
	mapGrid[pos][0] = x
	mapGrid[pos][1] = y
}

func Part2(input string) int {
	allNodes := make(map[int]Node)
	for _, line := range lines(input) {
		firstSplit := strings.Split(line, "-")
		startPoint, _ := strconv.Atoi(firstSplit[0])
		newConnections := strings.Split(firstSplit[1], ",")

		startNode := allNodes[startPoint]

		for _, connect := range newConnections {
			iC, _ := strconv.Atoi(connect)
			startNode.AddConnection(iC)
			reverse := allNodes[iC]
			reverse.AddConnection(startPoint)
			allNodes[iC] = reverse
		}
		allNodes[startPoint] = startNode
	}

	corner := make(map[int]Node)
	edge := make(map[int]Node)
	// Find an edge
	for i, node := range allNodes {
		if len(node.connections) == 2 {
			corner[i] = node
		}
		if len(node.connections) == 3 {
			edge[i] = node
		}
	}

	grid := [41][41]int{}
	placedIDs := make(map[int]int)

	mapGrid := [4][2]int{}

	// initial
	grid[0][0] = slices.Collect(maps.Keys(corner))[0] // set first corner
	savePos(&mapGrid, grid[0][0], 0, 0)
	placedIDs[grid[0][0]] = 0

	startNode := corner[grid[0][0]]
	currentEdge := startNode
	corner = maps.Clone(corner)
	delete(corner, grid[0][0])
	edge = maps.Clone(edge)
	for i := 1; i < 41; i++ {
		for ID := range currentEdge.connections {
			fmt.Println("next possible edge:", ID)
			nextEdge, exist := edge[ID]
			if exist {
				grid[0][i] = ID
				savePos(&mapGrid, ID, 0, i)
				placedIDs[ID] = 0
				currentEdge = nextEdge
				delete(edge, ID)
				break
			}
			_, isCorner := corner[ID]
			if isCorner {
				fmt.Println("Found corner!", ID, i)
				grid[0][i] = ID
				savePos(&mapGrid, ID, 0, i)
				placedIDs[ID] = 0
				break
			}
		}
	}

	fmt.Println(grid[0])

	// fill in rest
	for i := 1; i < 41; i++ {
		for e := range 41 {
			nodeAbove := allNodes[grid[i-1][e]]
			fmt.Println("above:", nodeAbove)
			for connections := range nodeAbove.connections {
				if _, alreadyPlaced := placedIDs[connections]; alreadyPlaced {
					continue
				}
				fmt.Println("found:", connections)
				grid[i][e] = connections
				savePos(&mapGrid, connections, i, e)
				placedIDs[connections] = 0
				break
			}
		}
	}
	fmt.Println(mapGrid)

	// calc new coordinate
	return 0
}
