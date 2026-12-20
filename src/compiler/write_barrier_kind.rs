// Copyright 2019 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/write-barrier-kind.h

use crate::copies::lib::__ostream::basic_ostream::{op_shl_char_traits_i8_i8_ptr, ostream};
use crate::src::base::logging::V8_Fatal;

/// Write barrier kinds supported by compiler.
pub type WriteBarrierKind = u8;
pub const kNoWriteBarrier: WriteBarrierKind = 0;
pub const kAssertNoWriteBarrier: WriteBarrierKind = 1;
/// Used in write barrier verification to mark stores with eliminated write
/// barriers.
pub const kSkippedWriteBarrier: WriteBarrierKind = 2;
pub const kMapWriteBarrier: WriteBarrierKind = 3;
pub const kPointerWriteBarrier: WriteBarrierKind = 4;
pub const kTrustedPointerWriteBarrier: WriteBarrierKind = 5;
pub const kEphemeronKeyWriteBarrier: WriteBarrierKind = 6;
pub const kFullWriteBarrier: WriteBarrierKind = 7;

#[inline]
pub unsafe fn hash_value(kind: WriteBarrierKind) -> usize { kind as usize }

#[inline]
pub unsafe fn op_shl(os: *mut ostream, kind: WriteBarrierKind) -> *mut ostream {
    match kind {
        kNoWriteBarrier => return op_shl_char_traits_i8_i8_ptr(os, c"NoWriteBarrier".as_ptr()),
        kAssertNoWriteBarrier => return op_shl_char_traits_i8_i8_ptr(os, c"AssertNoWriteBarrier".as_ptr()),
        kSkippedWriteBarrier => return op_shl_char_traits_i8_i8_ptr(os, c"SkippedWriteBarrier".as_ptr()),
        kMapWriteBarrier => return op_shl_char_traits_i8_i8_ptr(os, c"MapWriteBarrier".as_ptr()),
        kPointerWriteBarrier => return op_shl_char_traits_i8_i8_ptr(os, c"PointerWriteBarrier".as_ptr()),
        kTrustedPointerWriteBarrier => return op_shl_char_traits_i8_i8_ptr(os, c"TrustedPointerWriteBarrier".as_ptr()),
        kEphemeronKeyWriteBarrier => return op_shl_char_traits_i8_i8_ptr(os, c"EphemeronKeyWriteBarrier".as_ptr()),
        kFullWriteBarrier => return op_shl_char_traits_i8_i8_ptr(os, c"FullWriteBarrier".as_ptr()),
        _ => {}
    }
    rt::fatal!(V8_Fatal, c"unreachable code")
}
