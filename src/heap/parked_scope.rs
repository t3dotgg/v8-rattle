// Copyright 2020 the V8 project authors. All rights reserved.
// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/parked-scope-inl.h, src/heap/parked-scope.h

use crate::experimental::fuzztests::modules_fuzztest::{Destroy, New};
use crate::lib::memory::{allocator, default_delete, unique_ptr};
use crate::lib::optional::{OptionalMoveBaseUnparkedScope, optional_2};
use crate::lib::vector::vector;
use crate::src::base::platform::mutex::Mutex;
use crate::src::base::platform::platform::{Thread, ThreadOptions};
use crate::src::base::platform::semaphore::Semaphore;
use crate::src::compiler_dispatcher::optimizing_compile_dispatcher::Call_2;
use crate::src::d8::d8::Call;
use crate::src::execution::local_isolate::LocalIsolate;
use crate::src::heap::base::stack::{SetMarkerAndCallback_2, SetMarkerForBackgroundThreadAndCallback, Stack};
use crate::src::heap::local_heap::{ExecuteWhileParkedClosure, LocalHeap};
use crate::src::sandbox::sandboxable_thread::SandboxableThread;
#[cfg(feature = "unittests")]
use crate::lib::vector::{
    VectorIdentityMapOnClientThread, VectorInfiniteLooperThread, VectorTrustedToSharedTrustedPointerOnClient,
};

/// Scope that explicitly parks a thread, prohibiting access to the heap and the
/// creation of handles. Do not use this directly! Use the family of
/// execute_while_parked methods, instead.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParkedScope {
    pub local_heap: *mut LocalHeap,
}

impl ParkedScope {
    #[inline]
    pub unsafe fn new(local_heap: *mut LocalHeap) -> Self {
        let this = Self { local_heap };
        (*this.local_heap).nested_parked_scopes = (*this.local_heap).nested_parked_scopes.wrapping_add(1);
        LocalHeap::park(this.local_heap);
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*(*this).local_heap).nested_parked_scopes = (*(*this).local_heap).nested_parked_scopes.wrapping_sub(1);
        LocalHeap::unpark((*this).local_heap);
    }
}

impl rt::Destroy for ParkedScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut ParkedScope) { ParkedScope::destroy(this) }
}

/// Scope that explicitly unparks a thread, allowing access to the heap and the
/// creation of handles.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnparkedScope {
    pub local_heap: *mut LocalHeap,
}

impl UnparkedScope {
    #[inline]
    pub unsafe fn new(local_isolate: *mut LocalIsolate) -> Self {
        Self::from_local_heap(LocalIsolate::heap(local_isolate))
    }

    #[inline]
    pub unsafe fn from_local_heap(local_heap: *mut LocalHeap) -> Self {
        let this = Self { local_heap };
        LocalHeap::unpark(this.local_heap);
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { LocalHeap::park((*this).local_heap); }
}

impl rt::Destroy for UnparkedScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut UnparkedScope) { UnparkedScope::destroy(this) }
}

impl New<*mut LocalIsolate, false, (), (), (), false> for UnparkedScope {
    #[inline(always)]
    unsafe fn new(local_isolate: *mut LocalIsolate) -> Self { UnparkedScope::new(local_isolate) }
}

impl New<*mut LocalHeap, false, (), (), (), false> for UnparkedScope {
    #[inline(always)]
    unsafe fn new(local_heap: *mut LocalHeap) -> Self { UnparkedScope::from_local_heap(local_heap) }
}

impl Destroy<(), (), (), 0, 0, 0> for UnparkedScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { UnparkedScope::destroy(this) }
}

/// Scope that explicitly unparks a background thread, allowing access to the
/// heap and the creation of handles. It has no effect on the main thread.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnparkedScopeIfOnBackground {
    pub scope: optional_2<UnparkedScope, OptionalMoveBaseUnparkedScope>,
}

