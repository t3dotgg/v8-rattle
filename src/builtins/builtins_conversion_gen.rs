// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/builtins/builtins-conversion-gen.cc

use crate::builtin_definitions::builtin;
use crate::experimental::redline::commands::selftest_selection::Call;
use crate::include::v8_source_location::SourceLocation;
use crate::lib::functional::function_2;
use crate::lib::optional::optional;
use crate::lib::source_location::source_location;
use crate::src::builtins::builtins::Generate;
use crate::src::builtins::copies::lib::source_location::{
    SOURCE_LOCATION_IMPL_1095_VALUE, SOURCE_LOCATION_IMPL_1159_VALUE, SOURCE_LOCATION_IMPL_1335_VALUE,
    SOURCE_LOCATION_IMPL_1400_VALUE, SOURCE_LOCATION_IMPL_1413_VALUE, SOURCE_LOCATION_IMPL_1600_VALUE,
    SOURCE_LOCATION_IMPL_1713_VALUE, SOURCE_LOCATION_IMPL_1831_VALUE, SOURCE_LOCATION_IMPL_1894_VALUE,
    SOURCE_LOCATION_IMPL_193_VALUE, SOURCE_LOCATION_IMPL_1967_VALUE, SOURCE_LOCATION_IMPL_289_VALUE,
    SOURCE_LOCATION_IMPL_448_VALUE, SOURCE_LOCATION_IMPL_503_VALUE, SOURCE_LOCATION_IMPL_506_VALUE,
    SOURCE_LOCATION_IMPL_713_VALUE, SOURCE_LOCATION_IMPL_797_VALUE, SOURCE_LOCATION_IMPL_87_VALUE,
};
use crate::src::builtins::copies::src::codegen::tnode::PHI_MACHINE_REPRESENTATION_OF_SMI;
use crate::src::codegen::code_stub_assembler::{BigIntHandling, CodeStubAssembler};
use crate::src::codegen::define_code_stub_assembler_macros::bind;
use crate::src::codegen::interface_descriptors::{
    SingleParameterOnStackDescriptorParameterIndices, TypeConversionBaselineDescriptorParameterIndices,
    TypeConversionDescriptorParameterIndices, TypeConversionNoContextDescriptorParameterIndices,
    TypeofDescriptorParameterIndices, UnaryOpBaselineDescriptorParameterIndices,
};
use crate::src::codegen::tnode::{TNode, TNodeNumber, UintPtrT};
use crate::src::compiler::code_assembler::{
    CodeAssembler, CodeAssemblerCheckedNode, CodeAssemblerLabel, CodeAssemblerLabelType, CodeAssemblerState, Parameter,
    TypedCodeAssemblerVariable,
};
use crate::src::objects::contexts::Context;
use crate::src::objects::feedback_vector::FeedbackVector;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::objects::{Object, ObjectConversion};
use crate::src::objects::smi::Smi;
use crate::src::objects::union::UnionHeapNumberBigInt_4;

impl Generate {
    /// ES6 section 7.1.3 ToNumber ( argument )
    pub unsafe fn ToNumber(state: *mut CodeAssemblerState) {
        // ES6 section 7.1.3 ToNumber ( argument )
        rt::object!(assembler = ToNumberAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"ToNumber".as_ptr(),
            c"../../src/builtins/builtins-conversion-gen.cc".as_ptr(),
            18,
        );
        CodeStubAssembler::emit_builtin_prolog(assembler as *mut CodeStubAssembler, builtin::ToNumber);
        ToNumberAssembler::generate_to_number_impl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ToNumberAssembler {
    pub base: CodeStubAssembler,
}

impl ToNumberAssembler {
    pub unsafe fn generate_to_number_impl(this: *mut Self) {
        let context = Self::parameter::<Context>(
            this,
            TypeConversionDescriptorParameterIndices::Context,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1831_VALUE.p() }),
        );
        let input = Self::parameter::<Object>(
            this,
            TypeConversionDescriptorParameterIndices::Argument,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1400_VALUE.p() }),
        );
        CodeAssembler::return_(
            &raw mut (*this).base.base_code_assembler,
            TNode::<Object>::from_t_node_number(CodeStubAssembler::to_number(
                this as *mut CodeStubAssembler,
                context,
                input,
                BigIntHandling::Throw,
            )),
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { CodeStubAssembler::destroy(this as *mut CodeStubAssembler); }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        this: *mut Self,
        index: TypeConversionDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<T>
    where
        CodeAssembler: Parameter<T>,
    {
        // ES6 section 7.1.3 ToNumber ( argument )
        <CodeAssembler as Parameter<T>>::parameter(&raw mut (*this).base.base_code_assembler, index as i32, loc)
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::construct(this as *mut CodeStubAssembler, state);
        // ES6 section 7.1.3 ToNumber ( argument )
    }
}

