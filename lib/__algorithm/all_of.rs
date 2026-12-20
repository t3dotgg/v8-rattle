// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__algorithm/all_of.h

use crate::copies::lib::__algorithm::any_of::__any_of_8fdd;
use crate::lib::__functional::identity::__identity;
use crate::lib::__iterator::wrap_iter::__wrap_iter;
use crate::lib::__type_traits::invoke::__Cr___invoke_Lambda_ref_i8_ref_Lambda_ref_i8_ref_88_bd2cc;
use crate::lib::__vector::vector::vector_JsType;
use crate::lib::string::basic_string;
use crate::src::base::virtual_address_space::IsValidMappingName_Lambda;
#[cfg(feature = "redline")]
use crate::experimental::redline::generators::members::IsIndexName_Lambda;
#[cfg(feature = "unittests")]
use crate::src::compiler::turboshaft::assembler::{EmitProjectionReducer_2ea3, EmitProjectionReducer_c39a};
#[cfg(feature = "unittests")]
use crate::test_::unittests::wasm::simd_cross_compiler_determinism_fuzztest::AllResultsEqual_Lambda;
#[cfg(feature = "unittests")]
use crate::test_::unittests::wasm::streaming_compilation_unittest::GetValidCompiledModuleBytes_Lambda;
#[cfg(feature = "unittests")]
use crate::third_party::re2::src::re2::regexp::Regexp;
#[cfg(feature = "v8")]
use crate::lib::__algorithm::any_of::{
    __Cr___any_of_const_iterator_const_iterator_Lambda_ref___iden_74723,
    __Cr___any_of_const_iterator_const_iterator_Lambda_ref___iden_f2407, __any_of, __any_of___wrap_iter_const_u8_ptr,
};
#[cfg(feature = "v8")]
use crate::lib::__type_traits::invoke::{
    __Cr___invoke_Lambda_ref_MapRef_ref_88_360c7, __Cr___invoke_Lambda_ref_MapRef_ref_88_d3133,
    __Cr___invoke_Lambda_ref_OpIndex_ref_88_7f421, __Cr___invoke_Lambda_ref_u8_ref_88_c59c3,
};
#[cfg(feature = "v8")]
use crate::src::common::simd128::Simd128;
#[cfg(feature = "v8")]
use crate::src::compiler::backend::simd_shuffle::SimdSwizzle_AllInRangeOrTopBitSet_Lambda;
#[cfg(feature = "v8")]
use crate::src::compiler::heap_refs::MapRef;
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::assembler::{EmitProjectionReducer, EmitProjectionReducer_3688};
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::index::OpIndex;
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::machine_optimization_reducer::MachineOptimizationReducer_TryMatchHeapObject_Lambda;
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::memory_optimization_reducer::MemoryOptimizationReducer_9a00;
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::value_numbering_reducer::{
    ValueNumberingReducer_0cb1, ValueNumberingReducer_22df, ValueNumberingReducer_490a, ValueNumberingReducer_5545,
    ValueNumberingReducer_5969, ValueNumberingReducer_6aca, ValueNumberingReducer_6f0a,
};
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::variable_reducer::VariableReducer_44b5;
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::wasm_shuffle_reducer::GetWindows_Lambda;
#[cfg(feature = "v8")]
use crate::src::diagnostics::basic_block_profiler::op_shl_Lambda_286;
#[cfg(feature = "v8")]
use crate::src::heap::cppgc_internal::free_list::{FreeList_Entry, FreeList_IsEmpty_Lambda};
#[cfg(feature = "v8")]
use crate::src::heap::marking_worklist::{ContextWorklistPair, MarkingWorklists_IsEmpty_Lambda};
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_graph_builder::MaglevGraphBuilder;
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_graph_optimizer::MaglevGraphOptimizer;
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_reducer::{
    MaglevReducer_TryFoldTestUndetectable_Lambda, MaglevReducer_TryReduceMapIteratorCreation_Lambda,
};
#[cfg(feature = "v8")]
use crate::src::wasm::wasm_code_manager::WasmCode;
#[cfg(feature = "v8")]
use crate::src::zone::zone_compact_set::ZoneCompactSet_MapRef_const_iterator;
#[cfg(feature = "v8")]
use crate::third_party::inspector_protocol::crdtp::json::JSONEncoder_HandleString8_Lambda;

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __all_of<T: Copy>(
    __first: *const OpIndex,
    __last: *const OpIndex,
    __pred: *mut MachineOptimizationReducer_TryMatchHeapObject_Lambda<T>,
    __proj: *mut __identity,
) -> bool {
    let mut negated_pred = __all_of_Lambda::<*const OpIndex, MachineOptimizationReducer_TryMatchHeapObject_Lambda<T>> {
        __pred,
        _of: std::marker::PhantomData,
    };
    !__any_of::<T>(__first, __last, &raw mut negated_pred, __proj)
}

