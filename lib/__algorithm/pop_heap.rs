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
use crate::lib::__algorithm::comp::__Cr___less_9257e;
use crate::lib::__algorithm::iterator_operations::{_IterOps__ClassicAlgPolicy, _IterOps__RangeAlgPolicy};
use crate::lib::__algorithm::make_projected::_ProjectedPred_less_member;
use crate::lib::__algorithm::push_heap::{
    __Cr___sift_up_T_T_fn_ref_isize_32_0b407, __Cr___sift_up_T_T_fn_ref_isize_32_8c271,
    __Cr___sift_up_T_T_fn_ref_isize_32_b2c29, __sift_up_0144, __sift_up_038f, __sift_up_0580, __sift_up_06a9,
    __sift_up_12f4, __sift_up_1841, __sift_up_18a6, __sift_up_18b6, __sift_up_1903, __sift_up_1c49, __sift_up_1f51,
    __sift_up_2166, __sift_up_23b5, __sift_up_25ca, __sift_up_28ad, __sift_up_2d17, __sift_up_3145, __sift_up_353b,
    __sift_up_3c43, __sift_up_3d23, __sift_up_449a, __sift_up_49c0, __sift_up_591a, __sift_up_5e17, __sift_up_5f05,
    __sift_up_61ae, __sift_up_667a, __sift_up_6a98, __sift_up_7074, __sift_up_7129, __sift_up_727c, __sift_up_744d,
    __sift_up_745a, __sift_up_74a5, __sift_up_7511, __sift_up_7799, __sift_up_7e57, __sift_up_8d46, __sift_up_90b1,
    __sift_up_93de, __sift_up_9a4f, __sift_up_9afe, __sift_up_9b28, __sift_up_WasmCode_ptr_ptr,
    __sift_up__ClassicAlgPolicy_fn_ref_f32_ptr, __sift_up__ClassicAlgPolicy_fn_ref_f64_ptr,
    __sift_up__ClassicAlgPolicy_fn_ref_i16_ptr, __sift_up__ClassicAlgPolicy_fn_ref_i32_ptr,
    __sift_up__ClassicAlgPolicy_fn_ref_i8_ptr, __sift_up__ClassicAlgPolicy_fn_ref_u32_ptr,
    __sift_up__ClassicAlgPolicy_fn_ref_u8_ptr, __sift_up__RangeAlgPolicy_0c11, __sift_up__RangeAlgPolicy_157e,
    __sift_up_a5db, __sift_up_a7b1, __sift_up_ae17, __sift_up_b4d3, __sift_up_b73d, __sift_up_c754, __sift_up_cfcb,
    __sift_up_d18e, __sift_up_d1da, __sift_up_d5bd, __sift_up_dd50, __sift_up_ddb5, __sift_up_ef30, __sift_up_efe4,
    __sift_up_fdb7,
};
use crate::lib::__algorithm::sift_down::{
    __Cr___floyd_sift_down_T_fn_ref_isize_84_09da1, __Cr___floyd_sift_down_T_fn_ref_isize_84_646e3,
    __Cr___floyd_sift_down_T_fn_ref_isize_84_7f87b, __floyd_sift_down_00fe, __floyd_sift_down_04dd,
    __floyd_sift_down_07e1, __floyd_sift_down_0ba8, __floyd_sift_down_100b, __floyd_sift_down_14b3,
    __floyd_sift_down_1644, __floyd_sift_down_200e, __floyd_sift_down_2467, __floyd_sift_down_2f16,
    __floyd_sift_down_3599, __floyd_sift_down_48bf, __floyd_sift_down_4f7f, __floyd_sift_down_5ca5,
    __floyd_sift_down_5daf, __floyd_sift_down_6cde, __floyd_sift_down_7558, __floyd_sift_down_77d0,
    __floyd_sift_down_7c7d, __floyd_sift_down_7f96, __floyd_sift_down_822f, __floyd_sift_down_8297,
    __floyd_sift_down_82b9, __floyd_sift_down_831a, __floyd_sift_down_8bfa, __floyd_sift_down_8d81,
    __floyd_sift_down_975e, __floyd_sift_down_9934, __floyd_sift_down_9f32, __floyd_sift_down_WasmCode_ptr_ptr,
    __floyd_sift_down__ClassicAlgPolicy_fn_ref_f32_ptr, __floyd_sift_down__ClassicAlgPolicy_fn_ref_f64_ptr,
    __floyd_sift_down__ClassicAlgPolicy_fn_ref_i16_ptr, __floyd_sift_down__ClassicAlgPolicy_fn_ref_i32_ptr,
    __floyd_sift_down__ClassicAlgPolicy_fn_ref_i8_ptr, __floyd_sift_down__ClassicAlgPolicy_fn_ref_u32_ptr,
    __floyd_sift_down__ClassicAlgPolicy_fn_ref_u8_ptr, __floyd_sift_down__RangeAlgPolicy_1838,
    __floyd_sift_down__RangeAlgPolicy_6078, __floyd_sift_down_a108, __floyd_sift_down_a1c0, __floyd_sift_down_a356,
    __floyd_sift_down_a7d3, __floyd_sift_down_a82a, __floyd_sift_down_adb0, __floyd_sift_down_ba66,
    __floyd_sift_down_bd3a, __floyd_sift_down_be7c, __floyd_sift_down_beb7, __floyd_sift_down_bef2,
    __floyd_sift_down_bf91, __floyd_sift_down_c0cc, __floyd_sift_down_ce3f, __floyd_sift_down_cebb,
    __floyd_sift_down_d046, __floyd_sift_down_d2df, __floyd_sift_down_d87a, __floyd_sift_down_e188,
    __floyd_sift_down_e4da, __floyd_sift_down_e855, __floyd_sift_down_eef9, __floyd_sift_down_f0c5,
    __floyd_sift_down_f222, __floyd_sift_down_f23f, __floyd_sift_down_f336, __floyd_sift_down_f375,
    __floyd_sift_down_f48b, __floyd_sift_down_fcc9,
};
use crate::lib::__functional::operations::{__Cr_less_755af, greater};
use crate::lib::__iterator::wrap_iter::{__Cr_op_eq_T_T_bc68b, __Cr_op_sub_T_T_218_cf9af, __wrap_iter};
use crate::lib::__memory::unique_ptr::unique_ptr_WasmCode;
use crate::lib::__utility::pair::pair;
use crate::lib::deque::{__Cr_op_eq_T_T_4611b, __Cr_op_sub_T_T_f510f, __deque_iterator_31f5, __deque_iterator_933d};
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
use crate::src::libplatform::default_foreground_task_runner::{
    DefaultForegroundTaskRunner_DelayedEntry, DefaultForegroundTaskRunner_DelayedEntryCompare,
};
use crate::src::maglev::maglev_graph::MaglevCallSiteInfoCompare;
use crate::src::maglev::maglev_graph_builder::MaglevCallSiteInfo;
use crate::src::maglev::maglev_ir::ControlNode;
use crate::src::maglev::maglev_regalloc::HighestPostDominatingHole_16_Lambda;
use crate::src::objects::dictionary::{EnumIndexComparator, GlobalDictionary, NameDictionary};
use crate::src::objects::elements::SortIndices_Lambda;
use crate::src::objects::module::Module_GetModuleNamespace_Lambda;
use crate::src::objects::slots::{
    SlotBase_AtomicSlot_u32_4, SlotBase_UnalignedSlot_f32_f32_1, SlotBase_UnalignedSlot_f64_f64_1,
    SlotBase_UnalignedSlot_i16_i16_1, SlotBase_UnalignedSlot_i32_i32_1, SlotBase_UnalignedSlot_i8_i8_1,
    SlotBase_UnalignedSlot_isize_isize_1, SlotBase_UnalignedSlot_u16_u16_1, SlotBase_UnalignedSlot_u32_u32_1,
    SlotBase_UnalignedSlot_u8_u8_1, SlotBase_UnalignedSlot_usize_usize_1, UnalignedSlot, UnalignedSlot_Reference,
    internal_kSlotDataSize_4d82c, internal_kSlotDataSize_e5c4a, internal_op_sub_T_T_030b3, internal_op_sub_T_T_db621,
};
use crate::src::objects::slots_atomic::{AtomicSlot, AtomicSlot_Reference, op_sub};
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
use crate::src::wasm::inlining_tree::{InliningTree, TreeNodeOrdering};
use crate::src::wasm::module_compiler::{CompilationUnitQueues_BigUnit, CompilationUnitQueues_NonblockingPriorityUnit};
use crate::src::wasm::wasm_code_manager::{NativeModule_TransferNewOwnedCodeLocked_Lambda, WasmCode};
use crate::src::wasm::wasm_serialization::ExternalReferenceList_ctor_Lambda;
use crate::src::wasm::wasm_wrapper_cache::WasmWrapperCache_Free_Lambda;

