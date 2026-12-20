//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__algorithm/pop_heap.h

use crate::imports::__libcpp_verbose_abort_87ddb;
use crate::lib::__algorithm::comp::__less;
use crate::lib::__algorithm::iterator_operations::{_IterOps__ClassicAlgPolicy, _IterOps__RangeAlgPolicy};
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
    __sift_up_0580, __sift_up_06a9, __sift_up_12f4, __sift_up_1841, __sift_up_18a6, __sift_up_18b6, __sift_up_1903,
    __sift_up_1c49, __sift_up_1f51, __sift_up_2166, __sift_up_23b5, __sift_up_25ca, __sift_up_28ad, __sift_up_2d17,
    __sift_up_3145, __sift_up_353b, __sift_up_3c43, __sift_up_3cb4, __sift_up_3d23, __sift_up_449a, __sift_up_49c0,
    __sift_up_4bbf, __sift_up_509c, __sift_up_591a, __sift_up_5e17, __sift_up_5f05, __sift_up_61ae, __sift_up_667a,
    __sift_up_6a98, __sift_up_6fff, __sift_up_7074, __sift_up_7129, __sift_up_727c, __sift_up_744d, __sift_up_745a,
    __sift_up_74a5, __sift_up_7511, __sift_up_7799, __sift_up_7e57, __sift_up_83fd, __sift_up_8d46, __sift_up_90b1,
    __sift_up_93de, __sift_up_9a4f, __sift_up_9afe, __sift_up_9b28, __sift_up__ClassicAlgPolicy_fn_ref_u16_ptr,
    __sift_up__RangeAlgPolicy_0c11, __sift_up__RangeAlgPolicy_157e, __sift_up_a5db, __sift_up_a7b1, __sift_up_ae17,
    __sift_up_b4d3, __sift_up_b510, __sift_up_b73d, __sift_up_be31, __sift_up_c754, __sift_up_cfcb, __sift_up_d18e,
    __sift_up_d1da, __sift_up_d5bd, __sift_up_d6ea, __sift_up_dd50, __sift_up_ddb5, __sift_up_ef30, __sift_up_efe4,
    __sift_up_fdb7,
};
use crate::src::copies::lib::__algorithm::sift_down::{
    __Cr___floyd_sift_down__ClassicAlgPolicy_fn_ref_f32_ptr_f32_ptr_fn_ref_isize_84_29480,
    __Cr___floyd_sift_down__ClassicAlgPolicy_fn_ref_f32_ptr_f32_ptr_fn_ref_isize_84_3bf4e,
    __Cr___floyd_sift_down__ClassicAlgPolicy_fn_ref_f64_ptr_f64_ptr_fn_ref_isize_84_13cd0,
    __Cr___floyd_sift_down__ClassicAlgPolicy_fn_ref_f64_ptr_f64_ptr_fn_ref_isize_84_f8f77,
    __Cr___floyd_sift_down__ClassicAlgPolicy_fn_ref_i16_ptr_i16_ptr_fn_ref_isize_84_0af1d,
    __Cr___floyd_sift_down__ClassicAlgPolicy_fn_ref_i16_ptr_i16_ptr_fn_ref_isize_84_8ba41,
    __Cr___floyd_sift_down__ClassicAlgPolicy_fn_ref_i32_ptr_i32_ptr_fn_ref_isize_84_b5f3b,
    __Cr___floyd_sift_down__ClassicAlgPolicy_fn_ref_i32_ptr_i32_ptr_fn_ref_isize_84_e2339,
    __Cr___floyd_sift_down__ClassicAlgPolicy_fn_ref_i8_ptr_i8_ptr_fn_ref_isize_84_29937,
    __Cr___floyd_sift_down__ClassicAlgPolicy_fn_ref_i8_ptr_i8_ptr_fn_ref_isize_84_a3fcb,
    __Cr___floyd_sift_down__ClassicAlgPolicy_fn_ref_u32_ptr_u32_ptr_fn_ref_isize_84_49351,
    __Cr___floyd_sift_down__ClassicAlgPolicy_fn_ref_u32_ptr_u32_ptr_fn_ref_isize_84_7284a,
    __Cr___floyd_sift_down__ClassicAlgPolicy_fn_ref_u8_ptr_u8_ptr_fn_ref_isize_84_4ef38,
    __Cr___floyd_sift_down__ClassicAlgPolicy_fn_ref_u8_ptr_u8_ptr_fn_ref_isize_84_5b97a, __floyd_sift_down_00fe,
    __floyd_sift_down_04dd, __floyd_sift_down_07e1, __floyd_sift_down_0ba8, __floyd_sift_down_100b,
    __floyd_sift_down_14b3, __floyd_sift_down_1644, __floyd_sift_down_1faf, __floyd_sift_down_200e,
    __floyd_sift_down_2467, __floyd_sift_down_2f16, __floyd_sift_down_2f89, __floyd_sift_down_3599,
    __floyd_sift_down_48bf, __floyd_sift_down_4f7f, __floyd_sift_down_5ca5, __floyd_sift_down_5daf,
    __floyd_sift_down_67e1, __floyd_sift_down_6cde, __floyd_sift_down_7558, __floyd_sift_down_77d0,
    __floyd_sift_down_7c7d, __floyd_sift_down_7f6f, __floyd_sift_down_7f96, __floyd_sift_down_822f,
    __floyd_sift_down_8297, __floyd_sift_down_82b9, __floyd_sift_down_831a, __floyd_sift_down_8bfa,
    __floyd_sift_down_8d81, __floyd_sift_down_975e, __floyd_sift_down_9934, __floyd_sift_down_9f32,
    __floyd_sift_down__ClassicAlgPolicy_fn_ref_u16_ptr, __floyd_sift_down__RangeAlgPolicy_1838,
    __floyd_sift_down__RangeAlgPolicy_6078, __floyd_sift_down_a108, __floyd_sift_down_a1c0, __floyd_sift_down_a356,
    __floyd_sift_down_a7d3, __floyd_sift_down_a82a, __floyd_sift_down_adb0, __floyd_sift_down_ba66,
    __floyd_sift_down_bd3a, __floyd_sift_down_be7c, __floyd_sift_down_beb7, __floyd_sift_down_bef2,
    __floyd_sift_down_bf91, __floyd_sift_down_c0cc, __floyd_sift_down_ce3f, __floyd_sift_down_cebb,
    __floyd_sift_down_d046, __floyd_sift_down_d2df, __floyd_sift_down_d628, __floyd_sift_down_d87a,
    __floyd_sift_down_dc91, __floyd_sift_down_e188, __floyd_sift_down_e4da, __floyd_sift_down_e855,
    __floyd_sift_down_eef9, __floyd_sift_down_efea, __floyd_sift_down_f0c5, __floyd_sift_down_f222,
    __floyd_sift_down_f23f, __floyd_sift_down_f336, __floyd_sift_down_f375, __floyd_sift_down_f48b,
    __floyd_sift_down_f82e, __floyd_sift_down_fcc9,
};
use crate::src::copies::lib::__functional::operations::{greater_i32, less_BigUnit, less_NonblockingPriorityUnit};
use crate::src::copies::lib::__iterator::wrap_iter::{
    __wrap_iter_BigUnit_ptr, __wrap_iter_DelayedEntry_ptr, __wrap_iter_InliningTree_ptr_ptr,
    __wrap_iter_NonblockingPriorityUnit_ptr, __wrap_iter_u32_ptr, op_eq___wrap_iter_BigUnit_ptr_ref,
    op_eq___wrap_iter_DelayedEntry_ptr_ref, op_eq___wrap_iter_InliningTree_ptr_ptr_ref,
    op_eq___wrap_iter_NonblockingPriorityUnit_ptr_ref, op_eq___wrap_iter_u32_ptr_ref, op_sub_BigUnit_ptr,
    op_sub_DelayedEntry_ptr, op_sub_InliningTree_ptr_ptr, op_sub_NonblockingPriorityUnit_ptr, op_sub_u32_ptr,
};
use crate::src::copies::lib::__memory::unique_ptr::unique_ptr_WasmCode;
use crate::src::copies::lib::__utility::pair::{
    pair_const_void_ptr_const_void_ptr, pair_usize_NormalPage_ptr, pair_usize_u32,
};
use crate::src::copies::lib::deque::{
    __deque_iterator_31f5, __deque_iterator_933d, op_eq___deque_iterator_31f5_ref, op_eq___deque_iterator_933d_ref,
    op_sub, op_sub___deque_iterator_933d_ref,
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
use crate::src::libplatform::default_foreground_task_runner::{
    DefaultForegroundTaskRunner_DelayedEntry, DefaultForegroundTaskRunner_DelayedEntryCompare,
};
use crate::src::maglev::maglev_graph::MaglevCallSiteInfoCompare;
use crate::src::maglev::maglev_graph_builder::MaglevCallSiteInfo;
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
    SlotBase_UnalignedSlot_u8_u8_1, SlotBase_UnalignedSlot_usize_usize_1, UnalignedSlot_f32,
    UnalignedSlot_f32_Reference, UnalignedSlot_f64, UnalignedSlot_f64_Reference, UnalignedSlot_i16,
    UnalignedSlot_i16_Reference, UnalignedSlot_i32, UnalignedSlot_i32_Reference, UnalignedSlot_i8,
    UnalignedSlot_i8_Reference, UnalignedSlot_isize, UnalignedSlot_isize_Reference, UnalignedSlot_u16,
    UnalignedSlot_u16_Reference, UnalignedSlot_u32, UnalignedSlot_u32_Reference, UnalignedSlot_u8,
    UnalignedSlot_u8_Reference, UnalignedSlot_usize, UnalignedSlot_usize_Reference, op_sub_UnalignedSlot_f32,
    op_sub_UnalignedSlot_f64, op_sub_UnalignedSlot_i16, op_sub_UnalignedSlot_i32, op_sub_UnalignedSlot_isize,
    op_sub_UnalignedSlot_u16, op_sub_UnalignedSlot_u32, op_sub_UnalignedSlot_u8, op_sub_UnalignedSlot_usize,
};
use crate::src::objects::slots_atomic::{AtomicSlot, AtomicSlot_Reference};
use crate::src::profiler::heap_snapshot_generator::CollectScopeTree_Lambda;
use crate::src::regexp::regexp::CaptureIndexLess;
use crate::src::regexp::regexp_ast::Capture;
use crate::src::snapshot::serializer::Serializer_OptimizeBackReferences_Lambda;
use crate::src::snapshot::sort_builtins::{
    BuiltinsSorter_BuiltinDensitySlot, BuiltinsSorter_InitializeClusters_Lambda,
    BuiltinsSorter_SortClusters_Lambda_144, Cluster,
};
use crate::src::wasm::baseline::liftoff_assembler::{LiftoffStackSlots_Slot, LiftoffStackSlots_SortInPushOrder_Lambda};
use crate::src::wasm::inlining_tree::TreeNodeOrdering;
use crate::src::wasm::wasm_code_manager::{NativeModule_TransferNewOwnedCodeLocked_Lambda, WasmCode};
use crate::src::wasm::wasm_serialization::ExternalReferenceList_ctor_Lambda;
use crate::src::wasm::wasm_wrapper_cache::{
    WasmWrapperCache_ImportWrapperCacheKey_Free_Lambda, WasmWrapperCache_StackEntryWrapperCacheKey_Free_Lambda,
};

#[inline]
pub unsafe fn __pop_heap_2640(
    __first: *mut FastIterateArray_Entry,
    mut __last: *mut FastIterateArray_Entry,
    __comp: *mut FastIterateArray_Lambda,
    __len: isize,
) {
    rt::check!(__len > 0, __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"pop_heap.h:40: libc++ Hardening assertion __len > 0 failed: The heap given to pop_heap must be non-empty\n".as_ptr()));
    let comp_ref: *mut FastIterateArray_Lambda = __comp;
    if __len > 1 {
        let top = *_IterOps__ClassicAlgPolicy::__Cr___iter_move_Entry_ptr_ref_0_Entry_ptr_ref_117_718d7(__first);
        let mut hole = __floyd_sift_down_a82a(__first, comp_ref, __len);
        __last = __last.sub(1);
        if hole == __last {
            *hole = top;
        } else {
            *hole = *_IterOps__ClassicAlgPolicy::__Cr___iter_move_Entry_ptr_ref_0_Entry_ptr_ref_117_718d7(__last);
            hole = hole.add(1);
            *__last = top;
            __sift_up_9a4f(__first, hole, comp_ref, rt::ptr_diff(hole, __first));
        }
    }
}

#[inline]
pub unsafe fn __pop_heap_2f5e(
    __first: __deque_iterator_31f5,
    mut __last: __deque_iterator_31f5,
    __comp: *mut OptimizingCompileOutputQueue_InstallGeneratedBuiltins_Lambda,
    __len: isize,
) {
    rt::check!(__len > 0, __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"pop_heap.h:40: libc++ Hardening assertion __len > 0 failed: The heap given to pop_heap must be non-empty\n".as_ptr()));
    let comp_ref: *mut OptimizingCompileOutputQueue_InstallGeneratedBuiltins_Lambda = __comp;
    if __len > 1 {
        let top = *_IterOps__ClassicAlgPolicy::__iter_move_4577(__first);
        let mut hole = __floyd_sift_down_e188(__first, comp_ref, __len);
        __deque_iterator_31f5::op_dec(&raw mut __last);
        if op_eq___deque_iterator_31f5_ref(hole, __last) {
            *hole.op_deref() = top;
        } else {
            *hole.op_deref() = *_IterOps__ClassicAlgPolicy::__iter_move_4577(__last);
            __deque_iterator_31f5::op_inc(&raw mut hole);
            *__last.op_deref() = top;
            __sift_up_5f05(__first, hole, comp_ref, op_sub(hole, __first));
        }
    }
}

#[inline]
pub unsafe fn __pop_heap_91e7(
    __first: __deque_iterator_933d,
    mut __last: __deque_iterator_933d,
    __comp: *mut CodeGenerator_AssembleCode_Lambda,
    __len: isize,
) {
    rt::check!(__len > 0, __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"pop_heap.h:40: libc++ Hardening assertion __len > 0 failed: The heap given to pop_heap must be non-empty\n".as_ptr()));
    let comp_ref: *mut CodeGenerator_AssembleCode_Lambda = __comp;
    if __len > 1 {
        let top = *_IterOps__ClassicAlgPolicy::__iter_move_ca20(__first);
        let mut hole = __floyd_sift_down_7c7d(__first, comp_ref, __len);
        __deque_iterator_933d::op_dec(&raw mut __last);
        if op_eq___deque_iterator_933d_ref(hole, __last) {
            *hole.op_deref() = top;
        } else {
            *hole.op_deref() = *_IterOps__ClassicAlgPolicy::__iter_move_ca20(__last);
            __deque_iterator_933d::op_inc(&raw mut hole);
            *__last.op_deref() = top;
            __sift_up_745a(__first, hole, comp_ref, op_sub___deque_iterator_933d_ref(hole, __first));
        }
    }
}

#[inline]
pub unsafe fn __pop_heap_c7b9(
    __first: *mut *const TemplateHashMapEntry_d008,
    mut __last: *mut *const TemplateHashMapEntry_d008,
    __comp: *mut PendingDependencies_InstallAllPredictable_Lambda,
    __len: isize,
) {
    rt::check!(__len > 0, __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"pop_heap.h:40: libc++ Hardening assertion __len > 0 failed: The heap given to pop_heap must be non-empty\n".as_ptr()));
    let comp_ref: *mut PendingDependencies_InstallAllPredictable_Lambda = __comp;
    if __len > 1 {
        let top = *_IterOps__ClassicAlgPolicy::__iter_move_430c(__first);
        let mut hole = __floyd_sift_down_adb0(__first, comp_ref, __len);
        __last = __last.sub(1);
        if hole == __last {
            *hole = top;
        } else {
            *hole = *_IterOps__ClassicAlgPolicy::__iter_move_430c(__last);
            hole = hole.add(1);
            *__last = top;
            __sift_up_7074(__first, hole, comp_ref, rt::ptr_diff(hole, __first));
        }
    }
}

