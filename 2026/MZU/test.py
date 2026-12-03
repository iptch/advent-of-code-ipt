import unittest

DAY = 3

class Test(unittest.TestCase):
    def test_puzzle_a(self):
        puzzle_module = __import__(f'puzzle_{DAY}')
        self.assertEqual(puzzle_module.SAMPLE_RESULT_A, puzzle_module.a(puzzle_module.SAMPLE_DATA_A))

    def test_puzzle_b(self):
            puzzle_module = __import__(f'puzzle_{DAY}')
            self.assertEqual(puzzle_module.SAMPLE_RESULT_B, puzzle_module.b(puzzle_module.SAMPLE_DATA_B))

if __name__ == '__main__':
    unittest.main()