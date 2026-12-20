// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/fstream

use crate::copies::lib::__ostream::basic_ostream::ostream;
use crate::imports::{fclose, filebuf_VTABLE, fopen64, fseek, ifstream_VTT, ofstream_VTT, setbuf};
use crate::lib::__ios::fpos::streampos;
use crate::lib::__locale_dir::codecvt::codecvt_i8_i8___mbstate_t;
use crate::lib::__locale_dir::locale::{has_facet_codecvt_i8_i8___mbstate_t, locale, use_facet_codecvt_i8_i8___mbstate_t};
use crate::lib::__memory::unique_ptr::unique_ptr__IO_FILE_fn;
use crate::lib::ios::{ios, ios_base, ios_base_seekdir};
use crate::lib::istream::istream;
use crate::lib::stdio::fclose_plain;
use crate::lib::streambuf::streambuf;
use crate::lib::string::basic_string;
use crate::lib::x86_64_linux_gnu::bits::types::__mbstate_t::__mbstate_t;
use crate::lib::x86_64_linux_gnu::bits::types::struct_FILE::_IO_FILE;
use rt::offset_of;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct filebuf {
    pub base: streambuf,
    pub __extbuf_: *mut i8,
    pub __extbufnext_: *const i8,
    pub __extbufend_: *const i8,
    pub __extbuf_min_: [i8; 8],
    pub __ebs_: usize,
    pub __intbuf_: *mut i8,
    pub __ibs_: usize,
    pub __file_: *mut _IO_FILE,
    pub __cv_: *const codecvt_i8_i8___mbstate_t,
    pub __st_: __mbstate_t,
    pub __st_last_: __mbstate_t,
    pub __om_: u32,
    /// Used to track the currently used mode and track whether the output should
    /// be unbuffered.
    /// [filebuf.virtuals]/12
    ///   If setbuf(0, 0) is called on a stream before any I/O has occurred on
    ///   that stream, the stream becomes unbuffered. Otherwise the results are
    ///   implementation-defined.
    /// This allows calling setbuf(0, 0)
    /// - before opening a file,
    /// - after opening a file, before
    ///   - a read
    ///   - a write
    ///   - a seek.
    /// Note that opening a file with ios_base::ate does a seek operation.
    /// Normally underflow, overflow, and sync change this flag to ios_base::in,
    /// ios_base_out, or 0.
    ///
    /// The ios_base::trunc and ios_base::ate flags are not used in __cm_. They
    /// are used to track the state of the unbuffered request. For readability
    /// they have the aliases __no_io_operations and __use_unbuffered_io
    /// respectively.
    ///
    /// The __no_io_operations and __use_unbuffered_io flags are used in the
    /// following way:
    /// - __no_io_operations is set upon construction to indicate the unbuffered
    ///   state can be set.
    /// - When requesting unbuffered output:
    ///   - If the file is open it sets the mode.
    ///   - Else places a request by adding the __use_unbuffered_io flag.
    /// - When a file is opened it checks whether both __no_io_operations and
    ///   __use_unbuffered_io are set. If so switches to unbuffered mode.
    /// - All file I/O operations change the mode effectively clearing the
    ///   __no_io_operations and __use_unbuffered_io flags.
    pub __cm_: u32,
    pub __owns_eb_: bool,
    pub __owns_ib_: bool,
    pub __always_noconv_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct filebuf_vtable {
    pub destroy: unsafe extern "C" fn(*mut filebuf),
    pub delete: unsafe extern "C" fn(*mut filebuf),
    pub imbue: unsafe extern "C" fn(*mut filebuf, *const locale),
    pub setbuf: unsafe extern "C" fn(*mut filebuf, *mut i8, isize) -> *mut streambuf,
    pub seekoff: unsafe extern "C" fn(*mut filebuf, i64, ios_base_seekdir, u32) -> streampos,
    pub seekpos: unsafe extern "C" fn(*mut filebuf, streampos, u32) -> streampos,
    pub sync: unsafe extern "C" fn(*mut filebuf) -> i32,
    pub showmanyc: unsafe extern "C" fn(*mut filebuf) -> isize,
    pub xsgetn: unsafe extern "C" fn(*mut filebuf, *mut i8, isize) -> isize,
    pub underflow: unsafe extern "C" fn(*mut filebuf) -> i32,
    pub uflow: unsafe extern "C" fn(*mut filebuf) -> i32,
    pub pbackfail: unsafe extern "C" fn(*mut filebuf, i32) -> i32,
    pub xsputn: unsafe extern "C" fn(*mut filebuf, *const i8, isize) -> isize,
    pub overflow: unsafe extern "C" fn(*mut filebuf, i32) -> i32,
}

impl rt::Destroy for filebuf {
    #[inline(always)]
    unsafe fn destroy(this: *mut filebuf) { filebuf::dtor(this) }
}

impl filebuf {
    /// Update the buffer so that __file is considered to be the underlying file and is opened as __mode. This is used in
    /// the open family of functions as well as various iostreams in sync_with_stdio(false) mode.
    #[inline]
    pub unsafe fn __adopt_file(this: *mut Self, __file: *mut _IO_FILE, __mode: u32) -> *mut Self {
        (*this).__file_ = __file;
        if (*this).__file_.is_null() {
            return std::ptr::null_mut::<Self>();
        }
        (*this).__om_ = __mode;
        if (*this).__cm_ == (32 | 2) {
            setbuf((*this).__file_, std::ptr::null_mut::<i8>());
            (*this).__cm_ = 0;
        }
        if (__mode & ios_base::ate) != 0 {
            (*this).__cm_ = 0;
            if fseek((*this).__file_, 0, 2) != 0 {
                fclose((*this).__file_);
                (*this).__file_ = std::ptr::null_mut::<_IO_FILE>();
                return std::ptr::null_mut::<Self>();
            }
        }
        this
    }

    /// 27.9.1.2 Constructors/destructor:
    pub unsafe fn ctor(this: *mut Self) {
        streambuf::ctor(this as *mut streambuf);

        (*this).base.vptr = (filebuf_VTABLE.p() as *const usize).add(2) as *const rt::Table;
        (*this).__extbuf_ = std::ptr::null_mut::<i8>();
        (*this).__extbufnext_ = std::ptr::null::<i8>();
        (*this).__extbufend_ = std::ptr::null::<i8>();
        (*this).__ebs_ = 0;
        (*this).__intbuf_ = std::ptr::null_mut::<i8>();
        (*this).__ibs_ = 0;
        (*this).__file_ = std::ptr::null_mut::<_IO_FILE>();
        (*this).__cv_ = std::ptr::null::<codecvt_i8_i8___mbstate_t>();
        (*this).__st_ = rt::zeroed!(__mbstate_t);
        (*this).__st_last_ = rt::zeroed!(__mbstate_t);
        (*this).__om_ = 0;
        (*this).__cm_ = 32;
        (*this).__owns_eb_ = false;
        (*this).__owns_ib_ = false;
        (*this).__always_noconv_ = false;
        if {
            rt::temp!(t_1, locale);
            has_facet_codecvt_i8_i8___mbstate_t({
                streambuf::getloc(t_1.p(), this as *const streambuf);
                t_1.live()
            })
        } {
            {
                rt::temp!(t_2, locale);
                (*this).__cv_ = use_facet_codecvt_i8_i8___mbstate_t({
                    streambuf::getloc(t_2.p(), this as *const streambuf);
                    t_2.live()
                });
            }
            (*this).__always_noconv_ = codecvt_i8_i8___mbstate_t::always_noconv((*this).__cv_);
        }
        ((**(this as *const *const filebuf_vtable)).setbuf)(this, std::ptr::null_mut::<i8>(), 4096);
    }

    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.vptr = (filebuf_VTABLE.p() as *const usize).add(2) as *const rt::Table;
        'tried: {
            'caught: {
                rt::tried!();
                Self::close(this);
                break 'tried;
            }
            if let Some(caught) = rt::caught_any() {}
        }
        if (*this).__owns_eb_ {
            if !(*this).__extbuf_.is_null() {
                rt::operator_delete((*this).__extbuf_ as *mut rt::c_void);
            }
        }
        if (*this).__owns_ib_ {
            if !(*this).__intbuf_.is_null() {
                rt::operator_delete((*this).__intbuf_ as *mut rt::c_void);
            }
        }
        streambuf::dtor(this as *mut streambuf);
    }

    // Configures the fopen close-on-exec mode character, if any. This string will
    // be appended to any mode string used by fstream for fopen/fdopen.
    //
    // Not all platforms support this, but it helps avoid fd-leaks on platforms that
    // do.

    #[inline]
    pub unsafe fn __make_mdstring(__mode: u32) -> *const i8 {
        match __mode & !ios_base::ate {
            ios_base::out | 48 => c"w".as_ptr(),
            17 | ios_base::app => c"a".as_ptr(),
            ios_base::in_ => c"r".as_ptr(),
            24 => c"r+".as_ptr(),
            56 => c"w+".as_ptr(),
            25 | 9 => c"a+".as_ptr(),
            20 | 52 => c"wb".as_ptr(),
            21 | 5 => c"ab".as_ptr(),
            12 => c"rb".as_ptr(),
            28 => c"r+b".as_ptr(),
            60 => c"w+b".as_ptr(),
            29 | 13 => c"a+b".as_ptr(),
            _ => std::ptr::null::<i8>(),
        }
    }

    pub unsafe fn __fopen(__name: *const i8, __mode: *const i8) -> *mut _IO_FILE { fopen64(__name, __mode) }

    pub unsafe fn open(this: *mut Self, __s: *const i8, __mode: u32) -> *mut Self {
        if !(*this).__file_.is_null() {
            return std::ptr::null_mut::<Self>();
        }
        let mdstr: *const i8 = Self::__make_mdstring(__mode);
        if mdstr.is_null() {
            return std::ptr::null_mut::<Self>();
        }
        Self::__adopt_file(this, Self::__fopen(__s, mdstr), __mode)
    }

    #[inline]
    pub unsafe fn open_string_ref(this: *mut Self, __s: *const basic_string<i8>, __mode: u32) -> *mut Self {
        Self::open(this, <basic_string<i8>>::__Cr_c_str_const_e0295(__s), __mode)
    }

    pub unsafe fn close(this: *mut Self) -> *mut Self {
        let mut rt_: *mut Self = std::ptr::null_mut::<Self>();
        if !(*this).__file_.is_null() {
            rt_ = this;
            let mut h: unique_ptr__IO_FILE_fn =
                unique_ptr__IO_FILE_fn::new_T_T_176((*this).__file_, Some(fclose_plain));
            let _h = rt::guard(&raw mut h);
            if ((**(this as *const *const filebuf_vtable)).sync)(this) != 0 {
                rt_ = std::ptr::null_mut::<Self>();
            }
            if fclose(unique_ptr__IO_FILE_fn::release(&raw mut h)) != 0 {
                rt_ = std::ptr::null_mut::<Self>();
            }
            (*this).__file_ = std::ptr::null_mut::<_IO_FILE>();
            // Reset the get and the put areas without getting rid of the underlying buffers,
            // which might have been configured by the user. Make sure to keep the buffers
            // since the user may re-open the stream.
            streambuf::setg(
                this as *mut streambuf,
                std::ptr::null_mut::<i8>(),
                std::ptr::null_mut::<i8>(),
                std::ptr::null_mut::<i8>(),
            );
            streambuf::setp(this as *mut streambuf, std::ptr::null_mut::<i8>(), std::ptr::null_mut::<i8>());
            (*this).__cm_ = 32;
        }
        rt_
    }
}

