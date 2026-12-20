// Copyright 2017 the V8 project authors. All rights reserved.
// Copyright 2019 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/builtins/builtins-bigint-gen.cc, src/builtins/builtins-bigint-gen.h

use crate::builtin_definitions::builtin;
use crate::include::v8_source_location::SourceLocation;
use crate::lib::optional::optional;
use crate::lib::source_location::source_location;
use crate::lib::utility::make_pair;
use crate::src::base::bit_field::{BIT_FIELD_MASK_8, BIT_FIELD_SHIFT_0, BIT_FIELD_SHIFT_8, BitField};
use crate::src::builtins::builtins::Generate;
use crate::src::builtins::builtins_array_gen::Parameter;
use crate::src::builtins::copies::lib::source_location::{
    SOURCE_LOCATION_IMPL_1113_VALUE, SOURCE_LOCATION_IMPL_1309_VALUE, SOURCE_LOCATION_IMPL_1379_VALUE,
    SOURCE_LOCATION_IMPL_599_VALUE,
};
use crate::src::codegen::code_stub_assembler::CodeStubAssembler;
use crate::src::codegen::external_reference::ExternalReference;
use crate::src::codegen::interface_descriptors::{
    BigIntToI32PairDescriptorParameterIndices, BigIntToI64DescriptorParameterIndices,
    I32PairToBigIntDescriptorParameterIndices, I64ToBigIntDescriptorParameterIndices,
};
use crate::src::codegen::machine_type::MachineType;
use crate::src::codegen::tnode::{
    Int32T, IntPtrT, PHI_MACHINE_REPRESENTATION_OF_UINT_PTR_T, TNode, Uint32T, UintPtrT, Word32T, WordT,
};
use crate::src::compiler::code_assembler::{CodeAssembler, CodeAssemblerState, TypedCodeAssemblerVariable};
use crate::src::objects::bigint::BigInt;
use crate::src::objects::contexts::Context;
use crate::src::objects::objects::Object;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BigIntBuiltinsAssembler {
    pub base: CodeStubAssembler,
}

impl BigIntBuiltinsAssembler {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { CodeStubAssembler::destroy(this as *mut CodeStubAssembler); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::construct(this as *mut CodeStubAssembler, state);
    }

    #[inline]
    pub unsafe fn read_bigint_length(this: *mut Self, value: TNode<BigInt>) -> TNode<IntPtrT> {
        let bitfield = CodeStubAssembler::load_bigint_bitfield(this as *mut CodeStubAssembler, value);
        CodeAssembler::change_int32_to_int_ptr(
            &raw mut (*this).base.base_code_assembler,
            TNode::<Word32T>::from_t_node_int32_t(CodeAssembler::signed(
                &raw mut (*this).base.base_code_assembler,
                TNode::<Word32T>::from_t_node_uint32_t(CodeStubAssembler::decode_word32::<
                    { BIT_FIELD_SHIFT_8 },
                    { BIT_FIELD_MASK_8 },
                >(this as *mut CodeStubAssembler, bitfield)),
            )),
        )
    }

    #[inline]
    pub unsafe fn read_bigint_sign(this: *mut Self, value: TNode<BigInt>) -> TNode<Uint32T> {
        let bitfield = CodeStubAssembler::load_bigint_bitfield(this as *mut CodeStubAssembler, value);
        CodeStubAssembler::decode_word32::<{ BIT_FIELD_SHIFT_0 }, { <BitField<bool, 0, 1>>::MASK_BOOL }>(
            this as *mut CodeStubAssembler,
            bitfield,
        )
    }

    #[inline]
    pub unsafe fn write_bigint_sign_and_length(
        this: *mut Self,
        bigint: TNode<BigInt>,
        sign: TNode<Uint32T>,
        length: TNode<IntPtrT>,
    ) {
        let bitfield = CodeAssembler::unsigned(
            &raw mut (*this).base.base_code_assembler,
            CodeAssembler::word32_or_word32_t(
                &raw mut (*this).base.base_code_assembler,
                TNode::<Word32T>::from_t_node_int32_t(CodeAssembler::word32_shl(
                    &raw mut (*this).base.base_code_assembler,
                    CodeStubAssembler::truncate_int_ptr_to_int32(this as *mut CodeStubAssembler, length),
                    CodeAssembler::int32_constant(&raw mut (*this).base.base_code_assembler, BIT_FIELD_SHIFT_8),
                )),
                CodeAssembler::word32_and_word32_t_word32_t(
                    &raw mut (*this).base.base_code_assembler,
                    TNode::<Word32T>::from_t_node_uint32_t(sign),
                    TNode::<Word32T>::from_t_node_int32_t(CodeAssembler::int32_constant(
                        &raw mut (*this).base.base_code_assembler,
                        <BitField<bool, 0, 1>>::MASK_BOOL as i32,
                    )),
                ),
            ),
        );
        CodeStubAssembler::store_bigint_bitfield(
            this as *mut CodeStubAssembler,
            bigint,
            TNode::<Word32T>::from_t_node_uint32_t(bitfield),
        );
    }

