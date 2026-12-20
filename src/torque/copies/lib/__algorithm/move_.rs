//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__algorithm/move.h

use crate::lib::__algorithm::in_out_result::{
    __in_out_result_string_ptr_ptr_string_ptr_ptr, __in_out_result_string_ptr_string_ptr,
};
use crate::lib::__algorithm::iterator_operations::_IterOps__ClassicAlgPolicy;
use crate::lib::__algorithm::move_::__move_impl__ClassicAlgPolicy;
use crate::lib::string::string;
use crate::src::torque::ast::Identifier;
use crate::src::torque::cfg::Block;
use crate::src::torque::copies::lib::__algorithm::copy_move_common::{
    __Cr___copy_trivial_impl_const_Type_ptr_const_Type_ptr_Type_ptr_ptr_Type_ptr_ptr_Type_ptr_ptr_58_b312b,
    __copy_move_unwrap_iters_0c7f, __copy_move_unwrap_iters_303e, __copy_move_unwrap_iters_326a,
    __copy_move_unwrap_iters_3900, __copy_move_unwrap_iters_39aa, __copy_move_unwrap_iters_5877,
    __copy_move_unwrap_iters_5a9f, __copy_move_unwrap_iters_62a6, __copy_move_unwrap_iters_7c27,
    __copy_move_unwrap_iters_a47b, __copy_trivial_impl_5164, __copy_trivial_impl_Block_ptr_Block_ptr,
    __copy_trivial_impl_Block_ptr_ptr_Block_ptr_ptr, __copy_trivial_impl_Identifier_ptr_Identifier_ptr,
    __copy_trivial_impl_d04f, __copy_trivial_impl_string_ptr_string_ptr,
};
use crate::src::torque::copies::lib::__algorithm::in_out_result::{
    __in_out_result_36e7, __in_out_result_43e5, __in_out_result_49e8, __in_out_result_6296,
    __in_out_result_Block_ptr_ptr_Block_ptr_ptr, __in_out_result_Type_ptr_ptr_Type_ptr_ptr, __in_out_result_ae76,
    __in_out_result_b3b0, __in_out_result_ed49,
};
use crate::src::torque::copies::lib::__iterator::reverse_iterator::{
    op_ne_31b7, reverse_iterator_ExternMacro_ptr_ptr, reverse_iterator___wrap_iter_ExternMacro_ptr_ptr,
};
use crate::src::torque::copies::lib::__iterator::wrap_iter::__wrap_iter_ExternMacro_ptr_ptr;
use crate::src::torque::copies::lib::map::JsonObject;
use crate::src::torque::declarable::ExternMacro;
use crate::src::torque::types::Type;

impl __move_impl__ClassicAlgPolicy {
    #[inline]
    pub unsafe fn call_94ca(
        self,
        mut __first: reverse_iterator_ExternMacro_ptr_ptr,
        __last: reverse_iterator_ExternMacro_ptr_ptr,
        mut __result: reverse_iterator___wrap_iter_ExternMacro_ptr_ptr,
    ) -> __in_out_result_ed49 {
        while op_ne_31b7(__first, __last) {
            *__result.op_deref() = *_IterOps__ClassicAlgPolicy::__iter_move_5713(__first);
            reverse_iterator_ExternMacro_ptr_ptr::op_inc(&raw mut __first);
            reverse_iterator___wrap_iter_ExternMacro_ptr_ptr::op_inc(&raw mut __result);
        }
        __in_out_result_ed49 { __in_: __first, __out_: __result }
    }

    #[inline]
    pub unsafe fn __Cr_call_string_ptr_string_ptr_string_ptr_string_ptr_string_ptr_string_ptr_const_44_7771e(
        self,
        mut __first: *mut string,
        __last: *mut string,
        mut __result: *mut string,
    ) -> __in_out_result_string_ptr_string_ptr {
        while __first != __last {
            string::__Cr_op_assign_string_ref_7549b(
                __result,
                _IterOps__ClassicAlgPolicy::__Cr___iter_move_string_ptr_ref_0_string_ptr_ref_117_b7a65(__first),
            );
            __first = __first.add(1);
            __result = __result.add(1);
        }
        __in_out_result_string_ptr_string_ptr { __in_: __first, __out_: __result }
    }

