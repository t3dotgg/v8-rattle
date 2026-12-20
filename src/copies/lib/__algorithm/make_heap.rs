//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__algorithm/make_heap.h

use crate::lib::__algorithm::comp::__less;
use crate::lib::__algorithm::make_projected::_ProjectedPred_less_member;
use crate::lib::__utility::pair::pair_usize_usize;
use crate::lib::string::string;
use crate::src::api::api::{FastIterateArray_Entry, FastIterateArray_Lambda};
use crate::src::ast::variables::Variable;
use crate::src::base::hashmap_entry::TemplateHashMapEntry_d008;
use crate::src::compiler::backend::code_generator::CodeGenerator_AssembleCode_Lambda;
use crate::src::compiler::backend::instruction::MoveOperands;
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
use crate::src::copies::lib::__algorithm::push_heap::{
    __Cr___sift_up__ClassicAlgPolicy_fn_ref_f32_ptr_f32_ptr_f32_ptr_fn_ref_isize_32_8dfd8,
    __Cr___sift_up__ClassicAlgPolicy_fn_ref_f32_ptr_f32_ptr_f32_ptr_fn_ref_isize_32_cd8c8,
    __Cr___sift_up__ClassicAlgPolicy_fn_ref_f64_ptr_f64_ptr_f64_ptr_fn_ref_isize_32_44a9f,
    __Cr___sift_up__ClassicAlgPolicy_fn_ref_f64_ptr_f64_ptr_f64_ptr_fn_ref_isize_32_d8af0,
    __Cr___sift_up__ClassicAlgPolicy_fn_ref_i16_ptr_i16_ptr_i16_ptr_fn_ref_isize_32_4098c,
    __Cr___sift_up__ClassicAlgPolicy_fn_ref_i16_ptr_i16_ptr_i16_ptr_fn_ref_isize_32_cfa7b,
    __Cr___sift_up__ClassicAlgPolicy_fn_ref_i32_ptr_i32_ptr_i32_ptr_fn_ref_isize_32_c89aa,
    __Cr___sift_up__ClassicAlgPolicy_fn_ref_i32_ptr_i32_ptr_i32_ptr_fn_ref_isize_32_fe4f3,
    __Cr___sift_up__ClassicAlgPolicy_fn_ref_i8_ptr_i8_ptr_i8_ptr_fn_ref_isize_32_4062b,
    __Cr___sift_up__ClassicAlgPolicy_fn_ref_i8_ptr_i8_ptr_i8_ptr_fn_ref_isize_32_f7040,
    __Cr___sift_up__ClassicAlgPolicy_fn_ref_u32_ptr_u32_ptr_u32_ptr_fn_ref_isize_32_4f6e8,
    __Cr___sift_up__ClassicAlgPolicy_fn_ref_u32_ptr_u32_ptr_u32_ptr_fn_ref_isize_32_d2e97,
    __Cr___sift_up__ClassicAlgPolicy_fn_ref_u8_ptr_u8_ptr_u8_ptr_fn_ref_isize_32_6d346,
    __Cr___sift_up__ClassicAlgPolicy_fn_ref_u8_ptr_u8_ptr_u8_ptr_fn_ref_isize_32_d49b8, __sift_up_0144, __sift_up_038f,
    __sift_up_0580, __sift_up_06a9, __sift_up_1841, __sift_up_18b6, __sift_up_1f51, __sift_up_2166, __sift_up_23b5,
    __sift_up_3145, __sift_up_353b, __sift_up_3c43, __sift_up_49c0, __sift_up_509c, __sift_up_5e17, __sift_up_727c,
    __sift_up_744d, __sift_up_7e57, __sift_up_8d46, __sift_up_90b1, __sift_up__ClassicAlgPolicy_fn_ref_u16_ptr,
    __sift_up__RangeAlgPolicy_0c11, __sift_up_a5db, __sift_up_a7b1, __sift_up_ae17, __sift_up_b4d3, __sift_up_b73d,
    __sift_up_be31, __sift_up_c754, __sift_up_dd50, __sift_up_ef30, __sift_up_fdb7,
};
use crate::src::copies::lib::__algorithm::sift_down::{
    __sift_down_0093, __sift_down_0398, __sift_down_0592, __sift_down_0ba0, __sift_down_0c23, __sift_down_0d45,
    __sift_down_0ed6, __sift_down_0f57, __sift_down_1a4c, __sift_down_1c40, __sift_down_1efb, __sift_down_2024,
    __sift_down_216b, __sift_down_2315, __sift_down_253c, __sift_down_2584, __sift_down_31fe, __sift_down_36bd,
    __sift_down_3909, __sift_down_40a8, __sift_down_48c6, __sift_down_4ac2, __sift_down_4beb, __sift_down_4e10,
    __sift_down_50fb, __sift_down_5512, __sift_down_55f8, __sift_down_561d, __sift_down_56a5, __sift_down_58f0,
    __sift_down_5a8b, __sift_down_5cb0, __sift_down_5eef, __sift_down_6037, __sift_down_6057, __sift_down_6130,
    __sift_down_62d5, __sift_down_635d, __sift_down_72b7, __sift_down_751c, __sift_down_7720, __sift_down_7ba9,
    __sift_down_7e4e, __sift_down_80f3, __sift_down_812c, __sift_down_82bc, __sift_down_87cf, __sift_down_8bfc,
    __sift_down_8bfe, __sift_down_8d11, __sift_down_9196, __sift_down_95c9, __sift_down_9b1a,
    __sift_down__RangeAlgPolicy_3019, __sift_down__RangeAlgPolicy_b8c1, __sift_down_a69f, __sift_down_adf1,
    __sift_down_b235, __sift_down_b23c, __sift_down_b673, __sift_down_ba2f, __sift_down_c1d0, __sift_down_c293,
    __sift_down_c29b, __sift_down_ca33, __sift_down_cb2b, __sift_down_d132, __sift_down_d319, __sift_down_d51a,
    __sift_down_d88d, __sift_down_dafd, __sift_down_ddd2, __sift_down_e935, __sift_down_ea4f, __sift_down_ecb5,
    __sift_down_f0fa, __sift_down_f6d3, __sift_down_f75a, __sift_down_f8fa,
};
use crate::src::copies::lib::__functional::operations::greater_i32;
use crate::src::copies::lib::__iterator::wrap_iter::{__wrap_iter_u32_ptr, op_sub_u32_ptr};
use crate::src::copies::lib::__memory::unique_ptr::unique_ptr_WasmCode;
use crate::src::copies::lib::__utility::pair::{
    pair_const_void_ptr_const_void_ptr, pair_usize_NormalPage_ptr, pair_usize_u32,
};
use crate::src::copies::lib::deque::{
    __deque_iterator_31f5, __deque_iterator_933d, op_sub, op_sub___deque_iterator_933d_ref,
};
use crate::src::debug::debug::BreakLocation;
use crate::src::debug::debug_coverage::{CoverageBlock, SharedFunctionInfoAndCount};
use crate::src::diagnostics::basic_block_profiler::op_shl_Lambda_307;
use crate::src::handles::handles::Handle_String_;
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
use crate::src::objects::dictionary::{EnumIndexComparator_GlobalDictionary, EnumIndexComparator_NameDictionary};
use crate::src::objects::elements::SortIndices_Lambda;
use crate::src::objects::intl_objects::NumberFormatSpan;
use crate::src::objects::module::Module_GetModuleNamespace_Lambda;
use crate::src::objects::slots::{
    UnalignedSlot_f32, UnalignedSlot_f64, UnalignedSlot_i16, UnalignedSlot_i32, UnalignedSlot_i8, UnalignedSlot_isize,
    UnalignedSlot_u16, UnalignedSlot_u32, UnalignedSlot_u8, UnalignedSlot_usize, op_sub_UnalignedSlot_f32,
    op_sub_UnalignedSlot_f64, op_sub_UnalignedSlot_i16, op_sub_UnalignedSlot_i32, op_sub_UnalignedSlot_isize,
    op_sub_UnalignedSlot_u16, op_sub_UnalignedSlot_u32, op_sub_UnalignedSlot_u8, op_sub_UnalignedSlot_usize,
};
use crate::src::objects::slots_atomic::AtomicSlot;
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
use crate::src::wasm::wasm_wrapper_cache::{
    WasmWrapperCache_ImportWrapperCacheKey_Free_Lambda, WasmWrapperCache_StackEntryWrapperCacheKey_Free_Lambda,
};

