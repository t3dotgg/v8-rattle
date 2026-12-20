// Copyright 2017 the V8 project authors. All rights reserved.
// Copyright 2019 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/builtins/builtins-bigint-gen.cc, src/builtins/builtins-bigint-gen.h

use crate::builtin_definitions::builtin;
use crate::include::v8_source_location::SourceLocation;
use crate::lib::__optional::optional::__Cr_optional_15d95;
use crate::lib::__utility::pair::__Cr_make_pair_T_T_525_9be21;
use crate::lib::source_location::source_location;
use crate::src::base::bit_field::{BitField_bool_0_1, base_kMask_65ab0, base_kShift_185f4, base_kShift_20d63};
use crate::src::builtins::builtins::Generate;
use crate::src::builtins::copies::lib::source_location::{
    __Cr_source_location___impl_value_3aeca, __Cr_source_location___impl_value_829a4,
    __Cr_source_location___impl_value_8dbce, __Cr_source_location___impl_value_91082,
};
use crate::src::codegen::code_stub_assembler::CodeStubAssembler;
use crate::src::codegen::external_reference::ExternalReference;
use crate::src::codegen::interface_descriptors::{
    BigIntToI32PairDescriptor, BigIntToI32PairDescriptor_ParameterIndices, BigIntToI64Descriptor,
    BigIntToI64Descriptor_ParameterIndices, I32PairToBigIntDescriptor, I32PairToBigIntDescriptor_ParameterIndices,
    I64ToBigIntDescriptor, I64ToBigIntDescriptor_ParameterIndices,
};
use crate::src::codegen::machine_type::MachineType;
use crate::src::codegen::tnode::{
    Int32T, IntPtrT, PhiMachineRepresentationOf_UintPtrT, TNode, Uint32T, UintPtrT, Word32T, WordT,
};
use crate::src::compiler::code_assembler::{CodeAssembler, CodeAssemblerState, TypedCodeAssemblerVariable};
use crate::src::objects::bigint::BigInt;
use crate::src::objects::contexts::Context;
use crate::src::objects::objects::Object;

