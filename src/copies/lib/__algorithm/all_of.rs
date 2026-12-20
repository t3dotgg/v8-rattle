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

use crate::lib::__algorithm::all_of::{
    __all_of_3e0a_Lambda, __all_of_6fb8_Lambda, __all_of_7852_Lambda, __all_of_7e2e_Lambda, __all_of_Lambda,
    __all_of_e494_Lambda,
};
use crate::lib::__algorithm::any_of::{
    __any_of_1824, __any_of_1e0c, __any_of_4051, __any_of_4eeb, __any_of_5245, __any_of_5892, __any_of_5f91,
    __any_of_62dc, __any_of_67ea, __any_of_b124, __any_of_const_bool_ptr_2f0c, __any_of_const_iterator_23c8,
    __any_of_const_iterator_3bc4, __any_of_const_iterator_4f74, __any_of_const_iterator_b641,
    __any_of_const_iterator_de83, __any_of_const_u8_ptr_a65d, __any_of_const_u8_ptr_ae76,
    __any_of_const_usize_ptr_83a7, __any_of_dd1e, __any_of_dd60, __any_of_u32_ptr_u32_ptr_92c7,
    __any_of_u32_ptr_u32_ptr_b868, __any_of_u32_ptr_u32_ptr_c448, __any_of_usize_ptr_91a6,
};
use crate::lib::__functional::identity::__identity;
use crate::lib::__iterator::wrap_iter::__wrap_iter;
use crate::lib::__tree::__tree_const_iterator_u8_7503;
use crate::src::base::container_utils::{
    all_equal_Uses_Node_ptr_Lambda, all_equal_Vector_const_OpIndex_Lambda, all_of_Vector_const_bool_Lambda,
};
use crate::src::compiler::backend::simd_shuffle::SimdSwizzle_AllInRangeOrTopBitSet_Lambda;
use crate::src::compiler::backend::x64::code_generator_x64::SetupSimd256ImmediateInRegister_Lambda;
use crate::src::compiler::backend::x64::instruction_selector_x64::{
    InstructionSelector_VisitS256Const_Lambda_1226, InstructionSelector_VisitS256Const_Lambda_1231,
};
use crate::src::compiler::graph_assembler::{
    ArrayBufferViewAccessBuilder_TryComputeStaticElementShift_Lambda,
    ArrayBufferViewAccessBuilder_TryComputeStaticElementSize_Lambda,
    ArrayBufferViewAccessBuilder_maybe_rab_gsab_Lambda,
};
use crate::src::compiler::heap_refs::MapRef;
use crate::src::compiler::js_call_reducer::IteratingArrayBuiltinHelper_ctor_Lambda;
use crate::src::compiler::map_inference::{
    MapInference_AllOfInstanceTypesUnsafe_Lambda, MapInference_RelyOnMapsHelper_Lambda,
};
use crate::src::compiler::node::{Node, Node_Uses_const_iterator};
use crate::src::compiler::turboshaft::index::OpIndex;
use crate::src::compiler::turboshaft::wasm_shuffle_reducer::GetWindows_Lambda;
use crate::src::copies::lib::__functional::operations::logical_not_usize;
use crate::src::copies::lib::__type_traits::invoke::{
    __Cr___invoke_Lambda_ref_ElementsKind_ref_Lambda_ref_ElementsKind_ref_88_0d6cc,
    __Cr___invoke_Lambda_ref_ElementsKind_ref_Lambda_ref_ElementsKind_ref_88_aa9a2,
    __Cr___invoke_Lambda_ref_ElementsKind_ref_Lambda_ref_ElementsKind_ref_88_c5b3a,
    __Cr___invoke_Lambda_ref_Entry_ptr_ref_Lambda_ref_Entry_ptr_ref_88_6531c,
    __Cr___invoke_Lambda_ref_MapRef_Lambda_ref_MapRef_ref_88_0c572,
    __Cr___invoke_Lambda_ref_MapRef_Lambda_ref_MapRef_ref_88_a845b,
    __Cr___invoke_Lambda_ref_MapRef_Lambda_ref_MapRef_ref_88_e1e07,
    __Cr___invoke_Lambda_ref_MapRef_Lambda_ref_MapRef_ref_88_e4599,
    __Cr___invoke_Lambda_ref_Node_ptr_Lambda_ref_Node_ptr_ref_88_ca92c,
    __Cr___invoke_Lambda_ref_OpIndex_ref_Lambda_ref_OpIndex_ref_88_bf6ef,
    __Cr___invoke_Lambda_ref_ValueType_ref_Lambda_ref_ValueType_ref_88_1e39c,
    __Cr___invoke_Lambda_ref_ValueType_ref_Lambda_ref_ValueType_ref_88_9b78a,
    __Cr___invoke_Lambda_ref_ValueType_ref_Lambda_ref_ValueType_ref_88_ee313,
    __Cr___invoke_Lambda_ref_bool_ref_Lambda_ref_bool_ref_88_c8913,
    __Cr___invoke_Lambda_ref_u32_ref_Lambda_ref_u32_ref_88_5a5a6,
    __Cr___invoke_Lambda_ref_u32_ref_Lambda_ref_u32_ref_88_81fba,
    __Cr___invoke_Lambda_ref_u32_ref_Lambda_ref_u32_ref_88_9b0ab,
    __Cr___invoke_Lambda_ref_u32_ref_Lambda_ref_u32_ref_88_aa0b2,
    __Cr___invoke_Lambda_ref_u8_ref_Lambda_ref_u8_ref_88_5213c,
    __Cr___invoke_Lambda_ref_u8_ref_Lambda_ref_u8_ref_88_57d11,
    __Cr___invoke_Lambda_ref_u8_ref_Lambda_ref_u8_ref_88_68c4a,
    __Cr___invoke_Lambda_ref_u8_ref_Lambda_ref_u8_ref_88_9bdf1,
    __Cr___invoke_Lambda_ref_usize_ref_Lambda_ref_usize_ref_88_9d11f, __invoke_Lambda_ref_74ec,
    __invoke_logical_not_usize_ref_usize_ref,
};
use crate::src::diagnostics::basic_block_profiler::op_shl_Lambda_286;
use crate::src::heap::cppgc_internal::free_list::{FreeList_Entry, FreeList_IsEmpty_Lambda};
use crate::src::heap::marking_worklist::{ContextWorklistPair, MarkingWorklists_IsEmpty_Lambda};
use crate::src::maglev::maglev_graph_builder::AllOfInstanceTypesUnsafe_Lambda;
use crate::src::objects::elements_kind::ElementsKind;
use crate::src::utils::sparse_bit_vector::SparseBitVector_Segment_empty_Lambda;
use crate::src::wasm::baseline::liftoff_compiler::{
    LiftoffCompiler_S128Const_Lambda_6114, LiftoffCompiler_S128Const_Lambda_6116,
};
use crate::src::wasm::fuzzing::random_module_generation::{
    BodyGen_GenerateRef_Lambda, BodyGen_new_object_Lambda, GenerateStructNewInitExpr_Lambda,
};
use crate::src::wasm::value_type::ValueType;
use crate::src::zone::zone_compact_set::ZoneCompactSet_MapRef_const_iterator;

