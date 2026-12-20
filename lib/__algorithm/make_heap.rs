//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__algorithm/make_heap.h

use crate::lib::__algorithm::comp::__Cr___less_9257e;
use crate::lib::__algorithm::make_projected::_ProjectedPred_less_member;
use crate::lib::__algorithm::push_heap::{
    __Cr___sift_up_T_T_fn_ref_isize_32_0b407, __sift_up_0144, __sift_up_038f, __sift_up_0580, __sift_up_06a9,
    __sift_up_1841, __sift_up_18b6, __sift_up_1f51, __sift_up_2166, __sift_up_23b5, __sift_up_3145, __sift_up_353b,
    __sift_up_3c43, __sift_up_49c0, __sift_up_5e17, __sift_up_727c, __sift_up_744d, __sift_up_7e57, __sift_up_8d46,
    __sift_up_90b1, __sift_up__ClassicAlgPolicy_fn_ref_f32_ptr, __sift_up__ClassicAlgPolicy_fn_ref_f64_ptr,
    __sift_up__ClassicAlgPolicy_fn_ref_i16_ptr, __sift_up__ClassicAlgPolicy_fn_ref_i32_ptr,
    __sift_up__ClassicAlgPolicy_fn_ref_i8_ptr, __sift_up__ClassicAlgPolicy_fn_ref_u32_ptr,
    __sift_up__ClassicAlgPolicy_fn_ref_u8_ptr, __sift_up__RangeAlgPolicy_0c11, __sift_up_a5db, __sift_up_a7b1,
    __sift_up_ae17, __sift_up_b4d3, __sift_up_b73d, __sift_up_c754, __sift_up_dd50, __sift_up_ef30, __sift_up_fdb7,
};
use crate::lib::__algorithm::sift_down::{
    __Cr___sift_down_T_fn_ref_isize_isize_29_11d4b, __Cr___sift_down_T_fn_ref_isize_isize_29_6a5ab,
    __Cr___sift_down_T_fn_ref_isize_isize_29_c9ee7, __sift_down_0093, __sift_down_0398, __sift_down_0d45,
    __sift_down_0f57, __sift_down_1a4c, __sift_down_1c40, __sift_down_216b, __sift_down_2315, __sift_down_253c,
    __sift_down_2584, __sift_down_31fe, __sift_down_36bd, __sift_down_48c6, __sift_down_4ac2, __sift_down_4beb,
    __sift_down_4e10, __sift_down_50fb, __sift_down_5512, __sift_down_55f8, __sift_down_561d, __sift_down_56a5,
    __sift_down_58f0, __sift_down_5a8b, __sift_down_5cb0, __sift_down_5eef, __sift_down_6037, __sift_down_6057,
    __sift_down_6130, __sift_down_62d5, __sift_down_635d, __sift_down_751c, __sift_down_7720, __sift_down_7ba9,
    __sift_down_80f3, __sift_down_812c, __sift_down_8bfc, __sift_down_8bfe, __sift_down_8d11, __sift_down_9196,
    __sift_down_95c9, __sift_down_WasmCode_ptr_ptr, __sift_down__RangeAlgPolicy_3019, __sift_down__RangeAlgPolicy_b8c1,
    __sift_down_a69f, __sift_down_adf1, __sift_down_b235, __sift_down_b673, __sift_down_ba2f, __sift_down_c1d0,
    __sift_down_c293, __sift_down_ca33, __sift_down_cb2b, __sift_down_d132, __sift_down_d319, __sift_down_d51a,
    __sift_down_d88d, __sift_down_dafd, __sift_down_ddd2, __sift_down_ea4f, __sift_down_ecb5, __sift_down_f0fa,
    __sift_down_f6d3, __sift_down_f75a, __sift_down_f8fa,
};
use crate::lib::__functional::operations::greater;
use crate::lib::__iterator::wrap_iter::{__Cr_op_sub_T_T_218_cf9af, __wrap_iter};
use crate::lib::__memory::unique_ptr::unique_ptr_WasmCode;
use crate::lib::__utility::pair::pair;
use crate::lib::deque::{__Cr_op_sub_T_T_f510f, __deque_iterator_31f5, __deque_iterator_933d};
use crate::lib::string::basic_string;
use crate::src::api::api::{FastIterateArray_Entry, FastIterateArray_Lambda};
use crate::src::ast::variables::Variable;
use crate::src::base::hashmap_entry::TemplateHashMapEntry_d008;
use crate::src::codegen::compiler::TurbofanCompilationJob;
use crate::src::compiler::backend::code_generator::CodeGenerator_AssembleCode_Lambda;
use crate::src::compiler::backend::code_generator_impl::DeoptimizationExit;
use crate::src::compiler::backend::register_allocator::{
    LinearScanAllocator_InactiveLiveRangeOrdering, LiveRange, LiveRangeOrdering, TopLevelLiveRange,
};
use crate::src::compiler::bytecode_analysis::LoopInfo;
use crate::src::compiler::compilation_dependencies::{
    CompilationDependency, PendingDependencies_InstallAllPredictable_Lambda,
};
use crate::src::compiler::heap_refs::ObjectData;
use crate::src::compiler::turboshaft::graph_builder::GraphBuilder_Run_Lambda;
use crate::src::compiler_dispatcher::optimizing_compile_dispatcher::OptimizingCompileOutputQueue_InstallGeneratedBuiltins_Lambda;
use crate::src::debug::debug::BreakLocation;
use crate::src::debug::debug_coverage::SharedFunctionInfoAndCount;
use crate::src::diagnostics::basic_block_profiler::op_shl_Lambda_307;
use crate::src::handles::handles::Handle;
use crate::src::handles::traced_handles::TracedHandles_GetNodeBounds_Lambda;
use crate::src::heap::cppgc_internal::heap_page::BasePage;
use crate::src::heap::cppgc_internal::sweeper::PrepareForSweepVisitor_VisitNormalPageSpace_Lambda_927;
use crate::src::heap::mark_compact::MarkCompactCollector_CollectEvacuationCandidates_Lambda;
use crate::src::heap::normal_page::NormalPage;
use crate::src::heap::object_stats::{ObjectStats_ObjectData, ObjectStats_PrintJSON_Lambda_call_vector_ObjectData_Lambda};
use crate::src::maglev::maglev_graph::MaglevCallSiteInfoCompare;
use crate::src::maglev::maglev_graph_builder::MaglevCallSiteInfo;
use crate::src::maglev::maglev_ir::ControlNode;
use crate::src::maglev::maglev_regalloc::HighestPostDominatingHole_16_Lambda;
use crate::src::objects::dictionary::{EnumIndexComparator, GlobalDictionary, NameDictionary};
use crate::src::objects::elements::SortIndices_Lambda;
use crate::src::objects::module::Module_GetModuleNamespace_Lambda;
use crate::src::objects::slots::{UnalignedSlot, internal_op_sub_T_T_030b3, internal_op_sub_T_T_db621};
use crate::src::objects::slots_atomic::{AtomicSlot, op_sub};
use crate::src::objects::string::String_;
use crate::src::profiler::heap_snapshot_generator::CollectScopeTree_Lambda;
use crate::src::regexp::regexp::CaptureIndexLess;
use crate::src::regexp::regexp_ast::Capture;
use crate::src::snapshot::serializer::Serializer_OptimizeBackReferences_Lambda;
use crate::src::snapshot::sort_builtins::{
    BuiltinsSorter_BuiltinDensitySlot, BuiltinsSorter_InitializeClusters_Lambda,
    BuiltinsSorter_SortClusters_Lambda_144, Cluster,
};
use crate::src::wasm::baseline::liftoff_assembler::{LiftoffStackSlots_Slot, LiftoffStackSlots_SortInPushOrder_Lambda};
use crate::src::wasm::wasm_code_manager::{NativeModule_TransferNewOwnedCodeLocked_Lambda, WasmCode};
use crate::src::wasm::wasm_serialization::ExternalReferenceList_ctor_Lambda;
use crate::src::wasm::wasm_wrapper_cache::WasmWrapperCache_Free_Lambda;

#[inline]
pub unsafe fn __make_heap_7a33(
    __first: *mut FastIterateArray_Entry,
    __last: *mut FastIterateArray_Entry,
    __comp: *mut FastIterateArray_Lambda,
) {
    let comp_ref = __comp;
    let n: isize = rt::ptr_diff(__last, __first);
    let assume_both_children = false;
    // While it would be correct to always assume we have both children, in practice we observed this to be a performance
    // improvement only for arithmetic types.
    let sift_down_n: isize = if assume_both_children { if (n & 1) != 0 { n } else { n.wrapping_sub(1) } } else { n };
    if n > 1 {
        // start from the first parent, there is no need to consider children

        let mut start = sift_down_n.wrapping_sub(2) / 2;
        while start >= 0 {
            __sift_down_cb2b(__first, comp_ref, sift_down_n, start);
            start = start.wrapping_sub(1);
        }
    }
}

