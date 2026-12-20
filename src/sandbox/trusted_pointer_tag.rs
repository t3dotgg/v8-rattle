// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/sandbox/trusted-pointer-tag.h

use crate::src::base::bits::IsPowerOfTwo_i32;
use crate::src::base::logging::V8_Fatal;
use crate::src::base::strong_alias::SharedFlag;
use crate::src::copies::base::bits::IsPowerOfTwo_TrustedPointerTag;
use crate::src::copies::include::v8_internal::TrustedPointerTagRange;
use crate::src::objects::instance_type::{
    ATOM_REG_EXP_DATA_TYPE, BYTECODE_ARRAY_TYPE, CODE_TYPE, DEBUG_INFO_TYPE, INTERPRETER_DATA_TYPE,
    IR_REG_EXP_DATA_TYPE, InstanceType, UNCOMPILED_DATA_WITHOUT_PREPARSE_DATA_TYPE,
    UNCOMPILED_DATA_WITHOUT_PREPARSE_DATA_WITH_JOB_TYPE, UNCOMPILED_DATA_WITH_PREPARSE_DATA_AND_JOB_TYPE,
    UNCOMPILED_DATA_WITH_PREPARSE_DATA_TYPE, WASM_CAPI_FUNCTION_DATA_TYPE, WASM_DISPATCH_TABLE_TYPE,
    WASM_EXPORTED_FUNCTION_DATA_TYPE, WASM_FUNCTION_DATA_TYPE, WASM_INTERNAL_FUNCTION_TYPE, WASM_SUSPENDER_OBJECT_TYPE,
    WASM_TRUSTED_INSTANCE_DATA_TYPE,
};

pub const kTrustedPointerTableTagMask: usize = 0xfe00_0000_0000_0000;

pub const kTrustedPointerTableMarkBit: usize = 0x0100_0000_0000_0000;

pub const kTrustedPointerTablePayloadMask: usize = 0x00ff_ffff_ffff_ffff;

pub const kTrustedPointerTableTagShift: usize = 57;

pub const kTrustedPointerTablePayloadShift: usize = 0;

// The tag is limited to 7 bits since it needs to fit together with a marking
// bit into the unused parts of a pointer on x64 (see the layout above).
pub type TrustedPointerTag = u16;
pub const kTrustedPointerNullTag: TrustedPointerTag = 0;
pub const kFirstSharedTrustedPointerTag: TrustedPointerTag = 1;
pub const kSharedWasmTrustedInstanceDataTrustedPointerTag: TrustedPointerTag = kFirstSharedTrustedPointerTag;
pub const kSharedWasmDispatchTableTrustedPointerTag: TrustedPointerTag = 2;
pub const kLastSharedTrustedPointerTag: TrustedPointerTag = kSharedWasmDispatchTableTrustedPointerTag;
pub const kFirstPerIsolateTrustedPointerTag: TrustedPointerTag = 3;
pub const kWasmInternalFunctionTrustedPointerTag: TrustedPointerTag = kFirstPerIsolateTrustedPointerTag;
pub const kWasmTrustedInstanceDataTrustedPointerTag: TrustedPointerTag = 4;
pub const kWasmDispatchTableTrustedPointerTag: TrustedPointerTag = 5;
pub const kWasmSuspenderTrustedPointerTag: TrustedPointerTag = 6;
pub const kRegExpDataTrustedPointerTag: TrustedPointerTag = 7;
pub const kFirstSFITrustedDataTag: TrustedPointerTag = 8;
pub const kWasmExportedFunctionDataTrustedPointerTag: TrustedPointerTag = kFirstSFITrustedDataTag;
pub const kWasmCapiFunctionDataTrustedPointerTag: TrustedPointerTag = 9;
pub const kInterpreterDataTrustedPointerTag: TrustedPointerTag = 10;
pub const kUncompiledDataTrustedPointerTag: TrustedPointerTag = 11;
pub const kBytecodeArrayTrustedPointerTag: TrustedPointerTag = 12;
pub const kCodeTrustedPointerTag: TrustedPointerTag = 13;
pub const kLastSFITrustedDataTag: TrustedPointerTag = kCodeTrustedPointerTag;
pub const kDebugInfoTrustedPointerTag: TrustedPointerTag = 14;
pub const kLastPerIsolateTrustedPointerTag: TrustedPointerTag = kDebugInfoTrustedPointerTag;
pub const kLastTrustedPointerFastTag: TrustedPointerTag = 0x0f;
pub const kUnpublishedTrustedPointerTag: TrustedPointerTag = 0x7c;
pub const kTrustedPointerZappedEntryTag: TrustedPointerTag = 0x7d;
pub const kTrustedPointerEvacuationEntryTag: TrustedPointerTag = 0x7e;
pub const kTrustedPointerFreeEntryTag: TrustedPointerTag = 0x7f;
pub const kLastTrustedPointerTag: TrustedPointerTag = 0x7f;

#[inline(always)]
pub unsafe fn IsFastTrustedPointerTag(tag: TrustedPointerTag) -> bool { IsPowerOfTwo_TrustedPointerTag(tag) }

