// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/unique-array.h

use crate::lib::__iterator::data::data_string_view;
use crate::lib::string_view::string_view;
use crate::src::base::algorithm::Copy__const_i32_ptr_i32_ptr;
use crate::src::base::unique_array::{
    UniqueArray_const_i32, UniqueArray_const_u8, UniqueArray_i32, UniqueArray_i8, UniqueArray_u16, UniqueArray_u8,
    UniqueCopyOf_i32, UniqueCopyOf_u16, UniqueCopyOf_u8,
};
use crate::src::base::vector::Vector_u16;
use crate::src::copies::lib::__iterator::size::{size_UniqueArray_const_u8, size_string_view};
use crate::src::copies::lib::__memory::unique_ptr::{
    __Cr_unique_ptr_u16_array_96984, unique_ptr_const_i32_array, unique_ptr_const_i8_array, unique_ptr_i32_array,
};
use crate::src::copies::lib::span::{span_const_i32, span_const_u8, span_i32};
use crate::test_::unittests::copies::lib::__algorithm::equal::{
    equal_const_u8_ptr_bafa, equal_i32_ptr_a686, equal_i32_ptr_i32_ptr,
};
use crate::test_::unittests::copies::lib::__algorithm::fill_n::fill_n_i32_ptr_usize_i32;
use crate::test_::unittests::copies::lib::__iterator::data::{
    data_UniqueArray_const_u8, data_Vector_u16, data_const_i32_3, data_const_u8_24, data_const_u8_46,
    data_span_const_i32,
};
use crate::test_::unittests::copies::lib::__iterator::size::{
    size_Vector_u16, size_i32_3, size_span_const_i32, size_u8_24, size_u8_46,
};
use crate::test_::unittests::copies::lib::__memory::unique_ptr::make_unique_i32_array_0;

// A dynamically allocated `unique_ptr<T[]>` keeping track of the size. This is
// analogous to std::dynarray or base::HeapArray in Chromium.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct UniqueArray_const_i8 {
    pub data_: unique_ptr_const_i8_array,
    pub length_: usize,
}

impl rt::Destroy for UniqueArray_const_i8 {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniqueArray_const_i8) { UniqueArray_const_i8::dtor(this) }
}

impl UniqueArray_const_i8 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { unique_ptr_const_i8_array::dtor(&raw mut (*this).data_); }
}

impl rt::Destroy for UniqueArray_const_i32 {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniqueArray_const_i32) { UniqueArray_const_i32::dtor(this) }
}

impl UniqueArray_i32 {
    // Allocates a new array of the specified size via the default allocator.
    // Elements in the new array are value-initialized.
    #[inline]
    pub unsafe fn New(ret: *mut Self, size: usize) {
        if size == 0 {
            *ret = Self::new();
            return;
        }
        *ret = Self::new_unique_ptr_i32_array(make_unique_i32_array_0(size), size);
    }
}

impl UniqueArray_const_i32 {
    // Allocates a new array of the specified size via the default allocator and
    // initializes all elements by assigning from `init`.
    #[inline]
    pub unsafe fn New_i32(ret: *mut Self, size: usize, init: i32) {
        if size == 0 {
            *ret = Self::new();
            return;
        }
        let mut arr = rt::room!(UniqueArray_i32);
        UniqueArray_i32::NewForOverwrite(&raw mut arr, size);
        let _arr = rt::guard(&raw mut arr);
        fill_n_i32_ptr_usize_i32(UniqueArray_i32::begin(&raw const arr), size, &raw const init);
        Self::ctor_i32(ret, &raw mut arr);
    }
}

impl UniqueArray_i32 {
    #[inline]
    pub unsafe fn New_i32(ret: *mut Self, size: usize, init: i32) {
        if size == 0 {
            *ret = Self::new();
            return;
        }
        Self::NewForOverwrite(ret, size);
        let _arr = rt::guard(ret);
        fill_n_i32_ptr_usize_i32(Self::begin(ret), size, &raw const init);
        _arr.forget();
    }
}