#[inline]
pub unsafe fn __make_heap_dfe8(
    __first: __deque_iterator_31f5,
    __last: __deque_iterator_31f5,
    __comp: *mut OptimizingCompileOutputQueue_InstallGeneratedBuiltins_Lambda,
) {
    let comp_ref = __comp;
    let n = __Cr_op_sub_T_T_f510f::<*mut TurbofanCompilationJob, 64>(__last, __first);
    let assume_both_children = false;
    // While it would be correct to always assume we have both children, in practice we observed this to be a performance
    // improvement only for arithmetic types.
    let sift_down_n: isize = if assume_both_children { if (n & 1) != 0 { n } else { n.wrapping_sub(1) } } else { n };
    if n > 1 {
        // start from the first parent, there is no need to consider children

        let mut start = sift_down_n.wrapping_sub(2) / 2;
        while start >= 0 {
            __sift_down_2315(__first, comp_ref, sift_down_n, start);
            start = start.wrapping_sub(1);
        }
    }
}

#[inline]
pub unsafe fn __make_heap_1952(
    __first: __deque_iterator_933d,
    __last: __deque_iterator_933d,
    __comp: *mut CodeGenerator_AssembleCode_Lambda,
) {
    let comp_ref = __comp;
    let n = __Cr_op_sub_T_T_f510f::<*mut DeoptimizationExit, 64>(__last, __first);
    let assume_both_children = false;
    // While it would be correct to always assume we have both children, in practice we observed this to be a performance
    // improvement only for arithmetic types.
    let sift_down_n: isize = if assume_both_children { if (n & 1) != 0 { n } else { n.wrapping_sub(1) } } else { n };
    if n > 1 {
        // start from the first parent, there is no need to consider children

        let mut start = sift_down_n.wrapping_sub(2) / 2;
        while start >= 0 {
            __sift_down_d88d(__first, comp_ref, sift_down_n, start);
            start = start.wrapping_sub(1);
        }
    }
}

#[inline]
pub unsafe fn __make_heap_0329(
    __first: *mut *const TemplateHashMapEntry_d008,
    __last: *mut *const TemplateHashMapEntry_d008,
    __comp: *mut PendingDependencies_InstallAllPredictable_Lambda,
) {
    let comp_ref = __comp;
    let n: isize = rt::ptr_diff(__last, __first);
    let assume_both_children = false;
    // While it would be correct to always assume we have both children, in practice we observed this to be a performance
    // improvement only for arithmetic types.
    let sift_down_n: isize = if assume_both_children { if (n & 1) != 0 { n } else { n.wrapping_sub(1) } } else { n };
    if n > 1 {
        // start from the first parent, there is no need to consider children

        let mut start = sift_down_n.wrapping_sub(2) / 2;
        while start >= 0 {
            __sift_down_b235(__first, comp_ref, sift_down_n, start);
            start = start.wrapping_sub(1);
        }
    }
}

#[inline]
pub unsafe fn __make_heap_2058(__first: *mut i32, __last: *mut i32, __comp: *mut GraphBuilder_Run_Lambda) {
    let comp_ref = __comp;
    let n: isize = rt::ptr_diff(__last, __first);
    let assume_both_children = true;
    // While it would be correct to always assume we have both children, in practice we observed this to be a performance
    // improvement only for arithmetic types.
    let sift_down_n: isize = if assume_both_children { if (n & 1) != 0 { n } else { n.wrapping_sub(1) } } else { n };
    if n > 1 {
        // start from the first parent, there is no need to consider children

        let mut start = sift_down_n.wrapping_sub(2) / 2;
        while start >= 0 {
            __sift_down_56a5(__first, comp_ref, sift_down_n, start);
            start = start.wrapping_sub(1);
        }
        __sift_up_1f51(__first, __last, __comp, n);
    }
}

#[inline]
pub unsafe fn __make_heap_6844(
    __first: *mut pair<usize, u32>,
    __last: *mut pair<usize, u32>,
    __comp: *mut op_shl_Lambda_307,
) {
    let comp_ref = __comp;
    let n: isize = rt::ptr_diff(__last, __first);
    let assume_both_children = false;
    // While it would be correct to always assume we have both children, in practice we observed this to be a performance
    // improvement only for arithmetic types.
    let sift_down_n: isize = if assume_both_children { if (n & 1) != 0 { n } else { n.wrapping_sub(1) } } else { n };
    if n > 1 {
        // start from the first parent, there is no need to consider children

        let mut start = sift_down_n.wrapping_sub(2) / 2;
        while start >= 0 {
            __sift_down_d132(__first, comp_ref, sift_down_n, start);
            start = start.wrapping_sub(1);
        }
    }
}

#[inline]
pub unsafe fn __make_heap_dbe7(
    __first: *mut pair<*const rt::c_void, *const rt::c_void>,
    __last: *mut pair<*const rt::c_void, *const rt::c_void>,
    __comp: *mut TracedHandles_GetNodeBounds_Lambda,
) {
    let comp_ref = __comp;
    let n: isize = rt::ptr_diff(__last, __first);
    let assume_both_children = false;
    // While it would be correct to always assume we have both children, in practice we observed this to be a performance
    // improvement only for arithmetic types.
    let sift_down_n: isize = if assume_both_children { if (n & 1) != 0 { n } else { n.wrapping_sub(1) } } else { n };
    if n > 1 {
        // start from the first parent, there is no need to consider children

        let mut start = sift_down_n.wrapping_sub(2) / 2;
        while start >= 0 {
            __sift_down_6130(__first, comp_ref, sift_down_n, start);
            start = start.wrapping_sub(1);
        }
    }
}

#[inline]
pub unsafe fn __make_heap_7c34(
    __first: *mut *mut BasePage,
    __last: *mut *mut BasePage,
    __comp: *mut PrepareForSweepVisitor_VisitNormalPageSpace_Lambda_927,
) {
    let comp_ref = __comp;
    let n: isize = rt::ptr_diff(__last, __first);
    let assume_both_children = false;
    // While it would be correct to always assume we have both children, in practice we observed this to be a performance
    // improvement only for arithmetic types.
    let sift_down_n: isize = if assume_both_children { if (n & 1) != 0 { n } else { n.wrapping_sub(1) } } else { n };
    if n > 1 {
        // start from the first parent, there is no need to consider children

        let mut start = sift_down_n.wrapping_sub(2) / 2;
        while start >= 0 {
            __sift_down_f75a(__first, comp_ref, sift_down_n, start);
            start = start.wrapping_sub(1);
        }
    }
}

#[inline]
pub unsafe fn __make_heap_f7d7(
    __first: *mut pair<usize, *mut NormalPage>,
    __last: *mut pair<usize, *mut NormalPage>,
    __comp: *mut MarkCompactCollector_CollectEvacuationCandidates_Lambda,
) {
    let comp_ref = __comp;
    let n: isize = rt::ptr_diff(__last, __first);
    let assume_both_children = false;
    // While it would be correct to always assume we have both children, in practice we observed this to be a performance
    // improvement only for arithmetic types.
    let sift_down_n: isize = if assume_both_children { if (n & 1) != 0 { n } else { n.wrapping_sub(1) } } else { n };
    if n > 1 {
        // start from the first parent, there is no need to consider children

        let mut start = sift_down_n.wrapping_sub(2) / 2;
        while start >= 0 {
            __sift_down_1a4c(__first, comp_ref, sift_down_n, start);
            start = start.wrapping_sub(1);
        }
    }
}

#[inline]
pub unsafe fn __make_heap_bf05(
    __first: *mut ObjectStats_ObjectData,
    __last: *mut ObjectStats_ObjectData,
    __comp: *mut ObjectStats_PrintJSON_Lambda_call_vector_ObjectData_Lambda,
) {
    let comp_ref = __comp;
    let n: isize = rt::ptr_diff(__last, __first);
    let assume_both_children = false;
    // While it would be correct to always assume we have both children, in practice we observed this to be a performance
    // improvement only for arithmetic types.
    let sift_down_n: isize = if assume_both_children { if (n & 1) != 0 { n } else { n.wrapping_sub(1) } } else { n };
    if n > 1 {
        // start from the first parent, there is no need to consider children

        let mut start = sift_down_n.wrapping_sub(2) / 2;
        while start >= 0 {
            __sift_down_58f0(__first, comp_ref, sift_down_n, start);
            start = start.wrapping_sub(1);
        }
    }
}

#[inline]
pub unsafe fn __make_heap_86ba(
    __first: *mut *mut ControlNode,
    __last: *mut *mut ControlNode,
    __comp: *mut HighestPostDominatingHole_16_Lambda,
) {
    let comp_ref = __comp;
    let n: isize = rt::ptr_diff(__last, __first);
    let assume_both_children = false;
    // While it would be correct to always assume we have both children, in practice we observed this to be a performance
    // improvement only for arithmetic types.
    let sift_down_n: isize = if assume_both_children { if (n & 1) != 0 { n } else { n.wrapping_sub(1) } } else { n };
    if n > 1 {
        // start from the first parent, there is no need to consider children

        let mut start = sift_down_n.wrapping_sub(2) / 2;
        while start >= 0 {
            __sift_down_8bfe(__first, comp_ref, sift_down_n, start);
            start = start.wrapping_sub(1);
        }
    }
}

