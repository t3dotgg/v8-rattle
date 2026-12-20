// Copyright 2024 the V8 project authors. All rights reserved.
// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/sandbox/segmented-table-inl.h, src/sandbox/segmented-table.cc, src/sandbox/segmented-table.h

use crate::include::v8_internal::KB;
use crate::include::v8_platform::{VirtualAddressSpace, VirtualAddressSpace_vtable, page_permissions};
use crate::lib::__memory::allocator::allocator_i8;
use crate::lib::__memory::unique_ptr::unique_ptr_VirtualAddressSpace;
use crate::lib::__optional::nullopt_t::nullopt;
use crate::lib::__optional::optional::{PlatformSharedMemoryHandle, optional_i32};
use crate::lib::string::string;
use crate::src::base::emulated_virtual_address_subspace::EmulatedVirtualAddressSubspace;
use crate::src::base::logging::{CmpEQImpl_i32_usize, CmpLEImpl_usize_usize, CmpLTImpl_usize_usize, V8_Fatal};
use crate::src::base::macros::IsAligned_usize_usize;
use crate::src::common::code_memory_access::{NopRwxMemoryWriteScope, RwxMemoryWriteScope, ThreadIsolation};
use crate::src::common::globals::kPointerTableAddressSpaceName;
use crate::src::copies::base::logging::CmpEQImpl_usize_u32;
use crate::src::copies::lib::__iterator::prev::{
    __Cr_prev_WriteIterator_0_WriteIterator_41_5dcc1, __Cr_prev_WriteIterator_0_WriteIterator_41_9361c,
};
use crate::src::copies::lib::__iterator::reverse_iterator::{
    __Cr_reverse_iterator_WriteIterator_0a7da, __Cr_reverse_iterator_WriteIterator_1bd15,
};
use crate::src::copies::lib::__optional::optional::{
    __Cr_optional_pair_Segment_FreelistHead_24d75, __Cr_optional_pair_Segment_FreelistHead_2cf83,
    __Cr_optional_pair_Segment_FreelistHead_40867, __Cr_optional_pair_Segment_FreelistHead_5b87a,
    __Cr_optional_pair_Segment_FreelistHead_cccce, optional_SegmentBase,
};
use crate::src::copies::lib::__utility::exchange::exchange_u32_i32;
use crate::src::copies::lib::__utility::pair::{
    __Cr_pair_Segment_FreelistHead_150a1, __Cr_pair_Segment_FreelistHead_6d28f, __Cr_pair_Segment_FreelistHead_82fbf,
    __Cr_pair_Segment_FreelistHead_a23c3, __Cr_pair_Segment_FreelistHead_c558a,
};
use crate::src::execution::isolate::Isolate;
use crate::src::init::v8::{V8, V8_kNoOOMDetails};
use crate::src::sandbox::cppheap_pointer_table::CppHeapPointerTableEntry;
use crate::src::sandbox::external_pointer_table::ExternalPointerTableEntry;
use crate::src::sandbox::js_dispatch_table::JSDispatchEntry;
use crate::src::sandbox::trusted_pointer_table::TrustedPointerTableEntry;
use crate::src::utils::allocation::GetPlatformVirtualAddressSpace;
use crate::src::wasm::wasm_code_pointer_table::WasmCodePointerTableEntry;
use std::mem::offset_of;

impl SegmentedTable_63dc_Segment {
    pub unsafe fn Containing(entry_index: u32) -> Self {
        let number = (entry_index as usize / SegmentedTable_63dc::kEntriesPerSegment) as u32;
        Self::new(number)
    }
}

impl SegmentedTable_b8f1_Segment {
    pub unsafe fn Containing(entry_index: u32) -> Self {
        let number = (entry_index as usize / SegmentedTable_b8f1::kEntriesPerSegment) as u32;
        Self::new(number)
    }
}

impl SegmentedTable_f810 {
    pub unsafe fn at(this: *mut Self, index: u32) -> *mut CppHeapPointerTableEntry {
        (SegmentedTableBase::base(this as *const SegmentedTableBase) as *mut CppHeapPointerTableEntry)
            .offset(index as isize)
    }
}

impl SegmentedTable_63dc {
    pub unsafe fn at(this: *mut Self, index: u32) -> *mut ExternalPointerTableEntry {
        (SegmentedTableBase::base(this as *const SegmentedTableBase) as *mut ExternalPointerTableEntry)
            .offset(index as isize)
    }
}

impl SegmentedTable_JSDispatchEntry_536870912 {
    pub unsafe fn at(this: *mut Self, index: u32) -> *mut JSDispatchEntry {
        (SegmentedTableBase::base(this as *const SegmentedTableBase) as *mut JSDispatchEntry).offset(index as isize)
    }
}

impl SegmentedTable_6649 {
    pub unsafe fn at(this: *mut Self, index: u32) -> *mut TrustedPointerTableEntry {
        (SegmentedTableBase::base(this as *const SegmentedTableBase) as *mut TrustedPointerTableEntry)
            .offset(index as isize)
    }
}

impl SegmentedTable_b8f1 {
    pub unsafe fn at(this: *mut Self, index: u32) -> *mut WasmCodePointerTableEntry {
        (SegmentedTableBase::base(this as *const SegmentedTableBase) as *mut WasmCodePointerTableEntry)
            .offset(index as isize)
    }
}

impl SegmentedTable_f810 {
    pub unsafe fn at_const(this: *const Self, index: u32) -> *const CppHeapPointerTableEntry {
        (SegmentedTableBase::base(this as *const SegmentedTableBase) as *mut CppHeapPointerTableEntry)
            .offset(index as isize)
    }
}

impl SegmentedTable_63dc {
    pub unsafe fn at_const(this: *const Self, index: u32) -> *const ExternalPointerTableEntry {
        (SegmentedTableBase::base(this as *const SegmentedTableBase) as *mut ExternalPointerTableEntry)
            .offset(index as isize)
    }
}

impl SegmentedTable_6649 {
    pub unsafe fn at_const(this: *const Self, index: u32) -> *const TrustedPointerTableEntry {
        (SegmentedTableBase::base(this as *const SegmentedTableBase) as *mut TrustedPointerTableEntry)
            .offset(index as isize)
    }
}

impl SegmentedTable_b8f1 {
    pub unsafe fn at_const(this: *const Self, index: u32) -> *const WasmCodePointerTableEntry {
        (SegmentedTableBase::base(this as *const SegmentedTableBase) as *mut WasmCodePointerTableEntry)
            .offset(index as isize)
    }
}

impl SegmentedTable_f810 {
    pub unsafe fn GetWritableRange(
        ret: *mut SegmentedTable_f810_WritableRange,
        this: *mut Self,
        segment: SegmentedTable_f810_Segment,
    ) {
        *ret = SegmentedTable_f810_WritableRange::new(
            SegmentedTableBase::base(this as *const SegmentedTableBase) as *mut CppHeapPointerTableEntry,
            segment,
        );
    }
}

