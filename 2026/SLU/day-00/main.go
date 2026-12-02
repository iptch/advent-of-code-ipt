package main

import (
	_ "embed"
	"flag"
	"fmt"
	"strings"
)

//go:embed input.txt
var input string

//go:embed input-example.txt
var inputExample string

func main() {
	example := flag.Bool("example", false, "use input-example.txt instead of input.txt")
	flag.Parse()

	in := input
	if *example {
		in = inputExample
	}
	in = strings.TrimRight(in, "\r\n")
	fmt.Println("Part 1:", Part1(in))
	fmt.Println("Part 2:", Part2(in))
}
