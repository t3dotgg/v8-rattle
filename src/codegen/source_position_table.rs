// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/codegen/source-position-table.cc, src/codegen/source-position-table.h

use crate::opaque::HeapObjectSizeTag;
use crate::src::base::bit_field::{BitField_bool_7_1_u8, BitField_u32_0_7_u8, base_kShift_0b8df, base_kSize_dabd3};
use crate::src::base::strong_alias::StrongAlias;
use crate::src::base::unique_array::{UniqueArray, UniqueCopyOf_ZoneVector_u8};
use crate::src::base::vector::base_Vector_d161b;
use crate::src::codegen::source_position::SourcePosition;
use crate::src::common::globals::{allocation_type, kBitsPerByte, kFunctionEntryBytecodeOffset};
use crate::src::execution::isolate::Isolate;
use crate::src::execution::local_isolate::LocalIsolate;
use crate::src::handles::handles::Handle;
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::heap::local_factory::LocalFactory;
use crate::src::objects::fixed_array_base::TrustedFixedArrayBase;
use crate::src::objects::fixed_primitive_array::{PrimitiveArrayBase_TrustedByteArray_4388, TrustedByteArray};
use crate::src::objects::tagged::{Tagged_HeapObject, internal_Tagged_c3d49};
use crate::src::utils::memcopy::MemCopy;
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_containers::ZoneVector;

/// Helper: Add the offsets from 'other' to 'value'. Also set is_statement.
pub unsafe fn AddAndSetEntry(value: *mut PositionTableEntry, other: *const PositionTableEntry) {
    (*value).code_offset = (*value).code_offset.wrapping_add((*other).code_offset);
    (*value).source_position = (*value).source_position.wrapping_add((*other).source_position);
    (*value).is_statement = (*other).is_statement;
    (*value).is_breakable = (*other).is_breakable;
}

/// Helper: Subtract the offsets from 'other' from 'value'.
pub unsafe fn SubtractFromEntry(value: *mut PositionTableEntry, other: *const PositionTableEntry) {
    (*value).code_offset = (*value).code_offset.wrapping_sub((*other).code_offset);
    (*value).source_position = (*value).source_position.wrapping_sub((*other).source_position);
}

#[inline]
pub unsafe fn EncodeUInt_u32(bytes: *mut ZoneVector<u8>, mut value: u32) {
    let mut more = false;
    loop {
        more = value > BitField_u32_0_7_u8::base_kMax_6715a as u32;
        let current = BitField_bool_7_1_u8::base_encode_bool_14005::<{ base_kShift_0b8df }>(more)
            | BitField_u32_0_7_u8::base_encode_u32_947c9::<{ BitField_u32_0_7_u8::base_kMax_6715a }>(
                value & BitField_u32_0_7_u8::base_kMask_27592 as u32,
            );
        ZoneVector::<u8>::internal_push_back_T_8c5cf(bytes, &raw const current);
        value = value.wrapping_shr(base_kSize_dabd3 as u32);
        if !more {
            break;
        }
    }
}

#[inline]
pub unsafe fn EncodeUInt_usize(bytes: *mut ZoneVector<u8>, mut value: usize) {
    let mut more = false;
    loop {
        more = value > BitField_u32_0_7_u8::base_kMax_6715a as usize;
        let current = BitField_bool_7_1_u8::base_encode_bool_14005::<{ base_kShift_0b8df }>(more)
            | BitField_u32_0_7_u8::base_encode_u32_947c9::<{ BitField_u32_0_7_u8::base_kMax_6715a }>(
                (value & BitField_u32_0_7_u8::base_kMask_27592 as usize) as u32,
            );
        ZoneVector::<u8>::internal_push_back_T_8c5cf(bytes, &raw const current);
        value = value.wrapping_shr(base_kSize_dabd3 as u32);
        if !more {
            break;
        }
    }
}

/// Helper: Encode an integer.
#[inline]
pub unsafe fn EncodeInt_isize(bytes: *mut ZoneVector<u8>, mut value: isize) {
    // Zig-zag encoding.
    value = (value << 1) ^ value.wrapping_shr(EncodeInt_isize_kShift as u32);
    let encoded = value as usize;
    EncodeUInt_usize(bytes, encoded);
}

/// Zig-zag encoding.
pub const EncodeInt_isize_kShift: i32 = (size_of::<isize>() * kBitsPerByte as usize - 1) as i32;

