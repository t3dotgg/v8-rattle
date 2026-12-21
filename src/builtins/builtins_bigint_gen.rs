// Copyright 2017 the V8 project authors. All rights reserved.
// Copyright 2019 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/builtins/builtins-bigint-gen.cc, src/builtins/builtins-bigint-gen.h

use crate::builtin_definitions::builtin;
use crate::include::v8_source_location::SourceLocation;
use crate::lib::optional::optional_3;
use crate::lib::source_location::source_location;
use crate::lib::utility::make_pair;
use crate::src::base::bit_field::{BIT_FIELD_MASK_8, BIT_FIELD_SHIFT_0, BIT_FIELD_SHIFT_8, BitField};
use crate::src::builtins::builtins::Generate;
use crate::src::builtins::copies::lib::source_location::{
    SOURCE_LOCATION_IMPL_1658_VALUE, SOURCE_LOCATION_IMPL_1928_VALUE, SOURCE_LOCATION_IMPL_603_VALUE,
    SOURCE_LOCATION_IMPL_920_VALUE,
};
use crate::src::codegen::code_stub_assembler::CodeStubAssembler;
use crate::src::codegen::external_reference::ExternalReference;
use crate::src::codegen::interface_descriptors::{
    BigIntToI32PairDescriptorParameterIndices, BigIntToI64DescriptorParameterIndices,
    I32PairToBigIntDescriptorParameterIndices, I64ToBigIntDescriptorParameterIndices,
};
use crate::src::codegen::machine_type::MachineType;
use crate::src::codegen::tnode::{Int32T, IntPtrT, PHI_MACHINE_REPRESENTATION_OF_UINT_PTR_T, TNode, Uint32T, UintPtrT};
use crate::src::compiler::code_assembler::{CodeAssembler, CodeAssemblerState, TypedCodeAssemblerVariable};
use crate::src::objects::bigint::BigInt;
use crate::src::objects::contexts::Context;
use crate::src::objects::objects::Object;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BigIntBuiltinsAssembler {
    pub base: CodeStubAssembler,
}

rt::derives!(BigIntBuiltinsAssembler, base: CodeStubAssembler);

impl BigIntBuiltinsAssembler {
    #[inline]
    pub unsafe fn destroy(&self) { CodeStubAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) { CodeStubAssembler::construct(self, state); }

    #[inline]
    pub unsafe fn read_bigint_length(&self, value: TNode<BigInt>) -> TNode<IntPtrT> {
        let bitfield = self.load_bigint_bitfield(value);
        self.change_int32_to_int_ptr(TNode::from_t_node_int32_t(self.signed(TNode::from_t_node_uint32_t(
            self.decode_word32::<{ BIT_FIELD_SHIFT_8 }, { BIT_FIELD_MASK_8 }>(bitfield),
        ))))
    }

    #[inline]
    pub unsafe fn read_bigint_sign(&self, value: TNode<BigInt>) -> TNode<Uint32T> {
        let bitfield = self.load_bigint_bitfield(value);
        self.decode_word32::<{ BIT_FIELD_SHIFT_0 }, { <BitField<bool, 0, 1>>::MASK_BOOL }>(bitfield)
    }

    #[inline]
    pub unsafe fn write_bigint_sign_and_length(
        &self,
        bigint: TNode<BigInt>,
        sign: TNode<Uint32T>,
        length: TNode<IntPtrT>,
    ) {
        const { assert!(BIT_FIELD_SHIFT_0 == 0) };
        let bitfield = self.unsigned(self.word32_or_word32_t(
            TNode::from_t_node_int32_t(
                self.word32_shl(self.truncate_int_ptr_to_int32(length), self.int32_constant(BIT_FIELD_SHIFT_8)),
            ),
            self.word32_and_2_word32_ts(
                TNode::from_t_node_uint32_t(sign),
                TNode::from_t_node_int32_t(self.int32_constant(<BitField<bool, 0, 1>>::MASK_BOOL as i32)),
            ),
        ));
        self.store_bigint_bitfield(bigint, TNode::from_t_node_uint32_t(bitfield));
    }