#[inline]
pub unsafe fn __pop_heap_2640(
    __first: *mut FastIterateArray_Entry,
    mut __last: *mut FastIterateArray_Entry,
    __comp: *mut FastIterateArray_Lambda,
    __len: isize,
) {
    // Calling `pop_heap` on an empty range is undefined behavior, but in practice it will be a no-op.
    rt::check!(__len > 0, __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"pop_heap.h:40: libc++ Hardening assertion __len > 0 failed: The heap given to pop_heap must be non-empty\n".as_ptr()));
    let comp_ref = __comp;
    if __len > 1 {
        let top = *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<FastIterateArray_Entry>(__first); // create a hole at __first
        let mut hole = __floyd_sift_down_a82a(__first, comp_ref, __len);
        __last = __last.sub(1);
        if hole == __last {
            *hole = top;
        } else {
            *hole = *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<FastIterateArray_Entry>(__last);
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
    // Calling `pop_heap` on an empty range is undefined behavior, but in practice it will be a no-op.
    rt::check!(__len > 0, __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"pop_heap.h:40: libc++ Hardening assertion __len > 0 failed: The heap given to pop_heap must be non-empty\n".as_ptr()));
    let comp_ref = __comp;
    if __len > 1 {
        let top = *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_c7bf3::<TurbofanCompilationJob>(__first); // create a hole at __first
        let mut hole = __floyd_sift_down_e188(__first, comp_ref, __len);
        __deque_iterator_31f5::op_dec::<64>(&raw mut __last);
        if __Cr_op_eq_T_T_4611b::<*mut TurbofanCompilationJob>(hole, __last) {
            *hole.op_deref() = top;
        } else {
            *hole.op_deref() =
                *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_c7bf3::<TurbofanCompilationJob>(__last);
            __deque_iterator_31f5::__Cr_op_inc_f0405::<64>(&raw mut hole);
            *__last.op_deref() = top;
            __sift_up_5f05(
                __first,
                hole,
                comp_ref,
                __Cr_op_sub_T_T_f510f::<*mut TurbofanCompilationJob, 64>(hole, __first),
            );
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
    // Calling `pop_heap` on an empty range is undefined behavior, but in practice it will be a no-op.
    rt::check!(__len > 0, __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"pop_heap.h:40: libc++ Hardening assertion __len > 0 failed: The heap given to pop_heap must be non-empty\n".as_ptr()));
    let comp_ref = __comp;
    if __len > 1 {
        let top = *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_c7bf3::<DeoptimizationExit>(__first); // create a hole at __first
        let mut hole = __floyd_sift_down_7c7d(__first, comp_ref, __len);
        __deque_iterator_933d::op_dec::<64>(&raw mut __last);
        if __Cr_op_eq_T_T_4611b::<*mut DeoptimizationExit>(hole, __last) {
            *hole.op_deref() = top;
        } else {
            *hole.op_deref() = *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_c7bf3::<DeoptimizationExit>(__last);
            __deque_iterator_933d::__Cr_op_inc_f0405::<64>(&raw mut hole);
            *__last.op_deref() = top;
            __sift_up_745a(
                __first,
                hole,
                comp_ref,
                __Cr_op_sub_T_T_f510f::<*mut DeoptimizationExit, 64>(hole, __first),
            );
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
    // Calling `pop_heap` on an empty range is undefined behavior, but in practice it will be a no-op.
    rt::check!(__len > 0, __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"pop_heap.h:40: libc++ Hardening assertion __len > 0 failed: The heap given to pop_heap must be non-empty\n".as_ptr()));
    let comp_ref = __comp;
    if __len > 1 {
        let top =
            *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<*const TemplateHashMapEntry_d008>(__first); // create a hole at __first
        let mut hole = __floyd_sift_down_adb0(__first, comp_ref, __len);
        __last = __last.sub(1);
        if hole == __last {
            *hole = top;
        } else {
            *hole =
                *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<*const TemplateHashMapEntry_d008>(__last);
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
    // Calling `pop_heap` on an empty range is undefined behavior, but in practice it will be a no-op.
    rt::check!(__len > 0, __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"pop_heap.h:40: libc++ Hardening assertion __len > 0 failed: The heap given to pop_heap must be non-empty\n".as_ptr()));
    let comp_ref = __comp;
    if __len > 1 {
        let top = *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<i32>(__first); // create a hole at __first
        let mut hole = __floyd_sift_down_beb7(__first, comp_ref, __len);
        __last = __last.sub(1);
        if hole == __last {
            *hole = top;
        } else {
            *hole = *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<i32>(__last);
            hole = hole.add(1);
            *__last = top;
            __sift_up_1f51(__first, hole, comp_ref, rt::ptr_diff(hole, __first));
        }
    }
}

#[inline]
pub unsafe fn __pop_heap_5247(
    __first: *mut pair<usize, u32>,
    mut __last: *mut pair<usize, u32>,
    __comp: *mut op_shl_Lambda_307,
    __len: isize,
) {
    // Calling `pop_heap` on an empty range is undefined behavior, but in practice it will be a no-op.
    rt::check!(__len > 0, __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"pop_heap.h:40: libc++ Hardening assertion __len > 0 failed: The heap given to pop_heap must be non-empty\n".as_ptr()));
    let comp_ref = __comp;
    if __len > 1 {
        let mut top = *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<pair<usize, u32>>(__first); // create a hole at __first
        let mut hole = __floyd_sift_down_831a(__first, comp_ref, __len);
        __last = __last.sub(1);
        if hole == __last {
            pair::<usize, u32>::__Cr_op_assign_T_a1b69(hole, &raw mut top);
        } else {
            pair::<usize, u32>::__Cr_op_assign_T_a1b69(
                hole,
                _IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<pair<usize, u32>>(__last),
            );
            hole = hole.add(1);
            pair::<usize, u32>::__Cr_op_assign_T_a1b69(__last, &raw mut top);
            __sift_up_9afe(__first, hole, comp_ref, rt::ptr_diff(hole, __first));
        }
    }
}

#[inline]
pub unsafe fn __pop_heap_0658(
    __first: *mut pair<*const rt::c_void, *const rt::c_void>,
    mut __last: *mut pair<*const rt::c_void, *const rt::c_void>,
    __comp: *mut TracedHandles_GetNodeBounds_Lambda,
    __len: isize,
) {
    // Calling `pop_heap` on an empty range is undefined behavior, but in practice it will be a no-op.
    rt::check!(__len > 0, __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"pop_heap.h:40: libc++ Hardening assertion __len > 0 failed: The heap given to pop_heap must be non-empty\n".as_ptr()));
    let comp_ref = __comp;
    if __len > 1 {
        let mut top = *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<
            pair<*const rt::c_void, *const rt::c_void>,
        >(__first); // create a hole at __first
        let mut hole = __floyd_sift_down_a356(__first, comp_ref, __len);
        __last = __last.sub(1);
        if hole == __last {
            pair::<*const rt::c_void, *const rt::c_void>::__Cr_op_assign_T_a1b69(hole, &raw mut top);
        } else {
            pair::<*const rt::c_void, *const rt::c_void>::__Cr_op_assign_T_a1b69(
                hole,
                _IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<pair<*const rt::c_void, *const rt::c_void>>(
                    __last,
                ),
            );
            hole = hole.add(1);
            pair::<*const rt::c_void, *const rt::c_void>::__Cr_op_assign_T_a1b69(__last, &raw mut top);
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
    // Calling `pop_heap` on an empty range is undefined behavior, but in practice it will be a no-op.
    rt::check!(__len > 0, __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"pop_heap.h:40: libc++ Hardening assertion __len > 0 failed: The heap given to pop_heap must be non-empty\n".as_ptr()));
    let comp_ref = __comp;
    if __len > 1 {
        let top = *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<*mut BasePage>(__first); // create a hole at __first
        let mut hole = __floyd_sift_down_0ba8(__first, comp_ref, __len);
        __last = __last.sub(1);
        if hole == __last {
            *hole = top;
        } else {
            *hole = *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<*mut BasePage>(__last);
            hole = hole.add(1);
            *__last = top;
            __sift_up_9b28(__first, hole, comp_ref, rt::ptr_diff(hole, __first));
        }
    }
}

#[inline]
pub unsafe fn __pop_heap_90f2(
    __first: *mut pair<usize, *mut NormalPage>,
    mut __last: *mut pair<usize, *mut NormalPage>,
    __comp: *mut MarkCompactCollector_CollectEvacuationCandidates_Lambda,
    __len: isize,
) {
    // Calling `pop_heap` on an empty range is undefined behavior, but in practice it will be a no-op.
    rt::check!(__len > 0, __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"pop_heap.h:40: libc++ Hardening assertion __len > 0 failed: The heap given to pop_heap must be non-empty\n".as_ptr()));
    let comp_ref = __comp;
    if __len > 1 {
        let mut top =
            *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<pair<usize, *mut NormalPage>>(__first); // create a hole at __first
        let mut hole = __floyd_sift_down_d2df(__first, comp_ref, __len);
        __last = __last.sub(1);
        if hole == __last {
            pair::<usize, *mut NormalPage>::__Cr_op_assign_T_a1b69(hole, &raw mut top);
        } else {
            pair::<usize, *mut NormalPage>::__Cr_op_assign_T_a1b69(
                hole,
                _IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<pair<usize, *mut NormalPage>>(__last),
            );
            hole = hole.add(1);
            pair::<usize, *mut NormalPage>::__Cr_op_assign_T_a1b69(__last, &raw mut top);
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
    // Calling `pop_heap` on an empty range is undefined behavior, but in practice it will be a no-op.
    rt::check!(__len > 0, __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"pop_heap.h:40: libc++ Hardening assertion __len > 0 failed: The heap given to pop_heap must be non-empty\n".as_ptr()));
    let comp_ref = __comp;
    if __len > 1 {
        let top = *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<ObjectStats_ObjectData>(__first); // create a hole at __first
        let mut hole = __floyd_sift_down_f375(__first, comp_ref, __len);
        __last = __last.sub(1);
        if hole == __last {
            *hole = top;
        } else {
            *hole = *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<ObjectStats_ObjectData>(__last);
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
    // Calling `pop_heap` on an empty range is undefined behavior, but in practice it will be a no-op.
    rt::check!(__len > 0, __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"pop_heap.h:40: libc++ Hardening assertion __len > 0 failed: The heap given to pop_heap must be non-empty\n".as_ptr()));
    let comp_ref = __comp;
    if __len > 1 {
        let top = *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<*mut ControlNode>(__first); // create a hole at __first
        let mut hole = __floyd_sift_down_8297(__first, comp_ref, __len);
        __last = __last.sub(1);
        if hole == __last {
            *hole = top;
        } else {
            *hole = *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<*mut ControlNode>(__last);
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
    // Calling `pop_heap` on an empty range is undefined behavior, but in practice it will be a no-op.
    rt::check!(__len > 0, __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"pop_heap.h:40: libc++ Hardening assertion __len > 0 failed: The heap given to pop_heap must be non-empty\n".as_ptr()));
    let comp_ref = __comp;
    if __len > 1 {
        let top = _IterOps__ClassicAlgPolicy::__iter_move_AtomicSlot_ref(__first).to_u32(); // create a hole at __first
        let mut hole = __floyd_sift_down_200e(__first, comp_ref, __len);
        SlotBase_AtomicSlot_u32_4::op_dec::<{ internal_kSlotDataSize_4d82c }>(
            &raw mut __last as *mut SlotBase_AtomicSlot_u32_4,
        );
        if hole.base.op_eq(__last.base) {
            AtomicSlot_Reference::op_assign(&mut hole.op_deref(), top);
        } else {
            AtomicSlot_Reference::op_assign_Reference_ref(
                &mut hole.op_deref(),
                _IterOps__ClassicAlgPolicy::__iter_move_AtomicSlot_ref(__last),
            );
            SlotBase_AtomicSlot_u32_4::op_inc::<{ internal_kSlotDataSize_4d82c }>(
                &raw mut hole as *mut SlotBase_AtomicSlot_u32_4,
            );
            AtomicSlot_Reference::op_assign(&mut __last.op_deref(), top);
            __sift_up_8d46(__first, hole, comp_ref, op_sub(hole, __first));
        }
    }
}

#[inline]
pub unsafe fn __pop_heap_68e7(
    __first: *mut Handle<String_>,
    mut __last: *mut Handle<String_>,
    __comp: *mut Module_GetModuleNamespace_Lambda,
    __len: isize,
) {
    // Calling `pop_heap` on an empty range is undefined behavior, but in practice it will be a no-op.
    rt::check!(__len > 0, __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"pop_heap.h:40: libc++ Hardening assertion __len > 0 failed: The heap given to pop_heap must be non-empty\n".as_ptr()));
    let comp_ref = __comp;
    if __len > 1 {
        let top = *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<Handle<String_>>(__first); // create a hole at __first
        let mut hole = __floyd_sift_down_be7c(__first, comp_ref, __len);
        __last = __last.sub(1);
        if hole == __last {
            *hole = top;
        } else {
            *hole = *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<Handle<String_>>(__last);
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
    // Calling `pop_heap` on an empty range is undefined behavior, but in practice it will be a no-op.
    rt::check!(__len > 0, __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"pop_heap.h:40: libc++ Hardening assertion __len > 0 failed: The heap given to pop_heap must be non-empty\n".as_ptr()));
    let comp_ref = __comp;
    if __len > 1 {
        let top = *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<*mut Variable>(__first); // create a hole at __first
        let mut hole = __floyd_sift_down_f336(__first, comp_ref, __len);
        __last = __last.sub(1);
        if hole == __last {
            *hole = top;
        } else {
            *hole = *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<*mut Variable>(__last);
            hole = hole.add(1);
            *__last = top;
            __sift_up_18a6(__first, hole, comp_ref, rt::ptr_diff(hole, __first));
        }
    }
}

#[inline]
pub unsafe fn __pop_heap_e4ba(
    __first: __wrap_iter<*mut u32>,
    mut __last: __wrap_iter<*mut u32>,
    __comp: *mut Serializer_OptimizeBackReferences_Lambda,
    __len: isize,
) {
    // Calling `pop_heap` on an empty range is undefined behavior, but in practice it will be a no-op.
    rt::check!(__len > 0, __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"pop_heap.h:40: libc++ Hardening assertion __len > 0 failed: The heap given to pop_heap must be non-empty\n".as_ptr()));
    let comp_ref = __comp;
    if __len > 1 {
        let top = *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_d367d::<u32>(__first); // create a hole at __first
        let mut hole = __floyd_sift_down_77d0(__first, comp_ref, __len);
        __wrap_iter::<*mut u32>::__Cr_op_dec_62b7f(&raw mut __last);
        if __Cr_op_eq_T_T_bc68b::<u32>(hole, __last) {
            *hole.op_deref() = top;
        } else {
            *hole.op_deref() = *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_d367d::<u32>(__last);
            __wrap_iter::<*mut u32>::__Cr_op_inc_0be8d(&raw mut hole);
            *__last.op_deref() = top;
            __sift_up_ef30(__first, hole, comp_ref, __Cr_op_sub_T_T_218_cf9af::<u32>(hole, __first));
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
    // Calling `pop_heap` on an empty range is undefined behavior, but in practice it will be a no-op.
    rt::check!(__len > 0, __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"pop_heap.h:40: libc++ Hardening assertion __len > 0 failed: The heap given to pop_heap must be non-empty\n".as_ptr()));
    let comp_ref = __comp;
    if __len > 1 {
        let top = *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<*mut Cluster>(__first); // create a hole at __first
        let mut hole = __floyd_sift_down_7f96(__first, comp_ref, __len);
        __last = __last.sub(1);
        if hole == __last {
            *hole = top;
        } else {
            *hole = *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<*mut Cluster>(__last);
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
    // Calling `pop_heap` on an empty range is undefined behavior, but in practice it will be a no-op.
    rt::check!(__len > 0, __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"pop_heap.h:40: libc++ Hardening assertion __len > 0 failed: The heap given to pop_heap must be non-empty\n".as_ptr()));
    let comp_ref = __comp;
    if __len > 1 {
        let top =
            *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<BuiltinsSorter_BuiltinDensitySlot>(__first); // create a hole at __first
        let mut hole = __floyd_sift_down_f23f(__first, comp_ref, __len);
        __last = __last.sub(1);
        if hole == __last {
            *hole = top;
        } else {
            *hole =
                *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<BuiltinsSorter_BuiltinDensitySlot>(__last);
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
    // Calling `pop_heap` on an empty range is undefined behavior, but in practice it will be a no-op.
    rt::check!(__len > 0, __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"pop_heap.h:40: libc++ Hardening assertion __len > 0 failed: The heap given to pop_heap must be non-empty\n".as_ptr()));
    let comp_ref = __comp;
    if __len > 1 {
        let top = *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<LiftoffStackSlots_Slot>(__first); // create a hole at __first
        let mut hole = __floyd_sift_down_4f7f(__first, comp_ref, __len);
        __last = __last.sub(1);
        if hole == __last {
            *hole = top;
        } else {
            *hole = *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<LiftoffStackSlots_Slot>(__last);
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
    // Calling `pop_heap` on an empty range is undefined behavior, but in practice it will be a no-op.
    rt::check!(__len > 0, __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"pop_heap.h:40: libc++ Hardening assertion __len > 0 failed: The heap given to pop_heap must be non-empty\n".as_ptr()));
    let comp_ref = __comp;
    if __len > 1 {
        let mut top = unique_ptr_WasmCode::new(_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<
            unique_ptr_WasmCode,
        >(__first)); // create a hole at __first
        let _top = rt::guard(&raw mut top);
        let mut hole = __floyd_sift_down_100b(__first, comp_ref, __len);
        __last = __last.sub(1);
        if hole == __last {
            unique_ptr_WasmCode::op_assign_unique_ptr_WasmCode_ref(hole, &raw mut top);
        } else {
            unique_ptr_WasmCode::op_assign_unique_ptr_WasmCode_ref(
                hole,
                _IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<unique_ptr_WasmCode>(__last),
            );
            hole = hole.add(1);
            unique_ptr_WasmCode::op_assign_unique_ptr_WasmCode_ref(__last, &raw mut top);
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
    // Calling `pop_heap` on an empty range is undefined behavior, but in practice it will be a no-op.
    rt::check!(__len > 0, __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"pop_heap.h:40: libc++ Hardening assertion __len > 0 failed: The heap given to pop_heap must be non-empty\n".as_ptr()));
    let comp_ref = __comp;
    if __len > 1 {
        let top = *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<u32>(__first); // create a hole at __first
        let mut hole = __floyd_sift_down_7558(__first, comp_ref, __len);
        __last = __last.sub(1);
        if hole == __last {
            *hole = top;
        } else {
            *hole = *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<u32>(__last);
            hole = hole.add(1);
            *__last = top;
            __sift_up_353b(__first, hole, comp_ref, rt::ptr_diff(hole, __first));
        }
    }
}

#[inline]
pub unsafe fn __pop_heap_WasmCode_ptr_ptr<T: Copy>(
    __first: *mut *mut WasmCode,
    mut __last: *mut *mut WasmCode,
    __comp: *mut WasmWrapperCache_Free_Lambda<T>,
    __len: isize,
) {
    // Calling `pop_heap` on an empty range is undefined behavior, but in practice it will be a no-op.
    rt::check!(__len > 0, __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"pop_heap.h:40: libc++ Hardening assertion __len > 0 failed: The heap given to pop_heap must be non-empty\n".as_ptr()));
    let comp_ref = __comp;
    if __len > 1 {
        let top = *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<*mut WasmCode>(__first); // create a hole at __first
        let mut hole = __floyd_sift_down_WasmCode_ptr_ptr::<T>(__first, comp_ref, __len);
        __last = __last.sub(1);
        if hole == __last {
            *hole = top;
        } else {
            *hole = *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<*mut WasmCode>(__last);
            hole = hole.add(1);
            *__last = top;
            __sift_up_WasmCode_ptr_ptr::<T>(__first, hole, comp_ref, rt::ptr_diff(hole, __first));
        }
    }
}

#[inline]
pub unsafe fn __Cr___pop_heap_T_T_fn_ref_isize_35_f5045<T: Copy>(
    __first: *mut T,
    mut __last: *mut T,
    __comp: *mut Option<unsafe fn(*const T, *const T) -> bool>,
    __len: isize,
) {
    // Calling `pop_heap` on an empty range is undefined behavior, but in practice it will be a no-op.
    rt::check!(__len > 0, __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"pop_heap.h:40: libc++ Hardening assertion __len > 0 failed: The heap given to pop_heap must be non-empty\n".as_ptr()));
    let comp_ref = __comp;
    if __len > 1 {
        let top = *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<T>(__first); // create a hole at __first
        let mut hole = __Cr___floyd_sift_down_T_fn_ref_isize_84_646e3::<T>(__first, comp_ref, __len);
        __last = __last.sub(1);
        if hole == __last {
            *hole = top;
        } else {
            *hole = *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<T>(__last);
            hole = hole.add(1);
            *__last = top;
            __Cr___sift_up_T_T_fn_ref_isize_32_b2c29::<T>(__first, hole, comp_ref, rt::ptr_diff(hole, __first));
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
    // Calling `pop_heap` on an empty range is undefined behavior, but in practice it will be a no-op.
    rt::check!(__len > 0, __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"pop_heap.h:40: libc++ Hardening assertion __len > 0 failed: The heap given to pop_heap must be non-empty\n".as_ptr()));
    let comp_ref = __comp;
    if __len > 1 {
        let mut top = *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<BreakLocation>(__first); // create a hole at __first
        let mut hole = __floyd_sift_down_bf91(__first, comp_ref, __len);
        __last = __last.sub(1);
        if hole == __last {
            BreakLocation::op_assign(hole, &raw mut top);
        } else {
            BreakLocation::op_assign(
                hole,
                _IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<BreakLocation>(__last),
            );
            hole = hole.add(1);
            BreakLocation::op_assign(__last, &raw mut top);
            __sift_up_28ad(__first, hole, comp_ref, rt::ptr_diff(hole, __first));
        }
    }
}

#[inline]
pub unsafe fn __Cr___pop_heap_T_T_fn_ref_isize_35_f0c69<T: Copy>(
    __first: *mut *mut T,
    mut __last: *mut *mut T,
    __comp: *mut Option<unsafe fn(*const T, *const T) -> bool>,
    __len: isize,
) {
    // Calling `pop_heap` on an empty range is undefined behavior, but in practice it will be a no-op.
    rt::check!(__len > 0, __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"pop_heap.h:40: libc++ Hardening assertion __len > 0 failed: The heap given to pop_heap must be non-empty\n".as_ptr()));
    let comp_ref = __comp;
    if __len > 1 {
        let top = *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<*mut T>(__first); // create a hole at __first
        let mut hole = __Cr___floyd_sift_down_T_fn_ref_isize_84_7f87b::<T>(__first, comp_ref, __len);
        __last = __last.sub(1);
        if hole == __last {
            *hole = top;
        } else {
            *hole = *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<*mut T>(__last);
            hole = hole.add(1);
            *__last = top;
            __Cr___sift_up_T_T_fn_ref_isize_32_8c271::<T>(__first, hole, comp_ref, rt::ptr_diff(hole, __first));
        }
    }
}

#[inline]
pub unsafe fn __Cr___pop_heap_T_T_fn_ref_isize_35_16ba7<T: Copy>(
    __first: *mut T,
    mut __last: *mut T,
    __comp: *mut Option<unsafe fn(T, T) -> bool>,
    __len: isize,
) {
    // Calling `pop_heap` on an empty range is undefined behavior, but in practice it will be a no-op.
    rt::check!(__len > 0, __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"pop_heap.h:40: libc++ Hardening assertion __len > 0 failed: The heap given to pop_heap must be non-empty\n".as_ptr()));
    let comp_ref = __comp;
    if __len > 1 {
        let top = *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<T>(__first); // create a hole at __first
        let mut hole = __Cr___floyd_sift_down_T_fn_ref_isize_84_09da1::<T>(__first, comp_ref, __len);
        __last = __last.sub(1);
        if hole == __last {
            *hole = top;
        } else {
            *hole = *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<T>(__last);
            hole = hole.add(1);
            *__last = top;
            __Cr___sift_up_T_T_fn_ref_isize_32_0b407::<T>(__first, hole, comp_ref, rt::ptr_diff(hole, __first));
        }
    }
}

#[inline]
pub unsafe fn __pop_heap_deab(
    __first: UnalignedSlot<f64>,
    mut __last: UnalignedSlot<f64>,
    __comp: *mut Option<unsafe fn(f64, f64) -> bool>,
    __len: i32,
) {
    // Calling `pop_heap` on an empty range is undefined behavior, but in practice it will be a no-op.
    rt::check!(__len > 0, __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"pop_heap.h:40: libc++ Hardening assertion __len > 0 failed: The heap given to pop_heap must be non-empty\n".as_ptr()));
    let comp_ref = __comp;
    if __len > 1 {
        let top = _IterOps__ClassicAlgPolicy::__iter_move_129::<f64>(__first).to_f64(); // create a hole at __first
        let mut hole = __floyd_sift_down_00fe(__first, comp_ref, __len);
        SlotBase_UnalignedSlot_f64_f64_1::op_dec::<{ SlotBase_UnalignedSlot_f64_f64_1::internal_kSlotDataSize_ae627 }>(
            &raw mut __last as *mut SlotBase_UnalignedSlot_f64_f64_1,
        );
        if hole.base.op_eq(__last.base) {
            UnalignedSlot_Reference::<f64>::op_assign(&mut hole.op_deref(), top);
        } else {
            UnalignedSlot_Reference::<f64>::op_assign_Reference_ref(
                &mut hole.op_deref(),
                _IterOps__ClassicAlgPolicy::__iter_move_129::<f64>(__last),
            );
            SlotBase_UnalignedSlot_f64_f64_1::op_inc::<
                { SlotBase_UnalignedSlot_f64_f64_1::internal_kSlotDataSize_ae627 },
            >(&raw mut hole as *mut SlotBase_UnalignedSlot_f64_f64_1);
            UnalignedSlot_Reference::<f64>::op_assign(&mut __last.op_deref(), top);
            __sift_up_c754(__first, hole, comp_ref, internal_op_sub_T_T_db621::<f64>(hole, __first));
        }
    }
}

#[inline]
pub unsafe fn __pop_heap_b3b8(
    __first: UnalignedSlot<f32>,
    mut __last: UnalignedSlot<f32>,
    __comp: *mut Option<unsafe fn(f32, f32) -> bool>,
    __len: i32,
) {
    // Calling `pop_heap` on an empty range is undefined behavior, but in practice it will be a no-op.
    rt::check!(__len > 0, __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"pop_heap.h:40: libc++ Hardening assertion __len > 0 failed: The heap given to pop_heap must be non-empty\n".as_ptr()));
    let comp_ref = __comp;
    if __len > 1 {
        let top = _IterOps__ClassicAlgPolicy::__iter_move_129::<f32>(__first).to_f32(); // create a hole at __first
        let mut hole = __floyd_sift_down_bd3a(__first, comp_ref, __len);
        SlotBase_UnalignedSlot_f32_f32_1::op_dec::<{ SlotBase_UnalignedSlot_f32_f32_1::internal_kSlotDataSize_f0f00 }>(
            &raw mut __last as *mut SlotBase_UnalignedSlot_f32_f32_1,
        );
        if hole.base.op_eq(__last.base) {
            UnalignedSlot_Reference::<f32>::op_assign(&mut hole.op_deref(), top);
        } else {
            UnalignedSlot_Reference::<f32>::op_assign_Reference_ref(
                &mut hole.op_deref(),
                _IterOps__ClassicAlgPolicy::__iter_move_129::<f32>(__last),
            );
            SlotBase_UnalignedSlot_f32_f32_1::op_inc::<
                { SlotBase_UnalignedSlot_f32_f32_1::internal_kSlotDataSize_f0f00 },
            >(&raw mut hole as *mut SlotBase_UnalignedSlot_f32_f32_1);
            UnalignedSlot_Reference::<f32>::op_assign(&mut __last.op_deref(), top);
            __sift_up_23b5(__first, hole, comp_ref, internal_op_sub_T_T_db621::<f32>(hole, __first));
        }
    }
}

#[inline]
pub unsafe fn __pop_heap_534b(
    __first: UnalignedSlot<i32>,
    mut __last: UnalignedSlot<i32>,
    __comp: *mut Option<unsafe fn(i32, i32) -> bool>,
    __len: i32,
) {
    // Calling `pop_heap` on an empty range is undefined behavior, but in practice it will be a no-op.
    rt::check!(__len > 0, __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"pop_heap.h:40: libc++ Hardening assertion __len > 0 failed: The heap given to pop_heap must be non-empty\n".as_ptr()));
    let comp_ref = __comp;
    if __len > 1 {
        let top = _IterOps__ClassicAlgPolicy::__iter_move_129::<i32>(__first).to_i32(); // create a hole at __first
        let mut hole = __floyd_sift_down_cebb(__first, comp_ref, __len);
        SlotBase_UnalignedSlot_i32_i32_1::op_dec::<{ SlotBase_UnalignedSlot_i32_i32_1::internal_kSlotDataSize_7e47e }>(
            &raw mut __last as *mut SlotBase_UnalignedSlot_i32_i32_1,
        );
        if hole.base.op_eq(__last.base) {
            UnalignedSlot_Reference::<i32>::op_assign(&mut hole.op_deref(), top);
        } else {
            UnalignedSlot_Reference::<i32>::op_assign_Reference_ref(
                &mut hole.op_deref(),
                _IterOps__ClassicAlgPolicy::__iter_move_129::<i32>(__last),
            );
            SlotBase_UnalignedSlot_i32_i32_1::op_inc::<
                { SlotBase_UnalignedSlot_i32_i32_1::internal_kSlotDataSize_7e47e },
            >(&raw mut hole as *mut SlotBase_UnalignedSlot_i32_i32_1);
            UnalignedSlot_Reference::<i32>::op_assign(&mut __last.op_deref(), top);
            __sift_up_7e57(__first, hole, comp_ref, internal_op_sub_T_T_db621::<i32>(hole, __first));
        }
    }
}

#[inline]
pub unsafe fn __pop_heap_697c(
    __first: UnalignedSlot<isize>,
    mut __last: UnalignedSlot<isize>,
    __comp: *mut Option<unsafe fn(isize, isize) -> bool>,
    __len: i32,
) {
    // Calling `pop_heap` on an empty range is undefined behavior, but in practice it will be a no-op.
    rt::check!(__len > 0, __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"pop_heap.h:40: libc++ Hardening assertion __len > 0 failed: The heap given to pop_heap must be non-empty\n".as_ptr()));
    let comp_ref = __comp;
    if __len > 1 {
        let top = _IterOps__ClassicAlgPolicy::__iter_move_129::<isize>(__first).to_isize(); // create a hole at __first
        let mut hole = __floyd_sift_down_3599(__first, comp_ref, __len);
        SlotBase_UnalignedSlot_isize_isize_1::op_dec::<
            { SlotBase_UnalignedSlot_isize_isize_1::internal_kSlotDataSize_5a2a7 },
        >(&raw mut __last as *mut SlotBase_UnalignedSlot_isize_isize_1);
        if hole.base.op_eq(__last.base) {
            UnalignedSlot_Reference::<isize>::op_assign(&mut hole.op_deref(), top);
        } else {
            UnalignedSlot_Reference::<isize>::op_assign_Reference_ref(
                &mut hole.op_deref(),
                _IterOps__ClassicAlgPolicy::__iter_move_129::<isize>(__last),
            );
            SlotBase_UnalignedSlot_isize_isize_1::op_inc::<
                { SlotBase_UnalignedSlot_isize_isize_1::internal_kSlotDataSize_5a2a7 },
            >(&raw mut hole as *mut SlotBase_UnalignedSlot_isize_isize_1);
            UnalignedSlot_Reference::<isize>::op_assign(&mut __last.op_deref(), top);
            __sift_up_038f(__first, hole, comp_ref, internal_op_sub_T_T_db621::<isize>(hole, __first));
        }
    }
}

#[inline]
pub unsafe fn __pop_heap_1e86(
    __first: UnalignedSlot<i16>,
    mut __last: UnalignedSlot<i16>,
    __comp: *mut Option<unsafe fn(i16, i16) -> bool>,
    __len: i32,
) {
    // Calling `pop_heap` on an empty range is undefined behavior, but in practice it will be a no-op.
    rt::check!(__len > 0, __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"pop_heap.h:40: libc++ Hardening assertion __len > 0 failed: The heap given to pop_heap must be non-empty\n".as_ptr()));
    let comp_ref = __comp;
    if __len > 1 {
        let top = _IterOps__ClassicAlgPolicy::__iter_move_129::<i16>(__first).to_i16(); // create a hole at __first
        let mut hole = __floyd_sift_down_d87a(__first, comp_ref, __len);
        SlotBase_UnalignedSlot_i16_i16_1::op_dec::<{ SlotBase_UnalignedSlot_i16_i16_1::internal_kSlotDataSize_76c95 }>(
            &raw mut __last as *mut SlotBase_UnalignedSlot_i16_i16_1,
        );
        if hole.base.op_eq(__last.base) {
            UnalignedSlot_Reference::<i16>::op_assign(&mut hole.op_deref(), top);
        } else {
            UnalignedSlot_Reference::<i16>::op_assign_Reference_ref(
                &mut hole.op_deref(),
                _IterOps__ClassicAlgPolicy::__iter_move_129::<i16>(__last),
            );
            SlotBase_UnalignedSlot_i16_i16_1::op_inc::<
                { SlotBase_UnalignedSlot_i16_i16_1::internal_kSlotDataSize_76c95 },
            >(&raw mut hole as *mut SlotBase_UnalignedSlot_i16_i16_1);
            UnalignedSlot_Reference::<i16>::op_assign(&mut __last.op_deref(), top);
            __sift_up_3c43(__first, hole, comp_ref, internal_op_sub_T_T_db621::<i16>(hole, __first));
        }
    }
}

