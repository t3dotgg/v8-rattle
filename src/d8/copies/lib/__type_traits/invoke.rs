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
use crate::lib::__type_traits::invoke::__invoke_void_return_wrapper;
use crate::src::d8::d8::{
    Shell_CompleteMessageLoop_Lambda_7983, Shell_CompleteMessageLoop_Lambda_7995, Shell_EmptyMessageQueues_Lambda,
};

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

impl __invoke_void_return_wrapper<bool> {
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

#[inline]
pub unsafe fn __Cr___invoke_r_MessageLoopBehavior_Lambda_ref_Lambda_ref_355_044c3(
    __args: *mut Shell_CompleteMessageLoop_Lambda_7983,
) -> MessageLoopBehavior {
    __invoke_void_return_wrapper::<bool>::__Cr___call_Lambda_ref_Lambda_ref_341_13f04(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_MessageLoopBehavior_Lambda_ref_Lambda_ref_355_cda7a(
    __args: *mut Shell_CompleteMessageLoop_Lambda_7995,
) -> MessageLoopBehavior {
    __invoke_void_return_wrapper::<bool>::__Cr___call_Lambda_ref_Lambda_ref_341_cdfbd(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_MessageLoopBehavior_Lambda_ref_Lambda_ref_355_dec7d(
    __args: *mut Shell_EmptyMessageQueues_Lambda,
) -> MessageLoopBehavior {
    __invoke_void_return_wrapper::<bool>::__Cr___call_Lambda_ref_Lambda_ref_341_597cf(__args)
}
