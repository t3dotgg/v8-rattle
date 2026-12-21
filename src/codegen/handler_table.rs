// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/codegen/handler-table.cc, src/codegen/handler-table.h

use crate::include::v8_source_location::SourceLocation;
use crate::lib::algorithm::lower_bound;
use crate::lib::source_location::{SOURCE_LOCATION_IMPL_451_VALUE, source_location};
use crate::lib::string_view::string_view;
use crate::src::base::atomicops::{relaxed_load_i32, relaxed_store_i32};
use crate::src::base::bit_field::{BIT_FIELD_MASK_4, BIT_FIELD_SHIFT_3, BIT_FIELD_SHIFT_4, BitField};
use crate::src::base::logging::fatal_no_security_impact;
use crate::src::base::memory::memory;
use crate::src::codegen::reloc_info::RelocInfoMode;
use crate::src::codegen::x64::assembler_x64::Assembler;
use crate::src::objects::bytecode_array::BytecodeArray;
use crate::src::objects::code::Code;
use crate::src::objects::fixed_primitive_array::TrustedByteArray;
use crate::src::objects::instruction_stream::InstructionStream;
use crate::src::objects::tagged::Tagged;
use crate::src::wasm::wasm_code_manager::WasmCode;
use rt::{Place as _, Ptr, Text as _};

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

    pub unsafe fn construct(&self, code: Tagged<Code>) {
        self.construct_with_handler_table(
            code.handler_table_address(),
            code.handler_table_size() as u32,
            EncodingMode::ReturnAddressBasedEncoding,
        );
    }

    pub unsafe fn construct_from_wasm_code(&self, code: Ptr<WasmCode>) {
        self.construct_with_handler_table(
            code.handler_table(),
            code.handler_table_size() as u32,
            EncodingMode::ReturnAddressBasedEncoding,
        );
    }

    pub unsafe fn construct_from_bytecode_array(&self, bytecode_array: Tagged<BytecodeArray>) {
        self.construct_from_trusted_byte_array(bytecode_array.handler_table());
    }

    pub unsafe fn construct_from_trusted_byte_array(&self, byte_array: Tagged<TrustedByteArray>) {
        self.construct_with_handler_table(
            byte_array.begin().raw() as usize,
            *Ptr::to(&mut byte_array.ulength()).value_move(),
            EncodingMode::RangeBasedEncoding,
        );
    }

    pub unsafe fn construct_with_handler_table(
        &self,
        handler_table: usize,
        handler_table_size: u32,
        encoding_mode: EncodingMode,
    ) {
        self.m().number_of_entries = (rt::div(handler_table_size, Self::entry_size_from_mode(encoding_mode) as u32)
            as usize
            / size_of::<i32>()) as u32;
        self.m().raw_encoded_data = handler_table;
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
    pub unsafe fn get_range_start(&self, index: u32) -> i32 {
        // DCHECK_EQ(RangeBasedEncoding, mode);
        rt::dcheck!(index < self.number_of_range_entries());
        let offset = index.wrapping_mul(Self::RANGE_ENTRY_SIZE as u32) + Self::RANGE_START_INDEX as u32;
        *memory::<i32>(self.raw_encoded_data.wrapping_add(offset as usize * size_of::<i32>()))
    }

    pub unsafe fn get_range_end(&self, index: u32) -> i32 {
        // DCHECK_EQ(RangeBasedEncoding, mode);
        rt::dcheck!(index < self.number_of_range_entries());
        let offset = index.wrapping_mul(Self::RANGE_ENTRY_SIZE as u32).wrapping_add(Self::RANGE_END_INDEX as u32);
        *memory::<i32>(self.raw_encoded_data.wrapping_add(offset as usize * size_of::<i32>()))
    }

    pub unsafe fn get_range_handler_bitfield(&self, index: u32) -> i32 {
        // DCHECK_EQ(RangeBasedEncoding, mode);
        rt::dcheck!(index < self.number_of_range_entries());
        let offset = index.wrapping_mul(Self::RANGE_ENTRY_SIZE as u32).wrapping_add(Self::RANGE_HANDLER_INDEX as u32);
        relaxed_load_i32(memory::<i32>(self.raw_encoded_data.wrapping_add(offset as usize * size_of::<i32>())).raw())
    }

    pub unsafe fn get_range_handler(&self, index: u32) -> i32 {
        <BitField<i32, 4, 28>>::decode::<{ BIT_FIELD_MASK_4 }, { BIT_FIELD_SHIFT_4 }>(
            self.get_range_handler_bitfield(index) as u32,
        )
    }

    pub unsafe fn get_range_data(&self, index: u32) -> i32 {
        // DCHECK_EQ(RangeBasedEncoding, mode);
        rt::dcheck!(index < self.number_of_range_entries());
        let offset = index.wrapping_mul(Self::RANGE_ENTRY_SIZE as u32).wrapping_add(Self::RANGE_DATA_INDEX as u32);
        *memory::<i32>(self.raw_encoded_data.wrapping_add(offset as usize * size_of::<i32>()))
    }

    /// Getters for handler table based on ranges.
    pub unsafe fn get_range_prediction(&self, index: u32) -> CatchPrediction {
        <BitField<CatchPrediction, 0, 3>>::decode(self.get_range_handler_bitfield(index) as u32)
    }

    pub unsafe fn handler_was_used(&self, index: u32) -> bool {
        <BitField<bool, 3, 1>>::decode::<{ <BitField<bool, 3, 1>>::MASK_BOOL }>(
            self.get_range_handler_bitfield(index) as u32
        )
    }

    pub unsafe fn mark_handler_used(&self, index: u32) {
        // DCHECK_EQ(RangeBasedEncoding, mode);
        rt::dcheck!(index < self.number_of_range_entries());
        let offset = index.wrapping_mul(Self::RANGE_ENTRY_SIZE as u32).wrapping_add(Self::RANGE_HANDLER_INDEX as u32);
        let mem = memory::<i32>(self.raw_encoded_data.wrapping_add(offset as usize * size_of::<i32>()));
        relaxed_store_i32(
            mem.raw(),
            <BitField<bool, 3, 1>>::update::<{ <BitField<bool, 3, 1>>::MASK_BOOL }, 0, { BIT_FIELD_SHIFT_3 }>(
                *mem as u32,
                true,
            ) as i32,
        );
    }

    /// Getters for handler table based on return addresses.
    pub unsafe fn get_return_offset(&self, index: u32) -> i32 {
        // DCHECK_EQ(ReturnAddressBasedEncoding, mode);
        rt::dcheck!(index < self.number_of_return_entries());
        let offset = index.wrapping_mul(Self::RETURN_ENTRY_SIZE as u32) + Self::RETURN_OFFSET_INDEX as u32;
        *memory::<i32>(self.raw_encoded_data.wrapping_add(offset as usize * size_of::<i32>()))
    }

    pub unsafe fn get_return_handler(&self, index: u32) -> i32 {
        // DCHECK_EQ(ReturnAddressBasedEncoding, mode);
        rt::dcheck!(index < self.number_of_return_entries());
        let offset = index.wrapping_mul(Self::RETURN_ENTRY_SIZE as u32).wrapping_add(Self::RETURN_HANDLER_INDEX as u32);
        <BitField<i32, 4, 28>>::decode::<{ BIT_FIELD_MASK_4 }, { BIT_FIELD_SHIFT_4 }>(*memory::<i32>(
            self.raw_encoded_data.wrapping_add(offset as usize * size_of::<i32>()),
        ) as u32)
    }

    /// Setters for handler table based on ranges.
    pub unsafe fn set_range_start(&self, index: u32, value: i32) {
        let offset = index.wrapping_mul(Self::RANGE_ENTRY_SIZE as u32) + Self::RANGE_START_INDEX as u32;
        *memory::<i32>(self.raw_encoded_data.wrapping_add(offset as usize * size_of::<i32>())).m() = value;
    }

    pub unsafe fn set_range_end(&self, index: u32, value: i32) {
        let offset = index.wrapping_mul(Self::RANGE_ENTRY_SIZE as u32).wrapping_add(Self::RANGE_END_INDEX as u32);
        *memory::<i32>(self.raw_encoded_data.wrapping_add(offset as usize * size_of::<i32>())).m() = value;
    }

    pub unsafe fn set_range_handler(&self, index: u32, handler_offset: i32, prediction: CatchPrediction) {
        // Use CHECK_NO_SECURITY_IMPACT to prevent fuzzers from reporting bitfield
        // overflow on large functions as a security bug.
        if !<BitField<i32, 4, 28>>::is_valid::<{ <BitField<i32, 4, 28>>::MAX }>(handler_offset) {
            fatal_no_security_impact(c"HandlerOffsetField::is_valid(handler_offset)".p(), rt::va!());
        }
        let value =
            (<BitField<i32, 4, 28>>::encode::<{ <BitField<i32, 4, 28>>::MAX }, { BIT_FIELD_SHIFT_4 }>(handler_offset)
                | <BitField<bool, 3, 1>>::encode::<{ BIT_FIELD_SHIFT_3 }>(false)
                | <BitField<CatchPrediction, 0, 3>>::encode(prediction)) as i32;
        let offset = index.wrapping_mul(Self::RANGE_ENTRY_SIZE as u32).wrapping_add(Self::RANGE_HANDLER_INDEX as u32);
        *memory::<i32>(self.raw_encoded_data.wrapping_add(offset as usize * size_of::<i32>())).m() = value;
    }

    pub unsafe fn set_range_data(&self, index: u32, value: i32) {
        let offset = index.wrapping_mul(Self::RANGE_ENTRY_SIZE as u32).wrapping_add(Self::RANGE_DATA_INDEX as u32);
        *memory::<i32>(self.raw_encoded_data.wrapping_add(offset as usize * size_of::<i32>())).m() = value;
    }

    /// Returns the required length of the underlying byte array.
    pub unsafe fn length_for_range(entries: u32) -> u32 {
        entries.wrapping_mul(Self::RANGE_ENTRY_SIZE as u32).wrapping_mul(size_of::<i32>() as u32)
    }

    /// Emitters for handler table based on return addresses.
    pub unsafe fn emit_return_table_start(masm: Ptr<Assembler>) -> i32 {
        masm.data_align(InstructionStream::METADATA_ALIGNMENT);
        masm.record_comment(
            string_view::of(c";;; Exception handler table."),
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_451_VALUE.p() }),
        );
        let table_start = masm.pc_offset();
        table_start
    }

    pub unsafe fn emit_return_entry(masm: Ptr<Assembler>, offset: i32, handler: i32) {
        masm.dd(offset as u32, RelocInfoMode::NO_INFO);
        masm.dd(
            <BitField<i32, 4, 28>>::encode::<{ <BitField<i32, 4, 28>>::MAX }, { BIT_FIELD_SHIFT_4 }>(handler),
            RelocInfoMode::NO_INFO,
        );
    }

    /// Returns the number of entries in the table.
    // DCHECK_EQ(RangeBasedEncoding, mode);
    pub unsafe fn number_of_range_entries(&self) -> u32 { self.number_of_entries }

    // DCHECK_EQ(ReturnAddressBasedEncoding, mode);
    pub unsafe fn number_of_return_entries(&self) -> u32 { self.number_of_entries }

    /// Lookup handler in a table based on ranges. The {pc_offset} is an offset to
    /// the start of the potentially throwing instruction (using return addresses
    /// for this value would be invalid).
    pub unsafe fn lookup_handler_index_for_range(&self, pc_offset: i32) -> i32 {
        let mut innermost_handler = Self::NO_HANDLER_FOUND;
        let mut i: u32 = 0;
        'outer: while i < self.number_of_range_entries() {
            'next: {
                let start_offset = self.get_range_start(i);
                let end_offset = self.get_range_end(i);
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
    pub unsafe fn lookup_return(&self, pc_offset: i32) -> i32 {
        // We only implement the methods needed by the standard libraries we care
        // about. This is not technically a full random access iterator by the spec.
        let begin = LookupReturnIterator::new(self.p(), 0);
        let end = LookupReturnIterator::new(self.p(), self.number_of_return_entries());
        let result = lower_bound(begin, end, pc_offset.p());
        if result.ne(end) && result.deref() == pc_offset {
            return self.get_return_handler(result.index);
        }
        -1
    }
}

/// We only implement the methods needed by the standard libraries we care
/// about. This is not technically a full random access iterator by the spec.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct LookupReturnIterator {
    pub table: Ptr<HandlerTable>,
    pub index: u32,
}

impl LookupReturnIterator {
    #[inline]
    pub unsafe fn new(tbl: Ptr<HandlerTable>, idx: u32) -> Self { Self { table: tbl, index: idx } }

    #[inline]
    pub unsafe fn deref(self) -> i32 { self.table.get_return_offset(self.index) }

    #[inline]
    pub unsafe fn ne(self, other: Self) -> bool { !self.eq(other) }

    #[inline]
    pub unsafe fn eq(self, other: Self) -> bool { self.index == other.index }

    #[inline]
    pub unsafe fn inc(&self) -> Ptr<Self> {
        self.m().index = self.index.wrapping_add(1);
        self.p()
    }

    #[inline]
    pub unsafe fn add_assign(&self, offset: isize) -> Ptr<Self> {
        self.m().index = self.index.wrapping_add(offset as u32);
        self.p()
    }

    #[inline]
    // DCHECK_GE(index, other.index);
    pub unsafe fn sub(self, other: Self) -> isize { self.index.wrapping_sub(other.index) as isize }
}