    #[inline]
    pub unsafe fn cpp_absolute_add_and_canonicalize(&self, result: TNode<BigInt>, x: TNode<BigInt>, y: TNode<BigInt>) {
        let mutable_big_int_absolute_add_and_canonicalize =
            self.external_constant(ExternalReference::mutable_big_int_absolute_add_and_canonicalize_function());
        self.call_c_function_with_3_cargs::<BigInt, BigInt, BigInt>(
            mutable_big_int_absolute_add_and_canonicalize.to_node_ptr(),
            optional_3::from_value(MachineType::AnyTagged()),
            make_pair::<MachineType, Ptr<TNode<BigInt>>, _, _, MachineType, TNode<BigInt>>(
                MachineType::AnyTagged(),
                result,
            ),
            make_pair::<MachineType, Ptr<TNode<BigInt>>, _, _, MachineType, TNode<BigInt>>(MachineType::AnyTagged(), x),
            make_pair::<MachineType, Ptr<TNode<BigInt>>, _, _, MachineType, TNode<BigInt>>(MachineType::AnyTagged(), y),
        );
    }

    #[inline]
    pub unsafe fn cpp_absolute_sub_and_canonicalize(&self, result: TNode<BigInt>, x: TNode<BigInt>, y: TNode<BigInt>) {
        let mutable_big_int_absolute_sub_and_canonicalize =
            self.external_constant(ExternalReference::mutable_big_int_absolute_sub_and_canonicalize_function());
        self.call_c_function_with_3_cargs::<BigInt, BigInt, BigInt>(
            mutable_big_int_absolute_sub_and_canonicalize.to_node_ptr(),
            optional_3::from_value(MachineType::AnyTagged()),
            make_pair::<MachineType, Ptr<TNode<BigInt>>, _, _, MachineType, TNode<BigInt>>(
                MachineType::AnyTagged(),
                result,
            ),
            make_pair::<MachineType, Ptr<TNode<BigInt>>, _, _, MachineType, TNode<BigInt>>(MachineType::AnyTagged(), x),
            make_pair::<MachineType, Ptr<TNode<BigInt>>, _, _, MachineType, TNode<BigInt>>(MachineType::AnyTagged(), y),
        );
    }

    #[inline]
    pub unsafe fn cpp_absolute_mul_and_canonicalize(
        &self,
        result: TNode<BigInt>,
        x: TNode<BigInt>,
        y: TNode<BigInt>,
    ) -> TNode<Int32T> {
        let fn_ = self.external_constant(ExternalReference::mutable_big_int_absolute_mul_and_canonicalize_function());
        let isolate_ptr = self.external_constant(ExternalReference::isolate_address());
        self.unchecked_cast::<Int32T>(self.call_c_function_with_4_cargs::<BigInt, BigInt, BigInt, ExternalReference>(
            fn_.to_node_ptr(),
            optional_3::from_value(MachineType::Int32()),
            make_pair::<MachineType, Ptr<TNode<BigInt>>, _, _, MachineType, TNode<BigInt>>(
                MachineType::AnyTagged(),
                result,
            ),
            make_pair::<MachineType, Ptr<TNode<BigInt>>, _, _, MachineType, TNode<BigInt>>(MachineType::AnyTagged(), x),
            make_pair::<MachineType, Ptr<TNode<BigInt>>, _, _, MachineType, TNode<BigInt>>(MachineType::AnyTagged(), y),
            make_pair::<MachineType, Ptr<TNode<ExternalReference>>, _, _, MachineType, TNode<ExternalReference>>(
                MachineType::Pointer(),
                isolate_ptr,
            ),
        ))
    }

    #[inline]
    pub unsafe fn cpp_absolute_div_and_canonicalize(
        &self,
        result: TNode<BigInt>,
        x: TNode<BigInt>,
        y: TNode<BigInt>,
    ) -> TNode<Int32T> {
        let fn_ = self.external_constant(ExternalReference::mutable_big_int_absolute_div_and_canonicalize_function());
        let isolate_ptr = self.external_constant(ExternalReference::isolate_address());
        self.unchecked_cast::<Int32T>(self.call_c_function_with_4_cargs::<BigInt, BigInt, BigInt, ExternalReference>(
            fn_.to_node_ptr(),
            optional_3::from_value(MachineType::Int32()),
            make_pair::<MachineType, Ptr<TNode<BigInt>>, _, _, MachineType, TNode<BigInt>>(
                MachineType::AnyTagged(),
                result,
            ),
            make_pair::<MachineType, Ptr<TNode<BigInt>>, _, _, MachineType, TNode<BigInt>>(MachineType::AnyTagged(), x),
            make_pair::<MachineType, Ptr<TNode<BigInt>>, _, _, MachineType, TNode<BigInt>>(MachineType::AnyTagged(), y),
            make_pair::<MachineType, Ptr<TNode<ExternalReference>>, _, _, MachineType, TNode<ExternalReference>>(
                MachineType::Pointer(),
                isolate_ptr,
            ),
        ))
    }

