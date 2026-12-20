// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/builtins/builtins-promise-gen.cc, src/builtins/builtins-promise-gen.h

use crate::include::v8_promise::Promise;
use crate::src::base::flags::Flags;
use crate::src::codegen::code_stub_assembler::{AllocationFlag, CodeStubAssembler};
use crate::src::codegen::tnode::{MachineRepresentationOf, TNode};
use crate::src::common::globals::{EMBEDDER_DATA_SLOT_SIZE, TAGGED_SIZE};
use crate::src::compiler::code_assembler::{CodeAssembler, CodeAssemblerState};
use crate::src::objects::contexts::Context;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::js_promise::JSPromise;
use crate::src::objects::smi::Smi;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PromiseBuiltinsAssembler {
    pub base: CodeStubAssembler,
}

impl PromiseBuiltinsAssembler {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { CodeStubAssembler::destroy(this as *mut CodeStubAssembler); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::construct(this as *mut CodeStubAssembler, state);
    }
}

impl rt::Destroy for PromiseBuiltinsAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut PromiseBuiltinsAssembler) { PromiseBuiltinsAssembler::destroy(this) }
}

impl PromiseBuiltinsAssembler {
    pub unsafe fn zero_out_embedder_offsets(this: *mut Self, promise: TNode<JSPromise>) {
        let mut offset = size_of::<JSPromise>() as i32;
        while offset < size_of::<JSPromise>() as i32 + Promise::EMBEDDER_FIELD_COUNT * EMBEDDER_DATA_SLOT_SIZE {
            CodeStubAssembler::store_object_field_no_write_barrier_i32::<
                Smi,
                { MachineRepresentationOf::<Smi>::VALUE as u8 },
            >(
                this as *mut CodeStubAssembler,
                TNode::<HeapObject>::from_t_node_js_promise(promise),
                offset,
                CodeAssembler::smi_constant_smi(&raw mut (*this).base.base_code_assembler, Smi::zero()),
            );
            offset += TAGGED_SIZE;
        }
    }

    pub unsafe fn allocate_js_promise(this: *mut Self, context: TNode<Context>) -> TNode<HeapObject> {
        CodeStubAssembler::allocate_i32(
            this as *mut CodeStubAssembler,
            (size_of::<JSPromise>() as i32).wrapping_add(Promise::EMBEDDER_FIELD_COUNT * EMBEDDER_DATA_SLOT_SIZE),
            <Flags<AllocationFlag, u8>>::from_flag_allocation_flag(AllocationFlag::None),
        )
    }
}
