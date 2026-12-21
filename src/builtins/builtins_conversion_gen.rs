// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/builtins/builtins-conversion-gen.cc

use crate::builtin_definitions::builtin;
use crate::include::v8_source_location::SourceLocation;
use crate::lib::functional::function_3;
use crate::lib::optional::optional_3;
use crate::lib::source_location::source_location;
use crate::src::builtins::builtins::Generate;
use crate::src::builtins::copies::lib::source_location::{
    SOURCE_LOCATION_IMPL_1029_VALUE, SOURCE_LOCATION_IMPL_1045_VALUE, SOURCE_LOCATION_IMPL_1075_VALUE,
    SOURCE_LOCATION_IMPL_1423_VALUE, SOURCE_LOCATION_IMPL_1508_VALUE, SOURCE_LOCATION_IMPL_1903_VALUE,
    SOURCE_LOCATION_IMPL_2008_VALUE, SOURCE_LOCATION_IMPL_2030_VALUE, SOURCE_LOCATION_IMPL_2082_VALUE,
    SOURCE_LOCATION_IMPL_274_VALUE, SOURCE_LOCATION_IMPL_404_VALUE, SOURCE_LOCATION_IMPL_571_VALUE,
    SOURCE_LOCATION_IMPL_585_VALUE, SOURCE_LOCATION_IMPL_756_VALUE, SOURCE_LOCATION_IMPL_777_VALUE,
    SOURCE_LOCATION_IMPL_863_VALUE, SOURCE_LOCATION_IMPL_915_VALUE, SOURCE_LOCATION_IMPL_994_VALUE,
};
use crate::src::builtins::copies::src::codegen::tnode::PHI_MACHINE_REPRESENTATION_OF_SMI;
use crate::src::codegen::code_stub_assembler::{BigIntHandling, CodeStubAssembler};
use crate::src::codegen::interface_descriptors::{
    SingleParameterOnStackDescriptorParameterIndices, TypeConversionBaselineDescriptorParameterIndices,
    TypeConversionDescriptorParameterIndices, TypeConversionNoContextDescriptorParameterIndices,
    TypeofDescriptorParameterIndices, UnaryOpBaselineDescriptorParameterIndices,
};
use crate::src::codegen::tnode::{TNode, UintPtrT};
use crate::src::compiler::code_assembler::{
    CodeAssembler, CodeAssemblerLabel, CodeAssemblerLabelType, CodeAssemblerState, TypedCodeAssemblerVariable, cast,
};
use crate::src::objects::contexts::Context;
use crate::src::objects::feedback_vector::FeedbackVector;
use crate::src::objects::objects::{Object, ObjectConversion};
use crate::src::objects::smi::Smi;
use crate::src::objects::union::{Number, Numeric};
use rt::{Place as _, Ptr, Text as _};

impl Generate {
    /// ES6 section 7.1.3 ToNumber ( argument )
    pub unsafe fn ToNumber(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        // ES6 section 7.1.3 ToNumber ( argument )
        rt::object!(assembler = ToNumberAssembler::construct(state));
        state.set_initial_debug_information(c"ToNumber".p(), c"../../src/builtins/builtins-conversion-gen.cc".p(), 18);
        assembler.emit_builtin_prolog(builtin::ToNumber);
        assembler.generate_to_number_impl();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ToNumberAssembler {
    pub base: CodeStubAssembler,
}

rt::derives!(ToNumberAssembler, base: CodeStubAssembler);

impl ToNumberAssembler {
    pub unsafe fn generate_to_number_impl(&self) {
        let context = self.parameter::<Context>(
            TypeConversionDescriptorParameterIndices::CONTEXT,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_404_VALUE.p() }),
        );
        let input = self.parameter::<Object>(
            TypeConversionDescriptorParameterIndices::Argument,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_915_VALUE.p() }),
        );
        self.return_(TNode::from_t_node_number(self.to_number(context, input, BigIntHandling::Throw)));
    }

    #[inline]
    pub unsafe fn destroy(&self) { CodeStubAssembler::destroy(self); }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        &self,
        index: TypeConversionDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<T> {
        // ES6 section 7.1.3 ToNumber ( argument )
        CodeAssembler::parameter::<T>(self, index as i32, loc)
    }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) {
        CodeStubAssembler::construct(self, state);
        // ES6 section 7.1.3 ToNumber ( argument )
    }
}

