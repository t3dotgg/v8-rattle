// Copyright 2012 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/utils/allocation.cc, src/utils/allocation.h

use crate::include::v8_internal::kNullAddress;
use crate::include::v8_platform::{
    PageAllocator, PageAllocator_AllocationHint, PageAllocator_Permission, PageAllocator_vtable, Platform_vtable,
    VirtualAddressSpace,
};
use crate::src::base::address_region::AddressRegion;
use crate::src::base::bounded_page_allocator::{BoundedPageAllocator, PageFreeingMode, PageInitializationMode};
use crate::src::base::logging::{CmpEQImpl_usize_usize, CmpNEImpl_usize_usize, V8_Fatal};
use crate::src::base::macros::{AlignedAddress_void, IsAligned_usize_usize, RoundDown_usize, RoundUp_usize};
use crate::src::base::platform::memory::{AlignedAlloc, Free, Malloc};
use crate::src::codegen::machine_type::MachineType;
use crate::src::copies::base::lazy_instance::{
    LeakyObject_PageAllocator, LeakyObject_PageAllocatorInitializer, LeakyObject_VirtualAddressSpace,
};
use crate::src::copies::base::platform::memory::{AllocateAtLeast_i8, AllocationResult_i8_ptr, AllocationResult_void_ptr};
use crate::src::copies::lib::__memory::unique_ptr::{make_unique_2788, unique_ptr_BoundedPageAllocator};
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::v8_flags;
use crate::src::heap::memory_pool::MemoryPool;
use crate::src::init::isolate_group::IsolateGroup;
use crate::src::init::v8::{V8, V8_kNoOOMDetails};
use crate::src::sandbox::sandbox::Sandbox;
use crate::src::utils::memcopy::MemCopy;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PageAllocatorInitializer {
    pub page_allocator_: *mut PageAllocator,
}

impl PageAllocatorInitializer {
    #[inline]
    pub unsafe fn new() -> Self {
        let this_1 = V8::GetCurrentPlatform();
        let mut this =
            Self { page_allocator_: ((**(this_1 as *const *const Platform_vtable)).GetPageAllocator)(this_1) };
        if this.page_allocator_.is_null() {
            if PageAllocatorInitializer_new_default_page_allocator_guard.begin() {
                LeakyObject_PageAllocator::ctor(PageAllocatorInitializer_new_default_page_allocator.p());
                PageAllocatorInitializer_new_default_page_allocator_guard.end();
            }
            this.page_allocator_ =
                LeakyObject_PageAllocator::get(PageAllocatorInitializer_new_default_page_allocator.p())
                    as *mut PageAllocator;
        }
        this
    }
}

pub static PageAllocatorInitializer_new_default_page_allocator: rt::Global<LeakyObject_PageAllocator> =
    rt::Global::zeroed();

pub static PageAllocatorInitializer_new_default_page_allocator_guard: rt::StaticGuard = rt::StaticGuard::new();

impl PageAllocatorInitializer {
    #[inline]
    pub unsafe fn page_allocator(self) -> *mut PageAllocator { self.page_allocator_ }

    #[inline]
    pub unsafe fn SetPageAllocatorForTesting(this: *mut Self, allocator: *mut PageAllocator) {
        (*this).page_allocator_ = allocator;
    }
}

pub static GetPageAllocatorInitializer_object: rt::Global<LeakyObject_PageAllocatorInitializer> = rt::Global::zeroed();

pub static GetPageAllocatorInitializer_object_guard: rt::StaticGuard = rt::StaticGuard::new();

pub unsafe fn GetPageAllocatorInitializer() -> *mut PageAllocatorInitializer {
    if GetPageAllocatorInitializer_object_guard.begin() {
        LeakyObject_PageAllocatorInitializer::ctor(GetPageAllocatorInitializer_object.p());
        GetPageAllocatorInitializer_object_guard.end();
    }
    LeakyObject_PageAllocatorInitializer::get(GetPageAllocatorInitializer_object.p())
}

// We will attempt allocation this many times. After each failure, we call
// OnCriticalMemoryPressure to try to free some memory.
pub const kAllocationTries: i32 = 2;

pub unsafe fn GetPlatformPageAllocator() -> *mut PageAllocator { (*GetPageAllocatorInitializer()).page_allocator() }

