// Copyright 2012 the V8 project authors. All rights reserved.
// Copyright 2016 the V8 project authors. All rights reserved.
// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/marking-inl.h, src/heap/marking.cc, src/heap/marking.h

use crate::lib::optional::optional;
use crate::src::base::atomic_utils::AsAtomicImpl;
use crate::src::base::atomicops::{relaxed_store_isize, seq_cst_memory_fence};
use crate::src::base::build_config::PAGE_SIZE_BITS;
use crate::src::common::globals::{AccessMode, BITS_PER_BYTE, BITS_PER_BYTE_LOG2, TAGGED_SIZE_LOG2};
use crate::src::copies::base::bits::count_leading_zeros_usize;
use crate::src::execution::isolate::Isolate;
use crate::src::heap::base_page::BasePage;
use crate::src::heap::heap::Heap;
use crate::src::heap::heap_layout::HeapLayout;
use crate::src::heap::marking_state::{MarkingState, MarkingStateBase, NonAtomicMarkingState};
use crate::src::heap::marking_worklist::MarkingWorklistsLocal;
use crate::src::heap::memory_chunk::MemoryChunk;
use crate::src::heap::mutable_page::MutablePage;
use crate::src::heap::normal_page::NormalPage;
use crate::src::objects::tagged::TaggedHeapObject;
use crate::src::utils::utils::print_f;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkBit {
    pub cell: *mut usize,
    pub mask: usize,
}

impl MarkBit {
    #[inline]
    pub unsafe fn new(cell: *mut usize, mask: usize) -> Self { Self { cell, mask } }

    /// Returns false if the object was marked already. In C++ that is `fetch_or`, whose result is looked at once more; here one loop does it.
    #[inline(always)]
    pub unsafe fn set(this: *mut Self) -> bool {
        let (cell, mask) = (rt::Pointer::address((*this).cell), (*this).mask);
        if AccessMode::NON_ATOMIC == AccessMode::ATOMIC {
            return rt::atomic_set_bits(cell, mask, rt::RELAXED);
        }
        let old_value = *cell;
        if old_value & mask == mask {
            return false;
        }
        *cell = old_value | mask;
        true
    }

    /// Returns false if the object was marked already. In C++ that is `fetch_or`, whose result is looked at once more; here one loop does it.
    #[inline(always)]
    pub unsafe fn set_atomic(this: *mut Self) -> bool {
        let (cell, mask) = (rt::Pointer::address((*this).cell), (*this).mask);
        if AccessMode::ATOMIC == AccessMode::ATOMIC {
            return rt::atomic_set_bits(cell, mask, rt::RELAXED);
        }
        let old_value = *cell;
        if old_value & mask == mask {
            return false;
        }
        *cell = old_value | mask;
        true
    }

    #[inline]
    pub unsafe fn get(self) -> bool { (*self.cell & self.mask) != 0 }

    #[inline]
    pub unsafe fn get_atomic(this: *const Self) -> bool {
        (AsAtomicImpl::<isize>::relaxed_load_usize((*this).cell) & (*this).mask) != 0
    }

    /// The function returns true if it succeeded to
    /// transition the bit from 1 to 0. Only works in non-atomic contexts.
    #[inline]
    pub unsafe fn clear(this: *mut Self) -> bool {
        let old_value = *(*this).cell;
        *(*this).cell = old_value & !(*this).mask;
        (old_value & (*this).mask) == (*this).mask
    }
}

/// Bitmap is a sequence of cells each containing fixed number of bits.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkingBitmap {
    pub cells: [usize; MarkingBitmap::CELLS_COUNT],
}

impl MarkingBitmap {
    pub const BITS_PER_CELL: u32 = (size_of::<usize>() * BITS_PER_BYTE as usize) as u32;

    pub const BITS_PER_CELL_LOG2: u32 = 6;

    pub const BIT_INDEX_MASK: u32 = Self::BITS_PER_CELL - 1;

    pub const BYTES_PER_CELL: u32 = Self::BITS_PER_CELL / BITS_PER_BYTE as u32;

    pub const BYTES_PER_CELL_LOG2: u32 = Self::BITS_PER_CELL_LOG2 - BITS_PER_BYTE_LOG2 as u32;