impl rt::Destroy for ToNumberAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ToNumberAssembler) { ToNumberAssembler::destroy(&*this) }
}

impl Generate {
    pub unsafe fn ToBigInt(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = ToBigIntAssembler::construct(state));
        state.set_initial_debug_information(c"ToBigInt".p(), c"../../src/builtins/builtins-conversion-gen.cc".p(), 25);
        assembler.emit_builtin_prolog(builtin::ToBigInt);
        assembler.generate_to_bigint_impl();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ToBigIntAssembler {
    pub base: CodeStubAssembler,
}

rt::derives!(ToBigIntAssembler, base: CodeStubAssembler);

impl ToBigIntAssembler {
    pub unsafe fn generate_to_bigint_impl(&self) {
        let context = self.parameter::<Context>(
            TypeConversionDescriptorParameterIndices::CONTEXT,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1508_VALUE.p() }),
        );
        let input = self.parameter::<Object>(
            TypeConversionDescriptorParameterIndices::Argument,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1903_VALUE.p() }),
        );
        self.return_(TNode::from_t_node_bigint(self.to_bigint(context, input)));
    }

    #[inline]
    pub unsafe fn destroy(&self) { CodeStubAssembler::destroy(self); }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        &self,
        index: TypeConversionDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<T> {
        CodeAssembler::parameter::<T>(self, index as i32, loc)
    }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) { CodeStubAssembler::construct(self, state); }
}

impl rt::Destroy for ToBigIntAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ToBigIntAssembler) { ToBigIntAssembler::destroy(&*this) }
}

impl Generate {
    pub unsafe fn ToNumber_Baseline(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = ToNumberBaselineAssembler::construct(state));
        state.set_initial_debug_information(
            c"ToNumber_Baseline".p(),
            c"../../src/builtins/builtins-conversion-gen.cc".p(),
            32,
        );
        assembler.emit_builtin_prolog(builtin::ToNumber_Baseline);
        assembler.generate_to_number_baseline_impl();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ToNumberBaselineAssembler {
    pub base: CodeStubAssembler,
}

rt::derives!(ToNumberBaselineAssembler, base: CodeStubAssembler);

impl ToNumberBaselineAssembler {
    pub unsafe fn generate_to_number_baseline_impl(&self) {
        let input = self.parameter(
            TypeConversionBaselineDescriptorParameterIndices::Argument,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_777_VALUE.p() }),
        );
        let slot = self.unchecked_parameter(TypeConversionBaselineDescriptorParameterIndices::Slot);
        let context = move || self.load_context_from_baseline();
        rt::object!(
            TypedCodeAssemblerVariable<Smi>,
            var_type_feedback = TypedCodeAssemblerVariable::<Smi>::construct::<
                { PHI_MACHINE_REPRESENTATION_OF_SMI as u8 },
            >(self.base_code_assembler.p())
        );
        let result = cast!(
            self,
            self.to_number_or_numeric(
                Ptr::to(&mut rt::scoped::<function_3<TNode<Context>>>(rt::function!(context())).0),
                input,
                var_type_feedback,
                ObjectConversion::ToNumber,
                BigIntHandling::Throw
            ),
            Numeric,
            Number
        );
        let feedback_vector = self.load_feedback_vector_from_baseline();
        self.update_feedback(var_type_feedback.value(), feedback_vector, slot);
        self.return_(TNode::from_t_node_number(result));
    }

    #[inline]
    pub unsafe fn destroy(&self) { CodeStubAssembler::destroy(self); }

    #[inline]
    pub unsafe fn parameter(
        &self,
        index: TypeConversionBaselineDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Object> {
        CodeAssembler::parameter::<Object>(self, index as i32, loc)
    }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) { CodeStubAssembler::construct(self, state); }

    #[inline]
    pub unsafe fn unchecked_parameter(
        &self,
        index: TypeConversionBaselineDescriptorParameterIndices,
    ) -> TNode<UintPtrT> {
        CodeAssembler::unchecked_parameter::<UintPtrT>(self, index as i32)
    }
}