#[inline]
pub unsafe fn __make_heap_719a(__first: AtomicSlot, __last: AtomicSlot, __comp: *mut SortIndices_Lambda) {
    let comp_ref = __comp;
    let n = op_sub(__last, __first);
    let assume_both_children = true;
    // While it would be correct to always assume we have both children, in practice we observed this to be a performance
    // improvement only for arithmetic types.
    let sift_down_n: i32 = if assume_both_children { if (n & 1) != 0 { n } else { n.wrapping_sub(1) } } else { n };
    if n > 1 {
        // start from the first parent, there is no need to consider children

        let mut start = sift_down_n.wrapping_sub(2) / 2;
        while start >= 0 {
            __sift_down_95c9(__first, comp_ref, sift_down_n, start);
            start = start.wrapping_sub(1);
        }
        __sift_up_8d46(__first, __last, __comp, n);
    }
}

#[inline]
pub unsafe fn __make_heap_d307(
    __first: *mut Handle<String_>,
    __last: *mut Handle<String_>,
    __comp: *mut Module_GetModuleNamespace_Lambda,
) {
    let comp_ref = __comp;
    let n: isize = rt::ptr_diff(__last, __first);
    let assume_both_children = false;
    // While it would be correct to always assume we have both children, in practice we observed this to be a performance
    // improvement only for arithmetic types.
    let sift_down_n: isize = if assume_both_children { if (n & 1) != 0 { n } else { n.wrapping_sub(1) } } else { n };
    if n > 1 {
        // start from the first parent, there is no need to consider children

        let mut start = sift_down_n.wrapping_sub(2) / 2;
        while start >= 0 {
            __sift_down_216b(__first, comp_ref, sift_down_n, start);
            start = start.wrapping_sub(1);
        }
    }
}

#[inline]
pub unsafe fn __make_heap_fc5c(
    __first: *mut *mut Variable,
    __last: *mut *mut Variable,
    __comp: *mut CollectScopeTree_Lambda,
) {
    let comp_ref = __comp;
    let n: isize = rt::ptr_diff(__last, __first);
    let assume_both_children = false;
    // While it would be correct to always assume we have both children, in practice we observed this to be a performance
    // improvement only for arithmetic types.
    let sift_down_n: isize = if assume_both_children { if (n & 1) != 0 { n } else { n.wrapping_sub(1) } } else { n };
    if n > 1 {
        // start from the first parent, there is no need to consider children

        let mut start = sift_down_n.wrapping_sub(2) / 2;
        while start >= 0 {
            __sift_down_8bfc(__first, comp_ref, sift_down_n, start);
            start = start.wrapping_sub(1);
        }
    }
}

#[inline]
pub unsafe fn __make_heap_5d5e(
    __first: __wrap_iter<*mut u32>,
    __last: __wrap_iter<*mut u32>,
    __comp: *mut Serializer_OptimizeBackReferences_Lambda,
) {
    let comp_ref = __comp;
    let n = __Cr_op_sub_T_T_218_cf9af::<u32>(__last, __first);
    let assume_both_children = true;
    // While it would be correct to always assume we have both children, in practice we observed this to be a performance
    // improvement only for arithmetic types.
    let sift_down_n: isize = if assume_both_children { if (n & 1) != 0 { n } else { n.wrapping_sub(1) } } else { n };
    if n > 1 {
        // start from the first parent, there is no need to consider children

        let mut start = sift_down_n.wrapping_sub(2) / 2;
        while start >= 0 {
            __sift_down_f6d3(__first, comp_ref, sift_down_n, start);
            start = start.wrapping_sub(1);
        }
        __sift_up_ef30(__first, __last, __comp, n);
    }
}

#[inline]
pub unsafe fn __make_heap_ab80(
    __first: *mut *mut Cluster,
    __last: *mut *mut Cluster,
    __comp: *mut BuiltinsSorter_SortClusters_Lambda_144,
) {
    let comp_ref = __comp;
    let n: isize = rt::ptr_diff(__last, __first);
    let assume_both_children = false;
    // While it would be correct to always assume we have both children, in practice we observed this to be a performance
    // improvement only for arithmetic types.
    let sift_down_n: isize = if assume_both_children { if (n & 1) != 0 { n } else { n.wrapping_sub(1) } } else { n };
    if n > 1 {
        // start from the first parent, there is no need to consider children

        let mut start = sift_down_n.wrapping_sub(2) / 2;
        while start >= 0 {
            __sift_down_5cb0(__first, comp_ref, sift_down_n, start);
            start = start.wrapping_sub(1);
        }
    }
}

#[inline]
pub unsafe fn __make_heap_2df6(
    __first: *mut BuiltinsSorter_BuiltinDensitySlot,
    __last: *mut BuiltinsSorter_BuiltinDensitySlot,
    __comp: *mut BuiltinsSorter_InitializeClusters_Lambda,
) {
    let comp_ref = __comp;
    let n: isize = rt::ptr_diff(__last, __first);
    let assume_both_children = false;
    // While it would be correct to always assume we have both children, in practice we observed this to be a performance
    // improvement only for arithmetic types.
    let sift_down_n: isize = if assume_both_children { if (n & 1) != 0 { n } else { n.wrapping_sub(1) } } else { n };
    if n > 1 {
        // start from the first parent, there is no need to consider children

        let mut start = sift_down_n.wrapping_sub(2) / 2;
        while start >= 0 {
            __sift_down_7ba9(__first, comp_ref, sift_down_n, start);
            start = start.wrapping_sub(1);
        }
    }
}

#[inline]
pub unsafe fn __make_heap_6819(
    __first: *mut LiftoffStackSlots_Slot,
    __last: *mut LiftoffStackSlots_Slot,
    __comp: *mut LiftoffStackSlots_SortInPushOrder_Lambda,
) {
    let comp_ref = __comp;
    let n: isize = rt::ptr_diff(__last, __first);
    let assume_both_children = false;
    // While it would be correct to always assume we have both children, in practice we observed this to be a performance
    // improvement only for arithmetic types.
    let sift_down_n: isize = if assume_both_children { if (n & 1) != 0 { n } else { n.wrapping_sub(1) } } else { n };
    if n > 1 {
        // start from the first parent, there is no need to consider children

        let mut start = sift_down_n.wrapping_sub(2) / 2;
        while start >= 0 {
            __sift_down_ddd2(__first, comp_ref, sift_down_n, start);
            start = start.wrapping_sub(1);
        }
    }
}

#[inline]
pub unsafe fn __make_heap_ed26(
    __first: *mut unique_ptr_WasmCode,
    __last: *mut unique_ptr_WasmCode,
    __comp: *mut NativeModule_TransferNewOwnedCodeLocked_Lambda,
) {
    let comp_ref = __comp;
    let n: isize = rt::ptr_diff(__last, __first);
    let assume_both_children = false;
    // While it would be correct to always assume we have both children, in practice we observed this to be a performance
    // improvement only for arithmetic types.
    let sift_down_n: isize = if assume_both_children { if (n & 1) != 0 { n } else { n.wrapping_sub(1) } } else { n };
    if n > 1 {
        // start from the first parent, there is no need to consider children

        let mut start = sift_down_n.wrapping_sub(2) / 2;
        while start >= 0 {
            __sift_down_0398(__first, comp_ref, sift_down_n, start);
            start = start.wrapping_sub(1);
        }
    }
}

#[inline]
pub unsafe fn __make_heap_06e3(__first: *mut u32, __last: *mut u32, __comp: *mut ExternalReferenceList_ctor_Lambda) {
    let comp_ref = __comp;
    let n: isize = rt::ptr_diff(__last, __first);
    let assume_both_children = true;
    // While it would be correct to always assume we have both children, in practice we observed this to be a performance
    // improvement only for arithmetic types.
    let sift_down_n: isize = if assume_both_children { if (n & 1) != 0 { n } else { n.wrapping_sub(1) } } else { n };
    if n > 1 {
        // start from the first parent, there is no need to consider children

        let mut start = sift_down_n.wrapping_sub(2) / 2;
        while start >= 0 {
            __sift_down_dafd(__first, comp_ref, sift_down_n, start);
            start = start.wrapping_sub(1);
        }
        __sift_up_353b(__first, __last, __comp, n);
    }
}

