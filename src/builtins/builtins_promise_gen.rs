// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/builtins/builtins-promise-gen.cc, src/builtins/builtins-promise-gen.h

use crate::include::v8_promise::Promise;
use crate::src::base::flags::Flags;
use crate::src::codegen::code_stub_assembler::{CodeStubAssembler, code_stub_assembler_allocation_flag};
use crate::src::codegen::tnode::{TNode, internal_MachineRepresentationOf_01265};
use crate::src::common::globals::{kEmbedderDataSlotSize, kTaggedSize};
use crate::src::compiler::code_assembler::{CodeAssembler, CodeAssemblerState};
use crate::src::objects::contexts::Context;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::js_promise::JSPromise;
use crate::src::objects::smi::Smi;

impl PromiseBuiltinsAssembler {
    pub unsafe fn ZeroOutEmbedderOffsets(this: *mut Self, promise: TNode<JSPromise>) {
        let mut offset = size_of::<JSPromise>() as i32;
        while offset < size_of::<JSPromise>() as i32 + Promise::kEmbedderFieldCount * kEmbedderDataSlotSize {
            CodeStubAssembler::StoreObjectFieldNoWriteBarrier::<
                Smi,
                { internal_MachineRepresentationOf_01265::<Smi>::value },
            >(
                this as *mut CodeStubAssembler,
                TNode::<HeapObject>::new_T::<JSPromise>(promise),
                offset,
                CodeAssembler::SmiConstant_Tagged_Smi(&raw mut (*this).base.base_CodeAssembler, Smi::zero()),
            );
            offset = offset.wrapping_add(kTaggedSize);
        }
    }

    pub unsafe fn AllocateJSPromise(this: *mut Self, context: TNode<Context>) -> TNode<HeapObject> {
        CodeStubAssembler::Allocate(
            this as *mut CodeStubAssembler,
            (size_of::<JSPromise>() + (Promise::kEmbedderFieldCount * kEmbedderDataSlotSize) as usize) as i32,
            Flags::<u8, u8>::base_new_T_a7beb(code_stub_assembler_allocation_flag::kNone),
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PromiseBuiltinsAssembler {
    pub base: CodeStubAssembler,
}

impl rt::Destroy for PromiseBuiltinsAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut PromiseBuiltinsAssembler) { PromiseBuiltinsAssembler::dtor(this) }
}

impl PromiseBuiltinsAssembler {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CodeStubAssembler::dtor(this as *mut CodeStubAssembler); }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::ctor(this as *mut CodeStubAssembler, state);
    }
}
