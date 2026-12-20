//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__algorithm/move_backward.h

use crate::experimental::redline::copies::lib::__algorithm::copy_move_common::{
    __copy_backward_trivial_impl_78be, __copy_backward_trivial_impl_9e0b,
    __copy_backward_trivial_impl_Binding_ptr_Binding_ptr, __copy_backward_trivial_impl_Expression_ptr_Expression_ptr,
    __copy_backward_trivial_impl_JsType_JsType, __copy_backward_trivial_impl_Node_ptr_Node_ptr,
    __copy_backward_trivial_impl_Scope_ptr_Scope_ptr, __copy_backward_trivial_impl_Statement_ptr_Statement_ptr,
    __copy_backward_trivial_impl_SwitchCase_ptr_SwitchCase_ptr, __copy_backward_trivial_impl_Variable_Variable,
    __copy_backward_trivial_impl_WasmType_WasmType, __copy_backward_trivial_impl_string_ptr_string_ptr,
    __copy_move_unwrap_iters_1064, __copy_move_unwrap_iters_2049, __copy_move_unwrap_iters_3294,
    __copy_move_unwrap_iters_4566, __copy_move_unwrap_iters_5e34, __copy_move_unwrap_iters_5f49,
    __copy_move_unwrap_iters_71ed, __copy_move_unwrap_iters_85f7, __copy_move_unwrap_iters_aff2,
    __copy_move_unwrap_iters_b0b0, __copy_move_unwrap_iters_c0ce, __copy_move_unwrap_iters_db6d,
    __copy_move_unwrap_iters_e9ed,
};
use crate::experimental::redline::copies::lib::__algorithm::in_out_result::{
    __in_out_result_2a7f, __in_out_result_2dba, __in_out_result_44b9, __in_out_result_97b2,
    __in_out_result_Binding_ptr_ptr_Binding_ptr_ptr, __in_out_result_JsType_ptr_JsType_ptr,
    __in_out_result_Node_ptr_ptr_Node_ptr_ptr, __in_out_result_Scope_ptr_ptr_Scope_ptr_ptr,
    __in_out_result_Variable_ptr_Variable_ptr, __in_out_result_WasmType_ptr_WasmType_ptr, __in_out_result_b3f3,
    __in_out_result_d36b,
};
use crate::experimental::redline::copies::lib::__vector::vector::vector_ArgSpec;
use crate::experimental::redline::core_::builder::{JsType, Variable};
use crate::experimental::redline::fast::ast::{Expression, Node, Statement, SwitchCase, VariableDeclarator};
use crate::experimental::redline::fast::scope::{Binding, Scope};
use crate::experimental::redline::generators::wasm_module::WasmType;
use crate::lib::__algorithm::in_out_result::__in_out_result_string_ptr_ptr_string_ptr_ptr;
use crate::lib::__algorithm::move_backward::__move_backward_impl__ClassicAlgPolicy;
use crate::lib::string::string;
use crate::src::copies::lib::__iterator::wrap_iter::__wrap_iter_u32_ptr;

