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

use crate::copies::lib::__ostream::basic_ostream::ostream;
use crate::imports::getloc;
use crate::lib::__iterator::istreambuf_iterator::{istreambuf_iterator_i8, op_eq_i8_char_traits_i8};
use crate::lib::__locale_dir::ctype::ctype_i8;
use crate::lib::__locale_dir::ctype_base::ctype_base;
use crate::lib::__locale_dir::locale::{locale, use_facet_ctype_i8};
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::ios::{ios, ios_base};
use crate::lib::streambuf::streambuf;
use crate::lib::string::basic_string;
use rt::offset_of;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct istream {
    pub vptr: *const rt::Table,
    pub __gc_: isize,
    pub base: ios,
}

impl istream {
    #[inline]
    pub unsafe fn ctor_base(this: *mut Self, vtt: *const *const rt::Table, __sb: *mut streambuf) {
        (*this).vptr = *vtt;
        *(rt::virtual_base::<Self, u8>(this, -3) as *mut *const rt::Table) = *vtt.add(1);
        (*this).__gc_ = 0;
        ios::init(rt::virtual_base::<Self, ios>(this, -3), __sb);
    }

    pub unsafe fn dtor_base(this: *mut Self, vtt: *const *const rt::Table) {}
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct istream_sentry {
    pub __ok_: bool,
}

impl istream_sentry {
    //    ~sentry() = default;

    #[inline]
    pub unsafe fn to_bool(this: *const Self) -> bool { (*this).__ok_ }

