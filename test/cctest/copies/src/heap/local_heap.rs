// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/local-heap-inl.h

use crate::src::base::thread_id::ThreadId;
use crate::src::heap::base::stack::Stack;
use crate::src::heap::heap::Heap;
use crate::src::heap::local_heap::{LocalHeap, LocalHeap_ExecuteWhileParked_Lambda};
use crate::src::heap::parked_scope::ParkedScope;
use crate::test_::cctest::cctest::StreamerThread_StartThreadForTaskAndJoin_Lambda;

impl LocalHeap {
    #[inline(always)]
    pub unsafe fn internal_ParkAndExecuteCallback_Lambda_Lambda_59_bc69e(
        this: *mut Self,
        callback: StreamerThread_StartThreadForTaskAndJoin_Lambda,
    ) {
        let mut parked = ParkedScope::new(this);
        let _parked = rt::guard(&raw mut parked);
        // Provide the parked scope as a witness, if the callback expects it.
        StreamerThread_StartThreadForTaskAndJoin_Lambda::call(&raw const callback);
    }

    #[inline(always)]
    pub unsafe fn internal_ExecuteWithStackMarker_Lambda_Lambda_77_d72f0(
        this: *mut Self,
        callback: LocalHeap_ExecuteWhileParked_Lambda<StreamerThread_StartThreadForTaskAndJoin_Lambda>,
    ) {
        if Self::is_main_thread(this) {
            Stack::base_SetMarkerAndCallback_Lambda_Lambda_72_390b9(Heap::stack(Self::heap(this)), callback);
        } else {
            Stack::base_SetMarkerForBackgroundThreadAndCallback_Lambda_i32_Lambda_91_ffe29(
                Heap::stack(Self::heap(this)),
                ThreadId::Current().ToInteger(),
                callback,
            );
        }
    }

    /// Execute the callback while the local heap is parked. All threads must
    /// always park via these methods, not directly with `ParkedScope`.
    /// The callback must be a callable object, expecting either no parameters or a
    /// const ParkedScope&, which serves as a witness for parking. The first
    /// variant checks if we are on the main thread or not. Use the other two
    /// variants if this already known.
    #[inline(always)]
    pub unsafe fn internal_ExecuteWhileParked_Lambda_Lambda_87_9b603(
        this: *mut Self,
        callback: StreamerThread_StartThreadForTaskAndJoin_Lambda,
    ) {
        Self::internal_ExecuteWithStackMarker_Lambda_Lambda_77_d72f0(
            this,
            LocalHeap_ExecuteWhileParked_Lambda::<StreamerThread_StartThreadForTaskAndJoin_Lambda> {
                this_: this,
                callback,
            },
        );
    }
}

impl LocalHeap_ExecuteWhileParked_Lambda<StreamerThread_StartThreadForTaskAndJoin_Lambda> {
    #[inline]
    pub unsafe fn internal_call_63237(this: *mut Self) {
        LocalHeap::internal_ParkAndExecuteCallback_Lambda_Lambda_59_bc69e((*this).this_, (*this).callback);
    }
}