#[inline]
pub unsafe fn __pop_heap__ClassicAlgPolicy_Lambda_i32_ptr(
    __first: *mut i32,
    mut __last: *mut i32,
    __comp: *mut GraphBuilder_Run_Lambda,
    __len: isize,
) {
    rt::check!(__len > 0, __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"pop_heap.h:40: libc++ Hardening assertion __len > 0 failed: The heap given to pop_heap must be non-empty\n".as_ptr()));
    let comp_ref: *mut GraphBuilder_Run_Lambda = __comp;
    if __len > 1 {
        let top = *_IterOps__ClassicAlgPolicy::__iter_move_i32_ptr_ref_0(__first);
        let mut hole = __floyd_sift_down_beb7(__first, comp_ref, __len);
        __last = __last.sub(1);
        if hole == __last {
            *hole = top;
        } else {
            *hole = *_IterOps__ClassicAlgPolicy::__iter_move_i32_ptr_ref_0(__last);
            hole = hole.add(1);
            *__last = top;
            __sift_up_1f51(__first, hole, comp_ref, rt::ptr_diff(hole, __first));
        }
    }
}

#[inline]
pub unsafe fn __pop_heap_5247(
    __first: *mut pair_usize_u32,
    mut __last: *mut pair_usize_u32,
    __comp: *mut op_shl_Lambda_307,
    __len: isize,
) {
    rt::check!(__len > 0, __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"pop_heap.h:40: libc++ Hardening assertion __len > 0 failed: The heap given to pop_heap must be non-empty\n".as_ptr()));
    let comp_ref: *mut op_shl_Lambda_307 = __comp;
    if __len > 1 {
        let mut top = *_IterOps__ClassicAlgPolicy::__iter_move_pair_usize_u32_ptr_ref_0(__first);
        let mut hole = __floyd_sift_down_831a(__first, comp_ref, __len);
        __last = __last.sub(1);
        if hole == __last {
            pair_usize_u32::op_assign(hole, &raw mut top);
        } else {
            pair_usize_u32::op_assign(hole, _IterOps__ClassicAlgPolicy::__iter_move_pair_usize_u32_ptr_ref_0(__last));
            hole = hole.add(1);
            pair_usize_u32::op_assign(__last, &raw mut top);
            __sift_up_9afe(__first, hole, comp_ref, rt::ptr_diff(hole, __first));
        }
    }
}

#[inline]
pub unsafe fn __pop_heap_0658(
    __first: *mut pair_const_void_ptr_const_void_ptr,
    mut __last: *mut pair_const_void_ptr_const_void_ptr,
    __comp: *mut TracedHandles_GetNodeBounds_Lambda,
    __len: isize,
) {
    rt::check!(__len > 0, __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"pop_heap.h:40: libc++ Hardening assertion __len > 0 failed: The heap given to pop_heap must be non-empty\n".as_ptr()));
    let comp_ref: *mut TracedHandles_GetNodeBounds_Lambda = __comp;
    if __len > 1 {
        let mut top = *_IterOps__ClassicAlgPolicy::__iter_move_5fd2(__first);
        let mut hole = __floyd_sift_down_a356(__first, comp_ref, __len);
        __last = __last.sub(1);
        if hole == __last {
            pair_const_void_ptr_const_void_ptr::op_assign(hole, &raw mut top);
        } else {
            pair_const_void_ptr_const_void_ptr::op_assign(hole, _IterOps__ClassicAlgPolicy::__iter_move_5fd2(__last));
            hole = hole.add(1);
            pair_const_void_ptr_const_void_ptr::op_assign(__last, &raw mut top);
            __sift_up_74a5(__first, hole, comp_ref, rt::ptr_diff(hole, __first));
        }
    }
}

#[inline]
pub unsafe fn __pop_heap_08a9(
    __first: *mut *mut BasePage,
    mut __last: *mut *mut BasePage,
    __comp: *mut PrepareForSweepVisitor_VisitNormalPageSpace_Lambda_927,
    __len: isize,
) {
    rt::check!(__len > 0, __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"pop_heap.h:40: libc++ Hardening assertion __len > 0 failed: The heap given to pop_heap must be non-empty\n".as_ptr()));
    let comp_ref: *mut PrepareForSweepVisitor_VisitNormalPageSpace_Lambda_927 = __comp;
    if __len > 1 {
        let top = *_IterOps__ClassicAlgPolicy::__iter_move_BasePage_ptr_ptr_ref_0(__first);
        let mut hole = __floyd_sift_down_0ba8(__first, comp_ref, __len);
        __last = __last.sub(1);
        if hole == __last {
            *hole = top;
        } else {
            *hole = *_IterOps__ClassicAlgPolicy::__iter_move_BasePage_ptr_ptr_ref_0(__last);
            hole = hole.add(1);
            *__last = top;
            __sift_up_9b28(__first, hole, comp_ref, rt::ptr_diff(hole, __first));
        }
    }
}

#[inline]
pub unsafe fn __pop_heap_90f2(
    __first: *mut pair_usize_NormalPage_ptr,
    mut __last: *mut pair_usize_NormalPage_ptr,
    __comp: *mut MarkCompactCollector_CollectEvacuationCandidates_Lambda,
    __len: isize,
) {
    rt::check!(__len > 0, __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"pop_heap.h:40: libc++ Hardening assertion __len > 0 failed: The heap given to pop_heap must be non-empty\n".as_ptr()));
    let comp_ref: *mut MarkCompactCollector_CollectEvacuationCandidates_Lambda = __comp;
    if __len > 1 {
        let mut top = *_IterOps__ClassicAlgPolicy::__iter_move_1811(__first);
        let mut hole = __floyd_sift_down_d2df(__first, comp_ref, __len);
        __last = __last.sub(1);
        if hole == __last {
            pair_usize_NormalPage_ptr::op_assign(hole, &raw mut top);
        } else {
            pair_usize_NormalPage_ptr::op_assign(hole, _IterOps__ClassicAlgPolicy::__iter_move_1811(__last));
            hole = hole.add(1);
            pair_usize_NormalPage_ptr::op_assign(__last, &raw mut top);
            __sift_up_7129(__first, hole, comp_ref, rt::ptr_diff(hole, __first));
        }
    }
}

#[inline]
pub unsafe fn __pop_heap_07e4(
    __first: *mut ObjectStats_ObjectData,
    mut __last: *mut ObjectStats_ObjectData,
    __comp: *mut ObjectStats_PrintJSON_Lambda_call_vector_ObjectData_Lambda,
    __len: isize,
) {
    rt::check!(__len > 0, __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"pop_heap.h:40: libc++ Hardening assertion __len > 0 failed: The heap given to pop_heap must be non-empty\n".as_ptr()));
    let comp_ref: *mut ObjectStats_PrintJSON_Lambda_call_vector_ObjectData_Lambda = __comp;
    if __len > 1 {
        let top = *_IterOps__ClassicAlgPolicy::__iter_move_ObjectData_ptr_ref_0(__first);
        let mut hole = __floyd_sift_down_f375(__first, comp_ref, __len);
        __last = __last.sub(1);
        if hole == __last {
            *hole = top;
        } else {
            *hole = *_IterOps__ClassicAlgPolicy::__iter_move_ObjectData_ptr_ref_0(__last);
            hole = hole.add(1);
            *__last = top;
            __sift_up_591a(__first, hole, comp_ref, rt::ptr_diff(hole, __first));
        }
    }
}

#[inline]
pub unsafe fn __pop_heap_168d(
    __first: *mut *mut ControlNode,
    mut __last: *mut *mut ControlNode,
    __comp: *mut HighestPostDominatingHole_16_Lambda,
    __len: isize,
) {
    rt::check!(__len > 0, __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"pop_heap.h:40: libc++ Hardening assertion __len > 0 failed: The heap given to pop_heap must be non-empty\n".as_ptr()));
    let comp_ref: *mut HighestPostDominatingHole_16_Lambda = __comp;
    if __len > 1 {
        let top = *_IterOps__ClassicAlgPolicy::__iter_move_ControlNode_ptr_ptr_ref_0(__first);
        let mut hole = __floyd_sift_down_8297(__first, comp_ref, __len);
        __last = __last.sub(1);
        if hole == __last {
            *hole = top;
        } else {
            *hole = *_IterOps__ClassicAlgPolicy::__iter_move_ControlNode_ptr_ptr_ref_0(__last);
            hole = hole.add(1);
            *__last = top;
            __sift_up_d5bd(__first, hole, comp_ref, rt::ptr_diff(hole, __first));
        }
    }
}

#[inline]
pub unsafe fn __pop_heap_81af(
    __first: AtomicSlot,
    mut __last: AtomicSlot,
    __comp: *mut SortIndices_Lambda,
    __len: i32,
) {
    rt::check!(__len > 0, __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"pop_heap.h:40: libc++ Hardening assertion __len > 0 failed: The heap given to pop_heap must be non-empty\n".as_ptr()));
    let comp_ref: *mut SortIndices_Lambda = __comp;
    if __len > 1 {
        let top: u32 = _IterOps__ClassicAlgPolicy::__iter_move_AtomicSlot_ref_0(__first).to_u32();
        let mut hole = __floyd_sift_down_200e(__first, comp_ref, __len);
        SlotBase_AtomicSlot_u32_4::op_dec(&raw mut __last.base);
        if hole.base.op_eq(__last.base) {
            AtomicSlot_Reference::op_assign(&mut hole.op_deref(), top);
        } else {
            AtomicSlot_Reference::op_assign_Reference_ref(
                &mut hole.op_deref(),
                _IterOps__ClassicAlgPolicy::__iter_move_AtomicSlot_ref_0(__last),
            );
            SlotBase_AtomicSlot_u32_4::op_inc(&raw mut hole.base);
            AtomicSlot_Reference::op_assign(&mut __last.op_deref(), top);
            __sift_up_8d46(__first, hole, comp_ref, crate::src::objects::slots_atomic::op_sub(hole, __first));
        }
    }
}

#[inline]
pub unsafe fn __pop_heap_68e7(
    __first: *mut Handle_String_,
    mut __last: *mut Handle_String_,
    __comp: *mut Module_GetModuleNamespace_Lambda,
    __len: isize,
) {
    rt::check!(__len > 0, __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"pop_heap.h:40: libc++ Hardening assertion __len > 0 failed: The heap given to pop_heap must be non-empty\n".as_ptr()));
    let comp_ref: *mut Module_GetModuleNamespace_Lambda = __comp;
    if __len > 1 {
        let top = *_IterOps__ClassicAlgPolicy::__iter_move_Handle_String__ptr_ref_0(__first);
        let mut hole = __floyd_sift_down_be7c(__first, comp_ref, __len);
        __last = __last.sub(1);
        if hole == __last {
            *hole = top;
        } else {
            *hole = *_IterOps__ClassicAlgPolicy::__iter_move_Handle_String__ptr_ref_0(__last);
            hole = hole.add(1);
            *__last = top;
            __sift_up_7511(__first, hole, comp_ref, rt::ptr_diff(hole, __first));
        }
    }
}

#[inline]
pub unsafe fn __pop_heap_5cc0(
    __first: *mut *mut Variable,
    mut __last: *mut *mut Variable,
    __comp: *mut CollectScopeTree_Lambda,
    __len: isize,
) {
    rt::check!(__len > 0, __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"pop_heap.h:40: libc++ Hardening assertion __len > 0 failed: The heap given to pop_heap must be non-empty\n".as_ptr()));
    let comp_ref: *mut CollectScopeTree_Lambda = __comp;
    if __len > 1 {
        let top = *_IterOps__ClassicAlgPolicy::__iter_move_Variable_ptr_ptr_ref_0(__first);
        let mut hole = __floyd_sift_down_f336(__first, comp_ref, __len);
        __last = __last.sub(1);
        if hole == __last {
            *hole = top;
        } else {
            *hole = *_IterOps__ClassicAlgPolicy::__iter_move_Variable_ptr_ptr_ref_0(__last);
            hole = hole.add(1);
            *__last = top;
            __sift_up_18a6(__first, hole, comp_ref, rt::ptr_diff(hole, __first));
        }
    }
}

#[inline]
pub unsafe fn __pop_heap_e4ba(
    __first: __wrap_iter_u32_ptr,
    mut __last: __wrap_iter_u32_ptr,
    __comp: *mut Serializer_OptimizeBackReferences_Lambda,
    __len: isize,
) {
    rt::check!(__len > 0, __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"pop_heap.h:40: libc++ Hardening assertion __len > 0 failed: The heap given to pop_heap must be non-empty\n".as_ptr()));
    let comp_ref: *mut Serializer_OptimizeBackReferences_Lambda = __comp;
    if __len > 1 {
        let top = *_IterOps__ClassicAlgPolicy::__iter_move___wrap_iter_u32_ptr_ref_0(__first);
        let mut hole = __floyd_sift_down_77d0(__first, comp_ref, __len);
        __wrap_iter_u32_ptr::op_dec(&raw mut __last);
        if op_eq___wrap_iter_u32_ptr_ref(hole, __last) {
            *hole.op_deref() = top;
        } else {
            *hole.op_deref() = *_IterOps__ClassicAlgPolicy::__iter_move___wrap_iter_u32_ptr_ref_0(__last);
            __wrap_iter_u32_ptr::op_inc(&raw mut hole);
            *__last.op_deref() = top;
            __sift_up_ef30(__first, hole, comp_ref, op_sub_u32_ptr(hole, __first));
        }
    }
}

#[inline]
pub unsafe fn __pop_heap_8542(
    __first: *mut *mut Cluster,
    mut __last: *mut *mut Cluster,
    __comp: *mut BuiltinsSorter_SortClusters_Lambda_144,
    __len: isize,
) {
    rt::check!(__len > 0, __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"pop_heap.h:40: libc++ Hardening assertion __len > 0 failed: The heap given to pop_heap must be non-empty\n".as_ptr()));
    let comp_ref: *mut BuiltinsSorter_SortClusters_Lambda_144 = __comp;
    if __len > 1 {
        let top = *_IterOps__ClassicAlgPolicy::__iter_move_Cluster_ptr_ptr_ref_0(__first);
        let mut hole = __floyd_sift_down_7f96(__first, comp_ref, __len);
        __last = __last.sub(1);
        if hole == __last {
            *hole = top;
        } else {
            *hole = *_IterOps__ClassicAlgPolicy::__iter_move_Cluster_ptr_ptr_ref_0(__last);
            hole = hole.add(1);
            *__last = top;
            __sift_up_6a98(__first, hole, comp_ref, rt::ptr_diff(hole, __first));
        }
    }
}

#[inline]
pub unsafe fn __pop_heap_82a0(
    __first: *mut BuiltinsSorter_BuiltinDensitySlot,
    mut __last: *mut BuiltinsSorter_BuiltinDensitySlot,
    __comp: *mut BuiltinsSorter_InitializeClusters_Lambda,
    __len: isize,
) {
    rt::check!(__len > 0, __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"pop_heap.h:40: libc++ Hardening assertion __len > 0 failed: The heap given to pop_heap must be non-empty\n".as_ptr()));
    let comp_ref: *mut BuiltinsSorter_InitializeClusters_Lambda = __comp;
    if __len > 1 {
        let top = *_IterOps__ClassicAlgPolicy::__iter_move_BuiltinDensitySlot_ptr_ref_0(__first);
        let mut hole = __floyd_sift_down_f23f(__first, comp_ref, __len);
        __last = __last.sub(1);
        if hole == __last {
            *hole = top;
        } else {
            *hole = *_IterOps__ClassicAlgPolicy::__iter_move_BuiltinDensitySlot_ptr_ref_0(__last);
            hole = hole.add(1);
            *__last = top;
            __sift_up_d1da(__first, hole, comp_ref, rt::ptr_diff(hole, __first));
        }
    }
}

