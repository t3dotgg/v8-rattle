// Copyright 2020 the V8 project authors. All rights reserved.
// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/parked-scope-inl.h, src/heap/parked-scope.h

use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::{__Cr_default_delete_b7b17, __Cr_unique_ptr_3dab3};
use crate::lib::__optional::optional::{__Cr_optional_695cf, __optional_move_base_UnparkedScope_0};
use crate::lib::__vector::vector::__Cr_vector_a38e9;
use crate::src::base::platform::mutex::Mutex;
use crate::src::base::platform::platform::{Thread, Thread_Options};
use crate::src::base::platform::semaphore::Semaphore;
use crate::src::execution::local_isolate::LocalIsolate;
use crate::src::heap::local_heap::LocalHeap;
use crate::src::sandbox::sandboxable_thread::SandboxableThread;

impl ParkedMutexGuard {
    // Include the non-inl header before the rest of the headers.

    #[inline(always)]
    pub unsafe fn ctor_LocalIsolate_ptr(this: *mut Self, local_isolate: *mut LocalIsolate, mutex: *mut Mutex) {
        Self::ctor(this, LocalIsolate::heap(local_isolate), mutex);
    }

    #[inline(always)]
    pub unsafe fn ctor(this: *mut Self, local_heap: *mut LocalHeap, mutex: *mut Mutex) {
        (*this).mutex_ = mutex;
        if !Mutex::TryLock((*this).mutex_) {
            LocalHeap::internal_ExecuteWhileParked_Lambda_Lambda_87_e9ba3(
                local_heap,
                ParkedMutexGuard_ctor_Lambda { this_: this },
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParkedMutexGuard_ctor_Lambda {
    pub this_: *mut ParkedMutexGuard,
}

impl ParkedMutexGuard_ctor_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) { Mutex::Lock((*(*this).this_).mutex_); }
}

impl ParkedMutexGuardIf {
    #[inline(always)]
    pub unsafe fn ctor_LocalIsolate_ptr(
        this: *mut Self,
        local_isolate: *mut LocalIsolate,
        mutex: *mut Mutex,
        enable_mutex: bool,
    ) {
        Self::ctor(this, LocalIsolate::heap(local_isolate), mutex, enable_mutex);
    }

    #[inline(always)]
    pub unsafe fn ctor(this: *mut Self, local_heap: *mut LocalHeap, mutex: *mut Mutex, enable_mutex: bool) {
        (*this).mutex_ = std::ptr::null_mut::<Mutex>();
        if !enable_mutex {
            return;
        }
        (*this).mutex_ = mutex;
        if !Mutex::TryLock((*this).mutex_) {
            LocalHeap::internal_ExecuteWhileParked_Lambda_Lambda_87_ddb53(
                local_heap,
                ParkedMutexGuardIf_ctor_Lambda { this_: this },
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParkedMutexGuardIf_ctor_Lambda {
    pub this_: *mut ParkedMutexGuardIf,
}

impl ParkedMutexGuardIf_ctor_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) { Mutex::Lock((*(*this).this_).mutex_); }
}

impl ParkingSemaphore {
    #[inline(always)]
    pub unsafe fn ParkedWait_LocalIsolate_ptr(this: *mut Self, local_isolate: *mut LocalIsolate) {
        Self::ParkedWait(this, LocalIsolate::heap(local_isolate));
    }

    #[inline(always)]
    pub unsafe fn ParkedWait(this: *mut Self, local_heap: *mut LocalHeap) {
        LocalHeap::internal_ExecuteWhileParked_Lambda_Lambda_87_0cdff(
            local_heap,
            ParkingSemaphore_ParkedWait_Lambda { this_: this },
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParkingSemaphore_ParkedWait_Lambda {
    pub this_: *mut ParkingSemaphore,
}

impl ParkingSemaphore_ParkedWait_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, parked: *const ParkedScope) {
        ParkingSemaphore::ParkedWait_ParkedScope_ref((*this).this_, parked);
    }
}

impl ParkingThread {
    #[inline(always)]
    pub unsafe fn ParkedJoin_LocalIsolate_ptr(this: *mut Self, local_isolate: *mut LocalIsolate) {
        Self::ParkedJoin(this, LocalIsolate::heap(local_isolate));
    }

    #[inline(always)]
    pub unsafe fn ParkedJoin(this: *mut Self, local_heap: *mut LocalHeap) {
        LocalHeap::internal_ExecuteWhileParked_Lambda_Lambda_87_f9b9d(
            local_heap,
            ParkingThread_ParkedJoin_Lambda { this_: this },
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParkingThread_ParkedJoin_Lambda {
    pub this_: *mut ParkingThread,
}

impl ParkingThread_ParkedJoin_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, parked: *const ParkedScope) {
        ParkingThread::ParkedJoin_ParkedScope_ref((*this).this_, parked);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParkingThread_ParkedJoinAll_Lambda<ThreadCollection> {
    pub threads: *const ThreadCollection,
}

impl<T: Copy>
    ParkingThread_ParkedJoinAll_Lambda<
        __Cr_vector_a38e9<
            __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>,
            allocator<__Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
        >,
    >
{
    #[inline]
    pub unsafe fn internal_call_ParkedScope_ref_const_99d9b(this: *const Self, parked: *const ParkedScope) {
        ParkingThread::ParkedJoinAll::<T>(parked, (*this).threads);
    }
}

/// Scope that explicitly parks a thread, prohibiting access to the heap and the
/// creation of handles. Do not use this directly! Use the family of
/// ExecuteWhileParked methods, instead.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParkedScope {
    pub local_heap_: *mut LocalHeap,
}

impl rt::Destroy for ParkedScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut ParkedScope) { ParkedScope::dtor(this) }
}

impl ParkedScope {
    #[inline]
    pub unsafe fn new(local_heap: *mut LocalHeap) -> Self {
        let this = Self { local_heap_: local_heap };
        (*this.local_heap_).nested_parked_scopes_ = (*this.local_heap_).nested_parked_scopes_.wrapping_add(1);
        LocalHeap::Park(this.local_heap_);
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*(*this).local_heap_).nested_parked_scopes_ = (*(*this).local_heap_).nested_parked_scopes_.wrapping_sub(1);
        LocalHeap::Unpark((*this).local_heap_);
    }
}

/// Scope that explicitly unparks a thread, allowing access to the heap and the
/// creation of handles.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnparkedScope {
    pub local_heap_: *mut LocalHeap,
}

impl rt::Destroy for UnparkedScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut UnparkedScope) { UnparkedScope::dtor(this) }
}

impl UnparkedScope {
    #[inline]
    pub unsafe fn new_LocalIsolate_ptr(local_isolate: *mut LocalIsolate) -> Self {
        Self::new(LocalIsolate::heap(local_isolate))
    }

