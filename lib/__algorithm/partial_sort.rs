//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__algorithm/partial_sort.h

use crate::lib::__algorithm::comp::__Cr___less_9257e;
use crate::lib::__algorithm::iterator_operations::{_IterOps__ClassicAlgPolicy, _IterOps__RangeAlgPolicy};
use crate::lib::__algorithm::make_heap::{
    __Cr___make_heap_T_T_fn_ref_33_0bff5, __Cr___make_heap_T_T_fn_ref_33_a6ffd, __Cr___make_heap_T_T_fn_ref_33_dd7bd,
    __make_heap_0329, __make_heap_06e3, __make_heap_156e, __make_heap_173d, __make_heap_1952, __make_heap_1d04,
    __make_heap_2058, __make_heap_239c, __make_heap_2a0a, __make_heap_2df6, __make_heap_3be2, __make_heap_3fc0,
    __make_heap_449e, __make_heap_4709, __make_heap_49ce, __make_heap_5117, __make_heap_53f8, __make_heap_5d36,
    __make_heap_5d5e, __make_heap_5f7d, __make_heap_6205, __make_heap_624e, __make_heap_6819, __make_heap_6844,
    __make_heap_719a, __make_heap_7a33, __make_heap_7c34, __make_heap_86ba, __make_heap_8b34, __make_heap_8c24,
    __make_heap_8f47, __make_heap_93c3, __make_heap_9445, __make_heap_WasmCode_ptr_ptr,
    __make_heap__ClassicAlgPolicy_fn_ref_f32_ptr, __make_heap__ClassicAlgPolicy_fn_ref_f64_ptr,
    __make_heap__ClassicAlgPolicy_fn_ref_i16_ptr, __make_heap__ClassicAlgPolicy_fn_ref_i32_ptr,
    __make_heap__ClassicAlgPolicy_fn_ref_i8_ptr, __make_heap__ClassicAlgPolicy_fn_ref_u32_ptr,
    __make_heap__ClassicAlgPolicy_fn_ref_u8_ptr, __make_heap__RangeAlgPolicy_c248, __make_heap__RangeAlgPolicy_dde7,
    __make_heap_a23f, __make_heap_a832, __make_heap_ab80, __make_heap_b0ea, __make_heap_b1be, __make_heap_bf05,
    __make_heap_c0a1, __make_heap_c1fd, __make_heap_cc2a, __make_heap_d307, __make_heap_d563, __make_heap_d64c,
    __make_heap_d88e, __make_heap_dbe7, __make_heap_dfe8, __make_heap_e590, __make_heap_ed26, __make_heap_f112,
    __make_heap_f7d7, __make_heap_fc5c,
};
use crate::lib::__algorithm::make_projected::_ProjectedPred_less_member;
use crate::lib::__algorithm::sift_down::{
    __Cr___sift_down_T_fn_ref_isize_isize_29_11d4b, __Cr___sift_down_T_fn_ref_isize_isize_29_74495,
    __Cr___sift_down_T_fn_ref_isize_isize_29_c9ee7, __sift_down_004a, __sift_down_0398, __sift_down_0f57,
    __sift_down_1075, __sift_down_11cc, __sift_down_13a6, __sift_down_1a0d, __sift_down_1a4c, __sift_down_203a,
    __sift_down_216b, __sift_down_2315, __sift_down_2584, __sift_down_2a39, __sift_down_3361, __sift_down_343b,
    __sift_down_3804, __sift_down_402a, __sift_down_464c, __sift_down_470e, __sift_down_48c6, __sift_down_4beb,
    __sift_down_55f6, __sift_down_58f0, __sift_down_5999, __sift_down_59f4, __sift_down_5a8b, __sift_down_5c7d,
    __sift_down_5cb0, __sift_down_6130, __sift_down_6792, __sift_down_6e57, __sift_down_7720, __sift_down_7ba9,
    __sift_down_8370, __sift_down_866c, __sift_down_8afa, __sift_down_8bfc, __sift_down_8bfe, __sift_down_94f7,
    __sift_down_9dd5, __sift_down_WasmCode_ptr_ptr, __sift_down__RangeAlgPolicy_3019, __sift_down__RangeAlgPolicy_39ed,
    __sift_down_a177, __sift_down_a69f, __sift_down_af0f, __sift_down_b235, __sift_down_b29b, __sift_down_b66e,
    __sift_down_ba2f, __sift_down_bf2b, __sift_down_cb2b, __sift_down_d003, __sift_down_d132, __sift_down_d169,
    __sift_down_d386, __sift_down_d88d, __sift_down_db13, __sift_down_ddd2, __sift_down_f13a, __sift_down_f65e,
    __sift_down_f75a, __sift_down_f8fa,
};
use crate::lib::__algorithm::sort_heap::{
    __Cr___sort_heap_T_T_fn_ref_34_3e5d9, __Cr___sort_heap_T_T_fn_ref_34_49881, __Cr___sort_heap_T_T_fn_ref_34_5b757,
    __sort_heap_022d, __sort_heap_03a8, __sort_heap_08a4, __sort_heap_0b7b, __sort_heap_1011, __sort_heap_11fa,
    __sort_heap_1307, __sort_heap_131c, __sort_heap_13d8, __sort_heap_1477, __sort_heap_1b8f, __sort_heap_1c47,
    __sort_heap_2083, __sort_heap_281c, __sort_heap_33e0, __sort_heap_342a, __sort_heap_4405, __sort_heap_4552,
    __sort_heap_5dba, __sort_heap_6af5, __sort_heap_7889, __sort_heap_78ae, __sort_heap_8139, __sort_heap_8448,
    __sort_heap_8698, __sort_heap_8a06, __sort_heap_8ba2, __sort_heap_8f6b, __sort_heap_9938, __sort_heap_9a4a,
    __sort_heap_9e72, __sort_heap_9ebb, __sort_heap_9ee5, __sort_heap_WasmCode_ptr_ptr,
    __sort_heap__ClassicAlgPolicy_fn_ref_f32_ptr, __sort_heap__ClassicAlgPolicy_fn_ref_f64_ptr,
    __sort_heap__ClassicAlgPolicy_fn_ref_i16_ptr, __sort_heap__ClassicAlgPolicy_fn_ref_i32_ptr,
    __sort_heap__ClassicAlgPolicy_fn_ref_i8_ptr, __sort_heap__ClassicAlgPolicy_fn_ref_u32_ptr,
    __sort_heap__ClassicAlgPolicy_fn_ref_u8_ptr, __sort_heap__RangeAlgPolicy_432d, __sort_heap__RangeAlgPolicy_b18c,
    __sort_heap_a333, __sort_heap_a666, __sort_heap_ad9b, __sort_heap_af00, __sort_heap_b63d, __sort_heap_ba0e,
    __sort_heap_cccf, __sort_heap_d0aa, __sort_heap_d1a8, __sort_heap_d706, __sort_heap_d73a, __sort_heap_de67,
    __sort_heap_deff, __sort_heap_e27f, __sort_heap_e6c1, __sort_heap_e6de, __sort_heap_eac4, __sort_heap_f37b,
    __sort_heap_fab2, __sort_heap_fff6,
};
use crate::lib::__functional::operations::greater;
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
use crate::src::maglev::maglev_ir::ControlNode;
use crate::src::maglev::maglev_regalloc::HighestPostDominatingHole_16_Lambda;
use crate::src::objects::dictionary::{EnumIndexComparator, GlobalDictionary, NameDictionary};
use crate::src::objects::elements::SortIndices_Lambda;
use crate::src::objects::module::Module_GetModuleNamespace_Lambda;
use crate::src::objects::slots::{
    SlotBase_AtomicSlot_u32_4, SlotBase_UnalignedSlot_f32_f32_1, SlotBase_UnalignedSlot_f64_f64_1,
    SlotBase_UnalignedSlot_i16_i16_1, SlotBase_UnalignedSlot_i32_i32_1, SlotBase_UnalignedSlot_i8_i8_1,
    SlotBase_UnalignedSlot_isize_isize_1, SlotBase_UnalignedSlot_u16_u16_1, SlotBase_UnalignedSlot_u32_u32_1,
    SlotBase_UnalignedSlot_u8_u8_1, SlotBase_UnalignedSlot_usize_usize_1, UnalignedSlot, internal_kSlotDataSize_4d82c,
    internal_kSlotDataSize_e5c4a, internal_op_sub_T_T_030b3, internal_op_sub_T_T_db621,
};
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
pub unsafe fn __partial_sort_impl_1654(
    __first: *mut FastIterateArray_Entry,
    __middle: *mut FastIterateArray_Entry,
    __last: *mut FastIterateArray_Entry,
    __comp: *mut FastIterateArray_Lambda,
) -> *mut FastIterateArray_Entry {
    if __first == __middle {
        return _IterOps__ClassicAlgPolicy::next::<*mut FastIterateArray_Entry>(__middle, __last);
    }
    __make_heap_7a33(__first, __middle, __comp);
    let len: isize = rt::ptr_diff(__middle, __first);
    let mut i = __middle;
    while i != __last {
        if FastIterateArray_Lambda::call(__comp, *i, *__first) {
            _IterOps__ClassicAlgPolicy::__Cr_iter_swap_T_T_137_4c9b5::<FastIterateArray_Entry>(i, __first);
            __sift_down_cb2b(__first, __comp, len, 0);
        }
        i = i.add(1);
    }
    __sort_heap_9ebb(__first, __middle, __comp);
    i
}

#[inline]
pub unsafe fn __partial_sort_impl_2345(
    __first: __deque_iterator_31f5,
    __middle: __deque_iterator_31f5,
    __last: __deque_iterator_31f5,
    __comp: *mut OptimizingCompileOutputQueue_InstallGeneratedBuiltins_Lambda,
) -> __deque_iterator_31f5 {
    if __Cr_op_eq_T_T_4611b::<*mut TurbofanCompilationJob>(__first, __middle) {
        return _IterOps__ClassicAlgPolicy::next::<__deque_iterator_31f5>(__middle, __last);
    }
    __make_heap_dfe8(__first, __middle, __comp);
    let len = __Cr_op_sub_T_T_f510f::<*mut TurbofanCompilationJob, 64>(__middle, __first);
    let mut i = __middle;
    while !__Cr_op_eq_T_T_4611b::<*mut TurbofanCompilationJob>(i, __last) {
        if OptimizingCompileOutputQueue_InstallGeneratedBuiltins_Lambda::call(
            __comp,
            *i.op_deref(),
            *__first.op_deref(),
        ) {
            _IterOps__ClassicAlgPolicy::__Cr_iter_swap_T_T_137_a90ff::<TurbofanCompilationJob>(i, __first);
            __sift_down_2315(__first, __comp, len, 0);
        }
        __deque_iterator_31f5::__Cr_op_inc_f0405::<64>(&raw mut i);
    }
    __sort_heap_af00(__first, __middle, __comp);
    i
}

#[inline]
pub unsafe fn __partial_sort_impl_26db(
    __first: __deque_iterator_933d,
    __middle: __deque_iterator_933d,
    __last: __deque_iterator_933d,
    __comp: *mut CodeGenerator_AssembleCode_Lambda,
) -> __deque_iterator_933d {
    if __Cr_op_eq_T_T_4611b::<*mut DeoptimizationExit>(__first, __middle) {
        return _IterOps__ClassicAlgPolicy::next::<__deque_iterator_933d>(__middle, __last);
    }
    __make_heap_1952(__first, __middle, __comp);
    let len = __Cr_op_sub_T_T_f510f::<*mut DeoptimizationExit, 64>(__middle, __first);
    let mut i = __middle;
    while !__Cr_op_eq_T_T_4611b::<*mut DeoptimizationExit>(i, __last) {
        if CodeGenerator_AssembleCode_Lambda::call(__comp, *i.op_deref(), *__first.op_deref()) {
            _IterOps__ClassicAlgPolicy::__Cr_iter_swap_T_T_137_a90ff::<DeoptimizationExit>(i, __first);
            __sift_down_d88d(__first, __comp, len, 0);
        }
        __deque_iterator_933d::__Cr_op_inc_f0405::<64>(&raw mut i);
    }
    __sort_heap_1b8f(__first, __middle, __comp);
    i
}

#[inline]
pub unsafe fn __partial_sort_impl_c61b(
    __first: *mut *const TemplateHashMapEntry_d008,
    __middle: *mut *const TemplateHashMapEntry_d008,
    __last: *mut *const TemplateHashMapEntry_d008,
    __comp: *mut PendingDependencies_InstallAllPredictable_Lambda,
) -> *mut *const TemplateHashMapEntry_d008 {
    if __first == __middle {
        return _IterOps__ClassicAlgPolicy::next::<*mut *const TemplateHashMapEntry_d008>(__middle, __last);
    }
    __make_heap_0329(__first, __middle, __comp);
    let len: isize = rt::ptr_diff(__middle, __first);
    let mut i = __middle;
    while i != __last {
        if PendingDependencies_InstallAllPredictable_Lambda::call(__comp, *i, *__first) {
            _IterOps__ClassicAlgPolicy::__Cr_iter_swap_T_T_137_4c9b5::<*const TemplateHashMapEntry_d008>(i, __first);
            __sift_down_b235(__first, __comp, len, 0);
        }
        i = i.add(1);
    }
    __sort_heap_8ba2(__first, __middle, __comp);
    i
}

#[inline]
pub unsafe fn __partial_sort_impl_6f12(
    __first: *mut i32,
    __middle: *mut i32,
    __last: *mut i32,
    __comp: *mut GraphBuilder_Run_Lambda,
) -> *mut i32 {
    if __first == __middle {
        return _IterOps__ClassicAlgPolicy::next::<*mut i32>(__middle, __last);
    }
    __make_heap_2058(__first, __middle, __comp);
    let len: isize = rt::ptr_diff(__middle, __first);
    let mut i = __middle;
    while i != __last {
        if GraphBuilder_Run_Lambda::call(__comp, *i as usize, *__first as usize) {
            _IterOps__ClassicAlgPolicy::__Cr_iter_swap_T_T_137_4c9b5::<i32>(i, __first);
            __sift_down_2a39(__first, __comp, len, 0);
        }
        i = i.add(1);
    }
    __sort_heap_342a(__first, __middle, __comp);
    i
}

#[inline]
pub unsafe fn __partial_sort_impl_3d14(
    __first: *mut pair<usize, u32>,
    __middle: *mut pair<usize, u32>,
    __last: *mut pair<usize, u32>,
    __comp: *mut op_shl_Lambda_307,
) -> *mut pair<usize, u32> {
    if __first == __middle {
        return _IterOps__ClassicAlgPolicy::next::<*mut pair<usize, u32>>(__middle, __last);
    }
    __make_heap_6844(__first, __middle, __comp);
    let len: isize = rt::ptr_diff(__middle, __first);
    let mut i = __middle;
    while i != __last {
        if op_shl_Lambda_307::call(__comp, *i, *__first) {
            _IterOps__ClassicAlgPolicy::__Cr_iter_swap_T_T_137_807f5::<usize, u32>(i, __first);
            __sift_down_d132(__first, __comp, len, 0);
        }
        i = i.add(1);
    }
    __sort_heap_deff(__first, __middle, __comp);
    i
}

