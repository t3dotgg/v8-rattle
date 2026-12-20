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

use crate::copies::lib::istream::basic_istream;
use crate::experimental::fuzztests::modules_fuzztest::Destroy;
use crate::imports::{basic_filebuf_vtable, basic_ifstream_vtt, basic_ofstream_vtt, fclose, fopen64, fseek, setbuf};
use crate::lib::ios::{basic_ios, fpos, ios_base, ios_base_seekdir};
use crate::lib::locale_dir::{codecvt, has_facet, locale, use_facet_i8_codecvt};
use crate::lib::memory::UniquePtrIOFILE;
use crate::lib::ostream::basic_ostream;
use crate::lib::stdio::fclose_plain;
use crate::lib::streambuf::basic_streambuf;
use crate::lib::string::basic_string;
use crate::lib::x86_64_linux_gnu::bits::types::mbstate_t::__mbstate_t;
use crate::lib::x86_64_linux_gnu::bits::types::struct_FILE::IOFILE;
use rt::offset_of;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct basic_filebuf {
    pub base: basic_streambuf,
    pub __extbuf: *mut i8,
    pub __extbufnext: *const i8,
    pub __extbufend: *const i8,
    pub __extbuf_min: [i8; 8],
    pub __ebs: usize,
    pub __intbuf: *mut i8,
    pub __ibs: usize,
    pub __file: *mut IOFILE,
    pub __cv: *const codecvt,
    pub __st: __mbstate_t,
    pub __st_last: __mbstate_t,
    pub __om: u32,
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
    pub __cm: u32,
    pub __owns_eb: bool,
    pub __owns_ib: bool,
    pub __always_noconv: bool,
}

impl basic_filebuf {
    /// Update the buffer so that __file is considered to be the underlying file and is opened as __mode. This is used in
    /// the open family of functions as well as various iostreams in sync_with_stdio(false) mode.
    #[inline]
    pub unsafe fn __adopt_file(this: *mut Self, __file: *mut IOFILE, __mode: u32) -> *mut Self {
        (*this).__file = __file;
        if (*this).__file.is_null() {
            return std::ptr::null_mut::<Self>();
        }
        (*this).__om = __mode;
        if (*this).__cm == (32 | 2) {
            setbuf((*this).__file, std::ptr::null_mut::<i8>());
            (*this).__cm = 0;
        }
        if (__mode & ios_base::ATE) != 0 {
            (*this).__cm = 0;
            if fseek((*this).__file, 0, 2) != 0 {
                fclose((*this).__file);
                (*this).__file = std::ptr::null_mut::<IOFILE>();
                return std::ptr::null_mut::<Self>();
            }
        }
        this
    }

