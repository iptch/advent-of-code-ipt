# Advent of Code 2026 (Go)

## Start a new day
```
just new 01         # copies day-00 -> day-01
```
(or `./new-day.sh 1`, or just `cp -r day-00 day-01`)

Then paste the puzzle input into `day-01/input.txt` and implement
`Part1` / `Part2` in `day-01/solution.go`.

## Run
```
just day 01         # run day-01
just                # start devbox shell
go run ./day-01     # inside the devbox shell
```

## Dev environment
Uses [devbox](https://www.jetify.com/devbox) to provide Go, and
[just](https://just.systems) as the command runner.
