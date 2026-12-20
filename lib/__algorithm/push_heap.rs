//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__algorithm/push_heap.h

use crate::lib::__algorithm::comp::__Cr___less_9257e;
use crate::lib::__algorithm::iterator_operations::{_IterOps__ClassicAlgPolicy, _IterOps__RangeAlgPolicy};
use crate::lib::__algorithm::make_projected::_ProjectedPred_less_member;
use crate::lib::__functional::operations::{__Cr_less_755af, greater};
use crate::lib::__iterator::wrap_iter::{__Cr_op_sub_T_T_218_cf9af, __wrap_iter};
use crate::lib::__memory::unique_ptr::unique_ptr_WasmCode;
use crate::lib::__utility::pair::pair;
use crate::lib::deque::{__deque_iterator_31f5, __deque_iterator_933d};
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
    internal_kSlotDataSize_4d82c, internal_kSlotDataSize_e5c4a,
};
use crate::src::objects::slots_atomic::{AtomicSlot, AtomicSlot_Reference};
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
pub unsafe fn __sift_up_9a4f(
    __first: *mut FastIterateArray_Entry,
    mut __last: *mut FastIterateArray_Entry,
    __comp: *mut FastIterateArray_Lambda,
    mut __len: isize,
) {
    if __len > 1 {
        __len = __len.wrapping_sub(2) / 2;
        let mut ptr = __first.offset(__len);
        let p_1 = ptr as *const FastIterateArray_Entry;
        __last = __last.sub(1);
        let p_2 = __last as *const FastIterateArray_Entry;
        if FastIterateArray_Lambda::call(__comp, *p_1, *p_2) {
            let t = *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<FastIterateArray_Entry>(__last);
            loop {
                *__last = *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<FastIterateArray_Entry>(ptr);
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
        let mut ptr = __first.op_add::<64>(__len);
        if OptimizingCompileOutputQueue_InstallGeneratedBuiltins_Lambda::call(
            __comp,
            *ptr.op_deref(),
            *(*__deque_iterator_31f5::op_dec::<64>(&raw mut __last)).op_deref(),
        ) {
            let t = *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_c7bf3::<TurbofanCompilationJob>(__last);
            loop {
                *__last.op_deref() =
                    *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_c7bf3::<TurbofanCompilationJob>(ptr);
                __last = ptr;
                if __len == 0 {
                    break;
                }
                __len = __len.wrapping_sub(1) / 2;
                ptr = __first.op_add::<64>(__len);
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
        let mut ptr = __first.op_add::<64>(__len);
        if CodeGenerator_AssembleCode_Lambda::call(
            __comp,
            *ptr.op_deref(),
            *(*__deque_iterator_933d::op_dec::<64>(&raw mut __last)).op_deref(),
        ) {
            let t = *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_c7bf3::<DeoptimizationExit>(__last);
            loop {
                *__last.op_deref() =
                    *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_c7bf3::<DeoptimizationExit>(ptr);
                __last = ptr;
                if __len == 0 {
                    break;
                }
                __len = __len.wrapping_sub(1) / 2;
                ptr = __first.op_add::<64>(__len);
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
        let mut ptr = __first.offset(__len);
        if PendingDependencies_InstallAllPredictable_Lambda::call(__comp, *ptr, *{
            __last = __last.sub(1);
            __last
        }) {
            let t =
                *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<*const TemplateHashMapEntry_d008>(__last);
            loop {
                *__last =
                    *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<*const TemplateHashMapEntry_d008>(ptr);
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
        let mut ptr = __first.offset(__len);
        if GraphBuilder_Run_Lambda::call(__comp, *ptr as usize, *{
            __last = __last.sub(1);
            __last
        } as usize)
        {
            let t = *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<i32>(__last);
            loop {
                *__last = *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<i32>(ptr);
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
    __first: *mut pair<usize, u32>,
    mut __last: *mut pair<usize, u32>,
    __comp: *mut op_shl_Lambda_307,
    mut __len: isize,
) {
    if __len > 1 {
        __len = __len.wrapping_sub(2) / 2;
        let mut ptr = __first.offset(__len);
        if op_shl_Lambda_307::call(__comp, *ptr, *{
            __last = __last.sub(1);
            __last
        }) {
            let mut t = *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<pair<usize, u32>>(__last);
            loop {
                pair::<usize, u32>::__Cr_op_assign_T_a1b69(
                    __last,
                    _IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<pair<usize, u32>>(ptr),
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
            pair::<usize, u32>::__Cr_op_assign_T_a1b69(__last, &raw mut t);
        }
    }
}

#[inline]
pub unsafe fn __sift_up_74a5(
    __first: *mut pair<*const rt::c_void, *const rt::c_void>,
    mut __last: *mut pair<*const rt::c_void, *const rt::c_void>,
    __comp: *mut TracedHandles_GetNodeBounds_Lambda,
    mut __len: isize,
) {
    if __len > 1 {
        __len = __len.wrapping_sub(2) / 2;
        let mut ptr = __first.offset(__len);
        let p_1 = ptr as *const pair<*const rt::c_void, *const rt::c_void>;
        __last = __last.sub(1);
        let p_2 = __last as *const pair<*const rt::c_void, *const rt::c_void>;
        if TracedHandles_GetNodeBounds_Lambda::call_b8ca(__comp, *p_1, *p_2) {
            let mut t = *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<
                pair<*const rt::c_void, *const rt::c_void>,
            >(__last);
            loop {
                pair::<*const rt::c_void, *const rt::c_void>::__Cr_op_assign_T_a1b69(
                    __last,
                    _IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<
                        pair<*const rt::c_void, *const rt::c_void>,
                    >(ptr),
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
            pair::<*const rt::c_void, *const rt::c_void>::__Cr_op_assign_T_a1b69(__last, &raw mut t);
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
        let mut ptr = __first.offset(__len);
        if PrepareForSweepVisitor_VisitNormalPageSpace_Lambda_927::call(__comp, *ptr, *{
            __last = __last.sub(1);
            __last
        }) {
            let t = *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<*mut BasePage>(__last);
            loop {
                *__last = *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<*mut BasePage>(ptr);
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
    __first: *mut pair<usize, *mut NormalPage>,
    mut __last: *mut pair<usize, *mut NormalPage>,
    __comp: *mut MarkCompactCollector_CollectEvacuationCandidates_Lambda,
    mut __len: isize,
) {
    if __len > 1 {
        __len = __len.wrapping_sub(2) / 2;
        let mut ptr = __first.offset(__len);
        let p_1 = ptr as *const pair<usize, *mut NormalPage>;
        __last = __last.sub(1);
        let p_2 = __last as *const pair<usize, *mut NormalPage>;
        if MarkCompactCollector_CollectEvacuationCandidates_Lambda::call(__comp, *p_1, *p_2) {
            let mut t =
                *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<pair<usize, *mut NormalPage>>(__last);
            loop {
                pair::<usize, *mut NormalPage>::__Cr_op_assign_T_a1b69(
                    __last,
                    _IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<pair<usize, *mut NormalPage>>(ptr),
                );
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
            pair::<usize, *mut NormalPage>::__Cr_op_assign_T_a1b69(__last, &raw mut t);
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
        let mut ptr = __first.offset(__len);
        if ObjectStats_PrintJSON_Lambda_call_vector_ObjectData_Lambda::call(__comp, ptr, {
            __last = __last.sub(1);
            __last
        }) {
            let t = *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<ObjectStats_ObjectData>(__last);
            loop {
                *__last = *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<ObjectStats_ObjectData>(ptr);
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
        let mut ptr = __first.offset(__len);
        if HighestPostDominatingHole_16_Lambda::call(__comp, *ptr, *{
            __last = __last.sub(1);
            __last
        }) {
            let t = *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<*mut ControlNode>(__last);
            loop {
                *__last = *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<*mut ControlNode>(ptr);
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
        let mut ptr = __first.base.internal_op_add_u32_const_32ef9(__len as u32);
        if SortIndices_Lambda::call(
            __comp,
            ptr.op_deref().to_u32(),
            (*SlotBase_AtomicSlot_u32_4::op_dec::<{ internal_kSlotDataSize_4d82c }>(
                &raw mut __last as *mut SlotBase_AtomicSlot_u32_4,
            ))
            .op_deref()
            .to_u32(),
        ) {
            let t = _IterOps__ClassicAlgPolicy::__iter_move_AtomicSlot_ref(__last).to_u32();
            loop {
                AtomicSlot_Reference::op_assign_Reference_ref(
                    &mut __last.op_deref(),
                    _IterOps__ClassicAlgPolicy::__iter_move_AtomicSlot_ref(ptr),
                );
                __last = ptr;
                if __len == 0 {
                    break;
                }
                __len = __len.wrapping_sub(1) / 2;
                ptr = __first.base.internal_op_add_u32_const_32ef9(__len as u32);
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
    __first: *mut Handle<String_>,
    mut __last: *mut Handle<String_>,
    __comp: *mut Module_GetModuleNamespace_Lambda,
    mut __len: isize,
) {
    if __len > 1 {
        __len = __len.wrapping_sub(2) / 2;
        let mut ptr = __first.offset(__len);
        if Module_GetModuleNamespace_Lambda::call(__comp, *ptr, *{
            __last = __last.sub(1);
            __last
        }) {
            let t = *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<Handle<String_>>(__last);
            loop {
                *__last = *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<Handle<String_>>(ptr);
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
        let mut ptr = __first.offset(__len);
        if CollectScopeTree_Lambda::call(__comp, *ptr, *{
            __last = __last.sub(1);
            __last
        }) {
            let t = *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<*mut Variable>(__last);
            loop {
                *__last = *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<*mut Variable>(ptr);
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
    __first: __wrap_iter<*mut u32>,
    mut __last: __wrap_iter<*mut u32>,
    __comp: *mut Serializer_OptimizeBackReferences_Lambda,
    mut __len: isize,
) {
    if __len > 1 {
        __len = __len.wrapping_sub(2) / 2;
        let mut ptr = __first.__Cr_op_add_isize_const_972f5(__len);
        if Serializer_OptimizeBackReferences_Lambda::call(
            __comp,
            *ptr.op_deref(),
            *(*__wrap_iter::<*mut u32>::__Cr_op_dec_62b7f(&raw mut __last)).op_deref(),
        ) {
            let t = *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_d367d::<u32>(__last);
            loop {
                *__last.op_deref() = *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_d367d::<u32>(ptr);
                __last = ptr;
                if __len == 0 {
                    break;
                }
                __len = __len.wrapping_sub(1) / 2;
                ptr = __first.__Cr_op_add_isize_const_972f5(__len);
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
        let mut ptr = __first.offset(__len);
        if BuiltinsSorter_SortClusters_Lambda_144::call(__comp, *ptr, *{
            __last = __last.sub(1);
            __last
        }) {
            let t = *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<*mut Cluster>(__last);
            loop {
                *__last = *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<*mut Cluster>(ptr);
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
        let mut ptr = __first.offset(__len);
        let p_1 = ptr as *const BuiltinsSorter_BuiltinDensitySlot;
        __last = __last.sub(1);
        let p_2 = __last as *const BuiltinsSorter_BuiltinDensitySlot;
        if BuiltinsSorter_InitializeClusters_Lambda::call(__comp, *p_1, *p_2) {
            let t =
                *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<BuiltinsSorter_BuiltinDensitySlot>(__last);
            loop {
                *__last =
                    *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<BuiltinsSorter_BuiltinDensitySlot>(ptr);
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
        let mut ptr = __first.offset(__len);
        if LiftoffStackSlots_SortInPushOrder_Lambda::call(__comp, ptr, {
            __last = __last.sub(1);
            __last
        }) {
            let t = *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<LiftoffStackSlots_Slot>(__last);
            loop {
                *__last = *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<LiftoffStackSlots_Slot>(ptr);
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
        let mut ptr = __first.offset(__len);
        let p_1 = ptr as *const unique_ptr_WasmCode;
        __last = __last.sub(1);
        let p_2 = __last as *const unique_ptr_WasmCode;
        if NativeModule_TransferNewOwnedCodeLocked_Lambda::call(__comp, *p_1, *p_2) {
            let mut t = unique_ptr_WasmCode::new(_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<
                unique_ptr_WasmCode,
            >(__last));
            let _t = rt::guard(&raw mut t);
            loop {
                unique_ptr_WasmCode::op_assign_unique_ptr_WasmCode_ref(
                    __last,
                    _IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<unique_ptr_WasmCode>(ptr),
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
            unique_ptr_WasmCode::op_assign_unique_ptr_WasmCode_ref(__last, &raw mut t);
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
        let mut ptr = __first.offset(__len);
        if ExternalReferenceList_ctor_Lambda::call(__comp, *ptr, *{
            __last = __last.sub(1);
            __last
        }) {
            let t = *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<u32>(__last);
            loop {
                *__last = *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<u32>(ptr);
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
pub unsafe fn __sift_up_WasmCode_ptr_ptr<T: Copy>(
    __first: *mut *mut WasmCode,
    mut __last: *mut *mut WasmCode,
    __comp: *mut WasmWrapperCache_Free_Lambda<T>,
    mut __len: isize,
) {
    if __len > 1 {
        __len = __len.wrapping_sub(2) / 2;
        let mut ptr = __first.offset(__len);
        if WasmWrapperCache_Free_Lambda::<T>::call(__comp, *ptr, *{
            __last = __last.sub(1);
            __last
        }) {
            let t = *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<*mut WasmCode>(__last);
            loop {
                *__last = *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<*mut WasmCode>(ptr);
                __last = ptr;
                if __len == 0 {
                    break;
                }
                __len = __len.wrapping_sub(1) / 2;
                ptr = __first.offset(__len);
                if !WasmWrapperCache_Free_Lambda::<T>::call(__comp, *ptr, t) {
                    break;
                }
            }
            *__last = t;
        }
    }
}

#[inline]
pub unsafe fn __Cr___sift_up_T_T_fn_ref_isize_32_b2c29<T: Copy>(
    __first: *mut T,
    mut __last: *mut T,
    __comp: *mut Option<unsafe fn(*const T, *const T) -> bool>,
    mut __len: isize,
) {
    if __len > 1 {
        __len = __len.wrapping_sub(2) / 2;
        let mut ptr = __first.offset(__len);
        if rt::known(*__comp)(ptr, {
            __last = __last.sub(1);
            __last
        }) {
            let t = *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<T>(__last);
            loop {
                *__last = *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<T>(ptr);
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
pub unsafe fn __sift_up_28ad(
    __first: *mut BreakLocation,
    mut __last: *mut BreakLocation,
    __comp: *mut Option<unsafe fn(*const BreakLocation, *const BreakLocation) -> bool>,
    mut __len: isize,
) {
    if __len > 1 {
        __len = __len.wrapping_sub(2) / 2;
        let mut ptr = __first.offset(__len);
        if rt::known(*__comp)(ptr, {
            __last = __last.sub(1);
            __last
        }) {
            let mut t = *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<BreakLocation>(__last);
            loop {
                BreakLocation::op_assign(
                    __last,
                    _IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<BreakLocation>(ptr),
                );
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
pub unsafe fn __Cr___sift_up_T_T_fn_ref_isize_32_8c271<T: Copy>(
    __first: *mut *mut T,
    mut __last: *mut *mut T,
    __comp: *mut Option<unsafe fn(*const T, *const T) -> bool>,
    mut __len: isize,
) {
    if __len > 1 {
        __len = __len.wrapping_sub(2) / 2;
        let mut ptr = __first.offset(__len);
        if rt::known(*__comp)(*ptr, *{
            __last = __last.sub(1);
            __last
        }) {
            let t = *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<*mut T>(__last);
            loop {
                *__last = *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<*mut T>(ptr);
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
pub unsafe fn __Cr___sift_up_T_T_fn_ref_isize_32_0b407<T: Copy>(
    __first: *mut T,
    mut __last: *mut T,
    __comp: *mut Option<unsafe fn(T, T) -> bool>,
    mut __len: isize,
) {
    if __len > 1 {
        __len = __len.wrapping_sub(2) / 2;
        let mut ptr = __first.offset(__len);
        if rt::known(*__comp)(*ptr, *{
            __last = __last.sub(1);
            __last
        }) {
            let t = *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<T>(__last);
            loop {
                *__last = *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<T>(ptr);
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
    __first: UnalignedSlot<f64>,
    mut __last: UnalignedSlot<f64>,
    __comp: *mut Option<unsafe fn(f64, f64) -> bool>,
    mut __len: i32,
) {
    if __len > 1 {
        __len = __len.wrapping_sub(2) / 2;
        let mut ptr = __first
            .base
            .internal_op_add_u32_const_e0e13::<{ SlotBase_UnalignedSlot_f64_f64_1::internal_kSlotDataSize_ae627 }>(
                __len as u32,
            );
        if rt::known(*__comp)(
            ptr.op_deref().to_f64(),
            (*SlotBase_UnalignedSlot_f64_f64_1::op_dec::<
                { SlotBase_UnalignedSlot_f64_f64_1::internal_kSlotDataSize_ae627 },
            >(&raw mut __last as *mut SlotBase_UnalignedSlot_f64_f64_1))
            .op_deref()
            .to_f64(),
        ) {
            let t = _IterOps__ClassicAlgPolicy::__iter_move_129::<f64>(__last).to_f64();
            loop {
                UnalignedSlot_Reference::<f64>::op_assign_Reference_ref(
                    &mut __last.op_deref(),
                    _IterOps__ClassicAlgPolicy::__iter_move_129::<f64>(ptr),
                );
                __last = ptr;
                if __len == 0 {
                    break;
                }
                __len = __len.wrapping_sub(1) / 2;
                ptr = __first.base.internal_op_add_u32_const_e0e13::<{ SlotBase_UnalignedSlot_f64_f64_1::internal_kSlotDataSize_ae627 }>(__len as u32);
                if !rt::known(*__comp)(ptr.op_deref().to_f64(), t) {
                    break;
                }
            }
            UnalignedSlot_Reference::<f64>::op_assign(&mut __last.op_deref(), t);
        }
    }
}

#[inline]
pub unsafe fn __sift_up_23b5(
    __first: UnalignedSlot<f32>,
    mut __last: UnalignedSlot<f32>,
    __comp: *mut Option<unsafe fn(f32, f32) -> bool>,
    mut __len: i32,
) {
    if __len > 1 {
        __len = __len.wrapping_sub(2) / 2;
        let mut ptr = __first
            .base
            .internal_op_add_u32_const_e0e13::<{ SlotBase_UnalignedSlot_f32_f32_1::internal_kSlotDataSize_f0f00 }>(
                __len as u32,
            );
        if rt::known(*__comp)(
            ptr.op_deref().to_f32(),
            (*SlotBase_UnalignedSlot_f32_f32_1::op_dec::<
                { SlotBase_UnalignedSlot_f32_f32_1::internal_kSlotDataSize_f0f00 },
            >(&raw mut __last as *mut SlotBase_UnalignedSlot_f32_f32_1))
            .op_deref()
            .to_f32(),
        ) {
            let t = _IterOps__ClassicAlgPolicy::__iter_move_129::<f32>(__last).to_f32();
            loop {
                UnalignedSlot_Reference::<f32>::op_assign_Reference_ref(
                    &mut __last.op_deref(),
                    _IterOps__ClassicAlgPolicy::__iter_move_129::<f32>(ptr),
                );
                __last = ptr;
                if __len == 0 {
                    break;
                }
                __len = __len.wrapping_sub(1) / 2;
                ptr = __first.base.internal_op_add_u32_const_e0e13::<{ SlotBase_UnalignedSlot_f32_f32_1::internal_kSlotDataSize_f0f00 }>(__len as u32);
                if !rt::known(*__comp)(ptr.op_deref().to_f32(), t) {
                    break;
                }
            }
            UnalignedSlot_Reference::<f32>::op_assign(&mut __last.op_deref(), t);
        }
    }
}

#[inline]
pub unsafe fn __sift_up_7e57(
    __first: UnalignedSlot<i32>,
    mut __last: UnalignedSlot<i32>,
    __comp: *mut Option<unsafe fn(i32, i32) -> bool>,
    mut __len: i32,
) {
    if __len > 1 {
        __len = __len.wrapping_sub(2) / 2;
        let mut ptr = __first
            .base
            .internal_op_add_u32_const_e0e13::<{ SlotBase_UnalignedSlot_i32_i32_1::internal_kSlotDataSize_7e47e }>(
                __len as u32,
            );
        if rt::known(*__comp)(
            ptr.op_deref().to_i32(),
            (*SlotBase_UnalignedSlot_i32_i32_1::op_dec::<
                { SlotBase_UnalignedSlot_i32_i32_1::internal_kSlotDataSize_7e47e },
            >(&raw mut __last as *mut SlotBase_UnalignedSlot_i32_i32_1))
            .op_deref()
            .to_i32(),
        ) {
            let t = _IterOps__ClassicAlgPolicy::__iter_move_129::<i32>(__last).to_i32();
            loop {
                UnalignedSlot_Reference::<i32>::op_assign_Reference_ref(
                    &mut __last.op_deref(),
                    _IterOps__ClassicAlgPolicy::__iter_move_129::<i32>(ptr),
                );
                __last = ptr;
                if __len == 0 {
                    break;
                }
                __len = __len.wrapping_sub(1) / 2;
                ptr = __first.base.internal_op_add_u32_const_e0e13::<{ SlotBase_UnalignedSlot_i32_i32_1::internal_kSlotDataSize_7e47e }>(__len as u32);
                if !rt::known(*__comp)(ptr.op_deref().to_i32(), t) {
                    break;
                }
            }
            UnalignedSlot_Reference::<i32>::op_assign(&mut __last.op_deref(), t);
        }
    }
}

#[inline]
pub unsafe fn __sift_up_038f(
    __first: UnalignedSlot<isize>,
    mut __last: UnalignedSlot<isize>,
    __comp: *mut Option<unsafe fn(isize, isize) -> bool>,
    mut __len: i32,
) {
    if __len > 1 {
        __len = __len.wrapping_sub(2) / 2;
        let mut ptr = __first
            .base
            .internal_op_add_u32_const_e0e13::<{ SlotBase_UnalignedSlot_isize_isize_1::internal_kSlotDataSize_5a2a7 }>(
                __len as u32,
            );
        if rt::known(*__comp)(
            ptr.op_deref().to_isize(),
            (*SlotBase_UnalignedSlot_isize_isize_1::op_dec::<
                { SlotBase_UnalignedSlot_isize_isize_1::internal_kSlotDataSize_5a2a7 },
            >(&raw mut __last as *mut SlotBase_UnalignedSlot_isize_isize_1))
            .op_deref()
            .to_isize(),
        ) {
            let t = _IterOps__ClassicAlgPolicy::__iter_move_129::<isize>(__last).to_isize();
            loop {
                UnalignedSlot_Reference::<isize>::op_assign_Reference_ref(
                    &mut __last.op_deref(),
                    _IterOps__ClassicAlgPolicy::__iter_move_129::<isize>(ptr),
                );
                __last = ptr;
                if __len == 0 {
                    break;
                }
                __len = __len.wrapping_sub(1) / 2;
                ptr = __first.base.internal_op_add_u32_const_e0e13::<{ SlotBase_UnalignedSlot_isize_isize_1::internal_kSlotDataSize_5a2a7 }>(__len as u32);
                if !rt::known(*__comp)(ptr.op_deref().to_isize(), t) {
                    break;
                }
            }
            UnalignedSlot_Reference::<isize>::op_assign(&mut __last.op_deref(), t);
        }
    }
}

#[inline]
pub unsafe fn __sift_up_3c43(
    __first: UnalignedSlot<i16>,
    mut __last: UnalignedSlot<i16>,
    __comp: *mut Option<unsafe fn(i16, i16) -> bool>,
    mut __len: i32,
) {
    if __len > 1 {
        __len = __len.wrapping_sub(2) / 2;
        let mut ptr = __first
            .base
            .internal_op_add_u32_const_e0e13::<{ SlotBase_UnalignedSlot_i16_i16_1::internal_kSlotDataSize_76c95 }>(
                __len as u32,
            );
        if rt::known(*__comp)(
            ptr.op_deref().to_i16(),
            (*SlotBase_UnalignedSlot_i16_i16_1::op_dec::<
                { SlotBase_UnalignedSlot_i16_i16_1::internal_kSlotDataSize_76c95 },
            >(&raw mut __last as *mut SlotBase_UnalignedSlot_i16_i16_1))
            .op_deref()
            .to_i16(),
        ) {
            let t = _IterOps__ClassicAlgPolicy::__iter_move_129::<i16>(__last).to_i16();
            loop {
                UnalignedSlot_Reference::<i16>::op_assign_Reference_ref(
                    &mut __last.op_deref(),
                    _IterOps__ClassicAlgPolicy::__iter_move_129::<i16>(ptr),
                );
                __last = ptr;
                if __len == 0 {
                    break;
                }
                __len = __len.wrapping_sub(1) / 2;
                ptr = __first.base.internal_op_add_u32_const_e0e13::<{ SlotBase_UnalignedSlot_i16_i16_1::internal_kSlotDataSize_76c95 }>(__len as u32);
                if !rt::known(*__comp)(ptr.op_deref().to_i16(), t) {
                    break;
                }
            }
            UnalignedSlot_Reference::<i16>::op_assign(&mut __last.op_deref(), t);
        }
    }
}

#[inline]
pub unsafe fn __sift_up_3145(
    __first: UnalignedSlot<i8>,
    mut __last: UnalignedSlot<i8>,
    __comp: *mut Option<unsafe fn(i8, i8) -> bool>,
    mut __len: i32,
) {
    if __len > 1 {
        __len = __len.wrapping_sub(2) / 2;
        let mut ptr = __first
            .base
            .internal_op_add_u32_const_e0e13::<{ SlotBase_UnalignedSlot_i8_i8_1::internal_kSlotDataSize_3de14 }>(
                __len as u32,
            );
        if rt::known(*__comp)(ptr.op_deref().to_i8(), (*SlotBase_UnalignedSlot_i8_i8_1::op_dec::<{ SlotBase_UnalignedSlot_i8_i8_1::internal_kSlotDataSize_3de14 }>(&raw mut __last as *mut SlotBase_UnalignedSlot_i8_i8_1)).op_deref().to_i8()) {
            let t = _IterOps__ClassicAlgPolicy::__iter_move_129::<i8>(__last).to_i8();
            loop {
                UnalignedSlot_Reference::<i8>::op_assign_Reference_ref(&mut __last.op_deref(), _IterOps__ClassicAlgPolicy::__iter_move_129::<i8>(ptr));
                __last = ptr;
                if __len == 0 {
                    break;
                }
                __len = __len.wrapping_sub(1) / 2;
                ptr = __first.base.internal_op_add_u32_const_e0e13::<{ SlotBase_UnalignedSlot_i8_i8_1::internal_kSlotDataSize_3de14 }>(__len as u32);
                if !rt::known(*__comp)(ptr.op_deref().to_i8(), t) {
                    break;
                }
            }
            UnalignedSlot_Reference::<i8>::op_assign(&mut __last.op_deref(), t);
        }
    }
}

#[inline]
pub unsafe fn __sift_up_18b6(
    __first: UnalignedSlot<u8>,
    mut __last: UnalignedSlot<u8>,
    __comp: *mut Option<unsafe fn(u8, u8) -> bool>,
    mut __len: i32,
) {
    if __len > 1 {
        __len = __len.wrapping_sub(2) / 2;
        let mut ptr = __first
            .base
            .internal_op_add_u32_const_e0e13::<{ SlotBase_UnalignedSlot_u8_u8_1::internal_kSlotDataSize_c4851 }>(
                __len as u32,
            );
        if rt::known(*__comp)(ptr.op_deref().to_u8(), (*SlotBase_UnalignedSlot_u8_u8_1::op_dec::<{ SlotBase_UnalignedSlot_u8_u8_1::internal_kSlotDataSize_c4851 }>(&raw mut __last as *mut SlotBase_UnalignedSlot_u8_u8_1)).op_deref().to_u8()) {
            let t = _IterOps__ClassicAlgPolicy::__iter_move_129::<u8>(__last).to_u8();
            loop {
                UnalignedSlot_Reference::<u8>::op_assign_Reference_ref(&mut __last.op_deref(), _IterOps__ClassicAlgPolicy::__iter_move_129::<u8>(ptr));
                __last = ptr;
                if __len == 0 {
                    break;
                }
                __len = __len.wrapping_sub(1) / 2;
                ptr = __first.base.internal_op_add_u32_const_e0e13::<{ SlotBase_UnalignedSlot_u8_u8_1::internal_kSlotDataSize_c4851 }>(__len as u32);
                if !rt::known(*__comp)(ptr.op_deref().to_u8(), t) {
                    break;
                }
            }
            UnalignedSlot_Reference::<u8>::op_assign(&mut __last.op_deref(), t);
        }
    }
}

#[inline]
pub unsafe fn __sift_up_744d(
    __first: UnalignedSlot<u32>,
    mut __last: UnalignedSlot<u32>,
    __comp: *mut Option<unsafe fn(u32, u32) -> bool>,
    mut __len: i32,
) {
    if __len > 1 {
        __len = __len.wrapping_sub(2) / 2;
        let mut ptr = __first.base.internal_op_add_u32_const_e0e13::<{ internal_kSlotDataSize_4d82c }>(__len as u32);
        if rt::known(*__comp)(
            ptr.op_deref().to_u32(),
            (*SlotBase_UnalignedSlot_u32_u32_1::op_dec::<{ internal_kSlotDataSize_4d82c }>(
                &raw mut __last as *mut SlotBase_UnalignedSlot_u32_u32_1,
            ))
            .op_deref()
            .to_u32(),
        ) {
            let t = _IterOps__ClassicAlgPolicy::__iter_move_129::<u32>(__last).to_u32();
            loop {
                UnalignedSlot_Reference::<u32>::op_assign_Reference_ref(
                    &mut __last.op_deref(),
                    _IterOps__ClassicAlgPolicy::__iter_move_129::<u32>(ptr),
                );
                __last = ptr;
                if __len == 0 {
                    break;
                }
                __len = __len.wrapping_sub(1) / 2;
                ptr = __first.base.internal_op_add_u32_const_e0e13::<{ internal_kSlotDataSize_4d82c }>(__len as u32);
                if !rt::known(*__comp)(ptr.op_deref().to_u32(), t) {
                    break;
                }
            }
            UnalignedSlot_Reference::<u32>::op_assign(&mut __last.op_deref(), t);
        }
    }
}

#[inline]
pub unsafe fn __sift_up_06a9(
    __first: UnalignedSlot<usize>,
    mut __last: UnalignedSlot<usize>,
    __comp: *mut Option<unsafe fn(usize, usize) -> bool>,
    mut __len: i32,
) {
    if __len > 1 {
        __len = __len.wrapping_sub(2) / 2;
        let mut ptr = __first.base.internal_op_add_u32_const_e0e13::<{ internal_kSlotDataSize_e5c4a }>(__len as u32);
        if rt::known(*__comp)(
            ptr.op_deref().to_usize(),
            (*SlotBase_UnalignedSlot_usize_usize_1::op_dec::<{ internal_kSlotDataSize_e5c4a }>(
                &raw mut __last as *mut SlotBase_UnalignedSlot_usize_usize_1,
            ))
            .op_deref()
            .to_usize(),
        ) {
            let t = _IterOps__ClassicAlgPolicy::__iter_move_129::<usize>(__last).to_usize();
            loop {
                UnalignedSlot_Reference::<usize>::op_assign_Reference_ref(
                    &mut __last.op_deref(),
                    _IterOps__ClassicAlgPolicy::__iter_move_129::<usize>(ptr),
                );
                __last = ptr;
                if __len == 0 {
                    break;
                }
                __len = __len.wrapping_sub(1) / 2;
                ptr = __first.base.internal_op_add_u32_const_e0e13::<{ internal_kSlotDataSize_e5c4a }>(__len as u32);
                if !rt::known(*__comp)(ptr.op_deref().to_usize(), t) {
                    break;
                }
            }
            UnalignedSlot_Reference::<usize>::op_assign(&mut __last.op_deref(), t);
        }
    }
}

#[inline]
pub unsafe fn __sift_up__ClassicAlgPolicy_fn_ref_f64_ptr(
    __first: *mut f64,
    mut __last: *mut f64,
    __comp: *mut Option<unsafe fn(u16, u16) -> bool>,
    mut __len: isize,
) {
    if __len > 1 {
        __len = __len.wrapping_sub(2) / 2;
        let mut ptr = __first.offset(__len);
        if rt::known(*__comp)(
            rt::f64_to_u16(*ptr),
            rt::f64_to_u16(*{
                __last = __last.sub(1);
                __last
            }),
        ) {
            let t = *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<f64>(__last);
            loop {
                *__last = *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<f64>(ptr);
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
pub unsafe fn __sift_up__ClassicAlgPolicy_fn_ref_f32_ptr(
    __first: *mut f32,
    mut __last: *mut f32,
    __comp: *mut Option<unsafe fn(u16, u16) -> bool>,
    mut __len: isize,
) {
    if __len > 1 {
        __len = __len.wrapping_sub(2) / 2;
        let mut ptr = __first.offset(__len);
        if rt::known(*__comp)(
            rt::f32_to_u16(*ptr),
            rt::f32_to_u16(*{
                __last = __last.sub(1);
                __last
            }),
        ) {
            let t = *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<f32>(__last);
            loop {
                *__last = *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<f32>(ptr);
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
pub unsafe fn __sift_up__ClassicAlgPolicy_fn_ref_i32_ptr(
    __first: *mut i32,
    mut __last: *mut i32,
    __comp: *mut Option<unsafe fn(u16, u16) -> bool>,
    mut __len: isize,
) {
    if __len > 1 {
        __len = __len.wrapping_sub(2) / 2;
        let mut ptr = __first.offset(__len);
        if rt::known(*__comp)(*ptr as u16, *{
            __last = __last.sub(1);
            __last
        } as u16)
        {
            let t = *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<i32>(__last);
            loop {
                *__last = *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<i32>(ptr);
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
        let mut ptr = __first.offset(__len);
        if rt::known(*__comp)(*ptr as u16, *{
            __last = __last.sub(1);
            __last
        } as u16)
        {
            let t = *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<isize>(__last);
            loop {
                *__last = *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<isize>(ptr);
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
pub unsafe fn __sift_up__ClassicAlgPolicy_fn_ref_i16_ptr(
    __first: *mut i16,
    mut __last: *mut i16,
    __comp: *mut Option<unsafe fn(u16, u16) -> bool>,
    mut __len: isize,
) {
    if __len > 1 {
        __len = __len.wrapping_sub(2) / 2;
        let mut ptr = __first.offset(__len);
        if rt::known(*__comp)(*ptr as u16, *{
            __last = __last.sub(1);
            __last
        } as u16)
        {
            let t = *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<i16>(__last);
            loop {
                *__last = *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<i16>(ptr);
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
pub unsafe fn __sift_up__ClassicAlgPolicy_fn_ref_i8_ptr(
    __first: *mut i8,
    mut __last: *mut i8,
    __comp: *mut Option<unsafe fn(u16, u16) -> bool>,
    mut __len: isize,
) {
    if __len > 1 {
        __len = __len.wrapping_sub(2) / 2;
        let mut ptr = __first.offset(__len);
        if rt::known(*__comp)(*ptr as u16, *{
            __last = __last.sub(1);
            __last
        } as u16)
        {
            let t = *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<i8>(__last);
            loop {
                *__last = *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<i8>(ptr);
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
pub unsafe fn __sift_up__ClassicAlgPolicy_fn_ref_u8_ptr(
    __first: *mut u8,
    mut __last: *mut u8,
    __comp: *mut Option<unsafe fn(u16, u16) -> bool>,
    mut __len: isize,
) {
    if __len > 1 {
        __len = __len.wrapping_sub(2) / 2;
        let mut ptr = __first.offset(__len);
        if rt::known(*__comp)(*ptr as u16, *{
            __last = __last.sub(1);
            __last
        } as u16)
        {
            let t = *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<u8>(__last);
            loop {
                *__last = *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<u8>(ptr);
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
pub unsafe fn __sift_up__ClassicAlgPolicy_fn_ref_u32_ptr(
    __first: *mut u32,
    mut __last: *mut u32,
    __comp: *mut Option<unsafe fn(u16, u16) -> bool>,
    mut __len: isize,
) {
    if __len > 1 {
        __len = __len.wrapping_sub(2) / 2;
        let mut ptr = __first.offset(__len);
        if rt::known(*__comp)(*ptr as u16, *{
            __last = __last.sub(1);
            __last
        } as u16)
        {
            let t = *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<u32>(__last);
            loop {
                *__last = *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<u32>(ptr);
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
        let mut ptr = __first.offset(__len);
        if rt::known(*__comp)(*ptr as u16, *{
            __last = __last.sub(1);
            __last
        } as u16)
        {
            let t = *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<usize>(__last);
            loop {
                *__last = *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<usize>(ptr);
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
pub unsafe fn __sift_up_0580(
    __first: UnalignedSlot<u16>,
    mut __last: UnalignedSlot<u16>,
    __comp: *mut Option<unsafe fn(u16, u16) -> bool>,
    mut __len: i32,
) {
    if __len > 1 {
        __len = __len.wrapping_sub(2) / 2;
        let mut ptr = __first
            .base
            .internal_op_add_u32_const_e0e13::<{ SlotBase_UnalignedSlot_u16_u16_1::internal_kSlotDataSize_3cf2c }>(
                __len as u32,
            );
        if rt::known(*__comp)(
            ptr.op_deref().to_u16(),
            (*SlotBase_UnalignedSlot_u16_u16_1::op_dec::<
                { SlotBase_UnalignedSlot_u16_u16_1::internal_kSlotDataSize_3cf2c },
            >(&raw mut __last as *mut SlotBase_UnalignedSlot_u16_u16_1))
            .op_deref()
            .to_u16(),
        ) {
            let t = _IterOps__ClassicAlgPolicy::__iter_move_129::<u16>(__last).to_u16();
            loop {
                UnalignedSlot_Reference::<u16>::op_assign_Reference_ref(
                    &mut __last.op_deref(),
                    _IterOps__ClassicAlgPolicy::__iter_move_129::<u16>(ptr),
                );
                __last = ptr;
                if __len == 0 {
                    break;
                }
                __len = __len.wrapping_sub(1) / 2;
                ptr = __first.base.internal_op_add_u32_const_e0e13::<{ SlotBase_UnalignedSlot_u16_u16_1::internal_kSlotDataSize_3cf2c }>(__len as u32);
                if !rt::known(*__comp)(ptr.op_deref().to_u16(), t) {
                    break;
                }
            }
            UnalignedSlot_Reference::<u16>::op_assign(&mut __last.op_deref(), t);
        }
    }
}

#[inline]
pub unsafe fn __sift_up_2d17(
    __first: *mut *const CompilationDependency,
    mut __last: *mut *const CompilationDependency,
    __comp: *mut __Cr___less_9257e,
    mut __len: isize,
) {
    if __len > 1 {
        __len = __len.wrapping_sub(2) / 2;
        let mut ptr = __first.offset(__len);
        let p_1 = ptr as *const *const CompilationDependency;
        __last = __last.sub(1);
        let p_2 = __last as *const *const CompilationDependency;
        if (*__comp).__Cr_call_T_T_const_42_094b9::<CompilationDependency>(*p_1, *p_2) {
            let t = *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<*const CompilationDependency>(__last);
            loop {
                *__last =
                    *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<*const CompilationDependency>(ptr);
                __last = ptr;
                if __len == 0 {
                    break;
                }
                __len = __len.wrapping_sub(1) / 2;
                ptr = __first.offset(__len);
                if !(*__comp).__Cr_call_T_T_const_42_094b9::<CompilationDependency>(*ptr, t) {
                    break;
                }
            }
            *__last = t;
        }
    }
}

#[inline]
pub unsafe fn __sift_up_25ca(
    __first: *mut pair<usize, usize>,
    mut __last: *mut pair<usize, usize>,
    __comp: *mut __Cr___less_9257e,
    mut __len: isize,
) {
    if __len > 1 {
        __len = __len.wrapping_sub(2) / 2;
        let mut ptr = __first.offset(__len);
        let p_1 = ptr as *const pair<usize, usize>;
        __last = __last.sub(1);
        let p_2 = __last as *const pair<usize, usize>;
        if (*__comp).call_pair_usize_usize_6fa8(*p_1, *p_2) {
            let mut t = *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<pair<usize, usize>>(__last);
            loop {
                pair::<usize, usize>::__Cr_op_assign_T_a1b69(
                    __last,
                    _IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<pair<usize, usize>>(ptr),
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
            pair::<usize, usize>::__Cr_op_assign_T_a1b69(__last, &raw mut t);
        }
    }
}

#[inline]
pub unsafe fn __sift_up_12f4(
    __first: *mut basic_string<i8>,
    mut __last: *mut basic_string<i8>,
    __comp: *mut __Cr___less_9257e,
    mut __len: isize,
) {
    if __len > 1 {
        __len = __len.wrapping_sub(2) / 2;
        let mut ptr = __first.offset(__len);
        let a_1 = ptr as *const basic_string<i8>;
        __last = __last.sub(1);
        let a_2 = __last as *const basic_string<i8>;
        if (*__comp).__Cr_call_string_string_string_ref_string_ref_const_42_8f4cd(a_1, a_2) {
            rt::local!(t, basic_string<i8>);
            <basic_string<i8>>::__Cr_ctor_string_ref_c350e(
                t,
                _IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<basic_string<i8>>(__last),
            );
            let _t = rt::guard(t);
            loop {
                <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(
                    __last,
                    _IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<basic_string<i8>>(ptr),
                );
                __last = ptr;
                if __len == 0 {
                    break;
                }
                __len = __len.wrapping_sub(1) / 2;
                ptr = __first.offset(__len);
                if !(*__comp).__Cr_call_string_string_string_ref_string_ref_const_42_8f4cd(ptr, t) {
                    break;
                }
            }
            <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(__last, t);
        }
    }
}

#[inline]
pub unsafe fn __sift_up_667a(
    __first: *mut SharedFunctionInfoAndCount,
    mut __last: *mut SharedFunctionInfoAndCount,
    __comp: *mut __Cr___less_9257e,
    mut __len: isize,
) {
    if __len > 1 {
        __len = __len.wrapping_sub(2) / 2;
        let mut ptr = __first.offset(__len);
        let a_1 = ptr as *const SharedFunctionInfoAndCount;
        __last = __last.sub(1);
        let a_2 = __last as *const SharedFunctionInfoAndCount;
        if (*__comp).call_2176(a_1, a_2) {
            let mut t = *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<SharedFunctionInfoAndCount>(__last);
            loop {
                SharedFunctionInfoAndCount::op_assign(
                    __last,
                    _IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<SharedFunctionInfoAndCount>(ptr),
                );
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
    __first: UnalignedSlot<f64>,
    mut __last: UnalignedSlot<f64>,
    __comp: *mut __Cr___less_9257e,
    mut __len: i32,
) {
    if __len > 1 {
        __len = __len.wrapping_sub(2) / 2;
        let mut ptr = __first
            .base
            .internal_op_add_u32_const_e0e13::<{ SlotBase_UnalignedSlot_f64_f64_1::internal_kSlotDataSize_ae627 }>(
                __len as u32,
            );
        let a_1 = ptr.op_deref();
        let a_2 = (*SlotBase_UnalignedSlot_f64_f64_1::op_dec::<
            { SlotBase_UnalignedSlot_f64_f64_1::internal_kSlotDataSize_ae627 },
        >(&raw mut __last as *mut SlotBase_UnalignedSlot_f64_f64_1))
        .op_deref();
        if (*__comp).__Cr_call_Reference_Reference_Reference_ref_Reference_ref_const_42_6cfd7(a_1, a_2) {
            let t = _IterOps__ClassicAlgPolicy::__iter_move_129::<f64>(__last).to_f64();
            loop {
                UnalignedSlot_Reference::<f64>::op_assign_Reference_ref(
                    &mut __last.op_deref(),
                    _IterOps__ClassicAlgPolicy::__iter_move_129::<f64>(ptr),
                );
                __last = ptr;
                if __len == 0 {
                    break;
                }
                __len = __len.wrapping_sub(1) / 2;
                ptr = __first.base.internal_op_add_u32_const_e0e13::<{ SlotBase_UnalignedSlot_f64_f64_1::internal_kSlotDataSize_ae627 }>(__len as u32);
                if !(*__comp).call_Reference_f64(ptr.op_deref(), t) {
                    break;
                }
            }
            UnalignedSlot_Reference::<f64>::op_assign(&mut __last.op_deref(), t);
        }
    }
}

#[inline]
pub unsafe fn __sift_up_fdb7(
    __first: UnalignedSlot<f32>,
    mut __last: UnalignedSlot<f32>,
    __comp: *mut __Cr___less_9257e,
    mut __len: i32,
) {
    if __len > 1 {
        __len = __len.wrapping_sub(2) / 2;
        let mut ptr = __first
            .base
            .internal_op_add_u32_const_e0e13::<{ SlotBase_UnalignedSlot_f32_f32_1::internal_kSlotDataSize_f0f00 }>(
                __len as u32,
            );
        let a_1 = ptr.op_deref();
        let a_2 = (*SlotBase_UnalignedSlot_f32_f32_1::op_dec::<
            { SlotBase_UnalignedSlot_f32_f32_1::internal_kSlotDataSize_f0f00 },
        >(&raw mut __last as *mut SlotBase_UnalignedSlot_f32_f32_1))
        .op_deref();
        if (*__comp).__Cr_call_Reference_Reference_Reference_ref_Reference_ref_const_42_91bbc(a_1, a_2) {
            let t = _IterOps__ClassicAlgPolicy::__iter_move_129::<f32>(__last).to_f32();
            loop {
                UnalignedSlot_Reference::<f32>::op_assign_Reference_ref(
                    &mut __last.op_deref(),
                    _IterOps__ClassicAlgPolicy::__iter_move_129::<f32>(ptr),
                );
                __last = ptr;
                if __len == 0 {
                    break;
                }
                __len = __len.wrapping_sub(1) / 2;
                ptr = __first.base.internal_op_add_u32_const_e0e13::<{ SlotBase_UnalignedSlot_f32_f32_1::internal_kSlotDataSize_f0f00 }>(__len as u32);
                if !(*__comp).call_Reference_f32(ptr.op_deref(), t) {
                    break;
                }
            }
            UnalignedSlot_Reference::<f32>::op_assign(&mut __last.op_deref(), t);
        }
    }
}

#[inline]
pub unsafe fn __sift_up_a7b1(
    __first: UnalignedSlot<i32>,
    mut __last: UnalignedSlot<i32>,
    __comp: *mut __Cr___less_9257e,
    mut __len: i32,
) {
    if __len > 1 {
        __len = __len.wrapping_sub(2) / 2;
        let mut ptr = __first
            .base
            .internal_op_add_u32_const_e0e13::<{ SlotBase_UnalignedSlot_i32_i32_1::internal_kSlotDataSize_7e47e }>(
                __len as u32,
            );
        let a_1 = ptr.op_deref();
        let a_2 = (*SlotBase_UnalignedSlot_i32_i32_1::op_dec::<
            { SlotBase_UnalignedSlot_i32_i32_1::internal_kSlotDataSize_7e47e },
        >(&raw mut __last as *mut SlotBase_UnalignedSlot_i32_i32_1))
        .op_deref();
        if (*__comp).__Cr_call_Reference_Reference_Reference_ref_Reference_ref_const_42_ad3ba(a_1, a_2) {
            let t = _IterOps__ClassicAlgPolicy::__iter_move_129::<i32>(__last).to_i32();
            loop {
                UnalignedSlot_Reference::<i32>::op_assign_Reference_ref(
                    &mut __last.op_deref(),
                    _IterOps__ClassicAlgPolicy::__iter_move_129::<i32>(ptr),
                );
                __last = ptr;
                if __len == 0 {
                    break;
                }
                __len = __len.wrapping_sub(1) / 2;
                ptr = __first.base.internal_op_add_u32_const_e0e13::<{ SlotBase_UnalignedSlot_i32_i32_1::internal_kSlotDataSize_7e47e }>(__len as u32);
                if !(*__comp).call_Reference_i32(ptr.op_deref(), t) {
                    break;
                }
            }
            UnalignedSlot_Reference::<i32>::op_assign(&mut __last.op_deref(), t);
        }
    }
}

#[inline]
pub unsafe fn __sift_up_b4d3(
    __first: UnalignedSlot<isize>,
    mut __last: UnalignedSlot<isize>,
    __comp: *mut __Cr___less_9257e,
    mut __len: i32,
) {
    if __len > 1 {
        __len = __len.wrapping_sub(2) / 2;
        let mut ptr = __first
            .base
            .internal_op_add_u32_const_e0e13::<{ SlotBase_UnalignedSlot_isize_isize_1::internal_kSlotDataSize_5a2a7 }>(
                __len as u32,
            );
        let a_1 = ptr.op_deref();
        let a_2 = (*SlotBase_UnalignedSlot_isize_isize_1::op_dec::<
            { SlotBase_UnalignedSlot_isize_isize_1::internal_kSlotDataSize_5a2a7 },
        >(&raw mut __last as *mut SlotBase_UnalignedSlot_isize_isize_1))
        .op_deref();
        if (*__comp).__Cr_call_Reference_Reference_Reference_ref_Reference_ref_const_42_788b8(a_1, a_2) {
            let t = _IterOps__ClassicAlgPolicy::__iter_move_129::<isize>(__last).to_isize();
            loop {
                UnalignedSlot_Reference::<isize>::op_assign_Reference_ref(
                    &mut __last.op_deref(),
                    _IterOps__ClassicAlgPolicy::__iter_move_129::<isize>(ptr),
                );
                __last = ptr;
                if __len == 0 {
                    break;
                }
                __len = __len.wrapping_sub(1) / 2;
                ptr = __first.base.internal_op_add_u32_const_e0e13::<{ SlotBase_UnalignedSlot_isize_isize_1::internal_kSlotDataSize_5a2a7 }>(__len as u32);
                if !(*__comp).call_Reference_isize(ptr.op_deref(), t) {
                    break;
                }
            }
            UnalignedSlot_Reference::<isize>::op_assign(&mut __last.op_deref(), t);
        }
    }
}

#[inline]
pub unsafe fn __sift_up_ae17(
    __first: UnalignedSlot<i16>,
    mut __last: UnalignedSlot<i16>,
    __comp: *mut __Cr___less_9257e,
    mut __len: i32,
) {
    if __len > 1 {
        __len = __len.wrapping_sub(2) / 2;
        let mut ptr = __first
            .base
            .internal_op_add_u32_const_e0e13::<{ SlotBase_UnalignedSlot_i16_i16_1::internal_kSlotDataSize_76c95 }>(
                __len as u32,
            );
        let a_1 = ptr.op_deref();
        let a_2 = (*SlotBase_UnalignedSlot_i16_i16_1::op_dec::<
            { SlotBase_UnalignedSlot_i16_i16_1::internal_kSlotDataSize_76c95 },
        >(&raw mut __last as *mut SlotBase_UnalignedSlot_i16_i16_1))
        .op_deref();
        if (*__comp).__Cr_call_Reference_Reference_Reference_ref_Reference_ref_const_42_b39f9(a_1, a_2) {
            let t = _IterOps__ClassicAlgPolicy::__iter_move_129::<i16>(__last).to_i16();
            loop {
                UnalignedSlot_Reference::<i16>::op_assign_Reference_ref(
                    &mut __last.op_deref(),
                    _IterOps__ClassicAlgPolicy::__iter_move_129::<i16>(ptr),
                );
                __last = ptr;
                if __len == 0 {
                    break;
                }
                __len = __len.wrapping_sub(1) / 2;
                ptr = __first.base.internal_op_add_u32_const_e0e13::<{ SlotBase_UnalignedSlot_i16_i16_1::internal_kSlotDataSize_76c95 }>(__len as u32);
                if !(*__comp).call_Reference_i16(ptr.op_deref(), t) {
                    break;
                }
            }
            UnalignedSlot_Reference::<i16>::op_assign(&mut __last.op_deref(), t);
        }
    }
}

#[inline]
pub unsafe fn __sift_up_a5db(
    __first: UnalignedSlot<i8>,
    mut __last: UnalignedSlot<i8>,
    __comp: *mut __Cr___less_9257e,
    mut __len: i32,
) {
    if __len > 1 {
        __len = __len.wrapping_sub(2) / 2;
        let mut ptr = __first
            .base
            .internal_op_add_u32_const_e0e13::<{ SlotBase_UnalignedSlot_i8_i8_1::internal_kSlotDataSize_3de14 }>(
                __len as u32,
            );
        let a_1 = ptr.op_deref();
        let a_2 = (*SlotBase_UnalignedSlot_i8_i8_1::op_dec::<
            { SlotBase_UnalignedSlot_i8_i8_1::internal_kSlotDataSize_3de14 },
        >(&raw mut __last as *mut SlotBase_UnalignedSlot_i8_i8_1))
        .op_deref();
        if (*__comp).__Cr_call_Reference_Reference_Reference_ref_Reference_ref_const_42_696a5(a_1, a_2) {
            let t = _IterOps__ClassicAlgPolicy::__iter_move_129::<i8>(__last).to_i8();
            loop {
                UnalignedSlot_Reference::<i8>::op_assign_Reference_ref(
                    &mut __last.op_deref(),
                    _IterOps__ClassicAlgPolicy::__iter_move_129::<i8>(ptr),
                );
                __last = ptr;
                if __len == 0 {
                    break;
                }
                __len = __len.wrapping_sub(1) / 2;
                ptr = __first.base.internal_op_add_u32_const_e0e13::<{ SlotBase_UnalignedSlot_i8_i8_1::internal_kSlotDataSize_3de14 }>(__len as u32);
                if !(*__comp).call_Reference_i8(ptr.op_deref(), t) {
                    break;
                }
            }
            UnalignedSlot_Reference::<i8>::op_assign(&mut __last.op_deref(), t);
        }
    }
}

#[inline]
pub unsafe fn __sift_up_2166(
    __first: UnalignedSlot<u8>,
    mut __last: UnalignedSlot<u8>,
    __comp: *mut __Cr___less_9257e,
    mut __len: i32,
) {
    if __len > 1 {
        __len = __len.wrapping_sub(2) / 2;
        let mut ptr = __first
            .base
            .internal_op_add_u32_const_e0e13::<{ SlotBase_UnalignedSlot_u8_u8_1::internal_kSlotDataSize_c4851 }>(
                __len as u32,
            );
        let a_1 = ptr.op_deref();
        let a_2 = (*SlotBase_UnalignedSlot_u8_u8_1::op_dec::<
            { SlotBase_UnalignedSlot_u8_u8_1::internal_kSlotDataSize_c4851 },
        >(&raw mut __last as *mut SlotBase_UnalignedSlot_u8_u8_1))
        .op_deref();
        if (*__comp).__Cr_call_Reference_Reference_Reference_ref_Reference_ref_const_42_0e3a8(a_1, a_2) {
            let t = _IterOps__ClassicAlgPolicy::__iter_move_129::<u8>(__last).to_u8();
            loop {
                UnalignedSlot_Reference::<u8>::op_assign_Reference_ref(
                    &mut __last.op_deref(),
                    _IterOps__ClassicAlgPolicy::__iter_move_129::<u8>(ptr),
                );
                __last = ptr;
                if __len == 0 {
                    break;
                }
                __len = __len.wrapping_sub(1) / 2;
                ptr = __first.base.internal_op_add_u32_const_e0e13::<{ SlotBase_UnalignedSlot_u8_u8_1::internal_kSlotDataSize_c4851 }>(__len as u32);
                if !(*__comp).call_Reference_u8(ptr.op_deref(), t) {
                    break;
                }
            }
            UnalignedSlot_Reference::<u8>::op_assign(&mut __last.op_deref(), t);
        }
    }
}

#[inline]
pub unsafe fn __sift_up_dd50(
    __first: UnalignedSlot<u32>,
    mut __last: UnalignedSlot<u32>,
    __comp: *mut __Cr___less_9257e,
    mut __len: i32,
) {
    if __len > 1 {
        __len = __len.wrapping_sub(2) / 2;
        let mut ptr = __first.base.internal_op_add_u32_const_e0e13::<{ internal_kSlotDataSize_4d82c }>(__len as u32);
        let a_1 = ptr.op_deref();
        let a_2 = (*SlotBase_UnalignedSlot_u32_u32_1::op_dec::<{ internal_kSlotDataSize_4d82c }>(
            &raw mut __last as *mut SlotBase_UnalignedSlot_u32_u32_1,
        ))
        .op_deref();
        if (*__comp).__Cr_call_Reference_Reference_Reference_ref_Reference_ref_const_42_7fa2b(a_1, a_2) {
            let t = _IterOps__ClassicAlgPolicy::__iter_move_129::<u32>(__last).to_u32();
            loop {
                UnalignedSlot_Reference::<u32>::op_assign_Reference_ref(
                    &mut __last.op_deref(),
                    _IterOps__ClassicAlgPolicy::__iter_move_129::<u32>(ptr),
                );
                __last = ptr;
                if __len == 0 {
                    break;
                }
                __len = __len.wrapping_sub(1) / 2;
                ptr = __first.base.internal_op_add_u32_const_e0e13::<{ internal_kSlotDataSize_4d82c }>(__len as u32);
                if !(*__comp).call_Reference_u32(ptr.op_deref(), t) {
                    break;
                }
            }
            UnalignedSlot_Reference::<u32>::op_assign(&mut __last.op_deref(), t);
        }
    }
}

#[inline]
pub unsafe fn __sift_up_727c(
    __first: UnalignedSlot<usize>,
    mut __last: UnalignedSlot<usize>,
    __comp: *mut __Cr___less_9257e,
    mut __len: i32,
) {
    if __len > 1 {
        __len = __len.wrapping_sub(2) / 2;
        let mut ptr = __first.base.internal_op_add_u32_const_e0e13::<{ internal_kSlotDataSize_e5c4a }>(__len as u32);
        let a_1 = ptr.op_deref();
        let a_2 = (*SlotBase_UnalignedSlot_usize_usize_1::op_dec::<{ internal_kSlotDataSize_e5c4a }>(
            &raw mut __last as *mut SlotBase_UnalignedSlot_usize_usize_1,
        ))
        .op_deref();
        if (*__comp).__Cr_call_Reference_Reference_Reference_ref_Reference_ref_const_42_6b627(a_1, a_2) {
            let t = _IterOps__ClassicAlgPolicy::__iter_move_129::<usize>(__last).to_usize();
            loop {
                UnalignedSlot_Reference::<usize>::op_assign_Reference_ref(
                    &mut __last.op_deref(),
                    _IterOps__ClassicAlgPolicy::__iter_move_129::<usize>(ptr),
                );
                __last = ptr;
                if __len == 0 {
                    break;
                }
                __len = __len.wrapping_sub(1) / 2;
                ptr = __first.base.internal_op_add_u32_const_e0e13::<{ internal_kSlotDataSize_e5c4a }>(__len as u32);
                if !(*__comp).call_Reference_usize(ptr.op_deref(), t) {
                    break;
                }
            }
            UnalignedSlot_Reference::<usize>::op_assign(&mut __last.op_deref(), t);
        }
    }
}

#[inline]
pub unsafe fn __sift_up_0144(
    __first: UnalignedSlot<u16>,
    mut __last: UnalignedSlot<u16>,
    __comp: *mut __Cr___less_9257e,
    mut __len: i32,
) {
    if __len > 1 {
        __len = __len.wrapping_sub(2) / 2;
        let mut ptr = __first
            .base
            .internal_op_add_u32_const_e0e13::<{ SlotBase_UnalignedSlot_u16_u16_1::internal_kSlotDataSize_3cf2c }>(
                __len as u32,
            );
        let a_1 = ptr.op_deref();
        let a_2 = (*SlotBase_UnalignedSlot_u16_u16_1::op_dec::<
            { SlotBase_UnalignedSlot_u16_u16_1::internal_kSlotDataSize_3cf2c },
        >(&raw mut __last as *mut SlotBase_UnalignedSlot_u16_u16_1))
        .op_deref();
        if (*__comp).__Cr_call_Reference_Reference_Reference_ref_Reference_ref_const_42_548d6(a_1, a_2) {
            let t = _IterOps__ClassicAlgPolicy::__iter_move_129::<u16>(__last).to_u16();
            loop {
                UnalignedSlot_Reference::<u16>::op_assign_Reference_ref(
                    &mut __last.op_deref(),
                    _IterOps__ClassicAlgPolicy::__iter_move_129::<u16>(ptr),
                );
                __last = ptr;
                if __len == 0 {
                    break;
                }
                __len = __len.wrapping_sub(1) / 2;
                ptr = __first.base.internal_op_add_u32_const_e0e13::<{ SlotBase_UnalignedSlot_u16_u16_1::internal_kSlotDataSize_3cf2c }>(__len as u32);
                if !(*__comp).call_Reference_u16(ptr.op_deref(), t) {
                    break;
                }
            }
            UnalignedSlot_Reference::<u16>::op_assign(&mut __last.op_deref(), t);
        }
    }
}

#[inline]
pub unsafe fn __sift_up_1903(
    __first: *mut *mut ObjectData,
    mut __last: *mut *mut ObjectData,
    __comp: *mut __Cr___less_9257e,
    mut __len: isize,
) {
    if __len > 1 {
        __len = __len.wrapping_sub(2) / 2;
        let mut ptr = __first.offset(__len);
        let p_1 = ptr as *const *mut ObjectData;
        __last = __last.sub(1);
        let p_2 = __last as *const *mut ObjectData;
        if (*__comp).__Cr_call_T_T_const_42_b2825::<ObjectData>(*p_1, *p_2) {
            let t = *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<*mut ObjectData>(__last);
            loop {
                *__last = *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<*mut ObjectData>(ptr);
                __last = ptr;
                if __len == 0 {
                    break;
                }
                __len = __len.wrapping_sub(1) / 2;
                ptr = __first.offset(__len);
                if !(*__comp).__Cr_call_T_T_const_42_b2825::<ObjectData>(*ptr, t) {
                    break;
                }
            }
            *__last = t;
        }
    }
}

#[inline]
pub unsafe fn __sift_up_3d23(
    __first: __wrap_iter<*mut CompilationUnitQueues_BigUnit>,
    mut __last: __wrap_iter<*mut CompilationUnitQueues_BigUnit>,
    __comp: *mut __Cr_less_755af<CompilationUnitQueues_BigUnit>,
    mut __len: isize,
) {
    if __len > 1 {
        __len = __len.wrapping_sub(2) / 2;
        let mut ptr = __first.__Cr_op_add_isize_const_972f5(__len);
        let p_1 = ptr.op_deref() as *const CompilationUnitQueues_BigUnit;
        let p_2 = (*__wrap_iter::<*mut CompilationUnitQueues_BigUnit>::__Cr_op_dec_62b7f(&raw mut __last)).op_deref()
            as *const CompilationUnitQueues_BigUnit;
        if (*__comp).call_BigUnit_ref(*p_1, *p_2) {
            let t = *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_d367d::<CompilationUnitQueues_BigUnit>(__last);
            loop {
                *__last.op_deref() =
                    *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_d367d::<CompilationUnitQueues_BigUnit>(ptr);
                __last = ptr;
                if __len == 0 {
                    break;
                }
                __len = __len.wrapping_sub(1) / 2;
                ptr = __first.__Cr_op_add_isize_const_972f5(__len);
                if !(*__comp).call_BigUnit_ref(*ptr.op_deref(), t) {
                    break;
                }
            }
            *__last.op_deref() = t;
        }
    }
}

#[inline]
pub unsafe fn __sift_up_1c49(
    __first: __wrap_iter<*mut CompilationUnitQueues_NonblockingPriorityUnit>,
    mut __last: __wrap_iter<*mut CompilationUnitQueues_NonblockingPriorityUnit>,
    __comp: *mut __Cr_less_755af<CompilationUnitQueues_NonblockingPriorityUnit>,
    mut __len: isize,
) {
    if __len > 1 {
        __len = __len.wrapping_sub(2) / 2;
        let mut ptr = __first.__Cr_op_add_isize_const_972f5(__len);
        let p_1 = ptr.op_deref() as *const CompilationUnitQueues_NonblockingPriorityUnit;
        let p_2 =
            (*__wrap_iter::<*mut CompilationUnitQueues_NonblockingPriorityUnit>::__Cr_op_dec_62b7f(&raw mut __last))
                .op_deref() as *const CompilationUnitQueues_NonblockingPriorityUnit;
        if (*__comp).call_NonblockingPriorityUnit_ref(*p_1, *p_2) {
            let t = *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_d367d::<
                CompilationUnitQueues_NonblockingPriorityUnit,
            >(__last);
            loop {
                *__last.op_deref() = *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_d367d::<
                    CompilationUnitQueues_NonblockingPriorityUnit,
                >(ptr);
                __last = ptr;
                if __len == 0 {
                    break;
                }
                __len = __len.wrapping_sub(1) / 2;
                ptr = __first.__Cr_op_add_isize_const_972f5(__len);
                if !(*__comp).call_NonblockingPriorityUnit_ref(*ptr.op_deref(), t) {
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
        let mut ptr = __first.offset(__len);
        let a_1 = *ptr as *const Capture;
        __last = __last.sub(1);
        let a_2 = *__last as *const Capture;
        if (*__comp).call(a_1, a_2) {
            let t = *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<*mut Capture>(__last);
            loop {
                *__last = *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<*mut Capture>(ptr);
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
    __comp: *mut EnumIndexComparator<GlobalDictionary>,
    mut __len: i32,
) {
    if __len > 1 {
        __len = __len.wrapping_sub(2) / 2;
        let mut ptr = __first.base.internal_op_add_u32_const_32ef9(__len as u32);
        if EnumIndexComparator::<GlobalDictionary>::internal_call_u32_u32_6691e(
            __comp,
            ptr.op_deref().to_u32(),
            (*SlotBase_AtomicSlot_u32_4::op_dec::<{ internal_kSlotDataSize_4d82c }>(
                &raw mut __last as *mut SlotBase_AtomicSlot_u32_4,
            ))
            .op_deref()
            .to_u32(),
        ) {
            let t = _IterOps__ClassicAlgPolicy::__iter_move_AtomicSlot_ref(__last).to_u32();
            loop {
                AtomicSlot_Reference::op_assign_Reference_ref(
                    &mut __last.op_deref(),
                    _IterOps__ClassicAlgPolicy::__iter_move_AtomicSlot_ref(ptr),
                );
                __last = ptr;
                if __len == 0 {
                    break;
                }
                __len = __len.wrapping_sub(1) / 2;
                ptr = __first.base.internal_op_add_u32_const_32ef9(__len as u32);
                if !EnumIndexComparator::<GlobalDictionary>::internal_call_u32_u32_6691e(
                    __comp,
                    ptr.op_deref().to_u32(),
                    t,
                ) {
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
    __comp: *mut EnumIndexComparator<NameDictionary>,
    mut __len: i32,
) {
    if __len > 1 {
        __len = __len.wrapping_sub(2) / 2;
        let mut ptr = __first.base.internal_op_add_u32_const_32ef9(__len as u32);
        if EnumIndexComparator::<NameDictionary>::internal_call_u32_u32_9a3f6(
            __comp,
            ptr.op_deref().to_u32(),
            (*SlotBase_AtomicSlot_u32_4::op_dec::<{ internal_kSlotDataSize_4d82c }>(
                &raw mut __last as *mut SlotBase_AtomicSlot_u32_4,
            ))
            .op_deref()
            .to_u32(),
        ) {
            let t = _IterOps__ClassicAlgPolicy::__iter_move_AtomicSlot_ref(__last).to_u32();
            loop {
                AtomicSlot_Reference::op_assign_Reference_ref(
                    &mut __last.op_deref(),
                    _IterOps__ClassicAlgPolicy::__iter_move_AtomicSlot_ref(ptr),
                );
                __last = ptr;
                if __len == 0 {
                    break;
                }
                __len = __len.wrapping_sub(1) / 2;
                ptr = __first.base.internal_op_add_u32_const_32ef9(__len as u32);
                if !EnumIndexComparator::<NameDictionary>::internal_call_u32_u32_9a3f6(
                    __comp,
                    ptr.op_deref().to_u32(),
                    t,
                ) {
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
        let mut ptr = __first.offset(__len);
        let a_1 = *ptr as *const LiveRange;
        __last = __last.sub(1);
        let a_2 = *__last as *const LiveRange;
        if (*__comp).call(a_1, a_2) {
            let t = *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<*mut LiveRange>(__last);
            loop {
                *__last = *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<*mut LiveRange>(ptr);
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
        let mut ptr = __first.offset(__len);
        let a_1 = *ptr as *const LiveRange;
        __last = __last.sub(1);
        let a_2 = *__last as *const LiveRange;
        if (*__comp).call(a_1, a_2) {
            let t = *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<*mut TopLevelLiveRange>(__last);
            loop {
                *__last = *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<*mut TopLevelLiveRange>(ptr);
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
        let mut ptr = __first.offset(__len);
        if MaglevCallSiteInfoCompare::call(__comp, *ptr, *{
            __last = __last.sub(1);
            __last
        }) {
            let t = *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<*mut MaglevCallSiteInfo>(__last);
            loop {
                *__last = *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<*mut MaglevCallSiteInfo>(ptr);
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
    __first: __wrap_iter<*mut *mut InliningTree>,
    mut __last: __wrap_iter<*mut *mut InliningTree>,
    __comp: *mut TreeNodeOrdering,
    mut __len: isize,
) {
    if __len > 1 {
        __len = __len.wrapping_sub(2) / 2;
        let mut ptr = __first.__Cr_op_add_isize_const_972f5(__len);
        if TreeNodeOrdering::call(
            __comp,
            *ptr.op_deref(),
            *(*__wrap_iter::<*mut *mut InliningTree>::__Cr_op_dec_62b7f(&raw mut __last)).op_deref(),
        ) {
            let t = *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_d367d::<*mut InliningTree>(__last);
            loop {
                *__last.op_deref() =
                    *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_d367d::<*mut InliningTree>(ptr);
                __last = ptr;
                if __len == 0 {
                    break;
                }
                __len = __len.wrapping_sub(1) / 2;
                ptr = __first.__Cr_op_add_isize_const_972f5(__len);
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
    __first: __wrap_iter<*mut DefaultForegroundTaskRunner_DelayedEntry>,
    mut __last: __wrap_iter<*mut DefaultForegroundTaskRunner_DelayedEntry>,
    __comp: *mut DefaultForegroundTaskRunner_DelayedEntryCompare,
    mut __len: isize,
) {
    if __len > 1 {
        __len = __len.wrapping_sub(2) / 2;
        let mut ptr = __first.__Cr_op_add_isize_const_972f5(__len);
        let a_1 = ptr.op_deref() as *const DefaultForegroundTaskRunner_DelayedEntry;
        let a_2 = (*__wrap_iter::<*mut DefaultForegroundTaskRunner_DelayedEntry>::__Cr_op_dec_62b7f(&raw mut __last))
            .op_deref() as *const DefaultForegroundTaskRunner_DelayedEntry;
        if (*__comp).call(a_1, a_2) {
            let mut t = DefaultForegroundTaskRunner_DelayedEntry::new(
                _IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_d367d::<DefaultForegroundTaskRunner_DelayedEntry>(
                    __last,
                ),
            );
            let _t = rt::guard(&raw mut t);
            loop {
                DefaultForegroundTaskRunner_DelayedEntry::op_assign(
                    __last.op_deref(),
                    _IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_d367d::<DefaultForegroundTaskRunner_DelayedEntry>(
                        ptr,
                    ),
                );
                __last = ptr;
                if __len == 0 {
                    break;
                }
                __len = __len.wrapping_sub(1) / 2;
                ptr = __first.__Cr_op_add_isize_const_972f5(__len);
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
        let mut ptr = __first.offset(__len);
        if _ProjectedPred_less_member::call_LoopInfo_ref_LoopInfo_ref(__comp, ptr, {
            __last = __last.sub(1);
            __last
        }) {
            rt::local!(t, LoopInfo);
            LoopInfo::ctor(
                t,
                _IterOps__RangeAlgPolicy::__iter_move.__iter_move_call_T_const_73_eb93f::<LoopInfo>(__last),
            );
            loop {
                LoopInfo::op_assign(
                    __last,
                    _IterOps__RangeAlgPolicy::__iter_move.__iter_move_call_T_const_73_eb93f::<LoopInfo>(ptr),
                );
                __last = ptr;
                if __len == 0 {
                    break;
                }
                __len = __len.wrapping_sub(1) / 2;
                ptr = __first.offset(__len);
                if !_ProjectedPred_less_member::call_LoopInfo_ref_LoopInfo_ref(__comp, ptr, t) {
                    break;
                }
            }
            LoopInfo::op_assign(__last, t);
        }
    }
}

#[inline]
pub unsafe fn __sift_up__RangeAlgPolicy_0c11(
    __first: *mut i32,
    mut __last: *mut i32,
    __comp: *mut greater<i32>,
    mut __len: isize,
) {
    if __len > 1 {
        __len = __len.wrapping_sub(2) / 2;
        let mut ptr = __first.offset(__len);
        let p_1 = ptr as *const i32;
        __last = __last.sub(1);
        let p_2 = __last as *const i32;
        if (*__comp).call_i32_ref(*p_1, *p_2) {
            let t = *_IterOps__RangeAlgPolicy::__iter_move.__iter_move_call_T_const_73_eb93f::<i32>(__last);
            loop {
                *__last = *_IterOps__RangeAlgPolicy::__iter_move.__iter_move_call_T_const_73_eb93f::<i32>(ptr);
                __last = ptr;
                if __len == 0 {
                    break;
                }
                __len = __len.wrapping_sub(1) / 2;
                ptr = __first.offset(__len);
                if !(*__comp).call_i32_ref(*ptr, t) {
                    break;
                }
            }
            *__last = t;
        }
    }
}

#[inline]
pub unsafe fn __push_heap_51dd(
    __first: __wrap_iter<*mut CompilationUnitQueues_BigUnit>,
    __last: __wrap_iter<*mut CompilationUnitQueues_BigUnit>,
    __comp: *mut __Cr_less_755af<CompilationUnitQueues_BigUnit>,
) {
    let len = __Cr_op_sub_T_T_218_cf9af::<CompilationUnitQueues_BigUnit>(__last, __first);
    __sift_up_3d23(__first, __last, __comp, len);
}

#[inline]
pub unsafe fn __push_heap_1811(
    __first: __wrap_iter<*mut CompilationUnitQueues_NonblockingPriorityUnit>,
    __last: __wrap_iter<*mut CompilationUnitQueues_NonblockingPriorityUnit>,
    __comp: *mut __Cr_less_755af<CompilationUnitQueues_NonblockingPriorityUnit>,
) {
    let len = __Cr_op_sub_T_T_218_cf9af::<CompilationUnitQueues_NonblockingPriorityUnit>(__last, __first);
    __sift_up_1c49(__first, __last, __comp, len);
}

#[inline]
pub unsafe fn __push_heap_7c55(
    __first: __wrap_iter<*mut *mut InliningTree>,
    __last: __wrap_iter<*mut *mut InliningTree>,
    __comp: *mut TreeNodeOrdering,
) {
    let len = __Cr_op_sub_T_T_218_cf9af::<*mut InliningTree>(__last, __first);
    __sift_up_cfcb(__first, __last, __comp, len);
}

#[inline]
pub unsafe fn __push_heap_7e38(
    __first: __wrap_iter<*mut DefaultForegroundTaskRunner_DelayedEntry>,
    __last: __wrap_iter<*mut DefaultForegroundTaskRunner_DelayedEntry>,
    __comp: *mut DefaultForegroundTaskRunner_DelayedEntryCompare,
) {
    let len = __Cr_op_sub_T_T_218_cf9af::<DefaultForegroundTaskRunner_DelayedEntry>(__last, __first);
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
    __first: __wrap_iter<*mut CompilationUnitQueues_BigUnit>,
    __last: __wrap_iter<*mut CompilationUnitQueues_BigUnit>,
    mut __comp: __Cr_less_755af<CompilationUnitQueues_BigUnit>,
) {
    __push_heap_51dd(__first, __last, &raw mut __comp);
}

#[inline]
pub unsafe fn push_heap_e1ed(
    __first: __wrap_iter<*mut CompilationUnitQueues_NonblockingPriorityUnit>,
    __last: __wrap_iter<*mut CompilationUnitQueues_NonblockingPriorityUnit>,
    mut __comp: __Cr_less_755af<CompilationUnitQueues_NonblockingPriorityUnit>,
) {
    __push_heap_1811(__first, __last, &raw mut __comp);
}

#[inline]
pub unsafe fn push_heap_d5cc(
    __first: __wrap_iter<*mut *mut InliningTree>,
    __last: __wrap_iter<*mut *mut InliningTree>,
    mut __comp: TreeNodeOrdering,
) {
    __push_heap_7c55(__first, __last, &raw mut __comp);
}

#[inline]
pub unsafe fn push_heap_a99c(
    __first: __wrap_iter<*mut DefaultForegroundTaskRunner_DelayedEntry>,
    __last: __wrap_iter<*mut DefaultForegroundTaskRunner_DelayedEntry>,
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
