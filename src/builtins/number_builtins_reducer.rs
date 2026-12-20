// Copyright 2024 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/builtins/number-builtins-reducer-inl.h

#[cfg(feature = "builtins")]
use crate::src::builtins::copies::number_builtins_reducer::NumberBuiltinsReducer;
#[cfg(feature = "builtins")]
use crate::src::builtins::copies::src::compiler::turboshaft::assembler::AssemblerBytecodeHandlerReducer;

pub trait Asm<T>: Sized {
    unsafe fn asm(this: *mut Self) -> *mut T;
}

#[cfg(feature = "builtins")]
impl Asm<AssemblerBytecodeHandlerReducer> for NumberBuiltinsReducer {
    #[inline(always)]
    unsafe fn asm(this: *mut Self) -> *mut AssemblerBytecodeHandlerReducer { NumberBuiltinsReducer::asm(this) }
}
