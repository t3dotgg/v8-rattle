// Copyright 2024 the V8 project authors. All rights reserved.
// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/sandbox/segmented-table-inl.h, src/sandbox/segmented-table.cc, src/sandbox/segmented-table.h

use crate::include::v8_internal::KB;
use crate::include::v8_platform::{SharedMemoryHandle, VirtualAddressSpace, VirtualAddressSpace_vtable, page_permissions};
use crate::lib::__iterator::prev::prev_WriteIterator_41;
use crate::lib::__iterator::reverse_iterator::reverse_iterator;
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::unique_ptr_VirtualAddressSpace;
use crate::lib::__optional::nullopt_t::nullopt;
use crate::lib::__optional::optional::{
    __Cr___optional_move_base_pair_Segment_FreelistHead_1_45310,
    __Cr___optional_move_base_pair_Segment_FreelistHead_1_724e3,
    __Cr___optional_move_base_pair_Segment_FreelistHead_1_c011c,
    __Cr___optional_move_base_pair_Segment_FreelistHead_1_c5ff6,
    __Cr___optional_move_base_pair_Segment_FreelistHead_1_f0d8e, __Cr_optional_15d95, __Cr_optional_695cf,
    __optional_move_base_SegmentBase_1,
};
use crate::lib::__utility::pair::{
    __Cr_pair_Segment_FreelistHead_150a1, __Cr_pair_Segment_FreelistHead_6d28f, __Cr_pair_Segment_FreelistHead_82fbf,
    __Cr_pair_Segment_FreelistHead_a23c3, __Cr_pair_Segment_FreelistHead_c558a,
};
use crate::lib::string::basic_string;
use crate::src::base::emulated_virtual_address_subspace::EmulatedVirtualAddressSubspace;
use crate::src::base::logging::{CmpEQImpl_i32_usize, CmpLEImpl_usize_usize, CmpLTImpl_usize_usize, V8_Fatal};
use crate::src::base::macros::IsAligned_usize_usize;
use crate::src::common::code_memory_access::{NopRwxMemoryWriteScope, RwxMemoryWriteScope, ThreadIsolation};
use crate::src::common::globals::kPointerTableAddressSpaceName;
use crate::src::copies::base::logging::CmpEQImpl_usize_u32;
use crate::src::copies::lib::__utility::exchange::exchange_u32_i32;
use crate::src::execution::isolate::Isolate;
use crate::src::init::v8::{V8, V8_kNoOOMDetails};
use crate::src::sandbox::cppheap_pointer_table::CppHeapPointerTableEntry;
use crate::src::sandbox::external_pointer_table::ExternalPointerTableEntry;
use crate::src::sandbox::js_dispatch_table::JSDispatchEntry;
use crate::src::sandbox::trusted_pointer_table::TrustedPointerTableEntry;
use crate::src::utils::allocation::GetPlatformVirtualAddressSpace;
use crate::src::wasm::wasm_code_pointer_table::WasmCodePointerTableEntry;
use rt::offset_of;

impl<Entry: Copy, const SIZE: usize> SegmentedTable_Segment<Entry, SIZE> {
    /// Returns the segment containing the entry at the given index.
    pub unsafe fn Containing<const N: usize>(entry_index: u32) -> Self {
        let number = (entry_index as usize / N) as u32;
        Self::new(number)
    }

    /// Returns the segment from the base class.
    #[inline]
    pub unsafe fn From(base: SegmentedTableBase_SegmentBase) -> Self { Self::new_SegmentBase(base) }

    /// Returns the index of the first entry in this segment.
    #[inline]
    pub unsafe fn first_entry<const N: usize>(self) -> u32 { self.base.number_.wrapping_mul(N as u32) }

    /// Return the index of the last entry in this segment.
    #[inline]
    pub unsafe fn last_entry<const N: usize>(self) -> u32 {
        self.first_entry::<N>().wrapping_add(N as u32).wrapping_sub(1)
    }

    /// Initialize a segment given its number.
    #[inline]
    pub unsafe fn new(number: u32) -> Self {
        Self { base: SegmentedTableBase_SegmentBase::new(number), _of: std::marker::PhantomData }
    }

    /// Create from untyped base class.
    #[inline]
    pub unsafe fn new_SegmentBase(base: SegmentedTableBase_SegmentBase) -> Self {
        Self { base: SegmentedTableBase_SegmentBase::new(base.number()), _of: std::marker::PhantomData }
    }
}

impl<Entry: Copy, const SIZE: usize> SegmentedTable<Entry, SIZE> {
    /// Access the entry at the specified index.
    pub unsafe fn at(this: *mut Self, index: u32) -> *mut Entry {
        (SegmentedTableBase::base(this as *const SegmentedTableBase) as *mut Entry).offset(index as isize)
    }

    pub unsafe fn at_const(this: *const Self, index: u32) -> *const Entry {
        (SegmentedTableBase::base(this as *const SegmentedTableBase) as *mut Entry).offset(index as isize)
    }

    /// Returns a range that can be used to perform multiple write operations
    /// on the given segment without switching write-protections continuously (if
    /// kIsWriteProtected is true).
    pub unsafe fn internal_GetWritableRange_Segment_86985(
        ret: *mut SegmentedTable_WritableRange<Entry, SIZE>,
        this: *mut Self,
        segment: SegmentedTable_Segment<Entry, SIZE>,
    ) {
        *ret = <SegmentedTable_WritableRange<Entry, SIZE>>::internal_new_T_Segment_3cc27(
            SegmentedTableBase::base(this as *const SegmentedTableBase) as *mut Entry,
            segment,
        );
    }

    pub unsafe fn internal_GetWritableRange_Segment_0ac6b(
        ret: *mut SegmentedTable_WritableRange<Entry, SIZE, RwxMemoryWriteScope>,
        this: *mut Self,
        segment: SegmentedTable_Segment<Entry, SIZE>,
    ) {
        *ret = SegmentedTable_WritableRange::<Entry, SIZE, RwxMemoryWriteScope>::internal_new_T_Segment_cc087(
            SegmentedTableBase::base(this as *const SegmentedTableBase) as *mut Entry,
            segment,
        );
    }

