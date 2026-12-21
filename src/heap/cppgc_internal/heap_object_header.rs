// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/cppgc-internal/heap-object-header.cc, src/heap/cppgc-internal/heap-object-header.h

use crate::include::cppgc::allocation::MakeGarbageCollectedTraitInternal;
use crate::include::cppgc::internal::api_constants::{
    FULLY_CONSTRUCTED_BIT_FIELD_OFFSET_FROM_PAYLOAD, FULLY_CONSTRUCTED_BIT_MASK,
};
use crate::include::cppgc::internal::member_storage::CompressedPointer;
use crate::include::cppgc::internal::name_trait::{HeapObjectName, HeapObjectNameForUnnamedObject};
use crate::include::cppgc::visitor::Visitor;
use crate::lib::atomic::{MEMORY_ORDER_RELAXED, __atomic_ref_base, atomic_ref, memory_order_};
use crate::src::base::bit_field::{BIT_FIELD_SHIFT_0, BitField};
use crate::src::heap::cppgc_internal::gc_info_table::GlobalGCInfoTable;
use crate::src::heap::cppgc_internal::globals::{ALLOCATION_GRANULARITY, AccessMode, FREE_LIST_GC_INFO_INDEX};
use crate::src::heap::cppgc_internal::heap_page::BasePage;
use rt::{Place as _, Ptr, Text as _};
#[cfg(feature = "dchecks")]
use crate::{include::cppgc::internal::gc_info::MAX_GC_INFO_INDEX};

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
///   always 4 byte aligned (see ALLOCATION_GRANULARITY) on 32bit. 64bit uses
///   8 byte aligned allocations which leaves 1 bit unused.
/// - |size| for large objects is encoded as 0. The size of a large object is
///   stored in |LargeObjectPage::payload_size()|.
/// - |mark bit| and |in construction| bits are located in separate 16-bit halves
///    to allow potentially accessing them non-atomically.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapObjectHeader {
    // If cage is enabled, to save on space required by sweeper metadata, we store
    // the list of to-be-finalized objects inlined in HeapObjectHeader.
    pub next_unfinalized: u32,
    pub encoded_high: u16,
    pub encoded_low: u16,
}

#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum EncodedHalf {
    Low,
    High,
}

impl HeapObjectHeader {
    pub const LARGE_OBJECT_SIZE_IN_HEADER: u16 = 0;
}

