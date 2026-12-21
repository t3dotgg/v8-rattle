// Copyright 2024 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/sandbox/tagged-payload.h

use crate::include::v8_internal;
use crate::include::v8_internal::{CppHeapPointerTagRange, ExternalPointerTag, NULL_ADDRESS};
use crate::include::v8_sandbox::{CppHeapPointerTag, external_pointer_can_be_empty};
use crate::lib::optional::{NULLOPT, optional_2};
use crate::src::sandbox::trusted_pointer_tag;
use crate::src::sandbox::check::sbxcheck;
use crate::src::sandbox::cppheap_pointer_table::CppHeapPointerTablePayloadTaggingScheme;
use crate::src::sandbox::external_pointer_table::ExternalPointerTablePayloadTaggingScheme;
use crate::src::sandbox::trusted_pointer_table::TrustedPointerTaggingScheme;
use crate::src::sandbox::trusted_pointer_tag::TrustedPointerTag;
use rt::{Place as _, Text as _};
use std::marker::PhantomData;
#[cfg(not(feature = "libv8.so"))]
use rt::Ptr;

/// A generic payload struct to use for the entries of a pointer table.
/// It encodes (1) the pointer (2) the type tag and (3) the marking bit. The
/// exact layout of the pointer, tag, and marking bit within the word is
/// determined by the `PayloadTaggingScheme` template parameter, making this
/// struct highly flexible and configurable for different requirements.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TaggedPayload<PayloadTaggingScheme> {
    pub encoded_word: usize,
    pub _of: PhantomData<PayloadTaggingScheme>,
}

impl TaggedPayload<CppHeapPointerTablePayloadTaggingScheme> {
    pub const TAG_SHIFT: usize = CppHeapPointerTablePayloadTaggingScheme::TAG_SHIFT;

    pub const PAYLOAD_SHIFT: usize = CppHeapPointerTablePayloadTaggingScheme::PAYLOAD_SHIFT;

    pub const PAYLOAD_MASK: usize = CppHeapPointerTablePayloadTaggingScheme::PAYLOAD_MASK;

    pub const TAG_MASK: usize = CppHeapPointerTablePayloadTaggingScheme::TAG_MASK;

    pub const MARK_BIT: usize = CppHeapPointerTablePayloadTaggingScheme::MARK_BIT;

    pub const TAG_AND_MARK_BIT_MASK: usize = Self::TAG_MASK | Self::MARK_BIT;

    pub const FREE_ENTRY_TAG: CppHeapPointerTag = CppHeapPointerTablePayloadTaggingScheme::FREE_ENTRY_TAG;

    pub const EVACUATION_ENTRY_TAG: CppHeapPointerTag = CppHeapPointerTablePayloadTaggingScheme::EVACUATION_ENTRY_TAG;

    #[inline]
    pub unsafe fn untag(self, tag_range: CppHeapPointerTagRange) -> usize {
        if external_pointer_can_be_empty(tag_range) {
            // TODO(saelo): use well-known null entries per type tag instead of a
            // generic null entry. Then this logic can be removed entirely.
            self.untag_allow_null_handle::<{ Self::TAG_MASK }, { Self::TAG_SHIFT }, { Self::PAYLOAD_MASK }, { Self::PAYLOAD_SHIFT }>(tag_range)
        } else {
            self.untag_disallow_null_handle::<{ Self::TAG_MASK }, { Self::TAG_SHIFT }, { Self::PAYLOAD_MASK }, { Self::PAYLOAD_SHIFT }>(tag_range)
        }
    }
}

impl TaggedPayload<ExternalPointerTablePayloadTaggingScheme> {
    pub const TAG_SHIFT: usize = ExternalPointerTablePayloadTaggingScheme::TAG_SHIFT;

    pub const PAYLOAD_SHIFT: usize = ExternalPointerTablePayloadTaggingScheme::PAYLOAD_SHIFT;

    pub const PAYLOAD_MASK: usize = ExternalPointerTablePayloadTaggingScheme::PAYLOAD_MASK;

    pub const TAG_MASK: usize = ExternalPointerTablePayloadTaggingScheme::TAG_MASK;

    pub const MARK_BIT: usize = ExternalPointerTablePayloadTaggingScheme::MARK_BIT;

    pub const TAG_AND_MARK_BIT_MASK: usize = Self::TAG_MASK | Self::MARK_BIT;