    pub unsafe fn new(__is: *mut istream, __noskipws: bool) -> Self {
        let mut this = Self { __ok_: false };
        if ios::good(rt::virtual_base_const::<istream, ios>(__is, -3)) {
            if !ios::tie(rt::virtual_base_const::<istream, ios>(__is, -3)).is_null() {
                ostream::flush(ios::tie(rt::virtual_base_const::<istream, ios>(__is, -3)));
            }
            if !__noskipws
                && (ios_base::flags_const(rt::virtual_base_const::<istream, ios_base>(__is, -3)) & ios_base::skipws)
                    != 0
            {
                let ct: *const ctype_i8 = {
                    rt::temp!(t_1, locale);
                    use_facet_ctype_i8({
                        getloc(t_1.p(), rt::virtual_base_const::<istream, ios_base>(__is, -3));
                        t_1.live()
                    })
                };
                let mut i: istreambuf_iterator_i8 = istreambuf_iterator_i8::new_istream_ref(__is);
                let eof: istreambuf_iterator_i8 = istreambuf_iterator_i8::new();
                while !op_eq_i8_char_traits_i8(&raw const i, &raw const eof) {
                    if !ctype_i8::is(ct, ctype_base::space, istreambuf_iterator_i8::op_deref(&raw const i)) {
                        break;
                    }
                    istreambuf_iterator_i8::op_inc(&raw mut i);
                }
                if op_eq_i8_char_traits_i8(&raw const i, &raw const eof) {
                    ios::setstate(rt::virtual_base::<istream, ios>(__is, -3), ios_base::failbit | ios_base::eofbit);
                }
            }
            this.__ok_ = ios::good(rt::virtual_base_const::<istream, ios>(__is, -3));
        } else {
            ios::setstate(rt::virtual_base::<istream, ios>(__is, -3), ios_base::failbit);
        }
        this
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct iostream {
    pub vptr: *const rt::Table,
    pub __gc_: isize,
    pub vptr_16: *const rt::Table,
    pub base: ios,
}

impl iostream {
    #[inline]
    pub unsafe fn ctor_base(this: *mut Self, vtt: *const *const rt::Table, __sb: *mut streambuf) {
        istream::ctor_base(this as *mut istream, vtt.add(1), __sb);

        ostream::ctor_base((this as *mut u8).add(offset_of!(Self, vptr_16)) as *mut ostream, vtt.add(3));
        (*this).vptr = *vtt;
        *(rt::virtual_base::<Self, u8>(this, -3) as *mut *const rt::Table) = *vtt.add(5);
        (*this).vptr_16 = *vtt.add(6);
    }

    pub unsafe fn dtor_base(this: *mut Self, vtt: *const *const rt::Table) {
        ostream::dtor_base((this as *mut u8).add(offset_of!(Self, vptr_16)) as *mut ostream, vtt.add(3));
        istream::dtor_base(this as *mut istream, vtt.add(1));
    }
}

pub unsafe fn getline_i8_char_traits_i8_allocator_i8_i8(
    __is: *mut istream,
    __str: *mut basic_string<i8>,
    __dlm: i8,
) -> *mut istream {
    let mut state = ios_base::goodbit;
    let sen: istream_sentry = istream_sentry::new(__is, true);
    if !istream_sentry::to_bool(&raw const sen) {
        return __is;
    }
    'tried: {
        'caught: {
            rt::tried!();
            <basic_string<i8>>::clear(__str);
            let buffer: *mut streambuf = ios::rdbuf(rt::virtual_base_const::<istream, ios>(__is, -3));
            let mut next: i32 = streambuf::sgetc(buffer);
            while !char_traits_i8::__Cr_eq_int_type_i32_i32_c2e18(next, char_traits_i8::__Cr_eof_28de6()) {
                let mut first = streambuf::gptr(buffer) as *const i8;
                let mut last = streambuf::egptr(buffer) as *const i8;
                let mut _1buf: i8 = 0;
                if first == last {
                    _1buf = next as i8;
                    first = &raw const _1buf;
                    last = (&raw mut _1buf).add(1);
                }
                let bump_stream = getline_i8_char_traits_i8_allocator_i8_Lambda {
                    __first: &raw mut first,
                    __1buf: &raw mut _1buf,
                    __buffer: buffer,
                };
                let match_: *const i8 = char_traits_i8::__Cr_find_i8_ptr_usize_i8_ref_2a19d(
                    first,
                    rt::ptr_diff(last, first) as usize,
                    __dlm,
                );
                if !match_.is_null() {
                    last = match_;
                }
                let cap: usize = <basic_string<i8>>::__Cr_max_size_const_cb217(__str)
                    .wrapping_sub(<basic_string<i8>>::__Cr_size_const_a6eef(__str));
                if cap > rt::ptr_diff(last, first) as usize {
                    rt::ok!(<basic_string<i8>>::append_const_i8_ptr_0(__str, first, last), break 'caught);
                    getline_i8_char_traits_i8_allocator_i8_Lambda::call(
                        &raw const bump_stream,
                        rt::ptr_diff(last, first),
                    );
                    if !match_.is_null() {
                        getline_i8_char_traits_i8_allocator_i8_Lambda::call(&raw const bump_stream, 1); // Remove the matched character
                        break;
                    }
                } else {
                    rt::ok!(<basic_string<i8>>::append_i8_ptr_usize(__str, first, cap), break 'caught);
                    getline_i8_char_traits_i8_allocator_i8_Lambda::call(&raw const bump_stream, cap as isize);
                    state |= ios_base::failbit;
                    break;
                }
                next = streambuf::sgetc(buffer);
            }
            if char_traits_i8::__Cr_eq_int_type_i32_i32_c2e18(next, char_traits_i8::__Cr_eof_28de6()) {
                state |= ios_base::eofbit
                    | if <basic_string<i8>>::__Cr_empty_const_672c8(__str) {
                        ios_base::failbit
                    } else {
                        ios_base::goodbit
                    };
            }
            break 'tried;
        }
        if let Some(caught) = rt::caught_any() {
            state |= ios_base::badbit;
            ios_base::__setstate_nothrow(rt::virtual_base::<istream, ios_base>(__is, -3), state);
            if (ios::exceptions_const(rt::virtual_base_const::<istream, ios>(__is, -3)) & ios_base::badbit) != 0 {
                rt::throw_again();
                return rt::nothing();
            }
        }
    }
    ios::setstate(rt::virtual_base::<istream, ios>(__is, -3), state);
    __is
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct getline_i8_char_traits_i8_allocator_i8_Lambda {
    pub __first: *mut *const i8,
    pub __1buf: *mut i8,
    pub __buffer: *mut streambuf,
}

impl getline_i8_char_traits_i8_allocator_i8_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, __diff: isize) {
        if *(*this).__first == (*this).__1buf as *const i8 {
            if __diff != 0 {
                streambuf::sbumpc((*this).__buffer);
            }
        } else {
            streambuf::__gbump_ptrdiff((*this).__buffer, __diff);
        }
    }
}

#[inline]
pub unsafe fn getline_i8_char_traits_i8_allocator_i8(__is: *mut istream, __str: *mut basic_string<i8>) -> *mut istream {
    getline_i8_char_traits_i8_allocator_i8_i8(
        __is,
        __str,
        ios::widen(rt::virtual_base_const::<istream, ios>(__is, -3), b'\n' as i8),
    )
}