impl UniqueArray_const_i32 {
    // Allocates a new array containing the specified collection of values.
    #[inline]
    pub unsafe fn CopiedFrom_i32_ptr(ret: *mut Self, data: *const i32, size: usize) {
        let mut result = rt::room!(UniqueArray_i32);
        UniqueArray_i32::NewForOverwrite(&raw mut result, size);
        let _result = rt::guard(&raw mut result);
        Copy__const_i32_ptr_i32_ptr(data, data.add(size), UniqueArray_i32::begin(&raw const result));
        Self::ctor_i32(ret, &raw mut result);
    }

    #[inline]
    pub unsafe fn CopiedFrom(ret: *mut Self, that: span_const_i32) {
        Self::CopiedFrom_i32_ptr(ret, that.data(), that.size());
    }
}

impl UniqueArray_i32 {
    #[inline]
    pub unsafe fn CopiedFrom(ret: *mut Self, that: span_const_i32) {
        Self::CopiedFrom_i32_ptr(ret, that.data(), that.size());
    }
}

impl UniqueArray_const_i32 {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { data_: unique_ptr_const_i32_array::new_default_delete_const_i32_array_0(), length_: 0 }
    }
}

impl UniqueArray_const_i8 {
    // Move construction and move assignment from `UniqueArray<U>` to
    // `UniqueArray<T>`, instantiable if `std::unique_ptr<U[]>` can be converted
    // to `std::unique_ptr<T[]>`. Can also be used to convert `UniqueArray<T>` to
    // `UniqueArray<const T>`.
    // These also function as the standard move construction/assignment operator.
    // `other` is left as an empty array.
    #[inline]
    pub unsafe fn ctor_i8(this: *mut Self, other: *mut UniqueArray_i8) {
        (*this).data_ = unique_ptr_const_i8_array::new_default_delete_const_i8_array_0();
        (*this).length_ = 0;
        Self::op_assign_i8(this, other);
    }
}

impl UniqueArray_i32 {
    #[inline]
    pub unsafe fn ctor_i32(this: *mut Self, other: *mut Self) {
        (*this).data_ = unique_ptr_i32_array::new_default_delete_i32_array_0();
        (*this).length_ = 0;
        Self::op_assign_i32(this, other);
    }
}

impl UniqueArray_const_i8 {
    #[inline]
    pub unsafe fn op_assign_i8(this: *mut Self, other: *mut UniqueArray_i8) -> *mut Self {
        unique_ptr_const_i8_array::op_assign_i8_array_2faf(&raw mut (*this).data_, &raw mut (*other).data_);
        (*this).length_ = (*other).length_;
        (*other).length_ = 0;
        this
    }
}

impl UniqueArray_i32 {
    #[inline]
    pub unsafe fn op_assign_i32(this: *mut Self, other: *mut Self) -> *mut Self {
        unique_ptr_i32_array::op_assign(&raw mut (*this).data_, &raw mut (*other).data_);
        (*this).length_ = (*other).length_;
        (*other).length_ = 0;
        this
    }
}

impl UniqueArray_const_i8 {
    // Returns the length of the array as a size_t.
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { (*this).length_ }
}

impl UniqueArray_i32 {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { (*this).length_ }

    // Returns whether or not the array is empty.
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { (*this).length_ == 0 }
}

impl UniqueArray_const_i8 {
    #[inline]
    pub unsafe fn begin(this: *const Self) -> *const i8 { (*this).data_.get() }
}

impl UniqueArray_const_u8 {
    #[inline]
    pub unsafe fn end(this: *const Self) -> *const u8 { Self::begin(this).add((*this).length_) }
}

impl UniqueArray_i32 {
    #[inline]
    pub unsafe fn end(this: *const Self) -> *mut i32 { Self::begin(this).add((*this).length_) }

    // Access individual array elements - checks bounds in debug mode.
    #[inline]
    pub unsafe fn op_index(this: *const Self, index: usize) -> *mut i32 { (*this).data_.op_index(index) }
}

impl UniqueArray_const_i32 {
    // Returns a `std::span<T>` view of the data in this array.
    #[inline]
    pub unsafe fn as_span(this: *const Self) -> span_const_i32 {
        span_const_i32::new_const_i32_ptr(Self::begin(this), Self::size(this))
    }
}

impl UniqueArray_i32 {
    #[inline]
    pub unsafe fn as_span(this: *const Self) -> span_i32 { span_i32::new_i32_ptr(Self::begin(this), Self::size(this)) }

