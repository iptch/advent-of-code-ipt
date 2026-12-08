package main

import (
	"fmt"
	"strings"
)

// lines splits the puzzle input into lines.
func lines(input string) []string {
	return strings.Split(input, "\n")
}

func checkPattern(pattern string, barcode string) (bool, string) {
	for i, codeValue := range barcode {
		nextValue := string(codeValue)
		if nextValue == "?" {
			continue
		}
		patternValue := string(pattern[i%len(pattern)])
		if patternValue == "?" {
			continue
		}
		if patternValue != nextValue {
			return false, nextValue
		}
	}
	return true, ""
}

type Guess struct {
	value string
}

func extendQueue(queue *[]Guess, currentGuess *Guess, allOptions string, bestOption string, maxValueSize int) {
	if len(currentGuess.value) == maxValueSize {
		return
	}
	*queue = append(*queue, Guess{currentGuess.value + bestOption})
	for _, otherOption := range allOptions {
		if string(otherOption) == bestOption {
			continue
		}

		*queue = append(*queue, Guess{currentGuess.value + string(otherOption)})
	}
}

func extendQueueOptimised(queue *[]Guess, currentGuess *Guess, code string) {
	*queue = append(*queue, Guess{currentGuess.value + string(code[len(currentGuess.value)])})
}

func Part1(input string) int {
	result := 0
	fmt.Println("Lets go")
	for _, code := range lines(input) {
		allOptions := ""
		queue := []Guess{}
		for _, value := range code {
			if string(value) == "?" {
				continue
			}
			if !strings.Contains(allOptions, string(value)) {
				allOptions += string(value)
				queue = append(queue, Guess{string(value)})
			}
		}
		if len(allOptions) <= 1 {
			result += 1
			continue
		}

		for len(queue) > 0 {
			currentGuess := queue[0]
			queue = queue[1:]
			found, nextBestOption := checkPattern(currentGuess.value, code)
			if found {
				result += len(currentGuess.value)
				break
			}
			extendQueue(&queue, &currentGuess, allOptions, nextBestOption, len(code))
		}
	}
	return result
}

func Part2(input string) int {
	result := 0
	fmt.Println("Lets go")
	var completeCodeBuilder strings.Builder
	for _, code := range lines(input) {
		completeCodeBuilder.WriteString(code)
	}

	completeCode := completeCodeBuilder.String()
	fmt.Println(len(completeCode))
	queue := []Guess{}
	queue = append(queue, Guess{string(completeCode[0])})
	for len(queue) > 0 {
		currentGuess := queue[0]
		fmt.Println(currentGuess.value)
		queue = queue[1:]
		found, _ := checkPattern(currentGuess.value, completeCode)
		if found {
			result += len(currentGuess.value)
			break
		}
		extendQueueOptimised(&queue, &currentGuess, completeCode)
	}
	return result
}
