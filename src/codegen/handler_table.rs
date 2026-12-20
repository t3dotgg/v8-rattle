// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/codegen/handler-table.cc, src/codegen/handler-table.h

use crate::include::v8_source_location::SourceLocation;
use crate::lib::algorithm::lower_bound;
use crate::lib::iterator::AddAssign;
use crate::lib::source_location::{SOURCE_LOCATION_IMPL_825_VALUE, source_location};
use crate::lib::string_view::string_view;
use crate::src::base::atomicops::{relaxed_load_i32, relaxed_store_i32};
use crate::src::base::bit_field::{BIT_FIELD_MASK_4, BIT_FIELD_SHIFT_3, BIT_FIELD_SHIFT_4, BitField};
use crate::src::base::logging::fatal_no_security_impact;
use crate::src::base::memory::memory;
use crate::src::base::strong_alias::SafeHeapObjectSize;
use crate::src::codegen::assembler::AssemblerBase;
use crate::src::codegen::x64::assembler_x64::Assembler;
use crate::src::objects::bytecode_array::BytecodeArray;
use crate::src::objects::code::Code;
use crate::src::objects::fixed_array_base::TrustedFixedArrayBase;
use crate::src::objects::fixed_primitive_array::{PrimitiveArrayBase, TrustedByteArray};
use crate::src::objects::instruction_stream::InstructionStream;
use crate::src::objects::tagged::Tagged;
use crate::src::wasm::wasm_code_manager::WasmCode;

/// HandlerTable is a byte array containing entries for exception handlers in
/// the code object it is associated with. The tables come in two flavors:
/// 1) Based on ranges: Used for unoptimized code. Stored in a
///   {TrustedByteArray} that is attached to each {BytecodeArray}. Contains one
///   entry per exception handler and a range representing the try-block covered
///   by that handler. Layout looks as follows:
///      [ range-start , range-end , handler-offset , handler-data ]
/// 2) Based on return addresses: Used for turbofanned code. Stored directly in
///    the instruction stream of the {InstructionStream} object. Contains one
///    entry per call-site that could throw an exception. Layout looks as
///    follows:
///      [ return-address-offset , handler-offset ]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct HandlerTable {
    /// Number of entries in the loaded handler table.
    pub number_of_entries: u32,
    /// Direct pointer into the encoded data. This pointer potentially points into
    /// objects on the GC heap (either {TrustedByteArray} or {InstructionStream})
    /// and could become stale during a collection. Hence we disallow any
    /// allocation.
    pub raw_encoded_data: usize,
}

/// Conservative prediction whether a given handler will locally catch an
/// exception or cause a re-throw to outside the code boundary. Since this is
/// undecidable it is merely an approximation (e.g. useful for debugger).
#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum CatchPrediction {
    /// The handler will (likely) rethrow the exception.
    UNCAUGHT,
    /// The exception will be caught by the handler.
    CAUGHT,
    /// The exception will be caught and cause a promise rejection.
    PROMISE,
    /// The exception will be caught and cause a promise rejection
    /// in the desugaring of an async function, so special
    /// async/await handling in the debugger can take place.
    ASYNC_AWAIT,
    /// The exception will be caught and cause a promise
    /// rejection in the desugaring of an async REPL
    /// script. The corresponding message object needs to
    /// be kept alive on the Isolate though.
    UNCAUGHT_ASYNC_AWAIT,
}

#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum EncodingMode {
    RangeBasedEncoding,
    ReturnAddressBasedEncoding,
}