pub unsafe fn GetPlatformVirtualAddressSpace() -> *mut VirtualAddressSpace {
    if GetPlatformVirtualAddressSpace_vas_guard.begin() {
        LeakyObject_VirtualAddressSpace::ctor(GetPlatformVirtualAddressSpace_vas.p());
        GetPlatformVirtualAddressSpace_vas_guard.end();
    }
    &raw mut (*LeakyObject_VirtualAddressSpace::get(GetPlatformVirtualAddressSpace_vas.p())).base.base
}

pub static GetPlatformVirtualAddressSpace_vas: rt::Global<LeakyObject_VirtualAddressSpace> = rt::Global::zeroed();

pub static GetPlatformVirtualAddressSpace_vas_guard: rt::StaticGuard = rt::StaticGuard::new();

pub unsafe fn GetSandboxPageAllocator() -> *mut PageAllocator {
    rt::check!(Sandbox::is_initialized(Sandbox::current()), V8_Fatal, c"Sandbox::current()->is_initialized()");
    Sandbox::page_allocator(Sandbox::current())
}

pub unsafe fn SetPlatformPageAllocatorForTesting(new_page_allocator: *mut PageAllocator) -> *mut PageAllocator {
    let old_page_allocator = GetPlatformPageAllocator();
    PageAllocatorInitializer::SetPageAllocatorForTesting(GetPageAllocatorInitializer(), new_page_allocator);
    old_page_allocator
}

impl Malloced {
    pub unsafe fn op_new(size: usize) -> *mut rt::c_void {
        let result = AllocWithRetry(size, Some(Malloc));
        if result.is_null() {
            V8::FatalProcessOutOfMemory(
                std::ptr::null_mut::<Isolate>(),
                c"Malloced operator new".as_ptr(),
                V8_kNoOOMDetails.p(),
            );
        }
        result
    }

    pub unsafe fn op_delete(p: *mut rt::c_void) { Free(p); }
}

pub unsafe fn StrDup(str_: *const i8) -> *mut i8 {
    let length: usize = rt::strlen(str_);
    let result = NewArray_i8(length.wrapping_add(1));
    MemCopy(result as *mut rt::c_void, str_ as *const rt::c_void, length);
    *result.add(length) = 0;
    result
}

pub unsafe fn StrNDup(str_: *const i8, n: usize) -> *mut i8 {
    let mut length: usize = rt::strlen(str_);
    if n < length {
        length = n;
    }
    let result = NewArray_i8(length.wrapping_add(1));
    MemCopy(result as *mut rt::c_void, str_ as *const rt::c_void, length);
    *result.add(length) = 0;
    result
}

pub unsafe fn AllocWithRetry(size: usize, malloc_fn: Option<unsafe fn(usize) -> *mut rt::c_void>) -> *mut rt::c_void {
    let mut result: *mut rt::c_void = std::ptr::null_mut::<rt::c_void>();
    for _ in 0..kAllocationTries {
        result = rt::known(malloc_fn)(size);
        if !result.is_null() {
            break;
        }
        OnCriticalMemoryPressure();
    }
    result
}

pub unsafe fn AllocAtLeastWithRetry(size: usize) -> AllocationResult_void_ptr {
    let mut result = AllocationResult_i8_ptr { ptr: std::ptr::null_mut::<i8>(), count: 0 };
    for _ in 0..kAllocationTries {
        result = AllocateAtLeast_i8(size);
        if !result.ptr.is_null() {
            break;
        }
        OnCriticalMemoryPressure();
    }
    AllocationResult_void_ptr { ptr: result.ptr as *mut rt::c_void, count: result.count }
}

pub unsafe fn AlignedAllocWithRetry(size: usize, alignment: usize) -> *mut rt::c_void {
    let mut result: *mut rt::c_void = std::ptr::null_mut::<rt::c_void>();
    for _ in 0..kAllocationTries {
        result = AlignedAlloc(size, alignment);
        if !result.is_null() {
            return result;
        }
        OnCriticalMemoryPressure();
    }
    V8::FatalProcessOutOfMemory(std::ptr::null_mut::<Isolate>(), c"AlignedAlloc".as_ptr(), V8_kNoOOMDetails.p())
}

pub unsafe fn AlignedFree(ptr: *mut rt::c_void) { crate::src::base::platform::memory::AlignedFree(ptr); }

pub unsafe fn AllocatePageSize() -> usize {
    let this_1 = GetPlatformPageAllocator();
    ((**(this_1 as *const *const PageAllocator_vtable)).AllocatePageSize)(this_1)
}

pub unsafe fn CommitPageSize() -> usize {
    let this_1 = GetPlatformPageAllocator();
    ((**(this_1 as *const *const PageAllocator_vtable)).CommitPageSize)(this_1)
}

