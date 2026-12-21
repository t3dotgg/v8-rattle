// Copyright 2025 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/memcopy.h

use crate::lib::atomic::{IsSufficientlyAligned, MEMORY_ORDER_RELAXED, __atomic_ref_base, atomic_ref, memory_order};
#[cfg(feature = "unittests")]
use crate::test_::unittests::copies::src::base::memcopy::{
    replicate_value_word_i32, replicate_value_word_i8, replicate_value_word_u16, replicate_value_word_u8,
};
use rt::{Place as _, Ptr, Text as _};

/// Copy memory area to disjoint memory area.
#[inline(always)]
pub unsafe fn mem_copy(dest: Ptr<rt::c_void>, src: Ptr<rt::c_void>, size: usize) {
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
pub unsafe fn mem_move(dest: Ptr<rt::c_void>, src: Ptr<rt::c_void>, size: usize) {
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
    (value as usize).wrapping_mul(multiplier)
}

#[cfg(feature = "unittests")]
rt::forward!(i32 as ReplicateValueWord: replicate_value_word(value: Self) -> usize = replicate_value_word_i32);
#[cfg(feature = "unittests")]
rt::forward!(i8 as ReplicateValueWord: replicate_value_word(value: Self) -> usize = replicate_value_word_i8);
#[cfg(feature = "unittests")]
rt::forward!(u8 as ReplicateValueWord: replicate_value_word(value: Self) -> usize = replicate_value_word_u8);
rt::forward!(u32 as ReplicateValueWord: replicate_value_word(value: Self) -> usize = replicate_value_word);
#[cfg(feature = "unittests")]
rt::forward!(u16 as ReplicateValueWord: replicate_value_word(value: Self) -> usize = replicate_value_word_u16);

pub trait ReplicateValueWord: Sized {
    unsafe fn replicate_value_word(value: Self) -> usize;
}

/// Fills `destination` with `count` `value`s.
#[inline(always)]
pub unsafe fn relaxed_memset<T: Copy, const N: usize>(mut destination: Ptr<T>, value: T, mut count: usize)
where
    __atomic_ref_base<T>: Store<T>,
    *mut T: IsSufficientlyAligned<N>,
    T: ReplicateValueWord,
{
    let elements_per_word: usize = size_of::<usize>() / size_of::<T>();
    // Prologue: store elements until `destination` is word-aligned.
    while destination.raw() as usize % size_of::<usize>() != 0 && count > 0 {
        <__atomic_ref_base<T> as Store<T>>::store(
            atomic_ref::<T>::new::<N>(destination).base,
            value,
            MEMORY_ORDER_RELAXED,
        );
        destination = destination.add(1);
        count -= 1;
    }
    // Main loop: store word-sized chunks using may_alias attribute and
    // __atomic_store_n.
    let word_val = <T as ReplicateValueWord>::replicate_value_word(value);
    let word_dest = destination.cast::<usize>();
    let words = count / elements_per_word;
    for w in 0..words {
        rt::atomic_store(word_dest.add(w), word_val, 0i32);
    }
    destination = destination.add(words.wrapping_mul(elements_per_word));
    count = count.wrapping_sub(words.wrapping_mul(elements_per_word));
    // Epilogue: store remaining trailing elements.
    while count > 0 {
        <__atomic_ref_base<T> as Store<T>>::store(
            atomic_ref::<T>::new::<N>(destination).base,
            value,
            MEMORY_ORDER_RELAXED,
        );
        destination = destination.add(1);
        count -= 1;
    }
}

pub trait Store<_Tp>: Sized {
    unsafe fn store(this: Self, __desired: _Tp, __order: memory_order);
}