    #[inline]
    pub unsafe fn cpp_absolute_mod_and_canonicalize(
        &self,
        result: TNode<BigInt>,
        x: TNode<BigInt>,
        y: TNode<BigInt>,
    ) -> TNode<Int32T> {
        let fn_ = self.external_constant(ExternalReference::mutable_big_int_absolute_mod_and_canonicalize_function());
        let isolate_ptr = self.external_constant(ExternalReference::isolate_address());
        self.unchecked_cast::<Int32T>(self.call_c_function_with_4_cargs::<BigInt, BigInt, BigInt, ExternalReference>(
            fn_.to_node_ptr(),
            optional_3::from_value(MachineType::Int32()),
            make_pair::<MachineType, Ptr<TNode<BigInt>>, _, _, MachineType, TNode<BigInt>>(
                MachineType::AnyTagged(),
                result,
            ),
            make_pair::<MachineType, Ptr<TNode<BigInt>>, _, _, MachineType, TNode<BigInt>>(MachineType::AnyTagged(), x),
            make_pair::<MachineType, Ptr<TNode<BigInt>>, _, _, MachineType, TNode<BigInt>>(MachineType::AnyTagged(), y),
            make_pair::<MachineType, Ptr<TNode<ExternalReference>>, _, _, MachineType, TNode<ExternalReference>>(
                MachineType::Pointer(),
                isolate_ptr,
            ),
        ))
    }

    #[inline]
    pub unsafe fn cpp_bitwise_and_pos_pos_and_canonicalize(
        &self,
        result: TNode<BigInt>,
        x: TNode<BigInt>,
        y: TNode<BigInt>,
    ) {
        let mutable_big_int_bitwise_and_pos_pos_and_canonicalize =
            self.external_constant(ExternalReference::mutable_big_int_bitwise_and_pp_and_canonicalize_function());
        self.call_c_function_with_3_cargs::<BigInt, BigInt, BigInt>(
            mutable_big_int_bitwise_and_pos_pos_and_canonicalize.to_node_ptr(),
            optional_3::from_value(MachineType::AnyTagged()),
            make_pair::<MachineType, Ptr<TNode<BigInt>>, _, _, MachineType, TNode<BigInt>>(
                MachineType::AnyTagged(),
                result,
            ),
            make_pair::<MachineType, Ptr<TNode<BigInt>>, _, _, MachineType, TNode<BigInt>>(MachineType::AnyTagged(), x),
            make_pair::<MachineType, Ptr<TNode<BigInt>>, _, _, MachineType, TNode<BigInt>>(MachineType::AnyTagged(), y),
        );
    }

    #[inline]
    pub unsafe fn cpp_bitwise_and_neg_neg_and_canonicalize(
        &self,
        result: TNode<BigInt>,
        x: TNode<BigInt>,
        y: TNode<BigInt>,
    ) {
        let mutable_big_int_bitwise_and_neg_neg_and_canonicalize =
            self.external_constant(ExternalReference::mutable_big_int_bitwise_and_nn_and_canonicalize_function());
        self.call_c_function_with_3_cargs::<BigInt, BigInt, BigInt>(
            mutable_big_int_bitwise_and_neg_neg_and_canonicalize.to_node_ptr(),
            optional_3::from_value(MachineType::AnyTagged()),
            make_pair::<MachineType, Ptr<TNode<BigInt>>, _, _, MachineType, TNode<BigInt>>(
                MachineType::AnyTagged(),
                result,
            ),
            make_pair::<MachineType, Ptr<TNode<BigInt>>, _, _, MachineType, TNode<BigInt>>(MachineType::AnyTagged(), x),
            make_pair::<MachineType, Ptr<TNode<BigInt>>, _, _, MachineType, TNode<BigInt>>(MachineType::AnyTagged(), y),
        );
    }

