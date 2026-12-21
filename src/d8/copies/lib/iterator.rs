// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__iterator/distance.h, third_party/libc++/src/include/__iterator/ostream_iterator.h, third_party/libc++/src/include/__iterator/wrap_iter.h

use crate::lib::hash_table::{HashNodeCounter, __hash_iterator};
use crate::lib::iterator::__wrap_iter;
use crate::lib::ostream::{ostream, print_str, print_string};
use crate::lib::string::string;
use crate::lib::tuple::TuplePromise;
use crate::lib::unordered_map::{__hash_map_iterator, eq};
use rt::{Place as _, Ptr, Text as _};

#[inline]
pub unsafe fn __distance(
    __first: __hash_map_iterator<__hash_iterator<Ptr<HashNodeCounter>>>,
    __last: __hash_map_iterator<__hash_iterator<Ptr<HashNodeCounter>>>,
) -> isize {
    let mut r: isize = 0;
    while !eq(__first, __last) {
        r = r.wrapping_add(1);
        __first.inc();
    }
    r
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ostream_iterator {
    pub __out_stream: Ptr<ostream>,
    pub __delim: Ptr<i8>,
}

impl ostream_iterator {
    #[inline]
    pub unsafe fn new(__s: Ptr<ostream>, __delimiter: Ptr<i8>) -> Self {
        Self { __out_stream: __s, __delim: __delimiter }
    }

    #[inline]
    pub unsafe fn assign(&self, __value: Ptr<string>) -> Ptr<Self> {
        print_string(self.__out_stream, __value);
        if !self.__delim.is_null() {
            print_str(self.__out_stream, self.__delim);
        }
        self.p()
    }

    #[inline]
    pub unsafe fn deref(&self) -> Ptr<Self> { self.p() }
}

impl __wrap_iter<Ptr<TuplePromise>> {
    #[inline]
    pub unsafe fn post_dec(&self, p1: i32) -> Self {
        let tmp = *self;
        self.dec();
        tmp
    }
}
