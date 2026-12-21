// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/utils/ostreams.cc, src/utils/ostreams.h

use crate::imports::{fflush, fputc, fwrite, stderr, stdout};
use crate::lib::ios::{IosVtable, ios, ios_base_seekdir, streampos};
use crate::lib::iterator::__wrap_iter;
use crate::lib::locale_dir::locale;
use crate::lib::ostream::{OstreamVtable, ostream, print_str};
use crate::lib::streambuf::streambuf;
use crate::lib::x86_64_linux_gnu::bits::types::struct_FILE::IOFILE;
use crate::src::base::container_utils::{Begin, End};
use crate::src::base::lazy_instance::LeakyObject;
use crate::src::base::platform::mutex::{RecursiveMutex, RecursiveMutexGuard};
use crate::src::common::globals::SYSTEM_POINTER_HEX_DIGITS;
use crate::src::compiler::turboshaft::representations::{RegisterRepresentation, print_maybe_register_representation};
use crate::src::objects::string::String;
use crate::src::wasm::baseline::liftoff_assembler;
use crate::src::wasm::baseline::liftoff_varstate::LiftoffVarState;
use rt::{Place as _, Ptr, Text as _, offset_of};
use std::ptr;
#[cfg(feature = "unittests")]
use crate::test_::unittests::copies::src::utils::ostreams::{print_float32, print_i32, print_simd128};
#[cfg(not(feature = "libv8.so"))]
use crate::src::base::string_format::OpShl;
#[cfg(not(feature = "libv8.so"))]
use crate::src::common::simd128::Simd128;
#[cfg(not(feature = "libv8.so"))]
use crate::src::utils::boxed_float::Float32;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OFStreamBase {
    pub base: streambuf,
    pub f: Ptr<IOFILE>,
}

rt::derives!(OFStreamBase, base: streambuf);

impl OFStreamBase {
    #[inline]
    pub unsafe fn destroy(&self) { streambuf::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OFStreamBaseVtable {
    pub destroy: unsafe extern "C" fn(*mut OFStreamBase),
    pub delete: unsafe extern "C" fn(*mut OFStreamBase),
    pub imbue: unsafe extern "C" fn(*mut OFStreamBase, *const locale),
    pub setbuf: unsafe extern "C" fn(*mut OFStreamBase, *mut i8, isize) -> *mut streambuf,
    pub seekoff: unsafe extern "C" fn(*mut OFStreamBase, i64, ios_base_seekdir, u32) -> streampos,
    pub seekpos: unsafe extern "C" fn(*mut OFStreamBase, streampos, u32) -> streampos,
    pub sync: unsafe extern "C" fn(*mut OFStreamBase) -> i32,
    pub showmanyc: unsafe extern "C" fn(*mut OFStreamBase) -> isize,
    pub xsgetn: unsafe extern "C" fn(*mut OFStreamBase, *mut i8, isize) -> isize,
    pub underflow: unsafe extern "C" fn(*mut OFStreamBase) -> i32,
    pub uflow: unsafe extern "C" fn(*mut OFStreamBase) -> i32,
    pub pbackfail: unsafe extern "C" fn(*mut OFStreamBase, i32) -> i32,
    pub xsputn: unsafe extern "C" fn(*mut OFStreamBase, *const i8, isize) -> isize,
    pub overflow: unsafe extern "C" fn(*mut OFStreamBase, i32) -> i32,
}

unsafe extern "C" fn of_stream_base_vtable_destroy(p0: *mut OFStreamBase) { (*p0).destroy() }
unsafe extern "C" fn of_stream_base_vtable_delete(p0: *mut OFStreamBase) {
    (*p0).destroy();
    rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
}
unsafe extern "C" fn of_stream_base_vtable_imbue(p0: *mut OFStreamBase, p1: *const locale) {
    Ptr::new(p0 as *mut streambuf).imbue(Ptr::new(p1))
}
unsafe extern "C" fn of_stream_base_vtable_setbuf(p0: *mut OFStreamBase, p1: *mut i8, p2: isize) -> *mut streambuf {
    let p_ = Ptr::new(p0 as *mut streambuf).setbuf(Ptr::new(p1), p2);
    p_.raw()
}
unsafe extern "C" fn of_stream_base_vtable_seekoff(
    p0: *mut OFStreamBase,
    p1: i64,
    p2: ios_base_seekdir,
    p3: u32,
) -> streampos {
    Ptr::new(p0 as *mut streambuf).seekoff(p1, p2, p3)
}
unsafe extern "C" fn of_stream_base_vtable_seekpos(p0: *mut OFStreamBase, p1: streampos, p2: u32) -> streampos {
    Ptr::new(p0 as *mut streambuf).seekpos(p1, p2)
}
unsafe extern "C" fn of_stream_base_vtable_sync(p0: *mut OFStreamBase) -> i32 { (*p0).sync() }
unsafe extern "C" fn of_stream_base_vtable_showmanyc(p0: *mut OFStreamBase) -> isize {
    Ptr::new(p0 as *mut streambuf).showmanyc()
}
unsafe extern "C" fn of_stream_base_vtable_xsgetn(p0: *mut OFStreamBase, p1: *mut i8, p2: isize) -> isize {
    Ptr::new(p0 as *mut streambuf).xsgetn(Ptr::new(p1), p2)
}
unsafe extern "C" fn of_stream_base_vtable_underflow(p0: *mut OFStreamBase) -> i32 {
    Ptr::new(p0 as *mut streambuf).underflow()
}
unsafe extern "C" fn of_stream_base_vtable_uflow(p0: *mut OFStreamBase) -> i32 {
    Ptr::new(p0 as *mut streambuf).uflow()
}
unsafe extern "C" fn of_stream_base_vtable_pbackfail(p0: *mut OFStreamBase, p1: i32) -> i32 {
    Ptr::new(p0 as *mut streambuf).pbackfail(p1)
}
unsafe extern "C" fn of_stream_base_vtable_xsputn(p0: *mut OFStreamBase, p1: *const i8, p2: isize) -> isize {
    (*p0).xsputn(Ptr::new(p1), p2)
}
unsafe extern "C" fn of_stream_base_vtable_overflow(p0: *mut OFStreamBase, p1: i32) -> i32 { (*p0).overflow(p1) }
pub static OF_STREAM_BASE_VTABLE: rt::Const<(rt::VTable<OFStreamBaseVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: OFStreamBaseVtable {
        destroy: of_stream_base_vtable_destroy,
        delete: of_stream_base_vtable_delete,
        imbue: of_stream_base_vtable_imbue,
        setbuf: of_stream_base_vtable_setbuf,
        seekoff: of_stream_base_vtable_seekoff,
        seekpos: of_stream_base_vtable_seekpos,
        sync: of_stream_base_vtable_sync,
        showmanyc: of_stream_base_vtable_showmanyc,
        xsgetn: of_stream_base_vtable_xsgetn,
        underflow: of_stream_base_vtable_underflow,
        uflow: of_stream_base_vtable_uflow,
        pbackfail: of_stream_base_vtable_pbackfail,
        xsputn: of_stream_base_vtable_xsputn,
        overflow: of_stream_base_vtable_overflow,
    },
},));

