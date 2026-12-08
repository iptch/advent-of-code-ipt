package main

import (
	"fmt"
	"slices"
	"strconv"
	"strings"
)

// lines splits the puzzle input into lines.
func lines(input string) []string {
	return strings.Split(input, "\n")
}

func extendPassword(seed string, endLength int) string {
	var result strings.Builder
	result.WriteString(seed)
	for i := range endLength {
		fmt.Println(i, len(result.String()))
		result.WriteString(reverse(result.String()[i : i+i+1]))
		if len(result.String()) > endLength {
			break
		}
	}
	return result.String()
}

func getSuperlongPassword(seed string, endLength int, start int, length int) string {
	// 116958 6839645369
	result := seed
	removedPositions := 0
	finalPartString := ""

	for i := range endLength {
		fmt.Printf("\rProgress: %d + %d = %d", len(result), removedPositions, len(result)+len(finalPartString)+removedPositions)
		if len(result) < 100000000 {
			// if len(result) < 25 {
			addToTheBack := reverse(result[i : i+i+1])
			result += addToTheBack
		} else {
			if len(result)+i+i+removedPositions > start {
				addToTheBack := reverse(result[i:i+i+1]) + reverse(result[i+1:i+i+3])
				finalPartString += addToTheBack
			} else {
				removedPositions += i + 1
			}
		}
		if len(result)+removedPositions+len(finalPartString) > endLength {
			break
		}
	}
	return finalPartString[start-1-len(result)-removedPositions : start+length-1-len(result)-removedPositions]
}

func reverse(s string) string {
	r := []rune(s)
	slices.Reverse(r)
	return string(r)
}

func Part1(input string) int {
	seed := ""
	start := 0
	length := 0
	for i, test := range lines(input) {
		parts := strings.Split(test, ": ")
		switch i {
		case 0:
			seed = parts[1]
		case 1:
			var err error
			start, err = strconv.Atoi(parts[1])
			if err != nil {
				panic("failed to convert start")
			}
		case 2:
			var err error
			length, err = strconv.Atoi(parts[1])
			if err != nil {
				panic("failed to convert length")
			}
		}
	}
	fmt.Println(seed, start, length)
	longPassword := extendPassword(seed, start+length)
	fmt.Println(longPassword)
	fmt.Println("Answer:")
	fmt.Println(longPassword[start-1 : start+length-1])
	return 0
}

func Part2(input string) int {
	seed := ""
	start := 0
	length := 0
	for i, test := range lines(input) {
		parts := strings.Split(test, ": ")
		switch i {
		case 0:
			seed = parts[1]
		case 1:
			var err error
			start, err = strconv.Atoi(parts[1])
			if err != nil {
				panic("failed to convert start")
			}
		case 2:
			var err error
			length, err = strconv.Atoi(parts[1])
			if err != nil {
				panic("failed to convert length")
			}
		}
	}
	start += 100000000000000
	fmt.Println(seed, start, length)
	password := getSuperlongPassword(seed, start+length, start, length)
	fmt.Println("Answer:")
	fmt.Println(password)
	return 0
}