#[inline]
pub unsafe fn __partial_sort_impl_f738(
    __first: *mut pair<*const rt::c_void, *const rt::c_void>,
    __middle: *mut pair<*const rt::c_void, *const rt::c_void>,
    __last: *mut pair<*const rt::c_void, *const rt::c_void>,
    __comp: *mut TracedHandles_GetNodeBounds_Lambda,
) -> *mut pair<*const rt::c_void, *const rt::c_void> {
    if __first == __middle {
        return _IterOps__ClassicAlgPolicy::next::<*mut pair<*const rt::c_void, *const rt::c_void>>(__middle, __last);
    }
    __make_heap_dbe7(__first, __middle, __comp);
    let len: isize = rt::ptr_diff(__middle, __first);
    let mut i = __middle;
    while i != __last {
        if TracedHandles_GetNodeBounds_Lambda::call_b8ca(__comp, *i, *__first) {
            _IterOps__ClassicAlgPolicy::__Cr_iter_swap_T_T_137_807f5::<*const rt::c_void, *const rt::c_void>(
                i, __first,
            );
            __sift_down_6130(__first, __comp, len, 0);
        }
        i = i.add(1);
    }
    __sort_heap_9ee5(__first, __middle, __comp);
    i
}

#[inline]
pub unsafe fn __partial_sort_impl_08d3(
    __first: *mut *mut BasePage,
    __middle: *mut *mut BasePage,
    __last: *mut *mut BasePage,
    __comp: *mut PrepareForSweepVisitor_VisitNormalPageSpace_Lambda_927,
) -> *mut *mut BasePage {
    if __first == __middle {
        return _IterOps__ClassicAlgPolicy::next::<*mut *mut BasePage>(__middle, __last);
    }
    __make_heap_7c34(__first, __middle, __comp);
    let len: isize = rt::ptr_diff(__middle, __first);
    let mut i = __middle;
    while i != __last {
        if PrepareForSweepVisitor_VisitNormalPageSpace_Lambda_927::call(__comp, *i, *__first) {
            _IterOps__ClassicAlgPolicy::__Cr_iter_swap_T_T_137_4c9b5::<*mut BasePage>(i, __first);
            __sift_down_f75a(__first, __comp, len, 0);
        }
        i = i.add(1);
    }
    __sort_heap_e6de(__first, __middle, __comp);
    i
}

#[inline]
pub unsafe fn __partial_sort_impl_0a73(
    __first: *mut pair<usize, *mut NormalPage>,
    __middle: *mut pair<usize, *mut NormalPage>,
    __last: *mut pair<usize, *mut NormalPage>,
    __comp: *mut MarkCompactCollector_CollectEvacuationCandidates_Lambda,
) -> *mut pair<usize, *mut NormalPage> {
    if __first == __middle {
        return _IterOps__ClassicAlgPolicy::next::<*mut pair<usize, *mut NormalPage>>(__middle, __last);
    }
    __make_heap_f7d7(__first, __middle, __comp);
    let len: isize = rt::ptr_diff(__middle, __first);
    let mut i = __middle;
    while i != __last {
        if MarkCompactCollector_CollectEvacuationCandidates_Lambda::call(__comp, *i, *__first) {
            _IterOps__ClassicAlgPolicy::__Cr_iter_swap_T_T_137_807f5::<usize, *mut NormalPage>(i, __first);
            __sift_down_1a4c(__first, __comp, len, 0);
        }
        i = i.add(1);
    }
    __sort_heap_8f6b(__first, __middle, __comp);
    i
}

#[inline]
pub unsafe fn __partial_sort_impl_eedd(
    __first: *mut ObjectStats_ObjectData,
    __middle: *mut ObjectStats_ObjectData,
    __last: *mut ObjectStats_ObjectData,
    __comp: *mut ObjectStats_PrintJSON_Lambda_call_vector_ObjectData_Lambda,
) -> *mut ObjectStats_ObjectData {
    if __first == __middle {
        return _IterOps__ClassicAlgPolicy::next::<*mut ObjectStats_ObjectData>(__middle, __last);
    }
    __make_heap_bf05(__first, __middle, __comp);
    let len: isize = rt::ptr_diff(__middle, __first);
    let mut i = __middle;
    while i != __last {
        if ObjectStats_PrintJSON_Lambda_call_vector_ObjectData_Lambda::call(__comp, i, __first) {
            _IterOps__ClassicAlgPolicy::__Cr_iter_swap_T_T_137_4c9b5::<ObjectStats_ObjectData>(i, __first);
            __sift_down_58f0(__first, __comp, len, 0);
        }
        i = i.add(1);
    }
    __sort_heap_4405(__first, __middle, __comp);
    i
}

#[inline]
pub unsafe fn __partial_sort_impl_66e2(
    __first: *mut *mut ControlNode,
    __middle: *mut *mut ControlNode,
    __last: *mut *mut ControlNode,
    __comp: *mut HighestPostDominatingHole_16_Lambda,
) -> *mut *mut ControlNode {
    if __first == __middle {
        return _IterOps__ClassicAlgPolicy::next::<*mut *mut ControlNode>(__middle, __last);
    }
    __make_heap_86ba(__first, __middle, __comp);
    let len: isize = rt::ptr_diff(__middle, __first);
    let mut i = __middle;
    while i != __last {
        if HighestPostDominatingHole_16_Lambda::call(__comp, *i, *__first) {
            _IterOps__ClassicAlgPolicy::__Cr_iter_swap_T_T_137_4c9b5::<*mut ControlNode>(i, __first);
            __sift_down_8bfe(__first, __comp, len, 0);
        }
        i = i.add(1);
    }
    __sort_heap_b63d(__first, __middle, __comp);
    i
}

#[inline]
pub unsafe fn __partial_sort_impl_8ff6(
    __first: AtomicSlot,
    __middle: AtomicSlot,
    __last: AtomicSlot,
    __comp: *mut SortIndices_Lambda,
) -> AtomicSlot {
    if __first.base.op_eq(__middle.base) {
        return _IterOps__ClassicAlgPolicy::next::<AtomicSlot>(__middle, __last);
    }
    __make_heap_719a(__first, __middle, __comp);
    let len = op_sub(__middle, __first);
    let mut i = __middle;
    while i.base.op_ne(__last.base) {
        if SortIndices_Lambda::call(__comp, i.op_deref().to_u32(), __first.op_deref().to_u32()) {
            _IterOps__ClassicAlgPolicy::iter_swap_AtomicSlot_ref(i, __first);
            __sift_down_d386(__first, __comp, len, 0);
        }
        SlotBase_AtomicSlot_u32_4::op_inc::<{ internal_kSlotDataSize_4d82c }>(
            &raw mut i as *mut SlotBase_AtomicSlot_u32_4,
        );
    }
    __sort_heap_a666(__first, __middle, __comp);
    i
}

#[inline]
pub unsafe fn __partial_sort_impl_5ec7(
    __first: *mut Handle<String_>,
    __middle: *mut Handle<String_>,
    __last: *mut Handle<String_>,
    __comp: *mut Module_GetModuleNamespace_Lambda,
) -> *mut Handle<String_> {
    if __first == __middle {
        return _IterOps__ClassicAlgPolicy::next::<*mut Handle<String_>>(__middle, __last);
    }
    __make_heap_d307(__first, __middle, __comp);
    let len: isize = rt::ptr_diff(__middle, __first);
    let mut i = __middle;
    while i != __last {
        if Module_GetModuleNamespace_Lambda::call(__comp, *i, *__first) {
            _IterOps__ClassicAlgPolicy::__Cr_iter_swap_T_T_137_4c9b5::<Handle<String_>>(i, __first);
            __sift_down_216b(__first, __comp, len, 0);
        }
        i = i.add(1);
    }
    __sort_heap_6af5(__first, __middle, __comp);
    i
}

#[inline]
pub unsafe fn __partial_sort_impl_4b0b(
    __first: *mut *mut Variable,
    __middle: *mut *mut Variable,
    __last: *mut *mut Variable,
    __comp: *mut CollectScopeTree_Lambda,
) -> *mut *mut Variable {
    if __first == __middle {
        return _IterOps__ClassicAlgPolicy::next::<*mut *mut Variable>(__middle, __last);
    }
    __make_heap_fc5c(__first, __middle, __comp);
    let len: isize = rt::ptr_diff(__middle, __first);
    let mut i = __middle;
    while i != __last {
        if CollectScopeTree_Lambda::call(__comp, *i, *__first) {
            _IterOps__ClassicAlgPolicy::__Cr_iter_swap_T_T_137_4c9b5::<*mut Variable>(i, __first);
            __sift_down_8bfc(__first, __comp, len, 0);
        }
        i = i.add(1);
    }
    __sort_heap_8139(__first, __middle, __comp);
    i
}

#[inline]
pub unsafe fn __partial_sort_impl_53b5(
    __first: __wrap_iter<*mut u32>,
    __middle: __wrap_iter<*mut u32>,
    __last: __wrap_iter<*mut u32>,
    __comp: *mut Serializer_OptimizeBackReferences_Lambda,
) -> __wrap_iter<*mut u32> {
    if __Cr_op_eq_T_T_bc68b::<u32>(__first, __middle) {
        return _IterOps__ClassicAlgPolicy::next::<__wrap_iter<*mut u32>>(__middle, __last);
    }
    __make_heap_5d5e(__first, __middle, __comp);
    let len = __Cr_op_sub_T_T_218_cf9af::<u32>(__middle, __first);
    let mut i = __middle;
    while !__Cr_op_eq_T_T_bc68b::<u32>(i, __last) {
        if Serializer_OptimizeBackReferences_Lambda::call(__comp, *i.op_deref(), *__first.op_deref()) {
            _IterOps__ClassicAlgPolicy::__Cr_iter_swap_T_T_137_0f5dd::<u32>(i, __first);
            __sift_down_004a(__first, __comp, len, 0);
        }
        __wrap_iter::<*mut u32>::__Cr_op_inc_0be8d(&raw mut i);
    }
    __sort_heap_8698(__first, __middle, __comp);
    i
}

#[inline]
pub unsafe fn __partial_sort_impl_57c3(
    __first: *mut *mut Cluster,
    __middle: *mut *mut Cluster,
    __last: *mut *mut Cluster,
    __comp: *mut BuiltinsSorter_SortClusters_Lambda_144,
) -> *mut *mut Cluster {
    if __first == __middle {
        return _IterOps__ClassicAlgPolicy::next::<*mut *mut Cluster>(__middle, __last);
    }
    __make_heap_ab80(__first, __middle, __comp);
    let len: isize = rt::ptr_diff(__middle, __first);
    let mut i = __middle;
    while i != __last {
        if BuiltinsSorter_SortClusters_Lambda_144::call(__comp, *i, *__first) {
            _IterOps__ClassicAlgPolicy::__Cr_iter_swap_T_T_137_4c9b5::<*mut Cluster>(i, __first);
            __sift_down_5cb0(__first, __comp, len, 0);
        }
        i = i.add(1);
    }
    __sort_heap_e27f(__first, __middle, __comp);
    i
}

#[inline]
pub unsafe fn __partial_sort_impl_42f0(
    __first: *mut BuiltinsSorter_BuiltinDensitySlot,
    __middle: *mut BuiltinsSorter_BuiltinDensitySlot,
    __last: *mut BuiltinsSorter_BuiltinDensitySlot,
    __comp: *mut BuiltinsSorter_InitializeClusters_Lambda,
) -> *mut BuiltinsSorter_BuiltinDensitySlot {
    if __first == __middle {
        return _IterOps__ClassicAlgPolicy::next::<*mut BuiltinsSorter_BuiltinDensitySlot>(__middle, __last);
    }
    __make_heap_2df6(__first, __middle, __comp);
    let len: isize = rt::ptr_diff(__middle, __first);
    let mut i = __middle;
    while i != __last {
        if BuiltinsSorter_InitializeClusters_Lambda::call(__comp, *i, *__first) {
            _IterOps__ClassicAlgPolicy::__Cr_iter_swap_T_T_137_4c9b5::<BuiltinsSorter_BuiltinDensitySlot>(i, __first);
            __sift_down_7ba9(__first, __comp, len, 0);
        }
        i = i.add(1);
    }
    __sort_heap_1011(__first, __middle, __comp);
    i
}

#[inline]
pub unsafe fn __partial_sort_impl_0b25(
    __first: *mut LiftoffStackSlots_Slot,
    __middle: *mut LiftoffStackSlots_Slot,
    __last: *mut LiftoffStackSlots_Slot,
    __comp: *mut LiftoffStackSlots_SortInPushOrder_Lambda,
) -> *mut LiftoffStackSlots_Slot {
    if __first == __middle {
        return _IterOps__ClassicAlgPolicy::next::<*mut LiftoffStackSlots_Slot>(__middle, __last);
    }
    __make_heap_6819(__first, __middle, __comp);
    let len: isize = rt::ptr_diff(__middle, __first);
    let mut i = __middle;
    while i != __last {
        if LiftoffStackSlots_SortInPushOrder_Lambda::call(__comp, i, __first) {
            _IterOps__ClassicAlgPolicy::__Cr_iter_swap_T_T_137_4c9b5::<LiftoffStackSlots_Slot>(i, __first);
            __sift_down_ddd2(__first, __comp, len, 0);
        }
        i = i.add(1);
    }
    __sort_heap_4552(__first, __middle, __comp);
    i
}

#[inline]
pub unsafe fn __partial_sort_impl_b96e(
    __first: *mut unique_ptr_WasmCode,
    __middle: *mut unique_ptr_WasmCode,
    __last: *mut unique_ptr_WasmCode,
    __comp: *mut NativeModule_TransferNewOwnedCodeLocked_Lambda,
) -> *mut unique_ptr_WasmCode {
    if __first == __middle {
        return _IterOps__ClassicAlgPolicy::next::<*mut unique_ptr_WasmCode>(__middle, __last);
    }
    __make_heap_ed26(__first, __middle, __comp);
    let len: isize = rt::ptr_diff(__middle, __first);
    let mut i = __middle;
    while i != __last {
        if NativeModule_TransferNewOwnedCodeLocked_Lambda::call(__comp, *i, *__first) {
            _IterOps__ClassicAlgPolicy::iter_swap_unique_ptr_WasmCode_ptr_ref(i, __first);
            __sift_down_0398(__first, __comp, len, 0);
        }
        i = i.add(1);
    }
    __sort_heap_5dba(__first, __middle, __comp);
    i
}

#[inline]
pub unsafe fn __partial_sort_impl_56db(
    __first: *mut u32,
    __middle: *mut u32,
    __last: *mut u32,
    __comp: *mut ExternalReferenceList_ctor_Lambda,
) -> *mut u32 {
    if __first == __middle {
        return _IterOps__ClassicAlgPolicy::next::<*mut u32>(__middle, __last);
    }
    __make_heap_06e3(__first, __middle, __comp);
    let len: isize = rt::ptr_diff(__middle, __first);
    let mut i = __middle;
    while i != __last {
        if ExternalReferenceList_ctor_Lambda::call(__comp, *i, *__first) {
            _IterOps__ClassicAlgPolicy::__Cr_iter_swap_T_T_137_4c9b5::<u32>(i, __first);
            __sift_down_470e(__first, __comp, len, 0);
        }
        i = i.add(1);
    }
    __sort_heap_9e72(__first, __middle, __comp);
    i
}