#[inline]
pub unsafe fn __make_heap_WasmCode_ptr_ptr<T: Copy>(
    __first: *mut *mut WasmCode,
    __last: *mut *mut WasmCode,
    __comp: *mut WasmWrapperCache_Free_Lambda<T>,
) {
    let comp_ref = __comp;
    let n: isize = rt::ptr_diff(__last, __first);
    let assume_both_children = false;
    // While it would be correct to always assume we have both children, in practice we observed this to be a performance
    // improvement only for arithmetic types.
    let sift_down_n: isize = if assume_both_children { if (n & 1) != 0 { n } else { n.wrapping_sub(1) } } else { n };
    if n > 1 {
        // start from the first parent, there is no need to consider children

        let mut start = sift_down_n.wrapping_sub(2) / 2;
        while start >= 0 {
            __sift_down_WasmCode_ptr_ptr::<T>(__first, comp_ref, sift_down_n, start);
            start = start.wrapping_sub(1);
        }
    }
}

#[inline]
pub unsafe fn __Cr___make_heap_T_T_fn_ref_33_a6ffd<T: Copy>(
    __first: *mut T,
    __last: *mut T,
    __comp: *mut Option<unsafe fn(*const T, *const T) -> bool>,
) {
    let comp_ref = __comp;
    let n: isize = rt::ptr_diff(__last, __first);
    let assume_both_children = false;
    // While it would be correct to always assume we have both children, in practice we observed this to be a performance
    // improvement only for arithmetic types.
    let sift_down_n: isize = if assume_both_children { if (n & 1) != 0 { n } else { n.wrapping_sub(1) } } else { n };
    if n > 1 {
        // start from the first parent, there is no need to consider children

        let mut start = sift_down_n.wrapping_sub(2) / 2;
        while start >= 0 {
            __Cr___sift_down_T_fn_ref_isize_isize_29_11d4b::<T>(__first, comp_ref, sift_down_n, start);
            start = start.wrapping_sub(1);
        }
    }
}

#[inline]
pub unsafe fn __make_heap_4709(
    __first: *mut BreakLocation,
    __last: *mut BreakLocation,
    __comp: *mut Option<unsafe fn(*const BreakLocation, *const BreakLocation) -> bool>,
) {
    let comp_ref = __comp;
    let n: isize = rt::ptr_diff(__last, __first);
    let assume_both_children = false;
    // While it would be correct to always assume we have both children, in practice we observed this to be a performance
    // improvement only for arithmetic types.
    let sift_down_n: isize = if assume_both_children { if (n & 1) != 0 { n } else { n.wrapping_sub(1) } } else { n };
    if n > 1 {
        // start from the first parent, there is no need to consider children

        let mut start = sift_down_n.wrapping_sub(2) / 2;
        while start >= 0 {
            __sift_down_2584(__first, comp_ref, sift_down_n, start);
            start = start.wrapping_sub(1);
        }
    }
}

#[inline]
pub unsafe fn __Cr___make_heap_T_T_fn_ref_33_dd7bd<T: Copy>(
    __first: *mut *mut T,
    __last: *mut *mut T,
    __comp: *mut Option<unsafe fn(*const T, *const T) -> bool>,
) {
    let comp_ref = __comp;
    let n: isize = rt::ptr_diff(__last, __first);
    let assume_both_children = false;
    // While it would be correct to always assume we have both children, in practice we observed this to be a performance
    // improvement only for arithmetic types.
    let sift_down_n: isize = if assume_both_children { if (n & 1) != 0 { n } else { n.wrapping_sub(1) } } else { n };
    if n > 1 {
        // start from the first parent, there is no need to consider children

        let mut start = sift_down_n.wrapping_sub(2) / 2;
        while start >= 0 {
            __Cr___sift_down_T_fn_ref_isize_isize_29_c9ee7::<T>(__first, comp_ref, sift_down_n, start);
            start = start.wrapping_sub(1);
        }
    }
}

#[inline]
pub unsafe fn __Cr___make_heap_T_T_fn_ref_33_0bff5<T: Copy>(
    __first: *mut T,
    __last: *mut T,
    __comp: *mut Option<unsafe fn(T, T) -> bool>,
) {
    let comp_ref = __comp;
    let n: isize = rt::ptr_diff(__last, __first);
    let assume_both_children = true;
    // While it would be correct to always assume we have both children, in practice we observed this to be a performance
    // improvement only for arithmetic types.
    let sift_down_n: isize = if assume_both_children { if (n & 1) != 0 { n } else { n.wrapping_sub(1) } } else { n };
    if n > 1 {
        // start from the first parent, there is no need to consider children

        let mut start = sift_down_n.wrapping_sub(2) / 2;
        while start >= 0 {
            __Cr___sift_down_T_fn_ref_isize_isize_29_6a5ab::<T>(__first, comp_ref, sift_down_n, start);
            start = start.wrapping_sub(1);
        }
        __Cr___sift_up_T_T_fn_ref_isize_32_0b407::<T>(__first, __last, __comp, n);
    }
}

#[inline]
pub unsafe fn __make_heap_c1fd(
    __first: UnalignedSlot<f64>,
    __last: UnalignedSlot<f64>,
    __comp: *mut Option<unsafe fn(f64, f64) -> bool>,
) {
    let comp_ref = __comp;
    let n = internal_op_sub_T_T_db621::<f64>(__last, __first);
    let assume_both_children = true;
    // While it would be correct to always assume we have both children, in practice we observed this to be a performance
    // improvement only for arithmetic types.
    let sift_down_n: i32 = if assume_both_children { if (n & 1) != 0 { n } else { n.wrapping_sub(1) } } else { n };
    if n > 1 {
        // start from the first parent, there is no need to consider children

        let mut start = sift_down_n.wrapping_sub(2) / 2;
        while start >= 0 {
            __sift_down_751c(__first, comp_ref, sift_down_n, start);
            start = start.wrapping_sub(1);
        }
        __sift_up_c754(__first, __last, __comp, n);
    }
}

#[inline]
pub unsafe fn __make_heap_a23f(
    __first: UnalignedSlot<f32>,
    __last: UnalignedSlot<f32>,
    __comp: *mut Option<unsafe fn(f32, f32) -> bool>,
) {
    let comp_ref = __comp;
    let n = internal_op_sub_T_T_db621::<f32>(__last, __first);
    let assume_both_children = true;
    // While it would be correct to always assume we have both children, in practice we observed this to be a performance
    // improvement only for arithmetic types.
    let sift_down_n: i32 = if assume_both_children { if (n & 1) != 0 { n } else { n.wrapping_sub(1) } } else { n };
    if n > 1 {
        // start from the first parent, there is no need to consider children

        let mut start = sift_down_n.wrapping_sub(2) / 2;
        while start >= 0 {
            __sift_down_5512(__first, comp_ref, sift_down_n, start);
            start = start.wrapping_sub(1);
        }
        __sift_up_23b5(__first, __last, __comp, n);
    }
}

#[inline]
pub unsafe fn __make_heap_c0a1(
    __first: UnalignedSlot<i32>,
    __last: UnalignedSlot<i32>,
    __comp: *mut Option<unsafe fn(i32, i32) -> bool>,
) {
    let comp_ref = __comp;
    let n = internal_op_sub_T_T_db621::<i32>(__last, __first);
    let assume_both_children = true;
    // While it would be correct to always assume we have both children, in practice we observed this to be a performance
    // improvement only for arithmetic types.
    let sift_down_n: i32 = if assume_both_children { if (n & 1) != 0 { n } else { n.wrapping_sub(1) } } else { n };
    if n > 1 {
        // start from the first parent, there is no need to consider children

        let mut start = sift_down_n.wrapping_sub(2) / 2;
        while start >= 0 {
            __sift_down_561d(__first, comp_ref, sift_down_n, start);
            start = start.wrapping_sub(1);
        }
        __sift_up_7e57(__first, __last, __comp, n);
    }
}

#[inline]
pub unsafe fn __make_heap_5f7d(
    __first: UnalignedSlot<isize>,
    __last: UnalignedSlot<isize>,
    __comp: *mut Option<unsafe fn(isize, isize) -> bool>,
) {
    let comp_ref = __comp;
    let n = internal_op_sub_T_T_db621::<isize>(__last, __first);
    let assume_both_children = true;
    // While it would be correct to always assume we have both children, in practice we observed this to be a performance
    // improvement only for arithmetic types.
    let sift_down_n: i32 = if assume_both_children { if (n & 1) != 0 { n } else { n.wrapping_sub(1) } } else { n };
    if n > 1 {
        // start from the first parent, there is no need to consider children

        let mut start = sift_down_n.wrapping_sub(2) / 2;
        while start >= 0 {
            __sift_down_80f3(__first, comp_ref, sift_down_n, start);
            start = start.wrapping_sub(1);
        }
        __sift_up_038f(__first, __last, __comp, n);
    }
}

#[inline]
pub unsafe fn __make_heap_49ce(
    __first: UnalignedSlot<i16>,
    __last: UnalignedSlot<i16>,
    __comp: *mut Option<unsafe fn(i16, i16) -> bool>,
) {
    let comp_ref = __comp;
    let n = internal_op_sub_T_T_db621::<i16>(__last, __first);
    let assume_both_children = true;
    // While it would be correct to always assume we have both children, in practice we observed this to be a performance
    // improvement only for arithmetic types.
    let sift_down_n: i32 = if assume_both_children { if (n & 1) != 0 { n } else { n.wrapping_sub(1) } } else { n };
    if n > 1 {
        // start from the first parent, there is no need to consider children

        let mut start = sift_down_n.wrapping_sub(2) / 2;
        while start >= 0 {
            __sift_down_62d5(__first, comp_ref, sift_down_n, start);
            start = start.wrapping_sub(1);
        }
        __sift_up_3c43(__first, __last, __comp, n);
    }
}

