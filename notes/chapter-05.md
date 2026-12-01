# Roofline reasoning and blocking

## Learning objective

Estimate the limit imposed by compute and bandwidth.

## Concept and reasoning

Arithmetic intensity is operations per byte moved at a chosen memory level. The roofline bound is min(peak compute rate, bandwidth times intensity). Blocking matrix multiplication increases reuse of loaded operands, potentially raising intensity. It does not reduce the mathematical O(n^3) multiply-add count.

## Why this exists, when to use it, and alternatives

Use roofline reasoning to choose between bandwidth optimizations and compute optimizations. Unlike blind unrolling, it predicts when more arithmetic throughput cannot help a streaming workload.

## Original worked code example

~~~python
def roofline(peak_gflops,bandwidth_gbs,intensity):
    return min(peak_gflops,bandwidth_gbs*intensity)
assert roofline(1000,50,2)==100
assert roofline(1000,50,30)==1000
~~~

Trace the inputs, intermediate states and output by hand. Assertions, where present, describe expected behavior; they are not a report of a completed test run.

## Exam practice

**Question:** If intensity doubles, does performance always double?

**Answer:** Only while bandwidth is limiting and other costs do not dominate; the compute ceiling eventually applies.

## Further reading

[Book reference and table of contents](https://en.algorithmica.org/hpc/).
