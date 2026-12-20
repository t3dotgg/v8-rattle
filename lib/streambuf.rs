// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/streambuf

use crate::imports::{__libcpp_verbose_abort, basic_streambuf_vtable, construct_12, construct_copy_locale, destroy_40};
use crate::lib::ios::{fpos, ios_base_seekdir};
use crate::lib::locale_dir::locale;
use crate::lib::memory::__is_valid_range;
use crate::lib::string::CharTraitsI8;
use crate::lib::utility::{__make_scope_guard, __scope_guard};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct basic_streambuf {
    pub vptr: *const rt::Table,
    pub __loc: locale,
    pub __get_area: GetArea,
    pub __put_area: PutArea,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GetArea {
    pub __begin: *mut i8,
    pub __current: *mut i8,
    pub __end: *mut i8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PutArea {
    pub __begin: *mut i8,
    pub __current: *mut i8,
    pub __end: *mut i8,
}

impl basic_streambuf {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).vptr = (basic_streambuf_vtable.p() as *const usize).add(2) as *const rt::Table;
        destroy_40(&raw mut (*this).__loc);
    }

    #[inline]
    pub unsafe fn getloc(ret: *mut locale, this: *const Self) { construct_copy_locale(ret, &raw const (*this).__loc); }

    #[inline]
    pub unsafe fn pubseekoff(this: *mut Self, __off: i64, __way: ios_base_seekdir, __which: u32) -> fpos {
        ((**(this as *const *const BasicStreambufVtable)).seekoff)(this, __off, __way, __which)
    }

    #[inline]
    pub unsafe fn pubsync(this: *mut Self) -> i32 { ((**(this as *const *const BasicStreambufVtable)).sync)(this) }

    #[inline]
    pub unsafe fn sbumpc(this: *mut Self) -> i32 {
        let mut guard = rt::room!(__scope_guard<SbumpcClosure>);
        __make_scope_guard::<SbumpcClosure>(&raw mut guard, SbumpcClosure { this_: this });
        if Self::gptr(this) == Self::egptr(this) {
            return ((**(this as *const *const BasicStreambufVtable)).uflow)(this);
        }
        let c: i32 = CharTraitsI8::to_int_type(*Self::gptr(this));
        Self::gbump(this, 1);
        c
    }

    #[inline]
    pub unsafe fn sgetc(this: *mut Self) -> i32 {
        let mut guard = rt::room!(__scope_guard<SgetcClosure>);
        __make_scope_guard::<SgetcClosure>(&raw mut guard, SgetcClosure { this_: this });
        if Self::gptr(this) == Self::egptr(this) {
            return ((**(this as *const *const BasicStreambufVtable)).underflow)(this);
        }
        CharTraitsI8::to_int_type(*Self::gptr(this))
    }

    #[inline]
    pub unsafe fn sputn(this: *mut Self, __s: *const i8, __n: isize) -> isize {
        ((**(this as *const *const BasicStreambufVtable)).xsputn)(this, __s, __n)
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        (*this).vptr = (basic_streambuf_vtable.p() as *const usize).add(2) as *const rt::Table;
        construct_12(&raw mut (*this).__loc);
        (*this).__get_area = GetArea {
            __begin: std::ptr::null_mut::<i8>(),
            __current: std::ptr::null_mut::<i8>(),
            __end: std::ptr::null_mut::<i8>(),
        };
        (*this).__put_area = PutArea {
            __begin: std::ptr::null_mut::<i8>(),
            __current: std::ptr::null_mut::<i8>(),
            __end: std::ptr::null_mut::<i8>(),
        };
    }

    /// 27.6.2.3.2 Get area:
    #[inline]
    pub unsafe fn eback(this: *const Self) -> *mut i8 { (*this).__get_area.__begin }

    #[inline]
    pub unsafe fn gptr(this: *const Self) -> *mut i8 { (*this).__get_area.__current }

    #[inline]
    pub unsafe fn egptr(this: *const Self) -> *mut i8 { (*this).__get_area.__end }

    #[inline]
    pub unsafe fn gbump(this: *mut Self, __n: i32) {
        (*this).__get_area.__current = (*this).__get_area.__current.offset(__n as isize);
    }

    /// gbump takes an int, so it might not be able to represent the offset we want to add.
    #[inline]
    pub unsafe fn __gbump_ptrdiff(this: *mut Self, __n: isize) {
        (*this).__get_area.__current = (*this).__get_area.__current.offset(__n);
    }

    #[inline]
    pub unsafe fn setg(this: *mut Self, __begin: *mut i8, __current: *mut i8, __end: *mut i8) {
        rt::check!(__is_valid_range::<i8>(__begin, __current), __libcpp_verbose_abort(c"%s".as_ptr(), c"streambuf:301: libc++ Hardening assertion std::__is_valid_range(__begin, __current) failed: [begin, current) must be a valid range\n".as_ptr()));
        rt::check!(__is_valid_range::<i8>(__begin, __end), __libcpp_verbose_abort(c"%s".as_ptr(), c"streambuf:302: libc++ Hardening assertion std::__is_valid_range(__begin, __end) failed: [begin, end) must be a valid range\n".as_ptr()));
        rt::check!(__is_valid_range::<i8>(__current, __end), __libcpp_verbose_abort(c"%s".as_ptr(), c"streambuf:303: libc++ Hardening assertion std::__is_valid_range(__current, __end) failed: [current, end) must be a valid range\n".as_ptr()));
        let tmp = GetArea { __begin, __current, __end }; // This is a temporary for C++03 compatibility
        (*this).__get_area = tmp;
    }

    /// 27.6.2.3.3 Put area:
    #[inline]
    pub unsafe fn pbase(this: *const Self) -> *mut i8 { (*this).__put_area.__begin }

    #[inline]
    pub unsafe fn pptr(this: *const Self) -> *mut i8 { (*this).__put_area.__current }

    #[inline]
    pub unsafe fn epptr(this: *const Self) -> *mut i8 { (*this).__put_area.__end }

    #[inline]
    pub unsafe fn pbump(this: *mut Self, __n: i32) {
        (*this).__put_area.__current = (*this).__put_area.__current.offset(__n as isize);
    }

    #[inline]
    pub unsafe fn __pbump(this: *mut Self, __n: isize) {
        (*this).__put_area.__current = (*this).__put_area.__current.offset(__n);
    }

    #[inline]
    pub unsafe fn setp(this: *mut Self, __begin: *mut i8, __end: *mut i8) {
        rt::check!(__is_valid_range::<i8>(__begin, __end), __libcpp_verbose_abort(c"%s".as_ptr(), c"streambuf:318: libc++ Hardening assertion std::__is_valid_range(__begin, __end) failed: [begin, end) must be a valid range\n".as_ptr()));
        let tmp = PutArea { __begin, __current: __begin, __end }; // This is a temporary for C++03 compatibility
        (*this).__put_area = tmp;
    }

    /// 27.6.2.4 virtual functions:
    /// 27.6.2.4.1 Locales:
    #[inline]
    pub unsafe fn imbue(this: *mut Self, p1: *const locale) {}

    /// 27.6.2.4.2 Buffer management and positioning:
    #[inline]
    pub unsafe fn setbuf(this: *mut Self, p1: *mut i8, p2: isize) -> *mut Self { this }

    #[inline]
    pub unsafe fn seekoff(this: *mut Self, p1: i64, p2: ios_base_seekdir, p3: u32) -> fpos { fpos::new(-1) }

    #[inline]
    pub unsafe fn seekpos(this: *mut Self, p1: fpos, p2: u32) -> fpos { fpos::new(-1) }

    #[inline]
    pub unsafe fn sync(this: *mut Self) -> i32 { 0 }

    /// 27.6.2.4.3 Get area:
    #[inline]
    pub unsafe fn showmanyc(this: *mut Self) -> isize { 0 }

    #[inline]
    pub unsafe fn xsgetn(this: *mut Self, mut __s: *mut i8, __n: isize) -> isize {
        let mut guard = rt::room!(__scope_guard<XsgetnClosure>);
        __make_scope_guard::<XsgetnClosure>(&raw mut guard, XsgetnClosure { this_: this });
        let mut c: i32 = 0;
        let mut i: isize = 0;
        while i < __n {
            if Self::gptr(this) < Self::egptr(this) {
                let len: isize =
                    rt::ptr_diff(Self::egptr(this), Self::gptr(this)).min(__n.wrapping_sub(i)).min(2147483647);
                CharTraitsI8::copy(__s, Self::gptr(this), len as usize);
                __s = __s.offset(len);
                i = i.wrapping_add(len);
                Self::gbump(this, len as i32);
            } else {
                c = ((**(this as *const *const BasicStreambufVtable)).uflow)(this);
                if c != CharTraitsI8::eof() {
                    *__s = CharTraitsI8::to_char_type(c);
                    __s = __s.add(1);
                    i = i.wrapping_add(1);
                } else {
                    break;
                }
            }
        }
        i
    }

    #[inline]
    pub unsafe fn underflow(this: *mut Self) -> i32 { CharTraitsI8::eof() }

    #[inline]
    pub unsafe fn uflow(this: *mut Self) -> i32 {
        let mut guard = rt::room!(__scope_guard<UflowClosure>);
        __make_scope_guard::<UflowClosure>(&raw mut guard, UflowClosure { this_: this });
        if ((**(this as *const *const BasicStreambufVtable)).underflow)(this) == CharTraitsI8::eof() {
            return CharTraitsI8::eof();
        }
        let c: i32 = CharTraitsI8::to_int_type(*Self::gptr(this));
        Self::gbump(this, 1);
        c
    }

    /// 27.6.2.4.4 Putback:
    #[inline]
    pub unsafe fn pbackfail(this: *mut Self, p1: i32) -> i32 { CharTraitsI8::eof() }

    /// 27.6.2.4.5 Put area:
    #[inline]
    pub unsafe fn xsputn(this: *mut Self, mut __s: *const i8, __n: isize) -> isize {
        let mut guard = rt::room!(__scope_guard<XsputnClosure>);
        __make_scope_guard::<XsputnClosure>(&raw mut guard, XsputnClosure { this_: this });
        let mut i: isize = 0;
        while i < __n {
            if Self::pptr(this) >= Self::epptr(this) {
                if ((**(this as *const *const BasicStreambufVtable)).overflow)(this, CharTraitsI8::to_int_type(*__s))
                    == CharTraitsI8::eof()
                {
                    break;
                }
                __s = __s.add(1);
                i = i.wrapping_add(1);
            } else {
                let chunk_size: isize = rt::ptr_diff(Self::epptr(this), Self::pptr(this)).min(__n.wrapping_sub(i));
                CharTraitsI8::copy(Self::pptr(this), __s, chunk_size as usize);
                Self::__pbump(this, chunk_size);
                __s = __s.offset(chunk_size);
                i = i.wrapping_add(chunk_size);
            }
        }
        i
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SbumpcClosure {
    pub this_: *mut basic_streambuf,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SgetcClosure {
    pub this_: *mut basic_streambuf,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct XsgetnClosure {
    pub this_: *mut basic_streambuf,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UflowClosure {
    pub this_: *mut basic_streambuf,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct XsputnClosure {
    pub this_: *mut basic_streambuf,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BasicStreambufVtable {
    pub destroy: unsafe extern "C" fn(*mut basic_streambuf),
    pub delete: unsafe extern "C" fn(*mut basic_streambuf),
    pub imbue: unsafe extern "C" fn(*mut basic_streambuf, *const locale),
    pub setbuf: unsafe extern "C" fn(*mut basic_streambuf, *mut i8, isize) -> *mut basic_streambuf,
    pub seekoff: unsafe extern "C" fn(*mut basic_streambuf, i64, ios_base_seekdir, u32) -> fpos,
    pub seekpos: unsafe extern "C" fn(*mut basic_streambuf, fpos, u32) -> fpos,
    pub sync: unsafe extern "C" fn(*mut basic_streambuf) -> i32,
    pub showmanyc: unsafe extern "C" fn(*mut basic_streambuf) -> isize,
    pub xsgetn: unsafe extern "C" fn(*mut basic_streambuf, *mut i8, isize) -> isize,
    pub underflow: unsafe extern "C" fn(*mut basic_streambuf) -> i32,
    pub uflow: unsafe extern "C" fn(*mut basic_streambuf) -> i32,
    pub pbackfail: unsafe extern "C" fn(*mut basic_streambuf, i32) -> i32,
    pub xsputn: unsafe extern "C" fn(*mut basic_streambuf, *const i8, isize) -> isize,
    pub overflow: unsafe extern "C" fn(*mut basic_streambuf, i32) -> i32,
}

impl rt::Destroy for basic_streambuf {
    #[inline(always)]
    unsafe fn destroy(this: *mut basic_streambuf) { basic_streambuf::destroy(this) }
}