    #[inline]
    pub unsafe fn new() -> Self { Self { base: SegmentedTableBase::new(), _of: std::marker::PhantomData } }
}

impl SegmentedTable<CppHeapPointerTableEntry, 536870912> {
    /// Initialize a table segment with a freelist.
    ///
    /// Note that you don't need to call this function on segments allocated with
    /// `AllocateAndInitializeSegment()` since those already get initialized.
    pub unsafe fn internal_InitializeFreeList_Segment_8cb27(
        this: *mut Self,
        segment: SegmentedTable_Segment<CppHeapPointerTableEntry, 536870912>,
    ) -> SegmentedTable_FreelistHead<CppHeapPointerTableEntry, 536870912> {
        let num_entries = Self::internal_kEntriesPerSegment_112db as u32;
        let first = segment.first_entry::<{ Self::internal_kEntriesPerSegment_112db }>();
        let last = segment.last_entry::<{ Self::internal_kEntriesPerSegment_112db }>();
        {
            let mut write_range = rt::room!(SegmentedTable_WritableRange<CppHeapPointerTableEntry, 536870912>);
            Self::internal_GetWritableRange_Segment_86985(&raw mut write_range, this, segment);
            let mut it = <SegmentedTable_WritableRange<CppHeapPointerTableEntry, 536870912>>::begin::<
                { Self::internal_kEntriesPerSegment_112db },
            >(&raw const write_range);
            while it.op_ne(<SegmentedTable_WritableRange<CppHeapPointerTableEntry, 536870912>>::end::<
                { Self::internal_kEntriesPerSegment_112db },
            >(&raw const write_range))
            {
                CppHeapPointerTableEntry::MakeFreelistEntry(
                    it.op_arrow(),
                    if it.index() == last { 0 } else { it.index().wrapping_add(1) },
                );
                SegmentedTable_WriteIterator::<CppHeapPointerTableEntry, 536870912>::op_inc(&raw mut it);
            }
        }
        SegmentedTable_FreelistHead::<CppHeapPointerTableEntry, 536870912>::new_u32(first, num_entries)
    }

    /// Same as above but fails if there is no space left.
    pub unsafe fn internal_TryAllocateAndInitializeSegment_016a4(
        this: *mut Self,
    ) -> __Cr_optional_695cf<
        __Cr_pair_Segment_FreelistHead_6d28f,
        __Cr___optional_move_base_pair_Segment_FreelistHead_1_c011c,
    > {
        let mut segment_base = SegmentedTableBase::TryAllocateSegment(this as *mut SegmentedTableBase);
        if !segment_base.__Cr_to_bool_const_d0cc5() {
            return __Cr_optional_695cf::<
                __Cr_pair_Segment_FreelistHead_6d28f,
                __Cr___optional_move_base_pair_Segment_FreelistHead_1_c011c,
            >::__Cr_new_9b70d();
        }
        let segment = SegmentedTable_Segment::<CppHeapPointerTableEntry, 536870912>::From(*__Cr_optional_695cf::<
            SegmentedTableBase_SegmentBase,
            __optional_move_base_SegmentBase_1,
        >::__Cr_op_deref_6bdcb(
            &raw mut segment_base
        ));
        let freelist = Self::internal_InitializeFreeList_Segment_8cb27(this, segment);
        __Cr_optional_695cf::<
            __Cr_pair_Segment_FreelistHead_6d28f,
            __Cr___optional_move_base_pair_Segment_FreelistHead_1_c011c,
        >::__Cr_new_T_389_979e9(__Cr_pair_Segment_FreelistHead_6d28f::__Cr_new_T_T_155_a811d(segment, freelist))
    }

    pub const internal_kEntrySize_6c61f: i32 = size_of::<CppHeapPointerTableEntry>() as i32;

    pub const internal_kEntriesPerSegment_112db: usize =
        SegmentedTableBase::kSegmentSize / Self::internal_kEntrySize_6c61f as usize;
}

impl SegmentedTable<ExternalPointerTableEntry, 536870912> {
    pub unsafe fn internal_InitializeFreeList_Segment_1b5c5(
        this: *mut Self,
        segment: SegmentedTable_Segment<ExternalPointerTableEntry, 536870912>,
    ) -> SegmentedTable_FreelistHead<ExternalPointerTableEntry, 536870912> {
        let num_entries = Self::internal_kEntriesPerSegment_23567 as u32;
        let first = segment.first_entry::<{ Self::internal_kEntriesPerSegment_23567 }>();
        let last = segment.last_entry::<{ Self::internal_kEntriesPerSegment_23567 }>();
        {
            let mut write_range = rt::room!(SegmentedTable_WritableRange<ExternalPointerTableEntry, 536870912>);
            Self::internal_GetWritableRange_Segment_86985(&raw mut write_range, this, segment);
            let mut it = <SegmentedTable_WritableRange<ExternalPointerTableEntry, 536870912>>::begin::<
                { Self::internal_kEntriesPerSegment_23567 },
            >(&raw const write_range);
            while it.op_ne(<SegmentedTable_WritableRange<ExternalPointerTableEntry, 536870912>>::end::<
                { Self::internal_kEntriesPerSegment_23567 },
            >(&raw const write_range))
            {
                ExternalPointerTableEntry::MakeFreelistEntry(
                    it.op_arrow(),
                    if it.index() == last { 0 } else { it.index().wrapping_add(1) },
                );
                SegmentedTable_WriteIterator::<ExternalPointerTableEntry, 536870912>::op_inc(&raw mut it);
            }
        }
        SegmentedTable_FreelistHead::<ExternalPointerTableEntry, 536870912>::new_u32(first, num_entries)
    }

