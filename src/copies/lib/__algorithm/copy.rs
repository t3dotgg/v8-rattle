//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__algorithm/copy.h

use crate::include::v8_isolate::{Isolate, Isolate_UseCounterFeature};
use crate::include::v8_local_handle::{LocalUnchecked_Message, LocalUnchecked_Module};
use crate::include::v8_profiler::{AllocationProfile_Allocation, AllocationProfile_Sample, CpuProfileDeoptFrame};
use crate::include::v8_unwinder::MemoryRange;
use crate::lib::__algorithm::copy::__copy_impl;
use crate::lib::__algorithm::in_out_result::{
    __in_out_result_const_i8_ptr_i8_ptr, __in_out_result_const_string_ptr_string_ptr,
};
use crate::lib::__bit_reference::{__bit_iterator___bitset_2_128_0, __specialized_algorithm___copy_e852};
use crate::lib::__iterator::back_insert_iterator::back_insert_iterator_string;
use crate::lib::__iterator::wrap_iter::__wrap_iter_const_i8_ptr;
use crate::lib::__utility::pair::pair_i32_i32;
use crate::lib::regex::csub_match;
use crate::lib::string::string;
use crate::lib::variant::variant_HistogramUpdate_4b84;
use crate::src::base::address_region::AddressRegion;
use crate::src::base::discriminated_union::DiscriminatedUnion_f0d8;
use crate::src::codegen::machine_type::{MachineRepresentation, MachineType};
use crate::src::compiler::backend::instruction::MoveOperands;
use crate::src::compiler::backend::instruction_scheduler::InstructionScheduler_ScheduleGraphNode;
use crate::src::compiler::backend::instruction_selector_impl::CaseInfo;
use crate::src::compiler::backend::register_allocator::{UseInterval, UsePosition};
use crate::src::compiler::heap_refs::ObjectData;
use crate::src::compiler::node::Node;
use crate::src::compiler::turbofan_types::Type;
use crate::src::compiler::turboshaft::graph::Block;
use crate::src::compiler::turboshaft::index::{OpIndex, V_Object};
use crate::src::compiler::turboshaft::wasm_shuffle_reducer::WasmShuffleAnalyzer_ShuffleWindow;
use crate::src::copies::lib::__algorithm::copy_move_common::{
    __Cr___copy_trivial_impl_Node_ptr_Node_ptr_Node_ptr_ptr_Node_ptr_ptr_Node_ptr_ptr_58_b2251,
    __Cr___copy_trivial_impl_Node_ptr_Node_ptr_Node_ptr_ptr_Node_ptr_ptr_Node_ptr_ptr_58_f81d7,
    __Cr___copy_trivial_impl_const_u16_u16_u16_ptr_u16_ptr_u16_ptr_58_8dbd7,
    __Cr___copy_trivial_impl_const_u16_u16_u16_ptr_u16_ptr_u16_ptr_58_a5265, __copy_move_unwrap_iters___copy_impl_02d8,
    __copy_move_unwrap_iters___copy_impl_04aa, __copy_move_unwrap_iters___copy_impl_052a,
    __copy_move_unwrap_iters___copy_impl_09b3, __copy_move_unwrap_iters___copy_impl_0fd6,
    __copy_move_unwrap_iters___copy_impl_1080, __copy_move_unwrap_iters___copy_impl_14d5,
    __copy_move_unwrap_iters___copy_impl_15f3, __copy_move_unwrap_iters___copy_impl_1770,
    __copy_move_unwrap_iters___copy_impl_181e, __copy_move_unwrap_iters___copy_impl_182e,
    __copy_move_unwrap_iters___copy_impl_2162, __copy_move_unwrap_iters___copy_impl_23a1,
    __copy_move_unwrap_iters___copy_impl_2b8c, __copy_move_unwrap_iters___copy_impl_2d9d,
    __copy_move_unwrap_iters___copy_impl_309d, __copy_move_unwrap_iters___copy_impl_33a2,
    __copy_move_unwrap_iters___copy_impl_3a58, __copy_move_unwrap_iters___copy_impl_3b9a,
    __copy_move_unwrap_iters___copy_impl_4302, __copy_move_unwrap_iters___copy_impl_4421,
    __copy_move_unwrap_iters___copy_impl_4730, __copy_move_unwrap_iters___copy_impl_4934,
    __copy_move_unwrap_iters___copy_impl_4964, __copy_move_unwrap_iters___copy_impl_4c8b,
    __copy_move_unwrap_iters___copy_impl_4f8c, __copy_move_unwrap_iters___copy_impl_516c,
    __copy_move_unwrap_iters___copy_impl_53d1, __copy_move_unwrap_iters___copy_impl_55db,
    __copy_move_unwrap_iters___copy_impl_56d5, __copy_move_unwrap_iters___copy_impl_5a80,
    __copy_move_unwrap_iters___copy_impl_5bcb, __copy_move_unwrap_iters___copy_impl_5d3e,
    __copy_move_unwrap_iters___copy_impl_5e8b, __copy_move_unwrap_iters___copy_impl_5fb2,
    __copy_move_unwrap_iters___copy_impl_6055, __copy_move_unwrap_iters___copy_impl_62df,
    __copy_move_unwrap_iters___copy_impl_69c6, __copy_move_unwrap_iters___copy_impl_6c81,
    __copy_move_unwrap_iters___copy_impl_727c, __copy_move_unwrap_iters___copy_impl_732c,
    __copy_move_unwrap_iters___copy_impl_7483, __copy_move_unwrap_iters___copy_impl_74af,
    __copy_move_unwrap_iters___copy_impl_7a19, __copy_move_unwrap_iters___copy_impl_7c0b,
    __copy_move_unwrap_iters___copy_impl_7c24, __copy_move_unwrap_iters___copy_impl_7cf1,
    __copy_move_unwrap_iters___copy_impl_7f75, __copy_move_unwrap_iters___copy_impl_80a9,
    __copy_move_unwrap_iters___copy_impl_8125, __copy_move_unwrap_iters___copy_impl_855b,
    __copy_move_unwrap_iters___copy_impl_8926, __copy_move_unwrap_iters___copy_impl_89db,
    __copy_move_unwrap_iters___copy_impl_905d, __copy_move_unwrap_iters___copy_impl_90e1,
    __copy_move_unwrap_iters___copy_impl_941f, __copy_move_unwrap_iters___copy_impl_963a,
    __copy_move_unwrap_iters___copy_impl_96e4, __copy_move_unwrap_iters___copy_impl_9890,
    __copy_move_unwrap_iters___copy_impl_9cc8, __copy_move_unwrap_iters___copy_impl_9dee,
    __copy_move_unwrap_iters___copy_impl_9e3e, __copy_move_unwrap_iters___copy_impl_a874,
    __copy_move_unwrap_iters___copy_impl_a8ac, __copy_move_unwrap_iters___copy_impl_b001,
    __copy_move_unwrap_iters___copy_impl_b0c5, __copy_move_unwrap_iters___copy_impl_b18f,
    __copy_move_unwrap_iters___copy_impl_b322, __copy_move_unwrap_iters___copy_impl_ba3a,
    __copy_move_unwrap_iters___copy_impl_bb38, __copy_move_unwrap_iters___copy_impl_bc1c,
    __copy_move_unwrap_iters___copy_impl_bd15, __copy_move_unwrap_iters___copy_impl_bed8,
    __copy_move_unwrap_iters___copy_impl_c06b, __copy_move_unwrap_iters___copy_impl_c07e,
    __copy_move_unwrap_iters___copy_impl_c0ae, __copy_move_unwrap_iters___copy_impl_c7f7,
    __copy_move_unwrap_iters___copy_impl_cb14, __copy_move_unwrap_iters___copy_impl_cc1a,
    __copy_move_unwrap_iters___copy_impl_ccd1, __copy_move_unwrap_iters___copy_impl_d13b,
    __copy_move_unwrap_iters___copy_impl_d14a, __copy_move_unwrap_iters___copy_impl_db23,
    __copy_move_unwrap_iters___copy_impl_e179, __copy_move_unwrap_iters___copy_impl_e3f8,
    __copy_move_unwrap_iters___copy_impl_e5d0, __copy_move_unwrap_iters___copy_impl_e6ad,
    __copy_move_unwrap_iters___copy_impl_e7f0, __copy_move_unwrap_iters___copy_impl_f03f,
    __copy_move_unwrap_iters___copy_impl_f3d6, __copy_move_unwrap_iters___copy_impl_f57a,
    __copy_move_unwrap_iters___copy_impl_f5f5, __copy_move_unwrap_iters___copy_impl_f60f,
    __copy_move_unwrap_iters___copy_impl_f9a9, __copy_move_unwrap_iters___copy_impl_fbbf,
    __copy_move_unwrap_iters___copy_impl_fcbd, __copy_move_unwrap_iters___copy_impl_fe77,
    __copy_move_unwrap_iters___copy_impl_ffcd, __copy_trivial_impl_016c, __copy_trivial_impl_08bd,
    __copy_trivial_impl_10bf, __copy_trivial_impl_2445, __copy_trivial_impl_2493, __copy_trivial_impl_2ad7,
    __copy_trivial_impl_43ce, __copy_trivial_impl_4add, __copy_trivial_impl_5a78, __copy_trivial_impl_5f82,
    __copy_trivial_impl_6a38, __copy_trivial_impl_76a4, __copy_trivial_impl_7f26, __copy_trivial_impl_8594,
    __copy_trivial_impl_88b3, __copy_trivial_impl_91b0, __copy_trivial_impl_92b1, __copy_trivial_impl_9420,
    __copy_trivial_impl_AddressRegion_AddressRegion, __copy_trivial_impl_BasePage_ptr_BasePage_ptr,
    __copy_trivial_impl_BasicBlock_ptr_BasicBlock_ptr, __copy_trivial_impl_Block_ptr_Block_ptr,
    __copy_trivial_impl_CallTarget_CallTarget, __copy_trivial_impl_Flag_Flag,
    __copy_trivial_impl_LiftoffVarState_LiftoffVarState, __copy_trivial_impl_MoveOperands_ptr_059b,
    __copy_trivial_impl_ObjectData_ptr_ObjectData_ptr, __copy_trivial_impl_OpIndex_OpIndex,
    __copy_trivial_impl_ShuffleWindow_ShuffleWindow, __copy_trivial_impl_Tagged_Context_Tagged_Context,
    __copy_trivial_impl_UseInterval_UseInterval, __copy_trivial_impl_UsePosition_ptr_UsePosition_ptr,
    __copy_trivial_impl_WasmCode_ptr_WasmCode_ptr, __copy_trivial_impl_b4b0, __copy_trivial_impl_baf0,
    __copy_trivial_impl_cbe9, __copy_trivial_impl_const_Allocation_Allocation,
    __copy_trivial_impl_const_Block_ptr_const_Block_ptr, __copy_trivial_impl_const_CaseInfo_CaseInfo,
    __copy_trivial_impl_const_Interval_Interval, __copy_trivial_impl_const_MachineType_MachineType,
    __copy_trivial_impl_const_Node_ptr_Node_ptr, __copy_trivial_impl_const_Sample_Sample,
    __copy_trivial_impl_const_Type_Type, __copy_trivial_impl_const_ValueKind_ValueKind,
    __copy_trivial_impl_const_ValueType_ValueType, __copy_trivial_impl_const_Variable_ptr_Variable_ptr,
    __copy_trivial_impl_const_WasmExport_WasmExport, __copy_trivial_impl_const_f32_f32,
    __copy_trivial_impl_const_f64_f64, __copy_trivial_impl_const_fn_fn, __copy_trivial_impl_const_i32_i32,
    __copy_trivial_impl_const_i8_i8, __copy_trivial_impl_const_i8_ptr_const_i8_ptr, __copy_trivial_impl_const_u32_u32,
    __copy_trivial_impl_const_u8_u8, __copy_trivial_impl_const_usize_usize, __copy_trivial_impl_e00c,
    __copy_trivial_impl_e7bd, __copy_trivial_impl_fa7c, __copy_trivial_impl_ff6a, __copy_trivial_impl_i32_i32,
    __copy_trivial_impl_u8_u8, __copy_trivial_impl_usize_ptr_usize_ptr, __copy_trivial_impl_usize_usize,
};
use crate::src::copies::lib::__algorithm::in_out_result::{
    __Cr___in_out_result_Block_ptr_ptr_Block_ptr_ptr_41114, __Cr___in_out_result_Block_ptr_ptr_Block_ptr_ptr_6edb2,
    __Cr___in_out_result_Node_ptr_ptr_Node_ptr_ptr_49485, __Cr___in_out_result_Node_ptr_ptr_Node_ptr_ptr_50646,
    __Cr___in_out_result_const_u16_ptr_u16_ptr_2fa4a, __Cr___in_out_result_const_u16_ptr_u16_ptr_6c530,
    __in_out_result_0651, __in_out_result_0927, __in_out_result_09f4, __in_out_result_0aba, __in_out_result_0c40,
    __in_out_result_1bf5, __in_out_result_1e5b, __in_out_result_2832, __in_out_result_2899, __in_out_result_2b4f,
    __in_out_result_3610, __in_out_result_4111, __in_out_result_4368, __in_out_result_4490, __in_out_result_46bb,
    __in_out_result_47f6, __in_out_result_4858, __in_out_result_4952, __in_out_result_4fb4, __in_out_result_542a,
    __in_out_result_6091, __in_out_result_62d3, __in_out_result_6390, __in_out_result_644b, __in_out_result_654a,
    __in_out_result_67ed, __in_out_result_76ca, __in_out_result_7cd5, __in_out_result_84d3, __in_out_result_899c,
    __in_out_result_8b59, __in_out_result_8b7a, __in_out_result_8d39, __in_out_result_929c, __in_out_result_9387,
    __in_out_result_96be, __in_out_result_96db, __in_out_result_9906, __in_out_result_9e08,
    __in_out_result_BasePage_ptr_ptr_b9d9, __in_out_result_CallTarget_ptr_CallTarget_ptr,
    __in_out_result_Flag_ptr_Flag_ptr, __in_out_result_MemoryRange_ptr_b1f4, __in_out_result_OpIndex_ptr_OpIndex_ptr,
    __in_out_result_UseInterval_ptr_UseInterval_ptr, __in_out_result_V_Object_ptr_OpIndex_ptr,
    __in_out_result_WasmCode_ptr_ptr_36d3, __in_out_result___wrap_iter_const_u8_ptr_u8_ptr,
    __in_out_result___wrap_iter_u8_ptr_u8_ptr, __in_out_result_a516, __in_out_result_a6b9, __in_out_result_bbb5,
    __in_out_result_bc5e, __in_out_result_c403, __in_out_result_cc7f, __in_out_result_const_CaseInfo_ptr_CaseInfo_ptr,
    __in_out_result_const_Interval_ptr_Interval_ptr, __in_out_result_const_Node_ptr_ptr_Node_ptr_ptr,
    __in_out_result_const_Sample_ptr_Sample_ptr, __in_out_result_const_Type_ptr_Type_ptr,
    __in_out_result_const_f32_ptr_f32_ptr, __in_out_result_const_f64_ptr_f64_ptr, __in_out_result_const_fn_ptr_fn_ptr,
    __in_out_result_const_i32_ptr_i32_ptr, __in_out_result_const_i8_ptr_88eb,
    __in_out_result_const_i8_ptr_ptr_i8_ptr_ptr, __in_out_result_const_u16_ptr_u8_ptr,
    __in_out_result_const_u32_ptr_u32_ptr, __in_out_result_const_u8_ptr___wrap_iter_u8_ptr,
    __in_out_result_const_u8_ptr_u16_ptr, __in_out_result_const_u8_ptr_u8_ptr,
    __in_out_result_const_usize_ptr_usize_ptr, __in_out_result_d0de, __in_out_result_d2dd, __in_out_result_d2f4,
    __in_out_result_d6b9, __in_out_result_dcc9, __in_out_result_dfde, __in_out_result_e004, __in_out_result_e258,
    __in_out_result_e3ab, __in_out_result_f256, __in_out_result_f29c, __in_out_result_f4e4, __in_out_result_f707,
    __in_out_result_f830, __in_out_result_f99d, __in_out_result_fcc5, __in_out_result_i32_ptr_i32_ptr,
    __in_out_result_u8_ptr_u8_ptr, __in_out_result_usize_ptr_ptr_usize_ptr_ptr, __in_out_result_usize_ptr_usize_ptr,
};
use crate::src::copies::lib::__iterator::back_insert_iterator::back_insert_iterator_vector_MemoryRange;
use crate::src::copies::lib::__iterator::move_iterator::{
    move_iterator_02cd, move_iterator_1808, move_iterator_9eee, move_iterator___wrap_iter_PooledPage_ptr,
    move_iterator___wrap_iter_unique_ptr_Task_ptr, op_eq_076d, op_eq_4abf, op_eq_6d72, op_eq_79b8, op_eq_8d87,
};
use crate::src::copies::lib::__iterator::wrap_iter::{
    __wrap_iter_545b, __wrap_iter_6549, __wrap_iter_769d, __wrap_iter_AddressRegion_ptr, __wrap_iter_BasePage_ptr_ptr,
    __wrap_iter_MemoryRange_ptr, __wrap_iter_Tagged_HeapObject_ptr, __wrap_iter_WasmCompilationUnit_ptr,
    __wrap_iter_const_u8_ptr, __wrap_iter_u8_ptr,
};
use crate::src::copies::lib::__memory::unique_ptr::__Cr_unique_ptr_Task_abff1;
use crate::src::copies::lib::__utility::pair::{pair_span_const_u8_span_const_u8, pair_usize_const_i8_ptr};
use crate::src::copies::lib::__vector::vector::vector_u8;
use crate::src::debug::debug_coverage::CoverageBlock;
use crate::src::flags::flags_impl::Flag;
use crate::src::handles::handles::{DirectHandleUnchecked_JSMessageObject, DirectHandleUnchecked_SourceTextModule};
use crate::src::heap::cppgc_internal::heap_page::BasePage;
use crate::src::heap::memory_pool::{MemoryPool_PooledVirtualMemory, PooledPage};
use crate::src::heap::mutable_page::MutablePage;
use crate::src::heap::read_only_spaces::ReadOnlyPage;
use crate::src::heap::scavenger::PinnedObjectEntry;
use crate::src::json::json_stringifier::ContinuationRecord;
use crate::src::maglev::maglev_basic_block::BasicBlock;
use crate::src::maglev::maglev_reducer::SubgraphBase_3fd1_Variable;
use crate::src::objects::tagged::{Tagged_Context, Tagged_HeapObject, Tagged_NativeContext};
use crate::src::profiler::profile_generator::CodeEntryAndPosition;
use crate::src::regexp::regexp_ast::Interval;
use crate::src::snapshot::serializer_deserializer::SerializeEmbedderFieldsCallback;
use crate::src::wasm::baseline::liftoff_varstate::LiftoffVarState;
use crate::src::wasm::function_compiler::WasmCompilationUnit;
use crate::src::wasm::value_type::{ModuleTypeIndex, ValueKind, ValueType};
use crate::src::wasm::wasm_code_manager::{UnpublishedWasmCode, WasmCode};
use crate::src::wasm::wasm_module::{CallTarget, WasmExport};
use crate::src::wasm::wasm_serialization::DeserializationUnit;

