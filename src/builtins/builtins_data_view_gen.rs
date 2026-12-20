// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/builtins/builtins-data-view-gen.h

use crate::src::builtins::copies::src::codegen::tnode::{TNode_BigInt, TNode_Int8T};
use crate::src::codegen::code_stub_assembler::CodeStubAssembler;
use crate::src::codegen::machine_type::{MachineType, machine_representation};
use crate::src::codegen::tnode::{TNode_RawPtrT, TNode_Uint32T, TNode_Uint8T, TNode_UintPtrT, TNode_Word32T};
use crate::src::compiler::code_assembler::{CodeAssembler, CodeAssemblerState};
use crate::src::objects::elements_kind::{ElementsKind, ElementsKindToByteSize};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DataViewBuiltinsAssembler {
    pub base: CodeStubAssembler,
}

impl rt::Destroy for DataViewBuiltinsAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut DataViewBuiltinsAssembler) { DataViewBuiltinsAssembler::dtor(this) }
}

impl DataViewBuiltinsAssembler {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CodeStubAssembler::dtor(this as *mut CodeStubAssembler); }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::ctor(this as *mut CodeStubAssembler, state);
    }

    #[inline]
    pub unsafe fn LoadUint8(this: *mut Self, data_pointer: TNode_RawPtrT, offset: TNode_UintPtrT) -> TNode_Uint8T {
        CodeAssembler::UncheckedCast_Uint8T(
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssembler::Load_Node_ptr(
                &raw mut (*this).base.base_CodeAssembler,
                MachineType::Uint8(),
                data_pointer.to_Node_ptr(),
                offset.to_Node_ptr(),
            ),
        )
    }

    #[inline]
    pub unsafe fn LoadInt8(this: *mut Self, data_pointer: TNode_RawPtrT, offset: TNode_UintPtrT) -> TNode_Int8T {
        CodeAssembler::UncheckedCast_Int8T(
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssembler::Load_Node_ptr(
                &raw mut (*this).base.base_CodeAssembler,
                MachineType::Int8(),
                data_pointer.to_Node_ptr(),
                offset.to_Node_ptr(),
            ),
        )
    }

    #[inline]
    pub unsafe fn StoreWord8(
        this: *mut Self,
        data_pointer: TNode_RawPtrT,
        offset: TNode_UintPtrT,
        value: TNode_Word32T,
    ) {
        CodeAssembler::StoreNoWriteBarrier_Node_ptr(
            &raw mut (*this).base.base_CodeAssembler,
            machine_representation::kWord8,
            data_pointer.to_Node_ptr(),
            offset.to_Node_ptr(),
            value.to_Node_ptr(),
        );
    }

    #[inline]
    pub unsafe fn DataViewElementSize(this: *mut Self, elements_kind: ElementsKind) -> i32 {
        ElementsKindToByteSize(elements_kind)
    }

    #[inline]
    pub unsafe fn DataViewDecodeBigIntLength(this: *mut Self, value: TNode_BigInt) -> TNode_Uint32T {
        let bitfield = CodeStubAssembler::LoadBigIntBitfield(this as *mut CodeStubAssembler, value);
        CodeStubAssembler::DecodeWord32_BitField_u32_8_24(this as *mut CodeStubAssembler, bitfield)
    }

    #[inline]
    pub unsafe fn DataViewDecodeBigIntSign(this: *mut Self, value: TNode_BigInt) -> TNode_Uint32T {
        let bitfield = CodeStubAssembler::LoadBigIntBitfield(this as *mut CodeStubAssembler, value);
        CodeStubAssembler::DecodeWord32_BitField_bool_0_1(this as *mut CodeStubAssembler, bitfield)
    }
}