/// Encode a PositionTableEntry.
pub unsafe fn EncodeEntry(bytes: *mut ZoneVector<u8>, entry: *const PositionTableEntry, is_absolute_source: bool) {
    // We only accept ascending code offsets.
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
    EncodeUInt_u32(bytes, encoded_entry);
    EncodeInt_isize(bytes, (*entry).source_position);
}

pub unsafe fn DecodeUInt_i32(bytes: base_Vector_d161b<u8>, index: *mut i32) -> i32 {
    let mut current: u8 = 0;
    let mut shift: i32 = 0;
    let mut decoded: i32 = 0;
    let mut more = false;
    loop {
        let v_1 = *index;
        *index = v_1.wrapping_add(1);
        current = *bytes.op_index(v_1 as usize);
        decoded |= BitField_u32_0_7_u8::base_decode_u8_ce2d7::<{ BitField_u32_0_7_u8::base_kMask_27592 }>(current)
            .wrapping_shl(shift as u32) as i32;
        more = BitField_bool_7_1_u8::base_decode_u8_9a98b::<{ BitField_bool_7_1_u8::base_kMask_96ccf }>(current);
        shift = shift.wrapping_add(base_kSize_dabd3);
        if !more {
            break;
        }
    }
    decoded
}

pub unsafe fn DecodeUInt_usize(bytes: base_Vector_d161b<u8>, index: *mut i32) -> usize {
    let mut current: u8 = 0;
    let mut shift: i32 = 0;
    let mut decoded: usize = 0;
    let mut more = false;
    loop {
        let v_1 = *index;
        *index = v_1.wrapping_add(1);
        current = *bytes.op_index(v_1 as usize);
        decoded |= (BitField_u32_0_7_u8::base_decode_u8_ce2d7::<{ BitField_u32_0_7_u8::base_kMask_27592 }>(current)
            as usize)
            .wrapping_shl(shift as u32);
        more = BitField_bool_7_1_u8::base_decode_u8_9a98b::<{ BitField_bool_7_1_u8::base_kMask_96ccf }>(current);
        shift = shift.wrapping_add(base_kSize_dabd3);
        if !more {
            break;
        }
    }
    decoded
}

/// Helper: Decode an integer.
pub unsafe fn DecodeInt_isize(bytes: base_Vector_d161b<u8>, index: *mut i32) -> isize {
    let zigzag_value = DecodeUInt_usize(bytes, index);
    let result = ((zigzag_value >> 1) ^ (zigzag_value & 1).wrapping_neg()) as isize;
    result
}

pub unsafe fn DecodeEntry(
    bytes: base_Vector_d161b<u8>,
    index: *mut i32,
    entry: *mut PositionTableEntry,
    is_absolute_source: *mut bool,
) {
    // The least significant bit is used to encode is_statement.
    // The second least significant bit is used to encode is_breakable.
    // The third least significant bit is used to encode is_absolute_source.
    let tmp = DecodeUInt_i32(bytes, index);
    (*entry).code_offset = tmp >> 3;
    *is_absolute_source = (tmp & 4) != 0;
    (*entry).is_breakable = (tmp & 2) != 0;
    (*entry).is_statement = (tmp & 1) != 0;
    (*entry).source_position = DecodeInt_isize(bytes, index);
}

pub unsafe fn VectorFromByteArray(
    byte_array: internal_Tagged_c3d49<TrustedByteArray, Tagged_HeapObject>,
) -> base_Vector_d161b<u8> {
    base_Vector_d161b::<u8>::new_T_usize(
        PrimitiveArrayBase_TrustedByteArray_4388::internal_begin_61dbb(
            byte_array.op_arrow() as *mut PrimitiveArrayBase_TrustedByteArray_4388
        ),
        *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut TrustedFixedArrayBase::ulength(
            byte_array.op_arrow() as *const TrustedFixedArrayBase,
        )) as usize,
    )
}

impl SourcePositionTableBuilder {
    pub unsafe fn ctor(this: *mut Self, zone: *mut Zone, mode: SourcePositionTableBuilder_RecordingMode) {
        (*this).mode_ = mode;
        (*this).bytes_ = ZoneVector::<u8>::new(zone);
        (*this).previous_ = PositionTableEntry::new();
    }

