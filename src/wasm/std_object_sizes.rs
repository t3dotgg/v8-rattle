// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/wasm/std-object-sizes.h

use crate::lib::__functional::operations::{__Cr_equal_to_7c429, __Cr_less_755af};
use crate::lib::__hash_table::__Cr___hash_table_761e3;
use crate::lib::__memory::allocator::allocator;
use crate::lib::__utility::pair::pair;
use crate::lib::__vector::vector::__Cr_vector_a38e9;
use crate::lib::map::__Cr_map_a2b55;
use crate::lib::unordered_map::__Cr_unordered_map_1adad;
use crate::lib::unordered_set::unordered_set;
use crate::src::base::unique_array::UniqueArray;
use crate::src::wasm::wasm_module::CallSiteFeedback;

// These helpers are used to estimate the memory consumption of standard
// data structures off the managed heap.
// The size of the container itself is not included here, because it's
// typically included in the size of the containing element.

#[inline]
pub unsafe fn ContentSize<T: Copy>(vector: *const __Cr_vector_a38e9<T, allocator<T>>) -> usize {
    // We use {capacity()} rather than {size()} because we want to compute
    // actual memory consumption.
    __Cr_vector_a38e9::<T, allocator<T>>::capacity(vector).wrapping_mul(size_of::<T>())
}

#[inline]
pub unsafe fn ContentSize_CallSiteFeedback(
    vector: *const UniqueArray<CallSiteFeedback, *mut CallSiteFeedback>,
) -> usize {
    UniqueArray::<CallSiteFeedback, *mut CallSiteFeedback>::size(vector).wrapping_mul(size_of::<CallSiteFeedback>())
}

#[inline]
pub unsafe fn ContentSize_40<Key: Copy, T: Copy>(
    map: *const __Cr_map_a2b55<Key, T, __Cr_less_755af<Key>, allocator<pair<Key, T>>>,
) -> usize {
    // Very rough lower bound approximation: two internal pointers per entry.
    __Cr_map_a2b55::<Key, T, __Cr_less_755af<Key>, allocator<pair<Key, T>>>::size(map)
        .wrapping_mul(size_of::<Key>() + size_of::<T>() + 2 * size_of::<*mut rt::c_void>())
}

#[inline]
pub unsafe fn ContentSize_46<Key: Copy, T: Copy, Hash: Copy>(
    map: *const __Cr_unordered_map_1adad<Key, T, Hash, __Cr_equal_to_7c429<Key>>,
) -> usize {
    // Very rough lower bound approximation: two internal pointers per entry.
    let raw = __Cr_unordered_map_1adad::<Key, T, Hash, __Cr_equal_to_7c429<Key>>::size(map)
        .wrapping_mul(size_of::<Key>() + size_of::<T>() + 2 * size_of::<*mut rt::c_void>());
    // In the spirit of computing lower bounds of definitely-used memory,
    // we assume a 75% fill ratio.
    raw.wrapping_mul(4) / 3
}

#[inline]
pub unsafe fn ContentSize_55<T: Copy, Hash: Copy>(
    set: *const unordered_set<
        T,
        Hash,
        __Cr_equal_to_7c429<T>,
        allocator<T>,
        __Cr___hash_table_761e3<T, Hash, __Cr_equal_to_7c429<T>, T>,
    >,
) -> usize {
    // Very rough lower bound approximation: two internal pointers per entry.
    let raw = unordered_set::<
        T,
        Hash,
        __Cr_equal_to_7c429<T>,
        allocator<T>,
        __Cr___hash_table_761e3<T, Hash, __Cr_equal_to_7c429<T>, T>,
    >::__Cr_size_const_25261(set)
    .wrapping_mul(size_of::<T>() + 2 * size_of::<*mut rt::c_void>());
    // In the spirit of computing lower bounds of definitely-used memory,
    // we assume a 75% fill ratio.
    raw.wrapping_mul(4) / 3
}
