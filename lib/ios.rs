// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__ios/fpos.h, third_party/libc++/src/include/ios

use crate::imports::{basic_ios_vtable, clear, destroy_49, getloc, init_with_sb, ios_base_vtable};
use crate::lib::locale_dir::{ctype, locale, use_facet_i8_ctype};
use crate::lib::ostream::basic_ostream;
use crate::lib::streambuf::basic_streambuf;
use crate::lib::string::CharTraitsI8;
use crate::lib::utility::__private_constructor_tag;
use crate::lib::x86_64_linux_gnu::bits::types::mbstate_t::__mbstate_t;
use crate::opaque::locale_imp;
#[cfg(feature = "benchmarks")]
use crate::imports::destroy_50;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct fpos {
    pub __st: __mbstate_t,
    pub __off: i64,
}

impl fpos {
    #[inline]
    pub unsafe fn new(__off: i64) -> Self { Self { __st: rt::zeroed!(__mbstate_t), __off } }

    #[inline]
    pub unsafe fn to_i64(self) -> i64 { self.__off }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ios_base {
    pub vptr: *const rt::Table,
    pub __fmtflags: u32,
    pub __precision: isize,
    pub __width: isize,
    pub __rdstate: u32,
    pub __exceptions: u32,
    pub __rdbuf: *mut rt::c_void,
    pub __loc: locale,
    pub __fn: *mut Option<unsafe extern "C" fn(ios_base_event, *mut ios_base, i32)>,
    pub __index: *mut i32,
    pub __event_size: usize,
    pub __event_cap: usize,
    pub __iarray: *mut isize,
    pub __iarray_size: usize,
    pub __iarray_cap: usize,
    pub __parray: *mut *mut rt::c_void,
    pub __parray_size: usize,
    pub __parray_cap: usize,
}

pub type ios_base_seekdir = u32;
impl ios_base {
    pub const BEG: ios_base_seekdir = 0;
    pub const CUR: ios_base_seekdir = 1;
    pub const END: ios_base_seekdir = 2;
}

/// 27.5.2.6 callbacks;
pub type ios_base_event = u32;
impl ios_base {
    pub const ERASE_EVENT: ios_base_event = 0;
    pub const IMBUE_EVENT: ios_base_event = 1;
    pub const COPYFMT_EVENT: ios_base_event = 2;

    pub const BOOLALPHA: u32 = 1;

    pub const DEC: u32 = 2;

    pub const FIXED: u32 = 4;

    pub const HEX: u32 = 8;

    pub const INTERNAL: u32 = 0x0010;

    pub const LEFT: u32 = 0x0020;

    pub const OCT: u32 = 0x0040;

    pub const RIGHT: u32 = 0x0080;

    pub const SCIENTIFIC: u32 = 0x0100;

    pub const SHOWBASE: u32 = 0x0200;

    pub const SHOWPOINT: u32 = 0x0400;

    pub const SKIPWS: u32 = 0x1000;

    pub const UNITBUF: u32 = 0x2000;

    pub const UPPERCASE: u32 = 0x4000;

    pub const ADJUSTFIELD: u32 = Self::LEFT | Self::RIGHT | Self::INTERNAL;

    pub const BASEFIELD: u32 = Self::DEC | Self::OCT | Self::HEX;

    pub const FLOATFIELD: u32 = Self::SCIENTIFIC | Self::FIXED;

    pub const BADBIT: u32 = 1;

    pub const EOFBIT: u32 = 2;

    pub const FAILBIT: u32 = 4;

    pub const GOODBIT: u32 = 0;

    pub const APP: u32 = 1;

    pub const ATE: u32 = 2;

    pub const BINARY: u32 = 4;

    pub const IN: u32 = 8;

    pub const OUT: u32 = 0x10;

    pub const TRUNC: u32 = 0x20;

    #[inline]
    pub unsafe fn __setstate_nothrow(this: *mut Self, __state: u32) {
        if !(*this).__rdbuf.is_null() {
            (*this).__rdstate |= __state;
        } else {
            (*this).__rdstate |= __state | Self::BADBIT;
        }
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        (*this).vptr = (ios_base_vtable.p() as *const usize).add(2) as *const rt::Table;
        (*this).__loc = locale::new(rt::zeroed!(__private_constructor_tag), std::ptr::null_mut::<locale_imp>());
        // Purposefully does no initialization
        //
        // Except for the locale, this is a sentinel to avoid destroying
        // an uninitialized object. See
        // test/libcxx/input.output/iostreams.base/ios.base/ios.base.cons/dtor.uninitialized.pass.cpp
        // for the details.
    }

    #[inline]
    pub unsafe fn rdbuf(this: *const Self) -> *mut rt::c_void { (*this).__rdbuf }

