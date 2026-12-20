// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/codegen/handler-table.cc, src/codegen/handler-table.h

use crate::include::v8_source_location::SourceLocation;
use crate::lib::source_location::{__Cr_source_location___impl_value_141d6, source_location};
use crate::lib::string_view::string_view;
use crate::src::base::atomicops::{Relaxed_Load_i32, Relaxed_Store_i32};
use crate::src::base::bit_field::{BitField_CatchPrediction_0_3, BitField_bool_3_1, BitField_i32_4_28};
use crate::src::base::logging::{FatalNoSecurityImpact, V8_Fatal};
use crate::src::base::memory::Memory_i32;
use crate::src::base::strong_alias::SafeHeapObjectSize;
use crate::src::codegen::assembler::AssemblerBase;
use crate::src::codegen::x64::assembler_x64::Assembler;
use crate::src::copies::lib::__algorithm::lower_bound::lower_bound_Iterator__i32;
use crate::src::objects::bytecode_array::BytecodeArray;
use crate::src::objects::code::Code;
use crate::src::objects::fixed_array_base::TrustedFixedArrayBase;
use crate::src::objects::fixed_primitive_array::PrimitiveArrayBase_TrustedByteArray_4388;
use crate::src::objects::instruction_stream::InstructionStream;
use crate::src::objects::tagged::{Tagged_BytecodeArray, Tagged_Code, Tagged_TrustedByteArray};
use crate::src::wasm::wasm_code_manager::WasmCode;

impl HandlerTable {
    pub unsafe fn ctor(this: *mut Self, code: Tagged_Code) {
        Self::ctor_usize(
            this,
            Code::handler_table_address(code.op_arrow()),
            Code::handler_table_size(code.op_arrow()) as u32,
            Self::kReturnAddressBasedEncoding,
        );
    }

    pub unsafe fn ctor_WasmCode_ptr(this: *mut Self, code: *const WasmCode) {
        Self::ctor_usize(
            this,
            WasmCode::handler_table(code),
            WasmCode::handler_table_size(code) as u32,
            Self::kReturnAddressBasedEncoding,
        );
    }

    pub unsafe fn ctor_Tagged_BytecodeArray(this: *mut Self, bytecode_array: Tagged_BytecodeArray) {
        Self::ctor_Tagged_TrustedByteArray(this, BytecodeArray::handler_table(bytecode_array.op_arrow()));
    }

    pub unsafe fn ctor_Tagged_TrustedByteArray(this: *mut Self, byte_array: Tagged_TrustedByteArray) {
        Self::ctor_usize(
            this,
            PrimitiveArrayBase_TrustedByteArray_4388::begin(
                byte_array.op_arrow() as *mut PrimitiveArrayBase_TrustedByteArray_4388
            ) as usize,
            *SafeHeapObjectSize::base_value_a903e(&mut TrustedFixedArrayBase::ulength(
                &raw const (*byte_array.op_arrow()).base.base,
            )),
            Self::kRangeBasedEncoding,
        );
    }

    pub unsafe fn ctor_usize(
        this: *mut Self,
        handler_table: usize,
        handler_table_size: u32,
        encoding_mode: HandlerTable_EncodingMode,
    ) {
        (*this).number_of_entries_ = (rt::div(handler_table_size, Self::EntrySizeFromMode(encoding_mode) as u32)
            as usize
            / size_of::<i32>()) as u32;
        (*this).raw_encoded_data_ = handler_table;
        // Check padding.
    }

