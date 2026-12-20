//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__algorithm/move_backward.h

use crate::lib::__algorithm::in_out_result::{
    __in_out_result_string_ptr_ptr_string_ptr_ptr, __in_out_result_string_ptr_string_ptr,
};
use crate::lib::__algorithm::iterator_operations::_IterOps__ClassicAlgPolicy;
use crate::lib::__algorithm::move_backward::__move_backward_impl__ClassicAlgPolicy;
use crate::lib::string::string;
use crate::src::torque::ast::{Declaration, Identifier};
use crate::src::torque::cfg::Block;
use crate::src::torque::copies::lib::__algorithm::copy_move_common::{
    __copy_backward_trivial_impl_38d6, __copy_backward_trivial_impl_Block_ptr_ptr_Block_ptr_ptr,
    __copy_backward_trivial_impl_Declaration_ptr_Declaration_ptr,
    __copy_backward_trivial_impl_Identifier_ptr_Identifier_ptr,
    __copy_backward_trivial_impl_const_Type_ptr_const_Type_ptr, __copy_backward_trivial_impl_e99c,
    __copy_backward_trivial_impl_string_ptr_string_ptr, __copy_move_unwrap_iters_00b6, __copy_move_unwrap_iters_1903,
    __copy_move_unwrap_iters_232d, __copy_move_unwrap_iters_4750, __copy_move_unwrap_iters_5efc,
    __copy_move_unwrap_iters_5f07, __copy_move_unwrap_iters_84de, __copy_move_unwrap_iters_8d7b,
    __copy_move_unwrap_iters_913f, __copy_move_unwrap_iters_aabb, __copy_move_unwrap_iters_bcb9,
    __copy_move_unwrap_iters_f247,
};
use crate::src::torque::copies::lib::__algorithm::in_out_result::{
    __in_out_result_36e7, __in_out_result_43e5, __in_out_result_49e8, __in_out_result_72b7,
    __in_out_result_Field_ptr_Field_ptr, __in_out_result_Instruction_ptr_Instruction_ptr,
    __in_out_result_TypeChecker_ptr_TypeChecker_ptr, __in_out_result_Type_ptr_ptr_Type_ptr_ptr,
    __in_out_result_VisitResult_ptr_VisitResult_ptr, __in_out_result_ae76, __in_out_result_b3b0,
};
use crate::src::torque::copies::lib::__iterator::wrap_iter::__wrap_iter_ExternMacro_ptr_ptr;
use crate::src::torque::copies::lib::map::JsonObject;
use crate::src::torque::declarable::ExternMacro;
use crate::src::torque::instructions::Instruction;
use crate::src::torque::types::{Field, Type, TypeChecker, VisitResult};

