// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/map

use crate::lib::map::{MapCounterStat, MapPerFamilyRunReports};
use rt::{Place as _, Ptr, Text as _};

impl rt::Destroy for MapPerFamilyRunReports {
    #[inline(always)]
    unsafe fn destroy(this: *mut MapPerFamilyRunReports) { MapPerFamilyRunReports::destroy(&*this) }
}

impl rt::Destroy for MapCounterStat {
    #[inline(always)]
    unsafe fn destroy(this: *mut MapCounterStat) { MapCounterStat::destroy(&*this) }
}
