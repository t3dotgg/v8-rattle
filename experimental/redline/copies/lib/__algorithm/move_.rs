//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__algorithm/move.h

use crate::experimental::redline::copies::lib::__algorithm::copy_move_common::{
    __copy_move_unwrap_iters_1017, __copy_move_unwrap_iters_196e, __copy_move_unwrap_iters_1eb4,
    __copy_move_unwrap_iters_2878, __copy_move_unwrap_iters_3beb, __copy_move_unwrap_iters_4c5d,
    __copy_move_unwrap_iters_4e97, __copy_move_unwrap_iters_55ab, __copy_move_unwrap_iters_5874,
    __copy_move_unwrap_iters_67c1, __copy_move_unwrap_iters_6978, __copy_move_unwrap_iters_871f,
    __copy_move_unwrap_iters_8a0a, __copy_move_unwrap_iters_b85b, __copy_move_unwrap_iters_bb05,
    __copy_move_unwrap_iters_e83e, __copy_move_unwrap_iters_f6e1, __copy_move_unwrap_iters_f8ba,
    __copy_trivial_impl_6f0f, __copy_trivial_impl_Binding_ptr_Binding_ptr,
    __copy_trivial_impl_BuiltinFunction_BuiltinFunction, __copy_trivial_impl_Expression_ptr_Expression_ptr,
    __copy_trivial_impl_Node_ptr_Node_ptr, __copy_trivial_impl_PrivateName_PrivateName,
    __copy_trivial_impl_Scope_ptr_Scope_ptr, __copy_trivial_impl_Statement_ptr_Statement_ptr,
    __copy_trivial_impl_SwitchCase_ptr_SwitchCase_ptr, __copy_trivial_impl_Variable_Variable, __copy_trivial_impl_bb50,
    __copy_trivial_impl_fe16, __copy_trivial_impl_string_ptr_string_ptr,
};
use crate::experimental::redline::copies::lib::__algorithm::in_out_result::{
    __in_out_result_0c44, __in_out_result_2a7f, __in_out_result_2dba, __in_out_result_2ffd, __in_out_result_44b9,
    __in_out_result_6831, __in_out_result_91fa, __in_out_result_97b2, __in_out_result_Binding_ptr_ptr_Binding_ptr_ptr,
    __in_out_result_Node_ptr_ptr_Node_ptr_ptr, __in_out_result_PrivateName_ptr_PrivateName_ptr,
    __in_out_result_Scope_ptr_ptr_Scope_ptr_ptr, __in_out_result_Variable_ptr_Variable_ptr,
    __in_out_result_Variable_ptr_ptr_a1bf, __in_out_result_b3f3, __in_out_result_d36b, __in_out_result_deae,
    __in_out_result_u32_ptr___wrap_iter_u32_ptr,
};
use crate::experimental::redline::copies::lib::__iterator::reverse_iterator::{
    op_ne_a3b7, op_ne_u32_ptr_u32_ptr, reverse_iterator_5dc6, reverse_iterator___wrap_iter_u32_ptr,
    reverse_iterator_pair_Slot_Statement_ptr_ptr, reverse_iterator_u32_ptr,
};
use crate::experimental::redline::copies::lib::__iterator::wrap_iter::__wrap_iter_pair_Slot_Statement_ptr_ptr;
use crate::experimental::redline::copies::lib::__utility::pair::pair_Slot_Statement_ptr;
use crate::experimental::redline::copies::lib::__vector::vector::vector_ArgSpec;
use crate::experimental::redline::core_::builder::{PrivateName, Variable};
use crate::experimental::redline::core_::environment::BuiltinFunction;
use crate::experimental::redline::fast::ast::{Expression, Node, Statement, SwitchCase, VariableDeclarator};
use crate::experimental::redline::fast::scope::{Binding, Scope};
use crate::lib::__algorithm::in_out_result::__in_out_result_string_ptr_ptr_string_ptr_ptr;
use crate::lib::__algorithm::iterator_operations::_IterOps__ClassicAlgPolicy;
use crate::lib::__algorithm::move_::__move_impl__ClassicAlgPolicy;
use crate::lib::string::string;
use crate::src::copies::lib::__iterator::wrap_iter::__wrap_iter_u32_ptr;

impl __move_impl__ClassicAlgPolicy {
    #[inline]
    pub unsafe fn call_4f1f(
        self,
        mut __first: *mut pair_Slot_Statement_ptr,
        __last: *mut pair_Slot_Statement_ptr,
        mut __result: *mut pair_Slot_Statement_ptr,
    ) -> __in_out_result_2ffd {
        while __first != __last {
            pair_Slot_Statement_ptr::op_assign(__result, _IterOps__ClassicAlgPolicy::__iter_move_29b2(__first));
            __first = __first.add(1);
            __result = __result.add(1);
        }
        __in_out_result_2ffd { __in_: __first, __out_: __result }
    }