    /// The length is the number of bits in this bitmap.
    pub const LENGTH: usize = ((1i32 << PAGE_SIZE_BITS) >> TAGGED_SIZE_LOG2) as usize;

    pub const CELLS_COUNT: usize = (Self::LENGTH + Self::BITS_PER_CELL as usize - 1) >> Self::BITS_PER_CELL_LOG2;

    /// The size of the bitmap in bytes is CellsCount() * BYTES_PER_CELL.
    pub const SIZE: usize = Self::CELLS_COUNT * Self::BYTES_PER_CELL as usize;

    #[inline(always)]
    pub unsafe fn index_to_cell(index: u32) -> u32 { index >> Self::BITS_PER_CELL_LOG2 }

    #[inline(always)]
    pub unsafe fn index_to_address_offset(index: u32) -> usize { (index << TAGGED_SIZE_LOG2) as usize }

    #[inline(always)]
    pub unsafe fn cell_to_base(cell_index: u32) -> usize {
        Self::index_to_address_offset(cell_index << Self::BITS_PER_CELL_LOG2)
    }

    #[inline(always)]
    pub unsafe fn index_in_cell(index: u32) -> u32 { index & Self::BIT_INDEX_MASK }

    #[inline(always)]
    pub unsafe fn index_in_cell_mask(index: u32) -> usize { 1usize.wrapping_shl(Self::index_in_cell(index)) }

    #[inline(always)]
    pub unsafe fn cast(addr: usize) -> *mut Self { addr as *mut Self }

    #[inline]
    pub unsafe fn construct(this: *mut Self) { (*this).cells = [0; Self::CELLS_COUNT]; }

    #[inline(always)]
    pub unsafe fn cells(this: *mut Self) -> *mut usize { &raw mut (*this).cells as *mut usize }

    #[inline(always)]
    pub unsafe fn cells_const(this: *const Self) -> *const usize { &raw const (*this).cells as *const usize }

    #[inline(always)]
    pub unsafe fn mark_bit_from_index_for_testing(this: *mut Self, index: u32) -> MarkBit {
        let mask = Self::index_in_cell_mask(index);
        let cell = Self::cells(this).offset(Self::index_to_cell(index) as isize);
        MarkBit::new(cell, mask)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkingHelper {
    pub _empty: u8,
}

/// TODO(340989496): Add on hold as target in should_mark_object() and
/// try_mark_and_push().
#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum WorklistTarget {
    Regular,
}

#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum LivenessMode {
    Markbit,
    AlwaysLive,
}

pub trait SetBitsInCell<const MODE: i32>: Sized {
    unsafe fn set_bits_in_cell(this: *mut MarkingBitmap, cell_index: u32, mask: usize);
}

impl MarkingBitmap {
    // Include the non-inl header before the rest of the headers.

    #[inline]
    pub unsafe fn set_bits_in_cell(this: *mut Self, cell_index: u32, mask: usize) {
        *Self::cells(this).offset(cell_index as isize) |= mask;
    }
}

impl SetBitsInCell<{ AccessMode::NON_ATOMIC as i32 }> for MarkingBitmap {
    #[inline(always)]
    unsafe fn set_bits_in_cell(this: *mut Self, cell_index: u32, mask: usize) {
        MarkingBitmap::set_bits_in_cell(this, cell_index, mask)
    }
}

impl MarkingBitmap {
    #[inline]
    pub unsafe fn set_bits_in_cell_atomic(this: *mut Self, cell_index: u32, mask: usize) {
        AsAtomicImpl::<isize>::relaxed_set_bits(Self::cells(this).offset(cell_index as isize), mask);
    }
}

impl SetBitsInCell<{ AccessMode::ATOMIC as i32 }> for MarkingBitmap {
    #[inline(always)]
    unsafe fn set_bits_in_cell(this: *mut Self, cell_index: u32, mask: usize) {
        MarkingBitmap::set_bits_in_cell_atomic(this, cell_index, mask)
    }
}

pub trait ClearBitsInCell<const MODE: i32>: Sized {
    unsafe fn clear_bits_in_cell(this: *mut MarkingBitmap, cell_index: u32, mask: usize);
}

