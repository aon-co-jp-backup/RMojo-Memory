#include <cstdint>
#include <iostream>
#include "../../include/rmojo_memory.h"
int main() {
    const int64_t a = rmem_alloc(8), b = rmem_alloc(8);
    if (a < 0 || b < 0) return 1;
    if (rmem_memset(a, 0, 65, 8) < 0 || rmem_memcpy(b, 0, a, 0, 8) < 0) return 2;
    if (rmem_memmove(b, 1, b, 0, 7) < 0 || rmem_get(b, 1) != 65) return 3;
    std::cout << rmem_memcmp(a, 0, b, 0, 8) << '\n';
    rmem_free(b);
    rmem_free(a);
}
