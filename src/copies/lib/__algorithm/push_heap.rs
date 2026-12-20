//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__algorithm/push_heap.h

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
use crate::src::copies::lib::__functional::operations::{greater_i32, less_BigUnit, less_NonblockingPriorityUnit};
use crate::src::copies::lib::__iterator::wrap_iter::{
    __wrap_iter_BigUnit_ptr, __wrap_iter_DelayedEntry_ptr, __wrap_iter_InliningTree_ptr_ptr,
    __wrap_iter_NonblockingPriorityUnit_ptr, __wrap_iter_u32_ptr, op_sub_BigUnit_ptr, op_sub_DelayedEntry_ptr,
    op_sub_InliningTree_ptr_ptr, op_sub_NonblockingPriorityUnit_ptr,
};
use crate::src::copies::lib::__memory::unique_ptr::unique_ptr_WasmCode;
use crate::src::copies::lib::__utility::pair::{
    pair_const_void_ptr_const_void_ptr, pair_usize_NormalPage_ptr, pair_usize_u32,
};
use crate::src::copies::lib::deque::{__deque_iterator_31f5, __deque_iterator_933d};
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
    UnalignedSlot_u8_Reference, UnalignedSlot_usize, UnalignedSlot_usize_Reference,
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
use crate::src::wasm::module_compiler::{CompilationUnitQueues_BigUnit, CompilationUnitQueues_NonblockingPriorityUnit};
use crate::src::wasm::wasm_code_manager::{NativeModule_TransferNewOwnedCodeLocked_Lambda, WasmCode};
use crate::src::wasm::wasm_serialization::ExternalReferenceList_ctor_Lambda;
use crate::src::wasm::wasm_wrapper_cache::{
    WasmWrapperCache_ImportWrapperCacheKey_Free_Lambda, WasmWrapperCache_StackEntryWrapperCacheKey_Free_Lambda,
};

#[inline]
pub unsafe fn __sift_up_9a4f(
    __first: *mut FastIterateArray_Entry,
    mut __last: *mut FastIterateArray_Entry,
    __comp: *mut FastIterateArray_Lambda,
    mut __len: isize,
) {
    if __len > 1 {
        __len = __len.wrapping_sub(2) / 2;
        let mut ptr: *mut FastIterateArray_Entry = __first.offset(__len);
        let p_1 = ptr as *const FastIterateArray_Entry;
        __last = __last.sub(1);
        let p_2 = __last as *const FastIterateArray_Entry;
        if FastIterateArray_Lambda::call(__comp, *p_1, *p_2) {
            let t = *_IterOps__ClassicAlgPolicy::__Cr___iter_move_Entry_ptr_ref_0_Entry_ptr_ref_117_718d7(__last);
            loop {
                *__last = *_IterOps__ClassicAlgPolicy::__Cr___iter_move_Entry_ptr_ref_0_Entry_ptr_ref_117_718d7(ptr);
                __last = ptr;
                if __len == 0 {
                    break;
                }
                __len = __len.wrapping_sub(1) / 2;
                ptr = __first.offset(__len);
                if !FastIterateArray_Lambda::call(__comp, *ptr, t) {
                    break;
                }
            }
            *__last = t;
        }
    }
}

#[inline]
pub unsafe fn __sift_up_5f05(
    __first: __deque_iterator_31f5,
    mut __last: __deque_iterator_31f5,
    __comp: *mut OptimizingCompileOutputQueue_InstallGeneratedBuiltins_Lambda,
    mut __len: isize,
) {
    if __len > 1 {
        __len = __len.wrapping_sub(2) / 2;
        let mut ptr: __deque_iterator_31f5 = __first.op_add(__len);
        if OptimizingCompileOutputQueue_InstallGeneratedBuiltins_Lambda::call(
            __comp,
            *ptr.op_deref(),
            *(*__deque_iterator_31f5::op_dec(&raw mut __last)).op_deref(),
        ) {
            let t = *_IterOps__ClassicAlgPolicy::__iter_move_4577(__last);
            loop {
                *__last.op_deref() = *_IterOps__ClassicAlgPolicy::__iter_move_4577(ptr);
                __last = ptr;
                if __len == 0 {
                    break;
                }
                __len = __len.wrapping_sub(1) / 2;
                ptr = __first.op_add(__len);
                if !OptimizingCompileOutputQueue_InstallGeneratedBuiltins_Lambda::call(__comp, *ptr.op_deref(), t) {
                    break;
                }
            }
            *__last.op_deref() = t;
        }
    }
}

#[inline]
pub unsafe fn __sift_up_745a(
    __first: __deque_iterator_933d,
    mut __last: __deque_iterator_933d,
    __comp: *mut CodeGenerator_AssembleCode_Lambda,
    mut __len: isize,
) {
    if __len > 1 {
        __len = __len.wrapping_sub(2) / 2;
        let mut ptr: __deque_iterator_933d = __first.op_add(__len);
        if CodeGenerator_AssembleCode_Lambda::call(
            __comp,
            *ptr.op_deref(),
            *(*__deque_iterator_933d::op_dec(&raw mut __last)).op_deref(),
        ) {
            let t = *_IterOps__ClassicAlgPolicy::__iter_move_ca20(__last);
            loop {
                *__last.op_deref() = *_IterOps__ClassicAlgPolicy::__iter_move_ca20(ptr);
                __last = ptr;
                if __len == 0 {
                    break;
                }
                __len = __len.wrapping_sub(1) / 2;
                ptr = __first.op_add(__len);
                if !CodeGenerator_AssembleCode_Lambda::call(__comp, *ptr.op_deref(), t) {
                    break;
                }
            }
            *__last.op_deref() = t;
        }
    }
}

#[inline]
pub unsafe fn __sift_up_7074(
    __first: *mut *const TemplateHashMapEntry_d008,
    mut __last: *mut *const TemplateHashMapEntry_d008,
    __comp: *mut PendingDependencies_InstallAllPredictable_Lambda,
    mut __len: isize,
) {
    if __len > 1 {
        __len = __len.wrapping_sub(2) / 2;
        let mut ptr: *mut *const TemplateHashMapEntry_d008 = __first.offset(__len);
        if PendingDependencies_InstallAllPredictable_Lambda::call(__comp, *ptr, *{
            __last = __last.sub(1);
            __last
        }) {
            let t = *_IterOps__ClassicAlgPolicy::__iter_move_430c(__last);
            loop {
                *__last = *_IterOps__ClassicAlgPolicy::__iter_move_430c(ptr);
                __last = ptr;
                if __len == 0 {
                    break;
                }
                __len = __len.wrapping_sub(1) / 2;
                ptr = __first.offset(__len);
                if !PendingDependencies_InstallAllPredictable_Lambda::call(__comp, *ptr, t) {
                    break;
                }
            }
            *__last = t;
        }
    }
}

#[inline]
pub unsafe fn __sift_up_1f51(
    __first: *mut i32,
    mut __last: *mut i32,
    __comp: *mut GraphBuilder_Run_Lambda,
    mut __len: isize,
) {
    if __len > 1 {
        __len = __len.wrapping_sub(2) / 2;
        let mut ptr: *mut i32 = __first.offset(__len);
        if GraphBuilder_Run_Lambda::call(__comp, *ptr as usize, *{
            __last = __last.sub(1);
            __last
        } as usize)
        {
            let t = *_IterOps__ClassicAlgPolicy::__iter_move_i32_ptr_ref_0(__last);
            loop {
                *__last = *_IterOps__ClassicAlgPolicy::__iter_move_i32_ptr_ref_0(ptr);
                __last = ptr;
                if __len == 0 {
                    break;
                }
                __len = __len.wrapping_sub(1) / 2;
                ptr = __first.offset(__len);
                if !GraphBuilder_Run_Lambda::call(__comp, *ptr as usize, t as usize) {
                    break;
                }
            }
            *__last = t;
        }
    }
}

#[inline]
pub unsafe fn __sift_up_9afe(
    __first: *mut pair_usize_u32,
    mut __last: *mut pair_usize_u32,
    __comp: *mut op_shl_Lambda_307,
    mut __len: isize,
) {
    if __len > 1 {
        __len = __len.wrapping_sub(2) / 2;
        let mut ptr: *mut pair_usize_u32 = __first.offset(__len);
        if op_shl_Lambda_307::call(__comp, *ptr, *{
            __last = __last.sub(1);
            __last
        }) {
            let mut t = *_IterOps__ClassicAlgPolicy::__iter_move_pair_usize_u32_ptr_ref_0(__last);
            loop {
                pair_usize_u32::op_assign(
                    __last,
                    _IterOps__ClassicAlgPolicy::__iter_move_pair_usize_u32_ptr_ref_0(ptr),
                );
                __last = ptr;
                if __len == 0 {
                    break;
                }
                __len = __len.wrapping_sub(1) / 2;
                ptr = __first.offset(__len);
                if !op_shl_Lambda_307::call(__comp, *ptr, t) {
                    break;
                }
            }
            pair_usize_u32::op_assign(__last, &raw mut t);
        }
    }
}

#[inline]
pub unsafe fn __sift_up_74a5(
    __first: *mut pair_const_void_ptr_const_void_ptr,
    mut __last: *mut pair_const_void_ptr_const_void_ptr,
    __comp: *mut TracedHandles_GetNodeBounds_Lambda,
    mut __len: isize,
) {
    if __len > 1 {
        __len = __len.wrapping_sub(2) / 2;
        let mut ptr: *mut pair_const_void_ptr_const_void_ptr = __first.offset(__len);
        let p_1 = ptr as *const pair_const_void_ptr_const_void_ptr;
        __last = __last.sub(1);
        let p_2 = __last as *const pair_const_void_ptr_const_void_ptr;
        if TracedHandles_GetNodeBounds_Lambda::call_b8ca(__comp, *p_1, *p_2) {
            let mut t = *_IterOps__ClassicAlgPolicy::__iter_move_5fd2(__last);
            loop {
                pair_const_void_ptr_const_void_ptr::op_assign(
                    __last,
                    _IterOps__ClassicAlgPolicy::__iter_move_5fd2(ptr),
                );
                __last = ptr;
                if __len == 0 {
                    break;
                }
                __len = __len.wrapping_sub(1) / 2;
                ptr = __first.offset(__len);
                if !TracedHandles_GetNodeBounds_Lambda::call_b8ca(__comp, *ptr, t) {
                    break;
                }
            }
            pair_const_void_ptr_const_void_ptr::op_assign(__last, &raw mut t);
        }
    }
}

#[inline]
pub unsafe fn __sift_up_9b28(
    __first: *mut *mut BasePage,
    mut __last: *mut *mut BasePage,
    __comp: *mut PrepareForSweepVisitor_VisitNormalPageSpace_Lambda_927,
    mut __len: isize,
) {
    if __len > 1 {
        __len = __len.wrapping_sub(2) / 2;
        let mut ptr: *mut *mut BasePage = __first.offset(__len);
        if PrepareForSweepVisitor_VisitNormalPageSpace_Lambda_927::call(__comp, *ptr, *{
            __last = __last.sub(1);
            __last
        }) {
            let t = *_IterOps__ClassicAlgPolicy::__iter_move_BasePage_ptr_ptr_ref_0(__last);
            loop {
                *__last = *_IterOps__ClassicAlgPolicy::__iter_move_BasePage_ptr_ptr_ref_0(ptr);
                __last = ptr;
                if __len == 0 {
                    break;
                }
                __len = __len.wrapping_sub(1) / 2;
                ptr = __first.offset(__len);
                if !PrepareForSweepVisitor_VisitNormalPageSpace_Lambda_927::call(__comp, *ptr, t) {
                    break;
                }
            }
            *__last = t;
        }
    }
}

#[inline]
pub unsafe fn __sift_up_7129(
    __first: *mut pair_usize_NormalPage_ptr,
    mut __last: *mut pair_usize_NormalPage_ptr,
    __comp: *mut MarkCompactCollector_CollectEvacuationCandidates_Lambda,
    mut __len: isize,
) {
    if __len > 1 {
        __len = __len.wrapping_sub(2) / 2;
        let mut ptr: *mut pair_usize_NormalPage_ptr = __first.offset(__len);
        let p_1 = ptr as *const pair_usize_NormalPage_ptr;
        __last = __last.sub(1);
        let p_2 = __last as *const pair_usize_NormalPage_ptr;
        if MarkCompactCollector_CollectEvacuationCandidates_Lambda::call(__comp, *p_1, *p_2) {
            let mut t = *_IterOps__ClassicAlgPolicy::__iter_move_1811(__last);
            loop {
                pair_usize_NormalPage_ptr::op_assign(__last, _IterOps__ClassicAlgPolicy::__iter_move_1811(ptr));
                __last = ptr;
                if __len == 0 {
                    break;
                }
                __len = __len.wrapping_sub(1) / 2;
                ptr = __first.offset(__len);
                if !MarkCompactCollector_CollectEvacuationCandidates_Lambda::call(__comp, *ptr, t) {
                    break;
                }
            }
            pair_usize_NormalPage_ptr::op_assign(__last, &raw mut t);
        }
    }
}

#[inline]
pub unsafe fn __sift_up_591a(
    __first: *mut ObjectStats_ObjectData,
    mut __last: *mut ObjectStats_ObjectData,
    __comp: *mut ObjectStats_PrintJSON_Lambda_call_vector_ObjectData_Lambda,
    mut __len: isize,
) {
    if __len > 1 {
        __len = __len.wrapping_sub(2) / 2;
        let mut ptr: *mut ObjectStats_ObjectData = __first.offset(__len);
        if ObjectStats_PrintJSON_Lambda_call_vector_ObjectData_Lambda::call(__comp, ptr, {
            __last = __last.sub(1);
            __last
        }) {
            let t = *_IterOps__ClassicAlgPolicy::__iter_move_ObjectData_ptr_ref_0(__last);
            loop {
                *__last = *_IterOps__ClassicAlgPolicy::__iter_move_ObjectData_ptr_ref_0(ptr);
                __last = ptr;
                if __len == 0 {
                    break;
                }
                __len = __len.wrapping_sub(1) / 2;
                ptr = __first.offset(__len);
                if !ObjectStats_PrintJSON_Lambda_call_vector_ObjectData_Lambda::call(__comp, ptr, &raw const t) {
                    break;
                }
            }
            *__last = t;
        }
    }
}

