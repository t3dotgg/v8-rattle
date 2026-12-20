// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/utils/ostreams.cc, src/utils/ostreams.h

use crate::copies::lib::__ostream::basic_ostream::{op_shl_char_traits_i8_i8_ptr, ostream, ostream_vtable};
use crate::imports::{fflush, fputc, fwrite, stderr, stdout};
use crate::lib::__ios::fpos::streampos;
use crate::lib::__iterator::access::{
    __Cr_begin_T_42_2cdf5, __Cr_begin_T_42_7ba89, __Cr_begin_T_42_ce755, __Cr_begin_T_42_cfe99, __Cr_end_T_57_2fee9,
    __Cr_end_T_57_b3359, __Cr_end_T_57_b37cf, __Cr_end_T_57_eb96f,
};
use crate::lib::__iterator::wrap_iter::__wrap_iter;
use crate::lib::__locale_dir::locale::locale;
use crate::lib::__memory::allocator::allocator;
use crate::lib::__vector::vector::__Cr_vector_a38e9;
use crate::lib::ios::{ios, ios_base_seekdir, ios_vtable};
use crate::lib::streambuf::streambuf;
use crate::lib::string::basic_string;
use crate::lib::x86_64_linux_gnu::bits::types::struct_FILE::_IO_FILE;
use crate::src::base::lazy_instance::LeakyObject;
use crate::src::base::platform::mutex::{LockGuard, RecursiveMutex};
use crate::src::base::vector::{base_Vector_02473, base_Vector_d161b};
use crate::src::common::globals::kSystemPointerHexDigits;
use crate::src::compiler::turboshaft::representations::{RegisterRepresentation, op_shl_MaybeRegisterRepresentation};
use crate::src::objects::string::String_;
use crate::src::wasm::baseline::liftoff_varstate::LiftoffVarState;
use crate::src::zone::zone_containers::SmallZoneVector;
use rt::offset_of;

impl DbgStreamBuf {
    pub unsafe fn ctor(this: *mut Self) {
        streambuf::ctor(this as *mut streambuf);
        (*this).base.vptr = &raw const DbgStreamBuf_VTABLE.0.0.slots as *const rt::Table;
        streambuf::setp(
            this as *mut streambuf,
            &raw mut (*this).data_ as *mut i8,
            (&raw mut (*this).data_ as *mut i8).add(size_of::<[i8; 256]>()),
        );
    }

    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.vptr = &raw const DbgStreamBuf_VTABLE.0.0.slots as *const rt::Table;
        ((**(this as *const *const DbgStreamBuf_vtable)).sync)(this);
        streambuf::dtor(this as *mut streambuf);
    }

    pub unsafe fn overflow(this: *mut Self, c: i32) -> i32 { 0 }

    pub unsafe fn sync(this: *mut Self) -> i32 { 0 }
}

impl DbgStdoutStream {
    pub unsafe fn ctor(this: *mut Self) {
        ios::ctor((this as *mut u8).add(offset_of!(Self, base)) as *mut ios);
        Self::ctor_base(this, DbgStdoutStream_VTT.p() as *const *const rt::Table);
    }

    pub unsafe fn ctor_base(this: *mut Self, vtt: *const *const rt::Table) {
        (*this).vptr = *vtt;
        *(rt::virtual_base::<Self, u8>(this, -3) as *mut *const rt::Table) = *vtt.add(3);
        ostream::ctor_base_streambuf_ptr(
            this as *mut ostream,
            vtt.add(1),
            &raw mut (*this).streambuf_ as *mut streambuf,
        );
        (*this).vptr = *vtt;
        *(rt::virtual_base::<Self, u8>(this, -3) as *mut *const rt::Table) = *vtt.add(3);
        DbgStreamBuf::ctor(&raw mut (*this).streambuf_);
    }
}

impl OFStreamBase {
    pub unsafe fn ctor(this: *mut Self, f: *mut _IO_FILE) {
        streambuf::ctor(this as *mut streambuf);
        (*this).base.vptr = &raw const OFStreamBase_VTABLE.0.0.slots as *const rt::Table;
        (*this).f_ = f;
    }

    pub unsafe fn sync(this: *mut Self) -> i32 {
        fflush((*this).f_);
        0
    }

    pub unsafe fn overflow(this: *mut Self, c: i32) -> i32 { if c != -1 { fputc(c, (*this).f_) } else { c } }

    pub unsafe fn xsputn(this: *mut Self, s: *const i8, n: isize) -> isize {
        fwrite(s as *const rt::c_void, 1, n as usize, (*this).f_) as isize
    }
}

impl OFStream {
    pub unsafe fn ctor(this: *mut Self, f: *mut _IO_FILE) {
        ios::ctor((this as *mut u8).add(offset_of!(Self, base)) as *mut ios);
        Self::ctor_base(this, OFStream_VTT.p() as *const *const rt::Table, f);
    }

    pub unsafe fn ctor_base(this: *mut Self, vtt: *const *const rt::Table, f: *mut _IO_FILE) {
        ostream::ctor_base_streambuf_ptr(this as *mut ostream, vtt.add(1), std::ptr::null_mut::<streambuf>());
        (*this).vptr = *vtt;
        *(rt::virtual_base::<Self, u8>(this, -3) as *mut *const rt::Table) = *vtt.add(3);
        OFStreamBase::ctor(&raw mut (*this).buf_, f);
        ios::rdbuf_streambuf_ptr(rt::virtual_base::<Self, ios>(this, -3), &raw mut (*this).buf_ as *mut streambuf);
    }
}

pub static StdoutStream_GetStdoutMutex_object: rt::Global<LeakyObject<RecursiveMutex>> = rt::Global::zeroed();

pub static StdoutStream_GetStdoutMutex_object_guard: rt::StaticGuard = rt::StaticGuard::new();

