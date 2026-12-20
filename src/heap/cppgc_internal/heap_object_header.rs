// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/cppgc-internal/heap-object-header.cc, src/heap/cppgc-internal/heap-object-header.h

use crate::include::cppgc::allocation::MakeGarbageCollectedTraitInternal;
use crate::include::cppgc::internal::api_constants::{kFullyConstructedBitFieldOffsetFromPayload, kFullyConstructedBitMask};
use crate::include::cppgc::internal::member_storage::CompressedPointer;
use crate::include::cppgc::internal::name_trait::{HeapObjectName, HeapObjectNameForUnnamedObject};
use crate::include::cppgc::visitor::Visitor;
use crate::lib::__atomic::atomic_ref::atomic_ref;
use crate::lib::__atomic::memory_order::memory_order_relaxed;
use crate::src::base::bit_field::{
    BitField_bool_0_1_u16, BitField_bool_15_1_u16, BitField_u16_0_14_u16, BitField_usize_1_15_u16, base_kShift_185f4,
};
use crate::src::heap::cppgc_internal::gc_info_table::GlobalGCInfoTable;
use crate::src::heap::cppgc_internal::globals::{kAllocationGranularity, kFreeListGCInfoIndex};
use crate::src::heap::cppgc_internal::heap_base::HeapBase;
use crate::src::heap::cppgc_internal::heap_page::BasePage;

const _: () = assert!(kAllocationGranularity % size_of::<HeapObjectHeader>() == 0);

impl HeapObjectHeader {
    pub unsafe fn CheckApiConstants(this: *mut Self) {
        const { assert!(kFullyConstructedBitMask as i32 == BitField_bool_15_1_u16::base_kMask_783fb as i32) };
        const { assert!(kFullyConstructedBitFieldOffsetFromPayload == size_of::<u16>() + size_of::<u16>()) };
    }

    pub unsafe fn Finalize(this: *mut Self) {
        let gc_info = GlobalGCInfoTable::GCInfoFromIndex(Self::GetGCInfoIndex_0(this));
        if (*gc_info).finalize.is_some() {
            rt::known((*gc_info).finalize)(Self::ObjectStart(this) as *mut rt::c_void);
        }
    }

    pub unsafe fn GetName(this: *const Self) -> HeapObjectName {
        Self::GetName_HeapObjectNameForUnnamedObject(
            this,
            HeapBase::name_of_unnamed_object(BasePage::heap(BasePage::internal_FromPayload_void_ptr_aee38(
                this as *const rt::c_void,
            ))),
        )
    }

    pub unsafe fn GetName_HeapObjectNameForUnnamedObject(
        this: *const Self,
        heap_object_name: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        let gc_info = GlobalGCInfoTable::GCInfoFromIndex(Self::GetGCInfoIndex_0(this));
        rt::known((*gc_info).name)(Self::ObjectStart(this) as *const rt::c_void, heap_object_name)
    }

    pub unsafe fn MarkAsFullyConstructed(this: *mut Self) {
        MakeGarbageCollectedTraitInternal::MarkObjectAsFullyConstructed(Self::ObjectStart(this) as *const rt::c_void);
    }
}

/// HeapObjectHeader contains meta data per object and is prepended to each
/// object.
///
/// +-----------------+------+------------------------------------------+
/// | name            | bits |                                          |
/// +-----------------+------+------------------------------------------+
/// | padding         |   32 | Only present on 64-bit platform.         |
/// +-----------------+------+------------------------------------------+
/// | GCInfoIndex     |   14 |                                          |
/// | unused          |    1 |                                          |
/// | in construction |    1 | In construction encoded as |false|.      |
/// +-----------------+------+------------------------------------------+
/// | size            |   15 | 17 bits because allocations are aligned. |
/// | mark bit        |    1 |                                          |
/// +-----------------+------+------------------------------------------+
///
/// Notes:
/// - See |GCInfoTable| for constraints on GCInfoIndex.
/// - |size| for regular objects is encoded with 15 bits but can actually
///   represent sizes up to |kBlinkPageSize| (2^17) because allocations are
///   always 4 byte aligned (see kAllocationGranularity) on 32bit. 64bit uses
///   8 byte aligned allocations which leaves 1 bit unused.
/// - |size| for large objects is encoded as 0. The size of a large object is
///   stored in |LargeObjectPage::PayloadSize()|.
/// - |mark bit| and |in construction| bits are located in separate 16-bit halves
///    to allow potentially accessing them non-atomically.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapObjectHeader {
    // If cage is enabled, to save on space required by sweeper metadata, we store
    // the list of to-be-finalized objects inlined in HeapObjectHeader.
    pub next_unfinalized_: u32,
    pub encoded_high_: u16,
    pub encoded_low_: u16,
}

