// One record per call, shared between the bench and everything it starts.
#include <stdint.h>
#include <stdatomic.h>
#define MAXR 20000
struct rec { uint64_t t0, t1; uint32_t tid; int32_t fd; int32_t ret; char role; char call[11]; };
struct trace { _Atomic uint32_t n; _Atomic uint32_t on; struct rec r[MAXR]; };
