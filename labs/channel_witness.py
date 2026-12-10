"""Two devices and two channels. Mask bit 2*d+c means d supports c."""
from itertools import product
import unittest


def classify(active: int, matrix: int) -> tuple[bool, bool]:
    devices = tuple(d for d in range(2) if active & (1 << d))
    def works(d: int, c: int) -> bool:
        return bool(matrix & (1 << (2 * d + c)))

    local = all(any(works(d, c) for c in range(2)) for d in devices)
    shared = any(all(works(d, c) for d in devices) for c in range(2))
    return local, shared


def reverse_failures() -> list[tuple[int, int]]:
    return [(active, matrix) for active, matrix in product(range(4), range(16))
            if classify(active, matrix) == (True, False)]


class WitnessTest(unittest.TestCase):
    def test_all_models_against_row_masks(self):
        for active, matrix in product(range(4), range(16)):
            selected = [((matrix >> (2 * d)) & 3)
                        for d in range(2) if active & (1 << d)]
            common = 3
            for row in selected:
                common &= row
            self.assertEqual(classify(active, matrix),
                             (all(selected), bool(common)))

    def test_converse(self):
        self.assertEqual(reverse_failures(), [(3, 6), (3, 9)])

    def test_empty_active(self):
        self.assertEqual(classify(0, 0), (True, True))


if __name__ == "__main__":
    print("Reverse implication fails at:", reverse_failures())
