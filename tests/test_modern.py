from bisect import bisect_left
import itertools
import math
import random
import unittest

from labs.modern import (
    MASK, SCAN_INPUT, effective_address, lane_scan, lane_sum, lower_bound, misses,
    modpow, scalar_scan, span, speedup, sqrt_newton, squares,
)


class Models(unittest.TestCase):
    def test_dependencies_and_address(self):
        self.assertEqual(span([(), (), (0,1)], [5,3,2]), 7)
        self.assertEqual(span([], []), 0)
        with self.assertRaises(ValueError):
            span([(0,)], [1])
        self.assertEqual(effective_address(16,3,64), 208)

    def test_precompute_and_amdahl(self):
        self.assertEqual(squares([0,-3,0,5,-3]), [0,9,0,25,9])
        self.assertAlmostEqual(speedup(.25,2), 8/7)
        self.assertEqual(speedup(0,100), 1)

    def test_modpow_against_python(self):
        for a,e,m in itertools.product([0,2,7,2**64-1],[0,1,13,100],[1,2,19,2**64-1]):
            self.assertEqual(modpow(a,e,m),pow(a,e,m))

    def test_square_root_scales(self):
        for x in (0., .001, 2., 1e100, 1e-300, float.fromhex('0x0.0000000000001p-1022')):
            self.assertTrue(math.isclose(sqrt_newton(x), math.sqrt(x), rel_tol=1e-14))

    def test_cache_hand_traces(self):
        t = [0,16,0,16,0,16]
        self.assertEqual(misses(t,4,4,1),6)
        self.assertEqual(misses(t,4,2,2),2)
        self.assertEqual(misses([],4,2,2),0)
        self.assertEqual(misses([0,4,0,8,4],4,1,2),4)

    def test_scan_public_vector(self):
        expected = [MASK,1,8,9,12,11,16,16,17]
        self.assertEqual(lane_scan(SCAN_INPUT,4), expected)
        self.assertEqual(lane_scan(SCAN_INPUT,8), expected)

    def test_scan_and_reduce_seeded(self):
        rng = random.Random(0xC001)
        for width, n in itertools.product((2,4,8,16),range(128)):
            values = [rng.getrandbits(32) for _ in range(n)]
            self.assertEqual(lane_scan(values,width), scalar_scan(values))
            self.assertEqual(lane_sum(values,width), sum(values)&MASK)

    def test_search_matches_bisect(self):
        for n in range(5):
            for xs in itertools.combinations_with_replacement(range(-2,3),n):
                for key in range(-3,4):
                    self.assertEqual(lower_bound(xs,key),bisect_left(xs,key))
