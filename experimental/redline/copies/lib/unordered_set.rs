// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/unordered_set

use crate::lib::unordered_set::{UnorderedSetIdentifier, UnorderedSetStatementEqualTo, UnorderedSetStatementVector};
use rt::{Place as _, Ptr, Text as _};

impl rt::Destroy for UnorderedSetIdentifier {
    #[inline(always)]
    unsafe fn destroy(this: *mut UnorderedSetIdentifier) { UnorderedSetIdentifier::destroy(&*this) }
}

impl rt::Destroy for UnorderedSetStatementEqualTo {
    #[inline(always)]
    unsafe fn destroy(this: *mut UnorderedSetStatementEqualTo) { UnorderedSetStatementEqualTo::destroy(&*this) }
}

impl rt::Destroy for UnorderedSetStatementVector {
    #[inline(always)]
    unsafe fn destroy(this: *mut UnorderedSetStatementVector) { UnorderedSetStatementVector::destroy(&*this) }
}
