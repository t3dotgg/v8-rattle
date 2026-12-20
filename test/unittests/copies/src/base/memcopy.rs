// Copyright 2025 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/memcopy.h

use crate::lib::__atomic::atomic_ref::{atomic_ref_i32, atomic_ref_u16, atomic_ref_u8, atomic_ref_usize};
use crate::lib::__atomic::memory_order::memory_order_relaxed;
use crate::test_::unittests::copies::lib::__atomic::atomic_ref::atomic_ref_i8;

// Helper to replicate an integral `value` across all bytes of a uintptr_t word.
#[inline]
pub unsafe fn ReplicateValueWord_i32(value: i32) -> usize {
    let kMultiplier: usize = usize::MAX / u32::MAX as usize;
    (value as u32 as usize).wrapping_mul(kMultiplier)
}

#[inline]
pub unsafe fn ReplicateValueWord_i8(value: i8) -> usize {
    let kMultiplier: usize = usize::MAX / u8::MAX as usize;
    (value as u8 as usize).wrapping_mul(kMultiplier)
}

#[inline]
pub unsafe fn ReplicateValueWord_u8(value: u8) -> usize {
    let kMultiplier: usize = usize::MAX / u8::MAX as usize;
    (value as usize).wrapping_mul(kMultiplier)
}

#[inline]
pub unsafe fn ReplicateValueWord_u16(value: u16) -> usize {
    let kMultiplier: usize = usize::MAX / u16::MAX as usize;
    (value as usize).wrapping_mul(kMultiplier)
}

// Fills `destination` with `count` `value`s.
#[inline(always)]
pub unsafe fn Relaxed_Memset_i32(mut destination: *mut i32, value: i32, mut count: usize) {
    let kElementsPerWord: usize = size_of::<usize>() / size_of::<i32>();
    // Prologue: store elements until `destination` is word-aligned.
    while destination as usize % size_of::<usize>() != 0 && count > 0 {
        atomic_ref_i32::new(destination).base.store(value, memory_order_relaxed);
        destination = destination.add(1);
        count = count.wrapping_sub(1);
    }
    // Main loop: store word-sized chunks using may_alias attribute and
    // __atomic_store_n.
    let word_val = ReplicateValueWord_i32(value);
    let word_dest = destination as *mut usize;
    let words: usize = count / kElementsPerWord;
    for w in 0..words {
        rt::atomic_store(word_dest.add(w), word_val, 0i32);
    }
    destination = destination.add(words.wrapping_mul(kElementsPerWord));
    count = count.wrapping_sub(words.wrapping_mul(kElementsPerWord));
    // Epilogue: store remaining trailing elements.
    while count > 0 {
        atomic_ref_i32::new(destination).base.store(value, memory_order_relaxed);
        destination = destination.add(1);
        count = count.wrapping_sub(1);
    }
}

#[inline(always)]
pub unsafe fn Relaxed_Memset_i8(mut destination: *mut i8, value: i8, mut count: usize) {
    let kElementsPerWord: usize = size_of::<usize>() / size_of::<i8>();
    // Prologue: store elements until `destination` is word-aligned.
    while destination as usize % size_of::<usize>() != 0 && count > 0 {
        atomic_ref_i8::new(destination).base.store(value, memory_order_relaxed);
        destination = destination.add(1);
        count = count.wrapping_sub(1);
    }
    // Main loop: store word-sized chunks using may_alias attribute and
    // __atomic_store_n.
    let word_val = ReplicateValueWord_i8(value);
    let word_dest = destination as *mut usize;
    let words: usize = count / kElementsPerWord;
    for w in 0..words {
        rt::atomic_store(word_dest.add(w), word_val, 0i32);
    }
    destination = destination.add(words.wrapping_mul(kElementsPerWord));
    count = count.wrapping_sub(words.wrapping_mul(kElementsPerWord));
    // Epilogue: store remaining trailing elements.
    while count > 0 {
        atomic_ref_i8::new(destination).base.store(value, memory_order_relaxed);
        destination = destination.add(1);
        count = count.wrapping_sub(1);
    }
}

#[inline(always)]
pub unsafe fn Relaxed_Memset_u8(mut destination: *mut u8, value: u8, mut count: usize) {
    let kElementsPerWord: usize = size_of::<usize>() / size_of::<u8>();
    // Prologue: store elements until `destination` is word-aligned.
    while destination as usize % size_of::<usize>() != 0 && count > 0 {
        atomic_ref_u8::new(destination).base.store(value, memory_order_relaxed);
        destination = destination.add(1);
        count = count.wrapping_sub(1);
    }
    // Main loop: store word-sized chunks using may_alias attribute and
    // __atomic_store_n.
    let word_val = ReplicateValueWord_u8(value);
    let word_dest = destination as *mut usize;
    let words: usize = count / kElementsPerWord;
    for w in 0..words {
        rt::atomic_store(word_dest.add(w), word_val, 0i32);
    }
    destination = destination.add(words.wrapping_mul(kElementsPerWord));
    count = count.wrapping_sub(words.wrapping_mul(kElementsPerWord));
    // Epilogue: store remaining trailing elements.
    while count > 0 {
        atomic_ref_u8::new(destination).base.store(value, memory_order_relaxed);
        destination = destination.add(1);
        count = count.wrapping_sub(1);
    }
}

#[inline(always)]
pub unsafe fn Relaxed_Memset_usize(destination: *mut usize, value: usize, count: usize) {
    for i in 0..count {
        atomic_ref_usize::new(destination.add(i)).base.store(value, memory_order_relaxed);
    }
}

#[inline(always)]
pub unsafe fn Relaxed_Memset_u16(mut destination: *mut u16, value: u16, mut count: usize) {
    let kElementsPerWord: usize = size_of::<usize>() / size_of::<u16>();
    // Prologue: store elements until `destination` is word-aligned.
    while destination as usize % size_of::<usize>() != 0 && count > 0 {
        atomic_ref_u16::new(destination).base.store(value, memory_order_relaxed);
        destination = destination.add(1);
        count = count.wrapping_sub(1);
    }
    // Main loop: store word-sized chunks using may_alias attribute and
    // __atomic_store_n.
    let word_val = ReplicateValueWord_u16(value);
    let word_dest = destination as *mut usize;
    let words: usize = count / kElementsPerWord;
    for w in 0..words {
        rt::atomic_store(word_dest.add(w), word_val, 0i32);
    }
    destination = destination.add(words.wrapping_mul(kElementsPerWord));
    count = count.wrapping_sub(words.wrapping_mul(kElementsPerWord));
    // Epilogue: store remaining trailing elements.
    while count > 0 {
        atomic_ref_u16::new(destination).base.store(value, memory_order_relaxed);
        destination = destination.add(1);
        count = count.wrapping_sub(1);
    }
}
