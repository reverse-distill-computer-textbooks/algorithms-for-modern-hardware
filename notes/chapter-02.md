# Instruction-level parallelism

## Learning objective

Understand dependency chains and independent accumulators.

## Concept and reasoning

Latency is the delay from input readiness to output readiness; throughput is the number of operations accepted per unit time. A sum through one accumulator depends on its previous result. Multiple independent accumulators allow an out-of-order CPU to overlap operations. Floating-point reassociation may change rounding.

## Why this exists, when to use it, and alternatives

Use independent accumulators for associative reductions when the numerical contract permits it. A compiler may already unroll and vectorize loops. Prefer the simple loop until profiling proves that the dependency chain matters.

## Original worked code example

~~~cpp
#include <cstdint>
#include <cstddef>
uint64_t sum2(const uint64_t* a,std::size_t n){
    uint64_t x=0,y=0; std::size_t i=0;
    for(;i+1<n;i+=2){x+=a[i];y+=a[i+1];}
    if(i<n)x+=a[i];
    return x+y;
}
~~~

Trace the inputs, intermediate states and output by hand. Assertions, where present, describe expected behavior; they are not a report of a completed test run.

## Exam practice

**Question:** If add latency is four cycles but throughput one per cycle, how many independent chains can hide latency ideally?

**Answer:** Four, assuming sufficient issue resources and no other bottleneck.

## Further reading

[Book reference and table of contents](https://en.algorithmica.org/hpc/).
