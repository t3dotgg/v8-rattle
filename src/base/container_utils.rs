// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/container-utils.h

use crate::include::v8_internal::ExternalPointerTag;
use crate::lib::__algorithm::sort::{
    sort___wrap_iter_f32_ptr, sort___wrap_iter_f64_ptr, sort___wrap_iter_u32_ptr, sort___wrap_iter_usize_ptr,
    sort_f32_ptr, sort_f64_ptr, sort_u32_ptr, sort_usize_ptr,
};
use crate::lib::__iterator::distance::{
    distance___wrap_iter_f32_ptr, distance___wrap_iter_f64_ptr, distance_const_BasicBlock_ptr_ptr,
};
use crate::lib::__optional::nullopt_t::nullopt;
use crate::lib::__optional::optional::optional_usize;
use crate::lib::__vector::vector::vector_usize;
use crate::src::base::small_vector::{
    SmallVector_const_BasicBlock_ptr_16, SmallVector_f32_16, SmallVector_f64_16, SmallVector_u32_16, SmallVector_u32_8,
    SmallVector_usize_16, SmallVector_usize_8,
};
use crate::src::base::vector::{
    Vector_const_MapRef, Vector_const_OpIndex, Vector_const_bool, Vector_const_f32, Vector_const_f64, Vector_const_u32,
    Vector_const_usize,
};
use crate::src::compiler::graph_assembler::{
    ArrayBufferViewAccessBuilder_TryComputeStaticElementShift_Lambda,
    ArrayBufferViewAccessBuilder_TryComputeStaticElementSize_Lambda,
    ArrayBufferViewAccessBuilder_maybe_rab_gsab_Lambda,
};
use crate::src::compiler::heap_refs::MapRef;
use crate::src::compiler::node::{Node, Node_Uses};
use crate::src::compiler::turboshaft::index::OpIndex;
use crate::src::compiler::turboshaft::machine_optimization_reducer::{
    MachineOptimizationReducer_01f6_TryMatchHeapObject_Lambda,
    MachineOptimizationReducer_3d27_TryMatchHeapObject_Lambda,
    MachineOptimizationReducer_4207_TryMatchHeapObject_Lambda,
    MachineOptimizationReducer_421c_TryMatchHeapObject_Lambda,
    MachineOptimizationReducer_50fd_TryMatchHeapObject_Lambda,
    MachineOptimizationReducer_7662_TryMatchHeapObject_Lambda,
    MachineOptimizationReducer_7bc5_TryMatchHeapObject_Lambda,
    MachineOptimizationReducer_816a_TryMatchHeapObject_Lambda,
    MachineOptimizationReducer_9061_TryMatchHeapObject_Lambda,
    MachineOptimizationReducer_a85d_TryMatchHeapObject_Lambda,
    MachineOptimizationReducer_d5a1_TryMatchHeapObject_Lambda,
    MachineOptimizationReducer_de0b_TryMatchHeapObject_Lambda,
    MachineOptimizationReducer_fce5_TryMatchHeapObject_Lambda,
};
use crate::src::compiler::turboshaft::memory_optimization_reducer::ValueNeedsWriteBarrier_Lambda;
use crate::src::compiler::turboshaft::typer::{
    FloatOperationTyper_32_ProductSet_Lambda_496, FloatOperationTyper_32_ProductSet_Lambda_499,
    FloatOperationTyper_32_Set_Lambda_427, FloatOperationTyper_32_Set_Lambda_430,
    FloatOperationTyper_64_ProductSet_Lambda_496, FloatOperationTyper_64_ProductSet_Lambda_499,
    FloatOperationTyper_64_Set_Lambda_427, FloatOperationTyper_64_Set_Lambda_430,
};
use crate::src::copies::lib::__algorithm::all_of::{
    __Cr_all_of_const_OpIndex_ptr_Lambda_OpIndex_ptr_OpIndex_ptr_Lambda_39_42563,
    __Cr_all_of_const_OpIndex_ptr_Lambda_OpIndex_ptr_OpIndex_ptr_Lambda_39_44c73,
    __Cr_all_of_const_OpIndex_ptr_Lambda_OpIndex_ptr_OpIndex_ptr_Lambda_39_4918a,
    __Cr_all_of_const_OpIndex_ptr_Lambda_OpIndex_ptr_OpIndex_ptr_Lambda_39_5460c,
    __Cr_all_of_const_OpIndex_ptr_Lambda_OpIndex_ptr_OpIndex_ptr_Lambda_39_5a844,
    __Cr_all_of_const_OpIndex_ptr_Lambda_OpIndex_ptr_OpIndex_ptr_Lambda_39_6927d,
    __Cr_all_of_const_OpIndex_ptr_Lambda_OpIndex_ptr_OpIndex_ptr_Lambda_39_932e2,
    __Cr_all_of_const_OpIndex_ptr_Lambda_OpIndex_ptr_OpIndex_ptr_Lambda_39_94703,
    __Cr_all_of_const_OpIndex_ptr_Lambda_OpIndex_ptr_OpIndex_ptr_Lambda_39_9a845,
    __Cr_all_of_const_OpIndex_ptr_Lambda_OpIndex_ptr_OpIndex_ptr_Lambda_39_9e81f,
    __Cr_all_of_const_OpIndex_ptr_Lambda_OpIndex_ptr_OpIndex_ptr_Lambda_39_b9e8f,
    __Cr_all_of_const_OpIndex_ptr_Lambda_OpIndex_ptr_OpIndex_ptr_Lambda_39_cd993,
    __Cr_all_of_const_OpIndex_ptr_Lambda_OpIndex_ptr_OpIndex_ptr_Lambda_39_e6a8a,
    __Cr_all_of_const_OpIndex_ptr_Lambda_OpIndex_ptr_OpIndex_ptr_Lambda_39_f318b,
    __Cr_all_of_const_iterator_Lambda_const_iterator_const_iterator_Lambda_39_3d9f0, all_of_0b1f, all_of_14db,
    all_of_7137, all_of_const_bool_ptr_Lambda,
};
use crate::src::copies::lib::__algorithm::any_of::any_of_const_OpIndex_ptr_Lambda;
use crate::src::copies::lib::__algorithm::find::{
    find_b11f, find_c8a0, find_const_MapRef_ptr_MapRef, find_const_OpIndex_ptr_OpIndex, find_const_iterator_MapRef,
};
use crate::src::copies::lib::__algorithm::remove_if::{
    __Cr_remove_if___wrap_iter_f32_ptr_Lambda___wrap_iter_f32_ptr___wrap_iter_f32_ptr_Lambda__060db,
    __Cr_remove_if___wrap_iter_f32_ptr_Lambda___wrap_iter_f32_ptr___wrap_iter_f32_ptr_Lambda__52627,
    __Cr_remove_if___wrap_iter_f32_ptr_Lambda___wrap_iter_f32_ptr___wrap_iter_f32_ptr_Lambda__6eab2,
    __Cr_remove_if___wrap_iter_f32_ptr_Lambda___wrap_iter_f32_ptr___wrap_iter_f32_ptr_Lambda__9c411,
    __Cr_remove_if___wrap_iter_f64_ptr_Lambda___wrap_iter_f64_ptr___wrap_iter_f64_ptr_Lambda__4ae20,
    __Cr_remove_if___wrap_iter_f64_ptr_Lambda___wrap_iter_f64_ptr___wrap_iter_f64_ptr_Lambda__4f55f,
    __Cr_remove_if___wrap_iter_f64_ptr_Lambda___wrap_iter_f64_ptr___wrap_iter_f64_ptr_Lambda__a2700,
    __Cr_remove_if___wrap_iter_f64_ptr_Lambda___wrap_iter_f64_ptr___wrap_iter_f64_ptr_Lambda__b000f,
};
use crate::src::copies::lib::__iterator::access::{
    begin_25ce, begin_SmallVector_f32_16, begin_SmallVector_f64_16, begin_SmallVector_u32_16, begin_SmallVector_u32_8,
    begin_SmallVector_usize_16, begin_SmallVector_usize_8, begin_Uses, begin_Vector_const_MapRef,
    begin_Vector_const_OpIndex, begin_Vector_const_bool, begin_Vector_const_f32, begin_Vector_const_f64,
    begin_Vector_const_u32, begin_Vector_const_usize, begin_ZoneCompactSet_MapRef, begin_array_ExternalPointerTag_0,
    begin_set_ElementsKind, begin_vector_f32, begin_vector_f64, begin_vector_u32, begin_vector_usize, end_3c02,
    end_SmallVector_f32_16, end_SmallVector_f64_16, end_SmallVector_u32_16, end_SmallVector_u32_8,
    end_SmallVector_usize_16, end_SmallVector_usize_8, end_Uses, end_Vector_const_MapRef, end_Vector_const_OpIndex,
    end_Vector_const_bool, end_Vector_const_f32, end_Vector_const_f64, end_Vector_const_u32, end_Vector_const_usize,
    end_ZoneCompactSet_MapRef, end_ZoneVector_Node_ptr, end_array_ExternalPointerTag_0, end_set_ElementsKind,
    end_vector_f32, end_vector_f64, end_vector_u32, end_vector_usize,
};
use crate::src::copies::lib::__iterator::size::size_Vector_const_OpIndex;
use crate::src::copies::lib::__iterator::wrap_iter::{
    __wrap_iter_const_f32_ptr, __wrap_iter_const_f64_ptr, op_eq___wrap_iter_const_ExternalPointerTag_ptr_ref,
};
use crate::src::copies::lib::__vector::vector::{vector_f32, vector_f64, vector_u32};
use crate::src::copies::lib::array::array_ExternalPointerTag_0;
use crate::src::copies::lib::set::set_ElementsKind;
use crate::src::maglev::maglev_basic_block::BasicBlock;
use crate::src::zone::zone_compact_set::ZoneCompactSet_MapRef;
use crate::src::zone::zone_containers::internal_ZoneVector_Node_ptr_45226;