#[inline]
pub unsafe fn __pop_heap_33a5(
    __first: *mut LiftoffStackSlots_Slot,
    mut __last: *mut LiftoffStackSlots_Slot,
    __comp: *mut LiftoffStackSlots_SortInPushOrder_Lambda,
    __len: isize,
) {
    rt::check!(__len > 0, __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"pop_heap.h:40: libc++ Hardening assertion __len > 0 failed: The heap given to pop_heap must be non-empty\n".as_ptr()));
    let comp_ref: *mut LiftoffStackSlots_SortInPushOrder_Lambda = __comp;
    if __len > 1 {
        let top = *_IterOps__ClassicAlgPolicy::__iter_move_Slot_ptr_ref_0(__first);
        let mut hole = __floyd_sift_down_4f7f(__first, comp_ref, __len);
        __last = __last.sub(1);
        if hole == __last {
            *hole = top;
        } else {
            *hole = *_IterOps__ClassicAlgPolicy::__iter_move_Slot_ptr_ref_0(__last);
            hole = hole.add(1);
            *__last = top;
            __sift_up_7799(__first, hole, comp_ref, rt::ptr_diff(hole, __first));
        }
    }
}

#[inline]
pub unsafe fn __pop_heap_b3c3(
    __first: *mut unique_ptr_WasmCode,
    mut __last: *mut unique_ptr_WasmCode,
    __comp: *mut NativeModule_TransferNewOwnedCodeLocked_Lambda,
    __len: isize,
) {
    rt::check!(__len > 0, __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"pop_heap.h:40: libc++ Hardening assertion __len > 0 failed: The heap given to pop_heap must be non-empty\n".as_ptr()));
    let comp_ref: *mut NativeModule_TransferNewOwnedCodeLocked_Lambda = __comp;
    if __len > 1 {
        let mut top =
            unique_ptr_WasmCode::new(_IterOps__ClassicAlgPolicy::__iter_move_unique_ptr_WasmCode_ptr_ref_0(__first));
        let ___top = rt::guard(&raw mut top);
        let mut hole = __floyd_sift_down_100b(__first, comp_ref, __len);
        __last = __last.sub(1);
        if hole == __last {
            unique_ptr_WasmCode::op_assign(hole, &raw mut top);
        } else {
            unique_ptr_WasmCode::op_assign(
                hole,
                _IterOps__ClassicAlgPolicy::__iter_move_unique_ptr_WasmCode_ptr_ref_0(__last),
            );
            hole = hole.add(1);
            unique_ptr_WasmCode::op_assign(__last, &raw mut top);
            __sift_up_61ae(__first, hole, comp_ref, rt::ptr_diff(hole, __first));
        }
    }
}

#[inline]
pub unsafe fn __pop_heap__ClassicAlgPolicy_Lambda_u32_ptr(
    __first: *mut u32,
    mut __last: *mut u32,
    __comp: *mut ExternalReferenceList_ctor_Lambda,
    __len: isize,
) {
    rt::check!(__len > 0, __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"pop_heap.h:40: libc++ Hardening assertion __len > 0 failed: The heap given to pop_heap must be non-empty\n".as_ptr()));
    let comp_ref: *mut ExternalReferenceList_ctor_Lambda = __comp;
    if __len > 1 {
        let top = *_IterOps__ClassicAlgPolicy::__iter_move_u32_ptr_ref_0(__first);
        let mut hole = __floyd_sift_down_7558(__first, comp_ref, __len);
        __last = __last.sub(1);
        if hole == __last {
            *hole = top;
        } else {
            *hole = *_IterOps__ClassicAlgPolicy::__iter_move_u32_ptr_ref_0(__last);
            hole = hole.add(1);
            *__last = top;
            __sift_up_353b(__first, hole, comp_ref, rt::ptr_diff(hole, __first));
        }
    }
}

#[inline]
pub unsafe fn __pop_heap_302f(
    __first: *mut *mut WasmCode,
    mut __last: *mut *mut WasmCode,
    __comp: *mut WasmWrapperCache_StackEntryWrapperCacheKey_Free_Lambda,
    __len: isize,
) {
    rt::check!(__len > 0, __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"pop_heap.h:40: libc++ Hardening assertion __len > 0 failed: The heap given to pop_heap must be non-empty\n".as_ptr()));
    let comp_ref: *mut WasmWrapperCache_StackEntryWrapperCacheKey_Free_Lambda = __comp;
    if __len > 1 {
        let top = *_IterOps__ClassicAlgPolicy::__iter_move_WasmCode_ptr_ptr_ref_0(__first);
        let mut hole = __floyd_sift_down_d628(__first, comp_ref, __len);
        __last = __last.sub(1);
        if hole == __last {
            *hole = top;
        } else {
            *hole = *_IterOps__ClassicAlgPolicy::__iter_move_WasmCode_ptr_ptr_ref_0(__last);
            hole = hole.add(1);
            *__last = top;
            __sift_up_4bbf(__first, hole, comp_ref, rt::ptr_diff(hole, __first));
        }
    }
}

#[inline]
pub unsafe fn __pop_heap_b7f1(
    __first: *mut *mut WasmCode,
    mut __last: *mut *mut WasmCode,
    __comp: *mut WasmWrapperCache_ImportWrapperCacheKey_Free_Lambda,
    __len: isize,
) {
    rt::check!(__len > 0, __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"pop_heap.h:40: libc++ Hardening assertion __len > 0 failed: The heap given to pop_heap must be non-empty\n".as_ptr()));
    let comp_ref: *mut WasmWrapperCache_ImportWrapperCacheKey_Free_Lambda = __comp;
    if __len > 1 {
        let top = *_IterOps__ClassicAlgPolicy::__iter_move_WasmCode_ptr_ptr_ref_0(__first);
        let mut hole = __floyd_sift_down_67e1(__first, comp_ref, __len);
        __last = __last.sub(1);
        if hole == __last {
            *hole = top;
        } else {
            *hole = *_IterOps__ClassicAlgPolicy::__iter_move_WasmCode_ptr_ptr_ref_0(__last);
            hole = hole.add(1);
            *__last = top;
            __sift_up_d6ea(__first, hole, comp_ref, rt::ptr_diff(hole, __first));
        }
    }
}

#[inline]
pub unsafe fn __pop_heap_6c58(
    __first: *mut BreakLocation,
    mut __last: *mut BreakLocation,
    __comp: *mut Option<unsafe fn(*const BreakLocation, *const BreakLocation) -> bool>,
    __len: isize,
) {
    rt::check!(__len > 0, __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"pop_heap.h:40: libc++ Hardening assertion __len > 0 failed: The heap given to pop_heap must be non-empty\n".as_ptr()));
    let comp_ref: *mut Option<unsafe fn(*const BreakLocation, *const BreakLocation) -> bool> = __comp;
    if __len > 1 {
        let mut top = *_IterOps__ClassicAlgPolicy::__iter_move_BreakLocation_ptr_ref_0(__first);
        let mut hole = __floyd_sift_down_bf91(__first, comp_ref, __len);
        __last = __last.sub(1);
        if hole == __last {
            BreakLocation::op_assign(hole, &raw mut top);
        } else {
            BreakLocation::op_assign(hole, _IterOps__ClassicAlgPolicy::__iter_move_BreakLocation_ptr_ref_0(__last));
            hole = hole.add(1);
            BreakLocation::op_assign(__last, &raw mut top);
            __sift_up_28ad(__first, hole, comp_ref, rt::ptr_diff(hole, __first));
        }
    }
}

#[inline]
pub unsafe fn __pop_heap_47e8(
    __first: *mut CoverageBlock,
    mut __last: *mut CoverageBlock,
    __comp: *mut Option<unsafe fn(*const CoverageBlock, *const CoverageBlock) -> bool>,
    __len: isize,
) {
    rt::check!(__len > 0, __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"pop_heap.h:40: libc++ Hardening assertion __len > 0 failed: The heap given to pop_heap must be non-empty\n".as_ptr()));
    let comp_ref: *mut Option<unsafe fn(*const CoverageBlock, *const CoverageBlock) -> bool> = __comp;
    if __len > 1 {
        let top = *_IterOps__ClassicAlgPolicy::__iter_move_CoverageBlock_ptr_ref_0(__first);
        let mut hole = __floyd_sift_down_f82e(__first, comp_ref, __len);
        __last = __last.sub(1);
        if hole == __last {
            *hole = top;
        } else {
            *hole = *_IterOps__ClassicAlgPolicy::__iter_move_CoverageBlock_ptr_ref_0(__last);
            hole = hole.add(1);
            *__last = top;
            __sift_up_6fff(__first, hole, comp_ref, rt::ptr_diff(hole, __first));
        }
    }
}

#[inline]
pub unsafe fn __pop_heap_4e84(
    __first: *mut *mut NormalPage,
    mut __last: *mut *mut NormalPage,
    __comp: *mut Option<unsafe fn(*const NormalPage, *const NormalPage) -> bool>,
    __len: isize,
) {
    rt::check!(__len > 0, __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"pop_heap.h:40: libc++ Hardening assertion __len > 0 failed: The heap given to pop_heap must be non-empty\n".as_ptr()));
    let comp_ref: *mut Option<unsafe fn(*const NormalPage, *const NormalPage) -> bool> = __comp;
    if __len > 1 {
        let top = *_IterOps__ClassicAlgPolicy::__iter_move_NormalPage_ptr_ptr_ref_0(__first);
        let mut hole = __floyd_sift_down_2f89(__first, comp_ref, __len);
        __last = __last.sub(1);
        if hole == __last {
            *hole = top;
        } else {
            *hole = *_IterOps__ClassicAlgPolicy::__iter_move_NormalPage_ptr_ptr_ref_0(__last);
            hole = hole.add(1);
            *__last = top;
            __sift_up_83fd(__first, hole, comp_ref, rt::ptr_diff(hole, __first));
        }
    }
}

#[inline]
pub unsafe fn __pop_heap_4cec(
    __first: *mut NumberFormatSpan,
    mut __last: *mut NumberFormatSpan,
    __comp: *mut Option<unsafe fn(*const NumberFormatSpan, *const NumberFormatSpan) -> bool>,
    __len: isize,
) {
    rt::check!(__len > 0, __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"pop_heap.h:40: libc++ Hardening assertion __len > 0 failed: The heap given to pop_heap must be non-empty\n".as_ptr()));
    let comp_ref: *mut Option<unsafe fn(*const NumberFormatSpan, *const NumberFormatSpan) -> bool> = __comp;
    if __len > 1 {
        let top = *_IterOps__ClassicAlgPolicy::__iter_move_NumberFormatSpan_ptr_ref_0(__first);
        let mut hole = __floyd_sift_down_1faf(__first, comp_ref, __len);
        __last = __last.sub(1);
        if hole == __last {
            *hole = top;
        } else {
            *hole = *_IterOps__ClassicAlgPolicy::__iter_move_NumberFormatSpan_ptr_ref_0(__last);
            hole = hole.add(1);
            *__last = top;
            __sift_up_3cb4(__first, hole, comp_ref, rt::ptr_diff(hole, __first));
        }
    }
}

#[inline]
pub unsafe fn __pop_heap_246a(
    __first: *mut *mut MoveOperands,
    mut __last: *mut *mut MoveOperands,
    __comp: *mut Option<unsafe fn(*const MoveOperands, *const MoveOperands) -> bool>,
    __len: isize,
) {
    rt::check!(__len > 0, __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"pop_heap.h:40: libc++ Hardening assertion __len > 0 failed: The heap given to pop_heap must be non-empty\n".as_ptr()));
    let comp_ref: *mut Option<unsafe fn(*const MoveOperands, *const MoveOperands) -> bool> = __comp;
    if __len > 1 {
        let top = *_IterOps__ClassicAlgPolicy::__iter_move_MoveOperands_ptr_ptr_ref_0(__first);
        let mut hole = __floyd_sift_down_dc91(__first, comp_ref, __len);
        __last = __last.sub(1);
        if hole == __last {
            *hole = top;
        } else {
            *hole = *_IterOps__ClassicAlgPolicy::__iter_move_MoveOperands_ptr_ptr_ref_0(__last);
            hole = hole.add(1);
            *__last = top;
            __sift_up_b510(__first, hole, comp_ref, rt::ptr_diff(hole, __first));
        }
    }
}

#[inline]
pub unsafe fn __Cr___pop_heap__ClassicAlgPolicy_fn_f64_ptr_f64_ptr_f64_ptr_fn_ref_isize_35_27bad(
    __first: *mut f64,
    mut __last: *mut f64,
    __comp: *mut Option<unsafe fn(f64, f64) -> bool>,
    __len: isize,
) {
    rt::check!(__len > 0, __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"pop_heap.h:40: libc++ Hardening assertion __len > 0 failed: The heap given to pop_heap must be non-empty\n".as_ptr()));
    let comp_ref: *mut Option<unsafe fn(f64, f64) -> bool> = __comp;
    if __len > 1 {
        let top = *_IterOps__ClassicAlgPolicy::__iter_move_f64_ptr_ref_0(__first);
        let mut hole = __Cr___floyd_sift_down__ClassicAlgPolicy_fn_ref_f64_ptr_f64_ptr_fn_ref_isize_84_f8f77(
            __first, comp_ref, __len,
        );
        __last = __last.sub(1);
        if hole == __last {
            *hole = top;
        } else {
            *hole = *_IterOps__ClassicAlgPolicy::__iter_move_f64_ptr_ref_0(__last);
            hole = hole.add(1);
            *__last = top;
            __Cr___sift_up__ClassicAlgPolicy_fn_ref_f64_ptr_f64_ptr_f64_ptr_fn_ref_isize_32_d8af0(
                __first,
                hole,
                comp_ref,
                rt::ptr_diff(hole, __first),
            );
        }
    }
}

#[inline]
pub unsafe fn __pop_heap_deab(
    __first: UnalignedSlot_f64,
    mut __last: UnalignedSlot_f64,
    __comp: *mut Option<unsafe fn(f64, f64) -> bool>,
    __len: i32,
) {
    rt::check!(__len > 0, __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"pop_heap.h:40: libc++ Hardening assertion __len > 0 failed: The heap given to pop_heap must be non-empty\n".as_ptr()));
    let comp_ref: *mut Option<unsafe fn(f64, f64) -> bool> = __comp;
    if __len > 1 {
        let top: f64 = _IterOps__ClassicAlgPolicy::__iter_move_UnalignedSlot_f64_ref_0(__first).to_f64();
        let mut hole = __floyd_sift_down_00fe(__first, comp_ref, __len);
        SlotBase_UnalignedSlot_f64_f64_1::op_dec(&raw mut __last.base);
        if hole.base.op_eq(__last.base) {
            UnalignedSlot_f64_Reference::op_assign(&mut hole.op_deref(), top);
        } else {
            UnalignedSlot_f64_Reference::op_assign_Reference_ref(
                &mut hole.op_deref(),
                _IterOps__ClassicAlgPolicy::__iter_move_UnalignedSlot_f64_ref_0(__last),
            );
            SlotBase_UnalignedSlot_f64_f64_1::op_inc(&raw mut hole.base);
            UnalignedSlot_f64_Reference::op_assign(&mut __last.op_deref(), top);
            __sift_up_c754(__first, hole, comp_ref, op_sub_UnalignedSlot_f64(hole, __first));
        }
    }
}

