# Vector lanes and tail handling

## Learning objective

Express elementwise operations without out-of-bounds accesses.

## Concept and reasoning

SIMD executes the same operation on multiple lanes. Vector width changes by ISA, and not all operations have vector equivalents. Handle leftover elements when length is not divisible by the lane count. A vector reduction requires combining lanes, whereas elementwise addition does not.

## Why this exists, when to use it, and alternatives

Use vectorization for regular data-parallel loops with predictable memory access. Irregular gather, branches and small arrays may reduce benefit. Prefer auto-vectorization or portable abstractions unless explicit intrinsics are warranted.

## Original worked code example

~~~cpp
#include <cstddef>
void add(const float* a,const float* b,float* c,std::size_t n){
    for(std::size_t i=0;i<n;++i)c[i]=a[i]+b[i];
}
// Compile with optimization and inspect vectorization reports.
// Assume nonoverlapping arrays for straightforward vectorization.
~~~

Trace the inputs, intermediate states and output by hand. Assertions, where present, describe expected behavior; they are not a report of a completed test run.

## Exam practice

**Question:** Why does pointer aliasing affect vectorization?

**Answer:** Writes to c may change later reads through a or b, so the compiler may need a runtime alias check or a proof of independence.

## Further reading

[Book reference and table of contents](https://en.algorithmica.org/hpc/).
