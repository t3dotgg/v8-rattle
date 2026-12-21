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

use crate::test_::inspector::inspector_test::{ConnectSessionClosure, CreateContextClosure};
use crate::test_::inspector::isolate_data::InspectorIsolateData;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::TestProperty;
use crate::third_party::googletest::src::googletest::src::gtest_internal::TestPropertyKeyIs;
use rt::{Place as _, Ptr, Text as _};

#[inline]
pub unsafe fn __invoke_create_context_closure(__args: Ptr<CreateContextClosure>, __args_2: Ptr<InspectorIsolateData>) {
    __args.call(__args_2);
}

#[inline]
pub unsafe fn __invoke_connect_session_closure(
    __args: Ptr<ConnectSessionClosure>,
    __args_2: Ptr<InspectorIsolateData>,
) {
    __args.call(__args_2);
}

#[inline]
pub unsafe fn __invoke_test_property_key_is(__args: Ptr<TestPropertyKeyIs>, __args_2: Ptr<TestProperty>) -> bool {
    __args.call(__args_2)
}