impl rt::Destroy for ToNumberAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ToNumberAssembler) { ToNumberAssembler::destroy(this) }
}

impl Generate {
    pub unsafe fn ToBigInt(state: *mut CodeAssemblerState) {
        rt::object!(assembler = ToBigIntAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"ToBigInt".as_ptr(),
            c"../../src/builtins/builtins-conversion-gen.cc".as_ptr(),
            25,
        );
        CodeStubAssembler::emit_builtin_prolog(assembler as *mut CodeStubAssembler, builtin::ToBigInt);
        ToBigIntAssembler::generate_to_bigint_impl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ToBigIntAssembler {
    pub base: CodeStubAssembler,
}

impl ToBigIntAssembler {
    pub unsafe fn generate_to_bigint_impl(this: *mut Self) {
        let context = Self::parameter::<Context>(
            this,
            TypeConversionDescriptorParameterIndices::Context,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1335_VALUE.p() }),
        );
        let input = Self::parameter::<Object>(
            this,
            TypeConversionDescriptorParameterIndices::Argument,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_713_VALUE.p() }),
        );
        CodeAssembler::return_(
            &raw mut (*this).base.base_code_assembler,
            TNode::<Object>::from_t_node_bigint(CodeStubAssembler::to_bigint(
                this as *mut CodeStubAssembler,
                context,
                input,
            )),
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { CodeStubAssembler::destroy(this as *mut CodeStubAssembler); }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        this: *mut Self,
        index: TypeConversionDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<T>
    where
        CodeAssembler: Parameter<T>,
    {
        <CodeAssembler as Parameter<T>>::parameter(&raw mut (*this).base.base_code_assembler, index as i32, loc)
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::construct(this as *mut CodeStubAssembler, state);
    }
}

impl rt::Destroy for ToBigIntAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ToBigIntAssembler) { ToBigIntAssembler::destroy(this) }
}

impl Generate {
    pub unsafe fn ToNumber_Baseline(state: *mut CodeAssemblerState) {
        rt::object!(assembler = ToNumberBaselineAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"ToNumber_Baseline".as_ptr(),
            c"../../src/builtins/builtins-conversion-gen.cc".as_ptr(),
            32,
        );
        CodeStubAssembler::emit_builtin_prolog(assembler as *mut CodeStubAssembler, builtin::ToNumber_Baseline);
        ToNumberBaselineAssembler::generate_to_number_baseline_impl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ToNumberBaselineAssembler {
    pub base: CodeStubAssembler,
}

impl ToNumberBaselineAssembler {
    pub unsafe fn generate_to_number_baseline_impl(this: *mut Self) {
        let input = Self::parameter(
            this,
            TypeConversionBaselineDescriptorParameterIndices::Argument,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_289_VALUE.p() }),
        );
        let slot = Self::unchecked_parameter(this, TypeConversionBaselineDescriptorParameterIndices::Slot);
        let context = GenerateToNumberBaselineImplClosure { this_: this };
        rt::object!(
            TypedCodeAssemblerVariable<Smi>,
            var_type_feedback = TypedCodeAssemblerVariable::<Smi>::construct::<
                { PHI_MACHINE_REPRESENTATION_OF_SMI as u8 },
            >(&raw mut (*this).base.base_code_assembler)
        );
        let result: TNodeNumber = {
            rt::temp!(t, function_2<TNode<Context>>);
            function_2::<TNode<Context>>::construct::<GenerateToNumberBaselineImplClosure>(t.p(), context);
            <CodeAssemblerCheckedNode<UnionHeapNumberBigInt_4, true>>::to_number_t_node(
                &mut CodeAssembler::cast_t_node::<UnionHeapNumberBigInt_4>(
                    &raw mut (*this).base.base_code_assembler,
                    CodeStubAssembler::to_number_or_numeric(
                        this as *mut CodeStubAssembler,
                        t.live(),
                        input,
                        var_type_feedback,
                        ObjectConversion::ToNumber,
                        BigIntHandling::Throw,
                    ),
                    rt::EMPTY.as_ptr(),
                ),
            )
        };
        let feedback_vector = CodeStubAssembler::load_feedback_vector_from_baseline(this as *mut CodeStubAssembler);
        CodeStubAssembler::update_feedback(
            this as *mut CodeStubAssembler,
            TypedCodeAssemblerVariable::<Smi>::value(var_type_feedback),
            feedback_vector,
            slot,
        );
        CodeAssembler::return_(&raw mut (*this).base.base_code_assembler, TNode::<Object>::from_t_node_number(result));
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { CodeStubAssembler::destroy(this as *mut CodeStubAssembler); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GenerateToNumberBaselineImplClosure {
    pub this_: *mut ToNumberBaselineAssembler,
}

impl GenerateToNumberBaselineImplClosure {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode<Context> {
        CodeStubAssembler::load_context_from_baseline((*this).this_ as *mut CodeStubAssembler)
    }
}

impl ToNumberBaselineAssembler {
    #[inline]
    pub unsafe fn parameter(
        this: *mut Self,
        index: TypeConversionBaselineDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Object> {
        CodeAssembler::parameter_object(&raw mut (*this).base.base_code_assembler, index as i32, loc)
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::construct(this as *mut CodeStubAssembler, state);
    }

    #[inline]
    pub unsafe fn unchecked_parameter(
        this: *mut Self,
        index: TypeConversionBaselineDescriptorParameterIndices,
    ) -> TNode<UintPtrT> {
        CodeAssembler::unchecked_parameter::<UintPtrT>(&raw mut (*this).base.base_code_assembler, index as i32)
    }
}

impl rt::Destroy for ToNumberBaselineAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ToNumberBaselineAssembler) { ToNumberBaselineAssembler::destroy(this) }
}

impl Call<TNode<Context>, 0> for GenerateToNumberBaselineImplClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self) -> TNode<Context> { GenerateToNumberBaselineImplClosure::call(this) }
}

