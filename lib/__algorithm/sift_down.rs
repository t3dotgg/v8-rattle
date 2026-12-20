//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__algorithm/sift_down.h

use crate::lib::__algorithm::comp::__Cr___less_9257e;
use crate::lib::__algorithm::iterator_operations::{_IterOps__ClassicAlgPolicy, _IterOps__RangeAlgPolicy};
use crate::lib::__algorithm::make_projected::_ProjectedPred_less_member;
use crate::lib::__functional::operations::{__Cr_less_755af, greater};
use crate::lib::__iterator::wrap_iter::__wrap_iter;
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
pub unsafe fn __sift_down_cb2b(
    __first: *mut FastIterateArray_Entry,
    __comp: *mut FastIterateArray_Lambda,
    __len: isize,
    mut __start: isize,
) {
    // left-child of __start is at 2 * __start + 1
    // right-child of __start is at 2 * __start + 2
    let mut child = __start;
    if __len < 2 || (__len - 2) / 2 < child {
        return;
    }
    child = 2isize.wrapping_mul(child).wrapping_add(1);
    if child.wrapping_add(1) < __len
        && FastIterateArray_Lambda::call(__comp, *__first.offset(child), *__first.offset(child.wrapping_add(1)))
    {
        // right-child exists and is greater than left-child
        child = child.wrapping_add(1);
    }
    // check if we are in heap-order
    if FastIterateArray_Lambda::call(__comp, *__first.offset(child), *__first.offset(__start)) {
        // we are, __start is larger than its largest child
        return;
    }
    let top =
        *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<FastIterateArray_Entry>(__first.offset(__start));
    loop {
        // we are not in heap-order, swap the parent with its largest child
        *__first.offset(__start) =
            *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<FastIterateArray_Entry>(__first.offset(child));
        __start = child;
        if (__len - 2) / 2 < child {
            break;
        }
        // recompute the child based off of the updated parent
        child = 2isize.wrapping_mul(child).wrapping_add(1);
        if child.wrapping_add(1) < __len
            && FastIterateArray_Lambda::call(__comp, *__first.offset(child), *__first.offset(child.wrapping_add(1)))
        {
            // right-child exists and is greater than left-child
            child = child.wrapping_add(1);
        }
        // check if we are in heap-order
        if FastIterateArray_Lambda::call(__comp, *__first.offset(child), top) {
            break;
        }
    }
    *__first.offset(__start) = top;
}

#[inline]
pub unsafe fn __sift_down_2315(
    __first: __deque_iterator_31f5,
    __comp: *mut OptimizingCompileOutputQueue_InstallGeneratedBuiltins_Lambda,
    __len: isize,
    mut __start: isize,
) {
    // left-child of __start is at 2 * __start + 1
    // right-child of __start is at 2 * __start + 2
    let mut child = __start;
    if __len < 2 || (__len - 2) / 2 < child {
        return;
    }
    child = 2isize.wrapping_mul(child).wrapping_add(1);
    if child.wrapping_add(1) < __len
        && OptimizingCompileOutputQueue_InstallGeneratedBuiltins_Lambda::call(
            __comp,
            *__first.op_index(child),
            *__first.op_index(child.wrapping_add(1)),
        )
    {
        // right-child exists and is greater than left-child
        child = child.wrapping_add(1);
    }
    // check if we are in heap-order
    if OptimizingCompileOutputQueue_InstallGeneratedBuiltins_Lambda::call(
        __comp,
        *__first.op_index(child),
        *__first.op_index(__start),
    ) {
        // we are, __start is larger than its largest child
        return;
    }
    let top = *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_c7bf3::<TurbofanCompilationJob>(
        __first.op_add::<64>(__start),
    );
    loop {
        // we are not in heap-order, swap the parent with its largest child
        *__first.op_index(__start) = *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_c7bf3::<TurbofanCompilationJob>(
            __first.op_add::<64>(child),
        );
        __start = child;
        if (__len - 2) / 2 < child {
            break;
        }
        // recompute the child based off of the updated parent
        child = 2isize.wrapping_mul(child).wrapping_add(1);
        if child.wrapping_add(1) < __len
            && OptimizingCompileOutputQueue_InstallGeneratedBuiltins_Lambda::call(
                __comp,
                *__first.op_index(child),
                *__first.op_index(child.wrapping_add(1)),
            )
        {
            // right-child exists and is greater than left-child
            child = child.wrapping_add(1);
        }
        // check if we are in heap-order
        if OptimizingCompileOutputQueue_InstallGeneratedBuiltins_Lambda::call(__comp, *__first.op_index(child), top) {
            break;
        }
    }
    *__first.op_index(__start) = top;
}

#[inline]
pub unsafe fn __sift_down_d88d(
    __first: __deque_iterator_933d,
    __comp: *mut CodeGenerator_AssembleCode_Lambda,
    __len: isize,
    mut __start: isize,
) {
    // left-child of __start is at 2 * __start + 1
    // right-child of __start is at 2 * __start + 2
    let mut child = __start;
    if __len < 2 || (__len - 2) / 2 < child {
        return;
    }
    child = 2isize.wrapping_mul(child).wrapping_add(1);
    if child.wrapping_add(1) < __len
        && CodeGenerator_AssembleCode_Lambda::call(
            __comp,
            *__first.op_index(child),
            *__first.op_index(child.wrapping_add(1)),
        )
    {
        // right-child exists and is greater than left-child
        child = child.wrapping_add(1);
    }
    // check if we are in heap-order
    if CodeGenerator_AssembleCode_Lambda::call(__comp, *__first.op_index(child), *__first.op_index(__start)) {
        // we are, __start is larger than its largest child
        return;
    }
    let top =
        *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_c7bf3::<DeoptimizationExit>(__first.op_add::<64>(__start));
    loop {
        // we are not in heap-order, swap the parent with its largest child
        *__first.op_index(__start) = *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_c7bf3::<DeoptimizationExit>(
            __first.op_add::<64>(child),
        );
        __start = child;
        if (__len - 2) / 2 < child {
            break;
        }
        // recompute the child based off of the updated parent
        child = 2isize.wrapping_mul(child).wrapping_add(1);
        if child.wrapping_add(1) < __len
            && CodeGenerator_AssembleCode_Lambda::call(
                __comp,
                *__first.op_index(child),
                *__first.op_index(child.wrapping_add(1)),
            )
        {
            // right-child exists and is greater than left-child
            child = child.wrapping_add(1);
        }
        // check if we are in heap-order
        if CodeGenerator_AssembleCode_Lambda::call(__comp, *__first.op_index(child), top) {
            break;
        }
    }
    *__first.op_index(__start) = top;
}

#[inline]
pub unsafe fn __sift_down_b235(
    __first: *mut *const TemplateHashMapEntry_d008,
    __comp: *mut PendingDependencies_InstallAllPredictable_Lambda,
    __len: isize,
    mut __start: isize,
) {
    // left-child of __start is at 2 * __start + 1
    // right-child of __start is at 2 * __start + 2
    let mut child = __start;
    if __len < 2 || (__len - 2) / 2 < child {
        return;
    }
    child = 2isize.wrapping_mul(child).wrapping_add(1);
    if child.wrapping_add(1) < __len
        && PendingDependencies_InstallAllPredictable_Lambda::call(
            __comp,
            *__first.offset(child),
            *__first.offset(child.wrapping_add(1)),
        )
    {
        // right-child exists and is greater than left-child
        child = child.wrapping_add(1);
    }
    // check if we are in heap-order
    if PendingDependencies_InstallAllPredictable_Lambda::call(__comp, *__first.offset(child), *__first.offset(__start))
    {
        // we are, __start is larger than its largest child
        return;
    }
    let top = *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<*const TemplateHashMapEntry_d008>(
        __first.offset(__start),
    );
    loop {
        // we are not in heap-order, swap the parent with its largest child
        *__first.offset(__start) = *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<
            *const TemplateHashMapEntry_d008,
        >(__first.offset(child));
        __start = child;
        if (__len - 2) / 2 < child {
            break;
        }
        // recompute the child based off of the updated parent
        child = 2isize.wrapping_mul(child).wrapping_add(1);
        if child.wrapping_add(1) < __len
            && PendingDependencies_InstallAllPredictable_Lambda::call(
                __comp,
                *__first.offset(child),
                *__first.offset(child.wrapping_add(1)),
            )
        {
            // right-child exists and is greater than left-child
            child = child.wrapping_add(1);
        }
        // check if we are in heap-order
        if PendingDependencies_InstallAllPredictable_Lambda::call(__comp, *__first.offset(child), top) {
            break;
        }
    }
    *__first.offset(__start) = top;
}

#[inline]
pub unsafe fn __sift_down_2a39(
    __first: *mut i32,
    __comp: *mut GraphBuilder_Run_Lambda,
    __len: isize,
    mut __start: isize,
) {
    // left-child of __start is at 2 * __start + 1
    // right-child of __start is at 2 * __start + 2
    let mut child = __start;
    if __len < 2 || (__len - 2) / 2 < child {
        return;
    }
    child = 2isize.wrapping_mul(child).wrapping_add(1);
    if child.wrapping_add(1) < __len
        && GraphBuilder_Run_Lambda::call(
            __comp,
            *__first.offset(child) as usize,
            *__first.offset(child.wrapping_add(1)) as usize,
        )
    {
        // right-child exists and is greater than left-child
        child = child.wrapping_add(1);
    }
    // check if we are in heap-order
    if GraphBuilder_Run_Lambda::call(__comp, *__first.offset(child) as usize, *__first.offset(__start) as usize) {
        // we are, __start is larger than its largest child
        return;
    }
    let top = *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<i32>(__first.offset(__start));
    loop {
        // we are not in heap-order, swap the parent with its largest child
        *__first.offset(__start) =
            *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<i32>(__first.offset(child));
        __start = child;
        if (__len - 2) / 2 < child {
            break;
        }
        // recompute the child based off of the updated parent
        child = 2isize.wrapping_mul(child).wrapping_add(1);
        if child.wrapping_add(1) < __len
            && GraphBuilder_Run_Lambda::call(
                __comp,
                *__first.offset(child) as usize,
                *__first.offset(child.wrapping_add(1)) as usize,
            )
        {
            // right-child exists and is greater than left-child
            child = child.wrapping_add(1);
        }
        // check if we are in heap-order
        if GraphBuilder_Run_Lambda::call(__comp, *__first.offset(child) as usize, top as usize) {
            break;
        }
    }
    *__first.offset(__start) = top;
}

#[inline]
pub unsafe fn __sift_down_d132(
    __first: *mut pair<usize, u32>,
    __comp: *mut op_shl_Lambda_307,
    __len: isize,
    mut __start: isize,
) {
    // left-child of __start is at 2 * __start + 1
    // right-child of __start is at 2 * __start + 2
    let mut child = __start;
    if __len < 2 || (__len - 2) / 2 < child {
        return;
    }
    child = 2isize.wrapping_mul(child).wrapping_add(1);
    if child.wrapping_add(1) < __len
        && op_shl_Lambda_307::call(__comp, *__first.offset(child), *__first.offset(child.wrapping_add(1)))
    {
        // right-child exists and is greater than left-child
        child = child.wrapping_add(1);
    }
    // check if we are in heap-order
    if op_shl_Lambda_307::call(__comp, *__first.offset(child), *__first.offset(__start)) {
        // we are, __start is larger than its largest child
        return;
    }
    let mut top =
        *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<pair<usize, u32>>(__first.offset(__start));
    loop {
        // we are not in heap-order, swap the parent with its largest child
        pair::<usize, u32>::__Cr_op_assign_T_a1b69(
            __first.offset(__start),
            _IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<pair<usize, u32>>(__first.offset(child)),
        );
        __start = child;
        if (__len - 2) / 2 < child {
            break;
        }
        // recompute the child based off of the updated parent
        child = 2isize.wrapping_mul(child).wrapping_add(1);
        if child.wrapping_add(1) < __len
            && op_shl_Lambda_307::call(__comp, *__first.offset(child), *__first.offset(child.wrapping_add(1)))
        {
            // right-child exists and is greater than left-child
            child = child.wrapping_add(1);
        }
        // check if we are in heap-order
        if op_shl_Lambda_307::call(__comp, *__first.offset(child), top) {
            break;
        }
    }
    pair::<usize, u32>::__Cr_op_assign_T_a1b69(__first.offset(__start), &raw mut top);
}

#[inline]
pub unsafe fn __sift_down_6130(
    __first: *mut pair<*const rt::c_void, *const rt::c_void>,
    __comp: *mut TracedHandles_GetNodeBounds_Lambda,
    __len: isize,
    mut __start: isize,
) {
    // left-child of __start is at 2 * __start + 1
    // right-child of __start is at 2 * __start + 2
    let mut child = __start;
    if __len < 2 || (__len - 2) / 2 < child {
        return;
    }
    child = 2isize.wrapping_mul(child).wrapping_add(1);
    if child.wrapping_add(1) < __len
        && TracedHandles_GetNodeBounds_Lambda::call_b8ca(
            __comp,
            *__first.offset(child),
            *__first.offset(child.wrapping_add(1)),
        )
    {
        // right-child exists and is greater than left-child
        child = child.wrapping_add(1);
    }
    // check if we are in heap-order
    if TracedHandles_GetNodeBounds_Lambda::call_b8ca(__comp, *__first.offset(child), *__first.offset(__start)) {
        // we are, __start is larger than its largest child
        return;
    }
    let mut top = *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<pair<*const rt::c_void, *const rt::c_void>>(
        __first.offset(__start),
    );
    loop {
        // we are not in heap-order, swap the parent with its largest child
        pair::<*const rt::c_void, *const rt::c_void>::__Cr_op_assign_T_a1b69(
            __first.offset(__start),
            _IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<pair<*const rt::c_void, *const rt::c_void>>(
                __first.offset(child),
            ),
        );
        __start = child;
        if (__len - 2) / 2 < child {
            break;
        }
        // recompute the child based off of the updated parent
        child = 2isize.wrapping_mul(child).wrapping_add(1);
        if child.wrapping_add(1) < __len
            && TracedHandles_GetNodeBounds_Lambda::call_b8ca(
                __comp,
                *__first.offset(child),
                *__first.offset(child.wrapping_add(1)),
            )
        {
            // right-child exists and is greater than left-child
            child = child.wrapping_add(1);
        }
        // check if we are in heap-order
        if TracedHandles_GetNodeBounds_Lambda::call_b8ca(__comp, *__first.offset(child), top) {
            break;
        }
    }
    pair::<*const rt::c_void, *const rt::c_void>::__Cr_op_assign_T_a1b69(__first.offset(__start), &raw mut top);
}

#[inline]
pub unsafe fn __sift_down_f75a(
    __first: *mut *mut BasePage,
    __comp: *mut PrepareForSweepVisitor_VisitNormalPageSpace_Lambda_927,
    __len: isize,
    mut __start: isize,
) {
    // left-child of __start is at 2 * __start + 1
    // right-child of __start is at 2 * __start + 2
    let mut child = __start;
    if __len < 2 || (__len - 2) / 2 < child {
        return;
    }
    child = 2isize.wrapping_mul(child).wrapping_add(1);
    if child.wrapping_add(1) < __len
        && PrepareForSweepVisitor_VisitNormalPageSpace_Lambda_927::call(
            __comp,
            *__first.offset(child),
            *__first.offset(child.wrapping_add(1)),
        )
    {
        // right-child exists and is greater than left-child
        child = child.wrapping_add(1);
    }
    // check if we are in heap-order
    if PrepareForSweepVisitor_VisitNormalPageSpace_Lambda_927::call(
        __comp,
        *__first.offset(child),
        *__first.offset(__start),
    ) {
        // we are, __start is larger than its largest child
        return;
    }
    let top = *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<*mut BasePage>(__first.offset(__start));
    loop {
        // we are not in heap-order, swap the parent with its largest child
        *__first.offset(__start) =
            *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<*mut BasePage>(__first.offset(child));
        __start = child;
        if (__len - 2) / 2 < child {
            break;
        }
        // recompute the child based off of the updated parent
        child = 2isize.wrapping_mul(child).wrapping_add(1);
        if child.wrapping_add(1) < __len
            && PrepareForSweepVisitor_VisitNormalPageSpace_Lambda_927::call(
                __comp,
                *__first.offset(child),
                *__first.offset(child.wrapping_add(1)),
            )
        {
            // right-child exists and is greater than left-child
            child = child.wrapping_add(1);
        }
        // check if we are in heap-order
        if PrepareForSweepVisitor_VisitNormalPageSpace_Lambda_927::call(__comp, *__first.offset(child), top) {
            break;
        }
    }
    *__first.offset(__start) = top;
}

#[inline]
pub unsafe fn __sift_down_1a4c(
    __first: *mut pair<usize, *mut NormalPage>,
    __comp: *mut MarkCompactCollector_CollectEvacuationCandidates_Lambda,
    __len: isize,
    mut __start: isize,
) {
    // left-child of __start is at 2 * __start + 1
    // right-child of __start is at 2 * __start + 2
    let mut child = __start;
    if __len < 2 || (__len - 2) / 2 < child {
        return;
    }
    child = 2isize.wrapping_mul(child).wrapping_add(1);
    if child.wrapping_add(1) < __len
        && MarkCompactCollector_CollectEvacuationCandidates_Lambda::call(
            __comp,
            *__first.offset(child),
            *__first.offset(child.wrapping_add(1)),
        )
    {
        // right-child exists and is greater than left-child
        child = child.wrapping_add(1);
    }
    // check if we are in heap-order
    if MarkCompactCollector_CollectEvacuationCandidates_Lambda::call(
        __comp,
        *__first.offset(child),
        *__first.offset(__start),
    ) {
        // we are, __start is larger than its largest child
        return;
    }
    let mut top = *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<pair<usize, *mut NormalPage>>(
        __first.offset(__start),
    );
    loop {
        // we are not in heap-order, swap the parent with its largest child
        pair::<usize, *mut NormalPage>::__Cr_op_assign_T_a1b69(
            __first.offset(__start),
            _IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<pair<usize, *mut NormalPage>>(
                __first.offset(child),
            ),
        );
        __start = child;
        if (__len - 2) / 2 < child {
            break;
        }
        // recompute the child based off of the updated parent
        child = 2isize.wrapping_mul(child).wrapping_add(1);
        if child.wrapping_add(1) < __len
            && MarkCompactCollector_CollectEvacuationCandidates_Lambda::call(
                __comp,
                *__first.offset(child),
                *__first.offset(child.wrapping_add(1)),
            )
        {
            // right-child exists and is greater than left-child
            child = child.wrapping_add(1);
        }
        // check if we are in heap-order
        if MarkCompactCollector_CollectEvacuationCandidates_Lambda::call(__comp, *__first.offset(child), top) {
            break;
        }
    }
    pair::<usize, *mut NormalPage>::__Cr_op_assign_T_a1b69(__first.offset(__start), &raw mut top);
}

#[inline]
pub unsafe fn __sift_down_58f0(
    __first: *mut ObjectStats_ObjectData,
    __comp: *mut ObjectStats_PrintJSON_Lambda_call_vector_ObjectData_Lambda,
    __len: isize,
    mut __start: isize,
) {
    // left-child of __start is at 2 * __start + 1
    // right-child of __start is at 2 * __start + 2
    let mut child = __start;
    if __len < 2 || (__len - 2) / 2 < child {
        return;
    }
    child = 2isize.wrapping_mul(child).wrapping_add(1);
    if child.wrapping_add(1) < __len
        && ObjectStats_PrintJSON_Lambda_call_vector_ObjectData_Lambda::call(
            __comp,
            __first.offset(child),
            __first.offset(child.wrapping_add(1)),
        )
    {
        // right-child exists and is greater than left-child
        child = child.wrapping_add(1);
    }
    // check if we are in heap-order
    if ObjectStats_PrintJSON_Lambda_call_vector_ObjectData_Lambda::call(
        __comp,
        __first.offset(child),
        __first.offset(__start),
    ) {
        // we are, __start is larger than its largest child
        return;
    }
    let top =
        *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<ObjectStats_ObjectData>(__first.offset(__start));
    loop {
        // we are not in heap-order, swap the parent with its largest child
        *__first.offset(__start) =
            *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<ObjectStats_ObjectData>(__first.offset(child));
        __start = child;
        if (__len - 2) / 2 < child {
            break;
        }
        // recompute the child based off of the updated parent
        child = 2isize.wrapping_mul(child).wrapping_add(1);
        if child.wrapping_add(1) < __len
            && ObjectStats_PrintJSON_Lambda_call_vector_ObjectData_Lambda::call(
                __comp,
                __first.offset(child),
                __first.offset(child.wrapping_add(1)),
            )
        {
            // right-child exists and is greater than left-child
            child = child.wrapping_add(1);
        }
        // check if we are in heap-order
        if ObjectStats_PrintJSON_Lambda_call_vector_ObjectData_Lambda::call(
            __comp,
            __first.offset(child),
            &raw const top,
        ) {
            break;
        }
    }
    *__first.offset(__start) = top;
}

#[inline]
pub unsafe fn __sift_down_8bfe(
    __first: *mut *mut ControlNode,
    __comp: *mut HighestPostDominatingHole_16_Lambda,
    __len: isize,
    mut __start: isize,
) {
    // left-child of __start is at 2 * __start + 1
    // right-child of __start is at 2 * __start + 2
    let mut child = __start;
    if __len < 2 || (__len - 2) / 2 < child {
        return;
    }
    child = 2isize.wrapping_mul(child).wrapping_add(1);
    if child.wrapping_add(1) < __len
        && HighestPostDominatingHole_16_Lambda::call(
            __comp,
            *__first.offset(child),
            *__first.offset(child.wrapping_add(1)),
        )
    {
        // right-child exists and is greater than left-child
        child = child.wrapping_add(1);
    }
    // check if we are in heap-order
    if HighestPostDominatingHole_16_Lambda::call(__comp, *__first.offset(child), *__first.offset(__start)) {
        // we are, __start is larger than its largest child
        return;
    }
    let top = *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<*mut ControlNode>(__first.offset(__start));
    loop {
        // we are not in heap-order, swap the parent with its largest child
        *__first.offset(__start) =
            *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<*mut ControlNode>(__first.offset(child));
        __start = child;
        if (__len - 2) / 2 < child {
            break;
        }
        // recompute the child based off of the updated parent
        child = 2isize.wrapping_mul(child).wrapping_add(1);
        if child.wrapping_add(1) < __len
            && HighestPostDominatingHole_16_Lambda::call(
                __comp,
                *__first.offset(child),
                *__first.offset(child.wrapping_add(1)),
            )
        {
            // right-child exists and is greater than left-child
            child = child.wrapping_add(1);
        }
        // check if we are in heap-order
        if HighestPostDominatingHole_16_Lambda::call(__comp, *__first.offset(child), top) {
            break;
        }
    }
    *__first.offset(__start) = top;
}

#[inline]
pub unsafe fn __sift_down_d386(__first: AtomicSlot, __comp: *mut SortIndices_Lambda, __len: i32, mut __start: i32) {
    // left-child of __start is at 2 * __start + 1
    // right-child of __start is at 2 * __start + 2
    let mut child = __start;
    if __len < 2 || (__len - 2) / 2 < child {
        return;
    }
    child = 2i32.wrapping_mul(child).wrapping_add(1);
    if child.wrapping_add(1) < __len
        && SortIndices_Lambda::call(
            __comp,
            __first.op_index(child).to_u32(),
            __first.op_index(child.wrapping_add(1)).to_u32(),
        )
    {
        // right-child exists and is greater than left-child
        child = child.wrapping_add(1);
    }
    // check if we are in heap-order
    if SortIndices_Lambda::call(__comp, __first.op_index(child).to_u32(), __first.op_index(__start).to_u32()) {
        // we are, __start is larger than its largest child
        return;
    }
    let top = _IterOps__ClassicAlgPolicy::__iter_move_AtomicSlot_ref(
        __first.base.internal_op_add_u32_const_32ef9(__start as u32),
    )
    .to_u32();
    loop {
        // we are not in heap-order, swap the parent with its largest child
        AtomicSlot_Reference::op_assign_Reference_ref(
            &mut __first.op_index(__start),
            _IterOps__ClassicAlgPolicy::__iter_move_AtomicSlot_ref(
                __first.base.internal_op_add_u32_const_32ef9(child as u32),
            ),
        );
        __start = child;
        if (__len - 2) / 2 < child {
            break;
        }
        // recompute the child based off of the updated parent
        child = 2i32.wrapping_mul(child).wrapping_add(1);
        if child.wrapping_add(1) < __len
            && SortIndices_Lambda::call(
                __comp,
                __first.op_index(child).to_u32(),
                __first.op_index(child.wrapping_add(1)).to_u32(),
            )
        {
            // right-child exists and is greater than left-child
            child = child.wrapping_add(1);
        }
        // check if we are in heap-order
        if SortIndices_Lambda::call(__comp, __first.op_index(child).to_u32(), top) {
            break;
        }
    }
    AtomicSlot_Reference::op_assign(&mut __first.op_index(__start), top);
}

#[inline]
pub unsafe fn __sift_down_216b(
    __first: *mut Handle<String_>,
    __comp: *mut Module_GetModuleNamespace_Lambda,
    __len: isize,
    mut __start: isize,
) {
    // left-child of __start is at 2 * __start + 1
    // right-child of __start is at 2 * __start + 2
    let mut child = __start;
    if __len < 2 || (__len - 2) / 2 < child {
        return;
    }
    child = 2isize.wrapping_mul(child).wrapping_add(1);
    if child.wrapping_add(1) < __len
        && Module_GetModuleNamespace_Lambda::call(
            __comp,
            *__first.offset(child),
            *__first.offset(child.wrapping_add(1)),
        )
    {
        // right-child exists and is greater than left-child
        child = child.wrapping_add(1);
    }
    // check if we are in heap-order
    if Module_GetModuleNamespace_Lambda::call(__comp, *__first.offset(child), *__first.offset(__start)) {
        // we are, __start is larger than its largest child
        return;
    }
    let top = *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<Handle<String_>>(__first.offset(__start));
    loop {
        // we are not in heap-order, swap the parent with its largest child
        *__first.offset(__start) =
            *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<Handle<String_>>(__first.offset(child));
        __start = child;
        if (__len - 2) / 2 < child {
            break;
        }
        // recompute the child based off of the updated parent
        child = 2isize.wrapping_mul(child).wrapping_add(1);
        if child.wrapping_add(1) < __len
            && Module_GetModuleNamespace_Lambda::call(
                __comp,
                *__first.offset(child),
                *__first.offset(child.wrapping_add(1)),
            )
        {
            // right-child exists and is greater than left-child
            child = child.wrapping_add(1);
        }
        // check if we are in heap-order
        if Module_GetModuleNamespace_Lambda::call(__comp, *__first.offset(child), top) {
            break;
        }
    }
    *__first.offset(__start) = top;
}

#[inline]
pub unsafe fn __sift_down_8bfc(
    __first: *mut *mut Variable,
    __comp: *mut CollectScopeTree_Lambda,
    __len: isize,
    mut __start: isize,
) {
    // left-child of __start is at 2 * __start + 1
    // right-child of __start is at 2 * __start + 2
    let mut child = __start;
    if __len < 2 || (__len - 2) / 2 < child {
        return;
    }
    child = 2isize.wrapping_mul(child).wrapping_add(1);
    if child.wrapping_add(1) < __len
        && CollectScopeTree_Lambda::call(__comp, *__first.offset(child), *__first.offset(child.wrapping_add(1)))
    {
        // right-child exists and is greater than left-child
        child = child.wrapping_add(1);
    }
    // check if we are in heap-order
    if CollectScopeTree_Lambda::call(__comp, *__first.offset(child), *__first.offset(__start)) {
        // we are, __start is larger than its largest child
        return;
    }
    let top = *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<*mut Variable>(__first.offset(__start));
    loop {
        // we are not in heap-order, swap the parent with its largest child
        *__first.offset(__start) =
            *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<*mut Variable>(__first.offset(child));
        __start = child;
        if (__len - 2) / 2 < child {
            break;
        }
        // recompute the child based off of the updated parent
        child = 2isize.wrapping_mul(child).wrapping_add(1);
        if child.wrapping_add(1) < __len
            && CollectScopeTree_Lambda::call(__comp, *__first.offset(child), *__first.offset(child.wrapping_add(1)))
        {
            // right-child exists and is greater than left-child
            child = child.wrapping_add(1);
        }
        // check if we are in heap-order
        if CollectScopeTree_Lambda::call(__comp, *__first.offset(child), top) {
            break;
        }
    }
    *__first.offset(__start) = top;
}

#[inline]
pub unsafe fn __sift_down_004a(
    __first: __wrap_iter<*mut u32>,
    __comp: *mut Serializer_OptimizeBackReferences_Lambda,
    __len: isize,
    mut __start: isize,
) {
    // left-child of __start is at 2 * __start + 1
    // right-child of __start is at 2 * __start + 2
    let mut child = __start;
    if __len < 2 || (__len - 2) / 2 < child {
        return;
    }
    child = 2isize.wrapping_mul(child).wrapping_add(1);
    if child.wrapping_add(1) < __len
        && Serializer_OptimizeBackReferences_Lambda::call(
            __comp,
            *__first.__Cr_op_index_isize_const_5890f(child),
            *__first.__Cr_op_index_isize_const_5890f(child.wrapping_add(1)),
        )
    {
        // right-child exists and is greater than left-child
        child = child.wrapping_add(1);
    }
    // check if we are in heap-order
    if Serializer_OptimizeBackReferences_Lambda::call(
        __comp,
        *__first.__Cr_op_index_isize_const_5890f(child),
        *__first.__Cr_op_index_isize_const_5890f(__start),
    ) {
        // we are, __start is larger than its largest child
        return;
    }
    let top = *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_d367d::<u32>(
        __first.__Cr_op_add_isize_const_972f5(__start),
    );
    loop {
        // we are not in heap-order, swap the parent with its largest child
        *__first.__Cr_op_index_isize_const_5890f(__start) = *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_d367d::<
            u32,
        >(__first.__Cr_op_add_isize_const_972f5(child));
        __start = child;
        if (__len - 2) / 2 < child {
            break;
        }
        // recompute the child based off of the updated parent
        child = 2isize.wrapping_mul(child).wrapping_add(1);
        if child.wrapping_add(1) < __len
            && Serializer_OptimizeBackReferences_Lambda::call(
                __comp,
                *__first.__Cr_op_index_isize_const_5890f(child),
                *__first.__Cr_op_index_isize_const_5890f(child.wrapping_add(1)),
            )
        {
            // right-child exists and is greater than left-child
            child = child.wrapping_add(1);
        }
        // check if we are in heap-order
        if Serializer_OptimizeBackReferences_Lambda::call(__comp, *__first.__Cr_op_index_isize_const_5890f(child), top)
        {
            break;
        }
    }
    *__first.__Cr_op_index_isize_const_5890f(__start) = top;
}

#[inline]
pub unsafe fn __sift_down_5cb0(
    __first: *mut *mut Cluster,
    __comp: *mut BuiltinsSorter_SortClusters_Lambda_144,
    __len: isize,
    mut __start: isize,
) {
    // left-child of __start is at 2 * __start + 1
    // right-child of __start is at 2 * __start + 2
    let mut child = __start;
    if __len < 2 || (__len - 2) / 2 < child {
        return;
    }
    child = 2isize.wrapping_mul(child).wrapping_add(1);
    if child.wrapping_add(1) < __len
        && BuiltinsSorter_SortClusters_Lambda_144::call(
            __comp,
            *__first.offset(child),
            *__first.offset(child.wrapping_add(1)),
        )
    {
        // right-child exists and is greater than left-child
        child = child.wrapping_add(1);
    }
    // check if we are in heap-order
    if BuiltinsSorter_SortClusters_Lambda_144::call(__comp, *__first.offset(child), *__first.offset(__start)) {
        // we are, __start is larger than its largest child
        return;
    }
    let top = *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<*mut Cluster>(__first.offset(__start));
    loop {
        // we are not in heap-order, swap the parent with its largest child
        *__first.offset(__start) =
            *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<*mut Cluster>(__first.offset(child));
        __start = child;
        if (__len - 2) / 2 < child {
            break;
        }
        // recompute the child based off of the updated parent
        child = 2isize.wrapping_mul(child).wrapping_add(1);
        if child.wrapping_add(1) < __len
            && BuiltinsSorter_SortClusters_Lambda_144::call(
                __comp,
                *__first.offset(child),
                *__first.offset(child.wrapping_add(1)),
            )
        {
            // right-child exists and is greater than left-child
            child = child.wrapping_add(1);
        }
        // check if we are in heap-order
        if BuiltinsSorter_SortClusters_Lambda_144::call(__comp, *__first.offset(child), top) {
            break;
        }
    }
    *__first.offset(__start) = top;
}

#[inline]
pub unsafe fn __sift_down_7ba9(
    __first: *mut BuiltinsSorter_BuiltinDensitySlot,
    __comp: *mut BuiltinsSorter_InitializeClusters_Lambda,
    __len: isize,
    mut __start: isize,
) {
    // left-child of __start is at 2 * __start + 1
    // right-child of __start is at 2 * __start + 2
    let mut child = __start;
    if __len < 2 || (__len - 2) / 2 < child {
        return;
    }
    child = 2isize.wrapping_mul(child).wrapping_add(1);
    if child.wrapping_add(1) < __len
        && BuiltinsSorter_InitializeClusters_Lambda::call(
            __comp,
            *__first.offset(child),
            *__first.offset(child.wrapping_add(1)),
        )
    {
        // right-child exists and is greater than left-child
        child = child.wrapping_add(1);
    }
    // check if we are in heap-order
    if BuiltinsSorter_InitializeClusters_Lambda::call(__comp, *__first.offset(child), *__first.offset(__start)) {
        // we are, __start is larger than its largest child
        return;
    }
    let top = *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<BuiltinsSorter_BuiltinDensitySlot>(
        __first.offset(__start),
    );
    loop {
        // we are not in heap-order, swap the parent with its largest child
        *__first.offset(__start) = *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<
            BuiltinsSorter_BuiltinDensitySlot,
        >(__first.offset(child));
        __start = child;
        if (__len - 2) / 2 < child {
            break;
        }
        // recompute the child based off of the updated parent
        child = 2isize.wrapping_mul(child).wrapping_add(1);
        if child.wrapping_add(1) < __len
            && BuiltinsSorter_InitializeClusters_Lambda::call(
                __comp,
                *__first.offset(child),
                *__first.offset(child.wrapping_add(1)),
            )
        {
            // right-child exists and is greater than left-child
            child = child.wrapping_add(1);
        }
        // check if we are in heap-order
        if BuiltinsSorter_InitializeClusters_Lambda::call(__comp, *__first.offset(child), top) {
            break;
        }
    }
    *__first.offset(__start) = top;
}

#[inline]
pub unsafe fn __sift_down_ddd2(
    __first: *mut LiftoffStackSlots_Slot,
    __comp: *mut LiftoffStackSlots_SortInPushOrder_Lambda,
    __len: isize,
    mut __start: isize,
) {
    // left-child of __start is at 2 * __start + 1
    // right-child of __start is at 2 * __start + 2
    let mut child = __start;
    if __len < 2 || (__len - 2) / 2 < child {
        return;
    }
    child = 2isize.wrapping_mul(child).wrapping_add(1);
    if child.wrapping_add(1) < __len
        && LiftoffStackSlots_SortInPushOrder_Lambda::call(
            __comp,
            __first.offset(child),
            __first.offset(child.wrapping_add(1)),
        )
    {
        // right-child exists and is greater than left-child
        child = child.wrapping_add(1);
    }
    // check if we are in heap-order
    if LiftoffStackSlots_SortInPushOrder_Lambda::call(__comp, __first.offset(child), __first.offset(__start)) {
        // we are, __start is larger than its largest child
        return;
    }
    let top =
        *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<LiftoffStackSlots_Slot>(__first.offset(__start));
    loop {
        // we are not in heap-order, swap the parent with its largest child
        *__first.offset(__start) =
            *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<LiftoffStackSlots_Slot>(__first.offset(child));
        __start = child;
        if (__len - 2) / 2 < child {
            break;
        }
        // recompute the child based off of the updated parent
        child = 2isize.wrapping_mul(child).wrapping_add(1);
        if child.wrapping_add(1) < __len
            && LiftoffStackSlots_SortInPushOrder_Lambda::call(
                __comp,
                __first.offset(child),
                __first.offset(child.wrapping_add(1)),
            )
        {
            // right-child exists and is greater than left-child
            child = child.wrapping_add(1);
        }
        // check if we are in heap-order
        if LiftoffStackSlots_SortInPushOrder_Lambda::call(__comp, __first.offset(child), &raw const top) {
            break;
        }
    }
    *__first.offset(__start) = top;
}

#[inline]
pub unsafe fn __sift_down_0398(
    __first: *mut unique_ptr_WasmCode,
    __comp: *mut NativeModule_TransferNewOwnedCodeLocked_Lambda,
    __len: isize,
    mut __start: isize,
) {
    // left-child of __start is at 2 * __start + 1
    // right-child of __start is at 2 * __start + 2
    let mut child = __start;
    if __len < 2 || (__len - 2) / 2 < child {
        return;
    }
    child = 2isize.wrapping_mul(child).wrapping_add(1);
    if child.wrapping_add(1) < __len
        && NativeModule_TransferNewOwnedCodeLocked_Lambda::call(
            __comp,
            *__first.offset(child),
            *__first.offset(child.wrapping_add(1)),
        )
    {
        // right-child exists and is greater than left-child
        child = child.wrapping_add(1);
    }
    // check if we are in heap-order
    if NativeModule_TransferNewOwnedCodeLocked_Lambda::call(__comp, *__first.offset(child), *__first.offset(__start)) {
        // we are, __start is larger than its largest child
        return;
    }
    let mut top = unique_ptr_WasmCode::new(_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<
        unique_ptr_WasmCode,
    >(__first.offset(__start)));
    let _top = rt::guard(&raw mut top);
    loop {
        // we are not in heap-order, swap the parent with its largest child
        unique_ptr_WasmCode::op_assign_unique_ptr_WasmCode_ref(
            __first.offset(__start),
            _IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<unique_ptr_WasmCode>(__first.offset(child)),
        );
        __start = child;
        if (__len - 2) / 2 < child {
            break;
        }
        // recompute the child based off of the updated parent
        child = 2isize.wrapping_mul(child).wrapping_add(1);
        if child.wrapping_add(1) < __len
            && NativeModule_TransferNewOwnedCodeLocked_Lambda::call(
                __comp,
                *__first.offset(child),
                *__first.offset(child.wrapping_add(1)),
            )
        {
            // right-child exists and is greater than left-child
            child = child.wrapping_add(1);
        }
        // check if we are in heap-order
        if NativeModule_TransferNewOwnedCodeLocked_Lambda::call(__comp, *__first.offset(child), top) {
            break;
        }
    }
    unique_ptr_WasmCode::op_assign_unique_ptr_WasmCode_ref(__first.offset(__start), &raw mut top);
}

#[inline]
pub unsafe fn __sift_down_470e(
    __first: *mut u32,
    __comp: *mut ExternalReferenceList_ctor_Lambda,
    __len: isize,
    mut __start: isize,
) {
    // left-child of __start is at 2 * __start + 1
    // right-child of __start is at 2 * __start + 2
    let mut child = __start;
    if __len < 2 || (__len - 2) / 2 < child {
        return;
    }
    child = 2isize.wrapping_mul(child).wrapping_add(1);
    if child.wrapping_add(1) < __len
        && ExternalReferenceList_ctor_Lambda::call(
            __comp,
            *__first.offset(child),
            *__first.offset(child.wrapping_add(1)),
        )
    {
        // right-child exists and is greater than left-child
        child = child.wrapping_add(1);
    }
    // check if we are in heap-order
    if ExternalReferenceList_ctor_Lambda::call(__comp, *__first.offset(child), *__first.offset(__start)) {
        // we are, __start is larger than its largest child
        return;
    }
    let top = *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<u32>(__first.offset(__start));
    loop {
        // we are not in heap-order, swap the parent with its largest child
        *__first.offset(__start) =
            *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<u32>(__first.offset(child));
        __start = child;
        if (__len - 2) / 2 < child {
            break;
        }
        // recompute the child based off of the updated parent
        child = 2isize.wrapping_mul(child).wrapping_add(1);
        if child.wrapping_add(1) < __len
            && ExternalReferenceList_ctor_Lambda::call(
                __comp,
                *__first.offset(child),
                *__first.offset(child.wrapping_add(1)),
            )
        {
            // right-child exists and is greater than left-child
            child = child.wrapping_add(1);
        }
        // check if we are in heap-order
        if ExternalReferenceList_ctor_Lambda::call(__comp, *__first.offset(child), top) {
            break;
        }
    }
    *__first.offset(__start) = top;
}

#[inline]
pub unsafe fn __sift_down_WasmCode_ptr_ptr<T: Copy>(
    __first: *mut *mut WasmCode,
    __comp: *mut WasmWrapperCache_Free_Lambda<T>,
    __len: isize,
    mut __start: isize,
) {
    // left-child of __start is at 2 * __start + 1
    // right-child of __start is at 2 * __start + 2
    let mut child = __start;
    if __len < 2 || (__len - 2) / 2 < child {
        return;
    }
    child = 2isize.wrapping_mul(child).wrapping_add(1);
    if child.wrapping_add(1) < __len
        && WasmWrapperCache_Free_Lambda::<T>::call(
            __comp,
            *__first.offset(child),
            *__first.offset(child.wrapping_add(1)),
        )
    {
        // right-child exists and is greater than left-child
        child = child.wrapping_add(1);
    }
    // check if we are in heap-order
    if WasmWrapperCache_Free_Lambda::<T>::call(__comp, *__first.offset(child), *__first.offset(__start)) {
        // we are, __start is larger than its largest child
        return;
    }
    let top = *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<*mut WasmCode>(__first.offset(__start));
    loop {
        // we are not in heap-order, swap the parent with its largest child
        *__first.offset(__start) =
            *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<*mut WasmCode>(__first.offset(child));
        __start = child;
        if (__len - 2) / 2 < child {
            break;
        }
        // recompute the child based off of the updated parent
        child = 2isize.wrapping_mul(child).wrapping_add(1);
        if child.wrapping_add(1) < __len
            && WasmWrapperCache_Free_Lambda::<T>::call(
                __comp,
                *__first.offset(child),
                *__first.offset(child.wrapping_add(1)),
            )
        {
            // right-child exists and is greater than left-child
            child = child.wrapping_add(1);
        }
        // check if we are in heap-order
        if WasmWrapperCache_Free_Lambda::<T>::call(__comp, *__first.offset(child), top) {
            break;
        }
    }
    *__first.offset(__start) = top;
}

#[inline]
pub unsafe fn __Cr___sift_down_T_fn_ref_isize_isize_29_11d4b<T: Copy>(
    __first: *mut T,
    __comp: *mut Option<unsafe fn(*const T, *const T) -> bool>,
    __len: isize,
    mut __start: isize,
) {
    // left-child of __start is at 2 * __start + 1
    // right-child of __start is at 2 * __start + 2
    let mut child = __start;
    if __len < 2 || (__len - 2) / 2 < child {
        return;
    }
    child = 2isize.wrapping_mul(child).wrapping_add(1);
    if child.wrapping_add(1) < __len && rt::known(*__comp)(__first.offset(child), __first.offset(child.wrapping_add(1)))
    {
        // right-child exists and is greater than left-child
        child = child.wrapping_add(1);
    }
    // check if we are in heap-order
    if rt::known(*__comp)(__first.offset(child), __first.offset(__start)) {
        // we are, __start is larger than its largest child
        return;
    }
    let top = *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<T>(__first.offset(__start));
    loop {
        // we are not in heap-order, swap the parent with its largest child
        *__first.offset(__start) =
            *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<T>(__first.offset(child));
        __start = child;
        if (__len - 2) / 2 < child {
            break;
        }
        // recompute the child based off of the updated parent
        child = 2isize.wrapping_mul(child).wrapping_add(1);
        if child.wrapping_add(1) < __len
            && rt::known(*__comp)(__first.offset(child), __first.offset(child.wrapping_add(1)))
        {
            // right-child exists and is greater than left-child
            child = child.wrapping_add(1);
        }
        // check if we are in heap-order
        if rt::known(*__comp)(__first.offset(child), &raw const top) {
            break;
        }
    }
    *__first.offset(__start) = top;
}

#[inline]
pub unsafe fn __sift_down_2584(
    __first: *mut BreakLocation,
    __comp: *mut Option<unsafe fn(*const BreakLocation, *const BreakLocation) -> bool>,
    __len: isize,
    mut __start: isize,
) {
    // left-child of __start is at 2 * __start + 1
    // right-child of __start is at 2 * __start + 2
    let mut child = __start;
    if __len < 2 || (__len - 2) / 2 < child {
        return;
    }
    child = 2isize.wrapping_mul(child).wrapping_add(1);
    if child.wrapping_add(1) < __len && rt::known(*__comp)(__first.offset(child), __first.offset(child.wrapping_add(1)))
    {
        // right-child exists and is greater than left-child
        child = child.wrapping_add(1);
    }
    // check if we are in heap-order
    if rt::known(*__comp)(__first.offset(child), __first.offset(__start)) {
        // we are, __start is larger than its largest child
        return;
    }
    let mut top = *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<BreakLocation>(__first.offset(__start));
    loop {
        // we are not in heap-order, swap the parent with its largest child
        BreakLocation::op_assign(
            __first.offset(__start),
            _IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<BreakLocation>(__first.offset(child)),
        );
        __start = child;
        if (__len - 2) / 2 < child {
            break;
        }
        // recompute the child based off of the updated parent
        child = 2isize.wrapping_mul(child).wrapping_add(1);
        if child.wrapping_add(1) < __len
            && rt::known(*__comp)(__first.offset(child), __first.offset(child.wrapping_add(1)))
        {
            // right-child exists and is greater than left-child
            child = child.wrapping_add(1);
        }
        // check if we are in heap-order
        if rt::known(*__comp)(__first.offset(child), &raw const top) {
            break;
        }
    }
    BreakLocation::op_assign(__first.offset(__start), &raw mut top);
}

#[inline]
pub unsafe fn __Cr___sift_down_T_fn_ref_isize_isize_29_c9ee7<T: Copy>(
    __first: *mut *mut T,
    __comp: *mut Option<unsafe fn(*const T, *const T) -> bool>,
    __len: isize,
    mut __start: isize,
) {
    // left-child of __start is at 2 * __start + 1
    // right-child of __start is at 2 * __start + 2
    let mut child = __start;
    if __len < 2 || (__len - 2) / 2 < child {
        return;
    }
    child = 2isize.wrapping_mul(child).wrapping_add(1);
    if child.wrapping_add(1) < __len
        && rt::known(*__comp)(*__first.offset(child), *__first.offset(child.wrapping_add(1)))
    {
        // right-child exists and is greater than left-child
        child = child.wrapping_add(1);
    }
    // check if we are in heap-order
    if rt::known(*__comp)(*__first.offset(child), *__first.offset(__start)) {
        // we are, __start is larger than its largest child
        return;
    }
    let top = *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<*mut T>(__first.offset(__start));
    loop {
        // we are not in heap-order, swap the parent with its largest child
        *__first.offset(__start) =
            *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<*mut T>(__first.offset(child));
        __start = child;
        if (__len - 2) / 2 < child {
            break;
        }
        // recompute the child based off of the updated parent
        child = 2isize.wrapping_mul(child).wrapping_add(1);
        if child.wrapping_add(1) < __len
            && rt::known(*__comp)(*__first.offset(child), *__first.offset(child.wrapping_add(1)))
        {
            // right-child exists and is greater than left-child
            child = child.wrapping_add(1);
        }
        // check if we are in heap-order
        if rt::known(*__comp)(*__first.offset(child), top) {
            break;
        }
    }
    *__first.offset(__start) = top;
}

#[inline]
pub unsafe fn __Cr___sift_down_T_fn_ref_isize_isize_29_74495<T: Copy>(
    __first: *mut T,
    __comp: *mut Option<unsafe fn(T, T) -> bool>,
    __len: isize,
    mut __start: isize,
) {
    // left-child of __start is at 2 * __start + 1
    // right-child of __start is at 2 * __start + 2
    let mut child = __start;
    if __len < 2 || (__len - 2) / 2 < child {
        return;
    }
    child = 2isize.wrapping_mul(child).wrapping_add(1);
    if child.wrapping_add(1) < __len
        && rt::known(*__comp)(*__first.offset(child), *__first.offset(child.wrapping_add(1)))
    {
        // right-child exists and is greater than left-child
        child = child.wrapping_add(1);
    }
    // check if we are in heap-order
    if rt::known(*__comp)(*__first.offset(child), *__first.offset(__start)) {
        // we are, __start is larger than its largest child
        return;
    }
    let top = *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<T>(__first.offset(__start));
    loop {
        // we are not in heap-order, swap the parent with its largest child
        *__first.offset(__start) =
            *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<T>(__first.offset(child));
        __start = child;
        if (__len - 2) / 2 < child {
            break;
        }
        // recompute the child based off of the updated parent
        child = 2isize.wrapping_mul(child).wrapping_add(1);
        if child.wrapping_add(1) < __len
            && rt::known(*__comp)(*__first.offset(child), *__first.offset(child.wrapping_add(1)))
        {
            // right-child exists and is greater than left-child
            child = child.wrapping_add(1);
        }
        // check if we are in heap-order
        if rt::known(*__comp)(*__first.offset(child), top) {
            break;
        }
    }
    *__first.offset(__start) = top;
}

#[inline]
pub unsafe fn __sift_down_1a0d(
    __first: UnalignedSlot<f64>,
    __comp: *mut Option<unsafe fn(f64, f64) -> bool>,
    __len: i32,
    mut __start: i32,
) {
    // left-child of __start is at 2 * __start + 1
    // right-child of __start is at 2 * __start + 2
    let mut child = __start;
    if __len < 2 || (__len - 2) / 2 < child {
        return;
    }
    child = 2i32.wrapping_mul(child).wrapping_add(1);
    if child.wrapping_add(1) < __len
        && rt::known(*__comp)(
            __first.internal_op_index_i32_const_14a2f(child).to_f64(),
            __first.internal_op_index_i32_const_14a2f(child.wrapping_add(1)).to_f64(),
        )
    {
        // right-child exists and is greater than left-child
        child = child.wrapping_add(1);
    }
    // check if we are in heap-order
    if rt::known(*__comp)(
        __first.internal_op_index_i32_const_14a2f(child).to_f64(),
        __first.internal_op_index_i32_const_14a2f(__start).to_f64(),
    ) {
        // we are, __start is larger than its largest child
        return;
    }
    let top = _IterOps__ClassicAlgPolicy::__iter_move_129::<f64>(__first.base.internal_op_add_u32_const_e0e13::<{
        SlotBase_UnalignedSlot_f64_f64_1::internal_kSlotDataSize_ae627
    }>(__start as u32))
    .to_f64();
    loop {
        // we are not in heap-order, swap the parent with its largest child
        UnalignedSlot_Reference::<f64>::op_assign_Reference_ref(
            &mut __first.internal_op_index_i32_const_14a2f(__start),
            _IterOps__ClassicAlgPolicy::__iter_move_129::<f64>(__first.base.internal_op_add_u32_const_e0e13::<{
                SlotBase_UnalignedSlot_f64_f64_1::internal_kSlotDataSize_ae627
            }>(child as u32)),
        );
        __start = child;
        if (__len - 2) / 2 < child {
            break;
        }
        // recompute the child based off of the updated parent
        child = 2i32.wrapping_mul(child).wrapping_add(1);
        if child.wrapping_add(1) < __len
            && rt::known(*__comp)(
                __first.internal_op_index_i32_const_14a2f(child).to_f64(),
                __first.internal_op_index_i32_const_14a2f(child.wrapping_add(1)).to_f64(),
            )
        {
            // right-child exists and is greater than left-child
            child = child.wrapping_add(1);
        }
        // check if we are in heap-order
        if rt::known(*__comp)(__first.internal_op_index_i32_const_14a2f(child).to_f64(), top) {
            break;
        }
    }
    UnalignedSlot_Reference::<f64>::op_assign(&mut __first.internal_op_index_i32_const_14a2f(__start), top);
}

#[inline]
pub unsafe fn __sift_down_5c7d(
    __first: UnalignedSlot<f32>,
    __comp: *mut Option<unsafe fn(f32, f32) -> bool>,
    __len: i32,
    mut __start: i32,
) {
    // left-child of __start is at 2 * __start + 1
    // right-child of __start is at 2 * __start + 2
    let mut child = __start;
    if __len < 2 || (__len - 2) / 2 < child {
        return;
    }
    child = 2i32.wrapping_mul(child).wrapping_add(1);
    if child.wrapping_add(1) < __len
        && rt::known(*__comp)(
            __first.internal_op_index_i32_const_14a2f(child).to_f32(),
            __first.internal_op_index_i32_const_14a2f(child.wrapping_add(1)).to_f32(),
        )
    {
        // right-child exists and is greater than left-child
        child = child.wrapping_add(1);
    }
    // check if we are in heap-order
    if rt::known(*__comp)(
        __first.internal_op_index_i32_const_14a2f(child).to_f32(),
        __first.internal_op_index_i32_const_14a2f(__start).to_f32(),
    ) {
        // we are, __start is larger than its largest child
        return;
    }
    let top = _IterOps__ClassicAlgPolicy::__iter_move_129::<f32>(__first.base.internal_op_add_u32_const_e0e13::<{
        SlotBase_UnalignedSlot_f32_f32_1::internal_kSlotDataSize_f0f00
    }>(__start as u32))
    .to_f32();
    loop {
        // we are not in heap-order, swap the parent with its largest child
        UnalignedSlot_Reference::<f32>::op_assign_Reference_ref(
            &mut __first.internal_op_index_i32_const_14a2f(__start),
            _IterOps__ClassicAlgPolicy::__iter_move_129::<f32>(__first.base.internal_op_add_u32_const_e0e13::<{
                SlotBase_UnalignedSlot_f32_f32_1::internal_kSlotDataSize_f0f00
            }>(child as u32)),
        );
        __start = child;
        if (__len - 2) / 2 < child {
            break;
        }
        // recompute the child based off of the updated parent
        child = 2i32.wrapping_mul(child).wrapping_add(1);
        if child.wrapping_add(1) < __len
            && rt::known(*__comp)(
                __first.internal_op_index_i32_const_14a2f(child).to_f32(),
                __first.internal_op_index_i32_const_14a2f(child.wrapping_add(1)).to_f32(),
            )
        {
            // right-child exists and is greater than left-child
            child = child.wrapping_add(1);
        }
        // check if we are in heap-order
        if rt::known(*__comp)(__first.internal_op_index_i32_const_14a2f(child).to_f32(), top) {
            break;
        }
    }
    UnalignedSlot_Reference::<f32>::op_assign(&mut __first.internal_op_index_i32_const_14a2f(__start), top);
}

#[inline]
pub unsafe fn __sift_down_1075(
    __first: UnalignedSlot<i32>,
    __comp: *mut Option<unsafe fn(i32, i32) -> bool>,
    __len: i32,
    mut __start: i32,
) {
    // left-child of __start is at 2 * __start + 1
    // right-child of __start is at 2 * __start + 2
    let mut child = __start;
    if __len < 2 || (__len - 2) / 2 < child {
        return;
    }
    child = 2i32.wrapping_mul(child).wrapping_add(1);
    if child.wrapping_add(1) < __len
        && rt::known(*__comp)(
            __first.internal_op_index_i32_const_14a2f(child).to_i32(),
            __first.internal_op_index_i32_const_14a2f(child.wrapping_add(1)).to_i32(),
        )
    {
        // right-child exists and is greater than left-child
        child = child.wrapping_add(1);
    }
    // check if we are in heap-order
    if rt::known(*__comp)(
        __first.internal_op_index_i32_const_14a2f(child).to_i32(),
        __first.internal_op_index_i32_const_14a2f(__start).to_i32(),
    ) {
        // we are, __start is larger than its largest child
        return;
    }
    let top = _IterOps__ClassicAlgPolicy::__iter_move_129::<i32>(__first.base.internal_op_add_u32_const_e0e13::<{
        SlotBase_UnalignedSlot_i32_i32_1::internal_kSlotDataSize_7e47e
    }>(__start as u32))
    .to_i32();
    loop {
        // we are not in heap-order, swap the parent with its largest child
        UnalignedSlot_Reference::<i32>::op_assign_Reference_ref(
            &mut __first.internal_op_index_i32_const_14a2f(__start),
            _IterOps__ClassicAlgPolicy::__iter_move_129::<i32>(__first.base.internal_op_add_u32_const_e0e13::<{
                SlotBase_UnalignedSlot_i32_i32_1::internal_kSlotDataSize_7e47e
            }>(child as u32)),
        );
        __start = child;
        if (__len - 2) / 2 < child {
            break;
        }
        // recompute the child based off of the updated parent
        child = 2i32.wrapping_mul(child).wrapping_add(1);
        if child.wrapping_add(1) < __len
            && rt::known(*__comp)(
                __first.internal_op_index_i32_const_14a2f(child).to_i32(),
                __first.internal_op_index_i32_const_14a2f(child.wrapping_add(1)).to_i32(),
            )
        {
            // right-child exists and is greater than left-child
            child = child.wrapping_add(1);
        }
        // check if we are in heap-order
        if rt::known(*__comp)(__first.internal_op_index_i32_const_14a2f(child).to_i32(), top) {
            break;
        }
    }
    UnalignedSlot_Reference::<i32>::op_assign(&mut __first.internal_op_index_i32_const_14a2f(__start), top);
}

#[inline]
pub unsafe fn __sift_down_bf2b(
    __first: UnalignedSlot<isize>,
    __comp: *mut Option<unsafe fn(isize, isize) -> bool>,
    __len: i32,
    mut __start: i32,
) {
    // left-child of __start is at 2 * __start + 1
    // right-child of __start is at 2 * __start + 2
    let mut child = __start;
    if __len < 2 || (__len - 2) / 2 < child {
        return;
    }
    child = 2i32.wrapping_mul(child).wrapping_add(1);
    if child.wrapping_add(1) < __len
        && rt::known(*__comp)(
            __first.internal_op_index_i32_const_14a2f(child).to_isize(),
            __first.internal_op_index_i32_const_14a2f(child.wrapping_add(1)).to_isize(),
        )
    {
        // right-child exists and is greater than left-child
        child = child.wrapping_add(1);
    }
    // check if we are in heap-order
    if rt::known(*__comp)(
        __first.internal_op_index_i32_const_14a2f(child).to_isize(),
        __first.internal_op_index_i32_const_14a2f(__start).to_isize(),
    ) {
        // we are, __start is larger than its largest child
        return;
    }
    let top = _IterOps__ClassicAlgPolicy::__iter_move_129::<isize>(__first.base.internal_op_add_u32_const_e0e13::<{
        SlotBase_UnalignedSlot_isize_isize_1::internal_kSlotDataSize_5a2a7
    }>(__start as u32))
    .to_isize();
    loop {
        // we are not in heap-order, swap the parent with its largest child
        UnalignedSlot_Reference::<isize>::op_assign_Reference_ref(
            &mut __first.internal_op_index_i32_const_14a2f(__start),
            _IterOps__ClassicAlgPolicy::__iter_move_129::<isize>(__first.base.internal_op_add_u32_const_e0e13::<{
                SlotBase_UnalignedSlot_isize_isize_1::internal_kSlotDataSize_5a2a7
            }>(child as u32)),
        );
        __start = child;
        if (__len - 2) / 2 < child {
            break;
        }
        // recompute the child based off of the updated parent
        child = 2i32.wrapping_mul(child).wrapping_add(1);
        if child.wrapping_add(1) < __len
            && rt::known(*__comp)(
                __first.internal_op_index_i32_const_14a2f(child).to_isize(),
                __first.internal_op_index_i32_const_14a2f(child.wrapping_add(1)).to_isize(),
            )
        {
            // right-child exists and is greater than left-child
            child = child.wrapping_add(1);
        }
        // check if we are in heap-order
        if rt::known(*__comp)(__first.internal_op_index_i32_const_14a2f(child).to_isize(), top) {
            break;
        }
    }
    UnalignedSlot_Reference::<isize>::op_assign(&mut __first.internal_op_index_i32_const_14a2f(__start), top);
}

#[inline]
pub unsafe fn __sift_down_9dd5(
    __first: UnalignedSlot<i16>,
    __comp: *mut Option<unsafe fn(i16, i16) -> bool>,
    __len: i32,
    mut __start: i32,
) {
    // left-child of __start is at 2 * __start + 1
    // right-child of __start is at 2 * __start + 2
    let mut child = __start;
    if __len < 2 || (__len - 2) / 2 < child {
        return;
    }
    child = 2i32.wrapping_mul(child).wrapping_add(1);
    if child.wrapping_add(1) < __len
        && rt::known(*__comp)(
            __first.internal_op_index_i32_const_14a2f(child).to_i16(),
            __first.internal_op_index_i32_const_14a2f(child.wrapping_add(1)).to_i16(),
        )
    {
        // right-child exists and is greater than left-child
        child = child.wrapping_add(1);
    }
    // check if we are in heap-order
    if rt::known(*__comp)(
        __first.internal_op_index_i32_const_14a2f(child).to_i16(),
        __first.internal_op_index_i32_const_14a2f(__start).to_i16(),
    ) {
        // we are, __start is larger than its largest child
        return;
    }
    let top = _IterOps__ClassicAlgPolicy::__iter_move_129::<i16>(__first.base.internal_op_add_u32_const_e0e13::<{
        SlotBase_UnalignedSlot_i16_i16_1::internal_kSlotDataSize_76c95
    }>(__start as u32))
    .to_i16();
    loop {
        // we are not in heap-order, swap the parent with its largest child
        UnalignedSlot_Reference::<i16>::op_assign_Reference_ref(
            &mut __first.internal_op_index_i32_const_14a2f(__start),
            _IterOps__ClassicAlgPolicy::__iter_move_129::<i16>(__first.base.internal_op_add_u32_const_e0e13::<{
                SlotBase_UnalignedSlot_i16_i16_1::internal_kSlotDataSize_76c95
            }>(child as u32)),
        );
        __start = child;
        if (__len - 2) / 2 < child {
            break;
        }
        // recompute the child based off of the updated parent
        child = 2i32.wrapping_mul(child).wrapping_add(1);
        if child.wrapping_add(1) < __len
            && rt::known(*__comp)(
                __first.internal_op_index_i32_const_14a2f(child).to_i16(),
                __first.internal_op_index_i32_const_14a2f(child.wrapping_add(1)).to_i16(),
            )
        {
            // right-child exists and is greater than left-child
            child = child.wrapping_add(1);
        }
        // check if we are in heap-order
        if rt::known(*__comp)(__first.internal_op_index_i32_const_14a2f(child).to_i16(), top) {
            break;
        }
    }
    UnalignedSlot_Reference::<i16>::op_assign(&mut __first.internal_op_index_i32_const_14a2f(__start), top);
}

#[inline]
pub unsafe fn __sift_down_464c(
    __first: UnalignedSlot<i8>,
    __comp: *mut Option<unsafe fn(i8, i8) -> bool>,
    __len: i32,
    mut __start: i32,
) {
    // left-child of __start is at 2 * __start + 1
    // right-child of __start is at 2 * __start + 2
    let mut child = __start;
    if __len < 2 || (__len - 2) / 2 < child {
        return;
    }
    child = 2i32.wrapping_mul(child).wrapping_add(1);
    if child.wrapping_add(1) < __len
        && rt::known(*__comp)(
            __first.internal_op_index_i32_const_50763(child).to_i8(),
            __first.internal_op_index_i32_const_50763(child.wrapping_add(1)).to_i8(),
        )
    {
        // right-child exists and is greater than left-child
        child = child.wrapping_add(1);
    }
    // check if we are in heap-order
    if rt::known(*__comp)(
        __first.internal_op_index_i32_const_50763(child).to_i8(),
        __first.internal_op_index_i32_const_50763(__start).to_i8(),
    ) {
        // we are, __start is larger than its largest child
        return;
    }
    let top = _IterOps__ClassicAlgPolicy::__iter_move_129::<i8>(__first.base.internal_op_add_u32_const_e0e13::<{
        SlotBase_UnalignedSlot_i8_i8_1::internal_kSlotDataSize_3de14
    }>(__start as u32))
    .to_i8();
    loop {
        // we are not in heap-order, swap the parent with its largest child
        UnalignedSlot_Reference::<i8>::op_assign_Reference_ref(
            &mut __first.internal_op_index_i32_const_50763(__start),
            _IterOps__ClassicAlgPolicy::__iter_move_129::<i8>(__first.base.internal_op_add_u32_const_e0e13::<{
                SlotBase_UnalignedSlot_i8_i8_1::internal_kSlotDataSize_3de14
            }>(child as u32)),
        );
        __start = child;
        if (__len - 2) / 2 < child {
            break;
        }
        // recompute the child based off of the updated parent
        child = 2i32.wrapping_mul(child).wrapping_add(1);
        if child.wrapping_add(1) < __len
            && rt::known(*__comp)(
                __first.internal_op_index_i32_const_50763(child).to_i8(),
                __first.internal_op_index_i32_const_50763(child.wrapping_add(1)).to_i8(),
            )
        {
            // right-child exists and is greater than left-child
            child = child.wrapping_add(1);
        }
        // check if we are in heap-order
        if rt::known(*__comp)(__first.internal_op_index_i32_const_50763(child).to_i8(), top) {
            break;
        }
    }
    UnalignedSlot_Reference::<i8>::op_assign(&mut __first.internal_op_index_i32_const_50763(__start), top);
}

#[inline]
pub unsafe fn __sift_down_d169(
    __first: UnalignedSlot<u8>,
    __comp: *mut Option<unsafe fn(u8, u8) -> bool>,
    __len: i32,
    mut __start: i32,
) {
    // left-child of __start is at 2 * __start + 1
    // right-child of __start is at 2 * __start + 2
    let mut child = __start;
    if __len < 2 || (__len - 2) / 2 < child {
        return;
    }
    child = 2i32.wrapping_mul(child).wrapping_add(1);
    if child.wrapping_add(1) < __len
        && rt::known(*__comp)(
            __first.internal_op_index_i32_const_50763(child).to_u8(),
            __first.internal_op_index_i32_const_50763(child.wrapping_add(1)).to_u8(),
        )
    {
        // right-child exists and is greater than left-child
        child = child.wrapping_add(1);
    }
    // check if we are in heap-order
    if rt::known(*__comp)(
        __first.internal_op_index_i32_const_50763(child).to_u8(),
        __first.internal_op_index_i32_const_50763(__start).to_u8(),
    ) {
        // we are, __start is larger than its largest child
        return;
    }
    let top = _IterOps__ClassicAlgPolicy::__iter_move_129::<u8>(__first.base.internal_op_add_u32_const_e0e13::<{
        SlotBase_UnalignedSlot_u8_u8_1::internal_kSlotDataSize_c4851
    }>(__start as u32))
    .to_u8();
    loop {
        // we are not in heap-order, swap the parent with its largest child
        UnalignedSlot_Reference::<u8>::op_assign_Reference_ref(
            &mut __first.internal_op_index_i32_const_50763(__start),
            _IterOps__ClassicAlgPolicy::__iter_move_129::<u8>(__first.base.internal_op_add_u32_const_e0e13::<{
                SlotBase_UnalignedSlot_u8_u8_1::internal_kSlotDataSize_c4851
            }>(child as u32)),
        );
        __start = child;
        if (__len - 2) / 2 < child {
            break;
        }
        // recompute the child based off of the updated parent
        child = 2i32.wrapping_mul(child).wrapping_add(1);
        if child.wrapping_add(1) < __len
            && rt::known(*__comp)(
                __first.internal_op_index_i32_const_50763(child).to_u8(),
                __first.internal_op_index_i32_const_50763(child.wrapping_add(1)).to_u8(),
            )
        {
            // right-child exists and is greater than left-child
            child = child.wrapping_add(1);
        }
        // check if we are in heap-order
        if rt::known(*__comp)(__first.internal_op_index_i32_const_50763(child).to_u8(), top) {
            break;
        }
    }
    UnalignedSlot_Reference::<u8>::op_assign(&mut __first.internal_op_index_i32_const_50763(__start), top);
}

#[inline]
pub unsafe fn __sift_down_94f7(
    __first: UnalignedSlot<u32>,
    __comp: *mut Option<unsafe fn(u32, u32) -> bool>,
    __len: i32,
    mut __start: i32,
) {
    // left-child of __start is at 2 * __start + 1
    // right-child of __start is at 2 * __start + 2
    let mut child = __start;
    if __len < 2 || (__len - 2) / 2 < child {
        return;
    }
    child = 2i32.wrapping_mul(child).wrapping_add(1);
    if child.wrapping_add(1) < __len
        && rt::known(*__comp)(
            __first.internal_op_index_i32_const_14a2f(child).to_u32(),
            __first.internal_op_index_i32_const_14a2f(child.wrapping_add(1)).to_u32(),
        )
    {
        // right-child exists and is greater than left-child
        child = child.wrapping_add(1);
    }
    // check if we are in heap-order
    if rt::known(*__comp)(
        __first.internal_op_index_i32_const_14a2f(child).to_u32(),
        __first.internal_op_index_i32_const_14a2f(__start).to_u32(),
    ) {
        // we are, __start is larger than its largest child
        return;
    }
    let top = _IterOps__ClassicAlgPolicy::__iter_move_129::<u32>(
        __first.base.internal_op_add_u32_const_e0e13::<{ internal_kSlotDataSize_4d82c }>(__start as u32),
    )
    .to_u32();
    loop {
        // we are not in heap-order, swap the parent with its largest child
        UnalignedSlot_Reference::<u32>::op_assign_Reference_ref(
            &mut __first.internal_op_index_i32_const_14a2f(__start),
            _IterOps__ClassicAlgPolicy::__iter_move_129::<u32>(
                __first.base.internal_op_add_u32_const_e0e13::<{ internal_kSlotDataSize_4d82c }>(child as u32),
            ),
        );
        __start = child;
        if (__len - 2) / 2 < child {
            break;
        }
        // recompute the child based off of the updated parent
        child = 2i32.wrapping_mul(child).wrapping_add(1);
        if child.wrapping_add(1) < __len
            && rt::known(*__comp)(
                __first.internal_op_index_i32_const_14a2f(child).to_u32(),
                __first.internal_op_index_i32_const_14a2f(child.wrapping_add(1)).to_u32(),
            )
        {
            // right-child exists and is greater than left-child
            child = child.wrapping_add(1);
        }
        // check if we are in heap-order
        if rt::known(*__comp)(__first.internal_op_index_i32_const_14a2f(child).to_u32(), top) {
            break;
        }
    }
    UnalignedSlot_Reference::<u32>::op_assign(&mut __first.internal_op_index_i32_const_14a2f(__start), top);
}

#[inline]
pub unsafe fn __sift_down_3804(
    __first: UnalignedSlot<usize>,
    __comp: *mut Option<unsafe fn(usize, usize) -> bool>,
    __len: i32,
    mut __start: i32,
) {
    // left-child of __start is at 2 * __start + 1
    // right-child of __start is at 2 * __start + 2
    let mut child = __start;
    if __len < 2 || (__len - 2) / 2 < child {
        return;
    }
    child = 2i32.wrapping_mul(child).wrapping_add(1);
    if child.wrapping_add(1) < __len
        && rt::known(*__comp)(
            __first.internal_op_index_i32_const_14a2f(child).to_usize(),
            __first.internal_op_index_i32_const_14a2f(child.wrapping_add(1)).to_usize(),
        )
    {
        // right-child exists and is greater than left-child
        child = child.wrapping_add(1);
    }
    // check if we are in heap-order
    if rt::known(*__comp)(
        __first.internal_op_index_i32_const_14a2f(child).to_usize(),
        __first.internal_op_index_i32_const_14a2f(__start).to_usize(),
    ) {
        // we are, __start is larger than its largest child
        return;
    }
    let top = _IterOps__ClassicAlgPolicy::__iter_move_129::<usize>(
        __first.base.internal_op_add_u32_const_e0e13::<{ internal_kSlotDataSize_e5c4a }>(__start as u32),
    )
    .to_usize();
    loop {
        // we are not in heap-order, swap the parent with its largest child
        UnalignedSlot_Reference::<usize>::op_assign_Reference_ref(
            &mut __first.internal_op_index_i32_const_14a2f(__start),
            _IterOps__ClassicAlgPolicy::__iter_move_129::<usize>(
                __first.base.internal_op_add_u32_const_e0e13::<{ internal_kSlotDataSize_e5c4a }>(child as u32),
            ),
        );
        __start = child;
        if (__len - 2) / 2 < child {
            break;
        }
        // recompute the child based off of the updated parent
        child = 2i32.wrapping_mul(child).wrapping_add(1);
        if child.wrapping_add(1) < __len
            && rt::known(*__comp)(
                __first.internal_op_index_i32_const_14a2f(child).to_usize(),
                __first.internal_op_index_i32_const_14a2f(child.wrapping_add(1)).to_usize(),
            )
        {
            // right-child exists and is greater than left-child
            child = child.wrapping_add(1);
        }
        // check if we are in heap-order
        if rt::known(*__comp)(__first.internal_op_index_i32_const_14a2f(child).to_usize(), top) {
            break;
        }
    }
    UnalignedSlot_Reference::<usize>::op_assign(&mut __first.internal_op_index_i32_const_14a2f(__start), top);
}

#[inline]
pub unsafe fn __sift_down_59f4(
    __first: *mut f64,
    __comp: *mut Option<unsafe fn(u16, u16) -> bool>,
    __len: isize,
    mut __start: isize,
) {
    // left-child of __start is at 2 * __start + 1
    // right-child of __start is at 2 * __start + 2
    let mut child = __start;
    if __len < 2 || (__len - 2) / 2 < child {
        return;
    }
    child = 2isize.wrapping_mul(child).wrapping_add(1);
    if child.wrapping_add(1) < __len
        && rt::known(*__comp)(
            rt::f64_to_u16(*__first.offset(child)),
            rt::f64_to_u16(*__first.offset(child.wrapping_add(1))),
        )
    {
        // right-child exists and is greater than left-child
        child = child.wrapping_add(1);
    }
    // check if we are in heap-order
    if rt::known(*__comp)(rt::f64_to_u16(*__first.offset(child)), rt::f64_to_u16(*__first.offset(__start))) {
        // we are, __start is larger than its largest child
        return;
    }
    let top = *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<f64>(__first.offset(__start));
    loop {
        // we are not in heap-order, swap the parent with its largest child
        *__first.offset(__start) =
            *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<f64>(__first.offset(child));
        __start = child;
        if (__len - 2) / 2 < child {
            break;
        }
        // recompute the child based off of the updated parent
        child = 2isize.wrapping_mul(child).wrapping_add(1);
        if child.wrapping_add(1) < __len
            && rt::known(*__comp)(
                rt::f64_to_u16(*__first.offset(child)),
                rt::f64_to_u16(*__first.offset(child.wrapping_add(1))),
            )
        {
            // right-child exists and is greater than left-child
            child = child.wrapping_add(1);
        }
        // check if we are in heap-order
        if rt::known(*__comp)(rt::f64_to_u16(*__first.offset(child)), rt::f64_to_u16(top)) {
            break;
        }
    }
    *__first.offset(__start) = top;
}

#[inline]
pub unsafe fn __sift_down_af0f(
    __first: *mut f32,
    __comp: *mut Option<unsafe fn(u16, u16) -> bool>,
    __len: isize,
    mut __start: isize,
) {
    // left-child of __start is at 2 * __start + 1
    // right-child of __start is at 2 * __start + 2
    let mut child = __start;
    if __len < 2 || (__len - 2) / 2 < child {
        return;
    }
    child = 2isize.wrapping_mul(child).wrapping_add(1);
    if child.wrapping_add(1) < __len
        && rt::known(*__comp)(
            rt::f32_to_u16(*__first.offset(child)),
            rt::f32_to_u16(*__first.offset(child.wrapping_add(1))),
        )
    {
        // right-child exists and is greater than left-child
        child = child.wrapping_add(1);
    }
    // check if we are in heap-order
    if rt::known(*__comp)(rt::f32_to_u16(*__first.offset(child)), rt::f32_to_u16(*__first.offset(__start))) {
        // we are, __start is larger than its largest child
        return;
    }
    let top = *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<f32>(__first.offset(__start));
    loop {
        // we are not in heap-order, swap the parent with its largest child
        *__first.offset(__start) =
            *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<f32>(__first.offset(child));
        __start = child;
        if (__len - 2) / 2 < child {
            break;
        }
        // recompute the child based off of the updated parent
        child = 2isize.wrapping_mul(child).wrapping_add(1);
        if child.wrapping_add(1) < __len
            && rt::known(*__comp)(
                rt::f32_to_u16(*__first.offset(child)),
                rt::f32_to_u16(*__first.offset(child.wrapping_add(1))),
            )
        {
            // right-child exists and is greater than left-child
            child = child.wrapping_add(1);
        }
        // check if we are in heap-order
        if rt::known(*__comp)(rt::f32_to_u16(*__first.offset(child)), rt::f32_to_u16(top)) {
            break;
        }
    }
    *__first.offset(__start) = top;
}

#[inline]
pub unsafe fn __sift_down_3361(
    __first: *mut i32,
    __comp: *mut Option<unsafe fn(u16, u16) -> bool>,
    __len: isize,
    mut __start: isize,
) {
    // left-child of __start is at 2 * __start + 1
    // right-child of __start is at 2 * __start + 2
    let mut child = __start;
    if __len < 2 || (__len - 2) / 2 < child {
        return;
    }
    child = 2isize.wrapping_mul(child).wrapping_add(1);
    if child.wrapping_add(1) < __len
        && rt::known(*__comp)(*__first.offset(child) as u16, *__first.offset(child.wrapping_add(1)) as u16)
    {
        // right-child exists and is greater than left-child
        child = child.wrapping_add(1);
    }
    // check if we are in heap-order
    if rt::known(*__comp)(*__first.offset(child) as u16, *__first.offset(__start) as u16) {
        // we are, __start is larger than its largest child
        return;
    }
    let top = *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<i32>(__first.offset(__start));
    loop {
        // we are not in heap-order, swap the parent with its largest child
        *__first.offset(__start) =
            *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<i32>(__first.offset(child));
        __start = child;
        if (__len - 2) / 2 < child {
            break;
        }
        // recompute the child based off of the updated parent
        child = 2isize.wrapping_mul(child).wrapping_add(1);
        if child.wrapping_add(1) < __len
            && rt::known(*__comp)(*__first.offset(child) as u16, *__first.offset(child.wrapping_add(1)) as u16)
        {
            // right-child exists and is greater than left-child
            child = child.wrapping_add(1);
        }
        // check if we are in heap-order
        if rt::known(*__comp)(*__first.offset(child) as u16, top as u16) {
            break;
        }
    }
    *__first.offset(__start) = top;
}

#[inline]
pub unsafe fn __sift_down_11cc(
    __first: *mut isize,
    __comp: *mut Option<unsafe fn(u16, u16) -> bool>,
    __len: isize,
    mut __start: isize,
) {
    // left-child of __start is at 2 * __start + 1
    // right-child of __start is at 2 * __start + 2
    let mut child = __start;
    if __len < 2 || (__len - 2) / 2 < child {
        return;
    }
    child = 2isize.wrapping_mul(child).wrapping_add(1);
    if child.wrapping_add(1) < __len
        && rt::known(*__comp)(*__first.offset(child) as u16, *__first.offset(child.wrapping_add(1)) as u16)
    {
        // right-child exists and is greater than left-child
        child = child.wrapping_add(1);
    }
    // check if we are in heap-order
    if rt::known(*__comp)(*__first.offset(child) as u16, *__first.offset(__start) as u16) {
        // we are, __start is larger than its largest child
        return;
    }
    let top = *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<isize>(__first.offset(__start));
    loop {
        // we are not in heap-order, swap the parent with its largest child
        *__first.offset(__start) =
            *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<isize>(__first.offset(child));
        __start = child;
        if (__len - 2) / 2 < child {
            break;
        }
        // recompute the child based off of the updated parent
        child = 2isize.wrapping_mul(child).wrapping_add(1);
        if child.wrapping_add(1) < __len
            && rt::known(*__comp)(*__first.offset(child) as u16, *__first.offset(child.wrapping_add(1)) as u16)
        {
            // right-child exists and is greater than left-child
            child = child.wrapping_add(1);
        }
        // check if we are in heap-order
        if rt::known(*__comp)(*__first.offset(child) as u16, top as u16) {
            break;
        }
    }
    *__first.offset(__start) = top;
}

#[inline]
pub unsafe fn __sift_down_343b(
    __first: *mut i16,
    __comp: *mut Option<unsafe fn(u16, u16) -> bool>,
    __len: isize,
    mut __start: isize,
) {
    // left-child of __start is at 2 * __start + 1
    // right-child of __start is at 2 * __start + 2
    let mut child = __start;
    if __len < 2 || (__len - 2) / 2 < child {
        return;
    }
    child = 2isize.wrapping_mul(child).wrapping_add(1);
    if child.wrapping_add(1) < __len
        && rt::known(*__comp)(*__first.offset(child) as u16, *__first.offset(child.wrapping_add(1)) as u16)
    {
        // right-child exists and is greater than left-child
        child = child.wrapping_add(1);
    }
    // check if we are in heap-order
    if rt::known(*__comp)(*__first.offset(child) as u16, *__first.offset(__start) as u16) {
        // we are, __start is larger than its largest child
        return;
    }
    let top = *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<i16>(__first.offset(__start));
    loop {
        // we are not in heap-order, swap the parent with its largest child
        *__first.offset(__start) =
            *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<i16>(__first.offset(child));
        __start = child;
        if (__len - 2) / 2 < child {
            break;
        }
        // recompute the child based off of the updated parent
        child = 2isize.wrapping_mul(child).wrapping_add(1);
        if child.wrapping_add(1) < __len
            && rt::known(*__comp)(*__first.offset(child) as u16, *__first.offset(child.wrapping_add(1)) as u16)
        {
            // right-child exists and is greater than left-child
            child = child.wrapping_add(1);
        }
        // check if we are in heap-order
        if rt::known(*__comp)(*__first.offset(child) as u16, top as u16) {
            break;
        }
    }
    *__first.offset(__start) = top;
}

#[inline]
pub unsafe fn __sift_down_f65e(
    __first: *mut i8,
    __comp: *mut Option<unsafe fn(u16, u16) -> bool>,
    __len: isize,
    mut __start: isize,
) {
    // left-child of __start is at 2 * __start + 1
    // right-child of __start is at 2 * __start + 2
    let mut child = __start;
    if __len < 2 || (__len - 2) / 2 < child {
        return;
    }
    child = 2isize.wrapping_mul(child).wrapping_add(1);
    if child.wrapping_add(1) < __len
        && rt::known(*__comp)(*__first.offset(child) as u16, *__first.offset(child.wrapping_add(1)) as u16)
    {
        // right-child exists and is greater than left-child
        child = child.wrapping_add(1);
    }
    // check if we are in heap-order
    if rt::known(*__comp)(*__first.offset(child) as u16, *__first.offset(__start) as u16) {
        // we are, __start is larger than its largest child
        return;
    }
    let top = *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<i8>(__first.offset(__start));
    loop {
        // we are not in heap-order, swap the parent with its largest child
        *__first.offset(__start) =
            *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<i8>(__first.offset(child));
        __start = child;
        if (__len - 2) / 2 < child {
            break;
        }
        // recompute the child based off of the updated parent
        child = 2isize.wrapping_mul(child).wrapping_add(1);
        if child.wrapping_add(1) < __len
            && rt::known(*__comp)(*__first.offset(child) as u16, *__first.offset(child.wrapping_add(1)) as u16)
        {
            // right-child exists and is greater than left-child
            child = child.wrapping_add(1);
        }
        // check if we are in heap-order
        if rt::known(*__comp)(*__first.offset(child) as u16, top as u16) {
            break;
        }
    }
    *__first.offset(__start) = top;
}

#[inline]
pub unsafe fn __sift_down_8afa(
    __first: *mut u8,
    __comp: *mut Option<unsafe fn(u16, u16) -> bool>,
    __len: isize,
    mut __start: isize,
) {
    // left-child of __start is at 2 * __start + 1
    // right-child of __start is at 2 * __start + 2
    let mut child = __start;
    if __len < 2 || (__len - 2) / 2 < child {
        return;
    }
    child = 2isize.wrapping_mul(child).wrapping_add(1);
    if child.wrapping_add(1) < __len
        && rt::known(*__comp)(*__first.offset(child) as u16, *__first.offset(child.wrapping_add(1)) as u16)
    {
        // right-child exists and is greater than left-child
        child = child.wrapping_add(1);
    }
    // check if we are in heap-order
    if rt::known(*__comp)(*__first.offset(child) as u16, *__first.offset(__start) as u16) {
        // we are, __start is larger than its largest child
        return;
    }
    let top = *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<u8>(__first.offset(__start));
    loop {
        // we are not in heap-order, swap the parent with its largest child
        *__first.offset(__start) =
            *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<u8>(__first.offset(child));
        __start = child;
        if (__len - 2) / 2 < child {
            break;
        }
        // recompute the child based off of the updated parent
        child = 2isize.wrapping_mul(child).wrapping_add(1);
        if child.wrapping_add(1) < __len
            && rt::known(*__comp)(*__first.offset(child) as u16, *__first.offset(child.wrapping_add(1)) as u16)
        {
            // right-child exists and is greater than left-child
            child = child.wrapping_add(1);
        }
        // check if we are in heap-order
        if rt::known(*__comp)(*__first.offset(child) as u16, top as u16) {
            break;
        }
    }
    *__first.offset(__start) = top;
}

#[inline]
pub unsafe fn __sift_down_f13a(
    __first: *mut u32,
    __comp: *mut Option<unsafe fn(u16, u16) -> bool>,
    __len: isize,
    mut __start: isize,
) {
    // left-child of __start is at 2 * __start + 1
    // right-child of __start is at 2 * __start + 2
    let mut child = __start;
    if __len < 2 || (__len - 2) / 2 < child {
        return;
    }
    child = 2isize.wrapping_mul(child).wrapping_add(1);
    if child.wrapping_add(1) < __len
        && rt::known(*__comp)(*__first.offset(child) as u16, *__first.offset(child.wrapping_add(1)) as u16)
    {
        // right-child exists and is greater than left-child
        child = child.wrapping_add(1);
    }
    // check if we are in heap-order
    if rt::known(*__comp)(*__first.offset(child) as u16, *__first.offset(__start) as u16) {
        // we are, __start is larger than its largest child
        return;
    }
    let top = *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<u32>(__first.offset(__start));
    loop {
        // we are not in heap-order, swap the parent with its largest child
        *__first.offset(__start) =
            *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<u32>(__first.offset(child));
        __start = child;
        if (__len - 2) / 2 < child {
            break;
        }
        // recompute the child based off of the updated parent
        child = 2isize.wrapping_mul(child).wrapping_add(1);
        if child.wrapping_add(1) < __len
            && rt::known(*__comp)(*__first.offset(child) as u16, *__first.offset(child.wrapping_add(1)) as u16)
        {
            // right-child exists and is greater than left-child
            child = child.wrapping_add(1);
        }
        // check if we are in heap-order
        if rt::known(*__comp)(*__first.offset(child) as u16, top as u16) {
            break;
        }
    }
    *__first.offset(__start) = top;
}

#[inline]
pub unsafe fn __sift_down_866c(
    __first: *mut usize,
    __comp: *mut Option<unsafe fn(u16, u16) -> bool>,
    __len: isize,
    mut __start: isize,
) {
    // left-child of __start is at 2 * __start + 1
    // right-child of __start is at 2 * __start + 2
    let mut child = __start;
    if __len < 2 || (__len - 2) / 2 < child {
        return;
    }
    child = 2isize.wrapping_mul(child).wrapping_add(1);
    if child.wrapping_add(1) < __len
        && rt::known(*__comp)(*__first.offset(child) as u16, *__first.offset(child.wrapping_add(1)) as u16)
    {
        // right-child exists and is greater than left-child
        child = child.wrapping_add(1);
    }
    // check if we are in heap-order
    if rt::known(*__comp)(*__first.offset(child) as u16, *__first.offset(__start) as u16) {
        // we are, __start is larger than its largest child
        return;
    }
    let top = *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<usize>(__first.offset(__start));
    loop {
        // we are not in heap-order, swap the parent with its largest child
        *__first.offset(__start) =
            *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<usize>(__first.offset(child));
        __start = child;
        if (__len - 2) / 2 < child {
            break;
        }
        // recompute the child based off of the updated parent
        child = 2isize.wrapping_mul(child).wrapping_add(1);
        if child.wrapping_add(1) < __len
            && rt::known(*__comp)(*__first.offset(child) as u16, *__first.offset(child.wrapping_add(1)) as u16)
        {
            // right-child exists and is greater than left-child
            child = child.wrapping_add(1);
        }
        // check if we are in heap-order
        if rt::known(*__comp)(*__first.offset(child) as u16, top as u16) {
            break;
        }
    }
    *__first.offset(__start) = top;
}

#[inline]
pub unsafe fn __sift_down_6e57(
    __first: UnalignedSlot<u16>,
    __comp: *mut Option<unsafe fn(u16, u16) -> bool>,
    __len: i32,
    mut __start: i32,
) {
    // left-child of __start is at 2 * __start + 1
    // right-child of __start is at 2 * __start + 2
    let mut child = __start;
    if __len < 2 || (__len - 2) / 2 < child {
        return;
    }
    child = 2i32.wrapping_mul(child).wrapping_add(1);
    if child.wrapping_add(1) < __len
        && rt::known(*__comp)(
            __first.internal_op_index_i32_const_14a2f(child).to_u16(),
            __first.internal_op_index_i32_const_14a2f(child.wrapping_add(1)).to_u16(),
        )
    {
        // right-child exists and is greater than left-child
        child = child.wrapping_add(1);
    }
    // check if we are in heap-order
    if rt::known(*__comp)(
        __first.internal_op_index_i32_const_14a2f(child).to_u16(),
        __first.internal_op_index_i32_const_14a2f(__start).to_u16(),
    ) {
        // we are, __start is larger than its largest child
        return;
    }
    let top = _IterOps__ClassicAlgPolicy::__iter_move_129::<u16>(__first.base.internal_op_add_u32_const_e0e13::<{
        SlotBase_UnalignedSlot_u16_u16_1::internal_kSlotDataSize_3cf2c
    }>(__start as u32))
    .to_u16();
    loop {
        // we are not in heap-order, swap the parent with its largest child
        UnalignedSlot_Reference::<u16>::op_assign_Reference_ref(
            &mut __first.internal_op_index_i32_const_14a2f(__start),
            _IterOps__ClassicAlgPolicy::__iter_move_129::<u16>(__first.base.internal_op_add_u32_const_e0e13::<{
                SlotBase_UnalignedSlot_u16_u16_1::internal_kSlotDataSize_3cf2c
            }>(child as u32)),
        );
        __start = child;
        if (__len - 2) / 2 < child {
            break;
        }
        // recompute the child based off of the updated parent
        child = 2i32.wrapping_mul(child).wrapping_add(1);
        if child.wrapping_add(1) < __len
            && rt::known(*__comp)(
                __first.internal_op_index_i32_const_14a2f(child).to_u16(),
                __first.internal_op_index_i32_const_14a2f(child.wrapping_add(1)).to_u16(),
            )
        {
            // right-child exists and is greater than left-child
            child = child.wrapping_add(1);
        }
        // check if we are in heap-order
        if rt::known(*__comp)(__first.internal_op_index_i32_const_14a2f(child).to_u16(), top) {
            break;
        }
    }
    UnalignedSlot_Reference::<u16>::op_assign(&mut __first.internal_op_index_i32_const_14a2f(__start), top);
}

#[inline]
pub unsafe fn __sift_down_7720(
    __first: *mut *const CompilationDependency,
    __comp: *mut __Cr___less_9257e,
    __len: isize,
    mut __start: isize,
) {
    // left-child of __start is at 2 * __start + 1
    // right-child of __start is at 2 * __start + 2
    let mut child = __start;
    if __len < 2 || (__len - 2) / 2 < child {
        return;
    }
    child = 2isize.wrapping_mul(child).wrapping_add(1);
    if child.wrapping_add(1) < __len
        && (*__comp).__Cr_call_T_T_const_42_094b9::<CompilationDependency>(
            *__first.offset(child),
            *__first.offset(child.wrapping_add(1)),
        )
    {
        // right-child exists and is greater than left-child
        child = child.wrapping_add(1);
    }
    // check if we are in heap-order
    if (*__comp).__Cr_call_T_T_const_42_094b9::<CompilationDependency>(*__first.offset(child), *__first.offset(__start))
    {
        // we are, __start is larger than its largest child
        return;
    }
    let top = *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<*const CompilationDependency>(
        __first.offset(__start),
    );
    loop {
        // we are not in heap-order, swap the parent with its largest child
        *__first.offset(__start) = *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<
            *const CompilationDependency,
        >(__first.offset(child));
        __start = child;
        if (__len - 2) / 2 < child {
            break;
        }
        // recompute the child based off of the updated parent
        child = 2isize.wrapping_mul(child).wrapping_add(1);
        if child.wrapping_add(1) < __len
            && (*__comp).__Cr_call_T_T_const_42_094b9::<CompilationDependency>(
                *__first.offset(child),
                *__first.offset(child.wrapping_add(1)),
            )
        {
            // right-child exists and is greater than left-child
            child = child.wrapping_add(1);
        }
        // check if we are in heap-order
        if (*__comp).__Cr_call_T_T_const_42_094b9::<CompilationDependency>(*__first.offset(child), top) {
            break;
        }
    }
    *__first.offset(__start) = top;
}

#[inline]
pub unsafe fn __sift_down_0f57(
    __first: *mut pair<usize, usize>,
    __comp: *mut __Cr___less_9257e,
    __len: isize,
    mut __start: isize,
) {
    // left-child of __start is at 2 * __start + 1
    // right-child of __start is at 2 * __start + 2
    let mut child = __start;
    if __len < 2 || (__len - 2) / 2 < child {
        return;
    }
    child = 2isize.wrapping_mul(child).wrapping_add(1);
    if child.wrapping_add(1) < __len
        && (*__comp).call_pair_usize_usize_6fa8(*__first.offset(child), *__first.offset(child.wrapping_add(1)))
    {
        // right-child exists and is greater than left-child
        child = child.wrapping_add(1);
    }
    // check if we are in heap-order
    if (*__comp).call_pair_usize_usize_6fa8(*__first.offset(child), *__first.offset(__start)) {
        // we are, __start is larger than its largest child
        return;
    }
    let mut top =
        *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<pair<usize, usize>>(__first.offset(__start));
    loop {
        // we are not in heap-order, swap the parent with its largest child
        pair::<usize, usize>::__Cr_op_assign_T_a1b69(
            __first.offset(__start),
            _IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<pair<usize, usize>>(__first.offset(child)),
        );
        __start = child;
        if (__len - 2) / 2 < child {
            break;
        }
        // recompute the child based off of the updated parent
        child = 2isize.wrapping_mul(child).wrapping_add(1);
        if child.wrapping_add(1) < __len
            && (*__comp).call_pair_usize_usize_6fa8(*__first.offset(child), *__first.offset(child.wrapping_add(1)))
        {
            // right-child exists and is greater than left-child
            child = child.wrapping_add(1);
        }
        // check if we are in heap-order
        if (*__comp).call_pair_usize_usize_6fa8(*__first.offset(child), top) {
            break;
        }
    }
    pair::<usize, usize>::__Cr_op_assign_T_a1b69(__first.offset(__start), &raw mut top);
}

#[inline]
pub unsafe fn __sift_down_f8fa(
    __first: *mut basic_string<i8>,
    __comp: *mut __Cr___less_9257e,
    __len: isize,
    mut __start: isize,
) {
    // left-child of __start is at 2 * __start + 1
    // right-child of __start is at 2 * __start + 2
    let mut child = __start;
    if __len < 2 || (__len - 2) / 2 < child {
        return;
    }
    child = 2isize.wrapping_mul(child).wrapping_add(1);
    if child.wrapping_add(1) < __len
        && (*__comp).__Cr_call_string_string_string_ref_string_ref_const_42_8f4cd(
            __first.offset(child),
            __first.offset(child.wrapping_add(1)),
        )
    {
        // right-child exists and is greater than left-child
        child = child.wrapping_add(1);
    }
    // check if we are in heap-order
    if (*__comp)
        .__Cr_call_string_string_string_ref_string_ref_const_42_8f4cd(__first.offset(child), __first.offset(__start))
    {
        // we are, __start is larger than its largest child
        return;
    }
    rt::local!(top, basic_string<i8>);
    <basic_string<i8>>::__Cr_ctor_string_ref_c350e(
        top,
        _IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<basic_string<i8>>(__first.offset(__start)),
    );
    let _top = rt::guard(top);
    loop {
        // we are not in heap-order, swap the parent with its largest child
        <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(
            __first.offset(__start),
            _IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<basic_string<i8>>(__first.offset(child)),
        );
        __start = child;
        if (__len - 2) / 2 < child {
            break;
        }
        // recompute the child based off of the updated parent
        child = 2isize.wrapping_mul(child).wrapping_add(1);
        if child.wrapping_add(1) < __len
            && (*__comp).__Cr_call_string_string_string_ref_string_ref_const_42_8f4cd(
                __first.offset(child),
                __first.offset(child.wrapping_add(1)),
            )
        {
            // right-child exists and is greater than left-child
            child = child.wrapping_add(1);
        }
        // check if we are in heap-order
        if (*__comp).__Cr_call_string_string_string_ref_string_ref_const_42_8f4cd(__first.offset(child), top) {
            break;
        }
    }
    <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(__first.offset(__start), top);
}

#[inline]
pub unsafe fn __sift_down_a69f(
    __first: *mut SharedFunctionInfoAndCount,
    __comp: *mut __Cr___less_9257e,
    __len: isize,
    mut __start: isize,
) {
    // left-child of __start is at 2 * __start + 1
    // right-child of __start is at 2 * __start + 2
    let mut child = __start;
    if __len < 2 || (__len - 2) / 2 < child {
        return;
    }
    child = 2isize.wrapping_mul(child).wrapping_add(1);
    if child.wrapping_add(1) < __len
        && (*__comp).call_2176(__first.offset(child), __first.offset(child.wrapping_add(1)))
    {
        // right-child exists and is greater than left-child
        child = child.wrapping_add(1);
    }
    // check if we are in heap-order
    if (*__comp).call_2176(__first.offset(child), __first.offset(__start)) {
        // we are, __start is larger than its largest child
        return;
    }
    let mut top = *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<SharedFunctionInfoAndCount>(
        __first.offset(__start),
    );
    loop {
        // we are not in heap-order, swap the parent with its largest child
        SharedFunctionInfoAndCount::op_assign(
            __first.offset(__start),
            _IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<SharedFunctionInfoAndCount>(
                __first.offset(child),
            ),
        );
        __start = child;
        if (__len - 2) / 2 < child {
            break;
        }
        // recompute the child based off of the updated parent
        child = 2isize.wrapping_mul(child).wrapping_add(1);
        if child.wrapping_add(1) < __len
            && (*__comp).call_2176(__first.offset(child), __first.offset(child.wrapping_add(1)))
        {
            // right-child exists and is greater than left-child
            child = child.wrapping_add(1);
        }
        // check if we are in heap-order
        if (*__comp).call_2176(__first.offset(child), &raw const top) {
            break;
        }
    }
    SharedFunctionInfoAndCount::op_assign(__first.offset(__start), &raw mut top);
}

#[inline]
pub unsafe fn __sift_down_55f6(
    __first: UnalignedSlot<f64>,
    __comp: *mut __Cr___less_9257e,
    __len: i32,
    mut __start: i32,
) {
    // left-child of __start is at 2 * __start + 1
    // right-child of __start is at 2 * __start + 2
    let mut child = __start;
    if __len < 2 || (__len - 2) / 2 < child {
        return;
    }
    child = 2i32.wrapping_mul(child).wrapping_add(1);
    if child.wrapping_add(1) < __len
        && (*__comp).__Cr_call_Reference_Reference_Reference_ref_Reference_ref_const_42_6cfd7(
            __first.internal_op_index_i32_const_14a2f(child),
            __first.internal_op_index_i32_const_14a2f(child.wrapping_add(1)),
        )
    {
        // right-child exists and is greater than left-child
        child = child.wrapping_add(1);
    }
    // check if we are in heap-order
    if (*__comp).__Cr_call_Reference_Reference_Reference_ref_Reference_ref_const_42_6cfd7(
        __first.internal_op_index_i32_const_14a2f(child),
        __first.internal_op_index_i32_const_14a2f(__start),
    ) {
        // we are, __start is larger than its largest child
        return;
    }
    let top = _IterOps__ClassicAlgPolicy::__iter_move_129::<f64>(__first.base.internal_op_add_u32_const_e0e13::<{
        SlotBase_UnalignedSlot_f64_f64_1::internal_kSlotDataSize_ae627
    }>(__start as u32))
    .to_f64();
    loop {
        // we are not in heap-order, swap the parent with its largest child
        UnalignedSlot_Reference::<f64>::op_assign_Reference_ref(
            &mut __first.internal_op_index_i32_const_14a2f(__start),
            _IterOps__ClassicAlgPolicy::__iter_move_129::<f64>(__first.base.internal_op_add_u32_const_e0e13::<{
                SlotBase_UnalignedSlot_f64_f64_1::internal_kSlotDataSize_ae627
            }>(child as u32)),
        );
        __start = child;
        if (__len - 2) / 2 < child {
            break;
        }
        // recompute the child based off of the updated parent
        child = 2i32.wrapping_mul(child).wrapping_add(1);
        if child.wrapping_add(1) < __len
            && (*__comp).__Cr_call_Reference_Reference_Reference_ref_Reference_ref_const_42_6cfd7(
                __first.internal_op_index_i32_const_14a2f(child),
                __first.internal_op_index_i32_const_14a2f(child.wrapping_add(1)),
            )
        {
            // right-child exists and is greater than left-child
            child = child.wrapping_add(1);
        }
        // check if we are in heap-order
        if (*__comp).call_Reference_f64(__first.internal_op_index_i32_const_14a2f(child), top) {
            break;
        }
    }
    UnalignedSlot_Reference::<f64>::op_assign(&mut __first.internal_op_index_i32_const_14a2f(__start), top);
}

#[inline]
pub unsafe fn __sift_down_203a(
    __first: UnalignedSlot<f32>,
    __comp: *mut __Cr___less_9257e,
    __len: i32,
    mut __start: i32,
) {
    // left-child of __start is at 2 * __start + 1
    // right-child of __start is at 2 * __start + 2
    let mut child = __start;
    if __len < 2 || (__len - 2) / 2 < child {
        return;
    }
    child = 2i32.wrapping_mul(child).wrapping_add(1);
    if child.wrapping_add(1) < __len
        && (*__comp).__Cr_call_Reference_Reference_Reference_ref_Reference_ref_const_42_91bbc(
            __first.internal_op_index_i32_const_14a2f(child),
            __first.internal_op_index_i32_const_14a2f(child.wrapping_add(1)),
        )
    {
        // right-child exists and is greater than left-child
        child = child.wrapping_add(1);
    }
    // check if we are in heap-order
    if (*__comp).__Cr_call_Reference_Reference_Reference_ref_Reference_ref_const_42_91bbc(
        __first.internal_op_index_i32_const_14a2f(child),
        __first.internal_op_index_i32_const_14a2f(__start),
    ) {
        // we are, __start is larger than its largest child
        return;
    }
    let top = _IterOps__ClassicAlgPolicy::__iter_move_129::<f32>(__first.base.internal_op_add_u32_const_e0e13::<{
        SlotBase_UnalignedSlot_f32_f32_1::internal_kSlotDataSize_f0f00
    }>(__start as u32))
    .to_f32();
    loop {
        // we are not in heap-order, swap the parent with its largest child
        UnalignedSlot_Reference::<f32>::op_assign_Reference_ref(
            &mut __first.internal_op_index_i32_const_14a2f(__start),
            _IterOps__ClassicAlgPolicy::__iter_move_129::<f32>(__first.base.internal_op_add_u32_const_e0e13::<{
                SlotBase_UnalignedSlot_f32_f32_1::internal_kSlotDataSize_f0f00
            }>(child as u32)),
        );
        __start = child;
        if (__len - 2) / 2 < child {
            break;
        }
        // recompute the child based off of the updated parent
        child = 2i32.wrapping_mul(child).wrapping_add(1);
        if child.wrapping_add(1) < __len
            && (*__comp).__Cr_call_Reference_Reference_Reference_ref_Reference_ref_const_42_91bbc(
                __first.internal_op_index_i32_const_14a2f(child),
                __first.internal_op_index_i32_const_14a2f(child.wrapping_add(1)),
            )
        {
            // right-child exists and is greater than left-child
            child = child.wrapping_add(1);
        }
        // check if we are in heap-order
        if (*__comp).call_Reference_f32(__first.internal_op_index_i32_const_14a2f(child), top) {
            break;
        }
    }
    UnalignedSlot_Reference::<f32>::op_assign(&mut __first.internal_op_index_i32_const_14a2f(__start), top);
}

#[inline]
pub unsafe fn __sift_down_8370(
    __first: UnalignedSlot<i32>,
    __comp: *mut __Cr___less_9257e,
    __len: i32,
    mut __start: i32,
) {
    // left-child of __start is at 2 * __start + 1
    // right-child of __start is at 2 * __start + 2
    let mut child = __start;
    if __len < 2 || (__len - 2) / 2 < child {
        return;
    }
    child = 2i32.wrapping_mul(child).wrapping_add(1);
    if child.wrapping_add(1) < __len
        && (*__comp).__Cr_call_Reference_Reference_Reference_ref_Reference_ref_const_42_ad3ba(
            __first.internal_op_index_i32_const_14a2f(child),
            __first.internal_op_index_i32_const_14a2f(child.wrapping_add(1)),
        )
    {
        // right-child exists and is greater than left-child
        child = child.wrapping_add(1);
    }
    // check if we are in heap-order
    if (*__comp).__Cr_call_Reference_Reference_Reference_ref_Reference_ref_const_42_ad3ba(
        __first.internal_op_index_i32_const_14a2f(child),
        __first.internal_op_index_i32_const_14a2f(__start),
    ) {
        // we are, __start is larger than its largest child
        return;
    }
    let top = _IterOps__ClassicAlgPolicy::__iter_move_129::<i32>(__first.base.internal_op_add_u32_const_e0e13::<{
        SlotBase_UnalignedSlot_i32_i32_1::internal_kSlotDataSize_7e47e
    }>(__start as u32))
    .to_i32();
    loop {
        // we are not in heap-order, swap the parent with its largest child
        UnalignedSlot_Reference::<i32>::op_assign_Reference_ref(
            &mut __first.internal_op_index_i32_const_14a2f(__start),
            _IterOps__ClassicAlgPolicy::__iter_move_129::<i32>(__first.base.internal_op_add_u32_const_e0e13::<{
                SlotBase_UnalignedSlot_i32_i32_1::internal_kSlotDataSize_7e47e
            }>(child as u32)),
        );
        __start = child;
        if (__len - 2) / 2 < child {
            break;
        }
        // recompute the child based off of the updated parent
        child = 2i32.wrapping_mul(child).wrapping_add(1);
        if child.wrapping_add(1) < __len
            && (*__comp).__Cr_call_Reference_Reference_Reference_ref_Reference_ref_const_42_ad3ba(
                __first.internal_op_index_i32_const_14a2f(child),
                __first.internal_op_index_i32_const_14a2f(child.wrapping_add(1)),
            )
        {
            // right-child exists and is greater than left-child
            child = child.wrapping_add(1);
        }
        // check if we are in heap-order
        if (*__comp).call_Reference_i32(__first.internal_op_index_i32_const_14a2f(child), top) {
            break;
        }
    }
    UnalignedSlot_Reference::<i32>::op_assign(&mut __first.internal_op_index_i32_const_14a2f(__start), top);
}

#[inline]
pub unsafe fn __sift_down_6792(
    __first: UnalignedSlot<isize>,
    __comp: *mut __Cr___less_9257e,
    __len: i32,
    mut __start: i32,
) {
    // left-child of __start is at 2 * __start + 1
    // right-child of __start is at 2 * __start + 2
    let mut child = __start;
    if __len < 2 || (__len - 2) / 2 < child {
        return;
    }
    child = 2i32.wrapping_mul(child).wrapping_add(1);
    if child.wrapping_add(1) < __len
        && (*__comp).__Cr_call_Reference_Reference_Reference_ref_Reference_ref_const_42_788b8(
            __first.internal_op_index_i32_const_14a2f(child),
            __first.internal_op_index_i32_const_14a2f(child.wrapping_add(1)),
        )
    {
        // right-child exists and is greater than left-child
        child = child.wrapping_add(1);
    }
    // check if we are in heap-order
    if (*__comp).__Cr_call_Reference_Reference_Reference_ref_Reference_ref_const_42_788b8(
        __first.internal_op_index_i32_const_14a2f(child),
        __first.internal_op_index_i32_const_14a2f(__start),
    ) {
        // we are, __start is larger than its largest child
        return;
    }
    let top = _IterOps__ClassicAlgPolicy::__iter_move_129::<isize>(__first.base.internal_op_add_u32_const_e0e13::<{
        SlotBase_UnalignedSlot_isize_isize_1::internal_kSlotDataSize_5a2a7
    }>(__start as u32))
    .to_isize();
    loop {
        // we are not in heap-order, swap the parent with its largest child
        UnalignedSlot_Reference::<isize>::op_assign_Reference_ref(
            &mut __first.internal_op_index_i32_const_14a2f(__start),
            _IterOps__ClassicAlgPolicy::__iter_move_129::<isize>(__first.base.internal_op_add_u32_const_e0e13::<{
                SlotBase_UnalignedSlot_isize_isize_1::internal_kSlotDataSize_5a2a7
            }>(child as u32)),
        );
        __start = child;
        if (__len - 2) / 2 < child {
            break;
        }
        // recompute the child based off of the updated parent
        child = 2i32.wrapping_mul(child).wrapping_add(1);
        if child.wrapping_add(1) < __len
            && (*__comp).__Cr_call_Reference_Reference_Reference_ref_Reference_ref_const_42_788b8(
                __first.internal_op_index_i32_const_14a2f(child),
                __first.internal_op_index_i32_const_14a2f(child.wrapping_add(1)),
            )
        {
            // right-child exists and is greater than left-child
            child = child.wrapping_add(1);
        }
        // check if we are in heap-order
        if (*__comp).call_Reference_isize(__first.internal_op_index_i32_const_14a2f(child), top) {
            break;
        }
    }
    UnalignedSlot_Reference::<isize>::op_assign(&mut __first.internal_op_index_i32_const_14a2f(__start), top);
}

#[inline]
pub unsafe fn __sift_down_402a(
    __first: UnalignedSlot<i16>,
    __comp: *mut __Cr___less_9257e,
    __len: i32,
    mut __start: i32,
) {
    // left-child of __start is at 2 * __start + 1
    // right-child of __start is at 2 * __start + 2
    let mut child = __start;
    if __len < 2 || (__len - 2) / 2 < child {
        return;
    }
    child = 2i32.wrapping_mul(child).wrapping_add(1);
    if child.wrapping_add(1) < __len
        && (*__comp).__Cr_call_Reference_Reference_Reference_ref_Reference_ref_const_42_b39f9(
            __first.internal_op_index_i32_const_14a2f(child),
            __first.internal_op_index_i32_const_14a2f(child.wrapping_add(1)),
        )
    {
        // right-child exists and is greater than left-child
        child = child.wrapping_add(1);
    }
    // check if we are in heap-order
    if (*__comp).__Cr_call_Reference_Reference_Reference_ref_Reference_ref_const_42_b39f9(
        __first.internal_op_index_i32_const_14a2f(child),
        __first.internal_op_index_i32_const_14a2f(__start),
    ) {
        // we are, __start is larger than its largest child
        return;
    }
    let top = _IterOps__ClassicAlgPolicy::__iter_move_129::<i16>(__first.base.internal_op_add_u32_const_e0e13::<{
        SlotBase_UnalignedSlot_i16_i16_1::internal_kSlotDataSize_76c95
    }>(__start as u32))
    .to_i16();
    loop {
        // we are not in heap-order, swap the parent with its largest child
        UnalignedSlot_Reference::<i16>::op_assign_Reference_ref(
            &mut __first.internal_op_index_i32_const_14a2f(__start),
            _IterOps__ClassicAlgPolicy::__iter_move_129::<i16>(__first.base.internal_op_add_u32_const_e0e13::<{
                SlotBase_UnalignedSlot_i16_i16_1::internal_kSlotDataSize_76c95
            }>(child as u32)),
        );
        __start = child;
        if (__len - 2) / 2 < child {
            break;
        }
        // recompute the child based off of the updated parent
        child = 2i32.wrapping_mul(child).wrapping_add(1);
        if child.wrapping_add(1) < __len
            && (*__comp).__Cr_call_Reference_Reference_Reference_ref_Reference_ref_const_42_b39f9(
                __first.internal_op_index_i32_const_14a2f(child),
                __first.internal_op_index_i32_const_14a2f(child.wrapping_add(1)),
            )
        {
            // right-child exists and is greater than left-child
            child = child.wrapping_add(1);
        }
        // check if we are in heap-order
        if (*__comp).call_Reference_i16(__first.internal_op_index_i32_const_14a2f(child), top) {
            break;
        }
    }
    UnalignedSlot_Reference::<i16>::op_assign(&mut __first.internal_op_index_i32_const_14a2f(__start), top);
}

#[inline]
pub unsafe fn __sift_down_13a6(
    __first: UnalignedSlot<i8>,
    __comp: *mut __Cr___less_9257e,
    __len: i32,
    mut __start: i32,
) {
    // left-child of __start is at 2 * __start + 1
    // right-child of __start is at 2 * __start + 2
    let mut child = __start;
    if __len < 2 || (__len - 2) / 2 < child {
        return;
    }
    child = 2i32.wrapping_mul(child).wrapping_add(1);
    if child.wrapping_add(1) < __len
        && (*__comp).__Cr_call_Reference_Reference_Reference_ref_Reference_ref_const_42_696a5(
            __first.internal_op_index_i32_const_50763(child),
            __first.internal_op_index_i32_const_50763(child.wrapping_add(1)),
        )
    {
        // right-child exists and is greater than left-child
        child = child.wrapping_add(1);
    }
    // check if we are in heap-order
    if (*__comp).__Cr_call_Reference_Reference_Reference_ref_Reference_ref_const_42_696a5(
        __first.internal_op_index_i32_const_50763(child),
        __first.internal_op_index_i32_const_50763(__start),
    ) {
        // we are, __start is larger than its largest child
        return;
    }
    let top = _IterOps__ClassicAlgPolicy::__iter_move_129::<i8>(__first.base.internal_op_add_u32_const_e0e13::<{
        SlotBase_UnalignedSlot_i8_i8_1::internal_kSlotDataSize_3de14
    }>(__start as u32))
    .to_i8();
    loop {
        // we are not in heap-order, swap the parent with its largest child
        UnalignedSlot_Reference::<i8>::op_assign_Reference_ref(
            &mut __first.internal_op_index_i32_const_50763(__start),
            _IterOps__ClassicAlgPolicy::__iter_move_129::<i8>(__first.base.internal_op_add_u32_const_e0e13::<{
                SlotBase_UnalignedSlot_i8_i8_1::internal_kSlotDataSize_3de14
            }>(child as u32)),
        );
        __start = child;
        if (__len - 2) / 2 < child {
            break;
        }
        // recompute the child based off of the updated parent
        child = 2i32.wrapping_mul(child).wrapping_add(1);
        if child.wrapping_add(1) < __len
            && (*__comp).__Cr_call_Reference_Reference_Reference_ref_Reference_ref_const_42_696a5(
                __first.internal_op_index_i32_const_50763(child),
                __first.internal_op_index_i32_const_50763(child.wrapping_add(1)),
            )
        {
            // right-child exists and is greater than left-child
            child = child.wrapping_add(1);
        }
        // check if we are in heap-order
        if (*__comp).call_Reference_i8(__first.internal_op_index_i32_const_50763(child), top) {
            break;
        }
    }
    UnalignedSlot_Reference::<i8>::op_assign(&mut __first.internal_op_index_i32_const_50763(__start), top);
}

#[inline]
pub unsafe fn __sift_down_b29b(
    __first: UnalignedSlot<u8>,
    __comp: *mut __Cr___less_9257e,
    __len: i32,
    mut __start: i32,
) {
    // left-child of __start is at 2 * __start + 1
    // right-child of __start is at 2 * __start + 2
    let mut child = __start;
    if __len < 2 || (__len - 2) / 2 < child {
        return;
    }
    child = 2i32.wrapping_mul(child).wrapping_add(1);
    if child.wrapping_add(1) < __len
        && (*__comp).__Cr_call_Reference_Reference_Reference_ref_Reference_ref_const_42_0e3a8(
            __first.internal_op_index_i32_const_50763(child),
            __first.internal_op_index_i32_const_50763(child.wrapping_add(1)),
        )
    {
        // right-child exists and is greater than left-child
        child = child.wrapping_add(1);
    }
    // check if we are in heap-order
    if (*__comp).__Cr_call_Reference_Reference_Reference_ref_Reference_ref_const_42_0e3a8(
        __first.internal_op_index_i32_const_50763(child),
        __first.internal_op_index_i32_const_50763(__start),
    ) {
        // we are, __start is larger than its largest child
        return;
    }
    let top = _IterOps__ClassicAlgPolicy::__iter_move_129::<u8>(__first.base.internal_op_add_u32_const_e0e13::<{
        SlotBase_UnalignedSlot_u8_u8_1::internal_kSlotDataSize_c4851
    }>(__start as u32))
    .to_u8();
    loop {
        // we are not in heap-order, swap the parent with its largest child
        UnalignedSlot_Reference::<u8>::op_assign_Reference_ref(
            &mut __first.internal_op_index_i32_const_50763(__start),
            _IterOps__ClassicAlgPolicy::__iter_move_129::<u8>(__first.base.internal_op_add_u32_const_e0e13::<{
                SlotBase_UnalignedSlot_u8_u8_1::internal_kSlotDataSize_c4851
            }>(child as u32)),
        );
        __start = child;
        if (__len - 2) / 2 < child {
            break;
        }
        // recompute the child based off of the updated parent
        child = 2i32.wrapping_mul(child).wrapping_add(1);
        if child.wrapping_add(1) < __len
            && (*__comp).__Cr_call_Reference_Reference_Reference_ref_Reference_ref_const_42_0e3a8(
                __first.internal_op_index_i32_const_50763(child),
                __first.internal_op_index_i32_const_50763(child.wrapping_add(1)),
            )
        {
            // right-child exists and is greater than left-child
            child = child.wrapping_add(1);
        }
        // check if we are in heap-order
        if (*__comp).call_Reference_u8(__first.internal_op_index_i32_const_50763(child), top) {
            break;
        }
    }
    UnalignedSlot_Reference::<u8>::op_assign(&mut __first.internal_op_index_i32_const_50763(__start), top);
}

#[inline]
pub unsafe fn __sift_down_5999(
    __first: UnalignedSlot<u32>,
    __comp: *mut __Cr___less_9257e,
    __len: i32,
    mut __start: i32,
) {
    // left-child of __start is at 2 * __start + 1
    // right-child of __start is at 2 * __start + 2
    let mut child = __start;
    if __len < 2 || (__len - 2) / 2 < child {
        return;
    }
    child = 2i32.wrapping_mul(child).wrapping_add(1);
    if child.wrapping_add(1) < __len
        && (*__comp).__Cr_call_Reference_Reference_Reference_ref_Reference_ref_const_42_7fa2b(
            __first.internal_op_index_i32_const_14a2f(child),
            __first.internal_op_index_i32_const_14a2f(child.wrapping_add(1)),
        )
    {
        // right-child exists and is greater than left-child
        child = child.wrapping_add(1);
    }
    // check if we are in heap-order
    if (*__comp).__Cr_call_Reference_Reference_Reference_ref_Reference_ref_const_42_7fa2b(
        __first.internal_op_index_i32_const_14a2f(child),
        __first.internal_op_index_i32_const_14a2f(__start),
    ) {
        // we are, __start is larger than its largest child
        return;
    }
    let top = _IterOps__ClassicAlgPolicy::__iter_move_129::<u32>(
        __first.base.internal_op_add_u32_const_e0e13::<{ internal_kSlotDataSize_4d82c }>(__start as u32),
    )
    .to_u32();
    loop {
        // we are not in heap-order, swap the parent with its largest child
        UnalignedSlot_Reference::<u32>::op_assign_Reference_ref(
            &mut __first.internal_op_index_i32_const_14a2f(__start),
            _IterOps__ClassicAlgPolicy::__iter_move_129::<u32>(
                __first.base.internal_op_add_u32_const_e0e13::<{ internal_kSlotDataSize_4d82c }>(child as u32),
            ),
        );
        __start = child;
        if (__len - 2) / 2 < child {
            break;
        }
        // recompute the child based off of the updated parent
        child = 2i32.wrapping_mul(child).wrapping_add(1);
        if child.wrapping_add(1) < __len
            && (*__comp).__Cr_call_Reference_Reference_Reference_ref_Reference_ref_const_42_7fa2b(
                __first.internal_op_index_i32_const_14a2f(child),
                __first.internal_op_index_i32_const_14a2f(child.wrapping_add(1)),
            )
        {
            // right-child exists and is greater than left-child
            child = child.wrapping_add(1);
        }
        // check if we are in heap-order
        if (*__comp).call_Reference_u32(__first.internal_op_index_i32_const_14a2f(child), top) {
            break;
        }
    }
    UnalignedSlot_Reference::<u32>::op_assign(&mut __first.internal_op_index_i32_const_14a2f(__start), top);
}

#[inline]
pub unsafe fn __sift_down_a177(
    __first: UnalignedSlot<usize>,
    __comp: *mut __Cr___less_9257e,
    __len: i32,
    mut __start: i32,
) {
    // left-child of __start is at 2 * __start + 1
    // right-child of __start is at 2 * __start + 2
    let mut child = __start;
    if __len < 2 || (__len - 2) / 2 < child {
        return;
    }
    child = 2i32.wrapping_mul(child).wrapping_add(1);
    if child.wrapping_add(1) < __len
        && (*__comp).__Cr_call_Reference_Reference_Reference_ref_Reference_ref_const_42_6b627(
            __first.internal_op_index_i32_const_14a2f(child),
            __first.internal_op_index_i32_const_14a2f(child.wrapping_add(1)),
        )
    {
        // right-child exists and is greater than left-child
        child = child.wrapping_add(1);
    }
    // check if we are in heap-order
    if (*__comp).__Cr_call_Reference_Reference_Reference_ref_Reference_ref_const_42_6b627(
        __first.internal_op_index_i32_const_14a2f(child),
        __first.internal_op_index_i32_const_14a2f(__start),
    ) {
        // we are, __start is larger than its largest child
        return;
    }
    let top = _IterOps__ClassicAlgPolicy::__iter_move_129::<usize>(
        __first.base.internal_op_add_u32_const_e0e13::<{ internal_kSlotDataSize_e5c4a }>(__start as u32),
    )
    .to_usize();
    loop {
        // we are not in heap-order, swap the parent with its largest child
        UnalignedSlot_Reference::<usize>::op_assign_Reference_ref(
            &mut __first.internal_op_index_i32_const_14a2f(__start),
            _IterOps__ClassicAlgPolicy::__iter_move_129::<usize>(
                __first.base.internal_op_add_u32_const_e0e13::<{ internal_kSlotDataSize_e5c4a }>(child as u32),
            ),
        );
        __start = child;
        if (__len - 2) / 2 < child {
            break;
        }
        // recompute the child based off of the updated parent
        child = 2i32.wrapping_mul(child).wrapping_add(1);
        if child.wrapping_add(1) < __len
            && (*__comp).__Cr_call_Reference_Reference_Reference_ref_Reference_ref_const_42_6b627(
                __first.internal_op_index_i32_const_14a2f(child),
                __first.internal_op_index_i32_const_14a2f(child.wrapping_add(1)),
            )
        {
            // right-child exists and is greater than left-child
            child = child.wrapping_add(1);
        }
        // check if we are in heap-order
        if (*__comp).call_Reference_usize(__first.internal_op_index_i32_const_14a2f(child), top) {
            break;
        }
    }
    UnalignedSlot_Reference::<usize>::op_assign(&mut __first.internal_op_index_i32_const_14a2f(__start), top);
}

#[inline]
pub unsafe fn __sift_down_db13(
    __first: UnalignedSlot<u16>,
    __comp: *mut __Cr___less_9257e,
    __len: i32,
    mut __start: i32,
) {
    // left-child of __start is at 2 * __start + 1
    // right-child of __start is at 2 * __start + 2
    let mut child = __start;
    if __len < 2 || (__len - 2) / 2 < child {
        return;
    }
    child = 2i32.wrapping_mul(child).wrapping_add(1);
    if child.wrapping_add(1) < __len
        && (*__comp).__Cr_call_Reference_Reference_Reference_ref_Reference_ref_const_42_548d6(
            __first.internal_op_index_i32_const_14a2f(child),
            __first.internal_op_index_i32_const_14a2f(child.wrapping_add(1)),
        )
    {
        // right-child exists and is greater than left-child
        child = child.wrapping_add(1);
    }
    // check if we are in heap-order
    if (*__comp).__Cr_call_Reference_Reference_Reference_ref_Reference_ref_const_42_548d6(
        __first.internal_op_index_i32_const_14a2f(child),
        __first.internal_op_index_i32_const_14a2f(__start),
    ) {
        // we are, __start is larger than its largest child
        return;
    }
    let top = _IterOps__ClassicAlgPolicy::__iter_move_129::<u16>(__first.base.internal_op_add_u32_const_e0e13::<{
        SlotBase_UnalignedSlot_u16_u16_1::internal_kSlotDataSize_3cf2c
    }>(__start as u32))
    .to_u16();
    loop {
        // we are not in heap-order, swap the parent with its largest child
        UnalignedSlot_Reference::<u16>::op_assign_Reference_ref(
            &mut __first.internal_op_index_i32_const_14a2f(__start),
            _IterOps__ClassicAlgPolicy::__iter_move_129::<u16>(__first.base.internal_op_add_u32_const_e0e13::<{
                SlotBase_UnalignedSlot_u16_u16_1::internal_kSlotDataSize_3cf2c
            }>(child as u32)),
        );
        __start = child;
        if (__len - 2) / 2 < child {
            break;
        }
        // recompute the child based off of the updated parent
        child = 2i32.wrapping_mul(child).wrapping_add(1);
        if child.wrapping_add(1) < __len
            && (*__comp).__Cr_call_Reference_Reference_Reference_ref_Reference_ref_const_42_548d6(
                __first.internal_op_index_i32_const_14a2f(child),
                __first.internal_op_index_i32_const_14a2f(child.wrapping_add(1)),
            )
        {
            // right-child exists and is greater than left-child
            child = child.wrapping_add(1);
        }
        // check if we are in heap-order
        if (*__comp).call_Reference_u16(__first.internal_op_index_i32_const_14a2f(child), top) {
            break;
        }
    }
    UnalignedSlot_Reference::<u16>::op_assign(&mut __first.internal_op_index_i32_const_14a2f(__start), top);
}

#[inline]
pub unsafe fn __sift_down_ba2f(
    __first: *mut *mut ObjectData,
    __comp: *mut __Cr___less_9257e,
    __len: isize,
    mut __start: isize,
) {
    // left-child of __start is at 2 * __start + 1
    // right-child of __start is at 2 * __start + 2
    let mut child = __start;
    if __len < 2 || (__len - 2) / 2 < child {
        return;
    }
    child = 2isize.wrapping_mul(child).wrapping_add(1);
    if child.wrapping_add(1) < __len
        && (*__comp)
            .__Cr_call_T_T_const_42_b2825::<ObjectData>(*__first.offset(child), *__first.offset(child.wrapping_add(1)))
    {
        // right-child exists and is greater than left-child
        child = child.wrapping_add(1);
    }
    // check if we are in heap-order
    if (*__comp).__Cr_call_T_T_const_42_b2825::<ObjectData>(*__first.offset(child), *__first.offset(__start)) {
        // we are, __start is larger than its largest child
        return;
    }
    let top = *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<*mut ObjectData>(__first.offset(__start));
    loop {
        // we are not in heap-order, swap the parent with its largest child
        *__first.offset(__start) =
            *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<*mut ObjectData>(__first.offset(child));
        __start = child;
        if (__len - 2) / 2 < child {
            break;
        }
        // recompute the child based off of the updated parent
        child = 2isize.wrapping_mul(child).wrapping_add(1);
        if child.wrapping_add(1) < __len
            && (*__comp).__Cr_call_T_T_const_42_b2825::<ObjectData>(
                *__first.offset(child),
                *__first.offset(child.wrapping_add(1)),
            )
        {
            // right-child exists and is greater than left-child
            child = child.wrapping_add(1);
        }
        // check if we are in heap-order
        if (*__comp).__Cr_call_T_T_const_42_b2825::<ObjectData>(*__first.offset(child), top) {
            break;
        }
    }
    *__first.offset(__start) = top;
}

#[inline]
pub unsafe fn __sift_down_48c6(
    __first: *mut *mut Capture,
    __comp: *mut CaptureIndexLess,
    __len: isize,
    mut __start: isize,
) {
    // left-child of __start is at 2 * __start + 1
    // right-child of __start is at 2 * __start + 2
    let mut child = __start;
    if __len < 2 || (__len - 2) / 2 < child {
        return;
    }
    child = 2isize.wrapping_mul(child).wrapping_add(1);
    if child.wrapping_add(1) < __len && (*__comp).call(*__first.offset(child), *__first.offset(child.wrapping_add(1))) {
        // right-child exists and is greater than left-child
        child = child.wrapping_add(1);
    }
    // check if we are in heap-order
    if (*__comp).call(*__first.offset(child), *__first.offset(__start)) {
        // we are, __start is larger than its largest child
        return;
    }
    let top = *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<*mut Capture>(__first.offset(__start));
    loop {
        // we are not in heap-order, swap the parent with its largest child
        *__first.offset(__start) =
            *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<*mut Capture>(__first.offset(child));
        __start = child;
        if (__len - 2) / 2 < child {
            break;
        }
        // recompute the child based off of the updated parent
        child = 2isize.wrapping_mul(child).wrapping_add(1);
        if child.wrapping_add(1) < __len
            && (*__comp).call(*__first.offset(child), *__first.offset(child.wrapping_add(1)))
        {
            // right-child exists and is greater than left-child
            child = child.wrapping_add(1);
        }
        // check if we are in heap-order
        if (*__comp).call(*__first.offset(child), top) {
            break;
        }
    }
    *__first.offset(__start) = top;
}

#[inline]
pub unsafe fn __sift_down_d003(
    __first: AtomicSlot,
    __comp: *mut EnumIndexComparator<GlobalDictionary>,
    __len: i32,
    mut __start: i32,
) {
    // left-child of __start is at 2 * __start + 1
    // right-child of __start is at 2 * __start + 2
    let mut child = __start;
    if __len < 2 || (__len - 2) / 2 < child {
        return;
    }
    child = 2i32.wrapping_mul(child).wrapping_add(1);
    if child.wrapping_add(1) < __len
        && EnumIndexComparator::<GlobalDictionary>::internal_call_u32_u32_6691e(
            __comp,
            __first.op_index(child).to_u32(),
            __first.op_index(child.wrapping_add(1)).to_u32(),
        )
    {
        // right-child exists and is greater than left-child
        child = child.wrapping_add(1);
    }
    // check if we are in heap-order
    if EnumIndexComparator::<GlobalDictionary>::internal_call_u32_u32_6691e(
        __comp,
        __first.op_index(child).to_u32(),
        __first.op_index(__start).to_u32(),
    ) {
        // we are, __start is larger than its largest child
        return;
    }
    let top = _IterOps__ClassicAlgPolicy::__iter_move_AtomicSlot_ref(
        __first.base.internal_op_add_u32_const_32ef9(__start as u32),
    )
    .to_u32();
    loop {
        // we are not in heap-order, swap the parent with its largest child
        AtomicSlot_Reference::op_assign_Reference_ref(
            &mut __first.op_index(__start),
            _IterOps__ClassicAlgPolicy::__iter_move_AtomicSlot_ref(
                __first.base.internal_op_add_u32_const_32ef9(child as u32),
            ),
        );
        __start = child;
        if (__len - 2) / 2 < child {
            break;
        }
        // recompute the child based off of the updated parent
        child = 2i32.wrapping_mul(child).wrapping_add(1);
        if child.wrapping_add(1) < __len
            && EnumIndexComparator::<GlobalDictionary>::internal_call_u32_u32_6691e(
                __comp,
                __first.op_index(child).to_u32(),
                __first.op_index(child.wrapping_add(1)).to_u32(),
            )
        {
            // right-child exists and is greater than left-child
            child = child.wrapping_add(1);
        }
        // check if we are in heap-order
        if EnumIndexComparator::<GlobalDictionary>::internal_call_u32_u32_6691e(
            __comp,
            __first.op_index(child).to_u32(),
            top,
        ) {
            break;
        }
    }
    AtomicSlot_Reference::op_assign(&mut __first.op_index(__start), top);
}

#[inline]
pub unsafe fn __sift_down_b66e(
    __first: AtomicSlot,
    __comp: *mut EnumIndexComparator<NameDictionary>,
    __len: i32,
    mut __start: i32,
) {
    // left-child of __start is at 2 * __start + 1
    // right-child of __start is at 2 * __start + 2
    let mut child = __start;
    if __len < 2 || (__len - 2) / 2 < child {
        return;
    }
    child = 2i32.wrapping_mul(child).wrapping_add(1);
    if child.wrapping_add(1) < __len
        && EnumIndexComparator::<NameDictionary>::internal_call_u32_u32_9a3f6(
            __comp,
            __first.op_index(child).to_u32(),
            __first.op_index(child.wrapping_add(1)).to_u32(),
        )
    {
        // right-child exists and is greater than left-child
        child = child.wrapping_add(1);
    }
    // check if we are in heap-order
    if EnumIndexComparator::<NameDictionary>::internal_call_u32_u32_9a3f6(
        __comp,
        __first.op_index(child).to_u32(),
        __first.op_index(__start).to_u32(),
    ) {
        // we are, __start is larger than its largest child
        return;
    }
    let top = _IterOps__ClassicAlgPolicy::__iter_move_AtomicSlot_ref(
        __first.base.internal_op_add_u32_const_32ef9(__start as u32),
    )
    .to_u32();
    loop {
        // we are not in heap-order, swap the parent with its largest child
        AtomicSlot_Reference::op_assign_Reference_ref(
            &mut __first.op_index(__start),
            _IterOps__ClassicAlgPolicy::__iter_move_AtomicSlot_ref(
                __first.base.internal_op_add_u32_const_32ef9(child as u32),
            ),
        );
        __start = child;
        if (__len - 2) / 2 < child {
            break;
        }
        // recompute the child based off of the updated parent
        child = 2i32.wrapping_mul(child).wrapping_add(1);
        if child.wrapping_add(1) < __len
            && EnumIndexComparator::<NameDictionary>::internal_call_u32_u32_9a3f6(
                __comp,
                __first.op_index(child).to_u32(),
                __first.op_index(child.wrapping_add(1)).to_u32(),
            )
        {
            // right-child exists and is greater than left-child
            child = child.wrapping_add(1);
        }
        // check if we are in heap-order
        if EnumIndexComparator::<NameDictionary>::internal_call_u32_u32_9a3f6(
            __comp,
            __first.op_index(child).to_u32(),
            top,
        ) {
            break;
        }
    }
    AtomicSlot_Reference::op_assign(&mut __first.op_index(__start), top);
}

#[inline]
pub unsafe fn __sift_down_4beb(
    __first: *mut *mut LiveRange,
    __comp: *mut LinearScanAllocator_InactiveLiveRangeOrdering,
    __len: isize,
    mut __start: isize,
) {
    // left-child of __start is at 2 * __start + 1
    // right-child of __start is at 2 * __start + 2
    let mut child = __start;
    if __len < 2 || (__len - 2) / 2 < child {
        return;
    }
    child = 2isize.wrapping_mul(child).wrapping_add(1);
    if child.wrapping_add(1) < __len && (*__comp).call(*__first.offset(child), *__first.offset(child.wrapping_add(1))) {
        // right-child exists and is greater than left-child
        child = child.wrapping_add(1);
    }
    // check if we are in heap-order
    if (*__comp).call(*__first.offset(child), *__first.offset(__start)) {
        // we are, __start is larger than its largest child
        return;
    }
    let top = *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<*mut LiveRange>(__first.offset(__start));
    loop {
        // we are not in heap-order, swap the parent with its largest child
        *__first.offset(__start) =
            *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<*mut LiveRange>(__first.offset(child));
        __start = child;
        if (__len - 2) / 2 < child {
            break;
        }
        // recompute the child based off of the updated parent
        child = 2isize.wrapping_mul(child).wrapping_add(1);
        if child.wrapping_add(1) < __len
            && (*__comp).call(*__first.offset(child), *__first.offset(child.wrapping_add(1)))
        {
            // right-child exists and is greater than left-child
            child = child.wrapping_add(1);
        }
        // check if we are in heap-order
        if (*__comp).call(*__first.offset(child), top) {
            break;
        }
    }
    *__first.offset(__start) = top;
}

#[inline]
pub unsafe fn __sift_down_5a8b(
    __first: *mut *mut TopLevelLiveRange,
    __comp: *mut LiveRangeOrdering,
    __len: isize,
    mut __start: isize,
) {
    // left-child of __start is at 2 * __start + 1
    // right-child of __start is at 2 * __start + 2
    let mut child = __start;
    if __len < 2 || (__len - 2) / 2 < child {
        return;
    }
    child = 2isize.wrapping_mul(child).wrapping_add(1);
    if child.wrapping_add(1) < __len
        && (*__comp).call(
            *__first.offset(child) as *const LiveRange,
            *__first.offset(child.wrapping_add(1)) as *const LiveRange,
        )
    {
        // right-child exists and is greater than left-child
        child = child.wrapping_add(1);
    }
    // check if we are in heap-order
    if (*__comp).call(*__first.offset(child) as *const LiveRange, *__first.offset(__start) as *const LiveRange) {
        // we are, __start is larger than its largest child
        return;
    }
    let top =
        *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<*mut TopLevelLiveRange>(__first.offset(__start));
    loop {
        // we are not in heap-order, swap the parent with its largest child
        *__first.offset(__start) =
            *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<*mut TopLevelLiveRange>(__first.offset(child));
        __start = child;
        if (__len - 2) / 2 < child {
            break;
        }
        // recompute the child based off of the updated parent
        child = 2isize.wrapping_mul(child).wrapping_add(1);
        if child.wrapping_add(1) < __len
            && (*__comp).call(
                *__first.offset(child) as *const LiveRange,
                *__first.offset(child.wrapping_add(1)) as *const LiveRange,
            )
        {
            // right-child exists and is greater than left-child
            child = child.wrapping_add(1);
        }
        // check if we are in heap-order
        if (*__comp).call(*__first.offset(child) as *const LiveRange, top as *const LiveRange) {
            break;
        }
    }
    *__first.offset(__start) = top;
}

#[inline]
pub unsafe fn __sift_down_50fb(
    __first: *mut *mut MaglevCallSiteInfo,
    __comp: *mut MaglevCallSiteInfoCompare,
    __len: isize,
    mut __start: isize,
) {
    // left-child of __start is at 2 * __start + 1
    // right-child of __start is at 2 * __start + 2
    let mut child = __start;
    if __len < 2 || (__len - 2) / 2 < child {
        return;
    }
    child = 2isize.wrapping_mul(child).wrapping_add(1);
    if child.wrapping_add(1) < __len
        && MaglevCallSiteInfoCompare::call(__comp, *__first.offset(child), *__first.offset(child.wrapping_add(1)))
    {
        // right-child exists and is greater than left-child
        child = child.wrapping_add(1);
    }
    // check if we are in heap-order
    if MaglevCallSiteInfoCompare::call(__comp, *__first.offset(child), *__first.offset(__start)) {
        // we are, __start is larger than its largest child
        return;
    }
    let top =
        *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<*mut MaglevCallSiteInfo>(__first.offset(__start));
    loop {
        // we are not in heap-order, swap the parent with its largest child
        *__first.offset(__start) =
            *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<*mut MaglevCallSiteInfo>(__first.offset(child));
        __start = child;
        if (__len - 2) / 2 < child {
            break;
        }
        // recompute the child based off of the updated parent
        child = 2isize.wrapping_mul(child).wrapping_add(1);
        if child.wrapping_add(1) < __len
            && MaglevCallSiteInfoCompare::call(__comp, *__first.offset(child), *__first.offset(child.wrapping_add(1)))
        {
            // right-child exists and is greater than left-child
            child = child.wrapping_add(1);
        }
        // check if we are in heap-order
        if MaglevCallSiteInfoCompare::call(__comp, *__first.offset(child), top) {
            break;
        }
    }
    *__first.offset(__start) = top;
}

#[inline]
pub unsafe fn __sift_down_56a5(
    __first: *mut i32,
    __comp: *mut GraphBuilder_Run_Lambda,
    __len: isize,
    mut __start: isize,
) {
    // left-child of __start is at 2 * __start + 1
    // right-child of __start is at 2 * __start + 2
    let mut child = __start;
    if __len < 2 || (__len - 2) / 2 < child {
        return;
    }
    child = 2isize.wrapping_mul(child).wrapping_add(1);
    // right-child exists and is greater than left-child
    child = child.wrapping_add(GraphBuilder_Run_Lambda::call(
        __comp,
        *__first.offset(child) as usize,
        *__first.offset(child.wrapping_add(1)) as usize,
    ) as isize);
    // check if we are in heap-order
    if GraphBuilder_Run_Lambda::call(__comp, *__first.offset(child) as usize, *__first.offset(__start) as usize) {
        // we are, __start is larger than its largest child
        return;
    }
    let top = *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<i32>(__first.offset(__start));
    loop {
        // we are not in heap-order, swap the parent with its largest child
        *__first.offset(__start) =
            *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<i32>(__first.offset(child));
        __start = child;
        if (__len - 2) / 2 < child {
            break;
        }
        // recompute the child based off of the updated parent
        child = 2isize.wrapping_mul(child).wrapping_add(1);
        child = child.wrapping_add(GraphBuilder_Run_Lambda::call(
            __comp,
            *__first.offset(child) as usize,
            *__first.offset(child.wrapping_add(1)) as usize,
        ) as isize);
        // check if we are in heap-order
        if GraphBuilder_Run_Lambda::call(__comp, *__first.offset(child) as usize, top as usize) {
            break;
        }
    }
    *__first.offset(__start) = top;
}

#[inline]
pub unsafe fn __sift_down_95c9(__first: AtomicSlot, __comp: *mut SortIndices_Lambda, __len: i32, mut __start: i32) {
    // left-child of __start is at 2 * __start + 1
    // right-child of __start is at 2 * __start + 2
    let mut child = __start;
    if __len < 2 || (__len - 2) / 2 < child {
        return;
    }
    child = 2i32.wrapping_mul(child).wrapping_add(1);
    // right-child exists and is greater than left-child
    child = child.wrapping_add(SortIndices_Lambda::call(
        __comp,
        __first.op_index(child).to_u32(),
        __first.op_index(child.wrapping_add(1)).to_u32(),
    ) as i32);
    // check if we are in heap-order
    if SortIndices_Lambda::call(__comp, __first.op_index(child).to_u32(), __first.op_index(__start).to_u32()) {
        // we are, __start is larger than its largest child
        return;
    }
    let top = _IterOps__ClassicAlgPolicy::__iter_move_AtomicSlot_ref(
        __first.base.internal_op_add_u32_const_32ef9(__start as u32),
    )
    .to_u32();
    loop {
        // we are not in heap-order, swap the parent with its largest child
        AtomicSlot_Reference::op_assign_Reference_ref(
            &mut __first.op_index(__start),
            _IterOps__ClassicAlgPolicy::__iter_move_AtomicSlot_ref(
                __first.base.internal_op_add_u32_const_32ef9(child as u32),
            ),
        );
        __start = child;
        if (__len - 2) / 2 < child {
            break;
        }
        // recompute the child based off of the updated parent
        child = 2i32.wrapping_mul(child).wrapping_add(1);
        child = child.wrapping_add(SortIndices_Lambda::call(
            __comp,
            __first.op_index(child).to_u32(),
            __first.op_index(child.wrapping_add(1)).to_u32(),
        ) as i32);
        // check if we are in heap-order
        if SortIndices_Lambda::call(__comp, __first.op_index(child).to_u32(), top) {
            break;
        }
    }
    AtomicSlot_Reference::op_assign(&mut __first.op_index(__start), top);
}

#[inline]
pub unsafe fn __sift_down_f6d3(
    __first: __wrap_iter<*mut u32>,
    __comp: *mut Serializer_OptimizeBackReferences_Lambda,
    __len: isize,
    mut __start: isize,
) {
    // left-child of __start is at 2 * __start + 1
    // right-child of __start is at 2 * __start + 2
    let mut child = __start;
    if __len < 2 || (__len - 2) / 2 < child {
        return;
    }
    child = 2isize.wrapping_mul(child).wrapping_add(1);
    // right-child exists and is greater than left-child
    child = child.wrapping_add(Serializer_OptimizeBackReferences_Lambda::call(
        __comp,
        *__first.__Cr_op_index_isize_const_5890f(child),
        *__first.__Cr_op_index_isize_const_5890f(child.wrapping_add(1)),
    ) as isize);
    // check if we are in heap-order
    if Serializer_OptimizeBackReferences_Lambda::call(
        __comp,
        *__first.__Cr_op_index_isize_const_5890f(child),
        *__first.__Cr_op_index_isize_const_5890f(__start),
    ) {
        // we are, __start is larger than its largest child
        return;
    }
    let top = *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_d367d::<u32>(
        __first.__Cr_op_add_isize_const_972f5(__start),
    );
    loop {
        // we are not in heap-order, swap the parent with its largest child
        *__first.__Cr_op_index_isize_const_5890f(__start) = *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_d367d::<
            u32,
        >(__first.__Cr_op_add_isize_const_972f5(child));
        __start = child;
        if (__len - 2) / 2 < child {
            break;
        }
        // recompute the child based off of the updated parent
        child = 2isize.wrapping_mul(child).wrapping_add(1);
        child = child.wrapping_add(Serializer_OptimizeBackReferences_Lambda::call(
            __comp,
            *__first.__Cr_op_index_isize_const_5890f(child),
            *__first.__Cr_op_index_isize_const_5890f(child.wrapping_add(1)),
        ) as isize);
        // check if we are in heap-order
        if Serializer_OptimizeBackReferences_Lambda::call(__comp, *__first.__Cr_op_index_isize_const_5890f(child), top)
        {
            break;
        }
    }
    *__first.__Cr_op_index_isize_const_5890f(__start) = top;
}

#[inline]
pub unsafe fn __sift_down_dafd(
    __first: *mut u32,
    __comp: *mut ExternalReferenceList_ctor_Lambda,
    __len: isize,
    mut __start: isize,
) {
    // left-child of __start is at 2 * __start + 1
    // right-child of __start is at 2 * __start + 2
    let mut child = __start;
    if __len < 2 || (__len - 2) / 2 < child {
        return;
    }
    child = 2isize.wrapping_mul(child).wrapping_add(1);
    // right-child exists and is greater than left-child
    child = child.wrapping_add(ExternalReferenceList_ctor_Lambda::call(
        __comp,
        *__first.offset(child),
        *__first.offset(child.wrapping_add(1)),
    ) as isize);
    // check if we are in heap-order
    if ExternalReferenceList_ctor_Lambda::call(__comp, *__first.offset(child), *__first.offset(__start)) {
        // we are, __start is larger than its largest child
        return;
    }
    let top = *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<u32>(__first.offset(__start));
    loop {
        // we are not in heap-order, swap the parent with its largest child
        *__first.offset(__start) =
            *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<u32>(__first.offset(child));
        __start = child;
        if (__len - 2) / 2 < child {
            break;
        }
        // recompute the child based off of the updated parent
        child = 2isize.wrapping_mul(child).wrapping_add(1);
        child = child.wrapping_add(ExternalReferenceList_ctor_Lambda::call(
            __comp,
            *__first.offset(child),
            *__first.offset(child.wrapping_add(1)),
        ) as isize);
        // check if we are in heap-order
        if ExternalReferenceList_ctor_Lambda::call(__comp, *__first.offset(child), top) {
            break;
        }
    }
    *__first.offset(__start) = top;
}

#[inline]
pub unsafe fn __Cr___sift_down_T_fn_ref_isize_isize_29_6a5ab<T: Copy>(
    __first: *mut T,
    __comp: *mut Option<unsafe fn(T, T) -> bool>,
    __len: isize,
    mut __start: isize,
) {
    // left-child of __start is at 2 * __start + 1
    // right-child of __start is at 2 * __start + 2
    let mut child = __start;
    if __len < 2 || (__len - 2) / 2 < child {
        return;
    }
    child = 2isize.wrapping_mul(child).wrapping_add(1);
    // right-child exists and is greater than left-child
    child =
        child.wrapping_add(rt::known(*__comp)(*__first.offset(child), *__first.offset(child.wrapping_add(1))) as isize);
    // check if we are in heap-order
    if rt::known(*__comp)(*__first.offset(child), *__first.offset(__start)) {
        // we are, __start is larger than its largest child
        return;
    }
    let top = *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<T>(__first.offset(__start));
    loop {
        // we are not in heap-order, swap the parent with its largest child
        *__first.offset(__start) =
            *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<T>(__first.offset(child));
        __start = child;
        if (__len - 2) / 2 < child {
            break;
        }
        // recompute the child based off of the updated parent
        child = 2isize.wrapping_mul(child).wrapping_add(1);
        child = child
            .wrapping_add(rt::known(*__comp)(*__first.offset(child), *__first.offset(child.wrapping_add(1))) as isize);
        // check if we are in heap-order
        if rt::known(*__comp)(*__first.offset(child), top) {
            break;
        }
    }
    *__first.offset(__start) = top;
}

#[inline]
pub unsafe fn __sift_down_751c(
    __first: UnalignedSlot<f64>,
    __comp: *mut Option<unsafe fn(f64, f64) -> bool>,
    __len: i32,
    mut __start: i32,
) {
    // left-child of __start is at 2 * __start + 1
    // right-child of __start is at 2 * __start + 2
    let mut child = __start;
    if __len < 2 || (__len - 2) / 2 < child {
        return;
    }
    child = 2i32.wrapping_mul(child).wrapping_add(1);
    // right-child exists and is greater than left-child
    child = child.wrapping_add(rt::known(*__comp)(
        __first.internal_op_index_i32_const_14a2f(child).to_f64(),
        __first.internal_op_index_i32_const_14a2f(child.wrapping_add(1)).to_f64(),
    ) as i32);
    // check if we are in heap-order
    if rt::known(*__comp)(
        __first.internal_op_index_i32_const_14a2f(child).to_f64(),
        __first.internal_op_index_i32_const_14a2f(__start).to_f64(),
    ) {
        // we are, __start is larger than its largest child
        return;
    }
    let top = _IterOps__ClassicAlgPolicy::__iter_move_129::<f64>(__first.base.internal_op_add_u32_const_e0e13::<{
        SlotBase_UnalignedSlot_f64_f64_1::internal_kSlotDataSize_ae627
    }>(__start as u32))
    .to_f64();
    loop {
        // we are not in heap-order, swap the parent with its largest child
        UnalignedSlot_Reference::<f64>::op_assign_Reference_ref(
            &mut __first.internal_op_index_i32_const_14a2f(__start),
            _IterOps__ClassicAlgPolicy::__iter_move_129::<f64>(__first.base.internal_op_add_u32_const_e0e13::<{
                SlotBase_UnalignedSlot_f64_f64_1::internal_kSlotDataSize_ae627
            }>(child as u32)),
        );
        __start = child;
        if (__len - 2) / 2 < child {
            break;
        }
        // recompute the child based off of the updated parent
        child = 2i32.wrapping_mul(child).wrapping_add(1);
        child = child.wrapping_add(rt::known(*__comp)(
            __first.internal_op_index_i32_const_14a2f(child).to_f64(),
            __first.internal_op_index_i32_const_14a2f(child.wrapping_add(1)).to_f64(),
        ) as i32);
        // check if we are in heap-order
        if rt::known(*__comp)(__first.internal_op_index_i32_const_14a2f(child).to_f64(), top) {
            break;
        }
    }
    UnalignedSlot_Reference::<f64>::op_assign(&mut __first.internal_op_index_i32_const_14a2f(__start), top);
}

#[inline]
pub unsafe fn __sift_down_5512(
    __first: UnalignedSlot<f32>,
    __comp: *mut Option<unsafe fn(f32, f32) -> bool>,
    __len: i32,
    mut __start: i32,
) {
    // left-child of __start is at 2 * __start + 1
    // right-child of __start is at 2 * __start + 2
    let mut child = __start;
    if __len < 2 || (__len - 2) / 2 < child {
        return;
    }
    child = 2i32.wrapping_mul(child).wrapping_add(1);
    // right-child exists and is greater than left-child
    child = child.wrapping_add(rt::known(*__comp)(
        __first.internal_op_index_i32_const_14a2f(child).to_f32(),
        __first.internal_op_index_i32_const_14a2f(child.wrapping_add(1)).to_f32(),
    ) as i32);
    // check if we are in heap-order
    if rt::known(*__comp)(
        __first.internal_op_index_i32_const_14a2f(child).to_f32(),
        __first.internal_op_index_i32_const_14a2f(__start).to_f32(),
    ) {
        // we are, __start is larger than its largest child
        return;
    }
    let top = _IterOps__ClassicAlgPolicy::__iter_move_129::<f32>(__first.base.internal_op_add_u32_const_e0e13::<{
        SlotBase_UnalignedSlot_f32_f32_1::internal_kSlotDataSize_f0f00
    }>(__start as u32))
    .to_f32();
    loop {
        // we are not in heap-order, swap the parent with its largest child
        UnalignedSlot_Reference::<f32>::op_assign_Reference_ref(
            &mut __first.internal_op_index_i32_const_14a2f(__start),
            _IterOps__ClassicAlgPolicy::__iter_move_129::<f32>(__first.base.internal_op_add_u32_const_e0e13::<{
                SlotBase_UnalignedSlot_f32_f32_1::internal_kSlotDataSize_f0f00
            }>(child as u32)),
        );
        __start = child;
        if (__len - 2) / 2 < child {
            break;
        }
        // recompute the child based off of the updated parent
        child = 2i32.wrapping_mul(child).wrapping_add(1);
        child = child.wrapping_add(rt::known(*__comp)(
            __first.internal_op_index_i32_const_14a2f(child).to_f32(),
            __first.internal_op_index_i32_const_14a2f(child.wrapping_add(1)).to_f32(),
        ) as i32);
        // check if we are in heap-order
        if rt::known(*__comp)(__first.internal_op_index_i32_const_14a2f(child).to_f32(), top) {
            break;
        }
    }
    UnalignedSlot_Reference::<f32>::op_assign(&mut __first.internal_op_index_i32_const_14a2f(__start), top);
}

#[inline]
pub unsafe fn __sift_down_561d(
    __first: UnalignedSlot<i32>,
    __comp: *mut Option<unsafe fn(i32, i32) -> bool>,
    __len: i32,
    mut __start: i32,
) {
    // left-child of __start is at 2 * __start + 1
    // right-child of __start is at 2 * __start + 2
    let mut child = __start;
    if __len < 2 || (__len - 2) / 2 < child {
        return;
    }
    child = 2i32.wrapping_mul(child).wrapping_add(1);
    // right-child exists and is greater than left-child
    child = child.wrapping_add(rt::known(*__comp)(
        __first.internal_op_index_i32_const_14a2f(child).to_i32(),
        __first.internal_op_index_i32_const_14a2f(child.wrapping_add(1)).to_i32(),
    ) as i32);
    // check if we are in heap-order
    if rt::known(*__comp)(
        __first.internal_op_index_i32_const_14a2f(child).to_i32(),
        __first.internal_op_index_i32_const_14a2f(__start).to_i32(),
    ) {
        // we are, __start is larger than its largest child
        return;
    }
    let top = _IterOps__ClassicAlgPolicy::__iter_move_129::<i32>(__first.base.internal_op_add_u32_const_e0e13::<{
        SlotBase_UnalignedSlot_i32_i32_1::internal_kSlotDataSize_7e47e
    }>(__start as u32))
    .to_i32();
    loop {
        // we are not in heap-order, swap the parent with its largest child
        UnalignedSlot_Reference::<i32>::op_assign_Reference_ref(
            &mut __first.internal_op_index_i32_const_14a2f(__start),
            _IterOps__ClassicAlgPolicy::__iter_move_129::<i32>(__first.base.internal_op_add_u32_const_e0e13::<{
                SlotBase_UnalignedSlot_i32_i32_1::internal_kSlotDataSize_7e47e
            }>(child as u32)),
        );
        __start = child;
        if (__len - 2) / 2 < child {
            break;
        }
        // recompute the child based off of the updated parent
        child = 2i32.wrapping_mul(child).wrapping_add(1);
        child = child.wrapping_add(rt::known(*__comp)(
            __first.internal_op_index_i32_const_14a2f(child).to_i32(),
            __first.internal_op_index_i32_const_14a2f(child.wrapping_add(1)).to_i32(),
        ) as i32);
        // check if we are in heap-order
        if rt::known(*__comp)(__first.internal_op_index_i32_const_14a2f(child).to_i32(), top) {
            break;
        }
    }
    UnalignedSlot_Reference::<i32>::op_assign(&mut __first.internal_op_index_i32_const_14a2f(__start), top);
}

#[inline]
pub unsafe fn __sift_down_80f3(
    __first: UnalignedSlot<isize>,
    __comp: *mut Option<unsafe fn(isize, isize) -> bool>,
    __len: i32,
    mut __start: i32,
) {
    // left-child of __start is at 2 * __start + 1
    // right-child of __start is at 2 * __start + 2
    let mut child = __start;
    if __len < 2 || (__len - 2) / 2 < child {
        return;
    }
    child = 2i32.wrapping_mul(child).wrapping_add(1);
    // right-child exists and is greater than left-child
    child = child.wrapping_add(rt::known(*__comp)(
        __first.internal_op_index_i32_const_14a2f(child).to_isize(),
        __first.internal_op_index_i32_const_14a2f(child.wrapping_add(1)).to_isize(),
    ) as i32);
    // check if we are in heap-order
    if rt::known(*__comp)(
        __first.internal_op_index_i32_const_14a2f(child).to_isize(),
        __first.internal_op_index_i32_const_14a2f(__start).to_isize(),
    ) {
        // we are, __start is larger than its largest child
        return;
    }
    let top = _IterOps__ClassicAlgPolicy::__iter_move_129::<isize>(__first.base.internal_op_add_u32_const_e0e13::<{
        SlotBase_UnalignedSlot_isize_isize_1::internal_kSlotDataSize_5a2a7
    }>(__start as u32))
    .to_isize();
    loop {
        // we are not in heap-order, swap the parent with its largest child
        UnalignedSlot_Reference::<isize>::op_assign_Reference_ref(
            &mut __first.internal_op_index_i32_const_14a2f(__start),
            _IterOps__ClassicAlgPolicy::__iter_move_129::<isize>(__first.base.internal_op_add_u32_const_e0e13::<{
                SlotBase_UnalignedSlot_isize_isize_1::internal_kSlotDataSize_5a2a7
            }>(child as u32)),
        );
        __start = child;
        if (__len - 2) / 2 < child {
            break;
        }
        // recompute the child based off of the updated parent
        child = 2i32.wrapping_mul(child).wrapping_add(1);
        child = child.wrapping_add(rt::known(*__comp)(
            __first.internal_op_index_i32_const_14a2f(child).to_isize(),
            __first.internal_op_index_i32_const_14a2f(child.wrapping_add(1)).to_isize(),
        ) as i32);
        // check if we are in heap-order
        if rt::known(*__comp)(__first.internal_op_index_i32_const_14a2f(child).to_isize(), top) {
            break;
        }
    }
    UnalignedSlot_Reference::<isize>::op_assign(&mut __first.internal_op_index_i32_const_14a2f(__start), top);
}

#[inline]
pub unsafe fn __sift_down_62d5(
    __first: UnalignedSlot<i16>,
    __comp: *mut Option<unsafe fn(i16, i16) -> bool>,
    __len: i32,
    mut __start: i32,
) {
    // left-child of __start is at 2 * __start + 1
    // right-child of __start is at 2 * __start + 2
    let mut child = __start;
    if __len < 2 || (__len - 2) / 2 < child {
        return;
    }
    child = 2i32.wrapping_mul(child).wrapping_add(1);
    // right-child exists and is greater than left-child
    child = child.wrapping_add(rt::known(*__comp)(
        __first.internal_op_index_i32_const_14a2f(child).to_i16(),
        __first.internal_op_index_i32_const_14a2f(child.wrapping_add(1)).to_i16(),
    ) as i32);
    // check if we are in heap-order
    if rt::known(*__comp)(
        __first.internal_op_index_i32_const_14a2f(child).to_i16(),
        __first.internal_op_index_i32_const_14a2f(__start).to_i16(),
    ) {
        // we are, __start is larger than its largest child
        return;
    }
    let top = _IterOps__ClassicAlgPolicy::__iter_move_129::<i16>(__first.base.internal_op_add_u32_const_e0e13::<{
        SlotBase_UnalignedSlot_i16_i16_1::internal_kSlotDataSize_76c95
    }>(__start as u32))
    .to_i16();
    loop {
        // we are not in heap-order, swap the parent with its largest child
        UnalignedSlot_Reference::<i16>::op_assign_Reference_ref(
            &mut __first.internal_op_index_i32_const_14a2f(__start),
            _IterOps__ClassicAlgPolicy::__iter_move_129::<i16>(__first.base.internal_op_add_u32_const_e0e13::<{
                SlotBase_UnalignedSlot_i16_i16_1::internal_kSlotDataSize_76c95
            }>(child as u32)),
        );
        __start = child;
        if (__len - 2) / 2 < child {
            break;
        }
        // recompute the child based off of the updated parent
        child = 2i32.wrapping_mul(child).wrapping_add(1);
        child = child.wrapping_add(rt::known(*__comp)(
            __first.internal_op_index_i32_const_14a2f(child).to_i16(),
            __first.internal_op_index_i32_const_14a2f(child.wrapping_add(1)).to_i16(),
        ) as i32);
        // check if we are in heap-order
        if rt::known(*__comp)(__first.internal_op_index_i32_const_14a2f(child).to_i16(), top) {
            break;
        }
    }
    UnalignedSlot_Reference::<i16>::op_assign(&mut __first.internal_op_index_i32_const_14a2f(__start), top);
}

#[inline]
pub unsafe fn __sift_down_ca33(
    __first: UnalignedSlot<i8>,
    __comp: *mut Option<unsafe fn(i8, i8) -> bool>,
    __len: i32,
    mut __start: i32,
) {
    // left-child of __start is at 2 * __start + 1
    // right-child of __start is at 2 * __start + 2
    let mut child = __start;
    if __len < 2 || (__len - 2) / 2 < child {
        return;
    }
    child = 2i32.wrapping_mul(child).wrapping_add(1);
    // right-child exists and is greater than left-child
    child = child.wrapping_add(rt::known(*__comp)(
        __first.internal_op_index_i32_const_50763(child).to_i8(),
        __first.internal_op_index_i32_const_50763(child.wrapping_add(1)).to_i8(),
    ) as i32);
    // check if we are in heap-order
    if rt::known(*__comp)(
        __first.internal_op_index_i32_const_50763(child).to_i8(),
        __first.internal_op_index_i32_const_50763(__start).to_i8(),
    ) {
        // we are, __start is larger than its largest child
        return;
    }
    let top = _IterOps__ClassicAlgPolicy::__iter_move_129::<i8>(__first.base.internal_op_add_u32_const_e0e13::<{
        SlotBase_UnalignedSlot_i8_i8_1::internal_kSlotDataSize_3de14
    }>(__start as u32))
    .to_i8();
    loop {
        // we are not in heap-order, swap the parent with its largest child
        UnalignedSlot_Reference::<i8>::op_assign_Reference_ref(
            &mut __first.internal_op_index_i32_const_50763(__start),
            _IterOps__ClassicAlgPolicy::__iter_move_129::<i8>(__first.base.internal_op_add_u32_const_e0e13::<{
                SlotBase_UnalignedSlot_i8_i8_1::internal_kSlotDataSize_3de14
            }>(child as u32)),
        );
        __start = child;
        if (__len - 2) / 2 < child {
            break;
        }
        // recompute the child based off of the updated parent
        child = 2i32.wrapping_mul(child).wrapping_add(1);
        child = child.wrapping_add(rt::known(*__comp)(
            __first.internal_op_index_i32_const_50763(child).to_i8(),
            __first.internal_op_index_i32_const_50763(child.wrapping_add(1)).to_i8(),
        ) as i32);
        // check if we are in heap-order
        if rt::known(*__comp)(__first.internal_op_index_i32_const_50763(child).to_i8(), top) {
            break;
        }
    }
    UnalignedSlot_Reference::<i8>::op_assign(&mut __first.internal_op_index_i32_const_50763(__start), top);
}

#[inline]
pub unsafe fn __sift_down_c293(
    __first: UnalignedSlot<u8>,
    __comp: *mut Option<unsafe fn(u8, u8) -> bool>,
    __len: i32,
    mut __start: i32,
) {
    // left-child of __start is at 2 * __start + 1
    // right-child of __start is at 2 * __start + 2
    let mut child = __start;
    if __len < 2 || (__len - 2) / 2 < child {
        return;
    }
    child = 2i32.wrapping_mul(child).wrapping_add(1);
    // right-child exists and is greater than left-child
    child = child.wrapping_add(rt::known(*__comp)(
        __first.internal_op_index_i32_const_50763(child).to_u8(),
        __first.internal_op_index_i32_const_50763(child.wrapping_add(1)).to_u8(),
    ) as i32);
    // check if we are in heap-order
    if rt::known(*__comp)(
        __first.internal_op_index_i32_const_50763(child).to_u8(),
        __first.internal_op_index_i32_const_50763(__start).to_u8(),
    ) {
        // we are, __start is larger than its largest child
        return;
    }
    let top = _IterOps__ClassicAlgPolicy::__iter_move_129::<u8>(__first.base.internal_op_add_u32_const_e0e13::<{
        SlotBase_UnalignedSlot_u8_u8_1::internal_kSlotDataSize_c4851
    }>(__start as u32))
    .to_u8();
    loop {
        // we are not in heap-order, swap the parent with its largest child
        UnalignedSlot_Reference::<u8>::op_assign_Reference_ref(
            &mut __first.internal_op_index_i32_const_50763(__start),
            _IterOps__ClassicAlgPolicy::__iter_move_129::<u8>(__first.base.internal_op_add_u32_const_e0e13::<{
                SlotBase_UnalignedSlot_u8_u8_1::internal_kSlotDataSize_c4851
            }>(child as u32)),
        );
        __start = child;
        if (__len - 2) / 2 < child {
            break;
        }
        // recompute the child based off of the updated parent
        child = 2i32.wrapping_mul(child).wrapping_add(1);
        child = child.wrapping_add(rt::known(*__comp)(
            __first.internal_op_index_i32_const_50763(child).to_u8(),
            __first.internal_op_index_i32_const_50763(child.wrapping_add(1)).to_u8(),
        ) as i32);
        // check if we are in heap-order
        if rt::known(*__comp)(__first.internal_op_index_i32_const_50763(child).to_u8(), top) {
            break;
        }
    }
    UnalignedSlot_Reference::<u8>::op_assign(&mut __first.internal_op_index_i32_const_50763(__start), top);
}

#[inline]
pub unsafe fn __sift_down_36bd(
    __first: UnalignedSlot<u32>,
    __comp: *mut Option<unsafe fn(u32, u32) -> bool>,
    __len: i32,
    mut __start: i32,
) {
    // left-child of __start is at 2 * __start + 1
    // right-child of __start is at 2 * __start + 2
    let mut child = __start;
    if __len < 2 || (__len - 2) / 2 < child {
        return;
    }
    child = 2i32.wrapping_mul(child).wrapping_add(1);
    // right-child exists and is greater than left-child
    child = child.wrapping_add(rt::known(*__comp)(
        __first.internal_op_index_i32_const_14a2f(child).to_u32(),
        __first.internal_op_index_i32_const_14a2f(child.wrapping_add(1)).to_u32(),
    ) as i32);
    // check if we are in heap-order
    if rt::known(*__comp)(
        __first.internal_op_index_i32_const_14a2f(child).to_u32(),
        __first.internal_op_index_i32_const_14a2f(__start).to_u32(),
    ) {
        // we are, __start is larger than its largest child
        return;
    }
    let top = _IterOps__ClassicAlgPolicy::__iter_move_129::<u32>(
        __first.base.internal_op_add_u32_const_e0e13::<{ internal_kSlotDataSize_4d82c }>(__start as u32),
    )
    .to_u32();
    loop {
        // we are not in heap-order, swap the parent with its largest child
        UnalignedSlot_Reference::<u32>::op_assign_Reference_ref(
            &mut __first.internal_op_index_i32_const_14a2f(__start),
            _IterOps__ClassicAlgPolicy::__iter_move_129::<u32>(
                __first.base.internal_op_add_u32_const_e0e13::<{ internal_kSlotDataSize_4d82c }>(child as u32),
            ),
        );
        __start = child;
        if (__len - 2) / 2 < child {
            break;
        }
        // recompute the child based off of the updated parent
        child = 2i32.wrapping_mul(child).wrapping_add(1);
        child = child.wrapping_add(rt::known(*__comp)(
            __first.internal_op_index_i32_const_14a2f(child).to_u32(),
            __first.internal_op_index_i32_const_14a2f(child.wrapping_add(1)).to_u32(),
        ) as i32);
        // check if we are in heap-order
        if rt::known(*__comp)(__first.internal_op_index_i32_const_14a2f(child).to_u32(), top) {
            break;
        }
    }
    UnalignedSlot_Reference::<u32>::op_assign(&mut __first.internal_op_index_i32_const_14a2f(__start), top);
}

#[inline]
pub unsafe fn __sift_down_b673(
    __first: UnalignedSlot<usize>,
    __comp: *mut Option<unsafe fn(usize, usize) -> bool>,
    __len: i32,
    mut __start: i32,
) {
    // left-child of __start is at 2 * __start + 1
    // right-child of __start is at 2 * __start + 2
    let mut child = __start;
    if __len < 2 || (__len - 2) / 2 < child {
        return;
    }
    child = 2i32.wrapping_mul(child).wrapping_add(1);
    // right-child exists and is greater than left-child
    child = child.wrapping_add(rt::known(*__comp)(
        __first.internal_op_index_i32_const_14a2f(child).to_usize(),
        __first.internal_op_index_i32_const_14a2f(child.wrapping_add(1)).to_usize(),
    ) as i32);
    // check if we are in heap-order
    if rt::known(*__comp)(
        __first.internal_op_index_i32_const_14a2f(child).to_usize(),
        __first.internal_op_index_i32_const_14a2f(__start).to_usize(),
    ) {
        // we are, __start is larger than its largest child
        return;
    }
    let top = _IterOps__ClassicAlgPolicy::__iter_move_129::<usize>(
        __first.base.internal_op_add_u32_const_e0e13::<{ internal_kSlotDataSize_e5c4a }>(__start as u32),
    )
    .to_usize();
    loop {
        // we are not in heap-order, swap the parent with its largest child
        UnalignedSlot_Reference::<usize>::op_assign_Reference_ref(
            &mut __first.internal_op_index_i32_const_14a2f(__start),
            _IterOps__ClassicAlgPolicy::__iter_move_129::<usize>(
                __first.base.internal_op_add_u32_const_e0e13::<{ internal_kSlotDataSize_e5c4a }>(child as u32),
            ),
        );
        __start = child;
        if (__len - 2) / 2 < child {
            break;
        }
        // recompute the child based off of the updated parent
        child = 2i32.wrapping_mul(child).wrapping_add(1);
        child = child.wrapping_add(rt::known(*__comp)(
            __first.internal_op_index_i32_const_14a2f(child).to_usize(),
            __first.internal_op_index_i32_const_14a2f(child.wrapping_add(1)).to_usize(),
        ) as i32);
        // check if we are in heap-order
        if rt::known(*__comp)(__first.internal_op_index_i32_const_14a2f(child).to_usize(), top) {
            break;
        }
    }
    UnalignedSlot_Reference::<usize>::op_assign(&mut __first.internal_op_index_i32_const_14a2f(__start), top);
}

#[inline]
pub unsafe fn __sift_down_6057(
    __first: *mut f64,
    __comp: *mut Option<unsafe fn(u16, u16) -> bool>,
    __len: isize,
    mut __start: isize,
) {
    // left-child of __start is at 2 * __start + 1
    // right-child of __start is at 2 * __start + 2
    let mut child = __start;
    if __len < 2 || (__len - 2) / 2 < child {
        return;
    }
    child = 2isize.wrapping_mul(child).wrapping_add(1);
    // right-child exists and is greater than left-child
    child = child.wrapping_add(rt::known(*__comp)(
        rt::f64_to_u16(*__first.offset(child)),
        rt::f64_to_u16(*__first.offset(child.wrapping_add(1))),
    ) as isize);
    // check if we are in heap-order
    if rt::known(*__comp)(rt::f64_to_u16(*__first.offset(child)), rt::f64_to_u16(*__first.offset(__start))) {
        // we are, __start is larger than its largest child
        return;
    }
    let top = *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<f64>(__first.offset(__start));
    loop {
        // we are not in heap-order, swap the parent with its largest child
        *__first.offset(__start) =
            *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<f64>(__first.offset(child));
        __start = child;
        if (__len - 2) / 2 < child {
            break;
        }
        // recompute the child based off of the updated parent
        child = 2isize.wrapping_mul(child).wrapping_add(1);
        child = child.wrapping_add(rt::known(*__comp)(
            rt::f64_to_u16(*__first.offset(child)),
            rt::f64_to_u16(*__first.offset(child.wrapping_add(1))),
        ) as isize);
        // check if we are in heap-order
        if rt::known(*__comp)(rt::f64_to_u16(*__first.offset(child)), rt::f64_to_u16(top)) {
            break;
        }
    }
    *__first.offset(__start) = top;
}

#[inline]
pub unsafe fn __sift_down_1c40(
    __first: *mut f32,
    __comp: *mut Option<unsafe fn(u16, u16) -> bool>,
    __len: isize,
    mut __start: isize,
) {
    // left-child of __start is at 2 * __start + 1
    // right-child of __start is at 2 * __start + 2
    let mut child = __start;
    if __len < 2 || (__len - 2) / 2 < child {
        return;
    }
    child = 2isize.wrapping_mul(child).wrapping_add(1);
    // right-child exists and is greater than left-child
    child = child.wrapping_add(rt::known(*__comp)(
        rt::f32_to_u16(*__first.offset(child)),
        rt::f32_to_u16(*__first.offset(child.wrapping_add(1))),
    ) as isize);
    // check if we are in heap-order
    if rt::known(*__comp)(rt::f32_to_u16(*__first.offset(child)), rt::f32_to_u16(*__first.offset(__start))) {
        // we are, __start is larger than its largest child
        return;
    }
    let top = *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<f32>(__first.offset(__start));
    loop {
        // we are not in heap-order, swap the parent with its largest child
        *__first.offset(__start) =
            *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<f32>(__first.offset(child));
        __start = child;
        if (__len - 2) / 2 < child {
            break;
        }
        // recompute the child based off of the updated parent
        child = 2isize.wrapping_mul(child).wrapping_add(1);
        child = child.wrapping_add(rt::known(*__comp)(
            rt::f32_to_u16(*__first.offset(child)),
            rt::f32_to_u16(*__first.offset(child.wrapping_add(1))),
        ) as isize);
        // check if we are in heap-order
        if rt::known(*__comp)(rt::f32_to_u16(*__first.offset(child)), rt::f32_to_u16(top)) {
            break;
        }
    }
    *__first.offset(__start) = top;
}

#[inline]
pub unsafe fn __sift_down_8d11(
    __first: *mut i32,
    __comp: *mut Option<unsafe fn(u16, u16) -> bool>,
    __len: isize,
    mut __start: isize,
) {
    // left-child of __start is at 2 * __start + 1
    // right-child of __start is at 2 * __start + 2
    let mut child = __start;
    if __len < 2 || (__len - 2) / 2 < child {
        return;
    }
    child = 2isize.wrapping_mul(child).wrapping_add(1);
    // right-child exists and is greater than left-child
    child = child
        .wrapping_add(
            rt::known(*__comp)(*__first.offset(child) as u16, *__first.offset(child.wrapping_add(1)) as u16) as isize
        );
    // check if we are in heap-order
    if rt::known(*__comp)(*__first.offset(child) as u16, *__first.offset(__start) as u16) {
        // we are, __start is larger than its largest child
        return;
    }
    let top = *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<i32>(__first.offset(__start));
    loop {
        // we are not in heap-order, swap the parent with its largest child
        *__first.offset(__start) =
            *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<i32>(__first.offset(child));
        __start = child;
        if (__len - 2) / 2 < child {
            break;
        }
        // recompute the child based off of the updated parent
        child = 2isize.wrapping_mul(child).wrapping_add(1);
        child = child.wrapping_add(rt::known(*__comp)(
            *__first.offset(child) as u16,
            *__first.offset(child.wrapping_add(1)) as u16,
        ) as isize);
        // check if we are in heap-order
        if rt::known(*__comp)(*__first.offset(child) as u16, top as u16) {
            break;
        }
    }
    *__first.offset(__start) = top;
}

#[inline]
pub unsafe fn __sift_down_d319(
    __first: *mut isize,
    __comp: *mut Option<unsafe fn(u16, u16) -> bool>,
    __len: isize,
    mut __start: isize,
) {
    // left-child of __start is at 2 * __start + 1
    // right-child of __start is at 2 * __start + 2
    let mut child = __start;
    if __len < 2 || (__len - 2) / 2 < child {
        return;
    }
    child = 2isize.wrapping_mul(child).wrapping_add(1);
    // right-child exists and is greater than left-child
    child = child
        .wrapping_add(
            rt::known(*__comp)(*__first.offset(child) as u16, *__first.offset(child.wrapping_add(1)) as u16) as isize
        );
    // check if we are in heap-order
    if rt::known(*__comp)(*__first.offset(child) as u16, *__first.offset(__start) as u16) {
        // we are, __start is larger than its largest child
        return;
    }
    let top = *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<isize>(__first.offset(__start));
    loop {
        // we are not in heap-order, swap the parent with its largest child
        *__first.offset(__start) =
            *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<isize>(__first.offset(child));
        __start = child;
        if (__len - 2) / 2 < child {
            break;
        }
        // recompute the child based off of the updated parent
        child = 2isize.wrapping_mul(child).wrapping_add(1);
        child = child.wrapping_add(rt::known(*__comp)(
            *__first.offset(child) as u16,
            *__first.offset(child.wrapping_add(1)) as u16,
        ) as isize);
        // check if we are in heap-order
        if rt::known(*__comp)(*__first.offset(child) as u16, top as u16) {
            break;
        }
    }
    *__first.offset(__start) = top;
}

#[inline]
pub unsafe fn __sift_down_55f8(
    __first: *mut i16,
    __comp: *mut Option<unsafe fn(u16, u16) -> bool>,
    __len: isize,
    mut __start: isize,
) {
    // left-child of __start is at 2 * __start + 1
    // right-child of __start is at 2 * __start + 2
    let mut child = __start;
    if __len < 2 || (__len - 2) / 2 < child {
        return;
    }
    child = 2isize.wrapping_mul(child).wrapping_add(1);
    // right-child exists and is greater than left-child
    child = child
        .wrapping_add(
            rt::known(*__comp)(*__first.offset(child) as u16, *__first.offset(child.wrapping_add(1)) as u16) as isize
        );
    // check if we are in heap-order
    if rt::known(*__comp)(*__first.offset(child) as u16, *__first.offset(__start) as u16) {
        // we are, __start is larger than its largest child
        return;
    }
    let top = *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<i16>(__first.offset(__start));
    loop {
        // we are not in heap-order, swap the parent with its largest child
        *__first.offset(__start) =
            *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<i16>(__first.offset(child));
        __start = child;
        if (__len - 2) / 2 < child {
            break;
        }
        // recompute the child based off of the updated parent
        child = 2isize.wrapping_mul(child).wrapping_add(1);
        child = child.wrapping_add(rt::known(*__comp)(
            *__first.offset(child) as u16,
            *__first.offset(child.wrapping_add(1)) as u16,
        ) as isize);
        // check if we are in heap-order
        if rt::known(*__comp)(*__first.offset(child) as u16, top as u16) {
            break;
        }
    }
    *__first.offset(__start) = top;
}

#[inline]
pub unsafe fn __sift_down_9196(
    __first: *mut i8,
    __comp: *mut Option<unsafe fn(u16, u16) -> bool>,
    __len: isize,
    mut __start: isize,
) {
    // left-child of __start is at 2 * __start + 1
    // right-child of __start is at 2 * __start + 2
    let mut child = __start;
    if __len < 2 || (__len - 2) / 2 < child {
        return;
    }
    child = 2isize.wrapping_mul(child).wrapping_add(1);
    // right-child exists and is greater than left-child
    child = child
        .wrapping_add(
            rt::known(*__comp)(*__first.offset(child) as u16, *__first.offset(child.wrapping_add(1)) as u16) as isize
        );
    // check if we are in heap-order
    if rt::known(*__comp)(*__first.offset(child) as u16, *__first.offset(__start) as u16) {
        // we are, __start is larger than its largest child
        return;
    }
    let top = *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<i8>(__first.offset(__start));
    loop {
        // we are not in heap-order, swap the parent with its largest child
        *__first.offset(__start) =
            *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<i8>(__first.offset(child));
        __start = child;
        if (__len - 2) / 2 < child {
            break;
        }
        // recompute the child based off of the updated parent
        child = 2isize.wrapping_mul(child).wrapping_add(1);
        child = child.wrapping_add(rt::known(*__comp)(
            *__first.offset(child) as u16,
            *__first.offset(child.wrapping_add(1)) as u16,
        ) as isize);
        // check if we are in heap-order
        if rt::known(*__comp)(*__first.offset(child) as u16, top as u16) {
            break;
        }
    }
    *__first.offset(__start) = top;
}

#[inline]
pub unsafe fn __sift_down_d51a(
    __first: *mut u8,
    __comp: *mut Option<unsafe fn(u16, u16) -> bool>,
    __len: isize,
    mut __start: isize,
) {
    // left-child of __start is at 2 * __start + 1
    // right-child of __start is at 2 * __start + 2
    let mut child = __start;
    if __len < 2 || (__len - 2) / 2 < child {
        return;
    }
    child = 2isize.wrapping_mul(child).wrapping_add(1);
    // right-child exists and is greater than left-child
    child = child
        .wrapping_add(
            rt::known(*__comp)(*__first.offset(child) as u16, *__first.offset(child.wrapping_add(1)) as u16) as isize
        );
    // check if we are in heap-order
    if rt::known(*__comp)(*__first.offset(child) as u16, *__first.offset(__start) as u16) {
        // we are, __start is larger than its largest child
        return;
    }
    let top = *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<u8>(__first.offset(__start));
    loop {
        // we are not in heap-order, swap the parent with its largest child
        *__first.offset(__start) =
            *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<u8>(__first.offset(child));
        __start = child;
        if (__len - 2) / 2 < child {
            break;
        }
        // recompute the child based off of the updated parent
        child = 2isize.wrapping_mul(child).wrapping_add(1);
        child = child.wrapping_add(rt::known(*__comp)(
            *__first.offset(child) as u16,
            *__first.offset(child.wrapping_add(1)) as u16,
        ) as isize);
        // check if we are in heap-order
        if rt::known(*__comp)(*__first.offset(child) as u16, top as u16) {
            break;
        }
    }
    *__first.offset(__start) = top;
}

#[inline]
pub unsafe fn __sift_down_4ac2(
    __first: *mut u32,
    __comp: *mut Option<unsafe fn(u16, u16) -> bool>,
    __len: isize,
    mut __start: isize,
) {
    // left-child of __start is at 2 * __start + 1
    // right-child of __start is at 2 * __start + 2
    let mut child = __start;
    if __len < 2 || (__len - 2) / 2 < child {
        return;
    }
    child = 2isize.wrapping_mul(child).wrapping_add(1);
    // right-child exists and is greater than left-child
    child = child
        .wrapping_add(
            rt::known(*__comp)(*__first.offset(child) as u16, *__first.offset(child.wrapping_add(1)) as u16) as isize
        );
    // check if we are in heap-order
    if rt::known(*__comp)(*__first.offset(child) as u16, *__first.offset(__start) as u16) {
        // we are, __start is larger than its largest child
        return;
    }
    let top = *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<u32>(__first.offset(__start));
    loop {
        // we are not in heap-order, swap the parent with its largest child
        *__first.offset(__start) =
            *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<u32>(__first.offset(child));
        __start = child;
        if (__len - 2) / 2 < child {
            break;
        }
        // recompute the child based off of the updated parent
        child = 2isize.wrapping_mul(child).wrapping_add(1);
        child = child.wrapping_add(rt::known(*__comp)(
            *__first.offset(child) as u16,
            *__first.offset(child.wrapping_add(1)) as u16,
        ) as isize);
        // check if we are in heap-order
        if rt::known(*__comp)(*__first.offset(child) as u16, top as u16) {
            break;
        }
    }
    *__first.offset(__start) = top;
}

#[inline]
pub unsafe fn __sift_down_812c(
    __first: *mut usize,
    __comp: *mut Option<unsafe fn(u16, u16) -> bool>,
    __len: isize,
    mut __start: isize,
) {
    // left-child of __start is at 2 * __start + 1
    // right-child of __start is at 2 * __start + 2
    let mut child = __start;
    if __len < 2 || (__len - 2) / 2 < child {
        return;
    }
    child = 2isize.wrapping_mul(child).wrapping_add(1);
    // right-child exists and is greater than left-child
    child = child
        .wrapping_add(
            rt::known(*__comp)(*__first.offset(child) as u16, *__first.offset(child.wrapping_add(1)) as u16) as isize
        );
    // check if we are in heap-order
    if rt::known(*__comp)(*__first.offset(child) as u16, *__first.offset(__start) as u16) {
        // we are, __start is larger than its largest child
        return;
    }
    let top = *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<usize>(__first.offset(__start));
    loop {
        // we are not in heap-order, swap the parent with its largest child
        *__first.offset(__start) =
            *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<usize>(__first.offset(child));
        __start = child;
        if (__len - 2) / 2 < child {
            break;
        }
        // recompute the child based off of the updated parent
        child = 2isize.wrapping_mul(child).wrapping_add(1);
        child = child.wrapping_add(rt::known(*__comp)(
            *__first.offset(child) as u16,
            *__first.offset(child.wrapping_add(1)) as u16,
        ) as isize);
        // check if we are in heap-order
        if rt::known(*__comp)(*__first.offset(child) as u16, top as u16) {
            break;
        }
    }
    *__first.offset(__start) = top;
}

#[inline]
pub unsafe fn __sift_down_31fe(
    __first: UnalignedSlot<u16>,
    __comp: *mut Option<unsafe fn(u16, u16) -> bool>,
    __len: i32,
    mut __start: i32,
) {
    // left-child of __start is at 2 * __start + 1
    // right-child of __start is at 2 * __start + 2
    let mut child = __start;
    if __len < 2 || (__len - 2) / 2 < child {
        return;
    }
    child = 2i32.wrapping_mul(child).wrapping_add(1);
    // right-child exists and is greater than left-child
    child = child.wrapping_add(rt::known(*__comp)(
        __first.internal_op_index_i32_const_14a2f(child).to_u16(),
        __first.internal_op_index_i32_const_14a2f(child.wrapping_add(1)).to_u16(),
    ) as i32);
    // check if we are in heap-order
    if rt::known(*__comp)(
        __first.internal_op_index_i32_const_14a2f(child).to_u16(),
        __first.internal_op_index_i32_const_14a2f(__start).to_u16(),
    ) {
        // we are, __start is larger than its largest child
        return;
    }
    let top = _IterOps__ClassicAlgPolicy::__iter_move_129::<u16>(__first.base.internal_op_add_u32_const_e0e13::<{
        SlotBase_UnalignedSlot_u16_u16_1::internal_kSlotDataSize_3cf2c
    }>(__start as u32))
    .to_u16();
    loop {
        // we are not in heap-order, swap the parent with its largest child
        UnalignedSlot_Reference::<u16>::op_assign_Reference_ref(
            &mut __first.internal_op_index_i32_const_14a2f(__start),
            _IterOps__ClassicAlgPolicy::__iter_move_129::<u16>(__first.base.internal_op_add_u32_const_e0e13::<{
                SlotBase_UnalignedSlot_u16_u16_1::internal_kSlotDataSize_3cf2c
            }>(child as u32)),
        );
        __start = child;
        if (__len - 2) / 2 < child {
            break;
        }
        // recompute the child based off of the updated parent
        child = 2i32.wrapping_mul(child).wrapping_add(1);
        child = child.wrapping_add(rt::known(*__comp)(
            __first.internal_op_index_i32_const_14a2f(child).to_u16(),
            __first.internal_op_index_i32_const_14a2f(child.wrapping_add(1)).to_u16(),
        ) as i32);
        // check if we are in heap-order
        if rt::known(*__comp)(__first.internal_op_index_i32_const_14a2f(child).to_u16(), top) {
            break;
        }
    }
    UnalignedSlot_Reference::<u16>::op_assign(&mut __first.internal_op_index_i32_const_14a2f(__start), top);
}

#[inline]
pub unsafe fn __sift_down_635d(
    __first: UnalignedSlot<f64>,
    __comp: *mut __Cr___less_9257e,
    __len: i32,
    mut __start: i32,
) {
    // left-child of __start is at 2 * __start + 1
    // right-child of __start is at 2 * __start + 2
    let mut child = __start;
    if __len < 2 || (__len - 2) / 2 < child {
        return;
    }
    child = 2i32.wrapping_mul(child).wrapping_add(1);
    // right-child exists and is greater than left-child
    child = child.wrapping_add((*__comp).__Cr_call_Reference_Reference_Reference_ref_Reference_ref_const_42_6cfd7(
        __first.internal_op_index_i32_const_14a2f(child),
        __first.internal_op_index_i32_const_14a2f(child.wrapping_add(1)),
    ) as i32);
    // check if we are in heap-order
    if (*__comp).__Cr_call_Reference_Reference_Reference_ref_Reference_ref_const_42_6cfd7(
        __first.internal_op_index_i32_const_14a2f(child),
        __first.internal_op_index_i32_const_14a2f(__start),
    ) {
        // we are, __start is larger than its largest child
        return;
    }
    let top = _IterOps__ClassicAlgPolicy::__iter_move_129::<f64>(__first.base.internal_op_add_u32_const_e0e13::<{
        SlotBase_UnalignedSlot_f64_f64_1::internal_kSlotDataSize_ae627
    }>(__start as u32))
    .to_f64();
    loop {
        // we are not in heap-order, swap the parent with its largest child
        UnalignedSlot_Reference::<f64>::op_assign_Reference_ref(
            &mut __first.internal_op_index_i32_const_14a2f(__start),
            _IterOps__ClassicAlgPolicy::__iter_move_129::<f64>(__first.base.internal_op_add_u32_const_e0e13::<{
                SlotBase_UnalignedSlot_f64_f64_1::internal_kSlotDataSize_ae627
            }>(child as u32)),
        );
        __start = child;
        if (__len - 2) / 2 < child {
            break;
        }
        // recompute the child based off of the updated parent
        child = 2i32.wrapping_mul(child).wrapping_add(1);
        child = child.wrapping_add((*__comp).__Cr_call_Reference_Reference_Reference_ref_Reference_ref_const_42_6cfd7(
            __first.internal_op_index_i32_const_14a2f(child),
            __first.internal_op_index_i32_const_14a2f(child.wrapping_add(1)),
        ) as i32);
        // check if we are in heap-order
        if (*__comp).call_Reference_f64(__first.internal_op_index_i32_const_14a2f(child), top) {
            break;
        }
    }
    UnalignedSlot_Reference::<f64>::op_assign(&mut __first.internal_op_index_i32_const_14a2f(__start), top);
}

#[inline]
pub unsafe fn __sift_down_4e10(
    __first: UnalignedSlot<f32>,
    __comp: *mut __Cr___less_9257e,
    __len: i32,
    mut __start: i32,
) {
    // left-child of __start is at 2 * __start + 1
    // right-child of __start is at 2 * __start + 2
    let mut child = __start;
    if __len < 2 || (__len - 2) / 2 < child {
        return;
    }
    child = 2i32.wrapping_mul(child).wrapping_add(1);
    // right-child exists and is greater than left-child
    child = child.wrapping_add((*__comp).__Cr_call_Reference_Reference_Reference_ref_Reference_ref_const_42_91bbc(
        __first.internal_op_index_i32_const_14a2f(child),
        __first.internal_op_index_i32_const_14a2f(child.wrapping_add(1)),
    ) as i32);
    // check if we are in heap-order
    if (*__comp).__Cr_call_Reference_Reference_Reference_ref_Reference_ref_const_42_91bbc(
        __first.internal_op_index_i32_const_14a2f(child),
        __first.internal_op_index_i32_const_14a2f(__start),
    ) {
        // we are, __start is larger than its largest child
        return;
    }
    let top = _IterOps__ClassicAlgPolicy::__iter_move_129::<f32>(__first.base.internal_op_add_u32_const_e0e13::<{
        SlotBase_UnalignedSlot_f32_f32_1::internal_kSlotDataSize_f0f00
    }>(__start as u32))
    .to_f32();
    loop {
        // we are not in heap-order, swap the parent with its largest child
        UnalignedSlot_Reference::<f32>::op_assign_Reference_ref(
            &mut __first.internal_op_index_i32_const_14a2f(__start),
            _IterOps__ClassicAlgPolicy::__iter_move_129::<f32>(__first.base.internal_op_add_u32_const_e0e13::<{
                SlotBase_UnalignedSlot_f32_f32_1::internal_kSlotDataSize_f0f00
            }>(child as u32)),
        );
        __start = child;
        if (__len - 2) / 2 < child {
            break;
        }
        // recompute the child based off of the updated parent
        child = 2i32.wrapping_mul(child).wrapping_add(1);
        child = child.wrapping_add((*__comp).__Cr_call_Reference_Reference_Reference_ref_Reference_ref_const_42_91bbc(
            __first.internal_op_index_i32_const_14a2f(child),
            __first.internal_op_index_i32_const_14a2f(child.wrapping_add(1)),
        ) as i32);
        // check if we are in heap-order
        if (*__comp).call_Reference_f32(__first.internal_op_index_i32_const_14a2f(child), top) {
            break;
        }
    }
    UnalignedSlot_Reference::<f32>::op_assign(&mut __first.internal_op_index_i32_const_14a2f(__start), top);
}

#[inline]
pub unsafe fn __sift_down_adf1(
    __first: UnalignedSlot<i32>,
    __comp: *mut __Cr___less_9257e,
    __len: i32,
    mut __start: i32,
) {
    // left-child of __start is at 2 * __start + 1
    // right-child of __start is at 2 * __start + 2
    let mut child = __start;
    if __len < 2 || (__len - 2) / 2 < child {
        return;
    }
    child = 2i32.wrapping_mul(child).wrapping_add(1);
    // right-child exists and is greater than left-child
    child = child.wrapping_add((*__comp).__Cr_call_Reference_Reference_Reference_ref_Reference_ref_const_42_ad3ba(
        __first.internal_op_index_i32_const_14a2f(child),
        __first.internal_op_index_i32_const_14a2f(child.wrapping_add(1)),
    ) as i32);
    // check if we are in heap-order
    if (*__comp).__Cr_call_Reference_Reference_Reference_ref_Reference_ref_const_42_ad3ba(
        __first.internal_op_index_i32_const_14a2f(child),
        __first.internal_op_index_i32_const_14a2f(__start),
    ) {
        // we are, __start is larger than its largest child
        return;
    }
    let top = _IterOps__ClassicAlgPolicy::__iter_move_129::<i32>(__first.base.internal_op_add_u32_const_e0e13::<{
        SlotBase_UnalignedSlot_i32_i32_1::internal_kSlotDataSize_7e47e
    }>(__start as u32))
    .to_i32();
    loop {
        // we are not in heap-order, swap the parent with its largest child
        UnalignedSlot_Reference::<i32>::op_assign_Reference_ref(
            &mut __first.internal_op_index_i32_const_14a2f(__start),
            _IterOps__ClassicAlgPolicy::__iter_move_129::<i32>(__first.base.internal_op_add_u32_const_e0e13::<{
                SlotBase_UnalignedSlot_i32_i32_1::internal_kSlotDataSize_7e47e
            }>(child as u32)),
        );
        __start = child;
        if (__len - 2) / 2 < child {
            break;
        }
        // recompute the child based off of the updated parent
        child = 2i32.wrapping_mul(child).wrapping_add(1);
        child = child.wrapping_add((*__comp).__Cr_call_Reference_Reference_Reference_ref_Reference_ref_const_42_ad3ba(
            __first.internal_op_index_i32_const_14a2f(child),
            __first.internal_op_index_i32_const_14a2f(child.wrapping_add(1)),
        ) as i32);
        // check if we are in heap-order
        if (*__comp).call_Reference_i32(__first.internal_op_index_i32_const_14a2f(child), top) {
            break;
        }
    }
    UnalignedSlot_Reference::<i32>::op_assign(&mut __first.internal_op_index_i32_const_14a2f(__start), top);
}

#[inline]
pub unsafe fn __sift_down_253c(
    __first: UnalignedSlot<isize>,
    __comp: *mut __Cr___less_9257e,
    __len: i32,
    mut __start: i32,
) {
    // left-child of __start is at 2 * __start + 1
    // right-child of __start is at 2 * __start + 2
    let mut child = __start;
    if __len < 2 || (__len - 2) / 2 < child {
        return;
    }
    child = 2i32.wrapping_mul(child).wrapping_add(1);
    // right-child exists and is greater than left-child
    child = child.wrapping_add((*__comp).__Cr_call_Reference_Reference_Reference_ref_Reference_ref_const_42_788b8(
        __first.internal_op_index_i32_const_14a2f(child),
        __first.internal_op_index_i32_const_14a2f(child.wrapping_add(1)),
    ) as i32);
    // check if we are in heap-order
    if (*__comp).__Cr_call_Reference_Reference_Reference_ref_Reference_ref_const_42_788b8(
        __first.internal_op_index_i32_const_14a2f(child),
        __first.internal_op_index_i32_const_14a2f(__start),
    ) {
        // we are, __start is larger than its largest child
        return;
    }
    let top = _IterOps__ClassicAlgPolicy::__iter_move_129::<isize>(__first.base.internal_op_add_u32_const_e0e13::<{
        SlotBase_UnalignedSlot_isize_isize_1::internal_kSlotDataSize_5a2a7
    }>(__start as u32))
    .to_isize();
    loop {
        // we are not in heap-order, swap the parent with its largest child
        UnalignedSlot_Reference::<isize>::op_assign_Reference_ref(
            &mut __first.internal_op_index_i32_const_14a2f(__start),
            _IterOps__ClassicAlgPolicy::__iter_move_129::<isize>(__first.base.internal_op_add_u32_const_e0e13::<{
                SlotBase_UnalignedSlot_isize_isize_1::internal_kSlotDataSize_5a2a7
            }>(child as u32)),
        );
        __start = child;
        if (__len - 2) / 2 < child {
            break;
        }
        // recompute the child based off of the updated parent
        child = 2i32.wrapping_mul(child).wrapping_add(1);
        child = child.wrapping_add((*__comp).__Cr_call_Reference_Reference_Reference_ref_Reference_ref_const_42_788b8(
            __first.internal_op_index_i32_const_14a2f(child),
            __first.internal_op_index_i32_const_14a2f(child.wrapping_add(1)),
        ) as i32);
        // check if we are in heap-order
        if (*__comp).call_Reference_isize(__first.internal_op_index_i32_const_14a2f(child), top) {
            break;
        }
    }
    UnalignedSlot_Reference::<isize>::op_assign(&mut __first.internal_op_index_i32_const_14a2f(__start), top);
}

#[inline]
pub unsafe fn __sift_down_ea4f(
    __first: UnalignedSlot<i16>,
    __comp: *mut __Cr___less_9257e,
    __len: i32,
    mut __start: i32,
) {
    // left-child of __start is at 2 * __start + 1
    // right-child of __start is at 2 * __start + 2
    let mut child = __start;
    if __len < 2 || (__len - 2) / 2 < child {
        return;
    }
    child = 2i32.wrapping_mul(child).wrapping_add(1);
    // right-child exists and is greater than left-child
    child = child.wrapping_add((*__comp).__Cr_call_Reference_Reference_Reference_ref_Reference_ref_const_42_b39f9(
        __first.internal_op_index_i32_const_14a2f(child),
        __first.internal_op_index_i32_const_14a2f(child.wrapping_add(1)),
    ) as i32);
    // check if we are in heap-order
    if (*__comp).__Cr_call_Reference_Reference_Reference_ref_Reference_ref_const_42_b39f9(
        __first.internal_op_index_i32_const_14a2f(child),
        __first.internal_op_index_i32_const_14a2f(__start),
    ) {
        // we are, __start is larger than its largest child
        return;
    }
    let top = _IterOps__ClassicAlgPolicy::__iter_move_129::<i16>(__first.base.internal_op_add_u32_const_e0e13::<{
        SlotBase_UnalignedSlot_i16_i16_1::internal_kSlotDataSize_76c95
    }>(__start as u32))
    .to_i16();
    loop {
        // we are not in heap-order, swap the parent with its largest child
        UnalignedSlot_Reference::<i16>::op_assign_Reference_ref(
            &mut __first.internal_op_index_i32_const_14a2f(__start),
            _IterOps__ClassicAlgPolicy::__iter_move_129::<i16>(__first.base.internal_op_add_u32_const_e0e13::<{
                SlotBase_UnalignedSlot_i16_i16_1::internal_kSlotDataSize_76c95
            }>(child as u32)),
        );
        __start = child;
        if (__len - 2) / 2 < child {
            break;
        }
        // recompute the child based off of the updated parent
        child = 2i32.wrapping_mul(child).wrapping_add(1);
        child = child.wrapping_add((*__comp).__Cr_call_Reference_Reference_Reference_ref_Reference_ref_const_42_b39f9(
            __first.internal_op_index_i32_const_14a2f(child),
            __first.internal_op_index_i32_const_14a2f(child.wrapping_add(1)),
        ) as i32);
        // check if we are in heap-order
        if (*__comp).call_Reference_i16(__first.internal_op_index_i32_const_14a2f(child), top) {
            break;
        }
    }
    UnalignedSlot_Reference::<i16>::op_assign(&mut __first.internal_op_index_i32_const_14a2f(__start), top);
}

#[inline]
pub unsafe fn __sift_down_0d45(
    __first: UnalignedSlot<i8>,
    __comp: *mut __Cr___less_9257e,
    __len: i32,
    mut __start: i32,
) {
    // left-child of __start is at 2 * __start + 1
    // right-child of __start is at 2 * __start + 2
    let mut child = __start;
    if __len < 2 || (__len - 2) / 2 < child {
        return;
    }
    child = 2i32.wrapping_mul(child).wrapping_add(1);
    // right-child exists and is greater than left-child
    child = child.wrapping_add((*__comp).__Cr_call_Reference_Reference_Reference_ref_Reference_ref_const_42_696a5(
        __first.internal_op_index_i32_const_50763(child),
        __first.internal_op_index_i32_const_50763(child.wrapping_add(1)),
    ) as i32);
    // check if we are in heap-order
    if (*__comp).__Cr_call_Reference_Reference_Reference_ref_Reference_ref_const_42_696a5(
        __first.internal_op_index_i32_const_50763(child),
        __first.internal_op_index_i32_const_50763(__start),
    ) {
        // we are, __start is larger than its largest child
        return;
    }
    let top = _IterOps__ClassicAlgPolicy::__iter_move_129::<i8>(__first.base.internal_op_add_u32_const_e0e13::<{
        SlotBase_UnalignedSlot_i8_i8_1::internal_kSlotDataSize_3de14
    }>(__start as u32))
    .to_i8();
    loop {
        // we are not in heap-order, swap the parent with its largest child
        UnalignedSlot_Reference::<i8>::op_assign_Reference_ref(
            &mut __first.internal_op_index_i32_const_50763(__start),
            _IterOps__ClassicAlgPolicy::__iter_move_129::<i8>(__first.base.internal_op_add_u32_const_e0e13::<{
                SlotBase_UnalignedSlot_i8_i8_1::internal_kSlotDataSize_3de14
            }>(child as u32)),
        );
        __start = child;
        if (__len - 2) / 2 < child {
            break;
        }
        // recompute the child based off of the updated parent
        child = 2i32.wrapping_mul(child).wrapping_add(1);
        child = child.wrapping_add((*__comp).__Cr_call_Reference_Reference_Reference_ref_Reference_ref_const_42_696a5(
            __first.internal_op_index_i32_const_50763(child),
            __first.internal_op_index_i32_const_50763(child.wrapping_add(1)),
        ) as i32);
        // check if we are in heap-order
        if (*__comp).call_Reference_i8(__first.internal_op_index_i32_const_50763(child), top) {
            break;
        }
    }
    UnalignedSlot_Reference::<i8>::op_assign(&mut __first.internal_op_index_i32_const_50763(__start), top);
}

#[inline]
pub unsafe fn __sift_down_0093(
    __first: UnalignedSlot<u8>,
    __comp: *mut __Cr___less_9257e,
    __len: i32,
    mut __start: i32,
) {
    // left-child of __start is at 2 * __start + 1
    // right-child of __start is at 2 * __start + 2
    let mut child = __start;
    if __len < 2 || (__len - 2) / 2 < child {
        return;
    }
    child = 2i32.wrapping_mul(child).wrapping_add(1);
    // right-child exists and is greater than left-child
    child = child.wrapping_add((*__comp).__Cr_call_Reference_Reference_Reference_ref_Reference_ref_const_42_0e3a8(
        __first.internal_op_index_i32_const_50763(child),
        __first.internal_op_index_i32_const_50763(child.wrapping_add(1)),
    ) as i32);
    // check if we are in heap-order
    if (*__comp).__Cr_call_Reference_Reference_Reference_ref_Reference_ref_const_42_0e3a8(
        __first.internal_op_index_i32_const_50763(child),
        __first.internal_op_index_i32_const_50763(__start),
    ) {
        // we are, __start is larger than its largest child
        return;
    }
    let top = _IterOps__ClassicAlgPolicy::__iter_move_129::<u8>(__first.base.internal_op_add_u32_const_e0e13::<{
        SlotBase_UnalignedSlot_u8_u8_1::internal_kSlotDataSize_c4851
    }>(__start as u32))
    .to_u8();
    loop {
        // we are not in heap-order, swap the parent with its largest child
        UnalignedSlot_Reference::<u8>::op_assign_Reference_ref(
            &mut __first.internal_op_index_i32_const_50763(__start),
            _IterOps__ClassicAlgPolicy::__iter_move_129::<u8>(__first.base.internal_op_add_u32_const_e0e13::<{
                SlotBase_UnalignedSlot_u8_u8_1::internal_kSlotDataSize_c4851
            }>(child as u32)),
        );
        __start = child;
        if (__len - 2) / 2 < child {
            break;
        }
        // recompute the child based off of the updated parent
        child = 2i32.wrapping_mul(child).wrapping_add(1);
        child = child.wrapping_add((*__comp).__Cr_call_Reference_Reference_Reference_ref_Reference_ref_const_42_0e3a8(
            __first.internal_op_index_i32_const_50763(child),
            __first.internal_op_index_i32_const_50763(child.wrapping_add(1)),
        ) as i32);
        // check if we are in heap-order
        if (*__comp).call_Reference_u8(__first.internal_op_index_i32_const_50763(child), top) {
            break;
        }
    }
    UnalignedSlot_Reference::<u8>::op_assign(&mut __first.internal_op_index_i32_const_50763(__start), top);
}

#[inline]
pub unsafe fn __sift_down_c1d0(
    __first: UnalignedSlot<u32>,
    __comp: *mut __Cr___less_9257e,
    __len: i32,
    mut __start: i32,
) {
    // left-child of __start is at 2 * __start + 1
    // right-child of __start is at 2 * __start + 2
    let mut child = __start;
    if __len < 2 || (__len - 2) / 2 < child {
        return;
    }
    child = 2i32.wrapping_mul(child).wrapping_add(1);
    // right-child exists and is greater than left-child
    child = child.wrapping_add((*__comp).__Cr_call_Reference_Reference_Reference_ref_Reference_ref_const_42_7fa2b(
        __first.internal_op_index_i32_const_14a2f(child),
        __first.internal_op_index_i32_const_14a2f(child.wrapping_add(1)),
    ) as i32);
    // check if we are in heap-order
    if (*__comp).__Cr_call_Reference_Reference_Reference_ref_Reference_ref_const_42_7fa2b(
        __first.internal_op_index_i32_const_14a2f(child),
        __first.internal_op_index_i32_const_14a2f(__start),
    ) {
        // we are, __start is larger than its largest child
        return;
    }
    let top = _IterOps__ClassicAlgPolicy::__iter_move_129::<u32>(
        __first.base.internal_op_add_u32_const_e0e13::<{ internal_kSlotDataSize_4d82c }>(__start as u32),
    )
    .to_u32();
    loop {
        // we are not in heap-order, swap the parent with its largest child
        UnalignedSlot_Reference::<u32>::op_assign_Reference_ref(
            &mut __first.internal_op_index_i32_const_14a2f(__start),
            _IterOps__ClassicAlgPolicy::__iter_move_129::<u32>(
                __first.base.internal_op_add_u32_const_e0e13::<{ internal_kSlotDataSize_4d82c }>(child as u32),
            ),
        );
        __start = child;
        if (__len - 2) / 2 < child {
            break;
        }
        // recompute the child based off of the updated parent
        child = 2i32.wrapping_mul(child).wrapping_add(1);
        child = child.wrapping_add((*__comp).__Cr_call_Reference_Reference_Reference_ref_Reference_ref_const_42_7fa2b(
            __first.internal_op_index_i32_const_14a2f(child),
            __first.internal_op_index_i32_const_14a2f(child.wrapping_add(1)),
        ) as i32);
        // check if we are in heap-order
        if (*__comp).call_Reference_u32(__first.internal_op_index_i32_const_14a2f(child), top) {
            break;
        }
    }
    UnalignedSlot_Reference::<u32>::op_assign(&mut __first.internal_op_index_i32_const_14a2f(__start), top);
}

#[inline]
pub unsafe fn __sift_down_5eef(
    __first: UnalignedSlot<usize>,
    __comp: *mut __Cr___less_9257e,
    __len: i32,
    mut __start: i32,
) {
    // left-child of __start is at 2 * __start + 1
    // right-child of __start is at 2 * __start + 2
    let mut child = __start;
    if __len < 2 || (__len - 2) / 2 < child {
        return;
    }
    child = 2i32.wrapping_mul(child).wrapping_add(1);
    // right-child exists and is greater than left-child
    child = child.wrapping_add((*__comp).__Cr_call_Reference_Reference_Reference_ref_Reference_ref_const_42_6b627(
        __first.internal_op_index_i32_const_14a2f(child),
        __first.internal_op_index_i32_const_14a2f(child.wrapping_add(1)),
    ) as i32);
    // check if we are in heap-order
    if (*__comp).__Cr_call_Reference_Reference_Reference_ref_Reference_ref_const_42_6b627(
        __first.internal_op_index_i32_const_14a2f(child),
        __first.internal_op_index_i32_const_14a2f(__start),
    ) {
        // we are, __start is larger than its largest child
        return;
    }
    let top = _IterOps__ClassicAlgPolicy::__iter_move_129::<usize>(
        __first.base.internal_op_add_u32_const_e0e13::<{ internal_kSlotDataSize_e5c4a }>(__start as u32),
    )
    .to_usize();
    loop {
        // we are not in heap-order, swap the parent with its largest child
        UnalignedSlot_Reference::<usize>::op_assign_Reference_ref(
            &mut __first.internal_op_index_i32_const_14a2f(__start),
            _IterOps__ClassicAlgPolicy::__iter_move_129::<usize>(
                __first.base.internal_op_add_u32_const_e0e13::<{ internal_kSlotDataSize_e5c4a }>(child as u32),
            ),
        );
        __start = child;
        if (__len - 2) / 2 < child {
            break;
        }
        // recompute the child based off of the updated parent
        child = 2i32.wrapping_mul(child).wrapping_add(1);
        child = child.wrapping_add((*__comp).__Cr_call_Reference_Reference_Reference_ref_Reference_ref_const_42_6b627(
            __first.internal_op_index_i32_const_14a2f(child),
            __first.internal_op_index_i32_const_14a2f(child.wrapping_add(1)),
        ) as i32);
        // check if we are in heap-order
        if (*__comp).call_Reference_usize(__first.internal_op_index_i32_const_14a2f(child), top) {
            break;
        }
    }
    UnalignedSlot_Reference::<usize>::op_assign(&mut __first.internal_op_index_i32_const_14a2f(__start), top);
}

#[inline]
pub unsafe fn __sift_down_ecb5(
    __first: UnalignedSlot<u16>,
    __comp: *mut __Cr___less_9257e,
    __len: i32,
    mut __start: i32,
) {
    // left-child of __start is at 2 * __start + 1
    // right-child of __start is at 2 * __start + 2
    let mut child = __start;
    if __len < 2 || (__len - 2) / 2 < child {
        return;
    }
    child = 2i32.wrapping_mul(child).wrapping_add(1);
    // right-child exists and is greater than left-child
    child = child.wrapping_add((*__comp).__Cr_call_Reference_Reference_Reference_ref_Reference_ref_const_42_548d6(
        __first.internal_op_index_i32_const_14a2f(child),
        __first.internal_op_index_i32_const_14a2f(child.wrapping_add(1)),
    ) as i32);
    // check if we are in heap-order
    if (*__comp).__Cr_call_Reference_Reference_Reference_ref_Reference_ref_const_42_548d6(
        __first.internal_op_index_i32_const_14a2f(child),
        __first.internal_op_index_i32_const_14a2f(__start),
    ) {
        // we are, __start is larger than its largest child
        return;
    }
    let top = _IterOps__ClassicAlgPolicy::__iter_move_129::<u16>(__first.base.internal_op_add_u32_const_e0e13::<{
        SlotBase_UnalignedSlot_u16_u16_1::internal_kSlotDataSize_3cf2c
    }>(__start as u32))
    .to_u16();
    loop {
        // we are not in heap-order, swap the parent with its largest child
        UnalignedSlot_Reference::<u16>::op_assign_Reference_ref(
            &mut __first.internal_op_index_i32_const_14a2f(__start),
            _IterOps__ClassicAlgPolicy::__iter_move_129::<u16>(__first.base.internal_op_add_u32_const_e0e13::<{
                SlotBase_UnalignedSlot_u16_u16_1::internal_kSlotDataSize_3cf2c
            }>(child as u32)),
        );
        __start = child;
        if (__len - 2) / 2 < child {
            break;
        }
        // recompute the child based off of the updated parent
        child = 2i32.wrapping_mul(child).wrapping_add(1);
        child = child.wrapping_add((*__comp).__Cr_call_Reference_Reference_Reference_ref_Reference_ref_const_42_548d6(
            __first.internal_op_index_i32_const_14a2f(child),
            __first.internal_op_index_i32_const_14a2f(child.wrapping_add(1)),
        ) as i32);
        // check if we are in heap-order
        if (*__comp).call_Reference_u16(__first.internal_op_index_i32_const_14a2f(child), top) {
            break;
        }
    }
    UnalignedSlot_Reference::<u16>::op_assign(&mut __first.internal_op_index_i32_const_14a2f(__start), top);
}

#[inline]
pub unsafe fn __sift_down_6037(
    __first: AtomicSlot,
    __comp: *mut EnumIndexComparator<GlobalDictionary>,
    __len: i32,
    mut __start: i32,
) {
    // left-child of __start is at 2 * __start + 1
    // right-child of __start is at 2 * __start + 2
    let mut child = __start;
    if __len < 2 || (__len - 2) / 2 < child {
        return;
    }
    child = 2i32.wrapping_mul(child).wrapping_add(1);
    // right-child exists and is greater than left-child
    child = child.wrapping_add(EnumIndexComparator::<GlobalDictionary>::internal_call_u32_u32_6691e(
        __comp,
        __first.op_index(child).to_u32(),
        __first.op_index(child.wrapping_add(1)).to_u32(),
    ) as i32);
    // check if we are in heap-order
    if EnumIndexComparator::<GlobalDictionary>::internal_call_u32_u32_6691e(
        __comp,
        __first.op_index(child).to_u32(),
        __first.op_index(__start).to_u32(),
    ) {
        // we are, __start is larger than its largest child
        return;
    }
    let top = _IterOps__ClassicAlgPolicy::__iter_move_AtomicSlot_ref(
        __first.base.internal_op_add_u32_const_32ef9(__start as u32),
    )
    .to_u32();
    loop {
        // we are not in heap-order, swap the parent with its largest child
        AtomicSlot_Reference::op_assign_Reference_ref(
            &mut __first.op_index(__start),
            _IterOps__ClassicAlgPolicy::__iter_move_AtomicSlot_ref(
                __first.base.internal_op_add_u32_const_32ef9(child as u32),
            ),
        );
        __start = child;
        if (__len - 2) / 2 < child {
            break;
        }
        // recompute the child based off of the updated parent
        child = 2i32.wrapping_mul(child).wrapping_add(1);
        child = child.wrapping_add(EnumIndexComparator::<GlobalDictionary>::internal_call_u32_u32_6691e(
            __comp,
            __first.op_index(child).to_u32(),
            __first.op_index(child.wrapping_add(1)).to_u32(),
        ) as i32);
        // check if we are in heap-order
        if EnumIndexComparator::<GlobalDictionary>::internal_call_u32_u32_6691e(
            __comp,
            __first.op_index(child).to_u32(),
            top,
        ) {
            break;
        }
    }
    AtomicSlot_Reference::op_assign(&mut __first.op_index(__start), top);
}

#[inline]
pub unsafe fn __sift_down_f0fa(
    __first: AtomicSlot,
    __comp: *mut EnumIndexComparator<NameDictionary>,
    __len: i32,
    mut __start: i32,
) {
    // left-child of __start is at 2 * __start + 1
    // right-child of __start is at 2 * __start + 2
    let mut child = __start;
    if __len < 2 || (__len - 2) / 2 < child {
        return;
    }
    child = 2i32.wrapping_mul(child).wrapping_add(1);
    // right-child exists and is greater than left-child
    child = child.wrapping_add(EnumIndexComparator::<NameDictionary>::internal_call_u32_u32_9a3f6(
        __comp,
        __first.op_index(child).to_u32(),
        __first.op_index(child.wrapping_add(1)).to_u32(),
    ) as i32);
    // check if we are in heap-order
    if EnumIndexComparator::<NameDictionary>::internal_call_u32_u32_9a3f6(
        __comp,
        __first.op_index(child).to_u32(),
        __first.op_index(__start).to_u32(),
    ) {
        // we are, __start is larger than its largest child
        return;
    }
    let top = _IterOps__ClassicAlgPolicy::__iter_move_AtomicSlot_ref(
        __first.base.internal_op_add_u32_const_32ef9(__start as u32),
    )
    .to_u32();
    loop {
        // we are not in heap-order, swap the parent with its largest child
        AtomicSlot_Reference::op_assign_Reference_ref(
            &mut __first.op_index(__start),
            _IterOps__ClassicAlgPolicy::__iter_move_AtomicSlot_ref(
                __first.base.internal_op_add_u32_const_32ef9(child as u32),
            ),
        );
        __start = child;
        if (__len - 2) / 2 < child {
            break;
        }
        // recompute the child based off of the updated parent
        child = 2i32.wrapping_mul(child).wrapping_add(1);
        child = child.wrapping_add(EnumIndexComparator::<NameDictionary>::internal_call_u32_u32_9a3f6(
            __comp,
            __first.op_index(child).to_u32(),
            __first.op_index(child.wrapping_add(1)).to_u32(),
        ) as i32);
        // check if we are in heap-order
        if EnumIndexComparator::<NameDictionary>::internal_call_u32_u32_9a3f6(
            __comp,
            __first.op_index(child).to_u32(),
            top,
        ) {
            break;
        }
    }
    AtomicSlot_Reference::op_assign(&mut __first.op_index(__start), top);
}

#[inline]
pub unsafe fn __sift_down__RangeAlgPolicy_3019(
    __first: *mut LoopInfo,
    __comp: *mut _ProjectedPred_less_member,
    __len: isize,
    mut __start: isize,
) {
    // left-child of __start is at 2 * __start + 1
    // right-child of __start is at 2 * __start + 2
    let mut child = __start;
    if __len < 2 || (__len - 2) / 2 < child {
        return;
    }
    child = 2isize.wrapping_mul(child).wrapping_add(1);
    if child.wrapping_add(1) < __len
        && _ProjectedPred_less_member::call_LoopInfo_ref_LoopInfo_ref(
            __comp,
            __first.offset(child),
            __first.offset(child.wrapping_add(1)),
        )
    {
        // right-child exists and is greater than left-child
        child = child.wrapping_add(1);
    }
    // check if we are in heap-order
    if _ProjectedPred_less_member::call_LoopInfo_ref_LoopInfo_ref(
        __comp,
        __first.offset(child),
        __first.offset(__start),
    ) {
        // we are, __start is larger than its largest child
        return;
    }
    rt::local!(top, LoopInfo);
    LoopInfo::ctor(
        top,
        _IterOps__RangeAlgPolicy::__iter_move.__iter_move_call_T_const_73_eb93f::<LoopInfo>(__first.offset(__start)),
    );
    loop {
        // we are not in heap-order, swap the parent with its largest child
        LoopInfo::op_assign(
            __first.offset(__start),
            _IterOps__RangeAlgPolicy::__iter_move.__iter_move_call_T_const_73_eb93f::<LoopInfo>(__first.offset(child)),
        );
        __start = child;
        if (__len - 2) / 2 < child {
            break;
        }
        // recompute the child based off of the updated parent
        child = 2isize.wrapping_mul(child).wrapping_add(1);
        if child.wrapping_add(1) < __len
            && _ProjectedPred_less_member::call_LoopInfo_ref_LoopInfo_ref(
                __comp,
                __first.offset(child),
                __first.offset(child.wrapping_add(1)),
            )
        {
            // right-child exists and is greater than left-child
            child = child.wrapping_add(1);
        }
        // check if we are in heap-order
        if _ProjectedPred_less_member::call_LoopInfo_ref_LoopInfo_ref(__comp, __first.offset(child), top) {
            break;
        }
    }
    LoopInfo::op_assign(__first.offset(__start), top);
}

#[inline]
pub unsafe fn __sift_down__RangeAlgPolicy_39ed(
    __first: *mut i32,
    __comp: *mut greater<i32>,
    __len: isize,
    mut __start: isize,
) {
    // left-child of __start is at 2 * __start + 1
    // right-child of __start is at 2 * __start + 2
    let mut child = __start;
    if __len < 2 || (__len - 2) / 2 < child {
        return;
    }
    child = 2isize.wrapping_mul(child).wrapping_add(1);
    if child.wrapping_add(1) < __len
        && (*__comp).call_i32_ref(*__first.offset(child), *__first.offset(child.wrapping_add(1)))
    {
        // right-child exists and is greater than left-child
        child = child.wrapping_add(1);
    }
    // check if we are in heap-order
    if (*__comp).call_i32_ref(*__first.offset(child), *__first.offset(__start)) {
        // we are, __start is larger than its largest child
        return;
    }
    let top = *_IterOps__RangeAlgPolicy::__iter_move.__iter_move_call_T_const_73_eb93f::<i32>(__first.offset(__start));
    loop {
        // we are not in heap-order, swap the parent with its largest child
        *__first.offset(__start) =
            *_IterOps__RangeAlgPolicy::__iter_move.__iter_move_call_T_const_73_eb93f::<i32>(__first.offset(child));
        __start = child;
        if (__len - 2) / 2 < child {
            break;
        }
        // recompute the child based off of the updated parent
        child = 2isize.wrapping_mul(child).wrapping_add(1);
        if child.wrapping_add(1) < __len
            && (*__comp).call_i32_ref(*__first.offset(child), *__first.offset(child.wrapping_add(1)))
        {
            // right-child exists and is greater than left-child
            child = child.wrapping_add(1);
        }
        // check if we are in heap-order
        if (*__comp).call_i32_ref(*__first.offset(child), top) {
            break;
        }
    }
    *__first.offset(__start) = top;
}

#[inline]
pub unsafe fn __sift_down__RangeAlgPolicy_b8c1(
    __first: *mut i32,
    __comp: *mut greater<i32>,
    __len: isize,
    mut __start: isize,
) {
    // left-child of __start is at 2 * __start + 1
    // right-child of __start is at 2 * __start + 2
    let mut child = __start;
    if __len < 2 || (__len - 2) / 2 < child {
        return;
    }
    child = 2isize.wrapping_mul(child).wrapping_add(1);
    // right-child exists and is greater than left-child
    child = child
        .wrapping_add((*__comp).call_i32_ref(*__first.offset(child), *__first.offset(child.wrapping_add(1))) as isize);
    // check if we are in heap-order
    if (*__comp).call_i32_ref(*__first.offset(child), *__first.offset(__start)) {
        // we are, __start is larger than its largest child
        return;
    }
    let top = *_IterOps__RangeAlgPolicy::__iter_move.__iter_move_call_T_const_73_eb93f::<i32>(__first.offset(__start));
    loop {
        // we are not in heap-order, swap the parent with its largest child
        *__first.offset(__start) =
            *_IterOps__RangeAlgPolicy::__iter_move.__iter_move_call_T_const_73_eb93f::<i32>(__first.offset(child));
        __start = child;
        if (__len - 2) / 2 < child {
            break;
        }
        // recompute the child based off of the updated parent
        child = 2isize.wrapping_mul(child).wrapping_add(1);
        child = child.wrapping_add(
            (*__comp).call_i32_ref(*__first.offset(child), *__first.offset(child.wrapping_add(1))) as isize,
        );
        // check if we are in heap-order
        if (*__comp).call_i32_ref(*__first.offset(child), top) {
            break;
        }
    }
    *__first.offset(__start) = top;
}

#[inline]
pub unsafe fn __floyd_sift_down_a82a(
    __first: *mut FastIterateArray_Entry,
    __comp: *mut FastIterateArray_Lambda,
    __len: isize,
) -> *mut FastIterateArray_Entry {
    let mut hole = __first;
    let mut child_i = __first;
    let mut child: isize = 0;
    loop {
        child_i = child_i.offset(child.wrapping_add(1));
        child = 2isize.wrapping_mul(child).wrapping_add(1);
        if child.wrapping_add(1) < __len && FastIterateArray_Lambda::call(__comp, *child_i, *child_i.add(1)) {
            // right-child exists and is greater than left-child
            child_i = child_i.add(1);
            child = child.wrapping_add(1);
        }
        // swap __hole with its largest child
        *hole = *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<FastIterateArray_Entry>(child_i);
        hole = child_i;
        // if __hole is now a leaf, we're done
        if child > __len.wrapping_sub(2) / 2 {
            return hole;
        }
    }
}

#[inline]
pub unsafe fn __floyd_sift_down_e188(
    __first: __deque_iterator_31f5,
    __comp: *mut OptimizingCompileOutputQueue_InstallGeneratedBuiltins_Lambda,
    __len: isize,
) -> __deque_iterator_31f5 {
    let mut hole = __first;
    let mut child_i = __first;
    let mut child: isize = 0;
    loop {
        __deque_iterator_31f5::op_add_assign::<64>(&raw mut child_i, child.wrapping_add(1));
        child = 2isize.wrapping_mul(child).wrapping_add(1);
        if child.wrapping_add(1) < __len
            && OptimizingCompileOutputQueue_InstallGeneratedBuiltins_Lambda::call(
                __comp,
                *child_i.op_deref(),
                *child_i.op_add::<64>(1).op_deref(),
            )
        {
            // right-child exists and is greater than left-child
            __deque_iterator_31f5::__Cr_op_inc_f0405::<64>(&raw mut child_i);
            child = child.wrapping_add(1);
        }
        // swap __hole with its largest child
        *hole.op_deref() = *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_c7bf3::<TurbofanCompilationJob>(child_i);
        hole = child_i;
        // if __hole is now a leaf, we're done
        if child > __len.wrapping_sub(2) / 2 {
            return hole;
        }
    }
}

#[inline]
pub unsafe fn __floyd_sift_down_7c7d(
    __first: __deque_iterator_933d,
    __comp: *mut CodeGenerator_AssembleCode_Lambda,
    __len: isize,
) -> __deque_iterator_933d {
    let mut hole = __first;
    let mut child_i = __first;
    let mut child: isize = 0;
    loop {
        __deque_iterator_933d::op_add_assign::<64>(&raw mut child_i, child.wrapping_add(1));
        child = 2isize.wrapping_mul(child).wrapping_add(1);
        if child.wrapping_add(1) < __len
            && CodeGenerator_AssembleCode_Lambda::call(__comp, *child_i.op_deref(), *child_i.op_add::<64>(1).op_deref())
        {
            // right-child exists and is greater than left-child
            __deque_iterator_933d::__Cr_op_inc_f0405::<64>(&raw mut child_i);
            child = child.wrapping_add(1);
        }
        // swap __hole with its largest child
        *hole.op_deref() = *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_c7bf3::<DeoptimizationExit>(child_i);
        hole = child_i;
        // if __hole is now a leaf, we're done
        if child > __len.wrapping_sub(2) / 2 {
            return hole;
        }
    }
}

#[inline]
pub unsafe fn __floyd_sift_down_adb0(
    __first: *mut *const TemplateHashMapEntry_d008,
    __comp: *mut PendingDependencies_InstallAllPredictable_Lambda,
    __len: isize,
) -> *mut *const TemplateHashMapEntry_d008 {
    let mut hole = __first;
    let mut child_i = __first;
    let mut child: isize = 0;
    loop {
        child_i = child_i.offset(child.wrapping_add(1));
        child = 2isize.wrapping_mul(child).wrapping_add(1);
        if child.wrapping_add(1) < __len
            && PendingDependencies_InstallAllPredictable_Lambda::call(__comp, *child_i, *child_i.add(1))
        {
            // right-child exists and is greater than left-child
            child_i = child_i.add(1);
            child = child.wrapping_add(1);
        }
        // swap __hole with its largest child
        *hole = *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<*const TemplateHashMapEntry_d008>(child_i);
        hole = child_i;
        // if __hole is now a leaf, we're done
        if child > __len.wrapping_sub(2) / 2 {
            return hole;
        }
    }
}

#[inline]
pub unsafe fn __floyd_sift_down_beb7(
    __first: *mut i32,
    __comp: *mut GraphBuilder_Run_Lambda,
    __len: isize,
) -> *mut i32 {
    let mut hole = __first;
    let mut child_i = __first;
    let mut child: isize = 0;
    loop {
        child_i = child_i.offset(child.wrapping_add(1));
        child = 2isize.wrapping_mul(child).wrapping_add(1);
        if child.wrapping_add(1) < __len
            && GraphBuilder_Run_Lambda::call(__comp, *child_i as usize, *child_i.add(1) as usize)
        {
            // right-child exists and is greater than left-child
            child_i = child_i.add(1);
            child = child.wrapping_add(1);
        }
        // swap __hole with its largest child
        *hole = *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<i32>(child_i);
        hole = child_i;
        // if __hole is now a leaf, we're done
        if child > __len.wrapping_sub(2) / 2 {
            return hole;
        }
    }
}

#[inline]
pub unsafe fn __floyd_sift_down_831a(
    __first: *mut pair<usize, u32>,
    __comp: *mut op_shl_Lambda_307,
    __len: isize,
) -> *mut pair<usize, u32> {
    let mut hole = __first;
    let mut child_i = __first;
    let mut child: isize = 0;
    loop {
        child_i = child_i.offset(child.wrapping_add(1));
        child = 2isize.wrapping_mul(child).wrapping_add(1);
        if child.wrapping_add(1) < __len && op_shl_Lambda_307::call(__comp, *child_i, *child_i.add(1)) {
            // right-child exists and is greater than left-child
            child_i = child_i.add(1);
            child = child.wrapping_add(1);
        }
        // swap __hole with its largest child
        pair::<usize, u32>::__Cr_op_assign_T_a1b69(
            hole,
            _IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<pair<usize, u32>>(child_i),
        );
        hole = child_i;
        // if __hole is now a leaf, we're done
        if child > __len.wrapping_sub(2) / 2 {
            return hole;
        }
    }
}

#[inline]
pub unsafe fn __floyd_sift_down_a356(
    __first: *mut pair<*const rt::c_void, *const rt::c_void>,
    __comp: *mut TracedHandles_GetNodeBounds_Lambda,
    __len: isize,
) -> *mut pair<*const rt::c_void, *const rt::c_void> {
    let mut hole = __first;
    let mut child_i = __first;
    let mut child: isize = 0;
    loop {
        child_i = child_i.offset(child.wrapping_add(1));
        child = 2isize.wrapping_mul(child).wrapping_add(1);
        if child.wrapping_add(1) < __len
            && TracedHandles_GetNodeBounds_Lambda::call_b8ca(__comp, *child_i, *child_i.add(1))
        {
            // right-child exists and is greater than left-child
            child_i = child_i.add(1);
            child = child.wrapping_add(1);
        }
        // swap __hole with its largest child
        pair::<*const rt::c_void, *const rt::c_void>::__Cr_op_assign_T_a1b69(
            hole,
            _IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<pair<*const rt::c_void, *const rt::c_void>>(
                child_i,
            ),
        );
        hole = child_i;
        // if __hole is now a leaf, we're done
        if child > __len.wrapping_sub(2) / 2 {
            return hole;
        }
    }
}

#[inline]
pub unsafe fn __floyd_sift_down_0ba8(
    __first: *mut *mut BasePage,
    __comp: *mut PrepareForSweepVisitor_VisitNormalPageSpace_Lambda_927,
    __len: isize,
) -> *mut *mut BasePage {
    let mut hole = __first;
    let mut child_i = __first;
    let mut child: isize = 0;
    loop {
        child_i = child_i.offset(child.wrapping_add(1));
        child = 2isize.wrapping_mul(child).wrapping_add(1);
        if child.wrapping_add(1) < __len
            && PrepareForSweepVisitor_VisitNormalPageSpace_Lambda_927::call(__comp, *child_i, *child_i.add(1))
        {
            // right-child exists and is greater than left-child
            child_i = child_i.add(1);
            child = child.wrapping_add(1);
        }
        // swap __hole with its largest child
        *hole = *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<*mut BasePage>(child_i);
        hole = child_i;
        // if __hole is now a leaf, we're done
        if child > __len.wrapping_sub(2) / 2 {
            return hole;
        }
    }
}

#[inline]
pub unsafe fn __floyd_sift_down_d2df(
    __first: *mut pair<usize, *mut NormalPage>,
    __comp: *mut MarkCompactCollector_CollectEvacuationCandidates_Lambda,
    __len: isize,
) -> *mut pair<usize, *mut NormalPage> {
    let mut hole = __first;
    let mut child_i = __first;
    let mut child: isize = 0;
    loop {
        child_i = child_i.offset(child.wrapping_add(1));
        child = 2isize.wrapping_mul(child).wrapping_add(1);
        if child.wrapping_add(1) < __len
            && MarkCompactCollector_CollectEvacuationCandidates_Lambda::call(__comp, *child_i, *child_i.add(1))
        {
            // right-child exists and is greater than left-child
            child_i = child_i.add(1);
            child = child.wrapping_add(1);
        }
        // swap __hole with its largest child
        pair::<usize, *mut NormalPage>::__Cr_op_assign_T_a1b69(
            hole,
            _IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<pair<usize, *mut NormalPage>>(child_i),
        );
        hole = child_i;
        // if __hole is now a leaf, we're done
        if child > __len.wrapping_sub(2) / 2 {
            return hole;
        }
    }
}

#[inline]
pub unsafe fn __floyd_sift_down_f375(
    __first: *mut ObjectStats_ObjectData,
    __comp: *mut ObjectStats_PrintJSON_Lambda_call_vector_ObjectData_Lambda,
    __len: isize,
) -> *mut ObjectStats_ObjectData {
    let mut hole = __first;
    let mut child_i = __first;
    let mut child: isize = 0;
    loop {
        child_i = child_i.offset(child.wrapping_add(1));
        child = 2isize.wrapping_mul(child).wrapping_add(1);
        if child.wrapping_add(1) < __len
            && ObjectStats_PrintJSON_Lambda_call_vector_ObjectData_Lambda::call(__comp, child_i, child_i.add(1))
        {
            // right-child exists and is greater than left-child
            child_i = child_i.add(1);
            child = child.wrapping_add(1);
        }
        // swap __hole with its largest child
        *hole = *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<ObjectStats_ObjectData>(child_i);
        hole = child_i;
        // if __hole is now a leaf, we're done
        if child > __len.wrapping_sub(2) / 2 {
            return hole;
        }
    }
}

#[inline]
pub unsafe fn __floyd_sift_down_8297(
    __first: *mut *mut ControlNode,
    __comp: *mut HighestPostDominatingHole_16_Lambda,
    __len: isize,
) -> *mut *mut ControlNode {
    let mut hole = __first;
    let mut child_i = __first;
    let mut child: isize = 0;
    loop {
        child_i = child_i.offset(child.wrapping_add(1));
        child = 2isize.wrapping_mul(child).wrapping_add(1);
        if child.wrapping_add(1) < __len && HighestPostDominatingHole_16_Lambda::call(__comp, *child_i, *child_i.add(1))
        {
            // right-child exists and is greater than left-child
            child_i = child_i.add(1);
            child = child.wrapping_add(1);
        }
        // swap __hole with its largest child
        *hole = *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<*mut ControlNode>(child_i);
        hole = child_i;
        // if __hole is now a leaf, we're done
        if child > __len.wrapping_sub(2) / 2 {
            return hole;
        }
    }
}

#[inline]
pub unsafe fn __floyd_sift_down_200e(__first: AtomicSlot, __comp: *mut SortIndices_Lambda, __len: i32) -> AtomicSlot {
    let mut hole = __first;
    let mut child_i = __first;
    let mut child: i32 = 0;
    loop {
        SlotBase_AtomicSlot_u32_4::op_add_assign::<{ internal_kSlotDataSize_4d82c }>(
            &raw mut child_i as *mut SlotBase_AtomicSlot_u32_4,
            child.wrapping_add(1) as u32,
        );
        child = 2i32.wrapping_mul(child).wrapping_add(1);
        if child.wrapping_add(1) < __len
            && SortIndices_Lambda::call(
                __comp,
                child_i.op_deref().to_u32(),
                child_i.base.internal_op_add_u32_const_32ef9(1).op_deref().to_u32(),
            )
        {
            // right-child exists and is greater than left-child
            SlotBase_AtomicSlot_u32_4::op_inc::<{ internal_kSlotDataSize_4d82c }>(
                &raw mut child_i as *mut SlotBase_AtomicSlot_u32_4,
            );
            child = child.wrapping_add(1);
        }
        // swap __hole with its largest child
        AtomicSlot_Reference::op_assign_Reference_ref(
            &mut hole.op_deref(),
            _IterOps__ClassicAlgPolicy::__iter_move_AtomicSlot_ref(child_i),
        );
        hole = child_i;
        // if __hole is now a leaf, we're done
        if child > __len.wrapping_sub(2) / 2 {
            return hole;
        }
    }
}

#[inline]
pub unsafe fn __floyd_sift_down_be7c(
    __first: *mut Handle<String_>,
    __comp: *mut Module_GetModuleNamespace_Lambda,
    __len: isize,
) -> *mut Handle<String_> {
    let mut hole = __first;
    let mut child_i = __first;
    let mut child: isize = 0;
    loop {
        child_i = child_i.offset(child.wrapping_add(1));
        child = 2isize.wrapping_mul(child).wrapping_add(1);
        if child.wrapping_add(1) < __len && Module_GetModuleNamespace_Lambda::call(__comp, *child_i, *child_i.add(1)) {
            // right-child exists and is greater than left-child
            child_i = child_i.add(1);
            child = child.wrapping_add(1);
        }
        // swap __hole with its largest child
        *hole = *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<Handle<String_>>(child_i);
        hole = child_i;
        // if __hole is now a leaf, we're done
        if child > __len.wrapping_sub(2) / 2 {
            return hole;
        }
    }
}

#[inline]
pub unsafe fn __floyd_sift_down_f336(
    __first: *mut *mut Variable,
    __comp: *mut CollectScopeTree_Lambda,
    __len: isize,
) -> *mut *mut Variable {
    let mut hole = __first;
    let mut child_i = __first;
    let mut child: isize = 0;
    loop {
        child_i = child_i.offset(child.wrapping_add(1));
        child = 2isize.wrapping_mul(child).wrapping_add(1);
        if child.wrapping_add(1) < __len && CollectScopeTree_Lambda::call(__comp, *child_i, *child_i.add(1)) {
            // right-child exists and is greater than left-child
            child_i = child_i.add(1);
            child = child.wrapping_add(1);
        }
        // swap __hole with its largest child
        *hole = *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<*mut Variable>(child_i);
        hole = child_i;
        // if __hole is now a leaf, we're done
        if child > __len.wrapping_sub(2) / 2 {
            return hole;
        }
    }
}

#[inline]
pub unsafe fn __floyd_sift_down_77d0(
    __first: __wrap_iter<*mut u32>,
    __comp: *mut Serializer_OptimizeBackReferences_Lambda,
    __len: isize,
) -> __wrap_iter<*mut u32> {
    let mut hole = __first;
    let mut child_i = __first;
    let mut child: isize = 0;
    loop {
        __wrap_iter::<*mut u32>::__Cr_op_add_assign_isize_e160d(&raw mut child_i, child.wrapping_add(1));
        child = 2isize.wrapping_mul(child).wrapping_add(1);
        if child.wrapping_add(1) < __len
            && Serializer_OptimizeBackReferences_Lambda::call(
                __comp,
                *child_i.op_deref(),
                *child_i.__Cr_op_add_isize_const_972f5(1).op_deref(),
            )
        {
            // right-child exists and is greater than left-child
            __wrap_iter::<*mut u32>::__Cr_op_inc_0be8d(&raw mut child_i);
            child = child.wrapping_add(1);
        }
        // swap __hole with its largest child
        *hole.op_deref() = *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_d367d::<u32>(child_i);
        hole = child_i;
        // if __hole is now a leaf, we're done
        if child > __len.wrapping_sub(2) / 2 {
            return hole;
        }
    }
}

#[inline]
pub unsafe fn __floyd_sift_down_7f96(
    __first: *mut *mut Cluster,
    __comp: *mut BuiltinsSorter_SortClusters_Lambda_144,
    __len: isize,
) -> *mut *mut Cluster {
    let mut hole = __first;
    let mut child_i = __first;
    let mut child: isize = 0;
    loop {
        child_i = child_i.offset(child.wrapping_add(1));
        child = 2isize.wrapping_mul(child).wrapping_add(1);
        if child.wrapping_add(1) < __len
            && BuiltinsSorter_SortClusters_Lambda_144::call(__comp, *child_i, *child_i.add(1))
        {
            // right-child exists and is greater than left-child
            child_i = child_i.add(1);
            child = child.wrapping_add(1);
        }
        // swap __hole with its largest child
        *hole = *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<*mut Cluster>(child_i);
        hole = child_i;
        // if __hole is now a leaf, we're done
        if child > __len.wrapping_sub(2) / 2 {
            return hole;
        }
    }
}

#[inline]
pub unsafe fn __floyd_sift_down_f23f(
    __first: *mut BuiltinsSorter_BuiltinDensitySlot,
    __comp: *mut BuiltinsSorter_InitializeClusters_Lambda,
    __len: isize,
) -> *mut BuiltinsSorter_BuiltinDensitySlot {
    let mut hole = __first;
    let mut child_i = __first;
    let mut child: isize = 0;
    loop {
        child_i = child_i.offset(child.wrapping_add(1));
        child = 2isize.wrapping_mul(child).wrapping_add(1);
        if child.wrapping_add(1) < __len
            && BuiltinsSorter_InitializeClusters_Lambda::call(__comp, *child_i, *child_i.add(1))
        {
            // right-child exists and is greater than left-child
            child_i = child_i.add(1);
            child = child.wrapping_add(1);
        }
        // swap __hole with its largest child
        *hole = *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<BuiltinsSorter_BuiltinDensitySlot>(child_i);
        hole = child_i;
        // if __hole is now a leaf, we're done
        if child > __len.wrapping_sub(2) / 2 {
            return hole;
        }
    }
}

#[inline]
pub unsafe fn __floyd_sift_down_4f7f(
    __first: *mut LiftoffStackSlots_Slot,
    __comp: *mut LiftoffStackSlots_SortInPushOrder_Lambda,
    __len: isize,
) -> *mut LiftoffStackSlots_Slot {
    let mut hole = __first;
    let mut child_i = __first;
    let mut child: isize = 0;
    loop {
        child_i = child_i.offset(child.wrapping_add(1));
        child = 2isize.wrapping_mul(child).wrapping_add(1);
        if child.wrapping_add(1) < __len
            && LiftoffStackSlots_SortInPushOrder_Lambda::call(__comp, child_i, child_i.add(1))
        {
            // right-child exists and is greater than left-child
            child_i = child_i.add(1);
            child = child.wrapping_add(1);
        }
        // swap __hole with its largest child
        *hole = *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<LiftoffStackSlots_Slot>(child_i);
        hole = child_i;
        // if __hole is now a leaf, we're done
        if child > __len.wrapping_sub(2) / 2 {
            return hole;
        }
    }
}

#[inline]
pub unsafe fn __floyd_sift_down_100b(
    __first: *mut unique_ptr_WasmCode,
    __comp: *mut NativeModule_TransferNewOwnedCodeLocked_Lambda,
    __len: isize,
) -> *mut unique_ptr_WasmCode {
    let mut hole = __first;
    let mut child_i = __first;
    let mut child: isize = 0;
    loop {
        child_i = child_i.offset(child.wrapping_add(1));
        child = 2isize.wrapping_mul(child).wrapping_add(1);
        if child.wrapping_add(1) < __len
            && NativeModule_TransferNewOwnedCodeLocked_Lambda::call(__comp, *child_i, *child_i.add(1))
        {
            // right-child exists and is greater than left-child
            child_i = child_i.add(1);
            child = child.wrapping_add(1);
        }
        // swap __hole with its largest child
        unique_ptr_WasmCode::op_assign_unique_ptr_WasmCode_ref(
            hole,
            _IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<unique_ptr_WasmCode>(child_i),
        );
        hole = child_i;
        // if __hole is now a leaf, we're done
        if child > __len.wrapping_sub(2) / 2 {
            return hole;
        }
    }
}

#[inline]
pub unsafe fn __floyd_sift_down_7558(
    __first: *mut u32,
    __comp: *mut ExternalReferenceList_ctor_Lambda,
    __len: isize,
) -> *mut u32 {
    let mut hole = __first;
    let mut child_i = __first;
    let mut child: isize = 0;
    loop {
        child_i = child_i.offset(child.wrapping_add(1));
        child = 2isize.wrapping_mul(child).wrapping_add(1);
        if child.wrapping_add(1) < __len && ExternalReferenceList_ctor_Lambda::call(__comp, *child_i, *child_i.add(1)) {
            // right-child exists and is greater than left-child
            child_i = child_i.add(1);
            child = child.wrapping_add(1);
        }
        // swap __hole with its largest child
        *hole = *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<u32>(child_i);
        hole = child_i;
        // if __hole is now a leaf, we're done
        if child > __len.wrapping_sub(2) / 2 {
            return hole;
        }
    }
}

#[inline]
pub unsafe fn __floyd_sift_down_WasmCode_ptr_ptr<T: Copy>(
    __first: *mut *mut WasmCode,
    __comp: *mut WasmWrapperCache_Free_Lambda<T>,
    __len: isize,
) -> *mut *mut WasmCode {
    let mut hole = __first;
    let mut child_i = __first;
    let mut child: isize = 0;
    loop {
        child_i = child_i.offset(child.wrapping_add(1));
        child = 2isize.wrapping_mul(child).wrapping_add(1);
        if child.wrapping_add(1) < __len && WasmWrapperCache_Free_Lambda::<T>::call(__comp, *child_i, *child_i.add(1)) {
            // right-child exists and is greater than left-child
            child_i = child_i.add(1);
            child = child.wrapping_add(1);
        }
        // swap __hole with its largest child
        *hole = *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<*mut WasmCode>(child_i);
        hole = child_i;
        // if __hole is now a leaf, we're done
        if child > __len.wrapping_sub(2) / 2 {
            return hole;
        }
    }
}

#[inline]
pub unsafe fn __Cr___floyd_sift_down_T_fn_ref_isize_84_646e3<T: Copy>(
    __first: *mut T,
    __comp: *mut Option<unsafe fn(*const T, *const T) -> bool>,
    __len: isize,
) -> *mut T {
    let mut hole = __first;
    let mut child_i = __first;
    let mut child: isize = 0;
    loop {
        child_i = child_i.offset(child.wrapping_add(1));
        child = 2isize.wrapping_mul(child).wrapping_add(1);
        if child.wrapping_add(1) < __len && rt::known(*__comp)(child_i, child_i.add(1)) {
            // right-child exists and is greater than left-child
            child_i = child_i.add(1);
            child = child.wrapping_add(1);
        }
        // swap __hole with its largest child
        *hole = *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<T>(child_i);
        hole = child_i;
        // if __hole is now a leaf, we're done
        if child > __len.wrapping_sub(2) / 2 {
            return hole;
        }
    }
}

#[inline]
pub unsafe fn __floyd_sift_down_bf91(
    __first: *mut BreakLocation,
    __comp: *mut Option<unsafe fn(*const BreakLocation, *const BreakLocation) -> bool>,
    __len: isize,
) -> *mut BreakLocation {
    let mut hole = __first;
    let mut child_i = __first;
    let mut child: isize = 0;
    loop {
        child_i = child_i.offset(child.wrapping_add(1));
        child = 2isize.wrapping_mul(child).wrapping_add(1);
        if child.wrapping_add(1) < __len && rt::known(*__comp)(child_i, child_i.add(1)) {
            // right-child exists and is greater than left-child
            child_i = child_i.add(1);
            child = child.wrapping_add(1);
        }
        // swap __hole with its largest child
        BreakLocation::op_assign(
            hole,
            _IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<BreakLocation>(child_i),
        );
        hole = child_i;
        // if __hole is now a leaf, we're done
        if child > __len.wrapping_sub(2) / 2 {
            return hole;
        }
    }
}

#[inline]
pub unsafe fn __Cr___floyd_sift_down_T_fn_ref_isize_84_7f87b<T: Copy>(
    __first: *mut *mut T,
    __comp: *mut Option<unsafe fn(*const T, *const T) -> bool>,
    __len: isize,
) -> *mut *mut T {
    let mut hole = __first;
    let mut child_i = __first;
    let mut child: isize = 0;
    loop {
        child_i = child_i.offset(child.wrapping_add(1));
        child = 2isize.wrapping_mul(child).wrapping_add(1);
        if child.wrapping_add(1) < __len && rt::known(*__comp)(*child_i, *child_i.add(1)) {
            // right-child exists and is greater than left-child
            child_i = child_i.add(1);
            child = child.wrapping_add(1);
        }
        // swap __hole with its largest child
        *hole = *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<*mut T>(child_i);
        hole = child_i;
        // if __hole is now a leaf, we're done
        if child > __len.wrapping_sub(2) / 2 {
            return hole;
        }
    }
}

#[inline]
pub unsafe fn __Cr___floyd_sift_down_T_fn_ref_isize_84_09da1<T: Copy>(
    __first: *mut T,
    __comp: *mut Option<unsafe fn(T, T) -> bool>,
    __len: isize,
) -> *mut T {
    let mut hole = __first;
    let mut child_i = __first;
    let mut child: isize = 0;
    loop {
        child_i = child_i.offset(child.wrapping_add(1));
        child = 2isize.wrapping_mul(child).wrapping_add(1);
        if child.wrapping_add(1) < __len && rt::known(*__comp)(*child_i, *child_i.add(1)) {
            // right-child exists and is greater than left-child
            child_i = child_i.add(1);
            child = child.wrapping_add(1);
        }
        // swap __hole with its largest child
        *hole = *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<T>(child_i);
        hole = child_i;
        // if __hole is now a leaf, we're done
        if child > __len.wrapping_sub(2) / 2 {
            return hole;
        }
    }
}

#[inline]
pub unsafe fn __floyd_sift_down_00fe(
    __first: UnalignedSlot<f64>,
    __comp: *mut Option<unsafe fn(f64, f64) -> bool>,
    __len: i32,
) -> UnalignedSlot<f64> {
    let mut hole = __first;
    let mut child_i = __first;
    let mut child: i32 = 0;
    loop {
        SlotBase_UnalignedSlot_f64_f64_1::op_add_assign::<
            { SlotBase_UnalignedSlot_f64_f64_1::internal_kSlotDataSize_ae627 },
        >(&raw mut child_i as *mut SlotBase_UnalignedSlot_f64_f64_1, child.wrapping_add(1) as u32);
        child = 2i32.wrapping_mul(child).wrapping_add(1);
        if child.wrapping_add(1) < __len && rt::known(*__comp)(child_i.op_deref().to_f64(), child_i.base.internal_op_add_u32_const_e0e13::<{ SlotBase_UnalignedSlot_f64_f64_1::internal_kSlotDataSize_ae627 }>(1).op_deref().to_f64()) {
            // right-child exists and is greater than left-child
            SlotBase_UnalignedSlot_f64_f64_1::op_inc::<{ SlotBase_UnalignedSlot_f64_f64_1::internal_kSlotDataSize_ae627 }>(&raw mut child_i as *mut SlotBase_UnalignedSlot_f64_f64_1);
            child = child.wrapping_add(1);
        }
        // swap __hole with its largest child
        UnalignedSlot_Reference::<f64>::op_assign_Reference_ref(
            &mut hole.op_deref(),
            _IterOps__ClassicAlgPolicy::__iter_move_129::<f64>(child_i),
        );
        hole = child_i;
        // if __hole is now a leaf, we're done
        if child > __len.wrapping_sub(2) / 2 {
            return hole;
        }
    }
}

#[inline]
pub unsafe fn __floyd_sift_down_bd3a(
    __first: UnalignedSlot<f32>,
    __comp: *mut Option<unsafe fn(f32, f32) -> bool>,
    __len: i32,
) -> UnalignedSlot<f32> {
    let mut hole = __first;
    let mut child_i = __first;
    let mut child: i32 = 0;
    loop {
        SlotBase_UnalignedSlot_f32_f32_1::op_add_assign::<
            { SlotBase_UnalignedSlot_f32_f32_1::internal_kSlotDataSize_f0f00 },
        >(&raw mut child_i as *mut SlotBase_UnalignedSlot_f32_f32_1, child.wrapping_add(1) as u32);
        child = 2i32.wrapping_mul(child).wrapping_add(1);
        if child.wrapping_add(1) < __len && rt::known(*__comp)(child_i.op_deref().to_f32(), child_i.base.internal_op_add_u32_const_e0e13::<{ SlotBase_UnalignedSlot_f32_f32_1::internal_kSlotDataSize_f0f00 }>(1).op_deref().to_f32()) {
            // right-child exists and is greater than left-child
            SlotBase_UnalignedSlot_f32_f32_1::op_inc::<{ SlotBase_UnalignedSlot_f32_f32_1::internal_kSlotDataSize_f0f00 }>(&raw mut child_i as *mut SlotBase_UnalignedSlot_f32_f32_1);
            child = child.wrapping_add(1);
        }
        // swap __hole with its largest child
        UnalignedSlot_Reference::<f32>::op_assign_Reference_ref(
            &mut hole.op_deref(),
            _IterOps__ClassicAlgPolicy::__iter_move_129::<f32>(child_i),
        );
        hole = child_i;
        // if __hole is now a leaf, we're done
        if child > __len.wrapping_sub(2) / 2 {
            return hole;
        }
    }
}

#[inline]
pub unsafe fn __floyd_sift_down_cebb(
    __first: UnalignedSlot<i32>,
    __comp: *mut Option<unsafe fn(i32, i32) -> bool>,
    __len: i32,
) -> UnalignedSlot<i32> {
    let mut hole = __first;
    let mut child_i = __first;
    let mut child: i32 = 0;
    loop {
        SlotBase_UnalignedSlot_i32_i32_1::op_add_assign::<
            { SlotBase_UnalignedSlot_i32_i32_1::internal_kSlotDataSize_7e47e },
        >(&raw mut child_i as *mut SlotBase_UnalignedSlot_i32_i32_1, child.wrapping_add(1) as u32);
        child = 2i32.wrapping_mul(child).wrapping_add(1);
        if child.wrapping_add(1) < __len && rt::known(*__comp)(child_i.op_deref().to_i32(), child_i.base.internal_op_add_u32_const_e0e13::<{ SlotBase_UnalignedSlot_i32_i32_1::internal_kSlotDataSize_7e47e }>(1).op_deref().to_i32()) {
            // right-child exists and is greater than left-child
            SlotBase_UnalignedSlot_i32_i32_1::op_inc::<{ SlotBase_UnalignedSlot_i32_i32_1::internal_kSlotDataSize_7e47e }>(&raw mut child_i as *mut SlotBase_UnalignedSlot_i32_i32_1);
            child = child.wrapping_add(1);
        }
        // swap __hole with its largest child
        UnalignedSlot_Reference::<i32>::op_assign_Reference_ref(
            &mut hole.op_deref(),
            _IterOps__ClassicAlgPolicy::__iter_move_129::<i32>(child_i),
        );
        hole = child_i;
        // if __hole is now a leaf, we're done
        if child > __len.wrapping_sub(2) / 2 {
            return hole;
        }
    }
}

#[inline]
pub unsafe fn __floyd_sift_down_3599(
    __first: UnalignedSlot<isize>,
    __comp: *mut Option<unsafe fn(isize, isize) -> bool>,
    __len: i32,
) -> UnalignedSlot<isize> {
    let mut hole = __first;
    let mut child_i = __first;
    let mut child: i32 = 0;
    loop {
        SlotBase_UnalignedSlot_isize_isize_1::op_add_assign::<
            { SlotBase_UnalignedSlot_isize_isize_1::internal_kSlotDataSize_5a2a7 },
        >(&raw mut child_i as *mut SlotBase_UnalignedSlot_isize_isize_1, child.wrapping_add(1) as u32);
        child = 2i32.wrapping_mul(child).wrapping_add(1);
        if child.wrapping_add(1) < __len && rt::known(*__comp)(child_i.op_deref().to_isize(), child_i.base.internal_op_add_u32_const_e0e13::<{ SlotBase_UnalignedSlot_isize_isize_1::internal_kSlotDataSize_5a2a7 }>(1).op_deref().to_isize()) {
            // right-child exists and is greater than left-child
            SlotBase_UnalignedSlot_isize_isize_1::op_inc::<{ SlotBase_UnalignedSlot_isize_isize_1::internal_kSlotDataSize_5a2a7 }>(&raw mut child_i as *mut SlotBase_UnalignedSlot_isize_isize_1);
            child = child.wrapping_add(1);
        }
        // swap __hole with its largest child
        UnalignedSlot_Reference::<isize>::op_assign_Reference_ref(
            &mut hole.op_deref(),
            _IterOps__ClassicAlgPolicy::__iter_move_129::<isize>(child_i),
        );
        hole = child_i;
        // if __hole is now a leaf, we're done
        if child > __len.wrapping_sub(2) / 2 {
            return hole;
        }
    }
}

#[inline]
pub unsafe fn __floyd_sift_down_d87a(
    __first: UnalignedSlot<i16>,
    __comp: *mut Option<unsafe fn(i16, i16) -> bool>,
    __len: i32,
) -> UnalignedSlot<i16> {
    let mut hole = __first;
    let mut child_i = __first;
    let mut child: i32 = 0;
    loop {
        SlotBase_UnalignedSlot_i16_i16_1::op_add_assign::<
            { SlotBase_UnalignedSlot_i16_i16_1::internal_kSlotDataSize_76c95 },
        >(&raw mut child_i as *mut SlotBase_UnalignedSlot_i16_i16_1, child.wrapping_add(1) as u32);
        child = 2i32.wrapping_mul(child).wrapping_add(1);
        if child.wrapping_add(1) < __len && rt::known(*__comp)(child_i.op_deref().to_i16(), child_i.base.internal_op_add_u32_const_e0e13::<{ SlotBase_UnalignedSlot_i16_i16_1::internal_kSlotDataSize_76c95 }>(1).op_deref().to_i16()) {
            // right-child exists and is greater than left-child
            SlotBase_UnalignedSlot_i16_i16_1::op_inc::<{ SlotBase_UnalignedSlot_i16_i16_1::internal_kSlotDataSize_76c95 }>(&raw mut child_i as *mut SlotBase_UnalignedSlot_i16_i16_1);
            child = child.wrapping_add(1);
        }
        // swap __hole with its largest child
        UnalignedSlot_Reference::<i16>::op_assign_Reference_ref(
            &mut hole.op_deref(),
            _IterOps__ClassicAlgPolicy::__iter_move_129::<i16>(child_i),
        );
        hole = child_i;
        // if __hole is now a leaf, we're done
        if child > __len.wrapping_sub(2) / 2 {
            return hole;
        }
    }
}

#[inline]
pub unsafe fn __floyd_sift_down_8bfa(
    __first: UnalignedSlot<i8>,
    __comp: *mut Option<unsafe fn(i8, i8) -> bool>,
    __len: i32,
) -> UnalignedSlot<i8> {
    let mut hole = __first;
    let mut child_i = __first;
    let mut child: i32 = 0;
    loop {
        SlotBase_UnalignedSlot_i8_i8_1::op_add_assign::<{ SlotBase_UnalignedSlot_i8_i8_1::internal_kSlotDataSize_3de14 }>(
            &raw mut child_i as *mut SlotBase_UnalignedSlot_i8_i8_1,
            child.wrapping_add(1) as u32,
        );
        child = 2i32.wrapping_mul(child).wrapping_add(1);
        if child.wrapping_add(1) < __len && rt::known(*__comp)(child_i.op_deref().to_i8(), child_i.base.internal_op_add_u32_const_e0e13::<{ SlotBase_UnalignedSlot_i8_i8_1::internal_kSlotDataSize_3de14 }>(1).op_deref().to_i8()) {
            // right-child exists and is greater than left-child
            SlotBase_UnalignedSlot_i8_i8_1::op_inc::<{ SlotBase_UnalignedSlot_i8_i8_1::internal_kSlotDataSize_3de14 }>(&raw mut child_i as *mut SlotBase_UnalignedSlot_i8_i8_1);
            child = child.wrapping_add(1);
        }
        // swap __hole with its largest child
        UnalignedSlot_Reference::<i8>::op_assign_Reference_ref(
            &mut hole.op_deref(),
            _IterOps__ClassicAlgPolicy::__iter_move_129::<i8>(child_i),
        );
        hole = child_i;
        // if __hole is now a leaf, we're done
        if child > __len.wrapping_sub(2) / 2 {
            return hole;
        }
    }
}

#[inline]
pub unsafe fn __floyd_sift_down_ce3f(
    __first: UnalignedSlot<u8>,
    __comp: *mut Option<unsafe fn(u8, u8) -> bool>,
    __len: i32,
) -> UnalignedSlot<u8> {
    let mut hole = __first;
    let mut child_i = __first;
    let mut child: i32 = 0;
    loop {
        SlotBase_UnalignedSlot_u8_u8_1::op_add_assign::<{ SlotBase_UnalignedSlot_u8_u8_1::internal_kSlotDataSize_c4851 }>(
            &raw mut child_i as *mut SlotBase_UnalignedSlot_u8_u8_1,
            child.wrapping_add(1) as u32,
        );
        child = 2i32.wrapping_mul(child).wrapping_add(1);
        if child.wrapping_add(1) < __len && rt::known(*__comp)(child_i.op_deref().to_u8(), child_i.base.internal_op_add_u32_const_e0e13::<{ SlotBase_UnalignedSlot_u8_u8_1::internal_kSlotDataSize_c4851 }>(1).op_deref().to_u8()) {
            // right-child exists and is greater than left-child
            SlotBase_UnalignedSlot_u8_u8_1::op_inc::<{ SlotBase_UnalignedSlot_u8_u8_1::internal_kSlotDataSize_c4851 }>(&raw mut child_i as *mut SlotBase_UnalignedSlot_u8_u8_1);
            child = child.wrapping_add(1);
        }
        // swap __hole with its largest child
        UnalignedSlot_Reference::<u8>::op_assign_Reference_ref(
            &mut hole.op_deref(),
            _IterOps__ClassicAlgPolicy::__iter_move_129::<u8>(child_i),
        );
        hole = child_i;
        // if __hole is now a leaf, we're done
        if child > __len.wrapping_sub(2) / 2 {
            return hole;
        }
    }
}

#[inline]
pub unsafe fn __floyd_sift_down_04dd(
    __first: UnalignedSlot<u32>,
    __comp: *mut Option<unsafe fn(u32, u32) -> bool>,
    __len: i32,
) -> UnalignedSlot<u32> {
    let mut hole = __first;
    let mut child_i = __first;
    let mut child: i32 = 0;
    loop {
        SlotBase_UnalignedSlot_u32_u32_1::op_add_assign::<{ internal_kSlotDataSize_4d82c }>(
            &raw mut child_i as *mut SlotBase_UnalignedSlot_u32_u32_1,
            child.wrapping_add(1) as u32,
        );
        child = 2i32.wrapping_mul(child).wrapping_add(1);
        if child.wrapping_add(1) < __len
            && rt::known(*__comp)(
                child_i.op_deref().to_u32(),
                child_i.base.internal_op_add_u32_const_e0e13::<{ internal_kSlotDataSize_4d82c }>(1).op_deref().to_u32(),
            )
        {
            // right-child exists and is greater than left-child
            SlotBase_UnalignedSlot_u32_u32_1::op_inc::<{ internal_kSlotDataSize_4d82c }>(
                &raw mut child_i as *mut SlotBase_UnalignedSlot_u32_u32_1,
            );
            child = child.wrapping_add(1);
        }
        // swap __hole with its largest child
        UnalignedSlot_Reference::<u32>::op_assign_Reference_ref(
            &mut hole.op_deref(),
            _IterOps__ClassicAlgPolicy::__iter_move_129::<u32>(child_i),
        );
        hole = child_i;
        // if __hole is now a leaf, we're done
        if child > __len.wrapping_sub(2) / 2 {
            return hole;
        }
    }
}

#[inline]
pub unsafe fn __floyd_sift_down_f222(
    __first: UnalignedSlot<usize>,
    __comp: *mut Option<unsafe fn(usize, usize) -> bool>,
    __len: i32,
) -> UnalignedSlot<usize> {
    let mut hole = __first;
    let mut child_i = __first;
    let mut child: i32 = 0;
    loop {
        SlotBase_UnalignedSlot_usize_usize_1::op_add_assign::<{ internal_kSlotDataSize_e5c4a }>(
            &raw mut child_i as *mut SlotBase_UnalignedSlot_usize_usize_1,
            child.wrapping_add(1) as u32,
        );
        child = 2i32.wrapping_mul(child).wrapping_add(1);
        if child.wrapping_add(1) < __len
            && rt::known(*__comp)(
                child_i.op_deref().to_usize(),
                child_i
                    .base
                    .internal_op_add_u32_const_e0e13::<{ internal_kSlotDataSize_e5c4a }>(1)
                    .op_deref()
                    .to_usize(),
            )
        {
            // right-child exists and is greater than left-child
            SlotBase_UnalignedSlot_usize_usize_1::op_inc::<{ internal_kSlotDataSize_e5c4a }>(
                &raw mut child_i as *mut SlotBase_UnalignedSlot_usize_usize_1,
            );
            child = child.wrapping_add(1);
        }
        // swap __hole with its largest child
        UnalignedSlot_Reference::<usize>::op_assign_Reference_ref(
            &mut hole.op_deref(),
            _IterOps__ClassicAlgPolicy::__iter_move_129::<usize>(child_i),
        );
        hole = child_i;
        // if __hole is now a leaf, we're done
        if child > __len.wrapping_sub(2) / 2 {
            return hole;
        }
    }
}

#[inline]
pub unsafe fn __floyd_sift_down__ClassicAlgPolicy_fn_ref_f64_ptr(
    __first: *mut f64,
    __comp: *mut Option<unsafe fn(u16, u16) -> bool>,
    __len: isize,
) -> *mut f64 {
    let mut hole = __first;
    let mut child_i = __first;
    let mut child: isize = 0;
    loop {
        child_i = child_i.offset(child.wrapping_add(1));
        child = 2isize.wrapping_mul(child).wrapping_add(1);
        if child.wrapping_add(1) < __len
            && rt::known(*__comp)(rt::f64_to_u16(*child_i), rt::f64_to_u16(*child_i.add(1)))
        {
            // right-child exists and is greater than left-child
            child_i = child_i.add(1);
            child = child.wrapping_add(1);
        }
        // swap __hole with its largest child
        *hole = *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<f64>(child_i);
        hole = child_i;
        // if __hole is now a leaf, we're done
        if child > __len.wrapping_sub(2) / 2 {
            return hole;
        }
    }
}

#[inline]
pub unsafe fn __floyd_sift_down__ClassicAlgPolicy_fn_ref_f32_ptr(
    __first: *mut f32,
    __comp: *mut Option<unsafe fn(u16, u16) -> bool>,
    __len: isize,
) -> *mut f32 {
    let mut hole = __first;
    let mut child_i = __first;
    let mut child: isize = 0;
    loop {
        child_i = child_i.offset(child.wrapping_add(1));
        child = 2isize.wrapping_mul(child).wrapping_add(1);
        if child.wrapping_add(1) < __len
            && rt::known(*__comp)(rt::f32_to_u16(*child_i), rt::f32_to_u16(*child_i.add(1)))
        {
            // right-child exists and is greater than left-child
            child_i = child_i.add(1);
            child = child.wrapping_add(1);
        }
        // swap __hole with its largest child
        *hole = *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<f32>(child_i);
        hole = child_i;
        // if __hole is now a leaf, we're done
        if child > __len.wrapping_sub(2) / 2 {
            return hole;
        }
    }
}

#[inline]
pub unsafe fn __floyd_sift_down__ClassicAlgPolicy_fn_ref_i32_ptr(
    __first: *mut i32,
    __comp: *mut Option<unsafe fn(u16, u16) -> bool>,
    __len: isize,
) -> *mut i32 {
    let mut hole = __first;
    let mut child_i = __first;
    let mut child: isize = 0;
    loop {
        child_i = child_i.offset(child.wrapping_add(1));
        child = 2isize.wrapping_mul(child).wrapping_add(1);
        if child.wrapping_add(1) < __len && rt::known(*__comp)(*child_i as u16, *child_i.add(1) as u16) {
            // right-child exists and is greater than left-child
            child_i = child_i.add(1);
            child = child.wrapping_add(1);
        }
        // swap __hole with its largest child
        *hole = *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<i32>(child_i);
        hole = child_i;
        // if __hole is now a leaf, we're done
        if child > __len.wrapping_sub(2) / 2 {
            return hole;
        }
    }
}

#[inline]
pub unsafe fn __floyd_sift_down_822f(
    __first: *mut isize,
    __comp: *mut Option<unsafe fn(u16, u16) -> bool>,
    __len: isize,
) -> *mut isize {
    let mut hole = __first;
    let mut child_i = __first;
    let mut child: isize = 0;
    loop {
        child_i = child_i.offset(child.wrapping_add(1));
        child = 2isize.wrapping_mul(child).wrapping_add(1);
        if child.wrapping_add(1) < __len && rt::known(*__comp)(*child_i as u16, *child_i.add(1) as u16) {
            // right-child exists and is greater than left-child
            child_i = child_i.add(1);
            child = child.wrapping_add(1);
        }
        // swap __hole with its largest child
        *hole = *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<isize>(child_i);
        hole = child_i;
        // if __hole is now a leaf, we're done
        if child > __len.wrapping_sub(2) / 2 {
            return hole;
        }
    }
}

#[inline]
pub unsafe fn __floyd_sift_down__ClassicAlgPolicy_fn_ref_i16_ptr(
    __first: *mut i16,
    __comp: *mut Option<unsafe fn(u16, u16) -> bool>,
    __len: isize,
) -> *mut i16 {
    let mut hole = __first;
    let mut child_i = __first;
    let mut child: isize = 0;
    loop {
        child_i = child_i.offset(child.wrapping_add(1));
        child = 2isize.wrapping_mul(child).wrapping_add(1);
        if child.wrapping_add(1) < __len && rt::known(*__comp)(*child_i as u16, *child_i.add(1) as u16) {
            // right-child exists and is greater than left-child
            child_i = child_i.add(1);
            child = child.wrapping_add(1);
        }
        // swap __hole with its largest child
        *hole = *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<i16>(child_i);
        hole = child_i;
        // if __hole is now a leaf, we're done
        if child > __len.wrapping_sub(2) / 2 {
            return hole;
        }
    }
}

#[inline]
pub unsafe fn __floyd_sift_down__ClassicAlgPolicy_fn_ref_i8_ptr(
    __first: *mut i8,
    __comp: *mut Option<unsafe fn(u16, u16) -> bool>,
    __len: isize,
) -> *mut i8 {
    let mut hole = __first;
    let mut child_i = __first;
    let mut child: isize = 0;
    loop {
        child_i = child_i.offset(child.wrapping_add(1));
        child = 2isize.wrapping_mul(child).wrapping_add(1);
        if child.wrapping_add(1) < __len && rt::known(*__comp)(*child_i as u16, *child_i.add(1) as u16) {
            // right-child exists and is greater than left-child
            child_i = child_i.add(1);
            child = child.wrapping_add(1);
        }
        // swap __hole with its largest child
        *hole = *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<i8>(child_i);
        hole = child_i;
        // if __hole is now a leaf, we're done
        if child > __len.wrapping_sub(2) / 2 {
            return hole;
        }
    }
}

#[inline]
pub unsafe fn __floyd_sift_down__ClassicAlgPolicy_fn_ref_u8_ptr(
    __first: *mut u8,
    __comp: *mut Option<unsafe fn(u16, u16) -> bool>,
    __len: isize,
) -> *mut u8 {
    let mut hole = __first;
    let mut child_i = __first;
    let mut child: isize = 0;
    loop {
        child_i = child_i.offset(child.wrapping_add(1));
        child = 2isize.wrapping_mul(child).wrapping_add(1);
        if child.wrapping_add(1) < __len && rt::known(*__comp)(*child_i as u16, *child_i.add(1) as u16) {
            // right-child exists and is greater than left-child
            child_i = child_i.add(1);
            child = child.wrapping_add(1);
        }
        // swap __hole with its largest child
        *hole = *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<u8>(child_i);
        hole = child_i;
        // if __hole is now a leaf, we're done
        if child > __len.wrapping_sub(2) / 2 {
            return hole;
        }
    }
}

#[inline]
pub unsafe fn __floyd_sift_down__ClassicAlgPolicy_fn_ref_u32_ptr(
    __first: *mut u32,
    __comp: *mut Option<unsafe fn(u16, u16) -> bool>,
    __len: isize,
) -> *mut u32 {
    let mut hole = __first;
    let mut child_i = __first;
    let mut child: isize = 0;
    loop {
        child_i = child_i.offset(child.wrapping_add(1));
        child = 2isize.wrapping_mul(child).wrapping_add(1);
        if child.wrapping_add(1) < __len && rt::known(*__comp)(*child_i as u16, *child_i.add(1) as u16) {
            // right-child exists and is greater than left-child
            child_i = child_i.add(1);
            child = child.wrapping_add(1);
        }
        // swap __hole with its largest child
        *hole = *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<u32>(child_i);
        hole = child_i;
        // if __hole is now a leaf, we're done
        if child > __len.wrapping_sub(2) / 2 {
            return hole;
        }
    }
}

#[inline]
pub unsafe fn __floyd_sift_down_d046(
    __first: *mut usize,
    __comp: *mut Option<unsafe fn(u16, u16) -> bool>,
    __len: isize,
) -> *mut usize {
    let mut hole = __first;
    let mut child_i = __first;
    let mut child: isize = 0;
    loop {
        child_i = child_i.offset(child.wrapping_add(1));
        child = 2isize.wrapping_mul(child).wrapping_add(1);
        if child.wrapping_add(1) < __len && rt::known(*__comp)(*child_i as u16, *child_i.add(1) as u16) {
            // right-child exists and is greater than left-child
            child_i = child_i.add(1);
            child = child.wrapping_add(1);
        }
        // swap __hole with its largest child
        *hole = *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<usize>(child_i);
        hole = child_i;
        // if __hole is now a leaf, we're done
        if child > __len.wrapping_sub(2) / 2 {
            return hole;
        }
    }
}

#[inline]
pub unsafe fn __floyd_sift_down_9934(
    __first: UnalignedSlot<u16>,
    __comp: *mut Option<unsafe fn(u16, u16) -> bool>,
    __len: i32,
) -> UnalignedSlot<u16> {
    let mut hole = __first;
    let mut child_i = __first;
    let mut child: i32 = 0;
    loop {
        SlotBase_UnalignedSlot_u16_u16_1::op_add_assign::<
            { SlotBase_UnalignedSlot_u16_u16_1::internal_kSlotDataSize_3cf2c },
        >(&raw mut child_i as *mut SlotBase_UnalignedSlot_u16_u16_1, child.wrapping_add(1) as u32);
        child = 2i32.wrapping_mul(child).wrapping_add(1);
        if child.wrapping_add(1) < __len && rt::known(*__comp)(child_i.op_deref().to_u16(), child_i.base.internal_op_add_u32_const_e0e13::<{ SlotBase_UnalignedSlot_u16_u16_1::internal_kSlotDataSize_3cf2c }>(1).op_deref().to_u16()) {
            // right-child exists and is greater than left-child
            SlotBase_UnalignedSlot_u16_u16_1::op_inc::<{ SlotBase_UnalignedSlot_u16_u16_1::internal_kSlotDataSize_3cf2c }>(&raw mut child_i as *mut SlotBase_UnalignedSlot_u16_u16_1);
            child = child.wrapping_add(1);
        }
        // swap __hole with its largest child
        UnalignedSlot_Reference::<u16>::op_assign_Reference_ref(
            &mut hole.op_deref(),
            _IterOps__ClassicAlgPolicy::__iter_move_129::<u16>(child_i),
        );
        hole = child_i;
        // if __hole is now a leaf, we're done
        if child > __len.wrapping_sub(2) / 2 {
            return hole;
        }
    }
}

#[inline]
pub unsafe fn __floyd_sift_down_975e(
    __first: *mut *const CompilationDependency,
    __comp: *mut __Cr___less_9257e,
    __len: isize,
) -> *mut *const CompilationDependency {
    let mut hole = __first;
    let mut child_i = __first;
    let mut child: isize = 0;
    loop {
        child_i = child_i.offset(child.wrapping_add(1));
        child = 2isize.wrapping_mul(child).wrapping_add(1);
        if child.wrapping_add(1) < __len
            && (*__comp).__Cr_call_T_T_const_42_094b9::<CompilationDependency>(*child_i, *child_i.add(1))
        {
            // right-child exists and is greater than left-child
            child_i = child_i.add(1);
            child = child.wrapping_add(1);
        }
        // swap __hole with its largest child
        *hole = *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<*const CompilationDependency>(child_i);
        hole = child_i;
        // if __hole is now a leaf, we're done
        if child > __len.wrapping_sub(2) / 2 {
            return hole;
        }
    }
}

#[inline]
pub unsafe fn __floyd_sift_down_14b3(
    __first: *mut pair<usize, usize>,
    __comp: *mut __Cr___less_9257e,
    __len: isize,
) -> *mut pair<usize, usize> {
    let mut hole = __first;
    let mut child_i = __first;
    let mut child: isize = 0;
    loop {
        child_i = child_i.offset(child.wrapping_add(1));
        child = 2isize.wrapping_mul(child).wrapping_add(1);
        if child.wrapping_add(1) < __len && (*__comp).call_pair_usize_usize_6fa8(*child_i, *child_i.add(1)) {
            // right-child exists and is greater than left-child
            child_i = child_i.add(1);
            child = child.wrapping_add(1);
        }
        // swap __hole with its largest child
        pair::<usize, usize>::__Cr_op_assign_T_a1b69(
            hole,
            _IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<pair<usize, usize>>(child_i),
        );
        hole = child_i;
        // if __hole is now a leaf, we're done
        if child > __len.wrapping_sub(2) / 2 {
            return hole;
        }
    }
}

#[inline]
pub unsafe fn __floyd_sift_down_f0c5(
    __first: *mut basic_string<i8>,
    __comp: *mut __Cr___less_9257e,
    __len: isize,
) -> *mut basic_string<i8> {
    let mut hole = __first;
    let mut child_i = __first;
    let mut child: isize = 0;
    loop {
        child_i = child_i.offset(child.wrapping_add(1));
        child = 2isize.wrapping_mul(child).wrapping_add(1);
        if child.wrapping_add(1) < __len
            && (*__comp).__Cr_call_string_string_string_ref_string_ref_const_42_8f4cd(child_i, child_i.add(1))
        {
            // right-child exists and is greater than left-child
            child_i = child_i.add(1);
            child = child.wrapping_add(1);
        }
        // swap __hole with its largest child
        <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(
            hole,
            _IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<basic_string<i8>>(child_i),
        );
        hole = child_i;
        // if __hole is now a leaf, we're done
        if child > __len.wrapping_sub(2) / 2 {
            return hole;
        }
    }
}

#[inline]
pub unsafe fn __floyd_sift_down_e4da(
    __first: *mut SharedFunctionInfoAndCount,
    __comp: *mut __Cr___less_9257e,
    __len: isize,
) -> *mut SharedFunctionInfoAndCount {
    let mut hole = __first;
    let mut child_i = __first;
    let mut child: isize = 0;
    loop {
        child_i = child_i.offset(child.wrapping_add(1));
        child = 2isize.wrapping_mul(child).wrapping_add(1);
        if child.wrapping_add(1) < __len && (*__comp).call_2176(child_i, child_i.add(1)) {
            // right-child exists and is greater than left-child
            child_i = child_i.add(1);
            child = child.wrapping_add(1);
        }
        // swap __hole with its largest child
        SharedFunctionInfoAndCount::op_assign(
            hole,
            _IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<SharedFunctionInfoAndCount>(child_i),
        );
        hole = child_i;
        // if __hole is now a leaf, we're done
        if child > __len.wrapping_sub(2) / 2 {
            return hole;
        }
    }
}

#[inline]
pub unsafe fn __floyd_sift_down_a108(
    __first: UnalignedSlot<f64>,
    __comp: *mut __Cr___less_9257e,
    __len: i32,
) -> UnalignedSlot<f64> {
    let mut hole = __first;
    let mut child_i = __first;
    let mut child: i32 = 0;
    loop {
        SlotBase_UnalignedSlot_f64_f64_1::op_add_assign::<
            { SlotBase_UnalignedSlot_f64_f64_1::internal_kSlotDataSize_ae627 },
        >(&raw mut child_i as *mut SlotBase_UnalignedSlot_f64_f64_1, child.wrapping_add(1) as u32);
        child = 2i32.wrapping_mul(child).wrapping_add(1);
        if child.wrapping_add(1) < __len && (*__comp).__Cr_call_Reference_Reference_Reference_ref_Reference_ref_const_42_6cfd7(child_i.op_deref(), child_i.base.internal_op_add_u32_const_e0e13::<{ SlotBase_UnalignedSlot_f64_f64_1::internal_kSlotDataSize_ae627 }>(1).op_deref()) {
            // right-child exists and is greater than left-child
            SlotBase_UnalignedSlot_f64_f64_1::op_inc::<{ SlotBase_UnalignedSlot_f64_f64_1::internal_kSlotDataSize_ae627 }>(&raw mut child_i as *mut SlotBase_UnalignedSlot_f64_f64_1);
            child = child.wrapping_add(1);
        }
        // swap __hole with its largest child
        UnalignedSlot_Reference::<f64>::op_assign_Reference_ref(
            &mut hole.op_deref(),
            _IterOps__ClassicAlgPolicy::__iter_move_129::<f64>(child_i),
        );
        hole = child_i;
        // if __hole is now a leaf, we're done
        if child > __len.wrapping_sub(2) / 2 {
            return hole;
        }
    }
}

#[inline]
pub unsafe fn __floyd_sift_down_2f16(
    __first: UnalignedSlot<f32>,
    __comp: *mut __Cr___less_9257e,
    __len: i32,
) -> UnalignedSlot<f32> {
    let mut hole = __first;
    let mut child_i = __first;
    let mut child: i32 = 0;
    loop {
        SlotBase_UnalignedSlot_f32_f32_1::op_add_assign::<
            { SlotBase_UnalignedSlot_f32_f32_1::internal_kSlotDataSize_f0f00 },
        >(&raw mut child_i as *mut SlotBase_UnalignedSlot_f32_f32_1, child.wrapping_add(1) as u32);
        child = 2i32.wrapping_mul(child).wrapping_add(1);
        if child.wrapping_add(1) < __len && (*__comp).__Cr_call_Reference_Reference_Reference_ref_Reference_ref_const_42_91bbc(child_i.op_deref(), child_i.base.internal_op_add_u32_const_e0e13::<{ SlotBase_UnalignedSlot_f32_f32_1::internal_kSlotDataSize_f0f00 }>(1).op_deref()) {
            // right-child exists and is greater than left-child
            SlotBase_UnalignedSlot_f32_f32_1::op_inc::<{ SlotBase_UnalignedSlot_f32_f32_1::internal_kSlotDataSize_f0f00 }>(&raw mut child_i as *mut SlotBase_UnalignedSlot_f32_f32_1);
            child = child.wrapping_add(1);
        }
        // swap __hole with its largest child
        UnalignedSlot_Reference::<f32>::op_assign_Reference_ref(
            &mut hole.op_deref(),
            _IterOps__ClassicAlgPolicy::__iter_move_129::<f32>(child_i),
        );
        hole = child_i;
        // if __hole is now a leaf, we're done
        if child > __len.wrapping_sub(2) / 2 {
            return hole;
        }
    }
}

#[inline]
pub unsafe fn __floyd_sift_down_bef2(
    __first: UnalignedSlot<i32>,
    __comp: *mut __Cr___less_9257e,
    __len: i32,
) -> UnalignedSlot<i32> {
    let mut hole = __first;
    let mut child_i = __first;
    let mut child: i32 = 0;
    loop {
        SlotBase_UnalignedSlot_i32_i32_1::op_add_assign::<
            { SlotBase_UnalignedSlot_i32_i32_1::internal_kSlotDataSize_7e47e },
        >(&raw mut child_i as *mut SlotBase_UnalignedSlot_i32_i32_1, child.wrapping_add(1) as u32);
        child = 2i32.wrapping_mul(child).wrapping_add(1);
        if child.wrapping_add(1) < __len && (*__comp).__Cr_call_Reference_Reference_Reference_ref_Reference_ref_const_42_ad3ba(child_i.op_deref(), child_i.base.internal_op_add_u32_const_e0e13::<{ SlotBase_UnalignedSlot_i32_i32_1::internal_kSlotDataSize_7e47e }>(1).op_deref()) {
            // right-child exists and is greater than left-child
            SlotBase_UnalignedSlot_i32_i32_1::op_inc::<{ SlotBase_UnalignedSlot_i32_i32_1::internal_kSlotDataSize_7e47e }>(&raw mut child_i as *mut SlotBase_UnalignedSlot_i32_i32_1);
            child = child.wrapping_add(1);
        }
        // swap __hole with its largest child
        UnalignedSlot_Reference::<i32>::op_assign_Reference_ref(
            &mut hole.op_deref(),
            _IterOps__ClassicAlgPolicy::__iter_move_129::<i32>(child_i),
        );
        hole = child_i;
        // if __hole is now a leaf, we're done
        if child > __len.wrapping_sub(2) / 2 {
            return hole;
        }
    }
}

#[inline]
pub unsafe fn __floyd_sift_down_9f32(
    __first: UnalignedSlot<isize>,
    __comp: *mut __Cr___less_9257e,
    __len: i32,
) -> UnalignedSlot<isize> {
    let mut hole = __first;
    let mut child_i = __first;
    let mut child: i32 = 0;
    loop {
        SlotBase_UnalignedSlot_isize_isize_1::op_add_assign::<
            { SlotBase_UnalignedSlot_isize_isize_1::internal_kSlotDataSize_5a2a7 },
        >(&raw mut child_i as *mut SlotBase_UnalignedSlot_isize_isize_1, child.wrapping_add(1) as u32);
        child = 2i32.wrapping_mul(child).wrapping_add(1);
        if child.wrapping_add(1) < __len && (*__comp).__Cr_call_Reference_Reference_Reference_ref_Reference_ref_const_42_788b8(child_i.op_deref(), child_i.base.internal_op_add_u32_const_e0e13::<{ SlotBase_UnalignedSlot_isize_isize_1::internal_kSlotDataSize_5a2a7 }>(1).op_deref()) {
            // right-child exists and is greater than left-child
            SlotBase_UnalignedSlot_isize_isize_1::op_inc::<{ SlotBase_UnalignedSlot_isize_isize_1::internal_kSlotDataSize_5a2a7 }>(&raw mut child_i as *mut SlotBase_UnalignedSlot_isize_isize_1);
            child = child.wrapping_add(1);
        }
        // swap __hole with its largest child
        UnalignedSlot_Reference::<isize>::op_assign_Reference_ref(
            &mut hole.op_deref(),
            _IterOps__ClassicAlgPolicy::__iter_move_129::<isize>(child_i),
        );
        hole = child_i;
        // if __hole is now a leaf, we're done
        if child > __len.wrapping_sub(2) / 2 {
            return hole;
        }
    }
}

#[inline]
pub unsafe fn __floyd_sift_down_f48b(
    __first: UnalignedSlot<i16>,
    __comp: *mut __Cr___less_9257e,
    __len: i32,
) -> UnalignedSlot<i16> {
    let mut hole = __first;
    let mut child_i = __first;
    let mut child: i32 = 0;
    loop {
        SlotBase_UnalignedSlot_i16_i16_1::op_add_assign::<
            { SlotBase_UnalignedSlot_i16_i16_1::internal_kSlotDataSize_76c95 },
        >(&raw mut child_i as *mut SlotBase_UnalignedSlot_i16_i16_1, child.wrapping_add(1) as u32);
        child = 2i32.wrapping_mul(child).wrapping_add(1);
        if child.wrapping_add(1) < __len && (*__comp).__Cr_call_Reference_Reference_Reference_ref_Reference_ref_const_42_b39f9(child_i.op_deref(), child_i.base.internal_op_add_u32_const_e0e13::<{ SlotBase_UnalignedSlot_i16_i16_1::internal_kSlotDataSize_76c95 }>(1).op_deref()) {
            // right-child exists and is greater than left-child
            SlotBase_UnalignedSlot_i16_i16_1::op_inc::<{ SlotBase_UnalignedSlot_i16_i16_1::internal_kSlotDataSize_76c95 }>(&raw mut child_i as *mut SlotBase_UnalignedSlot_i16_i16_1);
            child = child.wrapping_add(1);
        }
        // swap __hole with its largest child
        UnalignedSlot_Reference::<i16>::op_assign_Reference_ref(
            &mut hole.op_deref(),
            _IterOps__ClassicAlgPolicy::__iter_move_129::<i16>(child_i),
        );
        hole = child_i;
        // if __hole is now a leaf, we're done
        if child > __len.wrapping_sub(2) / 2 {
            return hole;
        }
    }
}

#[inline]
pub unsafe fn __floyd_sift_down_07e1(
    __first: UnalignedSlot<i8>,
    __comp: *mut __Cr___less_9257e,
    __len: i32,
) -> UnalignedSlot<i8> {
    let mut hole = __first;
    let mut child_i = __first;
    let mut child: i32 = 0;
    loop {
        SlotBase_UnalignedSlot_i8_i8_1::op_add_assign::<{ SlotBase_UnalignedSlot_i8_i8_1::internal_kSlotDataSize_3de14 }>(
            &raw mut child_i as *mut SlotBase_UnalignedSlot_i8_i8_1,
            child.wrapping_add(1) as u32,
        );
        child = 2i32.wrapping_mul(child).wrapping_add(1);
        if child.wrapping_add(1) < __len && (*__comp).__Cr_call_Reference_Reference_Reference_ref_Reference_ref_const_42_696a5(child_i.op_deref(), child_i.base.internal_op_add_u32_const_e0e13::<{ SlotBase_UnalignedSlot_i8_i8_1::internal_kSlotDataSize_3de14 }>(1).op_deref()) {
            // right-child exists and is greater than left-child
            SlotBase_UnalignedSlot_i8_i8_1::op_inc::<{ SlotBase_UnalignedSlot_i8_i8_1::internal_kSlotDataSize_3de14 }>(&raw mut child_i as *mut SlotBase_UnalignedSlot_i8_i8_1);
            child = child.wrapping_add(1);
        }
        // swap __hole with its largest child
        UnalignedSlot_Reference::<i8>::op_assign_Reference_ref(
            &mut hole.op_deref(),
            _IterOps__ClassicAlgPolicy::__iter_move_129::<i8>(child_i),
        );
        hole = child_i;
        // if __hole is now a leaf, we're done
        if child > __len.wrapping_sub(2) / 2 {
            return hole;
        }
    }
}

#[inline]
pub unsafe fn __floyd_sift_down_5ca5(
    __first: UnalignedSlot<u8>,
    __comp: *mut __Cr___less_9257e,
    __len: i32,
) -> UnalignedSlot<u8> {
    let mut hole = __first;
    let mut child_i = __first;
    let mut child: i32 = 0;
    loop {
        SlotBase_UnalignedSlot_u8_u8_1::op_add_assign::<{ SlotBase_UnalignedSlot_u8_u8_1::internal_kSlotDataSize_c4851 }>(
            &raw mut child_i as *mut SlotBase_UnalignedSlot_u8_u8_1,
            child.wrapping_add(1) as u32,
        );
        child = 2i32.wrapping_mul(child).wrapping_add(1);
        if child.wrapping_add(1) < __len && (*__comp).__Cr_call_Reference_Reference_Reference_ref_Reference_ref_const_42_0e3a8(child_i.op_deref(), child_i.base.internal_op_add_u32_const_e0e13::<{ SlotBase_UnalignedSlot_u8_u8_1::internal_kSlotDataSize_c4851 }>(1).op_deref()) {
            // right-child exists and is greater than left-child
            SlotBase_UnalignedSlot_u8_u8_1::op_inc::<{ SlotBase_UnalignedSlot_u8_u8_1::internal_kSlotDataSize_c4851 }>(&raw mut child_i as *mut SlotBase_UnalignedSlot_u8_u8_1);
            child = child.wrapping_add(1);
        }
        // swap __hole with its largest child
        UnalignedSlot_Reference::<u8>::op_assign_Reference_ref(
            &mut hole.op_deref(),
            _IterOps__ClassicAlgPolicy::__iter_move_129::<u8>(child_i),
        );
        hole = child_i;
        // if __hole is now a leaf, we're done
        if child > __len.wrapping_sub(2) / 2 {
            return hole;
        }
    }
}

#[inline]
pub unsafe fn __floyd_sift_down_a7d3(
    __first: UnalignedSlot<u32>,
    __comp: *mut __Cr___less_9257e,
    __len: i32,
) -> UnalignedSlot<u32> {
    let mut hole = __first;
    let mut child_i = __first;
    let mut child: i32 = 0;
    loop {
        SlotBase_UnalignedSlot_u32_u32_1::op_add_assign::<{ internal_kSlotDataSize_4d82c }>(
            &raw mut child_i as *mut SlotBase_UnalignedSlot_u32_u32_1,
            child.wrapping_add(1) as u32,
        );
        child = 2i32.wrapping_mul(child).wrapping_add(1);
        if child.wrapping_add(1) < __len
            && (*__comp).__Cr_call_Reference_Reference_Reference_ref_Reference_ref_const_42_7fa2b(
                child_i.op_deref(),
                child_i.base.internal_op_add_u32_const_e0e13::<{ internal_kSlotDataSize_4d82c }>(1).op_deref(),
            )
        {
            // right-child exists and is greater than left-child
            SlotBase_UnalignedSlot_u32_u32_1::op_inc::<{ internal_kSlotDataSize_4d82c }>(
                &raw mut child_i as *mut SlotBase_UnalignedSlot_u32_u32_1,
            );
            child = child.wrapping_add(1);
        }
        // swap __hole with its largest child
        UnalignedSlot_Reference::<u32>::op_assign_Reference_ref(
            &mut hole.op_deref(),
            _IterOps__ClassicAlgPolicy::__iter_move_129::<u32>(child_i),
        );
        hole = child_i;
        // if __hole is now a leaf, we're done
        if child > __len.wrapping_sub(2) / 2 {
            return hole;
        }
    }
}

#[inline]
pub unsafe fn __floyd_sift_down_1644(
    __first: UnalignedSlot<usize>,
    __comp: *mut __Cr___less_9257e,
    __len: i32,
) -> UnalignedSlot<usize> {
    let mut hole = __first;
    let mut child_i = __first;
    let mut child: i32 = 0;
    loop {
        SlotBase_UnalignedSlot_usize_usize_1::op_add_assign::<{ internal_kSlotDataSize_e5c4a }>(
            &raw mut child_i as *mut SlotBase_UnalignedSlot_usize_usize_1,
            child.wrapping_add(1) as u32,
        );
        child = 2i32.wrapping_mul(child).wrapping_add(1);
        if child.wrapping_add(1) < __len
            && (*__comp).__Cr_call_Reference_Reference_Reference_ref_Reference_ref_const_42_6b627(
                child_i.op_deref(),
                child_i.base.internal_op_add_u32_const_e0e13::<{ internal_kSlotDataSize_e5c4a }>(1).op_deref(),
            )
        {
            // right-child exists and is greater than left-child
            SlotBase_UnalignedSlot_usize_usize_1::op_inc::<{ internal_kSlotDataSize_e5c4a }>(
                &raw mut child_i as *mut SlotBase_UnalignedSlot_usize_usize_1,
            );
            child = child.wrapping_add(1);
        }
        // swap __hole with its largest child
        UnalignedSlot_Reference::<usize>::op_assign_Reference_ref(
            &mut hole.op_deref(),
            _IterOps__ClassicAlgPolicy::__iter_move_129::<usize>(child_i),
        );
        hole = child_i;
        // if __hole is now a leaf, we're done
        if child > __len.wrapping_sub(2) / 2 {
            return hole;
        }
    }
}

#[inline]
pub unsafe fn __floyd_sift_down_6cde(
    __first: UnalignedSlot<u16>,
    __comp: *mut __Cr___less_9257e,
    __len: i32,
) -> UnalignedSlot<u16> {
    let mut hole = __first;
    let mut child_i = __first;
    let mut child: i32 = 0;
    loop {
        SlotBase_UnalignedSlot_u16_u16_1::op_add_assign::<
            { SlotBase_UnalignedSlot_u16_u16_1::internal_kSlotDataSize_3cf2c },
        >(&raw mut child_i as *mut SlotBase_UnalignedSlot_u16_u16_1, child.wrapping_add(1) as u32);
        child = 2i32.wrapping_mul(child).wrapping_add(1);
        if child.wrapping_add(1) < __len && (*__comp).__Cr_call_Reference_Reference_Reference_ref_Reference_ref_const_42_548d6(child_i.op_deref(), child_i.base.internal_op_add_u32_const_e0e13::<{ SlotBase_UnalignedSlot_u16_u16_1::internal_kSlotDataSize_3cf2c }>(1).op_deref()) {
            // right-child exists and is greater than left-child
            SlotBase_UnalignedSlot_u16_u16_1::op_inc::<{ SlotBase_UnalignedSlot_u16_u16_1::internal_kSlotDataSize_3cf2c }>(&raw mut child_i as *mut SlotBase_UnalignedSlot_u16_u16_1);
            child = child.wrapping_add(1);
        }
        // swap __hole with its largest child
        UnalignedSlot_Reference::<u16>::op_assign_Reference_ref(
            &mut hole.op_deref(),
            _IterOps__ClassicAlgPolicy::__iter_move_129::<u16>(child_i),
        );
        hole = child_i;
        // if __hole is now a leaf, we're done
        if child > __len.wrapping_sub(2) / 2 {
            return hole;
        }
    }
}

#[inline]
pub unsafe fn __floyd_sift_down_48bf(
    __first: *mut *mut ObjectData,
    __comp: *mut __Cr___less_9257e,
    __len: isize,
) -> *mut *mut ObjectData {
    let mut hole = __first;
    let mut child_i = __first;
    let mut child: isize = 0;
    loop {
        child_i = child_i.offset(child.wrapping_add(1));
        child = 2isize.wrapping_mul(child).wrapping_add(1);
        if child.wrapping_add(1) < __len
            && (*__comp).__Cr_call_T_T_const_42_b2825::<ObjectData>(*child_i, *child_i.add(1))
        {
            // right-child exists and is greater than left-child
            child_i = child_i.add(1);
            child = child.wrapping_add(1);
        }
        // swap __hole with its largest child
        *hole = *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<*mut ObjectData>(child_i);
        hole = child_i;
        // if __hole is now a leaf, we're done
        if child > __len.wrapping_sub(2) / 2 {
            return hole;
        }
    }
}

#[inline]
pub unsafe fn __floyd_sift_down_82b9(
    __first: __wrap_iter<*mut CompilationUnitQueues_BigUnit>,
    __comp: *mut __Cr_less_755af<CompilationUnitQueues_BigUnit>,
    __len: isize,
) -> __wrap_iter<*mut CompilationUnitQueues_BigUnit> {
    let mut hole = __first;
    let mut child_i = __first;
    let mut child: isize = 0;
    loop {
        __wrap_iter::<*mut CompilationUnitQueues_BigUnit>::__Cr_op_add_assign_isize_e160d(
            &raw mut child_i,
            child.wrapping_add(1),
        );
        child = 2isize.wrapping_mul(child).wrapping_add(1);
        if child.wrapping_add(1) < __len
            && (*__comp).call_BigUnit_ref(*child_i.op_deref(), *child_i.__Cr_op_add_isize_const_972f5(1).op_deref())
        {
            // right-child exists and is greater than left-child
            __wrap_iter::<*mut CompilationUnitQueues_BigUnit>::__Cr_op_inc_0be8d(&raw mut child_i);
            child = child.wrapping_add(1);
        }
        // swap __hole with its largest child
        *hole.op_deref() =
            *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_d367d::<CompilationUnitQueues_BigUnit>(child_i);
        hole = child_i;
        // if __hole is now a leaf, we're done
        if child > __len.wrapping_sub(2) / 2 {
            return hole;
        }
    }
}

#[inline]
pub unsafe fn __floyd_sift_down_ba66(
    __first: __wrap_iter<*mut CompilationUnitQueues_NonblockingPriorityUnit>,
    __comp: *mut __Cr_less_755af<CompilationUnitQueues_NonblockingPriorityUnit>,
    __len: isize,
) -> __wrap_iter<*mut CompilationUnitQueues_NonblockingPriorityUnit> {
    let mut hole = __first;
    let mut child_i = __first;
    let mut child: isize = 0;
    loop {
        __wrap_iter::<*mut CompilationUnitQueues_NonblockingPriorityUnit>::__Cr_op_add_assign_isize_e160d(
            &raw mut child_i,
            child.wrapping_add(1),
        );
        child = 2isize.wrapping_mul(child).wrapping_add(1);
        if child.wrapping_add(1) < __len
            && (*__comp).call_NonblockingPriorityUnit_ref(
                *child_i.op_deref(),
                *child_i.__Cr_op_add_isize_const_972f5(1).op_deref(),
            )
        {
            // right-child exists and is greater than left-child
            __wrap_iter::<*mut CompilationUnitQueues_NonblockingPriorityUnit>::__Cr_op_inc_0be8d(&raw mut child_i);
            child = child.wrapping_add(1);
        }
        // swap __hole with its largest child
        *hole.op_deref() = *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_d367d::<
            CompilationUnitQueues_NonblockingPriorityUnit,
        >(child_i);
        hole = child_i;
        // if __hole is now a leaf, we're done
        if child > __len.wrapping_sub(2) / 2 {
            return hole;
        }
    }
}

#[inline]
pub unsafe fn __floyd_sift_down_eef9(
    __first: *mut *mut Capture,
    __comp: *mut CaptureIndexLess,
    __len: isize,
) -> *mut *mut Capture {
    let mut hole = __first;
    let mut child_i = __first;
    let mut child: isize = 0;
    loop {
        child_i = child_i.offset(child.wrapping_add(1));
        child = 2isize.wrapping_mul(child).wrapping_add(1);
        if child.wrapping_add(1) < __len && (*__comp).call(*child_i, *child_i.add(1)) {
            // right-child exists and is greater than left-child
            child_i = child_i.add(1);
            child = child.wrapping_add(1);
        }
        // swap __hole with its largest child
        *hole = *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<*mut Capture>(child_i);
        hole = child_i;
        // if __hole is now a leaf, we're done
        if child > __len.wrapping_sub(2) / 2 {
            return hole;
        }
    }
}

#[inline]
pub unsafe fn __floyd_sift_down_2467(
    __first: AtomicSlot,
    __comp: *mut EnumIndexComparator<GlobalDictionary>,
    __len: i32,
) -> AtomicSlot {
    let mut hole = __first;
    let mut child_i = __first;
    let mut child: i32 = 0;
    loop {
        SlotBase_AtomicSlot_u32_4::op_add_assign::<{ internal_kSlotDataSize_4d82c }>(
            &raw mut child_i as *mut SlotBase_AtomicSlot_u32_4,
            child.wrapping_add(1) as u32,
        );
        child = 2i32.wrapping_mul(child).wrapping_add(1);
        if child.wrapping_add(1) < __len
            && EnumIndexComparator::<GlobalDictionary>::internal_call_u32_u32_6691e(
                __comp,
                child_i.op_deref().to_u32(),
                child_i.base.internal_op_add_u32_const_32ef9(1).op_deref().to_u32(),
            )
        {
            // right-child exists and is greater than left-child
            SlotBase_AtomicSlot_u32_4::op_inc::<{ internal_kSlotDataSize_4d82c }>(
                &raw mut child_i as *mut SlotBase_AtomicSlot_u32_4,
            );
            child = child.wrapping_add(1);
        }
        // swap __hole with its largest child
        AtomicSlot_Reference::op_assign_Reference_ref(
            &mut hole.op_deref(),
            _IterOps__ClassicAlgPolicy::__iter_move_AtomicSlot_ref(child_i),
        );
        hole = child_i;
        // if __hole is now a leaf, we're done
        if child > __len.wrapping_sub(2) / 2 {
            return hole;
        }
    }
}

#[inline]
pub unsafe fn __floyd_sift_down_c0cc(
    __first: AtomicSlot,
    __comp: *mut EnumIndexComparator<NameDictionary>,
    __len: i32,
) -> AtomicSlot {
    let mut hole = __first;
    let mut child_i = __first;
    let mut child: i32 = 0;
    loop {
        SlotBase_AtomicSlot_u32_4::op_add_assign::<{ internal_kSlotDataSize_4d82c }>(
            &raw mut child_i as *mut SlotBase_AtomicSlot_u32_4,
            child.wrapping_add(1) as u32,
        );
        child = 2i32.wrapping_mul(child).wrapping_add(1);
        if child.wrapping_add(1) < __len
            && EnumIndexComparator::<NameDictionary>::internal_call_u32_u32_9a3f6(
                __comp,
                child_i.op_deref().to_u32(),
                child_i.base.internal_op_add_u32_const_32ef9(1).op_deref().to_u32(),
            )
        {
            // right-child exists and is greater than left-child
            SlotBase_AtomicSlot_u32_4::op_inc::<{ internal_kSlotDataSize_4d82c }>(
                &raw mut child_i as *mut SlotBase_AtomicSlot_u32_4,
            );
            child = child.wrapping_add(1);
        }
        // swap __hole with its largest child
        AtomicSlot_Reference::op_assign_Reference_ref(
            &mut hole.op_deref(),
            _IterOps__ClassicAlgPolicy::__iter_move_AtomicSlot_ref(child_i),
        );
        hole = child_i;
        // if __hole is now a leaf, we're done
        if child > __len.wrapping_sub(2) / 2 {
            return hole;
        }
    }
}

#[inline]
pub unsafe fn __floyd_sift_down_8d81(
    __first: *mut *mut LiveRange,
    __comp: *mut LinearScanAllocator_InactiveLiveRangeOrdering,
    __len: isize,
) -> *mut *mut LiveRange {
    let mut hole = __first;
    let mut child_i = __first;
    let mut child: isize = 0;
    loop {
        child_i = child_i.offset(child.wrapping_add(1));
        child = 2isize.wrapping_mul(child).wrapping_add(1);
        if child.wrapping_add(1) < __len && (*__comp).call(*child_i, *child_i.add(1)) {
            // right-child exists and is greater than left-child
            child_i = child_i.add(1);
            child = child.wrapping_add(1);
        }
        // swap __hole with its largest child
        *hole = *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<*mut LiveRange>(child_i);
        hole = child_i;
        // if __hole is now a leaf, we're done
        if child > __len.wrapping_sub(2) / 2 {
            return hole;
        }
    }
}

#[inline]
pub unsafe fn __floyd_sift_down_a1c0(
    __first: *mut *mut TopLevelLiveRange,
    __comp: *mut LiveRangeOrdering,
    __len: isize,
) -> *mut *mut TopLevelLiveRange {
    let mut hole = __first;
    let mut child_i = __first;
    let mut child: isize = 0;
    loop {
        child_i = child_i.offset(child.wrapping_add(1));
        child = 2isize.wrapping_mul(child).wrapping_add(1);
        if child.wrapping_add(1) < __len
            && (*__comp).call(*child_i as *const LiveRange, *child_i.add(1) as *const LiveRange)
        {
            // right-child exists and is greater than left-child
            child_i = child_i.add(1);
            child = child.wrapping_add(1);
        }
        // swap __hole with its largest child
        *hole = *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<*mut TopLevelLiveRange>(child_i);
        hole = child_i;
        // if __hole is now a leaf, we're done
        if child > __len.wrapping_sub(2) / 2 {
            return hole;
        }
    }
}

#[inline]
pub unsafe fn __floyd_sift_down_5daf(
    __first: *mut *mut MaglevCallSiteInfo,
    __comp: *mut MaglevCallSiteInfoCompare,
    __len: isize,
) -> *mut *mut MaglevCallSiteInfo {
    let mut hole = __first;
    let mut child_i = __first;
    let mut child: isize = 0;
    loop {
        child_i = child_i.offset(child.wrapping_add(1));
        child = 2isize.wrapping_mul(child).wrapping_add(1);
        if child.wrapping_add(1) < __len && MaglevCallSiteInfoCompare::call(__comp, *child_i, *child_i.add(1)) {
            // right-child exists and is greater than left-child
            child_i = child_i.add(1);
            child = child.wrapping_add(1);
        }
        // swap __hole with its largest child
        *hole = *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<*mut MaglevCallSiteInfo>(child_i);
        hole = child_i;
        // if __hole is now a leaf, we're done
        if child > __len.wrapping_sub(2) / 2 {
            return hole;
        }
    }
}

#[inline]
pub unsafe fn __floyd_sift_down_fcc9(
    __first: __wrap_iter<*mut *mut InliningTree>,
    __comp: *mut TreeNodeOrdering,
    __len: isize,
) -> __wrap_iter<*mut *mut InliningTree> {
    let mut hole = __first;
    let mut child_i = __first;
    let mut child: isize = 0;
    loop {
        __wrap_iter::<*mut *mut InliningTree>::__Cr_op_add_assign_isize_e160d(&raw mut child_i, child.wrapping_add(1));
        child = 2isize.wrapping_mul(child).wrapping_add(1);
        if child.wrapping_add(1) < __len
            && TreeNodeOrdering::call(__comp, *child_i.op_deref(), *child_i.__Cr_op_add_isize_const_972f5(1).op_deref())
        {
            // right-child exists and is greater than left-child
            __wrap_iter::<*mut *mut InliningTree>::__Cr_op_inc_0be8d(&raw mut child_i);
            child = child.wrapping_add(1);
        }
        // swap __hole with its largest child
        *hole.op_deref() = *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_d367d::<*mut InliningTree>(child_i);
        hole = child_i;
        // if __hole is now a leaf, we're done
        if child > __len.wrapping_sub(2) / 2 {
            return hole;
        }
    }
}

#[inline]
pub unsafe fn __floyd_sift_down_e855(
    __first: __wrap_iter<*mut DefaultForegroundTaskRunner_DelayedEntry>,
    __comp: *mut DefaultForegroundTaskRunner_DelayedEntryCompare,
    __len: isize,
) -> __wrap_iter<*mut DefaultForegroundTaskRunner_DelayedEntry> {
    let mut hole = __first;
    let mut child_i = __first;
    let mut child: isize = 0;
    loop {
        __wrap_iter::<*mut DefaultForegroundTaskRunner_DelayedEntry>::__Cr_op_add_assign_isize_e160d(
            &raw mut child_i,
            child.wrapping_add(1),
        );
        child = 2isize.wrapping_mul(child).wrapping_add(1);
        if child.wrapping_add(1) < __len
            && (*__comp).call(child_i.op_deref(), child_i.__Cr_op_add_isize_const_972f5(1).op_deref())
        {
            // right-child exists and is greater than left-child
            __wrap_iter::<*mut DefaultForegroundTaskRunner_DelayedEntry>::__Cr_op_inc_0be8d(&raw mut child_i);
            child = child.wrapping_add(1);
        }
        // swap __hole with its largest child
        DefaultForegroundTaskRunner_DelayedEntry::op_assign(
            hole.op_deref(),
            _IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_d367d::<DefaultForegroundTaskRunner_DelayedEntry>(
                child_i,
            ),
        );
        hole = child_i;
        // if __hole is now a leaf, we're done
        if child > __len.wrapping_sub(2) / 2 {
            return hole;
        }
    }
}

#[inline]
pub unsafe fn __floyd_sift_down__RangeAlgPolicy_1838(
    __first: *mut LoopInfo,
    __comp: *mut _ProjectedPred_less_member,
    __len: isize,
) -> *mut LoopInfo {
    let mut hole = __first;
    let mut child_i = __first;
    let mut child: isize = 0;
    loop {
        child_i = child_i.offset(child.wrapping_add(1));
        child = 2isize.wrapping_mul(child).wrapping_add(1);
        if child.wrapping_add(1) < __len
            && _ProjectedPred_less_member::call_LoopInfo_ref_LoopInfo_ref(__comp, child_i, child_i.add(1))
        {
            // right-child exists and is greater than left-child
            child_i = child_i.add(1);
            child = child.wrapping_add(1);
        }
        // swap __hole with its largest child
        LoopInfo::op_assign(
            hole,
            _IterOps__RangeAlgPolicy::__iter_move.__iter_move_call_T_const_73_eb93f::<LoopInfo>(child_i),
        );
        hole = child_i;
        // if __hole is now a leaf, we're done
        if child > __len.wrapping_sub(2) / 2 {
            return hole;
        }
    }
}

#[inline]
pub unsafe fn __floyd_sift_down__RangeAlgPolicy_6078(
    __first: *mut i32,
    __comp: *mut greater<i32>,
    __len: isize,
) -> *mut i32 {
    let mut hole = __first;
    let mut child_i = __first;
    let mut child: isize = 0;
    loop {
        child_i = child_i.offset(child.wrapping_add(1));
        child = 2isize.wrapping_mul(child).wrapping_add(1);
        if child.wrapping_add(1) < __len && (*__comp).call_i32_ref(*child_i, *child_i.add(1)) {
            // right-child exists and is greater than left-child
            child_i = child_i.add(1);
            child = child.wrapping_add(1);
        }
        // swap __hole with its largest child
        *hole = *_IterOps__RangeAlgPolicy::__iter_move.__iter_move_call_T_const_73_eb93f::<i32>(child_i);
        hole = child_i;
        // if __hole is now a leaf, we're done
        if child > __len.wrapping_sub(2) / 2 {
            return hole;
        }
    }
}
