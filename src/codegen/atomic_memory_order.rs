// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/codegen/atomic-memory-order.h

use crate::copies::lib::__ostream::basic_ostream::{op_shl_char_traits_i8_i8_ptr, ostream};
use crate::src::base::logging::V8_Fatal;

/// Atomic memory orders supported by the compiler.
/// The numeric values must match the encoding in Wasm wire bytes.
pub type AtomicMemoryOrder = u8;
pub mod atomic_memory_order {
    pub const kSeqCst: u8 = 0;
    pub const kAcqRel: u8 = 1;
}

#[inline]
pub unsafe fn hash_value(order: AtomicMemoryOrder) -> usize { order as usize }

#[inline]
pub unsafe fn op_shl(os: *mut ostream, order: AtomicMemoryOrder) -> *mut ostream {
    match order {
        atomic_memory_order::kSeqCst => return op_shl_char_traits_i8_i8_ptr(os, c"kSeqCst".as_ptr()),
        atomic_memory_order::kAcqRel => return op_shl_char_traits_i8_i8_ptr(os, c"kAcqRel".as_ptr()),
        _ => {}
    }
    rt::fatal!(V8_Fatal, c"unreachable code")
}