pub unsafe fn GetRandomMmapAddr() -> *mut rt::c_void {
    let this_1 = GetPlatformPageAllocator();
    ((**(this_1 as *const *const PageAllocator_vtable)).GetRandomMmapAddr)(this_1)
}

pub unsafe fn AllocatePages(
    page_allocator: *mut PageAllocator,
    size: usize,
    alignment: usize,
    access: PageAllocator_Permission,
    mut hint: PageAllocator_AllocationHint,
) -> *mut rt::c_void {
    if hint.Address().is_null() && (*v8_flags.p()).randomize_all_allocations.to_bool() {
        hint = hint.WithAddress(AlignedAddress_void(
            ((**(page_allocator as *const *const PageAllocator_vtable)).GetRandomMmapAddr)(page_allocator),
            alignment,
        ));
    }
    let mut result: *mut rt::c_void = std::ptr::null_mut::<rt::c_void>();
    for _ in 0..kAllocationTries {
        result = ((**(page_allocator as *const *const PageAllocator_vtable)).AllocatePages_2)(
            page_allocator,
            size,
            alignment,
            access,
            hint,
        );
        if !result.is_null() {
            break;
        }
        OnCriticalMemoryPressure();
    }
    result
}

pub unsafe fn FreePages(page_allocator: *mut PageAllocator, address: *mut rt::c_void, size: usize) {
    if !((**(page_allocator as *const *const PageAllocator_vtable)).FreePages)(page_allocator, address, size) {
        V8::FatalProcessOutOfMemory(std::ptr::null_mut::<Isolate>(), c"FreePages".as_ptr(), V8_kNoOOMDetails.p());
    }
}

pub unsafe fn ReleasePages(page_allocator: *mut PageAllocator, address: *mut rt::c_void, size: usize, new_size: usize) {
    rt::check!(
        ((**(page_allocator as *const *const PageAllocator_vtable)).ReleasePages)(
            page_allocator,
            address,
            size,
            new_size
        ),
        V8_Fatal,
        c"page_allocator->ReleasePages(address, size, new_size)"
    );
}

pub unsafe fn SetPermissions_void_ptr(
    page_allocator: *mut PageAllocator,
    address: *mut rt::c_void,
    size: usize,
    access: PageAllocator_Permission,
) -> bool {
    ((**(page_allocator as *const *const PageAllocator_vtable)).SetPermissions)(page_allocator, address, size, access)
}

pub unsafe fn OnCriticalMemoryPressure() {
    if (*v8_flags.p()).memory_pool_release_on_malloc_failures.to_bool() {
        MemoryPool::ReleaseAllImmediately(IsolateGroup::memory_pool(IsolateGroup::current()));
    }
    let this_1 = V8::GetCurrentPlatform();
    ((**(this_1 as *const *const Platform_vtable)).OnCriticalMemoryPressure)(this_1);
}

impl VirtualMemory {
    pub unsafe fn ctor(this: *mut Self) {
        (*this).page_allocator_ = std::ptr::null_mut::<PageAllocator>();
        (*this).region_ = AddressRegion::new();
    }

    pub unsafe fn ctor_PageAllocator_ptr(
        this: *mut Self,
        page_allocator: *mut PageAllocator,
        size: usize,
        hint: PageAllocator_AllocationHint,
        mut alignment: usize,
        permissions: PageAllocator_Permission,
    ) {
        (*this).page_allocator_ = page_allocator;
        (*this).region_ = AddressRegion::new();
        let page_size: usize = ((**((*this).page_allocator_ as *const *const PageAllocator_vtable)).AllocatePageSize)(
            (*this).page_allocator_,
        );
        alignment = RoundUp_usize(alignment, page_size as isize);
        let address = AllocatePages(
            (*this).page_allocator_,
            RoundUp_usize(size, page_size as isize),
            alignment,
            permissions,
            hint,
        ) as usize;
        if address != kNullAddress {
            (*this).region_ = AddressRegion::new_usize(address, size);
        }
    }

    pub unsafe fn dtor(this: *mut Self) {
        if Self::IsReserved(this) {
            Self::Free(this);
        }
    }

    pub unsafe fn Reset(this: *mut Self) {
        (*this).page_allocator_ = std::ptr::null_mut::<PageAllocator>();
        (*this).region_ = AddressRegion::new();
    }

