// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/cppgc-internal/process-heap.cc, src/heap/cppgc-internal/process-heap.h

use crate::src::base::lazy_instance::LazyMutex;
use crate::src::base::platform::mutex::{Mutex, MutexGuard};
use crate::src::copies::base::lazy_instance::LazyInstanceImpl_ae3c;
use crate::src::copies::lib::__algorithm::find::find_5d42;
use crate::src::copies::lib::__iterator::wrap_iter::__wrap_iter_const_HeapBase_ptr_ptr;
use crate::src::copies::lib::__vector::vector::vector_HeapBase_ptr;
use crate::src::heap::cppgc_internal::heap_base::HeapBase;
use crate::src::heap::cppgc_internal::page_memory::PageBackend;

pub static ProcessGlobalLock_process_mutex_: rt::Global<LazyMutex> = rt::Global::zeroed();

pub static g_heap_registry_mutex: rt::Global<LazyMutex> = rt::Global::zeroed();

pub unsafe fn GetHeapRegistryStorage() -> *mut vector_HeapBase_ptr {
    LazyInstanceImpl_ae3c::Pointer(GetHeapRegistryStorage_heap_registry.p())
}

pub static GetHeapRegistryStorage_heap_registry: rt::Global<LazyInstanceImpl_ae3c> = rt::Global::zeroed();

impl HeapRegistry {
    // static
    pub unsafe fn RegisterHeap(heap: *mut HeapBase) {
        let _guard = rt::scoped(MutexGuard::new(LazyMutex::Pointer(g_heap_registry_mutex.p())));
        let storage: *mut vector_HeapBase_ptr = GetHeapRegistryStorage();
        vector_HeapBase_ptr::push_back(storage, &mut { heap });
    }

    // static
    pub unsafe fn UnregisterHeap(heap: *mut HeapBase) {
        let _guard = rt::scoped(MutexGuard::new(LazyMutex::Pointer(g_heap_registry_mutex.p())));
        let storage: *mut vector_HeapBase_ptr = GetHeapRegistryStorage();
        let pos = find_5d42(vector_HeapBase_ptr::begin(storage), vector_HeapBase_ptr::end(storage), &{ heap });
        vector_HeapBase_ptr::erase(storage, __wrap_iter_const_HeapBase_ptr_ptr::new_HeapBase_ptr_ptr_0(pos));
    }

    // static
    pub unsafe fn TryFromManagedPointer(needle: *const rt::c_void) -> *mut HeapBase {
        let _guard = rt::scoped(MutexGuard::new(LazyMutex::Pointer(g_heap_registry_mutex.p())));
        let range_1: *mut vector_HeapBase_ptr = GetHeapRegistryStorage();
        for heap in rt::values(vector_HeapBase_ptr::begin(range_1).__i_, vector_HeapBase_ptr::end(range_1).__i_) {
            let address = PageBackend::Lookup(HeapBase::page_backend(heap), needle as *const u8);
            if !address.is_null() {
                return heap;
            }
        }
        std::ptr::null_mut::<HeapBase>()
    }

    // static
    pub unsafe fn GetRegisteredHeapsForTesting() -> *const vector_HeapBase_ptr { GetHeapRegistryStorage() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProcessGlobalLock {
    pub _empty: u8,
}

impl ProcessGlobalLock {
    #[inline(always)]
    pub unsafe fn Lock_1() { Mutex::Lock(LazyMutex::Pointer(ProcessGlobalLock_process_mutex_.p())); }

    #[inline(always)]
    pub unsafe fn Lock_0() { Mutex::Lock(LazyMutex::Pointer(ProcessGlobalLock_process_mutex_.p())); }

    #[inline(always)]
    pub unsafe fn Unlock_1() { Mutex::Unlock(LazyMutex::Pointer(ProcessGlobalLock_process_mutex_.p())); }

    #[inline(always)]
    pub unsafe fn Unlock_0() { Mutex::Unlock(LazyMutex::Pointer(ProcessGlobalLock_process_mutex_.p())); }

    #[inline(always)]
    pub unsafe fn AssertHeld() { Mutex::AssertHeld(LazyMutex::Pointer(ProcessGlobalLock_process_mutex_.p())); }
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
