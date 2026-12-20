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
use crate::lib::ios::{basic_ios, ios_base};
use crate::lib::iterator::{eq, istreambuf_iterator};
use crate::lib::locale_dir::{ctype, ctype_base, locale, use_facet_i8_ctype};
use crate::lib::ostream::basic_ostream;
use crate::lib::streambuf::basic_streambuf;
use crate::lib::string::{CharTraitsI8, basic_string};
use rt::offset_of;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct basic_istream {
    pub vptr: *const rt::Table,
    pub __gc: isize,
    pub base: basic_ios,
}

impl basic_istream {
    #[inline]
    pub unsafe fn construct_base(this: *mut Self, vtt: *const *const rt::Table, __sb: *mut basic_streambuf) {
        (*this).vptr = *vtt;
        *(rt::virtual_base::<Self, u8>(this, -3) as *mut *const rt::Table) = *vtt.add(1);
        (*this).__gc = 0;
        basic_ios::init(rt::virtual_base::<Self, basic_ios>(this, -3), __sb);
    }

    pub unsafe fn destroy_base(this: *mut Self, vtt: *const *const rt::Table) {}
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct basic_istream_sentry {
    pub __ok: bool,
}

impl basic_istream_sentry {
    //    ~sentry() = default;

    #[inline]
    pub unsafe fn to_bool(this: *const Self) -> bool { (*this).__ok }

