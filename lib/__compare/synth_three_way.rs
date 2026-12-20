//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__compare/synth_three_way.h

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Lambda {
    pub _empty: u8,
}

pub const __synth_three_way: Lambda = Lambda { _empty: 0 };

pub static __synth_three_way_: rt::Const<Lambda> = rt::Const::new(__synth_three_way);