    pub unsafe fn internal_TryAllocateAndInitializeSegment_d3d8c(
        this: *mut Self,
    ) -> __Cr_optional_695cf<
        __Cr_pair_Segment_FreelistHead_a23c3,
        __Cr___optional_move_base_pair_Segment_FreelistHead_1_c5ff6,
    > {
        let mut segment_base = SegmentedTableBase::TryAllocateSegment(this as *mut SegmentedTableBase);
        if !segment_base.__Cr_to_bool_const_d0cc5() {
            return __Cr_optional_695cf::<
                __Cr_pair_Segment_FreelistHead_a23c3,
                __Cr___optional_move_base_pair_Segment_FreelistHead_1_c5ff6,
            >::__Cr_new_9b70d();
        }
        let segment = SegmentedTable_Segment::<ExternalPointerTableEntry, 536870912>::From(*__Cr_optional_695cf::<
            SegmentedTableBase_SegmentBase,
            __optional_move_base_SegmentBase_1,
        >::__Cr_op_deref_6bdcb(
            &raw mut segment_base
        ));
        let freelist = Self::internal_InitializeFreeList_Segment_1b5c5(this, segment);
        __Cr_optional_695cf::<
            __Cr_pair_Segment_FreelistHead_a23c3,
            __Cr___optional_move_base_pair_Segment_FreelistHead_1_c5ff6,
        >::__Cr_new_T_389_979e9(__Cr_pair_Segment_FreelistHead_a23c3::__Cr_new_T_T_155_a811d(segment, freelist))
    }

    pub const internal_kEntrySize_f5a9e: i32 = size_of::<ExternalPointerTableEntry>() as i32;

    pub const internal_kEntriesPerSegment_23567: usize =
        SegmentedTableBase::kSegmentSize / Self::internal_kEntrySize_f5a9e as usize;
}

impl SegmentedTable<JSDispatchEntry, 536870912> {
    pub unsafe fn internal_InitializeFreeList_Segment_e8038(
        this: *mut Self,
        segment: SegmentedTable_Segment<JSDispatchEntry, 536870912>,
    ) -> SegmentedTable_FreelistHead<JSDispatchEntry, 536870912> {
        let num_entries = Self::internal_kEntriesPerSegment_beb3b as u32;
        let first = segment.first_entry::<{ Self::internal_kEntriesPerSegment_beb3b }>();
        let last = segment.last_entry::<{ Self::internal_kEntriesPerSegment_beb3b }>();
        {
            let mut write_range = rt::room!(SegmentedTable_JSDispatchEntry_536870912_WritableRange);
            Self::internal_GetWritableRange_Segment_0ac6b(&raw mut write_range, this, segment);
            let _write_range = rt::guard(&raw mut write_range);
            let mut it = SegmentedTable_JSDispatchEntry_536870912_WritableRange::begin::<
                { Self::internal_kEntriesPerSegment_beb3b },
            >(&raw const write_range);
            while it.op_ne(SegmentedTable_JSDispatchEntry_536870912_WritableRange::end::<
                { Self::internal_kEntriesPerSegment_beb3b },
            >(&raw const write_range))
            {
                JSDispatchEntry::MakeFreelistEntry(
                    it.op_arrow(),
                    if it.index() == last { 0 } else { it.index().wrapping_add(1) },
                );
                SegmentedTable_WriteIterator::<JSDispatchEntry, 536870912>::op_inc(&raw mut it);
            }
        }
        SegmentedTable_FreelistHead::<JSDispatchEntry, 536870912>::new_u32(first, num_entries)
    }

    pub unsafe fn internal_TryAllocateAndInitializeSegment_371e3(
        this: *mut Self,
    ) -> __Cr_optional_695cf<
        __Cr_pair_Segment_FreelistHead_82fbf,
        __Cr___optional_move_base_pair_Segment_FreelistHead_1_45310,
    > {
        let mut segment_base = SegmentedTableBase::TryAllocateSegment(this as *mut SegmentedTableBase);
        if !segment_base.__Cr_to_bool_const_d0cc5() {
            return __Cr_optional_695cf::<
                __Cr_pair_Segment_FreelistHead_82fbf,
                __Cr___optional_move_base_pair_Segment_FreelistHead_1_45310,
            >::__Cr_new_9b70d();
        }
        let segment = SegmentedTable_Segment::<JSDispatchEntry, 536870912>::From(*__Cr_optional_695cf::<
            SegmentedTableBase_SegmentBase,
            __optional_move_base_SegmentBase_1,
        >::__Cr_op_deref_6bdcb(
            &raw mut segment_base
        ));
        let freelist = Self::internal_InitializeFreeList_Segment_e8038(this, segment);
        __Cr_optional_695cf::<
            __Cr_pair_Segment_FreelistHead_82fbf,
            __Cr___optional_move_base_pair_Segment_FreelistHead_1_45310,
        >::__Cr_new_T_389_979e9(__Cr_pair_Segment_FreelistHead_82fbf::__Cr_new_T_T_155_a811d(segment, freelist))
    }

    pub const internal_kEntrySize_d23a7: i32 = size_of::<JSDispatchEntry>() as i32;

    pub const internal_kEntriesPerSegment_beb3b: usize =
        SegmentedTableBase::kSegmentSize / Self::internal_kEntrySize_d23a7 as usize;
}

impl SegmentedTable<TrustedPointerTableEntry, 67108864> {
    pub unsafe fn internal_InitializeFreeList_Segment_c577f(
        this: *mut Self,
        segment: SegmentedTable_Segment<TrustedPointerTableEntry, 67108864>,
    ) -> SegmentedTable_FreelistHead<TrustedPointerTableEntry, 67108864> {
        let num_entries = Self::internal_kEntriesPerSegment_9e1fe as u32;
        let first = segment.first_entry::<{ Self::internal_kEntriesPerSegment_9e1fe }>();
        let last = segment.last_entry::<{ Self::internal_kEntriesPerSegment_9e1fe }>();
        {
            let mut write_range = rt::room!(SegmentedTable_WritableRange<TrustedPointerTableEntry, 67108864>);
            Self::internal_GetWritableRange_Segment_86985(&raw mut write_range, this, segment);
            let mut it = <SegmentedTable_WritableRange<TrustedPointerTableEntry, 67108864>>::begin::<
                { Self::internal_kEntriesPerSegment_9e1fe },
            >(&raw const write_range);
            while it.op_ne(<SegmentedTable_WritableRange<TrustedPointerTableEntry, 67108864>>::end::<
                { Self::internal_kEntriesPerSegment_9e1fe },
            >(&raw const write_range))
            {
                TrustedPointerTableEntry::MakeFreelistEntry(
                    it.op_arrow(),
                    if it.index() == last { 0 } else { it.index().wrapping_add(1) },
                );
                SegmentedTable_WriteIterator::<TrustedPointerTableEntry, 67108864>::op_inc(&raw mut it);
            }
        }
        SegmentedTable_FreelistHead::<TrustedPointerTableEntry, 67108864>::new_u32(first, num_entries)
    }