#[inline]
pub unsafe fn __pop_heap_a794(
    __first: UnalignedSlot<i8>,
    mut __last: UnalignedSlot<i8>,
    __comp: *mut Option<unsafe fn(i8, i8) -> bool>,
    __len: i32,
) {
    // Calling `pop_heap` on an empty range is undefined behavior, but in practice it will be a no-op.
    rt::check!(__len > 0, __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"pop_heap.h:40: libc++ Hardening assertion __len > 0 failed: The heap given to pop_heap must be non-empty\n".as_ptr()));
    let comp_ref = __comp;
    if __len > 1 {
        let top = _IterOps__ClassicAlgPolicy::__iter_move_129::<i8>(__first).to_i8(); // create a hole at __first
        let mut hole = __floyd_sift_down_8bfa(__first, comp_ref, __len);
        SlotBase_UnalignedSlot_i8_i8_1::op_dec::<{ SlotBase_UnalignedSlot_i8_i8_1::internal_kSlotDataSize_3de14 }>(
            &raw mut __last as *mut SlotBase_UnalignedSlot_i8_i8_1,
        );
        if hole.base.op_eq(__last.base) {
            UnalignedSlot_Reference::<i8>::op_assign(&mut hole.op_deref(), top);
        } else {
            UnalignedSlot_Reference::<i8>::op_assign_Reference_ref(
                &mut hole.op_deref(),
                _IterOps__ClassicAlgPolicy::__iter_move_129::<i8>(__last),
            );
            SlotBase_UnalignedSlot_i8_i8_1::op_inc::<{ SlotBase_UnalignedSlot_i8_i8_1::internal_kSlotDataSize_3de14 }>(
                &raw mut hole as *mut SlotBase_UnalignedSlot_i8_i8_1,
            );
            UnalignedSlot_Reference::<i8>::op_assign(&mut __last.op_deref(), top);
            __sift_up_3145(__first, hole, comp_ref, internal_op_sub_T_T_030b3::<i8>(hole, __first));
        }
    }
}

