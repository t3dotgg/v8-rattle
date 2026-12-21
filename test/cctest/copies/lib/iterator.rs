// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__iterator/access.h

use crate::lib::map::{MapConstIteratorSymbolInfo, MapSymbolInfo};
use rt::{Place as _, Ptr, Text as _};

#[inline]
pub unsafe fn end(__c: Ptr<MapSymbolInfo>) -> MapConstIteratorSymbolInfo {
    // --------
    __c.end()
}
