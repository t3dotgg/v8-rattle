// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/codegen/source-position-table.cc, src/codegen/source-position-table.h

use crate::include::v8_maybe::New;
use crate::src::base::bit_field::{BIT_FIELD_SHIFT_7, BIT_FIELD_SIZE_7, BitField};
use crate::src::base::strong_alias::SafeHeapObjectSize;
use crate::src::base::unique_array::{UniqueArray, unique_copy_of_2};
use crate::src::base::vector::ConstVector;
use crate::src::codegen::source_position::SourcePosition;
use crate::src::common::globals::{AllocationType, BITS_PER_BYTE, FUNCTION_ENTRY_BYTECODE_OFFSET};
use crate::src::execution::isolate::Isolate;
use crate::src::execution::local_isolate::LocalIsolate;
use crate::src::handles::handles::Handle;
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::heap::local_factory::LocalFactory;
use crate::src::heap::local_heap::LocalHeap;
use crate::src::logging::log::Construct;
use crate::src::objects::fixed_array_base::TrustedFixedArrayBase;
use crate::src::objects::fixed_primitive_array::{PrimitiveArrayBase, TrustedByteArray};
use crate::src::objects::tagged::Tagged;
use crate::src::utils::memcopy::mem_copy;
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_containers::ZoneVector;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PositionTableEntry {
    pub source_position: isize,
    pub code_offset: i32,
    pub is_statement: bool,
    pub is_breakable: bool,
}

impl PositionTableEntry {
    #[inline]
    pub unsafe fn assign(this: *mut Self, other: *const Self) -> *mut Self {
        (*this).source_position = (*other).source_position;
        (*this).code_offset = (*other).code_offset;
        (*this).is_statement = (*other).is_statement;
        (*this).is_breakable = (*other).is_breakable;
        this
    }

    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            source_position: 0,
            code_offset: FUNCTION_ENTRY_BYTECODE_OFFSET,
            is_statement: false,
            is_breakable: true,
        }
    }

    #[inline]
    pub unsafe fn with_offset(offset: i32, source: isize, statement: bool, breakable: bool) -> Self {
        Self { source_position: source, code_offset: offset, is_statement: statement, is_breakable: breakable }
    }
}

rt::forward!(PositionTableEntry as New: new() -> Self = Self::new);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SourcePositionTableBuilder {
    pub mode: RecordingMode,
    pub bytes: ZoneVector<u8>,
    /// Previously written entry, to compute delta.
    pub previous: PositionTableEntry,
}

#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum RecordingMode {
    /// Indicates that source positions are never to be generated. (Resulting in
    /// an empty table).
    OMIT_SOURCE_POSITIONS,
    /// Indicates that source positions are not currently required, but may be
    /// generated later.
    LAZY_SOURCE_POSITIONS,
    /// Indicates that source positions should be immediately generated.
    RECORD_SOURCE_POSITIONS,
}

impl SourcePositionTableBuilder {
    #[inline]
    pub unsafe fn omit(this: *const Self) -> bool { !matches!((*this).mode, RecordingMode::RECORD_SOURCE_POSITIONS) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SourcePositionTableIterator {
    pub raw_table: ConstVector<u8>,
    pub table: Handle<TrustedByteArray>,
    pub index: i32,
    pub current: PositionTableEntry,
    pub iteration_filter: IterationFilter,
    pub function_entry_filter: FunctionEntryFilter,
}

/// Filter that applies when advancing the iterator. If the filter isn't
/// satisfied, we advance the iterator again.
#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum IterationFilter {
    JavaScriptOnly = 0,
    ExternalOnly = 1,
    All = 2,
}

/// Filter that applies only to the first entry of the source position table.
/// If it is SkipFunctionEntry, it will skip the FunctionEntry entry if it
/// exists.
#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum FunctionEntryFilter {
    SkipFunctionEntry = 0,
    DontSkipFunctionEntry = 1,
}

/// Used for saving/restoring the iterator.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct IndexAndPositionState {
    pub index: i32,
    pub position: PositionTableEntry,
    pub iteration_filter: IterationFilter,
    pub function_entry_filter: FunctionEntryFilter,
}

impl SourcePositionTableIterator {
    #[inline]
    // DCHECK(!done());
    pub unsafe fn code_offset(this: *const Self) -> i32 { (*this).current.code_offset }

