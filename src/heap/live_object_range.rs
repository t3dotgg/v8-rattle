// Copyright 2024 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/live-object-range-inl.h, src/heap/live-object-range.h

use crate::include::v8_internal::kNullAddress;
use crate::lib::__utility::pair::{__Cr_make_pair_T_T_525_9be21, pair_36a5, pair_Tagged_Map_SafeHeapObjectSize};
use crate::opaque::HeapObjectSizeTag;
use crate::src::base::bits::CountTrailingZeros_usize_64;
use crate::src::base::logging::V8_Fatal;
use crate::src::base::strong_alias::StrongAlias;
use crate::src::common::globals::{PtrComprCageBase, kAcquireLoad, kTaggedSize};
use crate::src::copies::base::logging::CmpNEImpl_i32_i32;
use crate::src::heap::base_page::BasePage;
use crate::src::heap::heap::Heap;
use crate::src::heap::marking::MarkingBitmap;
use crate::src::heap::memory_chunk::MemoryChunk;
use crate::src::heap::mutable_page::MutablePage;
use crate::src::heap::normal_page::NormalPage;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::instance_type::{IsFreeSpaceOrFiller, IsJSObjectMap};
use crate::src::objects::map::Map;
use crate::src::objects::objects::kVariableSizeSentinel;
use crate::src::objects::tagged::{Tagged_HeapObject, internal_Tagged_c3d49};

impl<const kConcurrencyMode: u8> LiveObjectRange_iterator<kConcurrencyMode> {
    // Include the non-inl header before the rest of the headers.

    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            page_: std::ptr::null::<NormalPage>(),
            cells_: std::ptr::null::<usize>(),
            cage_base_: PtrComprCageBase::new(kNullAddress),
            current_cell_index_: 0,
            current_cell_: 0,
            current_object_: Tagged_HeapObject::new(),
            current_map_: internal_Tagged_c3d49::<Map, Tagged_HeapObject>::new(),
            current_size_: 0,
        }
    }

    #[inline]
    pub unsafe fn op_eq(this: *const Self, other: Self) -> bool {
        (*this).current_object_.base.op_eq::<1>(other.current_object_.base)
    }

    #[inline]
    pub unsafe fn op_ne(this: *const Self, other: Self) -> bool { !Self::op_eq(this, other) }

    #[inline]
    pub unsafe fn op_deref(this: *mut Self) -> pair_36a5 {
        __Cr_make_pair_T_T_525_9be21::<Tagged_HeapObject, StrongAlias<HeapObjectSizeTag, u32>>(
            (*this).current_object_,
            StrongAlias::<HeapObjectSizeTag, u32>::base_new_T_feac3((*this).current_size_),
        )
    }
}

impl LiveObjectRange_iterator<1> {
    #[inline]
    pub unsafe fn internal_ctor_NormalPage_ptr_95967(this: *mut Self, page: *const NormalPage) {
        (*this).page_ = page;
        (*this).cells_ = MarkingBitmap::cells_const(MutablePage::marking_bitmap_const(page as *const MutablePage));
        (*this).cage_base_ = PtrComprCageBase::new_Isolate_ptr(Heap::isolate(BasePage::heap(page as *const BasePage)));
        (*this).current_cell_index_ =
            MarkingBitmap::IndexToCell(MarkingBitmap::AddressToIndex(BasePage::area_start(page as *const BasePage)));
        (*this).current_cell_ = *(*this).cells_.offset((*this).current_cell_index_ as isize);
        (*this).current_object_ = Tagged_HeapObject::new();
        (*this).current_map_ = internal_Tagged_c3d49::<Map, Tagged_HeapObject>::new();
        (*this).current_size_ = 0;
        Self::internal_AdvanceToNextValidObject_842f8(this);
    }

    #[inline]
    pub unsafe fn internal_op_inc_ea138(this: *mut Self) -> *mut Self {
        Self::internal_AdvanceToNextValidObject_842f8(this);
        this
    }

