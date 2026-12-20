// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/container-utils.h

use crate::src::base::vector::Vector_const_OpIndex;
use crate::src::copies::lib::__iterator::access::{begin_Vector_const_OpIndex, end_Vector_const_OpIndex};
use crate::test_::unittests::copies::lib::__algorithm::all_of::{
    __Cr_all_of_const_OpIndex_ptr_Lambda_OpIndex_ptr_OpIndex_ptr_Lambda_39_3181c,
    __Cr_all_of_const_OpIndex_ptr_Lambda_OpIndex_ptr_OpIndex_ptr_Lambda_39_4855d,
};
use crate::test_::unittests::copies::src::compiler::turboshaft::machine_optimization_reducer::{
    MachineOptimizationReducer_9b84_TryMatchHeapObject_Lambda,
    MachineOptimizationReducer_c419_TryMatchHeapObject_Lambda,
};

// Helper for std::all_of.
#[inline]
pub unsafe fn base_all_of_Vector_const_OpIndex_Lambda_Vector_const_OpIndex_ref_Lambda_ref_98_77e35(
    container: Vector_const_OpIndex,
    predicate: *const MachineOptimizationReducer_9b84_TryMatchHeapObject_Lambda,
) -> bool {
    __Cr_all_of_const_OpIndex_ptr_Lambda_OpIndex_ptr_OpIndex_ptr_Lambda_39_4855d(
        begin_Vector_const_OpIndex(container),
        end_Vector_const_OpIndex(container),
        *predicate,
    )
}

#[inline]
pub unsafe fn base_all_of_Vector_const_OpIndex_Lambda_Vector_const_OpIndex_ref_Lambda_ref_98_e1731(
    container: Vector_const_OpIndex,
    predicate: *const MachineOptimizationReducer_c419_TryMatchHeapObject_Lambda,
) -> bool {
    __Cr_all_of_const_OpIndex_ptr_Lambda_OpIndex_ptr_OpIndex_ptr_Lambda_39_3181c(
        begin_Vector_const_OpIndex(container),
        end_Vector_const_OpIndex(container),
        *predicate,
    )
}