#[inline]
pub unsafe fn __Cr___pop_heap__ClassicAlgPolicy_fn_f32_ptr_f32_ptr_f32_ptr_fn_ref_isize_35_c89fc(
    __first: *mut f32,
    mut __last: *mut f32,
    __comp: *mut Option<unsafe fn(f32, f32) -> bool>,
    __len: isize,
) {
    rt::check!(__len > 0, __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"pop_heap.h:40: libc++ Hardening assertion __len > 0 failed: The heap given to pop_heap must be non-empty\n".as_ptr()));
    let comp_ref: *mut Option<unsafe fn(f32, f32) -> bool> = __comp;
    if __len > 1 {
        let top = *_IterOps__ClassicAlgPolicy::__iter_move_f32_ptr_ref_0(__first);
        let mut hole = __Cr___floyd_sift_down__ClassicAlgPolicy_fn_ref_f32_ptr_f32_ptr_fn_ref_isize_84_3bf4e(
            __first, comp_ref, __len,
        );
        __last = __last.sub(1);
        if hole == __last {
            *hole = top;
        } else {
            *hole = *_IterOps__ClassicAlgPolicy::__iter_move_f32_ptr_ref_0(__last);
            hole = hole.add(1);
            *__last = top;
            __Cr___sift_up__ClassicAlgPolicy_fn_ref_f32_ptr_f32_ptr_f32_ptr_fn_ref_isize_32_cd8c8(
                __first,
                hole,
                comp_ref,
                rt::ptr_diff(hole, __first),
            );
        }
    }
}

#[inline]
pub unsafe fn __pop_heap_b3b8(
    __first: UnalignedSlot_f32,
    mut __last: UnalignedSlot_f32,
    __comp: *mut Option<unsafe fn(f32, f32) -> bool>,
    __len: i32,
) {
    rt::check!(__len > 0, __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"pop_heap.h:40: libc++ Hardening assertion __len > 0 failed: The heap given to pop_heap must be non-empty\n".as_ptr()));
    let comp_ref: *mut Option<unsafe fn(f32, f32) -> bool> = __comp;
    if __len > 1 {
        let top: f32 = _IterOps__ClassicAlgPolicy::__iter_move_UnalignedSlot_f32_ref_0(__first).to_f32();
        let mut hole = __floyd_sift_down_bd3a(__first, comp_ref, __len);
        SlotBase_UnalignedSlot_f32_f32_1::op_dec(&raw mut __last.base);
        if hole.base.op_eq(__last.base) {
            UnalignedSlot_f32_Reference::op_assign(&mut hole.op_deref(), top);
        } else {
            UnalignedSlot_f32_Reference::op_assign_Reference_ref(
                &mut hole.op_deref(),
                _IterOps__ClassicAlgPolicy::__iter_move_UnalignedSlot_f32_ref_0(__last),
            );
            SlotBase_UnalignedSlot_f32_f32_1::op_inc(&raw mut hole.base);
            UnalignedSlot_f32_Reference::op_assign(&mut __last.op_deref(), top);
            __sift_up_23b5(__first, hole, comp_ref, op_sub_UnalignedSlot_f32(hole, __first));
        }
    }
}

#[inline]
pub unsafe fn __Cr___pop_heap__ClassicAlgPolicy_fn_i32_ptr_i32_ptr_i32_ptr_fn_ref_isize_35_66680(
    __first: *mut i32,
    mut __last: *mut i32,
    __comp: *mut Option<unsafe fn(i32, i32) -> bool>,
    __len: isize,
) {
    rt::check!(__len > 0, __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"pop_heap.h:40: libc++ Hardening assertion __len > 0 failed: The heap given to pop_heap must be non-empty\n".as_ptr()));
    let comp_ref: *mut Option<unsafe fn(i32, i32) -> bool> = __comp;
    if __len > 1 {
        let top = *_IterOps__ClassicAlgPolicy::__iter_move_i32_ptr_ref_0(__first);
        let mut hole = __Cr___floyd_sift_down__ClassicAlgPolicy_fn_ref_i32_ptr_i32_ptr_fn_ref_isize_84_b5f3b(
            __first, comp_ref, __len,
        );
        __last = __last.sub(1);
        if hole == __last {
            *hole = top;
        } else {
            *hole = *_IterOps__ClassicAlgPolicy::__iter_move_i32_ptr_ref_0(__last);
            hole = hole.add(1);
            *__last = top;
            __Cr___sift_up__ClassicAlgPolicy_fn_ref_i32_ptr_i32_ptr_i32_ptr_fn_ref_isize_32_fe4f3(
                __first,
                hole,
                comp_ref,
                rt::ptr_diff(hole, __first),
            );
        }
    }
}

#[inline]
pub unsafe fn __pop_heap_534b(
    __first: UnalignedSlot_i32,
    mut __last: UnalignedSlot_i32,
    __comp: *mut Option<unsafe fn(i32, i32) -> bool>,
    __len: i32,
) {
    rt::check!(__len > 0, __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"pop_heap.h:40: libc++ Hardening assertion __len > 0 failed: The heap given to pop_heap must be non-empty\n".as_ptr()));
    let comp_ref: *mut Option<unsafe fn(i32, i32) -> bool> = __comp;
    if __len > 1 {
        let top: i32 = _IterOps__ClassicAlgPolicy::__iter_move_UnalignedSlot_i32_ref_0(__first).to_i32();
        let mut hole = __floyd_sift_down_cebb(__first, comp_ref, __len);
        SlotBase_UnalignedSlot_i32_i32_1::op_dec(&raw mut __last.base);
        if hole.base.op_eq(__last.base) {
            UnalignedSlot_i32_Reference::op_assign(&mut hole.op_deref(), top);
        } else {
            UnalignedSlot_i32_Reference::op_assign_Reference_ref(
                &mut hole.op_deref(),
                _IterOps__ClassicAlgPolicy::__iter_move_UnalignedSlot_i32_ref_0(__last),
            );
            SlotBase_UnalignedSlot_i32_i32_1::op_inc(&raw mut hole.base);
            UnalignedSlot_i32_Reference::op_assign(&mut __last.op_deref(), top);
            __sift_up_7e57(__first, hole, comp_ref, op_sub_UnalignedSlot_i32(hole, __first));
        }
    }
}

#[inline]
pub unsafe fn __Cr___pop_heap__ClassicAlgPolicy_fn_isize_ptr_isize_ptr_isize_ptr_fn_ref_isize_35_e9405(
    __first: *mut isize,
    mut __last: *mut isize,
    __comp: *mut Option<unsafe fn(isize, isize) -> bool>,
    __len: isize,
) {
    rt::check!(__len > 0, __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"pop_heap.h:40: libc++ Hardening assertion __len > 0 failed: The heap given to pop_heap must be non-empty\n".as_ptr()));
    let comp_ref: *mut Option<unsafe fn(isize, isize) -> bool> = __comp;
    if __len > 1 {
        let top = *_IterOps__ClassicAlgPolicy::__iter_move_isize_ptr_ref_0(__first);
        let mut hole = __floyd_sift_down_7f6f(__first, comp_ref, __len);
        __last = __last.sub(1);
        if hole == __last {
            *hole = top;
        } else {
            *hole = *_IterOps__ClassicAlgPolicy::__iter_move_isize_ptr_ref_0(__last);
            hole = hole.add(1);
            *__last = top;
            __sift_up_be31(__first, hole, comp_ref, rt::ptr_diff(hole, __first));
        }
    }
}

#[inline]
pub unsafe fn __pop_heap_697c(
    __first: UnalignedSlot_isize,
    mut __last: UnalignedSlot_isize,
    __comp: *mut Option<unsafe fn(isize, isize) -> bool>,
    __len: i32,
) {
    rt::check!(__len > 0, __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"pop_heap.h:40: libc++ Hardening assertion __len > 0 failed: The heap given to pop_heap must be non-empty\n".as_ptr()));
    let comp_ref: *mut Option<unsafe fn(isize, isize) -> bool> = __comp;
    if __len > 1 {
        let top: isize = _IterOps__ClassicAlgPolicy::__iter_move_UnalignedSlot_isize_ref_0(__first).to_isize();
        let mut hole = __floyd_sift_down_3599(__first, comp_ref, __len);
        SlotBase_UnalignedSlot_isize_isize_1::op_dec(&raw mut __last.base);
        if hole.base.op_eq(__last.base) {
            UnalignedSlot_isize_Reference::op_assign(&mut hole.op_deref(), top);
        } else {
            UnalignedSlot_isize_Reference::op_assign_Reference_ref(
                &mut hole.op_deref(),
                _IterOps__ClassicAlgPolicy::__iter_move_UnalignedSlot_isize_ref_0(__last),
            );
            SlotBase_UnalignedSlot_isize_isize_1::op_inc(&raw mut hole.base);
            UnalignedSlot_isize_Reference::op_assign(&mut __last.op_deref(), top);
            __sift_up_038f(__first, hole, comp_ref, op_sub_UnalignedSlot_isize(hole, __first));
        }
    }
}

#[inline]
pub unsafe fn __Cr___pop_heap__ClassicAlgPolicy_fn_i16_ptr_i16_ptr_i16_ptr_fn_ref_isize_35_c6daa(
    __first: *mut i16,
    mut __last: *mut i16,
    __comp: *mut Option<unsafe fn(i16, i16) -> bool>,
    __len: isize,
) {
    rt::check!(__len > 0, __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"pop_heap.h:40: libc++ Hardening assertion __len > 0 failed: The heap given to pop_heap must be non-empty\n".as_ptr()));
    let comp_ref: *mut Option<unsafe fn(i16, i16) -> bool> = __comp;
    if __len > 1 {
        let top = *_IterOps__ClassicAlgPolicy::__iter_move_i16_ptr_ref_0(__first);
        let mut hole = __Cr___floyd_sift_down__ClassicAlgPolicy_fn_ref_i16_ptr_i16_ptr_fn_ref_isize_84_0af1d(
            __first, comp_ref, __len,
        );
        __last = __last.sub(1);
        if hole == __last {
            *hole = top;
        } else {
            *hole = *_IterOps__ClassicAlgPolicy::__iter_move_i16_ptr_ref_0(__last);
            hole = hole.add(1);
            *__last = top;
            __Cr___sift_up__ClassicAlgPolicy_fn_ref_i16_ptr_i16_ptr_i16_ptr_fn_ref_isize_32_4098c(
                __first,
                hole,
                comp_ref,
                rt::ptr_diff(hole, __first),
            );
        }
    }
}

#[inline]
pub unsafe fn __pop_heap_1e86(
    __first: UnalignedSlot_i16,
    mut __last: UnalignedSlot_i16,
    __comp: *mut Option<unsafe fn(i16, i16) -> bool>,
    __len: i32,
) {
    rt::check!(__len > 0, __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"pop_heap.h:40: libc++ Hardening assertion __len > 0 failed: The heap given to pop_heap must be non-empty\n".as_ptr()));
    let comp_ref: *mut Option<unsafe fn(i16, i16) -> bool> = __comp;
    if __len > 1 {
        let top: i16 = _IterOps__ClassicAlgPolicy::__iter_move_UnalignedSlot_i16_ref_0(__first).to_i16();
        let mut hole = __floyd_sift_down_d87a(__first, comp_ref, __len);
        SlotBase_UnalignedSlot_i16_i16_1::op_dec(&raw mut __last.base);
        if hole.base.op_eq(__last.base) {
            UnalignedSlot_i16_Reference::op_assign(&mut hole.op_deref(), top);
        } else {
            UnalignedSlot_i16_Reference::op_assign_Reference_ref(
                &mut hole.op_deref(),
                _IterOps__ClassicAlgPolicy::__iter_move_UnalignedSlot_i16_ref_0(__last),
            );
            SlotBase_UnalignedSlot_i16_i16_1::op_inc(&raw mut hole.base);
            UnalignedSlot_i16_Reference::op_assign(&mut __last.op_deref(), top);
            __sift_up_3c43(__first, hole, comp_ref, op_sub_UnalignedSlot_i16(hole, __first));
        }
    }
}

#[inline]
pub unsafe fn __Cr___pop_heap__ClassicAlgPolicy_fn_i8_ptr_i8_ptr_i8_ptr_fn_ref_isize_35_4a832(
    __first: *mut i8,
    mut __last: *mut i8,
    __comp: *mut Option<unsafe fn(i8, i8) -> bool>,
    __len: isize,
) {
    rt::check!(__len > 0, __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"pop_heap.h:40: libc++ Hardening assertion __len > 0 failed: The heap given to pop_heap must be non-empty\n".as_ptr()));
    let comp_ref: *mut Option<unsafe fn(i8, i8) -> bool> = __comp;
    if __len > 1 {
        let top = *_IterOps__ClassicAlgPolicy::__Cr___iter_move_i8_ptr_ref_0_i8_ptr_ref_117_f0017(__first);
        let mut hole = __Cr___floyd_sift_down__ClassicAlgPolicy_fn_ref_i8_ptr_i8_ptr_fn_ref_isize_84_29937(
            __first, comp_ref, __len,
        );
        __last = __last.sub(1);
        if hole == __last {
            *hole = top;
        } else {
            *hole = *_IterOps__ClassicAlgPolicy::__Cr___iter_move_i8_ptr_ref_0_i8_ptr_ref_117_f0017(__last);
            hole = hole.add(1);
            *__last = top;
            __Cr___sift_up__ClassicAlgPolicy_fn_ref_i8_ptr_i8_ptr_i8_ptr_fn_ref_isize_32_f7040(
                __first,
                hole,
                comp_ref,
                rt::ptr_diff(hole, __first),
            );
        }
    }
}

#[inline]
pub unsafe fn __pop_heap_a794(
    __first: UnalignedSlot_i8,
    mut __last: UnalignedSlot_i8,
    __comp: *mut Option<unsafe fn(i8, i8) -> bool>,
    __len: i32,
) {
    rt::check!(__len > 0, __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"pop_heap.h:40: libc++ Hardening assertion __len > 0 failed: The heap given to pop_heap must be non-empty\n".as_ptr()));
    let comp_ref: *mut Option<unsafe fn(i8, i8) -> bool> = __comp;
    if __len > 1 {
        let top: i8 = _IterOps__ClassicAlgPolicy::__iter_move_UnalignedSlot_i8_ref_0(__first).to_i8();
        let mut hole = __floyd_sift_down_8bfa(__first, comp_ref, __len);
        SlotBase_UnalignedSlot_i8_i8_1::op_dec(&raw mut __last.base);
        if hole.base.op_eq(__last.base) {
            UnalignedSlot_i8_Reference::op_assign(&mut hole.op_deref(), top);
        } else {
            UnalignedSlot_i8_Reference::op_assign_Reference_ref(
                &mut hole.op_deref(),
                _IterOps__ClassicAlgPolicy::__iter_move_UnalignedSlot_i8_ref_0(__last),
            );
            SlotBase_UnalignedSlot_i8_i8_1::op_inc(&raw mut hole.base);
            UnalignedSlot_i8_Reference::op_assign(&mut __last.op_deref(), top);
            __sift_up_3145(__first, hole, comp_ref, crate::src::objects::slots::op_sub(hole, __first));
        }
    }
}