    // static
    pub unsafe fn EntrySizeFromMode(mode: HandlerTable_EncodingMode) -> i32 {
        match mode {
            Self::kReturnAddressBasedEncoding => return Self::kReturnEntrySize,
            Self::kRangeBasedEncoding => return Self::kRangeEntrySize,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    pub unsafe fn GetRangeStart(this: *const Self, index: u32) -> i32 {
        let offset: u32 = index.wrapping_mul(Self::kRangeEntrySize as u32).wrapping_add(Self::kRangeStartIndex as u32);
        *Memory_i32((*this).raw_encoded_data_.wrapping_add((offset as usize).wrapping_mul(size_of::<i32>())))
    }

    pub unsafe fn GetRangeEnd(this: *const Self, index: u32) -> i32 {
        let offset: u32 = index.wrapping_mul(Self::kRangeEntrySize as u32).wrapping_add(Self::kRangeEndIndex as u32);
        *Memory_i32((*this).raw_encoded_data_.wrapping_add((offset as usize).wrapping_mul(size_of::<i32>())))
    }

    pub unsafe fn GetRangeHandlerBitfield(this: *const Self, index: u32) -> i32 {
        let offset: u32 =
            index.wrapping_mul(Self::kRangeEntrySize as u32).wrapping_add(Self::kRangeHandlerIndex as u32);
        Relaxed_Load_i32(Memory_i32(
            (*this).raw_encoded_data_.wrapping_add((offset as usize).wrapping_mul(size_of::<i32>())),
        ))
    }

    pub unsafe fn GetRangeHandler(this: *const Self, index: u32) -> i32 {
        BitField_i32_4_28::decode(Self::GetRangeHandlerBitfield(this, index) as u32)
    }

    pub unsafe fn GetRangeData(this: *const Self, index: u32) -> i32 {
        let offset: u32 = index.wrapping_mul(Self::kRangeEntrySize as u32).wrapping_add(Self::kRangeDataIndex as u32);
        *Memory_i32((*this).raw_encoded_data_.wrapping_add((offset as usize).wrapping_mul(size_of::<i32>())))
    }

    pub unsafe fn GetRangePrediction(this: *const Self, index: u32) -> HandlerTable_CatchPrediction {
        BitField_CatchPrediction_0_3::decode(Self::GetRangeHandlerBitfield(this, index) as u32)
    }

    pub unsafe fn HandlerWasUsed(this: *const Self, index: u32) -> bool {
        BitField_bool_3_1::decode(Self::GetRangeHandlerBitfield(this, index) as u32)
    }

    pub unsafe fn MarkHandlerUsed(this: *mut Self, index: u32) {
        let offset: u32 =
            index.wrapping_mul(Self::kRangeEntrySize as u32).wrapping_add(Self::kRangeHandlerIndex as u32);
        let mem: *mut i32 =
            Memory_i32((*this).raw_encoded_data_.wrapping_add((offset as usize).wrapping_mul(size_of::<i32>())));
        Relaxed_Store_i32(mem, BitField_bool_3_1::update(*mem as u32, true) as i32);
    }

    pub unsafe fn GetReturnOffset(this: *const Self, index: u32) -> i32 {
        let offset: u32 =
            index.wrapping_mul(Self::kReturnEntrySize as u32).wrapping_add(Self::kReturnOffsetIndex as u32);
        *Memory_i32((*this).raw_encoded_data_.wrapping_add((offset as usize).wrapping_mul(size_of::<i32>())))
    }

    pub unsafe fn GetReturnHandler(this: *const Self, index: u32) -> i32 {
        let offset: u32 =
            index.wrapping_mul(Self::kReturnEntrySize as u32).wrapping_add(Self::kReturnHandlerIndex as u32);
        BitField_i32_4_28::decode(*Memory_i32(
            (*this).raw_encoded_data_.wrapping_add((offset as usize).wrapping_mul(size_of::<i32>())),
        ) as u32)
    }

    pub unsafe fn SetRangeStart(this: *mut Self, index: u32, value: i32) {
        let offset: u32 = index.wrapping_mul(Self::kRangeEntrySize as u32).wrapping_add(Self::kRangeStartIndex as u32);
        *Memory_i32((*this).raw_encoded_data_.wrapping_add((offset as usize).wrapping_mul(size_of::<i32>()))) = value;
    }

    pub unsafe fn SetRangeEnd(this: *mut Self, index: u32, value: i32) {
        let offset: u32 = index.wrapping_mul(Self::kRangeEntrySize as u32).wrapping_add(Self::kRangeEndIndex as u32);
        *Memory_i32((*this).raw_encoded_data_.wrapping_add((offset as usize).wrapping_mul(size_of::<i32>()))) = value;
    }

    pub unsafe fn SetRangeHandler(
        this: *mut Self,
        index: u32,
        handler_offset: i32,
        prediction: HandlerTable_CatchPrediction,
    ) {
        if !BitField_i32_4_28::is_valid(handler_offset) {
            FatalNoSecurityImpact(c"HandlerOffsetField::is_valid(handler_offset)".as_ptr(), rt::va!());
        }
        let value = (BitField_i32_4_28::encode(handler_offset)
            | BitField_bool_3_1::encode(false)
            | BitField_CatchPrediction_0_3::encode(prediction)) as i32;
        let offset: u32 =
            index.wrapping_mul(Self::kRangeEntrySize as u32).wrapping_add(Self::kRangeHandlerIndex as u32);
        *Memory_i32((*this).raw_encoded_data_.wrapping_add((offset as usize).wrapping_mul(size_of::<i32>()))) = value;
    }

    pub unsafe fn SetRangeData(this: *mut Self, index: u32, value: i32) {
        let offset: u32 = index.wrapping_mul(Self::kRangeEntrySize as u32).wrapping_add(Self::kRangeDataIndex as u32);
        *Memory_i32((*this).raw_encoded_data_.wrapping_add((offset as usize).wrapping_mul(size_of::<i32>()))) = value;
    }

    // static
    pub unsafe fn LengthForRange(entries: u32) -> u32 {
        entries.wrapping_mul(Self::kRangeEntrySize as u32).wrapping_mul(size_of::<i32>() as u32)
    }

    // static
    pub unsafe fn EmitReturnTableStart(masm: *mut Assembler) -> i32 {
        Assembler::DataAlign(masm, InstructionStream::kMetadataAlignment);
        AssemblerBase::RecordComment(
            masm as *mut AssemblerBase,
            string_view { __data_: c";;; Exception handler table.".as_ptr(), __size_: 28 },
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_141d6.p() }),
        );
        let table_start = AssemblerBase::pc_offset(masm as *const AssemblerBase);
        table_start
    }