#[inline]
pub unsafe fn __partial_sort_impl_WasmCode_ptr_ptr<T: Copy>(
    __first: *mut *mut WasmCode,
    __middle: *mut *mut WasmCode,
    __last: *mut *mut WasmCode,
    __comp: *mut WasmWrapperCache_Free_Lambda<T>,
) -> *mut *mut WasmCode {
    if __first == __middle {
        return _IterOps__ClassicAlgPolicy::next::<*mut *mut WasmCode>(__middle, __last);
    }
    __make_heap_WasmCode_ptr_ptr::<T>(__first, __middle, __comp);
    let len: isize = rt::ptr_diff(__middle, __first);
    let mut i = __middle;
    while i != __last {
        if WasmWrapperCache_Free_Lambda::<T>::call(__comp, *i, *__first) {
            _IterOps__ClassicAlgPolicy::__Cr_iter_swap_T_T_137_4c9b5::<*mut WasmCode>(i, __first);
            __sift_down_WasmCode_ptr_ptr::<T>(__first, __comp, len, 0);
        }
        i = i.add(1);
    }
    __sort_heap_WasmCode_ptr_ptr::<T>(__first, __middle, __comp);
    i
}

#[inline]
pub unsafe fn __Cr___partial_sort_impl_T_T_T_fn_ref_35_ad2bb<T: Copy>(
    __first: *mut T,
    __middle: *mut T,
    __last: *mut T,
    __comp: *mut Option<unsafe fn(*const T, *const T) -> bool>,
) -> *mut T {
    if __first == __middle {
        return _IterOps__ClassicAlgPolicy::next::<*mut T>(__middle, __last);
    }
    __Cr___make_heap_T_T_fn_ref_33_a6ffd::<T>(__first, __middle, __comp);
    let len: isize = rt::ptr_diff(__middle, __first);
    let mut i = __middle;
    while i != __last {
        if rt::known(*__comp)(i, __first) {
            _IterOps__ClassicAlgPolicy::__Cr_iter_swap_T_T_137_4c9b5::<T>(i, __first);
            __Cr___sift_down_T_fn_ref_isize_isize_29_11d4b::<T>(__first, __comp, len, 0);
        }
        i = i.add(1);
    }
    __Cr___sort_heap_T_T_fn_ref_34_3e5d9::<T>(__first, __middle, __comp);
    i
}

#[inline]
pub unsafe fn __partial_sort_impl_8b9e(
    __first: *mut BreakLocation,
    __middle: *mut BreakLocation,
    __last: *mut BreakLocation,
    __comp: *mut Option<unsafe fn(*const BreakLocation, *const BreakLocation) -> bool>,
) -> *mut BreakLocation {
    if __first == __middle {
        return _IterOps__ClassicAlgPolicy::next::<*mut BreakLocation>(__middle, __last);
    }
    __make_heap_4709(__first, __middle, __comp);
    let len: isize = rt::ptr_diff(__middle, __first);
    let mut i = __middle;
    while i != __last {
        if rt::known(*__comp)(i, __first) {
            _IterOps__ClassicAlgPolicy::iter_swap_BreakLocation_ptr_ref(i, __first);
            __sift_down_2584(__first, __comp, len, 0);
        }
        i = i.add(1);
    }
    __sort_heap_9a4a(__first, __middle, __comp);
    i
}

#[inline]
pub unsafe fn __Cr___partial_sort_impl_T_T_T_fn_ref_35_141c7<T: Copy>(
    __first: *mut *mut T,
    __middle: *mut *mut T,
    __last: *mut *mut T,
    __comp: *mut Option<unsafe fn(*const T, *const T) -> bool>,
) -> *mut *mut T {
    if __first == __middle {
        return _IterOps__ClassicAlgPolicy::next::<*mut *mut T>(__middle, __last);
    }
    __Cr___make_heap_T_T_fn_ref_33_dd7bd::<T>(__first, __middle, __comp);
    let len: isize = rt::ptr_diff(__middle, __first);
    let mut i = __middle;
    while i != __last {
        if rt::known(*__comp)(*i, *__first) {
            _IterOps__ClassicAlgPolicy::__Cr_iter_swap_T_T_137_4c9b5::<*mut T>(i, __first);
            __Cr___sift_down_T_fn_ref_isize_isize_29_c9ee7::<T>(__first, __comp, len, 0);
        }
        i = i.add(1);
    }
    __Cr___sort_heap_T_T_fn_ref_34_49881::<T>(__first, __middle, __comp);
    i
}

#[inline]
pub unsafe fn __Cr___partial_sort_impl_T_T_T_fn_ref_35_dee8b<T: Copy>(
    __first: *mut T,
    __middle: *mut T,
    __last: *mut T,
    __comp: *mut Option<unsafe fn(T, T) -> bool>,
) -> *mut T {
    if __first == __middle {
        return _IterOps__ClassicAlgPolicy::next::<*mut T>(__middle, __last);
    }
    __Cr___make_heap_T_T_fn_ref_33_0bff5::<T>(__first, __middle, __comp);
    let len: isize = rt::ptr_diff(__middle, __first);
    let mut i = __middle;
    while i != __last {
        if rt::known(*__comp)(*i, *__first) {
            _IterOps__ClassicAlgPolicy::__Cr_iter_swap_T_T_137_4c9b5::<T>(i, __first);
            __Cr___sift_down_T_fn_ref_isize_isize_29_74495::<T>(__first, __comp, len, 0);
        }
        i = i.add(1);
    }
    __Cr___sort_heap_T_T_fn_ref_34_5b757::<T>(__first, __middle, __comp);
    i
}

#[inline]
pub unsafe fn __partial_sort_impl_a819(
    __first: UnalignedSlot<f64>,
    __middle: UnalignedSlot<f64>,
    __last: UnalignedSlot<f64>,
    __comp: *mut Option<unsafe fn(f64, f64) -> bool>,
) -> UnalignedSlot<f64> {
    if __first.base.op_eq(__middle.base) {
        return _IterOps__ClassicAlgPolicy::next::<UnalignedSlot<f64>>(__middle, __last);
    }
    __make_heap_c1fd(__first, __middle, __comp);
    let len = internal_op_sub_T_T_db621::<f64>(__middle, __first);
    let mut i = __middle;
    while i.base.op_ne(__last.base) {
        if rt::known(*__comp)(i.op_deref().to_f64(), __first.op_deref().to_f64()) {
            _IterOps__ClassicAlgPolicy::__Cr_iter_swap_T_T_137_ec7a1::<f64>(i, __first);
            __sift_down_1a0d(__first, __comp, len, 0);
        }
        SlotBase_UnalignedSlot_f64_f64_1::op_inc::<{ SlotBase_UnalignedSlot_f64_f64_1::internal_kSlotDataSize_ae627 }>(
            &raw mut i as *mut SlotBase_UnalignedSlot_f64_f64_1,
        );
    }
    __sort_heap_022d(__first, __middle, __comp);
    i
}

#[inline]
pub unsafe fn __partial_sort_impl_8870(
    __first: UnalignedSlot<f32>,
    __middle: UnalignedSlot<f32>,
    __last: UnalignedSlot<f32>,
    __comp: *mut Option<unsafe fn(f32, f32) -> bool>,
) -> UnalignedSlot<f32> {
    if __first.base.op_eq(__middle.base) {
        return _IterOps__ClassicAlgPolicy::next::<UnalignedSlot<f32>>(__middle, __last);
    }
    __make_heap_a23f(__first, __middle, __comp);
    let len = internal_op_sub_T_T_db621::<f32>(__middle, __first);
    let mut i = __middle;
    while i.base.op_ne(__last.base) {
        if rt::known(*__comp)(i.op_deref().to_f32(), __first.op_deref().to_f32()) {
            _IterOps__ClassicAlgPolicy::__Cr_iter_swap_T_T_137_ec7a1::<f32>(i, __first);
            __sift_down_5c7d(__first, __comp, len, 0);
        }
        SlotBase_UnalignedSlot_f32_f32_1::op_inc::<{ SlotBase_UnalignedSlot_f32_f32_1::internal_kSlotDataSize_f0f00 }>(
            &raw mut i as *mut SlotBase_UnalignedSlot_f32_f32_1,
        );
    }
    __sort_heap_2083(__first, __middle, __comp);
    i
}

#[inline]
pub unsafe fn __partial_sort_impl_67c8(
    __first: UnalignedSlot<i32>,
    __middle: UnalignedSlot<i32>,
    __last: UnalignedSlot<i32>,
    __comp: *mut Option<unsafe fn(i32, i32) -> bool>,
) -> UnalignedSlot<i32> {
    if __first.base.op_eq(__middle.base) {
        return _IterOps__ClassicAlgPolicy::next::<UnalignedSlot<i32>>(__middle, __last);
    }
    __make_heap_c0a1(__first, __middle, __comp);
    let len = internal_op_sub_T_T_db621::<i32>(__middle, __first);
    let mut i = __middle;
    while i.base.op_ne(__last.base) {
        if rt::known(*__comp)(i.op_deref().to_i32(), __first.op_deref().to_i32()) {
            _IterOps__ClassicAlgPolicy::__Cr_iter_swap_T_T_137_ec7a1::<i32>(i, __first);
            __sift_down_1075(__first, __comp, len, 0);
        }
        SlotBase_UnalignedSlot_i32_i32_1::op_inc::<{ SlotBase_UnalignedSlot_i32_i32_1::internal_kSlotDataSize_7e47e }>(
            &raw mut i as *mut SlotBase_UnalignedSlot_i32_i32_1,
        );
    }
    __sort_heap_cccf(__first, __middle, __comp);
    i
}

#[inline]
pub unsafe fn __partial_sort_impl_54d8(
    __first: UnalignedSlot<isize>,
    __middle: UnalignedSlot<isize>,
    __last: UnalignedSlot<isize>,
    __comp: *mut Option<unsafe fn(isize, isize) -> bool>,
) -> UnalignedSlot<isize> {
    if __first.base.op_eq(__middle.base) {
        return _IterOps__ClassicAlgPolicy::next::<UnalignedSlot<isize>>(__middle, __last);
    }
    __make_heap_5f7d(__first, __middle, __comp);
    let len = internal_op_sub_T_T_db621::<isize>(__middle, __first);
    let mut i = __middle;
    while i.base.op_ne(__last.base) {
        if rt::known(*__comp)(i.op_deref().to_isize(), __first.op_deref().to_isize()) {
            _IterOps__ClassicAlgPolicy::__Cr_iter_swap_T_T_137_ec7a1::<isize>(i, __first);
            __sift_down_bf2b(__first, __comp, len, 0);
        }
        SlotBase_UnalignedSlot_isize_isize_1::op_inc::<
            { SlotBase_UnalignedSlot_isize_isize_1::internal_kSlotDataSize_5a2a7 },
        >(&raw mut i as *mut SlotBase_UnalignedSlot_isize_isize_1);
    }
    __sort_heap_08a4(__first, __middle, __comp);
    i
}

#[inline]
pub unsafe fn __partial_sort_impl_ce28(
    __first: UnalignedSlot<i16>,
    __middle: UnalignedSlot<i16>,
    __last: UnalignedSlot<i16>,
    __comp: *mut Option<unsafe fn(i16, i16) -> bool>,
) -> UnalignedSlot<i16> {
    if __first.base.op_eq(__middle.base) {
        return _IterOps__ClassicAlgPolicy::next::<UnalignedSlot<i16>>(__middle, __last);
    }
    __make_heap_49ce(__first, __middle, __comp);
    let len = internal_op_sub_T_T_db621::<i16>(__middle, __first);
    let mut i = __middle;
    while i.base.op_ne(__last.base) {
        if rt::known(*__comp)(i.op_deref().to_i16(), __first.op_deref().to_i16()) {
            _IterOps__ClassicAlgPolicy::__Cr_iter_swap_T_T_137_ec7a1::<i16>(i, __first);
            __sift_down_9dd5(__first, __comp, len, 0);
        }
        SlotBase_UnalignedSlot_i16_i16_1::op_inc::<{ SlotBase_UnalignedSlot_i16_i16_1::internal_kSlotDataSize_76c95 }>(
            &raw mut i as *mut SlotBase_UnalignedSlot_i16_i16_1,
        );
    }
    __sort_heap_8448(__first, __middle, __comp);
    i
}

#[inline]
pub unsafe fn __partial_sort_impl_7995(
    __first: UnalignedSlot<i8>,
    __middle: UnalignedSlot<i8>,
    __last: UnalignedSlot<i8>,
    __comp: *mut Option<unsafe fn(i8, i8) -> bool>,
) -> UnalignedSlot<i8> {
    if __first.base.op_eq(__middle.base) {
        return _IterOps__ClassicAlgPolicy::next::<UnalignedSlot<i8>>(__middle, __last);
    }
    __make_heap_624e(__first, __middle, __comp);
    let len = internal_op_sub_T_T_030b3::<i8>(__middle, __first);
    let mut i = __middle;
    while i.base.op_ne(__last.base) {
        if rt::known(*__comp)(i.op_deref().to_i8(), __first.op_deref().to_i8()) {
            _IterOps__ClassicAlgPolicy::__Cr_iter_swap_T_T_137_ec7a1::<i8>(i, __first);
            __sift_down_464c(__first, __comp, len, 0);
        }
        SlotBase_UnalignedSlot_i8_i8_1::op_inc::<{ SlotBase_UnalignedSlot_i8_i8_1::internal_kSlotDataSize_3de14 }>(
            &raw mut i as *mut SlotBase_UnalignedSlot_i8_i8_1,
        );
    }
    __sort_heap_1477(__first, __middle, __comp);
    i
}

#[inline]
pub unsafe fn __partial_sort_impl_5fb3(
    __first: UnalignedSlot<u8>,
    __middle: UnalignedSlot<u8>,
    __last: UnalignedSlot<u8>,
    __comp: *mut Option<unsafe fn(u8, u8) -> bool>,
) -> UnalignedSlot<u8> {
    if __first.base.op_eq(__middle.base) {
        return _IterOps__ClassicAlgPolicy::next::<UnalignedSlot<u8>>(__middle, __last);
    }
    __make_heap_cc2a(__first, __middle, __comp);
    let len = internal_op_sub_T_T_030b3::<u8>(__middle, __first);
    let mut i = __middle;
    while i.base.op_ne(__last.base) {
        if rt::known(*__comp)(i.op_deref().to_u8(), __first.op_deref().to_u8()) {
            _IterOps__ClassicAlgPolicy::__Cr_iter_swap_T_T_137_ec7a1::<u8>(i, __first);
            __sift_down_d169(__first, __comp, len, 0);
        }
        SlotBase_UnalignedSlot_u8_u8_1::op_inc::<{ SlotBase_UnalignedSlot_u8_u8_1::internal_kSlotDataSize_c4851 }>(
            &raw mut i as *mut SlotBase_UnalignedSlot_u8_u8_1,
        );
    }
    __sort_heap_11fa(__first, __middle, __comp);
    i
}