#[inline]
pub unsafe fn __pop_heap_8444(
    __first: UnalignedSlot<u8>,
    mut __last: UnalignedSlot<u8>,
    __comp: *mut Option<unsafe fn(u8, u8) -> bool>,
    __len: i32,
) {
    // Calling `pop_heap` on an empty range is undefined behavior, but in practice it will be a no-op.
    rt::check!(__len > 0, __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"pop_heap.h:40: libc++ Hardening assertion __len > 0 failed: The heap given to pop_heap must be non-empty\n".as_ptr()));
    let comp_ref = __comp;
    if __len > 1 {
        let top = _IterOps__ClassicAlgPolicy::__iter_move_129::<u8>(__first).to_u8(); // create a hole at __first
        let mut hole = __floyd_sift_down_ce3f(__first, comp_ref, __len);
        SlotBase_UnalignedSlot_u8_u8_1::op_dec::<{ SlotBase_UnalignedSlot_u8_u8_1::internal_kSlotDataSize_c4851 }>(
            &raw mut __last as *mut SlotBase_UnalignedSlot_u8_u8_1,
        );
        if hole.base.op_eq(__last.base) {
            UnalignedSlot_Reference::<u8>::op_assign(&mut hole.op_deref(), top);
        } else {
            UnalignedSlot_Reference::<u8>::op_assign_Reference_ref(
                &mut hole.op_deref(),
                _IterOps__ClassicAlgPolicy::__iter_move_129::<u8>(__last),
            );
            SlotBase_UnalignedSlot_u8_u8_1::op_inc::<{ SlotBase_UnalignedSlot_u8_u8_1::internal_kSlotDataSize_c4851 }>(
                &raw mut hole as *mut SlotBase_UnalignedSlot_u8_u8_1,
            );
            UnalignedSlot_Reference::<u8>::op_assign(&mut __last.op_deref(), top);
            __sift_up_18b6(__first, hole, comp_ref, internal_op_sub_T_T_030b3::<u8>(hole, __first));
        }
    }
}

#[inline]
pub unsafe fn __pop_heap_a158(
    __first: UnalignedSlot<u32>,
    mut __last: UnalignedSlot<u32>,
    __comp: *mut Option<unsafe fn(u32, u32) -> bool>,
    __len: i32,
) {
    // Calling `pop_heap` on an empty range is undefined behavior, but in practice it will be a no-op.
    rt::check!(__len > 0, __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"pop_heap.h:40: libc++ Hardening assertion __len > 0 failed: The heap given to pop_heap must be non-empty\n".as_ptr()));
    let comp_ref = __comp;
    if __len > 1 {
        let top = _IterOps__ClassicAlgPolicy::__iter_move_129::<u32>(__first).to_u32(); // create a hole at __first
        let mut hole = __floyd_sift_down_04dd(__first, comp_ref, __len);
        SlotBase_UnalignedSlot_u32_u32_1::op_dec::<{ internal_kSlotDataSize_4d82c }>(
            &raw mut __last as *mut SlotBase_UnalignedSlot_u32_u32_1,
        );
        if hole.base.op_eq(__last.base) {
            UnalignedSlot_Reference::<u32>::op_assign(&mut hole.op_deref(), top);
        } else {
            UnalignedSlot_Reference::<u32>::op_assign_Reference_ref(
                &mut hole.op_deref(),
                _IterOps__ClassicAlgPolicy::__iter_move_129::<u32>(__last),
            );
            SlotBase_UnalignedSlot_u32_u32_1::op_inc::<{ internal_kSlotDataSize_4d82c }>(
                &raw mut hole as *mut SlotBase_UnalignedSlot_u32_u32_1,
            );
            UnalignedSlot_Reference::<u32>::op_assign(&mut __last.op_deref(), top);
            __sift_up_744d(__first, hole, comp_ref, internal_op_sub_T_T_db621::<u32>(hole, __first));
        }
    }
}

#[inline]
pub unsafe fn __pop_heap_e953(
    __first: UnalignedSlot<usize>,
    mut __last: UnalignedSlot<usize>,
    __comp: *mut Option<unsafe fn(usize, usize) -> bool>,
    __len: i32,
) {
    // Calling `pop_heap` on an empty range is undefined behavior, but in practice it will be a no-op.
    rt::check!(__len > 0, __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"pop_heap.h:40: libc++ Hardening assertion __len > 0 failed: The heap given to pop_heap must be non-empty\n".as_ptr()));
    let comp_ref = __comp;
    if __len > 1 {
        let top = _IterOps__ClassicAlgPolicy::__iter_move_129::<usize>(__first).to_usize(); // create a hole at __first
        let mut hole = __floyd_sift_down_f222(__first, comp_ref, __len);
        SlotBase_UnalignedSlot_usize_usize_1::op_dec::<{ internal_kSlotDataSize_e5c4a }>(
            &raw mut __last as *mut SlotBase_UnalignedSlot_usize_usize_1,
        );
        if hole.base.op_eq(__last.base) {
            UnalignedSlot_Reference::<usize>::op_assign(&mut hole.op_deref(), top);
        } else {
            UnalignedSlot_Reference::<usize>::op_assign_Reference_ref(
                &mut hole.op_deref(),
                _IterOps__ClassicAlgPolicy::__iter_move_129::<usize>(__last),
            );
            SlotBase_UnalignedSlot_usize_usize_1::op_inc::<{ internal_kSlotDataSize_e5c4a }>(
                &raw mut hole as *mut SlotBase_UnalignedSlot_usize_usize_1,
            );
            UnalignedSlot_Reference::<usize>::op_assign(&mut __last.op_deref(), top);
            __sift_up_06a9(__first, hole, comp_ref, internal_op_sub_T_T_db621::<usize>(hole, __first));
        }
    }
}

#[inline]
pub unsafe fn __pop_heap__ClassicAlgPolicy_fn_f64_ptr(
    __first: *mut f64,
    mut __last: *mut f64,
    __comp: *mut Option<unsafe fn(u16, u16) -> bool>,
    __len: isize,
) {
    // Calling `pop_heap` on an empty range is undefined behavior, but in practice it will be a no-op.
    rt::check!(__len > 0, __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"pop_heap.h:40: libc++ Hardening assertion __len > 0 failed: The heap given to pop_heap must be non-empty\n".as_ptr()));
    let comp_ref = __comp;
    if __len > 1 {
        let top = *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<f64>(__first); // create a hole at __first
        let mut hole = __floyd_sift_down__ClassicAlgPolicy_fn_ref_f64_ptr(__first, comp_ref, __len);
        __last = __last.sub(1);
        if hole == __last {
            *hole = top;
        } else {
            *hole = *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<f64>(__last);
            hole = hole.add(1);
            *__last = top;
            __sift_up__ClassicAlgPolicy_fn_ref_f64_ptr(__first, hole, comp_ref, rt::ptr_diff(hole, __first));
        }
    }
}

#[inline]
pub unsafe fn __pop_heap__ClassicAlgPolicy_fn_f32_ptr(
    __first: *mut f32,
    mut __last: *mut f32,
    __comp: *mut Option<unsafe fn(u16, u16) -> bool>,
    __len: isize,
) {
    // Calling `pop_heap` on an empty range is undefined behavior, but in practice it will be a no-op.
    rt::check!(__len > 0, __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"pop_heap.h:40: libc++ Hardening assertion __len > 0 failed: The heap given to pop_heap must be non-empty\n".as_ptr()));
    let comp_ref = __comp;
    if __len > 1 {
        let top = *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<f32>(__first); // create a hole at __first
        let mut hole = __floyd_sift_down__ClassicAlgPolicy_fn_ref_f32_ptr(__first, comp_ref, __len);
        __last = __last.sub(1);
        if hole == __last {
            *hole = top;
        } else {
            *hole = *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<f32>(__last);
            hole = hole.add(1);
            *__last = top;
            __sift_up__ClassicAlgPolicy_fn_ref_f32_ptr(__first, hole, comp_ref, rt::ptr_diff(hole, __first));
        }
    }
}