impl __copy_impl {
    #[inline]
    pub unsafe fn call_const_i8_ptr_a69a(
        self,
        mut __first: *const i8,
        __last: *const i8,
        mut __result: back_insert_iterator_string,
    ) -> __in_out_result_const_i8_ptr_88eb {
        while __first != __last {
            back_insert_iterator_string::__Cr_op_assign_i8_ref_10573(
                back_insert_iterator_string::__Cr_op_deref_b9cd3(&raw mut __result),
                *__first,
            );
            __first = __first.add(1);
        }
        __in_out_result_const_i8_ptr_88eb { __in_: __first, __out_: __result }
    }

    #[inline]
    pub unsafe fn call_9673(
        self,
        mut __first: *const csub_match,
        __last: *const csub_match,
        mut __result: *mut csub_match,
    ) -> __in_out_result_6390 {
        while __first != __last {
            csub_match::op_assign(__result, __first);
            __first = __first.add(1);
            __result = __result.add(1);
        }
        __in_out_result_6390 { __in_: __first, __out_: __result }
    }

    #[inline]
    pub unsafe fn call_2d91(
        self,
        mut __first: *const pair_i32_i32,
        __last: *const pair_i32_i32,
        mut __result: *mut pair_i32_i32,
    ) -> __in_out_result_d2dd {
        while __first != __last {
            pair_i32_i32::__Cr_op_assign_pair_i32_i32_ref_481ea(__result, __first);
            __first = __first.add(1);
            __result = __result.add(1);
        }
        __in_out_result_d2dd { __in_: __first, __out_: __result }
    }

    #[inline]
    pub unsafe fn call_3f76(
        self,
        mut __first: *const pair_span_const_u8_span_const_u8,
        __last: *const pair_span_const_u8_span_const_u8,
        mut __result: *mut pair_span_const_u8_span_const_u8,
    ) -> __in_out_result_d6b9 {
        while __first != __last {
            pair_span_const_u8_span_const_u8::__Cr_op_assign_pair_span_const_u8_span_const_u8_ref_361cb(
                __result, __first,
            );
            __first = __first.add(1);
            __result = __result.add(1);
        }
        __in_out_result_d6b9 { __in_: __first, __out_: __result }
    }

    #[inline]
    pub unsafe fn call_741a(
        self,
        mut __first: *const pair_usize_const_i8_ptr,
        __last: *const pair_usize_const_i8_ptr,
        mut __result: *mut pair_usize_const_i8_ptr,
    ) -> __in_out_result_2b4f {
        while __first != __last {
            pair_usize_const_i8_ptr::op_assign(__result, __first);
            __first = __first.add(1);
            __result = __result.add(1);
        }
        __in_out_result_2b4f { __in_: __first, __out_: __result }
    }

    #[inline]
    pub unsafe fn call_const_string_ptr_504a(
        self,
        mut __first: *const string,
        __last: *const string,
        mut __result: *mut string,
    ) -> __in_out_result_const_string_ptr_string_ptr {
        while __first != __last {
            string::__Cr_op_assign_string_ref_d0e05(__result, __first);
            __first = __first.add(1);
            __result = __result.add(1);
        }
        __in_out_result_const_string_ptr_string_ptr { __in_: __first, __out_: __result }
    }

    #[inline]
    pub unsafe fn call_9a38(
        self,
        mut __first: *const vector_u8,
        __last: *const vector_u8,
        mut __result: *mut vector_u8,
    ) -> __in_out_result_67ed {
        while __first != __last {
            vector_u8::__Cr_op_assign_vector_u8_ref_dc176(__result, __first);
            __first = __first.add(1);
            __result = __result.add(1);
        }
        __in_out_result_67ed { __in_: __first, __out_: __result }
    }

    #[inline]
    pub unsafe fn call_const_u8_ptr_eae5(
        self,
        mut __first: *const u8,
        __last: *const u8,
        mut __result: *mut u16,
    ) -> __in_out_result_const_u8_ptr_u16_ptr {
        while __first != __last {
            *__result = *__first as u16;
            __first = __first.add(1);
            __result = __result.add(1);
        }
        __in_out_result_const_u8_ptr_u16_ptr { __in_: __first, __out_: __result }
    }

    #[inline]
    pub unsafe fn call_const_u16_ptr_dec5(
        self,
        mut __first: *const u16,
        __last: *const u16,
        mut __result: *mut u8,
    ) -> __in_out_result_const_u16_ptr_u8_ptr {
        while __first != __last {
            *__result = *__first as u8;
            __first = __first.add(1);
            __result = __result.add(1);
        }
        __in_out_result_const_u16_ptr_u8_ptr { __in_: __first, __out_: __result }
    }

    #[inline]
    pub unsafe fn call_00b7(
        self,
        mut __first: move_iterator___wrap_iter_unique_ptr_Task_ptr,
        __last: move_iterator___wrap_iter_unique_ptr_Task_ptr,
        mut __result: *mut __Cr_unique_ptr_Task_abff1,
    ) -> __in_out_result_d2f4 {
        while !op_eq_8d87(&raw const __first, &raw const __last) {
            __Cr_unique_ptr_Task_abff1::op_assign(
                __result,
                move_iterator___wrap_iter_unique_ptr_Task_ptr::op_deref(&raw const __first),
            );
            move_iterator___wrap_iter_unique_ptr_Task_ptr::op_inc(&raw mut __first);
            __result = __result.add(1);
        }
        __in_out_result_d2f4 { __in_: __first, __out_: __result }
    }

    #[inline]
    pub unsafe fn call_ce3b(
        self,
        mut __first: move_iterator_1808,
        __last: move_iterator_1808,
        mut __result: *mut MemoryPool_PooledVirtualMemory,
    ) -> __in_out_result_9e08 {
        while !op_eq_4abf(&raw const __first, &raw const __last) {
            MemoryPool_PooledVirtualMemory::op_assign(__result, move_iterator_1808::op_deref(&raw const __first));
            move_iterator_1808::op_inc(&raw mut __first);
            __result = __result.add(1);
        }
        __in_out_result_9e08 { __in_: __first, __out_: __result }
    }