    #[inline]
    pub unsafe fn cpp_absolute_add_and_canonicalize(
        this: *mut Self,
        result: TNode<BigInt>,
        x: TNode<BigInt>,
        y: TNode<BigInt>,
    ) {
        let mutable_big_int_absolute_add_and_canonicalize = CodeAssembler::external_constant(
            &raw mut (*this).base.base_code_assembler,
            ExternalReference::mutable_big_int_absolute_add_and_canonicalize_function(),
        );
        CodeAssembler::call_c_function::<BigInt, BigInt, BigInt>(
            &raw mut (*this).base.base_code_assembler,
            mutable_big_int_absolute_add_and_canonicalize.to_node_ptr(),
            optional::<MachineType>::from_v(MachineType::AnyTagged()),
            make_pair::<MachineType, TNode<BigInt>>(MachineType::AnyTagged(), result),
            make_pair::<MachineType, TNode<BigInt>>(MachineType::AnyTagged(), x),
            make_pair::<MachineType, TNode<BigInt>>(MachineType::AnyTagged(), y),
        );
    }

    #[inline]
    pub unsafe fn cpp_absolute_sub_and_canonicalize(
        this: *mut Self,
        result: TNode<BigInt>,
        x: TNode<BigInt>,
        y: TNode<BigInt>,
    ) {
        let mutable_big_int_absolute_sub_and_canonicalize = CodeAssembler::external_constant(
            &raw mut (*this).base.base_code_assembler,
            ExternalReference::mutable_big_int_absolute_sub_and_canonicalize_function(),
        );
        CodeAssembler::call_c_function::<BigInt, BigInt, BigInt>(
            &raw mut (*this).base.base_code_assembler,
            mutable_big_int_absolute_sub_and_canonicalize.to_node_ptr(),
            optional::<MachineType>::from_v(MachineType::AnyTagged()),
            make_pair::<MachineType, TNode<BigInt>>(MachineType::AnyTagged(), result),
            make_pair::<MachineType, TNode<BigInt>>(MachineType::AnyTagged(), x),
            make_pair::<MachineType, TNode<BigInt>>(MachineType::AnyTagged(), y),
        );
    }

    #[inline]
    pub unsafe fn cpp_absolute_mul_and_canonicalize(
        this: *mut Self,
        result: TNode<BigInt>,
        x: TNode<BigInt>,
        y: TNode<BigInt>,
    ) -> TNode<Int32T> {
        let fn_ = CodeAssembler::external_constant(
            &raw mut (*this).base.base_code_assembler,
            ExternalReference::mutable_big_int_absolute_mul_and_canonicalize_function(),
        );
        let isolate_ptr = CodeAssembler::external_constant(
            &raw mut (*this).base.base_code_assembler,
            ExternalReference::isolate_address(),
        );
        CodeAssembler::unchecked_cast::<Int32T>(
            &raw mut (*this).base.base_code_assembler,
            CodeAssembler::call_c_function_machine_type_pair_machine_type_optional::<
                BigInt,
                BigInt,
                BigInt,
                ExternalReference,
            >(
                &raw mut (*this).base.base_code_assembler,
                fn_.to_node_ptr(),
                optional::<MachineType>::from_v(MachineType::Int32()),
                make_pair::<MachineType, TNode<BigInt>>(MachineType::AnyTagged(), result),
                make_pair::<MachineType, TNode<BigInt>>(MachineType::AnyTagged(), x),
                make_pair::<MachineType, TNode<BigInt>>(MachineType::AnyTagged(), y),
                make_pair::<MachineType, TNode<ExternalReference>>(MachineType::Pointer(), isolate_ptr),
            ),
        )
    }

