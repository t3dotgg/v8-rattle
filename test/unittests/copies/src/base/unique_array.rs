// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/unique-array.h

use crate::lib::__algorithm::fill_n::fill_n_T_usize_T_67;
use crate::lib::__iterator::data::{
    __Cr_data_T_31_0dfef, __Cr_data_T_31_670ef, __Cr_data_T_31_cfca7, __Cr_data_T_37_40e5b, data_string_view,
};
use crate::lib::__iterator::size::{__Cr_size_T_29_1840f, __Cr_size_T_29_4e249, __Cr_size_T_29_d889f, size_34};
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::span::__Cr_span_af3c9;
use crate::lib::string_view::basic_string_view;
use crate::src::base::algorithm::base_Copy__T_T_T_31_963a7;
use crate::src::base::unique_array::{
    UniqueArray, base_UniqueCopyOf_T_usize_181_0ae59, base_UniqueCopyOf_T_usize_181_41b79,
};
use crate::src::base::vector::base_Vector_02473;
use crate::src::copies::lib::__iterator::size::size_string_view;
use crate::test_::unittests::copies::lib::__algorithm::equal::{equal_const_u8_ptr_bafa, equal_i32_ptr_a686};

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
        let mut arr = rt::room!(UniqueArray<i32>);
        <UniqueArray<i32>>::base_NewForOverwrite_usize_e4919(&raw mut arr, size);
        let _arr = rt::guard(&raw mut arr);
        fill_n_T_usize_T_67::<i32>(<UniqueArray<i32>>::begin(&raw const arr), size, &raw const init);
        Self::base_ctor_T_79_7626b(ret, &raw mut arr);
    }

    /// Allocates a new array containing the specified collection of values.
    #[inline]
    pub unsafe fn CopiedFrom_i32_ptr(ret: *mut Self, data: *const i32, size: usize) {
        let mut result = rt::room!(UniqueArray<i32>);
        <UniqueArray<i32>>::base_NewForOverwrite_usize_e4919(&raw mut result, size);
        let _result = rt::guard(&raw mut result);
        base_Copy__T_T_T_31_963a7::<i32>(data, data.add(size), <UniqueArray<i32>>::begin(&raw const result));
        Self::base_ctor_T_79_7626b(ret, &raw mut result);
    }

    #[inline]
    pub unsafe fn base_CopiedFrom_span_const_i32_621ce(ret: *mut Self, that: __Cr_span_af3c9<i32, *const i32>) {
        Self::CopiedFrom_i32_ptr(ret, that.data(), that.size());
    }
}

impl UniqueArray<i32> {
    #[inline]
    pub unsafe fn base_CopiedFrom_span_const_i32_45f68(ret: *mut Self, that: __Cr_span_af3c9<i32, *const i32>) {
        Self::base_CopiedFrom_T_usize_261f5(ret, that.data(), that.size());
    }

    #[inline]
    pub unsafe fn first(this: *const Self, count: usize) -> __Cr_span_af3c9<i32> {
        Self::base_as_span_const_05b4d(this).__Cr_first_usize_const_55157(count)
    }

    #[inline]
    pub unsafe fn last(this: *const Self, count: usize) -> __Cr_span_af3c9<i32> {
        Self::base_as_span_const_05b4d(this).__Cr_last_usize_const_313b2(count)
    }
}

#[inline]
pub unsafe fn op_eq_const_u8(lhs: *const UniqueArray<u8, *const u8>, rhs: __Cr_span_af3c9<u8, *const u8>) -> bool {
    equal_const_u8_ptr_bafa(
        UniqueArray::<u8, *const u8>::begin(lhs),
        UniqueArray::<u8, *const u8>::base_end_const_300d1(lhs),
        rhs.begin(),
        rhs.__Cr_end_const_2c54d(),
    )
}

#[inline]
pub unsafe fn op_eq_i32(lhs: *const UniqueArray<i32>, rhs: __Cr_span_af3c9<i32, *const i32>) -> bool {
    equal_i32_ptr_a686(
        <UniqueArray<i32>>::begin(lhs),
        <UniqueArray<i32>>::base_end_const_b725b(lhs),
        rhs.begin(),
        rhs.__Cr_end_const_2c54d(),
    )
}

/// Construct a UniqueArray from anything compatible with std::data and
/// std::size (e.g. an array, or a container providing a `data()` and `size()`
/// accessor). The data will be copied.
#[inline]
pub unsafe fn UniqueCopyOf_i32_array(ret: *mut UniqueArray<i32>, c: *const [i32; 3]) {
    base_UniqueCopyOf_T_usize_181_41b79::<i32>(ret, __Cr_data_T_37_40e5b::<i32, 3>(c), size_34::<i32, 3>(c));
}

#[inline]
pub unsafe fn UniqueCopyOf_span_const_i32(ret: *mut UniqueArray<i32>, c: __Cr_span_af3c9<i32, *const i32>) {
    base_UniqueCopyOf_T_usize_181_41b79::<i32>(ret, __Cr_data_T_31_0dfef::<i32>(c), __Cr_size_T_29_1840f::<i32>(c));
}

#[inline]
pub unsafe fn UniqueCopyOf_string_view(ret: *mut UniqueArray<i8>, c: basic_string_view<i8, char_traits_i8>) {
    base_UniqueCopyOf_T_usize_181_0ae59::<i8>(ret, data_string_view(c), size_string_view(c));
}

#[inline]
pub unsafe fn UniqueCopyOf_UniqueArray_const_u8(ret: *mut UniqueArray<u8>, c: *const UniqueArray<u8, *const u8>) {
    base_UniqueCopyOf_T_usize_181_0ae59::<u8>(
        ret,
        __Cr_data_T_31_670ef::<u8, *const u8>(c),
        __Cr_size_T_29_4e249::<u8, *const u8>(c),
    );
}

#[inline]
pub unsafe fn UniqueCopyOf_Vector_u16(ret: *mut UniqueArray<u16>, c: base_Vector_02473<u16>) {
    base_UniqueCopyOf_T_usize_181_41b79::<u16>(ret, __Cr_data_T_31_cfca7::<u16>(c), __Cr_size_T_29_d889f::<u16>(c));
}