    #[inline]
    pub unsafe fn cpp_bitwise_and_pos_neg_and_canonicalize(
        &self,
        result: TNode<BigInt>,
        x: TNode<BigInt>,
        y: TNode<BigInt>,
    ) {
        let mutable_big_int_bitwise_and_pos_neg_and_canonicalize =
            self.external_constant(ExternalReference::mutable_big_int_bitwise_and_pn_and_canonicalize_function());
        self.call_c_function_with_3_cargs::<BigInt, BigInt, BigInt>(
            mutable_big_int_bitwise_and_pos_neg_and_canonicalize.to_node_ptr(),
            optional_3::from_value(MachineType::AnyTagged()),
            make_pair::<MachineType, Ptr<TNode<BigInt>>, _, _, MachineType, TNode<BigInt>>(
                MachineType::AnyTagged(),
                result,
            ),
            make_pair::<MachineType, Ptr<TNode<BigInt>>, _, _, MachineType, TNode<BigInt>>(MachineType::AnyTagged(), x),
            make_pair::<MachineType, Ptr<TNode<BigInt>>, _, _, MachineType, TNode<BigInt>>(MachineType::AnyTagged(), y),
        );
    }

    #[inline]
    pub unsafe fn cpp_bitwise_or_pos_pos_and_canonicalize(
        &self,
        result: TNode<BigInt>,
        x: TNode<BigInt>,
        y: TNode<BigInt>,
    ) {
        let mutable_big_int_bitwise_or_pos_pos_and_canonicalize =
            self.external_constant(ExternalReference::mutable_big_int_bitwise_or_pp_and_canonicalize_function());
        self.call_c_function_with_3_cargs::<BigInt, BigInt, BigInt>(
            mutable_big_int_bitwise_or_pos_pos_and_canonicalize.to_node_ptr(),
            optional_3::from_value(MachineType::AnyTagged()),
            make_pair::<MachineType, Ptr<TNode<BigInt>>, _, _, MachineType, TNode<BigInt>>(
                MachineType::AnyTagged(),
                result,
            ),
            make_pair::<MachineType, Ptr<TNode<BigInt>>, _, _, MachineType, TNode<BigInt>>(MachineType::AnyTagged(), x),
            make_pair::<MachineType, Ptr<TNode<BigInt>>, _, _, MachineType, TNode<BigInt>>(MachineType::AnyTagged(), y),
        );
    }

    #[inline]
    pub unsafe fn cpp_bitwise_or_neg_neg_and_canonicalize(
        &self,
        result: TNode<BigInt>,
        x: TNode<BigInt>,
        y: TNode<BigInt>,
    ) {
        let mutable_big_int_bitwise_or_neg_neg_and_canonicalize =
            self.external_constant(ExternalReference::mutable_big_int_bitwise_or_nn_and_canonicalize_function());
        self.call_c_function_with_3_cargs::<BigInt, BigInt, BigInt>(
            mutable_big_int_bitwise_or_neg_neg_and_canonicalize.to_node_ptr(),
            optional_3::from_value(MachineType::AnyTagged()),
            make_pair::<MachineType, Ptr<TNode<BigInt>>, _, _, MachineType, TNode<BigInt>>(
                MachineType::AnyTagged(),
                result,
            ),
            make_pair::<MachineType, Ptr<TNode<BigInt>>, _, _, MachineType, TNode<BigInt>>(MachineType::AnyTagged(), x),
            make_pair::<MachineType, Ptr<TNode<BigInt>>, _, _, MachineType, TNode<BigInt>>(MachineType::AnyTagged(), y),
        );
    }

    #[inline]
    pub unsafe fn cpp_bitwise_or_pos_neg_and_canonicalize(
        &self,
        result: TNode<BigInt>,
        x: TNode<BigInt>,
        y: TNode<BigInt>,
    ) {
        let mutable_big_int_bitwise_or_pos_neg_and_canonicalize =
            self.external_constant(ExternalReference::mutable_big_int_bitwise_or_pn_and_canonicalize_function());
        self.call_c_function_with_3_cargs::<BigInt, BigInt, BigInt>(
            mutable_big_int_bitwise_or_pos_neg_and_canonicalize.to_node_ptr(),
            optional_3::from_value(MachineType::AnyTagged()),
            make_pair::<MachineType, Ptr<TNode<BigInt>>, _, _, MachineType, TNode<BigInt>>(
                MachineType::AnyTagged(),
                result,
            ),
            make_pair::<MachineType, Ptr<TNode<BigInt>>, _, _, MachineType, TNode<BigInt>>(MachineType::AnyTagged(), x),
            make_pair::<MachineType, Ptr<TNode<BigInt>>, _, _, MachineType, TNode<BigInt>>(MachineType::AnyTagged(), y),
        );
    }

