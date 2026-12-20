//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__algorithm/sift_down.h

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
    __wrap_iter_NonblockingPriorityUnit_ptr, __wrap_iter_u32_ptr,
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
use crate::src::wasm::wasm_code_manager::{NativeModule_TransferNewOwnedCodeLocked_Lambda, WasmCode};
use crate::src::wasm::wasm_serialization::ExternalReferenceList_ctor_Lambda;
use crate::src::wasm::wasm_wrapper_cache::{
    WasmWrapperCache_ImportWrapperCacheKey_Free_Lambda, WasmWrapperCache_StackEntryWrapperCacheKey_Free_Lambda,
};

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
    if __len < 2 || __len.wrapping_sub(2) / 2 < child {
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
        *_IterOps__ClassicAlgPolicy::__Cr___iter_move_Entry_ptr_0_Entry_ptr_ref_117_f96e9(__first.offset(__start));
    loop {
        // we are not in heap-order, swap the parent with its largest child
        *__first.offset(__start) =
            *_IterOps__ClassicAlgPolicy::__Cr___iter_move_Entry_ptr_0_Entry_ptr_ref_117_f96e9(__first.offset(child));
        __start = child;
        if __len.wrapping_sub(2) / 2 < child {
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
    if __len < 2 || __len.wrapping_sub(2) / 2 < child {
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
    let top = *_IterOps__ClassicAlgPolicy::__iter_move_5097(__first.op_add(__start));
    loop {
        // we are not in heap-order, swap the parent with its largest child
        *__first.op_index(__start) = *_IterOps__ClassicAlgPolicy::__iter_move_5097(__first.op_add(child));
        __start = child;
        if __len.wrapping_sub(2) / 2 < child {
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
    if __len < 2 || __len.wrapping_sub(2) / 2 < child {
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
    let top = *_IterOps__ClassicAlgPolicy::__iter_move_c6d5(__first.op_add(__start));
    loop {
        // we are not in heap-order, swap the parent with its largest child
        *__first.op_index(__start) = *_IterOps__ClassicAlgPolicy::__iter_move_c6d5(__first.op_add(child));
        __start = child;
        if __len.wrapping_sub(2) / 2 < child {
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
    if __len < 2 || __len.wrapping_sub(2) / 2 < child {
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
    let top = *_IterOps__ClassicAlgPolicy::__iter_move_de64(__first.offset(__start));
    loop {
        // we are not in heap-order, swap the parent with its largest child
        *__first.offset(__start) = *_IterOps__ClassicAlgPolicy::__iter_move_de64(__first.offset(child));
        __start = child;
        if __len.wrapping_sub(2) / 2 < child {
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
    if __len < 2 || __len.wrapping_sub(2) / 2 < child {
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
    let top = *_IterOps__ClassicAlgPolicy::__iter_move_i32_ptr_0(__first.offset(__start));
    loop {
        // we are not in heap-order, swap the parent with its largest child
        *__first.offset(__start) = *_IterOps__ClassicAlgPolicy::__iter_move_i32_ptr_0(__first.offset(child));
        __start = child;
        if __len.wrapping_sub(2) / 2 < child {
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
        if GraphBuilder_Run_Lambda::call(__comp, *__first.offset(child) as usize, top as usize) {
            break;
        }
    }
    *__first.offset(__start) = top;
}

#[inline]
pub unsafe fn __sift_down_d132(
    __first: *mut pair_usize_u32,
    __comp: *mut op_shl_Lambda_307,
    __len: isize,
    mut __start: isize,
) {
    // left-child of __start is at 2 * __start + 1
    // right-child of __start is at 2 * __start + 2
    let mut child = __start;
    if __len < 2 || __len.wrapping_sub(2) / 2 < child {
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
    let mut top = *_IterOps__ClassicAlgPolicy::__iter_move_pair_usize_u32_ptr_0(__first.offset(__start));
    loop {
        // we are not in heap-order, swap the parent with its largest child
        pair_usize_u32::op_assign(
            __first.offset(__start),
            _IterOps__ClassicAlgPolicy::__iter_move_pair_usize_u32_ptr_0(__first.offset(child)),
        );
        __start = child;
        if __len.wrapping_sub(2) / 2 < child {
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
        if op_shl_Lambda_307::call(__comp, *__first.offset(child), top) {
            break;
        }
    }
    pair_usize_u32::op_assign(__first.offset(__start), &raw mut top);
}

#[inline]
pub unsafe fn __sift_down_6130(
    __first: *mut pair_const_void_ptr_const_void_ptr,
    __comp: *mut TracedHandles_GetNodeBounds_Lambda,
    __len: isize,
    mut __start: isize,
) {
    // left-child of __start is at 2 * __start + 1
    // right-child of __start is at 2 * __start + 2
    let mut child = __start;
    if __len < 2 || __len.wrapping_sub(2) / 2 < child {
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
    let mut top = *_IterOps__ClassicAlgPolicy::__iter_move_d4bc(__first.offset(__start));
    loop {
        // we are not in heap-order, swap the parent with its largest child
        pair_const_void_ptr_const_void_ptr::op_assign(
            __first.offset(__start),
            _IterOps__ClassicAlgPolicy::__iter_move_d4bc(__first.offset(child)),
        );
        __start = child;
        if __len.wrapping_sub(2) / 2 < child {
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
        if TracedHandles_GetNodeBounds_Lambda::call_b8ca(__comp, *__first.offset(child), top) {
            break;
        }
    }
    pair_const_void_ptr_const_void_ptr::op_assign(__first.offset(__start), &raw mut top);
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
    if __len < 2 || __len.wrapping_sub(2) / 2 < child {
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
    let top = *_IterOps__ClassicAlgPolicy::__iter_move_BasePage_ptr_ptr_0(__first.offset(__start));
    loop {
        // we are not in heap-order, swap the parent with its largest child
        *__first.offset(__start) = *_IterOps__ClassicAlgPolicy::__iter_move_BasePage_ptr_ptr_0(__first.offset(child));
        __start = child;
        if __len.wrapping_sub(2) / 2 < child {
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
        if PrepareForSweepVisitor_VisitNormalPageSpace_Lambda_927::call(__comp, *__first.offset(child), top) {
            break;
        }
    }
    *__first.offset(__start) = top;
}

#[inline]
pub unsafe fn __sift_down_1a4c(
    __first: *mut pair_usize_NormalPage_ptr,
    __comp: *mut MarkCompactCollector_CollectEvacuationCandidates_Lambda,
    __len: isize,
    mut __start: isize,
) {
    // left-child of __start is at 2 * __start + 1
    // right-child of __start is at 2 * __start + 2
    let mut child = __start;
    if __len < 2 || __len.wrapping_sub(2) / 2 < child {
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
    let mut top = *_IterOps__ClassicAlgPolicy::__iter_move_pair_usize_NormalPage_ptr_ptr_0(__first.offset(__start));
    loop {
        // we are not in heap-order, swap the parent with its largest child
        pair_usize_NormalPage_ptr::op_assign(
            __first.offset(__start),
            _IterOps__ClassicAlgPolicy::__iter_move_pair_usize_NormalPage_ptr_ptr_0(__first.offset(child)),
        );
        __start = child;
        if __len.wrapping_sub(2) / 2 < child {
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
        if MarkCompactCollector_CollectEvacuationCandidates_Lambda::call(__comp, *__first.offset(child), top) {
            break;
        }
    }
    pair_usize_NormalPage_ptr::op_assign(__first.offset(__start), &raw mut top);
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
    if __len < 2 || __len.wrapping_sub(2) / 2 < child {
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
    let top = *_IterOps__ClassicAlgPolicy::__iter_move_ObjectData_ptr_0(__first.offset(__start));
    loop {
        // we are not in heap-order, swap the parent with its largest child
        *__first.offset(__start) = *_IterOps__ClassicAlgPolicy::__iter_move_ObjectData_ptr_0(__first.offset(child));
        __start = child;
        if __len.wrapping_sub(2) / 2 < child {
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
    if __len < 2 || __len.wrapping_sub(2) / 2 < child {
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
    let top = *_IterOps__ClassicAlgPolicy::__iter_move_ControlNode_ptr_ptr_0(__first.offset(__start));
    loop {
        // we are not in heap-order, swap the parent with its largest child
        *__first.offset(__start) =
            *_IterOps__ClassicAlgPolicy::__iter_move_ControlNode_ptr_ptr_0(__first.offset(child));
        __start = child;
        if __len.wrapping_sub(2) / 2 < child {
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
    if __len < 2 || __len.wrapping_sub(2) / 2 < child {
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
    let top: u32 = _IterOps__ClassicAlgPolicy::__iter_move_AtomicSlot_0(__first.base.op_add(__start as u32)).to_u32();
    loop {
        // we are not in heap-order, swap the parent with its largest child
        AtomicSlot_Reference::op_assign_Reference_ref(
            &mut __first.op_index(__start),
            _IterOps__ClassicAlgPolicy::__iter_move_AtomicSlot_0(__first.base.op_add(child as u32)),
        );
        __start = child;
        if __len.wrapping_sub(2) / 2 < child {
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
        if SortIndices_Lambda::call(__comp, __first.op_index(child).to_u32(), top) {
            break;
        }
    }
    AtomicSlot_Reference::op_assign(&mut __first.op_index(__start), top);
}

#[inline]
pub unsafe fn __sift_down_216b(
    __first: *mut Handle_String_,
    __comp: *mut Module_GetModuleNamespace_Lambda,
    __len: isize,
    mut __start: isize,
) {
    // left-child of __start is at 2 * __start + 1
    // right-child of __start is at 2 * __start + 2
    let mut child = __start;
    if __len < 2 || __len.wrapping_sub(2) / 2 < child {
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
    let top = *_IterOps__ClassicAlgPolicy::__iter_move_Handle_String__ptr_0(__first.offset(__start));
    loop {
        // we are not in heap-order, swap the parent with its largest child
        *__first.offset(__start) = *_IterOps__ClassicAlgPolicy::__iter_move_Handle_String__ptr_0(__first.offset(child));
        __start = child;
        if __len.wrapping_sub(2) / 2 < child {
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
    if __len < 2 || __len.wrapping_sub(2) / 2 < child {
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
    let top = *_IterOps__ClassicAlgPolicy::__iter_move_Variable_ptr_ptr_0(__first.offset(__start));
    loop {
        // we are not in heap-order, swap the parent with its largest child
        *__first.offset(__start) = *_IterOps__ClassicAlgPolicy::__iter_move_Variable_ptr_ptr_0(__first.offset(child));
        __start = child;
        if __len.wrapping_sub(2) / 2 < child {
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
        if CollectScopeTree_Lambda::call(__comp, *__first.offset(child), top) {
            break;
        }
    }
    *__first.offset(__start) = top;
}

#[inline]
pub unsafe fn __sift_down_004a(
    __first: __wrap_iter_u32_ptr,
    __comp: *mut Serializer_OptimizeBackReferences_Lambda,
    __len: isize,
    mut __start: isize,
) {
    // left-child of __start is at 2 * __start + 1
    // right-child of __start is at 2 * __start + 2
    let mut child = __start;
    if __len < 2 || __len.wrapping_sub(2) / 2 < child {
        return;
    }
    child = 2isize.wrapping_mul(child).wrapping_add(1);
    if child.wrapping_add(1) < __len
        && Serializer_OptimizeBackReferences_Lambda::call(
            __comp,
            *__first.op_index(child),
            *__first.op_index(child.wrapping_add(1)),
        )
    {
        // right-child exists and is greater than left-child
        child = child.wrapping_add(1);
    }
    // check if we are in heap-order
    if Serializer_OptimizeBackReferences_Lambda::call(__comp, *__first.op_index(child), *__first.op_index(__start)) {
        // we are, __start is larger than its largest child
        return;
    }
    let top = *_IterOps__ClassicAlgPolicy::__iter_move___wrap_iter_u32_ptr_0(__first.op_add(__start));
    loop {
        // we are not in heap-order, swap the parent with its largest child
        *__first.op_index(__start) =
            *_IterOps__ClassicAlgPolicy::__iter_move___wrap_iter_u32_ptr_0(__first.op_add(child));
        __start = child;
        if __len.wrapping_sub(2) / 2 < child {
            break;
        }
        // recompute the child based off of the updated parent
        child = 2isize.wrapping_mul(child).wrapping_add(1);
        if child.wrapping_add(1) < __len
            && Serializer_OptimizeBackReferences_Lambda::call(
                __comp,
                *__first.op_index(child),
                *__first.op_index(child.wrapping_add(1)),
            )
        {
            // right-child exists and is greater than left-child
            child = child.wrapping_add(1);
        }
        if Serializer_OptimizeBackReferences_Lambda::call(__comp, *__first.op_index(child), top) {
            break;
        }
    }
    *__first.op_index(__start) = top;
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
    if __len < 2 || __len.wrapping_sub(2) / 2 < child {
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
    let top = *_IterOps__ClassicAlgPolicy::__iter_move_Cluster_ptr_ptr_0(__first.offset(__start));
    loop {
        // we are not in heap-order, swap the parent with its largest child
        *__first.offset(__start) = *_IterOps__ClassicAlgPolicy::__iter_move_Cluster_ptr_ptr_0(__first.offset(child));
        __start = child;
        if __len.wrapping_sub(2) / 2 < child {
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
    if __len < 2 || __len.wrapping_sub(2) / 2 < child {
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
    let top = *_IterOps__ClassicAlgPolicy::__iter_move_BuiltinDensitySlot_ptr_0(__first.offset(__start));
    loop {
        // we are not in heap-order, swap the parent with its largest child
        *__first.offset(__start) =
            *_IterOps__ClassicAlgPolicy::__iter_move_BuiltinDensitySlot_ptr_0(__first.offset(child));
        __start = child;
        if __len.wrapping_sub(2) / 2 < child {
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
    if __len < 2 || __len.wrapping_sub(2) / 2 < child {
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
    let top = *_IterOps__ClassicAlgPolicy::__iter_move_Slot_ptr_0(__first.offset(__start));
    loop {
        // we are not in heap-order, swap the parent with its largest child
        *__first.offset(__start) = *_IterOps__ClassicAlgPolicy::__iter_move_Slot_ptr_0(__first.offset(child));
        __start = child;
        if __len.wrapping_sub(2) / 2 < child {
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
    if __len < 2 || __len.wrapping_sub(2) / 2 < child {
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
    let mut top = unique_ptr_WasmCode::new(_IterOps__ClassicAlgPolicy::__iter_move_unique_ptr_WasmCode_ptr_0(
        __first.offset(__start),
    ));
    let ___top = rt::guard(&raw mut top);
    loop {
        // we are not in heap-order, swap the parent with its largest child
        unique_ptr_WasmCode::op_assign(
            __first.offset(__start),
            _IterOps__ClassicAlgPolicy::__iter_move_unique_ptr_WasmCode_ptr_0(__first.offset(child)),
        );
        __start = child;
        if __len.wrapping_sub(2) / 2 < child {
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
        if NativeModule_TransferNewOwnedCodeLocked_Lambda::call(__comp, *__first.offset(child), top) {
            break;
        }
    }
    unique_ptr_WasmCode::op_assign(__first.offset(__start), &raw mut top);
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
    if __len < 2 || __len.wrapping_sub(2) / 2 < child {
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
    let top = *_IterOps__ClassicAlgPolicy::__iter_move_u32_ptr_0(__first.offset(__start));
    loop {
        // we are not in heap-order, swap the parent with its largest child
        *__first.offset(__start) = *_IterOps__ClassicAlgPolicy::__iter_move_u32_ptr_0(__first.offset(child));
        __start = child;
        if __len.wrapping_sub(2) / 2 < child {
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
        if ExternalReferenceList_ctor_Lambda::call(__comp, *__first.offset(child), top) {
            break;
        }
    }
    *__first.offset(__start) = top;
}

#[inline]
pub unsafe fn __sift_down_0ba0(
    __first: *mut *mut WasmCode,
    __comp: *mut WasmWrapperCache_StackEntryWrapperCacheKey_Free_Lambda,
    __len: isize,
    mut __start: isize,
) {
    // left-child of __start is at 2 * __start + 1
    // right-child of __start is at 2 * __start + 2
    let mut child = __start;
    if __len < 2 || __len.wrapping_sub(2) / 2 < child {
        return;
    }
    child = 2isize.wrapping_mul(child).wrapping_add(1);
    if child.wrapping_add(1) < __len
        && WasmWrapperCache_StackEntryWrapperCacheKey_Free_Lambda::call(
            __comp,
            *__first.offset(child),
            *__first.offset(child.wrapping_add(1)),
        )
    {
        // right-child exists and is greater than left-child
        child = child.wrapping_add(1);
    }
    // check if we are in heap-order
    if WasmWrapperCache_StackEntryWrapperCacheKey_Free_Lambda::call(
        __comp,
        *__first.offset(child),
        *__first.offset(__start),
    ) {
        // we are, __start is larger than its largest child
        return;
    }
    let top = *_IterOps__ClassicAlgPolicy::__iter_move_WasmCode_ptr_ptr_0(__first.offset(__start));
    loop {
        // we are not in heap-order, swap the parent with its largest child
        *__first.offset(__start) = *_IterOps__ClassicAlgPolicy::__iter_move_WasmCode_ptr_ptr_0(__first.offset(child));
        __start = child;
        if __len.wrapping_sub(2) / 2 < child {
            break;
        }
        // recompute the child based off of the updated parent
        child = 2isize.wrapping_mul(child).wrapping_add(1);
        if child.wrapping_add(1) < __len
            && WasmWrapperCache_StackEntryWrapperCacheKey_Free_Lambda::call(
                __comp,
                *__first.offset(child),
                *__first.offset(child.wrapping_add(1)),
            )
        {
            // right-child exists and is greater than left-child
            child = child.wrapping_add(1);
        }
        if WasmWrapperCache_StackEntryWrapperCacheKey_Free_Lambda::call(__comp, *__first.offset(child), top) {
            break;
        }
    }
    *__first.offset(__start) = top;
}

#[inline]
pub unsafe fn __sift_down_1efb(
    __first: *mut *mut WasmCode,
    __comp: *mut WasmWrapperCache_ImportWrapperCacheKey_Free_Lambda,
    __len: isize,
    mut __start: isize,
) {
    // left-child of __start is at 2 * __start + 1
    // right-child of __start is at 2 * __start + 2
    let mut child = __start;
    if __len < 2 || __len.wrapping_sub(2) / 2 < child {
        return;
    }
    child = 2isize.wrapping_mul(child).wrapping_add(1);
    if child.wrapping_add(1) < __len
        && WasmWrapperCache_ImportWrapperCacheKey_Free_Lambda::call(
            __comp,
            *__first.offset(child),
            *__first.offset(child.wrapping_add(1)),
        )
    {
        // right-child exists and is greater than left-child
        child = child.wrapping_add(1);
    }
    // check if we are in heap-order
    if WasmWrapperCache_ImportWrapperCacheKey_Free_Lambda::call(
        __comp,
        *__first.offset(child),
        *__first.offset(__start),
    ) {
        // we are, __start is larger than its largest child
        return;
    }
    let top = *_IterOps__ClassicAlgPolicy::__iter_move_WasmCode_ptr_ptr_0(__first.offset(__start));
    loop {
        // we are not in heap-order, swap the parent with its largest child
        *__first.offset(__start) = *_IterOps__ClassicAlgPolicy::__iter_move_WasmCode_ptr_ptr_0(__first.offset(child));
        __start = child;
        if __len.wrapping_sub(2) / 2 < child {
            break;
        }
        // recompute the child based off of the updated parent
        child = 2isize.wrapping_mul(child).wrapping_add(1);
        if child.wrapping_add(1) < __len
            && WasmWrapperCache_ImportWrapperCacheKey_Free_Lambda::call(
                __comp,
                *__first.offset(child),
                *__first.offset(child.wrapping_add(1)),
            )
        {
            // right-child exists and is greater than left-child
            child = child.wrapping_add(1);
        }
        if WasmWrapperCache_ImportWrapperCacheKey_Free_Lambda::call(__comp, *__first.offset(child), top) {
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
    if __len < 2 || __len.wrapping_sub(2) / 2 < child {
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
    let mut top = *_IterOps__ClassicAlgPolicy::__iter_move_BreakLocation_ptr_0(__first.offset(__start));
    loop {
        // we are not in heap-order, swap the parent with its largest child
        BreakLocation::op_assign(
            __first.offset(__start),
            _IterOps__ClassicAlgPolicy::__iter_move_BreakLocation_ptr_0(__first.offset(child)),
        );
        __start = child;
        if __len.wrapping_sub(2) / 2 < child {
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
        if rt::known(*__comp)(__first.offset(child), &raw const top) {
            break;
        }
    }
    BreakLocation::op_assign(__first.offset(__start), &raw mut top);
}

#[inline]
pub unsafe fn __sift_down_40a8(
    __first: *mut CoverageBlock,
    __comp: *mut Option<unsafe fn(*const CoverageBlock, *const CoverageBlock) -> bool>,
    __len: isize,
    mut __start: isize,
) {
    // left-child of __start is at 2 * __start + 1
    // right-child of __start is at 2 * __start + 2
    let mut child = __start;
    if __len < 2 || __len.wrapping_sub(2) / 2 < child {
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
    let top = *_IterOps__ClassicAlgPolicy::__iter_move_CoverageBlock_ptr_0(__first.offset(__start));
    loop {
        // we are not in heap-order, swap the parent with its largest child
        *__first.offset(__start) = *_IterOps__ClassicAlgPolicy::__iter_move_CoverageBlock_ptr_0(__first.offset(child));
        __start = child;
        if __len.wrapping_sub(2) / 2 < child {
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
        if rt::known(*__comp)(__first.offset(child), &raw const top) {
            break;
        }
    }
    *__first.offset(__start) = top;
}

#[inline]
pub unsafe fn __sift_down_c29b(
    __first: *mut *mut NormalPage,
    __comp: *mut Option<unsafe fn(*const NormalPage, *const NormalPage) -> bool>,
    __len: isize,
    mut __start: isize,
) {
    // left-child of __start is at 2 * __start + 1
    // right-child of __start is at 2 * __start + 2
    let mut child = __start;
    if __len < 2 || __len.wrapping_sub(2) / 2 < child {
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
    let top = *_IterOps__ClassicAlgPolicy::__iter_move_NormalPage_ptr_ptr_0(__first.offset(__start));
    loop {
        // we are not in heap-order, swap the parent with its largest child
        *__first.offset(__start) = *_IterOps__ClassicAlgPolicy::__iter_move_NormalPage_ptr_ptr_0(__first.offset(child));
        __start = child;
        if __len.wrapping_sub(2) / 2 < child {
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
        if rt::known(*__comp)(*__first.offset(child), top) {
            break;
        }
    }
    *__first.offset(__start) = top;
}

#[inline]
pub unsafe fn __sift_down_e935(
    __first: *mut NumberFormatSpan,
    __comp: *mut Option<unsafe fn(*const NumberFormatSpan, *const NumberFormatSpan) -> bool>,
    __len: isize,
    mut __start: isize,
) {
    // left-child of __start is at 2 * __start + 1
    // right-child of __start is at 2 * __start + 2
    let mut child = __start;
    if __len < 2 || __len.wrapping_sub(2) / 2 < child {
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
    let top = *_IterOps__ClassicAlgPolicy::__iter_move_NumberFormatSpan_ptr_0(__first.offset(__start));
    loop {
        // we are not in heap-order, swap the parent with its largest child
        *__first.offset(__start) =
            *_IterOps__ClassicAlgPolicy::__iter_move_NumberFormatSpan_ptr_0(__first.offset(child));
        __start = child;
        if __len.wrapping_sub(2) / 2 < child {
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
        if rt::known(*__comp)(__first.offset(child), &raw const top) {
            break;
        }
    }
    *__first.offset(__start) = top;
}

#[inline]
pub unsafe fn __sift_down_9b1a(
    __first: *mut *mut MoveOperands,
    __comp: *mut Option<unsafe fn(*const MoveOperands, *const MoveOperands) -> bool>,
    __len: isize,
    mut __start: isize,
) {
    // left-child of __start is at 2 * __start + 1
    // right-child of __start is at 2 * __start + 2
    let mut child = __start;
    if __len < 2 || __len.wrapping_sub(2) / 2 < child {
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
    let top = *_IterOps__ClassicAlgPolicy::__iter_move_MoveOperands_ptr_ptr_0(__first.offset(__start));
    loop {
        // we are not in heap-order, swap the parent with its largest child
        *__first.offset(__start) =
            *_IterOps__ClassicAlgPolicy::__iter_move_MoveOperands_ptr_ptr_0(__first.offset(child));
        __start = child;
        if __len.wrapping_sub(2) / 2 < child {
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
        if rt::known(*__comp)(*__first.offset(child), top) {
            break;
        }
    }
    *__first.offset(__start) = top;
}

#[inline]
pub unsafe fn __sift_down_12e5(
    __first: *mut f64,
    __comp: *mut Option<unsafe fn(f64, f64) -> bool>,
    __len: isize,
    mut __start: isize,
) {
    // left-child of __start is at 2 * __start + 1
    // right-child of __start is at 2 * __start + 2
    let mut child = __start;
    if __len < 2 || __len.wrapping_sub(2) / 2 < child {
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
    let top = *_IterOps__ClassicAlgPolicy::__iter_move_f64_ptr_0(__first.offset(__start));
    loop {
        // we are not in heap-order, swap the parent with its largest child
        *__first.offset(__start) = *_IterOps__ClassicAlgPolicy::__iter_move_f64_ptr_0(__first.offset(child));
        __start = child;
        if __len.wrapping_sub(2) / 2 < child {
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
        if rt::known(*__comp)(*__first.offset(child), top) {
            break;
        }
    }
    *__first.offset(__start) = top;
}

#[inline]
pub unsafe fn __sift_down_1a0d(
    __first: UnalignedSlot_f64,
    __comp: *mut Option<unsafe fn(f64, f64) -> bool>,
    __len: i32,
    mut __start: i32,
) {
    // left-child of __start is at 2 * __start + 1
    // right-child of __start is at 2 * __start + 2
    let mut child = __start;
    if __len < 2 || __len.wrapping_sub(2) / 2 < child {
        return;
    }
    child = 2i32.wrapping_mul(child).wrapping_add(1);
    if child.wrapping_add(1) < __len
        && rt::known(*__comp)(__first.op_index(child).to_f64(), __first.op_index(child.wrapping_add(1)).to_f64())
    {
        // right-child exists and is greater than left-child
        child = child.wrapping_add(1);
    }
    // check if we are in heap-order
    if rt::known(*__comp)(__first.op_index(child).to_f64(), __first.op_index(__start).to_f64()) {
        // we are, __start is larger than its largest child
        return;
    }
    let top: f64 =
        _IterOps__ClassicAlgPolicy::__iter_move_UnalignedSlot_f64_0(__first.base.op_add(__start as u32)).to_f64();
    loop {
        // we are not in heap-order, swap the parent with its largest child
        UnalignedSlot_f64_Reference::op_assign_Reference_ref(
            &mut __first.op_index(__start),
            _IterOps__ClassicAlgPolicy::__iter_move_UnalignedSlot_f64_0(__first.base.op_add(child as u32)),
        );
        __start = child;
        if __len.wrapping_sub(2) / 2 < child {
            break;
        }
        // recompute the child based off of the updated parent
        child = 2i32.wrapping_mul(child).wrapping_add(1);
        if child.wrapping_add(1) < __len
            && rt::known(*__comp)(__first.op_index(child).to_f64(), __first.op_index(child.wrapping_add(1)).to_f64())
        {
            // right-child exists and is greater than left-child
            child = child.wrapping_add(1);
        }
        if rt::known(*__comp)(__first.op_index(child).to_f64(), top) {
            break;
        }
    }
    UnalignedSlot_f64_Reference::op_assign(&mut __first.op_index(__start), top);
}

#[inline]
pub unsafe fn __sift_down_5f1a(
    __first: *mut f32,
    __comp: *mut Option<unsafe fn(f32, f32) -> bool>,
    __len: isize,
    mut __start: isize,
) {
    // left-child of __start is at 2 * __start + 1
    // right-child of __start is at 2 * __start + 2
    let mut child = __start;
    if __len < 2 || __len.wrapping_sub(2) / 2 < child {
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
    let top = *_IterOps__ClassicAlgPolicy::__iter_move_f32_ptr_0(__first.offset(__start));
    loop {
        // we are not in heap-order, swap the parent with its largest child
        *__first.offset(__start) = *_IterOps__ClassicAlgPolicy::__iter_move_f32_ptr_0(__first.offset(child));
        __start = child;
        if __len.wrapping_sub(2) / 2 < child {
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
        if rt::known(*__comp)(*__first.offset(child), top) {
            break;
        }
    }
    *__first.offset(__start) = top;
}

#[inline]
pub unsafe fn __sift_down_5c7d(
    __first: UnalignedSlot_f32,
    __comp: *mut Option<unsafe fn(f32, f32) -> bool>,
    __len: i32,
    mut __start: i32,
) {
    // left-child of __start is at 2 * __start + 1
    // right-child of __start is at 2 * __start + 2
    let mut child = __start;
    if __len < 2 || __len.wrapping_sub(2) / 2 < child {
        return;
    }
    child = 2i32.wrapping_mul(child).wrapping_add(1);
    if child.wrapping_add(1) < __len
        && rt::known(*__comp)(__first.op_index(child).to_f32(), __first.op_index(child.wrapping_add(1)).to_f32())
    {
        // right-child exists and is greater than left-child
        child = child.wrapping_add(1);
    }
    // check if we are in heap-order
    if rt::known(*__comp)(__first.op_index(child).to_f32(), __first.op_index(__start).to_f32()) {
        // we are, __start is larger than its largest child
        return;
    }
    let top: f32 =
        _IterOps__ClassicAlgPolicy::__iter_move_UnalignedSlot_f32_0(__first.base.op_add(__start as u32)).to_f32();
    loop {
        // we are not in heap-order, swap the parent with its largest child
        UnalignedSlot_f32_Reference::op_assign_Reference_ref(
            &mut __first.op_index(__start),
            _IterOps__ClassicAlgPolicy::__iter_move_UnalignedSlot_f32_0(__first.base.op_add(child as u32)),
        );
        __start = child;
        if __len.wrapping_sub(2) / 2 < child {
            break;
        }
        // recompute the child based off of the updated parent
        child = 2i32.wrapping_mul(child).wrapping_add(1);
        if child.wrapping_add(1) < __len
            && rt::known(*__comp)(__first.op_index(child).to_f32(), __first.op_index(child.wrapping_add(1)).to_f32())
        {
            // right-child exists and is greater than left-child
            child = child.wrapping_add(1);
        }
        if rt::known(*__comp)(__first.op_index(child).to_f32(), top) {
            break;
        }
    }
    UnalignedSlot_f32_Reference::op_assign(&mut __first.op_index(__start), top);
}

#[inline]
pub unsafe fn __sift_down_2519(
    __first: *mut i32,
    __comp: *mut Option<unsafe fn(i32, i32) -> bool>,
    __len: isize,
    mut __start: isize,
) {
    // left-child of __start is at 2 * __start + 1
    // right-child of __start is at 2 * __start + 2
    let mut child = __start;
    if __len < 2 || __len.wrapping_sub(2) / 2 < child {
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
    let top = *_IterOps__ClassicAlgPolicy::__iter_move_i32_ptr_0(__first.offset(__start));
    loop {
        // we are not in heap-order, swap the parent with its largest child
        *__first.offset(__start) = *_IterOps__ClassicAlgPolicy::__iter_move_i32_ptr_0(__first.offset(child));
        __start = child;
        if __len.wrapping_sub(2) / 2 < child {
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
        if rt::known(*__comp)(*__first.offset(child), top) {
            break;
        }
    }
    *__first.offset(__start) = top;
}

#[inline]
pub unsafe fn __sift_down_1075(
    __first: UnalignedSlot_i32,
    __comp: *mut Option<unsafe fn(i32, i32) -> bool>,
    __len: i32,
    mut __start: i32,
) {
    // left-child of __start is at 2 * __start + 1
    // right-child of __start is at 2 * __start + 2
    let mut child = __start;
    if __len < 2 || __len.wrapping_sub(2) / 2 < child {
        return;
    }
    child = 2i32.wrapping_mul(child).wrapping_add(1);
    if child.wrapping_add(1) < __len
        && rt::known(*__comp)(__first.op_index(child).to_i32(), __first.op_index(child.wrapping_add(1)).to_i32())
    {
        // right-child exists and is greater than left-child
        child = child.wrapping_add(1);
    }
    // check if we are in heap-order
    if rt::known(*__comp)(__first.op_index(child).to_i32(), __first.op_index(__start).to_i32()) {
        // we are, __start is larger than its largest child
        return;
    }
    let top: i32 =
        _IterOps__ClassicAlgPolicy::__iter_move_UnalignedSlot_i32_0(__first.base.op_add(__start as u32)).to_i32();
    loop {
        // we are not in heap-order, swap the parent with its largest child
        UnalignedSlot_i32_Reference::op_assign_Reference_ref(
            &mut __first.op_index(__start),
            _IterOps__ClassicAlgPolicy::__iter_move_UnalignedSlot_i32_0(__first.base.op_add(child as u32)),
        );
        __start = child;
        if __len.wrapping_sub(2) / 2 < child {
            break;
        }
        // recompute the child based off of the updated parent
        child = 2i32.wrapping_mul(child).wrapping_add(1);
        if child.wrapping_add(1) < __len
            && rt::known(*__comp)(__first.op_index(child).to_i32(), __first.op_index(child.wrapping_add(1)).to_i32())
        {
            // right-child exists and is greater than left-child
            child = child.wrapping_add(1);
        }
        if rt::known(*__comp)(__first.op_index(child).to_i32(), top) {
            break;
        }
    }
    UnalignedSlot_i32_Reference::op_assign(&mut __first.op_index(__start), top);
}

#[inline]
pub unsafe fn __sift_down_d8f5(
    __first: *mut isize,
    __comp: *mut Option<unsafe fn(isize, isize) -> bool>,
    __len: isize,
    mut __start: isize,
) {
    // left-child of __start is at 2 * __start + 1
    // right-child of __start is at 2 * __start + 2
    let mut child = __start;
    if __len < 2 || __len.wrapping_sub(2) / 2 < child {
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
    let top = *_IterOps__ClassicAlgPolicy::__iter_move_isize_ptr_0(__first.offset(__start));
    loop {
        // we are not in heap-order, swap the parent with its largest child
        *__first.offset(__start) = *_IterOps__ClassicAlgPolicy::__iter_move_isize_ptr_0(__first.offset(child));
        __start = child;
        if __len.wrapping_sub(2) / 2 < child {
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
        if rt::known(*__comp)(*__first.offset(child), top) {
            break;
        }
    }
    *__first.offset(__start) = top;
}

#[inline]
pub unsafe fn __sift_down_bf2b(
    __first: UnalignedSlot_isize,
    __comp: *mut Option<unsafe fn(isize, isize) -> bool>,
    __len: i32,
    mut __start: i32,
) {
    // left-child of __start is at 2 * __start + 1
    // right-child of __start is at 2 * __start + 2
    let mut child = __start;
    if __len < 2 || __len.wrapping_sub(2) / 2 < child {
        return;
    }
    child = 2i32.wrapping_mul(child).wrapping_add(1);
    if child.wrapping_add(1) < __len
        && rt::known(*__comp)(__first.op_index(child).to_isize(), __first.op_index(child.wrapping_add(1)).to_isize())
    {
        // right-child exists and is greater than left-child
        child = child.wrapping_add(1);
    }
    // check if we are in heap-order
    if rt::known(*__comp)(__first.op_index(child).to_isize(), __first.op_index(__start).to_isize()) {
        // we are, __start is larger than its largest child
        return;
    }
    let top: isize =
        _IterOps__ClassicAlgPolicy::__iter_move_UnalignedSlot_isize_0(__first.base.op_add(__start as u32)).to_isize();
    loop {
        // we are not in heap-order, swap the parent with its largest child
        UnalignedSlot_isize_Reference::op_assign_Reference_ref(
            &mut __first.op_index(__start),
            _IterOps__ClassicAlgPolicy::__iter_move_UnalignedSlot_isize_0(__first.base.op_add(child as u32)),
        );
        __start = child;
        if __len.wrapping_sub(2) / 2 < child {
            break;
        }
        // recompute the child based off of the updated parent
        child = 2i32.wrapping_mul(child).wrapping_add(1);
        if child.wrapping_add(1) < __len
            && rt::known(*__comp)(
                __first.op_index(child).to_isize(),
                __first.op_index(child.wrapping_add(1)).to_isize(),
            )
        {
            // right-child exists and is greater than left-child
            child = child.wrapping_add(1);
        }
        if rt::known(*__comp)(__first.op_index(child).to_isize(), top) {
            break;
        }
    }
    UnalignedSlot_isize_Reference::op_assign(&mut __first.op_index(__start), top);
}

#[inline]
pub unsafe fn __sift_down_f03f(
    __first: *mut i16,
    __comp: *mut Option<unsafe fn(i16, i16) -> bool>,
    __len: isize,
    mut __start: isize,
) {
    // left-child of __start is at 2 * __start + 1
    // right-child of __start is at 2 * __start + 2
    let mut child = __start;
    if __len < 2 || __len.wrapping_sub(2) / 2 < child {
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
    let top = *_IterOps__ClassicAlgPolicy::__iter_move_i16_ptr_0(__first.offset(__start));
    loop {
        // we are not in heap-order, swap the parent with its largest child
        *__first.offset(__start) = *_IterOps__ClassicAlgPolicy::__iter_move_i16_ptr_0(__first.offset(child));
        __start = child;
        if __len.wrapping_sub(2) / 2 < child {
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
        if rt::known(*__comp)(*__first.offset(child), top) {
            break;
        }
    }
    *__first.offset(__start) = top;
}

#[inline]
pub unsafe fn __sift_down_9dd5(
    __first: UnalignedSlot_i16,
    __comp: *mut Option<unsafe fn(i16, i16) -> bool>,
    __len: i32,
    mut __start: i32,
) {
    // left-child of __start is at 2 * __start + 1
    // right-child of __start is at 2 * __start + 2
    let mut child = __start;
    if __len < 2 || __len.wrapping_sub(2) / 2 < child {
        return;
    }
    child = 2i32.wrapping_mul(child).wrapping_add(1);
    if child.wrapping_add(1) < __len
        && rt::known(*__comp)(__first.op_index(child).to_i16(), __first.op_index(child.wrapping_add(1)).to_i16())
    {
        // right-child exists and is greater than left-child
        child = child.wrapping_add(1);
    }
    // check if we are in heap-order
    if rt::known(*__comp)(__first.op_index(child).to_i16(), __first.op_index(__start).to_i16()) {
        // we are, __start is larger than its largest child
        return;
    }
    let top: i16 =
        _IterOps__ClassicAlgPolicy::__iter_move_UnalignedSlot_i16_0(__first.base.op_add(__start as u32)).to_i16();
    loop {
        // we are not in heap-order, swap the parent with its largest child
        UnalignedSlot_i16_Reference::op_assign_Reference_ref(
            &mut __first.op_index(__start),
            _IterOps__ClassicAlgPolicy::__iter_move_UnalignedSlot_i16_0(__first.base.op_add(child as u32)),
        );
        __start = child;
        if __len.wrapping_sub(2) / 2 < child {
            break;
        }
        // recompute the child based off of the updated parent
        child = 2i32.wrapping_mul(child).wrapping_add(1);
        if child.wrapping_add(1) < __len
            && rt::known(*__comp)(__first.op_index(child).to_i16(), __first.op_index(child.wrapping_add(1)).to_i16())
        {
            // right-child exists and is greater than left-child
            child = child.wrapping_add(1);
        }
        if rt::known(*__comp)(__first.op_index(child).to_i16(), top) {
            break;
        }
    }
    UnalignedSlot_i16_Reference::op_assign(&mut __first.op_index(__start), top);
}

#[inline]
pub unsafe fn __sift_down_7dd5(
    __first: *mut i8,
    __comp: *mut Option<unsafe fn(i8, i8) -> bool>,
    __len: isize,
    mut __start: isize,
) {
    // left-child of __start is at 2 * __start + 1
    // right-child of __start is at 2 * __start + 2
    let mut child = __start;
    if __len < 2 || __len.wrapping_sub(2) / 2 < child {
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
    let top = *_IterOps__ClassicAlgPolicy::__iter_move_i8_ptr_0(__first.offset(__start));
    loop {
        // we are not in heap-order, swap the parent with its largest child
        *__first.offset(__start) = *_IterOps__ClassicAlgPolicy::__iter_move_i8_ptr_0(__first.offset(child));
        __start = child;
        if __len.wrapping_sub(2) / 2 < child {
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
        if rt::known(*__comp)(*__first.offset(child), top) {
            break;
        }
    }
    *__first.offset(__start) = top;
}

#[inline]
pub unsafe fn __sift_down_464c(
    __first: UnalignedSlot_i8,
    __comp: *mut Option<unsafe fn(i8, i8) -> bool>,
    __len: i32,
    mut __start: i32,
) {
    // left-child of __start is at 2 * __start + 1
    // right-child of __start is at 2 * __start + 2
    let mut child = __start;
    if __len < 2 || __len.wrapping_sub(2) / 2 < child {
        return;
    }
    child = 2i32.wrapping_mul(child).wrapping_add(1);
    if child.wrapping_add(1) < __len
        && rt::known(*__comp)(__first.op_index(child).to_i8(), __first.op_index(child.wrapping_add(1)).to_i8())
    {
        // right-child exists and is greater than left-child
        child = child.wrapping_add(1);
    }
    // check if we are in heap-order
    if rt::known(*__comp)(__first.op_index(child).to_i8(), __first.op_index(__start).to_i8()) {
        // we are, __start is larger than its largest child
        return;
    }
    let top: i8 =
        _IterOps__ClassicAlgPolicy::__iter_move_UnalignedSlot_i8_0(__first.base.op_add(__start as u32)).to_i8();
    loop {
        // we are not in heap-order, swap the parent with its largest child
        UnalignedSlot_i8_Reference::op_assign_Reference_ref(
            &mut __first.op_index(__start),
            _IterOps__ClassicAlgPolicy::__iter_move_UnalignedSlot_i8_0(__first.base.op_add(child as u32)),
        );
        __start = child;
        if __len.wrapping_sub(2) / 2 < child {
            break;
        }
        // recompute the child based off of the updated parent
        child = 2i32.wrapping_mul(child).wrapping_add(1);
        if child.wrapping_add(1) < __len
            && rt::known(*__comp)(__first.op_index(child).to_i8(), __first.op_index(child.wrapping_add(1)).to_i8())
        {
            // right-child exists and is greater than left-child
            child = child.wrapping_add(1);
        }
        if rt::known(*__comp)(__first.op_index(child).to_i8(), top) {
            break;
        }
    }
    UnalignedSlot_i8_Reference::op_assign(&mut __first.op_index(__start), top);
}

#[inline]
pub unsafe fn __sift_down_5e52(
    __first: *mut u8,
    __comp: *mut Option<unsafe fn(u8, u8) -> bool>,
    __len: isize,
    mut __start: isize,
) {
    // left-child of __start is at 2 * __start + 1
    // right-child of __start is at 2 * __start + 2
    let mut child = __start;
    if __len < 2 || __len.wrapping_sub(2) / 2 < child {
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
    let top = *_IterOps__ClassicAlgPolicy::__iter_move_u8_ptr_0(__first.offset(__start));
    loop {
        // we are not in heap-order, swap the parent with its largest child
        *__first.offset(__start) = *_IterOps__ClassicAlgPolicy::__iter_move_u8_ptr_0(__first.offset(child));
        __start = child;
        if __len.wrapping_sub(2) / 2 < child {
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
        if rt::known(*__comp)(*__first.offset(child), top) {
            break;
        }
    }
    *__first.offset(__start) = top;
}

#[inline]
pub unsafe fn __sift_down_d169(
    __first: UnalignedSlot_u8,
    __comp: *mut Option<unsafe fn(u8, u8) -> bool>,
    __len: i32,
    mut __start: i32,
) {
    // left-child of __start is at 2 * __start + 1
    // right-child of __start is at 2 * __start + 2
    let mut child = __start;
    if __len < 2 || __len.wrapping_sub(2) / 2 < child {
        return;
    }
    child = 2i32.wrapping_mul(child).wrapping_add(1);
    if child.wrapping_add(1) < __len
        && rt::known(*__comp)(__first.op_index(child).to_u8(), __first.op_index(child.wrapping_add(1)).to_u8())
    {
        // right-child exists and is greater than left-child
        child = child.wrapping_add(1);
    }
    // check if we are in heap-order
    if rt::known(*__comp)(__first.op_index(child).to_u8(), __first.op_index(__start).to_u8()) {
        // we are, __start is larger than its largest child
        return;
    }
    let top: u8 =
        _IterOps__ClassicAlgPolicy::__iter_move_UnalignedSlot_u8_0(__first.base.op_add(__start as u32)).to_u8();
    loop {
        // we are not in heap-order, swap the parent with its largest child
        UnalignedSlot_u8_Reference::op_assign_Reference_ref(
            &mut __first.op_index(__start),
            _IterOps__ClassicAlgPolicy::__iter_move_UnalignedSlot_u8_0(__first.base.op_add(child as u32)),
        );
        __start = child;
        if __len.wrapping_sub(2) / 2 < child {
            break;
        }
        // recompute the child based off of the updated parent
        child = 2i32.wrapping_mul(child).wrapping_add(1);
        if child.wrapping_add(1) < __len
            && rt::known(*__comp)(__first.op_index(child).to_u8(), __first.op_index(child.wrapping_add(1)).to_u8())
        {
            // right-child exists and is greater than left-child
            child = child.wrapping_add(1);
        }
        if rt::known(*__comp)(__first.op_index(child).to_u8(), top) {
            break;
        }
    }
    UnalignedSlot_u8_Reference::op_assign(&mut __first.op_index(__start), top);
}

#[inline]
pub unsafe fn __sift_down_1cde(
    __first: *mut u32,
    __comp: *mut Option<unsafe fn(u32, u32) -> bool>,
    __len: isize,
    mut __start: isize,
) {
    // left-child of __start is at 2 * __start + 1
    // right-child of __start is at 2 * __start + 2
    let mut child = __start;
    if __len < 2 || __len.wrapping_sub(2) / 2 < child {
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
    let top = *_IterOps__ClassicAlgPolicy::__iter_move_u32_ptr_0(__first.offset(__start));
    loop {
        // we are not in heap-order, swap the parent with its largest child
        *__first.offset(__start) = *_IterOps__ClassicAlgPolicy::__iter_move_u32_ptr_0(__first.offset(child));
        __start = child;
        if __len.wrapping_sub(2) / 2 < child {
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
        if rt::known(*__comp)(*__first.offset(child), top) {
            break;
        }
    }
    *__first.offset(__start) = top;
}

#[inline]
pub unsafe fn __sift_down_94f7(
    __first: UnalignedSlot_u32,
    __comp: *mut Option<unsafe fn(u32, u32) -> bool>,
    __len: i32,
    mut __start: i32,
) {
    // left-child of __start is at 2 * __start + 1
    // right-child of __start is at 2 * __start + 2
    let mut child = __start;
    if __len < 2 || __len.wrapping_sub(2) / 2 < child {
        return;
    }
    child = 2i32.wrapping_mul(child).wrapping_add(1);
    if child.wrapping_add(1) < __len
        && rt::known(*__comp)(__first.op_index(child).to_u32(), __first.op_index(child.wrapping_add(1)).to_u32())
    {
        // right-child exists and is greater than left-child
        child = child.wrapping_add(1);
    }
    // check if we are in heap-order
    if rt::known(*__comp)(__first.op_index(child).to_u32(), __first.op_index(__start).to_u32()) {
        // we are, __start is larger than its largest child
        return;
    }
    let top: u32 =
        _IterOps__ClassicAlgPolicy::__iter_move_UnalignedSlot_u32_0(__first.base.op_add(__start as u32)).to_u32();
    loop {
        // we are not in heap-order, swap the parent with its largest child
        UnalignedSlot_u32_Reference::op_assign_Reference_ref(
            &mut __first.op_index(__start),
            _IterOps__ClassicAlgPolicy::__iter_move_UnalignedSlot_u32_0(__first.base.op_add(child as u32)),
        );
        __start = child;
        if __len.wrapping_sub(2) / 2 < child {
            break;
        }
        // recompute the child based off of the updated parent
        child = 2i32.wrapping_mul(child).wrapping_add(1);
        if child.wrapping_add(1) < __len
            && rt::known(*__comp)(__first.op_index(child).to_u32(), __first.op_index(child.wrapping_add(1)).to_u32())
        {
            // right-child exists and is greater than left-child
            child = child.wrapping_add(1);
        }
        if rt::known(*__comp)(__first.op_index(child).to_u32(), top) {
            break;
        }
    }
    UnalignedSlot_u32_Reference::op_assign(&mut __first.op_index(__start), top);
}

#[inline]
pub unsafe fn __sift_down_c832(
    __first: *mut usize,
    __comp: *mut Option<unsafe fn(usize, usize) -> bool>,
    __len: isize,
    mut __start: isize,
) {
    // left-child of __start is at 2 * __start + 1
    // right-child of __start is at 2 * __start + 2
    let mut child = __start;
    if __len < 2 || __len.wrapping_sub(2) / 2 < child {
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
    let top = *_IterOps__ClassicAlgPolicy::__iter_move_usize_ptr_0(__first.offset(__start));
    loop {
        // we are not in heap-order, swap the parent with its largest child
        *__first.offset(__start) = *_IterOps__ClassicAlgPolicy::__iter_move_usize_ptr_0(__first.offset(child));
        __start = child;
        if __len.wrapping_sub(2) / 2 < child {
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
        if rt::known(*__comp)(*__first.offset(child), top) {
            break;
        }
    }
    *__first.offset(__start) = top;
}

#[inline]
pub unsafe fn __sift_down_3804(
    __first: UnalignedSlot_usize,
    __comp: *mut Option<unsafe fn(usize, usize) -> bool>,
    __len: i32,
    mut __start: i32,
) {
    // left-child of __start is at 2 * __start + 1
    // right-child of __start is at 2 * __start + 2
    let mut child = __start;
    if __len < 2 || __len.wrapping_sub(2) / 2 < child {
        return;
    }
    child = 2i32.wrapping_mul(child).wrapping_add(1);
    if child.wrapping_add(1) < __len
        && rt::known(*__comp)(__first.op_index(child).to_usize(), __first.op_index(child.wrapping_add(1)).to_usize())
    {
        // right-child exists and is greater than left-child
        child = child.wrapping_add(1);
    }
    // check if we are in heap-order
    if rt::known(*__comp)(__first.op_index(child).to_usize(), __first.op_index(__start).to_usize()) {
        // we are, __start is larger than its largest child
        return;
    }
    let top: usize =
        _IterOps__ClassicAlgPolicy::__iter_move_UnalignedSlot_usize_0(__first.base.op_add(__start as u32)).to_usize();
    loop {
        // we are not in heap-order, swap the parent with its largest child
        UnalignedSlot_usize_Reference::op_assign_Reference_ref(
            &mut __first.op_index(__start),
            _IterOps__ClassicAlgPolicy::__iter_move_UnalignedSlot_usize_0(__first.base.op_add(child as u32)),
        );
        __start = child;
        if __len.wrapping_sub(2) / 2 < child {
            break;
        }
        // recompute the child based off of the updated parent
        child = 2i32.wrapping_mul(child).wrapping_add(1);
        if child.wrapping_add(1) < __len
            && rt::known(*__comp)(
                __first.op_index(child).to_usize(),
                __first.op_index(child.wrapping_add(1)).to_usize(),
            )
        {
            // right-child exists and is greater than left-child
            child = child.wrapping_add(1);
        }
        if rt::known(*__comp)(__first.op_index(child).to_usize(), top) {
            break;
        }
    }
    UnalignedSlot_usize_Reference::op_assign(&mut __first.op_index(__start), top);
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
    if __len < 2 || __len.wrapping_sub(2) / 2 < child {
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
    let top = *_IterOps__ClassicAlgPolicy::__iter_move_f64_ptr_0(__first.offset(__start));
    loop {
        // we are not in heap-order, swap the parent with its largest child
        *__first.offset(__start) = *_IterOps__ClassicAlgPolicy::__iter_move_f64_ptr_0(__first.offset(child));
        __start = child;
        if __len.wrapping_sub(2) / 2 < child {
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
    if __len < 2 || __len.wrapping_sub(2) / 2 < child {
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
    let top = *_IterOps__ClassicAlgPolicy::__iter_move_f32_ptr_0(__first.offset(__start));
    loop {
        // we are not in heap-order, swap the parent with its largest child
        *__first.offset(__start) = *_IterOps__ClassicAlgPolicy::__iter_move_f32_ptr_0(__first.offset(child));
        __start = child;
        if __len.wrapping_sub(2) / 2 < child {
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
    if __len < 2 || __len.wrapping_sub(2) / 2 < child {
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
    let top = *_IterOps__ClassicAlgPolicy::__iter_move_i32_ptr_0(__first.offset(__start));
    loop {
        // we are not in heap-order, swap the parent with its largest child
        *__first.offset(__start) = *_IterOps__ClassicAlgPolicy::__iter_move_i32_ptr_0(__first.offset(child));
        __start = child;
        if __len.wrapping_sub(2) / 2 < child {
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
    if __len < 2 || __len.wrapping_sub(2) / 2 < child {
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
    let top = *_IterOps__ClassicAlgPolicy::__iter_move_isize_ptr_0(__first.offset(__start));
    loop {
        // we are not in heap-order, swap the parent with its largest child
        *__first.offset(__start) = *_IterOps__ClassicAlgPolicy::__iter_move_isize_ptr_0(__first.offset(child));
        __start = child;
        if __len.wrapping_sub(2) / 2 < child {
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
    if __len < 2 || __len.wrapping_sub(2) / 2 < child {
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
    let top = *_IterOps__ClassicAlgPolicy::__iter_move_i16_ptr_0(__first.offset(__start));
    loop {
        // we are not in heap-order, swap the parent with its largest child
        *__first.offset(__start) = *_IterOps__ClassicAlgPolicy::__iter_move_i16_ptr_0(__first.offset(child));
        __start = child;
        if __len.wrapping_sub(2) / 2 < child {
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
    if __len < 2 || __len.wrapping_sub(2) / 2 < child {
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
    let top = *_IterOps__ClassicAlgPolicy::__iter_move_i8_ptr_0(__first.offset(__start));
    loop {
        // we are not in heap-order, swap the parent with its largest child
        *__first.offset(__start) = *_IterOps__ClassicAlgPolicy::__iter_move_i8_ptr_0(__first.offset(child));
        __start = child;
        if __len.wrapping_sub(2) / 2 < child {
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
    if __len < 2 || __len.wrapping_sub(2) / 2 < child {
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
    let top = *_IterOps__ClassicAlgPolicy::__iter_move_u8_ptr_0(__first.offset(__start));
    loop {
        // we are not in heap-order, swap the parent with its largest child
        *__first.offset(__start) = *_IterOps__ClassicAlgPolicy::__iter_move_u8_ptr_0(__first.offset(child));
        __start = child;
        if __len.wrapping_sub(2) / 2 < child {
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
    if __len < 2 || __len.wrapping_sub(2) / 2 < child {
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
    let top = *_IterOps__ClassicAlgPolicy::__iter_move_u32_ptr_0(__first.offset(__start));
    loop {
        // we are not in heap-order, swap the parent with its largest child
        *__first.offset(__start) = *_IterOps__ClassicAlgPolicy::__iter_move_u32_ptr_0(__first.offset(child));
        __start = child;
        if __len.wrapping_sub(2) / 2 < child {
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
    if __len < 2 || __len.wrapping_sub(2) / 2 < child {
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
    let top = *_IterOps__ClassicAlgPolicy::__iter_move_usize_ptr_0(__first.offset(__start));
    loop {
        // we are not in heap-order, swap the parent with its largest child
        *__first.offset(__start) = *_IterOps__ClassicAlgPolicy::__iter_move_usize_ptr_0(__first.offset(child));
        __start = child;
        if __len.wrapping_sub(2) / 2 < child {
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
        if rt::known(*__comp)(*__first.offset(child) as u16, top as u16) {
            break;
        }
    }
    *__first.offset(__start) = top;
}

#[inline]
pub unsafe fn __sift_down_0d89(
    __first: *mut u16,
    __comp: *mut Option<unsafe fn(u16, u16) -> bool>,
    __len: isize,
    mut __start: isize,
) {
    // left-child of __start is at 2 * __start + 1
    // right-child of __start is at 2 * __start + 2
    let mut child = __start;
    if __len < 2 || __len.wrapping_sub(2) / 2 < child {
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
    let top = *_IterOps__ClassicAlgPolicy::__iter_move_u16_ptr_0(__first.offset(__start));
    loop {
        // we are not in heap-order, swap the parent with its largest child
        *__first.offset(__start) = *_IterOps__ClassicAlgPolicy::__iter_move_u16_ptr_0(__first.offset(child));
        __start = child;
        if __len.wrapping_sub(2) / 2 < child {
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
        if rt::known(*__comp)(*__first.offset(child), top) {
            break;
        }
    }
    *__first.offset(__start) = top;
}

#[inline]
pub unsafe fn __sift_down_6e57(
    __first: UnalignedSlot_u16,
    __comp: *mut Option<unsafe fn(u16, u16) -> bool>,
    __len: i32,
    mut __start: i32,
) {
    // left-child of __start is at 2 * __start + 1
    // right-child of __start is at 2 * __start + 2
    let mut child = __start;
    if __len < 2 || __len.wrapping_sub(2) / 2 < child {
        return;
    }
    child = 2i32.wrapping_mul(child).wrapping_add(1);
    if child.wrapping_add(1) < __len
        && rt::known(*__comp)(__first.op_index(child).to_u16(), __first.op_index(child.wrapping_add(1)).to_u16())
    {
        // right-child exists and is greater than left-child
        child = child.wrapping_add(1);
    }
    // check if we are in heap-order
    if rt::known(*__comp)(__first.op_index(child).to_u16(), __first.op_index(__start).to_u16()) {
        // we are, __start is larger than its largest child
        return;
    }
    let top: u16 =
        _IterOps__ClassicAlgPolicy::__iter_move_UnalignedSlot_u16_0(__first.base.op_add(__start as u32)).to_u16();
    loop {
        // we are not in heap-order, swap the parent with its largest child
        UnalignedSlot_u16_Reference::op_assign_Reference_ref(
            &mut __first.op_index(__start),
            _IterOps__ClassicAlgPolicy::__iter_move_UnalignedSlot_u16_0(__first.base.op_add(child as u32)),
        );
        __start = child;
        if __len.wrapping_sub(2) / 2 < child {
            break;
        }
        // recompute the child based off of the updated parent
        child = 2i32.wrapping_mul(child).wrapping_add(1);
        if child.wrapping_add(1) < __len
            && rt::known(*__comp)(__first.op_index(child).to_u16(), __first.op_index(child.wrapping_add(1)).to_u16())
        {
            // right-child exists and is greater than left-child
            child = child.wrapping_add(1);
        }
        if rt::known(*__comp)(__first.op_index(child).to_u16(), top) {
            break;
        }
    }
    UnalignedSlot_u16_Reference::op_assign(&mut __first.op_index(__start), top);
}

#[inline]
pub unsafe fn __sift_down_7720(
    __first: *mut *const CompilationDependency,
    __comp: *mut __less,
    __len: isize,
    mut __start: isize,
) {
    // left-child of __start is at 2 * __start + 1
    // right-child of __start is at 2 * __start + 2
    let mut child = __start;
    if __len < 2 || __len.wrapping_sub(2) / 2 < child {
        return;
    }
    child = 2isize.wrapping_mul(child).wrapping_add(1);
    if child.wrapping_add(1) < __len
        && (*__comp).call_48d3(*__first.offset(child), *__first.offset(child.wrapping_add(1)))
    {
        // right-child exists and is greater than left-child
        child = child.wrapping_add(1);
    }
    // check if we are in heap-order
    if (*__comp).call_48d3(*__first.offset(child), *__first.offset(__start)) {
        // we are, __start is larger than its largest child
        return;
    }
    let top = *_IterOps__ClassicAlgPolicy::__iter_move_CompilationDependency_ptr_ptr_0(__first.offset(__start));
    loop {
        // we are not in heap-order, swap the parent with its largest child
        *__first.offset(__start) =
            *_IterOps__ClassicAlgPolicy::__iter_move_CompilationDependency_ptr_ptr_0(__first.offset(child));
        __start = child;
        if __len.wrapping_sub(2) / 2 < child {
            break;
        }
        // recompute the child based off of the updated parent
        child = 2isize.wrapping_mul(child).wrapping_add(1);
        if child.wrapping_add(1) < __len
            && (*__comp).call_48d3(*__first.offset(child), *__first.offset(child.wrapping_add(1)))
        {
            // right-child exists and is greater than left-child
            child = child.wrapping_add(1);
        }
        if (*__comp).call_48d3(*__first.offset(child), top) {
            break;
        }
    }
    *__first.offset(__start) = top;
}

#[inline]
pub unsafe fn __sift_down_0f57(__first: *mut pair_usize_usize, __comp: *mut __less, __len: isize, mut __start: isize) {
    // left-child of __start is at 2 * __start + 1
    // right-child of __start is at 2 * __start + 2
    let mut child = __start;
    if __len < 2 || __len.wrapping_sub(2) / 2 < child {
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
    let mut top = *_IterOps__ClassicAlgPolicy::__iter_move_pair_usize_usize_ptr_0(__first.offset(__start));
    loop {
        // we are not in heap-order, swap the parent with its largest child
        pair_usize_usize::op_assign(
            __first.offset(__start),
            _IterOps__ClassicAlgPolicy::__iter_move_pair_usize_usize_ptr_0(__first.offset(child)),
        );
        __start = child;
        if __len.wrapping_sub(2) / 2 < child {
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
        if (*__comp).call_pair_usize_usize_6fa8(*__first.offset(child), top) {
            break;
        }
    }
    pair_usize_usize::op_assign(__first.offset(__start), &raw mut top);
}

#[inline]
pub unsafe fn __sift_down_f8fa(__first: *mut string, __comp: *mut __less, __len: isize, mut __start: isize) {
    // left-child of __start is at 2 * __start + 1
    // right-child of __start is at 2 * __start + 2
    let mut child = __start;
    if __len < 2 || __len.wrapping_sub(2) / 2 < child {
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
    let mut top = rt::room!(string);
    string::__Cr_ctor_string_ref_c350e(
        &raw mut top,
        _IterOps__ClassicAlgPolicy::__Cr___iter_move_string_ptr_0_string_ptr_ref_117_ea08c(__first.offset(__start)),
    );
    let ___top = rt::guard(&raw mut top);
    loop {
        // we are not in heap-order, swap the parent with its largest child
        string::__Cr_op_assign_string_ref_7549b(
            __first.offset(__start),
            _IterOps__ClassicAlgPolicy::__Cr___iter_move_string_ptr_0_string_ptr_ref_117_ea08c(__first.offset(child)),
        );
        __start = child;
        if __len.wrapping_sub(2) / 2 < child {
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
        if (*__comp).__Cr_call_string_string_string_ref_string_ref_const_42_8f4cd(__first.offset(child), &raw const top)
        {
            break;
        }
    }
    string::__Cr_op_assign_string_ref_7549b(__first.offset(__start), &raw mut top);
}

#[inline]
pub unsafe fn __sift_down_a69f(
    __first: *mut SharedFunctionInfoAndCount,
    __comp: *mut __less,
    __len: isize,
    mut __start: isize,
) {
    // left-child of __start is at 2 * __start + 1
    // right-child of __start is at 2 * __start + 2
    let mut child = __start;
    if __len < 2 || __len.wrapping_sub(2) / 2 < child {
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
    let mut top = *_IterOps__ClassicAlgPolicy::__iter_move_SharedFunctionInfoAndCount_ptr_0(__first.offset(__start));
    loop {
        // we are not in heap-order, swap the parent with its largest child
        SharedFunctionInfoAndCount::op_assign(
            __first.offset(__start),
            _IterOps__ClassicAlgPolicy::__iter_move_SharedFunctionInfoAndCount_ptr_0(__first.offset(child)),
        );
        __start = child;
        if __len.wrapping_sub(2) / 2 < child {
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
        if (*__comp).call_2176(__first.offset(child), &raw const top) {
            break;
        }
    }
    SharedFunctionInfoAndCount::op_assign(__first.offset(__start), &raw mut top);
}

#[inline]
pub unsafe fn __sift_down_55f6(__first: UnalignedSlot_f64, __comp: *mut __less, __len: i32, mut __start: i32) {
    // left-child of __start is at 2 * __start + 1
    // right-child of __start is at 2 * __start + 2
    let mut child = __start;
    if __len < 2 || __len.wrapping_sub(2) / 2 < child {
        return;
    }
    child = 2i32.wrapping_mul(child).wrapping_add(1);
    if child.wrapping_add(1) < __len
        && (*__comp).__Cr_call_Reference_Reference_Reference_ref_Reference_ref_const_42_6cfd7(
            __first.op_index(child),
            __first.op_index(child.wrapping_add(1)),
        )
    {
        // right-child exists and is greater than left-child
        child = child.wrapping_add(1);
    }
    // check if we are in heap-order
    if (*__comp).__Cr_call_Reference_Reference_Reference_ref_Reference_ref_const_42_6cfd7(
        __first.op_index(child),
        __first.op_index(__start),
    ) {
        // we are, __start is larger than its largest child
        return;
    }
    let top: f64 =
        _IterOps__ClassicAlgPolicy::__iter_move_UnalignedSlot_f64_0(__first.base.op_add(__start as u32)).to_f64();
    loop {
        // we are not in heap-order, swap the parent with its largest child
        UnalignedSlot_f64_Reference::op_assign_Reference_ref(
            &mut __first.op_index(__start),
            _IterOps__ClassicAlgPolicy::__iter_move_UnalignedSlot_f64_0(__first.base.op_add(child as u32)),
        );
        __start = child;
        if __len.wrapping_sub(2) / 2 < child {
            break;
        }
        // recompute the child based off of the updated parent
        child = 2i32.wrapping_mul(child).wrapping_add(1);
        if child.wrapping_add(1) < __len
            && (*__comp).__Cr_call_Reference_Reference_Reference_ref_Reference_ref_const_42_6cfd7(
                __first.op_index(child),
                __first.op_index(child.wrapping_add(1)),
            )
        {
            // right-child exists and is greater than left-child
            child = child.wrapping_add(1);
        }
        if (*__comp).call_Reference_f64(__first.op_index(child), top) {
            break;
        }
    }
    UnalignedSlot_f64_Reference::op_assign(&mut __first.op_index(__start), top);
}

#[inline]
pub unsafe fn __sift_down_203a(__first: UnalignedSlot_f32, __comp: *mut __less, __len: i32, mut __start: i32) {
    // left-child of __start is at 2 * __start + 1
    // right-child of __start is at 2 * __start + 2
    let mut child = __start;
    if __len < 2 || __len.wrapping_sub(2) / 2 < child {
        return;
    }
    child = 2i32.wrapping_mul(child).wrapping_add(1);
    if child.wrapping_add(1) < __len
        && (*__comp).__Cr_call_Reference_Reference_Reference_ref_Reference_ref_const_42_91bbc(
            __first.op_index(child),
            __first.op_index(child.wrapping_add(1)),
        )
    {
        // right-child exists and is greater than left-child
        child = child.wrapping_add(1);
    }
    // check if we are in heap-order
    if (*__comp).__Cr_call_Reference_Reference_Reference_ref_Reference_ref_const_42_91bbc(
        __first.op_index(child),
        __first.op_index(__start),
    ) {
        // we are, __start is larger than its largest child
        return;
    }
    let top: f32 =
        _IterOps__ClassicAlgPolicy::__iter_move_UnalignedSlot_f32_0(__first.base.op_add(__start as u32)).to_f32();
    loop {
        // we are not in heap-order, swap the parent with its largest child
        UnalignedSlot_f32_Reference::op_assign_Reference_ref(
            &mut __first.op_index(__start),
            _IterOps__ClassicAlgPolicy::__iter_move_UnalignedSlot_f32_0(__first.base.op_add(child as u32)),
        );
        __start = child;
        if __len.wrapping_sub(2) / 2 < child {
            break;
        }
        // recompute the child based off of the updated parent
        child = 2i32.wrapping_mul(child).wrapping_add(1);
        if child.wrapping_add(1) < __len
            && (*__comp).__Cr_call_Reference_Reference_Reference_ref_Reference_ref_const_42_91bbc(
                __first.op_index(child),
                __first.op_index(child.wrapping_add(1)),
            )
        {
            // right-child exists and is greater than left-child
            child = child.wrapping_add(1);
        }
        if (*__comp).call_Reference_f32(__first.op_index(child), top) {
            break;
        }
    }
    UnalignedSlot_f32_Reference::op_assign(&mut __first.op_index(__start), top);
}

#[inline]
pub unsafe fn __sift_down_8370(__first: UnalignedSlot_i32, __comp: *mut __less, __len: i32, mut __start: i32) {
    // left-child of __start is at 2 * __start + 1
    // right-child of __start is at 2 * __start + 2
    let mut child = __start;
    if __len < 2 || __len.wrapping_sub(2) / 2 < child {
        return;
    }
    child = 2i32.wrapping_mul(child).wrapping_add(1);
    if child.wrapping_add(1) < __len
        && (*__comp).__Cr_call_Reference_Reference_Reference_ref_Reference_ref_const_42_ad3ba(
            __first.op_index(child),
            __first.op_index(child.wrapping_add(1)),
        )
    {
        // right-child exists and is greater than left-child
        child = child.wrapping_add(1);
    }
    // check if we are in heap-order
    if (*__comp).__Cr_call_Reference_Reference_Reference_ref_Reference_ref_const_42_ad3ba(
        __first.op_index(child),
        __first.op_index(__start),
    ) {
        // we are, __start is larger than its largest child
        return;
    }
    let top: i32 =
        _IterOps__ClassicAlgPolicy::__iter_move_UnalignedSlot_i32_0(__first.base.op_add(__start as u32)).to_i32();
    loop {
        // we are not in heap-order, swap the parent with its largest child
        UnalignedSlot_i32_Reference::op_assign_Reference_ref(
            &mut __first.op_index(__start),
            _IterOps__ClassicAlgPolicy::__iter_move_UnalignedSlot_i32_0(__first.base.op_add(child as u32)),
        );
        __start = child;
        if __len.wrapping_sub(2) / 2 < child {
            break;
        }
        // recompute the child based off of the updated parent
        child = 2i32.wrapping_mul(child).wrapping_add(1);
        if child.wrapping_add(1) < __len
            && (*__comp).__Cr_call_Reference_Reference_Reference_ref_Reference_ref_const_42_ad3ba(
                __first.op_index(child),
                __first.op_index(child.wrapping_add(1)),
            )
        {
            // right-child exists and is greater than left-child
            child = child.wrapping_add(1);
        }
        if (*__comp).call_Reference_i32(__first.op_index(child), top) {
            break;
        }
    }
    UnalignedSlot_i32_Reference::op_assign(&mut __first.op_index(__start), top);
}

#[inline]
pub unsafe fn __sift_down_6792(__first: UnalignedSlot_isize, __comp: *mut __less, __len: i32, mut __start: i32) {
    // left-child of __start is at 2 * __start + 1
    // right-child of __start is at 2 * __start + 2
    let mut child = __start;
    if __len < 2 || __len.wrapping_sub(2) / 2 < child {
        return;
    }
    child = 2i32.wrapping_mul(child).wrapping_add(1);
    if child.wrapping_add(1) < __len
        && (*__comp).__Cr_call_Reference_Reference_Reference_ref_Reference_ref_const_42_788b8(
            __first.op_index(child),
            __first.op_index(child.wrapping_add(1)),
        )
    {
        // right-child exists and is greater than left-child
        child = child.wrapping_add(1);
    }
    // check if we are in heap-order
    if (*__comp).__Cr_call_Reference_Reference_Reference_ref_Reference_ref_const_42_788b8(
        __first.op_index(child),
        __first.op_index(__start),
    ) {
        // we are, __start is larger than its largest child
        return;
    }
    let top: isize =
        _IterOps__ClassicAlgPolicy::__iter_move_UnalignedSlot_isize_0(__first.base.op_add(__start as u32)).to_isize();
    loop {
        // we are not in heap-order, swap the parent with its largest child
        UnalignedSlot_isize_Reference::op_assign_Reference_ref(
            &mut __first.op_index(__start),
            _IterOps__ClassicAlgPolicy::__iter_move_UnalignedSlot_isize_0(__first.base.op_add(child as u32)),
        );
        __start = child;
        if __len.wrapping_sub(2) / 2 < child {
            break;
        }
        // recompute the child based off of the updated parent
        child = 2i32.wrapping_mul(child).wrapping_add(1);
        if child.wrapping_add(1) < __len
            && (*__comp).__Cr_call_Reference_Reference_Reference_ref_Reference_ref_const_42_788b8(
                __first.op_index(child),
                __first.op_index(child.wrapping_add(1)),
            )
        {
            // right-child exists and is greater than left-child
            child = child.wrapping_add(1);
        }
        if (*__comp).call_Reference_isize(__first.op_index(child), top) {
            break;
        }
    }
    UnalignedSlot_isize_Reference::op_assign(&mut __first.op_index(__start), top);
}

#[inline]
pub unsafe fn __sift_down_402a(__first: UnalignedSlot_i16, __comp: *mut __less, __len: i32, mut __start: i32) {
    // left-child of __start is at 2 * __start + 1
    // right-child of __start is at 2 * __start + 2
    let mut child = __start;
    if __len < 2 || __len.wrapping_sub(2) / 2 < child {
        return;
    }
    child = 2i32.wrapping_mul(child).wrapping_add(1);
    if child.wrapping_add(1) < __len
        && (*__comp).__Cr_call_Reference_Reference_Reference_ref_Reference_ref_const_42_b39f9(
            __first.op_index(child),
            __first.op_index(child.wrapping_add(1)),
        )
    {
        // right-child exists and is greater than left-child
        child = child.wrapping_add(1);
    }
    // check if we are in heap-order
    if (*__comp).__Cr_call_Reference_Reference_Reference_ref_Reference_ref_const_42_b39f9(
        __first.op_index(child),
        __first.op_index(__start),
    ) {
        // we are, __start is larger than its largest child
        return;
    }
    let top: i16 =
        _IterOps__ClassicAlgPolicy::__iter_move_UnalignedSlot_i16_0(__first.base.op_add(__start as u32)).to_i16();
    loop {
        // we are not in heap-order, swap the parent with its largest child
        UnalignedSlot_i16_Reference::op_assign_Reference_ref(
            &mut __first.op_index(__start),
            _IterOps__ClassicAlgPolicy::__iter_move_UnalignedSlot_i16_0(__first.base.op_add(child as u32)),
        );
        __start = child;
        if __len.wrapping_sub(2) / 2 < child {
            break;
        }
        // recompute the child based off of the updated parent
        child = 2i32.wrapping_mul(child).wrapping_add(1);
        if child.wrapping_add(1) < __len
            && (*__comp).__Cr_call_Reference_Reference_Reference_ref_Reference_ref_const_42_b39f9(
                __first.op_index(child),
                __first.op_index(child.wrapping_add(1)),
            )
        {
            // right-child exists and is greater than left-child
            child = child.wrapping_add(1);
        }
        if (*__comp).call_Reference_i16(__first.op_index(child), top) {
            break;
        }
    }
    UnalignedSlot_i16_Reference::op_assign(&mut __first.op_index(__start), top);
}

#[inline]
pub unsafe fn __sift_down_13a6(__first: UnalignedSlot_i8, __comp: *mut __less, __len: i32, mut __start: i32) {
    // left-child of __start is at 2 * __start + 1
    // right-child of __start is at 2 * __start + 2
    let mut child = __start;
    if __len < 2 || __len.wrapping_sub(2) / 2 < child {
        return;
    }
    child = 2i32.wrapping_mul(child).wrapping_add(1);
    if child.wrapping_add(1) < __len
        && (*__comp).__Cr_call_Reference_Reference_Reference_ref_Reference_ref_const_42_696a5(
            __first.op_index(child),
            __first.op_index(child.wrapping_add(1)),
        )
    {
        // right-child exists and is greater than left-child
        child = child.wrapping_add(1);
    }
    // check if we are in heap-order
    if (*__comp).__Cr_call_Reference_Reference_Reference_ref_Reference_ref_const_42_696a5(
        __first.op_index(child),
        __first.op_index(__start),
    ) {
        // we are, __start is larger than its largest child
        return;
    }
    let top: i8 =
        _IterOps__ClassicAlgPolicy::__iter_move_UnalignedSlot_i8_0(__first.base.op_add(__start as u32)).to_i8();
    loop {
        // we are not in heap-order, swap the parent with its largest child
        UnalignedSlot_i8_Reference::op_assign_Reference_ref(
            &mut __first.op_index(__start),
            _IterOps__ClassicAlgPolicy::__iter_move_UnalignedSlot_i8_0(__first.base.op_add(child as u32)),
        );
        __start = child;
        if __len.wrapping_sub(2) / 2 < child {
            break;
        }
        // recompute the child based off of the updated parent
        child = 2i32.wrapping_mul(child).wrapping_add(1);
        if child.wrapping_add(1) < __len
            && (*__comp).__Cr_call_Reference_Reference_Reference_ref_Reference_ref_const_42_696a5(
                __first.op_index(child),
                __first.op_index(child.wrapping_add(1)),
            )
        {
            // right-child exists and is greater than left-child
            child = child.wrapping_add(1);
        }
        if (*__comp).call_Reference_i8(__first.op_index(child), top) {
            break;
        }
    }
    UnalignedSlot_i8_Reference::op_assign(&mut __first.op_index(__start), top);
}

#[inline]
pub unsafe fn __sift_down_b29b(__first: UnalignedSlot_u8, __comp: *mut __less, __len: i32, mut __start: i32) {
    // left-child of __start is at 2 * __start + 1
    // right-child of __start is at 2 * __start + 2
    let mut child = __start;
    if __len < 2 || __len.wrapping_sub(2) / 2 < child {
        return;
    }
    child = 2i32.wrapping_mul(child).wrapping_add(1);
    if child.wrapping_add(1) < __len
        && (*__comp).__Cr_call_Reference_Reference_Reference_ref_Reference_ref_const_42_0e3a8(
            __first.op_index(child),
            __first.op_index(child.wrapping_add(1)),
        )
    {
        // right-child exists and is greater than left-child
        child = child.wrapping_add(1);
    }
    // check if we are in heap-order
    if (*__comp).__Cr_call_Reference_Reference_Reference_ref_Reference_ref_const_42_0e3a8(
        __first.op_index(child),
        __first.op_index(__start),
    ) {
        // we are, __start is larger than its largest child
        return;
    }
    let top: u8 =
        _IterOps__ClassicAlgPolicy::__iter_move_UnalignedSlot_u8_0(__first.base.op_add(__start as u32)).to_u8();
    loop {
        // we are not in heap-order, swap the parent with its largest child
        UnalignedSlot_u8_Reference::op_assign_Reference_ref(
            &mut __first.op_index(__start),
            _IterOps__ClassicAlgPolicy::__iter_move_UnalignedSlot_u8_0(__first.base.op_add(child as u32)),
        );
        __start = child;
        if __len.wrapping_sub(2) / 2 < child {
            break;
        }
        // recompute the child based off of the updated parent
        child = 2i32.wrapping_mul(child).wrapping_add(1);
        if child.wrapping_add(1) < __len
            && (*__comp).__Cr_call_Reference_Reference_Reference_ref_Reference_ref_const_42_0e3a8(
                __first.op_index(child),
                __first.op_index(child.wrapping_add(1)),
            )
        {
            // right-child exists and is greater than left-child
            child = child.wrapping_add(1);
        }
        if (*__comp).call_Reference_u8(__first.op_index(child), top) {
            break;
        }
    }
    UnalignedSlot_u8_Reference::op_assign(&mut __first.op_index(__start), top);
}

#[inline]
pub unsafe fn __sift_down_5999(__first: UnalignedSlot_u32, __comp: *mut __less, __len: i32, mut __start: i32) {
    // left-child of __start is at 2 * __start + 1
    // right-child of __start is at 2 * __start + 2
    let mut child = __start;
    if __len < 2 || __len.wrapping_sub(2) / 2 < child {
        return;
    }
    child = 2i32.wrapping_mul(child).wrapping_add(1);
    if child.wrapping_add(1) < __len
        && (*__comp).__Cr_call_Reference_Reference_Reference_ref_Reference_ref_const_42_7fa2b(
            __first.op_index(child),
            __first.op_index(child.wrapping_add(1)),
        )
    {
        // right-child exists and is greater than left-child
        child = child.wrapping_add(1);
    }
    // check if we are in heap-order
    if (*__comp).__Cr_call_Reference_Reference_Reference_ref_Reference_ref_const_42_7fa2b(
        __first.op_index(child),
        __first.op_index(__start),
    ) {
        // we are, __start is larger than its largest child
        return;
    }
    let top: u32 =
        _IterOps__ClassicAlgPolicy::__iter_move_UnalignedSlot_u32_0(__first.base.op_add(__start as u32)).to_u32();
    loop {
        // we are not in heap-order, swap the parent with its largest child
        UnalignedSlot_u32_Reference::op_assign_Reference_ref(
            &mut __first.op_index(__start),
            _IterOps__ClassicAlgPolicy::__iter_move_UnalignedSlot_u32_0(__first.base.op_add(child as u32)),
        );
        __start = child;
        if __len.wrapping_sub(2) / 2 < child {
            break;
        }
        // recompute the child based off of the updated parent
        child = 2i32.wrapping_mul(child).wrapping_add(1);
        if child.wrapping_add(1) < __len
            && (*__comp).__Cr_call_Reference_Reference_Reference_ref_Reference_ref_const_42_7fa2b(
                __first.op_index(child),
                __first.op_index(child.wrapping_add(1)),
            )
        {
            // right-child exists and is greater than left-child
            child = child.wrapping_add(1);
        }
        if (*__comp).call_Reference_u32(__first.op_index(child), top) {
            break;
        }
    }
    UnalignedSlot_u32_Reference::op_assign(&mut __first.op_index(__start), top);
}

#[inline]
pub unsafe fn __sift_down_a177(__first: UnalignedSlot_usize, __comp: *mut __less, __len: i32, mut __start: i32) {
    // left-child of __start is at 2 * __start + 1
    // right-child of __start is at 2 * __start + 2
    let mut child = __start;
    if __len < 2 || __len.wrapping_sub(2) / 2 < child {
        return;
    }
    child = 2i32.wrapping_mul(child).wrapping_add(1);
    if child.wrapping_add(1) < __len
        && (*__comp).__Cr_call_Reference_Reference_Reference_ref_Reference_ref_const_42_6b627(
            __first.op_index(child),
            __first.op_index(child.wrapping_add(1)),
        )
    {
        // right-child exists and is greater than left-child
        child = child.wrapping_add(1);
    }
    // check if we are in heap-order
    if (*__comp).__Cr_call_Reference_Reference_Reference_ref_Reference_ref_const_42_6b627(
        __first.op_index(child),
        __first.op_index(__start),
    ) {
        // we are, __start is larger than its largest child
        return;
    }
    let top: usize =
        _IterOps__ClassicAlgPolicy::__iter_move_UnalignedSlot_usize_0(__first.base.op_add(__start as u32)).to_usize();
    loop {
        // we are not in heap-order, swap the parent with its largest child
        UnalignedSlot_usize_Reference::op_assign_Reference_ref(
            &mut __first.op_index(__start),
            _IterOps__ClassicAlgPolicy::__iter_move_UnalignedSlot_usize_0(__first.base.op_add(child as u32)),
        );
        __start = child;
        if __len.wrapping_sub(2) / 2 < child {
            break;
        }
        // recompute the child based off of the updated parent
        child = 2i32.wrapping_mul(child).wrapping_add(1);
        if child.wrapping_add(1) < __len
            && (*__comp).__Cr_call_Reference_Reference_Reference_ref_Reference_ref_const_42_6b627(
                __first.op_index(child),
                __first.op_index(child.wrapping_add(1)),
            )
        {
            // right-child exists and is greater than left-child
            child = child.wrapping_add(1);
        }
        if (*__comp).call_Reference_usize(__first.op_index(child), top) {
            break;
        }
    }
    UnalignedSlot_usize_Reference::op_assign(&mut __first.op_index(__start), top);
}

#[inline]
pub unsafe fn __sift_down_db13(__first: UnalignedSlot_u16, __comp: *mut __less, __len: i32, mut __start: i32) {
    // left-child of __start is at 2 * __start + 1
    // right-child of __start is at 2 * __start + 2
    let mut child = __start;
    if __len < 2 || __len.wrapping_sub(2) / 2 < child {
        return;
    }
    child = 2i32.wrapping_mul(child).wrapping_add(1);
    if child.wrapping_add(1) < __len
        && (*__comp).__Cr_call_Reference_Reference_Reference_ref_Reference_ref_const_42_548d6(
            __first.op_index(child),
            __first.op_index(child.wrapping_add(1)),
        )
    {
        // right-child exists and is greater than left-child
        child = child.wrapping_add(1);
    }
    // check if we are in heap-order
    if (*__comp).__Cr_call_Reference_Reference_Reference_ref_Reference_ref_const_42_548d6(
        __first.op_index(child),
        __first.op_index(__start),
    ) {
        // we are, __start is larger than its largest child
        return;
    }
    let top: u16 =
        _IterOps__ClassicAlgPolicy::__iter_move_UnalignedSlot_u16_0(__first.base.op_add(__start as u32)).to_u16();
    loop {
        // we are not in heap-order, swap the parent with its largest child
        UnalignedSlot_u16_Reference::op_assign_Reference_ref(
            &mut __first.op_index(__start),
            _IterOps__ClassicAlgPolicy::__iter_move_UnalignedSlot_u16_0(__first.base.op_add(child as u32)),
        );
        __start = child;
        if __len.wrapping_sub(2) / 2 < child {
            break;
        }
        // recompute the child based off of the updated parent
        child = 2i32.wrapping_mul(child).wrapping_add(1);
        if child.wrapping_add(1) < __len
            && (*__comp).__Cr_call_Reference_Reference_Reference_ref_Reference_ref_const_42_548d6(
                __first.op_index(child),
                __first.op_index(child.wrapping_add(1)),
            )
        {
            // right-child exists and is greater than left-child
            child = child.wrapping_add(1);
        }
        if (*__comp).call_Reference_u16(__first.op_index(child), top) {
            break;
        }
    }
    UnalignedSlot_u16_Reference::op_assign(&mut __first.op_index(__start), top);
}

#[inline]
pub unsafe fn __sift_down_ba2f(__first: *mut *mut ObjectData, __comp: *mut __less, __len: isize, mut __start: isize) {
    // left-child of __start is at 2 * __start + 1
    // right-child of __start is at 2 * __start + 2
    let mut child = __start;
    if __len < 2 || __len.wrapping_sub(2) / 2 < child {
        return;
    }
    child = 2isize.wrapping_mul(child).wrapping_add(1);
    if child.wrapping_add(1) < __len
        && (*__comp).call_ObjectData_ptr_ObjectData_ptr(*__first.offset(child), *__first.offset(child.wrapping_add(1)))
    {
        // right-child exists and is greater than left-child
        child = child.wrapping_add(1);
    }
    // check if we are in heap-order
    if (*__comp).call_ObjectData_ptr_ObjectData_ptr(*__first.offset(child), *__first.offset(__start)) {
        // we are, __start is larger than its largest child
        return;
    }
    let top = *_IterOps__ClassicAlgPolicy::__iter_move_ObjectData_ptr_ptr_0(__first.offset(__start));
    loop {
        // we are not in heap-order, swap the parent with its largest child
        *__first.offset(__start) = *_IterOps__ClassicAlgPolicy::__iter_move_ObjectData_ptr_ptr_0(__first.offset(child));
        __start = child;
        if __len.wrapping_sub(2) / 2 < child {
            break;
        }
        // recompute the child based off of the updated parent
        child = 2isize.wrapping_mul(child).wrapping_add(1);
        if child.wrapping_add(1) < __len
            && (*__comp)
                .call_ObjectData_ptr_ObjectData_ptr(*__first.offset(child), *__first.offset(child.wrapping_add(1)))
        {
            // right-child exists and is greater than left-child
            child = child.wrapping_add(1);
        }
        if (*__comp).call_ObjectData_ptr_ObjectData_ptr(*__first.offset(child), top) {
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
    if __len < 2 || __len.wrapping_sub(2) / 2 < child {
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
    let top = *_IterOps__ClassicAlgPolicy::__iter_move_Capture_ptr_ptr_0(__first.offset(__start));
    loop {
        // we are not in heap-order, swap the parent with its largest child
        *__first.offset(__start) = *_IterOps__ClassicAlgPolicy::__iter_move_Capture_ptr_ptr_0(__first.offset(child));
        __start = child;
        if __len.wrapping_sub(2) / 2 < child {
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
        if (*__comp).call(*__first.offset(child), top) {
            break;
        }
    }
    *__first.offset(__start) = top;
}

#[inline]
pub unsafe fn __sift_down_d003(
    __first: AtomicSlot,
    __comp: *mut EnumIndexComparator_GlobalDictionary,
    __len: i32,
    mut __start: i32,
) {
    // left-child of __start is at 2 * __start + 1
    // right-child of __start is at 2 * __start + 2
    let mut child = __start;
    if __len < 2 || __len.wrapping_sub(2) / 2 < child {
        return;
    }
    child = 2i32.wrapping_mul(child).wrapping_add(1);
    if child.wrapping_add(1) < __len
        && EnumIndexComparator_GlobalDictionary::call(
            __comp,
            __first.op_index(child).to_u32(),
            __first.op_index(child.wrapping_add(1)).to_u32(),
        )
    {
        // right-child exists and is greater than left-child
        child = child.wrapping_add(1);
    }
    // check if we are in heap-order
    if EnumIndexComparator_GlobalDictionary::call(
        __comp,
        __first.op_index(child).to_u32(),
        __first.op_index(__start).to_u32(),
    ) {
        // we are, __start is larger than its largest child
        return;
    }
    let top: u32 = _IterOps__ClassicAlgPolicy::__iter_move_AtomicSlot_0(__first.base.op_add(__start as u32)).to_u32();
    loop {
        // we are not in heap-order, swap the parent with its largest child
        AtomicSlot_Reference::op_assign_Reference_ref(
            &mut __first.op_index(__start),
            _IterOps__ClassicAlgPolicy::__iter_move_AtomicSlot_0(__first.base.op_add(child as u32)),
        );
        __start = child;
        if __len.wrapping_sub(2) / 2 < child {
            break;
        }
        // recompute the child based off of the updated parent
        child = 2i32.wrapping_mul(child).wrapping_add(1);
        if child.wrapping_add(1) < __len
            && EnumIndexComparator_GlobalDictionary::call(
                __comp,
                __first.op_index(child).to_u32(),
                __first.op_index(child.wrapping_add(1)).to_u32(),
            )
        {
            // right-child exists and is greater than left-child
            child = child.wrapping_add(1);
        }
        if EnumIndexComparator_GlobalDictionary::call(__comp, __first.op_index(child).to_u32(), top) {
            break;
        }
    }
    AtomicSlot_Reference::op_assign(&mut __first.op_index(__start), top);
}

#[inline]
pub unsafe fn __sift_down_b66e(
    __first: AtomicSlot,
    __comp: *mut EnumIndexComparator_NameDictionary,
    __len: i32,
    mut __start: i32,
) {
    // left-child of __start is at 2 * __start + 1
    // right-child of __start is at 2 * __start + 2
    let mut child = __start;
    if __len < 2 || __len.wrapping_sub(2) / 2 < child {
        return;
    }
    child = 2i32.wrapping_mul(child).wrapping_add(1);
    if child.wrapping_add(1) < __len
        && EnumIndexComparator_NameDictionary::call(
            __comp,
            __first.op_index(child).to_u32(),
            __first.op_index(child.wrapping_add(1)).to_u32(),
        )
    {
        // right-child exists and is greater than left-child
        child = child.wrapping_add(1);
    }
    // check if we are in heap-order
    if EnumIndexComparator_NameDictionary::call(
        __comp,
        __first.op_index(child).to_u32(),
        __first.op_index(__start).to_u32(),
    ) {
        // we are, __start is larger than its largest child
        return;
    }
    let top: u32 = _IterOps__ClassicAlgPolicy::__iter_move_AtomicSlot_0(__first.base.op_add(__start as u32)).to_u32();
    loop {
        // we are not in heap-order, swap the parent with its largest child
        AtomicSlot_Reference::op_assign_Reference_ref(
            &mut __first.op_index(__start),
            _IterOps__ClassicAlgPolicy::__iter_move_AtomicSlot_0(__first.base.op_add(child as u32)),
        );
        __start = child;
        if __len.wrapping_sub(2) / 2 < child {
            break;
        }
        // recompute the child based off of the updated parent
        child = 2i32.wrapping_mul(child).wrapping_add(1);
        if child.wrapping_add(1) < __len
            && EnumIndexComparator_NameDictionary::call(
                __comp,
                __first.op_index(child).to_u32(),
                __first.op_index(child.wrapping_add(1)).to_u32(),
            )
        {
            // right-child exists and is greater than left-child
            child = child.wrapping_add(1);
        }
        if EnumIndexComparator_NameDictionary::call(__comp, __first.op_index(child).to_u32(), top) {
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
    if __len < 2 || __len.wrapping_sub(2) / 2 < child {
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
    let top = *_IterOps__ClassicAlgPolicy::__iter_move_LiveRange_ptr_ptr_0(__first.offset(__start));
    loop {
        // we are not in heap-order, swap the parent with its largest child
        *__first.offset(__start) = *_IterOps__ClassicAlgPolicy::__iter_move_LiveRange_ptr_ptr_0(__first.offset(child));
        __start = child;
        if __len.wrapping_sub(2) / 2 < child {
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
    if __len < 2 || __len.wrapping_sub(2) / 2 < child {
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
    let top = *_IterOps__ClassicAlgPolicy::__iter_move_TopLevelLiveRange_ptr_ptr_0(__first.offset(__start));
    loop {
        // we are not in heap-order, swap the parent with its largest child
        *__first.offset(__start) =
            *_IterOps__ClassicAlgPolicy::__iter_move_TopLevelLiveRange_ptr_ptr_0(__first.offset(child));
        __start = child;
        if __len.wrapping_sub(2) / 2 < child {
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
    if __len < 2 || __len.wrapping_sub(2) / 2 < child {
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
    let top = *_IterOps__ClassicAlgPolicy::__iter_move_MaglevCallSiteInfo_ptr_ptr_0(__first.offset(__start));
    loop {
        // we are not in heap-order, swap the parent with its largest child
        *__first.offset(__start) =
            *_IterOps__ClassicAlgPolicy::__iter_move_MaglevCallSiteInfo_ptr_ptr_0(__first.offset(child));
        __start = child;
        if __len.wrapping_sub(2) / 2 < child {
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
    if __len < 2 || __len.wrapping_sub(2) / 2 < child {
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
    let top = *_IterOps__ClassicAlgPolicy::__iter_move_i32_ptr_0(__first.offset(__start));
    loop {
        // we are not in heap-order, swap the parent with its largest child
        *__first.offset(__start) = *_IterOps__ClassicAlgPolicy::__iter_move_i32_ptr_0(__first.offset(child));
        __start = child;
        if __len.wrapping_sub(2) / 2 < child {
            break;
        }
        // recompute the child based off of the updated parent
        child = 2isize.wrapping_mul(child).wrapping_add(1);
        child = child.wrapping_add(GraphBuilder_Run_Lambda::call(
            __comp,
            *__first.offset(child) as usize,
            *__first.offset(child.wrapping_add(1)) as usize,
        ) as isize);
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
    if __len < 2 || __len.wrapping_sub(2) / 2 < child {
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
    let top: u32 = _IterOps__ClassicAlgPolicy::__iter_move_AtomicSlot_0(__first.base.op_add(__start as u32)).to_u32();
    loop {
        // we are not in heap-order, swap the parent with its largest child
        AtomicSlot_Reference::op_assign_Reference_ref(
            &mut __first.op_index(__start),
            _IterOps__ClassicAlgPolicy::__iter_move_AtomicSlot_0(__first.base.op_add(child as u32)),
        );
        __start = child;
        if __len.wrapping_sub(2) / 2 < child {
            break;
        }
        // recompute the child based off of the updated parent
        child = 2i32.wrapping_mul(child).wrapping_add(1);
        child = child.wrapping_add(SortIndices_Lambda::call(
            __comp,
            __first.op_index(child).to_u32(),
            __first.op_index(child.wrapping_add(1)).to_u32(),
        ) as i32);
        if SortIndices_Lambda::call(__comp, __first.op_index(child).to_u32(), top) {
            break;
        }
    }
    AtomicSlot_Reference::op_assign(&mut __first.op_index(__start), top);
}

#[inline]
pub unsafe fn __sift_down_f6d3(
    __first: __wrap_iter_u32_ptr,
    __comp: *mut Serializer_OptimizeBackReferences_Lambda,
    __len: isize,
    mut __start: isize,
) {
    // left-child of __start is at 2 * __start + 1
    // right-child of __start is at 2 * __start + 2
    let mut child = __start;
    if __len < 2 || __len.wrapping_sub(2) / 2 < child {
        return;
    }
    child = 2isize.wrapping_mul(child).wrapping_add(1);
    // right-child exists and is greater than left-child
    child = child.wrapping_add(Serializer_OptimizeBackReferences_Lambda::call(
        __comp,
        *__first.op_index(child),
        *__first.op_index(child.wrapping_add(1)),
    ) as isize);
    // check if we are in heap-order
    if Serializer_OptimizeBackReferences_Lambda::call(__comp, *__first.op_index(child), *__first.op_index(__start)) {
        // we are, __start is larger than its largest child
        return;
    }
    let top = *_IterOps__ClassicAlgPolicy::__iter_move___wrap_iter_u32_ptr_0(__first.op_add(__start));
    loop {
        // we are not in heap-order, swap the parent with its largest child
        *__first.op_index(__start) =
            *_IterOps__ClassicAlgPolicy::__iter_move___wrap_iter_u32_ptr_0(__first.op_add(child));
        __start = child;
        if __len.wrapping_sub(2) / 2 < child {
            break;
        }
        // recompute the child based off of the updated parent
        child = 2isize.wrapping_mul(child).wrapping_add(1);
        child = child.wrapping_add(Serializer_OptimizeBackReferences_Lambda::call(
            __comp,
            *__first.op_index(child),
            *__first.op_index(child.wrapping_add(1)),
        ) as isize);
        if Serializer_OptimizeBackReferences_Lambda::call(__comp, *__first.op_index(child), top) {
            break;
        }
    }
    *__first.op_index(__start) = top;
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
    if __len < 2 || __len.wrapping_sub(2) / 2 < child {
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
    let top = *_IterOps__ClassicAlgPolicy::__iter_move_u32_ptr_0(__first.offset(__start));
    loop {
        // we are not in heap-order, swap the parent with its largest child
        *__first.offset(__start) = *_IterOps__ClassicAlgPolicy::__iter_move_u32_ptr_0(__first.offset(child));
        __start = child;
        if __len.wrapping_sub(2) / 2 < child {
            break;
        }
        // recompute the child based off of the updated parent
        child = 2isize.wrapping_mul(child).wrapping_add(1);
        child = child.wrapping_add(ExternalReferenceList_ctor_Lambda::call(
            __comp,
            *__first.offset(child),
            *__first.offset(child.wrapping_add(1)),
        ) as isize);
        if ExternalReferenceList_ctor_Lambda::call(__comp, *__first.offset(child), top) {
            break;
        }
    }
    *__first.offset(__start) = top;
}

#[inline]
pub unsafe fn __sift_down_7e4e(
    __first: *mut f64,
    __comp: *mut Option<unsafe fn(f64, f64) -> bool>,
    __len: isize,
    mut __start: isize,
) {
    // left-child of __start is at 2 * __start + 1
    // right-child of __start is at 2 * __start + 2
    let mut child = __start;
    if __len < 2 || __len.wrapping_sub(2) / 2 < child {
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
    let top = *_IterOps__ClassicAlgPolicy::__iter_move_f64_ptr_0(__first.offset(__start));
    loop {
        // we are not in heap-order, swap the parent with its largest child
        *__first.offset(__start) = *_IterOps__ClassicAlgPolicy::__iter_move_f64_ptr_0(__first.offset(child));
        __start = child;
        if __len.wrapping_sub(2) / 2 < child {
            break;
        }
        // recompute the child based off of the updated parent
        child = 2isize.wrapping_mul(child).wrapping_add(1);
        child = child
            .wrapping_add(rt::known(*__comp)(*__first.offset(child), *__first.offset(child.wrapping_add(1))) as isize);
        if rt::known(*__comp)(*__first.offset(child), top) {
            break;
        }
    }
    *__first.offset(__start) = top;
}

#[inline]
pub unsafe fn __sift_down_751c(
    __first: UnalignedSlot_f64,
    __comp: *mut Option<unsafe fn(f64, f64) -> bool>,
    __len: i32,
    mut __start: i32,
) {
    // left-child of __start is at 2 * __start + 1
    // right-child of __start is at 2 * __start + 2
    let mut child = __start;
    if __len < 2 || __len.wrapping_sub(2) / 2 < child {
        return;
    }
    child = 2i32.wrapping_mul(child).wrapping_add(1);
    // right-child exists and is greater than left-child
    child = child.wrapping_add(rt::known(*__comp)(
        __first.op_index(child).to_f64(),
        __first.op_index(child.wrapping_add(1)).to_f64(),
    ) as i32);
    // check if we are in heap-order
    if rt::known(*__comp)(__first.op_index(child).to_f64(), __first.op_index(__start).to_f64()) {
        // we are, __start is larger than its largest child
        return;
    }
    let top: f64 =
        _IterOps__ClassicAlgPolicy::__iter_move_UnalignedSlot_f64_0(__first.base.op_add(__start as u32)).to_f64();
    loop {
        // we are not in heap-order, swap the parent with its largest child
        UnalignedSlot_f64_Reference::op_assign_Reference_ref(
            &mut __first.op_index(__start),
            _IterOps__ClassicAlgPolicy::__iter_move_UnalignedSlot_f64_0(__first.base.op_add(child as u32)),
        );
        __start = child;
        if __len.wrapping_sub(2) / 2 < child {
            break;
        }
        // recompute the child based off of the updated parent
        child = 2i32.wrapping_mul(child).wrapping_add(1);
        child = child.wrapping_add(rt::known(*__comp)(
            __first.op_index(child).to_f64(),
            __first.op_index(child.wrapping_add(1)).to_f64(),
        ) as i32);
        if rt::known(*__comp)(__first.op_index(child).to_f64(), top) {
            break;
        }
    }
    UnalignedSlot_f64_Reference::op_assign(&mut __first.op_index(__start), top);
}

#[inline]
pub unsafe fn __sift_down_87cf(
    __first: *mut f32,
    __comp: *mut Option<unsafe fn(f32, f32) -> bool>,
    __len: isize,
    mut __start: isize,
) {
    // left-child of __start is at 2 * __start + 1
    // right-child of __start is at 2 * __start + 2
    let mut child = __start;
    if __len < 2 || __len.wrapping_sub(2) / 2 < child {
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
    let top = *_IterOps__ClassicAlgPolicy::__iter_move_f32_ptr_0(__first.offset(__start));
    loop {
        // we are not in heap-order, swap the parent with its largest child
        *__first.offset(__start) = *_IterOps__ClassicAlgPolicy::__iter_move_f32_ptr_0(__first.offset(child));
        __start = child;
        if __len.wrapping_sub(2) / 2 < child {
            break;
        }
        // recompute the child based off of the updated parent
        child = 2isize.wrapping_mul(child).wrapping_add(1);
        child = child
            .wrapping_add(rt::known(*__comp)(*__first.offset(child), *__first.offset(child.wrapping_add(1))) as isize);
        if rt::known(*__comp)(*__first.offset(child), top) {
            break;
        }
    }
    *__first.offset(__start) = top;
}

#[inline]
pub unsafe fn __sift_down_5512(
    __first: UnalignedSlot_f32,
    __comp: *mut Option<unsafe fn(f32, f32) -> bool>,
    __len: i32,
    mut __start: i32,
) {
    // left-child of __start is at 2 * __start + 1
    // right-child of __start is at 2 * __start + 2
    let mut child = __start;
    if __len < 2 || __len.wrapping_sub(2) / 2 < child {
        return;
    }
    child = 2i32.wrapping_mul(child).wrapping_add(1);
    // right-child exists and is greater than left-child
    child = child.wrapping_add(rt::known(*__comp)(
        __first.op_index(child).to_f32(),
        __first.op_index(child.wrapping_add(1)).to_f32(),
    ) as i32);
    // check if we are in heap-order
    if rt::known(*__comp)(__first.op_index(child).to_f32(), __first.op_index(__start).to_f32()) {
        // we are, __start is larger than its largest child
        return;
    }
    let top: f32 =
        _IterOps__ClassicAlgPolicy::__iter_move_UnalignedSlot_f32_0(__first.base.op_add(__start as u32)).to_f32();
    loop {
        // we are not in heap-order, swap the parent with its largest child
        UnalignedSlot_f32_Reference::op_assign_Reference_ref(
            &mut __first.op_index(__start),
            _IterOps__ClassicAlgPolicy::__iter_move_UnalignedSlot_f32_0(__first.base.op_add(child as u32)),
        );
        __start = child;
        if __len.wrapping_sub(2) / 2 < child {
            break;
        }
        // recompute the child based off of the updated parent
        child = 2i32.wrapping_mul(child).wrapping_add(1);
        child = child.wrapping_add(rt::known(*__comp)(
            __first.op_index(child).to_f32(),
            __first.op_index(child.wrapping_add(1)).to_f32(),
        ) as i32);
        if rt::known(*__comp)(__first.op_index(child).to_f32(), top) {
            break;
        }
    }
    UnalignedSlot_f32_Reference::op_assign(&mut __first.op_index(__start), top);
}

#[inline]
pub unsafe fn __sift_down_0ed6(
    __first: *mut i32,
    __comp: *mut Option<unsafe fn(i32, i32) -> bool>,
    __len: isize,
    mut __start: isize,
) {
    // left-child of __start is at 2 * __start + 1
    // right-child of __start is at 2 * __start + 2
    let mut child = __start;
    if __len < 2 || __len.wrapping_sub(2) / 2 < child {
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
    let top = *_IterOps__ClassicAlgPolicy::__iter_move_i32_ptr_0(__first.offset(__start));
    loop {
        // we are not in heap-order, swap the parent with its largest child
        *__first.offset(__start) = *_IterOps__ClassicAlgPolicy::__iter_move_i32_ptr_0(__first.offset(child));
        __start = child;
        if __len.wrapping_sub(2) / 2 < child {
            break;
        }
        // recompute the child based off of the updated parent
        child = 2isize.wrapping_mul(child).wrapping_add(1);
        child = child
            .wrapping_add(rt::known(*__comp)(*__first.offset(child), *__first.offset(child.wrapping_add(1))) as isize);
        if rt::known(*__comp)(*__first.offset(child), top) {
            break;
        }
    }
    *__first.offset(__start) = top;
}

#[inline]
pub unsafe fn __sift_down_561d(
    __first: UnalignedSlot_i32,
    __comp: *mut Option<unsafe fn(i32, i32) -> bool>,
    __len: i32,
    mut __start: i32,
) {
    // left-child of __start is at 2 * __start + 1
    // right-child of __start is at 2 * __start + 2
    let mut child = __start;
    if __len < 2 || __len.wrapping_sub(2) / 2 < child {
        return;
    }
    child = 2i32.wrapping_mul(child).wrapping_add(1);
    // right-child exists and is greater than left-child
    child = child.wrapping_add(rt::known(*__comp)(
        __first.op_index(child).to_i32(),
        __first.op_index(child.wrapping_add(1)).to_i32(),
    ) as i32);
    // check if we are in heap-order
    if rt::known(*__comp)(__first.op_index(child).to_i32(), __first.op_index(__start).to_i32()) {
        // we are, __start is larger than its largest child
        return;
    }
    let top: i32 =
        _IterOps__ClassicAlgPolicy::__iter_move_UnalignedSlot_i32_0(__first.base.op_add(__start as u32)).to_i32();
    loop {
        // we are not in heap-order, swap the parent with its largest child
        UnalignedSlot_i32_Reference::op_assign_Reference_ref(
            &mut __first.op_index(__start),
            _IterOps__ClassicAlgPolicy::__iter_move_UnalignedSlot_i32_0(__first.base.op_add(child as u32)),
        );
        __start = child;
        if __len.wrapping_sub(2) / 2 < child {
            break;
        }
        // recompute the child based off of the updated parent
        child = 2i32.wrapping_mul(child).wrapping_add(1);
        child = child.wrapping_add(rt::known(*__comp)(
            __first.op_index(child).to_i32(),
            __first.op_index(child.wrapping_add(1)).to_i32(),
        ) as i32);
        if rt::known(*__comp)(__first.op_index(child).to_i32(), top) {
            break;
        }
    }
    UnalignedSlot_i32_Reference::op_assign(&mut __first.op_index(__start), top);
}

#[inline]
pub unsafe fn __sift_down_3909(
    __first: *mut isize,
    __comp: *mut Option<unsafe fn(isize, isize) -> bool>,
    __len: isize,
    mut __start: isize,
) {
    // left-child of __start is at 2 * __start + 1
    // right-child of __start is at 2 * __start + 2
    let mut child = __start;
    if __len < 2 || __len.wrapping_sub(2) / 2 < child {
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
    let top = *_IterOps__ClassicAlgPolicy::__iter_move_isize_ptr_0(__first.offset(__start));
    loop {
        // we are not in heap-order, swap the parent with its largest child
        *__first.offset(__start) = *_IterOps__ClassicAlgPolicy::__iter_move_isize_ptr_0(__first.offset(child));
        __start = child;
        if __len.wrapping_sub(2) / 2 < child {
            break;
        }
        // recompute the child based off of the updated parent
        child = 2isize.wrapping_mul(child).wrapping_add(1);
        child = child
            .wrapping_add(rt::known(*__comp)(*__first.offset(child), *__first.offset(child.wrapping_add(1))) as isize);
        if rt::known(*__comp)(*__first.offset(child), top) {
            break;
        }
    }
    *__first.offset(__start) = top;
}

#[inline]
pub unsafe fn __sift_down_80f3(
    __first: UnalignedSlot_isize,
    __comp: *mut Option<unsafe fn(isize, isize) -> bool>,
    __len: i32,
    mut __start: i32,
) {
    // left-child of __start is at 2 * __start + 1
    // right-child of __start is at 2 * __start + 2
    let mut child = __start;
    if __len < 2 || __len.wrapping_sub(2) / 2 < child {
        return;
    }
    child = 2i32.wrapping_mul(child).wrapping_add(1);
    // right-child exists and is greater than left-child
    child = child.wrapping_add(rt::known(*__comp)(
        __first.op_index(child).to_isize(),
        __first.op_index(child.wrapping_add(1)).to_isize(),
    ) as i32);
    // check if we are in heap-order
    if rt::known(*__comp)(__first.op_index(child).to_isize(), __first.op_index(__start).to_isize()) {
        // we are, __start is larger than its largest child
        return;
    }
    let top: isize =
        _IterOps__ClassicAlgPolicy::__iter_move_UnalignedSlot_isize_0(__first.base.op_add(__start as u32)).to_isize();
    loop {
        // we are not in heap-order, swap the parent with its largest child
        UnalignedSlot_isize_Reference::op_assign_Reference_ref(
            &mut __first.op_index(__start),
            _IterOps__ClassicAlgPolicy::__iter_move_UnalignedSlot_isize_0(__first.base.op_add(child as u32)),
        );
        __start = child;
        if __len.wrapping_sub(2) / 2 < child {
            break;
        }
        // recompute the child based off of the updated parent
        child = 2i32.wrapping_mul(child).wrapping_add(1);
        child = child.wrapping_add(rt::known(*__comp)(
            __first.op_index(child).to_isize(),
            __first.op_index(child.wrapping_add(1)).to_isize(),
        ) as i32);
        if rt::known(*__comp)(__first.op_index(child).to_isize(), top) {
            break;
        }
    }
    UnalignedSlot_isize_Reference::op_assign(&mut __first.op_index(__start), top);
}

#[inline]
pub unsafe fn __sift_down_2024(
    __first: *mut i16,
    __comp: *mut Option<unsafe fn(i16, i16) -> bool>,
    __len: isize,
    mut __start: isize,
) {
    // left-child of __start is at 2 * __start + 1
    // right-child of __start is at 2 * __start + 2
    let mut child = __start;
    if __len < 2 || __len.wrapping_sub(2) / 2 < child {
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
    let top = *_IterOps__ClassicAlgPolicy::__iter_move_i16_ptr_0(__first.offset(__start));
    loop {
        // we are not in heap-order, swap the parent with its largest child
        *__first.offset(__start) = *_IterOps__ClassicAlgPolicy::__iter_move_i16_ptr_0(__first.offset(child));
        __start = child;
        if __len.wrapping_sub(2) / 2 < child {
            break;
        }
        // recompute the child based off of the updated parent
        child = 2isize.wrapping_mul(child).wrapping_add(1);
        child = child
            .wrapping_add(rt::known(*__comp)(*__first.offset(child), *__first.offset(child.wrapping_add(1))) as isize);
        if rt::known(*__comp)(*__first.offset(child), top) {
            break;
        }
    }
    *__first.offset(__start) = top;
}

#[inline]
pub unsafe fn __sift_down_62d5(
    __first: UnalignedSlot_i16,
    __comp: *mut Option<unsafe fn(i16, i16) -> bool>,
    __len: i32,
    mut __start: i32,
) {
    // left-child of __start is at 2 * __start + 1
    // right-child of __start is at 2 * __start + 2
    let mut child = __start;
    if __len < 2 || __len.wrapping_sub(2) / 2 < child {
        return;
    }
    child = 2i32.wrapping_mul(child).wrapping_add(1);
    // right-child exists and is greater than left-child
    child = child.wrapping_add(rt::known(*__comp)(
        __first.op_index(child).to_i16(),
        __first.op_index(child.wrapping_add(1)).to_i16(),
    ) as i32);
    // check if we are in heap-order
    if rt::known(*__comp)(__first.op_index(child).to_i16(), __first.op_index(__start).to_i16()) {
        // we are, __start is larger than its largest child
        return;
    }
    let top: i16 =
        _IterOps__ClassicAlgPolicy::__iter_move_UnalignedSlot_i16_0(__first.base.op_add(__start as u32)).to_i16();
    loop {
        // we are not in heap-order, swap the parent with its largest child
        UnalignedSlot_i16_Reference::op_assign_Reference_ref(
            &mut __first.op_index(__start),
            _IterOps__ClassicAlgPolicy::__iter_move_UnalignedSlot_i16_0(__first.base.op_add(child as u32)),
        );
        __start = child;
        if __len.wrapping_sub(2) / 2 < child {
            break;
        }
        // recompute the child based off of the updated parent
        child = 2i32.wrapping_mul(child).wrapping_add(1);
        child = child.wrapping_add(rt::known(*__comp)(
            __first.op_index(child).to_i16(),
            __first.op_index(child.wrapping_add(1)).to_i16(),
        ) as i32);
        if rt::known(*__comp)(__first.op_index(child).to_i16(), top) {
            break;
        }
    }
    UnalignedSlot_i16_Reference::op_assign(&mut __first.op_index(__start), top);
}

#[inline]
pub unsafe fn __sift_down_0592(
    __first: *mut i8,
    __comp: *mut Option<unsafe fn(i8, i8) -> bool>,
    __len: isize,
    mut __start: isize,
) {
    // left-child of __start is at 2 * __start + 1
    // right-child of __start is at 2 * __start + 2
    let mut child = __start;
    if __len < 2 || __len.wrapping_sub(2) / 2 < child {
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
    let top = *_IterOps__ClassicAlgPolicy::__iter_move_i8_ptr_0(__first.offset(__start));
    loop {
        // we are not in heap-order, swap the parent with its largest child
        *__first.offset(__start) = *_IterOps__ClassicAlgPolicy::__iter_move_i8_ptr_0(__first.offset(child));
        __start = child;
        if __len.wrapping_sub(2) / 2 < child {
            break;
        }
        // recompute the child based off of the updated parent
        child = 2isize.wrapping_mul(child).wrapping_add(1);
        child = child
            .wrapping_add(rt::known(*__comp)(*__first.offset(child), *__first.offset(child.wrapping_add(1))) as isize);
        if rt::known(*__comp)(*__first.offset(child), top) {
            break;
        }
    }
    *__first.offset(__start) = top;
}

#[inline]
pub unsafe fn __sift_down_ca33(
    __first: UnalignedSlot_i8,
    __comp: *mut Option<unsafe fn(i8, i8) -> bool>,
    __len: i32,
    mut __start: i32,
) {
    // left-child of __start is at 2 * __start + 1
    // right-child of __start is at 2 * __start + 2
    let mut child = __start;
    if __len < 2 || __len.wrapping_sub(2) / 2 < child {
        return;
    }
    child = 2i32.wrapping_mul(child).wrapping_add(1);
    // right-child exists and is greater than left-child
    child = child.wrapping_add(rt::known(*__comp)(
        __first.op_index(child).to_i8(),
        __first.op_index(child.wrapping_add(1)).to_i8(),
    ) as i32);
    // check if we are in heap-order
    if rt::known(*__comp)(__first.op_index(child).to_i8(), __first.op_index(__start).to_i8()) {
        // we are, __start is larger than its largest child
        return;
    }
    let top: i8 =
        _IterOps__ClassicAlgPolicy::__iter_move_UnalignedSlot_i8_0(__first.base.op_add(__start as u32)).to_i8();
    loop {
        // we are not in heap-order, swap the parent with its largest child
        UnalignedSlot_i8_Reference::op_assign_Reference_ref(
            &mut __first.op_index(__start),
            _IterOps__ClassicAlgPolicy::__iter_move_UnalignedSlot_i8_0(__first.base.op_add(child as u32)),
        );
        __start = child;
        if __len.wrapping_sub(2) / 2 < child {
            break;
        }
        // recompute the child based off of the updated parent
        child = 2i32.wrapping_mul(child).wrapping_add(1);
        child = child.wrapping_add(rt::known(*__comp)(
            __first.op_index(child).to_i8(),
            __first.op_index(child.wrapping_add(1)).to_i8(),
        ) as i32);
        if rt::known(*__comp)(__first.op_index(child).to_i8(), top) {
            break;
        }
    }
    UnalignedSlot_i8_Reference::op_assign(&mut __first.op_index(__start), top);
}

#[inline]
pub unsafe fn __sift_down_72b7(
    __first: *mut u8,
    __comp: *mut Option<unsafe fn(u8, u8) -> bool>,
    __len: isize,
    mut __start: isize,
) {
    // left-child of __start is at 2 * __start + 1
    // right-child of __start is at 2 * __start + 2
    let mut child = __start;
    if __len < 2 || __len.wrapping_sub(2) / 2 < child {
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
    let top = *_IterOps__ClassicAlgPolicy::__iter_move_u8_ptr_0(__first.offset(__start));
    loop {
        // we are not in heap-order, swap the parent with its largest child
        *__first.offset(__start) = *_IterOps__ClassicAlgPolicy::__iter_move_u8_ptr_0(__first.offset(child));
        __start = child;
        if __len.wrapping_sub(2) / 2 < child {
            break;
        }
        // recompute the child based off of the updated parent
        child = 2isize.wrapping_mul(child).wrapping_add(1);
        child = child
            .wrapping_add(rt::known(*__comp)(*__first.offset(child), *__first.offset(child.wrapping_add(1))) as isize);
        if rt::known(*__comp)(*__first.offset(child), top) {
            break;
        }
    }
    *__first.offset(__start) = top;
}

#[inline]
pub unsafe fn __sift_down_c293(
    __first: UnalignedSlot_u8,
    __comp: *mut Option<unsafe fn(u8, u8) -> bool>,
    __len: i32,
    mut __start: i32,
) {
    // left-child of __start is at 2 * __start + 1
    // right-child of __start is at 2 * __start + 2
    let mut child = __start;
    if __len < 2 || __len.wrapping_sub(2) / 2 < child {
        return;
    }
    child = 2i32.wrapping_mul(child).wrapping_add(1);
    // right-child exists and is greater than left-child
    child = child.wrapping_add(rt::known(*__comp)(
        __first.op_index(child).to_u8(),
        __first.op_index(child.wrapping_add(1)).to_u8(),
    ) as i32);
    // check if we are in heap-order
    if rt::known(*__comp)(__first.op_index(child).to_u8(), __first.op_index(__start).to_u8()) {
        // we are, __start is larger than its largest child
        return;
    }
    let top: u8 =
        _IterOps__ClassicAlgPolicy::__iter_move_UnalignedSlot_u8_0(__first.base.op_add(__start as u32)).to_u8();
    loop {
        // we are not in heap-order, swap the parent with its largest child
        UnalignedSlot_u8_Reference::op_assign_Reference_ref(
            &mut __first.op_index(__start),
            _IterOps__ClassicAlgPolicy::__iter_move_UnalignedSlot_u8_0(__first.base.op_add(child as u32)),
        );
        __start = child;
        if __len.wrapping_sub(2) / 2 < child {
            break;
        }
        // recompute the child based off of the updated parent
        child = 2i32.wrapping_mul(child).wrapping_add(1);
        child = child.wrapping_add(rt::known(*__comp)(
            __first.op_index(child).to_u8(),
            __first.op_index(child.wrapping_add(1)).to_u8(),
        ) as i32);
        if rt::known(*__comp)(__first.op_index(child).to_u8(), top) {
            break;
        }
    }
    UnalignedSlot_u8_Reference::op_assign(&mut __first.op_index(__start), top);
}

#[inline]
pub unsafe fn __sift_down_82bc(
    __first: *mut u32,
    __comp: *mut Option<unsafe fn(u32, u32) -> bool>,
    __len: isize,
    mut __start: isize,
) {
    // left-child of __start is at 2 * __start + 1
    // right-child of __start is at 2 * __start + 2
    let mut child = __start;
    if __len < 2 || __len.wrapping_sub(2) / 2 < child {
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
    let top = *_IterOps__ClassicAlgPolicy::__iter_move_u32_ptr_0(__first.offset(__start));
    loop {
        // we are not in heap-order, swap the parent with its largest child
        *__first.offset(__start) = *_IterOps__ClassicAlgPolicy::__iter_move_u32_ptr_0(__first.offset(child));
        __start = child;
        if __len.wrapping_sub(2) / 2 < child {
            break;
        }
        // recompute the child based off of the updated parent
        child = 2isize.wrapping_mul(child).wrapping_add(1);
        child = child
            .wrapping_add(rt::known(*__comp)(*__first.offset(child), *__first.offset(child.wrapping_add(1))) as isize);
        if rt::known(*__comp)(*__first.offset(child), top) {
            break;
        }
    }
    *__first.offset(__start) = top;
}

#[inline]
pub unsafe fn __sift_down_36bd(
    __first: UnalignedSlot_u32,
    __comp: *mut Option<unsafe fn(u32, u32) -> bool>,
    __len: i32,
    mut __start: i32,
) {
    // left-child of __start is at 2 * __start + 1
    // right-child of __start is at 2 * __start + 2
    let mut child = __start;
    if __len < 2 || __len.wrapping_sub(2) / 2 < child {
        return;
    }
    child = 2i32.wrapping_mul(child).wrapping_add(1);
    // right-child exists and is greater than left-child
    child = child.wrapping_add(rt::known(*__comp)(
        __first.op_index(child).to_u32(),
        __first.op_index(child.wrapping_add(1)).to_u32(),
    ) as i32);
    // check if we are in heap-order
    if rt::known(*__comp)(__first.op_index(child).to_u32(), __first.op_index(__start).to_u32()) {
        // we are, __start is larger than its largest child
        return;
    }
    let top: u32 =
        _IterOps__ClassicAlgPolicy::__iter_move_UnalignedSlot_u32_0(__first.base.op_add(__start as u32)).to_u32();
    loop {
        // we are not in heap-order, swap the parent with its largest child
        UnalignedSlot_u32_Reference::op_assign_Reference_ref(
            &mut __first.op_index(__start),
            _IterOps__ClassicAlgPolicy::__iter_move_UnalignedSlot_u32_0(__first.base.op_add(child as u32)),
        );
        __start = child;
        if __len.wrapping_sub(2) / 2 < child {
            break;
        }
        // recompute the child based off of the updated parent
        child = 2i32.wrapping_mul(child).wrapping_add(1);
        child = child.wrapping_add(rt::known(*__comp)(
            __first.op_index(child).to_u32(),
            __first.op_index(child.wrapping_add(1)).to_u32(),
        ) as i32);
        if rt::known(*__comp)(__first.op_index(child).to_u32(), top) {
            break;
        }
    }
    UnalignedSlot_u32_Reference::op_assign(&mut __first.op_index(__start), top);
}

#[inline]
pub unsafe fn __sift_down_b23c(
    __first: *mut usize,
    __comp: *mut Option<unsafe fn(usize, usize) -> bool>,
    __len: isize,
    mut __start: isize,
) {
    // left-child of __start is at 2 * __start + 1
    // right-child of __start is at 2 * __start + 2
    let mut child = __start;
    if __len < 2 || __len.wrapping_sub(2) / 2 < child {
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
    let top = *_IterOps__ClassicAlgPolicy::__iter_move_usize_ptr_0(__first.offset(__start));
    loop {
        // we are not in heap-order, swap the parent with its largest child
        *__first.offset(__start) = *_IterOps__ClassicAlgPolicy::__iter_move_usize_ptr_0(__first.offset(child));
        __start = child;
        if __len.wrapping_sub(2) / 2 < child {
            break;
        }
        // recompute the child based off of the updated parent
        child = 2isize.wrapping_mul(child).wrapping_add(1);
        child = child
            .wrapping_add(rt::known(*__comp)(*__first.offset(child), *__first.offset(child.wrapping_add(1))) as isize);
        if rt::known(*__comp)(*__first.offset(child), top) {
            break;
        }
    }
    *__first.offset(__start) = top;
}

#[inline]
pub unsafe fn __sift_down_b673(
    __first: UnalignedSlot_usize,
    __comp: *mut Option<unsafe fn(usize, usize) -> bool>,
    __len: i32,
    mut __start: i32,
) {
    // left-child of __start is at 2 * __start + 1
    // right-child of __start is at 2 * __start + 2
    let mut child = __start;
    if __len < 2 || __len.wrapping_sub(2) / 2 < child {
        return;
    }
    child = 2i32.wrapping_mul(child).wrapping_add(1);
    // right-child exists and is greater than left-child
    child = child.wrapping_add(rt::known(*__comp)(
        __first.op_index(child).to_usize(),
        __first.op_index(child.wrapping_add(1)).to_usize(),
    ) as i32);
    // check if we are in heap-order
    if rt::known(*__comp)(__first.op_index(child).to_usize(), __first.op_index(__start).to_usize()) {
        // we are, __start is larger than its largest child
        return;
    }
    let top: usize =
        _IterOps__ClassicAlgPolicy::__iter_move_UnalignedSlot_usize_0(__first.base.op_add(__start as u32)).to_usize();
    loop {
        // we are not in heap-order, swap the parent with its largest child
        UnalignedSlot_usize_Reference::op_assign_Reference_ref(
            &mut __first.op_index(__start),
            _IterOps__ClassicAlgPolicy::__iter_move_UnalignedSlot_usize_0(__first.base.op_add(child as u32)),
        );
        __start = child;
        if __len.wrapping_sub(2) / 2 < child {
            break;
        }
        // recompute the child based off of the updated parent
        child = 2i32.wrapping_mul(child).wrapping_add(1);
        child = child.wrapping_add(rt::known(*__comp)(
            __first.op_index(child).to_usize(),
            __first.op_index(child.wrapping_add(1)).to_usize(),
        ) as i32);
        if rt::known(*__comp)(__first.op_index(child).to_usize(), top) {
            break;
        }
    }
    UnalignedSlot_usize_Reference::op_assign(&mut __first.op_index(__start), top);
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
    if __len < 2 || __len.wrapping_sub(2) / 2 < child {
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
    let top = *_IterOps__ClassicAlgPolicy::__iter_move_f64_ptr_0(__first.offset(__start));
    loop {
        // we are not in heap-order, swap the parent with its largest child
        *__first.offset(__start) = *_IterOps__ClassicAlgPolicy::__iter_move_f64_ptr_0(__first.offset(child));
        __start = child;
        if __len.wrapping_sub(2) / 2 < child {
            break;
        }
        // recompute the child based off of the updated parent
        child = 2isize.wrapping_mul(child).wrapping_add(1);
        child = child.wrapping_add(rt::known(*__comp)(
            rt::f64_to_u16(*__first.offset(child)),
            rt::f64_to_u16(*__first.offset(child.wrapping_add(1))),
        ) as isize);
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
    if __len < 2 || __len.wrapping_sub(2) / 2 < child {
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
    let top = *_IterOps__ClassicAlgPolicy::__iter_move_f32_ptr_0(__first.offset(__start));
    loop {
        // we are not in heap-order, swap the parent with its largest child
        *__first.offset(__start) = *_IterOps__ClassicAlgPolicy::__iter_move_f32_ptr_0(__first.offset(child));
        __start = child;
        if __len.wrapping_sub(2) / 2 < child {
            break;
        }
        // recompute the child based off of the updated parent
        child = 2isize.wrapping_mul(child).wrapping_add(1);
        child = child.wrapping_add(rt::known(*__comp)(
            rt::f32_to_u16(*__first.offset(child)),
            rt::f32_to_u16(*__first.offset(child.wrapping_add(1))),
        ) as isize);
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
    if __len < 2 || __len.wrapping_sub(2) / 2 < child {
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
    let top = *_IterOps__ClassicAlgPolicy::__iter_move_i32_ptr_0(__first.offset(__start));
    loop {
        // we are not in heap-order, swap the parent with its largest child
        *__first.offset(__start) = *_IterOps__ClassicAlgPolicy::__iter_move_i32_ptr_0(__first.offset(child));
        __start = child;
        if __len.wrapping_sub(2) / 2 < child {
            break;
        }
        // recompute the child based off of the updated parent
        child = 2isize.wrapping_mul(child).wrapping_add(1);
        child = child.wrapping_add(rt::known(*__comp)(
            *__first.offset(child) as u16,
            *__first.offset(child.wrapping_add(1)) as u16,
        ) as isize);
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
    if __len < 2 || __len.wrapping_sub(2) / 2 < child {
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
    let top = *_IterOps__ClassicAlgPolicy::__iter_move_isize_ptr_0(__first.offset(__start));
    loop {
        // we are not in heap-order, swap the parent with its largest child
        *__first.offset(__start) = *_IterOps__ClassicAlgPolicy::__iter_move_isize_ptr_0(__first.offset(child));
        __start = child;
        if __len.wrapping_sub(2) / 2 < child {
            break;
        }
        // recompute the child based off of the updated parent
        child = 2isize.wrapping_mul(child).wrapping_add(1);
        child = child.wrapping_add(rt::known(*__comp)(
            *__first.offset(child) as u16,
            *__first.offset(child.wrapping_add(1)) as u16,
        ) as isize);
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
    if __len < 2 || __len.wrapping_sub(2) / 2 < child {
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
    let top = *_IterOps__ClassicAlgPolicy::__iter_move_i16_ptr_0(__first.offset(__start));
    loop {
        // we are not in heap-order, swap the parent with its largest child
        *__first.offset(__start) = *_IterOps__ClassicAlgPolicy::__iter_move_i16_ptr_0(__first.offset(child));
        __start = child;
        if __len.wrapping_sub(2) / 2 < child {
            break;
        }
        // recompute the child based off of the updated parent
        child = 2isize.wrapping_mul(child).wrapping_add(1);
        child = child.wrapping_add(rt::known(*__comp)(
            *__first.offset(child) as u16,
            *__first.offset(child.wrapping_add(1)) as u16,
        ) as isize);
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
    if __len < 2 || __len.wrapping_sub(2) / 2 < child {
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
    let top = *_IterOps__ClassicAlgPolicy::__iter_move_i8_ptr_0(__first.offset(__start));
    loop {
        // we are not in heap-order, swap the parent with its largest child
        *__first.offset(__start) = *_IterOps__ClassicAlgPolicy::__iter_move_i8_ptr_0(__first.offset(child));
        __start = child;
        if __len.wrapping_sub(2) / 2 < child {
            break;
        }
        // recompute the child based off of the updated parent
        child = 2isize.wrapping_mul(child).wrapping_add(1);
        child = child.wrapping_add(rt::known(*__comp)(
            *__first.offset(child) as u16,
            *__first.offset(child.wrapping_add(1)) as u16,
        ) as isize);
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
    if __len < 2 || __len.wrapping_sub(2) / 2 < child {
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
    let top = *_IterOps__ClassicAlgPolicy::__iter_move_u8_ptr_0(__first.offset(__start));
    loop {
        // we are not in heap-order, swap the parent with its largest child
        *__first.offset(__start) = *_IterOps__ClassicAlgPolicy::__iter_move_u8_ptr_0(__first.offset(child));
        __start = child;
        if __len.wrapping_sub(2) / 2 < child {
            break;
        }
        // recompute the child based off of the updated parent
        child = 2isize.wrapping_mul(child).wrapping_add(1);
        child = child.wrapping_add(rt::known(*__comp)(
            *__first.offset(child) as u16,
            *__first.offset(child.wrapping_add(1)) as u16,
        ) as isize);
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
    if __len < 2 || __len.wrapping_sub(2) / 2 < child {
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
    let top = *_IterOps__ClassicAlgPolicy::__iter_move_u32_ptr_0(__first.offset(__start));
    loop {
        // we are not in heap-order, swap the parent with its largest child
        *__first.offset(__start) = *_IterOps__ClassicAlgPolicy::__iter_move_u32_ptr_0(__first.offset(child));
        __start = child;
        if __len.wrapping_sub(2) / 2 < child {
            break;
        }
        // recompute the child based off of the updated parent
        child = 2isize.wrapping_mul(child).wrapping_add(1);
        child = child.wrapping_add(rt::known(*__comp)(
            *__first.offset(child) as u16,
            *__first.offset(child.wrapping_add(1)) as u16,
        ) as isize);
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
    if __len < 2 || __len.wrapping_sub(2) / 2 < child {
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
    let top = *_IterOps__ClassicAlgPolicy::__iter_move_usize_ptr_0(__first.offset(__start));
    loop {
        // we are not in heap-order, swap the parent with its largest child
        *__first.offset(__start) = *_IterOps__ClassicAlgPolicy::__iter_move_usize_ptr_0(__first.offset(child));
        __start = child;
        if __len.wrapping_sub(2) / 2 < child {
            break;
        }
        // recompute the child based off of the updated parent
        child = 2isize.wrapping_mul(child).wrapping_add(1);
        child = child.wrapping_add(rt::known(*__comp)(
            *__first.offset(child) as u16,
            *__first.offset(child.wrapping_add(1)) as u16,
        ) as isize);
        if rt::known(*__comp)(*__first.offset(child) as u16, top as u16) {
            break;
        }
    }
    *__first.offset(__start) = top;
}

#[inline]
pub unsafe fn __sift_down_0c23(
    __first: *mut u16,
    __comp: *mut Option<unsafe fn(u16, u16) -> bool>,
    __len: isize,
    mut __start: isize,
) {
    // left-child of __start is at 2 * __start + 1
    // right-child of __start is at 2 * __start + 2
    let mut child = __start;
    if __len < 2 || __len.wrapping_sub(2) / 2 < child {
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
    let top = *_IterOps__ClassicAlgPolicy::__iter_move_u16_ptr_0(__first.offset(__start));
    loop {
        // we are not in heap-order, swap the parent with its largest child
        *__first.offset(__start) = *_IterOps__ClassicAlgPolicy::__iter_move_u16_ptr_0(__first.offset(child));
        __start = child;
        if __len.wrapping_sub(2) / 2 < child {
            break;
        }
        // recompute the child based off of the updated parent
        child = 2isize.wrapping_mul(child).wrapping_add(1);
        child = child
            .wrapping_add(rt::known(*__comp)(*__first.offset(child), *__first.offset(child.wrapping_add(1))) as isize);
        if rt::known(*__comp)(*__first.offset(child), top) {
            break;
        }
    }
    *__first.offset(__start) = top;
}

#[inline]
pub unsafe fn __sift_down_31fe(
    __first: UnalignedSlot_u16,
    __comp: *mut Option<unsafe fn(u16, u16) -> bool>,
    __len: i32,
    mut __start: i32,
) {
    // left-child of __start is at 2 * __start + 1
    // right-child of __start is at 2 * __start + 2
    let mut child = __start;
    if __len < 2 || __len.wrapping_sub(2) / 2 < child {
        return;
    }
    child = 2i32.wrapping_mul(child).wrapping_add(1);
    // right-child exists and is greater than left-child
    child = child.wrapping_add(rt::known(*__comp)(
        __first.op_index(child).to_u16(),
        __first.op_index(child.wrapping_add(1)).to_u16(),
    ) as i32);
    // check if we are in heap-order
    if rt::known(*__comp)(__first.op_index(child).to_u16(), __first.op_index(__start).to_u16()) {
        // we are, __start is larger than its largest child
        return;
    }
    let top: u16 =
        _IterOps__ClassicAlgPolicy::__iter_move_UnalignedSlot_u16_0(__first.base.op_add(__start as u32)).to_u16();
    loop {
        // we are not in heap-order, swap the parent with its largest child
        UnalignedSlot_u16_Reference::op_assign_Reference_ref(
            &mut __first.op_index(__start),
            _IterOps__ClassicAlgPolicy::__iter_move_UnalignedSlot_u16_0(__first.base.op_add(child as u32)),
        );
        __start = child;
        if __len.wrapping_sub(2) / 2 < child {
            break;
        }
        // recompute the child based off of the updated parent
        child = 2i32.wrapping_mul(child).wrapping_add(1);
        child = child.wrapping_add(rt::known(*__comp)(
            __first.op_index(child).to_u16(),
            __first.op_index(child.wrapping_add(1)).to_u16(),
        ) as i32);
        if rt::known(*__comp)(__first.op_index(child).to_u16(), top) {
            break;
        }
    }
    UnalignedSlot_u16_Reference::op_assign(&mut __first.op_index(__start), top);
}

#[inline]
pub unsafe fn __sift_down_635d(__first: UnalignedSlot_f64, __comp: *mut __less, __len: i32, mut __start: i32) {
    // left-child of __start is at 2 * __start + 1
    // right-child of __start is at 2 * __start + 2
    let mut child = __start;
    if __len < 2 || __len.wrapping_sub(2) / 2 < child {
        return;
    }
    child = 2i32.wrapping_mul(child).wrapping_add(1);
    // right-child exists and is greater than left-child
    child = child.wrapping_add((*__comp).__Cr_call_Reference_Reference_Reference_ref_Reference_ref_const_42_6cfd7(
        __first.op_index(child),
        __first.op_index(child.wrapping_add(1)),
    ) as i32);
    // check if we are in heap-order
    if (*__comp).__Cr_call_Reference_Reference_Reference_ref_Reference_ref_const_42_6cfd7(
        __first.op_index(child),
        __first.op_index(__start),
    ) {
        // we are, __start is larger than its largest child
        return;
    }
    let top: f64 =
        _IterOps__ClassicAlgPolicy::__iter_move_UnalignedSlot_f64_0(__first.base.op_add(__start as u32)).to_f64();
    loop {
        // we are not in heap-order, swap the parent with its largest child
        UnalignedSlot_f64_Reference::op_assign_Reference_ref(
            &mut __first.op_index(__start),
            _IterOps__ClassicAlgPolicy::__iter_move_UnalignedSlot_f64_0(__first.base.op_add(child as u32)),
        );
        __start = child;
        if __len.wrapping_sub(2) / 2 < child {
            break;
        }
        // recompute the child based off of the updated parent
        child = 2i32.wrapping_mul(child).wrapping_add(1);
        child = child.wrapping_add((*__comp).__Cr_call_Reference_Reference_Reference_ref_Reference_ref_const_42_6cfd7(
            __first.op_index(child),
            __first.op_index(child.wrapping_add(1)),
        ) as i32);
        if (*__comp).call_Reference_f64(__first.op_index(child), top) {
            break;
        }
    }
    UnalignedSlot_f64_Reference::op_assign(&mut __first.op_index(__start), top);
}

#[inline]
pub unsafe fn __sift_down_4e10(__first: UnalignedSlot_f32, __comp: *mut __less, __len: i32, mut __start: i32) {
    // left-child of __start is at 2 * __start + 1
    // right-child of __start is at 2 * __start + 2
    let mut child = __start;
    if __len < 2 || __len.wrapping_sub(2) / 2 < child {
        return;
    }
    child = 2i32.wrapping_mul(child).wrapping_add(1);
    // right-child exists and is greater than left-child
    child = child.wrapping_add((*__comp).__Cr_call_Reference_Reference_Reference_ref_Reference_ref_const_42_91bbc(
        __first.op_index(child),
        __first.op_index(child.wrapping_add(1)),
    ) as i32);
    // check if we are in heap-order
    if (*__comp).__Cr_call_Reference_Reference_Reference_ref_Reference_ref_const_42_91bbc(
        __first.op_index(child),
        __first.op_index(__start),
    ) {
        // we are, __start is larger than its largest child
        return;
    }
    let top: f32 =
        _IterOps__ClassicAlgPolicy::__iter_move_UnalignedSlot_f32_0(__first.base.op_add(__start as u32)).to_f32();
    loop {
        // we are not in heap-order, swap the parent with its largest child
        UnalignedSlot_f32_Reference::op_assign_Reference_ref(
            &mut __first.op_index(__start),
            _IterOps__ClassicAlgPolicy::__iter_move_UnalignedSlot_f32_0(__first.base.op_add(child as u32)),
        );
        __start = child;
        if __len.wrapping_sub(2) / 2 < child {
            break;
        }
        // recompute the child based off of the updated parent
        child = 2i32.wrapping_mul(child).wrapping_add(1);
        child = child.wrapping_add((*__comp).__Cr_call_Reference_Reference_Reference_ref_Reference_ref_const_42_91bbc(
            __first.op_index(child),
            __first.op_index(child.wrapping_add(1)),
        ) as i32);
        if (*__comp).call_Reference_f32(__first.op_index(child), top) {
            break;
        }
    }
    UnalignedSlot_f32_Reference::op_assign(&mut __first.op_index(__start), top);
}

#[inline]
pub unsafe fn __sift_down_adf1(__first: UnalignedSlot_i32, __comp: *mut __less, __len: i32, mut __start: i32) {
    // left-child of __start is at 2 * __start + 1
    // right-child of __start is at 2 * __start + 2
    let mut child = __start;
    if __len < 2 || __len.wrapping_sub(2) / 2 < child {
        return;
    }
    child = 2i32.wrapping_mul(child).wrapping_add(1);
    // right-child exists and is greater than left-child
    child = child.wrapping_add((*__comp).__Cr_call_Reference_Reference_Reference_ref_Reference_ref_const_42_ad3ba(
        __first.op_index(child),
        __first.op_index(child.wrapping_add(1)),
    ) as i32);
    // check if we are in heap-order
    if (*__comp).__Cr_call_Reference_Reference_Reference_ref_Reference_ref_const_42_ad3ba(
        __first.op_index(child),
        __first.op_index(__start),
    ) {
        // we are, __start is larger than its largest child
        return;
    }
    let top: i32 =
        _IterOps__ClassicAlgPolicy::__iter_move_UnalignedSlot_i32_0(__first.base.op_add(__start as u32)).to_i32();
    loop {
        // we are not in heap-order, swap the parent with its largest child
        UnalignedSlot_i32_Reference::op_assign_Reference_ref(
            &mut __first.op_index(__start),
            _IterOps__ClassicAlgPolicy::__iter_move_UnalignedSlot_i32_0(__first.base.op_add(child as u32)),
        );
        __start = child;
        if __len.wrapping_sub(2) / 2 < child {
            break;
        }
        // recompute the child based off of the updated parent
        child = 2i32.wrapping_mul(child).wrapping_add(1);
        child = child.wrapping_add((*__comp).__Cr_call_Reference_Reference_Reference_ref_Reference_ref_const_42_ad3ba(
            __first.op_index(child),
            __first.op_index(child.wrapping_add(1)),
        ) as i32);
        if (*__comp).call_Reference_i32(__first.op_index(child), top) {
            break;
        }
    }
    UnalignedSlot_i32_Reference::op_assign(&mut __first.op_index(__start), top);
}

#[inline]
pub unsafe fn __sift_down_253c(__first: UnalignedSlot_isize, __comp: *mut __less, __len: i32, mut __start: i32) {
    // left-child of __start is at 2 * __start + 1
    // right-child of __start is at 2 * __start + 2
    let mut child = __start;
    if __len < 2 || __len.wrapping_sub(2) / 2 < child {
        return;
    }
    child = 2i32.wrapping_mul(child).wrapping_add(1);
    // right-child exists and is greater than left-child
    child = child.wrapping_add((*__comp).__Cr_call_Reference_Reference_Reference_ref_Reference_ref_const_42_788b8(
        __first.op_index(child),
        __first.op_index(child.wrapping_add(1)),
    ) as i32);
    // check if we are in heap-order
    if (*__comp).__Cr_call_Reference_Reference_Reference_ref_Reference_ref_const_42_788b8(
        __first.op_index(child),
        __first.op_index(__start),
    ) {
        // we are, __start is larger than its largest child
        return;
    }
    let top: isize =
        _IterOps__ClassicAlgPolicy::__iter_move_UnalignedSlot_isize_0(__first.base.op_add(__start as u32)).to_isize();
    loop {
        // we are not in heap-order, swap the parent with its largest child
        UnalignedSlot_isize_Reference::op_assign_Reference_ref(
            &mut __first.op_index(__start),
            _IterOps__ClassicAlgPolicy::__iter_move_UnalignedSlot_isize_0(__first.base.op_add(child as u32)),
        );
        __start = child;
        if __len.wrapping_sub(2) / 2 < child {
            break;
        }
        // recompute the child based off of the updated parent
        child = 2i32.wrapping_mul(child).wrapping_add(1);
        child = child.wrapping_add((*__comp).__Cr_call_Reference_Reference_Reference_ref_Reference_ref_const_42_788b8(
            __first.op_index(child),
            __first.op_index(child.wrapping_add(1)),
        ) as i32);
        if (*__comp).call_Reference_isize(__first.op_index(child), top) {
            break;
        }
    }
    UnalignedSlot_isize_Reference::op_assign(&mut __first.op_index(__start), top);
}

#[inline]
pub unsafe fn __sift_down_ea4f(__first: UnalignedSlot_i16, __comp: *mut __less, __len: i32, mut __start: i32) {
    // left-child of __start is at 2 * __start + 1
    // right-child of __start is at 2 * __start + 2
    let mut child = __start;
    if __len < 2 || __len.wrapping_sub(2) / 2 < child {
        return;
    }
    child = 2i32.wrapping_mul(child).wrapping_add(1);
    // right-child exists and is greater than left-child
    child = child.wrapping_add((*__comp).__Cr_call_Reference_Reference_Reference_ref_Reference_ref_const_42_b39f9(
        __first.op_index(child),
        __first.op_index(child.wrapping_add(1)),
    ) as i32);
    // check if we are in heap-order
    if (*__comp).__Cr_call_Reference_Reference_Reference_ref_Reference_ref_const_42_b39f9(
        __first.op_index(child),
        __first.op_index(__start),
    ) {
        // we are, __start is larger than its largest child
        return;
    }
    let top: i16 =
        _IterOps__ClassicAlgPolicy::__iter_move_UnalignedSlot_i16_0(__first.base.op_add(__start as u32)).to_i16();
    loop {
        // we are not in heap-order, swap the parent with its largest child
        UnalignedSlot_i16_Reference::op_assign_Reference_ref(
            &mut __first.op_index(__start),
            _IterOps__ClassicAlgPolicy::__iter_move_UnalignedSlot_i16_0(__first.base.op_add(child as u32)),
        );
        __start = child;
        if __len.wrapping_sub(2) / 2 < child {
            break;
        }
        // recompute the child based off of the updated parent
        child = 2i32.wrapping_mul(child).wrapping_add(1);
        child = child.wrapping_add((*__comp).__Cr_call_Reference_Reference_Reference_ref_Reference_ref_const_42_b39f9(
            __first.op_index(child),
            __first.op_index(child.wrapping_add(1)),
        ) as i32);
        if (*__comp).call_Reference_i16(__first.op_index(child), top) {
            break;
        }
    }
    UnalignedSlot_i16_Reference::op_assign(&mut __first.op_index(__start), top);
}

#[inline]
pub unsafe fn __sift_down_0d45(__first: UnalignedSlot_i8, __comp: *mut __less, __len: i32, mut __start: i32) {
    // left-child of __start is at 2 * __start + 1
    // right-child of __start is at 2 * __start + 2
    let mut child = __start;
    if __len < 2 || __len.wrapping_sub(2) / 2 < child {
        return;
    }
    child = 2i32.wrapping_mul(child).wrapping_add(1);
    // right-child exists and is greater than left-child
    child = child.wrapping_add((*__comp).__Cr_call_Reference_Reference_Reference_ref_Reference_ref_const_42_696a5(
        __first.op_index(child),
        __first.op_index(child.wrapping_add(1)),
    ) as i32);
    // check if we are in heap-order
    if (*__comp).__Cr_call_Reference_Reference_Reference_ref_Reference_ref_const_42_696a5(
        __first.op_index(child),
        __first.op_index(__start),
    ) {
        // we are, __start is larger than its largest child
        return;
    }
    let top: i8 =
        _IterOps__ClassicAlgPolicy::__iter_move_UnalignedSlot_i8_0(__first.base.op_add(__start as u32)).to_i8();
    loop {
        // we are not in heap-order, swap the parent with its largest child
        UnalignedSlot_i8_Reference::op_assign_Reference_ref(
            &mut __first.op_index(__start),
            _IterOps__ClassicAlgPolicy::__iter_move_UnalignedSlot_i8_0(__first.base.op_add(child as u32)),
        );
        __start = child;
        if __len.wrapping_sub(2) / 2 < child {
            break;
        }
        // recompute the child based off of the updated parent
        child = 2i32.wrapping_mul(child).wrapping_add(1);
        child = child.wrapping_add((*__comp).__Cr_call_Reference_Reference_Reference_ref_Reference_ref_const_42_696a5(
            __first.op_index(child),
            __first.op_index(child.wrapping_add(1)),
        ) as i32);
        if (*__comp).call_Reference_i8(__first.op_index(child), top) {
            break;
        }
    }
    UnalignedSlot_i8_Reference::op_assign(&mut __first.op_index(__start), top);
}

#[inline]
pub unsafe fn __sift_down_0093(__first: UnalignedSlot_u8, __comp: *mut __less, __len: i32, mut __start: i32) {
    // left-child of __start is at 2 * __start + 1
    // right-child of __start is at 2 * __start + 2
    let mut child = __start;
    if __len < 2 || __len.wrapping_sub(2) / 2 < child {
        return;
    }
    child = 2i32.wrapping_mul(child).wrapping_add(1);
    // right-child exists and is greater than left-child
    child = child.wrapping_add((*__comp).__Cr_call_Reference_Reference_Reference_ref_Reference_ref_const_42_0e3a8(
        __first.op_index(child),
        __first.op_index(child.wrapping_add(1)),
    ) as i32);
    // check if we are in heap-order
    if (*__comp).__Cr_call_Reference_Reference_Reference_ref_Reference_ref_const_42_0e3a8(
        __first.op_index(child),
        __first.op_index(__start),
    ) {
        // we are, __start is larger than its largest child
        return;
    }
    let top: u8 =
        _IterOps__ClassicAlgPolicy::__iter_move_UnalignedSlot_u8_0(__first.base.op_add(__start as u32)).to_u8();
    loop {
        // we are not in heap-order, swap the parent with its largest child
        UnalignedSlot_u8_Reference::op_assign_Reference_ref(
            &mut __first.op_index(__start),
            _IterOps__ClassicAlgPolicy::__iter_move_UnalignedSlot_u8_0(__first.base.op_add(child as u32)),
        );
        __start = child;
        if __len.wrapping_sub(2) / 2 < child {
            break;
        }
        // recompute the child based off of the updated parent
        child = 2i32.wrapping_mul(child).wrapping_add(1);
        child = child.wrapping_add((*__comp).__Cr_call_Reference_Reference_Reference_ref_Reference_ref_const_42_0e3a8(
            __first.op_index(child),
            __first.op_index(child.wrapping_add(1)),
        ) as i32);
        if (*__comp).call_Reference_u8(__first.op_index(child), top) {
            break;
        }
    }
    UnalignedSlot_u8_Reference::op_assign(&mut __first.op_index(__start), top);
}

#[inline]
pub unsafe fn __sift_down_c1d0(__first: UnalignedSlot_u32, __comp: *mut __less, __len: i32, mut __start: i32) {
    // left-child of __start is at 2 * __start + 1
    // right-child of __start is at 2 * __start + 2
    let mut child = __start;
    if __len < 2 || __len.wrapping_sub(2) / 2 < child {
        return;
    }
    child = 2i32.wrapping_mul(child).wrapping_add(1);
    // right-child exists and is greater than left-child
    child = child.wrapping_add((*__comp).__Cr_call_Reference_Reference_Reference_ref_Reference_ref_const_42_7fa2b(
        __first.op_index(child),
        __first.op_index(child.wrapping_add(1)),
    ) as i32);
    // check if we are in heap-order
    if (*__comp).__Cr_call_Reference_Reference_Reference_ref_Reference_ref_const_42_7fa2b(
        __first.op_index(child),
        __first.op_index(__start),
    ) {
        // we are, __start is larger than its largest child
        return;
    }
    let top: u32 =
        _IterOps__ClassicAlgPolicy::__iter_move_UnalignedSlot_u32_0(__first.base.op_add(__start as u32)).to_u32();
    loop {
        // we are not in heap-order, swap the parent with its largest child
        UnalignedSlot_u32_Reference::op_assign_Reference_ref(
            &mut __first.op_index(__start),
            _IterOps__ClassicAlgPolicy::__iter_move_UnalignedSlot_u32_0(__first.base.op_add(child as u32)),
        );
        __start = child;
        if __len.wrapping_sub(2) / 2 < child {
            break;
        }
        // recompute the child based off of the updated parent
        child = 2i32.wrapping_mul(child).wrapping_add(1);
        child = child.wrapping_add((*__comp).__Cr_call_Reference_Reference_Reference_ref_Reference_ref_const_42_7fa2b(
            __first.op_index(child),
            __first.op_index(child.wrapping_add(1)),
        ) as i32);
        if (*__comp).call_Reference_u32(__first.op_index(child), top) {
            break;
        }
    }
    UnalignedSlot_u32_Reference::op_assign(&mut __first.op_index(__start), top);
}

#[inline]
pub unsafe fn __sift_down_5eef(__first: UnalignedSlot_usize, __comp: *mut __less, __len: i32, mut __start: i32) {
    // left-child of __start is at 2 * __start + 1
    // right-child of __start is at 2 * __start + 2
    let mut child = __start;
    if __len < 2 || __len.wrapping_sub(2) / 2 < child {
        return;
    }
    child = 2i32.wrapping_mul(child).wrapping_add(1);
    // right-child exists and is greater than left-child
    child = child.wrapping_add((*__comp).__Cr_call_Reference_Reference_Reference_ref_Reference_ref_const_42_6b627(
        __first.op_index(child),
        __first.op_index(child.wrapping_add(1)),
    ) as i32);
    // check if we are in heap-order
    if (*__comp).__Cr_call_Reference_Reference_Reference_ref_Reference_ref_const_42_6b627(
        __first.op_index(child),
        __first.op_index(__start),
    ) {
        // we are, __start is larger than its largest child
        return;
    }
    let top: usize =
        _IterOps__ClassicAlgPolicy::__iter_move_UnalignedSlot_usize_0(__first.base.op_add(__start as u32)).to_usize();
    loop {
        // we are not in heap-order, swap the parent with its largest child
        UnalignedSlot_usize_Reference::op_assign_Reference_ref(
            &mut __first.op_index(__start),
            _IterOps__ClassicAlgPolicy::__iter_move_UnalignedSlot_usize_0(__first.base.op_add(child as u32)),
        );
        __start = child;
        if __len.wrapping_sub(2) / 2 < child {
            break;
        }
        // recompute the child based off of the updated parent
        child = 2i32.wrapping_mul(child).wrapping_add(1);
        child = child.wrapping_add((*__comp).__Cr_call_Reference_Reference_Reference_ref_Reference_ref_const_42_6b627(
            __first.op_index(child),
            __first.op_index(child.wrapping_add(1)),
        ) as i32);
        if (*__comp).call_Reference_usize(__first.op_index(child), top) {
            break;
        }
    }
    UnalignedSlot_usize_Reference::op_assign(&mut __first.op_index(__start), top);
}

#[inline]
pub unsafe fn __sift_down_ecb5(__first: UnalignedSlot_u16, __comp: *mut __less, __len: i32, mut __start: i32) {
    // left-child of __start is at 2 * __start + 1
    // right-child of __start is at 2 * __start + 2
    let mut child = __start;
    if __len < 2 || __len.wrapping_sub(2) / 2 < child {
        return;
    }
    child = 2i32.wrapping_mul(child).wrapping_add(1);
    // right-child exists and is greater than left-child
    child = child.wrapping_add((*__comp).__Cr_call_Reference_Reference_Reference_ref_Reference_ref_const_42_548d6(
        __first.op_index(child),
        __first.op_index(child.wrapping_add(1)),
    ) as i32);
    // check if we are in heap-order
    if (*__comp).__Cr_call_Reference_Reference_Reference_ref_Reference_ref_const_42_548d6(
        __first.op_index(child),
        __first.op_index(__start),
    ) {
        // we are, __start is larger than its largest child
        return;
    }
    let top: u16 =
        _IterOps__ClassicAlgPolicy::__iter_move_UnalignedSlot_u16_0(__first.base.op_add(__start as u32)).to_u16();
    loop {
        // we are not in heap-order, swap the parent with its largest child
        UnalignedSlot_u16_Reference::op_assign_Reference_ref(
            &mut __first.op_index(__start),
            _IterOps__ClassicAlgPolicy::__iter_move_UnalignedSlot_u16_0(__first.base.op_add(child as u32)),
        );
        __start = child;
        if __len.wrapping_sub(2) / 2 < child {
            break;
        }
        // recompute the child based off of the updated parent
        child = 2i32.wrapping_mul(child).wrapping_add(1);
        child = child.wrapping_add((*__comp).__Cr_call_Reference_Reference_Reference_ref_Reference_ref_const_42_548d6(
            __first.op_index(child),
            __first.op_index(child.wrapping_add(1)),
        ) as i32);
        if (*__comp).call_Reference_u16(__first.op_index(child), top) {
            break;
        }
    }
    UnalignedSlot_u16_Reference::op_assign(&mut __first.op_index(__start), top);
}

#[inline]
pub unsafe fn __sift_down_6037(
    __first: AtomicSlot,
    __comp: *mut EnumIndexComparator_GlobalDictionary,
    __len: i32,
    mut __start: i32,
) {
    // left-child of __start is at 2 * __start + 1
    // right-child of __start is at 2 * __start + 2
    let mut child = __start;
    if __len < 2 || __len.wrapping_sub(2) / 2 < child {
        return;
    }
    child = 2i32.wrapping_mul(child).wrapping_add(1);
    // right-child exists and is greater than left-child
    child = child.wrapping_add(EnumIndexComparator_GlobalDictionary::call(
        __comp,
        __first.op_index(child).to_u32(),
        __first.op_index(child.wrapping_add(1)).to_u32(),
    ) as i32);
    // check if we are in heap-order
    if EnumIndexComparator_GlobalDictionary::call(
        __comp,
        __first.op_index(child).to_u32(),
        __first.op_index(__start).to_u32(),
    ) {
        // we are, __start is larger than its largest child
        return;
    }
    let top: u32 = _IterOps__ClassicAlgPolicy::__iter_move_AtomicSlot_0(__first.base.op_add(__start as u32)).to_u32();
    loop {
        // we are not in heap-order, swap the parent with its largest child
        AtomicSlot_Reference::op_assign_Reference_ref(
            &mut __first.op_index(__start),
            _IterOps__ClassicAlgPolicy::__iter_move_AtomicSlot_0(__first.base.op_add(child as u32)),
        );
        __start = child;
        if __len.wrapping_sub(2) / 2 < child {
            break;
        }
        // recompute the child based off of the updated parent
        child = 2i32.wrapping_mul(child).wrapping_add(1);
        child = child.wrapping_add(EnumIndexComparator_GlobalDictionary::call(
            __comp,
            __first.op_index(child).to_u32(),
            __first.op_index(child.wrapping_add(1)).to_u32(),
        ) as i32);
        if EnumIndexComparator_GlobalDictionary::call(__comp, __first.op_index(child).to_u32(), top) {
            break;
        }
    }
    AtomicSlot_Reference::op_assign(&mut __first.op_index(__start), top);
}

#[inline]
pub unsafe fn __sift_down_f0fa(
    __first: AtomicSlot,
    __comp: *mut EnumIndexComparator_NameDictionary,
    __len: i32,
    mut __start: i32,
) {
    // left-child of __start is at 2 * __start + 1
    // right-child of __start is at 2 * __start + 2
    let mut child = __start;
    if __len < 2 || __len.wrapping_sub(2) / 2 < child {
        return;
    }
    child = 2i32.wrapping_mul(child).wrapping_add(1);
    // right-child exists and is greater than left-child
    child = child.wrapping_add(EnumIndexComparator_NameDictionary::call(
        __comp,
        __first.op_index(child).to_u32(),
        __first.op_index(child.wrapping_add(1)).to_u32(),
    ) as i32);
    // check if we are in heap-order
    if EnumIndexComparator_NameDictionary::call(
        __comp,
        __first.op_index(child).to_u32(),
        __first.op_index(__start).to_u32(),
    ) {
        // we are, __start is larger than its largest child
        return;
    }
    let top: u32 = _IterOps__ClassicAlgPolicy::__iter_move_AtomicSlot_0(__first.base.op_add(__start as u32)).to_u32();
    loop {
        // we are not in heap-order, swap the parent with its largest child
        AtomicSlot_Reference::op_assign_Reference_ref(
            &mut __first.op_index(__start),
            _IterOps__ClassicAlgPolicy::__iter_move_AtomicSlot_0(__first.base.op_add(child as u32)),
        );
        __start = child;
        if __len.wrapping_sub(2) / 2 < child {
            break;
        }
        // recompute the child based off of the updated parent
        child = 2i32.wrapping_mul(child).wrapping_add(1);
        child = child.wrapping_add(EnumIndexComparator_NameDictionary::call(
            __comp,
            __first.op_index(child).to_u32(),
            __first.op_index(child.wrapping_add(1)).to_u32(),
        ) as i32);
        if EnumIndexComparator_NameDictionary::call(__comp, __first.op_index(child).to_u32(), top) {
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
    if __len < 2 || __len.wrapping_sub(2) / 2 < child {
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
    let mut top = rt::room!(LoopInfo);
    LoopInfo::ctor(&raw mut top, _IterOps__RangeAlgPolicy::__iter_move.call_LoopInfo_ptr(__first.offset(__start)));
    loop {
        // we are not in heap-order, swap the parent with its largest child
        LoopInfo::op_assign(
            __first.offset(__start),
            _IterOps__RangeAlgPolicy::__iter_move.call_LoopInfo_ptr(__first.offset(child)),
        );
        __start = child;
        if __len.wrapping_sub(2) / 2 < child {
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
        if _ProjectedPred_less_member::call_LoopInfo_ref_LoopInfo_ref(__comp, __first.offset(child), &raw mut top) {
            break;
        }
    }
    LoopInfo::op_assign(__first.offset(__start), &raw mut top);
}

#[inline]
pub unsafe fn __sift_down__RangeAlgPolicy_39ed(
    __first: *mut i32,
    __comp: *mut greater_i32,
    __len: isize,
    mut __start: isize,
) {
    // left-child of __start is at 2 * __start + 1
    // right-child of __start is at 2 * __start + 2
    let mut child = __start;
    if __len < 2 || __len.wrapping_sub(2) / 2 < child {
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
    let top = *_IterOps__RangeAlgPolicy::__iter_move.call_i32_ptr(__first.offset(__start));
    loop {
        // we are not in heap-order, swap the parent with its largest child
        *__first.offset(__start) = *_IterOps__RangeAlgPolicy::__iter_move.call_i32_ptr(__first.offset(child));
        __start = child;
        if __len.wrapping_sub(2) / 2 < child {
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
        if (*__comp).call(*__first.offset(child), top) {
            break;
        }
    }
    *__first.offset(__start) = top;
}

#[inline]
pub unsafe fn __sift_down__RangeAlgPolicy_b8c1(
    __first: *mut i32,
    __comp: *mut greater_i32,
    __len: isize,
    mut __start: isize,
) {
    // left-child of __start is at 2 * __start + 1
    // right-child of __start is at 2 * __start + 2
    let mut child = __start;
    if __len < 2 || __len.wrapping_sub(2) / 2 < child {
        return;
    }
    child = 2isize.wrapping_mul(child).wrapping_add(1);
    // right-child exists and is greater than left-child
    child = child.wrapping_add((*__comp).call(*__first.offset(child), *__first.offset(child.wrapping_add(1))) as isize);
    // check if we are in heap-order
    if (*__comp).call(*__first.offset(child), *__first.offset(__start)) {
        // we are, __start is larger than its largest child
        return;
    }
    let top = *_IterOps__RangeAlgPolicy::__iter_move.call_i32_ptr(__first.offset(__start));
    loop {
        // we are not in heap-order, swap the parent with its largest child
        *__first.offset(__start) = *_IterOps__RangeAlgPolicy::__iter_move.call_i32_ptr(__first.offset(child));
        __start = child;
        if __len.wrapping_sub(2) / 2 < child {
            break;
        }
        // recompute the child based off of the updated parent
        child = 2isize.wrapping_mul(child).wrapping_add(1);
        child =
            child.wrapping_add((*__comp).call(*__first.offset(child), *__first.offset(child.wrapping_add(1))) as isize);
        if (*__comp).call(*__first.offset(child), top) {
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
        *hole = *_IterOps__ClassicAlgPolicy::__Cr___iter_move_Entry_ptr_ref_0_Entry_ptr_ref_117_718d7(child_i);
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
        __deque_iterator_31f5::op_add_assign(&raw mut child_i, child.wrapping_add(1));
        child = 2isize.wrapping_mul(child).wrapping_add(1);
        if child.wrapping_add(1) < __len
            && OptimizingCompileOutputQueue_InstallGeneratedBuiltins_Lambda::call(
                __comp,
                *child_i.op_deref(),
                *child_i.op_add(1).op_deref(),
            )
        {
            // right-child exists and is greater than left-child
            __deque_iterator_31f5::op_inc(&raw mut child_i);
            child = child.wrapping_add(1);
        }
        // swap __hole with its largest child
        *hole.op_deref() = *_IterOps__ClassicAlgPolicy::__iter_move_4577(child_i);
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
        __deque_iterator_933d::op_add_assign(&raw mut child_i, child.wrapping_add(1));
        child = 2isize.wrapping_mul(child).wrapping_add(1);
        if child.wrapping_add(1) < __len
            && CodeGenerator_AssembleCode_Lambda::call(__comp, *child_i.op_deref(), *child_i.op_add(1).op_deref())
        {
            // right-child exists and is greater than left-child
            __deque_iterator_933d::op_inc(&raw mut child_i);
            child = child.wrapping_add(1);
        }
        // swap __hole with its largest child
        *hole.op_deref() = *_IterOps__ClassicAlgPolicy::__iter_move_ca20(child_i);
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
        *hole = *_IterOps__ClassicAlgPolicy::__iter_move_430c(child_i);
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
        *hole = *_IterOps__ClassicAlgPolicy::__iter_move_i32_ptr_ref_0(child_i);
        hole = child_i;
        // if __hole is now a leaf, we're done
        if child > __len.wrapping_sub(2) / 2 {
            return hole;
        }
    }
}

#[inline]
pub unsafe fn __floyd_sift_down_831a(
    __first: *mut pair_usize_u32,
    __comp: *mut op_shl_Lambda_307,
    __len: isize,
) -> *mut pair_usize_u32 {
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
        pair_usize_u32::op_assign(hole, _IterOps__ClassicAlgPolicy::__iter_move_pair_usize_u32_ptr_ref_0(child_i));
        hole = child_i;
        // if __hole is now a leaf, we're done
        if child > __len.wrapping_sub(2) / 2 {
            return hole;
        }
    }
}

#[inline]
pub unsafe fn __floyd_sift_down_a356(
    __first: *mut pair_const_void_ptr_const_void_ptr,
    __comp: *mut TracedHandles_GetNodeBounds_Lambda,
    __len: isize,
) -> *mut pair_const_void_ptr_const_void_ptr {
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
        pair_const_void_ptr_const_void_ptr::op_assign(hole, _IterOps__ClassicAlgPolicy::__iter_move_5fd2(child_i));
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
        *hole = *_IterOps__ClassicAlgPolicy::__iter_move_BasePage_ptr_ptr_ref_0(child_i);
        hole = child_i;
        // if __hole is now a leaf, we're done
        if child > __len.wrapping_sub(2) / 2 {
            return hole;
        }
    }
}

#[inline]
pub unsafe fn __floyd_sift_down_d2df(
    __first: *mut pair_usize_NormalPage_ptr,
    __comp: *mut MarkCompactCollector_CollectEvacuationCandidates_Lambda,
    __len: isize,
) -> *mut pair_usize_NormalPage_ptr {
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
        pair_usize_NormalPage_ptr::op_assign(hole, _IterOps__ClassicAlgPolicy::__iter_move_1811(child_i));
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
        *hole = *_IterOps__ClassicAlgPolicy::__iter_move_ObjectData_ptr_ref_0(child_i);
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
        *hole = *_IterOps__ClassicAlgPolicy::__iter_move_ControlNode_ptr_ptr_ref_0(child_i);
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
        SlotBase_AtomicSlot_u32_4::op_add_assign(&raw mut child_i.base, child.wrapping_add(1) as u32);
        child = 2i32.wrapping_mul(child).wrapping_add(1);
        if child.wrapping_add(1) < __len
            && SortIndices_Lambda::call(__comp, child_i.op_deref().to_u32(), child_i.base.op_add(1).op_deref().to_u32())
        {
            // right-child exists and is greater than left-child
            SlotBase_AtomicSlot_u32_4::op_inc(&raw mut child_i.base);
            child = child.wrapping_add(1);
        }
        // swap __hole with its largest child
        AtomicSlot_Reference::op_assign_Reference_ref(
            &mut hole.op_deref(),
            _IterOps__ClassicAlgPolicy::__iter_move_AtomicSlot_ref_0(child_i),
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
    __first: *mut Handle_String_,
    __comp: *mut Module_GetModuleNamespace_Lambda,
    __len: isize,
) -> *mut Handle_String_ {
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
        *hole = *_IterOps__ClassicAlgPolicy::__iter_move_Handle_String__ptr_ref_0(child_i);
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
        *hole = *_IterOps__ClassicAlgPolicy::__iter_move_Variable_ptr_ptr_ref_0(child_i);
        hole = child_i;
        // if __hole is now a leaf, we're done
        if child > __len.wrapping_sub(2) / 2 {
            return hole;
        }
    }
}

#[inline]
pub unsafe fn __floyd_sift_down_77d0(
    __first: __wrap_iter_u32_ptr,
    __comp: *mut Serializer_OptimizeBackReferences_Lambda,
    __len: isize,
) -> __wrap_iter_u32_ptr {
    let mut hole = __first;
    let mut child_i = __first;
    let mut child: isize = 0;
    loop {
        __wrap_iter_u32_ptr::op_add_assign(&raw mut child_i, child.wrapping_add(1));
        child = 2isize.wrapping_mul(child).wrapping_add(1);
        if child.wrapping_add(1) < __len
            && Serializer_OptimizeBackReferences_Lambda::call(
                __comp,
                *child_i.op_deref(),
                *child_i.op_add(1).op_deref(),
            )
        {
            // right-child exists and is greater than left-child
            __wrap_iter_u32_ptr::op_inc(&raw mut child_i);
            child = child.wrapping_add(1);
        }
        // swap __hole with its largest child
        *hole.op_deref() = *_IterOps__ClassicAlgPolicy::__iter_move___wrap_iter_u32_ptr_ref_0(child_i);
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
        *hole = *_IterOps__ClassicAlgPolicy::__iter_move_Cluster_ptr_ptr_ref_0(child_i);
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
        *hole = *_IterOps__ClassicAlgPolicy::__iter_move_BuiltinDensitySlot_ptr_ref_0(child_i);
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
        *hole = *_IterOps__ClassicAlgPolicy::__iter_move_Slot_ptr_ref_0(child_i);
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
        unique_ptr_WasmCode::op_assign(
            hole,
            _IterOps__ClassicAlgPolicy::__iter_move_unique_ptr_WasmCode_ptr_ref_0(child_i),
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
        *hole = *_IterOps__ClassicAlgPolicy::__iter_move_u32_ptr_ref_0(child_i);
        hole = child_i;
        // if __hole is now a leaf, we're done
        if child > __len.wrapping_sub(2) / 2 {
            return hole;
        }
    }
}

#[inline]
pub unsafe fn __floyd_sift_down_d628(
    __first: *mut *mut WasmCode,
    __comp: *mut WasmWrapperCache_StackEntryWrapperCacheKey_Free_Lambda,
    __len: isize,
) -> *mut *mut WasmCode {
    let mut hole = __first;
    let mut child_i = __first;
    let mut child: isize = 0;
    loop {
        child_i = child_i.offset(child.wrapping_add(1));
        child = 2isize.wrapping_mul(child).wrapping_add(1);
        if child.wrapping_add(1) < __len
            && WasmWrapperCache_StackEntryWrapperCacheKey_Free_Lambda::call(__comp, *child_i, *child_i.add(1))
        {
            // right-child exists and is greater than left-child
            child_i = child_i.add(1);
            child = child.wrapping_add(1);
        }
        // swap __hole with its largest child
        *hole = *_IterOps__ClassicAlgPolicy::__iter_move_WasmCode_ptr_ptr_ref_0(child_i);
        hole = child_i;
        // if __hole is now a leaf, we're done
        if child > __len.wrapping_sub(2) / 2 {
            return hole;
        }
    }
}

#[inline]
pub unsafe fn __floyd_sift_down_67e1(
    __first: *mut *mut WasmCode,
    __comp: *mut WasmWrapperCache_ImportWrapperCacheKey_Free_Lambda,
    __len: isize,
) -> *mut *mut WasmCode {
    let mut hole = __first;
    let mut child_i = __first;
    let mut child: isize = 0;
    loop {
        child_i = child_i.offset(child.wrapping_add(1));
        child = 2isize.wrapping_mul(child).wrapping_add(1);
        if child.wrapping_add(1) < __len
            && WasmWrapperCache_ImportWrapperCacheKey_Free_Lambda::call(__comp, *child_i, *child_i.add(1))
        {
            // right-child exists and is greater than left-child
            child_i = child_i.add(1);
            child = child.wrapping_add(1);
        }
        // swap __hole with its largest child
        *hole = *_IterOps__ClassicAlgPolicy::__iter_move_WasmCode_ptr_ptr_ref_0(child_i);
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
        BreakLocation::op_assign(hole, _IterOps__ClassicAlgPolicy::__iter_move_BreakLocation_ptr_ref_0(child_i));
        hole = child_i;
        // if __hole is now a leaf, we're done
        if child > __len.wrapping_sub(2) / 2 {
            return hole;
        }
    }
}

#[inline]
pub unsafe fn __floyd_sift_down_f82e(
    __first: *mut CoverageBlock,
    __comp: *mut Option<unsafe fn(*const CoverageBlock, *const CoverageBlock) -> bool>,
    __len: isize,
) -> *mut CoverageBlock {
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
        *hole = *_IterOps__ClassicAlgPolicy::__iter_move_CoverageBlock_ptr_ref_0(child_i);
        hole = child_i;
        // if __hole is now a leaf, we're done
        if child > __len.wrapping_sub(2) / 2 {
            return hole;
        }
    }
}

#[inline]
pub unsafe fn __floyd_sift_down_2f89(
    __first: *mut *mut NormalPage,
    __comp: *mut Option<unsafe fn(*const NormalPage, *const NormalPage) -> bool>,
    __len: isize,
) -> *mut *mut NormalPage {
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
        *hole = *_IterOps__ClassicAlgPolicy::__iter_move_NormalPage_ptr_ptr_ref_0(child_i);
        hole = child_i;
        // if __hole is now a leaf, we're done
        if child > __len.wrapping_sub(2) / 2 {
            return hole;
        }
    }
}

#[inline]
pub unsafe fn __floyd_sift_down_1faf(
    __first: *mut NumberFormatSpan,
    __comp: *mut Option<unsafe fn(*const NumberFormatSpan, *const NumberFormatSpan) -> bool>,
    __len: isize,
) -> *mut NumberFormatSpan {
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
        *hole = *_IterOps__ClassicAlgPolicy::__iter_move_NumberFormatSpan_ptr_ref_0(child_i);
        hole = child_i;
        // if __hole is now a leaf, we're done
        if child > __len.wrapping_sub(2) / 2 {
            return hole;
        }
    }
}

#[inline]
pub unsafe fn __floyd_sift_down_dc91(
    __first: *mut *mut MoveOperands,
    __comp: *mut Option<unsafe fn(*const MoveOperands, *const MoveOperands) -> bool>,
    __len: isize,
) -> *mut *mut MoveOperands {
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
        *hole = *_IterOps__ClassicAlgPolicy::__iter_move_MoveOperands_ptr_ptr_ref_0(child_i);
        hole = child_i;
        // if __hole is now a leaf, we're done
        if child > __len.wrapping_sub(2) / 2 {
            return hole;
        }
    }
}

#[inline]
pub unsafe fn __Cr___floyd_sift_down__ClassicAlgPolicy_fn_ref_f64_ptr_f64_ptr_fn_ref_isize_84_f8f77(
    __first: *mut f64,
    __comp: *mut Option<unsafe fn(f64, f64) -> bool>,
    __len: isize,
) -> *mut f64 {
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
        *hole = *_IterOps__ClassicAlgPolicy::__iter_move_f64_ptr_ref_0(child_i);
        hole = child_i;
        // if __hole is now a leaf, we're done
        if child > __len.wrapping_sub(2) / 2 {
            return hole;
        }
    }
}

#[inline]
pub unsafe fn __floyd_sift_down_00fe(
    __first: UnalignedSlot_f64,
    __comp: *mut Option<unsafe fn(f64, f64) -> bool>,
    __len: i32,
) -> UnalignedSlot_f64 {
    let mut hole = __first;
    let mut child_i = __first;
    let mut child: i32 = 0;
    loop {
        SlotBase_UnalignedSlot_f64_f64_1::op_add_assign(&raw mut child_i.base, child.wrapping_add(1) as u32);
        child = 2i32.wrapping_mul(child).wrapping_add(1);
        if child.wrapping_add(1) < __len
            && rt::known(*__comp)(child_i.op_deref().to_f64(), child_i.base.op_add(1).op_deref().to_f64())
        {
            // right-child exists and is greater than left-child
            SlotBase_UnalignedSlot_f64_f64_1::op_inc(&raw mut child_i.base);
            child = child.wrapping_add(1);
        }
        // swap __hole with its largest child
        UnalignedSlot_f64_Reference::op_assign_Reference_ref(
            &mut hole.op_deref(),
            _IterOps__ClassicAlgPolicy::__iter_move_UnalignedSlot_f64_ref_0(child_i),
        );
        hole = child_i;
        // if __hole is now a leaf, we're done
        if child > __len.wrapping_sub(2) / 2 {
            return hole;
        }
    }
}

#[inline]
pub unsafe fn __Cr___floyd_sift_down__ClassicAlgPolicy_fn_ref_f32_ptr_f32_ptr_fn_ref_isize_84_3bf4e(
    __first: *mut f32,
    __comp: *mut Option<unsafe fn(f32, f32) -> bool>,
    __len: isize,
) -> *mut f32 {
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
        *hole = *_IterOps__ClassicAlgPolicy::__iter_move_f32_ptr_ref_0(child_i);
        hole = child_i;
        // if __hole is now a leaf, we're done
        if child > __len.wrapping_sub(2) / 2 {
            return hole;
        }
    }
}

#[inline]
pub unsafe fn __floyd_sift_down_bd3a(
    __first: UnalignedSlot_f32,
    __comp: *mut Option<unsafe fn(f32, f32) -> bool>,
    __len: i32,
) -> UnalignedSlot_f32 {
    let mut hole = __first;
    let mut child_i = __first;
    let mut child: i32 = 0;
    loop {
        SlotBase_UnalignedSlot_f32_f32_1::op_add_assign(&raw mut child_i.base, child.wrapping_add(1) as u32);
        child = 2i32.wrapping_mul(child).wrapping_add(1);
        if child.wrapping_add(1) < __len
            && rt::known(*__comp)(child_i.op_deref().to_f32(), child_i.base.op_add(1).op_deref().to_f32())
        {
            // right-child exists and is greater than left-child
            SlotBase_UnalignedSlot_f32_f32_1::op_inc(&raw mut child_i.base);
            child = child.wrapping_add(1);
        }
        // swap __hole with its largest child
        UnalignedSlot_f32_Reference::op_assign_Reference_ref(
            &mut hole.op_deref(),
            _IterOps__ClassicAlgPolicy::__iter_move_UnalignedSlot_f32_ref_0(child_i),
        );
        hole = child_i;
        // if __hole is now a leaf, we're done
        if child > __len.wrapping_sub(2) / 2 {
            return hole;
        }
    }
}

#[inline]
pub unsafe fn __Cr___floyd_sift_down__ClassicAlgPolicy_fn_ref_i32_ptr_i32_ptr_fn_ref_isize_84_b5f3b(
    __first: *mut i32,
    __comp: *mut Option<unsafe fn(i32, i32) -> bool>,
    __len: isize,
) -> *mut i32 {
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
        *hole = *_IterOps__ClassicAlgPolicy::__iter_move_i32_ptr_ref_0(child_i);
        hole = child_i;
        // if __hole is now a leaf, we're done
        if child > __len.wrapping_sub(2) / 2 {
            return hole;
        }
    }
}

#[inline]
pub unsafe fn __floyd_sift_down_cebb(
    __first: UnalignedSlot_i32,
    __comp: *mut Option<unsafe fn(i32, i32) -> bool>,
    __len: i32,
) -> UnalignedSlot_i32 {
    let mut hole = __first;
    let mut child_i = __first;
    let mut child: i32 = 0;
    loop {
        SlotBase_UnalignedSlot_i32_i32_1::op_add_assign(&raw mut child_i.base, child.wrapping_add(1) as u32);
        child = 2i32.wrapping_mul(child).wrapping_add(1);
        if child.wrapping_add(1) < __len
            && rt::known(*__comp)(child_i.op_deref().to_i32(), child_i.base.op_add(1).op_deref().to_i32())
        {
            // right-child exists and is greater than left-child
            SlotBase_UnalignedSlot_i32_i32_1::op_inc(&raw mut child_i.base);
            child = child.wrapping_add(1);
        }
        // swap __hole with its largest child
        UnalignedSlot_i32_Reference::op_assign_Reference_ref(
            &mut hole.op_deref(),
            _IterOps__ClassicAlgPolicy::__iter_move_UnalignedSlot_i32_ref_0(child_i),
        );
        hole = child_i;
        // if __hole is now a leaf, we're done
        if child > __len.wrapping_sub(2) / 2 {
            return hole;
        }
    }
}

#[inline]
pub unsafe fn __floyd_sift_down_7f6f(
    __first: *mut isize,
    __comp: *mut Option<unsafe fn(isize, isize) -> bool>,
    __len: isize,
) -> *mut isize {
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
        *hole = *_IterOps__ClassicAlgPolicy::__iter_move_isize_ptr_ref_0(child_i);
        hole = child_i;
        // if __hole is now a leaf, we're done
        if child > __len.wrapping_sub(2) / 2 {
            return hole;
        }
    }
}

#[inline]
pub unsafe fn __floyd_sift_down_3599(
    __first: UnalignedSlot_isize,
    __comp: *mut Option<unsafe fn(isize, isize) -> bool>,
    __len: i32,
) -> UnalignedSlot_isize {
    let mut hole = __first;
    let mut child_i = __first;
    let mut child: i32 = 0;
    loop {
        SlotBase_UnalignedSlot_isize_isize_1::op_add_assign(&raw mut child_i.base, child.wrapping_add(1) as u32);
        child = 2i32.wrapping_mul(child).wrapping_add(1);
        if child.wrapping_add(1) < __len
            && rt::known(*__comp)(child_i.op_deref().to_isize(), child_i.base.op_add(1).op_deref().to_isize())
        {
            // right-child exists and is greater than left-child
            SlotBase_UnalignedSlot_isize_isize_1::op_inc(&raw mut child_i.base);
            child = child.wrapping_add(1);
        }
        // swap __hole with its largest child
        UnalignedSlot_isize_Reference::op_assign_Reference_ref(
            &mut hole.op_deref(),
            _IterOps__ClassicAlgPolicy::__iter_move_UnalignedSlot_isize_ref_0(child_i),
        );
        hole = child_i;
        // if __hole is now a leaf, we're done
        if child > __len.wrapping_sub(2) / 2 {
            return hole;
        }
    }
}

#[inline]
pub unsafe fn __Cr___floyd_sift_down__ClassicAlgPolicy_fn_ref_i16_ptr_i16_ptr_fn_ref_isize_84_0af1d(
    __first: *mut i16,
    __comp: *mut Option<unsafe fn(i16, i16) -> bool>,
    __len: isize,
) -> *mut i16 {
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
        *hole = *_IterOps__ClassicAlgPolicy::__iter_move_i16_ptr_ref_0(child_i);
        hole = child_i;
        // if __hole is now a leaf, we're done
        if child > __len.wrapping_sub(2) / 2 {
            return hole;
        }
    }
}

#[inline]
pub unsafe fn __floyd_sift_down_d87a(
    __first: UnalignedSlot_i16,
    __comp: *mut Option<unsafe fn(i16, i16) -> bool>,
    __len: i32,
) -> UnalignedSlot_i16 {
    let mut hole = __first;
    let mut child_i = __first;
    let mut child: i32 = 0;
    loop {
        SlotBase_UnalignedSlot_i16_i16_1::op_add_assign(&raw mut child_i.base, child.wrapping_add(1) as u32);
        child = 2i32.wrapping_mul(child).wrapping_add(1);
        if child.wrapping_add(1) < __len
            && rt::known(*__comp)(child_i.op_deref().to_i16(), child_i.base.op_add(1).op_deref().to_i16())
        {
            // right-child exists and is greater than left-child
            SlotBase_UnalignedSlot_i16_i16_1::op_inc(&raw mut child_i.base);
            child = child.wrapping_add(1);
        }
        // swap __hole with its largest child
        UnalignedSlot_i16_Reference::op_assign_Reference_ref(
            &mut hole.op_deref(),
            _IterOps__ClassicAlgPolicy::__iter_move_UnalignedSlot_i16_ref_0(child_i),
        );
        hole = child_i;
        // if __hole is now a leaf, we're done
        if child > __len.wrapping_sub(2) / 2 {
            return hole;
        }
    }
}

#[inline]
pub unsafe fn __Cr___floyd_sift_down__ClassicAlgPolicy_fn_ref_i8_ptr_i8_ptr_fn_ref_isize_84_29937(
    __first: *mut i8,
    __comp: *mut Option<unsafe fn(i8, i8) -> bool>,
    __len: isize,
) -> *mut i8 {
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
        *hole = *_IterOps__ClassicAlgPolicy::__Cr___iter_move_i8_ptr_ref_0_i8_ptr_ref_117_f0017(child_i);
        hole = child_i;
        // if __hole is now a leaf, we're done
        if child > __len.wrapping_sub(2) / 2 {
            return hole;
        }
    }
}

#[inline]
pub unsafe fn __floyd_sift_down_8bfa(
    __first: UnalignedSlot_i8,
    __comp: *mut Option<unsafe fn(i8, i8) -> bool>,
    __len: i32,
) -> UnalignedSlot_i8 {
    let mut hole = __first;
    let mut child_i = __first;
    let mut child: i32 = 0;
    loop {
        SlotBase_UnalignedSlot_i8_i8_1::op_add_assign(&raw mut child_i.base, child.wrapping_add(1) as u32);
        child = 2i32.wrapping_mul(child).wrapping_add(1);
        if child.wrapping_add(1) < __len
            && rt::known(*__comp)(child_i.op_deref().to_i8(), child_i.base.op_add(1).op_deref().to_i8())
        {
            // right-child exists and is greater than left-child
            SlotBase_UnalignedSlot_i8_i8_1::op_inc(&raw mut child_i.base);
            child = child.wrapping_add(1);
        }
        // swap __hole with its largest child
        UnalignedSlot_i8_Reference::op_assign_Reference_ref(
            &mut hole.op_deref(),
            _IterOps__ClassicAlgPolicy::__iter_move_UnalignedSlot_i8_ref_0(child_i),
        );
        hole = child_i;
        // if __hole is now a leaf, we're done
        if child > __len.wrapping_sub(2) / 2 {
            return hole;
        }
    }
}

#[inline]
pub unsafe fn __Cr___floyd_sift_down__ClassicAlgPolicy_fn_ref_u8_ptr_u8_ptr_fn_ref_isize_84_5b97a(
    __first: *mut u8,
    __comp: *mut Option<unsafe fn(u8, u8) -> bool>,
    __len: isize,
) -> *mut u8 {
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
        *hole = *_IterOps__ClassicAlgPolicy::__iter_move_u8_ptr_ref_0(child_i);
        hole = child_i;
        // if __hole is now a leaf, we're done
        if child > __len.wrapping_sub(2) / 2 {
            return hole;
        }
    }
}

#[inline]
pub unsafe fn __floyd_sift_down_ce3f(
    __first: UnalignedSlot_u8,
    __comp: *mut Option<unsafe fn(u8, u8) -> bool>,
    __len: i32,
) -> UnalignedSlot_u8 {
    let mut hole = __first;
    let mut child_i = __first;
    let mut child: i32 = 0;
    loop {
        SlotBase_UnalignedSlot_u8_u8_1::op_add_assign(&raw mut child_i.base, child.wrapping_add(1) as u32);
        child = 2i32.wrapping_mul(child).wrapping_add(1);
        if child.wrapping_add(1) < __len
            && rt::known(*__comp)(child_i.op_deref().to_u8(), child_i.base.op_add(1).op_deref().to_u8())
        {
            // right-child exists and is greater than left-child
            SlotBase_UnalignedSlot_u8_u8_1::op_inc(&raw mut child_i.base);
            child = child.wrapping_add(1);
        }
        // swap __hole with its largest child
        UnalignedSlot_u8_Reference::op_assign_Reference_ref(
            &mut hole.op_deref(),
            _IterOps__ClassicAlgPolicy::__iter_move_UnalignedSlot_u8_ref_0(child_i),
        );
        hole = child_i;
        // if __hole is now a leaf, we're done
        if child > __len.wrapping_sub(2) / 2 {
            return hole;
        }
    }
}

#[inline]
pub unsafe fn __Cr___floyd_sift_down__ClassicAlgPolicy_fn_ref_u32_ptr_u32_ptr_fn_ref_isize_84_7284a(
    __first: *mut u32,
    __comp: *mut Option<unsafe fn(u32, u32) -> bool>,
    __len: isize,
) -> *mut u32 {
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
        *hole = *_IterOps__ClassicAlgPolicy::__iter_move_u32_ptr_ref_0(child_i);
        hole = child_i;
        // if __hole is now a leaf, we're done
        if child > __len.wrapping_sub(2) / 2 {
            return hole;
        }
    }
}

#[inline]
pub unsafe fn __floyd_sift_down_04dd(
    __first: UnalignedSlot_u32,
    __comp: *mut Option<unsafe fn(u32, u32) -> bool>,
    __len: i32,
) -> UnalignedSlot_u32 {
    let mut hole = __first;
    let mut child_i = __first;
    let mut child: i32 = 0;
    loop {
        SlotBase_UnalignedSlot_u32_u32_1::op_add_assign(&raw mut child_i.base, child.wrapping_add(1) as u32);
        child = 2i32.wrapping_mul(child).wrapping_add(1);
        if child.wrapping_add(1) < __len
            && rt::known(*__comp)(child_i.op_deref().to_u32(), child_i.base.op_add(1).op_deref().to_u32())
        {
            // right-child exists and is greater than left-child
            SlotBase_UnalignedSlot_u32_u32_1::op_inc(&raw mut child_i.base);
            child = child.wrapping_add(1);
        }
        // swap __hole with its largest child
        UnalignedSlot_u32_Reference::op_assign_Reference_ref(
            &mut hole.op_deref(),
            _IterOps__ClassicAlgPolicy::__iter_move_UnalignedSlot_u32_ref_0(child_i),
        );
        hole = child_i;
        // if __hole is now a leaf, we're done
        if child > __len.wrapping_sub(2) / 2 {
            return hole;
        }
    }
}

#[inline]
pub unsafe fn __floyd_sift_down_efea(
    __first: *mut usize,
    __comp: *mut Option<unsafe fn(usize, usize) -> bool>,
    __len: isize,
) -> *mut usize {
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
        *hole = *_IterOps__ClassicAlgPolicy::__iter_move_usize_ptr_ref_0(child_i);
        hole = child_i;
        // if __hole is now a leaf, we're done
        if child > __len.wrapping_sub(2) / 2 {
            return hole;
        }
    }
}

#[inline]
pub unsafe fn __floyd_sift_down_f222(
    __first: UnalignedSlot_usize,
    __comp: *mut Option<unsafe fn(usize, usize) -> bool>,
    __len: i32,
) -> UnalignedSlot_usize {
    let mut hole = __first;
    let mut child_i = __first;
    let mut child: i32 = 0;
    loop {
        SlotBase_UnalignedSlot_usize_usize_1::op_add_assign(&raw mut child_i.base, child.wrapping_add(1) as u32);
        child = 2i32.wrapping_mul(child).wrapping_add(1);
        if child.wrapping_add(1) < __len
            && rt::known(*__comp)(child_i.op_deref().to_usize(), child_i.base.op_add(1).op_deref().to_usize())
        {
            // right-child exists and is greater than left-child
            SlotBase_UnalignedSlot_usize_usize_1::op_inc(&raw mut child_i.base);
            child = child.wrapping_add(1);
        }
        // swap __hole with its largest child
        UnalignedSlot_usize_Reference::op_assign_Reference_ref(
            &mut hole.op_deref(),
            _IterOps__ClassicAlgPolicy::__iter_move_UnalignedSlot_usize_ref_0(child_i),
        );
        hole = child_i;
        // if __hole is now a leaf, we're done
        if child > __len.wrapping_sub(2) / 2 {
            return hole;
        }
    }
}

#[inline]
pub unsafe fn __Cr___floyd_sift_down__ClassicAlgPolicy_fn_ref_f64_ptr_f64_ptr_fn_ref_isize_84_13cd0(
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
        *hole = *_IterOps__ClassicAlgPolicy::__iter_move_f64_ptr_ref_0(child_i);
        hole = child_i;
        // if __hole is now a leaf, we're done
        if child > __len.wrapping_sub(2) / 2 {
            return hole;
        }
    }
}

#[inline]
pub unsafe fn __Cr___floyd_sift_down__ClassicAlgPolicy_fn_ref_f32_ptr_f32_ptr_fn_ref_isize_84_29480(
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
        *hole = *_IterOps__ClassicAlgPolicy::__iter_move_f32_ptr_ref_0(child_i);
        hole = child_i;
        // if __hole is now a leaf, we're done
        if child > __len.wrapping_sub(2) / 2 {
            return hole;
        }
    }
}

#[inline]
pub unsafe fn __Cr___floyd_sift_down__ClassicAlgPolicy_fn_ref_i32_ptr_i32_ptr_fn_ref_isize_84_e2339(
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
        *hole = *_IterOps__ClassicAlgPolicy::__iter_move_i32_ptr_ref_0(child_i);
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
        *hole = *_IterOps__ClassicAlgPolicy::__iter_move_isize_ptr_ref_0(child_i);
        hole = child_i;
        // if __hole is now a leaf, we're done
        if child > __len.wrapping_sub(2) / 2 {
            return hole;
        }
    }
}

#[inline]
pub unsafe fn __Cr___floyd_sift_down__ClassicAlgPolicy_fn_ref_i16_ptr_i16_ptr_fn_ref_isize_84_8ba41(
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
        *hole = *_IterOps__ClassicAlgPolicy::__iter_move_i16_ptr_ref_0(child_i);
        hole = child_i;
        // if __hole is now a leaf, we're done
        if child > __len.wrapping_sub(2) / 2 {
            return hole;
        }
    }
}

#[inline]
pub unsafe fn __Cr___floyd_sift_down__ClassicAlgPolicy_fn_ref_i8_ptr_i8_ptr_fn_ref_isize_84_a3fcb(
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
        *hole = *_IterOps__ClassicAlgPolicy::__Cr___iter_move_i8_ptr_ref_0_i8_ptr_ref_117_f0017(child_i);
        hole = child_i;
        // if __hole is now a leaf, we're done
        if child > __len.wrapping_sub(2) / 2 {
            return hole;
        }
    }
}

#[inline]
pub unsafe fn __Cr___floyd_sift_down__ClassicAlgPolicy_fn_ref_u8_ptr_u8_ptr_fn_ref_isize_84_4ef38(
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
        *hole = *_IterOps__ClassicAlgPolicy::__iter_move_u8_ptr_ref_0(child_i);
        hole = child_i;
        // if __hole is now a leaf, we're done
        if child > __len.wrapping_sub(2) / 2 {
            return hole;
        }
    }
}

#[inline]
pub unsafe fn __Cr___floyd_sift_down__ClassicAlgPolicy_fn_ref_u32_ptr_u32_ptr_fn_ref_isize_84_49351(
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
        *hole = *_IterOps__ClassicAlgPolicy::__iter_move_u32_ptr_ref_0(child_i);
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
        *hole = *_IterOps__ClassicAlgPolicy::__iter_move_usize_ptr_ref_0(child_i);
        hole = child_i;
        // if __hole is now a leaf, we're done
        if child > __len.wrapping_sub(2) / 2 {
            return hole;
        }
    }
}

#[inline]
pub unsafe fn __floyd_sift_down__ClassicAlgPolicy_fn_ref_u16_ptr(
    __first: *mut u16,
    __comp: *mut Option<unsafe fn(u16, u16) -> bool>,
    __len: isize,
) -> *mut u16 {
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
        *hole = *_IterOps__ClassicAlgPolicy::__iter_move_u16_ptr_ref_0(child_i);
        hole = child_i;
        // if __hole is now a leaf, we're done
        if child > __len.wrapping_sub(2) / 2 {
            return hole;
        }
    }
}

#[inline]
pub unsafe fn __floyd_sift_down_9934(
    __first: UnalignedSlot_u16,
    __comp: *mut Option<unsafe fn(u16, u16) -> bool>,
    __len: i32,
) -> UnalignedSlot_u16 {
    let mut hole = __first;
    let mut child_i = __first;
    let mut child: i32 = 0;
    loop {
        SlotBase_UnalignedSlot_u16_u16_1::op_add_assign(&raw mut child_i.base, child.wrapping_add(1) as u32);
        child = 2i32.wrapping_mul(child).wrapping_add(1);
        if child.wrapping_add(1) < __len
            && rt::known(*__comp)(child_i.op_deref().to_u16(), child_i.base.op_add(1).op_deref().to_u16())
        {
            // right-child exists and is greater than left-child
            SlotBase_UnalignedSlot_u16_u16_1::op_inc(&raw mut child_i.base);
            child = child.wrapping_add(1);
        }
        // swap __hole with its largest child
        UnalignedSlot_u16_Reference::op_assign_Reference_ref(
            &mut hole.op_deref(),
            _IterOps__ClassicAlgPolicy::__iter_move_UnalignedSlot_u16_ref_0(child_i),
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
    __comp: *mut __less,
    __len: isize,
) -> *mut *const CompilationDependency {
    let mut hole = __first;
    let mut child_i = __first;
    let mut child: isize = 0;
    loop {
        child_i = child_i.offset(child.wrapping_add(1));
        child = 2isize.wrapping_mul(child).wrapping_add(1);
        if child.wrapping_add(1) < __len && (*__comp).call_48d3(*child_i, *child_i.add(1)) {
            // right-child exists and is greater than left-child
            child_i = child_i.add(1);
            child = child.wrapping_add(1);
        }
        // swap __hole with its largest child
        *hole = *_IterOps__ClassicAlgPolicy::__iter_move_de32(child_i);
        hole = child_i;
        // if __hole is now a leaf, we're done
        if child > __len.wrapping_sub(2) / 2 {
            return hole;
        }
    }
}

#[inline]
pub unsafe fn __floyd_sift_down_14b3(
    __first: *mut pair_usize_usize,
    __comp: *mut __less,
    __len: isize,
) -> *mut pair_usize_usize {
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
        pair_usize_usize::op_assign(hole, _IterOps__ClassicAlgPolicy::__iter_move_pair_usize_usize_ptr_ref_0(child_i));
        hole = child_i;
        // if __hole is now a leaf, we're done
        if child > __len.wrapping_sub(2) / 2 {
            return hole;
        }
    }
}

#[inline]
pub unsafe fn __floyd_sift_down_f0c5(__first: *mut string, __comp: *mut __less, __len: isize) -> *mut string {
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
        string::__Cr_op_assign_string_ref_7549b(
            hole,
            _IterOps__ClassicAlgPolicy::__Cr___iter_move_string_ptr_ref_0_string_ptr_ref_117_57e0b(child_i),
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
    __comp: *mut __less,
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
        SharedFunctionInfoAndCount::op_assign(hole, _IterOps__ClassicAlgPolicy::__iter_move_a8c5(child_i));
        hole = child_i;
        // if __hole is now a leaf, we're done
        if child > __len.wrapping_sub(2) / 2 {
            return hole;
        }
    }
}

#[inline]
pub unsafe fn __floyd_sift_down_a108(__first: UnalignedSlot_f64, __comp: *mut __less, __len: i32) -> UnalignedSlot_f64 {
    let mut hole = __first;
    let mut child_i = __first;
    let mut child: i32 = 0;
    loop {
        SlotBase_UnalignedSlot_f64_f64_1::op_add_assign(&raw mut child_i.base, child.wrapping_add(1) as u32);
        child = 2i32.wrapping_mul(child).wrapping_add(1);
        if child.wrapping_add(1) < __len
            && (*__comp).__Cr_call_Reference_Reference_Reference_ref_Reference_ref_const_42_6cfd7(
                child_i.op_deref(),
                child_i.base.op_add(1).op_deref(),
            )
        {
            // right-child exists and is greater than left-child
            SlotBase_UnalignedSlot_f64_f64_1::op_inc(&raw mut child_i.base);
            child = child.wrapping_add(1);
        }
        // swap __hole with its largest child
        UnalignedSlot_f64_Reference::op_assign_Reference_ref(
            &mut hole.op_deref(),
            _IterOps__ClassicAlgPolicy::__iter_move_UnalignedSlot_f64_ref_0(child_i),
        );
        hole = child_i;
        // if __hole is now a leaf, we're done
        if child > __len.wrapping_sub(2) / 2 {
            return hole;
        }
    }
}

#[inline]
pub unsafe fn __floyd_sift_down_2f16(__first: UnalignedSlot_f32, __comp: *mut __less, __len: i32) -> UnalignedSlot_f32 {
    let mut hole = __first;
    let mut child_i = __first;
    let mut child: i32 = 0;
    loop {
        SlotBase_UnalignedSlot_f32_f32_1::op_add_assign(&raw mut child_i.base, child.wrapping_add(1) as u32);
        child = 2i32.wrapping_mul(child).wrapping_add(1);
        if child.wrapping_add(1) < __len
            && (*__comp).__Cr_call_Reference_Reference_Reference_ref_Reference_ref_const_42_91bbc(
                child_i.op_deref(),
                child_i.base.op_add(1).op_deref(),
            )
        {
            // right-child exists and is greater than left-child
            SlotBase_UnalignedSlot_f32_f32_1::op_inc(&raw mut child_i.base);
            child = child.wrapping_add(1);
        }
        // swap __hole with its largest child
        UnalignedSlot_f32_Reference::op_assign_Reference_ref(
            &mut hole.op_deref(),
            _IterOps__ClassicAlgPolicy::__iter_move_UnalignedSlot_f32_ref_0(child_i),
        );
        hole = child_i;
        // if __hole is now a leaf, we're done
        if child > __len.wrapping_sub(2) / 2 {
            return hole;
        }
    }
}

#[inline]
pub unsafe fn __floyd_sift_down_bef2(__first: UnalignedSlot_i32, __comp: *mut __less, __len: i32) -> UnalignedSlot_i32 {
    let mut hole = __first;
    let mut child_i = __first;
    let mut child: i32 = 0;
    loop {
        SlotBase_UnalignedSlot_i32_i32_1::op_add_assign(&raw mut child_i.base, child.wrapping_add(1) as u32);
        child = 2i32.wrapping_mul(child).wrapping_add(1);
        if child.wrapping_add(1) < __len
            && (*__comp).__Cr_call_Reference_Reference_Reference_ref_Reference_ref_const_42_ad3ba(
                child_i.op_deref(),
                child_i.base.op_add(1).op_deref(),
            )
        {
            // right-child exists and is greater than left-child
            SlotBase_UnalignedSlot_i32_i32_1::op_inc(&raw mut child_i.base);
            child = child.wrapping_add(1);
        }
        // swap __hole with its largest child
        UnalignedSlot_i32_Reference::op_assign_Reference_ref(
            &mut hole.op_deref(),
            _IterOps__ClassicAlgPolicy::__iter_move_UnalignedSlot_i32_ref_0(child_i),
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
    __first: UnalignedSlot_isize,
    __comp: *mut __less,
    __len: i32,
) -> UnalignedSlot_isize {
    let mut hole = __first;
    let mut child_i = __first;
    let mut child: i32 = 0;
    loop {
        SlotBase_UnalignedSlot_isize_isize_1::op_add_assign(&raw mut child_i.base, child.wrapping_add(1) as u32);
        child = 2i32.wrapping_mul(child).wrapping_add(1);
        if child.wrapping_add(1) < __len
            && (*__comp).__Cr_call_Reference_Reference_Reference_ref_Reference_ref_const_42_788b8(
                child_i.op_deref(),
                child_i.base.op_add(1).op_deref(),
            )
        {
            // right-child exists and is greater than left-child
            SlotBase_UnalignedSlot_isize_isize_1::op_inc(&raw mut child_i.base);
            child = child.wrapping_add(1);
        }
        // swap __hole with its largest child
        UnalignedSlot_isize_Reference::op_assign_Reference_ref(
            &mut hole.op_deref(),
            _IterOps__ClassicAlgPolicy::__iter_move_UnalignedSlot_isize_ref_0(child_i),
        );
        hole = child_i;
        // if __hole is now a leaf, we're done
        if child > __len.wrapping_sub(2) / 2 {
            return hole;
        }
    }
}

#[inline]
pub unsafe fn __floyd_sift_down_f48b(__first: UnalignedSlot_i16, __comp: *mut __less, __len: i32) -> UnalignedSlot_i16 {
    let mut hole = __first;
    let mut child_i = __first;
    let mut child: i32 = 0;
    loop {
        SlotBase_UnalignedSlot_i16_i16_1::op_add_assign(&raw mut child_i.base, child.wrapping_add(1) as u32);
        child = 2i32.wrapping_mul(child).wrapping_add(1);
        if child.wrapping_add(1) < __len
            && (*__comp).__Cr_call_Reference_Reference_Reference_ref_Reference_ref_const_42_b39f9(
                child_i.op_deref(),
                child_i.base.op_add(1).op_deref(),
            )
        {
            // right-child exists and is greater than left-child
            SlotBase_UnalignedSlot_i16_i16_1::op_inc(&raw mut child_i.base);
            child = child.wrapping_add(1);
        }
        // swap __hole with its largest child
        UnalignedSlot_i16_Reference::op_assign_Reference_ref(
            &mut hole.op_deref(),
            _IterOps__ClassicAlgPolicy::__iter_move_UnalignedSlot_i16_ref_0(child_i),
        );
        hole = child_i;
        // if __hole is now a leaf, we're done
        if child > __len.wrapping_sub(2) / 2 {
            return hole;
        }
    }
}

#[inline]
pub unsafe fn __floyd_sift_down_07e1(__first: UnalignedSlot_i8, __comp: *mut __less, __len: i32) -> UnalignedSlot_i8 {
    let mut hole = __first;
    let mut child_i = __first;
    let mut child: i32 = 0;
    loop {
        SlotBase_UnalignedSlot_i8_i8_1::op_add_assign(&raw mut child_i.base, child.wrapping_add(1) as u32);
        child = 2i32.wrapping_mul(child).wrapping_add(1);
        if child.wrapping_add(1) < __len
            && (*__comp).__Cr_call_Reference_Reference_Reference_ref_Reference_ref_const_42_696a5(
                child_i.op_deref(),
                child_i.base.op_add(1).op_deref(),
            )
        {
            // right-child exists and is greater than left-child
            SlotBase_UnalignedSlot_i8_i8_1::op_inc(&raw mut child_i.base);
            child = child.wrapping_add(1);
        }
        // swap __hole with its largest child
        UnalignedSlot_i8_Reference::op_assign_Reference_ref(
            &mut hole.op_deref(),
            _IterOps__ClassicAlgPolicy::__iter_move_UnalignedSlot_i8_ref_0(child_i),
        );
        hole = child_i;
        // if __hole is now a leaf, we're done
        if child > __len.wrapping_sub(2) / 2 {
            return hole;
        }
    }
}

#[inline]
pub unsafe fn __floyd_sift_down_5ca5(__first: UnalignedSlot_u8, __comp: *mut __less, __len: i32) -> UnalignedSlot_u8 {
    let mut hole = __first;
    let mut child_i = __first;
    let mut child: i32 = 0;
    loop {
        SlotBase_UnalignedSlot_u8_u8_1::op_add_assign(&raw mut child_i.base, child.wrapping_add(1) as u32);
        child = 2i32.wrapping_mul(child).wrapping_add(1);
        if child.wrapping_add(1) < __len
            && (*__comp).__Cr_call_Reference_Reference_Reference_ref_Reference_ref_const_42_0e3a8(
                child_i.op_deref(),
                child_i.base.op_add(1).op_deref(),
            )
        {
            // right-child exists and is greater than left-child
            SlotBase_UnalignedSlot_u8_u8_1::op_inc(&raw mut child_i.base);
            child = child.wrapping_add(1);
        }
        // swap __hole with its largest child
        UnalignedSlot_u8_Reference::op_assign_Reference_ref(
            &mut hole.op_deref(),
            _IterOps__ClassicAlgPolicy::__iter_move_UnalignedSlot_u8_ref_0(child_i),
        );
        hole = child_i;
        // if __hole is now a leaf, we're done
        if child > __len.wrapping_sub(2) / 2 {
            return hole;
        }
    }
}

#[inline]
pub unsafe fn __floyd_sift_down_a7d3(__first: UnalignedSlot_u32, __comp: *mut __less, __len: i32) -> UnalignedSlot_u32 {
    let mut hole = __first;
    let mut child_i = __first;
    let mut child: i32 = 0;
    loop {
        SlotBase_UnalignedSlot_u32_u32_1::op_add_assign(&raw mut child_i.base, child.wrapping_add(1) as u32);
        child = 2i32.wrapping_mul(child).wrapping_add(1);
        if child.wrapping_add(1) < __len
            && (*__comp).__Cr_call_Reference_Reference_Reference_ref_Reference_ref_const_42_7fa2b(
                child_i.op_deref(),
                child_i.base.op_add(1).op_deref(),
            )
        {
            // right-child exists and is greater than left-child
            SlotBase_UnalignedSlot_u32_u32_1::op_inc(&raw mut child_i.base);
            child = child.wrapping_add(1);
        }
        // swap __hole with its largest child
        UnalignedSlot_u32_Reference::op_assign_Reference_ref(
            &mut hole.op_deref(),
            _IterOps__ClassicAlgPolicy::__iter_move_UnalignedSlot_u32_ref_0(child_i),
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
    __first: UnalignedSlot_usize,
    __comp: *mut __less,
    __len: i32,
) -> UnalignedSlot_usize {
    let mut hole = __first;
    let mut child_i = __first;
    let mut child: i32 = 0;
    loop {
        SlotBase_UnalignedSlot_usize_usize_1::op_add_assign(&raw mut child_i.base, child.wrapping_add(1) as u32);
        child = 2i32.wrapping_mul(child).wrapping_add(1);
        if child.wrapping_add(1) < __len
            && (*__comp).__Cr_call_Reference_Reference_Reference_ref_Reference_ref_const_42_6b627(
                child_i.op_deref(),
                child_i.base.op_add(1).op_deref(),
            )
        {
            // right-child exists and is greater than left-child
            SlotBase_UnalignedSlot_usize_usize_1::op_inc(&raw mut child_i.base);
            child = child.wrapping_add(1);
        }
        // swap __hole with its largest child
        UnalignedSlot_usize_Reference::op_assign_Reference_ref(
            &mut hole.op_deref(),
            _IterOps__ClassicAlgPolicy::__iter_move_UnalignedSlot_usize_ref_0(child_i),
        );
        hole = child_i;
        // if __hole is now a leaf, we're done
        if child > __len.wrapping_sub(2) / 2 {
            return hole;
        }
    }
}

#[inline]
pub unsafe fn __floyd_sift_down_6cde(__first: UnalignedSlot_u16, __comp: *mut __less, __len: i32) -> UnalignedSlot_u16 {
    let mut hole = __first;
    let mut child_i = __first;
    let mut child: i32 = 0;
    loop {
        SlotBase_UnalignedSlot_u16_u16_1::op_add_assign(&raw mut child_i.base, child.wrapping_add(1) as u32);
        child = 2i32.wrapping_mul(child).wrapping_add(1);
        if child.wrapping_add(1) < __len
            && (*__comp).__Cr_call_Reference_Reference_Reference_ref_Reference_ref_const_42_548d6(
                child_i.op_deref(),
                child_i.base.op_add(1).op_deref(),
            )
        {
            // right-child exists and is greater than left-child
            SlotBase_UnalignedSlot_u16_u16_1::op_inc(&raw mut child_i.base);
            child = child.wrapping_add(1);
        }
        // swap __hole with its largest child
        UnalignedSlot_u16_Reference::op_assign_Reference_ref(
            &mut hole.op_deref(),
            _IterOps__ClassicAlgPolicy::__iter_move_UnalignedSlot_u16_ref_0(child_i),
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
    __comp: *mut __less,
    __len: isize,
) -> *mut *mut ObjectData {
    let mut hole = __first;
    let mut child_i = __first;
    let mut child: isize = 0;
    loop {
        child_i = child_i.offset(child.wrapping_add(1));
        child = 2isize.wrapping_mul(child).wrapping_add(1);
        if child.wrapping_add(1) < __len && (*__comp).call_ObjectData_ptr_ObjectData_ptr(*child_i, *child_i.add(1)) {
            // right-child exists and is greater than left-child
            child_i = child_i.add(1);
            child = child.wrapping_add(1);
        }
        // swap __hole with its largest child
        *hole = *_IterOps__ClassicAlgPolicy::__iter_move_ObjectData_ptr_ptr_ref_0(child_i);
        hole = child_i;
        // if __hole is now a leaf, we're done
        if child > __len.wrapping_sub(2) / 2 {
            return hole;
        }
    }
}

#[inline]
pub unsafe fn __floyd_sift_down_82b9(
    __first: __wrap_iter_BigUnit_ptr,
    __comp: *mut less_BigUnit,
    __len: isize,
) -> __wrap_iter_BigUnit_ptr {
    let mut hole = __first;
    let mut child_i = __first;
    let mut child: isize = 0;
    loop {
        __wrap_iter_BigUnit_ptr::op_add_assign(&raw mut child_i, child.wrapping_add(1));
        child = 2isize.wrapping_mul(child).wrapping_add(1);
        if child.wrapping_add(1) < __len && (*__comp).call(*child_i.op_deref(), *child_i.op_add(1).op_deref()) {
            // right-child exists and is greater than left-child
            __wrap_iter_BigUnit_ptr::op_inc(&raw mut child_i);
            child = child.wrapping_add(1);
        }
        // swap __hole with its largest child
        *hole.op_deref() = *_IterOps__ClassicAlgPolicy::__iter_move___wrap_iter_BigUnit_ptr_ref_0(child_i);
        hole = child_i;
        // if __hole is now a leaf, we're done
        if child > __len.wrapping_sub(2) / 2 {
            return hole;
        }
    }
}

#[inline]
pub unsafe fn __floyd_sift_down_ba66(
    __first: __wrap_iter_NonblockingPriorityUnit_ptr,
    __comp: *mut less_NonblockingPriorityUnit,
    __len: isize,
) -> __wrap_iter_NonblockingPriorityUnit_ptr {
    let mut hole = __first;
    let mut child_i = __first;
    let mut child: isize = 0;
    loop {
        __wrap_iter_NonblockingPriorityUnit_ptr::op_add_assign(&raw mut child_i, child.wrapping_add(1));
        child = 2isize.wrapping_mul(child).wrapping_add(1);
        if child.wrapping_add(1) < __len && (*__comp).call(*child_i.op_deref(), *child_i.op_add(1).op_deref()) {
            // right-child exists and is greater than left-child
            __wrap_iter_NonblockingPriorityUnit_ptr::op_inc(&raw mut child_i);
            child = child.wrapping_add(1);
        }
        // swap __hole with its largest child
        *hole.op_deref() = *_IterOps__ClassicAlgPolicy::__iter_move_21d4(child_i);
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
        *hole = *_IterOps__ClassicAlgPolicy::__iter_move_Capture_ptr_ptr_ref_0(child_i);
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
    __comp: *mut EnumIndexComparator_GlobalDictionary,
    __len: i32,
) -> AtomicSlot {
    let mut hole = __first;
    let mut child_i = __first;
    let mut child: i32 = 0;
    loop {
        SlotBase_AtomicSlot_u32_4::op_add_assign(&raw mut child_i.base, child.wrapping_add(1) as u32);
        child = 2i32.wrapping_mul(child).wrapping_add(1);
        if child.wrapping_add(1) < __len
            && EnumIndexComparator_GlobalDictionary::call(
                __comp,
                child_i.op_deref().to_u32(),
                child_i.base.op_add(1).op_deref().to_u32(),
            )
        {
            // right-child exists and is greater than left-child
            SlotBase_AtomicSlot_u32_4::op_inc(&raw mut child_i.base);
            child = child.wrapping_add(1);
        }
        // swap __hole with its largest child
        AtomicSlot_Reference::op_assign_Reference_ref(
            &mut hole.op_deref(),
            _IterOps__ClassicAlgPolicy::__iter_move_AtomicSlot_ref_0(child_i),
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
    __comp: *mut EnumIndexComparator_NameDictionary,
    __len: i32,
) -> AtomicSlot {
    let mut hole = __first;
    let mut child_i = __first;
    let mut child: i32 = 0;
    loop {
        SlotBase_AtomicSlot_u32_4::op_add_assign(&raw mut child_i.base, child.wrapping_add(1) as u32);
        child = 2i32.wrapping_mul(child).wrapping_add(1);
        if child.wrapping_add(1) < __len
            && EnumIndexComparator_NameDictionary::call(
                __comp,
                child_i.op_deref().to_u32(),
                child_i.base.op_add(1).op_deref().to_u32(),
            )
        {
            // right-child exists and is greater than left-child
            SlotBase_AtomicSlot_u32_4::op_inc(&raw mut child_i.base);
            child = child.wrapping_add(1);
        }
        // swap __hole with its largest child
        AtomicSlot_Reference::op_assign_Reference_ref(
            &mut hole.op_deref(),
            _IterOps__ClassicAlgPolicy::__iter_move_AtomicSlot_ref_0(child_i),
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
        *hole = *_IterOps__ClassicAlgPolicy::__iter_move_LiveRange_ptr_ptr_ref_0(child_i);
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
        *hole = *_IterOps__ClassicAlgPolicy::__iter_move_TopLevelLiveRange_ptr_ptr_ref_0(child_i);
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
        *hole = *_IterOps__ClassicAlgPolicy::__iter_move_MaglevCallSiteInfo_ptr_ptr_ref_0(child_i);
        hole = child_i;
        // if __hole is now a leaf, we're done
        if child > __len.wrapping_sub(2) / 2 {
            return hole;
        }
    }
}

#[inline]
pub unsafe fn __floyd_sift_down_fcc9(
    __first: __wrap_iter_InliningTree_ptr_ptr,
    __comp: *mut TreeNodeOrdering,
    __len: isize,
) -> __wrap_iter_InliningTree_ptr_ptr {
    let mut hole = __first;
    let mut child_i = __first;
    let mut child: isize = 0;
    loop {
        __wrap_iter_InliningTree_ptr_ptr::op_add_assign(&raw mut child_i, child.wrapping_add(1));
        child = 2isize.wrapping_mul(child).wrapping_add(1);
        if child.wrapping_add(1) < __len
            && TreeNodeOrdering::call(__comp, *child_i.op_deref(), *child_i.op_add(1).op_deref())
        {
            // right-child exists and is greater than left-child
            __wrap_iter_InliningTree_ptr_ptr::op_inc(&raw mut child_i);
            child = child.wrapping_add(1);
        }
        // swap __hole with its largest child
        *hole.op_deref() = *_IterOps__ClassicAlgPolicy::__iter_move_8b2d(child_i);
        hole = child_i;
        // if __hole is now a leaf, we're done
        if child > __len.wrapping_sub(2) / 2 {
            return hole;
        }
    }
}

#[inline]
pub unsafe fn __floyd_sift_down_e855(
    __first: __wrap_iter_DelayedEntry_ptr,
    __comp: *mut DefaultForegroundTaskRunner_DelayedEntryCompare,
    __len: isize,
) -> __wrap_iter_DelayedEntry_ptr {
    let mut hole = __first;
    let mut child_i = __first;
    let mut child: isize = 0;
    loop {
        __wrap_iter_DelayedEntry_ptr::op_add_assign(&raw mut child_i, child.wrapping_add(1));
        child = 2isize.wrapping_mul(child).wrapping_add(1);
        if child.wrapping_add(1) < __len && (*__comp).call(child_i.op_deref(), child_i.op_add(1).op_deref()) {
            // right-child exists and is greater than left-child
            __wrap_iter_DelayedEntry_ptr::op_inc(&raw mut child_i);
            child = child.wrapping_add(1);
        }
        // swap __hole with its largest child
        DefaultForegroundTaskRunner_DelayedEntry::op_assign(
            hole.op_deref(),
            _IterOps__ClassicAlgPolicy::__iter_move_60c4(child_i),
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
        LoopInfo::op_assign(hole, _IterOps__RangeAlgPolicy::__iter_move.call_LoopInfo_ptr_ref(child_i));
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
    __comp: *mut greater_i32,
    __len: isize,
) -> *mut i32 {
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
        *hole = *_IterOps__RangeAlgPolicy::__iter_move.__iter_move_call_i32_ptr_ref_i32_ptr_ref_const_73_28818(child_i);
        hole = child_i;
        // if __hole is now a leaf, we're done
        if child > __len.wrapping_sub(2) / 2 {
            return hole;
        }
    }
}
