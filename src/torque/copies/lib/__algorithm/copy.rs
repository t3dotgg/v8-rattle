//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__algorithm/copy.h

use crate::lib::__algorithm::copy::__copy_impl;
use crate::lib::__algorithm::in_out_result::__in_out_result_const_string_ptr_string_ptr;
use crate::lib::__iterator::reverse_iterator::reverse_iterator___wrap_iter_string_ptr;
use crate::lib::string::string;
use crate::src::torque::ast::{
    ClassFieldExpression, ConditionalAnnotation, Declaration, Expression, GenericParameter, Identifier, Statement,
    TypeExpression,
};
use crate::src::torque::cfg::Block;
use crate::src::torque::copies::lib::__algorithm::copy_move_common::{
    __Cr___copy_trivial_impl_const_Type_ptr_const_Type_ptr_Type_ptr_ptr_Type_ptr_ptr_Type_ptr_ptr_58_4bb92,
    __copy_move_unwrap_iters___copy_impl_058e, __copy_move_unwrap_iters___copy_impl_0d20,
    __copy_move_unwrap_iters___copy_impl_16a2, __copy_move_unwrap_iters___copy_impl_1d50,
    __copy_move_unwrap_iters___copy_impl_2bd8, __copy_move_unwrap_iters___copy_impl_378a,
    __copy_move_unwrap_iters___copy_impl_42fa, __copy_move_unwrap_iters___copy_impl_57c1,
    __copy_move_unwrap_iters___copy_impl_5a06, __copy_move_unwrap_iters___copy_impl_5d2f,
    __copy_move_unwrap_iters___copy_impl_6f27, __copy_move_unwrap_iters___copy_impl_73a2,
    __copy_move_unwrap_iters___copy_impl_8adf, __copy_move_unwrap_iters___copy_impl_9bf2,
    __copy_move_unwrap_iters___copy_impl_a133, __copy_move_unwrap_iters___copy_impl_bd01,
    __copy_move_unwrap_iters___copy_impl_beb0, __copy_move_unwrap_iters___copy_impl_d875,
    __copy_move_unwrap_iters___copy_impl_d979, __copy_move_unwrap_iters___copy_impl_def7,
    __copy_move_unwrap_iters___copy_impl_ebcf, __copy_move_unwrap_iters___copy_impl_ec41,
    __copy_move_unwrap_iters___copy_impl_f4b8, __copy_move_unwrap_iters___copy_impl_fb9d, __copy_trivial_impl_282d,
    __copy_trivial_impl_2a3d, __copy_trivial_impl_3de0, __copy_trivial_impl_53e3, __copy_trivial_impl_6d98,
    __copy_trivial_impl_6de7, __copy_trivial_impl_98e9, __copy_trivial_impl_Declaration_ptr_Declaration_ptr,
    __copy_trivial_impl_c9fc, __copy_trivial_impl_cc1c, __copy_trivial_impl_const_Block_ptr_Block_ptr,
    __copy_trivial_impl_const_SourceId_SourceId, __copy_trivial_impl_const_Symbol_ptr_Symbol_ptr,
    __copy_trivial_impl_d7bc,
};
use crate::src::torque::copies::lib::__algorithm::in_out_result::{
    __in_out_result_0052, __in_out_result_07df, __in_out_result_0b41, __in_out_result_1368, __in_out_result_1878,
    __in_out_result_269e, __in_out_result_2bd6, __in_out_result_39a3, __in_out_result_3c2d, __in_out_result_3e94,
    __in_out_result_4f6a, __in_out_result_5d65, __in_out_result_72b7, __in_out_result_738f, __in_out_result_7536,
    __in_out_result_881e, __in_out_result_97f6, __in_out_result_9bb8, __in_out_result_Instruction_ptr_Instruction_ptr,
    __in_out_result_TypeChecker_ptr_TypeChecker_ptr, __in_out_result_VisitResult_ptr_VisitResult_ptr,
    __in_out_result_b4e3, __in_out_result_const_Field_ptr_Field_ptr, __in_out_result_const_SourceId_ptr_SourceId_ptr,
    __in_out_result_const_Type_ptr_ptr_Type_ptr_ptr, __in_out_result_f133, __in_out_result_ff85,
};
use crate::src::torque::copies::lib::__iterator::reverse_iterator::op_ne_ce6a;
use crate::src::torque::copies::lib::__iterator::wrap_iter::{
    __wrap_iter_Declaration_ptr_ptr, __wrap_iter_Instruction_ptr, __wrap_iter_TypeChecker_ptr,
    __wrap_iter_VisitResult_ptr, __wrap_iter_const_Field_ptr,
};
use crate::src::torque::copies::lib::map::JsonObject;
use crate::src::torque::declarable::Declarable;
use crate::src::torque::earley_parser::Symbol;
use crate::src::torque::implementation_visitor::Binding_LocalLabel;
use crate::src::torque::instructions::{DefinitionLocation, Instruction};
use crate::src::torque::source_positions::SourceId;
use crate::src::torque::types::{Field, Type, TypeChecker, VisitResult};

