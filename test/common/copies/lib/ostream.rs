//===---------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===---------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__ostream/basic_ostream.h

use crate::lib::ios::{ios, ios_base};
use crate::lib::iterator::{istreambuf_iterator, ostreambuf_iterator};
use crate::lib::ostream::{basic_ostream_sentry, ostream};
use crate::lib::streambuf::streambuf;
use crate::test_::common::copies::lib::iterator::eq;
use rt::{Place as _, Ptr, Text as _};

impl ostream {
    pub unsafe fn shl_streambuf(&self, __sb: Ptr<streambuf>) -> Ptr<Self> {
        rt::scoped!(basic_ostream_sentry, s = basic_ostream_sentry::new(self.p()));
        if s.to_bool() {
            if !__sb.is_null() {
                let i = istreambuf_iterator::from_streambuf(__sb);
                let eof = istreambuf_iterator::new();
                let o = ostreambuf_iterator::new(self.p());
                let mut c: usize = 0;
                while !eq(i.p(), eof.p()) {
                    let a = i.deref();
                    o.deref().assign(a);
                    if o.failed() {
                        break;
                    }
                    i.inc();
                    c = c.wrapping_add(1);
                }
                if c == 0 {
                    rt::virtual_base::<Self, ios>(self.p(), -3).setstate(ios_base::FAILBIT);
                }
            } else {
                rt::virtual_base::<Self, ios>(self.p(), -3).setstate(ios_base::BADBIT);
            }
        }
        self.p()
    }
}