    #[inline]
    pub unsafe fn internal_AdvanceToNextValidObject_842f8(this: *mut Self) {
        // If we found a regular object we are done. In case of free space, we
        // need to continue.
        //
        // Reading the instance type of the map is safe here even in the presence
        // of the mutator writing a new Map because Map objects are published with
        // release stores (or are otherwise read-only) and in concurrent mode the map
        // is retrieved in `ReadMapAndSize()` using an acquire load.
        while Self::internal_AdvanceToNextMarkedObject_3b28e(this) && IsFreeSpaceOrFiller((*this).current_map_) {}
    }

    #[inline]
    pub unsafe fn internal_AdvanceToNextMarkedObject_3b28e(this: *mut Self) -> bool {
        // The following block moves the iterator to the next cell from the current
        // object. This means skipping all possibly set mark bits (in case of black
        // allocation).
        if !(*this).current_object_.is_null() {
            // Compute an end address that is inclusive. This allows clearing the cell
            // up and including the end address. This works for one word fillers as
            // well as other objects.
            let next_object = (*this).current_object_.address().wrapping_add((*this).current_size_ as usize);
            (*this).current_object_ = Tagged_HeapObject::new();
            if MemoryChunk::IsAligned(next_object) {
                return false;
            }
            // Area end may not be exactly aligned to kAlignment. We don't need to bail
            // out for area_end() though as we are guaranteed to have a bit for the
            // whole page.
            // Move to the corresponding cell of the end index.
            let next_markbit_index = MarkingBitmap::AddressToIndex(next_object);
            (*this).current_cell_index_ = MarkingBitmap::IndexToCell(next_markbit_index);
            // Mask out lower addresses in the cell.
            let mask = MarkingBitmap::IndexInCellMask(next_markbit_index);
            (*this).current_cell_ =
                *(*this).cells_.offset((*this).current_cell_index_ as isize) & !mask.wrapping_sub(1);
        }
        // The next block finds any marked object starting from the current cell.
        let chunk = BasePage::Chunk_const((*this).page_ as *const BasePage);
        loop {
            if (*this).current_cell_ != 0 {
                let trailing_zeros = CountTrailingZeros_usize_64((*this).current_cell_);
                let current_cell_base =
                    MemoryChunk::address(chunk).wrapping_add(MarkingBitmap::CellToBase((*this).current_cell_index_));
                let object_address =
                    current_cell_base.wrapping_add(trailing_zeros.wrapping_mul(kTaggedSize as u32) as usize);
                // The object may be a filler which we want to skip.
                (*this).current_object_ = HeapObject::FromAddress(object_address);
                let map_and_size = Self::internal_ReadMapAndSize_Tagged_HeapObject_5a535((*this).current_object_);
                (*this).current_map_ = map_and_size.first;
                (*this).current_size_ =
                    *StrongAlias::<HeapObjectSizeTag, u32>::value_const(&raw const map_and_size.second);
                rt::check!(
                    BasePage::ContainsLimit(
                        (*this).page_ as *const BasePage,
                        object_address.wrapping_add((*this).current_size_ as usize)
                    ),
                    V8_Fatal,
                    c"page_->ContainsLimit(object_address + current_size_)"
                );
                return true;
            }
            (*this).current_cell_index_ = (*this).current_cell_index_.wrapping_add(1);
            if (*this).current_cell_index_ as usize >= MarkingBitmap::kCellsCount {
                break;
            }
            (*this).current_cell_ = *(*this).cells_.offset((*this).current_cell_index_ as isize);
        }
        false
    }