#[inline]
pub unsafe fn __sift_up_d5bd(
    __first: *mut *mut ControlNode,
    mut __last: *mut *mut ControlNode,
    __comp: *mut HighestPostDominatingHole_16_Lambda,
    mut __len: isize,
) {
    if __len > 1 {
        __len = __len.wrapping_sub(2) / 2;
        let mut ptr: *mut *mut ControlNode = __first.offset(__len);
        if HighestPostDominatingHole_16_Lambda::call(__comp, *ptr, *{
            __last = __last.sub(1);
            __last
        }) {
            let t = *_IterOps__ClassicAlgPolicy::__iter_move_ControlNode_ptr_ptr_ref_0(__last);
            loop {
                *__last = *_IterOps__ClassicAlgPolicy::__iter_move_ControlNode_ptr_ptr_ref_0(ptr);
                __last = ptr;
                if __len == 0 {
                    break;
                }
                __len = __len.wrapping_sub(1) / 2;
                ptr = __first.offset(__len);
                if !HighestPostDominatingHole_16_Lambda::call(__comp, *ptr, t) {
                    break;
                }
            }
            *__last = t;
        }
    }
}

#[inline]
pub unsafe fn __sift_up_8d46(
    __first: AtomicSlot,
    mut __last: AtomicSlot,
    __comp: *mut SortIndices_Lambda,
    mut __len: i32,
) {
    if __len > 1 {
        __len = __len.wrapping_sub(2) / 2;
        let mut ptr: AtomicSlot = __first.base.op_add(__len as u32);
        if SortIndices_Lambda::call(
            __comp,
            ptr.op_deref().to_u32(),
            (*SlotBase_AtomicSlot_u32_4::op_dec(&raw mut __last.base)).op_deref().to_u32(),
        ) {
            let t: u32 = _IterOps__ClassicAlgPolicy::__iter_move_AtomicSlot_ref_0(__last).to_u32();
            loop {
                AtomicSlot_Reference::op_assign_Reference_ref(
                    &mut __last.op_deref(),
                    _IterOps__ClassicAlgPolicy::__iter_move_AtomicSlot_ref_0(ptr),
                );
                __last = ptr;
                if __len == 0 {
                    break;
                }
                __len = __len.wrapping_sub(1) / 2;
                ptr = __first.base.op_add(__len as u32);
                if !SortIndices_Lambda::call(__comp, ptr.op_deref().to_u32(), t) {
                    break;
                }
            }
            AtomicSlot_Reference::op_assign(&mut __last.op_deref(), t);
        }
    }
}

#[inline]
pub unsafe fn __sift_up_7511(
    __first: *mut Handle_String_,
    mut __last: *mut Handle_String_,
    __comp: *mut Module_GetModuleNamespace_Lambda,
    mut __len: isize,
) {
    if __len > 1 {
        __len = __len.wrapping_sub(2) / 2;
        let mut ptr: *mut Handle_String_ = __first.offset(__len);
        if Module_GetModuleNamespace_Lambda::call(__comp, *ptr, *{
            __last = __last.sub(1);
            __last
        }) {
            let t = *_IterOps__ClassicAlgPolicy::__iter_move_Handle_String__ptr_ref_0(__last);
            loop {
                *__last = *_IterOps__ClassicAlgPolicy::__iter_move_Handle_String__ptr_ref_0(ptr);
                __last = ptr;
                if __len == 0 {
                    break;
                }
                __len = __len.wrapping_sub(1) / 2;
                ptr = __first.offset(__len);
                if !Module_GetModuleNamespace_Lambda::call(__comp, *ptr, t) {
                    break;
                }
            }
            *__last = t;
        }
    }
}

#[inline]
pub unsafe fn __sift_up_18a6(
    __first: *mut *mut Variable,
    mut __last: *mut *mut Variable,
    __comp: *mut CollectScopeTree_Lambda,
    mut __len: isize,
) {
    if __len > 1 {
        __len = __len.wrapping_sub(2) / 2;
        let mut ptr: *mut *mut Variable = __first.offset(__len);
        if CollectScopeTree_Lambda::call(__comp, *ptr, *{
            __last = __last.sub(1);
            __last
        }) {
            let t = *_IterOps__ClassicAlgPolicy::__iter_move_Variable_ptr_ptr_ref_0(__last);
            loop {
                *__last = *_IterOps__ClassicAlgPolicy::__iter_move_Variable_ptr_ptr_ref_0(ptr);
                __last = ptr;
                if __len == 0 {
                    break;
                }
                __len = __len.wrapping_sub(1) / 2;
                ptr = __first.offset(__len);
                if !CollectScopeTree_Lambda::call(__comp, *ptr, t) {
                    break;
                }
            }
            *__last = t;
        }
    }
}

#[inline]
pub unsafe fn __sift_up_ef30(
    __first: __wrap_iter_u32_ptr,
    mut __last: __wrap_iter_u32_ptr,
    __comp: *mut Serializer_OptimizeBackReferences_Lambda,
    mut __len: isize,
) {
    if __len > 1 {
        __len = __len.wrapping_sub(2) / 2;
        let mut ptr: __wrap_iter_u32_ptr = __first.op_add(__len);
        if Serializer_OptimizeBackReferences_Lambda::call(
            __comp,
            *ptr.op_deref(),
            *(*__wrap_iter_u32_ptr::op_dec(&raw mut __last)).op_deref(),
        ) {
            let t = *_IterOps__ClassicAlgPolicy::__iter_move___wrap_iter_u32_ptr_ref_0(__last);
            loop {
                *__last.op_deref() = *_IterOps__ClassicAlgPolicy::__iter_move___wrap_iter_u32_ptr_ref_0(ptr);
                __last = ptr;
                if __len == 0 {
                    break;
                }
                __len = __len.wrapping_sub(1) / 2;
                ptr = __first.op_add(__len);
                if !Serializer_OptimizeBackReferences_Lambda::call(__comp, *ptr.op_deref(), t) {
                    break;
                }
            }
            *__last.op_deref() = t;
        }
    }
}

#[inline]
pub unsafe fn __sift_up_6a98(
    __first: *mut *mut Cluster,
    mut __last: *mut *mut Cluster,
    __comp: *mut BuiltinsSorter_SortClusters_Lambda_144,
    mut __len: isize,
) {
    if __len > 1 {
        __len = __len.wrapping_sub(2) / 2;
        let mut ptr: *mut *mut Cluster = __first.offset(__len);
        if BuiltinsSorter_SortClusters_Lambda_144::call(__comp, *ptr, *{
            __last = __last.sub(1);
            __last
        }) {
            let t = *_IterOps__ClassicAlgPolicy::__iter_move_Cluster_ptr_ptr_ref_0(__last);
            loop {
                *__last = *_IterOps__ClassicAlgPolicy::__iter_move_Cluster_ptr_ptr_ref_0(ptr);
                __last = ptr;
                if __len == 0 {
                    break;
                }
                __len = __len.wrapping_sub(1) / 2;
                ptr = __first.offset(__len);
                if !BuiltinsSorter_SortClusters_Lambda_144::call(__comp, *ptr, t) {
                    break;
                }
            }
            *__last = t;
        }
    }
}

#[inline]
pub unsafe fn __sift_up_d1da(
    __first: *mut BuiltinsSorter_BuiltinDensitySlot,
    mut __last: *mut BuiltinsSorter_BuiltinDensitySlot,
    __comp: *mut BuiltinsSorter_InitializeClusters_Lambda,
    mut __len: isize,
) {
    if __len > 1 {
        __len = __len.wrapping_sub(2) / 2;
        let mut ptr: *mut BuiltinsSorter_BuiltinDensitySlot = __first.offset(__len);
        let p_1 = ptr as *const BuiltinsSorter_BuiltinDensitySlot;
        __last = __last.sub(1);
        let p_2 = __last as *const BuiltinsSorter_BuiltinDensitySlot;
        if BuiltinsSorter_InitializeClusters_Lambda::call(__comp, *p_1, *p_2) {
            let t = *_IterOps__ClassicAlgPolicy::__iter_move_BuiltinDensitySlot_ptr_ref_0(__last);
            loop {
                *__last = *_IterOps__ClassicAlgPolicy::__iter_move_BuiltinDensitySlot_ptr_ref_0(ptr);
                __last = ptr;
                if __len == 0 {
                    break;
                }
                __len = __len.wrapping_sub(1) / 2;
                ptr = __first.offset(__len);
                if !BuiltinsSorter_InitializeClusters_Lambda::call(__comp, *ptr, t) {
                    break;
                }
            }
            *__last = t;
        }
    }
}

#[inline]
pub unsafe fn __sift_up_7799(
    __first: *mut LiftoffStackSlots_Slot,
    mut __last: *mut LiftoffStackSlots_Slot,
    __comp: *mut LiftoffStackSlots_SortInPushOrder_Lambda,
    mut __len: isize,
) {
    if __len > 1 {
        __len = __len.wrapping_sub(2) / 2;
        let mut ptr: *mut LiftoffStackSlots_Slot = __first.offset(__len);
        if LiftoffStackSlots_SortInPushOrder_Lambda::call(__comp, ptr, {
            __last = __last.sub(1);
            __last
        }) {
            let t = *_IterOps__ClassicAlgPolicy::__iter_move_Slot_ptr_ref_0(__last);
            loop {
                *__last = *_IterOps__ClassicAlgPolicy::__iter_move_Slot_ptr_ref_0(ptr);
                __last = ptr;
                if __len == 0 {
                    break;
                }
                __len = __len.wrapping_sub(1) / 2;
                ptr = __first.offset(__len);
                if !LiftoffStackSlots_SortInPushOrder_Lambda::call(__comp, ptr, &raw const t) {
                    break;
                }
            }
            *__last = t;
        }
    }
}

#[inline]
pub unsafe fn __sift_up_61ae(
    __first: *mut unique_ptr_WasmCode,
    mut __last: *mut unique_ptr_WasmCode,
    __comp: *mut NativeModule_TransferNewOwnedCodeLocked_Lambda,
    mut __len: isize,
) {
    if __len > 1 {
        __len = __len.wrapping_sub(2) / 2;
        let mut ptr: *mut unique_ptr_WasmCode = __first.offset(__len);
        let p_1 = ptr as *const unique_ptr_WasmCode;
        __last = __last.sub(1);
        let p_2 = __last as *const unique_ptr_WasmCode;
        if NativeModule_TransferNewOwnedCodeLocked_Lambda::call(__comp, *p_1, *p_2) {
            let mut t =
                unique_ptr_WasmCode::new(_IterOps__ClassicAlgPolicy::__iter_move_unique_ptr_WasmCode_ptr_ref_0(__last));
            let ___t = rt::guard(&raw mut t);
            loop {
                unique_ptr_WasmCode::op_assign(
                    __last,
                    _IterOps__ClassicAlgPolicy::__iter_move_unique_ptr_WasmCode_ptr_ref_0(ptr),
                );
                __last = ptr;
                if __len == 0 {
                    break;
                }
                __len = __len.wrapping_sub(1) / 2;
                ptr = __first.offset(__len);
                if !NativeModule_TransferNewOwnedCodeLocked_Lambda::call(__comp, *ptr, t) {
                    break;
                }
            }
            unique_ptr_WasmCode::op_assign(__last, &raw mut t);
        }
    }
}

#[inline]
pub unsafe fn __sift_up_353b(
    __first: *mut u32,
    mut __last: *mut u32,
    __comp: *mut ExternalReferenceList_ctor_Lambda,
    mut __len: isize,
) {
    if __len > 1 {
        __len = __len.wrapping_sub(2) / 2;
        let mut ptr: *mut u32 = __first.offset(__len);
        if ExternalReferenceList_ctor_Lambda::call(__comp, *ptr, *{
            __last = __last.sub(1);
            __last
        }) {
            let t = *_IterOps__ClassicAlgPolicy::__iter_move_u32_ptr_ref_0(__last);
            loop {
                *__last = *_IterOps__ClassicAlgPolicy::__iter_move_u32_ptr_ref_0(ptr);
                __last = ptr;
                if __len == 0 {
                    break;
                }
                __len = __len.wrapping_sub(1) / 2;
                ptr = __first.offset(__len);
                if !ExternalReferenceList_ctor_Lambda::call(__comp, *ptr, t) {
                    break;
                }
            }
            *__last = t;
        }
    }
}

#[inline]
pub unsafe fn __sift_up_4bbf(
    __first: *mut *mut WasmCode,
    mut __last: *mut *mut WasmCode,
    __comp: *mut WasmWrapperCache_StackEntryWrapperCacheKey_Free_Lambda,
    mut __len: isize,
) {
    if __len > 1 {
        __len = __len.wrapping_sub(2) / 2;
        let mut ptr: *mut *mut WasmCode = __first.offset(__len);
        if WasmWrapperCache_StackEntryWrapperCacheKey_Free_Lambda::call(__comp, *ptr, *{
            __last = __last.sub(1);
            __last
        }) {
            let t = *_IterOps__ClassicAlgPolicy::__iter_move_WasmCode_ptr_ptr_ref_0(__last);
            loop {
                *__last = *_IterOps__ClassicAlgPolicy::__iter_move_WasmCode_ptr_ptr_ref_0(ptr);
                __last = ptr;
                if __len == 0 {
                    break;
                }
                __len = __len.wrapping_sub(1) / 2;
                ptr = __first.offset(__len);
                if !WasmWrapperCache_StackEntryWrapperCacheKey_Free_Lambda::call(__comp, *ptr, t) {
                    break;
                }
            }
            *__last = t;
        }
    }
}

