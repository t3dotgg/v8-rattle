// Copyright 2020 The Chromium Authors
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From third_party/inspector_protocol/crdtp/find_by_first.h

use crate::experimental::redline::core_::tunable::Call;
use crate::lib::algorithm::lower_bound_with_comp;
use crate::lib::iterator::{__wrap_iter, eq_wrap_iter_wrap_iter};
use crate::lib::memory::{allocator, default_delete, unique_ptr};
use crate::lib::span::span;
use crate::lib::utility::pair;
use crate::lib::vector::vector;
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
) -> T {
    let it = lower_bound_with_comp::<
        __wrap_iter<*const pair<span<u8, *const u8>, T>>,
        span<u8, *const u8>,
        FindByFirstClosure<T>,
    >(
        vector::<pair<span<u8, *const u8>, T>, allocator<pair<span<u8, *const u8>, T>>>::begin_const(sorted_by_first),
        vector::<pair<span<u8, *const u8>, T>, allocator<pair<span<u8, *const u8>, T>>>::end_const(sorted_by_first),
        &raw const key,
        FindByFirstClosure::<T> { _empty: 0, _of: std::marker::PhantomData },
    );
    if !eq_wrap_iter_wrap_iter::<pair<span<u8, *const u8>, T>>(
        it,
        vector::<pair<span<u8, *const u8>, T>, allocator<pair<span<u8, *const u8>, T>>>::end_const(sorted_by_first),
    ) && span_equals((*it.arrow()).first, key)
    {
        (*it.arrow()).second
    } else {
        default_value
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FindByFirstClosure<T> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<T>,
}

impl<T: Copy> FindByFirstClosure<T> {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        left: *const pair<span<u8, *const u8>, T>,
        right: span<u8, *const u8>,
    ) -> bool {
        span_less_than((*left).first, right)
    }
}

pub type FindByFirstClosureU8 = FindByFirstClosure<span<u8, *const u8>>;

impl<T: Copy> Call<*const pair<span<u8, *const u8>, T>, span<u8, *const u8>, bool> for FindByFirstClosure<T> {
    #[inline(always)]
    unsafe fn call(this: *const Self, left: *const pair<span<u8, *const u8>, T>, right: span<u8, *const u8>) -> bool {
        FindByFirstClosure::<T>::call(this, left, right)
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
) -> *mut T {
    let it = lower_bound_with_comp::<
        __wrap_iter<*const pair<span<u8, *const u8>, unique_ptr<T, default_delete<T>>>>,
        span<u8, *const u8>,
        FindByFirstClosure_2<T>,
    >(
        vector::<
            pair<span<u8, *const u8>, unique_ptr<T, default_delete<T>>>,
            allocator<pair<span<u8, *const u8>, unique_ptr<T, default_delete<T>>>>,
        >::begin_const(sorted_by_first),
        vector::<
            pair<span<u8, *const u8>, unique_ptr<T, default_delete<T>>>,
            allocator<pair<span<u8, *const u8>, unique_ptr<T, default_delete<T>>>>,
        >::end_const(sorted_by_first),
        &raw const key,
        FindByFirstClosure_2::<T> { _empty: 0, _of: std::marker::PhantomData },
    );
    if !eq_wrap_iter_wrap_iter::<pair<span<u8, *const u8>, unique_ptr<T, default_delete<T>>>>(
        it,
        vector::<
            pair<span<u8, *const u8>, unique_ptr<T, default_delete<T>>>,
            allocator<pair<span<u8, *const u8>, unique_ptr<T, default_delete<T>>>>,
        >::end_const(sorted_by_first),
    ) && span_equals((*it.arrow()).first, key)
    {
        (*it.arrow()).second.get()
    } else {
        std::ptr::null_mut::<T>()
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FindByFirstClosure_2<T> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<T>,
}

impl<T: Copy> FindByFirstClosure_2<T> {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        left: *const pair<span<u8, *const u8>, unique_ptr<T, default_delete<T>>>,
        right: span<u8, *const u8>,
    ) -> bool {
        span_less_than((*left).first, right)
    }
}

impl<T: Copy> Call<*const pair<span<u8, *const u8>, unique_ptr<T, default_delete<T>>>, span<u8, *const u8>, bool>
    for FindByFirstClosure_2<T>
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        left: *const pair<span<u8, *const u8>, unique_ptr<T, default_delete<T>>>,
        right: span<u8, *const u8>,
    ) -> bool {
        FindByFirstClosure_2::<T>::call(this, left, right)
    }
}
