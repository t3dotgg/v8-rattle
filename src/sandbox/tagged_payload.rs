// Copyright 2024 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/sandbox/tagged-payload.h

use crate::include::v8_internal::{ExternalPointerTag, TagRange, kNullAddress};
use crate::include::v8_sandbox::{CppHeapPointerTag, ExternalPointerCanBeEmpty};
use crate::lib::__optional::nullopt_t::nullopt;
use crate::lib::__optional::optional::__Cr_optional_15d95;
use crate::src::base::logging::V8_Fatal;
use crate::src::sandbox::cppheap_pointer_table::CppHeapPointerTableEntry_CppHeapPointerTablePayloadTaggingScheme;
use crate::src::sandbox::external_pointer_table::ExternalPointerTableEntry_ExternalPointerTablePayloadTaggingScheme;
use crate::src::sandbox::trusted_pointer_table::TrustedPointerTableEntry_TrustedPointerTaggingScheme;
use crate::src::sandbox::trusted_pointer_tag::TrustedPointerTag;

/// A generic payload struct to use for the entries of a pointer table.
/// It encodes (1) the pointer (2) the type tag and (3) the marking bit. The
/// exact layout of the pointer, tag, and marking bit within the word is
/// determined by the `PayloadTaggingScheme` template parameter, making this
/// struct highly flexible and configurable for different requirements.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TaggedPayload<PayloadTaggingScheme> {
    pub encoded_word_: usize,
    pub _of: std::marker::PhantomData<PayloadTaggingScheme>,
}

impl TaggedPayload<CppHeapPointerTableEntry_CppHeapPointerTablePayloadTaggingScheme> {
    pub const internal_kTagShift_a41df: usize =
        CppHeapPointerTableEntry_CppHeapPointerTablePayloadTaggingScheme::kTagShift;

    pub const internal_kPayloadShift_764b9: usize =
        CppHeapPointerTableEntry_CppHeapPointerTablePayloadTaggingScheme::kPayloadShift;

    pub const internal_kPayloadMask_55633: usize =
        CppHeapPointerTableEntry_CppHeapPointerTablePayloadTaggingScheme::kPayloadMask;

    pub const internal_kTagMask_6fb1e: usize =
        CppHeapPointerTableEntry_CppHeapPointerTablePayloadTaggingScheme::kTagMask;

    pub const internal_kMarkBit_72aad: usize =
        CppHeapPointerTableEntry_CppHeapPointerTablePayloadTaggingScheme::kMarkBit;

    pub const internal_kTagAndMarkBitMask_b1699: usize = Self::internal_kTagMask_6fb1e | Self::internal_kMarkBit_72aad;

    pub const internal_kFreeEntryTag_4f7b4: CppHeapPointerTag =
        CppHeapPointerTableEntry_CppHeapPointerTablePayloadTaggingScheme::kFreeEntryTag;

    pub const internal_kEvacuationEntryTag_39b0a: CppHeapPointerTag =
        CppHeapPointerTableEntry_CppHeapPointerTablePayloadTaggingScheme::kEvacuationEntryTag;

    #[inline]
    pub unsafe fn Untag_CppHeapPointerTagRange(self, tag_range: TagRange) -> usize {
        if ExternalPointerCanBeEmpty(tag_range) {
            // TODO(saelo): use well-known null entries per type tag instead of a
            // generic null entry. Then this logic can be removed entirely.
            self.UntagAllowNullHandle::<{ Self::internal_kTagMask_6fb1e }, { Self::internal_kTagShift_a41df }, { Self::internal_kPayloadMask_55633 }, { Self::internal_kPayloadShift_764b9 }>(tag_range)
        } else {
            self.UntagDisallowNullHandle::<{ Self::internal_kTagMask_6fb1e }, { Self::internal_kTagShift_a41df }, { Self::internal_kPayloadMask_55633 }, { Self::internal_kPayloadShift_764b9 }>(tag_range)
        }
    }

    #[inline]
    pub unsafe fn Untag(self, tag: CppHeapPointerTag) -> usize {
        self.Untag_CppHeapPointerTagRange(TagRange::new_T(tag, tag))
    }

    #[inline]
    pub unsafe fn internal_ExtractEvacuationEntryHandleLocation_const_38cdb(self) -> usize {
        self.Untag(Self::internal_kEvacuationEntryTag_39b0a)
    }
}

impl TaggedPayload<ExternalPointerTableEntry_ExternalPointerTablePayloadTaggingScheme> {
    pub const internal_kTagShift_26930: usize =
        ExternalPointerTableEntry_ExternalPointerTablePayloadTaggingScheme::kTagShift;

    pub const internal_kPayloadShift_13cbe: usize =
        ExternalPointerTableEntry_ExternalPointerTablePayloadTaggingScheme::kPayloadShift;

