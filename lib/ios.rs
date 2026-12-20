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

use crate::copies::lib::__ostream::basic_ostream::ostream;
use crate::imports::{__Cr_dtor_b271e, clear, getloc, init, ios_VTABLE, ios_base_VTABLE};
use crate::lib::__locale_dir::ctype::ctype_i8;
use crate::lib::__locale_dir::locale::{locale, use_facet_ctype_i8};
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::__utility::private_constructor_tag::__private_constructor_tag;
use crate::lib::streambuf::streambuf;
use crate::opaque::locale___imp;
#[cfg(feature = "benchmarks")]
use crate::imports::__Cr_dtor_32fa3;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ios_base {
    pub vptr: *const rt::Table,
    pub __fmtflags_: u32,
    pub __precision_: isize,
    pub __width_: isize,
    pub __rdstate_: u32,
    pub __exceptions_: u32,
    pub __rdbuf_: *mut rt::c_void,
    pub __loc_: locale,
    pub __fn_: *mut Option<unsafe extern "C" fn(ios_base_event, *mut ios_base, i32)>,
    pub __index_: *mut i32,
    pub __event_size_: usize,
    pub __event_cap_: usize,
    pub __iarray_: *mut isize,
    pub __iarray_size_: usize,
    pub __iarray_cap_: usize,
    pub __parray_: *mut *mut rt::c_void,
    pub __parray_size_: usize,
    pub __parray_cap_: usize,
}

impl rt::Destroy for ios_base {
    #[inline(always)]
    unsafe fn destroy(this: *mut ios_base) { __Cr_dtor_b271e(this) }
}

pub static ios_base_TYPE_INFO: rt::Const<rt::TypeInfo> = rt::Const::new(rt::TypeInfo::new(c"NSt4__Cr8ios_baseE"));

impl ios_base {
    pub const boolalpha: u32 = 1;

    pub const dec: u32 = 2;

    pub const fixed: u32 = 4;

    pub const hex: u32 = 8;

    pub const internal: u32 = 0x0010;

    pub const left: u32 = 0x0020;

    pub const oct: u32 = 0x0040;

    pub const right: u32 = 0x0080;

    pub const scientific: u32 = 0x0100;

    pub const showbase: u32 = 0x0200;

    pub const showpoint: u32 = 0x0400;

    pub const skipws: u32 = 0x1000;

    pub const unitbuf: u32 = 0x2000;

    pub const uppercase: u32 = 0x4000;

    pub const adjustfield: u32 = Self::left | Self::right | Self::internal;

    pub const basefield: u32 = Self::dec | Self::oct | Self::hex;

    pub const floatfield: u32 = Self::scientific | Self::fixed;

    pub const badbit: u32 = 1;

    pub const eofbit: u32 = 2;

    pub const failbit: u32 = 4;

    pub const goodbit: u32 = 0;

    pub const app: u32 = 1;

    pub const ate: u32 = 2;

    pub const binary: u32 = 4;

    pub const in_: u32 = 8;

    pub const out: u32 = 0x10;

    pub const trunc: u32 = 0x20;
}

pub type ios_base_seekdir = u32;
impl ios_base {
    pub const beg: ios_base_seekdir = 0;
    pub const cur: ios_base_seekdir = 1;
    pub const end: ios_base_seekdir = 2;
}

/// 27.5.2.6 callbacks;
pub type ios_base_event = u32;
impl ios_base {
    pub const erase_event: ios_base_event = 0;
    pub const imbue_event: ios_base_event = 1;
    pub const copyfmt_event: ios_base_event = 2;

