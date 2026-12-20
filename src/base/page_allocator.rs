// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/page-allocator.cc, src/base/page-allocator.h

use crate::include::v8_platform;
use crate::include::v8_platform::{
    PageAllocatorAllocationHint, PageAllocatorPermission, PageAllocatorSharedMemory, PageAllocatorSharedMemoryMapping,
};
use crate::lib::memory::{default_delete, make_unique, unique_ptr};
use crate::lib::optional::{NULLOPT, PlatformSharedMemoryHandle};
use crate::src::base::lazy_instance::Construct;
use crate::src::base::logging::{check, check_not_null};
use crate::src::base::platform::platform::{MemoryPermission, OS};
#[cfg(not(feature = "libv8.so"))]
use crate::lib::memory::Delete;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PageAllocator {
    pub base: v8_platform::PageAllocator,
    pub allocate_page_size: usize,
    pub commit_page_size: usize,
}

impl PageAllocator {
    #[cfg(not(feature = "libv8.so"))]
    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) { ((**(this as *const *const PageAllocatorVtable)).delete)(this) }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        v8_platform::PageAllocator::destroy(this as *mut v8_platform::PageAllocator);
    }

    #[inline]
    pub unsafe fn allocate_page_size(this: *mut Self) -> usize { (*this).allocate_page_size }

    #[inline]
    pub unsafe fn commit_page_size(this: *mut Self) -> usize { (*this).commit_page_size }
}

#[cfg(not(feature = "libv8.so"))]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct PageAllocatorVtable {
    pub destroy: unsafe fn(*mut PageAllocator),
    pub delete: unsafe fn(*mut PageAllocator),
    pub allocate_page_size: unsafe fn(*mut PageAllocator) -> usize,
    pub commit_page_size: unsafe fn(*mut PageAllocator) -> usize,
    pub set_random_mmap_seed: unsafe fn(*mut PageAllocator, isize),
    pub get_random_mmap_addr: unsafe fn(*mut PageAllocator) -> *mut rt::c_void,
    pub allocate_pages: unsafe fn(*mut PageAllocator, *mut rt::c_void, usize, usize, u32) -> *mut rt::c_void,
    pub allocate_pages_2:
        unsafe fn(*mut PageAllocator, usize, usize, u32, PageAllocatorAllocationHint) -> *mut rt::c_void,
    pub resize_allocation_at: unsafe fn(*mut PageAllocator, *mut rt::c_void, usize, usize, u32) -> bool,
    pub free_pages: unsafe fn(*mut PageAllocator, *mut rt::c_void, usize) -> bool,
    pub release_pages: unsafe fn(*mut PageAllocator, *mut rt::c_void, usize, usize) -> bool,
    pub set_permissions: unsafe fn(*mut PageAllocator, *mut rt::c_void, usize, u32) -> bool,
    pub recommit_pages: unsafe fn(*mut PageAllocator, *mut rt::c_void, usize, u32) -> bool,
    pub discard_system_pages: unsafe fn(*mut PageAllocator, *mut rt::c_void, usize) -> bool,
    pub decommit_pages: unsafe fn(*mut PageAllocator, *mut rt::c_void, usize) -> bool,
    pub seal_pages: unsafe fn(*mut PageAllocator, *mut rt::c_void, usize) -> bool,
    pub reserve_for_shared_memory_mapping: unsafe fn(*mut PageAllocator, *mut rt::c_void, usize) -> bool,
    pub allocate_shared_pages:
        unsafe fn(
            *mut PageAllocator,
            usize,
            *const rt::c_void,
        ) -> unique_ptr<PageAllocatorSharedMemory, default_delete<PageAllocatorSharedMemory>>,
    pub can_allocate_shared_pages: unsafe fn(*mut PageAllocator) -> bool,
}

