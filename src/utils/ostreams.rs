// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/utils/ostreams.cc, src/utils/ostreams.h

use crate::imports::{fflush, fputc, fwrite, stderr, stdout};
use crate::include::v8_maybe::Destroy;
use crate::lib::ios::{IosVtable, ios, ios_base_seekdir, streampos};
use crate::lib::iterator::{__wrap_iter, begin_small_zone_vector, end_small_zone_vector};
use crate::lib::locale_dir::locale;
use crate::lib::ostream::{OstreamVtable, ostream, print_str};
use crate::lib::streambuf::streambuf;
use crate::lib::x86_64_linux_gnu::bits::types::struct_FILE::IOFILE;
use crate::src::base::lazy_instance::{Construct, LeakyObject};
use crate::src::base::logging::Shl;
use crate::src::base::platform::mutex::{RecursiveMutex, RecursiveMutexGuard};
use crate::src::base::small_vector::{Begin, End};
use crate::src::base::string_format::PrintArrayType;
use crate::src::common::globals::SYSTEM_POINTER_HEX_DIGITS;
use crate::src::compiler::turboshaft::representations::{RegisterRepresentation, print_maybe_register_representation};
use crate::src::objects::string::String;
use crate::src::utils::boxed_float::Float32;
use crate::src::wasm::baseline::liftoff_assembler;
use crate::src::wasm::baseline::liftoff_varstate::LiftoffVarState;
use crate::src::zone::zone_containers::SmallZoneVector;
use rt::offset_of;
#[cfg(feature = "unittests")]
use crate::test_::unittests::wasm::type_canonicalization_fuzztest::{Print, print_array_type};
#[cfg(not(feature = "libv8.so"))]
use crate::lib::iterator::eq_wrap_iter_wrap_iter;
#[cfg(not(feature = "libv8.so"))]
use crate::src::common::simd128::Simd128;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OFStreamBase {
    pub base: streambuf,
    pub f: *mut IOFILE,
}

