// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/local-heap-inl.h

use crate::src::base::thread_id::ThreadId;
use crate::src::heap::base::stack::Stack;
use crate::src::heap::heap::Heap;
use crate::src::heap::local_heap::LocalHeap;
use crate::src::heap::parked_scope::ParkedScope;
use crate::test_::inspector::task_runner::TaskRunner_GetNext_Lambda;

impl LocalHeap {
    #[inline(always)]
    pub unsafe fn internal_ParkAndExecuteCallback_Lambda_Lambda_59_3404f(
        this: *mut Self,
        callback: TaskRunner_GetNext_Lambda,
    ) {
        let mut parked = ParkedScope::new(this);
        let _parked = rt::guard(&raw mut parked);
        // Provide the parked scope as a witness, if the callback expects it.
        TaskRunner_GetNext_Lambda::call(&raw const callback);
    }

    #[inline(always)]
    pub unsafe fn internal_ExecuteWithStackMarker_Lambda_Lambda_77_77594(
        this: *mut Self,
        callback: LocalHeap_ExecuteWhileParked_Lambda_Lambda,
    ) {
        if Self::is_main_thread(this) {
            Stack::base_SetMarkerAndCallback_Lambda_Lambda_72_ed398(Heap::stack(Self::heap(this)), callback);
        } else {
            Stack::base_SetMarkerForBackgroundThreadAndCallback_Lambda_i32_Lambda_91_4e0b6(
                Heap::stack(Self::heap(this)),
                ThreadId::Current().ToInteger(),
                callback,
            );
        }
    }

    #[inline(always)]
    pub unsafe fn internal_ExecuteWhileParked_Lambda_Lambda_87_aaeb7(
        this: *mut Self,
        callback: TaskRunner_GetNext_Lambda,
    ) {
        Self::internal_ExecuteWithStackMarker_Lambda_Lambda_77_77594(
            this,
            LocalHeap_ExecuteWhileParked_Lambda_Lambda { this_: this, callback },
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LocalHeap_ExecuteWhileParked_Lambda_Lambda {
    pub this_: *mut LocalHeap,
    pub callback: TaskRunner_GetNext_Lambda,
}

impl LocalHeap_ExecuteWhileParked_Lambda_Lambda {
    #[inline]
    pub unsafe fn call(this: *mut Self) {
        LocalHeap::internal_ParkAndExecuteCallback_Lambda_Lambda_59_3404f((*this).this_, (*this).callback);
    }
}