    #[inline]
    pub unsafe fn cpp_bitwise_xor_pos_pos_and_canonicalize(
        &self,
        result: TNode<BigInt>,
        x: TNode<BigInt>,
        y: TNode<BigInt>,
    ) {
        let mutable_big_int_bitwise_xor_pos_pos_and_canonicalize =
            self.external_constant(ExternalReference::mutable_big_int_bitwise_xor_pp_and_canonicalize_function());
        self.call_c_function_with_3_cargs::<BigInt, BigInt, BigInt>(
            mutable_big_int_bitwise_xor_pos_pos_and_canonicalize.to_node_ptr(),
            optional_3::from_value(MachineType::AnyTagged()),
            make_pair::<MachineType, Ptr<TNode<BigInt>>, _, _, MachineType, TNode<BigInt>>(
                MachineType::AnyTagged(),
                result,
            ),
            make_pair::<MachineType, Ptr<TNode<BigInt>>, _, _, MachineType, TNode<BigInt>>(MachineType::AnyTagged(), x),
            make_pair::<MachineType, Ptr<TNode<BigInt>>, _, _, MachineType, TNode<BigInt>>(MachineType::AnyTagged(), y),
        );
    }

    #[inline]
    pub unsafe fn cpp_bitwise_xor_neg_neg_and_canonicalize(
        &self,
        result: TNode<BigInt>,
        x: TNode<BigInt>,
        y: TNode<BigInt>,
    ) {
        let mutable_big_int_bitwise_xor_neg_neg_and_canonicalize =
            self.external_constant(ExternalReference::mutable_big_int_bitwise_xor_nn_and_canonicalize_function());
        self.call_c_function_with_3_cargs::<BigInt, BigInt, BigInt>(
            mutable_big_int_bitwise_xor_neg_neg_and_canonicalize.to_node_ptr(),
            optional_3::from_value(MachineType::AnyTagged()),
            make_pair::<MachineType, Ptr<TNode<BigInt>>, _, _, MachineType, TNode<BigInt>>(
                MachineType::AnyTagged(),
                result,
            ),
            make_pair::<MachineType, Ptr<TNode<BigInt>>, _, _, MachineType, TNode<BigInt>>(MachineType::AnyTagged(), x),
            make_pair::<MachineType, Ptr<TNode<BigInt>>, _, _, MachineType, TNode<BigInt>>(MachineType::AnyTagged(), y),
        );
    }

    #[inline]
    pub unsafe fn cpp_bitwise_xor_pos_neg_and_canonicalize(
        &self,
        result: TNode<BigInt>,
        x: TNode<BigInt>,
        y: TNode<BigInt>,
    ) {
        let mutable_big_int_bitwise_xor_pos_neg_and_canonicalize =
            self.external_constant(ExternalReference::mutable_big_int_bitwise_xor_pn_and_canonicalize_function());
        self.call_c_function_with_3_cargs::<BigInt, BigInt, BigInt>(
            mutable_big_int_bitwise_xor_pos_neg_and_canonicalize.to_node_ptr(),
            optional_3::from_value(MachineType::AnyTagged()),
            make_pair::<MachineType, Ptr<TNode<BigInt>>, _, _, MachineType, TNode<BigInt>>(
                MachineType::AnyTagged(),
                result,
            ),
            make_pair::<MachineType, Ptr<TNode<BigInt>>, _, _, MachineType, TNode<BigInt>>(MachineType::AnyTagged(), x),
            make_pair::<MachineType, Ptr<TNode<BigInt>>, _, _, MachineType, TNode<BigInt>>(MachineType::AnyTagged(), y),
        );
    }

