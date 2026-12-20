//===---------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===---------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__ostream/basic_ostream.h

use crate::copies::lib::__ostream::basic_ostream::{ostream, ostream_sentry};
use crate::lib::__iterator::istreambuf_iterator::istreambuf_iterator_i8;
use crate::lib::__iterator::ostreambuf_iterator::ostreambuf_iterator_i8;
use crate::lib::ios::{ios, ios_base};
use crate::lib::streambuf::streambuf;
use crate::test_::common::copies::lib::__iterator::istreambuf_iterator::op_eq_i8_char_traits_i8;

impl ostream {
    pub unsafe fn op_shl_streambuf_ptr(this: *mut Self, __sb: *mut streambuf) -> *mut Self {
        let mut s = ostream_sentry::new(this);
        let ___s = rt::guard(&raw mut s);
        if ostream_sentry::to_bool(&raw const s) {
            if !__sb.is_null() {
                let mut i = istreambuf_iterator_i8::new_streambuf_ptr(__sb);
                let eof = istreambuf_iterator_i8::new();
                let mut o = ostreambuf_iterator_i8::new(this);
                let mut c: usize = 0;
                while !op_eq_i8_char_traits_i8(&raw const i, &raw const eof) {
                    let a_1 = istreambuf_iterator_i8::op_deref(&raw const i);
                    ostreambuf_iterator_i8::op_assign(ostreambuf_iterator_i8::op_deref(&raw mut o), a_1);
                    if o.failed() {
                        break;
                    }
                    istreambuf_iterator_i8::op_inc(&raw mut i);
                    c = c.wrapping_add(1);
                }
                if c == 0 {
                    ios::setstate(rt::virtual_base::<Self, ios>(this, -3), ios_base::failbit);
                }
            } else {
                ios::setstate(rt::virtual_base::<Self, ios>(this, -3), ios_base::badbit);
            }
        }
        this
    }
}
