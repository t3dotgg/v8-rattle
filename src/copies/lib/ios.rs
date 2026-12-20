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

use crate::imports::{__call_callbacks, copyfmt, ios_VTABLE};
use crate::lib::ios::{ios, ios_base};
use crate::lib::streambuf::streambuf;

impl ios {
    #[inline]
    pub unsafe fn op_lnot(this: *const Self) -> bool { Self::fail(this) }

    #[inline]
    pub unsafe fn eof(this: *const Self) -> bool { ios_base::eof(this as *const ios_base) }

    #[inline]
    pub unsafe fn exceptions(this: *mut Self, __iostate: u32) {
        ios_base::exceptions(this as *mut ios_base, __iostate);
    }

    /// 27.5.4.1 Constructor/destructor:
    #[inline]
    pub unsafe fn ctor_streambuf_ptr(this: *mut Self, __sb: *mut streambuf) {
        ios_base::ctor(this as *mut ios_base);
        (*this).base.vptr = (ios_VTABLE.p() as *const usize).add(2) as *const rt::Table;
        Self::init(this, __sb);
    }

    #[inline]
    pub unsafe fn rdbuf_streambuf_ptr(this: *mut Self, __sb: *mut streambuf) -> *mut streambuf {
        let r = Self::rdbuf(this);
        ios_base::rdbuf_void_ptr(this as *mut ios_base, __sb as *mut rt::c_void);
        r
    }

    pub unsafe fn copyfmt(this: *mut Self, __rhs: *const Self) -> *mut Self {
        if this as *const Self != __rhs {
            __call_callbacks(this as *mut ios_base, ios_base::erase_event);
            copyfmt(this as *mut ios_base, __rhs as *const ios_base);
            (*this).__tie_ = (*__rhs).__tie_;
            (*this).__fill_ = (*(__rhs as *mut Self)).__fill_;
            __call_callbacks(this as *mut ios_base, ios_base::copyfmt_event);
            Self::exceptions(this, Self::exceptions_const(__rhs));
        }
        this
    }
}
