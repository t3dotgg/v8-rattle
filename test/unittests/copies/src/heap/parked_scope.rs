// Copyright 2020 the V8 project authors. All rights reserved.
// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/parked-scope-inl.h, src/heap/parked-scope.h

use crate::lib::vector::{
    VectorSharedFixedArrayAllocationThread, VectorSharedLargeOldSpaceAllocationThread,
    VectorSharedMapSpaceAllocationThread, VectorSharedOldSpaceAllocationThread,
    VectorSharedTrustedLargeObjectSpaceAllocationThread, VectorSharedTrustedSpaceAllocationThread,
    VectorTrustedToSharedTrustedPointerOnClient,
};
use crate::src::base::platform::platform::Thread;
use crate::src::heap::parked_scope::{ParkedJoinAllClosure, ParkedScope, ParkingThread};

impl ParkingThread {
    #[inline]
    pub unsafe fn parked_join_all_shared_fixed_array_allocation_thread(
        scope: *const ParkedScope,
        threads: *const VectorSharedFixedArrayAllocationThread,
    ) {
        for thread in rt::each(
            VectorSharedFixedArrayAllocationThread::begin_const(threads).__i,
            VectorSharedFixedArrayAllocationThread::end_const(threads).__i,
        ) {
            Thread::join(&raw mut (*(*thread).arrow()).base.base.base);
        }
    }

    #[inline]
    pub unsafe fn parked_join_all_shared_large_old_space_allocation_thread(
        scope: *const ParkedScope,
        threads: *const VectorSharedLargeOldSpaceAllocationThread,
    ) {
        for thread in rt::each(
            VectorSharedLargeOldSpaceAllocationThread::begin_const(threads).__i,
            VectorSharedLargeOldSpaceAllocationThread::end_const(threads).__i,
        ) {
            Thread::join(&raw mut (*(*thread).arrow()).base.base.base);
        }
    }

    #[inline]
    pub unsafe fn parked_join_all_shared_map_space_allocation_thread(
        scope: *const ParkedScope,
        threads: *const VectorSharedMapSpaceAllocationThread,
    ) {
        for thread in rt::each(
            VectorSharedMapSpaceAllocationThread::begin_const(threads).__i,
            VectorSharedMapSpaceAllocationThread::end_const(threads).__i,
        ) {
            Thread::join(&raw mut (*(*thread).arrow()).base.base.base);
        }
    }

    #[inline]
    pub unsafe fn parked_join_all_shared_old_space_allocation_thread(
        scope: *const ParkedScope,
        threads: *const VectorSharedOldSpaceAllocationThread,
    ) {
        for thread in rt::each(
            VectorSharedOldSpaceAllocationThread::begin_const(threads).__i,
            VectorSharedOldSpaceAllocationThread::end_const(threads).__i,
        ) {
            Thread::join(&raw mut (*(*thread).arrow()).base.base.base);
        }
    }

    #[inline]
    pub unsafe fn parked_join_all_shared_trusted_large_object_space_allocation_thread(
        scope: *const ParkedScope,
        threads: *const VectorSharedTrustedLargeObjectSpaceAllocationThread,
    ) {
        for thread in rt::each(
            VectorSharedTrustedLargeObjectSpaceAllocationThread::begin_const(threads).__i,
            VectorSharedTrustedLargeObjectSpaceAllocationThread::end_const(threads).__i,
        ) {
            Thread::join(&raw mut (*(*thread).arrow()).base.base.base);
        }
    }

    #[inline]
    pub unsafe fn parked_join_all_shared_trusted_space_allocation_thread(
        scope: *const ParkedScope,
        threads: *const VectorSharedTrustedSpaceAllocationThread,
    ) {
        for thread in rt::each(
            VectorSharedTrustedSpaceAllocationThread::begin_const(threads).__i,
            VectorSharedTrustedSpaceAllocationThread::end_const(threads).__i,
        ) {
            Thread::join(&raw mut (*(*thread).arrow()).base.base.base);
        }
    }

    #[inline]
    pub unsafe fn parked_join_all_trusted_to_shared_trusted_pointer_on_client(
        scope: *const ParkedScope,
        threads: *const VectorTrustedToSharedTrustedPointerOnClient,
    ) {
        for thread in rt::each(
            VectorTrustedToSharedTrustedPointerOnClient::begin_const(threads).__i,
            VectorTrustedToSharedTrustedPointerOnClient::end_const(threads).__i,
        ) {
            Thread::join(&raw mut (*(*thread).arrow()).base.base.base);
        }
    }
}

impl ParkedJoinAllClosure<VectorTrustedToSharedTrustedPointerOnClient> {
    #[inline]
    pub unsafe fn call_trusted_to_shared_trusted_pointer_on_client(this: *const Self, parked: *const ParkedScope) {
        ParkingThread::parked_join_all_trusted_to_shared_trusted_pointer_on_client(parked, (*this).threads);
    }
}