#[inline]
pub unsafe fn __all_of_const_bool_ptr_cca4(
    __first: *const bool,
    __last: *const bool,
    __pred: *mut all_of_Vector_const_bool_Lambda,
    __proj: __identity,
) -> bool {
    let mut negated_pred =
        __all_of_Lambda::<*const bool, all_of_Vector_const_bool_Lambda> { __pred, _of: std::marker::PhantomData };
    !__any_of_const_bool_ptr_2f0c(__first, __last, &raw mut negated_pred, __proj)
}

#[inline]
pub unsafe fn __all_of_const_u8_ptr_35f3(
    __first: *const u8,
    __last: *const u8,
    __pred: *mut LiftoffCompiler_S128Const_Lambda_6114,
    __proj: __identity,
) -> bool {
    let mut negated_pred =
        __all_of_Lambda::<*const u8, LiftoffCompiler_S128Const_Lambda_6114> { __pred, _of: std::marker::PhantomData };
    !__any_of_const_u8_ptr_a65d(__first, __last, &raw mut negated_pred, __proj)
}

#[inline]
pub unsafe fn __all_of_const_u8_ptr_54e0(
    __first: *const u8,
    __last: *const u8,
    __pred: *mut LiftoffCompiler_S128Const_Lambda_6116,
    __proj: __identity,
) -> bool {
    let mut negated_pred =
        __all_of_Lambda::<*const u8, LiftoffCompiler_S128Const_Lambda_6116> { __pred, _of: std::marker::PhantomData };
    !__any_of_const_u8_ptr_ae76(__first, __last, &raw mut negated_pred, __proj)
}

#[inline]
pub unsafe fn __all_of_const_usize_ptr_c07f(
    __first: *const usize,
    __last: *const usize,
    __pred: *mut SparseBitVector_Segment_empty_Lambda,
    __proj: __identity,
) -> bool {
    let mut negated_pred =
        __all_of_Lambda::<*const usize, SparseBitVector_Segment_empty_Lambda> { __pred, _of: std::marker::PhantomData };
    !__any_of_const_usize_ptr_83a7(__first, __last, &raw mut negated_pred, __proj)
}

#[inline]
pub unsafe fn __all_of_818a(
    __first: *const OpIndex,
    __last: *const OpIndex,
    __pred: *mut all_equal_Vector_const_OpIndex_Lambda,
    __proj: __identity,
) -> bool {
    let mut negated_pred = __all_of_Lambda::<*const OpIndex, all_equal_Vector_const_OpIndex_Lambda> {
        __pred,
        _of: std::marker::PhantomData,
    };
    !__any_of_b124(__first, __last, &raw mut negated_pred, __proj)
}

#[inline]
pub unsafe fn __all_of_7bf2(
    __first: *const ValueType,
    __last: *const ValueType,
    __pred: *mut BodyGen_new_object_Lambda,
    __proj: __identity,
) -> bool {
    let mut negated_pred =
        __all_of_Lambda::<*const ValueType, BodyGen_new_object_Lambda> { __pred, _of: std::marker::PhantomData };
    !__any_of_4051(__first, __last, &raw mut negated_pred, __proj)
}