#[cfg(not(feature = "libv8.so"))]
pub static PAGE_ALLOCATOR_VTABLE: rt::Const<(rt::VTable<PageAllocatorVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: PageAllocatorVtable {
        destroy: PageAllocator::destroy,
        delete: |p0| unsafe {
            PageAllocator::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        allocate_page_size: PageAllocator::allocate_page_size,
        commit_page_size: PageAllocator::commit_page_size,
        set_random_mmap_seed: PageAllocator::set_random_mmap_seed,
        get_random_mmap_addr: PageAllocator::get_random_mmap_addr,
        allocate_pages: |p0, p1, p2, p3, p4| unsafe {
            PageAllocator::allocate_pages(p0, p1, p2, p3, PageAllocatorPermission::from_raw(p4))
        },
        allocate_pages_2: |p0, p1, p2, p3, p4| unsafe {
            v8_platform::PageAllocator::allocate_pages_usize(
                p0 as *mut v8_platform::PageAllocator,
                p1,
                p2,
                PageAllocatorPermission::from_raw(p3),
                p4,
            )
        },
        resize_allocation_at: |p0, p1, p2, p3, p4| unsafe {
            v8_platform::PageAllocator::resize_allocation_at(
                p0 as *mut v8_platform::PageAllocator,
                p1,
                p2,
                p3,
                PageAllocatorPermission::from_raw(p4),
            )
        },
        free_pages: PageAllocator::free_pages,
        release_pages: PageAllocator::release_pages,
        set_permissions: |p0, p1, p2, p3| unsafe {
            PageAllocator::set_permissions(p0, p1, p2, PageAllocatorPermission::from_raw(p3))
        },
        recommit_pages: |p0, p1, p2, p3| unsafe {
            PageAllocator::recommit_pages(p0, p1, p2, PageAllocatorPermission::from_raw(p3))
        },
        discard_system_pages: PageAllocator::discard_system_pages,
        decommit_pages: PageAllocator::decommit_pages,
        seal_pages: PageAllocator::seal_pages,
        reserve_for_shared_memory_mapping: |p0, p1, p2| unsafe {
            v8_platform::PageAllocator::reserve_for_shared_memory_mapping(p0 as *mut v8_platform::PageAllocator, p1, p2)
        },
        allocate_shared_pages: PageAllocator::allocate_shared_pages,
        can_allocate_shared_pages: PageAllocator::can_allocate_shared_pages,
    },
},));

#[cfg(not(feature = "libv8.so"))]
rt::forward!(PageAllocator as Delete<(), (), ()>: delete(this: *mut Self) = Self::delete);

const _: () = assert!(
    PageAllocatorPermission::NoAccess as i32 == MemoryPermission::NoAccess as i32,
    "mismatching enum: PageAllocator::kNoAccess"
);

const _: () = assert!(
    PageAllocatorPermission::ReadWrite as i32 == MemoryPermission::ReadWrite as i32,
    "mismatching enum: PageAllocator::kReadWrite"
);

const _: () = assert!(
    PageAllocatorPermission::ReadWriteExecute as i32 == MemoryPermission::ReadWriteExecute as i32,
    "mismatching enum: PageAllocator::kReadWriteExecute"
);

const _: () = assert!(
    PageAllocatorPermission::ReadExecute as i32 == MemoryPermission::ReadExecute as i32,
    "mismatching enum: PageAllocator::kReadExecute"
);

const _: () = assert!(
    PageAllocatorPermission::NoAccessWillJitLater as i32 == MemoryPermission::NoAccessWillJitLater as i32,
    "mismatching enum: PageAllocator::kNoAccessWillJitLater"
);

impl PageAllocator {
    pub unsafe fn construct(this: *mut Self) {
        *(this as *mut v8_platform::PageAllocator) = v8_platform::PageAllocator::new();
        (*this).base.vptr = rt::table!(PAGE_ALLOCATOR_VTABLE);
        (*this).allocate_page_size = OS::allocate_page_size();
        (*this).commit_page_size = OS::commit_page_size();
    }
}

rt::forward!(PageAllocator as Construct: construct(this: *mut Self) = Self::construct);

impl PageAllocator {
    pub unsafe fn set_random_mmap_seed(this: *mut Self, seed: isize) { OS::set_random_mmap_seed(seed); }

    pub unsafe fn get_random_mmap_addr(this: *mut Self) -> *mut rt::c_void { OS::get_random_mmap_addr() }

