// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/hashing.h

use crate::lib::__iterator::wrap_iter::__wrap_iter_usize_ptr;
use crate::src::base::hashing::{Hasher, hash_value_f32, hash_value_i16, hash_value_i64, hash_value_u64};
use crate::src::copies::lib::__iterator::wrap_iter::{
    __Cr___wrap_iter_const_u16_ptr_b8fd7, __Cr___wrap_iter_u16_ptr_d44c5,
    __Cr_op_eq___wrap_iter_const_u16_ptr_ref___wrap_iter_const_8addc, __wrap_iter_const_f32_ptr,
    __wrap_iter_const_f64_ptr, __wrap_iter_const_i32_ptr, __wrap_iter_const_u32_ptr, __wrap_iter_const_usize_ptr,
    __wrap_iter_f32_ptr, __wrap_iter_f64_ptr, __wrap_iter_i32_ptr, __wrap_iter_isize_ptr, __wrap_iter_u32_ptr,
    op_eq___wrap_iter_const_f32_ptr_ref, op_eq___wrap_iter_const_f64_ptr_ref, op_eq___wrap_iter_const_i32_ptr_ref,
    op_eq___wrap_iter_const_u32_ptr_ref, op_eq___wrap_iter_const_usize_ptr_ref, op_eq___wrap_iter_f32_ptr_ref,
    op_eq___wrap_iter_f64_ptr_ref, op_eq___wrap_iter_i32_ptr_ref, op_eq___wrap_iter_u32_ptr_ref,
};
use crate::src::copies::lib::span::{
    span_const_f32, span_const_f64, span_const_i32, span_const_u16, span_const_u32, span_const_u8, span_const_usize,
    span_i32, span_u16, span_u32, span_u8, span_usize,
};
use crate::test_::common::copies::lib::__iterator::wrap_iter::{__wrap_iter_const_isize_ptr, op_eq};
use crate::test_::unittests::base::hashing_unittest::{Foo, hash_value};
use crate::test_::unittests::copies::lib::__iterator::wrap_iter::{
    __wrap_iter_const_Foo_ptr, __wrap_iter_const_i16_ptr, __wrap_iter_const_i64_ptr, __wrap_iter_const_i8_ptr,
    __wrap_iter_const_u64_ptr, __wrap_iter_i16_ptr, __wrap_iter_i64_ptr, __wrap_iter_i8_ptr, __wrap_iter_u64_ptr,
    op_eq___wrap_iter_const_Foo_ptr_ref, op_eq___wrap_iter_const_i16_ptr_ref, op_eq___wrap_iter_const_i64_ptr_ref,
    op_eq___wrap_iter_const_i8_ptr_ref, op_eq___wrap_iter_const_isize_ptr_ref, op_eq___wrap_iter_const_u64_ptr_ref,
    op_eq___wrap_iter_i16_ptr_ref, op_eq___wrap_iter_i64_ptr_ref, op_eq___wrap_iter_i8_ptr_ref,
    op_eq___wrap_iter_u16_ptr_ref, op_eq___wrap_iter_u64_ptr_ref,
};
use crate::test_::unittests::copies::lib::span::{
    span_const_Foo, span_const_f32_128, span_const_f64_128, span_const_i16, span_const_i16_128, span_const_i32_128,
    span_const_i64, span_const_i64_128, span_const_i8, span_const_i8_128, span_const_isize, span_const_isize_128,
    span_const_u16_128, span_const_u32_128, span_const_u64, span_const_u64_128, span_const_u8_128,
    span_const_usize_128, span_f32, span_f32_0, span_f32_128, span_f64, span_f64_0, span_f64_128, span_i16, span_i16_0,
    span_i16_128, span_i32_0, span_i32_128, span_i64, span_i64_0, span_i64_128, span_i8, span_i8_0, span_i8_128,
    span_isize, span_isize_0, span_isize_128, span_u16_0, span_u16_128, span_u32_0, span_u32_128, span_u64, span_u64_0,
    span_u64_128, span_u8_0, span_u8_128, span_usize_0, span_usize_128,
};

impl Hasher {
    // Hash a value {t} and combine its hash into this hasher's hash.
    #[inline]
    pub unsafe fn Add_f32(this: *mut Self, t: f32) -> *mut Self { Self::AddHash(this, hash_f32 { _empty: 0 }.call(t)) }

    #[inline]
    pub unsafe fn Add_i64(this: *mut Self, t: i64) -> *mut Self { Self::AddHash(this, hash_i64 { _empty: 0 }.call(t)) }

    #[inline]
    pub unsafe fn Add_i16(this: *mut Self, t: i16) -> *mut Self { Self::AddHash(this, hash_i16 { _empty: 0 }.call(t)) }

    #[inline]
    pub unsafe fn Add_span_const_f64_128(this: *mut Self, t: span_const_f64_128) -> *mut Self {
        Self::AddHash(this, hash_span_const_f64_128 { _empty: 0 }.call(t))
    }

    #[inline]
    pub unsafe fn Add_span_const_f64(this: *mut Self, t: span_const_f64) -> *mut Self {
        Self::AddHash(this, hash_span_const_f64 { _empty: 0 }.call(t))
    }

    #[inline]
    pub unsafe fn Add_span_const_f32_128(this: *mut Self, t: span_const_f32_128) -> *mut Self {
        Self::AddHash(this, hash_span_const_f32_128 { _empty: 0 }.call(t))
    }

    #[inline]
    pub unsafe fn Add_span_const_f32(this: *mut Self, t: span_const_f32) -> *mut Self {
        Self::AddHash(this, hash_span_const_f32 { _empty: 0 }.call(t))
    }

    #[inline]
    pub unsafe fn Add_span_const_i32_128(this: *mut Self, t: span_const_i32_128) -> *mut Self {
        Self::AddHash(this, hash_span_const_i32_128 { _empty: 0 }.call(t))
    }

    #[inline]
    pub unsafe fn Add_span_const_i32(this: *mut Self, t: span_const_i32) -> *mut Self {
        Self::AddHash(this, hash_span_const_i32 { _empty: 0 }.call(t))
    }

    #[inline]
    pub unsafe fn Add_span_const_i64_128(this: *mut Self, t: span_const_i64_128) -> *mut Self {
        Self::AddHash(this, hash_span_const_i64_128 { _empty: 0 }.call(t))
    }

    #[inline]
    pub unsafe fn Add_span_const_i64(this: *mut Self, t: span_const_i64) -> *mut Self {
        Self::AddHash(this, hash_span_const_i64 { _empty: 0 }.call(t))
    }

    #[inline]
    pub unsafe fn Add_span_const_isize_128(this: *mut Self, t: span_const_isize_128) -> *mut Self {
        Self::AddHash(this, hash_span_const_isize_128 { _empty: 0 }.call(t))
    }

    #[inline]
    pub unsafe fn Add_span_const_isize(this: *mut Self, t: span_const_isize) -> *mut Self {
        Self::AddHash(this, hash_span_const_isize { _empty: 0 }.call(t))
    }

    #[inline]
    pub unsafe fn Add_span_const_i16_128(this: *mut Self, t: span_const_i16_128) -> *mut Self {
        Self::AddHash(this, hash_span_const_i16_128 { _empty: 0 }.call(t))
    }

    #[inline]
    pub unsafe fn Add_span_const_i16(this: *mut Self, t: span_const_i16) -> *mut Self {
        Self::AddHash(this, hash_span_const_i16 { _empty: 0 }.call(t))
    }

    #[inline]
    pub unsafe fn Add_span_const_i8_128(this: *mut Self, t: span_const_i8_128) -> *mut Self {
        Self::AddHash(this, hash_span_const_i8_128 { _empty: 0 }.call(t))
    }

    #[inline]
    pub unsafe fn Add_span_const_i8(this: *mut Self, t: span_const_i8) -> *mut Self {
        Self::AddHash(this, hash_span_const_i8 { _empty: 0 }.call(t))
    }

    #[inline]
    pub unsafe fn Add_span_const_u8_128(this: *mut Self, t: span_const_u8_128) -> *mut Self {
        Self::AddHash(this, hash_span_const_u8_128 { _empty: 0 }.call(t))
    }

    #[inline]
    pub unsafe fn Add_span_const_u8(this: *mut Self, t: span_const_u8) -> *mut Self {
        Self::AddHash(this, hash_span_const_u8 { _empty: 0 }.call(t))
    }

    #[inline]
    pub unsafe fn Add_span_const_u32_128(this: *mut Self, t: span_const_u32_128) -> *mut Self {
        Self::AddHash(this, hash_span_const_u32_128 { _empty: 0 }.call(t))
    }

    #[inline]
    pub unsafe fn Add_span_const_u32(this: *mut Self, t: span_const_u32) -> *mut Self {
        Self::AddHash(this, hash_span_const_u32 { _empty: 0 }.call(t))
    }

    #[inline]
    pub unsafe fn Add_span_const_u64_128(this: *mut Self, t: span_const_u64_128) -> *mut Self {
        Self::AddHash(this, hash_span_const_u64_128 { _empty: 0 }.call(t))
    }

    #[inline]
    pub unsafe fn Add_span_const_u64(this: *mut Self, t: span_const_u64) -> *mut Self {
        Self::AddHash(this, hash_span_const_u64 { _empty: 0 }.call(t))
    }

    #[inline]
    pub unsafe fn Add_span_const_usize_128(this: *mut Self, t: span_const_usize_128) -> *mut Self {
        Self::AddHash(this, hash_span_const_usize_128 { _empty: 0 }.call(t))
    }

    #[inline]
    pub unsafe fn Add_span_const_usize(this: *mut Self, t: span_const_usize) -> *mut Self {
        Self::AddHash(this, hash_span_const_usize { _empty: 0 }.call(t))
    }

    #[inline]
    pub unsafe fn Add_span_const_u16_128(this: *mut Self, t: span_const_u16_128) -> *mut Self {
        Self::AddHash(this, hash_span_const_u16_128 { _empty: 0 }.call(t))
    }

    #[inline]
    pub unsafe fn Add_span_const_u16(this: *mut Self, t: span_const_u16) -> *mut Self {
        Self::AddHash(this, hash_span_const_u16 { _empty: 0 }.call(t))
    }

    #[inline]
    pub unsafe fn Add_span_f64_0(this: *mut Self, t: span_f64_0) -> *mut Self {
        Self::AddHash(this, hash_span_f64_0 { _empty: 0 }.call(t))
    }

    #[inline]
    pub unsafe fn Add_span_f64_128(this: *mut Self, t: span_f64_128) -> *mut Self {
        Self::AddHash(this, hash_span_f64_128 { _empty: 0 }.call(t))
    }

    #[inline]
    pub unsafe fn Add_span_f64(this: *mut Self, t: span_f64) -> *mut Self {
        Self::AddHash(this, hash_span_f64 { _empty: 0 }.call(t))
    }

    #[inline]
    pub unsafe fn Add_span_f32_0(this: *mut Self, t: span_f32_0) -> *mut Self {
        Self::AddHash(this, hash_span_f32_0 { _empty: 0 }.call(t))
    }