#[inline]
pub unsafe fn __all_of_0405(
    __first: *const ValueType,
    __last: *const ValueType,
    __pred: *mut BodyGen_GenerateRef_Lambda,
    __proj: __identity,
) -> bool {
    let mut negated_pred =
        __all_of_Lambda::<*const ValueType, BodyGen_GenerateRef_Lambda> { __pred, _of: std::marker::PhantomData };
    !__any_of_1e0c(__first, __last, &raw mut negated_pred, __proj)
}

#[inline]
pub unsafe fn __all_of_8dff(
    __first: *const ValueType,
    __last: *const ValueType,
    __pred: *mut GenerateStructNewInitExpr_Lambda,
    __proj: __identity,
) -> bool {
    let mut negated_pred =
        __all_of_Lambda::<*const ValueType, GenerateStructNewInitExpr_Lambda> { __pred, _of: std::marker::PhantomData };
    !__any_of_4eeb(__first, __last, &raw mut negated_pred, __proj)
}

#[inline]
pub unsafe fn __all_of_e240(
    __first: __tree_const_iterator_u8_7503,
    __last: __tree_const_iterator_u8_7503,
    __pred: *mut ArrayBufferViewAccessBuilder_maybe_rab_gsab_Lambda,
    __proj: __identity,
) -> bool {
    let mut negated_pred =
        __all_of_Lambda::<__tree_const_iterator_u8_7503, ArrayBufferViewAccessBuilder_maybe_rab_gsab_Lambda> {
            __pred,
            _of: std::marker::PhantomData,
        };
    !__any_of_5f91(__first, __last, &raw mut negated_pred, __proj)
}

#[inline]
pub unsafe fn __all_of_4947(
    __first: __tree_const_iterator_u8_7503,
    __last: __tree_const_iterator_u8_7503,
    __pred: *mut ArrayBufferViewAccessBuilder_TryComputeStaticElementShift_Lambda,
    __proj: __identity,
) -> bool {
    let mut negated_pred = __all_of_Lambda::<
        __tree_const_iterator_u8_7503,
        ArrayBufferViewAccessBuilder_TryComputeStaticElementShift_Lambda,
    > {
        __pred,
        _of: std::marker::PhantomData,
    };
    !__any_of_dd1e(__first, __last, &raw mut negated_pred, __proj)
}

#[inline]
pub unsafe fn __all_of_0409(
    __first: __tree_const_iterator_u8_7503,
    __last: __tree_const_iterator_u8_7503,
    __pred: *mut ArrayBufferViewAccessBuilder_TryComputeStaticElementSize_Lambda,
    __proj: __identity,
) -> bool {
    let mut negated_pred = __all_of_Lambda::<
        __tree_const_iterator_u8_7503,
        ArrayBufferViewAccessBuilder_TryComputeStaticElementSize_Lambda,
    > {
        __pred,
        _of: std::marker::PhantomData,
    };
    !__any_of_62dc(__first, __last, &raw mut negated_pred, __proj)
}

#[inline]
pub unsafe fn __all_of_7852(
    __first: __wrap_iter<*const u8>,
    __last: __wrap_iter<*const u8>,
    __pred: *mut GetWindows_Lambda,
    __proj: __identity,
) -> bool {
    let mut negated_pred = __all_of_7852_Lambda { __pred, _of: std::marker::PhantomData };
    !__any_of_1824(__first, __last, &raw mut negated_pred, __proj)
}

#[inline]
pub unsafe fn __all_of_6fb8(
    __first: __wrap_iter<*const u32>,
    __last: __wrap_iter<*const u32>,
    __pred: *mut op_shl_Lambda_286,
    __proj: __identity,
) -> bool {
    let mut negated_pred = __all_of_6fb8_Lambda { __pred, _of: std::marker::PhantomData };
    !__any_of_5892(__first, __last, &raw mut negated_pred, __proj)
}

#[inline]
pub unsafe fn __all_of_3e0a(
    __first: __wrap_iter<*const ContextWorklistPair>,
    __last: __wrap_iter<*const ContextWorklistPair>,
    __pred: *mut MarkingWorklists_IsEmpty_Lambda,
    __proj: *mut __identity,
) -> bool {
    let mut negated_pred = __all_of_3e0a_Lambda { __pred, _of: std::marker::PhantomData };
    !__any_of_67ea(__first, __last, &raw mut negated_pred, __proj)
}

#[inline]
pub unsafe fn __all_of_e494(
    __first: __wrap_iter<*const *mut FreeList_Entry>,
    __last: __wrap_iter<*const *mut FreeList_Entry>,
    __pred: *mut FreeList_IsEmpty_Lambda,
    __proj: __identity,
) -> bool {
    let mut negated_pred = __all_of_e494_Lambda { __pred, _of: std::marker::PhantomData };
    !__any_of_5245(__first, __last, &raw mut negated_pred, __proj)
}

#[inline]
pub unsafe fn __all_of_7e2e(
    __first: __wrap_iter<*mut u8>,
    __last: __wrap_iter<*mut u8>,
    __pred: *mut SimdSwizzle_AllInRangeOrTopBitSet_Lambda,
    __proj: __identity,
) -> bool {
    let mut negated_pred = __all_of_7e2e_Lambda { __pred, _of: std::marker::PhantomData };
    !__any_of_dd60(__first, __last, &raw mut negated_pred, __proj)
}