/// https://tc39.es/proposal-bigint/#sec-to-big-int64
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
        // https://tc39.es/proposal-bigint/#sec-to-big-int64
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
        rt::local!(var_low, TypedCodeAssemblerVariable<UintPtrT>);
        TypedCodeAssemblerVariable::<UintPtrT>::ctor::<{ PhiMachineRepresentationOf_UintPtrT }>(
            var_low,
            &raw mut (*this).base.base_CodeAssembler,
        );
        let _var_low = rt::guard(var_low);
        rt::local!(var_high, TypedCodeAssemblerVariable<UintPtrT>);
        TypedCodeAssemblerVariable::<UintPtrT>::ctor::<{ PhiMachineRepresentationOf_UintPtrT }>(
            var_high,
            &raw mut (*this).base.base_CodeAssembler,
        );
        let _var_high = rt::guard(var_high);
        CodeStubAssembler::BigIntToRawBytes_TypedCodeAssemblerVariable_UintPtrT_ptr(
            this as *mut CodeStubAssembler,
            n,
            var_low,
            var_high,
        );
        CodeAssembler::Return(
            &raw mut (*this).base.base_CodeAssembler,
            TNode::<WordT>::new_T::<UintPtrT>(TypedCodeAssemblerVariable::<UintPtrT>::value(var_low)),
        );
    }

    #[inline]
    pub unsafe fn Parameter_Context(
        this: *mut Self,
        index: BigIntToI64Descriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Context> {
        // https://tc39.es/proposal-bigint/#sec-to-big-int64
        CodeAssembler::Parameter_Context(&raw mut (*this).base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_Object(
        this: *mut Self,
        index: BigIntToI64Descriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Object> {
        // https://tc39.es/proposal-bigint/#sec-to-big-int64
        CodeAssembler::Parameter_Object(&raw mut (*this).base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CodeStubAssembler::dtor(this as *mut CodeStubAssembler); }
}

impl Generate {
    pub unsafe fn BigIntToI64(state: *mut CodeAssemblerState) {
        // https://tc39.es/proposal-bigint/#sec-to-big-int64
        rt::local!(assembler, BigIntToI64Assembler);
        BigIntToI64Assembler::ctor(assembler, state);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"BigIntToI64".as_ptr(),
            c"../../src/builtins/builtins-bigint-gen.cc".as_ptr(),
            18,
        );
        CodeStubAssembler::EmitBuiltinProlog(assembler as *mut CodeStubAssembler, builtin::BigIntToI64);
        BigIntToI64Assembler::GenerateBigIntToI64Impl(assembler);
    }
}

/// https://tc39.es/proposal-bigint/#sec-to-big-int64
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
        // https://tc39.es/proposal-bigint/#sec-to-big-int64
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
        rt::local!(var_low, TypedCodeAssemblerVariable<UintPtrT>);
        TypedCodeAssemblerVariable::<UintPtrT>::ctor::<{ PhiMachineRepresentationOf_UintPtrT }>(
            var_low,
            &raw mut (*this).base.base_CodeAssembler,
        );
        let _var_low = rt::guard(var_low);
        rt::local!(var_high, TypedCodeAssemblerVariable<UintPtrT>);
        TypedCodeAssemblerVariable::<UintPtrT>::ctor::<{ PhiMachineRepresentationOf_UintPtrT }>(
            var_high,
            &raw mut (*this).base.base_CodeAssembler,
        );
        let _var_high = rt::guard(var_high);
        CodeStubAssembler::BigIntToRawBytes_TypedCodeAssemblerVariable_UintPtrT_ptr(
            this as *mut CodeStubAssembler,
            bigint,
            var_low,
            var_high,
        );
        CodeAssembler::Return_TNode_WordT(
            &raw mut (*this).base.base_CodeAssembler,
            TNode::<WordT>::new_T::<UintPtrT>(TypedCodeAssemblerVariable::<UintPtrT>::value(var_low)),
            TNode::<WordT>::new_T::<UintPtrT>(TypedCodeAssemblerVariable::<UintPtrT>::value(var_high)),
        );
    }

    #[inline]
    pub unsafe fn Parameter_Context(
        this: *mut Self,
        index: BigIntToI32PairDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Context> {
        // https://tc39.es/proposal-bigint/#sec-to-big-int64
        CodeAssembler::Parameter_Context(&raw mut (*this).base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_Object(
        this: *mut Self,
        index: BigIntToI32PairDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Object> {
        // https://tc39.es/proposal-bigint/#sec-to-big-int64
        CodeAssembler::Parameter_Object(&raw mut (*this).base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CodeStubAssembler::dtor(this as *mut CodeStubAssembler); }
}

impl Generate {
    pub unsafe fn BigIntToI32Pair(state: *mut CodeAssemblerState) {
        // https://tc39.es/proposal-bigint/#sec-to-big-int64
        rt::local!(assembler, BigIntToI32PairAssembler);
        BigIntToI32PairAssembler::ctor(assembler, state);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"BigIntToI32Pair".as_ptr(),
            c"../../src/builtins/builtins-bigint-gen.cc".as_ptr(),
            36,
        );
        CodeStubAssembler::EmitBuiltinProlog(assembler as *mut CodeStubAssembler, builtin::BigIntToI32Pair);
        BigIntToI32PairAssembler::GenerateBigIntToI32PairImpl(assembler);
    }

    /// https://tc39.es/proposal-bigint/#sec-bigint-constructor-number-value
    pub unsafe fn I64ToBigInt(state: *mut CodeAssemblerState) {
        // https://tc39.es/proposal-bigint/#sec-bigint-constructor-number-value
        rt::local!(assembler, I64ToBigIntAssembler);
        I64ToBigIntAssembler::ctor(assembler, state);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"I64ToBigInt".as_ptr(),
            c"../../src/builtins/builtins-bigint-gen.cc".as_ptr(),
            54,
        );
        CodeStubAssembler::EmitBuiltinProlog(assembler as *mut CodeStubAssembler, builtin::I64ToBigInt);
        I64ToBigIntAssembler::GenerateI64ToBigIntImpl(assembler);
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
            TNode::<Object>::new_T::<BigInt>(CodeStubAssembler::BigIntFromInt64(
                this as *mut CodeStubAssembler,
                argument,
            )),
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::ctor(this as *mut CodeStubAssembler, state);
        // https://tc39.es/proposal-bigint/#sec-bigint-constructor-number-value
    }

    #[inline]
    pub unsafe fn UncheckedParameter_IntPtrT(
        this: *mut Self,
        index: I64ToBigIntDescriptor_ParameterIndices,
    ) -> TNode<IntPtrT> {
        // https://tc39.es/proposal-bigint/#sec-bigint-constructor-number-value
        CodeAssembler::UncheckedParameter::<IntPtrT>(&raw mut (*this).base.base_CodeAssembler, index)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CodeStubAssembler::dtor(this as *mut CodeStubAssembler); }
}

impl Generate {
    /// https://tc39.es/proposal-bigint/#sec-bigint-constructor-number-value
    pub unsafe fn I32PairToBigInt(state: *mut CodeAssemblerState) {
        // https://tc39.es/proposal-bigint/#sec-bigint-constructor-number-value
        rt::local!(assembler, I32PairToBigIntAssembler);
        I32PairToBigIntAssembler::ctor(assembler, state);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"I32PairToBigInt".as_ptr(),
            c"../../src/builtins/builtins-bigint-gen.cc".as_ptr(),
            66,
        );
        CodeStubAssembler::EmitBuiltinProlog(assembler as *mut CodeStubAssembler, builtin::I32PairToBigInt);
        I32PairToBigIntAssembler::GenerateI32PairToBigIntImpl(assembler);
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
            TNode::<Object>::new_T::<BigInt>(CodeStubAssembler::BigIntFromInt32Pair(
                this as *mut CodeStubAssembler,
                low,
                high,
            )),
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::ctor(this as *mut CodeStubAssembler, state);
        // https://tc39.es/proposal-bigint/#sec-bigint-constructor-number-value
    }

    #[inline]
    pub unsafe fn UncheckedParameter_IntPtrT(
        this: *mut Self,
        index: I32PairToBigIntDescriptor_ParameterIndices,
    ) -> TNode<IntPtrT> {
        // https://tc39.es/proposal-bigint/#sec-bigint-constructor-number-value
        CodeAssembler::UncheckedParameter::<IntPtrT>(&raw mut (*this).base.base_CodeAssembler, index)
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
    pub unsafe fn ReadBigIntLength(this: *mut Self, value: TNode<BigInt>) -> TNode<IntPtrT> {
        let bitfield = CodeStubAssembler::LoadBigIntBitfield(this as *mut CodeStubAssembler, value);
        CodeAssembler::ChangeInt32ToIntPtr(
            &raw mut (*this).base.base_CodeAssembler,
            TNode::<Word32T>::new_T::<Int32T>(CodeAssembler::Signed_TNode_Word32T(
                &raw mut (*this).base.base_CodeAssembler,
                TNode::<Word32T>::new_T::<Uint32T>(CodeStubAssembler::DecodeWord32::<
                    { base_kShift_20d63 },
                    { base_kMask_65ab0 },
                >(this as *mut CodeStubAssembler, bitfield)),
            )),
        )
    }

    #[inline]
    pub unsafe fn ReadBigIntSign(this: *mut Self, value: TNode<BigInt>) -> TNode<Uint32T> {
        let bitfield = CodeStubAssembler::LoadBigIntBitfield(this as *mut CodeStubAssembler, value);
        CodeStubAssembler::DecodeWord32::<{ base_kShift_185f4 }, { BitField_bool_0_1::base_kMask_7f9bd }>(
            this as *mut CodeStubAssembler,
            bitfield,
        )
    }

    #[inline]
    pub unsafe fn WriteBigIntSignAndLength(
        this: *mut Self,
        bigint: TNode<BigInt>,
        sign: TNode<Uint32T>,
        length: TNode<IntPtrT>,
    ) {
        let bitfield = CodeAssembler::Unsigned_TNode_Word32T(
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssembler::Word32Or_TNode_Word32T(
                &raw mut (*this).base.base_CodeAssembler,
                TNode::<Word32T>::new_T::<Int32T>(CodeAssembler::Word32Shl_TNode_Int32T(
                    &raw mut (*this).base.base_CodeAssembler,
                    CodeStubAssembler::TruncateIntPtrToInt32(this as *mut CodeStubAssembler, length),
                    CodeAssembler::Int32Constant(&raw mut (*this).base.base_CodeAssembler, base_kShift_20d63),
                )),
                CodeAssembler::Word32And_TNode_Word32T(
                    &raw mut (*this).base.base_CodeAssembler,
                    TNode::<Word32T>::new_T::<Uint32T>(sign),
                    TNode::<Word32T>::new_T::<Int32T>(CodeAssembler::Int32Constant(
                        &raw mut (*this).base.base_CodeAssembler,
                        BitField_bool_0_1::base_kMask_7f9bd as i32,
                    )),
                ),
            ),
        );
        CodeStubAssembler::StoreBigIntBitfield(
            this as *mut CodeStubAssembler,
            bigint,
            TNode::<Word32T>::new_T::<Uint32T>(bitfield),
        );
    }

    #[inline]
    pub unsafe fn CppAbsoluteAddAndCanonicalize(
        this: *mut Self,
        result: TNode<BigInt>,
        x: TNode<BigInt>,
        y: TNode<BigInt>,
    ) {
        let mutable_big_int_absolute_add_and_canonicalize = CodeAssembler::ExternalConstant(
            &raw mut (*this).base.base_CodeAssembler,
            ExternalReference::mutable_big_int_absolute_add_and_canonicalize_function(),
        );
        CodeAssembler::CallCFunction_Node_ptr_optional_MachineType_T_T_T_1647::<BigInt, BigInt, BigInt>(
            &raw mut (*this).base.base_CodeAssembler,
            mutable_big_int_absolute_add_and_canonicalize.to_Node_ptr(),
            __Cr_optional_15d95::<MachineType>::__Cr_new_T_389_124fd(MachineType::AnyTagged()),
            __Cr_make_pair_T_T_525_9be21::<MachineType, TNode<BigInt>>(MachineType::AnyTagged(), result),
            __Cr_make_pair_T_T_525_9be21::<MachineType, TNode<BigInt>>(MachineType::AnyTagged(), x),
            __Cr_make_pair_T_T_525_9be21::<MachineType, TNode<BigInt>>(MachineType::AnyTagged(), y),
        );
    }

    #[inline]
    pub unsafe fn CppAbsoluteSubAndCanonicalize(
        this: *mut Self,
        result: TNode<BigInt>,
        x: TNode<BigInt>,
        y: TNode<BigInt>,
    ) {
        let mutable_big_int_absolute_sub_and_canonicalize = CodeAssembler::ExternalConstant(
            &raw mut (*this).base.base_CodeAssembler,
            ExternalReference::mutable_big_int_absolute_sub_and_canonicalize_function(),
        );
        CodeAssembler::CallCFunction_Node_ptr_optional_MachineType_T_T_T_1647::<BigInt, BigInt, BigInt>(
            &raw mut (*this).base.base_CodeAssembler,
            mutable_big_int_absolute_sub_and_canonicalize.to_Node_ptr(),
            __Cr_optional_15d95::<MachineType>::__Cr_new_T_389_124fd(MachineType::AnyTagged()),
            __Cr_make_pair_T_T_525_9be21::<MachineType, TNode<BigInt>>(MachineType::AnyTagged(), result),
            __Cr_make_pair_T_T_525_9be21::<MachineType, TNode<BigInt>>(MachineType::AnyTagged(), x),
            __Cr_make_pair_T_T_525_9be21::<MachineType, TNode<BigInt>>(MachineType::AnyTagged(), y),
        );
    }

    #[inline]
    pub unsafe fn CppAbsoluteMulAndCanonicalize(
        this: *mut Self,
        result: TNode<BigInt>,
        x: TNode<BigInt>,
        y: TNode<BigInt>,
    ) -> TNode<Int32T> {
        let fn_ = CodeAssembler::ExternalConstant(
            &raw mut (*this).base.base_CodeAssembler,
            ExternalReference::mutable_big_int_absolute_mul_and_canonicalize_function(),
        );
        let isolate_ptr = CodeAssembler::ExternalConstant(
            &raw mut (*this).base.base_CodeAssembler,
            ExternalReference::isolate_address(),
        );
        CodeAssembler::UncheckedCast_Node_ptr::<Int32T>(
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssembler::CallCFunction_Node_ptr_optional_MachineType_T_T_T_T_1647::<
                BigInt,
                BigInt,
                BigInt,
                ExternalReference,
            >(
                &raw mut (*this).base.base_CodeAssembler,
                fn_.to_Node_ptr(),
                __Cr_optional_15d95::<MachineType>::__Cr_new_T_389_124fd(MachineType::Int32()),
                __Cr_make_pair_T_T_525_9be21::<MachineType, TNode<BigInt>>(MachineType::AnyTagged(), result),
                __Cr_make_pair_T_T_525_9be21::<MachineType, TNode<BigInt>>(MachineType::AnyTagged(), x),
                __Cr_make_pair_T_T_525_9be21::<MachineType, TNode<BigInt>>(MachineType::AnyTagged(), y),
                __Cr_make_pair_T_T_525_9be21::<MachineType, TNode<ExternalReference>>(
                    MachineType::Pointer(),
                    isolate_ptr,
                ),
            ),
        )
    }

    #[inline]
    pub unsafe fn CppAbsoluteDivAndCanonicalize(
        this: *mut Self,
        result: TNode<BigInt>,
        x: TNode<BigInt>,
        y: TNode<BigInt>,
    ) -> TNode<Int32T> {
        let fn_ = CodeAssembler::ExternalConstant(
            &raw mut (*this).base.base_CodeAssembler,
            ExternalReference::mutable_big_int_absolute_div_and_canonicalize_function(),
        );
        let isolate_ptr = CodeAssembler::ExternalConstant(
            &raw mut (*this).base.base_CodeAssembler,
            ExternalReference::isolate_address(),
        );
        CodeAssembler::UncheckedCast_Node_ptr::<Int32T>(
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssembler::CallCFunction_Node_ptr_optional_MachineType_T_T_T_T_1647::<
                BigInt,
                BigInt,
                BigInt,
                ExternalReference,
            >(
                &raw mut (*this).base.base_CodeAssembler,
                fn_.to_Node_ptr(),
                __Cr_optional_15d95::<MachineType>::__Cr_new_T_389_124fd(MachineType::Int32()),
                __Cr_make_pair_T_T_525_9be21::<MachineType, TNode<BigInt>>(MachineType::AnyTagged(), result),
                __Cr_make_pair_T_T_525_9be21::<MachineType, TNode<BigInt>>(MachineType::AnyTagged(), x),
                __Cr_make_pair_T_T_525_9be21::<MachineType, TNode<BigInt>>(MachineType::AnyTagged(), y),
                __Cr_make_pair_T_T_525_9be21::<MachineType, TNode<ExternalReference>>(
                    MachineType::Pointer(),
                    isolate_ptr,
                ),
            ),
        )
    }

    #[inline]
    pub unsafe fn CppAbsoluteModAndCanonicalize(
        this: *mut Self,
        result: TNode<BigInt>,
        x: TNode<BigInt>,
        y: TNode<BigInt>,
    ) -> TNode<Int32T> {
        let fn_ = CodeAssembler::ExternalConstant(
            &raw mut (*this).base.base_CodeAssembler,
            ExternalReference::mutable_big_int_absolute_mod_and_canonicalize_function(),
        );
        let isolate_ptr = CodeAssembler::ExternalConstant(
            &raw mut (*this).base.base_CodeAssembler,
            ExternalReference::isolate_address(),
        );
        CodeAssembler::UncheckedCast_Node_ptr::<Int32T>(
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssembler::CallCFunction_Node_ptr_optional_MachineType_T_T_T_T_1647::<
                BigInt,
                BigInt,
                BigInt,
                ExternalReference,
            >(
                &raw mut (*this).base.base_CodeAssembler,
                fn_.to_Node_ptr(),
                __Cr_optional_15d95::<MachineType>::__Cr_new_T_389_124fd(MachineType::Int32()),
                __Cr_make_pair_T_T_525_9be21::<MachineType, TNode<BigInt>>(MachineType::AnyTagged(), result),
                __Cr_make_pair_T_T_525_9be21::<MachineType, TNode<BigInt>>(MachineType::AnyTagged(), x),
                __Cr_make_pair_T_T_525_9be21::<MachineType, TNode<BigInt>>(MachineType::AnyTagged(), y),
                __Cr_make_pair_T_T_525_9be21::<MachineType, TNode<ExternalReference>>(
                    MachineType::Pointer(),
                    isolate_ptr,
                ),
            ),
        )
    }

    #[inline]
    pub unsafe fn CppBitwiseAndPosPosAndCanonicalize(
        this: *mut Self,
        result: TNode<BigInt>,
        x: TNode<BigInt>,
        y: TNode<BigInt>,
    ) {
        let mutable_big_int_bitwise_and_pos_pos_and_canonicalize = CodeAssembler::ExternalConstant(
            &raw mut (*this).base.base_CodeAssembler,
            ExternalReference::mutable_big_int_bitwise_and_pp_and_canonicalize_function(),
        );
        CodeAssembler::CallCFunction_Node_ptr_optional_MachineType_T_T_T_1647::<BigInt, BigInt, BigInt>(
            &raw mut (*this).base.base_CodeAssembler,
            mutable_big_int_bitwise_and_pos_pos_and_canonicalize.to_Node_ptr(),
            __Cr_optional_15d95::<MachineType>::__Cr_new_T_389_124fd(MachineType::AnyTagged()),
            __Cr_make_pair_T_T_525_9be21::<MachineType, TNode<BigInt>>(MachineType::AnyTagged(), result),
            __Cr_make_pair_T_T_525_9be21::<MachineType, TNode<BigInt>>(MachineType::AnyTagged(), x),
            __Cr_make_pair_T_T_525_9be21::<MachineType, TNode<BigInt>>(MachineType::AnyTagged(), y),
        );
    }

    #[inline]
    pub unsafe fn CppBitwiseAndNegNegAndCanonicalize(
        this: *mut Self,
        result: TNode<BigInt>,
        x: TNode<BigInt>,
        y: TNode<BigInt>,
    ) {
        let mutable_big_int_bitwise_and_neg_neg_and_canonicalize = CodeAssembler::ExternalConstant(
            &raw mut (*this).base.base_CodeAssembler,
            ExternalReference::mutable_big_int_bitwise_and_nn_and_canonicalize_function(),
        );
        CodeAssembler::CallCFunction_Node_ptr_optional_MachineType_T_T_T_1647::<BigInt, BigInt, BigInt>(
            &raw mut (*this).base.base_CodeAssembler,
            mutable_big_int_bitwise_and_neg_neg_and_canonicalize.to_Node_ptr(),
            __Cr_optional_15d95::<MachineType>::__Cr_new_T_389_124fd(MachineType::AnyTagged()),
            __Cr_make_pair_T_T_525_9be21::<MachineType, TNode<BigInt>>(MachineType::AnyTagged(), result),
            __Cr_make_pair_T_T_525_9be21::<MachineType, TNode<BigInt>>(MachineType::AnyTagged(), x),
            __Cr_make_pair_T_T_525_9be21::<MachineType, TNode<BigInt>>(MachineType::AnyTagged(), y),
        );
    }

    #[inline]
    pub unsafe fn CppBitwiseAndPosNegAndCanonicalize(
        this: *mut Self,
        result: TNode<BigInt>,
        x: TNode<BigInt>,
        y: TNode<BigInt>,
    ) {
        let mutable_big_int_bitwise_and_pos_neg_and_canonicalize = CodeAssembler::ExternalConstant(
            &raw mut (*this).base.base_CodeAssembler,
            ExternalReference::mutable_big_int_bitwise_and_pn_and_canonicalize_function(),
        );
        CodeAssembler::CallCFunction_Node_ptr_optional_MachineType_T_T_T_1647::<BigInt, BigInt, BigInt>(
            &raw mut (*this).base.base_CodeAssembler,
            mutable_big_int_bitwise_and_pos_neg_and_canonicalize.to_Node_ptr(),
            __Cr_optional_15d95::<MachineType>::__Cr_new_T_389_124fd(MachineType::AnyTagged()),
            __Cr_make_pair_T_T_525_9be21::<MachineType, TNode<BigInt>>(MachineType::AnyTagged(), result),
            __Cr_make_pair_T_T_525_9be21::<MachineType, TNode<BigInt>>(MachineType::AnyTagged(), x),
            __Cr_make_pair_T_T_525_9be21::<MachineType, TNode<BigInt>>(MachineType::AnyTagged(), y),
        );
    }

    #[inline]
    pub unsafe fn CppBitwiseOrPosPosAndCanonicalize(
        this: *mut Self,
        result: TNode<BigInt>,
        x: TNode<BigInt>,
        y: TNode<BigInt>,
    ) {
        let mutable_big_int_bitwise_or_pos_pos_and_canonicalize = CodeAssembler::ExternalConstant(
            &raw mut (*this).base.base_CodeAssembler,
            ExternalReference::mutable_big_int_bitwise_or_pp_and_canonicalize_function(),
        );
        CodeAssembler::CallCFunction_Node_ptr_optional_MachineType_T_T_T_1647::<BigInt, BigInt, BigInt>(
            &raw mut (*this).base.base_CodeAssembler,
            mutable_big_int_bitwise_or_pos_pos_and_canonicalize.to_Node_ptr(),
            __Cr_optional_15d95::<MachineType>::__Cr_new_T_389_124fd(MachineType::AnyTagged()),
            __Cr_make_pair_T_T_525_9be21::<MachineType, TNode<BigInt>>(MachineType::AnyTagged(), result),
            __Cr_make_pair_T_T_525_9be21::<MachineType, TNode<BigInt>>(MachineType::AnyTagged(), x),
            __Cr_make_pair_T_T_525_9be21::<MachineType, TNode<BigInt>>(MachineType::AnyTagged(), y),
        );
    }

    #[inline]
    pub unsafe fn CppBitwiseOrNegNegAndCanonicalize(
        this: *mut Self,
        result: TNode<BigInt>,
        x: TNode<BigInt>,
        y: TNode<BigInt>,
    ) {
        let mutable_big_int_bitwise_or_neg_neg_and_canonicalize = CodeAssembler::ExternalConstant(
            &raw mut (*this).base.base_CodeAssembler,
            ExternalReference::mutable_big_int_bitwise_or_nn_and_canonicalize_function(),
        );
        CodeAssembler::CallCFunction_Node_ptr_optional_MachineType_T_T_T_1647::<BigInt, BigInt, BigInt>(
            &raw mut (*this).base.base_CodeAssembler,
            mutable_big_int_bitwise_or_neg_neg_and_canonicalize.to_Node_ptr(),
            __Cr_optional_15d95::<MachineType>::__Cr_new_T_389_124fd(MachineType::AnyTagged()),
            __Cr_make_pair_T_T_525_9be21::<MachineType, TNode<BigInt>>(MachineType::AnyTagged(), result),
            __Cr_make_pair_T_T_525_9be21::<MachineType, TNode<BigInt>>(MachineType::AnyTagged(), x),
            __Cr_make_pair_T_T_525_9be21::<MachineType, TNode<BigInt>>(MachineType::AnyTagged(), y),
        );
    }

    #[inline]
    pub unsafe fn CppBitwiseOrPosNegAndCanonicalize(
        this: *mut Self,
        result: TNode<BigInt>,
        x: TNode<BigInt>,
        y: TNode<BigInt>,
    ) {
        let mutable_big_int_bitwise_or_pos_neg_and_canonicalize = CodeAssembler::ExternalConstant(
            &raw mut (*this).base.base_CodeAssembler,
            ExternalReference::mutable_big_int_bitwise_or_pn_and_canonicalize_function(),
        );
        CodeAssembler::CallCFunction_Node_ptr_optional_MachineType_T_T_T_1647::<BigInt, BigInt, BigInt>(
            &raw mut (*this).base.base_CodeAssembler,
            mutable_big_int_bitwise_or_pos_neg_and_canonicalize.to_Node_ptr(),
            __Cr_optional_15d95::<MachineType>::__Cr_new_T_389_124fd(MachineType::AnyTagged()),
            __Cr_make_pair_T_T_525_9be21::<MachineType, TNode<BigInt>>(MachineType::AnyTagged(), result),
            __Cr_make_pair_T_T_525_9be21::<MachineType, TNode<BigInt>>(MachineType::AnyTagged(), x),
            __Cr_make_pair_T_T_525_9be21::<MachineType, TNode<BigInt>>(MachineType::AnyTagged(), y),
        );
    }

    #[inline]
    pub unsafe fn CppBitwiseXorPosPosAndCanonicalize(
        this: *mut Self,
        result: TNode<BigInt>,
        x: TNode<BigInt>,
        y: TNode<BigInt>,
    ) {
        let mutable_big_int_bitwise_xor_pos_pos_and_canonicalize = CodeAssembler::ExternalConstant(
            &raw mut (*this).base.base_CodeAssembler,
            ExternalReference::mutable_big_int_bitwise_xor_pp_and_canonicalize_function(),
        );
        CodeAssembler::CallCFunction_Node_ptr_optional_MachineType_T_T_T_1647::<BigInt, BigInt, BigInt>(
            &raw mut (*this).base.base_CodeAssembler,
            mutable_big_int_bitwise_xor_pos_pos_and_canonicalize.to_Node_ptr(),
            __Cr_optional_15d95::<MachineType>::__Cr_new_T_389_124fd(MachineType::AnyTagged()),
            __Cr_make_pair_T_T_525_9be21::<MachineType, TNode<BigInt>>(MachineType::AnyTagged(), result),
            __Cr_make_pair_T_T_525_9be21::<MachineType, TNode<BigInt>>(MachineType::AnyTagged(), x),
            __Cr_make_pair_T_T_525_9be21::<MachineType, TNode<BigInt>>(MachineType::AnyTagged(), y),
        );
    }

    #[inline]
    pub unsafe fn CppBitwiseXorNegNegAndCanonicalize(
        this: *mut Self,
        result: TNode<BigInt>,
        x: TNode<BigInt>,
        y: TNode<BigInt>,
    ) {
        let mutable_big_int_bitwise_xor_neg_neg_and_canonicalize = CodeAssembler::ExternalConstant(
            &raw mut (*this).base.base_CodeAssembler,
            ExternalReference::mutable_big_int_bitwise_xor_nn_and_canonicalize_function(),
        );
        CodeAssembler::CallCFunction_Node_ptr_optional_MachineType_T_T_T_1647::<BigInt, BigInt, BigInt>(
            &raw mut (*this).base.base_CodeAssembler,
            mutable_big_int_bitwise_xor_neg_neg_and_canonicalize.to_Node_ptr(),
            __Cr_optional_15d95::<MachineType>::__Cr_new_T_389_124fd(MachineType::AnyTagged()),
            __Cr_make_pair_T_T_525_9be21::<MachineType, TNode<BigInt>>(MachineType::AnyTagged(), result),
            __Cr_make_pair_T_T_525_9be21::<MachineType, TNode<BigInt>>(MachineType::AnyTagged(), x),
            __Cr_make_pair_T_T_525_9be21::<MachineType, TNode<BigInt>>(MachineType::AnyTagged(), y),
        );
    }

    #[inline]
    pub unsafe fn CppBitwiseXorPosNegAndCanonicalize(
        this: *mut Self,
        result: TNode<BigInt>,
        x: TNode<BigInt>,
        y: TNode<BigInt>,
    ) {
        let mutable_big_int_bitwise_xor_pos_neg_and_canonicalize = CodeAssembler::ExternalConstant(
            &raw mut (*this).base.base_CodeAssembler,
            ExternalReference::mutable_big_int_bitwise_xor_pn_and_canonicalize_function(),
        );
        CodeAssembler::CallCFunction_Node_ptr_optional_MachineType_T_T_T_1647::<BigInt, BigInt, BigInt>(
            &raw mut (*this).base.base_CodeAssembler,
            mutable_big_int_bitwise_xor_pos_neg_and_canonicalize.to_Node_ptr(),
            __Cr_optional_15d95::<MachineType>::__Cr_new_T_389_124fd(MachineType::AnyTagged()),
            __Cr_make_pair_T_T_525_9be21::<MachineType, TNode<BigInt>>(MachineType::AnyTagged(), result),
            __Cr_make_pair_T_T_525_9be21::<MachineType, TNode<BigInt>>(MachineType::AnyTagged(), x),
            __Cr_make_pair_T_T_525_9be21::<MachineType, TNode<BigInt>>(MachineType::AnyTagged(), y),
        );
    }

    #[inline]
    pub unsafe fn CppLeftShiftAndCanonicalize(
        this: *mut Self,
        result: TNode<BigInt>,
        x: TNode<BigInt>,
        shift: TNode<IntPtrT>,
    ) {
        let mutable_big_int_left_shift_and_canonicalize = CodeAssembler::ExternalConstant(
            &raw mut (*this).base.base_CodeAssembler,
            ExternalReference::mutable_big_int_left_shift_and_canonicalize_function(),
        );
        CodeAssembler::CallCFunction_Node_ptr_optional_MachineType_T_T_T_1647::<BigInt, BigInt, IntPtrT>(
            &raw mut (*this).base.base_CodeAssembler,
            mutable_big_int_left_shift_and_canonicalize.to_Node_ptr(),
            __Cr_optional_15d95::<MachineType>::__Cr_new_T_389_124fd(MachineType::AnyTagged()),
            __Cr_make_pair_T_T_525_9be21::<MachineType, TNode<BigInt>>(MachineType::AnyTagged(), result),
            __Cr_make_pair_T_T_525_9be21::<MachineType, TNode<BigInt>>(MachineType::AnyTagged(), x),
            __Cr_make_pair_T_T_525_9be21::<MachineType, TNode<IntPtrT>>(MachineType::IntPtr(), shift),
        );
    }

    #[inline]
    pub unsafe fn CppRightShiftResultLength(
        this: *mut Self,
        x: TNode<BigInt>,
        x_sign: TNode<Uint32T>,
        shift: TNode<IntPtrT>,
    ) -> TNode<Uint32T> {
        let big_int_right_shift_result_length = CodeAssembler::ExternalConstant(
            &raw mut (*this).base.base_CodeAssembler,
            ExternalReference::big_int_right_shift_result_length_function(),
        );
        CodeAssembler::UncheckedCast_Node_ptr::<Uint32T>(
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssembler::CallCFunction_Node_ptr_optional_MachineType_T_T_T_1647::<BigInt, Uint32T, IntPtrT>(
                &raw mut (*this).base.base_CodeAssembler,
                big_int_right_shift_result_length.to_Node_ptr(),
                __Cr_optional_15d95::<MachineType>::__Cr_new_T_389_124fd(MachineType::Uint32()),
                __Cr_make_pair_T_T_525_9be21::<MachineType, TNode<BigInt>>(MachineType::AnyTagged(), x),
                __Cr_make_pair_T_T_525_9be21::<MachineType, TNode<Uint32T>>(MachineType::Uint32(), x_sign),
                __Cr_make_pair_T_T_525_9be21::<MachineType, TNode<IntPtrT>>(MachineType::IntPtr(), shift),
            ),
        )
    }

    #[inline]
    pub unsafe fn CppRightShiftAndCanonicalize(
        this: *mut Self,
        result: TNode<BigInt>,
        x: TNode<BigInt>,
        shift: TNode<IntPtrT>,
        must_round_down: TNode<Uint32T>,
    ) {
        let mutable_big_int_right_shift_and_canonicalize = CodeAssembler::ExternalConstant(
            &raw mut (*this).base.base_CodeAssembler,
            ExternalReference::mutable_big_int_right_shift_and_canonicalize_function(),
        );
        CodeAssembler::CallCFunction_Node_ptr_optional_MachineType_T_T_T_T_1647::<BigInt, BigInt, IntPtrT, Uint32T>(
            &raw mut (*this).base.base_CodeAssembler,
            mutable_big_int_right_shift_and_canonicalize.to_Node_ptr(),
            __Cr_optional_15d95::<MachineType>::__Cr_new_T_389_124fd(MachineType::AnyTagged()),
            __Cr_make_pair_T_T_525_9be21::<MachineType, TNode<BigInt>>(MachineType::AnyTagged(), result),
            __Cr_make_pair_T_T_525_9be21::<MachineType, TNode<BigInt>>(MachineType::AnyTagged(), x),
            __Cr_make_pair_T_T_525_9be21::<MachineType, TNode<IntPtrT>>(MachineType::IntPtr(), shift),
            __Cr_make_pair_T_T_525_9be21::<MachineType, TNode<Uint32T>>(MachineType::Uint32(), must_round_down),
        );
    }
}
