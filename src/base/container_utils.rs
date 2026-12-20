// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/container-utils.h

use crate::include::v8_internal::ExternalPointerTag;
use crate::lib::__algorithm::any_of::any_of_const_OpIndex_ptr_Lambda;
use crate::lib::__algorithm::sort::{
    sort___wrap_iter_f32_ptr, sort___wrap_iter_f64_ptr, sort___wrap_iter_u32_ptr, sort___wrap_iter_usize_ptr,
    sort_f32_ptr, sort_f64_ptr, sort_u32_ptr, sort_usize_ptr,
};
use crate::lib::__iterator::access::{
    __Cr_begin_T_35_7404d, __Cr_begin_T_35_91639, __Cr_begin_T_42_2cdf5, __Cr_end_T_50_18a4d, __Cr_end_T_50_197eb,
    __Cr_end_T_50_592b3, __Cr_end_T_57_b3359,
};
use crate::lib::__iterator::distance::{__Cr_distance_T_T_73_8171f, __Cr_distance_T_T_73_d2a2d};
use crate::lib::__iterator::size::__Cr_size_T_29_b1df7;
use crate::lib::__iterator::wrap_iter::{__Cr_op_eq_T_T_1f82b, __wrap_iter};
use crate::lib::__optional::nullopt_t::nullopt;
use crate::lib::__optional::optional::__Cr_optional_15d95;
use crate::lib::__vector::vector::{vector_BigO, vector_ElementOfImplCorpusType, vector_f32, vector_f64};
use crate::lib::set::set_u8;
use crate::src::base::small_vector::{
    SmallVector_const_BasicBlock_ptr_16, SmallVector_f32_16, SmallVector_f64_16, base_SmallVector_fb147,
};
use crate::src::base::vector::base_Vector_d161b;
use crate::src::compiler::graph_assembler::{
    ArrayBufferViewAccessBuilder_TryComputeStaticElementShift_Lambda,
    ArrayBufferViewAccessBuilder_TryComputeStaticElementSize_Lambda,
    ArrayBufferViewAccessBuilder_maybe_rab_gsab_Lambda,
};
use crate::src::compiler::heap_refs::MapRef;
use crate::src::compiler::node::{Node, Node_Uses};
use crate::src::compiler::turboshaft::index::OpIndex;
use crate::src::compiler::turboshaft::machine_optimization_reducer::MachineOptimizationReducer_TryMatchHeapObject_Lambda;
use crate::src::compiler::turboshaft::memory_optimization_reducer::ValueNeedsWriteBarrier_Lambda;
use crate::src::compiler::turboshaft::typer::{
    FloatOperationTyper_ProductSet_Lambda_496, FloatOperationTyper_ProductSet_Lambda_499,
    FloatOperationTyper_Set_Lambda_427, FloatOperationTyper_Set_Lambda_430,
};
use crate::src::copies::lib::__algorithm::all_of::{
    __Cr_all_of_const_iterator_Lambda_const_iterator_const_iterator_Lambda_39_3d9f0, all_of_0b1f, all_of_14db,
    all_of_7137, all_of_const_OpIndex_ptr_Lambda, all_of_const_bool_ptr_Lambda,
};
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
    begin_25ce, begin_Uses, begin_ZoneCompactSet_MapRef, begin_array_ExternalPointerTag_0, begin_set_ElementsKind,
    end_3c02, end_Uses, end_ZoneCompactSet_MapRef, end_array_ExternalPointerTag_0, end_set_ElementsKind,
};
use crate::src::copies::lib::array::array_ExternalPointerTag_0;
use crate::src::maglev::maglev_basic_block::BasicBlock;
use crate::src::zone::zone_compact_set::ZoneCompactSet;
use crate::src::zone::zone_containers::ZoneVector;

/// Returns true iff the {element} is found in the {container}.
pub unsafe fn contains_dc55(container: array_ExternalPointerTag_0, element: *const ExternalPointerTag) -> bool {
    let e = end_array_ExternalPointerTag_0(container);
    !__Cr_op_eq_T_T_1f82b::<ExternalPointerTag>(find_b11f(begin_array_ExternalPointerTag_0(container), e, element), e)
}

