// Copyright 2012 the V8 project authors. All rights reserved.
// Copyright 2016 the V8 project authors. All rights reserved.
// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/marking-inl.h, src/heap/marking.cc, src/heap/marking.h

use crate::lib::__optional::optional::__Cr_optional_15d95;
use crate::src::base::atomic_utils::AsAtomicImpl;
use crate::src::base::atomicops::{Relaxed_Store_isize, SeqCst_MemoryFence};
use crate::src::base::build_config::kPageSizeBits;
use crate::src::common::globals::{access_mode, kBitsPerByte, kBitsPerByteLog2, kTaggedSizeLog2};
use crate::src::copies::base::bits::CountLeadingZeros_usize_64;
use crate::src::execution::isolate::Isolate;
use crate::src::heap::base_page::BasePage;
use crate::src::heap::heap::Heap;
use crate::src::heap::heap_layout::HeapLayout;
use crate::src::heap::marking_state::{MarkingState, MarkingStateBase, NonAtomicMarkingState};
use crate::src::heap::marking_worklist::MarkingWorklists_Local;
use crate::src::heap::memory_chunk::MemoryChunk;
use crate::src::heap::mutable_page::MutablePage;
use crate::src::heap::normal_page::NormalPage;
use crate::src::objects::tagged::Tagged_HeapObject;
use crate::src::utils::utils::PrintF;

impl MarkingBitmap {
    // Include the non-inl header before the rest of the headers.

    #[inline]
    pub unsafe fn SetBitsInCell_1(this: *mut Self, cell_index: u32, mask: usize) {
        *Self::cells(this).offset(cell_index as isize) |= mask;
    }

    #[inline]
    pub unsafe fn SetBitsInCell_0(this: *mut Self, cell_index: u32, mask: usize) {
        AsAtomicImpl::<isize>::Relaxed_SetBits_usize(Self::cells(this).offset(cell_index as isize), mask);
    }

    #[inline]
    pub unsafe fn ClearBitsInCell_1(this: *mut Self, cell_index: u32, mask: usize) {
        *Self::cells(this).offset(cell_index as isize) &= !mask;
    }

    #[inline]
    pub unsafe fn ClearBitsInCell_0(this: *mut Self, cell_index: u32, mask: usize) {
        AsAtomicImpl::<isize>::Relaxed_SetBits_usize_usize(Self::cells(this).offset(cell_index as isize), 0, mask);
    }

    /// Clear all bits in the cell range [start_cell_index, end_cell_index). If the
    /// access is atomic then *still* use a relaxed memory ordering.
    #[inline]
    pub unsafe fn ClearCellRangeRelaxed_0(this: *mut Self, start_cell_index: u32, end_cell_index: u32) {
        let cell_base = Self::cells(this) as *mut isize;
        for i in start_cell_index..end_cell_index {
            Relaxed_Store_isize(cell_base.offset(i as isize), 0);
        }
    }

    /// Clear all bits in the cell range [start_cell_index, end_cell_index). If the
    /// access is atomic then *still* use a relaxed memory ordering.
    #[inline]
    pub unsafe fn ClearCellRangeRelaxed_1(this: *mut Self, start_cell_index: u32, end_cell_index: u32) {
        for i in start_cell_index..end_cell_index {
            *Self::cells(this).offset(i as isize) = 0;
        }
    }

    #[inline]
    pub unsafe fn SetCellRangeRelaxed_0(this: *mut Self, start_cell_index: u32, end_cell_index: u32) {
        let cell_base = Self::cells(this) as *mut isize;
        for i in start_cell_index..end_cell_index {
            Relaxed_Store_isize(cell_base.offset(i as isize), usize::MAX as isize);
        }
    }

    #[inline]
    pub unsafe fn SetCellRangeRelaxed_1(this: *mut Self, start_cell_index: u32, end_cell_index: u32) {
        for i in start_cell_index..end_cell_index {
            *Self::cells(this).offset(i as isize) = usize::MAX;
        }
    }

    #[inline]
    pub unsafe fn Clear_1(this: *mut Self) { Self::ClearCellRangeRelaxed_1(this, 0, Self::kCellsCount as u32); }

