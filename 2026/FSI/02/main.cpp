#include <iostream>
#include <vector>
#include <map>
#include <algorithm>

// roygbv
std::map<char, int> distances{{'r', 0}, {'o', 1}, {'y', 2},{'g', 3}, {'b', 4}, {'v', 5}};

int distance(char first, char second) {
    if(first == second) return distances.size();

    return (6 + distances[second] - distances[first]) % 6;
}

int part1(std::vector<char> input) {
    int result = 0;
    char position = 'r';

    for(char next : input){
        result += distance(position, next);
        position = next;
    }

    return result;
}



int part2(std::vector<char> input) {
    int result = 0;
    char position = 'r';

    std::map<char, int> counts;
    for(char stop : input){
        counts[stop]++;
    }

    for(char s : "roygbv") {
        if (auto search = counts.find(s); search != counts.end()){
            // first step may be smaller since position is not equal s
            int distancebykey = search->second * distances.size() - (6 + distances[s] - distances[position]) % 6;
            result += distancebykey;
            position = s;
        }
    }
    return result;
}

int main() {
    std::vector<char> input;
    char x;
    while (std::cin >> x) input.push_back(x);

    std::cout << part1(input) << '\n';
    std::cout << part2(input) << '\n';
}
