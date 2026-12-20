// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__optional/nullopt_t.h

#[repr(C)]
#[derive(Clone, Copy)]
pub struct nullopt_t {
    pub _empty: u8,
}

pub const nullopt: nullopt_t = nullopt_t { _empty: 0 };

pub static nullopt_: rt::Const<nullopt_t> = rt::Const::new(nullopt);
