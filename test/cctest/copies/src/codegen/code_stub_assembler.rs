// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/codegen/code-stub-assembler.h

use crate::src::codegen::code_stub_assembler::CodeStubAssembler;
use crate::src::codegen::tnode::{MachineTypeOf_2, RawPtrT, TNode, Uint16T, Uint8T};
use crate::src::compiler::code_assembler::CodeAssembler;

impl CodeStubAssembler {
    #[inline]
    pub unsafe fn load_buffer_data_uint16_t(this: *mut Self, buffer: TNode<RawPtrT>, offset: i32) -> TNode<Uint16T> {
        CodeAssembler::unchecked_cast::<Uint16T>(
            this as *mut CodeAssembler,
            CodeAssembler::load_machine_type_with_offset(
                this as *mut CodeAssembler,
                MachineTypeOf_2::<Uint16T>::VALUE,
                buffer.to_node_ptr(),
                CodeAssembler::int_ptr_constant(this as *mut CodeAssembler, offset as isize).to_node_ptr(),
            ),
        )
    }

    #[inline]
    pub unsafe fn load_buffer_data_uint8_t(this: *mut Self, buffer: TNode<RawPtrT>, offset: i32) -> TNode<Uint8T> {
        CodeAssembler::unchecked_cast::<Uint8T>(
            this as *mut CodeAssembler,
            CodeAssembler::load_machine_type_with_offset(
                this as *mut CodeAssembler,
                MachineTypeOf_2::<Uint8T>::VALUE,
                buffer.to_node_ptr(),
                CodeAssembler::int_ptr_constant(this as *mut CodeAssembler, offset as isize).to_node_ptr(),
            ),
        )
    }
}
