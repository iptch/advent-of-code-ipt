package main

import (
	"fmt"
	"strconv"
	"strings"
)

// lines splits the puzzle input into lines.
func lines(input string) []string {
	return strings.Split(input, "\n")
}

func Part1(input string) int {
	currentPosition := 50
	result := 0
	fmt.Printf("Starting")
	for _, line := range lines(input) {
		direction := line[0]
		change, error := strconv.Atoi(line[1:])
		fmt.Println(currentPosition, direction, change)
		if error != nil {
			panic(error)
		}
		if direction == 'R' {
			currentPosition += change
			currentPosition = currentPosition % 100
		} else if direction == 'L' {
			currentPosition -= change
			if currentPosition < 0 {
				currentPosition = (100 + (currentPosition % 100)) % 100
			}
		} else {
			panic("Unknown direction!")
		}

		if currentPosition == 0 {
			result += 1
		}
	}
	return result
}

func Part2(input string) int {
	currentPosition := 50
	result := 0
	fmt.Printf("Starting")
	for _, line := range lines(input) {
		direction := line[0]
		change, error := strconv.Atoi(line[1:])
		fmt.Println(currentPosition, direction, change)
		if error != nil {
			panic(error)
		}
		overshooting := 0
		previous := currentPosition
		if direction == 'R' {
			currentPosition += change
			overshooting = currentPosition / 100
			if currentPosition == 0 {
				overshooting += 1
			}
			currentPosition = currentPosition % 100
		} else if direction == 'L' {
			currentPosition -= change
			if currentPosition == 0 {
				overshooting += 1
			}
			if currentPosition < 0 {
				if previous == 0 {
					overshooting -= 1
				}
				overshooting += 1 + (currentPosition / -100)
				currentPosition = (100 + (currentPosition % 100)) % 100
			}
		} else {
			panic("Unknown direction!")
		}
		fmt.Println("Overshooting ", overshooting)
		result += overshooting
	}
	return result
}