    #[inline]
    pub unsafe fn new(local_heap: *mut LocalHeap) -> Self {
        let this = Self { local_heap_: local_heap };
        LocalHeap::Unpark(this.local_heap_);
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { LocalHeap::Park((*this).local_heap_); }
}

/// Scope that explicitly unparks a background thread, allowing access to the
/// heap and the creation of handles. It has no effect on the main thread.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnparkedScopeIfOnBackground {
    pub scope_: __Cr_optional_695cf<UnparkedScope, __optional_move_base_UnparkedScope_0>,
}

impl rt::Destroy for UnparkedScopeIfOnBackground {
    #[inline(always)]
    unsafe fn destroy(this: *mut UnparkedScopeIfOnBackground) { UnparkedScopeIfOnBackground::dtor(this) }
}

impl UnparkedScopeIfOnBackground {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __Cr_optional_695cf::<UnparkedScope, __optional_move_base_UnparkedScope_0>::__Cr_dtor_cf899(
            &raw mut (*this).scope_,
        );
    }

    #[inline]
    pub unsafe fn ctor_LocalIsolate_ptr(this: *mut Self, local_isolate: *mut LocalIsolate) {
        Self::ctor(this, LocalIsolate::heap(local_isolate));
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, mut local_heap: *mut LocalHeap) {
        (*this).scope_ = __Cr_optional_695cf::<UnparkedScope, __optional_move_base_UnparkedScope_0>::__Cr_new_5e35f();
        if !LocalHeap::is_main_thread(local_heap) {
            __Cr_optional_695cf::<UnparkedScope, __optional_move_base_UnparkedScope_0>::emplace_LocalHeap_ptr_ref_467(
                &raw mut (*this).scope_,
                &raw mut local_heap,
            );
        }
    }
}

