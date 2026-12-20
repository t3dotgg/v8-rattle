// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/ios

use crate::imports::{__call_callbacks, basic_ios_vtable, copyfmt};
use crate::lib::ios::{basic_ios, ios_base};
use crate::lib::streambuf::basic_streambuf;

impl basic_ios {
    #[inline]
    pub unsafe fn not(this: *const Self) -> bool { Self::fail(this) }

    #[inline]
    pub unsafe fn eof(this: *const Self) -> bool { ios_base::eof(this as *const ios_base) }

    #[inline]
    pub unsafe fn exceptions_with_iostate(this: *mut Self, __iostate: u32) {
        ios_base::exceptions_with_iostate(this as *mut ios_base, __iostate);
    }

    /// 27.5.4.1 Constructor/destructor:
    #[inline]
    pub unsafe fn construct_with_sb(this: *mut Self, __sb: *mut basic_streambuf) {
        ios_base::construct(this as *mut ios_base);
        (*this).base.vptr = (basic_ios_vtable.p() as *const usize).add(2) as *const rt::Table;
        Self::init(this, __sb);
    }

    #[inline]
    pub unsafe fn rdbuf_with_sb(this: *mut Self, __sb: *mut basic_streambuf) -> *mut basic_streambuf {
        let r = Self::rdbuf(this);
        ios_base::rdbuf_with_sb(this as *mut ios_base, __sb as *mut rt::c_void);
        r
    }

    pub unsafe fn copyfmt(this: *mut Self, __rhs: *const Self) -> *mut Self {
        if this as *const Self != __rhs {
            __call_callbacks(this as *mut ios_base, ios_base::ERASE_EVENT);
            copyfmt(this as *mut ios_base, __rhs as *const ios_base);
            (*this).__tie = (*__rhs).__tie;
            (*this).__fill = (*(__rhs as *mut Self)).__fill;
            __call_callbacks(this as *mut ios_base, ios_base::COPYFMT_EVENT);
            Self::exceptions_with_iostate(this, Self::exceptions(__rhs));
        }
        this
    }
}