impl UnparkedScopeIfOnBackground {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        optional_2::<UnparkedScope, OptionalMoveBaseUnparkedScope>::destroy(&raw mut (*this).scope);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, local_isolate: *mut LocalIsolate) {
        Self::construct_from_local_heap(this, LocalIsolate::heap(local_isolate));
    }

    #[inline]
    pub unsafe fn construct_from_local_heap(this: *mut Self, mut local_heap: *mut LocalHeap) {
        (*this).scope = optional_2::<UnparkedScope, OptionalMoveBaseUnparkedScope>::new();
        if !LocalHeap::is_main_thread(local_heap) {
            optional_2::<UnparkedScope, OptionalMoveBaseUnparkedScope>::emplace::<LocalHeap>(
                &raw mut (*this).scope,
                &raw mut local_heap,
            );
        }
    }
}

impl rt::Destroy for UnparkedScopeIfOnBackground {
    #[inline(always)]
    unsafe fn destroy(this: *mut UnparkedScopeIfOnBackground) { UnparkedScopeIfOnBackground::destroy(this) }
}

/// Scope that automatically parks the thread while blocking on the given
/// base::Mutex.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParkedMutexGuard {
    pub mutex: *mut Mutex,
}

impl ParkedMutexGuard {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Mutex::unlock((*this).mutex); }
}

impl rt::Destroy for ParkedMutexGuard {
    #[inline(always)]
    unsafe fn destroy(this: *mut ParkedMutexGuard) { ParkedMutexGuard::destroy(this) }
}

impl Destroy<(), (), (), 0, 0, 0> for ParkedMutexGuard {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { ParkedMutexGuard::destroy(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParkedMutexGuardIf {
    pub mutex: *mut Mutex,
}

impl ParkedMutexGuardIf {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        if (*this).mutex.is_null() {
            return;
        }
        Mutex::unlock((*this).mutex);
    }
}

impl rt::Destroy for ParkedMutexGuardIf {
    #[inline(always)]
    unsafe fn destroy(this: *mut ParkedMutexGuardIf) { ParkedMutexGuardIf::destroy(this) }
}

/// A subclass of base::Semaphore that automatically parks the thread while
/// waiting.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParkingSemaphore {
    pub base: Semaphore,
}

impl ParkingSemaphore {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Semaphore::destroy(this as *mut Semaphore); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, count: i32) { Semaphore::construct(this as *mut Semaphore, count); }

    #[inline]
    pub unsafe fn parked_wait(this: *mut Self, scope: *const ParkedScope) { Semaphore::wait(this as *mut Semaphore); }
}