    #[inline]
    pub unsafe fn Add_span_f32_128(this: *mut Self, t: span_f32_128) -> *mut Self {
        Self::AddHash(this, hash_span_f32_128 { _empty: 0 }.call(t))
    }

    #[inline]
    pub unsafe fn Add_span_f32(this: *mut Self, t: span_f32) -> *mut Self {
        Self::AddHash(this, hash_span_f32 { _empty: 0 }.call(t))
    }

    #[inline]
    pub unsafe fn Add_span_i32_0(this: *mut Self, t: span_i32_0) -> *mut Self {
        Self::AddHash(this, hash_span_i32_0 { _empty: 0 }.call(t))
    }

    #[inline]
    pub unsafe fn Add_span_i32_128(this: *mut Self, t: span_i32_128) -> *mut Self {
        Self::AddHash(this, hash_span_i32_128 { _empty: 0 }.call(t))
    }

    #[inline]
    pub unsafe fn Add_span_i32(this: *mut Self, t: span_i32) -> *mut Self {
        Self::AddHash(this, hash_span_i32 { _empty: 0 }.call(t))
    }

    #[inline]
    pub unsafe fn Add_span_i64_0(this: *mut Self, t: span_i64_0) -> *mut Self {
        Self::AddHash(this, hash_span_i64_0 { _empty: 0 }.call(t))
    }

    #[inline]
    pub unsafe fn Add_span_i64_128(this: *mut Self, t: span_i64_128) -> *mut Self {
        Self::AddHash(this, hash_span_i64_128 { _empty: 0 }.call(t))
    }

    #[inline]
    pub unsafe fn Add_span_i64(this: *mut Self, t: span_i64) -> *mut Self {
        Self::AddHash(this, hash_span_i64 { _empty: 0 }.call(t))
    }

    #[inline]
    pub unsafe fn Add_span_isize_0(this: *mut Self, t: span_isize_0) -> *mut Self {
        Self::AddHash(this, hash_span_isize_0 { _empty: 0 }.call(t))
    }

    #[inline]
    pub unsafe fn Add_span_isize_128(this: *mut Self, t: span_isize_128) -> *mut Self {
        Self::AddHash(this, hash_span_isize_128 { _empty: 0 }.call(t))
    }

    #[inline]
    pub unsafe fn Add_span_isize(this: *mut Self, t: span_isize) -> *mut Self {
        Self::AddHash(this, hash_span_isize { _empty: 0 }.call(t))
    }

    #[inline]
    pub unsafe fn Add_span_i16_0(this: *mut Self, t: span_i16_0) -> *mut Self {
        Self::AddHash(this, hash_span_i16_0 { _empty: 0 }.call(t))
    }

    #[inline]
    pub unsafe fn Add_span_i16_128(this: *mut Self, t: span_i16_128) -> *mut Self {
        Self::AddHash(this, hash_span_i16_128 { _empty: 0 }.call(t))
    }

    #[inline]
    pub unsafe fn Add_span_i16(this: *mut Self, t: span_i16) -> *mut Self {
        Self::AddHash(this, hash_span_i16 { _empty: 0 }.call(t))
    }

    #[inline]
    pub unsafe fn Add_span_i8_0(this: *mut Self, t: span_i8_0) -> *mut Self {
        Self::AddHash(this, hash_span_i8_0 { _empty: 0 }.call(t))
    }

    #[inline]
    pub unsafe fn Add_span_i8_128(this: *mut Self, t: span_i8_128) -> *mut Self {
        Self::AddHash(this, hash_span_i8_128 { _empty: 0 }.call(t))
    }

    #[inline]
    pub unsafe fn Add_span_i8(this: *mut Self, t: span_i8) -> *mut Self {
        Self::AddHash(this, hash_span_i8 { _empty: 0 }.call(t))
    }

    #[inline]
    pub unsafe fn Add_span_u8_0(this: *mut Self, t: span_u8_0) -> *mut Self {
        Self::AddHash(this, hash_span_u8_0 { _empty: 0 }.call(t))
    }

    #[inline]
    pub unsafe fn Add_span_u8_128(this: *mut Self, t: span_u8_128) -> *mut Self {
        Self::AddHash(this, hash_span_u8_128 { _empty: 0 }.call(t))
    }

    #[inline]
    pub unsafe fn Add_span_u8(this: *mut Self, t: span_u8) -> *mut Self {
        Self::AddHash(this, hash_span_u8 { _empty: 0 }.call(t))
    }

    #[inline]
    pub unsafe fn Add_span_u32_0(this: *mut Self, t: span_u32_0) -> *mut Self {
        Self::AddHash(this, hash_span_u32_0 { _empty: 0 }.call(t))
    }

    #[inline]
    pub unsafe fn Add_span_u32_128(this: *mut Self, t: span_u32_128) -> *mut Self {
        Self::AddHash(this, hash_span_u32_128 { _empty: 0 }.call(t))
    }

    #[inline]
    pub unsafe fn Add_span_u32(this: *mut Self, t: span_u32) -> *mut Self {
        Self::AddHash(this, hash_span_u32 { _empty: 0 }.call(t))
    }

    #[inline]
    pub unsafe fn Add_span_u64_0(this: *mut Self, t: span_u64_0) -> *mut Self {
        Self::AddHash(this, hash_span_u64_0 { _empty: 0 }.call(t))
    }

    #[inline]
    pub unsafe fn Add_span_u64_128(this: *mut Self, t: span_u64_128) -> *mut Self {
        Self::AddHash(this, hash_span_u64_128 { _empty: 0 }.call(t))
    }

    #[inline]
    pub unsafe fn Add_span_u64(this: *mut Self, t: span_u64) -> *mut Self {
        Self::AddHash(this, hash_span_u64 { _empty: 0 }.call(t))
    }

    #[inline]
    pub unsafe fn Add_span_usize_0(this: *mut Self, t: span_usize_0) -> *mut Self {
        Self::AddHash(this, hash_span_usize_0 { _empty: 0 }.call(t))
    }

    #[inline]
    pub unsafe fn Add_span_usize_128(this: *mut Self, t: span_usize_128) -> *mut Self {
        Self::AddHash(this, hash_span_usize_128 { _empty: 0 }.call(t))
    }

    #[inline]
    pub unsafe fn Add_span_usize(this: *mut Self, t: span_usize) -> *mut Self {
        Self::AddHash(this, hash_span_usize { _empty: 0 }.call(t))
    }

    #[inline]
    pub unsafe fn Add_span_u16_0(this: *mut Self, t: span_u16_0) -> *mut Self {
        Self::AddHash(this, hash_span_u16_0 { _empty: 0 }.call(t))
    }

    #[inline]
    pub unsafe fn Add_span_u16_128(this: *mut Self, t: span_u16_128) -> *mut Self {
        Self::AddHash(this, hash_span_u16_128 { _empty: 0 }.call(t))
    }

    #[inline]
    pub unsafe fn Add_span_u16(this: *mut Self, t: span_u16) -> *mut Self {
        Self::AddHash(this, hash_span_u16 { _empty: 0 }.call(t))
    }

    #[inline]
    pub unsafe fn Add_u64(this: *mut Self, t: u64) -> *mut Self { Self::AddHash(this, hash_u64 { _empty: 0 }.call(t)) }

    #[inline]
    pub unsafe fn Add_Foo(this: *mut Self, t: *const Foo) -> *mut Self {
        Self::AddHash(this, hash_Foo { _empty: 0 }.call(t))
    }

    // Hash a range of values and combine the hashes into this hasher's hash.
    #[inline]
    pub unsafe fn AddRange_f64_ptr(this: *mut Self, mut first: *mut f64, last: *mut f64) -> *mut Self {
        // TODO(clemensb): If the iterator returns an integral or POD value smaller
        // than size_t we can combine multiple elements together to get better
        // hashing performance.
        while first != last {
            Self::Add_f64(this, *first);
            first = first.add(1);
        }
        this
    }

    #[inline]
    pub unsafe fn AddRange_f32_ptr(this: *mut Self, mut first: *mut f32, last: *mut f32) -> *mut Self {
        // TODO(clemensb): If the iterator returns an integral or POD value smaller
        // than size_t we can combine multiple elements together to get better
        // hashing performance.
        while first != last {
            Self::Add_f32(this, *first);
            first = first.add(1);
        }
        this
    }

    #[inline]
    pub unsafe fn AddRange_i32_ptr(this: *mut Self, mut first: *mut i32, last: *mut i32) -> *mut Self {
        // TODO(clemensb): If the iterator returns an integral or POD value smaller
        // than size_t we can combine multiple elements together to get better
        // hashing performance.
        while first != last {
            Self::Add_i32(this, *first);
            first = first.add(1);
        }
        this
    }

    #[inline]
    pub unsafe fn AddRange_isize_ptr(this: *mut Self, mut first: *mut isize, last: *mut isize) -> *mut Self {
        // TODO(clemensb): If the iterator returns an integral or POD value smaller
        // than size_t we can combine multiple elements together to get better
        // hashing performance.
        while first != last {
            Self::Add_isize(this, *first);
            first = first.add(1);
        }
        this
    }

    #[inline]
    pub unsafe fn AddRange_i64_ptr(this: *mut Self, mut first: *mut i64, last: *mut i64) -> *mut Self {
        // TODO(clemensb): If the iterator returns an integral or POD value smaller
        // than size_t we can combine multiple elements together to get better
        // hashing performance.
        while first != last {
            Self::Add_i64(this, *first);
            first = first.add(1);
        }
        this
    }

    #[inline]
    pub unsafe fn AddRange_i16_ptr(this: *mut Self, mut first: *mut i16, last: *mut i16) -> *mut Self {
        // TODO(clemensb): If the iterator returns an integral or POD value smaller
        // than size_t we can combine multiple elements together to get better
        // hashing performance.
        while first != last {
            Self::Add_i16(this, *first);
            first = first.add(1);
        }
        this
    }

    #[inline]
    pub unsafe fn AddRange_i8_ptr(this: *mut Self, mut first: *mut i8, last: *mut i8) -> *mut Self {
        // TODO(clemensb): If the iterator returns an integral or POD value smaller
        // than size_t we can combine multiple elements together to get better
        // hashing performance.
        while first != last {
            Self::base_Add_i8_i8_ref_128_c38f9(this, *first);
            first = first.add(1);
        }
        this
    }

    #[inline]
    pub unsafe fn AddRange___wrap_iter_const_f64_ptr(
        this: *mut Self,
        mut first: __wrap_iter_const_f64_ptr,
        last: __wrap_iter_const_f64_ptr,
    ) -> *mut Self {
        // TODO(clemensb): If the iterator returns an integral or POD value smaller
        // than size_t we can combine multiple elements together to get better
        // hashing performance.
        while !op_eq___wrap_iter_const_f64_ptr_ref(first, last) {
            Self::Add_f64(this, *first.op_deref());
            __wrap_iter_const_f64_ptr::op_inc(&raw mut first);
        }
        this
    }