#[inline]
pub unsafe fn __make_heap_624e(
    __first: UnalignedSlot<i8>,
    __last: UnalignedSlot<i8>,
    __comp: *mut Option<unsafe fn(i8, i8) -> bool>,
) {
    let comp_ref = __comp;
    let n = internal_op_sub_T_T_030b3::<i8>(__last, __first);
    let assume_both_children = true;
    // While it would be correct to always assume we have both children, in practice we observed this to be a performance
    // improvement only for arithmetic types.
    let sift_down_n: i32 = if assume_both_children { if (n & 1) != 0 { n } else { n.wrapping_sub(1) } } else { n };
    if n > 1 {
        // start from the first parent, there is no need to consider children

        let mut start = sift_down_n.wrapping_sub(2) / 2;
        while start >= 0 {
            __sift_down_ca33(__first, comp_ref, sift_down_n, start);
            start = start.wrapping_sub(1);
        }
        __sift_up_3145(__first, __last, __comp, n);
    }
}

#[inline]
pub unsafe fn __make_heap_cc2a(
    __first: UnalignedSlot<u8>,
    __last: UnalignedSlot<u8>,
    __comp: *mut Option<unsafe fn(u8, u8) -> bool>,
) {
    let comp_ref = __comp;
    let n = internal_op_sub_T_T_030b3::<u8>(__last, __first);
    let assume_both_children = true;
    // While it would be correct to always assume we have both children, in practice we observed this to be a performance
    // improvement only for arithmetic types.
    let sift_down_n: i32 = if assume_both_children { if (n & 1) != 0 { n } else { n.wrapping_sub(1) } } else { n };
    if n > 1 {
        // start from the first parent, there is no need to consider children

        let mut start = sift_down_n.wrapping_sub(2) / 2;
        while start >= 0 {
            __sift_down_c293(__first, comp_ref, sift_down_n, start);
            start = start.wrapping_sub(1);
        }
        __sift_up_18b6(__first, __last, __comp, n);
    }
}

#[inline]
pub unsafe fn __make_heap_93c3(
    __first: UnalignedSlot<u32>,
    __last: UnalignedSlot<u32>,
    __comp: *mut Option<unsafe fn(u32, u32) -> bool>,
) {
    let comp_ref = __comp;
    let n = internal_op_sub_T_T_db621::<u32>(__last, __first);
    let assume_both_children = true;
    // While it would be correct to always assume we have both children, in practice we observed this to be a performance
    // improvement only for arithmetic types.
    let sift_down_n: i32 = if assume_both_children { if (n & 1) != 0 { n } else { n.wrapping_sub(1) } } else { n };
    if n > 1 {
        // start from the first parent, there is no need to consider children

        let mut start = sift_down_n.wrapping_sub(2) / 2;
        while start >= 0 {
            __sift_down_36bd(__first, comp_ref, sift_down_n, start);
            start = start.wrapping_sub(1);
        }
        __sift_up_744d(__first, __last, __comp, n);
    }
}

#[inline]
pub unsafe fn __make_heap_8b34(
    __first: UnalignedSlot<usize>,
    __last: UnalignedSlot<usize>,
    __comp: *mut Option<unsafe fn(usize, usize) -> bool>,
) {
    let comp_ref = __comp;
    let n = internal_op_sub_T_T_db621::<usize>(__last, __first);
    let assume_both_children = true;
    // While it would be correct to always assume we have both children, in practice we observed this to be a performance
    // improvement only for arithmetic types.
    let sift_down_n: i32 = if assume_both_children { if (n & 1) != 0 { n } else { n.wrapping_sub(1) } } else { n };
    if n > 1 {
        // start from the first parent, there is no need to consider children

        let mut start = sift_down_n.wrapping_sub(2) / 2;
        while start >= 0 {
            __sift_down_b673(__first, comp_ref, sift_down_n, start);
            start = start.wrapping_sub(1);
        }
        __sift_up_06a9(__first, __last, __comp, n);
    }
}

#[inline]
pub unsafe fn __make_heap__ClassicAlgPolicy_fn_ref_f64_ptr(
    __first: *mut f64,
    __last: *mut f64,
    __comp: *mut Option<unsafe fn(u16, u16) -> bool>,
) {
    let comp_ref = __comp;
    let n: isize = rt::ptr_diff(__last, __first);
    let assume_both_children = true;
    // While it would be correct to always assume we have both children, in practice we observed this to be a performance
    // improvement only for arithmetic types.
    let sift_down_n: isize = if assume_both_children { if (n & 1) != 0 { n } else { n.wrapping_sub(1) } } else { n };
    if n > 1 {
        // start from the first parent, there is no need to consider children

        let mut start = sift_down_n.wrapping_sub(2) / 2;
        while start >= 0 {
            __sift_down_6057(__first, comp_ref, sift_down_n, start);
            start = start.wrapping_sub(1);
        }
        __sift_up__ClassicAlgPolicy_fn_ref_f64_ptr(__first, __last, __comp, n);
    }
}

#[inline]
pub unsafe fn __make_heap__ClassicAlgPolicy_fn_ref_f32_ptr(
    __first: *mut f32,
    __last: *mut f32,
    __comp: *mut Option<unsafe fn(u16, u16) -> bool>,
) {
    let comp_ref = __comp;
    let n: isize = rt::ptr_diff(__last, __first);
    let assume_both_children = true;
    // While it would be correct to always assume we have both children, in practice we observed this to be a performance
    // improvement only for arithmetic types.
    let sift_down_n: isize = if assume_both_children { if (n & 1) != 0 { n } else { n.wrapping_sub(1) } } else { n };
    if n > 1 {
        // start from the first parent, there is no need to consider children

        let mut start = sift_down_n.wrapping_sub(2) / 2;
        while start >= 0 {
            __sift_down_1c40(__first, comp_ref, sift_down_n, start);
            start = start.wrapping_sub(1);
        }
        __sift_up__ClassicAlgPolicy_fn_ref_f32_ptr(__first, __last, __comp, n);
    }
}

#[inline]
pub unsafe fn __make_heap__ClassicAlgPolicy_fn_ref_i32_ptr(
    __first: *mut i32,
    __last: *mut i32,
    __comp: *mut Option<unsafe fn(u16, u16) -> bool>,
) {
    let comp_ref = __comp;
    let n: isize = rt::ptr_diff(__last, __first);
    let assume_both_children = true;
    // While it would be correct to always assume we have both children, in practice we observed this to be a performance
    // improvement only for arithmetic types.
    let sift_down_n: isize = if assume_both_children { if (n & 1) != 0 { n } else { n.wrapping_sub(1) } } else { n };
    if n > 1 {
        // start from the first parent, there is no need to consider children

        let mut start = sift_down_n.wrapping_sub(2) / 2;
        while start >= 0 {
            __sift_down_8d11(__first, comp_ref, sift_down_n, start);
            start = start.wrapping_sub(1);
        }
        __sift_up__ClassicAlgPolicy_fn_ref_i32_ptr(__first, __last, __comp, n);
    }
}

#[inline]
pub unsafe fn __make_heap_239c(
    __first: *mut isize,
    __last: *mut isize,
    __comp: *mut Option<unsafe fn(u16, u16) -> bool>,
) {
    let comp_ref = __comp;
    let n: isize = rt::ptr_diff(__last, __first);
    let assume_both_children = true;
    // While it would be correct to always assume we have both children, in practice we observed this to be a performance
    // improvement only for arithmetic types.
    let sift_down_n: isize = if assume_both_children { if (n & 1) != 0 { n } else { n.wrapping_sub(1) } } else { n };
    if n > 1 {
        // start from the first parent, there is no need to consider children

        let mut start = sift_down_n.wrapping_sub(2) / 2;
        while start >= 0 {
            __sift_down_d319(__first, comp_ref, sift_down_n, start);
            start = start.wrapping_sub(1);
        }
        __sift_up_49c0(__first, __last, __comp, n);
    }
}

#[inline]
pub unsafe fn __make_heap__ClassicAlgPolicy_fn_ref_i16_ptr(
    __first: *mut i16,
    __last: *mut i16,
    __comp: *mut Option<unsafe fn(u16, u16) -> bool>,
) {
    let comp_ref = __comp;
    let n: isize = rt::ptr_diff(__last, __first);
    let assume_both_children = true;
    // While it would be correct to always assume we have both children, in practice we observed this to be a performance
    // improvement only for arithmetic types.
    let sift_down_n: isize = if assume_both_children { if (n & 1) != 0 { n } else { n.wrapping_sub(1) } } else { n };
    if n > 1 {
        // start from the first parent, there is no need to consider children

        let mut start = sift_down_n.wrapping_sub(2) / 2;
        while start >= 0 {
            __sift_down_55f8(__first, comp_ref, sift_down_n, start);
            start = start.wrapping_sub(1);
        }
        __sift_up__ClassicAlgPolicy_fn_ref_i16_ptr(__first, __last, __comp, n);
    }
}