    pub unsafe fn SetPermissions(
        this: *mut Self,
        address: usize,
        size: usize,
        access: PageAllocator_Permission,
    ) -> bool {
        rt::check!(Self::InVM(this, address, size), V8_Fatal, c"InVM(address, size)");
        let result: bool = ((**((*this).page_allocator_ as *const *const PageAllocator_vtable)).SetPermissions)(
            (*this).page_allocator_,
            address as *mut rt::c_void,
            size,
            access,
        );
        result
    }

    pub unsafe fn RecommitPages(
        this: *mut Self,
        address: usize,
        size: usize,
        access: PageAllocator_Permission,
    ) -> bool {
        rt::check!(Self::InVM(this, address, size), V8_Fatal, c"InVM(address, size)");
        let result: bool = ((**((*this).page_allocator_ as *const *const PageAllocator_vtable)).RecommitPages)(
            (*this).page_allocator_,
            address as *mut rt::c_void,
            size,
            access,
        );
        result
    }

    pub unsafe fn Resize(this: *mut Self, address: usize, new_size: usize, access: PageAllocator_Permission) -> bool {
        if !((**((*this).page_allocator_ as *const *const PageAllocator_vtable)).ResizeAllocationAt)(
            (*this).page_allocator_,
            address as *mut rt::c_void,
            (*this).region_.size(),
            new_size,
            access,
        ) {
            return false;
        }
        AddressRegion::set_size(&raw mut (*this).region_, new_size);
        true
    }

    pub unsafe fn DiscardSystemPages(this: *mut Self, address: usize, size: usize) -> bool {
        rt::check!(Self::InVM(this, address, size), V8_Fatal, c"InVM(address, size)");
        let result: bool = ((**((*this).page_allocator_ as *const *const PageAllocator_vtable)).DiscardSystemPages)(
            (*this).page_allocator_,
            address as *mut rt::c_void,
            size,
        );
        result
    }

    pub unsafe fn Release(this: *mut Self, free_start: usize) -> usize {
        let old_size: usize = (*this).region_.size();
        let free_size: usize = old_size.wrapping_sub(free_start.wrapping_sub((*this).region_.begin()));
        rt::check!(Self::InVM(this, free_start, free_size), V8_Fatal, c"InVM(free_start, free_size)");
        AddressRegion::set_size(&raw mut (*this).region_, old_size.wrapping_sub(free_size));
        ReleasePages(
            (*this).page_allocator_,
            (*this).region_.begin() as *mut rt::c_void,
            old_size,
            (*this).region_.size(),
        );
        free_size
    }

    pub unsafe fn Free(this: *mut Self) {
        // Notice: Order is important here. The VirtualMemory object might live
        // inside the allocated region.
        let page_allocator = (*this).page_allocator_;
        let region = (*this).region_;
        Self::Reset(this);
        // FreePages expects size to be aligned to allocation granularity however
        // ReleasePages may leave size at only commit granularity. Align it here.
        FreePages(
            page_allocator,
            region.begin() as *mut rt::c_void,
            RoundUp_usize(
                region.size(),
                ((**(page_allocator as *const *const PageAllocator_vtable)).AllocatePageSize)(page_allocator) as isize,
            ),
        );
    }
}

impl VirtualMemoryCage {
    pub unsafe fn ctor(this: *mut Self) {
        (*this).vptr = &raw const VirtualMemoryCage_VTABLE.0.0.slots as *const rt::Table;
        (*this).base_ = kNullAddress;
        (*this).size_ = 0;
        (*this).page_allocator_ = unique_ptr_BoundedPageAllocator::new_ac4e();
        VirtualMemory::ctor(&raw mut (*this).reservation_);
    }

    pub unsafe fn dtor(this: *mut Self) {
        (*this).vptr = &raw const VirtualMemoryCage_VTABLE.0.0.slots as *const rt::Table;
        Self::Free(this);
        VirtualMemory::dtor(&raw mut (*this).reservation_);
        unique_ptr_BoundedPageAllocator::dtor(&raw mut (*this).page_allocator_);
    }

    pub unsafe fn ctor_VirtualMemoryCage_ref(this: *mut Self, other: *mut Self) {
        (*this).vptr = &raw const VirtualMemoryCage_VTABLE.0.0.slots as *const rt::Table;
        (*this).base_ = kNullAddress;
        (*this).size_ = 0;
        (*this).page_allocator_ = unique_ptr_BoundedPageAllocator::new_ac4e();
        VirtualMemory::ctor(&raw mut (*this).reservation_);
        Self::op_assign(this, other);
    }

