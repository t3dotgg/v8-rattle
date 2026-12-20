// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/sandbox/trusted-pointer-tag.h

use crate::instance_types;
use crate::include::v8_internal::TagRange;
use crate::opaque::SharedFlagTag;
use crate::src::base::bits::IsPowerOfTwo_i32;
use crate::src::base::logging::V8_Fatal;
use crate::src::base::strong_alias::StrongAlias;
use crate::src::copies::base::bits::IsPowerOfTwo_TrustedPointerTag;
use crate::src::objects::instance_type::InstanceType;

// Defines the list of valid trusted pointer tags.
//
// When accessing a trusted pointer, a TrustedPointerTag must be
// provided which indicates the expected instance type of the pointed-to
// object. When the sandbox is enabled, this tag is used to ensure type-safe
// access to objects referenced via trusted pointers: if the provided tag
// doesn't match the tag of the object in the trusted pointer table, an
// inaccessible pointer will be returned.
//
// A trusted pointer table entry has the following layout:
//
// On x64, the payload must be able to hold 57-bit addresses (LA57):
//
// +-----------+----------+----------------+
// | 7-bit tag | mark bit | 56-bit payload |
// +-----------+----------+----------------+
//
// On the other 64-bit architectures (e.g. Arm64), addresses are at most 48
// bits wide. The tag field is 15 bits wide there, but as tags are limited to
// 7 bits, its top 8 bits are currently unused and left for TBI/MTE:
//
// +---------------+-----------+----------+----------------+
// | 8 unused bits | 7-bit tag | mark bit | 48-bit payload |
// +---------------+-----------+----------+----------------+
//
// This format ensures that both the tag and the payload can be extracted
// efficiently, and thereby helps keep the performance overhead low.

pub const kTrustedPointerTableTagMask: usize = 0xfe00_0000_0000_0000;

pub const kTrustedPointerTableMarkBit: usize = 0x0100_0000_0000_0000;

pub const kTrustedPointerTablePayloadMask: usize = 0x00ff_ffff_ffff_ffff;

pub const kTrustedPointerTableTagShift: usize = 57;

pub const kTrustedPointerTablePayloadShift: usize = 0;

/// The tag is limited to 7 bits since it needs to fit together with a marking
/// bit into the unused parts of a pointer on x64 (see the layout above).
pub type TrustedPointerTag = u16;
pub const kTrustedPointerNullTag: TrustedPointerTag = 0;
/// Shared trusted pointers are owned by the shared Isolate and stored in the
/// shared trusted pointer table associated with that Isolate.
pub const kFirstSharedTrustedPointerTag: TrustedPointerTag = 1;
pub const kSharedWasmTrustedInstanceDataTrustedPointerTag: TrustedPointerTag = kFirstSharedTrustedPointerTag;
pub const kSharedWasmDispatchTableTrustedPointerTag: TrustedPointerTag =
    kSharedWasmTrustedInstanceDataTrustedPointerTag + 1;
pub const kLastSharedTrustedPointerTag: TrustedPointerTag = kSharedWasmDispatchTableTrustedPointerTag;
/// Trusted pointers using these tags are kept in a per-Isolate trusted
/// pointer table and can only be accessed when this Isolate is active.
pub const kFirstPerIsolateTrustedPointerTag: TrustedPointerTag = kLastSharedTrustedPointerTag + 1;
pub const kWasmInternalFunctionTrustedPointerTag: TrustedPointerTag = kFirstPerIsolateTrustedPointerTag;
/// Untagging performance matters for this tag, so it should be "fast".
/// 4
pub const kWasmTrustedInstanceDataTrustedPointerTag: TrustedPointerTag = kWasmInternalFunctionTrustedPointerTag + 1;
pub const kWasmDispatchTableTrustedPointerTag: TrustedPointerTag = kWasmTrustedInstanceDataTrustedPointerTag + 1;
pub const kWasmSuspenderTrustedPointerTag: TrustedPointerTag = kWasmDispatchTableTrustedPointerTag + 1;
pub const kRegExpDataTrustedPointerTag: TrustedPointerTag = kWasmSuspenderTrustedPointerTag + 1;
pub const kFirstSFITrustedDataTag: TrustedPointerTag = kRegExpDataTrustedPointerTag + 1;
/// Untagging performance matters for this tag, so it should be "fast".
/// 8
pub const kWasmExportedFunctionDataTrustedPointerTag: TrustedPointerTag = kFirstSFITrustedDataTag;
pub const kWasmCapiFunctionDataTrustedPointerTag: TrustedPointerTag = kWasmExportedFunctionDataTrustedPointerTag + 1;
pub const kInterpreterDataTrustedPointerTag: TrustedPointerTag = kWasmCapiFunctionDataTrustedPointerTag + 1;
pub const kUncompiledDataTrustedPointerTag: TrustedPointerTag = kInterpreterDataTrustedPointerTag + 1;
pub const kBytecodeArrayTrustedPointerTag: TrustedPointerTag = kUncompiledDataTrustedPointerTag + 1;
/// All code pointers share the same tag (pointing to Code objects). Their
/// instruction stream start is guarded by another tag (CodeEntrypointTag).
pub const kCodeTrustedPointerTag: TrustedPointerTag = kBytecodeArrayTrustedPointerTag + 1;
pub const kLastSFITrustedDataTag: TrustedPointerTag = kCodeTrustedPointerTag;
pub const kDebugInfoTrustedPointerTag: TrustedPointerTag = kLastSFITrustedDataTag + 1;
pub const kLastPerIsolateTrustedPointerTag: TrustedPointerTag = kDebugInfoTrustedPointerTag;
/// The maximum tag in kAllTrustedPointerTags. Padded to a (pow2-1) to enable
/// fast, single-instruction bitwise untagging (see
/// IsFastTrustedPointerTagRange).
pub const kLastTrustedPointerFastTag: TrustedPointerTag = 0x0f;
// Special tags.
//
// Currently we only use 7 bits (plus one marking bit), which is all that is
// available on x64. On the other architectures we have spare bits in the
// pointers if we ever need them (e.g. for something like MTE).
//