    pub unsafe fn internal_TryAllocateAndInitializeSegment_bfea3(
        this: *mut Self,
    ) -> __Cr_optional_695cf<
        __Cr_pair_Segment_FreelistHead_c558a,
        __Cr___optional_move_base_pair_Segment_FreelistHead_1_724e3,
    > {
        let mut segment_base = SegmentedTableBase::TryAllocateSegment(this as *mut SegmentedTableBase);
        if !segment_base.__Cr_to_bool_const_d0cc5() {
            return __Cr_optional_695cf::<
                __Cr_pair_Segment_FreelistHead_c558a,
                __Cr___optional_move_base_pair_Segment_FreelistHead_1_724e3,
            >::__Cr_new_9b70d();
        }
        let segment = SegmentedTable_Segment::<TrustedPointerTableEntry, 67108864>::From(*__Cr_optional_695cf::<
            SegmentedTableBase_SegmentBase,
            __optional_move_base_SegmentBase_1,
        >::__Cr_op_deref_6bdcb(
            &raw mut segment_base
        ));
        let freelist = Self::internal_InitializeFreeList_Segment_c577f(this, segment);
        __Cr_optional_695cf::<
            __Cr_pair_Segment_FreelistHead_c558a,
            __Cr___optional_move_base_pair_Segment_FreelistHead_1_724e3,
        >::__Cr_new_T_389_979e9(__Cr_pair_Segment_FreelistHead_c558a::__Cr_new_T_T_155_a811d(segment, freelist))
    }

    pub const internal_kEntrySize_f63fe: i32 = size_of::<TrustedPointerTableEntry>() as i32;

    pub const internal_kEntriesPerSegment_9e1fe: usize =
        SegmentedTableBase::kSegmentSize / Self::internal_kEntrySize_f63fe as usize;
}

impl SegmentedTable<WasmCodePointerTableEntry, 134217728> {
    pub unsafe fn internal_InitializeFreeList_Segment_e1581(
        this: *mut Self,
        segment: SegmentedTable_Segment<WasmCodePointerTableEntry, 134217728>,
    ) -> SegmentedTable_FreelistHead<WasmCodePointerTableEntry, 134217728> {
        let num_entries = Self::internal_kEntriesPerSegment_57b1b as u32;
        let first = segment.first_entry::<{ Self::internal_kEntriesPerSegment_57b1b }>();
        let last = segment.last_entry::<{ Self::internal_kEntriesPerSegment_57b1b }>();
        {
            let mut write_range = rt::room!(SegmentedTable_b8f1_WritableRange);
            Self::internal_GetWritableRange_Segment_0ac6b(&raw mut write_range, this, segment);
            let _write_range = rt::guard(&raw mut write_range);
            let mut it = SegmentedTable_b8f1_WritableRange::begin::<{ Self::internal_kEntriesPerSegment_57b1b }>(
                &raw const write_range,
            );
            while it.op_ne(SegmentedTable_b8f1_WritableRange::end::<{ Self::internal_kEntriesPerSegment_57b1b }>(
                &raw const write_range,
            )) {
                WasmCodePointerTableEntry::MakeFreelistEntry(
                    it.op_arrow(),
                    if it.index() == last { 0 } else { it.index().wrapping_add(1) },
                );
                SegmentedTable_WriteIterator::<WasmCodePointerTableEntry, 134217728>::op_inc(&raw mut it);
            }
        }
        SegmentedTable_FreelistHead::<WasmCodePointerTableEntry, 134217728>::new_u32(first, num_entries)
    }

    /// Allocate a new segment in this table.
    ///
    /// The segment is initialized with freelist entries.
    pub unsafe fn AllocateAndInitializeSegment(this: *mut Self) -> __Cr_pair_Segment_FreelistHead_150a1 {
        let mut res = Self::internal_TryAllocateAndInitializeSegment_c7373(this);
        if res.__Cr_to_bool_const_d0cc5() {
            return *__Cr_optional_695cf::<
                __Cr_pair_Segment_FreelistHead_150a1,
                __Cr___optional_move_base_pair_Segment_FreelistHead_1_f0d8e,
            >::__Cr_op_deref_6bdcb(&raw mut res);
        }
        V8::FatalProcessOutOfMemory(
            std::ptr::null_mut::<Isolate>(),
            c"SegmentedTable::AllocateAndInitializeSegment".as_ptr(),
            V8_kNoOOMDetails.p(),
        )
    }