    #[inline]
    pub unsafe fn first(this: *const Self, count: usize) -> span_i32 { Self::as_span(this).first(count) }

    #[inline]
    pub unsafe fn last(this: *const Self, count: usize) -> span_i32 { Self::as_span(this).last(count) }

    #[inline]
    pub unsafe fn subspan(this: *const Self, offset: usize, count: usize) -> span_i32 {
        Self::as_span(this).subspan(offset, count)
    }
}

impl UniqueArray_u16 {
    // Releases the backing data from this array and transfers ownership to the
    // caller. This array will be empty afterwards.
    #[inline]
    pub unsafe fn ReleaseData(this: *mut Self) -> __Cr_unique_ptr_u16_array_96984 {
        (*this).length_ = 0;
        __Cr_unique_ptr_u16_array_96984::new(&raw mut (*this).data_)
    }
}

#[inline]
pub unsafe fn op_eq_i32_UniqueArray_i32_ref(lhs: *const UniqueArray_i32, rhs: *const UniqueArray_i32) -> bool {
    equal_i32_ptr_i32_ptr(
        UniqueArray_i32::begin(lhs),
        UniqueArray_i32::end(lhs),
        UniqueArray_i32::begin(rhs),
        UniqueArray_i32::end(rhs),
    )
}

#[inline]
pub unsafe fn op_eq_const_u8(lhs: *const UniqueArray_const_u8, rhs: span_const_u8) -> bool {
    equal_const_u8_ptr_bafa(UniqueArray_const_u8::begin(lhs), UniqueArray_const_u8::end(lhs), rhs.begin(), rhs.end())
}

#[inline]
pub unsafe fn op_eq_i32(lhs: *const UniqueArray_i32, rhs: span_const_i32) -> bool {
    equal_i32_ptr_a686(UniqueArray_i32::begin(lhs), UniqueArray_i32::end(lhs), rhs.begin(), rhs.end())
}

// Construct a UniqueArray from a start pointer and a size.
// The data will be copied.
#[inline]
pub unsafe fn UniqueCopyOf_i8(ret: *mut UniqueArray_i8, data: *const i8, size: usize) {
    UniqueArray_i8::CopiedFrom(ret, data, size);
}

// Construct a UniqueArray from anything compatible with std::data and
// std::size (e.g. an array, or a container providing a `data()` and `size()`
// accessor). The data will be copied.
#[inline]
pub unsafe fn UniqueCopyOf_i32_array(ret: *mut UniqueArray_i32, c: *const [i32; 3]) {
    UniqueCopyOf_i32(ret, data_const_i32_3(c), size_i32_3(c));
}

#[inline]
pub unsafe fn UniqueCopyOf_span_const_i32(ret: *mut UniqueArray_i32, c: span_const_i32) {
    UniqueCopyOf_i32(ret, data_span_const_i32(c), size_span_const_i32(c));
}

#[inline]
pub unsafe fn UniqueCopyOf_string_view(ret: *mut UniqueArray_i8, c: string_view) {
    UniqueCopyOf_i8(ret, data_string_view(c), size_string_view(c));
}

#[inline]
pub unsafe fn base_UniqueCopyOf_u8_array_u8_array_ref_189_b0209(ret: *mut UniqueArray_u8, c: *const [u8; 24]) {
    UniqueCopyOf_u8(ret, data_const_u8_24(c), size_u8_24(c));
}

#[inline]
pub unsafe fn base_UniqueCopyOf_u8_array_u8_array_ref_189_daefe(ret: *mut UniqueArray_u8, c: *const [u8; 46]) {
    UniqueCopyOf_u8(ret, data_const_u8_46(c), size_u8_46(c));
}

#[inline]
pub unsafe fn UniqueCopyOf_UniqueArray_const_u8(ret: *mut UniqueArray_u8, c: *const UniqueArray_const_u8) {
    UniqueCopyOf_u8(ret, data_UniqueArray_const_u8(c), size_UniqueArray_const_u8(c));
}

#[inline]
pub unsafe fn UniqueCopyOf_Vector_u16(ret: *mut UniqueArray_u16, c: Vector_u16) {
    UniqueCopyOf_u16(ret, data_Vector_u16(c), size_Vector_u16(c));
}