impl EncodedHalf {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn from_raw(number: u8) -> Self {
        if number > Self::High as u8 {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

impl HeapObjectHeader {
    #[inline]
    pub unsafe fn decode_size(encoded: u16) -> usize {
        // Essentially, gets optimized to << 1.
        BitField::<usize, 1, 15, u16>::decode(encoded).wrapping_mul(ALLOCATION_GRANULARITY)
    }

    #[inline]
    pub unsafe fn encode_size(size: usize) -> u16 {
        // Essentially, gets optimized to >> 1.
        BitField::<usize, 1, 15, u16>::encode(size / ALLOCATION_GRANULARITY)
    }
}

const _: () = assert!(
    ALLOCATION_GRANULARITY == size_of::<HeapObjectHeader>(),
    "sizeof(HeapObjectHeader) must match allocation granularity to guarantee alignment"
);

impl HeapObjectHeader {
    #[inline]
    pub unsafe fn from_object_mut(object: Ptr<rt::c_void>) -> Ptr<Self> {
        object.cast::<u8>().offset((size_of::<Self>() as isize).wrapping_neg()).cast()
    }

    #[inline]
    pub unsafe fn from_object(object: Ptr<rt::c_void>) -> Ptr<Self> {
        object.cast::<u8>().offset((size_of::<Self>() as isize).wrapping_neg()).cast()
    }

    #[inline]
    pub unsafe fn construct(&self, size: usize, gc_info_index: u16) {
        self.m().next_unfinalized = 0;
        rt::dcheck!(gc_info_index < MAX_GC_INFO_INDEX);
        rt::dcheck!(0 == (size & (size_of::<Self>() - 1)));
        // DCHECK_GE(MAX_SIZE, size);
        let header_word = ((BitField::<u16, 0, 14, u16>::encode(gc_info_index) as usize) << 32)
            | ((Self::encode_size(size) as usize) << 48);
        __atomic_ref_base::<usize>::store(
            atomic_ref::<usize>::new::<8>(self.p().cast()).base,
            header_word,
            MEMORY_ORDER_RELAXED,
        );
        // DCHECK(is_in_construction());
    }

    /// The object starts directly after the HeapObjectHeader.
    #[inline]
    pub unsafe fn object_start(&self) -> Ptr<u8> { self.p().cast::<u8>().add(size_of::<Self>()) }

    #[inline]
    // DCHECK(!is_large_object<mode>());
    pub unsafe fn object_end(&self) -> Ptr<u8> {
        self.p().cast::<u8>().add(self.allocated_size::<{ AccessMode::NonAtomic as u8 }>())
    }

    #[inline]
    pub unsafe fn get_gc_info_index<const MODE: u8>(&self) -> u16
    where
        Self: LoadEncoded<MODE, { EncodedHalf::High as u8 }, { memory_order_::ACQUIRE }>,
    {
        let encoded =
            <Self as LoadEncoded<MODE, { EncodedHalf::High as u8 }, { memory_order_::ACQUIRE }>>::load_encoded(self);
        BitField::<u16, 0, 14, u16>::decode(encoded)
    }

    #[inline]
    pub unsafe fn allocated_size<const MODE: u8>(&self) -> usize
    where
        Self: LoadEncoded<MODE, { EncodedHalf::Low as u8 }, { memory_order_::RELAXED }>,
    {
        // Size is immutable after construction while either marking or sweeping
        // is running so relaxed load (if mode == Atomic) is enough.
        let encoded_low_value =
            <Self as LoadEncoded<MODE, { EncodedHalf::Low as u8 }, { memory_order_::RELAXED }>>::load_encoded(self);
        let size = Self::decode_size(encoded_low_value);
        size
    }

    #[inline]
    pub unsafe fn object_size<const MODE: u8>(&self) -> usize
    where
        Self: LoadEncoded<MODE, { EncodedHalf::Low as u8 }, { memory_order_::RELAXED }>,
    {
        // The following DCHECK also fails for large objects.
        // DCHECK_GT(allocated_size<mode>(), sizeof(HeapObjectHeader));
        self.allocated_size::<MODE>().wrapping_sub(size_of::<Self>())
    }

    #[inline]
    pub unsafe fn is_large_object<const MODE: u8>(&self) -> bool
    where
        Self: LoadEncoded<MODE, { EncodedHalf::Low as u8 }, { memory_order_::RELAXED }>,
    {
        self.allocated_size::<MODE>() == Self::LARGE_OBJECT_SIZE_IN_HEADER as usize
    }

    pub unsafe fn is_in_construction<const MODE: u8>(&self) -> bool
    where
        Self: LoadEncoded<MODE, { EncodedHalf::High as u8 }, { memory_order_::ACQUIRE }>,
    {
        let encoded =
            <Self as LoadEncoded<MODE, { EncodedHalf::High as u8 }, { memory_order_::ACQUIRE }>>::load_encoded(self);
        !BitField::<bool, 15, 1, u16>::decode::<{ BitField::<bool, 15, 1, u16>::MASK_BOOL }>(encoded)
    }

    // Use mark_object_as_fully_constructed() to mark an object as being constructed.

    pub unsafe fn is_marked<const MODE: u8>(&self) -> bool
    where
        Self: LoadEncoded<MODE, { EncodedHalf::Low as u8 }, { memory_order_::RELAXED }>,
    {
        let encoded =
            <Self as LoadEncoded<MODE, { EncodedHalf::Low as u8 }, { memory_order_::RELAXED }>>::load_encoded(self);
        BitField::<bool, 0, 1, u16>::decode::<{ BitField::<bool, 0, 1, u16>::MASK_BOOL }>(encoded)
    }

    pub unsafe fn unmark<const MODE: u8>(&self)
    where
        Self: StoreEncoded<MODE>,
    {
        // DCHECK(is_marked<mode>());
        <Self as StoreEncoded<MODE>>::store_encoded(
            self,
            BitField::<bool, 0, 1, u16>::encode::<{ BIT_FIELD_SHIFT_0 }>(false),
            BitField::<bool, 0, 1, u16>::MASK_BOOL,
        );
    }

    pub unsafe fn is_free<const MODE: u8>(&self) -> bool
    where
        Self: LoadEncoded<MODE, { EncodedHalf::High as u8 }, { memory_order_::ACQUIRE }>,
    {
        self.get_gc_info_index::<MODE>() == FREE_LIST_GC_INFO_INDEX
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn trace_impl<const MODE: u8>(&self, visitor: Ptr<Visitor>)
    where
        Self: LoadEncoded<MODE, { EncodedHalf::High as u8 }, { memory_order_::ACQUIRE }>,
    {
        let gc_info = GlobalGCInfoTable::gc_info_from_index(self.get_gc_info_index::<MODE>());
        rt::known(gc_info.trace)(visitor.raw(), self.object_start().raw() as *const rt::c_void);
    }

    #[inline]
    pub unsafe fn load_encoded<const PART: u8, const MEMORY_ORDER: u32>(&self) -> u16 {
        let half: Ptr<u16> = if PART == EncodedHalf::Low as u8 { self.encoded_low.p() } else { self.encoded_high.p() };
        __atomic_ref_base::<u16>::load(atomic_ref::new::<2>(half).base, MEMORY_ORDER)
    }

    #[inline]
    pub unsafe fn load_encoded_non_atomic<const PART: u8>(&self) -> u16 {
        let half: Ptr<u16> = if PART == EncodedHalf::Low as u8 { self.encoded_low.p() } else { self.encoded_high.p() };
        *half
    }
}

pub trait LoadEncoded<const A0: u8, const PART: u8, const MEMORY_ORDER: u32>: Sized {
    unsafe fn load_encoded(&self) -> u16;
}

impl HeapObjectHeader {
    #[inline]
    pub unsafe fn set_allocated_size(&self, size: usize) {
        // The object may be marked (i.e. old, in case young generation is enabled).
        // Make sure to not overwrite the mark bit.
        self.m().encoded_low &= !BitField::<usize, 1, 15, u16>::encode(BitField::<usize, 1, 15, u16>::MAX as usize);
        self.m().encoded_low |= Self::encode_size(size);
    }
}

pub trait StoreEncoded<const MODE: u8>: Sized {
    unsafe fn store_encoded(&self, bits: u16, mask: u16);
}

impl HeapObjectHeader {
    #[inline]
    pub unsafe fn try_mark_atomic(&self) -> bool {
        let atomic_encoded = atomic_ref::new::<2>(self.encoded_low.p());
        let mut old_value = __atomic_ref_base::<u16>::load(atomic_encoded.base, MEMORY_ORDER_RELAXED);
        let new_value = old_value | BitField::<bool, 0, 1, u16>::encode::<{ BIT_FIELD_SHIFT_0 }>(true);
        if new_value == old_value {
            return false;
        }
        atomic_encoded.compare_exchange_strong(old_value.p(), new_value, MEMORY_ORDER_RELAXED)
    }

    #[inline]
    pub unsafe fn mark_non_atomic(&self) {
        // DCHECK(!is_marked<AccessMode::NonAtomic>());
        self.m().encoded_low |= BitField::<bool, 0, 1, u16>::encode::<{ BIT_FIELD_SHIFT_0 }>(true);
    }

    pub unsafe fn is_young(&self) -> bool { !self.is_marked::<{ AccessMode::NonAtomic as u8 }>() }

    #[inline]
    pub unsafe fn is_finalizable(&self) -> bool {
        let gc_info =
            GlobalGCInfoTable::gc_info_from_index(self.get_gc_info_index::<{ AccessMode::NonAtomic as u8 }>());
        gc_info.finalize.is_some()
    }

    #[inline]
    pub unsafe fn set_next_unfinalized(&self, next: Ptr<Self>) {
        self.m().next_unfinalized = CompressedPointer::compress(next.cast());
    }

    #[inline]
    // DCHECK(cage_base_or_mask);
    // DCHECK_EQ(api_constants::CAGED_HEAP_RESERVATION_ALIGNMENT - 1,
    //     CagedHeap::offset_from_address(reinterpret_cast<void*>(cage_base_or_mask)));
    pub unsafe fn get_next_unfinalized(self, cage_base_or_mask: usize) -> Ptr<Self> {
        CompressedPointer::decompress_with_base(self.next_unfinalized, cage_base_or_mask).cast()
    }
}

impl<const PART: u8, const MEMORY_ORDER: u32> LoadEncoded<{ AccessMode::Atomic as u8 }, PART, MEMORY_ORDER>
    for HeapObjectHeader
{
    #[inline(always)]
    unsafe fn load_encoded(&self) -> u16 { HeapObjectHeader::load_encoded::<PART, MEMORY_ORDER>(self) }
}

impl<const PART: u8, const N: u32> LoadEncoded<{ AccessMode::NonAtomic as u8 }, PART, N> for HeapObjectHeader {
    #[inline(always)]
    unsafe fn load_encoded(&self) -> u16 { HeapObjectHeader::load_encoded_non_atomic::<PART>(self) }
}

impl HeapObjectHeader {
    #[inline]
    pub unsafe fn store_encoded_atomic(&self, bits: u16, mask: u16) {
        // Caveat: Not all changes to HeapObjectHeader's bitfields go through
        // StoreEncoded. The following have their own implementations and need to be
        // kept in sync:
        // - HeapObjectHeader::try_mark_atomic
        // - mark_object_as_fully_constructed (API)
        // DCHECK_EQ(0u, bits & ~mask);
        let half: Ptr<u16> =
            if EncodedHalf::Low == EncodedHalf::Low { self.encoded_low.p() } else { self.encoded_high.p() };
        // We don't perform CAS loop here assuming that only none of the info that
        // shares the same encoded halfs change at the same time.
        let atomic_encoded = atomic_ref::new::<2>(half);
        let mut value = __atomic_ref_base::<u16>::load(atomic_encoded.base, MEMORY_ORDER_RELAXED);
        value = (value & !mask) | bits;
        __atomic_ref_base::<u16>::store(atomic_encoded.base, value, memory_order_::RELAXED);
    }

    #[inline]
    pub unsafe fn store_encoded_non_atomic(&self, bits: u16, mask: u16) {
        // Caveat: Not all changes to HeapObjectHeader's bitfields go through
        // StoreEncoded. The following have their own implementations and need to be
        // kept in sync:
        // - HeapObjectHeader::try_mark_atomic
        // - mark_object_as_fully_constructed (API)
        // DCHECK_EQ(0u, bits & ~mask);
        let half: Ptr<u16> =
            if EncodedHalf::Low == EncodedHalf::Low { self.encoded_low.p() } else { self.encoded_high.p() };
        *half.m() = (*half & !mask) | bits;
    }
}

rt::forward!(HeapObjectHeader as StoreEncoded<{ AccessMode::Atomic as u8 }>: store_encoded(&self, bits: u16, mask: u16) = Self::store_encoded_atomic);
rt::forward!(HeapObjectHeader as StoreEncoded<{ AccessMode::NonAtomic as u8 }>: store_encoded(&self, bits: u16, mask: u16) = Self::store_encoded_non_atomic);

const _: () = assert!(ALLOCATION_GRANULARITY % size_of::<HeapObjectHeader>() == 0);

impl HeapObjectHeader {
    pub unsafe fn check_api_constants(&self) {
        const { assert!(FULLY_CONSTRUCTED_BIT_MASK as i32 == BitField::<bool, 15, 1, u16>::MASK_BOOL as i32) };
        const { assert!(FULLY_CONSTRUCTED_BIT_FIELD_OFFSET_FROM_PAYLOAD == size_of::<u16>() + size_of::<u16>()) };
    }

    pub unsafe fn finalize(&self) {
        let gc_info =
            GlobalGCInfoTable::gc_info_from_index(self.get_gc_info_index::<{ AccessMode::NonAtomic as u8 }>());
        if gc_info.finalize.is_some() {
            rt::known(gc_info.finalize)(self.object_start().raw() as *mut rt::c_void);
        }
    }

    pub unsafe fn get_name(&self) -> HeapObjectName {
        self.get_name_with_heap_object_name(BasePage::from_payload(self.p().cast()).heap().name_of_unnamed_object())
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn get_name_with_heap_object_name(
        &self,
        heap_object_name: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        let gc_info =
            GlobalGCInfoTable::gc_info_from_index(self.get_gc_info_index::<{ AccessMode::NonAtomic as u8 }>());
        rt::known(gc_info.name)(self.object_start().raw() as *const rt::c_void, heap_object_name as u8)
    }

    pub unsafe fn mark_as_fully_constructed(&self) {
        MakeGarbageCollectedTraitInternal::mark_object_as_fully_constructed(self.object_start().cast());
    }
}

#[cfg(feature = "libv8.so")]
#[path = "../../../embed/src/heap/cppgc_internal/heap_object_header.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
