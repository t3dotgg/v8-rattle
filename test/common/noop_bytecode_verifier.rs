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
    pub unsafe fn Verify(isolate: IsolateForSandbox, bytecode: Handle<BytecodeArray>) {
        BytecodeArray::MarkVerified(bytecode.internal_op_arrow_const_e867b().op_arrow(), isolate);
    }
}