    #[inline]
    pub unsafe fn call_b49c(
        self,
        mut __first: reverse_iterator_pair_Slot_Statement_ptr_ptr,
        __last: reverse_iterator_pair_Slot_Statement_ptr_ptr,
        mut __result: reverse_iterator_5dc6,
    ) -> __in_out_result_deae {
        while op_ne_a3b7(__first, __last) {
            pair_Slot_Statement_ptr::op_assign(
                __result.op_deref(),
                _IterOps__ClassicAlgPolicy::__iter_move_4bcf(__first),
            );
            reverse_iterator_pair_Slot_Statement_ptr_ptr::op_inc(&raw mut __first);
            reverse_iterator_5dc6::op_inc(&raw mut __result);
        }
        __in_out_result_deae { __in_: __first, __out_: __result }
    }

    #[inline]
    pub unsafe fn call_80b7(
        self,
        mut __first: reverse_iterator_u32_ptr,
        __last: reverse_iterator_u32_ptr,
        mut __result: reverse_iterator___wrap_iter_u32_ptr,
    ) -> __in_out_result_91fa {
        while op_ne_u32_ptr_u32_ptr(__first, __last) {
            *__result.op_deref() = *_IterOps__ClassicAlgPolicy::__iter_move_reverse_iterator_u32_ptr_ref_0(__first);
            reverse_iterator_u32_ptr::op_inc(&raw mut __first);
            reverse_iterator___wrap_iter_u32_ptr::op_inc(&raw mut __result);
        }
        __in_out_result_91fa { __in_: __first, __out_: __result }
    }

