// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/cppgc/heap-consistency.h

use crate::include::cppgc::heap_consistency::HeapConsistency;
use crate::include::cppgc::internal::write_barrier::{WriteBarrier, WriteBarrier_Params, WriteBarrier_Type};
use crate::include::cppgc::member::MemberBase_CompressedPointer;
use crate::test_::unittests::copies::include::cppgc::member::BasicMember_WeakTableBacking_69b1;
use crate::test_::unittests::heap::cppgc::minor_gc_unittest::{
    GCedWithInlinedArray_Large_GenerationalBarrierForSourceObject_Lambda,
    GCedWithInlinedArray_Small_GenerationalBarrierForSourceObject_Lambda,
};
use crate::test_::unittests::heap::cppgc::write_barrier_unittest::{
    WriteBarrierTest_DijkstraWriteBarrierRangeBailoutIfMarked_Test_TestBody_Lambda,
    WriteBarrierTest_DijkstraWriteBarrierRangeTriggersWhenMarkingIsOn_Test_TestBody_Lambda,
};

impl HeapConsistency {
    // *
    // Gets the required write barrier type for a specific write. This override is
    // only used for all the BasicMember types.
    //
    // \param slot Slot containing the pointer to the object. The slot itself
    //  must reside in an object that has been allocated using
    //  `MakeGarbageCollected()`.
    // \param value The pointer to the object held via `BasicMember`.
    // \param params Parameters that may be used for actual write barrier calls.
    //  Only filled if return value indicates that a write barrier is needed. The
    //  contents of the `params` are an implementation detail.
    // \returns whether a write barrier is needed and which barrier to invoke.
    #[inline(always)]
    pub unsafe fn GetWriteBarrierType_WeakTableBacking_d8c5(
        value: *const BasicMember_WeakTableBacking_69b1,
        params: *mut WriteBarrier_Params,
    ) -> WriteBarrier_Type {
        WriteBarrier::GetWriteBarrierType_CompressedPointer(
            MemberBase_CompressedPointer::GetRawSlot(value as *const MemberBase_CompressedPointer) as *const rt::c_void,
            BasicMember_WeakTableBacking_69b1::GetRawStorage(value),
            params,
        )
    }

    // *
    // Gets the required write barrier type for a specific write.
    //
    // \param slot Slot to some part of an object. The object must not necessarily
    // have been allocated using `MakeGarbageCollected()` but can also live
    // off-heap or on stack.
    // \param params Parameters that may be used for actual write barrier calls.
    //  Only filled if return value indicates that a write barrier is needed. The
    //  contents of the `params` are an implementation detail.
    // \param callback Callback returning the corresponding heap handle. The
    //  callback is only invoked if the heap cannot otherwise be figured out. The
    //  callback must not allocate.
    // \returns whether a write barrier is needed and which barrier to invoke.
    #[inline(always)]
    pub unsafe fn subtle_GetWriteBarrierType_Lambda_void_ptr_Params_ref_Lambda_90_85a9e(
        slot: *const rt::c_void,
        params: *mut WriteBarrier_Params,
        callback: GCedWithInlinedArray_Small_GenerationalBarrierForSourceObject_Lambda,
    ) -> WriteBarrier_Type {
        WriteBarrier::internal_GetWriteBarrierType_Lambda_void_ptr_Params_ref_Lambda_411_5a9a6(slot, params, callback)
    }

    #[inline(always)]
    pub unsafe fn subtle_GetWriteBarrierType_Lambda_void_ptr_Params_ref_Lambda_90_fe9cb(
        slot: *const rt::c_void,
        params: *mut WriteBarrier_Params,
        callback: GCedWithInlinedArray_Large_GenerationalBarrierForSourceObject_Lambda,
    ) -> WriteBarrier_Type {
        WriteBarrier::internal_GetWriteBarrierType_Lambda_void_ptr_Params_ref_Lambda_411_53fbf(slot, params, callback)
    }

    #[inline(always)]
    pub unsafe fn subtle_GetWriteBarrierType_Lambda_void_ptr_Params_ref_Lambda_90_1cc48(
        slot: *const rt::c_void,
        params: *mut WriteBarrier_Params,
        callback: WriteBarrierTest_DijkstraWriteBarrierRangeTriggersWhenMarkingIsOn_Test_TestBody_Lambda,
    ) -> WriteBarrier_Type {
        WriteBarrier::internal_GetWriteBarrierType_Lambda_void_ptr_Params_ref_Lambda_411_96ab6(slot, params, callback)
    }

    #[inline(always)]
    pub unsafe fn subtle_GetWriteBarrierType_Lambda_void_ptr_Params_ref_Lambda_90_78f62(
        slot: *const rt::c_void,
        params: *mut WriteBarrier_Params,
        callback: WriteBarrierTest_DijkstraWriteBarrierRangeBailoutIfMarked_Test_TestBody_Lambda,
    ) -> WriteBarrier_Type {
        WriteBarrier::internal_GetWriteBarrierType_Lambda_void_ptr_Params_ref_Lambda_411_e77ba(slot, params, callback)
    }
}
