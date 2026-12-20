// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/cppgc/heap-consistency.h

use crate::include::cppgc::heap_consistency::HeapConsistency;
use crate::include::cppgc::internal::member_storage::CompressedPointer;
use crate::include::cppgc::internal::pointer_policies::DijkstraWriteBarrierPolicy;
use crate::include::cppgc::internal::write_barrier::{WriteBarrier, WriteBarrierParams, WriteBarrierType};
use crate::include::cppgc::member::{BasicMember, MemberBase};
use crate::opaque::StrongMemberTag;
use crate::test_::unittests::heap::cppgc::concurrent_marking_unittest::WeakTableBacking;

impl HeapConsistency {
    /// Gets the required write barrier type for a specific write. This override is
    /// only used for all the BasicMember types.
    ///
    /// \param slot Slot containing the pointer to the object. The slot itself
    ///  must reside in an object that has been allocated using
    ///  `MakeGarbageCollected()`.
    /// \param value The pointer to the object held via `BasicMember`.
    /// \param params Parameters that may be used for actual write barrier calls.
    ///  Only filled if return value indicates that a write barrier is needed. The
    ///  contents of the `params` are an implementation detail.
    /// \returns whether a write barrier is needed and which barrier to invoke.
    #[inline(always)]
    pub unsafe fn get_write_barrier_type(
        value: *const BasicMember<WeakTableBacking, StrongMemberTag, DijkstraWriteBarrierPolicy>,
        params: *mut WriteBarrierParams,
    ) -> WriteBarrierType {
        WriteBarrier::get_write_barrier_type_compressed_pointer(
            MemberBase::<CompressedPointer>::get_raw_slot(value as *const MemberBase<CompressedPointer>)
                as *const rt::c_void,
            <BasicMember<WeakTableBacking, StrongMemberTag, DijkstraWriteBarrierPolicy>>::get_raw_storage(value),
            params,
        )
    }
}