    /// Sets all bits in the range [start_index, end_index). If the access is
    /// atomic, the cells at the boundary of the range are updated with atomic
    /// compare and swap operation. The inner cells are updated with relaxed write.
    #[inline]
    pub unsafe fn SetRange_0(this: *mut Self, start_index: u32, mut end_index: u32) {
        if start_index >= end_index {
            return;
        }
        end_index = end_index.wrapping_sub(1);
        let start_cell_index = Self::IndexToCell(start_index);
        let start_index_mask = Self::IndexInCellMask(start_index);
        let end_cell_index = Self::IndexToCell(end_index);
        let end_index_mask = Self::IndexInCellMask(end_index);
        if start_cell_index != end_cell_index {
            // Firstly, fill all bits from the start address to the end of the first
            // cell with 1s.
            Self::SetBitsInCell_0(this, start_cell_index, !start_index_mask.wrapping_sub(1));
            // Then fill all in between cells with 1s.
            Self::SetCellRangeRelaxed_0(this, start_cell_index.wrapping_add(1), end_cell_index);
            // Finally, fill all bits until the end address in the last cell with 1s.
            Self::SetBitsInCell_0(this, end_cell_index, end_index_mask | end_index_mask.wrapping_sub(1));
        } else {
            Self::SetBitsInCell_0(
                this,
                start_cell_index,
                end_index_mask | end_index_mask.wrapping_sub(start_index_mask),
            );
        }
        if 0 == access_mode::ATOMIC {
            // This fence prevents re-ordering of publishing stores with the mark-bit
            // setting stores.
            SeqCst_MemoryFence();
        }
    }

    /// Clears all bits in the range [start_index, end_index). If the access is
    /// atomic, the cells at the boundary of the range are updated with atomic
    /// compare and swap operation. The inner cells are updated with relaxed write.
    #[inline]
    pub unsafe fn ClearRange_0(this: *mut Self, start_index: u32, mut end_index: u32) {
        if start_index >= end_index {
            return;
        }
        end_index = end_index.wrapping_sub(1);
        let start_cell_index = Self::IndexToCell(start_index);
        let start_index_mask = Self::IndexInCellMask(start_index);
        let end_cell_index = Self::IndexToCell(end_index);
        let end_index_mask = Self::IndexInCellMask(end_index);
        if start_cell_index != end_cell_index {
            // Firstly, fill all bits from the start address to the end of the first
            // cell with 0s.
            Self::ClearBitsInCell_0(this, start_cell_index, !start_index_mask.wrapping_sub(1));
            // Then fill all in between cells with 0s.
            Self::ClearCellRangeRelaxed_0(this, start_cell_index.wrapping_add(1), end_cell_index);
            // Finally, set all bits until the end address in the last cell with 0s.
            Self::ClearBitsInCell_0(this, end_cell_index, end_index_mask | end_index_mask.wrapping_sub(1));
        } else {
            Self::ClearBitsInCell_0(
                this,
                start_cell_index,
                end_index_mask | end_index_mask.wrapping_sub(start_index_mask),
            );
        }
        if 0 == access_mode::ATOMIC {
            // This fence prevents re-ordering of publishing stores with the mark-bit
            // clearing stores.
            SeqCst_MemoryFence();
        }
    }

    #[inline]
    pub unsafe fn ClearRange_1(this: *mut Self, start_index: u32, mut end_index: u32) {
        if start_index >= end_index {
            return;
        }
        end_index = end_index.wrapping_sub(1);
        let start_cell_index = Self::IndexToCell(start_index);
        let start_index_mask = Self::IndexInCellMask(start_index);
        let end_cell_index = Self::IndexToCell(end_index);
        let end_index_mask = Self::IndexInCellMask(end_index);
        if start_cell_index != end_cell_index {
            // Firstly, fill all bits from the start address to the end of the first
            // cell with 0s.
            Self::ClearBitsInCell_1(this, start_cell_index, !start_index_mask.wrapping_sub(1));
            // Then fill all in between cells with 0s.
            Self::ClearCellRangeRelaxed_1(this, start_cell_index.wrapping_add(1), end_cell_index);
            // Finally, set all bits until the end address in the last cell with 0s.
            Self::ClearBitsInCell_1(this, end_cell_index, end_index_mask | end_index_mask.wrapping_sub(1));
        } else {
            Self::ClearBitsInCell_1(
                this,
                start_cell_index,
                end_index_mask | end_index_mask.wrapping_sub(start_index_mask),
            );
        }
        if 1 == access_mode::ATOMIC {
            // This fence prevents re-ordering of publishing stores with the mark-bit
            // clearing stores.
            SeqCst_MemoryFence();
        }
    }