#[inline]
pub unsafe fn __partial_sort_impl_aea6(
    __first: UnalignedSlot<u32>,
    __middle: UnalignedSlot<u32>,
    __last: UnalignedSlot<u32>,
    __comp: *mut Option<unsafe fn(u32, u32) -> bool>,
) -> UnalignedSlot<u32> {
    if __first.base.op_eq(__middle.base) {
        return _IterOps__ClassicAlgPolicy::next::<UnalignedSlot<u32>>(__middle, __last);
    }
    __make_heap_93c3(__first, __middle, __comp);
    let len = internal_op_sub_T_T_db621::<u32>(__middle, __first);
    let mut i = __middle;
    while i.base.op_ne(__last.base) {
        if rt::known(*__comp)(i.op_deref().to_u32(), __first.op_deref().to_u32()) {
            _IterOps__ClassicAlgPolicy::__Cr_iter_swap_T_T_137_ec7a1::<u32>(i, __first);
            __sift_down_94f7(__first, __comp, len, 0);
        }
        SlotBase_UnalignedSlot_u32_u32_1::op_inc::<{ internal_kSlotDataSize_4d82c }>(
            &raw mut i as *mut SlotBase_UnalignedSlot_u32_u32_1,
        );
    }
    __sort_heap_03a8(__first, __middle, __comp);
    i
}

#[inline]
pub unsafe fn __partial_sort_impl_d8f1(
    __first: UnalignedSlot<usize>,
    __middle: UnalignedSlot<usize>,
    __last: UnalignedSlot<usize>,
    __comp: *mut Option<unsafe fn(usize, usize) -> bool>,
) -> UnalignedSlot<usize> {
    if __first.base.op_eq(__middle.base) {
        return _IterOps__ClassicAlgPolicy::next::<UnalignedSlot<usize>>(__middle, __last);
    }
    __make_heap_8b34(__first, __middle, __comp);
    let len = internal_op_sub_T_T_db621::<usize>(__middle, __first);
    let mut i = __middle;
    while i.base.op_ne(__last.base) {
        if rt::known(*__comp)(i.op_deref().to_usize(), __first.op_deref().to_usize()) {
            _IterOps__ClassicAlgPolicy::__Cr_iter_swap_T_T_137_ec7a1::<usize>(i, __first);
            __sift_down_3804(__first, __comp, len, 0);
        }
        SlotBase_UnalignedSlot_usize_usize_1::op_inc::<{ internal_kSlotDataSize_e5c4a }>(
            &raw mut i as *mut SlotBase_UnalignedSlot_usize_usize_1,
        );
    }
    __sort_heap_131c(__first, __middle, __comp);
    i
}

#[inline]
pub unsafe fn __partial_sort_impl_31f6(
    __first: *mut f64,
    __middle: *mut f64,
    __last: *mut f64,
    __comp: *mut Option<unsafe fn(u16, u16) -> bool>,
) -> *mut f64 {
    if __first == __middle {
        return _IterOps__ClassicAlgPolicy::next::<*mut f64>(__middle, __last);
    }
    __make_heap__ClassicAlgPolicy_fn_ref_f64_ptr(__first, __middle, __comp);
    let len: isize = rt::ptr_diff(__middle, __first);
    let mut i = __middle;
    while i != __last {
        if rt::known(*__comp)(rt::f64_to_u16(*i), rt::f64_to_u16(*__first)) {
            _IterOps__ClassicAlgPolicy::__Cr_iter_swap_T_T_137_4c9b5::<f64>(i, __first);
            __sift_down_59f4(__first, __comp, len, 0);
        }
        i = i.add(1);
    }
    __sort_heap__ClassicAlgPolicy_fn_ref_f64_ptr(__first, __middle, __comp);
    i
}

#[inline]
pub unsafe fn __partial_sort_impl_8f8b(
    __first: *mut f32,
    __middle: *mut f32,
    __last: *mut f32,
    __comp: *mut Option<unsafe fn(u16, u16) -> bool>,
) -> *mut f32 {
    if __first == __middle {
        return _IterOps__ClassicAlgPolicy::next::<*mut f32>(__middle, __last);
    }
    __make_heap__ClassicAlgPolicy_fn_ref_f32_ptr(__first, __middle, __comp);
    let len: isize = rt::ptr_diff(__middle, __first);
    let mut i = __middle;
    while i != __last {
        if rt::known(*__comp)(rt::f32_to_u16(*i), rt::f32_to_u16(*__first)) {
            _IterOps__ClassicAlgPolicy::__Cr_iter_swap_T_T_137_4c9b5::<f32>(i, __first);
            __sift_down_af0f(__first, __comp, len, 0);
        }
        i = i.add(1);
    }
    __sort_heap__ClassicAlgPolicy_fn_ref_f32_ptr(__first, __middle, __comp);
    i
}

#[inline]
pub unsafe fn __partial_sort_impl_dfa2(
    __first: *mut i32,
    __middle: *mut i32,
    __last: *mut i32,
    __comp: *mut Option<unsafe fn(u16, u16) -> bool>,
) -> *mut i32 {
    if __first == __middle {
        return _IterOps__ClassicAlgPolicy::next::<*mut i32>(__middle, __last);
    }
    __make_heap__ClassicAlgPolicy_fn_ref_i32_ptr(__first, __middle, __comp);
    let len: isize = rt::ptr_diff(__middle, __first);
    let mut i = __middle;
    while i != __last {
        if rt::known(*__comp)(*i as u16, *__first as u16) {
            _IterOps__ClassicAlgPolicy::__Cr_iter_swap_T_T_137_4c9b5::<i32>(i, __first);
            __sift_down_3361(__first, __comp, len, 0);
        }
        i = i.add(1);
    }
    __sort_heap__ClassicAlgPolicy_fn_ref_i32_ptr(__first, __middle, __comp);
    i
}

#[inline]
pub unsafe fn __partial_sort_impl_19ba(
    __first: *mut isize,
    __middle: *mut isize,
    __last: *mut isize,
    __comp: *mut Option<unsafe fn(u16, u16) -> bool>,
) -> *mut isize {
    if __first == __middle {
        return _IterOps__ClassicAlgPolicy::next::<*mut isize>(__middle, __last);
    }
    __make_heap_239c(__first, __middle, __comp);
    let len: isize = rt::ptr_diff(__middle, __first);
    let mut i = __middle;
    while i != __last {
        if rt::known(*__comp)(*i as u16, *__first as u16) {
            _IterOps__ClassicAlgPolicy::__Cr_iter_swap_T_T_137_4c9b5::<isize>(i, __first);
            __sift_down_11cc(__first, __comp, len, 0);
        }
        i = i.add(1);
    }
    __sort_heap_7889(__first, __middle, __comp);
    i
}

#[inline]
pub unsafe fn __partial_sort_impl_eb45(
    __first: *mut i16,
    __middle: *mut i16,
    __last: *mut i16,
    __comp: *mut Option<unsafe fn(u16, u16) -> bool>,
) -> *mut i16 {
    if __first == __middle {
        return _IterOps__ClassicAlgPolicy::next::<*mut i16>(__middle, __last);
    }
    __make_heap__ClassicAlgPolicy_fn_ref_i16_ptr(__first, __middle, __comp);
    let len: isize = rt::ptr_diff(__middle, __first);
    let mut i = __middle;
    while i != __last {
        if rt::known(*__comp)(*i as u16, *__first as u16) {
            _IterOps__ClassicAlgPolicy::__Cr_iter_swap_T_T_137_4c9b5::<i16>(i, __first);
            __sift_down_343b(__first, __comp, len, 0);
        }
        i = i.add(1);
    }
    __sort_heap__ClassicAlgPolicy_fn_ref_i16_ptr(__first, __middle, __comp);
    i
}

#[inline]
pub unsafe fn __partial_sort_impl_17c4(
    __first: *mut i8,
    __middle: *mut i8,
    __last: *mut i8,
    __comp: *mut Option<unsafe fn(u16, u16) -> bool>,
) -> *mut i8 {
    if __first == __middle {
        return _IterOps__ClassicAlgPolicy::next::<*mut i8>(__middle, __last);
    }
    __make_heap__ClassicAlgPolicy_fn_ref_i8_ptr(__first, __middle, __comp);
    let len: isize = rt::ptr_diff(__middle, __first);
    let mut i = __middle;
    while i != __last {
        if rt::known(*__comp)(*i as u16, *__first as u16) {
            _IterOps__ClassicAlgPolicy::__Cr_iter_swap_T_T_137_4c9b5::<i8>(i, __first);
            __sift_down_f65e(__first, __comp, len, 0);
        }
        i = i.add(1);
    }
    __sort_heap__ClassicAlgPolicy_fn_ref_i8_ptr(__first, __middle, __comp);
    i
}

#[inline]
pub unsafe fn __partial_sort_impl_89e6(
    __first: *mut u8,
    __middle: *mut u8,
    __last: *mut u8,
    __comp: *mut Option<unsafe fn(u16, u16) -> bool>,
) -> *mut u8 {
    if __first == __middle {
        return _IterOps__ClassicAlgPolicy::next::<*mut u8>(__middle, __last);
    }
    __make_heap__ClassicAlgPolicy_fn_ref_u8_ptr(__first, __middle, __comp);
    let len: isize = rt::ptr_diff(__middle, __first);
    let mut i = __middle;
    while i != __last {
        if rt::known(*__comp)(*i as u16, *__first as u16) {
            _IterOps__ClassicAlgPolicy::__Cr_iter_swap_T_T_137_4c9b5::<u8>(i, __first);
            __sift_down_8afa(__first, __comp, len, 0);
        }
        i = i.add(1);
    }
    __sort_heap__ClassicAlgPolicy_fn_ref_u8_ptr(__first, __middle, __comp);
    i
}

#[inline]
pub unsafe fn __partial_sort_impl_3018(
    __first: *mut u32,
    __middle: *mut u32,
    __last: *mut u32,
    __comp: *mut Option<unsafe fn(u16, u16) -> bool>,
) -> *mut u32 {
    if __first == __middle {
        return _IterOps__ClassicAlgPolicy::next::<*mut u32>(__middle, __last);
    }
    __make_heap__ClassicAlgPolicy_fn_ref_u32_ptr(__first, __middle, __comp);
    let len: isize = rt::ptr_diff(__middle, __first);
    let mut i = __middle;
    while i != __last {
        if rt::known(*__comp)(*i as u16, *__first as u16) {
            _IterOps__ClassicAlgPolicy::__Cr_iter_swap_T_T_137_4c9b5::<u32>(i, __first);
            __sift_down_f13a(__first, __comp, len, 0);
        }
        i = i.add(1);
    }
    __sort_heap__ClassicAlgPolicy_fn_ref_u32_ptr(__first, __middle, __comp);
    i
}

#[inline]
pub unsafe fn __partial_sort_impl_d449(
    __first: *mut usize,
    __middle: *mut usize,
    __last: *mut usize,
    __comp: *mut Option<unsafe fn(u16, u16) -> bool>,
) -> *mut usize {
    if __first == __middle {
        return _IterOps__ClassicAlgPolicy::next::<*mut usize>(__middle, __last);
    }
    __make_heap_b1be(__first, __middle, __comp);
    let len: isize = rt::ptr_diff(__middle, __first);
    let mut i = __middle;
    while i != __last {
        if rt::known(*__comp)(*i as u16, *__first as u16) {
            _IterOps__ClassicAlgPolicy::__Cr_iter_swap_T_T_137_4c9b5::<usize>(i, __first);
            __sift_down_866c(__first, __comp, len, 0);
        }
        i = i.add(1);
    }
    __sort_heap_a333(__first, __middle, __comp);
    i
}

#[inline]
pub unsafe fn __partial_sort_impl_04ad(
    __first: UnalignedSlot<u16>,
    __middle: UnalignedSlot<u16>,
    __last: UnalignedSlot<u16>,
    __comp: *mut Option<unsafe fn(u16, u16) -> bool>,
) -> UnalignedSlot<u16> {
    if __first.base.op_eq(__middle.base) {
        return _IterOps__ClassicAlgPolicy::next::<UnalignedSlot<u16>>(__middle, __last);
    }
    __make_heap_b0ea(__first, __middle, __comp);
    let len = internal_op_sub_T_T_db621::<u16>(__middle, __first);
    let mut i = __middle;
    while i.base.op_ne(__last.base) {
        if rt::known(*__comp)(i.op_deref().to_u16(), __first.op_deref().to_u16()) {
            _IterOps__ClassicAlgPolicy::__Cr_iter_swap_T_T_137_ec7a1::<u16>(i, __first);
            __sift_down_6e57(__first, __comp, len, 0);
        }
        SlotBase_UnalignedSlot_u16_u16_1::op_inc::<{ SlotBase_UnalignedSlot_u16_u16_1::internal_kSlotDataSize_3cf2c }>(
            &raw mut i as *mut SlotBase_UnalignedSlot_u16_u16_1,
        );
    }
    __sort_heap_f37b(__first, __middle, __comp);
    i
}

#[inline]
pub unsafe fn __partial_sort_impl_d894(
    __first: *mut *const CompilationDependency,
    __middle: *mut *const CompilationDependency,
    __last: *mut *const CompilationDependency,
    __comp: *mut __Cr___less_9257e,
) -> *mut *const CompilationDependency {
    if __first == __middle {
        return _IterOps__ClassicAlgPolicy::next::<*mut *const CompilationDependency>(__middle, __last);
    }
    __make_heap_3fc0(__first, __middle, __comp);
    let len: isize = rt::ptr_diff(__middle, __first);
    let mut i = __middle;
    while i != __last {
        if (*__comp).__Cr_call_T_T_const_42_094b9::<CompilationDependency>(*i, *__first) {
            _IterOps__ClassicAlgPolicy::__Cr_iter_swap_T_T_137_4c9b5::<*const CompilationDependency>(i, __first);
            __sift_down_7720(__first, __comp, len, 0);
        }
        i = i.add(1);
    }
    __sort_heap_d1a8(__first, __middle, __comp);
    i
}

#[inline]
pub unsafe fn __partial_sort_impl_0bcf(
    __first: *mut pair<usize, usize>,
    __middle: *mut pair<usize, usize>,
    __last: *mut pair<usize, usize>,
    __comp: *mut __Cr___less_9257e,
) -> *mut pair<usize, usize> {
    if __first == __middle {
        return _IterOps__ClassicAlgPolicy::next::<*mut pair<usize, usize>>(__middle, __last);
    }
    __make_heap_3be2(__first, __middle, __comp);
    let len: isize = rt::ptr_diff(__middle, __first);
    let mut i = __middle;
    while i != __last {
        if (*__comp).call_pair_usize_usize_6fa8(*i, *__first) {
            _IterOps__ClassicAlgPolicy::__Cr_iter_swap_T_T_137_807f5::<usize, usize>(i, __first);
            __sift_down_0f57(__first, __comp, len, 0);
        }
        i = i.add(1);
    }
    __sort_heap_e6c1(__first, __middle, __comp);
    i
}

#[inline]
pub unsafe fn __partial_sort_impl_748d(
    __first: *mut basic_string<i8>,
    __middle: *mut basic_string<i8>,
    __last: *mut basic_string<i8>,
    __comp: *mut __Cr___less_9257e,
) -> *mut basic_string<i8> {
    if __first == __middle {
        return _IterOps__ClassicAlgPolicy::next::<*mut basic_string<i8>>(__middle, __last);
    }
    __make_heap_173d(__first, __middle, __comp);
    let len: isize = rt::ptr_diff(__middle, __first);
    let mut i = __middle;
    while i != __last {
        if (*__comp).__Cr_call_string_string_string_ref_string_ref_const_42_8f4cd(i, __first) {
            _IterOps__ClassicAlgPolicy::iter_swap_string_ptr_ref(i, __first);
            __sift_down_f8fa(__first, __comp, len, 0);
        }
        i = i.add(1);
    }
    __sort_heap_d706(__first, __middle, __comp);
    i
}