    #[inline]
    pub unsafe fn rdbuf_with_sb(this: *mut Self, __sb: *mut rt::c_void) {
        (*this).__rdbuf = __sb;
        clear(this, Self::GOODBIT);
    }
}

impl rt::Destroy for ios_base {
    #[inline(always)]
    unsafe fn destroy(this: *mut ios_base) { destroy_49(this) }
}

pub static IOS_BASE_TYPE_INFO: rt::Const<rt::TypeInfo> = rt::Const::new(rt::TypeInfo::new(c"NSt4__Cr8ios_baseE"));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IosBaseInit {
    pub _empty: u8,
}

#[cfg(feature = "benchmarks")]
impl rt::Destroy for IosBaseInit {
    #[inline(always)]
    unsafe fn destroy(this: *mut IosBaseInit) { destroy_50(this) }
}

impl ios_base {
    // fmtflags

    /// 27.5.2.2 fmtflags state:
    #[inline]
    pub unsafe fn flags(this: *const Self) -> u32 { (*this).__fmtflags }

    #[inline]
    pub unsafe fn flags_with_fmtfl(this: *mut Self, __fmtfl: u32) -> u32 {
        let r = (*this).__fmtflags;
        (*this).__fmtflags = __fmtfl;
        r
    }

    #[inline]
    pub unsafe fn setf(this: *mut Self, __fmtfl: u32) -> u32 {
        let r = (*this).__fmtflags;
        (*this).__fmtflags |= __fmtfl;
        r
    }

    #[inline]
    pub unsafe fn unsetf(this: *mut Self, __mask: u32) { (*this).__fmtflags &= !__mask; }

    #[inline]
    pub unsafe fn setf_with_mask(this: *mut Self, __fmtfl: u32, __mask: u32) -> u32 {
        let r = (*this).__fmtflags;
        Self::unsetf(this, __mask);
        (*this).__fmtflags |= __fmtfl & __mask;
        r
    }

    // precision

    #[inline]
    pub unsafe fn precision(this: *const Self) -> isize { (*this).__precision }

    #[inline]
    pub unsafe fn precision_with_prec(this: *mut Self, __prec: isize) -> isize {
        let r = (*this).__precision;
        (*this).__precision = __prec;
        r
    }

    // width

    #[inline]
    pub unsafe fn width(this: *const Self) -> isize { (*this).__width }

    #[inline]
    pub unsafe fn width_with_wide(this: *mut Self, __wide: isize) -> isize {
        let r = (*this).__width;
        (*this).__width = __wide;
        r
    }

    // iostate

    #[inline]
    pub unsafe fn rdstate(this: *const Self) -> u32 { (*this).__rdstate }

    #[inline]
    pub unsafe fn setstate(this: *mut Self, __state: u32) { clear(this, (*this).__rdstate | __state); }

    #[inline]
    pub unsafe fn good(this: *const Self) -> bool { (*this).__rdstate == 0 }

    #[inline]
    pub unsafe fn eof(this: *const Self) -> bool { ((*this).__rdstate & Self::EOFBIT) != 0 }

    #[inline]
    pub unsafe fn fail(this: *const Self) -> bool { ((*this).__rdstate & (Self::FAILBIT | Self::BADBIT)) != 0 }

    #[inline]
    pub unsafe fn bad(this: *const Self) -> bool { ((*this).__rdstate & Self::BADBIT) != 0 }

    #[inline]
    pub unsafe fn exceptions(this: *const Self) -> u32 { (*this).__exceptions }