#[inline]
pub unsafe fn __sift_up_d6ea(
    __first: *mut *mut WasmCode,
    mut __last: *mut *mut WasmCode,
    __comp: *mut WasmWrapperCache_ImportWrapperCacheKey_Free_Lambda,
    mut __len: isize,
) {
    if __len > 1 {
        __len = __len.wrapping_sub(2) / 2;
        let mut ptr: *mut *mut WasmCode = __first.offset(__len);
        if WasmWrapperCache_ImportWrapperCacheKey_Free_Lambda::call(__comp, *ptr, *{
            __last = __last.sub(1);
            __last
        }) {
            let t = *_IterOps__ClassicAlgPolicy::__iter_move_WasmCode_ptr_ptr_ref_0(__last);
            loop {
                *__last = *_IterOps__ClassicAlgPolicy::__iter_move_WasmCode_ptr_ptr_ref_0(ptr);
                __last = ptr;
                if __len == 0 {
                    break;
                }
                __len = __len.wrapping_sub(1) / 2;
                ptr = __first.offset(__len);
                if !WasmWrapperCache_ImportWrapperCacheKey_Free_Lambda::call(__comp, *ptr, t) {
                    break;
                }
            }
            *__last = t;
        }
    }
}

#[inline]
pub unsafe fn __sift_up_28ad(
    __first: *mut BreakLocation,
    mut __last: *mut BreakLocation,
    __comp: *mut Option<unsafe fn(*const BreakLocation, *const BreakLocation) -> bool>,
    mut __len: isize,
) {
    if __len > 1 {
        __len = __len.wrapping_sub(2) / 2;
        let mut ptr: *mut BreakLocation = __first.offset(__len);
        if rt::known(*__comp)(ptr, {
            __last = __last.sub(1);
            __last
        }) {
            let mut t = *_IterOps__ClassicAlgPolicy::__iter_move_BreakLocation_ptr_ref_0(__last);
            loop {
                BreakLocation::op_assign(__last, _IterOps__ClassicAlgPolicy::__iter_move_BreakLocation_ptr_ref_0(ptr));
                __last = ptr;
                if __len == 0 {
                    break;
                }
                __len = __len.wrapping_sub(1) / 2;
                ptr = __first.offset(__len);
                if !rt::known(*__comp)(ptr, &raw const t) {
                    break;
                }
            }
            BreakLocation::op_assign(__last, &raw mut t);
        }
    }
}

#[inline]
pub unsafe fn __sift_up_6fff(
    __first: *mut CoverageBlock,
    mut __last: *mut CoverageBlock,
    __comp: *mut Option<unsafe fn(*const CoverageBlock, *const CoverageBlock) -> bool>,
    mut __len: isize,
) {
    if __len > 1 {
        __len = __len.wrapping_sub(2) / 2;
        let mut ptr: *mut CoverageBlock = __first.offset(__len);
        if rt::known(*__comp)(ptr, {
            __last = __last.sub(1);
            __last
        }) {
            let t = *_IterOps__ClassicAlgPolicy::__iter_move_CoverageBlock_ptr_ref_0(__last);
            loop {
                *__last = *_IterOps__ClassicAlgPolicy::__iter_move_CoverageBlock_ptr_ref_0(ptr);
                __last = ptr;
                if __len == 0 {
                    break;
                }
                __len = __len.wrapping_sub(1) / 2;
                ptr = __first.offset(__len);
                if !rt::known(*__comp)(ptr, &raw const t) {
                    break;
                }
            }
            *__last = t;
        }
    }
}

#[inline]
pub unsafe fn __sift_up_83fd(
    __first: *mut *mut NormalPage,
    mut __last: *mut *mut NormalPage,
    __comp: *mut Option<unsafe fn(*const NormalPage, *const NormalPage) -> bool>,
    mut __len: isize,
) {
    if __len > 1 {
        __len = __len.wrapping_sub(2) / 2;
        let mut ptr: *mut *mut NormalPage = __first.offset(__len);
        if rt::known(*__comp)(*ptr, *{
            __last = __last.sub(1);
            __last
        }) {
            let t = *_IterOps__ClassicAlgPolicy::__iter_move_NormalPage_ptr_ptr_ref_0(__last);
            loop {
                *__last = *_IterOps__ClassicAlgPolicy::__iter_move_NormalPage_ptr_ptr_ref_0(ptr);
                __last = ptr;
                if __len == 0 {
                    break;
                }
                __len = __len.wrapping_sub(1) / 2;
                ptr = __first.offset(__len);
                if !rt::known(*__comp)(*ptr, t) {
                    break;
                }
            }
            *__last = t;
        }
    }
}

#[inline]
pub unsafe fn __sift_up_3cb4(
    __first: *mut NumberFormatSpan,
    mut __last: *mut NumberFormatSpan,
    __comp: *mut Option<unsafe fn(*const NumberFormatSpan, *const NumberFormatSpan) -> bool>,
    mut __len: isize,
) {
    if __len > 1 {
        __len = __len.wrapping_sub(2) / 2;
        let mut ptr: *mut NumberFormatSpan = __first.offset(__len);
        if rt::known(*__comp)(ptr, {
            __last = __last.sub(1);
            __last
        }) {
            let t = *_IterOps__ClassicAlgPolicy::__iter_move_NumberFormatSpan_ptr_ref_0(__last);
            loop {
                *__last = *_IterOps__ClassicAlgPolicy::__iter_move_NumberFormatSpan_ptr_ref_0(ptr);
                __last = ptr;
                if __len == 0 {
                    break;
                }
                __len = __len.wrapping_sub(1) / 2;
                ptr = __first.offset(__len);
                if !rt::known(*__comp)(ptr, &raw const t) {
                    break;
                }
            }
            *__last = t;
        }
    }
}

#[inline]
pub unsafe fn __sift_up_b510(
    __first: *mut *mut MoveOperands,
    mut __last: *mut *mut MoveOperands,
    __comp: *mut Option<unsafe fn(*const MoveOperands, *const MoveOperands) -> bool>,
    mut __len: isize,
) {
    if __len > 1 {
        __len = __len.wrapping_sub(2) / 2;
        let mut ptr: *mut *mut MoveOperands = __first.offset(__len);
        if rt::known(*__comp)(*ptr, *{
            __last = __last.sub(1);
            __last
        }) {
            let t = *_IterOps__ClassicAlgPolicy::__iter_move_MoveOperands_ptr_ptr_ref_0(__last);
            loop {
                *__last = *_IterOps__ClassicAlgPolicy::__iter_move_MoveOperands_ptr_ptr_ref_0(ptr);
                __last = ptr;
                if __len == 0 {
                    break;
                }
                __len = __len.wrapping_sub(1) / 2;
                ptr = __first.offset(__len);
                if !rt::known(*__comp)(*ptr, t) {
                    break;
                }
            }
            *__last = t;
        }
    }
}

#[inline]
pub unsafe fn __Cr___sift_up__ClassicAlgPolicy_fn_ref_f64_ptr_f64_ptr_f64_ptr_fn_ref_isize_32_d8af0(
    __first: *mut f64,
    mut __last: *mut f64,
    __comp: *mut Option<unsafe fn(f64, f64) -> bool>,
    mut __len: isize,
) {
    if __len > 1 {
        __len = __len.wrapping_sub(2) / 2;
        let mut ptr: *mut f64 = __first.offset(__len);
        if rt::known(*__comp)(*ptr, *{
            __last = __last.sub(1);
            __last
        }) {
            let t = *_IterOps__ClassicAlgPolicy::__iter_move_f64_ptr_ref_0(__last);
            loop {
                *__last = *_IterOps__ClassicAlgPolicy::__iter_move_f64_ptr_ref_0(ptr);
                __last = ptr;
                if __len == 0 {
                    break;
                }
                __len = __len.wrapping_sub(1) / 2;
                ptr = __first.offset(__len);
                if !rt::known(*__comp)(*ptr, t) {
                    break;
                }
            }
            *__last = t;
        }
    }
}

#[inline]
pub unsafe fn __sift_up_c754(
    __first: UnalignedSlot_f64,
    mut __last: UnalignedSlot_f64,
    __comp: *mut Option<unsafe fn(f64, f64) -> bool>,
    mut __len: i32,
) {
    if __len > 1 {
        __len = __len.wrapping_sub(2) / 2;
        let mut ptr: UnalignedSlot_f64 = __first.base.op_add(__len as u32);
        if rt::known(*__comp)(
            ptr.op_deref().to_f64(),
            (*SlotBase_UnalignedSlot_f64_f64_1::op_dec(&raw mut __last.base)).op_deref().to_f64(),
        ) {
            let t: f64 = _IterOps__ClassicAlgPolicy::__iter_move_UnalignedSlot_f64_ref_0(__last).to_f64();
            loop {
                UnalignedSlot_f64_Reference::op_assign_Reference_ref(
                    &mut __last.op_deref(),
                    _IterOps__ClassicAlgPolicy::__iter_move_UnalignedSlot_f64_ref_0(ptr),
                );
                __last = ptr;
                if __len == 0 {
                    break;
                }
                __len = __len.wrapping_sub(1) / 2;
                ptr = __first.base.op_add(__len as u32);
                if !rt::known(*__comp)(ptr.op_deref().to_f64(), t) {
                    break;
                }
            }
            UnalignedSlot_f64_Reference::op_assign(&mut __last.op_deref(), t);
        }
    }
}

#[inline]
pub unsafe fn __Cr___sift_up__ClassicAlgPolicy_fn_ref_f32_ptr_f32_ptr_f32_ptr_fn_ref_isize_32_cd8c8(
    __first: *mut f32,
    mut __last: *mut f32,
    __comp: *mut Option<unsafe fn(f32, f32) -> bool>,
    mut __len: isize,
) {
    if __len > 1 {
        __len = __len.wrapping_sub(2) / 2;
        let mut ptr: *mut f32 = __first.offset(__len);
        if rt::known(*__comp)(*ptr, *{
            __last = __last.sub(1);
            __last
        }) {
            let t = *_IterOps__ClassicAlgPolicy::__iter_move_f32_ptr_ref_0(__last);
            loop {
                *__last = *_IterOps__ClassicAlgPolicy::__iter_move_f32_ptr_ref_0(ptr);
                __last = ptr;
                if __len == 0 {
                    break;
                }
                __len = __len.wrapping_sub(1) / 2;
                ptr = __first.offset(__len);
                if !rt::known(*__comp)(*ptr, t) {
                    break;
                }
            }
            *__last = t;
        }
    }
}

#[inline]
pub unsafe fn __sift_up_23b5(
    __first: UnalignedSlot_f32,
    mut __last: UnalignedSlot_f32,
    __comp: *mut Option<unsafe fn(f32, f32) -> bool>,
    mut __len: i32,
) {
    if __len > 1 {
        __len = __len.wrapping_sub(2) / 2;
        let mut ptr: UnalignedSlot_f32 = __first.base.op_add(__len as u32);
        if rt::known(*__comp)(
            ptr.op_deref().to_f32(),
            (*SlotBase_UnalignedSlot_f32_f32_1::op_dec(&raw mut __last.base)).op_deref().to_f32(),
        ) {
            let t: f32 = _IterOps__ClassicAlgPolicy::__iter_move_UnalignedSlot_f32_ref_0(__last).to_f32();
            loop {
                UnalignedSlot_f32_Reference::op_assign_Reference_ref(
                    &mut __last.op_deref(),
                    _IterOps__ClassicAlgPolicy::__iter_move_UnalignedSlot_f32_ref_0(ptr),
                );
                __last = ptr;
                if __len == 0 {
                    break;
                }
                __len = __len.wrapping_sub(1) / 2;
                ptr = __first.base.op_add(__len as u32);
                if !rt::known(*__comp)(ptr.op_deref().to_f32(), t) {
                    break;
                }
            }
            UnalignedSlot_f32_Reference::op_assign(&mut __last.op_deref(), t);
        }
    }
}

#[inline]
pub unsafe fn __Cr___sift_up__ClassicAlgPolicy_fn_ref_i32_ptr_i32_ptr_i32_ptr_fn_ref_isize_32_fe4f3(
    __first: *mut i32,
    mut __last: *mut i32,
    __comp: *mut Option<unsafe fn(i32, i32) -> bool>,
    mut __len: isize,
) {
    if __len > 1 {
        __len = __len.wrapping_sub(2) / 2;
        let mut ptr: *mut i32 = __first.offset(__len);
        if rt::known(*__comp)(*ptr, *{
            __last = __last.sub(1);
            __last
        }) {
            let t = *_IterOps__ClassicAlgPolicy::__iter_move_i32_ptr_ref_0(__last);
            loop {
                *__last = *_IterOps__ClassicAlgPolicy::__iter_move_i32_ptr_ref_0(ptr);
                __last = ptr;
                if __len == 0 {
                    break;
                }
                __len = __len.wrapping_sub(1) / 2;
                ptr = __first.offset(__len);
                if !rt::known(*__comp)(*ptr, t) {
                    break;
                }
            }
            *__last = t;
        }
    }
}

