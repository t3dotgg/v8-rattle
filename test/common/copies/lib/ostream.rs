//===---------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===---------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__ostream/basic_ostream.h

use crate::lib::ios::{basic_ios, ios_base};
use crate::lib::iterator::{istreambuf_iterator, ostreambuf_iterator};
use crate::lib::ostream::{basic_ostream, basic_ostream_sentry};
use crate::lib::streambuf::basic_streambuf;
use crate::test_::common::copies::lib::iterator::eq;

impl basic_ostream {
    pub unsafe fn shl_streambuf(this: *mut Self, __sb: *mut basic_streambuf) -> *mut Self {
        rt::scoped!(basic_ostream_sentry, s = basic_ostream_sentry::new(this));
        if basic_ostream_sentry::to_bool(&raw const s) {
            if !__sb.is_null() {
                let mut i = istreambuf_iterator::from_streambuf(__sb);
                let eof = istreambuf_iterator::new();
                let mut o = ostreambuf_iterator::new(this);
                let mut c: usize = 0;
                while !eq(&raw const i, &raw const eof) {
                    let a = istreambuf_iterator::deref(&raw const i);
                    ostreambuf_iterator::assign(ostreambuf_iterator::deref(&raw mut o), a);
                    if o.failed() {
                        break;
                    }
                    istreambuf_iterator::inc(&raw mut i);
                    c = c.wrapping_add(1);
                }
                if c == 0 {
                    basic_ios::setstate(rt::virtual_base::<Self, basic_ios>(this, -3), ios_base::FAILBIT);
                }
            } else {
                basic_ios::setstate(rt::virtual_base::<Self, basic_ios>(this, -3), ios_base::BADBIT);
            }
        }
        this
    }
}