impl rt::Destroy for ToNumberBaselineAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ToNumberBaselineAssembler) { ToNumberBaselineAssembler::destroy(&*this) }
}

impl Generate {
    pub unsafe fn ToNumeric_Baseline(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = ToNumericBaselineAssembler::construct(state));
        state.set_initial_debug_information(
            c"ToNumeric_Baseline".p(),
            c"../../src/builtins/builtins-conversion-gen.cc".p(),
            46,
        );
        assembler.emit_builtin_prolog(builtin::ToNumeric_Baseline);
        assembler.generate_to_numeric_baseline_impl();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ToNumericBaselineAssembler {
    pub base: CodeStubAssembler,
}

rt::derives!(ToNumericBaselineAssembler, base: CodeStubAssembler);

impl ToNumericBaselineAssembler {
    pub unsafe fn generate_to_numeric_baseline_impl(&self) {
        let input = self.parameter(
            TypeConversionBaselineDescriptorParameterIndices::Argument,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_2008_VALUE.p() }),
        );
        let slot = self.unchecked_parameter(TypeConversionBaselineDescriptorParameterIndices::Slot);
        let context = move || self.load_context_from_baseline();
        rt::object!(
            TypedCodeAssemblerVariable<Smi>,
            var_type_feedback = TypedCodeAssemblerVariable::<Smi>::construct::<
                { PHI_MACHINE_REPRESENTATION_OF_SMI as u8 },
            >(self.base_code_assembler.p())
        );
        let result = self.to_number_or_numeric(
            Ptr::to(&mut rt::scoped::<function_3<TNode<Context>>>(rt::function!(context())).0),
            input,
            var_type_feedback,
            ObjectConversion::ToNumeric,
            BigIntHandling::Throw,
        );
        let feedback_vector = self.load_feedback_vector_from_baseline();
        self.update_feedback(var_type_feedback.value(), feedback_vector, slot);
        self.return_(TNode::from_t_node_numeric(result));
    }

    #[inline]
    pub unsafe fn destroy(&self) { CodeStubAssembler::destroy(self); }

    #[inline]
    pub unsafe fn parameter(
        &self,
        index: TypeConversionBaselineDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Object> {
        CodeAssembler::parameter::<Object>(self, index as i32, loc)
    }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) { CodeStubAssembler::construct(self, state); }

    #[inline]
    pub unsafe fn unchecked_parameter(
        &self,
        index: TypeConversionBaselineDescriptorParameterIndices,
    ) -> TNode<UintPtrT> {
        CodeAssembler::unchecked_parameter::<UintPtrT>(self, index as i32)
    }
}

impl rt::Destroy for ToNumericBaselineAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ToNumericBaselineAssembler) { ToNumericBaselineAssembler::destroy(&*this) }
}

impl Generate {
    pub unsafe fn PlainPrimitiveToNumber(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = PlainPrimitiveToNumberAssembler::construct(state));
        state.set_initial_debug_information(
            c"PlainPrimitiveToNumber".p(),
            c"../../src/builtins/builtins-conversion-gen.cc".p(),
            60,
        );
        assembler.emit_builtin_prolog(builtin::PlainPrimitiveToNumber);
        assembler.generate_plain_primitive_to_number_impl();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PlainPrimitiveToNumberAssembler {
    pub base: CodeStubAssembler,
}

rt::derives!(PlainPrimitiveToNumberAssembler, base: CodeStubAssembler);

impl PlainPrimitiveToNumberAssembler {
    pub unsafe fn generate_plain_primitive_to_number_impl(&self) {
        let input = self.parameter(
            TypeConversionNoContextDescriptorParameterIndices::Argument,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1045_VALUE.p() }),
        );
        self.return_(TNode::from_t_node_number(self.plain_primitive_to_number(input)));
    }

    #[inline]
    pub unsafe fn destroy(&self) { CodeStubAssembler::destroy(self); }

    #[inline]
    pub unsafe fn parameter(
        &self,
        index: TypeConversionNoContextDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Object> {
        CodeAssembler::parameter::<Object>(self, index as i32, loc)
    }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) { CodeStubAssembler::construct(self, state); }
}

impl rt::Destroy for PlainPrimitiveToNumberAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut PlainPrimitiveToNumberAssembler) { PlainPrimitiveToNumberAssembler::destroy(&*this) }
}

