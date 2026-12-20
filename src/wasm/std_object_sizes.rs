// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/wasm/std-object-sizes.h

use crate::lib::functional::{equal_to, less};
use crate::lib::hash_table::__hash_table;
use crate::lib::map::map;
use crate::lib::memory::allocator;
use crate::lib::unordered_map::{UnorderedMapWasmGCForegroundTask, unordered_map};
use crate::lib::unordered_set::{UnorderedSetWasmCode, unordered_set};
use crate::lib::utility::pair;
use crate::lib::vector::vector;
use crate::src::base::unique_array::UniqueArray;
use crate::src::execution::isolate::Isolate;
use crate::src::wasm::wasm_code_manager::WasmCode;
use crate::src::wasm::wasm_engine::WasmGCForegroundTask;
use crate::src::wasm::wasm_module::CallSiteFeedback;

// These helpers are used to estimate the memory consumption of standard
// data structures off the managed heap.
// The size of the container itself is not included here, because it's
// typically included in the size of the containing element.

#[inline]
pub unsafe fn content_size<T: Copy>(vector: *const vector<T, allocator<T>>) -> usize {
    // We use {capacity()} rather than {size()} because we want to compute
    // actual memory consumption.
    vector::capacity(vector).wrapping_mul(size_of::<T>())
}

#[inline]
pub unsafe fn content_size_call_site_feedback(vector: *const UniqueArray<CallSiteFeedback>) -> usize {
    UniqueArray::size(vector).wrapping_mul(size_of::<CallSiteFeedback>())
}

#[inline]
pub unsafe fn content_size_map<Key: Copy, T: Copy>(
    map: *const map<Key, T, less<Key>, allocator<pair<Key, T>>>,
) -> usize {
    // Very rough lower bound approximation: two internal pointers per entry.
    map::size(map).wrapping_mul(size_of::<Key>() + size_of::<T>() + 2 * size_of::<*mut rt::c_void>())
}

#[inline]
pub unsafe fn content_size_map_2<Key: Copy, T: Copy, Hash: Copy>(
    map: *const unordered_map<Key, T, Hash, equal_to<Key>>,
) -> usize {
    // Very rough lower bound approximation: two internal pointers per entry.
    let raw =
        unordered_map::size(map).wrapping_mul(size_of::<Key>() + size_of::<T>() + 2 * size_of::<*mut rt::c_void>());
    // In the spirit of computing lower bounds of definitely-used memory,
    // we assume a 75% fill ratio.
    raw.wrapping_mul(4) / 3
}

#[inline]
pub unsafe fn content_size_map_isolate(map: *const UnorderedMapWasmGCForegroundTask) -> usize {
    // Very rough lower bound approximation: two internal pointers per entry.
    let raw = UnorderedMapWasmGCForegroundTask::size_isolate(map).wrapping_mul(
        size_of::<*mut Isolate>() + size_of::<*mut WasmGCForegroundTask>() + 2 * size_of::<*mut rt::c_void>(),
    );
    // In the spirit of computing lower bounds of definitely-used memory,
    // we assume a 75% fill ratio.
    raw.wrapping_mul(4) / 3
}

#[inline]
pub unsafe fn content_size_unordered_set<T: Copy, Hash: Copy>(
    set: *const unordered_set<T, Hash, equal_to<T>, allocator<T>, __hash_table<T, Hash, equal_to<T>>>,
) -> usize {
    // Very rough lower bound approximation: two internal pointers per entry.
    let raw = unordered_set::size(set).wrapping_mul(size_of::<T>() + 2 * size_of::<*mut rt::c_void>());
    // In the spirit of computing lower bounds of definitely-used memory,
    // we assume a 75% fill ratio.
    raw.wrapping_mul(4) / 3
}

#[inline]
pub unsafe fn content_size_unordered_set_wasm_code(set: *const UnorderedSetWasmCode) -> usize {
    // Very rough lower bound approximation: two internal pointers per entry.
    let raw = UnorderedSetWasmCode::size_wasm_code(set)
        .wrapping_mul(size_of::<*mut WasmCode>() + 2 * size_of::<*mut rt::c_void>());
    // In the spirit of computing lower bounds of definitely-used memory,
    // we assume a 75% fill ratio.
    raw.wrapping_mul(4) / 3
}
