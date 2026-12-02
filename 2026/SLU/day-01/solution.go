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

type Pair struct {
	id    string
	count int
}

func Part1(input string) int {
	inventory := map[string]int{}
	for _, id := range lines(input) {
		inventory[id] += 1
	}
	fmt.Println(inventory)

	topthree := [3]Pair{{"1", 0}, {"1", 0}, {"1", 0}}
	for key, value := range inventory {
		if value >= topthree[0].count {
			topthree[2] = topthree[1]
			topthree[1] = topthree[0]
			topthree[0] = Pair{key, value}
			continue
		}
		if value >= topthree[1].count {
			topthree[2] = topthree[1]
			topthree[1] = Pair{key, value}
			continue
		}
		if value >= topthree[2].count {
			topthree[2] = Pair{key, value}
		}
	}

	result := 1
	for _, pair := range topthree {
		idInt, err := strconv.Atoi(pair.id)
		if err != nil {
			panic(err)
		}
		result *= idInt
		fmt.Println("max3: ", idInt)
	}

	return result
}

func Part2(input string) int {
	inventory := map[string]int{}
	for _, id := range lines(input) {
		inventory[id] += 1
	}
	fmt.Println(inventory)

	topthree := [3]Pair{{"1", 1000}, {"1", 1000}, {"1", 1000}}
	for key, value := range inventory {
		if value <= topthree[0].count {
			topthree[2] = topthree[1]
			topthree[1] = topthree[0]
			topthree[0] = Pair{key, value}
			continue
		}
		if value <= topthree[1].count {
			topthree[2] = topthree[1]
			topthree[1] = Pair{key, value}
			continue
		}
		if value <= topthree[2].count {
			topthree[2] = Pair{key, value}
		}
	}

	result := 1
	for _, pair := range topthree {
		idInt, err := strconv.Atoi(pair.id)
		if err != nil {
			panic(err)
		}
		result *= idInt
		fmt.Println("max3: ", idInt)
	}

	return result
}