impl Generate {
    /// Like ToNumber, but also converts BigInts.
    pub unsafe fn ToNumberConvertBigInt(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        // Like ToNumber, but also converts BigInts.
        rt::object!(assembler = ToNumberConvertBigIntAssembler::construct(state));
        state.set_initial_debug_information(
            c"ToNumberConvertBigInt".p(),
            c"../../src/builtins/builtins-conversion-gen.cc".p(),
            67,
        );
        assembler.emit_builtin_prolog(builtin::ToNumberConvertBigInt);
        assembler.generate_to_number_convert_bigint_impl();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ToNumberConvertBigIntAssembler {
    pub base: CodeStubAssembler,
}

rt::derives!(ToNumberConvertBigIntAssembler, base: CodeStubAssembler);

impl ToNumberConvertBigIntAssembler {
    pub unsafe fn generate_to_number_convert_bigint_impl(&self) {
        let context = self.parameter::<Context>(
            TypeConversionDescriptorParameterIndices::CONTEXT,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_2030_VALUE.p() }),
        );
        let input = self.parameter::<Object>(
            TypeConversionDescriptorParameterIndices::Argument,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_2082_VALUE.p() }),
        );
        self.return_(TNode::from_t_node_number(self.to_number(context, input, BigIntHandling::ConvertToNumber)));
    }

    #[inline]
    pub unsafe fn destroy(&self) { CodeStubAssembler::destroy(self); }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        &self,
        index: TypeConversionDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<T> {
        // Like ToNumber, but also converts BigInts.
        CodeAssembler::parameter::<T>(self, index as i32, loc)
    }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) {
        CodeStubAssembler::construct(self, state);
        // Like ToNumber, but also converts BigInts.
    }
}

impl rt::Destroy for ToNumberConvertBigIntAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ToNumberConvertBigIntAssembler) { ToNumberConvertBigIntAssembler::destroy(&*this) }
}

impl Generate {
    pub unsafe fn ToBigIntConvertNumber(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = ToBigIntConvertNumberAssembler::construct(state));
        state.set_initial_debug_information(
            c"ToBigIntConvertNumber".p(),
            c"../../src/builtins/builtins-conversion-gen.cc".p(),
            74,
        );
        assembler.emit_builtin_prolog(builtin::ToBigIntConvertNumber);
        assembler.generate_to_bigint_convert_number_impl();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ToBigIntConvertNumberAssembler {
    pub base: CodeStubAssembler,
}

rt::derives!(ToBigIntConvertNumberAssembler, base: CodeStubAssembler);

impl ToBigIntConvertNumberAssembler {
    pub unsafe fn generate_to_bigint_convert_number_impl(&self) {
        let context = self.parameter::<Context>(
            TypeConversionDescriptorParameterIndices::CONTEXT,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_756_VALUE.p() }),
        );
        let input = self.parameter::<Object>(
            TypeConversionDescriptorParameterIndices::Argument,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_863_VALUE.p() }),
        );
        self.return_(TNode::from_t_node_bigint(self.to_bigint_convert_number(context, input)));
    }

    #[inline]
    pub unsafe fn destroy(&self) { CodeStubAssembler::destroy(self); }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        &self,
        index: TypeConversionDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<T> {
        CodeAssembler::parameter::<T>(self, index as i32, loc)
    }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) { CodeStubAssembler::construct(self, state); }
}

impl rt::Destroy for ToBigIntConvertNumberAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ToBigIntConvertNumberAssembler) { ToBigIntConvertNumberAssembler::destroy(&*this) }
}