    pub unsafe fn AddPosition(
        this: *mut Self,
        code_offset: usize,
        source_position: SourcePosition,
        is_statement: bool,
        is_breakable: bool,
    ) {
        if Self::Omit(this) {
            return;
        }
        let offset = code_offset as i32;
        Self::AddEntry(this, &PositionTableEntry::new_i32(offset, source_position.raw(), is_statement, is_breakable));
    }

    #[inline(always)]
    pub unsafe fn AddEntry(this: *mut Self, entry: *const PositionTableEntry) {
        let mut tmp = *entry;
        SubtractFromEntry(&raw mut tmp, &raw const (*this).previous_);
        let is_absolute_source = SourcePosition::FromRaw((*entry).source_position).IsExternal();
        if is_absolute_source {
            tmp.source_position = (*entry).source_position;
        }
        EncodeEntry(&raw mut (*this).bytes_, &raw const tmp, is_absolute_source);
        (*this).previous_ = *entry;
    }

    pub unsafe fn ToSourcePositionTable_Isolate(this: *mut Self, isolate: *mut Isolate) -> Handle<TrustedByteArray> {
        if ZoneVector::<u8>::empty(&raw const (*this).bytes_) {
            return Factory::empty_trusted_byte_array(Isolate::factory(isolate));
        }
        let bytes_size = ZoneVector::<u8>::size(&raw const (*this).bytes_) as u32;
        let table = FactoryBase::<Factory>::internal_NewTrustedByteArray_u32_AllocationType_a67e0(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            bytes_size,
            allocation_type::kTrusted,
        );
        MemCopy(
            PrimitiveArrayBase_TrustedByteArray_4388::internal_begin_61dbb(
                table.internal_op_arrow_const_e867b().op_arrow() as *mut PrimitiveArrayBase_TrustedByteArray_4388,
            ) as *mut rt::c_void,
            ZoneVector::<u8>::data(&raw mut (*this).bytes_) as *const rt::c_void,
            bytes_size as usize,
        );
        table
    }

    pub unsafe fn ToSourcePositionTable_LocalIsolate(
        this: *mut Self,
        isolate: *mut LocalIsolate,
    ) -> Handle<TrustedByteArray> {
        if ZoneVector::<u8>::empty(&raw const (*this).bytes_) {
            return FactoryBase::<LocalFactory>::internal_empty_trusted_byte_array_224bf(
                LocalIsolate::factory(isolate) as *mut FactoryBase<LocalFactory>,
            );
        }
        let bytes_size = ZoneVector::<u8>::size(&raw const (*this).bytes_) as u32;
        let table = FactoryBase::<LocalFactory>::internal_NewTrustedByteArray_u32_AllocationType_dcfcd(
            LocalIsolate::factory(isolate) as *mut FactoryBase<LocalFactory>,
            bytes_size,
            allocation_type::kTrusted,
        );
        MemCopy(
            PrimitiveArrayBase_TrustedByteArray_4388::internal_begin_61dbb(
                table.internal_op_arrow_const_e867b().op_arrow() as *mut PrimitiveArrayBase_TrustedByteArray_4388,
            ) as *mut rt::c_void,
            ZoneVector::<u8>::data(&raw mut (*this).bytes_) as *const rt::c_void,
            bytes_size as usize,
        );
        table
    }

    pub unsafe fn ToSourcePositionTableVector(ret: *mut UniqueArray<u8, *mut u8>, this: *mut Self) {
        if ZoneVector::<u8>::empty(&raw const (*this).bytes_) {
            *ret = UniqueArray::<u8, *mut u8>::base_new_491a7();
            return;
        }
        UniqueCopyOf_ZoneVector_u8(ret, &raw const (*this).bytes_);
        let _table = rt::guard(ret);
        core::mem::forget(_table);
    }
}

impl SourcePositionTableIterator {
    /// Initializes the source position interator with the first valid bytecode.
    /// Also sets the FunctionEntry SourcePosition if it exists.
    pub unsafe fn Initialize(this: *mut Self) {
        Self::Advance(this);
        if (*this).function_entry_filter_ == Self::kSkipFunctionEntry
            && (*this).current_.code_offset == kFunctionEntryBytecodeOffset
            && !Self::done(this)
        {
            Self::Advance(this);
        }
    }

