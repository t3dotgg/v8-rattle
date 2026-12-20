//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__algorithm/move_backward.h

use crate::experimental::fuzztests::modules_fuzztest::{
    DriverActionSpec, EdgeSpec, SourceModuleSpec, StmtSpec, SyntheticModuleKind,
};
use crate::imports::Json_op_assign_Value_ref_527df;
use crate::lib::__algorithm::iterator_operations::_IterOps__ClassicAlgPolicy;
use crate::lib::__algorithm::move_backward::__move_backward_impl__ClassicAlgPolicy;
use crate::lib::json::value::Value;
use crate::lib::string_view::string_view;
use crate::src::compiler::backend::instruction::{FrameStateDescriptor, Instruction};
use crate::src::handles::handles::Handle_FixedArray;
use crate::test_::unittests::base::small_vector_unittest::NonTrivial_i32;
use crate::test_::unittests::copies::lib::__algorithm::copy_move_common::{
    __copy_backward_trivial_impl_02d2, __copy_backward_trivial_impl_07db, __copy_backward_trivial_impl_1a3d,
    __copy_backward_trivial_impl_6881, __copy_backward_trivial_impl_6a38, __copy_backward_trivial_impl_7c77,
    __copy_backward_trivial_impl_8aa8, __copy_backward_trivial_impl_DriverActionSpec_9778,
    __copy_backward_trivial_impl_EdgeSpec_EdgeSpec, __copy_backward_trivial_impl_Edge_Edge,
    __copy_backward_trivial_impl_FieldType_FieldType, __copy_backward_trivial_impl_FuzzBinopOp_FuzzBinopOp,
    __copy_backward_trivial_impl_FuzzTest_ptr_FuzzTest_ptr, __copy_backward_trivial_impl_Input_ptr_Input_ptr,
    __copy_backward_trivial_impl_SnapshotData_ptr_1033, __copy_backward_trivial_impl_SnapshotData_ptr_368b,
    __copy_backward_trivial_impl_SnapshotData_ptr_ee91, __copy_backward_trivial_impl_State_ptr_ptr_State_ptr_ptr,
    __copy_backward_trivial_impl_StmtSpec_StmtSpec, __copy_backward_trivial_impl_Thread_ptr_Thread_ptr,
    __copy_backward_trivial_impl_ValType_ValType, __copy_backward_trivial_impl_a950, __copy_backward_trivial_impl_ada5,
    __copy_backward_trivial_impl_cebe, __copy_backward_trivial_impl_d7b1, __copy_backward_trivial_impl_f812,
    __copy_backward_trivial_impl_i16_i16, __copy_backward_trivial_impl_string_view_string_view,
    __copy_backward_trivial_impl_u16_u16, __copy_move_unwrap_iters_04d9, __copy_move_unwrap_iters_13c7,
    __copy_move_unwrap_iters_1a29, __copy_move_unwrap_iters_2053, __copy_move_unwrap_iters_2443,
    __copy_move_unwrap_iters_2462, __copy_move_unwrap_iters_24b1, __copy_move_unwrap_iters_2ac9,
    __copy_move_unwrap_iters_3425, __copy_move_unwrap_iters_3a8f, __copy_move_unwrap_iters_3d24,
    __copy_move_unwrap_iters_5267, __copy_move_unwrap_iters_5b69, __copy_move_unwrap_iters_5c5f,
    __copy_move_unwrap_iters_6547, __copy_move_unwrap_iters_69b7, __copy_move_unwrap_iters_6cf2,
    __copy_move_unwrap_iters_779c, __copy_move_unwrap_iters_8726, __copy_move_unwrap_iters_8997,
    __copy_move_unwrap_iters_8ba6, __copy_move_unwrap_iters_8df9, __copy_move_unwrap_iters_97d7,
    __copy_move_unwrap_iters_9ab3, __copy_move_unwrap_iters_a7bb, __copy_move_unwrap_iters_ad3e,
    __copy_move_unwrap_iters_b6e0, __copy_move_unwrap_iters_b9d5, __copy_move_unwrap_iters_c7af,
    __copy_move_unwrap_iters_cf72, __copy_move_unwrap_iters_d0d8, __copy_move_unwrap_iters_d47d,
    __copy_move_unwrap_iters_ddfc, __copy_move_unwrap_iters_e4b8, __copy_move_unwrap_iters_e6be,
    __copy_move_unwrap_iters_e6c6, __copy_move_unwrap_iters_eae7, __copy_move_unwrap_iters_eff7,
    __copy_move_unwrap_iters_f0ad, __copy_move_unwrap_iters_f429,
};
use crate::test_::unittests::copies::lib::__algorithm::in_out_result::{
    __in_out_result_0489, __in_out_result_1728, __in_out_result_4298, __in_out_result_551b, __in_out_result_5892,
    __in_out_result_60e2, __in_out_result_62bd, __in_out_result_63dd, __in_out_result_6c2f, __in_out_result_8e86,
    __in_out_result_9544, __in_out_result_CopyableAny_ptr_CopyableAny_ptr, __in_out_result_EdgeSpec_ptr_EdgeSpec_ptr,
    __in_out_result_Edge_ptr_Edge_ptr, __in_out_result_FieldType_ptr_FieldType_ptr,
    __in_out_result_FuzzBinopOp_ptr_FuzzBinopOp_ptr, __in_out_result_FuzzTest_ptr_ptr_ee9f,
    __in_out_result_Input_ptr_ptr_Input_ptr_ptr, __in_out_result_Module_ptr_Module_ptr,
    __in_out_result_StmtSpec_ptr_StmtSpec_ptr, __in_out_result_SubType_ptr_SubType_ptr,
    __in_out_result_Thread_ptr_ptr_Thread_ptr_ptr, __in_out_result_ValType_ptr_ValType_ptr,
    __in_out_result_Value_ptr_Value_ptr, __in_out_result_a2c0, __in_out_result_a59f, __in_out_result_a857,
    __in_out_result_b542, __in_out_result_bada, __in_out_result_bd83, __in_out_result_bf7f, __in_out_result_d3f4,
    __in_out_result_d6c7, __in_out_result_da32, __in_out_result_ecd0, __in_out_result_f209, __in_out_result_f862,
    __in_out_result_i16_ptr_i16_ptr, __in_out_result_string_view_ptr_string_view_ptr, __in_out_result_u16_ptr_u16_ptr,
};
use crate::test_::unittests::copies::src::compiler::turboshaft::snapshot_table::{
    SnapshotTableEntry_bool_KeyData, SnapshotTableEntry_i32_Data, SnapshotTableEntry_i32_NoKeyData,
    SnapshotTable_bool_KeyData_SnapshotData, SnapshotTable_i32_Data_SnapshotData, SnapshotTable_i32_SnapshotData,
};
use crate::test_::unittests::wasm::simd_cross_compiler_determinism_fuzztest::FuzzBinopOp;
use crate::test_::unittests::wasm::type_canonicalization_fuzztest::{FieldType, Module, RecursionGroup, SubType, ValType};
use crate::third_party::fuzztest::src::fuzztest::internal::any::CopyableAny;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::regexp_dfa::RegexpDFA_Edge;
use crate::third_party::fuzztest::src::fuzztest::internal::runtime::{FuzzTest, FuzzTestFuzzerImpl_Input};
use crate::third_party::fuzztest::src::fuzztest::internal::table_of_recent_compares::{
    DictionaryEntry_string, DictionaryEntry_vector_i32, DictionaryEntry_vector_u16, DictionaryEntry_vector_u8,
};
use crate::third_party::re2::src::re2::dfa::DFA_State;
use crate::third_party::re2::src::re2::nfa::NFA_Thread;
use crate::third_party::re2::src::re2::walker::{
    WalkState_Frag, WalkState_Info_ptr, WalkState_Regexp_ptr, WalkState_bool, WalkState_i32,
};

