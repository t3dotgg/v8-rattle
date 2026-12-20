// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__iterator/access.h, third_party/libc++/src/include/__iterator/distance.h, third_party/libc++/src/include/__iterator/ostream_iterator.h, third_party/libc++/src/include/__iterator/wrap_iter.h

use crate::lib::hash_table::{HashNodeCounter, __hash_iterator};
use crate::lib::iterator::__wrap_iter;
use crate::lib::ostream::{ostream, print_str, print_string};
use crate::lib::span::span;
use crate::lib::string::string;
use crate::lib::tuple::TuplePromise;
use crate::lib::unordered_map::{__hash_map_iterator, eq};
use crate::src::base::vector::Vector;
use crate::src::d8::d8::Counter;

#[inline]
pub unsafe fn begin(__c: Vector<u8>) -> *mut u8 {
    // --------
    __c.begin()
}

#[inline]
pub unsafe fn end_span(__c: span<u8, *const u8>) -> __wrap_iter<*const u8> {
    // --------
    __c.end()
}

#[inline]
pub unsafe fn end_span_2(__c: span<u8>) -> __wrap_iter<*mut u8> {
    // --------
    __c.end()
}

#[inline]
pub unsafe fn end_vector(__c: Vector<u8>) -> *mut u8 {
    // --------
    __c.end()
}

#[inline]
pub unsafe fn __distance(
    mut __first: __hash_map_iterator<__hash_iterator<*mut HashNodeCounter>>,
    __last: __hash_map_iterator<__hash_iterator<*mut HashNodeCounter>>,
) -> isize {
    let mut r: isize = 0;
    while !eq::<string, *mut Counter>(__first, __last) {
        r = r.wrapping_add(1);
        __hash_map_iterator::<__hash_iterator<*mut HashNodeCounter>>::inc(&raw mut __first);
    }
    r
}

#[inline]
pub unsafe fn distance(
    __first: __hash_map_iterator<__hash_iterator<*mut HashNodeCounter>>,
    __last: __hash_map_iterator<__hash_iterator<*mut HashNodeCounter>>,
) -> isize {
    __distance(__first, __last)
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ostream_iterator {
    pub __out_stream: *mut ostream,
    pub __delim: *const i8,
}

impl ostream_iterator {
    #[inline]
    pub unsafe fn new(__s: *mut ostream, __delimiter: *const i8) -> Self {
        Self { __out_stream: __s, __delim: __delimiter }
    }

    #[inline]
    pub unsafe fn assign(this: *mut Self, __value: *const string) -> *mut Self {
        print_string((*this).__out_stream, __value);
        if !(*this).__delim.is_null() {
            print_str((*this).__out_stream, (*this).__delim);
        }
        this
    }

    #[inline]
    pub unsafe fn deref(this: *mut Self) -> *mut Self { this }
}

impl __wrap_iter<*mut TuplePromise> {
    #[inline]
    pub unsafe fn post_dec(this: *mut Self, p1: i32) -> Self {
        let tmp = *this;
        Self::dec(this);
        tmp
    }
}
