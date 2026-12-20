// Copyright 2024 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/live-object-range-inl.h, src/heap/live-object-range.h

use crate::include::v8_internal::NULL_ADDRESS;
use crate::lib::utility::{PairHeapObjectTagged, PairMapTagged, make_pair};
use crate::opaque::HeapObjectSizeTag;
use crate::src::base::bits::count_trailing_zeros;
use crate::src::base::logging::{check, v8_fatal};
use crate::src::base::strong_alias::StrongAlias;
use crate::src::common::globals::{ACQUIRE_LOAD, ConcurrencyMode, PtrComprCageBase, TAGGED_SIZE};
use crate::src::copies::base::logging::cmp_ne_impl_i32;
use crate::src::heap::base_page::BasePage;
use crate::src::heap::heap::Heap;
use crate::src::heap::marking::MarkingBitmap;
use crate::src::heap::memory_chunk::MemoryChunk;
use crate::src::heap::mutable_page::MutablePage;
use crate::src::heap::normal_page::NormalPage;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::instance_type::{is_free_space_or_filler, is_js_object_map};
use crate::src::objects::map::Map;
use crate::src::objects::objects::VARIABLE_SIZE_SENTINEL;
use crate::src::objects::tagged::{Tagged, TaggedHeapObject};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LiveObjectRange<const CONCURRENCY_MODE: u8> {
    pub page: *const NormalPage,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LiveObjectRangeIterator<const CONCURRENCY_MODE: u8> {
    pub page: *const NormalPage,
    pub cells: *const usize,
    pub cage_base: PtrComprCageBase,
    pub current_cell_index: u32,
    pub current_cell: usize,
    pub current_object: TaggedHeapObject,
    pub current_map: Tagged<Map>,
    pub current_size: u32,
}

impl<const CONCURRENCY_MODE: u8> LiveObjectRangeIterator<CONCURRENCY_MODE> {
    #[inline]
    pub unsafe fn eq(this: *const Self, other: Self) -> bool {
        (*this).current_object.base.eq(other.current_object.base)
    }

    #[inline]
    pub unsafe fn ne(this: *const Self, other: Self) -> bool { !Self::eq(this, other) }

    #[inline]
    pub unsafe fn deref(this: *mut Self) -> PairHeapObjectTagged {
        make_pair::<TaggedHeapObject, StrongAlias<HeapObjectSizeTag, u32>>(
            (*this).current_object,
            StrongAlias::<HeapObjectSizeTag, u32>::new((*this).current_size),
        )
    }

    // Include the non-inl header before the rest of the headers.

    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            page: std::ptr::null::<NormalPage>(),
            cells: std::ptr::null::<usize>(),
            cage_base: PtrComprCageBase::new(NULL_ADDRESS),
            current_cell_index: 0,
            current_cell: 0,
            current_object: TaggedHeapObject::new(),
            current_map: <Tagged<Map>>::new(),
            current_size: 0,
        }
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, page: *const NormalPage)
    where
        Self: ReadMapAndSize,
    {
        (*this).page = page;
        (*this).cells = MarkingBitmap::cells_const(MutablePage::marking_bitmap_const(page as *const MutablePage));
        (*this).cage_base = PtrComprCageBase::from_isolate(Heap::isolate(BasePage::heap(page as *const BasePage)));
        (*this).current_cell_index = MarkingBitmap::index_to_cell(MarkingBitmap::address_to_index(
            BasePage::area_start(page as *const BasePage),
        ));
        (*this).current_cell = *(*this).cells.offset((*this).current_cell_index as isize);
        (*this).current_object = TaggedHeapObject::new();
        (*this).current_map = <Tagged<Map>>::new();
        (*this).current_size = 0;
        Self::advance_to_next_valid_object(this);
    }

    #[inline]
    pub unsafe fn inc(this: *mut Self) -> *mut Self
    where
        Self: ReadMapAndSize,
    {
        Self::advance_to_next_valid_object(this);
        this
    }

    #[inline]
    pub unsafe fn advance_to_next_valid_object(this: *mut Self)
    where
        Self: ReadMapAndSize,
    {
        // If we found a regular object we are done. In case of free space, we
        // need to continue.
        //
        // Reading the instance type of the map is safe here even in the presence
        // of the mutator writing a new Map because Map objects are published with
        // release stores (or are otherwise read-only) and in concurrent mode the map
        // is retrieved in `ReadMapAndSize()` using an acquire load.
        while Self::advance_to_next_marked_object(this) && is_free_space_or_filler((*this).current_map) {}
    }

    #[inline]
    pub unsafe fn advance_to_next_marked_object(this: *mut Self) -> bool
    where
        Self: ReadMapAndSize,
    {
        // The following block moves the iterator to the next cell from the current
        // object. This means skipping all possibly set mark bits (in case of black
        // allocation).
        if !(*this).current_object.is_null() {
            // Compute an end address that is inclusive. This allows clearing the cell
            // up and including the end address. This works for one word fillers as
            // well as other objects.
            let next_object = (*this).current_object.address().wrapping_add((*this).current_size as usize);
            (*this).current_object = TaggedHeapObject::new();
            if MemoryChunk::is_aligned(next_object) {
                return false;
            }
            // Area end may not be exactly aligned to kAlignment. We don't need to bail
            // out for area_end() though as we are guaranteed to have a bit for the
            // whole page.
            // Move to the corresponding cell of the end index.
            let next_markbit_index = MarkingBitmap::address_to_index(next_object);
            (*this).current_cell_index = MarkingBitmap::index_to_cell(next_markbit_index);
            // Mask out lower addresses in the cell.
            let mask = MarkingBitmap::index_in_cell_mask(next_markbit_index);
            (*this).current_cell = *(*this).cells.offset((*this).current_cell_index as isize) & !mask.wrapping_sub(1);
        }
        // The next block finds any marked object starting from the current cell.
        let chunk = BasePage::chunk_const((*this).page as *const BasePage);
        loop {
            if (*this).current_cell != 0 {
                let trailing_zeros = count_trailing_zeros((*this).current_cell);
                let current_cell_base =
                    MemoryChunk::address(chunk).wrapping_add(MarkingBitmap::cell_to_base((*this).current_cell_index));
                let object_address =
                    current_cell_base.wrapping_add(trailing_zeros.wrapping_mul(TAGGED_SIZE as u32) as usize);
                // The object may be a filler which we want to skip.
                (*this).current_object = HeapObject::from_address(object_address);
                let map_and_size = <Self as ReadMapAndSize>::read_map_and_size((*this).current_object);
                (*this).current_map = map_and_size.first;
                (*this).current_size =
                    *StrongAlias::<HeapObjectSizeTag, u32>::value_const(&raw const map_and_size.second);
                check!(
                    BasePage::contains_limit(
                        (*this).page as *const BasePage,
                        object_address.wrapping_add((*this).current_size as usize)
                    ),
                    c"page_->ContainsLimit(object_address + current_size_)"
                );
                return true;
            }
            (*this).current_cell_index = (*this).current_cell_index.wrapping_add(1);
            if (*this).current_cell_index as usize >= MarkingBitmap::CELLS_COUNT {
                break;
            }
            (*this).current_cell = *(*this).cells.offset((*this).current_cell_index as isize);
        }
        false
    }
}