impl __move_backward_impl__ClassicAlgPolicy {
    #[inline]
    pub unsafe fn call_Value_ptr_Value_ptr_Value_ptr(
        self,
        __first: *mut Value,
        __last: *mut Value,
        mut __result: *mut Value,
    ) -> __in_out_result_Value_ptr_Value_ptr {
        let mut last_iter = _IterOps__ClassicAlgPolicy::next_Value_ptr(__first, __last);
        let original_last_iter = last_iter;
        while __first != last_iter {
            last_iter = last_iter.sub(1);
            let a_1 = _IterOps__ClassicAlgPolicy::__iter_move_Value_ptr_ref_0(last_iter);
            __result = __result.sub(1);
            Json_op_assign_Value_ref_527df(__result, a_1);
        }
        __in_out_result_Value_ptr_Value_ptr { __in_: original_last_iter, __out_: __result }
    }

    #[inline]
    pub unsafe fn call_CopyableAny_ptr_82e8(
        self,
        __first: *mut CopyableAny,
        __last: *mut CopyableAny,
        mut __result: *mut CopyableAny,
    ) -> __in_out_result_CopyableAny_ptr_CopyableAny_ptr {
        let mut last_iter = _IterOps__ClassicAlgPolicy::next_CopyableAny_ptr(__first, __last);
        let original_last_iter = last_iter;
        while __first != last_iter {
            last_iter = last_iter.sub(1);
            let a_1 = _IterOps__ClassicAlgPolicy::__iter_move_CopyableAny_ptr_ref_0(last_iter);
            __result = __result.sub(1);
            CopyableAny::internal_op_assign_CopyableAny_ref_dd759(__result, a_1);
        }
        __in_out_result_CopyableAny_ptr_CopyableAny_ptr { __in_: original_last_iter, __out_: __result }
    }

    #[inline]
    pub unsafe fn call_ef37(
        self,
        __first: *mut DictionaryEntry_string,
        __last: *mut DictionaryEntry_string,
        mut __result: *mut DictionaryEntry_string,
    ) -> __in_out_result_bd83 {
        let mut last_iter = _IterOps__ClassicAlgPolicy::next_DictionaryEntry_string_ptr(__first, __last);
        let original_last_iter = last_iter;
        while __first != last_iter {
            last_iter = last_iter.sub(1);
            let a_1 = _IterOps__ClassicAlgPolicy::__iter_move_DictionaryEntry_string_ptr_ref_0(last_iter);
            __result = __result.sub(1);
            DictionaryEntry_string::internal_op_assign_DictionaryEntry_string_ref_ce695(__result, a_1);
        }
        __in_out_result_bd83 { __in_: original_last_iter, __out_: __result }
    }

    #[inline]
    pub unsafe fn call_d225(
        self,
        __first: *mut DictionaryEntry_vector_i32,
        __last: *mut DictionaryEntry_vector_i32,
        mut __result: *mut DictionaryEntry_vector_i32,
    ) -> __in_out_result_0489 {
        let mut last_iter = _IterOps__ClassicAlgPolicy::next_DictionaryEntry_vector_i32_ptr(__first, __last);
        let original_last_iter = last_iter;
        while __first != last_iter {
            last_iter = last_iter.sub(1);
            let a_1 = _IterOps__ClassicAlgPolicy::__iter_move_8eba(last_iter);
            __result = __result.sub(1);
            DictionaryEntry_vector_i32::internal_op_assign_DictionaryEntry_vector_i32_ref_444e2(__result, a_1);
        }
        __in_out_result_0489 { __in_: original_last_iter, __out_: __result }
    }

    #[inline]
    pub unsafe fn call_2bcc(
        self,
        __first: *mut DictionaryEntry_vector_u8,
        __last: *mut DictionaryEntry_vector_u8,
        mut __result: *mut DictionaryEntry_vector_u8,
    ) -> __in_out_result_5892 {
        let mut last_iter = _IterOps__ClassicAlgPolicy::next_DictionaryEntry_vector_u8_ptr(__first, __last);
        let original_last_iter = last_iter;
        while __first != last_iter {
            last_iter = last_iter.sub(1);
            let a_1 = _IterOps__ClassicAlgPolicy::__iter_move_e46a(last_iter);
            __result = __result.sub(1);
            DictionaryEntry_vector_u8::internal_op_assign_DictionaryEntry_vector_u8_ref_9a361(__result, a_1);
        }
        __in_out_result_5892 { __in_: original_last_iter, __out_: __result }
    }