/// A special tag for objects that should not (yet) be exposed to the sandbox.
///
/// There are basically two ways to use this:
///
/// 1. If the initialization of a group of related objects fails, and the
///    individual objects aren't in a consistent state afterwards, then they
///    can all be unpublished through a TrustedPointerPublishingScope.
///
/// 2. If certain types of objects need to be validated before being
///    accessible from within the sandbox (for example, bytecode arrays), then
///    these objects can first be created in an unpublished state and then
///    only be published after successful validation.
pub const kUnpublishedTrustedPointerTag: TrustedPointerTag = 0x7c;
/// Tag for zapped entries in the trusted pointer table.
pub const kTrustedPointerZappedEntryTag: TrustedPointerTag = 0x7d;
/// Not currently used for the trusted pointer table.
pub const kTrustedPointerEvacuationEntryTag: TrustedPointerTag = 0x7e;
/// Tag for free entries in the trusted pointer table.
pub const kTrustedPointerFreeEntryTag: TrustedPointerTag = 0x7f;
pub const kLastTrustedPointerTag: TrustedPointerTag = 0x7f;

// All tags must fit into the 7 tag bits of an x64 trusted pointer table entry.
const _: () = assert!(kLastTrustedPointerTag as i32 <= 0x7f);

/// "Fast" tags are those that are powers of two. In that case, we can simply
/// mask out the tag bit (and the marking bit) from the payload to untag the
/// pointer. If the tags don't match, we'll be left with a non-canonical pointer
/// which is guaranteed to crash on use. This is slightly more efficient than
/// the generic tag-extract-and-compare approach.
#[inline(always)]
pub unsafe fn IsFastTrustedPointerTag(tag: TrustedPointerTag) -> bool { IsPowerOfTwo_TrustedPointerTag(tag) }

/// Tag ranges are "fast" if they can be untagged with a single AND operation.
#[inline(always)]
pub unsafe fn IsFastTrustedPointerTagRange(tag_range: TagRange) -> bool {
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
        first == 1 && IsPowerOfTwo_i32(last as i32 + 1)
    }
}

#[inline(always)]
pub unsafe fn ComputeUntaggingMaskForFastTrustedPointerTag(tag_range: TagRange) -> usize {
    !(((tag_range.last as usize) << kTrustedPointerTableTagShift) | kTrustedPointerTableMarkBit)
}

pub const kAllSharedTrustedPointerTags: TagRange =
    TagRange { first: kFirstSharedTrustedPointerTag, last: kLastSharedTrustedPointerTag };

pub const kAllTrustedPointerTags: TagRange =
    TagRange { first: kFirstSharedTrustedPointerTag, last: kLastTrustedPointerFastTag };

pub const kAllTrustedPointerTagsIncludingUnpublished: TagRange =
    TagRange { first: kFirstSharedTrustedPointerTag, last: kUnpublishedTrustedPointerTag };