    pub const FREE_ENTRY_TAG: ExternalPointerTag = ExternalPointerTablePayloadTaggingScheme::FREE_ENTRY_TAG;

    pub const EVACUATION_ENTRY_TAG: ExternalPointerTag = ExternalPointerTablePayloadTaggingScheme::EVACUATION_ENTRY_TAG;

    #[inline]
    pub unsafe fn untag(self, tag_range: CppHeapPointerTagRange) -> usize {
        if v8_internal::external_pointer_can_be_empty(tag_range) {
            // TODO(saelo): use well-known null entries per type tag instead of a
            // generic null entry. Then this logic can be removed entirely.
            self.untag_allow_null_handle::<{ Self::TAG_MASK }, { Self::TAG_SHIFT }, { Self::PAYLOAD_MASK }, { Self::PAYLOAD_SHIFT }>(tag_range)
        } else {
            self.untag_disallow_null_handle::<{ Self::TAG_MASK }, { Self::TAG_SHIFT }, { Self::PAYLOAD_MASK }, { Self::PAYLOAD_SHIFT }>(tag_range)
        }
    }
}

impl TaggedPayload<TrustedPointerTaggingScheme> {
    pub const TAG_SHIFT: usize = TrustedPointerTaggingScheme::TAG_SHIFT;

    pub const PAYLOAD_SHIFT: usize = TrustedPointerTaggingScheme::PAYLOAD_SHIFT;

    pub const PAYLOAD_MASK: usize = TrustedPointerTaggingScheme::PAYLOAD_MASK;

    pub const TAG_MASK: usize = TrustedPointerTaggingScheme::TAG_MASK;

    pub const MARK_BIT: usize = TrustedPointerTaggingScheme::MARK_BIT;

    pub const TAG_AND_MARK_BIT_MASK: usize = Self::TAG_MASK | Self::MARK_BIT;

    pub const FREE_ENTRY_TAG: TrustedPointerTag = TrustedPointerTaggingScheme::FREE_ENTRY_TAG;

    pub const EVACUATION_ENTRY_TAG: TrustedPointerTag = TrustedPointerTaggingScheme::EVACUATION_ENTRY_TAG;

    #[inline]
    pub unsafe fn untag(self, tag_range: CppHeapPointerTagRange) -> usize {
        if trusted_pointer_tag::external_pointer_can_be_empty(tag_range) {
            // TODO(saelo): use well-known null entries per type tag instead of a
            // generic null entry. Then this logic can be removed entirely.
            self.untag_allow_null_handle::<{ Self::TAG_MASK }, { Self::TAG_SHIFT }, { Self::PAYLOAD_MASK }, { Self::PAYLOAD_SHIFT }>(tag_range)
        } else {
            self.untag_disallow_null_handle::<{ Self::TAG_MASK }, { Self::TAG_SHIFT }, { Self::PAYLOAD_MASK }, { Self::PAYLOAD_SHIFT }>(tag_range)
        }
    }

    #[inline]
    pub unsafe fn set_tag(&self, tag: TrustedPointerTag) {
        self.m().encoded_word =
            (self.encoded_word & !Self::TAG_MASK) | (tag as usize).wrapping_shl(Self::TAG_SHIFT as u32);
    }

    #[inline]
    pub unsafe fn contains_freelist_link(self) -> bool {
        self.is_tagged_with::<{ Self::TAG_MASK }, { Self::TAG_SHIFT }>(Self::FREE_ENTRY_TAG)
    }

    #[inline]
    pub unsafe fn contains_pointer(self) -> bool {
        !self.contains_freelist_link()
            && !self
                .contains_evacuation_entry::<{ Self::TAG_MASK }, { Self::TAG_SHIFT }, { Self::EVACUATION_ENTRY_TAG }>()
    }
}

impl<PayloadTaggingScheme: Copy> TaggedPayload<PayloadTaggingScheme> {
    #[inline]
    pub unsafe fn new<const N: usize, const M: usize>(pointer: usize, tag: u16) -> Self {
        Self { encoded_word: Self::tag::<N, M>(pointer, tag), _of: PhantomData }
    }

    #[inline]
    pub unsafe fn tag<const N: usize, const M: usize>(pointer: usize, tag: u16) -> usize {
        pointer.wrapping_shl(N as u32) | (tag as usize).wrapping_shl(M as u32)
    }

