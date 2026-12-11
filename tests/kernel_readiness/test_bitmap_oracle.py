#!/usr/bin/env python3
"""Independent reference tests for Tong OS's 4096-slot scheduler bitmap.

Not a Nirmal compiler test. It defines and validates an oracle for later
Nirmal/C parity tests, with no changes to the live compiler or kernel.
"""
import random
import unittest

CAPACITY = 4096
MASK64 = (1 << 64) - 1


class Bitmap:
    def __init__(self):
        self.groups = 0
        self.words = [0] * 64

    def update(self, task, ready):
        if not 0 <= task < CAPACITY:
            raise ValueError("task out of range")
        g, bit = divmod(task, 64)
        if ready:
            self.words[g] |= 1 << bit
            self.groups |= 1 << g
        else:
            self.words[g] &= MASK64 ^ (1 << bit)
            if not self.words[g]:
                self.groups &= MASK64 ^ (1 << g)

    def first(self):
        if not self.groups:
            return CAPACITY
        g = (self.groups & -self.groups).bit_length() - 1
        w = self.words[g]
        return g * 64 + (w & -w).bit_length() - 1

    def validate(self):
        expected_groups = sum((1 << i) for i, w in enumerate(self.words) if w)
        assert self.groups == expected_groups
        assert all(0 <= w <= MASK64 for w in self.words)


class ReadyQueueOracleTests(unittest.TestCase):
    def setUp(self):
        self.queue = Bitmap()
        self.reference = set()

    def update(self, task, ready):
        self.queue.update(task, ready)
        if ready:
            self.reference.add(task)
        else:
            self.reference.discard(task)
        self.assertEqual(self.queue.first(), min(self.reference, default=CAPACITY))
        self.queue.validate()

    def test_empty_and_invalid(self):
        self.assertEqual(self.queue.first(), CAPACITY)
        for invalid in (-1, CAPACITY, CAPACITY + 1):
            with self.assertRaises(ValueError):
                self.queue.update(invalid, True)
        self.assertEqual(self.queue.first(), CAPACITY)

    def test_word_and_group_boundaries(self):
        for task in (0, 1, 63, 64, 65, 127, 128, 4032, 4095):
            self.update(task, True)
            self.update(task, True)
            self.update(task, False)
            self.update(task, False)
        self.assertEqual(self.queue.first(), CAPACITY)

    def test_fill_drain(self):
        for task in range(CAPACITY - 1, -1, -1):
            self.update(task, True)
        for task in range(CAPACITY):
            self.update(task, False)
        self.assertEqual(self.queue.first(), CAPACITY)

    def test_20000_deterministic_updates(self):
        rng = random.Random(20261212)
        for _ in range(20000):
            self.update(rng.randrange(CAPACITY), bool(rng.getrandbits(1)))
        for task in sorted(self.reference):
            self.update(task, False)
        self.assertEqual(self.queue.first(), CAPACITY)


if __name__ == '__main__':
    unittest.main(verbosity=2)