    /// 27.9.1.2 Constructors/destructor:
    pub unsafe fn construct(this: *mut Self) {
        basic_streambuf::construct(this as *mut basic_streambuf);

        (*this).base.vptr = (basic_filebuf_vtable.p() as *const usize).add(2) as *const rt::Table;
        (*this).__extbuf = std::ptr::null_mut::<i8>();
        (*this).__extbufnext = std::ptr::null::<i8>();
        (*this).__extbufend = std::ptr::null::<i8>();
        (*this).__ebs = 0;
        (*this).__intbuf = std::ptr::null_mut::<i8>();
        (*this).__ibs = 0;
        (*this).__file = std::ptr::null_mut::<IOFILE>();
        (*this).__cv = std::ptr::null::<codecvt>();
        (*this).__st = rt::zeroed!(__mbstate_t);
        (*this).__st_last = rt::zeroed!(__mbstate_t);
        (*this).__om = 0;
        (*this).__cm = 32;
        (*this).__owns_eb = false;
        (*this).__owns_ib = false;
        (*this).__always_noconv = false;
        if {
            rt::temp!(t, locale);
            has_facet({
                basic_streambuf::getloc(t.p(), this as *const basic_streambuf);
                t.live()
            })
        } {
            {
                rt::temp!(t, locale);
                (*this).__cv = use_facet_i8_codecvt({
                    basic_streambuf::getloc(t.p(), this as *const basic_streambuf);
                    t.live()
                });
            }
            (*this).__always_noconv = codecvt::always_noconv((*this).__cv);
        }
        ((**(this as *const *const BasicFilebufVtable)).setbuf)(this, std::ptr::null_mut::<i8>(), 4096);
    }

    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = (basic_filebuf_vtable.p() as *const usize).add(2) as *const rt::Table;
        'tried: {
            'caught: {
                rt::tried!();
                Self::close(this);
                break 'tried;
            }
            if let Some(caught) = rt::caught_any() {}
        }
        if (*this).__owns_eb {
            if !(*this).__extbuf.is_null() {
                rt::operator_delete((*this).__extbuf as *mut rt::c_void);
            }
        }
        if (*this).__owns_ib {
            if !(*this).__intbuf.is_null() {
                rt::operator_delete((*this).__intbuf as *mut rt::c_void);
            }
        }
        basic_streambuf::destroy(this as *mut basic_streambuf);
    }

    // Configures the fopen close-on-exec mode character, if any. This string will
    // be appended to any mode string used by fstream for fopen/fdopen.
    //
    // Not all platforms support this, but it helps avoid fd-leaks on platforms that
    // do.

    #[inline]
    pub unsafe fn __make_mdstring(__mode: u32) -> *const i8 {
        match __mode & !ios_base::ATE {
            ios_base::OUT | 48 => c"w".as_ptr(),
            17 | ios_base::APP => c"a".as_ptr(),
            ios_base::IN => c"r".as_ptr(),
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

    pub unsafe fn __fopen(__name: *const i8, __mode: *const i8) -> *mut IOFILE { fopen64(__name, __mode) }

    pub unsafe fn open(this: *mut Self, __s: *const i8, __mode: u32) -> *mut Self {
        if !(*this).__file.is_null() {
            return std::ptr::null_mut::<Self>();
        }
        let mdstr: *const i8 = Self::__make_mdstring(__mode);
        if mdstr.is_null() {
            return std::ptr::null_mut::<Self>();
        }
        Self::__adopt_file(this, Self::__fopen(__s, mdstr), __mode)
    }

    #[inline]
    pub unsafe fn open_string(this: *mut Self, __s: *const basic_string<i8>, __mode: u32) -> *mut Self {
        Self::open(this, <basic_string<i8>>::c_str(__s), __mode)
    }

    pub unsafe fn close(this: *mut Self) -> *mut Self {
        let mut rt_: *mut Self = std::ptr::null_mut::<Self>();
        if !(*this).__file.is_null() {
            rt_ = this;
            rt::scoped!(UniquePtrIOFILE, h = UniquePtrIOFILE::with_p_move((*this).__file, Some(fclose_plain)));
            if ((**(this as *const *const BasicFilebufVtable)).sync)(this) != 0 {
                rt_ = std::ptr::null_mut::<Self>();
            }
            if fclose(UniquePtrIOFILE::release(&raw mut h)) != 0 {
                rt_ = std::ptr::null_mut::<Self>();
            }
            (*this).__file = std::ptr::null_mut::<IOFILE>();
            // Reset the get and the put areas without getting rid of the underlying buffers,
            // which might have been configured by the user. Make sure to keep the buffers
            // since the user may re-open the stream.
            basic_streambuf::setg(
                this as *mut basic_streambuf,
                std::ptr::null_mut::<i8>(),
                std::ptr::null_mut::<i8>(),
                std::ptr::null_mut::<i8>(),
            );
            basic_streambuf::setp(this as *mut basic_streambuf, std::ptr::null_mut::<i8>(), std::ptr::null_mut::<i8>());
            (*this).__cm = 32;
        }
        rt_
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BasicFilebufVtable {
    pub destroy: unsafe extern "C" fn(*mut basic_filebuf),
    pub delete: unsafe extern "C" fn(*mut basic_filebuf),
    pub imbue: unsafe extern "C" fn(*mut basic_filebuf, *const locale),
    pub setbuf: unsafe extern "C" fn(*mut basic_filebuf, *mut i8, isize) -> *mut basic_streambuf,
    pub seekoff: unsafe extern "C" fn(*mut basic_filebuf, i64, ios_base_seekdir, u32) -> fpos,
    pub seekpos: unsafe extern "C" fn(*mut basic_filebuf, fpos, u32) -> fpos,
    pub sync: unsafe extern "C" fn(*mut basic_filebuf) -> i32,
    pub showmanyc: unsafe extern "C" fn(*mut basic_filebuf) -> isize,
    pub xsgetn: unsafe extern "C" fn(*mut basic_filebuf, *mut i8, isize) -> isize,
    pub underflow: unsafe extern "C" fn(*mut basic_filebuf) -> i32,
    pub uflow: unsafe extern "C" fn(*mut basic_filebuf) -> i32,
    pub pbackfail: unsafe extern "C" fn(*mut basic_filebuf, i32) -> i32,
    pub xsputn: unsafe extern "C" fn(*mut basic_filebuf, *const i8, isize) -> isize,
    pub overflow: unsafe extern "C" fn(*mut basic_filebuf, i32) -> i32,
}

impl rt::Destroy for basic_filebuf {
    #[inline(always)]
    unsafe fn destroy(this: *mut basic_filebuf) { basic_filebuf::destroy(this) }
}

// basic_ifstream

#[repr(C)]
#[derive(Clone, Copy)]
pub struct basic_ifstream {
    pub vptr: *const rt::Table,
    pub __gc: isize,
    pub __sb: basic_filebuf,
    pub base: basic_ios,
}

impl basic_ifstream {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        Self::destroy_base(this, basic_ifstream_vtt.p() as *const *const rt::Table);
        basic_ios::destroy((this as *mut u8).add(offset_of!(Self, base)) as *mut basic_ios);
    }

    #[inline]
    pub unsafe fn destroy_base(this: *mut Self, vtt: *const *const rt::Table) {
        (*this).vptr = *vtt;
        *(rt::virtual_base::<Self, u8>(this, -3) as *mut *const rt::Table) = *vtt.add(3);
        basic_filebuf::destroy(&raw mut (*this).__sb);
        basic_istream::destroy_base(this as *mut basic_istream, vtt.add(1));
    }

    #[inline]
    pub unsafe fn construct_with_s(this: *mut Self, __s: *const i8, __mode: u32) {
        basic_ios::construct((this as *mut u8).add(offset_of!(Self, base)) as *mut basic_ios);

        Self::construct_base(this, basic_ifstream_vtt.p() as *const *const rt::Table, __s, __mode);
    }

    #[inline]
    pub unsafe fn construct_base(this: *mut Self, vtt: *const *const rt::Table, __s: *const i8, __mode: u32) {
        (*this).vptr = *vtt;
        *(rt::virtual_base::<Self, u8>(this, -3) as *mut *const rt::Table) = *vtt.add(3);
        basic_istream::construct_base(
            this as *mut basic_istream,
            vtt.add(1),
            &raw mut (*this).__sb as *mut basic_streambuf,
        );

        (*this).vptr = *vtt;
        *(rt::virtual_base::<Self, u8>(this, -3) as *mut *const rt::Table) = *vtt.add(3);
        basic_filebuf::construct(&raw mut (*this).__sb);

        if basic_filebuf::open(&raw mut (*this).__sb, __s, __mode | ios_base::IN).is_null() {
            basic_ios::setstate(rt::virtual_base::<Self, basic_ios>(this, -3), ios_base::FAILBIT);
        }
    }

    /// extension
    #[inline]
    pub unsafe fn construct_with_s_string(this: *mut Self, __s: *const basic_string<i8>, __mode: u32) {
        basic_ios::construct((this as *mut u8).add(offset_of!(Self, base)) as *mut basic_ios);

        Self::construct_base_string(this, basic_ifstream_vtt.p() as *const *const rt::Table, __s, __mode);
    }

    #[inline]
    pub unsafe fn construct_base_string(
        this: *mut Self,
        vtt: *const *const rt::Table,
        __s: *const basic_string<i8>,
        __mode: u32,
    ) {
        (*this).vptr = *vtt;
        *(rt::virtual_base::<Self, u8>(this, -3) as *mut *const rt::Table) = *vtt.add(3);
        basic_istream::construct_base(
            this as *mut basic_istream,
            vtt.add(1),
            &raw mut (*this).__sb as *mut basic_streambuf,
        );

        (*this).vptr = *vtt;
        *(rt::virtual_base::<Self, u8>(this, -3) as *mut *const rt::Table) = *vtt.add(3);
        basic_filebuf::construct(&raw mut (*this).__sb);

        if basic_filebuf::open_string(&raw mut (*this).__sb, __s, __mode | ios_base::IN).is_null() {
            basic_ios::setstate(rt::virtual_base::<Self, basic_ios>(this, -3), ios_base::FAILBIT);
        }
    }

    #[inline]
    pub unsafe fn close(this: *mut Self) {
        if basic_filebuf::close(&raw mut (*this).__sb).is_null() {
            basic_ios::setstate(rt::virtual_base::<Self, basic_ios>(this, -3), ios_base::FAILBIT);
        }
    }
}

impl rt::Destroy for basic_ifstream {
    #[inline(always)]
    unsafe fn destroy(this: *mut basic_ifstream) { basic_ifstream::destroy(this) }
}

// basic_ofstream

#[repr(C)]
#[derive(Clone, Copy)]
pub struct basic_ofstream {
    pub vptr: *const rt::Table,
    pub __sb: basic_filebuf,
    pub base: basic_ios,
}

impl basic_ofstream {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        Self::destroy_base(this, basic_ofstream_vtt.p() as *const *const rt::Table);
        basic_ios::destroy((this as *mut u8).add(offset_of!(Self, base)) as *mut basic_ios);
    }

    #[inline]
    pub unsafe fn destroy_base(this: *mut Self, vtt: *const *const rt::Table) {
        (*this).vptr = *vtt;
        *(rt::virtual_base::<Self, u8>(this, -3) as *mut *const rt::Table) = *vtt.add(3);
        basic_filebuf::destroy(&raw mut (*this).__sb);
        basic_ostream::destroy_base(this as *mut basic_ostream, vtt.add(1));
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        basic_ios::construct((this as *mut u8).add(offset_of!(Self, base)) as *mut basic_ios);

        Self::construct_base(this, basic_ofstream_vtt.p() as *const *const rt::Table);
    }

    #[inline]
    pub unsafe fn construct_base(this: *mut Self, vtt: *const *const rt::Table) {
        (*this).vptr = *vtt;
        *(rt::virtual_base::<Self, u8>(this, -3) as *mut *const rt::Table) = *vtt.add(3);
        basic_ostream::construct_base_with_sb(
            this as *mut basic_ostream,
            vtt.add(1),
            &raw mut (*this).__sb as *mut basic_streambuf,
        );

        (*this).vptr = *vtt;
        *(rt::virtual_base::<Self, u8>(this, -3) as *mut *const rt::Table) = *vtt.add(3);
        basic_filebuf::construct(&raw mut (*this).__sb);
    }

    #[inline]
    pub unsafe fn construct_with_s(this: *mut Self, __s: *const i8, __mode: u32) {
        basic_ios::construct((this as *mut u8).add(offset_of!(Self, base)) as *mut basic_ios);
        Self::construct_base_with_s(this, basic_ofstream_vtt.p() as *const *const rt::Table, __s, __mode);
    }

    #[inline]
    pub unsafe fn construct_base_with_s(this: *mut Self, vtt: *const *const rt::Table, __s: *const i8, __mode: u32) {
        (*this).vptr = *vtt;
        *(rt::virtual_base::<Self, u8>(this, -3) as *mut *const rt::Table) = *vtt.add(3);
        basic_ostream::construct_base_with_sb(
            this as *mut basic_ostream,
            vtt.add(1),
            &raw mut (*this).__sb as *mut basic_streambuf,
        );
        (*this).vptr = *vtt;
        *(rt::virtual_base::<Self, u8>(this, -3) as *mut *const rt::Table) = *vtt.add(3);
        basic_filebuf::construct(&raw mut (*this).__sb);
        if basic_filebuf::open(&raw mut (*this).__sb, __s, __mode | ios_base::OUT).is_null() {
            basic_ios::setstate(rt::virtual_base::<Self, basic_ios>(this, -3), ios_base::FAILBIT);
        }
    }

    pub unsafe fn open_str(this: *mut Self, __s: *const i8, __mode: u32) {
        if !basic_filebuf::open(&raw mut (*this).__sb, __s, __mode | ios_base::OUT).is_null() {
            basic_ios::clear(rt::virtual_base::<Self, basic_ios>(this, -3), ios_base::GOODBIT);
        } else {
            basic_ios::setstate(rt::virtual_base::<Self, basic_ios>(this, -3), ios_base::FAILBIT);
        }
    }

    pub unsafe fn open_string(this: *mut Self, __s: *const basic_string<i8>, __mode: u32) {
        if !basic_filebuf::open_string(&raw mut (*this).__sb, __s, __mode | ios_base::OUT).is_null() {
            basic_ios::clear(rt::virtual_base::<Self, basic_ios>(this, -3), ios_base::GOODBIT);
        } else {
            basic_ios::setstate(rt::virtual_base::<Self, basic_ios>(this, -3), ios_base::FAILBIT);
        }
    }

    #[inline]
    pub unsafe fn close(this: *mut Self) {
        if basic_filebuf::close(&raw mut (*this).__sb).is_null() {
            basic_ios::setstate(rt::virtual_base::<Self, basic_ios>(this, -3), ios_base::FAILBIT);
        }
    }
}

impl Destroy<(), (), (), 0, 0, 0> for basic_ofstream {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { basic_ofstream::destroy(this) }
}

impl rt::Destroy for basic_ofstream {
    #[inline(always)]
    unsafe fn destroy(this: *mut basic_ofstream) { basic_ofstream::destroy(this) }
}