    #[inline]
    pub unsafe fn check_tag<const N: usize, const M: usize>(content: usize, tag_range: CppHeapPointerTagRange) -> bool {
        // TODO(saelo): we should probably also check that the bits that are neither
        // part of the tag nor the payload are zero.
        let tag = (content & N).wrapping_shr(M as u32) as u16;
        tag_range.contains(tag)
    }

    #[inline]
    pub unsafe fn untag_allow_null_handle<const N: usize, const M: usize, const K: usize, const L: usize>(
        self,
        tag_range: CppHeapPointerTagRange,
    ) -> usize {
        let content = self.encoded_word;
        if Self::check_tag::<N, M>(content, tag_range) { (content & K).wrapping_shr(L as u32) } else { NULL_ADDRESS }
    }

    #[inline]
    pub unsafe fn untag_disallow_null_handle<const N: usize, const M: usize, const K: usize, const L: usize>(
        self,
        tag_range: CppHeapPointerTagRange,
    ) -> usize {
        let content = self.encoded_word;
        sbxcheck!(Self::check_tag::<N, M>(content, tag_range), c"CheckTag(content, tag_range)");
        (content & K).wrapping_shr(L as u32)
    }

    #[inline]
    pub unsafe fn untag_2(self, tag: u16) -> usize
    where
        Self: Untag,
    {
        <Self as Untag>::untag(&self, CppHeapPointerTagRange::with_last(tag, tag))
    }

    #[inline]
    pub unsafe fn is_tagged_with_tag_in<const N: usize, const M: usize>(
        self,
        tag_range: CppHeapPointerTagRange,
    ) -> bool {
        Self::check_tag::<N, M>(self.encoded_word, tag_range)
    }

    #[inline]
    pub unsafe fn is_tagged_with<const N: usize, const M: usize>(self, tag: u16) -> bool {
        self.is_tagged_with_tag_in::<N, M>(CppHeapPointerTagRange::new(tag))
    }

    #[inline]
    pub unsafe fn set_mark_bit<const N: usize>(&self) { self.m().encoded_word |= N; }

    #[inline]
    pub unsafe fn clear_mark_bit<const N: usize>(&self) { self.m().encoded_word &= !N; }

    #[inline]
    pub unsafe fn has_mark_bit_set<const N: usize>(self) -> bool { (self.encoded_word & N) != 0 }

    /// Extracts the freelist pointer if this entry is a freelist entry.
    #[inline]
    pub unsafe fn extract_freelist_link<
        const N: usize,
        const M: usize,
        const K: u16,
        const L: usize,
        const N2: usize,
    >(
        self,
    ) -> optional_2<u32> {
        if self.is_tagged_with::<N, M>(K) {
            optional_2::from_value((self.encoded_word & L).wrapping_shr(N2 as u32) as u32)
        } else {
            optional_2::<u32>::from_nullopt_t(NULLOPT)
        }
    }

    #[inline]
    pub unsafe fn extract_tag<const N: usize, const M: usize>(self) -> u16 {
        (self.encoded_word & N).wrapping_shr(M as u32) as u16
    }

    /// Whether this is what fresh memory contains.
    #[inline]
    pub unsafe fn is_zero(self) -> bool { self.encoded_word == 0 }

    #[inline]
    pub unsafe fn contains_evacuation_entry<const N: usize, const M: usize, const K: u16>(self) -> bool {
        self.is_tagged_with::<N, M>(K)
    }

    #[inline]
    pub unsafe fn extract_evacuation_entry_handle_location<const N: u16>(self) -> usize
    where
        Self: Untag,
    {
        self.untag_2(N)
    }
}

rt::forward!(TaggedPayload<CppHeapPointerTablePayloadTaggingScheme> as Untag: untag(self, tag_range: CppHeapPointerTagRange) -> usize = Self::untag);
rt::forward!(TaggedPayload<ExternalPointerTablePayloadTaggingScheme> as Untag: untag(self, tag_range: CppHeapPointerTagRange) -> usize = Self::untag);
rt::forward!(TaggedPayload<TrustedPointerTaggingScheme> as Untag: untag(self, tag_range: CppHeapPointerTagRange) -> usize = Self::untag);

pub trait Untag: Sized {
    unsafe fn untag(&self, tag_range: CppHeapPointerTagRange) -> usize;
}
