//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__algorithm/move_backward.h

use crate::lib::__algorithm::in_out_result::{__in_out_result, __in_out_result_ae76, __in_out_result_string_ptr_string_ptr};
use crate::lib::__algorithm::iterator_operations::_IterOps__ClassicAlgPolicy;
use crate::lib::__algorithm::move_backward::__move_backward_impl__ClassicAlgPolicy;
use crate::lib::__iterator::wrap_iter::__wrap_iter;
use crate::lib::string::basic_string;
use crate::src::torque::copies::lib::__algorithm::copy_move_common::{
    __copy_move_unwrap_iters_00b6, __copy_move_unwrap_iters_4750, __copy_move_unwrap_iters_84de,
    __copy_move_unwrap_iters_913f, __copy_move_unwrap_iters_aabb, __copy_move_unwrap_iters_f247,
};
use crate::src::torque::declarable::ExternMacro;
use crate::src::torque::instructions::Instruction;
use crate::src::torque::types::{Field, TypeChecker, VisitResult};

impl __move_backward_impl__ClassicAlgPolicy {
    #[inline]
    pub unsafe fn __Cr_call_string_ptr_string_ptr_string_ptr_string_ptr_string_ptr_string_ptr_const_45_4c2c4(
        self,
        __first: *mut basic_string<i8>,
        __last: *mut basic_string<i8>,
        mut __result: *mut basic_string<i8>,
    ) -> __in_out_result_string_ptr_string_ptr {
        let mut last_iter: *mut basic_string<i8> =
            _IterOps__ClassicAlgPolicy::next::<*mut basic_string<i8>>(__first, __last);
        let original_last_iter = last_iter;
        while __first != last_iter {
            let a_1 = _IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<basic_string<i8>>({
                last_iter = last_iter.sub(1);
                last_iter
            });
            <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(
                {
                    __result = __result.sub(1);
                    __result
                },
                a_1,
            );
        }
        __in_out_result_string_ptr_string_ptr { __in_: original_last_iter, __out_: __result }
    }

    #[inline]
    pub unsafe fn call_Field_ptr_Field_ptr_Field_ptr(
        self,
        __first: *mut Field,
        __last: *mut Field,
        mut __result: *mut Field,
    ) -> __in_out_result<*mut Field, *mut Field> {
        let mut last_iter: *mut Field = _IterOps__ClassicAlgPolicy::next::<*mut Field>(__first, __last);
        let original_last_iter = last_iter;
        while __first != last_iter {
            let a_1 = _IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<Field>({
                last_iter = last_iter.sub(1);
                last_iter
            });
            Field::torque_op_assign_Field_ref_9ba9f(
                {
                    __result = __result.sub(1);
                    __result
                },
                a_1,
            );
        }
        __in_out_result::<*mut Field, *mut Field> { __in_: original_last_iter, __out_: __result }
    }

    #[inline]
    pub unsafe fn call_Instruction_ptr_7fe2(
        self,
        __first: *mut Instruction,
        __last: *mut Instruction,
        mut __result: *mut Instruction,
    ) -> __in_out_result<*mut Instruction, *mut Instruction> {
        let mut last_iter: *mut Instruction = _IterOps__ClassicAlgPolicy::next::<*mut Instruction>(__first, __last);
        let original_last_iter = last_iter;
        while __first != last_iter {
            let a_1 = _IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<Instruction>({
                last_iter = last_iter.sub(1);
                last_iter
            }) as *const Instruction;
            Instruction::op_assign(
                {
                    __result = __result.sub(1);
                    __result
                },
                a_1,
            );
        }
        __in_out_result::<*mut Instruction, *mut Instruction> { __in_: original_last_iter, __out_: __result }
    }

    #[inline]
    pub unsafe fn call_TypeChecker_ptr_eb93(
        self,
        __first: *mut TypeChecker,
        __last: *mut TypeChecker,
        mut __result: *mut TypeChecker,
    ) -> __in_out_result<*mut TypeChecker, *mut TypeChecker> {
        let mut last_iter: *mut TypeChecker = _IterOps__ClassicAlgPolicy::next::<*mut TypeChecker>(__first, __last);
        let original_last_iter = last_iter;
        while __first != last_iter {
            let a_1 = _IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<TypeChecker>({
                last_iter = last_iter.sub(1);
                last_iter
            });
            TypeChecker::torque_op_assign_TypeChecker_ref_2b9f8(
                {
                    __result = __result.sub(1);
                    __result
                },
                a_1,
            );
        }
        __in_out_result::<*mut TypeChecker, *mut TypeChecker> { __in_: original_last_iter, __out_: __result }
    }

