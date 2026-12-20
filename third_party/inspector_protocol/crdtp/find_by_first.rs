// Copyright 2020 The Chromium Authors
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From third_party/inspector_protocol/crdtp/find_by_first.h

use crate::lib::__algorithm::lower_bound::{
    __Cr_lower_bound_T_T_span_const_u8_ref_Lambda_95_2d04b, __Cr_lower_bound_T_T_span_const_u8_ref_Lambda_95_47819,
};
use crate::lib::__iterator::wrap_iter::__Cr_op_eq_T_T_1f82b;
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::{__Cr_default_delete_b7b17, __Cr_unique_ptr_3dab3};
use crate::lib::__utility::pair::pair;
use crate::lib::__vector::vector::__Cr_vector_a38e9;
use crate::lib::span::__Cr_span_af3c9;
use crate::third_party::inspector_protocol::crdtp::span::{SpanEquals_span_const_u8, SpanLessThan_span_const_u8};

// =============================================================================
// FindByFirst - Retrieval from a sorted vector that's keyed by span<uint8_t>.
// =============================================================================

// Given a vector of pairs sorted by the first element of each pair, find
// the corresponding value given a key to be compared to the first element.
// Together with std::inplace_merge and pre-sorting or std::sort, this can
// be used to implement a minimalistic equivalent of Chromium's flat_map.

/// In this variant, the template parameter |T| is a value type and a
/// |default_value| is provided.
pub unsafe fn FindByFirst_T<T: Copy>(
    sorted_by_first: *const __Cr_vector_a38e9<
        pair<__Cr_span_af3c9<u8, *const u8>, T>,
        allocator<pair<__Cr_span_af3c9<u8, *const u8>, T>>,
    >,
    key: __Cr_span_af3c9<u8, *const u8>,
    default_value: T,
) -> T {
    let it =
        __Cr_lower_bound_T_T_span_const_u8_ref_Lambda_95_2d04b::<T>(
            __Cr_vector_a38e9::<
                pair<__Cr_span_af3c9<u8, *const u8>, T>,
                allocator<pair<__Cr_span_af3c9<u8, *const u8>, T>>,
            >::begin_const(sorted_by_first),
            __Cr_vector_a38e9::<
                pair<__Cr_span_af3c9<u8, *const u8>, T>,
                allocator<pair<__Cr_span_af3c9<u8, *const u8>, T>>,
            >::end_const(sorted_by_first),
            &raw const key,
            FindByFirst_Lambda_34::<T> { _empty: 0, _of: std::marker::PhantomData },
        );
    if !__Cr_op_eq_T_T_1f82b::<pair<__Cr_span_af3c9<u8, *const u8>, T>>(it, __Cr_vector_a38e9::<pair<__Cr_span_af3c9<u8, *const u8>, T>, allocator<pair<__Cr_span_af3c9<u8, *const u8>, T>>>::end_const(sorted_by_first)) && SpanEquals_span_const_u8((*it.op_arrow()).first, key) { (*it.op_arrow()).second } else { default_value }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FindByFirst_Lambda_34<T> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<T>,
}

pub type FindByFirst_span_const_u8_Lambda = FindByFirst_Lambda_34<__Cr_span_af3c9<u8, *const u8>>;

impl<T: Copy> FindByFirst_Lambda_34<T> {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        left: *const pair<__Cr_span_af3c9<u8, *const u8>, T>,
        right: __Cr_span_af3c9<u8, *const u8>,
    ) -> bool {
        SpanLessThan_span_const_u8((*left).first, right)
    }
}

/// In this variant, the template parameter |T| is a class or struct that's
/// instantiated in std::unique_ptr, and we return either a T* or a nullptr.
pub unsafe fn FindByFirst<T: Copy>(
    sorted_by_first: *const __Cr_vector_a38e9<
        pair<__Cr_span_af3c9<u8, *const u8>, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
        allocator<pair<__Cr_span_af3c9<u8, *const u8>, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>>,
    >,
    key: __Cr_span_af3c9<u8, *const u8>,
) -> *mut T {
    let it = __Cr_lower_bound_T_T_span_const_u8_ref_Lambda_95_47819::<T>(
        __Cr_vector_a38e9::<
            pair<__Cr_span_af3c9<u8, *const u8>, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
            allocator<pair<__Cr_span_af3c9<u8, *const u8>, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>>,
        >::begin_const(sorted_by_first),
        __Cr_vector_a38e9::<
            pair<__Cr_span_af3c9<u8, *const u8>, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
            allocator<pair<__Cr_span_af3c9<u8, *const u8>, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>>,
        >::end_const(sorted_by_first),
        &raw const key,
        FindByFirst_Lambda_50::<T> { _empty: 0, _of: std::marker::PhantomData },
    );
    if !__Cr_op_eq_T_T_1f82b::<
        pair<__Cr_span_af3c9<u8, *const u8>, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
    >(
        it,
        __Cr_vector_a38e9::<
            pair<__Cr_span_af3c9<u8, *const u8>, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
            allocator<pair<__Cr_span_af3c9<u8, *const u8>, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>>,
        >::end_const(sorted_by_first),
    ) && SpanEquals_span_const_u8((*it.op_arrow()).first, key)
    {
        (*it.op_arrow()).second.get()
    } else {
        std::ptr::null_mut::<T>()
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FindByFirst_Lambda_50<T> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<T>,
}

impl<T: Copy> FindByFirst_Lambda_50<T> {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        left: *const pair<__Cr_span_af3c9<u8, *const u8>, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
        right: __Cr_span_af3c9<u8, *const u8>,
    ) -> bool {
        SpanLessThan_span_const_u8((*left).first, right)
    }
}
