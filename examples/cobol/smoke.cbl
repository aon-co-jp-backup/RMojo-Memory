       >>SOURCE FORMAT FREE
identification division.
program-id. rmem-smoke.
data division.
working-storage section.
01 HANDLE-ID pic s9(18) comp-5.
01 RESULT-ID pic s9(18) comp-5.
procedure division.
    call "rmem_alloc" using by value 8 returning HANDLE-ID
    if HANDLE-ID < 0 stop run returning 1 end-if
    call "rmem_memset" using by value HANDLE-ID by value 0
        by value 65 by value 8 returning RESULT-ID
    if RESULT-ID < 0 stop run returning 2 end-if
    call "rmem_get" using by value HANDLE-ID by value 0 returning RESULT-ID
    display RESULT-ID
    call "rmem_free" using by value HANDLE-ID returning RESULT-ID
    stop run returning 0.
