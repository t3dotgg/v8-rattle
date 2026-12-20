// Copyright 2024 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/access-builder.h

use crate::src::compiler::simplified_operator::FieldAccess;

// TODO(nicohartmann): Rename this to `FieldAccess` and rely on proper
// namespaces.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FieldAccessTS_Union_HeapNumber_Oddball_Float64 {
    pub base: FieldAccess,
}

impl FieldAccessTS_Union_HeapNumber_Oddball_Float64 {
    #[inline]
    pub unsafe fn new(base: *const FieldAccess) -> Self { Self { base: *base } }
}