    #[inline(always)]
    pub unsafe fn FromAddress(isolate: *const Isolate, address: usize) -> *mut Self {
        let metadata_address = BasePage::MetadataAddress(MutablePage::FromAddress(isolate, address) as *const BasePage);
        Self::Cast(metadata_address.wrapping_add(MutablePage::MarkingBitmapOffset() as usize))
    }

    /// Gets the MarkBit for an `address` which may be unaligned (include the tag
    /// bit).
    #[inline(always)]
    pub unsafe fn MarkBitFromAddress_MarkingBitmap_ptr_usize(bitmap: *mut Self, address: usize) -> MarkBit {
        let index = Self::AddressToIndex(address);
        let mask = Self::IndexInCellMask(index);
        let cell = Self::cells(bitmap).offset(Self::IndexToCell(index) as isize);
        MarkBit::new(cell, mask)
    }

    #[inline(always)]
    pub unsafe fn MarkBitFromAddress(isolate: *const Isolate, address: usize) -> MarkBit {
        Self::MarkBitFromAddress_Isolate_ptr_MarkingBitmap_ptr_usize(
            isolate,
            Self::FromAddress(isolate, address),
            address,
        )
    }

    #[inline(always)]
    pub unsafe fn MarkBitFromAddress_Isolate_ptr_MarkingBitmap_ptr_usize(
        isolate: *const Isolate,
        bitmap: *mut Self,
        address: usize,
    ) -> MarkBit {
        let index = Self::AddressToIndex(address);
        let mask = Self::IndexInCellMask(index);
        let cell = Self::cells(bitmap).offset(Self::IndexToCell(index) as isize);
        MarkBit::new(cell, mask)
    }

    #[inline(always)]
    pub unsafe fn AddressToIndex(address: usize) -> u32 {
        MemoryChunk::AddressToOffset(address).wrapping_shr(kTaggedSizeLog2 as u32)
    }

    #[inline(always)]
    pub unsafe fn LimitAddressToIndex(address: usize) -> u32 {
        if MemoryChunk::IsAligned(address) {
            return Self::kLength as u32;
        }
        Self::AddressToIndex(address)
    }