#[inline]
pub unsafe fn __sift_up_7e57(
    __first: UnalignedSlot_i32,
    mut __last: UnalignedSlot_i32,
    __comp: *mut Option<unsafe fn(i32, i32) -> bool>,
    mut __len: i32,
) {
    if __len > 1 {
        __len = __len.wrapping_sub(2) / 2;
        let mut ptr: UnalignedSlot_i32 = __first.base.op_add(__len as u32);
        if rt::known(*__comp)(
            ptr.op_deref().to_i32(),
            (*SlotBase_UnalignedSlot_i32_i32_1::op_dec(&raw mut __last.base)).op_deref().to_i32(),
        ) {
            let t: i32 = _IterOps__ClassicAlgPolicy::__iter_move_UnalignedSlot_i32_ref_0(__last).to_i32();
            loop {
                UnalignedSlot_i32_Reference::op_assign_Reference_ref(
                    &mut __last.op_deref(),
                    _IterOps__ClassicAlgPolicy::__iter_move_UnalignedSlot_i32_ref_0(ptr),
                );
                __last = ptr;
                if __len == 0 {
                    break;
                }
                __len = __len.wrapping_sub(1) / 2;
                ptr = __first.base.op_add(__len as u32);
                if !rt::known(*__comp)(ptr.op_deref().to_i32(), t) {
                    break;
                }
            }
            UnalignedSlot_i32_Reference::op_assign(&mut __last.op_deref(), t);
        }
    }
}

#[inline]
pub unsafe fn __sift_up_be31(
    __first: *mut isize,
    mut __last: *mut isize,
    __comp: *mut Option<unsafe fn(isize, isize) -> bool>,
    mut __len: isize,
) {
    if __len > 1 {
        __len = __len.wrapping_sub(2) / 2;
        let mut ptr: *mut isize = __first.offset(__len);
        if rt::known(*__comp)(*ptr, *{
            __last = __last.sub(1);
            __last
        }) {
            let t = *_IterOps__ClassicAlgPolicy::__iter_move_isize_ptr_ref_0(__last);
            loop {
                *__last = *_IterOps__ClassicAlgPolicy::__iter_move_isize_ptr_ref_0(ptr);
                __last = ptr;
                if __len == 0 {
                    break;
                }
                __len = __len.wrapping_sub(1) / 2;
                ptr = __first.offset(__len);
                if !rt::known(*__comp)(*ptr, t) {
                    break;
                }
            }
            *__last = t;
        }
    }
}

#[inline]
pub unsafe fn __sift_up_038f(
    __first: UnalignedSlot_isize,
    mut __last: UnalignedSlot_isize,
    __comp: *mut Option<unsafe fn(isize, isize) -> bool>,
    mut __len: i32,
) {
    if __len > 1 {
        __len = __len.wrapping_sub(2) / 2;
        let mut ptr: UnalignedSlot_isize = __first.base.op_add(__len as u32);
        if rt::known(*__comp)(
            ptr.op_deref().to_isize(),
            (*SlotBase_UnalignedSlot_isize_isize_1::op_dec(&raw mut __last.base)).op_deref().to_isize(),
        ) {
            let t: isize = _IterOps__ClassicAlgPolicy::__iter_move_UnalignedSlot_isize_ref_0(__last).to_isize();
            loop {
                UnalignedSlot_isize_Reference::op_assign_Reference_ref(
                    &mut __last.op_deref(),
                    _IterOps__ClassicAlgPolicy::__iter_move_UnalignedSlot_isize_ref_0(ptr),
                );
                __last = ptr;
                if __len == 0 {
                    break;
                }
                __len = __len.wrapping_sub(1) / 2;
                ptr = __first.base.op_add(__len as u32);
                if !rt::known(*__comp)(ptr.op_deref().to_isize(), t) {
                    break;
                }
            }
            UnalignedSlot_isize_Reference::op_assign(&mut __last.op_deref(), t);
        }
    }
}

#[inline]
pub unsafe fn __Cr___sift_up__ClassicAlgPolicy_fn_ref_i16_ptr_i16_ptr_i16_ptr_fn_ref_isize_32_4098c(
    __first: *mut i16,
    mut __last: *mut i16,
    __comp: *mut Option<unsafe fn(i16, i16) -> bool>,
    mut __len: isize,
) {
    if __len > 1 {
        __len = __len.wrapping_sub(2) / 2;
        let mut ptr: *mut i16 = __first.offset(__len);
        if rt::known(*__comp)(*ptr, *{
            __last = __last.sub(1);
            __last
        }) {
            let t = *_IterOps__ClassicAlgPolicy::__iter_move_i16_ptr_ref_0(__last);
            loop {
                *__last = *_IterOps__ClassicAlgPolicy::__iter_move_i16_ptr_ref_0(ptr);
                __last = ptr;
                if __len == 0 {
                    break;
                }
                __len = __len.wrapping_sub(1) / 2;
                ptr = __first.offset(__len);
                if !rt::known(*__comp)(*ptr, t) {
                    break;
                }
            }
            *__last = t;
        }
    }
}

#[inline]
pub unsafe fn __sift_up_3c43(
    __first: UnalignedSlot_i16,
    mut __last: UnalignedSlot_i16,
    __comp: *mut Option<unsafe fn(i16, i16) -> bool>,
    mut __len: i32,
) {
    if __len > 1 {
        __len = __len.wrapping_sub(2) / 2;
        let mut ptr: UnalignedSlot_i16 = __first.base.op_add(__len as u32);
        if rt::known(*__comp)(
            ptr.op_deref().to_i16(),
            (*SlotBase_UnalignedSlot_i16_i16_1::op_dec(&raw mut __last.base)).op_deref().to_i16(),
        ) {
            let t: i16 = _IterOps__ClassicAlgPolicy::__iter_move_UnalignedSlot_i16_ref_0(__last).to_i16();
            loop {
                UnalignedSlot_i16_Reference::op_assign_Reference_ref(
                    &mut __last.op_deref(),
                    _IterOps__ClassicAlgPolicy::__iter_move_UnalignedSlot_i16_ref_0(ptr),
                );
                __last = ptr;
                if __len == 0 {
                    break;
                }
                __len = __len.wrapping_sub(1) / 2;
                ptr = __first.base.op_add(__len as u32);
                if !rt::known(*__comp)(ptr.op_deref().to_i16(), t) {
                    break;
                }
            }
            UnalignedSlot_i16_Reference::op_assign(&mut __last.op_deref(), t);
        }
    }
}

#[inline]
pub unsafe fn __Cr___sift_up__ClassicAlgPolicy_fn_ref_i8_ptr_i8_ptr_i8_ptr_fn_ref_isize_32_f7040(
    __first: *mut i8,
    mut __last: *mut i8,
    __comp: *mut Option<unsafe fn(i8, i8) -> bool>,
    mut __len: isize,
) {
    if __len > 1 {
        __len = __len.wrapping_sub(2) / 2;
        let mut ptr: *mut i8 = __first.offset(__len);
        if rt::known(*__comp)(*ptr, *{
            __last = __last.sub(1);
            __last
        }) {
            let t = *_IterOps__ClassicAlgPolicy::__Cr___iter_move_i8_ptr_ref_0_i8_ptr_ref_117_f0017(__last);
            loop {
                *__last = *_IterOps__ClassicAlgPolicy::__Cr___iter_move_i8_ptr_ref_0_i8_ptr_ref_117_f0017(ptr);
                __last = ptr;
                if __len == 0 {
                    break;
                }
                __len = __len.wrapping_sub(1) / 2;
                ptr = __first.offset(__len);
                if !rt::known(*__comp)(*ptr, t) {
                    break;
                }
            }
            *__last = t;
        }
    }
}

#[inline]
pub unsafe fn __sift_up_3145(
    __first: UnalignedSlot_i8,
    mut __last: UnalignedSlot_i8,
    __comp: *mut Option<unsafe fn(i8, i8) -> bool>,
    mut __len: i32,
) {
    if __len > 1 {
        __len = __len.wrapping_sub(2) / 2;
        let mut ptr: UnalignedSlot_i8 = __first.base.op_add(__len as u32);
        if rt::known(*__comp)(
            ptr.op_deref().to_i8(),
            (*SlotBase_UnalignedSlot_i8_i8_1::op_dec(&raw mut __last.base)).op_deref().to_i8(),
        ) {
            let t: i8 = _IterOps__ClassicAlgPolicy::__iter_move_UnalignedSlot_i8_ref_0(__last).to_i8();
            loop {
                UnalignedSlot_i8_Reference::op_assign_Reference_ref(
                    &mut __last.op_deref(),
                    _IterOps__ClassicAlgPolicy::__iter_move_UnalignedSlot_i8_ref_0(ptr),
                );
                __last = ptr;
                if __len == 0 {
                    break;
                }
                __len = __len.wrapping_sub(1) / 2;
                ptr = __first.base.op_add(__len as u32);
                if !rt::known(*__comp)(ptr.op_deref().to_i8(), t) {
                    break;
                }
            }
            UnalignedSlot_i8_Reference::op_assign(&mut __last.op_deref(), t);
        }
    }
}

#[inline]
pub unsafe fn __Cr___sift_up__ClassicAlgPolicy_fn_ref_u8_ptr_u8_ptr_u8_ptr_fn_ref_isize_32_6d346(
    __first: *mut u8,
    mut __last: *mut u8,
    __comp: *mut Option<unsafe fn(u8, u8) -> bool>,
    mut __len: isize,
) {
    if __len > 1 {
        __len = __len.wrapping_sub(2) / 2;
        let mut ptr: *mut u8 = __first.offset(__len);
        if rt::known(*__comp)(*ptr, *{
            __last = __last.sub(1);
            __last
        }) {
            let t = *_IterOps__ClassicAlgPolicy::__iter_move_u8_ptr_ref_0(__last);
            loop {
                *__last = *_IterOps__ClassicAlgPolicy::__iter_move_u8_ptr_ref_0(ptr);
                __last = ptr;
                if __len == 0 {
                    break;
                }
                __len = __len.wrapping_sub(1) / 2;
                ptr = __first.offset(__len);
                if !rt::known(*__comp)(*ptr, t) {
                    break;
                }
            }
            *__last = t;
        }
    }
}

#[inline]
pub unsafe fn __sift_up_18b6(
    __first: UnalignedSlot_u8,
    mut __last: UnalignedSlot_u8,
    __comp: *mut Option<unsafe fn(u8, u8) -> bool>,
    mut __len: i32,
) {
    if __len > 1 {
        __len = __len.wrapping_sub(2) / 2;
        let mut ptr: UnalignedSlot_u8 = __first.base.op_add(__len as u32);
        if rt::known(*__comp)(
            ptr.op_deref().to_u8(),
            (*SlotBase_UnalignedSlot_u8_u8_1::op_dec(&raw mut __last.base)).op_deref().to_u8(),
        ) {
            let t: u8 = _IterOps__ClassicAlgPolicy::__iter_move_UnalignedSlot_u8_ref_0(__last).to_u8();
            loop {
                UnalignedSlot_u8_Reference::op_assign_Reference_ref(
                    &mut __last.op_deref(),
                    _IterOps__ClassicAlgPolicy::__iter_move_UnalignedSlot_u8_ref_0(ptr),
                );
                __last = ptr;
                if __len == 0 {
                    break;
                }
                __len = __len.wrapping_sub(1) / 2;
                ptr = __first.base.op_add(__len as u32);
                if !rt::known(*__comp)(ptr.op_deref().to_u8(), t) {
                    break;
                }
            }
            UnalignedSlot_u8_Reference::op_assign(&mut __last.op_deref(), t);
        }
    }
}

#[inline]
pub unsafe fn __Cr___sift_up__ClassicAlgPolicy_fn_ref_u32_ptr_u32_ptr_u32_ptr_fn_ref_isize_32_d2e97(
    __first: *mut u32,
    mut __last: *mut u32,
    __comp: *mut Option<unsafe fn(u32, u32) -> bool>,
    mut __len: isize,
) {
    if __len > 1 {
        __len = __len.wrapping_sub(2) / 2;
        let mut ptr: *mut u32 = __first.offset(__len);
        if rt::known(*__comp)(*ptr, *{
            __last = __last.sub(1);
            __last
        }) {
            let t = *_IterOps__ClassicAlgPolicy::__iter_move_u32_ptr_ref_0(__last);
            loop {
                *__last = *_IterOps__ClassicAlgPolicy::__iter_move_u32_ptr_ref_0(ptr);
                __last = ptr;
                if __len == 0 {
                    break;
                }
                __len = __len.wrapping_sub(1) / 2;
                ptr = __first.offset(__len);
                if !rt::known(*__comp)(*ptr, t) {
                    break;
                }
            }
            *__last = t;
        }
    }
}

#[inline]
pub unsafe fn __sift_up_744d(
    __first: UnalignedSlot_u32,
    mut __last: UnalignedSlot_u32,
    __comp: *mut Option<unsafe fn(u32, u32) -> bool>,
    mut __len: i32,
) {
    if __len > 1 {
        __len = __len.wrapping_sub(2) / 2;
        let mut ptr: UnalignedSlot_u32 = __first.base.op_add(__len as u32);
        if rt::known(*__comp)(
            ptr.op_deref().to_u32(),
            (*SlotBase_UnalignedSlot_u32_u32_1::op_dec(&raw mut __last.base)).op_deref().to_u32(),
        ) {
            let t: u32 = _IterOps__ClassicAlgPolicy::__iter_move_UnalignedSlot_u32_ref_0(__last).to_u32();
            loop {
                UnalignedSlot_u32_Reference::op_assign_Reference_ref(
                    &mut __last.op_deref(),
                    _IterOps__ClassicAlgPolicy::__iter_move_UnalignedSlot_u32_ref_0(ptr),
                );
                __last = ptr;
                if __len == 0 {
                    break;
                }
                __len = __len.wrapping_sub(1) / 2;
                ptr = __first.base.op_add(__len as u32);
                if !rt::known(*__comp)(ptr.op_deref().to_u32(), t) {
                    break;
                }
            }
            UnalignedSlot_u32_Reference::op_assign(&mut __last.op_deref(), t);
        }
    }
}

