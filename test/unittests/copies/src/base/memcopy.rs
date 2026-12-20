// Copyright 2025 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/memcopy.h

use crate::lib::atomic::{MEMORY_ORDER_RELAXED, atomic_ref};

/// Helper to replicate an integral `value` across all bytes of a uintptr_t word.
#[inline]
pub unsafe fn replicate_value_word_i32(value: i32) -> usize {
    let multiplier: usize = usize::MAX / u32::MAX as usize;
    value as u32 as usize * multiplier
}

#[inline]
pub unsafe fn replicate_value_word_i8(value: i8) -> usize {
    let multiplier: usize = usize::MAX / u8::MAX as usize;
    value as u8 as usize * multiplier
}

#[inline]
pub unsafe fn replicate_value_word_u8(value: u8) -> usize {
    let multiplier: usize = usize::MAX / u8::MAX as usize;
    value as usize * multiplier
}

#[inline]
pub unsafe fn replicate_value_word_u16(value: u16) -> usize {
    let multiplier: usize = usize::MAX / u16::MAX as usize;
    value as usize * multiplier
}

/// Fills `destination` with `count` `value`s.
#[inline(always)]
pub unsafe fn relaxed_memset_i32(mut destination: *mut i32, value: i32, mut count: usize) {
    let elements_per_word: usize = size_of::<usize>() / size_of::<i32>();
    // Prologue: store elements until `destination` is word-aligned.
    while destination as usize % size_of::<usize>() != 0 && count > 0 {
        atomic_ref::<i32>::new::<4>(destination).base.store(value, MEMORY_ORDER_RELAXED);
        destination = destination.add(1);
        count -= 1;
    }
    // Main loop: store word-sized chunks using may_alias attribute and
    // __atomic_store_n.
    let word_val = replicate_value_word_i32(value);
    let word_dest = destination as *mut usize;
    let words = count / elements_per_word;
    for w in 0..words {
        rt::atomic_store(word_dest.add(w), word_val, 0i32);
    }
    destination = destination.add(words * elements_per_word);
    count = count.wrapping_sub(words * elements_per_word);
    // Epilogue: store remaining trailing elements.
    while count > 0 {
        atomic_ref::<i32>::new::<4>(destination).base.store(value, MEMORY_ORDER_RELAXED);
        destination = destination.add(1);
        count -= 1;
    }
}

#[inline(always)]
pub unsafe fn relaxed_memset_i8(mut destination: *mut i8, value: i8, mut count: usize) {
    let elements_per_word: usize = size_of::<usize>() / size_of::<i8>();
    // Prologue: store elements until `destination` is word-aligned.
    while destination as usize % size_of::<usize>() != 0 && count > 0 {
        atomic_ref::<i8>::new::<1>(destination).base.store(value, MEMORY_ORDER_RELAXED);
        destination = destination.add(1);
        count -= 1;
    }
    // Main loop: store word-sized chunks using may_alias attribute and
    // __atomic_store_n.
    let word_val = replicate_value_word_i8(value);
    let word_dest = destination as *mut usize;
    let words = count / elements_per_word;
    for w in 0..words {
        rt::atomic_store(word_dest.add(w), word_val, 0i32);
    }
    destination = destination.add(words * elements_per_word);
    count = count.wrapping_sub(words * elements_per_word);
    // Epilogue: store remaining trailing elements.
    while count > 0 {
        atomic_ref::<i8>::new::<1>(destination).base.store(value, MEMORY_ORDER_RELAXED);
        destination = destination.add(1);
        count -= 1;
    }
}

#[inline(always)]
pub unsafe fn relaxed_memset_u8(mut destination: *mut u8, value: u8, mut count: usize) {
    let elements_per_word: usize = size_of::<usize>() / size_of::<u8>();
    // Prologue: store elements until `destination` is word-aligned.
    while destination as usize % size_of::<usize>() != 0 && count > 0 {
        atomic_ref::<u8>::new::<1>(destination).base.store(value, MEMORY_ORDER_RELAXED);
        destination = destination.add(1);
        count -= 1;
    }
    // Main loop: store word-sized chunks using may_alias attribute and
    // __atomic_store_n.
    let word_val = replicate_value_word_u8(value);
    let word_dest = destination as *mut usize;
    let words = count / elements_per_word;
    for w in 0..words {
        rt::atomic_store(word_dest.add(w), word_val, 0i32);
    }
    destination = destination.add(words * elements_per_word);
    count = count.wrapping_sub(words * elements_per_word);
    // Epilogue: store remaining trailing elements.
    while count > 0 {
        atomic_ref::<u8>::new::<1>(destination).base.store(value, MEMORY_ORDER_RELAXED);
        destination = destination.add(1);
        count -= 1;
    }
}

#[inline(always)]
pub unsafe fn relaxed_memset_usize(destination: *mut usize, value: usize, count: usize) {
    for i in 0..count {
        atomic_ref::<usize>::new::<8>(destination.add(i)).base.store(value, MEMORY_ORDER_RELAXED);
    }
}

#[inline(always)]
pub unsafe fn relaxed_memset_u16(mut destination: *mut u16, value: u16, mut count: usize) {
    let elements_per_word: usize = size_of::<usize>() / size_of::<u16>();
    // Prologue: store elements until `destination` is word-aligned.
    while destination as usize % size_of::<usize>() != 0 && count > 0 {
        atomic_ref::<u16>::new::<2>(destination).base.store(value, MEMORY_ORDER_RELAXED);
        destination = destination.add(1);
        count -= 1;
    }
    // Main loop: store word-sized chunks using may_alias attribute and
    // __atomic_store_n.
    let word_val = replicate_value_word_u16(value);
    let word_dest = destination as *mut usize;
    let words = count / elements_per_word;
    for w in 0..words {
        rt::atomic_store(word_dest.add(w), word_val, 0i32);
    }
    destination = destination.add(words * elements_per_word);
    count = count.wrapping_sub(words * elements_per_word);
    // Epilogue: store remaining trailing elements.
    while count > 0 {
        atomic_ref::<u16>::new::<2>(destination).base.store(value, MEMORY_ORDER_RELAXED);
        destination = destination.add(1);
        count -= 1;
    }
}