// basic_ifstream

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ifstream {
    pub vptr: *const rt::Table,
    pub __gc_: isize,
    pub __sb_: filebuf,
    pub base: ios,
}

impl rt::Destroy for ifstream {
    #[inline(always)]
    unsafe fn destroy(this: *mut ifstream) { ifstream::dtor(this) }
}

impl ifstream {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::dtor_base(this, ifstream_VTT.p() as *const *const rt::Table);
        ios::dtor((this as *mut u8).add(offset_of!(Self, base)) as *mut ios);
    }

    #[inline]
    pub unsafe fn dtor_base(this: *mut Self, vtt: *const *const rt::Table) {
        (*this).vptr = *vtt;
        *(rt::virtual_base::<Self, u8>(this, -3) as *mut *const rt::Table) = *vtt.add(3);
        filebuf::dtor(&raw mut (*this).__sb_);
        istream::dtor_base(this as *mut istream, vtt.add(1));
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, __s: *const i8, __mode: u32) {
        ios::ctor((this as *mut u8).add(offset_of!(Self, base)) as *mut ios);

        Self::ctor_base(this, ifstream_VTT.p() as *const *const rt::Table, __s, __mode);
    }

    #[inline]
    pub unsafe fn ctor_base(this: *mut Self, vtt: *const *const rt::Table, __s: *const i8, __mode: u32) {
        (*this).vptr = *vtt;
        *(rt::virtual_base::<Self, u8>(this, -3) as *mut *const rt::Table) = *vtt.add(3);
        istream::ctor_base(this as *mut istream, vtt.add(1), &raw mut (*this).__sb_ as *mut streambuf);

        (*this).vptr = *vtt;
        *(rt::virtual_base::<Self, u8>(this, -3) as *mut *const rt::Table) = *vtt.add(3);
        filebuf::ctor(&raw mut (*this).__sb_);

        if filebuf::open(&raw mut (*this).__sb_, __s, __mode | ios_base::in_).is_null() {
            ios::setstate(rt::virtual_base::<Self, ios>(this, -3), ios_base::failbit);
        }
    }

    /// extension
    #[inline]
    pub unsafe fn ctor_string_ref(this: *mut Self, __s: *const basic_string<i8>, __mode: u32) {
        ios::ctor((this as *mut u8).add(offset_of!(Self, base)) as *mut ios);

        Self::ctor_base_string_ref(this, ifstream_VTT.p() as *const *const rt::Table, __s, __mode);
    }

    #[inline]
    pub unsafe fn ctor_base_string_ref(
        this: *mut Self,
        vtt: *const *const rt::Table,
        __s: *const basic_string<i8>,
        __mode: u32,
    ) {
        (*this).vptr = *vtt;
        *(rt::virtual_base::<Self, u8>(this, -3) as *mut *const rt::Table) = *vtt.add(3);
        istream::ctor_base(this as *mut istream, vtt.add(1), &raw mut (*this).__sb_ as *mut streambuf);

        (*this).vptr = *vtt;
        *(rt::virtual_base::<Self, u8>(this, -3) as *mut *const rt::Table) = *vtt.add(3);
        filebuf::ctor(&raw mut (*this).__sb_);

        if filebuf::open_string_ref(&raw mut (*this).__sb_, __s, __mode | ios_base::in_).is_null() {
            ios::setstate(rt::virtual_base::<Self, ios>(this, -3), ios_base::failbit);
        }
    }

    #[inline]
    pub unsafe fn close(this: *mut Self) {
        if filebuf::close(&raw mut (*this).__sb_).is_null() {
            ios::setstate(rt::virtual_base::<Self, ios>(this, -3), ios_base::failbit);
        }
    }
}