#[inline]
pub unsafe fn __pop_heap__ClassicAlgPolicy_fn_i32_ptr(
    __first: *mut i32,
    mut __last: *mut i32,
    __comp: *mut Option<unsafe fn(u16, u16) -> bool>,
    __len: isize,
) {
    // Calling `pop_heap` on an empty range is undefined behavior, but in practice it will be a no-op.
    rt::check!(__len > 0, __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"pop_heap.h:40: libc++ Hardening assertion __len > 0 failed: The heap given to pop_heap must be non-empty\n".as_ptr()));
    let comp_ref = __comp;
    if __len > 1 {
        let top = *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<i32>(__first); // create a hole at __first
        let mut hole = __floyd_sift_down__ClassicAlgPolicy_fn_ref_i32_ptr(__first, comp_ref, __len);
        __last = __last.sub(1);
        if hole == __last {
            *hole = top;
        } else {
            *hole = *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<i32>(__last);
            hole = hole.add(1);
            *__last = top;
            __sift_up__ClassicAlgPolicy_fn_ref_i32_ptr(__first, hole, comp_ref, rt::ptr_diff(hole, __first));
        }
    }
}

#[inline]
pub unsafe fn __pop_heap__ClassicAlgPolicy_fn_isize_ptr(
    __first: *mut isize,
    mut __last: *mut isize,
    __comp: *mut Option<unsafe fn(u16, u16) -> bool>,
    __len: isize,
) {
    // Calling `pop_heap` on an empty range is undefined behavior, but in practice it will be a no-op.
    rt::check!(__len > 0, __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"pop_heap.h:40: libc++ Hardening assertion __len > 0 failed: The heap given to pop_heap must be non-empty\n".as_ptr()));
    let comp_ref = __comp;
    if __len > 1 {
        let top = *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<isize>(__first); // create a hole at __first
        let mut hole = __floyd_sift_down_822f(__first, comp_ref, __len);
        __last = __last.sub(1);
        if hole == __last {
            *hole = top;
        } else {
            *hole = *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<isize>(__last);
            hole = hole.add(1);
            *__last = top;
            __sift_up_49c0(__first, hole, comp_ref, rt::ptr_diff(hole, __first));
        }
    }
}

#[inline]
pub unsafe fn __pop_heap__ClassicAlgPolicy_fn_i16_ptr(
    __first: *mut i16,
    mut __last: *mut i16,
    __comp: *mut Option<unsafe fn(u16, u16) -> bool>,
    __len: isize,
) {
    // Calling `pop_heap` on an empty range is undefined behavior, but in practice it will be a no-op.
    rt::check!(__len > 0, __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"pop_heap.h:40: libc++ Hardening assertion __len > 0 failed: The heap given to pop_heap must be non-empty\n".as_ptr()));
    let comp_ref = __comp;
    if __len > 1 {
        let top = *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<i16>(__first); // create a hole at __first
        let mut hole = __floyd_sift_down__ClassicAlgPolicy_fn_ref_i16_ptr(__first, comp_ref, __len);
        __last = __last.sub(1);
        if hole == __last {
            *hole = top;
        } else {
            *hole = *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<i16>(__last);
            hole = hole.add(1);
            *__last = top;
            __sift_up__ClassicAlgPolicy_fn_ref_i16_ptr(__first, hole, comp_ref, rt::ptr_diff(hole, __first));
        }
    }
}

#[inline]
pub unsafe fn __pop_heap__ClassicAlgPolicy_fn_i8_ptr(
    __first: *mut i8,
    mut __last: *mut i8,
    __comp: *mut Option<unsafe fn(u16, u16) -> bool>,
    __len: isize,
) {
    // Calling `pop_heap` on an empty range is undefined behavior, but in practice it will be a no-op.
    rt::check!(__len > 0, __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"pop_heap.h:40: libc++ Hardening assertion __len > 0 failed: The heap given to pop_heap must be non-empty\n".as_ptr()));
    let comp_ref = __comp;
    if __len > 1 {
        let top = *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<i8>(__first); // create a hole at __first
        let mut hole = __floyd_sift_down__ClassicAlgPolicy_fn_ref_i8_ptr(__first, comp_ref, __len);
        __last = __last.sub(1);
        if hole == __last {
            *hole = top;
        } else {
            *hole = *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<i8>(__last);
            hole = hole.add(1);
            *__last = top;
            __sift_up__ClassicAlgPolicy_fn_ref_i8_ptr(__first, hole, comp_ref, rt::ptr_diff(hole, __first));
        }
    }
}

#[inline]
pub unsafe fn __pop_heap__ClassicAlgPolicy_fn_u8_ptr(
    __first: *mut u8,
    mut __last: *mut u8,
    __comp: *mut Option<unsafe fn(u16, u16) -> bool>,
    __len: isize,
) {
    // Calling `pop_heap` on an empty range is undefined behavior, but in practice it will be a no-op.
    rt::check!(__len > 0, __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"pop_heap.h:40: libc++ Hardening assertion __len > 0 failed: The heap given to pop_heap must be non-empty\n".as_ptr()));
    let comp_ref = __comp;
    if __len > 1 {
        let top = *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<u8>(__first); // create a hole at __first
        let mut hole = __floyd_sift_down__ClassicAlgPolicy_fn_ref_u8_ptr(__first, comp_ref, __len);
        __last = __last.sub(1);
        if hole == __last {
            *hole = top;
        } else {
            *hole = *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<u8>(__last);
            hole = hole.add(1);
            *__last = top;
            __sift_up__ClassicAlgPolicy_fn_ref_u8_ptr(__first, hole, comp_ref, rt::ptr_diff(hole, __first));
        }
    }
}

#[inline]
pub unsafe fn __pop_heap__ClassicAlgPolicy_fn_u32_ptr(
    __first: *mut u32,
    mut __last: *mut u32,
    __comp: *mut Option<unsafe fn(u16, u16) -> bool>,
    __len: isize,
) {
    // Calling `pop_heap` on an empty range is undefined behavior, but in practice it will be a no-op.
    rt::check!(__len > 0, __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"pop_heap.h:40: libc++ Hardening assertion __len > 0 failed: The heap given to pop_heap must be non-empty\n".as_ptr()));
    let comp_ref = __comp;
    if __len > 1 {
        let top = *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<u32>(__first); // create a hole at __first
        let mut hole = __floyd_sift_down__ClassicAlgPolicy_fn_ref_u32_ptr(__first, comp_ref, __len);
        __last = __last.sub(1);
        if hole == __last {
            *hole = top;
        } else {
            *hole = *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<u32>(__last);
            hole = hole.add(1);
            *__last = top;
            __sift_up__ClassicAlgPolicy_fn_ref_u32_ptr(__first, hole, comp_ref, rt::ptr_diff(hole, __first));
        }
    }
}

#[inline]
pub unsafe fn __pop_heap__ClassicAlgPolicy_fn_usize_ptr(
    __first: *mut usize,
    mut __last: *mut usize,
    __comp: *mut Option<unsafe fn(u16, u16) -> bool>,
    __len: isize,
) {
    // Calling `pop_heap` on an empty range is undefined behavior, but in practice it will be a no-op.
    rt::check!(__len > 0, __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"pop_heap.h:40: libc++ Hardening assertion __len > 0 failed: The heap given to pop_heap must be non-empty\n".as_ptr()));
    let comp_ref = __comp;
    if __len > 1 {
        let top = *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<usize>(__first); // create a hole at __first
        let mut hole = __floyd_sift_down_d046(__first, comp_ref, __len);
        __last = __last.sub(1);
        if hole == __last {
            *hole = top;
        } else {
            *hole = *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<usize>(__last);
            hole = hole.add(1);
            *__last = top;
            __sift_up_90b1(__first, hole, comp_ref, rt::ptr_diff(hole, __first));
        }
    }
}

#[inline]
pub unsafe fn __pop_heap_6386(
    __first: UnalignedSlot<u16>,
    mut __last: UnalignedSlot<u16>,
    __comp: *mut Option<unsafe fn(u16, u16) -> bool>,
    __len: i32,
) {
    // Calling `pop_heap` on an empty range is undefined behavior, but in practice it will be a no-op.
    rt::check!(__len > 0, __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"pop_heap.h:40: libc++ Hardening assertion __len > 0 failed: The heap given to pop_heap must be non-empty\n".as_ptr()));
    let comp_ref = __comp;
    if __len > 1 {
        let top = _IterOps__ClassicAlgPolicy::__iter_move_129::<u16>(__first).to_u16(); // create a hole at __first
        let mut hole = __floyd_sift_down_9934(__first, comp_ref, __len);
        SlotBase_UnalignedSlot_u16_u16_1::op_dec::<{ SlotBase_UnalignedSlot_u16_u16_1::internal_kSlotDataSize_3cf2c }>(
            &raw mut __last as *mut SlotBase_UnalignedSlot_u16_u16_1,
        );
        if hole.base.op_eq(__last.base) {
            UnalignedSlot_Reference::<u16>::op_assign(&mut hole.op_deref(), top);
        } else {
            UnalignedSlot_Reference::<u16>::op_assign_Reference_ref(
                &mut hole.op_deref(),
                _IterOps__ClassicAlgPolicy::__iter_move_129::<u16>(__last),
            );
            SlotBase_UnalignedSlot_u16_u16_1::op_inc::<
                { SlotBase_UnalignedSlot_u16_u16_1::internal_kSlotDataSize_3cf2c },
            >(&raw mut hole as *mut SlotBase_UnalignedSlot_u16_u16_1);
            UnalignedSlot_Reference::<u16>::op_assign(&mut __last.op_deref(), top);
            __sift_up_0580(__first, hole, comp_ref, internal_op_sub_T_T_db621::<u16>(hole, __first));
        }
    }
}

#[inline]
pub unsafe fn __pop_heap_3099(
    __first: *mut *const CompilationDependency,
    mut __last: *mut *const CompilationDependency,
    __comp: *mut __Cr___less_9257e,
    __len: isize,
) {
    // Calling `pop_heap` on an empty range is undefined behavior, but in practice it will be a no-op.
    rt::check!(__len > 0, __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"pop_heap.h:40: libc++ Hardening assertion __len > 0 failed: The heap given to pop_heap must be non-empty\n".as_ptr()));
    let comp_ref = __comp;
    if __len > 1 {
        let top = *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<*const CompilationDependency>(__first); // create a hole at __first
        let mut hole = __floyd_sift_down_975e(__first, comp_ref, __len);
        __last = __last.sub(1);
        if hole == __last {
            *hole = top;
        } else {
            *hole = *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<*const CompilationDependency>(__last);
            hole = hole.add(1);
            *__last = top;
            __sift_up_2d17(__first, hole, comp_ref, rt::ptr_diff(hole, __first));
        }
    }
}

#[inline]
pub unsafe fn __pop_heap_fcc5(
    __first: *mut pair<usize, usize>,
    mut __last: *mut pair<usize, usize>,
    __comp: *mut __Cr___less_9257e,
    __len: isize,
) {
    // Calling `pop_heap` on an empty range is undefined behavior, but in practice it will be a no-op.
    rt::check!(__len > 0, __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"pop_heap.h:40: libc++ Hardening assertion __len > 0 failed: The heap given to pop_heap must be non-empty\n".as_ptr()));
    let comp_ref = __comp;
    if __len > 1 {
        let mut top = *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<pair<usize, usize>>(__first); // create a hole at __first
        let mut hole = __floyd_sift_down_14b3(__first, comp_ref, __len);
        __last = __last.sub(1);
        if hole == __last {
            pair::<usize, usize>::__Cr_op_assign_T_a1b69(hole, &raw mut top);
        } else {
            pair::<usize, usize>::__Cr_op_assign_T_a1b69(
                hole,
                _IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<pair<usize, usize>>(__last),
            );
            hole = hole.add(1);
            pair::<usize, usize>::__Cr_op_assign_T_a1b69(__last, &raw mut top);
            __sift_up_25ca(__first, hole, comp_ref, rt::ptr_diff(hole, __first));
        }
    }
}

#[inline]
pub unsafe fn __pop_heap_4fbb(
    __first: *mut basic_string<i8>,
    mut __last: *mut basic_string<i8>,
    __comp: *mut __Cr___less_9257e,
    __len: isize,
) {
    // Calling `pop_heap` on an empty range is undefined behavior, but in practice it will be a no-op.
    rt::check!(__len > 0, __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"pop_heap.h:40: libc++ Hardening assertion __len > 0 failed: The heap given to pop_heap must be non-empty\n".as_ptr()));
    let comp_ref = __comp;
    if __len > 1 {
        rt::local!(top, basic_string<i8>);
        <basic_string<i8>>::__Cr_ctor_string_ref_c350e(
            top,
            _IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<basic_string<i8>>(__first),
        );
        let _top = rt::guard(top); // create a hole at __first
        let mut hole = __floyd_sift_down_f0c5(__first, comp_ref, __len);
        __last = __last.sub(1);
        if hole == __last {
            <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(hole, top);
        } else {
            <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(
                hole,
                _IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<basic_string<i8>>(__last),
            );
            hole = hole.add(1);
            <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(__last, top);
            __sift_up_12f4(__first, hole, comp_ref, rt::ptr_diff(hole, __first));
        }
    }
}