    pub unsafe fn op_assign(this: *mut Self, other: *mut Self) -> *mut Self {
        (*this).base_ = (*other).base_;
        (*this).size_ = (*other).size_;
        unique_ptr_BoundedPageAllocator::op_assign(&raw mut (*this).page_allocator_, &raw mut (*other).page_allocator_);
        VirtualMemory::op_assign(&raw mut (*this).reservation_, &raw mut (*other).reservation_);
        (*other).base_ = kNullAddress;
        (*other).size_ = 0;
        this
    }

    pub unsafe fn InitReservation(
        this: *mut Self,
        params: *const VirtualMemoryCage_ReservationParams,
        existing_reservation: AddressRegion,
    ) -> bool {
        let allocate_page_size: usize = ((**((*params).page_allocator as *const *const PageAllocator_vtable))
            .AllocatePageSize)((*params).page_allocator);
        rt::check!(
            IsAligned_usize_usize((*params).reservation_size, allocate_page_size),
            V8_Fatal,
            c"IsAligned(params.reservation_size, allocate_page_size)"
        );
        rt::check!((*params).base_alignment == VirtualMemoryCage_ReservationParams::kAnyBaseAlignment || IsAligned_usize_usize((*params).base_alignment, allocate_page_size), V8_Fatal, c"params.base_alignment == ReservationParams::kAnyBaseAlignment || IsAligned(params.base_alignment, allocate_page_size)");
        if !existing_reservation.is_empty() {
            let _cmp = CmpEQImpl_usize_usize(existing_reservation.size(), (*params).reservation_size);
            rt::check!(_cmp, V8_Fatal, c"existing_reservation.size() == params.reservation_size");
            rt::check!((*params).base_alignment == VirtualMemoryCage_ReservationParams::kAnyBaseAlignment || IsAligned_usize_usize(existing_reservation.begin(), (*params).base_alignment), V8_Fatal, c"params.base_alignment == ReservationParams::kAnyBaseAlignment || IsAligned(existing_reservation.begin(), params.base_alignment)");
            VirtualMemory::op_assign(
                &raw mut (*this).reservation_,
                &mut rt::scoped(VirtualMemory::new(
                    (*params).page_allocator,
                    existing_reservation.begin(),
                    existing_reservation.size(),
                ))
                .0,
            );
            (*this).base_ = VirtualMemory::address(&raw const (*this).reservation_);
        } else {
            let hint = (*params).requested_start_hint;
            rt::check!(
                IsAligned_usize_usize(hint, (*params).base_alignment),
                V8_Fatal,
                c"IsAligned(hint, params.base_alignment)"
            );
            rt::local!(reservation, VirtualMemory);
            VirtualMemory::ctor_PageAllocator_ptr(
                reservation,
                (*params).page_allocator,
                (*params).reservation_size,
                PageAllocator_AllocationHint::new().WithAddress(hint as *mut rt::c_void),
                (*params).base_alignment,
                (*params).permissions,
            );
            let _reservation = rt::guard(reservation);
            // The virtual memory reservation fails only due to OOM.
            if !VirtualMemory::IsReserved(reservation) {
                return false;
            }
            VirtualMemory::op_assign(&raw mut (*this).reservation_, reservation);
            (*this).base_ = VirtualMemory::address(&raw const (*this).reservation_);
            let _cmp =
                CmpEQImpl_usize_usize(VirtualMemory::size(&raw const (*this).reservation_), (*params).reservation_size);
            rt::check!(_cmp, V8_Fatal, c"reservation_.size() == params.reservation_size");
        }
        let _cmp = CmpNEImpl_usize_usize((*this).base_, kNullAddress);
        rt::check!(_cmp, V8_Fatal, c"base_ != kNullAddress");
        rt::check!(
            IsAligned_usize_usize((*this).base_, (*params).base_alignment),
            V8_Fatal,
            c"IsAligned(base_, params.base_alignment)"
        );
        let allocatable_base = RoundUp_usize((*this).base_, (*params).page_size as isize);
        let allocatable_size = RoundDown_usize(
            (*params).reservation_size.wrapping_sub(allocatable_base.wrapping_sub((*this).base_)),
            (*params).page_size as isize,
        );
        (*this).size_ = allocatable_base.wrapping_add(allocatable_size).wrapping_sub((*this).base_);
        unique_ptr_BoundedPageAllocator::op_assign(
            &raw mut (*this).page_allocator_,
            &mut rt::scoped(make_unique_2788(
                (*params).page_allocator,
                allocatable_base,
                allocatable_size,
                (*params).page_size,
                (*params).page_initialization_mode,
                (*params).page_freeing_mode,
            ))
            .0,
        );
        true
    }