    #[inline]
    pub unsafe fn call_VisitResult_ptr_7983(
        self,
        __first: *mut VisitResult,
        __last: *mut VisitResult,
        mut __result: *mut VisitResult,
    ) -> __in_out_result<*mut VisitResult, *mut VisitResult> {
        let mut last_iter: *mut VisitResult = _IterOps__ClassicAlgPolicy::next::<*mut VisitResult>(__first, __last);
        let original_last_iter = last_iter;
        while __first != last_iter {
            let a_1 = _IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<VisitResult>({
                last_iter = last_iter.sub(1);
                last_iter
            });
            VisitResult::torque_op_assign_VisitResult_ref_6850e(
                {
                    __result = __result.sub(1);
                    __result
                },
                a_1,
            );
        }
        __in_out_result::<*mut VisitResult, *mut VisitResult> { __in_: original_last_iter, __out_: __result }
    }
}

#[inline]
pub unsafe fn __move_backward_9580(
    __first: __wrap_iter<*mut *const ExternMacro>,
    __last: __wrap_iter<*mut *const ExternMacro>,
    __result: __wrap_iter<*mut *const ExternMacro>,
) -> __in_out_result_ae76 {
    __copy_move_unwrap_iters_4750(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_backward_e173(
    __first: *mut basic_string<i8>,
    __last: *mut basic_string<i8>,
    __result: *mut basic_string<i8>,
) -> __in_out_result_string_ptr_string_ptr {
    __copy_move_unwrap_iters_84de(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_backward_d41b(
    __first: *mut Field,
    __last: *mut Field,
    __result: *mut Field,
) -> __in_out_result<*mut Field, *mut Field> {
    __copy_move_unwrap_iters_00b6(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_backward_3251(
    __first: *mut Instruction,
    __last: *mut Instruction,
    __result: *mut Instruction,
) -> __in_out_result<*mut Instruction, *mut Instruction> {
    __copy_move_unwrap_iters_913f(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_backward_5bdf(
    __first: *mut TypeChecker,
    __last: *mut TypeChecker,
    __result: *mut TypeChecker,
) -> __in_out_result<*mut TypeChecker, *mut TypeChecker> {
    __copy_move_unwrap_iters_f247(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_backward_8df5(
    __first: *mut VisitResult,
    __last: *mut VisitResult,
    __result: *mut VisitResult,
) -> __in_out_result<*mut VisitResult, *mut VisitResult> {
    __copy_move_unwrap_iters_aabb(__first, __last, __result)
}

#[inline]
pub unsafe fn move_backward_string_ptr_string_ptr(
    __first: *mut basic_string<i8>,
    __last: *mut basic_string<i8>,
    __result: *mut basic_string<i8>,
) -> *mut basic_string<i8> {
    __move_backward_e173(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn move_backward_Field_ptr_Field_ptr(
    __first: *mut Field,
    __last: *mut Field,
    __result: *mut Field,
) -> *mut Field {
    __move_backward_d41b(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn move_backward_Instruction_ptr_Instruction_ptr(
    __first: *mut Instruction,
    __last: *mut Instruction,
    __result: *mut Instruction,
) -> *mut Instruction {
    __move_backward_3251(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn move_backward_TypeChecker_ptr_TypeChecker_ptr(
    __first: *mut TypeChecker,
    __last: *mut TypeChecker,
    __result: *mut TypeChecker,
) -> *mut TypeChecker {
    __move_backward_5bdf(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn move_backward_VisitResult_ptr_VisitResult_ptr(
    __first: *mut VisitResult,
    __last: *mut VisitResult,
    __result: *mut VisitResult,
) -> *mut VisitResult {
    __move_backward_8df5(__first, __last, __result).__out_
}
