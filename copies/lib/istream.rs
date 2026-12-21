// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/istream

use crate::imports::getloc;
use crate::lib::ios::{ios, ios_base};
use crate::lib::iterator::{eq, istreambuf_iterator};
use crate::lib::locale_dir::{ctype, ctype_base, locale, use_facet_ctype};
use crate::lib::ostream::ostream;
use crate::lib::streambuf::streambuf;
use crate::lib::string::{CharTraitsI8, string};
use rt::offset_of;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct istream {
    pub vptr: Ptr<rt::Table>,
    pub __gc: isize,
    pub base: ios,
}

rt::derives!(istream, base: ios);

impl istream {
    #[inline]
    pub unsafe fn construct_base(&self, vtt: Ptr<Ptr<rt::Table>>, __sb: Ptr<streambuf>) {
        self.m().vptr = *vtt;
        *rt::virtual_base::<Self, u8>(self.p(), -3).cast::<Ptr<rt::Table>>().m() = *vtt.add(1);
        self.m().__gc = 0;
        rt::virtual_base::<Self, ios>(self.p(), -3).init(__sb);
    }

    pub unsafe fn destroy_base(&self, vtt: Ptr<Ptr<rt::Table>>) {}
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct basic_istream_sentry {
    pub __ok: bool,
}

impl basic_istream_sentry {
    //    ~sentry() = default;

    #[inline]
    pub unsafe fn to_bool(&self) -> bool { self.__ok }

    pub unsafe fn new(__is: Ptr<istream>, __noskipws: bool) -> Self {
        let mut this = Self { __ok: false };
        if rt::virtual_base::<istream, ios>(__is, -3).good() {
            if !rt::virtual_base::<istream, ios>(__is, -3).tie().is_null() {
                rt::virtual_base::<istream, ios>(__is, -3).tie().flush();
            }
            if !__noskipws && (rt::virtual_base::<istream, ios_base>(__is, -3).flags() & ios_base::SKIPWS) != 0 {
                let ct: Ptr<ctype> = {
                    rt::temp!(t, locale);
                    use_facet_ctype({
                        getloc(t.p().raw(), rt::virtual_base::<istream, ios_base>(__is, -3).raw());
                        t.live()
                    })
                };
                let i: istreambuf_iterator = istreambuf_iterator::from_istream(__is);
                let eof: istreambuf_iterator = istreambuf_iterator::new();
                while !eq(i.p(), eof.p()) {
                    if !ct.is(ctype_base::SPACE, i.deref()) {
                        break;
                    }
                    i.inc();
                }
                if eq(i.p(), eof.p()) {
                    rt::virtual_base::<istream, ios>(__is, -3).setstate(ios_base::FAILBIT | ios_base::EOFBIT);
                }
            }
            this.__ok = rt::virtual_base::<istream, ios>(__is, -3).good();
        } else {
            rt::virtual_base::<istream, ios>(__is, -3).setstate(ios_base::FAILBIT);
        }
        this
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct iostream {
    pub vptr: Ptr<rt::Table>,
    pub __gc: isize,
    pub vptr_16: Ptr<rt::Table>,
    pub base: ios,
}

rt::derives!(iostream, base: ios);

impl iostream {
    #[inline]
    pub unsafe fn construct_base(&self, vtt: Ptr<Ptr<rt::Table>>, __sb: Ptr<streambuf>) {
        self.p().cast::<istream>().construct_base(vtt.add(1), __sb);

        self.p().cast::<u8>().add(offset_of!(Self, vptr_16)).cast::<ostream>().construct_base(vtt.add(3));
        self.m().vptr = *vtt;
        *rt::virtual_base::<Self, u8>(self.p(), -3).cast::<Ptr<rt::Table>>().m() = *vtt.add(5);
        self.m().vptr_16 = *vtt.add(6);
    }

    pub unsafe fn destroy_base(&self, vtt: Ptr<Ptr<rt::Table>>) {
        self.p().cast::<u8>().add(offset_of!(Self, vptr_16)).cast::<ostream>().destroy_base(vtt.add(3));
        self.p().cast::<istream>().destroy_base(vtt.add(1));
    }
}

pub unsafe fn getline_with_dlm(__is: Ptr<istream>, __str: Ptr<string>, __dlm: i8) -> Ptr<istream> {
    let mut state = ios_base::GOODBIT;
    let sen: basic_istream_sentry = basic_istream_sentry::new(__is, true);
    if !sen.to_bool() {
        return __is;
    }
    'tried: {
        'caught: {
            rt::tried!();
            __str.clear();
            let buffer: Ptr<streambuf> = rt::virtual_base::<istream, ios>(__is, -3).rdbuf();
            let mut next: i32 = buffer.sgetc();
            while !CharTraitsI8::eq_int_type(next, CharTraitsI8::eof()) {
                let mut first: Ptr<i8> = buffer.gptr();
                let mut last: Ptr<i8> = buffer.egptr();
                let mut _1buf: i8 = 0;
                if first == last {
                    _1buf = next as i8;
                    first = _1buf.p();
                    last = _1buf.p().add(1);
                }
                let bump_stream = GetlineClosure { __first: first.p(), __1buf: _1buf.p(), __buffer: buffer };
                let match_: Ptr<i8> = CharTraitsI8::find(first, rt::ptr_diff(last, first) as usize, __dlm);
                if !match_.is_null() {
                    last = match_;
                }
                let cap: usize = __str.max_size().wrapping_sub(__str.size());
                if cap > rt::ptr_diff(last, first) as usize {
                    rt::ok!(__str.append_with_last_str(first, last), break 'caught);
                    bump_stream.call(rt::ptr_diff(last, first));
                    if !match_.is_null() {
                        bump_stream.call(1); // Remove the matched character
                        break;
                    }
                } else {
                    rt::ok!(__str.append_with_n(first, cap), break 'caught);
                    bump_stream.call(cap as isize);
                    state |= ios_base::FAILBIT;
                    break;
                }
                next = buffer.sgetc();
            }
            if CharTraitsI8::eq_int_type(next, CharTraitsI8::eof()) {
                state |= ios_base::EOFBIT | if __str.empty() { ios_base::FAILBIT } else { ios_base::GOODBIT };
            }
            break 'tried;
        }
        if let Some(caught) = rt::caught_any() {
            state |= ios_base::BADBIT;
            rt::virtual_base::<istream, ios_base>(__is, -3).__setstate_nothrow(state);
            if (rt::virtual_base::<istream, ios>(__is, -3).exceptions() & ios_base::BADBIT) != 0 {
                rt::throw_again();
                return rt::nothing();
            }
        }
    }
    rt::virtual_base::<istream, ios>(__is, -3).setstate(state);
    __is
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GetlineClosure {
    pub __first: Ptr<Ptr<i8>>,
    pub __1buf: Ptr<i8>,
    pub __buffer: Ptr<streambuf>,
}

impl GetlineClosure {
    #[inline]
    pub unsafe fn call(&self, __diff: isize) {
        if *self.__first == self.__1buf {
            if __diff != 0 {
                self.__buffer.sbumpc();
            }
        } else {
            self.__buffer.__gbump_ptrdiff(__diff);
        }
    }
}

#[inline]
pub unsafe fn getline(__is: Ptr<istream>, __str: Ptr<string>) -> Ptr<istream> {
    getline_with_dlm(__is, __str, rt::virtual_base::<istream, ios>(__is, -3).widen(b'\n' as i8))
}