    #[inline]
    pub unsafe fn __setstate_nothrow(this: *mut Self, __state: u32) {
        if !(*this).__rdbuf_.is_null() {
            (*this).__rdstate_ |= __state;
        } else {
            (*this).__rdstate_ |= __state | Self::badbit;
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        (*this).vptr = (ios_base_VTABLE.p() as *const usize).add(2) as *const rt::Table;
        (*this).__loc_ = locale::new(rt::zeroed!(__private_constructor_tag), std::ptr::null_mut::<locale___imp>());
        // Purposefully does no initialization
        //
        // Except for the locale, this is a sentinel to avoid destroying
        // an uninitialized object. See
        // test/libcxx/input.output/iostreams.base/ios.base/ios.base.cons/dtor.uninitialized.pass.cpp
        // for the details.
    }

    #[inline]
    pub unsafe fn rdbuf(this: *const Self) -> *mut rt::c_void { (*this).__rdbuf_ }

    #[inline]
    pub unsafe fn rdbuf_void_ptr(this: *mut Self, __sb: *mut rt::c_void) {
        (*this).__rdbuf_ = __sb;
        clear(this, Self::goodbit);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ios_base_Init {
    pub _empty: u8,
}

#[cfg(feature = "benchmarks")]
impl rt::Destroy for ios_base_Init {
    #[inline(always)]
    unsafe fn destroy(this: *mut ios_base_Init) { __Cr_dtor_32fa3(this) }
}

impl ios_base {
    // fmtflags

    /// 27.5.2.2 fmtflags state:
    #[inline]
    pub unsafe fn flags_const(this: *const Self) -> u32 { (*this).__fmtflags_ }

    #[inline]
    pub unsafe fn flags(this: *mut Self, __fmtfl: u32) -> u32 {
        let r = (*this).__fmtflags_;
        (*this).__fmtflags_ = __fmtfl;
        r
    }

    #[inline]
    pub unsafe fn setf(this: *mut Self, __fmtfl: u32) -> u32 {
        let r = (*this).__fmtflags_;
        (*this).__fmtflags_ |= __fmtfl;
        r
    }

    #[inline]
    pub unsafe fn unsetf(this: *mut Self, __mask: u32) { (*this).__fmtflags_ &= !__mask; }

    #[inline]
    pub unsafe fn setf_u32(this: *mut Self, __fmtfl: u32, __mask: u32) -> u32 {
        let r = (*this).__fmtflags_;
        Self::unsetf(this, __mask);
        (*this).__fmtflags_ |= __fmtfl & __mask;
        r
    }

    // precision

    #[inline]
    pub unsafe fn precision(this: *const Self) -> isize { (*this).__precision_ }

    #[inline]
    pub unsafe fn precision_isize(this: *mut Self, __prec: isize) -> isize {
        let r = (*this).__precision_;
        (*this).__precision_ = __prec;
        r
    }

    // width

    #[inline]
    pub unsafe fn width(this: *const Self) -> isize { (*this).__width_ }

    #[inline]
    pub unsafe fn width_isize(this: *mut Self, __wide: isize) -> isize {
        let r = (*this).__width_;
        (*this).__width_ = __wide;
        r
    }

    // iostate

    #[inline]
    pub unsafe fn rdstate(this: *const Self) -> u32 { (*this).__rdstate_ }

    #[inline]
    pub unsafe fn setstate(this: *mut Self, __state: u32) { clear(this, (*this).__rdstate_ | __state); }

    #[inline]
    pub unsafe fn good(this: *const Self) -> bool { (*this).__rdstate_ == 0 }

    #[inline]
    pub unsafe fn eof(this: *const Self) -> bool { ((*this).__rdstate_ & Self::eofbit) != 0 }

    #[inline]
    pub unsafe fn fail(this: *const Self) -> bool { ((*this).__rdstate_ & (Self::failbit | Self::badbit)) != 0 }

    #[inline]
    pub unsafe fn bad(this: *const Self) -> bool { ((*this).__rdstate_ & Self::badbit) != 0 }

    #[inline]
    pub unsafe fn exceptions_const(this: *const Self) -> u32 { (*this).__exceptions_ }

    #[inline]
    pub unsafe fn exceptions(this: *mut Self, __iostate: u32) {
        (*this).__exceptions_ = __iostate;
        clear(this, (*this).__rdstate_);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct _FillHelper_char_traits_i8 {
    pub __fill_val__bytes: [u8; 4],
    pub __set_: bool,
}

impl _FillHelper_char_traits_i8 {
    #[inline(always)]
    pub unsafe fn __fill_val_(&self) -> *mut i32 { &raw const self.__fill_val__bytes as *mut i32 }
}

impl _FillHelper_char_traits_i8 {
    #[inline]
    pub unsafe fn __init(this: *mut Self) {
        (*this).__set_ = false;
        (*this).__fill_val_().write_unaligned(char_traits_i8::__Cr_eof_28de6());
    }

    #[inline]
    pub unsafe fn op_assign(this: *mut Self, __x: i32) -> *mut Self {
        (*this).__set_ = true;
        (*this).__fill_val_().write_unaligned(__x);
        this
    }

    #[inline]
    pub unsafe fn __is_set(self) -> bool { self.__set_ }

    #[inline]
    pub unsafe fn __get(mut self) -> i32 { self.__fill_val_().read_unaligned() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ios {
    pub base: ios_base,
    pub __tie_: *mut ostream,
    pub __fill_: _FillHelper_char_traits_i8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ios_vtable {
    pub destroy: unsafe extern "C" fn(*mut ios),
    pub delete: unsafe extern "C" fn(*mut ios),
}

impl rt::Destroy for ios {
    #[inline(always)]
    unsafe fn destroy(this: *mut ios) { ios::dtor(this) }
}

impl ios {
    #[inline]
    pub unsafe fn to_bool(this: *const Self) -> bool { !Self::fail(this) }

    #[inline]
    pub unsafe fn clear(this: *mut Self, __state: u32) { clear(this as *mut ios_base, __state); }

    #[inline]
    pub unsafe fn setstate(this: *mut Self, __state: u32) { ios_base::setstate(this as *mut ios_base, __state); }

    #[inline]
    pub unsafe fn good(this: *const Self) -> bool { ios_base::good(this as *const ios_base) }

    #[inline]
    pub unsafe fn fail(this: *const Self) -> bool { ios_base::fail(this as *const ios_base) }

    #[inline]
    pub unsafe fn exceptions_const(this: *const Self) -> u32 { ios_base::exceptions_const(this as *const ios_base) }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        ios_base::ctor(this as *mut ios_base);
        (*this).base.vptr = (ios_VTABLE.p() as *const usize).add(2) as *const rt::Table;
        // purposefully does no initialization
        // since the destructor does nothing this does not have ios_base issues.
    }

    pub unsafe fn dtor(this: *mut Self) { __Cr_dtor_b271e(this as *mut ios_base); }

    #[inline]
    pub unsafe fn init(this: *mut Self, __sb: *mut streambuf) {
        init(this as *mut ios_base, __sb as *mut rt::c_void);
        (*this).__tie_ = std::ptr::null_mut::<ostream>();
        _FillHelper_char_traits_i8::__init(&raw mut (*this).__fill_);
    }

    /// 27.5.4.2 Members:
    #[inline]
    pub unsafe fn tie(this: *const Self) -> *mut ostream { (*this).__tie_ }

    #[inline]
    pub unsafe fn rdbuf(this: *const Self) -> *mut streambuf {
        ios_base::rdbuf(this as *const ios_base) as *mut streambuf
    }

    #[inline]
    pub unsafe fn widen(this: *const Self, __c: i8) -> i8 {
        rt::temp!(t_1, locale);
        ctype_i8::widen(
            use_facet_ctype_i8({
                getloc(t_1.p(), this as *const ios_base);
                t_1.live()
            }),
            __c,
        )
    }

    #[inline]
    pub unsafe fn fill_const(this: *const Self) -> i8 {
        if !(*(this as *mut Self)).__fill_.__is_set() {
            _FillHelper_char_traits_i8::op_assign(
                &raw mut (*(this as *mut Self)).__fill_,
                Self::widen(this, b' ' as i8) as i32,
            );
        }
        (*(this as *mut Self)).__fill_.__get() as i8
    }

    #[inline]
    pub unsafe fn fill(this: *mut Self, __ch: i8) -> i8 {
        if !(*this).__fill_.__is_set() {
            _FillHelper_char_traits_i8::op_assign(&raw mut (*this).__fill_, Self::widen(this, b' ' as i8) as i32);
        }
        let r = (*this).__fill_.__get() as i8;
        _FillHelper_char_traits_i8::op_assign(&raw mut (*this).__fill_, __ch as i32);
        r
    }
}

#[inline]
pub unsafe fn boolalpha(__str: *mut ios_base) -> *mut ios_base {
    ios_base::setf(__str, ios_base::boolalpha);
    __str
}

#[inline]
pub unsafe fn showpoint(__str: *mut ios_base) -> *mut ios_base {
    ios_base::setf(__str, ios_base::showpoint);
    __str
}

#[inline]
pub unsafe fn uppercase(__str: *mut ios_base) -> *mut ios_base {
    ios_base::setf(__str, ios_base::uppercase);
    __str
}

#[inline]
pub unsafe fn left(__str: *mut ios_base) -> *mut ios_base {
    ios_base::setf_u32(__str, ios_base::left, ios_base::adjustfield);
    __str
}

#[inline]
pub unsafe fn right(__str: *mut ios_base) -> *mut ios_base {
    ios_base::setf_u32(__str, ios_base::right, ios_base::adjustfield);
    __str
}

#[inline]
pub unsafe fn dec(__str: *mut ios_base) -> *mut ios_base {
    ios_base::setf_u32(__str, ios_base::dec, ios_base::basefield);
    __str
}

#[inline]
pub unsafe fn hex(__str: *mut ios_base) -> *mut ios_base {
    ios_base::setf_u32(__str, ios_base::hex, ios_base::basefield);
    __str
}

#[inline]
pub unsafe fn fixed(__str: *mut ios_base) -> *mut ios_base {
    ios_base::setf_u32(__str, ios_base::fixed, ios_base::floatfield);
    __str
}

#[inline]
pub unsafe fn scientific(__str: *mut ios_base) -> *mut ios_base {
    ios_base::setf_u32(__str, ios_base::scientific, ios_base::floatfield);
    __str
}

#[inline]
pub unsafe fn defaultfloat(__str: *mut ios_base) -> *mut ios_base {
    ios_base::unsetf(__str, ios_base::floatfield);
    __str
}