impl HeapObjectHeader {
    pub const kLargeObjectSizeInHeader: u16 = 0;
}

pub type HeapObjectHeader_EncodedHalf = u8;
pub mod heap_object_header_encoded_half {
    pub const kLow: u8 = 0;
    pub const kHigh: u8 = 1;
}

impl HeapObjectHeader {
    #[inline]
    pub unsafe fn DecodeSize(encoded: u16) -> usize {
        // Essentially, gets optimized to << 1.
        BitField_usize_1_15_u16::base_decode_u16_ccdd1(encoded).wrapping_mul(kAllocationGranularity)
    }

    #[inline]
    pub unsafe fn EncodeSize(size: usize) -> u16 {
        // Essentially, gets optimized to >> 1.
        BitField_usize_1_15_u16::base_encode_usize_114db(size / kAllocationGranularity)
    }
}

const _: () = assert!(
    kAllocationGranularity == size_of::<HeapObjectHeader>(),
    "sizeof(HeapObjectHeader) must match allocation granularity to guarantee alignment"
);

impl HeapObjectHeader {
    #[inline]
    pub unsafe fn internal_FromObject_void_ptr_e86a1(object: *mut rt::c_void) -> *mut Self {
        (object as *mut u8).offset((size_of::<Self>() as isize).wrapping_neg()) as *mut Self
    }

    #[inline]
    pub unsafe fn internal_FromObject_void_ptr_b0838(object: *const rt::c_void) -> *const Self {
        (object as *const u8).offset((size_of::<Self>() as isize).wrapping_neg()) as *const Self
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, size: usize, gc_info_index: u16) {
        (*this).next_unfinalized_ = 0;
        let header_word = ((BitField_u16_0_14_u16::base_encode_u16_0391f(gc_info_index) as usize) << 32)
            | ((Self::EncodeSize(size) as usize) << 48);
        atomic_ref::<usize>::new_usize_ref(this as *mut usize).base.store_usize(header_word, memory_order_relaxed);
    }

    /// The object starts directly after the HeapObjectHeader.
    #[inline]
    pub unsafe fn ObjectStart(this: *const Self) -> *mut u8 { (this as *mut u8).add(size_of::<Self>()) }

    #[inline]
    pub unsafe fn ObjectEnd_0(this: *const Self) -> *mut u8 { (this as *mut u8).add(Self::AllocatedSize_0(this)) }

    #[inline]
    pub unsafe fn GetGCInfoIndex_1(this: *const Self) -> u16 {
        let encoded = Self::internal_LoadEncoded_const_365_3e925::<1, 2>(this);
        BitField_u16_0_14_u16::base_decode_u16_4acc4(encoded)
    }

    #[inline]
    pub unsafe fn GetGCInfoIndex_0(this: *const Self) -> u16 {
        let encoded = Self::internal_LoadEncoded_const_365_6af37::<1>(this);
        BitField_u16_0_14_u16::base_decode_u16_4acc4(encoded)
    }

    #[inline]
    pub unsafe fn AllocatedSize_1(this: *const Self) -> usize {
        // Size is immutable after construction while either marking or sweeping
        // is running so relaxed load (if mode == kAtomic) is enough.
        let encoded_low_value = Self::internal_LoadEncoded_const_365_3e925::<0, 0>(this);
        let size = Self::DecodeSize(encoded_low_value);
        size
    }

    #[inline]
    pub unsafe fn AllocatedSize_0(this: *const Self) -> usize {
        // Size is immutable after construction while either marking or sweeping
        // is running so relaxed load (if mode == kAtomic) is enough.
        let encoded_low_value = Self::internal_LoadEncoded_const_365_6af37::<0>(this);
        let size = Self::DecodeSize(encoded_low_value);
        size
    }