    #[inline]
    pub unsafe fn cpp_left_shift_and_canonicalize(
        &self,
        result: TNode<BigInt>,
        x: TNode<BigInt>,
        shift: TNode<IntPtrT>,
    ) {
        let mutable_big_int_left_shift_and_canonicalize =
            self.external_constant(ExternalReference::mutable_big_int_left_shift_and_canonicalize_function());
        self.call_c_function_with_3_cargs::<BigInt, BigInt, IntPtrT>(
            mutable_big_int_left_shift_and_canonicalize.to_node_ptr(),
            optional_3::from_value(MachineType::AnyTagged()),
            make_pair::<MachineType, Ptr<TNode<BigInt>>, _, _, MachineType, TNode<BigInt>>(
                MachineType::AnyTagged(),
                result,
            ),
            make_pair::<MachineType, Ptr<TNode<BigInt>>, _, _, MachineType, TNode<BigInt>>(MachineType::AnyTagged(), x),
            make_pair::<MachineType, Ptr<TNode<IntPtrT>>, _, _, MachineType, TNode<IntPtrT>>(
                MachineType::IntPtr(),
                shift,
            ),
        );
    }

    #[inline]
    pub unsafe fn cpp_right_shift_result_length(
        &self,
        x: TNode<BigInt>,
        x_sign: TNode<Uint32T>,
        shift: TNode<IntPtrT>,
    ) -> TNode<Uint32T> {
        let big_int_right_shift_result_length =
            self.external_constant(ExternalReference::big_int_right_shift_result_length_function());
        self.unchecked_cast::<Uint32T>(self.call_c_function_with_3_cargs::<BigInt, Uint32T, IntPtrT>(
            big_int_right_shift_result_length.to_node_ptr(),
            optional_3::from_value(MachineType::Uint32()),
            make_pair::<MachineType, Ptr<TNode<BigInt>>, _, _, MachineType, TNode<BigInt>>(MachineType::AnyTagged(), x),
            make_pair::<MachineType, Ptr<TNode<Uint32T>>, _, _, MachineType, TNode<Uint32T>>(
                MachineType::Uint32(),
                x_sign,
            ),
            make_pair::<MachineType, Ptr<TNode<IntPtrT>>, _, _, MachineType, TNode<IntPtrT>>(
                MachineType::IntPtr(),
                shift,
            ),
        ))
    }

    #[inline]
    pub unsafe fn cpp_right_shift_and_canonicalize(
        &self,
        result: TNode<BigInt>,
        x: TNode<BigInt>,
        shift: TNode<IntPtrT>,
        must_round_down: TNode<Uint32T>,
    ) {
        let mutable_big_int_right_shift_and_canonicalize =
            self.external_constant(ExternalReference::mutable_big_int_right_shift_and_canonicalize_function());
        self.call_c_function_with_4_cargs::<BigInt, BigInt, IntPtrT, Uint32T>(
            mutable_big_int_right_shift_and_canonicalize.to_node_ptr(),
            optional_3::from_value(MachineType::AnyTagged()),
            make_pair::<MachineType, Ptr<TNode<BigInt>>, _, _, MachineType, TNode<BigInt>>(
                MachineType::AnyTagged(),
                result,
            ),
            make_pair::<MachineType, Ptr<TNode<BigInt>>, _, _, MachineType, TNode<BigInt>>(MachineType::AnyTagged(), x),
            make_pair::<MachineType, Ptr<TNode<IntPtrT>>, _, _, MachineType, TNode<IntPtrT>>(
                MachineType::IntPtr(),
                shift,
            ),
            make_pair::<MachineType, Ptr<TNode<Uint32T>>, _, _, MachineType, TNode<Uint32T>>(
                MachineType::Uint32(),
                must_round_down,
            ),
        );
    }
}

impl rt::Destroy for BigIntBuiltinsAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut BigIntBuiltinsAssembler) { BigIntBuiltinsAssembler::destroy(&*this) }
}

/// https://tc39.es/proposal-bigint/#sec-to-big-int64
#[repr(C)]
#[derive(Clone, Copy)]
pub struct BigIntToI64Assembler {
    pub base: CodeStubAssembler,
}

rt::derives!(BigIntToI64Assembler, base: CodeStubAssembler);

