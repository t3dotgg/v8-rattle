// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__type_traits/invoke.h

use crate::include::libplatform::libplatform::MessageLoopBehavior;
use crate::include::v8_persistent_handle::Global_ArrayBuffer;
use crate::lib::__functional::identity::__identity;
use crate::lib::__type_traits::invoke::__invoke_void_return_wrapper_void_1;
use crate::src::d8::copies::lib::__algorithm::find::__find_generic_ac3d_Lambda;
use crate::src::d8::copies::src::base::once::CallOnce_FunctionCallbackInfo_Value_ptr_Lambda;
use crate::src::d8::d8::{
    Shell_CompleteMessageLoop_Lambda_7983, Shell_CompleteMessageLoop_Lambda_7995, Shell_EmptyMessageQueues_Lambda,
};

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_1d67f(
    __args: *mut CallOnce_FunctionCallbackInfo_Value_ptr_Lambda,
) {
    CallOnce_FunctionCallbackInfo_Value_ptr_Lambda::call(__args);
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_6a982(
    __args: *mut Shell_CompleteMessageLoop_Lambda_7983,
) -> MessageLoopBehavior {
    Shell_CompleteMessageLoop_Lambda_7983::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_d7723(
    __args: *mut Shell_CompleteMessageLoop_Lambda_7995,
) -> MessageLoopBehavior {
    Shell_CompleteMessageLoop_Lambda_7995::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_460f3(
    __args: *mut Shell_EmptyMessageQueues_Lambda,
) -> MessageLoopBehavior {
    Shell_EmptyMessageQueues_Lambda::call(__args)
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_1c04(
    __args: *mut __find_generic_ac3d_Lambda,
    __args_2: *mut Global_ArrayBuffer,
) -> bool {
    __find_generic_ac3d_Lambda::call_Global_ArrayBuffer_ref(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke___identity_ref_0a2c(
    __args: __identity,
    __args_2: *mut Global_ArrayBuffer,
) -> *mut Global_ArrayBuffer {
    __args.call_Global_ArrayBuffer_ref(__args_2)
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __invoke_void_return_wrapper_MessageLoopBehavior_0 {
    pub _empty: u8,
}

impl __invoke_void_return_wrapper_MessageLoopBehavior_0 {
    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_13f04(
        __args: *mut Shell_CompleteMessageLoop_Lambda_7983,
    ) -> MessageLoopBehavior {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_6a982(__args)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_cdfbd(
        __args: *mut Shell_CompleteMessageLoop_Lambda_7995,
    ) -> MessageLoopBehavior {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_d7723(__args)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_597cf(
        __args: *mut Shell_EmptyMessageQueues_Lambda,
    ) -> MessageLoopBehavior {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_460f3(__args)
    }
}

impl __invoke_void_return_wrapper_void_1 {
    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_349_20073(
        __args: *mut CallOnce_FunctionCallbackInfo_Value_ptr_Lambda,
    ) {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_1d67f(__args);
    }
}

#[inline]
pub unsafe fn __Cr___invoke_r_MessageLoopBehavior_Lambda_ref_Lambda_ref_355_044c3(
    __args: *mut Shell_CompleteMessageLoop_Lambda_7983,
) -> MessageLoopBehavior {
    __invoke_void_return_wrapper_MessageLoopBehavior_0::__Cr___call_Lambda_ref_Lambda_ref_341_13f04(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_MessageLoopBehavior_Lambda_ref_Lambda_ref_355_cda7a(
    __args: *mut Shell_CompleteMessageLoop_Lambda_7995,
) -> MessageLoopBehavior {
    __invoke_void_return_wrapper_MessageLoopBehavior_0::__Cr___call_Lambda_ref_Lambda_ref_341_cdfbd(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_MessageLoopBehavior_Lambda_ref_Lambda_ref_355_dec7d(
    __args: *mut Shell_EmptyMessageQueues_Lambda,
) -> MessageLoopBehavior {
    __invoke_void_return_wrapper_MessageLoopBehavior_0::__Cr___call_Lambda_ref_Lambda_ref_341_597cf(__args)
}

#[inline]
pub unsafe fn __invoke_r_void_Lambda_ref(__args: *mut CallOnce_FunctionCallbackInfo_Value_ptr_Lambda) {
    __invoke_void_return_wrapper_void_1::__Cr___call_Lambda_ref_Lambda_ref_349_20073(__args);
}