    #[inline]
    pub unsafe fn cpp_absolute_div_and_canonicalize(
        this: *mut Self,
        result: TNode<BigInt>,
        x: TNode<BigInt>,
        y: TNode<BigInt>,
    ) -> TNode<Int32T> {
        let fn_ = CodeAssembler::external_constant(
            &raw mut (*this).base.base_code_assembler,
            ExternalReference::mutable_big_int_absolute_div_and_canonicalize_function(),
        );
        let isolate_ptr = CodeAssembler::external_constant(
            &raw mut (*this).base.base_code_assembler,
            ExternalReference::isolate_address(),
        );
        CodeAssembler::unchecked_cast::<Int32T>(
            &raw mut (*this).base.base_code_assembler,
            CodeAssembler::call_c_function_machine_type_pair_machine_type_optional::<
                BigInt,
                BigInt,
                BigInt,
                ExternalReference,
            >(
                &raw mut (*this).base.base_code_assembler,
                fn_.to_node_ptr(),
                optional::<MachineType>::from_v(MachineType::Int32()),
                make_pair::<MachineType, TNode<BigInt>>(MachineType::AnyTagged(), result),
                make_pair::<MachineType, TNode<BigInt>>(MachineType::AnyTagged(), x),
                make_pair::<MachineType, TNode<BigInt>>(MachineType::AnyTagged(), y),
                make_pair::<MachineType, TNode<ExternalReference>>(MachineType::Pointer(), isolate_ptr),
            ),
        )
    }

    #[inline]
    pub unsafe fn cpp_absolute_mod_and_canonicalize(
        this: *mut Self,
        result: TNode<BigInt>,
        x: TNode<BigInt>,
        y: TNode<BigInt>,
    ) -> TNode<Int32T> {
        let fn_ = CodeAssembler::external_constant(
            &raw mut (*this).base.base_code_assembler,
            ExternalReference::mutable_big_int_absolute_mod_and_canonicalize_function(),
        );
        let isolate_ptr = CodeAssembler::external_constant(
            &raw mut (*this).base.base_code_assembler,
            ExternalReference::isolate_address(),
        );
        CodeAssembler::unchecked_cast::<Int32T>(
            &raw mut (*this).base.base_code_assembler,
            CodeAssembler::call_c_function_machine_type_pair_machine_type_optional::<
                BigInt,
                BigInt,
                BigInt,
                ExternalReference,
            >(
                &raw mut (*this).base.base_code_assembler,
                fn_.to_node_ptr(),
                optional::<MachineType>::from_v(MachineType::Int32()),
                make_pair::<MachineType, TNode<BigInt>>(MachineType::AnyTagged(), result),
                make_pair::<MachineType, TNode<BigInt>>(MachineType::AnyTagged(), x),
                make_pair::<MachineType, TNode<BigInt>>(MachineType::AnyTagged(), y),
                make_pair::<MachineType, TNode<ExternalReference>>(MachineType::Pointer(), isolate_ptr),
            ),
        )
    }

    #[inline]
    pub unsafe fn cpp_bitwise_and_pos_pos_and_canonicalize(
        this: *mut Self,
        result: TNode<BigInt>,
        x: TNode<BigInt>,
        y: TNode<BigInt>,
    ) {
        let mutable_big_int_bitwise_and_pos_pos_and_canonicalize = CodeAssembler::external_constant(
            &raw mut (*this).base.base_code_assembler,
            ExternalReference::mutable_big_int_bitwise_and_pp_and_canonicalize_function(),
        );
        CodeAssembler::call_c_function::<BigInt, BigInt, BigInt>(
            &raw mut (*this).base.base_code_assembler,
            mutable_big_int_bitwise_and_pos_pos_and_canonicalize.to_node_ptr(),
            optional::<MachineType>::from_v(MachineType::AnyTagged()),
            make_pair::<MachineType, TNode<BigInt>>(MachineType::AnyTagged(), result),
            make_pair::<MachineType, TNode<BigInt>>(MachineType::AnyTagged(), x),
            make_pair::<MachineType, TNode<BigInt>>(MachineType::AnyTagged(), y),
        );
    }

    #[inline]
    pub unsafe fn cpp_bitwise_and_neg_neg_and_canonicalize(
        this: *mut Self,
        result: TNode<BigInt>,
        x: TNode<BigInt>,
        y: TNode<BigInt>,
    ) {
        let mutable_big_int_bitwise_and_neg_neg_and_canonicalize = CodeAssembler::external_constant(
            &raw mut (*this).base.base_code_assembler,
            ExternalReference::mutable_big_int_bitwise_and_nn_and_canonicalize_function(),
        );
        CodeAssembler::call_c_function::<BigInt, BigInt, BigInt>(
            &raw mut (*this).base.base_code_assembler,
            mutable_big_int_bitwise_and_neg_neg_and_canonicalize.to_node_ptr(),
            optional::<MachineType>::from_v(MachineType::AnyTagged()),
            make_pair::<MachineType, TNode<BigInt>>(MachineType::AnyTagged(), result),
            make_pair::<MachineType, TNode<BigInt>>(MachineType::AnyTagged(), x),
            make_pair::<MachineType, TNode<BigInt>>(MachineType::AnyTagged(), y),
        );
    }

