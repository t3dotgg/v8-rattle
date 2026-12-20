// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/cppgc-internal/process-heap.cc, src/heap/cppgc-internal/process-heap.h

use crate::lib::__algorithm::find::__Cr_find_T_T_T_232_a6d55;
use crate::lib::__iterator::wrap_iter::__wrap_iter;
use crate::lib::__vector::vector::vector_HeapBase_ptr;
use crate::src::base::lazy_instance::{LazyInstanceImpl_ae3c, LazyMutex};
use crate::src::base::platform::mutex::{LockGuard, Mutex};
use crate::src::heap::cppgc_internal::heap_base::HeapBase;
use crate::src::heap::cppgc_internal::page_memory::PageBackend;

pub static ProcessGlobalLock_process_mutex_: rt::Global<LazyMutex> = rt::Global::zeroed();

pub static g_heap_registry_mutex: rt::Global<LazyMutex> = rt::Global::zeroed();

pub unsafe fn GetHeapRegistryStorage() -> *mut vector_HeapBase_ptr {
    LazyInstanceImpl_ae3c::base_Pointer_5457b(GetHeapRegistryStorage_heap_registry.p())
}

pub static GetHeapRegistryStorage_heap_registry: rt::Global<LazyInstanceImpl_ae3c> = rt::Global::zeroed();

impl HeapRegistry {
    pub unsafe fn RegisterHeap(heap: *mut HeapBase) {
        let _guard = rt::scoped(LockGuard::<Mutex>::new(LazyMutex::base_Pointer_929a2(g_heap_registry_mutex.p())));
        let storage = GetHeapRegistryStorage();
        vector_HeapBase_ptr::__Cr_push_back_T_780bf(storage, heap);
    }

    pub unsafe fn UnregisterHeap(heap: *mut HeapBase) {
        let _guard = rt::scoped(LockGuard::<Mutex>::new(LazyMutex::base_Pointer_929a2(g_heap_registry_mutex.p())));
        // HeapRegistry requires access to PageBackend which means it must still
        // be present by the time a heap is removed from the registry.
        let storage = GetHeapRegistryStorage();
        let pos = __Cr_find_T_T_T_232_a6d55::<HeapBase>(
            vector_HeapBase_ptr::begin(storage),
            vector_HeapBase_ptr::end(storage),
            &{ heap },
        );
        vector_HeapBase_ptr::__Cr_erase_T_95407(storage, __wrap_iter::<*const *mut HeapBase>::new_T_56(pos));
    }

    pub unsafe fn TryFromManagedPointer(needle: *const rt::c_void) -> *mut HeapBase {
        let _guard = rt::scoped(LockGuard::<Mutex>::new(LazyMutex::base_Pointer_929a2(g_heap_registry_mutex.p())));
        let range_1 = GetHeapRegistryStorage();
        for heap in rt::values(vector_HeapBase_ptr::begin(range_1).__i_, vector_HeapBase_ptr::end(range_1).__i_) {
            let address = PageBackend::Lookup(HeapBase::page_backend(heap), needle as *const u8);
            if !address.is_null() {
                return heap;
            }
        }
        std::ptr::null_mut::<HeapBase>()
    }

    /// Does not take the registry mutex and is thus only useful for testing.
    pub unsafe fn GetRegisteredHeapsForTesting() -> *const vector_HeapBase_ptr { GetHeapRegistryStorage() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProcessGlobalLock {
    pub _empty: u8,
}

impl ProcessGlobalLock {
    #[inline(always)]
    pub unsafe fn Lock() { Mutex::Lock(LazyMutex::base_Pointer_929a2(ProcessGlobalLock_process_mutex_.p())); }

    #[inline(always)]
    pub unsafe fn Unlock() { Mutex::Unlock(LazyMutex::base_Pointer_929a2(ProcessGlobalLock_process_mutex_.p())); }

    #[inline(always)]
    pub unsafe fn AssertHeld() {
        Mutex::AssertHeld(LazyMutex::base_Pointer_929a2(ProcessGlobalLock_process_mutex_.p()));
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapRegistry {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapRegistry_Subscription {
    pub heap_: *mut HeapBase,
}

impl HeapRegistry_Subscription {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, heap: *mut HeapBase) {
        (*this).heap_ = heap;
        HeapRegistry::RegisterHeap((*this).heap_);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { HeapRegistry::UnregisterHeap((*this).heap_); }
}
