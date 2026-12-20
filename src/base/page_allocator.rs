// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/page-allocator.cc, src/base/page-allocator.h

use crate::include::v8_platform::{
    PageAllocator_AllocationHint, PageAllocator_Permission, PageAllocator_SharedMemory,
    PageAllocator_SharedMemoryMapping, SharedMemoryHandle,
};
use crate::lib::__memory::unique_ptr::{
    __Cr_unique_ptr_SharedMemoryMapping_ef776, __Cr_unique_ptr_SharedMemory_2ba76, make_unique_T_712,
};
use crate::lib::__optional::nullopt_t::nullopt;
use crate::lib::__optional::optional::__Cr_optional_15d95;
use crate::src::base::logging::V8_Fatal;
use crate::src::base::platform::platform::{OS, OS_MemoryPermission, os_memory_permission};

const _: () = assert!(
    crate::include::v8_platform::PageAllocator::kNoAccess as i32 == os_memory_permission::kNoAccess,
    "mismatching enum: PageAllocator::kNoAccess"
);

const _: () = assert!(
    crate::include::v8_platform::PageAllocator::kReadWrite as i32 == os_memory_permission::kReadWrite,
    "mismatching enum: PageAllocator::kReadWrite"
);

const _: () = assert!(
    crate::include::v8_platform::PageAllocator::kReadWriteExecute as i32 == os_memory_permission::kReadWriteExecute,
    "mismatching enum: PageAllocator::kReadWriteExecute"
);

const _: () = assert!(
    crate::include::v8_platform::PageAllocator::kReadExecute as i32 == os_memory_permission::kReadExecute,
    "mismatching enum: PageAllocator::kReadExecute"
);

const _: () = assert!(
    crate::include::v8_platform::PageAllocator::kNoAccessWillJitLater as i32
        == os_memory_permission::kNoAccessWillJitLater,
    "mismatching enum: PageAllocator::kNoAccessWillJitLater"
);

impl PageAllocator {
    pub unsafe fn ctor(this: *mut Self) {
        *(this as *mut crate::include::v8_platform::PageAllocator) = crate::include::v8_platform::PageAllocator::new();
        (*this).base.vptr = &raw const PageAllocator_VTABLE.0.0.slots as *const rt::Table;
        (*this).allocate_page_size_ = OS::AllocatePageSize();
        (*this).commit_page_size_ = OS::CommitPageSize();
    }

    pub unsafe fn SetRandomMmapSeed(this: *mut Self, seed: isize) { OS::SetRandomMmapSeed(seed); }

    pub unsafe fn GetRandomMmapAddr(this: *mut Self) -> *mut rt::c_void { OS::GetRandomMmapAddr() }

