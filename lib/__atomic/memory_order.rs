//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__atomic/memory_order.h

pub type memory_order = u32;
pub mod memory_order_ {
    pub const relaxed: u32 = 0;
    pub const consume: u32 = 1;
    pub const acquire: u32 = 2;
    pub const release: u32 = 3;
    pub const acq_rel: u32 = 4;
    pub const seq_cst: u32 = 5;
}

pub const memory_order_relaxed: memory_order = memory_order_::relaxed;

pub const memory_order_acquire: memory_order = memory_order_::acquire;

pub const memory_order_release: memory_order = memory_order_::release;

pub const memory_order_acq_rel: memory_order = memory_order_::acq_rel;

pub const memory_order_seq_cst: memory_order = memory_order_::seq_cst;