#[inline(always)]
pub unsafe fn IsFastTrustedPointerTagRange(tag_range: TrustedPointerTagRange) -> bool {
    // A tag range is "fast" (i.e. can be untagged via a single mask) if either:
    // 1. It contains a single tag which is "fast" (a power of two).
    // 2. It starts at 1 and ends at a power-of-two minus one.
    //
    // In both cases, the tag bits can be masked off with a single AND operation.
    // If the tag is not within the range, the resulting pointer will have at
    // least one bit set in the tag area and will therefore be non-canonical,
    // which is guaranteed to crash on use.
    if tag_range.Size() == 1 {
        IsFastTrustedPointerTag(tag_range.first)
    } else {
        let first = tag_range.first;
        let last = tag_range.last;
        first == 1 && IsPowerOfTwo_i32((last as i32).wrapping_add(1))
    }
}

#[inline(always)]
pub unsafe fn ComputeUntaggingMaskForFastTrustedPointerTag(tag_range: TrustedPointerTagRange) -> usize {
    !((tag_range.last as usize).wrapping_shl(kTrustedPointerTableTagShift as u32) | kTrustedPointerTableMarkBit)
}

pub const kAllSharedTrustedPointerTags: TrustedPointerTagRange = TrustedPointerTagRange { first: 1, last: 2 };

pub const kAllTrustedPointerTags: TrustedPointerTagRange =
    TrustedPointerTagRange { first: 1, last: kLastTrustedPointerFastTag };

pub const kAllTrustedPointerTagsIncludingUnpublished: TrustedPointerTagRange =
    TrustedPointerTagRange { first: 1, last: kUnpublishedTrustedPointerTag };

pub const kWasmFunctionDataTrustedPointerTagRange: TrustedPointerTagRange =
    TrustedPointerTagRange { first: 8, last: kWasmCapiFunctionDataTrustedPointerTag };

pub const kSFITrustedDataTrustedPointerRange: TrustedPointerTagRange = TrustedPointerTagRange { first: 8, last: 13 };

#[inline(always)]
pub unsafe fn IsSharedTrustedPointerType(tag_range: TrustedPointerTagRange) -> bool {
    kAllSharedTrustedPointerTags.Contains_TrustedPointerTagRange(tag_range)
}

#[inline(always)]
pub unsafe fn IsValidTrustedPointerTag(tag: TrustedPointerTag) -> bool { kAllTrustedPointerTags.Contains(tag) }

#[inline(always)]
pub unsafe fn IsTrustedSpaceMigrationInProgressForObjectsWithTag(tag: TrustedPointerTag) -> bool { false }

#[inline(always)]
pub unsafe fn ExternalPointerCanBeEmpty(tag_range: TrustedPointerTagRange) -> bool { false }

#[inline(always)]
pub unsafe fn TrustedPointerTagFromInstanceType(instance_type: InstanceType, shared: SharedFlag) -> TrustedPointerTag {
    match instance_type {
        CODE_TYPE => kCodeTrustedPointerTag,
        BYTECODE_ARRAY_TYPE => kBytecodeArrayTrustedPointerTag,
        INTERPRETER_DATA_TYPE => kInterpreterDataTrustedPointerTag,
        DEBUG_INFO_TYPE => kDebugInfoTrustedPointerTag,
        UNCOMPILED_DATA_WITHOUT_PREPARSE_DATA_TYPE
        | UNCOMPILED_DATA_WITH_PREPARSE_DATA_TYPE
        | UNCOMPILED_DATA_WITHOUT_PREPARSE_DATA_WITH_JOB_TYPE
        | UNCOMPILED_DATA_WITH_PREPARSE_DATA_AND_JOB_TYPE => {
            // TODO(saelo): Consider adding support for inheritance hierarchies in
            // our tag checking mechanism.
            kUncompiledDataTrustedPointerTag
        }
        ATOM_REG_EXP_DATA_TYPE | IR_REG_EXP_DATA_TYPE => {
            // TODO(saelo): Consider adding support for inheritance hierarchies in
            // our tag checking mechanism.
            kRegExpDataTrustedPointerTag
        }
        WASM_DISPATCH_TABLE_TYPE => {
            if *SharedFlag::to_bool_ref(&raw const shared) {
                kSharedWasmDispatchTableTrustedPointerTag
            } else {
                kWasmDispatchTableTrustedPointerTag
            }
        }
        WASM_TRUSTED_INSTANCE_DATA_TYPE => {
            if *SharedFlag::to_bool_ref(&raw const shared) {
                kSharedWasmTrustedInstanceDataTrustedPointerTag
            } else {
                kWasmTrustedInstanceDataTrustedPointerTag
            }
        }
        WASM_INTERNAL_FUNCTION_TYPE => kWasmInternalFunctionTrustedPointerTag,
        WASM_SUSPENDER_OBJECT_TYPE => kWasmSuspenderTrustedPointerTag,
        WASM_FUNCTION_DATA_TYPE => rt::fatal!(V8_Fatal, c"unreachable code"),
        WASM_EXPORTED_FUNCTION_DATA_TYPE => kWasmExportedFunctionDataTrustedPointerTag,
        WASM_CAPI_FUNCTION_DATA_TYPE => kWasmCapiFunctionDataTrustedPointerTag,
        _ => rt::fatal!(V8_Fatal, c"unreachable code"),
    }
}
