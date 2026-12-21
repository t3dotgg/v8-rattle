// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/builtins/builtins-data-view-gen.h

use crate::src::base::bit_field::{BIT_FIELD_MASK_8, BIT_FIELD_SHIFT_0, BIT_FIELD_SHIFT_8, BitField};
use crate::src::codegen::code_stub_assembler::CodeStubAssembler;
use crate::src::codegen::machine_type::{MachineRepresentation, MachineType};
use crate::src::codegen::tnode::{Int8T, RawPtrT, TNode, Uint32T, Uint8T, UintPtrT, Word32T};
use crate::src::compiler::code_assembler::CodeAssemblerState;
use crate::src::objects::bigint::BigInt;
use crate::src::objects::elements_kind::{ElementsKind, elements_kind_to_byte_size};
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DataViewBuiltinsAssembler {
    pub base: CodeStubAssembler,
}

rt::derives!(DataViewBuiltinsAssembler, base: CodeStubAssembler);

impl DataViewBuiltinsAssembler {
    #[inline]
    pub unsafe fn destroy(&self) { CodeStubAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) { CodeStubAssembler::construct(self, state); }

    #[inline]
    pub unsafe fn load_uint8(&self, data_pointer: TNode<RawPtrT>, offset: TNode<UintPtrT>) -> TNode<Uint8T> {
        self.unchecked_cast::<Uint8T>(self.load_machine_type_with_offset(
            MachineType::Uint8(),
            data_pointer.to_node_ptr(),
            offset.to_node_ptr(),
        ))
    }

    #[inline]
    pub unsafe fn load_int8(&self, data_pointer: TNode<RawPtrT>, offset: TNode<UintPtrT>) -> TNode<Int8T> {
        self.unchecked_cast::<Int8T>(self.load_machine_type_with_offset(
            MachineType::Int8(),
            data_pointer.to_node_ptr(),
            offset.to_node_ptr(),
        ))
    }

    #[inline]
    pub unsafe fn store_word8(&self, data_pointer: TNode<RawPtrT>, offset: TNode<UintPtrT>, value: TNode<Word32T>) {
        self.store_no_write_barrier_with_value(
            MachineRepresentation::Word8,
            data_pointer.to_node_ptr(),
            offset.to_node_ptr(),
            value.to_node_ptr(),
        );
    }

    #[inline]
    pub unsafe fn data_view_element_size(&self, elements_kind: ElementsKind) -> i32 {
        elements_kind_to_byte_size(elements_kind)
    }

    #[inline]
    pub unsafe fn data_view_decode_bigint_length(&self, value: TNode<BigInt>) -> TNode<Uint32T> {
        let bitfield = self.load_bigint_bitfield(value);
        self.decode_word32::<{ BIT_FIELD_SHIFT_8 }, { BIT_FIELD_MASK_8 }>(bitfield)
    }

    #[inline]
    pub unsafe fn data_view_decode_bigint_sign(&self, value: TNode<BigInt>) -> TNode<Uint32T> {
        let bitfield = self.load_bigint_bitfield(value);
        self.decode_word32::<{ BIT_FIELD_SHIFT_0 }, { <BitField<bool, 0, 1>>::MASK_BOOL }>(bitfield)
    }
}

impl rt::Destroy for DataViewBuiltinsAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut DataViewBuiltinsAssembler) { DataViewBuiltinsAssembler::destroy(&*this) }
}
