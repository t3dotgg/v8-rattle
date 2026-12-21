// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/sandbox/trusted-pointer-tag.h

use crate::instance_types;
use crate::include::v8_internal::CppHeapPointerTagRange;
use crate::src::base::bits::is_power_of_two_i32;
use crate::src::base::logging::unreachable;
use crate::src::base::strong_alias::SharedFlag;
use crate::src::copies::base::bits::is_power_of_two_trusted_pointer_tag;
use crate::src::objects::instance_type::InstanceType;
use rt::{Place as _, Text as _};
#[cfg(not(feature = "libv8.so"))]
use rt::Ptr;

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

pub const TRUSTED_POINTER_TABLE_TAG_MASK: usize = 0xfe00_0000_0000_0000;

pub const TRUSTED_POINTER_TABLE_MARK_BIT: usize = 0x0100_0000_0000_0000;

pub const TRUSTED_POINTER_TABLE_PAYLOAD_MASK: usize = 0x00ff_ffff_ffff_ffff;

pub const TRUSTED_POINTER_TABLE_TAG_SHIFT: usize = 57;

pub const TRUSTED_POINTER_TABLE_PAYLOAD_SHIFT: usize = 0;

/// The tag is limited to 7 bits since it needs to fit together with a marking
/// bit into the unused parts of a pointer on x64 (see the layout above).
pub type TrustedPointerTag = u16;
pub const TRUSTED_POINTER_NULL_TAG: TrustedPointerTag = 0;
/// Shared trusted pointers are owned by the shared Isolate and stored in the
/// shared trusted pointer table associated with that Isolate.
pub const FIRST_SHARED_TRUSTED_POINTER_TAG: TrustedPointerTag = 1;
pub const SHARED_WASM_TRUSTED_INSTANCE_DATA_TRUSTED_POINTER_TAG: TrustedPointerTag = FIRST_SHARED_TRUSTED_POINTER_TAG;
pub const SHARED_WASM_DISPATCH_TABLE_TRUSTED_POINTER_TAG: TrustedPointerTag =
    SHARED_WASM_TRUSTED_INSTANCE_DATA_TRUSTED_POINTER_TAG + 1;
pub const LAST_SHARED_TRUSTED_POINTER_TAG: TrustedPointerTag = SHARED_WASM_DISPATCH_TABLE_TRUSTED_POINTER_TAG;
/// Trusted pointers using these tags are kept in a per-Isolate trusted
/// pointer table and can only be accessed when this Isolate is active.
pub const FIRST_PER_ISOLATE_TRUSTED_POINTER_TAG: TrustedPointerTag = LAST_SHARED_TRUSTED_POINTER_TAG + 1;
pub const WASM_INTERNAL_FUNCTION_TRUSTED_POINTER_TAG: TrustedPointerTag = FIRST_PER_ISOLATE_TRUSTED_POINTER_TAG;
/// Untagging performance matters for this tag, so it should be "fast".
/// 4
pub const WASM_TRUSTED_INSTANCE_DATA_TRUSTED_POINTER_TAG: TrustedPointerTag =
    WASM_INTERNAL_FUNCTION_TRUSTED_POINTER_TAG + 1;
pub const WASM_DISPATCH_TABLE_TRUSTED_POINTER_TAG: TrustedPointerTag =
    WASM_TRUSTED_INSTANCE_DATA_TRUSTED_POINTER_TAG + 1;
pub const WASM_SUSPENDER_TRUSTED_POINTER_TAG: TrustedPointerTag = WASM_DISPATCH_TABLE_TRUSTED_POINTER_TAG + 1;
pub const FIRST_SFI_TRUSTED_DATA_TAG: TrustedPointerTag = 8;
/// Untagging performance matters for this tag, so it should be "fast".
/// 8
pub const WASM_EXPORTED_FUNCTION_DATA_TRUSTED_POINTER_TAG: TrustedPointerTag = FIRST_SFI_TRUSTED_DATA_TAG;
pub const WASM_CAPI_FUNCTION_DATA_TRUSTED_POINTER_TAG: TrustedPointerTag =
    WASM_EXPORTED_FUNCTION_DATA_TRUSTED_POINTER_TAG + 1;