    // static
    pub unsafe fn EmitReturnEntry(masm: *mut Assembler, offset: i32, handler: i32) {
        Assembler::dd(masm, offset as u32);
        Assembler::dd(masm, BitField_i32_4_28::encode(handler));
    }

    pub unsafe fn NumberOfRangeEntries(this: *const Self) -> u32 { (*this).number_of_entries_ }

    pub unsafe fn NumberOfReturnEntries(this: *const Self) -> u32 { (*this).number_of_entries_ }

    pub unsafe fn LookupHandlerIndexForRange(this: *const Self, pc_offset: i32) -> i32 {
        let mut innermost_handler: i32 = Self::kNoHandlerFound;
        let mut i: u32 = 0;
        'outer: while i < Self::NumberOfRangeEntries(this) {
            'next: {
                let start_offset = Self::GetRangeStart(this, i);
                let end_offset = Self::GetRangeEnd(this, i);
                if end_offset <= pc_offset {
                    break 'next;
                }
                if start_offset > pc_offset {
                    break 'outer;
                }
                innermost_handler = i as i32;
            }
            i = i.wrapping_add(1);
        }
        innermost_handler
    }

    pub unsafe fn LookupReturn(this: *mut Self, pc_offset: i32) -> i32 {
        // We only implement the methods needed by the standard libraries we care
        // about. This is not technically a full random access iterator by the spec.
        let begin = HandlerTable_LookupReturn_Iterator_::new(this, 0);
        let end = HandlerTable_LookupReturn_Iterator_::new(this, Self::NumberOfReturnEntries(this));
        let result = lower_bound_Iterator__i32(begin, end, &raw const pc_offset);
        if result.op_ne(end) && result.op_deref() == pc_offset {
            return Self::GetReturnHandler(this, result.index);
        }
        -1
    }
}

