// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/builtins/builtins-data-view-gen.h

use crate::src::base::bit_field::{BitField_bool_0_1, base_kMask_65ab0, base_kShift_185f4, base_kShift_20d63};
use crate::src::codegen::code_stub_assembler::CodeStubAssembler;
use crate::src::codegen::machine_type::{MachineType, machine_representation};
use crate::src::codegen::tnode::{Int8T, RawPtrT, TNode, Uint32T, Uint8T, UintPtrT, Word32T};
use crate::src::compiler::code_assembler::{CodeAssembler, CodeAssemblerState};
use crate::src::objects::bigint::BigInt;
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
    pub unsafe fn LoadUint8(this: *mut Self, data_pointer: TNode<RawPtrT>, offset: TNode<UintPtrT>) -> TNode<Uint8T> {
        CodeAssembler::UncheckedCast_Node_ptr::<Uint8T>(
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssembler::Load_MachineType_Node_ptr_Node_ptr(
                &raw mut (*this).base.base_CodeAssembler,
                MachineType::Uint8(),
                data_pointer.to_Node_ptr(),
                offset.to_Node_ptr(),
            ),
        )
    }

    #[inline]
    pub unsafe fn LoadInt8(this: *mut Self, data_pointer: TNode<RawPtrT>, offset: TNode<UintPtrT>) -> TNode<Int8T> {
        CodeAssembler::UncheckedCast_Node_ptr::<Int8T>(
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssembler::Load_MachineType_Node_ptr_Node_ptr(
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
        data_pointer: TNode<RawPtrT>,
        offset: TNode<UintPtrT>,
        value: TNode<Word32T>,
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
    pub unsafe fn DataViewDecodeBigIntLength(this: *mut Self, value: TNode<BigInt>) -> TNode<Uint32T> {
        let bitfield = CodeStubAssembler::LoadBigIntBitfield(this as *mut CodeStubAssembler, value);
        CodeStubAssembler::DecodeWord32::<{ base_kShift_20d63 }, { base_kMask_65ab0 }>(
            this as *mut CodeStubAssembler,
            bitfield,
        )
    }

    #[inline]
    pub unsafe fn DataViewDecodeBigIntSign(this: *mut Self, value: TNode<BigInt>) -> TNode<Uint32T> {
        let bitfield = CodeStubAssembler::LoadBigIntBitfield(this as *mut CodeStubAssembler, value);
        CodeStubAssembler::DecodeWord32::<{ base_kShift_185f4 }, { BitField_bool_0_1::base_kMask_7f9bd }>(
            this as *mut CodeStubAssembler,
            bitfield,
        )
    }
}