pub unsafe fn contains_Vector_const_MapRef_MapRef(
    container: base_Vector_d161b<MapRef>,
    element: *const MapRef,
) -> bool {
    let e = __Cr_end_T_57_b3359::<MapRef>(container);
    find_const_MapRef_ptr_MapRef(__Cr_begin_T_42_2cdf5::<MapRef>(container), e, element) != e
}

pub unsafe fn contains_Vector_const_OpIndex_OpIndex(
    container: base_Vector_d161b<OpIndex>,
    element: *const OpIndex,
) -> bool {
    let e = __Cr_end_T_57_b3359::<OpIndex>(container);
    find_const_OpIndex_ptr_OpIndex(__Cr_begin_T_42_2cdf5::<OpIndex>(container), e, element) != e
}

pub unsafe fn contains_ZoneCompactSet_MapRef_MapRef(
    container: *const ZoneCompactSet<MapRef>,
    element: *const MapRef,
) -> bool {
    let e = end_ZoneCompactSet_MapRef(container);
    find_const_iterator_MapRef(begin_ZoneCompactSet_MapRef(container), e, element).op_ne(e)
}

/// Returns the first index of {element} in {container}. Returns std::nullopt if
/// {container} does not contain {element}.
pub unsafe fn index_of_d774(
    container: *const SmallVector_const_BasicBlock_ptr_16,
    element: *const *const BasicBlock,
) -> __Cr_optional_15d95<usize> {
    let b = begin_25ce(container);
    let e = end_3c02(container);
    let it = find_c8a0(b, e, element);
    if it != e {
        return __Cr_optional_15d95::<usize>::new_isize_0(__Cr_distance_T_T_73_8171f::<*const BasicBlock>(b, it));
    }
    __Cr_optional_15d95::<usize>::__Cr_new_nullopt_t_17fdb(nullopt)
}

/// Removes all elements from {container} that satisfy {predicate}. Returns the
/// number of removed elements.
/// TODO(C++20): Replace with std::erase_if.
#[inline]
pub unsafe fn base_erase_if_vector_f64_Lambda_vector_f64_ref_Lambda_ref_82_0dd8c(
    container: *mut vector_f64,
    predicate: *const FloatOperationTyper_Set_Lambda_427<64>,
) -> usize {
    let it = __Cr_remove_if___wrap_iter_f64_ptr_Lambda___wrap_iter_f64_ptr___wrap_iter_f64_ptr_Lambda__4f55f(
        __Cr_begin_T_35_91639::<f64>(container),
        __Cr_end_T_50_592b3::<f64>(container),
        *predicate,
    );
    let count = __Cr_distance_T_T_73_d2a2d::<f64>(it, __Cr_end_T_50_592b3::<f64>(container));
    vector_f64::__Cr_erase_T_T_dadc1(
        container,
        __wrap_iter::<*const f64>::new_T_56(it),
        __wrap_iter::<*const f64>::new_T_56(__Cr_end_T_50_592b3::<f64>(container)),
    );
    count as usize
}

#[inline]
pub unsafe fn base_erase_if_vector_f64_Lambda_vector_f64_ref_Lambda_ref_82_bfc19(
    container: *mut vector_f64,
    predicate: *const FloatOperationTyper_Set_Lambda_430<64>,
) -> usize {
    let it = __Cr_remove_if___wrap_iter_f64_ptr_Lambda___wrap_iter_f64_ptr___wrap_iter_f64_ptr_Lambda__4ae20(
        __Cr_begin_T_35_91639::<f64>(container),
        __Cr_end_T_50_592b3::<f64>(container),
        *predicate,
    );
    let count = __Cr_distance_T_T_73_d2a2d::<f64>(it, __Cr_end_T_50_592b3::<f64>(container));
    vector_f64::__Cr_erase_T_T_dadc1(
        container,
        __wrap_iter::<*const f64>::new_T_56(it),
        __wrap_iter::<*const f64>::new_T_56(__Cr_end_T_50_592b3::<f64>(container)),
    );
    count as usize
}