    #[inline]
    pub unsafe fn call_5fa2(
        self,
        mut __first: move_iterator___wrap_iter_PooledPage_ptr,
        __last: move_iterator___wrap_iter_PooledPage_ptr,
        mut __result: *mut PooledPage,
    ) -> __in_out_result_0927 {
        while !op_eq_6d72(&raw const __first, &raw const __last) {
            PooledPage::op_assign(__result, move_iterator___wrap_iter_PooledPage_ptr::op_deref(&raw const __first));
            move_iterator___wrap_iter_PooledPage_ptr::op_inc(&raw mut __first);
            __result = __result.add(1);
        }
        __in_out_result_0927 { __in_: __first, __out_: __result }
    }

    #[inline]
    pub unsafe fn call_ce68(
        self,
        mut __first: move_iterator_9eee,
        __last: move_iterator_9eee,
        mut __result: *mut DeserializationUnit,
    ) -> __in_out_result_4490 {
        while !op_eq_076d(&raw const __first, &raw const __last) {
            DeserializationUnit::op_assign(__result, move_iterator_9eee::op_deref(&raw const __first));
            move_iterator_9eee::op_inc(&raw mut __first);
            __result = __result.add(1);
        }
        __in_out_result_4490 { __in_: __first, __out_: __result }
    }

    #[inline]
    pub unsafe fn call_6078(
        self,
        mut __first: move_iterator_02cd,
        __last: move_iterator_02cd,
        mut __result: *mut UnpublishedWasmCode,
    ) -> __in_out_result_0aba {
        while !op_eq_79b8(&raw const __first, &raw const __last) {
            UnpublishedWasmCode::op_assign(__result, move_iterator_02cd::op_deref(&raw const __first));
            move_iterator_02cd::op_inc(&raw mut __first);
            __result = __result.add(1);
        }
        __in_out_result_0aba { __in_: __first, __out_: __result }
    }

    #[inline]
    pub unsafe fn call_MemoryRange_ptr_e6ed(
        self,
        mut __first: *mut MemoryRange,
        __last: *mut MemoryRange,
        mut __result: back_insert_iterator_vector_MemoryRange,
    ) -> __in_out_result_MemoryRange_ptr_b1f4 {
        while __first != __last {
            back_insert_iterator_vector_MemoryRange::op_assign(
                back_insert_iterator_vector_MemoryRange::op_deref(&raw mut __result),
                __first,
            );
            __first = __first.add(1);
        }
        __in_out_result_MemoryRange_ptr_b1f4 { __in_: __first, __out_: __result }
    }

    #[inline]
    pub unsafe fn call_V_Object_ptr_5687(
        self,
        mut __first: *mut V_Object,
        __last: *mut V_Object,
        mut __result: *mut OpIndex,
    ) -> __in_out_result_V_Object_ptr_OpIndex_ptr {
        while __first != __last {
            *__result = (*__first).base;
            __first = __first.add(1);
            __result = __result.add(1);
        }
        __in_out_result_V_Object_ptr_OpIndex_ptr { __in_: __first, __out_: __result }
    }

    #[inline]
    pub unsafe fn call_ee52(
        __first: __bit_iterator___bitset_2_128_0,
        __last: __bit_iterator___bitset_2_128_0,
        __result: __bit_iterator___bitset_2_128_0,
    ) -> __in_out_result_2832 {
        __specialized_algorithm___copy_e852::call(__first, __last, __result)
    }