#[inline]
pub unsafe fn __sift_up_509c(
    __first: *mut usize,
    mut __last: *mut usize,
    __comp: *mut Option<unsafe fn(usize, usize) -> bool>,
    mut __len: isize,
) {
    if __len > 1 {
        __len = __len.wrapping_sub(2) / 2;
        let mut ptr: *mut usize = __first.offset(__len);
        if rt::known(*__comp)(*ptr, *{
            __last = __last.sub(1);
            __last
        }) {
            let t = *_IterOps__ClassicAlgPolicy::__iter_move_usize_ptr_ref_0(__last);
            loop {
                *__last = *_IterOps__ClassicAlgPolicy::__iter_move_usize_ptr_ref_0(ptr);
                __last = ptr;
                if __len == 0 {
                    break;
                }
                __len = __len.wrapping_sub(1) / 2;
                ptr = __first.offset(__len);
                if !rt::known(*__comp)(*ptr, t) {
                    break;
                }
            }
            *__last = t;
        }
    }
}

#[inline]
pub unsafe fn __sift_up_06a9(
    __first: UnalignedSlot_usize,
    mut __last: UnalignedSlot_usize,
    __comp: *mut Option<unsafe fn(usize, usize) -> bool>,
    mut __len: i32,
) {
    if __len > 1 {
        __len = __len.wrapping_sub(2) / 2;
        let mut ptr: UnalignedSlot_usize = __first.base.op_add(__len as u32);
        if rt::known(*__comp)(
            ptr.op_deref().to_usize(),
            (*SlotBase_UnalignedSlot_usize_usize_1::op_dec(&raw mut __last.base)).op_deref().to_usize(),
        ) {
            let t: usize = _IterOps__ClassicAlgPolicy::__iter_move_UnalignedSlot_usize_ref_0(__last).to_usize();
            loop {
                UnalignedSlot_usize_Reference::op_assign_Reference_ref(
                    &mut __last.op_deref(),
                    _IterOps__ClassicAlgPolicy::__iter_move_UnalignedSlot_usize_ref_0(ptr),
                );
                __last = ptr;
                if __len == 0 {
                    break;
                }
                __len = __len.wrapping_sub(1) / 2;
                ptr = __first.base.op_add(__len as u32);
                if !rt::known(*__comp)(ptr.op_deref().to_usize(), t) {
                    break;
                }
            }
            UnalignedSlot_usize_Reference::op_assign(&mut __last.op_deref(), t);
        }
    }
}

#[inline]
pub unsafe fn __Cr___sift_up__ClassicAlgPolicy_fn_ref_f64_ptr_f64_ptr_f64_ptr_fn_ref_isize_32_44a9f(
    __first: *mut f64,
    mut __last: *mut f64,
    __comp: *mut Option<unsafe fn(u16, u16) -> bool>,
    mut __len: isize,
) {
    if __len > 1 {
        __len = __len.wrapping_sub(2) / 2;
        let mut ptr: *mut f64 = __first.offset(__len);
        if rt::known(*__comp)(
            rt::f64_to_u16(*ptr),
            rt::f64_to_u16(*{
                __last = __last.sub(1);
                __last
            }),
        ) {
            let t = *_IterOps__ClassicAlgPolicy::__iter_move_f64_ptr_ref_0(__last);
            loop {
                *__last = *_IterOps__ClassicAlgPolicy::__iter_move_f64_ptr_ref_0(ptr);
                __last = ptr;
                if __len == 0 {
                    break;
                }
                __len = __len.wrapping_sub(1) / 2;
                ptr = __first.offset(__len);
                if !rt::known(*__comp)(rt::f64_to_u16(*ptr), rt::f64_to_u16(t)) {
                    break;
                }
            }
            *__last = t;
        }
    }
}

#[inline]
pub unsafe fn __Cr___sift_up__ClassicAlgPolicy_fn_ref_f32_ptr_f32_ptr_f32_ptr_fn_ref_isize_32_8dfd8(
    __first: *mut f32,
    mut __last: *mut f32,
    __comp: *mut Option<unsafe fn(u16, u16) -> bool>,
    mut __len: isize,
) {
    if __len > 1 {
        __len = __len.wrapping_sub(2) / 2;
        let mut ptr: *mut f32 = __first.offset(__len);
        if rt::known(*__comp)(
            rt::f32_to_u16(*ptr),
            rt::f32_to_u16(*{
                __last = __last.sub(1);
                __last
            }),
        ) {
            let t = *_IterOps__ClassicAlgPolicy::__iter_move_f32_ptr_ref_0(__last);
            loop {
                *__last = *_IterOps__ClassicAlgPolicy::__iter_move_f32_ptr_ref_0(ptr);
                __last = ptr;
                if __len == 0 {
                    break;
                }
                __len = __len.wrapping_sub(1) / 2;
                ptr = __first.offset(__len);
                if !rt::known(*__comp)(rt::f32_to_u16(*ptr), rt::f32_to_u16(t)) {
                    break;
                }
            }
            *__last = t;
        }
    }
}

#[inline]
pub unsafe fn __Cr___sift_up__ClassicAlgPolicy_fn_ref_i32_ptr_i32_ptr_i32_ptr_fn_ref_isize_32_c89aa(
    __first: *mut i32,
    mut __last: *mut i32,
    __comp: *mut Option<unsafe fn(u16, u16) -> bool>,
    mut __len: isize,
) {
    if __len > 1 {
        __len = __len.wrapping_sub(2) / 2;
        let mut ptr: *mut i32 = __first.offset(__len);
        if rt::known(*__comp)(*ptr as u16, *{
            __last = __last.sub(1);
            __last
        } as u16)
        {
            let t = *_IterOps__ClassicAlgPolicy::__iter_move_i32_ptr_ref_0(__last);
            loop {
                *__last = *_IterOps__ClassicAlgPolicy::__iter_move_i32_ptr_ref_0(ptr);
                __last = ptr;
                if __len == 0 {
                    break;
                }
                __len = __len.wrapping_sub(1) / 2;
                ptr = __first.offset(__len);
                if !rt::known(*__comp)(*ptr as u16, t as u16) {
                    break;
                }
            }
            *__last = t;
        }
    }
}

#[inline]
pub unsafe fn __sift_up_49c0(
    __first: *mut isize,
    mut __last: *mut isize,
    __comp: *mut Option<unsafe fn(u16, u16) -> bool>,
    mut __len: isize,
) {
    if __len > 1 {
        __len = __len.wrapping_sub(2) / 2;
        let mut ptr: *mut isize = __first.offset(__len);
        if rt::known(*__comp)(*ptr as u16, *{
            __last = __last.sub(1);
            __last
        } as u16)
        {
            let t = *_IterOps__ClassicAlgPolicy::__iter_move_isize_ptr_ref_0(__last);
            loop {
                *__last = *_IterOps__ClassicAlgPolicy::__iter_move_isize_ptr_ref_0(ptr);
                __last = ptr;
                if __len == 0 {
                    break;
                }
                __len = __len.wrapping_sub(1) / 2;
                ptr = __first.offset(__len);
                if !rt::known(*__comp)(*ptr as u16, t as u16) {
                    break;
                }
            }
            *__last = t;
        }
    }
}

#[inline]
pub unsafe fn __Cr___sift_up__ClassicAlgPolicy_fn_ref_i16_ptr_i16_ptr_i16_ptr_fn_ref_isize_32_cfa7b(
    __first: *mut i16,
    mut __last: *mut i16,
    __comp: *mut Option<unsafe fn(u16, u16) -> bool>,
    mut __len: isize,
) {
    if __len > 1 {
        __len = __len.wrapping_sub(2) / 2;
        let mut ptr: *mut i16 = __first.offset(__len);
        if rt::known(*__comp)(*ptr as u16, *{
            __last = __last.sub(1);
            __last
        } as u16)
        {
            let t = *_IterOps__ClassicAlgPolicy::__iter_move_i16_ptr_ref_0(__last);
            loop {
                *__last = *_IterOps__ClassicAlgPolicy::__iter_move_i16_ptr_ref_0(ptr);
                __last = ptr;
                if __len == 0 {
                    break;
                }
                __len = __len.wrapping_sub(1) / 2;
                ptr = __first.offset(__len);
                if !rt::known(*__comp)(*ptr as u16, t as u16) {
                    break;
                }
            }
            *__last = t;
        }
    }
}

#[inline]
pub unsafe fn __Cr___sift_up__ClassicAlgPolicy_fn_ref_i8_ptr_i8_ptr_i8_ptr_fn_ref_isize_32_4062b(
    __first: *mut i8,
    mut __last: *mut i8,
    __comp: *mut Option<unsafe fn(u16, u16) -> bool>,
    mut __len: isize,
) {
    if __len > 1 {
        __len = __len.wrapping_sub(2) / 2;
        let mut ptr: *mut i8 = __first.offset(__len);
        if rt::known(*__comp)(*ptr as u16, *{
            __last = __last.sub(1);
            __last
        } as u16)
        {
            let t = *_IterOps__ClassicAlgPolicy::__Cr___iter_move_i8_ptr_ref_0_i8_ptr_ref_117_f0017(__last);
            loop {
                *__last = *_IterOps__ClassicAlgPolicy::__Cr___iter_move_i8_ptr_ref_0_i8_ptr_ref_117_f0017(ptr);
                __last = ptr;
                if __len == 0 {
                    break;
                }
                __len = __len.wrapping_sub(1) / 2;
                ptr = __first.offset(__len);
                if !rt::known(*__comp)(*ptr as u16, t as u16) {
                    break;
                }
            }
            *__last = t;
        }
    }
}

#[inline]
pub unsafe fn __Cr___sift_up__ClassicAlgPolicy_fn_ref_u8_ptr_u8_ptr_u8_ptr_fn_ref_isize_32_d49b8(
    __first: *mut u8,
    mut __last: *mut u8,
    __comp: *mut Option<unsafe fn(u16, u16) -> bool>,
    mut __len: isize,
) {
    if __len > 1 {
        __len = __len.wrapping_sub(2) / 2;
        let mut ptr: *mut u8 = __first.offset(__len);
        if rt::known(*__comp)(*ptr as u16, *{
            __last = __last.sub(1);
            __last
        } as u16)
        {
            let t = *_IterOps__ClassicAlgPolicy::__iter_move_u8_ptr_ref_0(__last);
            loop {
                *__last = *_IterOps__ClassicAlgPolicy::__iter_move_u8_ptr_ref_0(ptr);
                __last = ptr;
                if __len == 0 {
                    break;
                }
                __len = __len.wrapping_sub(1) / 2;
                ptr = __first.offset(__len);
                if !rt::known(*__comp)(*ptr as u16, t as u16) {
                    break;
                }
            }
            *__last = t;
        }
    }
}

#[inline]
pub unsafe fn __Cr___sift_up__ClassicAlgPolicy_fn_ref_u32_ptr_u32_ptr_u32_ptr_fn_ref_isize_32_4f6e8(
    __first: *mut u32,
    mut __last: *mut u32,
    __comp: *mut Option<unsafe fn(u16, u16) -> bool>,
    mut __len: isize,
) {
    if __len > 1 {
        __len = __len.wrapping_sub(2) / 2;
        let mut ptr: *mut u32 = __first.offset(__len);
        if rt::known(*__comp)(*ptr as u16, *{
            __last = __last.sub(1);
            __last
        } as u16)
        {
            let t = *_IterOps__ClassicAlgPolicy::__iter_move_u32_ptr_ref_0(__last);
            loop {
                *__last = *_IterOps__ClassicAlgPolicy::__iter_move_u32_ptr_ref_0(ptr);
                __last = ptr;
                if __len == 0 {
                    break;
                }
                __len = __len.wrapping_sub(1) / 2;
                ptr = __first.offset(__len);
                if !rt::known(*__comp)(*ptr as u16, t as u16) {
                    break;
                }
            }
            *__last = t;
        }
    }
}

#[inline]
pub unsafe fn __sift_up_90b1(
    __first: *mut usize,
    mut __last: *mut usize,
    __comp: *mut Option<unsafe fn(u16, u16) -> bool>,
    mut __len: isize,
) {
    if __len > 1 {
        __len = __len.wrapping_sub(2) / 2;
        let mut ptr: *mut usize = __first.offset(__len);
        if rt::known(*__comp)(*ptr as u16, *{
            __last = __last.sub(1);
            __last
        } as u16)
        {
            let t = *_IterOps__ClassicAlgPolicy::__iter_move_usize_ptr_ref_0(__last);
            loop {
                *__last = *_IterOps__ClassicAlgPolicy::__iter_move_usize_ptr_ref_0(ptr);
                __last = ptr;
                if __len == 0 {
                    break;
                }
                __len = __len.wrapping_sub(1) / 2;
                ptr = __first.offset(__len);
                if !rt::known(*__comp)(*ptr as u16, t as u16) {
                    break;
                }
            }
            *__last = t;
        }
    }
}

#[inline]
pub unsafe fn __sift_up__ClassicAlgPolicy_fn_ref_u16_ptr(
    __first: *mut u16,
    mut __last: *mut u16,
    __comp: *mut Option<unsafe fn(u16, u16) -> bool>,
    mut __len: isize,
) {
    if __len > 1 {
        __len = __len.wrapping_sub(2) / 2;
        let mut ptr: *mut u16 = __first.offset(__len);
        if rt::known(*__comp)(*ptr, *{
            __last = __last.sub(1);
            __last
        }) {
            let t = *_IterOps__ClassicAlgPolicy::__iter_move_u16_ptr_ref_0(__last);
            loop {
                *__last = *_IterOps__ClassicAlgPolicy::__iter_move_u16_ptr_ref_0(ptr);
                __last = ptr;
                if __len == 0 {
                    break;
                }
                __len = __len.wrapping_sub(1) / 2;
                ptr = __first.offset(__len);
                if !rt::known(*__comp)(*ptr, t) {
                    break;
                }
            }
            *__last = t;
        }
    }
}

