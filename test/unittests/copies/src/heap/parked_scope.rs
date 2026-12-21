// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/parked-scope.h

use crate::lib::vector::{
    VectorSharedFixedArrayAllocationThread, VectorSharedLargeOldSpaceAllocationThread,
    VectorSharedMapSpaceAllocationThread, VectorSharedOldSpaceAllocationThread,
    VectorSharedTrustedLargeObjectSpaceAllocationThread, VectorSharedTrustedSpaceAllocationThread,
    VectorTrustedToSharedTrustedPointerOnClient,
};
use crate::src::heap::parked_scope::{ParkedScope, ParkingThread};
use rt::{Place as _, Ptr, Text as _};

impl ParkingThread {
    #[inline]
    pub unsafe fn parked_join_all_shared_fixed_array_allocation_thread(
        scope: Ptr<ParkedScope>,
        threads: Ptr<VectorSharedFixedArrayAllocationThread>,
    ) {
        for thread in rt::each(threads.begin().__i, threads.end().__i) {
            thread.join();
        }
    }

    #[inline]
    pub unsafe fn parked_join_all_shared_large_old_space_allocation_thread(
        scope: Ptr<ParkedScope>,
        threads: Ptr<VectorSharedLargeOldSpaceAllocationThread>,
    ) {
        for thread in rt::each(threads.begin().__i, threads.end().__i) {
            thread.join();
        }
    }

    #[inline]
    pub unsafe fn parked_join_all_shared_map_space_allocation_thread(
        scope: Ptr<ParkedScope>,
        threads: Ptr<VectorSharedMapSpaceAllocationThread>,
    ) {
        for thread in rt::each(threads.begin().__i, threads.end().__i) {
            thread.join();
        }
    }

    #[inline]
    pub unsafe fn parked_join_all_shared_old_space_allocation_thread(
        scope: Ptr<ParkedScope>,
        threads: Ptr<VectorSharedOldSpaceAllocationThread>,
    ) {
        for thread in rt::each(threads.begin().__i, threads.end().__i) {
            thread.join();
        }
    }

    #[inline]
    pub unsafe fn parked_join_all_shared_trusted_large_object_space_allocation_thread(
        scope: Ptr<ParkedScope>,
        threads: Ptr<VectorSharedTrustedLargeObjectSpaceAllocationThread>,
    ) {
        for thread in rt::each(threads.begin().__i, threads.end().__i) {
            thread.join();
        }
    }

    #[inline]
    pub unsafe fn parked_join_all_shared_trusted_space_allocation_thread(
        scope: Ptr<ParkedScope>,
        threads: Ptr<VectorSharedTrustedSpaceAllocationThread>,
    ) {
        for thread in rt::each(threads.begin().__i, threads.end().__i) {
            thread.join();
        }
    }

    #[inline]
    pub unsafe fn parked_join_all_trusted_to_shared_trusted_pointer_on_client(
        scope: Ptr<ParkedScope>,
        threads: Ptr<VectorTrustedToSharedTrustedPointerOnClient>,
    ) {
        for thread in rt::each(threads.begin().__i, threads.end().__i) {
            thread.join();
        }
    }
}
