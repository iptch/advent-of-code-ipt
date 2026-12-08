package main

import (
	_ "embed"
	"flag"
	"fmt"
	"log"
	"os"
	"path/filepath"
	"runtime"
	"strings"
)

//go:embed input.txt
var input string

func main() {
	example := flag.Bool("example", false, "run on input-example.txt instead of input.txt")
	flag.Parse()

	in := input
	if *example {
		_, file, _, _ := runtime.Caller(0) // directory of this source file
		b, err := os.ReadFile(filepath.Join(filepath.Dir(file), "input-example.txt"))
		if err != nil {
			log.Fatal(err)
		}
		in = string(b)
	}
	in = strings.TrimRight(in, "\r\n")
	fmt.Println("Part 1:", Part1(in))
	fmt.Println("Part 2:", Part2(in))
}
