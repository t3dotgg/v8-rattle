//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__algorithm/move.h

use crate::lib::__algorithm::iterator_operations::_IterOps__ClassicAlgPolicy;
use crate::lib::__algorithm::move_::__move_impl__ClassicAlgPolicy;
use crate::src::d8::async_hooks_wrapper::AsyncContext;
use crate::src::d8::copies::lib::__algorithm::copy_move_common::{
    __copy_move_unwrap_iters_a9a3, __copy_move_unwrap_iters_c884, __copy_move_unwrap_iters_ccfb,
    __copy_trivial_impl_AsyncContext_ptr_fd3e,
};
use crate::src::d8::copies::lib::__algorithm::in_out_result::{
    __in_out_result_1bf1, __in_out_result_ac9c, __in_out_result_da2f,
};
use crate::src::d8::copies::lib::__memory::unique_ptr::unique_ptr_SerializationData;
use crate::src::d8::copies::lib::tuple::tuple_Global_Promise_67ea;

impl __move_impl__ClassicAlgPolicy {
    #[inline]
    pub unsafe fn call_703b(
        self,
        mut __first: *mut tuple_Global_Promise_67ea,
        __last: *mut tuple_Global_Promise_67ea,
        mut __result: *mut tuple_Global_Promise_67ea,
    ) -> __in_out_result_ac9c {
        while __first != __last {
            tuple_Global_Promise_67ea::op_assign(__result, _IterOps__ClassicAlgPolicy::__iter_move_1f23(__first));
            __first = __first.add(1);
            __result = __result.add(1);
        }
        __in_out_result_ac9c { __in_: __first, __out_: __result }
    }

    #[inline]
    pub unsafe fn call_ba05(
        self,
        mut __first: *mut unique_ptr_SerializationData,
        __last: *mut unique_ptr_SerializationData,
        mut __result: *mut unique_ptr_SerializationData,
    ) -> __in_out_result_da2f {
        while __first != __last {
            unique_ptr_SerializationData::op_assign(__result, _IterOps__ClassicAlgPolicy::__iter_move_9551(__first));
            __first = __first.add(1);
            __result = __result.add(1);
        }
        __in_out_result_da2f { __in_: __first, __out_: __result }
    }

    // At this point, the iterators have been unwrapped so any `contiguous_iterator` has been unwrapped to a pointer.
    #[inline]
    pub unsafe fn call_AsyncContext_ptr_071a(
        self,
        __first: *mut *mut AsyncContext,
        __last: *mut *mut AsyncContext,
        __result: *mut *mut AsyncContext,
    ) -> __in_out_result_1bf1 {
        __copy_trivial_impl_AsyncContext_ptr_fd3e(__first, __last, __result)
    }
}

#[inline]
pub unsafe fn __move_95dc(
    __first: *mut tuple_Global_Promise_67ea,
    __last: *mut tuple_Global_Promise_67ea,
    __result: *mut tuple_Global_Promise_67ea,
) -> __in_out_result_ac9c {
    __copy_move_unwrap_iters_ccfb(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_cdd2(
    __first: *mut unique_ptr_SerializationData,
    __last: *mut unique_ptr_SerializationData,
    __result: *mut unique_ptr_SerializationData,
) -> __in_out_result_da2f {
    __copy_move_unwrap_iters_c884(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_5a19(
    __first: *mut *mut AsyncContext,
    __last: *mut *mut AsyncContext,
    __result: *mut *mut AsyncContext,
) -> __in_out_result_1bf1 {
    __copy_move_unwrap_iters_a9a3(__first, __last, __result)
}

#[inline]
pub unsafe fn move__e74a(
    __first: *mut tuple_Global_Promise_67ea,
    __last: *mut tuple_Global_Promise_67ea,
    __result: *mut tuple_Global_Promise_67ea,
) -> *mut tuple_Global_Promise_67ea {
    __move_95dc(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn move__48b1(
    __first: *mut unique_ptr_SerializationData,
    __last: *mut unique_ptr_SerializationData,
    __result: *mut unique_ptr_SerializationData,
) -> *mut unique_ptr_SerializationData {
    __move_cdd2(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn move__82ad(
    __first: *mut *mut AsyncContext,
    __last: *mut *mut AsyncContext,
    __result: *mut *mut AsyncContext,
) -> *mut *mut AsyncContext {
    __move_5a19(__first, __last, __result).__out_
}