#[inline]
pub unsafe fn __all_of_u32_ptr_u32_ptr_81b5(
    __first: *mut u32,
    __last: *mut u32,
    __pred: *mut SetupSimd256ImmediateInRegister_Lambda,
    __proj: __identity,
) -> bool {
    let mut negated_pred =
        __all_of_Lambda::<*mut u32, SetupSimd256ImmediateInRegister_Lambda> { __pred, _of: std::marker::PhantomData };
    !__any_of_u32_ptr_u32_ptr_c448(__first, __last, &raw mut negated_pred, __proj)
}

#[inline]
pub unsafe fn __all_of_u32_ptr_u32_ptr_1c1a(
    __first: *mut u32,
    __last: *mut u32,
    __pred: *mut InstructionSelector_VisitS256Const_Lambda_1226,
    __proj: __identity,
) -> bool {
    let mut negated_pred = __all_of_Lambda::<*mut u32, InstructionSelector_VisitS256Const_Lambda_1226> {
        __pred,
        _of: std::marker::PhantomData,
    };
    !__any_of_u32_ptr_u32_ptr_92c7(__first, __last, &raw mut negated_pred, __proj)
}

#[inline]
pub unsafe fn __all_of_u32_ptr_u32_ptr_8956(
    __first: *mut u32,
    __last: *mut u32,
    __pred: *mut InstructionSelector_VisitS256Const_Lambda_1231,
    __proj: __identity,
) -> bool {
    let mut negated_pred = __all_of_Lambda::<*mut u32, InstructionSelector_VisitS256Const_Lambda_1231> {
        __pred,
        _of: std::marker::PhantomData,
    };
    !__any_of_u32_ptr_u32_ptr_b868(__first, __last, &raw mut negated_pred, __proj)
}

#[inline]
pub unsafe fn __all_of_usize_ptr_a582(
    __first: *mut usize,
    __last: *mut usize,
    __pred: *mut logical_not_usize,
    __proj: __identity,
) -> bool {
    let mut negated_pred = __all_of_Lambda::<*mut usize, logical_not_usize> { __pred, _of: std::marker::PhantomData };
    !__any_of_usize_ptr_91a6(__first, __last, &raw mut negated_pred, __proj)
}

#[inline]
pub unsafe fn __all_of_const_iterator_45c4(
    __first: ZoneCompactSet_MapRef_const_iterator,
    __last: ZoneCompactSet_MapRef_const_iterator,
    __pred: *mut IteratingArrayBuiltinHelper_ctor_Lambda,
    __proj: *mut __identity,
) -> bool {
    let mut negated_pred =
        __all_of_Lambda::<ZoneCompactSet_MapRef_const_iterator, IteratingArrayBuiltinHelper_ctor_Lambda> {
            __pred,
            _of: std::marker::PhantomData,
        };
    !__any_of_const_iterator_b641(__first, __last, &raw mut negated_pred, __proj)
}

#[inline]
pub unsafe fn __all_of_const_iterator_467f(
    __first: ZoneCompactSet_MapRef_const_iterator,
    __last: ZoneCompactSet_MapRef_const_iterator,
    __pred: *mut MapInference_RelyOnMapsHelper_Lambda,
    __proj: *mut __identity,
) -> bool {
    let mut negated_pred =
        __all_of_Lambda::<ZoneCompactSet_MapRef_const_iterator, MapInference_RelyOnMapsHelper_Lambda> {
            __pred,
            _of: std::marker::PhantomData,
        };
    !__any_of_const_iterator_23c8(__first, __last, &raw mut negated_pred, __proj)
}

#[inline]
pub unsafe fn __all_of_const_iterator_2549(
    __first: ZoneCompactSet_MapRef_const_iterator,
    __last: ZoneCompactSet_MapRef_const_iterator,
    __pred: *mut MapInference_AllOfInstanceTypesUnsafe_Lambda,
    __proj: *mut __identity,
) -> bool {
    let mut negated_pred =
        __all_of_Lambda::<ZoneCompactSet_MapRef_const_iterator, MapInference_AllOfInstanceTypesUnsafe_Lambda> {
            __pred,
            _of: std::marker::PhantomData,
        };
    !__any_of_const_iterator_3bc4(__first, __last, &raw mut negated_pred, __proj)
}

#[inline]
pub unsafe fn __all_of_const_iterator_afa3(
    __first: ZoneCompactSet_MapRef_const_iterator,
    __last: ZoneCompactSet_MapRef_const_iterator,
    __pred: *mut AllOfInstanceTypesUnsafe_Lambda,
    __proj: *mut __identity,
) -> bool {
    let mut negated_pred = __all_of_Lambda::<ZoneCompactSet_MapRef_const_iterator, AllOfInstanceTypesUnsafe_Lambda> {
        __pred,
        _of: std::marker::PhantomData,
    };
    !__any_of_const_iterator_de83(__first, __last, &raw mut negated_pred, __proj)
}

#[inline]
pub unsafe fn __all_of_const_iterator_0c21(
    __first: Node_Uses_const_iterator,
    __last: Node_Uses_const_iterator,
    __pred: *mut all_equal_Uses_Node_ptr_Lambda,
    __proj: __identity,
) -> bool {
    let mut negated_pred = __all_of_Lambda::<Node_Uses_const_iterator, all_equal_Uses_Node_ptr_Lambda> {
        __pred,
        _of: std::marker::PhantomData,
    };
    !__any_of_const_iterator_4f74(__first, __last, &raw mut negated_pred, __proj)
}

