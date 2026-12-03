#include <iostream>
#include <vector>

int part1(const std::vector<std::string>& g) {
    const int H = g.size(), W = g[0].size();

    int result = 0;
    for (int y = 0; y < H; ++y) {
        std::vector<int> cols;
        for (int x = 0; x < W; ++x) if (g[y][x] == '#') cols.push_back(x);
        for (size_t i = 0; i < cols.size(); ++i)
            for (size_t j = i + 1; j < cols.size(); ++j) {
                int d = cols[j] - cols[i];
                if (y + d >= H) break;
                result += g[y + d][cols[i]] == '#' && g[y + d][cols[j]] == '#';
            }
    }
    return result;
}

int part2(const std::vector<std::string>& g) {
    const int H = g.size(), W = g[0].size();
    
    auto tree = [&](int x, int y) {
        return x >= 0 && x < W && y >= 0 && y < H && g[y][x] == '#';
    };

    std::vector<std::pair<int, int>> trees;
    for (int y = 0; y < H; ++y)
        for (int x = 0; x < W; ++x)
            if (g[y][x] == '#') trees.push_back({x, y});

    int result = 0;
    for (auto [x1, y1] : trees) {
        for (auto [x2, y2] : trees) {
            if (x1 == x2 && y1 == y2) continue;

            int dx = x2 - x1, dy = y2 - y1;
            result += tree(x2 - dy, y2 + dx) && tree(x1 - dy, y1 + dx);
        }   
    }
    return result / 4;
}

int main() {
  std::vector<std::string> grid;
  std::string line;
  while (std::getline(std::cin, line))
    if (!line.empty())
      grid.push_back(std::move(line));

  std::cout << part1(grid) << '\n';
  std::cout << part2(grid) << '\n';
}