#[inline]
pub unsafe fn base_erase_if_vector_f64_Lambda_vector_f64_ref_Lambda_ref_82_734f0(
    container: *mut vector_f64,
    predicate: *const FloatOperationTyper_ProductSet_Lambda_496<64>,
) -> usize {
    let it = __Cr_remove_if___wrap_iter_f64_ptr_Lambda___wrap_iter_f64_ptr___wrap_iter_f64_ptr_Lambda__b000f(
        __Cr_begin_T_35_91639::<f64>(container),
        __Cr_end_T_50_592b3::<f64>(container),
        *predicate,
    );
    let count = __Cr_distance_T_T_73_d2a2d::<f64>(it, __Cr_end_T_50_592b3::<f64>(container));
    vector_f64::__Cr_erase_T_T_dadc1(
        container,
        __wrap_iter::<*const f64>::new_T_56(it),
        __wrap_iter::<*const f64>::new_T_56(__Cr_end_T_50_592b3::<f64>(container)),
    );
    count as usize
}

#[inline]
pub unsafe fn base_erase_if_vector_f64_Lambda_vector_f64_ref_Lambda_ref_82_67a30(
    container: *mut vector_f64,
    predicate: *const FloatOperationTyper_ProductSet_Lambda_499<64>,
) -> usize {
    let it = __Cr_remove_if___wrap_iter_f64_ptr_Lambda___wrap_iter_f64_ptr___wrap_iter_f64_ptr_Lambda__a2700(
        __Cr_begin_T_35_91639::<f64>(container),
        __Cr_end_T_50_592b3::<f64>(container),
        *predicate,
    );
    let count = __Cr_distance_T_T_73_d2a2d::<f64>(it, __Cr_end_T_50_592b3::<f64>(container));
    vector_f64::__Cr_erase_T_T_dadc1(
        container,
        __wrap_iter::<*const f64>::new_T_56(it),
        __wrap_iter::<*const f64>::new_T_56(__Cr_end_T_50_592b3::<f64>(container)),
    );
    count as usize
}

#[inline]
pub unsafe fn base_erase_if_vector_f32_Lambda_vector_f32_ref_Lambda_ref_82_c96d0(
    container: *mut vector_f32,
    predicate: *const FloatOperationTyper_Set_Lambda_427<32>,
) -> usize {
    let it = __Cr_remove_if___wrap_iter_f32_ptr_Lambda___wrap_iter_f32_ptr___wrap_iter_f32_ptr_Lambda__9c411(
        __Cr_begin_T_35_91639::<f32>(container),
        __Cr_end_T_50_592b3::<f32>(container),
        *predicate,
    );
    let count = __Cr_distance_T_T_73_d2a2d::<f32>(it, __Cr_end_T_50_592b3::<f32>(container));
    vector_f32::__Cr_erase_T_T_dadc1(
        container,
        __wrap_iter::<*const f32>::new_T_56(it),
        __wrap_iter::<*const f32>::new_T_56(__Cr_end_T_50_592b3::<f32>(container)),
    );
    count as usize
}

#[inline]
pub unsafe fn base_erase_if_vector_f32_Lambda_vector_f32_ref_Lambda_ref_82_548c6(
    container: *mut vector_f32,
    predicate: *const FloatOperationTyper_Set_Lambda_430<32>,
) -> usize {
    let it = __Cr_remove_if___wrap_iter_f32_ptr_Lambda___wrap_iter_f32_ptr___wrap_iter_f32_ptr_Lambda__060db(
        __Cr_begin_T_35_91639::<f32>(container),
        __Cr_end_T_50_592b3::<f32>(container),
        *predicate,
    );
    let count = __Cr_distance_T_T_73_d2a2d::<f32>(it, __Cr_end_T_50_592b3::<f32>(container));
    vector_f32::__Cr_erase_T_T_dadc1(
        container,
        __wrap_iter::<*const f32>::new_T_56(it),
        __wrap_iter::<*const f32>::new_T_56(__Cr_end_T_50_592b3::<f32>(container)),
    );
    count as usize
}