#[inline]
pub unsafe fn __pop_heap_1aca(
    __first: *mut SharedFunctionInfoAndCount,
    mut __last: *mut SharedFunctionInfoAndCount,
    __comp: *mut __Cr___less_9257e,
    __len: isize,
) {
    // Calling `pop_heap` on an empty range is undefined behavior, but in practice it will be a no-op.
    rt::check!(__len > 0, __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"pop_heap.h:40: libc++ Hardening assertion __len > 0 failed: The heap given to pop_heap must be non-empty\n".as_ptr()));
    let comp_ref = __comp;
    if __len > 1 {
        let mut top = *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<SharedFunctionInfoAndCount>(__first); // create a hole at __first
        let mut hole = __floyd_sift_down_e4da(__first, comp_ref, __len);
        __last = __last.sub(1);
        if hole == __last {
            SharedFunctionInfoAndCount::op_assign(hole, &raw mut top);
        } else {
            SharedFunctionInfoAndCount::op_assign(
                hole,
                _IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<SharedFunctionInfoAndCount>(__last),
            );
            hole = hole.add(1);
            SharedFunctionInfoAndCount::op_assign(__last, &raw mut top);
            __sift_up_667a(__first, hole, comp_ref, rt::ptr_diff(hole, __first));
        }
    }
}

#[inline]
pub unsafe fn __pop_heap_e155(
    __first: UnalignedSlot<f64>,
    mut __last: UnalignedSlot<f64>,
    __comp: *mut __Cr___less_9257e,
    __len: i32,
) {
    // Calling `pop_heap` on an empty range is undefined behavior, but in practice it will be a no-op.
    rt::check!(__len > 0, __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"pop_heap.h:40: libc++ Hardening assertion __len > 0 failed: The heap given to pop_heap must be non-empty\n".as_ptr()));
    let comp_ref = __comp;
    if __len > 1 {
        let top = _IterOps__ClassicAlgPolicy::__iter_move_129::<f64>(__first).to_f64(); // create a hole at __first
        let mut hole = __floyd_sift_down_a108(__first, comp_ref, __len);
        SlotBase_UnalignedSlot_f64_f64_1::op_dec::<{ SlotBase_UnalignedSlot_f64_f64_1::internal_kSlotDataSize_ae627 }>(
            &raw mut __last as *mut SlotBase_UnalignedSlot_f64_f64_1,
        );
        if hole.base.op_eq(__last.base) {
            UnalignedSlot_Reference::<f64>::op_assign(&mut hole.op_deref(), top);
        } else {
            UnalignedSlot_Reference::<f64>::op_assign_Reference_ref(
                &mut hole.op_deref(),
                _IterOps__ClassicAlgPolicy::__iter_move_129::<f64>(__last),
            );
            SlotBase_UnalignedSlot_f64_f64_1::op_inc::<
                { SlotBase_UnalignedSlot_f64_f64_1::internal_kSlotDataSize_ae627 },
            >(&raw mut hole as *mut SlotBase_UnalignedSlot_f64_f64_1);
            UnalignedSlot_Reference::<f64>::op_assign(&mut __last.op_deref(), top);
            __sift_up_5e17(__first, hole, comp_ref, internal_op_sub_T_T_db621::<f64>(hole, __first));
        }
    }
}

#[inline]
pub unsafe fn __pop_heap_32d4(
    __first: UnalignedSlot<f32>,
    mut __last: UnalignedSlot<f32>,
    __comp: *mut __Cr___less_9257e,
    __len: i32,
) {
    // Calling `pop_heap` on an empty range is undefined behavior, but in practice it will be a no-op.
    rt::check!(__len > 0, __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"pop_heap.h:40: libc++ Hardening assertion __len > 0 failed: The heap given to pop_heap must be non-empty\n".as_ptr()));
    let comp_ref = __comp;
    if __len > 1 {
        let top = _IterOps__ClassicAlgPolicy::__iter_move_129::<f32>(__first).to_f32(); // create a hole at __first
        let mut hole = __floyd_sift_down_2f16(__first, comp_ref, __len);
        SlotBase_UnalignedSlot_f32_f32_1::op_dec::<{ SlotBase_UnalignedSlot_f32_f32_1::internal_kSlotDataSize_f0f00 }>(
            &raw mut __last as *mut SlotBase_UnalignedSlot_f32_f32_1,
        );
        if hole.base.op_eq(__last.base) {
            UnalignedSlot_Reference::<f32>::op_assign(&mut hole.op_deref(), top);
        } else {
            UnalignedSlot_Reference::<f32>::op_assign_Reference_ref(
                &mut hole.op_deref(),
                _IterOps__ClassicAlgPolicy::__iter_move_129::<f32>(__last),
            );
            SlotBase_UnalignedSlot_f32_f32_1::op_inc::<
                { SlotBase_UnalignedSlot_f32_f32_1::internal_kSlotDataSize_f0f00 },
            >(&raw mut hole as *mut SlotBase_UnalignedSlot_f32_f32_1);
            UnalignedSlot_Reference::<f32>::op_assign(&mut __last.op_deref(), top);
            __sift_up_fdb7(__first, hole, comp_ref, internal_op_sub_T_T_db621::<f32>(hole, __first));
        }
    }
}

#[inline]
pub unsafe fn __pop_heap_b9c7(
    __first: UnalignedSlot<i32>,
    mut __last: UnalignedSlot<i32>,
    __comp: *mut __Cr___less_9257e,
    __len: i32,
) {
    // Calling `pop_heap` on an empty range is undefined behavior, but in practice it will be a no-op.
    rt::check!(__len > 0, __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"pop_heap.h:40: libc++ Hardening assertion __len > 0 failed: The heap given to pop_heap must be non-empty\n".as_ptr()));
    let comp_ref = __comp;
    if __len > 1 {
        let top = _IterOps__ClassicAlgPolicy::__iter_move_129::<i32>(__first).to_i32(); // create a hole at __first
        let mut hole = __floyd_sift_down_bef2(__first, comp_ref, __len);
        SlotBase_UnalignedSlot_i32_i32_1::op_dec::<{ SlotBase_UnalignedSlot_i32_i32_1::internal_kSlotDataSize_7e47e }>(
            &raw mut __last as *mut SlotBase_UnalignedSlot_i32_i32_1,
        );
        if hole.base.op_eq(__last.base) {
            UnalignedSlot_Reference::<i32>::op_assign(&mut hole.op_deref(), top);
        } else {
            UnalignedSlot_Reference::<i32>::op_assign_Reference_ref(
                &mut hole.op_deref(),
                _IterOps__ClassicAlgPolicy::__iter_move_129::<i32>(__last),
            );
            SlotBase_UnalignedSlot_i32_i32_1::op_inc::<
                { SlotBase_UnalignedSlot_i32_i32_1::internal_kSlotDataSize_7e47e },
            >(&raw mut hole as *mut SlotBase_UnalignedSlot_i32_i32_1);
            UnalignedSlot_Reference::<i32>::op_assign(&mut __last.op_deref(), top);
            __sift_up_a7b1(__first, hole, comp_ref, internal_op_sub_T_T_db621::<i32>(hole, __first));
        }
    }
}

#[inline]
pub unsafe fn __pop_heap_62f7(
    __first: UnalignedSlot<isize>,
    mut __last: UnalignedSlot<isize>,
    __comp: *mut __Cr___less_9257e,
    __len: i32,
) {
    // Calling `pop_heap` on an empty range is undefined behavior, but in practice it will be a no-op.
    rt::check!(__len > 0, __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"pop_heap.h:40: libc++ Hardening assertion __len > 0 failed: The heap given to pop_heap must be non-empty\n".as_ptr()));
    let comp_ref = __comp;
    if __len > 1 {
        let top = _IterOps__ClassicAlgPolicy::__iter_move_129::<isize>(__first).to_isize(); // create a hole at __first
        let mut hole = __floyd_sift_down_9f32(__first, comp_ref, __len);
        SlotBase_UnalignedSlot_isize_isize_1::op_dec::<
            { SlotBase_UnalignedSlot_isize_isize_1::internal_kSlotDataSize_5a2a7 },
        >(&raw mut __last as *mut SlotBase_UnalignedSlot_isize_isize_1);
        if hole.base.op_eq(__last.base) {
            UnalignedSlot_Reference::<isize>::op_assign(&mut hole.op_deref(), top);
        } else {
            UnalignedSlot_Reference::<isize>::op_assign_Reference_ref(
                &mut hole.op_deref(),
                _IterOps__ClassicAlgPolicy::__iter_move_129::<isize>(__last),
            );
            SlotBase_UnalignedSlot_isize_isize_1::op_inc::<
                { SlotBase_UnalignedSlot_isize_isize_1::internal_kSlotDataSize_5a2a7 },
            >(&raw mut hole as *mut SlotBase_UnalignedSlot_isize_isize_1);
            UnalignedSlot_Reference::<isize>::op_assign(&mut __last.op_deref(), top);
            __sift_up_b4d3(__first, hole, comp_ref, internal_op_sub_T_T_db621::<isize>(hole, __first));
        }
    }
}

#[inline]
pub unsafe fn __pop_heap_694f(
    __first: UnalignedSlot<i16>,
    mut __last: UnalignedSlot<i16>,
    __comp: *mut __Cr___less_9257e,
    __len: i32,
) {
    // Calling `pop_heap` on an empty range is undefined behavior, but in practice it will be a no-op.
    rt::check!(__len > 0, __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"pop_heap.h:40: libc++ Hardening assertion __len > 0 failed: The heap given to pop_heap must be non-empty\n".as_ptr()));
    let comp_ref = __comp;
    if __len > 1 {
        let top = _IterOps__ClassicAlgPolicy::__iter_move_129::<i16>(__first).to_i16(); // create a hole at __first
        let mut hole = __floyd_sift_down_f48b(__first, comp_ref, __len);
        SlotBase_UnalignedSlot_i16_i16_1::op_dec::<{ SlotBase_UnalignedSlot_i16_i16_1::internal_kSlotDataSize_76c95 }>(
            &raw mut __last as *mut SlotBase_UnalignedSlot_i16_i16_1,
        );
        if hole.base.op_eq(__last.base) {
            UnalignedSlot_Reference::<i16>::op_assign(&mut hole.op_deref(), top);
        } else {
            UnalignedSlot_Reference::<i16>::op_assign_Reference_ref(
                &mut hole.op_deref(),
                _IterOps__ClassicAlgPolicy::__iter_move_129::<i16>(__last),
            );
            SlotBase_UnalignedSlot_i16_i16_1::op_inc::<
                { SlotBase_UnalignedSlot_i16_i16_1::internal_kSlotDataSize_76c95 },
            >(&raw mut hole as *mut SlotBase_UnalignedSlot_i16_i16_1);
            UnalignedSlot_Reference::<i16>::op_assign(&mut __last.op_deref(), top);
            __sift_up_ae17(__first, hole, comp_ref, internal_op_sub_T_T_db621::<i16>(hole, __first));
        }
    }
}

#[inline]
pub unsafe fn __pop_heap_010f(
    __first: UnalignedSlot<i8>,
    mut __last: UnalignedSlot<i8>,
    __comp: *mut __Cr___less_9257e,
    __len: i32,
) {
    // Calling `pop_heap` on an empty range is undefined behavior, but in practice it will be a no-op.
    rt::check!(__len > 0, __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"pop_heap.h:40: libc++ Hardening assertion __len > 0 failed: The heap given to pop_heap must be non-empty\n".as_ptr()));
    let comp_ref = __comp;
    if __len > 1 {
        let top = _IterOps__ClassicAlgPolicy::__iter_move_129::<i8>(__first).to_i8(); // create a hole at __first
        let mut hole = __floyd_sift_down_07e1(__first, comp_ref, __len);
        SlotBase_UnalignedSlot_i8_i8_1::op_dec::<{ SlotBase_UnalignedSlot_i8_i8_1::internal_kSlotDataSize_3de14 }>(
            &raw mut __last as *mut SlotBase_UnalignedSlot_i8_i8_1,
        );
        if hole.base.op_eq(__last.base) {
            UnalignedSlot_Reference::<i8>::op_assign(&mut hole.op_deref(), top);
        } else {
            UnalignedSlot_Reference::<i8>::op_assign_Reference_ref(
                &mut hole.op_deref(),
                _IterOps__ClassicAlgPolicy::__iter_move_129::<i8>(__last),
            );
            SlotBase_UnalignedSlot_i8_i8_1::op_inc::<{ SlotBase_UnalignedSlot_i8_i8_1::internal_kSlotDataSize_3de14 }>(
                &raw mut hole as *mut SlotBase_UnalignedSlot_i8_i8_1,
            );
            UnalignedSlot_Reference::<i8>::op_assign(&mut __last.op_deref(), top);
            __sift_up_a5db(__first, hole, comp_ref, internal_op_sub_T_T_030b3::<i8>(hole, __first));
        }
    }
}