impl SegmentedTable_63dc {
    pub unsafe fn GetWritableRange(
        ret: *mut SegmentedTable_63dc_WritableRange,
        this: *mut Self,
        segment: SegmentedTable_63dc_Segment,
    ) {
        *ret = SegmentedTable_63dc_WritableRange::new(
            SegmentedTableBase::base(this as *const SegmentedTableBase) as *mut ExternalPointerTableEntry,
            segment,
        );
    }
}

impl SegmentedTable_JSDispatchEntry_536870912 {
    pub unsafe fn GetWritableRange(
        ret: *mut SegmentedTable_JSDispatchEntry_536870912_WritableRange,
        this: *mut Self,
        segment: SegmentedTable_JSDispatchEntry_536870912_Segment,
    ) {
        *ret = SegmentedTable_JSDispatchEntry_536870912_WritableRange::new(
            SegmentedTableBase::base(this as *const SegmentedTableBase) as *mut JSDispatchEntry,
            segment,
        );
    }
}

impl SegmentedTable_6649 {
    pub unsafe fn GetWritableRange(
        ret: *mut SegmentedTable_6649_WritableRange,
        this: *mut Self,
        segment: SegmentedTable_6649_Segment,
    ) {
        *ret = SegmentedTable_6649_WritableRange::new(
            SegmentedTableBase::base(this as *const SegmentedTableBase) as *mut TrustedPointerTableEntry,
            segment,
        );
    }
}

impl SegmentedTable_b8f1 {
    pub unsafe fn GetWritableRange(
        ret: *mut SegmentedTable_b8f1_WritableRange,
        this: *mut Self,
        segment: SegmentedTable_b8f1_Segment,
    ) {
        *ret = SegmentedTable_b8f1_WritableRange::new(
            SegmentedTableBase::base(this as *const SegmentedTableBase) as *mut WasmCodePointerTableEntry,
            segment,
        );
    }
}

impl SegmentedTable_f810 {
    pub unsafe fn InitializeFreeList(
        this: *mut Self,
        segment: SegmentedTable_f810_Segment,
    ) -> SegmentedTable_f810_FreelistHead {
        let num_entries = Self::kEntriesPerSegment as u32;
        let first: u32 = segment.first_entry();
        let last: u32 = segment.last_entry();
        {
            let mut write_range = rt::room!(SegmentedTable_f810_WritableRange);
            Self::GetWritableRange(&raw mut write_range, this, segment);
            let mut it = SegmentedTable_f810_WritableRange::begin(&raw const write_range);
            while it.op_ne(SegmentedTable_f810_WritableRange::end(&raw const write_range)) {
                CppHeapPointerTableEntry::MakeFreelistEntry(
                    it.op_arrow(),
                    if it.index() == last { 0 } else { it.index().wrapping_add(1) },
                );
                SegmentedTable_f810_WriteIterator::op_inc(&raw mut it);
            }
        }
        SegmentedTable_f810_FreelistHead::new_u32(first, num_entries)
    }
}

impl SegmentedTable_63dc {
    pub unsafe fn InitializeFreeList(
        this: *mut Self,
        segment: SegmentedTable_63dc_Segment,
    ) -> SegmentedTable_63dc_FreelistHead {
        let num_entries = Self::kEntriesPerSegment as u32;
        let first: u32 = segment.first_entry();
        let last: u32 = segment.last_entry();
        {
            let mut write_range = rt::room!(SegmentedTable_63dc_WritableRange);
            Self::GetWritableRange(&raw mut write_range, this, segment);
            let mut it = SegmentedTable_63dc_WritableRange::begin(&raw const write_range);
            while it.op_ne(SegmentedTable_63dc_WritableRange::end(&raw const write_range)) {
                ExternalPointerTableEntry::MakeFreelistEntry(
                    it.op_arrow(),
                    if it.index() == last { 0 } else { it.index().wrapping_add(1) },
                );
                SegmentedTable_63dc_WriteIterator::op_inc(&raw mut it);
            }
        }
        SegmentedTable_63dc_FreelistHead::new_u32(first, num_entries)
    }
}

impl SegmentedTable_JSDispatchEntry_536870912 {
    pub unsafe fn InitializeFreeList(
        this: *mut Self,
        segment: SegmentedTable_JSDispatchEntry_536870912_Segment,
    ) -> SegmentedTable_JSDispatchEntry_536870912_FreelistHead {
        let num_entries = Self::kEntriesPerSegment as u32;
        let first: u32 = segment.first_entry();
        let last: u32 = segment.last_entry();
        {
            let mut write_range = rt::room!(SegmentedTable_JSDispatchEntry_536870912_WritableRange);
            Self::GetWritableRange(&raw mut write_range, this, segment);
            let _write_range = rt::guard(&raw mut write_range);
            let mut it = SegmentedTable_JSDispatchEntry_536870912_WritableRange::begin(&raw const write_range);
            while it.op_ne(SegmentedTable_JSDispatchEntry_536870912_WritableRange::end(&raw const write_range)) {
                JSDispatchEntry::MakeFreelistEntry(
                    it.op_arrow(),
                    if it.index() == last { 0 } else { it.index().wrapping_add(1) },
                );
                SegmentedTable_JSDispatchEntry_536870912_WriteIterator::op_inc(&raw mut it);
            }
        }
        SegmentedTable_JSDispatchEntry_536870912_FreelistHead::new_u32(first, num_entries)
    }
}

impl SegmentedTable_6649 {
    pub unsafe fn InitializeFreeList(
        this: *mut Self,
        segment: SegmentedTable_6649_Segment,
    ) -> SegmentedTable_6649_FreelistHead {
        let num_entries = Self::kEntriesPerSegment as u32;
        let first: u32 = segment.first_entry();
        let last: u32 = segment.last_entry();
        {
            let mut write_range = rt::room!(SegmentedTable_6649_WritableRange);
            Self::GetWritableRange(&raw mut write_range, this, segment);
            let mut it = SegmentedTable_6649_WritableRange::begin(&raw const write_range);
            while it.op_ne(SegmentedTable_6649_WritableRange::end(&raw const write_range)) {
                TrustedPointerTableEntry::MakeFreelistEntry(
                    it.op_arrow(),
                    if it.index() == last { 0 } else { it.index().wrapping_add(1) },
                );
                SegmentedTable_6649_WriteIterator::op_inc(&raw mut it);
            }
        }
        SegmentedTable_6649_FreelistHead::new_u32(first, num_entries)
    }
}