// We only implement the methods needed by the standard libraries we care
// about. This is not technically a full random access iterator by the spec.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct HandlerTable_LookupReturn_Iterator_ {
    pub table: *mut HandlerTable,
    pub index: u32,
}

impl HandlerTable_LookupReturn_Iterator_ {
    #[inline]
    pub unsafe fn new(tbl: *mut HandlerTable, idx: u32) -> Self { Self { table: tbl, index: idx } }

    #[inline]
    pub unsafe fn op_deref(self) -> i32 { HandlerTable::GetReturnOffset(self.table, self.index) }

    #[inline]
    pub unsafe fn op_ne(self, other: Self) -> bool { !self.op_eq(other) }

    #[inline]
    pub unsafe fn op_eq(self, other: Self) -> bool { self.index == other.index }

    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).index = (*this).index.wrapping_add(1);
        this
    }

    #[inline]
    pub unsafe fn op_add_assign(this: *mut Self, offset: isize) -> *mut Self {
        (*this).index = (*this).index.wrapping_add(offset as u32);
        this
    }

    #[inline]
    pub unsafe fn op_sub(self, other: Self) -> isize { self.index.wrapping_sub(other.index) as isize }
}

// HandlerTable is a byte array containing entries for exception handlers in
// the code object it is associated with. The tables come in two flavors:
// 1) Based on ranges: Used for unoptimized code. Stored in a
//   {TrustedByteArray} that is attached to each {BytecodeArray}. Contains one
//   entry per exception handler and a range representing the try-block covered
//   by that handler. Layout looks as follows:
//      [ range-start , range-end , handler-offset , handler-data ]
// 2) Based on return addresses: Used for turbofanned code. Stored directly in
//    the instruction stream of the {InstructionStream} object. Contains one
//    entry per call-site that could throw an exception. Layout looks as
//    follows:
//      [ return-address-offset , handler-offset ]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct HandlerTable {
    // Number of entries in the loaded handler table.
    pub number_of_entries_: u32,
    // Direct pointer into the encoded data. This pointer potentially points into
    // objects on the GC heap (either {TrustedByteArray} or {InstructionStream})
    // and could become stale during a collection. Hence we disallow any
    // allocation.
    pub raw_encoded_data_: usize,
}

// Conservative prediction whether a given handler will locally catch an
// exception or cause a re-throw to outside the code boundary. Since this is
// undecidable it is merely an approximation (e.g. useful for debugger).
pub type HandlerTable_CatchPrediction = u32;
impl HandlerTable {
    pub const UNCAUGHT: HandlerTable_CatchPrediction = 0;
    pub const CAUGHT: HandlerTable_CatchPrediction = 1;
    pub const PROMISE: HandlerTable_CatchPrediction = 2;
    pub const ASYNC_AWAIT: HandlerTable_CatchPrediction = 3;
    pub const UNCAUGHT_ASYNC_AWAIT: HandlerTable_CatchPrediction = 4;
}

pub type HandlerTable_EncodingMode = u32;
impl HandlerTable {
    pub const kRangeBasedEncoding: HandlerTable_EncodingMode = 0;
    pub const kReturnAddressBasedEncoding: HandlerTable_EncodingMode = 1;

    pub const kNoHandlerFound: i32 = -1;

    // Layout description for handler table based on ranges.
    pub const kRangeStartIndex: i32 = 0;

    pub const kRangeEndIndex: i32 = 1;

    pub const kRangeHandlerIndex: i32 = 2;

    pub const kRangeDataIndex: i32 = 3;

    pub const kRangeEntrySize: i32 = 4;

    // Layout description for handler table based on return addresses.
    pub const kReturnOffsetIndex: i32 = 0;

    pub const kReturnHandlerIndex: i32 = 1;

    pub const kReturnEntrySize: i32 = 2;

    pub const kLazyDeopt: i32 = BitField_i32_4_28::kMax as i32;
}
