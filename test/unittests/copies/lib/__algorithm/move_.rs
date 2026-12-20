//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__algorithm/move.h

use crate::experimental::fuzztests::modules_fuzztest::{
    DriverActionSpec, EdgeSpec, SourceModuleSpec, StmtSpec, SyntheticModuleKind,
};
use crate::imports::Json_op_assign_Value_ref_527df;
use crate::lib::__algorithm::iterator_operations::_IterOps__ClassicAlgPolicy;
use crate::lib::__algorithm::move_::__move_impl__ClassicAlgPolicy;
use crate::lib::json::value::Value;
use crate::src::compiler::backend::instruction::{FrameStateDescriptor, Instruction};
use crate::src::copies::lib::__algorithm::copy_move_common::__copy_trivial_impl_u8_u8;
use crate::src::copies::lib::__algorithm::in_out_result::__in_out_result_u8_ptr_u8_ptr;
use crate::src::copies::lib::__utility::pair::pair_usize_i32;
use crate::test_::unittests::base::small_vector_unittest::NonTrivial_i32;
use crate::test_::unittests::copies::lib::__algorithm::copy_move_common::{
    __copy_move_unwrap_iters_030b, __copy_move_unwrap_iters_07a9, __copy_move_unwrap_iters_0c0e,
    __copy_move_unwrap_iters_15d7, __copy_move_unwrap_iters_1e0a, __copy_move_unwrap_iters_2272,
    __copy_move_unwrap_iters_32a2, __copy_move_unwrap_iters_53a9, __copy_move_unwrap_iters_6236,
    __copy_move_unwrap_iters_64db, __copy_move_unwrap_iters_6983, __copy_move_unwrap_iters_6d2b,
    __copy_move_unwrap_iters_7b17, __copy_move_unwrap_iters_8609, __copy_move_unwrap_iters_8680,
    __copy_move_unwrap_iters_8a2f, __copy_move_unwrap_iters_8c44, __copy_move_unwrap_iters_8cf4,
    __copy_move_unwrap_iters_9995, __copy_move_unwrap_iters_a367, __copy_move_unwrap_iters_a42f,
    __copy_move_unwrap_iters_a456, __copy_move_unwrap_iters_a94c, __copy_move_unwrap_iters_b16a,
    __copy_move_unwrap_iters_b648, __copy_move_unwrap_iters_b824, __copy_move_unwrap_iters_b8b8,
    __copy_move_unwrap_iters_b9c8, __copy_move_unwrap_iters_cc0d, __copy_move_unwrap_iters_cc66,
    __copy_move_unwrap_iters_cfca, __copy_move_unwrap_iters_d9ca, __copy_move_unwrap_iters_e1d2,
    __copy_move_unwrap_iters_efec, __copy_move_unwrap_iters_f227, __copy_move_unwrap_iters_f274,
    __copy_move_unwrap_iters_fef9, __copy_trivial_impl_12ca, __copy_trivial_impl_295f, __copy_trivial_impl_3fbd,
    __copy_trivial_impl_50dc, __copy_trivial_impl_5175, __copy_trivial_impl_8f4c,
    __copy_trivial_impl_DriverActionSpec_b61d, __copy_trivial_impl_EdgeSpec_EdgeSpec, __copy_trivial_impl_Edge_Edge,
    __copy_trivial_impl_FieldType_FieldType, __copy_trivial_impl_FuzzBinopOp_FuzzBinopOp,
    __copy_trivial_impl_FuzzTest_ptr_FuzzTest_ptr, __copy_trivial_impl_Input_ptr_Input_ptr,
    __copy_trivial_impl_SnapshotData_ptr_0f4e, __copy_trivial_impl_SnapshotData_ptr_221f,
    __copy_trivial_impl_SnapshotData_ptr_b860, __copy_trivial_impl_State_ptr_ptr_State_ptr_ptr,
    __copy_trivial_impl_StmtSpec_StmtSpec, __copy_trivial_impl_Thread_ptr_Thread_ptr,
    __copy_trivial_impl_ValType_ValType, __copy_trivial_impl_a072, __copy_trivial_impl_adc4, __copy_trivial_impl_d11b,
    __copy_trivial_impl_e54f, __copy_trivial_impl_f580, __copy_trivial_impl_u16_u16,
    __copy_trivial_impl_void_ptr_void_ptr,
};
use crate::test_::unittests::copies::lib::__algorithm::in_out_result::{
    __in_out_result_1728, __in_out_result_2420, __in_out_result_4298, __in_out_result_551b, __in_out_result_60e2,
    __in_out_result_62bd, __in_out_result_63dd, __in_out_result_6c2f, __in_out_result_8c18, __in_out_result_8e86,
    __in_out_result_9544, __in_out_result_ASTNode_ptr_ASTNode_ptr, __in_out_result_EdgeSpec_ptr_EdgeSpec_ptr,
    __in_out_result_Edge_ptr_Edge_ptr, __in_out_result_FieldType_ptr_FieldType_ptr,
    __in_out_result_FuzzBinopOp_ptr_FuzzBinopOp_ptr, __in_out_result_FuzzTest_ptr_ptr_ee9f,
    __in_out_result_Input_ptr_ptr_Input_ptr_ptr, __in_out_result_Module_ptr_Module_ptr,
    __in_out_result_StmtSpec_ptr_StmtSpec_ptr, __in_out_result_SubType_ptr_SubType_ptr,
    __in_out_result_Thread_ptr_ptr_Thread_ptr_ptr, __in_out_result_ValType_ptr_ValType_ptr,
    __in_out_result_Value_ptr_Value_ptr, __in_out_result_a59f, __in_out_result_a857, __in_out_result_b542,
    __in_out_result_bf7f, __in_out_result_d22a, __in_out_result_d3f4, __in_out_result_d6c7, __in_out_result_da32,
    __in_out_result_ecd0, __in_out_result_f209, __in_out_result_f862, __in_out_result_u16_ptr_u16_ptr,
    __in_out_result_void_ptr_ptr_void_ptr_ptr,
};
use crate::test_::unittests::copies::lib::__iterator::reverse_iterator::{
    op_ne_5c63, reverse_iterator___wrap_iter_pair_usize_i32_ptr, reverse_iterator_pair_usize_i32_ptr,
};
use crate::test_::unittests::copies::lib::__iterator::wrap_iter::__wrap_iter_pair_usize_i32_ptr;
use crate::test_::unittests::copies::src::compiler::turboshaft::snapshot_table::{
    SnapshotTableEntry_bool_KeyData, SnapshotTableEntry_i32_Data, SnapshotTableEntry_i32_NoKeyData,
    SnapshotTable_bool_KeyData_SnapshotData, SnapshotTable_i32_Data_SnapshotData, SnapshotTable_i32_SnapshotData,
};
use crate::test_::unittests::wasm::simd_cross_compiler_determinism_fuzztest::FuzzBinopOp;
use crate::test_::unittests::wasm::type_canonicalization_fuzztest::{FieldType, Module, RecursionGroup, SubType, ValType};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::in_grammar_impl::ASTNode;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::regexp_dfa::RegexpDFA_Edge;
use crate::third_party::fuzztest::src::fuzztest::internal::runtime::{FuzzTest, FuzzTestFuzzerImpl_Input};
use crate::third_party::re2::src::re2::dfa::DFA_State;
use crate::third_party::re2::src::re2::nfa::NFA_Thread;
use crate::third_party::re2::src::re2::walker::{
    WalkState_Frag, WalkState_Info_ptr, WalkState_Regexp_ptr, WalkState_bool, WalkState_i32,
};

