CXX      = clang++
CXXFLAGS = -std=c++20 -O2 -Wall -Wextra

EXAMPLES := $(basename $(wildcard example*.txt))   # example1 example2 example3 ...

main: main.cpp
	$(CXX) $(CXXFLAGS) $< -o $@

run: main
	./main < input.txt

$(EXAMPLES): main
	./main < $@.txt

examples: $(EXAMPLES)

clean:
	rm -f main

.PHONY: run examples clean $(EXAMPLES)