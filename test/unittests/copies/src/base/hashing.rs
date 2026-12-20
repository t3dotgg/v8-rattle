// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/hashing.h

use crate::lib::__iterator::wrap_iter::{__Cr_op_eq_T_T_1f82b, __Cr_op_eq_T_T_bc68b, __wrap_iter};
use crate::lib::span::{
    __Cr_span_af3c9, span_const_f32_128, span_const_f64_128, span_const_i16_128, span_const_i32_128,
    span_const_i64_128, span_const_i8_128, span_const_isize_128, span_const_u16_128, span_const_u32_128,
    span_const_u64_128, span_const_u8_128, span_const_usize_128,
};
use crate::src::base::hashing::{
    Hasher, hash, hash_span_const_Foo, hash_span_const_f32, hash_span_const_f64, hash_span_const_i16,
    hash_span_const_i32, hash_span_const_i64, hash_span_const_i8, hash_span_const_isize, hash_span_const_u32,
    hash_span_const_u64, hash_span_const_usize, hash_span_f32, hash_span_f64, hash_span_i16, hash_span_i32,
    hash_span_i64, hash_span_i8, hash_span_isize, hash_span_u16, hash_span_u32, hash_span_u64, hash_span_u8,
    hash_span_usize, hash_value_f32, hash_value_i16, hash_value_i64, hash_value_u64,
};
use crate::test_::unittests::base::hashing_unittest::{Foo, hash_value};

impl Hasher {
    /// Hash a value {t} and combine its hash into this hasher's hash.
    #[inline]
    pub unsafe fn Add_f32(this: *mut Self, t: f32) -> *mut Self {
        Self::AddHash(this, hash::<f32> { _empty: 0, _of: std::marker::PhantomData }.call_f32_ref(t))
    }

    #[inline]
    pub unsafe fn Add_i64(this: *mut Self, t: i64) -> *mut Self {
        Self::AddHash(this, hash::<i64> { _empty: 0, _of: std::marker::PhantomData }.call_i64_ref(t))
    }

    #[inline]
    pub unsafe fn Add_i16(this: *mut Self, t: i16) -> *mut Self {
        Self::AddHash(this, hash::<i16> { _empty: 0, _of: std::marker::PhantomData }.call_i16_ref(t))
    }

    #[inline]
    pub unsafe fn Add_span_const_f64_128(this: *mut Self, t: span_const_f64_128) -> *mut Self {
        Self::AddHash(
            this,
            hash::<span_const_f64_128> { _empty: 0, _of: std::marker::PhantomData }.call_span_const_f64_128_ref(t),
        )
    }

    #[inline]
    pub unsafe fn Add_span_const_f64(this: *mut Self, t: __Cr_span_af3c9<f64, *const f64>) -> *mut Self {
        Self::AddHash(this, hash_span_const_f64 { _empty: 0, _of: std::marker::PhantomData }.call_span_const_f64_ref(t))
    }

    #[inline]
    pub unsafe fn Add_span_const_f32_128(this: *mut Self, t: span_const_f32_128) -> *mut Self {
        Self::AddHash(
            this,
            hash::<span_const_f32_128> { _empty: 0, _of: std::marker::PhantomData }.call_span_const_f32_128_ref(t),
        )
    }

    #[inline]
    pub unsafe fn Add_span_const_f32(this: *mut Self, t: __Cr_span_af3c9<f32, *const f32>) -> *mut Self {
        Self::AddHash(this, hash_span_const_f32 { _empty: 0, _of: std::marker::PhantomData }.call_span_const_f32_ref(t))
    }

    #[inline]
    pub unsafe fn Add_span_const_i32_128(this: *mut Self, t: span_const_i32_128) -> *mut Self {
        Self::AddHash(
            this,
            hash::<span_const_i32_128> { _empty: 0, _of: std::marker::PhantomData }.call_span_const_i32_128_ref(t),
        )
    }

    #[inline]
    pub unsafe fn Add_span_const_i32(this: *mut Self, t: __Cr_span_af3c9<i32, *const i32>) -> *mut Self {
        Self::AddHash(this, hash_span_const_i32 { _empty: 0, _of: std::marker::PhantomData }.call_span_const_i32_ref(t))
    }

    #[inline]
    pub unsafe fn Add_span_const_i64_128(this: *mut Self, t: span_const_i64_128) -> *mut Self {
        Self::AddHash(
            this,
            hash::<span_const_i64_128> { _empty: 0, _of: std::marker::PhantomData }.call_span_const_i64_128_ref(t),
        )
    }

    #[inline]
    pub unsafe fn Add_span_const_i64(this: *mut Self, t: __Cr_span_af3c9<i64, *const i64>) -> *mut Self {
        Self::AddHash(this, hash_span_const_i64 { _empty: 0, _of: std::marker::PhantomData }.call_span_const_i64_ref(t))
    }

    #[inline]
    pub unsafe fn Add_span_const_isize_128(this: *mut Self, t: span_const_isize_128) -> *mut Self {
        Self::AddHash(
            this,
            hash::<span_const_isize_128> { _empty: 0, _of: std::marker::PhantomData }.call_span_const_isize_128_ref(t),
        )
    }

    #[inline]
    pub unsafe fn Add_span_const_isize(this: *mut Self, t: __Cr_span_af3c9<isize, *const isize>) -> *mut Self {
        Self::AddHash(
            this,
            hash_span_const_isize { _empty: 0, _of: std::marker::PhantomData }.call_span_const_isize_ref(t),
        )
    }

    #[inline]
    pub unsafe fn Add_span_const_i16_128(this: *mut Self, t: span_const_i16_128) -> *mut Self {
        Self::AddHash(
            this,
            hash::<span_const_i16_128> { _empty: 0, _of: std::marker::PhantomData }.call_span_const_i16_128_ref(t),
        )
    }

    #[inline]
    pub unsafe fn Add_span_const_i16(this: *mut Self, t: __Cr_span_af3c9<i16, *const i16>) -> *mut Self {
        Self::AddHash(this, hash_span_const_i16 { _empty: 0, _of: std::marker::PhantomData }.call_span_const_i16_ref(t))
    }

    #[inline]
    pub unsafe fn Add_span_const_i8_128(this: *mut Self, t: span_const_i8_128) -> *mut Self {
        Self::AddHash(
            this,
            hash::<span_const_i8_128> { _empty: 0, _of: std::marker::PhantomData }.call_span_const_i8_128_ref(t),
        )
    }

    #[inline]
    pub unsafe fn Add_span_const_i8(this: *mut Self, t: __Cr_span_af3c9<i8, *const i8>) -> *mut Self {
        Self::AddHash(this, hash_span_const_i8 { _empty: 0, _of: std::marker::PhantomData }.call_span_const_i8_ref(t))
    }

    #[inline]
    pub unsafe fn Add_span_const_u8_128(this: *mut Self, t: span_const_u8_128) -> *mut Self {
        Self::AddHash(
            this,
            hash::<span_const_u8_128> { _empty: 0, _of: std::marker::PhantomData }.call_span_const_u8_128_ref(t),
        )
    }

    #[inline]
    pub unsafe fn Add_span_const_u8(this: *mut Self, t: __Cr_span_af3c9<u8, *const u8>) -> *mut Self {
        Self::AddHash(
            this,
            hash::<__Cr_span_af3c9<u8, *const u8>> { _empty: 0, _of: std::marker::PhantomData }
                .call_span_const_u8_ref(t),
        )
    }

