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

use crate::imports::{__Cr_ctor_07354, __Cr_dtor_6aa4e, __libcpp_verbose_abort_87ddb, ctor_locale_ref, streambuf_VTABLE};
use crate::lib::__ios::fpos::streampos;
use crate::lib::__locale_dir::locale::locale;
use crate::lib::__memory::valid_range::__is_valid_range_i8;
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::__utility::scope_guard::{
    __Cr___make_scope_guard_Lambda_Lambda_49_6b926, __Cr___make_scope_guard_Lambda_Lambda_49_89991,
    __Cr___make_scope_guard_Lambda_Lambda_49_985b9, __Cr___make_scope_guard_Lambda_Lambda_49_bb9a7,
    __Cr___make_scope_guard_Lambda_Lambda_49_cfa9b, __Cr___scope_guard_Lambda_2b792, __Cr___scope_guard_Lambda_3c269,
    __Cr___scope_guard_Lambda_504d0, __Cr___scope_guard_Lambda_800d1, __Cr___scope_guard_Lambda_e0c2b,
};
use crate::lib::ios::ios_base_seekdir;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct streambuf_vtable {
    pub destroy: unsafe extern "C" fn(*mut streambuf),
    pub delete: unsafe extern "C" fn(*mut streambuf),
    pub imbue: unsafe extern "C" fn(*mut streambuf, *const locale),
    pub setbuf: unsafe extern "C" fn(*mut streambuf, *mut i8, isize) -> *mut streambuf,
    pub seekoff: unsafe extern "C" fn(*mut streambuf, i64, ios_base_seekdir, u32) -> streampos,
    pub seekpos: unsafe extern "C" fn(*mut streambuf, streampos, u32) -> streampos,
    pub sync: unsafe extern "C" fn(*mut streambuf) -> i32,
    pub showmanyc: unsafe extern "C" fn(*mut streambuf) -> isize,
    pub xsgetn: unsafe extern "C" fn(*mut streambuf, *mut i8, isize) -> isize,
    pub underflow: unsafe extern "C" fn(*mut streambuf) -> i32,
    pub uflow: unsafe extern "C" fn(*mut streambuf) -> i32,
    pub pbackfail: unsafe extern "C" fn(*mut streambuf, i32) -> i32,
    pub xsputn: unsafe extern "C" fn(*mut streambuf, *const i8, isize) -> isize,
    pub overflow: unsafe extern "C" fn(*mut streambuf, i32) -> i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct streambuf {
    pub vptr: *const rt::Table,
    pub __loc_: locale,
    pub __get_area_: streambuf__GetArea,
    pub __put_area_: streambuf__PutArea,
}

impl rt::Destroy for streambuf {
    #[inline(always)]
    unsafe fn destroy(this: *mut streambuf) { streambuf::dtor(this) }
}

pub static streambuf_TYPE_INFO: rt::Const<rt::TypeInfo> =
    rt::Const::new(rt::TypeInfo::new(c"NSt4__Cr15basic_streambufIcNS_11char_traitsIcEEEE"));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct streambuf__GetArea {
    pub __begin_: *mut i8,
    pub __current_: *mut i8,
    pub __end_: *mut i8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct streambuf__PutArea {
    pub __begin_: *mut i8,
    pub __current_: *mut i8,
    pub __end_: *mut i8,
}

impl streambuf {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).vptr = (streambuf_VTABLE.p() as *const usize).add(2) as *const rt::Table;
        __Cr_dtor_6aa4e(&raw mut (*this).__loc_);
    }

    #[inline]
    pub unsafe fn getloc(ret: *mut locale, this: *const Self) { ctor_locale_ref(ret, &raw const (*this).__loc_); }

    #[inline]
    pub unsafe fn pubseekoff(this: *mut Self, __off: i64, __way: ios_base_seekdir, __which: u32) -> streampos {
        ((**(this as *const *const streambuf_vtable)).seekoff)(this, __off, __way, __which)
    }

    #[inline]
    pub unsafe fn pubsync(this: *mut Self) -> i32 { ((**(this as *const *const streambuf_vtable)).sync)(this) }

    #[inline]
    pub unsafe fn sbumpc(this: *mut Self) -> i32 {
        let mut guard = rt::room!(__Cr___scope_guard_Lambda_800d1);
        __Cr___make_scope_guard_Lambda_Lambda_49_6b926(&raw mut guard, streambuf_sbumpc_Lambda { this_: this });
        if Self::gptr(this) == Self::egptr(this) {
            return ((**(this as *const *const streambuf_vtable)).uflow)(this);
        }
        let c = char_traits_i8::__Cr_to_int_type_i8_0f5b0(*Self::gptr(this));
        Self::gbump(this, 1);
        c
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct streambuf_sbumpc_Lambda {
    pub this_: *mut streambuf,
}

impl streambuf {
    #[inline]
    pub unsafe fn sgetc(this: *mut Self) -> i32 {
        let mut guard = rt::room!(__Cr___scope_guard_Lambda_3c269);
        __Cr___make_scope_guard_Lambda_Lambda_49_cfa9b(&raw mut guard, streambuf_sgetc_Lambda { this_: this });
        if Self::gptr(this) == Self::egptr(this) {
            return ((**(this as *const *const streambuf_vtable)).underflow)(this);
        }
        char_traits_i8::__Cr_to_int_type_i8_0f5b0(*Self::gptr(this))
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct streambuf_sgetc_Lambda {
    pub this_: *mut streambuf,
}

impl streambuf {
    #[inline]
    pub unsafe fn sputn(this: *mut Self, __s: *const i8, __n: isize) -> isize {
        ((**(this as *const *const streambuf_vtable)).xsputn)(this, __s, __n)
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        (*this).vptr = (streambuf_VTABLE.p() as *const usize).add(2) as *const rt::Table;
        __Cr_ctor_07354(&raw mut (*this).__loc_);
        (*this).__get_area_ = streambuf__GetArea {
            __begin_: std::ptr::null_mut::<i8>(),
            __current_: std::ptr::null_mut::<i8>(),
            __end_: std::ptr::null_mut::<i8>(),
        };
        (*this).__put_area_ = streambuf__PutArea {
            __begin_: std::ptr::null_mut::<i8>(),
            __current_: std::ptr::null_mut::<i8>(),
            __end_: std::ptr::null_mut::<i8>(),
        };
    }

    #[inline]
    pub unsafe fn eback(this: *const Self) -> *mut i8 { (*this).__get_area_.__begin_ }

    #[inline]
    pub unsafe fn gptr(this: *const Self) -> *mut i8 { (*this).__get_area_.__current_ }

    #[inline]
    pub unsafe fn egptr(this: *const Self) -> *mut i8 { (*this).__get_area_.__end_ }

    #[inline]
    pub unsafe fn gbump(this: *mut Self, __n: i32) {
        (*this).__get_area_.__current_ = (*this).__get_area_.__current_.offset(__n as isize);
    }

    #[inline]
    pub unsafe fn __gbump_ptrdiff(this: *mut Self, __n: isize) {
        (*this).__get_area_.__current_ = (*this).__get_area_.__current_.offset(__n);
    }

    #[inline]
    pub unsafe fn setg(this: *mut Self, __begin: *mut i8, __current: *mut i8, __end: *mut i8) {
        rt::check!(__is_valid_range_i8(__begin, __current), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"streambuf:301: libc++ Hardening assertion std::__is_valid_range(__begin, __current) failed: [begin, current) must be a valid range\n".as_ptr()));
        rt::check!(__is_valid_range_i8(__begin, __end), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"streambuf:302: libc++ Hardening assertion std::__is_valid_range(__begin, __end) failed: [begin, end) must be a valid range\n".as_ptr()));
        rt::check!(__is_valid_range_i8(__current, __end), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"streambuf:303: libc++ Hardening assertion std::__is_valid_range(__current, __end) failed: [current, end) must be a valid range\n".as_ptr()));
        let tmp = streambuf__GetArea { __begin_: __begin, __current_: __current, __end_: __end };
        (*this).__get_area_ = tmp;
    }

    #[inline]
    pub unsafe fn pbase(this: *const Self) -> *mut i8 { (*this).__put_area_.__begin_ }

    #[inline]
    pub unsafe fn pptr(this: *const Self) -> *mut i8 { (*this).__put_area_.__current_ }

    #[inline]
    pub unsafe fn epptr(this: *const Self) -> *mut i8 { (*this).__put_area_.__end_ }

    #[inline]
    pub unsafe fn pbump(this: *mut Self, __n: i32) {
        (*this).__put_area_.__current_ = (*this).__put_area_.__current_.offset(__n as isize);
    }

    #[inline]
    pub unsafe fn __pbump(this: *mut Self, __n: isize) {
        (*this).__put_area_.__current_ = (*this).__put_area_.__current_.offset(__n);
    }

    #[inline]
    pub unsafe fn setp(this: *mut Self, __begin: *mut i8, __end: *mut i8) {
        rt::check!(__is_valid_range_i8(__begin, __end), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"streambuf:318: libc++ Hardening assertion std::__is_valid_range(__begin, __end) failed: [begin, end) must be a valid range\n".as_ptr()));
        let tmp = streambuf__PutArea { __begin_: __begin, __current_: __begin, __end_: __end };
        (*this).__put_area_ = tmp;
    }

    // 27.6.2.4 virtual functions:
    // 27.6.2.4.1 Locales:
    #[inline]
    pub unsafe fn imbue(this: *mut Self, p1: *const locale) {}

    // 27.6.2.4.2 Buffer management and positioning:
    #[inline]
    pub unsafe fn setbuf(this: *mut Self, p1: *mut i8, p2: isize) -> *mut Self { this }

    #[inline]
    pub unsafe fn seekoff(this: *mut Self, p1: i64, p2: ios_base_seekdir, p3: u32) -> streampos { streampos::new(-1) }

    #[inline]
    pub unsafe fn seekpos(this: *mut Self, p1: streampos, p2: u32) -> streampos { streampos::new(-1) }

    #[inline]
    pub unsafe fn sync(this: *mut Self) -> i32 { 0 }

    // 27.6.2.4.3 Get area:
    #[inline]
    pub unsafe fn showmanyc(this: *mut Self) -> isize { 0 }

    #[inline]
    pub unsafe fn xsgetn(this: *mut Self, mut __s: *mut i8, __n: isize) -> isize {
        let mut guard = rt::room!(__Cr___scope_guard_Lambda_e0c2b);
        __Cr___make_scope_guard_Lambda_Lambda_49_bb9a7(&raw mut guard, streambuf_xsgetn_Lambda { this_: this });
        let mut c: i32 = 0;
        let mut i: isize = 0;
        while i < __n {
            if Self::gptr(this) < Self::egptr(this) {
                let len: isize =
                    rt::ptr_diff(Self::egptr(this), Self::gptr(this)).min(__n.wrapping_sub(i)).min(2147483647);
                char_traits_i8::__Cr_copy_i8_ptr_i8_ptr_usize_cf16c(__s, Self::gptr(this), len as usize);
                __s = __s.offset(len);
                i = i.wrapping_add(len);
                Self::gbump(this, len as i32);
            } else {
                c = ((**(this as *const *const streambuf_vtable)).uflow)(this);
                if c != char_traits_i8::__Cr_eof_28de6() {
                    *__s = char_traits_i8::__Cr_to_char_type_i32_461b8(c);
                    __s = __s.add(1);
                    i = i.wrapping_add(1);
                } else {
                    break;
                }
            }
        }
        i
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct streambuf_xsgetn_Lambda {
    pub this_: *mut streambuf,
}

impl streambuf {
    #[inline]
    pub unsafe fn underflow(this: *mut Self) -> i32 { char_traits_i8::__Cr_eof_28de6() }

    #[inline]
    pub unsafe fn uflow(this: *mut Self) -> i32 {
        let mut guard = rt::room!(__Cr___scope_guard_Lambda_2b792);
        __Cr___make_scope_guard_Lambda_Lambda_49_89991(&raw mut guard, streambuf_uflow_Lambda { this_: this });
        if ((**(this as *const *const streambuf_vtable)).underflow)(this) == char_traits_i8::__Cr_eof_28de6() {
            return char_traits_i8::__Cr_eof_28de6();
        }
        let c = char_traits_i8::__Cr_to_int_type_i8_0f5b0(*Self::gptr(this));
        Self::gbump(this, 1);
        c
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct streambuf_uflow_Lambda {
    pub this_: *mut streambuf,
}

impl streambuf {
    // 27.6.2.4.4 Putback:
    #[inline]
    pub unsafe fn pbackfail(this: *mut Self, p1: i32) -> i32 { char_traits_i8::__Cr_eof_28de6() }

    // 27.6.2.4.5 Put area:
    #[inline]
    pub unsafe fn xsputn(this: *mut Self, mut __s: *const i8, __n: isize) -> isize {
        let mut guard = rt::room!(__Cr___scope_guard_Lambda_504d0);
        __Cr___make_scope_guard_Lambda_Lambda_49_985b9(&raw mut guard, streambuf_xsputn_Lambda { this_: this });
        let mut i: isize = 0;
        while i < __n {
            if Self::pptr(this) >= Self::epptr(this) {
                if ((**(this as *const *const streambuf_vtable)).overflow)(
                    this,
                    char_traits_i8::__Cr_to_int_type_i8_0f5b0(*__s),
                ) == char_traits_i8::__Cr_eof_28de6()
                {
                    break;
                }
                __s = __s.add(1);
                i = i.wrapping_add(1);
            } else {
                let chunk_size: isize = rt::ptr_diff(Self::epptr(this), Self::pptr(this)).min(__n.wrapping_sub(i));
                char_traits_i8::__Cr_copy_i8_ptr_i8_ptr_usize_cf16c(Self::pptr(this), __s, chunk_size as usize);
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
pub struct streambuf_xsputn_Lambda {
    pub this_: *mut streambuf,
}