#[inline]
pub unsafe fn __pop_heap_b06e(
    __first: UnalignedSlot<u8>,
    mut __last: UnalignedSlot<u8>,
    __comp: *mut __Cr___less_9257e,
    __len: i32,
) {
    // Calling `pop_heap` on an empty range is undefined behavior, but in practice it will be a no-op.
    rt::check!(__len > 0, __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"pop_heap.h:40: libc++ Hardening assertion __len > 0 failed: The heap given to pop_heap must be non-empty\n".as_ptr()));
    let comp_ref = __comp;
    if __len > 1 {
        let top = _IterOps__ClassicAlgPolicy::__iter_move_129::<u8>(__first).to_u8(); // create a hole at __first
        let mut hole = __floyd_sift_down_5ca5(__first, comp_ref, __len);
        SlotBase_UnalignedSlot_u8_u8_1::op_dec::<{ SlotBase_UnalignedSlot_u8_u8_1::internal_kSlotDataSize_c4851 }>(
            &raw mut __last as *mut SlotBase_UnalignedSlot_u8_u8_1,
        );
        if hole.base.op_eq(__last.base) {
            UnalignedSlot_Reference::<u8>::op_assign(&mut hole.op_deref(), top);
        } else {
            UnalignedSlot_Reference::<u8>::op_assign_Reference_ref(
                &mut hole.op_deref(),
                _IterOps__ClassicAlgPolicy::__iter_move_129::<u8>(__last),
            );
            SlotBase_UnalignedSlot_u8_u8_1::op_inc::<{ SlotBase_UnalignedSlot_u8_u8_1::internal_kSlotDataSize_c4851 }>(
                &raw mut hole as *mut SlotBase_UnalignedSlot_u8_u8_1,
            );
            UnalignedSlot_Reference::<u8>::op_assign(&mut __last.op_deref(), top);
            __sift_up_2166(__first, hole, comp_ref, internal_op_sub_T_T_030b3::<u8>(hole, __first));
        }
    }
}

#[inline]
pub unsafe fn __pop_heap_c67d(
    __first: UnalignedSlot<u32>,
    mut __last: UnalignedSlot<u32>,
    __comp: *mut __Cr___less_9257e,
    __len: i32,
) {
    // Calling `pop_heap` on an empty range is undefined behavior, but in practice it will be a no-op.
    rt::check!(__len > 0, __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"pop_heap.h:40: libc++ Hardening assertion __len > 0 failed: The heap given to pop_heap must be non-empty\n".as_ptr()));
    let comp_ref = __comp;
    if __len > 1 {
        let top = _IterOps__ClassicAlgPolicy::__iter_move_129::<u32>(__first).to_u32(); // create a hole at __first
        let mut hole = __floyd_sift_down_a7d3(__first, comp_ref, __len);
        SlotBase_UnalignedSlot_u32_u32_1::op_dec::<{ internal_kSlotDataSize_4d82c }>(
            &raw mut __last as *mut SlotBase_UnalignedSlot_u32_u32_1,
        );
        if hole.base.op_eq(__last.base) {
            UnalignedSlot_Reference::<u32>::op_assign(&mut hole.op_deref(), top);
        } else {
            UnalignedSlot_Reference::<u32>::op_assign_Reference_ref(
                &mut hole.op_deref(),
                _IterOps__ClassicAlgPolicy::__iter_move_129::<u32>(__last),
            );
            SlotBase_UnalignedSlot_u32_u32_1::op_inc::<{ internal_kSlotDataSize_4d82c }>(
                &raw mut hole as *mut SlotBase_UnalignedSlot_u32_u32_1,
            );
            UnalignedSlot_Reference::<u32>::op_assign(&mut __last.op_deref(), top);
            __sift_up_dd50(__first, hole, comp_ref, internal_op_sub_T_T_db621::<u32>(hole, __first));
        }
    }
}

#[inline]
pub unsafe fn __pop_heap_d156(
    __first: UnalignedSlot<usize>,
    mut __last: UnalignedSlot<usize>,
    __comp: *mut __Cr___less_9257e,
    __len: i32,
) {
    // Calling `pop_heap` on an empty range is undefined behavior, but in practice it will be a no-op.
    rt::check!(__len > 0, __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"pop_heap.h:40: libc++ Hardening assertion __len > 0 failed: The heap given to pop_heap must be non-empty\n".as_ptr()));
    let comp_ref = __comp;
    if __len > 1 {
        let top = _IterOps__ClassicAlgPolicy::__iter_move_129::<usize>(__first).to_usize(); // create a hole at __first
        let mut hole = __floyd_sift_down_1644(__first, comp_ref, __len);
        SlotBase_UnalignedSlot_usize_usize_1::op_dec::<{ internal_kSlotDataSize_e5c4a }>(
            &raw mut __last as *mut SlotBase_UnalignedSlot_usize_usize_1,
        );
        if hole.base.op_eq(__last.base) {
            UnalignedSlot_Reference::<usize>::op_assign(&mut hole.op_deref(), top);
        } else {
            UnalignedSlot_Reference::<usize>::op_assign_Reference_ref(
                &mut hole.op_deref(),
                _IterOps__ClassicAlgPolicy::__iter_move_129::<usize>(__last),
            );
            SlotBase_UnalignedSlot_usize_usize_1::op_inc::<{ internal_kSlotDataSize_e5c4a }>(
                &raw mut hole as *mut SlotBase_UnalignedSlot_usize_usize_1,
            );
            UnalignedSlot_Reference::<usize>::op_assign(&mut __last.op_deref(), top);
            __sift_up_727c(__first, hole, comp_ref, internal_op_sub_T_T_db621::<usize>(hole, __first));
        }
    }
}

#[inline]
pub unsafe fn __pop_heap_f6da(
    __first: UnalignedSlot<u16>,
    mut __last: UnalignedSlot<u16>,
    __comp: *mut __Cr___less_9257e,
    __len: i32,
) {
    // Calling `pop_heap` on an empty range is undefined behavior, but in practice it will be a no-op.
    rt::check!(__len > 0, __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"pop_heap.h:40: libc++ Hardening assertion __len > 0 failed: The heap given to pop_heap must be non-empty\n".as_ptr()));
    let comp_ref = __comp;
    if __len > 1 {
        let top = _IterOps__ClassicAlgPolicy::__iter_move_129::<u16>(__first).to_u16(); // create a hole at __first
        let mut hole = __floyd_sift_down_6cde(__first, comp_ref, __len);
        SlotBase_UnalignedSlot_u16_u16_1::op_dec::<{ SlotBase_UnalignedSlot_u16_u16_1::internal_kSlotDataSize_3cf2c }>(
            &raw mut __last as *mut SlotBase_UnalignedSlot_u16_u16_1,
        );
        if hole.base.op_eq(__last.base) {
            UnalignedSlot_Reference::<u16>::op_assign(&mut hole.op_deref(), top);
        } else {
            UnalignedSlot_Reference::<u16>::op_assign_Reference_ref(
                &mut hole.op_deref(),
                _IterOps__ClassicAlgPolicy::__iter_move_129::<u16>(__last),
            );
            SlotBase_UnalignedSlot_u16_u16_1::op_inc::<
                { SlotBase_UnalignedSlot_u16_u16_1::internal_kSlotDataSize_3cf2c },
            >(&raw mut hole as *mut SlotBase_UnalignedSlot_u16_u16_1);
            UnalignedSlot_Reference::<u16>::op_assign(&mut __last.op_deref(), top);
            __sift_up_0144(__first, hole, comp_ref, internal_op_sub_T_T_db621::<u16>(hole, __first));
        }
    }
}

#[inline]
pub unsafe fn __pop_heap_f1d7(
    __first: *mut *mut ObjectData,
    mut __last: *mut *mut ObjectData,
    __comp: *mut __Cr___less_9257e,
    __len: isize,
) {
    // Calling `pop_heap` on an empty range is undefined behavior, but in practice it will be a no-op.
    rt::check!(__len > 0, __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"pop_heap.h:40: libc++ Hardening assertion __len > 0 failed: The heap given to pop_heap must be non-empty\n".as_ptr()));
    let comp_ref = __comp;
    if __len > 1 {
        let top = *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<*mut ObjectData>(__first); // create a hole at __first
        let mut hole = __floyd_sift_down_48bf(__first, comp_ref, __len);
        __last = __last.sub(1);
        if hole == __last {
            *hole = top;
        } else {
            *hole = *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<*mut ObjectData>(__last);
            hole = hole.add(1);
            *__last = top;
            __sift_up_1903(__first, hole, comp_ref, rt::ptr_diff(hole, __first));
        }
    }
}

#[inline]
pub unsafe fn __pop_heap_3b94(
    __first: __wrap_iter<*mut CompilationUnitQueues_BigUnit>,
    mut __last: __wrap_iter<*mut CompilationUnitQueues_BigUnit>,
    __comp: *mut __Cr_less_755af<CompilationUnitQueues_BigUnit>,
    __len: isize,
) {
    // Calling `pop_heap` on an empty range is undefined behavior, but in practice it will be a no-op.
    rt::check!(__len > 0, __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"pop_heap.h:40: libc++ Hardening assertion __len > 0 failed: The heap given to pop_heap must be non-empty\n".as_ptr()));
    let comp_ref = __comp;
    if __len > 1 {
        let top = *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_d367d::<CompilationUnitQueues_BigUnit>(__first); // create a hole at __first
        let mut hole = __floyd_sift_down_82b9(__first, comp_ref, __len);
        __wrap_iter::<*mut CompilationUnitQueues_BigUnit>::__Cr_op_dec_62b7f(&raw mut __last);
        if __Cr_op_eq_T_T_bc68b::<CompilationUnitQueues_BigUnit>(hole, __last) {
            *hole.op_deref() = top;
        } else {
            *hole.op_deref() =
                *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_d367d::<CompilationUnitQueues_BigUnit>(__last);
            __wrap_iter::<*mut CompilationUnitQueues_BigUnit>::__Cr_op_inc_0be8d(&raw mut hole);
            *__last.op_deref() = top;
            __sift_up_3d23(
                __first,
                hole,
                comp_ref,
                __Cr_op_sub_T_T_218_cf9af::<CompilationUnitQueues_BigUnit>(hole, __first),
            );
        }
    }
}