    #[inline]
    pub unsafe fn SetAllocatedSize(this: *mut Self, size: usize) {
        // The object may be marked (i.e. old, in case young generation is enabled).
        // Make sure to not overwrite the mark bit.
        (*this).encoded_low_ &=
            !BitField_usize_1_15_u16::base_encode_usize_114db(BitField_usize_1_15_u16::base_kMax_3ca1b as usize);
        (*this).encoded_low_ |= Self::EncodeSize(size);
    }

    #[inline]
    pub unsafe fn ObjectSize_1(this: *const Self) -> usize {
        // The following DCHECK also fails for large objects.
        Self::AllocatedSize_1(this).wrapping_sub(size_of::<Self>())
    }

    #[inline]
    pub unsafe fn ObjectSize_0(this: *const Self) -> usize {
        // The following DCHECK also fails for large objects.
        Self::AllocatedSize_0(this).wrapping_sub(size_of::<Self>())
    }

    #[inline]
    pub unsafe fn IsLargeObject_1(this: *const Self) -> bool {
        Self::AllocatedSize_1(this) == Self::kLargeObjectSizeInHeader as usize
    }

    #[inline]
    pub unsafe fn IsLargeObject_0(this: *const Self) -> bool {
        Self::AllocatedSize_0(this) == Self::kLargeObjectSizeInHeader as usize
    }

    pub unsafe fn IsInConstruction_1(this: *const Self) -> bool {
        let encoded = Self::internal_LoadEncoded_const_365_3e925::<1, 2>(this);
        !BitField_bool_15_1_u16::base_decode_u16_f6653::<{ BitField_bool_15_1_u16::base_kMask_783fb }>(encoded)
    }

    pub unsafe fn IsInConstruction_0(this: *const Self) -> bool {
        let encoded = Self::internal_LoadEncoded_const_365_6af37::<1>(this);
        !BitField_bool_15_1_u16::base_decode_u16_f6653::<{ BitField_bool_15_1_u16::base_kMask_783fb }>(encoded)
    }

    // Use MarkObjectAsFullyConstructed() to mark an object as being constructed.

    pub unsafe fn IsMarked_1(this: *const Self) -> bool {
        let encoded = Self::internal_LoadEncoded_const_365_3e925::<0, 0>(this);
        BitField_bool_0_1_u16::base_decode_u16_f6653::<{ BitField_bool_0_1_u16::base_kMask_75c89 }>(encoded)
    }

    pub unsafe fn IsMarked_0(this: *const Self) -> bool {
        let encoded = Self::internal_LoadEncoded_const_365_6af37::<0>(this);
        BitField_bool_0_1_u16::base_decode_u16_f6653::<{ BitField_bool_0_1_u16::base_kMask_75c89 }>(encoded)
    }

    pub unsafe fn Unmark_1(this: *mut Self) {
        Self::StoreEncoded_1_0_0(
            this,
            BitField_bool_0_1_u16::base_encode_bool_8529b::<{ base_kShift_185f4 }>(false),
            BitField_bool_0_1_u16::base_kMask_75c89,
        );
    }

    pub unsafe fn Unmark_0(this: *mut Self) {
        Self::StoreEncoded_0_0_0(
            this,
            BitField_bool_0_1_u16::base_encode_bool_8529b::<{ base_kShift_185f4 }>(false),
            BitField_bool_0_1_u16::base_kMask_75c89,
        );
    }

    #[inline]
    pub unsafe fn TryMarkAtomic(this: *mut Self) -> bool {
        let atomic_encoded = atomic_ref::<u16>::new_u16_ref(&raw mut (*this).encoded_low_);
        let mut old_value = atomic_encoded.base.__Cr_load_memory_order_const_f28b1(memory_order_relaxed);
        let new_value = old_value | BitField_bool_0_1_u16::base_encode_bool_8529b::<{ base_kShift_185f4 }>(true);
        if new_value == old_value {
            return false;
        }
        atomic_encoded.base.compare_exchange_strong(&raw mut old_value, new_value, memory_order_relaxed)
    }

    #[inline]
    pub unsafe fn MarkNonAtomic(this: *mut Self) {
        (*this).encoded_low_ |= BitField_bool_0_1_u16::base_encode_bool_8529b::<{ base_kShift_185f4 }>(true);
    }

    pub unsafe fn IsYoung_0(this: *const Self) -> bool { !Self::IsMarked_0(this) }