// Returns true iff the {element} is found in the {container}.
pub unsafe fn contains_dc55(container: array_ExternalPointerTag_0, element: *const ExternalPointerTag) -> bool {
    let e = end_array_ExternalPointerTag_0(container);
    !op_eq___wrap_iter_const_ExternalPointerTag_ptr_ref(
        find_b11f(begin_array_ExternalPointerTag_0(container), e, element),
        e,
    )
}

pub unsafe fn contains_Vector_const_MapRef_MapRef(container: Vector_const_MapRef, element: *const MapRef) -> bool {
    let e = end_Vector_const_MapRef(container);
    find_const_MapRef_ptr_MapRef(begin_Vector_const_MapRef(container), e, element) != e
}

pub unsafe fn contains_Vector_const_OpIndex_OpIndex(container: Vector_const_OpIndex, element: *const OpIndex) -> bool {
    let e = end_Vector_const_OpIndex(container);
    find_const_OpIndex_ptr_OpIndex(begin_Vector_const_OpIndex(container), e, element) != e
}

pub unsafe fn contains_ZoneCompactSet_MapRef_MapRef(
    container: *const ZoneCompactSet_MapRef,
    element: *const MapRef,
) -> bool {
    let e = end_ZoneCompactSet_MapRef(container);
    find_const_iterator_MapRef(begin_ZoneCompactSet_MapRef(container), e, element).op_ne(e)
}