impl __all_of_Lambda<*const bool, all_of_Vector_const_bool_Lambda> {
    #[inline]
    pub unsafe fn call_bool_ref(this: *const Self, __arg: bool) -> bool {
        !__Cr___invoke_Lambda_ref_bool_ref_Lambda_ref_bool_ref_88_c8913((*this).__pred, __arg)
    }
}

impl __all_of_Lambda<*const u8, LiftoffCompiler_S128Const_Lambda_6114> {
    #[inline]
    pub unsafe fn __Cr_call_u8_ref_const_d16dd(this: *const Self, __arg: u8) -> bool {
        !__Cr___invoke_Lambda_ref_u8_ref_Lambda_ref_u8_ref_88_57d11((*this).__pred, __arg)
    }
}

impl __all_of_Lambda<*const u8, LiftoffCompiler_S128Const_Lambda_6116> {
    #[inline]
    pub unsafe fn __Cr_call_u8_ref_const_95c75(this: *const Self, __arg: u8) -> bool {
        !__Cr___invoke_Lambda_ref_u8_ref_Lambda_ref_u8_ref_88_9bdf1((*this).__pred, __arg)
    }
}

impl __all_of_Lambda<*const usize, SparseBitVector_Segment_empty_Lambda> {
    #[inline]
    pub unsafe fn __Cr_call_usize_ref_const_1dd19(this: *const Self, __arg: usize) -> bool {
        !__Cr___invoke_Lambda_ref_usize_ref_Lambda_ref_usize_ref_88_9d11f((*this).__pred, __arg)
    }
}

impl __all_of_Lambda<*const OpIndex, all_equal_Vector_const_OpIndex_Lambda> {
    #[inline]
    pub unsafe fn __Cr_call_OpIndex_ref_const_a2ed3(this: *const Self, __arg: OpIndex) -> bool {
        !__Cr___invoke_Lambda_ref_OpIndex_ref_Lambda_ref_OpIndex_ref_88_bf6ef((*this).__pred, __arg)
    }
}

impl __all_of_Lambda<*const ValueType, BodyGen_new_object_Lambda> {
    #[inline]
    pub unsafe fn __Cr_call_ValueType_ref_const_37d69(this: *const Self, __arg: ValueType) -> bool {
        !__Cr___invoke_Lambda_ref_ValueType_ref_Lambda_ref_ValueType_ref_88_9b78a((*this).__pred, __arg)
    }
}

impl __all_of_Lambda<*const ValueType, BodyGen_GenerateRef_Lambda> {
    #[inline]
    pub unsafe fn __Cr_call_ValueType_ref_const_11949(this: *const Self, __arg: ValueType) -> bool {
        !__Cr___invoke_Lambda_ref_ValueType_ref_Lambda_ref_ValueType_ref_88_1e39c((*this).__pred, __arg)
    }
}

impl __all_of_Lambda<*const ValueType, GenerateStructNewInitExpr_Lambda> {
    #[inline]
    pub unsafe fn __Cr_call_ValueType_ref_const_9a47e(this: *const Self, __arg: ValueType) -> bool {
        !__Cr___invoke_Lambda_ref_ValueType_ref_Lambda_ref_ValueType_ref_88_ee313((*this).__pred, __arg)
    }
}

impl __all_of_Lambda<__tree_const_iterator_u8_7503, ArrayBufferViewAccessBuilder_maybe_rab_gsab_Lambda> {
    #[inline]
    pub unsafe fn __Cr_call_ElementsKind_ref_const_eddd7(this: *const Self, __arg: ElementsKind) -> bool {
        !__Cr___invoke_Lambda_ref_ElementsKind_ref_Lambda_ref_ElementsKind_ref_88_c5b3a((*this).__pred, __arg)
    }
}

impl __all_of_Lambda<__tree_const_iterator_u8_7503, ArrayBufferViewAccessBuilder_TryComputeStaticElementShift_Lambda> {
    #[inline]
    pub unsafe fn __Cr_call_ElementsKind_ref_const_81c3b(this: *const Self, __arg: ElementsKind) -> bool {
        !__Cr___invoke_Lambda_ref_ElementsKind_ref_Lambda_ref_ElementsKind_ref_88_aa9a2((*this).__pred, __arg)
    }
}

impl __all_of_Lambda<__tree_const_iterator_u8_7503, ArrayBufferViewAccessBuilder_TryComputeStaticElementSize_Lambda> {
    #[inline]
    pub unsafe fn __Cr_call_ElementsKind_ref_const_e3509(this: *const Self, __arg: ElementsKind) -> bool {
        !__Cr___invoke_Lambda_ref_ElementsKind_ref_Lambda_ref_ElementsKind_ref_88_0d6cc((*this).__pred, __arg)
    }
}

impl __all_of_7852_Lambda {
    #[inline]
    pub unsafe fn __Cr_call_u8_ref_const_83854(this: *const Self, __arg: u8) -> bool {
        !__Cr___invoke_Lambda_ref_u8_ref_Lambda_ref_u8_ref_88_5213c((*this).__pred, __arg)
    }
}

