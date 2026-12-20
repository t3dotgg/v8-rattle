// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__utility/private_constructor_tag.h

/// This tag allows defining non-standard exposition-only constructors while
/// preventing users from being able to use them, since this reserved-name tag
/// needs to be used.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct __private_constructor_tag {
    pub _empty: u8,
}