#[inline]
pub unsafe fn __Cr___pop_heap__ClassicAlgPolicy_fn_u8_ptr_u8_ptr_u8_ptr_fn_ref_isize_35_88d57(
    __first: *mut u8,
    mut __last: *mut u8,
    __comp: *mut Option<unsafe fn(u8, u8) -> bool>,
    __len: isize,
) {
    rt::check!(__len > 0, __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"pop_heap.h:40: libc++ Hardening assertion __len > 0 failed: The heap given to pop_heap must be non-empty\n".as_ptr()));
    let comp_ref: *mut Option<unsafe fn(u8, u8) -> bool> = __comp;
    if __len > 1 {
        let top = *_IterOps__ClassicAlgPolicy::__iter_move_u8_ptr_ref_0(__first);
        let mut hole = __Cr___floyd_sift_down__ClassicAlgPolicy_fn_ref_u8_ptr_u8_ptr_fn_ref_isize_84_5b97a(
            __first, comp_ref, __len,
        );
        __last = __last.sub(1);
        if hole == __last {
            *hole = top;
        } else {
            *hole = *_IterOps__ClassicAlgPolicy::__iter_move_u8_ptr_ref_0(__last);
            hole = hole.add(1);
            *__last = top;
            __Cr___sift_up__ClassicAlgPolicy_fn_ref_u8_ptr_u8_ptr_u8_ptr_fn_ref_isize_32_6d346(
                __first,
                hole,
                comp_ref,
                rt::ptr_diff(hole, __first),
            );
        }
    }
}

#[inline]
pub unsafe fn __pop_heap_8444(
    __first: UnalignedSlot_u8,
    mut __last: UnalignedSlot_u8,
    __comp: *mut Option<unsafe fn(u8, u8) -> bool>,
    __len: i32,
) {
    rt::check!(__len > 0, __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"pop_heap.h:40: libc++ Hardening assertion __len > 0 failed: The heap given to pop_heap must be non-empty\n".as_ptr()));
    let comp_ref: *mut Option<unsafe fn(u8, u8) -> bool> = __comp;
    if __len > 1 {
        let top: u8 = _IterOps__ClassicAlgPolicy::__iter_move_UnalignedSlot_u8_ref_0(__first).to_u8();
        let mut hole = __floyd_sift_down_ce3f(__first, comp_ref, __len);
        SlotBase_UnalignedSlot_u8_u8_1::op_dec(&raw mut __last.base);
        if hole.base.op_eq(__last.base) {
            UnalignedSlot_u8_Reference::op_assign(&mut hole.op_deref(), top);
        } else {
            UnalignedSlot_u8_Reference::op_assign_Reference_ref(
                &mut hole.op_deref(),
                _IterOps__ClassicAlgPolicy::__iter_move_UnalignedSlot_u8_ref_0(__last),
            );
            SlotBase_UnalignedSlot_u8_u8_1::op_inc(&raw mut hole.base);
            UnalignedSlot_u8_Reference::op_assign(&mut __last.op_deref(), top);
            __sift_up_18b6(__first, hole, comp_ref, op_sub_UnalignedSlot_u8(hole, __first));
        }
    }
}

#[inline]
pub unsafe fn __Cr___pop_heap__ClassicAlgPolicy_fn_u32_ptr_u32_ptr_u32_ptr_fn_ref_isize_35_ba0cd(
    __first: *mut u32,
    mut __last: *mut u32,
    __comp: *mut Option<unsafe fn(u32, u32) -> bool>,
    __len: isize,
) {
    rt::check!(__len > 0, __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"pop_heap.h:40: libc++ Hardening assertion __len > 0 failed: The heap given to pop_heap must be non-empty\n".as_ptr()));
    let comp_ref: *mut Option<unsafe fn(u32, u32) -> bool> = __comp;
    if __len > 1 {
        let top = *_IterOps__ClassicAlgPolicy::__iter_move_u32_ptr_ref_0(__first);
        let mut hole = __Cr___floyd_sift_down__ClassicAlgPolicy_fn_ref_u32_ptr_u32_ptr_fn_ref_isize_84_7284a(
            __first, comp_ref, __len,
        );
        __last = __last.sub(1);
        if hole == __last {
            *hole = top;
        } else {
            *hole = *_IterOps__ClassicAlgPolicy::__iter_move_u32_ptr_ref_0(__last);
            hole = hole.add(1);
            *__last = top;
            __Cr___sift_up__ClassicAlgPolicy_fn_ref_u32_ptr_u32_ptr_u32_ptr_fn_ref_isize_32_d2e97(
                __first,
                hole,
                comp_ref,
                rt::ptr_diff(hole, __first),
            );
        }
    }
}

#[inline]
pub unsafe fn __pop_heap_a158(
    __first: UnalignedSlot_u32,
    mut __last: UnalignedSlot_u32,
    __comp: *mut Option<unsafe fn(u32, u32) -> bool>,
    __len: i32,
) {
    rt::check!(__len > 0, __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"pop_heap.h:40: libc++ Hardening assertion __len > 0 failed: The heap given to pop_heap must be non-empty\n".as_ptr()));
    let comp_ref: *mut Option<unsafe fn(u32, u32) -> bool> = __comp;
    if __len > 1 {
        let top: u32 = _IterOps__ClassicAlgPolicy::__iter_move_UnalignedSlot_u32_ref_0(__first).to_u32();
        let mut hole = __floyd_sift_down_04dd(__first, comp_ref, __len);
        SlotBase_UnalignedSlot_u32_u32_1::op_dec(&raw mut __last.base);
        if hole.base.op_eq(__last.base) {
            UnalignedSlot_u32_Reference::op_assign(&mut hole.op_deref(), top);
        } else {
            UnalignedSlot_u32_Reference::op_assign_Reference_ref(
                &mut hole.op_deref(),
                _IterOps__ClassicAlgPolicy::__iter_move_UnalignedSlot_u32_ref_0(__last),
            );
            SlotBase_UnalignedSlot_u32_u32_1::op_inc(&raw mut hole.base);
            UnalignedSlot_u32_Reference::op_assign(&mut __last.op_deref(), top);
            __sift_up_744d(__first, hole, comp_ref, op_sub_UnalignedSlot_u32(hole, __first));
        }
    }
}

#[inline]
pub unsafe fn __Cr___pop_heap__ClassicAlgPolicy_fn_usize_ptr_usize_ptr_usize_ptr_fn_ref_isize_35_7b3c7(
    __first: *mut usize,
    mut __last: *mut usize,
    __comp: *mut Option<unsafe fn(usize, usize) -> bool>,
    __len: isize,
) {
    rt::check!(__len > 0, __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"pop_heap.h:40: libc++ Hardening assertion __len > 0 failed: The heap given to pop_heap must be non-empty\n".as_ptr()));
    let comp_ref: *mut Option<unsafe fn(usize, usize) -> bool> = __comp;
    if __len > 1 {
        let top = *_IterOps__ClassicAlgPolicy::__iter_move_usize_ptr_ref_0(__first);
        let mut hole = __floyd_sift_down_efea(__first, comp_ref, __len);
        __last = __last.sub(1);
        if hole == __last {
            *hole = top;
        } else {
            *hole = *_IterOps__ClassicAlgPolicy::__iter_move_usize_ptr_ref_0(__last);
            hole = hole.add(1);
            *__last = top;
            __sift_up_509c(__first, hole, comp_ref, rt::ptr_diff(hole, __first));
        }
    }
}

#[inline]
pub unsafe fn __pop_heap_e953(
    __first: UnalignedSlot_usize,
    mut __last: UnalignedSlot_usize,
    __comp: *mut Option<unsafe fn(usize, usize) -> bool>,
    __len: i32,
) {
    rt::check!(__len > 0, __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"pop_heap.h:40: libc++ Hardening assertion __len > 0 failed: The heap given to pop_heap must be non-empty\n".as_ptr()));
    let comp_ref: *mut Option<unsafe fn(usize, usize) -> bool> = __comp;
    if __len > 1 {
        let top: usize = _IterOps__ClassicAlgPolicy::__iter_move_UnalignedSlot_usize_ref_0(__first).to_usize();
        let mut hole = __floyd_sift_down_f222(__first, comp_ref, __len);
        SlotBase_UnalignedSlot_usize_usize_1::op_dec(&raw mut __last.base);
        if hole.base.op_eq(__last.base) {
            UnalignedSlot_usize_Reference::op_assign(&mut hole.op_deref(), top);
        } else {
            UnalignedSlot_usize_Reference::op_assign_Reference_ref(
                &mut hole.op_deref(),
                _IterOps__ClassicAlgPolicy::__iter_move_UnalignedSlot_usize_ref_0(__last),
            );
            SlotBase_UnalignedSlot_usize_usize_1::op_inc(&raw mut hole.base);
            UnalignedSlot_usize_Reference::op_assign(&mut __last.op_deref(), top);
            __sift_up_06a9(__first, hole, comp_ref, op_sub_UnalignedSlot_usize(hole, __first));
        }
    }
}

#[inline]
pub unsafe fn __Cr___pop_heap__ClassicAlgPolicy_fn_f64_ptr_f64_ptr_f64_ptr_fn_ref_isize_35_29954(
    __first: *mut f64,
    mut __last: *mut f64,
    __comp: *mut Option<unsafe fn(u16, u16) -> bool>,
    __len: isize,
) {
    rt::check!(__len > 0, __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"pop_heap.h:40: libc++ Hardening assertion __len > 0 failed: The heap given to pop_heap must be non-empty\n".as_ptr()));
    let comp_ref: *mut Option<unsafe fn(u16, u16) -> bool> = __comp;
    if __len > 1 {
        let top = *_IterOps__ClassicAlgPolicy::__iter_move_f64_ptr_ref_0(__first);
        let mut hole = __Cr___floyd_sift_down__ClassicAlgPolicy_fn_ref_f64_ptr_f64_ptr_fn_ref_isize_84_13cd0(
            __first, comp_ref, __len,
        );
        __last = __last.sub(1);
        if hole == __last {
            *hole = top;
        } else {
            *hole = *_IterOps__ClassicAlgPolicy::__iter_move_f64_ptr_ref_0(__last);
            hole = hole.add(1);
            *__last = top;
            __Cr___sift_up__ClassicAlgPolicy_fn_ref_f64_ptr_f64_ptr_f64_ptr_fn_ref_isize_32_44a9f(
                __first,
                hole,
                comp_ref,
                rt::ptr_diff(hole, __first),
            );
        }
    }
}

#[inline]
pub unsafe fn __Cr___pop_heap__ClassicAlgPolicy_fn_f32_ptr_f32_ptr_f32_ptr_fn_ref_isize_35_4c582(
    __first: *mut f32,
    mut __last: *mut f32,
    __comp: *mut Option<unsafe fn(u16, u16) -> bool>,
    __len: isize,
) {
    rt::check!(__len > 0, __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"pop_heap.h:40: libc++ Hardening assertion __len > 0 failed: The heap given to pop_heap must be non-empty\n".as_ptr()));
    let comp_ref: *mut Option<unsafe fn(u16, u16) -> bool> = __comp;
    if __len > 1 {
        let top = *_IterOps__ClassicAlgPolicy::__iter_move_f32_ptr_ref_0(__first);
        let mut hole = __Cr___floyd_sift_down__ClassicAlgPolicy_fn_ref_f32_ptr_f32_ptr_fn_ref_isize_84_29480(
            __first, comp_ref, __len,
        );
        __last = __last.sub(1);
        if hole == __last {
            *hole = top;
        } else {
            *hole = *_IterOps__ClassicAlgPolicy::__iter_move_f32_ptr_ref_0(__last);
            hole = hole.add(1);
            *__last = top;
            __Cr___sift_up__ClassicAlgPolicy_fn_ref_f32_ptr_f32_ptr_f32_ptr_fn_ref_isize_32_8dfd8(
                __first,
                hole,
                comp_ref,
                rt::ptr_diff(hole, __first),
            );
        }
    }
}

#[inline]
pub unsafe fn __Cr___pop_heap__ClassicAlgPolicy_fn_i32_ptr_i32_ptr_i32_ptr_fn_ref_isize_35_21b72(
    __first: *mut i32,
    mut __last: *mut i32,
    __comp: *mut Option<unsafe fn(u16, u16) -> bool>,
    __len: isize,
) {
    rt::check!(__len > 0, __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"pop_heap.h:40: libc++ Hardening assertion __len > 0 failed: The heap given to pop_heap must be non-empty\n".as_ptr()));
    let comp_ref: *mut Option<unsafe fn(u16, u16) -> bool> = __comp;
    if __len > 1 {
        let top = *_IterOps__ClassicAlgPolicy::__iter_move_i32_ptr_ref_0(__first);
        let mut hole = __Cr___floyd_sift_down__ClassicAlgPolicy_fn_ref_i32_ptr_i32_ptr_fn_ref_isize_84_e2339(
            __first, comp_ref, __len,
        );
        __last = __last.sub(1);
        if hole == __last {
            *hole = top;
        } else {
            *hole = *_IterOps__ClassicAlgPolicy::__iter_move_i32_ptr_ref_0(__last);
            hole = hole.add(1);
            *__last = top;
            __Cr___sift_up__ClassicAlgPolicy_fn_ref_i32_ptr_i32_ptr_i32_ptr_fn_ref_isize_32_c89aa(
                __first,
                hole,
                comp_ref,
                rt::ptr_diff(hole, __first),
            );
        }
    }
}

#[inline]
pub unsafe fn __Cr___pop_heap__ClassicAlgPolicy_fn_isize_ptr_isize_ptr_isize_ptr_fn_ref_isize_35_506e9(
    __first: *mut isize,
    mut __last: *mut isize,
    __comp: *mut Option<unsafe fn(u16, u16) -> bool>,
    __len: isize,
) {
    rt::check!(__len > 0, __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"pop_heap.h:40: libc++ Hardening assertion __len > 0 failed: The heap given to pop_heap must be non-empty\n".as_ptr()));
    let comp_ref: *mut Option<unsafe fn(u16, u16) -> bool> = __comp;
    if __len > 1 {
        let top = *_IterOps__ClassicAlgPolicy::__iter_move_isize_ptr_ref_0(__first);
        let mut hole = __floyd_sift_down_822f(__first, comp_ref, __len);
        __last = __last.sub(1);
        if hole == __last {
            *hole = top;
        } else {
            *hole = *_IterOps__ClassicAlgPolicy::__iter_move_isize_ptr_ref_0(__last);
            hole = hole.add(1);
            *__last = top;
            __sift_up_49c0(__first, hole, comp_ref, rt::ptr_diff(hole, __first));
        }
    }
}

#[inline]
pub unsafe fn __Cr___pop_heap__ClassicAlgPolicy_fn_i16_ptr_i16_ptr_i16_ptr_fn_ref_isize_35_bc9ae(
    __first: *mut i16,
    mut __last: *mut i16,
    __comp: *mut Option<unsafe fn(u16, u16) -> bool>,
    __len: isize,
) {
    rt::check!(__len > 0, __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"pop_heap.h:40: libc++ Hardening assertion __len > 0 failed: The heap given to pop_heap must be non-empty\n".as_ptr()));
    let comp_ref: *mut Option<unsafe fn(u16, u16) -> bool> = __comp;
    if __len > 1 {
        let top = *_IterOps__ClassicAlgPolicy::__iter_move_i16_ptr_ref_0(__first);
        let mut hole = __Cr___floyd_sift_down__ClassicAlgPolicy_fn_ref_i16_ptr_i16_ptr_fn_ref_isize_84_8ba41(
            __first, comp_ref, __len,
        );
        __last = __last.sub(1);
        if hole == __last {
            *hole = top;
        } else {
            *hole = *_IterOps__ClassicAlgPolicy::__iter_move_i16_ptr_ref_0(__last);
            hole = hole.add(1);
            *__last = top;
            __Cr___sift_up__ClassicAlgPolicy_fn_ref_i16_ptr_i16_ptr_i16_ptr_fn_ref_isize_32_cfa7b(
                __first,
                hole,
                comp_ref,
                rt::ptr_diff(hole, __first),
            );
        }
    }
}