impl CatchPrediction {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn from_raw(number: u32) -> Self {
        if number > Self::UNCAUGHT_ASYNC_AWAIT as u32 {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

impl HandlerTable {
    pub const NO_HANDLER_FOUND: i32 = -1;

    /// Layout description for handler table based on ranges.
    pub const RANGE_START_INDEX: i32 = 0;

    pub const RANGE_END_INDEX: i32 = 1;

    pub const RANGE_HANDLER_INDEX: i32 = 2;

    pub const RANGE_DATA_INDEX: i32 = 3;

    pub const RANGE_ENTRY_SIZE: i32 = 4;

    /// Layout description for handler table based on return addresses.
    pub const RETURN_OFFSET_INDEX: i32 = 0;

    pub const RETURN_HANDLER_INDEX: i32 = 1;

    pub const RETURN_ENTRY_SIZE: i32 = 2;

    pub const LAZY_DEOPT: i32 = <BitField<i32, 4, 28>>::MAX as i32;

    pub unsafe fn construct(this: *mut Self, code: Tagged<Code>) {
        Self::construct_with_handler_table(
            this,
            Code::handler_table_address(code.arrow()),
            Code::handler_table_size(code.arrow()) as u32,
            EncodingMode::ReturnAddressBasedEncoding,
        );
    }

    pub unsafe fn construct_from_wasm_code(this: *mut Self, code: *const WasmCode) {
        Self::construct_with_handler_table(
            this,
            WasmCode::handler_table(code),
            WasmCode::handler_table_size(code) as u32,
            EncodingMode::ReturnAddressBasedEncoding,
        );
    }

    pub unsafe fn construct_from_bytecode_array(this: *mut Self, bytecode_array: Tagged<BytecodeArray>) {
        Self::construct_from_trusted_byte_array(this, BytecodeArray::handler_table(bytecode_array.arrow()));
    }

    pub unsafe fn construct_from_trusted_byte_array(this: *mut Self, byte_array: Tagged<TrustedByteArray>) {
        Self::construct_with_handler_table(
            this,
            PrimitiveArrayBase::<TrustedByteArray, u8, TrustedFixedArrayBase>::begin(
                byte_array.arrow() as *mut PrimitiveArrayBase<TrustedByteArray, u8, TrustedFixedArrayBase>
            ) as usize,
            *SafeHeapObjectSize::value_move(&mut TrustedFixedArrayBase::ulength(
                byte_array.arrow() as *const TrustedFixedArrayBase
            )),
            EncodingMode::RangeBasedEncoding,
        );
    }

    pub unsafe fn construct_with_handler_table(
        this: *mut Self,
        handler_table: usize,
        handler_table_size: u32,
        encoding_mode: EncodingMode,
    ) {
        (*this).number_of_entries = (rt::div(handler_table_size, Self::entry_size_from_mode(encoding_mode) as u32)
            as usize
            / size_of::<i32>()) as u32;
        (*this).raw_encoded_data = handler_table;
        // Check padding.
        const { assert!(4 < Self::RETURN_ENTRY_SIZE as usize * size_of::<i32>(), "allowed padding") };
        // For return address encoding, maximum padding is 4; otherwise, there should
        // be no padding.
        rt::dcheck!(
            if matches!(encoding_mode, EncodingMode::ReturnAddressBasedEncoding) { 4i32 } else { 0i32 } as i128
                >= rt::rem(
                    handler_table_size as usize,
                    (Self::entry_size_from_mode(encoding_mode) as usize).wrapping_mul(size_of::<i32>())
                ) as i128
        );
    }

    /// Gets entry size based on mode.
    pub unsafe fn entry_size_from_mode(mode: EncodingMode) -> i32 {
        match mode {
            EncodingMode::ReturnAddressBasedEncoding => Self::RETURN_ENTRY_SIZE,
            EncodingMode::RangeBasedEncoding => Self::RANGE_ENTRY_SIZE,
        }
    }

    /// Getters for handler table based on ranges.
    pub unsafe fn get_range_start(this: *const Self, index: u32) -> i32 {
        // DCHECK_EQ(RangeBasedEncoding, mode);
        rt::dcheck!(index < Self::number_of_range_entries(this));
        let offset = index.wrapping_mul(Self::RANGE_ENTRY_SIZE as u32) + Self::RANGE_START_INDEX as u32;
        *memory::<i32>((*this).raw_encoded_data.wrapping_add(offset as usize * size_of::<i32>()))
    }

    pub unsafe fn get_range_end(this: *const Self, index: u32) -> i32 {
        // DCHECK_EQ(RangeBasedEncoding, mode);
        rt::dcheck!(index < Self::number_of_range_entries(this));
        let offset = index.wrapping_mul(Self::RANGE_ENTRY_SIZE as u32).wrapping_add(Self::RANGE_END_INDEX as u32);
        *memory::<i32>((*this).raw_encoded_data.wrapping_add(offset as usize * size_of::<i32>()))
    }

    pub unsafe fn get_range_handler_bitfield(this: *const Self, index: u32) -> i32 {
        // DCHECK_EQ(RangeBasedEncoding, mode);
        rt::dcheck!(index < Self::number_of_range_entries(this));
        let offset = index.wrapping_mul(Self::RANGE_ENTRY_SIZE as u32).wrapping_add(Self::RANGE_HANDLER_INDEX as u32);
        relaxed_load_i32(memory::<i32>((*this).raw_encoded_data.wrapping_add(offset as usize * size_of::<i32>())))
    }

    pub unsafe fn get_range_handler(this: *const Self, index: u32) -> i32 {
        <BitField<i32, 4, 28>>::decode::<{ BIT_FIELD_MASK_4 }, { BIT_FIELD_SHIFT_4 }>(Self::get_range_handler_bitfield(
            this, index,
        ) as u32)
    }

    pub unsafe fn get_range_data(this: *const Self, index: u32) -> i32 {
        // DCHECK_EQ(RangeBasedEncoding, mode);
        rt::dcheck!(index < Self::number_of_range_entries(this));
        let offset = index.wrapping_mul(Self::RANGE_ENTRY_SIZE as u32).wrapping_add(Self::RANGE_DATA_INDEX as u32);
        *memory::<i32>((*this).raw_encoded_data.wrapping_add(offset as usize * size_of::<i32>()))
    }

    /// Getters for handler table based on ranges.
    pub unsafe fn get_range_prediction(this: *const Self, index: u32) -> CatchPrediction {
        <BitField<CatchPrediction, 0, 3>>::decode(Self::get_range_handler_bitfield(this, index) as u32)
    }

    pub unsafe fn handler_was_used(this: *const Self, index: u32) -> bool {
        <BitField<bool, 3, 1>>::decode::<{ <BitField<bool, 3, 1>>::MASK_BOOL }>(Self::get_range_handler_bitfield(
            this, index,
        ) as u32)
    }

    pub unsafe fn mark_handler_used(this: *mut Self, index: u32) {
        // DCHECK_EQ(RangeBasedEncoding, mode);
        rt::dcheck!(index < Self::number_of_range_entries(this));
        let offset = index.wrapping_mul(Self::RANGE_ENTRY_SIZE as u32).wrapping_add(Self::RANGE_HANDLER_INDEX as u32);
        let mem = memory::<i32>((*this).raw_encoded_data.wrapping_add(offset as usize * size_of::<i32>()));
        relaxed_store_i32(
            mem,
            <BitField<bool, 3, 1>>::update::<{ <BitField<bool, 3, 1>>::MASK_BOOL }, { BIT_FIELD_SHIFT_3 }, 0>(
                *mem as u32,
                true,
            ) as i32,
        );
    }

    /// Getters for handler table based on return addresses.
    pub unsafe fn get_return_offset(this: *const Self, index: u32) -> i32 {
        // DCHECK_EQ(ReturnAddressBasedEncoding, mode);
        rt::dcheck!(index < Self::number_of_return_entries(this));
        let offset = index.wrapping_mul(Self::RETURN_ENTRY_SIZE as u32) + Self::RETURN_OFFSET_INDEX as u32;
        *memory::<i32>((*this).raw_encoded_data.wrapping_add(offset as usize * size_of::<i32>()))
    }

    pub unsafe fn get_return_handler(this: *const Self, index: u32) -> i32 {
        // DCHECK_EQ(ReturnAddressBasedEncoding, mode);
        rt::dcheck!(index < Self::number_of_return_entries(this));
        let offset = index.wrapping_mul(Self::RETURN_ENTRY_SIZE as u32).wrapping_add(Self::RETURN_HANDLER_INDEX as u32);
        <BitField<i32, 4, 28>>::decode::<{ BIT_FIELD_MASK_4 }, { BIT_FIELD_SHIFT_4 }>(*memory::<i32>(
            (*this).raw_encoded_data.wrapping_add(offset as usize * size_of::<i32>()),
        ) as u32)
    }

    /// Setters for handler table based on ranges.
    pub unsafe fn set_range_start(this: *mut Self, index: u32, value: i32) {
        let offset = index.wrapping_mul(Self::RANGE_ENTRY_SIZE as u32) + Self::RANGE_START_INDEX as u32;
        *memory::<i32>((*this).raw_encoded_data.wrapping_add(offset as usize * size_of::<i32>())) = value;
    }

    pub unsafe fn set_range_end(this: *mut Self, index: u32, value: i32) {
        let offset = index.wrapping_mul(Self::RANGE_ENTRY_SIZE as u32).wrapping_add(Self::RANGE_END_INDEX as u32);
        *memory::<i32>((*this).raw_encoded_data.wrapping_add(offset as usize * size_of::<i32>())) = value;
    }

    pub unsafe fn set_range_handler(this: *mut Self, index: u32, handler_offset: i32, prediction: CatchPrediction) {
        // Use CHECK_NO_SECURITY_IMPACT to prevent fuzzers from reporting bitfield
        // overflow on large functions as a security bug.
        if !<BitField<i32, 4, 28>>::is_valid::<{ <BitField<i32, 4, 28>>::MAX }>(handler_offset) {
            fatal_no_security_impact(c"HandlerOffsetField::is_valid(handler_offset)".as_ptr(), rt::va!());
        }
        let value =
            (<BitField<i32, 4, 28>>::encode::<{ <BitField<i32, 4, 28>>::MAX }, { BIT_FIELD_SHIFT_4 }>(handler_offset)
                | <BitField<bool, 3, 1>>::encode::<{ BIT_FIELD_SHIFT_3 }>(false)
                | <BitField<CatchPrediction, 0, 3>>::encode(prediction)) as i32;
        let offset = index.wrapping_mul(Self::RANGE_ENTRY_SIZE as u32).wrapping_add(Self::RANGE_HANDLER_INDEX as u32);
        *memory::<i32>((*this).raw_encoded_data.wrapping_add(offset as usize * size_of::<i32>())) = value;
    }

    pub unsafe fn set_range_data(this: *mut Self, index: u32, value: i32) {
        let offset = index.wrapping_mul(Self::RANGE_ENTRY_SIZE as u32).wrapping_add(Self::RANGE_DATA_INDEX as u32);
        *memory::<i32>((*this).raw_encoded_data.wrapping_add(offset as usize * size_of::<i32>())) = value;
    }

    /// Returns the required length of the underlying byte array.
    pub unsafe fn length_for_range(entries: u32) -> u32 {
        entries.wrapping_mul(Self::RANGE_ENTRY_SIZE as u32).wrapping_mul(size_of::<i32>() as u32)
    }

    /// Emitters for handler table based on return addresses.
    pub unsafe fn emit_return_table_start(masm: *mut Assembler) -> i32 {
        Assembler::data_align(masm, InstructionStream::METADATA_ALIGNMENT);
        AssemblerBase::record_comment(
            masm as *mut AssemblerBase,
            string_view::of(c";;; Exception handler table."),
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_825_VALUE.p() }),
        );
        let table_start = AssemblerBase::pc_offset(masm as *const AssemblerBase);
        table_start
    }

