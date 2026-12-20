// Copyright 2017 the V8 project authors. All rights reserved.
// Copyright 2019 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/builtins/builtins-bigint-gen.cc, src/builtins/builtins-bigint-gen.h

use crate::builtin_definitions::builtin;
use crate::include::v8_source_location::SourceLocation;
use crate::lib::source_location::source_location;
use crate::src::base::bit_field::{BitField_bool_0_1, BitField_u32_8_24};
use crate::src::builtins::builtins::Generate;
use crate::src::builtins::copies::lib::__utility::pair::{
    __Cr_make_pair_MachineType_TNode_IntPtrT_ref_MachineType_ref_TNode_IntPtrT_ref_525_37519,
    make_pair_MachineType_0d3f, make_pair_MachineType_TNode_BigInt_ref, make_pair_MachineType_TNode_Uint32T_ref,
};
use crate::src::builtins::copies::lib::source_location::{
    __Cr_source_location___impl_value_3aeca, __Cr_source_location___impl_value_829a4,
    __Cr_source_location___impl_value_8dbce, __Cr_source_location___impl_value_91082,
};
use crate::src::builtins::copies::src::codegen::tnode::TNode_BigInt;
use crate::src::builtins::copies::src::compiler::code_assembler::TypedCodeAssemblerVariable_UintPtrT;
use crate::src::codegen::code_stub_assembler::CodeStubAssembler;
use crate::src::codegen::external_reference::ExternalReference;
use crate::src::codegen::interface_descriptors::{
    BigIntToI32PairDescriptor, BigIntToI32PairDescriptor_ParameterIndices, BigIntToI64Descriptor,
    BigIntToI64Descriptor_ParameterIndices, I32PairToBigIntDescriptor, I32PairToBigIntDescriptor_ParameterIndices,
    I64ToBigIntDescriptor, I64ToBigIntDescriptor_ParameterIndices,
};
use crate::src::codegen::machine_type::MachineType;
use crate::src::codegen::tnode::{
    TNode_Context, TNode_Int32T, TNode_IntPtrT, TNode_Object, TNode_Uint32T, TNode_Word32T, TNode_WordT,
};
use crate::src::compiler::code_assembler::{CodeAssembler, CodeAssemblerState};
use crate::src::copies::lib::__optional::optional::optional_MachineType;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BigIntToI64Assembler {
    pub base: CodeStubAssembler,
}

impl rt::Destroy for BigIntToI64Assembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut BigIntToI64Assembler) { BigIntToI64Assembler::dtor(this) }
}