impl __move_impl__ClassicAlgPolicy {
    #[inline]
    pub unsafe fn call_Value_ptr_Value_ptr_Value_ptr(
        self,
        mut __first: *mut Value,
        __last: *mut Value,
        mut __result: *mut Value,
    ) -> __in_out_result_Value_ptr_Value_ptr {
        while __first != __last {
            Json_op_assign_Value_ref_527df(__result, _IterOps__ClassicAlgPolicy::__iter_move_Value_ptr_ref_0(__first));
            __first = __first.add(1);
            __result = __result.add(1);
        }
        __in_out_result_Value_ptr_Value_ptr { __in_: __first, __out_: __result }
    }

    #[inline]
    pub unsafe fn call_ASTNode_ptr_2f02(
        self,
        mut __first: *mut ASTNode,
        __last: *mut ASTNode,
        mut __result: *mut ASTNode,
    ) -> __in_out_result_ASTNode_ptr_ASTNode_ptr {
        while __first != __last {
            ASTNode::grammar_op_assign_ASTNode_ref_b7920(
                __result,
                _IterOps__ClassicAlgPolicy::__iter_move_ASTNode_ptr_ref_0(__first),
            );
            __first = __first.add(1);
            __result = __result.add(1);
        }
        __in_out_result_ASTNode_ptr_ASTNode_ptr { __in_: __first, __out_: __result }
    }

    #[inline]
    pub unsafe fn call_c4ff(
        self,
        mut __first: *mut pair_usize_i32,
        __last: *mut pair_usize_i32,
        mut __result: *mut pair_usize_i32,
    ) -> __in_out_result_2420 {
        while __first != __last {
            pair_usize_i32::op_assign(
                __result,
                _IterOps__ClassicAlgPolicy::__iter_move_pair_usize_i32_ptr_ref_0(__first),
            );
            __first = __first.add(1);
            __result = __result.add(1);
        }
        __in_out_result_2420 { __in_: __first, __out_: __result }
    }

    #[inline]
    pub unsafe fn call_bc94(
        self,
        mut __first: reverse_iterator_pair_usize_i32_ptr,
        __last: reverse_iterator_pair_usize_i32_ptr,
        mut __result: reverse_iterator___wrap_iter_pair_usize_i32_ptr,
    ) -> __in_out_result_8c18 {
        while op_ne_5c63(__first, __last) {
            pair_usize_i32::op_assign(__result.op_deref(), _IterOps__ClassicAlgPolicy::__iter_move_16db(__first));
            reverse_iterator_pair_usize_i32_ptr::op_inc(&raw mut __first);
            reverse_iterator___wrap_iter_pair_usize_i32_ptr::op_inc(&raw mut __result);
        }
        __in_out_result_8c18 { __in_: __first, __out_: __result }
    }

