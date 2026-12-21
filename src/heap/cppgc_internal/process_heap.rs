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
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProcessGlobalLock {
    pub _empty: u8,
}

impl ProcessGlobalLock {
    #[inline(always)]
    pub unsafe fn lock() { Mutex::lock(PROCESS_MUTEX.p().pointer::<8>().raw()); }

    #[inline(always)]
    pub unsafe fn unlock() { Mutex::unlock(PROCESS_MUTEX.p().pointer::<8>().raw()); }

    #[inline(always)]
    pub unsafe fn assert_held() { PROCESS_MUTEX.p().pointer::<8>().assert_held(); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapRegistry {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapRegistrySubscription {
    pub heap: Ptr<HeapBase>,
}

impl HeapRegistrySubscription {
    #[inline]
    pub unsafe fn construct(&self, heap: Ptr<HeapBase>) {
        self.m().heap = heap;
        HeapRegistry::register_heap(self.heap);
    }

    #[inline]
    pub unsafe fn destroy(&self) { HeapRegistry::unregister_heap(self.heap); }
}

pub static PROCESS_MUTEX: rt::Global<LazyMutex> = rt::Global::zeroed();

pub static G_HEAP_REGISTRY_MUTEX: rt::Global<LazyMutex> = rt::Global::zeroed();

pub unsafe fn get_heap_registry_storage() -> Ptr<vector<Ptr<HeapBase>, allocator<Ptr<HeapBase>>>> {
    HEAP_REGISTRY.p().pointer::<24>()
}

pub static HEAP_REGISTRY: rt::Global<LazyInstanceImplHeapBase> = rt::Global::zeroed();

impl HeapRegistry {
    pub unsafe fn register_heap(heap: Ptr<HeapBase>) {
        let _guard = rt::scoped(MutexGuard::new(G_HEAP_REGISTRY_MUTEX.p().pointer::<8>()));
        let storage = get_heap_registry_storage();
        // DCHECK_EQ(storage.end(), std::find(storage.begin(), storage.end(), &heap));
        storage.push_back_move(heap);
    }

    pub unsafe fn unregister_heap(heap: Ptr<HeapBase>) {
        let _guard = rt::scoped(MutexGuard::new(G_HEAP_REGISTRY_MUTEX.p().pointer::<8>()));
        // HeapRegistry requires access to PageBackend which means it must still
        // be present by the time a heap is removed from the registry.
        rt::dcheck!(!heap.page_backend_mut().is_null());
        let storage = get_heap_registry_storage();
        let pos = find_wrap_iter::<_, Ptr<Ptr<HeapBase>>, *mut HeapBase>(
            storage.begin_mut(),
            storage.end_mut(),
            Ptr::to(&mut { heap }),
        );
        // DCHECK_NE(storage.end(), pos);
        storage.erase_ptr(__wrap_iter::from_ptr(pos));
    }

    pub unsafe fn try_from_managed_pointer(needle: Ptr<rt::c_void>) -> Ptr<HeapBase> {
        let _guard = rt::scoped(MutexGuard::new(G_HEAP_REGISTRY_MUTEX.p().pointer::<8>()));
        let range = get_heap_registry_storage();
        for heap in rt::values(range.begin_mut().__i, range.end_mut().__i) {
            let address = heap.page_backend_mut().lookup(needle.cast());
            if !address.is_null() {
                return heap;
            }
        }
        Ptr::null()
    }

    /// Does not take the registry mutex and is thus only useful for testing.
    pub unsafe fn get_registered_heaps_for_testing() -> Ptr<vector<Ptr<HeapBase>, allocator<Ptr<HeapBase>>>> {
        get_heap_registry_storage()
    }
}