impl SegmentedTable_b8f1 {
    pub unsafe fn InitializeFreeList(
        this: *mut Self,
        segment: SegmentedTable_b8f1_Segment,
    ) -> SegmentedTable_b8f1_FreelistHead {
        let num_entries = Self::kEntriesPerSegment as u32;
        let first: u32 = segment.first_entry();
        let last: u32 = segment.last_entry();
        {
            let mut write_range = rt::room!(SegmentedTable_b8f1_WritableRange);
            Self::GetWritableRange(&raw mut write_range, this, segment);
            let _write_range = rt::guard(&raw mut write_range);
            let mut it = SegmentedTable_b8f1_WritableRange::begin(&raw const write_range);
            while it.op_ne(SegmentedTable_b8f1_WritableRange::end(&raw const write_range)) {
                WasmCodePointerTableEntry::MakeFreelistEntry(
                    it.op_arrow(),
                    if it.index() == last { 0 } else { it.index().wrapping_add(1) },
                );
                SegmentedTable_b8f1_WriteIterator::op_inc(&raw mut it);
            }
        }
        SegmentedTable_b8f1_FreelistHead::new_u32(first, num_entries)
    }

    pub unsafe fn AllocateAndInitializeSegment(this: *mut Self) -> __Cr_pair_Segment_FreelistHead_150a1 {
        let mut res = Self::TryAllocateAndInitializeSegment(this);
        if res.to_bool() {
            return *__Cr_optional_pair_Segment_FreelistHead_24d75::op_deref(&raw mut res);
        }
        V8::FatalProcessOutOfMemory(
            std::ptr::null_mut::<Isolate>(),
            c"SegmentedTable::AllocateAndInitializeSegment".as_ptr(),
            V8_kNoOOMDetails.p(),
        )
    }
}

impl SegmentedTable_f810 {
    pub unsafe fn TryAllocateAndInitializeSegment(this: *mut Self) -> __Cr_optional_pair_Segment_FreelistHead_2cf83 {
        let mut segment_base = SegmentedTableBase::TryAllocateSegment(this as *mut SegmentedTableBase);
        if !segment_base.to_bool() {
            return __Cr_optional_pair_Segment_FreelistHead_2cf83::new();
        }
        let segment = SegmentedTable_f810_Segment::From(*optional_SegmentBase::op_deref(&raw mut segment_base));
        let freelist = Self::InitializeFreeList(this, segment);
        __Cr_optional_pair_Segment_FreelistHead_2cf83::new_pair_Segment_FreelistHead_0(
            __Cr_pair_Segment_FreelistHead_6d28f::new_Segment_ref_FreelistHead_ref_0(segment, freelist),
        )
    }
}

impl SegmentedTable_63dc {
    pub unsafe fn TryAllocateAndInitializeSegment(this: *mut Self) -> __Cr_optional_pair_Segment_FreelistHead_40867 {
        let mut segment_base = SegmentedTableBase::TryAllocateSegment(this as *mut SegmentedTableBase);
        if !segment_base.to_bool() {
            return __Cr_optional_pair_Segment_FreelistHead_40867::new();
        }
        let segment = SegmentedTable_63dc_Segment::From(*optional_SegmentBase::op_deref(&raw mut segment_base));
        let freelist = Self::InitializeFreeList(this, segment);
        __Cr_optional_pair_Segment_FreelistHead_40867::new_pair_Segment_FreelistHead_0(
            __Cr_pair_Segment_FreelistHead_a23c3::new_Segment_ref_FreelistHead_ref_0(segment, freelist),
        )
    }
}

impl SegmentedTable_JSDispatchEntry_536870912 {
    pub unsafe fn TryAllocateAndInitializeSegment(this: *mut Self) -> __Cr_optional_pair_Segment_FreelistHead_cccce {
        let mut segment_base = SegmentedTableBase::TryAllocateSegment(this as *mut SegmentedTableBase);
        if !segment_base.to_bool() {
            return __Cr_optional_pair_Segment_FreelistHead_cccce::new();
        }
        let segment = SegmentedTable_JSDispatchEntry_536870912_Segment::From(*optional_SegmentBase::op_deref(
            &raw mut segment_base,
        ));
        let freelist = Self::InitializeFreeList(this, segment);
        __Cr_optional_pair_Segment_FreelistHead_cccce::new_pair_Segment_FreelistHead_0(
            __Cr_pair_Segment_FreelistHead_82fbf::new_Segment_ref_FreelistHead_ref_0(segment, freelist),
        )
    }
}

impl SegmentedTable_6649 {
    pub unsafe fn TryAllocateAndInitializeSegment(this: *mut Self) -> __Cr_optional_pair_Segment_FreelistHead_5b87a {
        let mut segment_base = SegmentedTableBase::TryAllocateSegment(this as *mut SegmentedTableBase);
        if !segment_base.to_bool() {
            return __Cr_optional_pair_Segment_FreelistHead_5b87a::new();
        }
        let segment = SegmentedTable_6649_Segment::From(*optional_SegmentBase::op_deref(&raw mut segment_base));
        let freelist = Self::InitializeFreeList(this, segment);
        __Cr_optional_pair_Segment_FreelistHead_5b87a::new_pair_Segment_FreelistHead_0(
            __Cr_pair_Segment_FreelistHead_c558a::new_Segment_ref_FreelistHead_ref_0(segment, freelist),
        )
    }
}

impl SegmentedTable_b8f1 {
    pub unsafe fn TryAllocateAndInitializeSegment(this: *mut Self) -> __Cr_optional_pair_Segment_FreelistHead_24d75 {
        let mut segment_base = SegmentedTableBase::TryAllocateSegment(this as *mut SegmentedTableBase);
        if !segment_base.to_bool() {
            return __Cr_optional_pair_Segment_FreelistHead_24d75::new();
        }
        let segment = SegmentedTable_b8f1_Segment::From(*optional_SegmentBase::op_deref(&raw mut segment_base));
        let freelist = Self::InitializeFreeList(this, segment);
        __Cr_optional_pair_Segment_FreelistHead_24d75::new_pair_Segment_FreelistHead_0(
            __Cr_pair_Segment_FreelistHead_150a1::new_Segment_ref_FreelistHead_ref_0(segment, freelist),
        )
    }
}

