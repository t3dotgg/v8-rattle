// Copyright 2020 the V8 project authors. All rights reserved.
// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/parked-scope-inl.h, src/heap/parked-scope.h

use crate::src::base::platform::platform::Thread;
use crate::src::execution::local_isolate::LocalIsolate;
use crate::src::heap::local_heap::LocalHeap;
use crate::src::heap::parked_scope::{ParkedScope, ParkingThread};
use crate::test_::unittests::copies::lib::__vector::vector::{
    vector_1232, vector_1b15, vector_1f53, vector_8754, vector_c4de, vector_e6d1, vector_f8b4, vector_f940,
    vector_unique_ptr_InfiniteLooperThread,
};

impl ParkingThread {
    #[inline(always)]
    pub unsafe fn ParkedJoinAll_293a(local_isolate: *mut LocalIsolate, threads: *const vector_1b15) {
        Self::ParkedJoinAll_8d18(LocalIsolate::heap(local_isolate), threads);
    }

    #[inline(always)]
    pub unsafe fn ParkedJoinAll_79e9(
        local_isolate: *mut LocalIsolate,
        threads: *const vector_unique_ptr_InfiniteLooperThread,
    ) {
        Self::ParkedJoinAll_2bcb(LocalIsolate::heap(local_isolate), threads);
    }

    #[inline(always)]
    pub unsafe fn ParkedJoinAll_7977(local_isolate: *mut LocalIsolate, threads: *const vector_1f53) {
        Self::ParkedJoinAll_4106(LocalIsolate::heap(local_isolate), threads);
    }

    #[inline(always)]
    pub unsafe fn ParkedJoinAll_8d18(local_heap: *mut LocalHeap, threads: *const vector_1b15) {
        LocalHeap::internal_ExecuteWhileParked_Lambda_Lambda_87_f161a(
            local_heap,
            ParkingThread_ParkedJoinAll_8d18_Lambda { threads },
        );
    }

    #[inline(always)]
    pub unsafe fn ParkedJoinAll_2bcb(
        local_heap: *mut LocalHeap,
        threads: *const vector_unique_ptr_InfiniteLooperThread,
    ) {
        LocalHeap::internal_ExecuteWhileParked_Lambda_Lambda_87_9ea5c(
            local_heap,
            ParkingThread_ParkedJoinAll_2bcb_Lambda { threads },
        );
    }

    #[inline(always)]
    pub unsafe fn ParkedJoinAll_4106(local_heap: *mut LocalHeap, threads: *const vector_1f53) {
        LocalHeap::internal_ExecuteWhileParked_Lambda_Lambda_87_5700b(
            local_heap,
            ParkingThread_ParkedJoinAll_4106_Lambda { threads },
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParkingThread_ParkedJoinAll_4106_Lambda {
    pub threads: *const vector_1f53,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParkingThread_ParkedJoinAll_8d18_Lambda {
    pub threads: *const vector_1b15,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParkingThread_ParkedJoinAll_2bcb_Lambda {
    pub threads: *const vector_unique_ptr_InfiniteLooperThread,
}

impl ParkingThread_ParkedJoinAll_8d18_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, parked: *const ParkedScope) {
        ParkingThread::ParkedJoinAll_59dd(parked, (*this).threads);
    }
}

impl ParkingThread_ParkedJoinAll_2bcb_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, parked: *const ParkedScope) {
        ParkingThread::ParkedJoinAll_816a(parked, (*this).threads);
    }
}

impl ParkingThread_ParkedJoinAll_4106_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, parked: *const ParkedScope) {
        ParkingThread::ParkedJoinAll_52b3(parked, (*this).threads);
    }
}

impl ParkingThread {
    #[inline]
    pub unsafe fn ParkedJoinAll_59dd(scope: *const ParkedScope, threads: *const vector_1b15) {
        for thread in rt::each(vector_1b15::begin(threads).__i_, vector_1b15::end_const(threads).__i_) {
            Thread::Join((*thread).op_arrow() as *mut Thread);
        }
    }

    #[inline]
    pub unsafe fn ParkedJoinAll_816a(
        scope: *const ParkedScope,
        threads: *const vector_unique_ptr_InfiniteLooperThread,
    ) {
        for thread in rt::each(
            vector_unique_ptr_InfiniteLooperThread::begin(threads).__i_,
            vector_unique_ptr_InfiniteLooperThread::end_const(threads).__i_,
        ) {
            Thread::Join((*thread).op_arrow() as *mut Thread);
        }
    }

    #[inline]
    pub unsafe fn ParkedJoinAll_752e(scope: *const ParkedScope, threads: *const vector_8754) {
        for thread in rt::each(vector_8754::begin(threads).__i_, vector_8754::end_const(threads).__i_) {
            Thread::Join(&raw mut (*(*thread).op_arrow()).base.base.base);
        }
    }

    #[inline]
    pub unsafe fn ParkedJoinAll_2f18(scope: *const ParkedScope, threads: *const vector_f940) {
        for thread in rt::each(vector_f940::begin(threads).__i_, vector_f940::end_const(threads).__i_) {
            Thread::Join(&raw mut (*(*thread).op_arrow()).base.base.base);
        }
    }

    #[inline]
    pub unsafe fn ParkedJoinAll_0a68(scope: *const ParkedScope, threads: *const vector_e6d1) {
        for thread in rt::each(vector_e6d1::begin(threads).__i_, vector_e6d1::end_const(threads).__i_) {
            Thread::Join(&raw mut (*(*thread).op_arrow()).base.base.base);
        }
    }

    #[inline]
    pub unsafe fn ParkedJoinAll_184c(scope: *const ParkedScope, threads: *const vector_c4de) {
        for thread in rt::each(vector_c4de::begin(threads).__i_, vector_c4de::end_const(threads).__i_) {
            Thread::Join(&raw mut (*(*thread).op_arrow()).base.base.base);
        }
    }

    #[inline]
    pub unsafe fn ParkedJoinAll_240d(scope: *const ParkedScope, threads: *const vector_1232) {
        for thread in rt::each(vector_1232::begin(threads).__i_, vector_1232::end_const(threads).__i_) {
            Thread::Join(&raw mut (*(*thread).op_arrow()).base.base.base);
        }
    }

    #[inline]
    pub unsafe fn ParkedJoinAll_93ca(scope: *const ParkedScope, threads: *const vector_f8b4) {
        for thread in rt::each(vector_f8b4::begin(threads).__i_, vector_f8b4::end_const(threads).__i_) {
            Thread::Join(&raw mut (*(*thread).op_arrow()).base.base.base);
        }
    }

    #[inline]
    pub unsafe fn ParkedJoinAll_52b3(scope: *const ParkedScope, threads: *const vector_1f53) {
        for thread in rt::each(vector_1f53::begin(threads).__i_, vector_1f53::end_const(threads).__i_) {
            Thread::Join(&raw mut (*(*thread).op_arrow()).base.base.base);
        }
    }
}