// Returns the first index of {element} in {container}. Returns std::nullopt if
// {container} does not contain {element}.
pub unsafe fn index_of_d774(
    container: *const SmallVector_const_BasicBlock_ptr_16,
    element: *const *const BasicBlock,
) -> optional_usize {
    let b = begin_25ce(container);
    let e = end_3c02(container);
    let it = find_c8a0(b, e, element);
    if it != e {
        return optional_usize::new_isize_0(distance_const_BasicBlock_ptr_ptr(b, it));
    }
    optional_usize::__Cr_new_nullopt_t_5a8fc(nullopt)
}

// Removes all elements from {container} that satisfy {predicate}. Returns the
// number of removed elements.
// TODO(C++20): Replace with std::erase_if.
#[inline]
pub unsafe fn base_erase_if_vector_f64_Lambda_vector_f64_ref_Lambda_ref_82_0dd8c(
    container: *mut vector_f64,
    predicate: *const FloatOperationTyper_64_Set_Lambda_427,
) -> usize {
    let it = __Cr_remove_if___wrap_iter_f64_ptr_Lambda___wrap_iter_f64_ptr___wrap_iter_f64_ptr_Lambda__4f55f(
        begin_vector_f64(container),
        end_vector_f64(container),
        *predicate,
    );
    let count = distance___wrap_iter_f64_ptr(it, end_vector_f64(container));
    vector_f64::erase(
        container,
        __wrap_iter_const_f64_ptr::new_f64_ptr_0(it),
        __wrap_iter_const_f64_ptr::new_f64_ptr_0(end_vector_f64(container)),
    );
    count as usize
}

