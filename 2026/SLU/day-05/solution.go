package main

import (
	"fmt"
	"maps"
	"strconv"
	"strings"
)

// lines splits the puzzle input into lines.
func lines(input string) []string {
	return strings.Split(input, "\n")
}

func A(currentNumber int, newNumber int) int {
	if currentNumber == 0 {
		return newNumber
	}
	newS := strconv.Itoa(newNumber)
	curS := strconv.Itoa(currentNumber)
	result, _ := strconv.Atoi(curS + newS)
	return result
}

func Astar(currentNumber int, newNumber int) int {
	return currentNumber * newNumber
}

func divA(currentNumber int, newNumber int) int {
	return currentNumber / newNumber
}

func AtoB(currentNumber int, A int, B int) int {
	currentString := strconv.Itoa(currentNumber)
	result, _ := strconv.Atoi(strings.ReplaceAll(currentString, strconv.Itoa(A), strconv.Itoa(B)))
	return result
}

func Oct(currentNumber int) int {
	result, _ := strconv.Atoi(strconv.FormatInt(int64(currentNumber), 8))
	return result
}

func Bksp(currentNumber int) int {
	return divA(currentNumber, 10)
}

func wrapper(currentNumber int, command string) int {
	number, err := strconv.Atoi(command)
	if err == nil {
		return A(currentNumber, number)
	}
	if string(command[0]) == "*" {
		number, _ := strconv.Atoi(string(command[1]))
		return Astar(currentNumber, number)
	}
	if string(command[0]) == "/" {
		number, _ := strconv.Atoi(string(command[1]))
		return divA(currentNumber, number)
	}

	if string(command[1:3]) == "->" {
		numberA, _ := strconv.Atoi(string(command[0]))
		numberB, _ := strconv.Atoi(string(command[3]))
		return AtoB(currentNumber, numberA, numberB)
	}
	if command == "oct" {
		return Oct(currentNumber)
	}
	if command == "bksp" {
		return Bksp(currentNumber)
	}
	fmt.Println(command)
	panic("Command could not be parsed!")
}

func Part1(input string) int {
	fmt.Println("Expected 78: ", A(7, 8))
	fmt.Println("Expected 1353: ", Astar(123, 11))
	fmt.Println("Expected 16: ", divA(118, 7))
	fmt.Println("Expected 808: ", AtoB(101, 1, 8))
	fmt.Println("Expected 255: ", Oct(173))
	fmt.Println("Expected 0: ", Bksp(0))
	fmt.Println("Expected 25: ", Bksp(259))

	commandString := strings.Split(input, " ")
	var commands []string
	for _, newCommand := range commandString {
		commands = append(commands, newCommand[1:len(newCommand)-1])
	}
	fmt.Println(commands)

	resultingNumbers := make(map[int]int)
	resultingNumbers[0] = 0
	for i := 0; i < 3; i++ {
		fmt.Println("loop", i)
		for possibleStartPoints := range maps.Clone(resultingNumbers) {
			for _, command := range commands {
				resultingNumbers[wrapper(possibleStartPoints, command)] = 0
				fmt.Println(command)
				fmt.Println(resultingNumbers)
			}
		}
	}

	result := 0
	for k := range resultingNumbers {
		result += k
	}
	return result
}

func Part2(input string) int {
	commandString := strings.Split(input, " ")
	var commands []string
	for _, newCommand := range commandString {
		commands = append(commands, newCommand[1:len(newCommand)-1])
	}
	fmt.Println(commands)

	resultingNumbers := make(map[int]int)
	resultingNumbers[0] = 0
	previousLength := 0
	for len(resultingNumbers) > previousLength {
		previousLength = len(resultingNumbers)
		for possibleStartPoints := range maps.Clone(resultingNumbers) {
			for _, command := range commands {
				newNumber := wrapper(possibleStartPoints, command)
				if newNumber > 9999 {
					continue
				}
				resultingNumbers[newNumber] = 0
			}
		}
	}

	result := 0
	for k := range resultingNumbers {
		result += k
	}
	return result
}