    #[inline]
    pub unsafe fn call_d062(
        self,
        mut __first: *mut SourceModuleSpec,
        __last: *mut SourceModuleSpec,
        mut __result: *mut SourceModuleSpec,
    ) -> __in_out_result_b542 {
        while __first != __last {
            SourceModuleSpec::op_assign(
                __result,
                _IterOps__ClassicAlgPolicy::__iter_move_SourceModuleSpec_ptr_ref_0(__first),
            );
            __first = __first.add(1);
            __result = __result.add(1);
        }
        __in_out_result_b542 { __in_: __first, __out_: __result }
    }

    #[inline]
    pub unsafe fn call_f8d6(
        self,
        mut __first: *mut NonTrivial_i32,
        __last: *mut NonTrivial_i32,
        mut __result: *mut NonTrivial_i32,
    ) -> __in_out_result_551b {
        while __first != __last {
            NonTrivial_i32::local_op_assign_NonTrivial_i32_ref_1919a(
                __result,
                _IterOps__ClassicAlgPolicy::__iter_move_NonTrivial_i32_ptr_ref_0(__first),
            );
            __first = __first.add(1);
            __result = __result.add(1);
        }
        __in_out_result_551b { __in_: __first, __out_: __result }
    }

    #[inline]
    pub unsafe fn call_Module_ptr_Module_ptr_Module_ptr(
        self,
        mut __first: *mut Module,
        __last: *mut Module,
        mut __result: *mut Module,
    ) -> __in_out_result_Module_ptr_Module_ptr {
        while __first != __last {
            Module::op_assign(__result, _IterOps__ClassicAlgPolicy::__iter_move_Module_ptr_ref_0(__first));
            __first = __first.add(1);
            __result = __result.add(1);
        }
        __in_out_result_Module_ptr_Module_ptr { __in_: __first, __out_: __result }
    }

    #[inline]
    pub unsafe fn call_e3dd(
        self,
        mut __first: *mut RecursionGroup,
        __last: *mut RecursionGroup,
        mut __result: *mut RecursionGroup,
    ) -> __in_out_result_8e86 {
        while __first != __last {
            RecursionGroup::op_assign(
                __result,
                _IterOps__ClassicAlgPolicy::__iter_move_RecursionGroup_ptr_ref_0(__first),
            );
            __first = __first.add(1);
            __result = __result.add(1);
        }
        __in_out_result_8e86 { __in_: __first, __out_: __result }
    }

    #[inline]
    pub unsafe fn call_SubType_ptr_2188(
        self,
        mut __first: *mut SubType,
        __last: *mut SubType,
        mut __result: *mut SubType,
    ) -> __in_out_result_SubType_ptr_SubType_ptr {
        while __first != __last {
            SubType::op_assign(__result, _IterOps__ClassicAlgPolicy::__iter_move_SubType_ptr_ref_0(__first));
            __first = __first.add(1);
            __result = __result.add(1);
        }
        __in_out_result_SubType_ptr_SubType_ptr { __in_: __first, __out_: __result }
    }