    pub unsafe fn allocate_pages(
        this: *mut Self,
        hint: *mut rt::c_void,
        size: usize,
        alignment: usize,
        mut access: PageAllocatorPermission,
    ) -> *mut rt::c_void {
        // NoAccessWillJitLater is only used on Apple Silicon. Map it to regular
        // NoAccess on other platforms, so code doesn't have to handle both enum
        // values.
        if matches!(access, PageAllocatorPermission::NoAccessWillJitLater) {
            access = PageAllocatorPermission::NoAccess;
        }
        OS::allocate(
            hint,
            size,
            alignment,
            MemoryPermission::from_raw(access as i32),
            PlatformSharedMemoryHandle::from_nullopt_t(NULLOPT),
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedMemoryMapping {
    pub base: PageAllocatorSharedMemoryMapping,
    pub page_allocator: *mut PageAllocator,
    pub ptr: *mut rt::c_void,
    pub size: usize,
}

impl SharedMemoryMapping {
    #[inline]
    pub unsafe fn new(page_allocator: *mut PageAllocator, ptr: *mut rt::c_void, size: usize) -> Self {
        let mut this = Self { base: PageAllocatorSharedMemoryMapping::new(), page_allocator, ptr, size };
        this.base.vptr = rt::table!(SHARED_MEMORY_MAPPING_VTABLE);
        this
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) { ((**(this as *const *const SharedMemoryMappingVtable)).delete)(this) }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = rt::table!(SHARED_MEMORY_MAPPING_VTABLE);
        PageAllocator::free_pages((*this).page_allocator, (*this).ptr, (*this).size);
        PageAllocatorSharedMemoryMapping::destroy(this as *mut PageAllocatorSharedMemoryMapping);
    }

    #[inline]
    pub unsafe fn get_memory(this: *const Self) -> *mut rt::c_void { (*this).ptr }
}

#[cfg(not(feature = "libv8.so"))]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedMemoryMappingVtable {
    pub destroy: unsafe fn(*mut SharedMemoryMapping),
    pub delete: unsafe fn(*mut SharedMemoryMapping),
    pub get_memory: unsafe fn(*const SharedMemoryMapping) -> *mut rt::c_void,
}

#[cfg(not(feature = "libv8.so"))]
pub static SHARED_MEMORY_MAPPING_VTABLE: rt::Const<(rt::VTable<SharedMemoryMappingVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: SharedMemoryMappingVtable {
            destroy: SharedMemoryMapping::destroy,
            delete: |p0| unsafe {
                SharedMemoryMapping::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            get_memory: SharedMemoryMapping::get_memory,
        },
    },));

#[cfg(not(feature = "libv8.so"))]
rt::forward!(SharedMemoryMapping as Delete<(), (), ()>: delete(this: *mut Self) = Self::delete);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedMemory {
    pub base: PageAllocatorSharedMemory,
    pub allocator: *mut PageAllocator,
    pub ptr: *mut rt::c_void,
    pub size: usize,
}

impl SharedMemory {
    #[inline]
    pub unsafe fn new(allocator: *mut PageAllocator, memory: *mut rt::c_void, size: usize) -> Self {
        let mut this = Self { base: PageAllocatorSharedMemory::new(), allocator, ptr: memory, size };
        this.base.vptr = rt::table!(SHARED_MEMORY_VTABLE);
        this
    }

    #[inline]
    pub unsafe fn get_memory(this: *const Self) -> *mut rt::c_void { (*this).ptr }

    #[inline]
    pub unsafe fn get_size(this: *const Self) -> usize { (*this).size }

    #[inline]
    pub unsafe fn remap_to(
        this: *const Self,
        new_address: *mut rt::c_void,
    ) -> unique_ptr<PageAllocatorSharedMemoryMapping, default_delete<PageAllocatorSharedMemoryMapping>> {
        if !PageAllocator::remap_shared((*this).allocator, (*this).ptr, new_address, (*this).size).is_null() {
            unique_ptr::<PageAllocatorSharedMemoryMapping, default_delete<PageAllocatorSharedMemoryMapping>>::from_unique_ptr::<unique_ptr<SharedMemoryMapping, default_delete<SharedMemoryMapping>>, SharedMemoryMapping>(&mut rt::scoped(make_unique::<SharedMemoryMapping, unique_ptr<SharedMemoryMapping, default_delete<SharedMemoryMapping>>>(SharedMemoryMapping::new((*this).allocator, new_address, (*this).size))).0)
        } else {
            unique_ptr::<PageAllocatorSharedMemoryMapping, default_delete<PageAllocatorSharedMemoryMapping>>::new()
        }
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) { ((**(this as *const *const SharedMemoryVtable)).delete)(this) }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = rt::table!(SHARED_MEMORY_VTABLE);
        PageAllocator::free_pages((*this).allocator, (*this).ptr, (*this).size);
        PageAllocatorSharedMemory::destroy(this as *mut PageAllocatorSharedMemory);
    }
}