#[inline]
pub unsafe fn __sift_up_0580(
    __first: UnalignedSlot_u16,
    mut __last: UnalignedSlot_u16,
    __comp: *mut Option<unsafe fn(u16, u16) -> bool>,
    mut __len: i32,
) {
    if __len > 1 {
        __len = __len.wrapping_sub(2) / 2;
        let mut ptr: UnalignedSlot_u16 = __first.base.op_add(__len as u32);
        if rt::known(*__comp)(
            ptr.op_deref().to_u16(),
            (*SlotBase_UnalignedSlot_u16_u16_1::op_dec(&raw mut __last.base)).op_deref().to_u16(),
        ) {
            let t: u16 = _IterOps__ClassicAlgPolicy::__iter_move_UnalignedSlot_u16_ref_0(__last).to_u16();
            loop {
                UnalignedSlot_u16_Reference::op_assign_Reference_ref(
                    &mut __last.op_deref(),
                    _IterOps__ClassicAlgPolicy::__iter_move_UnalignedSlot_u16_ref_0(ptr),
                );
                __last = ptr;
                if __len == 0 {
                    break;
                }
                __len = __len.wrapping_sub(1) / 2;
                ptr = __first.base.op_add(__len as u32);
                if !rt::known(*__comp)(ptr.op_deref().to_u16(), t) {
                    break;
                }
            }
            UnalignedSlot_u16_Reference::op_assign(&mut __last.op_deref(), t);
        }
    }
}

#[inline]
pub unsafe fn __sift_up_2d17(
    __first: *mut *const CompilationDependency,
    mut __last: *mut *const CompilationDependency,
    __comp: *mut __less,
    mut __len: isize,
) {
    if __len > 1 {
        __len = __len.wrapping_sub(2) / 2;
        let mut ptr: *mut *const CompilationDependency = __first.offset(__len);
        let p_1 = ptr as *const *const CompilationDependency;
        __last = __last.sub(1);
        let p_2 = __last as *const *const CompilationDependency;
        if (*__comp).call_48d3(*p_1, *p_2) {
            let t = *_IterOps__ClassicAlgPolicy::__iter_move_de32(__last);
            loop {
                *__last = *_IterOps__ClassicAlgPolicy::__iter_move_de32(ptr);
                __last = ptr;
                if __len == 0 {
                    break;
                }
                __len = __len.wrapping_sub(1) / 2;
                ptr = __first.offset(__len);
                if !(*__comp).call_48d3(*ptr, t) {
                    break;
                }
            }
            *__last = t;
        }
    }
}

#[inline]
pub unsafe fn __sift_up_25ca(
    __first: *mut pair_usize_usize,
    mut __last: *mut pair_usize_usize,
    __comp: *mut __less,
    mut __len: isize,
) {
    if __len > 1 {
        __len = __len.wrapping_sub(2) / 2;
        let mut ptr: *mut pair_usize_usize = __first.offset(__len);
        let p_1 = ptr as *const pair_usize_usize;
        __last = __last.sub(1);
        let p_2 = __last as *const pair_usize_usize;
        if (*__comp).call_pair_usize_usize_6fa8(*p_1, *p_2) {
            let mut t = *_IterOps__ClassicAlgPolicy::__iter_move_pair_usize_usize_ptr_ref_0(__last);
            loop {
                pair_usize_usize::op_assign(
                    __last,
                    _IterOps__ClassicAlgPolicy::__iter_move_pair_usize_usize_ptr_ref_0(ptr),
                );
                __last = ptr;
                if __len == 0 {
                    break;
                }
                __len = __len.wrapping_sub(1) / 2;
                ptr = __first.offset(__len);
                if !(*__comp).call_pair_usize_usize_6fa8(*ptr, t) {
                    break;
                }
            }
            pair_usize_usize::op_assign(__last, &raw mut t);
        }
    }
}

#[inline]
pub unsafe fn __sift_up_12f4(__first: *mut string, mut __last: *mut string, __comp: *mut __less, mut __len: isize) {
    if __len > 1 {
        __len = __len.wrapping_sub(2) / 2;
        let mut ptr: *mut string = __first.offset(__len);
        let a_1 = ptr as *const string;
        __last = __last.sub(1);
        let a_2 = __last as *const string;
        if (*__comp).__Cr_call_string_string_string_ref_string_ref_const_42_8f4cd(a_1, a_2) {
            let mut t = rt::room!(string);
            string::__Cr_ctor_string_ref_c350e(
                &raw mut t,
                _IterOps__ClassicAlgPolicy::__Cr___iter_move_string_ptr_ref_0_string_ptr_ref_117_57e0b(__last),
            );
            let ___t = rt::guard(&raw mut t);
            loop {
                string::__Cr_op_assign_string_ref_7549b(
                    __last,
                    _IterOps__ClassicAlgPolicy::__Cr___iter_move_string_ptr_ref_0_string_ptr_ref_117_57e0b(ptr),
                );
                __last = ptr;
                if __len == 0 {
                    break;
                }
                __len = __len.wrapping_sub(1) / 2;
                ptr = __first.offset(__len);
                if !(*__comp).__Cr_call_string_string_string_ref_string_ref_const_42_8f4cd(ptr, &raw const t) {
                    break;
                }
            }
            string::__Cr_op_assign_string_ref_7549b(__last, &raw mut t);
        }
    }
}

#[inline]
pub unsafe fn __sift_up_667a(
    __first: *mut SharedFunctionInfoAndCount,
    mut __last: *mut SharedFunctionInfoAndCount,
    __comp: *mut __less,
    mut __len: isize,
) {
    if __len > 1 {
        __len = __len.wrapping_sub(2) / 2;
        let mut ptr: *mut SharedFunctionInfoAndCount = __first.offset(__len);
        let a_1 = ptr as *const SharedFunctionInfoAndCount;
        __last = __last.sub(1);
        let a_2 = __last as *const SharedFunctionInfoAndCount;
        if (*__comp).call_2176(a_1, a_2) {
            let mut t = *_IterOps__ClassicAlgPolicy::__iter_move_a8c5(__last);
            loop {
                SharedFunctionInfoAndCount::op_assign(__last, _IterOps__ClassicAlgPolicy::__iter_move_a8c5(ptr));
                __last = ptr;
                if __len == 0 {
                    break;
                }
                __len = __len.wrapping_sub(1) / 2;
                ptr = __first.offset(__len);
                if !(*__comp).call_2176(ptr, &raw const t) {
                    break;
                }
            }
            SharedFunctionInfoAndCount::op_assign(__last, &raw mut t);
        }
    }
}

#[inline]
pub unsafe fn __sift_up_5e17(
    __first: UnalignedSlot_f64,
    mut __last: UnalignedSlot_f64,
    __comp: *mut __less,
    mut __len: i32,
) {
    if __len > 1 {
        __len = __len.wrapping_sub(2) / 2;
        let mut ptr: UnalignedSlot_f64 = __first.base.op_add(__len as u32);
        let a_1 = ptr.op_deref();
        let a_2 = (*SlotBase_UnalignedSlot_f64_f64_1::op_dec(&raw mut __last.base)).op_deref();
        if (*__comp).__Cr_call_Reference_Reference_Reference_ref_Reference_ref_const_42_6cfd7(a_1, a_2) {
            let t: f64 = _IterOps__ClassicAlgPolicy::__iter_move_UnalignedSlot_f64_ref_0(__last).to_f64();
            loop {
                UnalignedSlot_f64_Reference::op_assign_Reference_ref(
                    &mut __last.op_deref(),
                    _IterOps__ClassicAlgPolicy::__iter_move_UnalignedSlot_f64_ref_0(ptr),
                );
                __last = ptr;
                if __len == 0 {
                    break;
                }
                __len = __len.wrapping_sub(1) / 2;
                ptr = __first.base.op_add(__len as u32);
                if !(*__comp).call_Reference_f64(ptr.op_deref(), t) {
                    break;
                }
            }
            UnalignedSlot_f64_Reference::op_assign(&mut __last.op_deref(), t);
        }
    }
}

#[inline]
pub unsafe fn __sift_up_fdb7(
    __first: UnalignedSlot_f32,
    mut __last: UnalignedSlot_f32,
    __comp: *mut __less,
    mut __len: i32,
) {
    if __len > 1 {
        __len = __len.wrapping_sub(2) / 2;
        let mut ptr: UnalignedSlot_f32 = __first.base.op_add(__len as u32);
        let a_1 = ptr.op_deref();
        let a_2 = (*SlotBase_UnalignedSlot_f32_f32_1::op_dec(&raw mut __last.base)).op_deref();
        if (*__comp).__Cr_call_Reference_Reference_Reference_ref_Reference_ref_const_42_91bbc(a_1, a_2) {
            let t: f32 = _IterOps__ClassicAlgPolicy::__iter_move_UnalignedSlot_f32_ref_0(__last).to_f32();
            loop {
                UnalignedSlot_f32_Reference::op_assign_Reference_ref(
                    &mut __last.op_deref(),
                    _IterOps__ClassicAlgPolicy::__iter_move_UnalignedSlot_f32_ref_0(ptr),
                );
                __last = ptr;
                if __len == 0 {
                    break;
                }
                __len = __len.wrapping_sub(1) / 2;
                ptr = __first.base.op_add(__len as u32);
                if !(*__comp).call_Reference_f32(ptr.op_deref(), t) {
                    break;
                }
            }
            UnalignedSlot_f32_Reference::op_assign(&mut __last.op_deref(), t);
        }
    }
}

#[inline]
pub unsafe fn __sift_up_a7b1(
    __first: UnalignedSlot_i32,
    mut __last: UnalignedSlot_i32,
    __comp: *mut __less,
    mut __len: i32,
) {
    if __len > 1 {
        __len = __len.wrapping_sub(2) / 2;
        let mut ptr: UnalignedSlot_i32 = __first.base.op_add(__len as u32);
        let a_1 = ptr.op_deref();
        let a_2 = (*SlotBase_UnalignedSlot_i32_i32_1::op_dec(&raw mut __last.base)).op_deref();
        if (*__comp).__Cr_call_Reference_Reference_Reference_ref_Reference_ref_const_42_ad3ba(a_1, a_2) {
            let t: i32 = _IterOps__ClassicAlgPolicy::__iter_move_UnalignedSlot_i32_ref_0(__last).to_i32();
            loop {
                UnalignedSlot_i32_Reference::op_assign_Reference_ref(
                    &mut __last.op_deref(),
                    _IterOps__ClassicAlgPolicy::__iter_move_UnalignedSlot_i32_ref_0(ptr),
                );
                __last = ptr;
                if __len == 0 {
                    break;
                }
                __len = __len.wrapping_sub(1) / 2;
                ptr = __first.base.op_add(__len as u32);
                if !(*__comp).call_Reference_i32(ptr.op_deref(), t) {
                    break;
                }
            }
            UnalignedSlot_i32_Reference::op_assign(&mut __last.op_deref(), t);
        }
    }
}

#[inline]
pub unsafe fn __sift_up_b4d3(
    __first: UnalignedSlot_isize,
    mut __last: UnalignedSlot_isize,
    __comp: *mut __less,
    mut __len: i32,
) {
    if __len > 1 {
        __len = __len.wrapping_sub(2) / 2;
        let mut ptr: UnalignedSlot_isize = __first.base.op_add(__len as u32);
        let a_1 = ptr.op_deref();
        let a_2 = (*SlotBase_UnalignedSlot_isize_isize_1::op_dec(&raw mut __last.base)).op_deref();
        if (*__comp).__Cr_call_Reference_Reference_Reference_ref_Reference_ref_const_42_788b8(a_1, a_2) {
            let t: isize = _IterOps__ClassicAlgPolicy::__iter_move_UnalignedSlot_isize_ref_0(__last).to_isize();
            loop {
                UnalignedSlot_isize_Reference::op_assign_Reference_ref(
                    &mut __last.op_deref(),
                    _IterOps__ClassicAlgPolicy::__iter_move_UnalignedSlot_isize_ref_0(ptr),
                );
                __last = ptr;
                if __len == 0 {
                    break;
                }
                __len = __len.wrapping_sub(1) / 2;
                ptr = __first.base.op_add(__len as u32);
                if !(*__comp).call_Reference_isize(ptr.op_deref(), t) {
                    break;
                }
            }
            UnalignedSlot_isize_Reference::op_assign(&mut __last.op_deref(), t);
        }
    }
}

#[inline]
pub unsafe fn __sift_up_ae17(
    __first: UnalignedSlot_i16,
    mut __last: UnalignedSlot_i16,
    __comp: *mut __less,
    mut __len: i32,
) {
    if __len > 1 {
        __len = __len.wrapping_sub(2) / 2;
        let mut ptr: UnalignedSlot_i16 = __first.base.op_add(__len as u32);
        let a_1 = ptr.op_deref();
        let a_2 = (*SlotBase_UnalignedSlot_i16_i16_1::op_dec(&raw mut __last.base)).op_deref();
        if (*__comp).__Cr_call_Reference_Reference_Reference_ref_Reference_ref_const_42_b39f9(a_1, a_2) {
            let t: i16 = _IterOps__ClassicAlgPolicy::__iter_move_UnalignedSlot_i16_ref_0(__last).to_i16();
            loop {
                UnalignedSlot_i16_Reference::op_assign_Reference_ref(
                    &mut __last.op_deref(),
                    _IterOps__ClassicAlgPolicy::__iter_move_UnalignedSlot_i16_ref_0(ptr),
                );
                __last = ptr;
                if __len == 0 {
                    break;
                }
                __len = __len.wrapping_sub(1) / 2;
                ptr = __first.base.op_add(__len as u32);
                if !(*__comp).call_Reference_i16(ptr.op_deref(), t) {
                    break;
                }
            }
            UnalignedSlot_i16_Reference::op_assign(&mut __last.op_deref(), t);
        }
    }
}