    pub unsafe fn internal_TryAllocateAndInitializeSegment_c7373(
        this: *mut Self,
    ) -> __Cr_optional_695cf<
        __Cr_pair_Segment_FreelistHead_150a1,
        __Cr___optional_move_base_pair_Segment_FreelistHead_1_f0d8e,
    > {
        let mut segment_base = SegmentedTableBase::TryAllocateSegment(this as *mut SegmentedTableBase);
        if !segment_base.__Cr_to_bool_const_d0cc5() {
            return __Cr_optional_695cf::<
                __Cr_pair_Segment_FreelistHead_150a1,
                __Cr___optional_move_base_pair_Segment_FreelistHead_1_f0d8e,
            >::__Cr_new_9b70d();
        }
        let segment = SegmentedTable_Segment::<WasmCodePointerTableEntry, 134217728>::From(*__Cr_optional_695cf::<
            SegmentedTableBase_SegmentBase,
            __optional_move_base_SegmentBase_1,
        >::__Cr_op_deref_6bdcb(
            &raw mut segment_base
        ));
        let freelist = Self::internal_InitializeFreeList_Segment_e1581(this, segment);
        __Cr_optional_695cf::<
            __Cr_pair_Segment_FreelistHead_150a1,
            __Cr___optional_move_base_pair_Segment_FreelistHead_1_f0d8e,
        >::__Cr_new_T_389_979e9(__Cr_pair_Segment_FreelistHead_150a1::__Cr_new_T_T_155_a811d(segment, freelist))
    }

    pub const internal_kEntrySize_21df4: i32 = size_of::<WasmCodePointerTableEntry>() as i32;

    pub const internal_kEntriesPerSegment_57b1b: usize =
        SegmentedTableBase::kSegmentSize / Self::internal_kEntrySize_21df4 as usize;
}

impl SegmentedTableBase {
    /// Initializes the table by reserving the backing memory.
    pub unsafe fn Initialize(
        this: *mut Self,
        reservation_size: usize,
        read_only_reservation_size: usize,
        wants_write_protection: bool,
    ) {
        rt::check!((*this).vas_.is_null(), V8_Fatal, c"(vas_) == nullptr");
        rt::check!((*this).base_.is_null(), V8_Fatal, c"(base_) == nullptr");
        let root_space = GetPlatformVirtualAddressSpace();
        const { assert!(Self::kUseContiguousMemory) };
        rt::check!(
            IsAligned_usize_usize(reservation_size, VirtualAddressSpace::allocation_granularity(root_space)),
            V8_Fatal,
            c"IsAligned(reservation_size, root_space->allocation_granularity())"
        );
        rt::check!(
            IsAligned_usize_usize(read_only_reservation_size, VirtualAddressSpace::allocation_granularity(root_space)),
            V8_Fatal,
            c"IsAligned(read_only_reservation_size, root_space->allocation_granularity())"
        );
        let mut pkey = __Cr_optional_15d95::<i32>::__Cr_new_fc009();
        if Self::kUseContiguousMemory && wants_write_protection && ThreadIsolation::Enabled() {
            pkey = __Cr_optional_15d95::<i32>::__Cr_new_T_389_124fd(ThreadIsolation::pkey());
        }
        if ((**(root_space as *const *const VirtualAddressSpace_vtable)).CanAllocateSubspaces)(root_space) {
            {
                let mut subspace: unique_ptr_VirtualAddressSpace =
                    ((**(root_space as *const *const VirtualAddressSpace_vtable)).AllocateSubspace)(
                        root_space,
                        VirtualAddressSpace::kNoHint,
                        reservation_size,
                        Self::kAlignment,
                        page_permissions::kReadWrite,
                        rt::same_bytes(pkey),
                        rt::same_bytes(__Cr_optional_15d95::<SharedMemoryHandle>::__Cr_new_nullopt_t_7c9c5(nullopt)),
                    );
                let _subspace = rt::guard(&raw mut subspace);
                (*this).vas_ = unique_ptr_VirtualAddressSpace::release(&raw mut subspace);
            }
        } else {
            // This may be required on old Windows versions that don't support
            // VirtualAlloc2, which is required for subspaces. In that case, just
            // use a fully-backed emulated subspace.
            rt::check!(!pkey.__Cr_to_bool_const_b2e93(), V8_Fatal, c"!pkey");
            let reservation_base: usize = ((**(root_space as *const *const VirtualAddressSpace_vtable)).AllocatePages)(
                root_space,
                VirtualAddressSpace::kNoHint,
                reservation_size,
                Self::kAlignment,
                page_permissions::kNoAccess,
            );
            if reservation_base != 0 {
                let p_1 = rt::operator_new(size_of::<EmulatedVirtualAddressSubspace>())
                    as *mut EmulatedVirtualAddressSubspace;
                EmulatedVirtualAddressSubspace::ctor(
                    p_1,
                    root_space,
                    reservation_base,
                    reservation_size,
                    reservation_size,
                );
                (*this).vas_ = p_1 as *mut VirtualAddressSpace;
            }
        }
        if (*this).vas_.is_null() {
            V8::FatalProcessOutOfMemory(
                std::ptr::null_mut::<Isolate>(),
                c"SegmentedTable::InitializeTable (subspace allocation)".as_ptr(),
                V8_kNoOOMDetails.p(),
            );
        }
        {
            rt::temp!(t_2, basic_string<i8>);
            ((**((*this).vas_ as *const *const VirtualAddressSpace_vtable)).SetName)((*this).vas_, {
                <basic_string<i8>>::ctor_0(t_2.p(), *kPointerTableAddressSpaceName.p(), rt::zeroed!(allocator<i8>));
                t_2.live()
            });
        }
        (*this).base_ = VirtualAddressSpace::base((*this).vas_) as *mut rt::c_void;
        if read_only_reservation_size != 0 {
            (*this).read_only_reservation_size_ = read_only_reservation_size;
            let _cmp = CmpLEImpl_usize_usize(read_only_reservation_size, reservation_size);
            rt::check!(_cmp, V8_Fatal, c"read_only_reservation_size <= reservation_size");
            let _cmp = CmpEQImpl_i32_usize(0, read_only_reservation_size % Self::kSegmentSize);
            rt::check!(_cmp, V8_Fatal, c"0 == read_only_reservation_size % kSegmentSize");
            let first_segment: usize = ((**((*this).vas_ as *const *const VirtualAddressSpace_vtable)).AllocatePages)(
                (*this).vas_,
                VirtualAddressSpace::base((*this).vas_),
                read_only_reservation_size,
                Self::kAlignment,
                page_permissions::kRead,
            );
            if first_segment != VirtualAddressSpace::base((*this).vas_) {
                V8::FatalProcessOutOfMemory(
                    std::ptr::null_mut::<Isolate>(),
                    c"SegmentedTableBase::Initialize (r/o segments allocation)".as_ptr(),
                    V8_kNoOOMDetails.p(),
                );
            }
            let _cmp = CmpEQImpl_usize_u32(
                first_segment.wrapping_sub(VirtualAddressSpace::base((*this).vas_)),
                Self::kInternalReadOnlySegmentsOffset,
            );
            rt::check!(_cmp, V8_Fatal, c"first_segment - vas_->base() == kInternalReadOnlySegmentsOffset");
        }
    }

