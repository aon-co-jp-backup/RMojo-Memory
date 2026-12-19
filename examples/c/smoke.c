#include <inttypes.h>
#include <stdio.h>
#include "../../include/rmojo_memory.h"
int main(void) {
    int64_t a = rmem_alloc(8), b = rmem_alloc(8);
    if (a < 0 || b < 0) return 1;
    if (rmem_memset(a, 0, 65, 8) < 0 || rmem_memcpy(b, 0, a, 0, 8) < 0) return 2;
    if (rmem_get(b, 0) != 65 || rmem_memcmp(a, 0, b, 0, 8) != 0) return 3;
    printf("%" PRId64 "\n", rmem_get(b, 0));
    rmem_free(b);
    rmem_free(a);
    return 0;
}