impl __all_of_6fb8_Lambda {
    #[inline]
    pub unsafe fn __Cr_call_u32_ref_const_f2561(this: *const Self, __arg: u32) -> bool {
        !__Cr___invoke_Lambda_ref_u32_ref_Lambda_ref_u32_ref_88_9b0ab((*this).__pred, __arg)
    }
}

impl __all_of_3e0a_Lambda {
    #[inline]
    pub unsafe fn call_ContextWorklistPair_ref(this: *const Self, __arg: ContextWorklistPair) -> bool {
        !__invoke_Lambda_ref_74ec((*this).__pred, __arg)
    }
}

impl __all_of_e494_Lambda {
    #[inline]
    pub unsafe fn call_Entry_ptr_ref(this: *const Self, __arg: *mut FreeList_Entry) -> bool {
        !__Cr___invoke_Lambda_ref_Entry_ptr_ref_Lambda_ref_Entry_ptr_ref_88_6531c((*this).__pred, __arg)
    }
}

impl __all_of_7e2e_Lambda {
    #[inline]
    pub unsafe fn __Cr_call_u8_ref_const_e408f(this: *const Self, __arg: u8) -> bool {
        !__Cr___invoke_Lambda_ref_u8_ref_Lambda_ref_u8_ref_88_68c4a((*this).__pred, __arg)
    }
}

impl __all_of_Lambda<*mut u32, SetupSimd256ImmediateInRegister_Lambda> {
    #[inline]
    pub unsafe fn __Cr_call_u32_ref_const_95449(this: *const Self, __arg: u32) -> bool {
        !__Cr___invoke_Lambda_ref_u32_ref_Lambda_ref_u32_ref_88_aa0b2((*this).__pred, __arg)
    }
}

impl __all_of_Lambda<*mut u32, InstructionSelector_VisitS256Const_Lambda_1226> {
    #[inline]
    pub unsafe fn __Cr_call_u32_ref_const_96273(this: *const Self, __arg: u32) -> bool {
        !__Cr___invoke_Lambda_ref_u32_ref_Lambda_ref_u32_ref_88_81fba((*this).__pred, __arg)
    }
}

impl __all_of_Lambda<*mut u32, InstructionSelector_VisitS256Const_Lambda_1231> {
    #[inline]
    pub unsafe fn __Cr_call_u32_ref_const_b3bbd(this: *const Self, __arg: u32) -> bool {
        !__Cr___invoke_Lambda_ref_u32_ref_Lambda_ref_u32_ref_88_5a5a6((*this).__pred, __arg)
    }
}

impl __all_of_Lambda<*mut usize, logical_not_usize> {
    #[inline]
    pub unsafe fn __Cr_call_usize_ref_const_f8358(this: *const Self, __arg: usize) -> bool {
        !__invoke_logical_not_usize_ref_usize_ref(*(*this).__pred, __arg)
    }
}

impl __all_of_Lambda<ZoneCompactSet_MapRef_const_iterator, IteratingArrayBuiltinHelper_ctor_Lambda> {
    #[inline]
    pub unsafe fn __Cr_call_MapRef_ref_const_b6032(this: *const Self, __arg: MapRef) -> bool {
        !__Cr___invoke_Lambda_ref_MapRef_Lambda_ref_MapRef_ref_88_0c572((*this).__pred, __arg)
    }
}

impl __all_of_Lambda<ZoneCompactSet_MapRef_const_iterator, MapInference_RelyOnMapsHelper_Lambda> {
    #[inline]
    pub unsafe fn __Cr_call_MapRef_ref_const_b6286(this: *const Self, __arg: MapRef) -> bool {
        !__Cr___invoke_Lambda_ref_MapRef_Lambda_ref_MapRef_ref_88_e1e07((*this).__pred, __arg)
    }
}

impl __all_of_Lambda<ZoneCompactSet_MapRef_const_iterator, MapInference_AllOfInstanceTypesUnsafe_Lambda> {
    #[inline]
    pub unsafe fn __Cr_call_MapRef_ref_const_2306d(this: *const Self, __arg: MapRef) -> bool {
        !__Cr___invoke_Lambda_ref_MapRef_Lambda_ref_MapRef_ref_88_a845b((*this).__pred, __arg)
    }
}

impl __all_of_Lambda<ZoneCompactSet_MapRef_const_iterator, AllOfInstanceTypesUnsafe_Lambda> {
    #[inline]
    pub unsafe fn __Cr_call_MapRef_ref_const_ab7ec(this: *const Self, __arg: MapRef) -> bool {
        !__Cr___invoke_Lambda_ref_MapRef_Lambda_ref_MapRef_ref_88_e4599((*this).__pred, __arg)
    }
}

impl __all_of_Lambda<Node_Uses_const_iterator, all_equal_Uses_Node_ptr_Lambda> {
    #[inline]
    pub unsafe fn call_Node_ptr_ref(this: *const Self, __arg: *mut Node) -> bool {
        !__Cr___invoke_Lambda_ref_Node_ptr_Lambda_ref_Node_ptr_ref_88_ca92c((*this).__pred, __arg)
    }
}

#[inline]
pub unsafe fn all_of_const_bool_ptr_Lambda(
    __first: *const bool,
    __last: *const bool,
    mut __pred: all_of_Vector_const_bool_Lambda,
) -> bool {
    let proj = rt::room!(__identity);
    __all_of_const_bool_ptr_cca4(__first, __last, &raw mut __pred, proj)
}

