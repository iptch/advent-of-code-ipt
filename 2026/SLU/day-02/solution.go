package main

import (
	"fmt"
	"strings"
)

// lines splits the puzzle input into lines.
func lines(input string) []string {
	return strings.Split(input, "\n")
}

func Part1(input string) int {
	var program string
	for _, inputline := range lines(input) {
		program = inputline
	}
	fmt.Println(program)

	// waypoints := "roygbv"
	waypoints := "roygbv"
	result := 0
	for _, nextPosition := range program {
		nextIndex := strings.Index(waypoints[result%len(waypoints)+1:], string(nextPosition)) + 1
		if nextIndex == 0 {
			nextIndex := strings.Index(waypoints, string(nextPosition)) + 1
			fmt.Println("end: ", nextIndex, len(waypoints))
			result += nextIndex + len(waypoints) - (result%len(waypoints) + 1)
		} else {
			result += nextIndex
			fmt.Println(nextIndex, result)
		}
	}
	return result
}

func Part2(input string) int {
	var program string
	for _, inputline := range lines(input) {
		program = inputline
	}

	notExistingColor := 0
	for _, pointType := range "roygbv" {
		count := strings.Count(program, string(pointType))
		if count == 0 {
			notExistingColor += 1
		}
	}

	allColorChanges := 5
	maxDistance := 6
	bestCaseMissingColorChange := 5
	return (len(program)-(allColorChanges-notExistingColor))*maxDistance + (bestCaseMissingColorChange-notExistingColor)*allColorChanges - notExistingColor
}
