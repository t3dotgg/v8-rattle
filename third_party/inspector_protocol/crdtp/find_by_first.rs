// Copyright 2020 The Chromium Authors
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From third_party/inspector_protocol/crdtp/find_by_first.h

use crate::lib::algorithm::lower_bound_with_comp_2;
use crate::lib::iterator::eq_wrap_iter;
use crate::lib::memory::{allocator, default_delete, unique_ptr};
use crate::lib::span::span;
use crate::lib::utility::pair;
use crate::lib::vector::vector;
use crate::third_party::inspector_protocol::crdtp::span::{span_equals, span_less_than};
use rt::{Place as _, Ptr, Text as _};

// =============================================================================
// find_by_first - Retrieval from a sorted vector that's keyed by span<uint8_t>.
// =============================================================================

// Given a vector of pairs sorted by the first element of each pair, find
// the corresponding value given a key to be compared to the first element.
// Together with std::inplace_merge and pre-sorting or std::sort, this can
// be used to implement a minimalistic equivalent of Chromium's flat_map.

/// In this variant, the template parameter |T| is a value type and a
/// |default_value| is provided.
pub unsafe fn find_by_first_with_default_value<T: Copy>(
    sorted_by_first: Ptr<vector<pair<span<u8>, T>, allocator<pair<span<u8>, T>>>>,
    key: span<u8>,
    default_value: T,
) -> T {
    let it = lower_bound_with_comp_2(
        sorted_by_first.begin(),
        sorted_by_first.end(),
        key.p(),
        |left: Ptr<pair<span<u8>, T>>, right: span<u8>| span_less_than(left.first, right),
    );
    if !eq_wrap_iter(it, sorted_by_first.end()) && span_equals(it.first, key) { it.second } else { default_value }
}

/// In this variant, the template parameter |T| is a class or struct that's
/// instantiated in std::unique_ptr, and we return either a T* or a nullptr.
pub unsafe fn find_by_first<T: Copy>(
    sorted_by_first: Ptr<
        vector<
            pair<span<u8>, unique_ptr<T, default_delete<T>>>,
            allocator<pair<span<u8>, unique_ptr<T, default_delete<T>>>>,
        >,
    >,
    key: span<u8>,
) -> Ptr<T> {
    let it = lower_bound_with_comp_2(
        sorted_by_first.begin(),
        sorted_by_first.end(),
        key.p(),
        |left: Ptr<pair<span<u8>, unique_ptr<T, default_delete<T>>>>, right: span<u8>| {
            span_less_than(left.first, right)
        },
    );
    if !eq_wrap_iter(it, sorted_by_first.end()) && span_equals(it.first, key) { it.second.get() } else { Ptr::null() }
}