    pub unsafe fn IsFree_1(this: *const Self) -> bool { Self::GetGCInfoIndex_1(this) == kFreeListGCInfoIndex }

    pub unsafe fn IsFree_0(this: *const Self) -> bool { Self::GetGCInfoIndex_0(this) == kFreeListGCInfoIndex }

    #[inline]
    pub unsafe fn IsFinalizable(this: *const Self) -> bool {
        let gc_info = GlobalGCInfoTable::GCInfoFromIndex(Self::GetGCInfoIndex_0(this));
        (*gc_info).finalize.is_some()
    }

    #[inline]
    pub unsafe fn SetNextUnfinalized(this: *mut Self, next: *mut Self) {
        (*this).next_unfinalized_ = CompressedPointer::Compress(next as *const rt::c_void);
    }

    #[inline]
    pub unsafe fn GetNextUnfinalized(self, cage_base_or_mask: usize) -> *mut Self {
        CompressedPointer::Decompress_usize(self.next_unfinalized_, cage_base_or_mask) as *mut Self
    }

    pub unsafe fn TraceImpl_1(this: *const Self, visitor: *mut Visitor) {
        let gc_info = GlobalGCInfoTable::GCInfoFromIndex(Self::GetGCInfoIndex_1(this));
        rt::known((*gc_info).trace)(visitor, Self::ObjectStart(this) as *const rt::c_void);
    }

    pub unsafe fn TraceImpl_0(this: *const Self, visitor: *mut Visitor) {
        let gc_info = GlobalGCInfoTable::GCInfoFromIndex(Self::GetGCInfoIndex_0(this));
        rt::known((*gc_info).trace)(visitor, Self::ObjectStart(this) as *const rt::c_void);
    }

    #[inline]
    pub unsafe fn internal_LoadEncoded_const_365_3e925<const PART: u8, const MEMORY_ORDER: u32>(
        this: *const Self,
    ) -> u16 {
        let half: *const u16 = if PART == heap_object_header_encoded_half::kLow {
            &raw const (*this).encoded_low_
        } else {
            &raw const (*this).encoded_high_
        };
        atomic_ref::<u16>::new_u16_ref(half as *mut u16).base.__Cr_load_memory_order_const_f28b1(MEMORY_ORDER)
    }

    #[inline]
    pub unsafe fn internal_LoadEncoded_const_365_6af37<const PART: u8>(this: *const Self) -> u16 {
        let half: *const u16 = if PART == heap_object_header_encoded_half::kLow {
            &raw const (*this).encoded_low_
        } else {
            &raw const (*this).encoded_high_
        };
        *half
    }

    #[inline]
    pub unsafe fn StoreEncoded_1_0_0(this: *mut Self, bits: u16, mask: u16) {
        // Caveat: Not all changes to HeapObjectHeader's bitfields go through
        // StoreEncoded. The following have their own implementations and need to be
        // kept in sync:
        // - HeapObjectHeader::TryMarkAtomic
        // - MarkObjectAsFullyConstructed (API)
        let half: *mut u16 = if 0 == heap_object_header_encoded_half::kLow {
            &raw mut (*this).encoded_low_
        } else {
            &raw mut (*this).encoded_high_
        };
        // We don't perform CAS loop here assuming that only none of the info that
        // shares the same encoded halfs change at the same time.
        let atomic_encoded = atomic_ref::<u16>::new_u16_ref(half);
        let mut value = atomic_encoded.base.__Cr_load_memory_order_const_f28b1(memory_order_relaxed);
        value = (value & !mask) | bits;
        atomic_encoded.base.store_u16(value, 0);
    }

    #[inline]
    pub unsafe fn StoreEncoded_0_0_0(this: *mut Self, bits: u16, mask: u16) {
        // Caveat: Not all changes to HeapObjectHeader's bitfields go through
        // StoreEncoded. The following have their own implementations and need to be
        // kept in sync:
        // - HeapObjectHeader::TryMarkAtomic
        // - MarkObjectAsFullyConstructed (API)
        let half: *mut u16 = if 0 == heap_object_header_encoded_half::kLow {
            &raw mut (*this).encoded_low_
        } else {
            &raw mut (*this).encoded_high_
        };
        *half = (*half & !mask) | bits;
    }
}
