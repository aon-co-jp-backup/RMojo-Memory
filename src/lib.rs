//! Integer handles only. No caller address is ever dereferenced.
//! Negative errors: -2 handle/state, -3 bounds, -4 overlap, -5 capacity.
pub mod bytes;
use std::{
    collections::HashMap,
    ops::Range,
    sync::{LazyLock, Mutex},
};

const MAX: usize = 20_000_000;
#[derive(Default)]
struct Store {
    buffers: HashMap<i64, Vec<u8>>,
    next: i64,
    used: usize,
}
static STORE: LazyLock<Mutex<Store>> = LazyLock::new(Mutex::default);
fn run(f: impl FnOnce(&mut Store) -> Result<i64, i64>) -> i64 {
    match STORE.lock() {
        Ok(mut store) => f(&mut store).unwrap_or_else(|e| e),
        Err(_) => -2,
    }
}
fn number(x: i64) -> Result<usize, i64> {
    usize::try_from(x).map_err(|_| -3i64)
}
fn span(len: usize, offset: i64, n: i64) -> Result<Range<usize>, i64> {
    let start = number(offset)?;
    let end = start
        .checked_add(number(n)?)
        .filter(|end| *end <= len)
        .ok_or(-3i64)?;
    Ok(start..end)
}
#[no_mangle]
pub extern "C" fn rmem_alloc(n: i64) -> i64 {
    run(|s| {
        let n = number(n)?;
        if n > MAX || n > 64 * 1024 * 1024 - s.used || s.buffers.len() >= 4096 {
            return Err(-5);
        }
        let id = s.next.checked_add(1).ok_or(-5i64)?;
        let mut buf = Vec::new();
        buf.try_reserve_exact(n).map_err(|_| -5i64)?;
        s.buffers.try_reserve(1).map_err(|_| -5i64)?;
        buf.resize(n, 0);
        s.buffers.insert(id, buf);
        s.next = id;
        s.used += n;
        Ok(id)
    })
}
#[no_mangle]
pub extern "C" fn rmem_free(id: i64) -> i64 {
    run(|s| {
        s.used -= s.buffers.remove(&id).ok_or(-2i64)?.len();
        Ok(0)
    })
}
#[no_mangle]
pub extern "C" fn rmem_memset(id: i64, i: i64, v: i64, n: i64) -> i64 {
    run(|s| {
        let b = s.buffers.get_mut(&id).ok_or(-2i64)?;
        let r = span(b.len(), i, n)?;
        bytes::fill(&mut b[r], u8::try_from(v).map_err(|_| -3i64)?);
        Ok(0)
    })
}
fn transfer(a: i64, i: i64, b: i64, j: i64, n: i64, overlap: bool) -> i64 {
    run(|s| {
        let dst = span(s.buffers.get(&a).ok_or(-2i64)?.len(), i, n)?;
        let src = span(s.buffers.get(&b).ok_or(-2i64)?.len(), j, n)?;
        if a == b {
            if !bytes::move_bytes(s.buffers.get_mut(&a).ok_or(-2i64)?, dst.start, src, overlap) {
                return Err(-4);
            }
        } else {
            let [Some(x), Some(y)] = s.buffers.get_disjoint_mut([&a, &b]) else {
                return Err(-2);
            };
            if !bytes::copy(&mut x[dst], &y[src]) {
                return Err(-3);
            }
        }
        Ok(0)
    })
}
#[no_mangle]
pub extern "C" fn rmem_memcpy(a: i64, i: i64, b: i64, j: i64, n: i64) -> i64 {
    transfer(a, i, b, j, n, false)
}
#[no_mangle]
pub extern "C" fn rmem_memmove(a: i64, i: i64, b: i64, j: i64, n: i64) -> i64 {
    transfer(a, i, b, j, n, true)
}
#[no_mangle]
pub extern "C" fn rmem_memcmp(a: i64, i: i64, b: i64, j: i64, n: i64) -> i64 {
    run(|s| {
        let x = s.buffers.get(&a).ok_or(-2i64)?;
        let y = s.buffers.get(&b).ok_or(-2i64)?;
        Ok(bytes::compare(
            &x[span(x.len(), i, n)?],
            &y[span(y.len(), j, n)?],
        ))
    })
}
#[no_mangle]
pub extern "C" fn rmem_get(id: i64, i: i64) -> i64 {
    run(|s| {
        s.buffers
            .get(&id)
            .ok_or(-2i64)?
            .get(number(i)?)
            .copied()
            .map(i64::from)
            .ok_or(-3)
    })
}
#[no_mangle]
pub extern "C" fn rmem_write_u32_le(id: i64, offset: i64, value: i64) -> i64 {
    run(|s| {
        let value = u32::try_from(value).map_err(|_| -3i64)?;
        let b = s.buffers.get_mut(&id).ok_or(-2i64)?;
        let r = span(b.len(), offset, 4)?;
        b[r].copy_from_slice(&value.to_le_bytes());
        Ok(0)
    })
}
#[no_mangle]
pub extern "C" fn rmem_read_u32_le(id: i64, offset: i64) -> i64 {
    run(|s| {
        let b = s.buffers.get(&id).ok_or(-2i64)?;
        let r = span(b.len(), offset, 4)?;
        let bytes: [u8; 4] = b[r].try_into().map_err(|_| -3i64)?;
        Ok(i64::from(u32::from_le_bytes(bytes)))
    })
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn lifecycle() {
        let a = rmem_alloc(4);
        let b = rmem_alloc(4);
        assert!(a > 0 && b > 0 && a != b);
        assert_eq!(rmem_memset(a, 0, 255, 2), 0);
        assert_eq!(rmem_memcpy(b, 0, a, 0, 4), 0);
        assert_eq!(rmem_memcmp(a, 0, b, 0, 4), 0);
        assert_eq!(rmem_memcpy(b, 1, b, 0, 3), -4);
        assert_eq!(rmem_get(b, 2), 0);
        assert_eq!(rmem_memmove(b, 1, b, 0, 3), 0);
        assert_eq!(rmem_get(b, 2), 255);
        assert_eq!(rmem_memcmp(a, 0, b, 0, 4), -1);
        assert_eq!(rmem_memcmp(b, 0, a, 0, 4), 1);
        assert_eq!(rmem_memmove(b, 0, b, 1, 3), 0);
        assert_eq!(rmem_memset(a, 0, 256, 2), -3);
        assert_eq!(rmem_write_u32_le(a, 4, 0x12345678), -3);
        assert_eq!(rmem_write_u32_le(a, 0, 0x12345678), 0);
        assert_eq!(rmem_read_u32_le(a, 0), 0x12345678);
        assert_eq!(rmem_read_u32_le(a, 5), -3);
        assert_eq!(rmem_memcpy(a, 0, b, i64::MAX, 3), -3);
        assert_eq!(rmem_memcpy(a, 4, a, 4, 0), 0);
        assert_eq!(rmem_free(a), 0);
        assert_eq!(rmem_free(a), -2);
        assert_eq!(rmem_get(a, 0), -2);
        assert_eq!(rmem_free(b), 0);
        assert_eq!(rmem_alloc(-1), -3);
        assert_eq!(rmem_alloc(20000001), -5);
    }
}
