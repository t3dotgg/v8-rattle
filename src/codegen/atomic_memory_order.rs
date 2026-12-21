// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/codegen/atomic-memory-order.h

use crate::lib::ostream::{ostream, print_str};
use crate::src::base::hashing::HashValueWithId;
use crate::src::base::logging::unreachable;
use crate::src::compiler::operator::OpShl;
use rt::{Place as _, Ptr, Text as _};

/// Atomic memory orders supported by the compiler.
/// The numeric values must match the encoding in Wasm wire bytes.
pub type AtomicMemoryOrder = u8;
pub mod atomic_memory_order {
    pub const SEQ_CST: u8 = 0;
    pub const ACQ_REL: u8 = 1;
}

#[inline]
pub unsafe fn hash_value(order: AtomicMemoryOrder) -> usize { order as usize }

rt::forward!(AtomicMemoryOrder as HashValueWithId: hash_value(order: Self) -> usize = hash_value);

#[inline]
pub unsafe fn print_atomic_memory_order(os: Ptr<ostream>, order: AtomicMemoryOrder) -> Ptr<ostream> {
    match order {
        atomic_memory_order::SEQ_CST => return print_str(os, c"kSeqCst".p()),
        atomic_memory_order::ACQ_REL => return print_str(os, c"kAcqRel".p()),
        _ => {}
    }
    unreachable!()
}

rt::forward!(Ptr<ostream> as OpShl<AtomicMemoryOrder>: op_shl(os: Self, order: AtomicMemoryOrder) -> Self = print_atomic_memory_order);