#[cfg(not(feature = "libv8.so"))]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedMemoryVtable {
    pub destroy: unsafe fn(*mut SharedMemory),
    pub delete: unsafe fn(*mut SharedMemory),
    pub remap_to:
        unsafe fn(
            *const SharedMemory,
            *mut rt::c_void,
        )
            -> unique_ptr<PageAllocatorSharedMemoryMapping, default_delete<PageAllocatorSharedMemoryMapping>>,
    pub get_memory: unsafe fn(*const SharedMemory) -> *mut rt::c_void,
    pub get_size: unsafe fn(*const SharedMemory) -> usize,
}

#[cfg(not(feature = "libv8.so"))]
pub static SHARED_MEMORY_VTABLE: rt::Const<(rt::VTable<SharedMemoryVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SharedMemoryVtable {
        destroy: SharedMemory::destroy,
        delete: |p0| unsafe {
            SharedMemory::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        remap_to: SharedMemory::remap_to,
        get_memory: SharedMemory::get_memory,
        get_size: SharedMemory::get_size,
    },
},));

#[cfg(not(feature = "libv8.so"))]
rt::forward!(SharedMemory as Delete<(), (), ()>: delete(this: *mut Self) = Self::delete);

impl PageAllocator {
    pub unsafe fn can_allocate_shared_pages(this: *mut Self) -> bool { true }

    pub unsafe fn allocate_shared_pages(
        this: *mut Self,
        size: usize,
        original_address: *const rt::c_void,
    ) -> unique_ptr<PageAllocatorSharedMemory, default_delete<PageAllocatorSharedMemory>> {
        let ptr = OS::allocate_shared(size, MemoryPermission::ReadWrite);
        check_not_null!(ptr, c"(ptr) != nullptr");
        rt::memcpy(ptr, original_address, size);
        let success = OS::set_permissions(ptr, size, MemoryPermission::ReadWrite);
        check!(success, c"success");
        rt::scoped!(unique_ptr<SharedMemory, default_delete<SharedMemory>>, shared_memory = make_unique::<SharedMemory, unique_ptr<SharedMemory, default_delete<SharedMemory>>>(SharedMemory::new(this, ptr, size)));
        unique_ptr::<PageAllocatorSharedMemory, default_delete<PageAllocatorSharedMemory>>::from_unique_ptr::<
            unique_ptr<SharedMemory, default_delete<SharedMemory>>,
            SharedMemory,
        >(&raw mut shared_memory)
    }

    pub unsafe fn remap_shared(
        this: *mut Self,
        old_address: *mut rt::c_void,
        new_address: *mut rt::c_void,
        size: usize,
    ) -> *mut rt::c_void {
        OS::remap_shared(old_address, new_address, size)
    }

    pub unsafe fn free_pages(this: *mut Self, address: *mut rt::c_void, size: usize) -> bool {
        OS::free(address, size);
        true
    }

    pub unsafe fn release_pages(this: *mut Self, address: *mut rt::c_void, size: usize, new_size: usize) -> bool {
        OS::release((address as *mut u8).add(new_size) as *mut rt::c_void, size.wrapping_sub(new_size));
        true
    }

    pub unsafe fn set_permissions(
        this: *mut Self,
        address: *mut rt::c_void,
        size: usize,
        access: PageAllocatorPermission,
    ) -> bool {
        OS::set_permissions(address, size, MemoryPermission::from_raw(access as i32))
    }

    pub unsafe fn recommit_pages(
        this: *mut Self,
        address: *mut rt::c_void,
        size: usize,
        access: PageAllocatorPermission,
    ) -> bool {
        OS::recommit_pages(address, size, MemoryPermission::from_raw(access as i32))
    }

    pub unsafe fn discard_system_pages(this: *mut Self, address: *mut rt::c_void, size: usize) -> bool {
        OS::discard_system_pages(address, size)
    }

    pub unsafe fn decommit_pages(this: *mut Self, address: *mut rt::c_void, size: usize) -> bool {
        OS::decommit_pages(address, size)
    }

    pub unsafe fn seal_pages(this: *mut Self, address: *mut rt::c_void, size: usize) -> bool {
        OS::seal_pages(address, size)
    }
}

#[cfg(feature = "libv8.so")]
#[path = "../../embed/src/base/page_allocator.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