impl MarkingBitmap {
    #[inline]
    pub unsafe fn clear_bits_in_cell(this: *mut Self, cell_index: u32, mask: usize) {
        *Self::cells(this).offset(cell_index as isize) &= !mask;
    }
}

impl ClearBitsInCell<{ AccessMode::NON_ATOMIC as i32 }> for MarkingBitmap {
    #[inline(always)]
    unsafe fn clear_bits_in_cell(this: *mut Self, cell_index: u32, mask: usize) {
        MarkingBitmap::clear_bits_in_cell(this, cell_index, mask)
    }
}

impl MarkingBitmap {
    #[inline]
    pub unsafe fn clear_bits_in_cell_atomic(this: *mut Self, cell_index: u32, mask: usize) {
        AsAtomicImpl::<isize>::relaxed_set_bits_with_mask(Self::cells(this).offset(cell_index as isize), 0, mask);
    }
}

impl ClearBitsInCell<{ AccessMode::ATOMIC as i32 }> for MarkingBitmap {
    #[inline(always)]
    unsafe fn clear_bits_in_cell(this: *mut Self, cell_index: u32, mask: usize) {
        MarkingBitmap::clear_bits_in_cell_atomic(this, cell_index, mask)
    }
}

pub trait ClearCellRangeRelaxed<const MODE: i32>: Sized {
    unsafe fn clear_cell_range_relaxed(this: *mut MarkingBitmap, start_cell_index: u32, end_cell_index: u32);
}

impl MarkingBitmap {
    /// Clear all bits in the cell range [start_cell_index, end_cell_index). If the
    /// access is atomic then *still* use a relaxed memory ordering.
    #[inline]
    pub unsafe fn clear_cell_range_relaxed(this: *mut Self, start_cell_index: u32, end_cell_index: u32) {
        let cell_base = Self::cells(this) as *mut isize;
        for i in start_cell_index..end_cell_index {
            relaxed_store_isize(cell_base.offset(i as isize), 0);
        }
    }
}

impl ClearCellRangeRelaxed<{ AccessMode::ATOMIC as i32 }> for MarkingBitmap {
    #[inline(always)]
    unsafe fn clear_cell_range_relaxed(this: *mut Self, start_cell_index: u32, end_cell_index: u32) {
        MarkingBitmap::clear_cell_range_relaxed(this, start_cell_index, end_cell_index)
    }
}

impl MarkingBitmap {
    /// Clear all bits in the cell range [start_cell_index, end_cell_index). If the
    /// access is atomic then *still* use a relaxed memory ordering.
    #[inline]
    pub unsafe fn clear_cell_range_relaxed_non_atomic(this: *mut Self, start_cell_index: u32, end_cell_index: u32) {
        for i in start_cell_index..end_cell_index {
            *Self::cells(this).offset(i as isize) = 0;
        }
    }
}

impl ClearCellRangeRelaxed<{ AccessMode::NON_ATOMIC as i32 }> for MarkingBitmap {
    #[inline(always)]
    unsafe fn clear_cell_range_relaxed(this: *mut Self, start_cell_index: u32, end_cell_index: u32) {
        MarkingBitmap::clear_cell_range_relaxed_non_atomic(this, start_cell_index, end_cell_index)
    }
}

pub trait SetCellRangeRelaxed<const MODE: i32>: Sized {
    unsafe fn set_cell_range_relaxed(this: *mut MarkingBitmap, start_cell_index: u32, end_cell_index: u32);
}

impl MarkingBitmap {
    #[inline]
    pub unsafe fn set_cell_range_relaxed(this: *mut Self, start_cell_index: u32, end_cell_index: u32) {
        let cell_base = Self::cells(this) as *mut isize;
        for i in start_cell_index..end_cell_index {
            relaxed_store_isize(cell_base.offset(i as isize), usize::MAX as isize);
        }
    }
}

impl SetCellRangeRelaxed<{ AccessMode::ATOMIC as i32 }> for MarkingBitmap {
    #[inline(always)]
    unsafe fn set_cell_range_relaxed(this: *mut Self, start_cell_index: u32, end_cell_index: u32) {
        MarkingBitmap::set_cell_range_relaxed(this, start_cell_index, end_cell_index)
    }
}

