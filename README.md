# Algorithms for Modern Hardware — Sergey Slotin (living online draft)

Independent, original study guide for upper-level computer science students. This is a **starter companion**, not a complete chapter-by-chapter replacement for the source book.

## Read online

https://reverse-distill-computer-textbooks.github.io/algorithms-for-modern-hardware/ (requires GitHub Pages to be enabled).

Open Settings → Pages → Deploy from a branch → main / (root) → Save. If Pages is already enabled, no change is required. To run locally: `python3 -m http.server 8000` and visit http://localhost:8000. The reader uses CDN-hosted Markdown rendering, sanitization and syntax highlighting; internet access is needed for these libraries. Search matches words across all chapter text; chapter links are shareable.

## Study approach

Read the concept, why/when and tradeoffs; run the original examples; answer the exam question before reading its solution. Python examples use Python 3.10+; C++ examples are snippets for C++17 or CUDA where indicated, not standalone executables. Examples have not been executed as part of this commit. Check the official reference for the book's chapter sequence and fuller coverage.

- [Measurement and machine models](notes/chapter-01.md)
- [Instruction-level parallelism](notes/chapter-02.md)
- [Cache locality and data layouts](notes/chapter-03.md)
- [Vector lanes and tail handling](notes/chapter-04.md)
- [Roofline reasoning and blocking](notes/chapter-05.md)
- [Edition history and further study](notes/edition-history.md)

## Reference

[Official book or author page](https://en.algorithmica.org/hpc/). The guide uses its own instructional organization, examples and wording. No book text or illustrations are reproduced. Existing repository license retained.
