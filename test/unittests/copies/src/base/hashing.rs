// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/hashing.h

use crate::lib::iterator::{__wrap_iter, eq_wrap_iter};
use crate::lib::span::span;
use crate::src::base::hashing::{Hasher, hash};
use crate::test_::unittests::base::hashing_unittest::Foo;
use rt::{Place as _, Ptr, Text as _};

impl Hasher {
    /// Hash a range of values and combine the hashes into this hasher's hash.
    #[inline]
    pub unsafe fn add_range_with_last_i32(&self, mut first: Ptr<i32>, last: Ptr<i32>) -> Ptr<Self> {
        // TODO(clemensb): If the iterator returns an integral or POD value smaller
        // than size_t we can combine multiple elements together to get better
        // hashing performance.
        while first != last {
            self.add_i32(*first);
            first = first.add(1);
        }
        self.p()
    }

    #[inline]
    pub unsafe fn add_range_with_last_foo_wrap_iter(
        &self,
        first: __wrap_iter<Ptr<Foo>>,
        last: __wrap_iter<Ptr<Foo>>,
    ) -> Ptr<Self> {
        // TODO(clemensb): If the iterator returns an integral or POD value smaller
        // than size_t we can combine multiple elements together to get better
        // hashing performance.
        while !eq_wrap_iter(first, last) {
            self.add_3(first.deref());
            first.inc();
        }
        self.p()
    }

    #[inline]
    pub unsafe fn add_range_with_last_foo(&self, mut first: Ptr<Foo>, last: Ptr<Foo>) -> Ptr<Self> {
        // TODO(clemensb): If the iterator returns an integral or POD value smaller
        // than size_t we can combine multiple elements together to get better
        // hashing performance.
        while first != last {
            self.add_3(first);
            first = first.add(1);
        }
        self.p()
    }

    /// Hash multiple values and combine their hashes.
    #[inline]
    pub unsafe fn combine_with_4_args(ts: i32, ts_2: Ptr<i32>, ts_3: Ptr<i32>, ts_4: Ptr<i32>) -> usize {
        let hasher = Self::new();
        hasher.add_i32(ts);
        hasher.add_i32(*ts_2);
        hasher.add_i32(*ts_3);
        hasher.add_i32(*ts_4);
        hasher.hash()
    }
}

#[inline(always)]
pub unsafe fn hash_value(v: span<Foo>) -> usize {
    Ptr::to(&mut Hasher::new()).add_range_with_last_foo_wrap_iter(v.begin(), v.end()).hash()
}

impl hash<span<Foo>> {
    #[inline(always)]
    pub unsafe fn call_foo(self, v: span<Foo>) -> usize { hash_value(v) }
}

/// TODO(clemensb): Depending on the types in this template the compiler might
/// pick {hash_combine(size_t, size_t)} instead. Thus remove this template and
/// switch callers to {Hasher::Combine}.
#[inline(always)]
pub unsafe fn hash_combine(vs: i32, vs_2: Ptr<i32>, vs_3: Ptr<i32>, vs_4: Ptr<i32>) -> usize {
    Hasher::combine_with_4_args(vs, vs_2, vs_3, vs_4)
}

/// TODO(clemensb): Switch users to {Hasher{}.AddRange(first, last).hash()}.
#[inline(always)]
pub unsafe fn hash_range(first: Ptr<Foo>, last: Ptr<Foo>) -> usize {
    Ptr::to(&mut Hasher::new()).add_range_with_last_foo(first, last).hash()
}