impl StdoutStream {
    pub unsafe fn GetStdoutMutex() -> *mut RecursiveMutex {
        if StdoutStream_GetStdoutMutex_object_guard.begin() {
            LeakyObject::<RecursiveMutex>::base_ctor_233_b60cc(StdoutStream_GetStdoutMutex_object.p());
            StdoutStream_GetStdoutMutex_object_guard.end();
        }
        LeakyObject::<RecursiveMutex>::base_get_79fc9(StdoutStream_GetStdoutMutex_object.p())
    }
}

/// Locale-independent predicates.
pub unsafe fn IsPrint(c: u16) -> bool { 0x20 <= c && c <= 0x7E }

pub unsafe fn IsSpace(c: u16) -> bool { (9 <= c && c <= 0xD) || c == 0x20 }

pub unsafe fn IsOK(c: u16) -> bool { (IsPrint(c) || IsSpace(c)) && c != 92 }

pub unsafe fn PrintUC16(os: *mut ostream, c: u16, pred: Option<unsafe fn(u16) -> bool>) -> *mut ostream {
    rt::local!(buf, [i8; 10]);
    let format: *const i8 = if rt::known(pred)(c) {
        c"%c".as_ptr()
    } else {
        (if c <= 0xFF { rt::literal(b"\\x%02x\0") } else { rt::literal(b"\\u%04x\0") }) as *const i8
    };
    rt::snprintf(buf as *mut i8, size_of::<[i8; 10]>(), format, rt::va!(c as i32));
    op_shl_char_traits_i8_i8_ptr(os, buf as *const i8)
}

pub unsafe fn PrintUC16ForJSON(os: *mut ostream, c: u16, pred: Option<unsafe fn(u16) -> bool>) -> *mut ostream {
    // JSON does not allow \x99; must use \u0099.
    rt::local!(buf, [i8; 10]);
    let format: *const i8 = if rt::known(pred)(c) { c"%c".as_ptr() } else { c"\\u%04x".as_ptr() };
    rt::snprintf(buf as *mut i8, size_of::<[i8; 10]>(), format, rt::va!(c as i32));
    op_shl_char_traits_i8_i8_ptr(os, buf as *const i8)
}

pub unsafe fn PrintUC32(os: *mut ostream, c: i32, pred: Option<unsafe fn(u16) -> bool>) -> *mut ostream {
    if c <= String_::kMaxUtf16CodeUnit {
        return PrintUC16(os, c as u16, pred);
    }
    rt::local!(buf, [i8; 13]);
    rt::snprintf(buf as *mut i8, size_of::<[i8; 13]>(), c"\\u{%06x}".as_ptr(), rt::va!(c));
    op_shl_char_traits_i8_i8_ptr(os, buf as *const i8)
}

/// Writes the given character to the output escaping everything outside of
/// printable/space ASCII range. Additionally escapes '\' making escaping
/// reversible.
pub unsafe fn op_shl_AsReversiblyEscapedUC16_ref(os: *mut ostream, c: *const AsReversiblyEscapedUC16) -> *mut ostream {
    PrintUC16(os, (*c).value, Some(IsOK))
}

pub unsafe fn op_shl_AsEscapedUC16ForJSON_ref(os: *mut ostream, c: *const AsEscapedUC16ForJSON) -> *mut ostream {
    if (*c).value == b'\n' as u16 {
        return op_shl_char_traits_i8_i8_ptr(os, c"\\n".as_ptr());
    }
    if (*c).value == 13 {
        return op_shl_char_traits_i8_i8_ptr(os, c"\\r".as_ptr());
    }
    if (*c).value == 9 {
        return op_shl_char_traits_i8_i8_ptr(os, c"\\t".as_ptr());
    }
    if (*c).value == b'"' as u16 {
        return op_shl_char_traits_i8_i8_ptr(os, c"\\\"".as_ptr());
    }
    PrintUC16ForJSON(os, (*c).value, Some(IsOK))
}

/// Writes the given character to the output escaping everything outside
/// of printable ASCII range.
pub unsafe fn op_shl_AsUC16_ref(os: *mut ostream, c: *const AsUC16) -> *mut ostream {
    PrintUC16(os, (*c).value, Some(IsPrint))
}

/// Writes the given character to the output escaping everything outside
/// of printable ASCII range.
pub unsafe fn op_shl_AsUC32_ref(os: *mut ostream, c: *const AsUC32) -> *mut ostream {
    PrintUC32(os, (*c).value, Some(IsPrint))
}

pub unsafe fn op_shl(os: *mut ostream, hex: *const AsHex) -> *mut ostream {
    // Each byte uses up to two characters. Plus two characters for the prefix,
    // plus null terminator.
    rt::local!(buf, [i8; 3 + size_of::<usize>() * 2]);
    rt::snprintf(
        buf as *mut i8,
        op_shl_kMaxHexLength,
        c"%s%.*lx".as_ptr(),
        rt::va!(
            if (*hex).with_prefix { c"0x".as_ptr() } else { rt::EMPTY.as_ptr() },
            (*hex).min_width as i32,
            (*hex).value
        ),
    );
    op_shl_char_traits_i8_i8_ptr(os, buf as *const i8)
}

pub const op_shl_kMaxHexLength: usize = 3 + size_of::<usize>() * 2;