#[inline]
pub unsafe fn __Cr_all_of_const_u8_ptr_Lambda_u8_ptr_u8_ptr_Lambda_39_8b87c(
    __first: *const u8,
    __last: *const u8,
    mut __pred: LiftoffCompiler_S128Const_Lambda_6114,
) -> bool {
    let proj = rt::room!(__identity);
    __all_of_const_u8_ptr_35f3(__first, __last, &raw mut __pred, proj)
}

#[inline]
pub unsafe fn __Cr_all_of_const_u8_ptr_Lambda_u8_ptr_u8_ptr_Lambda_39_5c460(
    __first: *const u8,
    __last: *const u8,
    mut __pred: LiftoffCompiler_S128Const_Lambda_6116,
) -> bool {
    let proj = rt::room!(__identity);
    __all_of_const_u8_ptr_54e0(__first, __last, &raw mut __pred, proj)
}

#[inline]
pub unsafe fn all_of_const_usize_ptr_Lambda(
    __first: *const usize,
    __last: *const usize,
    mut __pred: SparseBitVector_Segment_empty_Lambda,
) -> bool {
    let proj = rt::room!(__identity);
    __all_of_const_usize_ptr_c07f(__first, __last, &raw mut __pred, proj)
}

#[inline]
pub unsafe fn all_of_const_OpIndex_ptr_Lambda(
    __first: *const OpIndex,
    __last: *const OpIndex,
    mut __pred: all_equal_Vector_const_OpIndex_Lambda,
) -> bool {
    let proj = rt::room!(__identity);
    __all_of_818a(__first, __last, &raw mut __pred, proj)
}

#[inline]
pub unsafe fn __Cr_all_of_const_ValueType_ptr_Lambda_ValueType_ptr_ValueType_ptr_Lambda_39_86c37(
    __first: *const ValueType,
    __last: *const ValueType,
    mut __pred: BodyGen_new_object_Lambda,
) -> bool {
    let proj = rt::room!(__identity);
    __all_of_7bf2(__first, __last, &raw mut __pred, proj)
}

#[inline]
pub unsafe fn __Cr_all_of_const_ValueType_ptr_Lambda_ValueType_ptr_ValueType_ptr_Lambda_39_8a29c(
    __first: *const ValueType,
    __last: *const ValueType,
    mut __pred: BodyGen_GenerateRef_Lambda,
) -> bool {
    let proj = rt::room!(__identity);
    __all_of_0405(__first, __last, &raw mut __pred, proj)
}

#[inline]
pub unsafe fn __Cr_all_of_const_ValueType_ptr_Lambda_ValueType_ptr_ValueType_ptr_Lambda_39_d7e9c(
    __first: *const ValueType,
    __last: *const ValueType,
    mut __pred: GenerateStructNewInitExpr_Lambda,
) -> bool {
    let proj = rt::room!(__identity);
    __all_of_8dff(__first, __last, &raw mut __pred, proj)
}

#[inline]
pub unsafe fn all_of_7137(
    __first: __tree_const_iterator_u8_7503,
    __last: __tree_const_iterator_u8_7503,
    mut __pred: ArrayBufferViewAccessBuilder_maybe_rab_gsab_Lambda,
) -> bool {
    let proj = rt::room!(__identity);
    __all_of_e240(__first, __last, &raw mut __pred, proj)
}

#[inline]
pub unsafe fn all_of_14db(
    __first: __tree_const_iterator_u8_7503,
    __last: __tree_const_iterator_u8_7503,
    mut __pred: ArrayBufferViewAccessBuilder_TryComputeStaticElementShift_Lambda,
) -> bool {
    let proj = rt::room!(__identity);
    __all_of_4947(__first, __last, &raw mut __pred, proj)
}

#[inline]
pub unsafe fn all_of_0b1f(
    __first: __tree_const_iterator_u8_7503,
    __last: __tree_const_iterator_u8_7503,
    mut __pred: ArrayBufferViewAccessBuilder_TryComputeStaticElementSize_Lambda,
) -> bool {
    let proj = rt::room!(__identity);
    __all_of_0409(__first, __last, &raw mut __pred, proj)
}

#[inline]
pub unsafe fn all_of___wrap_iter_const_u8_ptr_Lambda(
    __first: __wrap_iter<*const u8>,
    __last: __wrap_iter<*const u8>,
    mut __pred: GetWindows_Lambda,
) -> bool {
    let proj = rt::room!(__identity);
    __all_of_7852(__first, __last, &raw mut __pred, proj)
}

#[inline]
pub unsafe fn all_of___wrap_iter_const_u32_ptr_Lambda(
    __first: __wrap_iter<*const u32>,
    __last: __wrap_iter<*const u32>,
    mut __pred: op_shl_Lambda_286,
) -> bool {
    let proj = rt::room!(__identity);
    __all_of_6fb8(__first, __last, &raw mut __pred, proj)
}

#[inline]
pub unsafe fn all_of_8230(
    __first: __wrap_iter<*const ContextWorklistPair>,
    __last: __wrap_iter<*const ContextWorklistPair>,
    mut __pred: MarkingWorklists_IsEmpty_Lambda,
) -> bool {
    let mut proj = rt::room!(__identity);
    __all_of_3e0a(__first, __last, &raw mut __pred, &raw mut proj)
}

