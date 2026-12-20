// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/builtins/builtins-data-view-gen.h

use crate::src::base::bit_field::{BIT_FIELD_MASK_8, BIT_FIELD_SHIFT_0, BIT_FIELD_SHIFT_8, BitFieldBool0U32};
use crate::src::codegen::code_stub_assembler::CodeStubAssembler;
use crate::src::codegen::machine_type::{MachineRepresentation, MachineType};
use crate::src::codegen::tnode::{Int8T, RawPtrT, TNode, Uint32T, Uint8T, UintPtrT, Word32T};
use crate::src::compiler::code_assembler::{CodeAssembler, CodeAssemblerState};
use crate::src::objects::bigint::BigInt;
use crate::src::objects::elements_kind::{ElementsKind, elements_kind_to_byte_size};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DataViewBuiltinsAssembler {
    pub base: CodeStubAssembler,
}

impl DataViewBuiltinsAssembler {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { CodeStubAssembler::destroy(this as *mut CodeStubAssembler); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::construct(this as *mut CodeStubAssembler, state);
    }

    #[inline]
    pub unsafe fn load_uint8(this: *mut Self, data_pointer: TNode<RawPtrT>, offset: TNode<UintPtrT>) -> TNode<Uint8T> {
        CodeAssembler::unchecked_cast::<Uint8T>(
            &raw mut (*this).base.base_code_assembler,
            CodeAssembler::load_machine_type_with_offset(
                &raw mut (*this).base.base_code_assembler,
                MachineType::Uint8(),
                data_pointer.to_node_ptr(),
                offset.to_node_ptr(),
            ),
        )
    }

    #[inline]
    pub unsafe fn load_int8(this: *mut Self, data_pointer: TNode<RawPtrT>, offset: TNode<UintPtrT>) -> TNode<Int8T> {
        CodeAssembler::unchecked_cast::<Int8T>(
            &raw mut (*this).base.base_code_assembler,
            CodeAssembler::load_machine_type_with_offset(
                &raw mut (*this).base.base_code_assembler,
                MachineType::Int8(),
                data_pointer.to_node_ptr(),
                offset.to_node_ptr(),
            ),
        )
    }

    #[inline]
    pub unsafe fn store_word8(
        this: *mut Self,
        data_pointer: TNode<RawPtrT>,
        offset: TNode<UintPtrT>,
        value: TNode<Word32T>,
    ) {
        CodeAssembler::store_no_write_barrier_with_value(
            &raw mut (*this).base.base_code_assembler,
            MachineRepresentation::Word8,
            data_pointer.to_node_ptr(),
            offset.to_node_ptr(),
            value.to_node_ptr(),
        );
    }

    #[inline]
    pub unsafe fn data_view_element_size(this: *mut Self, elements_kind: ElementsKind) -> i32 {
        elements_kind_to_byte_size(elements_kind)
    }

    #[inline]
    pub unsafe fn data_view_decode_bigint_length(this: *mut Self, value: TNode<BigInt>) -> TNode<Uint32T> {
        let bitfield = CodeStubAssembler::load_bigint_bitfield(this as *mut CodeStubAssembler, value);
        CodeStubAssembler::decode_word32::<{ BIT_FIELD_SHIFT_8 }, { BIT_FIELD_MASK_8 }>(
            this as *mut CodeStubAssembler,
            bitfield,
        )
    }

    #[inline]
    pub unsafe fn data_view_decode_bigint_sign(this: *mut Self, value: TNode<BigInt>) -> TNode<Uint32T> {
        let bitfield = CodeStubAssembler::load_bigint_bitfield(this as *mut CodeStubAssembler, value);
        CodeStubAssembler::decode_word32::<{ BIT_FIELD_SHIFT_0 }, { BitFieldBool0U32::MASK_BOOL }>(
            this as *mut CodeStubAssembler,
            bitfield,
        )
    }
}

impl rt::Destroy for DataViewBuiltinsAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut DataViewBuiltinsAssembler) { DataViewBuiltinsAssembler::destroy(this) }
}