impl SegmentedTableBase {
    pub unsafe fn Initialize(
        this: *mut Self,
        reservation_size: usize,
        read_only_reservation_size: usize,
        wants_write_protection: bool,
    ) {
        rt::check!((*this).vas_.is_null(), V8_Fatal, c"(vas_) == nullptr");
        rt::check!((*this).base_.is_null(), V8_Fatal, c"(base_) == nullptr");
        let root_space = GetPlatformVirtualAddressSpace();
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
        let mut pkey = optional_i32::__Cr_new_c1160();
        if Self::kUseContiguousMemory && wants_write_protection && ThreadIsolation::Enabled() {
            pkey = optional_i32::__Cr_new_i32_0_i32_ref_389_cba67(ThreadIsolation::pkey());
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
                        rt::same_bytes(PlatformSharedMemoryHandle::new(nullopt)),
                    );
                let _subspace = rt::guard(&raw mut subspace);
                (*this).vas_ = unique_ptr_VirtualAddressSpace::release(&raw mut subspace);
            }
        } else {
            rt::check!(!pkey.__Cr_to_bool_const_7d003(), V8_Fatal, c"!pkey");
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
            rt::temp!(t_2, string);
            ((**((*this).vas_ as *const *const VirtualAddressSpace_vtable)).SetName)((*this).vas_, {
                string::ctor_0(t_2.p(), *kPointerTableAddressSpaceName.p(), rt::zeroed!(allocator_i8));
                t_2.live()
            })
        };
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

    pub unsafe fn FreeTableSegment(this: *mut Self, segment: SegmentedTableBase_SegmentBase) {
        let segment_start: usize = VirtualAddressSpace::base((*this).vas_).wrapping_add(segment.offset() as usize);
        ((**((*this).vas_ as *const *const VirtualAddressSpace_vtable)).FreePages)(
            (*this).vas_,
            segment_start,
            Self::kSegmentSize,
        );
    }

    pub unsafe fn TryAllocateSegment(this: *mut Self) -> optional_SegmentBase {
        let start: usize = ((**((*this).vas_ as *const *const VirtualAddressSpace_vtable)).AllocatePages)(
            (*this).vas_,
            VirtualAddressSpace::kNoHint,
            Self::kSegmentSize,
            Self::kSegmentSize,
            page_permissions::kReadWrite,
        );
        if start == 0 {
            return optional_SegmentBase::new();
        }
        let offset = start.wrapping_sub(VirtualAddressSpace::base((*this).vas_)) as u32;
        let segment = SegmentedTableBase_SegmentBase::At(offset);
        optional_SegmentBase::new_SegmentBase_0(segment)
    }

    pub unsafe fn AllocateReadOnlySegment(this: *mut Self) -> SegmentedTableBase_SegmentBase {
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

// *
// A table with a fixed maximum size split into segments.
//
// The table provides thread-safe methods to allocate and free segments. It is
// completely agnostic to entries stored on the Segments. See specific
// subclasses on how these tables are managed on Entry-level.
//
// The table also provides low-level allocation of read-only segments. Read-only
// segment handling is assumed to run single-threaded.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SegmentedTableBase {
    // The pointer to the base of the virtual address space backing this table.
    // All entry accesses happen through this pointer. It is equivalent to
    // `vas_->base()` and is effectively const after initialization since the
    // backing memory is never reallocated.
    pub base_: *mut rt::c_void,
    // The virtual address space backing this table. This is used to manage the
    // underlying OS pages, in particular to allocate and free the segments that
    // make up the table.
    pub vas_: *mut VirtualAddressSpace,
    // Used to keep track of actually used RO segments.
    pub read_only_segments_used_: u32,
    // RO reservation size.
    pub read_only_reservation_size_: usize,
}

impl SegmentedTableBase {
    // On 64 bit, we use a large address space reservation for the table memory.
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

    // Returns true if this table has been initialized.
    #[inline]
    pub unsafe fn is_initialized(this: *const Self) -> bool { !(*this).vas_.is_null() }

    // Returns the base address of this table.
    #[inline]
    pub unsafe fn base(this: *const Self) -> usize { (*this).base_ as usize }

    // Returns the number of read-only segments allocated and in-use.
    #[inline]
    pub unsafe fn read_only_segments_used(this: *const Self) -> u32 { (*this).read_only_segments_used_ }

    // static
    #[inline]
    pub unsafe fn BaseOffset() -> usize { offset_of!(Self, base_) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SegmentedTableBase_SegmentBase {
    // A segment is identified by its number, which is its offset from the base
    // of the table divided by the segment size.
    pub number_: u32,
}

impl SegmentedTableBase_SegmentBase {
    // Returns the segment starting at the specified offset from the base of the
    // table.
    #[inline]
    pub unsafe fn At(offset: u32) -> Self {
        let number = (offset as usize / SegmentedTableBase::kSegmentSize) as u32;
        Self::new(number)
    }

    // The segments of a table are numbered sequentially. This method returns
    // the number of this segment.
    #[inline]
    pub unsafe fn number(self) -> u32 { self.number_ }

    // Returns the offset of this segment from the table base.
    #[inline]
    pub unsafe fn offset(self) -> u32 { self.number_.wrapping_mul(SegmentedTableBase::kSegmentSize as u32) }

    // Segments are ordered by their `number()`.
    #[inline]
    pub unsafe fn op_lt(self, other: Self) -> bool { self.number_ < other.number_ }

    #[inline]
    pub unsafe fn op_eq(self, other: Self) -> bool { self.number_ == other.number_ }

    #[inline]
    pub unsafe fn op_ne(self, other: Self) -> bool { self.number_ != other.number_ }

    // Initialize a segment given its number.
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

// *
// A thread-safe table with a fixed maximum size split into segments.
//
// The table provides thread-safe methods to allocate and free of segments and
// an inline freelist implementation. Allocation and Freeing of entries is
// implemented in subclasses since it depends on if the table is manually
// managed or GCed.
//
// For the purpose of memory management, the table is partitioned into Segments
// (for example 64kb memory chunks) that are grouped together in "Spaces". All
// segments in a space share a freelist, and so entry allocation and garbage
// collection happen on the level of spaces.
//
// The Entry type defines how the freelist is represented. For that, it must
// implement the following methods:
// - void MakeFreelistEntry(uint32_t next_entry_index)
// - uint32_t GetNextFreelistEntry()
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SegmentedTable_f810 {
    pub base: SegmentedTableBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SegmentedTable_63dc {
    pub base: SegmentedTableBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SegmentedTable_JSDispatchEntry_536870912 {
    pub base: SegmentedTableBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SegmentedTable_6649 {
    pub base: SegmentedTableBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SegmentedTable_b8f1 {
    pub base: SegmentedTableBase,
}

impl SegmentedTable_f810 {
    pub const kEntrySize: i32 = size_of::<CppHeapPointerTableEntry>() as i32;
}

impl SegmentedTable_63dc {
    pub const kEntrySize: i32 = size_of::<ExternalPointerTableEntry>() as i32;
}

impl SegmentedTable_JSDispatchEntry_536870912 {
    pub const kEntrySize: i32 = size_of::<JSDispatchEntry>() as i32;
}

impl SegmentedTable_6649 {
    pub const kEntrySize: i32 = size_of::<TrustedPointerTableEntry>() as i32;
}

impl SegmentedTable_b8f1 {
    pub const kEntrySize: i32 = size_of::<WasmCodePointerTableEntry>() as i32;
}

impl SegmentedTable_f810 {
    pub const kEntriesPerSegment: usize = SegmentedTableBase::kSegmentSize / Self::kEntrySize as usize;
}

impl SegmentedTable_63dc {
    pub const kEntriesPerSegment: usize = SegmentedTableBase::kSegmentSize / Self::kEntrySize as usize;
}

impl SegmentedTable_JSDispatchEntry_536870912 {
    pub const kEntriesPerSegment: usize = SegmentedTableBase::kSegmentSize / Self::kEntrySize as usize;
}

impl SegmentedTable_6649 {
    pub const kEntriesPerSegment: usize = SegmentedTableBase::kSegmentSize / Self::kEntrySize as usize;
}

impl SegmentedTable_b8f1 {
    pub const kEntriesPerSegment: usize = SegmentedTableBase::kSegmentSize / Self::kEntrySize as usize;
}

impl SegmentedTable_f810 {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: SegmentedTableBase::new() } }
}

impl SegmentedTable_63dc {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: SegmentedTableBase::new() } }
}

impl SegmentedTable_JSDispatchEntry_536870912 {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: SegmentedTableBase::new() } }
}

impl SegmentedTable_6649 {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: SegmentedTableBase::new() } }
}