    /// Non-handlified iterator does not need a handle scope, but it disallows
    /// allocation during its lifetime. This is useful if there is no handle
    /// scope around.
    pub unsafe fn ctor_Tagged_TrustedByteArray(
        this: *mut Self,
        byte_array: internal_Tagged_c3d49<TrustedByteArray, Tagged_HeapObject>,
        iteration_filter: SourcePositionTableIterator_IterationFilter,
        function_entry_filter: SourcePositionTableIterator_FunctionEntryFilter,
    ) {
        (*this).raw_table_ = VectorFromByteArray(byte_array);
        (*this).table_ = Handle::<TrustedByteArray>::new();
        (*this).index_ = 0;
        (*this).current_ = PositionTableEntry::new();
        (*this).iteration_filter_ = iteration_filter;
        (*this).function_entry_filter_ = function_entry_filter;
        Self::Initialize(this);
    }

    // We expose three flavours of the iterator, depending on the argument passed
    // to the constructor:

    /// Handlified iterator allows allocation, but it needs a handle (and thus
    /// a handle scope). This is the preferred version.
    pub unsafe fn ctor_Handle_TrustedByteArray(
        this: *mut Self,
        byte_array: Handle<TrustedByteArray>,
        iteration_filter: SourcePositionTableIterator_IterationFilter,
        function_entry_filter: SourcePositionTableIterator_FunctionEntryFilter,
    ) {
        (*this).raw_table_ = base_Vector_d161b::<u8>::new();
        (*this).table_ = byte_array;
        (*this).index_ = 0;
        (*this).current_ = PositionTableEntry::new();
        (*this).iteration_filter_ = iteration_filter;
        (*this).function_entry_filter_ = function_entry_filter;
        Self::Initialize(this);
    }

    /// Handle-safe iterator based on an a vector located outside the garbage
    /// collected heap, allows allocation during its lifetime.
    pub unsafe fn ctor(
        this: *mut Self,
        bytes: base_Vector_d161b<u8>,
        iteration_filter: SourcePositionTableIterator_IterationFilter,
        function_entry_filter: SourcePositionTableIterator_FunctionEntryFilter,
    ) {
        (*this).raw_table_ = bytes;
        (*this).table_ = Handle::<TrustedByteArray>::new();
        (*this).index_ = 0;
        (*this).current_ = PositionTableEntry::new();
        (*this).iteration_filter_ = iteration_filter;
        (*this).function_entry_filter_ = function_entry_filter;
        Self::Initialize(this);
    }