#[inline]
pub unsafe fn __make_heap__ClassicAlgPolicy_fn_ref_i8_ptr(
    __first: *mut i8,
    __last: *mut i8,
    __comp: *mut Option<unsafe fn(u16, u16) -> bool>,
) {
    let comp_ref = __comp;
    let n: isize = rt::ptr_diff(__last, __first);
    let assume_both_children = true;
    // While it would be correct to always assume we have both children, in practice we observed this to be a performance
    // improvement only for arithmetic types.
    let sift_down_n: isize = if assume_both_children { if (n & 1) != 0 { n } else { n.wrapping_sub(1) } } else { n };
    if n > 1 {
        // start from the first parent, there is no need to consider children

        let mut start = sift_down_n.wrapping_sub(2) / 2;
        while start >= 0 {
            __sift_down_9196(__first, comp_ref, sift_down_n, start);
            start = start.wrapping_sub(1);
        }
        __sift_up__ClassicAlgPolicy_fn_ref_i8_ptr(__first, __last, __comp, n);
    }
}

#[inline]
pub unsafe fn __make_heap__ClassicAlgPolicy_fn_ref_u8_ptr(
    __first: *mut u8,
    __last: *mut u8,
    __comp: *mut Option<unsafe fn(u16, u16) -> bool>,
) {
    let comp_ref = __comp;
    let n: isize = rt::ptr_diff(__last, __first);
    let assume_both_children = true;
    // While it would be correct to always assume we have both children, in practice we observed this to be a performance
    // improvement only for arithmetic types.
    let sift_down_n: isize = if assume_both_children { if (n & 1) != 0 { n } else { n.wrapping_sub(1) } } else { n };
    if n > 1 {
        // start from the first parent, there is no need to consider children

        let mut start = sift_down_n.wrapping_sub(2) / 2;
        while start >= 0 {
            __sift_down_d51a(__first, comp_ref, sift_down_n, start);
            start = start.wrapping_sub(1);
        }
        __sift_up__ClassicAlgPolicy_fn_ref_u8_ptr(__first, __last, __comp, n);
    }
}

#[inline]
pub unsafe fn __make_heap__ClassicAlgPolicy_fn_ref_u32_ptr(
    __first: *mut u32,
    __last: *mut u32,
    __comp: *mut Option<unsafe fn(u16, u16) -> bool>,
) {
    let comp_ref = __comp;
    let n: isize = rt::ptr_diff(__last, __first);
    let assume_both_children = true;
    // While it would be correct to always assume we have both children, in practice we observed this to be a performance
    // improvement only for arithmetic types.
    let sift_down_n: isize = if assume_both_children { if (n & 1) != 0 { n } else { n.wrapping_sub(1) } } else { n };
    if n > 1 {
        // start from the first parent, there is no need to consider children

        let mut start = sift_down_n.wrapping_sub(2) / 2;
        while start >= 0 {
            __sift_down_4ac2(__first, comp_ref, sift_down_n, start);
            start = start.wrapping_sub(1);
        }
        __sift_up__ClassicAlgPolicy_fn_ref_u32_ptr(__first, __last, __comp, n);
    }
}

#[inline]
pub unsafe fn __make_heap_b1be(
    __first: *mut usize,
    __last: *mut usize,
    __comp: *mut Option<unsafe fn(u16, u16) -> bool>,
) {
    let comp_ref = __comp;
    let n: isize = rt::ptr_diff(__last, __first);
    let assume_both_children = true;
    // While it would be correct to always assume we have both children, in practice we observed this to be a performance
    // improvement only for arithmetic types.
    let sift_down_n: isize = if assume_both_children { if (n & 1) != 0 { n } else { n.wrapping_sub(1) } } else { n };
    if n > 1 {
        // start from the first parent, there is no need to consider children

        let mut start = sift_down_n.wrapping_sub(2) / 2;
        while start >= 0 {
            __sift_down_812c(__first, comp_ref, sift_down_n, start);
            start = start.wrapping_sub(1);
        }
        __sift_up_90b1(__first, __last, __comp, n);
    }
}

#[inline]
pub unsafe fn __make_heap_b0ea(
    __first: UnalignedSlot<u16>,
    __last: UnalignedSlot<u16>,
    __comp: *mut Option<unsafe fn(u16, u16) -> bool>,
) {
    let comp_ref = __comp;
    let n = internal_op_sub_T_T_db621::<u16>(__last, __first);
    let assume_both_children = true;
    // While it would be correct to always assume we have both children, in practice we observed this to be a performance
    // improvement only for arithmetic types.
    let sift_down_n: i32 = if assume_both_children { if (n & 1) != 0 { n } else { n.wrapping_sub(1) } } else { n };
    if n > 1 {
        // start from the first parent, there is no need to consider children

        let mut start = sift_down_n.wrapping_sub(2) / 2;
        while start >= 0 {
            __sift_down_31fe(__first, comp_ref, sift_down_n, start);
            start = start.wrapping_sub(1);
        }
        __sift_up_0580(__first, __last, __comp, n);
    }
}

#[inline]
pub unsafe fn __make_heap_3fc0(
    __first: *mut *const CompilationDependency,
    __last: *mut *const CompilationDependency,
    __comp: *mut __Cr___less_9257e,
) {
    let comp_ref = __comp;
    let n: isize = rt::ptr_diff(__last, __first);
    let assume_both_children = false;
    // While it would be correct to always assume we have both children, in practice we observed this to be a performance
    // improvement only for arithmetic types.
    let sift_down_n: isize = if assume_both_children { if (n & 1) != 0 { n } else { n.wrapping_sub(1) } } else { n };
    if n > 1 {
        // start from the first parent, there is no need to consider children

        let mut start = sift_down_n.wrapping_sub(2) / 2;
        while start >= 0 {
            __sift_down_7720(__first, comp_ref, sift_down_n, start);
            start = start.wrapping_sub(1);
        }
    }
}

#[inline]
pub unsafe fn __make_heap_3be2(
    __first: *mut pair<usize, usize>,
    __last: *mut pair<usize, usize>,
    __comp: *mut __Cr___less_9257e,
) {
    let comp_ref = __comp;
    let n: isize = rt::ptr_diff(__last, __first);
    let assume_both_children = false;
    // While it would be correct to always assume we have both children, in practice we observed this to be a performance
    // improvement only for arithmetic types.
    let sift_down_n: isize = if assume_both_children { if (n & 1) != 0 { n } else { n.wrapping_sub(1) } } else { n };
    if n > 1 {
        // start from the first parent, there is no need to consider children

        let mut start = sift_down_n.wrapping_sub(2) / 2;
        while start >= 0 {
            __sift_down_0f57(__first, comp_ref, sift_down_n, start);
            start = start.wrapping_sub(1);
        }
    }
}

#[inline]
pub unsafe fn __make_heap_173d(
    __first: *mut basic_string<i8>,
    __last: *mut basic_string<i8>,
    __comp: *mut __Cr___less_9257e,
) {
    let comp_ref = __comp;
    let n: isize = rt::ptr_diff(__last, __first);
    let assume_both_children = false;
    // While it would be correct to always assume we have both children, in practice we observed this to be a performance
    // improvement only for arithmetic types.
    let sift_down_n: isize = if assume_both_children { if (n & 1) != 0 { n } else { n.wrapping_sub(1) } } else { n };
    if n > 1 {
        // start from the first parent, there is no need to consider children

        let mut start = sift_down_n.wrapping_sub(2) / 2;
        while start >= 0 {
            __sift_down_f8fa(__first, comp_ref, sift_down_n, start);
            start = start.wrapping_sub(1);
        }
    }
}

#[inline]
pub unsafe fn __make_heap_d64c(
    __first: *mut SharedFunctionInfoAndCount,
    __last: *mut SharedFunctionInfoAndCount,
    __comp: *mut __Cr___less_9257e,
) {
    let comp_ref = __comp;
    let n: isize = rt::ptr_diff(__last, __first);
    let assume_both_children = false;
    // While it would be correct to always assume we have both children, in practice we observed this to be a performance
    // improvement only for arithmetic types.
    let sift_down_n: isize = if assume_both_children { if (n & 1) != 0 { n } else { n.wrapping_sub(1) } } else { n };
    if n > 1 {
        // start from the first parent, there is no need to consider children

        let mut start = sift_down_n.wrapping_sub(2) / 2;
        while start >= 0 {
            __sift_down_a69f(__first, comp_ref, sift_down_n, start);
            start = start.wrapping_sub(1);
        }
    }
}

