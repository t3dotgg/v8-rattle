// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/builtins/builtins-number-gen.cc

use crate::builtin_definitions::builtin;
use crate::include::v8_source_location::SourceLocation;
use crate::lib::functional::{__policy_storage, function, function_2, function_3};
use crate::lib::source_location::source_location;
use crate::src::builtins::builtins::Generate;
use crate::src::builtins::builtins_array_gen::Parameter;
use crate::src::builtins::copies::lib::source_location::{
    SOURCE_LOCATION_IMPL_1000_VALUE, SOURCE_LOCATION_IMPL_1009_VALUE, SOURCE_LOCATION_IMPL_1011_VALUE,
    SOURCE_LOCATION_IMPL_1016_VALUE, SOURCE_LOCATION_IMPL_1026_VALUE, SOURCE_LOCATION_IMPL_1033_VALUE,
    SOURCE_LOCATION_IMPL_1036_VALUE, SOURCE_LOCATION_IMPL_1037_VALUE, SOURCE_LOCATION_IMPL_1059_VALUE,
    SOURCE_LOCATION_IMPL_1061_VALUE, SOURCE_LOCATION_IMPL_1079_VALUE, SOURCE_LOCATION_IMPL_1101_VALUE,
    SOURCE_LOCATION_IMPL_1124_VALUE, SOURCE_LOCATION_IMPL_1133_VALUE, SOURCE_LOCATION_IMPL_1152_VALUE,
    SOURCE_LOCATION_IMPL_1168_VALUE, SOURCE_LOCATION_IMPL_1169_VALUE, SOURCE_LOCATION_IMPL_117_VALUE,
    SOURCE_LOCATION_IMPL_1187_VALUE, SOURCE_LOCATION_IMPL_1194_VALUE, SOURCE_LOCATION_IMPL_1199_VALUE,
    SOURCE_LOCATION_IMPL_1215_VALUE, SOURCE_LOCATION_IMPL_1235_VALUE, SOURCE_LOCATION_IMPL_1262_VALUE,
    SOURCE_LOCATION_IMPL_1286_VALUE, SOURCE_LOCATION_IMPL_1288_VALUE, SOURCE_LOCATION_IMPL_1293_VALUE,
    SOURCE_LOCATION_IMPL_1300_VALUE, SOURCE_LOCATION_IMPL_1302_VALUE, SOURCE_LOCATION_IMPL_1317_VALUE,
    SOURCE_LOCATION_IMPL_1320_VALUE, SOURCE_LOCATION_IMPL_1342_VALUE, SOURCE_LOCATION_IMPL_1349_VALUE,
    SOURCE_LOCATION_IMPL_1377_VALUE, SOURCE_LOCATION_IMPL_1391_VALUE, SOURCE_LOCATION_IMPL_13_VALUE,
    SOURCE_LOCATION_IMPL_1411_VALUE, SOURCE_LOCATION_IMPL_1413_VALUE, SOURCE_LOCATION_IMPL_1420_VALUE,
    SOURCE_LOCATION_IMPL_1429_VALUE, SOURCE_LOCATION_IMPL_1442_VALUE, SOURCE_LOCATION_IMPL_1444_VALUE,
    SOURCE_LOCATION_IMPL_1468_VALUE, SOURCE_LOCATION_IMPL_1475_VALUE, SOURCE_LOCATION_IMPL_1484_VALUE,
    SOURCE_LOCATION_IMPL_1489_VALUE, SOURCE_LOCATION_IMPL_1493_VALUE, SOURCE_LOCATION_IMPL_1499_VALUE,
    SOURCE_LOCATION_IMPL_1515_VALUE, SOURCE_LOCATION_IMPL_1535_VALUE, SOURCE_LOCATION_IMPL_1548_VALUE,
    SOURCE_LOCATION_IMPL_1557_VALUE, SOURCE_LOCATION_IMPL_1565_VALUE, SOURCE_LOCATION_IMPL_1566_VALUE,
    SOURCE_LOCATION_IMPL_1568_VALUE, SOURCE_LOCATION_IMPL_1587_VALUE, SOURCE_LOCATION_IMPL_1592_VALUE,
    SOURCE_LOCATION_IMPL_1603_VALUE, SOURCE_LOCATION_IMPL_1608_VALUE, SOURCE_LOCATION_IMPL_1613_VALUE,
    SOURCE_LOCATION_IMPL_1628_VALUE, SOURCE_LOCATION_IMPL_1640_VALUE, SOURCE_LOCATION_IMPL_1646_VALUE,
    SOURCE_LOCATION_IMPL_1653_VALUE, SOURCE_LOCATION_IMPL_1654_VALUE, SOURCE_LOCATION_IMPL_1668_VALUE,
    SOURCE_LOCATION_IMPL_1671_VALUE, SOURCE_LOCATION_IMPL_1676_VALUE, SOURCE_LOCATION_IMPL_1683_VALUE,
    SOURCE_LOCATION_IMPL_1689_VALUE, SOURCE_LOCATION_IMPL_168_VALUE, SOURCE_LOCATION_IMPL_1692_VALUE,
    SOURCE_LOCATION_IMPL_1727_VALUE, SOURCE_LOCATION_IMPL_1757_VALUE, SOURCE_LOCATION_IMPL_1777_VALUE,
    SOURCE_LOCATION_IMPL_1778_VALUE, SOURCE_LOCATION_IMPL_1797_VALUE, SOURCE_LOCATION_IMPL_1799_VALUE,
    SOURCE_LOCATION_IMPL_179_VALUE, SOURCE_LOCATION_IMPL_1808_VALUE, SOURCE_LOCATION_IMPL_1815_VALUE,
    SOURCE_LOCATION_IMPL_1823_VALUE, SOURCE_LOCATION_IMPL_1830_VALUE, SOURCE_LOCATION_IMPL_1831_VALUE,
    SOURCE_LOCATION_IMPL_1858_VALUE, SOURCE_LOCATION_IMPL_1860_VALUE, SOURCE_LOCATION_IMPL_186_VALUE,
    SOURCE_LOCATION_IMPL_1871_VALUE, SOURCE_LOCATION_IMPL_1893_VALUE, SOURCE_LOCATION_IMPL_1907_VALUE,
    SOURCE_LOCATION_IMPL_190_VALUE, SOURCE_LOCATION_IMPL_1918_VALUE, SOURCE_LOCATION_IMPL_1926_VALUE,
    SOURCE_LOCATION_IMPL_1940_VALUE, SOURCE_LOCATION_IMPL_1945_VALUE, SOURCE_LOCATION_IMPL_1946_VALUE,
    SOURCE_LOCATION_IMPL_1954_VALUE, SOURCE_LOCATION_IMPL_195_VALUE, SOURCE_LOCATION_IMPL_1971_VALUE,
    SOURCE_LOCATION_IMPL_1983_VALUE, SOURCE_LOCATION_IMPL_2013_VALUE, SOURCE_LOCATION_IMPL_2023_VALUE,
    SOURCE_LOCATION_IMPL_2041_VALUE, SOURCE_LOCATION_IMPL_2043_VALUE, SOURCE_LOCATION_IMPL_2066_VALUE,
    SOURCE_LOCATION_IMPL_2078_VALUE, SOURCE_LOCATION_IMPL_2094_VALUE, SOURCE_LOCATION_IMPL_2097_VALUE,
    SOURCE_LOCATION_IMPL_2099_VALUE, SOURCE_LOCATION_IMPL_2101_VALUE, SOURCE_LOCATION_IMPL_2103_VALUE,
    SOURCE_LOCATION_IMPL_2106_VALUE, SOURCE_LOCATION_IMPL_224_VALUE, SOURCE_LOCATION_IMPL_230_VALUE,
    SOURCE_LOCATION_IMPL_237_VALUE, SOURCE_LOCATION_IMPL_255_VALUE, SOURCE_LOCATION_IMPL_257_VALUE,
    SOURCE_LOCATION_IMPL_260_VALUE, SOURCE_LOCATION_IMPL_282_VALUE, SOURCE_LOCATION_IMPL_28_VALUE,
    SOURCE_LOCATION_IMPL_312_VALUE, SOURCE_LOCATION_IMPL_323_VALUE, SOURCE_LOCATION_IMPL_324_VALUE,
    SOURCE_LOCATION_IMPL_334_VALUE, SOURCE_LOCATION_IMPL_336_VALUE, SOURCE_LOCATION_IMPL_338_VALUE,
    SOURCE_LOCATION_IMPL_341_VALUE, SOURCE_LOCATION_IMPL_357_VALUE, SOURCE_LOCATION_IMPL_371_VALUE,
    SOURCE_LOCATION_IMPL_38_VALUE, SOURCE_LOCATION_IMPL_398_VALUE, SOURCE_LOCATION_IMPL_3_VALUE,
    SOURCE_LOCATION_IMPL_419_VALUE, SOURCE_LOCATION_IMPL_431_VALUE, SOURCE_LOCATION_IMPL_432_VALUE,
    SOURCE_LOCATION_IMPL_437_VALUE, SOURCE_LOCATION_IMPL_43_VALUE, SOURCE_LOCATION_IMPL_448_VALUE,
    SOURCE_LOCATION_IMPL_494_VALUE, SOURCE_LOCATION_IMPL_49_VALUE, SOURCE_LOCATION_IMPL_514_VALUE,
    SOURCE_LOCATION_IMPL_517_VALUE, SOURCE_LOCATION_IMPL_519_VALUE, SOURCE_LOCATION_IMPL_528_VALUE,
    SOURCE_LOCATION_IMPL_543_VALUE, SOURCE_LOCATION_IMPL_553_VALUE, SOURCE_LOCATION_IMPL_563_VALUE,
    SOURCE_LOCATION_IMPL_567_VALUE, SOURCE_LOCATION_IMPL_582_VALUE, SOURCE_LOCATION_IMPL_583_VALUE,
    SOURCE_LOCATION_IMPL_600_VALUE, SOURCE_LOCATION_IMPL_609_VALUE, SOURCE_LOCATION_IMPL_617_VALUE,
    SOURCE_LOCATION_IMPL_628_VALUE, SOURCE_LOCATION_IMPL_637_VALUE, SOURCE_LOCATION_IMPL_645_VALUE,
    SOURCE_LOCATION_IMPL_649_VALUE, SOURCE_LOCATION_IMPL_654_VALUE, SOURCE_LOCATION_IMPL_681_VALUE,
    SOURCE_LOCATION_IMPL_715_VALUE, SOURCE_LOCATION_IMPL_725_VALUE, SOURCE_LOCATION_IMPL_731_VALUE,
    SOURCE_LOCATION_IMPL_735_VALUE, SOURCE_LOCATION_IMPL_743_VALUE, SOURCE_LOCATION_IMPL_748_VALUE,
    SOURCE_LOCATION_IMPL_752_VALUE, SOURCE_LOCATION_IMPL_788_VALUE, SOURCE_LOCATION_IMPL_796_VALUE,
    SOURCE_LOCATION_IMPL_797_VALUE, SOURCE_LOCATION_IMPL_818_VALUE, SOURCE_LOCATION_IMPL_894_VALUE,
    SOURCE_LOCATION_IMPL_918_VALUE, SOURCE_LOCATION_IMPL_937_VALUE, SOURCE_LOCATION_IMPL_939_VALUE,
    SOURCE_LOCATION_IMPL_953_VALUE, SOURCE_LOCATION_IMPL_970_VALUE, SOURCE_LOCATION_IMPL_983_VALUE,
    SOURCE_LOCATION_IMPL_988_VALUE, SOURCE_LOCATION_IMPL_VALUE,
};
use crate::src::builtins::copies::src::codegen::tnode::PHI_MACHINE_REPRESENTATION_OF_SMI;
use crate::src::codegen::code_stub_assembler::{CodeStubAssembler, EmbeddedFeedbackTraitsCompareOperationFeedback};
use crate::src::codegen::interface_descriptors::{
    AddStringConstantInternalizeTrampolineDescriptorParameterIndices,
    AddStringConstantInternalizeWithVectorDescriptorParameterIndices,
    BinaryOpAndTryPatchCodeDescriptorParameterIndices, BinaryOpBaselineDescriptorParameterIndices,
    BinaryOpWithEmbeddedFeedbackDescriptorParameterIndices,
    BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices, BinaryOpWithFeedbackDescriptorParameterIndices,
    CompareAndTryPatchCodeDescriptorParameterIndices, CompareWithEmbeddedFeedbackDescriptorParameterIndices,
    CompareWithEmbeddedFeedbackOffsetDescriptorParameterIndices, UnaryOpAndTryPatchCodeDescriptorParameterIndices,
    UnaryOpWithEmbeddedFeedbackDescriptorParameterIndices, UnaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices,
};
use crate::src::codegen::tnode::{BoolT, Int32T, IntPtrT, PHI_MACHINE_REPRESENTATION_OF_OBJECT, TNode, UintPtrT};
use crate::src::common::globals::{
    BinaryOperationFeedbackTypeIndex, CompareOperationFeedbackType, CompareOperationFeedbackTypeIndex,
};
use crate::src::common::operation::Operation;
use crate::src::compiler::code_assembler::{
    CodeAssembler, CodeAssemblerLabel, CodeAssemblerLabelType, CodeAssemblerState, ScopedExceptionHandler,
    TypedCodeAssemblerVariable,
};
use crate::src::ic::binary_op_assembler::BinaryOpAssembler;
use crate::src::ic::unary_op_assembler::UnaryOpAssembler;
use crate::src::objects::bytecode_array::BytecodeArray;
use crate::src::objects::contexts::Context;
use crate::src::objects::feedback_vector::{FeedbackVector, UpdateFeedbackMode};
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::objects::Object;
use crate::src::objects::oddball::Boolean;
use crate::src::objects::smi::Smi;
use crate::src::objects::string::String;
use crate::src::runtime::runtime::FunctionId;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AddLhsIsStringConstantInternalizeWithFeedbackAssembler {
    pub base: CodeStubAssembler,
}

rt::derives!(AddLhsIsStringConstantInternalizeWithFeedbackAssembler, base: CodeStubAssembler);

impl AddLhsIsStringConstantInternalizeWithFeedbackAssembler {
    pub unsafe fn generate_add_lhs_is_string_constant_internalize_with_feedback_impl(&self) {
        let lhs = self.parameter::<Object>(
            BinaryOpWithFeedbackDescriptorParameterIndices::Left,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1033_VALUE.p() }),
        );
        let rhs = self.parameter::<Object>(
            BinaryOpWithFeedbackDescriptorParameterIndices::Right,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1033_VALUE.p() }),
        );
        let context = self.parameter::<Context>(
            BinaryOpWithFeedbackDescriptorParameterIndices::CONTEXT,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1033_VALUE.p() }),
        );
        let mut feedback_vector = self.parameter::<FeedbackVector>(
            BinaryOpWithFeedbackDescriptorParameterIndices::FeedbackVector,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1033_VALUE.p() }),
        );
        let slot = self.unchecked_parameter(BinaryOpWithFeedbackDescriptorParameterIndices::Slot);
        rt::object!(binop_asm = BinaryOpAssembler::construct(self.state()));
        let result: TNode<Object> = {
            rt::scoped!(function_3<TNode<Context>>, t = rt::function!(move || context));
            rt::object!(
                function_3<TNode<HeapObject>>,
                t_2 = function_3::<TNode<HeapObject>>::construct::<
                    GenerateAddLhsIsStringConstantInternalizeWithFeedbackImplClosure,
                >(GenerateAddLhsIsStringConstantInternalizeWithFeedbackImplClosure {
                    feedback_vector: feedback_vector.p()
                })
            );
            binop_asm.generate_add_lhs_is_string_constant_internalize_with_feedback(
                t.p(),
                lhs,
                rhs,
                slot,
                t_2,
                UpdateFeedbackMode::GuaranteedFeedback,
                false,
            )
        };
        self.return_(result);
    }

    #[inline]
    pub unsafe fn destroy(&self) { CodeStubAssembler::destroy(self); }
}

impl Generate {
    pub unsafe fn Add_LhsIsStringConstant_Internalize_WithFeedback(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = AddLhsIsStringConstantInternalizeWithFeedbackAssembler::construct(state));
        state.set_initial_debug_information(
            c"Add_LhsIsStringConstant_Internalize_WithFeedback".p(),
            c"../../src/builtins/builtins-number-gen.cc".p(),
            37,
        );
        assembler.emit_builtin_prolog(builtin::Add_LhsIsStringConstant_Internalize_WithFeedback);
        assembler.generate_add_lhs_is_string_constant_internalize_with_feedback_impl();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GenerateAddLhsIsStringConstantInternalizeWithFeedbackImplClosure {
    pub feedback_vector: Ptr<TNode<FeedbackVector>>,
}

impl GenerateAddLhsIsStringConstantInternalizeWithFeedbackImplClosure {
    #[inline]
    pub unsafe fn call(&self) -> TNode<FeedbackVector> { *self.feedback_vector }
}

impl AddLhsIsStringConstantInternalizeWithFeedbackAssembler {
    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) { CodeStubAssembler::construct(self, state); }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        &self,
        index: BinaryOpWithFeedbackDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<T> {
        CodeAssembler::parameter::<T>(self, index as i32, loc)
    }

    #[inline]
    pub unsafe fn unchecked_parameter(&self, index: BinaryOpWithFeedbackDescriptorParameterIndices) -> TNode<UintPtrT> {
        CodeAssembler::unchecked_parameter::<UintPtrT>(self, index as i32)
    }
}

impl rt::Destroy for AddLhsIsStringConstantInternalizeWithFeedbackAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut AddLhsIsStringConstantInternalizeWithFeedbackAssembler) {
        AddLhsIsStringConstantInternalizeWithFeedbackAssembler::destroy(&*this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AddRhsIsStringConstantInternalizeWithFeedbackAssembler {
    pub base: CodeStubAssembler,
}

rt::derives!(AddRhsIsStringConstantInternalizeWithFeedbackAssembler, base: CodeStubAssembler);

impl AddRhsIsStringConstantInternalizeWithFeedbackAssembler {
    pub unsafe fn generate_add_rhs_is_string_constant_internalize_with_feedback_impl(&self) {
        let lhs = self.parameter::<Object>(
            BinaryOpWithFeedbackDescriptorParameterIndices::Left,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1683_VALUE.p() }),
        );
        let rhs = self.parameter::<Object>(
            BinaryOpWithFeedbackDescriptorParameterIndices::Right,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1683_VALUE.p() }),
        );
        let context = self.parameter::<Context>(
            BinaryOpWithFeedbackDescriptorParameterIndices::CONTEXT,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1683_VALUE.p() }),
        );
        let mut feedback_vector = self.parameter::<FeedbackVector>(
            BinaryOpWithFeedbackDescriptorParameterIndices::FeedbackVector,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1683_VALUE.p() }),
        );
        let slot = self.unchecked_parameter(BinaryOpWithFeedbackDescriptorParameterIndices::Slot);
        rt::object!(binop_asm = BinaryOpAssembler::construct(self.state()));
        let result: TNode<Object> = {
            rt::scoped!(function_3<TNode<Context>>, t = rt::function!(move || context));
            rt::object!(
                function_3<TNode<HeapObject>>,
                t_2 = function_3::<TNode<HeapObject>>::construct::<
                    GenerateAddRhsIsStringConstantInternalizeWithFeedbackImplClosure,
                >(GenerateAddRhsIsStringConstantInternalizeWithFeedbackImplClosure {
                    feedback_vector: feedback_vector.p()
                })
            );
            binop_asm.generate_add_rhs_is_string_constant_internalize_with_feedback(
                t.p(),
                lhs,
                rhs,
                slot,
                t_2,
                UpdateFeedbackMode::GuaranteedFeedback,
                false,
            )
        };
        self.return_(result);
    }

    #[inline]
    pub unsafe fn destroy(&self) { CodeStubAssembler::destroy(self); }
}

impl Generate {
    pub unsafe fn Add_RhsIsStringConstant_Internalize_WithFeedback(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = AddRhsIsStringConstantInternalizeWithFeedbackAssembler::construct(state));
        state.set_initial_debug_information(
            c"Add_RhsIsStringConstant_Internalize_WithFeedback".p(),
            c"../../src/builtins/builtins-number-gen.cc".p(),
            39,
        );
        assembler.emit_builtin_prolog(builtin::Add_RhsIsStringConstant_Internalize_WithFeedback);
        assembler.generate_add_rhs_is_string_constant_internalize_with_feedback_impl();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GenerateAddRhsIsStringConstantInternalizeWithFeedbackImplClosure {
    pub feedback_vector: Ptr<TNode<FeedbackVector>>,
}

impl GenerateAddRhsIsStringConstantInternalizeWithFeedbackImplClosure {
    #[inline]
    pub unsafe fn call(&self) -> TNode<FeedbackVector> { *self.feedback_vector }
}

impl AddRhsIsStringConstantInternalizeWithFeedbackAssembler {
    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) { CodeStubAssembler::construct(self, state); }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        &self,
        index: BinaryOpWithFeedbackDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<T> {
        CodeAssembler::parameter::<T>(self, index as i32, loc)
    }

    #[inline]
    pub unsafe fn unchecked_parameter(&self, index: BinaryOpWithFeedbackDescriptorParameterIndices) -> TNode<UintPtrT> {
        CodeAssembler::unchecked_parameter::<UintPtrT>(self, index as i32)
    }
}

impl rt::Destroy for AddRhsIsStringConstantInternalizeWithFeedbackAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut AddRhsIsStringConstantInternalizeWithFeedbackAssembler) {
        AddRhsIsStringConstantInternalizeWithFeedbackAssembler::destroy(&*this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AddLhsIsStringConstantInternalizeBaselineAssembler {
    pub base: CodeStubAssembler,
}

rt::derives!(AddLhsIsStringConstantInternalizeBaselineAssembler, base: CodeStubAssembler);

impl AddLhsIsStringConstantInternalizeBaselineAssembler {
    pub unsafe fn generate_add_lhs_is_string_constant_internalize_baseline_impl(&self) {
        let lhs = self.parameter(
            BinaryOpBaselineDescriptorParameterIndices::Left,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_282_VALUE.p() }),
        );
        let rhs = self.parameter(
            BinaryOpBaselineDescriptorParameterIndices::Right,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_282_VALUE.p() }),
        );
        let slot = self.unchecked_parameter(BinaryOpBaselineDescriptorParameterIndices::Slot);
        rt::object!(binop_asm = BinaryOpAssembler::construct(self.state()));
        let result: TNode<Object> = {
            rt::scoped!(function_3<TNode<Context>>, t = rt::function!(move || self.load_context_from_baseline()));
            rt::object!(
                function_3<TNode<HeapObject>>,
                t_2 = function_3::<TNode<HeapObject>>::construct::<
                    GenerateAddLhsIsStringConstantInternalizeBaselineImplClosure,
                >(GenerateAddLhsIsStringConstantInternalizeBaselineImplClosure {
                    this_: self.p()
                })
            );
            binop_asm.generate_add_lhs_is_string_constant_internalize_with_feedback(
                t.p(),
                lhs,
                rhs,
                slot,
                t_2,
                UpdateFeedbackMode::GuaranteedFeedback,
                false,
            )
        };
        self.return_(result);
    }

    #[inline]
    pub unsafe fn destroy(&self) { CodeStubAssembler::destroy(self); }
}

impl Generate {
    pub unsafe fn Add_LhsIsStringConstant_Internalize_Baseline(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = AddLhsIsStringConstantInternalizeBaselineAssembler::construct(state));
        state.set_initial_debug_information(
            c"Add_LhsIsStringConstant_Internalize_Baseline".p(),
            c"../../src/builtins/builtins-number-gen.cc".p(),
            57,
        );
        assembler.emit_builtin_prolog(builtin::Add_LhsIsStringConstant_Internalize_Baseline);
        assembler.generate_add_lhs_is_string_constant_internalize_baseline_impl();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GenerateAddLhsIsStringConstantInternalizeBaselineImplClosure {
    pub this_: Ptr<AddLhsIsStringConstantInternalizeBaselineAssembler>,
}

impl GenerateAddLhsIsStringConstantInternalizeBaselineImplClosure {
    #[inline]
    pub unsafe fn call(&self) -> TNode<FeedbackVector> { self.this_.load_feedback_vector_from_baseline() }
}

impl AddLhsIsStringConstantInternalizeBaselineAssembler {
    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) { CodeStubAssembler::construct(self, state); }

    #[inline]
    pub unsafe fn parameter(
        &self,
        index: BinaryOpBaselineDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Object> {
        CodeAssembler::parameter::<Object>(self, index as i32, loc)
    }

    #[inline]
    pub unsafe fn unchecked_parameter(&self, index: BinaryOpBaselineDescriptorParameterIndices) -> TNode<UintPtrT> {
        CodeAssembler::unchecked_parameter::<UintPtrT>(self, index as i32)
    }
}

impl rt::Destroy for AddLhsIsStringConstantInternalizeBaselineAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut AddLhsIsStringConstantInternalizeBaselineAssembler) {
        AddLhsIsStringConstantInternalizeBaselineAssembler::destroy(&*this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AddRhsIsStringConstantInternalizeBaselineAssembler {
    pub base: CodeStubAssembler,
}

rt::derives!(AddRhsIsStringConstantInternalizeBaselineAssembler, base: CodeStubAssembler);

impl AddRhsIsStringConstantInternalizeBaselineAssembler {
    pub unsafe fn generate_add_rhs_is_string_constant_internalize_baseline_impl(&self) {
        let lhs = self.parameter(
            BinaryOpBaselineDescriptorParameterIndices::Left,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1194_VALUE.p() }),
        );
        let rhs = self.parameter(
            BinaryOpBaselineDescriptorParameterIndices::Right,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1194_VALUE.p() }),
        );
        let slot = self.unchecked_parameter(BinaryOpBaselineDescriptorParameterIndices::Slot);
        rt::object!(binop_asm = BinaryOpAssembler::construct(self.state()));
        let result: TNode<Object> = {
            rt::scoped!(function_3<TNode<Context>>, t = rt::function!(move || self.load_context_from_baseline()));
            rt::object!(
                function_3<TNode<HeapObject>>,
                t_2 = function_3::<TNode<HeapObject>>::construct::<
                    GenerateAddRhsIsStringConstantInternalizeBaselineImplClosure,
                >(GenerateAddRhsIsStringConstantInternalizeBaselineImplClosure {
                    this_: self.p()
                })
            );
            binop_asm.generate_add_rhs_is_string_constant_internalize_with_feedback(
                t.p(),
                lhs,
                rhs,
                slot,
                t_2,
                UpdateFeedbackMode::GuaranteedFeedback,
                false,
            )
        };
        self.return_(result);
    }

    #[inline]
    pub unsafe fn destroy(&self) { CodeStubAssembler::destroy(self); }
}

impl Generate {
    pub unsafe fn Add_RhsIsStringConstant_Internalize_Baseline(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = AddRhsIsStringConstantInternalizeBaselineAssembler::construct(state));
        state.set_initial_debug_information(
            c"Add_RhsIsStringConstant_Internalize_Baseline".p(),
            c"../../src/builtins/builtins-number-gen.cc".p(),
            59,
        );
        assembler.emit_builtin_prolog(builtin::Add_RhsIsStringConstant_Internalize_Baseline);
        assembler.generate_add_rhs_is_string_constant_internalize_baseline_impl();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GenerateAddRhsIsStringConstantInternalizeBaselineImplClosure {
    pub this_: Ptr<AddRhsIsStringConstantInternalizeBaselineAssembler>,
}

impl GenerateAddRhsIsStringConstantInternalizeBaselineImplClosure {
    #[inline]
    pub unsafe fn call(&self) -> TNode<FeedbackVector> { self.this_.load_feedback_vector_from_baseline() }
}

impl AddRhsIsStringConstantInternalizeBaselineAssembler {
    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) { CodeStubAssembler::construct(self, state); }

    #[inline]
    pub unsafe fn parameter(
        &self,
        index: BinaryOpBaselineDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Object> {
        CodeAssembler::parameter::<Object>(self, index as i32, loc)
    }

    #[inline]
    pub unsafe fn unchecked_parameter(&self, index: BinaryOpBaselineDescriptorParameterIndices) -> TNode<UintPtrT> {
        CodeAssembler::unchecked_parameter::<UintPtrT>(self, index as i32)
    }
}

impl rt::Destroy for AddRhsIsStringConstantInternalizeBaselineAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut AddRhsIsStringConstantInternalizeBaselineAssembler) {
        AddRhsIsStringConstantInternalizeBaselineAssembler::destroy(&*this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AddWithFeedbackAssembler {
    pub base: CodeStubAssembler,
}

rt::derives!(AddWithFeedbackAssembler, base: CodeStubAssembler);

impl AddWithFeedbackAssembler {
    pub unsafe fn generate_add_with_feedback_impl(&self) {
        let lhs = self.parameter::<Object>(
            BinaryOpWithEmbeddedFeedbackDescriptorParameterIndices::Left,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1568_VALUE.p() }),
        );
        let rhs = self.parameter::<Object>(
            BinaryOpWithEmbeddedFeedbackDescriptorParameterIndices::Right,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1568_VALUE.p() }),
        );
        let context = self.parameter::<Context>(
            BinaryOpWithEmbeddedFeedbackDescriptorParameterIndices::CONTEXT,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1568_VALUE.p() }),
        );
        let bytecode_array = self.parameter::<BytecodeArray>(
            BinaryOpWithEmbeddedFeedbackDescriptorParameterIndices::BytecodeArray,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1568_VALUE.p() }),
        );
        let feedback_offset =
            self.unchecked_parameter(BinaryOpWithEmbeddedFeedbackDescriptorParameterIndices::FeedbackOffset);
        rt::object!(binop_asm = BinaryOpAssembler::construct(self.state()));
        let result: TNode<Object> = {
            rt::scoped!(function_3<TNode<Context>>, t = rt::function!(move || context));
            rt::object!(
                function<*const __policy_storage, *mut TNode<Smi>>,
                t_2 = binop_asm.make_embedded_feedback_updater(bytecode_array, feedback_offset)
            );
            binop_asm.generate_add_with_feedback(t.p(), lhs, rhs, t_2, false)
        };
        self.return_(result);
    }

    #[inline]
    pub unsafe fn destroy(&self) { CodeStubAssembler::destroy(self); }
}

impl Generate {
    pub unsafe fn Add_WithFeedback(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = AddWithFeedbackAssembler::construct(state));
        state.set_initial_debug_information(
            c"Add_WithFeedback".p(),
            c"../../src/builtins/builtins-number-gen.cc".p(),
            82,
        );
        assembler.emit_builtin_prolog(builtin::Add_WithFeedback);
        assembler.generate_add_with_feedback_impl();
    }
}

impl AddWithFeedbackAssembler {
    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) { CodeStubAssembler::construct(self, state); }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        &self,
        index: BinaryOpWithEmbeddedFeedbackDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<T>
    where
        CodeAssembler: Parameter<T>,
    {
        <CodeAssembler as Parameter<T>>::parameter(self, index as i32, loc)
    }

    #[inline]
    pub unsafe fn unchecked_parameter(
        &self,
        index: BinaryOpWithEmbeddedFeedbackDescriptorParameterIndices,
    ) -> TNode<IntPtrT> {
        CodeAssembler::unchecked_parameter::<IntPtrT>(self, index as i32)
    }
}

impl rt::Destroy for AddWithFeedbackAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut AddWithFeedbackAssembler) { AddWithFeedbackAssembler::destroy(&*this) }
}

impl Generate {
    pub unsafe fn Subtract_WithFeedback(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = SubtractWithFeedbackAssembler::construct(state));
        state.set_initial_debug_information(
            c"Subtract_WithFeedback".p(),
            c"../../src/builtins/builtins-number-gen.cc".p(),
            84,
        );
        assembler.emit_builtin_prolog(builtin::Subtract_WithFeedback);
        assembler.generate_subtract_with_feedback_impl();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SubtractWithFeedbackAssembler {
    pub base: CodeStubAssembler,
}

rt::derives!(SubtractWithFeedbackAssembler, base: CodeStubAssembler);

impl SubtractWithFeedbackAssembler {
    pub unsafe fn generate_subtract_with_feedback_impl(&self) {
        let lhs = self.parameter::<Object>(
            BinaryOpWithEmbeddedFeedbackDescriptorParameterIndices::Left,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_654_VALUE.p() }),
        );
        let rhs = self.parameter::<Object>(
            BinaryOpWithEmbeddedFeedbackDescriptorParameterIndices::Right,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_654_VALUE.p() }),
        );
        let context = self.parameter::<Context>(
            BinaryOpWithEmbeddedFeedbackDescriptorParameterIndices::CONTEXT,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_654_VALUE.p() }),
        );
        let bytecode_array = self.parameter::<BytecodeArray>(
            BinaryOpWithEmbeddedFeedbackDescriptorParameterIndices::BytecodeArray,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_654_VALUE.p() }),
        );
        let feedback_offset =
            self.unchecked_parameter(BinaryOpWithEmbeddedFeedbackDescriptorParameterIndices::FeedbackOffset);
        rt::object!(binop_asm = BinaryOpAssembler::construct(self.state()));
        let result: TNode<Object> = {
            rt::scoped!(function_3<TNode<Context>>, t = rt::function!(move || context));
            rt::object!(
                function<*const __policy_storage, *mut TNode<Smi>>,
                t_2 = binop_asm.make_embedded_feedback_updater(bytecode_array, feedback_offset)
            );
            binop_asm.generate_subtract_with_feedback(t.p(), lhs, rhs, t_2, false)
        };
        self.return_(result);
    }

    #[inline]
    pub unsafe fn destroy(&self) { CodeStubAssembler::destroy(self); }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        &self,
        index: BinaryOpWithEmbeddedFeedbackDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<T>
    where
        CodeAssembler: Parameter<T>,
    {
        <CodeAssembler as Parameter<T>>::parameter(self, index as i32, loc)
    }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) { CodeStubAssembler::construct(self, state); }

    #[inline]
    pub unsafe fn unchecked_parameter(
        &self,
        index: BinaryOpWithEmbeddedFeedbackDescriptorParameterIndices,
    ) -> TNode<IntPtrT> {
        CodeAssembler::unchecked_parameter::<IntPtrT>(self, index as i32)
    }
}

impl rt::Destroy for SubtractWithFeedbackAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut SubtractWithFeedbackAssembler) { SubtractWithFeedbackAssembler::destroy(&*this) }
}

impl Generate {
    pub unsafe fn Multiply_WithFeedback(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = MultiplyWithFeedbackAssembler::construct(state));
        state.set_initial_debug_information(
            c"Multiply_WithFeedback".p(),
            c"../../src/builtins/builtins-number-gen.cc".p(),
            85,
        );
        assembler.emit_builtin_prolog(builtin::Multiply_WithFeedback);
        assembler.generate_multiply_with_feedback_impl();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MultiplyWithFeedbackAssembler {
    pub base: CodeStubAssembler,
}

rt::derives!(MultiplyWithFeedbackAssembler, base: CodeStubAssembler);

impl MultiplyWithFeedbackAssembler {
    pub unsafe fn generate_multiply_with_feedback_impl(&self) {
        let lhs = self.parameter::<Object>(
            BinaryOpWithEmbeddedFeedbackDescriptorParameterIndices::Left,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1342_VALUE.p() }),
        );
        let rhs = self.parameter::<Object>(
            BinaryOpWithEmbeddedFeedbackDescriptorParameterIndices::Right,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1342_VALUE.p() }),
        );
        let context = self.parameter::<Context>(
            BinaryOpWithEmbeddedFeedbackDescriptorParameterIndices::CONTEXT,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1342_VALUE.p() }),
        );
        let bytecode_array = self.parameter::<BytecodeArray>(
            BinaryOpWithEmbeddedFeedbackDescriptorParameterIndices::BytecodeArray,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1342_VALUE.p() }),
        );
        let feedback_offset =
            self.unchecked_parameter(BinaryOpWithEmbeddedFeedbackDescriptorParameterIndices::FeedbackOffset);
        rt::object!(binop_asm = BinaryOpAssembler::construct(self.state()));
        let result: TNode<Object> = {
            rt::scoped!(function_3<TNode<Context>>, t = rt::function!(move || context));
            rt::object!(
                function<*const __policy_storage, *mut TNode<Smi>>,
                t_2 = binop_asm.make_embedded_feedback_updater(bytecode_array, feedback_offset)
            );
            binop_asm.generate_multiply_with_feedback(t.p(), lhs, rhs, t_2, false)
        };
        self.return_(result);
    }

    #[inline]
    pub unsafe fn destroy(&self) { CodeStubAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) { CodeStubAssembler::construct(self, state); }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        &self,
        index: BinaryOpWithEmbeddedFeedbackDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<T>
    where
        CodeAssembler: Parameter<T>,
    {
        <CodeAssembler as Parameter<T>>::parameter(self, index as i32, loc)
    }

    #[inline]
    pub unsafe fn unchecked_parameter(
        &self,
        index: BinaryOpWithEmbeddedFeedbackDescriptorParameterIndices,
    ) -> TNode<IntPtrT> {
        CodeAssembler::unchecked_parameter::<IntPtrT>(self, index as i32)
    }
}

impl rt::Destroy for MultiplyWithFeedbackAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut MultiplyWithFeedbackAssembler) { MultiplyWithFeedbackAssembler::destroy(&*this) }
}

impl Generate {
    pub unsafe fn Divide_WithFeedback(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = DivideWithFeedbackAssembler::construct(state));
        state.set_initial_debug_information(
            c"Divide_WithFeedback".p(),
            c"../../src/builtins/builtins-number-gen.cc".p(),
            86,
        );
        assembler.emit_builtin_prolog(builtin::Divide_WithFeedback);
        assembler.generate_divide_with_feedback_impl();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DivideWithFeedbackAssembler {
    pub base: CodeStubAssembler,
}

rt::derives!(DivideWithFeedbackAssembler, base: CodeStubAssembler);

impl DivideWithFeedbackAssembler {
    pub unsafe fn generate_divide_with_feedback_impl(&self) {
        let lhs = self.parameter::<Object>(
            BinaryOpWithEmbeddedFeedbackDescriptorParameterIndices::Left,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_179_VALUE.p() }),
        );
        let rhs = self.parameter::<Object>(
            BinaryOpWithEmbeddedFeedbackDescriptorParameterIndices::Right,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_179_VALUE.p() }),
        );
        let context = self.parameter::<Context>(
            BinaryOpWithEmbeddedFeedbackDescriptorParameterIndices::CONTEXT,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_179_VALUE.p() }),
        );
        let bytecode_array = self.parameter::<BytecodeArray>(
            BinaryOpWithEmbeddedFeedbackDescriptorParameterIndices::BytecodeArray,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_179_VALUE.p() }),
        );
        let feedback_offset =
            self.unchecked_parameter(BinaryOpWithEmbeddedFeedbackDescriptorParameterIndices::FeedbackOffset);
        rt::object!(binop_asm = BinaryOpAssembler::construct(self.state()));
        let result: TNode<Object> = {
            rt::scoped!(function_3<TNode<Context>>, t = rt::function!(move || context));
            rt::object!(
                function<*const __policy_storage, *mut TNode<Smi>>,
                t_2 = binop_asm.make_embedded_feedback_updater(bytecode_array, feedback_offset)
            );
            binop_asm.generate_divide_with_feedback(t.p(), lhs, rhs, t_2, false)
        };
        self.return_(result);
    }

    #[inline]
    pub unsafe fn destroy(&self) { CodeStubAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) { CodeStubAssembler::construct(self, state); }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        &self,
        index: BinaryOpWithEmbeddedFeedbackDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<T>
    where
        CodeAssembler: Parameter<T>,
    {
        <CodeAssembler as Parameter<T>>::parameter(self, index as i32, loc)
    }

    #[inline]
    pub unsafe fn unchecked_parameter(
        &self,
        index: BinaryOpWithEmbeddedFeedbackDescriptorParameterIndices,
    ) -> TNode<IntPtrT> {
        CodeAssembler::unchecked_parameter::<IntPtrT>(self, index as i32)
    }
}

impl rt::Destroy for DivideWithFeedbackAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut DivideWithFeedbackAssembler) { DivideWithFeedbackAssembler::destroy(&*this) }
}

impl Generate {
    pub unsafe fn Modulus_WithFeedback(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = ModulusWithFeedbackAssembler::construct(state));
        state.set_initial_debug_information(
            c"Modulus_WithFeedback".p(),
            c"../../src/builtins/builtins-number-gen.cc".p(),
            87,
        );
        assembler.emit_builtin_prolog(builtin::Modulus_WithFeedback);
        assembler.generate_modulus_with_feedback_impl();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ModulusWithFeedbackAssembler {
    pub base: CodeStubAssembler,
}

rt::derives!(ModulusWithFeedbackAssembler, base: CodeStubAssembler);

impl ModulusWithFeedbackAssembler {
    pub unsafe fn generate_modulus_with_feedback_impl(&self) {
        let lhs = self.parameter::<Object>(
            BinaryOpWithEmbeddedFeedbackDescriptorParameterIndices::Left,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1079_VALUE.p() }),
        );
        let rhs = self.parameter::<Object>(
            BinaryOpWithEmbeddedFeedbackDescriptorParameterIndices::Right,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1079_VALUE.p() }),
        );
        let context = self.parameter::<Context>(
            BinaryOpWithEmbeddedFeedbackDescriptorParameterIndices::CONTEXT,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1079_VALUE.p() }),
        );
        let bytecode_array = self.parameter::<BytecodeArray>(
            BinaryOpWithEmbeddedFeedbackDescriptorParameterIndices::BytecodeArray,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1079_VALUE.p() }),
        );
        let feedback_offset =
            self.unchecked_parameter(BinaryOpWithEmbeddedFeedbackDescriptorParameterIndices::FeedbackOffset);
        rt::object!(binop_asm = BinaryOpAssembler::construct(self.state()));
        let result: TNode<Object> = {
            rt::scoped!(function_3<TNode<Context>>, t = rt::function!(move || context));
            rt::object!(
                function<*const __policy_storage, *mut TNode<Smi>>,
                t_2 = binop_asm.make_embedded_feedback_updater(bytecode_array, feedback_offset)
            );
            binop_asm.generate_modulus_with_feedback(t.p(), lhs, rhs, t_2, false)
        };
        self.return_(result);
    }

    #[inline]
    pub unsafe fn destroy(&self) { CodeStubAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) { CodeStubAssembler::construct(self, state); }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        &self,
        index: BinaryOpWithEmbeddedFeedbackDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<T>
    where
        CodeAssembler: Parameter<T>,
    {
        <CodeAssembler as Parameter<T>>::parameter(self, index as i32, loc)
    }

    #[inline]
    pub unsafe fn unchecked_parameter(
        &self,
        index: BinaryOpWithEmbeddedFeedbackDescriptorParameterIndices,
    ) -> TNode<IntPtrT> {
        CodeAssembler::unchecked_parameter::<IntPtrT>(self, index as i32)
    }
}

impl rt::Destroy for ModulusWithFeedbackAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ModulusWithFeedbackAssembler) { ModulusWithFeedbackAssembler::destroy(&*this) }
}

impl Generate {
    pub unsafe fn Exponentiate_WithFeedback(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = ExponentiateWithFeedbackAssembler::construct(state));
        state.set_initial_debug_information(
            c"Exponentiate_WithFeedback".p(),
            c"../../src/builtins/builtins-number-gen.cc".p(),
            88,
        );
        assembler.emit_builtin_prolog(builtin::Exponentiate_WithFeedback);
        assembler.generate_exponentiate_with_feedback_impl();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExponentiateWithFeedbackAssembler {
    pub base: CodeStubAssembler,
}

rt::derives!(ExponentiateWithFeedbackAssembler, base: CodeStubAssembler);

impl ExponentiateWithFeedbackAssembler {
    pub unsafe fn generate_exponentiate_with_feedback_impl(&self) {
        let lhs = self.parameter::<Object>(
            BinaryOpWithEmbeddedFeedbackDescriptorParameterIndices::Left,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_2097_VALUE.p() }),
        );
        let rhs = self.parameter::<Object>(
            BinaryOpWithEmbeddedFeedbackDescriptorParameterIndices::Right,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_2097_VALUE.p() }),
        );
        let context = self.parameter::<Context>(
            BinaryOpWithEmbeddedFeedbackDescriptorParameterIndices::CONTEXT,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_2097_VALUE.p() }),
        );
        let bytecode_array = self.parameter::<BytecodeArray>(
            BinaryOpWithEmbeddedFeedbackDescriptorParameterIndices::BytecodeArray,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_2097_VALUE.p() }),
        );
        let feedback_offset =
            self.unchecked_parameter(BinaryOpWithEmbeddedFeedbackDescriptorParameterIndices::FeedbackOffset);
        rt::object!(binop_asm = BinaryOpAssembler::construct(self.state()));
        let result: TNode<Object> = {
            rt::scoped!(function_3<TNode<Context>>, t = rt::function!(move || context));
            rt::object!(
                function<*const __policy_storage, *mut TNode<Smi>>,
                t_2 = binop_asm.make_embedded_feedback_updater(bytecode_array, feedback_offset)
            );
            binop_asm.generate_exponentiate_with_feedback(t.p(), lhs, rhs, t_2, false)
        };
        self.return_(result);
    }

    #[inline]
    pub unsafe fn destroy(&self) { CodeStubAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) { CodeStubAssembler::construct(self, state); }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        &self,
        index: BinaryOpWithEmbeddedFeedbackDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<T>
    where
        CodeAssembler: Parameter<T>,
    {
        <CodeAssembler as Parameter<T>>::parameter(self, index as i32, loc)
    }

    #[inline]
    pub unsafe fn unchecked_parameter(
        &self,
        index: BinaryOpWithEmbeddedFeedbackDescriptorParameterIndices,
    ) -> TNode<IntPtrT> {
        CodeAssembler::unchecked_parameter::<IntPtrT>(self, index as i32)
    }
}

impl rt::Destroy for ExponentiateWithFeedbackAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ExponentiateWithFeedbackAssembler) {
        ExponentiateWithFeedbackAssembler::destroy(&*this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitwiseOrWithFeedbackAssembler {
    pub base: CodeStubAssembler,
}

rt::derives!(BitwiseOrWithFeedbackAssembler, base: CodeStubAssembler);

impl BitwiseOrWithFeedbackAssembler {
    pub unsafe fn generate_bitwise_or_with_feedback_impl(&self) {
        let lhs = self.parameter::<Object>(
            BinaryOpWithEmbeddedFeedbackDescriptorParameterIndices::Left,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_VALUE.p() }),
        );
        let rhs = self.parameter::<Object>(
            BinaryOpWithEmbeddedFeedbackDescriptorParameterIndices::Right,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_VALUE.p() }),
        );
        let context = self.parameter::<Context>(
            BinaryOpWithEmbeddedFeedbackDescriptorParameterIndices::CONTEXT,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_VALUE.p() }),
        );
        let bytecode_array = self.parameter::<BytecodeArray>(
            BinaryOpWithEmbeddedFeedbackDescriptorParameterIndices::BytecodeArray,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_VALUE.p() }),
        );
        let feedback_offset =
            self.unchecked_parameter(BinaryOpWithEmbeddedFeedbackDescriptorParameterIndices::FeedbackOffset);
        rt::object!(binop_asm = BinaryOpAssembler::construct(self.state()));
        let result: TNode<Object> = {
            rt::scoped!(function_3<TNode<Context>>, t = rt::function!(move || context));
            rt::object!(
                function<*const __policy_storage, *mut TNode<Smi>>,
                t_2 = binop_asm.make_embedded_feedback_updater(bytecode_array, feedback_offset)
            );
            binop_asm.generate_bitwise_or_with_feedback(t.p(), lhs, rhs, t_2, false)
        };
        self.return_(result);
    }

    #[inline]
    pub unsafe fn destroy(&self) { CodeStubAssembler::destroy(self); }
}

impl Generate {
    pub unsafe fn BitwiseOr_WithFeedback(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = BitwiseOrWithFeedbackAssembler::construct(state));
        state.set_initial_debug_information(
            c"BitwiseOr_WithFeedback".p(),
            c"../../src/builtins/builtins-number-gen.cc".p(),
            89,
        );
        assembler.emit_builtin_prolog(builtin::BitwiseOr_WithFeedback);
        assembler.generate_bitwise_or_with_feedback_impl();
    }
}

impl BitwiseOrWithFeedbackAssembler {
    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) { CodeStubAssembler::construct(self, state); }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        &self,
        index: BinaryOpWithEmbeddedFeedbackDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<T>
    where
        CodeAssembler: Parameter<T>,
    {
        <CodeAssembler as Parameter<T>>::parameter(self, index as i32, loc)
    }

    #[inline]
    pub unsafe fn unchecked_parameter(
        &self,
        index: BinaryOpWithEmbeddedFeedbackDescriptorParameterIndices,
    ) -> TNode<IntPtrT> {
        CodeAssembler::unchecked_parameter::<IntPtrT>(self, index as i32)
    }
}

impl rt::Destroy for BitwiseOrWithFeedbackAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut BitwiseOrWithFeedbackAssembler) { BitwiseOrWithFeedbackAssembler::destroy(&*this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitwiseXorWithFeedbackAssembler {
    pub base: CodeStubAssembler,
}

rt::derives!(BitwiseXorWithFeedbackAssembler, base: CodeStubAssembler);

impl BitwiseXorWithFeedbackAssembler {
    pub unsafe fn generate_bitwise_xor_with_feedback_impl(&self) {
        let lhs = self.parameter::<Object>(
            BinaryOpWithEmbeddedFeedbackDescriptorParameterIndices::Left,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1391_VALUE.p() }),
        );
        let rhs = self.parameter::<Object>(
            BinaryOpWithEmbeddedFeedbackDescriptorParameterIndices::Right,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1391_VALUE.p() }),
        );
        let context = self.parameter::<Context>(
            BinaryOpWithEmbeddedFeedbackDescriptorParameterIndices::CONTEXT,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1391_VALUE.p() }),
        );
        let bytecode_array = self.parameter::<BytecodeArray>(
            BinaryOpWithEmbeddedFeedbackDescriptorParameterIndices::BytecodeArray,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1391_VALUE.p() }),
        );
        let feedback_offset =
            self.unchecked_parameter(BinaryOpWithEmbeddedFeedbackDescriptorParameterIndices::FeedbackOffset);
        rt::object!(binop_asm = BinaryOpAssembler::construct(self.state()));
        let result: TNode<Object> = {
            rt::scoped!(function_3<TNode<Context>>, t = rt::function!(move || context));
            rt::object!(
                function<*const __policy_storage, *mut TNode<Smi>>,
                t_2 = binop_asm.make_embedded_feedback_updater(bytecode_array, feedback_offset)
            );
            binop_asm.generate_bitwise_xor_with_feedback(t.p(), lhs, rhs, t_2, false)
        };
        self.return_(result);
    }

    #[inline]
    pub unsafe fn destroy(&self) { CodeStubAssembler::destroy(self); }
}

impl Generate {
    pub unsafe fn BitwiseXor_WithFeedback(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = BitwiseXorWithFeedbackAssembler::construct(state));
        state.set_initial_debug_information(
            c"BitwiseXor_WithFeedback".p(),
            c"../../src/builtins/builtins-number-gen.cc".p(),
            90,
        );
        assembler.emit_builtin_prolog(builtin::BitwiseXor_WithFeedback);
        assembler.generate_bitwise_xor_with_feedback_impl();
    }
}

impl BitwiseXorWithFeedbackAssembler {
    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) { CodeStubAssembler::construct(self, state); }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        &self,
        index: BinaryOpWithEmbeddedFeedbackDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<T>
    where
        CodeAssembler: Parameter<T>,
    {
        <CodeAssembler as Parameter<T>>::parameter(self, index as i32, loc)
    }

    #[inline]
    pub unsafe fn unchecked_parameter(
        &self,
        index: BinaryOpWithEmbeddedFeedbackDescriptorParameterIndices,
    ) -> TNode<IntPtrT> {
        CodeAssembler::unchecked_parameter::<IntPtrT>(self, index as i32)
    }
}

impl rt::Destroy for BitwiseXorWithFeedbackAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut BitwiseXorWithFeedbackAssembler) { BitwiseXorWithFeedbackAssembler::destroy(&*this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitwiseAndWithFeedbackAssembler {
    pub base: CodeStubAssembler,
}

rt::derives!(BitwiseAndWithFeedbackAssembler, base: CodeStubAssembler);

impl BitwiseAndWithFeedbackAssembler {
    pub unsafe fn generate_bitwise_and_with_feedback_impl(&self) {
        let lhs = self.parameter::<Object>(
            BinaryOpWithEmbeddedFeedbackDescriptorParameterIndices::Left,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1557_VALUE.p() }),
        );
        let rhs = self.parameter::<Object>(
            BinaryOpWithEmbeddedFeedbackDescriptorParameterIndices::Right,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1557_VALUE.p() }),
        );
        let context = self.parameter::<Context>(
            BinaryOpWithEmbeddedFeedbackDescriptorParameterIndices::CONTEXT,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1557_VALUE.p() }),
        );
        let bytecode_array = self.parameter::<BytecodeArray>(
            BinaryOpWithEmbeddedFeedbackDescriptorParameterIndices::BytecodeArray,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1557_VALUE.p() }),
        );
        let feedback_offset =
            self.unchecked_parameter(BinaryOpWithEmbeddedFeedbackDescriptorParameterIndices::FeedbackOffset);
        rt::object!(binop_asm = BinaryOpAssembler::construct(self.state()));
        let result: TNode<Object> = {
            rt::scoped!(function_3<TNode<Context>>, t = rt::function!(move || context));
            rt::object!(
                function<*const __policy_storage, *mut TNode<Smi>>,
                t_2 = binop_asm.make_embedded_feedback_updater(bytecode_array, feedback_offset)
            );
            binop_asm.generate_bitwise_and_with_feedback(t.p(), lhs, rhs, t_2, false)
        };
        self.return_(result);
    }

    #[inline]
    pub unsafe fn destroy(&self) { CodeStubAssembler::destroy(self); }
}

impl Generate {
    pub unsafe fn BitwiseAnd_WithFeedback(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = BitwiseAndWithFeedbackAssembler::construct(state));
        state.set_initial_debug_information(
            c"BitwiseAnd_WithFeedback".p(),
            c"../../src/builtins/builtins-number-gen.cc".p(),
            91,
        );
        assembler.emit_builtin_prolog(builtin::BitwiseAnd_WithFeedback);
        assembler.generate_bitwise_and_with_feedback_impl();
    }
}

impl BitwiseAndWithFeedbackAssembler {
    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) { CodeStubAssembler::construct(self, state); }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        &self,
        index: BinaryOpWithEmbeddedFeedbackDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<T>
    where
        CodeAssembler: Parameter<T>,
    {
        <CodeAssembler as Parameter<T>>::parameter(self, index as i32, loc)
    }

    #[inline]
    pub unsafe fn unchecked_parameter(
        &self,
        index: BinaryOpWithEmbeddedFeedbackDescriptorParameterIndices,
    ) -> TNode<IntPtrT> {
        CodeAssembler::unchecked_parameter::<IntPtrT>(self, index as i32)
    }
}

impl rt::Destroy for BitwiseAndWithFeedbackAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut BitwiseAndWithFeedbackAssembler) { BitwiseAndWithFeedbackAssembler::destroy(&*this) }
}

impl Generate {
    pub unsafe fn ShiftLeft_WithFeedback(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = ShiftLeftWithFeedbackAssembler::construct(state));
        state.set_initial_debug_information(
            c"ShiftLeft_WithFeedback".p(),
            c"../../src/builtins/builtins-number-gen.cc".p(),
            92,
        );
        assembler.emit_builtin_prolog(builtin::ShiftLeft_WithFeedback);
        assembler.generate_shift_left_with_feedback_impl();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ShiftLeftWithFeedbackAssembler {
    pub base: CodeStubAssembler,
}

rt::derives!(ShiftLeftWithFeedbackAssembler, base: CodeStubAssembler);

impl ShiftLeftWithFeedbackAssembler {
    pub unsafe fn generate_shift_left_with_feedback_impl(&self) {
        let lhs = self.parameter::<Object>(
            BinaryOpWithEmbeddedFeedbackDescriptorParameterIndices::Left,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1778_VALUE.p() }),
        );
        let rhs = self.parameter::<Object>(
            BinaryOpWithEmbeddedFeedbackDescriptorParameterIndices::Right,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1778_VALUE.p() }),
        );
        let context = self.parameter::<Context>(
            BinaryOpWithEmbeddedFeedbackDescriptorParameterIndices::CONTEXT,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1778_VALUE.p() }),
        );
        let bytecode_array = self.parameter::<BytecodeArray>(
            BinaryOpWithEmbeddedFeedbackDescriptorParameterIndices::BytecodeArray,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1778_VALUE.p() }),
        );
        let feedback_offset =
            self.unchecked_parameter(BinaryOpWithEmbeddedFeedbackDescriptorParameterIndices::FeedbackOffset);
        rt::object!(binop_asm = BinaryOpAssembler::construct(self.state()));
        let result: TNode<Object> = {
            rt::scoped!(function_3<TNode<Context>>, t = rt::function!(move || context));
            rt::object!(
                function<*const __policy_storage, *mut TNode<Smi>>,
                t_2 = binop_asm.make_embedded_feedback_updater(bytecode_array, feedback_offset)
            );
            binop_asm.generate_shift_left_with_feedback(t.p(), lhs, rhs, t_2, false)
        };
        self.return_(result);
    }

    #[inline]
    pub unsafe fn destroy(&self) { CodeStubAssembler::destroy(self); }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        &self,
        index: BinaryOpWithEmbeddedFeedbackDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<T>
    where
        CodeAssembler: Parameter<T>,
    {
        <CodeAssembler as Parameter<T>>::parameter(self, index as i32, loc)
    }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) { CodeStubAssembler::construct(self, state); }

    #[inline]
    pub unsafe fn unchecked_parameter(
        &self,
        index: BinaryOpWithEmbeddedFeedbackDescriptorParameterIndices,
    ) -> TNode<IntPtrT> {
        CodeAssembler::unchecked_parameter::<IntPtrT>(self, index as i32)
    }
}

impl rt::Destroy for ShiftLeftWithFeedbackAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ShiftLeftWithFeedbackAssembler) { ShiftLeftWithFeedbackAssembler::destroy(&*this) }
}

impl Generate {
    pub unsafe fn ShiftRight_WithFeedback(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = ShiftRightWithFeedbackAssembler::construct(state));
        state.set_initial_debug_information(
            c"ShiftRight_WithFeedback".p(),
            c"../../src/builtins/builtins-number-gen.cc".p(),
            93,
        );
        assembler.emit_builtin_prolog(builtin::ShiftRight_WithFeedback);
        assembler.generate_shift_right_with_feedback_impl();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ShiftRightWithFeedbackAssembler {
    pub base: CodeStubAssembler,
}

rt::derives!(ShiftRightWithFeedbackAssembler, base: CodeStubAssembler);

impl ShiftRightWithFeedbackAssembler {
    pub unsafe fn generate_shift_right_with_feedback_impl(&self) {
        let lhs = self.parameter::<Object>(
            BinaryOpWithEmbeddedFeedbackDescriptorParameterIndices::Left,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1871_VALUE.p() }),
        );
        let rhs = self.parameter::<Object>(
            BinaryOpWithEmbeddedFeedbackDescriptorParameterIndices::Right,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1871_VALUE.p() }),
        );
        let context = self.parameter::<Context>(
            BinaryOpWithEmbeddedFeedbackDescriptorParameterIndices::CONTEXT,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1871_VALUE.p() }),
        );
        let bytecode_array = self.parameter::<BytecodeArray>(
            BinaryOpWithEmbeddedFeedbackDescriptorParameterIndices::BytecodeArray,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1871_VALUE.p() }),
        );
        let feedback_offset =
            self.unchecked_parameter(BinaryOpWithEmbeddedFeedbackDescriptorParameterIndices::FeedbackOffset);
        rt::object!(binop_asm = BinaryOpAssembler::construct(self.state()));
        let result: TNode<Object> = {
            rt::scoped!(function_3<TNode<Context>>, t = rt::function!(move || context));
            rt::object!(
                function<*const __policy_storage, *mut TNode<Smi>>,
                t_2 = binop_asm.make_embedded_feedback_updater(bytecode_array, feedback_offset)
            );
            binop_asm.generate_shift_right_with_feedback(t.p(), lhs, rhs, t_2, false)
        };
        self.return_(result);
    }

    #[inline]
    pub unsafe fn destroy(&self) { CodeStubAssembler::destroy(self); }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        &self,
        index: BinaryOpWithEmbeddedFeedbackDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<T>
    where
        CodeAssembler: Parameter<T>,
    {
        <CodeAssembler as Parameter<T>>::parameter(self, index as i32, loc)
    }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) { CodeStubAssembler::construct(self, state); }

    #[inline]
    pub unsafe fn unchecked_parameter(
        &self,
        index: BinaryOpWithEmbeddedFeedbackDescriptorParameterIndices,
    ) -> TNode<IntPtrT> {
        CodeAssembler::unchecked_parameter::<IntPtrT>(self, index as i32)
    }
}

impl rt::Destroy for ShiftRightWithFeedbackAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ShiftRightWithFeedbackAssembler) { ShiftRightWithFeedbackAssembler::destroy(&*this) }
}

impl Generate {
    pub unsafe fn ShiftRightLogical_WithFeedback(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = ShiftRightLogicalWithFeedbackAssembler::construct(state));
        state.set_initial_debug_information(
            c"ShiftRightLogical_WithFeedback".p(),
            c"../../src/builtins/builtins-number-gen.cc".p(),
            95,
        );
        assembler.emit_builtin_prolog(builtin::ShiftRightLogical_WithFeedback);
        assembler.generate_shift_right_logical_with_feedback_impl();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ShiftRightLogicalWithFeedbackAssembler {
    pub base: CodeStubAssembler,
}

rt::derives!(ShiftRightLogicalWithFeedbackAssembler, base: CodeStubAssembler);

impl ShiftRightLogicalWithFeedbackAssembler {
    pub unsafe fn generate_shift_right_logical_with_feedback_impl(&self) {
        let lhs = self.parameter::<Object>(
            BinaryOpWithEmbeddedFeedbackDescriptorParameterIndices::Left,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1199_VALUE.p() }),
        );
        let rhs = self.parameter::<Object>(
            BinaryOpWithEmbeddedFeedbackDescriptorParameterIndices::Right,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1199_VALUE.p() }),
        );
        let context = self.parameter::<Context>(
            BinaryOpWithEmbeddedFeedbackDescriptorParameterIndices::CONTEXT,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1199_VALUE.p() }),
        );
        let bytecode_array = self.parameter::<BytecodeArray>(
            BinaryOpWithEmbeddedFeedbackDescriptorParameterIndices::BytecodeArray,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1199_VALUE.p() }),
        );
        let feedback_offset =
            self.unchecked_parameter(BinaryOpWithEmbeddedFeedbackDescriptorParameterIndices::FeedbackOffset);
        rt::object!(binop_asm = BinaryOpAssembler::construct(self.state()));
        let result: TNode<Object> = {
            rt::scoped!(function_3<TNode<Context>>, t = rt::function!(move || context));
            rt::object!(
                function<*const __policy_storage, *mut TNode<Smi>>,
                t_2 = binop_asm.make_embedded_feedback_updater(bytecode_array, feedback_offset)
            );
            binop_asm.generate_shift_right_logical_with_feedback(t.p(), lhs, rhs, t_2, false)
        };
        self.return_(result);
    }

    #[inline]
    pub unsafe fn destroy(&self) { CodeStubAssembler::destroy(self); }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        &self,
        index: BinaryOpWithEmbeddedFeedbackDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<T>
    where
        CodeAssembler: Parameter<T>,
    {
        <CodeAssembler as Parameter<T>>::parameter(self, index as i32, loc)
    }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) { CodeStubAssembler::construct(self, state); }

    #[inline]
    pub unsafe fn unchecked_parameter(
        &self,
        index: BinaryOpWithEmbeddedFeedbackDescriptorParameterIndices,
    ) -> TNode<IntPtrT> {
        CodeAssembler::unchecked_parameter::<IntPtrT>(self, index as i32)
    }
}

impl rt::Destroy for ShiftRightLogicalWithFeedbackAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ShiftRightLogicalWithFeedbackAssembler) {
        ShiftRightLogicalWithFeedbackAssembler::destroy(&*this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AddGenericBaselineAssembler {
    pub base: CodeStubAssembler,
}

rt::derives!(AddGenericBaselineAssembler, base: CodeStubAssembler);

impl AddGenericBaselineAssembler {
    pub unsafe fn generate_add_generic_baseline_impl(&self) {
        let lhs = self.parameter(
            BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices::Left,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1830_VALUE.p() }),
        );
        let rhs = self.parameter(
            BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices::Right,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1830_VALUE.p() }),
        );
        let feedback_offset =
            self.unchecked_parameter(BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices::FeedbackOffset);
        rt::object!(binop_asm = BinaryOpAssembler::construct(self.state()));
        let result: TNode<Object> = {
            rt::scoped!(function_3<TNode<Context>>, t = rt::function!(move || self.load_context_from_baseline()));
            rt::object!(
                function<*const __policy_storage, *mut TNode<Smi>>,
                t_2 =
                    binop_asm.make_embedded_feedback_updater(self.load_bytecode_array_from_baseline(), feedback_offset)
            );
            binop_asm.generate_add_with_feedback(t.p(), lhs, rhs, t_2, false)
        };
        self.return_(result);
    }

    #[inline]
    pub unsafe fn destroy(&self) { CodeStubAssembler::destroy(self); }
}

impl Generate {
    pub unsafe fn Add_Generic_Baseline(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = AddGenericBaselineAssembler::construct(state));
        state.set_initial_debug_information(
            c"Add_Generic_Baseline".p(),
            c"../../src/builtins/builtins-number-gen.cc".p(),
            114,
        );
        assembler.emit_builtin_prolog(builtin::Add_Generic_Baseline);
        assembler.generate_add_generic_baseline_impl();
    }
}

impl AddGenericBaselineAssembler {
    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) { CodeStubAssembler::construct(self, state); }

    #[inline]
    pub unsafe fn parameter(
        &self,
        index: BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Object> {
        CodeAssembler::parameter::<Object>(self, index as i32, loc)
    }

    #[inline]
    pub unsafe fn unchecked_parameter(
        &self,
        index: BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices,
    ) -> TNode<IntPtrT> {
        CodeAssembler::unchecked_parameter::<IntPtrT>(self, index as i32)
    }
}

impl rt::Destroy for AddGenericBaselineAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut AddGenericBaselineAssembler) { AddGenericBaselineAssembler::destroy(&*this) }
}

impl Generate {
    pub unsafe fn Subtract_Generic_Baseline(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = SubtractGenericBaselineAssembler::construct(state));
        state.set_initial_debug_information(
            c"Subtract_Generic_Baseline".p(),
            c"../../src/builtins/builtins-number-gen.cc".p(),
            115,
        );
        assembler.emit_builtin_prolog(builtin::Subtract_Generic_Baseline);
        assembler.generate_subtract_generic_baseline_impl();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SubtractGenericBaselineAssembler {
    pub base: CodeStubAssembler,
}

rt::derives!(SubtractGenericBaselineAssembler, base: CodeStubAssembler);

impl SubtractGenericBaselineAssembler {
    pub unsafe fn generate_subtract_generic_baseline_impl(&self) {
        let lhs = self.parameter(
            BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices::Left,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_117_VALUE.p() }),
        );
        let rhs = self.parameter(
            BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices::Right,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_117_VALUE.p() }),
        );
        let feedback_offset =
            self.unchecked_parameter(BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices::FeedbackOffset);
        rt::object!(binop_asm = BinaryOpAssembler::construct(self.state()));
        let result: TNode<Object> = {
            rt::scoped!(function_3<TNode<Context>>, t = rt::function!(move || self.load_context_from_baseline()));
            rt::object!(
                function<*const __policy_storage, *mut TNode<Smi>>,
                t_2 =
                    binop_asm.make_embedded_feedback_updater(self.load_bytecode_array_from_baseline(), feedback_offset)
            );
            binop_asm.generate_subtract_with_feedback(t.p(), lhs, rhs, t_2, false)
        };
        self.return_(result);
    }

    #[inline]
    pub unsafe fn destroy(&self) { CodeStubAssembler::destroy(self); }

    #[inline]
    pub unsafe fn parameter(
        &self,
        index: BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Object> {
        CodeAssembler::parameter::<Object>(self, index as i32, loc)
    }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) { CodeStubAssembler::construct(self, state); }

    #[inline]
    pub unsafe fn unchecked_parameter(
        &self,
        index: BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices,
    ) -> TNode<IntPtrT> {
        CodeAssembler::unchecked_parameter::<IntPtrT>(self, index as i32)
    }
}

impl rt::Destroy for SubtractGenericBaselineAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut SubtractGenericBaselineAssembler) { SubtractGenericBaselineAssembler::destroy(&*this) }
}

impl Generate {
    pub unsafe fn Multiply_Generic_Baseline(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = MultiplyGenericBaselineAssembler::construct(state));
        state.set_initial_debug_information(
            c"Multiply_Generic_Baseline".p(),
            c"../../src/builtins/builtins-number-gen.cc".p(),
            116,
        );
        assembler.emit_builtin_prolog(builtin::Multiply_Generic_Baseline);
        assembler.generate_multiply_generic_baseline_impl();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MultiplyGenericBaselineAssembler {
    pub base: CodeStubAssembler,
}

rt::derives!(MultiplyGenericBaselineAssembler, base: CodeStubAssembler);

impl MultiplyGenericBaselineAssembler {
    pub unsafe fn generate_multiply_generic_baseline_impl(&self) {
        let lhs = self.parameter(
            BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices::Left,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_600_VALUE.p() }),
        );
        let rhs = self.parameter(
            BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices::Right,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_600_VALUE.p() }),
        );
        let feedback_offset =
            self.unchecked_parameter(BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices::FeedbackOffset);
        rt::object!(binop_asm = BinaryOpAssembler::construct(self.state()));
        let result: TNode<Object> = {
            rt::scoped!(function_3<TNode<Context>>, t = rt::function!(move || self.load_context_from_baseline()));
            rt::object!(
                function<*const __policy_storage, *mut TNode<Smi>>,
                t_2 =
                    binop_asm.make_embedded_feedback_updater(self.load_bytecode_array_from_baseline(), feedback_offset)
            );
            binop_asm.generate_multiply_with_feedback(t.p(), lhs, rhs, t_2, false)
        };
        self.return_(result);
    }

    #[inline]
    pub unsafe fn destroy(&self) { CodeStubAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) { CodeStubAssembler::construct(self, state); }

    #[inline]
    pub unsafe fn parameter(
        &self,
        index: BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Object> {
        CodeAssembler::parameter::<Object>(self, index as i32, loc)
    }

    #[inline]
    pub unsafe fn unchecked_parameter(
        &self,
        index: BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices,
    ) -> TNode<IntPtrT> {
        CodeAssembler::unchecked_parameter::<IntPtrT>(self, index as i32)
    }
}

impl rt::Destroy for MultiplyGenericBaselineAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut MultiplyGenericBaselineAssembler) { MultiplyGenericBaselineAssembler::destroy(&*this) }
}

impl Generate {
    pub unsafe fn Divide_Generic_Baseline(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = DivideGenericBaselineAssembler::construct(state));
        state.set_initial_debug_information(
            c"Divide_Generic_Baseline".p(),
            c"../../src/builtins/builtins-number-gen.cc".p(),
            117,
        );
        assembler.emit_builtin_prolog(builtin::Divide_Generic_Baseline);
        assembler.generate_divide_generic_baseline_impl();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DivideGenericBaselineAssembler {
    pub base: CodeStubAssembler,
}

rt::derives!(DivideGenericBaselineAssembler, base: CodeStubAssembler);

impl DivideGenericBaselineAssembler {
    pub unsafe fn generate_divide_generic_baseline_impl(&self) {
        let lhs = self.parameter(
            BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices::Left,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1489_VALUE.p() }),
        );
        let rhs = self.parameter(
            BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices::Right,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1489_VALUE.p() }),
        );
        let feedback_offset =
            self.unchecked_parameter(BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices::FeedbackOffset);
        rt::object!(binop_asm = BinaryOpAssembler::construct(self.state()));
        let result: TNode<Object> = {
            rt::scoped!(function_3<TNode<Context>>, t = rt::function!(move || self.load_context_from_baseline()));
            rt::object!(
                function<*const __policy_storage, *mut TNode<Smi>>,
                t_2 =
                    binop_asm.make_embedded_feedback_updater(self.load_bytecode_array_from_baseline(), feedback_offset)
            );
            binop_asm.generate_divide_with_feedback(t.p(), lhs, rhs, t_2, false)
        };
        self.return_(result);
    }

    #[inline]
    pub unsafe fn destroy(&self) { CodeStubAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) { CodeStubAssembler::construct(self, state); }

    #[inline]
    pub unsafe fn parameter(
        &self,
        index: BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Object> {
        CodeAssembler::parameter::<Object>(self, index as i32, loc)
    }

    #[inline]
    pub unsafe fn unchecked_parameter(
        &self,
        index: BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices,
    ) -> TNode<IntPtrT> {
        CodeAssembler::unchecked_parameter::<IntPtrT>(self, index as i32)
    }
}

impl rt::Destroy for DivideGenericBaselineAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut DivideGenericBaselineAssembler) { DivideGenericBaselineAssembler::destroy(&*this) }
}

impl Generate {
    pub unsafe fn Modulus_Generic_Baseline(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = ModulusGenericBaselineAssembler::construct(state));
        state.set_initial_debug_information(
            c"Modulus_Generic_Baseline".p(),
            c"../../src/builtins/builtins-number-gen.cc".p(),
            118,
        );
        assembler.emit_builtin_prolog(builtin::Modulus_Generic_Baseline);
        assembler.generate_modulus_generic_baseline_impl();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ModulusGenericBaselineAssembler {
    pub base: CodeStubAssembler,
}

rt::derives!(ModulusGenericBaselineAssembler, base: CodeStubAssembler);

impl ModulusGenericBaselineAssembler {
    pub unsafe fn generate_modulus_generic_baseline_impl(&self) {
        let lhs = self.parameter(
            BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices::Left,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_748_VALUE.p() }),
        );
        let rhs = self.parameter(
            BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices::Right,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_748_VALUE.p() }),
        );
        let feedback_offset =
            self.unchecked_parameter(BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices::FeedbackOffset);
        rt::object!(binop_asm = BinaryOpAssembler::construct(self.state()));
        let result: TNode<Object> = {
            rt::scoped!(function_3<TNode<Context>>, t = rt::function!(move || self.load_context_from_baseline()));
            rt::object!(
                function<*const __policy_storage, *mut TNode<Smi>>,
                t_2 =
                    binop_asm.make_embedded_feedback_updater(self.load_bytecode_array_from_baseline(), feedback_offset)
            );
            binop_asm.generate_modulus_with_feedback(t.p(), lhs, rhs, t_2, false)
        };
        self.return_(result);
    }

    #[inline]
    pub unsafe fn destroy(&self) { CodeStubAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) { CodeStubAssembler::construct(self, state); }

    #[inline]
    pub unsafe fn parameter(
        &self,
        index: BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Object> {
        CodeAssembler::parameter::<Object>(self, index as i32, loc)
    }

    #[inline]
    pub unsafe fn unchecked_parameter(
        &self,
        index: BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices,
    ) -> TNode<IntPtrT> {
        CodeAssembler::unchecked_parameter::<IntPtrT>(self, index as i32)
    }
}

impl rt::Destroy for ModulusGenericBaselineAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ModulusGenericBaselineAssembler) { ModulusGenericBaselineAssembler::destroy(&*this) }
}

impl Generate {
    pub unsafe fn Exponentiate_Generic_Baseline(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = ExponentiateGenericBaselineAssembler::construct(state));
        state.set_initial_debug_information(
            c"Exponentiate_Generic_Baseline".p(),
            c"../../src/builtins/builtins-number-gen.cc".p(),
            119,
        );
        assembler.emit_builtin_prolog(builtin::Exponentiate_Generic_Baseline);
        assembler.generate_exponentiate_generic_baseline_impl();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExponentiateGenericBaselineAssembler {
    pub base: CodeStubAssembler,
}

rt::derives!(ExponentiateGenericBaselineAssembler, base: CodeStubAssembler);

impl ExponentiateGenericBaselineAssembler {
    pub unsafe fn generate_exponentiate_generic_baseline_impl(&self) {
        let lhs = self.parameter(
            BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices::Left,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1983_VALUE.p() }),
        );
        let rhs = self.parameter(
            BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices::Right,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1983_VALUE.p() }),
        );
        let feedback_offset =
            self.unchecked_parameter(BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices::FeedbackOffset);
        rt::object!(binop_asm = BinaryOpAssembler::construct(self.state()));
        let result: TNode<Object> = {
            rt::scoped!(function_3<TNode<Context>>, t = rt::function!(move || self.load_context_from_baseline()));
            rt::object!(
                function<*const __policy_storage, *mut TNode<Smi>>,
                t_2 =
                    binop_asm.make_embedded_feedback_updater(self.load_bytecode_array_from_baseline(), feedback_offset)
            );
            binop_asm.generate_exponentiate_with_feedback(t.p(), lhs, rhs, t_2, false)
        };
        self.return_(result);
    }

    #[inline]
    pub unsafe fn destroy(&self) { CodeStubAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) { CodeStubAssembler::construct(self, state); }

    #[inline]
    pub unsafe fn parameter(
        &self,
        index: BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Object> {
        CodeAssembler::parameter::<Object>(self, index as i32, loc)
    }

    #[inline]
    pub unsafe fn unchecked_parameter(
        &self,
        index: BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices,
    ) -> TNode<IntPtrT> {
        CodeAssembler::unchecked_parameter::<IntPtrT>(self, index as i32)
    }
}

impl rt::Destroy for ExponentiateGenericBaselineAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ExponentiateGenericBaselineAssembler) {
        ExponentiateGenericBaselineAssembler::destroy(&*this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitwiseOrGenericBaselineAssembler {
    pub base: CodeStubAssembler,
}

rt::derives!(BitwiseOrGenericBaselineAssembler, base: CodeStubAssembler);

impl BitwiseOrGenericBaselineAssembler {
    pub unsafe fn generate_bitwise_or_generic_baseline_impl(&self) {
        let lhs = self.parameter(
            BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices::Left,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_563_VALUE.p() }),
        );
        let rhs = self.parameter(
            BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices::Right,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_563_VALUE.p() }),
        );
        let feedback_offset =
            self.unchecked_parameter(BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices::FeedbackOffset);
        rt::object!(binop_asm = BinaryOpAssembler::construct(self.state()));
        let result: TNode<Object> = {
            rt::scoped!(function_3<TNode<Context>>, t = rt::function!(move || self.load_context_from_baseline()));
            rt::object!(
                function<*const __policy_storage, *mut TNode<Smi>>,
                t_2 =
                    binop_asm.make_embedded_feedback_updater(self.load_bytecode_array_from_baseline(), feedback_offset)
            );
            binop_asm.generate_bitwise_or_with_feedback(t.p(), lhs, rhs, t_2, false)
        };
        self.return_(result);
    }

    #[inline]
    pub unsafe fn destroy(&self) { CodeStubAssembler::destroy(self); }
}

impl Generate {
    pub unsafe fn BitwiseOr_Generic_Baseline(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = BitwiseOrGenericBaselineAssembler::construct(state));
        state.set_initial_debug_information(
            c"BitwiseOr_Generic_Baseline".p(),
            c"../../src/builtins/builtins-number-gen.cc".p(),
            120,
        );
        assembler.emit_builtin_prolog(builtin::BitwiseOr_Generic_Baseline);
        assembler.generate_bitwise_or_generic_baseline_impl();
    }
}

impl BitwiseOrGenericBaselineAssembler {
    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) { CodeStubAssembler::construct(self, state); }

    #[inline]
    pub unsafe fn parameter(
        &self,
        index: BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Object> {
        CodeAssembler::parameter::<Object>(self, index as i32, loc)
    }

    #[inline]
    pub unsafe fn unchecked_parameter(
        &self,
        index: BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices,
    ) -> TNode<IntPtrT> {
        CodeAssembler::unchecked_parameter::<IntPtrT>(self, index as i32)
    }
}

impl rt::Destroy for BitwiseOrGenericBaselineAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut BitwiseOrGenericBaselineAssembler) {
        BitwiseOrGenericBaselineAssembler::destroy(&*this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitwiseXorGenericBaselineAssembler {
    pub base: CodeStubAssembler,
}

rt::derives!(BitwiseXorGenericBaselineAssembler, base: CodeStubAssembler);

impl BitwiseXorGenericBaselineAssembler {
    pub unsafe fn generate_bitwise_xor_generic_baseline_impl(&self) {
        let lhs = self.parameter(
            BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices::Left,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_953_VALUE.p() }),
        );
        let rhs = self.parameter(
            BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices::Right,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_953_VALUE.p() }),
        );
        let feedback_offset =
            self.unchecked_parameter(BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices::FeedbackOffset);
        rt::object!(binop_asm = BinaryOpAssembler::construct(self.state()));
        let result: TNode<Object> = {
            rt::scoped!(function_3<TNode<Context>>, t = rt::function!(move || self.load_context_from_baseline()));
            rt::object!(
                function<*const __policy_storage, *mut TNode<Smi>>,
                t_2 =
                    binop_asm.make_embedded_feedback_updater(self.load_bytecode_array_from_baseline(), feedback_offset)
            );
            binop_asm.generate_bitwise_xor_with_feedback(t.p(), lhs, rhs, t_2, false)
        };
        self.return_(result);
    }

    #[inline]
    pub unsafe fn destroy(&self) { CodeStubAssembler::destroy(self); }
}

impl Generate {
    pub unsafe fn BitwiseXor_Generic_Baseline(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = BitwiseXorGenericBaselineAssembler::construct(state));
        state.set_initial_debug_information(
            c"BitwiseXor_Generic_Baseline".p(),
            c"../../src/builtins/builtins-number-gen.cc".p(),
            121,
        );
        assembler.emit_builtin_prolog(builtin::BitwiseXor_Generic_Baseline);
        assembler.generate_bitwise_xor_generic_baseline_impl();
    }
}

impl BitwiseXorGenericBaselineAssembler {
    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) { CodeStubAssembler::construct(self, state); }

    #[inline]
    pub unsafe fn parameter(
        &self,
        index: BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Object> {
        CodeAssembler::parameter::<Object>(self, index as i32, loc)
    }

    #[inline]
    pub unsafe fn unchecked_parameter(
        &self,
        index: BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices,
    ) -> TNode<IntPtrT> {
        CodeAssembler::unchecked_parameter::<IntPtrT>(self, index as i32)
    }
}

impl rt::Destroy for BitwiseXorGenericBaselineAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut BitwiseXorGenericBaselineAssembler) {
        BitwiseXorGenericBaselineAssembler::destroy(&*this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitwiseAndGenericBaselineAssembler {
    pub base: CodeStubAssembler,
}

rt::derives!(BitwiseAndGenericBaselineAssembler, base: CodeStubAssembler);

impl BitwiseAndGenericBaselineAssembler {
    pub unsafe fn generate_bitwise_and_generic_baseline_impl(&self) {
        let lhs = self.parameter(
            BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices::Left,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_970_VALUE.p() }),
        );
        let rhs = self.parameter(
            BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices::Right,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_970_VALUE.p() }),
        );
        let feedback_offset =
            self.unchecked_parameter(BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices::FeedbackOffset);
        rt::object!(binop_asm = BinaryOpAssembler::construct(self.state()));
        let result: TNode<Object> = {
            rt::scoped!(function_3<TNode<Context>>, t = rt::function!(move || self.load_context_from_baseline()));
            rt::object!(
                function<*const __policy_storage, *mut TNode<Smi>>,
                t_2 =
                    binop_asm.make_embedded_feedback_updater(self.load_bytecode_array_from_baseline(), feedback_offset)
            );
            binop_asm.generate_bitwise_and_with_feedback(t.p(), lhs, rhs, t_2, false)
        };
        self.return_(result);
    }

    #[inline]
    pub unsafe fn destroy(&self) { CodeStubAssembler::destroy(self); }
}

impl Generate {
    pub unsafe fn BitwiseAnd_Generic_Baseline(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = BitwiseAndGenericBaselineAssembler::construct(state));
        state.set_initial_debug_information(
            c"BitwiseAnd_Generic_Baseline".p(),
            c"../../src/builtins/builtins-number-gen.cc".p(),
            122,
        );
        assembler.emit_builtin_prolog(builtin::BitwiseAnd_Generic_Baseline);
        assembler.generate_bitwise_and_generic_baseline_impl();
    }
}

impl BitwiseAndGenericBaselineAssembler {
    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) { CodeStubAssembler::construct(self, state); }

    #[inline]
    pub unsafe fn parameter(
        &self,
        index: BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Object> {
        CodeAssembler::parameter::<Object>(self, index as i32, loc)
    }

    #[inline]
    pub unsafe fn unchecked_parameter(
        &self,
        index: BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices,
    ) -> TNode<IntPtrT> {
        CodeAssembler::unchecked_parameter::<IntPtrT>(self, index as i32)
    }
}

impl rt::Destroy for BitwiseAndGenericBaselineAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut BitwiseAndGenericBaselineAssembler) {
        BitwiseAndGenericBaselineAssembler::destroy(&*this)
    }
}

impl Generate {
    pub unsafe fn ShiftLeft_Generic_Baseline(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = ShiftLeftGenericBaselineAssembler::construct(state));
        state.set_initial_debug_information(
            c"ShiftLeft_Generic_Baseline".p(),
            c"../../src/builtins/builtins-number-gen.cc".p(),
            123,
        );
        assembler.emit_builtin_prolog(builtin::ShiftLeft_Generic_Baseline);
        assembler.generate_shift_left_generic_baseline_impl();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ShiftLeftGenericBaselineAssembler {
    pub base: CodeStubAssembler,
}

rt::derives!(ShiftLeftGenericBaselineAssembler, base: CodeStubAssembler);

impl ShiftLeftGenericBaselineAssembler {
    pub unsafe fn generate_shift_left_generic_baseline_impl(&self) {
        let lhs = self.parameter(
            BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices::Left,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_237_VALUE.p() }),
        );
        let rhs = self.parameter(
            BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices::Right,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_237_VALUE.p() }),
        );
        let feedback_offset =
            self.unchecked_parameter(BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices::FeedbackOffset);
        rt::object!(binop_asm = BinaryOpAssembler::construct(self.state()));
        let result: TNode<Object> = {
            rt::scoped!(function_3<TNode<Context>>, t = rt::function!(move || self.load_context_from_baseline()));
            rt::object!(
                function<*const __policy_storage, *mut TNode<Smi>>,
                t_2 =
                    binop_asm.make_embedded_feedback_updater(self.load_bytecode_array_from_baseline(), feedback_offset)
            );
            binop_asm.generate_shift_left_with_feedback(t.p(), lhs, rhs, t_2, false)
        };
        self.return_(result);
    }

    #[inline]
    pub unsafe fn destroy(&self) { CodeStubAssembler::destroy(self); }

    #[inline]
    pub unsafe fn parameter(
        &self,
        index: BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Object> {
        CodeAssembler::parameter::<Object>(self, index as i32, loc)
    }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) { CodeStubAssembler::construct(self, state); }

    #[inline]
    pub unsafe fn unchecked_parameter(
        &self,
        index: BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices,
    ) -> TNode<IntPtrT> {
        CodeAssembler::unchecked_parameter::<IntPtrT>(self, index as i32)
    }
}

impl rt::Destroy for ShiftLeftGenericBaselineAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ShiftLeftGenericBaselineAssembler) {
        ShiftLeftGenericBaselineAssembler::destroy(&*this)
    }
}

impl Generate {
    pub unsafe fn ShiftRight_Generic_Baseline(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = ShiftRightGenericBaselineAssembler::construct(state));
        state.set_initial_debug_information(
            c"ShiftRight_Generic_Baseline".p(),
            c"../../src/builtins/builtins-number-gen.cc".p(),
            124,
        );
        assembler.emit_builtin_prolog(builtin::ShiftRight_Generic_Baseline);
        assembler.generate_shift_right_generic_baseline_impl();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ShiftRightGenericBaselineAssembler {
    pub base: CodeStubAssembler,
}

rt::derives!(ShiftRightGenericBaselineAssembler, base: CodeStubAssembler);

impl ShiftRightGenericBaselineAssembler {
    pub unsafe fn generate_shift_right_generic_baseline_impl(&self) {
        let lhs = self.parameter(
            BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices::Left,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_431_VALUE.p() }),
        );
        let rhs = self.parameter(
            BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices::Right,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_431_VALUE.p() }),
        );
        let feedback_offset =
            self.unchecked_parameter(BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices::FeedbackOffset);
        rt::object!(binop_asm = BinaryOpAssembler::construct(self.state()));
        let result: TNode<Object> = {
            rt::scoped!(function_3<TNode<Context>>, t = rt::function!(move || self.load_context_from_baseline()));
            rt::object!(
                function<*const __policy_storage, *mut TNode<Smi>>,
                t_2 =
                    binop_asm.make_embedded_feedback_updater(self.load_bytecode_array_from_baseline(), feedback_offset)
            );
            binop_asm.generate_shift_right_with_feedback(t.p(), lhs, rhs, t_2, false)
        };
        self.return_(result);
    }

    #[inline]
    pub unsafe fn destroy(&self) { CodeStubAssembler::destroy(self); }

    #[inline]
    pub unsafe fn parameter(
        &self,
        index: BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Object> {
        CodeAssembler::parameter::<Object>(self, index as i32, loc)
    }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) { CodeStubAssembler::construct(self, state); }

    #[inline]
    pub unsafe fn unchecked_parameter(
        &self,
        index: BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices,
    ) -> TNode<IntPtrT> {
        CodeAssembler::unchecked_parameter::<IntPtrT>(self, index as i32)
    }
}

impl rt::Destroy for ShiftRightGenericBaselineAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ShiftRightGenericBaselineAssembler) {
        ShiftRightGenericBaselineAssembler::destroy(&*this)
    }
}

impl Generate {
    pub unsafe fn ShiftRightLogical_Generic_Baseline(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = ShiftRightLogicalGenericBaselineAssembler::construct(state));
        state.set_initial_debug_information(
            c"ShiftRightLogical_Generic_Baseline".p(),
            c"../../src/builtins/builtins-number-gen.cc".p(),
            125,
        );
        assembler.emit_builtin_prolog(builtin::ShiftRightLogical_Generic_Baseline);
        assembler.generate_shift_right_logical_generic_baseline_impl();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ShiftRightLogicalGenericBaselineAssembler {
    pub base: CodeStubAssembler,
}

rt::derives!(ShiftRightLogicalGenericBaselineAssembler, base: CodeStubAssembler);

impl ShiftRightLogicalGenericBaselineAssembler {
    pub unsafe fn generate_shift_right_logical_generic_baseline_impl(&self) {
        let lhs = self.parameter(
            BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices::Left,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1535_VALUE.p() }),
        );
        let rhs = self.parameter(
            BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices::Right,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1535_VALUE.p() }),
        );
        let feedback_offset =
            self.unchecked_parameter(BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices::FeedbackOffset);
        rt::object!(binop_asm = BinaryOpAssembler::construct(self.state()));
        let result: TNode<Object> = {
            rt::scoped!(function_3<TNode<Context>>, t = rt::function!(move || self.load_context_from_baseline()));
            rt::object!(
                function<*const __policy_storage, *mut TNode<Smi>>,
                t_2 =
                    binop_asm.make_embedded_feedback_updater(self.load_bytecode_array_from_baseline(), feedback_offset)
            );
            binop_asm.generate_shift_right_logical_with_feedback(t.p(), lhs, rhs, t_2, false)
        };
        self.return_(result);
    }

    #[inline]
    pub unsafe fn destroy(&self) { CodeStubAssembler::destroy(self); }

    #[inline]
    pub unsafe fn parameter(
        &self,
        index: BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Object> {
        CodeAssembler::parameter::<Object>(self, index as i32, loc)
    }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) { CodeStubAssembler::construct(self, state); }

    #[inline]
    pub unsafe fn unchecked_parameter(
        &self,
        index: BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices,
    ) -> TNode<IntPtrT> {
        CodeAssembler::unchecked_parameter::<IntPtrT>(self, index as i32)
    }
}

impl rt::Destroy for ShiftRightLogicalGenericBaselineAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ShiftRightLogicalGenericBaselineAssembler) {
        ShiftRightLogicalGenericBaselineAssembler::destroy(&*this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AddSmiGenericBaselineAssembler {
    pub base: CodeStubAssembler,
}

rt::derives!(AddSmiGenericBaselineAssembler, base: CodeStubAssembler);

impl AddSmiGenericBaselineAssembler {
    pub unsafe fn generate_add_smi_generic_baseline_impl(&self) {
        let lhs = self.parameter(
            BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices::Left,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1808_VALUE.p() }),
        );
        let rhs = self.parameter(
            BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices::Right,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1808_VALUE.p() }),
        );
        let feedback_offset =
            self.unchecked_parameter(BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices::FeedbackOffset);
        rt::object!(binop_asm = BinaryOpAssembler::construct(self.state()));
        let result: TNode<Object> = {
            rt::scoped!(function_3<TNode<Context>>, t = rt::function!(move || self.load_context_from_baseline()));
            rt::object!(
                function<*const __policy_storage, *mut TNode<Smi>>,
                t_2 =
                    binop_asm.make_embedded_feedback_updater(self.load_bytecode_array_from_baseline(), feedback_offset)
            );
            binop_asm.generate_add_with_feedback(t.p(), lhs, rhs, t_2, true)
        };
        self.return_(result);
    }

    #[inline]
    pub unsafe fn destroy(&self) { CodeStubAssembler::destroy(self); }
}

impl Generate {
    pub unsafe fn AddSmi_Generic_Baseline(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = AddSmiGenericBaselineAssembler::construct(state));
        state.set_initial_debug_information(
            c"AddSmi_Generic_Baseline".p(),
            c"../../src/builtins/builtins-number-gen.cc".p(),
            126,
        );
        assembler.emit_builtin_prolog(builtin::AddSmi_Generic_Baseline);
        assembler.generate_add_smi_generic_baseline_impl();
    }
}

impl AddSmiGenericBaselineAssembler {
    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) { CodeStubAssembler::construct(self, state); }

    #[inline]
    pub unsafe fn parameter(
        &self,
        index: BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Object> {
        CodeAssembler::parameter::<Object>(self, index as i32, loc)
    }

    #[inline]
    pub unsafe fn unchecked_parameter(
        &self,
        index: BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices,
    ) -> TNode<IntPtrT> {
        CodeAssembler::unchecked_parameter::<IntPtrT>(self, index as i32)
    }
}

impl rt::Destroy for AddSmiGenericBaselineAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut AddSmiGenericBaselineAssembler) { AddSmiGenericBaselineAssembler::destroy(&*this) }
}

impl Generate {
    pub unsafe fn SubtractSmi_Generic_Baseline(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = SubtractSmiGenericBaselineAssembler::construct(state));
        state.set_initial_debug_information(
            c"SubtractSmi_Generic_Baseline".p(),
            c"../../src/builtins/builtins-number-gen.cc".p(),
            127,
        );
        assembler.emit_builtin_prolog(builtin::SubtractSmi_Generic_Baseline);
        assembler.generate_subtract_smi_generic_baseline_impl();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SubtractSmiGenericBaselineAssembler {
    pub base: CodeStubAssembler,
}

rt::derives!(SubtractSmiGenericBaselineAssembler, base: CodeStubAssembler);

impl SubtractSmiGenericBaselineAssembler {
    pub unsafe fn generate_subtract_smi_generic_baseline_impl(&self) {
        let lhs = self.parameter(
            BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices::Left,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_186_VALUE.p() }),
        );
        let rhs = self.parameter(
            BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices::Right,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_186_VALUE.p() }),
        );
        let feedback_offset =
            self.unchecked_parameter(BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices::FeedbackOffset);
        rt::object!(binop_asm = BinaryOpAssembler::construct(self.state()));
        let result: TNode<Object> = {
            rt::scoped!(function_3<TNode<Context>>, t = rt::function!(move || self.load_context_from_baseline()));
            rt::object!(
                function<*const __policy_storage, *mut TNode<Smi>>,
                t_2 =
                    binop_asm.make_embedded_feedback_updater(self.load_bytecode_array_from_baseline(), feedback_offset)
            );
            binop_asm.generate_subtract_with_feedback(t.p(), lhs, rhs, t_2, true)
        };
        self.return_(result);
    }

    #[inline]
    pub unsafe fn destroy(&self) { CodeStubAssembler::destroy(self); }

    #[inline]
    pub unsafe fn parameter(
        &self,
        index: BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Object> {
        CodeAssembler::parameter::<Object>(self, index as i32, loc)
    }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) { CodeStubAssembler::construct(self, state); }

    #[inline]
    pub unsafe fn unchecked_parameter(
        &self,
        index: BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices,
    ) -> TNode<IntPtrT> {
        CodeAssembler::unchecked_parameter::<IntPtrT>(self, index as i32)
    }
}

impl rt::Destroy for SubtractSmiGenericBaselineAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut SubtractSmiGenericBaselineAssembler) {
        SubtractSmiGenericBaselineAssembler::destroy(&*this)
    }
}

impl Generate {
    pub unsafe fn MultiplySmi_Generic_Baseline(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = MultiplySmiGenericBaselineAssembler::construct(state));
        state.set_initial_debug_information(
            c"MultiplySmi_Generic_Baseline".p(),
            c"../../src/builtins/builtins-number-gen.cc".p(),
            128,
        );
        assembler.emit_builtin_prolog(builtin::MultiplySmi_Generic_Baseline);
        assembler.generate_multiply_smi_generic_baseline_impl();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MultiplySmiGenericBaselineAssembler {
    pub base: CodeStubAssembler,
}

rt::derives!(MultiplySmiGenericBaselineAssembler, base: CodeStubAssembler);

impl MultiplySmiGenericBaselineAssembler {
    pub unsafe fn generate_multiply_smi_generic_baseline_impl(&self) {
        let lhs = self.parameter(
            BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices::Left,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1235_VALUE.p() }),
        );
        let rhs = self.parameter(
            BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices::Right,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1235_VALUE.p() }),
        );
        let feedback_offset =
            self.unchecked_parameter(BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices::FeedbackOffset);
        rt::object!(binop_asm = BinaryOpAssembler::construct(self.state()));
        let result: TNode<Object> = {
            rt::scoped!(function_3<TNode<Context>>, t = rt::function!(move || self.load_context_from_baseline()));
            rt::object!(
                function<*const __policy_storage, *mut TNode<Smi>>,
                t_2 =
                    binop_asm.make_embedded_feedback_updater(self.load_bytecode_array_from_baseline(), feedback_offset)
            );
            binop_asm.generate_multiply_with_feedback(t.p(), lhs, rhs, t_2, true)
        };
        self.return_(result);
    }

    #[inline]
    pub unsafe fn destroy(&self) { CodeStubAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) { CodeStubAssembler::construct(self, state); }

    #[inline]
    pub unsafe fn parameter(
        &self,
        index: BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Object> {
        CodeAssembler::parameter::<Object>(self, index as i32, loc)
    }

    #[inline]
    pub unsafe fn unchecked_parameter(
        &self,
        index: BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices,
    ) -> TNode<IntPtrT> {
        CodeAssembler::unchecked_parameter::<IntPtrT>(self, index as i32)
    }
}

impl rt::Destroy for MultiplySmiGenericBaselineAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut MultiplySmiGenericBaselineAssembler) {
        MultiplySmiGenericBaselineAssembler::destroy(&*this)
    }
}

impl Generate {
    pub unsafe fn DivideSmi_Generic_Baseline(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = DivideSmiGenericBaselineAssembler::construct(state));
        state.set_initial_debug_information(
            c"DivideSmi_Generic_Baseline".p(),
            c"../../src/builtins/builtins-number-gen.cc".p(),
            129,
        );
        assembler.emit_builtin_prolog(builtin::DivideSmi_Generic_Baseline);
        assembler.generate_divide_smi_generic_baseline_impl();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DivideSmiGenericBaselineAssembler {
    pub base: CodeStubAssembler,
}

rt::derives!(DivideSmiGenericBaselineAssembler, base: CodeStubAssembler);

impl DivideSmiGenericBaselineAssembler {
    pub unsafe fn generate_divide_smi_generic_baseline_impl(&self) {
        let lhs = self.parameter(
            BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices::Left,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1628_VALUE.p() }),
        );
        let rhs = self.parameter(
            BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices::Right,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1628_VALUE.p() }),
        );
        let feedback_offset =
            self.unchecked_parameter(BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices::FeedbackOffset);
        rt::object!(binop_asm = BinaryOpAssembler::construct(self.state()));
        let result: TNode<Object> = {
            rt::scoped!(function_3<TNode<Context>>, t = rt::function!(move || self.load_context_from_baseline()));
            rt::object!(
                function<*const __policy_storage, *mut TNode<Smi>>,
                t_2 =
                    binop_asm.make_embedded_feedback_updater(self.load_bytecode_array_from_baseline(), feedback_offset)
            );
            binop_asm.generate_divide_with_feedback(t.p(), lhs, rhs, t_2, true)
        };
        self.return_(result);
    }

    #[inline]
    pub unsafe fn destroy(&self) { CodeStubAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) { CodeStubAssembler::construct(self, state); }

    #[inline]
    pub unsafe fn parameter(
        &self,
        index: BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Object> {
        CodeAssembler::parameter::<Object>(self, index as i32, loc)
    }

    #[inline]
    pub unsafe fn unchecked_parameter(
        &self,
        index: BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices,
    ) -> TNode<IntPtrT> {
        CodeAssembler::unchecked_parameter::<IntPtrT>(self, index as i32)
    }
}

impl rt::Destroy for DivideSmiGenericBaselineAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut DivideSmiGenericBaselineAssembler) {
        DivideSmiGenericBaselineAssembler::destroy(&*this)
    }
}

impl Generate {
    pub unsafe fn ModulusSmi_Generic_Baseline(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = ModulusSmiGenericBaselineAssembler::construct(state));
        state.set_initial_debug_information(
            c"ModulusSmi_Generic_Baseline".p(),
            c"../../src/builtins/builtins-number-gen.cc".p(),
            130,
        );
        assembler.emit_builtin_prolog(builtin::ModulusSmi_Generic_Baseline);
        assembler.generate_modulus_smi_generic_baseline_impl();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ModulusSmiGenericBaselineAssembler {
    pub base: CodeStubAssembler,
}

rt::derives!(ModulusSmiGenericBaselineAssembler, base: CodeStubAssembler);

impl ModulusSmiGenericBaselineAssembler {
    pub unsafe fn generate_modulus_smi_generic_baseline_impl(&self) {
        let lhs = self.parameter(
            BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices::Left,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1689_VALUE.p() }),
        );
        let rhs = self.parameter(
            BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices::Right,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1689_VALUE.p() }),
        );
        let feedback_offset =
            self.unchecked_parameter(BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices::FeedbackOffset);
        rt::object!(binop_asm = BinaryOpAssembler::construct(self.state()));
        let result: TNode<Object> = {
            rt::scoped!(function_3<TNode<Context>>, t = rt::function!(move || self.load_context_from_baseline()));
            rt::object!(
                function<*const __policy_storage, *mut TNode<Smi>>,
                t_2 =
                    binop_asm.make_embedded_feedback_updater(self.load_bytecode_array_from_baseline(), feedback_offset)
            );
            binop_asm.generate_modulus_with_feedback(t.p(), lhs, rhs, t_2, true)
        };
        self.return_(result);
    }

    #[inline]
    pub unsafe fn destroy(&self) { CodeStubAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) { CodeStubAssembler::construct(self, state); }

    #[inline]
    pub unsafe fn parameter(
        &self,
        index: BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Object> {
        CodeAssembler::parameter::<Object>(self, index as i32, loc)
    }

    #[inline]
    pub unsafe fn unchecked_parameter(
        &self,
        index: BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices,
    ) -> TNode<IntPtrT> {
        CodeAssembler::unchecked_parameter::<IntPtrT>(self, index as i32)
    }
}

impl rt::Destroy for ModulusSmiGenericBaselineAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ModulusSmiGenericBaselineAssembler) {
        ModulusSmiGenericBaselineAssembler::destroy(&*this)
    }
}

impl Generate {
    pub unsafe fn ExponentiateSmi_Generic_Baseline(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = ExponentiateSmiGenericBaselineAssembler::construct(state));
        state.set_initial_debug_information(
            c"ExponentiateSmi_Generic_Baseline".p(),
            c"../../src/builtins/builtins-number-gen.cc".p(),
            131,
        );
        assembler.emit_builtin_prolog(builtin::ExponentiateSmi_Generic_Baseline);
        assembler.generate_exponentiate_smi_generic_baseline_impl();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExponentiateSmiGenericBaselineAssembler {
    pub base: CodeStubAssembler,
}

rt::derives!(ExponentiateSmiGenericBaselineAssembler, base: CodeStubAssembler);

impl ExponentiateSmiGenericBaselineAssembler {
    pub unsafe fn generate_exponentiate_smi_generic_baseline_impl(&self) {
        let lhs = self.parameter(
            BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices::Left,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1757_VALUE.p() }),
        );
        let rhs = self.parameter(
            BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices::Right,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1757_VALUE.p() }),
        );
        let feedback_offset =
            self.unchecked_parameter(BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices::FeedbackOffset);
        rt::object!(binop_asm = BinaryOpAssembler::construct(self.state()));
        let result: TNode<Object> = {
            rt::scoped!(function_3<TNode<Context>>, t = rt::function!(move || self.load_context_from_baseline()));
            rt::object!(
                function<*const __policy_storage, *mut TNode<Smi>>,
                t_2 =
                    binop_asm.make_embedded_feedback_updater(self.load_bytecode_array_from_baseline(), feedback_offset)
            );
            binop_asm.generate_exponentiate_with_feedback(t.p(), lhs, rhs, t_2, true)
        };
        self.return_(result);
    }

    #[inline]
    pub unsafe fn destroy(&self) { CodeStubAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) { CodeStubAssembler::construct(self, state); }

    #[inline]
    pub unsafe fn parameter(
        &self,
        index: BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Object> {
        CodeAssembler::parameter::<Object>(self, index as i32, loc)
    }

    #[inline]
    pub unsafe fn unchecked_parameter(
        &self,
        index: BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices,
    ) -> TNode<IntPtrT> {
        CodeAssembler::unchecked_parameter::<IntPtrT>(self, index as i32)
    }
}

impl rt::Destroy for ExponentiateSmiGenericBaselineAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ExponentiateSmiGenericBaselineAssembler) {
        ExponentiateSmiGenericBaselineAssembler::destroy(&*this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitwiseOrSmiGenericBaselineAssembler {
    pub base: CodeStubAssembler,
}

rt::derives!(BitwiseOrSmiGenericBaselineAssembler, base: CodeStubAssembler);

impl BitwiseOrSmiGenericBaselineAssembler {
    pub unsafe fn generate_bitwise_or_smi_generic_baseline_impl(&self) {
        let lhs = self.parameter(
            BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices::Left,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1566_VALUE.p() }),
        );
        let rhs = self.parameter(
            BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices::Right,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1566_VALUE.p() }),
        );
        let feedback_offset =
            self.unchecked_parameter(BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices::FeedbackOffset);
        rt::object!(binop_asm = BinaryOpAssembler::construct(self.state()));
        let result: TNode<Object> = {
            rt::scoped!(function_3<TNode<Context>>, t = rt::function!(move || self.load_context_from_baseline()));
            rt::object!(
                function<*const __policy_storage, *mut TNode<Smi>>,
                t_2 =
                    binop_asm.make_embedded_feedback_updater(self.load_bytecode_array_from_baseline(), feedback_offset)
            );
            binop_asm.generate_bitwise_or_with_feedback(t.p(), lhs, rhs, t_2, true)
        };
        self.return_(result);
    }

    #[inline]
    pub unsafe fn destroy(&self) { CodeStubAssembler::destroy(self); }
}

impl Generate {
    pub unsafe fn BitwiseOrSmi_Generic_Baseline(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = BitwiseOrSmiGenericBaselineAssembler::construct(state));
        state.set_initial_debug_information(
            c"BitwiseOrSmi_Generic_Baseline".p(),
            c"../../src/builtins/builtins-number-gen.cc".p(),
            132,
        );
        assembler.emit_builtin_prolog(builtin::BitwiseOrSmi_Generic_Baseline);
        assembler.generate_bitwise_or_smi_generic_baseline_impl();
    }
}

impl BitwiseOrSmiGenericBaselineAssembler {
    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) { CodeStubAssembler::construct(self, state); }

    #[inline]
    pub unsafe fn parameter(
        &self,
        index: BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Object> {
        CodeAssembler::parameter::<Object>(self, index as i32, loc)
    }

    #[inline]
    pub unsafe fn unchecked_parameter(
        &self,
        index: BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices,
    ) -> TNode<IntPtrT> {
        CodeAssembler::unchecked_parameter::<IntPtrT>(self, index as i32)
    }
}

impl rt::Destroy for BitwiseOrSmiGenericBaselineAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut BitwiseOrSmiGenericBaselineAssembler) {
        BitwiseOrSmiGenericBaselineAssembler::destroy(&*this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitwiseXorSmiGenericBaselineAssembler {
    pub base: CodeStubAssembler,
}

rt::derives!(BitwiseXorSmiGenericBaselineAssembler, base: CodeStubAssembler);

impl BitwiseXorSmiGenericBaselineAssembler {
    pub unsafe fn generate_bitwise_xor_smi_generic_baseline_impl(&self) {
        let lhs = self.parameter(
            BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices::Left,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_788_VALUE.p() }),
        );
        let rhs = self.parameter(
            BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices::Right,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_788_VALUE.p() }),
        );
        let feedback_offset =
            self.unchecked_parameter(BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices::FeedbackOffset);
        rt::object!(binop_asm = BinaryOpAssembler::construct(self.state()));
        let result: TNode<Object> = {
            rt::scoped!(function_3<TNode<Context>>, t = rt::function!(move || self.load_context_from_baseline()));
            rt::object!(
                function<*const __policy_storage, *mut TNode<Smi>>,
                t_2 =
                    binop_asm.make_embedded_feedback_updater(self.load_bytecode_array_from_baseline(), feedback_offset)
            );
            binop_asm.generate_bitwise_xor_with_feedback(t.p(), lhs, rhs, t_2, true)
        };
        self.return_(result);
    }

    #[inline]
    pub unsafe fn destroy(&self) { CodeStubAssembler::destroy(self); }
}

impl Generate {
    pub unsafe fn BitwiseXorSmi_Generic_Baseline(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = BitwiseXorSmiGenericBaselineAssembler::construct(state));
        state.set_initial_debug_information(
            c"BitwiseXorSmi_Generic_Baseline".p(),
            c"../../src/builtins/builtins-number-gen.cc".p(),
            133,
        );
        assembler.emit_builtin_prolog(builtin::BitwiseXorSmi_Generic_Baseline);
        assembler.generate_bitwise_xor_smi_generic_baseline_impl();
    }
}

impl BitwiseXorSmiGenericBaselineAssembler {
    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) { CodeStubAssembler::construct(self, state); }

    #[inline]
    pub unsafe fn parameter(
        &self,
        index: BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Object> {
        CodeAssembler::parameter::<Object>(self, index as i32, loc)
    }

    #[inline]
    pub unsafe fn unchecked_parameter(
        &self,
        index: BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices,
    ) -> TNode<IntPtrT> {
        CodeAssembler::unchecked_parameter::<IntPtrT>(self, index as i32)
    }
}

impl rt::Destroy for BitwiseXorSmiGenericBaselineAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut BitwiseXorSmiGenericBaselineAssembler) {
        BitwiseXorSmiGenericBaselineAssembler::destroy(&*this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitwiseAndSmiGenericBaselineAssembler {
    pub base: CodeStubAssembler,
}

rt::derives!(BitwiseAndSmiGenericBaselineAssembler, base: CodeStubAssembler);

impl BitwiseAndSmiGenericBaselineAssembler {
    pub unsafe fn generate_bitwise_and_smi_generic_baseline_impl(&self) {
        let lhs = self.parameter(
            BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices::Left,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_230_VALUE.p() }),
        );
        let rhs = self.parameter(
            BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices::Right,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_230_VALUE.p() }),
        );
        let feedback_offset =
            self.unchecked_parameter(BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices::FeedbackOffset);
        rt::object!(binop_asm = BinaryOpAssembler::construct(self.state()));
        let result: TNode<Object> = {
            rt::scoped!(function_3<TNode<Context>>, t = rt::function!(move || self.load_context_from_baseline()));
            rt::object!(
                function<*const __policy_storage, *mut TNode<Smi>>,
                t_2 =
                    binop_asm.make_embedded_feedback_updater(self.load_bytecode_array_from_baseline(), feedback_offset)
            );
            binop_asm.generate_bitwise_and_with_feedback(t.p(), lhs, rhs, t_2, true)
        };
        self.return_(result);
    }

    #[inline]
    pub unsafe fn destroy(&self) { CodeStubAssembler::destroy(self); }
}

impl Generate {
    pub unsafe fn BitwiseAndSmi_Generic_Baseline(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = BitwiseAndSmiGenericBaselineAssembler::construct(state));
        state.set_initial_debug_information(
            c"BitwiseAndSmi_Generic_Baseline".p(),
            c"../../src/builtins/builtins-number-gen.cc".p(),
            134,
        );
        assembler.emit_builtin_prolog(builtin::BitwiseAndSmi_Generic_Baseline);
        assembler.generate_bitwise_and_smi_generic_baseline_impl();
    }
}

impl BitwiseAndSmiGenericBaselineAssembler {
    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) { CodeStubAssembler::construct(self, state); }

    #[inline]
    pub unsafe fn parameter(
        &self,
        index: BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Object> {
        CodeAssembler::parameter::<Object>(self, index as i32, loc)
    }

    #[inline]
    pub unsafe fn unchecked_parameter(
        &self,
        index: BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices,
    ) -> TNode<IntPtrT> {
        CodeAssembler::unchecked_parameter::<IntPtrT>(self, index as i32)
    }
}

impl rt::Destroy for BitwiseAndSmiGenericBaselineAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut BitwiseAndSmiGenericBaselineAssembler) {
        BitwiseAndSmiGenericBaselineAssembler::destroy(&*this)
    }
}

impl Generate {
    pub unsafe fn ShiftLeftSmi_Generic_Baseline(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = ShiftLeftSmiGenericBaselineAssembler::construct(state));
        state.set_initial_debug_information(
            c"ShiftLeftSmi_Generic_Baseline".p(),
            c"../../src/builtins/builtins-number-gen.cc".p(),
            135,
        );
        assembler.emit_builtin_prolog(builtin::ShiftLeftSmi_Generic_Baseline);
        assembler.generate_shift_left_smi_generic_baseline_impl();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ShiftLeftSmiGenericBaselineAssembler {
    pub base: CodeStubAssembler,
}

rt::derives!(ShiftLeftSmiGenericBaselineAssembler, base: CodeStubAssembler);

impl ShiftLeftSmiGenericBaselineAssembler {
    pub unsafe fn generate_shift_left_smi_generic_baseline_impl(&self) {
        let lhs = self.parameter(
            BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices::Left,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1858_VALUE.p() }),
        );
        let rhs = self.parameter(
            BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices::Right,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1858_VALUE.p() }),
        );
        let feedback_offset =
            self.unchecked_parameter(BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices::FeedbackOffset);
        rt::object!(binop_asm = BinaryOpAssembler::construct(self.state()));
        let result: TNode<Object> = {
            rt::scoped!(function_3<TNode<Context>>, t = rt::function!(move || self.load_context_from_baseline()));
            rt::object!(
                function<*const __policy_storage, *mut TNode<Smi>>,
                t_2 =
                    binop_asm.make_embedded_feedback_updater(self.load_bytecode_array_from_baseline(), feedback_offset)
            );
            binop_asm.generate_shift_left_with_feedback(t.p(), lhs, rhs, t_2, true)
        };
        self.return_(result);
    }

    #[inline]
    pub unsafe fn destroy(&self) { CodeStubAssembler::destroy(self); }

    #[inline]
    pub unsafe fn parameter(
        &self,
        index: BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Object> {
        CodeAssembler::parameter::<Object>(self, index as i32, loc)
    }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) { CodeStubAssembler::construct(self, state); }

    #[inline]
    pub unsafe fn unchecked_parameter(
        &self,
        index: BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices,
    ) -> TNode<IntPtrT> {
        CodeAssembler::unchecked_parameter::<IntPtrT>(self, index as i32)
    }
}

impl rt::Destroy for ShiftLeftSmiGenericBaselineAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ShiftLeftSmiGenericBaselineAssembler) {
        ShiftLeftSmiGenericBaselineAssembler::destroy(&*this)
    }
}

impl Generate {
    pub unsafe fn ShiftRightSmi_Generic_Baseline(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = ShiftRightSmiGenericBaselineAssembler::construct(state));
        state.set_initial_debug_information(
            c"ShiftRightSmi_Generic_Baseline".p(),
            c"../../src/builtins/builtins-number-gen.cc".p(),
            136,
        );
        assembler.emit_builtin_prolog(builtin::ShiftRightSmi_Generic_Baseline);
        assembler.generate_shift_right_smi_generic_baseline_impl();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ShiftRightSmiGenericBaselineAssembler {
    pub base: CodeStubAssembler,
}

rt::derives!(ShiftRightSmiGenericBaselineAssembler, base: CodeStubAssembler);

impl ShiftRightSmiGenericBaselineAssembler {
    pub unsafe fn generate_shift_right_smi_generic_baseline_impl(&self) {
        let lhs = self.parameter(
            BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices::Left,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_432_VALUE.p() }),
        );
        let rhs = self.parameter(
            BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices::Right,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_432_VALUE.p() }),
        );
        let feedback_offset =
            self.unchecked_parameter(BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices::FeedbackOffset);
        rt::object!(binop_asm = BinaryOpAssembler::construct(self.state()));
        let result: TNode<Object> = {
            rt::scoped!(function_3<TNode<Context>>, t = rt::function!(move || self.load_context_from_baseline()));
            rt::object!(
                function<*const __policy_storage, *mut TNode<Smi>>,
                t_2 =
                    binop_asm.make_embedded_feedback_updater(self.load_bytecode_array_from_baseline(), feedback_offset)
            );
            binop_asm.generate_shift_right_with_feedback(t.p(), lhs, rhs, t_2, true)
        };
        self.return_(result);
    }

    #[inline]
    pub unsafe fn destroy(&self) { CodeStubAssembler::destroy(self); }

    #[inline]
    pub unsafe fn parameter(
        &self,
        index: BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Object> {
        CodeAssembler::parameter::<Object>(self, index as i32, loc)
    }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) { CodeStubAssembler::construct(self, state); }

    #[inline]
    pub unsafe fn unchecked_parameter(
        &self,
        index: BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices,
    ) -> TNode<IntPtrT> {
        CodeAssembler::unchecked_parameter::<IntPtrT>(self, index as i32)
    }
}

impl rt::Destroy for ShiftRightSmiGenericBaselineAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ShiftRightSmiGenericBaselineAssembler) {
        ShiftRightSmiGenericBaselineAssembler::destroy(&*this)
    }
}

impl Generate {
    pub unsafe fn ShiftRightLogicalSmi_Generic_Baseline(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = ShiftRightLogicalSmiGenericBaselineAssembler::construct(state));
        state.set_initial_debug_information(
            c"ShiftRightLogicalSmi_Generic_Baseline".p(),
            c"../../src/builtins/builtins-number-gen.cc".p(),
            137,
        );
        assembler.emit_builtin_prolog(builtin::ShiftRightLogicalSmi_Generic_Baseline);
        assembler.generate_shift_right_logical_smi_generic_baseline_impl();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ShiftRightLogicalSmiGenericBaselineAssembler {
    pub base: CodeStubAssembler,
}

rt::derives!(ShiftRightLogicalSmiGenericBaselineAssembler, base: CodeStubAssembler);

impl ShiftRightLogicalSmiGenericBaselineAssembler {
    pub unsafe fn generate_shift_right_logical_smi_generic_baseline_impl(&self) {
        let lhs = self.parameter(
            BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices::Left,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1026_VALUE.p() }),
        );
        let rhs = self.parameter(
            BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices::Right,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1026_VALUE.p() }),
        );
        let feedback_offset =
            self.unchecked_parameter(BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices::FeedbackOffset);
        rt::object!(binop_asm = BinaryOpAssembler::construct(self.state()));
        let result: TNode<Object> = {
            rt::scoped!(function_3<TNode<Context>>, t = rt::function!(move || self.load_context_from_baseline()));
            rt::object!(
                function<*const __policy_storage, *mut TNode<Smi>>,
                t_2 =
                    binop_asm.make_embedded_feedback_updater(self.load_bytecode_array_from_baseline(), feedback_offset)
            );
            binop_asm.generate_shift_right_logical_with_feedback(t.p(), lhs, rhs, t_2, true)
        };
        self.return_(result);
    }

    #[inline]
    pub unsafe fn destroy(&self) { CodeStubAssembler::destroy(self); }

    #[inline]
    pub unsafe fn parameter(
        &self,
        index: BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Object> {
        CodeAssembler::parameter::<Object>(self, index as i32, loc)
    }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) { CodeStubAssembler::construct(self, state); }

    #[inline]
    pub unsafe fn unchecked_parameter(
        &self,
        index: BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices,
    ) -> TNode<IntPtrT> {
        CodeAssembler::unchecked_parameter::<IntPtrT>(self, index as i32)
    }
}

impl rt::Destroy for ShiftRightLogicalSmiGenericBaselineAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ShiftRightLogicalSmiGenericBaselineAssembler) {
        ShiftRightLogicalSmiGenericBaselineAssembler::destroy(&*this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitwiseNotWithFeedbackAssembler {
    pub base: CodeStubAssembler,
}

rt::derives!(BitwiseNotWithFeedbackAssembler, base: CodeStubAssembler);

impl BitwiseNotWithFeedbackAssembler {
    pub unsafe fn generate_bitwise_not_with_feedback_impl(&self) {
        let value = self.parameter::<Object>(
            UnaryOpWithEmbeddedFeedbackDescriptorParameterIndices::Value,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1468_VALUE.p() }),
        );
        let context = self.parameter::<Context>(
            UnaryOpWithEmbeddedFeedbackDescriptorParameterIndices::CONTEXT,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1468_VALUE.p() }),
        );
        let bytecode_array = self.parameter::<BytecodeArray>(
            UnaryOpWithEmbeddedFeedbackDescriptorParameterIndices::BytecodeArray,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1468_VALUE.p() }),
        );
        let feedback_offset =
            self.unchecked_parameter(UnaryOpWithEmbeddedFeedbackDescriptorParameterIndices::FeedbackOffset);
        rt::object!(a = UnaryOpAssembler::construct(self.state()));
        let result: TNode<Object> = {
            rt::object!(
                function<*const __policy_storage, *mut TNode<Smi>>,
                t = a.make_embedded_feedback_updater(bytecode_array, feedback_offset)
            );
            a.generate_bitwise_not_with_feedback(context, value, t)
        };
        self.return_(result);
    }

    #[inline]
    pub unsafe fn destroy(&self) { CodeStubAssembler::destroy(self); }
}

impl Generate {
    pub unsafe fn BitwiseNot_WithFeedback(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = BitwiseNotWithFeedbackAssembler::construct(state));
        state.set_initial_debug_information(
            c"BitwiseNot_WithFeedback".p(),
            c"../../src/builtins/builtins-number-gen.cc".p(),
            157,
        );
        assembler.emit_builtin_prolog(builtin::BitwiseNot_WithFeedback);
        assembler.generate_bitwise_not_with_feedback_impl();
    }
}

impl BitwiseNotWithFeedbackAssembler {
    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) { CodeStubAssembler::construct(self, state); }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        &self,
        index: UnaryOpWithEmbeddedFeedbackDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<T>
    where
        CodeAssembler: Parameter<T>,
    {
        <CodeAssembler as Parameter<T>>::parameter(self, index as i32, loc)
    }

    #[inline]
    pub unsafe fn unchecked_parameter(
        &self,
        index: UnaryOpWithEmbeddedFeedbackDescriptorParameterIndices,
    ) -> TNode<IntPtrT> {
        CodeAssembler::unchecked_parameter::<IntPtrT>(self, index as i32)
    }
}

impl rt::Destroy for BitwiseNotWithFeedbackAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut BitwiseNotWithFeedbackAssembler) { BitwiseNotWithFeedbackAssembler::destroy(&*this) }
}

impl Generate {
    pub unsafe fn Decrement_WithFeedback(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = DecrementWithFeedbackAssembler::construct(state));
        state.set_initial_debug_information(
            c"Decrement_WithFeedback".p(),
            c"../../src/builtins/builtins-number-gen.cc".p(),
            159,
        );
        assembler.emit_builtin_prolog(builtin::Decrement_WithFeedback);
        assembler.generate_decrement_with_feedback_impl();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DecrementWithFeedbackAssembler {
    pub base: CodeStubAssembler,
}

rt::derives!(DecrementWithFeedbackAssembler, base: CodeStubAssembler);

impl DecrementWithFeedbackAssembler {
    pub unsafe fn generate_decrement_with_feedback_impl(&self) {
        let value = self.parameter::<Object>(
            UnaryOpWithEmbeddedFeedbackDescriptorParameterIndices::Value,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_553_VALUE.p() }),
        );
        let context = self.parameter::<Context>(
            UnaryOpWithEmbeddedFeedbackDescriptorParameterIndices::CONTEXT,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_553_VALUE.p() }),
        );
        let bytecode_array = self.parameter::<BytecodeArray>(
            UnaryOpWithEmbeddedFeedbackDescriptorParameterIndices::BytecodeArray,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_553_VALUE.p() }),
        );
        let feedback_offset =
            self.unchecked_parameter(UnaryOpWithEmbeddedFeedbackDescriptorParameterIndices::FeedbackOffset);
        rt::object!(a = UnaryOpAssembler::construct(self.state()));
        let result: TNode<Object> = {
            rt::object!(
                function<*const __policy_storage, *mut TNode<Smi>>,
                t = a.make_embedded_feedback_updater(bytecode_array, feedback_offset)
            );
            a.generate_decrement_with_feedback(context, value, t)
        };
        self.return_(result);
    }

    #[inline]
    pub unsafe fn destroy(&self) { CodeStubAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) { CodeStubAssembler::construct(self, state); }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        &self,
        index: UnaryOpWithEmbeddedFeedbackDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<T>
    where
        CodeAssembler: Parameter<T>,
    {
        <CodeAssembler as Parameter<T>>::parameter(self, index as i32, loc)
    }

    #[inline]
    pub unsafe fn unchecked_parameter(
        &self,
        index: UnaryOpWithEmbeddedFeedbackDescriptorParameterIndices,
    ) -> TNode<IntPtrT> {
        CodeAssembler::unchecked_parameter::<IntPtrT>(self, index as i32)
    }
}

impl rt::Destroy for DecrementWithFeedbackAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut DecrementWithFeedbackAssembler) { DecrementWithFeedbackAssembler::destroy(&*this) }
}

impl Generate {
    pub unsafe fn Increment_WithFeedback(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = IncrementWithFeedbackAssembler::construct(state));
        state.set_initial_debug_information(
            c"Increment_WithFeedback".p(),
            c"../../src/builtins/builtins-number-gen.cc".p(),
            160,
        );
        assembler.emit_builtin_prolog(builtin::Increment_WithFeedback);
        assembler.generate_increment_with_feedback_impl();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IncrementWithFeedbackAssembler {
    pub base: CodeStubAssembler,
}

rt::derives!(IncrementWithFeedbackAssembler, base: CodeStubAssembler);

impl IncrementWithFeedbackAssembler {
    pub unsafe fn generate_increment_with_feedback_impl(&self) {
        let value = self.parameter::<Object>(
            UnaryOpWithEmbeddedFeedbackDescriptorParameterIndices::Value,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_324_VALUE.p() }),
        );
        let context = self.parameter::<Context>(
            UnaryOpWithEmbeddedFeedbackDescriptorParameterIndices::CONTEXT,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_324_VALUE.p() }),
        );
        let bytecode_array = self.parameter::<BytecodeArray>(
            UnaryOpWithEmbeddedFeedbackDescriptorParameterIndices::BytecodeArray,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_324_VALUE.p() }),
        );
        let feedback_offset =
            self.unchecked_parameter(UnaryOpWithEmbeddedFeedbackDescriptorParameterIndices::FeedbackOffset);
        rt::object!(a = UnaryOpAssembler::construct(self.state()));
        let result: TNode<Object> = {
            rt::object!(
                function<*const __policy_storage, *mut TNode<Smi>>,
                t = a.make_embedded_feedback_updater(bytecode_array, feedback_offset)
            );
            a.generate_increment_with_feedback(context, value, t)
        };
        self.return_(result);
    }

    #[inline]
    pub unsafe fn destroy(&self) { CodeStubAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) { CodeStubAssembler::construct(self, state); }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        &self,
        index: UnaryOpWithEmbeddedFeedbackDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<T>
    where
        CodeAssembler: Parameter<T>,
    {
        <CodeAssembler as Parameter<T>>::parameter(self, index as i32, loc)
    }

    #[inline]
    pub unsafe fn unchecked_parameter(
        &self,
        index: UnaryOpWithEmbeddedFeedbackDescriptorParameterIndices,
    ) -> TNode<IntPtrT> {
        CodeAssembler::unchecked_parameter::<IntPtrT>(self, index as i32)
    }
}

impl rt::Destroy for IncrementWithFeedbackAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut IncrementWithFeedbackAssembler) { IncrementWithFeedbackAssembler::destroy(&*this) }
}

impl Generate {
    pub unsafe fn Negate_WithFeedback(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = NegateWithFeedbackAssembler::construct(state));
        state.set_initial_debug_information(
            c"Negate_WithFeedback".p(),
            c"../../src/builtins/builtins-number-gen.cc".p(),
            161,
        );
        assembler.emit_builtin_prolog(builtin::Negate_WithFeedback);
        assembler.generate_negate_with_feedback_impl();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NegateWithFeedbackAssembler {
    pub base: CodeStubAssembler,
}

rt::derives!(NegateWithFeedbackAssembler, base: CodeStubAssembler);

impl NegateWithFeedbackAssembler {
    pub unsafe fn generate_negate_with_feedback_impl(&self) {
        let value = self.parameter::<Object>(
            UnaryOpWithEmbeddedFeedbackDescriptorParameterIndices::Value,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1893_VALUE.p() }),
        );
        let context = self.parameter::<Context>(
            UnaryOpWithEmbeddedFeedbackDescriptorParameterIndices::CONTEXT,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1893_VALUE.p() }),
        );
        let bytecode_array = self.parameter::<BytecodeArray>(
            UnaryOpWithEmbeddedFeedbackDescriptorParameterIndices::BytecodeArray,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1893_VALUE.p() }),
        );
        let feedback_offset =
            self.unchecked_parameter(UnaryOpWithEmbeddedFeedbackDescriptorParameterIndices::FeedbackOffset);
        rt::object!(a = UnaryOpAssembler::construct(self.state()));
        let result: TNode<Object> = {
            rt::object!(
                function<*const __policy_storage, *mut TNode<Smi>>,
                t = a.make_embedded_feedback_updater(bytecode_array, feedback_offset)
            );
            a.generate_negate_with_feedback(context, value, t)
        };
        self.return_(result);
    }

    #[inline]
    pub unsafe fn destroy(&self) { CodeStubAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) { CodeStubAssembler::construct(self, state); }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        &self,
        index: UnaryOpWithEmbeddedFeedbackDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<T>
    where
        CodeAssembler: Parameter<T>,
    {
        <CodeAssembler as Parameter<T>>::parameter(self, index as i32, loc)
    }

    #[inline]
    pub unsafe fn unchecked_parameter(
        &self,
        index: UnaryOpWithEmbeddedFeedbackDescriptorParameterIndices,
    ) -> TNode<IntPtrT> {
        CodeAssembler::unchecked_parameter::<IntPtrT>(self, index as i32)
    }
}

impl rt::Destroy for NegateWithFeedbackAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut NegateWithFeedbackAssembler) { NegateWithFeedbackAssembler::destroy(&*this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitwiseNotGenericBaselineAssembler {
    pub base: CodeStubAssembler,
}

rt::derives!(BitwiseNotGenericBaselineAssembler, base: CodeStubAssembler);

impl BitwiseNotGenericBaselineAssembler {
    pub unsafe fn generate_bitwise_not_generic_baseline_impl(&self) {
        let value = self.parameter(
            UnaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices::Value,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1971_VALUE.p() }),
        );
        let feedback_offset =
            self.unchecked_parameter(UnaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices::FeedbackOffset);
        rt::object!(a = UnaryOpAssembler::construct(self.state()));
        let result: TNode<Object> = {
            let a_2 = self.load_context_from_baseline();
            rt::object!(
                function<*const __policy_storage, *mut TNode<Smi>>,
                t = a.make_embedded_feedback_updater(self.load_bytecode_array_from_baseline(), feedback_offset)
            );
            a.generate_bitwise_not_with_feedback(a_2, value, t)
        };
        self.return_(result);
    }

    #[inline]
    pub unsafe fn destroy(&self) { CodeStubAssembler::destroy(self); }
}

impl Generate {
    pub unsafe fn BitwiseNot_Generic_Baseline(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = BitwiseNotGenericBaselineAssembler::construct(state));
        state.set_initial_debug_information(
            c"BitwiseNot_Generic_Baseline".p(),
            c"../../src/builtins/builtins-number-gen.cc".p(),
            176,
        );
        assembler.emit_builtin_prolog(builtin::BitwiseNot_Generic_Baseline);
        assembler.generate_bitwise_not_generic_baseline_impl();
    }
}

impl BitwiseNotGenericBaselineAssembler {
    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) { CodeStubAssembler::construct(self, state); }

    #[inline]
    pub unsafe fn parameter(
        &self,
        index: UnaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Object> {
        CodeAssembler::parameter::<Object>(self, index as i32, loc)
    }

    #[inline]
    pub unsafe fn unchecked_parameter(
        &self,
        index: UnaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices,
    ) -> TNode<IntPtrT> {
        CodeAssembler::unchecked_parameter::<IntPtrT>(self, index as i32)
    }
}

impl rt::Destroy for BitwiseNotGenericBaselineAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut BitwiseNotGenericBaselineAssembler) {
        BitwiseNotGenericBaselineAssembler::destroy(&*this)
    }
}

impl Generate {
    pub unsafe fn Decrement_Generic_Baseline(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = DecrementGenericBaselineAssembler::construct(state));
        state.set_initial_debug_information(
            c"Decrement_Generic_Baseline".p(),
            c"../../src/builtins/builtins-number-gen.cc".p(),
            177,
        );
        assembler.emit_builtin_prolog(builtin::Decrement_Generic_Baseline);
        assembler.generate_decrement_generic_baseline_impl();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DecrementGenericBaselineAssembler {
    pub base: CodeStubAssembler,
}

rt::derives!(DecrementGenericBaselineAssembler, base: CodeStubAssembler);

impl DecrementGenericBaselineAssembler {
    pub unsafe fn generate_decrement_generic_baseline_impl(&self) {
        let value = self.parameter(
            UnaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices::Value,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_582_VALUE.p() }),
        );
        let feedback_offset =
            self.unchecked_parameter(UnaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices::FeedbackOffset);
        rt::object!(a = UnaryOpAssembler::construct(self.state()));
        let result: TNode<Object> = {
            let a_2 = self.load_context_from_baseline();
            rt::object!(
                function<*const __policy_storage, *mut TNode<Smi>>,
                t = a.make_embedded_feedback_updater(self.load_bytecode_array_from_baseline(), feedback_offset)
            );
            a.generate_decrement_with_feedback(a_2, value, t)
        };
        self.return_(result);
    }

    #[inline]
    pub unsafe fn destroy(&self) { CodeStubAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) { CodeStubAssembler::construct(self, state); }

    #[inline]
    pub unsafe fn parameter(
        &self,
        index: UnaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Object> {
        CodeAssembler::parameter::<Object>(self, index as i32, loc)
    }

    #[inline]
    pub unsafe fn unchecked_parameter(
        &self,
        index: UnaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices,
    ) -> TNode<IntPtrT> {
        CodeAssembler::unchecked_parameter::<IntPtrT>(self, index as i32)
    }
}

impl rt::Destroy for DecrementGenericBaselineAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut DecrementGenericBaselineAssembler) {
        DecrementGenericBaselineAssembler::destroy(&*this)
    }
}

impl Generate {
    pub unsafe fn Increment_Generic_Baseline(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = IncrementGenericBaselineAssembler::construct(state));
        state.set_initial_debug_information(
            c"Increment_Generic_Baseline".p(),
            c"../../src/builtins/builtins-number-gen.cc".p(),
            178,
        );
        assembler.emit_builtin_prolog(builtin::Increment_Generic_Baseline);
        assembler.generate_increment_generic_baseline_impl();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IncrementGenericBaselineAssembler {
    pub base: CodeStubAssembler,
}

rt::derives!(IncrementGenericBaselineAssembler, base: CodeStubAssembler);

impl IncrementGenericBaselineAssembler {
    pub unsafe fn generate_increment_generic_baseline_impl(&self) {
        let value = self.parameter(
            UnaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices::Value,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_2066_VALUE.p() }),
        );
        let feedback_offset =
            self.unchecked_parameter(UnaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices::FeedbackOffset);
        rt::object!(a = UnaryOpAssembler::construct(self.state()));
        let result: TNode<Object> = {
            let a_2 = self.load_context_from_baseline();
            rt::object!(
                function<*const __policy_storage, *mut TNode<Smi>>,
                t = a.make_embedded_feedback_updater(self.load_bytecode_array_from_baseline(), feedback_offset)
            );
            a.generate_increment_with_feedback(a_2, value, t)
        };
        self.return_(result);
    }

    #[inline]
    pub unsafe fn destroy(&self) { CodeStubAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) { CodeStubAssembler::construct(self, state); }

    #[inline]
    pub unsafe fn parameter(
        &self,
        index: UnaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Object> {
        CodeAssembler::parameter::<Object>(self, index as i32, loc)
    }

    #[inline]
    pub unsafe fn unchecked_parameter(
        &self,
        index: UnaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices,
    ) -> TNode<IntPtrT> {
        CodeAssembler::unchecked_parameter::<IntPtrT>(self, index as i32)
    }
}

impl rt::Destroy for IncrementGenericBaselineAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut IncrementGenericBaselineAssembler) {
        IncrementGenericBaselineAssembler::destroy(&*this)
    }
}

impl Generate {
    pub unsafe fn Negate_Generic_Baseline(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = NegateGenericBaselineAssembler::construct(state));
        state.set_initial_debug_information(
            c"Negate_Generic_Baseline".p(),
            c"../../src/builtins/builtins-number-gen.cc".p(),
            179,
        );
        assembler.emit_builtin_prolog(builtin::Negate_Generic_Baseline);
        assembler.generate_negate_generic_baseline_impl();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NegateGenericBaselineAssembler {
    pub base: CodeStubAssembler,
}

rt::derives!(NegateGenericBaselineAssembler, base: CodeStubAssembler);

impl NegateGenericBaselineAssembler {
    pub unsafe fn generate_negate_generic_baseline_impl(&self) {
        let value = self.parameter(
            UnaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices::Value,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_323_VALUE.p() }),
        );
        let feedback_offset =
            self.unchecked_parameter(UnaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices::FeedbackOffset);
        rt::object!(a = UnaryOpAssembler::construct(self.state()));
        let result: TNode<Object> = {
            let a_2 = self.load_context_from_baseline();
            rt::object!(
                function<*const __policy_storage, *mut TNode<Smi>>,
                t = a.make_embedded_feedback_updater(self.load_bytecode_array_from_baseline(), feedback_offset)
            );
            a.generate_negate_with_feedback(a_2, value, t)
        };
        self.return_(result);
    }

    #[inline]
    pub unsafe fn destroy(&self) { CodeStubAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) { CodeStubAssembler::construct(self, state); }

    #[inline]
    pub unsafe fn parameter(
        &self,
        index: UnaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Object> {
        CodeAssembler::parameter::<Object>(self, index as i32, loc)
    }

    #[inline]
    pub unsafe fn unchecked_parameter(
        &self,
        index: UnaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices,
    ) -> TNode<IntPtrT> {
        CodeAssembler::unchecked_parameter::<IntPtrT>(self, index as i32)
    }
}

impl rt::Destroy for NegateGenericBaselineAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut NegateGenericBaselineAssembler) { NegateGenericBaselineAssembler::destroy(&*this) }
}

impl Generate {
    pub unsafe fn LessThan_WithEmbeddedFeedback(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = LessThanWithEmbeddedFeedbackAssembler::construct(state));
        state.set_initial_debug_information(
            c"LessThan_WithEmbeddedFeedback".p(),
            c"../../src/builtins/builtins-number-gen.cc".p(),
            213,
        );
        assembler.emit_builtin_prolog(builtin::LessThan_WithEmbeddedFeedback);
        assembler.generate_less_than_with_embedded_feedback_impl();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LessThanWithEmbeddedFeedbackAssembler {
    pub base: CodeStubAssembler,
}

rt::derives!(LessThanWithEmbeddedFeedbackAssembler, base: CodeStubAssembler);

impl LessThanWithEmbeddedFeedbackAssembler {
    pub unsafe fn generate_less_than_with_embedded_feedback_impl(&self) {
        let lhs = self.parameter::<Object>(
            CompareWithEmbeddedFeedbackDescriptorParameterIndices::Left,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1646_VALUE.p() }),
        );
        let rhs = self.parameter::<Object>(
            CompareWithEmbeddedFeedbackDescriptorParameterIndices::Right,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1646_VALUE.p() }),
        );
        let context = self.parameter::<Context>(
            CompareWithEmbeddedFeedbackDescriptorParameterIndices::CONTEXT,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1646_VALUE.p() }),
        );
        let bytecode_array = self.parameter::<BytecodeArray>(
            CompareWithEmbeddedFeedbackDescriptorParameterIndices::BytecodeArray,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1646_VALUE.p() }),
        );
        let feedback_offset =
            self.unchecked_parameter(CompareWithEmbeddedFeedbackDescriptorParameterIndices::FeedbackOffset);
        rt::object!(
            TypedCodeAssemblerVariable<Smi>,
            var_type_feedback = TypedCodeAssemblerVariable::<Smi>::construct::<
                { PHI_MACHINE_REPRESENTATION_OF_SMI as u8 },
            >(self.base_code_assembler.p())
        );
        rt::object!(
            TypedCodeAssemblerVariable<Object>,
            var_exception = TypedCodeAssemblerVariable::<Object>::construct::<
                { PHI_MACHINE_REPRESENTATION_OF_OBJECT as u8 },
            >(self.base_code_assembler.p())
        );
        rt::object!(
            if_exception =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::Deferred)
        );
        let result: TNode<Boolean> = {
            rt::object!(
                handler = ScopedExceptionHandler::construct_code_assembler_label(
                    self.base_code_assembler.p(),
                    if_exception,
                    var_exception
                )
            );
            self.relational_comparison(Operation::LessThan, lhs, rhs, context, var_type_feedback)
        };
        self.update_embedded_feedback::<EmbeddedFeedbackTraitsCompareOperationFeedback, 5>(
            var_type_feedback.value(),
            bytecode_array,
            feedback_offset,
        );
        self.return_(TNode::from_t_node_boolean(result));
        self.bind(if_exception);
        self.update_embedded_feedback::<EmbeddedFeedbackTraitsCompareOperationFeedback, 5>(
            var_type_feedback.value(),
            bytecode_array,
            feedback_offset,
        );
        self.call_runtime_with_arg::<Object>(
            FunctionId::ReThrow,
            TNode::from_t_node_context(context),
            var_exception.value(),
        );
        self.unreachable();
    }

    #[inline]
    pub unsafe fn destroy(&self) { CodeStubAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) { CodeStubAssembler::construct(self, state); }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        &self,
        index: CompareWithEmbeddedFeedbackDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<T>
    where
        CodeAssembler: Parameter<T>,
    {
        <CodeAssembler as Parameter<T>>::parameter(self, index as i32, loc)
    }

    #[inline]
    pub unsafe fn unchecked_parameter(
        &self,
        index: CompareWithEmbeddedFeedbackDescriptorParameterIndices,
    ) -> TNode<IntPtrT> {
        CodeAssembler::unchecked_parameter::<IntPtrT>(self, index as i32)
    }
}

impl rt::Destroy for LessThanWithEmbeddedFeedbackAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut LessThanWithEmbeddedFeedbackAssembler) {
        LessThanWithEmbeddedFeedbackAssembler::destroy(&*this)
    }
}

impl Generate {
    pub unsafe fn LessThanOrEqual_WithEmbeddedFeedback(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = LessThanOrEqualWithEmbeddedFeedbackAssembler::construct(state));
        state.set_initial_debug_information(
            c"LessThanOrEqual_WithEmbeddedFeedback".p(),
            c"../../src/builtins/builtins-number-gen.cc".p(),
            214,
        );
        assembler.emit_builtin_prolog(builtin::LessThanOrEqual_WithEmbeddedFeedback);
        assembler.generate_less_than_or_equal_with_embedded_feedback_impl();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LessThanOrEqualWithEmbeddedFeedbackAssembler {
    pub base: CodeStubAssembler,
}

rt::derives!(LessThanOrEqualWithEmbeddedFeedbackAssembler, base: CodeStubAssembler);

impl LessThanOrEqualWithEmbeddedFeedbackAssembler {
    pub unsafe fn generate_less_than_or_equal_with_embedded_feedback_impl(&self) {
        let lhs = self.parameter::<Object>(
            CompareWithEmbeddedFeedbackDescriptorParameterIndices::Left,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_312_VALUE.p() }),
        );
        let rhs = self.parameter::<Object>(
            CompareWithEmbeddedFeedbackDescriptorParameterIndices::Right,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_312_VALUE.p() }),
        );
        let context = self.parameter::<Context>(
            CompareWithEmbeddedFeedbackDescriptorParameterIndices::CONTEXT,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_312_VALUE.p() }),
        );
        let bytecode_array = self.parameter::<BytecodeArray>(
            CompareWithEmbeddedFeedbackDescriptorParameterIndices::BytecodeArray,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_312_VALUE.p() }),
        );
        let feedback_offset =
            self.unchecked_parameter(CompareWithEmbeddedFeedbackDescriptorParameterIndices::FeedbackOffset);
        rt::object!(
            TypedCodeAssemblerVariable<Smi>,
            var_type_feedback = TypedCodeAssemblerVariable::<Smi>::construct::<
                { PHI_MACHINE_REPRESENTATION_OF_SMI as u8 },
            >(self.base_code_assembler.p())
        );
        rt::object!(
            TypedCodeAssemblerVariable<Object>,
            var_exception = TypedCodeAssemblerVariable::<Object>::construct::<
                { PHI_MACHINE_REPRESENTATION_OF_OBJECT as u8 },
            >(self.base_code_assembler.p())
        );
        rt::object!(
            if_exception =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::Deferred)
        );
        let result: TNode<Boolean> = {
            rt::object!(
                handler = ScopedExceptionHandler::construct_code_assembler_label(
                    self.base_code_assembler.p(),
                    if_exception,
                    var_exception
                )
            );
            self.relational_comparison(Operation::LessThanOrEqual, lhs, rhs, context, var_type_feedback)
        };
        self.update_embedded_feedback::<EmbeddedFeedbackTraitsCompareOperationFeedback, 5>(
            var_type_feedback.value(),
            bytecode_array,
            feedback_offset,
        );
        self.return_(TNode::from_t_node_boolean(result));
        self.bind(if_exception);
        self.update_embedded_feedback::<EmbeddedFeedbackTraitsCompareOperationFeedback, 5>(
            var_type_feedback.value(),
            bytecode_array,
            feedback_offset,
        );
        self.call_runtime_with_arg::<Object>(
            FunctionId::ReThrow,
            TNode::from_t_node_context(context),
            var_exception.value(),
        );
        self.unreachable();
    }

    #[inline]
    pub unsafe fn destroy(&self) { CodeStubAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) { CodeStubAssembler::construct(self, state); }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        &self,
        index: CompareWithEmbeddedFeedbackDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<T>
    where
        CodeAssembler: Parameter<T>,
    {
        <CodeAssembler as Parameter<T>>::parameter(self, index as i32, loc)
    }

    #[inline]
    pub unsafe fn unchecked_parameter(
        &self,
        index: CompareWithEmbeddedFeedbackDescriptorParameterIndices,
    ) -> TNode<IntPtrT> {
        CodeAssembler::unchecked_parameter::<IntPtrT>(self, index as i32)
    }
}

impl rt::Destroy for LessThanOrEqualWithEmbeddedFeedbackAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut LessThanOrEqualWithEmbeddedFeedbackAssembler) {
        LessThanOrEqualWithEmbeddedFeedbackAssembler::destroy(&*this)
    }
}

impl Generate {
    pub unsafe fn GreaterThan_WithEmbeddedFeedback(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = GreaterThanWithEmbeddedFeedbackAssembler::construct(state));
        state.set_initial_debug_information(
            c"GreaterThan_WithEmbeddedFeedback".p(),
            c"../../src/builtins/builtins-number-gen.cc".p(),
            215,
        );
        assembler.emit_builtin_prolog(builtin::GreaterThan_WithEmbeddedFeedback);
        assembler.generate_greater_than_with_embedded_feedback_impl();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GreaterThanWithEmbeddedFeedbackAssembler {
    pub base: CodeStubAssembler,
}

rt::derives!(GreaterThanWithEmbeddedFeedbackAssembler, base: CodeStubAssembler);

impl GreaterThanWithEmbeddedFeedbackAssembler {
    pub unsafe fn generate_greater_than_with_embedded_feedback_impl(&self) {
        let lhs = self.parameter::<Object>(
            CompareWithEmbeddedFeedbackDescriptorParameterIndices::Left,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1000_VALUE.p() }),
        );
        let rhs = self.parameter::<Object>(
            CompareWithEmbeddedFeedbackDescriptorParameterIndices::Right,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1000_VALUE.p() }),
        );
        let context = self.parameter::<Context>(
            CompareWithEmbeddedFeedbackDescriptorParameterIndices::CONTEXT,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1000_VALUE.p() }),
        );
        let bytecode_array = self.parameter::<BytecodeArray>(
            CompareWithEmbeddedFeedbackDescriptorParameterIndices::BytecodeArray,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1000_VALUE.p() }),
        );
        let feedback_offset =
            self.unchecked_parameter(CompareWithEmbeddedFeedbackDescriptorParameterIndices::FeedbackOffset);
        rt::object!(
            TypedCodeAssemblerVariable<Smi>,
            var_type_feedback = TypedCodeAssemblerVariable::<Smi>::construct::<
                { PHI_MACHINE_REPRESENTATION_OF_SMI as u8 },
            >(self.base_code_assembler.p())
        );
        rt::object!(
            TypedCodeAssemblerVariable<Object>,
            var_exception = TypedCodeAssemblerVariable::<Object>::construct::<
                { PHI_MACHINE_REPRESENTATION_OF_OBJECT as u8 },
            >(self.base_code_assembler.p())
        );
        rt::object!(
            if_exception =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::Deferred)
        );
        let result: TNode<Boolean> = {
            rt::object!(
                handler = ScopedExceptionHandler::construct_code_assembler_label(
                    self.base_code_assembler.p(),
                    if_exception,
                    var_exception
                )
            );
            self.relational_comparison(Operation::GreaterThan, lhs, rhs, context, var_type_feedback)
        };
        self.update_embedded_feedback::<EmbeddedFeedbackTraitsCompareOperationFeedback, 5>(
            var_type_feedback.value(),
            bytecode_array,
            feedback_offset,
        );
        self.return_(TNode::from_t_node_boolean(result));
        self.bind(if_exception);
        self.update_embedded_feedback::<EmbeddedFeedbackTraitsCompareOperationFeedback, 5>(
            var_type_feedback.value(),
            bytecode_array,
            feedback_offset,
        );
        self.call_runtime_with_arg::<Object>(
            FunctionId::ReThrow,
            TNode::from_t_node_context(context),
            var_exception.value(),
        );
        self.unreachable();
    }

    #[inline]
    pub unsafe fn destroy(&self) { CodeStubAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) { CodeStubAssembler::construct(self, state); }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        &self,
        index: CompareWithEmbeddedFeedbackDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<T>
    where
        CodeAssembler: Parameter<T>,
    {
        <CodeAssembler as Parameter<T>>::parameter(self, index as i32, loc)
    }

    #[inline]
    pub unsafe fn unchecked_parameter(
        &self,
        index: CompareWithEmbeddedFeedbackDescriptorParameterIndices,
    ) -> TNode<IntPtrT> {
        CodeAssembler::unchecked_parameter::<IntPtrT>(self, index as i32)
    }
}

impl rt::Destroy for GreaterThanWithEmbeddedFeedbackAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut GreaterThanWithEmbeddedFeedbackAssembler) {
        GreaterThanWithEmbeddedFeedbackAssembler::destroy(&*this)
    }
}

impl Generate {
    pub unsafe fn GreaterThanOrEqual_WithEmbeddedFeedback(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = GreaterThanOrEqualWithEmbeddedFeedbackAssembler::construct(state));
        state.set_initial_debug_information(
            c"GreaterThanOrEqual_WithEmbeddedFeedback".p(),
            c"../../src/builtins/builtins-number-gen.cc".p(),
            216,
        );
        assembler.emit_builtin_prolog(builtin::GreaterThanOrEqual_WithEmbeddedFeedback);
        assembler.generate_greater_than_or_equal_with_embedded_feedback_impl();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GreaterThanOrEqualWithEmbeddedFeedbackAssembler {
    pub base: CodeStubAssembler,
}

rt::derives!(GreaterThanOrEqualWithEmbeddedFeedbackAssembler, base: CodeStubAssembler);

impl GreaterThanOrEqualWithEmbeddedFeedbackAssembler {
    pub unsafe fn generate_greater_than_or_equal_with_embedded_feedback_impl(&self) {
        let lhs = self.parameter::<Object>(
            CompareWithEmbeddedFeedbackDescriptorParameterIndices::Left,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_797_VALUE.p() }),
        );
        let rhs = self.parameter::<Object>(
            CompareWithEmbeddedFeedbackDescriptorParameterIndices::Right,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_797_VALUE.p() }),
        );
        let context = self.parameter::<Context>(
            CompareWithEmbeddedFeedbackDescriptorParameterIndices::CONTEXT,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_797_VALUE.p() }),
        );
        let bytecode_array = self.parameter::<BytecodeArray>(
            CompareWithEmbeddedFeedbackDescriptorParameterIndices::BytecodeArray,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_797_VALUE.p() }),
        );
        let feedback_offset =
            self.unchecked_parameter(CompareWithEmbeddedFeedbackDescriptorParameterIndices::FeedbackOffset);
        rt::object!(
            TypedCodeAssemblerVariable<Smi>,
            var_type_feedback = TypedCodeAssemblerVariable::<Smi>::construct::<
                { PHI_MACHINE_REPRESENTATION_OF_SMI as u8 },
            >(self.base_code_assembler.p())
        );
        rt::object!(
            TypedCodeAssemblerVariable<Object>,
            var_exception = TypedCodeAssemblerVariable::<Object>::construct::<
                { PHI_MACHINE_REPRESENTATION_OF_OBJECT as u8 },
            >(self.base_code_assembler.p())
        );
        rt::object!(
            if_exception =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::Deferred)
        );
        let result: TNode<Boolean> = {
            rt::object!(
                handler = ScopedExceptionHandler::construct_code_assembler_label(
                    self.base_code_assembler.p(),
                    if_exception,
                    var_exception
                )
            );
            self.relational_comparison(Operation::GreaterThanOrEqual, lhs, rhs, context, var_type_feedback)
        };
        self.update_embedded_feedback::<EmbeddedFeedbackTraitsCompareOperationFeedback, 5>(
            var_type_feedback.value(),
            bytecode_array,
            feedback_offset,
        );
        self.return_(TNode::from_t_node_boolean(result));
        self.bind(if_exception);
        self.update_embedded_feedback::<EmbeddedFeedbackTraitsCompareOperationFeedback, 5>(
            var_type_feedback.value(),
            bytecode_array,
            feedback_offset,
        );
        self.call_runtime_with_arg::<Object>(
            FunctionId::ReThrow,
            TNode::from_t_node_context(context),
            var_exception.value(),
        );
        self.unreachable();
    }

    #[inline]
    pub unsafe fn destroy(&self) { CodeStubAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) { CodeStubAssembler::construct(self, state); }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        &self,
        index: CompareWithEmbeddedFeedbackDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<T>
    where
        CodeAssembler: Parameter<T>,
    {
        <CodeAssembler as Parameter<T>>::parameter(self, index as i32, loc)
    }

    #[inline]
    pub unsafe fn unchecked_parameter(
        &self,
        index: CompareWithEmbeddedFeedbackDescriptorParameterIndices,
    ) -> TNode<IntPtrT> {
        CodeAssembler::unchecked_parameter::<IntPtrT>(self, index as i32)
    }
}

impl rt::Destroy for GreaterThanOrEqualWithEmbeddedFeedbackAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut GreaterThanOrEqualWithEmbeddedFeedbackAssembler) {
        GreaterThanOrEqualWithEmbeddedFeedbackAssembler::destroy(&*this)
    }
}

impl Generate {
    pub unsafe fn LessThan_Generic_Baseline(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = LessThanGenericBaselineAssembler::construct(state));
        state.set_initial_debug_information(
            c"LessThan_Generic_Baseline".p(),
            c"../../src/builtins/builtins-number-gen.cc".p(),
            251,
        );
        assembler.emit_builtin_prolog(builtin::LessThan_Generic_Baseline);
        assembler.generate_less_than_generic_baseline_impl();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LessThanGenericBaselineAssembler {
    pub base: CodeStubAssembler,
}

rt::derives!(LessThanGenericBaselineAssembler, base: CodeStubAssembler);

impl LessThanGenericBaselineAssembler {
    pub unsafe fn generate_less_than_generic_baseline_impl(&self) {
        let lhs = self.parameter(
            CompareWithEmbeddedFeedbackOffsetDescriptorParameterIndices::Left,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1411_VALUE.p() }),
        );
        let rhs = self.parameter(
            CompareWithEmbeddedFeedbackOffsetDescriptorParameterIndices::Right,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1411_VALUE.p() }),
        );
        let feedback_offset =
            self.unchecked_parameter(CompareWithEmbeddedFeedbackOffsetDescriptorParameterIndices::FeedbackOffset);
        rt::object!(
            TypedCodeAssemblerVariable<Smi>,
            var_type_feedback = TypedCodeAssemblerVariable::<Smi>::construct::<
                { PHI_MACHINE_REPRESENTATION_OF_SMI as u8 },
            >(self.base_code_assembler.p())
        );
        rt::object!(
            TypedCodeAssemblerVariable<Object>,
            var_exception = TypedCodeAssemblerVariable::<Object>::construct::<
                { PHI_MACHINE_REPRESENTATION_OF_OBJECT as u8 },
            >(self.base_code_assembler.p())
        );
        rt::object!(
            if_exception =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::Deferred)
        );
        let result: TNode<Boolean> = {
            rt::object!(
                handler = ScopedExceptionHandler::construct_code_assembler_label(
                    self.base_code_assembler.p(),
                    if_exception,
                    var_exception
                )
            );
            self.relational_comparison_fn(
                Operation::LessThan,
                lhs,
                rhs,
                Ptr::to(
                    &mut rt::scoped::<function_3<TNode<Context>>>(rt::function!(
                        move || self.load_context_from_baseline()
                    ))
                    .0,
                ),
                var_type_feedback,
            )
        };
        let mut bytecode_array = self.load_bytecode_array_from_baseline();
        self.update_embedded_feedback::<EmbeddedFeedbackTraitsCompareOperationFeedback, 5>(
            var_type_feedback.value(),
            bytecode_array,
            feedback_offset,
        );
        self.return_(TNode::from_t_node_boolean(result));
        self.bind(if_exception);
        bytecode_array = self.load_bytecode_array_from_baseline();
        self.update_embedded_feedback::<EmbeddedFeedbackTraitsCompareOperationFeedback, 5>(
            var_type_feedback.value(),
            bytecode_array,
            feedback_offset,
        );
        self.call_runtime_with_arg::<Object>(
            FunctionId::ReThrow,
            TNode::from_t_node_context(self.load_context_from_baseline()),
            var_exception.value(),
        );
        self.unreachable();
    }

    #[inline]
    pub unsafe fn destroy(&self) { CodeStubAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) { CodeStubAssembler::construct(self, state); }

    #[inline]
    pub unsafe fn parameter(
        &self,
        index: CompareWithEmbeddedFeedbackOffsetDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Object> {
        CodeAssembler::parameter::<Object>(self, index as i32, loc)
    }

    #[inline]
    pub unsafe fn unchecked_parameter(
        &self,
        index: CompareWithEmbeddedFeedbackOffsetDescriptorParameterIndices,
    ) -> TNode<IntPtrT> {
        CodeAssembler::unchecked_parameter::<IntPtrT>(self, index as i32)
    }
}

impl rt::Destroy for LessThanGenericBaselineAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut LessThanGenericBaselineAssembler) { LessThanGenericBaselineAssembler::destroy(&*this) }
}

impl Generate {
    pub unsafe fn LessThanOrEqual_Generic_Baseline(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = LessThanOrEqualGenericBaselineAssembler::construct(state));
        state.set_initial_debug_information(
            c"LessThanOrEqual_Generic_Baseline".p(),
            c"../../src/builtins/builtins-number-gen.cc".p(),
            252,
        );
        assembler.emit_builtin_prolog(builtin::LessThanOrEqual_Generic_Baseline);
        assembler.generate_less_than_or_equal_generic_baseline_impl();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LessThanOrEqualGenericBaselineAssembler {
    pub base: CodeStubAssembler,
}

rt::derives!(LessThanOrEqualGenericBaselineAssembler, base: CodeStubAssembler);

impl LessThanOrEqualGenericBaselineAssembler {
    pub unsafe fn generate_less_than_or_equal_generic_baseline_impl(&self) {
        let lhs = self.parameter(
            CompareWithEmbeddedFeedbackOffsetDescriptorParameterIndices::Left,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1676_VALUE.p() }),
        );
        let rhs = self.parameter(
            CompareWithEmbeddedFeedbackOffsetDescriptorParameterIndices::Right,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1676_VALUE.p() }),
        );
        let feedback_offset =
            self.unchecked_parameter(CompareWithEmbeddedFeedbackOffsetDescriptorParameterIndices::FeedbackOffset);
        rt::object!(
            TypedCodeAssemblerVariable<Smi>,
            var_type_feedback = TypedCodeAssemblerVariable::<Smi>::construct::<
                { PHI_MACHINE_REPRESENTATION_OF_SMI as u8 },
            >(self.base_code_assembler.p())
        );
        rt::object!(
            TypedCodeAssemblerVariable<Object>,
            var_exception = TypedCodeAssemblerVariable::<Object>::construct::<
                { PHI_MACHINE_REPRESENTATION_OF_OBJECT as u8 },
            >(self.base_code_assembler.p())
        );
        rt::object!(
            if_exception =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::Deferred)
        );
        let result: TNode<Boolean> = {
            rt::object!(
                handler = ScopedExceptionHandler::construct_code_assembler_label(
                    self.base_code_assembler.p(),
                    if_exception,
                    var_exception
                )
            );
            self.relational_comparison_fn(
                Operation::LessThanOrEqual,
                lhs,
                rhs,
                Ptr::to(
                    &mut rt::scoped::<function_3<TNode<Context>>>(rt::function!(
                        move || self.load_context_from_baseline()
                    ))
                    .0,
                ),
                var_type_feedback,
            )
        };
        let mut bytecode_array = self.load_bytecode_array_from_baseline();
        self.update_embedded_feedback::<EmbeddedFeedbackTraitsCompareOperationFeedback, 5>(
            var_type_feedback.value(),
            bytecode_array,
            feedback_offset,
        );
        self.return_(TNode::from_t_node_boolean(result));
        self.bind(if_exception);
        bytecode_array = self.load_bytecode_array_from_baseline();
        self.update_embedded_feedback::<EmbeddedFeedbackTraitsCompareOperationFeedback, 5>(
            var_type_feedback.value(),
            bytecode_array,
            feedback_offset,
        );
        self.call_runtime_with_arg::<Object>(
            FunctionId::ReThrow,
            TNode::from_t_node_context(self.load_context_from_baseline()),
            var_exception.value(),
        );
        self.unreachable();
    }

    #[inline]
    pub unsafe fn destroy(&self) { CodeStubAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) { CodeStubAssembler::construct(self, state); }

    #[inline]
    pub unsafe fn parameter(
        &self,
        index: CompareWithEmbeddedFeedbackOffsetDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Object> {
        CodeAssembler::parameter::<Object>(self, index as i32, loc)
    }

    #[inline]
    pub unsafe fn unchecked_parameter(
        &self,
        index: CompareWithEmbeddedFeedbackOffsetDescriptorParameterIndices,
    ) -> TNode<IntPtrT> {
        CodeAssembler::unchecked_parameter::<IntPtrT>(self, index as i32)
    }
}

impl rt::Destroy for LessThanOrEqualGenericBaselineAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut LessThanOrEqualGenericBaselineAssembler) {
        LessThanOrEqualGenericBaselineAssembler::destroy(&*this)
    }
}

impl Generate {
    pub unsafe fn GreaterThan_Generic_Baseline(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = GreaterThanGenericBaselineAssembler::construct(state));
        state.set_initial_debug_information(
            c"GreaterThan_Generic_Baseline".p(),
            c"../../src/builtins/builtins-number-gen.cc".p(),
            253,
        );
        assembler.emit_builtin_prolog(builtin::GreaterThan_Generic_Baseline);
        assembler.generate_greater_than_generic_baseline_impl();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GreaterThanGenericBaselineAssembler {
    pub base: CodeStubAssembler,
}

rt::derives!(GreaterThanGenericBaselineAssembler, base: CodeStubAssembler);

impl GreaterThanGenericBaselineAssembler {
    pub unsafe fn generate_greater_than_generic_baseline_impl(&self) {
        let lhs = self.parameter(
            CompareWithEmbeddedFeedbackOffsetDescriptorParameterIndices::Left,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_637_VALUE.p() }),
        );
        let rhs = self.parameter(
            CompareWithEmbeddedFeedbackOffsetDescriptorParameterIndices::Right,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_637_VALUE.p() }),
        );
        let feedback_offset =
            self.unchecked_parameter(CompareWithEmbeddedFeedbackOffsetDescriptorParameterIndices::FeedbackOffset);
        rt::object!(
            TypedCodeAssemblerVariable<Smi>,
            var_type_feedback = TypedCodeAssemblerVariable::<Smi>::construct::<
                { PHI_MACHINE_REPRESENTATION_OF_SMI as u8 },
            >(self.base_code_assembler.p())
        );
        rt::object!(
            TypedCodeAssemblerVariable<Object>,
            var_exception = TypedCodeAssemblerVariable::<Object>::construct::<
                { PHI_MACHINE_REPRESENTATION_OF_OBJECT as u8 },
            >(self.base_code_assembler.p())
        );
        rt::object!(
            if_exception =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::Deferred)
        );
        let result: TNode<Boolean> = {
            rt::object!(
                handler = ScopedExceptionHandler::construct_code_assembler_label(
                    self.base_code_assembler.p(),
                    if_exception,
                    var_exception
                )
            );
            self.relational_comparison_fn(
                Operation::GreaterThan,
                lhs,
                rhs,
                Ptr::to(
                    &mut rt::scoped::<function_3<TNode<Context>>>(rt::function!(
                        move || self.load_context_from_baseline()
                    ))
                    .0,
                ),
                var_type_feedback,
            )
        };
        let mut bytecode_array = self.load_bytecode_array_from_baseline();
        self.update_embedded_feedback::<EmbeddedFeedbackTraitsCompareOperationFeedback, 5>(
            var_type_feedback.value(),
            bytecode_array,
            feedback_offset,
        );
        self.return_(TNode::from_t_node_boolean(result));
        self.bind(if_exception);
        bytecode_array = self.load_bytecode_array_from_baseline();
        self.update_embedded_feedback::<EmbeddedFeedbackTraitsCompareOperationFeedback, 5>(
            var_type_feedback.value(),
            bytecode_array,
            feedback_offset,
        );
        self.call_runtime_with_arg::<Object>(
            FunctionId::ReThrow,
            TNode::from_t_node_context(self.load_context_from_baseline()),
            var_exception.value(),
        );
        self.unreachable();
    }

    #[inline]
    pub unsafe fn destroy(&self) { CodeStubAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) { CodeStubAssembler::construct(self, state); }

    #[inline]
    pub unsafe fn parameter(
        &self,
        index: CompareWithEmbeddedFeedbackOffsetDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Object> {
        CodeAssembler::parameter::<Object>(self, index as i32, loc)
    }

    #[inline]
    pub unsafe fn unchecked_parameter(
        &self,
        index: CompareWithEmbeddedFeedbackOffsetDescriptorParameterIndices,
    ) -> TNode<IntPtrT> {
        CodeAssembler::unchecked_parameter::<IntPtrT>(self, index as i32)
    }
}

impl rt::Destroy for GreaterThanGenericBaselineAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut GreaterThanGenericBaselineAssembler) {
        GreaterThanGenericBaselineAssembler::destroy(&*this)
    }
}

impl Generate {
    pub unsafe fn GreaterThanOrEqual_Generic_Baseline(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = GreaterThanOrEqualGenericBaselineAssembler::construct(state));
        state.set_initial_debug_information(
            c"GreaterThanOrEqual_Generic_Baseline".p(),
            c"../../src/builtins/builtins-number-gen.cc".p(),
            254,
        );
        assembler.emit_builtin_prolog(builtin::GreaterThanOrEqual_Generic_Baseline);
        assembler.generate_greater_than_or_equal_generic_baseline_impl();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GreaterThanOrEqualGenericBaselineAssembler {
    pub base: CodeStubAssembler,
}

rt::derives!(GreaterThanOrEqualGenericBaselineAssembler, base: CodeStubAssembler);

impl GreaterThanOrEqualGenericBaselineAssembler {
    pub unsafe fn generate_greater_than_or_equal_generic_baseline_impl(&self) {
        let lhs = self.parameter(
            CompareWithEmbeddedFeedbackOffsetDescriptorParameterIndices::Left,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1831_VALUE.p() }),
        );
        let rhs = self.parameter(
            CompareWithEmbeddedFeedbackOffsetDescriptorParameterIndices::Right,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1831_VALUE.p() }),
        );
        let feedback_offset =
            self.unchecked_parameter(CompareWithEmbeddedFeedbackOffsetDescriptorParameterIndices::FeedbackOffset);
        rt::object!(
            TypedCodeAssemblerVariable<Smi>,
            var_type_feedback = TypedCodeAssemblerVariable::<Smi>::construct::<
                { PHI_MACHINE_REPRESENTATION_OF_SMI as u8 },
            >(self.base_code_assembler.p())
        );
        rt::object!(
            TypedCodeAssemblerVariable<Object>,
            var_exception = TypedCodeAssemblerVariable::<Object>::construct::<
                { PHI_MACHINE_REPRESENTATION_OF_OBJECT as u8 },
            >(self.base_code_assembler.p())
        );
        rt::object!(
            if_exception =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::Deferred)
        );
        let result: TNode<Boolean> = {
            rt::object!(
                handler = ScopedExceptionHandler::construct_code_assembler_label(
                    self.base_code_assembler.p(),
                    if_exception,
                    var_exception
                )
            );
            self.relational_comparison_fn(
                Operation::GreaterThanOrEqual,
                lhs,
                rhs,
                Ptr::to(
                    &mut rt::scoped::<function_3<TNode<Context>>>(rt::function!(
                        move || self.load_context_from_baseline()
                    ))
                    .0,
                ),
                var_type_feedback,
            )
        };
        let mut bytecode_array = self.load_bytecode_array_from_baseline();
        self.update_embedded_feedback::<EmbeddedFeedbackTraitsCompareOperationFeedback, 5>(
            var_type_feedback.value(),
            bytecode_array,
            feedback_offset,
        );
        self.return_(TNode::from_t_node_boolean(result));
        self.bind(if_exception);
        bytecode_array = self.load_bytecode_array_from_baseline();
        self.update_embedded_feedback::<EmbeddedFeedbackTraitsCompareOperationFeedback, 5>(
            var_type_feedback.value(),
            bytecode_array,
            feedback_offset,
        );
        self.call_runtime_with_arg::<Object>(
            FunctionId::ReThrow,
            TNode::from_t_node_context(self.load_context_from_baseline()),
            var_exception.value(),
        );
        self.unreachable();
    }

    #[inline]
    pub unsafe fn destroy(&self) { CodeStubAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) { CodeStubAssembler::construct(self, state); }

    #[inline]
    pub unsafe fn parameter(
        &self,
        index: CompareWithEmbeddedFeedbackOffsetDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Object> {
        CodeAssembler::parameter::<Object>(self, index as i32, loc)
    }

    #[inline]
    pub unsafe fn unchecked_parameter(
        &self,
        index: CompareWithEmbeddedFeedbackOffsetDescriptorParameterIndices,
    ) -> TNode<IntPtrT> {
        CodeAssembler::unchecked_parameter::<IntPtrT>(self, index as i32)
    }
}

impl rt::Destroy for GreaterThanOrEqualGenericBaselineAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut GreaterThanOrEqualGenericBaselineAssembler) {
        GreaterThanOrEqualGenericBaselineAssembler::destroy(&*this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AddLhsIsStringConstantInternalizeWithVectorAssembler {
    pub base: CodeStubAssembler,
}

rt::derives!(AddLhsIsStringConstantInternalizeWithVectorAssembler, base: CodeStubAssembler);

impl AddLhsIsStringConstantInternalizeWithVectorAssembler {
    pub unsafe fn generate_add_lhs_is_string_constant_internalize_with_vector_impl(&self) {
        let left = self.parameter::<String>(
            AddStringConstantInternalizeWithVectorDescriptorParameterIndices::Left,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_2094_VALUE.p() }),
        );
        let right = self.parameter::<Object>(
            AddStringConstantInternalizeWithVectorDescriptorParameterIndices::Right,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1654_VALUE.p() }),
        );
        let slot = self.parameter::<Smi>(
            AddStringConstantInternalizeWithVectorDescriptorParameterIndices::Slot,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1059_VALUE.p() }),
        );
        let vector = self.parameter::<HeapObject>(
            AddStringConstantInternalizeWithVectorDescriptorParameterIndices::Vector,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_988_VALUE.p() }),
        );
        let context = self.parameter::<Context>(
            AddStringConstantInternalizeWithVectorDescriptorParameterIndices::CONTEXT,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1317_VALUE.p() }),
        );
        rt::object!(binop_asm = BinaryOpAssembler::construct(self.state()));
        let result = binop_asm.generate_add_lhs_is_string_constant_internalize_with_feedback(
            Ptr::to(&mut rt::scoped::<function_3<TNode<Context>>>(rt::function!(move || context)).0),
            TNode::from_t_node_string(left),
            right,
            self.unsigned_word_t(TNode::from_t_node_int_ptr_t(self.smi_untag(slot))),
            Ptr::to(&mut rt::scoped::<function_3<TNode<HeapObject>>>(rt::function!(move || vector)).0),
            UpdateFeedbackMode::GuaranteedFeedback,
            false,
        );
        self.return_(result);
    }

    #[inline]
    pub unsafe fn destroy(&self) { CodeStubAssembler::destroy(self); }
}

impl Generate {
    pub unsafe fn AddLhsIsStringConstantInternalizeWithVector(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = AddLhsIsStringConstantInternalizeWithVectorAssembler::construct(state));
        state.set_initial_debug_information(
            c"AddLhsIsStringConstantInternalizeWithVector".p(),
            c"../../src/builtins/builtins-number-gen.cc".p(),
            257,
        );
        assembler.emit_builtin_prolog(builtin::AddLhsIsStringConstantInternalizeWithVector);
        assembler.generate_add_lhs_is_string_constant_internalize_with_vector_impl();
    }
}

impl AddLhsIsStringConstantInternalizeWithVectorAssembler {
    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) { CodeStubAssembler::construct(self, state); }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        &self,
        index: AddStringConstantInternalizeWithVectorDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<T>
    where
        CodeAssembler: Parameter<T>,
    {
        <CodeAssembler as Parameter<T>>::parameter(self, index as i32, loc)
    }
}

impl rt::Destroy for AddLhsIsStringConstantInternalizeWithVectorAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut AddLhsIsStringConstantInternalizeWithVectorAssembler) {
        AddLhsIsStringConstantInternalizeWithVectorAssembler::destroy(&*this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AddLhsIsStringConstantInternalizeTrampolineAssembler {
    pub base: CodeStubAssembler,
}

rt::derives!(AddLhsIsStringConstantInternalizeTrampolineAssembler, base: CodeStubAssembler);

impl AddLhsIsStringConstantInternalizeTrampolineAssembler {
    pub unsafe fn generate_add_lhs_is_string_constant_internalize_trampoline_impl(&self) {
        let left = self.parameter::<String>(
            AddStringConstantInternalizeTrampolineDescriptorParameterIndices::Left,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_519_VALUE.p() }),
        );
        let right = self.parameter::<Object>(
            AddStringConstantInternalizeTrampolineDescriptorParameterIndices::Right,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1603_VALUE.p() }),
        );
        let slot = self.parameter::<Smi>(
            AddStringConstantInternalizeTrampolineDescriptorParameterIndices::Slot,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1124_VALUE.p() }),
        );
        let context = self.parameter::<Context>(
            AddStringConstantInternalizeTrampolineDescriptorParameterIndices::CONTEXT,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_983_VALUE.p() }),
        );
        rt::object!(binop_asm = BinaryOpAssembler::construct(self.state()));
        let result: TNode<Object> = {
            rt::scoped!(function_3<TNode<Context>>, t = rt::function!(move || context));
            rt::temp!(t_2, function_3<TNode<HeapObject>>);
            binop_asm.generate_add_lhs_is_string_constant_internalize_with_feedback(
                t.p(),
                TNode::from_t_node_string(left),
                right,
                self.unsigned_word_t(TNode::from_t_node_int_ptr_t(self.smi_untag(slot))),
                {
                    t_2.p()
                        .construct(GenerateAddLhsIsStringConstantInternalizeTrampolineImplClosure { this_: self.p() });
                    t_2.live()
                },
                UpdateFeedbackMode::GuaranteedFeedback,
                false,
            )
        };
        self.return_(result);
    }

    #[inline]
    pub unsafe fn destroy(&self) { CodeStubAssembler::destroy(self); }
}

impl Generate {
    pub unsafe fn AddLhsIsStringConstantInternalizeTrampoline(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = AddLhsIsStringConstantInternalizeTrampolineAssembler::construct(state));
        state.set_initial_debug_information(
            c"AddLhsIsStringConstantInternalizeTrampoline".p(),
            c"../../src/builtins/builtins-number-gen.cc".p(),
            272,
        );
        assembler.emit_builtin_prolog(builtin::AddLhsIsStringConstantInternalizeTrampoline);
        assembler.generate_add_lhs_is_string_constant_internalize_trampoline_impl();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GenerateAddLhsIsStringConstantInternalizeTrampolineImplClosure {
    pub this_: Ptr<AddLhsIsStringConstantInternalizeTrampolineAssembler>,
}

impl GenerateAddLhsIsStringConstantInternalizeTrampolineImplClosure {
    #[inline]
    pub unsafe fn call(&self) -> TNode<FeedbackVector> { self.this_.load_feedback_vector_for_stub() }
}

impl AddLhsIsStringConstantInternalizeTrampolineAssembler {
    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) { CodeStubAssembler::construct(self, state); }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        &self,
        index: AddStringConstantInternalizeTrampolineDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<T>
    where
        CodeAssembler: Parameter<T>,
    {
        <CodeAssembler as Parameter<T>>::parameter(self, index as i32, loc)
    }
}

impl rt::Destroy for AddLhsIsStringConstantInternalizeTrampolineAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut AddLhsIsStringConstantInternalizeTrampolineAssembler) {
        AddLhsIsStringConstantInternalizeTrampolineAssembler::destroy(&*this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AddRhsIsStringConstantInternalizeWithVectorAssembler {
    pub base: CodeStubAssembler,
}

rt::derives!(AddRhsIsStringConstantInternalizeWithVectorAssembler, base: CodeStubAssembler);

impl AddRhsIsStringConstantInternalizeWithVectorAssembler {
    pub unsafe fn generate_add_rhs_is_string_constant_internalize_with_vector_impl(&self) {
        let left = self.parameter::<Object>(
            AddStringConstantInternalizeWithVectorDescriptorParameterIndices::Left,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_918_VALUE.p() }),
        );
        let right = self.parameter::<String>(
            AddStringConstantInternalizeWithVectorDescriptorParameterIndices::Right,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1016_VALUE.p() }),
        );
        let slot = self.parameter::<Smi>(
            AddStringConstantInternalizeWithVectorDescriptorParameterIndices::Slot,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1349_VALUE.p() }),
        );
        let vector = self.parameter::<HeapObject>(
            AddStringConstantInternalizeWithVectorDescriptorParameterIndices::Vector,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1815_VALUE.p() }),
        );
        let context = self.parameter::<Context>(
            AddStringConstantInternalizeWithVectorDescriptorParameterIndices::CONTEXT,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_752_VALUE.p() }),
        );
        rt::object!(binop_asm = BinaryOpAssembler::construct(self.state()));
        let result = binop_asm.generate_add_rhs_is_string_constant_internalize_with_feedback(
            Ptr::to(&mut rt::scoped::<function_3<TNode<Context>>>(rt::function!(move || context)).0),
            left,
            TNode::from_t_node_string(right),
            self.unsigned_word_t(TNode::from_t_node_int_ptr_t(self.smi_untag(slot))),
            Ptr::to(&mut rt::scoped::<function_3<TNode<HeapObject>>>(rt::function!(move || vector)).0),
            UpdateFeedbackMode::GuaranteedFeedback,
            false,
        );
        self.return_(result);
    }

    #[inline]
    pub unsafe fn destroy(&self) { CodeStubAssembler::destroy(self); }
}

impl Generate {
    pub unsafe fn AddRhsIsStringConstantInternalizeWithVector(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = AddRhsIsStringConstantInternalizeWithVectorAssembler::construct(state));
        state.set_initial_debug_information(
            c"AddRhsIsStringConstantInternalizeWithVector".p(),
            c"../../src/builtins/builtins-number-gen.cc".p(),
            286,
        );
        assembler.emit_builtin_prolog(builtin::AddRhsIsStringConstantInternalizeWithVector);
        assembler.generate_add_rhs_is_string_constant_internalize_with_vector_impl();
    }
}

impl AddRhsIsStringConstantInternalizeWithVectorAssembler {
    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) { CodeStubAssembler::construct(self, state); }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        &self,
        index: AddStringConstantInternalizeWithVectorDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<T>
    where
        CodeAssembler: Parameter<T>,
    {
        <CodeAssembler as Parameter<T>>::parameter(self, index as i32, loc)
    }
}

impl rt::Destroy for AddRhsIsStringConstantInternalizeWithVectorAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut AddRhsIsStringConstantInternalizeWithVectorAssembler) {
        AddRhsIsStringConstantInternalizeWithVectorAssembler::destroy(&*this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AddRhsIsStringConstantInternalizeTrampolineAssembler {
    pub base: CodeStubAssembler,
}

rt::derives!(AddRhsIsStringConstantInternalizeTrampolineAssembler, base: CodeStubAssembler);

impl AddRhsIsStringConstantInternalizeTrampolineAssembler {
    pub unsafe fn generate_add_rhs_is_string_constant_internalize_trampoline_impl(&self) {
        let left = self.parameter::<Object>(
            AddStringConstantInternalizeTrampolineDescriptorParameterIndices::Left,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1413_VALUE.p() }),
        );
        let right = self.parameter::<String>(
            AddStringConstantInternalizeTrampolineDescriptorParameterIndices::Right,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1037_VALUE.p() }),
        );
        let slot = self.parameter::<Smi>(
            AddStringConstantInternalizeTrampolineDescriptorParameterIndices::Slot,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_2078_VALUE.p() }),
        );
        let context = self.parameter::<Context>(
            AddStringConstantInternalizeTrampolineDescriptorParameterIndices::CONTEXT,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1946_VALUE.p() }),
        );
        rt::object!(binop_asm = BinaryOpAssembler::construct(self.state()));
        let result: TNode<Object> = {
            rt::scoped!(function_3<TNode<Context>>, t = rt::function!(move || context));
            rt::temp!(t_2, function_3<TNode<HeapObject>>);
            binop_asm.generate_add_rhs_is_string_constant_internalize_with_feedback(
                t.p(),
                left,
                TNode::from_t_node_string(right),
                self.unsigned_word_t(TNode::from_t_node_int_ptr_t(self.smi_untag(slot))),
                {
                    t_2.p()
                        .construct(GenerateAddRhsIsStringConstantInternalizeTrampolineImplClosure { this_: self.p() });
                    t_2.live()
                },
                UpdateFeedbackMode::GuaranteedFeedback,
                false,
            )
        };
        self.return_(result);
    }

    #[inline]
    pub unsafe fn destroy(&self) { CodeStubAssembler::destroy(self); }
}

impl Generate {
    pub unsafe fn AddRhsIsStringConstantInternalizeTrampoline(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = AddRhsIsStringConstantInternalizeTrampolineAssembler::construct(state));
        state.set_initial_debug_information(
            c"AddRhsIsStringConstantInternalizeTrampoline".p(),
            c"../../src/builtins/builtins-number-gen.cc".p(),
            301,
        );
        assembler.emit_builtin_prolog(builtin::AddRhsIsStringConstantInternalizeTrampoline);
        assembler.generate_add_rhs_is_string_constant_internalize_trampoline_impl();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GenerateAddRhsIsStringConstantInternalizeTrampolineImplClosure {
    pub this_: Ptr<AddRhsIsStringConstantInternalizeTrampolineAssembler>,
}

impl GenerateAddRhsIsStringConstantInternalizeTrampolineImplClosure {
    #[inline]
    pub unsafe fn call(&self) -> TNode<FeedbackVector> { self.this_.load_feedback_vector_for_stub() }
}

impl AddRhsIsStringConstantInternalizeTrampolineAssembler {
    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) { CodeStubAssembler::construct(self, state); }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        &self,
        index: AddStringConstantInternalizeTrampolineDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<T>
    where
        CodeAssembler: Parameter<T>,
    {
        <CodeAssembler as Parameter<T>>::parameter(self, index as i32, loc)
    }
}

impl rt::Destroy for AddRhsIsStringConstantInternalizeTrampolineAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut AddRhsIsStringConstantInternalizeTrampolineAssembler) {
        AddRhsIsStringConstantInternalizeTrampolineAssembler::destroy(&*this)
    }
}

impl Generate {
    pub unsafe fn Equal_WithEmbeddedFeedback(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = EqualWithEmbeddedFeedbackAssembler::construct(state));
        state.set_initial_debug_information(
            c"Equal_WithEmbeddedFeedback".p(),
            c"../../src/builtins/builtins-number-gen.cc".p(),
            315,
        );
        assembler.emit_builtin_prolog(builtin::Equal_WithEmbeddedFeedback);
        assembler.generate_equal_with_embedded_feedback_impl();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EqualWithEmbeddedFeedbackAssembler {
    pub base: CodeStubAssembler,
}

rt::derives!(EqualWithEmbeddedFeedbackAssembler, base: CodeStubAssembler);

impl EqualWithEmbeddedFeedbackAssembler {
    pub unsafe fn generate_equal_with_embedded_feedback_impl(&self) {
        let lhs = self.parameter::<Object>(
            CompareWithEmbeddedFeedbackDescriptorParameterIndices::Left,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1484_VALUE.p() }),
        );
        let rhs = self.parameter::<Object>(
            CompareWithEmbeddedFeedbackDescriptorParameterIndices::Right,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1215_VALUE.p() }),
        );
        let context = self.parameter::<Context>(
            CompareWithEmbeddedFeedbackDescriptorParameterIndices::CONTEXT,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_2099_VALUE.p() }),
        );
        let bytecode_array = self.parameter::<BytecodeArray>(
            CompareWithEmbeddedFeedbackDescriptorParameterIndices::BytecodeArray,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_2043_VALUE.p() }),
        );
        let feedback_offset =
            self.unchecked_parameter(CompareWithEmbeddedFeedbackDescriptorParameterIndices::FeedbackOffset);
        rt::object!(
            TypedCodeAssemblerVariable<Smi>,
            var_type_feedback = TypedCodeAssemblerVariable::<Smi>::construct::<
                { PHI_MACHINE_REPRESENTATION_OF_SMI as u8 },
            >(self.base_code_assembler.p())
        );
        rt::object!(
            TypedCodeAssemblerVariable<Object>,
            var_exception = TypedCodeAssemblerVariable::<Object>::construct::<
                { PHI_MACHINE_REPRESENTATION_OF_OBJECT as u8 },
            >(self.base_code_assembler.p())
        );
        rt::object!(
            if_exception =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::Deferred)
        );
        let result: TNode<Boolean> = {
            rt::object!(
                handler = ScopedExceptionHandler::construct_code_assembler_label(
                    self.base_code_assembler.p(),
                    if_exception,
                    var_exception
                )
            );
            self.equal_fn(
                lhs,
                rhs,
                Ptr::to(&mut rt::scoped::<function_3<TNode<Context>>>(rt::function!(move || context)).0),
                var_type_feedback,
            )
        };
        self.update_embedded_feedback::<EmbeddedFeedbackTraitsCompareOperationFeedback, 5>(
            var_type_feedback.value(),
            bytecode_array,
            feedback_offset,
        );
        self.return_(TNode::from_t_node_boolean(result));
        self.bind(if_exception);
        self.update_embedded_feedback::<EmbeddedFeedbackTraitsCompareOperationFeedback, 5>(
            var_type_feedback.value(),
            bytecode_array,
            feedback_offset,
        );
        self.call_runtime_with_arg::<Object>(
            FunctionId::ReThrow,
            TNode::from_t_node_context(self.load_context_from_baseline()),
            var_exception.value(),
        );
        self.unreachable();
    }

    #[inline]
    pub unsafe fn destroy(&self) { CodeStubAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) { CodeStubAssembler::construct(self, state); }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        &self,
        index: CompareWithEmbeddedFeedbackDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<T>
    where
        CodeAssembler: Parameter<T>,
    {
        <CodeAssembler as Parameter<T>>::parameter(self, index as i32, loc)
    }

    #[inline]
    pub unsafe fn unchecked_parameter(
        &self,
        index: CompareWithEmbeddedFeedbackDescriptorParameterIndices,
    ) -> TNode<IntPtrT> {
        CodeAssembler::unchecked_parameter::<IntPtrT>(self, index as i32)
    }
}

impl rt::Destroy for EqualWithEmbeddedFeedbackAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut EqualWithEmbeddedFeedbackAssembler) {
        EqualWithEmbeddedFeedbackAssembler::destroy(&*this)
    }
}

impl Generate {
    pub unsafe fn StrictEqual_WithEmbeddedFeedback(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = StrictEqualWithEmbeddedFeedbackAssembler::construct(state));
        state.set_initial_debug_information(
            c"StrictEqual_WithEmbeddedFeedback".p(),
            c"../../src/builtins/builtins-number-gen.cc".p(),
            343,
        );
        assembler.emit_builtin_prolog(builtin::StrictEqual_WithEmbeddedFeedback);
        assembler.generate_strict_equal_with_embedded_feedback_impl();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StrictEqualWithEmbeddedFeedbackAssembler {
    pub base: CodeStubAssembler,
}

rt::derives!(StrictEqualWithEmbeddedFeedbackAssembler, base: CodeStubAssembler);

impl StrictEqualWithEmbeddedFeedbackAssembler {
    pub unsafe fn generate_strict_equal_with_embedded_feedback_impl(&self) {
        let lhs = self.parameter::<Object>(
            CompareWithEmbeddedFeedbackDescriptorParameterIndices::Left,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_649_VALUE.p() }),
        );
        let rhs = self.parameter::<Object>(
            CompareWithEmbeddedFeedbackDescriptorParameterIndices::Right,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_617_VALUE.p() }),
        );
        let bytecode_array = self.parameter::<BytecodeArray>(
            CompareWithEmbeddedFeedbackDescriptorParameterIndices::BytecodeArray,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1692_VALUE.p() }),
        );
        let feedback_offset =
            self.unchecked_parameter(CompareWithEmbeddedFeedbackDescriptorParameterIndices::FeedbackOffset);
        rt::object!(
            TypedCodeAssemblerVariable<Smi>,
            var_type_feedback = TypedCodeAssemblerVariable::<Smi>::construct::<
                { PHI_MACHINE_REPRESENTATION_OF_SMI as u8 },
            >(self.base_code_assembler.p())
        );
        let result = self.strict_equal(lhs, rhs, var_type_feedback);
        self.update_embedded_feedback::<EmbeddedFeedbackTraitsCompareOperationFeedback, 5>(
            var_type_feedback.value(),
            bytecode_array,
            feedback_offset,
        );
        self.return_(TNode::from_t_node_boolean(result));
    }

    #[inline]
    pub unsafe fn destroy(&self) { CodeStubAssembler::destroy(self); }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        &self,
        index: CompareWithEmbeddedFeedbackDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<T>
    where
        CodeAssembler: Parameter<T>,
    {
        <CodeAssembler as Parameter<T>>::parameter(self, index as i32, loc)
    }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) { CodeStubAssembler::construct(self, state); }

    #[inline]
    pub unsafe fn unchecked_parameter(
        &self,
        index: CompareWithEmbeddedFeedbackDescriptorParameterIndices,
    ) -> TNode<IntPtrT> {
        CodeAssembler::unchecked_parameter::<IntPtrT>(self, index as i32)
    }
}

impl rt::Destroy for StrictEqualWithEmbeddedFeedbackAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut StrictEqualWithEmbeddedFeedbackAssembler) {
        StrictEqualWithEmbeddedFeedbackAssembler::destroy(&*this)
    }
}

impl Generate {
    pub unsafe fn Equal_Generic_Baseline(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = EqualGenericBaselineAssembler::construct(state));
        state.set_initial_debug_information(
            c"Equal_Generic_Baseline".p(),
            c"../../src/builtins/builtins-number-gen.cc".p(),
            358,
        );
        assembler.emit_builtin_prolog(builtin::Equal_Generic_Baseline);
        assembler.generate_equal_generic_baseline_impl();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EqualGenericBaselineAssembler {
    pub base: CodeStubAssembler,
}

rt::derives!(EqualGenericBaselineAssembler, base: CodeStubAssembler);

impl EqualGenericBaselineAssembler {
    pub unsafe fn generate_equal_generic_baseline_impl(&self) {
        let lhs = self.parameter(
            CompareWithEmbeddedFeedbackOffsetDescriptorParameterIndices::Left,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_681_VALUE.p() }),
        );
        let rhs = self.parameter(
            CompareWithEmbeddedFeedbackOffsetDescriptorParameterIndices::Right,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1565_VALUE.p() }),
        );
        let feedback_offset =
            self.unchecked_parameter(CompareWithEmbeddedFeedbackOffsetDescriptorParameterIndices::FeedbackOffset);
        rt::object!(
            TypedCodeAssemblerVariable<Smi>,
            var_type_feedback = TypedCodeAssemblerVariable::<Smi>::construct::<
                { PHI_MACHINE_REPRESENTATION_OF_SMI as u8 },
            >(self.base_code_assembler.p())
        );
        rt::object!(
            TypedCodeAssemblerVariable<Object>,
            var_exception = TypedCodeAssemblerVariable::<Object>::construct::<
                { PHI_MACHINE_REPRESENTATION_OF_OBJECT as u8 },
            >(self.base_code_assembler.p())
        );
        rt::object!(
            if_exception =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::Deferred)
        );
        let result: TNode<Boolean> = {
            rt::object!(
                handler = ScopedExceptionHandler::construct_code_assembler_label(
                    self.base_code_assembler.p(),
                    if_exception,
                    var_exception
                )
            );
            self.equal_fn(
                lhs,
                rhs,
                Ptr::to(
                    &mut rt::scoped::<function_3<TNode<Context>>>(rt::function!(
                        move || self.load_context_from_baseline()
                    ))
                    .0,
                ),
                var_type_feedback,
            )
        };
        let mut bytecode_array = self.load_bytecode_array_from_baseline();
        self.update_embedded_feedback::<EmbeddedFeedbackTraitsCompareOperationFeedback, 5>(
            var_type_feedback.value(),
            bytecode_array,
            feedback_offset,
        );
        self.return_(TNode::from_t_node_boolean(result));
        self.bind(if_exception);
        bytecode_array = self.load_bytecode_array_from_baseline();
        self.update_embedded_feedback::<EmbeddedFeedbackTraitsCompareOperationFeedback, 5>(
            var_type_feedback.value(),
            bytecode_array,
            feedback_offset,
        );
        self.call_runtime_with_arg::<Object>(
            FunctionId::ReThrow,
            TNode::from_t_node_context(self.load_context_from_baseline()),
            var_exception.value(),
        );
        self.unreachable();
    }

    #[inline]
    pub unsafe fn destroy(&self) { CodeStubAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) { CodeStubAssembler::construct(self, state); }

    #[inline]
    pub unsafe fn parameter(
        &self,
        index: CompareWithEmbeddedFeedbackOffsetDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Object> {
        CodeAssembler::parameter::<Object>(self, index as i32, loc)
    }

    #[inline]
    pub unsafe fn unchecked_parameter(
        &self,
        index: CompareWithEmbeddedFeedbackOffsetDescriptorParameterIndices,
    ) -> TNode<IntPtrT> {
        CodeAssembler::unchecked_parameter::<IntPtrT>(self, index as i32)
    }
}

impl rt::Destroy for EqualGenericBaselineAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut EqualGenericBaselineAssembler) { EqualGenericBaselineAssembler::destroy(&*this) }
}

impl Generate {
    pub unsafe fn StrictEqual_Generic_Baseline(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = StrictEqualGenericBaselineAssembler::construct(state));
        state.set_initial_debug_information(
            c"StrictEqual_Generic_Baseline".p(),
            c"../../src/builtins/builtins-number-gen.cc".p(),
            390,
        );
        assembler.emit_builtin_prolog(builtin::StrictEqual_Generic_Baseline);
        assembler.generate_strict_equal_generic_baseline_impl();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StrictEqualGenericBaselineAssembler {
    pub base: CodeStubAssembler,
}

rt::derives!(StrictEqualGenericBaselineAssembler, base: CodeStubAssembler);

impl StrictEqualGenericBaselineAssembler {
    pub unsafe fn generate_strict_equal_generic_baseline_impl(&self) {
        let lhs = self.parameter(
            CompareWithEmbeddedFeedbackOffsetDescriptorParameterIndices::Left,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1608_VALUE.p() }),
        );
        let rhs = self.parameter(
            CompareWithEmbeddedFeedbackOffsetDescriptorParameterIndices::Right,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1907_VALUE.p() }),
        );
        let feedback_offset =
            self.unchecked_parameter(CompareWithEmbeddedFeedbackOffsetDescriptorParameterIndices::FeedbackOffset);
        rt::object!(
            TypedCodeAssemblerVariable<Smi>,
            var_type_feedback = TypedCodeAssemblerVariable::<Smi>::construct::<
                { PHI_MACHINE_REPRESENTATION_OF_SMI as u8 },
            >(self.base_code_assembler.p())
        );
        let result = self.strict_equal(lhs, rhs, var_type_feedback);
        self.update_embedded_feedback::<EmbeddedFeedbackTraitsCompareOperationFeedback, 5>(
            var_type_feedback.value(),
            self.load_bytecode_array_from_baseline(),
            feedback_offset,
        );
        self.return_(TNode::from_t_node_boolean(result));
    }

    #[inline]
    pub unsafe fn destroy(&self) { CodeStubAssembler::destroy(self); }

    #[inline]
    pub unsafe fn parameter(
        &self,
        index: CompareWithEmbeddedFeedbackOffsetDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Object> {
        CodeAssembler::parameter::<Object>(self, index as i32, loc)
    }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) { CodeStubAssembler::construct(self, state); }

    #[inline]
    pub unsafe fn unchecked_parameter(
        &self,
        index: CompareWithEmbeddedFeedbackOffsetDescriptorParameterIndices,
    ) -> TNode<IntPtrT> {
        CodeAssembler::unchecked_parameter::<IntPtrT>(self, index as i32)
    }
}

impl rt::Destroy for StrictEqualGenericBaselineAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut StrictEqualGenericBaselineAssembler) {
        StrictEqualGenericBaselineAssembler::destroy(&*this)
    }
}

impl Generate {
    pub unsafe fn IncrementAndTryPatchCode(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = IncrementAndTryPatchCodeAssembler::construct(state));
        state.set_initial_debug_information(
            c"IncrementAndTryPatchCode".p(),
            c"../../src/builtins/builtins-number-gen.cc".p(),
            433,
        );
        assembler.emit_builtin_prolog(builtin::IncrementAndTryPatchCode);
        assembler.generate_increment_and_try_patch_code_impl();
    }

    pub unsafe fn Increment_None_Baseline(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = IncrementNoneBaselineAssembler::construct(state));
        state.set_initial_debug_information(
            c"Increment_None_Baseline".p(),
            c"../../src/builtins/builtins-number-gen.cc".p(),
            433,
        );
        assembler.emit_builtin_prolog(builtin::Increment_None_Baseline);
        assembler.generate_increment_none_baseline_impl();
    }

    pub unsafe fn Increment_SignedSmall_Baseline(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = IncrementSignedSmallBaselineAssembler::construct(state));
        state.set_initial_debug_information(
            c"Increment_SignedSmall_Baseline".p(),
            c"../../src/builtins/builtins-number-gen.cc".p(),
            433,
        );
        assembler.emit_builtin_prolog(builtin::Increment_SignedSmall_Baseline);
        assembler.generate_increment_signed_small_baseline_impl();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IncrementAndTryPatchCodeAssembler {
    pub base: CodeStubAssembler,
}

rt::derives!(IncrementAndTryPatchCodeAssembler, base: CodeStubAssembler);

impl IncrementAndTryPatchCodeAssembler {
    pub unsafe fn generate_increment_and_try_patch_code_impl(&self) {
        let value = self.parameter(
            UnaryOpAndTryPatchCodeDescriptorParameterIndices::Value,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_371_VALUE.p() }),
        );
        let current_feedback =
            self.unchecked_parameter::<Int32T>(UnaryOpAndTryPatchCodeDescriptorParameterIndices::CurrentFeedback);
        let feedback_offset =
            self.unchecked_parameter::<UintPtrT>(UnaryOpAndTryPatchCodeDescriptorParameterIndices::FeedbackOffset);
        self.generate_unary_op_and_try_patch_code(Operation::Increment, value, current_feedback, feedback_offset);
    }

    #[inline]
    pub unsafe fn destroy(&self) { CodeStubAssembler::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IncrementNoneBaselineAssembler {
    pub base: CodeStubAssembler,
}

rt::derives!(IncrementNoneBaselineAssembler, base: CodeStubAssembler);

impl IncrementNoneBaselineAssembler {
    pub unsafe fn generate_increment_none_baseline_impl(&self) {
        let value = self.parameter(
            UnaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices::Value,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1940_VALUE.p() }),
        );
        let feedback_offset =
            self.unchecked_parameter(UnaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices::FeedbackOffset);
        self.tail_call_builtin_with_3_args::<Object, Int32T, UintPtrT>(
            builtin::IncrementAndTryPatchCode,
            TNode::from_t_node_context(self.load_context_from_baseline()),
            value,
            self.int32_constant(BinaryOperationFeedbackTypeIndex::None as i32),
            feedback_offset,
        );
    }

    #[inline]
    pub unsafe fn destroy(&self) { CodeStubAssembler::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IncrementSignedSmallBaselineAssembler {
    pub base: CodeStubAssembler,
}

rt::derives!(IncrementSignedSmallBaselineAssembler, base: CodeStubAssembler);

impl IncrementSignedSmallBaselineAssembler {
    pub unsafe fn generate_increment_signed_small_baseline_impl(&self) {
        let value = self.parameter(
            UnaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices::Value,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_448_VALUE.p() }),
        );
        let feedback_offset =
            self.unchecked_parameter(UnaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices::FeedbackOffset);
        self.generate_smi_unary_op(Operation::Increment, value, feedback_offset, builtin::IncrementAndTryPatchCode);
    }

    #[inline]
    pub unsafe fn destroy(&self) { CodeStubAssembler::destroy(self); }
}

impl IncrementAndTryPatchCodeAssembler {
    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) { CodeStubAssembler::construct(self, state); }

    #[inline]
    pub unsafe fn parameter(
        &self,
        index: UnaryOpAndTryPatchCodeDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Object> {
        CodeAssembler::parameter::<Object>(self, index as i32, loc)
    }

    #[inline]
    pub unsafe fn unchecked_parameter<T: Copy>(
        &self,
        index: UnaryOpAndTryPatchCodeDescriptorParameterIndices,
    ) -> TNode<T> {
        CodeAssembler::unchecked_parameter::<T>(self, index as i32)
    }
}

impl IncrementNoneBaselineAssembler {
    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) { CodeStubAssembler::construct(self, state); }

    #[inline]
    pub unsafe fn parameter(
        &self,
        index: UnaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Object> {
        CodeAssembler::parameter::<Object>(self, index as i32, loc)
    }

    #[inline]
    pub unsafe fn unchecked_parameter(
        &self,
        index: UnaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices,
    ) -> TNode<UintPtrT> {
        CodeAssembler::unchecked_parameter::<UintPtrT>(self, index as i32)
    }
}

impl IncrementSignedSmallBaselineAssembler {
    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) { CodeStubAssembler::construct(self, state); }

    #[inline]
    pub unsafe fn parameter(
        &self,
        index: UnaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Object> {
        CodeAssembler::parameter::<Object>(self, index as i32, loc)
    }

    #[inline]
    pub unsafe fn unchecked_parameter(
        &self,
        index: UnaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices,
    ) -> TNode<UintPtrT> {
        CodeAssembler::unchecked_parameter::<UintPtrT>(self, index as i32)
    }
}

impl rt::Destroy for IncrementAndTryPatchCodeAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut IncrementAndTryPatchCodeAssembler) {
        IncrementAndTryPatchCodeAssembler::destroy(&*this)
    }
}

impl rt::Destroy for IncrementNoneBaselineAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut IncrementNoneBaselineAssembler) { IncrementNoneBaselineAssembler::destroy(&*this) }
}

impl rt::Destroy for IncrementSignedSmallBaselineAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut IncrementSignedSmallBaselineAssembler) {
        IncrementSignedSmallBaselineAssembler::destroy(&*this)
    }
}

impl Generate {
    pub unsafe fn DecrementAndTryPatchCode(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = DecrementAndTryPatchCodeAssembler::construct(state));
        state.set_initial_debug_information(
            c"DecrementAndTryPatchCode".p(),
            c"../../src/builtins/builtins-number-gen.cc".p(),
            434,
        );
        assembler.emit_builtin_prolog(builtin::DecrementAndTryPatchCode);
        assembler.generate_decrement_and_try_patch_code_impl();
    }

    pub unsafe fn Decrement_None_Baseline(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = DecrementNoneBaselineAssembler::construct(state));
        state.set_initial_debug_information(
            c"Decrement_None_Baseline".p(),
            c"../../src/builtins/builtins-number-gen.cc".p(),
            434,
        );
        assembler.emit_builtin_prolog(builtin::Decrement_None_Baseline);
        assembler.generate_decrement_none_baseline_impl();
    }

    pub unsafe fn Decrement_SignedSmall_Baseline(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = DecrementSignedSmallBaselineAssembler::construct(state));
        state.set_initial_debug_information(
            c"Decrement_SignedSmall_Baseline".p(),
            c"../../src/builtins/builtins-number-gen.cc".p(),
            434,
        );
        assembler.emit_builtin_prolog(builtin::Decrement_SignedSmall_Baseline);
        assembler.generate_decrement_signed_small_baseline_impl();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DecrementAndTryPatchCodeAssembler {
    pub base: CodeStubAssembler,
}

rt::derives!(DecrementAndTryPatchCodeAssembler, base: CodeStubAssembler);

impl DecrementAndTryPatchCodeAssembler {
    pub unsafe fn generate_decrement_and_try_patch_code_impl(&self) {
        let value = self.parameter(
            UnaryOpAndTryPatchCodeDescriptorParameterIndices::Value,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1187_VALUE.p() }),
        );
        let current_feedback =
            self.unchecked_parameter::<Int32T>(UnaryOpAndTryPatchCodeDescriptorParameterIndices::CurrentFeedback);
        let feedback_offset =
            self.unchecked_parameter::<UintPtrT>(UnaryOpAndTryPatchCodeDescriptorParameterIndices::FeedbackOffset);
        self.generate_unary_op_and_try_patch_code(Operation::Decrement, value, current_feedback, feedback_offset);
    }

    #[inline]
    pub unsafe fn destroy(&self) { CodeStubAssembler::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DecrementNoneBaselineAssembler {
    pub base: CodeStubAssembler,
}

rt::derives!(DecrementNoneBaselineAssembler, base: CodeStubAssembler);

impl DecrementNoneBaselineAssembler {
    pub unsafe fn generate_decrement_none_baseline_impl(&self) {
        let value = self.parameter(
            UnaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices::Value,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_517_VALUE.p() }),
        );
        let feedback_offset =
            self.unchecked_parameter(UnaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices::FeedbackOffset);
        self.tail_call_builtin_with_3_args::<Object, Int32T, UintPtrT>(
            builtin::DecrementAndTryPatchCode,
            TNode::from_t_node_context(self.load_context_from_baseline()),
            value,
            self.int32_constant(BinaryOperationFeedbackTypeIndex::None as i32),
            feedback_offset,
        );
    }

    #[inline]
    pub unsafe fn destroy(&self) { CodeStubAssembler::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DecrementSignedSmallBaselineAssembler {
    pub base: CodeStubAssembler,
}

rt::derives!(DecrementSignedSmallBaselineAssembler, base: CodeStubAssembler);

impl DecrementSignedSmallBaselineAssembler {
    pub unsafe fn generate_decrement_signed_small_baseline_impl(&self) {
        let value = self.parameter(
            UnaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices::Value,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_38_VALUE.p() }),
        );
        let feedback_offset =
            self.unchecked_parameter(UnaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices::FeedbackOffset);
        self.generate_smi_unary_op(Operation::Decrement, value, feedback_offset, builtin::DecrementAndTryPatchCode);
    }

    #[inline]
    pub unsafe fn destroy(&self) { CodeStubAssembler::destroy(self); }
}

impl DecrementAndTryPatchCodeAssembler {
    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) { CodeStubAssembler::construct(self, state); }

    #[inline]
    pub unsafe fn parameter(
        &self,
        index: UnaryOpAndTryPatchCodeDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Object> {
        CodeAssembler::parameter::<Object>(self, index as i32, loc)
    }

    #[inline]
    pub unsafe fn unchecked_parameter<T: Copy>(
        &self,
        index: UnaryOpAndTryPatchCodeDescriptorParameterIndices,
    ) -> TNode<T> {
        CodeAssembler::unchecked_parameter::<T>(self, index as i32)
    }
}

impl DecrementNoneBaselineAssembler {
    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) { CodeStubAssembler::construct(self, state); }

    #[inline]
    pub unsafe fn parameter(
        &self,
        index: UnaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Object> {
        CodeAssembler::parameter::<Object>(self, index as i32, loc)
    }

    #[inline]
    pub unsafe fn unchecked_parameter(
        &self,
        index: UnaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices,
    ) -> TNode<UintPtrT> {
        CodeAssembler::unchecked_parameter::<UintPtrT>(self, index as i32)
    }
}

impl DecrementSignedSmallBaselineAssembler {
    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) { CodeStubAssembler::construct(self, state); }

    #[inline]
    pub unsafe fn parameter(
        &self,
        index: UnaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Object> {
        CodeAssembler::parameter::<Object>(self, index as i32, loc)
    }

    #[inline]
    pub unsafe fn unchecked_parameter(
        &self,
        index: UnaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices,
    ) -> TNode<UintPtrT> {
        CodeAssembler::unchecked_parameter::<UintPtrT>(self, index as i32)
    }
}

impl rt::Destroy for DecrementAndTryPatchCodeAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut DecrementAndTryPatchCodeAssembler) {
        DecrementAndTryPatchCodeAssembler::destroy(&*this)
    }
}

impl rt::Destroy for DecrementNoneBaselineAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut DecrementNoneBaselineAssembler) { DecrementNoneBaselineAssembler::destroy(&*this) }
}

impl rt::Destroy for DecrementSignedSmallBaselineAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut DecrementSignedSmallBaselineAssembler) {
        DecrementSignedSmallBaselineAssembler::destroy(&*this)
    }
}

impl Generate {
    pub unsafe fn NegateAndTryPatchCode(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = NegateAndTryPatchCodeAssembler::construct(state));
        state.set_initial_debug_information(
            c"NegateAndTryPatchCode".p(),
            c"../../src/builtins/builtins-number-gen.cc".p(),
            435,
        );
        assembler.emit_builtin_prolog(builtin::NegateAndTryPatchCode);
        assembler.generate_negate_and_try_patch_code_impl();
    }

    pub unsafe fn Negate_None_Baseline(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = NegateNoneBaselineAssembler::construct(state));
        state.set_initial_debug_information(
            c"Negate_None_Baseline".p(),
            c"../../src/builtins/builtins-number-gen.cc".p(),
            435,
        );
        assembler.emit_builtin_prolog(builtin::Negate_None_Baseline);
        assembler.generate_negate_none_baseline_impl();
    }

    pub unsafe fn Negate_SignedSmall_Baseline(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = NegateSignedSmallBaselineAssembler::construct(state));
        state.set_initial_debug_information(
            c"Negate_SignedSmall_Baseline".p(),
            c"../../src/builtins/builtins-number-gen.cc".p(),
            435,
        );
        assembler.emit_builtin_prolog(builtin::Negate_SignedSmall_Baseline);
        assembler.generate_negate_signed_small_baseline_impl();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NegateAndTryPatchCodeAssembler {
    pub base: CodeStubAssembler,
}

rt::derives!(NegateAndTryPatchCodeAssembler, base: CodeStubAssembler);

impl NegateAndTryPatchCodeAssembler {
    pub unsafe fn generate_negate_and_try_patch_code_impl(&self) {
        let value = self.parameter(
            UnaryOpAndTryPatchCodeDescriptorParameterIndices::Value,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1671_VALUE.p() }),
        );
        let current_feedback =
            self.unchecked_parameter::<Int32T>(UnaryOpAndTryPatchCodeDescriptorParameterIndices::CurrentFeedback);
        let feedback_offset =
            self.unchecked_parameter::<UintPtrT>(UnaryOpAndTryPatchCodeDescriptorParameterIndices::FeedbackOffset);
        self.generate_unary_op_and_try_patch_code(Operation::Negate, value, current_feedback, feedback_offset);
    }

    #[inline]
    pub unsafe fn destroy(&self) { CodeStubAssembler::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NegateNoneBaselineAssembler {
    pub base: CodeStubAssembler,
}

rt::derives!(NegateNoneBaselineAssembler, base: CodeStubAssembler);

impl NegateNoneBaselineAssembler {
    pub unsafe fn generate_negate_none_baseline_impl(&self) {
        let value = self.parameter(
            UnaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices::Value,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1133_VALUE.p() }),
        );
        let feedback_offset =
            self.unchecked_parameter(UnaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices::FeedbackOffset);
        self.tail_call_builtin_with_3_args::<Object, Int32T, UintPtrT>(
            builtin::NegateAndTryPatchCode,
            TNode::from_t_node_context(self.load_context_from_baseline()),
            value,
            self.int32_constant(BinaryOperationFeedbackTypeIndex::None as i32),
            feedback_offset,
        );
    }

    #[inline]
    pub unsafe fn destroy(&self) { CodeStubAssembler::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NegateSignedSmallBaselineAssembler {
    pub base: CodeStubAssembler,
}

rt::derives!(NegateSignedSmallBaselineAssembler, base: CodeStubAssembler);

impl NegateSignedSmallBaselineAssembler {
    pub unsafe fn generate_negate_signed_small_baseline_impl(&self) {
        let value = self.parameter(
            UnaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices::Value,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_731_VALUE.p() }),
        );
        let feedback_offset =
            self.unchecked_parameter(UnaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices::FeedbackOffset);
        self.generate_smi_unary_op(Operation::Negate, value, feedback_offset, builtin::NegateAndTryPatchCode);
    }

    #[inline]
    pub unsafe fn destroy(&self) { CodeStubAssembler::destroy(self); }
}

impl NegateAndTryPatchCodeAssembler {
    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) { CodeStubAssembler::construct(self, state); }

    #[inline]
    pub unsafe fn parameter(
        &self,
        index: UnaryOpAndTryPatchCodeDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Object> {
        CodeAssembler::parameter::<Object>(self, index as i32, loc)
    }

    #[inline]
    pub unsafe fn unchecked_parameter<T: Copy>(
        &self,
        index: UnaryOpAndTryPatchCodeDescriptorParameterIndices,
    ) -> TNode<T> {
        CodeAssembler::unchecked_parameter::<T>(self, index as i32)
    }
}

impl NegateNoneBaselineAssembler {
    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) { CodeStubAssembler::construct(self, state); }

    #[inline]
    pub unsafe fn parameter(
        &self,
        index: UnaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Object> {
        CodeAssembler::parameter::<Object>(self, index as i32, loc)
    }

    #[inline]
    pub unsafe fn unchecked_parameter(
        &self,
        index: UnaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices,
    ) -> TNode<UintPtrT> {
        CodeAssembler::unchecked_parameter::<UintPtrT>(self, index as i32)
    }
}

impl NegateSignedSmallBaselineAssembler {
    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) { CodeStubAssembler::construct(self, state); }

    #[inline]
    pub unsafe fn parameter(
        &self,
        index: UnaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Object> {
        CodeAssembler::parameter::<Object>(self, index as i32, loc)
    }

    #[inline]
    pub unsafe fn unchecked_parameter(
        &self,
        index: UnaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices,
    ) -> TNode<UintPtrT> {
        CodeAssembler::unchecked_parameter::<UintPtrT>(self, index as i32)
    }
}

impl rt::Destroy for NegateAndTryPatchCodeAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut NegateAndTryPatchCodeAssembler) { NegateAndTryPatchCodeAssembler::destroy(&*this) }
}

impl rt::Destroy for NegateNoneBaselineAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut NegateNoneBaselineAssembler) { NegateNoneBaselineAssembler::destroy(&*this) }
}

impl rt::Destroy for NegateSignedSmallBaselineAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut NegateSignedSmallBaselineAssembler) {
        NegateSignedSmallBaselineAssembler::destroy(&*this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitwiseNotAndTryPatchCodeAssembler {
    pub base: CodeStubAssembler,
}

rt::derives!(BitwiseNotAndTryPatchCodeAssembler, base: CodeStubAssembler);

impl BitwiseNotAndTryPatchCodeAssembler {
    pub unsafe fn generate_bitwise_not_and_try_patch_code_impl(&self) {
        let value = self.parameter(
            UnaryOpAndTryPatchCodeDescriptorParameterIndices::Value,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1152_VALUE.p() }),
        );
        let current_feedback =
            self.unchecked_parameter::<Int32T>(UnaryOpAndTryPatchCodeDescriptorParameterIndices::CurrentFeedback);
        let feedback_offset =
            self.unchecked_parameter::<UintPtrT>(UnaryOpAndTryPatchCodeDescriptorParameterIndices::FeedbackOffset);
        self.generate_unary_op_and_try_patch_code(Operation::BitwiseNot, value, current_feedback, feedback_offset);
    }

    #[inline]
    pub unsafe fn destroy(&self) { CodeStubAssembler::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitwiseNotNoneBaselineAssembler {
    pub base: CodeStubAssembler,
}

rt::derives!(BitwiseNotNoneBaselineAssembler, base: CodeStubAssembler);

impl BitwiseNotNoneBaselineAssembler {
    pub unsafe fn generate_bitwise_not_none_baseline_impl(&self) {
        let value = self.parameter(
            UnaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices::Value,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_437_VALUE.p() }),
        );
        let feedback_offset =
            self.unchecked_parameter(UnaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices::FeedbackOffset);
        self.tail_call_builtin_with_3_args::<Object, Int32T, UintPtrT>(
            builtin::BitwiseNotAndTryPatchCode,
            TNode::from_t_node_context(self.load_context_from_baseline()),
            value,
            self.int32_constant(BinaryOperationFeedbackTypeIndex::None as i32),
            feedback_offset,
        );
    }

    #[inline]
    pub unsafe fn destroy(&self) { CodeStubAssembler::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitwiseNotSignedSmallBaselineAssembler {
    pub base: CodeStubAssembler,
}

rt::derives!(BitwiseNotSignedSmallBaselineAssembler, base: CodeStubAssembler);

impl BitwiseNotSignedSmallBaselineAssembler {
    pub unsafe fn generate_bitwise_not_signed_small_baseline_impl(&self) {
        let value = self.parameter(
            UnaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices::Value,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1009_VALUE.p() }),
        );
        let feedback_offset =
            self.unchecked_parameter(UnaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices::FeedbackOffset);
        self.generate_smi_unary_op(Operation::BitwiseNot, value, feedback_offset, builtin::BitwiseNotAndTryPatchCode);
    }

    #[inline]
    pub unsafe fn destroy(&self) { CodeStubAssembler::destroy(self); }
}

impl Generate {
    pub unsafe fn BitwiseNotAndTryPatchCode(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = BitwiseNotAndTryPatchCodeAssembler::construct(state));
        state.set_initial_debug_information(
            c"BitwiseNotAndTryPatchCode".p(),
            c"../../src/builtins/builtins-number-gen.cc".p(),
            436,
        );
        assembler.emit_builtin_prolog(builtin::BitwiseNotAndTryPatchCode);
        assembler.generate_bitwise_not_and_try_patch_code_impl();
    }

    pub unsafe fn BitwiseNot_None_Baseline(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = BitwiseNotNoneBaselineAssembler::construct(state));
        state.set_initial_debug_information(
            c"BitwiseNot_None_Baseline".p(),
            c"../../src/builtins/builtins-number-gen.cc".p(),
            436,
        );
        assembler.emit_builtin_prolog(builtin::BitwiseNot_None_Baseline);
        assembler.generate_bitwise_not_none_baseline_impl();
    }

    pub unsafe fn BitwiseNot_SignedSmall_Baseline(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = BitwiseNotSignedSmallBaselineAssembler::construct(state));
        state.set_initial_debug_information(
            c"BitwiseNot_SignedSmall_Baseline".p(),
            c"../../src/builtins/builtins-number-gen.cc".p(),
            436,
        );
        assembler.emit_builtin_prolog(builtin::BitwiseNot_SignedSmall_Baseline);
        assembler.generate_bitwise_not_signed_small_baseline_impl();
    }
}

impl BitwiseNotAndTryPatchCodeAssembler {
    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) { CodeStubAssembler::construct(self, state); }

    #[inline]
    pub unsafe fn parameter(
        &self,
        index: UnaryOpAndTryPatchCodeDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Object> {
        CodeAssembler::parameter::<Object>(self, index as i32, loc)
    }

    #[inline]
    pub unsafe fn unchecked_parameter<T: Copy>(
        &self,
        index: UnaryOpAndTryPatchCodeDescriptorParameterIndices,
    ) -> TNode<T> {
        CodeAssembler::unchecked_parameter::<T>(self, index as i32)
    }
}

impl BitwiseNotNoneBaselineAssembler {
    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) { CodeStubAssembler::construct(self, state); }

    #[inline]
    pub unsafe fn parameter(
        &self,
        index: UnaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Object> {
        CodeAssembler::parameter::<Object>(self, index as i32, loc)
    }

    #[inline]
    pub unsafe fn unchecked_parameter(
        &self,
        index: UnaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices,
    ) -> TNode<UintPtrT> {
        CodeAssembler::unchecked_parameter::<UintPtrT>(self, index as i32)
    }
}

impl BitwiseNotSignedSmallBaselineAssembler {
    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) { CodeStubAssembler::construct(self, state); }

    #[inline]
    pub unsafe fn parameter(
        &self,
        index: UnaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Object> {
        CodeAssembler::parameter::<Object>(self, index as i32, loc)
    }

    #[inline]
    pub unsafe fn unchecked_parameter(
        &self,
        index: UnaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices,
    ) -> TNode<UintPtrT> {
        CodeAssembler::unchecked_parameter::<UintPtrT>(self, index as i32)
    }
}

impl rt::Destroy for BitwiseNotAndTryPatchCodeAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut BitwiseNotAndTryPatchCodeAssembler) {
        BitwiseNotAndTryPatchCodeAssembler::destroy(&*this)
    }
}

impl rt::Destroy for BitwiseNotNoneBaselineAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut BitwiseNotNoneBaselineAssembler) { BitwiseNotNoneBaselineAssembler::destroy(&*this) }
}

impl rt::Destroy for BitwiseNotSignedSmallBaselineAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut BitwiseNotSignedSmallBaselineAssembler) {
        BitwiseNotSignedSmallBaselineAssembler::destroy(&*this)
    }
}

impl Generate {
    /// Negate-only Number stub.
    pub unsafe fn Negate_Number_Baseline(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        // Negate-only Number stub.
        rt::object!(assembler = NegateNumberBaselineAssembler::construct(state));
        state.set_initial_debug_information(
            c"Negate_Number_Baseline".p(),
            c"../../src/builtins/builtins-number-gen.cc".p(),
            440,
        );
        assembler.emit_builtin_prolog(builtin::Negate_Number_Baseline);
        assembler.generate_negate_number_baseline_impl();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NegateNumberBaselineAssembler {
    pub base: CodeStubAssembler,
}

rt::derives!(NegateNumberBaselineAssembler, base: CodeStubAssembler);

impl NegateNumberBaselineAssembler {
    pub unsafe fn generate_negate_number_baseline_impl(&self) {
        let value = self.parameter(
            UnaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices::Value,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1036_VALUE.p() }),
        );
        let feedback_offset =
            self.unchecked_parameter(UnaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices::FeedbackOffset);
        self.generate_number_negate(value, feedback_offset);
    }

    #[inline]
    pub unsafe fn destroy(&self) { CodeStubAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) {
        CodeStubAssembler::construct(self, state);
        // Negate-only Number stub.
    }

    #[inline]
    pub unsafe fn parameter(
        &self,
        index: UnaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Object> {
        // Negate-only Number stub.
        CodeAssembler::parameter::<Object>(self, index as i32, loc)
    }

    #[inline]
    pub unsafe fn unchecked_parameter(
        &self,
        index: UnaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices,
    ) -> TNode<UintPtrT> {
        // Negate-only Number stub.
        CodeAssembler::unchecked_parameter::<UintPtrT>(self, index as i32)
    }
}

impl rt::Destroy for NegateNumberBaselineAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut NegateNumberBaselineAssembler) { NegateNumberBaselineAssembler::destroy(&*this) }
}

impl Generate {
    pub unsafe fn StrictEqualAndTryPatchCode(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = StrictEqualAndTryPatchCodeAssembler::construct(state));
        state.set_initial_debug_information(
            c"StrictEqualAndTryPatchCode".p(),
            c"../../src/builtins/builtins-number-gen.cc".p(),
            503,
        );
        assembler.emit_builtin_prolog(builtin::StrictEqualAndTryPatchCode);
        assembler.generate_strict_equal_and_try_patch_code_impl();
    }

    pub unsafe fn StrictEqual_None_Baseline(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = StrictEqualNoneBaselineAssembler::construct(state));
        state.set_initial_debug_information(
            c"StrictEqual_None_Baseline".p(),
            c"../../src/builtins/builtins-number-gen.cc".p(),
            503,
        );
        assembler.emit_builtin_prolog(builtin::StrictEqual_None_Baseline);
        assembler.generate_strict_equal_none_baseline_impl();
    }

    pub unsafe fn StrictEqual_Number_Baseline(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = StrictEqualNumberBaselineAssembler::construct(state));
        state.set_initial_debug_information(
            c"StrictEqual_Number_Baseline".p(),
            c"../../src/builtins/builtins-number-gen.cc".p(),
            503,
        );
        assembler.emit_builtin_prolog(builtin::StrictEqual_Number_Baseline);
        assembler.generate_strict_equal_number_baseline_impl();
    }

    pub unsafe fn StrictEqual_SignedSmall_Baseline(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = StrictEqualSignedSmallBaselineAssembler::construct(state));
        state.set_initial_debug_information(
            c"StrictEqual_SignedSmall_Baseline".p(),
            c"../../src/builtins/builtins-number-gen.cc".p(),
            503,
        );
        assembler.emit_builtin_prolog(builtin::StrictEqual_SignedSmall_Baseline);
        assembler.generate_strict_equal_signed_small_baseline_impl();
    }

    pub unsafe fn StrictEqual_String_Baseline(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = StrictEqualStringBaselineAssembler::construct(state));
        state.set_initial_debug_information(
            c"StrictEqual_String_Baseline".p(),
            c"../../src/builtins/builtins-number-gen.cc".p(),
            503,
        );
        assembler.emit_builtin_prolog(builtin::StrictEqual_String_Baseline);
        assembler.generate_strict_equal_string_baseline_impl();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StrictEqualAndTryPatchCodeAssembler {
    pub base: CodeStubAssembler,
}

rt::derives!(StrictEqualAndTryPatchCodeAssembler, base: CodeStubAssembler);

impl StrictEqualAndTryPatchCodeAssembler {
    pub unsafe fn generate_strict_equal_and_try_patch_code_impl(&self) {
        let lhs = self.parameter(
            CompareAndTryPatchCodeDescriptorParameterIndices::Left,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1011_VALUE.p() }),
        );
        let rhs = self.parameter(
            CompareAndTryPatchCodeDescriptorParameterIndices::Right,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1011_VALUE.p() }),
        );
        let current_feedback =
            self.unchecked_parameter::<Int32T>(CompareAndTryPatchCodeDescriptorParameterIndices::CurrentFeedback);
        let feedback_offset =
            self.unchecked_parameter::<UintPtrT>(CompareAndTryPatchCodeDescriptorParameterIndices::FeedbackOffset);
        self.generate_strict_equal_and_try_patch_code(lhs, rhs, current_feedback, feedback_offset);
    }

    #[inline]
    pub unsafe fn destroy(&self) { CodeStubAssembler::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StrictEqualNoneBaselineAssembler {
    pub base: CodeStubAssembler,
}

rt::derives!(StrictEqualNoneBaselineAssembler, base: CodeStubAssembler);

impl StrictEqualNoneBaselineAssembler {
    pub unsafe fn generate_strict_equal_none_baseline_impl(&self) {
        let lhs = self.parameter(
            CompareWithEmbeddedFeedbackOffsetDescriptorParameterIndices::Left,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1668_VALUE.p() }),
        );
        let rhs = self.parameter(
            CompareWithEmbeddedFeedbackOffsetDescriptorParameterIndices::Right,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1668_VALUE.p() }),
        );
        let feedback_offset =
            self.unchecked_parameter(CompareWithEmbeddedFeedbackOffsetDescriptorParameterIndices::FeedbackOffset);
        self.tail_call_builtin_with_4_args::<Object, Object, Int32T, UintPtrT>(
            builtin::StrictEqualAndTryPatchCode,
            TNode::from_t_node_context(self.load_context_from_baseline()),
            lhs,
            rhs,
            self.int32_constant(CompareOperationFeedbackType::None as i32),
            feedback_offset,
        );
    }

    #[inline]
    pub unsafe fn destroy(&self) { CodeStubAssembler::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StrictEqualNumberBaselineAssembler {
    pub base: CodeStubAssembler,
}

rt::derives!(StrictEqualNumberBaselineAssembler, base: CodeStubAssembler);

impl StrictEqualNumberBaselineAssembler {
    pub unsafe fn generate_strict_equal_number_baseline_impl(&self) {
        let lhs = self.parameter(
            CompareWithEmbeddedFeedbackOffsetDescriptorParameterIndices::Left,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1101_VALUE.p() }),
        );
        let rhs = self.parameter(
            CompareWithEmbeddedFeedbackOffsetDescriptorParameterIndices::Right,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1101_VALUE.p() }),
        );
        let feedback_offset =
            self.unchecked_parameter(CompareWithEmbeddedFeedbackOffsetDescriptorParameterIndices::FeedbackOffset);
        self.generate_number_equal(lhs, rhs, feedback_offset, builtin::StrictEqualAndTryPatchCode);
    }

    #[inline]
    pub unsafe fn destroy(&self) { CodeStubAssembler::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StrictEqualSignedSmallBaselineAssembler {
    pub base: CodeStubAssembler,
}

rt::derives!(StrictEqualSignedSmallBaselineAssembler, base: CodeStubAssembler);

impl StrictEqualSignedSmallBaselineAssembler {
    pub unsafe fn generate_strict_equal_signed_small_baseline_impl(&self) {
        let lhs = self.parameter(
            CompareWithEmbeddedFeedbackOffsetDescriptorParameterIndices::Left,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1777_VALUE.p() }),
        );
        let rhs = self.parameter(
            CompareWithEmbeddedFeedbackOffsetDescriptorParameterIndices::Right,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1777_VALUE.p() }),
        );
        let feedback_offset =
            self.unchecked_parameter(CompareWithEmbeddedFeedbackOffsetDescriptorParameterIndices::FeedbackOffset);
        self.generate_smi_equal(lhs, rhs, feedback_offset, builtin::StrictEqualAndTryPatchCode);
    }

    #[inline]
    pub unsafe fn destroy(&self) { CodeStubAssembler::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StrictEqualStringBaselineAssembler {
    pub base: CodeStubAssembler,
}

rt::derives!(StrictEqualStringBaselineAssembler, base: CodeStubAssembler);

impl StrictEqualStringBaselineAssembler {
    pub unsafe fn generate_strict_equal_string_baseline_impl(&self) {
        let lhs = self.parameter(
            CompareWithEmbeddedFeedbackOffsetDescriptorParameterIndices::Left,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1168_VALUE.p() }),
        );
        let rhs = self.parameter(
            CompareWithEmbeddedFeedbackOffsetDescriptorParameterIndices::Right,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1168_VALUE.p() }),
        );
        let feedback_offset =
            self.unchecked_parameter(CompareWithEmbeddedFeedbackOffsetDescriptorParameterIndices::FeedbackOffset);
        self.generate_string_equal(lhs, rhs, feedback_offset, builtin::StrictEqualAndTryPatchCode);
    }

    #[inline]
    pub unsafe fn destroy(&self) { CodeStubAssembler::destroy(self); }
}

impl StrictEqualAndTryPatchCodeAssembler {
    #[inline]
    pub unsafe fn parameter(
        &self,
        index: CompareAndTryPatchCodeDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Object> {
        CodeAssembler::parameter::<Object>(self, index as i32, loc)
    }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) { CodeStubAssembler::construct(self, state); }

    #[inline]
    pub unsafe fn unchecked_parameter<T: Copy>(
        &self,
        index: CompareAndTryPatchCodeDescriptorParameterIndices,
    ) -> TNode<T> {
        CodeAssembler::unchecked_parameter::<T>(self, index as i32)
    }
}

impl StrictEqualNoneBaselineAssembler {
    #[inline]
    pub unsafe fn parameter(
        &self,
        index: CompareWithEmbeddedFeedbackOffsetDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Object> {
        CodeAssembler::parameter::<Object>(self, index as i32, loc)
    }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) { CodeStubAssembler::construct(self, state); }

    #[inline]
    pub unsafe fn unchecked_parameter(
        &self,
        index: CompareWithEmbeddedFeedbackOffsetDescriptorParameterIndices,
    ) -> TNode<UintPtrT> {
        CodeAssembler::unchecked_parameter::<UintPtrT>(self, index as i32)
    }
}

impl StrictEqualNumberBaselineAssembler {
    #[inline]
    pub unsafe fn parameter(
        &self,
        index: CompareWithEmbeddedFeedbackOffsetDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Object> {
        CodeAssembler::parameter::<Object>(self, index as i32, loc)
    }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) { CodeStubAssembler::construct(self, state); }

    #[inline]
    pub unsafe fn unchecked_parameter(
        &self,
        index: CompareWithEmbeddedFeedbackOffsetDescriptorParameterIndices,
    ) -> TNode<UintPtrT> {
        CodeAssembler::unchecked_parameter::<UintPtrT>(self, index as i32)
    }
}

impl StrictEqualSignedSmallBaselineAssembler {
    #[inline]
    pub unsafe fn parameter(
        &self,
        index: CompareWithEmbeddedFeedbackOffsetDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Object> {
        CodeAssembler::parameter::<Object>(self, index as i32, loc)
    }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) { CodeStubAssembler::construct(self, state); }

    #[inline]
    pub unsafe fn unchecked_parameter(
        &self,
        index: CompareWithEmbeddedFeedbackOffsetDescriptorParameterIndices,
    ) -> TNode<UintPtrT> {
        CodeAssembler::unchecked_parameter::<UintPtrT>(self, index as i32)
    }
}

impl StrictEqualStringBaselineAssembler {
    #[inline]
    pub unsafe fn parameter(
        &self,
        index: CompareWithEmbeddedFeedbackOffsetDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Object> {
        CodeAssembler::parameter::<Object>(self, index as i32, loc)
    }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) { CodeStubAssembler::construct(self, state); }

    #[inline]
    pub unsafe fn unchecked_parameter(
        &self,
        index: CompareWithEmbeddedFeedbackOffsetDescriptorParameterIndices,
    ) -> TNode<UintPtrT> {
        CodeAssembler::unchecked_parameter::<UintPtrT>(self, index as i32)
    }
}

impl rt::Destroy for StrictEqualAndTryPatchCodeAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut StrictEqualAndTryPatchCodeAssembler) {
        StrictEqualAndTryPatchCodeAssembler::destroy(&*this)
    }
}

impl rt::Destroy for StrictEqualNoneBaselineAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut StrictEqualNoneBaselineAssembler) { StrictEqualNoneBaselineAssembler::destroy(&*this) }
}

impl rt::Destroy for StrictEqualNumberBaselineAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut StrictEqualNumberBaselineAssembler) {
        StrictEqualNumberBaselineAssembler::destroy(&*this)
    }
}

impl rt::Destroy for StrictEqualSignedSmallBaselineAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut StrictEqualSignedSmallBaselineAssembler) {
        StrictEqualSignedSmallBaselineAssembler::destroy(&*this)
    }
}

impl rt::Destroy for StrictEqualStringBaselineAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut StrictEqualStringBaselineAssembler) {
        StrictEqualStringBaselineAssembler::destroy(&*this)
    }
}

impl Generate {
    pub unsafe fn EqualAndTryPatchCode(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = EqualAndTryPatchCodeAssembler::construct(state));
        state.set_initial_debug_information(
            c"EqualAndTryPatchCode".p(),
            c"../../src/builtins/builtins-number-gen.cc".p(),
            504,
        );
        assembler.emit_builtin_prolog(builtin::EqualAndTryPatchCode);
        assembler.generate_equal_and_try_patch_code_impl();
    }

    pub unsafe fn Equal_None_Baseline(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = EqualNoneBaselineAssembler::construct(state));
        state.set_initial_debug_information(
            c"Equal_None_Baseline".p(),
            c"../../src/builtins/builtins-number-gen.cc".p(),
            504,
        );
        assembler.emit_builtin_prolog(builtin::Equal_None_Baseline);
        assembler.generate_equal_none_baseline_impl();
    }

    pub unsafe fn Equal_Number_Baseline(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = EqualNumberBaselineAssembler::construct(state));
        state.set_initial_debug_information(
            c"Equal_Number_Baseline".p(),
            c"../../src/builtins/builtins-number-gen.cc".p(),
            504,
        );
        assembler.emit_builtin_prolog(builtin::Equal_Number_Baseline);
        assembler.generate_equal_number_baseline_impl();
    }

    pub unsafe fn Equal_SignedSmall_Baseline(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = EqualSignedSmallBaselineAssembler::construct(state));
        state.set_initial_debug_information(
            c"Equal_SignedSmall_Baseline".p(),
            c"../../src/builtins/builtins-number-gen.cc".p(),
            504,
        );
        assembler.emit_builtin_prolog(builtin::Equal_SignedSmall_Baseline);
        assembler.generate_equal_signed_small_baseline_impl();
    }

    pub unsafe fn Equal_String_Baseline(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = EqualStringBaselineAssembler::construct(state));
        state.set_initial_debug_information(
            c"Equal_String_Baseline".p(),
            c"../../src/builtins/builtins-number-gen.cc".p(),
            504,
        );
        assembler.emit_builtin_prolog(builtin::Equal_String_Baseline);
        assembler.generate_equal_string_baseline_impl();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EqualAndTryPatchCodeAssembler {
    pub base: CodeStubAssembler,
}

rt::derives!(EqualAndTryPatchCodeAssembler, base: CodeStubAssembler);

impl EqualAndTryPatchCodeAssembler {
    pub unsafe fn generate_equal_and_try_patch_code_impl(&self) {
        let lhs = self.parameter(
            CompareAndTryPatchCodeDescriptorParameterIndices::Left,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_628_VALUE.p() }),
        );
        let rhs = self.parameter(
            CompareAndTryPatchCodeDescriptorParameterIndices::Right,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_628_VALUE.p() }),
        );
        let current_feedback =
            self.unchecked_parameter::<Int32T>(CompareAndTryPatchCodeDescriptorParameterIndices::CurrentFeedback);
        let feedback_offset =
            self.unchecked_parameter::<UintPtrT>(CompareAndTryPatchCodeDescriptorParameterIndices::FeedbackOffset);
        self.generate_equal_and_try_patch_code(lhs, rhs, current_feedback, feedback_offset);
    }

    #[inline]
    pub unsafe fn destroy(&self) { CodeStubAssembler::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EqualNoneBaselineAssembler {
    pub base: CodeStubAssembler,
}

rt::derives!(EqualNoneBaselineAssembler, base: CodeStubAssembler);

impl EqualNoneBaselineAssembler {
    pub unsafe fn generate_equal_none_baseline_impl(&self) {
        let lhs = self.parameter(
            CompareWithEmbeddedFeedbackOffsetDescriptorParameterIndices::Left,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_2101_VALUE.p() }),
        );
        let rhs = self.parameter(
            CompareWithEmbeddedFeedbackOffsetDescriptorParameterIndices::Right,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_2101_VALUE.p() }),
        );
        let feedback_offset =
            self.unchecked_parameter(CompareWithEmbeddedFeedbackOffsetDescriptorParameterIndices::FeedbackOffset);
        self.tail_call_builtin_with_4_args::<Object, Object, Int32T, UintPtrT>(
            builtin::EqualAndTryPatchCode,
            TNode::from_t_node_context(self.load_context_from_baseline()),
            lhs,
            rhs,
            self.int32_constant(CompareOperationFeedbackType::None as i32),
            feedback_offset,
        );
    }

    #[inline]
    pub unsafe fn destroy(&self) { CodeStubAssembler::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EqualNumberBaselineAssembler {
    pub base: CodeStubAssembler,
}

rt::derives!(EqualNumberBaselineAssembler, base: CodeStubAssembler);

impl EqualNumberBaselineAssembler {
    pub unsafe fn generate_equal_number_baseline_impl(&self) {
        let lhs = self.parameter(
            CompareWithEmbeddedFeedbackOffsetDescriptorParameterIndices::Left,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_939_VALUE.p() }),
        );
        let rhs = self.parameter(
            CompareWithEmbeddedFeedbackOffsetDescriptorParameterIndices::Right,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_939_VALUE.p() }),
        );
        let feedback_offset =
            self.unchecked_parameter(CompareWithEmbeddedFeedbackOffsetDescriptorParameterIndices::FeedbackOffset);
        self.generate_number_equal(lhs, rhs, feedback_offset, builtin::EqualAndTryPatchCode);
    }

    #[inline]
    pub unsafe fn destroy(&self) { CodeStubAssembler::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EqualSignedSmallBaselineAssembler {
    pub base: CodeStubAssembler,
}

rt::derives!(EqualSignedSmallBaselineAssembler, base: CodeStubAssembler);

impl EqualSignedSmallBaselineAssembler {
    pub unsafe fn generate_equal_signed_small_baseline_impl(&self) {
        let lhs = self.parameter(
            CompareWithEmbeddedFeedbackOffsetDescriptorParameterIndices::Left,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1475_VALUE.p() }),
        );
        let rhs = self.parameter(
            CompareWithEmbeddedFeedbackOffsetDescriptorParameterIndices::Right,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1475_VALUE.p() }),
        );
        let feedback_offset =
            self.unchecked_parameter(CompareWithEmbeddedFeedbackOffsetDescriptorParameterIndices::FeedbackOffset);
        self.generate_smi_equal(lhs, rhs, feedback_offset, builtin::EqualAndTryPatchCode);
    }

    #[inline]
    pub unsafe fn destroy(&self) { CodeStubAssembler::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EqualStringBaselineAssembler {
    pub base: CodeStubAssembler,
}

rt::derives!(EqualStringBaselineAssembler, base: CodeStubAssembler);

impl EqualStringBaselineAssembler {
    pub unsafe fn generate_equal_string_baseline_impl(&self) {
        let lhs = self.parameter(
            CompareWithEmbeddedFeedbackOffsetDescriptorParameterIndices::Left,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1918_VALUE.p() }),
        );
        let rhs = self.parameter(
            CompareWithEmbeddedFeedbackOffsetDescriptorParameterIndices::Right,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1918_VALUE.p() }),
        );
        let feedback_offset =
            self.unchecked_parameter(CompareWithEmbeddedFeedbackOffsetDescriptorParameterIndices::FeedbackOffset);
        self.generate_string_equal(lhs, rhs, feedback_offset, builtin::EqualAndTryPatchCode);
    }

    #[inline]
    pub unsafe fn destroy(&self) { CodeStubAssembler::destroy(self); }
}

impl EqualAndTryPatchCodeAssembler {
    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) { CodeStubAssembler::construct(self, state); }

    #[inline]
    pub unsafe fn parameter(
        &self,
        index: CompareAndTryPatchCodeDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Object> {
        CodeAssembler::parameter::<Object>(self, index as i32, loc)
    }

    #[inline]
    pub unsafe fn unchecked_parameter<T: Copy>(
        &self,
        index: CompareAndTryPatchCodeDescriptorParameterIndices,
    ) -> TNode<T> {
        CodeAssembler::unchecked_parameter::<T>(self, index as i32)
    }
}

impl EqualNoneBaselineAssembler {
    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) { CodeStubAssembler::construct(self, state); }

    #[inline]
    pub unsafe fn parameter(
        &self,
        index: CompareWithEmbeddedFeedbackOffsetDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Object> {
        CodeAssembler::parameter::<Object>(self, index as i32, loc)
    }

    #[inline]
    pub unsafe fn unchecked_parameter(
        &self,
        index: CompareWithEmbeddedFeedbackOffsetDescriptorParameterIndices,
    ) -> TNode<UintPtrT> {
        CodeAssembler::unchecked_parameter::<UintPtrT>(self, index as i32)
    }
}

impl EqualNumberBaselineAssembler {
    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) { CodeStubAssembler::construct(self, state); }

    #[inline]
    pub unsafe fn parameter(
        &self,
        index: CompareWithEmbeddedFeedbackOffsetDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Object> {
        CodeAssembler::parameter::<Object>(self, index as i32, loc)
    }

    #[inline]
    pub unsafe fn unchecked_parameter(
        &self,
        index: CompareWithEmbeddedFeedbackOffsetDescriptorParameterIndices,
    ) -> TNode<UintPtrT> {
        CodeAssembler::unchecked_parameter::<UintPtrT>(self, index as i32)
    }
}

impl EqualSignedSmallBaselineAssembler {
    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) { CodeStubAssembler::construct(self, state); }

    #[inline]
    pub unsafe fn parameter(
        &self,
        index: CompareWithEmbeddedFeedbackOffsetDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Object> {
        CodeAssembler::parameter::<Object>(self, index as i32, loc)
    }

    #[inline]
    pub unsafe fn unchecked_parameter(
        &self,
        index: CompareWithEmbeddedFeedbackOffsetDescriptorParameterIndices,
    ) -> TNode<UintPtrT> {
        CodeAssembler::unchecked_parameter::<UintPtrT>(self, index as i32)
    }
}

impl EqualStringBaselineAssembler {
    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) { CodeStubAssembler::construct(self, state); }

    #[inline]
    pub unsafe fn parameter(
        &self,
        index: CompareWithEmbeddedFeedbackOffsetDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Object> {
        CodeAssembler::parameter::<Object>(self, index as i32, loc)
    }

    #[inline]
    pub unsafe fn unchecked_parameter(
        &self,
        index: CompareWithEmbeddedFeedbackOffsetDescriptorParameterIndices,
    ) -> TNode<UintPtrT> {
        CodeAssembler::unchecked_parameter::<UintPtrT>(self, index as i32)
    }
}

impl rt::Destroy for EqualAndTryPatchCodeAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut EqualAndTryPatchCodeAssembler) { EqualAndTryPatchCodeAssembler::destroy(&*this) }
}

impl rt::Destroy for EqualNoneBaselineAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut EqualNoneBaselineAssembler) { EqualNoneBaselineAssembler::destroy(&*this) }
}

impl rt::Destroy for EqualNumberBaselineAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut EqualNumberBaselineAssembler) { EqualNumberBaselineAssembler::destroy(&*this) }
}

impl rt::Destroy for EqualSignedSmallBaselineAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut EqualSignedSmallBaselineAssembler) {
        EqualSignedSmallBaselineAssembler::destroy(&*this)
    }
}

impl rt::Destroy for EqualStringBaselineAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut EqualStringBaselineAssembler) { EqualStringBaselineAssembler::destroy(&*this) }
}

impl Generate {
    pub unsafe fn StrictEqual_Symbol_Baseline(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = StrictEqualSymbolBaselineAssembler::construct(state));
        state.set_initial_debug_information(
            c"StrictEqual_Symbol_Baseline".p(),
            c"../../src/builtins/builtins-number-gen.cc".p(),
            522,
        );
        assembler.emit_builtin_prolog(builtin::StrictEqual_Symbol_Baseline);
        assembler.generate_strict_equal_symbol_baseline_impl();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StrictEqualSymbolBaselineAssembler {
    pub base: CodeStubAssembler,
}

rt::derives!(StrictEqualSymbolBaselineAssembler, base: CodeStubAssembler);

impl StrictEqualSymbolBaselineAssembler {
    pub unsafe fn generate_strict_equal_symbol_baseline_impl(&self) {
        let lhs = self.parameter(
            CompareWithEmbeddedFeedbackOffsetDescriptorParameterIndices::Left,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1493_VALUE.p() }),
        );
        let rhs = self.parameter(
            CompareWithEmbeddedFeedbackOffsetDescriptorParameterIndices::Right,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1493_VALUE.p() }),
        );
        let feedback_offset =
            self.unchecked_parameter(CompareWithEmbeddedFeedbackOffsetDescriptorParameterIndices::FeedbackOffset);
        self.generate_typed_tagged_equal(
            lhs,
            rhs,
            feedback_offset,
            Ptr::to(
                &mut rt::scoped::<function_2<*mut TNode<HeapObject>, TNode<BoolT>>>(rt::function!(
                    move |o: *mut TNode<HeapObject>| -> TNode<BoolT> {
                        let o = *o;
                        self.base_torque_generated_exported_macros_assembler.IsSymbol(o)
                    }
                ))
                .0,
            ),
            builtin::StrictEqualAndTryPatchCode,
            self.int32_constant(CompareOperationFeedbackTypeIndex::Symbol as i32),
        );
    }

    #[inline]
    pub unsafe fn destroy(&self) { CodeStubAssembler::destroy(self); }

    #[inline]
    pub unsafe fn parameter(
        &self,
        index: CompareWithEmbeddedFeedbackOffsetDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Object> {
        CodeAssembler::parameter::<Object>(self, index as i32, loc)
    }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) { CodeStubAssembler::construct(self, state); }

    #[inline]
    pub unsafe fn unchecked_parameter(
        &self,
        index: CompareWithEmbeddedFeedbackOffsetDescriptorParameterIndices,
    ) -> TNode<UintPtrT> {
        CodeAssembler::unchecked_parameter::<UintPtrT>(self, index as i32)
    }
}

impl rt::Destroy for StrictEqualSymbolBaselineAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut StrictEqualSymbolBaselineAssembler) {
        StrictEqualSymbolBaselineAssembler::destroy(&*this)
    }
}

impl Generate {
    pub unsafe fn StrictEqual_Receiver_Baseline(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = StrictEqualReceiverBaselineAssembler::construct(state));
        state.set_initial_debug_information(
            c"StrictEqual_Receiver_Baseline".p(),
            c"../../src/builtins/builtins-number-gen.cc".p(),
            523,
        );
        assembler.emit_builtin_prolog(builtin::StrictEqual_Receiver_Baseline);
        assembler.generate_strict_equal_receiver_baseline_impl();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StrictEqualReceiverBaselineAssembler {
    pub base: CodeStubAssembler,
}

rt::derives!(StrictEqualReceiverBaselineAssembler, base: CodeStubAssembler);

impl StrictEqualReceiverBaselineAssembler {
    pub unsafe fn generate_strict_equal_receiver_baseline_impl(&self) {
        let lhs = self.parameter(
            CompareWithEmbeddedFeedbackOffsetDescriptorParameterIndices::Left,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_583_VALUE.p() }),
        );
        let rhs = self.parameter(
            CompareWithEmbeddedFeedbackOffsetDescriptorParameterIndices::Right,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_583_VALUE.p() }),
        );
        let feedback_offset =
            self.unchecked_parameter(CompareWithEmbeddedFeedbackOffsetDescriptorParameterIndices::FeedbackOffset);
        self.generate_typed_tagged_equal(
            lhs,
            rhs,
            feedback_offset,
            Ptr::to(
                &mut rt::scoped::<function_2<*mut TNode<HeapObject>, TNode<BoolT>>>(rt::function!(
                    move |o: *mut TNode<HeapObject>| -> TNode<BoolT> {
                        let o = *o;
                        self.is_js_receiver(o)
                    }
                ))
                .0,
            ),
            builtin::StrictEqualAndTryPatchCode,
            self.int32_constant(CompareOperationFeedbackTypeIndex::Receiver as i32),
        );
    }

    #[inline]
    pub unsafe fn destroy(&self) { CodeStubAssembler::destroy(self); }

    #[inline]
    pub unsafe fn parameter(
        &self,
        index: CompareWithEmbeddedFeedbackOffsetDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Object> {
        CodeAssembler::parameter::<Object>(self, index as i32, loc)
    }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) { CodeStubAssembler::construct(self, state); }

    #[inline]
    pub unsafe fn unchecked_parameter(
        &self,
        index: CompareWithEmbeddedFeedbackOffsetDescriptorParameterIndices,
    ) -> TNode<UintPtrT> {
        CodeAssembler::unchecked_parameter::<UintPtrT>(self, index as i32)
    }
}

impl rt::Destroy for StrictEqualReceiverBaselineAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut StrictEqualReceiverBaselineAssembler) {
        StrictEqualReceiverBaselineAssembler::destroy(&*this)
    }
}

impl Generate {
    pub unsafe fn StrictEqual_InternalizedString_Baseline(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = StrictEqualInternalizedStringBaselineAssembler::construct(state));
        state.set_initial_debug_information(
            c"StrictEqual_InternalizedString_Baseline".p(),
            c"../../src/builtins/builtins-number-gen.cc".p(),
            524,
        );
        assembler.emit_builtin_prolog(builtin::StrictEqual_InternalizedString_Baseline);
        assembler.generate_strict_equal_internalized_string_baseline_impl();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StrictEqualInternalizedStringBaselineAssembler {
    pub base: CodeStubAssembler,
}

rt::derives!(StrictEqualInternalizedStringBaselineAssembler, base: CodeStubAssembler);

impl StrictEqualInternalizedStringBaselineAssembler {
    pub unsafe fn generate_strict_equal_internalized_string_baseline_impl(&self) {
        let lhs = self.parameter(
            CompareWithEmbeddedFeedbackOffsetDescriptorParameterIndices::Left,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1442_VALUE.p() }),
        );
        let rhs = self.parameter(
            CompareWithEmbeddedFeedbackOffsetDescriptorParameterIndices::Right,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1442_VALUE.p() }),
        );
        let feedback_offset =
            self.unchecked_parameter(CompareWithEmbeddedFeedbackOffsetDescriptorParameterIndices::FeedbackOffset);
        self.generate_typed_tagged_equal(
            lhs,
            rhs,
            feedback_offset,
            Ptr::to(
                &mut rt::scoped::<function_2<*mut TNode<HeapObject>, TNode<BoolT>>>(rt::function!(
                    move |o: *mut TNode<HeapObject>| -> TNode<BoolT> {
                        let o = *o;
                        self.is_internalized_string(o)
                    }
                ))
                .0,
            ),
            builtin::StrictEqualAndTryPatchCode,
            self.int32_constant(CompareOperationFeedbackTypeIndex::InternalizedString as i32),
        );
    }

    #[inline]
    pub unsafe fn destroy(&self) { CodeStubAssembler::destroy(self); }

    #[inline]
    pub unsafe fn parameter(
        &self,
        index: CompareWithEmbeddedFeedbackOffsetDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Object> {
        CodeAssembler::parameter::<Object>(self, index as i32, loc)
    }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) { CodeStubAssembler::construct(self, state); }

    #[inline]
    pub unsafe fn unchecked_parameter(
        &self,
        index: CompareWithEmbeddedFeedbackOffsetDescriptorParameterIndices,
    ) -> TNode<UintPtrT> {
        CodeAssembler::unchecked_parameter::<UintPtrT>(self, index as i32)
    }
}

impl rt::Destroy for StrictEqualInternalizedStringBaselineAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut StrictEqualInternalizedStringBaselineAssembler) {
        StrictEqualInternalizedStringBaselineAssembler::destroy(&*this)
    }
}

impl Generate {
    pub unsafe fn Equal_Receiver_Baseline(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = EqualReceiverBaselineAssembler::construct(state));
        state.set_initial_debug_information(
            c"Equal_Receiver_Baseline".p(),
            c"../../src/builtins/builtins-number-gen.cc".p(),
            525,
        );
        assembler.emit_builtin_prolog(builtin::Equal_Receiver_Baseline);
        assembler.generate_equal_receiver_baseline_impl();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EqualReceiverBaselineAssembler {
    pub base: CodeStubAssembler,
}

rt::derives!(EqualReceiverBaselineAssembler, base: CodeStubAssembler);

impl EqualReceiverBaselineAssembler {
    pub unsafe fn generate_equal_receiver_baseline_impl(&self) {
        let lhs = self.parameter(
            CompareWithEmbeddedFeedbackOffsetDescriptorParameterIndices::Left,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1587_VALUE.p() }),
        );
        let rhs = self.parameter(
            CompareWithEmbeddedFeedbackOffsetDescriptorParameterIndices::Right,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1587_VALUE.p() }),
        );
        let feedback_offset =
            self.unchecked_parameter(CompareWithEmbeddedFeedbackOffsetDescriptorParameterIndices::FeedbackOffset);
        self.generate_typed_tagged_equal(
            lhs,
            rhs,
            feedback_offset,
            Ptr::to(
                &mut rt::scoped::<function_2<*mut TNode<HeapObject>, TNode<BoolT>>>(rt::function!(
                    move |o: *mut TNode<HeapObject>| -> TNode<BoolT> {
                        let o = *o;
                        self.is_js_receiver(o)
                    }
                ))
                .0,
            ),
            builtin::EqualAndTryPatchCode,
            self.int32_constant(CompareOperationFeedbackTypeIndex::Receiver as i32),
        );
    }

    #[inline]
    pub unsafe fn destroy(&self) { CodeStubAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) { CodeStubAssembler::construct(self, state); }

    #[inline]
    pub unsafe fn parameter(
        &self,
        index: CompareWithEmbeddedFeedbackOffsetDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Object> {
        CodeAssembler::parameter::<Object>(self, index as i32, loc)
    }

    #[inline]
    pub unsafe fn unchecked_parameter(
        &self,
        index: CompareWithEmbeddedFeedbackOffsetDescriptorParameterIndices,
    ) -> TNode<UintPtrT> {
        CodeAssembler::unchecked_parameter::<UintPtrT>(self, index as i32)
    }
}

impl rt::Destroy for EqualReceiverBaselineAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut EqualReceiverBaselineAssembler) { EqualReceiverBaselineAssembler::destroy(&*this) }
}

impl Generate {
    pub unsafe fn Equal_InternalizedString_Baseline(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = EqualInternalizedStringBaselineAssembler::construct(state));
        state.set_initial_debug_information(
            c"Equal_InternalizedString_Baseline".p(),
            c"../../src/builtins/builtins-number-gen.cc".p(),
            526,
        );
        assembler.emit_builtin_prolog(builtin::Equal_InternalizedString_Baseline);
        assembler.generate_equal_internalized_string_baseline_impl();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EqualInternalizedStringBaselineAssembler {
    pub base: CodeStubAssembler,
}

rt::derives!(EqualInternalizedStringBaselineAssembler, base: CodeStubAssembler);

impl EqualInternalizedStringBaselineAssembler {
    pub unsafe fn generate_equal_internalized_string_baseline_impl(&self) {
        let lhs = self.parameter(
            CompareWithEmbeddedFeedbackOffsetDescriptorParameterIndices::Left,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1286_VALUE.p() }),
        );
        let rhs = self.parameter(
            CompareWithEmbeddedFeedbackOffsetDescriptorParameterIndices::Right,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1286_VALUE.p() }),
        );
        let feedback_offset =
            self.unchecked_parameter(CompareWithEmbeddedFeedbackOffsetDescriptorParameterIndices::FeedbackOffset);
        self.generate_typed_tagged_equal(
            lhs,
            rhs,
            feedback_offset,
            Ptr::to(
                &mut rt::scoped::<function_2<*mut TNode<HeapObject>, TNode<BoolT>>>(rt::function!(
                    move |o: *mut TNode<HeapObject>| -> TNode<BoolT> {
                        let o = *o;
                        self.is_internalized_string(o)
                    }
                ))
                .0,
            ),
            builtin::EqualAndTryPatchCode,
            self.int32_constant(CompareOperationFeedbackTypeIndex::InternalizedString as i32),
        );
    }

    #[inline]
    pub unsafe fn destroy(&self) { CodeStubAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) { CodeStubAssembler::construct(self, state); }

    #[inline]
    pub unsafe fn parameter(
        &self,
        index: CompareWithEmbeddedFeedbackOffsetDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Object> {
        CodeAssembler::parameter::<Object>(self, index as i32, loc)
    }

    #[inline]
    pub unsafe fn unchecked_parameter(
        &self,
        index: CompareWithEmbeddedFeedbackOffsetDescriptorParameterIndices,
    ) -> TNode<UintPtrT> {
        CodeAssembler::unchecked_parameter::<UintPtrT>(self, index as i32)
    }
}

impl rt::Destroy for EqualInternalizedStringBaselineAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut EqualInternalizedStringBaselineAssembler) {
        EqualInternalizedStringBaselineAssembler::destroy(&*this)
    }
}

impl Generate {
    pub unsafe fn StrictEqual_Any_Baseline(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = StrictEqualAnyBaselineAssembler::construct(state));
        state.set_initial_debug_information(
            c"StrictEqual_Any_Baseline".p(),
            c"../../src/builtins/builtins-number-gen.cc".p(),
            529,
        );
        assembler.emit_builtin_prolog(builtin::StrictEqual_Any_Baseline);
        assembler.generate_strict_equal_any_baseline_impl();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StrictEqualAnyBaselineAssembler {
    pub base: CodeStubAssembler,
}

rt::derives!(StrictEqualAnyBaselineAssembler, base: CodeStubAssembler);

impl StrictEqualAnyBaselineAssembler {
    pub unsafe fn generate_strict_equal_any_baseline_impl(&self) {
        let lhs = self.parameter(
            CompareWithEmbeddedFeedbackOffsetDescriptorParameterIndices::Left,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1727_VALUE.p() }),
        );
        let rhs = self.parameter(
            CompareWithEmbeddedFeedbackOffsetDescriptorParameterIndices::Right,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_543_VALUE.p() }),
        );
        let result = self.strict_equal(lhs, rhs, Ptr::null());
        self.return_(TNode::from_t_node_boolean(result));
    }

    #[inline]
    pub unsafe fn destroy(&self) { CodeStubAssembler::destroy(self); }

    #[inline]
    pub unsafe fn parameter(
        &self,
        index: CompareWithEmbeddedFeedbackOffsetDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Object> {
        CodeAssembler::parameter::<Object>(self, index as i32, loc)
    }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) { CodeStubAssembler::construct(self, state); }
}

impl rt::Destroy for StrictEqualAnyBaselineAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut StrictEqualAnyBaselineAssembler) { StrictEqualAnyBaselineAssembler::destroy(&*this) }
}

impl Generate {
    pub unsafe fn Equal_Any_Baseline(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = EqualAnyBaselineAssembler::construct(state));
        state.set_initial_debug_information(
            c"Equal_Any_Baseline".p(),
            c"../../src/builtins/builtins-number-gen.cc".p(),
            537,
        );
        assembler.emit_builtin_prolog(builtin::Equal_Any_Baseline);
        assembler.generate_equal_any_baseline_impl();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EqualAnyBaselineAssembler {
    pub base: CodeStubAssembler,
}

rt::derives!(EqualAnyBaselineAssembler, base: CodeStubAssembler);

impl EqualAnyBaselineAssembler {
    pub unsafe fn generate_equal_any_baseline_impl(&self) {
        let lhs = self.parameter(
            CompareWithEmbeddedFeedbackOffsetDescriptorParameterIndices::Left,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_28_VALUE.p() }),
        );
        let rhs = self.parameter(
            CompareWithEmbeddedFeedbackOffsetDescriptorParameterIndices::Right,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1799_VALUE.p() }),
        );
        rt::object!(
            TypedCodeAssemblerVariable<Object>,
            var_exception = TypedCodeAssemblerVariable::<Object>::construct::<
                { PHI_MACHINE_REPRESENTATION_OF_OBJECT as u8 },
            >(self.base_code_assembler.p())
        );
        rt::object!(
            if_exception =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::Deferred)
        );
        let result: TNode<Boolean> = {
            rt::object!(
                handler = ScopedExceptionHandler::construct_code_assembler_label(
                    self.base_code_assembler.p(),
                    if_exception,
                    var_exception
                )
            );
            self.equal_fn(
                lhs,
                rhs,
                Ptr::to(
                    &mut rt::scoped::<function_3<TNode<Context>>>(rt::function!(
                        move || self.load_context_from_baseline()
                    ))
                    .0,
                ),
                Ptr::null(),
            )
        };
        self.return_(TNode::from_t_node_boolean(result));
        self.bind(if_exception);
        self.call_runtime_with_arg::<Object>(
            FunctionId::ReThrow,
            TNode::from_t_node_context(self.load_context_from_baseline()),
            var_exception.value(),
        );
        self.unreachable();
    }

    #[inline]
    pub unsafe fn destroy(&self) { CodeStubAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) { CodeStubAssembler::construct(self, state); }

    #[inline]
    pub unsafe fn parameter(
        &self,
        index: CompareWithEmbeddedFeedbackOffsetDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Object> {
        CodeAssembler::parameter::<Object>(self, index as i32, loc)
    }
}

impl rt::Destroy for EqualAnyBaselineAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut EqualAnyBaselineAssembler) { EqualAnyBaselineAssembler::destroy(&*this) }
}

impl Generate {
    pub unsafe fn LessThanAndTryPatchCode(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = LessThanAndTryPatchCodeAssembler::construct(state));
        state.set_initial_debug_information(
            c"LessThanAndTryPatchCode".p(),
            c"../../src/builtins/builtins-number-gen.cc".p(),
            606,
        );
        assembler.emit_builtin_prolog(builtin::LessThanAndTryPatchCode);
        assembler.generate_less_than_and_try_patch_code_impl();
    }

    pub unsafe fn LessThan_None_Baseline(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = LessThanNoneBaselineAssembler::construct(state));
        state.set_initial_debug_information(
            c"LessThan_None_Baseline".p(),
            c"../../src/builtins/builtins-number-gen.cc".p(),
            606,
        );
        assembler.emit_builtin_prolog(builtin::LessThan_None_Baseline);
        assembler.generate_less_than_none_baseline_impl();
    }

    pub unsafe fn LessThan_Number_Baseline(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = LessThanNumberBaselineAssembler::construct(state));
        state.set_initial_debug_information(
            c"LessThan_Number_Baseline".p(),
            c"../../src/builtins/builtins-number-gen.cc".p(),
            606,
        );
        assembler.emit_builtin_prolog(builtin::LessThan_Number_Baseline);
        assembler.generate_less_than_number_baseline_impl();
    }

    pub unsafe fn LessThan_SignedSmall_Baseline(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = LessThanSignedSmallBaselineAssembler::construct(state));
        state.set_initial_debug_information(
            c"LessThan_SignedSmall_Baseline".p(),
            c"../../src/builtins/builtins-number-gen.cc".p(),
            606,
        );
        assembler.emit_builtin_prolog(builtin::LessThan_SignedSmall_Baseline);
        assembler.generate_less_than_signed_small_baseline_impl();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LessThanAndTryPatchCodeAssembler {
    pub base: CodeStubAssembler,
}

rt::derives!(LessThanAndTryPatchCodeAssembler, base: CodeStubAssembler);

impl LessThanAndTryPatchCodeAssembler {
    pub unsafe fn generate_less_than_and_try_patch_code_impl(&self) {
        let lhs = self.parameter(
            CompareAndTryPatchCodeDescriptorParameterIndices::Left,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_2023_VALUE.p() }),
        );
        let rhs = self.parameter(
            CompareAndTryPatchCodeDescriptorParameterIndices::Right,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_2023_VALUE.p() }),
        );
        let current_feedback =
            self.unchecked_parameter::<Int32T>(CompareAndTryPatchCodeDescriptorParameterIndices::CurrentFeedback);
        let feedback_offset =
            self.unchecked_parameter::<UintPtrT>(CompareAndTryPatchCodeDescriptorParameterIndices::FeedbackOffset);
        self.generate_less_than_and_try_patch_code(lhs, rhs, current_feedback, feedback_offset);
    }

    #[inline]
    pub unsafe fn destroy(&self) { CodeStubAssembler::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LessThanNoneBaselineAssembler {
    pub base: CodeStubAssembler,
}

rt::derives!(LessThanNoneBaselineAssembler, base: CodeStubAssembler);

impl LessThanNoneBaselineAssembler {
    pub unsafe fn generate_less_than_none_baseline_impl(&self) {
        let lhs = self.parameter(
            CompareWithEmbeddedFeedbackOffsetDescriptorParameterIndices::Left,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1653_VALUE.p() }),
        );
        let rhs = self.parameter(
            CompareWithEmbeddedFeedbackOffsetDescriptorParameterIndices::Right,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1653_VALUE.p() }),
        );
        let feedback_offset =
            self.unchecked_parameter(CompareWithEmbeddedFeedbackOffsetDescriptorParameterIndices::FeedbackOffset);
        self.tail_call_builtin_with_4_args::<Object, Object, Int32T, IntPtrT>(
            builtin::LessThanAndTryPatchCode,
            TNode::from_t_node_context(self.load_context_from_baseline()),
            lhs,
            rhs,
            self.int32_constant(CompareOperationFeedbackTypeIndex::None as i32),
            feedback_offset,
        );
    }

    #[inline]
    pub unsafe fn destroy(&self) { CodeStubAssembler::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LessThanNumberBaselineAssembler {
    pub base: CodeStubAssembler,
}

rt::derives!(LessThanNumberBaselineAssembler, base: CodeStubAssembler);

impl LessThanNumberBaselineAssembler {
    pub unsafe fn generate_less_than_number_baseline_impl(&self) {
        let lhs = self.parameter(
            CompareWithEmbeddedFeedbackOffsetDescriptorParameterIndices::Left,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1288_VALUE.p() }),
        );
        let rhs = self.parameter(
            CompareWithEmbeddedFeedbackOffsetDescriptorParameterIndices::Right,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1288_VALUE.p() }),
        );
        let feedback_offset =
            self.unchecked_parameter(CompareWithEmbeddedFeedbackOffsetDescriptorParameterIndices::FeedbackOffset);
        self.generate_number_relational_compare(
            Operation::LessThan,
            lhs,
            rhs,
            feedback_offset,
            builtin::LessThanAndTryPatchCode,
        );
    }

    #[inline]
    pub unsafe fn destroy(&self) { CodeStubAssembler::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LessThanSignedSmallBaselineAssembler {
    pub base: CodeStubAssembler,
}

rt::derives!(LessThanSignedSmallBaselineAssembler, base: CodeStubAssembler);

impl LessThanSignedSmallBaselineAssembler {
    pub unsafe fn generate_less_than_signed_small_baseline_impl(&self) {
        let lhs = self.parameter(
            CompareWithEmbeddedFeedbackOffsetDescriptorParameterIndices::Left,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_168_VALUE.p() }),
        );
        let rhs = self.parameter(
            CompareWithEmbeddedFeedbackOffsetDescriptorParameterIndices::Right,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_168_VALUE.p() }),
        );
        let feedback_offset =
            self.unchecked_parameter(CompareWithEmbeddedFeedbackOffsetDescriptorParameterIndices::FeedbackOffset);
        self.generate_smi_relational_compare(
            Operation::LessThan,
            lhs,
            rhs,
            feedback_offset,
            builtin::LessThanAndTryPatchCode,
        );
    }

    #[inline]
    pub unsafe fn destroy(&self) { CodeStubAssembler::destroy(self); }
}

impl LessThanAndTryPatchCodeAssembler {
    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) { CodeStubAssembler::construct(self, state); }

    #[inline]
    pub unsafe fn parameter(
        &self,
        index: CompareAndTryPatchCodeDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Object> {
        CodeAssembler::parameter::<Object>(self, index as i32, loc)
    }

    #[inline]
    pub unsafe fn unchecked_parameter<T: Copy>(
        &self,
        index: CompareAndTryPatchCodeDescriptorParameterIndices,
    ) -> TNode<T> {
        CodeAssembler::unchecked_parameter::<T>(self, index as i32)
    }
}

impl LessThanNoneBaselineAssembler {
    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) { CodeStubAssembler::construct(self, state); }

    #[inline]
    pub unsafe fn parameter(
        &self,
        index: CompareWithEmbeddedFeedbackOffsetDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Object> {
        CodeAssembler::parameter::<Object>(self, index as i32, loc)
    }

    #[inline]
    pub unsafe fn unchecked_parameter(
        &self,
        index: CompareWithEmbeddedFeedbackOffsetDescriptorParameterIndices,
    ) -> TNode<IntPtrT> {
        CodeAssembler::unchecked_parameter::<IntPtrT>(self, index as i32)
    }
}

impl LessThanNumberBaselineAssembler {
    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) { CodeStubAssembler::construct(self, state); }

    #[inline]
    pub unsafe fn parameter(
        &self,
        index: CompareWithEmbeddedFeedbackOffsetDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Object> {
        CodeAssembler::parameter::<Object>(self, index as i32, loc)
    }

    #[inline]
    pub unsafe fn unchecked_parameter(
        &self,
        index: CompareWithEmbeddedFeedbackOffsetDescriptorParameterIndices,
    ) -> TNode<UintPtrT> {
        CodeAssembler::unchecked_parameter::<UintPtrT>(self, index as i32)
    }
}

impl LessThanSignedSmallBaselineAssembler {
    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) { CodeStubAssembler::construct(self, state); }

    #[inline]
    pub unsafe fn parameter(
        &self,
        index: CompareWithEmbeddedFeedbackOffsetDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Object> {
        CodeAssembler::parameter::<Object>(self, index as i32, loc)
    }

    #[inline]
    pub unsafe fn unchecked_parameter(
        &self,
        index: CompareWithEmbeddedFeedbackOffsetDescriptorParameterIndices,
    ) -> TNode<UintPtrT> {
        CodeAssembler::unchecked_parameter::<UintPtrT>(self, index as i32)
    }
}

impl rt::Destroy for LessThanAndTryPatchCodeAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut LessThanAndTryPatchCodeAssembler) { LessThanAndTryPatchCodeAssembler::destroy(&*this) }
}

impl rt::Destroy for LessThanNoneBaselineAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut LessThanNoneBaselineAssembler) { LessThanNoneBaselineAssembler::destroy(&*this) }
}

impl rt::Destroy for LessThanNumberBaselineAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut LessThanNumberBaselineAssembler) { LessThanNumberBaselineAssembler::destroy(&*this) }
}

impl rt::Destroy for LessThanSignedSmallBaselineAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut LessThanSignedSmallBaselineAssembler) {
        LessThanSignedSmallBaselineAssembler::destroy(&*this)
    }
}

impl Generate {
    pub unsafe fn LessThanOrEqualAndTryPatchCode(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = LessThanOrEqualAndTryPatchCodeAssembler::construct(state));
        state.set_initial_debug_information(
            c"LessThanOrEqualAndTryPatchCode".p(),
            c"../../src/builtins/builtins-number-gen.cc".p(),
            607,
        );
        assembler.emit_builtin_prolog(builtin::LessThanOrEqualAndTryPatchCode);
        assembler.generate_less_than_or_equal_and_try_patch_code_impl();
    }

    pub unsafe fn LessThanOrEqual_None_Baseline(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = LessThanOrEqualNoneBaselineAssembler::construct(state));
        state.set_initial_debug_information(
            c"LessThanOrEqual_None_Baseline".p(),
            c"../../src/builtins/builtins-number-gen.cc".p(),
            607,
        );
        assembler.emit_builtin_prolog(builtin::LessThanOrEqual_None_Baseline);
        assembler.generate_less_than_or_equal_none_baseline_impl();
    }

    pub unsafe fn LessThanOrEqual_Number_Baseline(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = LessThanOrEqualNumberBaselineAssembler::construct(state));
        state.set_initial_debug_information(
            c"LessThanOrEqual_Number_Baseline".p(),
            c"../../src/builtins/builtins-number-gen.cc".p(),
            607,
        );
        assembler.emit_builtin_prolog(builtin::LessThanOrEqual_Number_Baseline);
        assembler.generate_less_than_or_equal_number_baseline_impl();
    }

    pub unsafe fn LessThanOrEqual_SignedSmall_Baseline(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = LessThanOrEqualSignedSmallBaselineAssembler::construct(state));
        state.set_initial_debug_information(
            c"LessThanOrEqual_SignedSmall_Baseline".p(),
            c"../../src/builtins/builtins-number-gen.cc".p(),
            607,
        );
        assembler.emit_builtin_prolog(builtin::LessThanOrEqual_SignedSmall_Baseline);
        assembler.generate_less_than_or_equal_signed_small_baseline_impl();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LessThanOrEqualAndTryPatchCodeAssembler {
    pub base: CodeStubAssembler,
}

rt::derives!(LessThanOrEqualAndTryPatchCodeAssembler, base: CodeStubAssembler);

impl LessThanOrEqualAndTryPatchCodeAssembler {
    pub unsafe fn generate_less_than_or_equal_and_try_patch_code_impl(&self) {
        let lhs = self.parameter(
            CompareAndTryPatchCodeDescriptorParameterIndices::Left,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1797_VALUE.p() }),
        );
        let rhs = self.parameter(
            CompareAndTryPatchCodeDescriptorParameterIndices::Right,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1797_VALUE.p() }),
        );
        let current_feedback =
            self.unchecked_parameter::<Int32T>(CompareAndTryPatchCodeDescriptorParameterIndices::CurrentFeedback);
        let feedback_offset =
            self.unchecked_parameter::<UintPtrT>(CompareAndTryPatchCodeDescriptorParameterIndices::FeedbackOffset);
        self.generate_less_than_or_equal_and_try_patch_code(lhs, rhs, current_feedback, feedback_offset);
    }

    #[inline]
    pub unsafe fn destroy(&self) { CodeStubAssembler::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LessThanOrEqualNoneBaselineAssembler {
    pub base: CodeStubAssembler,
}

rt::derives!(LessThanOrEqualNoneBaselineAssembler, base: CodeStubAssembler);

impl LessThanOrEqualNoneBaselineAssembler {
    pub unsafe fn generate_less_than_or_equal_none_baseline_impl(&self) {
        let lhs = self.parameter(
            CompareWithEmbeddedFeedbackOffsetDescriptorParameterIndices::Left,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_567_VALUE.p() }),
        );
        let rhs = self.parameter(
            CompareWithEmbeddedFeedbackOffsetDescriptorParameterIndices::Right,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_567_VALUE.p() }),
        );
        let feedback_offset =
            self.unchecked_parameter(CompareWithEmbeddedFeedbackOffsetDescriptorParameterIndices::FeedbackOffset);
        self.tail_call_builtin_with_4_args::<Object, Object, Int32T, IntPtrT>(
            builtin::LessThanOrEqualAndTryPatchCode,
            TNode::from_t_node_context(self.load_context_from_baseline()),
            lhs,
            rhs,
            self.int32_constant(CompareOperationFeedbackTypeIndex::None as i32),
            feedback_offset,
        );
    }

    #[inline]
    pub unsafe fn destroy(&self) { CodeStubAssembler::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LessThanOrEqualNumberBaselineAssembler {
    pub base: CodeStubAssembler,
}

rt::derives!(LessThanOrEqualNumberBaselineAssembler, base: CodeStubAssembler);

impl LessThanOrEqualNumberBaselineAssembler {
    pub unsafe fn generate_less_than_or_equal_number_baseline_impl(&self) {
        let lhs = self.parameter(
            CompareWithEmbeddedFeedbackOffsetDescriptorParameterIndices::Left,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_338_VALUE.p() }),
        );
        let rhs = self.parameter(
            CompareWithEmbeddedFeedbackOffsetDescriptorParameterIndices::Right,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_338_VALUE.p() }),
        );
        let feedback_offset =
            self.unchecked_parameter(CompareWithEmbeddedFeedbackOffsetDescriptorParameterIndices::FeedbackOffset);
        self.generate_number_relational_compare(
            Operation::LessThanOrEqual,
            lhs,
            rhs,
            feedback_offset,
            builtin::LessThanOrEqualAndTryPatchCode,
        );
    }

    #[inline]
    pub unsafe fn destroy(&self) { CodeStubAssembler::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LessThanOrEqualSignedSmallBaselineAssembler {
    pub base: CodeStubAssembler,
}

rt::derives!(LessThanOrEqualSignedSmallBaselineAssembler, base: CodeStubAssembler);

impl LessThanOrEqualSignedSmallBaselineAssembler {
    pub unsafe fn generate_less_than_or_equal_signed_small_baseline_impl(&self) {
        let lhs = self.parameter(
            CompareWithEmbeddedFeedbackOffsetDescriptorParameterIndices::Left,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_2013_VALUE.p() }),
        );
        let rhs = self.parameter(
            CompareWithEmbeddedFeedbackOffsetDescriptorParameterIndices::Right,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_2013_VALUE.p() }),
        );
        let feedback_offset =
            self.unchecked_parameter(CompareWithEmbeddedFeedbackOffsetDescriptorParameterIndices::FeedbackOffset);
        self.generate_smi_relational_compare(
            Operation::LessThanOrEqual,
            lhs,
            rhs,
            feedback_offset,
            builtin::LessThanOrEqualAndTryPatchCode,
        );
    }

    #[inline]
    pub unsafe fn destroy(&self) { CodeStubAssembler::destroy(self); }
}

impl LessThanOrEqualAndTryPatchCodeAssembler {
    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) { CodeStubAssembler::construct(self, state); }

    #[inline]
    pub unsafe fn parameter(
        &self,
        index: CompareAndTryPatchCodeDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Object> {
        CodeAssembler::parameter::<Object>(self, index as i32, loc)
    }

    #[inline]
    pub unsafe fn unchecked_parameter<T: Copy>(
        &self,
        index: CompareAndTryPatchCodeDescriptorParameterIndices,
    ) -> TNode<T> {
        CodeAssembler::unchecked_parameter::<T>(self, index as i32)
    }
}

impl LessThanOrEqualNoneBaselineAssembler {
    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) { CodeStubAssembler::construct(self, state); }

    #[inline]
    pub unsafe fn parameter(
        &self,
        index: CompareWithEmbeddedFeedbackOffsetDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Object> {
        CodeAssembler::parameter::<Object>(self, index as i32, loc)
    }

    #[inline]
    pub unsafe fn unchecked_parameter(
        &self,
        index: CompareWithEmbeddedFeedbackOffsetDescriptorParameterIndices,
    ) -> TNode<IntPtrT> {
        CodeAssembler::unchecked_parameter::<IntPtrT>(self, index as i32)
    }
}

impl LessThanOrEqualNumberBaselineAssembler {
    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) { CodeStubAssembler::construct(self, state); }

    #[inline]
    pub unsafe fn parameter(
        &self,
        index: CompareWithEmbeddedFeedbackOffsetDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Object> {
        CodeAssembler::parameter::<Object>(self, index as i32, loc)
    }

    #[inline]
    pub unsafe fn unchecked_parameter(
        &self,
        index: CompareWithEmbeddedFeedbackOffsetDescriptorParameterIndices,
    ) -> TNode<UintPtrT> {
        CodeAssembler::unchecked_parameter::<UintPtrT>(self, index as i32)
    }
}

impl LessThanOrEqualSignedSmallBaselineAssembler {
    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) { CodeStubAssembler::construct(self, state); }

    #[inline]
    pub unsafe fn parameter(
        &self,
        index: CompareWithEmbeddedFeedbackOffsetDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Object> {
        CodeAssembler::parameter::<Object>(self, index as i32, loc)
    }

    #[inline]
    pub unsafe fn unchecked_parameter(
        &self,
        index: CompareWithEmbeddedFeedbackOffsetDescriptorParameterIndices,
    ) -> TNode<UintPtrT> {
        CodeAssembler::unchecked_parameter::<UintPtrT>(self, index as i32)
    }
}

impl rt::Destroy for LessThanOrEqualAndTryPatchCodeAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut LessThanOrEqualAndTryPatchCodeAssembler) {
        LessThanOrEqualAndTryPatchCodeAssembler::destroy(&*this)
    }
}

impl rt::Destroy for LessThanOrEqualNoneBaselineAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut LessThanOrEqualNoneBaselineAssembler) {
        LessThanOrEqualNoneBaselineAssembler::destroy(&*this)
    }
}

impl rt::Destroy for LessThanOrEqualNumberBaselineAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut LessThanOrEqualNumberBaselineAssembler) {
        LessThanOrEqualNumberBaselineAssembler::destroy(&*this)
    }
}

impl rt::Destroy for LessThanOrEqualSignedSmallBaselineAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut LessThanOrEqualSignedSmallBaselineAssembler) {
        LessThanOrEqualSignedSmallBaselineAssembler::destroy(&*this)
    }
}

impl Generate {
    pub unsafe fn GreaterThanAndTryPatchCode(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = GreaterThanAndTryPatchCodeAssembler::construct(state));
        state.set_initial_debug_information(
            c"GreaterThanAndTryPatchCode".p(),
            c"../../src/builtins/builtins-number-gen.cc".p(),
            608,
        );
        assembler.emit_builtin_prolog(builtin::GreaterThanAndTryPatchCode);
        assembler.generate_greater_than_and_try_patch_code_impl();
    }

    pub unsafe fn GreaterThan_None_Baseline(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = GreaterThanNoneBaselineAssembler::construct(state));
        state.set_initial_debug_information(
            c"GreaterThan_None_Baseline".p(),
            c"../../src/builtins/builtins-number-gen.cc".p(),
            608,
        );
        assembler.emit_builtin_prolog(builtin::GreaterThan_None_Baseline);
        assembler.generate_greater_than_none_baseline_impl();
    }

    pub unsafe fn GreaterThan_Number_Baseline(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = GreaterThanNumberBaselineAssembler::construct(state));
        state.set_initial_debug_information(
            c"GreaterThan_Number_Baseline".p(),
            c"../../src/builtins/builtins-number-gen.cc".p(),
            608,
        );
        assembler.emit_builtin_prolog(builtin::GreaterThan_Number_Baseline);
        assembler.generate_greater_than_number_baseline_impl();
    }

    pub unsafe fn GreaterThan_SignedSmall_Baseline(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = GreaterThanSignedSmallBaselineAssembler::construct(state));
        state.set_initial_debug_information(
            c"GreaterThan_SignedSmall_Baseline".p(),
            c"../../src/builtins/builtins-number-gen.cc".p(),
            608,
        );
        assembler.emit_builtin_prolog(builtin::GreaterThan_SignedSmall_Baseline);
        assembler.generate_greater_than_signed_small_baseline_impl();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GreaterThanAndTryPatchCodeAssembler {
    pub base: CodeStubAssembler,
}

rt::derives!(GreaterThanAndTryPatchCodeAssembler, base: CodeStubAssembler);

impl GreaterThanAndTryPatchCodeAssembler {
    pub unsafe fn generate_greater_than_and_try_patch_code_impl(&self) {
        let lhs = self.parameter(
            CompareAndTryPatchCodeDescriptorParameterIndices::Left,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1613_VALUE.p() }),
        );
        let rhs = self.parameter(
            CompareAndTryPatchCodeDescriptorParameterIndices::Right,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1613_VALUE.p() }),
        );
        let current_feedback =
            self.unchecked_parameter::<Int32T>(CompareAndTryPatchCodeDescriptorParameterIndices::CurrentFeedback);
        let feedback_offset =
            self.unchecked_parameter::<UintPtrT>(CompareAndTryPatchCodeDescriptorParameterIndices::FeedbackOffset);
        self.generate_greater_than_and_try_patch_code(lhs, rhs, current_feedback, feedback_offset);
    }

    #[inline]
    pub unsafe fn destroy(&self) { CodeStubAssembler::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GreaterThanNoneBaselineAssembler {
    pub base: CodeStubAssembler,
}

rt::derives!(GreaterThanNoneBaselineAssembler, base: CodeStubAssembler);

impl GreaterThanNoneBaselineAssembler {
    pub unsafe fn generate_greater_than_none_baseline_impl(&self) {
        let lhs = self.parameter(
            CompareWithEmbeddedFeedbackOffsetDescriptorParameterIndices::Left,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_255_VALUE.p() }),
        );
        let rhs = self.parameter(
            CompareWithEmbeddedFeedbackOffsetDescriptorParameterIndices::Right,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_255_VALUE.p() }),
        );
        let feedback_offset =
            self.unchecked_parameter(CompareWithEmbeddedFeedbackOffsetDescriptorParameterIndices::FeedbackOffset);
        self.tail_call_builtin_with_4_args::<Object, Object, Int32T, IntPtrT>(
            builtin::GreaterThanAndTryPatchCode,
            TNode::from_t_node_context(self.load_context_from_baseline()),
            lhs,
            rhs,
            self.int32_constant(CompareOperationFeedbackTypeIndex::None as i32),
            feedback_offset,
        );
    }

    #[inline]
    pub unsafe fn destroy(&self) { CodeStubAssembler::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GreaterThanNumberBaselineAssembler {
    pub base: CodeStubAssembler,
}

rt::derives!(GreaterThanNumberBaselineAssembler, base: CodeStubAssembler);

impl GreaterThanNumberBaselineAssembler {
    pub unsafe fn generate_greater_than_number_baseline_impl(&self) {
        let lhs = self.parameter(
            CompareWithEmbeddedFeedbackOffsetDescriptorParameterIndices::Left,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1926_VALUE.p() }),
        );
        let rhs = self.parameter(
            CompareWithEmbeddedFeedbackOffsetDescriptorParameterIndices::Right,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1926_VALUE.p() }),
        );
        let feedback_offset =
            self.unchecked_parameter(CompareWithEmbeddedFeedbackOffsetDescriptorParameterIndices::FeedbackOffset);
        self.generate_number_relational_compare(
            Operation::GreaterThan,
            lhs,
            rhs,
            feedback_offset,
            builtin::GreaterThanAndTryPatchCode,
        );
    }

    #[inline]
    pub unsafe fn destroy(&self) { CodeStubAssembler::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GreaterThanSignedSmallBaselineAssembler {
    pub base: CodeStubAssembler,
}

rt::derives!(GreaterThanSignedSmallBaselineAssembler, base: CodeStubAssembler);

impl GreaterThanSignedSmallBaselineAssembler {
    pub unsafe fn generate_greater_than_signed_small_baseline_impl(&self) {
        let lhs = self.parameter(
            CompareWithEmbeddedFeedbackOffsetDescriptorParameterIndices::Left,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1320_VALUE.p() }),
        );
        let rhs = self.parameter(
            CompareWithEmbeddedFeedbackOffsetDescriptorParameterIndices::Right,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1320_VALUE.p() }),
        );
        let feedback_offset =
            self.unchecked_parameter(CompareWithEmbeddedFeedbackOffsetDescriptorParameterIndices::FeedbackOffset);
        self.generate_smi_relational_compare(
            Operation::GreaterThan,
            lhs,
            rhs,
            feedback_offset,
            builtin::GreaterThanAndTryPatchCode,
        );
    }

    #[inline]
    pub unsafe fn destroy(&self) { CodeStubAssembler::destroy(self); }
}

impl GreaterThanAndTryPatchCodeAssembler {
    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) { CodeStubAssembler::construct(self, state); }

    #[inline]
    pub unsafe fn parameter(
        &self,
        index: CompareAndTryPatchCodeDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Object> {
        CodeAssembler::parameter::<Object>(self, index as i32, loc)
    }

    #[inline]
    pub unsafe fn unchecked_parameter<T: Copy>(
        &self,
        index: CompareAndTryPatchCodeDescriptorParameterIndices,
    ) -> TNode<T> {
        CodeAssembler::unchecked_parameter::<T>(self, index as i32)
    }
}

impl GreaterThanNoneBaselineAssembler {
    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) { CodeStubAssembler::construct(self, state); }

    #[inline]
    pub unsafe fn parameter(
        &self,
        index: CompareWithEmbeddedFeedbackOffsetDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Object> {
        CodeAssembler::parameter::<Object>(self, index as i32, loc)
    }

    #[inline]
    pub unsafe fn unchecked_parameter(
        &self,
        index: CompareWithEmbeddedFeedbackOffsetDescriptorParameterIndices,
    ) -> TNode<IntPtrT> {
        CodeAssembler::unchecked_parameter::<IntPtrT>(self, index as i32)
    }
}

impl GreaterThanNumberBaselineAssembler {
    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) { CodeStubAssembler::construct(self, state); }

    #[inline]
    pub unsafe fn parameter(
        &self,
        index: CompareWithEmbeddedFeedbackOffsetDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Object> {
        CodeAssembler::parameter::<Object>(self, index as i32, loc)
    }

    #[inline]
    pub unsafe fn unchecked_parameter(
        &self,
        index: CompareWithEmbeddedFeedbackOffsetDescriptorParameterIndices,
    ) -> TNode<UintPtrT> {
        CodeAssembler::unchecked_parameter::<UintPtrT>(self, index as i32)
    }
}

impl GreaterThanSignedSmallBaselineAssembler {
    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) { CodeStubAssembler::construct(self, state); }

    #[inline]
    pub unsafe fn parameter(
        &self,
        index: CompareWithEmbeddedFeedbackOffsetDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Object> {
        CodeAssembler::parameter::<Object>(self, index as i32, loc)
    }

    #[inline]
    pub unsafe fn unchecked_parameter(
        &self,
        index: CompareWithEmbeddedFeedbackOffsetDescriptorParameterIndices,
    ) -> TNode<UintPtrT> {
        CodeAssembler::unchecked_parameter::<UintPtrT>(self, index as i32)
    }
}

impl rt::Destroy for GreaterThanAndTryPatchCodeAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut GreaterThanAndTryPatchCodeAssembler) {
        GreaterThanAndTryPatchCodeAssembler::destroy(&*this)
    }
}

impl rt::Destroy for GreaterThanNoneBaselineAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut GreaterThanNoneBaselineAssembler) { GreaterThanNoneBaselineAssembler::destroy(&*this) }
}

impl rt::Destroy for GreaterThanNumberBaselineAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut GreaterThanNumberBaselineAssembler) {
        GreaterThanNumberBaselineAssembler::destroy(&*this)
    }
}

impl rt::Destroy for GreaterThanSignedSmallBaselineAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut GreaterThanSignedSmallBaselineAssembler) {
        GreaterThanSignedSmallBaselineAssembler::destroy(&*this)
    }
}

impl Generate {
    pub unsafe fn GreaterThanOrEqualAndTryPatchCode(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = GreaterThanOrEqualAndTryPatchCodeAssembler::construct(state));
        state.set_initial_debug_information(
            c"GreaterThanOrEqualAndTryPatchCode".p(),
            c"../../src/builtins/builtins-number-gen.cc".p(),
            609,
        );
        assembler.emit_builtin_prolog(builtin::GreaterThanOrEqualAndTryPatchCode);
        assembler.generate_greater_than_or_equal_and_try_patch_code_impl();
    }

    pub unsafe fn GreaterThanOrEqual_None_Baseline(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = GreaterThanOrEqualNoneBaselineAssembler::construct(state));
        state.set_initial_debug_information(
            c"GreaterThanOrEqual_None_Baseline".p(),
            c"../../src/builtins/builtins-number-gen.cc".p(),
            609,
        );
        assembler.emit_builtin_prolog(builtin::GreaterThanOrEqual_None_Baseline);
        assembler.generate_greater_than_or_equal_none_baseline_impl();
    }

    pub unsafe fn GreaterThanOrEqual_Number_Baseline(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = GreaterThanOrEqualNumberBaselineAssembler::construct(state));
        state.set_initial_debug_information(
            c"GreaterThanOrEqual_Number_Baseline".p(),
            c"../../src/builtins/builtins-number-gen.cc".p(),
            609,
        );
        assembler.emit_builtin_prolog(builtin::GreaterThanOrEqual_Number_Baseline);
        assembler.generate_greater_than_or_equal_number_baseline_impl();
    }

    pub unsafe fn GreaterThanOrEqual_SignedSmall_Baseline(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = GreaterThanOrEqualSignedSmallBaselineAssembler::construct(state));
        state.set_initial_debug_information(
            c"GreaterThanOrEqual_SignedSmall_Baseline".p(),
            c"../../src/builtins/builtins-number-gen.cc".p(),
            609,
        );
        assembler.emit_builtin_prolog(builtin::GreaterThanOrEqual_SignedSmall_Baseline);
        assembler.generate_greater_than_or_equal_signed_small_baseline_impl();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GreaterThanOrEqualAndTryPatchCodeAssembler {
    pub base: CodeStubAssembler,
}

rt::derives!(GreaterThanOrEqualAndTryPatchCodeAssembler, base: CodeStubAssembler);

impl GreaterThanOrEqualAndTryPatchCodeAssembler {
    pub unsafe fn generate_greater_than_or_equal_and_try_patch_code_impl(&self) {
        let lhs = self.parameter(
            CompareAndTryPatchCodeDescriptorParameterIndices::Left,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_743_VALUE.p() }),
        );
        let rhs = self.parameter(
            CompareAndTryPatchCodeDescriptorParameterIndices::Right,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_743_VALUE.p() }),
        );
        let current_feedback =
            self.unchecked_parameter::<Int32T>(CompareAndTryPatchCodeDescriptorParameterIndices::CurrentFeedback);
        let feedback_offset =
            self.unchecked_parameter::<UintPtrT>(CompareAndTryPatchCodeDescriptorParameterIndices::FeedbackOffset);
        self.generate_greater_than_or_equal_and_try_patch_code(lhs, rhs, current_feedback, feedback_offset);
    }

    #[inline]
    pub unsafe fn destroy(&self) { CodeStubAssembler::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GreaterThanOrEqualNoneBaselineAssembler {
    pub base: CodeStubAssembler,
}

rt::derives!(GreaterThanOrEqualNoneBaselineAssembler, base: CodeStubAssembler);

impl GreaterThanOrEqualNoneBaselineAssembler {
    pub unsafe fn generate_greater_than_or_equal_none_baseline_impl(&self) {
        let lhs = self.parameter(
            CompareWithEmbeddedFeedbackOffsetDescriptorParameterIndices::Left,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_336_VALUE.p() }),
        );
        let rhs = self.parameter(
            CompareWithEmbeddedFeedbackOffsetDescriptorParameterIndices::Right,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_336_VALUE.p() }),
        );
        let feedback_offset =
            self.unchecked_parameter(CompareWithEmbeddedFeedbackOffsetDescriptorParameterIndices::FeedbackOffset);
        self.tail_call_builtin_with_4_args::<Object, Object, Int32T, IntPtrT>(
            builtin::GreaterThanOrEqualAndTryPatchCode,
            TNode::from_t_node_context(self.load_context_from_baseline()),
            lhs,
            rhs,
            self.int32_constant(CompareOperationFeedbackTypeIndex::None as i32),
            feedback_offset,
        );
    }

    #[inline]
    pub unsafe fn destroy(&self) { CodeStubAssembler::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GreaterThanOrEqualNumberBaselineAssembler {
    pub base: CodeStubAssembler,
}

rt::derives!(GreaterThanOrEqualNumberBaselineAssembler, base: CodeStubAssembler);

impl GreaterThanOrEqualNumberBaselineAssembler {
    pub unsafe fn generate_greater_than_or_equal_number_baseline_impl(&self) {
        let lhs = self.parameter(
            CompareWithEmbeddedFeedbackOffsetDescriptorParameterIndices::Left,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1548_VALUE.p() }),
        );
        let rhs = self.parameter(
            CompareWithEmbeddedFeedbackOffsetDescriptorParameterIndices::Right,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1548_VALUE.p() }),
        );
        let feedback_offset =
            self.unchecked_parameter(CompareWithEmbeddedFeedbackOffsetDescriptorParameterIndices::FeedbackOffset);
        self.generate_number_relational_compare(
            Operation::GreaterThanOrEqual,
            lhs,
            rhs,
            feedback_offset,
            builtin::GreaterThanOrEqualAndTryPatchCode,
        );
    }

    #[inline]
    pub unsafe fn destroy(&self) { CodeStubAssembler::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GreaterThanOrEqualSignedSmallBaselineAssembler {
    pub base: CodeStubAssembler,
}

rt::derives!(GreaterThanOrEqualSignedSmallBaselineAssembler, base: CodeStubAssembler);

impl GreaterThanOrEqualSignedSmallBaselineAssembler {
    pub unsafe fn generate_greater_than_or_equal_signed_small_baseline_impl(&self) {
        let lhs = self.parameter(
            CompareWithEmbeddedFeedbackOffsetDescriptorParameterIndices::Left,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1592_VALUE.p() }),
        );
        let rhs = self.parameter(
            CompareWithEmbeddedFeedbackOffsetDescriptorParameterIndices::Right,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1592_VALUE.p() }),
        );
        let feedback_offset =
            self.unchecked_parameter(CompareWithEmbeddedFeedbackOffsetDescriptorParameterIndices::FeedbackOffset);
        self.generate_smi_relational_compare(
            Operation::GreaterThanOrEqual,
            lhs,
            rhs,
            feedback_offset,
            builtin::GreaterThanOrEqualAndTryPatchCode,
        );
    }

    #[inline]
    pub unsafe fn destroy(&self) { CodeStubAssembler::destroy(self); }
}

impl GreaterThanOrEqualAndTryPatchCodeAssembler {
    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) { CodeStubAssembler::construct(self, state); }

    #[inline]
    pub unsafe fn parameter(
        &self,
        index: CompareAndTryPatchCodeDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Object> {
        CodeAssembler::parameter::<Object>(self, index as i32, loc)
    }

    #[inline]
    pub unsafe fn unchecked_parameter<T: Copy>(
        &self,
        index: CompareAndTryPatchCodeDescriptorParameterIndices,
    ) -> TNode<T> {
        CodeAssembler::unchecked_parameter::<T>(self, index as i32)
    }
}

impl GreaterThanOrEqualNoneBaselineAssembler {
    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) { CodeStubAssembler::construct(self, state); }

    #[inline]
    pub unsafe fn parameter(
        &self,
        index: CompareWithEmbeddedFeedbackOffsetDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Object> {
        CodeAssembler::parameter::<Object>(self, index as i32, loc)
    }

    #[inline]
    pub unsafe fn unchecked_parameter(
        &self,
        index: CompareWithEmbeddedFeedbackOffsetDescriptorParameterIndices,
    ) -> TNode<IntPtrT> {
        CodeAssembler::unchecked_parameter::<IntPtrT>(self, index as i32)
    }
}

impl GreaterThanOrEqualNumberBaselineAssembler {
    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) { CodeStubAssembler::construct(self, state); }

    #[inline]
    pub unsafe fn parameter(
        &self,
        index: CompareWithEmbeddedFeedbackOffsetDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Object> {
        CodeAssembler::parameter::<Object>(self, index as i32, loc)
    }

    #[inline]
    pub unsafe fn unchecked_parameter(
        &self,
        index: CompareWithEmbeddedFeedbackOffsetDescriptorParameterIndices,
    ) -> TNode<UintPtrT> {
        CodeAssembler::unchecked_parameter::<UintPtrT>(self, index as i32)
    }
}

impl GreaterThanOrEqualSignedSmallBaselineAssembler {
    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) { CodeStubAssembler::construct(self, state); }

    #[inline]
    pub unsafe fn parameter(
        &self,
        index: CompareWithEmbeddedFeedbackOffsetDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Object> {
        CodeAssembler::parameter::<Object>(self, index as i32, loc)
    }

    #[inline]
    pub unsafe fn unchecked_parameter(
        &self,
        index: CompareWithEmbeddedFeedbackOffsetDescriptorParameterIndices,
    ) -> TNode<UintPtrT> {
        CodeAssembler::unchecked_parameter::<UintPtrT>(self, index as i32)
    }
}

impl rt::Destroy for GreaterThanOrEqualAndTryPatchCodeAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut GreaterThanOrEqualAndTryPatchCodeAssembler) {
        GreaterThanOrEqualAndTryPatchCodeAssembler::destroy(&*this)
    }
}

impl rt::Destroy for GreaterThanOrEqualNoneBaselineAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut GreaterThanOrEqualNoneBaselineAssembler) {
        GreaterThanOrEqualNoneBaselineAssembler::destroy(&*this)
    }
}

impl rt::Destroy for GreaterThanOrEqualNumberBaselineAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut GreaterThanOrEqualNumberBaselineAssembler) {
        GreaterThanOrEqualNumberBaselineAssembler::destroy(&*this)
    }
}

impl rt::Destroy for GreaterThanOrEqualSignedSmallBaselineAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut GreaterThanOrEqualSignedSmallBaselineAssembler) {
        GreaterThanOrEqualSignedSmallBaselineAssembler::destroy(&*this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AddAndTryPatchCodeAssembler {
    pub base: CodeStubAssembler,
}

rt::derives!(AddAndTryPatchCodeAssembler, base: CodeStubAssembler);

impl AddAndTryPatchCodeAssembler {
    pub unsafe fn generate_add_and_try_patch_code_impl(&self) {
        let lhs = self.parameter(
            BinaryOpAndTryPatchCodeDescriptorParameterIndices::Left,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_2041_VALUE.p() }),
        );
        let rhs = self.parameter(
            BinaryOpAndTryPatchCodeDescriptorParameterIndices::Right,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_2041_VALUE.p() }),
        );
        let current_feedback =
            self.unchecked_parameter::<Int32T>(BinaryOpAndTryPatchCodeDescriptorParameterIndices::CurrentFeedback);
        let feedback_offset =
            self.unchecked_parameter::<UintPtrT>(BinaryOpAndTryPatchCodeDescriptorParameterIndices::FeedbackOffset);
        self.generate_binary_op_and_try_patch_code(Operation::Add, lhs, rhs, current_feedback, feedback_offset);
    }

    #[inline]
    pub unsafe fn destroy(&self) { CodeStubAssembler::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AddNoneBaselineAssembler {
    pub base: CodeStubAssembler,
}

rt::derives!(AddNoneBaselineAssembler, base: CodeStubAssembler);

impl AddNoneBaselineAssembler {
    pub unsafe fn generate_add_none_baseline_impl(&self) {
        let lhs = self.parameter(
            BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices::Left,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_398_VALUE.p() }),
        );
        let rhs = self.parameter(
            BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices::Right,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_398_VALUE.p() }),
        );
        let feedback_offset =
            self.unchecked_parameter(BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices::FeedbackOffset);
        self.tail_call_builtin_with_4_args::<Object, Object, Int32T, UintPtrT>(
            builtin::AddAndTryPatchCode,
            TNode::from_t_node_context(self.load_context_from_baseline()),
            lhs,
            rhs,
            self.int32_constant(BinaryOperationFeedbackTypeIndex::None as i32),
            feedback_offset,
        );
    }

    #[inline]
    pub unsafe fn destroy(&self) { CodeStubAssembler::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AddNumberBaselineAssembler {
    pub base: CodeStubAssembler,
}

rt::derives!(AddNumberBaselineAssembler, base: CodeStubAssembler);

impl AddNumberBaselineAssembler {
    pub unsafe fn generate_add_number_baseline_impl(&self) {
        let lhs = self.parameter(
            BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices::Left,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1823_VALUE.p() }),
        );
        let rhs = self.parameter(
            BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices::Right,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1823_VALUE.p() }),
        );
        let feedback_offset =
            self.unchecked_parameter(BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices::FeedbackOffset);
        self.generate_number_binary_op(Operation::Add, lhs, rhs, feedback_offset, builtin::AddAndTryPatchCode);
    }

    #[inline]
    pub unsafe fn destroy(&self) { CodeStubAssembler::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AddSignedSmallBaselineAssembler {
    pub base: CodeStubAssembler,
}

rt::derives!(AddSignedSmallBaselineAssembler, base: CodeStubAssembler);

impl AddSignedSmallBaselineAssembler {
    pub unsafe fn generate_add_signed_small_baseline_impl(&self) {
        let lhs = self.parameter(
            BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices::Left,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1499_VALUE.p() }),
        );
        let rhs = self.parameter(
            BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices::Right,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1499_VALUE.p() }),
        );
        let feedback_offset =
            self.unchecked_parameter(BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices::FeedbackOffset);
        self.generate_smi_binary_op(Operation::Add, lhs, rhs, feedback_offset, builtin::AddAndTryPatchCode);
    }

    #[inline]
    pub unsafe fn destroy(&self) { CodeStubAssembler::destroy(self); }
}

impl Generate {
    pub unsafe fn AddAndTryPatchCode(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = AddAndTryPatchCodeAssembler::construct(state));
        state.set_initial_debug_information(
            c"AddAndTryPatchCode".p(),
            c"../../src/builtins/builtins-number-gen.cc".p(),
            657,
        );
        assembler.emit_builtin_prolog(builtin::AddAndTryPatchCode);
        assembler.generate_add_and_try_patch_code_impl();
    }

    pub unsafe fn Add_None_Baseline(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = AddNoneBaselineAssembler::construct(state));
        state.set_initial_debug_information(
            c"Add_None_Baseline".p(),
            c"../../src/builtins/builtins-number-gen.cc".p(),
            657,
        );
        assembler.emit_builtin_prolog(builtin::Add_None_Baseline);
        assembler.generate_add_none_baseline_impl();
    }

    pub unsafe fn Add_Number_Baseline(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = AddNumberBaselineAssembler::construct(state));
        state.set_initial_debug_information(
            c"Add_Number_Baseline".p(),
            c"../../src/builtins/builtins-number-gen.cc".p(),
            657,
        );
        assembler.emit_builtin_prolog(builtin::Add_Number_Baseline);
        assembler.generate_add_number_baseline_impl();
    }

    pub unsafe fn Add_SignedSmall_Baseline(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = AddSignedSmallBaselineAssembler::construct(state));
        state.set_initial_debug_information(
            c"Add_SignedSmall_Baseline".p(),
            c"../../src/builtins/builtins-number-gen.cc".p(),
            657,
        );
        assembler.emit_builtin_prolog(builtin::Add_SignedSmall_Baseline);
        assembler.generate_add_signed_small_baseline_impl();
    }
}

impl AddAndTryPatchCodeAssembler {
    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) { CodeStubAssembler::construct(self, state); }

    #[inline]
    pub unsafe fn parameter(
        &self,
        index: BinaryOpAndTryPatchCodeDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Object> {
        CodeAssembler::parameter::<Object>(self, index as i32, loc)
    }

    #[inline]
    pub unsafe fn unchecked_parameter<T: Copy>(
        &self,
        index: BinaryOpAndTryPatchCodeDescriptorParameterIndices,
    ) -> TNode<T> {
        CodeAssembler::unchecked_parameter::<T>(self, index as i32)
    }
}

impl AddNoneBaselineAssembler {
    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) { CodeStubAssembler::construct(self, state); }

    #[inline]
    pub unsafe fn parameter(
        &self,
        index: BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Object> {
        CodeAssembler::parameter::<Object>(self, index as i32, loc)
    }

    #[inline]
    pub unsafe fn unchecked_parameter(
        &self,
        index: BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices,
    ) -> TNode<UintPtrT> {
        CodeAssembler::unchecked_parameter::<UintPtrT>(self, index as i32)
    }
}

impl AddNumberBaselineAssembler {
    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) { CodeStubAssembler::construct(self, state); }

    #[inline]
    pub unsafe fn parameter(
        &self,
        index: BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Object> {
        CodeAssembler::parameter::<Object>(self, index as i32, loc)
    }

    #[inline]
    pub unsafe fn unchecked_parameter(
        &self,
        index: BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices,
    ) -> TNode<UintPtrT> {
        CodeAssembler::unchecked_parameter::<UintPtrT>(self, index as i32)
    }
}

impl AddSignedSmallBaselineAssembler {
    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) { CodeStubAssembler::construct(self, state); }

    #[inline]
    pub unsafe fn parameter(
        &self,
        index: BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Object> {
        CodeAssembler::parameter::<Object>(self, index as i32, loc)
    }

    #[inline]
    pub unsafe fn unchecked_parameter(
        &self,
        index: BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices,
    ) -> TNode<UintPtrT> {
        CodeAssembler::unchecked_parameter::<UintPtrT>(self, index as i32)
    }
}

impl rt::Destroy for AddAndTryPatchCodeAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut AddAndTryPatchCodeAssembler) { AddAndTryPatchCodeAssembler::destroy(&*this) }
}

impl rt::Destroy for AddNoneBaselineAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut AddNoneBaselineAssembler) { AddNoneBaselineAssembler::destroy(&*this) }
}

impl rt::Destroy for AddNumberBaselineAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut AddNumberBaselineAssembler) { AddNumberBaselineAssembler::destroy(&*this) }
}

impl rt::Destroy for AddSignedSmallBaselineAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut AddSignedSmallBaselineAssembler) { AddSignedSmallBaselineAssembler::destroy(&*this) }
}

impl Generate {
    pub unsafe fn SubtractAndTryPatchCode(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = SubtractAndTryPatchCodeAssembler::construct(state));
        state.set_initial_debug_information(
            c"SubtractAndTryPatchCode".p(),
            c"../../src/builtins/builtins-number-gen.cc".p(),
            658,
        );
        assembler.emit_builtin_prolog(builtin::SubtractAndTryPatchCode);
        assembler.generate_subtract_and_try_patch_code_impl();
    }

    pub unsafe fn Subtract_None_Baseline(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = SubtractNoneBaselineAssembler::construct(state));
        state.set_initial_debug_information(
            c"Subtract_None_Baseline".p(),
            c"../../src/builtins/builtins-number-gen.cc".p(),
            658,
        );
        assembler.emit_builtin_prolog(builtin::Subtract_None_Baseline);
        assembler.generate_subtract_none_baseline_impl();
    }

    pub unsafe fn Subtract_Number_Baseline(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = SubtractNumberBaselineAssembler::construct(state));
        state.set_initial_debug_information(
            c"Subtract_Number_Baseline".p(),
            c"../../src/builtins/builtins-number-gen.cc".p(),
            658,
        );
        assembler.emit_builtin_prolog(builtin::Subtract_Number_Baseline);
        assembler.generate_subtract_number_baseline_impl();
    }

    pub unsafe fn Subtract_SignedSmall_Baseline(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = SubtractSignedSmallBaselineAssembler::construct(state));
        state.set_initial_debug_information(
            c"Subtract_SignedSmall_Baseline".p(),
            c"../../src/builtins/builtins-number-gen.cc".p(),
            658,
        );
        assembler.emit_builtin_prolog(builtin::Subtract_SignedSmall_Baseline);
        assembler.generate_subtract_signed_small_baseline_impl();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SubtractAndTryPatchCodeAssembler {
    pub base: CodeStubAssembler,
}

rt::derives!(SubtractAndTryPatchCodeAssembler, base: CodeStubAssembler);

impl SubtractAndTryPatchCodeAssembler {
    pub unsafe fn generate_subtract_and_try_patch_code_impl(&self) {
        let lhs = self.parameter(
            BinaryOpAndTryPatchCodeDescriptorParameterIndices::Left,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_341_VALUE.p() }),
        );
        let rhs = self.parameter(
            BinaryOpAndTryPatchCodeDescriptorParameterIndices::Right,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_341_VALUE.p() }),
        );
        let current_feedback =
            self.unchecked_parameter::<Int32T>(BinaryOpAndTryPatchCodeDescriptorParameterIndices::CurrentFeedback);
        let feedback_offset =
            self.unchecked_parameter::<UintPtrT>(BinaryOpAndTryPatchCodeDescriptorParameterIndices::FeedbackOffset);
        self.generate_binary_op_and_try_patch_code(Operation::Subtract, lhs, rhs, current_feedback, feedback_offset);
    }

    #[inline]
    pub unsafe fn destroy(&self) { CodeStubAssembler::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SubtractNoneBaselineAssembler {
    pub base: CodeStubAssembler,
}

rt::derives!(SubtractNoneBaselineAssembler, base: CodeStubAssembler);

impl SubtractNoneBaselineAssembler {
    pub unsafe fn generate_subtract_none_baseline_impl(&self) {
        let lhs = self.parameter(
            BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices::Left,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_3_VALUE.p() }),
        );
        let rhs = self.parameter(
            BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices::Right,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_3_VALUE.p() }),
        );
        let feedback_offset =
            self.unchecked_parameter(BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices::FeedbackOffset);
        self.tail_call_builtin_with_4_args::<Object, Object, Int32T, UintPtrT>(
            builtin::SubtractAndTryPatchCode,
            TNode::from_t_node_context(self.load_context_from_baseline()),
            lhs,
            rhs,
            self.int32_constant(BinaryOperationFeedbackTypeIndex::None as i32),
            feedback_offset,
        );
    }

    #[inline]
    pub unsafe fn destroy(&self) { CodeStubAssembler::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SubtractNumberBaselineAssembler {
    pub base: CodeStubAssembler,
}

rt::derives!(SubtractNumberBaselineAssembler, base: CodeStubAssembler);

impl SubtractNumberBaselineAssembler {
    pub unsafe fn generate_subtract_number_baseline_impl(&self) {
        let lhs = self.parameter(
            BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices::Left,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_609_VALUE.p() }),
        );
        let rhs = self.parameter(
            BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices::Right,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_609_VALUE.p() }),
        );
        let feedback_offset =
            self.unchecked_parameter(BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices::FeedbackOffset);
        self.generate_number_binary_op(
            Operation::Subtract,
            lhs,
            rhs,
            feedback_offset,
            builtin::SubtractAndTryPatchCode,
        );
    }

    #[inline]
    pub unsafe fn destroy(&self) { CodeStubAssembler::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SubtractSignedSmallBaselineAssembler {
    pub base: CodeStubAssembler,
}

rt::derives!(SubtractSignedSmallBaselineAssembler, base: CodeStubAssembler);

impl SubtractSignedSmallBaselineAssembler {
    pub unsafe fn generate_subtract_signed_small_baseline_impl(&self) {
        let lhs = self.parameter(
            BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices::Left,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_894_VALUE.p() }),
        );
        let rhs = self.parameter(
            BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices::Right,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_894_VALUE.p() }),
        );
        let feedback_offset =
            self.unchecked_parameter(BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices::FeedbackOffset);
        self.generate_smi_binary_op(Operation::Subtract, lhs, rhs, feedback_offset, builtin::SubtractAndTryPatchCode);
    }

    #[inline]
    pub unsafe fn destroy(&self) { CodeStubAssembler::destroy(self); }
}

impl SubtractAndTryPatchCodeAssembler {
    #[inline]
    pub unsafe fn parameter(
        &self,
        index: BinaryOpAndTryPatchCodeDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Object> {
        CodeAssembler::parameter::<Object>(self, index as i32, loc)
    }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) { CodeStubAssembler::construct(self, state); }

    #[inline]
    pub unsafe fn unchecked_parameter<T: Copy>(
        &self,
        index: BinaryOpAndTryPatchCodeDescriptorParameterIndices,
    ) -> TNode<T> {
        CodeAssembler::unchecked_parameter::<T>(self, index as i32)
    }
}

impl SubtractNoneBaselineAssembler {
    #[inline]
    pub unsafe fn parameter(
        &self,
        index: BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Object> {
        CodeAssembler::parameter::<Object>(self, index as i32, loc)
    }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) { CodeStubAssembler::construct(self, state); }

    #[inline]
    pub unsafe fn unchecked_parameter(
        &self,
        index: BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices,
    ) -> TNode<UintPtrT> {
        CodeAssembler::unchecked_parameter::<UintPtrT>(self, index as i32)
    }
}

impl SubtractNumberBaselineAssembler {
    #[inline]
    pub unsafe fn parameter(
        &self,
        index: BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Object> {
        CodeAssembler::parameter::<Object>(self, index as i32, loc)
    }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) { CodeStubAssembler::construct(self, state); }

    #[inline]
    pub unsafe fn unchecked_parameter(
        &self,
        index: BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices,
    ) -> TNode<UintPtrT> {
        CodeAssembler::unchecked_parameter::<UintPtrT>(self, index as i32)
    }
}

impl SubtractSignedSmallBaselineAssembler {
    #[inline]
    pub unsafe fn parameter(
        &self,
        index: BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Object> {
        CodeAssembler::parameter::<Object>(self, index as i32, loc)
    }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) { CodeStubAssembler::construct(self, state); }

    #[inline]
    pub unsafe fn unchecked_parameter(
        &self,
        index: BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices,
    ) -> TNode<UintPtrT> {
        CodeAssembler::unchecked_parameter::<UintPtrT>(self, index as i32)
    }
}

impl rt::Destroy for SubtractAndTryPatchCodeAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut SubtractAndTryPatchCodeAssembler) { SubtractAndTryPatchCodeAssembler::destroy(&*this) }
}

impl rt::Destroy for SubtractNoneBaselineAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut SubtractNoneBaselineAssembler) { SubtractNoneBaselineAssembler::destroy(&*this) }
}

impl rt::Destroy for SubtractNumberBaselineAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut SubtractNumberBaselineAssembler) { SubtractNumberBaselineAssembler::destroy(&*this) }
}

impl rt::Destroy for SubtractSignedSmallBaselineAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut SubtractSignedSmallBaselineAssembler) {
        SubtractSignedSmallBaselineAssembler::destroy(&*this)
    }
}

impl Generate {
    pub unsafe fn MultiplyAndTryPatchCode(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = MultiplyAndTryPatchCodeAssembler::construct(state));
        state.set_initial_debug_information(
            c"MultiplyAndTryPatchCode".p(),
            c"../../src/builtins/builtins-number-gen.cc".p(),
            659,
        );
        assembler.emit_builtin_prolog(builtin::MultiplyAndTryPatchCode);
        assembler.generate_multiply_and_try_patch_code_impl();
    }

    pub unsafe fn Multiply_None_Baseline(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = MultiplyNoneBaselineAssembler::construct(state));
        state.set_initial_debug_information(
            c"Multiply_None_Baseline".p(),
            c"../../src/builtins/builtins-number-gen.cc".p(),
            659,
        );
        assembler.emit_builtin_prolog(builtin::Multiply_None_Baseline);
        assembler.generate_multiply_none_baseline_impl();
    }

    pub unsafe fn Multiply_Number_Baseline(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = MultiplyNumberBaselineAssembler::construct(state));
        state.set_initial_debug_information(
            c"Multiply_Number_Baseline".p(),
            c"../../src/builtins/builtins-number-gen.cc".p(),
            659,
        );
        assembler.emit_builtin_prolog(builtin::Multiply_Number_Baseline);
        assembler.generate_multiply_number_baseline_impl();
    }

    pub unsafe fn Multiply_SignedSmall_Baseline(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = MultiplySignedSmallBaselineAssembler::construct(state));
        state.set_initial_debug_information(
            c"Multiply_SignedSmall_Baseline".p(),
            c"../../src/builtins/builtins-number-gen.cc".p(),
            659,
        );
        assembler.emit_builtin_prolog(builtin::Multiply_SignedSmall_Baseline);
        assembler.generate_multiply_signed_small_baseline_impl();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MultiplyAndTryPatchCodeAssembler {
    pub base: CodeStubAssembler,
}

rt::derives!(MultiplyAndTryPatchCodeAssembler, base: CodeStubAssembler);

impl MultiplyAndTryPatchCodeAssembler {
    pub unsafe fn generate_multiply_and_try_patch_code_impl(&self) {
        let lhs = self.parameter(
            BinaryOpAndTryPatchCodeDescriptorParameterIndices::Left,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_715_VALUE.p() }),
        );
        let rhs = self.parameter(
            BinaryOpAndTryPatchCodeDescriptorParameterIndices::Right,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_715_VALUE.p() }),
        );
        let current_feedback =
            self.unchecked_parameter::<Int32T>(BinaryOpAndTryPatchCodeDescriptorParameterIndices::CurrentFeedback);
        let feedback_offset =
            self.unchecked_parameter::<UintPtrT>(BinaryOpAndTryPatchCodeDescriptorParameterIndices::FeedbackOffset);
        self.generate_binary_op_and_try_patch_code(Operation::Multiply, lhs, rhs, current_feedback, feedback_offset);
    }

    #[inline]
    pub unsafe fn destroy(&self) { CodeStubAssembler::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MultiplyNoneBaselineAssembler {
    pub base: CodeStubAssembler,
}

rt::derives!(MultiplyNoneBaselineAssembler, base: CodeStubAssembler);

impl MultiplyNoneBaselineAssembler {
    pub unsafe fn generate_multiply_none_baseline_impl(&self) {
        let lhs = self.parameter(
            BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices::Left,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_645_VALUE.p() }),
        );
        let rhs = self.parameter(
            BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices::Right,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_645_VALUE.p() }),
        );
        let feedback_offset =
            self.unchecked_parameter(BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices::FeedbackOffset);
        self.tail_call_builtin_with_4_args::<Object, Object, Int32T, UintPtrT>(
            builtin::MultiplyAndTryPatchCode,
            TNode::from_t_node_context(self.load_context_from_baseline()),
            lhs,
            rhs,
            self.int32_constant(BinaryOperationFeedbackTypeIndex::None as i32),
            feedback_offset,
        );
    }

    #[inline]
    pub unsafe fn destroy(&self) { CodeStubAssembler::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MultiplyNumberBaselineAssembler {
    pub base: CodeStubAssembler,
}

rt::derives!(MultiplyNumberBaselineAssembler, base: CodeStubAssembler);

impl MultiplyNumberBaselineAssembler {
    pub unsafe fn generate_multiply_number_baseline_impl(&self) {
        let lhs = self.parameter(
            BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices::Left,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_528_VALUE.p() }),
        );
        let rhs = self.parameter(
            BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices::Right,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_528_VALUE.p() }),
        );
        let feedback_offset =
            self.unchecked_parameter(BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices::FeedbackOffset);
        self.generate_number_binary_op(
            Operation::Multiply,
            lhs,
            rhs,
            feedback_offset,
            builtin::MultiplyAndTryPatchCode,
        );
    }

    #[inline]
    pub unsafe fn destroy(&self) { CodeStubAssembler::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MultiplySignedSmallBaselineAssembler {
    pub base: CodeStubAssembler,
}

rt::derives!(MultiplySignedSmallBaselineAssembler, base: CodeStubAssembler);

impl MultiplySignedSmallBaselineAssembler {
    pub unsafe fn generate_multiply_signed_small_baseline_impl(&self) {
        let lhs = self.parameter(
            BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices::Left,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_937_VALUE.p() }),
        );
        let rhs = self.parameter(
            BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices::Right,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_937_VALUE.p() }),
        );
        let feedback_offset =
            self.unchecked_parameter(BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices::FeedbackOffset);
        self.generate_smi_binary_op(Operation::Multiply, lhs, rhs, feedback_offset, builtin::MultiplyAndTryPatchCode);
    }

    #[inline]
    pub unsafe fn destroy(&self) { CodeStubAssembler::destroy(self); }
}

impl MultiplyAndTryPatchCodeAssembler {
    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) { CodeStubAssembler::construct(self, state); }

    #[inline]
    pub unsafe fn parameter(
        &self,
        index: BinaryOpAndTryPatchCodeDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Object> {
        CodeAssembler::parameter::<Object>(self, index as i32, loc)
    }

    #[inline]
    pub unsafe fn unchecked_parameter<T: Copy>(
        &self,
        index: BinaryOpAndTryPatchCodeDescriptorParameterIndices,
    ) -> TNode<T> {
        CodeAssembler::unchecked_parameter::<T>(self, index as i32)
    }
}

impl MultiplyNoneBaselineAssembler {
    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) { CodeStubAssembler::construct(self, state); }

    #[inline]
    pub unsafe fn parameter(
        &self,
        index: BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Object> {
        CodeAssembler::parameter::<Object>(self, index as i32, loc)
    }

    #[inline]
    pub unsafe fn unchecked_parameter(
        &self,
        index: BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices,
    ) -> TNode<UintPtrT> {
        CodeAssembler::unchecked_parameter::<UintPtrT>(self, index as i32)
    }
}

impl MultiplyNumberBaselineAssembler {
    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) { CodeStubAssembler::construct(self, state); }

    #[inline]
    pub unsafe fn parameter(
        &self,
        index: BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Object> {
        CodeAssembler::parameter::<Object>(self, index as i32, loc)
    }

    #[inline]
    pub unsafe fn unchecked_parameter(
        &self,
        index: BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices,
    ) -> TNode<UintPtrT> {
        CodeAssembler::unchecked_parameter::<UintPtrT>(self, index as i32)
    }
}

impl MultiplySignedSmallBaselineAssembler {
    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) { CodeStubAssembler::construct(self, state); }

    #[inline]
    pub unsafe fn parameter(
        &self,
        index: BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Object> {
        CodeAssembler::parameter::<Object>(self, index as i32, loc)
    }

    #[inline]
    pub unsafe fn unchecked_parameter(
        &self,
        index: BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices,
    ) -> TNode<UintPtrT> {
        CodeAssembler::unchecked_parameter::<UintPtrT>(self, index as i32)
    }
}

impl rt::Destroy for MultiplyAndTryPatchCodeAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut MultiplyAndTryPatchCodeAssembler) { MultiplyAndTryPatchCodeAssembler::destroy(&*this) }
}

impl rt::Destroy for MultiplyNoneBaselineAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut MultiplyNoneBaselineAssembler) { MultiplyNoneBaselineAssembler::destroy(&*this) }
}

impl rt::Destroy for MultiplyNumberBaselineAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut MultiplyNumberBaselineAssembler) { MultiplyNumberBaselineAssembler::destroy(&*this) }
}

impl rt::Destroy for MultiplySignedSmallBaselineAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut MultiplySignedSmallBaselineAssembler) {
        MultiplySignedSmallBaselineAssembler::destroy(&*this)
    }
}

impl Generate {
    pub unsafe fn DivideAndTryPatchCode(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = DivideAndTryPatchCodeAssembler::construct(state));
        state.set_initial_debug_information(
            c"DivideAndTryPatchCode".p(),
            c"../../src/builtins/builtins-number-gen.cc".p(),
            660,
        );
        assembler.emit_builtin_prolog(builtin::DivideAndTryPatchCode);
        assembler.generate_divide_and_try_patch_code_impl();
    }

    pub unsafe fn Divide_None_Baseline(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = DivideNoneBaselineAssembler::construct(state));
        state.set_initial_debug_information(
            c"Divide_None_Baseline".p(),
            c"../../src/builtins/builtins-number-gen.cc".p(),
            660,
        );
        assembler.emit_builtin_prolog(builtin::Divide_None_Baseline);
        assembler.generate_divide_none_baseline_impl();
    }

    pub unsafe fn Divide_Number_Baseline(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = DivideNumberBaselineAssembler::construct(state));
        state.set_initial_debug_information(
            c"Divide_Number_Baseline".p(),
            c"../../src/builtins/builtins-number-gen.cc".p(),
            660,
        );
        assembler.emit_builtin_prolog(builtin::Divide_Number_Baseline);
        assembler.generate_divide_number_baseline_impl();
    }

    pub unsafe fn Divide_SignedSmall_Baseline(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = DivideSignedSmallBaselineAssembler::construct(state));
        state.set_initial_debug_information(
            c"Divide_SignedSmall_Baseline".p(),
            c"../../src/builtins/builtins-number-gen.cc".p(),
            660,
        );
        assembler.emit_builtin_prolog(builtin::Divide_SignedSmall_Baseline);
        assembler.generate_divide_signed_small_baseline_impl();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DivideAndTryPatchCodeAssembler {
    pub base: CodeStubAssembler,
}

rt::derives!(DivideAndTryPatchCodeAssembler, base: CodeStubAssembler);

impl DivideAndTryPatchCodeAssembler {
    pub unsafe fn generate_divide_and_try_patch_code_impl(&self) {
        let lhs = self.parameter(
            BinaryOpAndTryPatchCodeDescriptorParameterIndices::Left,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1954_VALUE.p() }),
        );
        let rhs = self.parameter(
            BinaryOpAndTryPatchCodeDescriptorParameterIndices::Right,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1954_VALUE.p() }),
        );
        let current_feedback =
            self.unchecked_parameter::<Int32T>(BinaryOpAndTryPatchCodeDescriptorParameterIndices::CurrentFeedback);
        let feedback_offset =
            self.unchecked_parameter::<UintPtrT>(BinaryOpAndTryPatchCodeDescriptorParameterIndices::FeedbackOffset);
        self.generate_binary_op_and_try_patch_code(Operation::Divide, lhs, rhs, current_feedback, feedback_offset);
    }

    #[inline]
    pub unsafe fn destroy(&self) { CodeStubAssembler::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DivideNoneBaselineAssembler {
    pub base: CodeStubAssembler,
}

rt::derives!(DivideNoneBaselineAssembler, base: CodeStubAssembler);

impl DivideNoneBaselineAssembler {
    pub unsafe fn generate_divide_none_baseline_impl(&self) {
        let lhs = self.parameter(
            BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices::Left,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_357_VALUE.p() }),
        );
        let rhs = self.parameter(
            BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices::Right,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_357_VALUE.p() }),
        );
        let feedback_offset =
            self.unchecked_parameter(BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices::FeedbackOffset);
        self.tail_call_builtin_with_4_args::<Object, Object, Int32T, UintPtrT>(
            builtin::DivideAndTryPatchCode,
            TNode::from_t_node_context(self.load_context_from_baseline()),
            lhs,
            rhs,
            self.int32_constant(BinaryOperationFeedbackTypeIndex::None as i32),
            feedback_offset,
        );
    }

    #[inline]
    pub unsafe fn destroy(&self) { CodeStubAssembler::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DivideNumberBaselineAssembler {
    pub base: CodeStubAssembler,
}

rt::derives!(DivideNumberBaselineAssembler, base: CodeStubAssembler);

impl DivideNumberBaselineAssembler {
    pub unsafe fn generate_divide_number_baseline_impl(&self) {
        let lhs = self.parameter(
            BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices::Left,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_735_VALUE.p() }),
        );
        let rhs = self.parameter(
            BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices::Right,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_735_VALUE.p() }),
        );
        let feedback_offset =
            self.unchecked_parameter(BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices::FeedbackOffset);
        self.generate_number_binary_op(Operation::Divide, lhs, rhs, feedback_offset, builtin::DivideAndTryPatchCode);
    }

    #[inline]
    pub unsafe fn destroy(&self) { CodeStubAssembler::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DivideSignedSmallBaselineAssembler {
    pub base: CodeStubAssembler,
}

rt::derives!(DivideSignedSmallBaselineAssembler, base: CodeStubAssembler);

impl DivideSignedSmallBaselineAssembler {
    pub unsafe fn generate_divide_signed_small_baseline_impl(&self) {
        let lhs = self.parameter(
            BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices::Left,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_49_VALUE.p() }),
        );
        let rhs = self.parameter(
            BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices::Right,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_49_VALUE.p() }),
        );
        let feedback_offset =
            self.unchecked_parameter(BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices::FeedbackOffset);
        self.generate_smi_binary_op(Operation::Divide, lhs, rhs, feedback_offset, builtin::DivideAndTryPatchCode);
    }

    #[inline]
    pub unsafe fn destroy(&self) { CodeStubAssembler::destroy(self); }
}

impl DivideAndTryPatchCodeAssembler {
    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) { CodeStubAssembler::construct(self, state); }

    #[inline]
    pub unsafe fn parameter(
        &self,
        index: BinaryOpAndTryPatchCodeDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Object> {
        CodeAssembler::parameter::<Object>(self, index as i32, loc)
    }

    #[inline]
    pub unsafe fn unchecked_parameter<T: Copy>(
        &self,
        index: BinaryOpAndTryPatchCodeDescriptorParameterIndices,
    ) -> TNode<T> {
        CodeAssembler::unchecked_parameter::<T>(self, index as i32)
    }
}

impl DivideNoneBaselineAssembler {
    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) { CodeStubAssembler::construct(self, state); }

    #[inline]
    pub unsafe fn parameter(
        &self,
        index: BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Object> {
        CodeAssembler::parameter::<Object>(self, index as i32, loc)
    }

    #[inline]
    pub unsafe fn unchecked_parameter(
        &self,
        index: BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices,
    ) -> TNode<UintPtrT> {
        CodeAssembler::unchecked_parameter::<UintPtrT>(self, index as i32)
    }
}

impl DivideNumberBaselineAssembler {
    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) { CodeStubAssembler::construct(self, state); }

    #[inline]
    pub unsafe fn parameter(
        &self,
        index: BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Object> {
        CodeAssembler::parameter::<Object>(self, index as i32, loc)
    }

    #[inline]
    pub unsafe fn unchecked_parameter(
        &self,
        index: BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices,
    ) -> TNode<UintPtrT> {
        CodeAssembler::unchecked_parameter::<UintPtrT>(self, index as i32)
    }
}

impl DivideSignedSmallBaselineAssembler {
    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) { CodeStubAssembler::construct(self, state); }

    #[inline]
    pub unsafe fn parameter(
        &self,
        index: BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Object> {
        CodeAssembler::parameter::<Object>(self, index as i32, loc)
    }

    #[inline]
    pub unsafe fn unchecked_parameter(
        &self,
        index: BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices,
    ) -> TNode<UintPtrT> {
        CodeAssembler::unchecked_parameter::<UintPtrT>(self, index as i32)
    }
}

impl rt::Destroy for DivideAndTryPatchCodeAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut DivideAndTryPatchCodeAssembler) { DivideAndTryPatchCodeAssembler::destroy(&*this) }
}

impl rt::Destroy for DivideNoneBaselineAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut DivideNoneBaselineAssembler) { DivideNoneBaselineAssembler::destroy(&*this) }
}

impl rt::Destroy for DivideNumberBaselineAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut DivideNumberBaselineAssembler) { DivideNumberBaselineAssembler::destroy(&*this) }
}

impl rt::Destroy for DivideSignedSmallBaselineAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut DivideSignedSmallBaselineAssembler) {
        DivideSignedSmallBaselineAssembler::destroy(&*this)
    }
}

impl Generate {
    pub unsafe fn ModulusAndTryPatchCode(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = ModulusAndTryPatchCodeAssembler::construct(state));
        state.set_initial_debug_information(
            c"ModulusAndTryPatchCode".p(),
            c"../../src/builtins/builtins-number-gen.cc".p(),
            661,
        );
        assembler.emit_builtin_prolog(builtin::ModulusAndTryPatchCode);
        assembler.generate_modulus_and_try_patch_code_impl();
    }

    pub unsafe fn Modulus_None_Baseline(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = ModulusNoneBaselineAssembler::construct(state));
        state.set_initial_debug_information(
            c"Modulus_None_Baseline".p(),
            c"../../src/builtins/builtins-number-gen.cc".p(),
            661,
        );
        assembler.emit_builtin_prolog(builtin::Modulus_None_Baseline);
        assembler.generate_modulus_none_baseline_impl();
    }

    pub unsafe fn Modulus_Number_Baseline(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = ModulusNumberBaselineAssembler::construct(state));
        state.set_initial_debug_information(
            c"Modulus_Number_Baseline".p(),
            c"../../src/builtins/builtins-number-gen.cc".p(),
            661,
        );
        assembler.emit_builtin_prolog(builtin::Modulus_Number_Baseline);
        assembler.generate_modulus_number_baseline_impl();
    }

    pub unsafe fn Modulus_SignedSmall_Baseline(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = ModulusSignedSmallBaselineAssembler::construct(state));
        state.set_initial_debug_information(
            c"Modulus_SignedSmall_Baseline".p(),
            c"../../src/builtins/builtins-number-gen.cc".p(),
            661,
        );
        assembler.emit_builtin_prolog(builtin::Modulus_SignedSmall_Baseline);
        assembler.generate_modulus_signed_small_baseline_impl();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ModulusAndTryPatchCodeAssembler {
    pub base: CodeStubAssembler,
}

rt::derives!(ModulusAndTryPatchCodeAssembler, base: CodeStubAssembler);

impl ModulusAndTryPatchCodeAssembler {
    pub unsafe fn generate_modulus_and_try_patch_code_impl(&self) {
        let lhs = self.parameter(
            BinaryOpAndTryPatchCodeDescriptorParameterIndices::Left,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_195_VALUE.p() }),
        );
        let rhs = self.parameter(
            BinaryOpAndTryPatchCodeDescriptorParameterIndices::Right,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_195_VALUE.p() }),
        );
        let current_feedback =
            self.unchecked_parameter::<Int32T>(BinaryOpAndTryPatchCodeDescriptorParameterIndices::CurrentFeedback);
        let feedback_offset =
            self.unchecked_parameter::<UintPtrT>(BinaryOpAndTryPatchCodeDescriptorParameterIndices::FeedbackOffset);
        self.generate_binary_op_and_try_patch_code(Operation::Modulus, lhs, rhs, current_feedback, feedback_offset);
    }

    #[inline]
    pub unsafe fn destroy(&self) { CodeStubAssembler::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ModulusNoneBaselineAssembler {
    pub base: CodeStubAssembler,
}

rt::derives!(ModulusNoneBaselineAssembler, base: CodeStubAssembler);

impl ModulusNoneBaselineAssembler {
    pub unsafe fn generate_modulus_none_baseline_impl(&self) {
        let lhs = self.parameter(
            BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices::Left,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1640_VALUE.p() }),
        );
        let rhs = self.parameter(
            BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices::Right,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1640_VALUE.p() }),
        );
        let feedback_offset =
            self.unchecked_parameter(BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices::FeedbackOffset);
        self.tail_call_builtin_with_4_args::<Object, Object, Int32T, UintPtrT>(
            builtin::ModulusAndTryPatchCode,
            TNode::from_t_node_context(self.load_context_from_baseline()),
            lhs,
            rhs,
            self.int32_constant(BinaryOperationFeedbackTypeIndex::None as i32),
            feedback_offset,
        );
    }

    #[inline]
    pub unsafe fn destroy(&self) { CodeStubAssembler::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ModulusNumberBaselineAssembler {
    pub base: CodeStubAssembler,
}

rt::derives!(ModulusNumberBaselineAssembler, base: CodeStubAssembler);

impl ModulusNumberBaselineAssembler {
    pub unsafe fn generate_modulus_number_baseline_impl(&self) {
        let lhs = self.parameter(
            BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices::Left,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1169_VALUE.p() }),
        );
        let rhs = self.parameter(
            BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices::Right,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1169_VALUE.p() }),
        );
        let feedback_offset =
            self.unchecked_parameter(BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices::FeedbackOffset);
        self.generate_number_binary_op(Operation::Modulus, lhs, rhs, feedback_offset, builtin::ModulusAndTryPatchCode);
    }

    #[inline]
    pub unsafe fn destroy(&self) { CodeStubAssembler::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ModulusSignedSmallBaselineAssembler {
    pub base: CodeStubAssembler,
}

rt::derives!(ModulusSignedSmallBaselineAssembler, base: CodeStubAssembler);

impl ModulusSignedSmallBaselineAssembler {
    pub unsafe fn generate_modulus_signed_small_baseline_impl(&self) {
        let lhs = self.parameter(
            BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices::Left,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_2103_VALUE.p() }),
        );
        let rhs = self.parameter(
            BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices::Right,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_2103_VALUE.p() }),
        );
        let feedback_offset =
            self.unchecked_parameter(BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices::FeedbackOffset);
        self.generate_smi_binary_op(Operation::Modulus, lhs, rhs, feedback_offset, builtin::ModulusAndTryPatchCode);
    }

    #[inline]
    pub unsafe fn destroy(&self) { CodeStubAssembler::destroy(self); }
}

impl ModulusAndTryPatchCodeAssembler {
    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) { CodeStubAssembler::construct(self, state); }

    #[inline]
    pub unsafe fn parameter(
        &self,
        index: BinaryOpAndTryPatchCodeDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Object> {
        CodeAssembler::parameter::<Object>(self, index as i32, loc)
    }

    #[inline]
    pub unsafe fn unchecked_parameter<T: Copy>(
        &self,
        index: BinaryOpAndTryPatchCodeDescriptorParameterIndices,
    ) -> TNode<T> {
        CodeAssembler::unchecked_parameter::<T>(self, index as i32)
    }
}

impl ModulusNoneBaselineAssembler {
    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) { CodeStubAssembler::construct(self, state); }

    #[inline]
    pub unsafe fn parameter(
        &self,
        index: BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Object> {
        CodeAssembler::parameter::<Object>(self, index as i32, loc)
    }

    #[inline]
    pub unsafe fn unchecked_parameter(
        &self,
        index: BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices,
    ) -> TNode<UintPtrT> {
        CodeAssembler::unchecked_parameter::<UintPtrT>(self, index as i32)
    }
}

impl ModulusNumberBaselineAssembler {
    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) { CodeStubAssembler::construct(self, state); }

    #[inline]
    pub unsafe fn parameter(
        &self,
        index: BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Object> {
        CodeAssembler::parameter::<Object>(self, index as i32, loc)
    }

    #[inline]
    pub unsafe fn unchecked_parameter(
        &self,
        index: BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices,
    ) -> TNode<UintPtrT> {
        CodeAssembler::unchecked_parameter::<UintPtrT>(self, index as i32)
    }
}

impl ModulusSignedSmallBaselineAssembler {
    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) { CodeStubAssembler::construct(self, state); }

    #[inline]
    pub unsafe fn parameter(
        &self,
        index: BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Object> {
        CodeAssembler::parameter::<Object>(self, index as i32, loc)
    }

    #[inline]
    pub unsafe fn unchecked_parameter(
        &self,
        index: BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices,
    ) -> TNode<UintPtrT> {
        CodeAssembler::unchecked_parameter::<UintPtrT>(self, index as i32)
    }
}

impl rt::Destroy for ModulusAndTryPatchCodeAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ModulusAndTryPatchCodeAssembler) { ModulusAndTryPatchCodeAssembler::destroy(&*this) }
}

impl rt::Destroy for ModulusNoneBaselineAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ModulusNoneBaselineAssembler) { ModulusNoneBaselineAssembler::destroy(&*this) }
}

impl rt::Destroy for ModulusNumberBaselineAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ModulusNumberBaselineAssembler) { ModulusNumberBaselineAssembler::destroy(&*this) }
}

impl rt::Destroy for ModulusSignedSmallBaselineAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ModulusSignedSmallBaselineAssembler) {
        ModulusSignedSmallBaselineAssembler::destroy(&*this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AddStringBaselineAssembler {
    pub base: CodeStubAssembler,
}

rt::derives!(AddStringBaselineAssembler, base: CodeStubAssembler);

impl AddStringBaselineAssembler {
    pub unsafe fn generate_add_string_baseline_impl(&self) {
        let lhs = self.parameter(
            BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices::Left,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_514_VALUE.p() }),
        );
        let rhs = self.parameter(
            BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices::Right,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_334_VALUE.p() }),
        );
        let feedback_offset =
            self.unchecked_parameter(BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices::FeedbackOffset);
        self.generate_string_add(lhs, rhs, feedback_offset);
    }

    #[inline]
    pub unsafe fn destroy(&self) { CodeStubAssembler::destroy(self); }
}

impl Generate {
    pub unsafe fn Add_String_Baseline(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = AddStringBaselineAssembler::construct(state));
        state.set_initial_debug_information(
            c"Add_String_Baseline".p(),
            c"../../src/builtins/builtins-number-gen.cc".p(),
            664,
        );
        assembler.emit_builtin_prolog(builtin::Add_String_Baseline);
        assembler.generate_add_string_baseline_impl();
    }
}

impl AddStringBaselineAssembler {
    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) { CodeStubAssembler::construct(self, state); }

    #[inline]
    pub unsafe fn parameter(
        &self,
        index: BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Object> {
        CodeAssembler::parameter::<Object>(self, index as i32, loc)
    }

    #[inline]
    pub unsafe fn unchecked_parameter(
        &self,
        index: BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices,
    ) -> TNode<UintPtrT> {
        CodeAssembler::unchecked_parameter::<UintPtrT>(self, index as i32)
    }
}

impl rt::Destroy for AddStringBaselineAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut AddStringBaselineAssembler) { AddStringBaselineAssembler::destroy(&*this) }
}

impl Generate {
    pub unsafe fn ExponentiateAndTryPatchCode(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = ExponentiateAndTryPatchCodeAssembler::construct(state));
        state.set_initial_debug_information(
            c"ExponentiateAndTryPatchCode".p(),
            c"../../src/builtins/builtins-number-gen.cc".p(),
            672,
        );
        assembler.emit_builtin_prolog(builtin::ExponentiateAndTryPatchCode);
        assembler.generate_exponentiate_and_try_patch_code_impl();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExponentiateAndTryPatchCodeAssembler {
    pub base: CodeStubAssembler,
}

rt::derives!(ExponentiateAndTryPatchCodeAssembler, base: CodeStubAssembler);

impl ExponentiateAndTryPatchCodeAssembler {
    pub unsafe fn generate_exponentiate_and_try_patch_code_impl(&self) {
        let lhs = self.parameter(
            BinaryOpAndTryPatchCodeDescriptorParameterIndices::Left,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_190_VALUE.p() }),
        );
        let rhs = self.parameter(
            BinaryOpAndTryPatchCodeDescriptorParameterIndices::Right,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1302_VALUE.p() }),
        );
        let current_feedback =
            self.unchecked_parameter::<Int32T>(BinaryOpAndTryPatchCodeDescriptorParameterIndices::CurrentFeedback);
        let feedback_offset =
            self.unchecked_parameter::<UintPtrT>(BinaryOpAndTryPatchCodeDescriptorParameterIndices::FeedbackOffset);
        self.generate_binary_op_and_try_patch_code(
            Operation::Exponentiate,
            lhs,
            rhs,
            current_feedback,
            feedback_offset,
        );
    }

    #[inline]
    pub unsafe fn destroy(&self) { CodeStubAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) { CodeStubAssembler::construct(self, state); }

    #[inline]
    pub unsafe fn parameter(
        &self,
        index: BinaryOpAndTryPatchCodeDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Object> {
        CodeAssembler::parameter::<Object>(self, index as i32, loc)
    }

    #[inline]
    pub unsafe fn unchecked_parameter<T: Copy>(
        &self,
        index: BinaryOpAndTryPatchCodeDescriptorParameterIndices,
    ) -> TNode<T> {
        CodeAssembler::unchecked_parameter::<T>(self, index as i32)
    }
}

impl rt::Destroy for ExponentiateAndTryPatchCodeAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ExponentiateAndTryPatchCodeAssembler) {
        ExponentiateAndTryPatchCodeAssembler::destroy(&*this)
    }
}

impl Generate {
    pub unsafe fn Exponentiate_None_Baseline(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = ExponentiateNoneBaselineAssembler::construct(state));
        state.set_initial_debug_information(
            c"Exponentiate_None_Baseline".p(),
            c"../../src/builtins/builtins-number-gen.cc".p(),
            683,
        );
        assembler.emit_builtin_prolog(builtin::Exponentiate_None_Baseline);
        assembler.generate_exponentiate_none_baseline_impl();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExponentiateNoneBaselineAssembler {
    pub base: CodeStubAssembler,
}

rt::derives!(ExponentiateNoneBaselineAssembler, base: CodeStubAssembler);

impl ExponentiateNoneBaselineAssembler {
    pub unsafe fn generate_exponentiate_none_baseline_impl(&self) {
        let lhs = self.parameter(
            BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices::Left,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1860_VALUE.p() }),
        );
        let rhs = self.parameter(
            BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices::Right,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_43_VALUE.p() }),
        );
        let feedback_offset =
            self.unchecked_parameter(BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices::FeedbackOffset);
        self.tail_call_builtin_with_4_args::<Object, Object, Int32T, UintPtrT>(
            builtin::ExponentiateAndTryPatchCode,
            TNode::from_t_node_context(self.load_context_from_baseline()),
            lhs,
            rhs,
            self.int32_constant(BinaryOperationFeedbackTypeIndex::None as i32),
            feedback_offset,
        );
    }

    #[inline]
    pub unsafe fn destroy(&self) { CodeStubAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) { CodeStubAssembler::construct(self, state); }

    #[inline]
    pub unsafe fn parameter(
        &self,
        index: BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Object> {
        CodeAssembler::parameter::<Object>(self, index as i32, loc)
    }

    #[inline]
    pub unsafe fn unchecked_parameter(
        &self,
        index: BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices,
    ) -> TNode<UintPtrT> {
        CodeAssembler::unchecked_parameter::<UintPtrT>(self, index as i32)
    }
}

impl rt::Destroy for ExponentiateNoneBaselineAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ExponentiateNoneBaselineAssembler) {
        ExponentiateNoneBaselineAssembler::destroy(&*this)
    }
}

impl Generate {
    pub unsafe fn Exponentiate_Number_Baseline(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = ExponentiateNumberBaselineAssembler::construct(state));
        state.set_initial_debug_information(
            c"Exponentiate_Number_Baseline".p(),
            c"../../src/builtins/builtins-number-gen.cc".p(),
            695,
        );
        assembler.emit_builtin_prolog(builtin::Exponentiate_Number_Baseline);
        assembler.generate_exponentiate_number_baseline_impl();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExponentiateNumberBaselineAssembler {
    pub base: CodeStubAssembler,
}

rt::derives!(ExponentiateNumberBaselineAssembler, base: CodeStubAssembler);

impl ExponentiateNumberBaselineAssembler {
    pub unsafe fn generate_exponentiate_number_baseline_impl(&self) {
        let lhs = self.parameter(
            BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices::Left,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_13_VALUE.p() }),
        );
        let rhs = self.parameter(
            BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices::Right,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1429_VALUE.p() }),
        );
        let feedback_offset =
            self.unchecked_parameter(BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices::FeedbackOffset);
        self.generate_number_binary_op(
            Operation::Exponentiate,
            lhs,
            rhs,
            feedback_offset,
            builtin::ExponentiateAndTryPatchCode,
        );
    }

    #[inline]
    pub unsafe fn destroy(&self) { CodeStubAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) { CodeStubAssembler::construct(self, state); }

    #[inline]
    pub unsafe fn parameter(
        &self,
        index: BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Object> {
        CodeAssembler::parameter::<Object>(self, index as i32, loc)
    }

    #[inline]
    pub unsafe fn unchecked_parameter(
        &self,
        index: BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices,
    ) -> TNode<UintPtrT> {
        CodeAssembler::unchecked_parameter::<UintPtrT>(self, index as i32)
    }
}

impl rt::Destroy for ExponentiateNumberBaselineAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ExponentiateNumberBaselineAssembler) {
        ExponentiateNumberBaselineAssembler::destroy(&*this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitwiseOrAndTryPatchCodeAssembler {
    pub base: CodeStubAssembler,
}

rt::derives!(BitwiseOrAndTryPatchCodeAssembler, base: CodeStubAssembler);

impl BitwiseOrAndTryPatchCodeAssembler {
    pub unsafe fn generate_bitwise_or_and_try_patch_code_impl(&self) {
        let lhs = self.parameter(
            BinaryOpAndTryPatchCodeDescriptorParameterIndices::Left,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_494_VALUE.p() }),
        );
        let rhs = self.parameter(
            BinaryOpAndTryPatchCodeDescriptorParameterIndices::Right,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_494_VALUE.p() }),
        );
        let current_feedback =
            self.unchecked_parameter::<Int32T>(BinaryOpAndTryPatchCodeDescriptorParameterIndices::CurrentFeedback);
        let feedback_offset =
            self.unchecked_parameter::<UintPtrT>(BinaryOpAndTryPatchCodeDescriptorParameterIndices::FeedbackOffset);
        self.generate_binary_op_and_try_patch_code(Operation::BitwiseOr, lhs, rhs, current_feedback, feedback_offset);
    }

    #[inline]
    pub unsafe fn destroy(&self) { CodeStubAssembler::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitwiseOrNoneBaselineAssembler {
    pub base: CodeStubAssembler,
}

rt::derives!(BitwiseOrNoneBaselineAssembler, base: CodeStubAssembler);

impl BitwiseOrNoneBaselineAssembler {
    pub unsafe fn generate_bitwise_or_none_baseline_impl(&self) {
        let lhs = self.parameter(
            BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices::Left,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_725_VALUE.p() }),
        );
        let rhs = self.parameter(
            BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices::Right,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_725_VALUE.p() }),
        );
        let feedback_offset =
            self.unchecked_parameter(BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices::FeedbackOffset);
        self.tail_call_builtin_with_4_args::<Object, Object, Int32T, UintPtrT>(
            builtin::BitwiseOrAndTryPatchCode,
            TNode::from_t_node_context(self.load_context_from_baseline()),
            lhs,
            rhs,
            self.int32_constant(BinaryOperationFeedbackTypeIndex::None as i32),
            feedback_offset,
        );
    }

    #[inline]
    pub unsafe fn destroy(&self) { CodeStubAssembler::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitwiseOrSignedSmallBaselineAssembler {
    pub base: CodeStubAssembler,
}

rt::derives!(BitwiseOrSignedSmallBaselineAssembler, base: CodeStubAssembler);

impl BitwiseOrSignedSmallBaselineAssembler {
    pub unsafe fn generate_bitwise_or_signed_small_baseline_impl(&self) {
        let lhs = self.parameter(
            BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices::Left,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_419_VALUE.p() }),
        );
        let rhs = self.parameter(
            BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices::Right,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_419_VALUE.p() }),
        );
        let feedback_offset =
            self.unchecked_parameter(BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices::FeedbackOffset);
        self.generate_smi_binary_op(Operation::BitwiseOr, lhs, rhs, feedback_offset, builtin::BitwiseOrAndTryPatchCode);
    }

    #[inline]
    pub unsafe fn destroy(&self) { CodeStubAssembler::destroy(self); }
}

impl Generate {
    pub unsafe fn BitwiseOrAndTryPatchCode(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = BitwiseOrAndTryPatchCodeAssembler::construct(state));
        state.set_initial_debug_information(
            c"BitwiseOrAndTryPatchCode".p(),
            c"../../src/builtins/builtins-number-gen.cc".p(),
            736,
        );
        assembler.emit_builtin_prolog(builtin::BitwiseOrAndTryPatchCode);
        assembler.generate_bitwise_or_and_try_patch_code_impl();
    }

    pub unsafe fn BitwiseOr_None_Baseline(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = BitwiseOrNoneBaselineAssembler::construct(state));
        state.set_initial_debug_information(
            c"BitwiseOr_None_Baseline".p(),
            c"../../src/builtins/builtins-number-gen.cc".p(),
            736,
        );
        assembler.emit_builtin_prolog(builtin::BitwiseOr_None_Baseline);
        assembler.generate_bitwise_or_none_baseline_impl();
    }

    pub unsafe fn BitwiseOr_SignedSmall_Baseline(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = BitwiseOrSignedSmallBaselineAssembler::construct(state));
        state.set_initial_debug_information(
            c"BitwiseOr_SignedSmall_Baseline".p(),
            c"../../src/builtins/builtins-number-gen.cc".p(),
            736,
        );
        assembler.emit_builtin_prolog(builtin::BitwiseOr_SignedSmall_Baseline);
        assembler.generate_bitwise_or_signed_small_baseline_impl();
    }
}

impl BitwiseOrAndTryPatchCodeAssembler {
    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) { CodeStubAssembler::construct(self, state); }

    #[inline]
    pub unsafe fn parameter(
        &self,
        index: BinaryOpAndTryPatchCodeDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Object> {
        CodeAssembler::parameter::<Object>(self, index as i32, loc)
    }

    #[inline]
    pub unsafe fn unchecked_parameter<T: Copy>(
        &self,
        index: BinaryOpAndTryPatchCodeDescriptorParameterIndices,
    ) -> TNode<T> {
        CodeAssembler::unchecked_parameter::<T>(self, index as i32)
    }
}

impl BitwiseOrNoneBaselineAssembler {
    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) { CodeStubAssembler::construct(self, state); }

    #[inline]
    pub unsafe fn parameter(
        &self,
        index: BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Object> {
        CodeAssembler::parameter::<Object>(self, index as i32, loc)
    }

    #[inline]
    pub unsafe fn unchecked_parameter(
        &self,
        index: BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices,
    ) -> TNode<UintPtrT> {
        CodeAssembler::unchecked_parameter::<UintPtrT>(self, index as i32)
    }
}

impl BitwiseOrSignedSmallBaselineAssembler {
    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) { CodeStubAssembler::construct(self, state); }

    #[inline]
    pub unsafe fn parameter(
        &self,
        index: BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Object> {
        CodeAssembler::parameter::<Object>(self, index as i32, loc)
    }

    #[inline]
    pub unsafe fn unchecked_parameter(
        &self,
        index: BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices,
    ) -> TNode<UintPtrT> {
        CodeAssembler::unchecked_parameter::<UintPtrT>(self, index as i32)
    }
}

impl rt::Destroy for BitwiseOrAndTryPatchCodeAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut BitwiseOrAndTryPatchCodeAssembler) {
        BitwiseOrAndTryPatchCodeAssembler::destroy(&*this)
    }
}

impl rt::Destroy for BitwiseOrNoneBaselineAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut BitwiseOrNoneBaselineAssembler) { BitwiseOrNoneBaselineAssembler::destroy(&*this) }
}

impl rt::Destroy for BitwiseOrSignedSmallBaselineAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut BitwiseOrSignedSmallBaselineAssembler) {
        BitwiseOrSignedSmallBaselineAssembler::destroy(&*this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitwiseXorAndTryPatchCodeAssembler {
    pub base: CodeStubAssembler,
}

rt::derives!(BitwiseXorAndTryPatchCodeAssembler, base: CodeStubAssembler);

impl BitwiseXorAndTryPatchCodeAssembler {
    pub unsafe fn generate_bitwise_xor_and_try_patch_code_impl(&self) {
        let lhs = self.parameter(
            BinaryOpAndTryPatchCodeDescriptorParameterIndices::Left,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_2106_VALUE.p() }),
        );
        let rhs = self.parameter(
            BinaryOpAndTryPatchCodeDescriptorParameterIndices::Right,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_2106_VALUE.p() }),
        );
        let current_feedback =
            self.unchecked_parameter::<Int32T>(BinaryOpAndTryPatchCodeDescriptorParameterIndices::CurrentFeedback);
        let feedback_offset =
            self.unchecked_parameter::<UintPtrT>(BinaryOpAndTryPatchCodeDescriptorParameterIndices::FeedbackOffset);
        self.generate_binary_op_and_try_patch_code(Operation::BitwiseXor, lhs, rhs, current_feedback, feedback_offset);
    }

    #[inline]
    pub unsafe fn destroy(&self) { CodeStubAssembler::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitwiseXorNoneBaselineAssembler {
    pub base: CodeStubAssembler,
}

rt::derives!(BitwiseXorNoneBaselineAssembler, base: CodeStubAssembler);

impl BitwiseXorNoneBaselineAssembler {
    pub unsafe fn generate_bitwise_xor_none_baseline_impl(&self) {
        let lhs = self.parameter(
            BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices::Left,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1300_VALUE.p() }),
        );
        let rhs = self.parameter(
            BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices::Right,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1300_VALUE.p() }),
        );
        let feedback_offset =
            self.unchecked_parameter(BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices::FeedbackOffset);
        self.tail_call_builtin_with_4_args::<Object, Object, Int32T, UintPtrT>(
            builtin::BitwiseXorAndTryPatchCode,
            TNode::from_t_node_context(self.load_context_from_baseline()),
            lhs,
            rhs,
            self.int32_constant(BinaryOperationFeedbackTypeIndex::None as i32),
            feedback_offset,
        );
    }

    #[inline]
    pub unsafe fn destroy(&self) { CodeStubAssembler::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitwiseXorSignedSmallBaselineAssembler {
    pub base: CodeStubAssembler,
}

rt::derives!(BitwiseXorSignedSmallBaselineAssembler, base: CodeStubAssembler);

impl BitwiseXorSignedSmallBaselineAssembler {
    pub unsafe fn generate_bitwise_xor_signed_small_baseline_impl(&self) {
        let lhs = self.parameter(
            BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices::Left,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1377_VALUE.p() }),
        );
        let rhs = self.parameter(
            BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices::Right,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1377_VALUE.p() }),
        );
        let feedback_offset =
            self.unchecked_parameter(BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices::FeedbackOffset);
        self.generate_smi_binary_op(
            Operation::BitwiseXor,
            lhs,
            rhs,
            feedback_offset,
            builtin::BitwiseXorAndTryPatchCode,
        );
    }

    #[inline]
    pub unsafe fn destroy(&self) { CodeStubAssembler::destroy(self); }
}

impl Generate {
    pub unsafe fn BitwiseXorAndTryPatchCode(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = BitwiseXorAndTryPatchCodeAssembler::construct(state));
        state.set_initial_debug_information(
            c"BitwiseXorAndTryPatchCode".p(),
            c"../../src/builtins/builtins-number-gen.cc".p(),
            737,
        );
        assembler.emit_builtin_prolog(builtin::BitwiseXorAndTryPatchCode);
        assembler.generate_bitwise_xor_and_try_patch_code_impl();
    }

    pub unsafe fn BitwiseXor_None_Baseline(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = BitwiseXorNoneBaselineAssembler::construct(state));
        state.set_initial_debug_information(
            c"BitwiseXor_None_Baseline".p(),
            c"../../src/builtins/builtins-number-gen.cc".p(),
            737,
        );
        assembler.emit_builtin_prolog(builtin::BitwiseXor_None_Baseline);
        assembler.generate_bitwise_xor_none_baseline_impl();
    }

    pub unsafe fn BitwiseXor_SignedSmall_Baseline(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = BitwiseXorSignedSmallBaselineAssembler::construct(state));
        state.set_initial_debug_information(
            c"BitwiseXor_SignedSmall_Baseline".p(),
            c"../../src/builtins/builtins-number-gen.cc".p(),
            737,
        );
        assembler.emit_builtin_prolog(builtin::BitwiseXor_SignedSmall_Baseline);
        assembler.generate_bitwise_xor_signed_small_baseline_impl();
    }
}

impl BitwiseXorAndTryPatchCodeAssembler {
    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) { CodeStubAssembler::construct(self, state); }

    #[inline]
    pub unsafe fn parameter(
        &self,
        index: BinaryOpAndTryPatchCodeDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Object> {
        CodeAssembler::parameter::<Object>(self, index as i32, loc)
    }

    #[inline]
    pub unsafe fn unchecked_parameter<T: Copy>(
        &self,
        index: BinaryOpAndTryPatchCodeDescriptorParameterIndices,
    ) -> TNode<T> {
        CodeAssembler::unchecked_parameter::<T>(self, index as i32)
    }
}

impl BitwiseXorNoneBaselineAssembler {
    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) { CodeStubAssembler::construct(self, state); }

    #[inline]
    pub unsafe fn parameter(
        &self,
        index: BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Object> {
        CodeAssembler::parameter::<Object>(self, index as i32, loc)
    }

    #[inline]
    pub unsafe fn unchecked_parameter(
        &self,
        index: BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices,
    ) -> TNode<UintPtrT> {
        CodeAssembler::unchecked_parameter::<UintPtrT>(self, index as i32)
    }
}

impl BitwiseXorSignedSmallBaselineAssembler {
    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) { CodeStubAssembler::construct(self, state); }

    #[inline]
    pub unsafe fn parameter(
        &self,
        index: BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Object> {
        CodeAssembler::parameter::<Object>(self, index as i32, loc)
    }

    #[inline]
    pub unsafe fn unchecked_parameter(
        &self,
        index: BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices,
    ) -> TNode<UintPtrT> {
        CodeAssembler::unchecked_parameter::<UintPtrT>(self, index as i32)
    }
}

impl rt::Destroy for BitwiseXorAndTryPatchCodeAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut BitwiseXorAndTryPatchCodeAssembler) {
        BitwiseXorAndTryPatchCodeAssembler::destroy(&*this)
    }
}

impl rt::Destroy for BitwiseXorNoneBaselineAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut BitwiseXorNoneBaselineAssembler) { BitwiseXorNoneBaselineAssembler::destroy(&*this) }
}

impl rt::Destroy for BitwiseXorSignedSmallBaselineAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut BitwiseXorSignedSmallBaselineAssembler) {
        BitwiseXorSignedSmallBaselineAssembler::destroy(&*this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitwiseAndAndTryPatchCodeAssembler {
    pub base: CodeStubAssembler,
}

rt::derives!(BitwiseAndAndTryPatchCodeAssembler, base: CodeStubAssembler);

impl BitwiseAndAndTryPatchCodeAssembler {
    pub unsafe fn generate_bitwise_and_and_try_patch_code_impl(&self) {
        let lhs = self.parameter(
            BinaryOpAndTryPatchCodeDescriptorParameterIndices::Left,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1444_VALUE.p() }),
        );
        let rhs = self.parameter(
            BinaryOpAndTryPatchCodeDescriptorParameterIndices::Right,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1444_VALUE.p() }),
        );
        let current_feedback =
            self.unchecked_parameter::<Int32T>(BinaryOpAndTryPatchCodeDescriptorParameterIndices::CurrentFeedback);
        let feedback_offset =
            self.unchecked_parameter::<UintPtrT>(BinaryOpAndTryPatchCodeDescriptorParameterIndices::FeedbackOffset);
        self.generate_binary_op_and_try_patch_code(Operation::BitwiseAnd, lhs, rhs, current_feedback, feedback_offset);
    }

    #[inline]
    pub unsafe fn destroy(&self) { CodeStubAssembler::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitwiseAndNoneBaselineAssembler {
    pub base: CodeStubAssembler,
}

rt::derives!(BitwiseAndNoneBaselineAssembler, base: CodeStubAssembler);

impl BitwiseAndNoneBaselineAssembler {
    pub unsafe fn generate_bitwise_and_none_baseline_impl(&self) {
        let lhs = self.parameter(
            BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices::Left,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_224_VALUE.p() }),
        );
        let rhs = self.parameter(
            BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices::Right,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_224_VALUE.p() }),
        );
        let feedback_offset =
            self.unchecked_parameter(BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices::FeedbackOffset);
        self.tail_call_builtin_with_4_args::<Object, Object, Int32T, UintPtrT>(
            builtin::BitwiseAndAndTryPatchCode,
            TNode::from_t_node_context(self.load_context_from_baseline()),
            lhs,
            rhs,
            self.int32_constant(BinaryOperationFeedbackTypeIndex::None as i32),
            feedback_offset,
        );
    }

    #[inline]
    pub unsafe fn destroy(&self) { CodeStubAssembler::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitwiseAndSignedSmallBaselineAssembler {
    pub base: CodeStubAssembler,
}

rt::derives!(BitwiseAndSignedSmallBaselineAssembler, base: CodeStubAssembler);

impl BitwiseAndSignedSmallBaselineAssembler {
    pub unsafe fn generate_bitwise_and_signed_small_baseline_impl(&self) {
        let lhs = self.parameter(
            BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices::Left,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_257_VALUE.p() }),
        );
        let rhs = self.parameter(
            BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices::Right,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_257_VALUE.p() }),
        );
        let feedback_offset =
            self.unchecked_parameter(BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices::FeedbackOffset);
        self.generate_smi_binary_op(
            Operation::BitwiseAnd,
            lhs,
            rhs,
            feedback_offset,
            builtin::BitwiseAndAndTryPatchCode,
        );
    }

    #[inline]
    pub unsafe fn destroy(&self) { CodeStubAssembler::destroy(self); }
}

impl Generate {
    pub unsafe fn BitwiseAndAndTryPatchCode(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = BitwiseAndAndTryPatchCodeAssembler::construct(state));
        state.set_initial_debug_information(
            c"BitwiseAndAndTryPatchCode".p(),
            c"../../src/builtins/builtins-number-gen.cc".p(),
            738,
        );
        assembler.emit_builtin_prolog(builtin::BitwiseAndAndTryPatchCode);
        assembler.generate_bitwise_and_and_try_patch_code_impl();
    }

    pub unsafe fn BitwiseAnd_None_Baseline(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = BitwiseAndNoneBaselineAssembler::construct(state));
        state.set_initial_debug_information(
            c"BitwiseAnd_None_Baseline".p(),
            c"../../src/builtins/builtins-number-gen.cc".p(),
            738,
        );
        assembler.emit_builtin_prolog(builtin::BitwiseAnd_None_Baseline);
        assembler.generate_bitwise_and_none_baseline_impl();
    }

    pub unsafe fn BitwiseAnd_SignedSmall_Baseline(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = BitwiseAndSignedSmallBaselineAssembler::construct(state));
        state.set_initial_debug_information(
            c"BitwiseAnd_SignedSmall_Baseline".p(),
            c"../../src/builtins/builtins-number-gen.cc".p(),
            738,
        );
        assembler.emit_builtin_prolog(builtin::BitwiseAnd_SignedSmall_Baseline);
        assembler.generate_bitwise_and_signed_small_baseline_impl();
    }
}

impl BitwiseAndAndTryPatchCodeAssembler {
    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) { CodeStubAssembler::construct(self, state); }

    #[inline]
    pub unsafe fn parameter(
        &self,
        index: BinaryOpAndTryPatchCodeDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Object> {
        CodeAssembler::parameter::<Object>(self, index as i32, loc)
    }

    #[inline]
    pub unsafe fn unchecked_parameter<T: Copy>(
        &self,
        index: BinaryOpAndTryPatchCodeDescriptorParameterIndices,
    ) -> TNode<T> {
        CodeAssembler::unchecked_parameter::<T>(self, index as i32)
    }
}

impl BitwiseAndNoneBaselineAssembler {
    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) { CodeStubAssembler::construct(self, state); }

    #[inline]
    pub unsafe fn parameter(
        &self,
        index: BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Object> {
        CodeAssembler::parameter::<Object>(self, index as i32, loc)
    }

    #[inline]
    pub unsafe fn unchecked_parameter(
        &self,
        index: BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices,
    ) -> TNode<UintPtrT> {
        CodeAssembler::unchecked_parameter::<UintPtrT>(self, index as i32)
    }
}

impl BitwiseAndSignedSmallBaselineAssembler {
    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) { CodeStubAssembler::construct(self, state); }

    #[inline]
    pub unsafe fn parameter(
        &self,
        index: BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Object> {
        CodeAssembler::parameter::<Object>(self, index as i32, loc)
    }

    #[inline]
    pub unsafe fn unchecked_parameter(
        &self,
        index: BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices,
    ) -> TNode<UintPtrT> {
        CodeAssembler::unchecked_parameter::<UintPtrT>(self, index as i32)
    }
}

impl rt::Destroy for BitwiseAndAndTryPatchCodeAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut BitwiseAndAndTryPatchCodeAssembler) {
        BitwiseAndAndTryPatchCodeAssembler::destroy(&*this)
    }
}

impl rt::Destroy for BitwiseAndNoneBaselineAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut BitwiseAndNoneBaselineAssembler) { BitwiseAndNoneBaselineAssembler::destroy(&*this) }
}

impl rt::Destroy for BitwiseAndSignedSmallBaselineAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut BitwiseAndSignedSmallBaselineAssembler) {
        BitwiseAndSignedSmallBaselineAssembler::destroy(&*this)
    }
}

impl Generate {
    pub unsafe fn ShiftLeftAndTryPatchCode(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = ShiftLeftAndTryPatchCodeAssembler::construct(state));
        state.set_initial_debug_information(
            c"ShiftLeftAndTryPatchCode".p(),
            c"../../src/builtins/builtins-number-gen.cc".p(),
            739,
        );
        assembler.emit_builtin_prolog(builtin::ShiftLeftAndTryPatchCode);
        assembler.generate_shift_left_and_try_patch_code_impl();
    }

    pub unsafe fn ShiftLeft_None_Baseline(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = ShiftLeftNoneBaselineAssembler::construct(state));
        state.set_initial_debug_information(
            c"ShiftLeft_None_Baseline".p(),
            c"../../src/builtins/builtins-number-gen.cc".p(),
            739,
        );
        assembler.emit_builtin_prolog(builtin::ShiftLeft_None_Baseline);
        assembler.generate_shift_left_none_baseline_impl();
    }

    pub unsafe fn ShiftLeft_SignedSmall_Baseline(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = ShiftLeftSignedSmallBaselineAssembler::construct(state));
        state.set_initial_debug_information(
            c"ShiftLeft_SignedSmall_Baseline".p(),
            c"../../src/builtins/builtins-number-gen.cc".p(),
            739,
        );
        assembler.emit_builtin_prolog(builtin::ShiftLeft_SignedSmall_Baseline);
        assembler.generate_shift_left_signed_small_baseline_impl();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ShiftLeftAndTryPatchCodeAssembler {
    pub base: CodeStubAssembler,
}

rt::derives!(ShiftLeftAndTryPatchCodeAssembler, base: CodeStubAssembler);

impl ShiftLeftAndTryPatchCodeAssembler {
    pub unsafe fn generate_shift_left_and_try_patch_code_impl(&self) {
        let lhs = self.parameter(
            BinaryOpAndTryPatchCodeDescriptorParameterIndices::Left,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1420_VALUE.p() }),
        );
        let rhs = self.parameter(
            BinaryOpAndTryPatchCodeDescriptorParameterIndices::Right,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1420_VALUE.p() }),
        );
        let current_feedback =
            self.unchecked_parameter::<Int32T>(BinaryOpAndTryPatchCodeDescriptorParameterIndices::CurrentFeedback);
        let feedback_offset =
            self.unchecked_parameter::<UintPtrT>(BinaryOpAndTryPatchCodeDescriptorParameterIndices::FeedbackOffset);
        self.generate_binary_op_and_try_patch_code(Operation::ShiftLeft, lhs, rhs, current_feedback, feedback_offset);
    }

    #[inline]
    pub unsafe fn destroy(&self) { CodeStubAssembler::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ShiftLeftNoneBaselineAssembler {
    pub base: CodeStubAssembler,
}

rt::derives!(ShiftLeftNoneBaselineAssembler, base: CodeStubAssembler);

impl ShiftLeftNoneBaselineAssembler {
    pub unsafe fn generate_shift_left_none_baseline_impl(&self) {
        let lhs = self.parameter(
            BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices::Left,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1293_VALUE.p() }),
        );
        let rhs = self.parameter(
            BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices::Right,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1293_VALUE.p() }),
        );
        let feedback_offset =
            self.unchecked_parameter(BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices::FeedbackOffset);
        self.tail_call_builtin_with_4_args::<Object, Object, Int32T, UintPtrT>(
            builtin::ShiftLeftAndTryPatchCode,
            TNode::from_t_node_context(self.load_context_from_baseline()),
            lhs,
            rhs,
            self.int32_constant(BinaryOperationFeedbackTypeIndex::None as i32),
            feedback_offset,
        );
    }

    #[inline]
    pub unsafe fn destroy(&self) { CodeStubAssembler::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ShiftLeftSignedSmallBaselineAssembler {
    pub base: CodeStubAssembler,
}

rt::derives!(ShiftLeftSignedSmallBaselineAssembler, base: CodeStubAssembler);

impl ShiftLeftSignedSmallBaselineAssembler {
    pub unsafe fn generate_shift_left_signed_small_baseline_impl(&self) {
        let lhs = self.parameter(
            BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices::Left,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_260_VALUE.p() }),
        );
        let rhs = self.parameter(
            BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices::Right,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_260_VALUE.p() }),
        );
        let feedback_offset =
            self.unchecked_parameter(BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices::FeedbackOffset);
        self.generate_smi_binary_op(Operation::ShiftLeft, lhs, rhs, feedback_offset, builtin::ShiftLeftAndTryPatchCode);
    }

    #[inline]
    pub unsafe fn destroy(&self) { CodeStubAssembler::destroy(self); }
}

impl ShiftLeftAndTryPatchCodeAssembler {
    #[inline]
    pub unsafe fn parameter(
        &self,
        index: BinaryOpAndTryPatchCodeDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Object> {
        CodeAssembler::parameter::<Object>(self, index as i32, loc)
    }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) { CodeStubAssembler::construct(self, state); }

    #[inline]
    pub unsafe fn unchecked_parameter<T: Copy>(
        &self,
        index: BinaryOpAndTryPatchCodeDescriptorParameterIndices,
    ) -> TNode<T> {
        CodeAssembler::unchecked_parameter::<T>(self, index as i32)
    }
}

impl ShiftLeftNoneBaselineAssembler {
    #[inline]
    pub unsafe fn parameter(
        &self,
        index: BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Object> {
        CodeAssembler::parameter::<Object>(self, index as i32, loc)
    }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) { CodeStubAssembler::construct(self, state); }

    #[inline]
    pub unsafe fn unchecked_parameter(
        &self,
        index: BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices,
    ) -> TNode<UintPtrT> {
        CodeAssembler::unchecked_parameter::<UintPtrT>(self, index as i32)
    }
}

impl ShiftLeftSignedSmallBaselineAssembler {
    #[inline]
    pub unsafe fn parameter(
        &self,
        index: BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Object> {
        CodeAssembler::parameter::<Object>(self, index as i32, loc)
    }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) { CodeStubAssembler::construct(self, state); }

    #[inline]
    pub unsafe fn unchecked_parameter(
        &self,
        index: BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices,
    ) -> TNode<UintPtrT> {
        CodeAssembler::unchecked_parameter::<UintPtrT>(self, index as i32)
    }
}

impl rt::Destroy for ShiftLeftAndTryPatchCodeAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ShiftLeftAndTryPatchCodeAssembler) {
        ShiftLeftAndTryPatchCodeAssembler::destroy(&*this)
    }
}

impl rt::Destroy for ShiftLeftNoneBaselineAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ShiftLeftNoneBaselineAssembler) { ShiftLeftNoneBaselineAssembler::destroy(&*this) }
}

impl rt::Destroy for ShiftLeftSignedSmallBaselineAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ShiftLeftSignedSmallBaselineAssembler) {
        ShiftLeftSignedSmallBaselineAssembler::destroy(&*this)
    }
}

impl Generate {
    pub unsafe fn ShiftRightAndTryPatchCode(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = ShiftRightAndTryPatchCodeAssembler::construct(state));
        state.set_initial_debug_information(
            c"ShiftRightAndTryPatchCode".p(),
            c"../../src/builtins/builtins-number-gen.cc".p(),
            740,
        );
        assembler.emit_builtin_prolog(builtin::ShiftRightAndTryPatchCode);
        assembler.generate_shift_right_and_try_patch_code_impl();
    }

    pub unsafe fn ShiftRight_None_Baseline(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = ShiftRightNoneBaselineAssembler::construct(state));
        state.set_initial_debug_information(
            c"ShiftRight_None_Baseline".p(),
            c"../../src/builtins/builtins-number-gen.cc".p(),
            740,
        );
        assembler.emit_builtin_prolog(builtin::ShiftRight_None_Baseline);
        assembler.generate_shift_right_none_baseline_impl();
    }

    pub unsafe fn ShiftRight_SignedSmall_Baseline(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = ShiftRightSignedSmallBaselineAssembler::construct(state));
        state.set_initial_debug_information(
            c"ShiftRight_SignedSmall_Baseline".p(),
            c"../../src/builtins/builtins-number-gen.cc".p(),
            740,
        );
        assembler.emit_builtin_prolog(builtin::ShiftRight_SignedSmall_Baseline);
        assembler.generate_shift_right_signed_small_baseline_impl();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ShiftRightAndTryPatchCodeAssembler {
    pub base: CodeStubAssembler,
}

rt::derives!(ShiftRightAndTryPatchCodeAssembler, base: CodeStubAssembler);

impl ShiftRightAndTryPatchCodeAssembler {
    pub unsafe fn generate_shift_right_and_try_patch_code_impl(&self) {
        let lhs = self.parameter(
            BinaryOpAndTryPatchCodeDescriptorParameterIndices::Left,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_818_VALUE.p() }),
        );
        let rhs = self.parameter(
            BinaryOpAndTryPatchCodeDescriptorParameterIndices::Right,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_818_VALUE.p() }),
        );
        let current_feedback =
            self.unchecked_parameter::<Int32T>(BinaryOpAndTryPatchCodeDescriptorParameterIndices::CurrentFeedback);
        let feedback_offset =
            self.unchecked_parameter::<UintPtrT>(BinaryOpAndTryPatchCodeDescriptorParameterIndices::FeedbackOffset);
        self.generate_binary_op_and_try_patch_code(Operation::ShiftRight, lhs, rhs, current_feedback, feedback_offset);
    }

    #[inline]
    pub unsafe fn destroy(&self) { CodeStubAssembler::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ShiftRightNoneBaselineAssembler {
    pub base: CodeStubAssembler,
}

rt::derives!(ShiftRightNoneBaselineAssembler, base: CodeStubAssembler);

impl ShiftRightNoneBaselineAssembler {
    pub unsafe fn generate_shift_right_none_baseline_impl(&self) {
        let lhs = self.parameter(
            BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices::Left,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1061_VALUE.p() }),
        );
        let rhs = self.parameter(
            BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices::Right,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1061_VALUE.p() }),
        );
        let feedback_offset =
            self.unchecked_parameter(BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices::FeedbackOffset);
        self.tail_call_builtin_with_4_args::<Object, Object, Int32T, UintPtrT>(
            builtin::ShiftRightAndTryPatchCode,
            TNode::from_t_node_context(self.load_context_from_baseline()),
            lhs,
            rhs,
            self.int32_constant(BinaryOperationFeedbackTypeIndex::None as i32),
            feedback_offset,
        );
    }

    #[inline]
    pub unsafe fn destroy(&self) { CodeStubAssembler::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ShiftRightSignedSmallBaselineAssembler {
    pub base: CodeStubAssembler,
}

rt::derives!(ShiftRightSignedSmallBaselineAssembler, base: CodeStubAssembler);

impl ShiftRightSignedSmallBaselineAssembler {
    pub unsafe fn generate_shift_right_signed_small_baseline_impl(&self) {
        let lhs = self.parameter(
            BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices::Left,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1515_VALUE.p() }),
        );
        let rhs = self.parameter(
            BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices::Right,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1515_VALUE.p() }),
        );
        let feedback_offset =
            self.unchecked_parameter(BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices::FeedbackOffset);
        self.generate_smi_binary_op(
            Operation::ShiftRight,
            lhs,
            rhs,
            feedback_offset,
            builtin::ShiftRightAndTryPatchCode,
        );
    }

    #[inline]
    pub unsafe fn destroy(&self) { CodeStubAssembler::destroy(self); }
}

impl ShiftRightAndTryPatchCodeAssembler {
    #[inline]
    pub unsafe fn parameter(
        &self,
        index: BinaryOpAndTryPatchCodeDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Object> {
        CodeAssembler::parameter::<Object>(self, index as i32, loc)
    }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) { CodeStubAssembler::construct(self, state); }

    #[inline]
    pub unsafe fn unchecked_parameter<T: Copy>(
        &self,
        index: BinaryOpAndTryPatchCodeDescriptorParameterIndices,
    ) -> TNode<T> {
        CodeAssembler::unchecked_parameter::<T>(self, index as i32)
    }
}

impl ShiftRightNoneBaselineAssembler {
    #[inline]
    pub unsafe fn parameter(
        &self,
        index: BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Object> {
        CodeAssembler::parameter::<Object>(self, index as i32, loc)
    }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) { CodeStubAssembler::construct(self, state); }

    #[inline]
    pub unsafe fn unchecked_parameter(
        &self,
        index: BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices,
    ) -> TNode<UintPtrT> {
        CodeAssembler::unchecked_parameter::<UintPtrT>(self, index as i32)
    }
}

impl ShiftRightSignedSmallBaselineAssembler {
    #[inline]
    pub unsafe fn parameter(
        &self,
        index: BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Object> {
        CodeAssembler::parameter::<Object>(self, index as i32, loc)
    }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) { CodeStubAssembler::construct(self, state); }

    #[inline]
    pub unsafe fn unchecked_parameter(
        &self,
        index: BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices,
    ) -> TNode<UintPtrT> {
        CodeAssembler::unchecked_parameter::<UintPtrT>(self, index as i32)
    }
}

impl rt::Destroy for ShiftRightAndTryPatchCodeAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ShiftRightAndTryPatchCodeAssembler) {
        ShiftRightAndTryPatchCodeAssembler::destroy(&*this)
    }
}

impl rt::Destroy for ShiftRightNoneBaselineAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ShiftRightNoneBaselineAssembler) { ShiftRightNoneBaselineAssembler::destroy(&*this) }
}

impl rt::Destroy for ShiftRightSignedSmallBaselineAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ShiftRightSignedSmallBaselineAssembler) {
        ShiftRightSignedSmallBaselineAssembler::destroy(&*this)
    }
}

impl Generate {
    pub unsafe fn ShiftRightLogicalAndTryPatchCode(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = ShiftRightLogicalAndTryPatchCodeAssembler::construct(state));
        state.set_initial_debug_information(
            c"ShiftRightLogicalAndTryPatchCode".p(),
            c"../../src/builtins/builtins-number-gen.cc".p(),
            741,
        );
        assembler.emit_builtin_prolog(builtin::ShiftRightLogicalAndTryPatchCode);
        assembler.generate_shift_right_logical_and_try_patch_code_impl();
    }

    pub unsafe fn ShiftRightLogical_None_Baseline(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = ShiftRightLogicalNoneBaselineAssembler::construct(state));
        state.set_initial_debug_information(
            c"ShiftRightLogical_None_Baseline".p(),
            c"../../src/builtins/builtins-number-gen.cc".p(),
            741,
        );
        assembler.emit_builtin_prolog(builtin::ShiftRightLogical_None_Baseline);
        assembler.generate_shift_right_logical_none_baseline_impl();
    }

    pub unsafe fn ShiftRightLogical_SignedSmall_Baseline(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = ShiftRightLogicalSignedSmallBaselineAssembler::construct(state));
        state.set_initial_debug_information(
            c"ShiftRightLogical_SignedSmall_Baseline".p(),
            c"../../src/builtins/builtins-number-gen.cc".p(),
            741,
        );
        assembler.emit_builtin_prolog(builtin::ShiftRightLogical_SignedSmall_Baseline);
        assembler.generate_shift_right_logical_signed_small_baseline_impl();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ShiftRightLogicalAndTryPatchCodeAssembler {
    pub base: CodeStubAssembler,
}

rt::derives!(ShiftRightLogicalAndTryPatchCodeAssembler, base: CodeStubAssembler);

impl ShiftRightLogicalAndTryPatchCodeAssembler {
    pub unsafe fn generate_shift_right_logical_and_try_patch_code_impl(&self) {
        let lhs = self.parameter(
            BinaryOpAndTryPatchCodeDescriptorParameterIndices::Left,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1945_VALUE.p() }),
        );
        let rhs = self.parameter(
            BinaryOpAndTryPatchCodeDescriptorParameterIndices::Right,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1945_VALUE.p() }),
        );
        let current_feedback =
            self.unchecked_parameter::<Int32T>(BinaryOpAndTryPatchCodeDescriptorParameterIndices::CurrentFeedback);
        let feedback_offset =
            self.unchecked_parameter::<UintPtrT>(BinaryOpAndTryPatchCodeDescriptorParameterIndices::FeedbackOffset);
        self.generate_binary_op_and_try_patch_code(
            Operation::ShiftRightLogical,
            lhs,
            rhs,
            current_feedback,
            feedback_offset,
        );
    }

    #[inline]
    pub unsafe fn destroy(&self) { CodeStubAssembler::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ShiftRightLogicalNoneBaselineAssembler {
    pub base: CodeStubAssembler,
}

rt::derives!(ShiftRightLogicalNoneBaselineAssembler, base: CodeStubAssembler);

impl ShiftRightLogicalNoneBaselineAssembler {
    pub unsafe fn generate_shift_right_logical_none_baseline_impl(&self) {
        let lhs = self.parameter(
            BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices::Left,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1262_VALUE.p() }),
        );
        let rhs = self.parameter(
            BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices::Right,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1262_VALUE.p() }),
        );
        let feedback_offset =
            self.unchecked_parameter(BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices::FeedbackOffset);
        self.tail_call_builtin_with_4_args::<Object, Object, Int32T, UintPtrT>(
            builtin::ShiftRightLogicalAndTryPatchCode,
            TNode::from_t_node_context(self.load_context_from_baseline()),
            lhs,
            rhs,
            self.int32_constant(BinaryOperationFeedbackTypeIndex::None as i32),
            feedback_offset,
        );
    }

    #[inline]
    pub unsafe fn destroy(&self) { CodeStubAssembler::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ShiftRightLogicalSignedSmallBaselineAssembler {
    pub base: CodeStubAssembler,
}

rt::derives!(ShiftRightLogicalSignedSmallBaselineAssembler, base: CodeStubAssembler);

impl ShiftRightLogicalSignedSmallBaselineAssembler {
    pub unsafe fn generate_shift_right_logical_signed_small_baseline_impl(&self) {
        let lhs = self.parameter(
            BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices::Left,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_796_VALUE.p() }),
        );
        let rhs = self.parameter(
            BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices::Right,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_796_VALUE.p() }),
        );
        let feedback_offset =
            self.unchecked_parameter(BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices::FeedbackOffset);
        self.generate_smi_binary_op(
            Operation::ShiftRightLogical,
            lhs,
            rhs,
            feedback_offset,
            builtin::ShiftRightLogicalAndTryPatchCode,
        );
    }

    #[inline]
    pub unsafe fn destroy(&self) { CodeStubAssembler::destroy(self); }
}

impl ShiftRightLogicalAndTryPatchCodeAssembler {
    #[inline]
    pub unsafe fn parameter(
        &self,
        index: BinaryOpAndTryPatchCodeDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Object> {
        CodeAssembler::parameter::<Object>(self, index as i32, loc)
    }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) { CodeStubAssembler::construct(self, state); }

    #[inline]
    pub unsafe fn unchecked_parameter<T: Copy>(
        &self,
        index: BinaryOpAndTryPatchCodeDescriptorParameterIndices,
    ) -> TNode<T> {
        CodeAssembler::unchecked_parameter::<T>(self, index as i32)
    }
}

impl ShiftRightLogicalNoneBaselineAssembler {
    #[inline]
    pub unsafe fn parameter(
        &self,
        index: BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Object> {
        CodeAssembler::parameter::<Object>(self, index as i32, loc)
    }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) { CodeStubAssembler::construct(self, state); }

    #[inline]
    pub unsafe fn unchecked_parameter(
        &self,
        index: BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices,
    ) -> TNode<UintPtrT> {
        CodeAssembler::unchecked_parameter::<UintPtrT>(self, index as i32)
    }
}

impl ShiftRightLogicalSignedSmallBaselineAssembler {
    #[inline]
    pub unsafe fn parameter(
        &self,
        index: BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Object> {
        CodeAssembler::parameter::<Object>(self, index as i32, loc)
    }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) { CodeStubAssembler::construct(self, state); }

    #[inline]
    pub unsafe fn unchecked_parameter(
        &self,
        index: BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices,
    ) -> TNode<UintPtrT> {
        CodeAssembler::unchecked_parameter::<UintPtrT>(self, index as i32)
    }
}

impl rt::Destroy for ShiftRightLogicalAndTryPatchCodeAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ShiftRightLogicalAndTryPatchCodeAssembler) {
        ShiftRightLogicalAndTryPatchCodeAssembler::destroy(&*this)
    }
}

impl rt::Destroy for ShiftRightLogicalNoneBaselineAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ShiftRightLogicalNoneBaselineAssembler) {
        ShiftRightLogicalNoneBaselineAssembler::destroy(&*this)
    }
}

impl rt::Destroy for ShiftRightLogicalSignedSmallBaselineAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ShiftRightLogicalSignedSmallBaselineAssembler) {
        ShiftRightLogicalSignedSmallBaselineAssembler::destroy(&*this)
    }
}
