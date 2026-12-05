"""Deterministic performance-engineering models, not timing measurements."""

from bisect import bisect_left
from itertools import accumulate
import sys

MASK = 2**32 - 1
SCAN_INPUT = [MASK, 2, 7, 1, 3, MASK, 5, 0, 1]


def span(predecessors, latencies):
    """Earliest finish in topological order, with unlimited issue resources."""
    ends = []
    for deps, cost in zip(predecessors, latencies, strict=True):
        if any(not 0 <= i < len(ends) for i in deps):
            raise ValueError("predecessor must be earlier in topological order")
        ends.append(cost + max((ends[i] for i in deps), default=0))
    return max(ends, default=0)


def effective_address(base, index, stride):
    return base + index * stride


def squares(values):
    table = {x: x*x for x in set(values)}
    return [table[x] for x in values]


def speedup(part, gain):
    return 1.0 / ((1.0 - part) + part/gain)


def sqrt_newton(a):
    if not 0 <= a <= 1e100:
        raise ValueError("demo requires 0 <= a <= 1e100")
    if a == 0:
        return 0.0
    # Convert to m*2**e to keep the initial guess near the result.
    from math import frexp, ldexp
    _, e = frexp(a)
    guess = ldexp(1.0, e//2)
    for _ in range(20):
        nxt = (guess + a/guess) * 0.5
        if abs(nxt-guess) <= 1e-15*nxt:
            return nxt
        guess = nxt
    return guess


def modpow(base, exp, modulus):
    if modulus <= 0 or exp < 0:
        raise ValueError("positive modulus and nonnegative exponent required")
    out = 1 % modulus
    base %= modulus
    while exp:
        if exp & 1:
            out = (out * base) % modulus
        base = (base * base) % modulus
        exp >>= 1
    return out


def misses(trace, block, sets, ways):
    if min(block, sets, ways) <= 0:
        raise ValueError("cache dimensions must be positive")
    cache = [[] for _ in range(sets)]
    count = 0
    for address in trace:
        line = address // block
        group = cache[line % sets]
        if line in group:
            group.remove(line)
        else:
            count += 1
            if len(group) == ways:
                group.pop(0)
        group.append(line)
    return count


def lane_sum(values, width):
    if width <= 0:
        raise ValueError("positive lane width required")
    lanes = [0] * width
    for i, x in enumerate(values):
        j = i % width
        lanes[j] = (lanes[j] + x) & MASK
    return sum(lanes) & MASK


def scalar_scan(values):
    return list(accumulate((x & MASK for x in values), lambda a,b: (a+b) & MASK))


def lane_scan(values, width):
    """Inclusive prefix sum modulo 2**32; partial final chunk is valid."""
    if width <= 0:
        raise ValueError("positive lane width required")
    carry, out = 0, []
    for start in range(0, len(values), width):
        chunk = [x & MASK for x in values[start:start+width]]
        distance = 1
        while distance < len(chunk):
            old = chunk
            chunk = [(x + old[i-distance]) & MASK if i >= distance else x
                     for i,x in enumerate(old)]
            distance *= 2
        out.extend((x + carry) & MASK for x in chunk)
        carry = out[-1]
    return out


def lower_bound(values, key):
    lo, hi = 0, len(values)
    while lo < hi:
        mid = lo + (hi-lo)//2
        if values[mid] < key:
            lo = mid + 1
        else:
            hi = mid
    return lo


def demo(n):
    if n == 1:
        chains = [() if i < 4 else (i-4,) for i in range(16)]
        return [len(chains), span(chains,[1]*len(chains))]
    if n == 2:
        return [effective_address(1000,6,4)]
    if n == 3:
        one = [()] + [(i-1,) for i in range(1,16)]
        four = [() if i < 4 else (i-4,) for i in range(16)]
        return [span(one,[1]*16), span(four,[1]*16)]
    if n == 4:
        return squares([3,5,7])
    if n == 5:
        return [round(speedup(.1,2)*1000)]
    if n == 6:
        return [f"{sqrt_newton(2):.6f}"]
    if n == 7:
        return [modpow(7,13,19)]
    if n == 8:
        return [misses(order,4,1,1) for order in (range(8),[0,4,1,5,2,6,3,7])]
    if n == 9:
        return [misses([0,16]*3,4,sets,ways) for sets,ways in ((4,1),(1,4))]
    if n == 10:
        return [lane_sum(range(1,9), 3)]
    if n == 11:
        output = lane_scan(SCAN_INPUT,4)
        assert output == scalar_scan(SCAN_INPUT)
        return output
    if n == 12:
        xs = [1,3,3,7]
        out = [lower_bound(xs,key) for key in (3,9)]
        assert out == [bisect_left(xs,key) for key in (3,9)]
        return out
    raise ValueError("chapter must be between 1 and 12")


if __name__ == "__main__":
    for n in (map(int, sys.argv[1:]) if len(sys.argv) > 1 else range(1,13)):
        print(f"{n:02}", *demo(n))