impl MarkingBitmap {
    #[inline]
    pub unsafe fn set_cell_range_relaxed_non_atomic(this: *mut Self, start_cell_index: u32, end_cell_index: u32) {
        for i in start_cell_index..end_cell_index {
            *Self::cells(this).offset(i as isize) = usize::MAX;
        }
    }
}

impl SetCellRangeRelaxed<{ AccessMode::NON_ATOMIC as i32 }> for MarkingBitmap {
    #[inline(always)]
    unsafe fn set_cell_range_relaxed(this: *mut Self, start_cell_index: u32, end_cell_index: u32) {
        MarkingBitmap::set_cell_range_relaxed_non_atomic(this, start_cell_index, end_cell_index)
    }
}

impl MarkingBitmap {
    #[inline]
    pub unsafe fn clear_non_atomic(this: *mut Self) {
        Self::clear_cell_range_relaxed_non_atomic(this, 0, Self::CELLS_COUNT as u32);
    }

    /// Sets all bits in the range [start_index, end_index). If the access is
    /// atomic, the cells at the boundary of the range are updated with atomic
    /// compare and swap operation. The inner cells are updated with relaxed write.
    #[inline]
    pub unsafe fn set_range<const MODE: i32>(this: *mut Self, start_index: u32, mut end_index: u32)
    where
        Self: SetBitsInCell<MODE> + SetCellRangeRelaxed<MODE>,
    {
        if start_index >= end_index {
            return;
        }
        end_index -= 1;
        let start_cell_index = Self::index_to_cell(start_index);
        let start_index_mask = Self::index_in_cell_mask(start_index);
        let end_cell_index = Self::index_to_cell(end_index);
        let end_index_mask = Self::index_in_cell_mask(end_index);
        if start_cell_index != end_cell_index {
            // Firstly, fill all bits from the start address to the end of the first
            // cell with 1s.
            <Self as SetBitsInCell<MODE>>::set_bits_in_cell(this, start_cell_index, !start_index_mask.wrapping_sub(1));
            // Then fill all in between cells with 1s.
            <Self as SetCellRangeRelaxed<MODE>>::set_cell_range_relaxed(
                this,
                start_cell_index.wrapping_add(1),
                end_cell_index,
            );
            // Finally, fill all bits until the end address in the last cell with 1s.
            <Self as SetBitsInCell<MODE>>::set_bits_in_cell(
                this,
                end_cell_index,
                end_index_mask | end_index_mask.wrapping_sub(1),
            );
        } else {
            <Self as SetBitsInCell<MODE>>::set_bits_in_cell(
                this,
                start_cell_index,
                end_index_mask | end_index_mask.wrapping_sub(start_index_mask),
            );
        }
        if MODE == AccessMode::ATOMIC as i32 {
            // This fence prevents re-ordering of publishing stores with the mark-bit
            // setting stores.
            seq_cst_memory_fence();
        }
    }

    /// Clears all bits in the range [start_index, end_index). If the access is
    /// atomic, the cells at the boundary of the range are updated with atomic
    /// compare and swap operation. The inner cells are updated with relaxed write.
    #[inline]
    pub unsafe fn clear_range<const MODE: i32>(this: *mut Self, start_index: u32, mut end_index: u32)
    where
        Self: ClearBitsInCell<MODE> + ClearCellRangeRelaxed<MODE>,
    {
        if start_index >= end_index {
            return;
        }
        end_index -= 1;
        let start_cell_index = Self::index_to_cell(start_index);
        let start_index_mask = Self::index_in_cell_mask(start_index);
        let end_cell_index = Self::index_to_cell(end_index);
        let end_index_mask = Self::index_in_cell_mask(end_index);
        if start_cell_index != end_cell_index {
            // Firstly, fill all bits from the start address to the end of the first
            // cell with 0s.
            <Self as ClearBitsInCell<MODE>>::clear_bits_in_cell(
                this,
                start_cell_index,
                !start_index_mask.wrapping_sub(1),
            );
            // Then fill all in between cells with 0s.
            <Self as ClearCellRangeRelaxed<MODE>>::clear_cell_range_relaxed(
                this,
                start_cell_index.wrapping_add(1),
                end_cell_index,
            );
            // Finally, set all bits until the end address in the last cell with 0s.
            <Self as ClearBitsInCell<MODE>>::clear_bits_in_cell(
                this,
                end_cell_index,
                end_index_mask | end_index_mask.wrapping_sub(1),
            );
        } else {
            <Self as ClearBitsInCell<MODE>>::clear_bits_in_cell(
                this,
                start_cell_index,
                end_index_mask | end_index_mask.wrapping_sub(start_index_mask),
            );
        }
        if MODE == AccessMode::ATOMIC as i32 {
            // This fence prevents re-ordering of publishing stores with the mark-bit
            // clearing stores.
            seq_cst_memory_fence();
        }
    }