pub const INTERPRETER_DATA_TRUSTED_POINTER_TAG: TrustedPointerTag = WASM_CAPI_FUNCTION_DATA_TRUSTED_POINTER_TAG + 1;
pub const UNCOMPILED_DATA_TRUSTED_POINTER_TAG: TrustedPointerTag = INTERPRETER_DATA_TRUSTED_POINTER_TAG + 1;
pub const BYTECODE_ARRAY_TRUSTED_POINTER_TAG: TrustedPointerTag = UNCOMPILED_DATA_TRUSTED_POINTER_TAG + 1;
/// All code pointers share the same tag (pointing to Code objects). Their
/// instruction stream start is guarded by another tag (CodeEntrypointTag).
pub const CODE_TRUSTED_POINTER_TAG: TrustedPointerTag = BYTECODE_ARRAY_TRUSTED_POINTER_TAG + 1;
pub const LAST_SFI_TRUSTED_DATA_TAG: TrustedPointerTag = CODE_TRUSTED_POINTER_TAG;
pub const DEBUG_INFO_TRUSTED_POINTER_TAG: TrustedPointerTag = LAST_SFI_TRUSTED_DATA_TAG + 1;
/// Untagging performance matters for this tag, so it should be "fast".
pub const REGEXP_DATA_TRUSTED_POINTER_TAG: TrustedPointerTag = 16;
pub const LAST_PER_ISOLATE_TRUSTED_POINTER_TAG: TrustedPointerTag = REGEXP_DATA_TRUSTED_POINTER_TAG;
/// The maximum tag in ALL_TRUSTED_POINTER_TAGS. Padded to a (pow2-1) to enable
/// fast, single-instruction bitwise untagging (see
/// is_fast_trusted_pointer_tag_range).
pub const LAST_TRUSTED_POINTER_FAST_TAG: TrustedPointerTag = 0x1f;
// Special tags.
//
// Currently we only use 7 bits (plus one marking bit), which is all that is
// available on x64. On the other architectures we have spare bits in the
// pointers if we ever need them (e.g. for something like MTE).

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
pub const UNPUBLISHED_TRUSTED_POINTER_TAG: TrustedPointerTag = 0x7c;
/// Tag for zapped entries in the trusted pointer table.
pub const TRUSTED_POINTER_ZAPPED_ENTRY_TAG: TrustedPointerTag = 0x7d;
/// Not currently used for the trusted pointer table.
pub const TRUSTED_POINTER_EVACUATION_ENTRY_TAG: TrustedPointerTag = 0x7e;
/// Tag for free entries in the trusted pointer table.
pub const TRUSTED_POINTER_FREE_ENTRY_TAG: TrustedPointerTag = 0x7f;
pub const LAST_TRUSTED_POINTER_TAG: TrustedPointerTag = 0x7f;

// All tags must fit into the 7 tag bits of an x64 trusted pointer table entry.
const _: () = assert!(LAST_TRUSTED_POINTER_TAG as i32 <= 0x7f);

/// "Fast" tags are those that are powers of two. In that case, we can simply
/// mask out the tag bit (and the marking bit) from the payload to untag the
/// pointer. If the tags don't match, we'll be left with a non-canonical pointer
/// which is guaranteed to crash on use. This is slightly more efficient than
/// the generic tag-extract-and-compare approach.
#[inline(always)]
// DCHECK_NE(tag, TRUSTED_POINTER_NULL_TAG);
pub unsafe fn is_fast_trusted_pointer_tag(tag: TrustedPointerTag) -> bool { is_power_of_two_trusted_pointer_tag(tag) }