    #[inline]
    pub unsafe fn internal_ReadMapAndSize_Tagged_HeapObject_5a535(
        object: Tagged_HeapObject,
    ) -> pair_Tagged_Map_SafeHeapObjectSize {
        let mut map = HeapObject::map_AcquireLoadTag(object.op_arrow(), kAcquireLoad);
        loop {
            if !IsJSObjectMap(map) {
                let a_2 = HeapObject::SafeSizeFromMap(object.op_arrow(), map);
                return pair_Tagged_Map_SafeHeapObjectSize::__Cr_new_T_T_155_a811d(map, a_2);
            }
            let raw_size = Map::instance_size_AcquireLoadTag(map.op_arrow(), kAcquireLoad);
            let _cmp = CmpNEImpl_i32_i32(raw_size, kVariableSizeSentinel);
            rt::check!(_cmp, V8_Fatal, c"raw_size != kVariableSizeSentinel");
            // Between loading `map` above and reading its `instance_size` here,
            // `object` may have migrated to a different map that keeps the full size
            // while in-object slack tracking shrank `map` in-place. Because slack
            // tracking updates `instance_size` with a release store and `raw_size`
            // was read with an acquire load, a relaxed reload of `object->map` here
            // is guaranteed to observe any migration that happened before `map`
            // shrank.
            let confirmed_map = HeapObject::map_AcquireLoadTag(object.op_arrow(), kAcquireLoad);
            if confirmed_map.base.base.op_eq::<1>(map.base.base) {
                return pair_Tagged_Map_SafeHeapObjectSize::__Cr_new_T_T_155_a811d(
                    map,
                    StrongAlias::<HeapObjectSizeTag, u32>::base_new_T_68e01(raw_size as u32),
                );
            }
            map = confirmed_map;
        }
    }
}

impl LiveObjectRange_iterator<0> {
    #[inline]
    pub unsafe fn internal_ctor_NormalPage_ptr_62c89(this: *mut Self, page: *const NormalPage) {
        (*this).page_ = page;
        (*this).cells_ = MarkingBitmap::cells_const(MutablePage::marking_bitmap_const(page as *const MutablePage));
        (*this).cage_base_ = PtrComprCageBase::new_Isolate_ptr(Heap::isolate(BasePage::heap(page as *const BasePage)));
        (*this).current_cell_index_ =
            MarkingBitmap::IndexToCell(MarkingBitmap::AddressToIndex(BasePage::area_start(page as *const BasePage)));
        (*this).current_cell_ = *(*this).cells_.offset((*this).current_cell_index_ as isize);
        (*this).current_object_ = Tagged_HeapObject::new();
        (*this).current_map_ = internal_Tagged_c3d49::<Map, Tagged_HeapObject>::new();
        (*this).current_size_ = 0;
        Self::internal_AdvanceToNextValidObject_2f327(this);
    }

    #[inline]
    pub unsafe fn internal_op_inc_a3102(this: *mut Self) -> *mut Self {
        Self::internal_AdvanceToNextValidObject_2f327(this);
        this
    }

    #[inline]
    pub unsafe fn internal_AdvanceToNextValidObject_2f327(this: *mut Self) {
        // If we found a regular object we are done. In case of free space, we
        // need to continue.
        //
        // Reading the instance type of the map is safe here even in the presence
        // of the mutator writing a new Map because Map objects are published with
        // release stores (or are otherwise read-only) and in concurrent mode the map
        // is retrieved in `ReadMapAndSize()` using an acquire load.
        while Self::internal_AdvanceToNextMarkedObject_6c0ee(this) && IsFreeSpaceOrFiller((*this).current_map_) {}
    }