#[inline]
pub unsafe fn __partial_sort_impl_61f3(
    __first: *mut SharedFunctionInfoAndCount,
    __middle: *mut SharedFunctionInfoAndCount,
    __last: *mut SharedFunctionInfoAndCount,
    __comp: *mut __Cr___less_9257e,
) -> *mut SharedFunctionInfoAndCount {
    if __first == __middle {
        return _IterOps__ClassicAlgPolicy::next::<*mut SharedFunctionInfoAndCount>(__middle, __last);
    }
    __make_heap_d64c(__first, __middle, __comp);
    let len: isize = rt::ptr_diff(__middle, __first);
    let mut i = __middle;
    while i != __last {
        if (*__comp).call_2176(i, __first) {
            _IterOps__ClassicAlgPolicy::iter_swap_SharedFunctionInfoAndCount_ptr_ref(i, __first);
            __sift_down_a69f(__first, __comp, len, 0);
        }
        i = i.add(1);
    }
    __sort_heap_1c47(__first, __middle, __comp);
    i
}

#[inline]
pub unsafe fn __partial_sort_impl_4560(
    __first: UnalignedSlot<f64>,
    __middle: UnalignedSlot<f64>,
    __last: UnalignedSlot<f64>,
    __comp: *mut __Cr___less_9257e,
) -> UnalignedSlot<f64> {
    if __first.base.op_eq(__middle.base) {
        return _IterOps__ClassicAlgPolicy::next::<UnalignedSlot<f64>>(__middle, __last);
    }
    __make_heap_e590(__first, __middle, __comp);
    let len = internal_op_sub_T_T_db621::<f64>(__middle, __first);
    let mut i = __middle;
    while i.base.op_ne(__last.base) {
        if (*__comp)
            .__Cr_call_Reference_Reference_Reference_ref_Reference_ref_const_42_6cfd7(i.op_deref(), __first.op_deref())
        {
            _IterOps__ClassicAlgPolicy::__Cr_iter_swap_T_T_137_ec7a1::<f64>(i, __first);
            __sift_down_55f6(__first, __comp, len, 0);
        }
        SlotBase_UnalignedSlot_f64_f64_1::op_inc::<{ SlotBase_UnalignedSlot_f64_f64_1::internal_kSlotDataSize_ae627 }>(
            &raw mut i as *mut SlotBase_UnalignedSlot_f64_f64_1,
        );
    }
    __sort_heap_d73a(__first, __middle, __comp);
    i
}

#[inline]
pub unsafe fn __partial_sort_impl_b967(
    __first: UnalignedSlot<f32>,
    __middle: UnalignedSlot<f32>,
    __last: UnalignedSlot<f32>,
    __comp: *mut __Cr___less_9257e,
) -> UnalignedSlot<f32> {
    if __first.base.op_eq(__middle.base) {
        return _IterOps__ClassicAlgPolicy::next::<UnalignedSlot<f32>>(__middle, __last);
    }
    __make_heap_5117(__first, __middle, __comp);
    let len = internal_op_sub_T_T_db621::<f32>(__middle, __first);
    let mut i = __middle;
    while i.base.op_ne(__last.base) {
        if (*__comp)
            .__Cr_call_Reference_Reference_Reference_ref_Reference_ref_const_42_91bbc(i.op_deref(), __first.op_deref())
        {
            _IterOps__ClassicAlgPolicy::__Cr_iter_swap_T_T_137_ec7a1::<f32>(i, __first);
            __sift_down_203a(__first, __comp, len, 0);
        }
        SlotBase_UnalignedSlot_f32_f32_1::op_inc::<{ SlotBase_UnalignedSlot_f32_f32_1::internal_kSlotDataSize_f0f00 }>(
            &raw mut i as *mut SlotBase_UnalignedSlot_f32_f32_1,
        );
    }
    __sort_heap_8a06(__first, __middle, __comp);
    i
}

#[inline]
pub unsafe fn __partial_sort_impl_82f1(
    __first: UnalignedSlot<i32>,
    __middle: UnalignedSlot<i32>,
    __last: UnalignedSlot<i32>,
    __comp: *mut __Cr___less_9257e,
) -> UnalignedSlot<i32> {
    if __first.base.op_eq(__middle.base) {
        return _IterOps__ClassicAlgPolicy::next::<UnalignedSlot<i32>>(__middle, __last);
    }
    __make_heap_53f8(__first, __middle, __comp);
    let len = internal_op_sub_T_T_db621::<i32>(__middle, __first);
    let mut i = __middle;
    while i.base.op_ne(__last.base) {
        if (*__comp)
            .__Cr_call_Reference_Reference_Reference_ref_Reference_ref_const_42_ad3ba(i.op_deref(), __first.op_deref())
        {
            _IterOps__ClassicAlgPolicy::__Cr_iter_swap_T_T_137_ec7a1::<i32>(i, __first);
            __sift_down_8370(__first, __comp, len, 0);
        }
        SlotBase_UnalignedSlot_i32_i32_1::op_inc::<{ SlotBase_UnalignedSlot_i32_i32_1::internal_kSlotDataSize_7e47e }>(
            &raw mut i as *mut SlotBase_UnalignedSlot_i32_i32_1,
        );
    }
    __sort_heap_9938(__first, __middle, __comp);
    i
}

#[inline]
pub unsafe fn __partial_sort_impl_8aa1(
    __first: UnalignedSlot<isize>,
    __middle: UnalignedSlot<isize>,
    __last: UnalignedSlot<isize>,
    __comp: *mut __Cr___less_9257e,
) -> UnalignedSlot<isize> {
    if __first.base.op_eq(__middle.base) {
        return _IterOps__ClassicAlgPolicy::next::<UnalignedSlot<isize>>(__middle, __last);
    }
    __make_heap_8f47(__first, __middle, __comp);
    let len = internal_op_sub_T_T_db621::<isize>(__middle, __first);
    let mut i = __middle;
    while i.base.op_ne(__last.base) {
        if (*__comp)
            .__Cr_call_Reference_Reference_Reference_ref_Reference_ref_const_42_788b8(i.op_deref(), __first.op_deref())
        {
            _IterOps__ClassicAlgPolicy::__Cr_iter_swap_T_T_137_ec7a1::<isize>(i, __first);
            __sift_down_6792(__first, __comp, len, 0);
        }
        SlotBase_UnalignedSlot_isize_isize_1::op_inc::<
            { SlotBase_UnalignedSlot_isize_isize_1::internal_kSlotDataSize_5a2a7 },
        >(&raw mut i as *mut SlotBase_UnalignedSlot_isize_isize_1);
    }
    __sort_heap_de67(__first, __middle, __comp);
    i
}

#[inline]
pub unsafe fn __partial_sort_impl_7416(
    __first: UnalignedSlot<i16>,
    __middle: UnalignedSlot<i16>,
    __last: UnalignedSlot<i16>,
    __comp: *mut __Cr___less_9257e,
) -> UnalignedSlot<i16> {
    if __first.base.op_eq(__middle.base) {
        return _IterOps__ClassicAlgPolicy::next::<UnalignedSlot<i16>>(__middle, __last);
    }
    __make_heap_6205(__first, __middle, __comp);
    let len = internal_op_sub_T_T_db621::<i16>(__middle, __first);
    let mut i = __middle;
    while i.base.op_ne(__last.base) {
        if (*__comp)
            .__Cr_call_Reference_Reference_Reference_ref_Reference_ref_const_42_b39f9(i.op_deref(), __first.op_deref())
        {
            _IterOps__ClassicAlgPolicy::__Cr_iter_swap_T_T_137_ec7a1::<i16>(i, __first);
            __sift_down_402a(__first, __comp, len, 0);
        }
        SlotBase_UnalignedSlot_i16_i16_1::op_inc::<{ SlotBase_UnalignedSlot_i16_i16_1::internal_kSlotDataSize_76c95 }>(
            &raw mut i as *mut SlotBase_UnalignedSlot_i16_i16_1,
        );
    }
    __sort_heap_d0aa(__first, __middle, __comp);
    i
}

#[inline]
pub unsafe fn __partial_sort_impl_4033(
    __first: UnalignedSlot<i8>,
    __middle: UnalignedSlot<i8>,
    __last: UnalignedSlot<i8>,
    __comp: *mut __Cr___less_9257e,
) -> UnalignedSlot<i8> {
    if __first.base.op_eq(__middle.base) {
        return _IterOps__ClassicAlgPolicy::next::<UnalignedSlot<i8>>(__middle, __last);
    }
    __make_heap_156e(__first, __middle, __comp);
    let len = internal_op_sub_T_T_030b3::<i8>(__middle, __first);
    let mut i = __middle;
    while i.base.op_ne(__last.base) {
        if (*__comp)
            .__Cr_call_Reference_Reference_Reference_ref_Reference_ref_const_42_696a5(i.op_deref(), __first.op_deref())
        {
            _IterOps__ClassicAlgPolicy::__Cr_iter_swap_T_T_137_ec7a1::<i8>(i, __first);
            __sift_down_13a6(__first, __comp, len, 0);
        }
        SlotBase_UnalignedSlot_i8_i8_1::op_inc::<{ SlotBase_UnalignedSlot_i8_i8_1::internal_kSlotDataSize_3de14 }>(
            &raw mut i as *mut SlotBase_UnalignedSlot_i8_i8_1,
        );
    }
    __sort_heap_281c(__first, __middle, __comp);
    i
}

#[inline]
pub unsafe fn __partial_sort_impl_b915(
    __first: UnalignedSlot<u8>,
    __middle: UnalignedSlot<u8>,
    __last: UnalignedSlot<u8>,
    __comp: *mut __Cr___less_9257e,
) -> UnalignedSlot<u8> {
    if __first.base.op_eq(__middle.base) {
        return _IterOps__ClassicAlgPolicy::next::<UnalignedSlot<u8>>(__middle, __last);
    }
    __make_heap_2a0a(__first, __middle, __comp);
    let len = internal_op_sub_T_T_030b3::<u8>(__middle, __first);
    let mut i = __middle;
    while i.base.op_ne(__last.base) {
        if (*__comp)
            .__Cr_call_Reference_Reference_Reference_ref_Reference_ref_const_42_0e3a8(i.op_deref(), __first.op_deref())
        {
            _IterOps__ClassicAlgPolicy::__Cr_iter_swap_T_T_137_ec7a1::<u8>(i, __first);
            __sift_down_b29b(__first, __comp, len, 0);
        }
        SlotBase_UnalignedSlot_u8_u8_1::op_inc::<{ SlotBase_UnalignedSlot_u8_u8_1::internal_kSlotDataSize_c4851 }>(
            &raw mut i as *mut SlotBase_UnalignedSlot_u8_u8_1,
        );
    }
    __sort_heap_eac4(__first, __middle, __comp);
    i
}

#[inline]
pub unsafe fn __partial_sort_impl_584f(
    __first: UnalignedSlot<u32>,
    __middle: UnalignedSlot<u32>,
    __last: UnalignedSlot<u32>,
    __comp: *mut __Cr___less_9257e,
) -> UnalignedSlot<u32> {
    if __first.base.op_eq(__middle.base) {
        return _IterOps__ClassicAlgPolicy::next::<UnalignedSlot<u32>>(__middle, __last);
    }
    __make_heap_449e(__first, __middle, __comp);
    let len = internal_op_sub_T_T_db621::<u32>(__middle, __first);
    let mut i = __middle;
    while i.base.op_ne(__last.base) {
        if (*__comp)
            .__Cr_call_Reference_Reference_Reference_ref_Reference_ref_const_42_7fa2b(i.op_deref(), __first.op_deref())
        {
            _IterOps__ClassicAlgPolicy::__Cr_iter_swap_T_T_137_ec7a1::<u32>(i, __first);
            __sift_down_5999(__first, __comp, len, 0);
        }
        SlotBase_UnalignedSlot_u32_u32_1::op_inc::<{ internal_kSlotDataSize_4d82c }>(
            &raw mut i as *mut SlotBase_UnalignedSlot_u32_u32_1,
        );
    }
    __sort_heap_1307(__first, __middle, __comp);
    i
}

#[inline]
pub unsafe fn __partial_sort_impl_a49d(
    __first: UnalignedSlot<usize>,
    __middle: UnalignedSlot<usize>,
    __last: UnalignedSlot<usize>,
    __comp: *mut __Cr___less_9257e,
) -> UnalignedSlot<usize> {
    if __first.base.op_eq(__middle.base) {
        return _IterOps__ClassicAlgPolicy::next::<UnalignedSlot<usize>>(__middle, __last);
    }
    __make_heap_f112(__first, __middle, __comp);
    let len = internal_op_sub_T_T_db621::<usize>(__middle, __first);
    let mut i = __middle;
    while i.base.op_ne(__last.base) {
        if (*__comp)
            .__Cr_call_Reference_Reference_Reference_ref_Reference_ref_const_42_6b627(i.op_deref(), __first.op_deref())
        {
            _IterOps__ClassicAlgPolicy::__Cr_iter_swap_T_T_137_ec7a1::<usize>(i, __first);
            __sift_down_a177(__first, __comp, len, 0);
        }
        SlotBase_UnalignedSlot_usize_usize_1::op_inc::<{ internal_kSlotDataSize_e5c4a }>(
            &raw mut i as *mut SlotBase_UnalignedSlot_usize_usize_1,
        );
    }
    __sort_heap_fff6(__first, __middle, __comp);
    i
}

#[inline]
pub unsafe fn __partial_sort_impl_fec2(
    __first: UnalignedSlot<u16>,
    __middle: UnalignedSlot<u16>,
    __last: UnalignedSlot<u16>,
    __comp: *mut __Cr___less_9257e,
) -> UnalignedSlot<u16> {
    if __first.base.op_eq(__middle.base) {
        return _IterOps__ClassicAlgPolicy::next::<UnalignedSlot<u16>>(__middle, __last);
    }
    __make_heap_d563(__first, __middle, __comp);
    let len = internal_op_sub_T_T_db621::<u16>(__middle, __first);
    let mut i = __middle;
    while i.base.op_ne(__last.base) {
        if (*__comp)
            .__Cr_call_Reference_Reference_Reference_ref_Reference_ref_const_42_548d6(i.op_deref(), __first.op_deref())
        {
            _IterOps__ClassicAlgPolicy::__Cr_iter_swap_T_T_137_ec7a1::<u16>(i, __first);
            __sift_down_db13(__first, __comp, len, 0);
        }
        SlotBase_UnalignedSlot_u16_u16_1::op_inc::<{ SlotBase_UnalignedSlot_u16_u16_1::internal_kSlotDataSize_3cf2c }>(
            &raw mut i as *mut SlotBase_UnalignedSlot_u16_u16_1,
        );
    }
    __sort_heap_33e0(__first, __middle, __comp);
    i
}