    // At this point, the iterators have been unwrapped so any `contiguous_iterator` has been unwrapped to a pointer.
    #[inline]
    pub unsafe fn call_FuzzTest_ptr_FuzzTest_ptr_0(
        self,
        __first: *mut *mut FuzzTest,
        __last: *mut *mut FuzzTest,
        __result: *mut *mut FuzzTest,
    ) -> __in_out_result_FuzzTest_ptr_ptr_ee9f {
        __copy_trivial_impl_FuzzTest_ptr_FuzzTest_ptr(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_Input_ptr_Input_ptr_0(
        self,
        __first: *mut *mut FuzzTestFuzzerImpl_Input,
        __last: *mut *mut FuzzTestFuzzerImpl_Input,
        __result: *mut *mut FuzzTestFuzzerImpl_Input,
    ) -> __in_out_result_Input_ptr_ptr_Input_ptr_ptr {
        __copy_trivial_impl_Input_ptr_Input_ptr(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_Edge_Edge_0(
        self,
        __first: *mut RegexpDFA_Edge,
        __last: *mut RegexpDFA_Edge,
        __result: *mut RegexpDFA_Edge,
    ) -> __in_out_result_Edge_ptr_Edge_ptr {
        __copy_trivial_impl_Edge_Edge(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_State_ptr_ptr_State_ptr_ptr_0(
        self,
        __first: *mut *mut *mut DFA_State,
        __last: *mut *mut *mut DFA_State,
        __result: *mut *mut *mut DFA_State,
    ) -> __in_out_result_4298 {
        __copy_trivial_impl_State_ptr_ptr_State_ptr_ptr(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_Thread_ptr_Thread_ptr_0(
        self,
        __first: *mut *mut NFA_Thread,
        __last: *mut *mut NFA_Thread,
        __result: *mut *mut NFA_Thread,
    ) -> __in_out_result_Thread_ptr_ptr_Thread_ptr_ptr {
        __copy_trivial_impl_Thread_ptr_Thread_ptr(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_ef05(
        self,
        __first: *mut *mut WalkState_bool,
        __last: *mut *mut WalkState_bool,
        __result: *mut *mut WalkState_bool,
    ) -> __in_out_result_ecd0 {
        __copy_trivial_impl_adc4(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_a7e6(
        self,
        __first: *mut *mut WalkState_i32,
        __last: *mut *mut WalkState_i32,
        __result: *mut *mut WalkState_i32,
    ) -> __in_out_result_da32 {
        __copy_trivial_impl_3fbd(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_aedb(
        self,
        __first: *mut *mut WalkState_Frag,
        __last: *mut *mut WalkState_Frag,
        __result: *mut *mut WalkState_Frag,
    ) -> __in_out_result_bf7f {
        __copy_trivial_impl_a072(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_6e2d(
        self,
        __first: *mut *mut WalkState_Info_ptr,
        __last: *mut *mut WalkState_Info_ptr,
        __result: *mut *mut WalkState_Info_ptr,
    ) -> __in_out_result_63dd {
        __copy_trivial_impl_50dc(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_b2c9(
        self,
        __first: *mut *mut WalkState_Regexp_ptr,
        __last: *mut *mut WalkState_Regexp_ptr,
        __result: *mut *mut WalkState_Regexp_ptr,
    ) -> __in_out_result_a857 {
        __copy_trivial_impl_12ca(__first, __last, __result)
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
    pub unsafe fn call_u16_u16_0(
        self,
        __first: *mut u16,
        __last: *mut u16,
        __result: *mut u16,
    ) -> __in_out_result_u16_ptr_u16_ptr {
        __copy_trivial_impl_u16_u16(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_DriverActionSpec_f76b(
        self,
        __first: *mut DriverActionSpec,
        __last: *mut DriverActionSpec,
        __result: *mut DriverActionSpec,
    ) -> __in_out_result_f209 {
        __copy_trivial_impl_DriverActionSpec_b61d(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_EdgeSpec_EdgeSpec_0(
        self,
        __first: *mut EdgeSpec,
        __last: *mut EdgeSpec,
        __result: *mut EdgeSpec,
    ) -> __in_out_result_EdgeSpec_ptr_EdgeSpec_ptr {
        __copy_trivial_impl_EdgeSpec_EdgeSpec(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_StmtSpec_StmtSpec_0(
        self,
        __first: *mut StmtSpec,
        __last: *mut StmtSpec,
        __result: *mut StmtSpec,
    ) -> __in_out_result_StmtSpec_ptr_StmtSpec_ptr {
        __copy_trivial_impl_StmtSpec_StmtSpec(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_72b4(
        self,
        __first: *mut SyntheticModuleKind,
        __last: *mut SyntheticModuleKind,
        __result: *mut SyntheticModuleKind,
    ) -> __in_out_result_9544 {
        __copy_trivial_impl_295f(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_7a53(
        self,
        __first: *mut *mut *mut FrameStateDescriptor,
        __last: *mut *mut *mut FrameStateDescriptor,
        __result: *mut *mut *mut FrameStateDescriptor,
    ) -> __in_out_result_6c2f {
        __copy_trivial_impl_8f4c(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_8d61(
        self,
        __first: *mut *mut *mut Instruction,
        __last: *mut *mut *mut Instruction,
        __result: *mut *mut *mut Instruction,
    ) -> __in_out_result_1728 {
        __copy_trivial_impl_e54f(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_SnapshotData_ptr_4c84(
        self,
        __first: *mut *mut SnapshotTable_bool_KeyData_SnapshotData,
        __last: *mut *mut SnapshotTable_bool_KeyData_SnapshotData,
        __result: *mut *mut SnapshotTable_bool_KeyData_SnapshotData,
    ) -> __in_out_result_62bd {
        __copy_trivial_impl_SnapshotData_ptr_0f4e(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_SnapshotData_ptr_d28e(
        self,
        __first: *mut *mut SnapshotTable_i32_Data_SnapshotData,
        __last: *mut *mut SnapshotTable_i32_Data_SnapshotData,
        __result: *mut *mut SnapshotTable_i32_Data_SnapshotData,
    ) -> __in_out_result_60e2 {
        __copy_trivial_impl_SnapshotData_ptr_221f(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_SnapshotData_ptr_ed11(
        self,
        __first: *mut *mut SnapshotTable_i32_SnapshotData,
        __last: *mut *mut SnapshotTable_i32_SnapshotData,
        __result: *mut *mut SnapshotTable_i32_SnapshotData,
    ) -> __in_out_result_d6c7 {
        __copy_trivial_impl_SnapshotData_ptr_b860(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_b7ee(
        self,
        __first: *mut *mut SnapshotTableEntry_bool_KeyData,
        __last: *mut *mut SnapshotTableEntry_bool_KeyData,
        __result: *mut *mut SnapshotTableEntry_bool_KeyData,
    ) -> __in_out_result_a59f {
        __copy_trivial_impl_f580(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_7d99(
        self,
        __first: *mut *mut SnapshotTableEntry_i32_Data,
        __last: *mut *mut SnapshotTableEntry_i32_Data,
        __result: *mut *mut SnapshotTableEntry_i32_Data,
    ) -> __in_out_result_f862 {
        __copy_trivial_impl_d11b(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_4907(
        self,
        __first: *mut *mut SnapshotTableEntry_i32_NoKeyData,
        __last: *mut *mut SnapshotTableEntry_i32_NoKeyData,
        __result: *mut *mut SnapshotTableEntry_i32_NoKeyData,
    ) -> __in_out_result_d3f4 {
        __copy_trivial_impl_5175(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_FuzzBinopOp_FuzzBinopOp_0(
        self,
        __first: *mut FuzzBinopOp,
        __last: *mut FuzzBinopOp,
        __result: *mut FuzzBinopOp,
    ) -> __in_out_result_FuzzBinopOp_ptr_FuzzBinopOp_ptr {
        __copy_trivial_impl_FuzzBinopOp_FuzzBinopOp(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_FieldType_FieldType_0(
        self,
        __first: *mut FieldType,
        __last: *mut FieldType,
        __result: *mut FieldType,
    ) -> __in_out_result_FieldType_ptr_FieldType_ptr {
        __copy_trivial_impl_FieldType_FieldType(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_ValType_ValType_0(
        self,
        __first: *mut ValType,
        __last: *mut ValType,
        __result: *mut ValType,
    ) -> __in_out_result_ValType_ptr_ValType_ptr {
        __copy_trivial_impl_ValType_ValType(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_void_ptr_void_ptr_0(
        self,
        __first: *mut *mut rt::c_void,
        __last: *mut *mut rt::c_void,
        __result: *mut *mut rt::c_void,
    ) -> __in_out_result_void_ptr_ptr_void_ptr_ptr {
        __copy_trivial_impl_void_ptr_void_ptr(__first, __last, __result)
    }
}

#[inline]
pub unsafe fn __move_25df(
    __first: *mut Value,
    __last: *mut Value,
    __result: *mut Value,
) -> __in_out_result_Value_ptr_Value_ptr {
    __copy_move_unwrap_iters_cc0d(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_4796(
    __first: *mut *mut FuzzTest,
    __last: *mut *mut FuzzTest,
    __result: *mut *mut FuzzTest,
) -> __in_out_result_FuzzTest_ptr_ptr_ee9f {
    __copy_move_unwrap_iters_2272(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_70f8(
    __first: *mut *mut FuzzTestFuzzerImpl_Input,
    __last: *mut *mut FuzzTestFuzzerImpl_Input,
    __result: *mut *mut FuzzTestFuzzerImpl_Input,
) -> __in_out_result_Input_ptr_ptr_Input_ptr_ptr {
    __copy_move_unwrap_iters_07a9(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_06aa(
    __first: *mut RegexpDFA_Edge,
    __last: *mut RegexpDFA_Edge,
    __result: *mut RegexpDFA_Edge,
) -> __in_out_result_Edge_ptr_Edge_ptr {
    __copy_move_unwrap_iters_e1d2(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_4cb0(
    __first: *mut ASTNode,
    __last: *mut ASTNode,
    __result: *mut ASTNode,
) -> __in_out_result_ASTNode_ptr_ASTNode_ptr {
    __copy_move_unwrap_iters_030b(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_e6ca(
    __first: *mut *mut *mut DFA_State,
    __last: *mut *mut *mut DFA_State,
    __result: *mut *mut *mut DFA_State,
) -> __in_out_result_4298 {
    __copy_move_unwrap_iters_b8b8(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_7bf0(
    __first: *mut *mut NFA_Thread,
    __last: *mut *mut NFA_Thread,
    __result: *mut *mut NFA_Thread,
) -> __in_out_result_Thread_ptr_ptr_Thread_ptr_ptr {
    __copy_move_unwrap_iters_fef9(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_314e(
    __first: *mut *mut WalkState_bool,
    __last: *mut *mut WalkState_bool,
    __result: *mut *mut WalkState_bool,
) -> __in_out_result_ecd0 {
    __copy_move_unwrap_iters_53a9(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_22e5(
    __first: *mut *mut WalkState_i32,
    __last: *mut *mut WalkState_i32,
    __result: *mut *mut WalkState_i32,
) -> __in_out_result_da32 {
    __copy_move_unwrap_iters_a94c(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_8252(
    __first: *mut *mut WalkState_Frag,
    __last: *mut *mut WalkState_Frag,
    __result: *mut *mut WalkState_Frag,
) -> __in_out_result_bf7f {
    __copy_move_unwrap_iters_1e0a(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_ed31(
    __first: *mut *mut WalkState_Info_ptr,
    __last: *mut *mut WalkState_Info_ptr,
    __result: *mut *mut WalkState_Info_ptr,
) -> __in_out_result_63dd {
    __copy_move_unwrap_iters_b824(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_98fc(
    __first: *mut *mut WalkState_Regexp_ptr,
    __last: *mut *mut WalkState_Regexp_ptr,
    __result: *mut *mut WalkState_Regexp_ptr,
) -> __in_out_result_a857 {
    __copy_move_unwrap_iters_8a2f(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_962a(
    __first: *mut pair_usize_i32,
    __last: *mut pair_usize_i32,
    __result: __wrap_iter_pair_usize_i32_ptr,
) -> __in_out_result_d22a {
    __copy_move_unwrap_iters_6236(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_3279(
    __first: reverse_iterator_pair_usize_i32_ptr,
    __last: reverse_iterator_pair_usize_i32_ptr,
    __result: reverse_iterator___wrap_iter_pair_usize_i32_ptr,
) -> __in_out_result_8c18 {
    __copy_move_unwrap_iters_7b17(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_8adb(__first: *mut u8, __last: *mut u8, __result: *mut u8) -> __in_out_result_u8_ptr_u8_ptr {
    __copy_move_unwrap_iters_6983(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_a50f(__first: *mut u16, __last: *mut u16, __result: *mut u16) -> __in_out_result_u16_ptr_u16_ptr {
    __copy_move_unwrap_iters_f274(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_04dd(
    __first: *mut DriverActionSpec,
    __last: *mut DriverActionSpec,
    __result: *mut DriverActionSpec,
) -> __in_out_result_f209 {
    __copy_move_unwrap_iters_9995(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_004b(
    __first: *mut EdgeSpec,
    __last: *mut EdgeSpec,
    __result: *mut EdgeSpec,
) -> __in_out_result_EdgeSpec_ptr_EdgeSpec_ptr {
    __copy_move_unwrap_iters_f227(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_5596(
    __first: *mut SourceModuleSpec,
    __last: *mut SourceModuleSpec,
    __result: *mut SourceModuleSpec,
) -> __in_out_result_b542 {
    __copy_move_unwrap_iters_b16a(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_7fdb(
    __first: *mut StmtSpec,
    __last: *mut StmtSpec,
    __result: *mut StmtSpec,
) -> __in_out_result_StmtSpec_ptr_StmtSpec_ptr {
    __copy_move_unwrap_iters_64db(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_1b40(
    __first: *mut SyntheticModuleKind,
    __last: *mut SyntheticModuleKind,
    __result: *mut SyntheticModuleKind,
) -> __in_out_result_9544 {
    __copy_move_unwrap_iters_b648(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_6898(
    __first: *mut NonTrivial_i32,
    __last: *mut NonTrivial_i32,
    __result: *mut NonTrivial_i32,
) -> __in_out_result_551b {
    __copy_move_unwrap_iters_8609(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_3b91(
    __first: *mut *mut *mut FrameStateDescriptor,
    __last: *mut *mut *mut FrameStateDescriptor,
    __result: *mut *mut *mut FrameStateDescriptor,
) -> __in_out_result_6c2f {
    __copy_move_unwrap_iters_8c44(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_cd38(
    __first: *mut *mut *mut Instruction,
    __last: *mut *mut *mut Instruction,
    __result: *mut *mut *mut Instruction,
) -> __in_out_result_1728 {
    __copy_move_unwrap_iters_0c0e(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_ea8f(
    __first: *mut *mut SnapshotTable_bool_KeyData_SnapshotData,
    __last: *mut *mut SnapshotTable_bool_KeyData_SnapshotData,
    __result: *mut *mut SnapshotTable_bool_KeyData_SnapshotData,
) -> __in_out_result_62bd {
    __copy_move_unwrap_iters_8680(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_b92c(
    __first: *mut *mut SnapshotTable_i32_Data_SnapshotData,
    __last: *mut *mut SnapshotTable_i32_Data_SnapshotData,
    __result: *mut *mut SnapshotTable_i32_Data_SnapshotData,
) -> __in_out_result_60e2 {
    __copy_move_unwrap_iters_a367(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_f35c(
    __first: *mut *mut SnapshotTable_i32_SnapshotData,
    __last: *mut *mut SnapshotTable_i32_SnapshotData,
    __result: *mut *mut SnapshotTable_i32_SnapshotData,
) -> __in_out_result_d6c7 {
    __copy_move_unwrap_iters_15d7(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_3f7a(
    __first: *mut *mut SnapshotTableEntry_bool_KeyData,
    __last: *mut *mut SnapshotTableEntry_bool_KeyData,
    __result: *mut *mut SnapshotTableEntry_bool_KeyData,
) -> __in_out_result_a59f {
    __copy_move_unwrap_iters_a42f(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_c10a(
    __first: *mut *mut SnapshotTableEntry_i32_Data,
    __last: *mut *mut SnapshotTableEntry_i32_Data,
    __result: *mut *mut SnapshotTableEntry_i32_Data,
) -> __in_out_result_f862 {
    __copy_move_unwrap_iters_efec(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_7119(
    __first: *mut *mut SnapshotTableEntry_i32_NoKeyData,
    __last: *mut *mut SnapshotTableEntry_i32_NoKeyData,
    __result: *mut *mut SnapshotTableEntry_i32_NoKeyData,
) -> __in_out_result_d3f4 {
    __copy_move_unwrap_iters_6d2b(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_c259(
    __first: *mut FuzzBinopOp,
    __last: *mut FuzzBinopOp,
    __result: *mut FuzzBinopOp,
) -> __in_out_result_FuzzBinopOp_ptr_FuzzBinopOp_ptr {
    __copy_move_unwrap_iters_cfca(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_f6d6(
    __first: *mut FieldType,
    __last: *mut FieldType,
    __result: *mut FieldType,
) -> __in_out_result_FieldType_ptr_FieldType_ptr {
    __copy_move_unwrap_iters_d9ca(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_dda2(
    __first: *mut Module,
    __last: *mut Module,
    __result: *mut Module,
) -> __in_out_result_Module_ptr_Module_ptr {
    __copy_move_unwrap_iters_b9c8(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_2899(
    __first: *mut RecursionGroup,
    __last: *mut RecursionGroup,
    __result: *mut RecursionGroup,
) -> __in_out_result_8e86 {
    __copy_move_unwrap_iters_cc66(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_7da5(
    __first: *mut SubType,
    __last: *mut SubType,
    __result: *mut SubType,
) -> __in_out_result_SubType_ptr_SubType_ptr {
    __copy_move_unwrap_iters_32a2(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_2710(
    __first: *mut ValType,
    __last: *mut ValType,
    __result: *mut ValType,
) -> __in_out_result_ValType_ptr_ValType_ptr {
    __copy_move_unwrap_iters_8cf4(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_ec0b(
    __first: *mut *mut rt::c_void,
    __last: *mut *mut rt::c_void,
    __result: *mut *mut rt::c_void,
) -> __in_out_result_void_ptr_ptr_void_ptr_ptr {
    __copy_move_unwrap_iters_a456(__first, __last, __result)
}

#[inline]
pub unsafe fn move__Value_ptr_Value_ptr(__first: *mut Value, __last: *mut Value, __result: *mut Value) -> *mut Value {
    __move_25df(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn move__FuzzTest_ptr_ptr_7dd6(
    __first: *mut *mut FuzzTest,
    __last: *mut *mut FuzzTest,
    __result: *mut *mut FuzzTest,
) -> *mut *mut FuzzTest {
    __move_4796(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn move__Input_ptr_ptr_Input_ptr_ptr(
    __first: *mut *mut FuzzTestFuzzerImpl_Input,
    __last: *mut *mut FuzzTestFuzzerImpl_Input,
    __result: *mut *mut FuzzTestFuzzerImpl_Input,
) -> *mut *mut FuzzTestFuzzerImpl_Input {
    __move_70f8(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn move__Edge_ptr_Edge_ptr(
    __first: *mut RegexpDFA_Edge,
    __last: *mut RegexpDFA_Edge,
    __result: *mut RegexpDFA_Edge,
) -> *mut RegexpDFA_Edge {
    __move_06aa(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn move__ASTNode_ptr_ASTNode_ptr(
    __first: *mut ASTNode,
    __last: *mut ASTNode,
    __result: *mut ASTNode,
) -> *mut ASTNode {
    __move_4cb0(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn move__1116(
    __first: *mut *mut *mut DFA_State,
    __last: *mut *mut *mut DFA_State,
    __result: *mut *mut *mut DFA_State,
) -> *mut *mut *mut DFA_State {
    __move_e6ca(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn move__Thread_ptr_ptr_Thread_ptr_ptr(
    __first: *mut *mut NFA_Thread,
    __last: *mut *mut NFA_Thread,
    __result: *mut *mut NFA_Thread,
) -> *mut *mut NFA_Thread {
    __move_7bf0(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn move__4786(
    __first: *mut *mut WalkState_bool,
    __last: *mut *mut WalkState_bool,
    __result: *mut *mut WalkState_bool,
) -> *mut *mut WalkState_bool {
    __move_314e(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn move__b66d(
    __first: *mut *mut WalkState_i32,
    __last: *mut *mut WalkState_i32,
    __result: *mut *mut WalkState_i32,
) -> *mut *mut WalkState_i32 {
    __move_22e5(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn move__2cdb(
    __first: *mut *mut WalkState_Frag,
    __last: *mut *mut WalkState_Frag,
    __result: *mut *mut WalkState_Frag,
) -> *mut *mut WalkState_Frag {
    __move_8252(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn move__4fba(
    __first: *mut *mut WalkState_Info_ptr,
    __last: *mut *mut WalkState_Info_ptr,
    __result: *mut *mut WalkState_Info_ptr,
) -> *mut *mut WalkState_Info_ptr {
    __move_ed31(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn move__acc3(
    __first: *mut *mut WalkState_Regexp_ptr,
    __last: *mut *mut WalkState_Regexp_ptr,
    __result: *mut *mut WalkState_Regexp_ptr,
) -> *mut *mut WalkState_Regexp_ptr {
    __move_98fc(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn move__u8_ptr_u8_ptr(__first: *mut u8, __last: *mut u8, __result: *mut u8) -> *mut u8 {
    __move_8adb(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn move__u16_ptr_u16_ptr(__first: *mut u16, __last: *mut u16, __result: *mut u16) -> *mut u16 {
    __move_a50f(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn move__7aec(
    __first: *mut DriverActionSpec,
    __last: *mut DriverActionSpec,
    __result: *mut DriverActionSpec,
) -> *mut DriverActionSpec {
    __move_04dd(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn move__EdgeSpec_ptr_EdgeSpec_ptr(
    __first: *mut EdgeSpec,
    __last: *mut EdgeSpec,
    __result: *mut EdgeSpec,
) -> *mut EdgeSpec {
    __move_004b(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn move__600d(
    __first: *mut SourceModuleSpec,
    __last: *mut SourceModuleSpec,
    __result: *mut SourceModuleSpec,
) -> *mut SourceModuleSpec {
    __move_5596(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn move__StmtSpec_ptr_StmtSpec_ptr(
    __first: *mut StmtSpec,
    __last: *mut StmtSpec,
    __result: *mut StmtSpec,
) -> *mut StmtSpec {
    __move_7fdb(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn move__e533(
    __first: *mut SyntheticModuleKind,
    __last: *mut SyntheticModuleKind,
    __result: *mut SyntheticModuleKind,
) -> *mut SyntheticModuleKind {
    __move_1b40(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn move__49fa(
    __first: *mut NonTrivial_i32,
    __last: *mut NonTrivial_i32,
    __result: *mut NonTrivial_i32,
) -> *mut NonTrivial_i32 {
    __move_6898(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn move__e4aa(
    __first: *mut *mut *mut FrameStateDescriptor,
    __last: *mut *mut *mut FrameStateDescriptor,
    __result: *mut *mut *mut FrameStateDescriptor,
) -> *mut *mut *mut FrameStateDescriptor {
    __move_3b91(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn move__cf39(
    __first: *mut *mut *mut Instruction,
    __last: *mut *mut *mut Instruction,
    __result: *mut *mut *mut Instruction,
) -> *mut *mut *mut Instruction {
    __move_cd38(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn move__2685(
    __first: *mut *mut SnapshotTable_bool_KeyData_SnapshotData,
    __last: *mut *mut SnapshotTable_bool_KeyData_SnapshotData,
    __result: *mut *mut SnapshotTable_bool_KeyData_SnapshotData,
) -> *mut *mut SnapshotTable_bool_KeyData_SnapshotData {
    __move_ea8f(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn move__553d(
    __first: *mut *mut SnapshotTable_i32_Data_SnapshotData,
    __last: *mut *mut SnapshotTable_i32_Data_SnapshotData,
    __result: *mut *mut SnapshotTable_i32_Data_SnapshotData,
) -> *mut *mut SnapshotTable_i32_Data_SnapshotData {
    __move_b92c(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn move__e0ca(
    __first: *mut *mut SnapshotTable_i32_SnapshotData,
    __last: *mut *mut SnapshotTable_i32_SnapshotData,
    __result: *mut *mut SnapshotTable_i32_SnapshotData,
) -> *mut *mut SnapshotTable_i32_SnapshotData {
    __move_f35c(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn move__b11a(
    __first: *mut *mut SnapshotTableEntry_bool_KeyData,
    __last: *mut *mut SnapshotTableEntry_bool_KeyData,
    __result: *mut *mut SnapshotTableEntry_bool_KeyData,
) -> *mut *mut SnapshotTableEntry_bool_KeyData {
    __move_3f7a(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn move__eb69(
    __first: *mut *mut SnapshotTableEntry_i32_Data,
    __last: *mut *mut SnapshotTableEntry_i32_Data,
    __result: *mut *mut SnapshotTableEntry_i32_Data,
) -> *mut *mut SnapshotTableEntry_i32_Data {
    __move_c10a(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn move__1751(
    __first: *mut *mut SnapshotTableEntry_i32_NoKeyData,
    __last: *mut *mut SnapshotTableEntry_i32_NoKeyData,
    __result: *mut *mut SnapshotTableEntry_i32_NoKeyData,
) -> *mut *mut SnapshotTableEntry_i32_NoKeyData {
    __move_7119(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn move__FuzzBinopOp_ptr_FuzzBinopOp_ptr(
    __first: *mut FuzzBinopOp,
    __last: *mut FuzzBinopOp,
    __result: *mut FuzzBinopOp,
) -> *mut FuzzBinopOp {
    __move_c259(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn move__FieldType_ptr_FieldType_ptr(
    __first: *mut FieldType,
    __last: *mut FieldType,
    __result: *mut FieldType,
) -> *mut FieldType {
    __move_f6d6(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn move__Module_ptr_Module_ptr(
    __first: *mut Module,
    __last: *mut Module,
    __result: *mut Module,
) -> *mut Module {
    __move_dda2(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn move__c576(
    __first: *mut RecursionGroup,
    __last: *mut RecursionGroup,
    __result: *mut RecursionGroup,
) -> *mut RecursionGroup {
    __move_2899(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn move__SubType_ptr_SubType_ptr(
    __first: *mut SubType,
    __last: *mut SubType,
    __result: *mut SubType,
) -> *mut SubType {
    __move_7da5(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn move__ValType_ptr_ValType_ptr(
    __first: *mut ValType,
    __last: *mut ValType,
    __result: *mut ValType,
) -> *mut ValType {
    __move_2710(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn move__void_ptr_ptr_void_ptr_ptr(
    __first: *mut *mut rt::c_void,
    __last: *mut *mut rt::c_void,
    __result: *mut *mut rt::c_void,
) -> *mut *mut rt::c_void {
    __move_ec0b(__first, __last, __result).__out_
}