impl __move_backward_impl__ClassicAlgPolicy {
    #[inline]
    pub unsafe fn __Cr_call_string_ptr_string_ptr_string_ptr_string_ptr_string_ptr_string_ptr_const_45_4c2c4(
        self,
        __first: *mut string,
        __last: *mut string,
        mut __result: *mut string,
    ) -> __in_out_result_string_ptr_string_ptr {
        let mut last_iter =
            _IterOps__ClassicAlgPolicy::__Cr_next_string_ptr_string_ptr_string_ptr_143_6a372(__first, __last);
        let original_last_iter = last_iter;
        while __first != last_iter {
            let a_1 = _IterOps__ClassicAlgPolicy::__Cr___iter_move_string_ptr_ref_0_string_ptr_ref_117_b7a65({
                last_iter = last_iter.sub(1);
                last_iter
            });
            string::__Cr_op_assign_string_ref_7549b(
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
    ) -> __in_out_result_Field_ptr_Field_ptr {
        let mut last_iter = _IterOps__ClassicAlgPolicy::next_Field_ptr(__first, __last);
        let original_last_iter = last_iter;
        while __first != last_iter {
            let a_1 = _IterOps__ClassicAlgPolicy::__iter_move_Field_ptr_ref_0({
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
        __in_out_result_Field_ptr_Field_ptr { __in_: original_last_iter, __out_: __result }
    }

    #[inline]
    pub unsafe fn call_Instruction_ptr_7fe2(
        self,
        __first: *mut Instruction,
        __last: *mut Instruction,
        mut __result: *mut Instruction,
    ) -> __in_out_result_Instruction_ptr_Instruction_ptr {
        let mut last_iter = _IterOps__ClassicAlgPolicy::next_Instruction_ptr(__first, __last);
        let original_last_iter = last_iter;
        while __first != last_iter {
            let a_1 = _IterOps__ClassicAlgPolicy::__iter_move_Instruction_ptr_ref_0({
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
        __in_out_result_Instruction_ptr_Instruction_ptr { __in_: original_last_iter, __out_: __result }
    }

    #[inline]
    pub unsafe fn call_TypeChecker_ptr_eb93(
        self,
        __first: *mut TypeChecker,
        __last: *mut TypeChecker,
        mut __result: *mut TypeChecker,
    ) -> __in_out_result_TypeChecker_ptr_TypeChecker_ptr {
        let mut last_iter = _IterOps__ClassicAlgPolicy::next_TypeChecker_ptr(__first, __last);
        let original_last_iter = last_iter;
        while __first != last_iter {
            let a_1 = _IterOps__ClassicAlgPolicy::__iter_move_TypeChecker_ptr_ref_0({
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
        __in_out_result_TypeChecker_ptr_TypeChecker_ptr { __in_: original_last_iter, __out_: __result }
    }

    #[inline]
    pub unsafe fn call_VisitResult_ptr_7983(
        self,
        __first: *mut VisitResult,
        __last: *mut VisitResult,
        mut __result: *mut VisitResult,
    ) -> __in_out_result_VisitResult_ptr_VisitResult_ptr {
        let mut last_iter = _IterOps__ClassicAlgPolicy::next_VisitResult_ptr(__first, __last);
        let original_last_iter = last_iter;
        while __first != last_iter {
            let a_1 = _IterOps__ClassicAlgPolicy::__iter_move_VisitResult_ptr_ref_0({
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
        __in_out_result_VisitResult_ptr_VisitResult_ptr { __in_: original_last_iter, __out_: __result }
    }

    // At this point, the iterators have been unwrapped so any `contiguous_iterator` has been unwrapped to a pointer.
    #[inline]
    pub unsafe fn call_1f34(
        self,
        __first: *mut *const JsonObject,
        __last: *mut *const JsonObject,
        __result: *mut *const JsonObject,
    ) -> __in_out_result_36e7 {
        __copy_backward_trivial_impl_38d6(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_d1d6(
        self,
        __first: *mut *const ExternMacro,
        __last: *mut *const ExternMacro,
        __result: *mut *const ExternMacro,
    ) -> __in_out_result_43e5 {
        __copy_backward_trivial_impl_e99c(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_const_Type_ptr_const_Type_ptr_0(
        self,
        __first: *mut *const Type,
        __last: *mut *const Type,
        __result: *mut *const Type,
    ) -> __in_out_result_Type_ptr_ptr_Type_ptr_ptr {
        __copy_backward_trivial_impl_const_Type_ptr_const_Type_ptr(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn __Cr_call_string_ptr_string_ptr_0_string_ptr_ptr_string_ptr_ptr_string_ptr_ptr_co_c5342(
        self,
        __first: *mut *mut string,
        __last: *mut *mut string,
        __result: *mut *mut string,
    ) -> __in_out_result_string_ptr_ptr_string_ptr_ptr {
        __copy_backward_trivial_impl_string_ptr_string_ptr(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_Block_ptr_ptr_Block_ptr_ptr_0(
        self,
        __first: *mut *mut *mut Block,
        __last: *mut *mut *mut Block,
        __result: *mut *mut *mut Block,
    ) -> __in_out_result_b3b0 {
        __copy_backward_trivial_impl_Block_ptr_ptr_Block_ptr_ptr(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_Declaration_ptr_3e31(
        self,
        __first: *mut *mut Declaration,
        __last: *mut *mut Declaration,
        __result: *mut *mut Declaration,
    ) -> __in_out_result_72b7 {
        __copy_backward_trivial_impl_Declaration_ptr_Declaration_ptr(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_Identifier_ptr_Identifier_ptr_0(
        self,
        __first: *mut *mut Identifier,
        __last: *mut *mut Identifier,
        __result: *mut *mut Identifier,
    ) -> __in_out_result_49e8 {
        __copy_backward_trivial_impl_Identifier_ptr_Identifier_ptr(__first, __last, __result)
    }
}

#[inline]
pub unsafe fn __move_backward_cefd(
    __first: *mut *const JsonObject,
    __last: *mut *const JsonObject,
    __result: *mut *const JsonObject,
) -> __in_out_result_36e7 {
    __copy_move_unwrap_iters_232d(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_backward_0578(
    __first: *mut *const Type,
    __last: *mut *const Type,
    __result: *mut *const Type,
) -> __in_out_result_Type_ptr_ptr_Type_ptr_ptr {
    __copy_move_unwrap_iters_5efc(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_backward_9580(
    __first: __wrap_iter_ExternMacro_ptr_ptr,
    __last: __wrap_iter_ExternMacro_ptr_ptr,
    __result: __wrap_iter_ExternMacro_ptr_ptr,
) -> __in_out_result_ae76 {
    __copy_move_unwrap_iters_4750(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_backward_c2f9(
    __first: *mut *mut string,
    __last: *mut *mut string,
    __result: *mut *mut string,
) -> __in_out_result_string_ptr_ptr_string_ptr_ptr {
    __copy_move_unwrap_iters_5f07(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_backward_e173(
    __first: *mut string,
    __last: *mut string,
    __result: *mut string,
) -> __in_out_result_string_ptr_string_ptr {
    __copy_move_unwrap_iters_84de(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_backward_4994(
    __first: *mut *mut *mut Block,
    __last: *mut *mut *mut Block,
    __result: *mut *mut *mut Block,
) -> __in_out_result_b3b0 {
    __copy_move_unwrap_iters_1903(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_backward_bf87(
    __first: *mut *mut Declaration,
    __last: *mut *mut Declaration,
    __result: *mut *mut Declaration,
) -> __in_out_result_72b7 {
    __copy_move_unwrap_iters_bcb9(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_backward_d41b(
    __first: *mut Field,
    __last: *mut Field,
    __result: *mut Field,
) -> __in_out_result_Field_ptr_Field_ptr {
    __copy_move_unwrap_iters_00b6(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_backward_e338(
    __first: *mut *mut Identifier,
    __last: *mut *mut Identifier,
    __result: *mut *mut Identifier,
) -> __in_out_result_49e8 {
    __copy_move_unwrap_iters_8d7b(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_backward_3251(
    __first: *mut Instruction,
    __last: *mut Instruction,
    __result: *mut Instruction,
) -> __in_out_result_Instruction_ptr_Instruction_ptr {
    __copy_move_unwrap_iters_913f(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_backward_5bdf(
    __first: *mut TypeChecker,
    __last: *mut TypeChecker,
    __result: *mut TypeChecker,
) -> __in_out_result_TypeChecker_ptr_TypeChecker_ptr {
    __copy_move_unwrap_iters_f247(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_backward_8df5(
    __first: *mut VisitResult,
    __last: *mut VisitResult,
    __result: *mut VisitResult,
) -> __in_out_result_VisitResult_ptr_VisitResult_ptr {
    __copy_move_unwrap_iters_aabb(__first, __last, __result)
}

#[inline]
pub unsafe fn move_backward_323d(
    __first: *mut *const JsonObject,
    __last: *mut *const JsonObject,
    __result: *mut *const JsonObject,
) -> *mut *const JsonObject {
    __move_backward_cefd(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn move_backward_Type_ptr_ptr_Type_ptr_ptr(
    __first: *mut *const Type,
    __last: *mut *const Type,
    __result: *mut *const Type,
) -> *mut *const Type {
    __move_backward_0578(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn move_backward_string_ptr_ptr_string_ptr_ptr(
    __first: *mut *mut string,
    __last: *mut *mut string,
    __result: *mut *mut string,
) -> *mut *mut string {
    __move_backward_c2f9(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn move_backward_string_ptr_string_ptr(
    __first: *mut string,
    __last: *mut string,
    __result: *mut string,
) -> *mut string {
    __move_backward_e173(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn move_backward_8139(
    __first: *mut *mut *mut Block,
    __last: *mut *mut *mut Block,
    __result: *mut *mut *mut Block,
) -> *mut *mut *mut Block {
    __move_backward_4994(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn move_backward_b4ab(
    __first: *mut *mut Declaration,
    __last: *mut *mut Declaration,
    __result: *mut *mut Declaration,
) -> *mut *mut Declaration {
    __move_backward_bf87(__first, __last, __result).__out_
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
pub unsafe fn move_backward_87c4(
    __first: *mut *mut Identifier,
    __last: *mut *mut Identifier,
    __result: *mut *mut Identifier,
) -> *mut *mut Identifier {
    __move_backward_e338(__first, __last, __result).__out_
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
