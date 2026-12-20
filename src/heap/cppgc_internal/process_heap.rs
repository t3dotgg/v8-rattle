// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/cppgc-internal/process-heap.cc, src/heap/cppgc-internal/process-heap.h

use crate::lib::algorithm::find_wrap_iter;
use crate::lib::iterator::__wrap_iter;
use crate::lib::memory::allocator;
use crate::lib::vector::vector;
use crate::src::base::lazy_instance::{LazyInstanceImplHeapBase, LazyMutex};
use crate::src::base::platform::mutex::{Mutex, MutexGuard};
use crate::src::heap::cppgc_internal::heap_base::HeapBase;
use crate::src::heap::cppgc_internal::page_memory::PageBackend;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProcessGlobalLock {
    pub _empty: u8,
}

impl ProcessGlobalLock {
    #[inline(always)]
    pub unsafe fn lock() { Mutex::lock(LazyMutex::pointer::<8>(PROCESS_MUTEX.p())); }

    #[inline(always)]
    pub unsafe fn unlock() { Mutex::unlock(LazyMutex::pointer::<8>(PROCESS_MUTEX.p())); }

    #[inline(always)]
    pub unsafe fn assert_held() { Mutex::assert_held(LazyMutex::pointer::<8>(PROCESS_MUTEX.p())); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapRegistry {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapRegistrySubscription {
    pub heap: *mut HeapBase,
}

impl HeapRegistrySubscription {
    #[inline]
    pub unsafe fn construct(this: *mut Self, heap: *mut HeapBase) {
        (*this).heap = heap;
        HeapRegistry::register_heap((*this).heap);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { HeapRegistry::unregister_heap((*this).heap); }
}

pub static PROCESS_MUTEX: rt::Global<LazyMutex> = rt::Global::zeroed();

pub static G_HEAP_REGISTRY_MUTEX: rt::Global<LazyMutex> = rt::Global::zeroed();

pub unsafe fn get_heap_registry_storage() -> *mut vector<*mut HeapBase, allocator<*mut HeapBase>> {
    LazyInstanceImplHeapBase::pointer::<24>(HEAP_REGISTRY.p())
}

pub static HEAP_REGISTRY: rt::Global<LazyInstanceImplHeapBase> = rt::Global::zeroed();

impl HeapRegistry {
    pub unsafe fn register_heap(heap: *mut HeapBase) {
        let _guard = rt::scoped(MutexGuard::new(LazyMutex::pointer::<8>(G_HEAP_REGISTRY_MUTEX.p())));
        let storage = get_heap_registry_storage();
        vector::<*mut HeapBase, allocator<*mut HeapBase>>::push_back_move(storage, heap);
    }

    pub unsafe fn unregister_heap(heap: *mut HeapBase) {
        let _guard = rt::scoped(MutexGuard::new(LazyMutex::pointer::<8>(G_HEAP_REGISTRY_MUTEX.p())));
        // HeapRegistry requires access to PageBackend which means it must still
        // be present by the time a heap is removed from the registry.
        let storage = get_heap_registry_storage();
        let pos = find_wrap_iter::<*mut *mut HeapBase, *mut HeapBase>(
            vector::<*mut HeapBase, allocator<*mut HeapBase>>::begin_mut(storage),
            vector::<*mut HeapBase, allocator<*mut HeapBase>>::end_mut(storage),
            &{ heap },
        );
        vector::<*mut HeapBase, allocator<*mut HeapBase>>::erase_ptr(
            storage,
            __wrap_iter::<*const *mut HeapBase>::from_ptr(pos),
        );
    }

    pub unsafe fn try_from_managed_pointer(needle: *const rt::c_void) -> *mut HeapBase {
        let _guard = rt::scoped(MutexGuard::new(LazyMutex::pointer::<8>(G_HEAP_REGISTRY_MUTEX.p())));
        let range = get_heap_registry_storage();
        for heap in rt::values(
            vector::<*mut HeapBase, allocator<*mut HeapBase>>::begin_mut(range).__i,
            vector::<*mut HeapBase, allocator<*mut HeapBase>>::end_mut(range).__i,
        ) {
            let address = PageBackend::lookup(HeapBase::page_backend_mut(heap), needle as *const u8);
            if !address.is_null() {
                return heap;
            }
        }
        std::ptr::null_mut::<HeapBase>()
    }

    /// Does not take the registry mutex and is thus only useful for testing.
    pub unsafe fn get_registered_heaps_for_testing() -> *const vector<*mut HeapBase, allocator<*mut HeapBase>> {
        get_heap_registry_storage()
    }
}