#[inline]
pub unsafe fn __Cr___pop_heap__ClassicAlgPolicy_fn_i8_ptr_i8_ptr_i8_ptr_fn_ref_isize_35_12337(
    __first: *mut i8,
    mut __last: *mut i8,
    __comp: *mut Option<unsafe fn(u16, u16) -> bool>,
    __len: isize,
) {
    rt::check!(__len > 0, __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"pop_heap.h:40: libc++ Hardening assertion __len > 0 failed: The heap given to pop_heap must be non-empty\n".as_ptr()));
    let comp_ref: *mut Option<unsafe fn(u16, u16) -> bool> = __comp;
    if __len > 1 {
        let top = *_IterOps__ClassicAlgPolicy::__Cr___iter_move_i8_ptr_ref_0_i8_ptr_ref_117_f0017(__first);
        let mut hole = __Cr___floyd_sift_down__ClassicAlgPolicy_fn_ref_i8_ptr_i8_ptr_fn_ref_isize_84_a3fcb(
            __first, comp_ref, __len,
        );
        __last = __last.sub(1);
        if hole == __last {
            *hole = top;
        } else {
            *hole = *_IterOps__ClassicAlgPolicy::__Cr___iter_move_i8_ptr_ref_0_i8_ptr_ref_117_f0017(__last);
            hole = hole.add(1);
            *__last = top;
            __Cr___sift_up__ClassicAlgPolicy_fn_ref_i8_ptr_i8_ptr_i8_ptr_fn_ref_isize_32_4062b(
                __first,
                hole,
                comp_ref,
                rt::ptr_diff(hole, __first),
            );
        }
    }
}

#[inline]
pub unsafe fn __Cr___pop_heap__ClassicAlgPolicy_fn_u8_ptr_u8_ptr_u8_ptr_fn_ref_isize_35_7e7ce(
    __first: *mut u8,
    mut __last: *mut u8,
    __comp: *mut Option<unsafe fn(u16, u16) -> bool>,
    __len: isize,
) {
    rt::check!(__len > 0, __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"pop_heap.h:40: libc++ Hardening assertion __len > 0 failed: The heap given to pop_heap must be non-empty\n".as_ptr()));
    let comp_ref: *mut Option<unsafe fn(u16, u16) -> bool> = __comp;
    if __len > 1 {
        let top = *_IterOps__ClassicAlgPolicy::__iter_move_u8_ptr_ref_0(__first);
        let mut hole = __Cr___floyd_sift_down__ClassicAlgPolicy_fn_ref_u8_ptr_u8_ptr_fn_ref_isize_84_4ef38(
            __first, comp_ref, __len,
        );
        __last = __last.sub(1);
        if hole == __last {
            *hole = top;
        } else {
            *hole = *_IterOps__ClassicAlgPolicy::__iter_move_u8_ptr_ref_0(__last);
            hole = hole.add(1);
            *__last = top;
            __Cr___sift_up__ClassicAlgPolicy_fn_ref_u8_ptr_u8_ptr_u8_ptr_fn_ref_isize_32_d49b8(
                __first,
                hole,
                comp_ref,
                rt::ptr_diff(hole, __first),
            );
        }
    }
}

#[inline]
pub unsafe fn __Cr___pop_heap__ClassicAlgPolicy_fn_u32_ptr_u32_ptr_u32_ptr_fn_ref_isize_35_45882(
    __first: *mut u32,
    mut __last: *mut u32,
    __comp: *mut Option<unsafe fn(u16, u16) -> bool>,
    __len: isize,
) {
    rt::check!(__len > 0, __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"pop_heap.h:40: libc++ Hardening assertion __len > 0 failed: The heap given to pop_heap must be non-empty\n".as_ptr()));
    let comp_ref: *mut Option<unsafe fn(u16, u16) -> bool> = __comp;
    if __len > 1 {
        let top = *_IterOps__ClassicAlgPolicy::__iter_move_u32_ptr_ref_0(__first);
        let mut hole = __Cr___floyd_sift_down__ClassicAlgPolicy_fn_ref_u32_ptr_u32_ptr_fn_ref_isize_84_49351(
            __first, comp_ref, __len,
        );
        __last = __last.sub(1);
        if hole == __last {
            *hole = top;
        } else {
            *hole = *_IterOps__ClassicAlgPolicy::__iter_move_u32_ptr_ref_0(__last);
            hole = hole.add(1);
            *__last = top;
            __Cr___sift_up__ClassicAlgPolicy_fn_ref_u32_ptr_u32_ptr_u32_ptr_fn_ref_isize_32_4f6e8(
                __first,
                hole,
                comp_ref,
                rt::ptr_diff(hole, __first),
            );
        }
    }
}

#[inline]
pub unsafe fn __Cr___pop_heap__ClassicAlgPolicy_fn_usize_ptr_usize_ptr_usize_ptr_fn_ref_isize_35_9acc1(
    __first: *mut usize,
    mut __last: *mut usize,
    __comp: *mut Option<unsafe fn(u16, u16) -> bool>,
    __len: isize,
) {
    rt::check!(__len > 0, __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"pop_heap.h:40: libc++ Hardening assertion __len > 0 failed: The heap given to pop_heap must be non-empty\n".as_ptr()));
    let comp_ref: *mut Option<unsafe fn(u16, u16) -> bool> = __comp;
    if __len > 1 {
        let top = *_IterOps__ClassicAlgPolicy::__iter_move_usize_ptr_ref_0(__first);
        let mut hole = __floyd_sift_down_d046(__first, comp_ref, __len);
        __last = __last.sub(1);
        if hole == __last {
            *hole = top;
        } else {
            *hole = *_IterOps__ClassicAlgPolicy::__iter_move_usize_ptr_ref_0(__last);
            hole = hole.add(1);
            *__last = top;
            __sift_up_90b1(__first, hole, comp_ref, rt::ptr_diff(hole, __first));
        }
    }
}

#[inline]
pub unsafe fn __pop_heap__ClassicAlgPolicy_fn_u16_ptr(
    __first: *mut u16,
    mut __last: *mut u16,
    __comp: *mut Option<unsafe fn(u16, u16) -> bool>,
    __len: isize,
) {
    rt::check!(__len > 0, __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"pop_heap.h:40: libc++ Hardening assertion __len > 0 failed: The heap given to pop_heap must be non-empty\n".as_ptr()));
    let comp_ref: *mut Option<unsafe fn(u16, u16) -> bool> = __comp;
    if __len > 1 {
        let top = *_IterOps__ClassicAlgPolicy::__iter_move_u16_ptr_ref_0(__first);
        let mut hole = __floyd_sift_down__ClassicAlgPolicy_fn_ref_u16_ptr(__first, comp_ref, __len);
        __last = __last.sub(1);
        if hole == __last {
            *hole = top;
        } else {
            *hole = *_IterOps__ClassicAlgPolicy::__iter_move_u16_ptr_ref_0(__last);
            hole = hole.add(1);
            *__last = top;
            __sift_up__ClassicAlgPolicy_fn_ref_u16_ptr(__first, hole, comp_ref, rt::ptr_diff(hole, __first));
        }
    }
}

#[inline]
pub unsafe fn __pop_heap_6386(
    __first: UnalignedSlot_u16,
    mut __last: UnalignedSlot_u16,
    __comp: *mut Option<unsafe fn(u16, u16) -> bool>,
    __len: i32,
) {
    rt::check!(__len > 0, __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"pop_heap.h:40: libc++ Hardening assertion __len > 0 failed: The heap given to pop_heap must be non-empty\n".as_ptr()));
    let comp_ref: *mut Option<unsafe fn(u16, u16) -> bool> = __comp;
    if __len > 1 {
        let top: u16 = _IterOps__ClassicAlgPolicy::__iter_move_UnalignedSlot_u16_ref_0(__first).to_u16();
        let mut hole = __floyd_sift_down_9934(__first, comp_ref, __len);
        SlotBase_UnalignedSlot_u16_u16_1::op_dec(&raw mut __last.base);
        if hole.base.op_eq(__last.base) {
            UnalignedSlot_u16_Reference::op_assign(&mut hole.op_deref(), top);
        } else {
            UnalignedSlot_u16_Reference::op_assign_Reference_ref(
                &mut hole.op_deref(),
                _IterOps__ClassicAlgPolicy::__iter_move_UnalignedSlot_u16_ref_0(__last),
            );
            SlotBase_UnalignedSlot_u16_u16_1::op_inc(&raw mut hole.base);
            UnalignedSlot_u16_Reference::op_assign(&mut __last.op_deref(), top);
            __sift_up_0580(__first, hole, comp_ref, op_sub_UnalignedSlot_u16(hole, __first));
        }
    }
}

#[inline]
pub unsafe fn __pop_heap_3099(
    __first: *mut *const CompilationDependency,
    mut __last: *mut *const CompilationDependency,
    __comp: *mut __less,
    __len: isize,
) {
    rt::check!(__len > 0, __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"pop_heap.h:40: libc++ Hardening assertion __len > 0 failed: The heap given to pop_heap must be non-empty\n".as_ptr()));
    let comp_ref: *mut __less = __comp;
    if __len > 1 {
        let top = *_IterOps__ClassicAlgPolicy::__iter_move_de32(__first);
        let mut hole = __floyd_sift_down_975e(__first, comp_ref, __len);
        __last = __last.sub(1);
        if hole == __last {
            *hole = top;
        } else {
            *hole = *_IterOps__ClassicAlgPolicy::__iter_move_de32(__last);
            hole = hole.add(1);
            *__last = top;
            __sift_up_2d17(__first, hole, comp_ref, rt::ptr_diff(hole, __first));
        }
    }
}

#[inline]
pub unsafe fn __pop_heap_fcc5(
    __first: *mut pair_usize_usize,
    mut __last: *mut pair_usize_usize,
    __comp: *mut __less,
    __len: isize,
) {
    rt::check!(__len > 0, __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"pop_heap.h:40: libc++ Hardening assertion __len > 0 failed: The heap given to pop_heap must be non-empty\n".as_ptr()));
    let comp_ref: *mut __less = __comp;
    if __len > 1 {
        let mut top = *_IterOps__ClassicAlgPolicy::__iter_move_pair_usize_usize_ptr_ref_0(__first);
        let mut hole = __floyd_sift_down_14b3(__first, comp_ref, __len);
        __last = __last.sub(1);
        if hole == __last {
            pair_usize_usize::op_assign(hole, &raw mut top);
        } else {
            pair_usize_usize::op_assign(
                hole,
                _IterOps__ClassicAlgPolicy::__iter_move_pair_usize_usize_ptr_ref_0(__last),
            );
            hole = hole.add(1);
            pair_usize_usize::op_assign(__last, &raw mut top);
            __sift_up_25ca(__first, hole, comp_ref, rt::ptr_diff(hole, __first));
        }
    }
}

#[inline]
pub unsafe fn __pop_heap_4fbb(__first: *mut string, mut __last: *mut string, __comp: *mut __less, __len: isize) {
    rt::check!(__len > 0, __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"pop_heap.h:40: libc++ Hardening assertion __len > 0 failed: The heap given to pop_heap must be non-empty\n".as_ptr()));
    let comp_ref: *mut __less = __comp;
    if __len > 1 {
        let mut top = rt::room!(string);
        string::__Cr_ctor_string_ref_c350e(
            &raw mut top,
            _IterOps__ClassicAlgPolicy::__Cr___iter_move_string_ptr_ref_0_string_ptr_ref_117_57e0b(__first),
        );
        let ___top = rt::guard(&raw mut top);
        let mut hole = __floyd_sift_down_f0c5(__first, comp_ref, __len);
        __last = __last.sub(1);
        if hole == __last {
            string::__Cr_op_assign_string_ref_7549b(hole, &raw mut top);
        } else {
            string::__Cr_op_assign_string_ref_7549b(
                hole,
                _IterOps__ClassicAlgPolicy::__Cr___iter_move_string_ptr_ref_0_string_ptr_ref_117_57e0b(__last),
            );
            hole = hole.add(1);
            string::__Cr_op_assign_string_ref_7549b(__last, &raw mut top);
            __sift_up_12f4(__first, hole, comp_ref, rt::ptr_diff(hole, __first));
        }
    }
}

#[inline]
pub unsafe fn __pop_heap_1aca(
    __first: *mut SharedFunctionInfoAndCount,
    mut __last: *mut SharedFunctionInfoAndCount,
    __comp: *mut __less,
    __len: isize,
) {
    rt::check!(__len > 0, __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"pop_heap.h:40: libc++ Hardening assertion __len > 0 failed: The heap given to pop_heap must be non-empty\n".as_ptr()));
    let comp_ref: *mut __less = __comp;
    if __len > 1 {
        let mut top = *_IterOps__ClassicAlgPolicy::__iter_move_a8c5(__first);
        let mut hole = __floyd_sift_down_e4da(__first, comp_ref, __len);
        __last = __last.sub(1);
        if hole == __last {
            SharedFunctionInfoAndCount::op_assign(hole, &raw mut top);
        } else {
            SharedFunctionInfoAndCount::op_assign(hole, _IterOps__ClassicAlgPolicy::__iter_move_a8c5(__last));
            hole = hole.add(1);
            SharedFunctionInfoAndCount::op_assign(__last, &raw mut top);
            __sift_up_667a(__first, hole, comp_ref, rt::ptr_diff(hole, __first));
        }
    }
}

#[inline]
pub unsafe fn __pop_heap_e155(
    __first: UnalignedSlot_f64,
    mut __last: UnalignedSlot_f64,
    __comp: *mut __less,
    __len: i32,
) {
    rt::check!(__len > 0, __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"pop_heap.h:40: libc++ Hardening assertion __len > 0 failed: The heap given to pop_heap must be non-empty\n".as_ptr()));
    let comp_ref: *mut __less = __comp;
    if __len > 1 {
        let top: f64 = _IterOps__ClassicAlgPolicy::__iter_move_UnalignedSlot_f64_ref_0(__first).to_f64();
        let mut hole = __floyd_sift_down_a108(__first, comp_ref, __len);
        SlotBase_UnalignedSlot_f64_f64_1::op_dec(&raw mut __last.base);
        if hole.base.op_eq(__last.base) {
            UnalignedSlot_f64_Reference::op_assign(&mut hole.op_deref(), top);
        } else {
            UnalignedSlot_f64_Reference::op_assign_Reference_ref(
                &mut hole.op_deref(),
                _IterOps__ClassicAlgPolicy::__iter_move_UnalignedSlot_f64_ref_0(__last),
            );
            SlotBase_UnalignedSlot_f64_f64_1::op_inc(&raw mut hole.base);
            UnalignedSlot_f64_Reference::op_assign(&mut __last.op_deref(), top);
            __sift_up_5e17(__first, hole, comp_ref, op_sub_UnalignedSlot_f64(hole, __first));
        }
    }
}

#[inline]
pub unsafe fn __pop_heap_32d4(
    __first: UnalignedSlot_f32,
    mut __last: UnalignedSlot_f32,
    __comp: *mut __less,
    __len: i32,
) {
    rt::check!(__len > 0, __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"pop_heap.h:40: libc++ Hardening assertion __len > 0 failed: The heap given to pop_heap must be non-empty\n".as_ptr()));
    let comp_ref: *mut __less = __comp;
    if __len > 1 {
        let top: f32 = _IterOps__ClassicAlgPolicy::__iter_move_UnalignedSlot_f32_ref_0(__first).to_f32();
        let mut hole = __floyd_sift_down_2f16(__first, comp_ref, __len);
        SlotBase_UnalignedSlot_f32_f32_1::op_dec(&raw mut __last.base);
        if hole.base.op_eq(__last.base) {
            UnalignedSlot_f32_Reference::op_assign(&mut hole.op_deref(), top);
        } else {
            UnalignedSlot_f32_Reference::op_assign_Reference_ref(
                &mut hole.op_deref(),
                _IterOps__ClassicAlgPolicy::__iter_move_UnalignedSlot_f32_ref_0(__last),
            );
            SlotBase_UnalignedSlot_f32_f32_1::op_inc(&raw mut hole.base);
            UnalignedSlot_f32_Reference::op_assign(&mut __last.op_deref(), top);
            __sift_up_fdb7(__first, hole, comp_ref, op_sub_UnalignedSlot_f32(hole, __first));
        }
    }
}

