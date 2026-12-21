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

use std::ptr;
use crate::copies::lib::istream::istream;
use crate::imports::{basic_filebuf_vtable, basic_ifstream_vtt, basic_ofstream_vtt, fclose, fopen64, fseek, setbuf};
use crate::lib::ios::{ios, ios_base, ios_base_seekdir, streampos};
use crate::lib::locale_dir::{codecvt, has_facet, locale, use_facet_codecvt};
use crate::lib::memory::unique_ptr_2;
use crate::lib::ostream::ostream;
use crate::lib::stdio::fclose_plain;
use crate::lib::streambuf::streambuf;
use crate::lib::string::string;
use crate::lib::x86_64_linux_gnu::bits::types::mbstate_t::__mbstate_t;
use crate::lib::x86_64_linux_gnu::bits::types::struct_FILE::IOFILE;
use rt::offset_of;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct filebuf {
    pub base: streambuf,
    pub __extbuf: Ptr<i8>,
    pub __extbufnext: Ptr<i8>,
    pub __extbufend: Ptr<i8>,
    pub __extbuf_min: [i8; 8],
    pub __ebs: usize,
    pub __intbuf: Ptr<i8>,
    pub __ibs: usize,
    pub __file: Ptr<IOFILE>,
    pub __cv: Ptr<codecvt>,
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

rt::derives!(filebuf, base: streambuf);

impl filebuf {
    /// Update the buffer so that __file is considered to be the underlying file and is opened as __mode. This is used in
    /// the open family of functions as well as various iostreams in sync_with_stdio(false) mode.
    #[inline]
    pub unsafe fn __adopt_file(&self, __file: Ptr<IOFILE>, __mode: u32) -> Ptr<Self> {
        self.m().__file = __file;
        if self.__file.is_null() {
            return Ptr::null();
        }
        self.m().__om = __mode;
        if self.__cm == (32 | 2) {
            setbuf(self.__file.raw(), ptr::null_mut());
            self.m().__cm = 0;
        }
        if (__mode & ios_base::ATE) != 0 {
            self.m().__cm = 0;
            if fseek(self.__file.raw(), 0, 2) != 0 {
                fclose(self.__file.raw());
                self.m().__file = Ptr::null();
                return Ptr::null();
            }
        }
        self.p()
    }

    /// 27.9.1.2 Constructors/destructor:
    pub unsafe fn construct(&self) {
        streambuf::construct(self);

        self.m().vptr = basic_filebuf_vtable.p().cast::<usize>().add(2).cast();
        self.m().__extbuf = Ptr::null();
        self.m().__extbufnext = Ptr::null();
        self.m().__extbufend = Ptr::null();
        self.m().__ebs = 0;
        self.m().__intbuf = Ptr::null();
        self.m().__ibs = 0;
        self.m().__file = Ptr::null();
        self.m().__cv = Ptr::null();
        self.m().__st = rt::zeroed!(__mbstate_t);
        self.m().__st_last = rt::zeroed!(__mbstate_t);
        self.m().__om = 0;
        self.m().__cm = 32;
        self.m().__owns_eb = false;
        self.m().__owns_ib = false;
        self.m().__always_noconv = false;
        if {
            rt::temp!(t, locale);
            has_facet({
                self.getloc(t.p());
                t.live()
            })
        } {
            {
                rt::temp!(t, locale);
                self.m().__cv = use_facet_codecvt({
                    self.getloc(t.p());
                    t.live()
                });
            }
            self.m().__always_noconv = self.__cv.always_noconv();
        }
        ((*self.p().cast::<Ptr<FilebufVtable>>()).setbuf)(self.p().raw(), ptr::null_mut(), 4096);
    }

    pub unsafe fn destroy(&self) {
        self.m().vptr = basic_filebuf_vtable.p().cast::<usize>().add(2).cast();
        'tried: {
            'caught: {
                rt::tried!();
                self.close();
                break 'tried;
            }
            if let Some(caught) = rt::caught_any() {}
        }
        if self.__owns_eb {
            if !self.__extbuf.is_null() {
                rt::operator_delete_array(self.__extbuf.cast::<rt::c_void>());
            }
        }
        if self.__owns_ib {
            if !self.__intbuf.is_null() {
                rt::operator_delete_array(self.__intbuf.cast::<rt::c_void>());
            }
        }
        streambuf::destroy(self);
    }

    // Configures the fopen close-on-exec mode character, if any. This string will
    // be appended to any mode string used by fstream for fopen/fdopen.
    //
    // Not all platforms support this, but it helps avoid fd-leaks on platforms that
    // do.

    #[inline]
    pub unsafe fn __make_mdstring(__mode: u32) -> Ptr<i8> {
        match __mode & !ios_base::ATE {
            ios_base::OUT | 48 => c"w".p(),
            17 | ios_base::APP => c"a".p(),
            ios_base::IN => c"r".p(),
            24 => c"r+".p(),
            56 => c"w+".p(),
            25 | 9 => c"a+".p(),
            20 | 52 => c"wb".p(),
            21 | 5 => c"ab".p(),
            12 => c"rb".p(),
            28 => c"r+b".p(),
            60 => c"w+b".p(),
            29 | 13 => c"a+b".p(),
            _ => Ptr::null(),
        }
    }

    pub unsafe fn __fopen(__name: Ptr<i8>, __mode: Ptr<i8>) -> Ptr<IOFILE> {
        Ptr::new(fopen64(__name.raw(), __mode.raw()))
    }

    pub unsafe fn open(&self, __s: Ptr<i8>, __mode: u32) -> Ptr<Self> {
        if !self.__file.is_null() {
            return Ptr::null();
        }
        let mdstr: Ptr<i8> = Self::__make_mdstring(__mode);
        if mdstr.is_null() {
            return Ptr::null();
        }
        self.__adopt_file(Self::__fopen(__s, mdstr), __mode)
    }

    #[inline]
    pub unsafe fn open_string(&self, __s: Ptr<string>, __mode: u32) -> Ptr<Self> { self.open(__s.c_str(), __mode) }

    pub unsafe fn close(&self) -> Ptr<Self> {
        let mut rt_: Ptr<Self> = Ptr::null();
        if !self.__file.is_null() {
            rt_ = self.p();
            rt::scoped!(unique_ptr_2<IOFILE, Option<unsafe fn(*mut IOFILE) -> i32>>, h = <unique_ptr_2<IOFILE, Option<unsafe fn(*mut IOFILE) -> i32>>>::with_ptr_move(self.__file, Some(fclose_plain)));
            if ((*self.p().cast::<Ptr<FilebufVtable>>()).sync)(self.p().raw()) != 0 {
                rt_ = Ptr::null();
            }
            if fclose(h.release().raw()) != 0 {
                rt_ = Ptr::null();
            }
            self.m().__file = Ptr::null();
            // Reset the get and the put areas without getting rid of the underlying buffers,
            // which might have been configured by the user. Make sure to keep the buffers
            // since the user may re-open the stream.
            self.setg(Ptr::null(), Ptr::null(), Ptr::null());
            self.setp(Ptr::null(), Ptr::null());
            self.m().__cm = 32;
        }
        rt_
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FilebufVtable {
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
    unsafe fn destroy(this: *mut filebuf) { filebuf::destroy(&*this) }
}

// basic_ifstream

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ifstream {
    pub vptr: Ptr<rt::Table>,
    pub __gc: isize,
    pub __sb: filebuf,
    pub base: ios,
}

rt::derives!(ifstream, base: ios);

impl ifstream {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.destroy_base(basic_ifstream_vtt.p().cast());
        self.p().cast::<u8>().add(offset_of!(Self, base)).cast::<ios>().destroy();
    }

    #[inline]
    pub unsafe fn destroy_base(&self, vtt: Ptr<Ptr<rt::Table>>) {
        self.m().vptr = *vtt;
        *rt::virtual_base::<Self, u8>(self.p(), -3).cast::<Ptr<rt::Table>>().m() = *vtt.add(3);
        self.__sb.destroy();
        self.p().cast::<istream>().destroy_base(vtt.add(1));
    }

    #[inline]
    pub unsafe fn construct_with_value(&self, __s: Ptr<i8>, __mode: u32) {
        self.p().cast::<u8>().add(offset_of!(Self, base)).cast::<ios>().construct();

        self.construct_base(basic_ifstream_vtt.p().cast(), __s, __mode);
    }

    #[inline]
    pub unsafe fn construct_base(&self, vtt: Ptr<Ptr<rt::Table>>, __s: Ptr<i8>, __mode: u32) {
        self.m().vptr = *vtt;
        *rt::virtual_base::<Self, u8>(self.p(), -3).cast::<Ptr<rt::Table>>().m() = *vtt.add(3);
        self.p().cast::<istream>().construct_base(vtt.add(1), self.__sb.p().cast());

        self.m().vptr = *vtt;
        *rt::virtual_base::<Self, u8>(self.p(), -3).cast::<Ptr<rt::Table>>().m() = *vtt.add(3);
        self.__sb.construct();

        if self.__sb.open(__s, __mode | ios_base::IN).is_null() {
            rt::virtual_base::<Self, ios>(self.p(), -3).setstate(ios_base::FAILBIT);
        }
    }

    /// extension
    #[inline]
    pub unsafe fn construct_with_value_string(&self, __s: Ptr<string>, __mode: u32) {
        self.p().cast::<u8>().add(offset_of!(Self, base)).cast::<ios>().construct();

        self.construct_base_string(basic_ifstream_vtt.p().cast(), __s, __mode);
    }

    #[inline]
    pub unsafe fn construct_base_string(&self, vtt: Ptr<Ptr<rt::Table>>, __s: Ptr<string>, __mode: u32) {
        self.m().vptr = *vtt;
        *rt::virtual_base::<Self, u8>(self.p(), -3).cast::<Ptr<rt::Table>>().m() = *vtt.add(3);
        self.p().cast::<istream>().construct_base(vtt.add(1), self.__sb.p().cast());

        self.m().vptr = *vtt;
        *rt::virtual_base::<Self, u8>(self.p(), -3).cast::<Ptr<rt::Table>>().m() = *vtt.add(3);
        self.__sb.construct();

        if self.__sb.open_string(__s, __mode | ios_base::IN).is_null() {
            rt::virtual_base::<Self, ios>(self.p(), -3).setstate(ios_base::FAILBIT);
        }
    }

    #[inline]
    pub unsafe fn close(&self) {
        if self.__sb.close().is_null() {
            rt::virtual_base::<Self, ios>(self.p(), -3).setstate(ios_base::FAILBIT);
        }
    }
}