    #[inline]
    pub unsafe fn cpp_bitwise_and_pos_neg_and_canonicalize(
        this: *mut Self,
        result: TNode<BigInt>,
        x: TNode<BigInt>,
        y: TNode<BigInt>,
    ) {
        let mutable_big_int_bitwise_and_pos_neg_and_canonicalize = CodeAssembler::external_constant(
            &raw mut (*this).base.base_code_assembler,
            ExternalReference::mutable_big_int_bitwise_and_pn_and_canonicalize_function(),
        );
        CodeAssembler::call_c_function::<BigInt, BigInt, BigInt>(
            &raw mut (*this).base.base_code_assembler,
            mutable_big_int_bitwise_and_pos_neg_and_canonicalize.to_node_ptr(),
            optional::<MachineType>::from_v(MachineType::AnyTagged()),
            make_pair::<MachineType, TNode<BigInt>>(MachineType::AnyTagged(), result),
            make_pair::<MachineType, TNode<BigInt>>(MachineType::AnyTagged(), x),
            make_pair::<MachineType, TNode<BigInt>>(MachineType::AnyTagged(), y),
        );
    }

    #[inline]
    pub unsafe fn cpp_bitwise_or_pos_pos_and_canonicalize(
        this: *mut Self,
        result: TNode<BigInt>,
        x: TNode<BigInt>,
        y: TNode<BigInt>,
    ) {
        let mutable_big_int_bitwise_or_pos_pos_and_canonicalize = CodeAssembler::external_constant(
            &raw mut (*this).base.base_code_assembler,
            ExternalReference::mutable_big_int_bitwise_or_pp_and_canonicalize_function(),
        );
        CodeAssembler::call_c_function::<BigInt, BigInt, BigInt>(
            &raw mut (*this).base.base_code_assembler,
            mutable_big_int_bitwise_or_pos_pos_and_canonicalize.to_node_ptr(),
            optional::<MachineType>::from_v(MachineType::AnyTagged()),
            make_pair::<MachineType, TNode<BigInt>>(MachineType::AnyTagged(), result),
            make_pair::<MachineType, TNode<BigInt>>(MachineType::AnyTagged(), x),
            make_pair::<MachineType, TNode<BigInt>>(MachineType::AnyTagged(), y),
        );
    }

    #[inline]
    pub unsafe fn cpp_bitwise_or_neg_neg_and_canonicalize(
        this: *mut Self,
        result: TNode<BigInt>,
        x: TNode<BigInt>,
        y: TNode<BigInt>,
    ) {
        let mutable_big_int_bitwise_or_neg_neg_and_canonicalize = CodeAssembler::external_constant(
            &raw mut (*this).base.base_code_assembler,
            ExternalReference::mutable_big_int_bitwise_or_nn_and_canonicalize_function(),
        );
        CodeAssembler::call_c_function::<BigInt, BigInt, BigInt>(
            &raw mut (*this).base.base_code_assembler,
            mutable_big_int_bitwise_or_neg_neg_and_canonicalize.to_node_ptr(),
            optional::<MachineType>::from_v(MachineType::AnyTagged()),
            make_pair::<MachineType, TNode<BigInt>>(MachineType::AnyTagged(), result),
            make_pair::<MachineType, TNode<BigInt>>(MachineType::AnyTagged(), x),
            make_pair::<MachineType, TNode<BigInt>>(MachineType::AnyTagged(), y),
        );
    }

    #[inline]
    pub unsafe fn cpp_bitwise_or_pos_neg_and_canonicalize(
        this: *mut Self,
        result: TNode<BigInt>,
        x: TNode<BigInt>,
        y: TNode<BigInt>,
    ) {
        let mutable_big_int_bitwise_or_pos_neg_and_canonicalize = CodeAssembler::external_constant(
            &raw mut (*this).base.base_code_assembler,
            ExternalReference::mutable_big_int_bitwise_or_pn_and_canonicalize_function(),
        );
        CodeAssembler::call_c_function::<BigInt, BigInt, BigInt>(
            &raw mut (*this).base.base_code_assembler,
            mutable_big_int_bitwise_or_pos_neg_and_canonicalize.to_node_ptr(),
            optional::<MachineType>::from_v(MachineType::AnyTagged()),
            make_pair::<MachineType, TNode<BigInt>>(MachineType::AnyTagged(), result),
            make_pair::<MachineType, TNode<BigInt>>(MachineType::AnyTagged(), x),
            make_pair::<MachineType, TNode<BigInt>>(MachineType::AnyTagged(), y),
        );
    }