#[inline]
pub unsafe fn base_erase_if_vector_f32_Lambda_vector_f32_ref_Lambda_ref_82_3358a(
    container: *mut vector_f32,
    predicate: *const FloatOperationTyper_ProductSet_Lambda_496<32>,
) -> usize {
    let it = __Cr_remove_if___wrap_iter_f32_ptr_Lambda___wrap_iter_f32_ptr___wrap_iter_f32_ptr_Lambda__52627(
        __Cr_begin_T_35_91639::<f32>(container),
        __Cr_end_T_50_592b3::<f32>(container),
        *predicate,
    );
    let count = __Cr_distance_T_T_73_d2a2d::<f32>(it, __Cr_end_T_50_592b3::<f32>(container));
    vector_f32::__Cr_erase_T_T_dadc1(
        container,
        __wrap_iter::<*const f32>::new_T_56(it),
        __wrap_iter::<*const f32>::new_T_56(__Cr_end_T_50_592b3::<f32>(container)),
    );
    count as usize
}

#[inline]
pub unsafe fn base_erase_if_vector_f32_Lambda_vector_f32_ref_Lambda_ref_82_53534(
    container: *mut vector_f32,
    predicate: *const FloatOperationTyper_ProductSet_Lambda_499<32>,
) -> usize {
    let it = __Cr_remove_if___wrap_iter_f32_ptr_Lambda___wrap_iter_f32_ptr___wrap_iter_f32_ptr_Lambda__6eab2(
        __Cr_begin_T_35_91639::<f32>(container),
        __Cr_end_T_50_592b3::<f32>(container),
        *predicate,
    );
    let count = __Cr_distance_T_T_73_d2a2d::<f32>(it, __Cr_end_T_50_592b3::<f32>(container));
    vector_f32::__Cr_erase_T_T_dadc1(
        container,
        __wrap_iter::<*const f32>::new_T_56(it),
        __wrap_iter::<*const f32>::new_T_56(__Cr_end_T_50_592b3::<f32>(container)),
    );
    count as usize
}

/// Helper for std::all_of.
#[inline]
pub unsafe fn base_all_of_set_ElementsKind_Lambda_set_ElementsKind_ref_Lambda_ref_98_1a108(
    container: *const set_u8,
    predicate: *const ArrayBufferViewAccessBuilder_maybe_rab_gsab_Lambda,
) -> bool {
    all_of_7137(begin_set_ElementsKind(container), end_set_ElementsKind(container), *predicate)
}

#[inline]
pub unsafe fn base_all_of_set_ElementsKind_Lambda_set_ElementsKind_ref_Lambda_ref_98_71608(
    container: *const set_u8,
    predicate: *const ArrayBufferViewAccessBuilder_TryComputeStaticElementShift_Lambda,
) -> bool {
    all_of_14db(begin_set_ElementsKind(container), end_set_ElementsKind(container), *predicate)
}

#[inline]
pub unsafe fn base_all_of_set_ElementsKind_Lambda_set_ElementsKind_ref_Lambda_ref_98_bc39d(
    container: *const set_u8,
    predicate: *const ArrayBufferViewAccessBuilder_TryComputeStaticElementSize_Lambda,
) -> bool {
    all_of_0b1f(begin_set_ElementsKind(container), end_set_ElementsKind(container), *predicate)
}

#[inline]
pub unsafe fn all_of<T: Copy>(
    container: base_Vector_d161b<OpIndex>,
    predicate: *const MachineOptimizationReducer_TryMatchHeapObject_Lambda<T>,
) -> bool {
    crate::lib::__algorithm::all_of::all_of::<T>(
        __Cr_begin_T_42_2cdf5::<OpIndex>(container),
        __Cr_end_T_57_b3359::<OpIndex>(container),
        *predicate,
    )
}