    pub unsafe fn Free(this: *mut Self) {
        if Self::IsReserved(this) {
            (*this).base_ = kNullAddress;
            (*this).size_ = 0;
            unique_ptr_BoundedPageAllocator::reset(
                &raw mut (*this).page_allocator_,
                std::ptr::null_mut::<BoundedPageAllocator>(),
            );
            VirtualMemory::Free(&raw mut (*this).reservation_);
        }
    }
}

pub static Malloced_TYPE_INFO: rt::Const<rt::TypeInfo> = rt::Const::new(rt::TypeInfo::new(c"N2v88internal8MallocedE"));

// Superclass for classes managed with new & delete.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Malloced {
    pub _empty: u8,
}

pub unsafe fn NewArray_i8(size: usize) -> *mut i8 {
    let mut result = rt::operator_new_nothrow(rt::array_size::<i8>(size, 0)) as *mut i8;
    if result.is_null() {
        OnCriticalMemoryPressure();
        result = rt::operator_new_nothrow(rt::array_size::<i8>(size, 0)) as *mut i8;
        if result.is_null() {
            V8::FatalProcessOutOfMemory(std::ptr::null_mut::<Isolate>(), c"NewArray".as_ptr(), V8_kNoOOMDetails.p());
        }
    }
    result
}

pub unsafe fn NewArray_u8(size: usize) -> *mut u8 {
    let mut result = rt::operator_new_nothrow(rt::array_size::<u8>(size, 0)) as *mut u8;
    if result.is_null() {
        OnCriticalMemoryPressure();
        result = rt::operator_new_nothrow(rt::array_size::<u8>(size, 0)) as *mut u8;
        if result.is_null() {
            V8::FatalProcessOutOfMemory(std::ptr::null_mut::<Isolate>(), c"NewArray".as_ptr(), V8_kNoOOMDetails.p());
        }
    }
    result
}

pub unsafe fn NewArray_usize(size: usize) -> *mut usize {
    let mut result = rt::operator_new_nothrow(rt::array_size::<usize>(size, 0)) as *mut usize;
    if result.is_null() {
        OnCriticalMemoryPressure();
        result = rt::operator_new_nothrow(rt::array_size::<usize>(size, 0)) as *mut usize;
        if result.is_null() {
            V8::FatalProcessOutOfMemory(std::ptr::null_mut::<Isolate>(), c"NewArray".as_ptr(), V8_kNoOOMDetails.p());
        }
    }
    result
}

pub unsafe fn NewArray_u16(size: usize) -> *mut u16 {
    let mut result = rt::operator_new_nothrow(rt::array_size::<u16>(size, 0)) as *mut u16;
    if result.is_null() {
        OnCriticalMemoryPressure();
        result = rt::operator_new_nothrow(rt::array_size::<u16>(size, 0)) as *mut u16;
        if result.is_null() {
            V8::FatalProcessOutOfMemory(std::ptr::null_mut::<Isolate>(), c"NewArray".as_ptr(), V8_kNoOOMDetails.p());
        }
    }
    result
}

pub unsafe fn NewArray_MachineType(size: usize) -> *mut MachineType {
    let p_1 = rt::operator_new_nothrow(rt::array_size::<MachineType>(size, 0)) as *mut MachineType;
    if !p_1.is_null() {
        rt::construct_array(p_1, size, |e_2| *e_2 = MachineType::new());
    }
    let mut result: *mut MachineType = p_1;
    if result.is_null() {
        OnCriticalMemoryPressure();
        let p_3 = rt::operator_new_nothrow(rt::array_size::<MachineType>(size, 0)) as *mut MachineType;
        if !p_3.is_null() {
            rt::construct_array(p_3, size, |e_4| *e_4 = MachineType::new());
        }
        result = p_3;
        if result.is_null() {
            V8::FatalProcessOutOfMemory(std::ptr::null_mut::<Isolate>(), c"NewArray".as_ptr(), V8_kNoOOMDetails.p());
        }
    }
    result
}

pub unsafe fn NewArray_MachineType_MachineType(size: usize, default_val: MachineType) -> *mut MachineType {
    let result = NewArray_u8(size_of::<MachineType>().wrapping_mul(size)) as *mut MachineType;
    for i in 0..size {
        *result.add(i) = default_val;
    }
    result
}

pub unsafe fn DeleteArray_i8(array: *mut i8) {
    if !array.is_null() {
        rt::operator_delete(array as *mut rt::c_void);
    }
}