impl BigIntToI64Assembler {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::ctor(this as *mut CodeStubAssembler, state);
    }

    pub unsafe fn GenerateBigIntToI64Impl(this: *mut Self) {
        if !CodeAssembler::Is64(&raw const (*this).base.base_CodeAssembler) {
            CodeAssembler::Unreachable(&raw mut (*this).base.base_CodeAssembler);
            return;
        }
        let value = Self::Parameter_Object(
            this,
            BigIntToI64Descriptor::kArgument,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_829a4.p() }),
        );
        let context = Self::Parameter_Context(
            this,
            BigIntToI64Descriptor::kContext,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_3aeca.p() }),
        );
        let n = CodeStubAssembler::ToBigInt(this as *mut CodeStubAssembler, context, value);
        let mut var_low = rt::room!(TypedCodeAssemblerVariable_UintPtrT);
        TypedCodeAssemblerVariable_UintPtrT::ctor(&raw mut var_low, &raw mut (*this).base.base_CodeAssembler);
        let _var_low = rt::guard(&raw mut var_low);
        let mut var_high = rt::room!(TypedCodeAssemblerVariable_UintPtrT);
        TypedCodeAssemblerVariable_UintPtrT::ctor(&raw mut var_high, &raw mut (*this).base.base_CodeAssembler);
        let _var_high = rt::guard(&raw mut var_high);
        CodeStubAssembler::BigIntToRawBytes_TypedCodeAssemblerVariable_UintPtrT_ptr(
            this as *mut CodeStubAssembler,
            n,
            &raw mut var_low,
            &raw mut var_high,
        );
        CodeAssembler::Return(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_WordT::new_UintPtrT(TypedCodeAssemblerVariable_UintPtrT::value(&raw const var_low)),
        );
    }

    #[inline]
    pub unsafe fn Parameter_Context(
        this: *mut Self,
        index: BigIntToI64Descriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Context {
        CodeAssembler::Parameter_Context(&raw mut (*this).base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_Object(
        this: *mut Self,
        index: BigIntToI64Descriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Object {
        CodeAssembler::Parameter_Object(&raw mut (*this).base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CodeStubAssembler::dtor(this as *mut CodeStubAssembler); }
}

impl Generate {
    pub unsafe fn BigIntToI64(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(BigIntToI64Assembler);
        BigIntToI64Assembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"BigIntToI64".as_ptr(),
            c"../../src/builtins/builtins-bigint-gen.cc".as_ptr(),
            18,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut assembler.base, builtin::BigIntToI64);
        BigIntToI64Assembler::GenerateBigIntToI64Impl(&raw mut assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BigIntToI32PairAssembler {
    pub base: CodeStubAssembler,
}

impl rt::Destroy for BigIntToI32PairAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut BigIntToI32PairAssembler) { BigIntToI32PairAssembler::dtor(this) }
}

impl BigIntToI32PairAssembler {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::ctor(this as *mut CodeStubAssembler, state);
    }

    pub unsafe fn GenerateBigIntToI32PairImpl(this: *mut Self) {
        if !CodeAssembler::Is32(&raw const (*this).base.base_CodeAssembler) {
            CodeAssembler::Unreachable(&raw mut (*this).base.base_CodeAssembler);
            return;
        }
        let value = Self::Parameter_Object(
            this,
            BigIntToI32PairDescriptor::kArgument,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_91082.p() }),
        );
        let context = Self::Parameter_Context(
            this,
            BigIntToI32PairDescriptor::kContext,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_8dbce.p() }),
        );
        let bigint = CodeStubAssembler::ToBigInt(this as *mut CodeStubAssembler, context, value);
        let mut var_low = rt::room!(TypedCodeAssemblerVariable_UintPtrT);
        TypedCodeAssemblerVariable_UintPtrT::ctor(&raw mut var_low, &raw mut (*this).base.base_CodeAssembler);
        let _var_low = rt::guard(&raw mut var_low);
        let mut var_high = rt::room!(TypedCodeAssemblerVariable_UintPtrT);
        TypedCodeAssemblerVariable_UintPtrT::ctor(&raw mut var_high, &raw mut (*this).base.base_CodeAssembler);
        let _var_high = rt::guard(&raw mut var_high);
        CodeStubAssembler::BigIntToRawBytes_TypedCodeAssemblerVariable_UintPtrT_ptr(
            this as *mut CodeStubAssembler,
            bigint,
            &raw mut var_low,
            &raw mut var_high,
        );
        CodeAssembler::Return_TNode_WordT(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_WordT::new_UintPtrT(TypedCodeAssemblerVariable_UintPtrT::value(&raw const var_low)),
            TNode_WordT::new_UintPtrT(TypedCodeAssemblerVariable_UintPtrT::value(&raw const var_high)),
        );
    }

    #[inline]
    pub unsafe fn Parameter_Context(
        this: *mut Self,
        index: BigIntToI32PairDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Context {
        CodeAssembler::Parameter_Context(&raw mut (*this).base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_Object(
        this: *mut Self,
        index: BigIntToI32PairDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Object {
        CodeAssembler::Parameter_Object(&raw mut (*this).base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CodeStubAssembler::dtor(this as *mut CodeStubAssembler); }
}

impl Generate {
    pub unsafe fn BigIntToI32Pair(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(BigIntToI32PairAssembler);
        BigIntToI32PairAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"BigIntToI32Pair".as_ptr(),
            c"../../src/builtins/builtins-bigint-gen.cc".as_ptr(),
            36,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut assembler.base, builtin::BigIntToI32Pair);
        BigIntToI32PairAssembler::GenerateBigIntToI32PairImpl(&raw mut assembler);
    }

    pub unsafe fn I64ToBigInt(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(I64ToBigIntAssembler);
        I64ToBigIntAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"I64ToBigInt".as_ptr(),
            c"../../src/builtins/builtins-bigint-gen.cc".as_ptr(),
            54,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut assembler.base, builtin::I64ToBigInt);
        I64ToBigIntAssembler::GenerateI64ToBigIntImpl(&raw mut assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct I64ToBigIntAssembler {
    pub base: CodeStubAssembler,
}

impl rt::Destroy for I64ToBigIntAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut I64ToBigIntAssembler) { I64ToBigIntAssembler::dtor(this) }
}

impl I64ToBigIntAssembler {
    pub unsafe fn GenerateI64ToBigIntImpl(this: *mut Self) {
        if !CodeAssembler::Is64(&raw const (*this).base.base_CodeAssembler) {
            CodeAssembler::Unreachable(&raw mut (*this).base.base_CodeAssembler);
            return;
        }
        let argument = Self::UncheckedParameter_IntPtrT(this, I64ToBigIntDescriptor::kArgument);
        CodeAssembler::Return_TNode_Object(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_Object::new_BigInt(CodeStubAssembler::BigIntFromInt64(this as *mut CodeStubAssembler, argument)),
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::ctor(this as *mut CodeStubAssembler, state);
    }

    #[inline]
    pub unsafe fn UncheckedParameter_IntPtrT(
        this: *mut Self,
        index: I64ToBigIntDescriptor_ParameterIndices,
    ) -> TNode_IntPtrT {
        CodeAssembler::UncheckedParameter_IntPtrT(&raw mut (*this).base.base_CodeAssembler, index)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CodeStubAssembler::dtor(this as *mut CodeStubAssembler); }
}

impl Generate {
    pub unsafe fn I32PairToBigInt(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(I32PairToBigIntAssembler);
        I32PairToBigIntAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"I32PairToBigInt".as_ptr(),
            c"../../src/builtins/builtins-bigint-gen.cc".as_ptr(),
            66,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut assembler.base, builtin::I32PairToBigInt);
        I32PairToBigIntAssembler::GenerateI32PairToBigIntImpl(&raw mut assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct I32PairToBigIntAssembler {
    pub base: CodeStubAssembler,
}

impl rt::Destroy for I32PairToBigIntAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut I32PairToBigIntAssembler) { I32PairToBigIntAssembler::dtor(this) }
}

impl I32PairToBigIntAssembler {
    pub unsafe fn GenerateI32PairToBigIntImpl(this: *mut Self) {
        if !CodeAssembler::Is32(&raw const (*this).base.base_CodeAssembler) {
            CodeAssembler::Unreachable(&raw mut (*this).base.base_CodeAssembler);
            return;
        }
        let low = Self::UncheckedParameter_IntPtrT(this, I32PairToBigIntDescriptor::kLow);
        let high = Self::UncheckedParameter_IntPtrT(this, I32PairToBigIntDescriptor::kHigh);
        CodeAssembler::Return_TNode_Object(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_Object::new_BigInt(CodeStubAssembler::BigIntFromInt32Pair(this as *mut CodeStubAssembler, low, high)),
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::ctor(this as *mut CodeStubAssembler, state);
    }

    #[inline]
    pub unsafe fn UncheckedParameter_IntPtrT(
        this: *mut Self,
        index: I32PairToBigIntDescriptor_ParameterIndices,
    ) -> TNode_IntPtrT {
        CodeAssembler::UncheckedParameter_IntPtrT(&raw mut (*this).base.base_CodeAssembler, index)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CodeStubAssembler::dtor(this as *mut CodeStubAssembler); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BigIntBuiltinsAssembler {
    pub base: CodeStubAssembler,
}

impl rt::Destroy for BigIntBuiltinsAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut BigIntBuiltinsAssembler) { BigIntBuiltinsAssembler::dtor(this) }
}

impl BigIntBuiltinsAssembler {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CodeStubAssembler::dtor(this as *mut CodeStubAssembler); }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::ctor(this as *mut CodeStubAssembler, state);
    }

    #[inline]
    pub unsafe fn ReadBigIntLength(this: *mut Self, value: TNode_BigInt) -> TNode_IntPtrT {
        let bitfield = CodeStubAssembler::LoadBigIntBitfield(this as *mut CodeStubAssembler, value);
        CodeAssembler::ChangeInt32ToIntPtr(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_Word32T::new_Int32T(CodeAssembler::Signed_TNode_Word32T(
                &raw mut (*this).base.base_CodeAssembler,
                TNode_Word32T::new_Uint32T(CodeStubAssembler::DecodeWord32_BitField_u32_8_24(
                    this as *mut CodeStubAssembler,
                    bitfield,
                )),
            )),
        )
    }

    #[inline]
    pub unsafe fn ReadBigIntSign(this: *mut Self, value: TNode_BigInt) -> TNode_Uint32T {
        let bitfield = CodeStubAssembler::LoadBigIntBitfield(this as *mut CodeStubAssembler, value);
        CodeStubAssembler::DecodeWord32_BitField_bool_0_1(this as *mut CodeStubAssembler, bitfield)
    }

    #[inline]
    pub unsafe fn WriteBigIntSignAndLength(
        this: *mut Self,
        bigint: TNode_BigInt,
        sign: TNode_Uint32T,
        length: TNode_IntPtrT,
    ) {
        let bitfield = CodeAssembler::Unsigned_TNode_Word32T(
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssembler::Word32Or_TNode_Word32T(
                &raw mut (*this).base.base_CodeAssembler,
                TNode_Word32T::new_Int32T(CodeAssembler::Word32Shl_TNode_Int32T(
                    &raw mut (*this).base.base_CodeAssembler,
                    CodeStubAssembler::TruncateIntPtrToInt32(this as *mut CodeStubAssembler, length),
                    CodeAssembler::Int32Constant(&raw mut (*this).base.base_CodeAssembler, BitField_u32_8_24::kShift),
                )),
                CodeAssembler::Word32And_TNode_Word32T(
                    &raw mut (*this).base.base_CodeAssembler,
                    TNode_Word32T::new_Uint32T(sign),
                    TNode_Word32T::new_Int32T(CodeAssembler::Int32Constant(
                        &raw mut (*this).base.base_CodeAssembler,
                        BitField_bool_0_1::kMask as i32,
                    )),
                ),
            ),
        );
        CodeStubAssembler::StoreBigIntBitfield(
            this as *mut CodeStubAssembler,
            bigint,
            TNode_Word32T::new_Uint32T(bitfield),
        );
    }

    #[inline]
    pub unsafe fn CppAbsoluteAddAndCanonicalize(
        this: *mut Self,
        result: TNode_BigInt,
        x: TNode_BigInt,
        y: TNode_BigInt,
    ) {
        let mutable_big_int_absolute_add_and_canonicalize = CodeAssembler::ExternalConstant(
            &raw mut (*this).base.base_CodeAssembler,
            ExternalReference::mutable_big_int_absolute_add_and_canonicalize_function(),
        );
        CodeAssembler::CallCFunction_088e(
            &raw mut (*this).base.base_CodeAssembler,
            mutable_big_int_absolute_add_and_canonicalize.to_Node_ptr(),
            optional_MachineType::new_MachineType_0(MachineType::AnyTagged()),
            make_pair_MachineType_TNode_BigInt_ref(MachineType::AnyTagged(), result),
            make_pair_MachineType_TNode_BigInt_ref(MachineType::AnyTagged(), x),
            make_pair_MachineType_TNode_BigInt_ref(MachineType::AnyTagged(), y),
        );
    }

    #[inline]
    pub unsafe fn CppAbsoluteSubAndCanonicalize(
        this: *mut Self,
        result: TNode_BigInt,
        x: TNode_BigInt,
        y: TNode_BigInt,
    ) {
        let mutable_big_int_absolute_sub_and_canonicalize = CodeAssembler::ExternalConstant(
            &raw mut (*this).base.base_CodeAssembler,
            ExternalReference::mutable_big_int_absolute_sub_and_canonicalize_function(),
        );
        CodeAssembler::CallCFunction_088e(
            &raw mut (*this).base.base_CodeAssembler,
            mutable_big_int_absolute_sub_and_canonicalize.to_Node_ptr(),
            optional_MachineType::new_MachineType_0(MachineType::AnyTagged()),
            make_pair_MachineType_TNode_BigInt_ref(MachineType::AnyTagged(), result),
            make_pair_MachineType_TNode_BigInt_ref(MachineType::AnyTagged(), x),
            make_pair_MachineType_TNode_BigInt_ref(MachineType::AnyTagged(), y),
        );
    }

    #[inline]
    pub unsafe fn CppAbsoluteMulAndCanonicalize(
        this: *mut Self,
        result: TNode_BigInt,
        x: TNode_BigInt,
        y: TNode_BigInt,
    ) -> TNode_Int32T {
        let fn_ = CodeAssembler::ExternalConstant(
            &raw mut (*this).base.base_CodeAssembler,
            ExternalReference::mutable_big_int_absolute_mul_and_canonicalize_function(),
        );
        let isolate_ptr = CodeAssembler::ExternalConstant(
            &raw mut (*this).base.base_CodeAssembler,
            ExternalReference::isolate_address(),
        );
        CodeAssembler::UncheckedCast_Int32T(
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssembler::CallCFunction_a86d(
                &raw mut (*this).base.base_CodeAssembler,
                fn_.to_Node_ptr(),
                optional_MachineType::new_MachineType_0(MachineType::Int32()),
                make_pair_MachineType_TNode_BigInt_ref(MachineType::AnyTagged(), result),
                make_pair_MachineType_TNode_BigInt_ref(MachineType::AnyTagged(), x),
                make_pair_MachineType_TNode_BigInt_ref(MachineType::AnyTagged(), y),
                make_pair_MachineType_0d3f(MachineType::Pointer(), isolate_ptr),
            ),
        )
    }

    #[inline]
    pub unsafe fn CppAbsoluteDivAndCanonicalize(
        this: *mut Self,
        result: TNode_BigInt,
        x: TNode_BigInt,
        y: TNode_BigInt,
    ) -> TNode_Int32T {
        let fn_ = CodeAssembler::ExternalConstant(
            &raw mut (*this).base.base_CodeAssembler,
            ExternalReference::mutable_big_int_absolute_div_and_canonicalize_function(),
        );
        let isolate_ptr = CodeAssembler::ExternalConstant(
            &raw mut (*this).base.base_CodeAssembler,
            ExternalReference::isolate_address(),
        );
        CodeAssembler::UncheckedCast_Int32T(
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssembler::CallCFunction_a86d(
                &raw mut (*this).base.base_CodeAssembler,
                fn_.to_Node_ptr(),
                optional_MachineType::new_MachineType_0(MachineType::Int32()),
                make_pair_MachineType_TNode_BigInt_ref(MachineType::AnyTagged(), result),
                make_pair_MachineType_TNode_BigInt_ref(MachineType::AnyTagged(), x),
                make_pair_MachineType_TNode_BigInt_ref(MachineType::AnyTagged(), y),
                make_pair_MachineType_0d3f(MachineType::Pointer(), isolate_ptr),
            ),
        )
    }

    #[inline]
    pub unsafe fn CppAbsoluteModAndCanonicalize(
        this: *mut Self,
        result: TNode_BigInt,
        x: TNode_BigInt,
        y: TNode_BigInt,
    ) -> TNode_Int32T {
        let fn_ = CodeAssembler::ExternalConstant(
            &raw mut (*this).base.base_CodeAssembler,
            ExternalReference::mutable_big_int_absolute_mod_and_canonicalize_function(),
        );
        let isolate_ptr = CodeAssembler::ExternalConstant(
            &raw mut (*this).base.base_CodeAssembler,
            ExternalReference::isolate_address(),
        );
        CodeAssembler::UncheckedCast_Int32T(
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssembler::CallCFunction_a86d(
                &raw mut (*this).base.base_CodeAssembler,
                fn_.to_Node_ptr(),
                optional_MachineType::new_MachineType_0(MachineType::Int32()),
                make_pair_MachineType_TNode_BigInt_ref(MachineType::AnyTagged(), result),
                make_pair_MachineType_TNode_BigInt_ref(MachineType::AnyTagged(), x),
                make_pair_MachineType_TNode_BigInt_ref(MachineType::AnyTagged(), y),
                make_pair_MachineType_0d3f(MachineType::Pointer(), isolate_ptr),
            ),
        )
    }

    #[inline]
    pub unsafe fn CppBitwiseAndPosPosAndCanonicalize(
        this: *mut Self,
        result: TNode_BigInt,
        x: TNode_BigInt,
        y: TNode_BigInt,
    ) {
        let mutable_big_int_bitwise_and_pos_pos_and_canonicalize = CodeAssembler::ExternalConstant(
            &raw mut (*this).base.base_CodeAssembler,
            ExternalReference::mutable_big_int_bitwise_and_pp_and_canonicalize_function(),
        );
        CodeAssembler::CallCFunction_088e(
            &raw mut (*this).base.base_CodeAssembler,
            mutable_big_int_bitwise_and_pos_pos_and_canonicalize.to_Node_ptr(),
            optional_MachineType::new_MachineType_0(MachineType::AnyTagged()),
            make_pair_MachineType_TNode_BigInt_ref(MachineType::AnyTagged(), result),
            make_pair_MachineType_TNode_BigInt_ref(MachineType::AnyTagged(), x),
            make_pair_MachineType_TNode_BigInt_ref(MachineType::AnyTagged(), y),
        );
    }

    #[inline]
    pub unsafe fn CppBitwiseAndNegNegAndCanonicalize(
        this: *mut Self,
        result: TNode_BigInt,
        x: TNode_BigInt,
        y: TNode_BigInt,
    ) {
        let mutable_big_int_bitwise_and_neg_neg_and_canonicalize = CodeAssembler::ExternalConstant(
            &raw mut (*this).base.base_CodeAssembler,
            ExternalReference::mutable_big_int_bitwise_and_nn_and_canonicalize_function(),
        );
        CodeAssembler::CallCFunction_088e(
            &raw mut (*this).base.base_CodeAssembler,
            mutable_big_int_bitwise_and_neg_neg_and_canonicalize.to_Node_ptr(),
            optional_MachineType::new_MachineType_0(MachineType::AnyTagged()),
            make_pair_MachineType_TNode_BigInt_ref(MachineType::AnyTagged(), result),
            make_pair_MachineType_TNode_BigInt_ref(MachineType::AnyTagged(), x),
            make_pair_MachineType_TNode_BigInt_ref(MachineType::AnyTagged(), y),
        );
    }

    #[inline]
    pub unsafe fn CppBitwiseAndPosNegAndCanonicalize(
        this: *mut Self,
        result: TNode_BigInt,
        x: TNode_BigInt,
        y: TNode_BigInt,
    ) {
        let mutable_big_int_bitwise_and_pos_neg_and_canonicalize = CodeAssembler::ExternalConstant(
            &raw mut (*this).base.base_CodeAssembler,
            ExternalReference::mutable_big_int_bitwise_and_pn_and_canonicalize_function(),
        );
        CodeAssembler::CallCFunction_088e(
            &raw mut (*this).base.base_CodeAssembler,
            mutable_big_int_bitwise_and_pos_neg_and_canonicalize.to_Node_ptr(),
            optional_MachineType::new_MachineType_0(MachineType::AnyTagged()),
            make_pair_MachineType_TNode_BigInt_ref(MachineType::AnyTagged(), result),
            make_pair_MachineType_TNode_BigInt_ref(MachineType::AnyTagged(), x),
            make_pair_MachineType_TNode_BigInt_ref(MachineType::AnyTagged(), y),
        );
    }

    #[inline]
    pub unsafe fn CppBitwiseOrPosPosAndCanonicalize(
        this: *mut Self,
        result: TNode_BigInt,
        x: TNode_BigInt,
        y: TNode_BigInt,
    ) {
        let mutable_big_int_bitwise_or_pos_pos_and_canonicalize = CodeAssembler::ExternalConstant(
            &raw mut (*this).base.base_CodeAssembler,
            ExternalReference::mutable_big_int_bitwise_or_pp_and_canonicalize_function(),
        );
        CodeAssembler::CallCFunction_088e(
            &raw mut (*this).base.base_CodeAssembler,
            mutable_big_int_bitwise_or_pos_pos_and_canonicalize.to_Node_ptr(),
            optional_MachineType::new_MachineType_0(MachineType::AnyTagged()),
            make_pair_MachineType_TNode_BigInt_ref(MachineType::AnyTagged(), result),
            make_pair_MachineType_TNode_BigInt_ref(MachineType::AnyTagged(), x),
            make_pair_MachineType_TNode_BigInt_ref(MachineType::AnyTagged(), y),
        );
    }

    #[inline]
    pub unsafe fn CppBitwiseOrNegNegAndCanonicalize(
        this: *mut Self,
        result: TNode_BigInt,
        x: TNode_BigInt,
        y: TNode_BigInt,
    ) {
        let mutable_big_int_bitwise_or_neg_neg_and_canonicalize = CodeAssembler::ExternalConstant(
            &raw mut (*this).base.base_CodeAssembler,
            ExternalReference::mutable_big_int_bitwise_or_nn_and_canonicalize_function(),
        );
        CodeAssembler::CallCFunction_088e(
            &raw mut (*this).base.base_CodeAssembler,
            mutable_big_int_bitwise_or_neg_neg_and_canonicalize.to_Node_ptr(),
            optional_MachineType::new_MachineType_0(MachineType::AnyTagged()),
            make_pair_MachineType_TNode_BigInt_ref(MachineType::AnyTagged(), result),
            make_pair_MachineType_TNode_BigInt_ref(MachineType::AnyTagged(), x),
            make_pair_MachineType_TNode_BigInt_ref(MachineType::AnyTagged(), y),
        );
    }

    #[inline]
    pub unsafe fn CppBitwiseOrPosNegAndCanonicalize(
        this: *mut Self,
        result: TNode_BigInt,
        x: TNode_BigInt,
        y: TNode_BigInt,
    ) {
        let mutable_big_int_bitwise_or_pos_neg_and_canonicalize = CodeAssembler::ExternalConstant(
            &raw mut (*this).base.base_CodeAssembler,
            ExternalReference::mutable_big_int_bitwise_or_pn_and_canonicalize_function(),
        );
        CodeAssembler::CallCFunction_088e(
            &raw mut (*this).base.base_CodeAssembler,
            mutable_big_int_bitwise_or_pos_neg_and_canonicalize.to_Node_ptr(),
            optional_MachineType::new_MachineType_0(MachineType::AnyTagged()),
            make_pair_MachineType_TNode_BigInt_ref(MachineType::AnyTagged(), result),
            make_pair_MachineType_TNode_BigInt_ref(MachineType::AnyTagged(), x),
            make_pair_MachineType_TNode_BigInt_ref(MachineType::AnyTagged(), y),
        );
    }

    #[inline]
    pub unsafe fn CppBitwiseXorPosPosAndCanonicalize(
        this: *mut Self,
        result: TNode_BigInt,
        x: TNode_BigInt,
        y: TNode_BigInt,
    ) {
        let mutable_big_int_bitwise_xor_pos_pos_and_canonicalize = CodeAssembler::ExternalConstant(
            &raw mut (*this).base.base_CodeAssembler,
            ExternalReference::mutable_big_int_bitwise_xor_pp_and_canonicalize_function(),
        );
        CodeAssembler::CallCFunction_088e(
            &raw mut (*this).base.base_CodeAssembler,
            mutable_big_int_bitwise_xor_pos_pos_and_canonicalize.to_Node_ptr(),
            optional_MachineType::new_MachineType_0(MachineType::AnyTagged()),
            make_pair_MachineType_TNode_BigInt_ref(MachineType::AnyTagged(), result),
            make_pair_MachineType_TNode_BigInt_ref(MachineType::AnyTagged(), x),
            make_pair_MachineType_TNode_BigInt_ref(MachineType::AnyTagged(), y),
        );
    }

    #[inline]
    pub unsafe fn CppBitwiseXorNegNegAndCanonicalize(
        this: *mut Self,
        result: TNode_BigInt,
        x: TNode_BigInt,
        y: TNode_BigInt,
    ) {
        let mutable_big_int_bitwise_xor_neg_neg_and_canonicalize = CodeAssembler::ExternalConstant(
            &raw mut (*this).base.base_CodeAssembler,
            ExternalReference::mutable_big_int_bitwise_xor_nn_and_canonicalize_function(),
        );
        CodeAssembler::CallCFunction_088e(
            &raw mut (*this).base.base_CodeAssembler,
            mutable_big_int_bitwise_xor_neg_neg_and_canonicalize.to_Node_ptr(),
            optional_MachineType::new_MachineType_0(MachineType::AnyTagged()),
            make_pair_MachineType_TNode_BigInt_ref(MachineType::AnyTagged(), result),
            make_pair_MachineType_TNode_BigInt_ref(MachineType::AnyTagged(), x),
            make_pair_MachineType_TNode_BigInt_ref(MachineType::AnyTagged(), y),
        );
    }

    #[inline]
    pub unsafe fn CppBitwiseXorPosNegAndCanonicalize(
        this: *mut Self,
        result: TNode_BigInt,
        x: TNode_BigInt,
        y: TNode_BigInt,
    ) {
        let mutable_big_int_bitwise_xor_pos_neg_and_canonicalize = CodeAssembler::ExternalConstant(
            &raw mut (*this).base.base_CodeAssembler,
            ExternalReference::mutable_big_int_bitwise_xor_pn_and_canonicalize_function(),
        );
        CodeAssembler::CallCFunction_088e(
            &raw mut (*this).base.base_CodeAssembler,
            mutable_big_int_bitwise_xor_pos_neg_and_canonicalize.to_Node_ptr(),
            optional_MachineType::new_MachineType_0(MachineType::AnyTagged()),
            make_pair_MachineType_TNode_BigInt_ref(MachineType::AnyTagged(), result),
            make_pair_MachineType_TNode_BigInt_ref(MachineType::AnyTagged(), x),
            make_pair_MachineType_TNode_BigInt_ref(MachineType::AnyTagged(), y),
        );
    }

    #[inline]
    pub unsafe fn CppLeftShiftAndCanonicalize(
        this: *mut Self,
        result: TNode_BigInt,
        x: TNode_BigInt,
        shift: TNode_IntPtrT,
    ) {
        let mutable_big_int_left_shift_and_canonicalize = CodeAssembler::ExternalConstant(
            &raw mut (*this).base.base_CodeAssembler,
            ExternalReference::mutable_big_int_left_shift_and_canonicalize_function(),
        );
        CodeAssembler::CallCFunction_ad4f(
            &raw mut (*this).base.base_CodeAssembler,
            mutable_big_int_left_shift_and_canonicalize.to_Node_ptr(),
            optional_MachineType::new_MachineType_0(MachineType::AnyTagged()),
            make_pair_MachineType_TNode_BigInt_ref(MachineType::AnyTagged(), result),
            make_pair_MachineType_TNode_BigInt_ref(MachineType::AnyTagged(), x),
            __Cr_make_pair_MachineType_TNode_IntPtrT_ref_MachineType_ref_TNode_IntPtrT_ref_525_37519(
                MachineType::IntPtr(),
                shift,
            ),
        );
    }

    #[inline]
    pub unsafe fn CppRightShiftResultLength(
        this: *mut Self,
        x: TNode_BigInt,
        x_sign: TNode_Uint32T,
        shift: TNode_IntPtrT,
    ) -> TNode_Uint32T {
        let big_int_right_shift_result_length = CodeAssembler::ExternalConstant(
            &raw mut (*this).base.base_CodeAssembler,
            ExternalReference::big_int_right_shift_result_length_function(),
        );
        CodeAssembler::UncheckedCast_Uint32T(
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssembler::CallCFunction_2b3e(
                &raw mut (*this).base.base_CodeAssembler,
                big_int_right_shift_result_length.to_Node_ptr(),
                optional_MachineType::new_MachineType_0(MachineType::Uint32()),
                make_pair_MachineType_TNode_BigInt_ref(MachineType::AnyTagged(), x),
                make_pair_MachineType_TNode_Uint32T_ref(MachineType::Uint32(), x_sign),
                __Cr_make_pair_MachineType_TNode_IntPtrT_ref_MachineType_ref_TNode_IntPtrT_ref_525_37519(
                    MachineType::IntPtr(),
                    shift,
                ),
            ),
        )
    }

    #[inline]
    pub unsafe fn CppRightShiftAndCanonicalize(
        this: *mut Self,
        result: TNode_BigInt,
        x: TNode_BigInt,
        shift: TNode_IntPtrT,
        must_round_down: TNode_Uint32T,
    ) {
        let mutable_big_int_right_shift_and_canonicalize = CodeAssembler::ExternalConstant(
            &raw mut (*this).base.base_CodeAssembler,
            ExternalReference::mutable_big_int_right_shift_and_canonicalize_function(),
        );
        CodeAssembler::CallCFunction_cedf(
            &raw mut (*this).base.base_CodeAssembler,
            mutable_big_int_right_shift_and_canonicalize.to_Node_ptr(),
            optional_MachineType::new_MachineType_0(MachineType::AnyTagged()),
            make_pair_MachineType_TNode_BigInt_ref(MachineType::AnyTagged(), result),
            make_pair_MachineType_TNode_BigInt_ref(MachineType::AnyTagged(), x),
            __Cr_make_pair_MachineType_TNode_IntPtrT_ref_MachineType_ref_TNode_IntPtrT_ref_525_37519(
                MachineType::IntPtr(),
                shift,
            ),
            make_pair_MachineType_TNode_Uint32T_ref(MachineType::Uint32(), must_round_down),
        );
    }
}
