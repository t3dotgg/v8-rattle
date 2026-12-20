//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__algorithm/sort_heap.h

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
use crate::src::copies::lib::__algorithm::pop_heap::{
    __Cr___pop_heap__ClassicAlgPolicy_fn_f32_ptr_f32_ptr_f32_ptr_fn_ref_isize_35_4c582,
    __Cr___pop_heap__ClassicAlgPolicy_fn_f32_ptr_f32_ptr_f32_ptr_fn_ref_isize_35_c89fc,
    __Cr___pop_heap__ClassicAlgPolicy_fn_f64_ptr_f64_ptr_f64_ptr_fn_ref_isize_35_27bad,
    __Cr___pop_heap__ClassicAlgPolicy_fn_f64_ptr_f64_ptr_f64_ptr_fn_ref_isize_35_29954,
    __Cr___pop_heap__ClassicAlgPolicy_fn_i16_ptr_i16_ptr_i16_ptr_fn_ref_isize_35_bc9ae,
    __Cr___pop_heap__ClassicAlgPolicy_fn_i16_ptr_i16_ptr_i16_ptr_fn_ref_isize_35_c6daa,
    __Cr___pop_heap__ClassicAlgPolicy_fn_i32_ptr_i32_ptr_i32_ptr_fn_ref_isize_35_21b72,
    __Cr___pop_heap__ClassicAlgPolicy_fn_i32_ptr_i32_ptr_i32_ptr_fn_ref_isize_35_66680,
    __Cr___pop_heap__ClassicAlgPolicy_fn_i8_ptr_i8_ptr_i8_ptr_fn_ref_isize_35_12337,
    __Cr___pop_heap__ClassicAlgPolicy_fn_i8_ptr_i8_ptr_i8_ptr_fn_ref_isize_35_4a832,
    __Cr___pop_heap__ClassicAlgPolicy_fn_isize_ptr_isize_ptr_isize_ptr_fn_ref_isize_35_506e9,
    __Cr___pop_heap__ClassicAlgPolicy_fn_isize_ptr_isize_ptr_isize_ptr_fn_ref_isize_35_e9405,
    __Cr___pop_heap__ClassicAlgPolicy_fn_u32_ptr_u32_ptr_u32_ptr_fn_ref_isize_35_45882,
    __Cr___pop_heap__ClassicAlgPolicy_fn_u32_ptr_u32_ptr_u32_ptr_fn_ref_isize_35_ba0cd,
    __Cr___pop_heap__ClassicAlgPolicy_fn_u8_ptr_u8_ptr_u8_ptr_fn_ref_isize_35_7e7ce,
    __Cr___pop_heap__ClassicAlgPolicy_fn_u8_ptr_u8_ptr_u8_ptr_fn_ref_isize_35_88d57,
    __Cr___pop_heap__ClassicAlgPolicy_fn_usize_ptr_usize_ptr_usize_ptr_fn_ref_isize_35_7b3c7,
    __Cr___pop_heap__ClassicAlgPolicy_fn_usize_ptr_usize_ptr_usize_ptr_fn_ref_isize_35_9acc1, __pop_heap_010f,
    __pop_heap_0658, __pop_heap_07e4, __pop_heap_08a9, __pop_heap_168d, __pop_heap_19c3, __pop_heap_1aca,
    __pop_heap_1e86, __pop_heap_246a, __pop_heap_2640, __pop_heap_2f5e, __pop_heap_302f, __pop_heap_3099,
    __pop_heap_32d4, __pop_heap_33a5, __pop_heap_47e8, __pop_heap_4cec, __pop_heap_4e84, __pop_heap_4fbb,
    __pop_heap_5247, __pop_heap_534b, __pop_heap_5cc0, __pop_heap_62f7, __pop_heap_6386, __pop_heap_68e7,
    __pop_heap_694f, __pop_heap_697c, __pop_heap_6c58, __pop_heap_81af, __pop_heap_82a0, __pop_heap_8444,
    __pop_heap_8542, __pop_heap_90f2, __pop_heap_91e7, __pop_heap__ClassicAlgPolicy_Lambda_i32_ptr,
    __pop_heap__ClassicAlgPolicy_Lambda_u32_ptr, __pop_heap__ClassicAlgPolicy_fn_u16_ptr,
    __pop_heap__RangeAlgPolicy_02f1, __pop_heap__RangeAlgPolicy_3db9, __pop_heap_a158, __pop_heap_a2b7,
    __pop_heap_a794, __pop_heap_adc6, __pop_heap_b06e, __pop_heap_b1e5, __pop_heap_b3b8, __pop_heap_b3c3,
    __pop_heap_b7f1, __pop_heap_b9c7, __pop_heap_c67d, __pop_heap_c7b9, __pop_heap_cbf4, __pop_heap_d156,
    __pop_heap_deab, __pop_heap_e155, __pop_heap_e4ba, __pop_heap_e953, __pop_heap_f1d7, __pop_heap_f6da,
    __pop_heap_fcc5,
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
use crate::src::maglev::maglev_ir::ControlNode;
use crate::src::maglev::maglev_regalloc::HighestPostDominatingHole_16_Lambda;
use crate::src::objects::dictionary::{EnumIndexComparator_GlobalDictionary, EnumIndexComparator_NameDictionary};
use crate::src::objects::elements::SortIndices_Lambda;
use crate::src::objects::intl_objects::NumberFormatSpan;
use crate::src::objects::module::Module_GetModuleNamespace_Lambda;
use crate::src::objects::slots::{
    SlotBase_AtomicSlot_u32_4, SlotBase_UnalignedSlot_f32_f32_1, SlotBase_UnalignedSlot_f64_f64_1,
    SlotBase_UnalignedSlot_i16_i16_1, SlotBase_UnalignedSlot_i32_i32_1, SlotBase_UnalignedSlot_i8_i8_1,
    SlotBase_UnalignedSlot_isize_isize_1, SlotBase_UnalignedSlot_u16_u16_1, SlotBase_UnalignedSlot_u32_u32_1,
    SlotBase_UnalignedSlot_u8_u8_1, SlotBase_UnalignedSlot_usize_usize_1, UnalignedSlot_f32, UnalignedSlot_f64,
    UnalignedSlot_i16, UnalignedSlot_i32, UnalignedSlot_i8, UnalignedSlot_isize, UnalignedSlot_u16, UnalignedSlot_u32,
    UnalignedSlot_u8, UnalignedSlot_usize, op_sub_UnalignedSlot_f32, op_sub_UnalignedSlot_f64,
    op_sub_UnalignedSlot_i16, op_sub_UnalignedSlot_i32, op_sub_UnalignedSlot_isize, op_sub_UnalignedSlot_u16,
    op_sub_UnalignedSlot_u32, op_sub_UnalignedSlot_u8, op_sub_UnalignedSlot_usize,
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
pub unsafe fn __sort_heap_9ebb(
    __first: *mut FastIterateArray_Entry,
    mut __last: *mut FastIterateArray_Entry,
    __comp: *mut FastIterateArray_Lambda,
) {
    let comp_ref: *mut FastIterateArray_Lambda = __comp;
    let mut n: isize = rt::ptr_diff(__last, __first);
    while n > 1 {
        __pop_heap_2640(__first, __last, comp_ref, n);
        __last = __last.sub(1);
        n = n.wrapping_sub(1);
    }
}

#[inline]
pub unsafe fn __sort_heap_af00(
    __first: __deque_iterator_31f5,
    mut __last: __deque_iterator_31f5,
    __comp: *mut OptimizingCompileOutputQueue_InstallGeneratedBuiltins_Lambda,
) {
    let comp_ref: *mut OptimizingCompileOutputQueue_InstallGeneratedBuiltins_Lambda = __comp;
    let mut n = op_sub(__last, __first);
    while n > 1 {
        __pop_heap_2f5e(__first, __last, comp_ref, n);
        __deque_iterator_31f5::op_dec(&raw mut __last);
        n = n.wrapping_sub(1);
    }
}

#[inline]
pub unsafe fn __sort_heap_1b8f(
    __first: __deque_iterator_933d,
    mut __last: __deque_iterator_933d,
    __comp: *mut CodeGenerator_AssembleCode_Lambda,
) {
    let comp_ref: *mut CodeGenerator_AssembleCode_Lambda = __comp;
    let mut n = op_sub___deque_iterator_933d_ref(__last, __first);
    while n > 1 {
        __pop_heap_91e7(__first, __last, comp_ref, n);
        __deque_iterator_933d::op_dec(&raw mut __last);
        n = n.wrapping_sub(1);
    }
}

#[inline]
pub unsafe fn __sort_heap_8ba2(
    __first: *mut *const TemplateHashMapEntry_d008,
    mut __last: *mut *const TemplateHashMapEntry_d008,
    __comp: *mut PendingDependencies_InstallAllPredictable_Lambda,
) {
    let comp_ref: *mut PendingDependencies_InstallAllPredictable_Lambda = __comp;
    let mut n: isize = rt::ptr_diff(__last, __first);
    while n > 1 {
        __pop_heap_c7b9(__first, __last, comp_ref, n);
        __last = __last.sub(1);
        n = n.wrapping_sub(1);
    }
}

#[inline]
pub unsafe fn __sort_heap_342a(__first: *mut i32, mut __last: *mut i32, __comp: *mut GraphBuilder_Run_Lambda) {
    let comp_ref: *mut GraphBuilder_Run_Lambda = __comp;
    let mut n: isize = rt::ptr_diff(__last, __first);
    while n > 1 {
        __pop_heap__ClassicAlgPolicy_Lambda_i32_ptr(__first, __last, comp_ref, n);
        __last = __last.sub(1);
        n = n.wrapping_sub(1);
    }
}

#[inline]
pub unsafe fn __sort_heap_deff(
    __first: *mut pair_usize_u32,
    mut __last: *mut pair_usize_u32,
    __comp: *mut op_shl_Lambda_307,
) {
    let comp_ref: *mut op_shl_Lambda_307 = __comp;
    let mut n: isize = rt::ptr_diff(__last, __first);
    while n > 1 {
        __pop_heap_5247(__first, __last, comp_ref, n);
        __last = __last.sub(1);
        n = n.wrapping_sub(1);
    }
}

#[inline]
pub unsafe fn __sort_heap_9ee5(
    __first: *mut pair_const_void_ptr_const_void_ptr,
    mut __last: *mut pair_const_void_ptr_const_void_ptr,
    __comp: *mut TracedHandles_GetNodeBounds_Lambda,
) {
    let comp_ref: *mut TracedHandles_GetNodeBounds_Lambda = __comp;
    let mut n: isize = rt::ptr_diff(__last, __first);
    while n > 1 {
        __pop_heap_0658(__first, __last, comp_ref, n);
        __last = __last.sub(1);
        n = n.wrapping_sub(1);
    }
}

#[inline]
pub unsafe fn __sort_heap_e6de(
    __first: *mut *mut BasePage,
    mut __last: *mut *mut BasePage,
    __comp: *mut PrepareForSweepVisitor_VisitNormalPageSpace_Lambda_927,
) {
    let comp_ref: *mut PrepareForSweepVisitor_VisitNormalPageSpace_Lambda_927 = __comp;
    let mut n: isize = rt::ptr_diff(__last, __first);
    while n > 1 {
        __pop_heap_08a9(__first, __last, comp_ref, n);
        __last = __last.sub(1);
        n = n.wrapping_sub(1);
    }
}

#[inline]
pub unsafe fn __sort_heap_8f6b(
    __first: *mut pair_usize_NormalPage_ptr,
    mut __last: *mut pair_usize_NormalPage_ptr,
    __comp: *mut MarkCompactCollector_CollectEvacuationCandidates_Lambda,
) {
    let comp_ref: *mut MarkCompactCollector_CollectEvacuationCandidates_Lambda = __comp;
    let mut n: isize = rt::ptr_diff(__last, __first);
    while n > 1 {
        __pop_heap_90f2(__first, __last, comp_ref, n);
        __last = __last.sub(1);
        n = n.wrapping_sub(1);
    }
}

#[inline]
pub unsafe fn __sort_heap_4405(
    __first: *mut ObjectStats_ObjectData,
    mut __last: *mut ObjectStats_ObjectData,
    __comp: *mut ObjectStats_PrintJSON_Lambda_call_vector_ObjectData_Lambda,
) {
    let comp_ref: *mut ObjectStats_PrintJSON_Lambda_call_vector_ObjectData_Lambda = __comp;
    let mut n: isize = rt::ptr_diff(__last, __first);
    while n > 1 {
        __pop_heap_07e4(__first, __last, comp_ref, n);
        __last = __last.sub(1);
        n = n.wrapping_sub(1);
    }
}

#[inline]
pub unsafe fn __sort_heap_b63d(
    __first: *mut *mut ControlNode,
    mut __last: *mut *mut ControlNode,
    __comp: *mut HighestPostDominatingHole_16_Lambda,
) {
    let comp_ref: *mut HighestPostDominatingHole_16_Lambda = __comp;
    let mut n: isize = rt::ptr_diff(__last, __first);
    while n > 1 {
        __pop_heap_168d(__first, __last, comp_ref, n);
        __last = __last.sub(1);
        n = n.wrapping_sub(1);
    }
}

#[inline]
pub unsafe fn __sort_heap_a666(__first: AtomicSlot, mut __last: AtomicSlot, __comp: *mut SortIndices_Lambda) {
    let comp_ref: *mut SortIndices_Lambda = __comp;
    let mut n = crate::src::objects::slots_atomic::op_sub(__last, __first);
    while n > 1 {
        __pop_heap_81af(__first, __last, comp_ref, n);
        SlotBase_AtomicSlot_u32_4::op_dec(&raw mut __last.base);
        n = n.wrapping_sub(1);
    }
}

#[inline]
pub unsafe fn __sort_heap_6af5(
    __first: *mut Handle_String_,
    mut __last: *mut Handle_String_,
    __comp: *mut Module_GetModuleNamespace_Lambda,
) {
    let comp_ref: *mut Module_GetModuleNamespace_Lambda = __comp;
    let mut n: isize = rt::ptr_diff(__last, __first);
    while n > 1 {
        __pop_heap_68e7(__first, __last, comp_ref, n);
        __last = __last.sub(1);
        n = n.wrapping_sub(1);
    }
}

#[inline]
pub unsafe fn __sort_heap_8139(
    __first: *mut *mut Variable,
    mut __last: *mut *mut Variable,
    __comp: *mut CollectScopeTree_Lambda,
) {
    let comp_ref: *mut CollectScopeTree_Lambda = __comp;
    let mut n: isize = rt::ptr_diff(__last, __first);
    while n > 1 {
        __pop_heap_5cc0(__first, __last, comp_ref, n);
        __last = __last.sub(1);
        n = n.wrapping_sub(1);
    }
}

#[inline]
pub unsafe fn __sort_heap_8698(
    __first: __wrap_iter_u32_ptr,
    mut __last: __wrap_iter_u32_ptr,
    __comp: *mut Serializer_OptimizeBackReferences_Lambda,
) {
    let comp_ref: *mut Serializer_OptimizeBackReferences_Lambda = __comp;
    let mut n = op_sub_u32_ptr(__last, __first);
    while n > 1 {
        __pop_heap_e4ba(__first, __last, comp_ref, n);
        __wrap_iter_u32_ptr::op_dec(&raw mut __last);
        n = n.wrapping_sub(1);
    }
}

#[inline]
pub unsafe fn __sort_heap_e27f(
    __first: *mut *mut Cluster,
    mut __last: *mut *mut Cluster,
    __comp: *mut BuiltinsSorter_SortClusters_Lambda_144,
) {
    let comp_ref: *mut BuiltinsSorter_SortClusters_Lambda_144 = __comp;
    let mut n: isize = rt::ptr_diff(__last, __first);
    while n > 1 {
        __pop_heap_8542(__first, __last, comp_ref, n);
        __last = __last.sub(1);
        n = n.wrapping_sub(1);
    }
}

#[inline]
pub unsafe fn __sort_heap_1011(
    __first: *mut BuiltinsSorter_BuiltinDensitySlot,
    mut __last: *mut BuiltinsSorter_BuiltinDensitySlot,
    __comp: *mut BuiltinsSorter_InitializeClusters_Lambda,
) {
    let comp_ref: *mut BuiltinsSorter_InitializeClusters_Lambda = __comp;
    let mut n: isize = rt::ptr_diff(__last, __first);
    while n > 1 {
        __pop_heap_82a0(__first, __last, comp_ref, n);
        __last = __last.sub(1);
        n = n.wrapping_sub(1);
    }
}

#[inline]
pub unsafe fn __sort_heap_4552(
    __first: *mut LiftoffStackSlots_Slot,
    mut __last: *mut LiftoffStackSlots_Slot,
    __comp: *mut LiftoffStackSlots_SortInPushOrder_Lambda,
) {
    let comp_ref: *mut LiftoffStackSlots_SortInPushOrder_Lambda = __comp;
    let mut n: isize = rt::ptr_diff(__last, __first);
    while n > 1 {
        __pop_heap_33a5(__first, __last, comp_ref, n);
        __last = __last.sub(1);
        n = n.wrapping_sub(1);
    }
}

#[inline]
pub unsafe fn __sort_heap_5dba(
    __first: *mut unique_ptr_WasmCode,
    mut __last: *mut unique_ptr_WasmCode,
    __comp: *mut NativeModule_TransferNewOwnedCodeLocked_Lambda,
) {
    let comp_ref: *mut NativeModule_TransferNewOwnedCodeLocked_Lambda = __comp;
    let mut n: isize = rt::ptr_diff(__last, __first);
    while n > 1 {
        __pop_heap_b3c3(__first, __last, comp_ref, n);
        __last = __last.sub(1);
        n = n.wrapping_sub(1);
    }
}

#[inline]
pub unsafe fn __sort_heap_9e72(
    __first: *mut u32,
    mut __last: *mut u32,
    __comp: *mut ExternalReferenceList_ctor_Lambda,
) {
    let comp_ref: *mut ExternalReferenceList_ctor_Lambda = __comp;
    let mut n: isize = rt::ptr_diff(__last, __first);
    while n > 1 {
        __pop_heap__ClassicAlgPolicy_Lambda_u32_ptr(__first, __last, comp_ref, n);
        __last = __last.sub(1);
        n = n.wrapping_sub(1);
    }
}

#[inline]
pub unsafe fn __sort_heap_05a5(
    __first: *mut *mut WasmCode,
    mut __last: *mut *mut WasmCode,
    __comp: *mut WasmWrapperCache_StackEntryWrapperCacheKey_Free_Lambda,
) {
    let comp_ref: *mut WasmWrapperCache_StackEntryWrapperCacheKey_Free_Lambda = __comp;
    let mut n: isize = rt::ptr_diff(__last, __first);
    while n > 1 {
        __pop_heap_302f(__first, __last, comp_ref, n);
        __last = __last.sub(1);
        n = n.wrapping_sub(1);
    }
}

#[inline]
pub unsafe fn __sort_heap_26f5(
    __first: *mut *mut WasmCode,
    mut __last: *mut *mut WasmCode,
    __comp: *mut WasmWrapperCache_ImportWrapperCacheKey_Free_Lambda,
) {
    let comp_ref: *mut WasmWrapperCache_ImportWrapperCacheKey_Free_Lambda = __comp;
    let mut n: isize = rt::ptr_diff(__last, __first);
    while n > 1 {
        __pop_heap_b7f1(__first, __last, comp_ref, n);
        __last = __last.sub(1);
        n = n.wrapping_sub(1);
    }
}

#[inline]
pub unsafe fn __sort_heap_9a4a(
    __first: *mut BreakLocation,
    mut __last: *mut BreakLocation,
    __comp: *mut Option<unsafe fn(*const BreakLocation, *const BreakLocation) -> bool>,
) {
    let comp_ref: *mut Option<unsafe fn(*const BreakLocation, *const BreakLocation) -> bool> = __comp;
    let mut n: isize = rt::ptr_diff(__last, __first);
    while n > 1 {
        __pop_heap_6c58(__first, __last, comp_ref, n);
        __last = __last.sub(1);
        n = n.wrapping_sub(1);
    }
}

#[inline]
pub unsafe fn __sort_heap_2139(
    __first: *mut CoverageBlock,
    mut __last: *mut CoverageBlock,
    __comp: *mut Option<unsafe fn(*const CoverageBlock, *const CoverageBlock) -> bool>,
) {
    let comp_ref: *mut Option<unsafe fn(*const CoverageBlock, *const CoverageBlock) -> bool> = __comp;
    let mut n: isize = rt::ptr_diff(__last, __first);
    while n > 1 {
        __pop_heap_47e8(__first, __last, comp_ref, n);
        __last = __last.sub(1);
        n = n.wrapping_sub(1);
    }
}

#[inline]
pub unsafe fn __sort_heap_3c80(
    __first: *mut *mut NormalPage,
    mut __last: *mut *mut NormalPage,
    __comp: *mut Option<unsafe fn(*const NormalPage, *const NormalPage) -> bool>,
) {
    let comp_ref: *mut Option<unsafe fn(*const NormalPage, *const NormalPage) -> bool> = __comp;
    let mut n: isize = rt::ptr_diff(__last, __first);
    while n > 1 {
        __pop_heap_4e84(__first, __last, comp_ref, n);
        __last = __last.sub(1);
        n = n.wrapping_sub(1);
    }
}

#[inline]
pub unsafe fn __sort_heap_2b7d(
    __first: *mut NumberFormatSpan,
    mut __last: *mut NumberFormatSpan,
    __comp: *mut Option<unsafe fn(*const NumberFormatSpan, *const NumberFormatSpan) -> bool>,
) {
    let comp_ref: *mut Option<unsafe fn(*const NumberFormatSpan, *const NumberFormatSpan) -> bool> = __comp;
    let mut n: isize = rt::ptr_diff(__last, __first);
    while n > 1 {
        __pop_heap_4cec(__first, __last, comp_ref, n);
        __last = __last.sub(1);
        n = n.wrapping_sub(1);
    }
}

#[inline]
pub unsafe fn __sort_heap_f24f(
    __first: *mut *mut MoveOperands,
    mut __last: *mut *mut MoveOperands,
    __comp: *mut Option<unsafe fn(*const MoveOperands, *const MoveOperands) -> bool>,
) {
    let comp_ref: *mut Option<unsafe fn(*const MoveOperands, *const MoveOperands) -> bool> = __comp;
    let mut n: isize = rt::ptr_diff(__last, __first);
    while n > 1 {
        __pop_heap_246a(__first, __last, comp_ref, n);
        __last = __last.sub(1);
        n = n.wrapping_sub(1);
    }
}

#[inline]
pub unsafe fn __Cr___sort_heap__ClassicAlgPolicy_fn_ref_f64_ptr_f64_ptr_f64_ptr_fn_ref_34_284b9(
    __first: *mut f64,
    mut __last: *mut f64,
    __comp: *mut Option<unsafe fn(f64, f64) -> bool>,
) {
    let comp_ref: *mut Option<unsafe fn(f64, f64) -> bool> = __comp;
    let mut n: isize = rt::ptr_diff(__last, __first);
    while n > 1 {
        __Cr___pop_heap__ClassicAlgPolicy_fn_f64_ptr_f64_ptr_f64_ptr_fn_ref_isize_35_27bad(
            __first, __last, comp_ref, n,
        );
        __last = __last.sub(1);
        n = n.wrapping_sub(1);
    }
}

#[inline]
pub unsafe fn __sort_heap_022d(
    __first: UnalignedSlot_f64,
    mut __last: UnalignedSlot_f64,
    __comp: *mut Option<unsafe fn(f64, f64) -> bool>,
) {
    let comp_ref: *mut Option<unsafe fn(f64, f64) -> bool> = __comp;
    let mut n = op_sub_UnalignedSlot_f64(__last, __first);
    while n > 1 {
        __pop_heap_deab(__first, __last, comp_ref, n);
        SlotBase_UnalignedSlot_f64_f64_1::op_dec(&raw mut __last.base);
        n = n.wrapping_sub(1);
    }
}

#[inline]
pub unsafe fn __Cr___sort_heap__ClassicAlgPolicy_fn_ref_f32_ptr_f32_ptr_f32_ptr_fn_ref_34_1f3ef(
    __first: *mut f32,
    mut __last: *mut f32,
    __comp: *mut Option<unsafe fn(f32, f32) -> bool>,
) {
    let comp_ref: *mut Option<unsafe fn(f32, f32) -> bool> = __comp;
    let mut n: isize = rt::ptr_diff(__last, __first);
    while n > 1 {
        __Cr___pop_heap__ClassicAlgPolicy_fn_f32_ptr_f32_ptr_f32_ptr_fn_ref_isize_35_c89fc(
            __first, __last, comp_ref, n,
        );
        __last = __last.sub(1);
        n = n.wrapping_sub(1);
    }
}

#[inline]
pub unsafe fn __sort_heap_2083(
    __first: UnalignedSlot_f32,
    mut __last: UnalignedSlot_f32,
    __comp: *mut Option<unsafe fn(f32, f32) -> bool>,
) {
    let comp_ref: *mut Option<unsafe fn(f32, f32) -> bool> = __comp;
    let mut n = op_sub_UnalignedSlot_f32(__last, __first);
    while n > 1 {
        __pop_heap_b3b8(__first, __last, comp_ref, n);
        SlotBase_UnalignedSlot_f32_f32_1::op_dec(&raw mut __last.base);
        n = n.wrapping_sub(1);
    }
}

#[inline]
pub unsafe fn __Cr___sort_heap__ClassicAlgPolicy_fn_ref_i32_ptr_i32_ptr_i32_ptr_fn_ref_34_6bef1(
    __first: *mut i32,
    mut __last: *mut i32,
    __comp: *mut Option<unsafe fn(i32, i32) -> bool>,
) {
    let comp_ref: *mut Option<unsafe fn(i32, i32) -> bool> = __comp;
    let mut n: isize = rt::ptr_diff(__last, __first);
    while n > 1 {
        __Cr___pop_heap__ClassicAlgPolicy_fn_i32_ptr_i32_ptr_i32_ptr_fn_ref_isize_35_66680(
            __first, __last, comp_ref, n,
        );
        __last = __last.sub(1);
        n = n.wrapping_sub(1);
    }
}

#[inline]
pub unsafe fn __sort_heap_cccf(
    __first: UnalignedSlot_i32,
    mut __last: UnalignedSlot_i32,
    __comp: *mut Option<unsafe fn(i32, i32) -> bool>,
) {
    let comp_ref: *mut Option<unsafe fn(i32, i32) -> bool> = __comp;
    let mut n = op_sub_UnalignedSlot_i32(__last, __first);
    while n > 1 {
        __pop_heap_534b(__first, __last, comp_ref, n);
        SlotBase_UnalignedSlot_i32_i32_1::op_dec(&raw mut __last.base);
        n = n.wrapping_sub(1);
    }
}

#[inline]
pub unsafe fn __sort_heap_4a21(
    __first: *mut isize,
    mut __last: *mut isize,
    __comp: *mut Option<unsafe fn(isize, isize) -> bool>,
) {
    let comp_ref: *mut Option<unsafe fn(isize, isize) -> bool> = __comp;
    let mut n: isize = rt::ptr_diff(__last, __first);
    while n > 1 {
        __Cr___pop_heap__ClassicAlgPolicy_fn_isize_ptr_isize_ptr_isize_ptr_fn_ref_isize_35_e9405(
            __first, __last, comp_ref, n,
        );
        __last = __last.sub(1);
        n = n.wrapping_sub(1);
    }
}

#[inline]
pub unsafe fn __sort_heap_08a4(
    __first: UnalignedSlot_isize,
    mut __last: UnalignedSlot_isize,
    __comp: *mut Option<unsafe fn(isize, isize) -> bool>,
) {
    let comp_ref: *mut Option<unsafe fn(isize, isize) -> bool> = __comp;
    let mut n = op_sub_UnalignedSlot_isize(__last, __first);
    while n > 1 {
        __pop_heap_697c(__first, __last, comp_ref, n);
        SlotBase_UnalignedSlot_isize_isize_1::op_dec(&raw mut __last.base);
        n = n.wrapping_sub(1);
    }
}

#[inline]
pub unsafe fn __Cr___sort_heap__ClassicAlgPolicy_fn_ref_i16_ptr_i16_ptr_i16_ptr_fn_ref_34_e4291(
    __first: *mut i16,
    mut __last: *mut i16,
    __comp: *mut Option<unsafe fn(i16, i16) -> bool>,
) {
    let comp_ref: *mut Option<unsafe fn(i16, i16) -> bool> = __comp;
    let mut n: isize = rt::ptr_diff(__last, __first);
    while n > 1 {
        __Cr___pop_heap__ClassicAlgPolicy_fn_i16_ptr_i16_ptr_i16_ptr_fn_ref_isize_35_c6daa(
            __first, __last, comp_ref, n,
        );
        __last = __last.sub(1);
        n = n.wrapping_sub(1);
    }
}

#[inline]
pub unsafe fn __sort_heap_8448(
    __first: UnalignedSlot_i16,
    mut __last: UnalignedSlot_i16,
    __comp: *mut Option<unsafe fn(i16, i16) -> bool>,
) {
    let comp_ref: *mut Option<unsafe fn(i16, i16) -> bool> = __comp;
    let mut n = op_sub_UnalignedSlot_i16(__last, __first);
    while n > 1 {
        __pop_heap_1e86(__first, __last, comp_ref, n);
        SlotBase_UnalignedSlot_i16_i16_1::op_dec(&raw mut __last.base);
        n = n.wrapping_sub(1);
    }
}

#[inline]
pub unsafe fn __Cr___sort_heap__ClassicAlgPolicy_fn_ref_i8_ptr_i8_ptr_i8_ptr_fn_ref_34_04eef(
    __first: *mut i8,
    mut __last: *mut i8,
    __comp: *mut Option<unsafe fn(i8, i8) -> bool>,
) {
    let comp_ref: *mut Option<unsafe fn(i8, i8) -> bool> = __comp;
    let mut n: isize = rt::ptr_diff(__last, __first);
    while n > 1 {
        __Cr___pop_heap__ClassicAlgPolicy_fn_i8_ptr_i8_ptr_i8_ptr_fn_ref_isize_35_4a832(__first, __last, comp_ref, n);
        __last = __last.sub(1);
        n = n.wrapping_sub(1);
    }
}

#[inline]
pub unsafe fn __sort_heap_1477(
    __first: UnalignedSlot_i8,
    mut __last: UnalignedSlot_i8,
    __comp: *mut Option<unsafe fn(i8, i8) -> bool>,
) {
    let comp_ref: *mut Option<unsafe fn(i8, i8) -> bool> = __comp;
    let mut n = crate::src::objects::slots::op_sub(__last, __first);
    while n > 1 {
        __pop_heap_a794(__first, __last, comp_ref, n);
        SlotBase_UnalignedSlot_i8_i8_1::op_dec(&raw mut __last.base);
        n = n.wrapping_sub(1);
    }
}

#[inline]
pub unsafe fn __Cr___sort_heap__ClassicAlgPolicy_fn_ref_u8_ptr_u8_ptr_u8_ptr_fn_ref_34_4d3fd(
    __first: *mut u8,
    mut __last: *mut u8,
    __comp: *mut Option<unsafe fn(u8, u8) -> bool>,
) {
    let comp_ref: *mut Option<unsafe fn(u8, u8) -> bool> = __comp;
    let mut n: isize = rt::ptr_diff(__last, __first);
    while n > 1 {
        __Cr___pop_heap__ClassicAlgPolicy_fn_u8_ptr_u8_ptr_u8_ptr_fn_ref_isize_35_88d57(__first, __last, comp_ref, n);
        __last = __last.sub(1);
        n = n.wrapping_sub(1);
    }
}

#[inline]
pub unsafe fn __sort_heap_11fa(
    __first: UnalignedSlot_u8,
    mut __last: UnalignedSlot_u8,
    __comp: *mut Option<unsafe fn(u8, u8) -> bool>,
) {
    let comp_ref: *mut Option<unsafe fn(u8, u8) -> bool> = __comp;
    let mut n = op_sub_UnalignedSlot_u8(__last, __first);
    while n > 1 {
        __pop_heap_8444(__first, __last, comp_ref, n);
        SlotBase_UnalignedSlot_u8_u8_1::op_dec(&raw mut __last.base);
        n = n.wrapping_sub(1);
    }
}

#[inline]
pub unsafe fn __Cr___sort_heap__ClassicAlgPolicy_fn_ref_u32_ptr_u32_ptr_u32_ptr_fn_ref_34_bb8c7(
    __first: *mut u32,
    mut __last: *mut u32,
    __comp: *mut Option<unsafe fn(u32, u32) -> bool>,
) {
    let comp_ref: *mut Option<unsafe fn(u32, u32) -> bool> = __comp;
    let mut n: isize = rt::ptr_diff(__last, __first);
    while n > 1 {
        __Cr___pop_heap__ClassicAlgPolicy_fn_u32_ptr_u32_ptr_u32_ptr_fn_ref_isize_35_ba0cd(
            __first, __last, comp_ref, n,
        );
        __last = __last.sub(1);
        n = n.wrapping_sub(1);
    }
}

#[inline]
pub unsafe fn __sort_heap_03a8(
    __first: UnalignedSlot_u32,
    mut __last: UnalignedSlot_u32,
    __comp: *mut Option<unsafe fn(u32, u32) -> bool>,
) {
    let comp_ref: *mut Option<unsafe fn(u32, u32) -> bool> = __comp;
    let mut n = op_sub_UnalignedSlot_u32(__last, __first);
    while n > 1 {
        __pop_heap_a158(__first, __last, comp_ref, n);
        SlotBase_UnalignedSlot_u32_u32_1::op_dec(&raw mut __last.base);
        n = n.wrapping_sub(1);
    }
}

#[inline]
pub unsafe fn __sort_heap_2fe6(
    __first: *mut usize,
    mut __last: *mut usize,
    __comp: *mut Option<unsafe fn(usize, usize) -> bool>,
) {
    let comp_ref: *mut Option<unsafe fn(usize, usize) -> bool> = __comp;
    let mut n: isize = rt::ptr_diff(__last, __first);
    while n > 1 {
        __Cr___pop_heap__ClassicAlgPolicy_fn_usize_ptr_usize_ptr_usize_ptr_fn_ref_isize_35_7b3c7(
            __first, __last, comp_ref, n,
        );
        __last = __last.sub(1);
        n = n.wrapping_sub(1);
    }
}

#[inline]
pub unsafe fn __sort_heap_131c(
    __first: UnalignedSlot_usize,
    mut __last: UnalignedSlot_usize,
    __comp: *mut Option<unsafe fn(usize, usize) -> bool>,
) {
    let comp_ref: *mut Option<unsafe fn(usize, usize) -> bool> = __comp;
    let mut n = op_sub_UnalignedSlot_usize(__last, __first);
    while n > 1 {
        __pop_heap_e953(__first, __last, comp_ref, n);
        SlotBase_UnalignedSlot_usize_usize_1::op_dec(&raw mut __last.base);
        n = n.wrapping_sub(1);
    }
}

#[inline]
pub unsafe fn __Cr___sort_heap__ClassicAlgPolicy_fn_ref_f64_ptr_f64_ptr_f64_ptr_fn_ref_34_8eef5(
    __first: *mut f64,
    mut __last: *mut f64,
    __comp: *mut Option<unsafe fn(u16, u16) -> bool>,
) {
    let comp_ref: *mut Option<unsafe fn(u16, u16) -> bool> = __comp;
    let mut n: isize = rt::ptr_diff(__last, __first);
    while n > 1 {
        __Cr___pop_heap__ClassicAlgPolicy_fn_f64_ptr_f64_ptr_f64_ptr_fn_ref_isize_35_29954(
            __first, __last, comp_ref, n,
        );
        __last = __last.sub(1);
        n = n.wrapping_sub(1);
    }
}

#[inline]
pub unsafe fn __Cr___sort_heap__ClassicAlgPolicy_fn_ref_f32_ptr_f32_ptr_f32_ptr_fn_ref_34_c8dea(
    __first: *mut f32,
    mut __last: *mut f32,
    __comp: *mut Option<unsafe fn(u16, u16) -> bool>,
) {
    let comp_ref: *mut Option<unsafe fn(u16, u16) -> bool> = __comp;
    let mut n: isize = rt::ptr_diff(__last, __first);
    while n > 1 {
        __Cr___pop_heap__ClassicAlgPolicy_fn_f32_ptr_f32_ptr_f32_ptr_fn_ref_isize_35_4c582(
            __first, __last, comp_ref, n,
        );
        __last = __last.sub(1);
        n = n.wrapping_sub(1);
    }
}

#[inline]
pub unsafe fn __Cr___sort_heap__ClassicAlgPolicy_fn_ref_i32_ptr_i32_ptr_i32_ptr_fn_ref_34_37d62(
    __first: *mut i32,
    mut __last: *mut i32,
    __comp: *mut Option<unsafe fn(u16, u16) -> bool>,
) {
    let comp_ref: *mut Option<unsafe fn(u16, u16) -> bool> = __comp;
    let mut n: isize = rt::ptr_diff(__last, __first);
    while n > 1 {
        __Cr___pop_heap__ClassicAlgPolicy_fn_i32_ptr_i32_ptr_i32_ptr_fn_ref_isize_35_21b72(
            __first, __last, comp_ref, n,
        );
        __last = __last.sub(1);
        n = n.wrapping_sub(1);
    }
}

#[inline]
pub unsafe fn __sort_heap_7889(
    __first: *mut isize,
    mut __last: *mut isize,
    __comp: *mut Option<unsafe fn(u16, u16) -> bool>,
) {
    let comp_ref: *mut Option<unsafe fn(u16, u16) -> bool> = __comp;
    let mut n: isize = rt::ptr_diff(__last, __first);
    while n > 1 {
        __Cr___pop_heap__ClassicAlgPolicy_fn_isize_ptr_isize_ptr_isize_ptr_fn_ref_isize_35_506e9(
            __first, __last, comp_ref, n,
        );
        __last = __last.sub(1);
        n = n.wrapping_sub(1);
    }
}

#[inline]
pub unsafe fn __Cr___sort_heap__ClassicAlgPolicy_fn_ref_i16_ptr_i16_ptr_i16_ptr_fn_ref_34_41b8c(
    __first: *mut i16,
    mut __last: *mut i16,
    __comp: *mut Option<unsafe fn(u16, u16) -> bool>,
) {
    let comp_ref: *mut Option<unsafe fn(u16, u16) -> bool> = __comp;
    let mut n: isize = rt::ptr_diff(__last, __first);
    while n > 1 {
        __Cr___pop_heap__ClassicAlgPolicy_fn_i16_ptr_i16_ptr_i16_ptr_fn_ref_isize_35_bc9ae(
            __first, __last, comp_ref, n,
        );
        __last = __last.sub(1);
        n = n.wrapping_sub(1);
    }
}

#[inline]
pub unsafe fn __Cr___sort_heap__ClassicAlgPolicy_fn_ref_i8_ptr_i8_ptr_i8_ptr_fn_ref_34_1b2ff(
    __first: *mut i8,
    mut __last: *mut i8,
    __comp: *mut Option<unsafe fn(u16, u16) -> bool>,
) {
    let comp_ref: *mut Option<unsafe fn(u16, u16) -> bool> = __comp;
    let mut n: isize = rt::ptr_diff(__last, __first);
    while n > 1 {
        __Cr___pop_heap__ClassicAlgPolicy_fn_i8_ptr_i8_ptr_i8_ptr_fn_ref_isize_35_12337(__first, __last, comp_ref, n);
        __last = __last.sub(1);
        n = n.wrapping_sub(1);
    }
}

#[inline]
pub unsafe fn __Cr___sort_heap__ClassicAlgPolicy_fn_ref_u8_ptr_u8_ptr_u8_ptr_fn_ref_34_35e73(
    __first: *mut u8,
    mut __last: *mut u8,
    __comp: *mut Option<unsafe fn(u16, u16) -> bool>,
) {
    let comp_ref: *mut Option<unsafe fn(u16, u16) -> bool> = __comp;
    let mut n: isize = rt::ptr_diff(__last, __first);
    while n > 1 {
        __Cr___pop_heap__ClassicAlgPolicy_fn_u8_ptr_u8_ptr_u8_ptr_fn_ref_isize_35_7e7ce(__first, __last, comp_ref, n);
        __last = __last.sub(1);
        n = n.wrapping_sub(1);
    }
}

#[inline]
pub unsafe fn __Cr___sort_heap__ClassicAlgPolicy_fn_ref_u32_ptr_u32_ptr_u32_ptr_fn_ref_34_50313(
    __first: *mut u32,
    mut __last: *mut u32,
    __comp: *mut Option<unsafe fn(u16, u16) -> bool>,
) {
    let comp_ref: *mut Option<unsafe fn(u16, u16) -> bool> = __comp;
    let mut n: isize = rt::ptr_diff(__last, __first);
    while n > 1 {
        __Cr___pop_heap__ClassicAlgPolicy_fn_u32_ptr_u32_ptr_u32_ptr_fn_ref_isize_35_45882(
            __first, __last, comp_ref, n,
        );
        __last = __last.sub(1);
        n = n.wrapping_sub(1);
    }
}

#[inline]
pub unsafe fn __sort_heap_a333(
    __first: *mut usize,
    mut __last: *mut usize,
    __comp: *mut Option<unsafe fn(u16, u16) -> bool>,
) {
    let comp_ref: *mut Option<unsafe fn(u16, u16) -> bool> = __comp;
    let mut n: isize = rt::ptr_diff(__last, __first);
    while n > 1 {
        __Cr___pop_heap__ClassicAlgPolicy_fn_usize_ptr_usize_ptr_usize_ptr_fn_ref_isize_35_9acc1(
            __first, __last, comp_ref, n,
        );
        __last = __last.sub(1);
        n = n.wrapping_sub(1);
    }
}

#[inline]
pub unsafe fn __sort_heap__ClassicAlgPolicy_fn_ref_u16_ptr(
    __first: *mut u16,
    mut __last: *mut u16,
    __comp: *mut Option<unsafe fn(u16, u16) -> bool>,
) {
    let comp_ref: *mut Option<unsafe fn(u16, u16) -> bool> = __comp;
    let mut n: isize = rt::ptr_diff(__last, __first);
    while n > 1 {
        __pop_heap__ClassicAlgPolicy_fn_u16_ptr(__first, __last, comp_ref, n);
        __last = __last.sub(1);
        n = n.wrapping_sub(1);
    }
}

#[inline]
pub unsafe fn __sort_heap_f37b(
    __first: UnalignedSlot_u16,
    mut __last: UnalignedSlot_u16,
    __comp: *mut Option<unsafe fn(u16, u16) -> bool>,
) {
    let comp_ref: *mut Option<unsafe fn(u16, u16) -> bool> = __comp;
    let mut n = op_sub_UnalignedSlot_u16(__last, __first);
    while n > 1 {
        __pop_heap_6386(__first, __last, comp_ref, n);
        SlotBase_UnalignedSlot_u16_u16_1::op_dec(&raw mut __last.base);
        n = n.wrapping_sub(1);
    }
}

#[inline]
pub unsafe fn __sort_heap_d1a8(
    __first: *mut *const CompilationDependency,
    mut __last: *mut *const CompilationDependency,
    __comp: *mut __less,
) {
    let comp_ref: *mut __less = __comp;
    let mut n: isize = rt::ptr_diff(__last, __first);
    while n > 1 {
        __pop_heap_3099(__first, __last, comp_ref, n);
        __last = __last.sub(1);
        n = n.wrapping_sub(1);
    }
}

#[inline]
pub unsafe fn __sort_heap_e6c1(__first: *mut pair_usize_usize, mut __last: *mut pair_usize_usize, __comp: *mut __less) {
    let comp_ref: *mut __less = __comp;
    let mut n: isize = rt::ptr_diff(__last, __first);
    while n > 1 {
        __pop_heap_fcc5(__first, __last, comp_ref, n);
        __last = __last.sub(1);
        n = n.wrapping_sub(1);
    }
}

#[inline]
pub unsafe fn __sort_heap_d706(__first: *mut string, mut __last: *mut string, __comp: *mut __less) {
    let comp_ref: *mut __less = __comp;
    let mut n: isize = rt::ptr_diff(__last, __first);
    while n > 1 {
        __pop_heap_4fbb(__first, __last, comp_ref, n);
        __last = __last.sub(1);
        n = n.wrapping_sub(1);
    }
}

#[inline]
pub unsafe fn __sort_heap_1c47(
    __first: *mut SharedFunctionInfoAndCount,
    mut __last: *mut SharedFunctionInfoAndCount,
    __comp: *mut __less,
) {
    let comp_ref: *mut __less = __comp;
    let mut n: isize = rt::ptr_diff(__last, __first);
    while n > 1 {
        __pop_heap_1aca(__first, __last, comp_ref, n);
        __last = __last.sub(1);
        n = n.wrapping_sub(1);
    }
}

#[inline]
pub unsafe fn __sort_heap_d73a(__first: UnalignedSlot_f64, mut __last: UnalignedSlot_f64, __comp: *mut __less) {
    let comp_ref: *mut __less = __comp;
    let mut n = op_sub_UnalignedSlot_f64(__last, __first);
    while n > 1 {
        __pop_heap_e155(__first, __last, comp_ref, n);
        SlotBase_UnalignedSlot_f64_f64_1::op_dec(&raw mut __last.base);
        n = n.wrapping_sub(1);
    }
}

#[inline]
pub unsafe fn __sort_heap_8a06(__first: UnalignedSlot_f32, mut __last: UnalignedSlot_f32, __comp: *mut __less) {
    let comp_ref: *mut __less = __comp;
    let mut n = op_sub_UnalignedSlot_f32(__last, __first);
    while n > 1 {
        __pop_heap_32d4(__first, __last, comp_ref, n);
        SlotBase_UnalignedSlot_f32_f32_1::op_dec(&raw mut __last.base);
        n = n.wrapping_sub(1);
    }
}

#[inline]
pub unsafe fn __sort_heap_9938(__first: UnalignedSlot_i32, mut __last: UnalignedSlot_i32, __comp: *mut __less) {
    let comp_ref: *mut __less = __comp;
    let mut n = op_sub_UnalignedSlot_i32(__last, __first);
    while n > 1 {
        __pop_heap_b9c7(__first, __last, comp_ref, n);
        SlotBase_UnalignedSlot_i32_i32_1::op_dec(&raw mut __last.base);
        n = n.wrapping_sub(1);
    }
}

#[inline]
pub unsafe fn __sort_heap_de67(__first: UnalignedSlot_isize, mut __last: UnalignedSlot_isize, __comp: *mut __less) {
    let comp_ref: *mut __less = __comp;
    let mut n = op_sub_UnalignedSlot_isize(__last, __first);
    while n > 1 {
        __pop_heap_62f7(__first, __last, comp_ref, n);
        SlotBase_UnalignedSlot_isize_isize_1::op_dec(&raw mut __last.base);
        n = n.wrapping_sub(1);
    }
}

#[inline]
pub unsafe fn __sort_heap_d0aa(__first: UnalignedSlot_i16, mut __last: UnalignedSlot_i16, __comp: *mut __less) {
    let comp_ref: *mut __less = __comp;
    let mut n = op_sub_UnalignedSlot_i16(__last, __first);
    while n > 1 {
        __pop_heap_694f(__first, __last, comp_ref, n);
        SlotBase_UnalignedSlot_i16_i16_1::op_dec(&raw mut __last.base);
        n = n.wrapping_sub(1);
    }
}

#[inline]
pub unsafe fn __sort_heap_281c(__first: UnalignedSlot_i8, mut __last: UnalignedSlot_i8, __comp: *mut __less) {
    let comp_ref: *mut __less = __comp;
    let mut n = crate::src::objects::slots::op_sub(__last, __first);
    while n > 1 {
        __pop_heap_010f(__first, __last, comp_ref, n);
        SlotBase_UnalignedSlot_i8_i8_1::op_dec(&raw mut __last.base);
        n = n.wrapping_sub(1);
    }
}

#[inline]
pub unsafe fn __sort_heap_eac4(__first: UnalignedSlot_u8, mut __last: UnalignedSlot_u8, __comp: *mut __less) {
    let comp_ref: *mut __less = __comp;
    let mut n = op_sub_UnalignedSlot_u8(__last, __first);
    while n > 1 {
        __pop_heap_b06e(__first, __last, comp_ref, n);
        SlotBase_UnalignedSlot_u8_u8_1::op_dec(&raw mut __last.base);
        n = n.wrapping_sub(1);
    }
}

#[inline]
pub unsafe fn __sort_heap_1307(__first: UnalignedSlot_u32, mut __last: UnalignedSlot_u32, __comp: *mut __less) {
    let comp_ref: *mut __less = __comp;
    let mut n = op_sub_UnalignedSlot_u32(__last, __first);
    while n > 1 {
        __pop_heap_c67d(__first, __last, comp_ref, n);
        SlotBase_UnalignedSlot_u32_u32_1::op_dec(&raw mut __last.base);
        n = n.wrapping_sub(1);
    }
}

#[inline]
pub unsafe fn __sort_heap_fff6(__first: UnalignedSlot_usize, mut __last: UnalignedSlot_usize, __comp: *mut __less) {
    let comp_ref: *mut __less = __comp;
    let mut n = op_sub_UnalignedSlot_usize(__last, __first);
    while n > 1 {
        __pop_heap_d156(__first, __last, comp_ref, n);
        SlotBase_UnalignedSlot_usize_usize_1::op_dec(&raw mut __last.base);
        n = n.wrapping_sub(1);
    }
}

#[inline]
pub unsafe fn __sort_heap_33e0(__first: UnalignedSlot_u16, mut __last: UnalignedSlot_u16, __comp: *mut __less) {
    let comp_ref: *mut __less = __comp;
    let mut n = op_sub_UnalignedSlot_u16(__last, __first);
    while n > 1 {
        __pop_heap_f6da(__first, __last, comp_ref, n);
        SlotBase_UnalignedSlot_u16_u16_1::op_dec(&raw mut __last.base);
        n = n.wrapping_sub(1);
    }
}

#[inline]
pub unsafe fn __sort_heap_fab2(__first: *mut *mut ObjectData, mut __last: *mut *mut ObjectData, __comp: *mut __less) {
    let comp_ref: *mut __less = __comp;
    let mut n: isize = rt::ptr_diff(__last, __first);
    while n > 1 {
        __pop_heap_f1d7(__first, __last, comp_ref, n);
        __last = __last.sub(1);
        n = n.wrapping_sub(1);
    }
}

#[inline]
pub unsafe fn __sort_heap_ad9b(
    __first: *mut *mut Capture,
    mut __last: *mut *mut Capture,
    __comp: *mut CaptureIndexLess,
) {
    let comp_ref: *mut CaptureIndexLess = __comp;
    let mut n: isize = rt::ptr_diff(__last, __first);
    while n > 1 {
        __pop_heap_b1e5(__first, __last, comp_ref, n);
        __last = __last.sub(1);
        n = n.wrapping_sub(1);
    }
}

#[inline]
pub unsafe fn __sort_heap_0b7b(
    __first: AtomicSlot,
    mut __last: AtomicSlot,
    __comp: *mut EnumIndexComparator_GlobalDictionary,
) {
    let comp_ref: *mut EnumIndexComparator_GlobalDictionary = __comp;
    let mut n = crate::src::objects::slots_atomic::op_sub(__last, __first);
    while n > 1 {
        __pop_heap_a2b7(__first, __last, comp_ref, n);
        SlotBase_AtomicSlot_u32_4::op_dec(&raw mut __last.base);
        n = n.wrapping_sub(1);
    }
}

#[inline]
pub unsafe fn __sort_heap_ba0e(
    __first: AtomicSlot,
    mut __last: AtomicSlot,
    __comp: *mut EnumIndexComparator_NameDictionary,
) {
    let comp_ref: *mut EnumIndexComparator_NameDictionary = __comp;
    let mut n = crate::src::objects::slots_atomic::op_sub(__last, __first);
    while n > 1 {
        __pop_heap_cbf4(__first, __last, comp_ref, n);
        SlotBase_AtomicSlot_u32_4::op_dec(&raw mut __last.base);
        n = n.wrapping_sub(1);
    }
}

#[inline]
pub unsafe fn __sort_heap_78ae(
    __first: *mut *mut LiveRange,
    mut __last: *mut *mut LiveRange,
    __comp: *mut LinearScanAllocator_InactiveLiveRangeOrdering,
) {
    let comp_ref: *mut LinearScanAllocator_InactiveLiveRangeOrdering = __comp;
    let mut n: isize = rt::ptr_diff(__last, __first);
    while n > 1 {
        __pop_heap_19c3(__first, __last, comp_ref, n);
        __last = __last.sub(1);
        n = n.wrapping_sub(1);
    }
}

#[inline]
pub unsafe fn __sort_heap_13d8(
    __first: *mut *mut TopLevelLiveRange,
    mut __last: *mut *mut TopLevelLiveRange,
    __comp: *mut LiveRangeOrdering,
) {
    let comp_ref: *mut LiveRangeOrdering = __comp;
    let mut n: isize = rt::ptr_diff(__last, __first);
    while n > 1 {
        __pop_heap_adc6(__first, __last, comp_ref, n);
        __last = __last.sub(1);
        n = n.wrapping_sub(1);
    }
}

#[inline]
pub unsafe fn __sort_heap__RangeAlgPolicy_432d(
    __first: *mut LoopInfo,
    mut __last: *mut LoopInfo,
    __comp: *mut _ProjectedPred_less_member,
) {
    let comp_ref: *mut _ProjectedPred_less_member = __comp;
    let mut n: isize = rt::ptr_diff(__last, __first);
    while n > 1 {
        __pop_heap__RangeAlgPolicy_3db9(__first, __last, comp_ref, n);
        __last = __last.sub(1);
        n = n.wrapping_sub(1);
    }
}

#[inline]
pub unsafe fn __sort_heap__RangeAlgPolicy_b18c(__first: *mut i32, mut __last: *mut i32, __comp: *mut greater_i32) {
    let comp_ref: *mut greater_i32 = __comp;
    let mut n: isize = rt::ptr_diff(__last, __first);
    while n > 1 {
        __pop_heap__RangeAlgPolicy_02f1(__first, __last, comp_ref, n);
        __last = __last.sub(1);
        n = n.wrapping_sub(1);
    }
}
