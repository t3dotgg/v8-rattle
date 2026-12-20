// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/cppgc-internal/process-heap.cc, src/heap/cppgc-internal/process-heap.h

use crate::lib::algorithm::find_ptr___wrap_iter_2;
use crate::lib::iterator::__wrap_iter;
use crate::lib::vector::VectorHeapBase;
use crate::src::base::lazy_instance::{LazyInstanceImplHeapBase, LazyInstanceImplMutex};
use crate::src::base::platform::mutex::{LockGuard, Mutex};
use crate::src::heap::cppgc_internal::heap_base::HeapBase;
use crate::src::heap::cppgc_internal::page_memory::PageBackend;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProcessGlobalLock {
    pub _empty: u8,
}

impl ProcessGlobalLock {
    #[inline(always)]
    pub unsafe fn lock() { Mutex::lock(LazyInstanceImplMutex::pointer::<8>(PROCESS_MUTEX.p())); }

    #[inline(always)]
    pub unsafe fn unlock() { Mutex::unlock(LazyInstanceImplMutex::pointer::<8>(PROCESS_MUTEX.p())); }

    #[inline(always)]
    pub unsafe fn assert_held() { Mutex::assert_held(LazyInstanceImplMutex::pointer::<8>(PROCESS_MUTEX.p())); }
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

pub static PROCESS_MUTEX: rt::Global<LazyInstanceImplMutex> = rt::Global::zeroed();

pub static G_HEAP_REGISTRY_MUTEX: rt::Global<LazyInstanceImplMutex> = rt::Global::zeroed();

pub unsafe fn get_heap_registry_storage() -> *mut VectorHeapBase {
    LazyInstanceImplHeapBase::pointer::<24>(HEAP_REGISTRY.p())
}

pub static HEAP_REGISTRY: rt::Global<LazyInstanceImplHeapBase> = rt::Global::zeroed();

impl HeapRegistry {
    pub unsafe fn register_heap(heap: *mut HeapBase) {
        let _guard =
            rt::scoped(LockGuard::<Mutex>::new(LazyInstanceImplMutex::pointer::<8>(G_HEAP_REGISTRY_MUTEX.p())));
        let storage = get_heap_registry_storage();
        VectorHeapBase::push_back_move_move(storage, heap);
    }

    pub unsafe fn unregister_heap(heap: *mut HeapBase) {
        let _guard =
            rt::scoped(LockGuard::<Mutex>::new(LazyInstanceImplMutex::pointer::<8>(G_HEAP_REGISTRY_MUTEX.p())));
        // HeapRegistry requires access to PageBackend which means it must still
        // be present by the time a heap is removed from the registry.
        let storage = get_heap_registry_storage();
        let pos = find_ptr___wrap_iter_2::<*mut *mut HeapBase, *mut HeapBase, *mut HeapBase>(
            VectorHeapBase::begin(storage),
            VectorHeapBase::end(storage),
            &{ heap },
        );
        VectorHeapBase::erase_ptr___wrap_iter(storage, __wrap_iter::<*const *mut HeapBase>::from_ptr(pos));
    }

    pub unsafe fn try_from_managed_pointer(needle: *const rt::c_void) -> *mut HeapBase {
        let _guard =
            rt::scoped(LockGuard::<Mutex>::new(LazyInstanceImplMutex::pointer::<8>(G_HEAP_REGISTRY_MUTEX.p())));
        let range = get_heap_registry_storage();
        for heap in rt::values(VectorHeapBase::begin(range).__i, VectorHeapBase::end(range).__i) {
            let address = PageBackend::lookup(HeapBase::page_backend(heap), needle as *const u8);
            if !address.is_null() {
                return heap;
            }
        }
        std::ptr::null_mut::<HeapBase>()
    }

    /// Does not take the registry mutex and is thus only useful for testing.
    pub unsafe fn get_registered_heaps_for_testing() -> *const VectorHeapBase { get_heap_registry_storage() }
}
