// Copyright 2020 The Chromium Authors
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From third_party/inspector_protocol/crdtp/find_by_first.h

use std::ptr;
use crate::lib::algorithm::{InvokeEntryValue, lower_bound_with_comp_2};
use crate::lib::iterator::eq_wrap_iter_wrap_iter;
use crate::lib::memory::{allocator, default_delete, unique_ptr};
use crate::lib::span::span;
use crate::lib::utility::pair;
use crate::lib::vector::{VectorU8Pair, vector};
use crate::src::copies::lib::algorithm::{
    lower_bound_u8, lower_bound_u8_2, lower_bound_u8_3, lower_bound_u8_4, lower_bound_u8_5,
};
use crate::third_party::inspector_protocol::crdtp::span::{span_equals, span_less_than};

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
    sorted_by_first: *const vector<pair<span<u8, *const u8>, T>, allocator<pair<span<u8, *const u8>, T>>>,
    key: span<u8, *const u8>,
    default_value: T,
) -> T
where
    *const pair<span<u8, *const u8>, T>: InvokeEntryValue<span<u8, *const u8>, *const span<u8, *const u8>>,
{
    let it = lower_bound_with_comp_2(
        vector::begin(sorted_by_first),
        vector::end(sorted_by_first),
        &raw const key,
        |left: *const pair<span<u8, *const u8>, T>, right: span<u8, *const u8>| span_less_than((*left).first, right),
    );
    if !eq_wrap_iter_wrap_iter(it, vector::end(sorted_by_first)) && span_equals((*it.arrow()).first, key) {
        (*it.arrow()).second
    } else {
        default_value
    }
}

pub unsafe fn find_by_first_with_default_value_member(
    sorted_by_first: *const VectorU8Pair,
    key: span<u8, *const u8>,
    default_value: rt::MemberFn,
) -> rt::MemberFn {
    let it = lower_bound_u8(
        VectorU8Pair::begin(sorted_by_first),
        VectorU8Pair::end(sorted_by_first),
        &raw const key,
        |left: *const pair<span<u8, *const u8>, rt::MemberFn>, right: span<u8, *const u8>| {
            span_less_than((*left).first, right)
        },
    );
    if !eq_wrap_iter_wrap_iter(it, VectorU8Pair::end(sorted_by_first)) && span_equals((*it.arrow()).first, key) {
        (*it.arrow()).second
    } else {
        default_value
    }
}

pub unsafe fn find_by_first_with_default_value_member_2(
    sorted_by_first: *const VectorU8Pair,
    key: span<u8, *const u8>,
    default_value: rt::MemberFn,
) -> rt::MemberFn {
    let it = lower_bound_u8_2(
        VectorU8Pair::begin(sorted_by_first),
        VectorU8Pair::end(sorted_by_first),
        &raw const key,
        |left: *const pair<span<u8, *const u8>, rt::MemberFn>, right: span<u8, *const u8>| {
            span_less_than((*left).first, right)
        },
    );
    if !eq_wrap_iter_wrap_iter(it, VectorU8Pair::end(sorted_by_first)) && span_equals((*it.arrow()).first, key) {
        (*it.arrow()).second
    } else {
        default_value
    }
}

pub unsafe fn find_by_first_with_default_value_member_3(
    sorted_by_first: *const VectorU8Pair,
    key: span<u8, *const u8>,
    default_value: rt::MemberFn,
) -> rt::MemberFn {
    let it = lower_bound_u8_3(
        VectorU8Pair::begin(sorted_by_first),
        VectorU8Pair::end(sorted_by_first),
        &raw const key,
        |left: *const pair<span<u8, *const u8>, rt::MemberFn>, right: span<u8, *const u8>| {
            span_less_than((*left).first, right)
        },
    );
    if !eq_wrap_iter_wrap_iter(it, VectorU8Pair::end(sorted_by_first)) && span_equals((*it.arrow()).first, key) {
        (*it.arrow()).second
    } else {
        default_value
    }
}

pub unsafe fn find_by_first_with_default_value_member_4(
    sorted_by_first: *const VectorU8Pair,
    key: span<u8, *const u8>,
    default_value: rt::MemberFn,
) -> rt::MemberFn {
    let it = lower_bound_u8_4(
        VectorU8Pair::begin(sorted_by_first),
        VectorU8Pair::end(sorted_by_first),
        &raw const key,
        |left: *const pair<span<u8, *const u8>, rt::MemberFn>, right: span<u8, *const u8>| {
            span_less_than((*left).first, right)
        },
    );
    if !eq_wrap_iter_wrap_iter(it, VectorU8Pair::end(sorted_by_first)) && span_equals((*it.arrow()).first, key) {
        (*it.arrow()).second
    } else {
        default_value
    }
}

pub unsafe fn find_by_first_with_default_value_member_5(
    sorted_by_first: *const VectorU8Pair,
    key: span<u8, *const u8>,
    default_value: rt::MemberFn,
) -> rt::MemberFn {
    let it = lower_bound_u8_5(
        VectorU8Pair::begin(sorted_by_first),
        VectorU8Pair::end(sorted_by_first),
        &raw const key,
        |left: *const pair<span<u8, *const u8>, rt::MemberFn>, right: span<u8, *const u8>| {
            span_less_than((*left).first, right)
        },
    );
    if !eq_wrap_iter_wrap_iter(it, VectorU8Pair::end(sorted_by_first)) && span_equals((*it.arrow()).first, key) {
        (*it.arrow()).second
    } else {
        default_value
    }
}

/// In this variant, the template parameter |T| is a class or struct that's
/// instantiated in std::unique_ptr, and we return either a T* or a nullptr.
pub unsafe fn find_by_first<T: Copy>(
    sorted_by_first: *const vector<
        pair<span<u8, *const u8>, unique_ptr<T, default_delete<T>>>,
        allocator<pair<span<u8, *const u8>, unique_ptr<T, default_delete<T>>>>,
    >,
    key: span<u8, *const u8>,
) -> *mut T
where
    *const pair<span<u8, *const u8>, unique_ptr<T, default_delete<T>>>:
        InvokeEntryValue<span<u8, *const u8>, *const span<u8, *const u8>>,
{
    let it = lower_bound_with_comp_2(
        vector::begin(sorted_by_first),
        vector::end(sorted_by_first),
        &raw const key,
        |left: *const pair<span<u8, *const u8>, unique_ptr<T, default_delete<T>>>, right: span<u8, *const u8>| {
            span_less_than((*left).first, right)
        },
    );
    if !eq_wrap_iter_wrap_iter(it, vector::end(sorted_by_first)) && span_equals((*it.arrow()).first, key) {
        (*it.arrow()).second.get()
    } else {
        ptr::null_mut()
    }
}
