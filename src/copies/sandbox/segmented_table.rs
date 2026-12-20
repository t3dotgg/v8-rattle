// Copyright 2024 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/sandbox/segmented-table-inl.h, src/sandbox/segmented-table.h

use crate::lib::optional::{OptionalMoveBaseSegmentedTableSegmentFreelistHead_5, optional_2};
use crate::lib::utility::PairSegmentedTableSegmentFreelistHead_5;
use crate::src::execution::isolate::Isolate;
use crate::src::init::v8::{NO_OOM_DETAILS, V8};
use crate::src::sandbox::cppheap_pointer_table::CppHeapPointerTableEntry;
use crate::src::sandbox::external_pointer_table::ExternalPointerTableEntry;
use crate::src::sandbox::js_dispatch_table::JSDispatchEntry;
use crate::src::sandbox::segmented_table::{SegmentedTable, SegmentedTableBase, WriteIterator};
use crate::src::sandbox::trusted_pointer_table::TrustedPointerTableEntry;
use crate::src::wasm::wasm_code_pointer_table::WasmCodePointerTableEntry;

impl SegmentedTable<CppHeapPointerTableEntry, 536870912> {
    pub const ENTRY_SIZE: i32 = size_of::<CppHeapPointerTableEntry>() as i32;

    pub const ENTRIES_PER_SEGMENT: usize = SegmentedTableBase::SEGMENT_SIZE / Self::ENTRY_SIZE as usize;
}

impl SegmentedTable<ExternalPointerTableEntry, 536870912> {
    pub const ENTRY_SIZE: i32 = size_of::<ExternalPointerTableEntry>() as i32;

    pub const ENTRIES_PER_SEGMENT: usize = SegmentedTableBase::SEGMENT_SIZE / Self::ENTRY_SIZE as usize;
}

impl SegmentedTable<JSDispatchEntry, 536870912> {
    pub const ENTRY_SIZE: i32 = size_of::<JSDispatchEntry>() as i32;

    pub const ENTRIES_PER_SEGMENT: usize = SegmentedTableBase::SEGMENT_SIZE / Self::ENTRY_SIZE as usize;
}

impl SegmentedTable<TrustedPointerTableEntry, 67108864> {
    pub const ENTRY_SIZE: i32 = size_of::<TrustedPointerTableEntry>() as i32;

    pub const ENTRIES_PER_SEGMENT: usize = SegmentedTableBase::SEGMENT_SIZE / Self::ENTRY_SIZE as usize;
}

impl SegmentedTable<WasmCodePointerTableEntry, 134217728> {
    pub const ENTRY_SIZE: i32 = size_of::<WasmCodePointerTableEntry>() as i32;

    pub const ENTRIES_PER_SEGMENT: usize = SegmentedTableBase::SEGMENT_SIZE / Self::ENTRY_SIZE as usize;

    /// Allocate a new segment in this table.
    ///
    /// The segment is initialized with freelist entries.
    pub unsafe fn allocate_and_initialize_segment(this: *mut Self) -> PairSegmentedTableSegmentFreelistHead_5 {
        let mut res = Self::try_allocate_and_initialize_segment(this);
        if res.to_bool_3() {
            return *optional_2::<
                PairSegmentedTableSegmentFreelistHead_5,
                OptionalMoveBaseSegmentedTableSegmentFreelistHead_5,
            >::deref_mut_3(&raw mut res);
        }
        V8::fatal_process_out_of_memory(
            std::ptr::null_mut::<Isolate>(),
            c"SegmentedTable::AllocateAndInitializeSegment".as_ptr(),
            NO_OOM_DETAILS.p(),
        )
    }
}

impl WriteIterator<JSDispatchEntry, 536870912> {
    #[inline]
    pub unsafe fn deref(self) -> *mut JSDispatchEntry { self.base.offset(self.index as isize) }
}