    #[inline]
    pub unsafe fn AddRange___wrap_iter_const_f32_ptr(
        this: *mut Self,
        mut first: __wrap_iter_const_f32_ptr,
        last: __wrap_iter_const_f32_ptr,
    ) -> *mut Self {
        // TODO(clemensb): If the iterator returns an integral or POD value smaller
        // than size_t we can combine multiple elements together to get better
        // hashing performance.
        while !op_eq___wrap_iter_const_f32_ptr_ref(first, last) {
            Self::Add_f32(this, *first.op_deref());
            __wrap_iter_const_f32_ptr::op_inc(&raw mut first);
        }
        this
    }

    #[inline]
    pub unsafe fn AddRange___wrap_iter_const_i32_ptr(
        this: *mut Self,
        mut first: __wrap_iter_const_i32_ptr,
        last: __wrap_iter_const_i32_ptr,
    ) -> *mut Self {
        // TODO(clemensb): If the iterator returns an integral or POD value smaller
        // than size_t we can combine multiple elements together to get better
        // hashing performance.
        while !op_eq___wrap_iter_const_i32_ptr_ref(first, last) {
            Self::Add_i32(this, *first.op_deref());
            __wrap_iter_const_i32_ptr::op_inc(&raw mut first);
        }
        this
    }

    #[inline]
    pub unsafe fn AddRange___wrap_iter_const_isize_ptr(
        this: *mut Self,
        mut first: __wrap_iter_const_isize_ptr,
        last: __wrap_iter_const_isize_ptr,
    ) -> *mut Self {
        // TODO(clemensb): If the iterator returns an integral or POD value smaller
        // than size_t we can combine multiple elements together to get better
        // hashing performance.
        while !op_eq___wrap_iter_const_isize_ptr_ref(first, last) {
            Self::Add_isize(this, *first.op_deref());
            __wrap_iter_const_isize_ptr::op_inc(&raw mut first);
        }
        this
    }

    #[inline]
    pub unsafe fn AddRange___wrap_iter_const_i64_ptr(
        this: *mut Self,
        mut first: __wrap_iter_const_i64_ptr,
        last: __wrap_iter_const_i64_ptr,
    ) -> *mut Self {
        // TODO(clemensb): If the iterator returns an integral or POD value smaller
        // than size_t we can combine multiple elements together to get better
        // hashing performance.
        while !op_eq___wrap_iter_const_i64_ptr_ref(first, last) {
            Self::Add_i64(this, *first.op_deref());
            __wrap_iter_const_i64_ptr::op_inc(&raw mut first);
        }
        this
    }

    #[inline]
    pub unsafe fn AddRange___wrap_iter_const_i16_ptr(
        this: *mut Self,
        mut first: __wrap_iter_const_i16_ptr,
        last: __wrap_iter_const_i16_ptr,
    ) -> *mut Self {
        // TODO(clemensb): If the iterator returns an integral or POD value smaller
        // than size_t we can combine multiple elements together to get better
        // hashing performance.
        while !op_eq___wrap_iter_const_i16_ptr_ref(first, last) {
            Self::Add_i16(this, *first.op_deref());
            __wrap_iter_const_i16_ptr::op_inc(&raw mut first);
        }
        this
    }

    #[inline]
    pub unsafe fn AddRange___wrap_iter_const_i8_ptr(
        this: *mut Self,
        mut first: __wrap_iter_const_i8_ptr,
        last: __wrap_iter_const_i8_ptr,
    ) -> *mut Self {
        // TODO(clemensb): If the iterator returns an integral or POD value smaller
        // than size_t we can combine multiple elements together to get better
        // hashing performance.
        while !op_eq___wrap_iter_const_i8_ptr_ref(first, last) {
            Self::base_Add_i8_i8_ref_128_c38f9(this, *first.op_deref());
            __wrap_iter_const_i8_ptr::op_inc(&raw mut first);
        }
        this
    }

    #[inline]
    pub unsafe fn AddRange___wrap_iter_const_u32_ptr(
        this: *mut Self,
        mut first: __wrap_iter_const_u32_ptr,
        last: __wrap_iter_const_u32_ptr,
    ) -> *mut Self {
        // TODO(clemensb): If the iterator returns an integral or POD value smaller
        // than size_t we can combine multiple elements together to get better
        // hashing performance.
        while !op_eq___wrap_iter_const_u32_ptr_ref(first, last) {
            Self::Add_u32(this, *first.op_deref());
            __wrap_iter_const_u32_ptr::op_inc(&raw mut first);
        }
        this
    }

    #[inline]
    pub unsafe fn AddRange___wrap_iter_const_usize_ptr(
        this: *mut Self,
        mut first: __wrap_iter_const_usize_ptr,
        last: __wrap_iter_const_usize_ptr,
    ) -> *mut Self {
        // TODO(clemensb): If the iterator returns an integral or POD value smaller
        // than size_t we can combine multiple elements together to get better
        // hashing performance.
        while !op_eq___wrap_iter_const_usize_ptr_ref(first, last) {
            Self::Add_usize(this, *first.op_deref());
            __wrap_iter_const_usize_ptr::op_inc(&raw mut first);
        }
        this
    }

    #[inline]
    pub unsafe fn AddRange___wrap_iter_const_u64_ptr(
        this: *mut Self,
        mut first: __wrap_iter_const_u64_ptr,
        last: __wrap_iter_const_u64_ptr,
    ) -> *mut Self {
        // TODO(clemensb): If the iterator returns an integral or POD value smaller
        // than size_t we can combine multiple elements together to get better
        // hashing performance.
        while !op_eq___wrap_iter_const_u64_ptr_ref(first, last) {
            Self::Add_u64(this, *first.op_deref());
            __wrap_iter_const_u64_ptr::op_inc(&raw mut first);
        }
        this
    }

    #[inline]
    pub unsafe fn AddRange___wrap_iter_const_u16_ptr(
        this: *mut Self,
        mut first: __Cr___wrap_iter_const_u16_ptr_b8fd7,
        last: __Cr___wrap_iter_const_u16_ptr_b8fd7,
    ) -> *mut Self {
        // TODO(clemensb): If the iterator returns an integral or POD value smaller
        // than size_t we can combine multiple elements together to get better
        // hashing performance.
        while !__Cr_op_eq___wrap_iter_const_u16_ptr_ref___wrap_iter_const_8addc(first, last) {
            Self::Add_u16(this, *first.op_deref());
            __Cr___wrap_iter_const_u16_ptr_b8fd7::op_inc(&raw mut first);
        }
        this
    }

    #[inline]
    pub unsafe fn AddRange___wrap_iter_const_Foo_ptr(
        this: *mut Self,
        mut first: __wrap_iter_const_Foo_ptr,
        last: __wrap_iter_const_Foo_ptr,
    ) -> *mut Self {
        // TODO(clemensb): If the iterator returns an integral or POD value smaller
        // than size_t we can combine multiple elements together to get better
        // hashing performance.
        while !op_eq___wrap_iter_const_Foo_ptr_ref(first, last) {
            Self::Add_Foo(this, first.op_deref());
            __wrap_iter_const_Foo_ptr::op_inc(&raw mut first);
        }
        this
    }

    #[inline]
    pub unsafe fn AddRange___wrap_iter_f64_ptr(
        this: *mut Self,
        mut first: __wrap_iter_f64_ptr,
        last: __wrap_iter_f64_ptr,
    ) -> *mut Self {
        // TODO(clemensb): If the iterator returns an integral or POD value smaller
        // than size_t we can combine multiple elements together to get better
        // hashing performance.
        while !op_eq___wrap_iter_f64_ptr_ref(first, last) {
            Self::Add_f64(this, *first.op_deref());
            __wrap_iter_f64_ptr::op_inc(&raw mut first);
        }
        this
    }

    #[inline]
    pub unsafe fn AddRange___wrap_iter_f32_ptr(
        this: *mut Self,
        mut first: __wrap_iter_f32_ptr,
        last: __wrap_iter_f32_ptr,
    ) -> *mut Self {
        // TODO(clemensb): If the iterator returns an integral or POD value smaller
        // than size_t we can combine multiple elements together to get better
        // hashing performance.
        while !op_eq___wrap_iter_f32_ptr_ref(first, last) {
            Self::Add_f32(this, *first.op_deref());
            __wrap_iter_f32_ptr::op_inc(&raw mut first);
        }
        this
    }

    #[inline]
    pub unsafe fn AddRange___wrap_iter_i32_ptr(
        this: *mut Self,
        mut first: __wrap_iter_i32_ptr,
        last: __wrap_iter_i32_ptr,
    ) -> *mut Self {
        // TODO(clemensb): If the iterator returns an integral or POD value smaller
        // than size_t we can combine multiple elements together to get better
        // hashing performance.
        while !op_eq___wrap_iter_i32_ptr_ref(first, last) {
            Self::Add_i32(this, *first.op_deref());
            __wrap_iter_i32_ptr::op_inc(&raw mut first);
        }
        this
    }

    #[inline]
    pub unsafe fn AddRange___wrap_iter_isize_ptr(
        this: *mut Self,
        mut first: __wrap_iter_isize_ptr,
        last: __wrap_iter_isize_ptr,
    ) -> *mut Self {
        // TODO(clemensb): If the iterator returns an integral or POD value smaller
        // than size_t we can combine multiple elements together to get better
        // hashing performance.
        while !op_eq(first, last) {
            Self::Add_isize(this, *first.op_deref());
            __wrap_iter_isize_ptr::op_inc(&raw mut first);
        }
        this
    }

    #[inline]
    pub unsafe fn AddRange___wrap_iter_i64_ptr(
        this: *mut Self,
        mut first: __wrap_iter_i64_ptr,
        last: __wrap_iter_i64_ptr,
    ) -> *mut Self {
        // TODO(clemensb): If the iterator returns an integral or POD value smaller
        // than size_t we can combine multiple elements together to get better
        // hashing performance.
        while !op_eq___wrap_iter_i64_ptr_ref(first, last) {
            Self::Add_i64(this, *first.op_deref());
            __wrap_iter_i64_ptr::op_inc(&raw mut first);
        }
        this
    }

    #[inline]
    pub unsafe fn AddRange___wrap_iter_i16_ptr(
        this: *mut Self,
        mut first: __wrap_iter_i16_ptr,
        last: __wrap_iter_i16_ptr,
    ) -> *mut Self {
        // TODO(clemensb): If the iterator returns an integral or POD value smaller
        // than size_t we can combine multiple elements together to get better
        // hashing performance.
        while !op_eq___wrap_iter_i16_ptr_ref(first, last) {
            Self::Add_i16(this, *first.op_deref());
            __wrap_iter_i16_ptr::op_inc(&raw mut first);
        }
        this
    }

