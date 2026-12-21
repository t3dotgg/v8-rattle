// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__iterator/back_insert_iterator.h, third_party/libc++/src/include/__iterator/data.h, third_party/libc++/src/include/__iterator/insert_iterator.h, third_party/libc++/src/include/__iterator/istreambuf_iterator.h

use crate::lib::iterator::{InsertIteratorString, __wrap_iter, back_insert_iterator, insert_iterator, istreambuf_iterator};
use crate::lib::memory::allocator;
use crate::lib::streambuf::streambuf;
use crate::lib::string::{CharTraitsI8, string};
use crate::lib::vector::vector;
use crate::src::wasm::wasm_module_builder::ZoneBuffer;
use rt::{Place as _, Ptr, Text as _};

impl back_insert_iterator<vector<usize, allocator<usize>>> {
    #[inline]
    pub unsafe fn assign_copy_usize(&self, __value: usize) -> Ptr<Self> {
        self.container.push_back_copy_usize_2(__value);
        self.p()
    }
}

#[inline]
pub unsafe fn data(__c: Ptr<ZoneBuffer>) -> Ptr<u8> { __c.data() }

impl InsertIteratorString {
    #[inline]
    pub unsafe fn assign_string(&self, __value: Ptr<string>) -> Ptr<Self> {
        self.m().iter = self.container.insert_string(self.iter, __value);
        self.iter.inc();
        self.p()
    }
}

impl insert_iterator<vector<string, allocator<string>>> {
    #[inline]
    pub unsafe fn assign_string(&self, __value: Ptr<string>) -> Ptr<Self> {
        self.m().iter = self.container.insert(__wrap_iter::from_ptr(self.iter), __value);
        self.iter.inc();
        self.p()
    }
}

impl istreambuf_iterator {
    #[inline]
    pub unsafe fn __test_for_eof_2(&self) -> bool {
        if !self.__sbuf.is_null() && CharTraitsI8::eq_int_type_2(self.__sbuf.sgetc(), CharTraitsI8::eof_2()) {
            self.m().__sbuf = Ptr::null();
        }
        self.__sbuf.is_null()
    }

    #[inline]
    pub unsafe fn from_streambuf(__s: Ptr<streambuf>) -> Self { Self { __sbuf: __s } }

    #[inline]
    pub unsafe fn equal_2(&self, __b: Ptr<Self>) -> bool { self.__test_for_eof_2() == __b.__test_for_eof_2() }
}

#[inline]
pub unsafe fn eq(__a: Ptr<istreambuf_iterator>, __b: Ptr<istreambuf_iterator>) -> bool { __a.equal_2(__b) }
