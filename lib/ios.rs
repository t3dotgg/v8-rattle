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

use crate::imports::{basic_ios_vtable, clear, dispose_48, getloc, init_with_sb, ios_base_vtable};
use crate::lib::locale_dir::{locale, use_facet_ctype};
use crate::lib::ostream::ostream;
use crate::lib::streambuf::streambuf;
use crate::lib::string::CharTraitsI8;
use crate::lib::utility::__private_constructor_tag;
use crate::lib::x86_64_linux_gnu::bits::types::mbstate_t::__mbstate_t;
#[cfg(feature = "benchmarks")]
use crate::imports::dispose_49;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct streampos {
    pub __st: __mbstate_t,
    pub __off: i64,
}

impl streampos {
    #[inline]
    pub unsafe fn new(__off: i64) -> Self { Self { __st: rt::zeroed!(__mbstate_t), __off } }

    #[inline]
    pub unsafe fn to_i64(self) -> i64 { self.__off }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ios_base {
    pub vptr: Ptr<rt::Table>,
    pub __fmtflags: u32,
    pub __precision: isize,
    pub __width: isize,
    pub __rdstate: u32,
    pub __exceptions: u32,
    pub __rdbuf: Ptr<rt::c_void>,
    pub __loc: locale,
    pub __fn: Ptr<Option<unsafe extern "C" fn(ios_base_event, *mut ios_base, i32)>>,
    pub __index: Ptr<i32>,
    pub __event_size: usize,
    pub __event_cap: usize,
    pub __iarray: Ptr<isize>,
    pub __iarray_size: usize,
    pub __iarray_cap: usize,
    pub __parray: Ptr<Ptr<rt::c_void>>,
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
    pub unsafe fn __setstate_nothrow(&self, __state: u32) {
        if !self.__rdbuf.is_null() {
            self.m().__rdstate |= __state;
        } else {
            self.m().__rdstate |= __state | Self::BADBIT;
        }
    }

    #[inline]
    pub unsafe fn construct(&self) {
        self.m().vptr = ios_base_vtable.p().cast::<usize>().add(2).cast();
        self.m().__loc = locale::new(rt::zeroed!(__private_constructor_tag), Ptr::null());
        // Purposefully does no initialization
        //
        // Except for the locale, this is a sentinel to avoid destroying
        // an uninitialized object. See
        // test/libcxx/input.output/iostreams.base/ios.base/ios.base.cons/dtor.uninitialized.pass.cpp
        // for the details.
    }

    #[inline]
    pub unsafe fn rdbuf(&self) -> Ptr<rt::c_void> { self.__rdbuf }

    #[inline]
    pub unsafe fn rdbuf_with_sb(&self, __sb: Ptr<rt::c_void>) {
        self.m().__rdbuf = __sb;
        clear(self.p().raw(), Self::GOODBIT);
    }
}

impl rt::Destroy for ios_base {
    #[inline(always)]
    unsafe fn destroy(this: *mut ios_base) { dispose_48(this) }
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
    unsafe fn destroy(this: *mut IosBaseInit) { dispose_49(this) }
}

impl ios_base {
    // fmtflags

    /// 27.5.2.2 fmtflags state:
    #[inline]
    pub unsafe fn flags(&self) -> u32 { self.__fmtflags }

    #[inline]
    pub unsafe fn flags_with_fmtfl(&self, __fmtfl: u32) -> u32 {
        let r = self.__fmtflags;
        self.m().__fmtflags = __fmtfl;
        r
    }

    #[inline]
    pub unsafe fn setf(&self, __fmtfl: u32) -> u32 {
        let r = self.__fmtflags;
        self.m().__fmtflags |= __fmtfl;
        r
    }

    #[inline]
    pub unsafe fn unsetf(&self, __mask: u32) { self.m().__fmtflags &= !__mask; }

    #[inline]
    pub unsafe fn setf_with_mask(&self, __fmtfl: u32, __mask: u32) -> u32 {
        let r = self.__fmtflags;
        self.unsetf(__mask);
        self.m().__fmtflags |= __fmtfl & __mask;
        r
    }

    // precision

    #[inline]
    pub unsafe fn precision(&self) -> isize { self.__precision }

    #[inline]
    pub unsafe fn precision_with_prec(&self, __prec: isize) -> isize {
        let r = self.__precision;
        self.m().__precision = __prec;
        r
    }