    pub unsafe fn emit_return_entry(masm: *mut Assembler, offset: i32, handler: i32) {
        Assembler::dd(masm, offset as u32);
        Assembler::dd(
            masm,
            <BitField<i32, 4, 28>>::encode::<{ <BitField<i32, 4, 28>>::MAX }, { BIT_FIELD_SHIFT_4 }>(handler),
        );
    }

    /// Returns the number of entries in the table.
    // DCHECK_EQ(RangeBasedEncoding, mode);
    pub unsafe fn number_of_range_entries(this: *const Self) -> u32 { (*this).number_of_entries }

    // DCHECK_EQ(ReturnAddressBasedEncoding, mode);
    pub unsafe fn number_of_return_entries(this: *const Self) -> u32 { (*this).number_of_entries }

    /// Lookup handler in a table based on ranges. The {pc_offset} is an offset to
    /// the start of the potentially throwing instruction (using return addresses
    /// for this value would be invalid).
    pub unsafe fn lookup_handler_index_for_range(this: *const Self, pc_offset: i32) -> i32 {
        let mut innermost_handler = Self::NO_HANDLER_FOUND;
        let mut i: u32 = 0;
        'outer: while i < Self::number_of_range_entries(this) {
            'next: {
                let start_offset = Self::get_range_start(this, i);
                let end_offset = Self::get_range_end(this, i);
                if end_offset <= pc_offset {
                    break 'next;
                }
                if start_offset > pc_offset {
                    break 'outer;
                }
                // DCHECK_GE(start_offset, innermost_start);
                // DCHECK_LT(end_offset, innermost_end);
                innermost_handler = i as i32;
            }
            i += 1;
        }
        innermost_handler
    }

    /// Lookup handler in a table based on return addresses.
    pub unsafe fn lookup_return(this: *mut Self, pc_offset: i32) -> i32 {
        // We only implement the methods needed by the standard libraries we care
        // about. This is not technically a full random access iterator by the spec.
        let begin = LookupReturnIterator::new(this, 0);
        let end = LookupReturnIterator::new(this, Self::number_of_return_entries(this));
        let result = lower_bound(begin, end, &raw const pc_offset);
        if result.ne(end) && result.deref() == pc_offset {
            return Self::get_return_handler(this, result.index);
        }
        -1
    }
}