#[inline]
pub unsafe fn __partial_sort_impl_9ed3(
    __first: *mut *mut ObjectData,
    __middle: *mut *mut ObjectData,
    __last: *mut *mut ObjectData,
    __comp: *mut __Cr___less_9257e,
) -> *mut *mut ObjectData {
    if __first == __middle {
        return _IterOps__ClassicAlgPolicy::next::<*mut *mut ObjectData>(__middle, __last);
    }
    __make_heap_8c24(__first, __middle, __comp);
    let len: isize = rt::ptr_diff(__middle, __first);
    let mut i = __middle;
    while i != __last {
        if (*__comp).__Cr_call_T_T_const_42_b2825::<ObjectData>(*i, *__first) {
            _IterOps__ClassicAlgPolicy::__Cr_iter_swap_T_T_137_4c9b5::<*mut ObjectData>(i, __first);
            __sift_down_ba2f(__first, __comp, len, 0);
        }
        i = i.add(1);
    }
    __sort_heap_fab2(__first, __middle, __comp);
    i
}

#[inline]
pub unsafe fn __partial_sort_impl_423d(
    __first: *mut *mut Capture,
    __middle: *mut *mut Capture,
    __last: *mut *mut Capture,
    __comp: *mut CaptureIndexLess,
) -> *mut *mut Capture {
    if __first == __middle {
        return _IterOps__ClassicAlgPolicy::next::<*mut *mut Capture>(__middle, __last);
    }
    __make_heap_5d36(__first, __middle, __comp);
    let len: isize = rt::ptr_diff(__middle, __first);
    let mut i = __middle;
    while i != __last {
        if (*__comp).call(*i, *__first) {
            _IterOps__ClassicAlgPolicy::__Cr_iter_swap_T_T_137_4c9b5::<*mut Capture>(i, __first);
            __sift_down_48c6(__first, __comp, len, 0);
        }
        i = i.add(1);
    }
    __sort_heap_ad9b(__first, __middle, __comp);
    i
}

#[inline]
pub unsafe fn __partial_sort_impl_666a(
    __first: AtomicSlot,
    __middle: AtomicSlot,
    __last: AtomicSlot,
    __comp: *mut EnumIndexComparator<GlobalDictionary>,
) -> AtomicSlot {
    if __first.base.op_eq(__middle.base) {
        return _IterOps__ClassicAlgPolicy::next::<AtomicSlot>(__middle, __last);
    }
    __make_heap_9445(__first, __middle, __comp);
    let len = op_sub(__middle, __first);
    let mut i = __middle;
    while i.base.op_ne(__last.base) {
        if EnumIndexComparator::<GlobalDictionary>::internal_call_u32_u32_6691e(
            __comp,
            i.op_deref().to_u32(),
            __first.op_deref().to_u32(),
        ) {
            _IterOps__ClassicAlgPolicy::iter_swap_AtomicSlot_ref(i, __first);
            __sift_down_d003(__first, __comp, len, 0);
        }
        SlotBase_AtomicSlot_u32_4::op_inc::<{ internal_kSlotDataSize_4d82c }>(
            &raw mut i as *mut SlotBase_AtomicSlot_u32_4,
        );
    }
    __sort_heap_0b7b(__first, __middle, __comp);
    i
}

#[inline]
pub unsafe fn __partial_sort_impl_4006(
    __first: AtomicSlot,
    __middle: AtomicSlot,
    __last: AtomicSlot,
    __comp: *mut EnumIndexComparator<NameDictionary>,
) -> AtomicSlot {
    if __first.base.op_eq(__middle.base) {
        return _IterOps__ClassicAlgPolicy::next::<AtomicSlot>(__middle, __last);
    }
    __make_heap_1d04(__first, __middle, __comp);
    let len = op_sub(__middle, __first);
    let mut i = __middle;
    while i.base.op_ne(__last.base) {
        if EnumIndexComparator::<NameDictionary>::internal_call_u32_u32_9a3f6(
            __comp,
            i.op_deref().to_u32(),
            __first.op_deref().to_u32(),
        ) {
            _IterOps__ClassicAlgPolicy::iter_swap_AtomicSlot_ref(i, __first);
            __sift_down_b66e(__first, __comp, len, 0);
        }
        SlotBase_AtomicSlot_u32_4::op_inc::<{ internal_kSlotDataSize_4d82c }>(
            &raw mut i as *mut SlotBase_AtomicSlot_u32_4,
        );
    }
    __sort_heap_ba0e(__first, __middle, __comp);
    i
}

#[inline]
pub unsafe fn __partial_sort_impl_c94d(
    __first: *mut *mut LiveRange,
    __middle: *mut *mut LiveRange,
    __last: *mut *mut LiveRange,
    __comp: *mut LinearScanAllocator_InactiveLiveRangeOrdering,
) -> *mut *mut LiveRange {
    if __first == __middle {
        return _IterOps__ClassicAlgPolicy::next::<*mut *mut LiveRange>(__middle, __last);
    }
    __make_heap_a832(__first, __middle, __comp);
    let len: isize = rt::ptr_diff(__middle, __first);
    let mut i = __middle;
    while i != __last {
        if (*__comp).call(*i, *__first) {
            _IterOps__ClassicAlgPolicy::__Cr_iter_swap_T_T_137_4c9b5::<*mut LiveRange>(i, __first);
            __sift_down_4beb(__first, __comp, len, 0);
        }
        i = i.add(1);
    }
    __sort_heap_78ae(__first, __middle, __comp);
    i
}

#[inline]
pub unsafe fn __partial_sort_impl_d4e2(
    __first: *mut *mut TopLevelLiveRange,
    __middle: *mut *mut TopLevelLiveRange,
    __last: *mut *mut TopLevelLiveRange,
    __comp: *mut LiveRangeOrdering,
) -> *mut *mut TopLevelLiveRange {
    if __first == __middle {
        return _IterOps__ClassicAlgPolicy::next::<*mut *mut TopLevelLiveRange>(__middle, __last);
    }
    __make_heap_d88e(__first, __middle, __comp);
    let len: isize = rt::ptr_diff(__middle, __first);
    let mut i = __middle;
    while i != __last {
        if (*__comp).call(*i as *const LiveRange, *__first as *const LiveRange) {
            _IterOps__ClassicAlgPolicy::__Cr_iter_swap_T_T_137_4c9b5::<*mut TopLevelLiveRange>(i, __first);
            __sift_down_5a8b(__first, __comp, len, 0);
        }
        i = i.add(1);
    }
    __sort_heap_13d8(__first, __middle, __comp);
    i
}

#[inline]
pub unsafe fn __partial_sort_impl__RangeAlgPolicy_bad5(
    __first: *mut LoopInfo,
    __middle: *mut LoopInfo,
    __last: *mut LoopInfo,
    __comp: *mut _ProjectedPred_less_member,
) -> *mut LoopInfo {
    if __first == __middle {
        return _IterOps__RangeAlgPolicy::next.call::<LoopInfo>(__middle, __last);
    }
    __make_heap__RangeAlgPolicy_c248(__first, __middle, __comp);
    let len: isize = rt::ptr_diff(__middle, __first);
    let mut i = __middle;
    while i != __last {
        if _ProjectedPred_less_member::call_LoopInfo_ref_LoopInfo_ref(__comp, i, __first) {
            _IterOps__RangeAlgPolicy::iter_swap.call_LoopInfo_ptr_ref(i, __first);
            __sift_down__RangeAlgPolicy_3019(__first, __comp, len, 0);
        }
        i = i.add(1);
    }
    __sort_heap__RangeAlgPolicy_432d(__first, __middle, __comp);
    i
}

#[inline]
pub unsafe fn __partial_sort_impl__RangeAlgPolicy_2b35(
    __first: *mut i32,
    __middle: *mut i32,
    __last: *mut i32,
    __comp: *mut greater<i32>,
) -> *mut i32 {
    if __first == __middle {
        return _IterOps__RangeAlgPolicy::next.call::<i32>(__middle, __last);
    }
    __make_heap__RangeAlgPolicy_dde7(__first, __middle, __comp);
    let len: isize = rt::ptr_diff(__middle, __first);
    let mut i = __middle;
    while i != __last {
        if (*__comp).call_i32_ref(*i, *__first) {
            _IterOps__RangeAlgPolicy::iter_swap.call(i, __first);
            __sift_down__RangeAlgPolicy_39ed(__first, __comp, len, 0);
        }
        i = i.add(1);
    }
    __sort_heap__RangeAlgPolicy_b18c(__first, __middle, __comp);
    i
}

#[inline]
pub unsafe fn __partial_sort_fde4(
    __first: *mut FastIterateArray_Entry,
    __middle: *mut FastIterateArray_Entry,
    __last: *mut FastIterateArray_Entry,
    __comp: *mut FastIterateArray_Lambda,
) -> *mut FastIterateArray_Entry {
    if __first == __middle {
        return _IterOps__ClassicAlgPolicy::next::<*mut FastIterateArray_Entry>(__middle, __last);
    }
    let last_iter = __partial_sort_impl_1654(__first, __middle, __last, __comp);
    last_iter
}

#[inline]
pub unsafe fn __partial_sort_1007(
    __first: __deque_iterator_31f5,
    __middle: __deque_iterator_31f5,
    __last: __deque_iterator_31f5,
    __comp: *mut OptimizingCompileOutputQueue_InstallGeneratedBuiltins_Lambda,
) -> __deque_iterator_31f5 {
    if __Cr_op_eq_T_T_4611b::<*mut TurbofanCompilationJob>(__first, __middle) {
        return _IterOps__ClassicAlgPolicy::next::<__deque_iterator_31f5>(__middle, __last);
    }
    let last_iter = __partial_sort_impl_2345(__first, __middle, __last, __comp);
    last_iter
}

#[inline]
pub unsafe fn __partial_sort_a582(
    __first: __deque_iterator_933d,
    __middle: __deque_iterator_933d,
    __last: __deque_iterator_933d,
    __comp: *mut CodeGenerator_AssembleCode_Lambda,
) -> __deque_iterator_933d {
    if __Cr_op_eq_T_T_4611b::<*mut DeoptimizationExit>(__first, __middle) {
        return _IterOps__ClassicAlgPolicy::next::<__deque_iterator_933d>(__middle, __last);
    }
    let last_iter = __partial_sort_impl_26db(__first, __middle, __last, __comp);
    last_iter
}

#[inline]
pub unsafe fn __partial_sort_ac1a(
    __first: *mut *const TemplateHashMapEntry_d008,
    __middle: *mut *const TemplateHashMapEntry_d008,
    __last: *mut *const TemplateHashMapEntry_d008,
    __comp: *mut PendingDependencies_InstallAllPredictable_Lambda,
) -> *mut *const TemplateHashMapEntry_d008 {
    if __first == __middle {
        return _IterOps__ClassicAlgPolicy::next::<*mut *const TemplateHashMapEntry_d008>(__middle, __last);
    }
    let last_iter = __partial_sort_impl_c61b(__first, __middle, __last, __comp);
    last_iter
}

#[inline]
pub unsafe fn __partial_sort_15cc(
    __first: *mut i32,
    __middle: *mut i32,
    __last: *mut i32,
    __comp: *mut GraphBuilder_Run_Lambda,
) -> *mut i32 {
    if __first == __middle {
        return _IterOps__ClassicAlgPolicy::next::<*mut i32>(__middle, __last);
    }
    let last_iter = __partial_sort_impl_6f12(__first, __middle, __last, __comp);
    last_iter
}

#[inline]
pub unsafe fn __partial_sort_bf90(
    __first: *mut pair<usize, u32>,
    __middle: *mut pair<usize, u32>,
    __last: *mut pair<usize, u32>,
    __comp: *mut op_shl_Lambda_307,
) -> *mut pair<usize, u32> {
    if __first == __middle {
        return _IterOps__ClassicAlgPolicy::next::<*mut pair<usize, u32>>(__middle, __last);
    }
    let last_iter = __partial_sort_impl_3d14(__first, __middle, __last, __comp);
    last_iter
}

#[inline]
pub unsafe fn __partial_sort_8058(
    __first: *mut pair<*const rt::c_void, *const rt::c_void>,
    __middle: *mut pair<*const rt::c_void, *const rt::c_void>,
    __last: *mut pair<*const rt::c_void, *const rt::c_void>,
    __comp: *mut TracedHandles_GetNodeBounds_Lambda,
) -> *mut pair<*const rt::c_void, *const rt::c_void> {
    if __first == __middle {
        return _IterOps__ClassicAlgPolicy::next::<*mut pair<*const rt::c_void, *const rt::c_void>>(__middle, __last);
    }
    let last_iter = __partial_sort_impl_f738(__first, __middle, __last, __comp);
    last_iter
}

#[inline]
pub unsafe fn __partial_sort_f9b1(
    __first: *mut *mut BasePage,
    __middle: *mut *mut BasePage,
    __last: *mut *mut BasePage,
    __comp: *mut PrepareForSweepVisitor_VisitNormalPageSpace_Lambda_927,
) -> *mut *mut BasePage {
    if __first == __middle {
        return _IterOps__ClassicAlgPolicy::next::<*mut *mut BasePage>(__middle, __last);
    }
    let last_iter = __partial_sort_impl_08d3(__first, __middle, __last, __comp);
    last_iter
}

#[inline]
pub unsafe fn __partial_sort_c1df(
    __first: *mut pair<usize, *mut NormalPage>,
    __middle: *mut pair<usize, *mut NormalPage>,
    __last: *mut pair<usize, *mut NormalPage>,
    __comp: *mut MarkCompactCollector_CollectEvacuationCandidates_Lambda,
) -> *mut pair<usize, *mut NormalPage> {
    if __first == __middle {
        return _IterOps__ClassicAlgPolicy::next::<*mut pair<usize, *mut NormalPage>>(__middle, __last);
    }
    let last_iter = __partial_sort_impl_0a73(__first, __middle, __last, __comp);
    last_iter
}

#[inline]
pub unsafe fn __partial_sort_69ec(
    __first: *mut ObjectStats_ObjectData,
    __middle: *mut ObjectStats_ObjectData,
    __last: *mut ObjectStats_ObjectData,
    __comp: *mut ObjectStats_PrintJSON_Lambda_call_vector_ObjectData_Lambda,
) -> *mut ObjectStats_ObjectData {
    if __first == __middle {
        return _IterOps__ClassicAlgPolicy::next::<*mut ObjectStats_ObjectData>(__middle, __last);
    }
    let last_iter = __partial_sort_impl_eedd(__first, __middle, __last, __comp);
    last_iter
}

#[inline]
pub unsafe fn __partial_sort_c17c(
    __first: *mut *mut ControlNode,
    __middle: *mut *mut ControlNode,
    __last: *mut *mut ControlNode,
    __comp: *mut HighestPostDominatingHole_16_Lambda,
) -> *mut *mut ControlNode {
    if __first == __middle {
        return _IterOps__ClassicAlgPolicy::next::<*mut *mut ControlNode>(__middle, __last);
    }
    let last_iter = __partial_sort_impl_66e2(__first, __middle, __last, __comp);
    last_iter
}

#[inline]
pub unsafe fn __partial_sort_b28f(
    __first: AtomicSlot,
    __middle: AtomicSlot,
    __last: AtomicSlot,
    __comp: *mut SortIndices_Lambda,
) -> AtomicSlot {
    if __first.base.op_eq(__middle.base) {
        return _IterOps__ClassicAlgPolicy::next::<AtomicSlot>(__middle, __last);
    }
    let last_iter = __partial_sort_impl_8ff6(__first, __middle, __last, __comp);
    last_iter
}