#[inline]
pub unsafe fn __pop_heap_b9c7(
    __first: UnalignedSlot_i32,
    mut __last: UnalignedSlot_i32,
    __comp: *mut __less,
    __len: i32,
) {
    rt::check!(__len > 0, __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"pop_heap.h:40: libc++ Hardening assertion __len > 0 failed: The heap given to pop_heap must be non-empty\n".as_ptr()));
    let comp_ref: *mut __less = __comp;
    if __len > 1 {
        let top: i32 = _IterOps__ClassicAlgPolicy::__iter_move_UnalignedSlot_i32_ref_0(__first).to_i32();
        let mut hole = __floyd_sift_down_bef2(__first, comp_ref, __len);
        SlotBase_UnalignedSlot_i32_i32_1::op_dec(&raw mut __last.base);
        if hole.base.op_eq(__last.base) {
            UnalignedSlot_i32_Reference::op_assign(&mut hole.op_deref(), top);
        } else {
            UnalignedSlot_i32_Reference::op_assign_Reference_ref(
                &mut hole.op_deref(),
                _IterOps__ClassicAlgPolicy::__iter_move_UnalignedSlot_i32_ref_0(__last),
            );
            SlotBase_UnalignedSlot_i32_i32_1::op_inc(&raw mut hole.base);
            UnalignedSlot_i32_Reference::op_assign(&mut __last.op_deref(), top);
            __sift_up_a7b1(__first, hole, comp_ref, op_sub_UnalignedSlot_i32(hole, __first));
        }
    }
}

#[inline]
pub unsafe fn __pop_heap_62f7(
    __first: UnalignedSlot_isize,
    mut __last: UnalignedSlot_isize,
    __comp: *mut __less,
    __len: i32,
) {
    rt::check!(__len > 0, __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"pop_heap.h:40: libc++ Hardening assertion __len > 0 failed: The heap given to pop_heap must be non-empty\n".as_ptr()));
    let comp_ref: *mut __less = __comp;
    if __len > 1 {
        let top: isize = _IterOps__ClassicAlgPolicy::__iter_move_UnalignedSlot_isize_ref_0(__first).to_isize();
        let mut hole = __floyd_sift_down_9f32(__first, comp_ref, __len);
        SlotBase_UnalignedSlot_isize_isize_1::op_dec(&raw mut __last.base);
        if hole.base.op_eq(__last.base) {
            UnalignedSlot_isize_Reference::op_assign(&mut hole.op_deref(), top);
        } else {
            UnalignedSlot_isize_Reference::op_assign_Reference_ref(
                &mut hole.op_deref(),
                _IterOps__ClassicAlgPolicy::__iter_move_UnalignedSlot_isize_ref_0(__last),
            );
            SlotBase_UnalignedSlot_isize_isize_1::op_inc(&raw mut hole.base);
            UnalignedSlot_isize_Reference::op_assign(&mut __last.op_deref(), top);
            __sift_up_b4d3(__first, hole, comp_ref, op_sub_UnalignedSlot_isize(hole, __first));
        }
    }
}

#[inline]
pub unsafe fn __pop_heap_694f(
    __first: UnalignedSlot_i16,
    mut __last: UnalignedSlot_i16,
    __comp: *mut __less,
    __len: i32,
) {
    rt::check!(__len > 0, __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"pop_heap.h:40: libc++ Hardening assertion __len > 0 failed: The heap given to pop_heap must be non-empty\n".as_ptr()));
    let comp_ref: *mut __less = __comp;
    if __len > 1 {
        let top: i16 = _IterOps__ClassicAlgPolicy::__iter_move_UnalignedSlot_i16_ref_0(__first).to_i16();
        let mut hole = __floyd_sift_down_f48b(__first, comp_ref, __len);
        SlotBase_UnalignedSlot_i16_i16_1::op_dec(&raw mut __last.base);
        if hole.base.op_eq(__last.base) {
            UnalignedSlot_i16_Reference::op_assign(&mut hole.op_deref(), top);
        } else {
            UnalignedSlot_i16_Reference::op_assign_Reference_ref(
                &mut hole.op_deref(),
                _IterOps__ClassicAlgPolicy::__iter_move_UnalignedSlot_i16_ref_0(__last),
            );
            SlotBase_UnalignedSlot_i16_i16_1::op_inc(&raw mut hole.base);
            UnalignedSlot_i16_Reference::op_assign(&mut __last.op_deref(), top);
            __sift_up_ae17(__first, hole, comp_ref, op_sub_UnalignedSlot_i16(hole, __first));
        }
    }
}

#[inline]
pub unsafe fn __pop_heap_010f(
    __first: UnalignedSlot_i8,
    mut __last: UnalignedSlot_i8,
    __comp: *mut __less,
    __len: i32,
) {
    rt::check!(__len > 0, __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"pop_heap.h:40: libc++ Hardening assertion __len > 0 failed: The heap given to pop_heap must be non-empty\n".as_ptr()));
    let comp_ref: *mut __less = __comp;
    if __len > 1 {
        let top: i8 = _IterOps__ClassicAlgPolicy::__iter_move_UnalignedSlot_i8_ref_0(__first).to_i8();
        let mut hole = __floyd_sift_down_07e1(__first, comp_ref, __len);
        SlotBase_UnalignedSlot_i8_i8_1::op_dec(&raw mut __last.base);
        if hole.base.op_eq(__last.base) {
            UnalignedSlot_i8_Reference::op_assign(&mut hole.op_deref(), top);
        } else {
            UnalignedSlot_i8_Reference::op_assign_Reference_ref(
                &mut hole.op_deref(),
                _IterOps__ClassicAlgPolicy::__iter_move_UnalignedSlot_i8_ref_0(__last),
            );
            SlotBase_UnalignedSlot_i8_i8_1::op_inc(&raw mut hole.base);
            UnalignedSlot_i8_Reference::op_assign(&mut __last.op_deref(), top);
            __sift_up_a5db(__first, hole, comp_ref, crate::src::objects::slots::op_sub(hole, __first));
        }
    }
}

#[inline]
pub unsafe fn __pop_heap_b06e(
    __first: UnalignedSlot_u8,
    mut __last: UnalignedSlot_u8,
    __comp: *mut __less,
    __len: i32,
) {
    rt::check!(__len > 0, __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"pop_heap.h:40: libc++ Hardening assertion __len > 0 failed: The heap given to pop_heap must be non-empty\n".as_ptr()));
    let comp_ref: *mut __less = __comp;
    if __len > 1 {
        let top: u8 = _IterOps__ClassicAlgPolicy::__iter_move_UnalignedSlot_u8_ref_0(__first).to_u8();
        let mut hole = __floyd_sift_down_5ca5(__first, comp_ref, __len);
        SlotBase_UnalignedSlot_u8_u8_1::op_dec(&raw mut __last.base);
        if hole.base.op_eq(__last.base) {
            UnalignedSlot_u8_Reference::op_assign(&mut hole.op_deref(), top);
        } else {
            UnalignedSlot_u8_Reference::op_assign_Reference_ref(
                &mut hole.op_deref(),
                _IterOps__ClassicAlgPolicy::__iter_move_UnalignedSlot_u8_ref_0(__last),
            );
            SlotBase_UnalignedSlot_u8_u8_1::op_inc(&raw mut hole.base);
            UnalignedSlot_u8_Reference::op_assign(&mut __last.op_deref(), top);
            __sift_up_2166(__first, hole, comp_ref, op_sub_UnalignedSlot_u8(hole, __first));
        }
    }
}

#[inline]
pub unsafe fn __pop_heap_c67d(
    __first: UnalignedSlot_u32,
    mut __last: UnalignedSlot_u32,
    __comp: *mut __less,
    __len: i32,
) {
    rt::check!(__len > 0, __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"pop_heap.h:40: libc++ Hardening assertion __len > 0 failed: The heap given to pop_heap must be non-empty\n".as_ptr()));
    let comp_ref: *mut __less = __comp;
    if __len > 1 {
        let top: u32 = _IterOps__ClassicAlgPolicy::__iter_move_UnalignedSlot_u32_ref_0(__first).to_u32();
        let mut hole = __floyd_sift_down_a7d3(__first, comp_ref, __len);
        SlotBase_UnalignedSlot_u32_u32_1::op_dec(&raw mut __last.base);
        if hole.base.op_eq(__last.base) {
            UnalignedSlot_u32_Reference::op_assign(&mut hole.op_deref(), top);
        } else {
            UnalignedSlot_u32_Reference::op_assign_Reference_ref(
                &mut hole.op_deref(),
                _IterOps__ClassicAlgPolicy::__iter_move_UnalignedSlot_u32_ref_0(__last),
            );
            SlotBase_UnalignedSlot_u32_u32_1::op_inc(&raw mut hole.base);
            UnalignedSlot_u32_Reference::op_assign(&mut __last.op_deref(), top);
            __sift_up_dd50(__first, hole, comp_ref, op_sub_UnalignedSlot_u32(hole, __first));
        }
    }
}

#[inline]
pub unsafe fn __pop_heap_d156(
    __first: UnalignedSlot_usize,
    mut __last: UnalignedSlot_usize,
    __comp: *mut __less,
    __len: i32,
) {
    rt::check!(__len > 0, __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"pop_heap.h:40: libc++ Hardening assertion __len > 0 failed: The heap given to pop_heap must be non-empty\n".as_ptr()));
    let comp_ref: *mut __less = __comp;
    if __len > 1 {
        let top: usize = _IterOps__ClassicAlgPolicy::__iter_move_UnalignedSlot_usize_ref_0(__first).to_usize();
        let mut hole = __floyd_sift_down_1644(__first, comp_ref, __len);
        SlotBase_UnalignedSlot_usize_usize_1::op_dec(&raw mut __last.base);
        if hole.base.op_eq(__last.base) {
            UnalignedSlot_usize_Reference::op_assign(&mut hole.op_deref(), top);
        } else {
            UnalignedSlot_usize_Reference::op_assign_Reference_ref(
                &mut hole.op_deref(),
                _IterOps__ClassicAlgPolicy::__iter_move_UnalignedSlot_usize_ref_0(__last),
            );
            SlotBase_UnalignedSlot_usize_usize_1::op_inc(&raw mut hole.base);
            UnalignedSlot_usize_Reference::op_assign(&mut __last.op_deref(), top);
            __sift_up_727c(__first, hole, comp_ref, op_sub_UnalignedSlot_usize(hole, __first));
        }
    }
}

#[inline]
pub unsafe fn __pop_heap_f6da(
    __first: UnalignedSlot_u16,
    mut __last: UnalignedSlot_u16,
    __comp: *mut __less,
    __len: i32,
) {
    rt::check!(__len > 0, __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"pop_heap.h:40: libc++ Hardening assertion __len > 0 failed: The heap given to pop_heap must be non-empty\n".as_ptr()));
    let comp_ref: *mut __less = __comp;
    if __len > 1 {
        let top: u16 = _IterOps__ClassicAlgPolicy::__iter_move_UnalignedSlot_u16_ref_0(__first).to_u16();
        let mut hole = __floyd_sift_down_6cde(__first, comp_ref, __len);
        SlotBase_UnalignedSlot_u16_u16_1::op_dec(&raw mut __last.base);
        if hole.base.op_eq(__last.base) {
            UnalignedSlot_u16_Reference::op_assign(&mut hole.op_deref(), top);
        } else {
            UnalignedSlot_u16_Reference::op_assign_Reference_ref(
                &mut hole.op_deref(),
                _IterOps__ClassicAlgPolicy::__iter_move_UnalignedSlot_u16_ref_0(__last),
            );
            SlotBase_UnalignedSlot_u16_u16_1::op_inc(&raw mut hole.base);
            UnalignedSlot_u16_Reference::op_assign(&mut __last.op_deref(), top);
            __sift_up_0144(__first, hole, comp_ref, op_sub_UnalignedSlot_u16(hole, __first));
        }
    }
}

#[inline]
pub unsafe fn __pop_heap_f1d7(
    __first: *mut *mut ObjectData,
    mut __last: *mut *mut ObjectData,
    __comp: *mut __less,
    __len: isize,
) {
    rt::check!(__len > 0, __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"pop_heap.h:40: libc++ Hardening assertion __len > 0 failed: The heap given to pop_heap must be non-empty\n".as_ptr()));
    let comp_ref: *mut __less = __comp;
    if __len > 1 {
        let top = *_IterOps__ClassicAlgPolicy::__iter_move_ObjectData_ptr_ptr_ref_0(__first);
        let mut hole = __floyd_sift_down_48bf(__first, comp_ref, __len);
        __last = __last.sub(1);
        if hole == __last {
            *hole = top;
        } else {
            *hole = *_IterOps__ClassicAlgPolicy::__iter_move_ObjectData_ptr_ptr_ref_0(__last);
            hole = hole.add(1);
            *__last = top;
            __sift_up_1903(__first, hole, comp_ref, rt::ptr_diff(hole, __first));
        }
    }
}

#[inline]
pub unsafe fn __pop_heap_3b94(
    __first: __wrap_iter_BigUnit_ptr,
    mut __last: __wrap_iter_BigUnit_ptr,
    __comp: *mut less_BigUnit,
    __len: isize,
) {
    rt::check!(__len > 0, __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"pop_heap.h:40: libc++ Hardening assertion __len > 0 failed: The heap given to pop_heap must be non-empty\n".as_ptr()));
    let comp_ref: *mut less_BigUnit = __comp;
    if __len > 1 {
        let top = *_IterOps__ClassicAlgPolicy::__iter_move___wrap_iter_BigUnit_ptr_ref_0(__first);
        let mut hole = __floyd_sift_down_82b9(__first, comp_ref, __len);
        __wrap_iter_BigUnit_ptr::op_dec(&raw mut __last);
        if op_eq___wrap_iter_BigUnit_ptr_ref(hole, __last) {
            *hole.op_deref() = top;
        } else {
            *hole.op_deref() = *_IterOps__ClassicAlgPolicy::__iter_move___wrap_iter_BigUnit_ptr_ref_0(__last);
            __wrap_iter_BigUnit_ptr::op_inc(&raw mut hole);
            *__last.op_deref() = top;
            __sift_up_3d23(__first, hole, comp_ref, op_sub_BigUnit_ptr(hole, __first));
        }
    }
}

#[inline]
pub unsafe fn __pop_heap_6861(
    __first: __wrap_iter_NonblockingPriorityUnit_ptr,
    mut __last: __wrap_iter_NonblockingPriorityUnit_ptr,
    __comp: *mut less_NonblockingPriorityUnit,
    __len: isize,
) {
    rt::check!(__len > 0, __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"pop_heap.h:40: libc++ Hardening assertion __len > 0 failed: The heap given to pop_heap must be non-empty\n".as_ptr()));
    let comp_ref: *mut less_NonblockingPriorityUnit = __comp;
    if __len > 1 {
        let top = *_IterOps__ClassicAlgPolicy::__iter_move_21d4(__first);
        let mut hole = __floyd_sift_down_ba66(__first, comp_ref, __len);
        __wrap_iter_NonblockingPriorityUnit_ptr::op_dec(&raw mut __last);
        if op_eq___wrap_iter_NonblockingPriorityUnit_ptr_ref(hole, __last) {
            *hole.op_deref() = top;
        } else {
            *hole.op_deref() = *_IterOps__ClassicAlgPolicy::__iter_move_21d4(__last);
            __wrap_iter_NonblockingPriorityUnit_ptr::op_inc(&raw mut hole);
            *__last.op_deref() = top;
            __sift_up_1c49(__first, hole, comp_ref, op_sub_NonblockingPriorityUnit_ptr(hole, __first));
        }
    }
}