#[inline]
pub unsafe fn base_erase_if_vector_f64_Lambda_vector_f64_ref_Lambda_ref_82_bfc19(
    container: *mut vector_f64,
    predicate: *const FloatOperationTyper_64_Set_Lambda_430,
) -> usize {
    let it = __Cr_remove_if___wrap_iter_f64_ptr_Lambda___wrap_iter_f64_ptr___wrap_iter_f64_ptr_Lambda__4ae20(
        begin_vector_f64(container),
        end_vector_f64(container),
        *predicate,
    );
    let count = distance___wrap_iter_f64_ptr(it, end_vector_f64(container));
    vector_f64::erase(
        container,
        __wrap_iter_const_f64_ptr::new_f64_ptr_0(it),
        __wrap_iter_const_f64_ptr::new_f64_ptr_0(end_vector_f64(container)),
    );
    count as usize
}

#[inline]
pub unsafe fn base_erase_if_vector_f64_Lambda_vector_f64_ref_Lambda_ref_82_734f0(
    container: *mut vector_f64,
    predicate: *const FloatOperationTyper_64_ProductSet_Lambda_496,
) -> usize {
    let it = __Cr_remove_if___wrap_iter_f64_ptr_Lambda___wrap_iter_f64_ptr___wrap_iter_f64_ptr_Lambda__b000f(
        begin_vector_f64(container),
        end_vector_f64(container),
        *predicate,
    );
    let count = distance___wrap_iter_f64_ptr(it, end_vector_f64(container));
    vector_f64::erase(
        container,
        __wrap_iter_const_f64_ptr::new_f64_ptr_0(it),
        __wrap_iter_const_f64_ptr::new_f64_ptr_0(end_vector_f64(container)),
    );
    count as usize
}

#[inline]
pub unsafe fn base_erase_if_vector_f64_Lambda_vector_f64_ref_Lambda_ref_82_67a30(
    container: *mut vector_f64,
    predicate: *const FloatOperationTyper_64_ProductSet_Lambda_499,
) -> usize {
    let it = __Cr_remove_if___wrap_iter_f64_ptr_Lambda___wrap_iter_f64_ptr___wrap_iter_f64_ptr_Lambda__a2700(
        begin_vector_f64(container),
        end_vector_f64(container),
        *predicate,
    );
    let count = distance___wrap_iter_f64_ptr(it, end_vector_f64(container));
    vector_f64::erase(
        container,
        __wrap_iter_const_f64_ptr::new_f64_ptr_0(it),
        __wrap_iter_const_f64_ptr::new_f64_ptr_0(end_vector_f64(container)),
    );
    count as usize
}

#[inline]
pub unsafe fn base_erase_if_vector_f32_Lambda_vector_f32_ref_Lambda_ref_82_c96d0(
    container: *mut vector_f32,
    predicate: *const FloatOperationTyper_32_Set_Lambda_427,
) -> usize {
    let it = __Cr_remove_if___wrap_iter_f32_ptr_Lambda___wrap_iter_f32_ptr___wrap_iter_f32_ptr_Lambda__9c411(
        begin_vector_f32(container),
        end_vector_f32(container),
        *predicate,
    );
    let count = distance___wrap_iter_f32_ptr(it, end_vector_f32(container));
    vector_f32::erase(
        container,
        __wrap_iter_const_f32_ptr::new_f32_ptr_0(it),
        __wrap_iter_const_f32_ptr::new_f32_ptr_0(end_vector_f32(container)),
    );
    count as usize
}

#[inline]
pub unsafe fn base_erase_if_vector_f32_Lambda_vector_f32_ref_Lambda_ref_82_548c6(
    container: *mut vector_f32,
    predicate: *const FloatOperationTyper_32_Set_Lambda_430,
) -> usize {
    let it = __Cr_remove_if___wrap_iter_f32_ptr_Lambda___wrap_iter_f32_ptr___wrap_iter_f32_ptr_Lambda__060db(
        begin_vector_f32(container),
        end_vector_f32(container),
        *predicate,
    );
    let count = distance___wrap_iter_f32_ptr(it, end_vector_f32(container));
    vector_f32::erase(
        container,
        __wrap_iter_const_f32_ptr::new_f32_ptr_0(it),
        __wrap_iter_const_f32_ptr::new_f32_ptr_0(end_vector_f32(container)),
    );
    count as usize
}