#[inline]
pub unsafe fn __make_heap_7a33(
    __first: *mut FastIterateArray_Entry,
    __last: *mut FastIterateArray_Entry,
    __comp: *mut FastIterateArray_Lambda,
) {
    let comp_ref: *mut FastIterateArray_Lambda = __comp;
    let n: isize = rt::ptr_diff(__last, __first);
    let assume_both_children: bool = false;
    // While it would be correct to always assume we have both children, in practice we observed this to be a performance
    // improvement only for arithmetic types.
    let sift_down_n: isize = if assume_both_children { if (n & 1) != 0 { n } else { n.wrapping_sub(1) } } else { n };
    if n > 1 {
        let mut start: isize = sift_down_n.wrapping_sub(2) / 2;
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
    let comp_ref: *mut OptimizingCompileOutputQueue_InstallGeneratedBuiltins_Lambda = __comp;
    let n = op_sub(__last, __first);
    let assume_both_children: bool = false;
    // While it would be correct to always assume we have both children, in practice we observed this to be a performance
    // improvement only for arithmetic types.
    let sift_down_n: isize = if assume_both_children { if (n & 1) != 0 { n } else { n.wrapping_sub(1) } } else { n };
    if n > 1 {
        let mut start: isize = sift_down_n.wrapping_sub(2) / 2;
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
    let comp_ref: *mut CodeGenerator_AssembleCode_Lambda = __comp;
    let n = op_sub___deque_iterator_933d_ref(__last, __first);
    let assume_both_children: bool = false;
    // While it would be correct to always assume we have both children, in practice we observed this to be a performance
    // improvement only for arithmetic types.
    let sift_down_n: isize = if assume_both_children { if (n & 1) != 0 { n } else { n.wrapping_sub(1) } } else { n };
    if n > 1 {
        let mut start: isize = sift_down_n.wrapping_sub(2) / 2;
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
    let comp_ref: *mut PendingDependencies_InstallAllPredictable_Lambda = __comp;
    let n: isize = rt::ptr_diff(__last, __first);
    let assume_both_children: bool = false;
    // While it would be correct to always assume we have both children, in practice we observed this to be a performance
    // improvement only for arithmetic types.
    let sift_down_n: isize = if assume_both_children { if (n & 1) != 0 { n } else { n.wrapping_sub(1) } } else { n };
    if n > 1 {
        let mut start: isize = sift_down_n.wrapping_sub(2) / 2;
        while start >= 0 {
            __sift_down_b235(__first, comp_ref, sift_down_n, start);
            start = start.wrapping_sub(1);
        }
    }
}

#[inline]
pub unsafe fn __make_heap_2058(__first: *mut i32, __last: *mut i32, __comp: *mut GraphBuilder_Run_Lambda) {
    let comp_ref: *mut GraphBuilder_Run_Lambda = __comp;
    let n: isize = rt::ptr_diff(__last, __first);
    let assume_both_children: bool = true;
    // While it would be correct to always assume we have both children, in practice we observed this to be a performance
    // improvement only for arithmetic types.
    let sift_down_n: isize = if assume_both_children { if (n & 1) != 0 { n } else { n.wrapping_sub(1) } } else { n };
    if n > 1 {
        let mut start: isize = sift_down_n.wrapping_sub(2) / 2;
        while start >= 0 {
            __sift_down_56a5(__first, comp_ref, sift_down_n, start);
            start = start.wrapping_sub(1);
        }
        __sift_up_1f51(__first, __last, __comp, n);
    }
}

#[inline]
pub unsafe fn __make_heap_6844(
    __first: *mut pair_usize_u32,
    __last: *mut pair_usize_u32,
    __comp: *mut op_shl_Lambda_307,
) {
    let comp_ref: *mut op_shl_Lambda_307 = __comp;
    let n: isize = rt::ptr_diff(__last, __first);
    let assume_both_children: bool = false;
    // While it would be correct to always assume we have both children, in practice we observed this to be a performance
    // improvement only for arithmetic types.
    let sift_down_n: isize = if assume_both_children { if (n & 1) != 0 { n } else { n.wrapping_sub(1) } } else { n };
    if n > 1 {
        let mut start: isize = sift_down_n.wrapping_sub(2) / 2;
        while start >= 0 {
            __sift_down_d132(__first, comp_ref, sift_down_n, start);
            start = start.wrapping_sub(1);
        }
    }
}

#[inline]
pub unsafe fn __make_heap_dbe7(
    __first: *mut pair_const_void_ptr_const_void_ptr,
    __last: *mut pair_const_void_ptr_const_void_ptr,
    __comp: *mut TracedHandles_GetNodeBounds_Lambda,
) {
    let comp_ref: *mut TracedHandles_GetNodeBounds_Lambda = __comp;
    let n: isize = rt::ptr_diff(__last, __first);
    let assume_both_children: bool = false;
    // While it would be correct to always assume we have both children, in practice we observed this to be a performance
    // improvement only for arithmetic types.
    let sift_down_n: isize = if assume_both_children { if (n & 1) != 0 { n } else { n.wrapping_sub(1) } } else { n };
    if n > 1 {
        let mut start: isize = sift_down_n.wrapping_sub(2) / 2;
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
    let comp_ref: *mut PrepareForSweepVisitor_VisitNormalPageSpace_Lambda_927 = __comp;
    let n: isize = rt::ptr_diff(__last, __first);
    let assume_both_children: bool = false;
    // While it would be correct to always assume we have both children, in practice we observed this to be a performance
    // improvement only for arithmetic types.
    let sift_down_n: isize = if assume_both_children { if (n & 1) != 0 { n } else { n.wrapping_sub(1) } } else { n };
    if n > 1 {
        let mut start: isize = sift_down_n.wrapping_sub(2) / 2;
        while start >= 0 {
            __sift_down_f75a(__first, comp_ref, sift_down_n, start);
            start = start.wrapping_sub(1);
        }
    }
}

#[inline]
pub unsafe fn __make_heap_f7d7(
    __first: *mut pair_usize_NormalPage_ptr,
    __last: *mut pair_usize_NormalPage_ptr,
    __comp: *mut MarkCompactCollector_CollectEvacuationCandidates_Lambda,
) {
    let comp_ref: *mut MarkCompactCollector_CollectEvacuationCandidates_Lambda = __comp;
    let n: isize = rt::ptr_diff(__last, __first);
    let assume_both_children: bool = false;
    // While it would be correct to always assume we have both children, in practice we observed this to be a performance
    // improvement only for arithmetic types.
    let sift_down_n: isize = if assume_both_children { if (n & 1) != 0 { n } else { n.wrapping_sub(1) } } else { n };
    if n > 1 {
        let mut start: isize = sift_down_n.wrapping_sub(2) / 2;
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
    let comp_ref: *mut ObjectStats_PrintJSON_Lambda_call_vector_ObjectData_Lambda = __comp;
    let n: isize = rt::ptr_diff(__last, __first);
    let assume_both_children: bool = false;
    // While it would be correct to always assume we have both children, in practice we observed this to be a performance
    // improvement only for arithmetic types.
    let sift_down_n: isize = if assume_both_children { if (n & 1) != 0 { n } else { n.wrapping_sub(1) } } else { n };
    if n > 1 {
        let mut start: isize = sift_down_n.wrapping_sub(2) / 2;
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
    let comp_ref: *mut HighestPostDominatingHole_16_Lambda = __comp;
    let n: isize = rt::ptr_diff(__last, __first);
    let assume_both_children: bool = false;
    // While it would be correct to always assume we have both children, in practice we observed this to be a performance
    // improvement only for arithmetic types.
    let sift_down_n: isize = if assume_both_children { if (n & 1) != 0 { n } else { n.wrapping_sub(1) } } else { n };
    if n > 1 {
        let mut start: isize = sift_down_n.wrapping_sub(2) / 2;
        while start >= 0 {
            __sift_down_8bfe(__first, comp_ref, sift_down_n, start);
            start = start.wrapping_sub(1);
        }
    }
}

#[inline]
pub unsafe fn __make_heap_719a(__first: AtomicSlot, __last: AtomicSlot, __comp: *mut SortIndices_Lambda) {
    let comp_ref: *mut SortIndices_Lambda = __comp;
    let n = crate::src::objects::slots_atomic::op_sub(__last, __first);
    let assume_both_children: bool = true;
    // While it would be correct to always assume we have both children, in practice we observed this to be a performance
    // improvement only for arithmetic types.
    let sift_down_n: i32 = if assume_both_children { if (n & 1) != 0 { n } else { n.wrapping_sub(1) } } else { n };
    if n > 1 {
        let mut start: i32 = sift_down_n.wrapping_sub(2) / 2;
        while start >= 0 {
            __sift_down_95c9(__first, comp_ref, sift_down_n, start);
            start = start.wrapping_sub(1);
        }
        __sift_up_8d46(__first, __last, __comp, n);
    }
}

#[inline]
pub unsafe fn __make_heap_d307(
    __first: *mut Handle_String_,
    __last: *mut Handle_String_,
    __comp: *mut Module_GetModuleNamespace_Lambda,
) {
    let comp_ref: *mut Module_GetModuleNamespace_Lambda = __comp;
    let n: isize = rt::ptr_diff(__last, __first);
    let assume_both_children: bool = false;
    // While it would be correct to always assume we have both children, in practice we observed this to be a performance
    // improvement only for arithmetic types.
    let sift_down_n: isize = if assume_both_children { if (n & 1) != 0 { n } else { n.wrapping_sub(1) } } else { n };
    if n > 1 {
        let mut start: isize = sift_down_n.wrapping_sub(2) / 2;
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
    let comp_ref: *mut CollectScopeTree_Lambda = __comp;
    let n: isize = rt::ptr_diff(__last, __first);
    let assume_both_children: bool = false;
    // While it would be correct to always assume we have both children, in practice we observed this to be a performance
    // improvement only for arithmetic types.
    let sift_down_n: isize = if assume_both_children { if (n & 1) != 0 { n } else { n.wrapping_sub(1) } } else { n };
    if n > 1 {
        let mut start: isize = sift_down_n.wrapping_sub(2) / 2;
        while start >= 0 {
            __sift_down_8bfc(__first, comp_ref, sift_down_n, start);
            start = start.wrapping_sub(1);
        }
    }
}

#[inline]
pub unsafe fn __make_heap_5d5e(
    __first: __wrap_iter_u32_ptr,
    __last: __wrap_iter_u32_ptr,
    __comp: *mut Serializer_OptimizeBackReferences_Lambda,
) {
    let comp_ref: *mut Serializer_OptimizeBackReferences_Lambda = __comp;
    let n = op_sub_u32_ptr(__last, __first);
    let assume_both_children: bool = true;
    // While it would be correct to always assume we have both children, in practice we observed this to be a performance
    // improvement only for arithmetic types.
    let sift_down_n: isize = if assume_both_children { if (n & 1) != 0 { n } else { n.wrapping_sub(1) } } else { n };
    if n > 1 {
        let mut start: isize = sift_down_n.wrapping_sub(2) / 2;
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
    let comp_ref: *mut BuiltinsSorter_SortClusters_Lambda_144 = __comp;
    let n: isize = rt::ptr_diff(__last, __first);
    let assume_both_children: bool = false;
    // While it would be correct to always assume we have both children, in practice we observed this to be a performance
    // improvement only for arithmetic types.
    let sift_down_n: isize = if assume_both_children { if (n & 1) != 0 { n } else { n.wrapping_sub(1) } } else { n };
    if n > 1 {
        let mut start: isize = sift_down_n.wrapping_sub(2) / 2;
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
    let comp_ref: *mut BuiltinsSorter_InitializeClusters_Lambda = __comp;
    let n: isize = rt::ptr_diff(__last, __first);
    let assume_both_children: bool = false;
    // While it would be correct to always assume we have both children, in practice we observed this to be a performance
    // improvement only for arithmetic types.
    let sift_down_n: isize = if assume_both_children { if (n & 1) != 0 { n } else { n.wrapping_sub(1) } } else { n };
    if n > 1 {
        let mut start: isize = sift_down_n.wrapping_sub(2) / 2;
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
    let comp_ref: *mut LiftoffStackSlots_SortInPushOrder_Lambda = __comp;
    let n: isize = rt::ptr_diff(__last, __first);
    let assume_both_children: bool = false;
    // While it would be correct to always assume we have both children, in practice we observed this to be a performance
    // improvement only for arithmetic types.
    let sift_down_n: isize = if assume_both_children { if (n & 1) != 0 { n } else { n.wrapping_sub(1) } } else { n };
    if n > 1 {
        let mut start: isize = sift_down_n.wrapping_sub(2) / 2;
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
    let comp_ref: *mut NativeModule_TransferNewOwnedCodeLocked_Lambda = __comp;
    let n: isize = rt::ptr_diff(__last, __first);
    let assume_both_children: bool = false;
    // While it would be correct to always assume we have both children, in practice we observed this to be a performance
    // improvement only for arithmetic types.
    let sift_down_n: isize = if assume_both_children { if (n & 1) != 0 { n } else { n.wrapping_sub(1) } } else { n };
    if n > 1 {
        let mut start: isize = sift_down_n.wrapping_sub(2) / 2;
        while start >= 0 {
            __sift_down_0398(__first, comp_ref, sift_down_n, start);
            start = start.wrapping_sub(1);
        }
    }
}

#[inline]
pub unsafe fn __make_heap_06e3(__first: *mut u32, __last: *mut u32, __comp: *mut ExternalReferenceList_ctor_Lambda) {
    let comp_ref: *mut ExternalReferenceList_ctor_Lambda = __comp;
    let n: isize = rt::ptr_diff(__last, __first);
    let assume_both_children: bool = true;
    // While it would be correct to always assume we have both children, in practice we observed this to be a performance
    // improvement only for arithmetic types.
    let sift_down_n: isize = if assume_both_children { if (n & 1) != 0 { n } else { n.wrapping_sub(1) } } else { n };
    if n > 1 {
        let mut start: isize = sift_down_n.wrapping_sub(2) / 2;
        while start >= 0 {
            __sift_down_dafd(__first, comp_ref, sift_down_n, start);
            start = start.wrapping_sub(1);
        }
        __sift_up_353b(__first, __last, __comp, n);
    }
}

#[inline]
pub unsafe fn __make_heap_2870(
    __first: *mut *mut WasmCode,
    __last: *mut *mut WasmCode,
    __comp: *mut WasmWrapperCache_StackEntryWrapperCacheKey_Free_Lambda,
) {
    let comp_ref: *mut WasmWrapperCache_StackEntryWrapperCacheKey_Free_Lambda = __comp;
    let n: isize = rt::ptr_diff(__last, __first);
    let assume_both_children: bool = false;
    // While it would be correct to always assume we have both children, in practice we observed this to be a performance
    // improvement only for arithmetic types.
    let sift_down_n: isize = if assume_both_children { if (n & 1) != 0 { n } else { n.wrapping_sub(1) } } else { n };
    if n > 1 {
        let mut start: isize = sift_down_n.wrapping_sub(2) / 2;
        while start >= 0 {
            __sift_down_0ba0(__first, comp_ref, sift_down_n, start);
            start = start.wrapping_sub(1);
        }
    }
}

#[inline]
pub unsafe fn __make_heap_b0ec(
    __first: *mut *mut WasmCode,
    __last: *mut *mut WasmCode,
    __comp: *mut WasmWrapperCache_ImportWrapperCacheKey_Free_Lambda,
) {
    let comp_ref: *mut WasmWrapperCache_ImportWrapperCacheKey_Free_Lambda = __comp;
    let n: isize = rt::ptr_diff(__last, __first);
    let assume_both_children: bool = false;
    // While it would be correct to always assume we have both children, in practice we observed this to be a performance
    // improvement only for arithmetic types.
    let sift_down_n: isize = if assume_both_children { if (n & 1) != 0 { n } else { n.wrapping_sub(1) } } else { n };
    if n > 1 {
        let mut start: isize = sift_down_n.wrapping_sub(2) / 2;
        while start >= 0 {
            __sift_down_1efb(__first, comp_ref, sift_down_n, start);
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
    let comp_ref: *mut Option<unsafe fn(*const BreakLocation, *const BreakLocation) -> bool> = __comp;
    let n: isize = rt::ptr_diff(__last, __first);
    let assume_both_children: bool = false;
    // While it would be correct to always assume we have both children, in practice we observed this to be a performance
    // improvement only for arithmetic types.
    let sift_down_n: isize = if assume_both_children { if (n & 1) != 0 { n } else { n.wrapping_sub(1) } } else { n };
    if n > 1 {
        let mut start: isize = sift_down_n.wrapping_sub(2) / 2;
        while start >= 0 {
            __sift_down_2584(__first, comp_ref, sift_down_n, start);
            start = start.wrapping_sub(1);
        }
    }
}

#[inline]
pub unsafe fn __make_heap_1349(
    __first: *mut CoverageBlock,
    __last: *mut CoverageBlock,
    __comp: *mut Option<unsafe fn(*const CoverageBlock, *const CoverageBlock) -> bool>,
) {
    let comp_ref: *mut Option<unsafe fn(*const CoverageBlock, *const CoverageBlock) -> bool> = __comp;
    let n: isize = rt::ptr_diff(__last, __first);
    let assume_both_children: bool = false;
    // While it would be correct to always assume we have both children, in practice we observed this to be a performance
    // improvement only for arithmetic types.
    let sift_down_n: isize = if assume_both_children { if (n & 1) != 0 { n } else { n.wrapping_sub(1) } } else { n };
    if n > 1 {
        let mut start: isize = sift_down_n.wrapping_sub(2) / 2;
        while start >= 0 {
            __sift_down_40a8(__first, comp_ref, sift_down_n, start);
            start = start.wrapping_sub(1);
        }
    }
}

#[inline]
pub unsafe fn __make_heap_4df3(
    __first: *mut *mut NormalPage,
    __last: *mut *mut NormalPage,
    __comp: *mut Option<unsafe fn(*const NormalPage, *const NormalPage) -> bool>,
) {
    let comp_ref: *mut Option<unsafe fn(*const NormalPage, *const NormalPage) -> bool> = __comp;
    let n: isize = rt::ptr_diff(__last, __first);
    let assume_both_children: bool = false;
    // While it would be correct to always assume we have both children, in practice we observed this to be a performance
    // improvement only for arithmetic types.
    let sift_down_n: isize = if assume_both_children { if (n & 1) != 0 { n } else { n.wrapping_sub(1) } } else { n };
    if n > 1 {
        let mut start: isize = sift_down_n.wrapping_sub(2) / 2;
        while start >= 0 {
            __sift_down_c29b(__first, comp_ref, sift_down_n, start);
            start = start.wrapping_sub(1);
        }
    }
}

#[inline]
pub unsafe fn __make_heap_0847(
    __first: *mut NumberFormatSpan,
    __last: *mut NumberFormatSpan,
    __comp: *mut Option<unsafe fn(*const NumberFormatSpan, *const NumberFormatSpan) -> bool>,
) {
    let comp_ref: *mut Option<unsafe fn(*const NumberFormatSpan, *const NumberFormatSpan) -> bool> = __comp;
    let n: isize = rt::ptr_diff(__last, __first);
    let assume_both_children: bool = false;
    // While it would be correct to always assume we have both children, in practice we observed this to be a performance
    // improvement only for arithmetic types.
    let sift_down_n: isize = if assume_both_children { if (n & 1) != 0 { n } else { n.wrapping_sub(1) } } else { n };
    if n > 1 {
        let mut start: isize = sift_down_n.wrapping_sub(2) / 2;
        while start >= 0 {
            __sift_down_e935(__first, comp_ref, sift_down_n, start);
            start = start.wrapping_sub(1);
        }
    }
}

#[inline]
pub unsafe fn __make_heap_2525(
    __first: *mut *mut MoveOperands,
    __last: *mut *mut MoveOperands,
    __comp: *mut Option<unsafe fn(*const MoveOperands, *const MoveOperands) -> bool>,
) {
    let comp_ref: *mut Option<unsafe fn(*const MoveOperands, *const MoveOperands) -> bool> = __comp;
    let n: isize = rt::ptr_diff(__last, __first);
    let assume_both_children: bool = false;
    // While it would be correct to always assume we have both children, in practice we observed this to be a performance
    // improvement only for arithmetic types.
    let sift_down_n: isize = if assume_both_children { if (n & 1) != 0 { n } else { n.wrapping_sub(1) } } else { n };
    if n > 1 {
        let mut start: isize = sift_down_n.wrapping_sub(2) / 2;
        while start >= 0 {
            __sift_down_9b1a(__first, comp_ref, sift_down_n, start);
            start = start.wrapping_sub(1);
        }
    }
}

#[inline]
pub unsafe fn __Cr___make_heap__ClassicAlgPolicy_fn_ref_f64_ptr_f64_ptr_f64_ptr_fn_ref_33_01430(
    __first: *mut f64,
    __last: *mut f64,
    __comp: *mut Option<unsafe fn(f64, f64) -> bool>,
) {
    let comp_ref: *mut Option<unsafe fn(f64, f64) -> bool> = __comp;
    let n: isize = rt::ptr_diff(__last, __first);
    let assume_both_children: bool = true;
    // While it would be correct to always assume we have both children, in practice we observed this to be a performance
    // improvement only for arithmetic types.
    let sift_down_n: isize = if assume_both_children { if (n & 1) != 0 { n } else { n.wrapping_sub(1) } } else { n };
    if n > 1 {
        let mut start: isize = sift_down_n.wrapping_sub(2) / 2;
        while start >= 0 {
            __sift_down_7e4e(__first, comp_ref, sift_down_n, start);
            start = start.wrapping_sub(1);
        }
        __Cr___sift_up__ClassicAlgPolicy_fn_ref_f64_ptr_f64_ptr_f64_ptr_fn_ref_isize_32_d8af0(
            __first, __last, __comp, n,
        );
    }
}

#[inline]
pub unsafe fn __make_heap_c1fd(
    __first: UnalignedSlot_f64,
    __last: UnalignedSlot_f64,
    __comp: *mut Option<unsafe fn(f64, f64) -> bool>,
) {
    let comp_ref: *mut Option<unsafe fn(f64, f64) -> bool> = __comp;
    let n = op_sub_UnalignedSlot_f64(__last, __first);
    let assume_both_children: bool = true;
    // While it would be correct to always assume we have both children, in practice we observed this to be a performance
    // improvement only for arithmetic types.
    let sift_down_n: i32 = if assume_both_children { if (n & 1) != 0 { n } else { n.wrapping_sub(1) } } else { n };
    if n > 1 {
        let mut start: i32 = sift_down_n.wrapping_sub(2) / 2;
        while start >= 0 {
            __sift_down_751c(__first, comp_ref, sift_down_n, start);
            start = start.wrapping_sub(1);
        }
        __sift_up_c754(__first, __last, __comp, n);
    }
}

#[inline]
pub unsafe fn __Cr___make_heap__ClassicAlgPolicy_fn_ref_f32_ptr_f32_ptr_f32_ptr_fn_ref_33_cbe1f(
    __first: *mut f32,
    __last: *mut f32,
    __comp: *mut Option<unsafe fn(f32, f32) -> bool>,
) {
    let comp_ref: *mut Option<unsafe fn(f32, f32) -> bool> = __comp;
    let n: isize = rt::ptr_diff(__last, __first);
    let assume_both_children: bool = true;
    // While it would be correct to always assume we have both children, in practice we observed this to be a performance
    // improvement only for arithmetic types.
    let sift_down_n: isize = if assume_both_children { if (n & 1) != 0 { n } else { n.wrapping_sub(1) } } else { n };
    if n > 1 {
        let mut start: isize = sift_down_n.wrapping_sub(2) / 2;
        while start >= 0 {
            __sift_down_87cf(__first, comp_ref, sift_down_n, start);
            start = start.wrapping_sub(1);
        }
        __Cr___sift_up__ClassicAlgPolicy_fn_ref_f32_ptr_f32_ptr_f32_ptr_fn_ref_isize_32_cd8c8(
            __first, __last, __comp, n,
        );
    }
}

#[inline]
pub unsafe fn __make_heap_a23f(
    __first: UnalignedSlot_f32,
    __last: UnalignedSlot_f32,
    __comp: *mut Option<unsafe fn(f32, f32) -> bool>,
) {
    let comp_ref: *mut Option<unsafe fn(f32, f32) -> bool> = __comp;
    let n = op_sub_UnalignedSlot_f32(__last, __first);
    let assume_both_children: bool = true;
    // While it would be correct to always assume we have both children, in practice we observed this to be a performance
    // improvement only for arithmetic types.
    let sift_down_n: i32 = if assume_both_children { if (n & 1) != 0 { n } else { n.wrapping_sub(1) } } else { n };
    if n > 1 {
        let mut start: i32 = sift_down_n.wrapping_sub(2) / 2;
        while start >= 0 {
            __sift_down_5512(__first, comp_ref, sift_down_n, start);
            start = start.wrapping_sub(1);
        }
        __sift_up_23b5(__first, __last, __comp, n);
    }
}

#[inline]
pub unsafe fn __Cr___make_heap__ClassicAlgPolicy_fn_ref_i32_ptr_i32_ptr_i32_ptr_fn_ref_33_ffb32(
    __first: *mut i32,
    __last: *mut i32,
    __comp: *mut Option<unsafe fn(i32, i32) -> bool>,
) {
    let comp_ref: *mut Option<unsafe fn(i32, i32) -> bool> = __comp;
    let n: isize = rt::ptr_diff(__last, __first);
    let assume_both_children: bool = true;
    // While it would be correct to always assume we have both children, in practice we observed this to be a performance
    // improvement only for arithmetic types.
    let sift_down_n: isize = if assume_both_children { if (n & 1) != 0 { n } else { n.wrapping_sub(1) } } else { n };
    if n > 1 {
        let mut start: isize = sift_down_n.wrapping_sub(2) / 2;
        while start >= 0 {
            __sift_down_0ed6(__first, comp_ref, sift_down_n, start);
            start = start.wrapping_sub(1);
        }
        __Cr___sift_up__ClassicAlgPolicy_fn_ref_i32_ptr_i32_ptr_i32_ptr_fn_ref_isize_32_fe4f3(
            __first, __last, __comp, n,
        );
    }
}

#[inline]
pub unsafe fn __make_heap_c0a1(
    __first: UnalignedSlot_i32,
    __last: UnalignedSlot_i32,
    __comp: *mut Option<unsafe fn(i32, i32) -> bool>,
) {
    let comp_ref: *mut Option<unsafe fn(i32, i32) -> bool> = __comp;
    let n = op_sub_UnalignedSlot_i32(__last, __first);
    let assume_both_children: bool = true;
    // While it would be correct to always assume we have both children, in practice we observed this to be a performance
    // improvement only for arithmetic types.
    let sift_down_n: i32 = if assume_both_children { if (n & 1) != 0 { n } else { n.wrapping_sub(1) } } else { n };
    if n > 1 {
        let mut start: i32 = sift_down_n.wrapping_sub(2) / 2;
        while start >= 0 {
            __sift_down_561d(__first, comp_ref, sift_down_n, start);
            start = start.wrapping_sub(1);
        }
        __sift_up_7e57(__first, __last, __comp, n);
    }
}

#[inline]
pub unsafe fn __make_heap_0232(
    __first: *mut isize,
    __last: *mut isize,
    __comp: *mut Option<unsafe fn(isize, isize) -> bool>,
) {
    let comp_ref: *mut Option<unsafe fn(isize, isize) -> bool> = __comp;
    let n: isize = rt::ptr_diff(__last, __first);
    let assume_both_children: bool = true;
    // While it would be correct to always assume we have both children, in practice we observed this to be a performance
    // improvement only for arithmetic types.
    let sift_down_n: isize = if assume_both_children { if (n & 1) != 0 { n } else { n.wrapping_sub(1) } } else { n };
    if n > 1 {
        let mut start: isize = sift_down_n.wrapping_sub(2) / 2;
        while start >= 0 {
            __sift_down_3909(__first, comp_ref, sift_down_n, start);
            start = start.wrapping_sub(1);
        }
        __sift_up_be31(__first, __last, __comp, n);
    }
}

#[inline]
pub unsafe fn __make_heap_5f7d(
    __first: UnalignedSlot_isize,
    __last: UnalignedSlot_isize,
    __comp: *mut Option<unsafe fn(isize, isize) -> bool>,
) {
    let comp_ref: *mut Option<unsafe fn(isize, isize) -> bool> = __comp;
    let n = op_sub_UnalignedSlot_isize(__last, __first);
    let assume_both_children: bool = true;
    // While it would be correct to always assume we have both children, in practice we observed this to be a performance
    // improvement only for arithmetic types.
    let sift_down_n: i32 = if assume_both_children { if (n & 1) != 0 { n } else { n.wrapping_sub(1) } } else { n };
    if n > 1 {
        let mut start: i32 = sift_down_n.wrapping_sub(2) / 2;
        while start >= 0 {
            __sift_down_80f3(__first, comp_ref, sift_down_n, start);
            start = start.wrapping_sub(1);
        }
        __sift_up_038f(__first, __last, __comp, n);
    }
}

#[inline]
pub unsafe fn __Cr___make_heap__ClassicAlgPolicy_fn_ref_i16_ptr_i16_ptr_i16_ptr_fn_ref_33_3fed8(
    __first: *mut i16,
    __last: *mut i16,
    __comp: *mut Option<unsafe fn(i16, i16) -> bool>,
) {
    let comp_ref: *mut Option<unsafe fn(i16, i16) -> bool> = __comp;
    let n: isize = rt::ptr_diff(__last, __first);
    let assume_both_children: bool = true;
    // While it would be correct to always assume we have both children, in practice we observed this to be a performance
    // improvement only for arithmetic types.
    let sift_down_n: isize = if assume_both_children { if (n & 1) != 0 { n } else { n.wrapping_sub(1) } } else { n };
    if n > 1 {
        let mut start: isize = sift_down_n.wrapping_sub(2) / 2;
        while start >= 0 {
            __sift_down_2024(__first, comp_ref, sift_down_n, start);
            start = start.wrapping_sub(1);
        }
        __Cr___sift_up__ClassicAlgPolicy_fn_ref_i16_ptr_i16_ptr_i16_ptr_fn_ref_isize_32_4098c(
            __first, __last, __comp, n,
        );
    }
}

#[inline]
pub unsafe fn __make_heap_49ce(
    __first: UnalignedSlot_i16,
    __last: UnalignedSlot_i16,
    __comp: *mut Option<unsafe fn(i16, i16) -> bool>,
) {
    let comp_ref: *mut Option<unsafe fn(i16, i16) -> bool> = __comp;
    let n = op_sub_UnalignedSlot_i16(__last, __first);
    let assume_both_children: bool = true;
    // While it would be correct to always assume we have both children, in practice we observed this to be a performance
    // improvement only for arithmetic types.
    let sift_down_n: i32 = if assume_both_children { if (n & 1) != 0 { n } else { n.wrapping_sub(1) } } else { n };
    if n > 1 {
        let mut start: i32 = sift_down_n.wrapping_sub(2) / 2;
        while start >= 0 {
            __sift_down_62d5(__first, comp_ref, sift_down_n, start);
            start = start.wrapping_sub(1);
        }
        __sift_up_3c43(__first, __last, __comp, n);
    }
}

#[inline]
pub unsafe fn __Cr___make_heap__ClassicAlgPolicy_fn_ref_i8_ptr_i8_ptr_i8_ptr_fn_ref_33_f6102(
    __first: *mut i8,
    __last: *mut i8,
    __comp: *mut Option<unsafe fn(i8, i8) -> bool>,
) {
    let comp_ref: *mut Option<unsafe fn(i8, i8) -> bool> = __comp;
    let n: isize = rt::ptr_diff(__last, __first);
    let assume_both_children: bool = true;
    // While it would be correct to always assume we have both children, in practice we observed this to be a performance
    // improvement only for arithmetic types.
    let sift_down_n: isize = if assume_both_children { if (n & 1) != 0 { n } else { n.wrapping_sub(1) } } else { n };
    if n > 1 {
        let mut start: isize = sift_down_n.wrapping_sub(2) / 2;
        while start >= 0 {
            __sift_down_0592(__first, comp_ref, sift_down_n, start);
            start = start.wrapping_sub(1);
        }
        __Cr___sift_up__ClassicAlgPolicy_fn_ref_i8_ptr_i8_ptr_i8_ptr_fn_ref_isize_32_f7040(__first, __last, __comp, n);
    }
}

#[inline]
pub unsafe fn __make_heap_624e(
    __first: UnalignedSlot_i8,
    __last: UnalignedSlot_i8,
    __comp: *mut Option<unsafe fn(i8, i8) -> bool>,
) {
    let comp_ref: *mut Option<unsafe fn(i8, i8) -> bool> = __comp;
    let n = crate::src::objects::slots::op_sub(__last, __first);
    let assume_both_children: bool = true;
    // While it would be correct to always assume we have both children, in practice we observed this to be a performance
    // improvement only for arithmetic types.
    let sift_down_n: i32 = if assume_both_children { if (n & 1) != 0 { n } else { n.wrapping_sub(1) } } else { n };
    if n > 1 {
        let mut start: i32 = sift_down_n.wrapping_sub(2) / 2;
        while start >= 0 {
            __sift_down_ca33(__first, comp_ref, sift_down_n, start);
            start = start.wrapping_sub(1);
        }
        __sift_up_3145(__first, __last, __comp, n);
    }
}

#[inline]
pub unsafe fn __Cr___make_heap__ClassicAlgPolicy_fn_ref_u8_ptr_u8_ptr_u8_ptr_fn_ref_33_e21e2(
    __first: *mut u8,
    __last: *mut u8,
    __comp: *mut Option<unsafe fn(u8, u8) -> bool>,
) {
    let comp_ref: *mut Option<unsafe fn(u8, u8) -> bool> = __comp;
    let n: isize = rt::ptr_diff(__last, __first);
    let assume_both_children: bool = true;
    // While it would be correct to always assume we have both children, in practice we observed this to be a performance
    // improvement only for arithmetic types.
    let sift_down_n: isize = if assume_both_children { if (n & 1) != 0 { n } else { n.wrapping_sub(1) } } else { n };
    if n > 1 {
        let mut start: isize = sift_down_n.wrapping_sub(2) / 2;
        while start >= 0 {
            __sift_down_72b7(__first, comp_ref, sift_down_n, start);
            start = start.wrapping_sub(1);
        }
        __Cr___sift_up__ClassicAlgPolicy_fn_ref_u8_ptr_u8_ptr_u8_ptr_fn_ref_isize_32_6d346(__first, __last, __comp, n);
    }
}

#[inline]
pub unsafe fn __make_heap_cc2a(
    __first: UnalignedSlot_u8,
    __last: UnalignedSlot_u8,
    __comp: *mut Option<unsafe fn(u8, u8) -> bool>,
) {
    let comp_ref: *mut Option<unsafe fn(u8, u8) -> bool> = __comp;
    let n = op_sub_UnalignedSlot_u8(__last, __first);
    let assume_both_children: bool = true;
    // While it would be correct to always assume we have both children, in practice we observed this to be a performance
    // improvement only for arithmetic types.
    let sift_down_n: i32 = if assume_both_children { if (n & 1) != 0 { n } else { n.wrapping_sub(1) } } else { n };
    if n > 1 {
        let mut start: i32 = sift_down_n.wrapping_sub(2) / 2;
        while start >= 0 {
            __sift_down_c293(__first, comp_ref, sift_down_n, start);
            start = start.wrapping_sub(1);
        }
        __sift_up_18b6(__first, __last, __comp, n);
    }
}

#[inline]
pub unsafe fn __Cr___make_heap__ClassicAlgPolicy_fn_ref_u32_ptr_u32_ptr_u32_ptr_fn_ref_33_67a96(
    __first: *mut u32,
    __last: *mut u32,
    __comp: *mut Option<unsafe fn(u32, u32) -> bool>,
) {
    let comp_ref: *mut Option<unsafe fn(u32, u32) -> bool> = __comp;
    let n: isize = rt::ptr_diff(__last, __first);
    let assume_both_children: bool = true;
    // While it would be correct to always assume we have both children, in practice we observed this to be a performance
    // improvement only for arithmetic types.
    let sift_down_n: isize = if assume_both_children { if (n & 1) != 0 { n } else { n.wrapping_sub(1) } } else { n };
    if n > 1 {
        let mut start: isize = sift_down_n.wrapping_sub(2) / 2;
        while start >= 0 {
            __sift_down_82bc(__first, comp_ref, sift_down_n, start);
            start = start.wrapping_sub(1);
        }
        __Cr___sift_up__ClassicAlgPolicy_fn_ref_u32_ptr_u32_ptr_u32_ptr_fn_ref_isize_32_d2e97(
            __first, __last, __comp, n,
        );
    }
}

#[inline]
pub unsafe fn __make_heap_93c3(
    __first: UnalignedSlot_u32,
    __last: UnalignedSlot_u32,
    __comp: *mut Option<unsafe fn(u32, u32) -> bool>,
) {
    let comp_ref: *mut Option<unsafe fn(u32, u32) -> bool> = __comp;
    let n = op_sub_UnalignedSlot_u32(__last, __first);
    let assume_both_children: bool = true;
    // While it would be correct to always assume we have both children, in practice we observed this to be a performance
    // improvement only for arithmetic types.
    let sift_down_n: i32 = if assume_both_children { if (n & 1) != 0 { n } else { n.wrapping_sub(1) } } else { n };
    if n > 1 {
        let mut start: i32 = sift_down_n.wrapping_sub(2) / 2;
        while start >= 0 {
            __sift_down_36bd(__first, comp_ref, sift_down_n, start);
            start = start.wrapping_sub(1);
        }
        __sift_up_744d(__first, __last, __comp, n);
    }
}

#[inline]
pub unsafe fn __make_heap_708b(
    __first: *mut usize,
    __last: *mut usize,
    __comp: *mut Option<unsafe fn(usize, usize) -> bool>,
) {
    let comp_ref: *mut Option<unsafe fn(usize, usize) -> bool> = __comp;
    let n: isize = rt::ptr_diff(__last, __first);
    let assume_both_children: bool = true;
    // While it would be correct to always assume we have both children, in practice we observed this to be a performance
    // improvement only for arithmetic types.
    let sift_down_n: isize = if assume_both_children { if (n & 1) != 0 { n } else { n.wrapping_sub(1) } } else { n };
    if n > 1 {
        let mut start: isize = sift_down_n.wrapping_sub(2) / 2;
        while start >= 0 {
            __sift_down_b23c(__first, comp_ref, sift_down_n, start);
            start = start.wrapping_sub(1);
        }
        __sift_up_509c(__first, __last, __comp, n);
    }
}

#[inline]
pub unsafe fn __make_heap_8b34(
    __first: UnalignedSlot_usize,
    __last: UnalignedSlot_usize,
    __comp: *mut Option<unsafe fn(usize, usize) -> bool>,
) {
    let comp_ref: *mut Option<unsafe fn(usize, usize) -> bool> = __comp;
    let n = op_sub_UnalignedSlot_usize(__last, __first);
    let assume_both_children: bool = true;
    // While it would be correct to always assume we have both children, in practice we observed this to be a performance
    // improvement only for arithmetic types.
    let sift_down_n: i32 = if assume_both_children { if (n & 1) != 0 { n } else { n.wrapping_sub(1) } } else { n };
    if n > 1 {
        let mut start: i32 = sift_down_n.wrapping_sub(2) / 2;
        while start >= 0 {
            __sift_down_b673(__first, comp_ref, sift_down_n, start);
            start = start.wrapping_sub(1);
        }
        __sift_up_06a9(__first, __last, __comp, n);
    }
}

#[inline]
pub unsafe fn __Cr___make_heap__ClassicAlgPolicy_fn_ref_f64_ptr_f64_ptr_f64_ptr_fn_ref_33_62d50(
    __first: *mut f64,
    __last: *mut f64,
    __comp: *mut Option<unsafe fn(u16, u16) -> bool>,
) {
    let comp_ref: *mut Option<unsafe fn(u16, u16) -> bool> = __comp;
    let n: isize = rt::ptr_diff(__last, __first);
    let assume_both_children: bool = true;
    // While it would be correct to always assume we have both children, in practice we observed this to be a performance
    // improvement only for arithmetic types.
    let sift_down_n: isize = if assume_both_children { if (n & 1) != 0 { n } else { n.wrapping_sub(1) } } else { n };
    if n > 1 {
        let mut start: isize = sift_down_n.wrapping_sub(2) / 2;
        while start >= 0 {
            __sift_down_6057(__first, comp_ref, sift_down_n, start);
            start = start.wrapping_sub(1);
        }
        __Cr___sift_up__ClassicAlgPolicy_fn_ref_f64_ptr_f64_ptr_f64_ptr_fn_ref_isize_32_44a9f(
            __first, __last, __comp, n,
        );
    }
}

#[inline]
pub unsafe fn __Cr___make_heap__ClassicAlgPolicy_fn_ref_f32_ptr_f32_ptr_f32_ptr_fn_ref_33_72def(
    __first: *mut f32,
    __last: *mut f32,
    __comp: *mut Option<unsafe fn(u16, u16) -> bool>,
) {
    let comp_ref: *mut Option<unsafe fn(u16, u16) -> bool> = __comp;
    let n: isize = rt::ptr_diff(__last, __first);
    let assume_both_children: bool = true;
    // While it would be correct to always assume we have both children, in practice we observed this to be a performance
    // improvement only for arithmetic types.
    let sift_down_n: isize = if assume_both_children { if (n & 1) != 0 { n } else { n.wrapping_sub(1) } } else { n };
    if n > 1 {
        let mut start: isize = sift_down_n.wrapping_sub(2) / 2;
        while start >= 0 {
            __sift_down_1c40(__first, comp_ref, sift_down_n, start);
            start = start.wrapping_sub(1);
        }
        __Cr___sift_up__ClassicAlgPolicy_fn_ref_f32_ptr_f32_ptr_f32_ptr_fn_ref_isize_32_8dfd8(
            __first, __last, __comp, n,
        );
    }
}

#[inline]
pub unsafe fn __Cr___make_heap__ClassicAlgPolicy_fn_ref_i32_ptr_i32_ptr_i32_ptr_fn_ref_33_e9b5d(
    __first: *mut i32,
    __last: *mut i32,
    __comp: *mut Option<unsafe fn(u16, u16) -> bool>,
) {
    let comp_ref: *mut Option<unsafe fn(u16, u16) -> bool> = __comp;
    let n: isize = rt::ptr_diff(__last, __first);
    let assume_both_children: bool = true;
    // While it would be correct to always assume we have both children, in practice we observed this to be a performance
    // improvement only for arithmetic types.
    let sift_down_n: isize = if assume_both_children { if (n & 1) != 0 { n } else { n.wrapping_sub(1) } } else { n };
    if n > 1 {
        let mut start: isize = sift_down_n.wrapping_sub(2) / 2;
        while start >= 0 {
            __sift_down_8d11(__first, comp_ref, sift_down_n, start);
            start = start.wrapping_sub(1);
        }
        __Cr___sift_up__ClassicAlgPolicy_fn_ref_i32_ptr_i32_ptr_i32_ptr_fn_ref_isize_32_c89aa(
            __first, __last, __comp, n,
        );
    }
}

#[inline]
pub unsafe fn __make_heap_239c(
    __first: *mut isize,
    __last: *mut isize,
    __comp: *mut Option<unsafe fn(u16, u16) -> bool>,
) {
    let comp_ref: *mut Option<unsafe fn(u16, u16) -> bool> = __comp;
    let n: isize = rt::ptr_diff(__last, __first);
    let assume_both_children: bool = true;
    // While it would be correct to always assume we have both children, in practice we observed this to be a performance
    // improvement only for arithmetic types.
    let sift_down_n: isize = if assume_both_children { if (n & 1) != 0 { n } else { n.wrapping_sub(1) } } else { n };
    if n > 1 {
        let mut start: isize = sift_down_n.wrapping_sub(2) / 2;
        while start >= 0 {
            __sift_down_d319(__first, comp_ref, sift_down_n, start);
            start = start.wrapping_sub(1);
        }
        __sift_up_49c0(__first, __last, __comp, n);
    }
}

#[inline]
pub unsafe fn __Cr___make_heap__ClassicAlgPolicy_fn_ref_i16_ptr_i16_ptr_i16_ptr_fn_ref_33_92106(
    __first: *mut i16,
    __last: *mut i16,
    __comp: *mut Option<unsafe fn(u16, u16) -> bool>,
) {
    let comp_ref: *mut Option<unsafe fn(u16, u16) -> bool> = __comp;
    let n: isize = rt::ptr_diff(__last, __first);
    let assume_both_children: bool = true;
    // While it would be correct to always assume we have both children, in practice we observed this to be a performance
    // improvement only for arithmetic types.
    let sift_down_n: isize = if assume_both_children { if (n & 1) != 0 { n } else { n.wrapping_sub(1) } } else { n };
    if n > 1 {
        let mut start: isize = sift_down_n.wrapping_sub(2) / 2;
        while start >= 0 {
            __sift_down_55f8(__first, comp_ref, sift_down_n, start);
            start = start.wrapping_sub(1);
        }
        __Cr___sift_up__ClassicAlgPolicy_fn_ref_i16_ptr_i16_ptr_i16_ptr_fn_ref_isize_32_cfa7b(
            __first, __last, __comp, n,
        );
    }
}

#[inline]
pub unsafe fn __Cr___make_heap__ClassicAlgPolicy_fn_ref_i8_ptr_i8_ptr_i8_ptr_fn_ref_33_b8152(
    __first: *mut i8,
    __last: *mut i8,
    __comp: *mut Option<unsafe fn(u16, u16) -> bool>,
) {
    let comp_ref: *mut Option<unsafe fn(u16, u16) -> bool> = __comp;
    let n: isize = rt::ptr_diff(__last, __first);
    let assume_both_children: bool = true;
    // While it would be correct to always assume we have both children, in practice we observed this to be a performance
    // improvement only for arithmetic types.
    let sift_down_n: isize = if assume_both_children { if (n & 1) != 0 { n } else { n.wrapping_sub(1) } } else { n };
    if n > 1 {
        let mut start: isize = sift_down_n.wrapping_sub(2) / 2;
        while start >= 0 {
            __sift_down_9196(__first, comp_ref, sift_down_n, start);
            start = start.wrapping_sub(1);
        }
        __Cr___sift_up__ClassicAlgPolicy_fn_ref_i8_ptr_i8_ptr_i8_ptr_fn_ref_isize_32_4062b(__first, __last, __comp, n);
    }
}

#[inline]
pub unsafe fn __Cr___make_heap__ClassicAlgPolicy_fn_ref_u8_ptr_u8_ptr_u8_ptr_fn_ref_33_011df(
    __first: *mut u8,
    __last: *mut u8,
    __comp: *mut Option<unsafe fn(u16, u16) -> bool>,
) {
    let comp_ref: *mut Option<unsafe fn(u16, u16) -> bool> = __comp;
    let n: isize = rt::ptr_diff(__last, __first);
    let assume_both_children: bool = true;
    // While it would be correct to always assume we have both children, in practice we observed this to be a performance
    // improvement only for arithmetic types.
    let sift_down_n: isize = if assume_both_children { if (n & 1) != 0 { n } else { n.wrapping_sub(1) } } else { n };
    if n > 1 {
        let mut start: isize = sift_down_n.wrapping_sub(2) / 2;
        while start >= 0 {
            __sift_down_d51a(__first, comp_ref, sift_down_n, start);
            start = start.wrapping_sub(1);
        }
        __Cr___sift_up__ClassicAlgPolicy_fn_ref_u8_ptr_u8_ptr_u8_ptr_fn_ref_isize_32_d49b8(__first, __last, __comp, n);
    }
}

#[inline]
pub unsafe fn __Cr___make_heap__ClassicAlgPolicy_fn_ref_u32_ptr_u32_ptr_u32_ptr_fn_ref_33_b90e1(
    __first: *mut u32,
    __last: *mut u32,
    __comp: *mut Option<unsafe fn(u16, u16) -> bool>,
) {
    let comp_ref: *mut Option<unsafe fn(u16, u16) -> bool> = __comp;
    let n: isize = rt::ptr_diff(__last, __first);
    let assume_both_children: bool = true;
    // While it would be correct to always assume we have both children, in practice we observed this to be a performance
    // improvement only for arithmetic types.
    let sift_down_n: isize = if assume_both_children { if (n & 1) != 0 { n } else { n.wrapping_sub(1) } } else { n };
    if n > 1 {
        let mut start: isize = sift_down_n.wrapping_sub(2) / 2;
        while start >= 0 {
            __sift_down_4ac2(__first, comp_ref, sift_down_n, start);
            start = start.wrapping_sub(1);
        }
        __Cr___sift_up__ClassicAlgPolicy_fn_ref_u32_ptr_u32_ptr_u32_ptr_fn_ref_isize_32_4f6e8(
            __first, __last, __comp, n,
        );
    }
}

#[inline]
pub unsafe fn __make_heap_b1be(
    __first: *mut usize,
    __last: *mut usize,
    __comp: *mut Option<unsafe fn(u16, u16) -> bool>,
) {
    let comp_ref: *mut Option<unsafe fn(u16, u16) -> bool> = __comp;
    let n: isize = rt::ptr_diff(__last, __first);
    let assume_both_children: bool = true;
    // While it would be correct to always assume we have both children, in practice we observed this to be a performance
    // improvement only for arithmetic types.
    let sift_down_n: isize = if assume_both_children { if (n & 1) != 0 { n } else { n.wrapping_sub(1) } } else { n };
    if n > 1 {
        let mut start: isize = sift_down_n.wrapping_sub(2) / 2;
        while start >= 0 {
            __sift_down_812c(__first, comp_ref, sift_down_n, start);
            start = start.wrapping_sub(1);
        }
        __sift_up_90b1(__first, __last, __comp, n);
    }
}

#[inline]
pub unsafe fn __make_heap__ClassicAlgPolicy_fn_ref_u16_ptr(
    __first: *mut u16,
    __last: *mut u16,
    __comp: *mut Option<unsafe fn(u16, u16) -> bool>,
) {
    let comp_ref: *mut Option<unsafe fn(u16, u16) -> bool> = __comp;
    let n: isize = rt::ptr_diff(__last, __first);
    let assume_both_children: bool = true;
    // While it would be correct to always assume we have both children, in practice we observed this to be a performance
    // improvement only for arithmetic types.
    let sift_down_n: isize = if assume_both_children { if (n & 1) != 0 { n } else { n.wrapping_sub(1) } } else { n };
    if n > 1 {
        let mut start: isize = sift_down_n.wrapping_sub(2) / 2;
        while start >= 0 {
            __sift_down_0c23(__first, comp_ref, sift_down_n, start);
            start = start.wrapping_sub(1);
        }
        __sift_up__ClassicAlgPolicy_fn_ref_u16_ptr(__first, __last, __comp, n);
    }
}

#[inline]
pub unsafe fn __make_heap_b0ea(
    __first: UnalignedSlot_u16,
    __last: UnalignedSlot_u16,
    __comp: *mut Option<unsafe fn(u16, u16) -> bool>,
) {
    let comp_ref: *mut Option<unsafe fn(u16, u16) -> bool> = __comp;
    let n = op_sub_UnalignedSlot_u16(__last, __first);
    let assume_both_children: bool = true;
    // While it would be correct to always assume we have both children, in practice we observed this to be a performance
    // improvement only for arithmetic types.
    let sift_down_n: i32 = if assume_both_children { if (n & 1) != 0 { n } else { n.wrapping_sub(1) } } else { n };
    if n > 1 {
        let mut start: i32 = sift_down_n.wrapping_sub(2) / 2;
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
    __comp: *mut __less,
) {
    let comp_ref: *mut __less = __comp;
    let n: isize = rt::ptr_diff(__last, __first);
    let assume_both_children: bool = false;
    // While it would be correct to always assume we have both children, in practice we observed this to be a performance
    // improvement only for arithmetic types.
    let sift_down_n: isize = if assume_both_children { if (n & 1) != 0 { n } else { n.wrapping_sub(1) } } else { n };
    if n > 1 {
        let mut start: isize = sift_down_n.wrapping_sub(2) / 2;
        while start >= 0 {
            __sift_down_7720(__first, comp_ref, sift_down_n, start);
            start = start.wrapping_sub(1);
        }
    }
}

#[inline]
pub unsafe fn __make_heap_3be2(__first: *mut pair_usize_usize, __last: *mut pair_usize_usize, __comp: *mut __less) {
    let comp_ref: *mut __less = __comp;
    let n: isize = rt::ptr_diff(__last, __first);
    let assume_both_children: bool = false;
    // While it would be correct to always assume we have both children, in practice we observed this to be a performance
    // improvement only for arithmetic types.
    let sift_down_n: isize = if assume_both_children { if (n & 1) != 0 { n } else { n.wrapping_sub(1) } } else { n };
    if n > 1 {
        let mut start: isize = sift_down_n.wrapping_sub(2) / 2;
        while start >= 0 {
            __sift_down_0f57(__first, comp_ref, sift_down_n, start);
            start = start.wrapping_sub(1);
        }
    }
}

#[inline]
pub unsafe fn __make_heap_173d(__first: *mut string, __last: *mut string, __comp: *mut __less) {
    let comp_ref: *mut __less = __comp;
    let n: isize = rt::ptr_diff(__last, __first);
    let assume_both_children: bool = false;
    // While it would be correct to always assume we have both children, in practice we observed this to be a performance
    // improvement only for arithmetic types.
    let sift_down_n: isize = if assume_both_children { if (n & 1) != 0 { n } else { n.wrapping_sub(1) } } else { n };
    if n > 1 {
        let mut start: isize = sift_down_n.wrapping_sub(2) / 2;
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
    __comp: *mut __less,
) {
    let comp_ref: *mut __less = __comp;
    let n: isize = rt::ptr_diff(__last, __first);
    let assume_both_children: bool = false;
    // While it would be correct to always assume we have both children, in practice we observed this to be a performance
    // improvement only for arithmetic types.
    let sift_down_n: isize = if assume_both_children { if (n & 1) != 0 { n } else { n.wrapping_sub(1) } } else { n };
    if n > 1 {
        let mut start: isize = sift_down_n.wrapping_sub(2) / 2;
        while start >= 0 {
            __sift_down_a69f(__first, comp_ref, sift_down_n, start);
            start = start.wrapping_sub(1);
        }
    }
}

#[inline]
pub unsafe fn __make_heap_e590(__first: UnalignedSlot_f64, __last: UnalignedSlot_f64, __comp: *mut __less) {
    let comp_ref: *mut __less = __comp;
    let n = op_sub_UnalignedSlot_f64(__last, __first);
    let assume_both_children: bool = true;
    // While it would be correct to always assume we have both children, in practice we observed this to be a performance
    // improvement only for arithmetic types.
    let sift_down_n: i32 = if assume_both_children { if (n & 1) != 0 { n } else { n.wrapping_sub(1) } } else { n };
    if n > 1 {
        let mut start: i32 = sift_down_n.wrapping_sub(2) / 2;
        while start >= 0 {
            __sift_down_635d(__first, comp_ref, sift_down_n, start);
            start = start.wrapping_sub(1);
        }
        __sift_up_5e17(__first, __last, __comp, n);
    }
}

#[inline]
pub unsafe fn __make_heap_5117(__first: UnalignedSlot_f32, __last: UnalignedSlot_f32, __comp: *mut __less) {
    let comp_ref: *mut __less = __comp;
    let n = op_sub_UnalignedSlot_f32(__last, __first);
    let assume_both_children: bool = true;
    // While it would be correct to always assume we have both children, in practice we observed this to be a performance
    // improvement only for arithmetic types.
    let sift_down_n: i32 = if assume_both_children { if (n & 1) != 0 { n } else { n.wrapping_sub(1) } } else { n };
    if n > 1 {
        let mut start: i32 = sift_down_n.wrapping_sub(2) / 2;
        while start >= 0 {
            __sift_down_4e10(__first, comp_ref, sift_down_n, start);
            start = start.wrapping_sub(1);
        }
        __sift_up_fdb7(__first, __last, __comp, n);
    }
}

#[inline]
pub unsafe fn __make_heap_53f8(__first: UnalignedSlot_i32, __last: UnalignedSlot_i32, __comp: *mut __less) {
    let comp_ref: *mut __less = __comp;
    let n = op_sub_UnalignedSlot_i32(__last, __first);
    let assume_both_children: bool = true;
    // While it would be correct to always assume we have both children, in practice we observed this to be a performance
    // improvement only for arithmetic types.
    let sift_down_n: i32 = if assume_both_children { if (n & 1) != 0 { n } else { n.wrapping_sub(1) } } else { n };
    if n > 1 {
        let mut start: i32 = sift_down_n.wrapping_sub(2) / 2;
        while start >= 0 {
            __sift_down_adf1(__first, comp_ref, sift_down_n, start);
            start = start.wrapping_sub(1);
        }
        __sift_up_a7b1(__first, __last, __comp, n);
    }
}

#[inline]
pub unsafe fn __make_heap_8f47(__first: UnalignedSlot_isize, __last: UnalignedSlot_isize, __comp: *mut __less) {
    let comp_ref: *mut __less = __comp;
    let n = op_sub_UnalignedSlot_isize(__last, __first);
    let assume_both_children: bool = true;
    // While it would be correct to always assume we have both children, in practice we observed this to be a performance
    // improvement only for arithmetic types.
    let sift_down_n: i32 = if assume_both_children { if (n & 1) != 0 { n } else { n.wrapping_sub(1) } } else { n };
    if n > 1 {
        let mut start: i32 = sift_down_n.wrapping_sub(2) / 2;
        while start >= 0 {
            __sift_down_253c(__first, comp_ref, sift_down_n, start);
            start = start.wrapping_sub(1);
        }
        __sift_up_b4d3(__first, __last, __comp, n);
    }
}

#[inline]
pub unsafe fn __make_heap_6205(__first: UnalignedSlot_i16, __last: UnalignedSlot_i16, __comp: *mut __less) {
    let comp_ref: *mut __less = __comp;
    let n = op_sub_UnalignedSlot_i16(__last, __first);
    let assume_both_children: bool = true;
    // While it would be correct to always assume we have both children, in practice we observed this to be a performance
    // improvement only for arithmetic types.
    let sift_down_n: i32 = if assume_both_children { if (n & 1) != 0 { n } else { n.wrapping_sub(1) } } else { n };
    if n > 1 {
        let mut start: i32 = sift_down_n.wrapping_sub(2) / 2;
        while start >= 0 {
            __sift_down_ea4f(__first, comp_ref, sift_down_n, start);
            start = start.wrapping_sub(1);
        }
        __sift_up_ae17(__first, __last, __comp, n);
    }
}

#[inline]
pub unsafe fn __make_heap_156e(__first: UnalignedSlot_i8, __last: UnalignedSlot_i8, __comp: *mut __less) {
    let comp_ref: *mut __less = __comp;
    let n = crate::src::objects::slots::op_sub(__last, __first);
    let assume_both_children: bool = true;
    // While it would be correct to always assume we have both children, in practice we observed this to be a performance
    // improvement only for arithmetic types.
    let sift_down_n: i32 = if assume_both_children { if (n & 1) != 0 { n } else { n.wrapping_sub(1) } } else { n };
    if n > 1 {
        let mut start: i32 = sift_down_n.wrapping_sub(2) / 2;
        while start >= 0 {
            __sift_down_0d45(__first, comp_ref, sift_down_n, start);
            start = start.wrapping_sub(1);
        }
        __sift_up_a5db(__first, __last, __comp, n);
    }
}

#[inline]
pub unsafe fn __make_heap_2a0a(__first: UnalignedSlot_u8, __last: UnalignedSlot_u8, __comp: *mut __less) {
    let comp_ref: *mut __less = __comp;
    let n = op_sub_UnalignedSlot_u8(__last, __first);
    let assume_both_children: bool = true;
    // While it would be correct to always assume we have both children, in practice we observed this to be a performance
    // improvement only for arithmetic types.
    let sift_down_n: i32 = if assume_both_children { if (n & 1) != 0 { n } else { n.wrapping_sub(1) } } else { n };
    if n > 1 {
        let mut start: i32 = sift_down_n.wrapping_sub(2) / 2;
        while start >= 0 {
            __sift_down_0093(__first, comp_ref, sift_down_n, start);
            start = start.wrapping_sub(1);
        }
        __sift_up_2166(__first, __last, __comp, n);
    }
}

#[inline]
pub unsafe fn __make_heap_449e(__first: UnalignedSlot_u32, __last: UnalignedSlot_u32, __comp: *mut __less) {
    let comp_ref: *mut __less = __comp;
    let n = op_sub_UnalignedSlot_u32(__last, __first);
    let assume_both_children: bool = true;
    // While it would be correct to always assume we have both children, in practice we observed this to be a performance
    // improvement only for arithmetic types.
    let sift_down_n: i32 = if assume_both_children { if (n & 1) != 0 { n } else { n.wrapping_sub(1) } } else { n };
    if n > 1 {
        let mut start: i32 = sift_down_n.wrapping_sub(2) / 2;
        while start >= 0 {
            __sift_down_c1d0(__first, comp_ref, sift_down_n, start);
            start = start.wrapping_sub(1);
        }
        __sift_up_dd50(__first, __last, __comp, n);
    }
}

#[inline]
pub unsafe fn __make_heap_f112(__first: UnalignedSlot_usize, __last: UnalignedSlot_usize, __comp: *mut __less) {
    let comp_ref: *mut __less = __comp;
    let n = op_sub_UnalignedSlot_usize(__last, __first);
    let assume_both_children: bool = true;
    // While it would be correct to always assume we have both children, in practice we observed this to be a performance
    // improvement only for arithmetic types.
    let sift_down_n: i32 = if assume_both_children { if (n & 1) != 0 { n } else { n.wrapping_sub(1) } } else { n };
    if n > 1 {
        let mut start: i32 = sift_down_n.wrapping_sub(2) / 2;
        while start >= 0 {
            __sift_down_5eef(__first, comp_ref, sift_down_n, start);
            start = start.wrapping_sub(1);
        }
        __sift_up_727c(__first, __last, __comp, n);
    }
}

#[inline]
pub unsafe fn __make_heap_d563(__first: UnalignedSlot_u16, __last: UnalignedSlot_u16, __comp: *mut __less) {
    let comp_ref: *mut __less = __comp;
    let n = op_sub_UnalignedSlot_u16(__last, __first);
    let assume_both_children: bool = true;
    // While it would be correct to always assume we have both children, in practice we observed this to be a performance
    // improvement only for arithmetic types.
    let sift_down_n: i32 = if assume_both_children { if (n & 1) != 0 { n } else { n.wrapping_sub(1) } } else { n };
    if n > 1 {
        let mut start: i32 = sift_down_n.wrapping_sub(2) / 2;
        while start >= 0 {
            __sift_down_ecb5(__first, comp_ref, sift_down_n, start);
            start = start.wrapping_sub(1);
        }
        __sift_up_0144(__first, __last, __comp, n);
    }
}

#[inline]
pub unsafe fn __make_heap_8c24(__first: *mut *mut ObjectData, __last: *mut *mut ObjectData, __comp: *mut __less) {
    let comp_ref: *mut __less = __comp;
    let n: isize = rt::ptr_diff(__last, __first);
    let assume_both_children: bool = false;
    // While it would be correct to always assume we have both children, in practice we observed this to be a performance
    // improvement only for arithmetic types.
    let sift_down_n: isize = if assume_both_children { if (n & 1) != 0 { n } else { n.wrapping_sub(1) } } else { n };
    if n > 1 {
        let mut start: isize = sift_down_n.wrapping_sub(2) / 2;
        while start >= 0 {
            __sift_down_ba2f(__first, comp_ref, sift_down_n, start);
            start = start.wrapping_sub(1);
        }
    }
}

#[inline]
pub unsafe fn __make_heap_5d36(__first: *mut *mut Capture, __last: *mut *mut Capture, __comp: *mut CaptureIndexLess) {
    let comp_ref: *mut CaptureIndexLess = __comp;
    let n: isize = rt::ptr_diff(__last, __first);
    let assume_both_children: bool = false;
    // While it would be correct to always assume we have both children, in practice we observed this to be a performance
    // improvement only for arithmetic types.
    let sift_down_n: isize = if assume_both_children { if (n & 1) != 0 { n } else { n.wrapping_sub(1) } } else { n };
    if n > 1 {
        let mut start: isize = sift_down_n.wrapping_sub(2) / 2;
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
    __comp: *mut EnumIndexComparator_GlobalDictionary,
) {
    let comp_ref: *mut EnumIndexComparator_GlobalDictionary = __comp;
    let n = crate::src::objects::slots_atomic::op_sub(__last, __first);
    let assume_both_children: bool = true;
    // While it would be correct to always assume we have both children, in practice we observed this to be a performance
    // improvement only for arithmetic types.
    let sift_down_n: i32 = if assume_both_children { if (n & 1) != 0 { n } else { n.wrapping_sub(1) } } else { n };
    if n > 1 {
        let mut start: i32 = sift_down_n.wrapping_sub(2) / 2;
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
    __comp: *mut EnumIndexComparator_NameDictionary,
) {
    let comp_ref: *mut EnumIndexComparator_NameDictionary = __comp;
    let n = crate::src::objects::slots_atomic::op_sub(__last, __first);
    let assume_both_children: bool = true;
    // While it would be correct to always assume we have both children, in practice we observed this to be a performance
    // improvement only for arithmetic types.
    let sift_down_n: i32 = if assume_both_children { if (n & 1) != 0 { n } else { n.wrapping_sub(1) } } else { n };
    if n > 1 {
        let mut start: i32 = sift_down_n.wrapping_sub(2) / 2;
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
    let comp_ref: *mut LinearScanAllocator_InactiveLiveRangeOrdering = __comp;
    let n: isize = rt::ptr_diff(__last, __first);
    let assume_both_children: bool = false;
    // While it would be correct to always assume we have both children, in practice we observed this to be a performance
    // improvement only for arithmetic types.
    let sift_down_n: isize = if assume_both_children { if (n & 1) != 0 { n } else { n.wrapping_sub(1) } } else { n };
    if n > 1 {
        let mut start: isize = sift_down_n.wrapping_sub(2) / 2;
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
    let comp_ref: *mut LiveRangeOrdering = __comp;
    let n: isize = rt::ptr_diff(__last, __first);
    let assume_both_children: bool = false;
    // While it would be correct to always assume we have both children, in practice we observed this to be a performance
    // improvement only for arithmetic types.
    let sift_down_n: isize = if assume_both_children { if (n & 1) != 0 { n } else { n.wrapping_sub(1) } } else { n };
    if n > 1 {
        let mut start: isize = sift_down_n.wrapping_sub(2) / 2;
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
    let comp_ref: *mut MaglevCallSiteInfoCompare = __comp;
    let n: isize = rt::ptr_diff(__last, __first);
    let assume_both_children: bool = false;
    // While it would be correct to always assume we have both children, in practice we observed this to be a performance
    // improvement only for arithmetic types.
    let sift_down_n: isize = if assume_both_children { if (n & 1) != 0 { n } else { n.wrapping_sub(1) } } else { n };
    if n > 1 {
        let mut start: isize = sift_down_n.wrapping_sub(2) / 2;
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
    let comp_ref: *mut _ProjectedPred_less_member = __comp;
    let n: isize = rt::ptr_diff(__last, __first);
    let assume_both_children: bool = false;
    // While it would be correct to always assume we have both children, in practice we observed this to be a performance
    // improvement only for arithmetic types.
    let sift_down_n: isize = if assume_both_children { if (n & 1) != 0 { n } else { n.wrapping_sub(1) } } else { n };
    if n > 1 {
        let mut start: isize = sift_down_n.wrapping_sub(2) / 2;
        while start >= 0 {
            __sift_down__RangeAlgPolicy_3019(__first, comp_ref, sift_down_n, start);
            start = start.wrapping_sub(1);
        }
    }
}

#[inline]
pub unsafe fn __make_heap__RangeAlgPolicy_dde7(__first: *mut i32, __last: *mut i32, __comp: *mut greater_i32) {
    let comp_ref: *mut greater_i32 = __comp;
    let n: isize = rt::ptr_diff(__last, __first);
    let assume_both_children: bool = true;
    // While it would be correct to always assume we have both children, in practice we observed this to be a performance
    // improvement only for arithmetic types.
    let sift_down_n: isize = if assume_both_children { if (n & 1) != 0 { n } else { n.wrapping_sub(1) } } else { n };
    if n > 1 {
        let mut start: isize = sift_down_n.wrapping_sub(2) / 2;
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
