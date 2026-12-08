package main

import (
	"errors"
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

type location struct {
	x int
	y int
}

func between(target string, instruction string, allLocations map[string]location) error {
	positions := strings.Split(strings.Split(instruction, "between")[1], " and ")
	start := strings.Trim(positions[0], " ")
	end := strings.Trim(positions[1], " ")
	startLocation, exist := allLocations[start]
	errorString := ""
	if !exist {
		errorString += start + ","
	}
	endLocation, exist := allLocations[end]
	if !exist {
		errorString += end + ","
	}
	if errorString != "" {
		return errors.New(errorString)
	}
	allLocations[target] = location{endLocation.x + (startLocation.x-endLocation.x)/2, endLocation.y + (startLocation.y-endLocation.y)/2}
	return nil
}

func invertBetween(target string, instruction string) map[string]string {
	positions := strings.Split(strings.Split(instruction, "between")[1], " and ")

	start := strings.TrimSpace(positions[0])
	end := strings.TrimSpace(positions[1])

	// target = (start+end)/2  =>  start = 2*target - end, end = 2*target - start
	option1 := "directionOf " + end + " and " + target
	option2 := "directionOf " + start + " and " + target

	return map[string]string{start: option1, end: option2}
}

func direction(target string, instruction string, allLocations map[string]location) error {
	positions := strings.Split(strings.Split(instruction, "directionOf")[1], " and ")
	start := strings.Trim(positions[0], " ")
	end := strings.Trim(positions[1], " ")
	startLocation, exist := allLocations[start]
	errorString := ""
	if !exist {
		errorString += start + ","
	}
	endLocation, exist := allLocations[end]
	if !exist {
		errorString += end + ","
	}
	if errorString != "" {
		return errors.New(errorString)
	}
	allLocations[target] = location{endLocation.x + (endLocation.x - startLocation.x), endLocation.y + (endLocation.y - startLocation.y)}
	return nil
}

func at(target string, instruction string, allLocations map[string]location) {
	coordinates := strings.Split(strings.Split(instruction, "at ")[1], ",")
	x, error := strconv.Atoi(coordinates[0])
	if error != nil {
		panic(coordinates[0])
	}
	y, error := strconv.Atoi(coordinates[1])
	if error != nil {
		panic(coordinates[1])
	}
	allLocations[target] = location{x, y}
}

func from(target string, instruction string, allLocations map[string]location) error {
	partInstruction := strings.Split(instruction, " from ")
	fromLoc, exist := allLocations[partInstruction[1]]
	if !exist {
		return errors.New(partInstruction[1])
	}
	xy := strings.Split(partInstruction[0], ",")
	diffX, error := strconv.Atoi(xy[0])
	if error != nil {
		panic(error)
	}
	diffY, error := strconv.Atoi(xy[1])
	if error != nil {
		panic(error)
	}
	allLocations[target] = location{fromLoc.x + diffX, fromLoc.y + diffY}
	return nil
}

func invertFrom(target string, instruction string) (string, string) {
	splitFrom := strings.Split(instruction, " from ")
	diffXY := strings.Split(splitFrom[0], ",")
	diffX, err := strconv.Atoi(diffXY[0])
	if err != nil {
		panic("failed 1")
	}
	diffY, err := strconv.Atoi(diffXY[1])
	if err != nil {
		panic("failed 1")
	}
	return splitFrom[1], strconv.Itoa(-diffX) + "," + strconv.Itoa(-diffY) + " from " + target
}

func findLocation1(target string, instructionsByLocation map[string]string) location {
	foundLocations := make(map[string]location)
	figureOutQueue := []string{target}
	for len(figureOutQueue) != 0 {
		nextLocation := figureOutQueue[len(figureOutQueue)-1]
		instruction, exist := instructionsByLocation[nextLocation]
		if !exist {
			figureOutQueue = figureOutQueue[:len(figureOutQueue)-1]
			continue
		}
		if strings.Contains(instruction, "between") {
			err := between(nextLocation, instruction, foundLocations)
			if err != nil {
				for _, pos := range strings.Split(err.Error(), ",") {
					if pos != "" {
						figureOutQueue = append(figureOutQueue, pos)
					}
				}
				continue
			}
		} else if strings.Contains(instruction, "at") {
			at(nextLocation, instruction, foundLocations)
		} else if strings.Contains(instruction, "from") {
			err := from(nextLocation, instruction, foundLocations)
			if err != nil {
				figureOutQueue = append(figureOutQueue, strings.Split(err.Error(), ",")...)
				continue
			}
		} else {
			fmt.Println(nextLocation)
			fmt.Println(instruction)
			panic("INSTRUCTION unknown")
		}

		figureOutQueue = figureOutQueue[:len(figureOutQueue)-1]

	}
	fmt.Println(foundLocations)
	fmt.Println("Result")
	fmt.Println(foundLocations[target])
	return foundLocations[target]
}

func extendQueue(queue *[]string, element string) {
	if slices.Contains(*queue, element) {
		return
	}
	if element == "" {
		return
	}
	*queue = append(*queue, element)
}

func findLocation2(target string, instructionsByLocation map[string][]string, foundLocations map[string]location) location {
	figureOutMap := make(map[string]int)
	figureOutMap[target] = 0
	prevLen := 0
	for _, still := figureOutMap[target]; still; {
		fmt.Println(len(foundLocations))
		if len(foundLocations) == prevLen {
			break
		}
		prevLen = len(foundLocations)
		for nextLocation := range figureOutMap {
			if _, known := foundLocations[nextLocation]; known {
				delete(figureOutMap, nextLocation)
			}
		}
		for nextLocation := range maps.Clone(figureOutMap) {
			instructions, exist := instructionsByLocation[nextLocation]
			if !exist {
				delete(figureOutMap, nextLocation)
			}
			for _, instruction := range instructions {
				if strings.Contains(instruction, "between") {
					err := between(nextLocation, instruction, foundLocations)
					if err != nil {
						for _, pos := range strings.Split(err.Error(), ",") {
							if pos != "" {
								figureOutMap[pos] = 0
							}
						}
						continue
					}
				} else if strings.Contains(instruction, "directionOf") {
					err := direction(nextLocation, instruction, foundLocations)
					if err != nil {
						for _, pos := range strings.Split(err.Error(), ",") {
							if pos != "" {
								figureOutMap[pos] = 0
							}
						}
						continue
					}
				} else if strings.Contains(instruction, "at") {
					at(nextLocation, instruction, foundLocations)
				} else if strings.Contains(instruction, "from") {
					err := from(nextLocation, instruction, foundLocations)
					if err != nil {
						figureOutMap[err.Error()] = 0
						continue
					}
				} else {
					fmt.Println(nextLocation)
					fmt.Println(instruction)
					panic("INSTRUCTION unknown")
				}
			}
		}
	}
	fmt.Println(foundLocations)
	fmt.Println("Result")
	fmt.Println(foundLocations[target])
	return foundLocations[target]
}

func findLocation3(instructionsByLocation map[string][]string) map[string]location {
	foundLocations := make(map[string]location)
	previousLength := -1
	for len(foundLocations) > previousLength {
		previousLength = len(foundLocations)
		fmt.Println(previousLength)
		for key, instructions := range instructionsByLocation {
			for _, instruction := range instructions {
				if strings.Contains(instruction, "between") {
					err := between(key, instruction, foundLocations)
					if err != nil {
						continue
					}
				} else if strings.Contains(instruction, "directionOf") {
					err := direction(key, instruction, foundLocations)
					if err != nil {
						continue
					}
				} else if strings.Contains(instruction, "at") {
					at(key, instruction, foundLocations)
				} else if strings.Contains(instruction, "from") {
					err := from(key, instruction, foundLocations)
					if err != nil {
						continue
					}
				} else {
					fmt.Println(instruction)
					panic("INSTRUCTION unknown")
				}
			}
		}
	}
	fmt.Println(foundLocations)
	return foundLocations
}

func Part1(input string) int {
	instructionsByLocation := make(map[string]string)
	for _, line := range lines(input) {
		firstSplit := strings.Split(line, "is ")
		if len(firstSplit) != 2 {
			panic("failed!")
		}
		instructionsByLocation[strings.Trim(firstSplit[0], " ")] = firstSplit[1]
	}

	findLocation1("SHOVEL", instructionsByLocation)
	return 0
}

func Part2(input string) int {
	instructionsByLocation := make(map[string][]string)
	for _, line := range lines(input) {
		firstSplit := strings.Split(line, "is ")
		if len(firstSplit) != 2 {
			panic("failed!")
		}
		trimmed := strings.Trim(firstSplit[0], " ")
		instructionsByLocation[trimmed] = append(instructionsByLocation[trimmed], firstSplit[1])
		if strings.Contains(firstSplit[1], "from") {
			reverseTarget, reverseInstruction := invertFrom(trimmed, firstSplit[1])
			instructionsByLocation[reverseTarget] = append(instructionsByLocation[reverseTarget], reverseInstruction)
		}
		if strings.Contains(firstSplit[1], "between") {
			resultMap := invertBetween(trimmed, firstSplit[1])
			for key, instruction := range resultMap {
				instructionsByLocation[key] = append(instructionsByLocation[key], instruction)
			}
		}
	}

	solpart1 := findLocation3(instructionsByLocation)
	findLocation2("X", instructionsByLocation, solpart1)
	return 0
}