#[inline]
pub unsafe fn __sift_up_a5db(
    __first: UnalignedSlot_i8,
    mut __last: UnalignedSlot_i8,
    __comp: *mut __less,
    mut __len: i32,
) {
    if __len > 1 {
        __len = __len.wrapping_sub(2) / 2;
        let mut ptr: UnalignedSlot_i8 = __first.base.op_add(__len as u32);
        let a_1 = ptr.op_deref();
        let a_2 = (*SlotBase_UnalignedSlot_i8_i8_1::op_dec(&raw mut __last.base)).op_deref();
        if (*__comp).__Cr_call_Reference_Reference_Reference_ref_Reference_ref_const_42_696a5(a_1, a_2) {
            let t: i8 = _IterOps__ClassicAlgPolicy::__iter_move_UnalignedSlot_i8_ref_0(__last).to_i8();
            loop {
                UnalignedSlot_i8_Reference::op_assign_Reference_ref(
                    &mut __last.op_deref(),
                    _IterOps__ClassicAlgPolicy::__iter_move_UnalignedSlot_i8_ref_0(ptr),
                );
                __last = ptr;
                if __len == 0 {
                    break;
                }
                __len = __len.wrapping_sub(1) / 2;
                ptr = __first.base.op_add(__len as u32);
                if !(*__comp).call_Reference_i8(ptr.op_deref(), t) {
                    break;
                }
            }
            UnalignedSlot_i8_Reference::op_assign(&mut __last.op_deref(), t);
        }
    }
}

#[inline]
pub unsafe fn __sift_up_2166(
    __first: UnalignedSlot_u8,
    mut __last: UnalignedSlot_u8,
    __comp: *mut __less,
    mut __len: i32,
) {
    if __len > 1 {
        __len = __len.wrapping_sub(2) / 2;
        let mut ptr: UnalignedSlot_u8 = __first.base.op_add(__len as u32);
        let a_1 = ptr.op_deref();
        let a_2 = (*SlotBase_UnalignedSlot_u8_u8_1::op_dec(&raw mut __last.base)).op_deref();
        if (*__comp).__Cr_call_Reference_Reference_Reference_ref_Reference_ref_const_42_0e3a8(a_1, a_2) {
            let t: u8 = _IterOps__ClassicAlgPolicy::__iter_move_UnalignedSlot_u8_ref_0(__last).to_u8();
            loop {
                UnalignedSlot_u8_Reference::op_assign_Reference_ref(
                    &mut __last.op_deref(),
                    _IterOps__ClassicAlgPolicy::__iter_move_UnalignedSlot_u8_ref_0(ptr),
                );
                __last = ptr;
                if __len == 0 {
                    break;
                }
                __len = __len.wrapping_sub(1) / 2;
                ptr = __first.base.op_add(__len as u32);
                if !(*__comp).call_Reference_u8(ptr.op_deref(), t) {
                    break;
                }
            }
            UnalignedSlot_u8_Reference::op_assign(&mut __last.op_deref(), t);
        }
    }
}

#[inline]
pub unsafe fn __sift_up_dd50(
    __first: UnalignedSlot_u32,
    mut __last: UnalignedSlot_u32,
    __comp: *mut __less,
    mut __len: i32,
) {
    if __len > 1 {
        __len = __len.wrapping_sub(2) / 2;
        let mut ptr: UnalignedSlot_u32 = __first.base.op_add(__len as u32);
        let a_1 = ptr.op_deref();
        let a_2 = (*SlotBase_UnalignedSlot_u32_u32_1::op_dec(&raw mut __last.base)).op_deref();
        if (*__comp).__Cr_call_Reference_Reference_Reference_ref_Reference_ref_const_42_7fa2b(a_1, a_2) {
            let t: u32 = _IterOps__ClassicAlgPolicy::__iter_move_UnalignedSlot_u32_ref_0(__last).to_u32();
            loop {
                UnalignedSlot_u32_Reference::op_assign_Reference_ref(
                    &mut __last.op_deref(),
                    _IterOps__ClassicAlgPolicy::__iter_move_UnalignedSlot_u32_ref_0(ptr),
                );
                __last = ptr;
                if __len == 0 {
                    break;
                }
                __len = __len.wrapping_sub(1) / 2;
                ptr = __first.base.op_add(__len as u32);
                if !(*__comp).call_Reference_u32(ptr.op_deref(), t) {
                    break;
                }
            }
            UnalignedSlot_u32_Reference::op_assign(&mut __last.op_deref(), t);
        }
    }
}

#[inline]
pub unsafe fn __sift_up_727c(
    __first: UnalignedSlot_usize,
    mut __last: UnalignedSlot_usize,
    __comp: *mut __less,
    mut __len: i32,
) {
    if __len > 1 {
        __len = __len.wrapping_sub(2) / 2;
        let mut ptr: UnalignedSlot_usize = __first.base.op_add(__len as u32);
        let a_1 = ptr.op_deref();
        let a_2 = (*SlotBase_UnalignedSlot_usize_usize_1::op_dec(&raw mut __last.base)).op_deref();
        if (*__comp).__Cr_call_Reference_Reference_Reference_ref_Reference_ref_const_42_6b627(a_1, a_2) {
            let t: usize = _IterOps__ClassicAlgPolicy::__iter_move_UnalignedSlot_usize_ref_0(__last).to_usize();
            loop {
                UnalignedSlot_usize_Reference::op_assign_Reference_ref(
                    &mut __last.op_deref(),
                    _IterOps__ClassicAlgPolicy::__iter_move_UnalignedSlot_usize_ref_0(ptr),
                );
                __last = ptr;
                if __len == 0 {
                    break;
                }
                __len = __len.wrapping_sub(1) / 2;
                ptr = __first.base.op_add(__len as u32);
                if !(*__comp).call_Reference_usize(ptr.op_deref(), t) {
                    break;
                }
            }
            UnalignedSlot_usize_Reference::op_assign(&mut __last.op_deref(), t);
        }
    }
}

#[inline]
pub unsafe fn __sift_up_0144(
    __first: UnalignedSlot_u16,
    mut __last: UnalignedSlot_u16,
    __comp: *mut __less,
    mut __len: i32,
) {
    if __len > 1 {
        __len = __len.wrapping_sub(2) / 2;
        let mut ptr: UnalignedSlot_u16 = __first.base.op_add(__len as u32);
        let a_1 = ptr.op_deref();
        let a_2 = (*SlotBase_UnalignedSlot_u16_u16_1::op_dec(&raw mut __last.base)).op_deref();
        if (*__comp).__Cr_call_Reference_Reference_Reference_ref_Reference_ref_const_42_548d6(a_1, a_2) {
            let t: u16 = _IterOps__ClassicAlgPolicy::__iter_move_UnalignedSlot_u16_ref_0(__last).to_u16();
            loop {
                UnalignedSlot_u16_Reference::op_assign_Reference_ref(
                    &mut __last.op_deref(),
                    _IterOps__ClassicAlgPolicy::__iter_move_UnalignedSlot_u16_ref_0(ptr),
                );
                __last = ptr;
                if __len == 0 {
                    break;
                }
                __len = __len.wrapping_sub(1) / 2;
                ptr = __first.base.op_add(__len as u32);
                if !(*__comp).call_Reference_u16(ptr.op_deref(), t) {
                    break;
                }
            }
            UnalignedSlot_u16_Reference::op_assign(&mut __last.op_deref(), t);
        }
    }
}

#[inline]
pub unsafe fn __sift_up_1903(
    __first: *mut *mut ObjectData,
    mut __last: *mut *mut ObjectData,
    __comp: *mut __less,
    mut __len: isize,
) {
    if __len > 1 {
        __len = __len.wrapping_sub(2) / 2;
        let mut ptr: *mut *mut ObjectData = __first.offset(__len);
        let p_1 = ptr as *const *mut ObjectData;
        __last = __last.sub(1);
        let p_2 = __last as *const *mut ObjectData;
        if (*__comp).call_ObjectData_ptr_ObjectData_ptr(*p_1, *p_2) {
            let t = *_IterOps__ClassicAlgPolicy::__iter_move_ObjectData_ptr_ptr_ref_0(__last);
            loop {
                *__last = *_IterOps__ClassicAlgPolicy::__iter_move_ObjectData_ptr_ptr_ref_0(ptr);
                __last = ptr;
                if __len == 0 {
                    break;
                }
                __len = __len.wrapping_sub(1) / 2;
                ptr = __first.offset(__len);
                if !(*__comp).call_ObjectData_ptr_ObjectData_ptr(*ptr, t) {
                    break;
                }
            }
            *__last = t;
        }
    }
}

#[inline]
pub unsafe fn __sift_up_3d23(
    __first: __wrap_iter_BigUnit_ptr,
    mut __last: __wrap_iter_BigUnit_ptr,
    __comp: *mut less_BigUnit,
    mut __len: isize,
) {
    if __len > 1 {
        __len = __len.wrapping_sub(2) / 2;
        let mut ptr: __wrap_iter_BigUnit_ptr = __first.op_add(__len);
        let p_1 = ptr.op_deref() as *const CompilationUnitQueues_BigUnit;
        let p_2 =
            (*__wrap_iter_BigUnit_ptr::op_dec(&raw mut __last)).op_deref() as *const CompilationUnitQueues_BigUnit;
        if (*__comp).call(*p_1, *p_2) {
            let t = *_IterOps__ClassicAlgPolicy::__iter_move___wrap_iter_BigUnit_ptr_ref_0(__last);
            loop {
                *__last.op_deref() = *_IterOps__ClassicAlgPolicy::__iter_move___wrap_iter_BigUnit_ptr_ref_0(ptr);
                __last = ptr;
                if __len == 0 {
                    break;
                }
                __len = __len.wrapping_sub(1) / 2;
                ptr = __first.op_add(__len);
                if !(*__comp).call(*ptr.op_deref(), t) {
                    break;
                }
            }
            *__last.op_deref() = t;
        }
    }
}

#[inline]
pub unsafe fn __sift_up_1c49(
    __first: __wrap_iter_NonblockingPriorityUnit_ptr,
    mut __last: __wrap_iter_NonblockingPriorityUnit_ptr,
    __comp: *mut less_NonblockingPriorityUnit,
    mut __len: isize,
) {
    if __len > 1 {
        __len = __len.wrapping_sub(2) / 2;
        let mut ptr: __wrap_iter_NonblockingPriorityUnit_ptr = __first.op_add(__len);
        let p_1 = ptr.op_deref() as *const CompilationUnitQueues_NonblockingPriorityUnit;
        let p_2 = (*__wrap_iter_NonblockingPriorityUnit_ptr::op_dec(&raw mut __last)).op_deref()
            as *const CompilationUnitQueues_NonblockingPriorityUnit;
        if (*__comp).call(*p_1, *p_2) {
            let t = *_IterOps__ClassicAlgPolicy::__iter_move_21d4(__last);
            loop {
                *__last.op_deref() = *_IterOps__ClassicAlgPolicy::__iter_move_21d4(ptr);
                __last = ptr;
                if __len == 0 {
                    break;
                }
                __len = __len.wrapping_sub(1) / 2;
                ptr = __first.op_add(__len);
                if !(*__comp).call(*ptr.op_deref(), t) {
                    break;
                }
            }
            *__last.op_deref() = t;
        }
    }
}

#[inline]
pub unsafe fn __sift_up_449a(
    __first: *mut *mut Capture,
    mut __last: *mut *mut Capture,
    __comp: *mut CaptureIndexLess,
    mut __len: isize,
) {
    if __len > 1 {
        __len = __len.wrapping_sub(2) / 2;
        let mut ptr: *mut *mut Capture = __first.offset(__len);
        let a_1 = *ptr as *const Capture;
        __last = __last.sub(1);
        let a_2 = *__last as *const Capture;
        if (*__comp).call(a_1, a_2) {
            let t = *_IterOps__ClassicAlgPolicy::__iter_move_Capture_ptr_ptr_ref_0(__last);
            loop {
                *__last = *_IterOps__ClassicAlgPolicy::__iter_move_Capture_ptr_ptr_ref_0(ptr);
                __last = ptr;
                if __len == 0 {
                    break;
                }
                __len = __len.wrapping_sub(1) / 2;
                ptr = __first.offset(__len);
                if !(*__comp).call(*ptr, t) {
                    break;
                }
            }
            *__last = t;
        }
    }
}

#[inline]
pub unsafe fn __sift_up_1841(
    __first: AtomicSlot,
    mut __last: AtomicSlot,
    __comp: *mut EnumIndexComparator_GlobalDictionary,
    mut __len: i32,
) {
    if __len > 1 {
        __len = __len.wrapping_sub(2) / 2;
        let mut ptr: AtomicSlot = __first.base.op_add(__len as u32);
        if EnumIndexComparator_GlobalDictionary::call(
            __comp,
            ptr.op_deref().to_u32(),
            (*SlotBase_AtomicSlot_u32_4::op_dec(&raw mut __last.base)).op_deref().to_u32(),
        ) {
            let t: u32 = _IterOps__ClassicAlgPolicy::__iter_move_AtomicSlot_ref_0(__last).to_u32();
            loop {
                AtomicSlot_Reference::op_assign_Reference_ref(
                    &mut __last.op_deref(),
                    _IterOps__ClassicAlgPolicy::__iter_move_AtomicSlot_ref_0(ptr),
                );
                __last = ptr;
                if __len == 0 {
                    break;
                }
                __len = __len.wrapping_sub(1) / 2;
                ptr = __first.base.op_add(__len as u32);
                if !EnumIndexComparator_GlobalDictionary::call(__comp, ptr.op_deref().to_u32(), t) {
                    break;
                }
            }
            AtomicSlot_Reference::op_assign(&mut __last.op_deref(), t);
        }
    }
}