    #[inline]
    pub unsafe fn internal_AdvanceToNextMarkedObject_6c0ee(this: *mut Self) -> bool {
        // The following block moves the iterator to the next cell from the current
        // object. This means skipping all possibly set mark bits (in case of black
        // allocation).
        if !(*this).current_object_.is_null() {
            // Compute an end address that is inclusive. This allows clearing the cell
            // up and including the end address. This works for one word fillers as
            // well as other objects.
            let next_object = (*this).current_object_.address().wrapping_add((*this).current_size_ as usize);
            (*this).current_object_ = Tagged_HeapObject::new();
            if MemoryChunk::IsAligned(next_object) {
                return false;
            }
            // Area end may not be exactly aligned to kAlignment. We don't need to bail
            // out for area_end() though as we are guaranteed to have a bit for the
            // whole page.
            // Move to the corresponding cell of the end index.
            let next_markbit_index = MarkingBitmap::AddressToIndex(next_object);
            (*this).current_cell_index_ = MarkingBitmap::IndexToCell(next_markbit_index);
            // Mask out lower addresses in the cell.
            let mask = MarkingBitmap::IndexInCellMask(next_markbit_index);
            (*this).current_cell_ =
                *(*this).cells_.offset((*this).current_cell_index_ as isize) & !mask.wrapping_sub(1);
        }
        // The next block finds any marked object starting from the current cell.
        let chunk = BasePage::Chunk_const((*this).page_ as *const BasePage);
        loop {
            if (*this).current_cell_ != 0 {
                let trailing_zeros = CountTrailingZeros_usize_64((*this).current_cell_);
                let current_cell_base =
                    MemoryChunk::address(chunk).wrapping_add(MarkingBitmap::CellToBase((*this).current_cell_index_));
                let object_address =
                    current_cell_base.wrapping_add(trailing_zeros.wrapping_mul(kTaggedSize as u32) as usize);
                // The object may be a filler which we want to skip.
                (*this).current_object_ = HeapObject::FromAddress(object_address);
                let map_and_size = Self::internal_ReadMapAndSize_Tagged_HeapObject_bb7d2((*this).current_object_);
                (*this).current_map_ = map_and_size.first;
                (*this).current_size_ =
                    *StrongAlias::<HeapObjectSizeTag, u32>::value_const(&raw const map_and_size.second);
                rt::check!(
                    BasePage::ContainsLimit(
                        (*this).page_ as *const BasePage,
                        object_address.wrapping_add((*this).current_size_ as usize)
                    ),
                    V8_Fatal,
                    c"page_->ContainsLimit(object_address + current_size_)"
                );
                return true;
            }
            (*this).current_cell_index_ = (*this).current_cell_index_.wrapping_add(1);
            if (*this).current_cell_index_ as usize >= MarkingBitmap::kCellsCount {
                break;
            }
            (*this).current_cell_ = *(*this).cells_.offset((*this).current_cell_index_ as isize);
        }
        false
    }

    #[inline]
    pub unsafe fn internal_ReadMapAndSize_Tagged_HeapObject_bb7d2(
        object: Tagged_HeapObject,
    ) -> pair_Tagged_Map_SafeHeapObjectSize {
        let map = HeapObject::map(object.op_arrow());
        let a_2 = HeapObject::SafeSizeFromMap(object.op_arrow(), map);
        pair_Tagged_Map_SafeHeapObjectSize::__Cr_new_T_T_155_a811d(map, a_2)
    }
}

impl LiveObjectRange<1> {
    #[inline]
    pub unsafe fn internal_begin_9a9d4(this: *mut Self) -> LiveObjectRange_iterator<1> {
        rt::local!(v_1, LiveObjectRange_iterator<1>);
        LiveObjectRange_iterator::<1>::internal_ctor_NormalPage_ptr_95967(v_1, (*this).page_);
        *v_1
    }
}

impl LiveObjectRange<0> {
    #[inline]
    pub unsafe fn internal_begin_129a0(this: *mut Self) -> LiveObjectRange_iterator<0> {
        rt::local!(v_1, LiveObjectRange_iterator<0>);
        LiveObjectRange_iterator::<0>::internal_ctor_NormalPage_ptr_62c89(v_1, (*this).page_);
        *v_1
    }
}

impl<const kConcurrencyMode: u8> LiveObjectRange<kConcurrencyMode> {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> LiveObjectRange_iterator<kConcurrencyMode> {
        LiveObjectRange_iterator::<kConcurrencyMode>::new()
    }

    #[inline]
    pub unsafe fn new(page: *const NormalPage) -> Self { Self { page_: page } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LiveObjectRange<const kConcurrencyMode: u8> {
    pub page_: *const NormalPage,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LiveObjectRange_iterator<const kConcurrencyMode: u8> {
    pub page_: *const NormalPage,
    pub cells_: *const usize,
    pub cage_base_: PtrComprCageBase,
    pub current_cell_index_: u32,
    pub current_cell_: usize,
    pub current_object_: Tagged_HeapObject,
    pub current_map_: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
    pub current_size_: u32,
}