#[inline]
pub unsafe fn base_erase_if_vector_f32_Lambda_vector_f32_ref_Lambda_ref_82_3358a(
    container: *mut vector_f32,
    predicate: *const FloatOperationTyper_32_ProductSet_Lambda_496,
) -> usize {
    let it = __Cr_remove_if___wrap_iter_f32_ptr_Lambda___wrap_iter_f32_ptr___wrap_iter_f32_ptr_Lambda__52627(
        begin_vector_f32(container),
        end_vector_f32(container),
        *predicate,
    );
    let count = distance___wrap_iter_f32_ptr(it, end_vector_f32(container));
    vector_f32::erase(
        container,
        __wrap_iter_const_f32_ptr::new_f32_ptr_0(it),
        __wrap_iter_const_f32_ptr::new_f32_ptr_0(end_vector_f32(container)),
    );
    count as usize
}

#[inline]
pub unsafe fn base_erase_if_vector_f32_Lambda_vector_f32_ref_Lambda_ref_82_53534(
    container: *mut vector_f32,
    predicate: *const FloatOperationTyper_32_ProductSet_Lambda_499,
) -> usize {
    let it = __Cr_remove_if___wrap_iter_f32_ptr_Lambda___wrap_iter_f32_ptr___wrap_iter_f32_ptr_Lambda__6eab2(
        begin_vector_f32(container),
        end_vector_f32(container),
        *predicate,
    );
    let count = distance___wrap_iter_f32_ptr(it, end_vector_f32(container));
    vector_f32::erase(
        container,
        __wrap_iter_const_f32_ptr::new_f32_ptr_0(it),
        __wrap_iter_const_f32_ptr::new_f32_ptr_0(end_vector_f32(container)),
    );
    count as usize
}

// Helper for std::all_of.
#[inline]
pub unsafe fn base_all_of_set_ElementsKind_Lambda_set_ElementsKind_ref_Lambda_ref_98_1a108(
    container: *const set_ElementsKind,
    predicate: *const ArrayBufferViewAccessBuilder_maybe_rab_gsab_Lambda,
) -> bool {
    all_of_7137(begin_set_ElementsKind(container), end_set_ElementsKind(container), *predicate)
}

#[inline]
pub unsafe fn base_all_of_set_ElementsKind_Lambda_set_ElementsKind_ref_Lambda_ref_98_71608(
    container: *const set_ElementsKind,
    predicate: *const ArrayBufferViewAccessBuilder_TryComputeStaticElementShift_Lambda,
) -> bool {
    all_of_14db(begin_set_ElementsKind(container), end_set_ElementsKind(container), *predicate)
}

#[inline]
pub unsafe fn base_all_of_set_ElementsKind_Lambda_set_ElementsKind_ref_Lambda_ref_98_bc39d(
    container: *const set_ElementsKind,
    predicate: *const ArrayBufferViewAccessBuilder_TryComputeStaticElementSize_Lambda,
) -> bool {
    all_of_0b1f(begin_set_ElementsKind(container), end_set_ElementsKind(container), *predicate)
}

#[inline]
pub unsafe fn base_all_of_Vector_const_OpIndex_Lambda_Vector_const_OpIndex_ref_Lambda_ref_98_a0523(
    container: Vector_const_OpIndex,
    predicate: *const MachineOptimizationReducer_9061_TryMatchHeapObject_Lambda,
) -> bool {
    __Cr_all_of_const_OpIndex_ptr_Lambda_OpIndex_ptr_OpIndex_ptr_Lambda_39_f318b(
        begin_Vector_const_OpIndex(container),
        end_Vector_const_OpIndex(container),
        *predicate,
    )
}

#[inline]
pub unsafe fn base_all_of_Vector_const_OpIndex_Lambda_Vector_const_OpIndex_ref_Lambda_ref_98_5ef40(
    container: Vector_const_OpIndex,
    predicate: *const MachineOptimizationReducer_fce5_TryMatchHeapObject_Lambda,
) -> bool {
    __Cr_all_of_const_OpIndex_ptr_Lambda_OpIndex_ptr_OpIndex_ptr_Lambda_39_6927d(
        begin_Vector_const_OpIndex(container),
        end_Vector_const_OpIndex(container),
        *predicate,
    )
}