impl BigIntToI64Assembler {
    pub unsafe fn generate_bigint_to_i64_impl(&self) {
        if !self.is64() {
            self.unreachable();
            return;
        }
        let value = self.parameter::<Object>(
            BigIntToI64DescriptorParameterIndices::Argument,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_920_VALUE.p() }),
        );
        let context = self.parameter::<Context>(
            BigIntToI64DescriptorParameterIndices::CONTEXT,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1928_VALUE.p() }),
        );
        let n = self.to_bigint(context, value);
        rt::object!(
            TypedCodeAssemblerVariable<UintPtrT>,
            var_low = TypedCodeAssemblerVariable::<UintPtrT>::construct::<
                { PHI_MACHINE_REPRESENTATION_OF_UINT_PTR_T as u8 },
            >(self.base_code_assembler.p())
        );
        rt::object!(
            TypedCodeAssemblerVariable<UintPtrT>,
            var_high = TypedCodeAssemblerVariable::<UintPtrT>::construct::<
                { PHI_MACHINE_REPRESENTATION_OF_UINT_PTR_T as u8 },
            >(self.base_code_assembler.p())
        );
        self.bigint_to_raw_bytes_with_var_low(n, var_low, var_high);
        self.return_word_t(TNode::from_t_node_uint_ptr_t(var_low.value()));
    }

    #[inline]
    pub unsafe fn destroy(&self) { CodeStubAssembler::destroy(self); }
}

impl Generate {
    pub unsafe fn BigIntToI64(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        // https://tc39.es/proposal-bigint/#sec-to-big-int64
        rt::object!(assembler = BigIntToI64Assembler::construct(state));
        state.set_initial_debug_information(c"BigIntToI64".p(), c"../../src/builtins/builtins-bigint-gen.cc".p(), 18);
        assembler.emit_builtin_prolog(builtin::BigIntToI64);
        assembler.generate_bigint_to_i64_impl();
    }
}

impl BigIntToI64Assembler {
    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) {
        CodeStubAssembler::construct(self, state);
        // https://tc39.es/proposal-bigint/#sec-to-big-int64
    }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        &self,
        index: BigIntToI64DescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<T> {
        // https://tc39.es/proposal-bigint/#sec-to-big-int64
        CodeAssembler::parameter::<T>(self, index as i32, loc)
    }
}

impl rt::Destroy for BigIntToI64Assembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut BigIntToI64Assembler) { BigIntToI64Assembler::destroy(&*this) }
}

/// https://tc39.es/proposal-bigint/#sec-to-big-int64
#[repr(C)]
#[derive(Clone, Copy)]
pub struct BigIntToI32PairAssembler {
    pub base: CodeStubAssembler,
}

rt::derives!(BigIntToI32PairAssembler, base: CodeStubAssembler);

impl BigIntToI32PairAssembler {
    pub unsafe fn generate_bigint_to_i32_pair_impl(&self) {
        if !self.is32() {
            self.unreachable();
            return;
        }
        let value = self.parameter::<Object>(
            BigIntToI32PairDescriptorParameterIndices::Argument,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1658_VALUE.p() }),
        );
        let context = self.parameter::<Context>(
            BigIntToI32PairDescriptorParameterIndices::CONTEXT,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_603_VALUE.p() }),
        );
        let bigint = self.to_bigint(context, value);
        rt::object!(
            TypedCodeAssemblerVariable<UintPtrT>,
            var_low = TypedCodeAssemblerVariable::<UintPtrT>::construct::<
                { PHI_MACHINE_REPRESENTATION_OF_UINT_PTR_T as u8 },
            >(self.base_code_assembler.p())
        );
        rt::object!(
            TypedCodeAssemblerVariable<UintPtrT>,
            var_high = TypedCodeAssemblerVariable::<UintPtrT>::construct::<
                { PHI_MACHINE_REPRESENTATION_OF_UINT_PTR_T as u8 },
            >(self.base_code_assembler.p())
        );
        self.bigint_to_raw_bytes_with_var_low(bigint, var_low, var_high);
        self.return_word_t_with_value2(
            TNode::from_t_node_uint_ptr_t(var_low.value()),
            TNode::from_t_node_uint_ptr_t(var_high.value()),
        );
    }

    #[inline]
    pub unsafe fn destroy(&self) { CodeStubAssembler::destroy(self); }
}

impl Generate {
    pub unsafe fn BigIntToI32Pair(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        // https://tc39.es/proposal-bigint/#sec-to-big-int64
        rt::object!(assembler = BigIntToI32PairAssembler::construct(state));
        state.set_initial_debug_information(
            c"BigIntToI32Pair".p(),
            c"../../src/builtins/builtins-bigint-gen.cc".p(),
            36,
        );
        assembler.emit_builtin_prolog(builtin::BigIntToI32Pair);
        assembler.generate_bigint_to_i32_pair_impl();
    }
}