    #[inline]
    pub unsafe fn AddRange___wrap_iter_i8_ptr(
        this: *mut Self,
        mut first: __wrap_iter_i8_ptr,
        last: __wrap_iter_i8_ptr,
    ) -> *mut Self {
        // TODO(clemensb): If the iterator returns an integral or POD value smaller
        // than size_t we can combine multiple elements together to get better
        // hashing performance.
        while !op_eq___wrap_iter_i8_ptr_ref(first, last) {
            Self::base_Add_i8_i8_ref_128_c38f9(this, *first.op_deref());
            __wrap_iter_i8_ptr::op_inc(&raw mut first);
        }
        this
    }

    #[inline]
    pub unsafe fn AddRange___wrap_iter_u32_ptr(
        this: *mut Self,
        mut first: __wrap_iter_u32_ptr,
        last: __wrap_iter_u32_ptr,
    ) -> *mut Self {
        // TODO(clemensb): If the iterator returns an integral or POD value smaller
        // than size_t we can combine multiple elements together to get better
        // hashing performance.
        while !op_eq___wrap_iter_u32_ptr_ref(first, last) {
            Self::Add_u32(this, *first.op_deref());
            __wrap_iter_u32_ptr::op_inc(&raw mut first);
        }
        this
    }

    #[inline]
    pub unsafe fn AddRange___wrap_iter_usize_ptr(
        this: *mut Self,
        mut first: __wrap_iter_usize_ptr,
        last: __wrap_iter_usize_ptr,
    ) -> *mut Self {
        // TODO(clemensb): If the iterator returns an integral or POD value smaller
        // than size_t we can combine multiple elements together to get better
        // hashing performance.
        while !crate::lib::__iterator::wrap_iter::op_eq(first, last) {
            Self::Add_usize(this, *first.__Cr_op_deref_const_74620());
            __wrap_iter_usize_ptr::__Cr_op_inc_53a73(&raw mut first);
        }
        this
    }

    #[inline]
    pub unsafe fn AddRange___wrap_iter_u64_ptr(
        this: *mut Self,
        mut first: __wrap_iter_u64_ptr,
        last: __wrap_iter_u64_ptr,
    ) -> *mut Self {
        // TODO(clemensb): If the iterator returns an integral or POD value smaller
        // than size_t we can combine multiple elements together to get better
        // hashing performance.
        while !op_eq___wrap_iter_u64_ptr_ref(first, last) {
            Self::Add_u64(this, *first.op_deref());
            __wrap_iter_u64_ptr::op_inc(&raw mut first);
        }
        this
    }

    #[inline]
    pub unsafe fn AddRange___wrap_iter_u16_ptr(
        this: *mut Self,
        mut first: __Cr___wrap_iter_u16_ptr_d44c5,
        last: __Cr___wrap_iter_u16_ptr_d44c5,
    ) -> *mut Self {
        // TODO(clemensb): If the iterator returns an integral or POD value smaller
        // than size_t we can combine multiple elements together to get better
        // hashing performance.
        while !op_eq___wrap_iter_u16_ptr_ref(first, last) {
            Self::Add_u16(this, *first.op_deref());
            __Cr___wrap_iter_u16_ptr_d44c5::op_inc(&raw mut first);
        }
        this
    }

    #[inline]
    pub unsafe fn AddRange_u32_ptr(this: *mut Self, mut first: *mut u32, last: *mut u32) -> *mut Self {
        // TODO(clemensb): If the iterator returns an integral or POD value smaller
        // than size_t we can combine multiple elements together to get better
        // hashing performance.
        while first != last {
            Self::Add_u32(this, *first);
            first = first.add(1);
        }
        this
    }

    #[inline]
    pub unsafe fn AddRange_usize_ptr(this: *mut Self, mut first: *mut usize, last: *mut usize) -> *mut Self {
        // TODO(clemensb): If the iterator returns an integral or POD value smaller
        // than size_t we can combine multiple elements together to get better
        // hashing performance.
        while first != last {
            Self::Add_usize(this, *first);
            first = first.add(1);
        }
        this
    }

    #[inline]
    pub unsafe fn AddRange_u64_ptr(this: *mut Self, mut first: *mut u64, last: *mut u64) -> *mut Self {
        // TODO(clemensb): If the iterator returns an integral or POD value smaller
        // than size_t we can combine multiple elements together to get better
        // hashing performance.
        while first != last {
            Self::Add_u64(this, *first);
            first = first.add(1);
        }
        this
    }

    #[inline]
    pub unsafe fn AddRange_u16_ptr(this: *mut Self, mut first: *mut u16, last: *mut u16) -> *mut Self {
        // TODO(clemensb): If the iterator returns an integral or POD value smaller
        // than size_t we can combine multiple elements together to get better
        // hashing performance.
        while first != last {
            Self::Add_u16(this, *first);
            first = first.add(1);
        }
        this
    }

    #[inline]
    pub unsafe fn AddRange_Foo_ptr(this: *mut Self, mut first: *mut Foo, last: *mut Foo) -> *mut Self {
        // TODO(clemensb): If the iterator returns an integral or POD value smaller
        // than size_t we can combine multiple elements together to get better
        // hashing performance.
        while first != last {
            Self::Add_Foo(this, first);
            first = first.add(1);
        }
        this
    }

    // Hash multiple values and combine their hashes.
    #[inline]
    pub unsafe fn Combine_i32_f64(ts: i32, ts_2: *const f64) -> usize {
        let mut hasher = Self::new();
        Self::Add_i32(&raw mut hasher, ts);
        Self::Add_f64(&raw mut hasher, *ts_2);
        hasher.hash()
    }

    #[inline]
    pub unsafe fn Combine_i32_i32_i32_i32(ts: i32, ts_2: *const i32, ts_3: *const i32, ts_4: *const i32) -> usize {
        let mut hasher = Self::new();
        Self::Add_i32(&raw mut hasher, ts);
        Self::Add_i32(&raw mut hasher, *ts_2);
        Self::Add_i32(&raw mut hasher, *ts_3);
        Self::Add_i32(&raw mut hasher, *ts_4);
        hasher.hash()
    }

    #[inline]
    pub unsafe fn Combine_span_const_f64_128(ts: span_const_f64_128) -> usize {
        let mut hasher = Self::new();
        Self::Add_span_const_f64_128(&raw mut hasher, ts);
        hasher.hash()
    }

    #[inline]
    pub unsafe fn Combine_span_const_f64(ts: span_const_f64) -> usize {
        let mut hasher = Self::new();
        Self::Add_span_const_f64(&raw mut hasher, ts);
        hasher.hash()
    }

    #[inline]
    pub unsafe fn Combine_span_const_f32_128(ts: span_const_f32_128) -> usize {
        let mut hasher = Self::new();
        Self::Add_span_const_f32_128(&raw mut hasher, ts);
        hasher.hash()
    }

    #[inline]
    pub unsafe fn Combine_span_const_f32(ts: span_const_f32) -> usize {
        let mut hasher = Self::new();
        Self::Add_span_const_f32(&raw mut hasher, ts);
        hasher.hash()
    }

    #[inline]
    pub unsafe fn Combine_span_const_i32_128(ts: span_const_i32_128) -> usize {
        let mut hasher = Self::new();
        Self::Add_span_const_i32_128(&raw mut hasher, ts);
        hasher.hash()
    }

    #[inline]
    pub unsafe fn Combine_span_const_i32(ts: span_const_i32) -> usize {
        let mut hasher = Self::new();
        Self::Add_span_const_i32(&raw mut hasher, ts);
        hasher.hash()
    }

    #[inline]
    pub unsafe fn Combine_span_const_i64_128(ts: span_const_i64_128) -> usize {
        let mut hasher = Self::new();
        Self::Add_span_const_i64_128(&raw mut hasher, ts);
        hasher.hash()
    }

    #[inline]
    pub unsafe fn Combine_span_const_i64(ts: span_const_i64) -> usize {
        let mut hasher = Self::new();
        Self::Add_span_const_i64(&raw mut hasher, ts);
        hasher.hash()
    }

    #[inline]
    pub unsafe fn Combine_span_const_isize_128(ts: span_const_isize_128) -> usize {
        let mut hasher = Self::new();
        Self::Add_span_const_isize_128(&raw mut hasher, ts);
        hasher.hash()
    }

    #[inline]
    pub unsafe fn Combine_span_const_isize(ts: span_const_isize) -> usize {
        let mut hasher = Self::new();
        Self::Add_span_const_isize(&raw mut hasher, ts);
        hasher.hash()
    }

    #[inline]
    pub unsafe fn Combine_span_const_i16_128(ts: span_const_i16_128) -> usize {
        let mut hasher = Self::new();
        Self::Add_span_const_i16_128(&raw mut hasher, ts);
        hasher.hash()
    }

    #[inline]
    pub unsafe fn Combine_span_const_i16(ts: span_const_i16) -> usize {
        let mut hasher = Self::new();
        Self::Add_span_const_i16(&raw mut hasher, ts);
        hasher.hash()
    }

    #[inline]
    pub unsafe fn Combine_span_const_i8_128(ts: span_const_i8_128) -> usize {
        let mut hasher = Self::new();
        Self::Add_span_const_i8_128(&raw mut hasher, ts);
        hasher.hash()
    }

    #[inline]
    pub unsafe fn Combine_span_const_i8(ts: span_const_i8) -> usize {
        let mut hasher = Self::new();
        Self::Add_span_const_i8(&raw mut hasher, ts);
        hasher.hash()
    }

    #[inline]
    pub unsafe fn Combine_span_const_u8_128(ts: span_const_u8_128) -> usize {
        let mut hasher = Self::new();
        Self::Add_span_const_u8_128(&raw mut hasher, ts);
        hasher.hash()
    }

    #[inline]
    pub unsafe fn Combine_span_const_u8(ts: span_const_u8) -> usize {
        let mut hasher = Self::new();
        Self::Add_span_const_u8(&raw mut hasher, ts);
        hasher.hash()
    }

    #[inline]
    pub unsafe fn Combine_span_const_u32_128(ts: span_const_u32_128) -> usize {
        let mut hasher = Self::new();
        Self::Add_span_const_u32_128(&raw mut hasher, ts);
        hasher.hash()
    }

    #[inline]
    pub unsafe fn Combine_span_const_u32(ts: span_const_u32) -> usize {
        let mut hasher = Self::new();
        Self::Add_span_const_u32(&raw mut hasher, ts);
        hasher.hash()
    }

    #[inline]
    pub unsafe fn Combine_span_const_u64_128(ts: span_const_u64_128) -> usize {
        let mut hasher = Self::new();
        Self::Add_span_const_u64_128(&raw mut hasher, ts);
        hasher.hash()
    }

    #[inline]
    pub unsafe fn Combine_span_const_u64(ts: span_const_u64) -> usize {
        let mut hasher = Self::new();
        Self::Add_span_const_u64(&raw mut hasher, ts);
        hasher.hash()
    }

    #[inline]
    pub unsafe fn Combine_span_const_usize_128(ts: span_const_usize_128) -> usize {
        let mut hasher = Self::new();
        Self::Add_span_const_usize_128(&raw mut hasher, ts);
        hasher.hash()
    }