#[inline]
pub unsafe fn base_all_of_Vector_const_OpIndex_Lambda_Vector_const_OpIndex_ref_Lambda_ref_98_a15b8(
    container: Vector_const_OpIndex,
    predicate: *const MachineOptimizationReducer_7662_TryMatchHeapObject_Lambda,
) -> bool {
    __Cr_all_of_const_OpIndex_ptr_Lambda_OpIndex_ptr_OpIndex_ptr_Lambda_39_42563(
        begin_Vector_const_OpIndex(container),
        end_Vector_const_OpIndex(container),
        *predicate,
    )
}

#[inline]
pub unsafe fn base_all_of_Vector_const_OpIndex_Lambda_Vector_const_OpIndex_ref_Lambda_ref_98_f2c7d(
    container: Vector_const_OpIndex,
    predicate: *const MachineOptimizationReducer_4207_TryMatchHeapObject_Lambda,
) -> bool {
    __Cr_all_of_const_OpIndex_ptr_Lambda_OpIndex_ptr_OpIndex_ptr_Lambda_39_e6a8a(
        begin_Vector_const_OpIndex(container),
        end_Vector_const_OpIndex(container),
        *predicate,
    )
}

#[inline]
pub unsafe fn base_all_of_Vector_const_OpIndex_Lambda_Vector_const_OpIndex_ref_Lambda_ref_98_04310(
    container: Vector_const_OpIndex,
    predicate: *const MachineOptimizationReducer_7bc5_TryMatchHeapObject_Lambda,
) -> bool {
    __Cr_all_of_const_OpIndex_ptr_Lambda_OpIndex_ptr_OpIndex_ptr_Lambda_39_cd993(
        begin_Vector_const_OpIndex(container),
        end_Vector_const_OpIndex(container),
        *predicate,
    )
}

#[inline]
pub unsafe fn base_all_of_Vector_const_OpIndex_Lambda_Vector_const_OpIndex_ref_Lambda_ref_98_74c25(
    container: Vector_const_OpIndex,
    predicate: *const MachineOptimizationReducer_421c_TryMatchHeapObject_Lambda,
) -> bool {
    __Cr_all_of_const_OpIndex_ptr_Lambda_OpIndex_ptr_OpIndex_ptr_Lambda_39_b9e8f(
        begin_Vector_const_OpIndex(container),
        end_Vector_const_OpIndex(container),
        *predicate,
    )
}

#[inline]
pub unsafe fn base_all_of_Vector_const_OpIndex_Lambda_Vector_const_OpIndex_ref_Lambda_ref_98_72e95(
    container: Vector_const_OpIndex,
    predicate: *const MachineOptimizationReducer_3d27_TryMatchHeapObject_Lambda,
) -> bool {
    __Cr_all_of_const_OpIndex_ptr_Lambda_OpIndex_ptr_OpIndex_ptr_Lambda_39_94703(
        begin_Vector_const_OpIndex(container),
        end_Vector_const_OpIndex(container),
        *predicate,
    )
}

#[inline]
pub unsafe fn base_all_of_Vector_const_OpIndex_Lambda_Vector_const_OpIndex_ref_Lambda_ref_98_09271(
    container: Vector_const_OpIndex,
    predicate: *const MachineOptimizationReducer_01f6_TryMatchHeapObject_Lambda,
) -> bool {
    __Cr_all_of_const_OpIndex_ptr_Lambda_OpIndex_ptr_OpIndex_ptr_Lambda_39_932e2(
        begin_Vector_const_OpIndex(container),
        end_Vector_const_OpIndex(container),
        *predicate,
    )
}

#[inline]
pub unsafe fn base_all_of_Vector_const_OpIndex_Lambda_Vector_const_OpIndex_ref_Lambda_ref_98_efa1e(
    container: Vector_const_OpIndex,
    predicate: *const MachineOptimizationReducer_a85d_TryMatchHeapObject_Lambda,
) -> bool {
    __Cr_all_of_const_OpIndex_ptr_Lambda_OpIndex_ptr_OpIndex_ptr_Lambda_39_5460c(
        begin_Vector_const_OpIndex(container),
        end_Vector_const_OpIndex(container),
        *predicate,
    )
}

#[inline]
pub unsafe fn base_all_of_Vector_const_OpIndex_Lambda_Vector_const_OpIndex_ref_Lambda_ref_98_d34d6(
    container: Vector_const_OpIndex,
    predicate: *const MachineOptimizationReducer_50fd_TryMatchHeapObject_Lambda,
) -> bool {
    __Cr_all_of_const_OpIndex_ptr_Lambda_OpIndex_ptr_OpIndex_ptr_Lambda_39_4918a(
        begin_Vector_const_OpIndex(container),
        end_Vector_const_OpIndex(container),
        *predicate,
    )
}

