// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__iterator/size.h

use crate::lib::array::__Cr_array_389e5;
use crate::lib::initializer_list::initializer_list;
use crate::test_::unittests::base::small_vector_unittest::NonTrivial_i32;
use crate::test_::unittests::profiler::heap_snapshot_scopes_unittest::SnapshotSourceScopeData;

#[inline]
pub unsafe fn size_array_NonTrivial_i32_0(__c: __Cr_array_389e5<NonTrivial_i32, 8>) -> usize { __c.size() }

#[inline]
pub unsafe fn size_a626(__c: initializer_list<*const SnapshotSourceScopeData>) -> usize { __c.size() }