// basic_ofstream

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ofstream {
    pub vptr: *const rt::Table,
    pub __sb_: filebuf,
    pub base: ios,
}

impl rt::Destroy for ofstream {
    #[inline(always)]
    unsafe fn destroy(this: *mut ofstream) { ofstream::dtor(this) }
}

impl ofstream {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::dtor_base(this, ofstream_VTT.p() as *const *const rt::Table);
        ios::dtor((this as *mut u8).add(offset_of!(Self, base)) as *mut ios);
    }

    #[inline]
    pub unsafe fn dtor_base(this: *mut Self, vtt: *const *const rt::Table) {
        (*this).vptr = *vtt;
        *(rt::virtual_base::<Self, u8>(this, -3) as *mut *const rt::Table) = *vtt.add(3);
        filebuf::dtor(&raw mut (*this).__sb_);
        ostream::dtor_base(this as *mut ostream, vtt.add(1));
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        ios::ctor((this as *mut u8).add(offset_of!(Self, base)) as *mut ios);

        Self::ctor_base(this, ofstream_VTT.p() as *const *const rt::Table);
    }

    #[inline]
    pub unsafe fn ctor_base(this: *mut Self, vtt: *const *const rt::Table) {
        (*this).vptr = *vtt;
        *(rt::virtual_base::<Self, u8>(this, -3) as *mut *const rt::Table) = *vtt.add(3);
        ostream::ctor_base_streambuf_ptr(this as *mut ostream, vtt.add(1), &raw mut (*this).__sb_ as *mut streambuf);

        (*this).vptr = *vtt;
        *(rt::virtual_base::<Self, u8>(this, -3) as *mut *const rt::Table) = *vtt.add(3);
        filebuf::ctor(&raw mut (*this).__sb_);
    }

    #[inline]
    pub unsafe fn ctor_i8_ptr(this: *mut Self, __s: *const i8, __mode: u32) {
        ios::ctor((this as *mut u8).add(offset_of!(Self, base)) as *mut ios);
        Self::ctor_base_i8_ptr(this, ofstream_VTT.p() as *const *const rt::Table, __s, __mode);
    }

    #[inline]
    pub unsafe fn ctor_base_i8_ptr(this: *mut Self, vtt: *const *const rt::Table, __s: *const i8, __mode: u32) {
        (*this).vptr = *vtt;
        *(rt::virtual_base::<Self, u8>(this, -3) as *mut *const rt::Table) = *vtt.add(3);
        ostream::ctor_base_streambuf_ptr(this as *mut ostream, vtt.add(1), &raw mut (*this).__sb_ as *mut streambuf);
        (*this).vptr = *vtt;
        *(rt::virtual_base::<Self, u8>(this, -3) as *mut *const rt::Table) = *vtt.add(3);
        filebuf::ctor(&raw mut (*this).__sb_);
        if filebuf::open(&raw mut (*this).__sb_, __s, __mode | ios_base::out).is_null() {
            ios::setstate(rt::virtual_base::<Self, ios>(this, -3), ios_base::failbit);
        }
    }

    pub unsafe fn open(this: *mut Self, __s: *const i8, __mode: u32) {
        if !filebuf::open(&raw mut (*this).__sb_, __s, __mode | ios_base::out).is_null() {
            ios::clear(rt::virtual_base::<Self, ios>(this, -3), ios_base::goodbit);
        } else {
            ios::setstate(rt::virtual_base::<Self, ios>(this, -3), ios_base::failbit);
        }
    }

    pub unsafe fn open_string_ref(this: *mut Self, __s: *const basic_string<i8>, __mode: u32) {
        if !filebuf::open_string_ref(&raw mut (*this).__sb_, __s, __mode | ios_base::out).is_null() {
            ios::clear(rt::virtual_base::<Self, ios>(this, -3), ios_base::goodbit);
        } else {
            ios::setstate(rt::virtual_base::<Self, ios>(this, -3), ios_base::failbit);
        }
    }

    #[inline]
    pub unsafe fn close(this: *mut Self) {
        if filebuf::close(&raw mut (*this).__sb_).is_null() {
            ios::setstate(rt::virtual_base::<Self, ios>(this, -3), ios_base::failbit);
        }
    }
}