    #[inline]
    pub unsafe fn call_9a64(
        self,
        __first: *mut DictionaryEntry_vector_u16,
        __last: *mut DictionaryEntry_vector_u16,
        mut __result: *mut DictionaryEntry_vector_u16,
    ) -> __in_out_result_bada {
        let mut last_iter = _IterOps__ClassicAlgPolicy::next_DictionaryEntry_vector_u16_ptr(__first, __last);
        let original_last_iter = last_iter;
        while __first != last_iter {
            last_iter = last_iter.sub(1);
            let a_1 = _IterOps__ClassicAlgPolicy::__iter_move_707f(last_iter);
            __result = __result.sub(1);
            DictionaryEntry_vector_u16::internal_op_assign_DictionaryEntry_vector_u16_ref_9f581(__result, a_1);
        }
        __in_out_result_bada { __in_: original_last_iter, __out_: __result }
    }

    #[inline]
    pub unsafe fn call_a051(
        self,
        __first: *mut SourceModuleSpec,
        __last: *mut SourceModuleSpec,
        mut __result: *mut SourceModuleSpec,
    ) -> __in_out_result_b542 {
        let mut last_iter = _IterOps__ClassicAlgPolicy::next_SourceModuleSpec_ptr(__first, __last);
        let original_last_iter = last_iter;
        while __first != last_iter {
            last_iter = last_iter.sub(1);
            let a_1 = _IterOps__ClassicAlgPolicy::__iter_move_SourceModuleSpec_ptr_ref_0(last_iter);
            __result = __result.sub(1);
            SourceModuleSpec::op_assign(__result, a_1);
        }
        __in_out_result_b542 { __in_: original_last_iter, __out_: __result }
    }

    #[inline]
    pub unsafe fn call_ed0f(
        self,
        __first: *mut NonTrivial_i32,
        __last: *mut NonTrivial_i32,
        mut __result: *mut NonTrivial_i32,
    ) -> __in_out_result_551b {
        let mut last_iter = _IterOps__ClassicAlgPolicy::next_NonTrivial_i32_ptr(__first, __last);
        let original_last_iter = last_iter;
        while __first != last_iter {
            last_iter = last_iter.sub(1);
            let a_1 = _IterOps__ClassicAlgPolicy::__iter_move_NonTrivial_i32_ptr_ref_0(last_iter);
            __result = __result.sub(1);
            NonTrivial_i32::local_op_assign_NonTrivial_i32_ref_1919a(__result, a_1);
        }
        __in_out_result_551b { __in_: original_last_iter, __out_: __result }
    }

    #[inline]
    pub unsafe fn call_Module_ptr_Module_ptr_Module_ptr(
        self,
        __first: *mut Module,
        __last: *mut Module,
        mut __result: *mut Module,
    ) -> __in_out_result_Module_ptr_Module_ptr {
        let mut last_iter = _IterOps__ClassicAlgPolicy::next_Module_ptr(__first, __last);
        let original_last_iter = last_iter;
        while __first != last_iter {
            last_iter = last_iter.sub(1);
            let a_1 = _IterOps__ClassicAlgPolicy::__iter_move_Module_ptr_ref_0(last_iter);
            __result = __result.sub(1);
            Module::op_assign(__result, a_1);
        }
        __in_out_result_Module_ptr_Module_ptr { __in_: original_last_iter, __out_: __result }
    }

    #[inline]
    pub unsafe fn call_2611(
        self,
        __first: *mut RecursionGroup,
        __last: *mut RecursionGroup,
        mut __result: *mut RecursionGroup,
    ) -> __in_out_result_8e86 {
        let mut last_iter = _IterOps__ClassicAlgPolicy::next_RecursionGroup_ptr(__first, __last);
        let original_last_iter = last_iter;
        while __first != last_iter {
            last_iter = last_iter.sub(1);
            let a_1 = _IterOps__ClassicAlgPolicy::__iter_move_RecursionGroup_ptr_ref_0(last_iter);
            __result = __result.sub(1);
            RecursionGroup::op_assign(__result, a_1);
        }
        __in_out_result_8e86 { __in_: original_last_iter, __out_: __result }
    }

    #[inline]
    pub unsafe fn call_SubType_ptr_bcf1(
        self,
        __first: *mut SubType,
        __last: *mut SubType,
        mut __result: *mut SubType,
    ) -> __in_out_result_SubType_ptr_SubType_ptr {
        let mut last_iter = _IterOps__ClassicAlgPolicy::next_SubType_ptr(__first, __last);
        let original_last_iter = last_iter;
        while __first != last_iter {
            last_iter = last_iter.sub(1);
            let a_1 = _IterOps__ClassicAlgPolicy::__iter_move_SubType_ptr_ref_0(last_iter);
            __result = __result.sub(1);
            SubType::op_assign(__result, a_1);
        }
        __in_out_result_SubType_ptr_SubType_ptr { __in_: original_last_iter, __out_: __result }
    }