    #[inline]
    pub unsafe fn Add_span_const_u32_128(this: *mut Self, t: span_const_u32_128) -> *mut Self {
        Self::AddHash(
            this,
            hash::<span_const_u32_128> { _empty: 0, _of: std::marker::PhantomData }.call_span_const_u32_128_ref(t),
        )
    }

    #[inline]
    pub unsafe fn Add_span_const_u32(this: *mut Self, t: __Cr_span_af3c9<u32, *const u32>) -> *mut Self {
        Self::AddHash(this, hash_span_const_u32 { _empty: 0, _of: std::marker::PhantomData }.call_span_const_u32_ref(t))
    }

    #[inline]
    pub unsafe fn Add_span_const_u64_128(this: *mut Self, t: span_const_u64_128) -> *mut Self {
        Self::AddHash(
            this,
            hash::<span_const_u64_128> { _empty: 0, _of: std::marker::PhantomData }.call_span_const_u64_128_ref(t),
        )
    }

    #[inline]
    pub unsafe fn Add_span_const_u64(this: *mut Self, t: __Cr_span_af3c9<u64, *const u64>) -> *mut Self {
        Self::AddHash(this, hash_span_const_u64 { _empty: 0, _of: std::marker::PhantomData }.call_span_const_u64_ref(t))
    }

    #[inline]
    pub unsafe fn Add_span_const_usize_128(this: *mut Self, t: span_const_usize_128) -> *mut Self {
        Self::AddHash(
            this,
            hash::<span_const_usize_128> { _empty: 0, _of: std::marker::PhantomData }.call_span_const_usize_128_ref(t),
        )
    }

    #[inline]
    pub unsafe fn Add_span_const_usize(this: *mut Self, t: __Cr_span_af3c9<usize, *const usize>) -> *mut Self {
        Self::AddHash(
            this,
            hash_span_const_usize { _empty: 0, _of: std::marker::PhantomData }.call_span_const_usize_ref(t),
        )
    }

    #[inline]
    pub unsafe fn Add_span_const_u16_128(this: *mut Self, t: span_const_u16_128) -> *mut Self {
        Self::AddHash(
            this,
            hash::<span_const_u16_128> { _empty: 0, _of: std::marker::PhantomData }.call_span_const_u16_128_ref(t),
        )
    }

    #[inline]
    pub unsafe fn Add_span_const_u16(this: *mut Self, t: __Cr_span_af3c9<u16, *const u16>) -> *mut Self {
        Self::AddHash(
            this,
            hash::<__Cr_span_af3c9<u16, *const u16>> { _empty: 0, _of: std::marker::PhantomData }
                .call_span_const_u16_ref(t),
        )
    }

    #[inline]
    pub unsafe fn Add_span_f64(this: *mut Self, t: __Cr_span_af3c9<f64, *mut f64>) -> *mut Self {
        Self::AddHash(this, hash_span_f64 { _empty: 0, _of: std::marker::PhantomData }.call_span_f64_ref(t))
    }

    #[inline]
    pub unsafe fn Add_span_f32(this: *mut Self, t: __Cr_span_af3c9<f32, *mut f32>) -> *mut Self {
        Self::AddHash(this, hash_span_f32 { _empty: 0, _of: std::marker::PhantomData }.call_span_f32_ref(t))
    }

    #[inline]
    pub unsafe fn Add_span_i32(this: *mut Self, t: __Cr_span_af3c9<i32, *mut i32>) -> *mut Self {
        Self::AddHash(this, hash_span_i32 { _empty: 0, _of: std::marker::PhantomData }.call_span_i32_ref(t))
    }

    #[inline]
    pub unsafe fn Add_span_i64(this: *mut Self, t: __Cr_span_af3c9<i64, *mut i64>) -> *mut Self {
        Self::AddHash(this, hash_span_i64 { _empty: 0, _of: std::marker::PhantomData }.call_span_i64_ref(t))
    }

    #[inline]
    pub unsafe fn Add_span_isize(this: *mut Self, t: __Cr_span_af3c9<isize, *mut isize>) -> *mut Self {
        Self::AddHash(this, hash_span_isize { _empty: 0, _of: std::marker::PhantomData }.call_span_isize_ref(t))
    }

    #[inline]
    pub unsafe fn Add_span_i16(this: *mut Self, t: __Cr_span_af3c9<i16, *mut i16>) -> *mut Self {
        Self::AddHash(this, hash_span_i16 { _empty: 0, _of: std::marker::PhantomData }.call_span_i16_ref(t))
    }

    #[inline]
    pub unsafe fn Add_span_i8(this: *mut Self, t: __Cr_span_af3c9<i8, *mut i8>) -> *mut Self {
        Self::AddHash(this, hash_span_i8 { _empty: 0, _of: std::marker::PhantomData }.call_span_i8_ref(t))
    }

    #[inline]
    pub unsafe fn Add_span_u8(this: *mut Self, t: __Cr_span_af3c9<u8, *mut u8>) -> *mut Self {
        Self::AddHash(this, hash_span_u8 { _empty: 0, _of: std::marker::PhantomData }.call_span_u8_ref(t))
    }

    #[inline]
    pub unsafe fn Add_span_u32(this: *mut Self, t: __Cr_span_af3c9<u32, *mut u32>) -> *mut Self {
        Self::AddHash(this, hash_span_u32 { _empty: 0, _of: std::marker::PhantomData }.call_span_u32_ref(t))
    }

    #[inline]
    pub unsafe fn Add_span_u64(this: *mut Self, t: __Cr_span_af3c9<u64, *mut u64>) -> *mut Self {
        Self::AddHash(this, hash_span_u64 { _empty: 0, _of: std::marker::PhantomData }.call_span_u64_ref(t))
    }

    #[inline]
    pub unsafe fn Add_span_usize(this: *mut Self, t: __Cr_span_af3c9<usize, *mut usize>) -> *mut Self {
        Self::AddHash(this, hash_span_usize { _empty: 0, _of: std::marker::PhantomData }.call_span_usize_ref(t))
    }

    #[inline]
    pub unsafe fn Add_span_u16(this: *mut Self, t: __Cr_span_af3c9<u16, *mut u16>) -> *mut Self {
        Self::AddHash(this, hash_span_u16 { _empty: 0, _of: std::marker::PhantomData }.call_span_u16_ref(t))
    }

    #[inline]
    pub unsafe fn Add_u64(this: *mut Self, t: u64) -> *mut Self {
        Self::AddHash(this, hash::<u64> { _empty: 0, _of: std::marker::PhantomData }.call_u64_ref(t))
    }

    #[inline]
    pub unsafe fn Add_Foo(this: *mut Self, t: *const Foo) -> *mut Self {
        Self::AddHash(this, hash::<Foo> { _empty: 0, _of: std::marker::PhantomData }.call_Foo_ref(t))
    }