    #[inline]
    pub unsafe fn Combine_span_const_usize(ts: span_const_usize) -> usize {
        let mut hasher = Self::new();
        Self::Add_span_const_usize(&raw mut hasher, ts);
        hasher.hash()
    }

    #[inline]
    pub unsafe fn Combine_span_const_u16_128(ts: span_const_u16_128) -> usize {
        let mut hasher = Self::new();
        Self::Add_span_const_u16_128(&raw mut hasher, ts);
        hasher.hash()
    }

    #[inline]
    pub unsafe fn Combine_span_const_u16(ts: span_const_u16) -> usize {
        let mut hasher = Self::new();
        Self::Add_span_const_u16(&raw mut hasher, ts);
        hasher.hash()
    }

    #[inline]
    pub unsafe fn Combine_span_f64_0(ts: span_f64_0) -> usize {
        let mut hasher = Self::new();
        Self::Add_span_f64_0(&raw mut hasher, ts);
        hasher.hash()
    }

    #[inline]
    pub unsafe fn Combine_span_f64_128(ts: span_f64_128) -> usize {
        let mut hasher = Self::new();
        Self::Add_span_f64_128(&raw mut hasher, ts);
        hasher.hash()
    }

    #[inline]
    pub unsafe fn Combine_span_f64(ts: span_f64) -> usize {
        let mut hasher = Self::new();
        Self::Add_span_f64(&raw mut hasher, ts);
        hasher.hash()
    }

    #[inline]
    pub unsafe fn Combine_span_f32_0(ts: span_f32_0) -> usize {
        let mut hasher = Self::new();
        Self::Add_span_f32_0(&raw mut hasher, ts);
        hasher.hash()
    }

    #[inline]
    pub unsafe fn Combine_span_f32_128(ts: span_f32_128) -> usize {
        let mut hasher = Self::new();
        Self::Add_span_f32_128(&raw mut hasher, ts);
        hasher.hash()
    }

    #[inline]
    pub unsafe fn Combine_span_f32(ts: span_f32) -> usize {
        let mut hasher = Self::new();
        Self::Add_span_f32(&raw mut hasher, ts);
        hasher.hash()
    }

    #[inline]
    pub unsafe fn Combine_span_i32_0(ts: span_i32_0) -> usize {
        let mut hasher = Self::new();
        Self::Add_span_i32_0(&raw mut hasher, ts);
        hasher.hash()
    }

    #[inline]
    pub unsafe fn Combine_span_i32_128(ts: span_i32_128) -> usize {
        let mut hasher = Self::new();
        Self::Add_span_i32_128(&raw mut hasher, ts);
        hasher.hash()
    }

    #[inline]
    pub unsafe fn Combine_span_i32(ts: span_i32) -> usize {
        let mut hasher = Self::new();
        Self::Add_span_i32(&raw mut hasher, ts);
        hasher.hash()
    }

    #[inline]
    pub unsafe fn Combine_span_i64_0(ts: span_i64_0) -> usize {
        let mut hasher = Self::new();
        Self::Add_span_i64_0(&raw mut hasher, ts);
        hasher.hash()
    }

    #[inline]
    pub unsafe fn Combine_span_i64_128(ts: span_i64_128) -> usize {
        let mut hasher = Self::new();
        Self::Add_span_i64_128(&raw mut hasher, ts);
        hasher.hash()
    }

    #[inline]
    pub unsafe fn Combine_span_i64(ts: span_i64) -> usize {
        let mut hasher = Self::new();
        Self::Add_span_i64(&raw mut hasher, ts);
        hasher.hash()
    }

    #[inline]
    pub unsafe fn Combine_span_isize_0(ts: span_isize_0) -> usize {
        let mut hasher = Self::new();
        Self::Add_span_isize_0(&raw mut hasher, ts);
        hasher.hash()
    }

    #[inline]
    pub unsafe fn Combine_span_isize_128(ts: span_isize_128) -> usize {
        let mut hasher = Self::new();
        Self::Add_span_isize_128(&raw mut hasher, ts);
        hasher.hash()
    }

    #[inline]
    pub unsafe fn Combine_span_isize(ts: span_isize) -> usize {
        let mut hasher = Self::new();
        Self::Add_span_isize(&raw mut hasher, ts);
        hasher.hash()
    }

    #[inline]
    pub unsafe fn Combine_span_i16_0(ts: span_i16_0) -> usize {
        let mut hasher = Self::new();
        Self::Add_span_i16_0(&raw mut hasher, ts);
        hasher.hash()
    }

    #[inline]
    pub unsafe fn Combine_span_i16_128(ts: span_i16_128) -> usize {
        let mut hasher = Self::new();
        Self::Add_span_i16_128(&raw mut hasher, ts);
        hasher.hash()
    }

    #[inline]
    pub unsafe fn Combine_span_i16(ts: span_i16) -> usize {
        let mut hasher = Self::new();
        Self::Add_span_i16(&raw mut hasher, ts);
        hasher.hash()
    }

    #[inline]
    pub unsafe fn Combine_span_i8_0(ts: span_i8_0) -> usize {
        let mut hasher = Self::new();
        Self::Add_span_i8_0(&raw mut hasher, ts);
        hasher.hash()
    }

    #[inline]
    pub unsafe fn Combine_span_i8_128(ts: span_i8_128) -> usize {
        let mut hasher = Self::new();
        Self::Add_span_i8_128(&raw mut hasher, ts);
        hasher.hash()
    }

    #[inline]
    pub unsafe fn Combine_span_i8(ts: span_i8) -> usize {
        let mut hasher = Self::new();
        Self::Add_span_i8(&raw mut hasher, ts);
        hasher.hash()
    }

    #[inline]
    pub unsafe fn Combine_span_u8_0(ts: span_u8_0) -> usize {
        let mut hasher = Self::new();
        Self::Add_span_u8_0(&raw mut hasher, ts);
        hasher.hash()
    }

    #[inline]
    pub unsafe fn Combine_span_u8_128(ts: span_u8_128) -> usize {
        let mut hasher = Self::new();
        Self::Add_span_u8_128(&raw mut hasher, ts);
        hasher.hash()
    }

    #[inline]
    pub unsafe fn Combine_span_u8(ts: span_u8) -> usize {
        let mut hasher = Self::new();
        Self::Add_span_u8(&raw mut hasher, ts);
        hasher.hash()
    }

    #[inline]
    pub unsafe fn Combine_span_u32_0(ts: span_u32_0) -> usize {
        let mut hasher = Self::new();
        Self::Add_span_u32_0(&raw mut hasher, ts);
        hasher.hash()
    }

    #[inline]
    pub unsafe fn Combine_span_u32_128(ts: span_u32_128) -> usize {
        let mut hasher = Self::new();
        Self::Add_span_u32_128(&raw mut hasher, ts);
        hasher.hash()
    }

    #[inline]
    pub unsafe fn Combine_span_u32(ts: span_u32) -> usize {
        let mut hasher = Self::new();
        Self::Add_span_u32(&raw mut hasher, ts);
        hasher.hash()
    }

    #[inline]
    pub unsafe fn Combine_span_u64_0(ts: span_u64_0) -> usize {
        let mut hasher = Self::new();
        Self::Add_span_u64_0(&raw mut hasher, ts);
        hasher.hash()
    }

    #[inline]
    pub unsafe fn Combine_span_u64_128(ts: span_u64_128) -> usize {
        let mut hasher = Self::new();
        Self::Add_span_u64_128(&raw mut hasher, ts);
        hasher.hash()
    }

    #[inline]
    pub unsafe fn Combine_span_u64(ts: span_u64) -> usize {
        let mut hasher = Self::new();
        Self::Add_span_u64(&raw mut hasher, ts);
        hasher.hash()
    }

    #[inline]
    pub unsafe fn Combine_span_usize_0(ts: span_usize_0) -> usize {
        let mut hasher = Self::new();
        Self::Add_span_usize_0(&raw mut hasher, ts);
        hasher.hash()
    }

    #[inline]
    pub unsafe fn Combine_span_usize_128(ts: span_usize_128) -> usize {
        let mut hasher = Self::new();
        Self::Add_span_usize_128(&raw mut hasher, ts);
        hasher.hash()
    }

    #[inline]
    pub unsafe fn Combine_span_usize(ts: span_usize) -> usize {
        let mut hasher = Self::new();
        Self::Add_span_usize(&raw mut hasher, ts);
        hasher.hash()
    }

    #[inline]
    pub unsafe fn Combine_span_u16_0(ts: span_u16_0) -> usize {
        let mut hasher = Self::new();
        Self::Add_span_u16_0(&raw mut hasher, ts);
        hasher.hash()
    }

    #[inline]
    pub unsafe fn Combine_span_u16_128(ts: span_u16_128) -> usize {
        let mut hasher = Self::new();
        Self::Add_span_u16_128(&raw mut hasher, ts);
        hasher.hash()
    }

    #[inline]
    pub unsafe fn Combine_span_u16(ts: span_u16) -> usize {
        let mut hasher = Self::new();
        Self::Add_span_u16(&raw mut hasher, ts);
        hasher.hash()
    }
}

#[inline(always)]
pub unsafe fn hash_value_f64_128_f64_array_ref(v: *mut [f64; 128]) -> usize {
    (*Hasher::AddRange_f64_ptr(&mut Hasher::new(), v as *mut f64, (v as *mut f64).add(128))).hash()
}

#[inline(always)]
pub unsafe fn hash_value_f32_128_f32_array_ref(v: *mut [f32; 128]) -> usize {
    (*Hasher::AddRange_f32_ptr(&mut Hasher::new(), v as *mut f32, (v as *mut f32).add(128))).hash()
}

#[inline(always)]
pub unsafe fn hash_value_i32_128_i32_array_ref(v: *mut [i32; 128]) -> usize {
    (*Hasher::AddRange_i32_ptr(&mut Hasher::new(), v as *mut i32, (v as *mut i32).add(128))).hash()
}

#[inline(always)]
pub unsafe fn hash_value_i64_128_i64_array_ref(v: *mut [i64; 128]) -> usize {
    (*Hasher::AddRange_i64_ptr(&mut Hasher::new(), v as *mut i64, (v as *mut i64).add(128))).hash()
}

#[inline(always)]
pub unsafe fn hash_value_isize_128_isize_array_ref(v: *mut [isize; 128]) -> usize {
    (*Hasher::AddRange_isize_ptr(&mut Hasher::new(), v as *mut isize, (v as *mut isize).add(128))).hash()
}

#[inline(always)]
pub unsafe fn hash_value_i16_128_i16_array_ref(v: *mut [i16; 128]) -> usize {
    (*Hasher::AddRange_i16_ptr(&mut Hasher::new(), v as *mut i16, (v as *mut i16).add(128))).hash()
}

#[inline(always)]
pub unsafe fn hash_value_i8_128_i8_array_ref(v: *mut [i8; 128]) -> usize {
    (*Hasher::AddRange_i8_ptr(&mut Hasher::new(), v as *mut i8, (v as *mut i8).add(128))).hash()
}