#[inline]
pub unsafe fn __pop_heap_6861(
    __first: __wrap_iter<*mut CompilationUnitQueues_NonblockingPriorityUnit>,
    mut __last: __wrap_iter<*mut CompilationUnitQueues_NonblockingPriorityUnit>,
    __comp: *mut __Cr_less_755af<CompilationUnitQueues_NonblockingPriorityUnit>,
    __len: isize,
) {
    // Calling `pop_heap` on an empty range is undefined behavior, but in practice it will be a no-op.
    rt::check!(__len > 0, __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"pop_heap.h:40: libc++ Hardening assertion __len > 0 failed: The heap given to pop_heap must be non-empty\n".as_ptr()));
    let comp_ref = __comp;
    if __len > 1 {
        let top = *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_d367d::<
            CompilationUnitQueues_NonblockingPriorityUnit,
        >(__first); // create a hole at __first
        let mut hole = __floyd_sift_down_ba66(__first, comp_ref, __len);
        __wrap_iter::<*mut CompilationUnitQueues_NonblockingPriorityUnit>::__Cr_op_dec_62b7f(&raw mut __last);
        if __Cr_op_eq_T_T_bc68b::<CompilationUnitQueues_NonblockingPriorityUnit>(hole, __last) {
            *hole.op_deref() = top;
        } else {
            *hole.op_deref() = *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_d367d::<
                CompilationUnitQueues_NonblockingPriorityUnit,
            >(__last);
            __wrap_iter::<*mut CompilationUnitQueues_NonblockingPriorityUnit>::__Cr_op_inc_0be8d(&raw mut hole);
            *__last.op_deref() = top;
            __sift_up_1c49(
                __first,
                hole,
                comp_ref,
                __Cr_op_sub_T_T_218_cf9af::<CompilationUnitQueues_NonblockingPriorityUnit>(hole, __first),
            );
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
    // Calling `pop_heap` on an empty range is undefined behavior, but in practice it will be a no-op.
    rt::check!(__len > 0, __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"pop_heap.h:40: libc++ Hardening assertion __len > 0 failed: The heap given to pop_heap must be non-empty\n".as_ptr()));
    let comp_ref = __comp;
    if __len > 1 {
        let top = *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<*mut Capture>(__first); // create a hole at __first
        let mut hole = __floyd_sift_down_eef9(__first, comp_ref, __len);
        __last = __last.sub(1);
        if hole == __last {
            *hole = top;
        } else {
            *hole = *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<*mut Capture>(__last);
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
    __comp: *mut EnumIndexComparator<GlobalDictionary>,
    __len: i32,
) {
    // Calling `pop_heap` on an empty range is undefined behavior, but in practice it will be a no-op.
    rt::check!(__len > 0, __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"pop_heap.h:40: libc++ Hardening assertion __len > 0 failed: The heap given to pop_heap must be non-empty\n".as_ptr()));
    let comp_ref = __comp;
    if __len > 1 {
        let top = _IterOps__ClassicAlgPolicy::__iter_move_AtomicSlot_ref(__first).to_u32(); // create a hole at __first
        let mut hole = __floyd_sift_down_2467(__first, comp_ref, __len);
        SlotBase_AtomicSlot_u32_4::op_dec::<{ internal_kSlotDataSize_4d82c }>(
            &raw mut __last as *mut SlotBase_AtomicSlot_u32_4,
        );
        if hole.base.op_eq(__last.base) {
            AtomicSlot_Reference::op_assign(&mut hole.op_deref(), top);
        } else {
            AtomicSlot_Reference::op_assign_Reference_ref(
                &mut hole.op_deref(),
                _IterOps__ClassicAlgPolicy::__iter_move_AtomicSlot_ref(__last),
            );
            SlotBase_AtomicSlot_u32_4::op_inc::<{ internal_kSlotDataSize_4d82c }>(
                &raw mut hole as *mut SlotBase_AtomicSlot_u32_4,
            );
            AtomicSlot_Reference::op_assign(&mut __last.op_deref(), top);
            __sift_up_1841(__first, hole, comp_ref, op_sub(hole, __first));
        }
    }
}

#[inline]
pub unsafe fn __pop_heap_cbf4(
    __first: AtomicSlot,
    mut __last: AtomicSlot,
    __comp: *mut EnumIndexComparator<NameDictionary>,
    __len: i32,
) {
    // Calling `pop_heap` on an empty range is undefined behavior, but in practice it will be a no-op.
    rt::check!(__len > 0, __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"pop_heap.h:40: libc++ Hardening assertion __len > 0 failed: The heap given to pop_heap must be non-empty\n".as_ptr()));
    let comp_ref = __comp;
    if __len > 1 {
        let top = _IterOps__ClassicAlgPolicy::__iter_move_AtomicSlot_ref(__first).to_u32(); // create a hole at __first
        let mut hole = __floyd_sift_down_c0cc(__first, comp_ref, __len);
        SlotBase_AtomicSlot_u32_4::op_dec::<{ internal_kSlotDataSize_4d82c }>(
            &raw mut __last as *mut SlotBase_AtomicSlot_u32_4,
        );
        if hole.base.op_eq(__last.base) {
            AtomicSlot_Reference::op_assign(&mut hole.op_deref(), top);
        } else {
            AtomicSlot_Reference::op_assign_Reference_ref(
                &mut hole.op_deref(),
                _IterOps__ClassicAlgPolicy::__iter_move_AtomicSlot_ref(__last),
            );
            SlotBase_AtomicSlot_u32_4::op_inc::<{ internal_kSlotDataSize_4d82c }>(
                &raw mut hole as *mut SlotBase_AtomicSlot_u32_4,
            );
            AtomicSlot_Reference::op_assign(&mut __last.op_deref(), top);
            __sift_up_b73d(__first, hole, comp_ref, op_sub(hole, __first));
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
    // Calling `pop_heap` on an empty range is undefined behavior, but in practice it will be a no-op.
    rt::check!(__len > 0, __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"pop_heap.h:40: libc++ Hardening assertion __len > 0 failed: The heap given to pop_heap must be non-empty\n".as_ptr()));
    let comp_ref = __comp;
    if __len > 1 {
        let top = *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<*mut LiveRange>(__first); // create a hole at __first
        let mut hole = __floyd_sift_down_8d81(__first, comp_ref, __len);
        __last = __last.sub(1);
        if hole == __last {
            *hole = top;
        } else {
            *hole = *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<*mut LiveRange>(__last);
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
    // Calling `pop_heap` on an empty range is undefined behavior, but in practice it will be a no-op.
    rt::check!(__len > 0, __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"pop_heap.h:40: libc++ Hardening assertion __len > 0 failed: The heap given to pop_heap must be non-empty\n".as_ptr()));
    let comp_ref = __comp;
    if __len > 1 {
        let top = *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<*mut TopLevelLiveRange>(__first); // create a hole at __first
        let mut hole = __floyd_sift_down_a1c0(__first, comp_ref, __len);
        __last = __last.sub(1);
        if hole == __last {
            *hole = top;
        } else {
            *hole = *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<*mut TopLevelLiveRange>(__last);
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
    // Calling `pop_heap` on an empty range is undefined behavior, but in practice it will be a no-op.
    rt::check!(__len > 0, __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"pop_heap.h:40: libc++ Hardening assertion __len > 0 failed: The heap given to pop_heap must be non-empty\n".as_ptr()));
    let comp_ref = __comp;
    if __len > 1 {
        let top = *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<*mut MaglevCallSiteInfo>(__first); // create a hole at __first
        let mut hole = __floyd_sift_down_5daf(__first, comp_ref, __len);
        __last = __last.sub(1);
        if hole == __last {
            *hole = top;
        } else {
            *hole = *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<*mut MaglevCallSiteInfo>(__last);
            hole = hole.add(1);
            *__last = top;
            __sift_up_ddb5(__first, hole, comp_ref, rt::ptr_diff(hole, __first));
        }
    }
}

#[inline]
pub unsafe fn __pop_heap_1811(
    __first: __wrap_iter<*mut *mut InliningTree>,
    mut __last: __wrap_iter<*mut *mut InliningTree>,
    __comp: *mut TreeNodeOrdering,
    __len: isize,
) {
    // Calling `pop_heap` on an empty range is undefined behavior, but in practice it will be a no-op.
    rt::check!(__len > 0, __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"pop_heap.h:40: libc++ Hardening assertion __len > 0 failed: The heap given to pop_heap must be non-empty\n".as_ptr()));
    let comp_ref = __comp;
    if __len > 1 {
        let top = *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_d367d::<*mut InliningTree>(__first); // create a hole at __first
        let mut hole = __floyd_sift_down_fcc9(__first, comp_ref, __len);
        __wrap_iter::<*mut *mut InliningTree>::__Cr_op_dec_62b7f(&raw mut __last);
        if __Cr_op_eq_T_T_bc68b::<*mut InliningTree>(hole, __last) {
            *hole.op_deref() = top;
        } else {
            *hole.op_deref() = *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_d367d::<*mut InliningTree>(__last);
            __wrap_iter::<*mut *mut InliningTree>::__Cr_op_inc_0be8d(&raw mut hole);
            *__last.op_deref() = top;
            __sift_up_cfcb(__first, hole, comp_ref, __Cr_op_sub_T_T_218_cf9af::<*mut InliningTree>(hole, __first));
        }
    }
}

#[inline]
pub unsafe fn __pop_heap_e7c7(
    __first: __wrap_iter<*mut DefaultForegroundTaskRunner_DelayedEntry>,
    mut __last: __wrap_iter<*mut DefaultForegroundTaskRunner_DelayedEntry>,
    __comp: *mut DefaultForegroundTaskRunner_DelayedEntryCompare,
    __len: isize,
) {
    // Calling `pop_heap` on an empty range is undefined behavior, but in practice it will be a no-op.
    rt::check!(__len > 0, __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"pop_heap.h:40: libc++ Hardening assertion __len > 0 failed: The heap given to pop_heap must be non-empty\n".as_ptr()));
    let comp_ref = __comp;
    if __len > 1 {
        let mut top =
            DefaultForegroundTaskRunner_DelayedEntry::new(_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_d367d::<
                DefaultForegroundTaskRunner_DelayedEntry,
            >(__first)); // create a hole at __first
        let _top = rt::guard(&raw mut top);
        let mut hole = __floyd_sift_down_e855(__first, comp_ref, __len);
        __wrap_iter::<*mut DefaultForegroundTaskRunner_DelayedEntry>::__Cr_op_dec_62b7f(&raw mut __last);
        if __Cr_op_eq_T_T_bc68b::<DefaultForegroundTaskRunner_DelayedEntry>(hole, __last) {
            DefaultForegroundTaskRunner_DelayedEntry::op_assign(hole.op_deref(), &raw mut top);
        } else {
            DefaultForegroundTaskRunner_DelayedEntry::op_assign(
                hole.op_deref(),
                _IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_d367d::<DefaultForegroundTaskRunner_DelayedEntry>(
                    __last,
                ),
            );
            __wrap_iter::<*mut DefaultForegroundTaskRunner_DelayedEntry>::__Cr_op_inc_0be8d(&raw mut hole);
            DefaultForegroundTaskRunner_DelayedEntry::op_assign(__last.op_deref(), &raw mut top);
            __sift_up_d18e(
                __first,
                hole,
                comp_ref,
                __Cr_op_sub_T_T_218_cf9af::<DefaultForegroundTaskRunner_DelayedEntry>(hole, __first),
            );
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
    // Calling `pop_heap` on an empty range is undefined behavior, but in practice it will be a no-op.
    rt::check!(__len > 0, __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"pop_heap.h:40: libc++ Hardening assertion __len > 0 failed: The heap given to pop_heap must be non-empty\n".as_ptr()));
    let comp_ref = __comp;
    if __len > 1 {
        rt::local!(top, LoopInfo);
        LoopInfo::ctor(
            top,
            _IterOps__RangeAlgPolicy::__iter_move.__iter_move_call_T_const_73_eb93f::<LoopInfo>(__first),
        ); // create a hole at __first
        let mut hole = __floyd_sift_down__RangeAlgPolicy_1838(__first, comp_ref, __len);
        __last = __last.sub(1);
        if hole == __last {
            LoopInfo::op_assign(hole, top);
        } else {
            LoopInfo::op_assign(
                hole,
                _IterOps__RangeAlgPolicy::__iter_move.__iter_move_call_T_const_73_eb93f::<LoopInfo>(__last),
            );
            hole = hole.add(1);
            LoopInfo::op_assign(__last, top);
            __sift_up__RangeAlgPolicy_157e(__first, hole, comp_ref, rt::ptr_diff(hole, __first));
        }
    }
}

#[inline]
pub unsafe fn __pop_heap__RangeAlgPolicy_02f1(
    __first: *mut i32,
    mut __last: *mut i32,
    __comp: *mut greater<i32>,
    __len: isize,
) {
    // Calling `pop_heap` on an empty range is undefined behavior, but in practice it will be a no-op.
    rt::check!(__len > 0, __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"pop_heap.h:40: libc++ Hardening assertion __len > 0 failed: The heap given to pop_heap must be non-empty\n".as_ptr()));
    let comp_ref = __comp;
    if __len > 1 {
        let top = *_IterOps__RangeAlgPolicy::__iter_move.__iter_move_call_T_const_73_eb93f::<i32>(__first); // create a hole at __first
        let mut hole = __floyd_sift_down__RangeAlgPolicy_6078(__first, comp_ref, __len);
        __last = __last.sub(1);
        if hole == __last {
            *hole = top;
        } else {
            *hole = *_IterOps__RangeAlgPolicy::__iter_move.__iter_move_call_T_const_73_eb93f::<i32>(__last);
            hole = hole.add(1);
            *__last = top;
            __sift_up__RangeAlgPolicy_0c11(__first, hole, comp_ref, rt::ptr_diff(hole, __first));
        }
    }
}

#[inline]
pub unsafe fn pop_heap_c62c(
    __first: __wrap_iter<*mut CompilationUnitQueues_BigUnit>,
    __last: __wrap_iter<*mut CompilationUnitQueues_BigUnit>,
    mut __comp: __Cr_less_755af<CompilationUnitQueues_BigUnit>,
) {
    let len = __Cr_op_sub_T_T_218_cf9af::<CompilationUnitQueues_BigUnit>(__last, __first);
    __pop_heap_3b94(__first, __last, &raw mut __comp, len);
}

#[inline]
pub unsafe fn pop_heap_041c(
    __first: __wrap_iter<*mut CompilationUnitQueues_NonblockingPriorityUnit>,
    __last: __wrap_iter<*mut CompilationUnitQueues_NonblockingPriorityUnit>,
    mut __comp: __Cr_less_755af<CompilationUnitQueues_NonblockingPriorityUnit>,
) {
    let len = __Cr_op_sub_T_T_218_cf9af::<CompilationUnitQueues_NonblockingPriorityUnit>(__last, __first);
    __pop_heap_6861(__first, __last, &raw mut __comp, len);
}

#[inline]
pub unsafe fn pop_heap_10e9(
    __first: __wrap_iter<*mut *mut InliningTree>,
    __last: __wrap_iter<*mut *mut InliningTree>,
    mut __comp: TreeNodeOrdering,
) {
    let len = __Cr_op_sub_T_T_218_cf9af::<*mut InliningTree>(__last, __first);
    __pop_heap_1811(__first, __last, &raw mut __comp, len);
}

#[inline]
pub unsafe fn pop_heap_b76a(
    __first: __wrap_iter<*mut DefaultForegroundTaskRunner_DelayedEntry>,
    __last: __wrap_iter<*mut DefaultForegroundTaskRunner_DelayedEntry>,
    mut __comp: DefaultForegroundTaskRunner_DelayedEntryCompare,
) {
    let len = __Cr_op_sub_T_T_218_cf9af::<DefaultForegroundTaskRunner_DelayedEntry>(__last, __first);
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