#[inline]
pub unsafe fn all_of_3fb6(
    __first: __wrap_iter<*const *mut FreeList_Entry>,
    __last: __wrap_iter<*const *mut FreeList_Entry>,
    mut __pred: FreeList_IsEmpty_Lambda,
) -> bool {
    let proj = rt::room!(__identity);
    __all_of_e494(__first, __last, &raw mut __pred, proj)
}

#[inline]
pub unsafe fn all_of___wrap_iter_u8_ptr_Lambda(
    __first: __wrap_iter<*mut u8>,
    __last: __wrap_iter<*mut u8>,
    mut __pred: SimdSwizzle_AllInRangeOrTopBitSet_Lambda,
) -> bool {
    let proj = rt::room!(__identity);
    __all_of_7e2e(__first, __last, &raw mut __pred, proj)
}

#[inline]
pub unsafe fn __Cr_all_of_u32_ptr_Lambda_u32_ptr_u32_ptr_Lambda_39_ab50b(
    __first: *mut u32,
    __last: *mut u32,
    mut __pred: SetupSimd256ImmediateInRegister_Lambda,
) -> bool {
    let proj = rt::room!(__identity);
    __all_of_u32_ptr_u32_ptr_81b5(__first, __last, &raw mut __pred, proj)
}

#[inline]
pub unsafe fn __Cr_all_of_u32_ptr_Lambda_u32_ptr_u32_ptr_Lambda_39_c654e(
    __first: *mut u32,
    __last: *mut u32,
    mut __pred: InstructionSelector_VisitS256Const_Lambda_1226,
) -> bool {
    let proj = rt::room!(__identity);
    __all_of_u32_ptr_u32_ptr_1c1a(__first, __last, &raw mut __pred, proj)
}

#[inline]
pub unsafe fn __Cr_all_of_u32_ptr_Lambda_u32_ptr_u32_ptr_Lambda_39_e43a5(
    __first: *mut u32,
    __last: *mut u32,
    mut __pred: InstructionSelector_VisitS256Const_Lambda_1231,
) -> bool {
    let proj = rt::room!(__identity);
    __all_of_u32_ptr_u32_ptr_8956(__first, __last, &raw mut __pred, proj)
}

#[inline]
pub unsafe fn all_of_usize_ptr_logical_not_usize(
    __first: *mut usize,
    __last: *mut usize,
    mut __pred: logical_not_usize,
) -> bool {
    let proj = rt::room!(__identity);
    __all_of_usize_ptr_a582(__first, __last, &raw mut __pred, proj)
}

#[inline]
pub unsafe fn __Cr_all_of_const_iterator_Lambda_const_iterator_const_iterator_Lambda_39_b8c58(
    __first: ZoneCompactSet_MapRef_const_iterator,
    __last: ZoneCompactSet_MapRef_const_iterator,
    mut __pred: IteratingArrayBuiltinHelper_ctor_Lambda,
) -> bool {
    let mut proj = rt::room!(__identity);
    __all_of_const_iterator_45c4(__first, __last, &raw mut __pred, &raw mut proj)
}

#[inline]
pub unsafe fn __Cr_all_of_const_iterator_Lambda_const_iterator_const_iterator_Lambda_39_0afc8(
    __first: ZoneCompactSet_MapRef_const_iterator,
    __last: ZoneCompactSet_MapRef_const_iterator,
    mut __pred: MapInference_RelyOnMapsHelper_Lambda,
) -> bool {
    let mut proj = rt::room!(__identity);
    __all_of_const_iterator_467f(__first, __last, &raw mut __pred, &raw mut proj)
}

#[inline]
pub unsafe fn __Cr_all_of_const_iterator_Lambda_const_iterator_const_iterator_Lambda_39_f6a61(
    __first: ZoneCompactSet_MapRef_const_iterator,
    __last: ZoneCompactSet_MapRef_const_iterator,
    __pred: *mut MapInference_AllOfInstanceTypesUnsafe_Lambda,
) -> bool {
    let mut proj = rt::room!(__identity);
    __all_of_const_iterator_2549(__first, __last, __pred, &raw mut proj)
}

#[inline]
pub unsafe fn __Cr_all_of_const_iterator_Lambda_const_iterator_const_iterator_Lambda_39_8f81f(
    __first: ZoneCompactSet_MapRef_const_iterator,
    __last: ZoneCompactSet_MapRef_const_iterator,
    __pred: *mut AllOfInstanceTypesUnsafe_Lambda,
) -> bool {
    let mut proj = rt::room!(__identity);
    __all_of_const_iterator_afa3(__first, __last, __pred, &raw mut proj)
}

#[inline]
pub unsafe fn __Cr_all_of_const_iterator_Lambda_const_iterator_const_iterator_Lambda_39_3d9f0(
    __first: Node_Uses_const_iterator,
    __last: Node_Uses_const_iterator,
    mut __pred: all_equal_Uses_Node_ptr_Lambda,
) -> bool {
    let proj = rt::room!(__identity);
    __all_of_const_iterator_0c21(__first, __last, &raw mut __pred, proj)
}