#[inline]
pub unsafe fn __pop_heap_b1e5(
    __first: *mut *mut Capture,
    mut __last: *mut *mut Capture,
    __comp: *mut CaptureIndexLess,
    __len: isize,
) {
    rt::check!(__len > 0, __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"pop_heap.h:40: libc++ Hardening assertion __len > 0 failed: The heap given to pop_heap must be non-empty\n".as_ptr()));
    let comp_ref: *mut CaptureIndexLess = __comp;
    if __len > 1 {
        let top = *_IterOps__ClassicAlgPolicy::__iter_move_Capture_ptr_ptr_ref_0(__first);
        let mut hole = __floyd_sift_down_eef9(__first, comp_ref, __len);
        __last = __last.sub(1);
        if hole == __last {
            *hole = top;
        } else {
            *hole = *_IterOps__ClassicAlgPolicy::__iter_move_Capture_ptr_ptr_ref_0(__last);
            hole = hole.add(1);
            *__last = top;
            __sift_up_449a(__first, hole, comp_ref, rt::ptr_diff(hole, __first));
        }
    }
}

#[inline]
pub unsafe fn __pop_heap_a2b7(
    __first: AtomicSlot,
    mut __last: AtomicSlot,
    __comp: *mut EnumIndexComparator_GlobalDictionary,
    __len: i32,
) {
    rt::check!(__len > 0, __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"pop_heap.h:40: libc++ Hardening assertion __len > 0 failed: The heap given to pop_heap must be non-empty\n".as_ptr()));
    let comp_ref: *mut EnumIndexComparator_GlobalDictionary = __comp;
    if __len > 1 {
        let top: u32 = _IterOps__ClassicAlgPolicy::__iter_move_AtomicSlot_ref_0(__first).to_u32();
        let mut hole = __floyd_sift_down_2467(__first, comp_ref, __len);
        SlotBase_AtomicSlot_u32_4::op_dec(&raw mut __last.base);
        if hole.base.op_eq(__last.base) {
            AtomicSlot_Reference::op_assign(&mut hole.op_deref(), top);
        } else {
            AtomicSlot_Reference::op_assign_Reference_ref(
                &mut hole.op_deref(),
                _IterOps__ClassicAlgPolicy::__iter_move_AtomicSlot_ref_0(__last),
            );
            SlotBase_AtomicSlot_u32_4::op_inc(&raw mut hole.base);
            AtomicSlot_Reference::op_assign(&mut __last.op_deref(), top);
            __sift_up_1841(__first, hole, comp_ref, crate::src::objects::slots_atomic::op_sub(hole, __first));
        }
    }
}

#[inline]
pub unsafe fn __pop_heap_cbf4(
    __first: AtomicSlot,
    mut __last: AtomicSlot,
    __comp: *mut EnumIndexComparator_NameDictionary,
    __len: i32,
) {
    rt::check!(__len > 0, __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"pop_heap.h:40: libc++ Hardening assertion __len > 0 failed: The heap given to pop_heap must be non-empty\n".as_ptr()));
    let comp_ref: *mut EnumIndexComparator_NameDictionary = __comp;
    if __len > 1 {
        let top: u32 = _IterOps__ClassicAlgPolicy::__iter_move_AtomicSlot_ref_0(__first).to_u32();
        let mut hole = __floyd_sift_down_c0cc(__first, comp_ref, __len);
        SlotBase_AtomicSlot_u32_4::op_dec(&raw mut __last.base);
        if hole.base.op_eq(__last.base) {
            AtomicSlot_Reference::op_assign(&mut hole.op_deref(), top);
        } else {
            AtomicSlot_Reference::op_assign_Reference_ref(
                &mut hole.op_deref(),
                _IterOps__ClassicAlgPolicy::__iter_move_AtomicSlot_ref_0(__last),
            );
            SlotBase_AtomicSlot_u32_4::op_inc(&raw mut hole.base);
            AtomicSlot_Reference::op_assign(&mut __last.op_deref(), top);
            __sift_up_b73d(__first, hole, comp_ref, crate::src::objects::slots_atomic::op_sub(hole, __first));
        }
    }
}

#[inline]
pub unsafe fn __pop_heap_19c3(
    __first: *mut *mut LiveRange,
    mut __last: *mut *mut LiveRange,
    __comp: *mut LinearScanAllocator_InactiveLiveRangeOrdering,
    __len: isize,
) {
    rt::check!(__len > 0, __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"pop_heap.h:40: libc++ Hardening assertion __len > 0 failed: The heap given to pop_heap must be non-empty\n".as_ptr()));
    let comp_ref: *mut LinearScanAllocator_InactiveLiveRangeOrdering = __comp;
    if __len > 1 {
        let top = *_IterOps__ClassicAlgPolicy::__iter_move_LiveRange_ptr_ptr_ref_0(__first);
        let mut hole = __floyd_sift_down_8d81(__first, comp_ref, __len);
        __last = __last.sub(1);
        if hole == __last {
            *hole = top;
        } else {
            *hole = *_IterOps__ClassicAlgPolicy::__iter_move_LiveRange_ptr_ptr_ref_0(__last);
            hole = hole.add(1);
            *__last = top;
            __sift_up_93de(__first, hole, comp_ref, rt::ptr_diff(hole, __first));
        }
    }
}

#[inline]
pub unsafe fn __pop_heap_adc6(
    __first: *mut *mut TopLevelLiveRange,
    mut __last: *mut *mut TopLevelLiveRange,
    __comp: *mut LiveRangeOrdering,
    __len: isize,
) {
    rt::check!(__len > 0, __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"pop_heap.h:40: libc++ Hardening assertion __len > 0 failed: The heap given to pop_heap must be non-empty\n".as_ptr()));
    let comp_ref: *mut LiveRangeOrdering = __comp;
    if __len > 1 {
        let top = *_IterOps__ClassicAlgPolicy::__iter_move_TopLevelLiveRange_ptr_ptr_ref_0(__first);
        let mut hole = __floyd_sift_down_a1c0(__first, comp_ref, __len);
        __last = __last.sub(1);
        if hole == __last {
            *hole = top;
        } else {
            *hole = *_IterOps__ClassicAlgPolicy::__iter_move_TopLevelLiveRange_ptr_ptr_ref_0(__last);
            hole = hole.add(1);
            *__last = top;
            __sift_up_efe4(__first, hole, comp_ref, rt::ptr_diff(hole, __first));
        }
    }
}

#[inline]
pub unsafe fn __pop_heap_0684(
    __first: *mut *mut MaglevCallSiteInfo,
    mut __last: *mut *mut MaglevCallSiteInfo,
    __comp: *mut MaglevCallSiteInfoCompare,
    __len: isize,
) {
    rt::check!(__len > 0, __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"pop_heap.h:40: libc++ Hardening assertion __len > 0 failed: The heap given to pop_heap must be non-empty\n".as_ptr()));
    let comp_ref: *mut MaglevCallSiteInfoCompare = __comp;
    if __len > 1 {
        let top = *_IterOps__ClassicAlgPolicy::__iter_move_MaglevCallSiteInfo_ptr_ptr_ref_0(__first);
        let mut hole = __floyd_sift_down_5daf(__first, comp_ref, __len);
        __last = __last.sub(1);
        if hole == __last {
            *hole = top;
        } else {
            *hole = *_IterOps__ClassicAlgPolicy::__iter_move_MaglevCallSiteInfo_ptr_ptr_ref_0(__last);
            hole = hole.add(1);
            *__last = top;
            __sift_up_ddb5(__first, hole, comp_ref, rt::ptr_diff(hole, __first));
        }
    }
}

#[inline]
pub unsafe fn __pop_heap_1811(
    __first: __wrap_iter_InliningTree_ptr_ptr,
    mut __last: __wrap_iter_InliningTree_ptr_ptr,
    __comp: *mut TreeNodeOrdering,
    __len: isize,
) {
    rt::check!(__len > 0, __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"pop_heap.h:40: libc++ Hardening assertion __len > 0 failed: The heap given to pop_heap must be non-empty\n".as_ptr()));
    let comp_ref: *mut TreeNodeOrdering = __comp;
    if __len > 1 {
        let top = *_IterOps__ClassicAlgPolicy::__iter_move_8b2d(__first);
        let mut hole = __floyd_sift_down_fcc9(__first, comp_ref, __len);
        __wrap_iter_InliningTree_ptr_ptr::op_dec(&raw mut __last);
        if op_eq___wrap_iter_InliningTree_ptr_ptr_ref(hole, __last) {
            *hole.op_deref() = top;
        } else {
            *hole.op_deref() = *_IterOps__ClassicAlgPolicy::__iter_move_8b2d(__last);
            __wrap_iter_InliningTree_ptr_ptr::op_inc(&raw mut hole);
            *__last.op_deref() = top;
            __sift_up_cfcb(__first, hole, comp_ref, op_sub_InliningTree_ptr_ptr(hole, __first));
        }
    }
}

#[inline]
pub unsafe fn __pop_heap_e7c7(
    __first: __wrap_iter_DelayedEntry_ptr,
    mut __last: __wrap_iter_DelayedEntry_ptr,
    __comp: *mut DefaultForegroundTaskRunner_DelayedEntryCompare,
    __len: isize,
) {
    rt::check!(__len > 0, __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"pop_heap.h:40: libc++ Hardening assertion __len > 0 failed: The heap given to pop_heap must be non-empty\n".as_ptr()));
    let comp_ref: *mut DefaultForegroundTaskRunner_DelayedEntryCompare = __comp;
    if __len > 1 {
        let mut top =
            DefaultForegroundTaskRunner_DelayedEntry::new(_IterOps__ClassicAlgPolicy::__iter_move_60c4(__first));
        let ___top = rt::guard(&raw mut top);
        let mut hole = __floyd_sift_down_e855(__first, comp_ref, __len);
        __wrap_iter_DelayedEntry_ptr::op_dec(&raw mut __last);
        if op_eq___wrap_iter_DelayedEntry_ptr_ref(hole, __last) {
            DefaultForegroundTaskRunner_DelayedEntry::op_assign(hole.op_deref(), &raw mut top);
        } else {
            DefaultForegroundTaskRunner_DelayedEntry::op_assign(
                hole.op_deref(),
                _IterOps__ClassicAlgPolicy::__iter_move_60c4(__last),
            );
            __wrap_iter_DelayedEntry_ptr::op_inc(&raw mut hole);
            DefaultForegroundTaskRunner_DelayedEntry::op_assign(__last.op_deref(), &raw mut top);
            __sift_up_d18e(__first, hole, comp_ref, op_sub_DelayedEntry_ptr(hole, __first));
        }
    }
}

#[inline]
pub unsafe fn __pop_heap__RangeAlgPolicy_3db9(
    __first: *mut LoopInfo,
    mut __last: *mut LoopInfo,
    __comp: *mut _ProjectedPred_less_member,
    __len: isize,
) {
    rt::check!(__len > 0, __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"pop_heap.h:40: libc++ Hardening assertion __len > 0 failed: The heap given to pop_heap must be non-empty\n".as_ptr()));
    let comp_ref: *mut _ProjectedPred_less_member = __comp;
    if __len > 1 {
        let mut top = rt::room!(LoopInfo);
        LoopInfo::ctor(&raw mut top, _IterOps__RangeAlgPolicy::__iter_move.call_LoopInfo_ptr_ref(__first));
        let mut hole = __floyd_sift_down__RangeAlgPolicy_1838(__first, comp_ref, __len);
        __last = __last.sub(1);
        if hole == __last {
            LoopInfo::op_assign(hole, &raw mut top);
        } else {
            LoopInfo::op_assign(hole, _IterOps__RangeAlgPolicy::__iter_move.call_LoopInfo_ptr_ref(__last));
            hole = hole.add(1);
            LoopInfo::op_assign(__last, &raw mut top);
            __sift_up__RangeAlgPolicy_157e(__first, hole, comp_ref, rt::ptr_diff(hole, __first));
        }
    }
}

#[inline]
pub unsafe fn __pop_heap__RangeAlgPolicy_02f1(
    __first: *mut i32,
    mut __last: *mut i32,
    __comp: *mut greater_i32,
    __len: isize,
) {
    rt::check!(__len > 0, __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"pop_heap.h:40: libc++ Hardening assertion __len > 0 failed: The heap given to pop_heap must be non-empty\n".as_ptr()));
    let comp_ref: *mut greater_i32 = __comp;
    if __len > 1 {
        let top =
            *_IterOps__RangeAlgPolicy::__iter_move.__iter_move_call_i32_ptr_ref_i32_ptr_ref_const_73_28818(__first);
        let mut hole = __floyd_sift_down__RangeAlgPolicy_6078(__first, comp_ref, __len);
        __last = __last.sub(1);
        if hole == __last {
            *hole = top;
        } else {
            *hole =
                *_IterOps__RangeAlgPolicy::__iter_move.__iter_move_call_i32_ptr_ref_i32_ptr_ref_const_73_28818(__last);
            hole = hole.add(1);
            *__last = top;
            __sift_up__RangeAlgPolicy_0c11(__first, hole, comp_ref, rt::ptr_diff(hole, __first));
        }
    }
}

#[inline]
pub unsafe fn pop_heap_c62c(
    __first: __wrap_iter_BigUnit_ptr,
    __last: __wrap_iter_BigUnit_ptr,
    mut __comp: less_BigUnit,
) {
    let len = op_sub_BigUnit_ptr(__last, __first);
    __pop_heap_3b94(__first, __last, &raw mut __comp, len);
}

#[inline]
pub unsafe fn pop_heap_041c(
    __first: __wrap_iter_NonblockingPriorityUnit_ptr,
    __last: __wrap_iter_NonblockingPriorityUnit_ptr,
    mut __comp: less_NonblockingPriorityUnit,
) {
    let len = op_sub_NonblockingPriorityUnit_ptr(__last, __first);
    __pop_heap_6861(__first, __last, &raw mut __comp, len);
}

#[inline]
pub unsafe fn pop_heap_10e9(
    __first: __wrap_iter_InliningTree_ptr_ptr,
    __last: __wrap_iter_InliningTree_ptr_ptr,
    mut __comp: TreeNodeOrdering,
) {
    let len = op_sub_InliningTree_ptr_ptr(__last, __first);
    __pop_heap_1811(__first, __last, &raw mut __comp, len);
}

#[inline]
pub unsafe fn pop_heap_b76a(
    __first: __wrap_iter_DelayedEntry_ptr,
    __last: __wrap_iter_DelayedEntry_ptr,
    mut __comp: DefaultForegroundTaskRunner_DelayedEntryCompare,
) {
    let len = op_sub_DelayedEntry_ptr(__last, __first);
    __pop_heap_e7c7(__first, __last, &raw mut __comp, len);
}

#[inline]
pub unsafe fn pop_heap_5ea7(
    __first: *mut *mut MaglevCallSiteInfo,
    __last: *mut *mut MaglevCallSiteInfo,
    mut __comp: MaglevCallSiteInfoCompare,
) {
    let len: isize = rt::ptr_diff(__last, __first);
    __pop_heap_0684(__first, __last, &raw mut __comp, len);
}