impl OFStreamBase {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { streambuf::destroy(this as *mut streambuf); }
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

unsafe extern "C" fn of_stream_base_vtable_destroy(p0: *mut OFStreamBase) { OFStreamBase::destroy(p0) }
unsafe extern "C" fn of_stream_base_vtable_delete(p0: *mut OFStreamBase) {
    OFStreamBase::destroy(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn of_stream_base_vtable_imbue(p0: *mut OFStreamBase, p1: *const locale) {
    streambuf::imbue(p0 as *mut streambuf, p1)
}
unsafe extern "C" fn of_stream_base_vtable_setbuf(p0: *mut OFStreamBase, p1: *mut i8, p2: isize) -> *mut streambuf {
    streambuf::setbuf(p0 as *mut streambuf, p1, p2)
}
unsafe extern "C" fn of_stream_base_vtable_seekoff(
    p0: *mut OFStreamBase,
    p1: i64,
    p2: ios_base_seekdir,
    p3: u32,
) -> streampos {
    streambuf::seekoff(p0 as *mut streambuf, p1, p2, p3)
}
unsafe extern "C" fn of_stream_base_vtable_seekpos(p0: *mut OFStreamBase, p1: streampos, p2: u32) -> streampos {
    streambuf::seekpos(p0 as *mut streambuf, p1, p2)
}
unsafe extern "C" fn of_stream_base_vtable_sync(p0: *mut OFStreamBase) -> i32 { OFStreamBase::sync(p0) }
unsafe extern "C" fn of_stream_base_vtable_showmanyc(p0: *mut OFStreamBase) -> isize {
    streambuf::showmanyc(p0 as *mut streambuf)
}
unsafe extern "C" fn of_stream_base_vtable_xsgetn(p0: *mut OFStreamBase, p1: *mut i8, p2: isize) -> isize {
    streambuf::xsgetn(p0 as *mut streambuf, p1, p2)
}
unsafe extern "C" fn of_stream_base_vtable_underflow(p0: *mut OFStreamBase) -> i32 {
    streambuf::underflow(p0 as *mut streambuf)
}
unsafe extern "C" fn of_stream_base_vtable_uflow(p0: *mut OFStreamBase) -> i32 {
    streambuf::uflow(p0 as *mut streambuf)
}
unsafe extern "C" fn of_stream_base_vtable_pbackfail(p0: *mut OFStreamBase, p1: i32) -> i32 {
    streambuf::pbackfail(p0 as *mut streambuf, p1)
}
unsafe extern "C" fn of_stream_base_vtable_xsputn(p0: *mut OFStreamBase, p1: *const i8, p2: isize) -> isize {
    OFStreamBase::xsputn(p0, p1, p2)
}
unsafe extern "C" fn of_stream_base_vtable_overflow(p0: *mut OFStreamBase, p1: i32) -> i32 {
    OFStreamBase::overflow(p0, p1)
}
pub static OF_STREAM_BASE_VTABLE: rt::Const<(rt::VTable<OFStreamBaseVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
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

unsafe extern "C" fn dbg_stream_buf_vtable_destroy(p0: *mut DbgStreamBuf) { DbgStreamBuf::destroy(p0) }
unsafe extern "C" fn dbg_stream_buf_vtable_delete(p0: *mut DbgStreamBuf) {
    DbgStreamBuf::destroy(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn dbg_stream_buf_vtable_imbue(p0: *mut DbgStreamBuf, p1: *const locale) {
    streambuf::imbue(p0 as *mut streambuf, p1)
}
unsafe extern "C" fn dbg_stream_buf_vtable_setbuf(p0: *mut DbgStreamBuf, p1: *mut i8, p2: isize) -> *mut streambuf {
    streambuf::setbuf(p0 as *mut streambuf, p1, p2)
}
unsafe extern "C" fn dbg_stream_buf_vtable_seekoff(
    p0: *mut DbgStreamBuf,
    p1: i64,
    p2: ios_base_seekdir,
    p3: u32,
) -> streampos {
    streambuf::seekoff(p0 as *mut streambuf, p1, p2, p3)
}
unsafe extern "C" fn dbg_stream_buf_vtable_seekpos(p0: *mut DbgStreamBuf, p1: streampos, p2: u32) -> streampos {
    streambuf::seekpos(p0 as *mut streambuf, p1, p2)
}
unsafe extern "C" fn dbg_stream_buf_vtable_sync(p0: *mut DbgStreamBuf) -> i32 { DbgStreamBuf::sync(p0) }
unsafe extern "C" fn dbg_stream_buf_vtable_showmanyc(p0: *mut DbgStreamBuf) -> isize {
    streambuf::showmanyc(p0 as *mut streambuf)
}
unsafe extern "C" fn dbg_stream_buf_vtable_xsgetn(p0: *mut DbgStreamBuf, p1: *mut i8, p2: isize) -> isize {
    streambuf::xsgetn(p0 as *mut streambuf, p1, p2)
}
unsafe extern "C" fn dbg_stream_buf_vtable_underflow(p0: *mut DbgStreamBuf) -> i32 {
    streambuf::underflow(p0 as *mut streambuf)
}
unsafe extern "C" fn dbg_stream_buf_vtable_uflow(p0: *mut DbgStreamBuf) -> i32 {
    streambuf::uflow(p0 as *mut streambuf)
}
unsafe extern "C" fn dbg_stream_buf_vtable_pbackfail(p0: *mut DbgStreamBuf, p1: i32) -> i32 {
    streambuf::pbackfail(p0 as *mut streambuf, p1)
}
unsafe extern "C" fn dbg_stream_buf_vtable_xsputn(p0: *mut DbgStreamBuf, p1: *const i8, p2: isize) -> isize {
    streambuf::xsputn(p0 as *mut streambuf, p1, p2)
}
unsafe extern "C" fn dbg_stream_buf_vtable_overflow(p0: *mut DbgStreamBuf, p1: i32) -> i32 {
    DbgStreamBuf::overflow(p0, p1)
}
pub static DBG_STREAM_BUF_VTABLE: rt::Const<(rt::VTable<DbgStreamBufVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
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
    pub vptr: *const rt::Table,
    pub streambuf: DbgStreamBuf,
    pub base: ios,
}

impl DbgStdoutStream {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        Self::destroy_base(this, DBG_STDOUT_STREAM_VTT.p() as *const *const rt::Table);
        ios::destroy((this as *mut u8).add(offset_of!(Self, base)) as *mut ios);
    }

    #[inline]
    pub unsafe fn destroy_base(this: *mut Self, vtt: *const *const rt::Table) {
        (*this).vptr = *vtt;
        *(rt::virtual_base::<Self, u8>(this, -3) as *mut *const rt::Table) = *vtt.add(3);
        DbgStreamBuf::destroy(&raw mut (*this).streambuf);
        ostream::destroy_base(this as *mut ostream, vtt.add(1));
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DbgStdoutStreamVtable {
    pub destroy: unsafe extern "C" fn(*mut DbgStdoutStream),
    pub delete: unsafe extern "C" fn(*mut DbgStdoutStream),
}

unsafe extern "C" fn dbg_stdout_stream_vtable_destroy(p0: *mut DbgStdoutStream) { DbgStdoutStream::destroy(p0) }
unsafe extern "C" fn dbg_stdout_stream_vtable_delete(p0: *mut DbgStdoutStream) {
    DbgStdoutStream::destroy(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn dbg_stdout_stream_vtable_destroy_2(p0: *mut ios) {
    DbgStdoutStream::destroy((p0 as *mut u8).sub(offset_of!(DbgStdoutStream, base)) as *mut DbgStdoutStream)
}
unsafe extern "C" fn dbg_stdout_stream_vtable_delete_2(p0: *mut ios) {
    DbgStdoutStream::destroy((p0 as *mut u8).sub(offset_of!(DbgStdoutStream, base)) as *mut DbgStdoutStream);
    rt::operator_delete((p0 as *mut u8).sub(offset_of!(DbgStdoutStream, base)) as *mut rt::c_void);
}
pub static DBG_STDOUT_STREAM_VTABLE: rt::Const<(rt::VTableOf<DbgStdoutStreamVtable, 1>, rt::VTableOf<IosVtable, 1>)> =
    rt::Const::new((
        rt::VTableOf {
            offsets: [offset_of!(DbgStdoutStream, base) as isize],
            offset_to_top: 0,
            type_info: std::ptr::null(),
            slots: DbgStdoutStreamVtable {
                destroy: dbg_stdout_stream_vtable_destroy,
                delete: dbg_stdout_stream_vtable_delete,
            },
        },
        rt::VTableOf {
            offsets: [-(offset_of!(DbgStdoutStream, base) as isize)],
            offset_to_top: -(offset_of!(DbgStdoutStream, base) as isize),
            type_info: std::ptr::null(),
            slots: IosVtable { destroy: dbg_stdout_stream_vtable_destroy_2, delete: dbg_stdout_stream_vtable_delete_2 },
        },
    ));

unsafe extern "C" fn dbg_stdout_stream_vtt_destroy(p0: *mut ostream) { ostream::destroy(p0) }
unsafe extern "C" fn dbg_stdout_stream_vtt_delete(p0: *mut ostream) {
    ostream::destroy(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn dbg_stdout_stream_vtt_destroy_2(p0: *mut ios) {
    ostream::destroy((p0 as *mut u8).sub(328) as *mut ostream)
}
unsafe extern "C" fn dbg_stdout_stream_vtt_delete_2(p0: *mut ios) {
    ostream::destroy((p0 as *mut u8).sub(328) as *mut ostream);
    rt::operator_delete((p0 as *mut u8).sub(328) as *mut rt::c_void);
}
static DBG_STDOUT_STREAM_VTT_TABLES: rt::Const<(rt::VTableOf<OstreamVtable, 1>, rt::VTableOf<IosVtable, 1>)> =
    rt::Const::new((
        rt::VTableOf {
            offsets: [328],
            offset_to_top: 0,
            type_info: std::ptr::null(),
            slots: OstreamVtable { destroy: dbg_stdout_stream_vtt_destroy, delete: dbg_stdout_stream_vtt_delete },
        },
        rt::VTableOf {
            offsets: [-328],
            offset_to_top: -328,
            type_info: std::ptr::null(),
            slots: IosVtable { destroy: dbg_stdout_stream_vtt_destroy_2, delete: dbg_stdout_stream_vtt_delete_2 },
        },
    ));
pub static DBG_STDOUT_STREAM_VTT: rt::Const<[*const rt::Table; 4]> = rt::Const::new([
    rt::table!(DBG_STDOUT_STREAM_VTABLE),
    rt::table!(DBG_STDOUT_STREAM_VTT_TABLES),
    rt::table!(DBG_STDOUT_STREAM_VTT_TABLES, 1),
    rt::table!(DBG_STDOUT_STREAM_VTABLE, 1),
]);

/// An output stream writing to a file.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct OFStream {
    pub vptr: *const rt::Table,
    pub buf: OFStreamBase,
    pub base: ios,
}

impl OFStream {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        Self::destroy_base(this, OF_STREAM_VTT.p() as *const *const rt::Table);
        ios::destroy((this as *mut u8).add(offset_of!(Self, base)) as *mut ios);
    }

    #[inline]
    pub unsafe fn destroy_base(this: *mut Self, vtt: *const *const rt::Table) {
        (*this).vptr = *vtt;
        *(rt::virtual_base::<Self, u8>(this, -3) as *mut *const rt::Table) = *vtt.add(3);
        OFStreamBase::destroy(&raw mut (*this).buf);
        ostream::destroy_base(this as *mut ostream, vtt.add(1));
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
    unsafe fn destroy(this: *mut OFStream) { OFStream::destroy(this) }
}

unsafe extern "C" fn of_stream_vtable_destroy(p0: *mut OFStream) { OFStream::destroy(p0) }
unsafe extern "C" fn of_stream_vtable_delete(p0: *mut OFStream) {
    OFStream::destroy(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn of_stream_vtable_destroy_2(p0: *mut ios) {
    OFStream::destroy((p0 as *mut u8).sub(offset_of!(OFStream, base)) as *mut OFStream)
}
unsafe extern "C" fn of_stream_vtable_delete_2(p0: *mut ios) {
    OFStream::destroy((p0 as *mut u8).sub(offset_of!(OFStream, base)) as *mut OFStream);
    rt::operator_delete((p0 as *mut u8).sub(offset_of!(OFStream, base)) as *mut rt::c_void);
}
pub static OF_STREAM_VTABLE: rt::Const<(rt::VTableOf<OFStreamVtable, 1>, rt::VTableOf<IosVtable, 1>)> =
    rt::Const::new((
        rt::VTableOf {
            offsets: [offset_of!(OFStream, base) as isize],
            offset_to_top: 0,
            type_info: std::ptr::null(),
            slots: OFStreamVtable { destroy: of_stream_vtable_destroy, delete: of_stream_vtable_delete },
        },
        rt::VTableOf {
            offsets: [-(offset_of!(OFStream, base) as isize)],
            offset_to_top: -(offset_of!(OFStream, base) as isize),
            type_info: std::ptr::null(),
            slots: IosVtable { destroy: of_stream_vtable_destroy_2, delete: of_stream_vtable_delete_2 },
        },
    ));

unsafe extern "C" fn of_stream_vtt_destroy(p0: *mut ostream) { ostream::destroy(p0) }
unsafe extern "C" fn of_stream_vtt_delete(p0: *mut ostream) {
    ostream::destroy(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn of_stream_vtt_destroy_2(p0: *mut ios) { ostream::destroy((p0 as *mut u8).sub(80) as *mut ostream) }
unsafe extern "C" fn of_stream_vtt_delete_2(p0: *mut ios) {
    ostream::destroy((p0 as *mut u8).sub(80) as *mut ostream);
    rt::operator_delete((p0 as *mut u8).sub(80) as *mut rt::c_void);
}
static OF_STREAM_VTT_TABLES: rt::Const<(rt::VTableOf<OstreamVtable, 1>, rt::VTableOf<IosVtable, 1>)> =
    rt::Const::new((
        rt::VTableOf {
            offsets: [80],
            offset_to_top: 0,
            type_info: std::ptr::null(),
            slots: OstreamVtable { destroy: of_stream_vtt_destroy, delete: of_stream_vtt_delete },
        },
        rt::VTableOf {
            offsets: [-80],
            offset_to_top: -80,
            type_info: std::ptr::null(),
            slots: IosVtable { destroy: of_stream_vtt_destroy_2, delete: of_stream_vtt_delete_2 },
        },
    ));
pub static OF_STREAM_VTT: rt::Const<[*const rt::Table; 4]> = rt::Const::new([
    rt::table!(OF_STREAM_VTABLE),
    rt::table!(OF_STREAM_VTT_TABLES),
    rt::table!(OF_STREAM_VTT_TABLES, 1),
    rt::table!(OF_STREAM_VTABLE, 1),
]);

rt::forward!(OFStream as Destroy<(), (), (), 0, 0, 0>: destroy(this: *mut Self) = Self::destroy);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StdoutStream {
    pub vptr: *const rt::Table,
    pub buf: OFStreamBase,
    pub mutex_guard: RecursiveMutexGuard,
    pub base: ios,
}

impl StdoutStream {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        Self::destroy_base(this, STDOUT_STREAM_VTT.p() as *const *const rt::Table);
        ios::destroy((this as *mut u8).add(offset_of!(Self, base)) as *mut ios);
    }

    #[inline]
    pub unsafe fn destroy_base(this: *mut Self, vtt: *const *const rt::Table) {
        (*this).vptr = *vtt;
        *(rt::virtual_base::<Self, u8>(this, -3) as *mut *const rt::Table) = *vtt.add(5);
        RecursiveMutexGuard::destroy(&raw mut (*this).mutex_guard);
        OFStream::destroy_base(this as *mut OFStream, vtt.add(1));
    }
}

rt::forward!(StdoutStream as Destroy<(), (), (), 0, 0, 0>: destroy(this: *mut Self) = Self::destroy);

impl StdoutStream {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        ios::construct((this as *mut u8).add(offset_of!(Self, base)) as *mut ios);
        Self::construct_base(this, STDOUT_STREAM_VTT.p() as *const *const rt::Table);
    }

    #[inline]
    pub unsafe fn construct_base(this: *mut Self, vtt: *const *const rt::Table) {
        OFStream::construct_base(this as *mut OFStream, vtt.add(1), *stdout.p());
        (*this).vptr = *vtt;
        *(rt::virtual_base::<Self, u8>(this, -3) as *mut *const rt::Table) = *vtt.add(5);
        (*this).mutex_guard = RecursiveMutexGuard::new(Self::get_stdout_mutex());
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
    unsafe fn destroy(this: *mut StdoutStream) { StdoutStream::destroy(this) }
}

unsafe extern "C" fn stdout_stream_vtt_destroy(p0: *mut OFStream) { OFStream::destroy(p0) }
unsafe extern "C" fn stdout_stream_vtt_delete(p0: *mut OFStream) {
    OFStream::destroy(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn stdout_stream_vtt_destroy_2(p0: *mut ios) {
    OFStream::destroy((p0 as *mut u8).sub(88) as *mut OFStream)
}
unsafe extern "C" fn stdout_stream_vtt_delete_2(p0: *mut ios) {
    OFStream::destroy((p0 as *mut u8).sub(88) as *mut OFStream);
    rt::operator_delete((p0 as *mut u8).sub(88) as *mut rt::c_void);
}
unsafe extern "C" fn stdout_stream_vtt_destroy_3(p0: *mut ostream) { ostream::destroy(p0) }
unsafe extern "C" fn stdout_stream_vtt_delete_3(p0: *mut ostream) {
    ostream::destroy(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn stdout_stream_vtt_destroy_4(p0: *mut ios) {
    ostream::destroy((p0 as *mut u8).sub(88) as *mut ostream)
}
unsafe extern "C" fn stdout_stream_vtt_delete_4(p0: *mut ios) {
    ostream::destroy((p0 as *mut u8).sub(88) as *mut ostream);
    rt::operator_delete((p0 as *mut u8).sub(88) as *mut rt::c_void);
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
        type_info: std::ptr::null(),
        slots: OFStreamVtable { destroy: stdout_stream_vtt_destroy, delete: stdout_stream_vtt_delete },
    },
    rt::VTableOf {
        offsets: [-88],
        offset_to_top: -88,
        type_info: std::ptr::null(),
        slots: IosVtable { destroy: stdout_stream_vtt_destroy_2, delete: stdout_stream_vtt_delete_2 },
    },
    rt::VTableOf {
        offsets: [88],
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: OstreamVtable { destroy: stdout_stream_vtt_destroy_3, delete: stdout_stream_vtt_delete_3 },
    },
    rt::VTableOf {
        offsets: [-88],
        offset_to_top: -88,
        type_info: std::ptr::null(),
        slots: IosVtable { destroy: stdout_stream_vtt_destroy_4, delete: stdout_stream_vtt_delete_4 },
    },
));
pub static STDOUT_STREAM_VTT: rt::Const<[*const rt::Table; 6]> = rt::Const::new([
    rt::table!(STDOUT_STREAM_VTABLE),
    rt::table!(STDOUT_STREAM_VTT_TABLES),
    rt::table!(STDOUT_STREAM_VTT_TABLES, 2),
    rt::table!(STDOUT_STREAM_VTT_TABLES, 3),
    rt::table!(STDOUT_STREAM_VTT_TABLES, 1),
    rt::table!(STDOUT_STREAM_VTABLE, 1),
]);

unsafe extern "C" fn stdout_stream_vtable_destroy(p0: *mut StdoutStream) { StdoutStream::destroy(p0) }
unsafe extern "C" fn stdout_stream_vtable_delete(p0: *mut StdoutStream) {
    StdoutStream::destroy(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn stdout_stream_vtable_destroy_2(p0: *mut ios) {
    StdoutStream::destroy((p0 as *mut u8).sub(offset_of!(StdoutStream, base)) as *mut StdoutStream)
}
unsafe extern "C" fn stdout_stream_vtable_delete_2(p0: *mut ios) {
    StdoutStream::destroy((p0 as *mut u8).sub(offset_of!(StdoutStream, base)) as *mut StdoutStream);
    rt::operator_delete((p0 as *mut u8).sub(offset_of!(StdoutStream, base)) as *mut rt::c_void);
}
pub static STDOUT_STREAM_VTABLE: rt::Const<(rt::VTableOf<StdoutStreamVtable, 1>, rt::VTableOf<IosVtable, 1>)> =
    rt::Const::new((
        rt::VTableOf {
            offsets: [offset_of!(StdoutStream, base) as isize],
            offset_to_top: 0,
            type_info: std::ptr::null(),
            slots: StdoutStreamVtable { destroy: stdout_stream_vtable_destroy, delete: stdout_stream_vtable_delete },
        },
        rt::VTableOf {
            offsets: [-(offset_of!(StdoutStream, base) as isize)],
            offset_to_top: -(offset_of!(StdoutStream, base) as isize),
            type_info: std::ptr::null(),
            slots: IosVtable { destroy: stdout_stream_vtable_destroy_2, delete: stdout_stream_vtable_delete_2 },
        },
    ));

rt::forward!(StdoutStream as Construct: construct(this: *mut Self) = Self::construct);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StderrStream {
    pub vptr: *const rt::Table,
    pub buf: OFStreamBase,
    pub mutex_guard: RecursiveMutexGuard,
    pub base: ios,
}

impl StderrStream {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        Self::destroy_base(this, STDERR_STREAM_VTT.p() as *const *const rt::Table);
        ios::destroy((this as *mut u8).add(offset_of!(Self, base)) as *mut ios);
    }

    #[inline]
    pub unsafe fn destroy_base(this: *mut Self, vtt: *const *const rt::Table) {
        (*this).vptr = *vtt;
        *(rt::virtual_base::<Self, u8>(this, -3) as *mut *const rt::Table) = *vtt.add(5);
        RecursiveMutexGuard::destroy(&raw mut (*this).mutex_guard);
        OFStream::destroy_base(this as *mut OFStream, vtt.add(1));
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        ios::construct((this as *mut u8).add(offset_of!(Self, base)) as *mut ios);
        Self::construct_base(this, STDERR_STREAM_VTT.p() as *const *const rt::Table);
    }

    #[inline]
    pub unsafe fn construct_base(this: *mut Self, vtt: *const *const rt::Table) {
        OFStream::construct_base(this as *mut OFStream, vtt.add(1), *stderr.p());
        (*this).vptr = *vtt;
        *(rt::virtual_base::<Self, u8>(this, -3) as *mut *const rt::Table) = *vtt.add(5);
        (*this).mutex_guard = RecursiveMutexGuard::new(StdoutStream::get_stdout_mutex());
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
    unsafe fn destroy(this: *mut StderrStream) { StderrStream::destroy(this) }
}

unsafe extern "C" fn stderr_stream_vtt_destroy(p0: *mut OFStream) { OFStream::destroy(p0) }
unsafe extern "C" fn stderr_stream_vtt_delete(p0: *mut OFStream) {
    OFStream::destroy(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn stderr_stream_vtt_destroy_2(p0: *mut ios) {
    OFStream::destroy((p0 as *mut u8).sub(88) as *mut OFStream)
}
unsafe extern "C" fn stderr_stream_vtt_delete_2(p0: *mut ios) {
    OFStream::destroy((p0 as *mut u8).sub(88) as *mut OFStream);
    rt::operator_delete((p0 as *mut u8).sub(88) as *mut rt::c_void);
}
unsafe extern "C" fn stderr_stream_vtt_destroy_3(p0: *mut ostream) { ostream::destroy(p0) }
unsafe extern "C" fn stderr_stream_vtt_delete_3(p0: *mut ostream) {
    ostream::destroy(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn stderr_stream_vtt_destroy_4(p0: *mut ios) {
    ostream::destroy((p0 as *mut u8).sub(88) as *mut ostream)
}
unsafe extern "C" fn stderr_stream_vtt_delete_4(p0: *mut ios) {
    ostream::destroy((p0 as *mut u8).sub(88) as *mut ostream);
    rt::operator_delete((p0 as *mut u8).sub(88) as *mut rt::c_void);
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
        type_info: std::ptr::null(),
        slots: OFStreamVtable { destroy: stderr_stream_vtt_destroy, delete: stderr_stream_vtt_delete },
    },
    rt::VTableOf {
        offsets: [-88],
        offset_to_top: -88,
        type_info: std::ptr::null(),
        slots: IosVtable { destroy: stderr_stream_vtt_destroy_2, delete: stderr_stream_vtt_delete_2 },
    },
    rt::VTableOf {
        offsets: [88],
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: OstreamVtable { destroy: stderr_stream_vtt_destroy_3, delete: stderr_stream_vtt_delete_3 },
    },
    rt::VTableOf {
        offsets: [-88],
        offset_to_top: -88,
        type_info: std::ptr::null(),
        slots: IosVtable { destroy: stderr_stream_vtt_destroy_4, delete: stderr_stream_vtt_delete_4 },
    },
));
pub static STDERR_STREAM_VTT: rt::Const<[*const rt::Table; 6]> = rt::Const::new([
    rt::table!(STDERR_STREAM_VTABLE),
    rt::table!(STDERR_STREAM_VTT_TABLES),
    rt::table!(STDERR_STREAM_VTT_TABLES, 2),
    rt::table!(STDERR_STREAM_VTT_TABLES, 3),
    rt::table!(STDERR_STREAM_VTT_TABLES, 1),
    rt::table!(STDERR_STREAM_VTABLE, 1),
]);

unsafe extern "C" fn stderr_stream_vtable_destroy(p0: *mut StderrStream) { StderrStream::destroy(p0) }
unsafe extern "C" fn stderr_stream_vtable_delete(p0: *mut StderrStream) {
    StderrStream::destroy(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn stderr_stream_vtable_destroy_2(p0: *mut ios) {
    StderrStream::destroy((p0 as *mut u8).sub(offset_of!(StderrStream, base)) as *mut StderrStream)
}
unsafe extern "C" fn stderr_stream_vtable_delete_2(p0: *mut ios) {
    StderrStream::destroy((p0 as *mut u8).sub(offset_of!(StderrStream, base)) as *mut StderrStream);
    rt::operator_delete((p0 as *mut u8).sub(offset_of!(StderrStream, base)) as *mut rt::c_void);
}
pub static STDERR_STREAM_VTABLE: rt::Const<(rt::VTableOf<StderrStreamVtable, 1>, rt::VTableOf<IosVtable, 1>)> =
    rt::Const::new((
        rt::VTableOf {
            offsets: [offset_of!(StderrStream, base) as isize],
            offset_to_top: 0,
            type_info: std::ptr::null(),
            slots: StderrStreamVtable { destroy: stderr_stream_vtable_destroy, delete: stderr_stream_vtable_delete },
        },
        rt::VTableOf {
            offsets: [-(offset_of!(StderrStream, base) as isize)],
            offset_to_top: -(offset_of!(StderrStream, base) as isize),
            type_info: std::ptr::null(),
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
    pub separator: *const i8,
    pub start_bracket: *const i8,
    pub end_bracket: *const i8,
}

impl<T: Copy> PrintIteratorRange<T> {
    #[inline]
    pub unsafe fn new(start: T, end: T) -> Self {
        Self { start, end, separator: c", ".as_ptr(), start_bracket: c"[".as_ptr(), end_bracket: c"]".as_ptr() }
    }
}

impl<T: Copy> PrintIteratorRange<__wrap_iter<*const T>> {
    #[inline]
    pub unsafe fn without_brackets(this: *mut Self) -> *mut Self {
        (*this).start_bracket = rt::EMPTY.as_ptr();
        (*this).end_bracket = rt::EMPTY.as_ptr();
        this
    }
}

/// Print any collection which can be iterated via std::begin and std::end.
/// {Iterator} is the common type of {std::begin} and {std::end} called on a
/// {const T&}. This function is only instantiable if that type exists.
pub unsafe fn print_collection<T: Copy, U: Copy, T_2: Copy>(collection: T) -> PrintIteratorRange<U>
where
    T: Begin<U, T_2> + End<U, T_2>,
{
    PrintIteratorRange::new(<T as Begin<U, T_2>>::begin(collection), <T as End<U, T_2>>::end(collection))
}

pub unsafe fn print_collection_liftoff_var_state(
    collection: *const SmallZoneVector<LiftoffVarState, 16>,
) -> PrintIteratorRange<*const LiftoffVarState> {
    PrintIteratorRange::new(
        begin_small_zone_vector::<LiftoffVarState, 16>(collection),
        end_small_zone_vector::<LiftoffVarState, 16>(collection),
    )
}

pub trait PrintSimd128<T>: Sized {
    unsafe fn print_simd128(os: *mut ostream, simd: *const T) -> *mut ostream;
}

pub unsafe fn print_register_representation(
    os: *mut ostream,
    range: *const PrintIteratorRange<*const RegisterRepresentation>,
) -> *mut ostream {
    let mut separator: *const i8 = rt::EMPTY.as_ptr();
    print_str(os, (*range).start_bracket);
    let mut it = (*range).start;
    while it != (*range).end {
        print_maybe_register_representation(print_str(os, separator), (*it).base);
        it = it.add(1);
        separator = (*range).separator;
    }
    print_str(os, (*range).end_bracket);
    os
}

pub unsafe fn print_liftoff_var_state(
    os: *mut ostream,
    range: *const PrintIteratorRange<*const LiftoffVarState>,
) -> *mut ostream {
    let mut separator: *const i8 = rt::EMPTY.as_ptr();
    print_str(os, (*range).start_bracket);
    let mut it = (*range).start;
    while it != (*range).end {
        liftoff_assembler::print_liftoff_var_state(print_str(os, separator), *it);
        it = it.add(1);
        separator = (*range).separator;
    }
    print_str(os, (*range).end_bracket);
    os
}

pub unsafe fn print_i32<T: Copy>(os: *mut ostream, range: *const PrintIteratorRange<*mut T>) -> *mut ostream
where
    ostream: Shl<T>,
{
    let mut separator: *const i8 = rt::EMPTY.as_ptr();
    print_str(os, (*range).start_bracket);
    let mut it = (*range).start;
    while it != (*range).end {
        <ostream as Shl<T>>::shl(print_str(os, separator), *it);
        it = it.add(1);
        separator = (*range).separator;
    }
    print_str(os, (*range).end_bracket);
    os
}

#[cfg(feature = "unittests")]
pub unsafe fn print_field_type<T: Copy>(
    os: *mut ostream,
    range: *const PrintIteratorRange<__wrap_iter<*const T>>,
) -> *mut ostream
where
    T: Print,
{
    let mut separator: *const i8 = rt::EMPTY.as_ptr();
    print_str(os, (*range).start_bracket);
    let mut it = (*range).start;
    while !eq_wrap_iter_wrap_iter::<T>(it, (*range).end) {
        print_array_type::<T>(print_str(os, separator), it.deref());
        __wrap_iter::<*const T>::inc(&raw mut it);
        separator = (*range).separator;
    }
    print_str(os, (*range).end_bracket);
    os
}

pub unsafe fn print_float32<T: Copy>(os: *mut ostream, range: *const PrintIteratorRange<*mut T>) -> *mut ostream
where
    *mut ostream: PrintSimd128<T>,
{
    let mut separator: *const i8 = rt::EMPTY.as_ptr();
    print_str(os, (*range).start_bracket);
    let mut it = (*range).start;
    while it != (*range).end {
        <*mut ostream as PrintSimd128<T>>::print_simd128(print_str(os, separator), it);
        it = it.add(1);
        separator = (*range).separator;
    }
    print_str(os, (*range).end_bracket);
    os
}

rt::forward!(*mut ostream as PrintArrayType<*const PrintIteratorRange<*mut i32>, *mut i32>: print_array_type(os: Self, range: *const PrintIteratorRange<*mut i32>) -> Self = print_i32::<i32>);
rt::forward!(*mut ostream as PrintArrayType<*const PrintIteratorRange<*mut usize>, *mut usize>: print_array_type(os: Self, range: *const PrintIteratorRange<*mut usize>) -> Self = print_i32::<usize>);
rt::forward!(*mut ostream as PrintArrayType<*const PrintIteratorRange<*mut Float32>, *mut Float32>: print_array_type(os: Self, range: *const PrintIteratorRange<*mut Float32>) -> Self = print_float32::<Float32>);
#[cfg(feature = "unittests")]
rt::forward!(*mut ostream as PrintArrayType<*const PrintIteratorRange<*mut Simd128>, *mut Simd128>: print_array_type(os: Self, range: *const PrintIteratorRange<*mut Simd128>) -> Self = print_float32::<Simd128>);

impl DbgStreamBuf {
    pub unsafe fn construct(this: *mut Self) {
        streambuf::construct(this as *mut streambuf);
        (*this).base.vptr = rt::table!(DBG_STREAM_BUF_VTABLE);
        streambuf::setp(
            this as *mut streambuf,
            &raw mut (*this).data as *mut i8,
            (&raw mut (*this).data as *mut i8).add(rt::len(&raw const (*this).data)),
        );
    }

    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = rt::table!(DBG_STREAM_BUF_VTABLE);
        ((**(this as *const *const DbgStreamBufVtable)).sync)(this);
        streambuf::destroy(this as *mut streambuf);
    }

    pub unsafe fn overflow(this: *mut Self, c: i32) -> i32 { 0 }

    pub unsafe fn sync(this: *mut Self) -> i32 { 0 }
}

impl DbgStdoutStream {
    pub unsafe fn construct(this: *mut Self) {
        ios::construct((this as *mut u8).add(offset_of!(Self, base)) as *mut ios);
        Self::construct_base(this, DBG_STDOUT_STREAM_VTT.p() as *const *const rt::Table);
    }

    pub unsafe fn construct_base(this: *mut Self, vtt: *const *const rt::Table) {
        (*this).vptr = *vtt;
        *(rt::virtual_base::<Self, u8>(this, -3) as *mut *const rt::Table) = *vtt.add(3);
        ostream::construct_base_with_sb(this as *mut ostream, vtt.add(1), &raw mut (*this).streambuf as *mut streambuf);
        (*this).vptr = *vtt;
        *(rt::virtual_base::<Self, u8>(this, -3) as *mut *const rt::Table) = *vtt.add(3);
        DbgStreamBuf::construct(&raw mut (*this).streambuf);
    }
}

impl OFStreamBase {
    pub unsafe fn construct(this: *mut Self, f: *mut IOFILE) {
        streambuf::construct(this as *mut streambuf);
        (*this).base.vptr = rt::table!(OF_STREAM_BASE_VTABLE);
        (*this).f = f;
    }

    pub unsafe fn sync(this: *mut Self) -> i32 {
        fflush((*this).f);
        0
    }

    pub unsafe fn overflow(this: *mut Self, c: i32) -> i32 { if c != -1 { fputc(c, (*this).f) } else { c } }

    pub unsafe fn xsputn(this: *mut Self, s: *const i8, n: isize) -> isize {
        fwrite(s as *const rt::c_void, 1, n as usize, (*this).f) as isize
    }
}

impl OFStream {
    pub unsafe fn construct(this: *mut Self, f: *mut IOFILE) {
        ios::construct((this as *mut u8).add(offset_of!(Self, base)) as *mut ios);
        Self::construct_base(this, OF_STREAM_VTT.p() as *const *const rt::Table, f);
    }

    pub unsafe fn construct_base(this: *mut Self, vtt: *const *const rt::Table, f: *mut IOFILE) {
        ostream::construct_base_with_sb(this as *mut ostream, vtt.add(1), std::ptr::null_mut::<streambuf>());
        (*this).vptr = *vtt;
        *(rt::virtual_base::<Self, u8>(this, -3) as *mut *const rt::Table) = *vtt.add(3);
        OFStreamBase::construct(&raw mut (*this).buf, f);
        ios::rdbuf_with_sb(rt::virtual_base::<Self, ios>(this, -3), &raw mut (*this).buf as *mut streambuf);
    }
}

impl StdoutStream {
    pub unsafe fn get_stdout_mutex() -> *mut RecursiveMutex {
        if GET_STDOUT_MUTEX_OBJECT_GUARD.begin() {
            LeakyObject::<RecursiveMutex>::construct(GET_STDOUT_MUTEX_OBJECT.p());
            GET_STDOUT_MUTEX_OBJECT_GUARD.end();
        }
        LeakyObject::<RecursiveMutex>::get(GET_STDOUT_MUTEX_OBJECT.p())
    }
}

pub static GET_STDOUT_MUTEX_OBJECT: rt::Global<LeakyObject<RecursiveMutex>> = rt::Global::zeroed();

pub static GET_STDOUT_MUTEX_OBJECT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

/// Locale-independent predicates.
pub unsafe fn is_print(c: u16) -> bool { 0x20 <= c && c <= 0x7E }

pub unsafe fn is_space(c: u16) -> bool { (9 <= c && c <= 0xD) || c == 0x20 }

pub unsafe fn is_ok(c: u16) -> bool { (is_print(c) || is_space(c)) && c != 92 }

pub unsafe fn print_uc16(os: *mut ostream, c: u16, pred: Option<unsafe fn(u16) -> bool>) -> *mut ostream {
    rt::local!(buf, [i8; 10]);
    let format: *const i8 = if rt::known(pred)(c) {
        c"%c".as_ptr()
    } else {
        (if c <= 0xFF { rt::literal(b"\\x%02x\0") } else { rt::literal(b"\\u%04x\0") }) as *const i8
    };
    rt::snprintf(buf as *mut i8, rt::len(buf), format, rt::va!(c as i32));
    print_str(os, buf as *const i8)
}

pub unsafe fn print_uc16_for_json(os: *mut ostream, c: u16, pred: Option<unsafe fn(u16) -> bool>) -> *mut ostream {
    // JSON does not allow \x99; must use \u0099.
    rt::local!(buf, [i8; 10]);
    let format: *const i8 = if rt::known(pred)(c) { c"%c".as_ptr() } else { c"\\u%04x".as_ptr() };
    rt::snprintf(buf as *mut i8, rt::len(buf), format, rt::va!(c as i32));
    print_str(os, buf as *const i8)
}

pub unsafe fn print_uc32(os: *mut ostream, c: i32, pred: Option<unsafe fn(u16) -> bool>) -> *mut ostream {
    if c <= String::MAX_UTF16_CODE_UNIT {
        return print_uc16(os, c as u16, pred);
    }
    rt::local!(buf, [i8; 13]);
    rt::snprintf(buf as *mut i8, rt::len(buf), c"\\u{%06x}".as_ptr(), rt::va!(c));
    print_str(os, buf as *const i8)
}

/// Writes the given character to the output escaping everything outside of
/// printable/space ASCII range. Additionally escapes '\' making escaping
/// reversible.
pub unsafe fn print_as_reversibly_escaped_uc16(os: *mut ostream, c: *const AsReversiblyEscapedUC16) -> *mut ostream {
    print_uc16(os, (*c).value, Some(is_ok))
}

pub unsafe fn print_as_escaped_uc16_for_json(os: *mut ostream, c: *const AsEscapedUC16ForJSON) -> *mut ostream {
    if (*c).value == b'\n' as u16 {
        return print_str(os, c"\\n".as_ptr());
    }
    if (*c).value == 13 {
        return print_str(os, c"\\r".as_ptr());
    }
    if (*c).value == 9 {
        return print_str(os, c"\\t".as_ptr());
    }
    if (*c).value == b'"' as u16 {
        return print_str(os, c"\\\"".as_ptr());
    }
    print_uc16_for_json(os, (*c).value, Some(is_ok))
}

/// Writes the given character to the output escaping everything outside
/// of printable ASCII range.
pub unsafe fn print_as_uc16(os: *mut ostream, c: *const AsUC16) -> *mut ostream {
    print_uc16(os, (*c).value, Some(is_print))
}

/// Writes the given character to the output escaping everything outside
/// of printable ASCII range.
pub unsafe fn print_as_uc32(os: *mut ostream, c: *const AsUC32) -> *mut ostream {
    print_uc32(os, (*c).value, Some(is_print))
}

pub unsafe fn print_as_hex(os: *mut ostream, hex: *const AsHex) -> *mut ostream {
    // Each byte uses up to two characters. Plus two characters for the prefix,
    // plus null terminator.
    rt::local!(buf, [i8; 3 + size_of::<usize>() * 2]);
    rt::snprintf(
        buf as *mut i8,
        MAX_HEX_LENGTH,
        c"%s%.*lx".as_ptr(),
        rt::va!(
            if (*hex).with_prefix { c"0x".as_ptr() } else { rt::EMPTY.as_ptr() },
            (*hex).min_width as i32,
            (*hex).value
        ),
    );
    print_str(os, buf as *const i8)
}

pub const MAX_HEX_LENGTH: usize = 3 + size_of::<usize>() * 2;

pub unsafe fn print_as_hex_bytes(os: *mut ostream, hex: *const AsHexBytes) -> *mut ostream {
    let mut bytes = (*hex).min_bytes;
    while (bytes as usize) < size_of::<usize>() && (*hex).value >> (bytes as i32 * 8) != 0 {
        bytes += 1;
    }
    for b in 0..bytes {
        if b != 0 {
            print_str(os, c" ".as_ptr());
        }
        let printed_byte =
            if matches!((*hex).byte_order, ByteOrder::LittleEndian) { b as i32 } else { bytes as i32 - b as i32 - 1 }
                as u8;
        print_as_hex(os, &AsHex::new((*hex).value.wrapping_shr((8 * printed_byte as i32) as u32) & 0xFF, 2, false));
    }
    os
}
