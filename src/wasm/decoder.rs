// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/wasm/decoder.h

use crate::builtin::__va_list_tag;
use crate::lib::__memory::allocator::allocator_i8;
use crate::lib::__memory::shared_ptr::shared_ptr_WasmModule;
use crate::lib::span::span_i8;
use crate::lib::string::string;
use crate::src::base::logging::{CmpLTImpl_i32_i32, V8_Fatal};
use crate::src::base::memory::{
    ReadLittleEndianValue_u16, ReadLittleEndianValue_u32, ReadLittleEndianValue_u8, ReadLittleEndianValue_usize,
};
use crate::src::base::strings::VSNPrintF;
use crate::src::base::vector::Vector_const_u8;
use crate::src::codegen::signature::FunctionSig;
use crate::src::copies::base::bits::{
    CountTrailingZerosNonZero_u16_16, CountTrailingZerosNonZero_u32_32, CountTrailingZerosNonZero_usize_64,
};
use crate::src::copies::base::macros::implicit_cast_const_i8_ptr;
use crate::src::copies::lib::__utility::pair::{
    get_0_i32_u32, get_0_u32_u32, get_0_usize_u32, get_1_i32_u32, get_1_u32_u32, get_1_usize_u32, pair_968c,
    pair_WasmOpcode_u32, pair_i32_u32, pair_isize_u32, pair_u32_u32, pair_usize_u32,
};
use crate::src::copies::lib::array::array_i8_256;
use crate::src::flags::flags::FlagValues;
use crate::src::utils::utils::PrintF;
use crate::src::wasm::value_type::ModuleTypeIndex;
use crate::src::wasm::wasm_constants::{ImportExportKindCode, SwitchKind, ValueTypeCode};
use crate::src::wasm::wasm_module::{WasmFunction, WasmModule};
use crate::src::wasm::wasm_opcodes::{WasmOpcode, kExprUnreachable};
use crate::src::wasm::wasm_result::{Result__3ab2, Result__shared_ptr_WasmModule, VoidResult, WasmError};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ITracer_vtable {
    pub TypeOffset: unsafe fn(*mut ITracer, u32),
    pub ImportOffset: unsafe fn(*mut ITracer, u32),
    pub ImportsDone: unsafe fn(*mut ITracer, *const WasmModule),
    pub TableOffset: unsafe fn(*mut ITracer, u32),
    pub MemoryOffset: unsafe fn(*mut ITracer, u32),
    pub TagOffset: unsafe fn(*mut ITracer, u32),
    pub GlobalOffset: unsafe fn(*mut ITracer, u32),
    pub StartOffset: unsafe fn(*mut ITracer, u32),
    pub ElementOffset: unsafe fn(*mut ITracer, u32),
    pub DataOffset: unsafe fn(*mut ITracer, u32),
    pub StringOffset: unsafe fn(*mut ITracer, u32),
    pub RecGroupOffset: unsafe fn(*mut ITracer, u32, u32),
    pub Bytes: unsafe fn(*mut ITracer, *const u8, u32),
    pub Description: unsafe fn(*mut ITracer, *const i8),
    pub Description_2: unsafe fn(*mut ITracer, *const i8, usize),
    pub Description_3: unsafe fn(*mut ITracer, u32),
    pub Description_4: unsafe fn(*mut ITracer, usize),
    pub Description_5: unsafe fn(*mut ITracer, u32),
    pub Description_6: unsafe fn(*mut ITracer, u32),
    pub Description_7: unsafe fn(*mut ITracer, *const FunctionSig),
    pub NextLine: unsafe fn(*mut ITracer),
    pub NextLineIfFull: unsafe fn(*mut ITracer),
    pub NextLineIfNonEmpty: unsafe fn(*mut ITracer),
    pub InitializerExpression: unsafe fn(*mut ITracer, *const u8, *const u8, u32),
    pub FunctionBody: unsafe fn(*mut ITracer, *const WasmFunction, *const u8),
    pub FunctionName: unsafe fn(*mut ITracer, u32),
    pub NameSection: unsafe fn(*mut ITracer, *const u8, *const u8, u32),
    pub destroy: unsafe fn(*mut ITracer),
    pub delete: unsafe fn(*mut ITracer),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ITracer {
    pub vptr: *const rt::Table,
}

pub static ITracer_VTABLE: rt::Const<(rt::VTable<ITracer_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ITracer_vtable {
        TypeOffset: |p0, p1| rt::pure_virtual(),
        ImportOffset: |p0, p1| rt::pure_virtual(),
        ImportsDone: |p0, p1| rt::pure_virtual(),
        TableOffset: |p0, p1| rt::pure_virtual(),
        MemoryOffset: |p0, p1| rt::pure_virtual(),
        TagOffset: |p0, p1| rt::pure_virtual(),
        GlobalOffset: |p0, p1| rt::pure_virtual(),
        StartOffset: |p0, p1| rt::pure_virtual(),
        ElementOffset: |p0, p1| rt::pure_virtual(),
        DataOffset: |p0, p1| rt::pure_virtual(),
        StringOffset: |p0, p1| rt::pure_virtual(),
        RecGroupOffset: |p0, p1, p2| rt::pure_virtual(),
        Bytes: |p0, p1, p2| rt::pure_virtual(),
        Description: |p0, p1| rt::pure_virtual(),
        Description_2: |p0, p1, p2| rt::pure_virtual(),
        Description_3: |p0, p1| rt::pure_virtual(),
        Description_4: |p0, p1| rt::pure_virtual(),
        Description_5: |p0, p1| rt::pure_virtual(),
        Description_6: |p0, p1| rt::pure_virtual(),
        Description_7: |p0, p1| rt::pure_virtual(),
        NextLine: |p0| rt::pure_virtual(),
        NextLineIfFull: |p0| rt::pure_virtual(),
        NextLineIfNonEmpty: |p0| rt::pure_virtual(),
        InitializerExpression: |p0, p1, p2, p3| rt::pure_virtual(),
        FunctionBody: |p0, p1, p2| rt::pure_virtual(),
        FunctionName: |p0, p1| rt::pure_virtual(),
        NameSection: |p0, p1, p2, p3| rt::pure_virtual(),
        destroy: ITracer::dtor,
        delete: |p0| unsafe {
            ITracer::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
    },
},));

impl ITracer {
    #[inline]
    pub unsafe fn new() -> Self { Self { vptr: &raw const ITracer_VTABLE.0.0.slots as *const rt::Table } }
}

pub static ITracer_NoTrace: rt::Const<*mut ITracer> = rt::Const::new(std::ptr::null_mut::<ITracer>());

impl ITracer {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {}
}

// A helper utility to decode bytes, integers, fields, varints, etc, from
// a buffer of bytes.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Decoder_vtable {
    pub destroy: unsafe fn(*mut Decoder),
    pub delete: unsafe fn(*mut Decoder),
    pub onFirstError: unsafe fn(*mut Decoder),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Decoder {
    pub vptr: *const rt::Table,
    pub start_: *const u8,
    pub pc_: *const u8,
    pub end_: *const u8,
    // The offset of the current buffer in the module. Needed for streaming.
    pub buffer_offset_: u32,
    pub error_: WasmError,
}

impl rt::Destroy for Decoder {
    #[inline(always)]
    unsafe fn destroy(this: *mut Decoder) { Decoder::dtor(this) }
}

