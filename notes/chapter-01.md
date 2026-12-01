# Measurement and machine models

## Learning objective

Find the real bottleneck before optimizing.

## Concept and reasoning

Big-O describes growth but ignores instruction throughput, latency, cache behavior and vector width. Benchmark the same input and check output equivalence before comparing. Warm caches may characterize repeated use; cold runs characterize first use. Report compiler, flags, CPU, dataset and variability.

## Why this exists, when to use it, and alternatives

Use microbenchmarks to isolate a hypothesis, then end-to-end benchmarks to confirm relevance. Unlike wall-clock comparisons of different algorithms on different inputs, controlled tests allow causal interpretation.

## Original worked code example

~~~python
from time import perf_counter_ns
from statistics import median
def bench(f,repeat=11):
    samples=[]
    for _ in range(repeat):
        start=perf_counter_ns(); f()
        samples.append(perf_counter_ns()-start)
    return median(samples)
assert sum(range(10))==45
~~~

Trace the inputs, intermediate states and output by hand. Assertions, where present, describe expected behavior; they are not a report of a completed test run.

## Exam practice

**Question:** Why might a tiny benchmark mispredict a large workload?

**Answer:** The small working set fits in cache; large inputs may become limited by memory bandwidth.

## Further reading

[Book reference and table of contents](https://en.algorithmica.org/hpc/).
