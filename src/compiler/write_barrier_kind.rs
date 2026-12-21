// Copyright 2019 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/write-barrier-kind.h

use crate::lib::ostream::{ostream, print_str};
use crate::src::base::hashing::HashValueWithId;
use crate::src::compiler::operator::OpShl;
use rt::{Place as _, Ptr, Text as _};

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
pub unsafe fn print_write_barrier_kind(os: Ptr<ostream>, kind: WriteBarrierKind) -> Ptr<ostream> {
    match kind {
        WriteBarrierKind::NoWriteBarrier => print_str(os, c"NoWriteBarrier".p()),
        WriteBarrierKind::AssertNoWriteBarrier => print_str(os, c"AssertNoWriteBarrier".p()),
        WriteBarrierKind::SkippedWriteBarrier => print_str(os, c"SkippedWriteBarrier".p()),
        WriteBarrierKind::MapWriteBarrier => print_str(os, c"MapWriteBarrier".p()),
        WriteBarrierKind::PointerWriteBarrier => print_str(os, c"PointerWriteBarrier".p()),
        WriteBarrierKind::TrustedPointerWriteBarrier => print_str(os, c"TrustedPointerWriteBarrier".p()),
        WriteBarrierKind::EphemeronKeyWriteBarrier => print_str(os, c"EphemeronKeyWriteBarrier".p()),
        WriteBarrierKind::FullWriteBarrier => print_str(os, c"FullWriteBarrier".p()),
    }
}

rt::forward!(Ptr<ostream> as OpShl<WriteBarrierKind>: op_shl(os: Self, kind: WriteBarrierKind) -> Self = print_write_barrier_kind);