impl rt::Destroy for ParkingSemaphore {
    #[inline(always)]
    unsafe fn destroy(this: *mut ParkingSemaphore) { ParkingSemaphore::destroy(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParkingThread {
    pub base: SandboxableThread,
}

impl ParkingThread {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { SandboxableThread::destroy(this as *mut SandboxableThread); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, options: *const ThreadOptions) {
        SandboxableThread::construct(this as *mut SandboxableThread, options);
        (*this).base.base.vptr = &raw const PARKING_THREAD_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn parked_join(this: *mut Self, scope: *const ParkedScope) { Thread::join(&raw mut (*this).base.base); }

    #[inline]
    pub unsafe fn parked_join_all<T: Copy>(
        scope: *const ParkedScope,
        threads: *const vector<unique_ptr<T, default_delete<T>>, allocator<unique_ptr<T, default_delete<T>>>>,
    ) {
        for thread in rt::each(
            vector::<unique_ptr<T, default_delete<T>>, allocator<unique_ptr<T, default_delete<T>>>>::begin_const(
                threads,
            )
            .__i,
            vector::<unique_ptr<T, default_delete<T>>, allocator<unique_ptr<T, default_delete<T>>>>::end_const(threads)
                .__i,
        ) {
            Thread::join((*thread).arrow() as *mut Thread);
        }
    }

    #[inline(always)]
    pub unsafe fn parked_join_all_local_isolate<T: Copy>(
        local_isolate: *mut LocalIsolate,
        threads: *const vector<unique_ptr<T, default_delete<T>>, allocator<unique_ptr<T, default_delete<T>>>>,
    ) where
        Stack: SetMarkerAndCallback_2<
                ExecuteWhileParkedClosure<
                    ParkedJoinAllClosure<
                        vector<unique_ptr<T, default_delete<T>>, allocator<unique_ptr<T, default_delete<T>>>>,
                    >,
                >,
            > + SetMarkerForBackgroundThreadAndCallback<
                ExecuteWhileParkedClosure<
                    ParkedJoinAllClosure<
                        vector<unique_ptr<T, default_delete<T>>, allocator<unique_ptr<T, default_delete<T>>>>,
                    >,
                >,
            >,
    {
        Self::parked_join_all_local_heap::<T>(LocalIsolate::heap(local_isolate), threads);
    }

    #[inline(always)]
    pub unsafe fn parked_join_all_local_heap<T: Copy>(
        local_heap: *mut LocalHeap,
        threads: *const vector<unique_ptr<T, default_delete<T>>, allocator<unique_ptr<T, default_delete<T>>>>,
    ) where
        Stack: SetMarkerAndCallback_2<
                ExecuteWhileParkedClosure<
                    ParkedJoinAllClosure<
                        vector<unique_ptr<T, default_delete<T>>, allocator<unique_ptr<T, default_delete<T>>>>,
                    >,
                >,
            > + SetMarkerForBackgroundThreadAndCallback<
                ExecuteWhileParkedClosure<
                    ParkedJoinAllClosure<
                        vector<unique_ptr<T, default_delete<T>>, allocator<unique_ptr<T, default_delete<T>>>>,
                    >,
                >,
            >,
    {
        LocalHeap::execute_while_parked::<
            ParkedJoinAllClosure<vector<unique_ptr<T, default_delete<T>>, allocator<unique_ptr<T, default_delete<T>>>>>,
        >(
            local_heap,
            ParkedJoinAllClosure::<
                vector<unique_ptr<T, default_delete<T>>, allocator<unique_ptr<T, default_delete<T>>>>,
            > {
                threads,
            },
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParkingThreadVtable {
    pub destroy: unsafe fn(*mut ParkingThread),
    pub delete: unsafe fn(*mut ParkingThread),
    pub run: unsafe fn(*mut ParkingThread),
    pub notify_started_and_dispatch: unsafe fn(*mut ParkingThread),
    pub dispatch: unsafe fn(*mut ParkingThread),
}

pub static PARKING_THREAD_VTABLE: rt::Const<(rt::VTable<ParkingThreadVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ParkingThreadVtable {
        destroy: ParkingThread::destroy,
        delete: |p0| unsafe {
            ParkingThread::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        run: |p0| rt::pure_virtual(),
        notify_started_and_dispatch: |p0| unsafe { Thread::notify_started_and_dispatch(p0 as *mut Thread) },
        dispatch: |p0| unsafe { SandboxableThread::dispatch(p0 as *mut SandboxableThread) },
    },
},));

impl ParkedMutexGuard {
    // Include the non-inl header before the rest of the headers.

    #[inline(always)]
    pub unsafe fn construct(this: *mut Self, local_isolate: *mut LocalIsolate, mutex: *mut Mutex) {
        Self::construct_with_local_heap(this, LocalIsolate::heap(local_isolate), mutex);
    }

    #[inline(always)]
    pub unsafe fn construct_with_local_heap(this: *mut Self, local_heap: *mut LocalHeap, mutex: *mut Mutex) {
        (*this).mutex = mutex;
        if !Mutex::try_lock((*this).mutex) {
            LocalHeap::execute_while_parked::<ParkedMutexGuardClosure>(
                local_heap,
                ParkedMutexGuardClosure { this_: this },
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParkedMutexGuardClosure {
    pub this_: *mut ParkedMutexGuard,
}

impl ParkedMutexGuardClosure {
    #[inline]
    pub unsafe fn call(this: *const Self) { Mutex::lock((*(*this).this_).mutex); }
}

impl Call_2 for ParkedMutexGuardClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self) { ParkedMutexGuardClosure::call(this) }
}

impl ParkedMutexGuardIf {
    #[inline(always)]
    pub unsafe fn construct(this: *mut Self, local_isolate: *mut LocalIsolate, mutex: *mut Mutex, enable_mutex: bool) {
        Self::construct_with_local_heap(this, LocalIsolate::heap(local_isolate), mutex, enable_mutex);
    }

    #[inline(always)]
    pub unsafe fn construct_with_local_heap(
        this: *mut Self,
        local_heap: *mut LocalHeap,
        mutex: *mut Mutex,
        enable_mutex: bool,
    ) {
        (*this).mutex = std::ptr::null_mut::<Mutex>();
        if !enable_mutex {
            return;
        }
        (*this).mutex = mutex;
        if !Mutex::try_lock((*this).mutex) {
            LocalHeap::execute_while_parked::<ParkedMutexGuardIfClosure>(
                local_heap,
                ParkedMutexGuardIfClosure { this_: this },
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParkedMutexGuardIfClosure {
    pub this_: *mut ParkedMutexGuardIf,
}

impl ParkedMutexGuardIfClosure {
    #[inline]
    pub unsafe fn call(this: *const Self) { Mutex::lock((*(*this).this_).mutex); }
}

impl Call_2 for ParkedMutexGuardIfClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self) { ParkedMutexGuardIfClosure::call(this) }
}

impl ParkingSemaphore {
    #[inline(always)]
    pub unsafe fn parked_wait_local_isolate(this: *mut Self, local_isolate: *mut LocalIsolate) {
        Self::parked_wait_local_heap(this, LocalIsolate::heap(local_isolate));
    }

    #[inline(always)]
    pub unsafe fn parked_wait_local_heap(this: *mut Self, local_heap: *mut LocalHeap) {
        LocalHeap::execute_while_parked::<ParkedWaitClosure>(local_heap, ParkedWaitClosure { this_: this });
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParkedWaitClosure {
    pub this_: *mut ParkingSemaphore,
}

impl ParkedWaitClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, parked: *const ParkedScope) {
        ParkingSemaphore::parked_wait((*this).this_, parked);
    }
}

impl Call for ParkedWaitClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, parked: *const ParkedScope) { ParkedWaitClosure::call(this, parked) }
}

impl ParkingThread {
    #[inline(always)]
    pub unsafe fn parked_join_local_isolate(this: *mut Self, local_isolate: *mut LocalIsolate) {
        Self::parked_join_local_heap(this, LocalIsolate::heap(local_isolate));
    }

    #[inline(always)]
    pub unsafe fn parked_join_local_heap(this: *mut Self, local_heap: *mut LocalHeap) {
        LocalHeap::execute_while_parked::<ParkedJoinClosure>(local_heap, ParkedJoinClosure { this_: this });
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParkedJoinClosure {
    pub this_: *mut ParkingThread,
}

impl ParkedJoinClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, parked: *const ParkedScope) {
        ParkingThread::parked_join((*this).this_, parked);
    }
}

impl Call for ParkedJoinClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, parked: *const ParkedScope) { ParkedJoinClosure::call(this, parked) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParkedJoinAllClosure<ThreadCollection> {
    pub threads: *const ThreadCollection,
}

impl<T: Copy>
    ParkedJoinAllClosure<vector<unique_ptr<T, default_delete<T>>, allocator<unique_ptr<T, default_delete<T>>>>>
{
    #[inline]
    pub unsafe fn call(this: *const Self, parked: *const ParkedScope) {
        ParkingThread::parked_join_all::<T>(parked, (*this).threads);
    }
}

#[cfg(feature = "unittests")]
impl Call for ParkedJoinAllClosure<VectorIdentityMapOnClientThread> {
    #[inline(always)]
    unsafe fn call(this: *const Self, parked: *const ParkedScope) {
        ParkedJoinAllClosure::<VectorIdentityMapOnClientThread>::call(this, parked)
    }
}

#[cfg(feature = "unittests")]
impl Call for ParkedJoinAllClosure<VectorInfiniteLooperThread> {
    #[inline(always)]
    unsafe fn call(this: *const Self, parked: *const ParkedScope) {
        ParkedJoinAllClosure::<VectorInfiniteLooperThread>::call(this, parked)
    }
}

#[cfg(feature = "unittests")]
impl Call for ParkedJoinAllClosure<VectorTrustedToSharedTrustedPointerOnClient> {
    #[inline(always)]
    unsafe fn call(this: *const Self, parked: *const ParkedScope) {
        ParkedJoinAllClosure::<VectorTrustedToSharedTrustedPointerOnClient>::call_trusted_to_shared_trusted_pointer_on_client(this, parked)
    }
}