impl __copy_impl {
    #[inline]
    pub unsafe fn call_const_string_ptr_d10c(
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
    pub unsafe fn call_e3c2(
        self,
        mut __first: *const ClassFieldExpression,
        __last: *const ClassFieldExpression,
        mut __result: *mut ClassFieldExpression,
    ) -> __in_out_result_269e {
        while __first != __last {
            ClassFieldExpression::op_assign(__result, __first);
            __first = __first.add(1);
            __result = __result.add(1);
        }
        __in_out_result_269e { __in_: __first, __out_: __result }
    }

    #[inline]
    pub unsafe fn call_4118(
        self,
        mut __first: *const ConditionalAnnotation,
        __last: *const ConditionalAnnotation,
        mut __result: *mut ConditionalAnnotation,
    ) -> __in_out_result_2bd6 {
        while __first != __last {
            ConditionalAnnotation::op_assign(__result, __first);
            __first = __first.add(1);
            __result = __result.add(1);
        }
        __in_out_result_2bd6 { __in_: __first, __out_: __result }
    }

    #[inline]
    pub unsafe fn call_const_Field_ptr_d5ee(
        self,
        mut __first: *const Field,
        __last: *const Field,
        mut __result: *mut Field,
    ) -> __in_out_result_const_Field_ptr_Field_ptr {
        while __first != __last {
            Field::torque_op_assign_Field_ref_28885(__result, __first);
            __first = __first.add(1);
            __result = __result.add(1);
        }
        __in_out_result_const_Field_ptr_Field_ptr { __in_: __first, __out_: __result }
    }

    #[inline]
    pub unsafe fn call_5789(
        self,
        mut __first: reverse_iterator___wrap_iter_string_ptr,
        __last: reverse_iterator___wrap_iter_string_ptr,
        mut __result: *mut string,
    ) -> __in_out_result_9bb8 {
        while op_ne_ce6a(__first, __last) {
            string::__Cr_op_assign_string_ref_d0e05(__result, __first.__Cr_op_deref_const_c21f4());
            reverse_iterator___wrap_iter_string_ptr::op_inc(&raw mut __first);
            __result = __result.add(1);
        }
        __in_out_result_9bb8 { __in_: __first, __out_: __result }
    }

    #[inline]
    pub unsafe fn call_Instruction_ptr_06c7(
        self,
        mut __first: *mut Instruction,
        __last: *mut Instruction,
        mut __result: *mut Instruction,
    ) -> __in_out_result_Instruction_ptr_Instruction_ptr {
        while __first != __last {
            Instruction::op_assign(__result, __first);
            __first = __first.add(1);
            __result = __result.add(1);
        }
        __in_out_result_Instruction_ptr_Instruction_ptr { __in_: __first, __out_: __result }
    }

    #[inline]
    pub unsafe fn call_TypeChecker_ptr_b69e(
        self,
        mut __first: *mut TypeChecker,
        __last: *mut TypeChecker,
        mut __result: *mut TypeChecker,
    ) -> __in_out_result_TypeChecker_ptr_TypeChecker_ptr {
        while __first != __last {
            TypeChecker::torque_op_assign_TypeChecker_ref_78b42(__result, __first);
            __first = __first.add(1);
            __result = __result.add(1);
        }
        __in_out_result_TypeChecker_ptr_TypeChecker_ptr { __in_: __first, __out_: __result }
    }

    #[inline]
    pub unsafe fn call_VisitResult_ptr_d99b(
        self,
        mut __first: *mut VisitResult,
        __last: *mut VisitResult,
        mut __result: *mut VisitResult,
    ) -> __in_out_result_VisitResult_ptr_VisitResult_ptr {
        while __first != __last {
            VisitResult::torque_op_assign_VisitResult_ref_f17c7(__result, __first);
            __first = __first.add(1);
            __result = __result.add(1);
        }
        __in_out_result_VisitResult_ptr_VisitResult_ptr { __in_: __first, __out_: __result }
    }

    // At this point, the iterators have been unwrapped so any `contiguous_iterator` has been unwrapped to a pointer.
    #[inline]
    pub unsafe fn call_2f6e(
        self,
        __first: *const *const JsonObject,
        __last: *const *const JsonObject,
        __result: *mut *const JsonObject,
    ) -> __in_out_result_97f6 {
        __copy_trivial_impl_c9fc(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_3d61(
        self,
        __first: *const DefinitionLocation,
        __last: *const DefinitionLocation,
        __result: *mut DefinitionLocation,
    ) -> __in_out_result_738f {
        __copy_trivial_impl_282d(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_01aa(
        self,
        __first: *const GenericParameter,
        __last: *const GenericParameter,
        __result: *mut GenericParameter,
    ) -> __in_out_result_881e {
        __copy_trivial_impl_98e9(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_const_SourceId_SourceId_0(
        self,
        __first: *const SourceId,
        __last: *const SourceId,
        __result: *mut SourceId,
    ) -> __in_out_result_const_SourceId_ptr_SourceId_ptr {
        __copy_trivial_impl_const_SourceId_SourceId(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_const_Type_ptr_const_Type_ptr_0(
        self,
        __first: *const *const Type,
        __last: *const *const Type,
        __result: *mut *const Type,
    ) -> __in_out_result_const_Type_ptr_ptr_Type_ptr_ptr {
        __Cr___copy_trivial_impl_const_Type_ptr_const_Type_ptr_Type_ptr_ptr_Type_ptr_ptr_Type_ptr_ptr_58_4bb92(
            __first, __last, __result,
        )
    }

    #[inline]
    pub unsafe fn call_e687(
        self,
        __first: *const *mut Binding_LocalLabel,
        __last: *const *mut Binding_LocalLabel,
        __result: *mut *mut Binding_LocalLabel,
    ) -> __in_out_result_07df {
        __copy_trivial_impl_d7bc(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_const_Block_ptr_Block_ptr_0(
        self,
        __first: *const *mut Block,
        __last: *const *mut Block,
        __result: *mut *mut Block,
    ) -> __in_out_result_ff85 {
        __copy_trivial_impl_const_Block_ptr_Block_ptr(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_a855(
        self,
        __first: *const *mut Declarable,
        __last: *const *mut Declarable,
        __result: *mut *mut Declarable,
    ) -> __in_out_result_f133 {
        __copy_trivial_impl_2a3d(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_Declaration_ptr_6ca9(
        self,
        __first: *mut *mut Declaration,
        __last: *mut *mut Declaration,
        __result: *mut *mut Declaration,
    ) -> __in_out_result_72b7 {
        __copy_trivial_impl_Declaration_ptr_Declaration_ptr(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_4308(
        self,
        __first: *const *mut Declaration,
        __last: *const *mut Declaration,
        __result: *mut *mut Declaration,
    ) -> __in_out_result_4f6a {
        __copy_trivial_impl_6d98(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_df68(
        self,
        __first: *const *mut Expression,
        __last: *const *mut Expression,
        __result: *mut *mut Expression,
    ) -> __in_out_result_b4e3 {
        __copy_trivial_impl_3de0(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_08ac(
        self,
        __first: *const *mut Identifier,
        __last: *const *mut Identifier,
        __result: *mut *mut Identifier,
    ) -> __in_out_result_0052 {
        __copy_trivial_impl_cc1c(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_430c(
        self,
        __first: *const *mut Statement,
        __last: *const *mut Statement,
        __result: *mut *mut Statement,
    ) -> __in_out_result_3e94 {
        __copy_trivial_impl_53e3(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn __Cr_call_const_Symbol_ptr_Symbol_ptr_0_Symbol_ptr_ptr_Symbol_ptr_ptr_Symbol_ptr_ptr_co_7ae31(
        self,
        __first: *const *mut Symbol,
        __last: *const *mut Symbol,
        __result: *mut *mut Symbol,
    ) -> __in_out_result_7536 {
        __copy_trivial_impl_const_Symbol_ptr_Symbol_ptr(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_6858(
        self,
        __first: *const *mut TypeExpression,
        __last: *const *mut TypeExpression,
        __result: *mut *mut TypeExpression,
    ) -> __in_out_result_1368 {
        __copy_trivial_impl_6de7(__first, __last, __result)
    }
}

#[inline]
pub unsafe fn __copy_671e(
    __first: *const *const JsonObject,
    __last: *const *const JsonObject,
    __result: *mut *const JsonObject,
) -> __in_out_result_97f6 {
    __copy_move_unwrap_iters___copy_impl_0d20(__first, __last, __result)
}

#[inline]
pub unsafe fn __copy_const_string_ptr_b06e(
    __first: *const string,
    __last: *const string,
    __result: *mut string,
) -> __in_out_result_const_string_ptr_string_ptr {
    __copy_move_unwrap_iters___copy_impl_ec41(__first, __last, __result)
}

#[inline]
pub unsafe fn __copy_c4f8(
    __first: *const ClassFieldExpression,
    __last: *const ClassFieldExpression,
    __result: *mut ClassFieldExpression,
) -> __in_out_result_269e {
    __copy_move_unwrap_iters___copy_impl_16a2(__first, __last, __result)
}

#[inline]
pub unsafe fn __copy_fa9f(
    __first: *const ConditionalAnnotation,
    __last: *const ConditionalAnnotation,
    __result: *mut ConditionalAnnotation,
) -> __in_out_result_2bd6 {
    __copy_move_unwrap_iters___copy_impl_8adf(__first, __last, __result)
}

#[inline]
pub unsafe fn __copy_6fed(
    __first: *const DefinitionLocation,
    __last: *const DefinitionLocation,
    __result: *mut DefinitionLocation,
) -> __in_out_result_738f {
    __copy_move_unwrap_iters___copy_impl_5a06(__first, __last, __result)
}

#[inline]
pub unsafe fn __copy_7e64(
    __first: *const GenericParameter,
    __last: *const GenericParameter,
    __result: *mut GenericParameter,
) -> __in_out_result_881e {
    __copy_move_unwrap_iters___copy_impl_2bd8(__first, __last, __result)
}

#[inline]
pub unsafe fn __copy_729f(
    __first: *const SourceId,
    __last: *const SourceId,
    __result: *mut SourceId,
) -> __in_out_result_const_SourceId_ptr_SourceId_ptr {
    __copy_move_unwrap_iters___copy_impl_d875(__first, __last, __result)
}

#[inline]
pub unsafe fn __copy_5d47(
    __first: *const *const Type,
    __last: *const *const Type,
    __result: *mut *const Type,
) -> __in_out_result_const_Type_ptr_ptr_Type_ptr_ptr {
    __copy_move_unwrap_iters___copy_impl_beb0(__first, __last, __result)
}

#[inline]
pub unsafe fn __copy_638c(
    __first: __wrap_iter_const_Field_ptr,
    __last: __wrap_iter_const_Field_ptr,
    __result: *mut Field,
) -> __in_out_result_39a3 {
    __copy_move_unwrap_iters___copy_impl_f4b8(__first, __last, __result)
}

#[inline]
pub unsafe fn __copy_bdd7(
    __first: __wrap_iter_Declaration_ptr_ptr,
    __last: __wrap_iter_Declaration_ptr_ptr,
    __result: *mut *mut Declaration,
) -> __in_out_result_5d65 {
    __copy_move_unwrap_iters___copy_impl_1d50(__first, __last, __result)
}

#[inline]
pub unsafe fn __copy_1670(
    __first: __wrap_iter_Instruction_ptr,
    __last: __wrap_iter_Instruction_ptr,
    __result: *mut Instruction,
) -> __in_out_result_3c2d {
    __copy_move_unwrap_iters___copy_impl_bd01(__first, __last, __result)
}

#[inline]
pub unsafe fn __copy_7c84(
    __first: __wrap_iter_TypeChecker_ptr,
    __last: __wrap_iter_TypeChecker_ptr,
    __result: *mut TypeChecker,
) -> __in_out_result_1878 {
    __copy_move_unwrap_iters___copy_impl_378a(__first, __last, __result)
}

#[inline]
pub unsafe fn __copy_6102(
    __first: __wrap_iter_VisitResult_ptr,
    __last: __wrap_iter_VisitResult_ptr,
    __result: *mut VisitResult,
) -> __in_out_result_0b41 {
    __copy_move_unwrap_iters___copy_impl_fb9d(__first, __last, __result)
}

#[inline]
pub unsafe fn __copy_1915(
    __first: reverse_iterator___wrap_iter_string_ptr,
    __last: reverse_iterator___wrap_iter_string_ptr,
    __result: *mut string,
) -> __in_out_result_9bb8 {
    __copy_move_unwrap_iters___copy_impl_058e(__first, __last, __result)
}

#[inline]
pub unsafe fn __copy_f5b7(
    __first: *const *mut Binding_LocalLabel,
    __last: *const *mut Binding_LocalLabel,
    __result: *mut *mut Binding_LocalLabel,
) -> __in_out_result_07df {
    __copy_move_unwrap_iters___copy_impl_9bf2(__first, __last, __result)
}

#[inline]
pub unsafe fn __copy_7021(
    __first: *const *mut Block,
    __last: *const *mut Block,
    __result: *mut *mut Block,
) -> __in_out_result_ff85 {
    __copy_move_unwrap_iters___copy_impl_57c1(__first, __last, __result)
}

#[inline]
pub unsafe fn __copy_14c0(
    __first: *const *mut Declarable,
    __last: *const *mut Declarable,
    __result: *mut *mut Declarable,
) -> __in_out_result_f133 {
    __copy_move_unwrap_iters___copy_impl_d979(__first, __last, __result)
}

#[inline]
pub unsafe fn __copy_9b66(
    __first: *mut *mut Declaration,
    __last: *mut *mut Declaration,
    __result: *mut *mut Declaration,
) -> __in_out_result_72b7 {
    __copy_move_unwrap_iters___copy_impl_ebcf(__first, __last, __result)
}

#[inline]
pub unsafe fn __copy_a67b(
    __first: *const *mut Declaration,
    __last: *const *mut Declaration,
    __result: *mut *mut Declaration,
) -> __in_out_result_4f6a {
    __copy_move_unwrap_iters___copy_impl_def7(__first, __last, __result)
}

#[inline]
pub unsafe fn __copy_1a14(
    __first: *const *mut Expression,
    __last: *const *mut Expression,
    __result: *mut *mut Expression,
) -> __in_out_result_b4e3 {
    __copy_move_unwrap_iters___copy_impl_6f27(__first, __last, __result)
}

#[inline]
pub unsafe fn __copy_6bf5(
    __first: *const *mut Identifier,
    __last: *const *mut Identifier,
    __result: *mut *mut Identifier,
) -> __in_out_result_0052 {
    __copy_move_unwrap_iters___copy_impl_73a2(__first, __last, __result)
}

#[inline]
pub unsafe fn __copy_4ddf(
    __first: *const *mut Statement,
    __last: *const *mut Statement,
    __result: *mut *mut Statement,
) -> __in_out_result_3e94 {
    __copy_move_unwrap_iters___copy_impl_a133(__first, __last, __result)
}

#[inline]
pub unsafe fn __copy_7eef(
    __first: *const *mut Symbol,
    __last: *const *mut Symbol,
    __result: *mut *mut Symbol,
) -> __in_out_result_7536 {
    __copy_move_unwrap_iters___copy_impl_5d2f(__first, __last, __result)
}

#[inline]
pub unsafe fn __copy_b4b2(
    __first: *const *mut TypeExpression,
    __last: *const *mut TypeExpression,
    __result: *mut *mut TypeExpression,
) -> __in_out_result_1368 {
    __copy_move_unwrap_iters___copy_impl_42fa(__first, __last, __result)
}

#[inline]
pub unsafe fn copy_0359(
    __first: *const *const JsonObject,
    __last: *const *const JsonObject,
    __result: *mut *const JsonObject,
) -> *mut *const JsonObject {
    __copy_671e(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn copy_ea42(
    __first: *const DefinitionLocation,
    __last: *const DefinitionLocation,
    __result: *mut DefinitionLocation,
) -> *mut DefinitionLocation {
    __copy_6fed(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn copy_338c(
    __first: *const GenericParameter,
    __last: *const GenericParameter,
    __result: *mut GenericParameter,
) -> *mut GenericParameter {
    __copy_7e64(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn copy_const_SourceId_ptr_SourceId_ptr(
    __first: *const SourceId,
    __last: *const SourceId,
    __result: *mut SourceId,
) -> *mut SourceId {
    __copy_729f(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn copy_const_Type_ptr_ptr_Type_ptr_ptr(
    __first: *const *const Type,
    __last: *const *const Type,
    __result: *mut *const Type,
) -> *mut *const Type {
    __copy_5d47(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn copy_f3af(
    __first: *const *mut Binding_LocalLabel,
    __last: *const *mut Binding_LocalLabel,
    __result: *mut *mut Binding_LocalLabel,
) -> *mut *mut Binding_LocalLabel {
    __copy_f5b7(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn copy_3290(
    __first: *const *mut Block,
    __last: *const *mut Block,
    __result: *mut *mut Block,
) -> *mut *mut Block {
    __copy_7021(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn copy_38fd(
    __first: *const *mut Declarable,
    __last: *const *mut Declarable,
    __result: *mut *mut Declarable,
) -> *mut *mut Declarable {
    __copy_14c0(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn copy_5387(
    __first: *mut *mut Declaration,
    __last: *mut *mut Declaration,
    __result: *mut *mut Declaration,
) -> *mut *mut Declaration {
    __copy_9b66(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn copy_c0cd(
    __first: *const *mut Declaration,
    __last: *const *mut Declaration,
    __result: *mut *mut Declaration,
) -> *mut *mut Declaration {
    __copy_a67b(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn copy_fa45(
    __first: *const *mut Expression,
    __last: *const *mut Expression,
    __result: *mut *mut Expression,
) -> *mut *mut Expression {
    __copy_1a14(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn copy_faf7(
    __first: *const *mut Identifier,
    __last: *const *mut Identifier,
    __result: *mut *mut Identifier,
) -> *mut *mut Identifier {
    __copy_6bf5(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn copy_208d(
    __first: *const *mut Statement,
    __last: *const *mut Statement,
    __result: *mut *mut Statement,
) -> *mut *mut Statement {
    __copy_4ddf(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn copy_c4b5(
    __first: *const *mut Symbol,
    __last: *const *mut Symbol,
    __result: *mut *mut Symbol,
) -> *mut *mut Symbol {
    __copy_7eef(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn copy_991f(
    __first: *const *mut TypeExpression,
    __last: *const *mut TypeExpression,
    __result: *mut *mut TypeExpression,
) -> *mut *mut TypeExpression {
    __copy_b4b2(__first, __last, __result).__out_
}