pub static Decoder_VTABLE: rt::Const<(rt::VTable<Decoder_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: Decoder_vtable {
        destroy: Decoder::dtor,
        delete: |p0| unsafe {
            Decoder::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        onFirstError: Decoder::onFirstError,
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Decoder_NoValidationTag {
    pub _empty: u8,
}

impl Decoder_NoValidationTag {
    pub const validate: bool = false;
}

impl Decoder {
    // Don't run validation, assume valid input.
    pub const kNoValidation: Decoder_NoValidationTag = Decoder_NoValidationTag { _empty: 0 };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Decoder_FullValidationTag {
    pub _empty: u8,
}

impl Decoder_FullValidationTag {
    pub const validate: bool = true;
}

impl Decoder {
    // Run full validation with error message and location.
    pub const kFullValidation: Decoder_FullValidationTag = Decoder_FullValidationTag { _empty: 0 };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Decoder_NoName {
    pub _empty: u8,
}

impl Decoder_NoName {
    #[inline]
    pub unsafe fn new(p1: *const i8) -> Self { Self { _empty: 0 } }

    #[inline]
    pub unsafe fn to_i8_ptr(self) -> *const i8 { rt::fatal!(V8_Fatal, c"unreachable code") }
}

impl Decoder {
    #[inline]
    pub unsafe fn ctor_u8_ptr_u8_ptr_u32(this: *mut Self, start: *const u8, end: *const u8, buffer_offset: u32) {
        Self::ctor_u8_ptr_u8_ptr_u8_ptr_u32(this, start, start, end, buffer_offset);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, bytes: Vector_const_u8, buffer_offset: u32) {
        Self::ctor_u8_ptr_u8_ptr_u32(this, bytes.begin(), bytes.end(), buffer_offset);
    }

    #[inline]
    pub unsafe fn ctor_u8_ptr_u8_ptr_u8_ptr_u32(
        this: *mut Self,
        start: *const u8,
        pc: *const u8,
        end: *const u8,
        buffer_offset: u32,
    ) {
        (*this).vptr = &raw const Decoder_VTABLE.0.0.slots as *const rt::Table;
        (*this).start_ = start;
        (*this).pc_ = pc;
        (*this).end_ = end;
        (*this).buffer_offset_ = buffer_offset;
        WasmError::ctor(&raw mut (*this).error_);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).vptr = &raw const Decoder_VTABLE.0.0.slots as *const rt::Table;
        WasmError::dtor(&raw mut (*this).error_);
    }

    // Reads an 8-bit unsigned integer.
    #[inline]
    pub unsafe fn read_u8_FullValidationTag(this: *mut Self, pc: *const u8, msg: *const i8) -> u8 {
        Self::read_little_endian_u8_FullValidationTag(this, pc, msg)
    }

    #[inline]
    pub unsafe fn read_u8_NoValidationTag(this: *mut Self, pc: *const u8, msg: Decoder_NoName) -> u8 {
        Self::read_little_endian_u8_NoValidationTag(this, pc, msg)
    }

    // Reads a 32-bit unsigned integer (little endian).
    #[inline]
    pub unsafe fn read_u32_FullValidationTag(this: *mut Self, pc: *const u8, msg: *const i8) -> u32 {
        Self::read_little_endian_u32_FullValidationTag(this, pc, msg)
    }

    #[inline]
    pub unsafe fn read_u32_NoValidationTag(this: *mut Self, pc: *const u8, msg: Decoder_NoName) -> u32 {
        Self::read_little_endian_u32_NoValidationTag(this, pc, msg)
    }

    // Reads a 64-bit unsigned integer (little endian).
    #[inline]
    pub unsafe fn read_u64_FullValidationTag(this: *mut Self, pc: *const u8, msg: *const i8) -> usize {
        Self::read_little_endian_usize_FullValidationTag(this, pc, msg)
    }

    #[inline]
    pub unsafe fn read_u64_NoValidationTag(this: *mut Self, pc: *const u8, msg: Decoder_NoName) -> usize {
        Self::read_little_endian_usize_NoValidationTag(this, pc, msg)
    }

    // Reads a variable-length unsigned integer (little endian). Returns the read
    // value and the number of bytes read.
    #[inline]
    pub unsafe fn read_u32v_FullValidationTag(this: *mut Self, pc: *const u8, name: *const i8) -> pair_u32_u32 {
        Self::read_leb_u32_FullValidationTag_0_32(this, pc, name)
    }

    #[inline]
    pub unsafe fn read_u32v_NoValidationTag(this: *mut Self, pc: *const u8, name: Decoder_NoName) -> pair_u32_u32 {
        Self::read_leb_u32_NoValidationTag_0_32(this, pc, name)
    }

    // Reads a variable-length signed integer (little endian). Returns the read
    // value and the number of bytes read.
    #[inline]
    pub unsafe fn read_i32v_FullValidationTag(this: *mut Self, pc: *const u8, name: *const i8) -> pair_i32_u32 {
        Self::read_leb_i32_FullValidationTag_0_32(this, pc, name)
    }

    #[inline]
    pub unsafe fn read_i32v_NoValidationTag(this: *mut Self, pc: *const u8, name: Decoder_NoName) -> pair_i32_u32 {
        Self::read_leb_i32_NoValidationTag_0_32(this, pc, name)
    }

    // Reads a variable-length unsigned integer (little endian). Returns the read
    // value and the number of bytes read.
    #[inline]
    pub unsafe fn read_u64v_FullValidationTag(this: *mut Self, pc: *const u8, name: *const i8) -> pair_usize_u32 {
        Self::read_leb_usize_FullValidationTag_0_64(this, pc, name)
    }

    #[inline]
    pub unsafe fn read_u64v_NoValidationTag(this: *mut Self, pc: *const u8, name: Decoder_NoName) -> pair_usize_u32 {
        Self::read_leb_usize_NoValidationTag_0_64(this, pc, name)
    }

    // Reads a variable-length signed integer (little endian). Returns the read
    // value and the number of bytes read.
    #[inline]
    pub unsafe fn read_i64v_FullValidationTag(this: *mut Self, pc: *const u8, name: *const i8) -> pair_isize_u32 {
        Self::read_leb_isize_FullValidationTag_0_64(this, pc, name)
    }

    #[inline]
    pub unsafe fn read_i64v_NoValidationTag(this: *mut Self, pc: *const u8, name: Decoder_NoName) -> pair_isize_u32 {
        Self::read_leb_isize_NoValidationTag_0_64(this, pc, name)
    }

    // Reads a variable-length 33-bit signed integer (little endian). Returns the
    // read value and the number of bytes read.
    #[inline]
    pub unsafe fn read_i33v_FullValidationTag(this: *mut Self, pc: *const u8, name: *const i8) -> pair_isize_u32 {
        Self::read_leb_isize_FullValidationTag_0_33(this, pc, name)
    }

    #[inline]
    pub unsafe fn read_i33v_NoValidationTag(this: *mut Self, pc: *const u8, name: Decoder_NoName) -> pair_isize_u32 {
        Self::read_leb_isize_NoValidationTag_0_33(this, pc, name)
    }

    // Reads a prefixed-opcode, possibly with variable-length index.
    // Returns the read opcode and the number of bytes that make up this opcode,
    // *including* the prefix byte. For most opcodes, it will be 2.
    #[inline]
    pub unsafe fn read_prefixed_opcode_FullValidationTag(
        this: *mut Self,
        pc: *const u8,
        name: *const i8,
    ) -> pair_WasmOpcode_u32 {
        // Prefixed opcodes all use LEB128 encoding.
        let mut parts = Self::read_u32v_FullValidationTag(this, pc.add(1), c"prefixed opcode index".as_ptr());
        let index: *mut u32 = get_0_u32_u32(&raw mut parts);
        let index_length: *mut u32 = get_1_u32_u32(&raw mut parts);
        let length: u32 = (*index_length).wrapping_add(1);
        // Only support opcodes that go up to 0xFFF (when decoded). Anything
        // bigger will need more than 2 bytes, and the '<< 12' below will be wrong.
        if Decoder_FullValidationTag::validate && *index > 0xfff {
            Self::errorf_u32_u8_ptr(this, pc, c"Invalid prefixed opcode %d".as_ptr(), *index);
            // On validation failure we return "unreachable" (opcode 0).
            return pair_WasmOpcode_u32::new_WasmOpcode_i32_0(kExprUnreachable, 0);
        }
        if *index > 0xff {
            return pair_WasmOpcode_u32::new_WasmOpcode_u32_ref_0(((*pc as i32) << 12) as u32 | *index, length);
        }
        pair_WasmOpcode_u32::new_WasmOpcode_u32_ref_0(((*pc as i32) << 8) as u32 | *index, length)
    }

    #[inline]
    pub unsafe fn read_prefixed_opcode_NoValidationTag(
        this: *mut Self,
        pc: *const u8,
        name: Decoder_NoName,
    ) -> pair_WasmOpcode_u32 {
        // Prefixed opcodes all use LEB128 encoding.
        let mut parts =
            Self::read_u32v_NoValidationTag(this, pc.add(1), Decoder_NoName::new(c"prefixed opcode index".as_ptr()));
        let index: *mut u32 = get_0_u32_u32(&raw mut parts);
        let index_length: *mut u32 = get_1_u32_u32(&raw mut parts);
        let length: u32 = (*index_length).wrapping_add(1);
        // Only support opcodes that go up to 0xFFF (when decoded). Anything
        // bigger will need more than 2 bytes, and the '<< 12' below will be wrong.
        if Decoder_NoValidationTag::validate && *index > 0xfff {
            Self::errorf_u32_u8_ptr(this, pc, c"Invalid prefixed opcode %d".as_ptr(), *index);
            // On validation failure we return "unreachable" (opcode 0).
            return pair_WasmOpcode_u32::new_WasmOpcode_i32_0(kExprUnreachable, 0);
        }
        if *index > 0xff {
            return pair_WasmOpcode_u32::new_WasmOpcode_u32_ref_0(((*pc as i32) << 12) as u32 | *index, length);
        }
        pair_WasmOpcode_u32::new_WasmOpcode_u32_ref_0(((*pc as i32) << 8) as u32 | *index, length)
    }

    // Reads a 8-bit unsigned integer (byte) and advances {pc_}.
    #[inline]
    pub unsafe fn consume_u8(this: *mut Self, name: *const i8) -> u8 { Self::consume_little_endian_u8_1(this, name) }

    #[inline]
    pub unsafe fn consume_u8_ITracer_ptr(this: *mut Self, name: *const i8, tracer: *mut ITracer) -> u8 {
        if !tracer.is_null() {
            ((**(tracer as *const *const ITracer_vtable)).Bytes)(tracer, (*this).pc_, size_of::<u8>() as u32);
            ((**(tracer as *const *const ITracer_vtable)).Description)(tracer, name);
        }
        Self::consume_little_endian_u8_0(this, name)
    }

    // Reads a single 32-bit unsigned integer (little endian) and advances {pc_}.
    #[inline]
    pub unsafe fn consume_u32(this: *mut Self, name: *const i8, tracer: *mut ITracer) -> u32 {
        if !tracer.is_null() {
            ((**(tracer as *const *const ITracer_vtable)).Bytes)(tracer, (*this).pc_, size_of::<u32>() as u32);
            ((**(tracer as *const *const ITracer_vtable)).Description)(tracer, name);
        }
        Self::consume_little_endian_u32_0(this, name)
    }

    // Reads a LEB128 variable-length unsigned 32-bit integer and advances {pc_}.
    #[inline]
    pub unsafe fn consume_u32v(this: *mut Self, name: *const i8) -> u32 {
        let mut parts = Self::read_leb_u32_FullValidationTag_1_32(this, (*this).pc_, name);
        let result: *mut u32 = get_0_u32_u32(&raw mut parts);
        let length: *mut u32 = get_1_u32_u32(&raw mut parts);
        (*this).pc_ = (*this).pc_.offset(*length as isize);
        *result
    }

    #[inline]
    pub unsafe fn consume_u32v_ITracer_ptr(this: *mut Self, name: *const i8, tracer: *mut ITracer) -> u32 {
        let mut parts = Self::read_leb_u32_FullValidationTag_0_32(this, (*this).pc_, name);
        let result: *mut u32 = get_0_u32_u32(&raw mut parts);
        let length: *mut u32 = get_1_u32_u32(&raw mut parts);
        if !tracer.is_null() {
            ((**(tracer as *const *const ITracer_vtable)).Bytes)(tracer, (*this).pc_, *length);
            ((**(tracer as *const *const ITracer_vtable)).Description)(tracer, name);
        }
        (*this).pc_ = (*this).pc_.offset(*length as isize);
        *result
    }

    // Reads a LEB128 variable-length signed 32-bit integer and advances {pc_}.
    #[inline]
    pub unsafe fn consume_i32v(this: *mut Self, name: *const i8) -> i32 {
        let mut parts = Self::read_leb_i32_FullValidationTag_1_32(this, (*this).pc_, name);
        let result: *mut i32 = get_0_i32_u32(&raw mut parts);
        let length: *mut u32 = get_1_i32_u32(&raw mut parts);
        (*this).pc_ = (*this).pc_.offset(*length as isize);
        *result
    }

    // Reads a LEB128 variable-length unsigned 64-bit integer and advances {pc_}.
    #[inline]
    pub unsafe fn consume_u64v(this: *mut Self, name: *const i8, tracer: *mut ITracer) -> usize {
        let mut parts = Self::read_leb_usize_FullValidationTag_0_64(this, (*this).pc_, name);
        let result: *mut usize = get_0_usize_u32(&raw mut parts);
        let length: *mut u32 = get_1_usize_u32(&raw mut parts);
        if !tracer.is_null() {
            ((**(tracer as *const *const ITracer_vtable)).Bytes)(tracer, (*this).pc_, *length);
            ((**(tracer as *const *const ITracer_vtable)).Description)(tracer, name);
        }
        (*this).pc_ = (*this).pc_.offset(*length as isize);
        *result
    }

    // Consume {size} bytes and send them to the bit bucket, advancing {pc_}.
    #[inline]
    pub unsafe fn consume_bytes(this: *mut Self, size: u32, name: *const i8) {
        if FlagValues::trace_wasm_decoder.to_bool() && !name.is_null() {
            PrintF(c"  +%u  %-20s: %u bytes\n".as_ptr(), rt::va!(Self::pc_offset(this), name, size));
        }
        if Self::checkAvailable(this, size) {
            (*this).pc_ = (*this).pc_.offset(size as isize);
        } else {
            (*this).pc_ = (*this).end_;
        }
    }

    #[inline]
    pub unsafe fn consume_bytes_ITracer_ptr(this: *mut Self, size: u32, name: *const i8, tracer: *mut ITracer) {
        if !tracer.is_null() {
            ((**(tracer as *const *const ITracer_vtable)).Bytes)(tracer, (*this).pc_, size);
            ((**(tracer as *const *const ITracer_vtable)).Description)(tracer, name);
        }
        Self::consume_bytes(this, size, std::ptr::null::<i8>());
    }

    #[inline]
    pub unsafe fn available_bytes(this: *const Self) -> u32 { rt::ptr_diff((*this).end_, (*this).pc_) as u32 }

    // Check that at least {size} bytes exist between {pc_} and {end_}.
    #[inline]
    pub unsafe fn checkAvailable(this: *mut Self, size: u32) -> bool {
        if size > Self::available_bytes(this) {
            Self::errorf_u32_u8_ptr(this, (*this).pc_, c"expected %u bytes, fell off end".as_ptr(), size);
            return false;
        }
        true
    }

    // Do not inline error methods. This has measurable impact on validation time,
    // see https://crbug.com/910432.
    #[inline(never)]
    pub unsafe fn error_i8_ptr(this: *mut Self, msg: *const i8) {
        Self::errorf_const_i8_ptr_u32_i8_ptr_i8_ptr_336(this, Self::pc_offset(this), c"%s".as_ptr(), msg);
    }

    #[inline(never)]
    pub unsafe fn error_u8_ptr(this: *mut Self, pc: *const u8, msg: *const i8) {
        Self::errorf_const_i8_ptr_u32_i8_ptr_i8_ptr_336(this, Self::pc_offset_u8_ptr(this, pc), c"%s".as_ptr(), msg);
    }

    #[inline(never)]
    pub unsafe fn error_u32(this: *mut Self, offset: u32, msg: *const i8) {
        Self::errorf_const_i8_ptr_u32_i8_ptr_i8_ptr_336(this, offset, c"%s".as_ptr(), msg);
    }

    #[inline(never)]
    pub unsafe fn errorf_const_i8_ptr_ece1(
        this: *mut Self,
        format: *const i8,
        args: *const i8,
        args_3: *const i8,
        args_4: *const i8,
    ) {
        Self::errorf_const_i8_ptr_5437(this, Self::pc_offset(this), format, args, args_3, args_4);
    }

    #[inline(never)]
    pub unsafe fn errorf_const_i8_ptr_const_i8_ptr(
        this: *mut Self,
        format: *const i8,
        args: *const i8,
        args_3: *const i8,
    ) {
        Self::errorf_const_i8_ptr_const_i8_ptr_u32(this, Self::pc_offset(this), format, args, args_3);
    }

    #[inline(never)]
    pub unsafe fn errorf_const_i8_ptr_i32_i32(
        this: *mut Self,
        format: *const i8,
        args: *const i8,
        args_3: i32,
        args_4: i32,
    ) {
        Self::errorf_const_i8_ptr_i32_i32_u32(this, Self::pc_offset(this), format, args, args_3, args_4);
    }

    #[inline(never)]
    pub unsafe fn errorf_const_i8_ptr_u32_dfa5(
        this: *mut Self,
        format: *const i8,
        args: *const i8,
        args_3: u32,
        args_4: *const i8,
        args_5: *const i8,
    ) {
        Self::errorf_const_i8_ptr_u32_9016(this, Self::pc_offset(this), format, args, args_3, args_4, args_5);
    }

    #[inline(never)]
    pub unsafe fn errorf_const_i8_ptr_u32_const_i8_ptr(
        this: *mut Self,
        format: *const i8,
        args: *const i8,
        args_3: u32,
        args_4: *const i8,
    ) {
        Self::errorf_const_i8_ptr_u32_const_i8_ptr_u32(this, Self::pc_offset(this), format, args, args_3, args_4);
    }

    #[inline(never)]
    pub unsafe fn errorf_const_i8_ptr_u32_0ebb(
        this: *mut Self,
        format: *const i8,
        args: *const i8,
        args_3: u32,
        args_4: u32,
        args_5: *const i8,
    ) {
        Self::errorf_const_i8_ptr_u32_8cac(this, Self::pc_offset(this), format, args, args_3, args_4, args_5);
    }

    #[inline(never)]
    pub unsafe fn errorf_const_i8_ptr_u32_u32_i8_ptr_i8_ptr_u32_u32_325(
        this: *mut Self,
        format: *const i8,
        args: *const i8,
        args_3: u32,
        args_4: u32,
    ) {
        Self::errorf_const_i8_ptr_u32_u32_u32(this, Self::pc_offset(this), format, args, args_3, args_4);
    }

    #[inline(never)]
    pub unsafe fn errorf_const_i8_ptr_u32_i8_ptr_i8_ptr_u32_325(
        this: *mut Self,
        format: *const i8,
        args: *const i8,
        args_3: u32,
    ) {
        Self::errorf_const_i8_ptr_u32_u32_i8_ptr_i8_ptr_u32_336(this, Self::pc_offset(this), format, args, args_3);
    }

    #[inline(never)]
    pub unsafe fn errorf_const_i8_ptr_021a(
        this: *mut Self,
        format: *const i8,
        args: *const i8,
        args_3: ModuleTypeIndex,
        args_4: *const i8,
    ) {
        Self::errorf_const_i8_ptr_f561(this, Self::pc_offset(this), format, args, args_3, args_4);
    }

    #[inline(never)]
    pub unsafe fn errorf_const_i8_ptr_dc0c(
        this: *mut Self,
        format: *const i8,
        args: *const i8,
        args_3: ModuleTypeIndex,
        args_4: u32,
        args_5: *const i8,
    ) {
        Self::errorf_const_i8_ptr_6204(this, Self::pc_offset(this), format, args, args_3, args_4, args_5);
    }

    #[inline(never)]
    pub unsafe fn errorf_const_i8_ptr(this: *mut Self, format: *const i8, args: *const i8) {
        Self::errorf_const_i8_ptr_u32_i8_ptr_i8_ptr_336(this, Self::pc_offset(this), format, args);
    }

    #[inline(never)]
    pub unsafe fn errorf_i32(this: *mut Self, format: *const i8, args: i32) {
        Self::errorf_i32_u32_i8_ptr_i32_336(this, Self::pc_offset(this), format, args);
    }

    #[inline(never)]
    pub unsafe fn errorf_u32_const_i8_ptr_const_i8_ptr(
        this: *mut Self,
        format: *const i8,
        args: u32,
        args_3: *const i8,
        args_4: *const i8,
    ) {
        Self::errorf_u32_const_i8_ptr_const_i8_ptr_u32(this, Self::pc_offset(this), format, args, args_3, args_4);
    }

    #[inline(never)]
    pub unsafe fn errorf_u32_const_i8_ptr_u32_i8_ptr_u32_i8_ptr_u32_325(
        this: *mut Self,
        format: *const i8,
        args: u32,
        args_3: *const i8,
        args_4: u32,
    ) {
        Self::errorf_u32_const_i8_ptr_u32_u32(this, Self::pc_offset(this), format, args, args_3, args_4);
    }

    #[inline(never)]
    pub unsafe fn errorf_u32_const_i8_ptr(this: *mut Self, format: *const i8, args: u32, args_3: *const i8) {
        Self::errorf_u32_const_i8_ptr_u32_i8_ptr_u32_i8_ptr_336(this, Self::pc_offset(this), format, args, args_3);
    }

    #[inline(never)]
    pub unsafe fn errorf_u32_u32_const_i8_ptr(
        this: *mut Self,
        format: *const i8,
        args: u32,
        args_3: u32,
        args_4: *const i8,
    ) {
        Self::errorf_u32_u32_const_i8_ptr_u32(this, Self::pc_offset(this), format, args, args_3, args_4);
    }

    #[inline(never)]
    pub unsafe fn errorf_u32_u32_i8_ptr_u32_u32_325(this: *mut Self, format: *const i8, args: u32, args_3: u32) {
        Self::errorf_u32_u32_u32(this, Self::pc_offset(this), format, args, args_3);
    }

    #[inline(never)]
    pub unsafe fn errorf_u32_usize(this: *mut Self, format: *const i8, args: u32, args_3: usize) {
        Self::errorf_u32_usize_u32(this, Self::pc_offset(this), format, args, args_3);
    }

    #[inline(never)]
    pub unsafe fn errorf_u32(this: *mut Self, format: *const i8, args: u32) {
        Self::errorf_u32_u32_i8_ptr_u32_336(this, Self::pc_offset(this), format, args);
    }

    #[inline(never)]
    pub unsafe fn errorf_usize_u32(this: *mut Self, format: *const i8, args: usize, args_3: u32) {
        Self::errorf_usize_u32_u32(this, Self::pc_offset(this), format, args, args_3);
    }

    #[inline(never)]
    pub unsafe fn errorf_ModuleTypeIndex_const_i8_ptr(
        this: *mut Self,
        format: *const i8,
        args: ModuleTypeIndex,
        args_3: *const i8,
    ) {
        Self::errorf_ModuleTypeIndex_const_i8_ptr_u32(this, Self::pc_offset(this), format, args, args_3);
    }

    #[inline(never)]
    pub unsafe fn errorf_ModuleTypeIndex(this: *mut Self, format: *const i8, args: ModuleTypeIndex) {
        Self::errorf_ModuleTypeIndex_u32(this, Self::pc_offset(this), format, args);
    }

    #[inline(never)]
    pub unsafe fn errorf_SwitchKind(this: *mut Self, format: *const i8, args: SwitchKind) {
        Self::errorf_SwitchKind_u32(this, Self::pc_offset(this), format, args);
    }

    #[inline(never)]
    pub unsafe fn errorf_WasmOpcode(this: *mut Self, format: *const i8, args: WasmOpcode) {
        Self::errorf_WasmOpcode_u32(this, Self::pc_offset(this), format, args);
    }

    #[inline(never)]
    pub unsafe fn errorf_const_i8_ptr_c9a5(
        this: *mut Self,
        pc: *const u8,
        format: *const i8,
        args: *const i8,
        args_4: *const i8,
        args_5: *const i8,
        args_6: *const i8,
    ) {
        Self::errorf_const_i8_ptr_1f1c(this, Self::pc_offset_u8_ptr(this, pc), format, args, args_4, args_5, args_6);
    }

    #[inline(never)]
    pub unsafe fn errorf_const_i8_ptr_const_i8_ptr_u8_ptr(
        this: *mut Self,
        pc: *const u8,
        format: *const i8,
        args: *const i8,
        args_4: *const i8,
    ) {
        Self::errorf_const_i8_ptr_const_i8_ptr_u32(this, Self::pc_offset_u8_ptr(this, pc), format, args, args_4);
    }

    #[inline(never)]
    pub unsafe fn errorf_const_i8_ptr_i32_e1b1(
        this: *mut Self,
        pc: *const u8,
        format: *const i8,
        args: *const i8,
        args_4: i32,
        args_5: *const i8,
        args_6: *const i8,
        args_7: *const i8,
    ) {
        Self::errorf_const_i8_ptr_i32_71b4(
            this,
            Self::pc_offset_u8_ptr(this, pc),
            format,
            args,
            args_4,
            args_5,
            args_6,
            args_7,
        );
    }

    #[inline(never)]
    pub unsafe fn errorf_const_i8_ptr_u8_u8_u8_ptr(
        this: *mut Self,
        pc: *const u8,
        format: *const i8,
        args: *const i8,
        args_4: u8,
        args_5: u8,
    ) {
        Self::errorf_const_i8_ptr_u8_u8(this, Self::pc_offset_u8_ptr(this, pc), format, args, args_4, args_5);
    }

    #[inline(never)]
    pub unsafe fn errorf_const_i8_ptr_u8_u8_ptr(
        this: *mut Self,
        pc: *const u8,
        format: *const i8,
        args: *const i8,
        args_4: u8,
    ) {
        Self::errorf_const_i8_ptr_u8(this, Self::pc_offset_u8_ptr(this, pc), format, args, args_4);
    }

    #[inline(never)]
    pub unsafe fn errorf_const_i8_ptr_u32_const_i8_ptr_u8_ptr(
        this: *mut Self,
        pc: *const u8,
        format: *const i8,
        args: *const i8,
        args_4: u32,
        args_5: *const i8,
    ) {
        Self::errorf_const_i8_ptr_u32_const_i8_ptr_u32(
            this,
            Self::pc_offset_u8_ptr(this, pc),
            format,
            args,
            args_4,
            args_5,
        );
    }

    #[inline(never)]
    pub unsafe fn errorf_const_i8_ptr_u32_1b98(
        this: *mut Self,
        pc: *const u8,
        format: *const i8,
        args: *const i8,
        args_4: u32,
        args_5: i32,
        args_6: *const i8,
    ) {
        Self::errorf_const_i8_ptr_u32_76e6(
            this,
            Self::pc_offset_u8_ptr(this, pc),
            format,
            args,
            args_4,
            args_5,
            args_6,
        );
    }

    #[inline(never)]
    pub unsafe fn errorf_const_i8_ptr_u32_usize_u8_ptr(
        this: *mut Self,
        pc: *const u8,
        format: *const i8,
        args: *const i8,
        args_4: u32,
        args_5: usize,
    ) {
        Self::errorf_const_i8_ptr_u32_usize(this, Self::pc_offset_u8_ptr(this, pc), format, args, args_4, args_5);
    }

    #[inline(never)]
    pub unsafe fn errorf_const_i8_ptr_u32_u8_ptr(
        this: *mut Self,
        pc: *const u8,
        format: *const i8,
        args: *const i8,
        args_4: u32,
    ) {
        Self::errorf_const_i8_ptr_u32_u32_i8_ptr_i8_ptr_u32_336(
            this,
            Self::pc_offset_u8_ptr(this, pc),
            format,
            args,
            args_4,
        );
    }

    #[inline(never)]
    pub unsafe fn errorf_const_i8_ptr_513c(
        this: *mut Self,
        pc: *const u8,
        format: *const i8,
        args: *const i8,
        args_4: usize,
        args_5: *const i8,
        args_6: u32,
        args_7: *const i8,
    ) {
        Self::errorf_const_i8_ptr_b40d(
            this,
            Self::pc_offset_u8_ptr(this, pc),
            format,
            args,
            args_4,
            args_5,
            args_6,
            args_7,
        );
    }

    #[inline(never)]
    pub unsafe fn errorf_const_i8_ptr_2fe5(
        this: *mut Self,
        pc: *const u8,
        format: *const i8,
        args: *const i8,
        args_4: usize,
        args_5: *const i8,
        args_6: usize,
        args_7: *const i8,
    ) {
        Self::errorf_const_i8_ptr_9421(
            this,
            Self::pc_offset_u8_ptr(this, pc),
            format,
            args,
            args_4,
            args_5,
            args_6,
            args_7,
        );
    }

    #[inline(never)]
    pub unsafe fn errorf_const_i8_ptr_usize_usize_u8_ptr(
        this: *mut Self,
        pc: *const u8,
        format: *const i8,
        args: *const i8,
        args_4: usize,
        args_5: usize,
    ) {
        Self::errorf_const_i8_ptr_usize_usize(this, Self::pc_offset_u8_ptr(this, pc), format, args, args_4, args_5);
    }

    #[inline(never)]
    pub unsafe fn errorf_const_i8_ptr_u8_ptr(this: *mut Self, pc: *const u8, format: *const i8, args: *const i8) {
        Self::errorf_const_i8_ptr_u32_i8_ptr_i8_ptr_336(this, Self::pc_offset_u8_ptr(this, pc), format, args);
    }

    #[inline(never)]
    pub unsafe fn errorf_i32_const_i8_ptr_14ac(
        this: *mut Self,
        pc: *const u8,
        format: *const i8,
        args: i32,
        args_4: *const i8,
        args_5: *const i8,
        args_6: u32,
        args_7: *const i8,
        args_8: u32,
    ) {
        Self::errorf_i32_const_i8_ptr_bf23(
            this,
            Self::pc_offset_u8_ptr(this, pc),
            format,
            args,
            args_4,
            args_5,
            args_6,
            args_7,
            args_8,
        );
    }

    #[inline(never)]
    pub unsafe fn errorf_isize_u8_ptr(this: *mut Self, pc: *const u8, format: *const i8, args: isize) {
        Self::errorf_isize(this, Self::pc_offset_u8_ptr(this, pc), format, args);
    }

    #[inline(never)]
    pub unsafe fn errorf_u8_const_i8_ptr_u32_u32_u8_ptr(
        this: *mut Self,
        pc: *const u8,
        format: *const i8,
        args: u8,
        args_4: *const i8,
        args_5: u32,
        args_6: u32,
    ) {
        Self::errorf_u8_const_i8_ptr_u32_u32(
            this,
            Self::pc_offset_u8_ptr(this, pc),
            format,
            args,
            args_4,
            args_5,
            args_6,
        );
    }

    #[inline(never)]
    pub unsafe fn errorf_u8_u8_u8_ptr(this: *mut Self, pc: *const u8, format: *const i8, args: u8, args_4: u8) {
        Self::errorf_u8_u8(this, Self::pc_offset_u8_ptr(this, pc), format, args, args_4);
    }

    #[inline(never)]
    pub unsafe fn errorf_u8_ImportExportKindCode_u8_ptr(
        this: *mut Self,
        pc: *const u8,
        format: *const i8,
        args: u8,
        args_4: ImportExportKindCode,
    ) {
        Self::errorf_u8_ImportExportKindCode(this, Self::pc_offset_u8_ptr(this, pc), format, args, args_4);
    }

    #[inline(never)]
    pub unsafe fn errorf_u8_u8_ptr(this: *mut Self, pc: *const u8, format: *const i8, args: u8) {
        Self::errorf_u8(this, Self::pc_offset_u8_ptr(this, pc), format, args);
    }

    #[inline(never)]
    pub unsafe fn errorf_u32_const_i8_ptr_604b(
        this: *mut Self,
        pc: *const u8,
        format: *const i8,
        args: u32,
        args_4: *const i8,
        args_5: *const i8,
        args_6: u32,
        args_7: *const i8,
    ) {
        Self::errorf_u32_const_i8_ptr_31b2(
            this,
            Self::pc_offset_u8_ptr(this, pc),
            format,
            args,
            args_4,
            args_5,
            args_6,
            args_7,
        );
    }

    #[inline(never)]
    pub unsafe fn errorf_u32_const_i8_ptr_u8_ptr(
        this: *mut Self,
        pc: *const u8,
        format: *const i8,
        args: u32,
        args_4: *const i8,
    ) {
        Self::errorf_u32_const_i8_ptr_u32_i8_ptr_u32_i8_ptr_336(
            this,
            Self::pc_offset_u8_ptr(this, pc),
            format,
            args,
            args_4,
        );
    }

    #[inline(never)]
    pub unsafe fn errorf_u32_i32_u8_ptr(this: *mut Self, pc: *const u8, format: *const i8, args: u32, args_4: i32) {
        Self::errorf_u32_i32(this, Self::pc_offset_u8_ptr(this, pc), format, args, args_4);
    }

    #[inline(never)]
    pub unsafe fn errorf_u32_u32_const_i8_ptr_u8_ptr(
        this: *mut Self,
        pc: *const u8,
        format: *const i8,
        args: u32,
        args_4: u32,
        args_5: *const i8,
    ) {
        Self::errorf_u32_u32_const_i8_ptr_u32(this, Self::pc_offset_u8_ptr(this, pc), format, args, args_4, args_5);
    }

    #[inline(never)]
    pub unsafe fn errorf_u32_u32_u32_u32_u32_u32_u32_u32_u8_ptr(
        this: *mut Self,
        pc: *const u8,
        format: *const i8,
        args: u32,
        args_4: u32,
        args_5: u32,
        args_6: u32,
        args_7: u32,
        args_8: u32,
        args_9: u32,
        args_10: u32,
    ) {
        Self::errorf_u32_u32_u32_u32_u32_u32_u32_u32(
            this,
            Self::pc_offset_u8_ptr(this, pc),
            format,
            args,
            args_4,
            args_5,
            args_6,
            args_7,
            args_8,
            args_9,
            args_10,
        );
    }

    #[inline(never)]
    pub unsafe fn errorf_u32_u32_u32_u32_u8_ptr(
        this: *mut Self,
        pc: *const u8,
        format: *const i8,
        args: u32,
        args_4: u32,
        args_5: u32,
        args_6: u32,
    ) {
        Self::errorf_u32_u32_u32_u32(this, Self::pc_offset_u8_ptr(this, pc), format, args, args_4, args_5, args_6);
    }

    #[inline(never)]
    pub unsafe fn errorf_u32_u32_u8_ptr(this: *mut Self, pc: *const u8, format: *const i8, args: u32, args_4: u32) {
        Self::errorf_u32_u32_u32(this, Self::pc_offset_u8_ptr(this, pc), format, args, args_4);
    }

    #[inline(never)]
    pub unsafe fn errorf_u32_usize_const_i8_ptr_u8_ptr(
        this: *mut Self,
        pc: *const u8,
        format: *const i8,
        args: u32,
        args_4: usize,
        args_5: *const i8,
    ) {
        Self::errorf_u32_usize_const_i8_ptr(this, Self::pc_offset_u8_ptr(this, pc), format, args, args_4, args_5);
    }

    #[inline(never)]
    pub unsafe fn errorf_u32_usize_u8_ptr(this: *mut Self, pc: *const u8, format: *const i8, args: u32, args_4: usize) {
        Self::errorf_u32_usize_u32(this, Self::pc_offset_u8_ptr(this, pc), format, args, args_4);
    }

    #[inline(never)]
    pub unsafe fn errorf_u32_u8_ptr(this: *mut Self, pc: *const u8, format: *const i8, args: u32) {
        Self::errorf_u32_u32_i8_ptr_u32_336(this, Self::pc_offset_u8_ptr(this, pc), format, args);
    }

    #[inline(never)]
    pub unsafe fn errorf_usize_u32_usize_u8_ptr(
        this: *mut Self,
        pc: *const u8,
        format: *const i8,
        args: usize,
        args_4: u32,
        args_5: usize,
    ) {
        Self::errorf_usize_u32_usize(this, Self::pc_offset_u8_ptr(this, pc), format, args, args_4, args_5);
    }

    #[inline(never)]
    pub unsafe fn errorf_usize_u8_ptr(this: *mut Self, pc: *const u8, format: *const i8, args: usize) {
        Self::errorf_usize(this, Self::pc_offset_u8_ptr(this, pc), format, args);
    }

    #[inline(never)]
    pub unsafe fn errorf_ImportExportKindCode_u8_ptr(
        this: *mut Self,
        pc: *const u8,
        format: *const i8,
        args: ImportExportKindCode,
    ) {
        Self::errorf_ImportExportKindCode(this, Self::pc_offset_u8_ptr(this, pc), format, args);
    }

    #[inline(never)]
    pub unsafe fn errorf_ModuleTypeIndex_u8_ptr(
        this: *mut Self,
        pc: *const u8,
        format: *const i8,
        args: ModuleTypeIndex,
    ) {
        Self::errorf_ModuleTypeIndex_u32(this, Self::pc_offset_u8_ptr(this, pc), format, args);
    }

    #[inline(never)]
    pub unsafe fn errorf_ValueTypeCode_u8_ptr(this: *mut Self, pc: *const u8, format: *const i8, args: ValueTypeCode) {
        Self::errorf_ValueTypeCode(this, Self::pc_offset_u8_ptr(this, pc), format, args);
    }

    #[inline(never)]
    pub unsafe fn errorf_const_i8_ptr_1f1c(
        this: *mut Self,
        offset: u32,
        format: *const i8,
        args: *const i8,
        args_4: *const i8,
        args_5: *const i8,
        args_6: *const i8,
    ) {
        Self::verrorf(this, offset, format, rt::va!(args, args_4, args_5, args_6));
    }

    #[inline(never)]
    pub unsafe fn errorf_const_i8_ptr_5437(
        this: *mut Self,
        offset: u32,
        format: *const i8,
        args: *const i8,
        args_4: *const i8,
        args_5: *const i8,
    ) {
        Self::verrorf(this, offset, format, rt::va!(args, args_4, args_5));
    }

    #[inline(never)]
    pub unsafe fn errorf_const_i8_ptr_const_i8_ptr_u32(
        this: *mut Self,
        offset: u32,
        format: *const i8,
        args: *const i8,
        args_4: *const i8,
    ) {
        Self::verrorf(this, offset, format, rt::va!(args, args_4));
    }

    #[inline(never)]
    pub unsafe fn errorf_const_i8_ptr_i32_71b4(
        this: *mut Self,
        offset: u32,
        format: *const i8,
        args: *const i8,
        args_4: i32,
        args_5: *const i8,
        args_6: *const i8,
        args_7: *const i8,
    ) {
        Self::verrorf(this, offset, format, rt::va!(args, args_4, args_5, args_6, args_7));
    }

    #[inline(never)]
    pub unsafe fn errorf_const_i8_ptr_i32_i32_u32(
        this: *mut Self,
        offset: u32,
        format: *const i8,
        args: *const i8,
        args_4: i32,
        args_5: i32,
    ) {
        Self::verrorf(this, offset, format, rt::va!(args, args_4, args_5));
    }

    #[inline(never)]
    pub unsafe fn errorf_const_i8_ptr_u8_u8(
        this: *mut Self,
        offset: u32,
        format: *const i8,
        args: *const i8,
        args_4: u8,
        args_5: u8,
    ) {
        Self::verrorf(this, offset, format, rt::va!(args, args_4 as i32, args_5 as i32));
    }

    #[inline(never)]
    pub unsafe fn errorf_const_i8_ptr_u8(this: *mut Self, offset: u32, format: *const i8, args: *const i8, args_4: u8) {
        Self::verrorf(this, offset, format, rt::va!(args, args_4 as i32));
    }

    #[inline(never)]
    pub unsafe fn errorf_const_i8_ptr_u32_9016(
        this: *mut Self,
        offset: u32,
        format: *const i8,
        args: *const i8,
        args_4: u32,
        args_5: *const i8,
        args_6: *const i8,
    ) {
        Self::verrorf(this, offset, format, rt::va!(args, args_4, args_5, args_6));
    }

    #[inline(never)]
    pub unsafe fn errorf_const_i8_ptr_u32_const_i8_ptr_u32(
        this: *mut Self,
        offset: u32,
        format: *const i8,
        args: *const i8,
        args_4: u32,
        args_5: *const i8,
    ) {
        Self::verrorf(this, offset, format, rt::va!(args, args_4, args_5));
    }

    #[inline(never)]
    pub unsafe fn errorf_const_i8_ptr_u32_76e6(
        this: *mut Self,
        offset: u32,
        format: *const i8,
        args: *const i8,
        args_4: u32,
        args_5: i32,
        args_6: *const i8,
    ) {
        Self::verrorf(this, offset, format, rt::va!(args, args_4, args_5, args_6));
    }

    #[inline(never)]
    pub unsafe fn errorf_const_i8_ptr_u32_8cac(
        this: *mut Self,
        offset: u32,
        format: *const i8,
        args: *const i8,
        args_4: u32,
        args_5: u32,
        args_6: *const i8,
    ) {
        Self::verrorf(this, offset, format, rt::va!(args, args_4, args_5, args_6));
    }

    #[inline(never)]
    pub unsafe fn errorf_const_i8_ptr_u32_u32_u32(
        this: *mut Self,
        offset: u32,
        format: *const i8,
        args: *const i8,
        args_4: u32,
        args_5: u32,
    ) {
        Self::verrorf(this, offset, format, rt::va!(args, args_4, args_5));
    }

    #[inline(never)]
    pub unsafe fn errorf_const_i8_ptr_u32_usize(
        this: *mut Self,
        offset: u32,
        format: *const i8,
        args: *const i8,
        args_4: u32,
        args_5: usize,
    ) {
        Self::verrorf(this, offset, format, rt::va!(args, args_4, args_5));
    }

    #[inline(never)]
    pub unsafe fn errorf_const_i8_ptr_u32_u32_i8_ptr_i8_ptr_u32_336(
        this: *mut Self,
        offset: u32,
        format: *const i8,
        args: *const i8,
        args_4: u32,
    ) {
        Self::verrorf(this, offset, format, rt::va!(args, args_4));
    }

    #[inline(never)]
    pub unsafe fn errorf_const_i8_ptr_b40d(
        this: *mut Self,
        offset: u32,
        format: *const i8,
        args: *const i8,
        args_4: usize,
        args_5: *const i8,
        args_6: u32,
        args_7: *const i8,
    ) {
        Self::verrorf(this, offset, format, rt::va!(args, args_4, args_5, args_6, args_7));
    }

    #[inline(never)]
    pub unsafe fn errorf_const_i8_ptr_9421(
        this: *mut Self,
        offset: u32,
        format: *const i8,
        args: *const i8,
        args_4: usize,
        args_5: *const i8,
        args_6: usize,
        args_7: *const i8,
    ) {
        Self::verrorf(this, offset, format, rt::va!(args, args_4, args_5, args_6, args_7));
    }

    #[inline(never)]
    pub unsafe fn errorf_const_i8_ptr_usize_usize(
        this: *mut Self,
        offset: u32,
        format: *const i8,
        args: *const i8,
        args_4: usize,
        args_5: usize,
    ) {
        Self::verrorf(this, offset, format, rt::va!(args, args_4, args_5));
    }

    #[inline(never)]
    pub unsafe fn errorf_const_i8_ptr_f561(
        this: *mut Self,
        offset: u32,
        format: *const i8,
        args: *const i8,
        args_4: ModuleTypeIndex,
        args_5: *const i8,
    ) {
        Self::verrorf(this, offset, format, rt::va!(args, rt::word_of::<ModuleTypeIndex>(args_4), args_5));
    }

    #[inline(never)]
    pub unsafe fn errorf_const_i8_ptr_6204(
        this: *mut Self,
        offset: u32,
        format: *const i8,
        args: *const i8,
        args_4: ModuleTypeIndex,
        args_5: u32,
        args_6: *const i8,
    ) {
        Self::verrorf(this, offset, format, rt::va!(args, rt::word_of::<ModuleTypeIndex>(args_4), args_5, args_6));
    }

    #[inline(never)]
    pub unsafe fn errorf_const_i8_ptr_u32_i8_ptr_i8_ptr_336(
        this: *mut Self,
        offset: u32,
        format: *const i8,
        args: *const i8,
    ) {
        Self::verrorf(this, offset, format, rt::va!(args));
    }

    #[inline(never)]
    pub unsafe fn errorf_i32_const_i8_ptr_bf23(
        this: *mut Self,
        offset: u32,
        format: *const i8,
        args: i32,
        args_4: *const i8,
        args_5: *const i8,
        args_6: u32,
        args_7: *const i8,
        args_8: u32,
    ) {
        Self::verrorf(this, offset, format, rt::va!(args, args_4, args_5, args_6, args_7, args_8));
    }

    #[inline(never)]
    pub unsafe fn errorf_i32_u32_u32_i8_ptr_i32_u32_336(
        this: *mut Self,
        offset: u32,
        format: *const i8,
        args: i32,
        args_4: u32,
    ) {
        Self::verrorf(this, offset, format, rt::va!(args, args_4));
    }

    #[inline(never)]
    pub unsafe fn errorf_i32_u32_i8_ptr_i32_336(this: *mut Self, offset: u32, format: *const i8, args: i32) {
        Self::verrorf(this, offset, format, rt::va!(args));
    }

    #[inline(never)]
    pub unsafe fn errorf_isize(this: *mut Self, offset: u32, format: *const i8, args: isize) {
        Self::verrorf(this, offset, format, rt::va!(args));
    }

    #[inline(never)]
    pub unsafe fn errorf_u8_const_i8_ptr_u32_u32(
        this: *mut Self,
        offset: u32,
        format: *const i8,
        args: u8,
        args_4: *const i8,
        args_5: u32,
        args_6: u32,
    ) {
        Self::verrorf(this, offset, format, rt::va!(args as i32, args_4, args_5, args_6));
    }

    #[inline(never)]
    pub unsafe fn errorf_u8_u8(this: *mut Self, offset: u32, format: *const i8, args: u8, args_4: u8) {
        Self::verrorf(this, offset, format, rt::va!(args as i32, args_4 as i32));
    }

    #[inline(never)]
    pub unsafe fn errorf_u8_u32(this: *mut Self, offset: u32, format: *const i8, args: u8, args_4: u32) {
        Self::verrorf(this, offset, format, rt::va!(args as i32, args_4));
    }

    #[inline(never)]
    pub unsafe fn errorf_u8_ImportExportKindCode(
        this: *mut Self,
        offset: u32,
        format: *const i8,
        args: u8,
        args_4: ImportExportKindCode,
    ) {
        Self::verrorf(this, offset, format, rt::va!(args as i32, args_4 as i32));
    }

    #[inline(never)]
    pub unsafe fn errorf_u8(this: *mut Self, offset: u32, format: *const i8, args: u8) {
        Self::verrorf(this, offset, format, rt::va!(args as i32));
    }

    #[inline(never)]
    pub unsafe fn errorf_u32_const_i8_ptr_31b2(
        this: *mut Self,
        offset: u32,
        format: *const i8,
        args: u32,
        args_4: *const i8,
        args_5: *const i8,
        args_6: u32,
        args_7: *const i8,
    ) {
        Self::verrorf(this, offset, format, rt::va!(args, args_4, args_5, args_6, args_7));
    }

    #[inline(never)]
    pub unsafe fn errorf_u32_const_i8_ptr_const_i8_ptr_u32(
        this: *mut Self,
        offset: u32,
        format: *const i8,
        args: u32,
        args_4: *const i8,
        args_5: *const i8,
    ) {
        Self::verrorf(this, offset, format, rt::va!(args, args_4, args_5));
    }

    #[inline(never)]
    pub unsafe fn errorf_u32_const_i8_ptr_u32_u32(
        this: *mut Self,
        offset: u32,
        format: *const i8,
        args: u32,
        args_4: *const i8,
        args_5: u32,
    ) {
        Self::verrorf(this, offset, format, rt::va!(args, args_4, args_5));
    }

    #[inline(never)]
    pub unsafe fn errorf_u32_const_i8_ptr_u32_i8_ptr_u32_i8_ptr_336(
        this: *mut Self,
        offset: u32,
        format: *const i8,
        args: u32,
        args_4: *const i8,
    ) {
        Self::verrorf(this, offset, format, rt::va!(args, args_4));
    }

    #[inline(never)]
    pub unsafe fn errorf_u32_i32(this: *mut Self, offset: u32, format: *const i8, args: u32, args_4: i32) {
        Self::verrorf(this, offset, format, rt::va!(args, args_4));
    }

    #[inline(never)]
    pub unsafe fn errorf_u32_u32_const_i8_ptr_u32(
        this: *mut Self,
        offset: u32,
        format: *const i8,
        args: u32,
        args_4: u32,
        args_5: *const i8,
    ) {
        Self::verrorf(this, offset, format, rt::va!(args, args_4, args_5));
    }

    #[inline(never)]
    pub unsafe fn errorf_u32_u32_u32_u32_u32_u32_u32_u32(
        this: *mut Self,
        offset: u32,
        format: *const i8,
        args: u32,
        args_4: u32,
        args_5: u32,
        args_6: u32,
        args_7: u32,
        args_8: u32,
        args_9: u32,
        args_10: u32,
    ) {
        Self::verrorf(this, offset, format, rt::va!(args, args_4, args_5, args_6, args_7, args_8, args_9, args_10));
    }

    #[inline(never)]
    pub unsafe fn errorf_u32_u32_u32_u32(
        this: *mut Self,
        offset: u32,
        format: *const i8,
        args: u32,
        args_4: u32,
        args_5: u32,
        args_6: u32,
    ) {
        Self::verrorf(this, offset, format, rt::va!(args, args_4, args_5, args_6));
    }

    #[inline(never)]
    pub unsafe fn errorf_u32_u32_u32(this: *mut Self, offset: u32, format: *const i8, args: u32, args_4: u32) {
        Self::verrorf(this, offset, format, rt::va!(args, args_4));
    }

    #[inline(never)]
    pub unsafe fn errorf_u32_usize_const_i8_ptr(
        this: *mut Self,
        offset: u32,
        format: *const i8,
        args: u32,
        args_4: usize,
        args_5: *const i8,
    ) {
        Self::verrorf(this, offset, format, rt::va!(args, args_4, args_5));
    }

    #[inline(never)]
    pub unsafe fn errorf_u32_usize_u32(this: *mut Self, offset: u32, format: *const i8, args: u32, args_4: usize) {
        Self::verrorf(this, offset, format, rt::va!(args, args_4));
    }

    #[inline(never)]
    pub unsafe fn errorf_u32_u32_i8_ptr_u32_336(this: *mut Self, offset: u32, format: *const i8, args: u32) {
        Self::verrorf(this, offset, format, rt::va!(args));
    }

    #[inline(never)]
    pub unsafe fn errorf_usize_u32_usize(
        this: *mut Self,
        offset: u32,
        format: *const i8,
        args: usize,
        args_4: u32,
        args_5: usize,
    ) {
        Self::verrorf(this, offset, format, rt::va!(args, args_4, args_5));
    }

    #[inline(never)]
    pub unsafe fn errorf_usize_u32_u32(this: *mut Self, offset: u32, format: *const i8, args: usize, args_4: u32) {
        Self::verrorf(this, offset, format, rt::va!(args, args_4));
    }

    #[inline(never)]
    pub unsafe fn errorf_usize(this: *mut Self, offset: u32, format: *const i8, args: usize) {
        Self::verrorf(this, offset, format, rt::va!(args));
    }

    #[inline(never)]
    pub unsafe fn errorf_ImportExportKindCode(
        this: *mut Self,
        offset: u32,
        format: *const i8,
        args: ImportExportKindCode,
    ) {
        Self::verrorf(this, offset, format, rt::va!(args as i32));
    }

    #[inline(never)]
    pub unsafe fn errorf_ModuleTypeIndex_const_i8_ptr_u32(
        this: *mut Self,
        offset: u32,
        format: *const i8,
        args: ModuleTypeIndex,
        args_4: *const i8,
    ) {
        Self::verrorf(this, offset, format, rt::va!(rt::word_of::<ModuleTypeIndex>(args), args_4));
    }

    #[inline(never)]
    pub unsafe fn errorf_ModuleTypeIndex_u32(this: *mut Self, offset: u32, format: *const i8, args: ModuleTypeIndex) {
        Self::verrorf(this, offset, format, rt::va!(rt::word_of::<ModuleTypeIndex>(args)));
    }

    #[inline(never)]
    pub unsafe fn errorf_SwitchKind_u32(this: *mut Self, offset: u32, format: *const i8, args: SwitchKind) {
        Self::verrorf(this, offset, format, rt::va!(args as i32));
    }

    #[inline(never)]
    pub unsafe fn errorf_ValueTypeCode(this: *mut Self, offset: u32, format: *const i8, args: ValueTypeCode) {
        Self::verrorf(this, offset, format, rt::va!(args as i32));
    }

    #[inline(never)]
    pub unsafe fn errorf_WasmOpcode_u32(this: *mut Self, offset: u32, format: *const i8, args: WasmOpcode) {
        Self::verrorf(this, offset, format, rt::va!(args as i32));
    }

    // Behavior triggered on first error, overridden in subclasses.
    #[inline]
    pub unsafe fn onFirstError(this: *mut Self) {}

    // Debugging helper to print a bytes range as hex bytes.
    #[inline]
    pub unsafe fn traceByteRange(this: *mut Self, start: *const u8, end: *const u8) {
        let mut p = start;
        while p < end {
            if FlagValues::trace_wasm_decoder.to_bool() {
                PrintF(c"%02x ".as_ptr(), rt::va!(*p as i32));
            }
            p = p.add(1);
        }
    }

    // Debugging helper to print bytes up to the end.
    #[inline]
    pub unsafe fn traceOffEnd(this: *mut Self) {
        Self::traceByteRange(this, (*this).pc_, (*this).end_);
        if FlagValues::trace_wasm_decoder.to_bool() {
            PrintF(c"<end>\n".as_ptr(), rt::va!());
        }
    }

    // Converts the given value to a {Result}, copying the error if necessary.
    #[inline]
    pub unsafe fn toResult_00c8(
        ret: *mut Result__shared_ptr_WasmModule,
        this: *mut Self,
        val: *const shared_ptr_WasmModule,
    ) {
        if Self::failed(this) {
            if FlagValues::trace_wasm_decoder.to_bool() {
                PrintF(
                    c"Result error: %s\n".as_ptr(),
                    rt::va!(string::c_str(WasmError::message(&raw const (*this).error_))),
                );
            }
            {
                rt::temp!(t_1, WasmError);
                WasmError::wasm_ctor_WasmError_ref_ad0c7(t_1.p(), &raw const (*this).error_);
                Result__shared_ptr_WasmModule::ctor(ret, t_1.live());
            }
            return;
        }
        Result__shared_ptr_WasmModule::ctor_const_shared_ptr_WasmModule(ret, *val);
    }

    #[inline]
    pub unsafe fn toResult_mutrtcvoid_mutrtcvoid(ret: *mut VoidResult, this: *mut Self, val: *mut *mut rt::c_void) {
        if Self::failed(this) {
            if FlagValues::trace_wasm_decoder.to_bool() {
                PrintF(
                    c"Result error: %s\n".as_ptr(),
                    rt::va!(string::c_str(WasmError::message(&raw const (*this).error_))),
                );
            }
            {
                rt::temp!(t_1, WasmError);
                WasmError::wasm_ctor_WasmError_ref_ad0c7(t_1.p(), &raw const (*this).error_);
                VoidResult::ctor(ret, t_1.live());
            }
            return;
        }
        VoidResult::ctor_mutrtcvoid(ret, val);
    }

    #[inline]
    pub unsafe fn toResult_e2db(ret: *mut Result__3ab2, this: *mut Self, val: *mut pair_968c) {
        if Self::failed(this) {
            if FlagValues::trace_wasm_decoder.to_bool() {
                PrintF(
                    c"Result error: %s\n".as_ptr(),
                    rt::va!(string::c_str(WasmError::message(&raw const (*this).error_))),
                );
            }
            {
                rt::temp!(t_1, WasmError);
                WasmError::wasm_ctor_WasmError_ref_ad0c7(t_1.p(), &raw const (*this).error_);
                Result__3ab2::ctor(ret, t_1.live());
            }
            return;
        }
        Result__3ab2::ctor_56e6(ret, val);
    }

    // Resets the boundaries of this decoder.
    #[inline]
    pub unsafe fn Reset_u8_ptr(this: *mut Self, start: *const u8, end: *const u8, buffer_offset: u32) {
        (*this).start_ = start;
        (*this).pc_ = start;
        (*this).end_ = end;
        (*this).buffer_offset_ = buffer_offset;
        {
            rt::temp!(t_1, WasmError);
            WasmError::ctor(t_1.p());
            WasmError::op_assign(&raw mut (*this).error_, t_1.live())
        };
    }

    #[inline]
    pub unsafe fn Reset(this: *mut Self, bytes: Vector_const_u8, buffer_offset: u32) {
        Self::Reset_u8_ptr(this, bytes.begin(), bytes.end(), buffer_offset);
    }

    #[inline]
    pub unsafe fn ok(this: *const Self) -> bool { !Self::failed(this) }

    #[inline]
    pub unsafe fn failed(this: *const Self) -> bool { WasmError::has_error(&raw const (*this).error_) }

    #[inline]
    pub unsafe fn more(this: *const Self) -> bool { (*this).pc_ < (*this).end_ }

    #[inline]
    pub unsafe fn error(this: *const Self) -> *const WasmError { &raw const (*this).error_ }

    #[inline]
    pub unsafe fn start(this: *const Self) -> *const u8 { (*this).start_ }

    #[inline]
    pub unsafe fn pc(this: *const Self) -> *const u8 { (*this).pc_ }

    #[inline(always)]
    pub unsafe fn position(this: *const Self) -> u32 { rt::ptr_diff((*this).pc_, (*this).start_) as u32 }

    // This needs to be inlined for performance (see https://crbug.com/910432).
    #[inline(always)]
    pub unsafe fn pc_offset_u8_ptr(this: *const Self, pc: *const u8) -> u32 {
        (rt::ptr_diff(pc, (*this).start_) as u32).wrapping_add((*this).buffer_offset_)
    }

    #[inline]
    pub unsafe fn pc_offset(this: *const Self) -> u32 { Self::pc_offset_u8_ptr(this, (*this).pc_) }

    #[inline]
    pub unsafe fn buffer_offset(this: *const Self) -> u32 { (*this).buffer_offset_ }

    // Takes an offset relative to the module start and returns an offset relative
    // to the current buffer of the decoder.
    #[inline]
    pub unsafe fn GetBufferRelativeOffset(this: *const Self, offset: u32) -> u32 {
        offset.wrapping_sub((*this).buffer_offset_)
    }

    #[inline]
    pub unsafe fn end(this: *const Self) -> *const u8 { (*this).end_ }

    #[inline]
    pub unsafe fn set_end(this: *mut Self, end: *const u8) { (*this).end_ = end; }

    // Check if the uint8_t at {offset} from the current pc equals {expected}.
    #[inline]
    pub unsafe fn lookahead(this: *mut Self, offset: i32, expected: u8) -> bool {
        rt::ptr_diff((*this).end_, (*this).pc_) > offset as isize && *(*this).pc_.offset(offset as isize) == expected
    }

    #[inline(never)]
    pub unsafe fn verrorf(this: *mut Self, offset: u32, format: *const i8, va_: rt::Varargs) {
        // Only report the first error.
        if !Self::ok(this) {
            return;
        }
        rt::large!(buffer, array_i8_256);
        let mut args = rt::room!([__va_list_tag; 1]);
        rt::va_start(&raw mut args as *mut rt::VaList, va_);
        let len = VSNPrintF(span_i8::new_i8_256(buffer), format, &raw mut args as *mut __va_list_tag);
        let _cmp = CmpLTImpl_i32_i32(0, len);
        rt::check!(_cmp, V8_Fatal, c"0 < len");
        {
            rt::temp!(t_2, string);
            rt::temp!(t_1, WasmError);
            WasmError::ctor_u32_string(t_1.p(), offset, {
                string::ctor_i8_ptr(t_2.p(), array_i8_256::data(buffer), len as usize, rt::zeroed!(allocator_i8));
                t_2.live()
            });
            WasmError::op_assign(&raw mut (*this).error_, t_1.live())
        };
        ((**(this as *const *const Decoder_vtable)).onFirstError)(this);
    }

    #[inline]
    pub unsafe fn read_little_endian_u8_FullValidationTag(this: *mut Self, pc: *const u8, msg: *const i8) -> u8 {
        if Decoder_FullValidationTag::validate {
            if size_of::<u8>() as isize > rt::ptr_diff((*this).end_, pc) {
                Self::error_u8_ptr(this, pc, msg);
                return 0;
            }
        }
        ReadLittleEndianValue_u8(pc as usize)
    }

    #[inline]
    pub unsafe fn read_little_endian_u8_NoValidationTag(this: *mut Self, pc: *const u8, msg: Decoder_NoName) -> u8 {
        if Decoder_NoValidationTag::validate {
            if size_of::<u8>() as isize > rt::ptr_diff((*this).end_, pc) {
                Self::error_u8_ptr(this, pc, msg.to_i8_ptr());
                return 0;
            }
        }
        ReadLittleEndianValue_u8(pc as usize)
    }

    #[inline]
    pub unsafe fn read_little_endian_u32_FullValidationTag(this: *mut Self, pc: *const u8, msg: *const i8) -> u32 {
        if Decoder_FullValidationTag::validate {
            if size_of::<u32>() as isize > rt::ptr_diff((*this).end_, pc) {
                Self::error_u8_ptr(this, pc, msg);
                return 0;
            }
        }
        ReadLittleEndianValue_u32(pc as usize)
    }

    #[inline]
    pub unsafe fn read_little_endian_u32_NoValidationTag(this: *mut Self, pc: *const u8, msg: Decoder_NoName) -> u32 {
        if Decoder_NoValidationTag::validate {
            if size_of::<u32>() as isize > rt::ptr_diff((*this).end_, pc) {
                Self::error_u8_ptr(this, pc, msg.to_i8_ptr());
                return 0;
            }
        }
        ReadLittleEndianValue_u32(pc as usize)
    }

    #[inline]
    pub unsafe fn read_little_endian_usize_FullValidationTag(this: *mut Self, pc: *const u8, msg: *const i8) -> usize {
        if Decoder_FullValidationTag::validate {
            if size_of::<usize>() as isize > rt::ptr_diff((*this).end_, pc) {
                Self::error_u8_ptr(this, pc, msg);
                return 0;
            }
        }
        ReadLittleEndianValue_usize(pc as usize)
    }

    #[inline]
    pub unsafe fn read_little_endian_usize_NoValidationTag(
        this: *mut Self,
        pc: *const u8,
        msg: Decoder_NoName,
    ) -> usize {
        if Decoder_NoValidationTag::validate {
            if size_of::<usize>() as isize > rt::ptr_diff((*this).end_, pc) {
                Self::error_u8_ptr(this, pc, msg.to_i8_ptr());
                return 0;
            }
        }
        ReadLittleEndianValue_usize(pc as usize)
    }

    #[inline]
    pub unsafe fn consume_little_endian_u8_0(this: *mut Self, name: *const i8) -> u8 {
        if !Self::checkAvailable(this, size_of::<u8>() as u32) {
            Self::traceOffEnd(this);
            (*this).pc_ = (*this).end_;
            return 0;
        }
        let val = Self::read_little_endian_u8_NoValidationTag(this, (*this).pc_, Decoder_NoName::new(name));
        Self::traceByteRange(this, (*this).pc_, (*this).pc_.add(size_of::<u8>()));
        (*this).pc_ = (*this).pc_.add(size_of::<u8>());
        val
    }

    #[inline]
    pub unsafe fn consume_little_endian_u8_1(this: *mut Self, name: *const i8) -> u8 {
        if FlagValues::trace_wasm_decoder.to_bool() {
            PrintF(c"  +%u  %-20s: ".as_ptr(), rt::va!(Self::pc_offset(this), name));
        }
        if !Self::checkAvailable(this, size_of::<u8>() as u32) {
            Self::traceOffEnd(this);
            (*this).pc_ = (*this).end_;
            return 0;
        }
        let val = Self::read_little_endian_u8_NoValidationTag(this, (*this).pc_, Decoder_NoName::new(name));
        Self::traceByteRange(this, (*this).pc_, (*this).pc_.add(size_of::<u8>()));
        if FlagValues::trace_wasm_decoder.to_bool() {
            PrintF(c"= %d\n".as_ptr(), rt::va!(val as i32));
        }
        (*this).pc_ = (*this).pc_.add(size_of::<u8>());
        val
    }

    #[inline]
    pub unsafe fn consume_little_endian_u32_0(this: *mut Self, name: *const i8) -> u32 {
        if !Self::checkAvailable(this, size_of::<u32>() as u32) {
            Self::traceOffEnd(this);
            (*this).pc_ = (*this).end_;
            return 0;
        }
        let val = Self::read_little_endian_u32_NoValidationTag(this, (*this).pc_, Decoder_NoName::new(name));
        Self::traceByteRange(this, (*this).pc_, (*this).pc_.add(size_of::<u32>()));
        (*this).pc_ = (*this).pc_.add(size_of::<u32>());
        val
    }

    // The implementation of LEB-decoding; returns the value and the number of
    // bytes read.
    #[inline(always)]
    pub unsafe fn read_leb_i32_FullValidationTag_0_32(this: *mut Self, pc: *const u8, name: *const i8) -> pair_i32_u32 {
        // Fast path for single-byte integers.
        if (!Decoder_FullValidationTag::validate || pc < (*this).end_) && (*pc & 0x80) == 0 {
            let mut result = *pc as i32;
            // Perform sign extension.
            let sign_ext_shift: i32 = (8 * size_of::<i32>()) as i32 - 7;
            result = result.wrapping_shl(sign_ext_shift as u32).wrapping_shr(sign_ext_shift as u32);
            return pair_i32_u32::new_i32_ref_i32_0(result, 1);
        }
        // Multi-byte unsigned 32-bit LEBs (indices, counts, prefixed opcodes) and
        // 33-bit signed LEBs (WasmGC heap/block type indices) are almost always 2
        // bytes; unsigned 64-bit LEBs (memory offsets) are almost always <= 4
        // bytes. Try a narrow SWAR load first for those, while sending general
        // signed constants (i32.const, i64.const) straight to the 8-byte SWAR load.
        let mut decoded = pair_i32_u32::new_160a();
        pair_i32_u32::op_assign(
            &raw mut decoded,
            &mut Self::read_leb_swar_i32_FullValidationTag_32_usize(this, pc, name),
        );
        decoded
    }

    #[inline(always)]
    pub unsafe fn read_leb_i32_FullValidationTag_1_32(this: *mut Self, pc: *const u8, name: *const i8) -> pair_i32_u32 {
        if FlagValues::trace_wasm_decoder.to_bool() {
            PrintF(c"  +%u  %-20s: ".as_ptr(), rt::va!(Self::pc_offset(this), implicit_cast_const_i8_ptr(name)));
        }
        // Fast path for single-byte integers.
        if (!Decoder_FullValidationTag::validate || pc < (*this).end_) && (*pc & 0x80) == 0 {
            if FlagValues::trace_wasm_decoder.to_bool() {
                PrintF(c"%02x ".as_ptr(), rt::va!(*pc as i32));
            }
            let mut result = *pc as i32;
            // Perform sign extension.
            let sign_ext_shift: i32 = (8 * size_of::<i32>()) as i32 - 7;
            result = result.wrapping_shl(sign_ext_shift as u32).wrapping_shr(sign_ext_shift as u32);
            if FlagValues::trace_wasm_decoder.to_bool() {
                PrintF(c"= %li\n".as_ptr(), rt::va!(result as isize));
            }
            return pair_i32_u32::new_i32_ref_i32_0(result, 1);
        }
        // Multi-byte unsigned 32-bit LEBs (indices, counts, prefixed opcodes) and
        // 33-bit signed LEBs (WasmGC heap/block type indices) are almost always 2
        // bytes; unsigned 64-bit LEBs (memory offsets) are almost always <= 4
        // bytes. Try a narrow SWAR load first for those, while sending general
        // signed constants (i32.const, i64.const) straight to the 8-byte SWAR load.
        let mut decoded = pair_i32_u32::new_160a();
        if FlagValues::trace_wasm_decoder.to_bool() {
            pair_i32_u32::op_assign(
                &raw mut decoded,
                &mut Self::read_leb_byte_by_byte_i32_FullValidationTag_1_32(this, pc, name),
            );
        } else {
            pair_i32_u32::op_assign(
                &raw mut decoded,
                &mut Self::read_leb_swar_i32_FullValidationTag_32_usize(this, pc, name),
            );
        }
        decoded
    }

    #[inline(always)]
    pub unsafe fn read_leb_i32_NoValidationTag_0_32(
        this: *mut Self,
        pc: *const u8,
        name: Decoder_NoName,
    ) -> pair_i32_u32 {
        // Fast path for single-byte integers.
        if (!Decoder_NoValidationTag::validate || pc < (*this).end_) && (*pc & 0x80) == 0 {
            let mut result = *pc as i32;
            // Perform sign extension.
            let sign_ext_shift: i32 = (8 * size_of::<i32>()) as i32 - 7;
            result = result.wrapping_shl(sign_ext_shift as u32).wrapping_shr(sign_ext_shift as u32);
            return pair_i32_u32::new_i32_ref_i32_0(result, 1);
        }
        // Multi-byte unsigned 32-bit LEBs (indices, counts, prefixed opcodes) and
        // 33-bit signed LEBs (WasmGC heap/block type indices) are almost always 2
        // bytes; unsigned 64-bit LEBs (memory offsets) are almost always <= 4
        // bytes. Try a narrow SWAR load first for those, while sending general
        // signed constants (i32.const, i64.const) straight to the 8-byte SWAR load.
        let mut decoded = pair_i32_u32::new_160a();
        pair_i32_u32::op_assign(
            &raw mut decoded,
            &mut Self::read_leb_swar_i32_NoValidationTag_32_usize(this, pc, name),
        );
        decoded
    }

    #[inline(always)]
    pub unsafe fn read_leb_isize_FullValidationTag_0_33(
        this: *mut Self,
        pc: *const u8,
        name: *const i8,
    ) -> pair_isize_u32 {
        // Fast path for single-byte integers.
        if (!Decoder_FullValidationTag::validate || pc < (*this).end_) && (*pc & 0x80) == 0 {
            let mut result = *pc as isize;
            // Perform sign extension.
            let sign_ext_shift: i32 = (8 * size_of::<isize>()) as i32 - 7;
            result = result.wrapping_shl(sign_ext_shift as u32).wrapping_shr(sign_ext_shift as u32);
            return pair_isize_u32::new_isize_ref_i32_0(result, 1);
        }
        // Multi-byte unsigned 32-bit LEBs (indices, counts, prefixed opcodes) and
        // 33-bit signed LEBs (WasmGC heap/block type indices) are almost always 2
        // bytes; unsigned 64-bit LEBs (memory offsets) are almost always <= 4
        // bytes. Try a narrow SWAR load first for those, while sending general
        // signed constants (i32.const, i64.const) straight to the 8-byte SWAR load.
        let mut decoded = pair_isize_u32::new_3a67();
        pair_isize_u32::op_assign(
            &raw mut decoded,
            &mut Self::read_leb_swar_isize_FullValidationTag_33_u16(this, pc, name),
        );
        decoded
    }

    #[inline(always)]
    pub unsafe fn read_leb_isize_FullValidationTag_0_64(
        this: *mut Self,
        pc: *const u8,
        name: *const i8,
    ) -> pair_isize_u32 {
        // Fast path for single-byte integers.
        if (!Decoder_FullValidationTag::validate || pc < (*this).end_) && (*pc & 0x80) == 0 {
            let mut result = *pc as isize;
            // Perform sign extension.
            let sign_ext_shift: i32 = (8 * size_of::<isize>()) as i32 - 7;
            result = result.wrapping_shl(sign_ext_shift as u32).wrapping_shr(sign_ext_shift as u32);
            return pair_isize_u32::new_isize_ref_i32_0(result, 1);
        }
        // Multi-byte unsigned 32-bit LEBs (indices, counts, prefixed opcodes) and
        // 33-bit signed LEBs (WasmGC heap/block type indices) are almost always 2
        // bytes; unsigned 64-bit LEBs (memory offsets) are almost always <= 4
        // bytes. Try a narrow SWAR load first for those, while sending general
        // signed constants (i32.const, i64.const) straight to the 8-byte SWAR load.
        let mut decoded = pair_isize_u32::new_3a67();
        pair_isize_u32::op_assign(
            &raw mut decoded,
            &mut Self::read_leb_swar_isize_FullValidationTag_64_usize(this, pc, name),
        );
        decoded
    }

    #[inline(always)]
    pub unsafe fn read_leb_isize_NoValidationTag_0_33(
        this: *mut Self,
        pc: *const u8,
        name: Decoder_NoName,
    ) -> pair_isize_u32 {
        // Fast path for single-byte integers.
        if (!Decoder_NoValidationTag::validate || pc < (*this).end_) && (*pc & 0x80) == 0 {
            let mut result = *pc as isize;
            // Perform sign extension.
            let sign_ext_shift: i32 = (8 * size_of::<isize>()) as i32 - 7;
            result = result.wrapping_shl(sign_ext_shift as u32).wrapping_shr(sign_ext_shift as u32);
            return pair_isize_u32::new_isize_ref_i32_0(result, 1);
        }
        // Multi-byte unsigned 32-bit LEBs (indices, counts, prefixed opcodes) and
        // 33-bit signed LEBs (WasmGC heap/block type indices) are almost always 2
        // bytes; unsigned 64-bit LEBs (memory offsets) are almost always <= 4
        // bytes. Try a narrow SWAR load first for those, while sending general
        // signed constants (i32.const, i64.const) straight to the 8-byte SWAR load.
        let mut decoded = pair_isize_u32::new_3a67();
        pair_isize_u32::op_assign(
            &raw mut decoded,
            &mut Self::read_leb_swar_isize_NoValidationTag_33_u16(this, pc, name),
        );
        decoded
    }

    #[inline(always)]
    pub unsafe fn read_leb_isize_NoValidationTag_0_64(
        this: *mut Self,
        pc: *const u8,
        name: Decoder_NoName,
    ) -> pair_isize_u32 {
        // Fast path for single-byte integers.
        if (!Decoder_NoValidationTag::validate || pc < (*this).end_) && (*pc & 0x80) == 0 {
            let mut result = *pc as isize;
            // Perform sign extension.
            let sign_ext_shift: i32 = (8 * size_of::<isize>()) as i32 - 7;
            result = result.wrapping_shl(sign_ext_shift as u32).wrapping_shr(sign_ext_shift as u32);
            return pair_isize_u32::new_isize_ref_i32_0(result, 1);
        }
        // Multi-byte unsigned 32-bit LEBs (indices, counts, prefixed opcodes) and
        // 33-bit signed LEBs (WasmGC heap/block type indices) are almost always 2
        // bytes; unsigned 64-bit LEBs (memory offsets) are almost always <= 4
        // bytes. Try a narrow SWAR load first for those, while sending general
        // signed constants (i32.const, i64.const) straight to the 8-byte SWAR load.
        let mut decoded = pair_isize_u32::new_3a67();
        pair_isize_u32::op_assign(
            &raw mut decoded,
            &mut Self::read_leb_swar_isize_NoValidationTag_64_usize(this, pc, name),
        );
        decoded
    }

    #[inline(always)]
    pub unsafe fn read_leb_u32_FullValidationTag_0_32(this: *mut Self, pc: *const u8, name: *const i8) -> pair_u32_u32 {
        // Fast path for single-byte integers.
        if (!Decoder_FullValidationTag::validate || pc < (*this).end_) && (*pc & 0x80) == 0 {
            let result = *pc as u32;
            return pair_u32_u32::new_u32_ref_i32_0(result, 1);
        }
        // Multi-byte unsigned 32-bit LEBs (indices, counts, prefixed opcodes) and
        // 33-bit signed LEBs (WasmGC heap/block type indices) are almost always 2
        // bytes; unsigned 64-bit LEBs (memory offsets) are almost always <= 4
        // bytes. Try a narrow SWAR load first for those, while sending general
        // signed constants (i32.const, i64.const) straight to the 8-byte SWAR load.
        let mut decoded = pair_u32_u32::new_04b7();
        pair_u32_u32::__Cr_op_assign_pair_u32_u32_ref_7f1e1(
            &raw mut decoded,
            &mut Self::read_leb_swar_u32_FullValidationTag_32_u16(this, pc, name),
        );
        decoded
    }

    #[inline(always)]
    pub unsafe fn read_leb_u32_FullValidationTag_1_32(this: *mut Self, pc: *const u8, name: *const i8) -> pair_u32_u32 {
        if FlagValues::trace_wasm_decoder.to_bool() {
            PrintF(c"  +%u  %-20s: ".as_ptr(), rt::va!(Self::pc_offset(this), implicit_cast_const_i8_ptr(name)));
        }
        // Fast path for single-byte integers.
        if (!Decoder_FullValidationTag::validate || pc < (*this).end_) && (*pc & 0x80) == 0 {
            if FlagValues::trace_wasm_decoder.to_bool() {
                PrintF(c"%02x ".as_ptr(), rt::va!(*pc as i32));
            }
            let result = *pc as u32;
            if FlagValues::trace_wasm_decoder.to_bool() {
                PrintF(c"= %lu\n".as_ptr(), rt::va!(result as usize));
            }
            return pair_u32_u32::new_u32_ref_i32_0(result, 1);
        }
        // Multi-byte unsigned 32-bit LEBs (indices, counts, prefixed opcodes) and
        // 33-bit signed LEBs (WasmGC heap/block type indices) are almost always 2
        // bytes; unsigned 64-bit LEBs (memory offsets) are almost always <= 4
        // bytes. Try a narrow SWAR load first for those, while sending general
        // signed constants (i32.const, i64.const) straight to the 8-byte SWAR load.
        let mut decoded = pair_u32_u32::new_04b7();
        if FlagValues::trace_wasm_decoder.to_bool() {
            pair_u32_u32::__Cr_op_assign_pair_u32_u32_ref_7f1e1(
                &raw mut decoded,
                &mut Self::read_leb_byte_by_byte_u32_FullValidationTag_1_32(this, pc, name),
            );
        } else {
            pair_u32_u32::__Cr_op_assign_pair_u32_u32_ref_7f1e1(
                &raw mut decoded,
                &mut Self::read_leb_swar_u32_FullValidationTag_32_u16(this, pc, name),
            );
        }
        decoded
    }

    #[inline(always)]
    pub unsafe fn read_leb_u32_NoValidationTag_0_32(
        this: *mut Self,
        pc: *const u8,
        name: Decoder_NoName,
    ) -> pair_u32_u32 {
        // Fast path for single-byte integers.
        if (!Decoder_NoValidationTag::validate || pc < (*this).end_) && (*pc & 0x80) == 0 {
            let result = *pc as u32;
            return pair_u32_u32::new_u32_ref_i32_0(result, 1);
        }
        // Multi-byte unsigned 32-bit LEBs (indices, counts, prefixed opcodes) and
        // 33-bit signed LEBs (WasmGC heap/block type indices) are almost always 2
        // bytes; unsigned 64-bit LEBs (memory offsets) are almost always <= 4
        // bytes. Try a narrow SWAR load first for those, while sending general
        // signed constants (i32.const, i64.const) straight to the 8-byte SWAR load.
        let mut decoded = pair_u32_u32::new_04b7();
        pair_u32_u32::__Cr_op_assign_pair_u32_u32_ref_7f1e1(
            &raw mut decoded,
            &mut Self::read_leb_swar_u32_NoValidationTag_32_u16(this, pc, name),
        );
        decoded
    }

    #[inline(always)]
    pub unsafe fn read_leb_usize_FullValidationTag_0_64(
        this: *mut Self,
        pc: *const u8,
        name: *const i8,
    ) -> pair_usize_u32 {
        // Fast path for single-byte integers.
        if (!Decoder_FullValidationTag::validate || pc < (*this).end_) && (*pc & 0x80) == 0 {
            let result = *pc as usize;
            return pair_usize_u32::new_usize_ref_i32_0(result, 1);
        }
        // Multi-byte unsigned 32-bit LEBs (indices, counts, prefixed opcodes) and
        // 33-bit signed LEBs (WasmGC heap/block type indices) are almost always 2
        // bytes; unsigned 64-bit LEBs (memory offsets) are almost always <= 4
        // bytes. Try a narrow SWAR load first for those, while sending general
        // signed constants (i32.const, i64.const) straight to the 8-byte SWAR load.
        let mut decoded = pair_usize_u32::new_8de2();
        pair_usize_u32::op_assign(
            &raw mut decoded,
            &mut Self::read_leb_swar_usize_FullValidationTag_64_u32(this, pc, name),
        );
        decoded
    }

    #[inline(always)]
    pub unsafe fn read_leb_usize_NoValidationTag_0_64(
        this: *mut Self,
        pc: *const u8,
        name: Decoder_NoName,
    ) -> pair_usize_u32 {
        // Fast path for single-byte integers.
        if (!Decoder_NoValidationTag::validate || pc < (*this).end_) && (*pc & 0x80) == 0 {
            let result = *pc as usize;
            return pair_usize_u32::new_usize_ref_i32_0(result, 1);
        }
        // Multi-byte unsigned 32-bit LEBs (indices, counts, prefixed opcodes) and
        // 33-bit signed LEBs (WasmGC heap/block type indices) are almost always 2
        // bytes; unsigned 64-bit LEBs (memory offsets) are almost always <= 4
        // bytes. Try a narrow SWAR load first for those, while sending general
        // signed constants (i32.const, i64.const) straight to the 8-byte SWAR load.
        let mut decoded = pair_usize_u32::new_8de2();
        pair_usize_u32::op_assign(
            &raw mut decoded,
            &mut Self::read_leb_swar_usize_NoValidationTag_64_u32(this, pc, name),
        );
        decoded
    }

    #[inline(always)]
    pub unsafe fn is_valid_leb_last_byte_32_0(byte: u8) -> bool {
        // The final (kMaxLength-th) byte of an N-bit LEB128 encodes only the
        // remaining {kUsedBits} bits; e.g. for a 32-bit LEB128 (kMaxLength == 5):
        //   kUsedBits = 4  (== 32 - (5 - 1) * 7)
        // - For unsigned values, bit 7 (continuation bit) and bits [kUsedBits .. 6]
        //   must all be 0, i.e. {byte < (1U << kUsedBits)}.
        // - For signed values, bit 7 must be 0 and the unused bits [kUsedBits .. 6]
        //   must sign-extend the highest used payload bit (bit kUsedBits - 1).
        //   In {u ^ (u << 1)}:
        //   * bit 8 equals bit 7 of {byte} (since bit 8 of {u} is 0), so masking
        //     with 0x100U checks that the continuation bit is 0;
        //   * each bit i in [kUsedBits .. 6] is 0 iff bit i of {byte} equals bit
        //     (i - 1), so masking with (0x7fU & (0xffU << kUsedBits)) checks that
        //     all unused payload bits equal bit (kUsedBits - 1).
        let kUsedBits: i32 = 4;
        (byte as u32) < 1u32.wrapping_shl(kUsedBits as u32)
    }

    #[inline(always)]
    pub unsafe fn is_valid_leb_last_byte_32_1(byte: u8) -> bool {
        // The final (kMaxLength-th) byte of an N-bit LEB128 encodes only the
        // remaining {kUsedBits} bits; e.g. for a 32-bit LEB128 (kMaxLength == 5):
        //   kUsedBits = 4  (== 32 - (5 - 1) * 7)
        // - For unsigned values, bit 7 (continuation bit) and bits [kUsedBits .. 6]
        //   must all be 0, i.e. {byte < (1U << kUsedBits)}.
        // - For signed values, bit 7 must be 0 and the unused bits [kUsedBits .. 6]
        //   must sign-extend the highest used payload bit (bit kUsedBits - 1).
        //   In {u ^ (u << 1)}:
        //   * bit 8 equals bit 7 of {byte} (since bit 8 of {u} is 0), so masking
        //     with 0x100U checks that the continuation bit is 0;
        //   * each bit i in [kUsedBits .. 6] is 0 iff bit i of {byte} equals bit
        //     (i - 1), so masking with (0x7fU & (0xffU << kUsedBits)) checks that
        //     all unused payload bits equal bit (kUsedBits - 1).
        let kInvalidMask: u32 = 368;
        let u = byte as u32;
        ((u ^ (u << 1)) & kInvalidMask) == 0
    }

    #[inline(always)]
    pub unsafe fn is_valid_leb_last_byte_33_1(byte: u8) -> bool {
        // The final (kMaxLength-th) byte of an N-bit LEB128 encodes only the
        // remaining {kUsedBits} bits; e.g. for a 32-bit LEB128 (kMaxLength == 5):
        //   kUsedBits = 4  (== 32 - (5 - 1) * 7)
        // - For unsigned values, bit 7 (continuation bit) and bits [kUsedBits .. 6]
        //   must all be 0, i.e. {byte < (1U << kUsedBits)}.
        // - For signed values, bit 7 must be 0 and the unused bits [kUsedBits .. 6]
        //   must sign-extend the highest used payload bit (bit kUsedBits - 1).
        //   In {u ^ (u << 1)}:
        //   * bit 8 equals bit 7 of {byte} (since bit 8 of {u} is 0), so masking
        //     with 0x100U checks that the continuation bit is 0;
        //   * each bit i in [kUsedBits .. 6] is 0 iff bit i of {byte} equals bit
        //     (i - 1), so masking with (0x7fU & (0xffU << kUsedBits)) checks that
        //     all unused payload bits equal bit (kUsedBits - 1).
        let kInvalidMask: u32 = 352;
        let u = byte as u32;
        ((u ^ (u << 1)) & kInvalidMask) == 0
    }

    #[inline(always)]
    pub unsafe fn is_valid_leb_last_byte_64_0(byte: u8) -> bool {
        // The final (kMaxLength-th) byte of an N-bit LEB128 encodes only the
        // remaining {kUsedBits} bits; e.g. for a 32-bit LEB128 (kMaxLength == 5):
        //   kUsedBits = 4  (== 32 - (5 - 1) * 7)
        // - For unsigned values, bit 7 (continuation bit) and bits [kUsedBits .. 6]
        //   must all be 0, i.e. {byte < (1U << kUsedBits)}.
        // - For signed values, bit 7 must be 0 and the unused bits [kUsedBits .. 6]
        //   must sign-extend the highest used payload bit (bit kUsedBits - 1).
        //   In {u ^ (u << 1)}:
        //   * bit 8 equals bit 7 of {byte} (since bit 8 of {u} is 0), so masking
        //     with 0x100U checks that the continuation bit is 0;
        //   * each bit i in [kUsedBits .. 6] is 0 iff bit i of {byte} equals bit
        //     (i - 1), so masking with (0x7fU & (0xffU << kUsedBits)) checks that
        //     all unused payload bits equal bit (kUsedBits - 1).
        let kUsedBits: i32 = 1;
        (byte as u32) < 1u32.wrapping_shl(kUsedBits as u32)
    }

    #[inline(always)]
    pub unsafe fn is_valid_leb_last_byte_64_1(byte: u8) -> bool {
        // The final (kMaxLength-th) byte of an N-bit LEB128 encodes only the
        // remaining {kUsedBits} bits; e.g. for a 32-bit LEB128 (kMaxLength == 5):
        //   kUsedBits = 4  (== 32 - (5 - 1) * 7)
        // - For unsigned values, bit 7 (continuation bit) and bits [kUsedBits .. 6]
        //   must all be 0, i.e. {byte < (1U << kUsedBits)}.
        // - For signed values, bit 7 must be 0 and the unused bits [kUsedBits .. 6]
        //   must sign-extend the highest used payload bit (bit kUsedBits - 1).
        //   In {u ^ (u << 1)}:
        //   * bit 8 equals bit 7 of {byte} (since bit 8 of {u} is 0), so masking
        //     with 0x100U checks that the continuation bit is 0;
        //   * each bit i in [kUsedBits .. 6] is 0 iff bit i of {byte} equals bit
        //     (i - 1), so masking with (0x7fU & (0xffU << kUsedBits)) checks that
        //     all unused payload bits equal bit (kUsedBits - 1).
        let kInvalidMask: u32 = 382;
        let u = byte as u32;
        ((u ^ (u << 1)) & kInvalidMask) == 0
    }

    #[inline(always)]
    pub unsafe fn can_decode_leb_swar_32_0_0_usize(word: usize, terminators: usize) -> bool {
        // If any of bytes 0..3 terminates, no extra-bits check is needed:
        // substitute 0 (always valid) so both length-overflow (byte 4 bit 7) and
        // extra-bits validation collapse into a single branchless check.
        let last_byte = if terminators as u32 != 0 { 0i32 } else { (word >> 32) as u8 as i32 } as u8;
        let valid = Self::is_valid_leb_last_byte_32_0(last_byte);
        true
    }

    #[inline(always)]
    pub unsafe fn can_decode_leb_swar_32_0_0_u16(word: u16, terminators: u16) -> bool {
        // Narrow SWAR load (2B for 32/33-bit LEB, or 4B/8B for 64-bit LEB): any
        // terminator in {word} fits in the target type without overflowing.
        terminators != 0
    }

    #[inline(always)]
    pub unsafe fn can_decode_leb_swar_32_0_1_usize(word: usize, terminators: usize) -> bool {
        // If any of bytes 0..3 terminates, no extra-bits check is needed:
        // substitute 0 (always valid) so both length-overflow (byte 4 bit 7) and
        // extra-bits validation collapse into a single branchless check.
        let last_byte = if terminators as u32 != 0 { 0i32 } else { (word >> 32) as u8 as i32 } as u8;
        let valid = Self::is_valid_leb_last_byte_32_0(last_byte);
        valid
    }

    #[inline(always)]
    pub unsafe fn can_decode_leb_swar_32_0_1_u16(word: u16, terminators: u16) -> bool {
        // Narrow SWAR load (2B for 32/33-bit LEB, or 4B/8B for 64-bit LEB): any
        // terminator in {word} fits in the target type without overflowing.
        terminators != 0
    }

    #[inline(always)]
    pub unsafe fn can_decode_leb_swar_32_1_0_usize(word: usize, terminators: usize) -> bool {
        // If any of bytes 0..3 terminates, no extra-bits check is needed:
        // substitute 0 (always valid) so both length-overflow (byte 4 bit 7) and
        // extra-bits validation collapse into a single branchless check.
        let last_byte = if terminators as u32 != 0 { 0i32 } else { (word >> 32) as u8 as i32 } as u8;
        let valid = Self::is_valid_leb_last_byte_32_1(last_byte);
        true
    }

    #[inline(always)]
    pub unsafe fn can_decode_leb_swar_32_1_1_usize(word: usize, terminators: usize) -> bool {
        // If any of bytes 0..3 terminates, no extra-bits check is needed:
        // substitute 0 (always valid) so both length-overflow (byte 4 bit 7) and
        // extra-bits validation collapse into a single branchless check.
        let last_byte = if terminators as u32 != 0 { 0i32 } else { (word >> 32) as u8 as i32 } as u8;
        let valid = Self::is_valid_leb_last_byte_32_1(last_byte);
        valid
    }

    #[inline(always)]
    pub unsafe fn can_decode_leb_swar_33_1_0_usize(word: usize, terminators: usize) -> bool {
        // If any of bytes 0..3 terminates, no extra-bits check is needed:
        // substitute 0 (always valid) so both length-overflow (byte 4 bit 7) and
        // extra-bits validation collapse into a single branchless check.
        let last_byte = if terminators as u32 != 0 { 0i32 } else { (word >> 32) as u8 as i32 } as u8;
        let valid = Self::is_valid_leb_last_byte_33_1(last_byte);
        true
    }

    #[inline(always)]
    pub unsafe fn can_decode_leb_swar_33_1_0_u16(word: u16, terminators: u16) -> bool {
        // Narrow SWAR load (2B for 32/33-bit LEB, or 4B/8B for 64-bit LEB): any
        // terminator in {word} fits in the target type without overflowing.
        terminators != 0
    }

    #[inline(always)]
    pub unsafe fn can_decode_leb_swar_33_1_1_usize(word: usize, terminators: usize) -> bool {
        // If any of bytes 0..3 terminates, no extra-bits check is needed:
        // substitute 0 (always valid) so both length-overflow (byte 4 bit 7) and
        // extra-bits validation collapse into a single branchless check.
        let last_byte = if terminators as u32 != 0 { 0i32 } else { (word >> 32) as u8 as i32 } as u8;
        let valid = Self::is_valid_leb_last_byte_33_1(last_byte);
        valid
    }

    #[inline(always)]
    pub unsafe fn can_decode_leb_swar_33_1_1_u16(word: u16, terminators: u16) -> bool {
        // Narrow SWAR load (2B for 32/33-bit LEB, or 4B/8B for 64-bit LEB): any
        // terminator in {word} fits in the target type without overflowing.
        terminators != 0
    }

    #[inline(always)]
    pub unsafe fn can_decode_leb_swar_64_0_0_u32(word: u32, terminators: u32) -> bool {
        // Narrow SWAR load (2B for 32/33-bit LEB, or 4B/8B for 64-bit LEB): any
        // terminator in {word} fits in the target type without overflowing.
        terminators != 0
    }

    #[inline(always)]
    pub unsafe fn can_decode_leb_swar_64_0_0_usize(word: usize, terminators: usize) -> bool {
        // Narrow SWAR load (2B for 32/33-bit LEB, or 4B/8B for 64-bit LEB): any
        // terminator in {word} fits in the target type without overflowing.
        terminators != 0
    }

    #[inline(always)]
    pub unsafe fn can_decode_leb_swar_64_0_1_u32(word: u32, terminators: u32) -> bool {
        // Narrow SWAR load (2B for 32/33-bit LEB, or 4B/8B for 64-bit LEB): any
        // terminator in {word} fits in the target type without overflowing.
        terminators != 0
    }

    #[inline(always)]
    pub unsafe fn can_decode_leb_swar_64_0_1_usize(word: usize, terminators: usize) -> bool {
        // Narrow SWAR load (2B for 32/33-bit LEB, or 4B/8B for 64-bit LEB): any
        // terminator in {word} fits in the target type without overflowing.
        terminators != 0
    }

    #[inline(always)]
    pub unsafe fn can_decode_leb_swar_64_1_0_usize(word: usize, terminators: usize) -> bool {
        // Narrow SWAR load (2B for 32/33-bit LEB, or 4B/8B for 64-bit LEB): any
        // terminator in {word} fits in the target type without overflowing.
        terminators != 0
    }

    #[inline(always)]
    pub unsafe fn can_decode_leb_swar_64_1_1_usize(word: usize, terminators: usize) -> bool {
        // Narrow SWAR load (2B for 32/33-bit LEB, or 4B/8B for 64-bit LEB): any
        // terminator in {word} fits in the target type without overflowing.
        terminators != 0
    }

    // Packs the low 7 payload bits of each byte in {word} into a contiguous
    // integer via pairwise SWAR stages:
    //   bytes:    [.ddddddd .ccccccc .bbbbbbb .aaaaaaa]
    //   pairs:    [..dddddd dccccccc ..bbbbbb baaaaaaa]  (14-bit halves)
    //   gathered: [....dddd dddccccc ccbbbbbb baaaaaaa]  (28 contiguous bits)
    #[inline(always)]
    pub unsafe fn gather_leb_bytes_32_usize(word: usize) -> usize {
        let low = word as u32;
        let pairs: u32 = (low & 0x007f007f) | ((low >> 1) & 0x3f803f80);
        let gathered = ((pairs & 0x00003fff) | ((pairs >> 2) & 0x0fffc000)) as usize;
        // Place byte 4's payload (bits 32..38 of {word}) at bits 28..34 via
        // {word >> 4}. For 32-bit types (u32v/i32v), mask only the 4 used bits
        // (28..31) so the mask fits in a 32-bit immediate on x64.
        let kByte4Mask: usize = 0x0f << 28;
        gathered | ((word >> 4) & kByte4Mask)
    }

    #[inline(always)]
    pub unsafe fn gather_leb_bytes_32_u16(word: u16) -> usize {
        let low = word as u32;
        let pairs: u32 = (low & 0x007f007f) | ((low >> 1) & 0x3f803f80);
        pairs as usize
    }

    #[inline(always)]
    pub unsafe fn gather_leb_bytes_33_usize(word: usize) -> usize {
        let low = word as u32;
        let pairs: u32 = (low & 0x007f007f) | ((low >> 1) & 0x3f803f80);
        let gathered = ((pairs & 0x00003fff) | ((pairs >> 2) & 0x0fffc000)) as usize;
        // Place byte 4's payload (bits 32..38 of {word}) at bits 28..34 via
        // {word >> 4}. For 32-bit types (u32v/i32v), mask only the 4 used bits
        // (28..31) so the mask fits in a 32-bit immediate on x64.
        let kByte4Mask: usize = 0x7f << 28;
        gathered | ((word >> 4) & kByte4Mask)
    }

    #[inline(always)]
    pub unsafe fn gather_leb_bytes_33_u16(word: u16) -> usize {
        let low = word as u32;
        let pairs: u32 = (low & 0x007f007f) | ((low >> 1) & 0x3f803f80);
        pairs as usize
    }

    #[inline(always)]
    pub unsafe fn gather_leb_bytes_64_u32(word: u32) -> usize {
        let low = word;
        let pairs: u32 = (low & 0x007f007f) | ((low >> 1) & 0x3f803f80);
        let gathered = ((pairs & 0x00003fff) | ((pairs >> 2) & 0x0fffc000)) as usize;
        gathered
    }

    #[inline(always)]
    pub unsafe fn gather_leb_bytes_64_usize(word: usize) -> usize {
        let low = word as u32;
        let pairs: u32 = (low & 0x007f007f) | ((low >> 1) & 0x3f803f80);
        let gathered = ((pairs & 0x00003fff) | ((pairs >> 2) & 0x0fffc000)) as usize;
        gathered | (Self::gather_leb_bytes_64_u32((word >> 32) as u32) << 28)
    }

    // Multi-byte LEB decoding is split into V8_PRESERVE_MOST functions chained
    // via V8_MUSTTAIL:
    // 1. {read_leb_swar}: branchless SWAR decode over a {SwarWord} load
    //    (starting with {uint16_t} for 2B u32v/i33v or {uint32_t} for <= 4B u64v
    //    to avoid callee-saved register spills on the common short cases, then
    //    chaining to {uint64_t} for up to 8 bytes).
    // 2. {read_leb_byte_by_byte}: cold byte-by-byte loop for < 8-byte buffer
    //    tails near {end_}, 9..10-byte 64-bit LEBs, --trace-wasm-decoder, and
    //    error reporting. Isolating {errorf}/{error} here prevents their
    //    argument-register setup from forcing callee-saved register spills in
    //    {read_leb_swar}.
    #[inline(never)]
    pub unsafe fn read_leb_swar_i32_FullValidationTag_32_usize(
        this: *mut Self,
        pc: *const u8,
        name: *const i8,
    ) -> pair_i32_u32 {
        let kSwarWidth = size_of::<usize>() as i32;
        // In NoValidationTag mode, reaching {read_leb_swar} implies
        // (pc[0] & 0x80) != 0, so at least 2 bytes are guaranteed in bounds; wider
        // loads (4 or 8 bytes) must still check {end_ - pc >= kSwarWidth} so a
        // shorter LEB near {end_} never reads past the buffer.
        let kMustCheckBounds: bool = true;
        if !kMustCheckBounds || rt::ptr_diff((*this).end_, pc) >= kSwarWidth as isize {
            let word = ReadLittleEndianValue_usize(pc as usize);
            // Byte 0 is guaranteed to have its continuation bit set, so only check
            // bytes 1..kSwarWidth-1 for a terminating byte (MSB == 0). For
            // SwarWord == uint16_t, only bit 15 can be set in {terminators}, so
            // Clang folds {length} to the constant 2 without emitting {tzcnt}.
            let terminators: usize = !word & 0x8080808080808000;
            if Self::can_decode_leb_swar_32_1_1_usize(word, terminators) {
                let length: u32 = (CountTrailingZerosNonZero_usize_64(terminators) >> 3).wrapping_add(1);
                let gathered = Self::gather_leb_bytes_32_usize(word);
                // For signed LEBs, {word} was gathered unmasked in parallel with
                // {ctz}; a single 64-bit shift pair both discards trailing bytes
                // above {7 * length} bits and sign-extends bit (7 * length - 1).
                let shift: u32 = 64u32.wrapping_sub(7u32.wrapping_mul(length));
                return pair_i32_u32::new_i32_u32_ref_0(
                    (gathered.wrapping_shl(shift) as isize).wrapping_shr(shift) as i32,
                    length,
                );
            }
        }
        Self::read_leb_byte_by_byte_i32_FullValidationTag_0_32(this, pc, name)
    }

    #[inline(never)]
    pub unsafe fn read_leb_swar_i32_NoValidationTag_32_usize(
        this: *mut Self,
        pc: *const u8,
        name: Decoder_NoName,
    ) -> pair_i32_u32 {
        let kSwarWidth = size_of::<usize>() as i32;
        // In NoValidationTag mode, reaching {read_leb_swar} implies
        // (pc[0] & 0x80) != 0, so at least 2 bytes are guaranteed in bounds; wider
        // loads (4 or 8 bytes) must still check {end_ - pc >= kSwarWidth} so a
        // shorter LEB near {end_} never reads past the buffer.
        let kMustCheckBounds: bool = true;
        if !kMustCheckBounds || rt::ptr_diff((*this).end_, pc) >= kSwarWidth as isize {
            let word = ReadLittleEndianValue_usize(pc as usize);
            // Byte 0 is guaranteed to have its continuation bit set, so only check
            // bytes 1..kSwarWidth-1 for a terminating byte (MSB == 0). For
            // SwarWord == uint16_t, only bit 15 can be set in {terminators}, so
            // Clang folds {length} to the constant 2 without emitting {tzcnt}.
            let terminators: usize = !word & 0x8080808080808000;
            if Self::can_decode_leb_swar_32_1_0_usize(word, terminators) {
                let length: u32 = (CountTrailingZerosNonZero_usize_64(terminators) >> 3).wrapping_add(1);
                let gathered = Self::gather_leb_bytes_32_usize(word);
                // For signed LEBs, {word} was gathered unmasked in parallel with
                // {ctz}; a single 64-bit shift pair both discards trailing bytes
                // above {7 * length} bits and sign-extends bit (7 * length - 1).
                let shift: u32 = 64u32.wrapping_sub(7u32.wrapping_mul(length));
                return pair_i32_u32::new_i32_u32_ref_0(
                    (gathered.wrapping_shl(shift) as isize).wrapping_shr(shift) as i32,
                    length,
                );
            }
        }
        Self::read_leb_byte_by_byte_i32_NoValidationTag_0_32(this, pc, name)
    }

    #[inline(never)]
    pub unsafe fn read_leb_swar_isize_FullValidationTag_33_usize(
        this: *mut Self,
        pc: *const u8,
        name: *const i8,
    ) -> pair_isize_u32 {
        let kSwarWidth = size_of::<usize>() as i32;
        // In NoValidationTag mode, reaching {read_leb_swar} implies
        // (pc[0] & 0x80) != 0, so at least 2 bytes are guaranteed in bounds; wider
        // loads (4 or 8 bytes) must still check {end_ - pc >= kSwarWidth} so a
        // shorter LEB near {end_} never reads past the buffer.
        let kMustCheckBounds: bool = true;
        if !kMustCheckBounds || rt::ptr_diff((*this).end_, pc) >= kSwarWidth as isize {
            let word = ReadLittleEndianValue_usize(pc as usize);
            // Byte 0 is guaranteed to have its continuation bit set, so only check
            // bytes 1..kSwarWidth-1 for a terminating byte (MSB == 0). For
            // SwarWord == uint16_t, only bit 15 can be set in {terminators}, so
            // Clang folds {length} to the constant 2 without emitting {tzcnt}.
            let terminators: usize = !word & 0x8080808080808000;
            if Self::can_decode_leb_swar_33_1_1_usize(word, terminators) {
                let length: u32 = (CountTrailingZerosNonZero_usize_64(terminators) >> 3).wrapping_add(1);
                let gathered = Self::gather_leb_bytes_33_usize(word);
                // For signed LEBs, {word} was gathered unmasked in parallel with
                // {ctz}; a single 64-bit shift pair both discards trailing bytes
                // above {7 * length} bits and sign-extends bit (7 * length - 1).
                let shift: u32 = 64u32.wrapping_sub(7u32.wrapping_mul(length));
                return pair_isize_u32::new_isize_u32_ref_0(
                    (gathered.wrapping_shl(shift) as isize).wrapping_shr(shift),
                    length,
                );
            }
        }
        Self::read_leb_byte_by_byte_isize_FullValidationTag_0_33(this, pc, name)
    }

    #[inline(never)]
    pub unsafe fn read_leb_swar_isize_FullValidationTag_33_u16(
        this: *mut Self,
        pc: *const u8,
        name: *const i8,
    ) -> pair_isize_u32 {
        let kSwarWidth = size_of::<u16>() as i32;
        // In NoValidationTag mode, reaching {read_leb_swar} implies
        // (pc[0] & 0x80) != 0, so at least 2 bytes are guaranteed in bounds; wider
        // loads (4 or 8 bytes) must still check {end_ - pc >= kSwarWidth} so a
        // shorter LEB near {end_} never reads past the buffer.
        let kMustCheckBounds: bool = true;
        if !kMustCheckBounds || rt::ptr_diff((*this).end_, pc) >= kSwarWidth as isize {
            let word = ReadLittleEndianValue_u16(pc as usize);
            // Byte 0 is guaranteed to have its continuation bit set, so only check
            // bytes 1..kSwarWidth-1 for a terminating byte (MSB == 0). For
            // SwarWord == uint16_t, only bit 15 can be set in {terminators}, so
            // Clang folds {length} to the constant 2 without emitting {tzcnt}.
            let terminators: u16 = !word & 32768;
            if Self::can_decode_leb_swar_33_1_1_u16(word, terminators) {
                let length: u32 = (CountTrailingZerosNonZero_u16_16(terminators) >> 3).wrapping_add(1);
                let gathered = Self::gather_leb_bytes_33_u16(word);
                // For signed LEBs, {word} was gathered unmasked in parallel with
                // {ctz}; a single 64-bit shift pair both discards trailing bytes
                // above {7 * length} bits and sign-extends bit (7 * length - 1).
                let shift: u32 = 64u32.wrapping_sub(7u32.wrapping_mul(length));
                return pair_isize_u32::new_isize_u32_ref_0(
                    (gathered.wrapping_shl(shift) as isize).wrapping_shr(shift),
                    length,
                );
            }
        }
        Self::read_leb_swar_isize_FullValidationTag_33_usize(this, pc, name)
    }

    #[inline(never)]
    pub unsafe fn read_leb_swar_isize_FullValidationTag_64_usize(
        this: *mut Self,
        pc: *const u8,
        name: *const i8,
    ) -> pair_isize_u32 {
        let kSwarWidth = size_of::<usize>() as i32;
        // In NoValidationTag mode, reaching {read_leb_swar} implies
        // (pc[0] & 0x80) != 0, so at least 2 bytes are guaranteed in bounds; wider
        // loads (4 or 8 bytes) must still check {end_ - pc >= kSwarWidth} so a
        // shorter LEB near {end_} never reads past the buffer.
        let kMustCheckBounds: bool = true;
        if !kMustCheckBounds || rt::ptr_diff((*this).end_, pc) >= kSwarWidth as isize {
            let word = ReadLittleEndianValue_usize(pc as usize);
            // Byte 0 is guaranteed to have its continuation bit set, so only check
            // bytes 1..kSwarWidth-1 for a terminating byte (MSB == 0). For
            // SwarWord == uint16_t, only bit 15 can be set in {terminators}, so
            // Clang folds {length} to the constant 2 without emitting {tzcnt}.
            let terminators: usize = !word & 0x8080808080808000;
            if Self::can_decode_leb_swar_64_1_1_usize(word, terminators) {
                let length: u32 = (CountTrailingZerosNonZero_usize_64(terminators) >> 3).wrapping_add(1);
                let gathered = Self::gather_leb_bytes_64_usize(word);
                // For signed LEBs, {word} was gathered unmasked in parallel with
                // {ctz}; a single 64-bit shift pair both discards trailing bytes
                // above {7 * length} bits and sign-extends bit (7 * length - 1).
                let shift: u32 = 64u32.wrapping_sub(7u32.wrapping_mul(length));
                return pair_isize_u32::new_isize_u32_ref_0(
                    (gathered.wrapping_shl(shift) as isize).wrapping_shr(shift),
                    length,
                );
            }
        }
        Self::read_leb_byte_by_byte_isize_FullValidationTag_0_64(this, pc, name)
    }

    #[inline(never)]
    pub unsafe fn read_leb_swar_isize_NoValidationTag_33_usize(
        this: *mut Self,
        pc: *const u8,
        name: Decoder_NoName,
    ) -> pair_isize_u32 {
        let kSwarWidth = size_of::<usize>() as i32;
        // In NoValidationTag mode, reaching {read_leb_swar} implies
        // (pc[0] & 0x80) != 0, so at least 2 bytes are guaranteed in bounds; wider
        // loads (4 or 8 bytes) must still check {end_ - pc >= kSwarWidth} so a
        // shorter LEB near {end_} never reads past the buffer.
        let kMustCheckBounds: bool = true;
        if !kMustCheckBounds || rt::ptr_diff((*this).end_, pc) >= kSwarWidth as isize {
            let word = ReadLittleEndianValue_usize(pc as usize);
            // Byte 0 is guaranteed to have its continuation bit set, so only check
            // bytes 1..kSwarWidth-1 for a terminating byte (MSB == 0). For
            // SwarWord == uint16_t, only bit 15 can be set in {terminators}, so
            // Clang folds {length} to the constant 2 without emitting {tzcnt}.
            let terminators: usize = !word & 0x8080808080808000;
            if Self::can_decode_leb_swar_33_1_0_usize(word, terminators) {
                let length: u32 = (CountTrailingZerosNonZero_usize_64(terminators) >> 3).wrapping_add(1);
                let gathered = Self::gather_leb_bytes_33_usize(word);
                // For signed LEBs, {word} was gathered unmasked in parallel with
                // {ctz}; a single 64-bit shift pair both discards trailing bytes
                // above {7 * length} bits and sign-extends bit (7 * length - 1).
                let shift: u32 = 64u32.wrapping_sub(7u32.wrapping_mul(length));
                return pair_isize_u32::new_isize_u32_ref_0(
                    (gathered.wrapping_shl(shift) as isize).wrapping_shr(shift),
                    length,
                );
            }
        }
        Self::read_leb_byte_by_byte_isize_NoValidationTag_0_33(this, pc, name)
    }

    #[inline(never)]
    pub unsafe fn read_leb_swar_isize_NoValidationTag_33_u16(
        this: *mut Self,
        pc: *const u8,
        name: Decoder_NoName,
    ) -> pair_isize_u32 {
        let kSwarWidth = size_of::<u16>() as i32;
        // In NoValidationTag mode, reaching {read_leb_swar} implies
        // (pc[0] & 0x80) != 0, so at least 2 bytes are guaranteed in bounds; wider
        // loads (4 or 8 bytes) must still check {end_ - pc >= kSwarWidth} so a
        // shorter LEB near {end_} never reads past the buffer.
        let kMustCheckBounds: bool = false;
        if !kMustCheckBounds || rt::ptr_diff((*this).end_, pc) >= kSwarWidth as isize {
            let word = ReadLittleEndianValue_u16(pc as usize);
            // Byte 0 is guaranteed to have its continuation bit set, so only check
            // bytes 1..kSwarWidth-1 for a terminating byte (MSB == 0). For
            // SwarWord == uint16_t, only bit 15 can be set in {terminators}, so
            // Clang folds {length} to the constant 2 without emitting {tzcnt}.
            let terminators: u16 = !word & 32768;
            if Self::can_decode_leb_swar_33_1_0_u16(word, terminators) {
                let length: u32 = (CountTrailingZerosNonZero_u16_16(terminators) >> 3).wrapping_add(1);
                let gathered = Self::gather_leb_bytes_33_u16(word);
                // For signed LEBs, {word} was gathered unmasked in parallel with
                // {ctz}; a single 64-bit shift pair both discards trailing bytes
                // above {7 * length} bits and sign-extends bit (7 * length - 1).
                let shift: u32 = 64u32.wrapping_sub(7u32.wrapping_mul(length));
                return pair_isize_u32::new_isize_u32_ref_0(
                    (gathered.wrapping_shl(shift) as isize).wrapping_shr(shift),
                    length,
                );
            }
        }
        Self::read_leb_swar_isize_NoValidationTag_33_usize(this, pc, name)
    }

    #[inline(never)]
    pub unsafe fn read_leb_swar_isize_NoValidationTag_64_usize(
        this: *mut Self,
        pc: *const u8,
        name: Decoder_NoName,
    ) -> pair_isize_u32 {
        let kSwarWidth = size_of::<usize>() as i32;
        // In NoValidationTag mode, reaching {read_leb_swar} implies
        // (pc[0] & 0x80) != 0, so at least 2 bytes are guaranteed in bounds; wider
        // loads (4 or 8 bytes) must still check {end_ - pc >= kSwarWidth} so a
        // shorter LEB near {end_} never reads past the buffer.
        let kMustCheckBounds: bool = true;
        if !kMustCheckBounds || rt::ptr_diff((*this).end_, pc) >= kSwarWidth as isize {
            let word = ReadLittleEndianValue_usize(pc as usize);
            // Byte 0 is guaranteed to have its continuation bit set, so only check
            // bytes 1..kSwarWidth-1 for a terminating byte (MSB == 0). For
            // SwarWord == uint16_t, only bit 15 can be set in {terminators}, so
            // Clang folds {length} to the constant 2 without emitting {tzcnt}.
            let terminators: usize = !word & 0x8080808080808000;
            if Self::can_decode_leb_swar_64_1_0_usize(word, terminators) {
                let length: u32 = (CountTrailingZerosNonZero_usize_64(terminators) >> 3).wrapping_add(1);
                let gathered = Self::gather_leb_bytes_64_usize(word);
                // For signed LEBs, {word} was gathered unmasked in parallel with
                // {ctz}; a single 64-bit shift pair both discards trailing bytes
                // above {7 * length} bits and sign-extends bit (7 * length - 1).
                let shift: u32 = 64u32.wrapping_sub(7u32.wrapping_mul(length));
                return pair_isize_u32::new_isize_u32_ref_0(
                    (gathered.wrapping_shl(shift) as isize).wrapping_shr(shift),
                    length,
                );
            }
        }
        Self::read_leb_byte_by_byte_isize_NoValidationTag_0_64(this, pc, name)
    }

    #[inline(never)]
    pub unsafe fn read_leb_swar_u32_FullValidationTag_32_usize(
        this: *mut Self,
        pc: *const u8,
        name: *const i8,
    ) -> pair_u32_u32 {
        let kSwarWidth = size_of::<usize>() as i32;
        // In NoValidationTag mode, reaching {read_leb_swar} implies
        // (pc[0] & 0x80) != 0, so at least 2 bytes are guaranteed in bounds; wider
        // loads (4 or 8 bytes) must still check {end_ - pc >= kSwarWidth} so a
        // shorter LEB near {end_} never reads past the buffer.
        let kMustCheckBounds: bool = true;
        if !kMustCheckBounds || rt::ptr_diff((*this).end_, pc) >= kSwarWidth as isize {
            let mut word = ReadLittleEndianValue_usize(pc as usize);
            // Byte 0 is guaranteed to have its continuation bit set, so only check
            // bytes 1..kSwarWidth-1 for a terminating byte (MSB == 0). For
            // SwarWord == uint16_t, only bit 15 can be set in {terminators}, so
            // Clang folds {length} to the constant 2 without emitting {tzcnt}.
            let terminators: usize = !word & 0x8080808080808000;
            if Self::can_decode_leb_swar_32_0_1_usize(word, terminators) {
                let length: u32 = (CountTrailingZerosNonZero_usize_64(terminators) >> 3).wrapping_add(1);
                // Zero out trailing bytes past the first terminator before gathering.
                word &= terminators ^ terminators.wrapping_sub(1);
                let gathered = Self::gather_leb_bytes_32_usize(word);
                return pair_u32_u32::new_u32_u32_ref_0(gathered as u32, length);
            }
        }
        Self::read_leb_byte_by_byte_u32_FullValidationTag_0_32(this, pc, name)
    }

    #[inline(never)]
    pub unsafe fn read_leb_swar_u32_FullValidationTag_32_u16(
        this: *mut Self,
        pc: *const u8,
        name: *const i8,
    ) -> pair_u32_u32 {
        let kSwarWidth = size_of::<u16>() as i32;
        // In NoValidationTag mode, reaching {read_leb_swar} implies
        // (pc[0] & 0x80) != 0, so at least 2 bytes are guaranteed in bounds; wider
        // loads (4 or 8 bytes) must still check {end_ - pc >= kSwarWidth} so a
        // shorter LEB near {end_} never reads past the buffer.
        let kMustCheckBounds: bool = true;
        if !kMustCheckBounds || rt::ptr_diff((*this).end_, pc) >= kSwarWidth as isize {
            let mut word = ReadLittleEndianValue_u16(pc as usize);
            // Byte 0 is guaranteed to have its continuation bit set, so only check
            // bytes 1..kSwarWidth-1 for a terminating byte (MSB == 0). For
            // SwarWord == uint16_t, only bit 15 can be set in {terminators}, so
            // Clang folds {length} to the constant 2 without emitting {tzcnt}.
            let terminators: u16 = !word & 32768;
            if Self::can_decode_leb_swar_32_0_1_u16(word, terminators) {
                let length: u32 = (CountTrailingZerosNonZero_u16_16(terminators) >> 3).wrapping_add(1);
                // Zero out trailing bytes past the first terminator before gathering.
                word &= terminators ^ terminators.wrapping_sub(1);
                let gathered = Self::gather_leb_bytes_32_u16(word);
                return pair_u32_u32::new_u32_u32_ref_0(gathered as u32, length);
            }
        }
        Self::read_leb_swar_u32_FullValidationTag_32_usize(this, pc, name)
    }

    #[inline(never)]
    pub unsafe fn read_leb_swar_u32_NoValidationTag_32_usize(
        this: *mut Self,
        pc: *const u8,
        name: Decoder_NoName,
    ) -> pair_u32_u32 {
        let kSwarWidth = size_of::<usize>() as i32;
        // In NoValidationTag mode, reaching {read_leb_swar} implies
        // (pc[0] & 0x80) != 0, so at least 2 bytes are guaranteed in bounds; wider
        // loads (4 or 8 bytes) must still check {end_ - pc >= kSwarWidth} so a
        // shorter LEB near {end_} never reads past the buffer.
        let kMustCheckBounds: bool = true;
        if !kMustCheckBounds || rt::ptr_diff((*this).end_, pc) >= kSwarWidth as isize {
            let mut word = ReadLittleEndianValue_usize(pc as usize);
            // Byte 0 is guaranteed to have its continuation bit set, so only check
            // bytes 1..kSwarWidth-1 for a terminating byte (MSB == 0). For
            // SwarWord == uint16_t, only bit 15 can be set in {terminators}, so
            // Clang folds {length} to the constant 2 without emitting {tzcnt}.
            let terminators: usize = !word & 0x8080808080808000;
            if Self::can_decode_leb_swar_32_0_0_usize(word, terminators) {
                let length: u32 = (CountTrailingZerosNonZero_usize_64(terminators) >> 3).wrapping_add(1);
                // Zero out trailing bytes past the first terminator before gathering.
                word &= terminators ^ terminators.wrapping_sub(1);
                let gathered = Self::gather_leb_bytes_32_usize(word);
                return pair_u32_u32::new_u32_u32_ref_0(gathered as u32, length);
            }
        }
        Self::read_leb_byte_by_byte_u32_NoValidationTag_0_32(this, pc, name)
    }

    #[inline(never)]
    pub unsafe fn read_leb_swar_u32_NoValidationTag_32_u16(
        this: *mut Self,
        pc: *const u8,
        name: Decoder_NoName,
    ) -> pair_u32_u32 {
        let kSwarWidth = size_of::<u16>() as i32;
        // In NoValidationTag mode, reaching {read_leb_swar} implies
        // (pc[0] & 0x80) != 0, so at least 2 bytes are guaranteed in bounds; wider
        // loads (4 or 8 bytes) must still check {end_ - pc >= kSwarWidth} so a
        // shorter LEB near {end_} never reads past the buffer.
        let kMustCheckBounds: bool = false;
        if !kMustCheckBounds || rt::ptr_diff((*this).end_, pc) >= kSwarWidth as isize {
            let mut word = ReadLittleEndianValue_u16(pc as usize);
            // Byte 0 is guaranteed to have its continuation bit set, so only check
            // bytes 1..kSwarWidth-1 for a terminating byte (MSB == 0). For
            // SwarWord == uint16_t, only bit 15 can be set in {terminators}, so
            // Clang folds {length} to the constant 2 without emitting {tzcnt}.
            let terminators: u16 = !word & 32768;
            if Self::can_decode_leb_swar_32_0_0_u16(word, terminators) {
                let length: u32 = (CountTrailingZerosNonZero_u16_16(terminators) >> 3).wrapping_add(1);
                // Zero out trailing bytes past the first terminator before gathering.
                word &= terminators ^ terminators.wrapping_sub(1);
                let gathered = Self::gather_leb_bytes_32_u16(word);
                return pair_u32_u32::new_u32_u32_ref_0(gathered as u32, length);
            }
        }
        Self::read_leb_swar_u32_NoValidationTag_32_usize(this, pc, name)
    }

    #[inline(never)]
    pub unsafe fn read_leb_swar_usize_FullValidationTag_64_u32(
        this: *mut Self,
        pc: *const u8,
        name: *const i8,
    ) -> pair_usize_u32 {
        let kSwarWidth = size_of::<u32>() as i32;
        // In NoValidationTag mode, reaching {read_leb_swar} implies
        // (pc[0] & 0x80) != 0, so at least 2 bytes are guaranteed in bounds; wider
        // loads (4 or 8 bytes) must still check {end_ - pc >= kSwarWidth} so a
        // shorter LEB near {end_} never reads past the buffer.
        let kMustCheckBounds: bool = true;
        if !kMustCheckBounds || rt::ptr_diff((*this).end_, pc) >= kSwarWidth as isize {
            let mut word = ReadLittleEndianValue_u32(pc as usize);
            // Byte 0 is guaranteed to have its continuation bit set, so only check
            // bytes 1..kSwarWidth-1 for a terminating byte (MSB == 0). For
            // SwarWord == uint16_t, only bit 15 can be set in {terminators}, so
            // Clang folds {length} to the constant 2 without emitting {tzcnt}.
            let terminators: u32 = !word & 2155905024;
            if Self::can_decode_leb_swar_64_0_1_u32(word, terminators) {
                let length: u32 = (CountTrailingZerosNonZero_u32_32(terminators) >> 3).wrapping_add(1);
                // Zero out trailing bytes past the first terminator before gathering.
                word &= terminators ^ terminators.wrapping_sub(1);
                let gathered = Self::gather_leb_bytes_64_u32(word);
                return pair_usize_u32::new_usize_u32_ref_0(gathered, length);
            }
        }
        Self::read_leb_swar_usize_FullValidationTag_64_usize(this, pc, name)
    }

    #[inline(never)]
    pub unsafe fn read_leb_swar_usize_FullValidationTag_64_usize(
        this: *mut Self,
        pc: *const u8,
        name: *const i8,
    ) -> pair_usize_u32 {
        let kSwarWidth = size_of::<usize>() as i32;
        // In NoValidationTag mode, reaching {read_leb_swar} implies
        // (pc[0] & 0x80) != 0, so at least 2 bytes are guaranteed in bounds; wider
        // loads (4 or 8 bytes) must still check {end_ - pc >= kSwarWidth} so a
        // shorter LEB near {end_} never reads past the buffer.
        let kMustCheckBounds: bool = true;
        if !kMustCheckBounds || rt::ptr_diff((*this).end_, pc) >= kSwarWidth as isize {
            let mut word = ReadLittleEndianValue_usize(pc as usize);
            // Byte 0 is guaranteed to have its continuation bit set, so only check
            // bytes 1..kSwarWidth-1 for a terminating byte (MSB == 0). For
            // SwarWord == uint16_t, only bit 15 can be set in {terminators}, so
            // Clang folds {length} to the constant 2 without emitting {tzcnt}.
            let terminators: usize = !word & 0x8080808080808000;
            if Self::can_decode_leb_swar_64_0_1_usize(word, terminators) {
                let length: u32 = (CountTrailingZerosNonZero_usize_64(terminators) >> 3).wrapping_add(1);
                // Zero out trailing bytes past the first terminator before gathering.
                word &= terminators ^ terminators.wrapping_sub(1);
                let gathered = Self::gather_leb_bytes_64_usize(word);
                return pair_usize_u32::new_usize_u32_ref_0(gathered, length);
            }
        }
        Self::read_leb_byte_by_byte_usize_FullValidationTag_0_64(this, pc, name)
    }

    #[inline(never)]
    pub unsafe fn read_leb_swar_usize_NoValidationTag_64_u32(
        this: *mut Self,
        pc: *const u8,
        name: Decoder_NoName,
    ) -> pair_usize_u32 {
        let kSwarWidth = size_of::<u32>() as i32;
        // In NoValidationTag mode, reaching {read_leb_swar} implies
        // (pc[0] & 0x80) != 0, so at least 2 bytes are guaranteed in bounds; wider
        // loads (4 or 8 bytes) must still check {end_ - pc >= kSwarWidth} so a
        // shorter LEB near {end_} never reads past the buffer.
        let kMustCheckBounds: bool = true;
        if !kMustCheckBounds || rt::ptr_diff((*this).end_, pc) >= kSwarWidth as isize {
            let mut word = ReadLittleEndianValue_u32(pc as usize);
            // Byte 0 is guaranteed to have its continuation bit set, so only check
            // bytes 1..kSwarWidth-1 for a terminating byte (MSB == 0). For
            // SwarWord == uint16_t, only bit 15 can be set in {terminators}, so
            // Clang folds {length} to the constant 2 without emitting {tzcnt}.
            let terminators: u32 = !word & 2155905024;
            if Self::can_decode_leb_swar_64_0_0_u32(word, terminators) {
                let length: u32 = (CountTrailingZerosNonZero_u32_32(terminators) >> 3).wrapping_add(1);
                // Zero out trailing bytes past the first terminator before gathering.
                word &= terminators ^ terminators.wrapping_sub(1);
                let gathered = Self::gather_leb_bytes_64_u32(word);
                return pair_usize_u32::new_usize_u32_ref_0(gathered, length);
            }
        }
        Self::read_leb_swar_usize_NoValidationTag_64_usize(this, pc, name)
    }

    #[inline(never)]
    pub unsafe fn read_leb_swar_usize_NoValidationTag_64_usize(
        this: *mut Self,
        pc: *const u8,
        name: Decoder_NoName,
    ) -> pair_usize_u32 {
        let kSwarWidth = size_of::<usize>() as i32;
        // In NoValidationTag mode, reaching {read_leb_swar} implies
        // (pc[0] & 0x80) != 0, so at least 2 bytes are guaranteed in bounds; wider
        // loads (4 or 8 bytes) must still check {end_ - pc >= kSwarWidth} so a
        // shorter LEB near {end_} never reads past the buffer.
        let kMustCheckBounds: bool = true;
        if !kMustCheckBounds || rt::ptr_diff((*this).end_, pc) >= kSwarWidth as isize {
            let mut word = ReadLittleEndianValue_usize(pc as usize);
            // Byte 0 is guaranteed to have its continuation bit set, so only check
            // bytes 1..kSwarWidth-1 for a terminating byte (MSB == 0). For
            // SwarWord == uint16_t, only bit 15 can be set in {terminators}, so
            // Clang folds {length} to the constant 2 without emitting {tzcnt}.
            let terminators: usize = !word & 0x8080808080808000;
            if Self::can_decode_leb_swar_64_0_0_usize(word, terminators) {
                let length: u32 = (CountTrailingZerosNonZero_usize_64(terminators) >> 3).wrapping_add(1);
                // Zero out trailing bytes past the first terminator before gathering.
                word &= terminators ^ terminators.wrapping_sub(1);
                let gathered = Self::gather_leb_bytes_64_usize(word);
                return pair_usize_u32::new_usize_u32_ref_0(gathered, length);
            }
        }
        Self::read_leb_byte_by_byte_usize_NoValidationTag_0_64(this, pc, name)
    }

    // Cold fallback for LEBs near {end_} (< 8 bytes left in buffer), 9..10-byte
    // 64-bit LEBs, --trace-wasm-decoder, and malformed LEBs (reporting the exact
    // error offset and message).
    #[inline(never)]
    pub unsafe fn read_leb_byte_by_byte_i32_FullValidationTag_0_32(
        this: *mut Self,
        mut pc: *const u8,
        name: *const i8,
    ) -> pair_i32_u32 {
        let kMaxLength: i32 = (32 + 6) / 7;
        let mut result: u32 = 0;
        for byte_index in 0..kMaxLength {
            let shift: i32 = byte_index.wrapping_mul(7);
            let is_last_byte: bool = byte_index == kMaxLength.wrapping_sub(1);
            let at_end: bool = Decoder_FullValidationTag::validate && pc >= (*this).end_;
            let mut b: u8 = 0;
            if !at_end {
                b = *pc;
                result |= ((b & 0x7f) as u32).wrapping_shl(shift as u32);
            }
            if !is_last_byte && (b & 0x80) != 0 {
                pc = pc.add(1);
                continue;
            }
            if at_end || (b & 0x80) != 0 {
                Self::errorf_const_i8_ptr_const_i8_ptr_u8_ptr(
                    this,
                    pc,
                    c"%s while decoding %s".as_ptr(),
                    if at_end { c"reached end".as_ptr() } else { c"length overflow".as_ptr() },
                    name,
                );
                return pair_i32_u32::new_i32_i32_0_i32_ref(0, 0);
            }
            if is_last_byte {
                let valid_extra_bits = Self::is_valid_leb_last_byte_32_1(b);
                if !valid_extra_bits {
                    Self::error_u8_ptr(this, pc, c"extra bits in varint".as_ptr());
                    return pair_i32_u32::new_i32_i32_0_i32_ref(0, 0);
                }
            }
            // Clamps to 0 when the final byte already reaches the MSB of IntType
            // (e.g. 5th byte of int32_t or 10th byte of int64_t).
            let sign_ext_shift: i32 = ((8 * size_of::<i32>()) as i32).wrapping_sub(shift).wrapping_sub(7).max(0);
            let signed_result: i32 =
                (result.wrapping_shl(sign_ext_shift as u32) as i32).wrapping_shr(sign_ext_shift as u32);
            return pair_i32_u32::new_i32_ref_u32_0(signed_result, byte_index.wrapping_add(1) as u32);
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline(never)]
    pub unsafe fn read_leb_byte_by_byte_i32_FullValidationTag_1_32(
        this: *mut Self,
        mut pc: *const u8,
        name: *const i8,
    ) -> pair_i32_u32 {
        let kMaxLength: i32 = (32 + 6) / 7;
        let mut result: u32 = 0;
        for byte_index in 0..kMaxLength {
            let shift: i32 = byte_index.wrapping_mul(7);
            let is_last_byte: bool = byte_index == kMaxLength.wrapping_sub(1);
            let at_end: bool = Decoder_FullValidationTag::validate && pc >= (*this).end_;
            let mut b: u8 = 0;
            if !at_end {
                b = *pc;
                if FlagValues::trace_wasm_decoder.to_bool() {
                    PrintF(c"%02x ".as_ptr(), rt::va!(b as i32));
                }
                result |= ((b & 0x7f) as u32).wrapping_shl(shift as u32);
            }
            if !is_last_byte && (b & 0x80) != 0 {
                pc = pc.add(1);
                continue;
            }
            if at_end || (b & 0x80) != 0 {
                if FlagValues::trace_wasm_decoder.to_bool() {
                    PrintF(if at_end { c"<end> ".as_ptr() } else { c"<length overflow> ".as_ptr() }, rt::va!());
                }
                Self::errorf_const_i8_ptr_const_i8_ptr_u8_ptr(
                    this,
                    pc,
                    c"%s while decoding %s".as_ptr(),
                    if at_end { c"reached end".as_ptr() } else { c"length overflow".as_ptr() },
                    name,
                );
                return pair_i32_u32::new_i32_i32_0_i32_ref(0, 0);
            }
            if is_last_byte {
                let valid_extra_bits = Self::is_valid_leb_last_byte_32_1(b);
                if !valid_extra_bits {
                    Self::error_u8_ptr(this, pc, c"extra bits in varint".as_ptr());
                    return pair_i32_u32::new_i32_i32_0_i32_ref(0, 0);
                }
            }
            // Clamps to 0 when the final byte already reaches the MSB of IntType
            // (e.g. 5th byte of int32_t or 10th byte of int64_t).
            let sign_ext_shift: i32 = ((8 * size_of::<i32>()) as i32).wrapping_sub(shift).wrapping_sub(7).max(0);
            let signed_result: i32 =
                (result.wrapping_shl(sign_ext_shift as u32) as i32).wrapping_shr(sign_ext_shift as u32);
            if FlagValues::trace_wasm_decoder.to_bool() {
                PrintF(c"= %li\n".as_ptr(), rt::va!(signed_result as isize));
            }
            return pair_i32_u32::new_i32_ref_u32_0(signed_result, byte_index.wrapping_add(1) as u32);
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline(never)]
    pub unsafe fn read_leb_byte_by_byte_i32_NoValidationTag_0_32(
        this: *mut Self,
        mut pc: *const u8,
        name: Decoder_NoName,
    ) -> pair_i32_u32 {
        let kMaxLength: i32 = (32 + 6) / 7;
        let mut result: u32 = 0;
        for byte_index in 0..kMaxLength {
            let shift: i32 = byte_index.wrapping_mul(7);
            let is_last_byte: bool = byte_index == kMaxLength.wrapping_sub(1);
            let at_end: bool = Decoder_NoValidationTag::validate && pc >= (*this).end_;
            let mut b: u8 = 0;
            if !at_end {
                b = *pc;
                result |= ((b & 0x7f) as u32).wrapping_shl(shift as u32);
            }
            if !is_last_byte && (b & 0x80) != 0 {
                pc = pc.add(1);
                continue;
            }
            if is_last_byte {}
            // Clamps to 0 when the final byte already reaches the MSB of IntType
            // (e.g. 5th byte of int32_t or 10th byte of int64_t).
            let sign_ext_shift: i32 = ((8 * size_of::<i32>()) as i32).wrapping_sub(shift).wrapping_sub(7).max(0);
            let signed_result: i32 =
                (result.wrapping_shl(sign_ext_shift as u32) as i32).wrapping_shr(sign_ext_shift as u32);
            return pair_i32_u32::new_i32_ref_u32_0(signed_result, byte_index.wrapping_add(1) as u32);
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline(never)]
    pub unsafe fn read_leb_byte_by_byte_isize_FullValidationTag_0_33(
        this: *mut Self,
        mut pc: *const u8,
        name: *const i8,
    ) -> pair_isize_u32 {
        let kMaxLength: i32 = (33 + 6) / 7;
        let mut result: usize = 0;
        for byte_index in 0..kMaxLength {
            let shift: i32 = byte_index.wrapping_mul(7);
            let is_last_byte: bool = byte_index == kMaxLength.wrapping_sub(1);
            let at_end: bool = Decoder_FullValidationTag::validate && pc >= (*this).end_;
            let mut b: u8 = 0;
            if !at_end {
                b = *pc;
                result |= ((b & 0x7f) as usize).wrapping_shl(shift as u32);
            }
            if !is_last_byte && (b & 0x80) != 0 {
                pc = pc.add(1);
                continue;
            }
            if at_end || (b & 0x80) != 0 {
                Self::errorf_const_i8_ptr_const_i8_ptr_u8_ptr(
                    this,
                    pc,
                    c"%s while decoding %s".as_ptr(),
                    if at_end { c"reached end".as_ptr() } else { c"length overflow".as_ptr() },
                    name,
                );
                return pair_isize_u32::new_i32_i32_0(0, 0);
            }
            if is_last_byte {
                let valid_extra_bits = Self::is_valid_leb_last_byte_33_1(b);
                if !valid_extra_bits {
                    Self::error_u8_ptr(this, pc, c"extra bits in varint".as_ptr());
                    return pair_isize_u32::new_i32_i32_0(0, 0);
                }
            }
            // Clamps to 0 when the final byte already reaches the MSB of IntType
            // (e.g. 5th byte of int32_t or 10th byte of int64_t).
            let sign_ext_shift: i32 = ((8 * size_of::<isize>()) as i32).wrapping_sub(shift).wrapping_sub(7).max(0);
            let signed_result: isize =
                (result.wrapping_shl(sign_ext_shift as u32) as isize).wrapping_shr(sign_ext_shift as u32);
            return pair_isize_u32::new_isize_ref_u32_0(signed_result, byte_index.wrapping_add(1) as u32);
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline(never)]
    pub unsafe fn read_leb_byte_by_byte_isize_FullValidationTag_0_64(
        this: *mut Self,
        mut pc: *const u8,
        name: *const i8,
    ) -> pair_isize_u32 {
        let kMaxLength: i32 = (64 + 6) / 7;
        let mut result: usize = 0;
        for byte_index in 0..kMaxLength {
            let shift: i32 = byte_index.wrapping_mul(7);
            let is_last_byte: bool = byte_index == kMaxLength.wrapping_sub(1);
            let at_end: bool = Decoder_FullValidationTag::validate && pc >= (*this).end_;
            let mut b: u8 = 0;
            if !at_end {
                b = *pc;
                result |= ((b & 0x7f) as usize).wrapping_shl(shift as u32);
            }
            if !is_last_byte && (b & 0x80) != 0 {
                pc = pc.add(1);
                continue;
            }
            if at_end || (b & 0x80) != 0 {
                Self::errorf_const_i8_ptr_const_i8_ptr_u8_ptr(
                    this,
                    pc,
                    c"%s while decoding %s".as_ptr(),
                    if at_end { c"reached end".as_ptr() } else { c"length overflow".as_ptr() },
                    name,
                );
                return pair_isize_u32::new_i32_i32_0(0, 0);
            }
            if is_last_byte {
                let valid_extra_bits = Self::is_valid_leb_last_byte_64_1(b);
                if !valid_extra_bits {
                    Self::error_u8_ptr(this, pc, c"extra bits in varint".as_ptr());
                    return pair_isize_u32::new_i32_i32_0(0, 0);
                }
            }
            // Clamps to 0 when the final byte already reaches the MSB of IntType
            // (e.g. 5th byte of int32_t or 10th byte of int64_t).
            let sign_ext_shift: i32 = ((8 * size_of::<isize>()) as i32).wrapping_sub(shift).wrapping_sub(7).max(0);
            let signed_result: isize =
                (result.wrapping_shl(sign_ext_shift as u32) as isize).wrapping_shr(sign_ext_shift as u32);
            return pair_isize_u32::new_isize_ref_u32_0(signed_result, byte_index.wrapping_add(1) as u32);
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline(never)]
    pub unsafe fn read_leb_byte_by_byte_isize_NoValidationTag_0_33(
        this: *mut Self,
        mut pc: *const u8,
        name: Decoder_NoName,
    ) -> pair_isize_u32 {
        let kMaxLength: i32 = (33 + 6) / 7;
        let mut result: usize = 0;
        for byte_index in 0..kMaxLength {
            let shift: i32 = byte_index.wrapping_mul(7);
            let is_last_byte: bool = byte_index == kMaxLength.wrapping_sub(1);
            let at_end: bool = Decoder_NoValidationTag::validate && pc >= (*this).end_;
            let mut b: u8 = 0;
            if !at_end {
                b = *pc;
                result |= ((b & 0x7f) as usize).wrapping_shl(shift as u32);
            }
            if !is_last_byte && (b & 0x80) != 0 {
                pc = pc.add(1);
                continue;
            }
            if is_last_byte {}
            // Clamps to 0 when the final byte already reaches the MSB of IntType
            // (e.g. 5th byte of int32_t or 10th byte of int64_t).
            let sign_ext_shift: i32 = ((8 * size_of::<isize>()) as i32).wrapping_sub(shift).wrapping_sub(7).max(0);
            let signed_result: isize =
                (result.wrapping_shl(sign_ext_shift as u32) as isize).wrapping_shr(sign_ext_shift as u32);
            return pair_isize_u32::new_isize_ref_u32_0(signed_result, byte_index.wrapping_add(1) as u32);
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline(never)]
    pub unsafe fn read_leb_byte_by_byte_isize_NoValidationTag_0_64(
        this: *mut Self,
        mut pc: *const u8,
        name: Decoder_NoName,
    ) -> pair_isize_u32 {
        let kMaxLength: i32 = (64 + 6) / 7;
        let mut result: usize = 0;
        for byte_index in 0..kMaxLength {
            let shift: i32 = byte_index.wrapping_mul(7);
            let is_last_byte: bool = byte_index == kMaxLength.wrapping_sub(1);
            let at_end: bool = Decoder_NoValidationTag::validate && pc >= (*this).end_;
            let mut b: u8 = 0;
            if !at_end {
                b = *pc;
                result |= ((b & 0x7f) as usize).wrapping_shl(shift as u32);
            }
            if !is_last_byte && (b & 0x80) != 0 {
                pc = pc.add(1);
                continue;
            }
            if is_last_byte {}
            // Clamps to 0 when the final byte already reaches the MSB of IntType
            // (e.g. 5th byte of int32_t or 10th byte of int64_t).
            let sign_ext_shift: i32 = ((8 * size_of::<isize>()) as i32).wrapping_sub(shift).wrapping_sub(7).max(0);
            let signed_result: isize =
                (result.wrapping_shl(sign_ext_shift as u32) as isize).wrapping_shr(sign_ext_shift as u32);
            return pair_isize_u32::new_isize_ref_u32_0(signed_result, byte_index.wrapping_add(1) as u32);
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline(never)]
    pub unsafe fn read_leb_byte_by_byte_u32_FullValidationTag_0_32(
        this: *mut Self,
        mut pc: *const u8,
        name: *const i8,
    ) -> pair_u32_u32 {
        let kMaxLength: i32 = (32 + 6) / 7;
        let mut result: u32 = 0;
        for byte_index in 0..kMaxLength {
            let shift: i32 = byte_index.wrapping_mul(7);
            let is_last_byte: bool = byte_index == kMaxLength.wrapping_sub(1);
            let at_end: bool = Decoder_FullValidationTag::validate && pc >= (*this).end_;
            let mut b: u8 = 0;
            if !at_end {
                b = *pc;
                result |= ((b & 0x7f) as u32).wrapping_shl(shift as u32);
            }
            if !is_last_byte && (b & 0x80) != 0 {
                pc = pc.add(1);
                continue;
            }
            if at_end || (b & 0x80) != 0 {
                Self::errorf_const_i8_ptr_const_i8_ptr_u8_ptr(
                    this,
                    pc,
                    c"%s while decoding %s".as_ptr(),
                    if at_end { c"reached end".as_ptr() } else { c"length overflow".as_ptr() },
                    name,
                );
                return pair_u32_u32::new_i32_i32_0(0, 0);
            }
            if is_last_byte {
                let valid_extra_bits = Self::is_valid_leb_last_byte_32_0(b);
                if !valid_extra_bits {
                    Self::error_u8_ptr(this, pc, c"extra bits in varint".as_ptr());
                    return pair_u32_u32::new_i32_i32_0(0, 0);
                }
            }
            return pair_u32_u32::new_u32_u32_0(result, byte_index.wrapping_add(1) as u32);
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline(never)]
    pub unsafe fn read_leb_byte_by_byte_u32_FullValidationTag_1_32(
        this: *mut Self,
        mut pc: *const u8,
        name: *const i8,
    ) -> pair_u32_u32 {
        let kMaxLength: i32 = (32 + 6) / 7;
        let mut result: u32 = 0;
        for byte_index in 0..kMaxLength {
            let shift: i32 = byte_index.wrapping_mul(7);
            let is_last_byte: bool = byte_index == kMaxLength.wrapping_sub(1);
            let at_end: bool = Decoder_FullValidationTag::validate && pc >= (*this).end_;
            let mut b: u8 = 0;
            if !at_end {
                b = *pc;
                if FlagValues::trace_wasm_decoder.to_bool() {
                    PrintF(c"%02x ".as_ptr(), rt::va!(b as i32));
                }
                result |= ((b & 0x7f) as u32).wrapping_shl(shift as u32);
            }
            if !is_last_byte && (b & 0x80) != 0 {
                pc = pc.add(1);
                continue;
            }
            if at_end || (b & 0x80) != 0 {
                if FlagValues::trace_wasm_decoder.to_bool() {
                    PrintF(if at_end { c"<end> ".as_ptr() } else { c"<length overflow> ".as_ptr() }, rt::va!());
                }
                Self::errorf_const_i8_ptr_const_i8_ptr_u8_ptr(
                    this,
                    pc,
                    c"%s while decoding %s".as_ptr(),
                    if at_end { c"reached end".as_ptr() } else { c"length overflow".as_ptr() },
                    name,
                );
                return pair_u32_u32::new_i32_i32_0(0, 0);
            }
            if is_last_byte {
                let valid_extra_bits = Self::is_valid_leb_last_byte_32_0(b);
                if !valid_extra_bits {
                    Self::error_u8_ptr(this, pc, c"extra bits in varint".as_ptr());
                    return pair_u32_u32::new_i32_i32_0(0, 0);
                }
            }
            if FlagValues::trace_wasm_decoder.to_bool() {
                PrintF(c"= %lu\n".as_ptr(), rt::va!(result as usize));
            }
            return pair_u32_u32::new_u32_u32_0(result, byte_index.wrapping_add(1) as u32);
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline(never)]
    pub unsafe fn read_leb_byte_by_byte_u32_NoValidationTag_0_32(
        this: *mut Self,
        mut pc: *const u8,
        name: Decoder_NoName,
    ) -> pair_u32_u32 {
        let kMaxLength: i32 = (32 + 6) / 7;
        let mut result: u32 = 0;
        for byte_index in 0..kMaxLength {
            let shift: i32 = byte_index.wrapping_mul(7);
            let is_last_byte: bool = byte_index == kMaxLength.wrapping_sub(1);
            let at_end: bool = Decoder_NoValidationTag::validate && pc >= (*this).end_;
            let mut b: u8 = 0;
            if !at_end {
                b = *pc;
                result |= ((b & 0x7f) as u32).wrapping_shl(shift as u32);
            }
            if !is_last_byte && (b & 0x80) != 0 {
                pc = pc.add(1);
                continue;
            }
            if is_last_byte {}
            return pair_u32_u32::new_u32_u32_0(result, byte_index.wrapping_add(1) as u32);
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline(never)]
    pub unsafe fn read_leb_byte_by_byte_usize_FullValidationTag_0_64(
        this: *mut Self,
        mut pc: *const u8,
        name: *const i8,
    ) -> pair_usize_u32 {
        let kMaxLength: i32 = (64 + 6) / 7;
        let mut result: usize = 0;
        for byte_index in 0..kMaxLength {
            let shift: i32 = byte_index.wrapping_mul(7);
            let is_last_byte: bool = byte_index == kMaxLength.wrapping_sub(1);
            let at_end: bool = Decoder_FullValidationTag::validate && pc >= (*this).end_;
            let mut b: u8 = 0;
            if !at_end {
                b = *pc;
                result |= ((b & 0x7f) as usize).wrapping_shl(shift as u32);
            }
            if !is_last_byte && (b & 0x80) != 0 {
                pc = pc.add(1);
                continue;
            }
            if at_end || (b & 0x80) != 0 {
                Self::errorf_const_i8_ptr_const_i8_ptr_u8_ptr(
                    this,
                    pc,
                    c"%s while decoding %s".as_ptr(),
                    if at_end { c"reached end".as_ptr() } else { c"length overflow".as_ptr() },
                    name,
                );
                return pair_usize_u32::new_i32_i32_0(0, 0);
            }
            if is_last_byte {
                let valid_extra_bits = Self::is_valid_leb_last_byte_64_0(b);
                if !valid_extra_bits {
                    Self::error_u8_ptr(this, pc, c"extra bits in varint".as_ptr());
                    return pair_usize_u32::new_i32_i32_0(0, 0);
                }
            }
            return pair_usize_u32::new_usize_u32_0(result, byte_index.wrapping_add(1) as u32);
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline(never)]
    pub unsafe fn read_leb_byte_by_byte_usize_NoValidationTag_0_64(
        this: *mut Self,
        mut pc: *const u8,
        name: Decoder_NoName,
    ) -> pair_usize_u32 {
        let kMaxLength: i32 = (64 + 6) / 7;
        let mut result: usize = 0;
        for byte_index in 0..kMaxLength {
            let shift: i32 = byte_index.wrapping_mul(7);
            let is_last_byte: bool = byte_index == kMaxLength.wrapping_sub(1);
            let at_end: bool = Decoder_NoValidationTag::validate && pc >= (*this).end_;
            let mut b: u8 = 0;
            if !at_end {
                b = *pc;
                result |= ((b & 0x7f) as usize).wrapping_shl(shift as u32);
            }
            if !is_last_byte && (b & 0x80) != 0 {
                pc = pc.add(1);
                continue;
            }
            if is_last_byte {}
            return pair_usize_u32::new_usize_u32_0(result, byte_index.wrapping_add(1) as u32);
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }
}