#[inline]
pub unsafe fn __sift_up_b73d(
    __first: AtomicSlot,
    mut __last: AtomicSlot,
    __comp: *mut EnumIndexComparator_NameDictionary,
    mut __len: i32,
) {
    if __len > 1 {
        __len = __len.wrapping_sub(2) / 2;
        let mut ptr: AtomicSlot = __first.base.op_add(__len as u32);
        if EnumIndexComparator_NameDictionary::call(
            __comp,
            ptr.op_deref().to_u32(),
            (*SlotBase_AtomicSlot_u32_4::op_dec(&raw mut __last.base)).op_deref().to_u32(),
        ) {
            let t: u32 = _IterOps__ClassicAlgPolicy::__iter_move_AtomicSlot_ref_0(__last).to_u32();
            loop {
                AtomicSlot_Reference::op_assign_Reference_ref(
                    &mut __last.op_deref(),
                    _IterOps__ClassicAlgPolicy::__iter_move_AtomicSlot_ref_0(ptr),
                );
                __last = ptr;
                if __len == 0 {
                    break;
                }
                __len = __len.wrapping_sub(1) / 2;
                ptr = __first.base.op_add(__len as u32);
                if !EnumIndexComparator_NameDictionary::call(__comp, ptr.op_deref().to_u32(), t) {
                    break;
                }
            }
            AtomicSlot_Reference::op_assign(&mut __last.op_deref(), t);
        }
    }
}

#[inline]
pub unsafe fn __sift_up_93de(
    __first: *mut *mut LiveRange,
    mut __last: *mut *mut LiveRange,
    __comp: *mut LinearScanAllocator_InactiveLiveRangeOrdering,
    mut __len: isize,
) {
    if __len > 1 {
        __len = __len.wrapping_sub(2) / 2;
        let mut ptr: *mut *mut LiveRange = __first.offset(__len);
        let a_1 = *ptr as *const LiveRange;
        __last = __last.sub(1);
        let a_2 = *__last as *const LiveRange;
        if (*__comp).call(a_1, a_2) {
            let t = *_IterOps__ClassicAlgPolicy::__iter_move_LiveRange_ptr_ptr_ref_0(__last);
            loop {
                *__last = *_IterOps__ClassicAlgPolicy::__iter_move_LiveRange_ptr_ptr_ref_0(ptr);
                __last = ptr;
                if __len == 0 {
                    break;
                }
                __len = __len.wrapping_sub(1) / 2;
                ptr = __first.offset(__len);
                if !(*__comp).call(*ptr, t) {
                    break;
                }
            }
            *__last = t;
        }
    }
}

#[inline]
pub unsafe fn __sift_up_efe4(
    __first: *mut *mut TopLevelLiveRange,
    mut __last: *mut *mut TopLevelLiveRange,
    __comp: *mut LiveRangeOrdering,
    mut __len: isize,
) {
    if __len > 1 {
        __len = __len.wrapping_sub(2) / 2;
        let mut ptr: *mut *mut TopLevelLiveRange = __first.offset(__len);
        let a_1 = *ptr as *const LiveRange;
        __last = __last.sub(1);
        let a_2 = *__last as *const LiveRange;
        if (*__comp).call(a_1, a_2) {
            let t = *_IterOps__ClassicAlgPolicy::__iter_move_TopLevelLiveRange_ptr_ptr_ref_0(__last);
            loop {
                *__last = *_IterOps__ClassicAlgPolicy::__iter_move_TopLevelLiveRange_ptr_ptr_ref_0(ptr);
                __last = ptr;
                if __len == 0 {
                    break;
                }
                __len = __len.wrapping_sub(1) / 2;
                ptr = __first.offset(__len);
                if !(*__comp).call(*ptr as *const LiveRange, t as *const LiveRange) {
                    break;
                }
            }
            *__last = t;
        }
    }
}

#[inline]
pub unsafe fn __sift_up_ddb5(
    __first: *mut *mut MaglevCallSiteInfo,
    mut __last: *mut *mut MaglevCallSiteInfo,
    __comp: *mut MaglevCallSiteInfoCompare,
    mut __len: isize,
) {
    if __len > 1 {
        __len = __len.wrapping_sub(2) / 2;
        let mut ptr: *mut *mut MaglevCallSiteInfo = __first.offset(__len);
        if MaglevCallSiteInfoCompare::call(__comp, *ptr, *{
            __last = __last.sub(1);
            __last
        }) {
            let t = *_IterOps__ClassicAlgPolicy::__iter_move_MaglevCallSiteInfo_ptr_ptr_ref_0(__last);
            loop {
                *__last = *_IterOps__ClassicAlgPolicy::__iter_move_MaglevCallSiteInfo_ptr_ptr_ref_0(ptr);
                __last = ptr;
                if __len == 0 {
                    break;
                }
                __len = __len.wrapping_sub(1) / 2;
                ptr = __first.offset(__len);
                if !MaglevCallSiteInfoCompare::call(__comp, *ptr, t) {
                    break;
                }
            }
            *__last = t;
        }
    }
}

#[inline]
pub unsafe fn __sift_up_cfcb(
    __first: __wrap_iter_InliningTree_ptr_ptr,
    mut __last: __wrap_iter_InliningTree_ptr_ptr,
    __comp: *mut TreeNodeOrdering,
    mut __len: isize,
) {
    if __len > 1 {
        __len = __len.wrapping_sub(2) / 2;
        let mut ptr: __wrap_iter_InliningTree_ptr_ptr = __first.op_add(__len);
        if TreeNodeOrdering::call(
            __comp,
            *ptr.op_deref(),
            *(*__wrap_iter_InliningTree_ptr_ptr::op_dec(&raw mut __last)).op_deref(),
        ) {
            let t = *_IterOps__ClassicAlgPolicy::__iter_move_8b2d(__last);
            loop {
                *__last.op_deref() = *_IterOps__ClassicAlgPolicy::__iter_move_8b2d(ptr);
                __last = ptr;
                if __len == 0 {
                    break;
                }
                __len = __len.wrapping_sub(1) / 2;
                ptr = __first.op_add(__len);
                if !TreeNodeOrdering::call(__comp, *ptr.op_deref(), t) {
                    break;
                }
            }
            *__last.op_deref() = t;
        }
    }
}

#[inline]
pub unsafe fn __sift_up_d18e(
    __first: __wrap_iter_DelayedEntry_ptr,
    mut __last: __wrap_iter_DelayedEntry_ptr,
    __comp: *mut DefaultForegroundTaskRunner_DelayedEntryCompare,
    mut __len: isize,
) {
    if __len > 1 {
        __len = __len.wrapping_sub(2) / 2;
        let mut ptr: __wrap_iter_DelayedEntry_ptr = __first.op_add(__len);
        let a_1 = ptr.op_deref() as *const DefaultForegroundTaskRunner_DelayedEntry;
        let a_2 = (*__wrap_iter_DelayedEntry_ptr::op_dec(&raw mut __last)).op_deref()
            as *const DefaultForegroundTaskRunner_DelayedEntry;
        if (*__comp).call(a_1, a_2) {
            let mut t =
                DefaultForegroundTaskRunner_DelayedEntry::new(_IterOps__ClassicAlgPolicy::__iter_move_60c4(__last));
            let ___t = rt::guard(&raw mut t);
            loop {
                DefaultForegroundTaskRunner_DelayedEntry::op_assign(
                    __last.op_deref(),
                    _IterOps__ClassicAlgPolicy::__iter_move_60c4(ptr),
                );
                __last = ptr;
                if __len == 0 {
                    break;
                }
                __len = __len.wrapping_sub(1) / 2;
                ptr = __first.op_add(__len);
                if !(*__comp).call(ptr.op_deref(), &raw const t) {
                    break;
                }
            }
            DefaultForegroundTaskRunner_DelayedEntry::op_assign(__last.op_deref(), &raw mut t);
        }
    }
}

#[inline]
pub unsafe fn __sift_up__RangeAlgPolicy_157e(
    __first: *mut LoopInfo,
    mut __last: *mut LoopInfo,
    __comp: *mut _ProjectedPred_less_member,
    mut __len: isize,
) {
    if __len > 1 {
        __len = __len.wrapping_sub(2) / 2;
        let mut ptr: *mut LoopInfo = __first.offset(__len);
        if _ProjectedPred_less_member::call_LoopInfo_ref_LoopInfo_ref(__comp, ptr, {
            __last = __last.sub(1);
            __last
        }) {
            let mut t = rt::room!(LoopInfo);
            LoopInfo::ctor(&raw mut t, _IterOps__RangeAlgPolicy::__iter_move.call_LoopInfo_ptr_ref(__last));
            loop {
                LoopInfo::op_assign(__last, _IterOps__RangeAlgPolicy::__iter_move.call_LoopInfo_ptr_ref(ptr));
                __last = ptr;
                if __len == 0 {
                    break;
                }
                __len = __len.wrapping_sub(1) / 2;
                ptr = __first.offset(__len);
                if !_ProjectedPred_less_member::call_LoopInfo_ref_LoopInfo_ref(__comp, ptr, &raw mut t) {
                    break;
                }
            }
            LoopInfo::op_assign(__last, &raw mut t);
        }
    }
}

#[inline]
pub unsafe fn __sift_up__RangeAlgPolicy_0c11(
    __first: *mut i32,
    mut __last: *mut i32,
    __comp: *mut greater_i32,
    mut __len: isize,
) {
    if __len > 1 {
        __len = __len.wrapping_sub(2) / 2;
        let mut ptr: *mut i32 = __first.offset(__len);
        let p_1 = ptr as *const i32;
        __last = __last.sub(1);
        let p_2 = __last as *const i32;
        if (*__comp).call(*p_1, *p_2) {
            let t =
                *_IterOps__RangeAlgPolicy::__iter_move.__iter_move_call_i32_ptr_ref_i32_ptr_ref_const_73_28818(__last);
            loop {
                *__last =
                    *_IterOps__RangeAlgPolicy::__iter_move.__iter_move_call_i32_ptr_ref_i32_ptr_ref_const_73_28818(ptr);
                __last = ptr;
                if __len == 0 {
                    break;
                }
                __len = __len.wrapping_sub(1) / 2;
                ptr = __first.offset(__len);
                if !(*__comp).call(*ptr, t) {
                    break;
                }
            }
            *__last = t;
        }
    }
}

#[inline]
pub unsafe fn __push_heap_51dd(
    __first: __wrap_iter_BigUnit_ptr,
    __last: __wrap_iter_BigUnit_ptr,
    __comp: *mut less_BigUnit,
) {
    let len = op_sub_BigUnit_ptr(__last, __first);
    __sift_up_3d23(__first, __last, __comp, len);
}

#[inline]
pub unsafe fn __push_heap_1811(
    __first: __wrap_iter_NonblockingPriorityUnit_ptr,
    __last: __wrap_iter_NonblockingPriorityUnit_ptr,
    __comp: *mut less_NonblockingPriorityUnit,
) {
    let len = op_sub_NonblockingPriorityUnit_ptr(__last, __first);
    __sift_up_1c49(__first, __last, __comp, len);
}

#[inline]
pub unsafe fn __push_heap_7c55(
    __first: __wrap_iter_InliningTree_ptr_ptr,
    __last: __wrap_iter_InliningTree_ptr_ptr,
    __comp: *mut TreeNodeOrdering,
) {
    let len = op_sub_InliningTree_ptr_ptr(__last, __first);
    __sift_up_cfcb(__first, __last, __comp, len);
}

#[inline]
pub unsafe fn __push_heap_7e38(
    __first: __wrap_iter_DelayedEntry_ptr,
    __last: __wrap_iter_DelayedEntry_ptr,
    __comp: *mut DefaultForegroundTaskRunner_DelayedEntryCompare,
) {
    let len = op_sub_DelayedEntry_ptr(__last, __first);
    __sift_up_d18e(__first, __last, __comp, len);
}

#[inline]
pub unsafe fn __push_heap_038c(
    __first: *mut *mut MaglevCallSiteInfo,
    __last: *mut *mut MaglevCallSiteInfo,
    __comp: *mut MaglevCallSiteInfoCompare,
) {
    let len: isize = rt::ptr_diff(__last, __first);
    __sift_up_ddb5(__first, __last, __comp, len);
}

#[inline]
pub unsafe fn push_heap_97ba(
    __first: __wrap_iter_BigUnit_ptr,
    __last: __wrap_iter_BigUnit_ptr,
    mut __comp: less_BigUnit,
) {
    __push_heap_51dd(__first, __last, &raw mut __comp);
}

#[inline]
pub unsafe fn push_heap_e1ed(
    __first: __wrap_iter_NonblockingPriorityUnit_ptr,
    __last: __wrap_iter_NonblockingPriorityUnit_ptr,
    mut __comp: less_NonblockingPriorityUnit,
) {
    __push_heap_1811(__first, __last, &raw mut __comp);
}

#[inline]
pub unsafe fn push_heap_d5cc(
    __first: __wrap_iter_InliningTree_ptr_ptr,
    __last: __wrap_iter_InliningTree_ptr_ptr,
    mut __comp: TreeNodeOrdering,
) {
    __push_heap_7c55(__first, __last, &raw mut __comp);
}

#[inline]
pub unsafe fn push_heap_a99c(
    __first: __wrap_iter_DelayedEntry_ptr,
    __last: __wrap_iter_DelayedEntry_ptr,
    mut __comp: DefaultForegroundTaskRunner_DelayedEntryCompare,
) {
    __push_heap_7e38(__first, __last, &raw mut __comp);
}

#[inline]
pub unsafe fn push_heap_bf17(
    __first: *mut *mut MaglevCallSiteInfo,
    __last: *mut *mut MaglevCallSiteInfo,
    mut __comp: MaglevCallSiteInfoCompare,
) {
    __push_heap_038c(__first, __last, &raw mut __comp);
}
