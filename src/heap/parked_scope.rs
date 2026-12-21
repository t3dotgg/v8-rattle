// Copyright 2020 the V8 project authors. All rights reserved.
// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/parked-scope-inl.h, src/heap/parked-scope.h

use std::ptr;
use crate::include::v8_maybe::NewWithZone;
use crate::lib::absl::functional::function_ref::{FunctionRef, New};
use crate::lib::memory::{allocator, default_delete, unique_ptr};
use crate::lib::optional::OptionalUnparkedScope;
use crate::lib::vector::vector;
use crate::src::base::platform::mutex::Mutex;
use crate::src::base::platform::platform::{Thread, ThreadOptions};
use crate::src::base::platform::semaphore::Semaphore;
use crate::src::execution::local_isolate::LocalIsolate;
use crate::src::heap::local_heap::{ExecuteWhileParkedClosure, LocalHeap};
use crate::src::sandbox::sandboxable_thread::SandboxableThread;
#[cfg(feature = "unittests")]
use crate::lib::vector::{
    VectorIdentityMapOnClientThread, VectorInfiniteLooperThread, VectorTrustedToSharedTrustedPointerOnClient,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::global_safepoint_unittest::InfiniteLooperThread;
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::shared_heap_unittest::TrustedToSharedTrustedPointerOnClient;
#[cfg(feature = "unittests")]
use crate::test_::unittests::utils::identity_map_unittest::IdentityMapOnClientThread;
use rt::{Place as _, Ptr, Text as _};

/// Scope that explicitly parks a thread, prohibiting access to the heap and the
/// creation of handles. Do not use this directly! Use the family of
/// execute_while_parked methods, instead.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParkedScope {
    pub local_heap: Ptr<LocalHeap>,
}

impl ParkedScope {
    #[inline]
    pub unsafe fn new(local_heap: Ptr<LocalHeap>) -> Self {
        let this = Self { local_heap };
        this.local_heap.m().nested_parked_scopes = this.local_heap.nested_parked_scopes.wrapping_add(1);
        this.local_heap.park();
        this
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        rt::dcheck!(0 < self.local_heap.nested_parked_scopes);
        self.local_heap.m().nested_parked_scopes = self.local_heap.nested_parked_scopes.wrapping_sub(1);
        self.local_heap.unpark();
    }
}

impl rt::Destroy for ParkedScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut ParkedScope) { ParkedScope::destroy(&*this) }
}

/// Scope that explicitly unparks a thread, allowing access to the heap and the
/// creation of handles.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnparkedScope {
    pub local_heap: Ptr<LocalHeap>,
}

impl UnparkedScope {
    #[inline]
    pub unsafe fn new(local_isolate: Ptr<LocalIsolate>) -> Self { Self::from_local_heap(local_isolate.heap_mut()) }

    #[inline]
    pub unsafe fn from_local_heap(local_heap: Ptr<LocalHeap>) -> Self {
        let this = Self { local_heap };
        this.local_heap.unpark();
        this
    }

    #[inline]
    pub unsafe fn destroy(&self) { self.local_heap.park(); }
}

impl rt::Destroy for UnparkedScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut UnparkedScope) { UnparkedScope::destroy(&*this) }
}

rt::forward!(UnparkedScope as NewWithZone<Ptr<LocalIsolate>, false, (), (), (), false>: new(local_isolate: Ptr<LocalIsolate>) -> Self = Self::new);
rt::forward!(UnparkedScope as NewWithZone<Ptr<LocalHeap>, false, (), (), (), false>: new(local_heap: Ptr<LocalHeap>) -> Self = Self::from_local_heap);

/// Scope that explicitly unparks a background thread, allowing access to the
/// heap and the creation of handles. It has no effect on the main thread.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnparkedScopeIfOnBackground {
    pub scope: OptionalUnparkedScope,
}

