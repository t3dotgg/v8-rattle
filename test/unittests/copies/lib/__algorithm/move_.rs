//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__algorithm/move.h

use crate::experimental::fuzztests::modules_fuzztest::SourceModuleSpec;
use crate::imports::Json_op_assign_Value_ref_527df;
use crate::lib::__algorithm::in_out_result::__in_out_result;
use crate::lib::__algorithm::iterator_operations::_IterOps__ClassicAlgPolicy;
use crate::lib::__algorithm::move_::__move_impl__ClassicAlgPolicy;
use crate::lib::json::value::Value;
use crate::test_::unittests::base::small_vector_unittest::NonTrivial_i32;
use crate::test_::unittests::copies::lib::__algorithm::copy_move_common::{
    __copy_move_unwrap_iters_030b, __copy_move_unwrap_iters_32a2, __copy_move_unwrap_iters_8609,
    __copy_move_unwrap_iters_b16a, __copy_move_unwrap_iters_b9c8, __copy_move_unwrap_iters_cc0d,
    __copy_move_unwrap_iters_cc66,
};
use crate::test_::unittests::wasm::type_canonicalization_fuzztest::{Module, RecursionGroup, SubType};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::in_grammar_impl::ASTNode;

impl __move_impl__ClassicAlgPolicy {
    #[inline]
    pub unsafe fn call_Value_ptr_Value_ptr_Value_ptr(
        self,
        mut __first: *mut Value,
        __last: *mut Value,
        mut __result: *mut Value,
    ) -> __in_out_result<*mut Value, *mut Value> {
        while __first != __last {
            Json_op_assign_Value_ref_527df(
                __result,
                _IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<Value>(__first),
            );
            __first = __first.add(1);
            __result = __result.add(1);
        }
        __in_out_result::<*mut Value, *mut Value> { __in_: __first, __out_: __result }
    }

    #[inline]
    pub unsafe fn call_ASTNode_ptr_2f02(
        self,
        mut __first: *mut ASTNode,
        __last: *mut ASTNode,
        mut __result: *mut ASTNode,
    ) -> __in_out_result<*mut ASTNode, *mut ASTNode> {
        while __first != __last {
            ASTNode::grammar_op_assign_ASTNode_ref_b7920(
                __result,
                _IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<ASTNode>(__first),
            );
            __first = __first.add(1);
            __result = __result.add(1);
        }
        __in_out_result::<*mut ASTNode, *mut ASTNode> { __in_: __first, __out_: __result }
    }

    #[inline]
    pub unsafe fn call_d062(
        self,
        mut __first: *mut SourceModuleSpec,
        __last: *mut SourceModuleSpec,
        mut __result: *mut SourceModuleSpec,
    ) -> __in_out_result<*mut SourceModuleSpec, *mut SourceModuleSpec> {
        while __first != __last {
            SourceModuleSpec::op_assign(
                __result,
                _IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<SourceModuleSpec>(__first),
            );
            __first = __first.add(1);
            __result = __result.add(1);
        }
        __in_out_result::<*mut SourceModuleSpec, *mut SourceModuleSpec> { __in_: __first, __out_: __result }
    }

    #[inline]
    pub unsafe fn call_f8d6(
        self,
        mut __first: *mut NonTrivial_i32,
        __last: *mut NonTrivial_i32,
        mut __result: *mut NonTrivial_i32,
    ) -> __in_out_result<*mut NonTrivial_i32, *mut NonTrivial_i32> {
        while __first != __last {
            NonTrivial_i32::local_op_assign_NonTrivial_i32_ref_1919a(
                __result,
                _IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<NonTrivial_i32>(__first),
            );
            __first = __first.add(1);
            __result = __result.add(1);
        }
        __in_out_result::<*mut NonTrivial_i32, *mut NonTrivial_i32> { __in_: __first, __out_: __result }
    }