/// Tag ranges are "fast" if they can be untagged with a single AND operation.
#[inline(always)]
pub unsafe fn is_fast_trusted_pointer_tag_range(tag_range: CppHeapPointerTagRange) -> bool {
    rt::dcheck!(tag_range.first != TRUSTED_POINTER_NULL_TAG);
    // A tag range is "fast" (i.e. can be untagged via a single mask) if either:
    // 1. It contains a single tag which is "fast" (a power of two).
    // 2. It starts at 1 and ends at a power-of-two minus one.
    //
    // In both cases, the tag bits can be masked off with a single AND operation.
    // If the tag is not within the range, the resulting pointer will have at
    // least one bit set in the tag area and will therefore be non-canonical,
    // which is guaranteed to crash on use.
    if tag_range.size() == 1 {
        is_fast_trusted_pointer_tag(tag_range.first)
    } else {
        let first = tag_range.first;
        let last = tag_range.last;
        first == 1 && is_power_of_two_i32(last as i32 + 1)
    }
}

#[inline(always)]
// DCHECK(is_fast_trusted_pointer_tag_range(tag_range));
pub unsafe fn compute_untagging_mask_for_fast_trusted_pointer_tag(tag_range: CppHeapPointerTagRange) -> usize {
    !(((tag_range.last as usize) << TRUSTED_POINTER_TABLE_TAG_SHIFT) | TRUSTED_POINTER_TABLE_MARK_BIT)
}

pub const ALL_SHARED_TRUSTED_POINTER_TAGS: CppHeapPointerTagRange =
    CppHeapPointerTagRange { first: FIRST_SHARED_TRUSTED_POINTER_TAG, last: LAST_SHARED_TRUSTED_POINTER_TAG };

pub const ALL_TRUSTED_POINTER_TAGS: CppHeapPointerTagRange =
    CppHeapPointerTagRange { first: FIRST_SHARED_TRUSTED_POINTER_TAG, last: LAST_TRUSTED_POINTER_FAST_TAG };

pub const ALL_TRUSTED_POINTER_TAGS_INCLUDING_UNPUBLISHED: CppHeapPointerTagRange =
    CppHeapPointerTagRange { first: FIRST_SHARED_TRUSTED_POINTER_TAG, last: UNPUBLISHED_TRUSTED_POINTER_TAG };

pub const WASM_FUNCTION_DATA_TRUSTED_POINTER_TAG_RANGE: CppHeapPointerTagRange = CppHeapPointerTagRange {
    first: WASM_EXPORTED_FUNCTION_DATA_TRUSTED_POINTER_TAG,
    last: WASM_CAPI_FUNCTION_DATA_TRUSTED_POINTER_TAG,
};

pub const SFI_TRUSTED_DATA_TRUSTED_POINTER_RANGE: CppHeapPointerTagRange =
    CppHeapPointerTagRange { first: FIRST_SFI_TRUSTED_DATA_TAG, last: LAST_SFI_TRUSTED_DATA_TAG };

// We expect certain tags to be "fast" as their untagging performance matters.
// See crbug.com/476810009 and crbug.com/562056770 for why these tags should be
// fast.
const _: () = assert!(
    WASM_TRUSTED_INSTANCE_DATA_TRUSTED_POINTER_TAG as i32 > 0
        && (WASM_TRUSTED_INSTANCE_DATA_TRUSTED_POINTER_TAG as i32
            & (WASM_TRUSTED_INSTANCE_DATA_TRUSTED_POINTER_TAG as i32 - 1))
            == 0
);

const _: () = assert!(
    WASM_EXPORTED_FUNCTION_DATA_TRUSTED_POINTER_TAG as i32 > 0
        && (WASM_EXPORTED_FUNCTION_DATA_TRUSTED_POINTER_TAG as i32
            & (WASM_EXPORTED_FUNCTION_DATA_TRUSTED_POINTER_TAG as i32 - 1))
            == 0
);

#[inline(always)]
// DCHECK(tag_range == ALL_TRUSTED_POINTER_TAGS || is_shared_trusted_pointer_type(tag_range.first) ==
//     is_shared_trusted_pointer_type(tag_range.last));
pub unsafe fn is_shared_trusted_pointer_type(tag_range: CppHeapPointerTagRange) -> bool {
    ALL_SHARED_TRUSTED_POINTER_TAGS.contains_2(tag_range)
}