    #[inline(always)]
    pub unsafe fn from_address(isolate: *const Isolate, address: usize) -> *mut Self {
        let metadata_address =
            BasePage::metadata_address(MutablePage::from_address(isolate, address) as *const BasePage);
        Self::cast(metadata_address.wrapping_add(MutablePage::marking_bitmap_offset() as usize))
    }

    /// Gets the MarkBit for an `address` which may be unaligned (include the tag
    /// bit).
    #[inline(always)]
    pub unsafe fn mark_bit_from_address(bitmap: *mut Self, address: usize) -> MarkBit {
        let index = Self::address_to_index(address);
        let mask = Self::index_in_cell_mask(index);
        let cell = Self::cells(bitmap).offset(Self::index_to_cell(index) as isize);
        MarkBit::new(cell, mask)
    }

    #[inline(always)]
    pub unsafe fn mark_bit_from_address_isolate(isolate: *const Isolate, address: usize) -> MarkBit {
        Self::mark_bit_from_address_isolate_marking_bitmap(isolate, Self::from_address(isolate, address), address)
    }

    #[inline(always)]
    pub unsafe fn mark_bit_from_address_isolate_marking_bitmap(
        isolate: *const Isolate,
        bitmap: *mut Self,
        address: usize,
    ) -> MarkBit {
        let index = Self::address_to_index(address);
        let mask = Self::index_in_cell_mask(index);
        let cell = Self::cells(bitmap).offset(Self::index_to_cell(index) as isize);
        MarkBit::new(cell, mask)
    }

    #[inline(always)]
    pub unsafe fn address_to_index(address: usize) -> u32 {
        MemoryChunk::address_to_offset(address) >> TAGGED_SIZE_LOG2
    }

    #[inline(always)]
    pub unsafe fn limit_address_to_index(address: usize) -> u32 {
        if MemoryChunk::is_aligned(address) {
            return Self::LENGTH as u32;
        }
        Self::address_to_index(address)
    }

