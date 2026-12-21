// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__ios/fpos.h, third_party/libc++/src/include/ios

use crate::lib::ios::{IOS_BASE_TYPE_INFO, streampos};
use rt::{Place as _, Ptr, Text as _};

#[inline]
pub unsafe fn ne(__x: streampos, __y: streampos) -> bool { __x.to_i64() != __y.to_i64() }

pub static IOS_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> = rt::Const::new(rt::TypeInfo::with_base(
    c"NSt4__Cr9basic_iosIcNS_11char_traitsIcEEEE",
    IOS_BASE_TYPE_INFO.p().raw() as *const rt::TypeInfo,
));