#[inline(always)]
pub unsafe fn is_valid_trusted_pointer_tag(tag: TrustedPointerTag) -> bool { ALL_TRUSTED_POINTER_TAGS.contains(tag) }

/// Migrating objects into trusted space is typically performed in multiple
/// steps, where all references to the object from inside the sandbox are first
/// changed to trusted pointers before actually moving the object out of the
/// sandbox. As we have CHECKs that trusted pointer table entries point outside
/// of the sandbox, we need this helper function to disable that CHECK for
/// objects that are in the process of being migrated into trusted space.
#[inline(always)]
pub unsafe fn is_trusted_space_migration_in_progress_for_objects_with_tag(tag: TrustedPointerTag) -> bool { false }

/// TODO(saelo): Refactor TaggedPayload to not require this workaround.
#[inline(always)]
pub unsafe fn external_pointer_can_be_empty(tag_range: CppHeapPointerTagRange) -> bool { false }

#[inline(always)]
pub unsafe fn trusted_pointer_tag_from_instance_type(
    instance_type: InstanceType,
    shared: SharedFlag,
) -> TrustedPointerTag {
    match instance_type {
        instance_types::CODE_TYPE => CODE_TRUSTED_POINTER_TAG,
        instance_types::BYTECODE_ARRAY_TYPE => BYTECODE_ARRAY_TRUSTED_POINTER_TAG,
        instance_types::INTERPRETER_DATA_TYPE => INTERPRETER_DATA_TRUSTED_POINTER_TAG,
        instance_types::DEBUG_INFO_TYPE => DEBUG_INFO_TRUSTED_POINTER_TAG,
        instance_types::UNCOMPILED_DATA_WITHOUT_PREPARSE_DATA_TYPE
        | instance_types::UNCOMPILED_DATA_WITH_PREPARSE_DATA_TYPE
        | instance_types::UNCOMPILED_DATA_WITHOUT_PREPARSE_DATA_WITH_JOB_TYPE
        | instance_types::UNCOMPILED_DATA_WITH_PREPARSE_DATA_AND_JOB_TYPE => {
            // TODO(saelo): Consider adding support for inheritance hierarchies in
            // our tag checking mechanism.
            UNCOMPILED_DATA_TRUSTED_POINTER_TAG
        }
        instance_types::ATOM_REG_EXP_DATA_TYPE | instance_types::IR_REG_EXP_DATA_TYPE => {
            // TODO(saelo): Consider adding support for inheritance hierarchies in
            // our tag checking mechanism.
            REGEXP_DATA_TRUSTED_POINTER_TAG
        }
        instance_types::WASM_DISPATCH_TABLE_TYPE => {
            if *shared.to_ref() {
                SHARED_WASM_DISPATCH_TABLE_TRUSTED_POINTER_TAG
            } else {
                WASM_DISPATCH_TABLE_TRUSTED_POINTER_TAG
            }
        }
        instance_types::WASM_TRUSTED_INSTANCE_DATA_TYPE => {
            if *shared.to_ref() {
                SHARED_WASM_TRUSTED_INSTANCE_DATA_TRUSTED_POINTER_TAG
            } else {
                WASM_TRUSTED_INSTANCE_DATA_TRUSTED_POINTER_TAG
            }
        }
        instance_types::WASM_INTERNAL_FUNCTION_TYPE => WASM_INTERNAL_FUNCTION_TRUSTED_POINTER_TAG,
        instance_types::WASM_SUSPENDER_OBJECT_TYPE => WASM_SUSPENDER_TRUSTED_POINTER_TAG,
        instance_types::WASM_FUNCTION_DATA_TYPE => {
            // WasmFunctionData is effectively an abstract base class, so we shouldn't
            // have instances of this type.
            unreachable!()
        }
        instance_types::WASM_EXPORTED_FUNCTION_DATA_TYPE => WASM_EXPORTED_FUNCTION_DATA_TRUSTED_POINTER_TAG,
        instance_types::WASM_CAPI_FUNCTION_DATA_TYPE => WASM_CAPI_FUNCTION_DATA_TRUSTED_POINTER_TAG,
        _ => unreachable!(),
    }
}