    /// Deallocates all memory associated with this table.
    pub unsafe fn TearDown(this: *mut Self) {
        rt::check!(Self::is_initialized(this), V8_Fatal, c"is_initialized()");
        if (*this).read_only_reservation_size_ != 0 {
            // Deallocate all read only segments.
            ((**((*this).vas_ as *const *const VirtualAddressSpace_vtable)).FreePages)(
                (*this).vas_,
                VirtualAddressSpace::base((*this).vas_),
                (*this).read_only_reservation_size_,
            );
        }
        (*this).base_ = std::ptr::null_mut::<rt::c_void>();
        if !(*this).vas_.is_null() {
            ((**((*this).vas_ as *const *const VirtualAddressSpace_vtable)).delete)((*this).vas_);
        }
        (*this).vas_ = std::ptr::null_mut::<VirtualAddressSpace>();
    }

    /// Free the specified segment of this table.
    ///
    /// The memory of this segment will afterwards be inaccessible which is a
    /// requirement for sandbox security.
    pub unsafe fn FreeTableSegment(this: *mut Self, segment: SegmentedTableBase_SegmentBase) {
        let segment_start = VirtualAddressSpace::base((*this).vas_).wrapping_add(segment.offset() as usize);
        ((**((*this).vas_ as *const *const VirtualAddressSpace_vtable)).FreePages)(
            (*this).vas_,
            segment_start,
            Self::kSegmentSize,
        );
    }

    /// Tries to allocate a segment from the table.
    pub unsafe fn TryAllocateSegment(
        this: *mut Self,
    ) -> __Cr_optional_695cf<SegmentedTableBase_SegmentBase, __optional_move_base_SegmentBase_1> {
        let start: usize = ((**((*this).vas_ as *const *const VirtualAddressSpace_vtable)).AllocatePages)(
            (*this).vas_,
            VirtualAddressSpace::kNoHint,
            Self::kSegmentSize,
            Self::kSegmentSize,
            page_permissions::kReadWrite,
        );
        if start == 0 {
            return __Cr_optional_695cf::<SegmentedTableBase_SegmentBase, __optional_move_base_SegmentBase_1>::__Cr_new_9b70d();
        }
        let offset = start.wrapping_sub(VirtualAddressSpace::base((*this).vas_)) as u32;
        let segment = SegmentedTableBase_SegmentBase::At(offset);
        __Cr_optional_695cf::<SegmentedTableBase_SegmentBase, __optional_move_base_SegmentBase_1>::__Cr_new_T_389_979e9(
            segment,
        )
    }

    /// Allocates a read-only segment.
    pub unsafe fn AllocateReadOnlySegment(this: *mut Self) -> SegmentedTableBase_SegmentBase {
        // If this check fails during snapshot generation increase the read-only
        // reservation part of the table.
        let _cmp = CmpLTImpl_usize_usize(
            ((*this).read_only_segments_used_ as usize).wrapping_mul(Self::kSegmentSize),
            (*this).read_only_reservation_size_,
        );
        rt::check!(_cmp, V8_Fatal, c"read_only_segments_used_ * kSegmentSize < read_only_reservation_size_");
        let v_1 = (*this).read_only_segments_used_;
        (*this).read_only_segments_used_ = v_1.wrapping_add(1);
        SegmentedTableBase_SegmentBase::At(
            Self::kInternalReadOnlySegmentsOffset.wrapping_add((Self::kSegmentSize as u32).wrapping_mul(v_1)),
        )
    }

    /// Resets the read-only segments. Doesn't actually free any of the pages.
    /// Returns the number of segments that were used.
    pub unsafe fn ResetReadOnlySegments(this: *mut Self) -> u32 {
        exchange_u32_i32(&raw mut (*this).read_only_segments_used_, 0)
    }

    pub unsafe fn UnsealReadOnlySegments(this: *mut Self) {
        rt::check!(Self::is_initialized(this), V8_Fatal, c"is_initialized()");
        if (*this).read_only_reservation_size_ == 0 {
            return;
        }
        let success: bool = ((**((*this).vas_ as *const *const VirtualAddressSpace_vtable)).SetPagePermissions)(
            (*this).vas_,
            VirtualAddressSpace::base((*this).vas_),
            (*this).read_only_reservation_size_,
            page_permissions::kReadWrite,
        );
        rt::check!(success, V8_Fatal, c"success");
    }

    /// Helpers to toggle the first segment's permissions between kRead (sealed)
    /// and kReadWrite (unsealed).
    pub unsafe fn SealReadOnlySegments(this: *mut Self) {
        rt::check!(Self::is_initialized(this), V8_Fatal, c"is_initialized()");
        if (*this).read_only_reservation_size_ == 0 {
            return;
        }
        let success: bool = ((**((*this).vas_ as *const *const VirtualAddressSpace_vtable)).SetPagePermissions)(
            (*this).vas_,
            VirtualAddressSpace::base((*this).vas_),
            (*this).read_only_reservation_size_,
            page_permissions::kRead,
        );
        rt::check!(success, V8_Fatal, c"success");
    }
}