impl Generate {
    pub unsafe fn ToNumeric_Baseline(state: *mut CodeAssemblerState) {
        rt::object!(assembler = ToNumericBaselineAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"ToNumeric_Baseline".as_ptr(),
            c"../../src/builtins/builtins-conversion-gen.cc".as_ptr(),
            46,
        );
        CodeStubAssembler::emit_builtin_prolog(assembler as *mut CodeStubAssembler, builtin::ToNumeric_Baseline);
        ToNumericBaselineAssembler::generate_to_numeric_baseline_impl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ToNumericBaselineAssembler {
    pub base: CodeStubAssembler,
}

impl ToNumericBaselineAssembler {
    pub unsafe fn generate_to_numeric_baseline_impl(this: *mut Self) {
        let input = Self::parameter(
            this,
            TypeConversionBaselineDescriptorParameterIndices::Argument,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1967_VALUE.p() }),
        );
        let slot = Self::unchecked_parameter(this, TypeConversionBaselineDescriptorParameterIndices::Slot);
        let context = GenerateToNumericBaselineImplClosure { this_: this };
        rt::object!(
            TypedCodeAssemblerVariable<Smi>,
            var_type_feedback = TypedCodeAssemblerVariable::<Smi>::construct::<
                { PHI_MACHINE_REPRESENTATION_OF_SMI as u8 },
            >(&raw mut (*this).base.base_code_assembler)
        );
        let result: TNode<UnionHeapNumberBigInt_4> = {
            rt::temp!(t, function_2<TNode<Context>>);
            function_2::<TNode<Context>>::construct::<GenerateToNumericBaselineImplClosure>(t.p(), context);
            CodeStubAssembler::to_number_or_numeric(
                this as *mut CodeStubAssembler,
                t.live(),
                input,
                var_type_feedback,
                ObjectConversion::ToNumeric,
                BigIntHandling::Throw,
            )
        };
        let feedback_vector = CodeStubAssembler::load_feedback_vector_from_baseline(this as *mut CodeStubAssembler);
        CodeStubAssembler::update_feedback(
            this as *mut CodeStubAssembler,
            TypedCodeAssemblerVariable::<Smi>::value(var_type_feedback),
            feedback_vector,
            slot,
        );
        CodeAssembler::return_(&raw mut (*this).base.base_code_assembler, TNode::<Object>::from_t_node_numeric(result));
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { CodeStubAssembler::destroy(this as *mut CodeStubAssembler); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GenerateToNumericBaselineImplClosure {
    pub this_: *mut ToNumericBaselineAssembler,
}

impl GenerateToNumericBaselineImplClosure {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode<Context> {
        CodeStubAssembler::load_context_from_baseline((*this).this_ as *mut CodeStubAssembler)
    }
}

impl ToNumericBaselineAssembler {
    #[inline]
    pub unsafe fn parameter(
        this: *mut Self,
        index: TypeConversionBaselineDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Object> {
        CodeAssembler::parameter_object(&raw mut (*this).base.base_code_assembler, index as i32, loc)
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::construct(this as *mut CodeStubAssembler, state);
    }

    #[inline]
    pub unsafe fn unchecked_parameter(
        this: *mut Self,
        index: TypeConversionBaselineDescriptorParameterIndices,
    ) -> TNode<UintPtrT> {
        CodeAssembler::unchecked_parameter::<UintPtrT>(&raw mut (*this).base.base_code_assembler, index as i32)
    }
}

impl rt::Destroy for ToNumericBaselineAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ToNumericBaselineAssembler) { ToNumericBaselineAssembler::destroy(this) }
}

impl Call<TNode<Context>, 0> for GenerateToNumericBaselineImplClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self) -> TNode<Context> { GenerateToNumericBaselineImplClosure::call(this) }
}