    #[inline]
    // DCHECK(!done());
    pub unsafe fn source_position(this: *const Self) -> SourcePosition {
        SourcePosition::from_raw((*this).current.source_position)
    }

    #[inline]
    // DCHECK(!done());
    pub unsafe fn is_statement(this: *const Self) -> bool { (*this).current.is_statement }

    #[inline]
    // DCHECK(!done());
    pub unsafe fn is_breakable(this: *const Self) -> bool { (*this).current.is_breakable }

    #[inline]
    pub unsafe fn done(this: *const Self) -> bool { (*this).index == Self::DONE }

    #[inline]
    pub unsafe fn get_state(this: *const Self) -> IndexAndPositionState {
        IndexAndPositionState {
            index: (*this).index,
            position: (*this).current,
            iteration_filter: (*this).iteration_filter,
            function_entry_filter: (*this).function_entry_filter,
        }
    }

    #[inline]
    pub unsafe fn restore_state(this: *mut Self, saved_state: *const IndexAndPositionState) {
        (*this).index = (*saved_state).index;
        (*this).current = (*saved_state).position;
        (*this).iteration_filter = (*saved_state).iteration_filter;
        (*this).function_entry_filter = (*saved_state).function_entry_filter;
    }

    pub const DONE: i32 = -1;
}

/// Helper: Add the offsets from 'other' to 'value'. Also set is_statement.
pub unsafe fn add_and_set_entry(value: *mut PositionTableEntry, other: *const PositionTableEntry) {
    (*value).code_offset = (*value).code_offset.wrapping_add((*other).code_offset);
    rt::dcheck!(!((*value).code_offset != FUNCTION_ENTRY_BYTECODE_OFFSET) || (*value).code_offset >= 0);
    (*value).source_position = (*value).source_position.wrapping_add((*other).source_position);
    rt::dcheck!(0 <= (*value).source_position);
    (*value).is_statement = (*other).is_statement;
    (*value).is_breakable = (*other).is_breakable;
}

/// Helper: Subtract the offsets from 'other' from 'value'.
pub unsafe fn subtract_from_entry(value: *mut PositionTableEntry, other: *const PositionTableEntry) {
    (*value).code_offset = (*value).code_offset.wrapping_sub((*other).code_offset);
    (*value).source_position = (*value).source_position.wrapping_sub((*other).source_position);
}

#[inline]
pub unsafe fn encode_uint_u32(bytes: *mut ZoneVector<u8>, mut value: u32) {
    let mut more = false;
    loop {
        more = value > BitField::<u32, 0, 7, u8>::MAX as u32;
        let current = BitField::<bool, 7, 1, u8>::encode::<{ BIT_FIELD_SHIFT_7 }>(more)
            | BitField::<u32, 0, 7, u8>::encode::<{ BitField::<u32, 0, 7, u8>::MAX }>(
                value & BitField::<u32, 0, 7, u8>::MASK_U32 as u32,
            );
        ZoneVector::push_back_copy(bytes, &raw const current);
        value = value.wrapping_shr(BIT_FIELD_SIZE_7 as u32);
        if !more {
            break;
        }
    }
}

#[inline]
pub unsafe fn encode_uint_usize(bytes: *mut ZoneVector<u8>, mut value: usize) {
    let mut more = false;
    loop {
        more = value > BitField::<u32, 0, 7, u8>::MAX as usize;
        let current = BitField::<bool, 7, 1, u8>::encode::<{ BIT_FIELD_SHIFT_7 }>(more)
            | BitField::<u32, 0, 7, u8>::encode::<{ BitField::<u32, 0, 7, u8>::MAX }>(
                (value & BitField::<u32, 0, 7, u8>::MASK_U32 as usize) as u32,
            );
        ZoneVector::push_back_copy(bytes, &raw const current);
        value = value.wrapping_shr(BIT_FIELD_SIZE_7 as u32);
        if !more {
            break;
        }
    }
}

/// Helper: Encode an integer.
#[inline]
pub unsafe fn encode_int(bytes: *mut ZoneVector<u8>, mut value: isize) {
    // Zig-zag encoding.
    value = (value << 1) ^ value.wrapping_shr(ENCODE_INT_SHIFT as u32);
    // DCHECK_GE(value, 0);
    let encoded = value as usize;
    encode_uint_usize(bytes, encoded);
}

/// Zig-zag encoding.
pub const ENCODE_INT_SHIFT: i32 = (size_of::<isize>() as i32).wrapping_mul(BITS_PER_BYTE).wrapping_sub(1);

