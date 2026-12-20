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

use crate::lib::type_traits::InvokeVoidReturnWrapperVoid;
use crate::test_::inspector::inspector_test::UtilsExtensionConnectSessionClosure;
use crate::test_::inspector::isolate_data::InspectorIsolateData;

#[inline]
pub unsafe fn __invoke(__args: *mut UtilsExtensionConnectSessionClosure, __args_2: *mut InspectorIsolateData) {
    UtilsExtensionConnectSessionClosure::call(__args, __args_2);
}

impl InvokeVoidReturnWrapperVoid {
    #[inline]
    pub unsafe fn __call_inspector_isolate_data(
        __args: *mut UtilsExtensionConnectSessionClosure,
        __args_2: *mut InspectorIsolateData,
    ) {
        __invoke(__args, __args_2);
    }
}

#[inline]
pub unsafe fn __invoke_r(__args: *mut UtilsExtensionConnectSessionClosure, __args_2: *mut InspectorIsolateData) {
    InvokeVoidReturnWrapperVoid::__call_inspector_isolate_data(__args, __args_2);
}
