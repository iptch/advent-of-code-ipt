CXX      = clang++
CXXFLAGS = -std=c++20 -O2 -Wall -Wextra

main: main.cpp
	$(CXX) $(CXXFLAGS) $< -o $@

run: main
	./main < input.txt

example: main
	./main < example.txt

clean:
	rm -f main

.PHONY: run example clean
