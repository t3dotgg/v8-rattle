//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__algorithm/copy_move_common.h

use crate::lib::__algorithm::copy::__copy_impl;
use crate::lib::__algorithm::in_out_result::{
    __in_out_result, __in_out_result_0b41, __in_out_result_1878, __in_out_result_39a3, __in_out_result_3c2d,
    __in_out_result_5d65, __in_out_result_6296, __in_out_result_9bb8, __in_out_result_ae76,
    __in_out_result_const_string_ptr_string_ptr, __in_out_result_ed49, __in_out_result_string_ptr_string_ptr,
};
use crate::lib::__algorithm::move_::__move_impl__ClassicAlgPolicy;
use crate::lib::__algorithm::move_backward::__move_backward_impl__ClassicAlgPolicy;
use crate::lib::__algorithm::unwrap_iter::{
    __Cr___rewrap_iter_T_T_75_2e6a1, __Cr___rewrap_iter_T_T_75_3dc93, __Cr___rewrap_iter_T_T_75_b84a3,
    __Cr___unwrap_iter_T_62_4b333, __Cr___unwrap_iter_T_62_5a597, __Cr___unwrap_iter_T_62_94129,
};
use crate::lib::__algorithm::unwrap_range::{
    __Cr___rewrap_range_T_T_46_1c8f7, __Cr___rewrap_range_T_T_46_45445, __Cr___rewrap_range_T_T_46_4586f,
    __Cr___rewrap_range_T_T_46_6ca5d, __Cr___rewrap_range_T_T_46_974fb, __Cr___unwrap_range_T_T_35_4158b,
    __Cr___unwrap_range_T_T_35_8a49b, __Cr___unwrap_range_T_T_35_8c377,
};
use crate::lib::__iterator::reverse_iterator::{reverse_iterator, reverse_iterator___wrap_iter_string_ptr};
use crate::lib::__iterator::wrap_iter::__wrap_iter;
use crate::lib::__utility::pair::{pair, pair_const_string_ptr_be35, pair_df3e, pair_string_ptr_string_ptr};
use crate::lib::string::basic_string;
use crate::src::torque::ast::{ClassFieldExpression, ConditionalAnnotation, Declaration};
use crate::src::torque::declarable::ExternMacro;
use crate::src::torque::instructions::Instruction;
use crate::src::torque::types::{Field, TypeChecker, VisitResult};