/// *
/// A table with a fixed maximum size split into segments.
///
/// The table provides thread-safe methods to allocate and free segments. It is
/// completely agnostic to entries stored on the Segments. See specific
/// subclasses on how these tables are managed on Entry-level.
///
/// The table also provides low-level allocation of read-only segments. Read-only
/// segment handling is assumed to run single-threaded.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SegmentedTableBase {
    /// The pointer to the base of the virtual address space backing this table.
    /// All entry accesses happen through this pointer. It is equivalent to
    /// `vas_->base()` and is effectively const after initialization since the
    /// backing memory is never reallocated.
    pub base_: *mut rt::c_void,
    /// The virtual address space backing this table. This is used to manage the
    /// underlying OS pages, in particular to allocate and free the segments that
    /// make up the table.
    pub vas_: *mut VirtualAddressSpace,
    /// Used to keep track of actually used RO segments.
    pub read_only_segments_used_: u32,
    /// RO reservation size.
    pub read_only_reservation_size_: usize,
}
// The sandbox relies on not being able to access any SegmentedTable out of
// bounds.
const _: () = assert!(SegmentedTableBase::kUseContiguousMemory);

impl SegmentedTableBase {
    /// On 64 bit, we use a large address space reservation for the table memory.
    pub const kUseContiguousMemory: bool = true;

    pub const kSegmentSize: usize = (64 * KB) as usize;
}

pub static SegmentedTableBase_kSegmentSize_: rt::Const<usize> = rt::Const::new(SegmentedTableBase::kSegmentSize);

impl SegmentedTableBase {
    pub const kInternalReadOnlySegmentsOffset: u32 = 0;