impl<const CONCURRENCY_MODE: u8> LiveObjectRange<CONCURRENCY_MODE> {
    #[inline]
    pub unsafe fn new(page: *const NormalPage) -> Self { Self { page } }

    #[inline]
    pub unsafe fn begin(this: *mut Self) -> LiveObjectRangeIterator<CONCURRENCY_MODE>
    where
        LiveObjectRangeIterator<CONCURRENCY_MODE>: ReadMapAndSize,
    {
        rt::local!(v = LiveObjectRangeIterator::<CONCURRENCY_MODE>::construct((*this).page));
        *v
    }

    #[inline]
    pub unsafe fn end(this: *mut Self) -> LiveObjectRangeIterator<CONCURRENCY_MODE> {
        LiveObjectRangeIterator::<CONCURRENCY_MODE>::new()
    }
}

pub trait ReadMapAndSize: Sized {
    unsafe fn read_map_and_size(object: TaggedHeapObject) -> PairMapTagged;
}

impl LiveObjectRangeIterator<{ ConcurrencyMode::Concurrent as u8 }> {
    #[inline]
    pub unsafe fn read_map_and_size(object: TaggedHeapObject) -> PairMapTagged {
        let mut map = HeapObject::map_with_tag(object.arrow(), ACQUIRE_LOAD);
        loop {
            if !is_js_object_map(map) {
                let a = HeapObject::safe_size_from_map(object.arrow(), map);
                return PairMapTagged::with_u1(map, a);
            }
            let raw_size = Map::instance_size_with_tag(map.arrow(), ACQUIRE_LOAD);
            let _cmp = cmp_ne_impl_i32(raw_size, VARIABLE_SIZE_SENTINEL);
            rt::check!(_cmp, v8_fatal, c"raw_size != kVariableSizeSentinel");
            // Between loading `map` above and reading its `instance_size` here,
            // `object` may have migrated to a different map that keeps the full size
            // while in-object slack tracking shrank `map` in-place. Because slack
            // tracking updates `instance_size` with a release store and `raw_size`
            // was read with an acquire load, a relaxed reload of `object->map` here
            // is guaranteed to observe any migration that happened before `map`
            // shrank.
            let confirmed_map = HeapObject::map_with_tag(object.arrow(), ACQUIRE_LOAD);
            if confirmed_map.base.base.eq(map.base.base) {
                return PairMapTagged::with_u1(map, StrongAlias::<HeapObjectSizeTag, u32>::from_move(raw_size as u32));
            }
            map = confirmed_map;
        }
    }
}

impl LiveObjectRangeIterator<{ ConcurrencyMode::Synchronous as u8 }> {
    #[inline]
    pub unsafe fn read_map_and_size(object: TaggedHeapObject) -> PairMapTagged {
        let map = HeapObject::map(object.arrow());
        let a = HeapObject::safe_size_from_map(object.arrow(), map);
        PairMapTagged::with_u1(map, a)
    }
}

impl ReadMapAndSize for LiveObjectRangeIterator<{ ConcurrencyMode::Concurrent as u8 }> {
    #[inline(always)]
    unsafe fn read_map_and_size(object: TaggedHeapObject) -> PairMapTagged {
        LiveObjectRangeIterator::<{ ConcurrencyMode::Concurrent as u8 }>::read_map_and_size(object)
    }
}

impl ReadMapAndSize for LiveObjectRangeIterator<{ ConcurrencyMode::Synchronous as u8 }> {
    #[inline(always)]
    unsafe fn read_map_and_size(object: TaggedHeapObject) -> PairMapTagged {
        LiveObjectRangeIterator::<{ ConcurrencyMode::Synchronous as u8 }>::read_map_and_size(object)
    }
}
