// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/hashing.h

use crate::lib::iterator::{__wrap_iter, eq_wrap_iter, eq_wrap_iter_wrap_iter};
use crate::lib::span::{span, span_2};
use crate::src::base::hashing::{Hasher, hash};
use crate::test_::unittests::base::hashing_unittest::Foo;

impl Hasher {
    /// Hash a range of values and combine the hashes into this hasher's hash.
    #[inline]
    pub unsafe fn add_range_with_last_i32(this: *mut Self, mut first: *mut i32, last: *mut i32) -> *mut Self {
        // TODO(clemensb): If the iterator returns an integral or POD value smaller
        // than size_t we can combine multiple elements together to get better
        // hashing performance.
        while first != last {
            Self::add_i32(this, *first);
            first = first.add(1);
        }
        this
    }

    #[inline]
    pub unsafe fn add_range_with_last_i32_wrap_iter(
        this: *mut Self,
        mut first: __wrap_iter<*const i32>,
        last: __wrap_iter<*const i32>,
    ) -> *mut Self {
        // TODO(clemensb): If the iterator returns an integral or POD value smaller
        // than size_t we can combine multiple elements together to get better
        // hashing performance.
        while !eq_wrap_iter_wrap_iter::<i32>(first, last) {
            Self::add_i32(this, *first.deref());
            __wrap_iter::<*const i32>::inc(&raw mut first);
        }
        this
    }

    #[inline]
    pub unsafe fn add_range_with_last_foo_wrap_iter(
        this: *mut Self,
        mut first: __wrap_iter<*const Foo>,
        last: __wrap_iter<*const Foo>,
    ) -> *mut Self {
        // TODO(clemensb): If the iterator returns an integral or POD value smaller
        // than size_t we can combine multiple elements together to get better
        // hashing performance.
        while !eq_wrap_iter_wrap_iter::<Foo>(first, last) {
            Self::add_3::<Foo>(this, first.deref());
            __wrap_iter::<*const Foo>::inc(&raw mut first);
        }
        this
    }

    #[inline]
    pub unsafe fn add_range_with_last_i32_wrap_iter_2(
        this: *mut Self,
        mut first: __wrap_iter<*mut i32>,
        last: __wrap_iter<*mut i32>,
    ) -> *mut Self {
        // TODO(clemensb): If the iterator returns an integral or POD value smaller
        // than size_t we can combine multiple elements together to get better
        // hashing performance.
        while !eq_wrap_iter::<i32>(first, last) {
            Self::add_i32(this, *first.deref());
            __wrap_iter::<*mut i32>::inc(&raw mut first);
        }
        this
    }

    #[inline]
    pub unsafe fn add_range_with_last_foo(this: *mut Self, mut first: *mut Foo, last: *mut Foo) -> *mut Self {
        // TODO(clemensb): If the iterator returns an integral or POD value smaller
        // than size_t we can combine multiple elements together to get better
        // hashing performance.
        while first != last {
            Self::add_3::<Foo>(this, first);
            first = first.add(1);
        }
        this
    }

    /// Hash multiple values and combine their hashes.
    #[inline]
    pub unsafe fn combine_i32_i32_i32(ts: i32, ts_2: *const i32, ts_3: *const i32, ts_4: *const i32) -> usize {
        let mut hasher = Self::new();
        Self::add_i32(&raw mut hasher, ts);
        Self::add_i32(&raw mut hasher, *ts_2);
        Self::add_i32(&raw mut hasher, *ts_3);
        Self::add_i32(&raw mut hasher, *ts_4);
        hasher.hash()
    }
}

#[inline(always)]
pub unsafe fn hash_value_i32(v: *mut [i32; 128]) -> usize {
    (*Hasher::add_range_with_last_i32(&mut Hasher::new(), v as *mut i32, (v as *mut i32).add(128))).hash()
}

#[inline(always)]
pub unsafe fn hash_value_u8(v: *mut [u8; 128]) -> usize {
    (*Hasher::add_range_with_last_u8(&mut Hasher::new(), v as *mut u8, (v as *mut u8).add(128))).hash()
}

#[inline(always)]
pub unsafe fn hash_value_span_i32_const_128(v: span_2<i32, 128, *const i32>) -> usize {
    (*Hasher::add_range_with_last_i32_wrap_iter(&mut Hasher::new(), v.begin(), v.end())).hash()
}

#[inline(always)]
pub unsafe fn hash_value_span_i32_const_18446744073709551615(v: span<i32, *const i32>) -> usize {
    (*Hasher::add_range_with_last_i32_wrap_iter(&mut Hasher::new(), v.begin(), v.end())).hash()
}

#[inline(always)]
pub unsafe fn hash_value_span_u8_const_128(v: span_2<u8, 128, *const u8>) -> usize {
    (*Hasher::add_range_with_last_str_wrap_iter(&mut Hasher::new(), v.begin(), v.end())).hash()
}

#[inline(always)]
pub unsafe fn hash_value_span_u8_const_18446744073709551615(v: span<u8, *const u8>) -> usize {
    (*Hasher::add_range_with_last_str_wrap_iter(&mut Hasher::new(), v.begin(), v.end())).hash()
}

#[inline(always)]
pub unsafe fn hash_value_span_foo(v: span<Foo, *const Foo>) -> usize {
    (*Hasher::add_range_with_last_foo_wrap_iter(&mut Hasher::new(), v.begin(), v.end())).hash()
}

#[inline(always)]
pub unsafe fn hash_value_span_i32(v: span<i32>) -> usize {
    (*Hasher::add_range_with_last_i32_wrap_iter_2(&mut Hasher::new(), v.begin(), v.end())).hash()
}

#[inline(always)]
pub unsafe fn hash_value_span_u8(v: span<u8>) -> usize {
    (*Hasher::add_range_with_last_u8_wrap_iter(&mut Hasher::new(), v.begin(), v.end())).hash()
}

impl hash<span<Foo, *const Foo>> {
    #[inline(always)]
    pub unsafe fn call_foo(self, v: span<Foo, *const Foo>) -> usize { hash_value_span_foo(v) }
}

/// TODO(clemensb): Depending on the types in this template the compiler might
/// pick {hash_combine(size_t, size_t)} instead. Thus remove this template and
/// switch callers to {Hasher::Combine}.
#[inline(always)]
pub unsafe fn hash_combine(vs: i32, vs_2: *const i32, vs_3: *const i32, vs_4: *const i32) -> usize {
    Hasher::combine_i32_i32_i32(vs, vs_2, vs_3, vs_4)
}

/// TODO(clemensb): Switch users to {Hasher{}.add_range(first, last).hash()}.
#[inline(always)]
pub unsafe fn hash_range_i32(first: *mut i32, last: *mut i32) -> usize {
    (*Hasher::add_range_with_last_i32(&mut Hasher::new(), first, last)).hash()
}

#[inline(always)]
pub unsafe fn hash_range_u8(first: *mut u8, last: *mut u8) -> usize {
    (*Hasher::add_range_with_last_u8(&mut Hasher::new(), first, last)).hash()
}

#[inline(always)]
pub unsafe fn hash_range_foo(first: *mut Foo, last: *mut Foo) -> usize {
    (*Hasher::add_range_with_last_foo(&mut Hasher::new(), first, last)).hash()
}