impl Generate {
    /// ES6 section 7.1.2 ToBoolean ( argument )
    /// Requires parameter on stack so that it can be used as a continuation from a
    /// LAZY deopt.
    pub unsafe fn ToBooleanLazyDeoptContinuation(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        // ES6 section 7.1.2 ToBoolean ( argument )
        // Requires parameter on stack so that it can be used as a continuation from a
        // LAZY deopt.
        rt::object!(assembler = ToBooleanLazyDeoptContinuationAssembler::construct(state));
        state.set_initial_debug_information(
            c"ToBooleanLazyDeoptContinuation".p(),
            c"../../src/builtins/builtins-conversion-gen.cc".p(),
            84,
        );
        assembler.emit_builtin_prolog(builtin::ToBooleanLazyDeoptContinuation);
        assembler.generate_to_boolean_lazy_deopt_continuation_impl();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ToBooleanLazyDeoptContinuationAssembler {
    pub base: CodeStubAssembler,
}

rt::derives!(ToBooleanLazyDeoptContinuationAssembler, base: CodeStubAssembler);

impl ToBooleanLazyDeoptContinuationAssembler {
    pub unsafe fn generate_to_boolean_lazy_deopt_continuation_impl(&self) {
        let value = self.parameter(
            SingleParameterOnStackDescriptorParameterIndices::Argument,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_994_VALUE.p() }),
        );
        rt::object!(
            return_true =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            return_false =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        self.branch_if_to_boolean_is_true(value, return_true, return_false);
        self.bind(return_true);
        self.return_(TNode::from_t_node_true_read_only(self.true_constant()));
        self.bind(return_false);
        self.return_(TNode::from_t_node_false_read_only(self.false_constant()));
    }

    #[inline]
    pub unsafe fn destroy(&self) { CodeStubAssembler::destroy(self); }

    #[inline]
    pub unsafe fn parameter(
        &self,
        index: SingleParameterOnStackDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Object> {
        // ES6 section 7.1.2 ToBoolean ( argument )
        // Requires parameter on stack so that it can be used as a continuation from a
        // LAZY deopt.
        CodeAssembler::parameter::<Object>(self, index as i32, loc)
    }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) {
        CodeStubAssembler::construct(self, state);
        // ES6 section 7.1.2 ToBoolean ( argument )
        // Requires parameter on stack so that it can be used as a continuation from a
        // LAZY deopt.
    }
}

impl rt::Destroy for ToBooleanLazyDeoptContinuationAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ToBooleanLazyDeoptContinuationAssembler) {
        ToBooleanLazyDeoptContinuationAssembler::destroy(&*this)
    }
}

impl Generate {
    pub unsafe fn MathClz32Continuation(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = MathClz32ContinuationAssembler::construct(state));
        state.set_initial_debug_information(
            c"MathClz32Continuation".p(),
            c"../../src/builtins/builtins-conversion-gen.cc".p(),
            97,
        );
        assembler.emit_builtin_prolog(builtin::MathClz32Continuation);
        assembler.generate_math_clz32_continuation_impl();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MathClz32ContinuationAssembler {
    pub base: CodeStubAssembler,
}

rt::derives!(MathClz32ContinuationAssembler, base: CodeStubAssembler);

impl MathClz32ContinuationAssembler {
    pub unsafe fn generate_math_clz32_continuation_impl(&self) {
        let input = self.parameter(
            SingleParameterOnStackDescriptorParameterIndices::Argument,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1075_VALUE.p() }),
        );
        self.return_(TNode::from_t_node_number(
            self.change_int32_to_tagged_no_overflow(self.number_to_math_clz32(input)),
        ));
    }

    #[inline]
    pub unsafe fn destroy(&self) { CodeStubAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) { CodeStubAssembler::construct(self, state); }

    #[inline]
    pub unsafe fn parameter(
        &self,
        index: SingleParameterOnStackDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Number> {
        CodeAssembler::parameter::<Number>(self, index as i32, loc)
    }
}

impl rt::Destroy for MathClz32ContinuationAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut MathClz32ContinuationAssembler) { MathClz32ContinuationAssembler::destroy(&*this) }
}

impl Generate {
    /// Requires parameter on stack so that it can be used as a continuation from a
    /// LAZY deopt.
    pub unsafe fn MathRoundContinuation(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        // Requires parameter on stack so that it can be used as a continuation from a
        // LAZY deopt.
        rt::object!(assembler = MathRoundContinuationAssembler::construct(state));
        state.set_initial_debug_information(
            c"MathRoundContinuation".p(),
            c"../../src/builtins/builtins-conversion-gen.cc".p(),
            104,
        );
        assembler.emit_builtin_prolog(builtin::MathRoundContinuation);
        assembler.generate_math_round_continuation_impl();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MathRoundContinuationAssembler {
    pub base: CodeStubAssembler,
}

rt::derives!(MathRoundContinuationAssembler, base: CodeStubAssembler);

impl MathRoundContinuationAssembler {
    pub unsafe fn generate_math_round_continuation_impl(&self) {
        let value = self.parameter(
            SingleParameterOnStackDescriptorParameterIndices::Argument,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1029_VALUE.p() }),
        );
        self.return_(TNode::from_t_node_number(
            self.change_float64_to_tagged(self.float64_round(self.change_number_to_float64(value))),
        ));
    }