#[inline]
pub unsafe fn __copy_move_unwrap_iters___copy_impl_ec41(
    __first: *const basic_string<i8>,
    __last: *const basic_string<i8>,
    __out_first: *mut basic_string<i8>,
) -> __in_out_result_const_string_ptr_string_ptr {
    let range: pair_const_string_ptr_be35 =
        __Cr___unwrap_range_T_T_35_8c377::<*const basic_string<i8>>(__first, __last);
    let result: __in_out_result_const_string_ptr_string_ptr = rt::zeroed!(__copy_impl).call_string_ptr(
        range.first,
        range.second,
        __Cr___unwrap_iter_T_62_5a597::<*mut basic_string<i8>>(__out_first),
    );
    __in_out_result_const_string_ptr_string_ptr {
        __in_: __Cr___rewrap_range_T_T_46_45445::<basic_string<i8>>(__first, result.__in_),
        __out_: __Cr___rewrap_iter_T_T_75_3dc93::<basic_string<i8>>(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters___copy_impl_16a2(
    __first: *const ClassFieldExpression,
    __last: *const ClassFieldExpression,
    __out_first: *mut ClassFieldExpression,
) -> __in_out_result<*const ClassFieldExpression, *mut ClassFieldExpression> {
    let range: pair<*const ClassFieldExpression, *const ClassFieldExpression> =
        __Cr___unwrap_range_T_T_35_8c377::<*const ClassFieldExpression>(__first, __last);
    let result: __in_out_result<*const ClassFieldExpression, *mut ClassFieldExpression> = rt::zeroed!(__copy_impl)
        .call_e3c2(range.first, range.second, __Cr___unwrap_iter_T_62_5a597::<*mut ClassFieldExpression>(__out_first));
    __in_out_result::<*const ClassFieldExpression, *mut ClassFieldExpression> {
        __in_: __Cr___rewrap_range_T_T_46_45445::<ClassFieldExpression>(__first, result.__in_),
        __out_: __Cr___rewrap_iter_T_T_75_3dc93::<ClassFieldExpression>(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters___copy_impl_8adf(
    __first: *const ConditionalAnnotation,
    __last: *const ConditionalAnnotation,
    __out_first: *mut ConditionalAnnotation,
) -> __in_out_result<*const ConditionalAnnotation, *mut ConditionalAnnotation> {
    let range: pair<*const ConditionalAnnotation, *const ConditionalAnnotation> =
        __Cr___unwrap_range_T_T_35_8c377::<*const ConditionalAnnotation>(__first, __last);
    let result: __in_out_result<*const ConditionalAnnotation, *mut ConditionalAnnotation> = rt::zeroed!(__copy_impl)
        .call_4118(range.first, range.second, __Cr___unwrap_iter_T_62_5a597::<*mut ConditionalAnnotation>(__out_first));
    __in_out_result::<*const ConditionalAnnotation, *mut ConditionalAnnotation> {
        __in_: __Cr___rewrap_range_T_T_46_45445::<ConditionalAnnotation>(__first, result.__in_),
        __out_: __Cr___rewrap_iter_T_T_75_3dc93::<ConditionalAnnotation>(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters___copy_impl_f4b8(
    __first: __wrap_iter<*const Field>,
    __last: __wrap_iter<*const Field>,
    __out_first: *mut Field,
) -> __in_out_result_39a3 {
    let range: pair<*const Field, *const Field> = __Cr___unwrap_range_T_T_35_4158b::<*const Field>(__first, __last);
    let result: __in_out_result<*const Field, *mut Field> = rt::zeroed!(__copy_impl).call_const_Field_ptr_d5ee(
        range.first,
        range.second,
        __Cr___unwrap_iter_T_62_5a597::<*mut Field>(__out_first),
    );
    __in_out_result_39a3 {
        __in_: __Cr___rewrap_range_T_T_46_6ca5d::<Field>(__first, result.__in_),
        __out_: __Cr___rewrap_iter_T_T_75_3dc93::<Field>(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters___copy_impl_1d50(
    __first: __wrap_iter<*mut *mut Declaration>,
    __last: __wrap_iter<*mut *mut Declaration>,
    __out_first: *mut *mut Declaration,
) -> __in_out_result_5d65 {
    let range: pair<*mut *mut Declaration, *mut *mut Declaration> =
        __Cr___unwrap_range_T_T_35_4158b::<*mut *mut Declaration>(__first, __last);
    let result: __in_out_result<*mut *mut Declaration, *mut *mut Declaration> = rt::zeroed!(__copy_impl)
        .__Cr_call_T_T_T_const_115_34711::<*mut Declaration>(
        range.first,
        range.second,
        __Cr___unwrap_iter_T_62_5a597::<*mut *mut Declaration>(__out_first),
    );
    __in_out_result_5d65 {
        __in_: __Cr___rewrap_range_T_T_46_4586f::<*mut Declaration>(__first, result.__in_),
        __out_: __Cr___rewrap_iter_T_T_75_3dc93::<*mut Declaration>(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters___copy_impl_bd01(
    __first: __wrap_iter<*mut Instruction>,
    __last: __wrap_iter<*mut Instruction>,
    __out_first: *mut Instruction,
) -> __in_out_result_3c2d {
    let range: pair<*mut Instruction, *mut Instruction> =
        __Cr___unwrap_range_T_T_35_4158b::<*mut Instruction>(__first, __last);
    let result: __in_out_result<*mut Instruction, *mut Instruction> = rt::zeroed!(__copy_impl)
        .call_Instruction_ptr_06c7(
            range.first,
            range.second,
            __Cr___unwrap_iter_T_62_5a597::<*mut Instruction>(__out_first),
        );
    __in_out_result_3c2d {
        __in_: __Cr___rewrap_range_T_T_46_4586f::<Instruction>(__first, result.__in_),
        __out_: __Cr___rewrap_iter_T_T_75_3dc93::<Instruction>(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters___copy_impl_378a(
    __first: __wrap_iter<*mut TypeChecker>,
    __last: __wrap_iter<*mut TypeChecker>,
    __out_first: *mut TypeChecker,
) -> __in_out_result_1878 {
    let range: pair<*mut TypeChecker, *mut TypeChecker> =
        __Cr___unwrap_range_T_T_35_4158b::<*mut TypeChecker>(__first, __last);
    let result: __in_out_result<*mut TypeChecker, *mut TypeChecker> = rt::zeroed!(__copy_impl)
        .call_TypeChecker_ptr_b69e(
            range.first,
            range.second,
            __Cr___unwrap_iter_T_62_5a597::<*mut TypeChecker>(__out_first),
        );
    __in_out_result_1878 {
        __in_: __Cr___rewrap_range_T_T_46_4586f::<TypeChecker>(__first, result.__in_),
        __out_: __Cr___rewrap_iter_T_T_75_3dc93::<TypeChecker>(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters___copy_impl_fb9d(
    __first: __wrap_iter<*mut VisitResult>,
    __last: __wrap_iter<*mut VisitResult>,
    __out_first: *mut VisitResult,
) -> __in_out_result_0b41 {
    let range: pair<*mut VisitResult, *mut VisitResult> =
        __Cr___unwrap_range_T_T_35_4158b::<*mut VisitResult>(__first, __last);
    let result: __in_out_result<*mut VisitResult, *mut VisitResult> = rt::zeroed!(__copy_impl)
        .call_VisitResult_ptr_d99b(
            range.first,
            range.second,
            __Cr___unwrap_iter_T_62_5a597::<*mut VisitResult>(__out_first),
        );
    __in_out_result_0b41 {
        __in_: __Cr___rewrap_range_T_T_46_4586f::<VisitResult>(__first, result.__in_),
        __out_: __Cr___rewrap_iter_T_T_75_3dc93::<VisitResult>(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters___copy_impl_058e(
    __first: reverse_iterator___wrap_iter_string_ptr,
    __last: reverse_iterator___wrap_iter_string_ptr,
    __out_first: *mut basic_string<i8>,
) -> __in_out_result_9bb8 {
    let range: pair<reverse_iterator___wrap_iter_string_ptr, reverse_iterator___wrap_iter_string_ptr> =
        __Cr___unwrap_range_T_T_35_8a49b::<reverse_iterator___wrap_iter_string_ptr>(__first, __last);
    let result: __in_out_result_9bb8 = rt::zeroed!(__copy_impl).call_5789(
        range.first,
        range.second,
        __Cr___unwrap_iter_T_62_5a597::<*mut basic_string<i8>>(__out_first),
    );
    __in_out_result_9bb8 {
        __in_: __Cr___rewrap_range_T_T_46_974fb::<reverse_iterator___wrap_iter_string_ptr>(__first, result.__in_),
        __out_: __Cr___rewrap_iter_T_T_75_3dc93::<basic_string<i8>>(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters___copy_impl_ebcf(
    __first: *mut *mut Declaration,
    __last: *mut *mut Declaration,
    __out_first: *mut *mut Declaration,
) -> __in_out_result<*mut *mut Declaration, *mut *mut Declaration> {
    let range: pair<*mut *mut Declaration, *mut *mut Declaration> =
        __Cr___unwrap_range_T_T_35_8c377::<*mut *mut Declaration>(__first, __last);
    let result: __in_out_result<*mut *mut Declaration, *mut *mut Declaration> = rt::zeroed!(__copy_impl)
        .__Cr_call_T_T_T_const_115_34711::<*mut Declaration>(
        range.first,
        range.second,
        __Cr___unwrap_iter_T_62_5a597::<*mut *mut Declaration>(__out_first),
    );
    __in_out_result::<*mut *mut Declaration, *mut *mut Declaration> {
        __in_: __Cr___rewrap_range_T_T_46_1c8f7::<*mut Declaration>(__first, result.__in_),
        __out_: __Cr___rewrap_iter_T_T_75_3dc93::<*mut Declaration>(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_4750(
    __first: __wrap_iter<*mut *const ExternMacro>,
    __last: __wrap_iter<*mut *const ExternMacro>,
    __out_first: __wrap_iter<*mut *const ExternMacro>,
) -> __in_out_result_ae76 {
    let range: pair<*mut *const ExternMacro, *mut *const ExternMacro> =
        __Cr___unwrap_range_T_T_35_4158b::<*mut *const ExternMacro>(__first, __last);
    let result: __in_out_result<*mut *const ExternMacro, *mut *const ExternMacro> =
        rt::zeroed!(__move_backward_impl__ClassicAlgPolicy).__Cr_call_T_T_T_const_110_fe953::<*const ExternMacro>(
            range.first,
            range.second,
            __Cr___unwrap_iter_T_62_94129::<*mut *const ExternMacro>(__out_first),
        );
    __in_out_result_ae76 {
        __in_: __Cr___rewrap_range_T_T_46_4586f::<*const ExternMacro>(__first, result.__in_),
        __out_: __Cr___rewrap_iter_T_T_75_b84a3::<*const ExternMacro>(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_84de(
    __first: *mut basic_string<i8>,
    __last: *mut basic_string<i8>,
    __out_first: *mut basic_string<i8>,
) -> __in_out_result_string_ptr_string_ptr {
    let range: pair_string_ptr_string_ptr = __Cr___unwrap_range_T_T_35_8c377::<*mut basic_string<i8>>(__first, __last);
    let result: __in_out_result_string_ptr_string_ptr = rt::zeroed!(__move_backward_impl__ClassicAlgPolicy)
        .__Cr_call_string_ptr_string_ptr_string_ptr_string_ptr_string_ptr_string_ptr_const_45_4c2c4(
            range.first,
            range.second,
            __Cr___unwrap_iter_T_62_5a597::<*mut basic_string<i8>>(__out_first),
        );
    __in_out_result_string_ptr_string_ptr {
        __in_: __Cr___rewrap_range_T_T_46_1c8f7::<basic_string<i8>>(__first, result.__in_),
        __out_: __Cr___rewrap_iter_T_T_75_3dc93::<basic_string<i8>>(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_00b6(
    __first: *mut Field,
    __last: *mut Field,
    __out_first: *mut Field,
) -> __in_out_result<*mut Field, *mut Field> {
    let range: pair<*mut Field, *mut Field> = __Cr___unwrap_range_T_T_35_8c377::<*mut Field>(__first, __last);
    let result: __in_out_result<*mut Field, *mut Field> = rt::zeroed!(__move_backward_impl__ClassicAlgPolicy)
        .call_Field_ptr_Field_ptr_Field_ptr(
            range.first,
            range.second,
            __Cr___unwrap_iter_T_62_5a597::<*mut Field>(__out_first),
        );
    __in_out_result::<*mut Field, *mut Field> {
        __in_: __Cr___rewrap_range_T_T_46_1c8f7::<Field>(__first, result.__in_),
        __out_: __Cr___rewrap_iter_T_T_75_3dc93::<Field>(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_913f(
    __first: *mut Instruction,
    __last: *mut Instruction,
    __out_first: *mut Instruction,
) -> __in_out_result<*mut Instruction, *mut Instruction> {
    let range: pair<*mut Instruction, *mut Instruction> =
        __Cr___unwrap_range_T_T_35_8c377::<*mut Instruction>(__first, __last);
    let result: __in_out_result<*mut Instruction, *mut Instruction> =
        rt::zeroed!(__move_backward_impl__ClassicAlgPolicy).call_Instruction_ptr_7fe2(
            range.first,
            range.second,
            __Cr___unwrap_iter_T_62_5a597::<*mut Instruction>(__out_first),
        );
    __in_out_result::<*mut Instruction, *mut Instruction> {
        __in_: __Cr___rewrap_range_T_T_46_1c8f7::<Instruction>(__first, result.__in_),
        __out_: __Cr___rewrap_iter_T_T_75_3dc93::<Instruction>(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_f247(
    __first: *mut TypeChecker,
    __last: *mut TypeChecker,
    __out_first: *mut TypeChecker,
) -> __in_out_result<*mut TypeChecker, *mut TypeChecker> {
    let range: pair<*mut TypeChecker, *mut TypeChecker> =
        __Cr___unwrap_range_T_T_35_8c377::<*mut TypeChecker>(__first, __last);
    let result: __in_out_result<*mut TypeChecker, *mut TypeChecker> =
        rt::zeroed!(__move_backward_impl__ClassicAlgPolicy).call_TypeChecker_ptr_eb93(
            range.first,
            range.second,
            __Cr___unwrap_iter_T_62_5a597::<*mut TypeChecker>(__out_first),
        );
    __in_out_result::<*mut TypeChecker, *mut TypeChecker> {
        __in_: __Cr___rewrap_range_T_T_46_1c8f7::<TypeChecker>(__first, result.__in_),
        __out_: __Cr___rewrap_iter_T_T_75_3dc93::<TypeChecker>(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_aabb(
    __first: *mut VisitResult,
    __last: *mut VisitResult,
    __out_first: *mut VisitResult,
) -> __in_out_result<*mut VisitResult, *mut VisitResult> {
    let range: pair<*mut VisitResult, *mut VisitResult> =
        __Cr___unwrap_range_T_T_35_8c377::<*mut VisitResult>(__first, __last);
    let result: __in_out_result<*mut VisitResult, *mut VisitResult> =
        rt::zeroed!(__move_backward_impl__ClassicAlgPolicy).call_VisitResult_ptr_7983(
            range.first,
            range.second,
            __Cr___unwrap_iter_T_62_5a597::<*mut VisitResult>(__out_first),
        );
    __in_out_result::<*mut VisitResult, *mut VisitResult> {
        __in_: __Cr___rewrap_range_T_T_46_1c8f7::<VisitResult>(__first, result.__in_),
        __out_: __Cr___rewrap_iter_T_T_75_3dc93::<VisitResult>(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_39aa(
    __first: *mut *const ExternMacro,
    __last: *mut *const ExternMacro,
    __out_first: __wrap_iter<*mut *const ExternMacro>,
) -> __in_out_result_6296 {
    let range: pair<*mut *const ExternMacro, *mut *const ExternMacro> =
        __Cr___unwrap_range_T_T_35_8c377::<*mut *const ExternMacro>(__first, __last);
    let result: __in_out_result<*mut *const ExternMacro, *mut *const ExternMacro> =
        rt::zeroed!(__move_impl__ClassicAlgPolicy).__Cr_call_T_T_T_const_104_c9459::<*const ExternMacro>(
            range.first,
            range.second,
            __Cr___unwrap_iter_T_62_94129::<*mut *const ExternMacro>(__out_first),
        );
    __in_out_result_6296 {
        __in_: __Cr___rewrap_range_T_T_46_1c8f7::<*const ExternMacro>(__first, result.__in_),
        __out_: __Cr___rewrap_iter_T_T_75_b84a3::<*const ExternMacro>(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_5877(
    __first: __wrap_iter<*mut *const ExternMacro>,
    __last: __wrap_iter<*mut *const ExternMacro>,
    __out_first: __wrap_iter<*mut *const ExternMacro>,
) -> __in_out_result_ae76 {
    let range: pair<*mut *const ExternMacro, *mut *const ExternMacro> =
        __Cr___unwrap_range_T_T_35_4158b::<*mut *const ExternMacro>(__first, __last);
    let result: __in_out_result<*mut *const ExternMacro, *mut *const ExternMacro> =
        rt::zeroed!(__move_impl__ClassicAlgPolicy).__Cr_call_T_T_T_const_104_c9459::<*const ExternMacro>(
            range.first,
            range.second,
            __Cr___unwrap_iter_T_62_94129::<*mut *const ExternMacro>(__out_first),
        );
    __in_out_result_ae76 {
        __in_: __Cr___rewrap_range_T_T_46_4586f::<*const ExternMacro>(__first, result.__in_),
        __out_: __Cr___rewrap_iter_T_T_75_b84a3::<*const ExternMacro>(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_0c7f(
    __first: reverse_iterator<*mut *const ExternMacro>,
    __last: reverse_iterator<*mut *const ExternMacro>,
    __out_first: reverse_iterator<__wrap_iter<*mut *const ExternMacro>>,
) -> __in_out_result_ed49 {
    let range: pair_df3e =
        __Cr___unwrap_range_T_T_35_8a49b::<reverse_iterator<*mut *const ExternMacro>>(__first, __last);
    let result: __in_out_result_ed49 = rt::zeroed!(__move_impl__ClassicAlgPolicy)
        .__Cr_call_T_T_T_const_44_9d769::<*const ExternMacro>(
            range.first,
            range.second,
            __Cr___unwrap_iter_T_62_4b333::<reverse_iterator<__wrap_iter<*mut *const ExternMacro>>>(__out_first),
        );
    __in_out_result_ed49 {
        __in_: __Cr___rewrap_range_T_T_46_974fb::<reverse_iterator<*mut *const ExternMacro>>(__first, result.__in_),
        __out_: __Cr___rewrap_iter_T_T_75_2e6a1::<reverse_iterator<__wrap_iter<*mut *const ExternMacro>>>(
            __out_first,
            result.__out_,
        ),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_a47b(
    __first: *mut basic_string<i8>,
    __last: *mut basic_string<i8>,
    __out_first: *mut basic_string<i8>,
) -> __in_out_result_string_ptr_string_ptr {
    let range: pair_string_ptr_string_ptr = __Cr___unwrap_range_T_T_35_8c377::<*mut basic_string<i8>>(__first, __last);
    let result: __in_out_result_string_ptr_string_ptr = rt::zeroed!(__move_impl__ClassicAlgPolicy).call_string_ptr(
        range.first,
        range.second,
        __Cr___unwrap_iter_T_62_5a597::<*mut basic_string<i8>>(__out_first),
    );
    __in_out_result_string_ptr_string_ptr {
        __in_: __Cr___rewrap_range_T_T_46_1c8f7::<basic_string<i8>>(__first, result.__in_),
        __out_: __Cr___rewrap_iter_T_T_75_3dc93::<basic_string<i8>>(__out_first, result.__out_),
    }
}
