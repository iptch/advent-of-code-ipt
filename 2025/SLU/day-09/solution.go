package main

import (
	"strconv"
	"strings"
)

// lines splits the puzzle input into lines.
func lines(input string) []string {
	return strings.Split(input, "\n")
}

func Part1(input string) int {
	pointList := make([]Point, len(lines(input)))
	for i, singleLine := range lines(input) {
		values := strings.Split(singleLine, ",")
		a, error := strconv.Atoi(values[0])
		if error != nil {
			panic(error)
		}
		b, error := strconv.Atoi(values[1])
		if error != nil {
			panic(error)
		}
		pointList[i] = Point{a, b}
	}

	largestArea := 0
	for i, a := range pointList {
		for _, b := range pointList[:len(pointList)-i] {
			midResult := CalcArea(a, b)
			if midResult > largestArea {
				largestArea = midResult
			}
		}
	}
	return largestArea
}

func Part2(input string) int {
	pointList := make([]Point, len(lines(input)))
	for i, singleLine := range lines(input) {
		values := strings.Split(singleLine, ",")
		a, error := strconv.Atoi(values[0])
		if error != nil {
			panic(error)
		}
		b, error := strconv.Atoi(values[1])
		if error != nil {
			panic(error)
		}
		pointList[i] = Point{a, b}
	}

	largestArea := 0
	for i, a := range pointList {
		for _, b := range pointList[:len(pointList)-i] {
			midResult := CalcArea(a, b)
			if midResult < largestArea {
				continue
			}
			edgesfine := true
			for edgeI := 0; edgeI < len(pointList); edgeI++ {

				edge := Edge{pointList[edgeI], pointList[(edgeI+1)%len(pointList)]}
				edgesfine = !checkInside(a, b, edge)
				if !edgesfine {
					break
				}
			}
			if edgesfine {
				largestArea = midResult
			}
		}
	}
	return largestArea
}

type Point struct {
	x int
	y int
}

type Edge struct {
	start Point
	end   Point
}

func CalcArea(a Point, b Point) int {
	return (abs(a.x-b.x) + 1) * (abs(a.y-b.y) + 1)
}

func abs(n int) int {
	if n < 0 {
		return -n
	}
	return n
}

func checkInside(a Point, b Point, e Edge) bool {
	minx, maxx := min(a.x, b.x), max(a.x, b.x)
	miny, maxy := min(a.y, b.y), max(a.y, b.y)
	minex, maxex := min(e.start.x, e.end.x), max(e.start.x, e.end.x)
	miney, maxey := min(e.start.y, e.end.y), max(e.start.y, e.end.y)
	return minex < maxx && maxex > minx && miney < maxy && maxey > miny
}