impl Generate {
    pub unsafe fn PlainPrimitiveToNumber(state: *mut CodeAssemblerState) {
        rt::object!(assembler = PlainPrimitiveToNumberAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"PlainPrimitiveToNumber".as_ptr(),
            c"../../src/builtins/builtins-conversion-gen.cc".as_ptr(),
            60,
        );
        CodeStubAssembler::emit_builtin_prolog(assembler as *mut CodeStubAssembler, builtin::PlainPrimitiveToNumber);
        PlainPrimitiveToNumberAssembler::generate_plain_primitive_to_number_impl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PlainPrimitiveToNumberAssembler {
    pub base: CodeStubAssembler,
}

impl PlainPrimitiveToNumberAssembler {
    pub unsafe fn generate_plain_primitive_to_number_impl(this: *mut Self) {
        let input = Self::parameter(
            this,
            TypeConversionNoContextDescriptorParameterIndices::Argument,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1600_VALUE.p() }),
        );
        CodeAssembler::return_(
            &raw mut (*this).base.base_code_assembler,
            TNode::<Object>::from_t_node_number(CodeStubAssembler::plain_primitive_to_number(
                this as *mut CodeStubAssembler,
                input,
            )),
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { CodeStubAssembler::destroy(this as *mut CodeStubAssembler); }

    #[inline]
    pub unsafe fn parameter(
        this: *mut Self,
        index: TypeConversionNoContextDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Object> {
        CodeAssembler::parameter_object(&raw mut (*this).base.base_code_assembler, index as i32, loc)
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::construct(this as *mut CodeStubAssembler, state);
    }
}

impl rt::Destroy for PlainPrimitiveToNumberAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut PlainPrimitiveToNumberAssembler) { PlainPrimitiveToNumberAssembler::destroy(this) }
}

impl Generate {
    /// Like ToNumber, but also converts BigInts.
    pub unsafe fn ToNumberConvertBigInt(state: *mut CodeAssemblerState) {
        // Like ToNumber, but also converts BigInts.
        rt::object!(assembler = ToNumberConvertBigIntAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"ToNumberConvertBigInt".as_ptr(),
            c"../../src/builtins/builtins-conversion-gen.cc".as_ptr(),
            67,
        );
        CodeStubAssembler::emit_builtin_prolog(assembler as *mut CodeStubAssembler, builtin::ToNumberConvertBigInt);
        ToNumberConvertBigIntAssembler::generate_to_number_convert_bigint_impl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ToNumberConvertBigIntAssembler {
    pub base: CodeStubAssembler,
}

impl ToNumberConvertBigIntAssembler {
    pub unsafe fn generate_to_number_convert_bigint_impl(this: *mut Self) {
        let context = Self::parameter::<Context>(
            this,
            TypeConversionDescriptorParameterIndices::Context,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1413_VALUE.p() }),
        );
        let input = Self::parameter::<Object>(
            this,
            TypeConversionDescriptorParameterIndices::Argument,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_506_VALUE.p() }),
        );
        CodeAssembler::return_(
            &raw mut (*this).base.base_code_assembler,
            TNode::<Object>::from_t_node_number(CodeStubAssembler::to_number(
                this as *mut CodeStubAssembler,
                context,
                input,
                BigIntHandling::ConvertToNumber,
            )),
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { CodeStubAssembler::destroy(this as *mut CodeStubAssembler); }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        this: *mut Self,
        index: TypeConversionDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<T>
    where
        CodeAssembler: Parameter<T>,
    {
        // Like ToNumber, but also converts BigInts.
        <CodeAssembler as Parameter<T>>::parameter(&raw mut (*this).base.base_code_assembler, index as i32, loc)
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::construct(this as *mut CodeStubAssembler, state);
        // Like ToNumber, but also converts BigInts.
    }
}

impl rt::Destroy for ToNumberConvertBigIntAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ToNumberConvertBigIntAssembler) { ToNumberConvertBigIntAssembler::destroy(this) }
}

