<?php
$ffi = FFI::cdef(<<<'C'
int64_t rmem_alloc(int64_t size);
int64_t rmem_free(int64_t handle);
int64_t rmem_get(int64_t handle, int64_t offset);
int64_t rmem_memset(int64_t handle, int64_t offset, int64_t value, int64_t count);
C, getenv('RMEM_LIBRARY') ?: 'librmojo_memory.so');
$h = $ffi->rmem_alloc(8);
if ($h < 0) throw new RuntimeException("alloc failed: $h");
try {
    $status = $ffi->rmem_memset($h, 0, 65, 8);
    if ($status < 0) throw new RuntimeException("memset failed: $status");
    echo $ffi->rmem_get($h, 0), PHP_EOL;
} finally {
    $ffi->rmem_free($h);
}