    #[inline]
    pub unsafe fn call_Module_ptr_Module_ptr_Module_ptr(
        self,
        mut __first: *mut Module,
        __last: *mut Module,
        mut __result: *mut Module,
    ) -> __in_out_result<*mut Module, *mut Module> {
        while __first != __last {
            Module::op_assign(__result, _IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<Module>(__first));
            __first = __first.add(1);
            __result = __result.add(1);
        }
        __in_out_result::<*mut Module, *mut Module> { __in_: __first, __out_: __result }
    }

    #[inline]
    pub unsafe fn call_e3dd(
        self,
        mut __first: *mut RecursionGroup,
        __last: *mut RecursionGroup,
        mut __result: *mut RecursionGroup,
    ) -> __in_out_result<*mut RecursionGroup, *mut RecursionGroup> {
        while __first != __last {
            RecursionGroup::op_assign(
                __result,
                _IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<RecursionGroup>(__first),
            );
            __first = __first.add(1);
            __result = __result.add(1);
        }
        __in_out_result::<*mut RecursionGroup, *mut RecursionGroup> { __in_: __first, __out_: __result }
    }

    #[inline]
    pub unsafe fn call_SubType_ptr_2188(
        self,
        mut __first: *mut SubType,
        __last: *mut SubType,
        mut __result: *mut SubType,
    ) -> __in_out_result<*mut SubType, *mut SubType> {
        while __first != __last {
            SubType::op_assign(__result, _IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<SubType>(__first));
            __first = __first.add(1);
            __result = __result.add(1);
        }
        __in_out_result::<*mut SubType, *mut SubType> { __in_: __first, __out_: __result }
    }
}

#[inline]
pub unsafe fn __move_25df(
    __first: *mut Value,
    __last: *mut Value,
    __result: *mut Value,
) -> __in_out_result<*mut Value, *mut Value> {
    __copy_move_unwrap_iters_cc0d(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_4cb0(
    __first: *mut ASTNode,
    __last: *mut ASTNode,
    __result: *mut ASTNode,
) -> __in_out_result<*mut ASTNode, *mut ASTNode> {
    __copy_move_unwrap_iters_030b(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_5596(
    __first: *mut SourceModuleSpec,
    __last: *mut SourceModuleSpec,
    __result: *mut SourceModuleSpec,
) -> __in_out_result<*mut SourceModuleSpec, *mut SourceModuleSpec> {
    __copy_move_unwrap_iters_b16a(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_6898(
    __first: *mut NonTrivial_i32,
    __last: *mut NonTrivial_i32,
    __result: *mut NonTrivial_i32,
) -> __in_out_result<*mut NonTrivial_i32, *mut NonTrivial_i32> {
    __copy_move_unwrap_iters_8609(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_dda2(
    __first: *mut Module,
    __last: *mut Module,
    __result: *mut Module,
) -> __in_out_result<*mut Module, *mut Module> {
    __copy_move_unwrap_iters_b9c8(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_2899(
    __first: *mut RecursionGroup,
    __last: *mut RecursionGroup,
    __result: *mut RecursionGroup,
) -> __in_out_result<*mut RecursionGroup, *mut RecursionGroup> {
    __copy_move_unwrap_iters_cc66(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_7da5(
    __first: *mut SubType,
    __last: *mut SubType,
    __result: *mut SubType,
) -> __in_out_result<*mut SubType, *mut SubType> {
    __copy_move_unwrap_iters_32a2(__first, __last, __result)
}

#[inline]
pub unsafe fn move__Value_ptr_Value_ptr(__first: *mut Value, __last: *mut Value, __result: *mut Value) -> *mut Value {
    __move_25df(__first, __last, __result).__out_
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
pub unsafe fn move__600d(
    __first: *mut SourceModuleSpec,
    __last: *mut SourceModuleSpec,
    __result: *mut SourceModuleSpec,
) -> *mut SourceModuleSpec {
    __move_5596(__first, __last, __result).__out_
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
