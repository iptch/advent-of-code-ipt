from collections import Counter
import math

SAMPLE_DATA_A = [
    "57",
    "57",
    "55",
    "57",
    "76",
    "78",
    "57",
    "45",
    "43",
    "78",
    "43",
    "76",
    "43",
    "78",
    "57",
    "45",
    "57",
    "76",
    "43",
    "43",
    "76"
]
SAMPLE_DATA_B = SAMPLE_DATA_A

SAMPLE_RESULT_A = 186276
SAMPLE_RESULT_B = 193050

def a(lines):
    id_counter = Counter([int(line) for line in lines])
    return math.prod([int(id) for id, _ in id_counter.most_common(3)])

def b(lines):
    ids = [int(line) for line in lines]
    id_counter = Counter(ids)
    most_common_ids = [int(id) for id, _ in id_counter.most_common(len(ids))]
    least_common_ids = list(reversed(most_common_ids))
    return math.prod(least_common_ids[:3])