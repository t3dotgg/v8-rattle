// Copyright 2025 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/memcopy.h

use crate::lib::atomic::{MEMORY_ORDER_RELAXED, atomic_ref};
#[cfg(feature = "unittests")]
use crate::test_::unittests::copies::src::base::memcopy::{relaxed_memset_i32, relaxed_memset_u16, relaxed_memset_u8};

/// Copy memory area to disjoint memory area.
#[inline(always)]
pub unsafe fn mem_copy(dest: *mut rt::c_void, src: *const rt::c_void, size: usize) {
    // Fast path for small sizes. The compiler will expand the `memcpy()` for
    // small fixed sizes to a sequence of move instructions. This avoids the
    // overhead of the general `memcpy()` function.
    match size {
        0 => {}
        1 => {
            rt::memcpy_inline(dest, src, 1usize);
        }
        2 => {
            rt::memcpy_inline(dest, src, 2usize);
        }
        3 => {
            rt::memcpy_inline(dest, src, 3usize);
        }
        4 => {
            rt::memcpy_inline(dest, src, 4usize);
        }
        5 => {
            rt::memcpy_inline(dest, src, 5usize);
        }
        6 => {
            rt::memcpy_inline(dest, src, 6usize);
        }
        7 => {
            rt::memcpy_inline(dest, src, 7usize);
        }
        8 => {
            rt::memcpy_inline(dest, src, 8usize);
        }
        9 => {
            rt::memcpy_inline(dest, src, 9usize);
        }
        10 => {
            rt::memcpy_inline(dest, src, 10usize);
        }
        11 => {
            rt::memcpy_inline(dest, src, 11usize);
        }
        12 => {
            rt::memcpy_inline(dest, src, 12usize);
        }
        13 => {
            rt::memcpy_inline(dest, src, 13usize);
        }
        14 => {
            rt::memcpy_inline(dest, src, 14usize);
        }
        15 => {
            rt::memcpy_inline(dest, src, 15usize);
        }
        16 => {
            rt::memcpy_inline(dest, src, 16usize);
        }
        _ => {
            rt::memcpy(dest, src, size);
        }
    }
}

#[inline(always)]
pub unsafe fn mem_move(dest: *mut rt::c_void, src: *const rt::c_void, size: usize) {
    // Fast path for small sizes. The compiler will expand the `memmove()` for
    // small fixed sizes to a sequence of move instructions. This avoids the
    // overhead of the general `memmove()` function.
    match size {
        0 => {}
        1 => {
            rt::memmove_inline(dest, src, 1usize);
        }
        2 => {
            rt::memmove_inline(dest, src, 2usize);
        }
        3 => {
            rt::memmove_inline(dest, src, 3usize);
        }
        4 => {
            rt::memmove_inline(dest, src, 4usize);
        }
        5 => {
            rt::memmove_inline(dest, src, 5usize);
        }
        6 => {
            rt::memmove_inline(dest, src, 6usize);
        }
        7 => {
            rt::memmove_inline(dest, src, 7usize);
        }
        8 => {
            rt::memmove_inline(dest, src, 8usize);
        }
        9 => {
            rt::memmove_inline(dest, src, 9usize);
        }
        10 => {
            rt::memmove_inline(dest, src, 10usize);
        }
        11 => {
            rt::memmove_inline(dest, src, 11usize);
        }
        12 => {
            rt::memmove_inline(dest, src, 12usize);
        }
        13 => {
            rt::memmove_inline(dest, src, 13usize);
        }
        14 => {
            rt::memmove_inline(dest, src, 14usize);
        }
        15 => {
            rt::memmove_inline(dest, src, 15usize);
        }
        16 => {
            rt::memmove_inline(dest, src, 16usize);
        }
        _ => {
            rt::memmove(dest, src, size);
        }
    }
}

/// Helper to replicate an integral `value` across all bytes of a uintptr_t word.
#[inline]
pub unsafe fn replicate_value_word(value: u32) -> usize {
    let multiplier: usize = usize::MAX / u32::MAX as usize;
    value as usize * multiplier
}

pub trait RelaxedMemset<T>: Sized {
    unsafe fn relaxed_memset(destination: Self, value: T, count: usize);
}

/// Fills `destination` with `count` `value`s.
#[inline(always)]
pub unsafe fn relaxed_memset(mut destination: *mut u32, value: u32, mut count: usize) {
    let elements_per_word: usize = size_of::<usize>() / size_of::<u32>();
    // Prologue: store elements until `destination` is word-aligned.
    while destination as usize % size_of::<usize>() != 0 && count > 0 {
        atomic_ref::<u32>::new::<4>(destination).base.store(value, MEMORY_ORDER_RELAXED);
        destination = destination.add(1);
        count -= 1;
    }
    // Main loop: store word-sized chunks using may_alias attribute and
    // __atomic_store_n.
    let word_val = replicate_value_word(value);
    let word_dest = destination as *mut usize;
    let words = count / elements_per_word;
    for w in 0..words {
        rt::atomic_store(word_dest.add(w), word_val, 0i32);
    }
    destination = destination.add(words * elements_per_word);
    count = count.wrapping_sub(words * elements_per_word);
    // Epilogue: store remaining trailing elements.
    while count > 0 {
        atomic_ref::<u32>::new::<4>(destination).base.store(value, MEMORY_ORDER_RELAXED);
        destination = destination.add(1);
        count -= 1;
    }
}

#[cfg(feature = "unittests")]
impl RelaxedMemset<i32> for *mut i32 {
    #[inline(always)]
    unsafe fn relaxed_memset(destination: Self, value: i32, count: usize) {
        relaxed_memset_i32(destination, value, count)
    }
}

#[cfg(feature = "unittests")]
impl RelaxedMemset<u8> for *mut u8 {
    #[inline(always)]
    unsafe fn relaxed_memset(destination: Self, value: u8, count: usize) {
        relaxed_memset_u8(destination, value, count)
    }
}

#[cfg(feature = "unittests")]
impl RelaxedMemset<u16> for *mut u16 {
    #[inline(always)]
    unsafe fn relaxed_memset(destination: Self, value: u16, count: usize) {
        relaxed_memset_u16(destination, value, count)
    }
}