    // At this point, the iterators have been unwrapped so any `contiguous_iterator` has been unwrapped to a pointer.
    #[inline]
    pub unsafe fn call_552a(
        self,
        __first: *mut *const Variable,
        __last: *mut *const Variable,
        __result: *mut *const Variable,
    ) -> __in_out_result_Variable_ptr_ptr_a1bf {
        __copy_trivial_impl_fe16(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_BuiltinFunction_4a77(
        self,
        __first: *mut BuiltinFunction,
        __last: *mut BuiltinFunction,
        __result: *mut BuiltinFunction,
    ) -> __in_out_result_0c44 {
        __copy_trivial_impl_BuiltinFunction_BuiltinFunction(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_PrivateName_PrivateName_0(
        self,
        __first: *mut PrivateName,
        __last: *mut PrivateName,
        __result: *mut PrivateName,
    ) -> __in_out_result_PrivateName_ptr_PrivateName_ptr {
        __copy_trivial_impl_PrivateName_PrivateName(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_Variable_Variable_0(
        self,
        __first: *mut Variable,
        __last: *mut Variable,
        __result: *mut Variable,
    ) -> __in_out_result_Variable_ptr_Variable_ptr {
        __copy_trivial_impl_Variable_Variable(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_Binding_ptr_Binding_ptr_0(
        self,
        __first: *mut *mut Binding,
        __last: *mut *mut Binding,
        __result: *mut *mut Binding,
    ) -> __in_out_result_Binding_ptr_ptr_Binding_ptr_ptr {
        __copy_trivial_impl_Binding_ptr_Binding_ptr(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_Expression_ptr_Expression_ptr_0(
        self,
        __first: *mut *mut Expression,
        __last: *mut *mut Expression,
        __result: *mut *mut Expression,
    ) -> __in_out_result_44b9 {
        __copy_trivial_impl_Expression_ptr_Expression_ptr(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn __Cr_call_Node_ptr_Node_ptr_0_Node_ptr_ptr_Node_ptr_ptr_Node_ptr_ptr_const_10_dc3a3(
        self,
        __first: *mut *mut Node,
        __last: *mut *mut Node,
        __result: *mut *mut Node,
    ) -> __in_out_result_Node_ptr_ptr_Node_ptr_ptr {
        __copy_trivial_impl_Node_ptr_Node_ptr(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_Scope_ptr_Scope_ptr_0(
        self,
        __first: *mut *mut Scope,
        __last: *mut *mut Scope,
        __result: *mut *mut Scope,
    ) -> __in_out_result_Scope_ptr_ptr_Scope_ptr_ptr {
        __copy_trivial_impl_Scope_ptr_Scope_ptr(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_Statement_ptr_Statement_ptr_0(
        self,
        __first: *mut *mut Statement,
        __last: *mut *mut Statement,
        __result: *mut *mut Statement,
    ) -> __in_out_result_97b2 {
        __copy_trivial_impl_Statement_ptr_Statement_ptr(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_SwitchCase_ptr_SwitchCase_ptr_0(
        self,
        __first: *mut *mut SwitchCase,
        __last: *mut *mut SwitchCase,
        __result: *mut *mut SwitchCase,
    ) -> __in_out_result_d36b {
        __copy_trivial_impl_SwitchCase_ptr_SwitchCase_ptr(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_8a5c(
        self,
        __first: *mut *mut VariableDeclarator,
        __last: *mut *mut VariableDeclarator,
        __result: *mut *mut VariableDeclarator,
    ) -> __in_out_result_2a7f {
        __copy_trivial_impl_6f0f(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn __Cr_call_string_ptr_string_ptr_0_string_ptr_ptr_string_ptr_ptr_string_ptr_ptr_co_e86f5(
        self,
        __first: *mut *mut string,
        __last: *mut *mut string,
        __result: *mut *mut string,
    ) -> __in_out_result_string_ptr_ptr_string_ptr_ptr {
        __copy_trivial_impl_string_ptr_string_ptr(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_7ee3(
        self,
        __first: *mut *mut vector_ArgSpec,
        __last: *mut *mut vector_ArgSpec,
        __result: *mut *mut vector_ArgSpec,
    ) -> __in_out_result_2dba {
        __copy_trivial_impl_bb50(__first, __last, __result)
    }
}

#[inline]
pub unsafe fn __move_7bc9(
    __first: *mut *const Variable,
    __last: *mut *const Variable,
    __result: *mut *const Variable,
) -> __in_out_result_Variable_ptr_ptr_a1bf {
    __copy_move_unwrap_iters_871f(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_85d4(
    __first: *mut BuiltinFunction,
    __last: *mut BuiltinFunction,
    __result: *mut BuiltinFunction,
) -> __in_out_result_0c44 {
    __copy_move_unwrap_iters_b85b(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_1392(
    __first: *mut PrivateName,
    __last: *mut PrivateName,
    __result: *mut PrivateName,
) -> __in_out_result_PrivateName_ptr_PrivateName_ptr {
    __copy_move_unwrap_iters_196e(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_5ec4(
    __first: *mut Variable,
    __last: *mut Variable,
    __result: *mut Variable,
) -> __in_out_result_Variable_ptr_Variable_ptr {
    __copy_move_unwrap_iters_4c5d(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_fe3b(
    __first: *mut *mut Binding,
    __last: *mut *mut Binding,
    __result: *mut *mut Binding,
) -> __in_out_result_Binding_ptr_ptr_Binding_ptr_ptr {
    __copy_move_unwrap_iters_6978(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_4bb1(
    __first: *mut *mut Expression,
    __last: *mut *mut Expression,
    __result: *mut *mut Expression,
) -> __in_out_result_44b9 {
    __copy_move_unwrap_iters_1017(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_2987(
    __first: *mut *mut Node,
    __last: *mut *mut Node,
    __result: *mut *mut Node,
) -> __in_out_result_Node_ptr_ptr_Node_ptr_ptr {
    __copy_move_unwrap_iters_5874(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_73a2(
    __first: *mut *mut Scope,
    __last: *mut *mut Scope,
    __result: *mut *mut Scope,
) -> __in_out_result_Scope_ptr_ptr_Scope_ptr_ptr {
    __copy_move_unwrap_iters_e83e(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_f464(
    __first: *mut *mut Statement,
    __last: *mut *mut Statement,
    __result: *mut *mut Statement,
) -> __in_out_result_97b2 {
    __copy_move_unwrap_iters_f8ba(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_dcb0(
    __first: *mut *mut SwitchCase,
    __last: *mut *mut SwitchCase,
    __result: *mut *mut SwitchCase,
) -> __in_out_result_d36b {
    __copy_move_unwrap_iters_2878(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_9dd1(
    __first: *mut *mut VariableDeclarator,
    __last: *mut *mut VariableDeclarator,
    __result: *mut *mut VariableDeclarator,
) -> __in_out_result_2a7f {
    __copy_move_unwrap_iters_8a0a(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_8bd1(
    __first: __wrap_iter_u32_ptr,
    __last: __wrap_iter_u32_ptr,
    __result: __wrap_iter_u32_ptr,
) -> __in_out_result_b3f3 {
    __copy_move_unwrap_iters_f6e1(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_748a(
    __first: *mut pair_Slot_Statement_ptr,
    __last: *mut pair_Slot_Statement_ptr,
    __result: __wrap_iter_pair_Slot_Statement_ptr_ptr,
) -> __in_out_result_6831 {
    __copy_move_unwrap_iters_3beb(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_812e(
    __first: reverse_iterator_pair_Slot_Statement_ptr_ptr,
    __last: reverse_iterator_pair_Slot_Statement_ptr_ptr,
    __result: reverse_iterator_5dc6,
) -> __in_out_result_deae {
    __copy_move_unwrap_iters_bb05(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_8432(
    __first: reverse_iterator_u32_ptr,
    __last: reverse_iterator_u32_ptr,
    __result: reverse_iterator___wrap_iter_u32_ptr,
) -> __in_out_result_91fa {
    __copy_move_unwrap_iters_1eb4(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_1dc2(
    __first: *mut *mut string,
    __last: *mut *mut string,
    __result: *mut *mut string,
) -> __in_out_result_string_ptr_ptr_string_ptr_ptr {
    __copy_move_unwrap_iters_55ab(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_27d9(
    __first: *mut *mut vector_ArgSpec,
    __last: *mut *mut vector_ArgSpec,
    __result: *mut *mut vector_ArgSpec,
) -> __in_out_result_2dba {
    __copy_move_unwrap_iters_4e97(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_a022(
    __first: *mut u32,
    __last: *mut u32,
    __result: __wrap_iter_u32_ptr,
) -> __in_out_result_u32_ptr___wrap_iter_u32_ptr {
    __copy_move_unwrap_iters_67c1(__first, __last, __result)
}

#[inline]
pub unsafe fn move__Variable_ptr_ptr_8b3c(
    __first: *mut *const Variable,
    __last: *mut *const Variable,
    __result: *mut *const Variable,
) -> *mut *const Variable {
    __move_7bc9(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn move__ae8d(
    __first: *mut BuiltinFunction,
    __last: *mut BuiltinFunction,
    __result: *mut BuiltinFunction,
) -> *mut BuiltinFunction {
    __move_85d4(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn move__PrivateName_ptr_PrivateName_ptr(
    __first: *mut PrivateName,
    __last: *mut PrivateName,
    __result: *mut PrivateName,
) -> *mut PrivateName {
    __move_1392(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn move__Variable_ptr_Variable_ptr(
    __first: *mut Variable,
    __last: *mut Variable,
    __result: *mut Variable,
) -> *mut Variable {
    __move_5ec4(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn move__Binding_ptr_ptr_Binding_ptr_ptr(
    __first: *mut *mut Binding,
    __last: *mut *mut Binding,
    __result: *mut *mut Binding,
) -> *mut *mut Binding {
    __move_fe3b(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn move__d813(
    __first: *mut *mut Expression,
    __last: *mut *mut Expression,
    __result: *mut *mut Expression,
) -> *mut *mut Expression {
    __move_4bb1(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn move__Node_ptr_ptr_Node_ptr_ptr(
    __first: *mut *mut Node,
    __last: *mut *mut Node,
    __result: *mut *mut Node,
) -> *mut *mut Node {
    __move_2987(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn move__Scope_ptr_ptr_Scope_ptr_ptr(
    __first: *mut *mut Scope,
    __last: *mut *mut Scope,
    __result: *mut *mut Scope,
) -> *mut *mut Scope {
    __move_73a2(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn move__3591(
    __first: *mut *mut Statement,
    __last: *mut *mut Statement,
    __result: *mut *mut Statement,
) -> *mut *mut Statement {
    __move_f464(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn move__9f11(
    __first: *mut *mut SwitchCase,
    __last: *mut *mut SwitchCase,
    __result: *mut *mut SwitchCase,
) -> *mut *mut SwitchCase {
    __move_dcb0(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn move__794a(
    __first: *mut *mut VariableDeclarator,
    __last: *mut *mut VariableDeclarator,
    __result: *mut *mut VariableDeclarator,
) -> *mut *mut VariableDeclarator {
    __move_9dd1(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn move__string_ptr_ptr_string_ptr_ptr(
    __first: *mut *mut string,
    __last: *mut *mut string,
    __result: *mut *mut string,
) -> *mut *mut string {
    __move_1dc2(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn move__f672(
    __first: *mut *mut vector_ArgSpec,
    __last: *mut *mut vector_ArgSpec,
    __result: *mut *mut vector_ArgSpec,
) -> *mut *mut vector_ArgSpec {
    __move_27d9(__first, __last, __result).__out_
}
