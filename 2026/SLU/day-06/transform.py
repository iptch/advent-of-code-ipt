import numpy as np

p = [(27, 36), (9, 7), (36, 31)]
q = [(47, 30), (29, 59), (56, 35)]

P = np.vstack([np.array(p).T, np.ones(3)])  # 3×3: rows x, y, 1
Q = np.array(q).T

M = Q @ np.linalg.inv(P)
A, t = M[:, :2], M[:, 2]

print(A @ np.array([26,29]) + t)