    /// Hash a range of values and combine the hashes into this hasher's hash.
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
        mut first: __wrap_iter<*const f64>,
        last: __wrap_iter<*const f64>,
    ) -> *mut Self {
        // TODO(clemensb): If the iterator returns an integral or POD value smaller
        // than size_t we can combine multiple elements together to get better
        // hashing performance.
        while !__Cr_op_eq_T_T_1f82b::<f64>(first, last) {
            Self::Add_f64(this, *first.op_deref());
            __wrap_iter::<*const f64>::__Cr_op_inc_9f5ff(&raw mut first);
        }
        this
    }

    #[inline]
    pub unsafe fn AddRange___wrap_iter_const_f32_ptr(
        this: *mut Self,
        mut first: __wrap_iter<*const f32>,
        last: __wrap_iter<*const f32>,
    ) -> *mut Self {
        // TODO(clemensb): If the iterator returns an integral or POD value smaller
        // than size_t we can combine multiple elements together to get better
        // hashing performance.
        while !__Cr_op_eq_T_T_1f82b::<f32>(first, last) {
            Self::Add_f32(this, *first.op_deref());
            __wrap_iter::<*const f32>::__Cr_op_inc_9f5ff(&raw mut first);
        }
        this
    }

    #[inline]
    pub unsafe fn AddRange___wrap_iter_const_i32_ptr(
        this: *mut Self,
        mut first: __wrap_iter<*const i32>,
        last: __wrap_iter<*const i32>,
    ) -> *mut Self {
        // TODO(clemensb): If the iterator returns an integral or POD value smaller
        // than size_t we can combine multiple elements together to get better
        // hashing performance.
        while !__Cr_op_eq_T_T_1f82b::<i32>(first, last) {
            Self::Add_i32(this, *first.op_deref());
            __wrap_iter::<*const i32>::__Cr_op_inc_9f5ff(&raw mut first);
        }
        this
    }

    #[inline]
    pub unsafe fn AddRange___wrap_iter_const_isize_ptr(
        this: *mut Self,
        mut first: __wrap_iter<*const isize>,
        last: __wrap_iter<*const isize>,
    ) -> *mut Self {
        // TODO(clemensb): If the iterator returns an integral or POD value smaller
        // than size_t we can combine multiple elements together to get better
        // hashing performance.
        while !__Cr_op_eq_T_T_1f82b::<isize>(first, last) {
            Self::Add_isize(this, *first.op_deref());
            __wrap_iter::<*const isize>::__Cr_op_inc_9f5ff(&raw mut first);
        }
        this
    }

    #[inline]
    pub unsafe fn AddRange___wrap_iter_const_i64_ptr(
        this: *mut Self,
        mut first: __wrap_iter<*const i64>,
        last: __wrap_iter<*const i64>,
    ) -> *mut Self {
        // TODO(clemensb): If the iterator returns an integral or POD value smaller
        // than size_t we can combine multiple elements together to get better
        // hashing performance.
        while !__Cr_op_eq_T_T_1f82b::<i64>(first, last) {
            Self::Add_i64(this, *first.op_deref());
            __wrap_iter::<*const i64>::__Cr_op_inc_9f5ff(&raw mut first);
        }
        this
    }

    #[inline]
    pub unsafe fn AddRange___wrap_iter_const_i16_ptr(
        this: *mut Self,
        mut first: __wrap_iter<*const i16>,
        last: __wrap_iter<*const i16>,
    ) -> *mut Self {
        // TODO(clemensb): If the iterator returns an integral or POD value smaller
        // than size_t we can combine multiple elements together to get better
        // hashing performance.
        while !__Cr_op_eq_T_T_1f82b::<i16>(first, last) {
            Self::Add_i16(this, *first.op_deref());
            __wrap_iter::<*const i16>::__Cr_op_inc_9f5ff(&raw mut first);
        }
        this
    }

    #[inline]
    pub unsafe fn AddRange___wrap_iter_const_i8_ptr(
        this: *mut Self,
        mut first: __wrap_iter<*const i8>,
        last: __wrap_iter<*const i8>,
    ) -> *mut Self {
        // TODO(clemensb): If the iterator returns an integral or POD value smaller
        // than size_t we can combine multiple elements together to get better
        // hashing performance.
        while !__Cr_op_eq_T_T_1f82b::<i8>(first, last) {
            Self::base_Add_i8_i8_ref_128_c38f9(this, *first.op_deref());
            __wrap_iter::<*const i8>::__Cr_op_inc_9f5ff(&raw mut first);
        }
        this
    }

    #[inline]
    pub unsafe fn AddRange___wrap_iter_const_u32_ptr(
        this: *mut Self,
        mut first: __wrap_iter<*const u32>,
        last: __wrap_iter<*const u32>,
    ) -> *mut Self {
        // TODO(clemensb): If the iterator returns an integral or POD value smaller
        // than size_t we can combine multiple elements together to get better
        // hashing performance.
        while !__Cr_op_eq_T_T_1f82b::<u32>(first, last) {
            Self::Add_u32(this, *first.op_deref());
            __wrap_iter::<*const u32>::__Cr_op_inc_9f5ff(&raw mut first);
        }
        this
    }

    #[inline]
    pub unsafe fn AddRange___wrap_iter_const_usize_ptr(
        this: *mut Self,
        mut first: __wrap_iter<*const usize>,
        last: __wrap_iter<*const usize>,
    ) -> *mut Self {
        // TODO(clemensb): If the iterator returns an integral or POD value smaller
        // than size_t we can combine multiple elements together to get better
        // hashing performance.
        while !__Cr_op_eq_T_T_1f82b::<usize>(first, last) {
            Self::Add_usize(this, *first.op_deref());
            __wrap_iter::<*const usize>::__Cr_op_inc_9f5ff(&raw mut first);
        }
        this
    }

    #[inline]
    pub unsafe fn AddRange___wrap_iter_const_u64_ptr(
        this: *mut Self,
        mut first: __wrap_iter<*const u64>,
        last: __wrap_iter<*const u64>,
    ) -> *mut Self {
        // TODO(clemensb): If the iterator returns an integral or POD value smaller
        // than size_t we can combine multiple elements together to get better
        // hashing performance.
        while !__Cr_op_eq_T_T_1f82b::<u64>(first, last) {
            Self::Add_u64(this, *first.op_deref());
            __wrap_iter::<*const u64>::__Cr_op_inc_9f5ff(&raw mut first);
        }
        this
    }

    #[inline]
    pub unsafe fn AddRange___wrap_iter_const_u16_ptr(
        this: *mut Self,
        mut first: __wrap_iter<*const u16>,
        last: __wrap_iter<*const u16>,
    ) -> *mut Self {
        // TODO(clemensb): If the iterator returns an integral or POD value smaller
        // than size_t we can combine multiple elements together to get better
        // hashing performance.
        while !__Cr_op_eq_T_T_1f82b::<u16>(first, last) {
            Self::Add_u16(this, *first.op_deref());
            __wrap_iter::<*const u16>::__Cr_op_inc_9f5ff(&raw mut first);
        }
        this
    }

    #[inline]
    pub unsafe fn AddRange___wrap_iter_const_Foo_ptr(
        this: *mut Self,
        mut first: __wrap_iter<*const Foo>,
        last: __wrap_iter<*const Foo>,
    ) -> *mut Self {
        // TODO(clemensb): If the iterator returns an integral or POD value smaller
        // than size_t we can combine multiple elements together to get better
        // hashing performance.
        while !__Cr_op_eq_T_T_1f82b::<Foo>(first, last) {
            Self::Add_Foo(this, first.op_deref());
            __wrap_iter::<*const Foo>::__Cr_op_inc_9f5ff(&raw mut first);
        }
        this
    }

    #[inline]
    pub unsafe fn AddRange___wrap_iter_f64_ptr(
        this: *mut Self,
        mut first: __wrap_iter<*mut f64>,
        last: __wrap_iter<*mut f64>,
    ) -> *mut Self {
        // TODO(clemensb): If the iterator returns an integral or POD value smaller
        // than size_t we can combine multiple elements together to get better
        // hashing performance.
        while !__Cr_op_eq_T_T_bc68b::<f64>(first, last) {
            Self::Add_f64(this, *first.op_deref());
            __wrap_iter::<*mut f64>::__Cr_op_inc_0be8d(&raw mut first);
        }
        this
    }

    #[inline]
    pub unsafe fn AddRange___wrap_iter_f32_ptr(
        this: *mut Self,
        mut first: __wrap_iter<*mut f32>,
        last: __wrap_iter<*mut f32>,
    ) -> *mut Self {
        // TODO(clemensb): If the iterator returns an integral or POD value smaller
        // than size_t we can combine multiple elements together to get better
        // hashing performance.
        while !__Cr_op_eq_T_T_bc68b::<f32>(first, last) {
            Self::Add_f32(this, *first.op_deref());
            __wrap_iter::<*mut f32>::__Cr_op_inc_0be8d(&raw mut first);
        }
        this
    }

    #[inline]
    pub unsafe fn AddRange___wrap_iter_i32_ptr(
        this: *mut Self,
        mut first: __wrap_iter<*mut i32>,
        last: __wrap_iter<*mut i32>,
    ) -> *mut Self {
        // TODO(clemensb): If the iterator returns an integral or POD value smaller
        // than size_t we can combine multiple elements together to get better
        // hashing performance.
        while !__Cr_op_eq_T_T_bc68b::<i32>(first, last) {
            Self::Add_i32(this, *first.op_deref());
            __wrap_iter::<*mut i32>::__Cr_op_inc_0be8d(&raw mut first);
        }
        this
    }

    #[inline]
    pub unsafe fn AddRange___wrap_iter_isize_ptr(
        this: *mut Self,
        mut first: __wrap_iter<*mut isize>,
        last: __wrap_iter<*mut isize>,
    ) -> *mut Self {
        // TODO(clemensb): If the iterator returns an integral or POD value smaller
        // than size_t we can combine multiple elements together to get better
        // hashing performance.
        while !__Cr_op_eq_T_T_bc68b::<isize>(first, last) {
            Self::Add_isize(this, *first.op_deref());
            __wrap_iter::<*mut isize>::__Cr_op_inc_0be8d(&raw mut first);
        }
        this
    }

    #[inline]
    pub unsafe fn AddRange___wrap_iter_i64_ptr(
        this: *mut Self,
        mut first: __wrap_iter<*mut i64>,
        last: __wrap_iter<*mut i64>,
    ) -> *mut Self {
        // TODO(clemensb): If the iterator returns an integral or POD value smaller
        // than size_t we can combine multiple elements together to get better
        // hashing performance.
        while !__Cr_op_eq_T_T_bc68b::<i64>(first, last) {
            Self::Add_i64(this, *first.op_deref());
            __wrap_iter::<*mut i64>::__Cr_op_inc_0be8d(&raw mut first);
        }
        this
    }

    #[inline]
    pub unsafe fn AddRange___wrap_iter_i16_ptr(
        this: *mut Self,
        mut first: __wrap_iter<*mut i16>,
        last: __wrap_iter<*mut i16>,
    ) -> *mut Self {
        // TODO(clemensb): If the iterator returns an integral or POD value smaller
        // than size_t we can combine multiple elements together to get better
        // hashing performance.
        while !__Cr_op_eq_T_T_bc68b::<i16>(first, last) {
            Self::Add_i16(this, *first.op_deref());
            __wrap_iter::<*mut i16>::__Cr_op_inc_0be8d(&raw mut first);
        }
        this
    }

    #[inline]
    pub unsafe fn AddRange___wrap_iter_i8_ptr(
        this: *mut Self,
        mut first: __wrap_iter<*mut i8>,
        last: __wrap_iter<*mut i8>,
    ) -> *mut Self {
        // TODO(clemensb): If the iterator returns an integral or POD value smaller
        // than size_t we can combine multiple elements together to get better
        // hashing performance.
        while !__Cr_op_eq_T_T_bc68b::<i8>(first, last) {
            Self::base_Add_i8_i8_ref_128_c38f9(this, *first.op_deref());
            __wrap_iter::<*mut i8>::__Cr_op_inc_0be8d(&raw mut first);
        }
        this
    }

    #[inline]
    pub unsafe fn AddRange___wrap_iter_u32_ptr(
        this: *mut Self,
        mut first: __wrap_iter<*mut u32>,
        last: __wrap_iter<*mut u32>,
    ) -> *mut Self {
        // TODO(clemensb): If the iterator returns an integral or POD value smaller
        // than size_t we can combine multiple elements together to get better
        // hashing performance.
        while !__Cr_op_eq_T_T_bc68b::<u32>(first, last) {
            Self::Add_u32(this, *first.op_deref());
            __wrap_iter::<*mut u32>::__Cr_op_inc_0be8d(&raw mut first);
        }
        this
    }

    #[inline]
    pub unsafe fn AddRange___wrap_iter_usize_ptr(
        this: *mut Self,
        mut first: __wrap_iter<*mut usize>,
        last: __wrap_iter<*mut usize>,
    ) -> *mut Self {
        // TODO(clemensb): If the iterator returns an integral or POD value smaller
        // than size_t we can combine multiple elements together to get better
        // hashing performance.
        while !__Cr_op_eq_T_T_bc68b::<usize>(first, last) {
            Self::Add_usize(this, *first.op_deref());
            __wrap_iter::<*mut usize>::__Cr_op_inc_0be8d(&raw mut first);
        }
        this
    }

    #[inline]
    pub unsafe fn AddRange___wrap_iter_u64_ptr(
        this: *mut Self,
        mut first: __wrap_iter<*mut u64>,
        last: __wrap_iter<*mut u64>,
    ) -> *mut Self {
        // TODO(clemensb): If the iterator returns an integral or POD value smaller
        // than size_t we can combine multiple elements together to get better
        // hashing performance.
        while !__Cr_op_eq_T_T_bc68b::<u64>(first, last) {
            Self::Add_u64(this, *first.op_deref());
            __wrap_iter::<*mut u64>::__Cr_op_inc_0be8d(&raw mut first);
        }
        this
    }

    #[inline]
    pub unsafe fn AddRange___wrap_iter_u16_ptr(
        this: *mut Self,
        mut first: __wrap_iter<*mut u16>,
        last: __wrap_iter<*mut u16>,
    ) -> *mut Self {
        // TODO(clemensb): If the iterator returns an integral or POD value smaller
        // than size_t we can combine multiple elements together to get better
        // hashing performance.
        while !__Cr_op_eq_T_T_bc68b::<u16>(first, last) {
            Self::Add_u16(this, *first.op_deref());
            __wrap_iter::<*mut u16>::__Cr_op_inc_0be8d(&raw mut first);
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

    /// Hash multiple values and combine their hashes.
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
    pub unsafe fn Combine_span_const_f64(ts: __Cr_span_af3c9<f64, *const f64>) -> usize {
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
    pub unsafe fn Combine_span_const_f32(ts: __Cr_span_af3c9<f32, *const f32>) -> usize {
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
    pub unsafe fn Combine_span_const_i32(ts: __Cr_span_af3c9<i32, *const i32>) -> usize {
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
    pub unsafe fn Combine_span_const_i64(ts: __Cr_span_af3c9<i64, *const i64>) -> usize {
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
    pub unsafe fn Combine_span_const_isize(ts: __Cr_span_af3c9<isize, *const isize>) -> usize {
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
    pub unsafe fn Combine_span_const_i16(ts: __Cr_span_af3c9<i16, *const i16>) -> usize {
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
    pub unsafe fn Combine_span_const_i8(ts: __Cr_span_af3c9<i8, *const i8>) -> usize {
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
    pub unsafe fn Combine_span_const_u8(ts: __Cr_span_af3c9<u8, *const u8>) -> usize {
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
    pub unsafe fn Combine_span_const_u32(ts: __Cr_span_af3c9<u32, *const u32>) -> usize {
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
    pub unsafe fn Combine_span_const_u64(ts: __Cr_span_af3c9<u64, *const u64>) -> usize {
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
    pub unsafe fn Combine_span_const_usize(ts: __Cr_span_af3c9<usize, *const usize>) -> usize {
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
    pub unsafe fn Combine_span_const_u16(ts: __Cr_span_af3c9<u16, *const u16>) -> usize {
        let mut hasher = Self::new();
        Self::Add_span_const_u16(&raw mut hasher, ts);
        hasher.hash()
    }

    #[inline]
    pub unsafe fn Combine_span_f64(ts: __Cr_span_af3c9<f64, *mut f64>) -> usize {
        let mut hasher = Self::new();
        Self::Add_span_f64(&raw mut hasher, ts);
        hasher.hash()
    }

    #[inline]
    pub unsafe fn Combine_span_f32(ts: __Cr_span_af3c9<f32, *mut f32>) -> usize {
        let mut hasher = Self::new();
        Self::Add_span_f32(&raw mut hasher, ts);
        hasher.hash()
    }

    #[inline]
    pub unsafe fn Combine_span_i32(ts: __Cr_span_af3c9<i32, *mut i32>) -> usize {
        let mut hasher = Self::new();
        Self::Add_span_i32(&raw mut hasher, ts);
        hasher.hash()
    }

    #[inline]
    pub unsafe fn Combine_span_i64(ts: __Cr_span_af3c9<i64, *mut i64>) -> usize {
        let mut hasher = Self::new();
        Self::Add_span_i64(&raw mut hasher, ts);
        hasher.hash()
    }

    #[inline]
    pub unsafe fn Combine_span_isize(ts: __Cr_span_af3c9<isize, *mut isize>) -> usize {
        let mut hasher = Self::new();
        Self::Add_span_isize(&raw mut hasher, ts);
        hasher.hash()
    }

    #[inline]
    pub unsafe fn Combine_span_i16(ts: __Cr_span_af3c9<i16, *mut i16>) -> usize {
        let mut hasher = Self::new();
        Self::Add_span_i16(&raw mut hasher, ts);
        hasher.hash()
    }

    #[inline]
    pub unsafe fn Combine_span_i8(ts: __Cr_span_af3c9<i8, *mut i8>) -> usize {
        let mut hasher = Self::new();
        Self::Add_span_i8(&raw mut hasher, ts);
        hasher.hash()
    }

    #[inline]
    pub unsafe fn Combine_span_u8(ts: __Cr_span_af3c9<u8, *mut u8>) -> usize {
        let mut hasher = Self::new();
        Self::Add_span_u8(&raw mut hasher, ts);
        hasher.hash()
    }

    #[inline]
    pub unsafe fn Combine_span_u32(ts: __Cr_span_af3c9<u32, *mut u32>) -> usize {
        let mut hasher = Self::new();
        Self::Add_span_u32(&raw mut hasher, ts);
        hasher.hash()
    }

    #[inline]
    pub unsafe fn Combine_span_u64(ts: __Cr_span_af3c9<u64, *mut u64>) -> usize {
        let mut hasher = Self::new();
        Self::Add_span_u64(&raw mut hasher, ts);
        hasher.hash()
    }

    #[inline]
    pub unsafe fn Combine_span_usize(ts: __Cr_span_af3c9<usize, *mut usize>) -> usize {
        let mut hasher = Self::new();
        Self::Add_span_usize(&raw mut hasher, ts);
        hasher.hash()
    }

    #[inline]
    pub unsafe fn Combine_span_u16(ts: __Cr_span_af3c9<u16, *mut u16>) -> usize {
        let mut hasher = Self::new();
        Self::Add_span_u16(&raw mut hasher, ts);
        hasher.hash()
    }
}

#[inline(always)]
pub unsafe fn hash_value_f64_128(v: *mut [f64; 128]) -> usize {
    (*Hasher::AddRange_f64_ptr(&mut Hasher::new(), v as *mut f64, (v as *mut f64).add(128))).hash()
}

#[inline(always)]
pub unsafe fn hash_value_f32_128(v: *mut [f32; 128]) -> usize {
    (*Hasher::AddRange_f32_ptr(&mut Hasher::new(), v as *mut f32, (v as *mut f32).add(128))).hash()
}

#[inline(always)]
pub unsafe fn hash_value_i32_128(v: *mut [i32; 128]) -> usize {
    (*Hasher::AddRange_i32_ptr(&mut Hasher::new(), v as *mut i32, (v as *mut i32).add(128))).hash()
}

#[inline(always)]
pub unsafe fn hash_value_i64_128(v: *mut [i64; 128]) -> usize {
    (*Hasher::AddRange_i64_ptr(&mut Hasher::new(), v as *mut i64, (v as *mut i64).add(128))).hash()
}

#[inline(always)]
pub unsafe fn hash_value_isize_128(v: *mut [isize; 128]) -> usize {
    (*Hasher::AddRange_isize_ptr(&mut Hasher::new(), v as *mut isize, (v as *mut isize).add(128))).hash()
}

#[inline(always)]
pub unsafe fn hash_value_i16_128(v: *mut [i16; 128]) -> usize {
    (*Hasher::AddRange_i16_ptr(&mut Hasher::new(), v as *mut i16, (v as *mut i16).add(128))).hash()
}

#[inline(always)]
pub unsafe fn hash_value_i8_128(v: *mut [i8; 128]) -> usize {
    (*Hasher::AddRange_i8_ptr(&mut Hasher::new(), v as *mut i8, (v as *mut i8).add(128))).hash()
}

#[inline(always)]
pub unsafe fn hash_value_u8_128(v: *mut [u8; 128]) -> usize {
    (*Hasher::AddRange_u8_ptr(&mut Hasher::new(), v as *mut u8, (v as *mut u8).add(128))).hash()
}

#[inline(always)]
pub unsafe fn hash_value_u32_128(v: *mut [u32; 128]) -> usize {
    (*Hasher::AddRange_u32_ptr(&mut Hasher::new(), v as *mut u32, (v as *mut u32).add(128))).hash()
}

#[inline(always)]
pub unsafe fn hash_value_u64_128(v: *mut [u64; 128]) -> usize {
    (*Hasher::AddRange_u64_ptr(&mut Hasher::new(), v as *mut u64, (v as *mut u64).add(128))).hash()
}

#[inline(always)]
pub unsafe fn hash_value_usize_128(v: *mut [usize; 128]) -> usize {
    (*Hasher::AddRange_usize_ptr(&mut Hasher::new(), v as *mut usize, (v as *mut usize).add(128))).hash()
}

#[inline(always)]
pub unsafe fn hash_value_u16_128(v: *mut [u16; 128]) -> usize {
    (*Hasher::AddRange_u16_ptr(&mut Hasher::new(), v as *mut u16, (v as *mut u16).add(128))).hash()
}

#[inline(always)]
pub unsafe fn hash_value_const_f64_128(v: span_const_f64_128) -> usize {
    (*Hasher::AddRange___wrap_iter_const_f64_ptr(&mut Hasher::new(), v.begin(), v.__Cr_end_const_45147())).hash()
}

#[inline(always)]
pub unsafe fn hash_value_const_f64_18446744073709551615(v: __Cr_span_af3c9<f64, *const f64>) -> usize {
    (*Hasher::AddRange___wrap_iter_const_f64_ptr(&mut Hasher::new(), v.begin(), v.__Cr_end_const_2c54d())).hash()
}

#[inline(always)]
pub unsafe fn hash_value_const_f32_128(v: span_const_f32_128) -> usize {
    (*Hasher::AddRange___wrap_iter_const_f32_ptr(&mut Hasher::new(), v.begin(), v.__Cr_end_const_45147())).hash()
}

#[inline(always)]
pub unsafe fn hash_value_const_f32_18446744073709551615(v: __Cr_span_af3c9<f32, *const f32>) -> usize {
    (*Hasher::AddRange___wrap_iter_const_f32_ptr(&mut Hasher::new(), v.begin(), v.__Cr_end_const_2c54d())).hash()
}

#[inline(always)]
pub unsafe fn hash_value_const_i32_128(v: span_const_i32_128) -> usize {
    (*Hasher::AddRange___wrap_iter_const_i32_ptr(&mut Hasher::new(), v.begin(), v.__Cr_end_const_45147())).hash()
}

#[inline(always)]
pub unsafe fn hash_value_const_i32_18446744073709551615(v: __Cr_span_af3c9<i32, *const i32>) -> usize {
    (*Hasher::AddRange___wrap_iter_const_i32_ptr(&mut Hasher::new(), v.begin(), v.__Cr_end_const_2c54d())).hash()
}

#[inline(always)]
pub unsafe fn hash_value_const_i64_128(v: span_const_i64_128) -> usize {
    (*Hasher::AddRange___wrap_iter_const_i64_ptr(&mut Hasher::new(), v.begin(), v.__Cr_end_const_45147())).hash()
}

#[inline(always)]
pub unsafe fn hash_value_const_i64_18446744073709551615(v: __Cr_span_af3c9<i64, *const i64>) -> usize {
    (*Hasher::AddRange___wrap_iter_const_i64_ptr(&mut Hasher::new(), v.begin(), v.__Cr_end_const_2c54d())).hash()
}

#[inline(always)]
pub unsafe fn hash_value_const_isize_128(v: span_const_isize_128) -> usize {
    (*Hasher::AddRange___wrap_iter_const_isize_ptr(&mut Hasher::new(), v.begin(), v.__Cr_end_const_45147())).hash()
}

#[inline(always)]
pub unsafe fn hash_value_const_isize_18446744073709551615(v: __Cr_span_af3c9<isize, *const isize>) -> usize {
    (*Hasher::AddRange___wrap_iter_const_isize_ptr(&mut Hasher::new(), v.begin(), v.__Cr_end_const_2c54d())).hash()
}

#[inline(always)]
pub unsafe fn hash_value_const_i16_128(v: span_const_i16_128) -> usize {
    (*Hasher::AddRange___wrap_iter_const_i16_ptr(&mut Hasher::new(), v.begin(), v.__Cr_end_const_45147())).hash()
}

#[inline(always)]
pub unsafe fn hash_value_const_i16_18446744073709551615(v: __Cr_span_af3c9<i16, *const i16>) -> usize {
    (*Hasher::AddRange___wrap_iter_const_i16_ptr(&mut Hasher::new(), v.begin(), v.__Cr_end_const_2c54d())).hash()
}

#[inline(always)]
pub unsafe fn hash_value_const_i8_128(v: span_const_i8_128) -> usize {
    (*Hasher::AddRange___wrap_iter_const_i8_ptr(&mut Hasher::new(), v.begin(), v.__Cr_end_const_45147())).hash()
}

#[inline(always)]
pub unsafe fn hash_value_const_i8_18446744073709551615(v: __Cr_span_af3c9<i8, *const i8>) -> usize {
    (*Hasher::AddRange___wrap_iter_const_i8_ptr(&mut Hasher::new(), v.begin(), v.__Cr_end_const_2c54d())).hash()
}

#[inline(always)]
pub unsafe fn hash_value_const_u8_128(v: span_const_u8_128) -> usize {
    (*Hasher::AddRange___wrap_iter_const_u8_ptr(&mut Hasher::new(), v.begin(), v.__Cr_end_const_45147())).hash()
}

#[inline(always)]
pub unsafe fn hash_value_const_u8_18446744073709551615(v: __Cr_span_af3c9<u8, *const u8>) -> usize {
    (*Hasher::AddRange___wrap_iter_const_u8_ptr(&mut Hasher::new(), v.begin(), v.__Cr_end_const_2c54d())).hash()
}

#[inline(always)]
pub unsafe fn hash_value_const_u32_128(v: span_const_u32_128) -> usize {
    (*Hasher::AddRange___wrap_iter_const_u32_ptr(&mut Hasher::new(), v.begin(), v.__Cr_end_const_45147())).hash()
}

#[inline(always)]
pub unsafe fn hash_value_const_u32_18446744073709551615(v: __Cr_span_af3c9<u32, *const u32>) -> usize {
    (*Hasher::AddRange___wrap_iter_const_u32_ptr(&mut Hasher::new(), v.begin(), v.__Cr_end_const_2c54d())).hash()
}

#[inline(always)]
pub unsafe fn hash_value_const_u64_128(v: span_const_u64_128) -> usize {
    (*Hasher::AddRange___wrap_iter_const_u64_ptr(&mut Hasher::new(), v.begin(), v.__Cr_end_const_45147())).hash()
}

#[inline(always)]
pub unsafe fn hash_value_const_u64_18446744073709551615(v: __Cr_span_af3c9<u64, *const u64>) -> usize {
    (*Hasher::AddRange___wrap_iter_const_u64_ptr(&mut Hasher::new(), v.begin(), v.__Cr_end_const_2c54d())).hash()
}

#[inline(always)]
pub unsafe fn hash_value_const_usize_128(v: span_const_usize_128) -> usize {
    (*Hasher::AddRange___wrap_iter_const_usize_ptr(&mut Hasher::new(), v.begin(), v.__Cr_end_const_45147())).hash()
}

#[inline(always)]
pub unsafe fn hash_value_const_usize_18446744073709551615(v: __Cr_span_af3c9<usize, *const usize>) -> usize {
    (*Hasher::AddRange___wrap_iter_const_usize_ptr(&mut Hasher::new(), v.begin(), v.__Cr_end_const_2c54d())).hash()
}

#[inline(always)]
pub unsafe fn hash_value_const_u16_128(v: span_const_u16_128) -> usize {
    (*Hasher::AddRange___wrap_iter_const_u16_ptr(&mut Hasher::new(), v.begin(), v.__Cr_end_const_45147())).hash()
}

#[inline(always)]
pub unsafe fn hash_value_const_u16_18446744073709551615(v: __Cr_span_af3c9<u16, *const u16>) -> usize {
    (*Hasher::AddRange___wrap_iter_const_u16_ptr(&mut Hasher::new(), v.begin(), v.__Cr_end_const_2c54d())).hash()
}

#[inline(always)]
pub unsafe fn hash_value_const_Foo_18446744073709551615(v: __Cr_span_af3c9<Foo, *const Foo>) -> usize {
    (*Hasher::AddRange___wrap_iter_const_Foo_ptr(&mut Hasher::new(), v.begin(), v.__Cr_end_const_2c54d())).hash()
}

#[inline(always)]
pub unsafe fn hash_value_f64_18446744073709551615(v: __Cr_span_af3c9<f64, *mut f64>) -> usize {
    (*Hasher::AddRange___wrap_iter_f64_ptr(&mut Hasher::new(), v.begin(), v.__Cr_end_const_0c91f())).hash()
}

#[inline(always)]
pub unsafe fn hash_value_f32_18446744073709551615(v: __Cr_span_af3c9<f32, *mut f32>) -> usize {
    (*Hasher::AddRange___wrap_iter_f32_ptr(&mut Hasher::new(), v.begin(), v.__Cr_end_const_0c91f())).hash()
}

#[inline(always)]
pub unsafe fn hash_value_i32_18446744073709551615(v: __Cr_span_af3c9<i32, *mut i32>) -> usize {
    (*Hasher::AddRange___wrap_iter_i32_ptr(&mut Hasher::new(), v.begin(), v.__Cr_end_const_0c91f())).hash()
}

#[inline(always)]
pub unsafe fn hash_value_i64_18446744073709551615(v: __Cr_span_af3c9<i64, *mut i64>) -> usize {
    (*Hasher::AddRange___wrap_iter_i64_ptr(&mut Hasher::new(), v.begin(), v.__Cr_end_const_0c91f())).hash()
}

#[inline(always)]
pub unsafe fn hash_value_isize_18446744073709551615(v: __Cr_span_af3c9<isize, *mut isize>) -> usize {
    (*Hasher::AddRange___wrap_iter_isize_ptr(&mut Hasher::new(), v.begin(), v.__Cr_end_const_0c91f())).hash()
}

#[inline(always)]
pub unsafe fn hash_value_i16_18446744073709551615(v: __Cr_span_af3c9<i16, *mut i16>) -> usize {
    (*Hasher::AddRange___wrap_iter_i16_ptr(&mut Hasher::new(), v.begin(), v.__Cr_end_const_0c91f())).hash()
}

#[inline(always)]
pub unsafe fn hash_value_i8_18446744073709551615(v: __Cr_span_af3c9<i8, *mut i8>) -> usize {
    (*Hasher::AddRange___wrap_iter_i8_ptr(&mut Hasher::new(), v.begin(), v.__Cr_end_const_0c91f())).hash()
}

#[inline(always)]
pub unsafe fn hash_value_u8_18446744073709551615(v: __Cr_span_af3c9<u8, *mut u8>) -> usize {
    (*Hasher::AddRange___wrap_iter_u8_ptr(&mut Hasher::new(), v.begin(), v.__Cr_end_const_0c91f())).hash()
}

#[inline(always)]
pub unsafe fn hash_value_u32_18446744073709551615(v: __Cr_span_af3c9<u32, *mut u32>) -> usize {
    (*Hasher::AddRange___wrap_iter_u32_ptr(&mut Hasher::new(), v.begin(), v.__Cr_end_const_0c91f())).hash()
}

#[inline(always)]
pub unsafe fn hash_value_u64_18446744073709551615(v: __Cr_span_af3c9<u64, *mut u64>) -> usize {
    (*Hasher::AddRange___wrap_iter_u64_ptr(&mut Hasher::new(), v.begin(), v.__Cr_end_const_0c91f())).hash()
}

#[inline(always)]
pub unsafe fn hash_value_usize_18446744073709551615(v: __Cr_span_af3c9<usize, *mut usize>) -> usize {
    (*Hasher::AddRange___wrap_iter_usize_ptr(&mut Hasher::new(), v.begin(), v.__Cr_end_const_0c91f())).hash()
}

#[inline(always)]
pub unsafe fn hash_value_u16_18446744073709551615(v: __Cr_span_af3c9<u16, *mut u16>) -> usize {
    (*Hasher::AddRange___wrap_iter_u16_ptr(&mut Hasher::new(), v.begin(), v.__Cr_end_const_0c91f())).hash()
}

impl hash<f32> {
    #[inline(always)]
    pub unsafe fn call_f32_ref(self, v: f32) -> usize { hash_value_f32(v) }
}

impl hash<i64> {
    #[inline(always)]
    pub unsafe fn call_i64_ref(self, v: i64) -> usize { hash_value_i64(v) }
}

impl hash<i16> {
    #[inline(always)]
    pub unsafe fn call_i16_ref(self, v: i16) -> usize { hash_value_i16(v) }
}

impl hash<span_const_f64_128> {
    #[inline(always)]
    pub unsafe fn call_span_const_f64_128_ref(self, v: span_const_f64_128) -> usize { hash_value_const_f64_128(v) }
}

impl hash_span_const_f64 {
    #[inline(always)]
    pub unsafe fn call_span_const_f64_ref(self, v: __Cr_span_af3c9<f64, *const f64>) -> usize {
        hash_value_const_f64_18446744073709551615(v)
    }
}

impl hash<span_const_f32_128> {
    #[inline(always)]
    pub unsafe fn call_span_const_f32_128_ref(self, v: span_const_f32_128) -> usize { hash_value_const_f32_128(v) }
}

impl hash_span_const_f32 {
    #[inline(always)]
    pub unsafe fn call_span_const_f32_ref(self, v: __Cr_span_af3c9<f32, *const f32>) -> usize {
        hash_value_const_f32_18446744073709551615(v)
    }
}

impl hash<span_const_i32_128> {
    #[inline(always)]
    pub unsafe fn call_span_const_i32_128_ref(self, v: span_const_i32_128) -> usize { hash_value_const_i32_128(v) }
}

impl hash_span_const_i32 {
    #[inline(always)]
    pub unsafe fn call_span_const_i32_ref(self, v: __Cr_span_af3c9<i32, *const i32>) -> usize {
        hash_value_const_i32_18446744073709551615(v)
    }
}

impl hash<span_const_i64_128> {
    #[inline(always)]
    pub unsafe fn call_span_const_i64_128_ref(self, v: span_const_i64_128) -> usize { hash_value_const_i64_128(v) }
}

impl hash_span_const_i64 {
    #[inline(always)]
    pub unsafe fn call_span_const_i64_ref(self, v: __Cr_span_af3c9<i64, *const i64>) -> usize {
        hash_value_const_i64_18446744073709551615(v)
    }
}

impl hash<span_const_isize_128> {
    #[inline(always)]
    pub unsafe fn call_span_const_isize_128_ref(self, v: span_const_isize_128) -> usize {
        hash_value_const_isize_128(v)
    }
}

impl hash_span_const_isize {
    #[inline(always)]
    pub unsafe fn call_span_const_isize_ref(self, v: __Cr_span_af3c9<isize, *const isize>) -> usize {
        hash_value_const_isize_18446744073709551615(v)
    }
}

impl hash<span_const_i16_128> {
    #[inline(always)]
    pub unsafe fn call_span_const_i16_128_ref(self, v: span_const_i16_128) -> usize { hash_value_const_i16_128(v) }
}

impl hash_span_const_i16 {
    #[inline(always)]
    pub unsafe fn call_span_const_i16_ref(self, v: __Cr_span_af3c9<i16, *const i16>) -> usize {
        hash_value_const_i16_18446744073709551615(v)
    }
}

impl hash<span_const_i8_128> {
    #[inline(always)]
    pub unsafe fn call_span_const_i8_128_ref(self, v: span_const_i8_128) -> usize { hash_value_const_i8_128(v) }
}

impl hash_span_const_i8 {
    #[inline(always)]
    pub unsafe fn call_span_const_i8_ref(self, v: __Cr_span_af3c9<i8, *const i8>) -> usize {
        hash_value_const_i8_18446744073709551615(v)
    }
}

impl hash<span_const_u8_128> {
    #[inline(always)]
    pub unsafe fn call_span_const_u8_128_ref(self, v: span_const_u8_128) -> usize { hash_value_const_u8_128(v) }
}

impl hash<__Cr_span_af3c9<u8, *const u8>> {
    #[inline(always)]
    pub unsafe fn call_span_const_u8_ref(self, v: __Cr_span_af3c9<u8, *const u8>) -> usize {
        hash_value_const_u8_18446744073709551615(v)
    }
}

impl hash<span_const_u32_128> {
    #[inline(always)]
    pub unsafe fn call_span_const_u32_128_ref(self, v: span_const_u32_128) -> usize { hash_value_const_u32_128(v) }
}

impl hash_span_const_u32 {
    #[inline(always)]
    pub unsafe fn call_span_const_u32_ref(self, v: __Cr_span_af3c9<u32, *const u32>) -> usize {
        hash_value_const_u32_18446744073709551615(v)
    }
}

impl hash<span_const_u64_128> {
    #[inline(always)]
    pub unsafe fn call_span_const_u64_128_ref(self, v: span_const_u64_128) -> usize { hash_value_const_u64_128(v) }
}

impl hash_span_const_u64 {
    #[inline(always)]
    pub unsafe fn call_span_const_u64_ref(self, v: __Cr_span_af3c9<u64, *const u64>) -> usize {
        hash_value_const_u64_18446744073709551615(v)
    }
}

impl hash<span_const_usize_128> {
    #[inline(always)]
    pub unsafe fn call_span_const_usize_128_ref(self, v: span_const_usize_128) -> usize {
        hash_value_const_usize_128(v)
    }
}

impl hash_span_const_usize {
    #[inline(always)]
    pub unsafe fn call_span_const_usize_ref(self, v: __Cr_span_af3c9<usize, *const usize>) -> usize {
        hash_value_const_usize_18446744073709551615(v)
    }
}

impl hash<span_const_u16_128> {
    #[inline(always)]
    pub unsafe fn call_span_const_u16_128_ref(self, v: span_const_u16_128) -> usize { hash_value_const_u16_128(v) }
}

impl hash<__Cr_span_af3c9<u16, *const u16>> {
    #[inline(always)]
    pub unsafe fn call_span_const_u16_ref(self, v: __Cr_span_af3c9<u16, *const u16>) -> usize {
        hash_value_const_u16_18446744073709551615(v)
    }
}

impl hash_span_const_Foo {
    #[inline(always)]
    pub unsafe fn call_span_const_Foo_ref(self, v: __Cr_span_af3c9<Foo, *const Foo>) -> usize {
        hash_value_const_Foo_18446744073709551615(v)
    }
}

impl hash_span_f64 {
    #[inline(always)]
    pub unsafe fn call_span_f64_ref(self, v: __Cr_span_af3c9<f64, *mut f64>) -> usize {
        hash_value_f64_18446744073709551615(v)
    }
}

impl hash_span_f32 {
    #[inline(always)]
    pub unsafe fn call_span_f32_ref(self, v: __Cr_span_af3c9<f32, *mut f32>) -> usize {
        hash_value_f32_18446744073709551615(v)
    }
}

impl hash_span_i32 {
    #[inline(always)]
    pub unsafe fn call_span_i32_ref(self, v: __Cr_span_af3c9<i32, *mut i32>) -> usize {
        hash_value_i32_18446744073709551615(v)
    }
}

impl hash_span_i64 {
    #[inline(always)]
    pub unsafe fn call_span_i64_ref(self, v: __Cr_span_af3c9<i64, *mut i64>) -> usize {
        hash_value_i64_18446744073709551615(v)
    }
}

impl hash_span_isize {
    #[inline(always)]
    pub unsafe fn call_span_isize_ref(self, v: __Cr_span_af3c9<isize, *mut isize>) -> usize {
        hash_value_isize_18446744073709551615(v)
    }
}

impl hash_span_i16 {
    #[inline(always)]
    pub unsafe fn call_span_i16_ref(self, v: __Cr_span_af3c9<i16, *mut i16>) -> usize {
        hash_value_i16_18446744073709551615(v)
    }
}

impl hash_span_i8 {
    #[inline(always)]
    pub unsafe fn call_span_i8_ref(self, v: __Cr_span_af3c9<i8, *mut i8>) -> usize {
        hash_value_i8_18446744073709551615(v)
    }
}

impl hash_span_u8 {
    #[inline(always)]
    pub unsafe fn call_span_u8_ref(self, v: __Cr_span_af3c9<u8, *mut u8>) -> usize {
        hash_value_u8_18446744073709551615(v)
    }
}

impl hash_span_u32 {
    #[inline(always)]
    pub unsafe fn call_span_u32_ref(self, v: __Cr_span_af3c9<u32, *mut u32>) -> usize {
        hash_value_u32_18446744073709551615(v)
    }
}

impl hash_span_u64 {
    #[inline(always)]
    pub unsafe fn call_span_u64_ref(self, v: __Cr_span_af3c9<u64, *mut u64>) -> usize {
        hash_value_u64_18446744073709551615(v)
    }
}

impl hash_span_usize {
    #[inline(always)]
    pub unsafe fn call_span_usize_ref(self, v: __Cr_span_af3c9<usize, *mut usize>) -> usize {
        hash_value_usize_18446744073709551615(v)
    }
}

impl hash_span_u16 {
    #[inline(always)]
    pub unsafe fn call_span_u16_ref(self, v: __Cr_span_af3c9<u16, *mut u16>) -> usize {
        hash_value_u16_18446744073709551615(v)
    }
}

impl hash<u64> {
    #[inline(always)]
    pub unsafe fn call_u64_ref(self, v: u64) -> usize { hash_value_u64(v) }
}

impl hash<Foo> {
    #[inline(always)]
    pub unsafe fn call_Foo_ref(self, v: *const Foo) -> usize { hash_value(v) }
}

/// TODO(clemensb): Depending on the types in this template the compiler might
/// pick {hash_combine(size_t, size_t)} instead. Thus remove this template and
/// switch callers to {Hasher::Combine}.
#[inline(always)]
pub unsafe fn hash_combine_i32_f64(vs: i32, vs_2: *const f64) -> usize { Hasher::Combine_i32_f64(vs, vs_2) }

#[inline(always)]
pub unsafe fn hash_combine_i32_i32_i32_i32(vs: i32, vs_2: *const i32, vs_3: *const i32, vs_4: *const i32) -> usize {
    Hasher::Combine_i32_i32_i32_i32(vs, vs_2, vs_3, vs_4)
}

/// TODO(clemensb): Switch users to {Hasher{}.AddRange(first, last).hash()}.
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