impl rt::Destroy for ifstream {
    #[inline(always)]
    unsafe fn destroy(this: *mut ifstream) { ifstream::destroy(&*this) }
}

// basic_ofstream

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ofstream {
    pub vptr: Ptr<rt::Table>,
    pub __sb: filebuf,
    pub base: ios,
}

rt::derives!(ofstream, base: ios);

impl ofstream {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.destroy_base(basic_ofstream_vtt.p().cast());
        self.p().cast::<u8>().add(offset_of!(Self, base)).cast::<ios>().destroy();
    }

    #[inline]
    pub unsafe fn destroy_base(&self, vtt: Ptr<Ptr<rt::Table>>) {
        self.m().vptr = *vtt;
        *rt::virtual_base::<Self, u8>(self.p(), -3).cast::<Ptr<rt::Table>>().m() = *vtt.add(3);
        self.__sb.destroy();
        self.p().cast::<ostream>().destroy_base(vtt.add(1));
    }

    #[inline]
    pub unsafe fn construct(&self) {
        self.p().cast::<u8>().add(offset_of!(Self, base)).cast::<ios>().construct();

        self.construct_base(basic_ofstream_vtt.p().cast());
    }

    #[inline]
    pub unsafe fn construct_base(&self, vtt: Ptr<Ptr<rt::Table>>) {
        self.m().vptr = *vtt;
        *rt::virtual_base::<Self, u8>(self.p(), -3).cast::<Ptr<rt::Table>>().m() = *vtt.add(3);
        self.p().cast::<ostream>().construct_base_with_sb(vtt.add(1), self.__sb.p().cast());

        self.m().vptr = *vtt;
        *rt::virtual_base::<Self, u8>(self.p(), -3).cast::<Ptr<rt::Table>>().m() = *vtt.add(3);
        self.__sb.construct();
    }

    #[inline]
    pub unsafe fn construct_with_c_str(&self, __s: Ptr<i8>, __mode: u32) {
        self.p().cast::<u8>().add(offset_of!(Self, base)).cast::<ios>().construct();
        self.construct_base_with_c_str(basic_ofstream_vtt.p().cast(), __s, __mode);
    }

    #[inline]
    pub unsafe fn construct_base_with_c_str(&self, vtt: Ptr<Ptr<rt::Table>>, __s: Ptr<i8>, __mode: u32) {
        self.m().vptr = *vtt;
        *rt::virtual_base::<Self, u8>(self.p(), -3).cast::<Ptr<rt::Table>>().m() = *vtt.add(3);
        self.p().cast::<ostream>().construct_base_with_sb(vtt.add(1), self.__sb.p().cast());
        self.m().vptr = *vtt;
        *rt::virtual_base::<Self, u8>(self.p(), -3).cast::<Ptr<rt::Table>>().m() = *vtt.add(3);
        self.__sb.construct();
        if self.__sb.open(__s, __mode | ios_base::OUT).is_null() {
            rt::virtual_base::<Self, ios>(self.p(), -3).setstate(ios_base::FAILBIT);
        }
    }

    pub unsafe fn open_str(&self, __s: Ptr<i8>, __mode: u32) {
        if !self.__sb.open(__s, __mode | ios_base::OUT).is_null() {
            rt::virtual_base::<Self, ios>(self.p(), -3).clear(ios_base::GOODBIT);
        } else {
            rt::virtual_base::<Self, ios>(self.p(), -3).setstate(ios_base::FAILBIT);
        }
    }

    pub unsafe fn open_string(&self, __s: Ptr<string>, __mode: u32) {
        if !self.__sb.open_string(__s, __mode | ios_base::OUT).is_null() {
            rt::virtual_base::<Self, ios>(self.p(), -3).clear(ios_base::GOODBIT);
        } else {
            rt::virtual_base::<Self, ios>(self.p(), -3).setstate(ios_base::FAILBIT);
        }
    }

    #[inline]
    pub unsafe fn close(&self) {
        if self.__sb.close().is_null() {
            rt::virtual_base::<Self, ios>(self.p(), -3).setstate(ios_base::FAILBIT);
        }
    }
}

impl rt::Destroy for ofstream {
    #[inline(always)]
    unsafe fn destroy(this: *mut ofstream) { ofstream::destroy(&*this) }
}