/// Scope that automatically parks the thread while blocking on the given
/// base::Mutex.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParkedMutexGuard {
    pub mutex_: *mut Mutex,
}

impl rt::Destroy for ParkedMutexGuard {
    #[inline(always)]
    unsafe fn destroy(this: *mut ParkedMutexGuard) { ParkedMutexGuard::dtor(this) }
}

impl ParkedMutexGuard {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Mutex::Unlock((*this).mutex_); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParkedMutexGuardIf {
    pub mutex_: *mut Mutex,
}

impl rt::Destroy for ParkedMutexGuardIf {
    #[inline(always)]
    unsafe fn destroy(this: *mut ParkedMutexGuardIf) { ParkedMutexGuardIf::dtor(this) }
}

impl ParkedMutexGuardIf {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if (*this).mutex_.is_null() {
            return;
        }
        Mutex::Unlock((*this).mutex_);
    }
}

/// A subclass of base::Semaphore that automatically parks the thread while
/// waiting.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParkingSemaphore {
    pub base: Semaphore,
}

impl rt::Destroy for ParkingSemaphore {
    #[inline(always)]
    unsafe fn destroy(this: *mut ParkingSemaphore) { ParkingSemaphore::dtor(this) }
}

impl ParkingSemaphore {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Semaphore::dtor(this as *mut Semaphore); }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, count: i32) { Semaphore::ctor(this as *mut Semaphore, count); }

    #[inline]
    pub unsafe fn ParkedWait_ParkedScope_ref(this: *mut Self, scope: *const ParkedScope) {
        Semaphore::Wait(this as *mut Semaphore);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParkingThread {
    pub base: SandboxableThread,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParkingThread_vtable {
    pub destroy: unsafe fn(*mut ParkingThread),
    pub delete: unsafe fn(*mut ParkingThread),
    pub Run: unsafe fn(*mut ParkingThread),
    pub NotifyStartedAndDispatch: unsafe fn(*mut ParkingThread),
    pub Dispatch: unsafe fn(*mut ParkingThread),
}

pub static ParkingThread_VTABLE: rt::Const<(rt::VTable<ParkingThread_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ParkingThread_vtable {
        destroy: ParkingThread::dtor,
        delete: |p0| unsafe {
            ParkingThread::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        Run: |p0| rt::pure_virtual(),
        NotifyStartedAndDispatch: |p0| unsafe { Thread::NotifyStartedAndDispatch(p0 as *mut Thread) },
        Dispatch: |p0| unsafe { SandboxableThread::Dispatch(p0 as *mut SandboxableThread) },
    },
},));

impl ParkingThread {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { SandboxableThread::dtor(this as *mut SandboxableThread); }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, options: *const Thread_Options) {
        SandboxableThread::ctor(this as *mut SandboxableThread, options);
        (*this).base.base.vptr = &raw const ParkingThread_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn ParkedJoin_ParkedScope_ref(this: *mut Self, scope: *const ParkedScope) {
        Thread::Join(&raw mut (*this).base.base);
    }

    #[inline]
    pub unsafe fn ParkedJoinAll<T: Copy>(
        scope: *const ParkedScope,
        threads: *const __Cr_vector_a38e9<
            __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>,
            allocator<__Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
        >,
    ) {
        for thread in rt::each(
            __Cr_vector_a38e9::<
                __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>,
                allocator<__Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
            >::begin_const(threads)
            .__i_,
            __Cr_vector_a38e9::<
                __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>,
                allocator<__Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
            >::end_const(threads)
            .__i_,
        ) {
            Thread::Join((*thread).op_arrow() as *mut Thread);
        }
    }
}