    #[inline]
    pub unsafe fn exceptions_with_iostate(this: *mut Self, __iostate: u32) {
        (*this).__exceptions = __iostate;
        clear(this, (*this).__rdstate);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FillHelper {
    pub __fill_val_bytes: [u8; 4],
    pub __set: bool,
}

impl FillHelper {
    #[inline(always)]
    pub unsafe fn __fill_val(&self) -> *mut i32 { &raw const self.__fill_val_bytes as *mut i32 }
}

impl FillHelper {
    #[inline]
    pub unsafe fn __init(this: *mut Self) {
        (*this).__set = false;
        (*this).__fill_val().write_unaligned(CharTraitsI8::eof());
    }

    #[inline]
    pub unsafe fn assign(this: *mut Self, __x: i32) -> *mut Self {
        (*this).__set = true;
        (*this).__fill_val().write_unaligned(__x);
        this
    }

    #[inline]
    pub unsafe fn __is_set(self) -> bool { self.__set }

    #[inline]
    pub unsafe fn __get(mut self) -> i32 { self.__fill_val().read_unaligned() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct basic_ios {
    pub base: ios_base,
    pub __tie: *mut basic_ostream,
    pub __fill: FillHelper,
}

impl basic_ios {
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
    pub unsafe fn exceptions(this: *const Self) -> u32 { ios_base::exceptions(this as *const ios_base) }

    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        ios_base::construct(this as *mut ios_base);
        (*this).base.vptr = (basic_ios_vtable.p() as *const usize).add(2) as *const rt::Table;
        // purposefully does no initialization
        // since the destructor does nothing this does not have ios_base issues.
    }

    pub unsafe fn destroy(this: *mut Self) { destroy_49(this as *mut ios_base); }

    #[inline]
    pub unsafe fn init(this: *mut Self, __sb: *mut basic_streambuf) {
        init_with_sb(this as *mut ios_base, __sb as *mut rt::c_void);
        (*this).__tie = std::ptr::null_mut::<basic_ostream>();
        FillHelper::__init(&raw mut (*this).__fill);
    }

    /// 27.5.4.2 Members:
    #[inline]
    pub unsafe fn tie(this: *const Self) -> *mut basic_ostream { (*this).__tie }

    #[inline]
    pub unsafe fn rdbuf(this: *const Self) -> *mut basic_streambuf {
        ios_base::rdbuf(this as *const ios_base) as *mut basic_streambuf
    }

    #[inline]
    pub unsafe fn widen(this: *const Self, __c: i8) -> i8 {
        rt::temp!(t, locale);
        ctype::widen(
            use_facet_i8_ctype({
                getloc(t.p(), this as *const ios_base);
                t.live()
            }),
            __c,
        )
    }

    #[inline]
    pub unsafe fn fill(this: *const Self) -> i8 {
        if !(*(this as *mut Self)).__fill.__is_set() {
            FillHelper::assign(&raw mut (*(this as *mut Self)).__fill, Self::widen(this, b' ' as i8) as i32);
        }
        (*(this as *mut Self)).__fill.__get() as i8
    }

    #[inline]
    pub unsafe fn fill_with_ch(this: *mut Self, __ch: i8) -> i8 {
        if !(*this).__fill.__is_set() {
            FillHelper::assign(&raw mut (*this).__fill, Self::widen(this, b' ' as i8) as i32);
        }
        let r = (*this).__fill.__get() as i8;
        FillHelper::assign(&raw mut (*this).__fill, __ch as i32);
        r
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BasicIosVtable {
    pub destroy: unsafe extern "C" fn(*mut basic_ios),
    pub delete: unsafe extern "C" fn(*mut basic_ios),
}

impl rt::Destroy for basic_ios {
    #[inline(always)]
    unsafe fn destroy(this: *mut basic_ios) { basic_ios::destroy(this) }
}

#[inline]
pub unsafe fn boolalpha(__str: *mut ios_base) -> *mut ios_base {
    ios_base::setf(__str, ios_base::BOOLALPHA);
    __str
}

#[inline]
pub unsafe fn showpoint(__str: *mut ios_base) -> *mut ios_base {
    ios_base::setf(__str, ios_base::SHOWPOINT);
    __str
}

#[inline]
pub unsafe fn uppercase(__str: *mut ios_base) -> *mut ios_base {
    ios_base::setf(__str, ios_base::UPPERCASE);
    __str
}

#[inline]
pub unsafe fn left(__str: *mut ios_base) -> *mut ios_base {
    ios_base::setf_with_mask(__str, ios_base::LEFT, ios_base::ADJUSTFIELD);
    __str
}

#[inline]
pub unsafe fn right(__str: *mut ios_base) -> *mut ios_base {
    ios_base::setf_with_mask(__str, ios_base::RIGHT, ios_base::ADJUSTFIELD);
    __str
}

#[inline]
pub unsafe fn dec(__str: *mut ios_base) -> *mut ios_base {
    ios_base::setf_with_mask(__str, ios_base::DEC, ios_base::BASEFIELD);
    __str
}

#[inline]
pub unsafe fn hex(__str: *mut ios_base) -> *mut ios_base {
    ios_base::setf_with_mask(__str, ios_base::HEX, ios_base::BASEFIELD);
    __str
}

#[inline]
pub unsafe fn fixed(__str: *mut ios_base) -> *mut ios_base {
    ios_base::setf_with_mask(__str, ios_base::FIXED, ios_base::FLOATFIELD);
    __str
}

#[inline]
pub unsafe fn scientific(__str: *mut ios_base) -> *mut ios_base {
    ios_base::setf_with_mask(__str, ios_base::SCIENTIFIC, ios_base::FLOATFIELD);
    __str
}

#[inline]
pub unsafe fn defaultfloat(__str: *mut ios_base) -> *mut ios_base {
    ios_base::unsetf(__str, ios_base::FLOATFIELD);
    __str
}
