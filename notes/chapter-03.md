# Cache locality and data layouts

## Learning objective

Arrange data for the operations that consume it.

## Concept and reasoning

An array of structures keeps attributes of one object together; a structure of arrays keeps values of one attribute contiguous. If only one field is scanned, structure of arrays can reduce bandwidth consumption and make vector loads easier. If every field is accessed together, array of structures can be natural.

## Why this exists, when to use it, and alternatives

Use SoA for column-like processing and SIMD-friendly kernels. Use AoS for object-centric access and simple interfaces. Alignment, padding and memory overhead matter, so choose using a measured access pattern.

## Original worked code example

~~~cpp
#include <vector>
struct Particles {
    std::vector<float> x,y,vx,vy;
};
void advance(Particles& p,float dt){
    for(std::size_t i=0;i<p.x.size();++i)
        p.x[i]+=p.vx[i]*dt;
}
~~~

Trace the inputs, intermediate states and output by hand. Assertions, where present, describe expected behavior; they are not a report of a completed test run.

## Exam practice

**Question:** Which fields does the loop need to load?

**Answer:** Only x and vx; y and vy need not occupy the same cache lines.

## Further reading

[Book reference and table of contents](https://en.algorithmica.org/hpc/).