impl __move_backward_impl__ClassicAlgPolicy {
    // At this point, the iterators have been unwrapped so any `contiguous_iterator` has been unwrapped to a pointer.
    #[inline]
    pub unsafe fn call_JsType_JsType_0(
        self,
        __first: *mut JsType,
        __last: *mut JsType,
        __result: *mut JsType,
    ) -> __in_out_result_JsType_ptr_JsType_ptr {
        __copy_backward_trivial_impl_JsType_JsType(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_Variable_Variable_0(
        self,
        __first: *mut Variable,
        __last: *mut Variable,
        __result: *mut Variable,
    ) -> __in_out_result_Variable_ptr_Variable_ptr {
        __copy_backward_trivial_impl_Variable_Variable(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_WasmType_WasmType_0(
        self,
        __first: *mut WasmType,
        __last: *mut WasmType,
        __result: *mut WasmType,
    ) -> __in_out_result_WasmType_ptr_WasmType_ptr {
        __copy_backward_trivial_impl_WasmType_WasmType(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_Binding_ptr_Binding_ptr_0(
        self,
        __first: *mut *mut Binding,
        __last: *mut *mut Binding,
        __result: *mut *mut Binding,
    ) -> __in_out_result_Binding_ptr_ptr_Binding_ptr_ptr {
        __copy_backward_trivial_impl_Binding_ptr_Binding_ptr(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_Expression_ptr_Expression_ptr_0(
        self,
        __first: *mut *mut Expression,
        __last: *mut *mut Expression,
        __result: *mut *mut Expression,
    ) -> __in_out_result_44b9 {
        __copy_backward_trivial_impl_Expression_ptr_Expression_ptr(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn __Cr_call_Node_ptr_Node_ptr_0_Node_ptr_ptr_Node_ptr_ptr_Node_ptr_ptr_const_11_98e33(
        self,
        __first: *mut *mut Node,
        __last: *mut *mut Node,
        __result: *mut *mut Node,
    ) -> __in_out_result_Node_ptr_ptr_Node_ptr_ptr {
        __copy_backward_trivial_impl_Node_ptr_Node_ptr(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_Scope_ptr_Scope_ptr_0(
        self,
        __first: *mut *mut Scope,
        __last: *mut *mut Scope,
        __result: *mut *mut Scope,
    ) -> __in_out_result_Scope_ptr_ptr_Scope_ptr_ptr {
        __copy_backward_trivial_impl_Scope_ptr_Scope_ptr(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_Statement_ptr_Statement_ptr_0(
        self,
        __first: *mut *mut Statement,
        __last: *mut *mut Statement,
        __result: *mut *mut Statement,
    ) -> __in_out_result_97b2 {
        __copy_backward_trivial_impl_Statement_ptr_Statement_ptr(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_SwitchCase_ptr_SwitchCase_ptr_0(
        self,
        __first: *mut *mut SwitchCase,
        __last: *mut *mut SwitchCase,
        __result: *mut *mut SwitchCase,
    ) -> __in_out_result_d36b {
        __copy_backward_trivial_impl_SwitchCase_ptr_SwitchCase_ptr(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_6298(
        self,
        __first: *mut *mut VariableDeclarator,
        __last: *mut *mut VariableDeclarator,
        __result: *mut *mut VariableDeclarator,
    ) -> __in_out_result_2a7f {
        __copy_backward_trivial_impl_9e0b(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn __Cr_call_string_ptr_string_ptr_0_string_ptr_ptr_string_ptr_ptr_string_ptr_ptr_co_2ebc6(
        self,
        __first: *mut *mut string,
        __last: *mut *mut string,
        __result: *mut *mut string,
    ) -> __in_out_result_string_ptr_ptr_string_ptr_ptr {
        __copy_backward_trivial_impl_string_ptr_string_ptr(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_87f4(
        self,
        __first: *mut *mut vector_ArgSpec,
        __last: *mut *mut vector_ArgSpec,
        __result: *mut *mut vector_ArgSpec,
    ) -> __in_out_result_2dba {
        __copy_backward_trivial_impl_78be(__first, __last, __result)
    }
}

#[inline]
pub unsafe fn __move_backward_d359(
    __first: *mut JsType,
    __last: *mut JsType,
    __result: *mut JsType,
) -> __in_out_result_JsType_ptr_JsType_ptr {
    __copy_move_unwrap_iters_71ed(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_backward_f72f(
    __first: *mut Variable,
    __last: *mut Variable,
    __result: *mut Variable,
) -> __in_out_result_Variable_ptr_Variable_ptr {
    __copy_move_unwrap_iters_aff2(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_backward_c8a0(
    __first: *mut WasmType,
    __last: *mut WasmType,
    __result: *mut WasmType,
) -> __in_out_result_WasmType_ptr_WasmType_ptr {
    __copy_move_unwrap_iters_b0b0(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_backward_737b(
    __first: *mut *mut Binding,
    __last: *mut *mut Binding,
    __result: *mut *mut Binding,
) -> __in_out_result_Binding_ptr_ptr_Binding_ptr_ptr {
    __copy_move_unwrap_iters_3294(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_backward_9aab(
    __first: *mut *mut Expression,
    __last: *mut *mut Expression,
    __result: *mut *mut Expression,
) -> __in_out_result_44b9 {
    __copy_move_unwrap_iters_85f7(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_backward_7b28(
    __first: *mut *mut Node,
    __last: *mut *mut Node,
    __result: *mut *mut Node,
) -> __in_out_result_Node_ptr_ptr_Node_ptr_ptr {
    __copy_move_unwrap_iters_1064(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_backward_16f5(
    __first: *mut *mut Scope,
    __last: *mut *mut Scope,
    __result: *mut *mut Scope,
) -> __in_out_result_Scope_ptr_ptr_Scope_ptr_ptr {
    __copy_move_unwrap_iters_5f49(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_backward_eea7(
    __first: *mut *mut Statement,
    __last: *mut *mut Statement,
    __result: *mut *mut Statement,
) -> __in_out_result_97b2 {
    __copy_move_unwrap_iters_5e34(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_backward_1109(
    __first: *mut *mut SwitchCase,
    __last: *mut *mut SwitchCase,
    __result: *mut *mut SwitchCase,
) -> __in_out_result_d36b {
    __copy_move_unwrap_iters_2049(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_backward_cd4e(
    __first: *mut *mut VariableDeclarator,
    __last: *mut *mut VariableDeclarator,
    __result: *mut *mut VariableDeclarator,
) -> __in_out_result_2a7f {
    __copy_move_unwrap_iters_db6d(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_backward_09fb(
    __first: __wrap_iter_u32_ptr,
    __last: __wrap_iter_u32_ptr,
    __result: __wrap_iter_u32_ptr,
) -> __in_out_result_b3f3 {
    __copy_move_unwrap_iters_4566(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_backward_25a8(
    __first: *mut *mut string,
    __last: *mut *mut string,
    __result: *mut *mut string,
) -> __in_out_result_string_ptr_ptr_string_ptr_ptr {
    __copy_move_unwrap_iters_e9ed(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_backward_8b45(
    __first: *mut *mut vector_ArgSpec,
    __last: *mut *mut vector_ArgSpec,
    __result: *mut *mut vector_ArgSpec,
) -> __in_out_result_2dba {
    __copy_move_unwrap_iters_c0ce(__first, __last, __result)
}

#[inline]
pub unsafe fn move_backward_JsType_ptr_JsType_ptr(
    __first: *mut JsType,
    __last: *mut JsType,
    __result: *mut JsType,
) -> *mut JsType {
    __move_backward_d359(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn move_backward_Variable_ptr_Variable_ptr(
    __first: *mut Variable,
    __last: *mut Variable,
    __result: *mut Variable,
) -> *mut Variable {
    __move_backward_f72f(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn move_backward_WasmType_ptr_WasmType_ptr(
    __first: *mut WasmType,
    __last: *mut WasmType,
    __result: *mut WasmType,
) -> *mut WasmType {
    __move_backward_c8a0(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn move_backward_Binding_ptr_ptr_Binding_ptr_ptr(
    __first: *mut *mut Binding,
    __last: *mut *mut Binding,
    __result: *mut *mut Binding,
) -> *mut *mut Binding {
    __move_backward_737b(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn move_backward_ef61(
    __first: *mut *mut Expression,
    __last: *mut *mut Expression,
    __result: *mut *mut Expression,
) -> *mut *mut Expression {
    __move_backward_9aab(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn move_backward_Node_ptr_ptr_Node_ptr_ptr(
    __first: *mut *mut Node,
    __last: *mut *mut Node,
    __result: *mut *mut Node,
) -> *mut *mut Node {
    __move_backward_7b28(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn move_backward_Scope_ptr_ptr_Scope_ptr_ptr(
    __first: *mut *mut Scope,
    __last: *mut *mut Scope,
    __result: *mut *mut Scope,
) -> *mut *mut Scope {
    __move_backward_16f5(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn move_backward_dd4d(
    __first: *mut *mut Statement,
    __last: *mut *mut Statement,
    __result: *mut *mut Statement,
) -> *mut *mut Statement {
    __move_backward_eea7(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn move_backward_4c92(
    __first: *mut *mut SwitchCase,
    __last: *mut *mut SwitchCase,
    __result: *mut *mut SwitchCase,
) -> *mut *mut SwitchCase {
    __move_backward_1109(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn move_backward_3145(
    __first: *mut *mut VariableDeclarator,
    __last: *mut *mut VariableDeclarator,
    __result: *mut *mut VariableDeclarator,
) -> *mut *mut VariableDeclarator {
    __move_backward_cd4e(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn move_backward_string_ptr_ptr_string_ptr_ptr(
    __first: *mut *mut string,
    __last: *mut *mut string,
    __result: *mut *mut string,
) -> *mut *mut string {
    __move_backward_25a8(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn move_backward_f833(
    __first: *mut *mut vector_ArgSpec,
    __last: *mut *mut vector_ArgSpec,
    __result: *mut *mut vector_ArgSpec,
) -> *mut *mut vector_ArgSpec {
    __move_backward_8b45(__first, __last, __result).__out_
}