#[inline(always)]
pub unsafe fn hash_value_u8_128_u8_array_ref(v: *mut [u8; 128]) -> usize {
    (*Hasher::AddRange_u8_ptr(&mut Hasher::new(), v as *mut u8, (v as *mut u8).add(128))).hash()
}

#[inline(always)]
pub unsafe fn hash_value_u32_128_u32_array_ref(v: *mut [u32; 128]) -> usize {
    (*Hasher::AddRange_u32_ptr(&mut Hasher::new(), v as *mut u32, (v as *mut u32).add(128))).hash()
}

#[inline(always)]
pub unsafe fn hash_value_u64_128_u64_array_ref(v: *mut [u64; 128]) -> usize {
    (*Hasher::AddRange_u64_ptr(&mut Hasher::new(), v as *mut u64, (v as *mut u64).add(128))).hash()
}

#[inline(always)]
pub unsafe fn hash_value_usize_128_usize_array_ref(v: *mut [usize; 128]) -> usize {
    (*Hasher::AddRange_usize_ptr(&mut Hasher::new(), v as *mut usize, (v as *mut usize).add(128))).hash()
}

#[inline(always)]
pub unsafe fn hash_value_u16_128_u16_array_ref(v: *mut [u16; 128]) -> usize {
    (*Hasher::AddRange_u16_ptr(&mut Hasher::new(), v as *mut u16, (v as *mut u16).add(128))).hash()
}

#[inline(always)]
pub unsafe fn hash_value_const_f64_128(v: span_const_f64_128) -> usize {
    (*Hasher::AddRange___wrap_iter_const_f64_ptr(&mut Hasher::new(), v.begin(), v.end())).hash()
}

#[inline(always)]
pub unsafe fn hash_value_const_f64_18446744073709551615(v: span_const_f64) -> usize {
    (*Hasher::AddRange___wrap_iter_const_f64_ptr(&mut Hasher::new(), v.begin(), v.end())).hash()
}

#[inline(always)]
pub unsafe fn hash_value_const_f32_128(v: span_const_f32_128) -> usize {
    (*Hasher::AddRange___wrap_iter_const_f32_ptr(&mut Hasher::new(), v.begin(), v.end())).hash()
}

#[inline(always)]
pub unsafe fn hash_value_const_f32_18446744073709551615(v: span_const_f32) -> usize {
    (*Hasher::AddRange___wrap_iter_const_f32_ptr(&mut Hasher::new(), v.begin(), v.end())).hash()
}

#[inline(always)]
pub unsafe fn hash_value_const_i32_128(v: span_const_i32_128) -> usize {
    (*Hasher::AddRange___wrap_iter_const_i32_ptr(&mut Hasher::new(), v.begin(), v.end())).hash()
}

#[inline(always)]
pub unsafe fn hash_value_const_i32_18446744073709551615(v: span_const_i32) -> usize {
    (*Hasher::AddRange___wrap_iter_const_i32_ptr(&mut Hasher::new(), v.begin(), v.end())).hash()
}

#[inline(always)]
pub unsafe fn hash_value_const_i64_128(v: span_const_i64_128) -> usize {
    (*Hasher::AddRange___wrap_iter_const_i64_ptr(&mut Hasher::new(), v.begin(), v.end())).hash()
}

#[inline(always)]
pub unsafe fn hash_value_const_i64_18446744073709551615(v: span_const_i64) -> usize {
    (*Hasher::AddRange___wrap_iter_const_i64_ptr(&mut Hasher::new(), v.begin(), v.end())).hash()
}

#[inline(always)]
pub unsafe fn hash_value_const_isize_128(v: span_const_isize_128) -> usize {
    (*Hasher::AddRange___wrap_iter_const_isize_ptr(&mut Hasher::new(), v.begin(), v.end())).hash()
}

#[inline(always)]
pub unsafe fn hash_value_const_isize_18446744073709551615(v: span_const_isize) -> usize {
    (*Hasher::AddRange___wrap_iter_const_isize_ptr(&mut Hasher::new(), v.begin(), v.end())).hash()
}

#[inline(always)]
pub unsafe fn hash_value_const_i16_128(v: span_const_i16_128) -> usize {
    (*Hasher::AddRange___wrap_iter_const_i16_ptr(&mut Hasher::new(), v.begin(), v.end())).hash()
}

#[inline(always)]
pub unsafe fn hash_value_const_i16_18446744073709551615(v: span_const_i16) -> usize {
    (*Hasher::AddRange___wrap_iter_const_i16_ptr(&mut Hasher::new(), v.begin(), v.end())).hash()
}

#[inline(always)]
pub unsafe fn hash_value_const_i8_128(v: span_const_i8_128) -> usize {
    (*Hasher::AddRange___wrap_iter_const_i8_ptr(&mut Hasher::new(), v.begin(), v.end())).hash()
}

#[inline(always)]
pub unsafe fn hash_value_const_i8_18446744073709551615(v: span_const_i8) -> usize {
    (*Hasher::AddRange___wrap_iter_const_i8_ptr(&mut Hasher::new(), v.begin(), v.end())).hash()
}

#[inline(always)]
pub unsafe fn hash_value_const_u8_128(v: span_const_u8_128) -> usize {
    (*Hasher::AddRange___wrap_iter_const_u8_ptr(&mut Hasher::new(), v.begin(), v.end())).hash()
}

#[inline(always)]
pub unsafe fn hash_value_const_u8_18446744073709551615(v: span_const_u8) -> usize {
    (*Hasher::AddRange___wrap_iter_const_u8_ptr(&mut Hasher::new(), v.begin(), v.end())).hash()
}

#[inline(always)]
pub unsafe fn hash_value_const_u32_128(v: span_const_u32_128) -> usize {
    (*Hasher::AddRange___wrap_iter_const_u32_ptr(&mut Hasher::new(), v.begin(), v.end())).hash()
}

#[inline(always)]
pub unsafe fn hash_value_const_u32_18446744073709551615(v: span_const_u32) -> usize {
    (*Hasher::AddRange___wrap_iter_const_u32_ptr(&mut Hasher::new(), v.begin(), v.end())).hash()
}

#[inline(always)]
pub unsafe fn hash_value_const_u64_128(v: span_const_u64_128) -> usize {
    (*Hasher::AddRange___wrap_iter_const_u64_ptr(&mut Hasher::new(), v.begin(), v.end())).hash()
}

#[inline(always)]
pub unsafe fn hash_value_const_u64_18446744073709551615(v: span_const_u64) -> usize {
    (*Hasher::AddRange___wrap_iter_const_u64_ptr(&mut Hasher::new(), v.begin(), v.end())).hash()
}

#[inline(always)]
pub unsafe fn hash_value_const_usize_128(v: span_const_usize_128) -> usize {
    (*Hasher::AddRange___wrap_iter_const_usize_ptr(&mut Hasher::new(), v.begin(), v.end())).hash()
}

#[inline(always)]
pub unsafe fn hash_value_const_usize_18446744073709551615(v: span_const_usize) -> usize {
    (*Hasher::AddRange___wrap_iter_const_usize_ptr(&mut Hasher::new(), v.begin(), v.end())).hash()
}

#[inline(always)]
pub unsafe fn hash_value_const_u16_128(v: span_const_u16_128) -> usize {
    (*Hasher::AddRange___wrap_iter_const_u16_ptr(&mut Hasher::new(), v.begin(), v.end())).hash()
}

#[inline(always)]
pub unsafe fn hash_value_const_u16_18446744073709551615(v: span_const_u16) -> usize {
    (*Hasher::AddRange___wrap_iter_const_u16_ptr(&mut Hasher::new(), v.begin(), v.end())).hash()
}

#[inline(always)]
pub unsafe fn hash_value_const_Foo_18446744073709551615(v: span_const_Foo) -> usize {
    (*Hasher::AddRange___wrap_iter_const_Foo_ptr(&mut Hasher::new(), v.begin(), v.end())).hash()
}

#[inline(always)]
pub unsafe fn hash_value_f64_0(v: span_f64_0) -> usize {
    (*Hasher::AddRange___wrap_iter_f64_ptr(&mut Hasher::new(), v.begin(), v.end())).hash()
}

#[inline(always)]
pub unsafe fn hash_value_f64_128(v: span_f64_128) -> usize {
    (*Hasher::AddRange___wrap_iter_f64_ptr(&mut Hasher::new(), v.begin(), v.end())).hash()
}

#[inline(always)]
pub unsafe fn hash_value_f64_18446744073709551615(v: span_f64) -> usize {
    (*Hasher::AddRange___wrap_iter_f64_ptr(&mut Hasher::new(), v.begin(), v.end())).hash()
}

#[inline(always)]
pub unsafe fn hash_value_f32_0(v: span_f32_0) -> usize {
    (*Hasher::AddRange___wrap_iter_f32_ptr(&mut Hasher::new(), v.begin(), v.end())).hash()
}

#[inline(always)]
pub unsafe fn hash_value_f32_128(v: span_f32_128) -> usize {
    (*Hasher::AddRange___wrap_iter_f32_ptr(&mut Hasher::new(), v.begin(), v.end())).hash()
}

#[inline(always)]
pub unsafe fn hash_value_f32_18446744073709551615(v: span_f32) -> usize {
    (*Hasher::AddRange___wrap_iter_f32_ptr(&mut Hasher::new(), v.begin(), v.end())).hash()
}

#[inline(always)]
pub unsafe fn hash_value_i32_0(v: span_i32_0) -> usize {
    (*Hasher::AddRange___wrap_iter_i32_ptr(&mut Hasher::new(), v.begin(), v.end())).hash()
}

#[inline(always)]
pub unsafe fn hash_value_i32_128(v: span_i32_128) -> usize {
    (*Hasher::AddRange___wrap_iter_i32_ptr(&mut Hasher::new(), v.begin(), v.end())).hash()
}

#[inline(always)]
pub unsafe fn hash_value_i32_18446744073709551615(v: span_i32) -> usize {
    (*Hasher::AddRange___wrap_iter_i32_ptr(&mut Hasher::new(), v.begin(), v.end())).hash()
}

#[inline(always)]
pub unsafe fn hash_value_i64_0(v: span_i64_0) -> usize {
    (*Hasher::AddRange___wrap_iter_i64_ptr(&mut Hasher::new(), v.begin(), v.end())).hash()
}

#[inline(always)]
pub unsafe fn hash_value_i64_128(v: span_i64_128) -> usize {
    (*Hasher::AddRange___wrap_iter_i64_ptr(&mut Hasher::new(), v.begin(), v.end())).hash()
}

#[inline(always)]
pub unsafe fn hash_value_i64_18446744073709551615(v: span_i64) -> usize {
    (*Hasher::AddRange___wrap_iter_i64_ptr(&mut Hasher::new(), v.begin(), v.end())).hash()
}

#[inline(always)]
pub unsafe fn hash_value_isize_0(v: span_isize_0) -> usize {
    (*Hasher::AddRange___wrap_iter_isize_ptr(&mut Hasher::new(), v.begin(), v.end())).hash()
}