#[inline]
pub unsafe fn __partial_sort_c29f(
    __first: *mut Handle<String_>,
    __middle: *mut Handle<String_>,
    __last: *mut Handle<String_>,
    __comp: *mut Module_GetModuleNamespace_Lambda,
) -> *mut Handle<String_> {
    if __first == __middle {
        return _IterOps__ClassicAlgPolicy::next::<*mut Handle<String_>>(__middle, __last);
    }
    let last_iter = __partial_sort_impl_5ec7(__first, __middle, __last, __comp);
    last_iter
}

#[inline]
pub unsafe fn __partial_sort_00fc(
    __first: *mut *mut Variable,
    __middle: *mut *mut Variable,
    __last: *mut *mut Variable,
    __comp: *mut CollectScopeTree_Lambda,
) -> *mut *mut Variable {
    if __first == __middle {
        return _IterOps__ClassicAlgPolicy::next::<*mut *mut Variable>(__middle, __last);
    }
    let last_iter = __partial_sort_impl_4b0b(__first, __middle, __last, __comp);
    last_iter
}

#[inline]
pub unsafe fn __partial_sort_7c90(
    __first: __wrap_iter<*mut u32>,
    __middle: __wrap_iter<*mut u32>,
    __last: __wrap_iter<*mut u32>,
    __comp: *mut Serializer_OptimizeBackReferences_Lambda,
) -> __wrap_iter<*mut u32> {
    if __Cr_op_eq_T_T_bc68b::<u32>(__first, __middle) {
        return _IterOps__ClassicAlgPolicy::next::<__wrap_iter<*mut u32>>(__middle, __last);
    }
    let last_iter = __partial_sort_impl_53b5(__first, __middle, __last, __comp);
    last_iter
}

#[inline]
pub unsafe fn __partial_sort_814b(
    __first: *mut *mut Cluster,
    __middle: *mut *mut Cluster,
    __last: *mut *mut Cluster,
    __comp: *mut BuiltinsSorter_SortClusters_Lambda_144,
) -> *mut *mut Cluster {
    if __first == __middle {
        return _IterOps__ClassicAlgPolicy::next::<*mut *mut Cluster>(__middle, __last);
    }
    let last_iter = __partial_sort_impl_57c3(__first, __middle, __last, __comp);
    last_iter
}

#[inline]
pub unsafe fn __partial_sort_762e(
    __first: *mut BuiltinsSorter_BuiltinDensitySlot,
    __middle: *mut BuiltinsSorter_BuiltinDensitySlot,
    __last: *mut BuiltinsSorter_BuiltinDensitySlot,
    __comp: *mut BuiltinsSorter_InitializeClusters_Lambda,
) -> *mut BuiltinsSorter_BuiltinDensitySlot {
    if __first == __middle {
        return _IterOps__ClassicAlgPolicy::next::<*mut BuiltinsSorter_BuiltinDensitySlot>(__middle, __last);
    }
    let last_iter = __partial_sort_impl_42f0(__first, __middle, __last, __comp);
    last_iter
}

#[inline]
pub unsafe fn __partial_sort_67b3(
    __first: *mut LiftoffStackSlots_Slot,
    __middle: *mut LiftoffStackSlots_Slot,
    __last: *mut LiftoffStackSlots_Slot,
    __comp: *mut LiftoffStackSlots_SortInPushOrder_Lambda,
) -> *mut LiftoffStackSlots_Slot {
    if __first == __middle {
        return _IterOps__ClassicAlgPolicy::next::<*mut LiftoffStackSlots_Slot>(__middle, __last);
    }
    let last_iter = __partial_sort_impl_0b25(__first, __middle, __last, __comp);
    last_iter
}

#[inline]
pub unsafe fn __partial_sort_b552(
    __first: *mut unique_ptr_WasmCode,
    __middle: *mut unique_ptr_WasmCode,
    __last: *mut unique_ptr_WasmCode,
    __comp: *mut NativeModule_TransferNewOwnedCodeLocked_Lambda,
) -> *mut unique_ptr_WasmCode {
    if __first == __middle {
        return _IterOps__ClassicAlgPolicy::next::<*mut unique_ptr_WasmCode>(__middle, __last);
    }
    let last_iter = __partial_sort_impl_b96e(__first, __middle, __last, __comp);
    last_iter
}

#[inline]
pub unsafe fn __partial_sort_ed3a(
    __first: *mut u32,
    __middle: *mut u32,
    __last: *mut u32,
    __comp: *mut ExternalReferenceList_ctor_Lambda,
) -> *mut u32 {
    if __first == __middle {
        return _IterOps__ClassicAlgPolicy::next::<*mut u32>(__middle, __last);
    }
    let last_iter = __partial_sort_impl_56db(__first, __middle, __last, __comp);
    last_iter
}

#[inline]
pub unsafe fn __partial_sort_WasmCode_ptr_ptr<T: Copy>(
    __first: *mut *mut WasmCode,
    __middle: *mut *mut WasmCode,
    __last: *mut *mut WasmCode,
    __comp: *mut WasmWrapperCache_Free_Lambda<T>,
) -> *mut *mut WasmCode {
    if __first == __middle {
        return _IterOps__ClassicAlgPolicy::next::<*mut *mut WasmCode>(__middle, __last);
    }
    let last_iter = __partial_sort_impl_WasmCode_ptr_ptr::<T>(__first, __middle, __last, __comp);
    last_iter
}

#[inline]
pub unsafe fn __Cr___partial_sort_T_T_T_fn_ref_58_8e4a7<T: Copy>(
    __first: *mut T,
    __middle: *mut T,
    __last: *mut T,
    __comp: *mut Option<unsafe fn(*const T, *const T) -> bool>,
) -> *mut T {
    if __first == __middle {
        return _IterOps__ClassicAlgPolicy::next::<*mut T>(__middle, __last);
    }
    let last_iter = __Cr___partial_sort_impl_T_T_T_fn_ref_35_ad2bb::<T>(__first, __middle, __last, __comp);
    last_iter
}

#[inline]
pub unsafe fn __partial_sort_fccd(
    __first: *mut BreakLocation,
    __middle: *mut BreakLocation,
    __last: *mut BreakLocation,
    __comp: *mut Option<unsafe fn(*const BreakLocation, *const BreakLocation) -> bool>,
) -> *mut BreakLocation {
    if __first == __middle {
        return _IterOps__ClassicAlgPolicy::next::<*mut BreakLocation>(__middle, __last);
    }
    let last_iter = __partial_sort_impl_8b9e(__first, __middle, __last, __comp);
    last_iter
}

#[inline]
pub unsafe fn __Cr___partial_sort_T_T_T_fn_ref_58_6472d<T: Copy>(
    __first: *mut *mut T,
    __middle: *mut *mut T,
    __last: *mut *mut T,
    __comp: *mut Option<unsafe fn(*const T, *const T) -> bool>,
) -> *mut *mut T {
    if __first == __middle {
        return _IterOps__ClassicAlgPolicy::next::<*mut *mut T>(__middle, __last);
    }
    let last_iter = __Cr___partial_sort_impl_T_T_T_fn_ref_35_141c7::<T>(__first, __middle, __last, __comp);
    last_iter
}

#[inline]
pub unsafe fn __Cr___partial_sort_T_T_T_fn_ref_58_77c7d<T: Copy>(
    __first: *mut T,
    __middle: *mut T,
    __last: *mut T,
    __comp: *mut Option<unsafe fn(T, T) -> bool>,
) -> *mut T {
    if __first == __middle {
        return _IterOps__ClassicAlgPolicy::next::<*mut T>(__middle, __last);
    }
    let last_iter = __Cr___partial_sort_impl_T_T_T_fn_ref_35_dee8b::<T>(__first, __middle, __last, __comp);
    last_iter
}

#[inline]
pub unsafe fn __partial_sort_f97f(
    __first: UnalignedSlot<f64>,
    __middle: UnalignedSlot<f64>,
    __last: UnalignedSlot<f64>,
    __comp: *mut Option<unsafe fn(f64, f64) -> bool>,
) -> UnalignedSlot<f64> {
    if __first.base.op_eq(__middle.base) {
        return _IterOps__ClassicAlgPolicy::next::<UnalignedSlot<f64>>(__middle, __last);
    }
    let last_iter = __partial_sort_impl_a819(__first, __middle, __last, __comp);
    last_iter
}

#[inline]
pub unsafe fn __partial_sort_8e28(
    __first: UnalignedSlot<f32>,
    __middle: UnalignedSlot<f32>,
    __last: UnalignedSlot<f32>,
    __comp: *mut Option<unsafe fn(f32, f32) -> bool>,
) -> UnalignedSlot<f32> {
    if __first.base.op_eq(__middle.base) {
        return _IterOps__ClassicAlgPolicy::next::<UnalignedSlot<f32>>(__middle, __last);
    }
    let last_iter = __partial_sort_impl_8870(__first, __middle, __last, __comp);
    last_iter
}

#[inline]
pub unsafe fn __partial_sort_4c39(
    __first: UnalignedSlot<i32>,
    __middle: UnalignedSlot<i32>,
    __last: UnalignedSlot<i32>,
    __comp: *mut Option<unsafe fn(i32, i32) -> bool>,
) -> UnalignedSlot<i32> {
    if __first.base.op_eq(__middle.base) {
        return _IterOps__ClassicAlgPolicy::next::<UnalignedSlot<i32>>(__middle, __last);
    }
    let last_iter = __partial_sort_impl_67c8(__first, __middle, __last, __comp);
    last_iter
}

#[inline]
pub unsafe fn __partial_sort_ac2e(
    __first: UnalignedSlot<isize>,
    __middle: UnalignedSlot<isize>,
    __last: UnalignedSlot<isize>,
    __comp: *mut Option<unsafe fn(isize, isize) -> bool>,
) -> UnalignedSlot<isize> {
    if __first.base.op_eq(__middle.base) {
        return _IterOps__ClassicAlgPolicy::next::<UnalignedSlot<isize>>(__middle, __last);
    }
    let last_iter = __partial_sort_impl_54d8(__first, __middle, __last, __comp);
    last_iter
}

#[inline]
pub unsafe fn __partial_sort_d159(
    __first: UnalignedSlot<i16>,
    __middle: UnalignedSlot<i16>,
    __last: UnalignedSlot<i16>,
    __comp: *mut Option<unsafe fn(i16, i16) -> bool>,
) -> UnalignedSlot<i16> {
    if __first.base.op_eq(__middle.base) {
        return _IterOps__ClassicAlgPolicy::next::<UnalignedSlot<i16>>(__middle, __last);
    }
    let last_iter = __partial_sort_impl_ce28(__first, __middle, __last, __comp);
    last_iter
}

#[inline]
pub unsafe fn __partial_sort_ebfa(
    __first: UnalignedSlot<i8>,
    __middle: UnalignedSlot<i8>,
    __last: UnalignedSlot<i8>,
    __comp: *mut Option<unsafe fn(i8, i8) -> bool>,
) -> UnalignedSlot<i8> {
    if __first.base.op_eq(__middle.base) {
        return _IterOps__ClassicAlgPolicy::next::<UnalignedSlot<i8>>(__middle, __last);
    }
    let last_iter = __partial_sort_impl_7995(__first, __middle, __last, __comp);
    last_iter
}

#[inline]
pub unsafe fn __partial_sort_8208(
    __first: UnalignedSlot<u8>,
    __middle: UnalignedSlot<u8>,
    __last: UnalignedSlot<u8>,
    __comp: *mut Option<unsafe fn(u8, u8) -> bool>,
) -> UnalignedSlot<u8> {
    if __first.base.op_eq(__middle.base) {
        return _IterOps__ClassicAlgPolicy::next::<UnalignedSlot<u8>>(__middle, __last);
    }
    let last_iter = __partial_sort_impl_5fb3(__first, __middle, __last, __comp);
    last_iter
}

#[inline]
pub unsafe fn __partial_sort_1286(
    __first: UnalignedSlot<u32>,
    __middle: UnalignedSlot<u32>,
    __last: UnalignedSlot<u32>,
    __comp: *mut Option<unsafe fn(u32, u32) -> bool>,
) -> UnalignedSlot<u32> {
    if __first.base.op_eq(__middle.base) {
        return _IterOps__ClassicAlgPolicy::next::<UnalignedSlot<u32>>(__middle, __last);
    }
    let last_iter = __partial_sort_impl_aea6(__first, __middle, __last, __comp);
    last_iter
}

#[inline]
pub unsafe fn __partial_sort_fda8(
    __first: UnalignedSlot<usize>,
    __middle: UnalignedSlot<usize>,
    __last: UnalignedSlot<usize>,
    __comp: *mut Option<unsafe fn(usize, usize) -> bool>,
) -> UnalignedSlot<usize> {
    if __first.base.op_eq(__middle.base) {
        return _IterOps__ClassicAlgPolicy::next::<UnalignedSlot<usize>>(__middle, __last);
    }
    let last_iter = __partial_sort_impl_d8f1(__first, __middle, __last, __comp);
    last_iter
}

#[inline]
pub unsafe fn __partial_sort_ef6a(
    __first: *mut f64,
    __middle: *mut f64,
    __last: *mut f64,
    __comp: *mut Option<unsafe fn(u16, u16) -> bool>,
) -> *mut f64 {
    if __first == __middle {
        return _IterOps__ClassicAlgPolicy::next::<*mut f64>(__middle, __last);
    }
    let last_iter = __partial_sort_impl_31f6(__first, __middle, __last, __comp);
    last_iter
}

#[inline]
pub unsafe fn __partial_sort_fbcd(
    __first: *mut f32,
    __middle: *mut f32,
    __last: *mut f32,
    __comp: *mut Option<unsafe fn(u16, u16) -> bool>,
) -> *mut f32 {
    if __first == __middle {
        return _IterOps__ClassicAlgPolicy::next::<*mut f32>(__middle, __last);
    }
    let last_iter = __partial_sort_impl_8f8b(__first, __middle, __last, __comp);
    last_iter
}

#[inline]
pub unsafe fn __partial_sort_bd29(
    __first: *mut i32,
    __middle: *mut i32,
    __last: *mut i32,
    __comp: *mut Option<unsafe fn(u16, u16) -> bool>,
) -> *mut i32 {
    if __first == __middle {
        return _IterOps__ClassicAlgPolicy::next::<*mut i32>(__middle, __last);
    }
    let last_iter = __partial_sort_impl_dfa2(__first, __middle, __last, __comp);
    last_iter
}

#[inline]
pub unsafe fn __partial_sort_7206(
    __first: *mut isize,
    __middle: *mut isize,
    __last: *mut isize,
    __comp: *mut Option<unsafe fn(u16, u16) -> bool>,
) -> *mut isize {
    if __first == __middle {
        return _IterOps__ClassicAlgPolicy::next::<*mut isize>(__middle, __last);
    }
    let last_iter = __partial_sort_impl_19ba(__first, __middle, __last, __comp);
    last_iter
}