    pub unsafe fn AllocatePages(
        this: *mut Self,
        hint: *mut rt::c_void,
        size: usize,
        alignment: usize,
        mut access: PageAllocator_Permission,
    ) -> *mut rt::c_void {
        // kNoAccessWillJitLater is only used on Apple Silicon. Map it to regular
        // kNoAccess on other platforms, so code doesn't have to handle both enum
        // values.
        if access == crate::include::v8_platform::PageAllocator::kNoAccessWillJitLater {
            access = crate::include::v8_platform::PageAllocator::kNoAccess;
        }
        OS::Allocate(
            hint,
            size,
            alignment,
            access as OS_MemoryPermission,
            __Cr_optional_15d95::<SharedMemoryHandle>::__Cr_new_nullopt_t_7c9c5(nullopt),
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedMemoryMapping {
    pub base: PageAllocator_SharedMemoryMapping,
    pub page_allocator_: *mut PageAllocator,
    pub ptr_: *mut rt::c_void,
    pub size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedMemoryMapping_vtable {
    pub destroy: unsafe fn(*mut SharedMemoryMapping),
    pub delete: unsafe fn(*mut SharedMemoryMapping),
    pub GetMemory: unsafe fn(*const SharedMemoryMapping) -> *mut rt::c_void,
}

pub static SharedMemoryMapping_VTABLE: rt::Const<(rt::VTable<SharedMemoryMapping_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: SharedMemoryMapping_vtable {
            destroy: SharedMemoryMapping::dtor,
            delete: |p0| unsafe {
                SharedMemoryMapping::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            GetMemory: SharedMemoryMapping::GetMemory,
        },
    },));

impl SharedMemoryMapping {
    #[inline]
    pub unsafe fn new(page_allocator: *mut PageAllocator, ptr: *mut rt::c_void, size: usize) -> Self {
        let mut this = Self {
            base: PageAllocator_SharedMemoryMapping::new(),
            page_allocator_: page_allocator,
            ptr_: ptr,
            size_: size,
        };
        this.base.vptr = &raw const SharedMemoryMapping_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.vptr = &raw const SharedMemoryMapping_VTABLE.0.0.slots as *const rt::Table;
        PageAllocator::FreePages((*this).page_allocator_, (*this).ptr_, (*this).size_);
        PageAllocator_SharedMemoryMapping::dtor(this as *mut PageAllocator_SharedMemoryMapping);
    }

    #[inline]
    pub unsafe fn GetMemory(this: *const Self) -> *mut rt::c_void { (*this).ptr_ }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedMemory {
    pub base: PageAllocator_SharedMemory,
    pub allocator_: *mut PageAllocator,
    pub ptr_: *mut rt::c_void,
    pub size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedMemory_vtable {
    pub destroy: unsafe fn(*mut SharedMemory),
    pub delete: unsafe fn(*mut SharedMemory),
    pub RemapTo: unsafe fn(*const SharedMemory, *mut rt::c_void) -> __Cr_unique_ptr_SharedMemoryMapping_ef776,
    pub GetMemory: unsafe fn(*const SharedMemory) -> *mut rt::c_void,
    pub GetSize: unsafe fn(*const SharedMemory) -> usize,
}

pub static SharedMemory_VTABLE: rt::Const<(rt::VTable<SharedMemory_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SharedMemory_vtable {
        destroy: SharedMemory::dtor,
        delete: |p0| unsafe {
            SharedMemory::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        RemapTo: SharedMemory::RemapTo,
        GetMemory: SharedMemory::GetMemory,
        GetSize: SharedMemory::GetSize,
    },
},));

impl SharedMemory {
    #[inline]
    pub unsafe fn new(allocator: *mut PageAllocator, memory: *mut rt::c_void, size: usize) -> Self {
        let mut this =
            Self { base: PageAllocator_SharedMemory::new(), allocator_: allocator, ptr_: memory, size_: size };
        this.base.vptr = &raw const SharedMemory_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn GetMemory(this: *const Self) -> *mut rt::c_void { (*this).ptr_ }

    #[inline]
    pub unsafe fn GetSize(this: *const Self) -> usize { (*this).size_ }

    #[inline]
    pub unsafe fn RemapTo(
        this: *const Self,
        new_address: *mut rt::c_void,
    ) -> __Cr_unique_ptr_SharedMemoryMapping_ef776 {
        if !PageAllocator::RemapShared((*this).allocator_, (*this).ptr_, new_address, (*this).size_).is_null() {
            __Cr_unique_ptr_SharedMemoryMapping_ef776::__Cr_new_T_192_5224d::<SharedMemoryMapping>(
                &mut rt::scoped(make_unique_T_712::<SharedMemoryMapping>(SharedMemoryMapping::new(
                    (*this).allocator_,
                    new_address,
                    (*this).size_,
                )))
                .0,
            )
        } else {
            __Cr_unique_ptr_SharedMemoryMapping_ef776::new_157()
        }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.vptr = &raw const SharedMemory_VTABLE.0.0.slots as *const rt::Table;
        PageAllocator::FreePages((*this).allocator_, (*this).ptr_, (*this).size_);
        PageAllocator_SharedMemory::dtor(this as *mut PageAllocator_SharedMemory);
    }
}

impl PageAllocator {
    pub unsafe fn CanAllocateSharedPages(this: *mut Self) -> bool { true }

    pub unsafe fn AllocateSharedPages(
        this: *mut Self,
        size: usize,
        original_address: *const rt::c_void,
    ) -> __Cr_unique_ptr_SharedMemory_2ba76 {
        let ptr = OS::AllocateShared(size, os_memory_permission::kReadWrite);
        rt::check!(!ptr.is_null(), V8_Fatal, c"(ptr) != nullptr");
        rt::memcpy(ptr, original_address, size);
        let success = OS::SetPermissions(ptr, size, os_memory_permission::kReadWrite);
        rt::check!(success, V8_Fatal, c"success");
        let mut shared_memory = make_unique_T_712::<SharedMemory>(SharedMemory::new(this, ptr, size));
        let _shared_memory = rt::guard(&raw mut shared_memory);
        __Cr_unique_ptr_SharedMemory_2ba76::__Cr_new_T_192_5224d::<SharedMemory>(&raw mut shared_memory)
    }

    pub unsafe fn RemapShared(
        this: *mut Self,
        old_address: *mut rt::c_void,
        new_address: *mut rt::c_void,
        size: usize,
    ) -> *mut rt::c_void {
        OS::RemapShared(old_address, new_address, size)
    }

    pub unsafe fn FreePages(this: *mut Self, address: *mut rt::c_void, size: usize) -> bool {
        OS::Free(address, size);
        true
    }

    pub unsafe fn ReleasePages(this: *mut Self, address: *mut rt::c_void, size: usize, new_size: usize) -> bool {
        OS::Release((address as *mut u8).add(new_size) as *mut rt::c_void, size.wrapping_sub(new_size));
        true
    }

    pub unsafe fn SetPermissions(
        this: *mut Self,
        address: *mut rt::c_void,
        size: usize,
        access: PageAllocator_Permission,
    ) -> bool {
        OS::SetPermissions(address, size, access as OS_MemoryPermission)
    }

    pub unsafe fn RecommitPages(
        this: *mut Self,
        address: *mut rt::c_void,
        size: usize,
        access: PageAllocator_Permission,
    ) -> bool {
        OS::RecommitPages(address, size, access as OS_MemoryPermission)
    }

    pub unsafe fn DiscardSystemPages(this: *mut Self, address: *mut rt::c_void, size: usize) -> bool {
        OS::DiscardSystemPages(address, size)
    }

    pub unsafe fn DecommitPages(this: *mut Self, address: *mut rt::c_void, size: usize) -> bool {
        OS::DecommitPages(address, size)
    }

    pub unsafe fn SealPages(this: *mut Self, address: *mut rt::c_void, size: usize) -> bool {
        OS::SealPages(address, size)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PageAllocator {
    pub base: crate::include::v8_platform::PageAllocator,
    pub allocate_page_size_: usize,
    pub commit_page_size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PageAllocator_vtable {
    pub destroy: unsafe fn(*mut PageAllocator),
    pub delete: unsafe fn(*mut PageAllocator),
    pub AllocatePageSize: unsafe fn(*mut PageAllocator) -> usize,
    pub CommitPageSize: unsafe fn(*mut PageAllocator) -> usize,
    pub SetRandomMmapSeed: unsafe fn(*mut PageAllocator, isize),
    pub GetRandomMmapAddr: unsafe fn(*mut PageAllocator) -> *mut rt::c_void,
    pub AllocatePages:
        unsafe fn(*mut PageAllocator, *mut rt::c_void, usize, usize, PageAllocator_Permission) -> *mut rt::c_void,
    pub AllocatePages_2: unsafe fn(
        *mut PageAllocator,
        usize,
        usize,
        PageAllocator_Permission,
        PageAllocator_AllocationHint,
    ) -> *mut rt::c_void,
    pub ResizeAllocationAt:
        unsafe fn(*mut PageAllocator, *mut rt::c_void, usize, usize, PageAllocator_Permission) -> bool,
    pub FreePages: unsafe fn(*mut PageAllocator, *mut rt::c_void, usize) -> bool,
    pub ReleasePages: unsafe fn(*mut PageAllocator, *mut rt::c_void, usize, usize) -> bool,
    pub SetPermissions: unsafe fn(*mut PageAllocator, *mut rt::c_void, usize, PageAllocator_Permission) -> bool,
    pub RecommitPages: unsafe fn(*mut PageAllocator, *mut rt::c_void, usize, PageAllocator_Permission) -> bool,
    pub DiscardSystemPages: unsafe fn(*mut PageAllocator, *mut rt::c_void, usize) -> bool,
    pub DecommitPages: unsafe fn(*mut PageAllocator, *mut rt::c_void, usize) -> bool,
    pub SealPages: unsafe fn(*mut PageAllocator, *mut rt::c_void, usize) -> bool,
    pub ReserveForSharedMemoryMapping: unsafe fn(*mut PageAllocator, *mut rt::c_void, usize) -> bool,
    pub AllocateSharedPages:
        unsafe fn(*mut PageAllocator, usize, *const rt::c_void) -> __Cr_unique_ptr_SharedMemory_2ba76,
    pub CanAllocateSharedPages: unsafe fn(*mut PageAllocator) -> bool,
}

pub static PageAllocator_VTABLE: rt::Const<(rt::VTable<PageAllocator_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: PageAllocator_vtable {
        destroy: PageAllocator::dtor,
        delete: |p0| unsafe {
            PageAllocator::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        AllocatePageSize: PageAllocator::AllocatePageSize,
        CommitPageSize: PageAllocator::CommitPageSize,
        SetRandomMmapSeed: PageAllocator::SetRandomMmapSeed,
        GetRandomMmapAddr: PageAllocator::GetRandomMmapAddr,
        AllocatePages: PageAllocator::AllocatePages,
        AllocatePages_2: |p0, p1, p2, p3, p4| unsafe {
            crate::include::v8_platform::PageAllocator::AllocatePages(
                p0 as *mut crate::include::v8_platform::PageAllocator,
                p1,
                p2,
                p3,
                p4,
            )
        },
        ResizeAllocationAt: |p0, p1, p2, p3, p4| unsafe {
            crate::include::v8_platform::PageAllocator::ResizeAllocationAt(
                p0 as *mut crate::include::v8_platform::PageAllocator,
                p1,
                p2,
                p3,
                p4,
            )
        },
        FreePages: PageAllocator::FreePages,
        ReleasePages: PageAllocator::ReleasePages,
        SetPermissions: PageAllocator::SetPermissions,
        RecommitPages: PageAllocator::RecommitPages,
        DiscardSystemPages: PageAllocator::DiscardSystemPages,
        DecommitPages: PageAllocator::DecommitPages,
        SealPages: PageAllocator::SealPages,
        ReserveForSharedMemoryMapping: |p0, p1, p2| unsafe {
            crate::include::v8_platform::PageAllocator::ReserveForSharedMemoryMapping(
                p0 as *mut crate::include::v8_platform::PageAllocator,
                p1,
                p2,
            )
        },
        AllocateSharedPages: PageAllocator::AllocateSharedPages,
        CanAllocateSharedPages: PageAllocator::CanAllocateSharedPages,
    },
},));

impl PageAllocator {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        crate::include::v8_platform::PageAllocator::dtor(this as *mut crate::include::v8_platform::PageAllocator);
    }

    #[inline]
    pub unsafe fn AllocatePageSize(this: *mut Self) -> usize { (*this).allocate_page_size_ }

    #[inline]
    pub unsafe fn CommitPageSize(this: *mut Self) -> usize { (*this).commit_page_size_ }
}