#[inline]
pub unsafe fn base_all_of_Vector_const_OpIndex_Lambda_Vector_const_OpIndex_ref_Lambda_ref_98_e9016(
    container: Vector_const_OpIndex,
    predicate: *const MachineOptimizationReducer_d5a1_TryMatchHeapObject_Lambda,
) -> bool {
    __Cr_all_of_const_OpIndex_ptr_Lambda_OpIndex_ptr_OpIndex_ptr_Lambda_39_5a844(
        begin_Vector_const_OpIndex(container),
        end_Vector_const_OpIndex(container),
        *predicate,
    )
}

#[inline]
pub unsafe fn base_all_of_Vector_const_OpIndex_Lambda_Vector_const_OpIndex_ref_Lambda_ref_98_888fa(
    container: Vector_const_OpIndex,
    predicate: *const MachineOptimizationReducer_de0b_TryMatchHeapObject_Lambda,
) -> bool {
    __Cr_all_of_const_OpIndex_ptr_Lambda_OpIndex_ptr_OpIndex_ptr_Lambda_39_9a845(
        begin_Vector_const_OpIndex(container),
        end_Vector_const_OpIndex(container),
        *predicate,
    )
}

#[inline]
pub unsafe fn base_all_of_Vector_const_OpIndex_Lambda_Vector_const_OpIndex_ref_Lambda_ref_98_ab6f6(
    container: Vector_const_OpIndex,
    predicate: *const MachineOptimizationReducer_816a_TryMatchHeapObject_Lambda,
) -> bool {
    __Cr_all_of_const_OpIndex_ptr_Lambda_OpIndex_ptr_OpIndex_ptr_Lambda_39_9e81f(
        begin_Vector_const_OpIndex(container),
        end_Vector_const_OpIndex(container),
        *predicate,
    )
}

