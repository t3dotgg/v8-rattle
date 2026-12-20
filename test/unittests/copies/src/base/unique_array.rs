// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/unique-array.h

use crate::lib::__algorithm::fill_n::fill_n_T_usize_T_67;
use crate::lib::__iterator::data::{__Cr_data_T_31_670ef, data_string_view};
use crate::lib::__iterator::size::__Cr_size_T_29_4e249;
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::span::__Cr_span_af3c9;
use crate::lib::string_view::basic_string_view;
use crate::src::base::algorithm::Copy_;
use crate::src::base::unique_array::{UniqueArray, UniqueCopyOf_usize};
use crate::src::copies::lib::__iterator::size::size_string_view;
use crate::test_::unittests::copies::lib::__algorithm::equal::equal_i32_ptr_a686;

/// A dynamically allocated `unique_ptr<T[]>` keeping track of the size. This is
/// analogous to std::dynarray or base::HeapArray in Chromium.
impl rt::Destroy for UniqueArray<i8, *const i8> {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniqueArray<i8, *const i8>) { UniqueArray::<i8, *const i8>::base_dtor_e54b7(this) }
}

impl rt::Destroy for UniqueArray<i32, *const i32> {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniqueArray<i32, *const i32>) { UniqueArray::<i32, *const i32>::base_dtor_e54b7(this) }
}

impl UniqueArray<i32, *const i32> {
    /// Allocates a new array of the specified size via the default allocator and
    /// initializes all elements by assigning from `init`.
    #[inline]
    pub unsafe fn New_i32(ret: *mut Self, size: usize, init: i32) {
        if size == 0 {
            *ret = Self::base_new_b2129();
            return;
        }
        let mut arr = rt::room!(UniqueArray<i32, *mut i32>);
        UniqueArray::<i32, *mut i32>::base_NewForOverwrite_usize_e4919(&raw mut arr, size);
        let _arr = rt::guard(&raw mut arr);
        fill_n_T_usize_T_67::<i32>(UniqueArray::<i32, *mut i32>::begin(&raw const arr), size, &raw const init);
        Self::base_ctor_T_79_7626b(ret, &raw mut arr);
    }

    /// Allocates a new array containing the specified collection of values.
    #[inline]
    pub unsafe fn CopiedFrom_i32_ptr(ret: *mut Self, data: *const i32, size: usize) {
        let mut result = rt::room!(UniqueArray<i32, *mut i32>);
        UniqueArray::<i32, *mut i32>::base_NewForOverwrite_usize_e4919(&raw mut result, size);
        let _result = rt::guard(&raw mut result);
        Copy_::<i32>(data, data.add(size), UniqueArray::<i32, *mut i32>::begin(&raw const result));
        Self::base_ctor_T_79_7626b(ret, &raw mut result);
    }

    #[inline]
    pub unsafe fn CopiedFrom_span_const_i32(ret: *mut Self, that: __Cr_span_af3c9<i32, *const i32>) {
        Self::CopiedFrom_i32_ptr(ret, that.data(), that.size());
    }
}

impl UniqueArray<i32, *mut i32> {
    #[inline]
    pub unsafe fn first(this: *const Self, count: usize) -> __Cr_span_af3c9<i32, *mut i32> {
        Self::base_as_span_const_05b4d(this).__Cr_first_usize_const_55157(count)
    }

    #[inline]
    pub unsafe fn last(this: *const Self, count: usize) -> __Cr_span_af3c9<i32, *mut i32> {
        Self::base_as_span_const_05b4d(this).__Cr_last_usize_const_313b2(count)
    }
}

#[inline]
pub unsafe fn op_eq_i32(lhs: *const UniqueArray<i32, *mut i32>, rhs: __Cr_span_af3c9<i32, *const i32>) -> bool {
    equal_i32_ptr_a686(
        UniqueArray::<i32, *mut i32>::begin(lhs),
        UniqueArray::<i32, *mut i32>::base_end_const_b725b(lhs),
        rhs.begin(),
        rhs.__Cr_end_const_2c54d(),
    )
}

/// Construct a UniqueArray from anything compatible with std::data and
/// std::size (e.g. an array, or a container providing a `data()` and `size()`
/// accessor). The data will be copied.
#[inline]
pub unsafe fn UniqueCopyOf_string_view(ret: *mut UniqueArray<i8, *mut i8>, c: basic_string_view<i8, char_traits_i8>) {
    UniqueCopyOf_usize::<i8>(ret, data_string_view(c), size_string_view(c));
}

#[inline]
pub unsafe fn UniqueCopyOf_UniqueArray_const_u8(
    ret: *mut UniqueArray<u8, *mut u8>,
    c: *const UniqueArray<u8, *const u8>,
) {
    UniqueCopyOf_usize::<u8>(ret, __Cr_data_T_31_670ef::<u8, *const u8>(c), __Cr_size_T_29_4e249::<u8, *const u8>(c));
}
