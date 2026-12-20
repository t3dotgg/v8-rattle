//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__algorithm/partial_sort.h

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
use crate::src::copies::lib::__algorithm::make_heap::{
    __Cr___make_heap__ClassicAlgPolicy_fn_ref_f32_ptr_f32_ptr_f32_ptr_fn_ref_33_72def,
    __Cr___make_heap__ClassicAlgPolicy_fn_ref_f32_ptr_f32_ptr_f32_ptr_fn_ref_33_cbe1f,
    __Cr___make_heap__ClassicAlgPolicy_fn_ref_f64_ptr_f64_ptr_f64_ptr_fn_ref_33_01430,
    __Cr___make_heap__ClassicAlgPolicy_fn_ref_f64_ptr_f64_ptr_f64_ptr_fn_ref_33_62d50,
    __Cr___make_heap__ClassicAlgPolicy_fn_ref_i16_ptr_i16_ptr_i16_ptr_fn_ref_33_3fed8,
    __Cr___make_heap__ClassicAlgPolicy_fn_ref_i16_ptr_i16_ptr_i16_ptr_fn_ref_33_92106,
    __Cr___make_heap__ClassicAlgPolicy_fn_ref_i32_ptr_i32_ptr_i32_ptr_fn_ref_33_e9b5d,
    __Cr___make_heap__ClassicAlgPolicy_fn_ref_i32_ptr_i32_ptr_i32_ptr_fn_ref_33_ffb32,
    __Cr___make_heap__ClassicAlgPolicy_fn_ref_i8_ptr_i8_ptr_i8_ptr_fn_ref_33_b8152,
    __Cr___make_heap__ClassicAlgPolicy_fn_ref_i8_ptr_i8_ptr_i8_ptr_fn_ref_33_f6102,
    __Cr___make_heap__ClassicAlgPolicy_fn_ref_u32_ptr_u32_ptr_u32_ptr_fn_ref_33_67a96,
    __Cr___make_heap__ClassicAlgPolicy_fn_ref_u32_ptr_u32_ptr_u32_ptr_fn_ref_33_b90e1,
    __Cr___make_heap__ClassicAlgPolicy_fn_ref_u8_ptr_u8_ptr_u8_ptr_fn_ref_33_011df,
    __Cr___make_heap__ClassicAlgPolicy_fn_ref_u8_ptr_u8_ptr_u8_ptr_fn_ref_33_e21e2, __make_heap_0232, __make_heap_0329,
    __make_heap_06e3, __make_heap_0847, __make_heap_1349, __make_heap_156e, __make_heap_173d, __make_heap_1952,
    __make_heap_1d04, __make_heap_2058, __make_heap_239c, __make_heap_2525, __make_heap_2870, __make_heap_2a0a,
    __make_heap_2df6, __make_heap_3be2, __make_heap_3fc0, __make_heap_449e, __make_heap_4709, __make_heap_49ce,
    __make_heap_4df3, __make_heap_5117, __make_heap_53f8, __make_heap_5d36, __make_heap_5d5e, __make_heap_5f7d,
    __make_heap_6205, __make_heap_624e, __make_heap_6819, __make_heap_6844, __make_heap_708b, __make_heap_719a,
    __make_heap_7a33, __make_heap_7c34, __make_heap_86ba, __make_heap_8b34, __make_heap_8c24, __make_heap_8f47,
    __make_heap_93c3, __make_heap_9445, __make_heap__ClassicAlgPolicy_fn_ref_u16_ptr, __make_heap__RangeAlgPolicy_c248,
    __make_heap__RangeAlgPolicy_dde7, __make_heap_a23f, __make_heap_a832, __make_heap_ab80, __make_heap_b0ea,
    __make_heap_b0ec, __make_heap_b1be, __make_heap_bf05, __make_heap_c0a1, __make_heap_c1fd, __make_heap_cc2a,
    __make_heap_d307, __make_heap_d563, __make_heap_d64c, __make_heap_d88e, __make_heap_dbe7, __make_heap_dfe8,
    __make_heap_e590, __make_heap_ed26, __make_heap_f112, __make_heap_f7d7, __make_heap_fc5c,
};
use crate::src::copies::lib::__algorithm::sift_down::{
    __sift_down_004a, __sift_down_0398, __sift_down_0ba0, __sift_down_0d89, __sift_down_0f57, __sift_down_1075,
    __sift_down_11cc, __sift_down_12e5, __sift_down_13a6, __sift_down_1a0d, __sift_down_1a4c, __sift_down_1cde,
    __sift_down_1efb, __sift_down_203a, __sift_down_216b, __sift_down_2315, __sift_down_2519, __sift_down_2584,
    __sift_down_2a39, __sift_down_3361, __sift_down_343b, __sift_down_3804, __sift_down_402a, __sift_down_40a8,
    __sift_down_464c, __sift_down_470e, __sift_down_48c6, __sift_down_4beb, __sift_down_55f6, __sift_down_58f0,
    __sift_down_5999, __sift_down_59f4, __sift_down_5a8b, __sift_down_5c7d, __sift_down_5cb0, __sift_down_5e52,
    __sift_down_5f1a, __sift_down_6130, __sift_down_6792, __sift_down_6e57, __sift_down_7720, __sift_down_7ba9,
    __sift_down_7dd5, __sift_down_8370, __sift_down_866c, __sift_down_8afa, __sift_down_8bfc, __sift_down_8bfe,
    __sift_down_94f7, __sift_down_9b1a, __sift_down_9dd5, __sift_down__RangeAlgPolicy_3019,
    __sift_down__RangeAlgPolicy_39ed, __sift_down_a177, __sift_down_a69f, __sift_down_af0f, __sift_down_b235,
    __sift_down_b29b, __sift_down_b66e, __sift_down_ba2f, __sift_down_bf2b, __sift_down_c29b, __sift_down_c832,
    __sift_down_cb2b, __sift_down_d003, __sift_down_d132, __sift_down_d169, __sift_down_d386, __sift_down_d88d,
    __sift_down_d8f5, __sift_down_db13, __sift_down_ddd2, __sift_down_e935, __sift_down_f03f, __sift_down_f13a,
    __sift_down_f65e, __sift_down_f75a, __sift_down_f8fa,
};
use crate::src::copies::lib::__algorithm::sort_heap::{
    __Cr___sort_heap__ClassicAlgPolicy_fn_ref_f32_ptr_f32_ptr_f32_ptr_fn_ref_34_1f3ef,
    __Cr___sort_heap__ClassicAlgPolicy_fn_ref_f32_ptr_f32_ptr_f32_ptr_fn_ref_34_c8dea,
    __Cr___sort_heap__ClassicAlgPolicy_fn_ref_f64_ptr_f64_ptr_f64_ptr_fn_ref_34_284b9,
    __Cr___sort_heap__ClassicAlgPolicy_fn_ref_f64_ptr_f64_ptr_f64_ptr_fn_ref_34_8eef5,
    __Cr___sort_heap__ClassicAlgPolicy_fn_ref_i16_ptr_i16_ptr_i16_ptr_fn_ref_34_41b8c,
    __Cr___sort_heap__ClassicAlgPolicy_fn_ref_i16_ptr_i16_ptr_i16_ptr_fn_ref_34_e4291,
    __Cr___sort_heap__ClassicAlgPolicy_fn_ref_i32_ptr_i32_ptr_i32_ptr_fn_ref_34_37d62,
    __Cr___sort_heap__ClassicAlgPolicy_fn_ref_i32_ptr_i32_ptr_i32_ptr_fn_ref_34_6bef1,
    __Cr___sort_heap__ClassicAlgPolicy_fn_ref_i8_ptr_i8_ptr_i8_ptr_fn_ref_34_04eef,
    __Cr___sort_heap__ClassicAlgPolicy_fn_ref_i8_ptr_i8_ptr_i8_ptr_fn_ref_34_1b2ff,
    __Cr___sort_heap__ClassicAlgPolicy_fn_ref_u32_ptr_u32_ptr_u32_ptr_fn_ref_34_50313,
    __Cr___sort_heap__ClassicAlgPolicy_fn_ref_u32_ptr_u32_ptr_u32_ptr_fn_ref_34_bb8c7,
    __Cr___sort_heap__ClassicAlgPolicy_fn_ref_u8_ptr_u8_ptr_u8_ptr_fn_ref_34_35e73,
    __Cr___sort_heap__ClassicAlgPolicy_fn_ref_u8_ptr_u8_ptr_u8_ptr_fn_ref_34_4d3fd, __sort_heap_022d, __sort_heap_03a8,
    __sort_heap_05a5, __sort_heap_08a4, __sort_heap_0b7b, __sort_heap_1011, __sort_heap_11fa, __sort_heap_1307,
    __sort_heap_131c, __sort_heap_13d8, __sort_heap_1477, __sort_heap_1b8f, __sort_heap_1c47, __sort_heap_2083,
    __sort_heap_2139, __sort_heap_26f5, __sort_heap_281c, __sort_heap_2b7d, __sort_heap_2fe6, __sort_heap_33e0,
    __sort_heap_342a, __sort_heap_3c80, __sort_heap_4405, __sort_heap_4552, __sort_heap_4a21, __sort_heap_5dba,
    __sort_heap_6af5, __sort_heap_7889, __sort_heap_78ae, __sort_heap_8139, __sort_heap_8448, __sort_heap_8698,
    __sort_heap_8a06, __sort_heap_8ba2, __sort_heap_8f6b, __sort_heap_9938, __sort_heap_9a4a, __sort_heap_9e72,
    __sort_heap_9ebb, __sort_heap_9ee5, __sort_heap__ClassicAlgPolicy_fn_ref_u16_ptr, __sort_heap__RangeAlgPolicy_432d,
    __sort_heap__RangeAlgPolicy_b18c, __sort_heap_a333, __sort_heap_a666, __sort_heap_ad9b, __sort_heap_af00,
    __sort_heap_b63d, __sort_heap_ba0e, __sort_heap_cccf, __sort_heap_d0aa, __sort_heap_d1a8, __sort_heap_d706,
    __sort_heap_d73a, __sort_heap_de67, __sort_heap_deff, __sort_heap_e27f, __sort_heap_e6c1, __sort_heap_e6de,
    __sort_heap_eac4, __sort_heap_f24f, __sort_heap_f37b, __sort_heap_fab2, __sort_heap_fff6,
};
use crate::src::copies::lib::__functional::operations::greater_i32;
use crate::src::copies::lib::__iterator::wrap_iter::{__wrap_iter_u32_ptr, op_eq___wrap_iter_u32_ptr_ref, op_sub_u32_ptr};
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
pub unsafe fn __partial_sort_impl_1654(
    __first: *mut FastIterateArray_Entry,
    __middle: *mut FastIterateArray_Entry,
    __last: *mut FastIterateArray_Entry,
    __comp: *mut FastIterateArray_Lambda,
) -> *mut FastIterateArray_Entry {
    if __first == __middle {
        return _IterOps__ClassicAlgPolicy::__Cr_next_Entry_ptr_Entry_ptr_Entry_ptr_143_e009e(__middle, __last);
    }
    __make_heap_7a33(__first, __middle, __comp);
    let len: isize = rt::ptr_diff(__middle, __first);
    let mut i = __middle;
    while i != __last {
        if FastIterateArray_Lambda::call(__comp, *i, *__first) {
            _IterOps__ClassicAlgPolicy::__Cr_iter_swap_Entry_ptr_ref_Entry_ptr_ref_Entry_ptr_ref_Entry_ptr_ref_137_e695a(i, __first);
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
    if op_eq___deque_iterator_31f5_ref(__first, __middle) {
        return _IterOps__ClassicAlgPolicy::next_e809(__middle, __last);
    }
    __make_heap_dfe8(__first, __middle, __comp);
    let len = op_sub(__middle, __first);
    let mut i = __middle;
    while !op_eq___deque_iterator_31f5_ref(i, __last) {
        if OptimizingCompileOutputQueue_InstallGeneratedBuiltins_Lambda::call(
            __comp,
            *i.op_deref(),
            *__first.op_deref(),
        ) {
            _IterOps__ClassicAlgPolicy::iter_swap_f0cb(i, __first);
            __sift_down_2315(__first, __comp, len, 0);
        }
        __deque_iterator_31f5::op_inc(&raw mut i);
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
    if op_eq___deque_iterator_933d_ref(__first, __middle) {
        return _IterOps__ClassicAlgPolicy::next_d982(__middle, __last);
    }
    __make_heap_1952(__first, __middle, __comp);
    let len = op_sub___deque_iterator_933d_ref(__middle, __first);
    let mut i = __middle;
    while !op_eq___deque_iterator_933d_ref(i, __last) {
        if CodeGenerator_AssembleCode_Lambda::call(__comp, *i.op_deref(), *__first.op_deref()) {
            _IterOps__ClassicAlgPolicy::iter_swap_d567(i, __first);
            __sift_down_d88d(__first, __comp, len, 0);
        }
        __deque_iterator_933d::op_inc(&raw mut i);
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
        return _IterOps__ClassicAlgPolicy::next_f09c(__middle, __last);
    }
    __make_heap_0329(__first, __middle, __comp);
    let len: isize = rt::ptr_diff(__middle, __first);
    let mut i = __middle;
    while i != __last {
        if PendingDependencies_InstallAllPredictable_Lambda::call(__comp, *i, *__first) {
            _IterOps__ClassicAlgPolicy::iter_swap_dbb7(i, __first);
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
        return _IterOps__ClassicAlgPolicy::next_i32_ptr(__middle, __last);
    }
    __make_heap_2058(__first, __middle, __comp);
    let len: isize = rt::ptr_diff(__middle, __first);
    let mut i = __middle;
    while i != __last {
        if GraphBuilder_Run_Lambda::call(__comp, *i as usize, *__first as usize) {
            _IterOps__ClassicAlgPolicy::iter_swap_i32_ptr_ref_i32_ptr_ref(i, __first);
            __sift_down_2a39(__first, __comp, len, 0);
        }
        i = i.add(1);
    }
    __sort_heap_342a(__first, __middle, __comp);
    i
}

#[inline]
pub unsafe fn __partial_sort_impl_3d14(
    __first: *mut pair_usize_u32,
    __middle: *mut pair_usize_u32,
    __last: *mut pair_usize_u32,
    __comp: *mut op_shl_Lambda_307,
) -> *mut pair_usize_u32 {
    if __first == __middle {
        return _IterOps__ClassicAlgPolicy::next_pair_usize_u32_ptr(__middle, __last);
    }
    __make_heap_6844(__first, __middle, __comp);
    let len: isize = rt::ptr_diff(__middle, __first);
    let mut i = __middle;
    while i != __last {
        if op_shl_Lambda_307::call(__comp, *i, *__first) {
            _IterOps__ClassicAlgPolicy::iter_swap_8fc0(i, __first);
            __sift_down_d132(__first, __comp, len, 0);
        }
        i = i.add(1);
    }
    __sort_heap_deff(__first, __middle, __comp);
    i
}

#[inline]
pub unsafe fn __partial_sort_impl_f738(
    __first: *mut pair_const_void_ptr_const_void_ptr,
    __middle: *mut pair_const_void_ptr_const_void_ptr,
    __last: *mut pair_const_void_ptr_const_void_ptr,
    __comp: *mut TracedHandles_GetNodeBounds_Lambda,
) -> *mut pair_const_void_ptr_const_void_ptr {
    if __first == __middle {
        return _IterOps__ClassicAlgPolicy::next_1a0a(__middle, __last);
    }
    __make_heap_dbe7(__first, __middle, __comp);
    let len: isize = rt::ptr_diff(__middle, __first);
    let mut i = __middle;
    while i != __last {
        if TracedHandles_GetNodeBounds_Lambda::call_b8ca(__comp, *i, *__first) {
            _IterOps__ClassicAlgPolicy::iter_swap_70e7(i, __first);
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
        return _IterOps__ClassicAlgPolicy::next_BasePage_ptr_ptr(__middle, __last);
    }
    __make_heap_7c34(__first, __middle, __comp);
    let len: isize = rt::ptr_diff(__middle, __first);
    let mut i = __middle;
    while i != __last {
        if PrepareForSweepVisitor_VisitNormalPageSpace_Lambda_927::call(__comp, *i, *__first) {
            _IterOps__ClassicAlgPolicy::iter_swap_d99d(i, __first);
            __sift_down_f75a(__first, __comp, len, 0);
        }
        i = i.add(1);
    }
    __sort_heap_e6de(__first, __middle, __comp);
    i
}

#[inline]
pub unsafe fn __partial_sort_impl_0a73(
    __first: *mut pair_usize_NormalPage_ptr,
    __middle: *mut pair_usize_NormalPage_ptr,
    __last: *mut pair_usize_NormalPage_ptr,
    __comp: *mut MarkCompactCollector_CollectEvacuationCandidates_Lambda,
) -> *mut pair_usize_NormalPage_ptr {
    if __first == __middle {
        return _IterOps__ClassicAlgPolicy::next_pair_usize_NormalPage_ptr_ptr(__middle, __last);
    }
    __make_heap_f7d7(__first, __middle, __comp);
    let len: isize = rt::ptr_diff(__middle, __first);
    let mut i = __middle;
    while i != __last {
        if MarkCompactCollector_CollectEvacuationCandidates_Lambda::call(__comp, *i, *__first) {
            _IterOps__ClassicAlgPolicy::iter_swap_92e1(i, __first);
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
        return _IterOps__ClassicAlgPolicy::next_ObjectData_ptr(__middle, __last);
    }
    __make_heap_bf05(__first, __middle, __comp);
    let len: isize = rt::ptr_diff(__middle, __first);
    let mut i = __middle;
    while i != __last {
        if ObjectStats_PrintJSON_Lambda_call_vector_ObjectData_Lambda::call(__comp, i, __first) {
            _IterOps__ClassicAlgPolicy::iter_swap_806f(i, __first);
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
        return _IterOps__ClassicAlgPolicy::next_ControlNode_ptr_ptr(__middle, __last);
    }
    __make_heap_86ba(__first, __middle, __comp);
    let len: isize = rt::ptr_diff(__middle, __first);
    let mut i = __middle;
    while i != __last {
        if HighestPostDominatingHole_16_Lambda::call(__comp, *i, *__first) {
            _IterOps__ClassicAlgPolicy::iter_swap_69e2(i, __first);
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
        return _IterOps__ClassicAlgPolicy::next_AtomicSlot(__middle, __last);
    }
    __make_heap_719a(__first, __middle, __comp);
    let len = crate::src::objects::slots_atomic::op_sub(__middle, __first);
    let mut i = __middle;
    while i.base.op_ne(__last.base) {
        if SortIndices_Lambda::call(__comp, i.op_deref().to_u32(), __first.op_deref().to_u32()) {
            _IterOps__ClassicAlgPolicy::iter_swap_AtomicSlot_ref_AtomicSlot_ref(i, __first);
            __sift_down_d386(__first, __comp, len, 0);
        }
        SlotBase_AtomicSlot_u32_4::op_inc(&raw mut i.base);
    }
    __sort_heap_a666(__first, __middle, __comp);
    i
}

#[inline]
pub unsafe fn __partial_sort_impl_5ec7(
    __first: *mut Handle_String_,
    __middle: *mut Handle_String_,
    __last: *mut Handle_String_,
    __comp: *mut Module_GetModuleNamespace_Lambda,
) -> *mut Handle_String_ {
    if __first == __middle {
        return _IterOps__ClassicAlgPolicy::next_Handle_String__ptr(__middle, __last);
    }
    __make_heap_d307(__first, __middle, __comp);
    let len: isize = rt::ptr_diff(__middle, __first);
    let mut i = __middle;
    while i != __last {
        if Module_GetModuleNamespace_Lambda::call(__comp, *i, *__first) {
            _IterOps__ClassicAlgPolicy::iter_swap_6b31(i, __first);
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
        return _IterOps__ClassicAlgPolicy::next_Variable_ptr_ptr(__middle, __last);
    }
    __make_heap_fc5c(__first, __middle, __comp);
    let len: isize = rt::ptr_diff(__middle, __first);
    let mut i = __middle;
    while i != __last {
        if CollectScopeTree_Lambda::call(__comp, *i, *__first) {
            _IterOps__ClassicAlgPolicy::iter_swap_93f6(i, __first);
            __sift_down_8bfc(__first, __comp, len, 0);
        }
        i = i.add(1);
    }
    __sort_heap_8139(__first, __middle, __comp);
    i
}

#[inline]
pub unsafe fn __partial_sort_impl_53b5(
    __first: __wrap_iter_u32_ptr,
    __middle: __wrap_iter_u32_ptr,
    __last: __wrap_iter_u32_ptr,
    __comp: *mut Serializer_OptimizeBackReferences_Lambda,
) -> __wrap_iter_u32_ptr {
    if op_eq___wrap_iter_u32_ptr_ref(__first, __middle) {
        return _IterOps__ClassicAlgPolicy::next___wrap_iter_u32_ptr(__middle, __last);
    }
    __make_heap_5d5e(__first, __middle, __comp);
    let len = op_sub_u32_ptr(__middle, __first);
    let mut i = __middle;
    while !op_eq___wrap_iter_u32_ptr_ref(i, __last) {
        if Serializer_OptimizeBackReferences_Lambda::call(__comp, *i.op_deref(), *__first.op_deref()) {
            _IterOps__ClassicAlgPolicy::iter_swap_4b3b(i, __first);
            __sift_down_004a(__first, __comp, len, 0);
        }
        __wrap_iter_u32_ptr::op_inc(&raw mut i);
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
        return _IterOps__ClassicAlgPolicy::next_Cluster_ptr_ptr(__middle, __last);
    }
    __make_heap_ab80(__first, __middle, __comp);
    let len: isize = rt::ptr_diff(__middle, __first);
    let mut i = __middle;
    while i != __last {
        if BuiltinsSorter_SortClusters_Lambda_144::call(__comp, *i, *__first) {
            _IterOps__ClassicAlgPolicy::iter_swap_5173(i, __first);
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
        return _IterOps__ClassicAlgPolicy::next_BuiltinDensitySlot_ptr(__middle, __last);
    }
    __make_heap_2df6(__first, __middle, __comp);
    let len: isize = rt::ptr_diff(__middle, __first);
    let mut i = __middle;
    while i != __last {
        if BuiltinsSorter_InitializeClusters_Lambda::call(__comp, *i, *__first) {
            _IterOps__ClassicAlgPolicy::iter_swap_31f1(i, __first);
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
        return _IterOps__ClassicAlgPolicy::next_Slot_ptr(__middle, __last);
    }
    __make_heap_6819(__first, __middle, __comp);
    let len: isize = rt::ptr_diff(__middle, __first);
    let mut i = __middle;
    while i != __last {
        if LiftoffStackSlots_SortInPushOrder_Lambda::call(__comp, i, __first) {
            _IterOps__ClassicAlgPolicy::iter_swap_Slot_ptr_ref_Slot_ptr_ref(i, __first);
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
        return _IterOps__ClassicAlgPolicy::next_unique_ptr_WasmCode_ptr(__middle, __last);
    }
    __make_heap_ed26(__first, __middle, __comp);
    let len: isize = rt::ptr_diff(__middle, __first);
    let mut i = __middle;
    while i != __last {
        if NativeModule_TransferNewOwnedCodeLocked_Lambda::call(__comp, *i, *__first) {
            _IterOps__ClassicAlgPolicy::iter_swap_8c2e(i, __first);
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
        return _IterOps__ClassicAlgPolicy::next_u32_ptr(__middle, __last);
    }
    __make_heap_06e3(__first, __middle, __comp);
    let len: isize = rt::ptr_diff(__middle, __first);
    let mut i = __middle;
    while i != __last {
        if ExternalReferenceList_ctor_Lambda::call(__comp, *i, *__first) {
            _IterOps__ClassicAlgPolicy::iter_swap_u32_ptr_ref_u32_ptr_ref(i, __first);
            __sift_down_470e(__first, __comp, len, 0);
        }
        i = i.add(1);
    }
    __sort_heap_9e72(__first, __middle, __comp);
    i
}

#[inline]
pub unsafe fn __partial_sort_impl_124c(
    __first: *mut *mut WasmCode,
    __middle: *mut *mut WasmCode,
    __last: *mut *mut WasmCode,
    __comp: *mut WasmWrapperCache_StackEntryWrapperCacheKey_Free_Lambda,
) -> *mut *mut WasmCode {
    if __first == __middle {
        return _IterOps__ClassicAlgPolicy::next_WasmCode_ptr_ptr(__middle, __last);
    }
    __make_heap_2870(__first, __middle, __comp);
    let len: isize = rt::ptr_diff(__middle, __first);
    let mut i = __middle;
    while i != __last {
        if WasmWrapperCache_StackEntryWrapperCacheKey_Free_Lambda::call(__comp, *i, *__first) {
            _IterOps__ClassicAlgPolicy::iter_swap_53ee(i, __first);
            __sift_down_0ba0(__first, __comp, len, 0);
        }
        i = i.add(1);
    }
    __sort_heap_05a5(__first, __middle, __comp);
    i
}

#[inline]
pub unsafe fn __partial_sort_impl_1251(
    __first: *mut *mut WasmCode,
    __middle: *mut *mut WasmCode,
    __last: *mut *mut WasmCode,
    __comp: *mut WasmWrapperCache_ImportWrapperCacheKey_Free_Lambda,
) -> *mut *mut WasmCode {
    if __first == __middle {
        return _IterOps__ClassicAlgPolicy::next_WasmCode_ptr_ptr(__middle, __last);
    }
    __make_heap_b0ec(__first, __middle, __comp);
    let len: isize = rt::ptr_diff(__middle, __first);
    let mut i = __middle;
    while i != __last {
        if WasmWrapperCache_ImportWrapperCacheKey_Free_Lambda::call(__comp, *i, *__first) {
            _IterOps__ClassicAlgPolicy::iter_swap_53ee(i, __first);
            __sift_down_1efb(__first, __comp, len, 0);
        }
        i = i.add(1);
    }
    __sort_heap_26f5(__first, __middle, __comp);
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
        return _IterOps__ClassicAlgPolicy::next_BreakLocation_ptr(__middle, __last);
    }
    __make_heap_4709(__first, __middle, __comp);
    let len: isize = rt::ptr_diff(__middle, __first);
    let mut i = __middle;
    while i != __last {
        if rt::known(*__comp)(i, __first) {
            _IterOps__ClassicAlgPolicy::iter_swap_39c3(i, __first);
            __sift_down_2584(__first, __comp, len, 0);
        }
        i = i.add(1);
    }
    __sort_heap_9a4a(__first, __middle, __comp);
    i
}

#[inline]
pub unsafe fn __partial_sort_impl_a78f(
    __first: *mut CoverageBlock,
    __middle: *mut CoverageBlock,
    __last: *mut CoverageBlock,
    __comp: *mut Option<unsafe fn(*const CoverageBlock, *const CoverageBlock) -> bool>,
) -> *mut CoverageBlock {
    if __first == __middle {
        return _IterOps__ClassicAlgPolicy::next_CoverageBlock_ptr(__middle, __last);
    }
    __make_heap_1349(__first, __middle, __comp);
    let len: isize = rt::ptr_diff(__middle, __first);
    let mut i = __middle;
    while i != __last {
        if rt::known(*__comp)(i, __first) {
            _IterOps__ClassicAlgPolicy::iter_swap_189f(i, __first);
            __sift_down_40a8(__first, __comp, len, 0);
        }
        i = i.add(1);
    }
    __sort_heap_2139(__first, __middle, __comp);
    i
}

#[inline]
pub unsafe fn __partial_sort_impl_fb47(
    __first: *mut *mut NormalPage,
    __middle: *mut *mut NormalPage,
    __last: *mut *mut NormalPage,
    __comp: *mut Option<unsafe fn(*const NormalPage, *const NormalPage) -> bool>,
) -> *mut *mut NormalPage {
    if __first == __middle {
        return _IterOps__ClassicAlgPolicy::next_NormalPage_ptr_ptr(__middle, __last);
    }
    __make_heap_4df3(__first, __middle, __comp);
    let len: isize = rt::ptr_diff(__middle, __first);
    let mut i = __middle;
    while i != __last {
        if rt::known(*__comp)(*i, *__first) {
            _IterOps__ClassicAlgPolicy::iter_swap_d92e(i, __first);
            __sift_down_c29b(__first, __comp, len, 0);
        }
        i = i.add(1);
    }
    __sort_heap_3c80(__first, __middle, __comp);
    i
}

#[inline]
pub unsafe fn __partial_sort_impl_1993(
    __first: *mut NumberFormatSpan,
    __middle: *mut NumberFormatSpan,
    __last: *mut NumberFormatSpan,
    __comp: *mut Option<unsafe fn(*const NumberFormatSpan, *const NumberFormatSpan) -> bool>,
) -> *mut NumberFormatSpan {
    if __first == __middle {
        return _IterOps__ClassicAlgPolicy::next_NumberFormatSpan_ptr(__middle, __last);
    }
    __make_heap_0847(__first, __middle, __comp);
    let len: isize = rt::ptr_diff(__middle, __first);
    let mut i = __middle;
    while i != __last {
        if rt::known(*__comp)(i, __first) {
            _IterOps__ClassicAlgPolicy::iter_swap_14bb(i, __first);
            __sift_down_e935(__first, __comp, len, 0);
        }
        i = i.add(1);
    }
    __sort_heap_2b7d(__first, __middle, __comp);
    i
}

#[inline]
pub unsafe fn __partial_sort_impl_79ec(
    __first: *mut *mut MoveOperands,
    __middle: *mut *mut MoveOperands,
    __last: *mut *mut MoveOperands,
    __comp: *mut Option<unsafe fn(*const MoveOperands, *const MoveOperands) -> bool>,
) -> *mut *mut MoveOperands {
    if __first == __middle {
        return _IterOps__ClassicAlgPolicy::next_MoveOperands_ptr_ptr(__middle, __last);
    }
    __make_heap_2525(__first, __middle, __comp);
    let len: isize = rt::ptr_diff(__middle, __first);
    let mut i = __middle;
    while i != __last {
        if rt::known(*__comp)(*i, *__first) {
            _IterOps__ClassicAlgPolicy::iter_swap_d4fa(i, __first);
            __sift_down_9b1a(__first, __comp, len, 0);
        }
        i = i.add(1);
    }
    __sort_heap_f24f(__first, __middle, __comp);
    i
}

#[inline]
pub unsafe fn __partial_sort_impl_2fa9(
    __first: *mut f64,
    __middle: *mut f64,
    __last: *mut f64,
    __comp: *mut Option<unsafe fn(f64, f64) -> bool>,
) -> *mut f64 {
    if __first == __middle {
        return _IterOps__ClassicAlgPolicy::next_f64_ptr(__middle, __last);
    }
    __Cr___make_heap__ClassicAlgPolicy_fn_ref_f64_ptr_f64_ptr_f64_ptr_fn_ref_33_01430(__first, __middle, __comp);
    let len: isize = rt::ptr_diff(__middle, __first);
    let mut i = __middle;
    while i != __last {
        if rt::known(*__comp)(*i, *__first) {
            _IterOps__ClassicAlgPolicy::iter_swap_f64_ptr_ref_f64_ptr_ref(i, __first);
            __sift_down_12e5(__first, __comp, len, 0);
        }
        i = i.add(1);
    }
    __Cr___sort_heap__ClassicAlgPolicy_fn_ref_f64_ptr_f64_ptr_f64_ptr_fn_ref_34_284b9(__first, __middle, __comp);
    i
}

#[inline]
pub unsafe fn __partial_sort_impl_a819(
    __first: UnalignedSlot_f64,
    __middle: UnalignedSlot_f64,
    __last: UnalignedSlot_f64,
    __comp: *mut Option<unsafe fn(f64, f64) -> bool>,
) -> UnalignedSlot_f64 {
    if __first.base.op_eq(__middle.base) {
        return _IterOps__ClassicAlgPolicy::next_UnalignedSlot_f64(__middle, __last);
    }
    __make_heap_c1fd(__first, __middle, __comp);
    let len = op_sub_UnalignedSlot_f64(__middle, __first);
    let mut i = __middle;
    while i.base.op_ne(__last.base) {
        if rt::known(*__comp)(i.op_deref().to_f64(), __first.op_deref().to_f64()) {
            _IterOps__ClassicAlgPolicy::iter_swap_7fa0(i, __first);
            __sift_down_1a0d(__first, __comp, len, 0);
        }
        SlotBase_UnalignedSlot_f64_f64_1::op_inc(&raw mut i.base);
    }
    __sort_heap_022d(__first, __middle, __comp);
    i
}

#[inline]
pub unsafe fn __partial_sort_impl_0643(
    __first: *mut f32,
    __middle: *mut f32,
    __last: *mut f32,
    __comp: *mut Option<unsafe fn(f32, f32) -> bool>,
) -> *mut f32 {
    if __first == __middle {
        return _IterOps__ClassicAlgPolicy::next_f32_ptr(__middle, __last);
    }
    __Cr___make_heap__ClassicAlgPolicy_fn_ref_f32_ptr_f32_ptr_f32_ptr_fn_ref_33_cbe1f(__first, __middle, __comp);
    let len: isize = rt::ptr_diff(__middle, __first);
    let mut i = __middle;
    while i != __last {
        if rt::known(*__comp)(*i, *__first) {
            _IterOps__ClassicAlgPolicy::iter_swap_f32_ptr_ref_f32_ptr_ref(i, __first);
            __sift_down_5f1a(__first, __comp, len, 0);
        }
        i = i.add(1);
    }
    __Cr___sort_heap__ClassicAlgPolicy_fn_ref_f32_ptr_f32_ptr_f32_ptr_fn_ref_34_1f3ef(__first, __middle, __comp);
    i
}

#[inline]
pub unsafe fn __partial_sort_impl_8870(
    __first: UnalignedSlot_f32,
    __middle: UnalignedSlot_f32,
    __last: UnalignedSlot_f32,
    __comp: *mut Option<unsafe fn(f32, f32) -> bool>,
) -> UnalignedSlot_f32 {
    if __first.base.op_eq(__middle.base) {
        return _IterOps__ClassicAlgPolicy::next_UnalignedSlot_f32(__middle, __last);
    }
    __make_heap_a23f(__first, __middle, __comp);
    let len = op_sub_UnalignedSlot_f32(__middle, __first);
    let mut i = __middle;
    while i.base.op_ne(__last.base) {
        if rt::known(*__comp)(i.op_deref().to_f32(), __first.op_deref().to_f32()) {
            _IterOps__ClassicAlgPolicy::iter_swap_91e4(i, __first);
            __sift_down_5c7d(__first, __comp, len, 0);
        }
        SlotBase_UnalignedSlot_f32_f32_1::op_inc(&raw mut i.base);
    }
    __sort_heap_2083(__first, __middle, __comp);
    i
}

#[inline]
pub unsafe fn __partial_sort_impl_8e76(
    __first: *mut i32,
    __middle: *mut i32,
    __last: *mut i32,
    __comp: *mut Option<unsafe fn(i32, i32) -> bool>,
) -> *mut i32 {
    if __first == __middle {
        return _IterOps__ClassicAlgPolicy::next_i32_ptr(__middle, __last);
    }
    __Cr___make_heap__ClassicAlgPolicy_fn_ref_i32_ptr_i32_ptr_i32_ptr_fn_ref_33_ffb32(__first, __middle, __comp);
    let len: isize = rt::ptr_diff(__middle, __first);
    let mut i = __middle;
    while i != __last {
        if rt::known(*__comp)(*i, *__first) {
            _IterOps__ClassicAlgPolicy::iter_swap_i32_ptr_ref_i32_ptr_ref(i, __first);
            __sift_down_2519(__first, __comp, len, 0);
        }
        i = i.add(1);
    }
    __Cr___sort_heap__ClassicAlgPolicy_fn_ref_i32_ptr_i32_ptr_i32_ptr_fn_ref_34_6bef1(__first, __middle, __comp);
    i
}

#[inline]
pub unsafe fn __partial_sort_impl_67c8(
    __first: UnalignedSlot_i32,
    __middle: UnalignedSlot_i32,
    __last: UnalignedSlot_i32,
    __comp: *mut Option<unsafe fn(i32, i32) -> bool>,
) -> UnalignedSlot_i32 {
    if __first.base.op_eq(__middle.base) {
        return _IterOps__ClassicAlgPolicy::next_UnalignedSlot_i32(__middle, __last);
    }
    __make_heap_c0a1(__first, __middle, __comp);
    let len = op_sub_UnalignedSlot_i32(__middle, __first);
    let mut i = __middle;
    while i.base.op_ne(__last.base) {
        if rt::known(*__comp)(i.op_deref().to_i32(), __first.op_deref().to_i32()) {
            _IterOps__ClassicAlgPolicy::iter_swap_2f70(i, __first);
            __sift_down_1075(__first, __comp, len, 0);
        }
        SlotBase_UnalignedSlot_i32_i32_1::op_inc(&raw mut i.base);
    }
    __sort_heap_cccf(__first, __middle, __comp);
    i
}

#[inline]
pub unsafe fn __partial_sort_impl_ba4b(
    __first: *mut isize,
    __middle: *mut isize,
    __last: *mut isize,
    __comp: *mut Option<unsafe fn(isize, isize) -> bool>,
) -> *mut isize {
    if __first == __middle {
        return _IterOps__ClassicAlgPolicy::next_isize_ptr(__middle, __last);
    }
    __make_heap_0232(__first, __middle, __comp);
    let len: isize = rt::ptr_diff(__middle, __first);
    let mut i = __middle;
    while i != __last {
        if rt::known(*__comp)(*i, *__first) {
            _IterOps__ClassicAlgPolicy::iter_swap_isize_ptr_ref_isize_ptr_ref(i, __first);
            __sift_down_d8f5(__first, __comp, len, 0);
        }
        i = i.add(1);
    }
    __sort_heap_4a21(__first, __middle, __comp);
    i
}

#[inline]
pub unsafe fn __partial_sort_impl_54d8(
    __first: UnalignedSlot_isize,
    __middle: UnalignedSlot_isize,
    __last: UnalignedSlot_isize,
    __comp: *mut Option<unsafe fn(isize, isize) -> bool>,
) -> UnalignedSlot_isize {
    if __first.base.op_eq(__middle.base) {
        return _IterOps__ClassicAlgPolicy::next_UnalignedSlot_isize(__middle, __last);
    }
    __make_heap_5f7d(__first, __middle, __comp);
    let len = op_sub_UnalignedSlot_isize(__middle, __first);
    let mut i = __middle;
    while i.base.op_ne(__last.base) {
        if rt::known(*__comp)(i.op_deref().to_isize(), __first.op_deref().to_isize()) {
            _IterOps__ClassicAlgPolicy::iter_swap_2fa1(i, __first);
            __sift_down_bf2b(__first, __comp, len, 0);
        }
        SlotBase_UnalignedSlot_isize_isize_1::op_inc(&raw mut i.base);
    }
    __sort_heap_08a4(__first, __middle, __comp);
    i
}

#[inline]
pub unsafe fn __partial_sort_impl_3a3b(
    __first: *mut i16,
    __middle: *mut i16,
    __last: *mut i16,
    __comp: *mut Option<unsafe fn(i16, i16) -> bool>,
) -> *mut i16 {
    if __first == __middle {
        return _IterOps__ClassicAlgPolicy::next_i16_ptr(__middle, __last);
    }
    __Cr___make_heap__ClassicAlgPolicy_fn_ref_i16_ptr_i16_ptr_i16_ptr_fn_ref_33_3fed8(__first, __middle, __comp);
    let len: isize = rt::ptr_diff(__middle, __first);
    let mut i = __middle;
    while i != __last {
        if rt::known(*__comp)(*i, *__first) {
            _IterOps__ClassicAlgPolicy::iter_swap_i16_ptr_ref_i16_ptr_ref(i, __first);
            __sift_down_f03f(__first, __comp, len, 0);
        }
        i = i.add(1);
    }
    __Cr___sort_heap__ClassicAlgPolicy_fn_ref_i16_ptr_i16_ptr_i16_ptr_fn_ref_34_e4291(__first, __middle, __comp);
    i
}

#[inline]
pub unsafe fn __partial_sort_impl_ce28(
    __first: UnalignedSlot_i16,
    __middle: UnalignedSlot_i16,
    __last: UnalignedSlot_i16,
    __comp: *mut Option<unsafe fn(i16, i16) -> bool>,
) -> UnalignedSlot_i16 {
    if __first.base.op_eq(__middle.base) {
        return _IterOps__ClassicAlgPolicy::next_UnalignedSlot_i16(__middle, __last);
    }
    __make_heap_49ce(__first, __middle, __comp);
    let len = op_sub_UnalignedSlot_i16(__middle, __first);
    let mut i = __middle;
    while i.base.op_ne(__last.base) {
        if rt::known(*__comp)(i.op_deref().to_i16(), __first.op_deref().to_i16()) {
            _IterOps__ClassicAlgPolicy::iter_swap_a1d9(i, __first);
            __sift_down_9dd5(__first, __comp, len, 0);
        }
        SlotBase_UnalignedSlot_i16_i16_1::op_inc(&raw mut i.base);
    }
    __sort_heap_8448(__first, __middle, __comp);
    i
}

#[inline]
pub unsafe fn __partial_sort_impl_2ba0(
    __first: *mut i8,
    __middle: *mut i8,
    __last: *mut i8,
    __comp: *mut Option<unsafe fn(i8, i8) -> bool>,
) -> *mut i8 {
    if __first == __middle {
        return _IterOps__ClassicAlgPolicy::__Cr_next_i8_ptr_i8_ptr_i8_ptr_143_eff4a(__middle, __last);
    }
    __Cr___make_heap__ClassicAlgPolicy_fn_ref_i8_ptr_i8_ptr_i8_ptr_fn_ref_33_f6102(__first, __middle, __comp);
    let len: isize = rt::ptr_diff(__middle, __first);
    let mut i = __middle;
    while i != __last {
        if rt::known(*__comp)(*i, *__first) {
            _IterOps__ClassicAlgPolicy::__Cr_iter_swap_i8_ptr_ref_i8_ptr_ref_i8_ptr_ref_i8_ptr_ref_137_36620(
                i, __first,
            );
            __sift_down_7dd5(__first, __comp, len, 0);
        }
        i = i.add(1);
    }
    __Cr___sort_heap__ClassicAlgPolicy_fn_ref_i8_ptr_i8_ptr_i8_ptr_fn_ref_34_04eef(__first, __middle, __comp);
    i
}

#[inline]
pub unsafe fn __partial_sort_impl_7995(
    __first: UnalignedSlot_i8,
    __middle: UnalignedSlot_i8,
    __last: UnalignedSlot_i8,
    __comp: *mut Option<unsafe fn(i8, i8) -> bool>,
) -> UnalignedSlot_i8 {
    if __first.base.op_eq(__middle.base) {
        return _IterOps__ClassicAlgPolicy::next_UnalignedSlot_i8(__middle, __last);
    }
    __make_heap_624e(__first, __middle, __comp);
    let len = crate::src::objects::slots::op_sub(__middle, __first);
    let mut i = __middle;
    while i.base.op_ne(__last.base) {
        if rt::known(*__comp)(i.op_deref().to_i8(), __first.op_deref().to_i8()) {
            _IterOps__ClassicAlgPolicy::iter_swap_b4aa(i, __first);
            __sift_down_464c(__first, __comp, len, 0);
        }
        SlotBase_UnalignedSlot_i8_i8_1::op_inc(&raw mut i.base);
    }
    __sort_heap_1477(__first, __middle, __comp);
    i
}

#[inline]
pub unsafe fn __partial_sort_impl_8a93(
    __first: *mut u8,
    __middle: *mut u8,
    __last: *mut u8,
    __comp: *mut Option<unsafe fn(u8, u8) -> bool>,
) -> *mut u8 {
    if __first == __middle {
        return _IterOps__ClassicAlgPolicy::next_u8_ptr(__middle, __last);
    }
    __Cr___make_heap__ClassicAlgPolicy_fn_ref_u8_ptr_u8_ptr_u8_ptr_fn_ref_33_e21e2(__first, __middle, __comp);
    let len: isize = rt::ptr_diff(__middle, __first);
    let mut i = __middle;
    while i != __last {
        if rt::known(*__comp)(*i, *__first) {
            _IterOps__ClassicAlgPolicy::iter_swap_u8_ptr_ref_u8_ptr_ref(i, __first);
            __sift_down_5e52(__first, __comp, len, 0);
        }
        i = i.add(1);
    }
    __Cr___sort_heap__ClassicAlgPolicy_fn_ref_u8_ptr_u8_ptr_u8_ptr_fn_ref_34_4d3fd(__first, __middle, __comp);
    i
}

#[inline]
pub unsafe fn __partial_sort_impl_5fb3(
    __first: UnalignedSlot_u8,
    __middle: UnalignedSlot_u8,
    __last: UnalignedSlot_u8,
    __comp: *mut Option<unsafe fn(u8, u8) -> bool>,
) -> UnalignedSlot_u8 {
    if __first.base.op_eq(__middle.base) {
        return _IterOps__ClassicAlgPolicy::next_UnalignedSlot_u8(__middle, __last);
    }
    __make_heap_cc2a(__first, __middle, __comp);
    let len = op_sub_UnalignedSlot_u8(__middle, __first);
    let mut i = __middle;
    while i.base.op_ne(__last.base) {
        if rt::known(*__comp)(i.op_deref().to_u8(), __first.op_deref().to_u8()) {
            _IterOps__ClassicAlgPolicy::iter_swap_0d41(i, __first);
            __sift_down_d169(__first, __comp, len, 0);
        }
        SlotBase_UnalignedSlot_u8_u8_1::op_inc(&raw mut i.base);
    }
    __sort_heap_11fa(__first, __middle, __comp);
    i
}

#[inline]
pub unsafe fn __partial_sort_impl_6a62(
    __first: *mut u32,
    __middle: *mut u32,
    __last: *mut u32,
    __comp: *mut Option<unsafe fn(u32, u32) -> bool>,
) -> *mut u32 {
    if __first == __middle {
        return _IterOps__ClassicAlgPolicy::next_u32_ptr(__middle, __last);
    }
    __Cr___make_heap__ClassicAlgPolicy_fn_ref_u32_ptr_u32_ptr_u32_ptr_fn_ref_33_67a96(__first, __middle, __comp);
    let len: isize = rt::ptr_diff(__middle, __first);
    let mut i = __middle;
    while i != __last {
        if rt::known(*__comp)(*i, *__first) {
            _IterOps__ClassicAlgPolicy::iter_swap_u32_ptr_ref_u32_ptr_ref(i, __first);
            __sift_down_1cde(__first, __comp, len, 0);
        }
        i = i.add(1);
    }
    __Cr___sort_heap__ClassicAlgPolicy_fn_ref_u32_ptr_u32_ptr_u32_ptr_fn_ref_34_bb8c7(__first, __middle, __comp);
    i
}

#[inline]
pub unsafe fn __partial_sort_impl_aea6(
    __first: UnalignedSlot_u32,
    __middle: UnalignedSlot_u32,
    __last: UnalignedSlot_u32,
    __comp: *mut Option<unsafe fn(u32, u32) -> bool>,
) -> UnalignedSlot_u32 {
    if __first.base.op_eq(__middle.base) {
        return _IterOps__ClassicAlgPolicy::next_UnalignedSlot_u32(__middle, __last);
    }
    __make_heap_93c3(__first, __middle, __comp);
    let len = op_sub_UnalignedSlot_u32(__middle, __first);
    let mut i = __middle;
    while i.base.op_ne(__last.base) {
        if rt::known(*__comp)(i.op_deref().to_u32(), __first.op_deref().to_u32()) {
            _IterOps__ClassicAlgPolicy::iter_swap_5bea(i, __first);
            __sift_down_94f7(__first, __comp, len, 0);
        }
        SlotBase_UnalignedSlot_u32_u32_1::op_inc(&raw mut i.base);
    }
    __sort_heap_03a8(__first, __middle, __comp);
    i
}

#[inline]
pub unsafe fn __partial_sort_impl_b4bb(
    __first: *mut usize,
    __middle: *mut usize,
    __last: *mut usize,
    __comp: *mut Option<unsafe fn(usize, usize) -> bool>,
) -> *mut usize {
    if __first == __middle {
        return _IterOps__ClassicAlgPolicy::next_usize_ptr(__middle, __last);
    }
    __make_heap_708b(__first, __middle, __comp);
    let len: isize = rt::ptr_diff(__middle, __first);
    let mut i = __middle;
    while i != __last {
        if rt::known(*__comp)(*i, *__first) {
            _IterOps__ClassicAlgPolicy::iter_swap_usize_ptr_ref_usize_ptr_ref(i, __first);
            __sift_down_c832(__first, __comp, len, 0);
        }
        i = i.add(1);
    }
    __sort_heap_2fe6(__first, __middle, __comp);
    i
}

#[inline]
pub unsafe fn __partial_sort_impl_d8f1(
    __first: UnalignedSlot_usize,
    __middle: UnalignedSlot_usize,
    __last: UnalignedSlot_usize,
    __comp: *mut Option<unsafe fn(usize, usize) -> bool>,
) -> UnalignedSlot_usize {
    if __first.base.op_eq(__middle.base) {
        return _IterOps__ClassicAlgPolicy::next_UnalignedSlot_usize(__middle, __last);
    }
    __make_heap_8b34(__first, __middle, __comp);
    let len = op_sub_UnalignedSlot_usize(__middle, __first);
    let mut i = __middle;
    while i.base.op_ne(__last.base) {
        if rt::known(*__comp)(i.op_deref().to_usize(), __first.op_deref().to_usize()) {
            _IterOps__ClassicAlgPolicy::iter_swap_ea4c(i, __first);
            __sift_down_3804(__first, __comp, len, 0);
        }
        SlotBase_UnalignedSlot_usize_usize_1::op_inc(&raw mut i.base);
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
        return _IterOps__ClassicAlgPolicy::next_f64_ptr(__middle, __last);
    }
    __Cr___make_heap__ClassicAlgPolicy_fn_ref_f64_ptr_f64_ptr_f64_ptr_fn_ref_33_62d50(__first, __middle, __comp);
    let len: isize = rt::ptr_diff(__middle, __first);
    let mut i = __middle;
    while i != __last {
        if rt::known(*__comp)(rt::f64_to_u16(*i), rt::f64_to_u16(*__first)) {
            _IterOps__ClassicAlgPolicy::iter_swap_f64_ptr_ref_f64_ptr_ref(i, __first);
            __sift_down_59f4(__first, __comp, len, 0);
        }
        i = i.add(1);
    }
    __Cr___sort_heap__ClassicAlgPolicy_fn_ref_f64_ptr_f64_ptr_f64_ptr_fn_ref_34_8eef5(__first, __middle, __comp);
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
        return _IterOps__ClassicAlgPolicy::next_f32_ptr(__middle, __last);
    }
    __Cr___make_heap__ClassicAlgPolicy_fn_ref_f32_ptr_f32_ptr_f32_ptr_fn_ref_33_72def(__first, __middle, __comp);
    let len: isize = rt::ptr_diff(__middle, __first);
    let mut i = __middle;
    while i != __last {
        if rt::known(*__comp)(rt::f32_to_u16(*i), rt::f32_to_u16(*__first)) {
            _IterOps__ClassicAlgPolicy::iter_swap_f32_ptr_ref_f32_ptr_ref(i, __first);
            __sift_down_af0f(__first, __comp, len, 0);
        }
        i = i.add(1);
    }
    __Cr___sort_heap__ClassicAlgPolicy_fn_ref_f32_ptr_f32_ptr_f32_ptr_fn_ref_34_c8dea(__first, __middle, __comp);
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
        return _IterOps__ClassicAlgPolicy::next_i32_ptr(__middle, __last);
    }
    __Cr___make_heap__ClassicAlgPolicy_fn_ref_i32_ptr_i32_ptr_i32_ptr_fn_ref_33_e9b5d(__first, __middle, __comp);
    let len: isize = rt::ptr_diff(__middle, __first);
    let mut i = __middle;
    while i != __last {
        if rt::known(*__comp)(*i as u16, *__first as u16) {
            _IterOps__ClassicAlgPolicy::iter_swap_i32_ptr_ref_i32_ptr_ref(i, __first);
            __sift_down_3361(__first, __comp, len, 0);
        }
        i = i.add(1);
    }
    __Cr___sort_heap__ClassicAlgPolicy_fn_ref_i32_ptr_i32_ptr_i32_ptr_fn_ref_34_37d62(__first, __middle, __comp);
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
        return _IterOps__ClassicAlgPolicy::next_isize_ptr(__middle, __last);
    }
    __make_heap_239c(__first, __middle, __comp);
    let len: isize = rt::ptr_diff(__middle, __first);
    let mut i = __middle;
    while i != __last {
        if rt::known(*__comp)(*i as u16, *__first as u16) {
            _IterOps__ClassicAlgPolicy::iter_swap_isize_ptr_ref_isize_ptr_ref(i, __first);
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
        return _IterOps__ClassicAlgPolicy::next_i16_ptr(__middle, __last);
    }
    __Cr___make_heap__ClassicAlgPolicy_fn_ref_i16_ptr_i16_ptr_i16_ptr_fn_ref_33_92106(__first, __middle, __comp);
    let len: isize = rt::ptr_diff(__middle, __first);
    let mut i = __middle;
    while i != __last {
        if rt::known(*__comp)(*i as u16, *__first as u16) {
            _IterOps__ClassicAlgPolicy::iter_swap_i16_ptr_ref_i16_ptr_ref(i, __first);
            __sift_down_343b(__first, __comp, len, 0);
        }
        i = i.add(1);
    }
    __Cr___sort_heap__ClassicAlgPolicy_fn_ref_i16_ptr_i16_ptr_i16_ptr_fn_ref_34_41b8c(__first, __middle, __comp);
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
        return _IterOps__ClassicAlgPolicy::__Cr_next_i8_ptr_i8_ptr_i8_ptr_143_eff4a(__middle, __last);
    }
    __Cr___make_heap__ClassicAlgPolicy_fn_ref_i8_ptr_i8_ptr_i8_ptr_fn_ref_33_b8152(__first, __middle, __comp);
    let len: isize = rt::ptr_diff(__middle, __first);
    let mut i = __middle;
    while i != __last {
        if rt::known(*__comp)(*i as u16, *__first as u16) {
            _IterOps__ClassicAlgPolicy::__Cr_iter_swap_i8_ptr_ref_i8_ptr_ref_i8_ptr_ref_i8_ptr_ref_137_36620(
                i, __first,
            );
            __sift_down_f65e(__first, __comp, len, 0);
        }
        i = i.add(1);
    }
    __Cr___sort_heap__ClassicAlgPolicy_fn_ref_i8_ptr_i8_ptr_i8_ptr_fn_ref_34_1b2ff(__first, __middle, __comp);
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
        return _IterOps__ClassicAlgPolicy::next_u8_ptr(__middle, __last);
    }
    __Cr___make_heap__ClassicAlgPolicy_fn_ref_u8_ptr_u8_ptr_u8_ptr_fn_ref_33_011df(__first, __middle, __comp);
    let len: isize = rt::ptr_diff(__middle, __first);
    let mut i = __middle;
    while i != __last {
        if rt::known(*__comp)(*i as u16, *__first as u16) {
            _IterOps__ClassicAlgPolicy::iter_swap_u8_ptr_ref_u8_ptr_ref(i, __first);
            __sift_down_8afa(__first, __comp, len, 0);
        }
        i = i.add(1);
    }
    __Cr___sort_heap__ClassicAlgPolicy_fn_ref_u8_ptr_u8_ptr_u8_ptr_fn_ref_34_35e73(__first, __middle, __comp);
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
        return _IterOps__ClassicAlgPolicy::next_u32_ptr(__middle, __last);
    }
    __Cr___make_heap__ClassicAlgPolicy_fn_ref_u32_ptr_u32_ptr_u32_ptr_fn_ref_33_b90e1(__first, __middle, __comp);
    let len: isize = rt::ptr_diff(__middle, __first);
    let mut i = __middle;
    while i != __last {
        if rt::known(*__comp)(*i as u16, *__first as u16) {
            _IterOps__ClassicAlgPolicy::iter_swap_u32_ptr_ref_u32_ptr_ref(i, __first);
            __sift_down_f13a(__first, __comp, len, 0);
        }
        i = i.add(1);
    }
    __Cr___sort_heap__ClassicAlgPolicy_fn_ref_u32_ptr_u32_ptr_u32_ptr_fn_ref_34_50313(__first, __middle, __comp);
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
        return _IterOps__ClassicAlgPolicy::next_usize_ptr(__middle, __last);
    }
    __make_heap_b1be(__first, __middle, __comp);
    let len: isize = rt::ptr_diff(__middle, __first);
    let mut i = __middle;
    while i != __last {
        if rt::known(*__comp)(*i as u16, *__first as u16) {
            _IterOps__ClassicAlgPolicy::iter_swap_usize_ptr_ref_usize_ptr_ref(i, __first);
            __sift_down_866c(__first, __comp, len, 0);
        }
        i = i.add(1);
    }
    __sort_heap_a333(__first, __middle, __comp);
    i
}

#[inline]
pub unsafe fn __partial_sort_impl_6131(
    __first: *mut u16,
    __middle: *mut u16,
    __last: *mut u16,
    __comp: *mut Option<unsafe fn(u16, u16) -> bool>,
) -> *mut u16 {
    if __first == __middle {
        return _IterOps__ClassicAlgPolicy::next_u16_ptr(__middle, __last);
    }
    __make_heap__ClassicAlgPolicy_fn_ref_u16_ptr(__first, __middle, __comp);
    let len: isize = rt::ptr_diff(__middle, __first);
    let mut i = __middle;
    while i != __last {
        if rt::known(*__comp)(*i, *__first) {
            _IterOps__ClassicAlgPolicy::iter_swap_u16_ptr_ref_u16_ptr_ref(i, __first);
            __sift_down_0d89(__first, __comp, len, 0);
        }
        i = i.add(1);
    }
    __sort_heap__ClassicAlgPolicy_fn_ref_u16_ptr(__first, __middle, __comp);
    i
}

#[inline]
pub unsafe fn __partial_sort_impl_04ad(
    __first: UnalignedSlot_u16,
    __middle: UnalignedSlot_u16,
    __last: UnalignedSlot_u16,
    __comp: *mut Option<unsafe fn(u16, u16) -> bool>,
) -> UnalignedSlot_u16 {
    if __first.base.op_eq(__middle.base) {
        return _IterOps__ClassicAlgPolicy::next_UnalignedSlot_u16(__middle, __last);
    }
    __make_heap_b0ea(__first, __middle, __comp);
    let len = op_sub_UnalignedSlot_u16(__middle, __first);
    let mut i = __middle;
    while i.base.op_ne(__last.base) {
        if rt::known(*__comp)(i.op_deref().to_u16(), __first.op_deref().to_u16()) {
            _IterOps__ClassicAlgPolicy::iter_swap_0ba2(i, __first);
            __sift_down_6e57(__first, __comp, len, 0);
        }
        SlotBase_UnalignedSlot_u16_u16_1::op_inc(&raw mut i.base);
    }
    __sort_heap_f37b(__first, __middle, __comp);
    i
}

#[inline]
pub unsafe fn __partial_sort_impl_d894(
    __first: *mut *const CompilationDependency,
    __middle: *mut *const CompilationDependency,
    __last: *mut *const CompilationDependency,
    __comp: *mut __less,
) -> *mut *const CompilationDependency {
    if __first == __middle {
        return _IterOps__ClassicAlgPolicy::next_CompilationDependency_ptr_ptr(__middle, __last);
    }
    __make_heap_3fc0(__first, __middle, __comp);
    let len: isize = rt::ptr_diff(__middle, __first);
    let mut i = __middle;
    while i != __last {
        if (*__comp).call_48d3(*i, *__first) {
            _IterOps__ClassicAlgPolicy::iter_swap_ebb6(i, __first);
            __sift_down_7720(__first, __comp, len, 0);
        }
        i = i.add(1);
    }
    __sort_heap_d1a8(__first, __middle, __comp);
    i
}

#[inline]
pub unsafe fn __partial_sort_impl_0bcf(
    __first: *mut pair_usize_usize,
    __middle: *mut pair_usize_usize,
    __last: *mut pair_usize_usize,
    __comp: *mut __less,
) -> *mut pair_usize_usize {
    if __first == __middle {
        return _IterOps__ClassicAlgPolicy::next_pair_usize_usize_ptr(__middle, __last);
    }
    __make_heap_3be2(__first, __middle, __comp);
    let len: isize = rt::ptr_diff(__middle, __first);
    let mut i = __middle;
    while i != __last {
        if (*__comp).call_pair_usize_usize_6fa8(*i, *__first) {
            _IterOps__ClassicAlgPolicy::iter_swap_1fee(i, __first);
            __sift_down_0f57(__first, __comp, len, 0);
        }
        i = i.add(1);
    }
    __sort_heap_e6c1(__first, __middle, __comp);
    i
}

#[inline]
pub unsafe fn __partial_sort_impl_748d(
    __first: *mut string,
    __middle: *mut string,
    __last: *mut string,
    __comp: *mut __less,
) -> *mut string {
    if __first == __middle {
        return _IterOps__ClassicAlgPolicy::__Cr_next_string_ptr_string_ptr_string_ptr_143_ee44e(__middle, __last);
    }
    __make_heap_173d(__first, __middle, __comp);
    let len: isize = rt::ptr_diff(__middle, __first);
    let mut i = __middle;
    while i != __last {
        if (*__comp).__Cr_call_string_string_string_ref_string_ref_const_42_8f4cd(i, __first) {
            _IterOps__ClassicAlgPolicy::__Cr_iter_swap_string_ptr_ref_string_ptr_ref_string_ptr_ref_string_ptr_ref_137_4bc80(i, __first);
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
    __comp: *mut __less,
) -> *mut SharedFunctionInfoAndCount {
    if __first == __middle {
        return _IterOps__ClassicAlgPolicy::next_SharedFunctionInfoAndCount_ptr(__middle, __last);
    }
    __make_heap_d64c(__first, __middle, __comp);
    let len: isize = rt::ptr_diff(__middle, __first);
    let mut i = __middle;
    while i != __last {
        if (*__comp).call_2176(i, __first) {
            _IterOps__ClassicAlgPolicy::iter_swap_7cdd(i, __first);
            __sift_down_a69f(__first, __comp, len, 0);
        }
        i = i.add(1);
    }
    __sort_heap_1c47(__first, __middle, __comp);
    i
}

#[inline]
pub unsafe fn __partial_sort_impl_4560(
    __first: UnalignedSlot_f64,
    __middle: UnalignedSlot_f64,
    __last: UnalignedSlot_f64,
    __comp: *mut __less,
) -> UnalignedSlot_f64 {
    if __first.base.op_eq(__middle.base) {
        return _IterOps__ClassicAlgPolicy::next_UnalignedSlot_f64(__middle, __last);
    }
    __make_heap_e590(__first, __middle, __comp);
    let len = op_sub_UnalignedSlot_f64(__middle, __first);
    let mut i = __middle;
    while i.base.op_ne(__last.base) {
        if (*__comp)
            .__Cr_call_Reference_Reference_Reference_ref_Reference_ref_const_42_6cfd7(i.op_deref(), __first.op_deref())
        {
            _IterOps__ClassicAlgPolicy::iter_swap_7fa0(i, __first);
            __sift_down_55f6(__first, __comp, len, 0);
        }
        SlotBase_UnalignedSlot_f64_f64_1::op_inc(&raw mut i.base);
    }
    __sort_heap_d73a(__first, __middle, __comp);
    i
}

#[inline]
pub unsafe fn __partial_sort_impl_b967(
    __first: UnalignedSlot_f32,
    __middle: UnalignedSlot_f32,
    __last: UnalignedSlot_f32,
    __comp: *mut __less,
) -> UnalignedSlot_f32 {
    if __first.base.op_eq(__middle.base) {
        return _IterOps__ClassicAlgPolicy::next_UnalignedSlot_f32(__middle, __last);
    }
    __make_heap_5117(__first, __middle, __comp);
    let len = op_sub_UnalignedSlot_f32(__middle, __first);
    let mut i = __middle;
    while i.base.op_ne(__last.base) {
        if (*__comp)
            .__Cr_call_Reference_Reference_Reference_ref_Reference_ref_const_42_91bbc(i.op_deref(), __first.op_deref())
        {
            _IterOps__ClassicAlgPolicy::iter_swap_91e4(i, __first);
            __sift_down_203a(__first, __comp, len, 0);
        }
        SlotBase_UnalignedSlot_f32_f32_1::op_inc(&raw mut i.base);
    }
    __sort_heap_8a06(__first, __middle, __comp);
    i
}

#[inline]
pub unsafe fn __partial_sort_impl_82f1(
    __first: UnalignedSlot_i32,
    __middle: UnalignedSlot_i32,
    __last: UnalignedSlot_i32,
    __comp: *mut __less,
) -> UnalignedSlot_i32 {
    if __first.base.op_eq(__middle.base) {
        return _IterOps__ClassicAlgPolicy::next_UnalignedSlot_i32(__middle, __last);
    }
    __make_heap_53f8(__first, __middle, __comp);
    let len = op_sub_UnalignedSlot_i32(__middle, __first);
    let mut i = __middle;
    while i.base.op_ne(__last.base) {
        if (*__comp)
            .__Cr_call_Reference_Reference_Reference_ref_Reference_ref_const_42_ad3ba(i.op_deref(), __first.op_deref())
        {
            _IterOps__ClassicAlgPolicy::iter_swap_2f70(i, __first);
            __sift_down_8370(__first, __comp, len, 0);
        }
        SlotBase_UnalignedSlot_i32_i32_1::op_inc(&raw mut i.base);
    }
    __sort_heap_9938(__first, __middle, __comp);
    i
}

#[inline]
pub unsafe fn __partial_sort_impl_8aa1(
    __first: UnalignedSlot_isize,
    __middle: UnalignedSlot_isize,
    __last: UnalignedSlot_isize,
    __comp: *mut __less,
) -> UnalignedSlot_isize {
    if __first.base.op_eq(__middle.base) {
        return _IterOps__ClassicAlgPolicy::next_UnalignedSlot_isize(__middle, __last);
    }
    __make_heap_8f47(__first, __middle, __comp);
    let len = op_sub_UnalignedSlot_isize(__middle, __first);
    let mut i = __middle;
    while i.base.op_ne(__last.base) {
        if (*__comp)
            .__Cr_call_Reference_Reference_Reference_ref_Reference_ref_const_42_788b8(i.op_deref(), __first.op_deref())
        {
            _IterOps__ClassicAlgPolicy::iter_swap_2fa1(i, __first);
            __sift_down_6792(__first, __comp, len, 0);
        }
        SlotBase_UnalignedSlot_isize_isize_1::op_inc(&raw mut i.base);
    }
    __sort_heap_de67(__first, __middle, __comp);
    i
}

#[inline]
pub unsafe fn __partial_sort_impl_7416(
    __first: UnalignedSlot_i16,
    __middle: UnalignedSlot_i16,
    __last: UnalignedSlot_i16,
    __comp: *mut __less,
) -> UnalignedSlot_i16 {
    if __first.base.op_eq(__middle.base) {
        return _IterOps__ClassicAlgPolicy::next_UnalignedSlot_i16(__middle, __last);
    }
    __make_heap_6205(__first, __middle, __comp);
    let len = op_sub_UnalignedSlot_i16(__middle, __first);
    let mut i = __middle;
    while i.base.op_ne(__last.base) {
        if (*__comp)
            .__Cr_call_Reference_Reference_Reference_ref_Reference_ref_const_42_b39f9(i.op_deref(), __first.op_deref())
        {
            _IterOps__ClassicAlgPolicy::iter_swap_a1d9(i, __first);
            __sift_down_402a(__first, __comp, len, 0);
        }
        SlotBase_UnalignedSlot_i16_i16_1::op_inc(&raw mut i.base);
    }
    __sort_heap_d0aa(__first, __middle, __comp);
    i
}

#[inline]
pub unsafe fn __partial_sort_impl_4033(
    __first: UnalignedSlot_i8,
    __middle: UnalignedSlot_i8,
    __last: UnalignedSlot_i8,
    __comp: *mut __less,
) -> UnalignedSlot_i8 {
    if __first.base.op_eq(__middle.base) {
        return _IterOps__ClassicAlgPolicy::next_UnalignedSlot_i8(__middle, __last);
    }
    __make_heap_156e(__first, __middle, __comp);
    let len = crate::src::objects::slots::op_sub(__middle, __first);
    let mut i = __middle;
    while i.base.op_ne(__last.base) {
        if (*__comp)
            .__Cr_call_Reference_Reference_Reference_ref_Reference_ref_const_42_696a5(i.op_deref(), __first.op_deref())
        {
            _IterOps__ClassicAlgPolicy::iter_swap_b4aa(i, __first);
            __sift_down_13a6(__first, __comp, len, 0);
        }
        SlotBase_UnalignedSlot_i8_i8_1::op_inc(&raw mut i.base);
    }
    __sort_heap_281c(__first, __middle, __comp);
    i
}

#[inline]
pub unsafe fn __partial_sort_impl_b915(
    __first: UnalignedSlot_u8,
    __middle: UnalignedSlot_u8,
    __last: UnalignedSlot_u8,
    __comp: *mut __less,
) -> UnalignedSlot_u8 {
    if __first.base.op_eq(__middle.base) {
        return _IterOps__ClassicAlgPolicy::next_UnalignedSlot_u8(__middle, __last);
    }
    __make_heap_2a0a(__first, __middle, __comp);
    let len = op_sub_UnalignedSlot_u8(__middle, __first);
    let mut i = __middle;
    while i.base.op_ne(__last.base) {
        if (*__comp)
            .__Cr_call_Reference_Reference_Reference_ref_Reference_ref_const_42_0e3a8(i.op_deref(), __first.op_deref())
        {
            _IterOps__ClassicAlgPolicy::iter_swap_0d41(i, __first);
            __sift_down_b29b(__first, __comp, len, 0);
        }
        SlotBase_UnalignedSlot_u8_u8_1::op_inc(&raw mut i.base);
    }
    __sort_heap_eac4(__first, __middle, __comp);
    i
}

#[inline]
pub unsafe fn __partial_sort_impl_584f(
    __first: UnalignedSlot_u32,
    __middle: UnalignedSlot_u32,
    __last: UnalignedSlot_u32,
    __comp: *mut __less,
) -> UnalignedSlot_u32 {
    if __first.base.op_eq(__middle.base) {
        return _IterOps__ClassicAlgPolicy::next_UnalignedSlot_u32(__middle, __last);
    }
    __make_heap_449e(__first, __middle, __comp);
    let len = op_sub_UnalignedSlot_u32(__middle, __first);
    let mut i = __middle;
    while i.base.op_ne(__last.base) {
        if (*__comp)
            .__Cr_call_Reference_Reference_Reference_ref_Reference_ref_const_42_7fa2b(i.op_deref(), __first.op_deref())
        {
            _IterOps__ClassicAlgPolicy::iter_swap_5bea(i, __first);
            __sift_down_5999(__first, __comp, len, 0);
        }
        SlotBase_UnalignedSlot_u32_u32_1::op_inc(&raw mut i.base);
    }
    __sort_heap_1307(__first, __middle, __comp);
    i
}

#[inline]
pub unsafe fn __partial_sort_impl_a49d(
    __first: UnalignedSlot_usize,
    __middle: UnalignedSlot_usize,
    __last: UnalignedSlot_usize,
    __comp: *mut __less,
) -> UnalignedSlot_usize {
    if __first.base.op_eq(__middle.base) {
        return _IterOps__ClassicAlgPolicy::next_UnalignedSlot_usize(__middle, __last);
    }
    __make_heap_f112(__first, __middle, __comp);
    let len = op_sub_UnalignedSlot_usize(__middle, __first);
    let mut i = __middle;
    while i.base.op_ne(__last.base) {
        if (*__comp)
            .__Cr_call_Reference_Reference_Reference_ref_Reference_ref_const_42_6b627(i.op_deref(), __first.op_deref())
        {
            _IterOps__ClassicAlgPolicy::iter_swap_ea4c(i, __first);
            __sift_down_a177(__first, __comp, len, 0);
        }
        SlotBase_UnalignedSlot_usize_usize_1::op_inc(&raw mut i.base);
    }
    __sort_heap_fff6(__first, __middle, __comp);
    i
}

#[inline]
pub unsafe fn __partial_sort_impl_fec2(
    __first: UnalignedSlot_u16,
    __middle: UnalignedSlot_u16,
    __last: UnalignedSlot_u16,
    __comp: *mut __less,
) -> UnalignedSlot_u16 {
    if __first.base.op_eq(__middle.base) {
        return _IterOps__ClassicAlgPolicy::next_UnalignedSlot_u16(__middle, __last);
    }
    __make_heap_d563(__first, __middle, __comp);
    let len = op_sub_UnalignedSlot_u16(__middle, __first);
    let mut i = __middle;
    while i.base.op_ne(__last.base) {
        if (*__comp)
            .__Cr_call_Reference_Reference_Reference_ref_Reference_ref_const_42_548d6(i.op_deref(), __first.op_deref())
        {
            _IterOps__ClassicAlgPolicy::iter_swap_0ba2(i, __first);
            __sift_down_db13(__first, __comp, len, 0);
        }
        SlotBase_UnalignedSlot_u16_u16_1::op_inc(&raw mut i.base);
    }
    __sort_heap_33e0(__first, __middle, __comp);
    i
}

#[inline]
pub unsafe fn __partial_sort_impl_9ed3(
    __first: *mut *mut ObjectData,
    __middle: *mut *mut ObjectData,
    __last: *mut *mut ObjectData,
    __comp: *mut __less,
) -> *mut *mut ObjectData {
    if __first == __middle {
        return _IterOps__ClassicAlgPolicy::next_ObjectData_ptr_ptr(__middle, __last);
    }
    __make_heap_8c24(__first, __middle, __comp);
    let len: isize = rt::ptr_diff(__middle, __first);
    let mut i = __middle;
    while i != __last {
        if (*__comp).call_ObjectData_ptr_ObjectData_ptr(*i, *__first) {
            _IterOps__ClassicAlgPolicy::iter_swap_2c8c(i, __first);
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
        return _IterOps__ClassicAlgPolicy::next_Capture_ptr_ptr(__middle, __last);
    }
    __make_heap_5d36(__first, __middle, __comp);
    let len: isize = rt::ptr_diff(__middle, __first);
    let mut i = __middle;
    while i != __last {
        if (*__comp).call(*i, *__first) {
            _IterOps__ClassicAlgPolicy::iter_swap_ca6d(i, __first);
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
    __comp: *mut EnumIndexComparator_GlobalDictionary,
) -> AtomicSlot {
    if __first.base.op_eq(__middle.base) {
        return _IterOps__ClassicAlgPolicy::next_AtomicSlot(__middle, __last);
    }
    __make_heap_9445(__first, __middle, __comp);
    let len = crate::src::objects::slots_atomic::op_sub(__middle, __first);
    let mut i = __middle;
    while i.base.op_ne(__last.base) {
        if EnumIndexComparator_GlobalDictionary::call(__comp, i.op_deref().to_u32(), __first.op_deref().to_u32()) {
            _IterOps__ClassicAlgPolicy::iter_swap_AtomicSlot_ref_AtomicSlot_ref(i, __first);
            __sift_down_d003(__first, __comp, len, 0);
        }
        SlotBase_AtomicSlot_u32_4::op_inc(&raw mut i.base);
    }
    __sort_heap_0b7b(__first, __middle, __comp);
    i
}

#[inline]
pub unsafe fn __partial_sort_impl_4006(
    __first: AtomicSlot,
    __middle: AtomicSlot,
    __last: AtomicSlot,
    __comp: *mut EnumIndexComparator_NameDictionary,
) -> AtomicSlot {
    if __first.base.op_eq(__middle.base) {
        return _IterOps__ClassicAlgPolicy::next_AtomicSlot(__middle, __last);
    }
    __make_heap_1d04(__first, __middle, __comp);
    let len = crate::src::objects::slots_atomic::op_sub(__middle, __first);
    let mut i = __middle;
    while i.base.op_ne(__last.base) {
        if EnumIndexComparator_NameDictionary::call(__comp, i.op_deref().to_u32(), __first.op_deref().to_u32()) {
            _IterOps__ClassicAlgPolicy::iter_swap_AtomicSlot_ref_AtomicSlot_ref(i, __first);
            __sift_down_b66e(__first, __comp, len, 0);
        }
        SlotBase_AtomicSlot_u32_4::op_inc(&raw mut i.base);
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
        return _IterOps__ClassicAlgPolicy::next_LiveRange_ptr_ptr(__middle, __last);
    }
    __make_heap_a832(__first, __middle, __comp);
    let len: isize = rt::ptr_diff(__middle, __first);
    let mut i = __middle;
    while i != __last {
        if (*__comp).call(*i, *__first) {
            _IterOps__ClassicAlgPolicy::iter_swap_3137(i, __first);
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
        return _IterOps__ClassicAlgPolicy::next_TopLevelLiveRange_ptr_ptr(__middle, __last);
    }
    __make_heap_d88e(__first, __middle, __comp);
    let len: isize = rt::ptr_diff(__middle, __first);
    let mut i = __middle;
    while i != __last {
        if (*__comp).call(*i as *const LiveRange, *__first as *const LiveRange) {
            _IterOps__ClassicAlgPolicy::iter_swap_241c(i, __first);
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
        return _IterOps__RangeAlgPolicy::next.call_LoopInfo_ptr_LoopInfo_ptr(__middle, __last);
    }
    __make_heap__RangeAlgPolicy_c248(__first, __middle, __comp);
    let len: isize = rt::ptr_diff(__middle, __first);
    let mut i = __middle;
    while i != __last {
        if _ProjectedPred_less_member::call_LoopInfo_ref_LoopInfo_ref(__comp, i, __first) {
            _IterOps__RangeAlgPolicy::iter_swap.call_LoopInfo_ptr_ref_26da(i, __first);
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
    __comp: *mut greater_i32,
) -> *mut i32 {
    if __first == __middle {
        return _IterOps__RangeAlgPolicy::next.call_i32_ptr_i32_ptr(__middle, __last);
    }
    __make_heap__RangeAlgPolicy_dde7(__first, __middle, __comp);
    let len: isize = rt::ptr_diff(__middle, __first);
    let mut i = __middle;
    while i != __last {
        if (*__comp).call(*i, *__first) {
            _IterOps__RangeAlgPolicy::iter_swap.call_i32_ptr_ref_i32_ptr_ref(i, __first);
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
        return _IterOps__ClassicAlgPolicy::__Cr_next_Entry_ptr_Entry_ptr_Entry_ptr_143_e009e(__middle, __last);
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
    if op_eq___deque_iterator_31f5_ref(__first, __middle) {
        return _IterOps__ClassicAlgPolicy::next_e809(__middle, __last);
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
    if op_eq___deque_iterator_933d_ref(__first, __middle) {
        return _IterOps__ClassicAlgPolicy::next_d982(__middle, __last);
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
        return _IterOps__ClassicAlgPolicy::next_f09c(__middle, __last);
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
        return _IterOps__ClassicAlgPolicy::next_i32_ptr(__middle, __last);
    }
    let last_iter = __partial_sort_impl_6f12(__first, __middle, __last, __comp);
    last_iter
}

#[inline]
pub unsafe fn __partial_sort_bf90(
    __first: *mut pair_usize_u32,
    __middle: *mut pair_usize_u32,
    __last: *mut pair_usize_u32,
    __comp: *mut op_shl_Lambda_307,
) -> *mut pair_usize_u32 {
    if __first == __middle {
        return _IterOps__ClassicAlgPolicy::next_pair_usize_u32_ptr(__middle, __last);
    }
    let last_iter = __partial_sort_impl_3d14(__first, __middle, __last, __comp);
    last_iter
}

#[inline]
pub unsafe fn __partial_sort_8058(
    __first: *mut pair_const_void_ptr_const_void_ptr,
    __middle: *mut pair_const_void_ptr_const_void_ptr,
    __last: *mut pair_const_void_ptr_const_void_ptr,
    __comp: *mut TracedHandles_GetNodeBounds_Lambda,
) -> *mut pair_const_void_ptr_const_void_ptr {
    if __first == __middle {
        return _IterOps__ClassicAlgPolicy::next_1a0a(__middle, __last);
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
        return _IterOps__ClassicAlgPolicy::next_BasePage_ptr_ptr(__middle, __last);
    }
    let last_iter = __partial_sort_impl_08d3(__first, __middle, __last, __comp);
    last_iter
}

#[inline]
pub unsafe fn __partial_sort_c1df(
    __first: *mut pair_usize_NormalPage_ptr,
    __middle: *mut pair_usize_NormalPage_ptr,
    __last: *mut pair_usize_NormalPage_ptr,
    __comp: *mut MarkCompactCollector_CollectEvacuationCandidates_Lambda,
) -> *mut pair_usize_NormalPage_ptr {
    if __first == __middle {
        return _IterOps__ClassicAlgPolicy::next_pair_usize_NormalPage_ptr_ptr(__middle, __last);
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
        return _IterOps__ClassicAlgPolicy::next_ObjectData_ptr(__middle, __last);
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
        return _IterOps__ClassicAlgPolicy::next_ControlNode_ptr_ptr(__middle, __last);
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
        return _IterOps__ClassicAlgPolicy::next_AtomicSlot(__middle, __last);
    }
    let last_iter = __partial_sort_impl_8ff6(__first, __middle, __last, __comp);
    last_iter
}

#[inline]
pub unsafe fn __partial_sort_c29f(
    __first: *mut Handle_String_,
    __middle: *mut Handle_String_,
    __last: *mut Handle_String_,
    __comp: *mut Module_GetModuleNamespace_Lambda,
) -> *mut Handle_String_ {
    if __first == __middle {
        return _IterOps__ClassicAlgPolicy::next_Handle_String__ptr(__middle, __last);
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
        return _IterOps__ClassicAlgPolicy::next_Variable_ptr_ptr(__middle, __last);
    }
    let last_iter = __partial_sort_impl_4b0b(__first, __middle, __last, __comp);
    last_iter
}

#[inline]
pub unsafe fn __partial_sort_7c90(
    __first: __wrap_iter_u32_ptr,
    __middle: __wrap_iter_u32_ptr,
    __last: __wrap_iter_u32_ptr,
    __comp: *mut Serializer_OptimizeBackReferences_Lambda,
) -> __wrap_iter_u32_ptr {
    if op_eq___wrap_iter_u32_ptr_ref(__first, __middle) {
        return _IterOps__ClassicAlgPolicy::next___wrap_iter_u32_ptr(__middle, __last);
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
        return _IterOps__ClassicAlgPolicy::next_Cluster_ptr_ptr(__middle, __last);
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
        return _IterOps__ClassicAlgPolicy::next_BuiltinDensitySlot_ptr(__middle, __last);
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
        return _IterOps__ClassicAlgPolicy::next_Slot_ptr(__middle, __last);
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
        return _IterOps__ClassicAlgPolicy::next_unique_ptr_WasmCode_ptr(__middle, __last);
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
        return _IterOps__ClassicAlgPolicy::next_u32_ptr(__middle, __last);
    }
    let last_iter = __partial_sort_impl_56db(__first, __middle, __last, __comp);
    last_iter
}

#[inline]
pub unsafe fn __partial_sort_6488(
    __first: *mut *mut WasmCode,
    __middle: *mut *mut WasmCode,
    __last: *mut *mut WasmCode,
    __comp: *mut WasmWrapperCache_StackEntryWrapperCacheKey_Free_Lambda,
) -> *mut *mut WasmCode {
    if __first == __middle {
        return _IterOps__ClassicAlgPolicy::next_WasmCode_ptr_ptr(__middle, __last);
    }
    let last_iter = __partial_sort_impl_124c(__first, __middle, __last, __comp);
    last_iter
}

#[inline]
pub unsafe fn __partial_sort_5648(
    __first: *mut *mut WasmCode,
    __middle: *mut *mut WasmCode,
    __last: *mut *mut WasmCode,
    __comp: *mut WasmWrapperCache_ImportWrapperCacheKey_Free_Lambda,
) -> *mut *mut WasmCode {
    if __first == __middle {
        return _IterOps__ClassicAlgPolicy::next_WasmCode_ptr_ptr(__middle, __last);
    }
    let last_iter = __partial_sort_impl_1251(__first, __middle, __last, __comp);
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
        return _IterOps__ClassicAlgPolicy::next_BreakLocation_ptr(__middle, __last);
    }
    let last_iter = __partial_sort_impl_8b9e(__first, __middle, __last, __comp);
    last_iter
}

#[inline]
pub unsafe fn __partial_sort_8f7e(
    __first: *mut CoverageBlock,
    __middle: *mut CoverageBlock,
    __last: *mut CoverageBlock,
    __comp: *mut Option<unsafe fn(*const CoverageBlock, *const CoverageBlock) -> bool>,
) -> *mut CoverageBlock {
    if __first == __middle {
        return _IterOps__ClassicAlgPolicy::next_CoverageBlock_ptr(__middle, __last);
    }
    let last_iter = __partial_sort_impl_a78f(__first, __middle, __last, __comp);
    last_iter
}

#[inline]
pub unsafe fn __partial_sort_ee9a(
    __first: *mut *mut NormalPage,
    __middle: *mut *mut NormalPage,
    __last: *mut *mut NormalPage,
    __comp: *mut Option<unsafe fn(*const NormalPage, *const NormalPage) -> bool>,
) -> *mut *mut NormalPage {
    if __first == __middle {
        return _IterOps__ClassicAlgPolicy::next_NormalPage_ptr_ptr(__middle, __last);
    }
    let last_iter = __partial_sort_impl_fb47(__first, __middle, __last, __comp);
    last_iter
}

#[inline]
pub unsafe fn __partial_sort_6aee(
    __first: *mut NumberFormatSpan,
    __middle: *mut NumberFormatSpan,
    __last: *mut NumberFormatSpan,
    __comp: *mut Option<unsafe fn(*const NumberFormatSpan, *const NumberFormatSpan) -> bool>,
) -> *mut NumberFormatSpan {
    if __first == __middle {
        return _IterOps__ClassicAlgPolicy::next_NumberFormatSpan_ptr(__middle, __last);
    }
    let last_iter = __partial_sort_impl_1993(__first, __middle, __last, __comp);
    last_iter
}

#[inline]
pub unsafe fn __partial_sort_83d7(
    __first: *mut *mut MoveOperands,
    __middle: *mut *mut MoveOperands,
    __last: *mut *mut MoveOperands,
    __comp: *mut Option<unsafe fn(*const MoveOperands, *const MoveOperands) -> bool>,
) -> *mut *mut MoveOperands {
    if __first == __middle {
        return _IterOps__ClassicAlgPolicy::next_MoveOperands_ptr_ptr(__middle, __last);
    }
    let last_iter = __partial_sort_impl_79ec(__first, __middle, __last, __comp);
    last_iter
}

#[inline]
pub unsafe fn __partial_sort_9c6f(
    __first: *mut f64,
    __middle: *mut f64,
    __last: *mut f64,
    __comp: *mut Option<unsafe fn(f64, f64) -> bool>,
) -> *mut f64 {
    if __first == __middle {
        return _IterOps__ClassicAlgPolicy::next_f64_ptr(__middle, __last);
    }
    let last_iter = __partial_sort_impl_2fa9(__first, __middle, __last, __comp);
    last_iter
}

#[inline]
pub unsafe fn __partial_sort_f97f(
    __first: UnalignedSlot_f64,
    __middle: UnalignedSlot_f64,
    __last: UnalignedSlot_f64,
    __comp: *mut Option<unsafe fn(f64, f64) -> bool>,
) -> UnalignedSlot_f64 {
    if __first.base.op_eq(__middle.base) {
        return _IterOps__ClassicAlgPolicy::next_UnalignedSlot_f64(__middle, __last);
    }
    let last_iter = __partial_sort_impl_a819(__first, __middle, __last, __comp);
    last_iter
}

#[inline]
pub unsafe fn __partial_sort_8556(
    __first: *mut f32,
    __middle: *mut f32,
    __last: *mut f32,
    __comp: *mut Option<unsafe fn(f32, f32) -> bool>,
) -> *mut f32 {
    if __first == __middle {
        return _IterOps__ClassicAlgPolicy::next_f32_ptr(__middle, __last);
    }
    let last_iter = __partial_sort_impl_0643(__first, __middle, __last, __comp);
    last_iter
}

#[inline]
pub unsafe fn __partial_sort_8e28(
    __first: UnalignedSlot_f32,
    __middle: UnalignedSlot_f32,
    __last: UnalignedSlot_f32,
    __comp: *mut Option<unsafe fn(f32, f32) -> bool>,
) -> UnalignedSlot_f32 {
    if __first.base.op_eq(__middle.base) {
        return _IterOps__ClassicAlgPolicy::next_UnalignedSlot_f32(__middle, __last);
    }
    let last_iter = __partial_sort_impl_8870(__first, __middle, __last, __comp);
    last_iter
}

#[inline]
pub unsafe fn __partial_sort_98aa(
    __first: *mut i32,
    __middle: *mut i32,
    __last: *mut i32,
    __comp: *mut Option<unsafe fn(i32, i32) -> bool>,
) -> *mut i32 {
    if __first == __middle {
        return _IterOps__ClassicAlgPolicy::next_i32_ptr(__middle, __last);
    }
    let last_iter = __partial_sort_impl_8e76(__first, __middle, __last, __comp);
    last_iter
}

#[inline]
pub unsafe fn __partial_sort_4c39(
    __first: UnalignedSlot_i32,
    __middle: UnalignedSlot_i32,
    __last: UnalignedSlot_i32,
    __comp: *mut Option<unsafe fn(i32, i32) -> bool>,
) -> UnalignedSlot_i32 {
    if __first.base.op_eq(__middle.base) {
        return _IterOps__ClassicAlgPolicy::next_UnalignedSlot_i32(__middle, __last);
    }
    let last_iter = __partial_sort_impl_67c8(__first, __middle, __last, __comp);
    last_iter
}

#[inline]
pub unsafe fn __partial_sort_8572(
    __first: *mut isize,
    __middle: *mut isize,
    __last: *mut isize,
    __comp: *mut Option<unsafe fn(isize, isize) -> bool>,
) -> *mut isize {
    if __first == __middle {
        return _IterOps__ClassicAlgPolicy::next_isize_ptr(__middle, __last);
    }
    let last_iter = __partial_sort_impl_ba4b(__first, __middle, __last, __comp);
    last_iter
}

#[inline]
pub unsafe fn __partial_sort_ac2e(
    __first: UnalignedSlot_isize,
    __middle: UnalignedSlot_isize,
    __last: UnalignedSlot_isize,
    __comp: *mut Option<unsafe fn(isize, isize) -> bool>,
) -> UnalignedSlot_isize {
    if __first.base.op_eq(__middle.base) {
        return _IterOps__ClassicAlgPolicy::next_UnalignedSlot_isize(__middle, __last);
    }
    let last_iter = __partial_sort_impl_54d8(__first, __middle, __last, __comp);
    last_iter
}

#[inline]
pub unsafe fn __partial_sort_b00d(
    __first: *mut i16,
    __middle: *mut i16,
    __last: *mut i16,
    __comp: *mut Option<unsafe fn(i16, i16) -> bool>,
) -> *mut i16 {
    if __first == __middle {
        return _IterOps__ClassicAlgPolicy::next_i16_ptr(__middle, __last);
    }
    let last_iter = __partial_sort_impl_3a3b(__first, __middle, __last, __comp);
    last_iter
}

#[inline]
pub unsafe fn __partial_sort_d159(
    __first: UnalignedSlot_i16,
    __middle: UnalignedSlot_i16,
    __last: UnalignedSlot_i16,
    __comp: *mut Option<unsafe fn(i16, i16) -> bool>,
) -> UnalignedSlot_i16 {
    if __first.base.op_eq(__middle.base) {
        return _IterOps__ClassicAlgPolicy::next_UnalignedSlot_i16(__middle, __last);
    }
    let last_iter = __partial_sort_impl_ce28(__first, __middle, __last, __comp);
    last_iter
}

#[inline]
pub unsafe fn __partial_sort_5885(
    __first: *mut i8,
    __middle: *mut i8,
    __last: *mut i8,
    __comp: *mut Option<unsafe fn(i8, i8) -> bool>,
) -> *mut i8 {
    if __first == __middle {
        return _IterOps__ClassicAlgPolicy::__Cr_next_i8_ptr_i8_ptr_i8_ptr_143_eff4a(__middle, __last);
    }
    let last_iter = __partial_sort_impl_2ba0(__first, __middle, __last, __comp);
    last_iter
}

#[inline]
pub unsafe fn __partial_sort_ebfa(
    __first: UnalignedSlot_i8,
    __middle: UnalignedSlot_i8,
    __last: UnalignedSlot_i8,
    __comp: *mut Option<unsafe fn(i8, i8) -> bool>,
) -> UnalignedSlot_i8 {
    if __first.base.op_eq(__middle.base) {
        return _IterOps__ClassicAlgPolicy::next_UnalignedSlot_i8(__middle, __last);
    }
    let last_iter = __partial_sort_impl_7995(__first, __middle, __last, __comp);
    last_iter
}

#[inline]
pub unsafe fn __partial_sort_2fc8(
    __first: *mut u8,
    __middle: *mut u8,
    __last: *mut u8,
    __comp: *mut Option<unsafe fn(u8, u8) -> bool>,
) -> *mut u8 {
    if __first == __middle {
        return _IterOps__ClassicAlgPolicy::next_u8_ptr(__middle, __last);
    }
    let last_iter = __partial_sort_impl_8a93(__first, __middle, __last, __comp);
    last_iter
}

#[inline]
pub unsafe fn __partial_sort_8208(
    __first: UnalignedSlot_u8,
    __middle: UnalignedSlot_u8,
    __last: UnalignedSlot_u8,
    __comp: *mut Option<unsafe fn(u8, u8) -> bool>,
) -> UnalignedSlot_u8 {
    if __first.base.op_eq(__middle.base) {
        return _IterOps__ClassicAlgPolicy::next_UnalignedSlot_u8(__middle, __last);
    }
    let last_iter = __partial_sort_impl_5fb3(__first, __middle, __last, __comp);
    last_iter
}

#[inline]
pub unsafe fn __partial_sort_7f65(
    __first: *mut u32,
    __middle: *mut u32,
    __last: *mut u32,
    __comp: *mut Option<unsafe fn(u32, u32) -> bool>,
) -> *mut u32 {
    if __first == __middle {
        return _IterOps__ClassicAlgPolicy::next_u32_ptr(__middle, __last);
    }
    let last_iter = __partial_sort_impl_6a62(__first, __middle, __last, __comp);
    last_iter
}

#[inline]
pub unsafe fn __partial_sort_1286(
    __first: UnalignedSlot_u32,
    __middle: UnalignedSlot_u32,
    __last: UnalignedSlot_u32,
    __comp: *mut Option<unsafe fn(u32, u32) -> bool>,
) -> UnalignedSlot_u32 {
    if __first.base.op_eq(__middle.base) {
        return _IterOps__ClassicAlgPolicy::next_UnalignedSlot_u32(__middle, __last);
    }
    let last_iter = __partial_sort_impl_aea6(__first, __middle, __last, __comp);
    last_iter
}

#[inline]
pub unsafe fn __partial_sort_2de1(
    __first: *mut usize,
    __middle: *mut usize,
    __last: *mut usize,
    __comp: *mut Option<unsafe fn(usize, usize) -> bool>,
) -> *mut usize {
    if __first == __middle {
        return _IterOps__ClassicAlgPolicy::next_usize_ptr(__middle, __last);
    }
    let last_iter = __partial_sort_impl_b4bb(__first, __middle, __last, __comp);
    last_iter
}

#[inline]
pub unsafe fn __partial_sort_fda8(
    __first: UnalignedSlot_usize,
    __middle: UnalignedSlot_usize,
    __last: UnalignedSlot_usize,
    __comp: *mut Option<unsafe fn(usize, usize) -> bool>,
) -> UnalignedSlot_usize {
    if __first.base.op_eq(__middle.base) {
        return _IterOps__ClassicAlgPolicy::next_UnalignedSlot_usize(__middle, __last);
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
        return _IterOps__ClassicAlgPolicy::next_f64_ptr(__middle, __last);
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
        return _IterOps__ClassicAlgPolicy::next_f32_ptr(__middle, __last);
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
        return _IterOps__ClassicAlgPolicy::next_i32_ptr(__middle, __last);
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
        return _IterOps__ClassicAlgPolicy::next_isize_ptr(__middle, __last);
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
        return _IterOps__ClassicAlgPolicy::next_i16_ptr(__middle, __last);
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
        return _IterOps__ClassicAlgPolicy::__Cr_next_i8_ptr_i8_ptr_i8_ptr_143_eff4a(__middle, __last);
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
        return _IterOps__ClassicAlgPolicy::next_u8_ptr(__middle, __last);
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
        return _IterOps__ClassicAlgPolicy::next_u32_ptr(__middle, __last);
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
        return _IterOps__ClassicAlgPolicy::next_usize_ptr(__middle, __last);
    }
    let last_iter = __partial_sort_impl_d449(__first, __middle, __last, __comp);
    last_iter
}

#[inline]
pub unsafe fn __partial_sort_b3a8(
    __first: *mut u16,
    __middle: *mut u16,
    __last: *mut u16,
    __comp: *mut Option<unsafe fn(u16, u16) -> bool>,
) -> *mut u16 {
    if __first == __middle {
        return _IterOps__ClassicAlgPolicy::next_u16_ptr(__middle, __last);
    }
    let last_iter = __partial_sort_impl_6131(__first, __middle, __last, __comp);
    last_iter
}

#[inline]
pub unsafe fn __partial_sort_8f2c(
    __first: UnalignedSlot_u16,
    __middle: UnalignedSlot_u16,
    __last: UnalignedSlot_u16,
    __comp: *mut Option<unsafe fn(u16, u16) -> bool>,
) -> UnalignedSlot_u16 {
    if __first.base.op_eq(__middle.base) {
        return _IterOps__ClassicAlgPolicy::next_UnalignedSlot_u16(__middle, __last);
    }
    let last_iter = __partial_sort_impl_04ad(__first, __middle, __last, __comp);
    last_iter
}

#[inline]
pub unsafe fn __partial_sort_2848(
    __first: *mut *const CompilationDependency,
    __middle: *mut *const CompilationDependency,
    __last: *mut *const CompilationDependency,
    __comp: *mut __less,
) -> *mut *const CompilationDependency {
    if __first == __middle {
        return _IterOps__ClassicAlgPolicy::next_CompilationDependency_ptr_ptr(__middle, __last);
    }
    let last_iter = __partial_sort_impl_d894(__first, __middle, __last, __comp);
    last_iter
}

#[inline]
pub unsafe fn __partial_sort_a6e0(
    __first: *mut pair_usize_usize,
    __middle: *mut pair_usize_usize,
    __last: *mut pair_usize_usize,
    __comp: *mut __less,
) -> *mut pair_usize_usize {
    if __first == __middle {
        return _IterOps__ClassicAlgPolicy::next_pair_usize_usize_ptr(__middle, __last);
    }
    let last_iter = __partial_sort_impl_0bcf(__first, __middle, __last, __comp);
    last_iter
}

#[inline]
pub unsafe fn __partial_sort_c7ad(
    __first: *mut string,
    __middle: *mut string,
    __last: *mut string,
    __comp: *mut __less,
) -> *mut string {
    if __first == __middle {
        return _IterOps__ClassicAlgPolicy::__Cr_next_string_ptr_string_ptr_string_ptr_143_ee44e(__middle, __last);
    }
    let last_iter = __partial_sort_impl_748d(__first, __middle, __last, __comp);
    last_iter
}

#[inline]
pub unsafe fn __partial_sort_0280(
    __first: *mut SharedFunctionInfoAndCount,
    __middle: *mut SharedFunctionInfoAndCount,
    __last: *mut SharedFunctionInfoAndCount,
    __comp: *mut __less,
) -> *mut SharedFunctionInfoAndCount {
    if __first == __middle {
        return _IterOps__ClassicAlgPolicy::next_SharedFunctionInfoAndCount_ptr(__middle, __last);
    }
    let last_iter = __partial_sort_impl_61f3(__first, __middle, __last, __comp);
    last_iter
}

#[inline]
pub unsafe fn __partial_sort_13f4(
    __first: UnalignedSlot_f64,
    __middle: UnalignedSlot_f64,
    __last: UnalignedSlot_f64,
    __comp: *mut __less,
) -> UnalignedSlot_f64 {
    if __first.base.op_eq(__middle.base) {
        return _IterOps__ClassicAlgPolicy::next_UnalignedSlot_f64(__middle, __last);
    }
    let last_iter = __partial_sort_impl_4560(__first, __middle, __last, __comp);
    last_iter
}

#[inline]
pub unsafe fn __partial_sort_3253(
    __first: UnalignedSlot_f32,
    __middle: UnalignedSlot_f32,
    __last: UnalignedSlot_f32,
    __comp: *mut __less,
) -> UnalignedSlot_f32 {
    if __first.base.op_eq(__middle.base) {
        return _IterOps__ClassicAlgPolicy::next_UnalignedSlot_f32(__middle, __last);
    }
    let last_iter = __partial_sort_impl_b967(__first, __middle, __last, __comp);
    last_iter
}

#[inline]
pub unsafe fn __partial_sort_ff25(
    __first: UnalignedSlot_i32,
    __middle: UnalignedSlot_i32,
    __last: UnalignedSlot_i32,
    __comp: *mut __less,
) -> UnalignedSlot_i32 {
    if __first.base.op_eq(__middle.base) {
        return _IterOps__ClassicAlgPolicy::next_UnalignedSlot_i32(__middle, __last);
    }
    let last_iter = __partial_sort_impl_82f1(__first, __middle, __last, __comp);
    last_iter
}

#[inline]
pub unsafe fn __partial_sort_6f8e(
    __first: UnalignedSlot_isize,
    __middle: UnalignedSlot_isize,
    __last: UnalignedSlot_isize,
    __comp: *mut __less,
) -> UnalignedSlot_isize {
    if __first.base.op_eq(__middle.base) {
        return _IterOps__ClassicAlgPolicy::next_UnalignedSlot_isize(__middle, __last);
    }
    let last_iter = __partial_sort_impl_8aa1(__first, __middle, __last, __comp);
    last_iter
}

#[inline]
pub unsafe fn __partial_sort_b126(
    __first: UnalignedSlot_i16,
    __middle: UnalignedSlot_i16,
    __last: UnalignedSlot_i16,
    __comp: *mut __less,
) -> UnalignedSlot_i16 {
    if __first.base.op_eq(__middle.base) {
        return _IterOps__ClassicAlgPolicy::next_UnalignedSlot_i16(__middle, __last);
    }
    let last_iter = __partial_sort_impl_7416(__first, __middle, __last, __comp);
    last_iter
}

#[inline]
pub unsafe fn __partial_sort_ae2a(
    __first: UnalignedSlot_i8,
    __middle: UnalignedSlot_i8,
    __last: UnalignedSlot_i8,
    __comp: *mut __less,
) -> UnalignedSlot_i8 {
    if __first.base.op_eq(__middle.base) {
        return _IterOps__ClassicAlgPolicy::next_UnalignedSlot_i8(__middle, __last);
    }
    let last_iter = __partial_sort_impl_4033(__first, __middle, __last, __comp);
    last_iter
}

#[inline]
pub unsafe fn __partial_sort_c0e4(
    __first: UnalignedSlot_u8,
    __middle: UnalignedSlot_u8,
    __last: UnalignedSlot_u8,
    __comp: *mut __less,
) -> UnalignedSlot_u8 {
    if __first.base.op_eq(__middle.base) {
        return _IterOps__ClassicAlgPolicy::next_UnalignedSlot_u8(__middle, __last);
    }
    let last_iter = __partial_sort_impl_b915(__first, __middle, __last, __comp);
    last_iter
}

#[inline]
pub unsafe fn __partial_sort_c518(
    __first: UnalignedSlot_u32,
    __middle: UnalignedSlot_u32,
    __last: UnalignedSlot_u32,
    __comp: *mut __less,
) -> UnalignedSlot_u32 {
    if __first.base.op_eq(__middle.base) {
        return _IterOps__ClassicAlgPolicy::next_UnalignedSlot_u32(__middle, __last);
    }
    let last_iter = __partial_sort_impl_584f(__first, __middle, __last, __comp);
    last_iter
}

#[inline]
pub unsafe fn __partial_sort_6186(
    __first: UnalignedSlot_usize,
    __middle: UnalignedSlot_usize,
    __last: UnalignedSlot_usize,
    __comp: *mut __less,
) -> UnalignedSlot_usize {
    if __first.base.op_eq(__middle.base) {
        return _IterOps__ClassicAlgPolicy::next_UnalignedSlot_usize(__middle, __last);
    }
    let last_iter = __partial_sort_impl_a49d(__first, __middle, __last, __comp);
    last_iter
}

#[inline]
pub unsafe fn __partial_sort_76d5(
    __first: UnalignedSlot_u16,
    __middle: UnalignedSlot_u16,
    __last: UnalignedSlot_u16,
    __comp: *mut __less,
) -> UnalignedSlot_u16 {
    if __first.base.op_eq(__middle.base) {
        return _IterOps__ClassicAlgPolicy::next_UnalignedSlot_u16(__middle, __last);
    }
    let last_iter = __partial_sort_impl_fec2(__first, __middle, __last, __comp);
    last_iter
}

#[inline]
pub unsafe fn __partial_sort_12ac(
    __first: *mut *mut ObjectData,
    __middle: *mut *mut ObjectData,
    __last: *mut *mut ObjectData,
    __comp: *mut __less,
) -> *mut *mut ObjectData {
    if __first == __middle {
        return _IterOps__ClassicAlgPolicy::next_ObjectData_ptr_ptr(__middle, __last);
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
        return _IterOps__ClassicAlgPolicy::next_Capture_ptr_ptr(__middle, __last);
    }
    let last_iter = __partial_sort_impl_423d(__first, __middle, __last, __comp);
    last_iter
}

#[inline]
pub unsafe fn __partial_sort_06c3(
    __first: AtomicSlot,
    __middle: AtomicSlot,
    __last: AtomicSlot,
    __comp: *mut EnumIndexComparator_GlobalDictionary,
) -> AtomicSlot {
    if __first.base.op_eq(__middle.base) {
        return _IterOps__ClassicAlgPolicy::next_AtomicSlot(__middle, __last);
    }
    let last_iter = __partial_sort_impl_666a(__first, __middle, __last, __comp);
    last_iter
}

#[inline]
pub unsafe fn __partial_sort_f807(
    __first: AtomicSlot,
    __middle: AtomicSlot,
    __last: AtomicSlot,
    __comp: *mut EnumIndexComparator_NameDictionary,
) -> AtomicSlot {
    if __first.base.op_eq(__middle.base) {
        return _IterOps__ClassicAlgPolicy::next_AtomicSlot(__middle, __last);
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
        return _IterOps__ClassicAlgPolicy::next_LiveRange_ptr_ptr(__middle, __last);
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
        return _IterOps__ClassicAlgPolicy::next_TopLevelLiveRange_ptr_ptr(__middle, __last);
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
        return _IterOps__RangeAlgPolicy::next.call_LoopInfo_ptr_LoopInfo_ptr(__middle, __last);
    }
    let last_iter = __partial_sort_impl__RangeAlgPolicy_bad5(__first, __middle, __last, __comp);
    last_iter
}

#[inline]
pub unsafe fn __partial_sort__RangeAlgPolicy_6715(
    __first: *mut i32,
    __middle: *mut i32,
    __last: *mut i32,
    __comp: *mut greater_i32,
) -> *mut i32 {
    if __first == __middle {
        return _IterOps__RangeAlgPolicy::next.call_i32_ptr_i32_ptr(__middle, __last);
    }
    let last_iter = __partial_sort_impl__RangeAlgPolicy_2b35(__first, __middle, __last, __comp);
    last_iter
}

#[inline]
pub unsafe fn partial_sort___wrap_iter_u32_ptr_Lambda(
    __first: __wrap_iter_u32_ptr,
    __middle: __wrap_iter_u32_ptr,
    __last: __wrap_iter_u32_ptr,
    mut __comp: Serializer_OptimizeBackReferences_Lambda,
) {
    __partial_sort_7c90(__first, __middle, __last, &raw mut __comp);
}