pub unsafe fn DeleteArray_const_i8(array: *const i8) {
    if !(array as *mut i8).is_null() {
        rt::operator_delete(array as *mut rt::c_void);
    }
}

pub unsafe fn DeleteArray_const_u8(array: *const u8) {
    if !(array as *mut u8).is_null() {
        rt::operator_delete(array as *mut rt::c_void);
    }
}

pub unsafe fn DeleteArray_u8(array: *mut u8) {
    if !array.is_null() {
        rt::operator_delete(array as *mut rt::c_void);
    }
}

pub unsafe fn DeleteArray_usize(array: *mut usize) {
    if !array.is_null() {
        rt::operator_delete(array as *mut rt::c_void);
    }
}

pub unsafe fn DeleteArray_u16(array: *mut u16) {
    if !array.is_null() {
        rt::operator_delete(array as *mut rt::c_void);
    }
}

// Allocation policy for allocating in the C free store using malloc
// and free. Used as the default policy for lists.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FreeStoreAllocationPolicy {
    pub _empty: u8,
}

impl FreeStoreAllocationPolicy {
    #[inline(always)]
    pub unsafe fn AllocateArray_usize_Buffer(this: *mut Self, length: usize) -> *mut usize {
        Malloced::op_new(length.wrapping_mul(size_of::<usize>())) as *mut usize
    }

    #[inline(always)]
    pub unsafe fn DeleteArray_usize_Buffer(this: *mut Self, p: *mut usize, length: usize) {
        Malloced::op_delete(p as *mut rt::c_void);
    }
}

// Returns the appropriate page allocator to use for ArrayBuffer backing
// stores. If the sandbox is enabled, these must be allocated inside the
// sandbox and so this will be the SandboxPageAllocator. Otherwise it will be
// the PlatformPageAllocator.
#[inline]
pub unsafe fn GetArrayBufferPageAllocator() -> *mut PageAllocator { GetSandboxPageAllocator() }

#[inline]
pub unsafe fn SetPermissions(
    page_allocator: *mut PageAllocator,
    address: usize,
    size: usize,
    access: PageAllocator_Permission,
) -> bool {
    SetPermissions_void_ptr(page_allocator, address as *mut rt::c_void, size, access)
}

// Defines whether the address space reservation is going to be used for
// allocating executable pages.
pub type JitPermission = i32;
pub mod jit_permission {
    pub const kNoJit: i32 = 0;
    pub const kMapAsJittable: i32 = 1;
}

// Represents and controls an area of reserved memory.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct VirtualMemory {
    // Page allocator that controls the virtual memory.
    pub page_allocator_: *mut PageAllocator,
    pub region_: AddressRegion,
}

impl rt::Destroy for VirtualMemory {
    #[inline(always)]
    unsafe fn destroy(this: *mut VirtualMemory) { VirtualMemory::dtor(this) }
}

impl VirtualMemory {
    // Construct a virtual memory by assigning it some already mapped address
    // and size.
    #[inline]
    pub unsafe fn new(page_allocator: *mut PageAllocator, address: usize, size: usize) -> Self {
        Self { page_allocator_: page_allocator, region_: AddressRegion::new_usize(address, size) }
    }

    // Move constructor.
    #[inline]
    pub unsafe fn ctor_VirtualMemory_ref(this: *mut Self, other: *mut Self) {
        (*this).page_allocator_ = std::ptr::null_mut::<PageAllocator>();
        (*this).region_ = AddressRegion::new();
        Self::op_assign(this, other);
    }

    // Move assignment operator.
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, other: *mut Self) -> *mut Self {
        (*this).page_allocator_ = (*other).page_allocator_;
        (*this).region_ = (*other).region_;
        Self::Reset(other);
        this
    }

    // Returns whether the memory has been reserved.
    #[inline]
    pub unsafe fn IsReserved(this: *const Self) -> bool { (*this).region_.begin() != kNullAddress }

    #[inline]
    pub unsafe fn region(this: *const Self) -> *const AddressRegion { &raw const (*this).region_ }

    // Returns the start address of the reserved memory.
    // If the memory was reserved with an alignment, this address is not
    // necessarily aligned. The user might need to round it up to a multiple of
    // the alignment to get the start of the aligned block.
    #[inline]
    pub unsafe fn address(this: *const Self) -> usize { (*this).region_.begin() }

    #[inline]
    pub unsafe fn end(this: *const Self) -> usize { (*this).region_.end() }

    // Returns the size of the reserved memory. The returned value is only
    // meaningful when IsReserved() returns true.
    // If the memory was reserved with an alignment, this size may be larger
    // than the requested size.
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { (*this).region_.size() }

    #[inline]
    pub unsafe fn InVM(this: *const Self, address: usize, size: usize) -> bool {
        (*this).region_.contains_usize(address, size)
    }
}