    /// This method provides a basis for inner-pointer resolution. It expects a
    /// page and a maybe_inner_ptr that is contained in that page. It returns the
    /// highest address in the page that is not larger than maybe_inner_ptr, has
    /// its markbit set, and whose previous address (if it exists) does not have
    /// its markbit set. If no such address exists, it returns the page area start.
    /// If the page is iterable, the returned address is guaranteed to be the start
    /// of a valid object in the page.
    #[inline]
    pub unsafe fn find_previous_valid_object(page: *const NormalPage, maybe_inner_ptr: usize) -> usize {
        let bitmap = MutablePage::marking_bitmap_const(page as *const MutablePage);
        let cells = Self::cells_const(bitmap);
        // The first actual bit of the bitmap, corresponding to page->area_start(),
        // is at start_index which is somewhere in (not necessarily at the start of)
        // start_cell_index.
        let start_index = Self::address_to_index(BasePage::area_start(page as *const BasePage));
        let start_cell_index = Self::index_to_cell(start_index);
        // We assume that all markbits before start_index are clear:
        // SLOW_DCHECK(bitmap->all_bits_clear_in_range(0, start_index));
        // This has already been checked for the entire bitmap before starting marking
        // by MarkCompactCollector::VerifyMarkbitsAreClean.

        let index = Self::address_to_index(maybe_inner_ptr);
        let mut cell_index = Self::index_to_cell(index);
        let index_in_cell = Self::index_in_cell(index);
        let mut cell = *cells.offset(cell_index as isize);
        // Clear the bits corresponding to higher addresses in the cell.
        cell &= (!0usize).wrapping_shr(Self::BITS_PER_CELL.wrapping_sub(index_in_cell).wrapping_sub(1));
        // Traverse the bitmap backwards, until we find a markbit that is set and
        // whose previous markbit (if it exists) is unset.
        // First, iterate backwards to find a cell with any set markbit.
        while cell == 0 && cell_index > start_cell_index {
            cell_index -= 1;
            cell = *cells.offset(cell_index as isize);
        }
        if cell == 0 {
            // We have reached the start of the page.
            return BasePage::area_start(page as *const BasePage);
        }
        // We have found such a cell.
        let leading_zeros = count_leading_zeros_usize(cell);
        let leftmost_ones = count_leading_zeros_usize(!cell.wrapping_shl(leading_zeros));
        let index_of_last_leftmost_one = Self::BITS_PER_CELL.wrapping_sub(leading_zeros).wrapping_sub(leftmost_ones);
        let chunk = BasePage::chunk_const(page as *const BasePage);
        // If the leftmost sequence of set bits does not reach the start of the cell,
        // we found it.
        if index_of_last_leftmost_one > 0 {
            return MemoryChunk::address(chunk).wrapping_add(Self::index_to_address_offset(
                cell_index.wrapping_mul(Self::BITS_PER_CELL).wrapping_add(index_of_last_leftmost_one),
            ));
        }
        // The leftmost sequence of set bits reaches the start of the cell. We must
        // keep traversing backwards until we find the first unset markbit.
        if cell_index == start_cell_index {
            // We have reached the start of the page.
            return BasePage::area_start(page as *const BasePage);
        }
        // Iterate backwards to find a cell with any unset markbit.
        loop {
            cell_index = cell_index.wrapping_sub(1);
            cell = *cells.offset(cell_index as isize);
            if !(!cell == 0 && cell_index > start_cell_index) {
                break;
            }
        }
        if !cell == 0 {
            // We have reached the start of the page.
            return BasePage::area_start(page as *const BasePage);
        }
        // We have found such a cell.
        let leading_ones = count_leading_zeros_usize(!cell);
        let index_of_last_leading_one = Self::BITS_PER_CELL.wrapping_sub(leading_ones);
        MemoryChunk::address(chunk).wrapping_add(Self::index_to_address_offset(
            cell_index.wrapping_mul(Self::BITS_PER_CELL).wrapping_add(index_of_last_leading_one),
        ))
    }
}

impl MarkBit {
    #[inline]
    pub unsafe fn from(isolate: *const Isolate, heap_object: TaggedHeapObject) -> Self {
        MarkingBitmap::mark_bit_from_address_isolate(isolate, heap_object.base.ptr())
    }
}

impl MarkingHelper {
    /// Returns whether an object should be marked and if so also returns the
    /// worklist that must be used to do so.
    ///
    ///  Can be used with full GC and young GC using sticky markbits.
    #[inline(always)]
    pub unsafe fn should_mark_object(heap: *mut Heap, object: TaggedHeapObject) -> optional<WorklistTarget> {
        match Self::get_liveness_mode(heap, object) {
            LivenessMode::AlwaysLive => optional::<WorklistTarget>::new_worklist_target(),
            LivenessMode::Markbit => optional::<WorklistTarget>::from_v(WorklistTarget::Regular),
        }
    }

    /// Returns whether the markbit of an object should be considered or whether
    /// the object is always considered as live.
    #[inline(always)]
    pub unsafe fn get_liveness_mode(heap: *const Heap, object: TaggedHeapObject) -> LivenessMode {
        if HeapLayout::in_read_only_space(object) {
            return LivenessMode::AlwaysLive;
        }
        let chunk = MemoryChunk::from_heap_object_heap_object(object) as *const MemoryChunk;
        if (*chunk).is_black_allocated_or_writable_shared() {
            if MemoryChunk::is_black_allocated(chunk) {
                return LivenessMode::AlwaysLive;
            }
            // Object in shared writable space. Only mark it if the Isolate is owning
            // the shared space.
            if !Isolate::is_shared_space_isolate(Isolate::from_heap(heap)) {
                return LivenessMode::AlwaysLive;
            }
        }
        LivenessMode::Markbit
    }

    /// Returns true if the object is marked or resides on an always live page.
    #[inline(always)]
    pub unsafe fn is_marked_or_always_live_marking_state(
        heap: *const Heap,
        marking_state: *const MarkingState,
        object: TaggedHeapObject,
    ) -> bool {
        matches!(Self::get_liveness_mode(heap, object), LivenessMode::AlwaysLive)
            || (*marking_state).base.is_marked(object)
    }