#[inline]
pub unsafe fn all_of_Vector_const_bool(container: base_Vector_d161b<bool>) -> bool {
    all_of_const_bool_ptr_Lambda(
        __Cr_begin_T_42_2cdf5::<bool>(container),
        __Cr_end_T_57_b3359::<bool>(container),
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

/// Helper for std::any_of.
#[inline]
pub unsafe fn any_of_Vector_const_OpIndex_Lambda(
    container: base_Vector_d161b<OpIndex>,
    predicate: *const ValueNeedsWriteBarrier_Lambda,
) -> bool {
    any_of_const_OpIndex_ptr_Lambda(
        __Cr_begin_T_42_2cdf5::<OpIndex>(container),
        __Cr_end_T_57_b3359::<OpIndex>(container),
        *predicate,
    )
}

/// Helper for std::sort.
#[inline]
pub unsafe fn sort_vector_f64(container: *mut vector_f64) {
    sort___wrap_iter_f64_ptr(__Cr_begin_T_35_91639::<f64>(container), __Cr_end_T_50_592b3::<f64>(container));
}

#[inline]
pub unsafe fn sort_vector_f32(container: *mut vector_f32) {
    sort___wrap_iter_f32_ptr(__Cr_begin_T_35_91639::<f32>(container), __Cr_end_T_50_592b3::<f32>(container));
}

#[inline]
pub unsafe fn sort_vector_u32(container: *mut vector_BigO) {
    sort___wrap_iter_u32_ptr(__Cr_begin_T_35_91639::<u32>(container), __Cr_end_T_50_592b3::<u32>(container));
}

#[inline]
pub unsafe fn sort_vector_usize(container: *mut vector_ElementOfImplCorpusType) {
    sort___wrap_iter_usize_ptr(__Cr_begin_T_35_91639::<usize>(container), __Cr_end_T_50_592b3::<usize>(container));
}

#[inline]
pub unsafe fn sort_SmallVector_f64_16(container: *mut SmallVector_f64_16) {
    sort_f64_ptr(__Cr_begin_T_35_7404d::<f64, 16, 128>(container), __Cr_end_T_50_18a4d::<f64, 16, 128>(container));
}

#[inline]
pub unsafe fn sort_SmallVector_f32_16(container: *mut SmallVector_f32_16) {
    sort_f32_ptr(__Cr_begin_T_35_7404d::<f32, 16, 64>(container), __Cr_end_T_50_18a4d::<f32, 16, 64>(container));
}

#[inline]
pub unsafe fn base_sort_T_128_7d6e7<const N: usize, const M: usize>(container: *mut base_SmallVector_fb147<u32, N, M>) {
    sort_u32_ptr(__Cr_begin_T_35_7404d::<u32, N, M>(container), __Cr_end_T_50_18a4d::<u32, N, M>(container));
}

#[inline]
pub unsafe fn base_sort_T_128_7dbc3<const N: usize, const M: usize>(
    container: *mut base_SmallVector_fb147<usize, N, M>,
) {
    sort_usize_ptr(__Cr_begin_T_35_7404d::<usize, N, M>(container), __Cr_end_T_50_18a4d::<usize, N, M>(container));
}

/// Returns true iff all elements of {container} compare equal using operator==.
#[inline]
pub unsafe fn all_equal_Vector_const_OpIndex(container: base_Vector_d161b<OpIndex>) -> bool {
    if __Cr_size_T_29_b1df7::<OpIndex>(container) <= 1 {
        return true;
    }
    let mut b = __Cr_begin_T_42_2cdf5::<OpIndex>(container);
    let value = b;
    b = b.add(1);
    all_of_const_OpIndex_ptr_Lambda(
        b,
        __Cr_end_T_57_b3359::<OpIndex>(container),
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

/// Returns true iff all elements of {container} compare equal to {value} using
/// operator==.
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

/// Appends to vector {v} all the elements in the range {std::begin(container)}
/// and {std::end(container)}.
#[inline]
pub unsafe fn vector_append<T: Copy, const N: usize>(
    v: *mut base_SmallVector_fb147<T, 16, N>,
    container: base_Vector_d161b<T>,
) {
    base_SmallVector_fb147::<T, 16, N>::base_insert_T_T_T_255_82bd3(
        v,
        __Cr_end_T_50_18a4d::<T, 16, N>(v),
        __Cr_begin_T_42_2cdf5::<T>(container),
        __Cr_end_T_57_b3359::<T>(container),
    );
}

#[inline]
pub unsafe fn vector_append_ZoneVector_Node_ptr_Uses(v: *mut ZoneVector<*mut Node>, container: Node_Uses) {
    ZoneVector::<*mut Node>::insert_const_iterator_a08e(
        v,
        __Cr_end_T_50_197eb::<*mut Node>(v),
        begin_Uses(container),
        end_Uses(container),
    );
}
