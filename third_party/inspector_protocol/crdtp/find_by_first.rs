// Copyright 2020 The Chromium Authors
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From third_party/inspector_protocol/crdtp/find_by_first.h

use crate::lib::iterator::eq_wrap_iter_wrap_iter;
use crate::lib::memory::allocator;
use crate::lib::span::span;
use crate::lib::utility::{PairU8SpanDomainDispatcher, PairU8SpanU8, pair};
use crate::lib::vector::{VectorU8Pair, vector};
use crate::src::copies::lib::algorithm::{
    lower_bound_u8, lower_bound_u8_2, lower_bound_u8_3, lower_bound_u8_4, lower_bound_u8_5, lower_bound_u8_6,
    lower_bound_u8_7, lower_bound_u8_8,
};
use crate::third_party::inspector_protocol::crdtp::dispatch::DomainDispatcher;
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
pub unsafe fn find_by_first_with_default_value_u8(
    sorted_by_first: *const vector<PairU8SpanU8, allocator<PairU8SpanU8>>,
    key: span<u8, *const u8>,
    default_value: span<u8, *const u8>,
) -> span<u8, *const u8> {
    let it = lower_bound_u8(
        vector::<PairU8SpanU8, allocator<PairU8SpanU8>>::begin(sorted_by_first),
        vector::<PairU8SpanU8, allocator<PairU8SpanU8>>::end(sorted_by_first),
        &raw const key,
        |left: *const PairU8SpanU8, right: span<u8, *const u8>| span_less_than((*left).first, right),
    );
    if !eq_wrap_iter_wrap_iter::<PairU8SpanU8>(
        it,
        vector::<PairU8SpanU8, allocator<PairU8SpanU8>>::end(sorted_by_first),
    ) && span_equals((*it.arrow()).first, key)
    {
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
    let it = lower_bound_u8_3(
        VectorU8Pair::begin(sorted_by_first),
        VectorU8Pair::end(sorted_by_first),
        &raw const key,
        |left: *const pair<span<u8, *const u8>, rt::MemberFn>, right: span<u8, *const u8>| {
            span_less_than((*left).first, right)
        },
    );
    if !eq_wrap_iter_wrap_iter::<pair<span<u8, *const u8>, rt::MemberFn>>(it, VectorU8Pair::end(sorted_by_first))
        && span_equals((*it.arrow()).first, key)
    {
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
    let it = lower_bound_u8_4(
        VectorU8Pair::begin(sorted_by_first),
        VectorU8Pair::end(sorted_by_first),
        &raw const key,
        |left: *const pair<span<u8, *const u8>, rt::MemberFn>, right: span<u8, *const u8>| {
            span_less_than((*left).first, right)
        },
    );
    if !eq_wrap_iter_wrap_iter::<pair<span<u8, *const u8>, rt::MemberFn>>(it, VectorU8Pair::end(sorted_by_first))
        && span_equals((*it.arrow()).first, key)
    {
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
    let it = lower_bound_u8_5(
        VectorU8Pair::begin(sorted_by_first),
        VectorU8Pair::end(sorted_by_first),
        &raw const key,
        |left: *const pair<span<u8, *const u8>, rt::MemberFn>, right: span<u8, *const u8>| {
            span_less_than((*left).first, right)
        },
    );
    if !eq_wrap_iter_wrap_iter::<pair<span<u8, *const u8>, rt::MemberFn>>(it, VectorU8Pair::end(sorted_by_first))
        && span_equals((*it.arrow()).first, key)
    {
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
    let it = lower_bound_u8_6(
        VectorU8Pair::begin(sorted_by_first),
        VectorU8Pair::end(sorted_by_first),
        &raw const key,
        |left: *const pair<span<u8, *const u8>, rt::MemberFn>, right: span<u8, *const u8>| {
            span_less_than((*left).first, right)
        },
    );
    if !eq_wrap_iter_wrap_iter::<pair<span<u8, *const u8>, rt::MemberFn>>(it, VectorU8Pair::end(sorted_by_first))
        && span_equals((*it.arrow()).first, key)
    {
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
    let it = lower_bound_u8_7(
        VectorU8Pair::begin(sorted_by_first),
        VectorU8Pair::end(sorted_by_first),
        &raw const key,
        |left: *const pair<span<u8, *const u8>, rt::MemberFn>, right: span<u8, *const u8>| {
            span_less_than((*left).first, right)
        },
    );
    if !eq_wrap_iter_wrap_iter::<pair<span<u8, *const u8>, rt::MemberFn>>(it, VectorU8Pair::end(sorted_by_first))
        && span_equals((*it.arrow()).first, key)
    {
        (*it.arrow()).second
    } else {
        default_value
    }
}

pub unsafe fn find_by_first_with_default_value_member_6(
    sorted_by_first: *const VectorU8Pair,
    key: span<u8, *const u8>,
    default_value: rt::MemberFn,
) -> rt::MemberFn {
    let it = lower_bound_u8_8(
        VectorU8Pair::begin(sorted_by_first),
        VectorU8Pair::end(sorted_by_first),
        &raw const key,
        |left: *const pair<span<u8, *const u8>, rt::MemberFn>, right: span<u8, *const u8>| {
            span_less_than((*left).first, right)
        },
    );
    if !eq_wrap_iter_wrap_iter::<pair<span<u8, *const u8>, rt::MemberFn>>(it, VectorU8Pair::end(sorted_by_first))
        && span_equals((*it.arrow()).first, key)
    {
        (*it.arrow()).second
    } else {
        default_value
    }
}

/// In this variant, the template parameter |T| is a class or struct that's
/// instantiated in std::unique_ptr, and we return either a T* or a nullptr.
pub unsafe fn find_by_first(
    sorted_by_first: *const vector<PairU8SpanDomainDispatcher, allocator<PairU8SpanDomainDispatcher>>,
    key: span<u8, *const u8>,
) -> *mut DomainDispatcher {
    let it = lower_bound_u8_2(
        vector::<PairU8SpanDomainDispatcher, allocator<PairU8SpanDomainDispatcher>>::begin(sorted_by_first),
        vector::<PairU8SpanDomainDispatcher, allocator<PairU8SpanDomainDispatcher>>::end(sorted_by_first),
        &raw const key,
        |left: *const PairU8SpanDomainDispatcher, right: span<u8, *const u8>| span_less_than((*left).first, right),
    );
    if !eq_wrap_iter_wrap_iter::<PairU8SpanDomainDispatcher>(
        it,
        vector::<PairU8SpanDomainDispatcher, allocator<PairU8SpanDomainDispatcher>>::end(sorted_by_first),
    ) && span_equals((*it.arrow()).first, key)
    {
        (*it.arrow()).second.get()
    } else {
        std::ptr::null_mut::<DomainDispatcher>()
    }
}
