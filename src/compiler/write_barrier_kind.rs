// Copyright 2019 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/write-barrier-kind.h

use crate::lib::ostream::{ostream, print_str};
use crate::src::base::hashing::HashValueWithId;
use crate::src::compiler::operator::PrintOpcode;

/// Write barrier kinds supported by compiler.
#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum WriteBarrierKind {
    NoWriteBarrier,
    AssertNoWriteBarrier,
    /// Used in write barrier verification to mark stores with eliminated write
    /// barriers.
    SkippedWriteBarrier,
    MapWriteBarrier,
    PointerWriteBarrier,
    TrustedPointerWriteBarrier,
    EphemeronKeyWriteBarrier,
    FullWriteBarrier,
}

#[inline]
pub unsafe fn hash_value(kind: WriteBarrierKind) -> usize { kind as usize }

rt::forward!(WriteBarrierKind as HashValueWithId: hash_value(kind: Self) -> usize = hash_value);

#[inline]
pub unsafe fn print_write_barrier_kind(os: *mut ostream, kind: WriteBarrierKind) -> *mut ostream {
    match kind {
        WriteBarrierKind::NoWriteBarrier => print_str(os, c"NoWriteBarrier".as_ptr()),
        WriteBarrierKind::AssertNoWriteBarrier => print_str(os, c"AssertNoWriteBarrier".as_ptr()),
        WriteBarrierKind::SkippedWriteBarrier => print_str(os, c"SkippedWriteBarrier".as_ptr()),
        WriteBarrierKind::MapWriteBarrier => print_str(os, c"MapWriteBarrier".as_ptr()),
        WriteBarrierKind::PointerWriteBarrier => print_str(os, c"PointerWriteBarrier".as_ptr()),
        WriteBarrierKind::TrustedPointerWriteBarrier => print_str(os, c"TrustedPointerWriteBarrier".as_ptr()),
        WriteBarrierKind::EphemeronKeyWriteBarrier => print_str(os, c"EphemeronKeyWriteBarrier".as_ptr()),
        WriteBarrierKind::FullWriteBarrier => print_str(os, c"FullWriteBarrier".as_ptr()),
    }
}

rt::forward!(*mut ostream as PrintOpcode<WriteBarrierKind>: print_opcode(os: Self, kind: WriteBarrierKind) -> Self = print_write_barrier_kind);
