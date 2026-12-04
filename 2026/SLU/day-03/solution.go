package main

import (
	"errors"
	"fmt"
	"strings"
)

// lines splits the puzzle input into lines.
func lines(input string) []string {
	return strings.Split(input, "\n")
}

type Point struct {
	x int
	y int
}

func squarePoints(a Point, b Point) (Point, Point, error) {
	if a.y != b.y {
		return Point{}, Point{}, errors.New("not on same line hack")
	}
	if a.x >= b.x {
		return Point{}, Point{}, errors.New("a >= b")
	}
	newY := a.y + (b.x - a.x)
	return Point{a.x, newY}, Point{b.x, newY}, nil
}

func isTree(a Point, treeMap []string) bool {
	return string(treeMap[a.y][a.x]) == "#"
}

func Part1(input string) int {
	treeMap := lines(input)
	treeList := make([]Point, 0)
	for e, row := range lines(input) {
		for i, field := range row {
			if string(field) == "#" {
				treeList = append(treeList, Point{i, e})
			}
		}
	}
	result := 0
	for i, pointA := range treeList {
		for _, pointB := range treeList[i:] {
			pointC, pointD, error := squarePoints(pointA, pointB)
			if error != nil || pointC.y >= len(treeMap) {
				continue
			}
			if isTree(pointC, treeMap) && isTree(pointD, treeMap) {
				result += 1
			}
		}
	}
	return result
}

func squarePoints2(a Point, b Point) (Point, Point, error) {
	if a.x == b.x && a.y == b.y {
		return Point{}, Point{}, errors.New("same point")
	}
	// top left corner only: a.x < b.x || a.y <= b.y
	if a.x >= b.x || a.y > b.y {
		return Point{}, Point{}, errors.New("not top left corner")
	}
	diffX := b.x - a.x
	diffY := b.y - a.y
	c := Point{b.x - diffY, b.y + diffX}
	d := Point{c.x - diffX, c.y - diffY}
	return c, d, nil
}

func validPoint(a Point, maxGrid int) bool {
	return a.x >= 0 && a.x < maxGrid && a.y >= 0 && a.y < maxGrid
}

func Part2(input string) int {
	treeMap := lines(input)
	treeList := make([]Point, 0)
	for e, row := range lines(input) {
		for i, field := range row {
			if string(field) == "#" {
				treeList = append(treeList, Point{i, e})
			}
		}
	}
	result := 0
	for i, pointA := range treeList {
		for _, pointB := range treeList[i:] {
			pointC, pointD, error := squarePoints2(pointA, pointB)
			if error != nil || !validPoint(pointC, len(treeMap)) || !validPoint(pointD, len(treeMap)) {
				continue
			}
			fmt.Println("a: ", pointA, "b: ", pointB, "c: ", pointC, "d: ", pointD)
			if isTree(pointC, treeMap) && isTree(pointD, treeMap) {
				result += 1
			}
		}
	}
	return result
}
