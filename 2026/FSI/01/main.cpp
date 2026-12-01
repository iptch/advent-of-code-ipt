#include <iostream>
#include <vector>
#include <map>
#include <algorithm>

int solve(std::vector<int> input, bool ascending) {
    std::map<int, int> occurances;

    for(int i : input) {
        occurances[i]++;
    }

    // sort by occurance
    std::vector<std::pair<int, int>> sorted(occurances.begin(), occurances.end());
    std::sort(sorted.begin(), sorted.end(),
              [ascending](const auto& a, const auto& b) {
                  return ascending ? a.second < b.second : a.second > b.second;
              });

    int result = 1;
    for (int i = 0; i < 3 && i < (int)sorted.size(); i++) {
        result *= sorted[i].first;
    }
    return result;
}

int main() {
    std::vector<int> input;
    int x;
    while (std::cin >> x) input.push_back(x);

    std::cout << solve(input, false) << '\n';
    std::cout << solve(input, true) << '\n';
}