    #[inline(always)]
    pub unsafe fn is_marked_or_always_live_non_atomic_marking_state(
        heap: *const Heap,
        marking_state: *const NonAtomicMarkingState,
        object: TaggedHeapObject,
    ) -> bool {
        matches!(Self::get_liveness_mode(heap, object), LivenessMode::AlwaysLive)
            || (*marking_state).base.is_marked(object)
    }

    /// Returns true if the object is unmarked and doesn't reside on an always live
    /// page.
    #[inline(always)]
    pub unsafe fn is_unmarked_and_not_always_live_marking_state(
        heap: *const Heap,
        marking_state: *const MarkingState,
        object: TaggedHeapObject,
    ) -> bool {
        !matches!(Self::get_liveness_mode(heap, object), LivenessMode::AlwaysLive)
            && (*marking_state).base.is_unmarked(object)
    }

    #[inline(always)]
    pub unsafe fn is_unmarked_and_not_always_live_non_atomic_marking_state(
        heap: *const Heap,
        marking_state: *const NonAtomicMarkingState,
        object: TaggedHeapObject,
    ) -> bool {
        !matches!(Self::get_liveness_mode(heap, object), LivenessMode::AlwaysLive)
            && (*marking_state).base.is_unmarked(object)
    }

    /// Convenience helper around marking and pushing an object.
    ///
    ///  Can be used with full GC and young GC using sticky markbits.
    #[inline(always)]
    pub unsafe fn try_mark_and_push(
        heap: *mut Heap,
        marking_worklist: *mut MarkingWorklistsLocal,
        marking_state: *mut MarkingState,
        target_worklist: WorklistTarget,
        object: TaggedHeapObject,
    ) -> bool {
        if MarkingStateBase::<MarkingState, { AccessMode::ATOMIC as i32 }>::try_mark(
            marking_state as *mut MarkingStateBase<MarkingState, { AccessMode::ATOMIC as i32 }>,
            object,
        ) {
            if matches!(target_worklist, WorklistTarget::Regular) {
                MarkingWorklistsLocal::push(marking_worklist, object);
            }
            return true;
        }
        false
    }
}

pub const ALL_BITS_SET_IN_CELL_VALUE: usize = usize::MAX;

impl MarkingBitmap {
    /// Returns true if all bits in the range [start_index, end_index) are set.
    pub unsafe fn all_bits_set_in_range(this: *const Self, start_index: u32, mut end_index: u32) -> bool {
        if start_index >= end_index {
            return false;
        }
        end_index -= 1;
        let start_cell_index = Self::index_to_cell(start_index);
        let start_index_mask = Self::index_in_cell_mask(start_index);
        let end_cell_index = Self::index_to_cell(end_index);
        let end_index_mask = Self::index_in_cell_mask(end_index);
        let mut matching_mask: usize;
        if start_cell_index != end_cell_index {
            matching_mask = !start_index_mask.wrapping_sub(1);
            if (*Self::cells_const(this).offset(start_cell_index as isize) & matching_mask) != matching_mask {
                return false;
            }
            for i in start_cell_index.wrapping_add(1)..end_cell_index {
                if *Self::cells_const(this).offset(i as isize) != ALL_BITS_SET_IN_CELL_VALUE {
                    return false;
                }
            }
            matching_mask = end_index_mask | end_index_mask.wrapping_sub(1);
            (*Self::cells_const(this).offset(end_cell_index as isize) & matching_mask) == matching_mask
        } else {
            matching_mask = end_index_mask | end_index_mask.wrapping_sub(start_index_mask);
            (*Self::cells_const(this).offset(end_cell_index as isize) & matching_mask) == matching_mask
        }
    }