    pub unsafe fn new(__is: *mut basic_istream, __noskipws: bool) -> Self {
        let mut this = Self { __ok: false };
        if basic_ios::good(rt::virtual_base_const::<basic_istream, basic_ios>(__is, -3)) {
            if !basic_ios::tie(rt::virtual_base_const::<basic_istream, basic_ios>(__is, -3)).is_null() {
                basic_ostream::flush(basic_ios::tie(rt::virtual_base_const::<basic_istream, basic_ios>(__is, -3)));
            }
            if !__noskipws
                && (ios_base::flags(rt::virtual_base_const::<basic_istream, ios_base>(__is, -3)) & ios_base::SKIPWS)
                    != 0
            {
                let ct: *const ctype = {
                    rt::temp!(t, locale);
                    use_facet_i8_ctype({
                        getloc(t.p(), rt::virtual_base_const::<basic_istream, ios_base>(__is, -3));
                        t.live()
                    })
                };
                let mut i: istreambuf_iterator = istreambuf_iterator::from_istream(__is);
                let eof: istreambuf_iterator = istreambuf_iterator::new();
                while !eq(&raw const i, &raw const eof) {
                    if !ctype::is(ct, ctype_base::SPACE, istreambuf_iterator::deref(&raw const i)) {
                        break;
                    }
                    istreambuf_iterator::inc(&raw mut i);
                }
                if eq(&raw const i, &raw const eof) {
                    basic_ios::setstate(
                        rt::virtual_base::<basic_istream, basic_ios>(__is, -3),
                        ios_base::FAILBIT | ios_base::EOFBIT,
                    );
                }
            }
            this.__ok = basic_ios::good(rt::virtual_base_const::<basic_istream, basic_ios>(__is, -3));
        } else {
            basic_ios::setstate(rt::virtual_base::<basic_istream, basic_ios>(__is, -3), ios_base::FAILBIT);
        }
        this
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct basic_iostream {
    pub vptr: *const rt::Table,
    pub __gc: isize,
    pub vptr_16: *const rt::Table,
    pub base: basic_ios,
}

impl basic_iostream {
    #[inline]
    pub unsafe fn construct_base(this: *mut Self, vtt: *const *const rt::Table, __sb: *mut basic_streambuf) {
        basic_istream::construct_base(this as *mut basic_istream, vtt.add(1), __sb);

        basic_ostream::construct_base(
            (this as *mut u8).add(offset_of!(Self, vptr_16)) as *mut basic_ostream,
            vtt.add(3),
        );
        (*this).vptr = *vtt;
        *(rt::virtual_base::<Self, u8>(this, -3) as *mut *const rt::Table) = *vtt.add(5);
        (*this).vptr_16 = *vtt.add(6);
    }

    pub unsafe fn destroy_base(this: *mut Self, vtt: *const *const rt::Table) {
        basic_ostream::destroy_base((this as *mut u8).add(offset_of!(Self, vptr_16)) as *mut basic_ostream, vtt.add(3));
        basic_istream::destroy_base(this as *mut basic_istream, vtt.add(1));
    }
}

pub unsafe fn getline_with_dlm(
    __is: *mut basic_istream,
    __str: *mut basic_string<i8>,
    __dlm: i8,
) -> *mut basic_istream {
    let mut state = ios_base::GOODBIT;
    let sen: basic_istream_sentry = basic_istream_sentry::new(__is, true);
    if !basic_istream_sentry::to_bool(&raw const sen) {
        return __is;
    }
    'tried: {
        'caught: {
            rt::tried!();
            <basic_string<i8>>::clear(__str);
            let buffer: *mut basic_streambuf =
                basic_ios::rdbuf(rt::virtual_base_const::<basic_istream, basic_ios>(__is, -3));
            let mut next: i32 = basic_streambuf::sgetc(buffer);
            while !CharTraitsI8::eq_int_type(next, CharTraitsI8::eof()) {
                let mut first = basic_streambuf::gptr(buffer) as *const i8;
                let mut last = basic_streambuf::egptr(buffer) as *const i8;
                let mut _1buf: i8 = 0;
                if first == last {
                    _1buf = next as i8;
                    first = &raw const _1buf;
                    last = (&raw mut _1buf).add(1);
                }
                let bump_stream = GetlineClosure { __first: &raw mut first, __1buf: &raw mut _1buf, __buffer: buffer };
                let match_: *const i8 = CharTraitsI8::find(first, rt::ptr_diff(last, first) as usize, __dlm);
                if !match_.is_null() {
                    last = match_;
                }
                let cap: usize = <basic_string<i8>>::max_size(__str).wrapping_sub(<basic_string<i8>>::size(__str));
                if cap > rt::ptr_diff(last, first) as usize {
                    rt::ok!(<basic_string<i8>>::append_with_last_str(__str, first, last), break 'caught);
                    GetlineClosure::call(&raw const bump_stream, rt::ptr_diff(last, first));
                    if !match_.is_null() {
                        GetlineClosure::call(&raw const bump_stream, 1); // Remove the matched character
                        break;
                    }
                } else {
                    rt::ok!(<basic_string<i8>>::append_with_n(__str, first, cap), break 'caught);
                    GetlineClosure::call(&raw const bump_stream, cap as isize);
                    state |= ios_base::FAILBIT;
                    break;
                }
                next = basic_streambuf::sgetc(buffer);
            }
            if CharTraitsI8::eq_int_type(next, CharTraitsI8::eof()) {
                state |= ios_base::EOFBIT
                    | if <basic_string<i8>>::empty(__str) { ios_base::FAILBIT } else { ios_base::GOODBIT };
            }
            break 'tried;
        }
        if let Some(caught) = rt::caught_any() {
            state |= ios_base::BADBIT;
            ios_base::__setstate_nothrow(rt::virtual_base::<basic_istream, ios_base>(__is, -3), state);
            if (basic_ios::exceptions(rt::virtual_base_const::<basic_istream, basic_ios>(__is, -3)) & ios_base::BADBIT)
                != 0
            {
                rt::throw_again();
                return rt::nothing();
            }
        }
    }
    basic_ios::setstate(rt::virtual_base::<basic_istream, basic_ios>(__is, -3), state);
    __is
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GetlineClosure {
    pub __first: *mut *const i8,
    pub __1buf: *mut i8,
    pub __buffer: *mut basic_streambuf,
}

impl GetlineClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, __diff: isize) {
        if *(*this).__first == (*this).__1buf as *const i8 {
            if __diff != 0 {
                basic_streambuf::sbumpc((*this).__buffer);
            }
        } else {
            basic_streambuf::__gbump_ptrdiff((*this).__buffer, __diff);
        }
    }
}

#[inline]
pub unsafe fn getline(__is: *mut basic_istream, __str: *mut basic_string<i8>) -> *mut basic_istream {
    getline_with_dlm(
        __is,
        __str,
        basic_ios::widen(rt::virtual_base_const::<basic_istream, basic_ios>(__is, -3), b'\n' as i8),
    )
}