/// Encode a PositionTableEntry.
pub unsafe fn encode_entry(bytes: *mut ZoneVector<u8>, entry: *const PositionTableEntry, is_absolute_source: bool) {
    // We only accept ascending code offsets.
    rt::dcheck!(0 <= (*entry).code_offset);
    // All but the first entry must be *strictly* ascending (no two entries for
    // the same position).
    // TODO(11496): This DCHECK fails tests.
    // DCHECK_IMPLIES(!bytes->empty(), entry.code_offset > 0);
    // The least significant bit is used to encode is_statement.
    // The second least significant bit is used to encode is_breakable.
    // The third least significant bit is used to encode is_absolute_source.
    let encoded_entry = (((*entry).code_offset << 3)
        | ((is_absolute_source as i32) << 2)
        | (((*entry).is_breakable as i32) << 1)
        | (*entry).is_statement as i32) as u32;
    encode_uint_u32(bytes, encoded_entry);
    encode_int(bytes, (*entry).source_position);
}

pub unsafe fn decode_uint_i32(bytes: ConstVector<u8>, index: *mut i32) -> i32 {
    let mut current: u8 = 0;
    let mut shift: i32 = 0;
    let mut decoded: i32 = 0;
    let mut more = false;
    loop {
        let v = *index;
        *index = v.wrapping_add(1);
        current = *bytes.index(v as usize);
        decoded |= BitField::<u32, 0, 7, u8>::decode::<{ BitField::<u32, 0, 7, u8>::MASK_U32 }>(current)
            .wrapping_shl(shift as u32) as i32;
        more = BitField::<bool, 7, 1, u8>::decode::<{ BitField::<bool, 7, 1, u8>::MASK_BOOL }>(current);
        shift = shift.wrapping_add(BIT_FIELD_SIZE_7);
        if !more {
            break;
        }
    }
    // DCHECK_GE(decoded, 0);
    decoded
}

pub unsafe fn decode_uint_usize(bytes: ConstVector<u8>, index: *mut i32) -> usize {
    let mut current: u8 = 0;
    let mut shift: i32 = 0;
    let mut decoded: usize = 0;
    let mut more = false;
    loop {
        let v = *index;
        *index = v.wrapping_add(1);
        current = *bytes.index(v as usize);
        decoded |= (BitField::<u32, 0, 7, u8>::decode::<{ BitField::<u32, 0, 7, u8>::MASK_U32 }>(current) as usize)
            .wrapping_shl(shift as u32);
        more = BitField::<bool, 7, 1, u8>::decode::<{ BitField::<bool, 7, 1, u8>::MASK_BOOL }>(current);
        shift = shift.wrapping_add(BIT_FIELD_SIZE_7);
        if !more {
            break;
        }
    }
    // DCHECK_GE(decoded, 0);
    decoded
}

/// Helper: Decode an integer.
pub unsafe fn decode_int(bytes: ConstVector<u8>, index: *mut i32) -> isize {
    let zigzag_value = decode_uint_usize(bytes, index);
    let result = ((zigzag_value >> 1) ^ (zigzag_value & 1).wrapping_neg()) as isize;
    result
}

pub unsafe fn decode_entry(
    bytes: ConstVector<u8>,
    index: *mut i32,
    entry: *mut PositionTableEntry,
    is_absolute_source: *mut bool,
) {
    // The least significant bit is used to encode is_statement.
    // The second least significant bit is used to encode is_breakable.
    // The third least significant bit is used to encode is_absolute_source.
    let tmp = decode_uint_i32(bytes, index);
    (*entry).code_offset = tmp >> 3;
    *is_absolute_source = (tmp & 4) != 0;
    (*entry).is_breakable = (tmp & 2) != 0;
    (*entry).is_statement = (tmp & 1) != 0;
    (*entry).source_position = decode_int(bytes, index);
}

pub unsafe fn vector_from_byte_array(byte_array: Tagged<TrustedByteArray>) -> ConstVector<u8> {
    ConstVector::with_data(
        PrimitiveArrayBase::<TrustedByteArray, u8, TrustedFixedArrayBase>::begin(
            byte_array.arrow() as *mut PrimitiveArrayBase<TrustedByteArray, u8, TrustedFixedArrayBase>
        ),
        *SafeHeapObjectSize::value_move(&mut TrustedFixedArrayBase::ulength(
            byte_array.arrow() as *const TrustedFixedArrayBase
        )) as usize,
    )
}