    #[inline]
    pub unsafe fn cpp_bitwise_xor_pos_pos_and_canonicalize(
        this: *mut Self,
        result: TNode<BigInt>,
        x: TNode<BigInt>,
        y: TNode<BigInt>,
    ) {
        let mutable_big_int_bitwise_xor_pos_pos_and_canonicalize = CodeAssembler::external_constant(
            &raw mut (*this).base.base_code_assembler,
            ExternalReference::mutable_big_int_bitwise_xor_pp_and_canonicalize_function(),
        );
        CodeAssembler::call_c_function::<BigInt, BigInt, BigInt>(
            &raw mut (*this).base.base_code_assembler,
            mutable_big_int_bitwise_xor_pos_pos_and_canonicalize.to_node_ptr(),
            optional::<MachineType>::from_v(MachineType::AnyTagged()),
            make_pair::<MachineType, TNode<BigInt>>(MachineType::AnyTagged(), result),
            make_pair::<MachineType, TNode<BigInt>>(MachineType::AnyTagged(), x),
            make_pair::<MachineType, TNode<BigInt>>(MachineType::AnyTagged(), y),
        );
    }

    #[inline]
    pub unsafe fn cpp_bitwise_xor_neg_neg_and_canonicalize(
        this: *mut Self,
        result: TNode<BigInt>,
        x: TNode<BigInt>,
        y: TNode<BigInt>,
    ) {
        let mutable_big_int_bitwise_xor_neg_neg_and_canonicalize = CodeAssembler::external_constant(
            &raw mut (*this).base.base_code_assembler,
            ExternalReference::mutable_big_int_bitwise_xor_nn_and_canonicalize_function(),
        );
        CodeAssembler::call_c_function::<BigInt, BigInt, BigInt>(
            &raw mut (*this).base.base_code_assembler,
            mutable_big_int_bitwise_xor_neg_neg_and_canonicalize.to_node_ptr(),
            optional::<MachineType>::from_v(MachineType::AnyTagged()),
            make_pair::<MachineType, TNode<BigInt>>(MachineType::AnyTagged(), result),
            make_pair::<MachineType, TNode<BigInt>>(MachineType::AnyTagged(), x),
            make_pair::<MachineType, TNode<BigInt>>(MachineType::AnyTagged(), y),
        );
    }

    #[inline]
    pub unsafe fn cpp_bitwise_xor_pos_neg_and_canonicalize(
        this: *mut Self,
        result: TNode<BigInt>,
        x: TNode<BigInt>,
        y: TNode<BigInt>,
    ) {
        let mutable_big_int_bitwise_xor_pos_neg_and_canonicalize = CodeAssembler::external_constant(
            &raw mut (*this).base.base_code_assembler,
            ExternalReference::mutable_big_int_bitwise_xor_pn_and_canonicalize_function(),
        );
        CodeAssembler::call_c_function::<BigInt, BigInt, BigInt>(
            &raw mut (*this).base.base_code_assembler,
            mutable_big_int_bitwise_xor_pos_neg_and_canonicalize.to_node_ptr(),
            optional::<MachineType>::from_v(MachineType::AnyTagged()),
            make_pair::<MachineType, TNode<BigInt>>(MachineType::AnyTagged(), result),
            make_pair::<MachineType, TNode<BigInt>>(MachineType::AnyTagged(), x),
            make_pair::<MachineType, TNode<BigInt>>(MachineType::AnyTagged(), y),
        );
    }

    #[inline]
    pub unsafe fn cpp_left_shift_and_canonicalize(
        this: *mut Self,
        result: TNode<BigInt>,
        x: TNode<BigInt>,
        shift: TNode<IntPtrT>,
    ) {
        let mutable_big_int_left_shift_and_canonicalize = CodeAssembler::external_constant(
            &raw mut (*this).base.base_code_assembler,
            ExternalReference::mutable_big_int_left_shift_and_canonicalize_function(),
        );
        CodeAssembler::call_c_function::<BigInt, BigInt, IntPtrT>(
            &raw mut (*this).base.base_code_assembler,
            mutable_big_int_left_shift_and_canonicalize.to_node_ptr(),
            optional::<MachineType>::from_v(MachineType::AnyTagged()),
            make_pair::<MachineType, TNode<BigInt>>(MachineType::AnyTagged(), result),
            make_pair::<MachineType, TNode<BigInt>>(MachineType::AnyTagged(), x),
            make_pair::<MachineType, TNode<IntPtrT>>(MachineType::IntPtr(), shift),
        );
    }

