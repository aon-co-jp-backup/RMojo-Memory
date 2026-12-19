#ifndef RMOJO_MEMORY_H
#define RMOJO_MEMORY_H
#include <stdint.h>
#ifdef __cplusplus
extern "C" {
#endif
int64_t rmem_alloc(int64_t size);
int64_t rmem_free(int64_t handle);
int64_t rmem_get(int64_t handle, int64_t offset);
int64_t rmem_write_u32_le(int64_t handle, int64_t offset, int64_t value);
int64_t rmem_read_u32_le(int64_t handle, int64_t offset);
int64_t rmem_memset(int64_t handle, int64_t offset, int64_t value, int64_t count);
int64_t rmem_memcpy(int64_t dst, int64_t dst_offset, int64_t src, int64_t src_offset, int64_t count);
int64_t rmem_memmove(int64_t dst, int64_t dst_offset, int64_t src, int64_t src_offset, int64_t count);
int64_t rmem_memcmp(int64_t a, int64_t a_offset, int64_t b, int64_t b_offset, int64_t count);
#ifdef __cplusplus
}
#endif
#endif