impl BigIntToI32PairAssembler {
    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) {
        CodeStubAssembler::construct(self, state);
        // https://tc39.es/proposal-bigint/#sec-to-big-int64
    }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        &self,
        index: BigIntToI32PairDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<T> {
        // https://tc39.es/proposal-bigint/#sec-to-big-int64
        CodeAssembler::parameter::<T>(self, index as i32, loc)
    }
}

impl rt::Destroy for BigIntToI32PairAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut BigIntToI32PairAssembler) { BigIntToI32PairAssembler::destroy(&*this) }
}

impl Generate {
    /// https://tc39.es/proposal-bigint/#sec-bigint-constructor-number-value
    pub unsafe fn I64ToBigInt(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        // https://tc39.es/proposal-bigint/#sec-bigint-constructor-number-value
        rt::object!(assembler = I64ToBigIntAssembler::construct(state));
        state.set_initial_debug_information(c"I64ToBigInt".p(), c"../../src/builtins/builtins-bigint-gen.cc".p(), 54);
        assembler.emit_builtin_prolog(builtin::I64ToBigInt);
        assembler.generate_i64_to_bigint_impl();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct I64ToBigIntAssembler {
    pub base: CodeStubAssembler,
}

rt::derives!(I64ToBigIntAssembler, base: CodeStubAssembler);

impl I64ToBigIntAssembler {
    pub unsafe fn generate_i64_to_bigint_impl(&self) {
        if !self.is64() {
            self.unreachable();
            return;
        }
        let argument = self.unchecked_parameter(I64ToBigIntDescriptorParameterIndices::Argument);
        self.return_(TNode::from_t_node_bigint(self.bigint_from_int64(argument)));
    }

    #[inline]
    pub unsafe fn destroy(&self) { CodeStubAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) {
        CodeStubAssembler::construct(self, state);
        // https://tc39.es/proposal-bigint/#sec-bigint-constructor-number-value
    }

    #[inline]
    pub unsafe fn unchecked_parameter(&self, index: I64ToBigIntDescriptorParameterIndices) -> TNode<IntPtrT> {
        // https://tc39.es/proposal-bigint/#sec-bigint-constructor-number-value
        CodeAssembler::unchecked_parameter::<IntPtrT>(self, index as i32)
    }
}

impl rt::Destroy for I64ToBigIntAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut I64ToBigIntAssembler) { I64ToBigIntAssembler::destroy(&*this) }
}

impl Generate {
    /// https://tc39.es/proposal-bigint/#sec-bigint-constructor-number-value
    pub unsafe fn I32PairToBigInt(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        // https://tc39.es/proposal-bigint/#sec-bigint-constructor-number-value
        rt::object!(assembler = I32PairToBigIntAssembler::construct(state));
        state.set_initial_debug_information(
            c"I32PairToBigInt".p(),
            c"../../src/builtins/builtins-bigint-gen.cc".p(),
            66,
        );
        assembler.emit_builtin_prolog(builtin::I32PairToBigInt);
        assembler.generate_i32_pair_to_bigint_impl();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct I32PairToBigIntAssembler {
    pub base: CodeStubAssembler,
}

rt::derives!(I32PairToBigIntAssembler, base: CodeStubAssembler);

impl I32PairToBigIntAssembler {
    pub unsafe fn generate_i32_pair_to_bigint_impl(&self) {
        if !self.is32() {
            self.unreachable();
            return;
        }
        let low = self.unchecked_parameter(I32PairToBigIntDescriptorParameterIndices::Low);
        let high = self.unchecked_parameter(I32PairToBigIntDescriptorParameterIndices::High);
        self.return_(TNode::from_t_node_bigint(self.bigint_from_int32_pair(low, high)));
    }

    #[inline]
    pub unsafe fn destroy(&self) { CodeStubAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) {
        CodeStubAssembler::construct(self, state);
        // https://tc39.es/proposal-bigint/#sec-bigint-constructor-number-value
    }

    #[inline]
    pub unsafe fn unchecked_parameter(&self, index: I32PairToBigIntDescriptorParameterIndices) -> TNode<IntPtrT> {
        // https://tc39.es/proposal-bigint/#sec-bigint-constructor-number-value
        CodeAssembler::unchecked_parameter::<IntPtrT>(self, index as i32)
    }
}

impl rt::Destroy for I32PairToBigIntAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut I32PairToBigIntAssembler) { I32PairToBigIntAssembler::destroy(&*this) }
}
