// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/codegen/atomic-memory-order.h

use crate::lib::ostream::{basic_ostream, print_str};
use crate::src::base::address_region::PrintOpcode;
use crate::src::base::hashing::HashValue;
use crate::src::base::logging::unreachable;

/// Atomic memory orders supported by the compiler.
/// The numeric values must match the encoding in Wasm wire bytes.
pub type AtomicMemoryOrder = u8;
pub mod atomic_memory_order {
    pub const SEQ_CST: u8 = 0;
    pub const ACQ_REL: u8 = 1;
}

#[inline]
pub unsafe fn hash_value(order: AtomicMemoryOrder) -> usize { order as usize }

impl HashValue for AtomicMemoryOrder {
    #[inline(always)]
    unsafe fn hash_value(order: Self) -> usize { hash_value(order) }
}

#[inline]
pub unsafe fn print_atomic_memory_order(os: *mut basic_ostream, order: AtomicMemoryOrder) -> *mut basic_ostream {
    match order {
        atomic_memory_order::SEQ_CST => return print_str(os, c"kSeqCst".as_ptr()),
        atomic_memory_order::ACQ_REL => return print_str(os, c"kAcqRel".as_ptr()),
        _ => {}
    }
    unreachable!()
}

impl PrintOpcode<AtomicMemoryOrder> for *mut basic_ostream {
    #[inline(always)]
    unsafe fn print_opcode(os: Self, order: AtomicMemoryOrder) -> Self { print_atomic_memory_order(os, order) }
}