impl SourcePositionTableBuilder {
    pub unsafe fn construct(this: *mut Self, zone: *mut Zone, mode: RecordingMode) {
        (*this).mode = mode;
        (*this).bytes = ZoneVector::new(zone);
        (*this).previous = PositionTableEntry::new();
    }

    pub unsafe fn add_position(
        this: *mut Self,
        code_offset: usize,
        source_position: SourcePosition,
        is_statement: bool,
        is_breakable: bool,
    ) {
        if Self::omit(this) {
            return;
        }
        rt::dcheck!(source_position.is_known());
        let offset = code_offset as i32;
        Self::add_entry(
            this,
            &PositionTableEntry::with_offset(offset, source_position.raw(), is_statement, is_breakable),
        );
    }

    #[inline(always)]
    pub unsafe fn add_entry(this: *mut Self, entry: *const PositionTableEntry) {
        let mut tmp = *entry;
        subtract_from_entry(&raw mut tmp, &raw const (*this).previous);
        let is_absolute_source = SourcePosition::from_raw((*entry).source_position).is_external();
        if is_absolute_source {
            tmp.source_position = (*entry).source_position;
        }
        encode_entry(&raw mut (*this).bytes, &raw const tmp, is_absolute_source);
        (*this).previous = *entry;
    }

    pub unsafe fn to_source_position_table_isolate(this: *mut Self, isolate: *mut Isolate) -> Handle<TrustedByteArray> {
        if ZoneVector::empty(&raw const (*this).bytes) {
            return Factory::empty_trusted_byte_array(Isolate::factory(isolate));
        }
        // DCHECK(!omit());
        let bytes_size = ZoneVector::size(&raw const (*this).bytes) as u32;
        let table = FactoryBase::<Factory>::new_trusted_byte_array(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            bytes_size,
            AllocationType::Trusted,
        );
        mem_copy(
            PrimitiveArrayBase::<TrustedByteArray, u8, TrustedFixedArrayBase>::begin(
                table.arrow().arrow() as *mut PrimitiveArrayBase<TrustedByteArray, u8, TrustedFixedArrayBase>
            ) as *mut rt::c_void,
            ZoneVector::data_mut(&raw mut (*this).bytes) as *const rt::c_void,
            bytes_size as usize,
        );
        table
    }

    pub unsafe fn to_source_position_table_local_isolate(
        this: *mut Self,
        isolate: *mut LocalIsolate,
    ) -> Handle<TrustedByteArray> {
        if ZoneVector::empty(&raw const (*this).bytes) {
            return FactoryBase::<LocalFactory>::empty_trusted_byte_array::<LocalIsolate, LocalHeap>(
                LocalIsolate::factory(isolate) as *mut FactoryBase<LocalFactory>,
            );
        }
        // DCHECK(!omit());
        let bytes_size = ZoneVector::size(&raw const (*this).bytes) as u32;
        let table = FactoryBase::<LocalFactory>::new_trusted_byte_array(
            LocalIsolate::factory(isolate) as *mut FactoryBase<LocalFactory>,
            bytes_size,
            AllocationType::Trusted,
        );
        mem_copy(
            PrimitiveArrayBase::<TrustedByteArray, u8, TrustedFixedArrayBase>::begin(
                table.arrow().arrow() as *mut PrimitiveArrayBase<TrustedByteArray, u8, TrustedFixedArrayBase>
            ) as *mut rt::c_void,
            ZoneVector::data_mut(&raw mut (*this).bytes) as *const rt::c_void,
            bytes_size as usize,
        );
        table
    }

    pub unsafe fn to_source_position_table_vector(ret: *mut UniqueArray<u8>, this: *mut Self) {
        if ZoneVector::empty(&raw const (*this).bytes) {
            *ret = UniqueArray::new();
            return;
        }
        rt::dcheck!(!Self::omit(this));
        unique_copy_of_2(ret, &raw const (*this).bytes);
        let _table = rt::guard(ret);
        core::mem::forget(_table);
    }
}

impl SourcePositionTableIterator {
    /// Initializes the source position interator with the first valid bytecode.
    /// Also sets the FunctionEntry SourcePosition if it exists.
    pub unsafe fn initialize(this: *mut Self) {
        Self::advance(this);
        if matches!((*this).function_entry_filter, FunctionEntryFilter::SkipFunctionEntry)
            && (*this).current.code_offset == FUNCTION_ENTRY_BYTECODE_OFFSET
            && !Self::done(this)
        {
            Self::advance(this);
        }
    }