/// We only implement the methods needed by the standard libraries we care
/// about. This is not technically a full random access iterator by the spec.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct LookupReturnIterator {
    pub table: *mut HandlerTable,
    pub index: u32,
}

impl LookupReturnIterator {
    #[inline]
    pub unsafe fn new(tbl: *mut HandlerTable, idx: u32) -> Self { Self { table: tbl, index: idx } }

    #[inline]
    pub unsafe fn deref(self) -> i32 { HandlerTable::get_return_offset(self.table, self.index) }

    #[inline]
    pub unsafe fn ne(self, other: Self) -> bool { !self.eq(other) }

    #[inline]
    pub unsafe fn eq(self, other: Self) -> bool { self.index == other.index }

    #[inline]
    pub unsafe fn inc(this: *mut Self) -> *mut Self {
        (*this).index = (*this).index.wrapping_add(1);
        this
    }

    #[inline]
    pub unsafe fn add_assign(this: *mut Self, offset: isize) -> *mut Self {
        (*this).index = (*this).index.wrapping_add(offset as u32);
        this
    }

    #[inline]
    // DCHECK_GE(index, other.index);
    pub unsafe fn sub(self, other: Self) -> isize { self.index.wrapping_sub(other.index) as isize }
}

rt::forward!(LookupReturnIterator as AddAssign<0>: add_assign(this: *mut Self, offset: isize) -> *mut Self = Self::add_assign);