    pub const internal_kPayloadMask_3c905: usize =
        ExternalPointerTableEntry_ExternalPointerTablePayloadTaggingScheme::kPayloadMask;

    pub const internal_kTagMask_cbbd2: usize =
        ExternalPointerTableEntry_ExternalPointerTablePayloadTaggingScheme::kTagMask;

    pub const internal_kMarkBit_fed9b: usize =
        ExternalPointerTableEntry_ExternalPointerTablePayloadTaggingScheme::kMarkBit;

    pub const internal_kTagAndMarkBitMask_819d8: usize = Self::internal_kTagMask_cbbd2 | Self::internal_kMarkBit_fed9b;

    pub const internal_kFreeEntryTag_f5229: ExternalPointerTag =
        ExternalPointerTableEntry_ExternalPointerTablePayloadTaggingScheme::kFreeEntryTag;

    pub const internal_kEvacuationEntryTag_1caf8: ExternalPointerTag =
        ExternalPointerTableEntry_ExternalPointerTablePayloadTaggingScheme::kEvacuationEntryTag;

    #[inline]
    pub unsafe fn Untag_ExternalPointerTagRange(self, tag_range: TagRange) -> usize {
        if crate::include::v8_internal::ExternalPointerCanBeEmpty(tag_range) {
            // TODO(saelo): use well-known null entries per type tag instead of a
            // generic null entry. Then this logic can be removed entirely.
            self.UntagAllowNullHandle::<{ Self::internal_kTagMask_cbbd2 }, { Self::internal_kTagShift_26930 }, { Self::internal_kPayloadMask_3c905 }, { Self::internal_kPayloadShift_13cbe }>(tag_range)
        } else {
            self.UntagDisallowNullHandle::<{ Self::internal_kTagMask_cbbd2 }, { Self::internal_kTagShift_26930 }, { Self::internal_kPayloadMask_3c905 }, { Self::internal_kPayloadShift_13cbe }>(tag_range)
        }
    }

    #[inline]
    pub unsafe fn Untag_ExternalPointerTag(self, tag: ExternalPointerTag) -> usize {
        self.Untag_ExternalPointerTagRange(TagRange::new_T(tag, tag))
    }

    #[inline]
    pub unsafe fn internal_ExtractEvacuationEntryHandleLocation_const_dd3ea(self) -> usize {
        self.Untag_ExternalPointerTag(Self::internal_kEvacuationEntryTag_1caf8)
    }
}

impl TaggedPayload<TrustedPointerTableEntry_TrustedPointerTaggingScheme> {
    pub const internal_kTagShift_0bc9d: usize = TrustedPointerTableEntry_TrustedPointerTaggingScheme::kTagShift;

    pub const internal_kPayloadShift_f19e0: usize = TrustedPointerTableEntry_TrustedPointerTaggingScheme::kPayloadShift;

    pub const internal_kPayloadMask_4b716: usize = TrustedPointerTableEntry_TrustedPointerTaggingScheme::kPayloadMask;

    pub const internal_kTagMask_bf561: usize = TrustedPointerTableEntry_TrustedPointerTaggingScheme::kTagMask;

    pub const internal_kMarkBit_9e23b: usize = TrustedPointerTableEntry_TrustedPointerTaggingScheme::kMarkBit;

    pub const internal_kTagAndMarkBitMask_733ab: usize = Self::internal_kTagMask_bf561 | Self::internal_kMarkBit_9e23b;

    pub const internal_kFreeEntryTag_fd41d: TrustedPointerTag =
        TrustedPointerTableEntry_TrustedPointerTaggingScheme::kFreeEntryTag;

    pub const internal_kEvacuationEntryTag_c5c4c: TrustedPointerTag =
        TrustedPointerTableEntry_TrustedPointerTaggingScheme::kEvacuationEntryTag;

    #[inline]
    pub unsafe fn Untag_TrustedPointerTagRange(self, tag_range: TagRange) -> usize {
        if crate::src::sandbox::trusted_pointer_tag::ExternalPointerCanBeEmpty(tag_range) {
            // TODO(saelo): use well-known null entries per type tag instead of a
            // generic null entry. Then this logic can be removed entirely.
            self.UntagAllowNullHandle::<{ Self::internal_kTagMask_bf561 }, { Self::internal_kTagShift_0bc9d }, { Self::internal_kPayloadMask_4b716 }, { Self::internal_kPayloadShift_f19e0 }>(tag_range)
        } else {
            self.UntagDisallowNullHandle::<{ Self::internal_kTagMask_bf561 }, { Self::internal_kTagShift_0bc9d }, { Self::internal_kPayloadMask_4b716 }, { Self::internal_kPayloadShift_f19e0 }>(tag_range)
        }
    }