    /// Non-handlified iterator does not need a handle scope, but it disallows
    /// allocation during its lifetime. This is useful if there is no handle
    /// scope around.
    pub unsafe fn construct(
        this: *mut Self,
        byte_array: Tagged<TrustedByteArray>,
        iteration_filter: IterationFilter,
        function_entry_filter: FunctionEntryFilter,
    ) {
        (*this).raw_table = vector_from_byte_array(byte_array);
        (*this).table = Handle::new();
        (*this).index = 0;
        (*this).current = PositionTableEntry::new();
        (*this).iteration_filter = iteration_filter;
        (*this).function_entry_filter = function_entry_filter;
        Self::initialize(this);
    }
}

rt::forward!(SourcePositionTableIterator as Construct<Tagged<TrustedByteArray>>: construct(this: *mut Self, byte_array: Tagged<TrustedByteArray>, iteration_filter: IterationFilter, function_entry_filter: FunctionEntryFilter) = Self::construct);

impl SourcePositionTableIterator {
    // We expose three flavours of the iterator, depending on the argument passed
    // to the constructor:

    /// Handlified iterator allows allocation, but it needs a handle (and thus
    /// a handle scope). This is the preferred version.
    pub unsafe fn construct_handle(
        this: *mut Self,
        byte_array: Handle<TrustedByteArray>,
        iteration_filter: IterationFilter,
        function_entry_filter: FunctionEntryFilter,
    ) {
        (*this).raw_table = ConstVector::new();
        (*this).table = byte_array;
        (*this).index = 0;
        (*this).current = PositionTableEntry::new();
        (*this).iteration_filter = iteration_filter;
        (*this).function_entry_filter = function_entry_filter;
        Self::initialize(this);
    }

    /// Handle-safe iterator based on an a vector located outside the garbage
    /// collected heap, allows allocation during its lifetime.
    pub unsafe fn construct_with_bytes(
        this: *mut Self,
        bytes: ConstVector<u8>,
        iteration_filter: IterationFilter,
        function_entry_filter: FunctionEntryFilter,
    ) {
        (*this).raw_table = bytes;
        (*this).table = Handle::new();
        (*this).index = 0;
        (*this).current = PositionTableEntry::new();
        (*this).iteration_filter = iteration_filter;
        (*this).function_entry_filter = function_entry_filter;
        Self::initialize(this);
    }
}

rt::forward!(SourcePositionTableIterator as Construct<ConstVector<u8>>: construct(this: *mut Self, bytes: ConstVector<u8>, iteration_filter: IterationFilter, function_entry_filter: FunctionEntryFilter) = Self::construct_with_bytes);

impl SourcePositionTableIterator {
    pub unsafe fn advance(this: *mut Self) {
        let bytes: ConstVector<u8> = if (*this).table.base.is_null() {
            (*this).raw_table
        } else {
            vector_from_byte_array((*this).table.deref())
        };
        rt::dcheck!(!Self::done(this));
        // DCHECK(index >= 0 && index <= bytes.length());
        let mut filter_satisfied = false;
        while !Self::done(this) && !filter_satisfied {
            if (*this).index >= bytes.length() {
                (*this).index = Self::DONE;
            } else {
                let mut tmp = PositionTableEntry::new();
                let mut is_absolute_source = false;
                decode_entry(bytes, &raw mut (*this).index, &raw mut tmp, &raw mut is_absolute_source);
                if is_absolute_source {
                    (*this).current.source_position = tmp.source_position;
                    (*this).current.code_offset = (*this).current.code_offset.wrapping_add(tmp.code_offset);
                    (*this).current.is_statement = tmp.is_statement;
                    (*this).current.is_breakable = tmp.is_breakable;
                } else {
                    add_and_set_entry(&raw mut (*this).current, &raw const tmp);
                }
                let p = Self::source_position(this);
                filter_satisfied = matches!((*this).iteration_filter, IterationFilter::All)
                    || (matches!((*this).iteration_filter, IterationFilter::JavaScriptOnly) && p.is_java_script())
                    || (matches!((*this).iteration_filter, IterationFilter::ExternalOnly) && p.is_external());
            }
        }
    }
}