    pub const kAlignment: usize = Self::kSegmentSize;

    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            base_: std::ptr::null_mut::<rt::c_void>(),
            vas_: std::ptr::null_mut::<VirtualAddressSpace>(),
            read_only_segments_used_: 0,
            read_only_reservation_size_: 0,
        }
    }

    /// Returns true if this table has been initialized.
    #[inline]
    pub unsafe fn is_initialized(this: *const Self) -> bool { !(*this).vas_.is_null() }

    /// Returns the base address of this table.
    #[inline]
    pub unsafe fn base(this: *const Self) -> usize { (*this).base_ as usize }

    /// Returns the number of read-only segments allocated and in-use.
    #[inline]
    pub unsafe fn read_only_segments_used(this: *const Self) -> u32 { (*this).read_only_segments_used_ }

    #[inline]
    pub unsafe fn BaseOffset() -> usize { offset_of!(Self, base_) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SegmentedTableBase_SegmentBase {
    /// A segment is identified by its number, which is its offset from the base
    /// of the table divided by the segment size.
    pub number_: u32,
}

impl SegmentedTableBase_SegmentBase {
    /// Returns the segment starting at the specified offset from the base of the
    /// table.
    #[inline]
    pub unsafe fn At(offset: u32) -> Self {
        let number = (offset as usize / SegmentedTableBase::kSegmentSize) as u32;
        Self::new(number)
    }

    /// The segments of a table are numbered sequentially. This method returns
    /// the number of this segment.
    #[inline]
    pub unsafe fn number(self) -> u32 { self.number_ }

    /// Returns the offset of this segment from the table base.
    #[inline]
    pub unsafe fn offset(self) -> u32 { self.number_.wrapping_mul(SegmentedTableBase::kSegmentSize as u32) }

    /// Segments are ordered by their `number()`.
    #[inline]
    pub unsafe fn op_lt(self, other: Self) -> bool { self.number_ < other.number_ }

    #[inline]
    pub unsafe fn op_eq(self, other: Self) -> bool { self.number_ == other.number_ }

    #[inline]
    pub unsafe fn op_ne(self, other: Self) -> bool { self.number_ != other.number_ }

    /// Initialize a segment given its number.
    #[inline]
    pub unsafe fn new(number: u32) -> Self { Self { number_: number } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SegmentedTableBase_UnsealReadOnlySegmentScope {
    pub table_: *mut SegmentedTableBase,
}

impl rt::Destroy for SegmentedTableBase_UnsealReadOnlySegmentScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut SegmentedTableBase_UnsealReadOnlySegmentScope) {
        SegmentedTableBase_UnsealReadOnlySegmentScope::dtor(this)
    }
}

impl SegmentedTableBase_UnsealReadOnlySegmentScope {
    #[inline]
    pub unsafe fn new(table: *mut SegmentedTableBase) -> Self {
        let this = Self { table_: table };
        SegmentedTableBase::UnsealReadOnlySegments(this.table_);
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { SegmentedTableBase::SealReadOnlySegments((*this).table_); }
}

/// *
/// A thread-safe table with a fixed maximum size split into segments.
///
/// The table provides thread-safe methods to allocate and free of segments and
/// an inline freelist implementation. Allocation and Freeing of entries is
/// implemented in subclasses since it depends on if the table is manually
/// managed or GCed.
///
/// For the purpose of memory management, the table is partitioned into Segments
/// (for example 64kb memory chunks) that are grouped together in "Spaces". All
/// segments in a space share a freelist, and so entry allocation and garbage
/// collection happen on the level of spaces.
///
/// The Entry type defines how the freelist is represented. For that, it must
/// implement the following methods:
/// - void MakeFreelistEntry(uint32_t next_entry_index)
/// - uint32_t GetNextFreelistEntry()
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SegmentedTable<Entry, const SIZE: usize> {
    pub base: SegmentedTableBase,
    pub _of: std::marker::PhantomData<Entry>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SegmentedTable_Segment<Entry, const SIZE: usize> {
    pub base: SegmentedTableBase_SegmentBase,
    pub _of: std::marker::PhantomData<Entry>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SegmentedTable_FreelistHead<Entry, const SIZE: usize> {
    pub next_: u32,
    pub length_: u32,
    pub _of: std::marker::PhantomData<Entry>,
}

impl<Entry: Copy, const SIZE: usize> SegmentedTable_FreelistHead<Entry, SIZE> {
    #[inline]
    pub unsafe fn new() -> Self { Self { next_: 0, length_: 0, _of: std::marker::PhantomData } }

    #[inline]
    pub unsafe fn new_u32(next: u32, length: u32) -> Self {
        Self { next_: next, length_: length, _of: std::marker::PhantomData }
    }

    /// Returns the index of the next entry on the freelist. Returns zero for an
    /// empty freelist.
    #[inline]
    pub unsafe fn next(self) -> u32 { self.next_ }

    /// Returns the total length of the freelist.
    #[inline]
    pub unsafe fn length(self) -> u32 { self.length_ }

    /// Returns whether the freelist is empty, i.e., it's length is zero.
    #[inline]
    pub unsafe fn is_empty(self) -> bool { self.length_ == 0 }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SegmentedTable_WriteIterator<Entry, const SIZE: usize> {
    pub base_: *mut Entry,
    pub segment_: SegmentedTable_Segment<Entry, SIZE>,
    pub index_: u32,
}

impl<Entry: Copy, const SIZE: usize> SegmentedTable_WriteIterator<Entry, SIZE> {
    #[inline]
    pub unsafe fn new(base: *mut Entry, segment: SegmentedTable_Segment<Entry, SIZE>, index: u32) -> Self {
        Self { base_: base, segment_: segment, index_: index }
    }

    #[inline]
    pub unsafe fn index(self) -> u32 { self.index_ }

    #[inline]
    pub unsafe fn op_arrow(self) -> *mut Entry { self.base_.offset(self.index_ as isize) }

    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).index_ = (*this).index_.wrapping_add(1);
        this
    }

    #[inline]
    pub unsafe fn op_dec(this: *mut Self) -> *mut Self {
        (*this).index_ = (*this).index_.wrapping_sub(1);
        this
    }

    #[inline]
    pub unsafe fn op_ne(self, other: Self) -> bool { self.index_ != other.index_ }
}

impl SegmentedTable_WriteIterator<JSDispatchEntry, 536870912> {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut JSDispatchEntry { self.base_.offset(self.index_ as isize) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SegmentedTable_ReverseWriteIterator<Entry, const SIZE: usize> {
    pub base: reverse_iterator<SegmentedTable_WriteIterator<Entry, SIZE>>,
}

impl<Entry: Copy, const SIZE: usize> SegmentedTable_ReverseWriteIterator<Entry, SIZE> {
    #[inline]
    pub unsafe fn new(p1: SegmentedTable_WriteIterator<Entry, SIZE>) -> Self {
        Self { base: reverse_iterator::<SegmentedTable_WriteIterator<Entry, SIZE>>::new(p1) }
    }

    #[inline]
    pub unsafe fn index(self) -> u32 { prev_WriteIterator_41::<Entry, SIZE>(self.base.base()).index() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SegmentedTable_WritableRange<Entry, const SIZE: usize, T = NopRwxMemoryWriteScope> {
    pub base_: *mut Entry,
    pub segment_: SegmentedTable_Segment<Entry, SIZE>,
    pub write_scope_: T,
}

pub type SegmentedTable_JSDispatchEntry_536870912_WritableRange =
    SegmentedTable_WritableRange<JSDispatchEntry, 536870912, RwxMemoryWriteScope>;

impl<Entry: Copy, const SIZE: usize> rt::Destroy for SegmentedTable_WritableRange<Entry, SIZE, RwxMemoryWriteScope> {
    #[inline(always)]
    unsafe fn destroy(this: *mut SegmentedTable_WritableRange<Entry, SIZE, RwxMemoryWriteScope>) {
        SegmentedTable_WritableRange::<Entry, SIZE, RwxMemoryWriteScope>::dtor(this)
    }
}

impl<Entry: Copy, const SIZE: usize> SegmentedTable_WritableRange<Entry, SIZE, RwxMemoryWriteScope> {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { RwxMemoryWriteScope::dtor(&raw mut (*this).write_scope_); }

    #[inline]
    pub unsafe fn internal_new_T_Segment_cc087(base: *mut Entry, segment: SegmentedTable_Segment<Entry, SIZE>) -> Self {
        Self { base_: base, segment_: segment, write_scope_: RwxMemoryWriteScope::new(c"pointer table write".as_ptr()) }
    }
}

pub type SegmentedTable_b8f1_WritableRange =
    SegmentedTable_WritableRange<WasmCodePointerTableEntry, 134217728, RwxMemoryWriteScope>;

impl<Entry: Copy, const SIZE: usize> SegmentedTable_WritableRange<Entry, SIZE> {
    #[inline]
    pub unsafe fn internal_new_T_Segment_3cc27(base: *mut Entry, segment: SegmentedTable_Segment<Entry, SIZE>) -> Self {
        Self {
            base_: base,
            segment_: segment,
            write_scope_: NopRwxMemoryWriteScope::new(c"pointer table write".as_ptr()),
        }
    }
}

impl<Entry: Copy, const SIZE: usize, T: Copy> SegmentedTable_WritableRange<Entry, SIZE, T> {
    #[inline]
    pub unsafe fn begin<const N: usize>(this: *const Self) -> SegmentedTable_WriteIterator<Entry, SIZE> {
        SegmentedTable_WriteIterator::<Entry, SIZE>::new(
            (*this).base_,
            (*this).segment_,
            (*this).segment_.first_entry::<N>(),
        )
    }

    #[inline]
    pub unsafe fn end<const N: usize>(this: *const Self) -> SegmentedTable_WriteIterator<Entry, SIZE> {
        SegmentedTable_WriteIterator::<Entry, SIZE>::new(
            (*this).base_,
            (*this).segment_,
            (*this).segment_.last_entry::<N>().wrapping_add(1),
        )
    }

    #[inline]
    pub unsafe fn rbegin<const N: usize>(this: *const Self) -> SegmentedTable_ReverseWriteIterator<Entry, SIZE> {
        SegmentedTable_ReverseWriteIterator::<Entry, SIZE>::new(Self::end::<N>(this))
    }

    #[inline]
    pub unsafe fn rend<const N: usize>(this: *const Self) -> SegmentedTable_ReverseWriteIterator<Entry, SIZE> {
        SegmentedTable_ReverseWriteIterator::<Entry, SIZE>::new(Self::begin::<N>(this))
    }
}