    /// This method provides a basis for inner-pointer resolution. It expects a
    /// page and a maybe_inner_ptr that is contained in that page. It returns the
    /// highest address in the page that is not larger than maybe_inner_ptr, has
    /// its markbit set, and whose previous address (if it exists) does not have
    /// its markbit set. If no such address exists, it returns the page area start.
    /// If the page is iterable, the returned address is guaranteed to be the start
    /// of a valid object in the page.
    #[inline]
    pub unsafe fn FindPreviousValidObject(page: *const NormalPage, maybe_inner_ptr: usize) -> usize {
        let bitmap = MutablePage::marking_bitmap_const(page as *const MutablePage);
        let cells = Self::cells_const(bitmap);
        // The first actual bit of the bitmap, corresponding to page->area_start(),
        // is at start_index which is somewhere in (not necessarily at the start of)
        // start_cell_index.
        let start_index = Self::AddressToIndex(BasePage::area_start(page as *const BasePage));
        let start_cell_index = Self::IndexToCell(start_index);
        // We assume that all markbits before start_index are clear:
        // SLOW_DCHECK(bitmap->AllBitsClearInRange(0, start_index));
        // This has already been checked for the entire bitmap before starting marking
        // by MarkCompactCollector::VerifyMarkbitsAreClean.

        let index = Self::AddressToIndex(maybe_inner_ptr);
        let mut cell_index = Self::IndexToCell(index);
        let index_in_cell = Self::IndexInCell(index);
        let mut cell = *cells.offset(cell_index as isize);
        // Clear the bits corresponding to higher addresses in the cell.
        cell &= (!0usize).wrapping_shr(Self::kBitsPerCell.wrapping_sub(index_in_cell).wrapping_sub(1));
        // Traverse the bitmap backwards, until we find a markbit that is set and
        // whose previous markbit (if it exists) is unset.
        // First, iterate backwards to find a cell with any set markbit.
        while cell == 0 && cell_index > start_cell_index {
            cell_index = cell_index.wrapping_sub(1);
            cell = *cells.offset(cell_index as isize);
        }
        if cell == 0 {
            // We have reached the start of the page.
            return BasePage::area_start(page as *const BasePage);
        }
        // We have found such a cell.
        let leading_zeros = CountLeadingZeros_usize_64(cell);
        let leftmost_ones = CountLeadingZeros_usize_64(!cell.wrapping_shl(leading_zeros));
        let index_of_last_leftmost_one = Self::kBitsPerCell.wrapping_sub(leading_zeros).wrapping_sub(leftmost_ones);
        let chunk = BasePage::Chunk_const(page as *const BasePage);
        // If the leftmost sequence of set bits does not reach the start of the cell,
        // we found it.
        if index_of_last_leftmost_one > 0 {
            return MemoryChunk::address(chunk).wrapping_add(Self::IndexToAddressOffset(
                cell_index.wrapping_mul(Self::kBitsPerCell).wrapping_add(index_of_last_leftmost_one),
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
        let leading_ones = CountLeadingZeros_usize_64(!cell);
        let index_of_last_leading_one = Self::kBitsPerCell.wrapping_sub(leading_ones);
        MemoryChunk::address(chunk).wrapping_add(Self::IndexToAddressOffset(
            cell_index.wrapping_mul(Self::kBitsPerCell).wrapping_add(index_of_last_leading_one),
        ))
    }
}

impl MarkBit {
    #[inline]
    pub unsafe fn From(isolate: *const Isolate, heap_object: Tagged_HeapObject) -> Self {
        MarkingBitmap::MarkBitFromAddress(isolate, heap_object.base.ptr())
    }
}

impl MarkingHelper {
    /// Returns whether an object should be marked and if so also returns the
    /// worklist that must be used to do so.
    ///
    ///  Can be used with full GC and young GC using sticky markbits.
    #[inline(always)]
    pub unsafe fn ShouldMarkObject(heap: *mut Heap, object: Tagged_HeapObject) -> __Cr_optional_15d95<u8> {
        match Self::GetLivenessMode(heap, object) {
            marking_helper_liveness_mode::kAlwaysLive => return __Cr_optional_15d95::<u8>::__Cr_new_7944d(),
            marking_helper_liveness_mode::kMarkbit => {
                return __Cr_optional_15d95::<u8>::__Cr_new_T_389_124fd(marking_helper_worklist_target::kRegular);
            }
            _ => {}
        }
        if HeapLayout::InReadOnlySpace(object) {
            return __Cr_optional_15d95::<u8>::__Cr_new_7944d();
        }
        rt::unreachable()
    }

    /// Returns whether the markbit of an object should be considered or whether
    /// the object is always considered as live.
    #[inline(always)]
    pub unsafe fn GetLivenessMode(heap: *const Heap, object: Tagged_HeapObject) -> MarkingHelper_LivenessMode {
        if HeapLayout::InReadOnlySpace(object) {
            return marking_helper_liveness_mode::kAlwaysLive;
        }
        let chunk = MemoryChunk::FromHeapObject_HeapObject(object) as *const MemoryChunk;
        if (*chunk).IsBlackAllocatedOrWritableShared() {
            if MemoryChunk::IsBlackAllocated(chunk) {
                return marking_helper_liveness_mode::kAlwaysLive;
            }
            // Object in shared writable space. Only mark it if the Isolate is owning
            // the shared space.
            if !Isolate::is_shared_space_isolate(Isolate::FromHeap(heap)) {
                return marking_helper_liveness_mode::kAlwaysLive;
            }
        }
        marking_helper_liveness_mode::kMarkbit
    }

    /// Returns true if the object is marked or resides on an always live page.
    #[inline(always)]
    pub unsafe fn IsMarkedOrAlwaysLive_MarkingState(
        heap: *const Heap,
        marking_state: *const MarkingState,
        object: Tagged_HeapObject,
    ) -> bool {
        Self::GetLivenessMode(heap, object) == marking_helper_liveness_mode::kAlwaysLive
            || (*marking_state).base.internal_IsMarked_Tagged_HeapObject_const_70ed4(object)
    }

    #[inline(always)]
    pub unsafe fn IsMarkedOrAlwaysLive_NonAtomicMarkingState(
        heap: *const Heap,
        marking_state: *const NonAtomicMarkingState,
        object: Tagged_HeapObject,
    ) -> bool {
        Self::GetLivenessMode(heap, object) == marking_helper_liveness_mode::kAlwaysLive
            || (*marking_state).base.internal_IsMarked_Tagged_HeapObject_const_7a5c7(object)
    }

    /// Returns true if the object is unmarked and doesn't reside on an always live
    /// page.
    #[inline(always)]
    pub unsafe fn IsUnmarkedAndNotAlwaysLive_MarkingState(
        heap: *const Heap,
        marking_state: *const MarkingState,
        object: Tagged_HeapObject,
    ) -> bool {
        Self::GetLivenessMode(heap, object) != marking_helper_liveness_mode::kAlwaysLive
            && (*marking_state).base.internal_IsUnmarked_Tagged_HeapObject_const_18954(object)
    }

    #[inline(always)]
    pub unsafe fn IsUnmarkedAndNotAlwaysLive_NonAtomicMarkingState(
        heap: *const Heap,
        marking_state: *const NonAtomicMarkingState,
        object: Tagged_HeapObject,
    ) -> bool {
        Self::GetLivenessMode(heap, object) != marking_helper_liveness_mode::kAlwaysLive
            && (*marking_state).base.internal_IsUnmarked_Tagged_HeapObject_const_bd07a(object)
    }

    /// Convenience helper around marking and pushing an object.
    ///
    ///  Can be used with full GC and young GC using sticky markbits.
    #[inline(always)]
    pub unsafe fn TryMarkAndPush_MarkingState(
        heap: *mut Heap,
        marking_worklist: *mut MarkingWorklists_Local,
        marking_state: *mut MarkingState,
        target_worklist: MarkingHelper_WorklistTarget,
        object: Tagged_HeapObject,
    ) -> bool {
        if MarkingStateBase::<MarkingState, 0>::TryMark(marking_state as *mut MarkingStateBase<MarkingState, 0>, object)
        {
            if target_worklist == marking_helper_worklist_target::kRegular {
                MarkingWorklists_Local::Push(marking_worklist, object);
            }
            return true;
        }
        false
    }
}

pub const kAllBitsSetInCellValue: usize = usize::MAX;

impl MarkingBitmap {
    /// Returns true if all bits in the range [start_index, end_index) are set.
    pub unsafe fn AllBitsSetInRange(this: *const Self, start_index: u32, mut end_index: u32) -> bool {
        if start_index >= end_index {
            return false;
        }
        end_index = end_index.wrapping_sub(1);
        let start_cell_index = Self::IndexToCell(start_index);
        let start_index_mask = Self::IndexInCellMask(start_index);
        let end_cell_index = Self::IndexToCell(end_index);
        let end_index_mask = Self::IndexInCellMask(end_index);
        let mut matching_mask: usize;
        if start_cell_index != end_cell_index {
            matching_mask = !start_index_mask.wrapping_sub(1);
            if (*Self::cells_const(this).offset(start_cell_index as isize) & matching_mask) != matching_mask {
                return false;
            }
            for i in start_cell_index.wrapping_add(1)..end_cell_index {
                if *Self::cells_const(this).offset(i as isize) != kAllBitsSetInCellValue {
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
    pub unsafe fn AllBitsClearInRange(this: *const Self, start_index: u32, mut end_index: u32) -> bool {
        if start_index >= end_index {
            return true;
        }
        end_index = end_index.wrapping_sub(1);
        let start_cell_index = Self::IndexToCell(start_index);
        let start_index_mask = Self::IndexInCellMask(start_index);
        let end_cell_index = Self::IndexToCell(end_index);
        let end_index_mask = Self::IndexInCellMask(end_index);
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

pub unsafe fn PrintWord(word: usize, himask: usize) {
    let mut mask: usize = 1;
    while mask != 0 {
        if (mask & himask) != 0 {
            PrintF(c"[".as_ptr(), rt::va!());
        }
        PrintF(
            if (mask & word) != 0 { c"1".as_ptr() as *const [i8; 2] } else { c"0".as_ptr() as *const [i8; 2] }
                as *const i8,
            rt::va!(),
        );
        if (mask & himask) != 0 {
            PrintF(c"]".as_ptr(), rt::va!());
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
    pub unsafe fn Print(this: *mut Self, pos: usize, cell: usize) {
        if cell == (*this).seq_type {
            (*this).seq_length = (*this).seq_length.wrapping_add(1);
            return;
        }
        Self::Flush(this);
        if Self::IsSeq(cell) {
            (*this).seq_start = pos;
            (*this).seq_length = 0;
            (*this).seq_type = cell;
            return;
        }
        PrintF(c"%zu: ".as_ptr(), rt::va!(pos));
        PrintWord(cell, 0);
        PrintF(c"\n".as_ptr(), rt::va!());
    }

    #[inline]
    pub unsafe fn Flush(this: *mut Self) {
        if (*this).seq_length > 0 {
            PrintF(
                c"%zu: %dx%zu\n".as_ptr(),
                rt::va!(
                    (*this).seq_start,
                    if (*this).seq_type == 0 { 0i32 } else { 1i32 },
                    (*this).seq_length.wrapping_mul(MarkingBitmap::kBitsPerCell as usize)
                ),
            );
            (*this).seq_length = 0;
        }
    }

    #[inline]
    pub unsafe fn IsSeq(cell: usize) -> bool { cell == 0 || cell == kAllBitsSetInCellValue }
}

impl MarkingBitmap {
    /// Not safe in a concurrent context.
    pub unsafe fn Print(this: *const Self) {
        let mut printer = CellPrinter::new();
        for i in 0..Self::kCellsCount {
            CellPrinter::Print(&raw mut printer, i, *Self::cells_const(this).add(i));
        }
        CellPrinter::Flush(&raw mut printer);
        PrintF(c"\n".as_ptr(), rt::va!());
    }

    /// Returns true if all bits are cleared.
    pub unsafe fn IsClean(this: *const Self) -> bool {
        for i in 0..Self::kCellsCount {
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
    pub unsafe fn FromForTesting(address: usize) -> Self {
        MarkingBitmap::MarkBitFromAddress(Isolate::Current(), address)
    }

    pub unsafe fn FromForTesting_Tagged_HeapObject(heap_object: Tagged_HeapObject) -> Self {
        MarkingBitmap::MarkBitFromAddress(Isolate::Current(), heap_object.base.ptr())
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkBit {
    pub cell_: *mut usize,
    pub mask_: usize,
}

impl MarkBit {
    #[inline]
    pub unsafe fn new(cell: *mut usize, mask: usize) -> Self { Self { cell_: cell, mask_: mask } }

    /// Returns false if the object was marked already. In C++ that is `fetch_or`, whose result is looked at once more; here one loop does it.
    #[inline(always)]
    pub unsafe fn Set_1(this: *mut Self) -> bool {
        let (cell, mask) = (rt::Pointer::address((*this).cell_), (*this).mask_);
        if access_mode::NON_ATOMIC == access_mode::ATOMIC {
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
    pub unsafe fn Set_0(this: *mut Self) -> bool {
        let (cell, mask) = (rt::Pointer::address((*this).cell_), (*this).mask_);
        if access_mode::ATOMIC == access_mode::ATOMIC {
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
    pub unsafe fn Get_1(self) -> bool { (*self.cell_ & self.mask_) != 0 }

    #[inline]
    pub unsafe fn Get_0(this: *const Self) -> bool {
        (AsAtomicImpl::<isize>::Relaxed_Load_usize((*this).cell_) & (*this).mask_) != 0
    }

    /// The function returns true if it succeeded to
    /// transition the bit from 1 to 0. Only works in non-atomic contexts.
    #[inline]
    pub unsafe fn Clear(this: *mut Self) -> bool {
        let old_value = *(*this).cell_;
        *(*this).cell_ = old_value & !(*this).mask_;
        (old_value & (*this).mask_) == (*this).mask_
    }
}

/// Bitmap is a sequence of cells each containing fixed number of bits.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkingBitmap {
    pub cells_: [usize; MarkingBitmap::kCellsCount],
}

impl MarkingBitmap {
    pub const kBitsPerCell: u32 = (size_of::<usize>() * kBitsPerByte as usize) as u32;

    pub const kBitsPerCellLog2: u32 = 6;

    pub const kBitIndexMask: u32 = Self::kBitsPerCell - 1;

    pub const kBytesPerCell: u32 = Self::kBitsPerCell / kBitsPerByte as u32;

    pub const kBytesPerCellLog2: u32 = Self::kBitsPerCellLog2 - kBitsPerByteLog2 as u32;

    /// The length is the number of bits in this bitmap.
    pub const kLength: usize = ((1i32 << kPageSizeBits) >> kTaggedSizeLog2) as usize;

    pub const kCellsCount: usize = (Self::kLength + Self::kBitsPerCell as usize - 1) >> Self::kBitsPerCellLog2;

    /// The size of the bitmap in bytes is CellsCount() * kBytesPerCell.
    pub const kSize: usize = Self::kCellsCount * Self::kBytesPerCell as usize;

    #[inline(always)]
    pub unsafe fn IndexToCell(index: u32) -> u32 { index.wrapping_shr(Self::kBitsPerCellLog2) }

    #[inline(always)]
    pub unsafe fn IndexToAddressOffset(index: u32) -> usize { index.wrapping_shl(kTaggedSizeLog2 as u32) as usize }

    #[inline(always)]
    pub unsafe fn CellToBase(cell_index: u32) -> usize {
        Self::IndexToAddressOffset(cell_index.wrapping_shl(Self::kBitsPerCellLog2))
    }

    #[inline(always)]
    pub unsafe fn IndexInCell(index: u32) -> u32 { index & Self::kBitIndexMask }

    #[inline(always)]
    pub unsafe fn IndexInCellMask(index: u32) -> usize { 1usize.wrapping_shl(Self::IndexInCell(index)) }

    #[inline(always)]
    pub unsafe fn Cast(addr: usize) -> *mut Self { addr as *mut Self }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        let mut v_1: [usize; 1024] = [0; 1024];
        v_1[0] = 0;
        (*this).cells_ = v_1;
    }

    #[inline(always)]
    pub unsafe fn cells(this: *mut Self) -> *mut usize { &raw mut (*this).cells_ as *mut usize }

    #[inline(always)]
    pub unsafe fn cells_const(this: *const Self) -> *const usize { &raw const (*this).cells_ as *const usize }

    #[inline(always)]
    pub unsafe fn MarkBitFromIndexForTesting(this: *mut Self, index: u32) -> MarkBit {
        let mask = Self::IndexInCellMask(index);
        let cell = Self::cells(this).offset(Self::IndexToCell(index) as isize);
        MarkBit::new(cell, mask)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkingHelper {
    pub _empty: u8,
}

/// TODO(340989496): Add on hold as target in ShouldMarkObject() and
/// TryMarkAndPush().
pub type MarkingHelper_WorklistTarget = u8;
pub mod marking_helper_worklist_target {
    pub const kRegular: u8 = 0;
}

pub type MarkingHelper_LivenessMode = u8;
pub mod marking_helper_liveness_mode {
    pub const kMarkbit: u8 = 0;
    pub const kAlwaysLive: u8 = 1;
}