#[inline]
pub unsafe fn __make_heap_e590(
    __first: UnalignedSlot<f64>,
    __last: UnalignedSlot<f64>,
    __comp: *mut __Cr___less_9257e,
) {
    let comp_ref = __comp;
    let n = internal_op_sub_T_T_db621::<f64>(__last, __first);
    let assume_both_children = true;
    // While it would be correct to always assume we have both children, in practice we observed this to be a performance
    // improvement only for arithmetic types.
    let sift_down_n: i32 = if assume_both_children { if (n & 1) != 0 { n } else { n.wrapping_sub(1) } } else { n };
    if n > 1 {
        // start from the first parent, there is no need to consider children

        let mut start = sift_down_n.wrapping_sub(2) / 2;
        while start >= 0 {
            __sift_down_635d(__first, comp_ref, sift_down_n, start);
            start = start.wrapping_sub(1);
        }
        __sift_up_5e17(__first, __last, __comp, n);
    }
}

#[inline]
pub unsafe fn __make_heap_5117(
    __first: UnalignedSlot<f32>,
    __last: UnalignedSlot<f32>,
    __comp: *mut __Cr___less_9257e,
) {
    let comp_ref = __comp;
    let n = internal_op_sub_T_T_db621::<f32>(__last, __first);
    let assume_both_children = true;
    // While it would be correct to always assume we have both children, in practice we observed this to be a performance
    // improvement only for arithmetic types.
    let sift_down_n: i32 = if assume_both_children { if (n & 1) != 0 { n } else { n.wrapping_sub(1) } } else { n };
    if n > 1 {
        // start from the first parent, there is no need to consider children

        let mut start = sift_down_n.wrapping_sub(2) / 2;
        while start >= 0 {
            __sift_down_4e10(__first, comp_ref, sift_down_n, start);
            start = start.wrapping_sub(1);
        }
        __sift_up_fdb7(__first, __last, __comp, n);
    }
}

#[inline]
pub unsafe fn __make_heap_53f8(
    __first: UnalignedSlot<i32>,
    __last: UnalignedSlot<i32>,
    __comp: *mut __Cr___less_9257e,
) {
    let comp_ref = __comp;
    let n = internal_op_sub_T_T_db621::<i32>(__last, __first);
    let assume_both_children = true;
    // While it would be correct to always assume we have both children, in practice we observed this to be a performance
    // improvement only for arithmetic types.
    let sift_down_n: i32 = if assume_both_children { if (n & 1) != 0 { n } else { n.wrapping_sub(1) } } else { n };
    if n > 1 {
        // start from the first parent, there is no need to consider children

        let mut start = sift_down_n.wrapping_sub(2) / 2;
        while start >= 0 {
            __sift_down_adf1(__first, comp_ref, sift_down_n, start);
            start = start.wrapping_sub(1);
        }
        __sift_up_a7b1(__first, __last, __comp, n);
    }
}

#[inline]
pub unsafe fn __make_heap_8f47(
    __first: UnalignedSlot<isize>,
    __last: UnalignedSlot<isize>,
    __comp: *mut __Cr___less_9257e,
) {
    let comp_ref = __comp;
    let n = internal_op_sub_T_T_db621::<isize>(__last, __first);
    let assume_both_children = true;
    // While it would be correct to always assume we have both children, in practice we observed this to be a performance
    // improvement only for arithmetic types.
    let sift_down_n: i32 = if assume_both_children { if (n & 1) != 0 { n } else { n.wrapping_sub(1) } } else { n };
    if n > 1 {
        // start from the first parent, there is no need to consider children

        let mut start = sift_down_n.wrapping_sub(2) / 2;
        while start >= 0 {
            __sift_down_253c(__first, comp_ref, sift_down_n, start);
            start = start.wrapping_sub(1);
        }
        __sift_up_b4d3(__first, __last, __comp, n);
    }
}

#[inline]
pub unsafe fn __make_heap_6205(
    __first: UnalignedSlot<i16>,
    __last: UnalignedSlot<i16>,
    __comp: *mut __Cr___less_9257e,
) {
    let comp_ref = __comp;
    let n = internal_op_sub_T_T_db621::<i16>(__last, __first);
    let assume_both_children = true;
    // While it would be correct to always assume we have both children, in practice we observed this to be a performance
    // improvement only for arithmetic types.
    let sift_down_n: i32 = if assume_both_children { if (n & 1) != 0 { n } else { n.wrapping_sub(1) } } else { n };
    if n > 1 {
        // start from the first parent, there is no need to consider children

        let mut start = sift_down_n.wrapping_sub(2) / 2;
        while start >= 0 {
            __sift_down_ea4f(__first, comp_ref, sift_down_n, start);
            start = start.wrapping_sub(1);
        }
        __sift_up_ae17(__first, __last, __comp, n);
    }
}

#[inline]
pub unsafe fn __make_heap_156e(__first: UnalignedSlot<i8>, __last: UnalignedSlot<i8>, __comp: *mut __Cr___less_9257e) {
    let comp_ref = __comp;
    let n = internal_op_sub_T_T_030b3::<i8>(__last, __first);
    let assume_both_children = true;
    // While it would be correct to always assume we have both children, in practice we observed this to be a performance
    // improvement only for arithmetic types.
    let sift_down_n: i32 = if assume_both_children { if (n & 1) != 0 { n } else { n.wrapping_sub(1) } } else { n };
    if n > 1 {
        // start from the first parent, there is no need to consider children

        let mut start = sift_down_n.wrapping_sub(2) / 2;
        while start >= 0 {
            __sift_down_0d45(__first, comp_ref, sift_down_n, start);
            start = start.wrapping_sub(1);
        }
        __sift_up_a5db(__first, __last, __comp, n);
    }
}

#[inline]
pub unsafe fn __make_heap_2a0a(__first: UnalignedSlot<u8>, __last: UnalignedSlot<u8>, __comp: *mut __Cr___less_9257e) {
    let comp_ref = __comp;
    let n = internal_op_sub_T_T_030b3::<u8>(__last, __first);
    let assume_both_children = true;
    // While it would be correct to always assume we have both children, in practice we observed this to be a performance
    // improvement only for arithmetic types.
    let sift_down_n: i32 = if assume_both_children { if (n & 1) != 0 { n } else { n.wrapping_sub(1) } } else { n };
    if n > 1 {
        // start from the first parent, there is no need to consider children

        let mut start = sift_down_n.wrapping_sub(2) / 2;
        while start >= 0 {
            __sift_down_0093(__first, comp_ref, sift_down_n, start);
            start = start.wrapping_sub(1);
        }
        __sift_up_2166(__first, __last, __comp, n);
    }
}

#[inline]
pub unsafe fn __make_heap_449e(
    __first: UnalignedSlot<u32>,
    __last: UnalignedSlot<u32>,
    __comp: *mut __Cr___less_9257e,
) {
    let comp_ref = __comp;
    let n = internal_op_sub_T_T_db621::<u32>(__last, __first);
    let assume_both_children = true;
    // While it would be correct to always assume we have both children, in practice we observed this to be a performance
    // improvement only for arithmetic types.
    let sift_down_n: i32 = if assume_both_children { if (n & 1) != 0 { n } else { n.wrapping_sub(1) } } else { n };
    if n > 1 {
        // start from the first parent, there is no need to consider children

        let mut start = sift_down_n.wrapping_sub(2) / 2;
        while start >= 0 {
            __sift_down_c1d0(__first, comp_ref, sift_down_n, start);
            start = start.wrapping_sub(1);
        }
        __sift_up_dd50(__first, __last, __comp, n);
    }
}

#[inline]
pub unsafe fn __make_heap_f112(
    __first: UnalignedSlot<usize>,
    __last: UnalignedSlot<usize>,
    __comp: *mut __Cr___less_9257e,
) {
    let comp_ref = __comp;
    let n = internal_op_sub_T_T_db621::<usize>(__last, __first);
    let assume_both_children = true;
    // While it would be correct to always assume we have both children, in practice we observed this to be a performance
    // improvement only for arithmetic types.
    let sift_down_n: i32 = if assume_both_children { if (n & 1) != 0 { n } else { n.wrapping_sub(1) } } else { n };
    if n > 1 {
        // start from the first parent, there is no need to consider children

        let mut start = sift_down_n.wrapping_sub(2) / 2;
        while start >= 0 {
            __sift_down_5eef(__first, comp_ref, sift_down_n, start);
            start = start.wrapping_sub(1);
        }
        __sift_up_727c(__first, __last, __comp, n);
    }
}