impl Generate {
    pub unsafe fn ToBigIntConvertNumber(state: *mut CodeAssemblerState) {
        rt::object!(assembler = ToBigIntConvertNumberAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"ToBigIntConvertNumber".as_ptr(),
            c"../../src/builtins/builtins-conversion-gen.cc".as_ptr(),
            74,
        );
        CodeStubAssembler::emit_builtin_prolog(assembler as *mut CodeStubAssembler, builtin::ToBigIntConvertNumber);
        ToBigIntConvertNumberAssembler::generate_to_bigint_convert_number_impl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ToBigIntConvertNumberAssembler {
    pub base: CodeStubAssembler,
}

impl ToBigIntConvertNumberAssembler {
    pub unsafe fn generate_to_bigint_convert_number_impl(this: *mut Self) {
        let context = Self::parameter::<Context>(
            this,
            TypeConversionDescriptorParameterIndices::Context,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1095_VALUE.p() }),
        );
        let input = Self::parameter::<Object>(
            this,
            TypeConversionDescriptorParameterIndices::Argument,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1159_VALUE.p() }),
        );
        CodeAssembler::return_(
            &raw mut (*this).base.base_code_assembler,
            TNode::<Object>::from_t_node_bigint(CodeStubAssembler::to_bigint_convert_number(
                this as *mut CodeStubAssembler,
                context,
                input,
            )),
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { CodeStubAssembler::destroy(this as *mut CodeStubAssembler); }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        this: *mut Self,
        index: TypeConversionDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<T>
    where
        CodeAssembler: Parameter<T>,
    {
        <CodeAssembler as Parameter<T>>::parameter(&raw mut (*this).base.base_code_assembler, index as i32, loc)
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::construct(this as *mut CodeStubAssembler, state);
    }
}

impl rt::Destroy for ToBigIntConvertNumberAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ToBigIntConvertNumberAssembler) { ToBigIntConvertNumberAssembler::destroy(this) }
}