    #[inline]
    pub unsafe fn cpp_right_shift_result_length(
        this: *mut Self,
        x: TNode<BigInt>,
        x_sign: TNode<Uint32T>,
        shift: TNode<IntPtrT>,
    ) -> TNode<Uint32T> {
        let big_int_right_shift_result_length = CodeAssembler::external_constant(
            &raw mut (*this).base.base_code_assembler,
            ExternalReference::big_int_right_shift_result_length_function(),
        );
        CodeAssembler::unchecked_cast::<Uint32T>(
            &raw mut (*this).base.base_code_assembler,
            CodeAssembler::call_c_function::<BigInt, Uint32T, IntPtrT>(
                &raw mut (*this).base.base_code_assembler,
                big_int_right_shift_result_length.to_node_ptr(),
                optional::<MachineType>::from_v(MachineType::Uint32()),
                make_pair::<MachineType, TNode<BigInt>>(MachineType::AnyTagged(), x),
                make_pair::<MachineType, TNode<Uint32T>>(MachineType::Uint32(), x_sign),
                make_pair::<MachineType, TNode<IntPtrT>>(MachineType::IntPtr(), shift),
            ),
        )
    }

    #[inline]
    pub unsafe fn cpp_right_shift_and_canonicalize(
        this: *mut Self,
        result: TNode<BigInt>,
        x: TNode<BigInt>,
        shift: TNode<IntPtrT>,
        must_round_down: TNode<Uint32T>,
    ) {
        let mutable_big_int_right_shift_and_canonicalize = CodeAssembler::external_constant(
            &raw mut (*this).base.base_code_assembler,
            ExternalReference::mutable_big_int_right_shift_and_canonicalize_function(),
        );
        CodeAssembler::call_c_function_machine_type_pair_machine_type_optional::<BigInt, BigInt, IntPtrT, Uint32T>(
            &raw mut (*this).base.base_code_assembler,
            mutable_big_int_right_shift_and_canonicalize.to_node_ptr(),
            optional::<MachineType>::from_v(MachineType::AnyTagged()),
            make_pair::<MachineType, TNode<BigInt>>(MachineType::AnyTagged(), result),
            make_pair::<MachineType, TNode<BigInt>>(MachineType::AnyTagged(), x),
            make_pair::<MachineType, TNode<IntPtrT>>(MachineType::IntPtr(), shift),
            make_pair::<MachineType, TNode<Uint32T>>(MachineType::Uint32(), must_round_down),
        );
    }
}

impl rt::Destroy for BigIntBuiltinsAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut BigIntBuiltinsAssembler) { BigIntBuiltinsAssembler::destroy(this) }
}

/// https://tc39.es/proposal-bigint/#sec-to-big-int64
#[repr(C)]
#[derive(Clone, Copy)]
pub struct BigIntToI64Assembler {
    pub base: CodeStubAssembler,
}

impl BigIntToI64Assembler {
    pub unsafe fn generate_bigint_to_i64_impl(this: *mut Self) {
        if !CodeAssembler::is64(&raw const (*this).base.base_code_assembler) {
            CodeAssembler::unreachable(&raw mut (*this).base.base_code_assembler);
            return;
        }
        let value = Self::parameter::<Object>(
            this,
            BigIntToI64DescriptorParameterIndices::Argument,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1379_VALUE.p() }),
        );
        let context = Self::parameter::<Context>(
            this,
            BigIntToI64DescriptorParameterIndices::CONTEXT,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1113_VALUE.p() }),
        );
        let n = CodeStubAssembler::to_bigint(this as *mut CodeStubAssembler, context, value);
        rt::object!(
            TypedCodeAssemblerVariable<UintPtrT>,
            var_low = TypedCodeAssemblerVariable::<UintPtrT>::construct::<
                { PHI_MACHINE_REPRESENTATION_OF_UINT_PTR_T as u8 },
            >(&raw mut (*this).base.base_code_assembler)
        );
        rt::object!(
            TypedCodeAssemblerVariable<UintPtrT>,
            var_high = TypedCodeAssemblerVariable::<UintPtrT>::construct::<
                { PHI_MACHINE_REPRESENTATION_OF_UINT_PTR_T as u8 },
            >(&raw mut (*this).base.base_code_assembler)
        );
        CodeStubAssembler::bigint_to_raw_bytes_with_var_low(this as *mut CodeStubAssembler, n, var_low, var_high);
        CodeAssembler::return_word_t(
            &raw mut (*this).base.base_code_assembler,
            TNode::<WordT>::from_t_node_uint_ptr_t(TypedCodeAssemblerVariable::<UintPtrT>::value(var_low)),
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { CodeStubAssembler::destroy(this as *mut CodeStubAssembler); }
}