pub const kWasmFunctionDataTrustedPointerTagRange: TagRange =
    TagRange { first: kWasmExportedFunctionDataTrustedPointerTag, last: kWasmCapiFunctionDataTrustedPointerTag };

pub const kSFITrustedDataTrustedPointerRange: TagRange =
    TagRange { first: kFirstSFITrustedDataTag, last: kLastSFITrustedDataTag };

#[inline(always)]
pub unsafe fn IsSharedTrustedPointerType(tag_range: TagRange) -> bool {
    kAllSharedTrustedPointerTags.internal_Contains_T_const_78c23(tag_range)
}

#[inline(always)]
pub unsafe fn IsValidTrustedPointerTag(tag: TrustedPointerTag) -> bool {
    kAllTrustedPointerTags.internal_Contains_T_const_a3e8b(tag)
}

/// Migrating objects into trusted space is typically performed in multiple
/// steps, where all references to the object from inside the sandbox are first
/// changed to trusted pointers before actually moving the object out of the
/// sandbox. As we have CHECKs that trusted pointer table entries point outside
/// of the sandbox, we need this helper function to disable that CHECK for
/// objects that are in the process of being migrated into trusted space.
#[inline(always)]
pub unsafe fn IsTrustedSpaceMigrationInProgressForObjectsWithTag(tag: TrustedPointerTag) -> bool { false }

/// TODO(saelo): Refactor TaggedPayload to not require this workaround.
#[inline(always)]
pub unsafe fn ExternalPointerCanBeEmpty(tag_range: TagRange) -> bool { false }

#[inline(always)]
pub unsafe fn TrustedPointerTagFromInstanceType(
    instance_type: InstanceType,
    shared: StrongAlias<SharedFlagTag, bool>,
) -> TrustedPointerTag {
    match instance_type {
        instance_types::CODE_TYPE => kCodeTrustedPointerTag,
        instance_types::BYTECODE_ARRAY_TYPE => kBytecodeArrayTrustedPointerTag,
        instance_types::INTERPRETER_DATA_TYPE => kInterpreterDataTrustedPointerTag,
        instance_types::DEBUG_INFO_TYPE => kDebugInfoTrustedPointerTag,
        instance_types::UNCOMPILED_DATA_WITHOUT_PREPARSE_DATA_TYPE
        | instance_types::UNCOMPILED_DATA_WITH_PREPARSE_DATA_TYPE
        | instance_types::UNCOMPILED_DATA_WITHOUT_PREPARSE_DATA_WITH_JOB_TYPE
        | instance_types::UNCOMPILED_DATA_WITH_PREPARSE_DATA_AND_JOB_TYPE => {
            // TODO(saelo): Consider adding support for inheritance hierarchies in
            // our tag checking mechanism.
            kUncompiledDataTrustedPointerTag
        }
        instance_types::ATOM_REG_EXP_DATA_TYPE | instance_types::IR_REG_EXP_DATA_TYPE => {
            // TODO(saelo): Consider adding support for inheritance hierarchies in
            // our tag checking mechanism.
            kRegExpDataTrustedPointerTag
        }
        instance_types::WASM_DISPATCH_TABLE_TYPE => {
            if *StrongAlias::<SharedFlagTag, bool>::to_bool_ref(&raw const shared) {
                kSharedWasmDispatchTableTrustedPointerTag
            } else {
                kWasmDispatchTableTrustedPointerTag
            }
        }
        instance_types::WASM_TRUSTED_INSTANCE_DATA_TYPE => {
            if *StrongAlias::<SharedFlagTag, bool>::to_bool_ref(&raw const shared) {
                kSharedWasmTrustedInstanceDataTrustedPointerTag
            } else {
                kWasmTrustedInstanceDataTrustedPointerTag
            }
        }
        instance_types::WASM_INTERNAL_FUNCTION_TYPE => kWasmInternalFunctionTrustedPointerTag,
        instance_types::WASM_SUSPENDER_OBJECT_TYPE => kWasmSuspenderTrustedPointerTag,
        instance_types::WASM_FUNCTION_DATA_TYPE => {
            // WasmFunctionData is effectively an abstract base class, so we shouldn't
            // have instances of this type.
            rt::fatal!(V8_Fatal, c"unreachable code")
        }
        instance_types::WASM_EXPORTED_FUNCTION_DATA_TYPE => kWasmExportedFunctionDataTrustedPointerTag,
        instance_types::WASM_CAPI_FUNCTION_DATA_TYPE => kWasmCapiFunctionDataTrustedPointerTag,
        _ => rt::fatal!(V8_Fatal, c"unreachable code"),
    }
}