impl Generate {
    /// ES6 section 7.1.2 ToBoolean ( argument )
    /// Requires parameter on stack so that it can be used as a continuation from a
    /// LAZY deopt.
    pub unsafe fn ToBooleanLazyDeoptContinuation(state: *mut CodeAssemblerState) {
        // ES6 section 7.1.2 ToBoolean ( argument )
        // Requires parameter on stack so that it can be used as a continuation from a
        // LAZY deopt.
        rt::object!(assembler = ToBooleanLazyDeoptContinuationAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"ToBooleanLazyDeoptContinuation".as_ptr(),
            c"../../src/builtins/builtins-conversion-gen.cc".as_ptr(),
            84,
        );
        CodeStubAssembler::emit_builtin_prolog(
            assembler as *mut CodeStubAssembler,
            builtin::ToBooleanLazyDeoptContinuation,
        );
        ToBooleanLazyDeoptContinuationAssembler::generate_to_boolean_lazy_deopt_continuation_impl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ToBooleanLazyDeoptContinuationAssembler {
    pub base: CodeStubAssembler,
}

impl ToBooleanLazyDeoptContinuationAssembler {
    pub unsafe fn generate_to_boolean_lazy_deopt_continuation_impl(this: *mut Self) {
        let value = Self::parameter(
            this,
            SingleParameterOnStackDescriptorParameterIndices::Argument,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_448_VALUE.p() }),
        );
        rt::object!(
            return_true = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            return_false = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        CodeStubAssembler::branch_if_to_boolean_is_true(
            this as *mut CodeStubAssembler,
            value,
            return_true,
            return_false,
        );
        bind!(this, return_true);
        CodeAssembler::return_(
            &raw mut (*this).base.base_code_assembler,
            TNode::<Object>::from_t_node_true_read_only(CodeStubAssembler::true_constant(
                this as *mut CodeStubAssembler,
            )),
        );
        bind!(this, return_false);
        CodeAssembler::return_(
            &raw mut (*this).base.base_code_assembler,
            TNode::<Object>::from_t_node_false_read_only(CodeStubAssembler::false_constant(
                this as *mut CodeStubAssembler,
            )),
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { CodeStubAssembler::destroy(this as *mut CodeStubAssembler); }

    #[inline]
    pub unsafe fn parameter(
        this: *mut Self,
        index: SingleParameterOnStackDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Object> {
        // ES6 section 7.1.2 ToBoolean ( argument )
        // Requires parameter on stack so that it can be used as a continuation from a
        // LAZY deopt.
        CodeAssembler::parameter_object(&raw mut (*this).base.base_code_assembler, index as i32, loc)
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::construct(this as *mut CodeStubAssembler, state);
        // ES6 section 7.1.2 ToBoolean ( argument )
        // Requires parameter on stack so that it can be used as a continuation from a
        // LAZY deopt.
    }
}

impl rt::Destroy for ToBooleanLazyDeoptContinuationAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ToBooleanLazyDeoptContinuationAssembler) {
        ToBooleanLazyDeoptContinuationAssembler::destroy(this)
    }
}

impl Generate {
    pub unsafe fn MathClz32Continuation(state: *mut CodeAssemblerState) {
        rt::object!(assembler = MathClz32ContinuationAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"MathClz32Continuation".as_ptr(),
            c"../../src/builtins/builtins-conversion-gen.cc".as_ptr(),
            97,
        );
        CodeStubAssembler::emit_builtin_prolog(assembler as *mut CodeStubAssembler, builtin::MathClz32Continuation);
        MathClz32ContinuationAssembler::generate_math_clz32_continuation_impl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MathClz32ContinuationAssembler {
    pub base: CodeStubAssembler,
}

impl MathClz32ContinuationAssembler {
    pub unsafe fn generate_math_clz32_continuation_impl(this: *mut Self) {
        let input = Self::parameter(
            this,
            SingleParameterOnStackDescriptorParameterIndices::Argument,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_87_VALUE.p() }),
        );
        CodeAssembler::return_(
            &raw mut (*this).base.base_code_assembler,
            TNode::<Object>::from_t_node_number(CodeStubAssembler::change_int32_to_tagged_no_overflow(
                this as *mut CodeStubAssembler,
                CodeStubAssembler::number_to_math_clz32(this as *mut CodeStubAssembler, input),
            )),
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { CodeStubAssembler::destroy(this as *mut CodeStubAssembler); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::construct(this as *mut CodeStubAssembler, state);
    }

    #[inline]
    pub unsafe fn parameter(
        this: *mut Self,
        index: SingleParameterOnStackDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNodeNumber {
        CodeAssembler::parameter_number(&raw mut (*this).base.base_code_assembler, index as i32, loc)
    }
}

impl rt::Destroy for MathClz32ContinuationAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut MathClz32ContinuationAssembler) { MathClz32ContinuationAssembler::destroy(this) }
}

impl Generate {
    /// Requires parameter on stack so that it can be used as a continuation from a
    /// LAZY deopt.
    pub unsafe fn MathRoundContinuation(state: *mut CodeAssemblerState) {
        // Requires parameter on stack so that it can be used as a continuation from a
        // LAZY deopt.
        rt::object!(assembler = MathRoundContinuationAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"MathRoundContinuation".as_ptr(),
            c"../../src/builtins/builtins-conversion-gen.cc".as_ptr(),
            104,
        );
        CodeStubAssembler::emit_builtin_prolog(assembler as *mut CodeStubAssembler, builtin::MathRoundContinuation);
        MathRoundContinuationAssembler::generate_math_round_continuation_impl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MathRoundContinuationAssembler {
    pub base: CodeStubAssembler,
}

impl MathRoundContinuationAssembler {
    pub unsafe fn generate_math_round_continuation_impl(this: *mut Self) {
        let value = Self::parameter(
            this,
            SingleParameterOnStackDescriptorParameterIndices::Argument,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_797_VALUE.p() }),
        );
        CodeAssembler::return_(
            &raw mut (*this).base.base_code_assembler,
            TNode::<Object>::from_t_node_number(CodeStubAssembler::change_float64_to_tagged(
                this as *mut CodeStubAssembler,
                CodeStubAssembler::float64_round(
                    this as *mut CodeStubAssembler,
                    CodeStubAssembler::change_number_to_float64(this as *mut CodeStubAssembler, value),
                ),
            )),
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { CodeStubAssembler::destroy(this as *mut CodeStubAssembler); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::construct(this as *mut CodeStubAssembler, state);
        // Requires parameter on stack so that it can be used as a continuation from a
        // LAZY deopt.
    }

    #[inline]
    pub unsafe fn parameter(
        this: *mut Self,
        index: SingleParameterOnStackDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNodeNumber {
        // Requires parameter on stack so that it can be used as a continuation from a
        // LAZY deopt.
        CodeAssembler::parameter_number(&raw mut (*this).base.base_code_assembler, index as i32, loc)
    }
}

impl rt::Destroy for MathRoundContinuationAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut MathRoundContinuationAssembler) { MathRoundContinuationAssembler::destroy(this) }
}

impl Generate {
    /// Requires parameter on stack so that it can be used as a continuation from a
    /// LAZY deopt.
    pub unsafe fn MathFloorContinuation(state: *mut CodeAssemblerState) {
        // Requires parameter on stack so that it can be used as a continuation from a
        // LAZY deopt.
        rt::object!(assembler = MathFloorContinuationAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"MathFloorContinuation".as_ptr(),
            c"../../src/builtins/builtins-conversion-gen.cc".as_ptr(),
            111,
        );
        CodeStubAssembler::emit_builtin_prolog(assembler as *mut CodeStubAssembler, builtin::MathFloorContinuation);
        MathFloorContinuationAssembler::generate_math_floor_continuation_impl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MathFloorContinuationAssembler {
    pub base: CodeStubAssembler,
}

impl MathFloorContinuationAssembler {
    pub unsafe fn generate_math_floor_continuation_impl(this: *mut Self) {
        let value = Self::parameter(
            this,
            SingleParameterOnStackDescriptorParameterIndices::Argument,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_503_VALUE.p() }),
        );
        CodeAssembler::return_(
            &raw mut (*this).base.base_code_assembler,
            TNode::<Object>::from_t_node_number(CodeStubAssembler::change_float64_to_tagged(
                this as *mut CodeStubAssembler,
                CodeStubAssembler::float64_floor(
                    this as *mut CodeStubAssembler,
                    CodeStubAssembler::change_number_to_float64(this as *mut CodeStubAssembler, value),
                ),
            )),
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { CodeStubAssembler::destroy(this as *mut CodeStubAssembler); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::construct(this as *mut CodeStubAssembler, state);
        // Requires parameter on stack so that it can be used as a continuation from a
        // LAZY deopt.
    }

    #[inline]
    pub unsafe fn parameter(
        this: *mut Self,
        index: SingleParameterOnStackDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNodeNumber {
        // Requires parameter on stack so that it can be used as a continuation from a
        // LAZY deopt.
        CodeAssembler::parameter_number(&raw mut (*this).base.base_code_assembler, index as i32, loc)
    }
}

impl rt::Destroy for MathFloorContinuationAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut MathFloorContinuationAssembler) { MathFloorContinuationAssembler::destroy(this) }
}

impl Generate {
    /// Requires parameter on stack so that it can be used as a continuation from a
    /// LAZY deopt.
    pub unsafe fn MathCeilContinuation(state: *mut CodeAssemblerState) {
        // Requires parameter on stack so that it can be used as a continuation from a
        // LAZY deopt.
        rt::object!(assembler = MathCeilContinuationAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"MathCeilContinuation".as_ptr(),
            c"../../src/builtins/builtins-conversion-gen.cc".as_ptr(),
            118,
        );
        CodeStubAssembler::emit_builtin_prolog(assembler as *mut CodeStubAssembler, builtin::MathCeilContinuation);
        MathCeilContinuationAssembler::generate_math_ceil_continuation_impl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MathCeilContinuationAssembler {
    pub base: CodeStubAssembler,
}

impl MathCeilContinuationAssembler {
    pub unsafe fn generate_math_ceil_continuation_impl(this: *mut Self) {
        let value = Self::parameter(
            this,
            SingleParameterOnStackDescriptorParameterIndices::Argument,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_193_VALUE.p() }),
        );
        CodeAssembler::return_(
            &raw mut (*this).base.base_code_assembler,
            TNode::<Object>::from_t_node_number(CodeStubAssembler::change_float64_to_tagged(
                this as *mut CodeStubAssembler,
                CodeStubAssembler::float64_ceil(
                    this as *mut CodeStubAssembler,
                    CodeStubAssembler::change_number_to_float64(this as *mut CodeStubAssembler, value),
                ),
            )),
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { CodeStubAssembler::destroy(this as *mut CodeStubAssembler); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::construct(this as *mut CodeStubAssembler, state);
        // Requires parameter on stack so that it can be used as a continuation from a
        // LAZY deopt.
    }

    #[inline]
    pub unsafe fn parameter(
        this: *mut Self,
        index: SingleParameterOnStackDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNodeNumber {
        // Requires parameter on stack so that it can be used as a continuation from a
        // LAZY deopt.
        CodeAssembler::parameter_number(&raw mut (*this).base.base_code_assembler, index as i32, loc)
    }
}

impl rt::Destroy for MathCeilContinuationAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut MathCeilContinuationAssembler) { MathCeilContinuationAssembler::destroy(this) }
}

impl Generate {
    /// ES6 section 12.5.5 typeof operator
    pub unsafe fn Typeof(state: *mut CodeAssemblerState) {
        // ES6 section 12.5.5 typeof operator
        rt::object!(assembler = TypeofAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"Typeof".as_ptr(),
            c"../../src/builtins/builtins-conversion-gen.cc".as_ptr(),
            124,
        );
        CodeStubAssembler::emit_builtin_prolog(assembler as *mut CodeStubAssembler, builtin::Typeof);
        TypeofAssembler::generate_typeof_impl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypeofAssembler {
    pub base: CodeStubAssembler,
}

impl TypeofAssembler {
    pub unsafe fn generate_typeof_impl(this: *mut Self) {
        let object = Self::parameter(
            this,
            TypeofDescriptorParameterIndices::Object,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1894_VALUE.p() }),
        );
        CodeAssembler::return_(
            &raw mut (*this).base.base_code_assembler,
            TNode::<Object>::from_t_node_string(CodeStubAssembler::typeof_(
                this as *mut CodeStubAssembler,
                object,
                optional::<TNode<UintPtrT>>::new(),
                optional::<TNode<HeapObject>>::new(),
            )),
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { CodeStubAssembler::destroy(this as *mut CodeStubAssembler); }

    #[inline]
    pub unsafe fn parameter(
        this: *mut Self,
        index: TypeofDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Object> {
        // ES6 section 12.5.5 typeof operator
        CodeAssembler::parameter_object(&raw mut (*this).base.base_code_assembler, index as i32, loc)
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::construct(this as *mut CodeStubAssembler, state);
        // ES6 section 12.5.5 typeof operator
    }
}

impl rt::Destroy for TypeofAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut TypeofAssembler) { TypeofAssembler::destroy(this) }
}

impl Generate {
    pub unsafe fn Typeof_Baseline(state: *mut CodeAssemblerState) {
        rt::object!(assembler = TypeofBaselineAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"Typeof_Baseline".as_ptr(),
            c"../../src/builtins/builtins-conversion-gen.cc".as_ptr(),
            130,
        );
        CodeStubAssembler::emit_builtin_prolog(assembler as *mut CodeStubAssembler, builtin::Typeof_Baseline);
        TypeofBaselineAssembler::generate_typeof_baseline_impl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypeofBaselineAssembler {
    pub base: CodeStubAssembler,
}

impl TypeofBaselineAssembler {
    pub unsafe fn generate_typeof_baseline_impl(this: *mut Self) {
        let object = Self::parameter(
            this,
            UnaryOpBaselineDescriptorParameterIndices::Value,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1713_VALUE.p() }),
        );
        let slot = Self::unchecked_parameter(this, UnaryOpBaselineDescriptorParameterIndices::Slot);
        let feedback_vector = CodeStubAssembler::load_feedback_vector_from_baseline(this as *mut CodeStubAssembler);
        CodeAssembler::return_(
            &raw mut (*this).base.base_code_assembler,
            TNode::<Object>::from_t_node_string(CodeStubAssembler::typeof_(
                this as *mut CodeStubAssembler,
                object,
                optional::<TNode<UintPtrT>>::from_v_ref(slot),
                optional::<TNode<HeapObject>>::from_v_6::<TNode<FeedbackVector>, FeedbackVector>(feedback_vector),
            )),
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { CodeStubAssembler::destroy(this as *mut CodeStubAssembler); }

    #[inline]
    pub unsafe fn parameter(
        this: *mut Self,
        index: UnaryOpBaselineDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Object> {
        CodeAssembler::parameter_object(&raw mut (*this).base.base_code_assembler, index as i32, loc)
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::construct(this as *mut CodeStubAssembler, state);
    }

    #[inline]
    pub unsafe fn unchecked_parameter(
        this: *mut Self,
        index: UnaryOpBaselineDescriptorParameterIndices,
    ) -> TNode<UintPtrT> {
        CodeAssembler::unchecked_parameter::<UintPtrT>(&raw mut (*this).base.base_code_assembler, index as i32)
    }
}

impl rt::Destroy for TypeofBaselineAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut TypeofBaselineAssembler) { TypeofBaselineAssembler::destroy(this) }
}