    /// Returns true if all bits in the range [start_index, end_index) are cleared.
    pub unsafe fn all_bits_clear_in_range(this: *const Self, start_index: u32, mut end_index: u32) -> bool {
        if start_index >= end_index {
            return true;
        }
        end_index -= 1;
        let start_cell_index = Self::index_to_cell(start_index);
        let start_index_mask = Self::index_in_cell_mask(start_index);
        let end_cell_index = Self::index_to_cell(end_index);
        let end_index_mask = Self::index_in_cell_mask(end_index);
        let mut matching_mask: usize;
        if start_cell_index != end_cell_index {
            matching_mask = !start_index_mask.wrapping_sub(1);
            if (*Self::cells_const(this).offset(start_cell_index as isize) & matching_mask) != 0 {
                return false;
            }
            for i in start_cell_index.wrapping_add(1) as usize..end_cell_index as usize {
                if *Self::cells_const(this).add(i) != 0 {
                    return false;
                }
            }
            matching_mask = end_index_mask | end_index_mask.wrapping_sub(1);
            (*Self::cells_const(this).offset(end_cell_index as isize) & matching_mask) == 0
        } else {
            matching_mask = end_index_mask | end_index_mask.wrapping_sub(start_index_mask);
            (*Self::cells_const(this).offset(end_cell_index as isize) & matching_mask) == 0
        }
    }
}

pub unsafe fn print_word(word: usize, himask: usize) {
    let mut mask: usize = 1;
    while mask != 0 {
        if (mask & himask) != 0 {
            print_f(c"[".as_ptr(), rt::va!());
        }
        print_f(if (mask & word) != 0 { rt::literal(b"1\0") } else { rt::literal(b"0\0") } as *const i8, rt::va!());
        if (mask & himask) != 0 {
            print_f(c"]".as_ptr(), rt::va!());
        }
        mask <<= 1;
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CellPrinter {
    pub seq_start: usize,
    pub seq_type: usize,
    pub seq_length: usize,
}

impl CellPrinter {
    #[inline]
    pub unsafe fn new() -> Self { Self { seq_start: 0, seq_type: 0, seq_length: 0 } }

    #[inline]
    pub unsafe fn print(this: *mut Self, pos: usize, cell: usize) {
        if cell == (*this).seq_type {
            (*this).seq_length = (*this).seq_length.wrapping_add(1);
            return;
        }
        Self::flush(this);
        if Self::is_seq(cell) {
            (*this).seq_start = pos;
            (*this).seq_length = 0;
            (*this).seq_type = cell;
            return;
        }
        print_f(c"%zu: ".as_ptr(), rt::va!(pos));
        print_word(cell, 0);
        print_f(c"\n".as_ptr(), rt::va!());
    }

    #[inline]
    pub unsafe fn flush(this: *mut Self) {
        if (*this).seq_length > 0 {
            print_f(
                c"%zu: %dx%zu\n".as_ptr(),
                rt::va!(
                    (*this).seq_start,
                    if (*this).seq_type == 0 { 0i32 } else { 1i32 },
                    (*this).seq_length.wrapping_mul(MarkingBitmap::BITS_PER_CELL as usize)
                ),
            );
            (*this).seq_length = 0;
        }
    }

    #[inline]
    pub unsafe fn is_seq(cell: usize) -> bool { cell == 0 || cell == ALL_BITS_SET_IN_CELL_VALUE }
}

impl MarkingBitmap {
    /// Not safe in a concurrent context.
    pub unsafe fn print(this: *const Self) {
        let mut printer = CellPrinter::new();
        for i in 0..Self::CELLS_COUNT {
            CellPrinter::print(&raw mut printer, i, *Self::cells_const(this).add(i));
        }
        CellPrinter::flush(&raw mut printer);
        print_f(c"\n".as_ptr(), rt::va!());
    }

    /// Returns true if all bits are cleared.
    pub unsafe fn is_clean(this: *const Self) -> bool {
        for i in 0..Self::CELLS_COUNT {
            if *Self::cells_const(this).add(i) != 0 {
                return false;
            }
        }
        true
    }
}

impl MarkBit {
    /// These methods are meant to be used from the debugger and therefore
    /// intentionally not inlined such that they are always available.
    pub unsafe fn from_for_testing(address: usize) -> Self {
        MarkingBitmap::mark_bit_from_address_isolate(Isolate::Current(), address)
    }

    pub unsafe fn from_for_testing_heap_object(heap_object: TaggedHeapObject) -> Self {
        MarkingBitmap::mark_bit_from_address_isolate(Isolate::Current(), heap_object.base.ptr())
    }
}