    #[inline]
    pub unsafe fn Untag_TrustedPointerTag(self, tag: TrustedPointerTag) -> usize {
        self.Untag_TrustedPointerTagRange(TagRange::new_T(tag, tag))
    }

    #[inline]
    pub unsafe fn SetTag(this: *mut Self, tag: TrustedPointerTag) {
        (*this).encoded_word_ = ((*this).encoded_word_ & !Self::internal_kTagMask_bf561)
            | (tag as usize).wrapping_shl(Self::internal_kTagShift_0bc9d as u32);
    }

    #[inline]
    pub unsafe fn ContainsFreelistLink(self) -> bool {
        self.IsTaggedWith::<{ Self::internal_kTagMask_bf561 }, { Self::internal_kTagShift_0bc9d }>(
            Self::internal_kFreeEntryTag_fd41d,
        )
    }

    #[inline]
    pub unsafe fn ContainsPointer(self) -> bool {
        !self.ContainsFreelistLink() && !self.ContainsEvacuationEntry::<{ Self::internal_kTagMask_bf561 }, { Self::internal_kTagShift_0bc9d }, { Self::internal_kEvacuationEntryTag_c5c4c }>()
    }
}

impl<PayloadTaggingScheme: Copy> TaggedPayload<PayloadTaggingScheme> {
    #[inline]
    pub unsafe fn new<const N: usize, const M: usize>(pointer: usize, tag: u16) -> Self {
        Self { encoded_word_: Self::Tag::<N, M>(pointer, tag), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn Tag<const N: usize, const M: usize>(pointer: usize, tag: u16) -> usize {
        pointer.wrapping_shl(N as u32) | (tag as usize).wrapping_shl(M as u32)
    }

    #[inline]
    pub unsafe fn CheckTag<const N: usize, const M: usize>(content: usize, tag_range: TagRange) -> bool {
        // TODO(saelo): we should probably also check that the bits that are neither
        // part of the tag nor the payload are zero.
        let tag = (content & N).wrapping_shr(M as u32) as u16;
        tag_range.internal_Contains_T_const_a3e8b(tag)
    }

    #[inline]
    pub unsafe fn UntagAllowNullHandle<const N: usize, const M: usize, const K: usize, const L: usize>(
        self,
        tag_range: TagRange,
    ) -> usize {
        let content = self.encoded_word_;
        if Self::CheckTag::<N, M>(content, tag_range) { (content & K).wrapping_shr(L as u32) } else { kNullAddress }
    }

    #[inline]
    pub unsafe fn UntagDisallowNullHandle<const N: usize, const M: usize, const K: usize, const L: usize>(
        self,
        tag_range: TagRange,
    ) -> usize {
        let content = self.encoded_word_;
        rt::check!(Self::CheckTag::<N, M>(content, tag_range), V8_Fatal, c"CheckTag(content, tag_range)");
        (content & K).wrapping_shr(L as u32)
    }

    #[inline]
    pub unsafe fn IsTaggedWithTagIn<const N: usize, const M: usize>(self, tag_range: TagRange) -> bool {
        Self::CheckTag::<N, M>(self.encoded_word_, tag_range)
    }

    #[inline]
    pub unsafe fn IsTaggedWith<const N: usize, const M: usize>(self, tag: u16) -> bool {
        self.IsTaggedWithTagIn::<N, M>(TagRange::new(tag))
    }

    #[inline]
    pub unsafe fn SetMarkBit<const N: usize>(this: *mut Self) { (*this).encoded_word_ |= N; }

    #[inline]
    pub unsafe fn ClearMarkBit<const N: usize>(this: *mut Self) { (*this).encoded_word_ &= !N; }

    #[inline]
    pub unsafe fn HasMarkBitSet<const N: usize>(self) -> bool { (self.encoded_word_ & N) != 0 }

    /// Extracts the freelist pointer if this entry is a freelist entry.
    #[inline]
    pub unsafe fn ExtractFreelistLink<const N: usize, const M: usize, const K: u16, const L: usize, const N2: usize>(
        self,
    ) -> __Cr_optional_15d95<u32> {
        if self.IsTaggedWith::<N, M>(K) {
            __Cr_optional_15d95::<u32>::__Cr_new_T_389_124fd((self.encoded_word_ & L).wrapping_shr(N2 as u32) as u32)
        } else {
            __Cr_optional_15d95::<u32>::__Cr_new_nullopt_t_2fc9b(nullopt)
        }
    }

    #[inline]
    pub unsafe fn ExtractTag<const N: usize, const M: usize>(self) -> u16 {
        (self.encoded_word_ & N).wrapping_shr(M as u32) as u16
    }

    #[inline]
    pub unsafe fn ContainsEvacuationEntry<const N: usize, const M: usize, const K: u16>(self) -> bool {
        self.IsTaggedWith::<N, M>(K)
    }
}