/// Output buffer and stream writing into debugger's command window.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DbgStreamBuf {
    pub base: streambuf,
    pub data: [i8; 256],
}

rt::derives!(DbgStreamBuf, base: streambuf);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DbgStreamBufVtable {
    pub destroy: unsafe extern "C" fn(*mut DbgStreamBuf),
    pub delete: unsafe extern "C" fn(*mut DbgStreamBuf),
    pub imbue: unsafe extern "C" fn(*mut DbgStreamBuf, *const locale),
    pub setbuf: unsafe extern "C" fn(*mut DbgStreamBuf, *mut i8, isize) -> *mut streambuf,
    pub seekoff: unsafe extern "C" fn(*mut DbgStreamBuf, i64, ios_base_seekdir, u32) -> streampos,
    pub seekpos: unsafe extern "C" fn(*mut DbgStreamBuf, streampos, u32) -> streampos,
    pub sync: unsafe extern "C" fn(*mut DbgStreamBuf) -> i32,
    pub showmanyc: unsafe extern "C" fn(*mut DbgStreamBuf) -> isize,
    pub xsgetn: unsafe extern "C" fn(*mut DbgStreamBuf, *mut i8, isize) -> isize,
    pub underflow: unsafe extern "C" fn(*mut DbgStreamBuf) -> i32,
    pub uflow: unsafe extern "C" fn(*mut DbgStreamBuf) -> i32,
    pub pbackfail: unsafe extern "C" fn(*mut DbgStreamBuf, i32) -> i32,
    pub xsputn: unsafe extern "C" fn(*mut DbgStreamBuf, *const i8, isize) -> isize,
    pub overflow: unsafe extern "C" fn(*mut DbgStreamBuf, i32) -> i32,
}