    #[inline]
    pub unsafe fn destroy(&self) { CodeStubAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) {
        CodeStubAssembler::construct(self, state);
        // Requires parameter on stack so that it can be used as a continuation from a
        // LAZY deopt.
    }

    #[inline]
    pub unsafe fn parameter(
        &self,
        index: SingleParameterOnStackDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Number> {
        // Requires parameter on stack so that it can be used as a continuation from a
        // LAZY deopt.
        CodeAssembler::parameter::<Number>(self, index as i32, loc)
    }
}

impl rt::Destroy for MathRoundContinuationAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut MathRoundContinuationAssembler) { MathRoundContinuationAssembler::destroy(&*this) }
}

impl Generate {
    /// Requires parameter on stack so that it can be used as a continuation from a
    /// LAZY deopt.
    pub unsafe fn MathFloorContinuation(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        // Requires parameter on stack so that it can be used as a continuation from a
        // LAZY deopt.
        rt::object!(assembler = MathFloorContinuationAssembler::construct(state));
        state.set_initial_debug_information(
            c"MathFloorContinuation".p(),
            c"../../src/builtins/builtins-conversion-gen.cc".p(),
            111,
        );
        assembler.emit_builtin_prolog(builtin::MathFloorContinuation);
        assembler.generate_math_floor_continuation_impl();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MathFloorContinuationAssembler {
    pub base: CodeStubAssembler,
}

rt::derives!(MathFloorContinuationAssembler, base: CodeStubAssembler);

impl MathFloorContinuationAssembler {
    pub unsafe fn generate_math_floor_continuation_impl(&self) {
        let value = self.parameter(
            SingleParameterOnStackDescriptorParameterIndices::Argument,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1423_VALUE.p() }),
        );
        self.return_(TNode::from_t_node_number(
            self.change_float64_to_tagged(self.float64_floor(self.change_number_to_float64(value))),
        ));
    }

    #[inline]
    pub unsafe fn destroy(&self) { CodeStubAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) {
        CodeStubAssembler::construct(self, state);
        // Requires parameter on stack so that it can be used as a continuation from a
        // LAZY deopt.
    }

    #[inline]
    pub unsafe fn parameter(
        &self,
        index: SingleParameterOnStackDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Number> {
        // Requires parameter on stack so that it can be used as a continuation from a
        // LAZY deopt.
        CodeAssembler::parameter::<Number>(self, index as i32, loc)
    }
}

impl rt::Destroy for MathFloorContinuationAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut MathFloorContinuationAssembler) { MathFloorContinuationAssembler::destroy(&*this) }
}

impl Generate {
    /// Requires parameter on stack so that it can be used as a continuation from a
    /// LAZY deopt.
    pub unsafe fn MathCeilContinuation(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        // Requires parameter on stack so that it can be used as a continuation from a
        // LAZY deopt.
        rt::object!(assembler = MathCeilContinuationAssembler::construct(state));
        state.set_initial_debug_information(
            c"MathCeilContinuation".p(),
            c"../../src/builtins/builtins-conversion-gen.cc".p(),
            118,
        );
        assembler.emit_builtin_prolog(builtin::MathCeilContinuation);
        assembler.generate_math_ceil_continuation_impl();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MathCeilContinuationAssembler {
    pub base: CodeStubAssembler,
}

rt::derives!(MathCeilContinuationAssembler, base: CodeStubAssembler);

impl MathCeilContinuationAssembler {
    pub unsafe fn generate_math_ceil_continuation_impl(&self) {
        let value = self.parameter(
            SingleParameterOnStackDescriptorParameterIndices::Argument,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_274_VALUE.p() }),
        );
        self.return_(TNode::from_t_node_number(
            self.change_float64_to_tagged(self.float64_ceil(self.change_number_to_float64(value))),
        ));
    }