#[inline]
pub unsafe fn __partial_sort_7f77(
    __first: *mut i16,
    __middle: *mut i16,
    __last: *mut i16,
    __comp: *mut Option<unsafe fn(u16, u16) -> bool>,
) -> *mut i16 {
    if __first == __middle {
        return _IterOps__ClassicAlgPolicy::next::<*mut i16>(__middle, __last);
    }
    let last_iter = __partial_sort_impl_eb45(__first, __middle, __last, __comp);
    last_iter
}

#[inline]
pub unsafe fn __partial_sort_459a(
    __first: *mut i8,
    __middle: *mut i8,
    __last: *mut i8,
    __comp: *mut Option<unsafe fn(u16, u16) -> bool>,
) -> *mut i8 {
    if __first == __middle {
        return _IterOps__ClassicAlgPolicy::next::<*mut i8>(__middle, __last);
    }
    let last_iter = __partial_sort_impl_17c4(__first, __middle, __last, __comp);
    last_iter
}

#[inline]
pub unsafe fn __partial_sort_b390(
    __first: *mut u8,
    __middle: *mut u8,
    __last: *mut u8,
    __comp: *mut Option<unsafe fn(u16, u16) -> bool>,
) -> *mut u8 {
    if __first == __middle {
        return _IterOps__ClassicAlgPolicy::next::<*mut u8>(__middle, __last);
    }
    let last_iter = __partial_sort_impl_89e6(__first, __middle, __last, __comp);
    last_iter
}

#[inline]
pub unsafe fn __partial_sort_c949(
    __first: *mut u32,
    __middle: *mut u32,
    __last: *mut u32,
    __comp: *mut Option<unsafe fn(u16, u16) -> bool>,
) -> *mut u32 {
    if __first == __middle {
        return _IterOps__ClassicAlgPolicy::next::<*mut u32>(__middle, __last);
    }
    let last_iter = __partial_sort_impl_3018(__first, __middle, __last, __comp);
    last_iter
}

#[inline]
pub unsafe fn __partial_sort_6ce2(
    __first: *mut usize,
    __middle: *mut usize,
    __last: *mut usize,
    __comp: *mut Option<unsafe fn(u16, u16) -> bool>,
) -> *mut usize {
    if __first == __middle {
        return _IterOps__ClassicAlgPolicy::next::<*mut usize>(__middle, __last);
    }
    let last_iter = __partial_sort_impl_d449(__first, __middle, __last, __comp);
    last_iter
}

#[inline]
pub unsafe fn __partial_sort_8f2c(
    __first: UnalignedSlot<u16>,
    __middle: UnalignedSlot<u16>,
    __last: UnalignedSlot<u16>,
    __comp: *mut Option<unsafe fn(u16, u16) -> bool>,
) -> UnalignedSlot<u16> {
    if __first.base.op_eq(__middle.base) {
        return _IterOps__ClassicAlgPolicy::next::<UnalignedSlot<u16>>(__middle, __last);
    }
    let last_iter = __partial_sort_impl_04ad(__first, __middle, __last, __comp);
    last_iter
}

#[inline]
pub unsafe fn __partial_sort_2848(
    __first: *mut *const CompilationDependency,
    __middle: *mut *const CompilationDependency,
    __last: *mut *const CompilationDependency,
    __comp: *mut __Cr___less_9257e,
) -> *mut *const CompilationDependency {
    if __first == __middle {
        return _IterOps__ClassicAlgPolicy::next::<*mut *const CompilationDependency>(__middle, __last);
    }
    let last_iter = __partial_sort_impl_d894(__first, __middle, __last, __comp);
    last_iter
}

#[inline]
pub unsafe fn __partial_sort_a6e0(
    __first: *mut pair<usize, usize>,
    __middle: *mut pair<usize, usize>,
    __last: *mut pair<usize, usize>,
    __comp: *mut __Cr___less_9257e,
) -> *mut pair<usize, usize> {
    if __first == __middle {
        return _IterOps__ClassicAlgPolicy::next::<*mut pair<usize, usize>>(__middle, __last);
    }
    let last_iter = __partial_sort_impl_0bcf(__first, __middle, __last, __comp);
    last_iter
}

#[inline]
pub unsafe fn __partial_sort_c7ad(
    __first: *mut basic_string<i8>,
    __middle: *mut basic_string<i8>,
    __last: *mut basic_string<i8>,
    __comp: *mut __Cr___less_9257e,
) -> *mut basic_string<i8> {
    if __first == __middle {
        return _IterOps__ClassicAlgPolicy::next::<*mut basic_string<i8>>(__middle, __last);
    }
    let last_iter = __partial_sort_impl_748d(__first, __middle, __last, __comp);
    last_iter
}

#[inline]
pub unsafe fn __partial_sort_0280(
    __first: *mut SharedFunctionInfoAndCount,
    __middle: *mut SharedFunctionInfoAndCount,
    __last: *mut SharedFunctionInfoAndCount,
    __comp: *mut __Cr___less_9257e,
) -> *mut SharedFunctionInfoAndCount {
    if __first == __middle {
        return _IterOps__ClassicAlgPolicy::next::<*mut SharedFunctionInfoAndCount>(__middle, __last);
    }
    let last_iter = __partial_sort_impl_61f3(__first, __middle, __last, __comp);
    last_iter
}

#[inline]
pub unsafe fn __partial_sort_13f4(
    __first: UnalignedSlot<f64>,
    __middle: UnalignedSlot<f64>,
    __last: UnalignedSlot<f64>,
    __comp: *mut __Cr___less_9257e,
) -> UnalignedSlot<f64> {
    if __first.base.op_eq(__middle.base) {
        return _IterOps__ClassicAlgPolicy::next::<UnalignedSlot<f64>>(__middle, __last);
    }
    let last_iter = __partial_sort_impl_4560(__first, __middle, __last, __comp);
    last_iter
}

#[inline]
pub unsafe fn __partial_sort_3253(
    __first: UnalignedSlot<f32>,
    __middle: UnalignedSlot<f32>,
    __last: UnalignedSlot<f32>,
    __comp: *mut __Cr___less_9257e,
) -> UnalignedSlot<f32> {
    if __first.base.op_eq(__middle.base) {
        return _IterOps__ClassicAlgPolicy::next::<UnalignedSlot<f32>>(__middle, __last);
    }
    let last_iter = __partial_sort_impl_b967(__first, __middle, __last, __comp);
    last_iter
}

#[inline]
pub unsafe fn __partial_sort_ff25(
    __first: UnalignedSlot<i32>,
    __middle: UnalignedSlot<i32>,
    __last: UnalignedSlot<i32>,
    __comp: *mut __Cr___less_9257e,
) -> UnalignedSlot<i32> {
    if __first.base.op_eq(__middle.base) {
        return _IterOps__ClassicAlgPolicy::next::<UnalignedSlot<i32>>(__middle, __last);
    }
    let last_iter = __partial_sort_impl_82f1(__first, __middle, __last, __comp);
    last_iter
}

#[inline]
pub unsafe fn __partial_sort_6f8e(
    __first: UnalignedSlot<isize>,
    __middle: UnalignedSlot<isize>,
    __last: UnalignedSlot<isize>,
    __comp: *mut __Cr___less_9257e,
) -> UnalignedSlot<isize> {
    if __first.base.op_eq(__middle.base) {
        return _IterOps__ClassicAlgPolicy::next::<UnalignedSlot<isize>>(__middle, __last);
    }
    let last_iter = __partial_sort_impl_8aa1(__first, __middle, __last, __comp);
    last_iter
}

#[inline]
pub unsafe fn __partial_sort_b126(
    __first: UnalignedSlot<i16>,
    __middle: UnalignedSlot<i16>,
    __last: UnalignedSlot<i16>,
    __comp: *mut __Cr___less_9257e,
) -> UnalignedSlot<i16> {
    if __first.base.op_eq(__middle.base) {
        return _IterOps__ClassicAlgPolicy::next::<UnalignedSlot<i16>>(__middle, __last);
    }
    let last_iter = __partial_sort_impl_7416(__first, __middle, __last, __comp);
    last_iter
}

#[inline]
pub unsafe fn __partial_sort_ae2a(
    __first: UnalignedSlot<i8>,
    __middle: UnalignedSlot<i8>,
    __last: UnalignedSlot<i8>,
    __comp: *mut __Cr___less_9257e,
) -> UnalignedSlot<i8> {
    if __first.base.op_eq(__middle.base) {
        return _IterOps__ClassicAlgPolicy::next::<UnalignedSlot<i8>>(__middle, __last);
    }
    let last_iter = __partial_sort_impl_4033(__first, __middle, __last, __comp);
    last_iter
}

#[inline]
pub unsafe fn __partial_sort_c0e4(
    __first: UnalignedSlot<u8>,
    __middle: UnalignedSlot<u8>,
    __last: UnalignedSlot<u8>,
    __comp: *mut __Cr___less_9257e,
) -> UnalignedSlot<u8> {
    if __first.base.op_eq(__middle.base) {
        return _IterOps__ClassicAlgPolicy::next::<UnalignedSlot<u8>>(__middle, __last);
    }
    let last_iter = __partial_sort_impl_b915(__first, __middle, __last, __comp);
    last_iter
}

#[inline]
pub unsafe fn __partial_sort_c518(
    __first: UnalignedSlot<u32>,
    __middle: UnalignedSlot<u32>,
    __last: UnalignedSlot<u32>,
    __comp: *mut __Cr___less_9257e,
) -> UnalignedSlot<u32> {
    if __first.base.op_eq(__middle.base) {
        return _IterOps__ClassicAlgPolicy::next::<UnalignedSlot<u32>>(__middle, __last);
    }
    let last_iter = __partial_sort_impl_584f(__first, __middle, __last, __comp);
    last_iter
}

#[inline]
pub unsafe fn __partial_sort_6186(
    __first: UnalignedSlot<usize>,
    __middle: UnalignedSlot<usize>,
    __last: UnalignedSlot<usize>,
    __comp: *mut __Cr___less_9257e,
) -> UnalignedSlot<usize> {
    if __first.base.op_eq(__middle.base) {
        return _IterOps__ClassicAlgPolicy::next::<UnalignedSlot<usize>>(__middle, __last);
    }
    let last_iter = __partial_sort_impl_a49d(__first, __middle, __last, __comp);
    last_iter
}

#[inline]
pub unsafe fn __partial_sort_76d5(
    __first: UnalignedSlot<u16>,
    __middle: UnalignedSlot<u16>,
    __last: UnalignedSlot<u16>,
    __comp: *mut __Cr___less_9257e,
) -> UnalignedSlot<u16> {
    if __first.base.op_eq(__middle.base) {
        return _IterOps__ClassicAlgPolicy::next::<UnalignedSlot<u16>>(__middle, __last);
    }
    let last_iter = __partial_sort_impl_fec2(__first, __middle, __last, __comp);
    last_iter
}

#[inline]
pub unsafe fn __partial_sort_12ac(
    __first: *mut *mut ObjectData,
    __middle: *mut *mut ObjectData,
    __last: *mut *mut ObjectData,
    __comp: *mut __Cr___less_9257e,
) -> *mut *mut ObjectData {
    if __first == __middle {
        return _IterOps__ClassicAlgPolicy::next::<*mut *mut ObjectData>(__middle, __last);
    }
    let last_iter = __partial_sort_impl_9ed3(__first, __middle, __last, __comp);
    last_iter
}

#[inline]
pub unsafe fn __partial_sort_dd9e(
    __first: *mut *mut Capture,
    __middle: *mut *mut Capture,
    __last: *mut *mut Capture,
    __comp: *mut CaptureIndexLess,
) -> *mut *mut Capture {
    if __first == __middle {
        return _IterOps__ClassicAlgPolicy::next::<*mut *mut Capture>(__middle, __last);
    }
    let last_iter = __partial_sort_impl_423d(__first, __middle, __last, __comp);
    last_iter
}

#[inline]
pub unsafe fn __partial_sort_06c3(
    __first: AtomicSlot,
    __middle: AtomicSlot,
    __last: AtomicSlot,
    __comp: *mut EnumIndexComparator<GlobalDictionary>,
) -> AtomicSlot {
    if __first.base.op_eq(__middle.base) {
        return _IterOps__ClassicAlgPolicy::next::<AtomicSlot>(__middle, __last);
    }
    let last_iter = __partial_sort_impl_666a(__first, __middle, __last, __comp);
    last_iter
}

#[inline]
pub unsafe fn __partial_sort_f807(
    __first: AtomicSlot,
    __middle: AtomicSlot,
    __last: AtomicSlot,
    __comp: *mut EnumIndexComparator<NameDictionary>,
) -> AtomicSlot {
    if __first.base.op_eq(__middle.base) {
        return _IterOps__ClassicAlgPolicy::next::<AtomicSlot>(__middle, __last);
    }
    let last_iter = __partial_sort_impl_4006(__first, __middle, __last, __comp);
    last_iter
}

#[inline]
pub unsafe fn __partial_sort_b8b1(
    __first: *mut *mut LiveRange,
    __middle: *mut *mut LiveRange,
    __last: *mut *mut LiveRange,
    __comp: *mut LinearScanAllocator_InactiveLiveRangeOrdering,
) -> *mut *mut LiveRange {
    if __first == __middle {
        return _IterOps__ClassicAlgPolicy::next::<*mut *mut LiveRange>(__middle, __last);
    }
    let last_iter = __partial_sort_impl_c94d(__first, __middle, __last, __comp);
    last_iter
}

#[inline]
pub unsafe fn __partial_sort_0f59(
    __first: *mut *mut TopLevelLiveRange,
    __middle: *mut *mut TopLevelLiveRange,
    __last: *mut *mut TopLevelLiveRange,
    __comp: *mut LiveRangeOrdering,
) -> *mut *mut TopLevelLiveRange {
    if __first == __middle {
        return _IterOps__ClassicAlgPolicy::next::<*mut *mut TopLevelLiveRange>(__middle, __last);
    }
    let last_iter = __partial_sort_impl_d4e2(__first, __middle, __last, __comp);
    last_iter
}

#[inline]
pub unsafe fn __partial_sort__RangeAlgPolicy_2118(
    __first: *mut LoopInfo,
    __middle: *mut LoopInfo,
    __last: *mut LoopInfo,
    __comp: *mut _ProjectedPred_less_member,
) -> *mut LoopInfo {
    if __first == __middle {
        return _IterOps__RangeAlgPolicy::next.call::<LoopInfo>(__middle, __last);
    }
    let last_iter = __partial_sort_impl__RangeAlgPolicy_bad5(__first, __middle, __last, __comp);
    last_iter
}

#[inline]
pub unsafe fn __partial_sort__RangeAlgPolicy_6715(
    __first: *mut i32,
    __middle: *mut i32,
    __last: *mut i32,
    __comp: *mut greater<i32>,
) -> *mut i32 {
    if __first == __middle {
        return _IterOps__RangeAlgPolicy::next.call::<i32>(__middle, __last);
    }
    let last_iter = __partial_sort_impl__RangeAlgPolicy_2b35(__first, __middle, __last, __comp);
    last_iter
}

#[inline]
pub unsafe fn partial_sort___wrap_iter_u32_ptr_Lambda(
    __first: __wrap_iter<*mut u32>,
    __middle: __wrap_iter<*mut u32>,
    __last: __wrap_iter<*mut u32>,
    mut __comp: Serializer_OptimizeBackReferences_Lambda,
) {
    __partial_sort_7c90(__first, __middle, __last, &raw mut __comp);
}
