#include "bench.h"
extern "C" int measure(int, int, void (*)(int, int));
#include "ViewContent.g.h"
int main() { return measure(boardWidth, boardHeight, bench_batch); }