    // At this point, the iterators have been unwrapped so any `contiguous_iterator` has been unwrapped to a pointer.
    #[inline]
    pub unsafe fn call_f537(
        self,
        __first: *mut *const JsonObject,
        __last: *mut *const JsonObject,
        __result: *mut *const JsonObject,
    ) -> __in_out_result_36e7 {
        __copy_trivial_impl_d04f(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_0d2b(
        self,
        __first: *mut *const ExternMacro,
        __last: *mut *const ExternMacro,
        __result: *mut *const ExternMacro,
    ) -> __in_out_result_43e5 {
        __copy_trivial_impl_5164(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_const_Type_ptr_const_Type_ptr_0(
        self,
        __first: *mut *const Type,
        __last: *mut *const Type,
        __result: *mut *const Type,
    ) -> __in_out_result_Type_ptr_ptr_Type_ptr_ptr {
        __Cr___copy_trivial_impl_const_Type_ptr_const_Type_ptr_Type_ptr_ptr_Type_ptr_ptr_Type_ptr_ptr_58_b312b(
            __first, __last, __result,
        )
    }

    #[inline]
    pub unsafe fn __Cr_call_string_ptr_string_ptr_0_string_ptr_ptr_string_ptr_ptr_string_ptr_ptr_co_d8f12(
        self,
        __first: *mut *mut string,
        __last: *mut *mut string,
        __result: *mut *mut string,
    ) -> __in_out_result_string_ptr_ptr_string_ptr_ptr {
        __copy_trivial_impl_string_ptr_string_ptr(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_Block_ptr_ptr_Block_ptr_ptr_0(
        self,
        __first: *mut *mut *mut Block,
        __last: *mut *mut *mut Block,
        __result: *mut *mut *mut Block,
    ) -> __in_out_result_b3b0 {
        __copy_trivial_impl_Block_ptr_ptr_Block_ptr_ptr(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_Block_ptr_Block_ptr_0(
        self,
        __first: *mut *mut Block,
        __last: *mut *mut Block,
        __result: *mut *mut Block,
    ) -> __in_out_result_Block_ptr_ptr_Block_ptr_ptr {
        __copy_trivial_impl_Block_ptr_Block_ptr(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_Identifier_ptr_Identifier_ptr_0(
        self,
        __first: *mut *mut Identifier,
        __last: *mut *mut Identifier,
        __result: *mut *mut Identifier,
    ) -> __in_out_result_49e8 {
        __copy_trivial_impl_Identifier_ptr_Identifier_ptr(__first, __last, __result)
    }
}

#[inline]
pub unsafe fn __move_fe99(
    __first: *mut *const JsonObject,
    __last: *mut *const JsonObject,
    __result: *mut *const JsonObject,
) -> __in_out_result_36e7 {
    __copy_move_unwrap_iters_3900(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_3c3c(
    __first: *mut *const ExternMacro,
    __last: *mut *const ExternMacro,
    __result: __wrap_iter_ExternMacro_ptr_ptr,
) -> __in_out_result_6296 {
    __copy_move_unwrap_iters_39aa(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_6e5d(
    __first: *mut *const Type,
    __last: *mut *const Type,
    __result: *mut *const Type,
) -> __in_out_result_Type_ptr_ptr_Type_ptr_ptr {
    __copy_move_unwrap_iters_303e(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_d43c(
    __first: __wrap_iter_ExternMacro_ptr_ptr,
    __last: __wrap_iter_ExternMacro_ptr_ptr,
    __result: __wrap_iter_ExternMacro_ptr_ptr,
) -> __in_out_result_ae76 {
    __copy_move_unwrap_iters_5877(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_7c98(
    __first: reverse_iterator_ExternMacro_ptr_ptr,
    __last: reverse_iterator_ExternMacro_ptr_ptr,
    __result: reverse_iterator___wrap_iter_ExternMacro_ptr_ptr,
) -> __in_out_result_ed49 {
    __copy_move_unwrap_iters_0c7f(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_8809(
    __first: *mut *mut string,
    __last: *mut *mut string,
    __result: *mut *mut string,
) -> __in_out_result_string_ptr_ptr_string_ptr_ptr {
    __copy_move_unwrap_iters_326a(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_467d(
    __first: *mut string,
    __last: *mut string,
    __result: *mut string,
) -> __in_out_result_string_ptr_string_ptr {
    __copy_move_unwrap_iters_a47b(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_5259(
    __first: *mut *mut *mut Block,
    __last: *mut *mut *mut Block,
    __result: *mut *mut *mut Block,
) -> __in_out_result_b3b0 {
    __copy_move_unwrap_iters_62a6(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_6c69(
    __first: *mut *mut Block,
    __last: *mut *mut Block,
    __result: *mut *mut Block,
) -> __in_out_result_Block_ptr_ptr_Block_ptr_ptr {
    __copy_move_unwrap_iters_5a9f(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_8372(
    __first: *mut *mut Identifier,
    __last: *mut *mut Identifier,
    __result: *mut *mut Identifier,
) -> __in_out_result_49e8 {
    __copy_move_unwrap_iters_7c27(__first, __last, __result)
}

#[inline]
pub unsafe fn move__3eb2(
    __first: *mut *const JsonObject,
    __last: *mut *const JsonObject,
    __result: *mut *const JsonObject,
) -> *mut *const JsonObject {
    __move_fe99(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn move__Type_ptr_ptr_Type_ptr_ptr(
    __first: *mut *const Type,
    __last: *mut *const Type,
    __result: *mut *const Type,
) -> *mut *const Type {
    __move_6e5d(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn move__string_ptr_ptr_string_ptr_ptr(
    __first: *mut *mut string,
    __last: *mut *mut string,
    __result: *mut *mut string,
) -> *mut *mut string {
    __move_8809(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn move__string_ptr_string_ptr(
    __first: *mut string,
    __last: *mut string,
    __result: *mut string,
) -> *mut string {
    __move_467d(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn move__f592(
    __first: *mut *mut *mut Block,
    __last: *mut *mut *mut Block,
    __result: *mut *mut *mut Block,
) -> *mut *mut *mut Block {
    __move_5259(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn move__Block_ptr_ptr_Block_ptr_ptr(
    __first: *mut *mut Block,
    __last: *mut *mut Block,
    __result: *mut *mut Block,
) -> *mut *mut Block {
    __move_6c69(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn move__f63f(
    __first: *mut *mut Identifier,
    __last: *mut *mut Identifier,
    __result: *mut *mut Identifier,
) -> *mut *mut Identifier {
    __move_8372(__first, __last, __result).__out_
}