    // At this point, the iterators have been unwrapped so any `contiguous_iterator` has been unwrapped to a pointer.
    #[inline]
    pub unsafe fn call_FuzzTest_ptr_FuzzTest_ptr_0(
        self,
        __first: *mut *mut FuzzTest,
        __last: *mut *mut FuzzTest,
        __result: *mut *mut FuzzTest,
    ) -> __in_out_result_FuzzTest_ptr_ptr_ee9f {
        __copy_backward_trivial_impl_FuzzTest_ptr_FuzzTest_ptr(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_Input_ptr_Input_ptr_0(
        self,
        __first: *mut *mut FuzzTestFuzzerImpl_Input,
        __last: *mut *mut FuzzTestFuzzerImpl_Input,
        __result: *mut *mut FuzzTestFuzzerImpl_Input,
    ) -> __in_out_result_Input_ptr_ptr_Input_ptr_ptr {
        __copy_backward_trivial_impl_Input_ptr_Input_ptr(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_Edge_Edge_0(
        self,
        __first: *mut RegexpDFA_Edge,
        __last: *mut RegexpDFA_Edge,
        __result: *mut RegexpDFA_Edge,
    ) -> __in_out_result_Edge_ptr_Edge_ptr {
        __copy_backward_trivial_impl_Edge_Edge(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_State_ptr_ptr_State_ptr_ptr_0(
        self,
        __first: *mut *mut *mut DFA_State,
        __last: *mut *mut *mut DFA_State,
        __result: *mut *mut *mut DFA_State,
    ) -> __in_out_result_4298 {
        __copy_backward_trivial_impl_State_ptr_ptr_State_ptr_ptr(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_Thread_ptr_Thread_ptr_0(
        self,
        __first: *mut *mut NFA_Thread,
        __last: *mut *mut NFA_Thread,
        __result: *mut *mut NFA_Thread,
    ) -> __in_out_result_Thread_ptr_ptr_Thread_ptr_ptr {
        __copy_backward_trivial_impl_Thread_ptr_Thread_ptr(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_cf54(
        self,
        __first: *mut *mut WalkState_bool,
        __last: *mut *mut WalkState_bool,
        __result: *mut *mut WalkState_bool,
    ) -> __in_out_result_ecd0 {
        __copy_backward_trivial_impl_a950(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_eae7(
        self,
        __first: *mut *mut WalkState_i32,
        __last: *mut *mut WalkState_i32,
        __result: *mut *mut WalkState_i32,
    ) -> __in_out_result_da32 {
        __copy_backward_trivial_impl_7c77(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_1ae1(
        self,
        __first: *mut *mut WalkState_Frag,
        __last: *mut *mut WalkState_Frag,
        __result: *mut *mut WalkState_Frag,
    ) -> __in_out_result_bf7f {
        __copy_backward_trivial_impl_02d2(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_3531(
        self,
        __first: *mut *mut WalkState_Info_ptr,
        __last: *mut *mut WalkState_Info_ptr,
        __result: *mut *mut WalkState_Info_ptr,
    ) -> __in_out_result_63dd {
        __copy_backward_trivial_impl_8aa8(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_46db(
        self,
        __first: *mut *mut WalkState_Regexp_ptr,
        __last: *mut *mut WalkState_Regexp_ptr,
        __result: *mut *mut WalkState_Regexp_ptr,
    ) -> __in_out_result_a857 {
        __copy_backward_trivial_impl_d7b1(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_i16_i16_0(
        self,
        __first: *mut i16,
        __last: *mut i16,
        __result: *mut i16,
    ) -> __in_out_result_i16_ptr_i16_ptr {
        __copy_backward_trivial_impl_i16_i16(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_string_view_string_view_0(
        self,
        __first: *mut string_view,
        __last: *mut string_view,
        __result: *mut string_view,
    ) -> __in_out_result_string_view_ptr_string_view_ptr {
        __copy_backward_trivial_impl_string_view_string_view(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn __Cr_call_u16_u16_0_u16_ptr_u16_ptr_u16_ptr_const_110_48172(
        self,
        __first: *mut u16,
        __last: *mut u16,
        __result: *mut u16,
    ) -> __in_out_result_u16_ptr_u16_ptr {
        __copy_backward_trivial_impl_u16_u16(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_DriverActionSpec_b72a(
        self,
        __first: *mut DriverActionSpec,
        __last: *mut DriverActionSpec,
        __result: *mut DriverActionSpec,
    ) -> __in_out_result_f209 {
        __copy_backward_trivial_impl_DriverActionSpec_9778(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_EdgeSpec_EdgeSpec_0(
        self,
        __first: *mut EdgeSpec,
        __last: *mut EdgeSpec,
        __result: *mut EdgeSpec,
    ) -> __in_out_result_EdgeSpec_ptr_EdgeSpec_ptr {
        __copy_backward_trivial_impl_EdgeSpec_EdgeSpec(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_StmtSpec_StmtSpec_0(
        self,
        __first: *mut StmtSpec,
        __last: *mut StmtSpec,
        __result: *mut StmtSpec,
    ) -> __in_out_result_StmtSpec_ptr_StmtSpec_ptr {
        __copy_backward_trivial_impl_StmtSpec_StmtSpec(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_525c(
        self,
        __first: *mut SyntheticModuleKind,
        __last: *mut SyntheticModuleKind,
        __result: *mut SyntheticModuleKind,
    ) -> __in_out_result_9544 {
        __copy_backward_trivial_impl_1a3d(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_eabe(
        self,
        __first: *mut Handle_FixedArray,
        __last: *mut Handle_FixedArray,
        __result: *mut Handle_FixedArray,
    ) -> __in_out_result_a2c0 {
        __copy_backward_trivial_impl_07db(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_b40a(
        self,
        __first: *mut *mut *mut FrameStateDescriptor,
        __last: *mut *mut *mut FrameStateDescriptor,
        __result: *mut *mut *mut FrameStateDescriptor,
    ) -> __in_out_result_6c2f {
        __copy_backward_trivial_impl_ada5(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_f95a(
        self,
        __first: *mut *mut *mut Instruction,
        __last: *mut *mut *mut Instruction,
        __result: *mut *mut *mut Instruction,
    ) -> __in_out_result_1728 {
        __copy_backward_trivial_impl_f812(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_SnapshotData_ptr_b5d9(
        self,
        __first: *mut *mut SnapshotTable_bool_KeyData_SnapshotData,
        __last: *mut *mut SnapshotTable_bool_KeyData_SnapshotData,
        __result: *mut *mut SnapshotTable_bool_KeyData_SnapshotData,
    ) -> __in_out_result_62bd {
        __copy_backward_trivial_impl_SnapshotData_ptr_1033(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_SnapshotData_ptr_59dc(
        self,
        __first: *mut *mut SnapshotTable_i32_Data_SnapshotData,
        __last: *mut *mut SnapshotTable_i32_Data_SnapshotData,
        __result: *mut *mut SnapshotTable_i32_Data_SnapshotData,
    ) -> __in_out_result_60e2 {
        __copy_backward_trivial_impl_SnapshotData_ptr_ee91(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_SnapshotData_ptr_f0cf(
        self,
        __first: *mut *mut SnapshotTable_i32_SnapshotData,
        __last: *mut *mut SnapshotTable_i32_SnapshotData,
        __result: *mut *mut SnapshotTable_i32_SnapshotData,
    ) -> __in_out_result_d6c7 {
        __copy_backward_trivial_impl_SnapshotData_ptr_368b(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_ac34(
        self,
        __first: *mut *mut SnapshotTableEntry_bool_KeyData,
        __last: *mut *mut SnapshotTableEntry_bool_KeyData,
        __result: *mut *mut SnapshotTableEntry_bool_KeyData,
    ) -> __in_out_result_a59f {
        __copy_backward_trivial_impl_6881(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_c1e1(
        self,
        __first: *mut *mut SnapshotTableEntry_i32_Data,
        __last: *mut *mut SnapshotTableEntry_i32_Data,
        __result: *mut *mut SnapshotTableEntry_i32_Data,
    ) -> __in_out_result_f862 {
        __copy_backward_trivial_impl_cebe(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_d911(
        self,
        __first: *mut *mut SnapshotTableEntry_i32_NoKeyData,
        __last: *mut *mut SnapshotTableEntry_i32_NoKeyData,
        __result: *mut *mut SnapshotTableEntry_i32_NoKeyData,
    ) -> __in_out_result_d3f4 {
        __copy_backward_trivial_impl_6a38(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_FuzzBinopOp_FuzzBinopOp_0(
        self,
        __first: *mut FuzzBinopOp,
        __last: *mut FuzzBinopOp,
        __result: *mut FuzzBinopOp,
    ) -> __in_out_result_FuzzBinopOp_ptr_FuzzBinopOp_ptr {
        __copy_backward_trivial_impl_FuzzBinopOp_FuzzBinopOp(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_FieldType_FieldType_0(
        self,
        __first: *mut FieldType,
        __last: *mut FieldType,
        __result: *mut FieldType,
    ) -> __in_out_result_FieldType_ptr_FieldType_ptr {
        __copy_backward_trivial_impl_FieldType_FieldType(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_ValType_ValType_0(
        self,
        __first: *mut ValType,
        __last: *mut ValType,
        __result: *mut ValType,
    ) -> __in_out_result_ValType_ptr_ValType_ptr {
        __copy_backward_trivial_impl_ValType_ValType(__first, __last, __result)
    }
}

#[inline]
pub unsafe fn __move_backward_08bf(
    __first: *mut Value,
    __last: *mut Value,
    __result: *mut Value,
) -> __in_out_result_Value_ptr_Value_ptr {
    __copy_move_unwrap_iters_e4b8(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_backward_0d16(
    __first: *mut CopyableAny,
    __last: *mut CopyableAny,
    __result: *mut CopyableAny,
) -> __in_out_result_CopyableAny_ptr_CopyableAny_ptr {
    __copy_move_unwrap_iters_a7bb(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_backward_583e(
    __first: *mut DictionaryEntry_string,
    __last: *mut DictionaryEntry_string,
    __result: *mut DictionaryEntry_string,
) -> __in_out_result_bd83 {
    __copy_move_unwrap_iters_5b69(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_backward_3b58(
    __first: *mut DictionaryEntry_vector_i32,
    __last: *mut DictionaryEntry_vector_i32,
    __result: *mut DictionaryEntry_vector_i32,
) -> __in_out_result_0489 {
    __copy_move_unwrap_iters_e6c6(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_backward_a21c(
    __first: *mut DictionaryEntry_vector_u8,
    __last: *mut DictionaryEntry_vector_u8,
    __result: *mut DictionaryEntry_vector_u8,
) -> __in_out_result_5892 {
    __copy_move_unwrap_iters_f429(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_backward_108f(
    __first: *mut DictionaryEntry_vector_u16,
    __last: *mut DictionaryEntry_vector_u16,
    __result: *mut DictionaryEntry_vector_u16,
) -> __in_out_result_bada {
    __copy_move_unwrap_iters_d47d(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_backward_4c95(
    __first: *mut *mut FuzzTest,
    __last: *mut *mut FuzzTest,
    __result: *mut *mut FuzzTest,
) -> __in_out_result_FuzzTest_ptr_ptr_ee9f {
    __copy_move_unwrap_iters_24b1(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_backward_9155(
    __first: *mut *mut FuzzTestFuzzerImpl_Input,
    __last: *mut *mut FuzzTestFuzzerImpl_Input,
    __result: *mut *mut FuzzTestFuzzerImpl_Input,
) -> __in_out_result_Input_ptr_ptr_Input_ptr_ptr {
    __copy_move_unwrap_iters_97d7(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_backward_7579(
    __first: *mut RegexpDFA_Edge,
    __last: *mut RegexpDFA_Edge,
    __result: *mut RegexpDFA_Edge,
) -> __in_out_result_Edge_ptr_Edge_ptr {
    __copy_move_unwrap_iters_69b7(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_backward_7717(
    __first: *mut *mut *mut DFA_State,
    __last: *mut *mut *mut DFA_State,
    __result: *mut *mut *mut DFA_State,
) -> __in_out_result_4298 {
    __copy_move_unwrap_iters_6cf2(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_backward_54cc(
    __first: *mut *mut NFA_Thread,
    __last: *mut *mut NFA_Thread,
    __result: *mut *mut NFA_Thread,
) -> __in_out_result_Thread_ptr_ptr_Thread_ptr_ptr {
    __copy_move_unwrap_iters_3425(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_backward_2a37(
    __first: *mut *mut WalkState_bool,
    __last: *mut *mut WalkState_bool,
    __result: *mut *mut WalkState_bool,
) -> __in_out_result_ecd0 {
    __copy_move_unwrap_iters_13c7(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_backward_6557(
    __first: *mut *mut WalkState_i32,
    __last: *mut *mut WalkState_i32,
    __result: *mut *mut WalkState_i32,
) -> __in_out_result_da32 {
    __copy_move_unwrap_iters_3d24(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_backward_1271(
    __first: *mut *mut WalkState_Frag,
    __last: *mut *mut WalkState_Frag,
    __result: *mut *mut WalkState_Frag,
) -> __in_out_result_bf7f {
    __copy_move_unwrap_iters_d0d8(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_backward_1e54(
    __first: *mut *mut WalkState_Info_ptr,
    __last: *mut *mut WalkState_Info_ptr,
    __result: *mut *mut WalkState_Info_ptr,
) -> __in_out_result_63dd {
    __copy_move_unwrap_iters_9ab3(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_backward_43dc(
    __first: *mut *mut WalkState_Regexp_ptr,
    __last: *mut *mut WalkState_Regexp_ptr,
    __result: *mut *mut WalkState_Regexp_ptr,
) -> __in_out_result_a857 {
    __copy_move_unwrap_iters_ad3e(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_backward_3320(
    __first: *mut i16,
    __last: *mut i16,
    __result: *mut i16,
) -> __in_out_result_i16_ptr_i16_ptr {
    __copy_move_unwrap_iters_3a8f(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_backward_51b8(
    __first: *mut string_view,
    __last: *mut string_view,
    __result: *mut string_view,
) -> __in_out_result_string_view_ptr_string_view_ptr {
    __copy_move_unwrap_iters_2053(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_backward_5e16(
    __first: *mut u16,
    __last: *mut u16,
    __result: *mut u16,
) -> __in_out_result_u16_ptr_u16_ptr {
    __copy_move_unwrap_iters_2462(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_backward_e55a(
    __first: *mut DriverActionSpec,
    __last: *mut DriverActionSpec,
    __result: *mut DriverActionSpec,
) -> __in_out_result_f209 {
    __copy_move_unwrap_iters_1a29(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_backward_9358(
    __first: *mut EdgeSpec,
    __last: *mut EdgeSpec,
    __result: *mut EdgeSpec,
) -> __in_out_result_EdgeSpec_ptr_EdgeSpec_ptr {
    __copy_move_unwrap_iters_6547(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_backward_9dd5(
    __first: *mut SourceModuleSpec,
    __last: *mut SourceModuleSpec,
    __result: *mut SourceModuleSpec,
) -> __in_out_result_b542 {
    __copy_move_unwrap_iters_8997(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_backward_15d1(
    __first: *mut StmtSpec,
    __last: *mut StmtSpec,
    __result: *mut StmtSpec,
) -> __in_out_result_StmtSpec_ptr_StmtSpec_ptr {
    __copy_move_unwrap_iters_c7af(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_backward_46dd(
    __first: *mut SyntheticModuleKind,
    __last: *mut SyntheticModuleKind,
    __result: *mut SyntheticModuleKind,
) -> __in_out_result_9544 {
    __copy_move_unwrap_iters_8726(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_backward_38ae(
    __first: *mut NonTrivial_i32,
    __last: *mut NonTrivial_i32,
    __result: *mut NonTrivial_i32,
) -> __in_out_result_551b {
    __copy_move_unwrap_iters_8df9(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_backward_6f62(
    __first: *mut Handle_FixedArray,
    __last: *mut Handle_FixedArray,
    __result: *mut Handle_FixedArray,
) -> __in_out_result_a2c0 {
    __copy_move_unwrap_iters_eff7(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_backward_f0f7(
    __first: *mut *mut *mut FrameStateDescriptor,
    __last: *mut *mut *mut FrameStateDescriptor,
    __result: *mut *mut *mut FrameStateDescriptor,
) -> __in_out_result_6c2f {
    __copy_move_unwrap_iters_b6e0(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_backward_5f70(
    __first: *mut *mut *mut Instruction,
    __last: *mut *mut *mut Instruction,
    __result: *mut *mut *mut Instruction,
) -> __in_out_result_1728 {
    __copy_move_unwrap_iters_04d9(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_backward_cc71(
    __first: *mut *mut SnapshotTable_bool_KeyData_SnapshotData,
    __last: *mut *mut SnapshotTable_bool_KeyData_SnapshotData,
    __result: *mut *mut SnapshotTable_bool_KeyData_SnapshotData,
) -> __in_out_result_62bd {
    __copy_move_unwrap_iters_e6be(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_backward_1549(
    __first: *mut *mut SnapshotTable_i32_Data_SnapshotData,
    __last: *mut *mut SnapshotTable_i32_Data_SnapshotData,
    __result: *mut *mut SnapshotTable_i32_Data_SnapshotData,
) -> __in_out_result_60e2 {
    __copy_move_unwrap_iters_8ba6(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_backward_4231(
    __first: *mut *mut SnapshotTable_i32_SnapshotData,
    __last: *mut *mut SnapshotTable_i32_SnapshotData,
    __result: *mut *mut SnapshotTable_i32_SnapshotData,
) -> __in_out_result_d6c7 {
    __copy_move_unwrap_iters_5c5f(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_backward_892d(
    __first: *mut *mut SnapshotTableEntry_bool_KeyData,
    __last: *mut *mut SnapshotTableEntry_bool_KeyData,
    __result: *mut *mut SnapshotTableEntry_bool_KeyData,
) -> __in_out_result_a59f {
    __copy_move_unwrap_iters_eae7(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_backward_40df(
    __first: *mut *mut SnapshotTableEntry_i32_Data,
    __last: *mut *mut SnapshotTableEntry_i32_Data,
    __result: *mut *mut SnapshotTableEntry_i32_Data,
) -> __in_out_result_f862 {
    __copy_move_unwrap_iters_cf72(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_backward_485b(
    __first: *mut *mut SnapshotTableEntry_i32_NoKeyData,
    __last: *mut *mut SnapshotTableEntry_i32_NoKeyData,
    __result: *mut *mut SnapshotTableEntry_i32_NoKeyData,
) -> __in_out_result_d3f4 {
    __copy_move_unwrap_iters_779c(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_backward_b591(
    __first: *mut FuzzBinopOp,
    __last: *mut FuzzBinopOp,
    __result: *mut FuzzBinopOp,
) -> __in_out_result_FuzzBinopOp_ptr_FuzzBinopOp_ptr {
    __copy_move_unwrap_iters_b9d5(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_backward_c763(
    __first: *mut FieldType,
    __last: *mut FieldType,
    __result: *mut FieldType,
) -> __in_out_result_FieldType_ptr_FieldType_ptr {
    __copy_move_unwrap_iters_ddfc(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_backward_a017(
    __first: *mut Module,
    __last: *mut Module,
    __result: *mut Module,
) -> __in_out_result_Module_ptr_Module_ptr {
    __copy_move_unwrap_iters_5267(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_backward_c569(
    __first: *mut RecursionGroup,
    __last: *mut RecursionGroup,
    __result: *mut RecursionGroup,
) -> __in_out_result_8e86 {
    __copy_move_unwrap_iters_2ac9(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_backward_0df6(
    __first: *mut SubType,
    __last: *mut SubType,
    __result: *mut SubType,
) -> __in_out_result_SubType_ptr_SubType_ptr {
    __copy_move_unwrap_iters_f0ad(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_backward_d330(
    __first: *mut ValType,
    __last: *mut ValType,
    __result: *mut ValType,
) -> __in_out_result_ValType_ptr_ValType_ptr {
    __copy_move_unwrap_iters_2443(__first, __last, __result)
}

#[inline]
pub unsafe fn move_backward_Value_ptr_Value_ptr(
    __first: *mut Value,
    __last: *mut Value,
    __result: *mut Value,
) -> *mut Value {
    __move_backward_08bf(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn move_backward_CopyableAny_ptr_CopyableAny_ptr(
    __first: *mut CopyableAny,
    __last: *mut CopyableAny,
    __result: *mut CopyableAny,
) -> *mut CopyableAny {
    __move_backward_0d16(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn move_backward_4efd(
    __first: *mut DictionaryEntry_string,
    __last: *mut DictionaryEntry_string,
    __result: *mut DictionaryEntry_string,
) -> *mut DictionaryEntry_string {
    __move_backward_583e(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn move_backward_0e35(
    __first: *mut DictionaryEntry_vector_i32,
    __last: *mut DictionaryEntry_vector_i32,
    __result: *mut DictionaryEntry_vector_i32,
) -> *mut DictionaryEntry_vector_i32 {
    __move_backward_3b58(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn move_backward_bbc1(
    __first: *mut DictionaryEntry_vector_u8,
    __last: *mut DictionaryEntry_vector_u8,
    __result: *mut DictionaryEntry_vector_u8,
) -> *mut DictionaryEntry_vector_u8 {
    __move_backward_a21c(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn move_backward_fef1(
    __first: *mut DictionaryEntry_vector_u16,
    __last: *mut DictionaryEntry_vector_u16,
    __result: *mut DictionaryEntry_vector_u16,
) -> *mut DictionaryEntry_vector_u16 {
    __move_backward_108f(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn move_backward_FuzzTest_ptr_ptr_6763(
    __first: *mut *mut FuzzTest,
    __last: *mut *mut FuzzTest,
    __result: *mut *mut FuzzTest,
) -> *mut *mut FuzzTest {
    __move_backward_4c95(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn move_backward_Input_ptr_ptr_Input_ptr_ptr(
    __first: *mut *mut FuzzTestFuzzerImpl_Input,
    __last: *mut *mut FuzzTestFuzzerImpl_Input,
    __result: *mut *mut FuzzTestFuzzerImpl_Input,
) -> *mut *mut FuzzTestFuzzerImpl_Input {
    __move_backward_9155(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn move_backward_Edge_ptr_Edge_ptr(
    __first: *mut RegexpDFA_Edge,
    __last: *mut RegexpDFA_Edge,
    __result: *mut RegexpDFA_Edge,
) -> *mut RegexpDFA_Edge {
    __move_backward_7579(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn move_backward_b499(
    __first: *mut *mut *mut DFA_State,
    __last: *mut *mut *mut DFA_State,
    __result: *mut *mut *mut DFA_State,
) -> *mut *mut *mut DFA_State {
    __move_backward_7717(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn move_backward_Thread_ptr_ptr_Thread_ptr_ptr(
    __first: *mut *mut NFA_Thread,
    __last: *mut *mut NFA_Thread,
    __result: *mut *mut NFA_Thread,
) -> *mut *mut NFA_Thread {
    __move_backward_54cc(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn move_backward_edf7(
    __first: *mut *mut WalkState_bool,
    __last: *mut *mut WalkState_bool,
    __result: *mut *mut WalkState_bool,
) -> *mut *mut WalkState_bool {
    __move_backward_2a37(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn move_backward_2001(
    __first: *mut *mut WalkState_i32,
    __last: *mut *mut WalkState_i32,
    __result: *mut *mut WalkState_i32,
) -> *mut *mut WalkState_i32 {
    __move_backward_6557(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn move_backward_f7d2(
    __first: *mut *mut WalkState_Frag,
    __last: *mut *mut WalkState_Frag,
    __result: *mut *mut WalkState_Frag,
) -> *mut *mut WalkState_Frag {
    __move_backward_1271(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn move_backward_fffb(
    __first: *mut *mut WalkState_Info_ptr,
    __last: *mut *mut WalkState_Info_ptr,
    __result: *mut *mut WalkState_Info_ptr,
) -> *mut *mut WalkState_Info_ptr {
    __move_backward_1e54(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn move_backward_d879(
    __first: *mut *mut WalkState_Regexp_ptr,
    __last: *mut *mut WalkState_Regexp_ptr,
    __result: *mut *mut WalkState_Regexp_ptr,
) -> *mut *mut WalkState_Regexp_ptr {
    __move_backward_43dc(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn move_backward_i16_ptr_i16_ptr(__first: *mut i16, __last: *mut i16, __result: *mut i16) -> *mut i16 {
    __move_backward_3320(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn move_backward_string_view_ptr_string_view_ptr(
    __first: *mut string_view,
    __last: *mut string_view,
    __result: *mut string_view,
) -> *mut string_view {
    __move_backward_51b8(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn move_backward_u16_ptr_u16_ptr(__first: *mut u16, __last: *mut u16, __result: *mut u16) -> *mut u16 {
    __move_backward_5e16(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn move_backward_2c85(
    __first: *mut DriverActionSpec,
    __last: *mut DriverActionSpec,
    __result: *mut DriverActionSpec,
) -> *mut DriverActionSpec {
    __move_backward_e55a(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn move_backward_EdgeSpec_ptr_EdgeSpec_ptr(
    __first: *mut EdgeSpec,
    __last: *mut EdgeSpec,
    __result: *mut EdgeSpec,
) -> *mut EdgeSpec {
    __move_backward_9358(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn move_backward_6788(
    __first: *mut SourceModuleSpec,
    __last: *mut SourceModuleSpec,
    __result: *mut SourceModuleSpec,
) -> *mut SourceModuleSpec {
    __move_backward_9dd5(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn move_backward_StmtSpec_ptr_StmtSpec_ptr(
    __first: *mut StmtSpec,
    __last: *mut StmtSpec,
    __result: *mut StmtSpec,
) -> *mut StmtSpec {
    __move_backward_15d1(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn move_backward_5fb6(
    __first: *mut SyntheticModuleKind,
    __last: *mut SyntheticModuleKind,
    __result: *mut SyntheticModuleKind,
) -> *mut SyntheticModuleKind {
    __move_backward_46dd(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn move_backward_63c3(
    __first: *mut NonTrivial_i32,
    __last: *mut NonTrivial_i32,
    __result: *mut NonTrivial_i32,
) -> *mut NonTrivial_i32 {
    __move_backward_38ae(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn move_backward_5058(
    __first: *mut Handle_FixedArray,
    __last: *mut Handle_FixedArray,
    __result: *mut Handle_FixedArray,
) -> *mut Handle_FixedArray {
    __move_backward_6f62(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn move_backward_e6ea(
    __first: *mut *mut *mut FrameStateDescriptor,
    __last: *mut *mut *mut FrameStateDescriptor,
    __result: *mut *mut *mut FrameStateDescriptor,
) -> *mut *mut *mut FrameStateDescriptor {
    __move_backward_f0f7(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn move_backward_a3b4(
    __first: *mut *mut *mut Instruction,
    __last: *mut *mut *mut Instruction,
    __result: *mut *mut *mut Instruction,
) -> *mut *mut *mut Instruction {
    __move_backward_5f70(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn move_backward_3af8(
    __first: *mut *mut SnapshotTable_bool_KeyData_SnapshotData,
    __last: *mut *mut SnapshotTable_bool_KeyData_SnapshotData,
    __result: *mut *mut SnapshotTable_bool_KeyData_SnapshotData,
) -> *mut *mut SnapshotTable_bool_KeyData_SnapshotData {
    __move_backward_cc71(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn move_backward_ecca(
    __first: *mut *mut SnapshotTable_i32_Data_SnapshotData,
    __last: *mut *mut SnapshotTable_i32_Data_SnapshotData,
    __result: *mut *mut SnapshotTable_i32_Data_SnapshotData,
) -> *mut *mut SnapshotTable_i32_Data_SnapshotData {
    __move_backward_1549(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn move_backward_cabe(
    __first: *mut *mut SnapshotTable_i32_SnapshotData,
    __last: *mut *mut SnapshotTable_i32_SnapshotData,
    __result: *mut *mut SnapshotTable_i32_SnapshotData,
) -> *mut *mut SnapshotTable_i32_SnapshotData {
    __move_backward_4231(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn move_backward_30bc(
    __first: *mut *mut SnapshotTableEntry_bool_KeyData,
    __last: *mut *mut SnapshotTableEntry_bool_KeyData,
    __result: *mut *mut SnapshotTableEntry_bool_KeyData,
) -> *mut *mut SnapshotTableEntry_bool_KeyData {
    __move_backward_892d(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn move_backward_9e57(
    __first: *mut *mut SnapshotTableEntry_i32_Data,
    __last: *mut *mut SnapshotTableEntry_i32_Data,
    __result: *mut *mut SnapshotTableEntry_i32_Data,
) -> *mut *mut SnapshotTableEntry_i32_Data {
    __move_backward_40df(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn move_backward_6e2e(
    __first: *mut *mut SnapshotTableEntry_i32_NoKeyData,
    __last: *mut *mut SnapshotTableEntry_i32_NoKeyData,
    __result: *mut *mut SnapshotTableEntry_i32_NoKeyData,
) -> *mut *mut SnapshotTableEntry_i32_NoKeyData {
    __move_backward_485b(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn move_backward_FuzzBinopOp_ptr_FuzzBinopOp_ptr(
    __first: *mut FuzzBinopOp,
    __last: *mut FuzzBinopOp,
    __result: *mut FuzzBinopOp,
) -> *mut FuzzBinopOp {
    __move_backward_b591(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn move_backward_FieldType_ptr_FieldType_ptr(
    __first: *mut FieldType,
    __last: *mut FieldType,
    __result: *mut FieldType,
) -> *mut FieldType {
    __move_backward_c763(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn move_backward_Module_ptr_Module_ptr(
    __first: *mut Module,
    __last: *mut Module,
    __result: *mut Module,
) -> *mut Module {
    __move_backward_a017(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn move_backward_6a4a(
    __first: *mut RecursionGroup,
    __last: *mut RecursionGroup,
    __result: *mut RecursionGroup,
) -> *mut RecursionGroup {
    __move_backward_c569(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn move_backward_SubType_ptr_SubType_ptr(
    __first: *mut SubType,
    __last: *mut SubType,
    __result: *mut SubType,
) -> *mut SubType {
    __move_backward_0df6(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn move_backward_ValType_ptr_ValType_ptr(
    __first: *mut ValType,
    __last: *mut ValType,
    __result: *mut ValType,
) -> *mut ValType {
    __move_backward_d330(__first, __last, __result).__out_
}