impl UnparkedScopeIfOnBackground {
    #[inline]
    pub unsafe fn destroy(&self) { self.scope.destroy(); }

    #[inline]
    pub unsafe fn construct(&self, local_isolate: Ptr<LocalIsolate>) {
        self.construct_from_local_heap(local_isolate.heap_mut());
    }

    #[inline]
    pub unsafe fn construct_from_local_heap(&self, mut local_heap: Ptr<LocalHeap>) {
        self.m().scope = OptionalUnparkedScope::new();
        if !local_heap.is_main_thread() {
            self.scope.emplace_with_arg_2::<Ptr<Ptr<LocalHeap>>, Ptr<LocalHeap>>(local_heap.p());
        }
    }
}

impl rt::Destroy for UnparkedScopeIfOnBackground {
    #[inline(always)]
    unsafe fn destroy(this: *mut UnparkedScopeIfOnBackground) { UnparkedScopeIfOnBackground::destroy(&*this) }
}

/// Scope that automatically parks the thread while blocking on the given
/// base::Mutex.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParkedMutexGuard {
    pub mutex: Ptr<Mutex>,
}

impl ParkedMutexGuard {
    #[inline]
    pub unsafe fn destroy(&self) { Mutex::unlock(self.mutex.raw()); }
}

impl rt::Destroy for ParkedMutexGuard {
    #[inline(always)]
    unsafe fn destroy(this: *mut ParkedMutexGuard) { ParkedMutexGuard::destroy(&*this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParkedMutexGuardIf {
    pub mutex: Ptr<Mutex>,
}

impl ParkedMutexGuardIf {
    #[inline]
    pub unsafe fn destroy(&self) {
        if self.mutex.is_null() {
            return;
        }
        Mutex::unlock(self.mutex.raw());
    }
}

impl rt::Destroy for ParkedMutexGuardIf {
    #[inline(always)]
    unsafe fn destroy(this: *mut ParkedMutexGuardIf) { ParkedMutexGuardIf::destroy(&*this) }
}

/// A subclass of base::Semaphore that automatically parks the thread while
/// waiting.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParkingSemaphore {
    pub base: Semaphore,
}

rt::derives!(ParkingSemaphore, base: Semaphore);

impl ParkingSemaphore {
    #[inline]
    pub unsafe fn destroy(&self) { Semaphore::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, count: i32) { Semaphore::construct(self, count); }

    #[inline]
    pub unsafe fn parked_wait(&self, scope: Ptr<ParkedScope>) { self.wait(); }
}

impl rt::Destroy for ParkingSemaphore {
    #[inline(always)]
    unsafe fn destroy(this: *mut ParkingSemaphore) { ParkingSemaphore::destroy(&*this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParkingThread {
    pub base: SandboxableThread,
}

rt::derives!(ParkingThread, base: SandboxableThread);

impl ParkingThread {
    #[inline]
    pub unsafe fn destroy(&self) { SandboxableThread::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, options: Ptr<ThreadOptions>) {
        SandboxableThread::construct(self, options);
        self.m().vptr = Ptr::new(rt::table!(PARKING_THREAD_VTABLE));
    }

    #[inline]
    pub unsafe fn parked_join(&self, scope: Ptr<ParkedScope>) { self.join(); }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn parked_join_all<T: Copy>(
        scope: Ptr<ParkedScope>,
        threads: Ptr<vector<unique_ptr<T, default_delete<T>>, allocator<unique_ptr<T, default_delete<T>>>>>,
    ) {
        for thread in rt::each(threads.begin().__i, threads.end().__i) {
            thread.arrow().cast::<Thread>().join();
        }
    }

    #[inline(always)]
    pub unsafe fn parked_join_all_local_isolate<T: Copy>(
        local_isolate: Ptr<LocalIsolate>,
        threads: Ptr<vector<unique_ptr<T, default_delete<T>>, allocator<unique_ptr<T, default_delete<T>>>>>,
    ) where
        FunctionRef<unsafe fn(usize)>: New<
                ExecuteWhileParkedClosure<
                    ParkedJoinAllClosure<
                        vector<unique_ptr<T, default_delete<T>>, allocator<unique_ptr<T, default_delete<T>>>>,
                    >,
                >,
                ExecuteWhileParkedClosure<
                    ParkedJoinAllClosure<
                        vector<unique_ptr<T, default_delete<T>>, allocator<unique_ptr<T, default_delete<T>>>>,
                    >,
                >,
            >,
    {
        Self::parked_join_all_local_heap(local_isolate.heap_mut(), threads);
    }

    #[inline(always)]
    pub unsafe fn parked_join_all_local_heap<T: Copy>(
        local_heap: Ptr<LocalHeap>,
        threads: Ptr<vector<unique_ptr<T, default_delete<T>>, allocator<unique_ptr<T, default_delete<T>>>>>,
    ) where
        FunctionRef<unsafe fn(usize)>: New<
                ExecuteWhileParkedClosure<
                    ParkedJoinAllClosure<
                        vector<unique_ptr<T, default_delete<T>>, allocator<unique_ptr<T, default_delete<T>>>>,
                    >,
                >,
                ExecuteWhileParkedClosure<
                    ParkedJoinAllClosure<
                        vector<unique_ptr<T, default_delete<T>>, allocator<unique_ptr<T, default_delete<T>>>>,
                    >,
                >,
            >,
    {
        local_heap.execute_while_parked(ParkedJoinAllClosure::<
            vector<unique_ptr<T, default_delete<T>>, allocator<unique_ptr<T, default_delete<T>>>>,
        > {
            threads,
        });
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
    type_info: ptr::null(),
    slots: ParkingThreadVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        run: |p0| rt::pure_virtual(),
        notify_started_and_dispatch: |p0| unsafe { Ptr::new(p0 as *mut Thread).notify_started_and_dispatch() },
        dispatch: |p0| unsafe { Ptr::new(p0 as *mut SandboxableThread).dispatch() },
    },
},));

#[cfg(feature = "unittests")]
rt::forward!(ParkingThread as ParkedJoinAll<IdentityMapOnClientThread, VectorIdentityMapOnClientThread>: parked_join_all(scope: Ptr<ParkedScope>, threads: Ptr<VectorIdentityMapOnClientThread>) = Self::parked_join_all::<IdentityMapOnClientThread>);
#[cfg(feature = "unittests")]
rt::forward!(ParkingThread as ParkedJoinAll<InfiniteLooperThread, VectorInfiniteLooperThread>: parked_join_all(scope: Ptr<ParkedScope>, threads: Ptr<VectorInfiniteLooperThread>) = Self::parked_join_all::<InfiniteLooperThread>);
#[cfg(feature = "unittests")]
rt::forward!(ParkingThread as ParkedJoinAll<TrustedToSharedTrustedPointerOnClient, VectorTrustedToSharedTrustedPointerOnClient>: parked_join_all(scope: Ptr<ParkedScope>, threads: Ptr<VectorTrustedToSharedTrustedPointerOnClient>) = Self::parked_join_all_trusted_to_shared_trusted_pointer_on_client);

impl ParkedMutexGuard {
    // Include the non-inl header before the rest of the headers.

    #[inline(always)]
    pub unsafe fn construct(&self, local_isolate: Ptr<LocalIsolate>, mutex: Ptr<Mutex>) {
        self.construct_with_local_heap(local_isolate.heap_mut(), mutex);
    }

    #[inline(always)]
    pub unsafe fn construct_with_local_heap(&self, local_heap: Ptr<LocalHeap>, mutex: Ptr<Mutex>) {
        self.m().mutex = mutex;
        // DCHECK(AllowGarbageCollection::is_allowed());
        if !Mutex::try_lock(self.mutex.raw()) {
            local_heap.execute_while_parked(ParkedMutexGuardClosure { this_: self.p() });
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParkedMutexGuardClosure {
    pub this_: Ptr<ParkedMutexGuard>,
}

impl ParkedMutexGuardClosure {
    #[inline]
    pub unsafe fn call(&self) { Mutex::lock(self.this_.mutex.raw()); }
}

impl ParkedMutexGuardIf {
    #[inline(always)]
    pub unsafe fn construct(&self, local_isolate: Ptr<LocalIsolate>, mutex: Ptr<Mutex>, enable_mutex: bool) {
        self.construct_with_local_heap(local_isolate.heap_mut(), mutex, enable_mutex);
    }

    #[inline(always)]
    pub unsafe fn construct_with_local_heap(&self, local_heap: Ptr<LocalHeap>, mutex: Ptr<Mutex>, enable_mutex: bool) {
        self.m().mutex = Ptr::null();
        // DCHECK(AllowGarbageCollection::is_allowed());
        if !enable_mutex {
            return;
        }
        self.m().mutex = mutex;
        if !Mutex::try_lock(self.mutex.raw()) {
            local_heap.execute_while_parked(ParkedMutexGuardIfClosure { this_: self.p() });
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParkedMutexGuardIfClosure {
    pub this_: Ptr<ParkedMutexGuardIf>,
}

impl ParkedMutexGuardIfClosure {
    #[inline]
    pub unsafe fn call(&self) { Mutex::lock(self.this_.mutex.raw()); }
}

impl ParkingSemaphore {
    #[inline(always)]
    pub unsafe fn parked_wait_local_isolate(&self, local_isolate: Ptr<LocalIsolate>) {
        self.parked_wait_local_heap(local_isolate.heap_mut());
    }

    #[inline(always)]
    pub unsafe fn parked_wait_local_heap(&self, local_heap: Ptr<LocalHeap>) {
        local_heap.execute_while_parked(ParkedWaitClosure { this_: self.p() });
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParkedWaitClosure {
    pub this_: Ptr<ParkingSemaphore>,
}

impl ParkedWaitClosure {
    #[inline]
    pub unsafe fn call(&self, parked: Ptr<ParkedScope>) { self.this_.parked_wait(parked); }
}

impl ParkingThread {
    #[inline(always)]
    pub unsafe fn parked_join_local_isolate(&self, local_isolate: Ptr<LocalIsolate>) {
        self.parked_join_local_heap(local_isolate.heap_mut());
    }

    #[inline(always)]
    pub unsafe fn parked_join_local_heap(&self, local_heap: Ptr<LocalHeap>) {
        local_heap.execute_while_parked(ParkedJoinClosure { this_: self.p() });
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParkedJoinClosure {
    pub this_: Ptr<ParkingThread>,
}

impl ParkedJoinClosure {
    #[inline]
    pub unsafe fn call(&self, parked: Ptr<ParkedScope>) { self.this_.parked_join(parked); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParkedJoinAllClosure<ThreadCollection> {
    pub threads: Ptr<ThreadCollection>,
}

impl<T: Copy>
    ParkedJoinAllClosure<vector<unique_ptr<T, default_delete<T>>, allocator<unique_ptr<T, default_delete<T>>>>>
{
    #[inline]
    pub unsafe fn call(&self, parked: Ptr<ParkedScope>)
    where
        ParkingThread:
            ParkedJoinAll<T, vector<unique_ptr<T, default_delete<T>>, allocator<unique_ptr<T, default_delete<T>>>>>,
    {
        <ParkingThread as ParkedJoinAll<
            T,
            vector<unique_ptr<T, default_delete<T>>, allocator<unique_ptr<T, default_delete<T>>>>,
        >>::parked_join_all(parked, self.threads);
    }
}

pub trait ParkedJoinAll<T, ThreadCollection>: Sized {
    unsafe fn parked_join_all(scope: Ptr<ParkedScope>, threads: Ptr<ThreadCollection>);
}