#[inline]
pub unsafe fn all_of_Vector_const_bool(container: Vector_const_bool) -> bool {
    all_of_const_bool_ptr_Lambda(
        begin_Vector_const_bool(container),
        end_Vector_const_bool(container),
        all_of_Vector_const_bool_Lambda { _empty: 0 },
    )
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct all_of_Vector_const_bool_Lambda {
    pub _empty: u8,
}

impl all_of_Vector_const_bool_Lambda {
    #[inline]
    pub unsafe fn call_bool(this: *const Self, value: bool) -> bool { value }
}

// Helper for std::any_of.
#[inline]
pub unsafe fn any_of_Vector_const_OpIndex_Lambda(
    container: Vector_const_OpIndex,
    predicate: *const ValueNeedsWriteBarrier_Lambda,
) -> bool {
    any_of_const_OpIndex_ptr_Lambda(
        begin_Vector_const_OpIndex(container),
        end_Vector_const_OpIndex(container),
        *predicate,
    )
}

// Helper for std::sort.
#[inline]
pub unsafe fn sort_vector_f64(container: *mut vector_f64) {
    sort___wrap_iter_f64_ptr(begin_vector_f64(container), end_vector_f64(container));
}

#[inline]
pub unsafe fn sort_vector_f32(container: *mut vector_f32) {
    sort___wrap_iter_f32_ptr(begin_vector_f32(container), end_vector_f32(container));
}

#[inline]
pub unsafe fn sort_vector_u32(container: *mut vector_u32) {
    sort___wrap_iter_u32_ptr(begin_vector_u32(container), end_vector_u32(container));
}

#[inline]
pub unsafe fn sort_vector_usize(container: *mut vector_usize) {
    sort___wrap_iter_usize_ptr(begin_vector_usize(container), end_vector_usize(container));
}

#[inline]
pub unsafe fn sort_SmallVector_f64_16(container: *mut SmallVector_f64_16) {
    sort_f64_ptr(begin_SmallVector_f64_16(container), end_SmallVector_f64_16(container));
}

#[inline]
pub unsafe fn sort_SmallVector_f32_16(container: *mut SmallVector_f32_16) {
    sort_f32_ptr(begin_SmallVector_f32_16(container), end_SmallVector_f32_16(container));
}

#[inline]
pub unsafe fn sort_SmallVector_u32_16(container: *mut SmallVector_u32_16) {
    sort_u32_ptr(begin_SmallVector_u32_16(container), end_SmallVector_u32_16(container));
}

#[inline]
pub unsafe fn sort_SmallVector_u32_8(container: *mut SmallVector_u32_8) {
    sort_u32_ptr(begin_SmallVector_u32_8(container), end_SmallVector_u32_8(container));
}

#[inline]
pub unsafe fn sort_SmallVector_usize_16(container: *mut SmallVector_usize_16) {
    sort_usize_ptr(begin_SmallVector_usize_16(container), end_SmallVector_usize_16(container));
}

#[inline]
pub unsafe fn sort_SmallVector_usize_8(container: *mut SmallVector_usize_8) {
    sort_usize_ptr(begin_SmallVector_usize_8(container), end_SmallVector_usize_8(container));
}

// Returns true iff all elements of {container} compare equal using operator==.
#[inline]
pub unsafe fn all_equal_Vector_const_OpIndex(container: Vector_const_OpIndex) -> bool {
    if size_Vector_const_OpIndex(container) <= 1 {
        return true;
    }
    let mut b = begin_Vector_const_OpIndex(container);
    let value: *const OpIndex = b;
    b = b.add(1);
    __Cr_all_of_const_OpIndex_ptr_Lambda_OpIndex_ptr_OpIndex_ptr_Lambda_39_44c73(
        b,
        end_Vector_const_OpIndex(container),
        all_equal_Vector_const_OpIndex_Lambda { value },
    )
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct all_equal_Vector_const_OpIndex_Lambda {
    pub value: *const OpIndex,
}

impl all_equal_Vector_const_OpIndex_Lambda {
    #[inline]
    pub unsafe fn call_OpIndex(this: *const Self, v: OpIndex) -> bool { v.op_eq(*(*this).value) }
}

// Returns true iff all elements of {container} compare equal to {value} using
// operator==.
#[inline]
pub unsafe fn all_equal_Uses_Node_ptr(container: Node_Uses, value: *const *mut Node) -> bool {
    __Cr_all_of_const_iterator_Lambda_const_iterator_const_iterator_Lambda_39_3d9f0(
        begin_Uses(container),
        end_Uses(container),
        all_equal_Uses_Node_ptr_Lambda { value },
    )
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct all_equal_Uses_Node_ptr_Lambda {
    pub value: *const *mut Node,
}

impl all_equal_Uses_Node_ptr_Lambda {
    #[inline]
    pub unsafe fn call_Node_ptr(this: *const Self, v: *mut Node) -> bool { v == *(*this).value }
}

// Appends to vector {v} all the elements in the range {std::begin(container)}
// and {std::end(container)}.
#[inline]
pub unsafe fn vector_append_21dd(v: *mut SmallVector_f64_16, container: Vector_const_f64) {
    SmallVector_f64_16::insert_const_f64_ptr(
        v,
        end_SmallVector_f64_16(v),
        begin_Vector_const_f64(container),
        end_Vector_const_f64(container),
    );
}

#[inline]
pub unsafe fn vector_append_cf11(v: *mut SmallVector_f32_16, container: Vector_const_f32) {
    SmallVector_f32_16::insert_const_f32_ptr(
        v,
        end_SmallVector_f32_16(v),
        begin_Vector_const_f32(container),
        end_Vector_const_f32(container),
    );
}

#[inline]
pub unsafe fn vector_append_25aa(v: *mut SmallVector_u32_16, container: Vector_const_u32) {
    SmallVector_u32_16::insert_const_u32_ptr(
        v,
        end_SmallVector_u32_16(v),
        begin_Vector_const_u32(container),
        end_Vector_const_u32(container),
    );
}

#[inline]
pub unsafe fn vector_append_be14(v: *mut SmallVector_usize_16, container: Vector_const_usize) {
    SmallVector_usize_16::insert_const_usize_ptr(
        v,
        end_SmallVector_usize_16(v),
        begin_Vector_const_usize(container),
        end_Vector_const_usize(container),
    );
}

#[inline]
pub unsafe fn vector_append_ZoneVector_Node_ptr_Uses(v: *mut internal_ZoneVector_Node_ptr_45226, container: Node_Uses) {
    internal_ZoneVector_Node_ptr_45226::insert_const_iterator_a08e(
        v,
        end_ZoneVector_Node_ptr(v),
        begin_Uses(container),
        end_Uses(container),
    );
}
