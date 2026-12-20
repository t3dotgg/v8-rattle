//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__utility/piecewise_construct.h

#[repr(C)]
#[derive(Clone, Copy)]
pub struct piecewise_construct_t {
    pub _empty: u8,
}

pub const piecewise_construct: piecewise_construct_t = piecewise_construct_t { _empty: 0 };

pub static piecewise_construct_: rt::Const<piecewise_construct_t> = rt::Const::new(piecewise_construct);