impl SegmentedTable_b8f1 {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: SegmentedTableBase::new() } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SegmentedTable_f810_Segment {
    pub base: SegmentedTableBase_SegmentBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SegmentedTable_63dc_Segment {
    pub base: SegmentedTableBase_SegmentBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SegmentedTable_JSDispatchEntry_536870912_Segment {
    pub base: SegmentedTableBase_SegmentBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SegmentedTable_6649_Segment {
    pub base: SegmentedTableBase_SegmentBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SegmentedTable_b8f1_Segment {
    pub base: SegmentedTableBase_SegmentBase,
}

impl SegmentedTable_f810_Segment {
    // Returns the segment from the base class.
    #[inline]
    pub unsafe fn From(base: SegmentedTableBase_SegmentBase) -> Self { Self::new(base) }
}

impl SegmentedTable_63dc_Segment {
    #[inline]
    pub unsafe fn From(base: SegmentedTableBase_SegmentBase) -> Self { Self::new_SegmentBase(base) }
}

impl SegmentedTable_JSDispatchEntry_536870912_Segment {
    #[inline]
    pub unsafe fn From(base: SegmentedTableBase_SegmentBase) -> Self { Self::new(base) }
}

impl SegmentedTable_6649_Segment {
    #[inline]
    pub unsafe fn From(base: SegmentedTableBase_SegmentBase) -> Self { Self::new(base) }
}

impl SegmentedTable_b8f1_Segment {
    #[inline]
    pub unsafe fn From(base: SegmentedTableBase_SegmentBase) -> Self { Self::new_SegmentBase(base) }
}

impl SegmentedTable_f810_Segment {
    // Returns the index of the first entry in this segment.
    #[inline]
    pub unsafe fn first_entry(self) -> u32 {
        self.base.number_.wrapping_mul(SegmentedTable_f810::kEntriesPerSegment as u32)
    }
}

impl SegmentedTable_63dc_Segment {
    #[inline]
    pub unsafe fn first_entry(self) -> u32 {
        self.base.number_.wrapping_mul(SegmentedTable_63dc::kEntriesPerSegment as u32)
    }
}

impl SegmentedTable_JSDispatchEntry_536870912_Segment {
    #[inline]
    pub unsafe fn first_entry(self) -> u32 {
        self.base.number_.wrapping_mul(SegmentedTable_JSDispatchEntry_536870912::kEntriesPerSegment as u32)
    }
}

impl SegmentedTable_6649_Segment {
    #[inline]
    pub unsafe fn first_entry(self) -> u32 {
        self.base.number_.wrapping_mul(SegmentedTable_6649::kEntriesPerSegment as u32)
    }
}

impl SegmentedTable_b8f1_Segment {
    #[inline]
    pub unsafe fn first_entry(self) -> u32 {
        self.base.number_.wrapping_mul(SegmentedTable_b8f1::kEntriesPerSegment as u32)
    }
}

impl SegmentedTable_f810_Segment {
    // Return the index of the last entry in this segment.
    #[inline]
    pub unsafe fn last_entry(self) -> u32 {
        self.first_entry().wrapping_add(SegmentedTable_f810::kEntriesPerSegment as u32).wrapping_sub(1)
    }
}

impl SegmentedTable_63dc_Segment {
    #[inline]
    pub unsafe fn last_entry(self) -> u32 {
        self.first_entry().wrapping_add(SegmentedTable_63dc::kEntriesPerSegment as u32).wrapping_sub(1)
    }
}

impl SegmentedTable_JSDispatchEntry_536870912_Segment {
    #[inline]
    pub unsafe fn last_entry(self) -> u32 {
        self.first_entry()
            .wrapping_add(SegmentedTable_JSDispatchEntry_536870912::kEntriesPerSegment as u32)
            .wrapping_sub(1)
    }
}

impl SegmentedTable_6649_Segment {
    #[inline]
    pub unsafe fn last_entry(self) -> u32 {
        self.first_entry().wrapping_add(SegmentedTable_6649::kEntriesPerSegment as u32).wrapping_sub(1)
    }
}

impl SegmentedTable_b8f1_Segment {
    #[inline]
    pub unsafe fn last_entry(self) -> u32 {
        self.first_entry().wrapping_add(SegmentedTable_b8f1::kEntriesPerSegment as u32).wrapping_sub(1)
    }
}

impl SegmentedTable_63dc_Segment {
    // Initialize a segment given its number.
    #[inline]
    pub unsafe fn new(number: u32) -> Self { Self { base: SegmentedTableBase_SegmentBase::new(number) } }
}

impl SegmentedTable_b8f1_Segment {
    #[inline]
    pub unsafe fn new(number: u32) -> Self { Self { base: SegmentedTableBase_SegmentBase::new(number) } }
}

impl SegmentedTable_f810_Segment {
    // Create from untyped base class.
    #[inline]
    pub unsafe fn new(base: SegmentedTableBase_SegmentBase) -> Self {
        Self { base: SegmentedTableBase_SegmentBase::new(base.number()) }
    }
}

impl SegmentedTable_63dc_Segment {
    #[inline]
    pub unsafe fn new_SegmentBase(base: SegmentedTableBase_SegmentBase) -> Self {
        Self { base: SegmentedTableBase_SegmentBase::new(base.number()) }
    }
}

impl SegmentedTable_JSDispatchEntry_536870912_Segment {
    #[inline]
    pub unsafe fn new(base: SegmentedTableBase_SegmentBase) -> Self {
        Self { base: SegmentedTableBase_SegmentBase::new(base.number()) }
    }
}

impl SegmentedTable_6649_Segment {
    #[inline]
    pub unsafe fn new(base: SegmentedTableBase_SegmentBase) -> Self {
        Self { base: SegmentedTableBase_SegmentBase::new(base.number()) }
    }
}

impl SegmentedTable_b8f1_Segment {
    #[inline]
    pub unsafe fn new_SegmentBase(base: SegmentedTableBase_SegmentBase) -> Self {
        Self { base: SegmentedTableBase_SegmentBase::new(base.number()) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SegmentedTable_f810_FreelistHead {
    pub next_: u32,
    pub length_: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SegmentedTable_63dc_FreelistHead {
    pub next_: u32,
    pub length_: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SegmentedTable_JSDispatchEntry_536870912_FreelistHead {
    pub next_: u32,
    pub length_: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SegmentedTable_6649_FreelistHead {
    pub next_: u32,
    pub length_: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SegmentedTable_b8f1_FreelistHead {
    pub next_: u32,
    pub length_: u32,
}

impl SegmentedTable_f810_FreelistHead {
    #[inline]
    pub unsafe fn new() -> Self { Self { next_: 0, length_: 0 } }
}

impl SegmentedTable_63dc_FreelistHead {
    #[inline]
    pub unsafe fn new() -> Self { Self { next_: 0, length_: 0 } }
}

impl SegmentedTable_JSDispatchEntry_536870912_FreelistHead {
    #[inline]
    pub unsafe fn new() -> Self { Self { next_: 0, length_: 0 } }
}

impl SegmentedTable_6649_FreelistHead {
    #[inline]
    pub unsafe fn new() -> Self { Self { next_: 0, length_: 0 } }
}

impl SegmentedTable_b8f1_FreelistHead {
    #[inline]
    pub unsafe fn new() -> Self { Self { next_: 0, length_: 0 } }
}

impl SegmentedTable_f810_FreelistHead {
    #[inline]
    pub unsafe fn new_u32(next: u32, length: u32) -> Self { Self { next_: next, length_: length } }
}

impl SegmentedTable_63dc_FreelistHead {
    #[inline]
    pub unsafe fn new_u32(next: u32, length: u32) -> Self { Self { next_: next, length_: length } }
}

impl SegmentedTable_JSDispatchEntry_536870912_FreelistHead {
    #[inline]
    pub unsafe fn new_u32(next: u32, length: u32) -> Self { Self { next_: next, length_: length } }
}

impl SegmentedTable_6649_FreelistHead {
    #[inline]
    pub unsafe fn new_u32(next: u32, length: u32) -> Self { Self { next_: next, length_: length } }
}

impl SegmentedTable_b8f1_FreelistHead {
    #[inline]
    pub unsafe fn new_u32(next: u32, length: u32) -> Self { Self { next_: next, length_: length } }
}

impl SegmentedTable_f810_FreelistHead {
    // Returns the index of the next entry on the freelist. Returns zero for an
    // empty freelist.
    #[inline]
    pub unsafe fn next(self) -> u32 { self.next_ }
}

impl SegmentedTable_63dc_FreelistHead {
    #[inline]
    pub unsafe fn next(self) -> u32 { self.next_ }
}

impl SegmentedTable_JSDispatchEntry_536870912_FreelistHead {
    #[inline]
    pub unsafe fn next(self) -> u32 { self.next_ }
}

impl SegmentedTable_6649_FreelistHead {
    #[inline]
    pub unsafe fn next(self) -> u32 { self.next_ }
}

impl SegmentedTable_b8f1_FreelistHead {
    #[inline]
    pub unsafe fn next(self) -> u32 { self.next_ }
}

impl SegmentedTable_f810_FreelistHead {
    // Returns the total length of the freelist.
    #[inline]
    pub unsafe fn length(self) -> u32 { self.length_ }
}

impl SegmentedTable_63dc_FreelistHead {
    #[inline]
    pub unsafe fn length(self) -> u32 { self.length_ }
}

impl SegmentedTable_JSDispatchEntry_536870912_FreelistHead {
    #[inline]
    pub unsafe fn length(self) -> u32 { self.length_ }
}

impl SegmentedTable_6649_FreelistHead {
    #[inline]
    pub unsafe fn length(self) -> u32 { self.length_ }
}

impl SegmentedTable_b8f1_FreelistHead {
    #[inline]
    pub unsafe fn length(self) -> u32 { self.length_ }
}

impl SegmentedTable_f810_FreelistHead {
    // Returns whether the freelist is empty, i.e., it's length is zero.
    #[inline]
    pub unsafe fn is_empty(self) -> bool { self.length_ == 0 }
}

impl SegmentedTable_63dc_FreelistHead {
    #[inline]
    pub unsafe fn is_empty(self) -> bool { self.length_ == 0 }
}

impl SegmentedTable_JSDispatchEntry_536870912_FreelistHead {
    #[inline]
    pub unsafe fn is_empty(self) -> bool { self.length_ == 0 }
}

impl SegmentedTable_6649_FreelistHead {
    #[inline]
    pub unsafe fn is_empty(self) -> bool { self.length_ == 0 }
}

impl SegmentedTable_b8f1_FreelistHead {
    #[inline]
    pub unsafe fn is_empty(self) -> bool { self.length_ == 0 }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SegmentedTable_f810_WriteIterator {
    pub base_: *mut CppHeapPointerTableEntry,
    pub segment_: SegmentedTable_f810_Segment,
    pub index_: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SegmentedTable_63dc_WriteIterator {
    pub base_: *mut ExternalPointerTableEntry,
    pub segment_: SegmentedTable_63dc_Segment,
    pub index_: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SegmentedTable_JSDispatchEntry_536870912_WriteIterator {
    pub base_: *mut JSDispatchEntry,
    pub segment_: SegmentedTable_JSDispatchEntry_536870912_Segment,
    pub index_: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SegmentedTable_6649_WriteIterator {
    pub base_: *mut TrustedPointerTableEntry,
    pub segment_: SegmentedTable_6649_Segment,
    pub index_: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SegmentedTable_b8f1_WriteIterator {
    pub base_: *mut WasmCodePointerTableEntry,
    pub segment_: SegmentedTable_b8f1_Segment,
    pub index_: u32,
}

impl SegmentedTable_f810_WriteIterator {
    #[inline]
    pub unsafe fn new(base: *mut CppHeapPointerTableEntry, segment: SegmentedTable_f810_Segment, index: u32) -> Self {
        Self { base_: base, segment_: segment, index_: index }
    }
}

impl SegmentedTable_63dc_WriteIterator {
    #[inline]
    pub unsafe fn new(base: *mut ExternalPointerTableEntry, segment: SegmentedTable_63dc_Segment, index: u32) -> Self {
        Self { base_: base, segment_: segment, index_: index }
    }
}

impl SegmentedTable_JSDispatchEntry_536870912_WriteIterator {
    #[inline]
    pub unsafe fn new(
        base: *mut JSDispatchEntry,
        segment: SegmentedTable_JSDispatchEntry_536870912_Segment,
        index: u32,
    ) -> Self {
        Self { base_: base, segment_: segment, index_: index }
    }
}

impl SegmentedTable_6649_WriteIterator {
    #[inline]
    pub unsafe fn new(base: *mut TrustedPointerTableEntry, segment: SegmentedTable_6649_Segment, index: u32) -> Self {
        Self { base_: base, segment_: segment, index_: index }
    }
}

impl SegmentedTable_b8f1_WriteIterator {
    #[inline]
    pub unsafe fn new(base: *mut WasmCodePointerTableEntry, segment: SegmentedTable_b8f1_Segment, index: u32) -> Self {
        Self { base_: base, segment_: segment, index_: index }
    }
}

impl SegmentedTable_f810_WriteIterator {
    #[inline]
    pub unsafe fn index(self) -> u32 { self.index_ }
}

impl SegmentedTable_63dc_WriteIterator {
    #[inline]
    pub unsafe fn index(self) -> u32 { self.index_ }
}

impl SegmentedTable_JSDispatchEntry_536870912_WriteIterator {
    #[inline]
    pub unsafe fn index(self) -> u32 { self.index_ }
}

impl SegmentedTable_6649_WriteIterator {
    #[inline]
    pub unsafe fn index(self) -> u32 { self.index_ }
}

impl SegmentedTable_b8f1_WriteIterator {
    #[inline]
    pub unsafe fn index(self) -> u32 { self.index_ }
}

impl SegmentedTable_f810_WriteIterator {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut CppHeapPointerTableEntry { self.base_.offset(self.index_ as isize) }
}

impl SegmentedTable_63dc_WriteIterator {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut ExternalPointerTableEntry { self.base_.offset(self.index_ as isize) }
}

impl SegmentedTable_JSDispatchEntry_536870912_WriteIterator {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut JSDispatchEntry { self.base_.offset(self.index_ as isize) }
}

impl SegmentedTable_6649_WriteIterator {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut TrustedPointerTableEntry { self.base_.offset(self.index_ as isize) }
}

impl SegmentedTable_b8f1_WriteIterator {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut WasmCodePointerTableEntry { self.base_.offset(self.index_ as isize) }
}

impl SegmentedTable_JSDispatchEntry_536870912_WriteIterator {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut JSDispatchEntry { self.base_.offset(self.index_ as isize) }
}

impl SegmentedTable_f810_WriteIterator {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).index_ = (*this).index_.wrapping_add(1);
        this
    }
}

impl SegmentedTable_63dc_WriteIterator {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).index_ = (*this).index_.wrapping_add(1);
        this
    }
}

impl SegmentedTable_JSDispatchEntry_536870912_WriteIterator {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).index_ = (*this).index_.wrapping_add(1);
        this
    }
}

impl SegmentedTable_6649_WriteIterator {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).index_ = (*this).index_.wrapping_add(1);
        this
    }
}

impl SegmentedTable_b8f1_WriteIterator {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).index_ = (*this).index_.wrapping_add(1);
        this
    }
}

impl SegmentedTable_JSDispatchEntry_536870912_WriteIterator {
    #[inline]
    pub unsafe fn op_dec(this: *mut Self) -> *mut Self {
        (*this).index_ = (*this).index_.wrapping_sub(1);
        this
    }
}

impl SegmentedTable_6649_WriteIterator {
    #[inline]
    pub unsafe fn op_dec(this: *mut Self) -> *mut Self {
        (*this).index_ = (*this).index_.wrapping_sub(1);
        this
    }
}

impl SegmentedTable_f810_WriteIterator {
    #[inline]
    pub unsafe fn op_ne(self, other: Self) -> bool { self.index_ != other.index_ }
}

impl SegmentedTable_63dc_WriteIterator {
    #[inline]
    pub unsafe fn op_ne(self, other: Self) -> bool { self.index_ != other.index_ }
}

impl SegmentedTable_JSDispatchEntry_536870912_WriteIterator {
    #[inline]
    pub unsafe fn op_ne(self, other: Self) -> bool { self.index_ != other.index_ }
}

impl SegmentedTable_6649_WriteIterator {
    #[inline]
    pub unsafe fn op_ne(self, other: Self) -> bool { self.index_ != other.index_ }
}

impl SegmentedTable_b8f1_WriteIterator {
    #[inline]
    pub unsafe fn op_ne(self, other: Self) -> bool { self.index_ != other.index_ }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SegmentedTable_JSDispatchEntry_536870912_ReverseWriteIterator {
    pub base: __Cr_reverse_iterator_WriteIterator_0a7da,
}

impl SegmentedTable_JSDispatchEntry_536870912_ReverseWriteIterator {
    #[inline]
    pub unsafe fn new(p1: SegmentedTable_JSDispatchEntry_536870912_WriteIterator) -> Self {
        Self { base: __Cr_reverse_iterator_WriteIterator_0a7da::new(p1) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SegmentedTable_6649_ReverseWriteIterator {
    pub base: __Cr_reverse_iterator_WriteIterator_1bd15,
}

impl SegmentedTable_6649_ReverseWriteIterator {
    #[inline]
    pub unsafe fn new(p1: SegmentedTable_6649_WriteIterator) -> Self {
        Self { base: __Cr_reverse_iterator_WriteIterator_1bd15::new(p1) }
    }
}

impl SegmentedTable_JSDispatchEntry_536870912_ReverseWriteIterator {
    #[inline]
    pub unsafe fn index(self) -> u32 { __Cr_prev_WriteIterator_0_WriteIterator_41_5dcc1(self.base.base()).index() }
}

impl SegmentedTable_6649_ReverseWriteIterator {
    #[inline]
    pub unsafe fn index(self) -> u32 { __Cr_prev_WriteIterator_0_WriteIterator_41_9361c(self.base.base()).index() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SegmentedTable_f810_WritableRange {
    pub base_: *mut CppHeapPointerTableEntry,
    pub segment_: SegmentedTable_f810_Segment,
    pub write_scope_: NopRwxMemoryWriteScope,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SegmentedTable_63dc_WritableRange {
    pub base_: *mut ExternalPointerTableEntry,
    pub segment_: SegmentedTable_63dc_Segment,
    pub write_scope_: NopRwxMemoryWriteScope,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SegmentedTable_JSDispatchEntry_536870912_WritableRange {
    pub base_: *mut JSDispatchEntry,
    pub segment_: SegmentedTable_JSDispatchEntry_536870912_Segment,
    pub write_scope_: RwxMemoryWriteScope,
}

impl rt::Destroy for SegmentedTable_JSDispatchEntry_536870912_WritableRange {
    #[inline(always)]
    unsafe fn destroy(this: *mut SegmentedTable_JSDispatchEntry_536870912_WritableRange) {
        SegmentedTable_JSDispatchEntry_536870912_WritableRange::dtor(this)
    }
}

impl SegmentedTable_JSDispatchEntry_536870912_WritableRange {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { RwxMemoryWriteScope::dtor(&raw mut (*this).write_scope_); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SegmentedTable_6649_WritableRange {
    pub base_: *mut TrustedPointerTableEntry,
    pub segment_: SegmentedTable_6649_Segment,
    pub write_scope_: NopRwxMemoryWriteScope,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SegmentedTable_b8f1_WritableRange {
    pub base_: *mut WasmCodePointerTableEntry,
    pub segment_: SegmentedTable_b8f1_Segment,
    pub write_scope_: RwxMemoryWriteScope,
}

impl rt::Destroy for SegmentedTable_b8f1_WritableRange {
    #[inline(always)]
    unsafe fn destroy(this: *mut SegmentedTable_b8f1_WritableRange) { SegmentedTable_b8f1_WritableRange::dtor(this) }
}

impl SegmentedTable_b8f1_WritableRange {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { RwxMemoryWriteScope::dtor(&raw mut (*this).write_scope_); }
}

impl SegmentedTable_f810_WritableRange {
    #[inline]
    pub unsafe fn new(base: *mut CppHeapPointerTableEntry, segment: SegmentedTable_f810_Segment) -> Self {
        Self {
            base_: base,
            segment_: segment,
            write_scope_: NopRwxMemoryWriteScope::new(c"pointer table write".as_ptr()),
        }
    }
}

impl SegmentedTable_63dc_WritableRange {
    #[inline]
    pub unsafe fn new(base: *mut ExternalPointerTableEntry, segment: SegmentedTable_63dc_Segment) -> Self {
        Self {
            base_: base,
            segment_: segment,
            write_scope_: NopRwxMemoryWriteScope::new(c"pointer table write".as_ptr()),
        }
    }
}

impl SegmentedTable_JSDispatchEntry_536870912_WritableRange {
    #[inline]
    pub unsafe fn new(base: *mut JSDispatchEntry, segment: SegmentedTable_JSDispatchEntry_536870912_Segment) -> Self {
        Self { base_: base, segment_: segment, write_scope_: RwxMemoryWriteScope::new(c"pointer table write".as_ptr()) }
    }
}

impl SegmentedTable_6649_WritableRange {
    #[inline]
    pub unsafe fn new(base: *mut TrustedPointerTableEntry, segment: SegmentedTable_6649_Segment) -> Self {
        Self {
            base_: base,
            segment_: segment,
            write_scope_: NopRwxMemoryWriteScope::new(c"pointer table write".as_ptr()),
        }
    }
}

impl SegmentedTable_b8f1_WritableRange {
    #[inline]
    pub unsafe fn new(base: *mut WasmCodePointerTableEntry, segment: SegmentedTable_b8f1_Segment) -> Self {
        Self { base_: base, segment_: segment, write_scope_: RwxMemoryWriteScope::new(c"pointer table write".as_ptr()) }
    }
}

impl SegmentedTable_f810_WritableRange {
    #[inline]
    pub unsafe fn begin(this: *const Self) -> SegmentedTable_f810_WriteIterator {
        SegmentedTable_f810_WriteIterator::new((*this).base_, (*this).segment_, (*this).segment_.first_entry())
    }
}

impl SegmentedTable_63dc_WritableRange {
    #[inline]
    pub unsafe fn begin(this: *const Self) -> SegmentedTable_63dc_WriteIterator {
        SegmentedTable_63dc_WriteIterator::new((*this).base_, (*this).segment_, (*this).segment_.first_entry())
    }
}

impl SegmentedTable_JSDispatchEntry_536870912_WritableRange {
    #[inline]
    pub unsafe fn begin(this: *const Self) -> SegmentedTable_JSDispatchEntry_536870912_WriteIterator {
        SegmentedTable_JSDispatchEntry_536870912_WriteIterator::new(
            (*this).base_,
            (*this).segment_,
            (*this).segment_.first_entry(),
        )
    }
}

impl SegmentedTable_6649_WritableRange {
    #[inline]
    pub unsafe fn begin(this: *const Self) -> SegmentedTable_6649_WriteIterator {
        SegmentedTable_6649_WriteIterator::new((*this).base_, (*this).segment_, (*this).segment_.first_entry())
    }
}

impl SegmentedTable_b8f1_WritableRange {
    #[inline]
    pub unsafe fn begin(this: *const Self) -> SegmentedTable_b8f1_WriteIterator {
        SegmentedTable_b8f1_WriteIterator::new((*this).base_, (*this).segment_, (*this).segment_.first_entry())
    }
}

impl SegmentedTable_f810_WritableRange {
    #[inline]
    pub unsafe fn end(this: *const Self) -> SegmentedTable_f810_WriteIterator {
        SegmentedTable_f810_WriteIterator::new(
            (*this).base_,
            (*this).segment_,
            (*this).segment_.last_entry().wrapping_add(1),
        )
    }
}

impl SegmentedTable_63dc_WritableRange {
    #[inline]
    pub unsafe fn end(this: *const Self) -> SegmentedTable_63dc_WriteIterator {
        SegmentedTable_63dc_WriteIterator::new(
            (*this).base_,
            (*this).segment_,
            (*this).segment_.last_entry().wrapping_add(1),
        )
    }
}

impl SegmentedTable_JSDispatchEntry_536870912_WritableRange {
    #[inline]
    pub unsafe fn end(this: *const Self) -> SegmentedTable_JSDispatchEntry_536870912_WriteIterator {
        SegmentedTable_JSDispatchEntry_536870912_WriteIterator::new(
            (*this).base_,
            (*this).segment_,
            (*this).segment_.last_entry().wrapping_add(1),
        )
    }
}

impl SegmentedTable_6649_WritableRange {
    #[inline]
    pub unsafe fn end(this: *const Self) -> SegmentedTable_6649_WriteIterator {
        SegmentedTable_6649_WriteIterator::new(
            (*this).base_,
            (*this).segment_,
            (*this).segment_.last_entry().wrapping_add(1),
        )
    }
}

impl SegmentedTable_b8f1_WritableRange {
    #[inline]
    pub unsafe fn end(this: *const Self) -> SegmentedTable_b8f1_WriteIterator {
        SegmentedTable_b8f1_WriteIterator::new(
            (*this).base_,
            (*this).segment_,
            (*this).segment_.last_entry().wrapping_add(1),
        )
    }
}

impl SegmentedTable_JSDispatchEntry_536870912_WritableRange {
    #[inline]
    pub unsafe fn rbegin(this: *const Self) -> SegmentedTable_JSDispatchEntry_536870912_ReverseWriteIterator {
        SegmentedTable_JSDispatchEntry_536870912_ReverseWriteIterator::new(Self::end(this))
    }
}

impl SegmentedTable_6649_WritableRange {
    #[inline]
    pub unsafe fn rbegin(this: *const Self) -> SegmentedTable_6649_ReverseWriteIterator {
        SegmentedTable_6649_ReverseWriteIterator::new(Self::end(this))
    }
}

impl SegmentedTable_JSDispatchEntry_536870912_WritableRange {
    #[inline]
    pub unsafe fn rend(this: *const Self) -> SegmentedTable_JSDispatchEntry_536870912_ReverseWriteIterator {
        SegmentedTable_JSDispatchEntry_536870912_ReverseWriteIterator::new(Self::begin(this))
    }
}

impl SegmentedTable_6649_WritableRange {
    #[inline]
    pub unsafe fn rend(this: *const Self) -> SegmentedTable_6649_ReverseWriteIterator {
        SegmentedTable_6649_ReverseWriteIterator::new(Self::begin(this))
    }
}
