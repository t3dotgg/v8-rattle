// Copyright 2024 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/sandbox/tagged-payload.h

use crate::include::v8_internal::{ExternalPointerTag, kNullAddress};
use crate::include::v8_sandbox::{CppHeapPointerTag, ExternalPointerCanBeEmpty};
use crate::lib::__optional::nullopt_t::nullopt;
use crate::src::base::logging::V8_Fatal;
use crate::src::copies::include::v8_internal::{CppHeapPointerTagRange, ExternalPointerTagRange, TrustedPointerTagRange};
use crate::src::copies::lib::__optional::optional::{optional_DisallowSandboxAccess, optional_u32};
use crate::src::sandbox::cppheap_pointer_table::CppHeapPointerTableEntry_CppHeapPointerTablePayloadTaggingScheme;
use crate::src::sandbox::external_pointer_table::ExternalPointerTableEntry_ExternalPointerTablePayloadTaggingScheme;
use crate::src::sandbox::trusted_pointer_table::TrustedPointerTableEntry_TrustedPointerTaggingScheme;
use crate::src::sandbox::trusted_pointer_tag::TrustedPointerTag;

// A generic payload struct to use for the entries of a pointer table.
// It encodes (1) the pointer (2) the type tag and (3) the marking bit. The
// exact layout of the pointer, tag, and marking bit within the word is
// determined by the `PayloadTaggingScheme` template parameter, making this
// struct highly flexible and configurable for different requirements.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TaggedPayload_1ede {
    pub encoded_word_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TaggedPayload_c6e9 {
    pub encoded_word_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TaggedPayload_TrustedPointerTaggingScheme {
    pub encoded_word_: usize,
}

impl TaggedPayload_1ede {
    pub const kTagShift: usize = CppHeapPointerTableEntry_CppHeapPointerTablePayloadTaggingScheme::kTagShift;
}

impl TaggedPayload_c6e9 {
    pub const kTagShift: usize = ExternalPointerTableEntry_ExternalPointerTablePayloadTaggingScheme::kTagShift;
}

impl TaggedPayload_TrustedPointerTaggingScheme {
    pub const kTagShift: usize = TrustedPointerTableEntry_TrustedPointerTaggingScheme::kTagShift;
}

impl TaggedPayload_1ede {
    pub const kPayloadShift: usize = CppHeapPointerTableEntry_CppHeapPointerTablePayloadTaggingScheme::kPayloadShift;
}

impl TaggedPayload_c6e9 {
    pub const kPayloadShift: usize = ExternalPointerTableEntry_ExternalPointerTablePayloadTaggingScheme::kPayloadShift;
}

impl TaggedPayload_TrustedPointerTaggingScheme {
    pub const kPayloadShift: usize = TrustedPointerTableEntry_TrustedPointerTaggingScheme::kPayloadShift;
}

impl TaggedPayload_1ede {
    pub const kPayloadMask: usize = CppHeapPointerTableEntry_CppHeapPointerTablePayloadTaggingScheme::kPayloadMask;
}

impl TaggedPayload_c6e9 {
    pub const kPayloadMask: usize = ExternalPointerTableEntry_ExternalPointerTablePayloadTaggingScheme::kPayloadMask;
}

impl TaggedPayload_TrustedPointerTaggingScheme {
    pub const kPayloadMask: usize = TrustedPointerTableEntry_TrustedPointerTaggingScheme::kPayloadMask;
}

impl TaggedPayload_1ede {
    pub const kTagMask: usize = CppHeapPointerTableEntry_CppHeapPointerTablePayloadTaggingScheme::kTagMask;
}

impl TaggedPayload_c6e9 {
    pub const kTagMask: usize = ExternalPointerTableEntry_ExternalPointerTablePayloadTaggingScheme::kTagMask;
}

impl TaggedPayload_TrustedPointerTaggingScheme {
    pub const kTagMask: usize = TrustedPointerTableEntry_TrustedPointerTaggingScheme::kTagMask;
}

impl TaggedPayload_1ede {
    pub const kMarkBit: usize = CppHeapPointerTableEntry_CppHeapPointerTablePayloadTaggingScheme::kMarkBit;
}

impl TaggedPayload_c6e9 {
    pub const kMarkBit: usize = ExternalPointerTableEntry_ExternalPointerTablePayloadTaggingScheme::kMarkBit;
}

impl TaggedPayload_TrustedPointerTaggingScheme {
    pub const kMarkBit: usize = TrustedPointerTableEntry_TrustedPointerTaggingScheme::kMarkBit;
}

impl TaggedPayload_1ede {
    pub const kTagAndMarkBitMask: usize = Self::kTagMask | Self::kMarkBit;
}

impl TaggedPayload_c6e9 {
    pub const kTagAndMarkBitMask: usize = Self::kTagMask | Self::kMarkBit;
}

impl TaggedPayload_TrustedPointerTaggingScheme {
    pub const kTagAndMarkBitMask: usize = Self::kTagMask | Self::kMarkBit;
}

impl TaggedPayload_1ede {
    pub const kFreeEntryTag: CppHeapPointerTag =
        CppHeapPointerTableEntry_CppHeapPointerTablePayloadTaggingScheme::kFreeEntryTag;
}

impl TaggedPayload_c6e9 {
    pub const kFreeEntryTag: ExternalPointerTag =
        ExternalPointerTableEntry_ExternalPointerTablePayloadTaggingScheme::kFreeEntryTag;
}

impl TaggedPayload_TrustedPointerTaggingScheme {
    pub const kFreeEntryTag: TrustedPointerTag = TrustedPointerTableEntry_TrustedPointerTaggingScheme::kFreeEntryTag;
}

impl TaggedPayload_1ede {
    pub const kEvacuationEntryTag: CppHeapPointerTag =
        CppHeapPointerTableEntry_CppHeapPointerTablePayloadTaggingScheme::kEvacuationEntryTag;
}

impl TaggedPayload_c6e9 {
    pub const kEvacuationEntryTag: ExternalPointerTag =
        ExternalPointerTableEntry_ExternalPointerTablePayloadTaggingScheme::kEvacuationEntryTag;
}

impl TaggedPayload_TrustedPointerTaggingScheme {
    pub const kEvacuationEntryTag: TrustedPointerTag =
        TrustedPointerTableEntry_TrustedPointerTaggingScheme::kEvacuationEntryTag;
}

impl TaggedPayload_1ede {
    #[inline]
    pub unsafe fn new(pointer: usize, tag: CppHeapPointerTag) -> Self {
        Self { encoded_word_: Self::Tag(pointer, tag) }
    }
}

impl TaggedPayload_c6e9 {
    #[inline]
    pub unsafe fn new(pointer: usize, tag: ExternalPointerTag) -> Self {
        Self { encoded_word_: Self::Tag(pointer, tag) }
    }
}

impl TaggedPayload_TrustedPointerTaggingScheme {
    #[inline]
    pub unsafe fn new(pointer: usize, tag: TrustedPointerTag) -> Self {
        Self { encoded_word_: Self::Tag(pointer, tag) }
    }
}

impl TaggedPayload_1ede {
    #[inline]
    pub unsafe fn Tag(pointer: usize, tag: CppHeapPointerTag) -> usize {
        pointer.wrapping_shl(Self::kPayloadShift as u32) | (tag as usize).wrapping_shl(Self::kTagShift as u32)
    }
}

impl TaggedPayload_c6e9 {
    #[inline]
    pub unsafe fn Tag(pointer: usize, tag: ExternalPointerTag) -> usize {
        pointer.wrapping_shl(Self::kPayloadShift as u32) | (tag as usize).wrapping_shl(Self::kTagShift as u32)
    }
}

impl TaggedPayload_TrustedPointerTaggingScheme {
    #[inline]
    pub unsafe fn Tag(pointer: usize, tag: TrustedPointerTag) -> usize {
        pointer.wrapping_shl(Self::kPayloadShift as u32) | (tag as usize).wrapping_shl(Self::kTagShift as u32)
    }
}

impl TaggedPayload_1ede {
    #[inline]
    pub unsafe fn CheckTag(content: usize, tag_range: CppHeapPointerTagRange) -> bool {
        // TODO(saelo): we should probably also check that the bits that are neither
        // part of the tag nor the payload are zero.
        let tag = (content & Self::kTagMask).wrapping_shr(Self::kTagShift as u32) as CppHeapPointerTag;
        tag_range.Contains(tag)
    }
}

impl TaggedPayload_c6e9 {
    #[inline]
    pub unsafe fn CheckTag(content: usize, tag_range: ExternalPointerTagRange) -> bool {
        // TODO(saelo): we should probably also check that the bits that are neither
        // part of the tag nor the payload are zero.
        let tag = (content & Self::kTagMask).wrapping_shr(Self::kTagShift as u32) as ExternalPointerTag;
        tag_range.Contains(tag)
    }
}

impl TaggedPayload_TrustedPointerTaggingScheme {
    #[inline]
    pub unsafe fn CheckTag(content: usize, tag_range: TrustedPointerTagRange) -> bool {
        // TODO(saelo): we should probably also check that the bits that are neither
        // part of the tag nor the payload are zero.
        let tag = (content & Self::kTagMask).wrapping_shr(Self::kTagShift as u32) as TrustedPointerTag;
        tag_range.Contains(tag)
    }
}

impl TaggedPayload_1ede {
    #[inline]
    pub unsafe fn UntagAllowNullHandle(self, tag_range: CppHeapPointerTagRange) -> usize {
        let content = self.encoded_word_;
        if Self::CheckTag(content, tag_range) {
            (content & Self::kPayloadMask).wrapping_shr(Self::kPayloadShift as u32)
        } else {
            kNullAddress
        }
    }
}

impl TaggedPayload_c6e9 {
    #[inline]
    pub unsafe fn UntagAllowNullHandle(self, tag_range: ExternalPointerTagRange) -> usize {
        let content = self.encoded_word_;
        if Self::CheckTag(content, tag_range) {
            (content & Self::kPayloadMask).wrapping_shr(Self::kPayloadShift as u32)
        } else {
            kNullAddress
        }
    }
}

impl TaggedPayload_TrustedPointerTaggingScheme {
    #[inline]
    pub unsafe fn UntagAllowNullHandle(self, tag_range: TrustedPointerTagRange) -> usize {
        let content = self.encoded_word_;
        if Self::CheckTag(content, tag_range) {
            (content & Self::kPayloadMask).wrapping_shr(Self::kPayloadShift as u32)
        } else {
            kNullAddress
        }
    }
}

impl TaggedPayload_1ede {
    #[inline]
    pub unsafe fn UntagDisallowNullHandle(self, tag_range: CppHeapPointerTagRange) -> usize {
        let content = self.encoded_word_;
        let mut no_sandbox_access = optional_DisallowSandboxAccess::new();
        optional_DisallowSandboxAccess::__Cr_emplace_i8_array_ref_0_i8_array_ref_467_946bd(
            &raw mut no_sandbox_access,
            c"No sandbox access during SBXCHECK".as_ptr() as *const [i8; 34],
        );
        rt::check!(Self::CheckTag(content, tag_range), V8_Fatal, c"CheckTag(content, tag_range)");
        (content & Self::kPayloadMask).wrapping_shr(Self::kPayloadShift as u32)
    }
}

impl TaggedPayload_c6e9 {
    #[inline]
    pub unsafe fn UntagDisallowNullHandle(self, tag_range: ExternalPointerTagRange) -> usize {
        let content = self.encoded_word_;
        let mut no_sandbox_access = optional_DisallowSandboxAccess::new();
        optional_DisallowSandboxAccess::__Cr_emplace_i8_array_ref_0_i8_array_ref_467_946bd(
            &raw mut no_sandbox_access,
            c"No sandbox access during SBXCHECK".as_ptr() as *const [i8; 34],
        );
        rt::check!(Self::CheckTag(content, tag_range), V8_Fatal, c"CheckTag(content, tag_range)");
        (content & Self::kPayloadMask).wrapping_shr(Self::kPayloadShift as u32)
    }
}

impl TaggedPayload_TrustedPointerTaggingScheme {
    #[inline]
    pub unsafe fn UntagDisallowNullHandle(self, tag_range: TrustedPointerTagRange) -> usize {
        let content = self.encoded_word_;
        let mut no_sandbox_access = optional_DisallowSandboxAccess::new();
        optional_DisallowSandboxAccess::__Cr_emplace_i8_array_ref_0_i8_array_ref_467_946bd(
            &raw mut no_sandbox_access,
            c"No sandbox access during SBXCHECK".as_ptr() as *const [i8; 34],
        );
        rt::check!(Self::CheckTag(content, tag_range), V8_Fatal, c"CheckTag(content, tag_range)");
        (content & Self::kPayloadMask).wrapping_shr(Self::kPayloadShift as u32)
    }
}

impl TaggedPayload_1ede {
    #[inline]
    pub unsafe fn Untag_CppHeapPointerTagRange(self, tag_range: CppHeapPointerTagRange) -> usize {
        if ExternalPointerCanBeEmpty(tag_range) {
            // TODO(saelo): use well-known null entries per type tag instead of a
            // generic null entry. Then this logic can be removed entirely.
            self.UntagAllowNullHandle(tag_range)
        } else {
            self.UntagDisallowNullHandle(tag_range)
        }
    }
}

impl TaggedPayload_c6e9 {
    #[inline]
    pub unsafe fn Untag_ExternalPointerTagRange(self, tag_range: ExternalPointerTagRange) -> usize {
        if crate::include::v8_internal::ExternalPointerCanBeEmpty(tag_range) {
            // TODO(saelo): use well-known null entries per type tag instead of a
            // generic null entry. Then this logic can be removed entirely.
            self.UntagAllowNullHandle(tag_range)
        } else {
            self.UntagDisallowNullHandle(tag_range)
        }
    }
}

impl TaggedPayload_TrustedPointerTaggingScheme {
    #[inline]
    pub unsafe fn Untag_TrustedPointerTagRange(self, tag_range: TrustedPointerTagRange) -> usize {
        if crate::src::sandbox::trusted_pointer_tag::ExternalPointerCanBeEmpty(tag_range) {
            // TODO(saelo): use well-known null entries per type tag instead of a
            // generic null entry. Then this logic can be removed entirely.
            self.UntagAllowNullHandle(tag_range)
        } else {
            self.UntagDisallowNullHandle(tag_range)
        }
    }
}

impl TaggedPayload_1ede {
    #[inline]
    pub unsafe fn Untag(self, tag: CppHeapPointerTag) -> usize {
        self.Untag_CppHeapPointerTagRange(CppHeapPointerTagRange::new_CppHeapPointerTag(tag, tag))
    }
}

impl TaggedPayload_c6e9 {
    #[inline]
    pub unsafe fn Untag(self, tag: ExternalPointerTag) -> usize {
        self.Untag_ExternalPointerTagRange(ExternalPointerTagRange::new_ExternalPointerTag(tag, tag))
    }
}

impl TaggedPayload_TrustedPointerTaggingScheme {
    #[inline]
    pub unsafe fn Untag(self, tag: TrustedPointerTag) -> usize {
        self.Untag_TrustedPointerTagRange(TrustedPointerTagRange::new_TrustedPointerTag(tag, tag))
    }
}

impl TaggedPayload_1ede {
    #[inline]
    pub unsafe fn IsTaggedWithTagIn(self, tag_range: CppHeapPointerTagRange) -> bool {
        Self::CheckTag(self.encoded_word_, tag_range)
    }
}

impl TaggedPayload_c6e9 {
    #[inline]
    pub unsafe fn IsTaggedWithTagIn(self, tag_range: ExternalPointerTagRange) -> bool {
        Self::CheckTag(self.encoded_word_, tag_range)
    }
}

impl TaggedPayload_TrustedPointerTaggingScheme {
    #[inline]
    pub unsafe fn IsTaggedWithTagIn(self, tag_range: TrustedPointerTagRange) -> bool {
        Self::CheckTag(self.encoded_word_, tag_range)
    }
}

impl TaggedPayload_1ede {
    #[inline]
    pub unsafe fn IsTaggedWith(self, tag: CppHeapPointerTag) -> bool {
        self.IsTaggedWithTagIn(CppHeapPointerTagRange::new(tag))
    }
}

impl TaggedPayload_c6e9 {
    #[inline]
    pub unsafe fn IsTaggedWith(self, tag: ExternalPointerTag) -> bool {
        self.IsTaggedWithTagIn(ExternalPointerTagRange::new(tag))
    }
}

impl TaggedPayload_TrustedPointerTaggingScheme {
    #[inline]
    pub unsafe fn IsTaggedWith(self, tag: TrustedPointerTag) -> bool {
        self.IsTaggedWithTagIn(TrustedPointerTagRange::new(tag))
    }
}

impl TaggedPayload_1ede {
    #[inline]
    pub unsafe fn SetMarkBit(this: *mut Self) { (*this).encoded_word_ |= Self::kMarkBit; }
}

impl TaggedPayload_c6e9 {
    #[inline]
    pub unsafe fn SetMarkBit(this: *mut Self) { (*this).encoded_word_ |= Self::kMarkBit; }
}

impl TaggedPayload_TrustedPointerTaggingScheme {
    #[inline]
    pub unsafe fn SetMarkBit(this: *mut Self) { (*this).encoded_word_ |= Self::kMarkBit; }
}

impl TaggedPayload_1ede {
    #[inline]
    pub unsafe fn ClearMarkBit(this: *mut Self) { (*this).encoded_word_ &= !Self::kMarkBit; }
}

impl TaggedPayload_c6e9 {
    #[inline]
    pub unsafe fn ClearMarkBit(this: *mut Self) { (*this).encoded_word_ &= !Self::kMarkBit; }
}

impl TaggedPayload_TrustedPointerTaggingScheme {
    #[inline]
    pub unsafe fn ClearMarkBit(this: *mut Self) { (*this).encoded_word_ &= !Self::kMarkBit; }
}

impl TaggedPayload_1ede {
    #[inline]
    pub unsafe fn HasMarkBitSet(self) -> bool { (self.encoded_word_ & Self::kMarkBit) != 0 }
}

impl TaggedPayload_c6e9 {
    #[inline]
    pub unsafe fn HasMarkBitSet(self) -> bool { (self.encoded_word_ & Self::kMarkBit) != 0 }
}

impl TaggedPayload_TrustedPointerTaggingScheme {
    #[inline]
    pub unsafe fn HasMarkBitSet(self) -> bool { (self.encoded_word_ & Self::kMarkBit) != 0 }
}

impl TaggedPayload_1ede {
    // Extracts the freelist pointer if this entry is a freelist entry.
    #[inline]
    pub unsafe fn ExtractFreelistLink(self) -> optional_u32 {
        if self.IsTaggedWith(Self::kFreeEntryTag) {
            optional_u32::new_u32_0(
                (self.encoded_word_ & Self::kPayloadMask).wrapping_shr(Self::kPayloadShift as u32) as u32
            )
        } else {
            optional_u32::new_nullopt_t(nullopt)
        }
    }
}

impl TaggedPayload_c6e9 {
    #[inline]
    pub unsafe fn ExtractFreelistLink(self) -> optional_u32 {
        if self.IsTaggedWith(Self::kFreeEntryTag) {
            optional_u32::new_u32_0(
                (self.encoded_word_ & Self::kPayloadMask).wrapping_shr(Self::kPayloadShift as u32) as u32
            )
        } else {
            optional_u32::new_nullopt_t(nullopt)
        }
    }
}

impl TaggedPayload_TrustedPointerTaggingScheme {
    #[inline]
    pub unsafe fn ExtractFreelistLink(self) -> optional_u32 {
        if self.IsTaggedWith(Self::kFreeEntryTag) {
            optional_u32::new_u32_0(
                (self.encoded_word_ & Self::kPayloadMask).wrapping_shr(Self::kPayloadShift as u32) as u32
            )
        } else {
            optional_u32::new_nullopt_t(nullopt)
        }
    }

    #[inline]
    pub unsafe fn SetTag(this: *mut Self, tag: TrustedPointerTag) {
        (*this).encoded_word_ =
            ((*this).encoded_word_ & !Self::kTagMask) | (tag as usize).wrapping_shl(Self::kTagShift as u32);
    }
}

impl TaggedPayload_1ede {
    #[inline]
    pub unsafe fn ExtractTag(self) -> CppHeapPointerTag {
        (self.encoded_word_ & Self::kTagMask).wrapping_shr(Self::kTagShift as u32) as CppHeapPointerTag
    }
}

impl TaggedPayload_c6e9 {
    #[inline]
    pub unsafe fn ExtractTag(self) -> ExternalPointerTag {
        (self.encoded_word_ & Self::kTagMask).wrapping_shr(Self::kTagShift as u32) as ExternalPointerTag
    }
}

impl TaggedPayload_TrustedPointerTaggingScheme {
    #[inline]
    pub unsafe fn ExtractTag(self) -> TrustedPointerTag {
        (self.encoded_word_ & Self::kTagMask).wrapping_shr(Self::kTagShift as u32) as TrustedPointerTag
    }

    #[inline]
    pub unsafe fn ContainsFreelistLink(self) -> bool { self.IsTaggedWith(Self::kFreeEntryTag) }
}

impl TaggedPayload_1ede {
    #[inline]
    pub unsafe fn ContainsEvacuationEntry(self) -> bool { self.IsTaggedWith(Self::kEvacuationEntryTag) }
}

impl TaggedPayload_c6e9 {
    #[inline]
    pub unsafe fn ContainsEvacuationEntry(self) -> bool { self.IsTaggedWith(Self::kEvacuationEntryTag) }
}

impl TaggedPayload_TrustedPointerTaggingScheme {
    #[inline]
    pub unsafe fn ContainsEvacuationEntry(self) -> bool { self.IsTaggedWith(Self::kEvacuationEntryTag) }
}

impl TaggedPayload_1ede {
    #[inline]
    pub unsafe fn ExtractEvacuationEntryHandleLocation(self) -> usize { self.Untag(Self::kEvacuationEntryTag) }
}

impl TaggedPayload_c6e9 {
    #[inline]
    pub unsafe fn ExtractEvacuationEntryHandleLocation(self) -> usize { self.Untag(Self::kEvacuationEntryTag) }
}

impl TaggedPayload_TrustedPointerTaggingScheme {
    #[inline]
    pub unsafe fn ContainsPointer(self) -> bool { !self.ContainsFreelistLink() && !self.ContainsEvacuationEntry() }
}