    // At this point, the iterators have been unwrapped so any `contiguous_iterator` has been unwrapped to a pointer.
    #[inline]
    pub unsafe fn call_const_i8_ptr_const_i8_ptr_0(
        self,
        __first: *const *const i8,
        __last: *const *const i8,
        __result: *mut *const i8,
    ) -> __in_out_result_const_i8_ptr_ptr_i8_ptr_ptr {
        __copy_trivial_impl_const_i8_ptr_const_i8_ptr(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn __Cr_call_const_i8_i8_0_i8_ptr_i8_ptr_i8_ptr_const_115_f3eef(
        self,
        __first: *const i8,
        __last: *const i8,
        __result: *mut i8,
    ) -> __in_out_result_const_i8_ptr_i8_ptr {
        __copy_trivial_impl_const_i8_i8(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn __Cr_call_const_u16_u16_0_u16_ptr_u16_ptr_u16_ptr_const_115_5e56a(
        self,
        __first: *const u16,
        __last: *const u16,
        __result: *mut u16,
    ) -> __Cr___in_out_result_const_u16_ptr_u16_ptr_6c530 {
        __Cr___copy_trivial_impl_const_u16_u16_u16_ptr_u16_ptr_u16_ptr_58_8dbd7(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_const_f64_f64_0(
        self,
        __first: *const f64,
        __last: *const f64,
        __result: *mut f64,
    ) -> __in_out_result_const_f64_ptr_f64_ptr {
        __copy_trivial_impl_const_f64_f64(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_const_f32_f32_0(
        self,
        __first: *const f32,
        __last: *const f32,
        __result: *mut f32,
    ) -> __in_out_result_const_f32_ptr_f32_ptr {
        __copy_trivial_impl_const_f32_f32(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_const_i32_i32_0(
        self,
        __first: *const i32,
        __last: *const i32,
        __result: *mut i32,
    ) -> __in_out_result_const_i32_ptr_i32_ptr {
        __copy_trivial_impl_const_i32_i32(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_const_u8_u8_0(
        self,
        __first: *const u8,
        __last: *const u8,
        __result: *mut u8,
    ) -> __in_out_result_const_u8_ptr_u8_ptr {
        __copy_trivial_impl_const_u8_u8(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_const_u32_u32_0(
        self,
        __first: *const u32,
        __last: *const u32,
        __result: *mut u32,
    ) -> __in_out_result_const_u32_ptr_u32_ptr {
        __copy_trivial_impl_const_u32_u32(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_const_usize_usize_0(
        self,
        __first: *const usize,
        __last: *const usize,
        __result: *mut usize,
    ) -> __in_out_result_const_usize_ptr_usize_ptr {
        __copy_trivial_impl_const_usize_usize(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn __Cr_call_const_u16_u16_0_u16_ptr_u16_ptr_u16_ptr_const_115_001e8(
        self,
        __first: *const u16,
        __last: *const u16,
        __result: *mut u16,
    ) -> __Cr___in_out_result_const_u16_ptr_u16_ptr_2fa4a {
        __Cr___copy_trivial_impl_const_u16_u16_u16_ptr_u16_ptr_u16_ptr_58_a5265(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_const_Allocation_Allocation_0(
        self,
        __first: *const AllocationProfile_Allocation,
        __last: *const AllocationProfile_Allocation,
        __result: *mut AllocationProfile_Allocation,
    ) -> __in_out_result_929c {
        __copy_trivial_impl_const_Allocation_Allocation(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_const_Sample_Sample_0(
        self,
        __first: *const AllocationProfile_Sample,
        __last: *const AllocationProfile_Sample,
        __result: *mut AllocationProfile_Sample,
    ) -> __in_out_result_const_Sample_ptr_Sample_ptr {
        __copy_trivial_impl_const_Sample_Sample(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_456e(
        self,
        __first: *const CpuProfileDeoptFrame,
        __last: *const CpuProfileDeoptFrame,
        __result: *mut CpuProfileDeoptFrame,
    ) -> __in_out_result_46bb {
        __copy_trivial_impl_fa7c(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_3d62(
        self,
        __first: *const Isolate_UseCounterFeature,
        __last: *const Isolate_UseCounterFeature,
        __result: *mut Isolate_UseCounterFeature,
    ) -> __in_out_result_fcc5 {
        __copy_trivial_impl_2445(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_2bee(
        self,
        __first: *const DiscriminatedUnion_f0d8,
        __last: *const DiscriminatedUnion_f0d8,
        __result: *mut DiscriminatedUnion_f0d8,
    ) -> __in_out_result_7cd5 {
        __copy_trivial_impl_5f82(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_c9bf(
        self,
        __first: *const CodeEntryAndPosition,
        __last: *const CodeEntryAndPosition,
        __result: *mut CodeEntryAndPosition,
    ) -> __in_out_result_8b59 {
        __copy_trivial_impl_9420(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_7543(
        self,
        __first: *const CoverageBlock,
        __last: *const CoverageBlock,
        __result: *mut CoverageBlock,
    ) -> __in_out_result_e004 {
        __copy_trivial_impl_5a78(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_4b11(
        self,
        __first: *const DirectHandleUnchecked_JSMessageObject,
        __last: *const DirectHandleUnchecked_JSMessageObject,
        __result: *mut DirectHandleUnchecked_JSMessageObject,
    ) -> __in_out_result_cc7f {
        __copy_trivial_impl_10bf(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_10ad(
        self,
        __first: *const DirectHandleUnchecked_SourceTextModule,
        __last: *const DirectHandleUnchecked_SourceTextModule,
        __result: *mut DirectHandleUnchecked_SourceTextModule,
    ) -> __in_out_result_76ca {
        __copy_trivial_impl_b4b0(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_8132(
        self,
        __first: *const LocalUnchecked_Message,
        __last: *const LocalUnchecked_Message,
        __result: *mut LocalUnchecked_Message,
    ) -> __in_out_result_dfde {
        __copy_trivial_impl_43ce(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_586f(
        self,
        __first: *const LocalUnchecked_Module,
        __last: *const LocalUnchecked_Module,
        __result: *mut LocalUnchecked_Module,
    ) -> __in_out_result_9387 {
        __copy_trivial_impl_cbe9(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_342d(
        self,
        __first: *const MachineRepresentation,
        __last: *const MachineRepresentation,
        __result: *mut MachineRepresentation,
    ) -> __in_out_result_bc5e {
        __copy_trivial_impl_baf0(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_const_MachineType_MachineType_0(
        self,
        __first: *const MachineType,
        __last: *const MachineType,
        __result: *mut MachineType,
    ) -> __in_out_result_8b7a {
        __copy_trivial_impl_const_MachineType_MachineType(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_22ef(
        self,
        __first: *const PinnedObjectEntry,
        __last: *const PinnedObjectEntry,
        __result: *mut PinnedObjectEntry,
    ) -> __in_out_result_4858 {
        __copy_trivial_impl_8594(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_ee62(
        self,
        __first: *const SerializeEmbedderFieldsCallback,
        __last: *const SerializeEmbedderFieldsCallback,
        __result: *mut SerializeEmbedderFieldsCallback,
    ) -> __in_out_result_96db {
        __copy_trivial_impl_91b0(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_aaa5(
        self,
        __first: *const Tagged_Context,
        __last: *const Tagged_Context,
        __result: *mut Tagged_Context,
    ) -> __in_out_result_2899 {
        __copy_trivial_impl_2493(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_const_CaseInfo_CaseInfo_0(
        self,
        __first: *const CaseInfo,
        __last: *const CaseInfo,
        __result: *mut CaseInfo,
    ) -> __in_out_result_const_CaseInfo_ptr_CaseInfo_ptr {
        __copy_trivial_impl_const_CaseInfo_CaseInfo(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_const_Type_Type_0(
        self,
        __first: *const Type,
        __last: *const Type,
        __result: *mut Type,
    ) -> __in_out_result_const_Type_ptr_Type_ptr {
        __copy_trivial_impl_const_Type_Type(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_const_Block_ptr_82e3(
        self,
        __first: *mut *const Block,
        __last: *mut *const Block,
        __result: *mut *const Block,
    ) -> __Cr___in_out_result_Block_ptr_ptr_Block_ptr_ptr_6edb2 {
        __copy_trivial_impl_const_Block_ptr_const_Block_ptr(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_const_Interval_Interval_0(
        self,
        __first: *const Interval,
        __last: *const Interval,
        __result: *mut Interval,
    ) -> __in_out_result_const_Interval_ptr_Interval_ptr {
        __copy_trivial_impl_const_Interval_Interval(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_14cc(
        self,
        __first: *const ModuleTypeIndex,
        __last: *const ModuleTypeIndex,
        __result: *mut ModuleTypeIndex,
    ) -> __in_out_result_f29c {
        __copy_trivial_impl_08bd(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_const_ValueKind_ValueKind_0(
        self,
        __first: *const ValueKind,
        __last: *const ValueKind,
        __result: *mut ValueKind,
    ) -> __in_out_result_899c {
        __copy_trivial_impl_const_ValueKind_ValueKind(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_const_ValueType_ValueType_0(
        self,
        __first: *const ValueType,
        __last: *const ValueType,
        __result: *mut ValueType,
    ) -> __in_out_result_3610 {
        __copy_trivial_impl_const_ValueType_ValueType(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_const_WasmExport_WasmExport_0(
        self,
        __first: *const WasmExport,
        __last: *const WasmExport,
        __result: *mut WasmExport,
    ) -> __in_out_result_09f4 {
        __copy_trivial_impl_const_WasmExport_WasmExport(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_BasePage_ptr_BasePage_ptr_0(
        self,
        __first: *mut *mut BasePage,
        __last: *mut *mut BasePage,
        __result: *mut *mut BasePage,
    ) -> __in_out_result_BasePage_ptr_ptr_b9d9 {
        __copy_trivial_impl_BasePage_ptr_BasePage_ptr(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_i32_i32_0(
        self,
        __first: *mut i32,
        __last: *mut i32,
        __result: *mut i32,
    ) -> __in_out_result_i32_ptr_i32_ptr {
        __copy_trivial_impl_i32_i32(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_7161(
        self,
        __first: *mut variant_HistogramUpdate_4b84,
        __last: *mut variant_HistogramUpdate_4b84,
        __result: *mut variant_HistogramUpdate_4b84,
    ) -> __in_out_result_644b {
        __copy_trivial_impl_88b3(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_u8_u8_0(
        self,
        __first: *mut u8,
        __last: *mut u8,
        __result: *mut u8,
    ) -> __in_out_result_u8_ptr_u8_ptr {
        __copy_trivial_impl_u8_u8(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_usize_ptr_usize_ptr_0(
        self,
        __first: *mut *mut usize,
        __last: *mut *mut usize,
        __result: *mut *mut usize,
    ) -> __in_out_result_usize_ptr_ptr_usize_ptr_ptr {
        __copy_trivial_impl_usize_ptr_usize_ptr(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_usize_usize_0(
        self,
        __first: *mut usize,
        __last: *mut usize,
        __result: *mut usize,
    ) -> __in_out_result_usize_ptr_usize_ptr {
        __copy_trivial_impl_usize_usize(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_0bca(
        self,
        __first: *mut CpuProfileDeoptFrame,
        __last: *mut CpuProfileDeoptFrame,
        __result: *mut CpuProfileDeoptFrame,
    ) -> __in_out_result_f830 {
        __copy_trivial_impl_76a4(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_AddressRegion_AddressRegion_0(
        self,
        __first: *mut AddressRegion,
        __last: *mut AddressRegion,
        __result: *mut AddressRegion,
    ) -> __in_out_result_0c40 {
        __copy_trivial_impl_AddressRegion_AddressRegion(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_bc0c(
        self,
        __first: *mut ContinuationRecord,
        __last: *mut ContinuationRecord,
        __result: *mut ContinuationRecord,
    ) -> __in_out_result_f707 {
        __copy_trivial_impl_2ad7(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_Flag_Flag_0(
        self,
        __first: *mut Flag,
        __last: *mut Flag,
        __result: *mut Flag,
    ) -> __in_out_result_Flag_ptr_Flag_ptr {
        __copy_trivial_impl_Flag_Flag(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_54b3(
        self,
        __first: *mut MachineRepresentation,
        __last: *mut MachineRepresentation,
        __result: *mut MachineRepresentation,
    ) -> __in_out_result_f99d {
        __copy_trivial_impl_e7bd(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_4686(
        self,
        __first: *const *mut MutablePage,
        __last: *const *mut MutablePage,
        __result: *mut *mut MutablePage,
    ) -> __in_out_result_dcc9 {
        __copy_trivial_impl_4add(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_0881(
        self,
        __first: *const *mut ReadOnlyPage,
        __last: *const *mut ReadOnlyPage,
        __result: *mut *mut ReadOnlyPage,
    ) -> __in_out_result_1e5b {
        __copy_trivial_impl_016c(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_Tagged_Context_Tagged_Context_0(
        self,
        __first: *mut Tagged_Context,
        __last: *mut Tagged_Context,
        __result: *mut Tagged_Context,
    ) -> __in_out_result_e258 {
        __copy_trivial_impl_Tagged_Context_Tagged_Context(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_8308(
        self,
        __first: *mut Tagged_HeapObject,
        __last: *mut Tagged_HeapObject,
        __result: *mut Tagged_HeapObject,
    ) -> __in_out_result_1bf5 {
        __copy_trivial_impl_e00c(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_d42c(
        self,
        __first: *mut Tagged_NativeContext,
        __last: *mut Tagged_NativeContext,
        __result: *mut Tagged_NativeContext,
    ) -> __in_out_result_c403 {
        __copy_trivial_impl_6a38(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_b7b6(
        self,
        __first: *mut *mut InstructionScheduler_ScheduleGraphNode,
        __last: *mut *mut InstructionScheduler_ScheduleGraphNode,
        __result: *mut *mut InstructionScheduler_ScheduleGraphNode,
    ) -> __in_out_result_6091 {
        __copy_trivial_impl_7f26(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_MoveOperands_ptr_5f0d(
        self,
        __first: *mut *mut MoveOperands,
        __last: *mut *mut MoveOperands,
        __result: *mut *mut MoveOperands,
    ) -> __in_out_result_542a {
        __copy_trivial_impl_MoveOperands_ptr_059b(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn __Cr_call_Node_ptr_Node_ptr_0_Node_ptr_ptr_Node_ptr_ptr_Node_ptr_ptr_const_11_85f1d(
        self,
        __first: *mut *mut Node,
        __last: *mut *mut Node,
        __result: *mut *mut Node,
    ) -> __Cr___in_out_result_Node_ptr_ptr_Node_ptr_ptr_50646 {
        __Cr___copy_trivial_impl_Node_ptr_Node_ptr_Node_ptr_ptr_Node_ptr_ptr_Node_ptr_ptr_58_f81d7(
            __first, __last, __result,
        )
    }

    #[inline]
    pub unsafe fn __Cr_call_const_Node_ptr_Node_ptr_0_Node_ptr_ptr_Node_ptr_ptr_Node_ptr_ptr_const_11_4eb9f(
        self,
        __first: *const *mut Node,
        __last: *const *mut Node,
        __result: *mut *mut Node,
    ) -> __in_out_result_const_Node_ptr_ptr_Node_ptr_ptr {
        __copy_trivial_impl_const_Node_ptr_Node_ptr(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_ObjectData_ptr_ObjectData_ptr_0(
        self,
        __first: *mut *mut ObjectData,
        __last: *mut *mut ObjectData,
        __result: *mut *mut ObjectData,
    ) -> __in_out_result_e3ab {
        __copy_trivial_impl_ObjectData_ptr_ObjectData_ptr(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_UseInterval_UseInterval_0(
        self,
        __first: *mut UseInterval,
        __last: *mut UseInterval,
        __result: *mut UseInterval,
    ) -> __in_out_result_UseInterval_ptr_UseInterval_ptr {
        __copy_trivial_impl_UseInterval_UseInterval(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_UsePosition_ptr_1ed8(
        self,
        __first: *mut *mut UsePosition,
        __last: *mut *mut UsePosition,
        __result: *mut *mut UsePosition,
    ) -> __in_out_result_d0de {
        __copy_trivial_impl_UsePosition_ptr_UsePosition_ptr(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_Block_ptr_Block_ptr_0(
        self,
        __first: *mut *mut Block,
        __last: *mut *mut Block,
        __result: *mut *mut Block,
    ) -> __Cr___in_out_result_Block_ptr_ptr_Block_ptr_ptr_41114 {
        __copy_trivial_impl_Block_ptr_Block_ptr(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_OpIndex_OpIndex_0(
        self,
        __first: *mut OpIndex,
        __last: *mut OpIndex,
        __result: *mut OpIndex,
    ) -> __in_out_result_OpIndex_ptr_OpIndex_ptr {
        __copy_trivial_impl_OpIndex_OpIndex(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_ShuffleWindow_ShuffleWindow_0(
        self,
        __first: *mut WasmShuffleAnalyzer_ShuffleWindow,
        __last: *mut WasmShuffleAnalyzer_ShuffleWindow,
        __result: *mut WasmShuffleAnalyzer_ShuffleWindow,
    ) -> __in_out_result_62d3 {
        __copy_trivial_impl_ShuffleWindow_ShuffleWindow(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_BasicBlock_ptr_BasicBlock_ptr_0(
        self,
        __first: *mut *mut BasicBlock,
        __last: *mut *mut BasicBlock,
        __result: *mut *mut BasicBlock,
    ) -> __in_out_result_bbb5 {
        __copy_trivial_impl_BasicBlock_ptr_BasicBlock_ptr(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_4cbe(
        self,
        __first: *const *mut BasicBlock,
        __last: *const *mut BasicBlock,
        __result: *mut *mut BasicBlock,
    ) -> __in_out_result_0651 {
        __copy_trivial_impl_ff6a(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn __Cr_call_Node_ptr_Node_ptr_0_Node_ptr_ptr_Node_ptr_ptr_Node_ptr_ptr_const_11_9cd93(
        self,
        __first: *mut *mut crate::src::maglev::maglev_ir::Node,
        __last: *mut *mut crate::src::maglev::maglev_ir::Node,
        __result: *mut *mut crate::src::maglev::maglev_ir::Node,
    ) -> __Cr___in_out_result_Node_ptr_ptr_Node_ptr_ptr_49485 {
        __Cr___copy_trivial_impl_Node_ptr_Node_ptr_Node_ptr_ptr_Node_ptr_ptr_Node_ptr_ptr_58_b2251(
            __first, __last, __result,
        )
    }

    #[inline]
    pub unsafe fn call_9e2a(
        self,
        __first: *const *mut SubgraphBase_3fd1_Variable,
        __last: *const *mut SubgraphBase_3fd1_Variable,
        __result: *mut *mut SubgraphBase_3fd1_Variable,
    ) -> __in_out_result_8d39 {
        __copy_trivial_impl_const_Variable_ptr_Variable_ptr(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_CallTarget_CallTarget_0(
        self,
        __first: *mut CallTarget,
        __last: *mut CallTarget,
        __result: *mut CallTarget,
    ) -> __in_out_result_CallTarget_ptr_CallTarget_ptr {
        __copy_trivial_impl_CallTarget_CallTarget(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_LiftoffVarState_a640(
        self,
        __first: *mut LiftoffVarState,
        __last: *mut LiftoffVarState,
        __result: *mut LiftoffVarState,
    ) -> __in_out_result_654a {
        __copy_trivial_impl_LiftoffVarState_LiftoffVarState(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_WasmCode_ptr_WasmCode_ptr_0(
        self,
        __first: *mut *mut WasmCode,
        __last: *mut *mut WasmCode,
        __result: *mut *mut WasmCode,
    ) -> __in_out_result_WasmCode_ptr_ptr_36d3 {
        __copy_trivial_impl_WasmCode_ptr_WasmCode_ptr(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_fb78(
        self,
        __first: *mut WasmCompilationUnit,
        __last: *mut WasmCompilationUnit,
        __result: *mut WasmCompilationUnit,
    ) -> __in_out_result_4fb4 {
        __copy_trivial_impl_92b1(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_const_fn_fn_0(
        self,
        __first: *const Option<unsafe fn(*mut Isolate)>,
        __last: *const Option<unsafe fn(*mut Isolate)>,
        __result: *mut Option<unsafe fn(*mut Isolate)>,
    ) -> __in_out_result_const_fn_ptr_fn_ptr {
        __copy_trivial_impl_const_fn_fn(__first, __last, __result)
    }
}

#[inline]
pub unsafe fn __copy_const_i8_ptr_const_i8_ptr_i8_ptr(
    __first: *const i8,
    __last: *const i8,
    __result: *mut i8,
) -> __in_out_result_const_i8_ptr_i8_ptr {
    __copy_move_unwrap_iters___copy_impl_62df(__first, __last, __result)
}

#[inline]
pub unsafe fn __copy_const_i8_ptr_ptr_4818(
    __first: *const *const i8,
    __last: *const *const i8,
    __result: *mut *const i8,
) -> __in_out_result_const_i8_ptr_ptr_i8_ptr_ptr {
    __copy_move_unwrap_iters___copy_impl_9dee(__first, __last, __result)
}

#[inline]
pub unsafe fn __copy_const_u16_ptr_ebd1(
    __first: *const u16,
    __last: *const u16,
    __result: *mut u16,
) -> __Cr___in_out_result_const_u16_ptr_u16_ptr_6c530 {
    __copy_move_unwrap_iters___copy_impl_c0ae(__first, __last, __result)
}

#[inline]
pub unsafe fn __copy_const_f64_ptr_bb51(
    __first: *const f64,
    __last: *const f64,
    __result: *mut f64,
) -> __in_out_result_const_f64_ptr_f64_ptr {
    __copy_move_unwrap_iters___copy_impl_23a1(__first, __last, __result)
}

#[inline]
pub unsafe fn __copy_const_f32_ptr_bb68(
    __first: *const f32,
    __last: *const f32,
    __result: *mut f32,
) -> __in_out_result_const_f32_ptr_f32_ptr {
    __copy_move_unwrap_iters___copy_impl_8125(__first, __last, __result)
}

#[inline]
pub unsafe fn __copy_const_i32_ptr_f309(
    __first: *const i32,
    __last: *const i32,
    __result: *mut i32,
) -> __in_out_result_const_i32_ptr_i32_ptr {
    __copy_move_unwrap_iters___copy_impl_80a9(__first, __last, __result)
}

#[inline]
pub unsafe fn __copy_43e5(
    __first: *const csub_match,
    __last: *const csub_match,
    __result: *mut csub_match,
) -> __in_out_result_6390 {
    __copy_move_unwrap_iters___copy_impl_a874(__first, __last, __result)
}

#[inline]
pub unsafe fn __copy_b4a7(
    __first: *const pair_i32_i32,
    __last: *const pair_i32_i32,
    __result: *mut pair_i32_i32,
) -> __in_out_result_d2dd {
    __copy_move_unwrap_iters___copy_impl_5d3e(__first, __last, __result)
}

#[inline]
pub unsafe fn __copy_57a2(
    __first: *const pair_usize_const_i8_ptr,
    __last: *const pair_usize_const_i8_ptr,
    __result: *mut pair_usize_const_i8_ptr,
) -> __in_out_result_2b4f {
    __copy_move_unwrap_iters___copy_impl_96e4(__first, __last, __result)
}

#[inline]
pub unsafe fn __copy_const_string_ptr_5f27(
    __first: *const string,
    __last: *const string,
    __result: *mut string,
) -> __in_out_result_const_string_ptr_string_ptr {
    __copy_move_unwrap_iters___copy_impl_7c0b(__first, __last, __result)
}

#[inline]
pub unsafe fn __copy_6de6(
    __first: *const vector_u8,
    __last: *const vector_u8,
    __result: *mut vector_u8,
) -> __in_out_result_67ed {
    __copy_move_unwrap_iters___copy_impl_6055(__first, __last, __result)
}

#[inline]
pub unsafe fn __copy_const_u8_ptr_edfe(
    __first: *const u8,
    __last: *const u8,
    __result: __wrap_iter_u8_ptr,
) -> __in_out_result_const_u8_ptr___wrap_iter_u8_ptr {
    __copy_move_unwrap_iters___copy_impl_1770(__first, __last, __result)
}

#[inline]
pub unsafe fn __copy_const_u8_ptr_const_u8_ptr_u8_ptr(
    __first: *const u8,
    __last: *const u8,
    __result: *mut u8,
) -> __in_out_result_const_u8_ptr_u8_ptr {
    __copy_move_unwrap_iters___copy_impl_c7f7(__first, __last, __result)
}

#[inline]
pub unsafe fn __copy_const_u8_ptr_ba6c(
    __first: *const u8,
    __last: *const u8,
    __result: *mut u16,
) -> __in_out_result_const_u8_ptr_u16_ptr {
    __copy_move_unwrap_iters___copy_impl_4730(__first, __last, __result)
}

#[inline]
pub unsafe fn __copy_const_u32_ptr_f6dd(
    __first: *const u32,
    __last: *const u32,
    __result: *mut u32,
) -> __in_out_result_const_u32_ptr_u32_ptr {
    __copy_move_unwrap_iters___copy_impl_90e1(__first, __last, __result)
}

#[inline]
pub unsafe fn __copy_const_usize_ptr_0ba6(
    __first: *const usize,
    __last: *const usize,
    __result: *mut usize,
) -> __in_out_result_const_usize_ptr_usize_ptr {
    __copy_move_unwrap_iters___copy_impl_bb38(__first, __last, __result)
}

#[inline]
pub unsafe fn __copy_const_u16_ptr_c3a0(
    __first: *const u16,
    __last: *const u16,
    __result: *mut u8,
) -> __in_out_result_const_u16_ptr_u8_ptr {
    __copy_move_unwrap_iters___copy_impl_bed8(__first, __last, __result)
}

#[inline]
pub unsafe fn __copy_const_u16_ptr_5bb5(
    __first: *const u16,
    __last: *const u16,
    __result: *mut u16,
) -> __Cr___in_out_result_const_u16_ptr_u16_ptr_2fa4a {
    __copy_move_unwrap_iters___copy_impl_56d5(__first, __last, __result)
}

#[inline]
pub unsafe fn __copy_a42f(
    __first: *const AllocationProfile_Allocation,
    __last: *const AllocationProfile_Allocation,
    __result: *mut AllocationProfile_Allocation,
) -> __in_out_result_929c {
    __copy_move_unwrap_iters___copy_impl_ccd1(__first, __last, __result)
}

#[inline]
pub unsafe fn __copy_const_Sample_ptr_1ad9(
    __first: *const AllocationProfile_Sample,
    __last: *const AllocationProfile_Sample,
    __result: *mut AllocationProfile_Sample,
) -> __in_out_result_const_Sample_ptr_Sample_ptr {
    __copy_move_unwrap_iters___copy_impl_3a58(__first, __last, __result)
}

#[inline]
pub unsafe fn __copy_a45a(
    __first: *const CpuProfileDeoptFrame,
    __last: *const CpuProfileDeoptFrame,
    __result: *mut CpuProfileDeoptFrame,
) -> __in_out_result_46bb {
    __copy_move_unwrap_iters___copy_impl_04aa(__first, __last, __result)
}

#[inline]
pub unsafe fn __copy_fbdf(
    __first: *const Isolate_UseCounterFeature,
    __last: *const Isolate_UseCounterFeature,
    __result: *mut Isolate_UseCounterFeature,
) -> __in_out_result_fcc5 {
    __copy_move_unwrap_iters___copy_impl_b0c5(__first, __last, __result)
}

#[inline]
pub unsafe fn __copy_508c(
    __first: *const DiscriminatedUnion_f0d8,
    __last: *const DiscriminatedUnion_f0d8,
    __result: *mut DiscriminatedUnion_f0d8,
) -> __in_out_result_7cd5 {
    __copy_move_unwrap_iters___copy_impl_d14a(__first, __last, __result)
}

#[inline]
pub unsafe fn __copy_1205(
    __first: *const CodeEntryAndPosition,
    __last: *const CodeEntryAndPosition,
    __result: *mut CodeEntryAndPosition,
) -> __in_out_result_8b59 {
    __copy_move_unwrap_iters___copy_impl_f5f5(__first, __last, __result)
}

#[inline]
pub unsafe fn __copy_5f7f(
    __first: *const CoverageBlock,
    __last: *const CoverageBlock,
    __result: *mut CoverageBlock,
) -> __in_out_result_e004 {
    __copy_move_unwrap_iters___copy_impl_e6ad(__first, __last, __result)
}

#[inline]
pub unsafe fn __copy_f0c6(
    __first: *const DirectHandleUnchecked_JSMessageObject,
    __last: *const DirectHandleUnchecked_JSMessageObject,
    __result: *mut DirectHandleUnchecked_JSMessageObject,
) -> __in_out_result_cc7f {
    __copy_move_unwrap_iters___copy_impl_33a2(__first, __last, __result)
}

#[inline]
pub unsafe fn __copy_eb37(
    __first: *const DirectHandleUnchecked_SourceTextModule,
    __last: *const DirectHandleUnchecked_SourceTextModule,
    __result: *mut DirectHandleUnchecked_SourceTextModule,
) -> __in_out_result_76ca {
    __copy_move_unwrap_iters___copy_impl_905d(__first, __last, __result)
}

#[inline]
pub unsafe fn __copy_d62d(
    __first: *const LocalUnchecked_Message,
    __last: *const LocalUnchecked_Message,
    __result: *mut LocalUnchecked_Message,
) -> __in_out_result_dfde {
    __copy_move_unwrap_iters___copy_impl_182e(__first, __last, __result)
}

#[inline]
pub unsafe fn __copy_dc58(
    __first: *const LocalUnchecked_Module,
    __last: *const LocalUnchecked_Module,
    __result: *mut LocalUnchecked_Module,
) -> __in_out_result_9387 {
    __copy_move_unwrap_iters___copy_impl_2b8c(__first, __last, __result)
}

#[inline]
pub unsafe fn __copy_0a73(
    __first: *const MachineRepresentation,
    __last: *const MachineRepresentation,
    __result: *mut MachineRepresentation,
) -> __in_out_result_bc5e {
    __copy_move_unwrap_iters___copy_impl_f60f(__first, __last, __result)
}

#[inline]
pub unsafe fn __copy_a1de(
    __first: *const MachineType,
    __last: *const MachineType,
    __result: *mut MachineType,
) -> __in_out_result_8b7a {
    __copy_move_unwrap_iters___copy_impl_5e8b(__first, __last, __result)
}

#[inline]
pub unsafe fn __copy_96a4(
    __first: *const PinnedObjectEntry,
    __last: *const PinnedObjectEntry,
    __result: *mut PinnedObjectEntry,
) -> __in_out_result_4858 {
    __copy_move_unwrap_iters___copy_impl_e179(__first, __last, __result)
}

#[inline]
pub unsafe fn __copy_1d0d(
    __first: *const SerializeEmbedderFieldsCallback,
    __last: *const SerializeEmbedderFieldsCallback,
    __result: *mut SerializeEmbedderFieldsCallback,
) -> __in_out_result_96db {
    __copy_move_unwrap_iters___copy_impl_c06b(__first, __last, __result)
}

#[inline]
pub unsafe fn __copy_329e(
    __first: *const Tagged_Context,
    __last: *const Tagged_Context,
    __result: *mut Tagged_Context,
) -> __in_out_result_2899 {
    __copy_move_unwrap_iters___copy_impl_7f75(__first, __last, __result)
}

#[inline]
pub unsafe fn __copy_32d1(
    __first: *const CaseInfo,
    __last: *const CaseInfo,
    __result: *mut CaseInfo,
) -> __in_out_result_const_CaseInfo_ptr_CaseInfo_ptr {
    __copy_move_unwrap_iters___copy_impl_cc1a(__first, __last, __result)
}

#[inline]
pub unsafe fn __copy_const_Type_ptr_949a(
    __first: *const Type,
    __last: *const Type,
    __result: *mut Type,
) -> __in_out_result_const_Type_ptr_Type_ptr {
    __copy_move_unwrap_iters___copy_impl_5fb2(__first, __last, __result)
}

#[inline]
pub unsafe fn __copy_Block_ptr_ptr_0c0c(
    __first: *mut *const Block,
    __last: *mut *const Block,
    __result: *mut *const Block,
) -> __Cr___in_out_result_Block_ptr_ptr_Block_ptr_ptr_6edb2 {
    __copy_move_unwrap_iters___copy_impl_0fd6(__first, __last, __result)
}

#[inline]
pub unsafe fn __copy_f9b3(
    __first: *const Interval,
    __last: *const Interval,
    __result: *mut Interval,
) -> __in_out_result_const_Interval_ptr_Interval_ptr {
    __copy_move_unwrap_iters___copy_impl_e7f0(__first, __last, __result)
}

#[inline]
pub unsafe fn __copy_2a29(
    __first: *const ModuleTypeIndex,
    __last: *const ModuleTypeIndex,
    __result: *mut ModuleTypeIndex,
) -> __in_out_result_f29c {
    __copy_move_unwrap_iters___copy_impl_db23(__first, __last, __result)
}

#[inline]
pub unsafe fn __copy_ee52(
    __first: *const ValueKind,
    __last: *const ValueKind,
    __result: *mut ValueKind,
) -> __in_out_result_899c {
    __copy_move_unwrap_iters___copy_impl_732c(__first, __last, __result)
}

#[inline]
pub unsafe fn __copy_f617(
    __first: *const ValueType,
    __last: *const ValueType,
    __result: *mut ValueType,
) -> __in_out_result_3610 {
    __copy_move_unwrap_iters___copy_impl_516c(__first, __last, __result)
}

#[inline]
pub unsafe fn __copy_ca0b(
    __first: *const WasmExport,
    __last: *const WasmExport,
    __result: *mut WasmExport,
) -> __in_out_result_09f4 {
    __copy_move_unwrap_iters___copy_impl_4302(__first, __last, __result)
}

#[inline]
pub unsafe fn __copy_BasePage_ptr_ptr_d3ed(
    __first: *mut *mut BasePage,
    __last: *mut *mut BasePage,
    __result: *mut *mut BasePage,
) -> __in_out_result_BasePage_ptr_ptr_b9d9 {
    __copy_move_unwrap_iters___copy_impl_7a19(__first, __last, __result)
}

#[inline]
pub unsafe fn __copy_i32_ptr_i32_ptr_i32_ptr(
    __first: *mut i32,
    __last: *mut i32,
    __result: *mut i32,
) -> __in_out_result_i32_ptr_i32_ptr {
    __copy_move_unwrap_iters___copy_impl_5bcb(__first, __last, __result)
}

#[inline]
pub unsafe fn __copy_9e23(
    __first: __bit_iterator___bitset_2_128_0,
    __last: __bit_iterator___bitset_2_128_0,
    __result: __bit_iterator___bitset_2_128_0,
) -> __in_out_result_2832 {
    __copy_move_unwrap_iters___copy_impl_55db(__first, __last, __result)
}

#[inline]
pub unsafe fn __copy_c8e7(
    __first: __wrap_iter_const_i8_ptr,
    __last: __wrap_iter_const_i8_ptr,
    __result: back_insert_iterator_string,
) -> __in_out_result_f4e4 {
    __copy_move_unwrap_iters___copy_impl_02d8(__first, __last, __result)
}

#[inline]
pub unsafe fn __copy_2712(
    __first: __wrap_iter_6549,
    __last: __wrap_iter_6549,
    __result: *mut pair_span_const_u8_span_const_u8,
) -> __in_out_result_47f6 {
    __copy_move_unwrap_iters___copy_impl_15f3(__first, __last, __result)
}

#[inline]
pub unsafe fn __copy_7b88(
    __first: __wrap_iter_const_u8_ptr,
    __last: __wrap_iter_const_u8_ptr,
    __result: __wrap_iter_u8_ptr,
) -> __in_out_result_4368 {
    __copy_move_unwrap_iters___copy_impl_cb14(__first, __last, __result)
}

#[inline]
pub unsafe fn __copy_7b0a(
    __first: __wrap_iter_const_u8_ptr,
    __last: __wrap_iter_const_u8_ptr,
    __result: *mut u8,
) -> __in_out_result___wrap_iter_const_u8_ptr_u8_ptr {
    __copy_move_unwrap_iters___copy_impl_ba3a(__first, __last, __result)
}

#[inline]
pub unsafe fn __copy_4b1a(
    __first: __wrap_iter_769d,
    __last: __wrap_iter_769d,
    __result: *mut DiscriminatedUnion_f0d8,
) -> __in_out_result_4952 {
    __copy_move_unwrap_iters___copy_impl_b001(__first, __last, __result)
}

#[inline]
pub unsafe fn __copy_2e7b(
    __first: __wrap_iter_BasePage_ptr_ptr,
    __last: __wrap_iter_BasePage_ptr_ptr,
    __result: *mut *mut BasePage,
) -> __in_out_result_a516 {
    __copy_move_unwrap_iters___copy_impl_4c8b(__first, __last, __result)
}

#[inline]
pub unsafe fn __copy_dafb(
    __first: __wrap_iter_545b,
    __last: __wrap_iter_545b,
    __result: *mut variant_HistogramUpdate_4b84,
) -> __in_out_result_96be {
    __copy_move_unwrap_iters___copy_impl_1080(__first, __last, __result)
}

#[inline]
pub unsafe fn __copy_50e9(
    __first: __wrap_iter_u8_ptr,
    __last: __wrap_iter_u8_ptr,
    __result: __wrap_iter_u8_ptr,
) -> __in_out_result_a6b9 {
    __copy_move_unwrap_iters___copy_impl_e3f8(__first, __last, __result)
}

#[inline]
pub unsafe fn __copy_92fd(
    __first: __wrap_iter_u8_ptr,
    __last: __wrap_iter_u8_ptr,
    __result: *mut u8,
) -> __in_out_result___wrap_iter_u8_ptr_u8_ptr {
    __copy_move_unwrap_iters___copy_impl_4f8c(__first, __last, __result)
}

#[inline]
pub unsafe fn __copy_1257(
    __first: __wrap_iter_MemoryRange_ptr,
    __last: __wrap_iter_MemoryRange_ptr,
    __result: back_insert_iterator_vector_MemoryRange,
) -> __in_out_result_84d3 {
    __copy_move_unwrap_iters___copy_impl_6c81(__first, __last, __result)
}

#[inline]
pub unsafe fn __copy_7cff(
    __first: __wrap_iter_AddressRegion_ptr,
    __last: __wrap_iter_AddressRegion_ptr,
    __result: *mut AddressRegion,
) -> __in_out_result_4111 {
    __copy_move_unwrap_iters___copy_impl_f03f(__first, __last, __result)
}

#[inline]
pub unsafe fn __copy_3eb0(
    __first: __wrap_iter_Tagged_HeapObject_ptr,
    __last: __wrap_iter_Tagged_HeapObject_ptr,
    __result: *mut Tagged_HeapObject,
) -> __in_out_result_9906 {
    __copy_move_unwrap_iters___copy_impl_09b3(__first, __last, __result)
}

#[inline]
pub unsafe fn __copy_0578(
    __first: __wrap_iter_WasmCompilationUnit_ptr,
    __last: __wrap_iter_WasmCompilationUnit_ptr,
    __result: *mut WasmCompilationUnit,
) -> __in_out_result_f256 {
    __copy_move_unwrap_iters___copy_impl_c07e(__first, __last, __result)
}

#[inline]
pub unsafe fn __copy_c0d5(
    __first: move_iterator___wrap_iter_unique_ptr_Task_ptr,
    __last: move_iterator___wrap_iter_unique_ptr_Task_ptr,
    __result: *mut __Cr_unique_ptr_Task_abff1,
) -> __in_out_result_d2f4 {
    __copy_move_unwrap_iters___copy_impl_2162(__first, __last, __result)
}

#[inline]
pub unsafe fn __copy_c064(
    __first: move_iterator_1808,
    __last: move_iterator_1808,
    __result: *mut MemoryPool_PooledVirtualMemory,
) -> __in_out_result_9e08 {
    __copy_move_unwrap_iters___copy_impl_89db(__first, __last, __result)
}

#[inline]
pub unsafe fn __copy_5057(
    __first: move_iterator___wrap_iter_PooledPage_ptr,
    __last: move_iterator___wrap_iter_PooledPage_ptr,
    __result: *mut PooledPage,
) -> __in_out_result_0927 {
    __copy_move_unwrap_iters___copy_impl_2d9d(__first, __last, __result)
}

#[inline]
pub unsafe fn __copy_4315(
    __first: move_iterator_9eee,
    __last: move_iterator_9eee,
    __result: *mut DeserializationUnit,
) -> __in_out_result_4490 {
    __copy_move_unwrap_iters___copy_impl_3b9a(__first, __last, __result)
}

#[inline]
pub unsafe fn __copy_4ab3(
    __first: move_iterator_02cd,
    __last: move_iterator_02cd,
    __result: *mut UnpublishedWasmCode,
) -> __in_out_result_0aba {
    __copy_move_unwrap_iters___copy_impl_14d5(__first, __last, __result)
}

#[inline]
pub unsafe fn __copy_2fc2(
    __first: *mut variant_HistogramUpdate_4b84,
    __last: *mut variant_HistogramUpdate_4b84,
    __result: *mut variant_HistogramUpdate_4b84,
) -> __in_out_result_644b {
    __copy_move_unwrap_iters___copy_impl_309d(__first, __last, __result)
}

#[inline]
pub unsafe fn __copy_u8_ptr_u8_ptr_u8_ptr(
    __first: *mut u8,
    __last: *mut u8,
    __result: *mut u8,
) -> __in_out_result_u8_ptr_u8_ptr {
    __copy_move_unwrap_iters___copy_impl_a8ac(__first, __last, __result)
}

#[inline]
pub unsafe fn __copy_usize_ptr_ptr_57f6(
    __first: *mut *mut usize,
    __last: *mut *mut usize,
    __result: *mut *mut usize,
) -> __in_out_result_usize_ptr_ptr_usize_ptr_ptr {
    __copy_move_unwrap_iters___copy_impl_052a(__first, __last, __result)
}

#[inline]
pub unsafe fn __copy_usize_ptr_usize_ptr_usize_ptr(
    __first: *mut usize,
    __last: *mut usize,
    __result: *mut usize,
) -> __in_out_result_usize_ptr_usize_ptr {
    __copy_move_unwrap_iters___copy_impl_ffcd(__first, __last, __result)
}

#[inline]
pub unsafe fn __copy_efc2(
    __first: *mut CpuProfileDeoptFrame,
    __last: *mut CpuProfileDeoptFrame,
    __result: *mut CpuProfileDeoptFrame,
) -> __in_out_result_f830 {
    __copy_move_unwrap_iters___copy_impl_5a80(__first, __last, __result)
}

#[inline]
pub unsafe fn __copy_MemoryRange_ptr_09d1(
    __first: *mut MemoryRange,
    __last: *mut MemoryRange,
    __result: back_insert_iterator_vector_MemoryRange,
) -> __in_out_result_MemoryRange_ptr_b1f4 {
    __copy_move_unwrap_iters___copy_impl_963a(__first, __last, __result)
}

#[inline]
pub unsafe fn __copy_5948(
    __first: *mut AddressRegion,
    __last: *mut AddressRegion,
    __result: *mut AddressRegion,
) -> __in_out_result_0c40 {
    __copy_move_unwrap_iters___copy_impl_9cc8(__first, __last, __result)
}

#[inline]
pub unsafe fn __copy_4357(
    __first: *mut ContinuationRecord,
    __last: *mut ContinuationRecord,
    __result: *mut ContinuationRecord,
) -> __in_out_result_f707 {
    __copy_move_unwrap_iters___copy_impl_f3d6(__first, __last, __result)
}

#[inline]
pub unsafe fn __copy_Flag_ptr_Flag_ptr_Flag_ptr(
    __first: *mut Flag,
    __last: *mut Flag,
    __result: *mut Flag,
) -> __in_out_result_Flag_ptr_Flag_ptr {
    __copy_move_unwrap_iters___copy_impl_941f(__first, __last, __result)
}

#[inline]
pub unsafe fn __copy_8d8e(
    __first: *mut MachineRepresentation,
    __last: *mut MachineRepresentation,
    __result: *mut MachineRepresentation,
) -> __in_out_result_f99d {
    __copy_move_unwrap_iters___copy_impl_727c(__first, __last, __result)
}

#[inline]
pub unsafe fn __copy_60a9(
    __first: *const *mut MutablePage,
    __last: *const *mut MutablePage,
    __result: *mut *mut MutablePage,
) -> __in_out_result_dcc9 {
    __copy_move_unwrap_iters___copy_impl_69c6(__first, __last, __result)
}

#[inline]
pub unsafe fn __copy_ee20(
    __first: *const *mut ReadOnlyPage,
    __last: *const *mut ReadOnlyPage,
    __result: *mut *mut ReadOnlyPage,
) -> __in_out_result_1e5b {
    __copy_move_unwrap_iters___copy_impl_4934(__first, __last, __result)
}

#[inline]
pub unsafe fn __copy_3be9(
    __first: *mut Tagged_Context,
    __last: *mut Tagged_Context,
    __result: *mut Tagged_Context,
) -> __in_out_result_e258 {
    __copy_move_unwrap_iters___copy_impl_f57a(__first, __last, __result)
}

#[inline]
pub unsafe fn __copy_6e48(
    __first: *mut Tagged_HeapObject,
    __last: *mut Tagged_HeapObject,
    __result: *mut Tagged_HeapObject,
) -> __in_out_result_1bf5 {
    __copy_move_unwrap_iters___copy_impl_53d1(__first, __last, __result)
}

#[inline]
pub unsafe fn __copy_7b32(
    __first: *mut Tagged_NativeContext,
    __last: *mut Tagged_NativeContext,
    __result: *mut Tagged_NativeContext,
) -> __in_out_result_c403 {
    __copy_move_unwrap_iters___copy_impl_bc1c(__first, __last, __result)
}

#[inline]
pub unsafe fn __copy_5ea9(
    __first: *mut *mut InstructionScheduler_ScheduleGraphNode,
    __last: *mut *mut InstructionScheduler_ScheduleGraphNode,
    __result: *mut *mut InstructionScheduler_ScheduleGraphNode,
) -> __in_out_result_6091 {
    __copy_move_unwrap_iters___copy_impl_d13b(__first, __last, __result)
}

#[inline]
pub unsafe fn __copy_e9a9(
    __first: *mut *mut MoveOperands,
    __last: *mut *mut MoveOperands,
    __result: *mut *mut MoveOperands,
) -> __in_out_result_542a {
    __copy_move_unwrap_iters___copy_impl_7c24(__first, __last, __result)
}

#[inline]
pub unsafe fn __copy_Node_ptr_ptr_4d57(
    __first: *mut *mut Node,
    __last: *mut *mut Node,
    __result: *mut *mut Node,
) -> __Cr___in_out_result_Node_ptr_ptr_Node_ptr_ptr_50646 {
    __copy_move_unwrap_iters___copy_impl_8926(__first, __last, __result)
}

#[inline]
pub unsafe fn __copy_ad20(
    __first: *const *mut Node,
    __last: *const *mut Node,
    __result: *mut *mut Node,
) -> __in_out_result_const_Node_ptr_ptr_Node_ptr_ptr {
    __copy_move_unwrap_iters___copy_impl_4421(__first, __last, __result)
}

#[inline]
pub unsafe fn __copy_5122(
    __first: *mut *mut ObjectData,
    __last: *mut *mut ObjectData,
    __result: *mut *mut ObjectData,
) -> __in_out_result_e3ab {
    __copy_move_unwrap_iters___copy_impl_9e3e(__first, __last, __result)
}

#[inline]
pub unsafe fn __copy_UseInterval_ptr_b563(
    __first: *mut UseInterval,
    __last: *mut UseInterval,
    __result: *mut UseInterval,
) -> __in_out_result_UseInterval_ptr_UseInterval_ptr {
    __copy_move_unwrap_iters___copy_impl_fe77(__first, __last, __result)
}

#[inline]
pub unsafe fn __copy_81df(
    __first: *mut *mut UsePosition,
    __last: *mut *mut UsePosition,
    __result: *mut *mut UsePosition,
) -> __in_out_result_d0de {
    __copy_move_unwrap_iters___copy_impl_7cf1(__first, __last, __result)
}

#[inline]
pub unsafe fn __copy_Block_ptr_ptr_33ec(
    __first: *mut *mut Block,
    __last: *mut *mut Block,
    __result: *mut *mut Block,
) -> __Cr___in_out_result_Block_ptr_ptr_Block_ptr_ptr_41114 {
    __copy_move_unwrap_iters___copy_impl_181e(__first, __last, __result)
}

#[inline]
pub unsafe fn __copy_OpIndex_ptr_7932(
    __first: *mut OpIndex,
    __last: *mut OpIndex,
    __result: *mut OpIndex,
) -> __in_out_result_OpIndex_ptr_OpIndex_ptr {
    __copy_move_unwrap_iters___copy_impl_fbbf(__first, __last, __result)
}

#[inline]
pub unsafe fn __copy_V_Object_ptr_020b(
    __first: *mut V_Object,
    __last: *mut V_Object,
    __result: *mut OpIndex,
) -> __in_out_result_V_Object_ptr_OpIndex_ptr {
    __copy_move_unwrap_iters___copy_impl_bd15(__first, __last, __result)
}

#[inline]
pub unsafe fn __copy_12eb(
    __first: *mut WasmShuffleAnalyzer_ShuffleWindow,
    __last: *mut WasmShuffleAnalyzer_ShuffleWindow,
    __result: *mut WasmShuffleAnalyzer_ShuffleWindow,
) -> __in_out_result_62d3 {
    __copy_move_unwrap_iters___copy_impl_f9a9(__first, __last, __result)
}

#[inline]
pub unsafe fn __copy_f873(
    __first: *mut *mut BasicBlock,
    __last: *mut *mut BasicBlock,
    __result: *mut *mut BasicBlock,
) -> __in_out_result_bbb5 {
    __copy_move_unwrap_iters___copy_impl_9890(__first, __last, __result)
}

#[inline]
pub unsafe fn __copy_d78e(
    __first: *const *mut BasicBlock,
    __last: *const *mut BasicBlock,
    __result: *mut *mut BasicBlock,
) -> __in_out_result_0651 {
    __copy_move_unwrap_iters___copy_impl_b18f(__first, __last, __result)
}

#[inline]
pub unsafe fn __copy_Node_ptr_ptr_7f46(
    __first: *mut *mut crate::src::maglev::maglev_ir::Node,
    __last: *mut *mut crate::src::maglev::maglev_ir::Node,
    __result: *mut *mut crate::src::maglev::maglev_ir::Node,
) -> __Cr___in_out_result_Node_ptr_ptr_Node_ptr_ptr_49485 {
    __copy_move_unwrap_iters___copy_impl_b322(__first, __last, __result)
}

#[inline]
pub unsafe fn __copy_e047(
    __first: *const *mut SubgraphBase_3fd1_Variable,
    __last: *const *mut SubgraphBase_3fd1_Variable,
    __result: *mut *mut SubgraphBase_3fd1_Variable,
) -> __in_out_result_8d39 {
    __copy_move_unwrap_iters___copy_impl_e5d0(__first, __last, __result)
}

#[inline]
pub unsafe fn __copy_CallTarget_ptr_387f(
    __first: *mut CallTarget,
    __last: *mut CallTarget,
    __result: *mut CallTarget,
) -> __in_out_result_CallTarget_ptr_CallTarget_ptr {
    __copy_move_unwrap_iters___copy_impl_7483(__first, __last, __result)
}

#[inline]
pub unsafe fn __copy_428c(
    __first: *mut LiftoffVarState,
    __last: *mut LiftoffVarState,
    __result: *mut LiftoffVarState,
) -> __in_out_result_654a {
    __copy_move_unwrap_iters___copy_impl_74af(__first, __last, __result)
}

#[inline]
pub unsafe fn __copy_WasmCode_ptr_ptr_659b(
    __first: *mut *mut WasmCode,
    __last: *mut *mut WasmCode,
    __result: *mut *mut WasmCode,
) -> __in_out_result_WasmCode_ptr_ptr_36d3 {
    __copy_move_unwrap_iters___copy_impl_fcbd(__first, __last, __result)
}

#[inline]
pub unsafe fn __copy_dbd2(
    __first: *mut WasmCompilationUnit,
    __last: *mut WasmCompilationUnit,
    __result: *mut WasmCompilationUnit,
) -> __in_out_result_4fb4 {
    __copy_move_unwrap_iters___copy_impl_855b(__first, __last, __result)
}

#[inline]
pub unsafe fn __copy_const_fn_ptr_const_fn_ptr_fn_ptr(
    __first: *const Option<unsafe fn(*mut Isolate)>,
    __last: *const Option<unsafe fn(*mut Isolate)>,
    __result: *mut Option<unsafe fn(*mut Isolate)>,
) -> __in_out_result_const_fn_ptr_fn_ptr {
    __copy_move_unwrap_iters___copy_impl_4964(__first, __last, __result)
}

#[inline]
pub unsafe fn copy_const_i8_ptr_i8_ptr(__first: *const i8, __last: *const i8, __result: *mut i8) -> *mut i8 {
    __copy_const_i8_ptr_const_i8_ptr_i8_ptr(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn copy_const_i8_ptr_ptr_i8_ptr_ptr(
    __first: *const *const i8,
    __last: *const *const i8,
    __result: *mut *const i8,
) -> *mut *const i8 {
    __copy_const_i8_ptr_ptr_4818(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn __Cr_copy_const_u16_ptr_u16_ptr_u16_ptr_u16_ptr_u16_ptr_128_fb422(
    __first: *const u16,
    __last: *const u16,
    __result: *mut u16,
) -> *mut u16 {
    __copy_const_u16_ptr_ebd1(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn copy_const_f64_ptr_f64_ptr(__first: *const f64, __last: *const f64, __result: *mut f64) -> *mut f64 {
    __copy_const_f64_ptr_bb51(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn copy_const_f32_ptr_f32_ptr(__first: *const f32, __last: *const f32, __result: *mut f32) -> *mut f32 {
    __copy_const_f32_ptr_bb68(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn copy_const_i32_ptr_i32_ptr(__first: *const i32, __last: *const i32, __result: *mut i32) -> *mut i32 {
    __copy_const_i32_ptr_f309(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn copy_const_u8_ptr___wrap_iter_u8_ptr(
    __first: *const u8,
    __last: *const u8,
    __result: __wrap_iter_u8_ptr,
) -> __wrap_iter_u8_ptr {
    __copy_const_u8_ptr_edfe(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn copy_const_u8_ptr_u8_ptr(__first: *const u8, __last: *const u8, __result: *mut u8) -> *mut u8 {
    __copy_const_u8_ptr_const_u8_ptr_u8_ptr(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn copy_const_u32_ptr_u32_ptr(__first: *const u32, __last: *const u32, __result: *mut u32) -> *mut u32 {
    __copy_const_u32_ptr_f6dd(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn copy_const_usize_ptr_usize_ptr(
    __first: *const usize,
    __last: *const usize,
    __result: *mut usize,
) -> *mut usize {
    __copy_const_usize_ptr_0ba6(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn __Cr_copy_const_u16_ptr_u16_ptr_u16_ptr_u16_ptr_u16_ptr_128_f0ef3(
    __first: *const u16,
    __last: *const u16,
    __result: *mut u16,
) -> *mut u16 {
    __copy_const_u16_ptr_5bb5(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn copy_5f9e(
    __first: *const AllocationProfile_Allocation,
    __last: *const AllocationProfile_Allocation,
    __result: *mut AllocationProfile_Allocation,
) -> *mut AllocationProfile_Allocation {
    __copy_a42f(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn copy_const_Sample_ptr_Sample_ptr(
    __first: *const AllocationProfile_Sample,
    __last: *const AllocationProfile_Sample,
    __result: *mut AllocationProfile_Sample,
) -> *mut AllocationProfile_Sample {
    __copy_const_Sample_ptr_1ad9(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn copy_4f9f(
    __first: *const CpuProfileDeoptFrame,
    __last: *const CpuProfileDeoptFrame,
    __result: *mut CpuProfileDeoptFrame,
) -> *mut CpuProfileDeoptFrame {
    __copy_a45a(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn copy_8dd6(
    __first: *const Isolate_UseCounterFeature,
    __last: *const Isolate_UseCounterFeature,
    __result: *mut Isolate_UseCounterFeature,
) -> *mut Isolate_UseCounterFeature {
    __copy_fbdf(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn copy_70de(
    __first: *const DiscriminatedUnion_f0d8,
    __last: *const DiscriminatedUnion_f0d8,
    __result: *mut DiscriminatedUnion_f0d8,
) -> *mut DiscriminatedUnion_f0d8 {
    __copy_508c(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn copy_73fa(
    __first: *const CodeEntryAndPosition,
    __last: *const CodeEntryAndPosition,
    __result: *mut CodeEntryAndPosition,
) -> *mut CodeEntryAndPosition {
    __copy_1205(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn copy_15f6(
    __first: *const CoverageBlock,
    __last: *const CoverageBlock,
    __result: *mut CoverageBlock,
) -> *mut CoverageBlock {
    __copy_5f7f(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn copy_424c(
    __first: *const DirectHandleUnchecked_JSMessageObject,
    __last: *const DirectHandleUnchecked_JSMessageObject,
    __result: *mut DirectHandleUnchecked_JSMessageObject,
) -> *mut DirectHandleUnchecked_JSMessageObject {
    __copy_f0c6(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn copy_d227(
    __first: *const DirectHandleUnchecked_SourceTextModule,
    __last: *const DirectHandleUnchecked_SourceTextModule,
    __result: *mut DirectHandleUnchecked_SourceTextModule,
) -> *mut DirectHandleUnchecked_SourceTextModule {
    __copy_eb37(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn copy_a332(
    __first: *const LocalUnchecked_Message,
    __last: *const LocalUnchecked_Message,
    __result: *mut LocalUnchecked_Message,
) -> *mut LocalUnchecked_Message {
    __copy_d62d(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn copy_8829(
    __first: *const LocalUnchecked_Module,
    __last: *const LocalUnchecked_Module,
    __result: *mut LocalUnchecked_Module,
) -> *mut LocalUnchecked_Module {
    __copy_dc58(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn copy_dfdc(
    __first: *const MachineRepresentation,
    __last: *const MachineRepresentation,
    __result: *mut MachineRepresentation,
) -> *mut MachineRepresentation {
    __copy_0a73(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn copy_f6dd(
    __first: *const MachineType,
    __last: *const MachineType,
    __result: *mut MachineType,
) -> *mut MachineType {
    __copy_a1de(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn copy_6b8a(
    __first: *const PinnedObjectEntry,
    __last: *const PinnedObjectEntry,
    __result: *mut PinnedObjectEntry,
) -> *mut PinnedObjectEntry {
    __copy_96a4(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn copy_c77b(
    __first: *const SerializeEmbedderFieldsCallback,
    __last: *const SerializeEmbedderFieldsCallback,
    __result: *mut SerializeEmbedderFieldsCallback,
) -> *mut SerializeEmbedderFieldsCallback {
    __copy_1d0d(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn copy_5e0c(
    __first: *const Tagged_Context,
    __last: *const Tagged_Context,
    __result: *mut Tagged_Context,
) -> *mut Tagged_Context {
    __copy_329e(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn copy_const_CaseInfo_ptr_CaseInfo_ptr(
    __first: *const CaseInfo,
    __last: *const CaseInfo,
    __result: *mut CaseInfo,
) -> *mut CaseInfo {
    __copy_32d1(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn copy_const_Type_ptr_Type_ptr(
    __first: *const Type,
    __last: *const Type,
    __result: *mut Type,
) -> *mut Type {
    __copy_const_Type_ptr_949a(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn __Cr_copy_Block_ptr_ptr_Block_ptr_ptr_Block_ptr_ptr_Block_ptr_ptr_Block_ptr_ptr_128_e5dc1(
    __first: *mut *const Block,
    __last: *mut *const Block,
    __result: *mut *const Block,
) -> *mut *const Block {
    __copy_Block_ptr_ptr_0c0c(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn copy_const_Interval_ptr_Interval_ptr(
    __first: *const Interval,
    __last: *const Interval,
    __result: *mut Interval,
) -> *mut Interval {
    __copy_f9b3(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn copy_18bd(
    __first: *const ModuleTypeIndex,
    __last: *const ModuleTypeIndex,
    __result: *mut ModuleTypeIndex,
) -> *mut ModuleTypeIndex {
    __copy_2a29(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn copy_be2f(
    __first: *const ValueKind,
    __last: *const ValueKind,
    __result: *mut ValueKind,
) -> *mut ValueKind {
    __copy_ee52(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn copy_66c2(
    __first: *const ValueType,
    __last: *const ValueType,
    __result: *mut ValueType,
) -> *mut ValueType {
    __copy_f617(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn copy_597b(
    __first: *const WasmExport,
    __last: *const WasmExport,
    __result: *mut WasmExport,
) -> *mut WasmExport {
    __copy_ca0b(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn copy_BasePage_ptr_ptr_cfca(
    __first: *mut *mut BasePage,
    __last: *mut *mut BasePage,
    __result: *mut *mut BasePage,
) -> *mut *mut BasePage {
    __copy_BasePage_ptr_ptr_d3ed(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn copy_i32_ptr_i32_ptr(__first: *mut i32, __last: *mut i32, __result: *mut i32) -> *mut i32 {
    __copy_i32_ptr_i32_ptr_i32_ptr(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn copy_845c(
    __first: __bit_iterator___bitset_2_128_0,
    __last: __bit_iterator___bitset_2_128_0,
    __result: __bit_iterator___bitset_2_128_0,
) -> __bit_iterator___bitset_2_128_0 {
    __copy_9e23(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn copy_ab45(
    __first: __wrap_iter_const_i8_ptr,
    __last: __wrap_iter_const_i8_ptr,
    __result: back_insert_iterator_string,
) -> back_insert_iterator_string {
    __copy_c8e7(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn copy_c2e0(
    __first: __wrap_iter_const_u8_ptr,
    __last: __wrap_iter_const_u8_ptr,
    __result: __wrap_iter_u8_ptr,
) -> __wrap_iter_u8_ptr {
    __copy_7b88(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn copy_14cb(
    __first: __wrap_iter_MemoryRange_ptr,
    __last: __wrap_iter_MemoryRange_ptr,
    __result: back_insert_iterator_vector_MemoryRange,
) -> back_insert_iterator_vector_MemoryRange {
    __copy_1257(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn copy_a5da(
    __first: *mut variant_HistogramUpdate_4b84,
    __last: *mut variant_HistogramUpdate_4b84,
    __result: *mut variant_HistogramUpdate_4b84,
) -> *mut variant_HistogramUpdate_4b84 {
    __copy_2fc2(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn copy_u8_ptr_u8_ptr(__first: *mut u8, __last: *mut u8, __result: *mut u8) -> *mut u8 {
    __copy_u8_ptr_u8_ptr_u8_ptr(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn copy_usize_ptr_ptr_usize_ptr_ptr(
    __first: *mut *mut usize,
    __last: *mut *mut usize,
    __result: *mut *mut usize,
) -> *mut *mut usize {
    __copy_usize_ptr_ptr_57f6(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn copy_usize_ptr_usize_ptr(__first: *mut usize, __last: *mut usize, __result: *mut usize) -> *mut usize {
    __copy_usize_ptr_usize_ptr_usize_ptr(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn copy_aa7b(
    __first: *mut CpuProfileDeoptFrame,
    __last: *mut CpuProfileDeoptFrame,
    __result: *mut CpuProfileDeoptFrame,
) -> *mut CpuProfileDeoptFrame {
    __copy_efc2(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn copy_MemoryRange_ptr_33fe(
    __first: *mut MemoryRange,
    __last: *mut MemoryRange,
    __result: back_insert_iterator_vector_MemoryRange,
) -> back_insert_iterator_vector_MemoryRange {
    __copy_MemoryRange_ptr_09d1(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn copy_5dd7(
    __first: *mut AddressRegion,
    __last: *mut AddressRegion,
    __result: *mut AddressRegion,
) -> *mut AddressRegion {
    __copy_5948(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn copy_b973(
    __first: *mut ContinuationRecord,
    __last: *mut ContinuationRecord,
    __result: *mut ContinuationRecord,
) -> *mut ContinuationRecord {
    __copy_4357(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn copy_Flag_ptr_Flag_ptr(__first: *mut Flag, __last: *mut Flag, __result: *mut Flag) -> *mut Flag {
    __copy_Flag_ptr_Flag_ptr_Flag_ptr(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn copy_fca7(
    __first: *mut MachineRepresentation,
    __last: *mut MachineRepresentation,
    __result: *mut MachineRepresentation,
) -> *mut MachineRepresentation {
    __copy_8d8e(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn copy_634e(
    __first: *const *mut MutablePage,
    __last: *const *mut MutablePage,
    __result: *mut *mut MutablePage,
) -> *mut *mut MutablePage {
    __copy_60a9(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn copy_2585(
    __first: *const *mut ReadOnlyPage,
    __last: *const *mut ReadOnlyPage,
    __result: *mut *mut ReadOnlyPage,
) -> *mut *mut ReadOnlyPage {
    __copy_ee20(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn copy_8342(
    __first: *mut Tagged_Context,
    __last: *mut Tagged_Context,
    __result: *mut Tagged_Context,
) -> *mut Tagged_Context {
    __copy_3be9(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn copy_31bd(
    __first: *mut Tagged_HeapObject,
    __last: *mut Tagged_HeapObject,
    __result: *mut Tagged_HeapObject,
) -> *mut Tagged_HeapObject {
    __copy_6e48(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn copy_1b9c(
    __first: *mut Tagged_NativeContext,
    __last: *mut Tagged_NativeContext,
    __result: *mut Tagged_NativeContext,
) -> *mut Tagged_NativeContext {
    __copy_7b32(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn copy_1503(
    __first: *mut *mut InstructionScheduler_ScheduleGraphNode,
    __last: *mut *mut InstructionScheduler_ScheduleGraphNode,
    __result: *mut *mut InstructionScheduler_ScheduleGraphNode,
) -> *mut *mut InstructionScheduler_ScheduleGraphNode {
    __copy_5ea9(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn copy_6014(
    __first: *mut *mut MoveOperands,
    __last: *mut *mut MoveOperands,
    __result: *mut *mut MoveOperands,
) -> *mut *mut MoveOperands {
    __copy_e9a9(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn __Cr_copy_Node_ptr_ptr_Node_ptr_ptr_Node_ptr_ptr_Node_ptr_ptr_Node_ptr_ptr_128_8f835(
    __first: *mut *mut Node,
    __last: *mut *mut Node,
    __result: *mut *mut Node,
) -> *mut *mut Node {
    __copy_Node_ptr_ptr_4d57(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn copy_const_Node_ptr_ptr_Node_ptr_ptr(
    __first: *const *mut Node,
    __last: *const *mut Node,
    __result: *mut *mut Node,
) -> *mut *mut Node {
    __copy_ad20(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn copy_4d6d(
    __first: *mut *mut ObjectData,
    __last: *mut *mut ObjectData,
    __result: *mut *mut ObjectData,
) -> *mut *mut ObjectData {
    __copy_5122(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn copy_UseInterval_ptr_UseInterval_ptr(
    __first: *mut UseInterval,
    __last: *mut UseInterval,
    __result: *mut UseInterval,
) -> *mut UseInterval {
    __copy_UseInterval_ptr_b563(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn copy_5a00(
    __first: *mut *mut UsePosition,
    __last: *mut *mut UsePosition,
    __result: *mut *mut UsePosition,
) -> *mut *mut UsePosition {
    __copy_81df(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn __Cr_copy_Block_ptr_ptr_Block_ptr_ptr_Block_ptr_ptr_Block_ptr_ptr_Block_ptr_ptr_128_bdf63(
    __first: *mut *mut Block,
    __last: *mut *mut Block,
    __result: *mut *mut Block,
) -> *mut *mut Block {
    __copy_Block_ptr_ptr_33ec(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn copy_OpIndex_ptr_OpIndex_ptr(
    __first: *mut OpIndex,
    __last: *mut OpIndex,
    __result: *mut OpIndex,
) -> *mut OpIndex {
    __copy_OpIndex_ptr_7932(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn copy_V_Object_ptr_OpIndex_ptr(
    __first: *mut V_Object,
    __last: *mut V_Object,
    __result: *mut OpIndex,
) -> *mut OpIndex {
    __copy_V_Object_ptr_020b(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn copy_3aba(
    __first: *mut WasmShuffleAnalyzer_ShuffleWindow,
    __last: *mut WasmShuffleAnalyzer_ShuffleWindow,
    __result: *mut WasmShuffleAnalyzer_ShuffleWindow,
) -> *mut WasmShuffleAnalyzer_ShuffleWindow {
    __copy_12eb(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn copy_7dd0(
    __first: *mut *mut BasicBlock,
    __last: *mut *mut BasicBlock,
    __result: *mut *mut BasicBlock,
) -> *mut *mut BasicBlock {
    __copy_f873(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn copy_0bd4(
    __first: *const *mut BasicBlock,
    __last: *const *mut BasicBlock,
    __result: *mut *mut BasicBlock,
) -> *mut *mut BasicBlock {
    __copy_d78e(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn __Cr_copy_Node_ptr_ptr_Node_ptr_ptr_Node_ptr_ptr_Node_ptr_ptr_Node_ptr_ptr_128_9f097(
    __first: *mut *mut crate::src::maglev::maglev_ir::Node,
    __last: *mut *mut crate::src::maglev::maglev_ir::Node,
    __result: *mut *mut crate::src::maglev::maglev_ir::Node,
) -> *mut *mut crate::src::maglev::maglev_ir::Node {
    __copy_Node_ptr_ptr_7f46(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn copy_f38a(
    __first: *const *mut SubgraphBase_3fd1_Variable,
    __last: *const *mut SubgraphBase_3fd1_Variable,
    __result: *mut *mut SubgraphBase_3fd1_Variable,
) -> *mut *mut SubgraphBase_3fd1_Variable {
    __copy_e047(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn copy_CallTarget_ptr_CallTarget_ptr(
    __first: *mut CallTarget,
    __last: *mut CallTarget,
    __result: *mut CallTarget,
) -> *mut CallTarget {
    __copy_CallTarget_ptr_387f(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn copy_48cd(
    __first: *mut LiftoffVarState,
    __last: *mut LiftoffVarState,
    __result: *mut LiftoffVarState,
) -> *mut LiftoffVarState {
    __copy_428c(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn copy_WasmCode_ptr_ptr_b674(
    __first: *mut *mut WasmCode,
    __last: *mut *mut WasmCode,
    __result: *mut *mut WasmCode,
) -> *mut *mut WasmCode {
    __copy_WasmCode_ptr_ptr_659b(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn copy_098b(
    __first: *mut WasmCompilationUnit,
    __last: *mut WasmCompilationUnit,
    __result: *mut WasmCompilationUnit,
) -> *mut WasmCompilationUnit {
    __copy_dbd2(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn copy_const_fn_ptr_fn_ptr(
    __first: *const Option<unsafe fn(*mut Isolate)>,
    __last: *const Option<unsafe fn(*mut Isolate)>,
    __result: *mut Option<unsafe fn(*mut Isolate)>,
) -> *mut Option<unsafe fn(*mut Isolate)> {
    __copy_const_fn_ptr_const_fn_ptr_fn_ptr(__first, __last, __result).__out_
}