// Represents a VirtualMemory reservation along with a BoundedPageAllocator that
// can be used to allocate within the reservation.
//
// Virtual memory cages are used for the pointer compression cage, the code
// ranges (on platforms that require code ranges), and trusted ranges (when the
// sandbox is enabled). They are configurable via ReservationParams.
//
// +-----------+------------ ~~~ --+- ~~~ -+
// |    ...    |   ...             |  ...  |
// +-----------+------------ ~~~ --+- ~~~ -+
// ^           ^
// cage base   allocatable base
//
//             <------------------->
//               allocatable size
// <------------------------------->
//              cage size
// <--------------------------------------->
//            reservation size
//
// - The reservation is made using ReservationParams::page_allocator.
// - cage base is the start of the virtual memory reservation and the base
//   address of the cage.
// - allocatable base is the cage base rounded up to the nearest
//   ReservationParams::page_size, and is the start of the allocatable area for
//   the BoundedPageAllocator.
// - cage size is the size of the area from cage base to the end of the
//   allocatable area.
//
// - The reservation size is configured by ReservationParams::reservation_size
//   but it might be actually bigger if we end up over-reserving the virtual
//   address space.
//
// Additionally,
// - The alignment of the cage base is configured by
//   ReservationParams::base_alignment.
// - The page size of the BoundedPageAllocator is configured by
//   ReservationParams::page_size.
// - A hint for the value of start can be passed by
//   ReservationParams::requested_start_hint and it must be aligned to
//   ReservationParams::base_alignment.
//
// The configuration is subject to the following alignment requirements.
// Below, AllocatePageSize is short for
// ReservationParams::page_allocator->AllocatePageSize().
//
// - The reservation size must be AllocatePageSize-aligned.
// - If the base alignment is not kAnyBaseAlignment then the base alignment
//   must be AllocatePageSize-aligned.
// - The base alignment may be kAnyBaseAlignment to denote any alignment is
//   acceptable. In this case the base bias size does not need to be aligned.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct VirtualMemoryCage_vtable {
    pub destroy: unsafe fn(*mut VirtualMemoryCage),
    pub delete: unsafe fn(*mut VirtualMemoryCage),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VirtualMemoryCage {
    pub vptr: *const rt::Table,
    pub base_: usize,
    pub size_: usize,
    pub page_allocator_: unique_ptr_BoundedPageAllocator,
    pub reservation_: VirtualMemory,
}

impl rt::Destroy for VirtualMemoryCage {
    #[inline(always)]
    unsafe fn destroy(this: *mut VirtualMemoryCage) { VirtualMemoryCage::dtor(this) }
}

pub static VirtualMemoryCage_VTABLE: rt::Const<(rt::VTable<VirtualMemoryCage_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: VirtualMemoryCage_vtable {
            destroy: VirtualMemoryCage::dtor,
            delete: |p0| unsafe {
                VirtualMemoryCage::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
        },
    },));

impl VirtualMemoryCage {
    #[inline]
    pub unsafe fn base(this: *const Self) -> usize { (*this).base_ }

    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { (*this).size_ }

    #[inline]
    pub unsafe fn region(this: *const Self) -> AddressRegion { AddressRegion::new_usize((*this).base_, (*this).size_) }

    #[inline]
    pub unsafe fn page_allocator(this: *const Self) -> *mut BoundedPageAllocator { (*this).page_allocator_.get() }

    #[inline]
    pub unsafe fn reservation(this: *mut Self) -> *mut VirtualMemory { &raw mut (*this).reservation_ }

    #[inline]
    pub unsafe fn IsReserved(this: *const Self) -> bool { VirtualMemory::IsReserved(&raw const (*this).reservation_) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VirtualMemoryCage_ReservationParams {
    // The allocator to use to reserve the virtual memory.
    pub page_allocator: *mut PageAllocator,
    // See diagram above.
    pub reservation_size: usize,
    pub base_alignment: usize,
    pub page_size: usize,
    pub requested_start_hint: usize,
    pub permissions: PageAllocator_Permission,
    pub page_initialization_mode: PageInitializationMode,
    pub page_freeing_mode: PageFreeingMode,
}

impl VirtualMemoryCage_ReservationParams {
    pub const kAnyBaseAlignment: usize = 1;
}