impl Generate {
    pub unsafe fn BigIntToI64(state: *mut CodeAssemblerState) {
        // https://tc39.es/proposal-bigint/#sec-to-big-int64
        rt::object!(assembler = BigIntToI64Assembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"BigIntToI64".as_ptr(),
            c"../../src/builtins/builtins-bigint-gen.cc".as_ptr(),
            18,
        );
        CodeStubAssembler::emit_builtin_prolog(assembler as *mut CodeStubAssembler, builtin::BigIntToI64);
        BigIntToI64Assembler::generate_bigint_to_i64_impl(assembler);
    }
}

impl BigIntToI64Assembler {
    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::construct(this as *mut CodeStubAssembler, state);
        // https://tc39.es/proposal-bigint/#sec-to-big-int64
    }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        this: *mut Self,
        index: BigIntToI64DescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<T>
    where
        CodeAssembler: Parameter<T>,
    {
        // https://tc39.es/proposal-bigint/#sec-to-big-int64
        <CodeAssembler as Parameter<T>>::parameter(&raw mut (*this).base.base_code_assembler, index as i32, loc)
    }
}

impl rt::Destroy for BigIntToI64Assembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut BigIntToI64Assembler) { BigIntToI64Assembler::destroy(this) }
}

/// https://tc39.es/proposal-bigint/#sec-to-big-int64
#[repr(C)]
#[derive(Clone, Copy)]
pub struct BigIntToI32PairAssembler {
    pub base: CodeStubAssembler,
}

impl BigIntToI32PairAssembler {
    pub unsafe fn generate_bigint_to_i32_pair_impl(this: *mut Self) {
        if !CodeAssembler::is32(&raw const (*this).base.base_code_assembler) {
            CodeAssembler::unreachable(&raw mut (*this).base.base_code_assembler);
            return;
        }
        let value = Self::parameter::<Object>(
            this,
            BigIntToI32PairDescriptorParameterIndices::Argument,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1309_VALUE.p() }),
        );
        let context = Self::parameter::<Context>(
            this,
            BigIntToI32PairDescriptorParameterIndices::CONTEXT,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_599_VALUE.p() }),
        );
        let bigint = CodeStubAssembler::to_bigint(this as *mut CodeStubAssembler, context, value);
        rt::object!(
            TypedCodeAssemblerVariable<UintPtrT>,
            var_low = TypedCodeAssemblerVariable::<UintPtrT>::construct::<
                { PHI_MACHINE_REPRESENTATION_OF_UINT_PTR_T as u8 },
            >(&raw mut (*this).base.base_code_assembler)
        );
        rt::object!(
            TypedCodeAssemblerVariable<UintPtrT>,
            var_high = TypedCodeAssemblerVariable::<UintPtrT>::construct::<
                { PHI_MACHINE_REPRESENTATION_OF_UINT_PTR_T as u8 },
            >(&raw mut (*this).base.base_code_assembler)
        );
        CodeStubAssembler::bigint_to_raw_bytes_with_var_low(this as *mut CodeStubAssembler, bigint, var_low, var_high);
        CodeAssembler::return_word_t_with_value2(
            &raw mut (*this).base.base_code_assembler,
            TNode::<WordT>::from_t_node_uint_ptr_t(TypedCodeAssemblerVariable::<UintPtrT>::value(var_low)),
            TNode::<WordT>::from_t_node_uint_ptr_t(TypedCodeAssemblerVariable::<UintPtrT>::value(var_high)),
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { CodeStubAssembler::destroy(this as *mut CodeStubAssembler); }
}

impl Generate {
    pub unsafe fn BigIntToI32Pair(state: *mut CodeAssemblerState) {
        // https://tc39.es/proposal-bigint/#sec-to-big-int64
        rt::object!(assembler = BigIntToI32PairAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"BigIntToI32Pair".as_ptr(),
            c"../../src/builtins/builtins-bigint-gen.cc".as_ptr(),
            36,
        );
        CodeStubAssembler::emit_builtin_prolog(assembler as *mut CodeStubAssembler, builtin::BigIntToI32Pair);
        BigIntToI32PairAssembler::generate_bigint_to_i32_pair_impl(assembler);
    }
}

impl BigIntToI32PairAssembler {
    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::construct(this as *mut CodeStubAssembler, state);
        // https://tc39.es/proposal-bigint/#sec-to-big-int64
    }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        this: *mut Self,
        index: BigIntToI32PairDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<T>
    where
        CodeAssembler: Parameter<T>,
    {
        // https://tc39.es/proposal-bigint/#sec-to-big-int64
        <CodeAssembler as Parameter<T>>::parameter(&raw mut (*this).base.base_code_assembler, index as i32, loc)
    }
}

impl rt::Destroy for BigIntToI32PairAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut BigIntToI32PairAssembler) { BigIntToI32PairAssembler::destroy(this) }
}

