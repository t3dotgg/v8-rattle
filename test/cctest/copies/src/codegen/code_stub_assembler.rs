// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/codegen/code-stub-assembler.h

use crate::src::codegen::code_stub_assembler::CodeStubAssembler;
use crate::src::codegen::tnode::{RawPtrT, TNode, Uint16T, Uint8T, internal_MachineTypeOf_f5527};
use crate::src::compiler::code_assembler::CodeAssembler;

impl CodeStubAssembler {
    #[inline]
    pub unsafe fn LoadBufferData_Uint16T(this: *mut Self, buffer: TNode<RawPtrT>, offset: i32) -> TNode<Uint16T> {
        CodeAssembler::UncheckedCast_Node_ptr::<Uint16T>(
            this as *mut CodeAssembler,
            CodeAssembler::Load_MachineType_Node_ptr_Node_ptr(
                this as *mut CodeAssembler,
                internal_MachineTypeOf_f5527::<Uint16T>::internal_value_9610e,
                buffer.to_Node_ptr(),
                CodeAssembler::IntPtrConstant(this as *mut CodeAssembler, offset as isize).to_Node_ptr(),
            ),
        )
    }

    #[inline]
    pub unsafe fn LoadBufferData_Uint8T(this: *mut Self, buffer: TNode<RawPtrT>, offset: i32) -> TNode<Uint8T> {
        CodeAssembler::UncheckedCast_Node_ptr::<Uint8T>(
            this as *mut CodeAssembler,
            CodeAssembler::Load_MachineType_Node_ptr_Node_ptr(
                this as *mut CodeAssembler,
                internal_MachineTypeOf_f5527::<Uint8T>::internal_value_fa665,
                buffer.to_Node_ptr(),
                CodeAssembler::IntPtrConstant(this as *mut CodeAssembler, offset as isize).to_Node_ptr(),
            ),
        )
    }
}