#[inline(always)]
pub unsafe fn hash_value_isize_128(v: span_isize_128) -> usize {
    (*Hasher::AddRange___wrap_iter_isize_ptr(&mut Hasher::new(), v.begin(), v.end())).hash()
}

#[inline(always)]
pub unsafe fn hash_value_isize_18446744073709551615(v: span_isize) -> usize {
    (*Hasher::AddRange___wrap_iter_isize_ptr(&mut Hasher::new(), v.begin(), v.end())).hash()
}

#[inline(always)]
pub unsafe fn hash_value_i16_0(v: span_i16_0) -> usize {
    (*Hasher::AddRange___wrap_iter_i16_ptr(&mut Hasher::new(), v.begin(), v.end())).hash()
}

#[inline(always)]
pub unsafe fn hash_value_i16_128(v: span_i16_128) -> usize {
    (*Hasher::AddRange___wrap_iter_i16_ptr(&mut Hasher::new(), v.begin(), v.end())).hash()
}

#[inline(always)]
pub unsafe fn hash_value_i16_18446744073709551615(v: span_i16) -> usize {
    (*Hasher::AddRange___wrap_iter_i16_ptr(&mut Hasher::new(), v.begin(), v.end())).hash()
}

#[inline(always)]
pub unsafe fn hash_value_i8_0(v: span_i8_0) -> usize {
    (*Hasher::AddRange___wrap_iter_i8_ptr(&mut Hasher::new(), v.begin(), v.end())).hash()
}

#[inline(always)]
pub unsafe fn hash_value_i8_128(v: span_i8_128) -> usize {
    (*Hasher::AddRange___wrap_iter_i8_ptr(&mut Hasher::new(), v.begin(), v.end())).hash()
}

#[inline(always)]
pub unsafe fn hash_value_i8_18446744073709551615(v: span_i8) -> usize {
    (*Hasher::AddRange___wrap_iter_i8_ptr(&mut Hasher::new(), v.begin(), v.end())).hash()
}

#[inline(always)]
pub unsafe fn hash_value_u8_0(v: span_u8_0) -> usize {
    (*Hasher::AddRange___wrap_iter_u8_ptr(&mut Hasher::new(), v.begin(), v.end())).hash()
}

#[inline(always)]
pub unsafe fn hash_value_u8_128(v: span_u8_128) -> usize {
    (*Hasher::AddRange___wrap_iter_u8_ptr(&mut Hasher::new(), v.begin(), v.end())).hash()
}

#[inline(always)]
pub unsafe fn hash_value_u8_18446744073709551615(v: span_u8) -> usize {
    (*Hasher::AddRange___wrap_iter_u8_ptr(&mut Hasher::new(), v.begin(), v.end())).hash()
}

#[inline(always)]
pub unsafe fn hash_value_u32_0(v: span_u32_0) -> usize {
    (*Hasher::AddRange___wrap_iter_u32_ptr(&mut Hasher::new(), v.begin(), v.end())).hash()
}

#[inline(always)]
pub unsafe fn hash_value_u32_128(v: span_u32_128) -> usize {
    (*Hasher::AddRange___wrap_iter_u32_ptr(&mut Hasher::new(), v.begin(), v.end())).hash()
}

#[inline(always)]
pub unsafe fn hash_value_u32_18446744073709551615(v: span_u32) -> usize {
    (*Hasher::AddRange___wrap_iter_u32_ptr(&mut Hasher::new(), v.begin(), v.end())).hash()
}

#[inline(always)]
pub unsafe fn hash_value_u64_0(v: span_u64_0) -> usize {
    (*Hasher::AddRange___wrap_iter_u64_ptr(&mut Hasher::new(), v.begin(), v.end())).hash()
}

#[inline(always)]
pub unsafe fn hash_value_u64_128(v: span_u64_128) -> usize {
    (*Hasher::AddRange___wrap_iter_u64_ptr(&mut Hasher::new(), v.begin(), v.end())).hash()
}

#[inline(always)]
pub unsafe fn hash_value_u64_18446744073709551615(v: span_u64) -> usize {
    (*Hasher::AddRange___wrap_iter_u64_ptr(&mut Hasher::new(), v.begin(), v.end())).hash()
}

#[inline(always)]
pub unsafe fn hash_value_usize_0(v: span_usize_0) -> usize {
    (*Hasher::AddRange___wrap_iter_usize_ptr(&mut Hasher::new(), v.begin(), v.end())).hash()
}

#[inline(always)]
pub unsafe fn hash_value_usize_128(v: span_usize_128) -> usize {
    (*Hasher::AddRange___wrap_iter_usize_ptr(&mut Hasher::new(), v.begin(), v.end())).hash()
}

#[inline(always)]
pub unsafe fn hash_value_usize_18446744073709551615(v: span_usize) -> usize {
    (*Hasher::AddRange___wrap_iter_usize_ptr(&mut Hasher::new(), v.begin(), v.end())).hash()
}

#[inline(always)]
pub unsafe fn hash_value_u16_0(v: span_u16_0) -> usize {
    (*Hasher::AddRange___wrap_iter_u16_ptr(&mut Hasher::new(), v.begin(), v.end())).hash()
}

#[inline(always)]
pub unsafe fn hash_value_u16_128(v: span_u16_128) -> usize {
    (*Hasher::AddRange___wrap_iter_u16_ptr(&mut Hasher::new(), v.begin(), v.end())).hash()
}

#[inline(always)]
pub unsafe fn hash_value_u16_18446744073709551615(v: span_u16) -> usize {
    (*Hasher::AddRange___wrap_iter_u16_ptr(&mut Hasher::new(), v.begin(), v.end())).hash()
}

// Define base::hash to call the hash_value function.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_f32 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_i64 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_i16 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_span_const_f64_128 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_span_const_f64 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_span_const_f32_128 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_span_const_f32 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_span_const_i32_128 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_span_const_i32 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_span_const_i64_128 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_span_const_i64 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_span_const_isize_128 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_span_const_isize {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_span_const_i16_128 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_span_const_i16 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_span_const_i8_128 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_span_const_i8 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_span_const_u8_128 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_span_const_u8 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_span_const_u32_128 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_span_const_u32 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_span_const_u64_128 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_span_const_u64 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_span_const_usize_128 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_span_const_usize {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_span_const_u16_128 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_span_const_u16 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_span_const_Foo {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_span_f64_0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_span_f64_128 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_span_f64 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_span_f32_0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_span_f32_128 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_span_f32 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_span_i32_0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_span_i32_128 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_span_i32 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_span_i64_0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_span_i64_128 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_span_i64 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_span_isize_0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_span_isize_128 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_span_isize {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_span_i16_0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_span_i16_128 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_span_i16 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_span_i8_0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_span_i8_128 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_span_i8 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_span_u8_0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_span_u8_128 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_span_u8 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_span_u32_0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_span_u32_128 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_span_u32 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_span_u64_0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_span_u64_128 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_span_u64 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_span_usize_0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_span_usize_128 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_span_usize {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_span_u16_0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_span_u16_128 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_span_u16 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_u64 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_Foo {
    pub _empty: u8,
}

impl hash_f32 {
    #[inline(always)]
    pub unsafe fn call(self, v: f32) -> usize { hash_value_f32(v) }
}

impl hash_i64 {
    #[inline(always)]
    pub unsafe fn call(self, v: i64) -> usize { hash_value_i64(v) }
}

impl hash_i16 {
    #[inline(always)]
    pub unsafe fn call(self, v: i16) -> usize { hash_value_i16(v) }
}

impl hash_span_const_f64_128 {
    #[inline(always)]
    pub unsafe fn call(self, v: span_const_f64_128) -> usize { hash_value_const_f64_128(v) }
}

impl hash_span_const_f64 {
    #[inline(always)]
    pub unsafe fn call(self, v: span_const_f64) -> usize { hash_value_const_f64_18446744073709551615(v) }
}

impl hash_span_const_f32_128 {
    #[inline(always)]
    pub unsafe fn call(self, v: span_const_f32_128) -> usize { hash_value_const_f32_128(v) }
}

impl hash_span_const_f32 {
    #[inline(always)]
    pub unsafe fn call(self, v: span_const_f32) -> usize { hash_value_const_f32_18446744073709551615(v) }
}

impl hash_span_const_i32_128 {
    #[inline(always)]
    pub unsafe fn call(self, v: span_const_i32_128) -> usize { hash_value_const_i32_128(v) }
}

impl hash_span_const_i32 {
    #[inline(always)]
    pub unsafe fn call(self, v: span_const_i32) -> usize { hash_value_const_i32_18446744073709551615(v) }
}

impl hash_span_const_i64_128 {
    #[inline(always)]
    pub unsafe fn call(self, v: span_const_i64_128) -> usize { hash_value_const_i64_128(v) }
}

impl hash_span_const_i64 {
    #[inline(always)]
    pub unsafe fn call(self, v: span_const_i64) -> usize { hash_value_const_i64_18446744073709551615(v) }
}

impl hash_span_const_isize_128 {
    #[inline(always)]
    pub unsafe fn call(self, v: span_const_isize_128) -> usize { hash_value_const_isize_128(v) }
}

impl hash_span_const_isize {
    #[inline(always)]
    pub unsafe fn call(self, v: span_const_isize) -> usize { hash_value_const_isize_18446744073709551615(v) }
}

impl hash_span_const_i16_128 {
    #[inline(always)]
    pub unsafe fn call(self, v: span_const_i16_128) -> usize { hash_value_const_i16_128(v) }
}

impl hash_span_const_i16 {
    #[inline(always)]
    pub unsafe fn call(self, v: span_const_i16) -> usize { hash_value_const_i16_18446744073709551615(v) }
}

impl hash_span_const_i8_128 {
    #[inline(always)]
    pub unsafe fn call(self, v: span_const_i8_128) -> usize { hash_value_const_i8_128(v) }
}

impl hash_span_const_i8 {
    #[inline(always)]
    pub unsafe fn call(self, v: span_const_i8) -> usize { hash_value_const_i8_18446744073709551615(v) }
}

impl hash_span_const_u8_128 {
    #[inline(always)]
    pub unsafe fn call(self, v: span_const_u8_128) -> usize { hash_value_const_u8_128(v) }
}

impl hash_span_const_u8 {
    #[inline(always)]
    pub unsafe fn call(self, v: span_const_u8) -> usize { hash_value_const_u8_18446744073709551615(v) }
}

impl hash_span_const_u32_128 {
    #[inline(always)]
    pub unsafe fn call(self, v: span_const_u32_128) -> usize { hash_value_const_u32_128(v) }
}

impl hash_span_const_u32 {
    #[inline(always)]
    pub unsafe fn call(self, v: span_const_u32) -> usize { hash_value_const_u32_18446744073709551615(v) }
}

impl hash_span_const_u64_128 {
    #[inline(always)]
    pub unsafe fn call(self, v: span_const_u64_128) -> usize { hash_value_const_u64_128(v) }
}

impl hash_span_const_u64 {
    #[inline(always)]
    pub unsafe fn call(self, v: span_const_u64) -> usize { hash_value_const_u64_18446744073709551615(v) }
}