#[inline]
pub unsafe fn __make_heap_d563(
    __first: UnalignedSlot<u16>,
    __last: UnalignedSlot<u16>,
    __comp: *mut __Cr___less_9257e,
) {
    let comp_ref = __comp;
    let n = internal_op_sub_T_T_db621::<u16>(__last, __first);
    let assume_both_children = true;
    // While it would be correct to always assume we have both children, in practice we observed this to be a performance
    // improvement only for arithmetic types.
    let sift_down_n: i32 = if assume_both_children { if (n & 1) != 0 { n } else { n.wrapping_sub(1) } } else { n };
    if n > 1 {
        // start from the first parent, there is no need to consider children

        let mut start = sift_down_n.wrapping_sub(2) / 2;
        while start >= 0 {
            __sift_down_ecb5(__first, comp_ref, sift_down_n, start);
            start = start.wrapping_sub(1);
        }
        __sift_up_0144(__first, __last, __comp, n);
    }
}

#[inline]
pub unsafe fn __make_heap_8c24(
    __first: *mut *mut ObjectData,
    __last: *mut *mut ObjectData,
    __comp: *mut __Cr___less_9257e,
) {
    let comp_ref = __comp;
    let n: isize = rt::ptr_diff(__last, __first);
    let assume_both_children = false;
    // While it would be correct to always assume we have both children, in practice we observed this to be a performance
    // improvement only for arithmetic types.
    let sift_down_n: isize = if assume_both_children { if (n & 1) != 0 { n } else { n.wrapping_sub(1) } } else { n };
    if n > 1 {
        // start from the first parent, there is no need to consider children

        let mut start = sift_down_n.wrapping_sub(2) / 2;
        while start >= 0 {
            __sift_down_ba2f(__first, comp_ref, sift_down_n, start);
            start = start.wrapping_sub(1);
        }
    }
}

#[inline]
pub unsafe fn __make_heap_5d36(__first: *mut *mut Capture, __last: *mut *mut Capture, __comp: *mut CaptureIndexLess) {
    let comp_ref = __comp;
    let n: isize = rt::ptr_diff(__last, __first);
    let assume_both_children = false;
    // While it would be correct to always assume we have both children, in practice we observed this to be a performance
    // improvement only for arithmetic types.
    let sift_down_n: isize = if assume_both_children { if (n & 1) != 0 { n } else { n.wrapping_sub(1) } } else { n };
    if n > 1 {
        // start from the first parent, there is no need to consider children

        let mut start = sift_down_n.wrapping_sub(2) / 2;
        while start >= 0 {
            __sift_down_48c6(__first, comp_ref, sift_down_n, start);
            start = start.wrapping_sub(1);
        }
    }
}

#[inline]
pub unsafe fn __make_heap_9445(
    __first: AtomicSlot,
    __last: AtomicSlot,
    __comp: *mut EnumIndexComparator<GlobalDictionary>,
) {
    let comp_ref = __comp;
    let n = op_sub(__last, __first);
    let assume_both_children = true;
    // While it would be correct to always assume we have both children, in practice we observed this to be a performance
    // improvement only for arithmetic types.
    let sift_down_n: i32 = if assume_both_children { if (n & 1) != 0 { n } else { n.wrapping_sub(1) } } else { n };
    if n > 1 {
        // start from the first parent, there is no need to consider children

        let mut start = sift_down_n.wrapping_sub(2) / 2;
        while start >= 0 {
            __sift_down_6037(__first, comp_ref, sift_down_n, start);
            start = start.wrapping_sub(1);
        }
        __sift_up_1841(__first, __last, __comp, n);
    }
}

#[inline]
pub unsafe fn __make_heap_1d04(
    __first: AtomicSlot,
    __last: AtomicSlot,
    __comp: *mut EnumIndexComparator<NameDictionary>,
) {
    let comp_ref = __comp;
    let n = op_sub(__last, __first);
    let assume_both_children = true;
    // While it would be correct to always assume we have both children, in practice we observed this to be a performance
    // improvement only for arithmetic types.
    let sift_down_n: i32 = if assume_both_children { if (n & 1) != 0 { n } else { n.wrapping_sub(1) } } else { n };
    if n > 1 {
        // start from the first parent, there is no need to consider children

        let mut start = sift_down_n.wrapping_sub(2) / 2;
        while start >= 0 {
            __sift_down_f0fa(__first, comp_ref, sift_down_n, start);
            start = start.wrapping_sub(1);
        }
        __sift_up_b73d(__first, __last, __comp, n);
    }
}

#[inline]
pub unsafe fn __make_heap_a832(
    __first: *mut *mut LiveRange,
    __last: *mut *mut LiveRange,
    __comp: *mut LinearScanAllocator_InactiveLiveRangeOrdering,
) {
    let comp_ref = __comp;
    let n: isize = rt::ptr_diff(__last, __first);
    let assume_both_children = false;
    // While it would be correct to always assume we have both children, in practice we observed this to be a performance
    // improvement only for arithmetic types.
    let sift_down_n: isize = if assume_both_children { if (n & 1) != 0 { n } else { n.wrapping_sub(1) } } else { n };
    if n > 1 {
        // start from the first parent, there is no need to consider children

        let mut start = sift_down_n.wrapping_sub(2) / 2;
        while start >= 0 {
            __sift_down_4beb(__first, comp_ref, sift_down_n, start);
            start = start.wrapping_sub(1);
        }
    }
}

#[inline]
pub unsafe fn __make_heap_d88e(
    __first: *mut *mut TopLevelLiveRange,
    __last: *mut *mut TopLevelLiveRange,
    __comp: *mut LiveRangeOrdering,
) {
    let comp_ref = __comp;
    let n: isize = rt::ptr_diff(__last, __first);
    let assume_both_children = false;
    // While it would be correct to always assume we have both children, in practice we observed this to be a performance
    // improvement only for arithmetic types.
    let sift_down_n: isize = if assume_both_children { if (n & 1) != 0 { n } else { n.wrapping_sub(1) } } else { n };
    if n > 1 {
        // start from the first parent, there is no need to consider children

        let mut start = sift_down_n.wrapping_sub(2) / 2;
        while start >= 0 {
            __sift_down_5a8b(__first, comp_ref, sift_down_n, start);
            start = start.wrapping_sub(1);
        }
    }
}

#[inline]
pub unsafe fn __make_heap_5d23(
    __first: *mut *mut MaglevCallSiteInfo,
    __last: *mut *mut MaglevCallSiteInfo,
    __comp: *mut MaglevCallSiteInfoCompare,
) {
    let comp_ref = __comp;
    let n: isize = rt::ptr_diff(__last, __first);
    let assume_both_children = false;
    // While it would be correct to always assume we have both children, in practice we observed this to be a performance
    // improvement only for arithmetic types.
    let sift_down_n: isize = if assume_both_children { if (n & 1) != 0 { n } else { n.wrapping_sub(1) } } else { n };
    if n > 1 {
        // start from the first parent, there is no need to consider children

        let mut start = sift_down_n.wrapping_sub(2) / 2;
        while start >= 0 {
            __sift_down_50fb(__first, comp_ref, sift_down_n, start);
            start = start.wrapping_sub(1);
        }
    }
}

#[inline]
pub unsafe fn __make_heap__RangeAlgPolicy_c248(
    __first: *mut LoopInfo,
    __last: *mut LoopInfo,
    __comp: *mut _ProjectedPred_less_member,
) {
    let comp_ref = __comp;
    let n: isize = rt::ptr_diff(__last, __first);
    let assume_both_children = false;
    // While it would be correct to always assume we have both children, in practice we observed this to be a performance
    // improvement only for arithmetic types.
    let sift_down_n: isize = if assume_both_children { if (n & 1) != 0 { n } else { n.wrapping_sub(1) } } else { n };
    if n > 1 {
        // start from the first parent, there is no need to consider children

        let mut start = sift_down_n.wrapping_sub(2) / 2;
        while start >= 0 {
            __sift_down__RangeAlgPolicy_3019(__first, comp_ref, sift_down_n, start);
            start = start.wrapping_sub(1);
        }
    }
}

#[inline]
pub unsafe fn __make_heap__RangeAlgPolicy_dde7(__first: *mut i32, __last: *mut i32, __comp: *mut greater<i32>) {
    let comp_ref = __comp;
    let n: isize = rt::ptr_diff(__last, __first);
    let assume_both_children = true;
    // While it would be correct to always assume we have both children, in practice we observed this to be a performance
    // improvement only for arithmetic types.
    let sift_down_n: isize = if assume_both_children { if (n & 1) != 0 { n } else { n.wrapping_sub(1) } } else { n };
    if n > 1 {
        // start from the first parent, there is no need to consider children

        let mut start = sift_down_n.wrapping_sub(2) / 2;
        while start >= 0 {
            __sift_down__RangeAlgPolicy_b8c1(__first, comp_ref, sift_down_n, start);
            start = start.wrapping_sub(1);
        }
        __sift_up__RangeAlgPolicy_0c11(__first, __last, __comp, n);
    }
}

#[inline]
pub unsafe fn make_heap_9f48(
    __first: *mut *mut MaglevCallSiteInfo,
    __last: *mut *mut MaglevCallSiteInfo,
    mut __comp: MaglevCallSiteInfoCompare,
) {
    __make_heap_5d23(__first, __last, &raw mut __comp);
}