#[inline]
pub unsafe fn __all_of_b2a9(
    __first: __wrap_iter<*const i8>,
    __last: __wrap_iter<*const i8>,
    __pred: *mut IsValidMappingName_Lambda,
    __proj: __identity,
) -> bool {
    let mut negated_pred = __all_of_b2a9_Lambda { __pred, _of: std::marker::PhantomData };
    !__any_of_8fdd(__first, __last, &raw mut negated_pred, __proj)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __all_of___wrap_iter_const_u8_ptr<T: Copy>(
    __first: __wrap_iter<*const u8>,
    __last: __wrap_iter<*const u8>,
    __pred: *mut JSONEncoder_HandleString8_Lambda<T>,
    __proj: __identity,
) -> bool {
    let mut negated_pred = __all_of_Lambda::<__wrap_iter<*const u8>, JSONEncoder_HandleString8_Lambda<T>> {
        __pred,
        _of: std::marker::PhantomData,
    };
    !__any_of___wrap_iter_const_u8_ptr::<T>(__first, __last, &raw mut negated_pred, __proj)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr___all_of_const_iterator_const_iterator_Lambda_ref___iden_d0b3d<T: Copy>(
    __first: ZoneCompactSet_MapRef_const_iterator,
    __last: ZoneCompactSet_MapRef_const_iterator,
    __pred: *mut MaglevReducer_TryFoldTestUndetectable_Lambda<T>,
    __proj: *mut __identity,
) -> bool {
    let mut negated_pred =
        __all_of_Lambda::<ZoneCompactSet_MapRef_const_iterator, MaglevReducer_TryFoldTestUndetectable_Lambda<T>> {
            __pred,
            _of: std::marker::PhantomData,
        };
    !__Cr___any_of_const_iterator_const_iterator_Lambda_ref___iden_74723::<T>(
        __first,
        __last,
        &raw mut negated_pred,
        __proj,
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr___all_of_const_iterator_const_iterator_Lambda_ref___iden_79e75<T: Copy>(
    __first: ZoneCompactSet_MapRef_const_iterator,
    __last: ZoneCompactSet_MapRef_const_iterator,
    __pred: *mut MaglevReducer_TryReduceMapIteratorCreation_Lambda<T>,
    __proj: *mut __identity,
) -> bool {
    let mut negated_pred =
        __all_of_Lambda::<ZoneCompactSet_MapRef_const_iterator, MaglevReducer_TryReduceMapIteratorCreation_Lambda<T>> {
            __pred,
            _of: std::marker::PhantomData,
        };
    !__Cr___any_of_const_iterator_const_iterator_Lambda_ref___iden_f2407::<T>(
        __first,
        __last,
        &raw mut negated_pred,
        __proj,
    )
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __all_of_Lambda<_Iter, _Pred> {
    pub __pred: *mut _Pred,
    pub _of: std::marker::PhantomData<_Iter>,
}

#[cfg(feature = "v8")]
pub type __all_of_4a0b_Lambda = __all_of_Lambda<
    *const OpIndex,
    MachineOptimizationReducer_TryMatchHeapObject_Lambda<EmitProjectionReducer<ValueNumberingReducer_5969>>,
>;

#[cfg(feature = "v8")]
pub type __all_of_b3ae_Lambda =
    __all_of_Lambda<*const OpIndex, MachineOptimizationReducer_TryMatchHeapObject_Lambda<VariableReducer_44b5>>;

#[cfg(feature = "v8")]
pub type __all_of_e494_Lambda = __all_of_Lambda<__wrap_iter<*const *mut FreeList_Entry>, FreeList_IsEmpty_Lambda>;

#[cfg(feature = "v8")]
pub type __all_of_c18d_Lambda = __all_of_Lambda<
    *const OpIndex,
    MachineOptimizationReducer_TryMatchHeapObject_Lambda<EmitProjectionReducer<ValueNumberingReducer_5545>>,
>;

#[cfg(feature = "unittests")]
pub type __all_of_9121_Lambda =
    __all_of_Lambda<*const OpIndex, MachineOptimizationReducer_TryMatchHeapObject_Lambda<EmitProjectionReducer_c39a>>;

#[cfg(feature = "v8")]
pub type __all_of_0b78_Lambda = __all_of_Lambda<
    *const OpIndex,
    MachineOptimizationReducer_TryMatchHeapObject_Lambda<EmitProjectionReducer<ValueNumberingReducer_6aca>>,
>;

#[cfg(feature = "v8")]
pub type __all_of_7852_Lambda = __all_of_Lambda<__wrap_iter<*const u8>, GetWindows_Lambda>;

#[cfg(feature = "v8")]
pub type __all_of_2680_Lambda = __all_of_Lambda<
    *const OpIndex,
    MachineOptimizationReducer_TryMatchHeapObject_Lambda<EmitProjectionReducer<ValueNumberingReducer_490a>>,
>;

#[cfg(feature = "v8")]
pub type __all_of_d50d_Lambda =
    __all_of_Lambda<__wrap_iter<*const u8>, JSONEncoder_HandleString8_Lambda<vector_JsType>>;

#[cfg(feature = "v8")]
pub type __all_of_const_iterator_5bc8_Lambda = __all_of_Lambda<
    ZoneCompactSet_MapRef_const_iterator,
    MaglevReducer_TryFoldTestUndetectable_Lambda<MaglevGraphBuilder>,
>;

#[cfg(feature = "unittests")]
pub type __all_of_5988_Lambda = __all_of_Lambda<__wrap_iter<*mut *mut WasmCode>, GetValidCompiledModuleBytes_Lambda>;

#[cfg(feature = "unittests")]
pub type __all_of_const_i32_ptr_e180_Lambda = __all_of_Lambda<*const i32, AllResultsEqual_Lambda<i32>>;

#[cfg(feature = "v8")]
pub type __all_of_590e_Lambda =
    __all_of_Lambda<__wrap_iter<*const u8>, JSONEncoder_HandleString8_Lambda<basic_string<i8>>>;

#[cfg(feature = "v8")]
pub type __all_of_const_iterator_b186_Lambda = __all_of_Lambda<
    ZoneCompactSet_MapRef_const_iterator,
    MaglevReducer_TryReduceMapIteratorCreation_Lambda<MaglevGraphBuilder>,
>;

#[cfg(feature = "v8")]
pub type __all_of_6fb8_Lambda = __all_of_Lambda<__wrap_iter<*const u32>, op_shl_Lambda_286>;

#[cfg(feature = "unittests")]
pub type __all_of_5414_Lambda =
    __all_of_Lambda<*const OpIndex, MachineOptimizationReducer_TryMatchHeapObject_Lambda<EmitProjectionReducer_2ea3>>;

#[cfg(feature = "redline")]
pub type __all_of_4965_Lambda = __all_of_Lambda<__wrap_iter<*const i8>, IsIndexName_Lambda>;

#[cfg(feature = "v8")]
pub type __all_of_3e0a_Lambda =
    __all_of_Lambda<__wrap_iter<*const ContextWorklistPair>, MarkingWorklists_IsEmpty_Lambda>;

#[cfg(feature = "v8")]
pub type __all_of_const_iterator_5170_Lambda = __all_of_Lambda<
    ZoneCompactSet_MapRef_const_iterator,
    MaglevReducer_TryFoldTestUndetectable_Lambda<MaglevGraphOptimizer>,
>;

#[cfg(feature = "v8")]
pub type __all_of_6cd4_Lambda = __all_of_Lambda<
    *const OpIndex,
    MachineOptimizationReducer_TryMatchHeapObject_Lambda<EmitProjectionReducer<ValueNumberingReducer_6f0a>>,
>;

#[cfg(feature = "v8")]
pub type __all_of_3ba2_Lambda =
    __all_of_Lambda<*const OpIndex, MachineOptimizationReducer_TryMatchHeapObject_Lambda<EmitProjectionReducer_3688>>;

#[cfg(feature = "v8")]
pub type __all_of_58c5_Lambda = __all_of_Lambda<
    *const OpIndex,
    MachineOptimizationReducer_TryMatchHeapObject_Lambda<MemoryOptimizationReducer_9a00>,
>;

#[cfg(feature = "v8")]
pub type __all_of_const_iterator_4895_Lambda = __all_of_Lambda<
    ZoneCompactSet_MapRef_const_iterator,
    MaglevReducer_TryReduceMapIteratorCreation_Lambda<MaglevGraphOptimizer>,
>;

pub type __all_of_b2a9_Lambda = __all_of_Lambda<__wrap_iter<*const i8>, IsValidMappingName_Lambda>;

#[cfg(feature = "v8")]
pub type __all_of_6e47_Lambda = __all_of_Lambda<
    *const OpIndex,
    MachineOptimizationReducer_TryMatchHeapObject_Lambda<EmitProjectionReducer<ValueNumberingReducer_22df>>,
>;

#[cfg(feature = "v8")]
pub type __all_of_7e2e_Lambda = __all_of_Lambda<__wrap_iter<*mut u8>, SimdSwizzle_AllInRangeOrTopBitSet_Lambda>;

#[cfg(feature = "v8")]
pub type __all_of_348a_Lambda = __all_of_Lambda<
    *const OpIndex,
    MachineOptimizationReducer_TryMatchHeapObject_Lambda<EmitProjectionReducer<ValueNumberingReducer_0cb1>>,
>;

#[cfg(feature = "unittests")]
pub type __all_of_f1f7_Lambda = __all_of_Lambda<*const Simd128, AllResultsEqual_Lambda<Simd128>>;

#[cfg(feature = "unittests")]
pub type __all_of_Regexp_ptr_ptr_6527_Lambda =
    __all_of_Lambda<*mut *mut Regexp, Option<unsafe fn(*mut Regexp) -> bool>>;

#[cfg(feature = "v8")]
impl<T: Copy> __all_of_Lambda<*const OpIndex, MachineOptimizationReducer_TryMatchHeapObject_Lambda<T>> {
    #[inline]
    pub unsafe fn __Cr_call_OpIndex_ref_const_85dc3(this: *const Self, __arg: OpIndex) -> bool {
        !__Cr___invoke_Lambda_ref_OpIndex_ref_88_7f421::<T>((*this).__pred, __arg)
    }
}

impl __all_of_b2a9_Lambda {
    #[inline]
    pub unsafe fn __Cr_call_i8_ref_const_8425f(this: *const Self, __arg: i8) -> bool {
        !__Cr___invoke_Lambda_ref_i8_ref_Lambda_ref_i8_ref_88_bd2cc((*this).__pred, __arg)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy> __all_of_Lambda<__wrap_iter<*const u8>, JSONEncoder_HandleString8_Lambda<T>> {
    #[inline]
    pub unsafe fn __Cr_call_u8_ref_const_0dfd1(this: *const Self, __arg: u8) -> bool {
        !__Cr___invoke_Lambda_ref_u8_ref_88_c59c3::<T>((*this).__pred, __arg)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy> __all_of_Lambda<ZoneCompactSet_MapRef_const_iterator, MaglevReducer_TryFoldTestUndetectable_Lambda<T>> {
    #[inline]
    pub unsafe fn __Cr_call_MapRef_ref_const_71ad7(this: *const Self, __arg: MapRef) -> bool {
        !__Cr___invoke_Lambda_ref_MapRef_ref_88_d3133::<T>((*this).__pred, __arg)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy>
    __all_of_Lambda<ZoneCompactSet_MapRef_const_iterator, MaglevReducer_TryReduceMapIteratorCreation_Lambda<T>>
{
    #[inline]
    pub unsafe fn __Cr_call_MapRef_ref_const_f6a85(this: *const Self, __arg: MapRef) -> bool {
        !__Cr___invoke_Lambda_ref_MapRef_ref_88_360c7::<T>((*this).__pred, __arg)
    }
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn all_of<T: Copy>(
    __first: *const OpIndex,
    __last: *const OpIndex,
    mut __pred: MachineOptimizationReducer_TryMatchHeapObject_Lambda<T>,
) -> bool {
    let mut proj = rt::room!(__identity);
    __all_of::<T>(__first, __last, &raw mut __pred, &raw mut proj)
}

#[inline]
pub unsafe fn all_of___wrap_iter_const_i8_ptr_Lambda(
    __first: __wrap_iter<*const i8>,
    __last: __wrap_iter<*const i8>,
    mut __pred: IsValidMappingName_Lambda,
) -> bool {
    let proj = rt::room!(__identity);
    __all_of_b2a9(__first, __last, &raw mut __pred, proj)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn all_of___wrap_iter_const_u8_ptr<T: Copy>(
    __first: __wrap_iter<*const u8>,
    __last: __wrap_iter<*const u8>,
    mut __pred: JSONEncoder_HandleString8_Lambda<T>,
) -> bool {
    let proj = rt::room!(__identity);
    __all_of___wrap_iter_const_u8_ptr::<T>(__first, __last, &raw mut __pred, proj)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr_all_of_const_iterator_const_iterator_Lambda_39_01b25<T: Copy>(
    __first: ZoneCompactSet_MapRef_const_iterator,
    __last: ZoneCompactSet_MapRef_const_iterator,
    mut __pred: MaglevReducer_TryFoldTestUndetectable_Lambda<T>,
) -> bool {
    let mut proj = rt::room!(__identity);
    __Cr___all_of_const_iterator_const_iterator_Lambda_ref___iden_d0b3d::<T>(
        __first,
        __last,
        &raw mut __pred,
        &raw mut proj,
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr_all_of_const_iterator_const_iterator_Lambda_39_90def<T: Copy>(
    __first: ZoneCompactSet_MapRef_const_iterator,
    __last: ZoneCompactSet_MapRef_const_iterator,
    mut __pred: MaglevReducer_TryReduceMapIteratorCreation_Lambda<T>,
) -> bool {
    let mut proj = rt::room!(__identity);
    __Cr___all_of_const_iterator_const_iterator_Lambda_ref___iden_79e75::<T>(
        __first,
        __last,
        &raw mut __pred,
        &raw mut proj,
    )
}
