// Copyright 2021 the V8 project authors. All rights reserved.
// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/maglev/maglev-ir-inl.h, src/maglev/maglev-ir.cc, src/maglev/maglev-ir.h
// What libv8.so has in another form than src/maglev/maglev_ir.rs, or alone.

use super::*;

impl Float64BinaryNode<Float64SpeculateSafeAdd, { Operation::Add as u8 }> {
    #[inline]
    pub unsafe fn left_input_2(&self) -> Input { NodeBase::input_mut(self, 0) }

    #[inline]
    pub unsafe fn right_input_2(&self) -> Input { NodeBase::input_mut(self, 1) }
}