impl Generate {
    /// https://tc39.es/proposal-bigint/#sec-bigint-constructor-number-value
    pub unsafe fn I64ToBigInt(state: *mut CodeAssemblerState) {
        // https://tc39.es/proposal-bigint/#sec-bigint-constructor-number-value
        rt::object!(assembler = I64ToBigIntAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"I64ToBigInt".as_ptr(),
            c"../../src/builtins/builtins-bigint-gen.cc".as_ptr(),
            54,
        );
        CodeStubAssembler::emit_builtin_prolog(assembler as *mut CodeStubAssembler, builtin::I64ToBigInt);
        I64ToBigIntAssembler::generate_i64_to_bigint_impl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct I64ToBigIntAssembler {
    pub base: CodeStubAssembler,
}

impl I64ToBigIntAssembler {
    pub unsafe fn generate_i64_to_bigint_impl(this: *mut Self) {
        if !CodeAssembler::is64(&raw const (*this).base.base_code_assembler) {
            CodeAssembler::unreachable(&raw mut (*this).base.base_code_assembler);
            return;
        }
        let argument = Self::unchecked_parameter(this, I64ToBigIntDescriptorParameterIndices::Argument);
        CodeAssembler::return_(
            &raw mut (*this).base.base_code_assembler,
            TNode::<Object>::from_t_node_bigint(CodeStubAssembler::bigint_from_int64(
                this as *mut CodeStubAssembler,
                argument,
            )),
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { CodeStubAssembler::destroy(this as *mut CodeStubAssembler); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::construct(this as *mut CodeStubAssembler, state);
        // https://tc39.es/proposal-bigint/#sec-bigint-constructor-number-value
    }

    #[inline]
    pub unsafe fn unchecked_parameter(this: *mut Self, index: I64ToBigIntDescriptorParameterIndices) -> TNode<IntPtrT> {
        // https://tc39.es/proposal-bigint/#sec-bigint-constructor-number-value
        CodeAssembler::unchecked_parameter::<IntPtrT>(&raw mut (*this).base.base_code_assembler, index as i32)
    }
}

impl rt::Destroy for I64ToBigIntAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut I64ToBigIntAssembler) { I64ToBigIntAssembler::destroy(this) }
}

impl Generate {
    /// https://tc39.es/proposal-bigint/#sec-bigint-constructor-number-value
    pub unsafe fn I32PairToBigInt(state: *mut CodeAssemblerState) {
        // https://tc39.es/proposal-bigint/#sec-bigint-constructor-number-value
        rt::object!(assembler = I32PairToBigIntAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"I32PairToBigInt".as_ptr(),
            c"../../src/builtins/builtins-bigint-gen.cc".as_ptr(),
            66,
        );
        CodeStubAssembler::emit_builtin_prolog(assembler as *mut CodeStubAssembler, builtin::I32PairToBigInt);
        I32PairToBigIntAssembler::generate_i32_pair_to_bigint_impl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct I32PairToBigIntAssembler {
    pub base: CodeStubAssembler,
}

impl I32PairToBigIntAssembler {
    pub unsafe fn generate_i32_pair_to_bigint_impl(this: *mut Self) {
        if !CodeAssembler::is32(&raw const (*this).base.base_code_assembler) {
            CodeAssembler::unreachable(&raw mut (*this).base.base_code_assembler);
            return;
        }
        let low = Self::unchecked_parameter(this, I32PairToBigIntDescriptorParameterIndices::Low);
        let high = Self::unchecked_parameter(this, I32PairToBigIntDescriptorParameterIndices::High);
        CodeAssembler::return_(
            &raw mut (*this).base.base_code_assembler,
            TNode::<Object>::from_t_node_bigint(CodeStubAssembler::bigint_from_int32_pair(
                this as *mut CodeStubAssembler,
                low,
                high,
            )),
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { CodeStubAssembler::destroy(this as *mut CodeStubAssembler); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::construct(this as *mut CodeStubAssembler, state);
        // https://tc39.es/proposal-bigint/#sec-bigint-constructor-number-value
    }

    #[inline]
    pub unsafe fn unchecked_parameter(
        this: *mut Self,
        index: I32PairToBigIntDescriptorParameterIndices,
    ) -> TNode<IntPtrT> {
        // https://tc39.es/proposal-bigint/#sec-bigint-constructor-number-value
        CodeAssembler::unchecked_parameter::<IntPtrT>(&raw mut (*this).base.base_code_assembler, index as i32)
    }
}

impl rt::Destroy for I32PairToBigIntAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut I32PairToBigIntAssembler) { I32PairToBigIntAssembler::destroy(this) }
}