    // width

    #[inline]
    pub unsafe fn width(&self) -> isize { self.__width }

    #[inline]
    pub unsafe fn width_with_wide(&self, __wide: isize) -> isize {
        let r = self.__width;
        self.m().__width = __wide;
        r
    }

    // iostate

    #[inline]
    pub unsafe fn rdstate(&self) -> u32 { self.__rdstate }

    #[inline]
    pub unsafe fn setstate(&self, __state: u32) { clear(self.p().raw(), self.__rdstate | __state); }

    #[inline]
    pub unsafe fn good(&self) -> bool { self.__rdstate == 0 }

    #[inline]
    pub unsafe fn eof(&self) -> bool { (self.__rdstate & Self::EOFBIT) != 0 }

    #[inline]
    pub unsafe fn fail(&self) -> bool { (self.__rdstate & (Self::FAILBIT | Self::BADBIT)) != 0 }

    #[inline]
    pub unsafe fn bad(&self) -> bool { (self.__rdstate & Self::BADBIT) != 0 }

    #[inline]
    pub unsafe fn exceptions(&self) -> u32 { self.__exceptions }

    #[inline]
    pub unsafe fn exceptions_with_iostate(&self, __iostate: u32) {
        self.m().__exceptions = __iostate;
        clear(self.p().raw(), self.__rdstate);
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
    pub unsafe fn __fill_val(&self) -> Ptr<i32> { Ptr::new(&raw const self.__fill_val_bytes as *mut i32) }
}

impl FillHelper {
    #[inline]
    pub unsafe fn __init(&self) {
        self.m().__set = false;
        self.__fill_val().write_unaligned(CharTraitsI8::eof());
    }

    #[inline]
    pub unsafe fn assign(&self, __x: i32) -> Ptr<Self> {
        self.m().__set = true;
        self.__fill_val().write_unaligned(__x);
        self.p()
    }

    #[inline]
    pub unsafe fn __is_set(self) -> bool { self.__set }

