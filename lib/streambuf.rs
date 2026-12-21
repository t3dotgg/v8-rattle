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

use crate::imports::{__libcpp_verbose_abort, basic_streambuf_vtable, construct_12, construct_copy_locale, dispose_39};
use crate::lib::ios::{ios_base_seekdir, streampos};
use crate::lib::locale_dir::locale;
use crate::lib::memory::__is_valid_range;
use crate::lib::string::CharTraitsI8;
use crate::lib::utility::{__make_scope_guard, __scope_guard};
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct streambuf {
    pub vptr: Ptr<rt::Table>,
    pub __loc: locale,
    pub __get_area: GetArea,
    pub __put_area: PutArea,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GetArea {
    pub __begin: Ptr<i8>,
    pub __current: Ptr<i8>,
    pub __end: Ptr<i8>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PutArea {
    pub __begin: Ptr<i8>,
    pub __current: Ptr<i8>,
    pub __end: Ptr<i8>,
}

impl streambuf {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = basic_streambuf_vtable.p().cast::<usize>().add(2).cast();
        dispose_39(self.__loc.p().raw());
    }

    #[inline]
    pub unsafe fn getloc(&self, ret: Ptr<locale>) { construct_copy_locale(ret.raw(), self.__loc.p().raw()); }

    #[inline]
    pub unsafe fn pubseekoff(&self, __off: i64, __way: ios_base_seekdir, __which: u32) -> streampos {
        ((*self.p().cast::<Ptr<StreambufVtable>>()).seekoff)(self.p().raw(), __off, __way, __which)
    }

    #[inline]
    pub unsafe fn pubsync(&self) -> i32 { ((*self.p().cast::<Ptr<StreambufVtable>>()).sync)(self.p().raw()) }

    #[inline]
    pub unsafe fn sbumpc(&self) -> i32 {
        let mut guard = rt::room!(__scope_guard<SbumpcClosure>);
        __make_scope_guard(guard.p(), SbumpcClosure { this_: self.p() });
        if self.gptr() == self.egptr() {
            return ((*self.p().cast::<Ptr<StreambufVtable>>()).uflow)(self.p().raw());
        }
        let c: i32 = CharTraitsI8::to_int_type(*self.gptr());
        self.gbump(1);
        c
    }

    #[inline]
    pub unsafe fn sgetc(&self) -> i32 {
        let mut guard = rt::room!(__scope_guard<SgetcClosure>);
        __make_scope_guard(guard.p(), SgetcClosure { this_: self.p() });
        if self.gptr() == self.egptr() {
            return ((*self.p().cast::<Ptr<StreambufVtable>>()).underflow)(self.p().raw());
        }
        CharTraitsI8::to_int_type(*self.gptr())
    }

    #[inline]
    pub unsafe fn sputn(&self, __s: Ptr<i8>, __n: isize) -> isize {
        ((*self.p().cast::<Ptr<StreambufVtable>>()).xsputn)(self.p().raw(), __s.raw(), __n)
    }

    #[inline]
    pub unsafe fn construct(&self) {
        self.m().vptr = basic_streambuf_vtable.p().cast::<usize>().add(2).cast();
        construct_12(self.__loc.p().raw());
        self.m().__get_area = GetArea { __begin: Ptr::null(), __current: Ptr::null(), __end: Ptr::null() };
        self.m().__put_area = PutArea { __begin: Ptr::null(), __current: Ptr::null(), __end: Ptr::null() };
    }

    /// 27.6.2.3.2 Get area:
    #[inline]
    pub unsafe fn eback(&self) -> Ptr<i8> { self.__get_area.__begin }

    #[inline]
    pub unsafe fn gptr(&self) -> Ptr<i8> { self.__get_area.__current }

    #[inline]
    pub unsafe fn egptr(&self) -> Ptr<i8> { self.__get_area.__end }

    #[inline]
    pub unsafe fn gbump(&self, __n: i32) {
        self.m().__get_area.__current = self.__get_area.__current.offset(__n as isize);
    }

    /// gbump takes an int, so it might not be able to represent the offset we want to add.
    #[inline]
    pub unsafe fn __gbump_ptrdiff(&self, __n: isize) {
        self.m().__get_area.__current = self.__get_area.__current.offset(__n);
    }

    #[inline]
    pub unsafe fn setg(&self, __begin: Ptr<i8>, __current: Ptr<i8>, __end: Ptr<i8>) {
        rt::check!(__is_valid_range(__begin, __current), __libcpp_verbose_abort(c"%s".as_ptr(), c"streambuf:301: libc++ Hardening assertion std::__is_valid_range(__begin, __current) failed: [begin, current) must be a valid range\n".as_ptr() as *mut i8));
        rt::check!(__is_valid_range(__begin, __end), __libcpp_verbose_abort(c"%s".as_ptr(), c"streambuf:302: libc++ Hardening assertion std::__is_valid_range(__begin, __end) failed: [begin, end) must be a valid range\n".as_ptr() as *mut i8));
        rt::check!(__is_valid_range(__current, __end), __libcpp_verbose_abort(c"%s".as_ptr(), c"streambuf:303: libc++ Hardening assertion std::__is_valid_range(__current, __end) failed: [current, end) must be a valid range\n".as_ptr() as *mut i8));
        let tmp = GetArea { __begin, __current, __end }; // This is a temporary for C++03 compatibility
        self.m().__get_area = tmp;
    }

    /// 27.6.2.3.3 Put area:
    #[inline]
    pub unsafe fn pbase(&self) -> Ptr<i8> { self.__put_area.__begin }

    #[inline]
    pub unsafe fn pptr(&self) -> Ptr<i8> { self.__put_area.__current }

    #[inline]
    pub unsafe fn epptr(&self) -> Ptr<i8> { self.__put_area.__end }

    #[inline]
    pub unsafe fn pbump(&self, __n: i32) {
        self.m().__put_area.__current = self.__put_area.__current.offset(__n as isize);
    }

    #[inline]
    pub unsafe fn __pbump(&self, __n: isize) { self.m().__put_area.__current = self.__put_area.__current.offset(__n); }

    #[inline]
    pub unsafe fn setp(&self, __begin: Ptr<i8>, __end: Ptr<i8>) {
        rt::check!(__is_valid_range(__begin, __end), __libcpp_verbose_abort(c"%s".as_ptr(), c"streambuf:318: libc++ Hardening assertion std::__is_valid_range(__begin, __end) failed: [begin, end) must be a valid range\n".as_ptr() as *mut i8));
        let tmp = PutArea { __begin, __current: __begin, __end }; // This is a temporary for C++03 compatibility
        self.m().__put_area = tmp;
    }

    /// 27.6.2.4 virtual functions:
    /// 27.6.2.4.1 Locales:
    #[inline]
    pub unsafe fn imbue(&self, p1: Ptr<locale>) {}

    /// 27.6.2.4.2 Buffer management and positioning:
    #[inline]
    pub unsafe fn setbuf(&self, p1: Ptr<i8>, p2: isize) -> Ptr<Self> { self.p() }

    #[inline]
    pub unsafe fn seekoff(&self, p1: i64, p2: ios_base_seekdir, p3: u32) -> streampos { streampos::new(-1) }

    #[inline]
    pub unsafe fn seekpos(&self, p1: streampos, p2: u32) -> streampos { streampos::new(-1) }

    #[inline]
    pub unsafe fn sync(&self) -> i32 { 0 }

    /// 27.6.2.4.3 Get area:
    #[inline]
    pub unsafe fn showmanyc(&self) -> isize { 0 }

    #[inline]
    pub unsafe fn xsgetn(&self, mut __s: Ptr<i8>, __n: isize) -> isize {
        let mut guard = rt::room!(__scope_guard<XsgetnClosure>);
        __make_scope_guard(guard.p(), XsgetnClosure { this_: self.p() });
        let mut c: i32 = 0;
        let mut i: isize = 0;
        while i < __n {
            if self.gptr() < self.egptr() {
                let len: isize = rt::ptr_diff(self.egptr(), self.gptr()).min(__n.wrapping_sub(i)).min(2147483647);
                CharTraitsI8::copy(__s, self.gptr(), len as usize);
                __s = __s.offset(len);
                i = i.wrapping_add(len);
                self.gbump(len as i32);
            } else {
                c = ((*self.p().cast::<Ptr<StreambufVtable>>()).uflow)(self.p().raw());
                if c != CharTraitsI8::eof() {
                    *__s.m() = CharTraitsI8::to_char_type(c);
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
    pub unsafe fn underflow(&self) -> i32 { CharTraitsI8::eof() }

    #[inline]
    pub unsafe fn uflow(&self) -> i32 {
        let mut guard = rt::room!(__scope_guard<UflowClosure>);
        __make_scope_guard(guard.p(), UflowClosure { this_: self.p() });
        if ((*self.p().cast::<Ptr<StreambufVtable>>()).underflow)(self.p().raw()) == CharTraitsI8::eof() {
            return CharTraitsI8::eof();
        }
        let c: i32 = CharTraitsI8::to_int_type(*self.gptr());
        self.gbump(1);
        c
    }

    /// 27.6.2.4.4 Putback:
    #[inline]
    pub unsafe fn pbackfail(&self, p1: i32) -> i32 { CharTraitsI8::eof() }

    /// 27.6.2.4.5 Put area:
    #[inline]
    pub unsafe fn xsputn(&self, mut __s: Ptr<i8>, __n: isize) -> isize {
        let mut guard = rt::room!(__scope_guard<XsputnClosure>);
        __make_scope_guard(guard.p(), XsputnClosure { this_: self.p() });
        let mut i: isize = 0;
        while i < __n {
            if self.pptr() >= self.epptr() {
                if ((*self.p().cast::<Ptr<StreambufVtable>>()).overflow)(
                    self.p().raw(),
                    CharTraitsI8::to_int_type(*__s),
                ) == CharTraitsI8::eof()
                {
                    break;
                }
                __s = __s.add(1);
                i = i.wrapping_add(1);
            } else {
                let chunk_size: isize = rt::ptr_diff(self.epptr(), self.pptr()).min(__n.wrapping_sub(i));
                CharTraitsI8::copy(self.pptr(), __s, chunk_size as usize);
                self.__pbump(chunk_size);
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
    pub this_: Ptr<streambuf>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SgetcClosure {
    pub this_: Ptr<streambuf>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct XsgetnClosure {
    pub this_: Ptr<streambuf>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UflowClosure {
    pub this_: Ptr<streambuf>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct XsputnClosure {
    pub this_: Ptr<streambuf>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreambufVtable {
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

impl rt::Destroy for streambuf {
    #[inline(always)]
    unsafe fn destroy(this: *mut streambuf) { streambuf::destroy(&*this) }
}