    pub unsafe fn Advance(this: *mut Self) {
        let bytes: base_Vector_d161b<u8> = if (*this).table_.base.is_null() {
            (*this).raw_table_
        } else {
            VectorFromByteArray((*this).table_.internal_op_deref_const_a21ff())
        };
        let mut filter_satisfied = false;
        while !Self::done(this) && !filter_satisfied {
            if (*this).index_ >= bytes.length() {
                (*this).index_ = Self::kDone;
            } else {
                let mut tmp = PositionTableEntry::new();
                let mut is_absolute_source = false;
                DecodeEntry(bytes, &raw mut (*this).index_, &raw mut tmp, &raw mut is_absolute_source);
                if is_absolute_source {
                    (*this).current_.source_position = tmp.source_position;
                    (*this).current_.code_offset = (*this).current_.code_offset.wrapping_add(tmp.code_offset);
                    (*this).current_.is_statement = tmp.is_statement;
                    (*this).current_.is_breakable = tmp.is_breakable;
                } else {
                    AddAndSetEntry(&raw mut (*this).current_, &raw const tmp);
                }
                let p = Self::source_position(this);
                filter_satisfied = (*this).iteration_filter_ == Self::kAll
                    || ((*this).iteration_filter_ == Self::kJavaScriptOnly && p.IsJavaScript())
                    || ((*this).iteration_filter_ == Self::kExternalOnly && p.IsExternal());
            }
        }
    }
}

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
    pub unsafe fn op_assign(this: *mut Self, p1: *const Self) -> *mut Self {
        (*this).source_position = (*p1).source_position;
        (*this).code_offset = (*p1).code_offset;
        (*this).is_statement = (*p1).is_statement;
        (*this).is_breakable = (*p1).is_breakable;
        this
    }

    #[inline]
    pub unsafe fn new() -> Self {
        Self { source_position: 0, code_offset: kFunctionEntryBytecodeOffset, is_statement: false, is_breakable: true }
    }

    #[inline]
    pub unsafe fn new_i32(offset: i32, source: isize, statement: bool, breakable: bool) -> Self {
        Self { source_position: source, code_offset: offset, is_statement: statement, is_breakable: breakable }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SourcePositionTableBuilder {
    pub mode_: SourcePositionTableBuilder_RecordingMode,
    pub bytes_: ZoneVector<u8>,
    /// Previously written entry, to compute delta.
    pub previous_: PositionTableEntry,
}

pub type SourcePositionTableBuilder_RecordingMode = u32;
impl SourcePositionTableBuilder {
    /// Indicates that source positions are never to be generated. (Resulting in
    /// an empty table).
    pub const OMIT_SOURCE_POSITIONS: SourcePositionTableBuilder_RecordingMode = 0;
    /// Indicates that source positions are not currently required, but may be
    /// generated later.
    pub const LAZY_SOURCE_POSITIONS: SourcePositionTableBuilder_RecordingMode = 1;
    /// Indicates that source positions should be immediately generated.
    pub const RECORD_SOURCE_POSITIONS: SourcePositionTableBuilder_RecordingMode = 2;

    #[inline]
    pub unsafe fn Omit(this: *const Self) -> bool { (*this).mode_ != Self::RECORD_SOURCE_POSITIONS }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SourcePositionTableIterator {
    pub raw_table_: base_Vector_d161b<u8>,
    pub table_: Handle<TrustedByteArray>,
    pub index_: i32,
    pub current_: PositionTableEntry,
    pub iteration_filter_: SourcePositionTableIterator_IterationFilter,
    pub function_entry_filter_: SourcePositionTableIterator_FunctionEntryFilter,
}

/// Filter that applies when advancing the iterator. If the filter isn't
/// satisfied, we advance the iterator again.
pub type SourcePositionTableIterator_IterationFilter = u32;
impl SourcePositionTableIterator {
    pub const kJavaScriptOnly: SourcePositionTableIterator_IterationFilter = 0;
    pub const kExternalOnly: SourcePositionTableIterator_IterationFilter = 1;
    pub const kAll: SourcePositionTableIterator_IterationFilter = 2;
}

/// Filter that applies only to the first entry of the source position table.
/// If it is kSkipFunctionEntry, it will skip the FunctionEntry entry if it
/// exists.
pub type SourcePositionTableIterator_FunctionEntryFilter = u32;
impl SourcePositionTableIterator {
    pub const kSkipFunctionEntry: SourcePositionTableIterator_FunctionEntryFilter = 0;
    pub const kDontSkipFunctionEntry: SourcePositionTableIterator_FunctionEntryFilter = 1;
}

/// Used for saving/restoring the iterator.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SourcePositionTableIterator_IndexAndPositionState {
    pub index_: i32,
    pub position_: PositionTableEntry,
    pub iteration_filter_: SourcePositionTableIterator_IterationFilter,
    pub function_entry_filter_: SourcePositionTableIterator_FunctionEntryFilter,
}

impl SourcePositionTableIterator {
    #[inline]
    pub unsafe fn code_offset(this: *const Self) -> i32 { (*this).current_.code_offset }

    #[inline]
    pub unsafe fn source_position(this: *const Self) -> SourcePosition {
        SourcePosition::FromRaw((*this).current_.source_position)
    }

    #[inline]
    pub unsafe fn is_statement(this: *const Self) -> bool { (*this).current_.is_statement }

    #[inline]
    pub unsafe fn is_breakable(this: *const Self) -> bool { (*this).current_.is_breakable }

    #[inline]
    pub unsafe fn done(this: *const Self) -> bool { (*this).index_ == Self::kDone }

    #[inline]
    pub unsafe fn GetState(this: *const Self) -> SourcePositionTableIterator_IndexAndPositionState {
        SourcePositionTableIterator_IndexAndPositionState {
            index_: (*this).index_,
            position_: (*this).current_,
            iteration_filter_: (*this).iteration_filter_,
            function_entry_filter_: (*this).function_entry_filter_,
        }
    }

    #[inline]
    pub unsafe fn RestoreState(this: *mut Self, saved_state: *const SourcePositionTableIterator_IndexAndPositionState) {
        (*this).index_ = (*saved_state).index_;
        (*this).current_ = (*saved_state).position_;
        (*this).iteration_filter_ = (*saved_state).iteration_filter_;
        (*this).function_entry_filter_ = (*saved_state).function_entry_filter_;
    }

    pub const kDone: i32 = -1;
}
