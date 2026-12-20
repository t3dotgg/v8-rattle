// Copyright 2025 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/common/noop-bytecode-verifier.h

use crate::src::handles::handles::Handle;
use crate::src::objects::bytecode_array::BytecodeArray;
use crate::src::sandbox::isolate::IsolateForSandbox;

/// A no-op bytecode verifier that doesn't perform any validation.
/// This must only be used for testing purposes.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct NoOpBytecodeVerifier {
    pub _empty: u8,
}

impl NoOpBytecodeVerifier {
    #[inline]
    pub unsafe fn verify(isolate: IsolateForSandbox, bytecode: Handle<BytecodeArray>) {
        BytecodeArray::mark_verified(bytecode.arrow().arrow(), isolate);
    }
}
