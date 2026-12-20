// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__iterator/back_insert_iterator.h, third_party/libc++/src/include/__iterator/insert_iterator.h, third_party/libc++/src/include/__iterator/istreambuf_iterator.h

use crate::lib::hash_table::{HashNodeI8CharTraits, __hash_const_iterator};
use crate::lib::iterator::{InsertIteratorString, __wrap_iter, back_insert_iterator, insert_iterator, istreambuf_iterator};
use crate::lib::streambuf::basic_streambuf;
use crate::lib::string::{CharTraitsI8, basic_string};
use crate::lib::unordered_set::UnorderedSetString;
use crate::lib::vector::{VectorElementOfImplCorpusTypeAllocator, VectorStringAllocator};

impl back_insert_iterator<VectorElementOfImplCorpusTypeAllocator> {
    #[inline]
    pub unsafe fn assign_usize(this: *mut Self, __value: usize) -> *mut Self {
        VectorElementOfImplCorpusTypeAllocator::push_back_usize_2((*this).container, __value);
        this
    }
}

impl InsertIteratorString {
    #[inline]
    pub unsafe fn assign_string(this: *mut Self, __value: *mut basic_string<i8>) -> *mut Self {
        (*this).iter = UnorderedSetString::insert_string((*this).container, (*this).iter, __value);
        __hash_const_iterator::<*mut HashNodeI8CharTraits>::inc(&raw mut (*this).iter);
        this
    }
}

impl insert_iterator<VectorStringAllocator> {
    #[inline]
    pub unsafe fn assign_string(this: *mut Self, __value: *mut basic_string<i8>) -> *mut Self {
        (*this).iter = VectorStringAllocator::insert_move_string_2(
            (*this).container,
            __wrap_iter::<*const basic_string<i8>>::from_ptr((*this).iter),
            __value,
        );
        __wrap_iter::<*mut basic_string<i8>>::inc_2(&raw mut (*this).iter);
        this
    }
}

impl istreambuf_iterator {
    #[inline]
    pub unsafe fn __test_for_eof_2(this: *const Self) -> bool {
        if !(*(this as *mut Self)).__sbuf.is_null()
            && CharTraitsI8::eq_int_type_2(basic_streambuf::sgetc((*(this as *mut Self)).__sbuf), CharTraitsI8::eof_2())
        {
            (*(this as *mut Self)).__sbuf = std::ptr::null_mut::<basic_streambuf>();
        }
        (*(this as *mut Self)).__sbuf.is_null()
    }

    #[inline]
    pub unsafe fn from_streambuf(__s: *mut basic_streambuf) -> Self { Self { __sbuf: __s } }

    #[inline]
    pub unsafe fn equal_2(this: *const Self, __b: *const Self) -> bool {
        Self::__test_for_eof_2(this) == Self::__test_for_eof_2(__b)
    }
}

#[inline]
pub unsafe fn eq(__a: *const istreambuf_iterator, __b: *const istreambuf_iterator) -> bool {
    istreambuf_iterator::equal_2(__a, __b)
}