    #[inline]
    pub unsafe fn __get(self) -> i32 { self.__fill_val().read_unaligned() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ios {
    pub base: ios_base,
    pub __tie: Ptr<ostream>,
    pub __fill: FillHelper,
}

rt::derives!(ios, base: ios_base);

impl ios {
    #[inline]
    pub unsafe fn to_bool(&self) -> bool { !self.fail() }

    #[inline]
    pub unsafe fn clear(&self, __state: u32) { clear(self.p().raw() as *mut ios_base, __state); }

    #[inline]
    pub unsafe fn setstate(&self, __state: u32) { ios_base::setstate(self, __state); }

    #[inline]
    pub unsafe fn good(&self) -> bool { ios_base::good(self) }

    #[inline]
    pub unsafe fn fail(&self) -> bool { ios_base::fail(self) }

    #[inline]
    pub unsafe fn exceptions(&self) -> u32 { ios_base::exceptions(self) }

    #[inline]
    pub unsafe fn construct(&self) {
        ios_base::construct(self);
        self.m().vptr = basic_ios_vtable.p().cast::<usize>().add(2).cast();
        // purposefully does no initialization
        // since the destructor does nothing this does not have ios_base issues.
    }

    pub unsafe fn destroy(&self) { dispose_48(self.p().raw() as *mut ios_base); }

    #[inline]
    pub unsafe fn init(&self, __sb: Ptr<streambuf>) {
        init_with_sb(self.p().raw() as *mut ios_base, __sb.raw() as *mut rt::c_void);
        self.m().__tie = Ptr::null();
        self.__fill.__init();
    }

    /// 27.5.4.2 Members:
    #[inline]
    pub unsafe fn tie(&self) -> Ptr<ostream> { self.__tie }

    #[inline]
    pub unsafe fn rdbuf(&self) -> Ptr<streambuf> { ios_base::rdbuf(self).cast() }

    #[inline]
    pub unsafe fn widen(&self, __c: i8) -> i8 {
        rt::temp!(t, locale);
        use_facet_ctype({
            getloc(t.p().raw(), self.p().raw() as *const ios_base);
            t.live()
        })
        .widen(__c)
    }

    #[inline]
    pub unsafe fn fill(&self) -> i8 {
        if !self.__fill.__is_set() {
            self.__fill.assign(self.widen(b' ' as i8) as i32);
        }
        self.__fill.__get() as i8
    }

    #[inline]
    pub unsafe fn fill_with_ch(&self, __ch: i8) -> i8 {
        if !self.__fill.__is_set() {
            self.__fill.assign(self.widen(b' ' as i8) as i32);
        }
        let r = self.__fill.__get() as i8;
        self.__fill.assign(__ch as i32);
        r
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IosVtable {
    pub destroy: unsafe extern "C" fn(*mut ios),
    pub delete: unsafe extern "C" fn(*mut ios),
}

impl rt::Destroy for ios {
    #[inline(always)]
    unsafe fn destroy(this: *mut ios) { ios::destroy(&*this) }
}

#[inline]
pub unsafe fn boolalpha(__str: Ptr<ios_base>) -> Ptr<ios_base> {
    __str.setf(ios_base::BOOLALPHA);
    __str
}

pub unsafe fn boolalpha_plain(p0: *mut ios_base) -> *mut ios_base { boolalpha(Ptr::new(p0)).raw() }

#[inline]
pub unsafe fn showpoint(__str: Ptr<ios_base>) -> Ptr<ios_base> {
    __str.setf(ios_base::SHOWPOINT);
    __str
}

pub unsafe fn showpoint_plain(p0: *mut ios_base) -> *mut ios_base { showpoint(Ptr::new(p0)).raw() }

#[inline]
pub unsafe fn uppercase(__str: Ptr<ios_base>) -> Ptr<ios_base> {
    __str.setf(ios_base::UPPERCASE);
    __str
}

pub unsafe fn uppercase_plain(p0: *mut ios_base) -> *mut ios_base { uppercase(Ptr::new(p0)).raw() }

#[inline]
pub unsafe fn left(__str: Ptr<ios_base>) -> Ptr<ios_base> {
    __str.setf_with_mask(ios_base::LEFT, ios_base::ADJUSTFIELD);
    __str
}

pub unsafe fn left_plain(p0: *mut ios_base) -> *mut ios_base { left(Ptr::new(p0)).raw() }

#[inline]
pub unsafe fn right(__str: Ptr<ios_base>) -> Ptr<ios_base> {
    __str.setf_with_mask(ios_base::RIGHT, ios_base::ADJUSTFIELD);
    __str
}

pub unsafe fn right_plain(p0: *mut ios_base) -> *mut ios_base { right(Ptr::new(p0)).raw() }

#[inline]
pub unsafe fn dec(__str: Ptr<ios_base>) -> Ptr<ios_base> {
    __str.setf_with_mask(ios_base::DEC, ios_base::BASEFIELD);
    __str
}

pub unsafe fn dec_plain(p0: *mut ios_base) -> *mut ios_base { dec(Ptr::new(p0)).raw() }

#[inline]
pub unsafe fn hex(__str: Ptr<ios_base>) -> Ptr<ios_base> {
    __str.setf_with_mask(ios_base::HEX, ios_base::BASEFIELD);
    __str
}

pub unsafe fn hex_plain(p0: *mut ios_base) -> *mut ios_base { hex(Ptr::new(p0)).raw() }

#[inline]
pub unsafe fn fixed(__str: Ptr<ios_base>) -> Ptr<ios_base> {
    __str.setf_with_mask(ios_base::FIXED, ios_base::FLOATFIELD);
    __str
}

pub unsafe fn fixed_plain(p0: *mut ios_base) -> *mut ios_base { fixed(Ptr::new(p0)).raw() }

#[inline]
pub unsafe fn scientific(__str: Ptr<ios_base>) -> Ptr<ios_base> {
    __str.setf_with_mask(ios_base::SCIENTIFIC, ios_base::FLOATFIELD);
    __str
}

pub unsafe fn scientific_plain(p0: *mut ios_base) -> *mut ios_base { scientific(Ptr::new(p0)).raw() }

#[inline]
pub unsafe fn defaultfloat(__str: Ptr<ios_base>) -> Ptr<ios_base> {
    __str.unsetf(ios_base::FLOATFIELD);
    __str
}

pub unsafe fn defaultfloat_plain(p0: *mut ios_base) -> *mut ios_base { defaultfloat(Ptr::new(p0)).raw() }