    #[inline]
    pub unsafe fn destroy(&self) { CodeStubAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) {
        CodeStubAssembler::construct(self, state);
        // Requires parameter on stack so that it can be used as a continuation from a
        // LAZY deopt.
    }

    #[inline]
    pub unsafe fn parameter(
        &self,
        index: SingleParameterOnStackDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Number> {
        // Requires parameter on stack so that it can be used as a continuation from a
        // LAZY deopt.
        CodeAssembler::parameter::<Number>(self, index as i32, loc)
    }
}

impl rt::Destroy for MathCeilContinuationAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut MathCeilContinuationAssembler) { MathCeilContinuationAssembler::destroy(&*this) }
}

impl Generate {
    /// ES6 section 12.5.5 typeof operator
    pub unsafe fn Typeof(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        // ES6 section 12.5.5 typeof operator
        rt::object!(assembler = TypeofAssembler::construct(state));
        state.set_initial_debug_information(c"Typeof".p(), c"../../src/builtins/builtins-conversion-gen.cc".p(), 124);
        assembler.emit_builtin_prolog(builtin::Typeof);
        assembler.generate_typeof_impl();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypeofAssembler {
    pub base: CodeStubAssembler,
}

rt::derives!(TypeofAssembler, base: CodeStubAssembler);

impl TypeofAssembler {
    pub unsafe fn generate_typeof_impl(&self) {
        let object = self.parameter(
            TypeofDescriptorParameterIndices::Object,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_571_VALUE.p() }),
        );
        self.return_(TNode::from_t_node_string(self.typeof_(object, optional_3::new(), optional_3::new())));
    }

    #[inline]
    pub unsafe fn destroy(&self) { CodeStubAssembler::destroy(self); }

    #[inline]
    pub unsafe fn parameter(&self, index: TypeofDescriptorParameterIndices, loc: SourceLocation) -> TNode<Object> {
        // ES6 section 12.5.5 typeof operator
        CodeAssembler::parameter::<Object>(self, index as i32, loc)
    }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) {
        CodeStubAssembler::construct(self, state);
        // ES6 section 12.5.5 typeof operator
    }
}

impl rt::Destroy for TypeofAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut TypeofAssembler) { TypeofAssembler::destroy(&*this) }
}

impl Generate {
    pub unsafe fn Typeof_Baseline(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = TypeofBaselineAssembler::construct(state));
        state.set_initial_debug_information(
            c"Typeof_Baseline".p(),
            c"../../src/builtins/builtins-conversion-gen.cc".p(),
            130,
        );
        assembler.emit_builtin_prolog(builtin::Typeof_Baseline);
        assembler.generate_typeof_baseline_impl();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypeofBaselineAssembler {
    pub base: CodeStubAssembler,
}

rt::derives!(TypeofBaselineAssembler, base: CodeStubAssembler);

impl TypeofBaselineAssembler {
    pub unsafe fn generate_typeof_baseline_impl(&self) {
        let object = self.parameter(
            UnaryOpBaselineDescriptorParameterIndices::Value,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_585_VALUE.p() }),
        );
        let slot = self.unchecked_parameter(UnaryOpBaselineDescriptorParameterIndices::Slot);
        let feedback_vector = self.load_feedback_vector_from_baseline();
        self.return_(TNode::from_t_node_string(self.typeof_(
            object,
            optional_3::from_value_2(slot),
            optional_3::from_value_3::<_, FeedbackVector>(feedback_vector),
        )));
    }

    #[inline]
    pub unsafe fn destroy(&self) { CodeStubAssembler::destroy(self); }

    #[inline]
    pub unsafe fn parameter(
        &self,
        index: UnaryOpBaselineDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Object> {
        CodeAssembler::parameter::<Object>(self, index as i32, loc)
    }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) { CodeStubAssembler::construct(self, state); }

    #[inline]
    pub unsafe fn unchecked_parameter(&self, index: UnaryOpBaselineDescriptorParameterIndices) -> TNode<UintPtrT> {
        CodeAssembler::unchecked_parameter::<UintPtrT>(self, index as i32)
    }
}

impl rt::Destroy for TypeofBaselineAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut TypeofBaselineAssembler) { TypeofBaselineAssembler::destroy(&*this) }
}