impl hash_span_const_usize_128 {
    #[inline(always)]
    pub unsafe fn call(self, v: span_const_usize_128) -> usize { hash_value_const_usize_128(v) }
}

impl hash_span_const_usize {
    #[inline(always)]
    pub unsafe fn call(self, v: span_const_usize) -> usize { hash_value_const_usize_18446744073709551615(v) }
}

impl hash_span_const_u16_128 {
    #[inline(always)]
    pub unsafe fn call(self, v: span_const_u16_128) -> usize { hash_value_const_u16_128(v) }
}

impl hash_span_const_u16 {
    #[inline(always)]
    pub unsafe fn call(self, v: span_const_u16) -> usize { hash_value_const_u16_18446744073709551615(v) }
}

impl hash_span_const_Foo {
    #[inline(always)]
    pub unsafe fn call(self, v: span_const_Foo) -> usize { hash_value_const_Foo_18446744073709551615(v) }
}

impl hash_span_f64_0 {
    #[inline(always)]
    pub unsafe fn call(self, v: span_f64_0) -> usize { hash_value_f64_0(v) }
}

impl hash_span_f64_128 {
    #[inline(always)]
    pub unsafe fn call(self, v: span_f64_128) -> usize { hash_value_f64_128(v) }
}

impl hash_span_f64 {
    #[inline(always)]
    pub unsafe fn call(self, v: span_f64) -> usize { hash_value_f64_18446744073709551615(v) }
}

impl hash_span_f32_0 {
    #[inline(always)]
    pub unsafe fn call(self, v: span_f32_0) -> usize { hash_value_f32_0(v) }
}

impl hash_span_f32_128 {
    #[inline(always)]
    pub unsafe fn call(self, v: span_f32_128) -> usize { hash_value_f32_128(v) }
}

impl hash_span_f32 {
    #[inline(always)]
    pub unsafe fn call(self, v: span_f32) -> usize { hash_value_f32_18446744073709551615(v) }
}

impl hash_span_i32_0 {
    #[inline(always)]
    pub unsafe fn call(self, v: span_i32_0) -> usize { hash_value_i32_0(v) }
}

impl hash_span_i32_128 {
    #[inline(always)]
    pub unsafe fn call(self, v: span_i32_128) -> usize { hash_value_i32_128(v) }
}

impl hash_span_i32 {
    #[inline(always)]
    pub unsafe fn call(self, v: span_i32) -> usize { hash_value_i32_18446744073709551615(v) }
}

impl hash_span_i64_0 {
    #[inline(always)]
    pub unsafe fn call(self, v: span_i64_0) -> usize { hash_value_i64_0(v) }
}

impl hash_span_i64_128 {
    #[inline(always)]
    pub unsafe fn call(self, v: span_i64_128) -> usize { hash_value_i64_128(v) }
}

impl hash_span_i64 {
    #[inline(always)]
    pub unsafe fn call(self, v: span_i64) -> usize { hash_value_i64_18446744073709551615(v) }
}

impl hash_span_isize_0 {
    #[inline(always)]
    pub unsafe fn call(self, v: span_isize_0) -> usize { hash_value_isize_0(v) }
}

impl hash_span_isize_128 {
    #[inline(always)]
    pub unsafe fn call(self, v: span_isize_128) -> usize { hash_value_isize_128(v) }
}

impl hash_span_isize {
    #[inline(always)]
    pub unsafe fn call(self, v: span_isize) -> usize { hash_value_isize_18446744073709551615(v) }
}

impl hash_span_i16_0 {
    #[inline(always)]
    pub unsafe fn call(self, v: span_i16_0) -> usize { hash_value_i16_0(v) }
}

impl hash_span_i16_128 {
    #[inline(always)]
    pub unsafe fn call(self, v: span_i16_128) -> usize { hash_value_i16_128(v) }
}

impl hash_span_i16 {
    #[inline(always)]
    pub unsafe fn call(self, v: span_i16) -> usize { hash_value_i16_18446744073709551615(v) }
}

impl hash_span_i8_0 {
    #[inline(always)]
    pub unsafe fn call(self, v: span_i8_0) -> usize { hash_value_i8_0(v) }
}

impl hash_span_i8_128 {
    #[inline(always)]
    pub unsafe fn call(self, v: span_i8_128) -> usize { hash_value_i8_128(v) }
}

impl hash_span_i8 {
    #[inline(always)]
    pub unsafe fn call(self, v: span_i8) -> usize { hash_value_i8_18446744073709551615(v) }
}

impl hash_span_u8_0 {
    #[inline(always)]
    pub unsafe fn call(self, v: span_u8_0) -> usize { hash_value_u8_0(v) }
}

impl hash_span_u8_128 {
    #[inline(always)]
    pub unsafe fn call(self, v: span_u8_128) -> usize { hash_value_u8_128(v) }
}

impl hash_span_u8 {
    #[inline(always)]
    pub unsafe fn call(self, v: span_u8) -> usize { hash_value_u8_18446744073709551615(v) }
}

impl hash_span_u32_0 {
    #[inline(always)]
    pub unsafe fn call(self, v: span_u32_0) -> usize { hash_value_u32_0(v) }
}

impl hash_span_u32_128 {
    #[inline(always)]
    pub unsafe fn call(self, v: span_u32_128) -> usize { hash_value_u32_128(v) }
}

impl hash_span_u32 {
    #[inline(always)]
    pub unsafe fn call(self, v: span_u32) -> usize { hash_value_u32_18446744073709551615(v) }
}

impl hash_span_u64_0 {
    #[inline(always)]
    pub unsafe fn call(self, v: span_u64_0) -> usize { hash_value_u64_0(v) }
}

impl hash_span_u64_128 {
    #[inline(always)]
    pub unsafe fn call(self, v: span_u64_128) -> usize { hash_value_u64_128(v) }
}

impl hash_span_u64 {
    #[inline(always)]
    pub unsafe fn call(self, v: span_u64) -> usize { hash_value_u64_18446744073709551615(v) }
}

impl hash_span_usize_0 {
    #[inline(always)]
    pub unsafe fn call(self, v: span_usize_0) -> usize { hash_value_usize_0(v) }
}

impl hash_span_usize_128 {
    #[inline(always)]
    pub unsafe fn call(self, v: span_usize_128) -> usize { hash_value_usize_128(v) }
}

impl hash_span_usize {
    #[inline(always)]
    pub unsafe fn call(self, v: span_usize) -> usize { hash_value_usize_18446744073709551615(v) }
}

impl hash_span_u16_0 {
    #[inline(always)]
    pub unsafe fn call(self, v: span_u16_0) -> usize { hash_value_u16_0(v) }
}

impl hash_span_u16_128 {
    #[inline(always)]
    pub unsafe fn call(self, v: span_u16_128) -> usize { hash_value_u16_128(v) }
}

impl hash_span_u16 {
    #[inline(always)]
    pub unsafe fn call(self, v: span_u16) -> usize { hash_value_u16_18446744073709551615(v) }
}

impl hash_u64 {
    #[inline(always)]
    pub unsafe fn call(self, v: u64) -> usize { hash_value_u64(v) }
}

impl hash_Foo {
    #[inline(always)]
    pub unsafe fn call(self, v: *const Foo) -> usize { hash_value(v) }
}

// TODO(clemensb): Depending on the types in this template the compiler might
// pick {hash_combine(size_t, size_t)} instead. Thus remove this template and
// switch callers to {Hasher::Combine}.
#[inline(always)]
pub unsafe fn hash_combine_i32_f64(vs: i32, vs_2: *const f64) -> usize { Hasher::Combine_i32_f64(vs, vs_2) }

#[inline(always)]
pub unsafe fn hash_combine_i32_i32_i32_i32(vs: i32, vs_2: *const i32, vs_3: *const i32, vs_4: *const i32) -> usize {
    Hasher::Combine_i32_i32_i32_i32(vs, vs_2, vs_3, vs_4)
}

// TODO(clemensb): Switch users to {Hasher{}.AddRange(first, last).hash()}.
#[inline(always)]
pub unsafe fn hash_range_f64_ptr(first: *mut f64, last: *mut f64) -> usize {
    (*Hasher::AddRange_f64_ptr(&mut Hasher::new(), first, last)).hash()
}

#[inline(always)]
pub unsafe fn hash_range_f32_ptr(first: *mut f32, last: *mut f32) -> usize {
    (*Hasher::AddRange_f32_ptr(&mut Hasher::new(), first, last)).hash()
}

#[inline(always)]
pub unsafe fn hash_range_i32_ptr(first: *mut i32, last: *mut i32) -> usize {
    (*Hasher::AddRange_i32_ptr(&mut Hasher::new(), first, last)).hash()
}

#[inline(always)]
pub unsafe fn hash_range_isize_ptr(first: *mut isize, last: *mut isize) -> usize {
    (*Hasher::AddRange_isize_ptr(&mut Hasher::new(), first, last)).hash()
}

#[inline(always)]
pub unsafe fn hash_range_i64_ptr(first: *mut i64, last: *mut i64) -> usize {
    (*Hasher::AddRange_i64_ptr(&mut Hasher::new(), first, last)).hash()
}

#[inline(always)]
pub unsafe fn hash_range_i16_ptr(first: *mut i16, last: *mut i16) -> usize {
    (*Hasher::AddRange_i16_ptr(&mut Hasher::new(), first, last)).hash()
}

#[inline(always)]
pub unsafe fn hash_range_i8_ptr(first: *mut i8, last: *mut i8) -> usize {
    (*Hasher::AddRange_i8_ptr(&mut Hasher::new(), first, last)).hash()
}

#[inline(always)]
pub unsafe fn hash_range_u8_ptr(first: *mut u8, last: *mut u8) -> usize {
    (*Hasher::AddRange_u8_ptr(&mut Hasher::new(), first, last)).hash()
}

#[inline(always)]
pub unsafe fn hash_range_u32_ptr(first: *mut u32, last: *mut u32) -> usize {
    (*Hasher::AddRange_u32_ptr(&mut Hasher::new(), first, last)).hash()
}

#[inline(always)]
pub unsafe fn hash_range_usize_ptr(first: *mut usize, last: *mut usize) -> usize {
    (*Hasher::AddRange_usize_ptr(&mut Hasher::new(), first, last)).hash()
}

#[inline(always)]
pub unsafe fn hash_range_u64_ptr(first: *mut u64, last: *mut u64) -> usize {
    (*Hasher::AddRange_u64_ptr(&mut Hasher::new(), first, last)).hash()
}

#[inline(always)]
pub unsafe fn hash_range_u16_ptr(first: *mut u16, last: *mut u16) -> usize {
    (*Hasher::AddRange_u16_ptr(&mut Hasher::new(), first, last)).hash()
}

#[inline(always)]
pub unsafe fn hash_range_Foo_ptr(first: *mut Foo, last: *mut Foo) -> usize {
    (*Hasher::AddRange_Foo_ptr(&mut Hasher::new(), first, last)).hash()
}