pub unsafe fn op_shl_AsHexBytes_ref(os: *mut ostream, hex: *const AsHexBytes) -> *mut ostream {
    let mut bytes = (*hex).min_bytes;
    while (bytes as usize) < size_of::<usize>() && (*hex).value >> (bytes as i32 * 8) != 0 {
        bytes += 1;
    }
    for b in 0..bytes {
        if b != 0 {
            op_shl_char_traits_i8_i8_ptr(os, c" ".as_ptr());
        }
        let printed_byte =
            if (*hex).byte_order == AsHexBytes::kLittleEndian { b as i32 } else { bytes as i32 - b as i32 - 1 } as u8;
        op_shl(os, &AsHex::new((*hex).value.wrapping_shr((8 * printed_byte as i32) as u32) & 0xFF, 2, false));
    }
    os
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OFStreamBase {
    pub base: streambuf,
    pub f_: *mut _IO_FILE,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OFStreamBase_vtable {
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

unsafe extern "C" fn OFStreamBase_VTABLE_0(p0: *mut OFStreamBase) { OFStreamBase::dtor(p0) }
unsafe extern "C" fn OFStreamBase_VTABLE_1(p0: *mut OFStreamBase) {
    OFStreamBase::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn OFStreamBase_VTABLE_2(p0: *mut OFStreamBase, p1: *const locale) {
    streambuf::imbue(p0 as *mut streambuf, p1)
}
unsafe extern "C" fn OFStreamBase_VTABLE_3(p0: *mut OFStreamBase, p1: *mut i8, p2: isize) -> *mut streambuf {
    streambuf::setbuf(p0 as *mut streambuf, p1, p2)
}
unsafe extern "C" fn OFStreamBase_VTABLE_4(p0: *mut OFStreamBase, p1: i64, p2: ios_base_seekdir, p3: u32) -> streampos {
    streambuf::seekoff(p0 as *mut streambuf, p1, p2, p3)
}
unsafe extern "C" fn OFStreamBase_VTABLE_5(p0: *mut OFStreamBase, p1: streampos, p2: u32) -> streampos {
    streambuf::seekpos(p0 as *mut streambuf, p1, p2)
}
unsafe extern "C" fn OFStreamBase_VTABLE_6(p0: *mut OFStreamBase) -> i32 { OFStreamBase::sync(p0) }
unsafe extern "C" fn OFStreamBase_VTABLE_7(p0: *mut OFStreamBase) -> isize {
    streambuf::showmanyc(p0 as *mut streambuf)
}
unsafe extern "C" fn OFStreamBase_VTABLE_8(p0: *mut OFStreamBase, p1: *mut i8, p2: isize) -> isize {
    streambuf::xsgetn(p0 as *mut streambuf, p1, p2)
}
unsafe extern "C" fn OFStreamBase_VTABLE_9(p0: *mut OFStreamBase) -> i32 { streambuf::underflow(p0 as *mut streambuf) }
unsafe extern "C" fn OFStreamBase_VTABLE_10(p0: *mut OFStreamBase) -> i32 { streambuf::uflow(p0 as *mut streambuf) }
unsafe extern "C" fn OFStreamBase_VTABLE_11(p0: *mut OFStreamBase, p1: i32) -> i32 {
    streambuf::pbackfail(p0 as *mut streambuf, p1)
}
unsafe extern "C" fn OFStreamBase_VTABLE_12(p0: *mut OFStreamBase, p1: *const i8, p2: isize) -> isize {
    OFStreamBase::xsputn(p0, p1, p2)
}
unsafe extern "C" fn OFStreamBase_VTABLE_13(p0: *mut OFStreamBase, p1: i32) -> i32 { OFStreamBase::overflow(p0, p1) }
pub static OFStreamBase_VTABLE: rt::Const<(rt::VTable<OFStreamBase_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: OFStreamBase_vtable {
        destroy: OFStreamBase_VTABLE_0,
        delete: OFStreamBase_VTABLE_1,
        imbue: OFStreamBase_VTABLE_2,
        setbuf: OFStreamBase_VTABLE_3,
        seekoff: OFStreamBase_VTABLE_4,
        seekpos: OFStreamBase_VTABLE_5,
        sync: OFStreamBase_VTABLE_6,
        showmanyc: OFStreamBase_VTABLE_7,
        xsgetn: OFStreamBase_VTABLE_8,
        underflow: OFStreamBase_VTABLE_9,
        uflow: OFStreamBase_VTABLE_10,
        pbackfail: OFStreamBase_VTABLE_11,
        xsputn: OFStreamBase_VTABLE_12,
        overflow: OFStreamBase_VTABLE_13,
    },
},));

impl OFStreamBase {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { streambuf::dtor(this as *mut streambuf); }
}

/// Output buffer and stream writing into debugger's command window.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DbgStreamBuf {
    pub base: streambuf,
    pub data_: [i8; 256],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DbgStreamBuf_vtable {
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

unsafe extern "C" fn DbgStreamBuf_VTABLE_0(p0: *mut DbgStreamBuf) { DbgStreamBuf::dtor(p0) }
unsafe extern "C" fn DbgStreamBuf_VTABLE_1(p0: *mut DbgStreamBuf) {
    DbgStreamBuf::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn DbgStreamBuf_VTABLE_2(p0: *mut DbgStreamBuf, p1: *const locale) {
    streambuf::imbue(p0 as *mut streambuf, p1)
}
unsafe extern "C" fn DbgStreamBuf_VTABLE_3(p0: *mut DbgStreamBuf, p1: *mut i8, p2: isize) -> *mut streambuf {
    streambuf::setbuf(p0 as *mut streambuf, p1, p2)
}
unsafe extern "C" fn DbgStreamBuf_VTABLE_4(p0: *mut DbgStreamBuf, p1: i64, p2: ios_base_seekdir, p3: u32) -> streampos {
    streambuf::seekoff(p0 as *mut streambuf, p1, p2, p3)
}
unsafe extern "C" fn DbgStreamBuf_VTABLE_5(p0: *mut DbgStreamBuf, p1: streampos, p2: u32) -> streampos {
    streambuf::seekpos(p0 as *mut streambuf, p1, p2)
}
unsafe extern "C" fn DbgStreamBuf_VTABLE_6(p0: *mut DbgStreamBuf) -> i32 { DbgStreamBuf::sync(p0) }
unsafe extern "C" fn DbgStreamBuf_VTABLE_7(p0: *mut DbgStreamBuf) -> isize {
    streambuf::showmanyc(p0 as *mut streambuf)
}
unsafe extern "C" fn DbgStreamBuf_VTABLE_8(p0: *mut DbgStreamBuf, p1: *mut i8, p2: isize) -> isize {
    streambuf::xsgetn(p0 as *mut streambuf, p1, p2)
}
unsafe extern "C" fn DbgStreamBuf_VTABLE_9(p0: *mut DbgStreamBuf) -> i32 { streambuf::underflow(p0 as *mut streambuf) }
unsafe extern "C" fn DbgStreamBuf_VTABLE_10(p0: *mut DbgStreamBuf) -> i32 { streambuf::uflow(p0 as *mut streambuf) }
unsafe extern "C" fn DbgStreamBuf_VTABLE_11(p0: *mut DbgStreamBuf, p1: i32) -> i32 {
    streambuf::pbackfail(p0 as *mut streambuf, p1)
}
unsafe extern "C" fn DbgStreamBuf_VTABLE_12(p0: *mut DbgStreamBuf, p1: *const i8, p2: isize) -> isize {
    streambuf::xsputn(p0 as *mut streambuf, p1, p2)
}
unsafe extern "C" fn DbgStreamBuf_VTABLE_13(p0: *mut DbgStreamBuf, p1: i32) -> i32 { DbgStreamBuf::overflow(p0, p1) }
pub static DbgStreamBuf_VTABLE: rt::Const<(rt::VTable<DbgStreamBuf_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DbgStreamBuf_vtable {
        destroy: DbgStreamBuf_VTABLE_0,
        delete: DbgStreamBuf_VTABLE_1,
        imbue: DbgStreamBuf_VTABLE_2,
        setbuf: DbgStreamBuf_VTABLE_3,
        seekoff: DbgStreamBuf_VTABLE_4,
        seekpos: DbgStreamBuf_VTABLE_5,
        sync: DbgStreamBuf_VTABLE_6,
        showmanyc: DbgStreamBuf_VTABLE_7,
        xsgetn: DbgStreamBuf_VTABLE_8,
        underflow: DbgStreamBuf_VTABLE_9,
        uflow: DbgStreamBuf_VTABLE_10,
        pbackfail: DbgStreamBuf_VTABLE_11,
        xsputn: DbgStreamBuf_VTABLE_12,
        overflow: DbgStreamBuf_VTABLE_13,
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DbgStdoutStream_vtable {
    pub destroy: unsafe extern "C" fn(*mut DbgStdoutStream),
    pub delete: unsafe extern "C" fn(*mut DbgStdoutStream),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DbgStdoutStream {
    pub vptr: *const rt::Table,
    pub streambuf_: DbgStreamBuf,
    pub base: ios,
}

unsafe extern "C" fn DbgStdoutStream_VTABLE_0(p0: *mut DbgStdoutStream) { DbgStdoutStream::dtor(p0) }
unsafe extern "C" fn DbgStdoutStream_VTABLE_1(p0: *mut DbgStdoutStream) {
    DbgStdoutStream::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn DbgStdoutStream_VTABLE_2(p0: *mut ios) {
    DbgStdoutStream::dtor((p0 as *mut u8).sub(offset_of!(DbgStdoutStream, base)) as *mut DbgStdoutStream)
}
unsafe extern "C" fn DbgStdoutStream_VTABLE_3(p0: *mut ios) {
    DbgStdoutStream::dtor((p0 as *mut u8).sub(offset_of!(DbgStdoutStream, base)) as *mut DbgStdoutStream);
    rt::operator_delete((p0 as *mut u8).sub(offset_of!(DbgStdoutStream, base)) as *mut rt::c_void);
}
pub static DbgStdoutStream_VTABLE: rt::Const<(rt::VTableOf<DbgStdoutStream_vtable, 1>, rt::VTableOf<ios_vtable, 1>)> =
    rt::Const::new((
        rt::VTableOf {
            offsets: [offset_of!(DbgStdoutStream, base) as isize],
            offset_to_top: 0,
            type_info: std::ptr::null(),
            slots: DbgStdoutStream_vtable { destroy: DbgStdoutStream_VTABLE_0, delete: DbgStdoutStream_VTABLE_1 },
        },
        rt::VTableOf {
            offsets: [-(offset_of!(DbgStdoutStream, base) as isize)],
            offset_to_top: -(offset_of!(DbgStdoutStream, base) as isize),
            type_info: std::ptr::null(),
            slots: ios_vtable { destroy: DbgStdoutStream_VTABLE_2, delete: DbgStdoutStream_VTABLE_3 },
        },
    ));

unsafe extern "C" fn DbgStdoutStream_VTT_0(p0: *mut ostream) { ostream::dtor(p0) }
unsafe extern "C" fn DbgStdoutStream_VTT_1(p0: *mut ostream) {
    ostream::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn DbgStdoutStream_VTT_2(p0: *mut ios) { ostream::dtor((p0 as *mut u8).sub(328) as *mut ostream) }
unsafe extern "C" fn DbgStdoutStream_VTT_3(p0: *mut ios) {
    ostream::dtor((p0 as *mut u8).sub(328) as *mut ostream);
    rt::operator_delete((p0 as *mut u8).sub(328) as *mut rt::c_void);
}
static DbgStdoutStream_VTT_TABLES: rt::Const<(rt::VTableOf<ostream_vtable, 1>, rt::VTableOf<ios_vtable, 1>)> =
    rt::Const::new((
        rt::VTableOf {
            offsets: [328],
            offset_to_top: 0,
            type_info: std::ptr::null(),
            slots: ostream_vtable { destroy: DbgStdoutStream_VTT_0, delete: DbgStdoutStream_VTT_1 },
        },
        rt::VTableOf {
            offsets: [-328],
            offset_to_top: -328,
            type_info: std::ptr::null(),
            slots: ios_vtable { destroy: DbgStdoutStream_VTT_2, delete: DbgStdoutStream_VTT_3 },
        },
    ));
pub static DbgStdoutStream_VTT: rt::Const<[*const rt::Table; 4]> = rt::Const::new([
    &raw const DbgStdoutStream_VTABLE.0.0.slots as *const rt::Table,
    &raw const DbgStdoutStream_VTT_TABLES.0.0.slots as *const rt::Table,
    &raw const DbgStdoutStream_VTT_TABLES.0.1.slots as *const rt::Table,
    &raw const DbgStdoutStream_VTABLE.0.1.slots as *const rt::Table,
]);

impl DbgStdoutStream {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::dtor_base(this, DbgStdoutStream_VTT.p() as *const *const rt::Table);
        ios::dtor((this as *mut u8).add(offset_of!(Self, base)) as *mut ios);
    }

    #[inline]
    pub unsafe fn dtor_base(this: *mut Self, vtt: *const *const rt::Table) {
        (*this).vptr = *vtt;
        *(rt::virtual_base::<Self, u8>(this, -3) as *mut *const rt::Table) = *vtt.add(3);
        DbgStreamBuf::dtor(&raw mut (*this).streambuf_);
        ostream::dtor_base(this as *mut ostream, vtt.add(1));
    }
}

/// An output stream writing to a file.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct OFStream_vtable {
    pub destroy: unsafe extern "C" fn(*mut OFStream),
    pub delete: unsafe extern "C" fn(*mut OFStream),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OFStream {
    pub vptr: *const rt::Table,
    pub buf_: OFStreamBase,
    pub base: ios,
}

impl rt::Destroy for OFStream {
    #[inline(always)]
    unsafe fn destroy(this: *mut OFStream) { OFStream::dtor(this) }
}

unsafe extern "C" fn OFStream_VTABLE_0(p0: *mut OFStream) { OFStream::dtor(p0) }
unsafe extern "C" fn OFStream_VTABLE_1(p0: *mut OFStream) {
    OFStream::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn OFStream_VTABLE_2(p0: *mut ios) {
    OFStream::dtor((p0 as *mut u8).sub(offset_of!(OFStream, base)) as *mut OFStream)
}
unsafe extern "C" fn OFStream_VTABLE_3(p0: *mut ios) {
    OFStream::dtor((p0 as *mut u8).sub(offset_of!(OFStream, base)) as *mut OFStream);
    rt::operator_delete((p0 as *mut u8).sub(offset_of!(OFStream, base)) as *mut rt::c_void);
}
pub static OFStream_VTABLE: rt::Const<(rt::VTableOf<OFStream_vtable, 1>, rt::VTableOf<ios_vtable, 1>)> =
    rt::Const::new((
        rt::VTableOf {
            offsets: [offset_of!(OFStream, base) as isize],
            offset_to_top: 0,
            type_info: std::ptr::null(),
            slots: OFStream_vtable { destroy: OFStream_VTABLE_0, delete: OFStream_VTABLE_1 },
        },
        rt::VTableOf {
            offsets: [-(offset_of!(OFStream, base) as isize)],
            offset_to_top: -(offset_of!(OFStream, base) as isize),
            type_info: std::ptr::null(),
            slots: ios_vtable { destroy: OFStream_VTABLE_2, delete: OFStream_VTABLE_3 },
        },
    ));

unsafe extern "C" fn OFStream_VTT_0(p0: *mut ostream) { ostream::dtor(p0) }
unsafe extern "C" fn OFStream_VTT_1(p0: *mut ostream) {
    ostream::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn OFStream_VTT_2(p0: *mut ios) { ostream::dtor((p0 as *mut u8).sub(80) as *mut ostream) }
unsafe extern "C" fn OFStream_VTT_3(p0: *mut ios) {
    ostream::dtor((p0 as *mut u8).sub(80) as *mut ostream);
    rt::operator_delete((p0 as *mut u8).sub(80) as *mut rt::c_void);
}
static OFStream_VTT_TABLES: rt::Const<(rt::VTableOf<ostream_vtable, 1>, rt::VTableOf<ios_vtable, 1>)> =
    rt::Const::new((
        rt::VTableOf {
            offsets: [80],
            offset_to_top: 0,
            type_info: std::ptr::null(),
            slots: ostream_vtable { destroy: OFStream_VTT_0, delete: OFStream_VTT_1 },
        },
        rt::VTableOf {
            offsets: [-80],
            offset_to_top: -80,
            type_info: std::ptr::null(),
            slots: ios_vtable { destroy: OFStream_VTT_2, delete: OFStream_VTT_3 },
        },
    ));
pub static OFStream_VTT: rt::Const<[*const rt::Table; 4]> = rt::Const::new([
    &raw const OFStream_VTABLE.0.0.slots as *const rt::Table,
    &raw const OFStream_VTT_TABLES.0.0.slots as *const rt::Table,
    &raw const OFStream_VTT_TABLES.0.1.slots as *const rt::Table,
    &raw const OFStream_VTABLE.0.1.slots as *const rt::Table,
]);

impl OFStream {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::dtor_base(this, OFStream_VTT.p() as *const *const rt::Table);
        ios::dtor((this as *mut u8).add(offset_of!(Self, base)) as *mut ios);
    }

    #[inline]
    pub unsafe fn dtor_base(this: *mut Self, vtt: *const *const rt::Table) {
        (*this).vptr = *vtt;
        *(rt::virtual_base::<Self, u8>(this, -3) as *mut *const rt::Table) = *vtt.add(3);
        OFStreamBase::dtor(&raw mut (*this).buf_);
        ostream::dtor_base(this as *mut ostream, vtt.add(1));
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StdoutStream_vtable {
    pub destroy: unsafe extern "C" fn(*mut StdoutStream),
    pub delete: unsafe extern "C" fn(*mut StdoutStream),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StdoutStream {
    pub vptr: *const rt::Table,
    pub buf_: OFStreamBase,
    pub mutex_guard_: LockGuard<RecursiveMutex>,
    pub base: ios,
}

impl rt::Destroy for StdoutStream {
    #[inline(always)]
    unsafe fn destroy(this: *mut StdoutStream) { StdoutStream::dtor(this) }
}

unsafe extern "C" fn StdoutStream_VTT_0(p0: *mut OFStream) { OFStream::dtor(p0) }
unsafe extern "C" fn StdoutStream_VTT_1(p0: *mut OFStream) {
    OFStream::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn StdoutStream_VTT_2(p0: *mut ios) { OFStream::dtor((p0 as *mut u8).sub(88) as *mut OFStream) }
unsafe extern "C" fn StdoutStream_VTT_3(p0: *mut ios) {
    OFStream::dtor((p0 as *mut u8).sub(88) as *mut OFStream);
    rt::operator_delete((p0 as *mut u8).sub(88) as *mut rt::c_void);
}
unsafe extern "C" fn StdoutStream_VTT_4(p0: *mut ostream) { ostream::dtor(p0) }
unsafe extern "C" fn StdoutStream_VTT_5(p0: *mut ostream) {
    ostream::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn StdoutStream_VTT_6(p0: *mut ios) { ostream::dtor((p0 as *mut u8).sub(88) as *mut ostream) }
unsafe extern "C" fn StdoutStream_VTT_7(p0: *mut ios) {
    ostream::dtor((p0 as *mut u8).sub(88) as *mut ostream);
    rt::operator_delete((p0 as *mut u8).sub(88) as *mut rt::c_void);
}
static StdoutStream_VTT_TABLES: rt::Const<(
    rt::VTableOf<OFStream_vtable, 1>,
    rt::VTableOf<ios_vtable, 1>,
    rt::VTableOf<ostream_vtable, 1>,
    rt::VTableOf<ios_vtable, 1>,
)> = rt::Const::new((
    rt::VTableOf {
        offsets: [88],
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: OFStream_vtable { destroy: StdoutStream_VTT_0, delete: StdoutStream_VTT_1 },
    },
    rt::VTableOf {
        offsets: [-88],
        offset_to_top: -88,
        type_info: std::ptr::null(),
        slots: ios_vtable { destroy: StdoutStream_VTT_2, delete: StdoutStream_VTT_3 },
    },
    rt::VTableOf {
        offsets: [88],
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ostream_vtable { destroy: StdoutStream_VTT_4, delete: StdoutStream_VTT_5 },
    },
    rt::VTableOf {
        offsets: [-88],
        offset_to_top: -88,
        type_info: std::ptr::null(),
        slots: ios_vtable { destroy: StdoutStream_VTT_6, delete: StdoutStream_VTT_7 },
    },
));
pub static StdoutStream_VTT: rt::Const<[*const rt::Table; 6]> = rt::Const::new([
    &raw const StdoutStream_VTABLE.0.0.slots as *const rt::Table,
    &raw const StdoutStream_VTT_TABLES.0.0.slots as *const rt::Table,
    &raw const StdoutStream_VTT_TABLES.0.2.slots as *const rt::Table,
    &raw const StdoutStream_VTT_TABLES.0.3.slots as *const rt::Table,
    &raw const StdoutStream_VTT_TABLES.0.1.slots as *const rt::Table,
    &raw const StdoutStream_VTABLE.0.1.slots as *const rt::Table,
]);

unsafe extern "C" fn StdoutStream_VTABLE_0(p0: *mut StdoutStream) { StdoutStream::dtor(p0) }
unsafe extern "C" fn StdoutStream_VTABLE_1(p0: *mut StdoutStream) {
    StdoutStream::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn StdoutStream_VTABLE_2(p0: *mut ios) {
    StdoutStream::dtor((p0 as *mut u8).sub(offset_of!(StdoutStream, base)) as *mut StdoutStream)
}
unsafe extern "C" fn StdoutStream_VTABLE_3(p0: *mut ios) {
    StdoutStream::dtor((p0 as *mut u8).sub(offset_of!(StdoutStream, base)) as *mut StdoutStream);
    rt::operator_delete((p0 as *mut u8).sub(offset_of!(StdoutStream, base)) as *mut rt::c_void);
}
pub static StdoutStream_VTABLE: rt::Const<(rt::VTableOf<StdoutStream_vtable, 1>, rt::VTableOf<ios_vtable, 1>)> =
    rt::Const::new((
        rt::VTableOf {
            offsets: [offset_of!(StdoutStream, base) as isize],
            offset_to_top: 0,
            type_info: std::ptr::null(),
            slots: StdoutStream_vtable { destroy: StdoutStream_VTABLE_0, delete: StdoutStream_VTABLE_1 },
        },
        rt::VTableOf {
            offsets: [-(offset_of!(StdoutStream, base) as isize)],
            offset_to_top: -(offset_of!(StdoutStream, base) as isize),
            type_info: std::ptr::null(),
            slots: ios_vtable { destroy: StdoutStream_VTABLE_2, delete: StdoutStream_VTABLE_3 },
        },
    ));

impl StdoutStream {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::dtor_base(this, StdoutStream_VTT.p() as *const *const rt::Table);
        ios::dtor((this as *mut u8).add(offset_of!(Self, base)) as *mut ios);
    }

    #[inline]
    pub unsafe fn dtor_base(this: *mut Self, vtt: *const *const rt::Table) {
        (*this).vptr = *vtt;
        *(rt::virtual_base::<Self, u8>(this, -3) as *mut *const rt::Table) = *vtt.add(5);
        LockGuard::<RecursiveMutex>::base_dtor_3efab(&raw mut (*this).mutex_guard_);
        OFStream::dtor_base(this as *mut OFStream, vtt.add(1));
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        ios::ctor((this as *mut u8).add(offset_of!(Self, base)) as *mut ios);
        Self::ctor_base(this, StdoutStream_VTT.p() as *const *const rt::Table);
    }

    #[inline]
    pub unsafe fn ctor_base(this: *mut Self, vtt: *const *const rt::Table) {
        OFStream::ctor_base(this as *mut OFStream, vtt.add(1), *stdout.p());
        (*this).vptr = *vtt;
        *(rt::virtual_base::<Self, u8>(this, -3) as *mut *const rt::Table) = *vtt.add(5);
        (*this).mutex_guard_ = LockGuard::<RecursiveMutex>::new_RecursiveMutex_ptr(Self::GetStdoutMutex());
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StderrStream_vtable {
    pub destroy: unsafe extern "C" fn(*mut StderrStream),
    pub delete: unsafe extern "C" fn(*mut StderrStream),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StderrStream {
    pub vptr: *const rt::Table,
    pub buf_: OFStreamBase,
    pub mutex_guard_: LockGuard<RecursiveMutex>,
    pub base: ios,
}

impl rt::Destroy for StderrStream {
    #[inline(always)]
    unsafe fn destroy(this: *mut StderrStream) { StderrStream::dtor(this) }
}

unsafe extern "C" fn StderrStream_VTT_0(p0: *mut OFStream) { OFStream::dtor(p0) }
unsafe extern "C" fn StderrStream_VTT_1(p0: *mut OFStream) {
    OFStream::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn StderrStream_VTT_2(p0: *mut ios) { OFStream::dtor((p0 as *mut u8).sub(88) as *mut OFStream) }
unsafe extern "C" fn StderrStream_VTT_3(p0: *mut ios) {
    OFStream::dtor((p0 as *mut u8).sub(88) as *mut OFStream);
    rt::operator_delete((p0 as *mut u8).sub(88) as *mut rt::c_void);
}
unsafe extern "C" fn StderrStream_VTT_4(p0: *mut ostream) { ostream::dtor(p0) }
unsafe extern "C" fn StderrStream_VTT_5(p0: *mut ostream) {
    ostream::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn StderrStream_VTT_6(p0: *mut ios) { ostream::dtor((p0 as *mut u8).sub(88) as *mut ostream) }
unsafe extern "C" fn StderrStream_VTT_7(p0: *mut ios) {
    ostream::dtor((p0 as *mut u8).sub(88) as *mut ostream);
    rt::operator_delete((p0 as *mut u8).sub(88) as *mut rt::c_void);
}
static StderrStream_VTT_TABLES: rt::Const<(
    rt::VTableOf<OFStream_vtable, 1>,
    rt::VTableOf<ios_vtable, 1>,
    rt::VTableOf<ostream_vtable, 1>,
    rt::VTableOf<ios_vtable, 1>,
)> = rt::Const::new((
    rt::VTableOf {
        offsets: [88],
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: OFStream_vtable { destroy: StderrStream_VTT_0, delete: StderrStream_VTT_1 },
    },
    rt::VTableOf {
        offsets: [-88],
        offset_to_top: -88,
        type_info: std::ptr::null(),
        slots: ios_vtable { destroy: StderrStream_VTT_2, delete: StderrStream_VTT_3 },
    },
    rt::VTableOf {
        offsets: [88],
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ostream_vtable { destroy: StderrStream_VTT_4, delete: StderrStream_VTT_5 },
    },
    rt::VTableOf {
        offsets: [-88],
        offset_to_top: -88,
        type_info: std::ptr::null(),
        slots: ios_vtable { destroy: StderrStream_VTT_6, delete: StderrStream_VTT_7 },
    },
));
pub static StderrStream_VTT: rt::Const<[*const rt::Table; 6]> = rt::Const::new([
    &raw const StderrStream_VTABLE.0.0.slots as *const rt::Table,
    &raw const StderrStream_VTT_TABLES.0.0.slots as *const rt::Table,
    &raw const StderrStream_VTT_TABLES.0.2.slots as *const rt::Table,
    &raw const StderrStream_VTT_TABLES.0.3.slots as *const rt::Table,
    &raw const StderrStream_VTT_TABLES.0.1.slots as *const rt::Table,
    &raw const StderrStream_VTABLE.0.1.slots as *const rt::Table,
]);

unsafe extern "C" fn StderrStream_VTABLE_0(p0: *mut StderrStream) { StderrStream::dtor(p0) }
unsafe extern "C" fn StderrStream_VTABLE_1(p0: *mut StderrStream) {
    StderrStream::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn StderrStream_VTABLE_2(p0: *mut ios) {
    StderrStream::dtor((p0 as *mut u8).sub(offset_of!(StderrStream, base)) as *mut StderrStream)
}
unsafe extern "C" fn StderrStream_VTABLE_3(p0: *mut ios) {
    StderrStream::dtor((p0 as *mut u8).sub(offset_of!(StderrStream, base)) as *mut StderrStream);
    rt::operator_delete((p0 as *mut u8).sub(offset_of!(StderrStream, base)) as *mut rt::c_void);
}
pub static StderrStream_VTABLE: rt::Const<(rt::VTableOf<StderrStream_vtable, 1>, rt::VTableOf<ios_vtable, 1>)> =
    rt::Const::new((
        rt::VTableOf {
            offsets: [offset_of!(StderrStream, base) as isize],
            offset_to_top: 0,
            type_info: std::ptr::null(),
            slots: StderrStream_vtable { destroy: StderrStream_VTABLE_0, delete: StderrStream_VTABLE_1 },
        },
        rt::VTableOf {
            offsets: [-(offset_of!(StderrStream, base) as isize)],
            offset_to_top: -(offset_of!(StderrStream, base) as isize),
            type_info: std::ptr::null(),
            slots: ios_vtable { destroy: StderrStream_VTABLE_2, delete: StderrStream_VTABLE_3 },
        },
    ));

impl StderrStream {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::dtor_base(this, StderrStream_VTT.p() as *const *const rt::Table);
        ios::dtor((this as *mut u8).add(offset_of!(Self, base)) as *mut ios);
    }

    #[inline]
    pub unsafe fn dtor_base(this: *mut Self, vtt: *const *const rt::Table) {
        (*this).vptr = *vtt;
        *(rt::virtual_base::<Self, u8>(this, -3) as *mut *const rt::Table) = *vtt.add(5);
        LockGuard::<RecursiveMutex>::base_dtor_3efab(&raw mut (*this).mutex_guard_);
        OFStream::dtor_base(this as *mut OFStream, vtt.add(1));
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        ios::ctor((this as *mut u8).add(offset_of!(Self, base)) as *mut ios);
        Self::ctor_base(this, StderrStream_VTT.p() as *const *const rt::Table);
    }

    #[inline]
    pub unsafe fn ctor_base(this: *mut Self, vtt: *const *const rt::Table) {
        OFStream::ctor_base(this as *mut OFStream, vtt.add(1), *stderr.p());
        (*this).vptr = *vtt;
        *(rt::virtual_base::<Self, u8>(this, -3) as *mut *const rt::Table) = *vtt.add(5);
        (*this).mutex_guard_ = LockGuard::<RecursiveMutex>::new_RecursiveMutex_ptr(StdoutStream::GetStdoutMutex());
    }
}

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
    pub unsafe fn Address(a: usize) -> Self { Self::new(a, kSystemPointerHexDigits as u8, true) }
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
    pub byte_order: AsHexBytes_ByteOrder,
}

pub type AsHexBytes_ByteOrder = u32;
impl AsHexBytes {
    pub const kLittleEndian: AsHexBytes_ByteOrder = 0;
    pub const kBigEndian: AsHexBytes_ByteOrder = 1;

    #[inline]
    pub unsafe fn new(v: usize, min_bytes: u8, byte_order: AsHexBytes_ByteOrder) -> Self {
        Self { value: v, min_bytes, byte_order }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PrintIteratorRange<T> {
    pub start: T,
    pub end: T,
    pub separator: *const i8,
    pub startBracket: *const i8,
    pub endBracket: *const i8,
}

pub type PrintIteratorRange___wrap_iter_const_string_ptr = PrintIteratorRange<__wrap_iter<*const basic_string<i8>>>;

impl<T: Copy> PrintIteratorRange<T> {
    #[inline]
    pub unsafe fn new(start: T, end: T) -> Self {
        Self { start, end, separator: c", ".as_ptr(), startBracket: c"[".as_ptr(), endBracket: c"]".as_ptr() }
    }
}

impl<T: Copy> PrintIteratorRange<__wrap_iter<*const T>> {
    #[inline]
    pub unsafe fn WithoutBrackets(this: *mut Self) -> *mut Self {
        (*this).startBracket = rt::EMPTY.as_ptr();
        (*this).endBracket = rt::EMPTY.as_ptr();
        this
    }
}

/// Print any collection which can be iterated via std::begin and std::end.
/// {Iterator} is the common type of {std::begin} and {std::end} called on a
/// {const T&}. This function is only instantiable if that type exists.
pub unsafe fn internal_PrintCollection_T_186_4a817<T: Copy>(
    collection: *const __Cr_vector_a38e9<T, allocator<T>>,
) -> PrintIteratorRange<__wrap_iter<*const T>> {
    PrintIteratorRange::<__wrap_iter<*const T>>::new(
        __Cr_begin_T_42_ce755::<T>(collection),
        __Cr_end_T_57_eb96f::<T>(collection),
    )
}

pub unsafe fn PrintCollection_f277(
    collection: base_Vector_d161b<RegisterRepresentation>,
) -> PrintIteratorRange<*const RegisterRepresentation> {
    PrintIteratorRange::<*const RegisterRepresentation>::new(
        __Cr_begin_T_42_2cdf5::<RegisterRepresentation>(collection),
        __Cr_end_T_57_b3359::<RegisterRepresentation>(collection),
    )
}

pub unsafe fn internal_PrintCollection_T_186_9badd<T: Copy>(
    collection: base_Vector_02473<T>,
) -> PrintIteratorRange<*mut T> {
    PrintIteratorRange::<*mut T>::new(__Cr_begin_T_42_cfe99::<T>(collection), __Cr_end_T_57_b37cf::<T>(collection))
}

pub unsafe fn PrintCollection_7a25(
    collection: *const SmallZoneVector<LiftoffVarState, 16>,
) -> PrintIteratorRange<*const LiftoffVarState> {
    PrintIteratorRange::<*const LiftoffVarState>::new(
        __Cr_begin_T_42_7ba89::<LiftoffVarState, 16>(collection),
        __Cr_end_T_57_2fee9::<LiftoffVarState, 16>(collection),
    )
}

pub unsafe fn op_shl_const_RegisterRepresentation_ptr(
    os: *mut ostream,
    range: *const PrintIteratorRange<*const RegisterRepresentation>,
) -> *mut ostream {
    let mut separator: *const i8 = rt::EMPTY.as_ptr();
    op_shl_char_traits_i8_i8_ptr(os, (*range).startBracket);
    let mut it = (*range).start;
    while it != (*range).end {
        op_shl_MaybeRegisterRepresentation(op_shl_char_traits_i8_i8_ptr(os, separator), (*it).base);
        it = it.add(1);
        separator = (*range).separator;
    }
    op_shl_char_traits_i8_i8_ptr(os, (*range).endBracket);
    os
}

pub unsafe fn op_shl_const_LiftoffVarState_ptr(
    os: *mut ostream,
    range: *const PrintIteratorRange<*const LiftoffVarState>,
) -> *mut ostream {
    let mut separator: *const i8 = rt::EMPTY.as_ptr();
    op_shl_char_traits_i8_i8_ptr(os, (*range).startBracket);
    let mut it = (*range).start;
    while it != (*range).end {
        crate::src::wasm::baseline::liftoff_assembler::op_shl(op_shl_char_traits_i8_i8_ptr(os, separator), *it);
        it = it.add(1);
        separator = (*range).separator;
    }
    op_shl_char_traits_i8_i8_ptr(os, (*range).endBracket);
    os
}

pub unsafe fn op_shl_usize_ptr(os: *mut ostream, range: *const PrintIteratorRange<*mut usize>) -> *mut ostream {
    let mut separator: *const i8 = rt::EMPTY.as_ptr();
    op_shl_char_traits_i8_i8_ptr(os, (*range).startBracket);
    let mut it = (*range).start;
    while it != (*range).end {
        ostream::op_shl_usize(op_shl_char_traits_i8_i8_ptr(os, separator), *it);
        it = it.add(1);
        separator = (*range).separator;
    }
    op_shl_char_traits_i8_i8_ptr(os, (*range).endBracket);
    os
}
