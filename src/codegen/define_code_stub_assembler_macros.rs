// Copyright 2024 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/codegen/define-code-stub-assembler-macros.inc

macro_rules! bind {
    ($this:expr, $label:expr) => {
        crate::src::codegen::code_stub_assembler::CodeStubAssembler::bind(
            (*$this).this_ as *mut crate::src::codegen::code_stub_assembler::CodeStubAssembler,
            $label,
        )
    };
}
pub(crate) use bind;