unsafe extern "C" fn dbg_stream_buf_vtable_destroy(p0: *mut DbgStreamBuf) { (*p0).destroy() }
unsafe extern "C" fn dbg_stream_buf_vtable_delete(p0: *mut DbgStreamBuf) {
    (*p0).destroy();
    rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
}
unsafe extern "C" fn dbg_stream_buf_vtable_imbue(p0: *mut DbgStreamBuf, p1: *const locale) {
    Ptr::new(p0 as *mut streambuf).imbue(Ptr::new(p1))
}
unsafe extern "C" fn dbg_stream_buf_vtable_setbuf(p0: *mut DbgStreamBuf, p1: *mut i8, p2: isize) -> *mut streambuf {
    let p_ = Ptr::new(p0 as *mut streambuf).setbuf(Ptr::new(p1), p2);
    p_.raw()
}
unsafe extern "C" fn dbg_stream_buf_vtable_seekoff(
    p0: *mut DbgStreamBuf,
    p1: i64,
    p2: ios_base_seekdir,
    p3: u32,
) -> streampos {
    Ptr::new(p0 as *mut streambuf).seekoff(p1, p2, p3)
}
unsafe extern "C" fn dbg_stream_buf_vtable_seekpos(p0: *mut DbgStreamBuf, p1: streampos, p2: u32) -> streampos {
    Ptr::new(p0 as *mut streambuf).seekpos(p1, p2)
}
unsafe extern "C" fn dbg_stream_buf_vtable_sync(p0: *mut DbgStreamBuf) -> i32 { (*p0).sync() }
unsafe extern "C" fn dbg_stream_buf_vtable_showmanyc(p0: *mut DbgStreamBuf) -> isize {
    Ptr::new(p0 as *mut streambuf).showmanyc()
}
unsafe extern "C" fn dbg_stream_buf_vtable_xsgetn(p0: *mut DbgStreamBuf, p1: *mut i8, p2: isize) -> isize {
    Ptr::new(p0 as *mut streambuf).xsgetn(Ptr::new(p1), p2)
}
unsafe extern "C" fn dbg_stream_buf_vtable_underflow(p0: *mut DbgStreamBuf) -> i32 {
    Ptr::new(p0 as *mut streambuf).underflow()
}
unsafe extern "C" fn dbg_stream_buf_vtable_uflow(p0: *mut DbgStreamBuf) -> i32 {
    Ptr::new(p0 as *mut streambuf).uflow()
}
unsafe extern "C" fn dbg_stream_buf_vtable_pbackfail(p0: *mut DbgStreamBuf, p1: i32) -> i32 {
    Ptr::new(p0 as *mut streambuf).pbackfail(p1)
}
unsafe extern "C" fn dbg_stream_buf_vtable_xsputn(p0: *mut DbgStreamBuf, p1: *const i8, p2: isize) -> isize {
    Ptr::new(p0 as *mut streambuf).xsputn(Ptr::new(p1), p2)
}
unsafe extern "C" fn dbg_stream_buf_vtable_overflow(p0: *mut DbgStreamBuf, p1: i32) -> i32 { (*p0).overflow(p1) }
pub static DBG_STREAM_BUF_VTABLE: rt::Const<(rt::VTable<DbgStreamBufVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: DbgStreamBufVtable {
        destroy: dbg_stream_buf_vtable_destroy,
        delete: dbg_stream_buf_vtable_delete,
        imbue: dbg_stream_buf_vtable_imbue,
        setbuf: dbg_stream_buf_vtable_setbuf,
        seekoff: dbg_stream_buf_vtable_seekoff,
        seekpos: dbg_stream_buf_vtable_seekpos,
        sync: dbg_stream_buf_vtable_sync,
        showmanyc: dbg_stream_buf_vtable_showmanyc,
        xsgetn: dbg_stream_buf_vtable_xsgetn,
        underflow: dbg_stream_buf_vtable_underflow,
        uflow: dbg_stream_buf_vtable_uflow,
        pbackfail: dbg_stream_buf_vtable_pbackfail,
        xsputn: dbg_stream_buf_vtable_xsputn,
        overflow: dbg_stream_buf_vtable_overflow,
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DbgStdoutStream {
    pub vptr: Ptr<rt::Table>,
    pub streambuf: DbgStreamBuf,
    pub base: ios,
}

rt::derives!(DbgStdoutStream, base: ios);

impl DbgStdoutStream {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.destroy_base(DBG_STDOUT_STREAM_VTT.p().cast());
        self.p().cast::<u8>().add(offset_of!(Self, base)).cast::<ios>().destroy();
    }

    #[inline]
    pub unsafe fn destroy_base(&self, vtt: Ptr<Ptr<rt::Table>>) {
        self.m().vptr = *vtt;
        *rt::virtual_base::<Self, u8>(self.p(), -3).cast::<Ptr<rt::Table>>().m() = *vtt.add(3);
        self.streambuf.destroy();
        self.p().cast::<ostream>().destroy_base(vtt.add(1));
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DbgStdoutStreamVtable {
    pub destroy: unsafe extern "C" fn(*mut DbgStdoutStream),
    pub delete: unsafe extern "C" fn(*mut DbgStdoutStream),
}

unsafe extern "C" fn dbg_stdout_stream_vtable_destroy(p0: *mut DbgStdoutStream) { (*p0).destroy() }
unsafe extern "C" fn dbg_stdout_stream_vtable_delete(p0: *mut DbgStdoutStream) {
    (*p0).destroy();
    rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
}
unsafe extern "C" fn dbg_stdout_stream_vtable_destroy_2(p0: *mut ios) {
    Ptr::new(p0 as *mut u8).sub(offset_of!(DbgStdoutStream, base)).cast::<DbgStdoutStream>().destroy()
}
unsafe extern "C" fn dbg_stdout_stream_vtable_delete_2(p0: *mut ios) {
    Ptr::new(p0 as *mut u8).sub(offset_of!(DbgStdoutStream, base)).cast::<DbgStdoutStream>().destroy();
    rt::operator_delete(Ptr::new(p0 as *mut u8).sub(offset_of!(DbgStdoutStream, base)).cast::<rt::c_void>());
}
pub static DBG_STDOUT_STREAM_VTABLE: rt::Const<(rt::VTableOf<DbgStdoutStreamVtable, 1>, rt::VTableOf<IosVtable, 1>)> =
    rt::Const::new((
        rt::VTableOf {
            offsets: [offset_of!(DbgStdoutStream, base) as isize],
            offset_to_top: 0,
            type_info: ptr::null(),
            slots: DbgStdoutStreamVtable {
                destroy: dbg_stdout_stream_vtable_destroy,
                delete: dbg_stdout_stream_vtable_delete,
            },
        },
        rt::VTableOf {
            offsets: [-(offset_of!(DbgStdoutStream, base) as isize)],
            offset_to_top: -(offset_of!(DbgStdoutStream, base) as isize),
            type_info: ptr::null(),
            slots: IosVtable { destroy: dbg_stdout_stream_vtable_destroy_2, delete: dbg_stdout_stream_vtable_delete_2 },
        },
    ));

unsafe extern "C" fn dbg_stdout_stream_vtt_destroy(p0: *mut ostream) { (*p0).destroy() }
unsafe extern "C" fn dbg_stdout_stream_vtt_delete(p0: *mut ostream) {
    (*p0).destroy();
    rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
}
unsafe extern "C" fn dbg_stdout_stream_vtt_destroy_2(p0: *mut ios) {
    Ptr::new(p0 as *mut u8).sub(328).cast::<ostream>().destroy()
}
unsafe extern "C" fn dbg_stdout_stream_vtt_delete_2(p0: *mut ios) {
    Ptr::new(p0 as *mut u8).sub(328).cast::<ostream>().destroy();
    rt::operator_delete(Ptr::new(p0 as *mut u8).sub(328).cast::<rt::c_void>());
}
static DBG_STDOUT_STREAM_VTT_TABLES: rt::Const<(rt::VTableOf<OstreamVtable, 1>, rt::VTableOf<IosVtable, 1>)> =
    rt::Const::new((
        rt::VTableOf {
            offsets: [328],
            offset_to_top: 0,
            type_info: ptr::null(),
            slots: OstreamVtable { destroy: dbg_stdout_stream_vtt_destroy, delete: dbg_stdout_stream_vtt_delete },
        },
        rt::VTableOf {
            offsets: [-328],
            offset_to_top: -328,
            type_info: ptr::null(),
            slots: IosVtable { destroy: dbg_stdout_stream_vtt_destroy_2, delete: dbg_stdout_stream_vtt_delete_2 },
        },
    ));
pub static DBG_STDOUT_STREAM_VTT: rt::Const<[Ptr<rt::Table>; 4]> = rt::Const::new([
    Ptr::new(rt::table!(DBG_STDOUT_STREAM_VTABLE)),
    Ptr::new(rt::table!(DBG_STDOUT_STREAM_VTT_TABLES)),
    Ptr::new(rt::table!(DBG_STDOUT_STREAM_VTT_TABLES, 1)),
    Ptr::new(rt::table!(DBG_STDOUT_STREAM_VTABLE, 1)),
]);

/// An output stream writing to a file.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct OFStream {
    pub vptr: Ptr<rt::Table>,
    pub buf: OFStreamBase,
    pub base: ios,
}

rt::derives!(OFStream, base: ios);

impl OFStream {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.destroy_base(OF_STREAM_VTT.p().cast());
        self.p().cast::<u8>().add(offset_of!(Self, base)).cast::<ios>().destroy();
    }

    #[inline]
    pub unsafe fn destroy_base(&self, vtt: Ptr<Ptr<rt::Table>>) {
        self.m().vptr = *vtt;
        *rt::virtual_base::<Self, u8>(self.p(), -3).cast::<Ptr<rt::Table>>().m() = *vtt.add(3);
        self.buf.destroy();
        self.p().cast::<ostream>().destroy_base(vtt.add(1));
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OFStreamVtable {
    pub destroy: unsafe extern "C" fn(*mut OFStream),
    pub delete: unsafe extern "C" fn(*mut OFStream),
}

impl rt::Destroy for OFStream {
    #[inline(always)]
    unsafe fn destroy(this: *mut OFStream) { OFStream::destroy(&*this) }
}

unsafe extern "C" fn of_stream_vtable_destroy(p0: *mut OFStream) { (*p0).destroy() }
unsafe extern "C" fn of_stream_vtable_delete(p0: *mut OFStream) {
    (*p0).destroy();
    rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
}
unsafe extern "C" fn of_stream_vtable_destroy_2(p0: *mut ios) {
    Ptr::new(p0 as *mut u8).sub(offset_of!(OFStream, base)).cast::<OFStream>().destroy()
}
unsafe extern "C" fn of_stream_vtable_delete_2(p0: *mut ios) {
    Ptr::new(p0 as *mut u8).sub(offset_of!(OFStream, base)).cast::<OFStream>().destroy();
    rt::operator_delete(Ptr::new(p0 as *mut u8).sub(offset_of!(OFStream, base)).cast::<rt::c_void>());
}
pub static OF_STREAM_VTABLE: rt::Const<(rt::VTableOf<OFStreamVtable, 1>, rt::VTableOf<IosVtable, 1>)> =
    rt::Const::new((
        rt::VTableOf {
            offsets: [offset_of!(OFStream, base) as isize],
            offset_to_top: 0,
            type_info: ptr::null(),
            slots: OFStreamVtable { destroy: of_stream_vtable_destroy, delete: of_stream_vtable_delete },
        },
        rt::VTableOf {
            offsets: [-(offset_of!(OFStream, base) as isize)],
            offset_to_top: -(offset_of!(OFStream, base) as isize),
            type_info: ptr::null(),
            slots: IosVtable { destroy: of_stream_vtable_destroy_2, delete: of_stream_vtable_delete_2 },
        },
    ));

unsafe extern "C" fn of_stream_vtt_destroy(p0: *mut ostream) { (*p0).destroy() }
unsafe extern "C" fn of_stream_vtt_delete(p0: *mut ostream) {
    (*p0).destroy();
    rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
}
unsafe extern "C" fn of_stream_vtt_destroy_2(p0: *mut ios) {
    Ptr::new(p0 as *mut u8).sub(80).cast::<ostream>().destroy()
}
unsafe extern "C" fn of_stream_vtt_delete_2(p0: *mut ios) {
    Ptr::new(p0 as *mut u8).sub(80).cast::<ostream>().destroy();
    rt::operator_delete(Ptr::new(p0 as *mut u8).sub(80).cast::<rt::c_void>());
}
static OF_STREAM_VTT_TABLES: rt::Const<(rt::VTableOf<OstreamVtable, 1>, rt::VTableOf<IosVtable, 1>)> =
    rt::Const::new((
        rt::VTableOf {
            offsets: [80],
            offset_to_top: 0,
            type_info: ptr::null(),
            slots: OstreamVtable { destroy: of_stream_vtt_destroy, delete: of_stream_vtt_delete },
        },
        rt::VTableOf {
            offsets: [-80],
            offset_to_top: -80,
            type_info: ptr::null(),
            slots: IosVtable { destroy: of_stream_vtt_destroy_2, delete: of_stream_vtt_delete_2 },
        },
    ));
pub static OF_STREAM_VTT: rt::Const<[Ptr<rt::Table>; 4]> = rt::Const::new([
    Ptr::new(rt::table!(OF_STREAM_VTABLE)),
    Ptr::new(rt::table!(OF_STREAM_VTT_TABLES)),
    Ptr::new(rt::table!(OF_STREAM_VTT_TABLES, 1)),
    Ptr::new(rt::table!(OF_STREAM_VTABLE, 1)),
]);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StdoutStream {
    pub vptr: Ptr<rt::Table>,
    pub buf: OFStreamBase,
    pub mutex_guard: RecursiveMutexGuard,
    pub base: ios,
}

rt::derives!(StdoutStream, base: ios);

impl StdoutStream {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.destroy_base(STDOUT_STREAM_VTT.p().cast());
        self.p().cast::<u8>().add(offset_of!(Self, base)).cast::<ios>().destroy();
    }

    #[inline]
    pub unsafe fn destroy_base(&self, vtt: Ptr<Ptr<rt::Table>>) {
        self.m().vptr = *vtt;
        *rt::virtual_base::<Self, u8>(self.p(), -3).cast::<Ptr<rt::Table>>().m() = *vtt.add(5);
        self.mutex_guard.destroy();
        self.p().cast::<OFStream>().destroy_base(vtt.add(1));
    }

    #[inline]
    pub unsafe fn construct(&self) {
        self.p().cast::<u8>().add(offset_of!(Self, base)).cast::<ios>().construct();
        self.construct_base(STDOUT_STREAM_VTT.p().cast());
    }

    #[inline]
    pub unsafe fn construct_base(&self, vtt: Ptr<Ptr<rt::Table>>) {
        self.p().cast::<OFStream>().construct_base(vtt.add(1), *stdout.p());
        self.m().vptr = *vtt;
        *rt::virtual_base::<Self, u8>(self.p(), -3).cast::<Ptr<rt::Table>>().m() = *vtt.add(5);
        self.m().mutex_guard = RecursiveMutexGuard::new(Self::get_stdout_mutex());
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StdoutStreamVtable {
    pub destroy: unsafe extern "C" fn(*mut StdoutStream),
    pub delete: unsafe extern "C" fn(*mut StdoutStream),
}

impl rt::Destroy for StdoutStream {
    #[inline(always)]
    unsafe fn destroy(this: *mut StdoutStream) { StdoutStream::destroy(&*this) }
}

unsafe extern "C" fn stdout_stream_vtt_destroy(p0: *mut OFStream) { (*p0).destroy() }
unsafe extern "C" fn stdout_stream_vtt_delete(p0: *mut OFStream) {
    (*p0).destroy();
    rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
}
unsafe extern "C" fn stdout_stream_vtt_destroy_2(p0: *mut ios) {
    Ptr::new(p0 as *mut u8).sub(88).cast::<OFStream>().destroy()
}
unsafe extern "C" fn stdout_stream_vtt_delete_2(p0: *mut ios) {
    Ptr::new(p0 as *mut u8).sub(88).cast::<OFStream>().destroy();
    rt::operator_delete(Ptr::new(p0 as *mut u8).sub(88).cast::<rt::c_void>());
}
unsafe extern "C" fn stdout_stream_vtt_destroy_3(p0: *mut ostream) { (*p0).destroy() }
unsafe extern "C" fn stdout_stream_vtt_delete_3(p0: *mut ostream) {
    (*p0).destroy();
    rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
}
unsafe extern "C" fn stdout_stream_vtt_destroy_4(p0: *mut ios) {
    Ptr::new(p0 as *mut u8).sub(88).cast::<ostream>().destroy()
}
unsafe extern "C" fn stdout_stream_vtt_delete_4(p0: *mut ios) {
    Ptr::new(p0 as *mut u8).sub(88).cast::<ostream>().destroy();
    rt::operator_delete(Ptr::new(p0 as *mut u8).sub(88).cast::<rt::c_void>());
}
static STDOUT_STREAM_VTT_TABLES: rt::Const<(
    rt::VTableOf<OFStreamVtable, 1>,
    rt::VTableOf<IosVtable, 1>,
    rt::VTableOf<OstreamVtable, 1>,
    rt::VTableOf<IosVtable, 1>,
)> = rt::Const::new((
    rt::VTableOf {
        offsets: [88],
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: OFStreamVtable { destroy: stdout_stream_vtt_destroy, delete: stdout_stream_vtt_delete },
    },
    rt::VTableOf {
        offsets: [-88],
        offset_to_top: -88,
        type_info: ptr::null(),
        slots: IosVtable { destroy: stdout_stream_vtt_destroy_2, delete: stdout_stream_vtt_delete_2 },
    },
    rt::VTableOf {
        offsets: [88],
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: OstreamVtable { destroy: stdout_stream_vtt_destroy_3, delete: stdout_stream_vtt_delete_3 },
    },
    rt::VTableOf {
        offsets: [-88],
        offset_to_top: -88,
        type_info: ptr::null(),
        slots: IosVtable { destroy: stdout_stream_vtt_destroy_4, delete: stdout_stream_vtt_delete_4 },
    },
));
pub static STDOUT_STREAM_VTT: rt::Const<[Ptr<rt::Table>; 6]> = rt::Const::new([
    Ptr::new(rt::table!(STDOUT_STREAM_VTABLE)),
    Ptr::new(rt::table!(STDOUT_STREAM_VTT_TABLES)),
    Ptr::new(rt::table!(STDOUT_STREAM_VTT_TABLES, 2)),
    Ptr::new(rt::table!(STDOUT_STREAM_VTT_TABLES, 3)),
    Ptr::new(rt::table!(STDOUT_STREAM_VTT_TABLES, 1)),
    Ptr::new(rt::table!(STDOUT_STREAM_VTABLE, 1)),
]);

unsafe extern "C" fn stdout_stream_vtable_destroy(p0: *mut StdoutStream) { (*p0).destroy() }
unsafe extern "C" fn stdout_stream_vtable_delete(p0: *mut StdoutStream) {
    (*p0).destroy();
    rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
}
unsafe extern "C" fn stdout_stream_vtable_destroy_2(p0: *mut ios) {
    Ptr::new(p0 as *mut u8).sub(offset_of!(StdoutStream, base)).cast::<StdoutStream>().destroy()
}
unsafe extern "C" fn stdout_stream_vtable_delete_2(p0: *mut ios) {
    Ptr::new(p0 as *mut u8).sub(offset_of!(StdoutStream, base)).cast::<StdoutStream>().destroy();
    rt::operator_delete(Ptr::new(p0 as *mut u8).sub(offset_of!(StdoutStream, base)).cast::<rt::c_void>());
}
pub static STDOUT_STREAM_VTABLE: rt::Const<(rt::VTableOf<StdoutStreamVtable, 1>, rt::VTableOf<IosVtable, 1>)> =
    rt::Const::new((
        rt::VTableOf {
            offsets: [offset_of!(StdoutStream, base) as isize],
            offset_to_top: 0,
            type_info: ptr::null(),
            slots: StdoutStreamVtable { destroy: stdout_stream_vtable_destroy, delete: stdout_stream_vtable_delete },
        },
        rt::VTableOf {
            offsets: [-(offset_of!(StdoutStream, base) as isize)],
            offset_to_top: -(offset_of!(StdoutStream, base) as isize),
            type_info: ptr::null(),
            slots: IosVtable { destroy: stdout_stream_vtable_destroy_2, delete: stdout_stream_vtable_delete_2 },
        },
    ));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StderrStream {
    pub vptr: Ptr<rt::Table>,
    pub buf: OFStreamBase,
    pub mutex_guard: RecursiveMutexGuard,
    pub base: ios,
}

rt::derives!(StderrStream, base: ios);

impl StderrStream {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.destroy_base(STDERR_STREAM_VTT.p().cast());
        self.p().cast::<u8>().add(offset_of!(Self, base)).cast::<ios>().destroy();
    }

    #[inline]
    pub unsafe fn destroy_base(&self, vtt: Ptr<Ptr<rt::Table>>) {
        self.m().vptr = *vtt;
        *rt::virtual_base::<Self, u8>(self.p(), -3).cast::<Ptr<rt::Table>>().m() = *vtt.add(5);
        self.mutex_guard.destroy();
        self.p().cast::<OFStream>().destroy_base(vtt.add(1));
    }

    #[inline]
    pub unsafe fn construct(&self) {
        self.p().cast::<u8>().add(offset_of!(Self, base)).cast::<ios>().construct();
        self.construct_base(STDERR_STREAM_VTT.p().cast());
    }

    #[inline]
    pub unsafe fn construct_base(&self, vtt: Ptr<Ptr<rt::Table>>) {
        self.p().cast::<OFStream>().construct_base(vtt.add(1), *stderr.p());
        self.m().vptr = *vtt;
        *rt::virtual_base::<Self, u8>(self.p(), -3).cast::<Ptr<rt::Table>>().m() = *vtt.add(5);
        self.m().mutex_guard = RecursiveMutexGuard::new(StdoutStream::get_stdout_mutex());
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StderrStreamVtable {
    pub destroy: unsafe extern "C" fn(*mut StderrStream),
    pub delete: unsafe extern "C" fn(*mut StderrStream),
}

impl rt::Destroy for StderrStream {
    #[inline(always)]
    unsafe fn destroy(this: *mut StderrStream) { StderrStream::destroy(&*this) }
}

unsafe extern "C" fn stderr_stream_vtt_destroy(p0: *mut OFStream) { (*p0).destroy() }
unsafe extern "C" fn stderr_stream_vtt_delete(p0: *mut OFStream) {
    (*p0).destroy();
    rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
}
unsafe extern "C" fn stderr_stream_vtt_destroy_2(p0: *mut ios) {
    Ptr::new(p0 as *mut u8).sub(88).cast::<OFStream>().destroy()
}
unsafe extern "C" fn stderr_stream_vtt_delete_2(p0: *mut ios) {
    Ptr::new(p0 as *mut u8).sub(88).cast::<OFStream>().destroy();
    rt::operator_delete(Ptr::new(p0 as *mut u8).sub(88).cast::<rt::c_void>());
}
unsafe extern "C" fn stderr_stream_vtt_destroy_3(p0: *mut ostream) { (*p0).destroy() }
unsafe extern "C" fn stderr_stream_vtt_delete_3(p0: *mut ostream) {
    (*p0).destroy();
    rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
}
unsafe extern "C" fn stderr_stream_vtt_destroy_4(p0: *mut ios) {
    Ptr::new(p0 as *mut u8).sub(88).cast::<ostream>().destroy()
}
unsafe extern "C" fn stderr_stream_vtt_delete_4(p0: *mut ios) {
    Ptr::new(p0 as *mut u8).sub(88).cast::<ostream>().destroy();
    rt::operator_delete(Ptr::new(p0 as *mut u8).sub(88).cast::<rt::c_void>());
}
static STDERR_STREAM_VTT_TABLES: rt::Const<(
    rt::VTableOf<OFStreamVtable, 1>,
    rt::VTableOf<IosVtable, 1>,
    rt::VTableOf<OstreamVtable, 1>,
    rt::VTableOf<IosVtable, 1>,
)> = rt::Const::new((
    rt::VTableOf {
        offsets: [88],
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: OFStreamVtable { destroy: stderr_stream_vtt_destroy, delete: stderr_stream_vtt_delete },
    },
    rt::VTableOf {
        offsets: [-88],
        offset_to_top: -88,
        type_info: ptr::null(),
        slots: IosVtable { destroy: stderr_stream_vtt_destroy_2, delete: stderr_stream_vtt_delete_2 },
    },
    rt::VTableOf {
        offsets: [88],
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: OstreamVtable { destroy: stderr_stream_vtt_destroy_3, delete: stderr_stream_vtt_delete_3 },
    },
    rt::VTableOf {
        offsets: [-88],
        offset_to_top: -88,
        type_info: ptr::null(),
        slots: IosVtable { destroy: stderr_stream_vtt_destroy_4, delete: stderr_stream_vtt_delete_4 },
    },
));
pub static STDERR_STREAM_VTT: rt::Const<[Ptr<rt::Table>; 6]> = rt::Const::new([
    Ptr::new(rt::table!(STDERR_STREAM_VTABLE)),
    Ptr::new(rt::table!(STDERR_STREAM_VTT_TABLES)),
    Ptr::new(rt::table!(STDERR_STREAM_VTT_TABLES, 2)),
    Ptr::new(rt::table!(STDERR_STREAM_VTT_TABLES, 3)),
    Ptr::new(rt::table!(STDERR_STREAM_VTT_TABLES, 1)),
    Ptr::new(rt::table!(STDERR_STREAM_VTABLE, 1)),
]);

unsafe extern "C" fn stderr_stream_vtable_destroy(p0: *mut StderrStream) { (*p0).destroy() }
unsafe extern "C" fn stderr_stream_vtable_delete(p0: *mut StderrStream) {
    (*p0).destroy();
    rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
}
unsafe extern "C" fn stderr_stream_vtable_destroy_2(p0: *mut ios) {
    Ptr::new(p0 as *mut u8).sub(offset_of!(StderrStream, base)).cast::<StderrStream>().destroy()
}
unsafe extern "C" fn stderr_stream_vtable_delete_2(p0: *mut ios) {
    Ptr::new(p0 as *mut u8).sub(offset_of!(StderrStream, base)).cast::<StderrStream>().destroy();
    rt::operator_delete(Ptr::new(p0 as *mut u8).sub(offset_of!(StderrStream, base)).cast::<rt::c_void>());
}
pub static STDERR_STREAM_VTABLE: rt::Const<(rt::VTableOf<StderrStreamVtable, 1>, rt::VTableOf<IosVtable, 1>)> =
    rt::Const::new((
        rt::VTableOf {
            offsets: [offset_of!(StderrStream, base) as isize],
            offset_to_top: 0,
            type_info: ptr::null(),
            slots: StderrStreamVtable { destroy: stderr_stream_vtable_destroy, delete: stderr_stream_vtable_delete },
        },
        rt::VTableOf {
            offsets: [-(offset_of!(StderrStream, base) as isize)],
            offset_to_top: -(offset_of!(StderrStream, base) as isize),
            type_info: ptr::null(),
            slots: IosVtable { destroy: stderr_stream_vtable_destroy_2, delete: stderr_stream_vtable_delete_2 },
        },
    ));

/// Wrappers to disambiguate uint16_t and base::uc16.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct AsUC16 {
    pub value: u16,
}

impl AsUC16 {
    #[inline]
    pub unsafe fn new(v: u16) -> Self { Self { value: v } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AsUC32 {
    pub value: i32,
}

impl AsUC32 {
    #[inline]
    pub unsafe fn new(v: i32) -> Self { Self { value: v } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AsReversiblyEscapedUC16 {
    pub value: u16,
}

impl AsReversiblyEscapedUC16 {
    #[inline]
    pub unsafe fn new(v: u16) -> Self { Self { value: v } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AsEscapedUC16ForJSON {
    pub value: u16,
}

impl AsEscapedUC16ForJSON {
    #[inline]
    pub unsafe fn new(v: u16) -> Self { Self { value: v } }
}

/// Output the given value as hex, with a minimum width and optional prefix (0x).
/// E.g. AsHex(23, 3, true) produces "0x017". Produces an empty string if both
/// {min_width} and the value are 0.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct AsHex {
    pub value: usize,
    pub min_width: u8,
    pub with_prefix: bool,
}

impl AsHex {
    #[inline]
    pub unsafe fn new(v: usize, min_width: u8, with_prefix: bool) -> Self { Self { value: v, min_width, with_prefix } }

    #[inline]
    pub unsafe fn address(a: usize) -> Self { Self::new(a, SYSTEM_POINTER_HEX_DIGITS as u8, true) }
}

/// Output the given value as hex, separated in individual bytes.
/// E.g. AsHexBytes(0x231712, 4) produces "12 17 23 00" if output as little
/// endian (default), and "00 23 17 12" as big endian. Produces an empty string
/// if both {min_bytes} and the value are 0.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct AsHexBytes {
    pub value: usize,
    pub min_bytes: u8,
    pub byte_order: ByteOrder,
}

#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ByteOrder {
    LittleEndian,
    BigEndian,
}

impl AsHexBytes {
    #[inline]
    pub unsafe fn new(v: usize, min_bytes: u8, byte_order: ByteOrder) -> Self {
        Self { value: v, min_bytes, byte_order }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PrintIteratorRange<T> {
    pub start: T,
    pub end: T,
    pub separator: Ptr<i8>,
    pub start_bracket: Ptr<i8>,
    pub end_bracket: Ptr<i8>,
}

impl<T: Copy> PrintIteratorRange<T> {
    #[inline]
    pub unsafe fn new(start: T, end: T) -> Self {
        Self { start, end, separator: c", ".p(), start_bracket: c"[".p(), end_bracket: c"]".p() }
    }
}

impl<T: Copy> PrintIteratorRange<__wrap_iter<Ptr<T>>> {
    #[inline]
    pub unsafe fn without_brackets(&self) -> Ptr<Self> {
        self.m().start_bracket = Ptr::new(rt::EMPTY.as_ptr());
        self.m().end_bracket = Ptr::new(rt::EMPTY.as_ptr());
        self.p()
    }
}

/// Print any collection which can be iterated via std::begin and std::end.
/// {Iterator} is the common type of {std::begin} and {std::end} called on a
/// {const T&}. This function is only instantiable if that type exists.
pub unsafe fn print_collection<T_2: Copy, T: Copy, U: Copy>(collection: T) -> PrintIteratorRange<U>
where
    T: Begin<U, T_2> + End<U, T_2>,
{
    PrintIteratorRange::new(<T as Begin<U, T_2>>::begin(collection), <T as End<U, T_2>>::end(collection))
}

pub unsafe fn print_register_representation(
    os: Ptr<ostream>,
    range: Ptr<PrintIteratorRange<Ptr<RegisterRepresentation>>>,
) -> Ptr<ostream> {
    let mut separator = Ptr::new(rt::EMPTY.as_ptr());
    print_str(os, range.start_bracket);
    let mut it = range.start;
    while it != range.end {
        print_maybe_register_representation(print_str(os, separator), it.base);
        it = it.add(1);
        separator = range.separator;
    }
    print_str(os, range.end_bracket);
    os
}

pub unsafe fn print_liftoff_var_state(
    os: Ptr<ostream>,
    range: Ptr<PrintIteratorRange<Ptr<LiftoffVarState>>>,
) -> Ptr<ostream> {
    let mut separator = Ptr::new(rt::EMPTY.as_ptr());
    print_str(os, range.start_bracket);
    let mut it = range.start;
    while it != range.end {
        liftoff_assembler::print_liftoff_var_state(print_str(os, separator), *it);
        it = it.add(1);
        separator = range.separator;
    }
    print_str(os, range.end_bracket);
    os
}

pub unsafe fn print_usize(os: Ptr<ostream>, range: Ptr<PrintIteratorRange<Ptr<usize>>>) -> Ptr<ostream> {
    let mut separator = Ptr::new(rt::EMPTY.as_ptr());
    print_str(os, range.start_bracket);
    let mut it = range.start;
    while it != range.end {
        print_str(os, separator).shl_usize(*it);
        it = it.add(1);
        separator = range.separator;
    }
    print_str(os, range.end_bracket);
    os
}

#[cfg(feature = "unittests")]
rt::forward!(Ptr<ostream> as OpShl<Ptr<PrintIteratorRange<Ptr<i32>>>, Ptr<i32>>: op_shl(os: Self, range: Ptr<PrintIteratorRange<Ptr<i32>>>) -> Self = print_i32);
#[cfg(feature = "unittests")]
rt::forward!(Ptr<ostream> as OpShl<Ptr<PrintIteratorRange<Ptr<Float32>>>, Ptr<Float32>>: op_shl(os: Self, range: Ptr<PrintIteratorRange<Ptr<Float32>>>) -> Self = print_float32);
#[cfg(feature = "unittests")]
rt::forward!(Ptr<ostream> as OpShl<Ptr<PrintIteratorRange<Ptr<Simd128>>>, Ptr<Simd128>>: op_shl(os: Self, range: Ptr<PrintIteratorRange<Ptr<Simd128>>>) -> Self = print_simd128);

impl DbgStreamBuf {
    pub unsafe fn construct(&self) {
        streambuf::construct(self);
        self.m().vptr = Ptr::new(rt::table!(DBG_STREAM_BUF_VTABLE));
        self.setp(self.data.p().cast(), self.data.p().cast::<i8>().add(rt::len(self.data.p())));
    }

    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(DBG_STREAM_BUF_VTABLE));
        ((*self.p().cast::<Ptr<DbgStreamBufVtable>>()).sync)(self.p().raw());
        streambuf::destroy(self);
    }

    pub unsafe fn overflow(&self, c: i32) -> i32 { 0 }

    pub unsafe fn sync(&self) -> i32 { 0 }
}

impl DbgStdoutStream {
    pub unsafe fn construct(&self) {
        self.p().cast::<u8>().add(offset_of!(Self, base)).cast::<ios>().construct();
        self.construct_base(DBG_STDOUT_STREAM_VTT.p().cast());
    }

    pub unsafe fn construct_base(&self, vtt: Ptr<Ptr<rt::Table>>) {
        self.m().vptr = *vtt;
        *rt::virtual_base::<Self, u8>(self.p(), -3).cast::<Ptr<rt::Table>>().m() = *vtt.add(3);
        self.p().cast::<ostream>().construct_base_with_sb(vtt.add(1), self.streambuf.p().cast());
        self.m().vptr = *vtt;
        *rt::virtual_base::<Self, u8>(self.p(), -3).cast::<Ptr<rt::Table>>().m() = *vtt.add(3);
        self.streambuf.construct();
    }
}

impl OFStreamBase {
    pub unsafe fn construct(&self, f: Ptr<IOFILE>) {
        streambuf::construct(self);
        self.m().vptr = Ptr::new(rt::table!(OF_STREAM_BASE_VTABLE));
        self.m().f = f;
    }

    pub unsafe fn sync(&self) -> i32 {
        fflush(self.f.raw());
        0
    }

    pub unsafe fn overflow(&self, c: i32) -> i32 { if c != -1 { fputc(c, self.f.raw()) } else { c } }

    pub unsafe fn xsputn(&self, s: Ptr<i8>, n: isize) -> isize {
        fwrite(s.raw() as *const rt::c_void, 1, n as usize, self.f.raw()) as isize
    }
}

impl OFStream {
    pub unsafe fn construct(&self, f: Ptr<IOFILE>) {
        self.p().cast::<u8>().add(offset_of!(Self, base)).cast::<ios>().construct();
        self.construct_base(OF_STREAM_VTT.p().cast(), f);
    }

    pub unsafe fn construct_base(&self, vtt: Ptr<Ptr<rt::Table>>, f: Ptr<IOFILE>) {
        self.p().cast::<ostream>().construct_base_with_sb(vtt.add(1), Ptr::null());
        self.m().vptr = *vtt;
        *rt::virtual_base::<Self, u8>(self.p(), -3).cast::<Ptr<rt::Table>>().m() = *vtt.add(3);
        self.buf.construct(f);
        rt::dcheck!(!f.is_null());
        rt::virtual_base::<Self, ios>(self.p(), -3).rdbuf_with_sb(self.buf.p().cast());
    }
}

impl StdoutStream {
    pub unsafe fn get_stdout_mutex() -> Ptr<RecursiveMutex> {
        if GET_STDOUT_MUTEX_OBJECT_GUARD.begin() {
            GET_STDOUT_MUTEX_OBJECT.p().construct_recursive_mutex();
            GET_STDOUT_MUTEX_OBJECT_GUARD.end();
        }
        GET_STDOUT_MUTEX_OBJECT.p().get()
    }
}

pub static GET_STDOUT_MUTEX_OBJECT: rt::Global<LeakyObject<RecursiveMutex>> = rt::Global::zeroed();

pub static GET_STDOUT_MUTEX_OBJECT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

/// Locale-independent predicates.
pub unsafe fn is_print(c: u16) -> bool { 0x20 <= c && c <= 0x7E }

pub unsafe fn is_space(c: u16) -> bool { (9 <= c && c <= 0xD) || c == 0x20 }

pub unsafe fn is_ok(c: u16) -> bool { (is_print(c) || is_space(c)) && c != 92 }

pub unsafe fn print_uc16(os: Ptr<ostream>, c: u16, pred: Option<unsafe fn(u16) -> bool>) -> Ptr<ostream> {
    rt::local!(buf, [i8; 10]);
    let format: Ptr<i8> = if rt::known(pred)(c) {
        c"%c".p()
    } else {
        (if c <= 0xFF { Ptr::new(rt::literal(b"\\x%02x\0")) } else { Ptr::new(rt::literal(b"\\u%04x\0")) }).cast()
    };
    rt::snprintf(buf.cast::<i8>(), rt::len(buf), format, rt::va!(c as i32));
    print_str(os, buf.cast())
}

pub unsafe fn print_uc16_for_json(os: Ptr<ostream>, c: u16, pred: Option<unsafe fn(u16) -> bool>) -> Ptr<ostream> {
    // JSON does not allow \x99; must use \u0099.
    rt::local!(buf, [i8; 10]);
    let format: Ptr<i8> = if rt::known(pred)(c) { c"%c".p() } else { c"\\u%04x".p() };
    rt::snprintf(buf.cast::<i8>(), rt::len(buf), format, rt::va!(c as i32));
    print_str(os, buf.cast())
}

pub unsafe fn print_uc32(os: Ptr<ostream>, c: i32, pred: Option<unsafe fn(u16) -> bool>) -> Ptr<ostream> {
    if c <= String::MAX_UTF16_CODE_UNIT {
        return print_uc16(os, c as u16, pred);
    }
    rt::local!(buf, [i8; 13]);
    rt::snprintf(buf.cast::<i8>(), rt::len(buf), c"\\u{%06x}".p(), rt::va!(c));
    print_str(os, buf.cast())
}

/// Writes the given character to the output escaping everything outside of
/// printable/space ASCII range. Additionally escapes '\' making escaping
/// reversible.
pub unsafe fn print_as_reversibly_escaped_uc16(os: Ptr<ostream>, c: Ptr<AsReversiblyEscapedUC16>) -> Ptr<ostream> {
    print_uc16(os, c.value, Some(is_ok))
}

pub unsafe fn print_as_escaped_uc16_for_json(os: Ptr<ostream>, c: Ptr<AsEscapedUC16ForJSON>) -> Ptr<ostream> {
    if c.value == b'\n' as u16 {
        return print_str(os, c"\\n".p());
    }
    if c.value == 13 {
        return print_str(os, c"\\r".p());
    }
    if c.value == 9 {
        return print_str(os, c"\\t".p());
    }
    if c.value == b'"' as u16 {
        return print_str(os, c"\\\"".p());
    }
    print_uc16_for_json(os, c.value, Some(is_ok))
}

/// Writes the given character to the output escaping everything outside
/// of printable ASCII range.
pub unsafe fn print_as_uc16(os: Ptr<ostream>, c: Ptr<AsUC16>) -> Ptr<ostream> {
    print_uc16(os, c.value, Some(is_print))
}

/// Writes the given character to the output escaping everything outside
/// of printable ASCII range.
pub unsafe fn print_as_uc32(os: Ptr<ostream>, c: Ptr<AsUC32>) -> Ptr<ostream> {
    print_uc32(os, c.value, Some(is_print))
}

pub unsafe fn print_as_hex(os: Ptr<ostream>, hex: Ptr<AsHex>) -> Ptr<ostream> {
    // Each byte uses up to two characters. Plus two characters for the prefix,
    // plus null terminator.
    rt::dcheck!(size_of::<usize>() * 2 >= hex.min_width as usize);
    rt::local!(buf, [i8; 3 + size_of::<usize>() * 2]);
    rt::snprintf(
        buf.cast::<i8>(),
        MAX_HEX_LENGTH,
        c"%s%.*lx".p(),
        rt::va!(
            if hex.with_prefix { c"0x".p() } else { Ptr::new(rt::EMPTY.as_ptr()) },
            hex.min_width as i32,
            hex.value
        ),
    );
    print_str(os, buf.cast())
}

pub const MAX_HEX_LENGTH: usize = 3 + size_of::<usize>() * 2;

pub unsafe fn print_as_hex_bytes(os: Ptr<ostream>, hex: Ptr<AsHexBytes>) -> Ptr<ostream> {
    let mut bytes = hex.min_bytes;
    while (bytes as usize) < size_of::<usize>() && hex.value >> (bytes as i32 * 8) != 0 {
        bytes += 1;
    }
    for b in 0..bytes {
        if b != 0 {
            print_str(os, c" ".p());
        }
        let printed_byte =
            if matches!(hex.byte_order, ByteOrder::LittleEndian) { b as i32 } else { bytes as i32 - b as i32 - 1 }
                as u8;
        print_as_hex(
            os,
            Ptr::to(&mut AsHex::new(hex.value.wrapping_shr((8 * printed_byte as i32) as u32) & 0xFF, 2, false)),
        );
    }
    os
}
