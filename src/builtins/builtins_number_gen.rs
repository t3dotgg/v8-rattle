// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/builtins/builtins-number-gen.cc

use crate::builtin_definitions::builtin;
use crate::experimental::redline::commands::minimize_command;
use crate::experimental::redline::commands::selftest_selection::Call;
use crate::gen_::torque_generated::exported_macros_assembler::TorqueGeneratedExportedMacrosAssembler;
use crate::include::v8_source_location::SourceLocation;
use crate::lib::functional::{function_102, function_2, function_52};
use crate::lib::source_location::source_location;
use crate::src::builtins::builtins::Generate;
use crate::src::builtins::copies::lib::source_location::{
    SOURCE_LOCATION_IMPL_1002_VALUE, SOURCE_LOCATION_IMPL_1007_VALUE, SOURCE_LOCATION_IMPL_1014_VALUE,
    SOURCE_LOCATION_IMPL_101_VALUE, SOURCE_LOCATION_IMPL_1026_VALUE, SOURCE_LOCATION_IMPL_102_VALUE,
    SOURCE_LOCATION_IMPL_1050_VALUE, SOURCE_LOCATION_IMPL_1054_VALUE, SOURCE_LOCATION_IMPL_1065_VALUE,
    SOURCE_LOCATION_IMPL_1069_VALUE, SOURCE_LOCATION_IMPL_1072_VALUE, SOURCE_LOCATION_IMPL_1075_VALUE,
    SOURCE_LOCATION_IMPL_1078_VALUE, SOURCE_LOCATION_IMPL_1096_VALUE, SOURCE_LOCATION_IMPL_1097_VALUE,
    SOURCE_LOCATION_IMPL_1123_VALUE, SOURCE_LOCATION_IMPL_1132_VALUE, SOURCE_LOCATION_IMPL_1151_VALUE,
    SOURCE_LOCATION_IMPL_1170_VALUE, SOURCE_LOCATION_IMPL_1171_VALUE, SOURCE_LOCATION_IMPL_117_VALUE,
    SOURCE_LOCATION_IMPL_1184_VALUE, SOURCE_LOCATION_IMPL_1210_VALUE, SOURCE_LOCATION_IMPL_1256_VALUE,
    SOURCE_LOCATION_IMPL_1276_VALUE, SOURCE_LOCATION_IMPL_127_VALUE, SOURCE_LOCATION_IMPL_1309_VALUE,
    SOURCE_LOCATION_IMPL_130_VALUE, SOURCE_LOCATION_IMPL_1316_VALUE, SOURCE_LOCATION_IMPL_1317_VALUE,
    SOURCE_LOCATION_IMPL_1343_VALUE, SOURCE_LOCATION_IMPL_1353_VALUE, SOURCE_LOCATION_IMPL_1363_VALUE,
    SOURCE_LOCATION_IMPL_1371_VALUE, SOURCE_LOCATION_IMPL_1395_VALUE, SOURCE_LOCATION_IMPL_139_VALUE,
    SOURCE_LOCATION_IMPL_1406_VALUE, SOURCE_LOCATION_IMPL_1409_VALUE, SOURCE_LOCATION_IMPL_1412_VALUE,
    SOURCE_LOCATION_IMPL_1415_VALUE, SOURCE_LOCATION_IMPL_1426_VALUE, SOURCE_LOCATION_IMPL_1435_VALUE,
    SOURCE_LOCATION_IMPL_1440_VALUE, SOURCE_LOCATION_IMPL_1444_VALUE, SOURCE_LOCATION_IMPL_1446_VALUE,
    SOURCE_LOCATION_IMPL_1448_VALUE, SOURCE_LOCATION_IMPL_1459_VALUE, SOURCE_LOCATION_IMPL_1469_VALUE,
    SOURCE_LOCATION_IMPL_1472_VALUE, SOURCE_LOCATION_IMPL_1473_VALUE, SOURCE_LOCATION_IMPL_1477_VALUE,
    SOURCE_LOCATION_IMPL_148_VALUE, SOURCE_LOCATION_IMPL_1496_VALUE, SOURCE_LOCATION_IMPL_1498_VALUE,
    SOURCE_LOCATION_IMPL_1499_VALUE, SOURCE_LOCATION_IMPL_1506_VALUE, SOURCE_LOCATION_IMPL_1525_VALUE,
    SOURCE_LOCATION_IMPL_152_VALUE, SOURCE_LOCATION_IMPL_154_VALUE, SOURCE_LOCATION_IMPL_1575_VALUE,
    SOURCE_LOCATION_IMPL_1585_VALUE, SOURCE_LOCATION_IMPL_1605_VALUE, SOURCE_LOCATION_IMPL_1633_VALUE,
    SOURCE_LOCATION_IMPL_1637_VALUE, SOURCE_LOCATION_IMPL_1654_VALUE, SOURCE_LOCATION_IMPL_1662_VALUE,
    SOURCE_LOCATION_IMPL_1667_VALUE, SOURCE_LOCATION_IMPL_1679_VALUE, SOURCE_LOCATION_IMPL_1690_VALUE,
    SOURCE_LOCATION_IMPL_1699_VALUE, SOURCE_LOCATION_IMPL_1715_VALUE, SOURCE_LOCATION_IMPL_1752_VALUE,
    SOURCE_LOCATION_IMPL_1761_VALUE, SOURCE_LOCATION_IMPL_1762_VALUE, SOURCE_LOCATION_IMPL_176_VALUE,
    SOURCE_LOCATION_IMPL_1770_VALUE, SOURCE_LOCATION_IMPL_1786_VALUE, SOURCE_LOCATION_IMPL_1824_VALUE,
    SOURCE_LOCATION_IMPL_1829_VALUE, SOURCE_LOCATION_IMPL_1843_VALUE, SOURCE_LOCATION_IMPL_1847_VALUE,
    SOURCE_LOCATION_IMPL_1850_VALUE, SOURCE_LOCATION_IMPL_1867_VALUE, SOURCE_LOCATION_IMPL_1884_VALUE,
    SOURCE_LOCATION_IMPL_1887_VALUE, SOURCE_LOCATION_IMPL_1888_VALUE, SOURCE_LOCATION_IMPL_1891_VALUE,
    SOURCE_LOCATION_IMPL_1899_VALUE, SOURCE_LOCATION_IMPL_1900_VALUE, SOURCE_LOCATION_IMPL_1929_VALUE,
    SOURCE_LOCATION_IMPL_1933_VALUE, SOURCE_LOCATION_IMPL_1954_VALUE, SOURCE_LOCATION_IMPL_1964_VALUE,
    SOURCE_LOCATION_IMPL_1978_VALUE, SOURCE_LOCATION_IMPL_1984_VALUE, SOURCE_LOCATION_IMPL_1990_VALUE,
    SOURCE_LOCATION_IMPL_2012_VALUE, SOURCE_LOCATION_IMPL_2029_VALUE, SOURCE_LOCATION_IMPL_216_VALUE,
    SOURCE_LOCATION_IMPL_222_VALUE, SOURCE_LOCATION_IMPL_225_VALUE, SOURCE_LOCATION_IMPL_228_VALUE,
    SOURCE_LOCATION_IMPL_247_VALUE, SOURCE_LOCATION_IMPL_259_VALUE, SOURCE_LOCATION_IMPL_261_VALUE,
    SOURCE_LOCATION_IMPL_267_VALUE, SOURCE_LOCATION_IMPL_268_VALUE, SOURCE_LOCATION_IMPL_271_VALUE,
    SOURCE_LOCATION_IMPL_27_VALUE, SOURCE_LOCATION_IMPL_293_VALUE, SOURCE_LOCATION_IMPL_296_VALUE,
    SOURCE_LOCATION_IMPL_309_VALUE, SOURCE_LOCATION_IMPL_321_VALUE, SOURCE_LOCATION_IMPL_324_VALUE,
    SOURCE_LOCATION_IMPL_325_VALUE, SOURCE_LOCATION_IMPL_338_VALUE, SOURCE_LOCATION_IMPL_364_VALUE,
    SOURCE_LOCATION_IMPL_371_VALUE, SOURCE_LOCATION_IMPL_378_VALUE, SOURCE_LOCATION_IMPL_380_VALUE,
    SOURCE_LOCATION_IMPL_388_VALUE, SOURCE_LOCATION_IMPL_392_VALUE, SOURCE_LOCATION_IMPL_395_VALUE,
    SOURCE_LOCATION_IMPL_404_VALUE, SOURCE_LOCATION_IMPL_413_VALUE, SOURCE_LOCATION_IMPL_415_VALUE,
    SOURCE_LOCATION_IMPL_421_VALUE, SOURCE_LOCATION_IMPL_424_VALUE, SOURCE_LOCATION_IMPL_427_VALUE,
    SOURCE_LOCATION_IMPL_431_VALUE, SOURCE_LOCATION_IMPL_433_VALUE, SOURCE_LOCATION_IMPL_436_VALUE,
    SOURCE_LOCATION_IMPL_443_VALUE, SOURCE_LOCATION_IMPL_469_VALUE, SOURCE_LOCATION_IMPL_47_VALUE,
    SOURCE_LOCATION_IMPL_49_VALUE, SOURCE_LOCATION_IMPL_505_VALUE, SOURCE_LOCATION_IMPL_515_VALUE,
    SOURCE_LOCATION_IMPL_520_VALUE, SOURCE_LOCATION_IMPL_529_VALUE, SOURCE_LOCATION_IMPL_545_VALUE,
    SOURCE_LOCATION_IMPL_547_VALUE, SOURCE_LOCATION_IMPL_54_VALUE, SOURCE_LOCATION_IMPL_583_VALUE,
    SOURCE_LOCATION_IMPL_586_VALUE, SOURCE_LOCATION_IMPL_588_VALUE, SOURCE_LOCATION_IMPL_609_VALUE,
    SOURCE_LOCATION_IMPL_626_VALUE, SOURCE_LOCATION_IMPL_627_VALUE, SOURCE_LOCATION_IMPL_653_VALUE,
    SOURCE_LOCATION_IMPL_660_VALUE, SOURCE_LOCATION_IMPL_694_VALUE, SOURCE_LOCATION_IMPL_69_VALUE,
    SOURCE_LOCATION_IMPL_704_VALUE, SOURCE_LOCATION_IMPL_705_VALUE, SOURCE_LOCATION_IMPL_751_VALUE,
    SOURCE_LOCATION_IMPL_78_VALUE, SOURCE_LOCATION_IMPL_791_VALUE, SOURCE_LOCATION_IMPL_793_VALUE,
    SOURCE_LOCATION_IMPL_804_VALUE, SOURCE_LOCATION_IMPL_805_VALUE, SOURCE_LOCATION_IMPL_812_VALUE,
    SOURCE_LOCATION_IMPL_815_VALUE, SOURCE_LOCATION_IMPL_829_VALUE, SOURCE_LOCATION_IMPL_835_VALUE,
    SOURCE_LOCATION_IMPL_844_VALUE, SOURCE_LOCATION_IMPL_849_VALUE, SOURCE_LOCATION_IMPL_868_VALUE,
    SOURCE_LOCATION_IMPL_869_VALUE, SOURCE_LOCATION_IMPL_888_VALUE, SOURCE_LOCATION_IMPL_896_VALUE,
    SOURCE_LOCATION_IMPL_910_VALUE, SOURCE_LOCATION_IMPL_924_VALUE, SOURCE_LOCATION_IMPL_94_VALUE,
    SOURCE_LOCATION_IMPL_952_VALUE, SOURCE_LOCATION_IMPL_964_VALUE, SOURCE_LOCATION_IMPL_978_VALUE,
    SOURCE_LOCATION_IMPL_98_VALUE, SOURCE_LOCATION_IMPL_991_VALUE,
};
use crate::src::builtins::copies::src::codegen::tnode::PHI_MACHINE_REPRESENTATION_OF_SMI;
use crate::src::codegen::code_stub_assembler::{CodeStubAssembler, EmbeddedFeedbackTraitsCompareOperationFeedback};
use crate::src::codegen::define_code_stub_assembler_macros::bind;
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
use crate::src::codegen::tnode::{BoolT, Int32T, IntPtrT, PHI_MACHINE_REPRESENTATION_OF_OBJECT, TNode, UintPtrT, WordT};
use crate::src::common::globals::{
    BinaryOperationFeedbackTypeIndex, CompareOperationFeedbackType, CompareOperationFeedbackTypeIndex,
};
use crate::src::common::operation::Operation;
use crate::src::compiler::code_assembler::{
    CodeAssembler, CodeAssemblerLabel, CodeAssemblerLabelType, CodeAssemblerState, Parameter, ScopedExceptionHandler,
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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AddLhsIsStringConstantInternalizeWithFeedbackAssembler {
    pub base: CodeStubAssembler,
}

impl AddLhsIsStringConstantInternalizeWithFeedbackAssembler {
    pub unsafe fn generate_add_lhs_is_string_constant_internalize_with_feedback_impl(this: *mut Self) {
        let lhs = Self::parameter::<Object>(
            this,
            BinaryOpWithFeedbackDescriptorParameterIndices::Left,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_27_VALUE.p() }),
        );
        let rhs = Self::parameter::<Object>(
            this,
            BinaryOpWithFeedbackDescriptorParameterIndices::Right,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_27_VALUE.p() }),
        );
        let mut context = Self::parameter::<Context>(
            this,
            BinaryOpWithFeedbackDescriptorParameterIndices::Context,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_27_VALUE.p() }),
        );
        let mut feedback_vector = Self::parameter::<FeedbackVector>(
            this,
            BinaryOpWithFeedbackDescriptorParameterIndices::FeedbackVector,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_27_VALUE.p() }),
        );
        let slot = Self::unchecked_parameter(this, BinaryOpWithFeedbackDescriptorParameterIndices::Slot);
        rt::object!(
            binop_asm = BinaryOpAssembler::construct(CodeAssembler::state(&raw mut (*this).base.base_code_assembler))
        );
        let result: TNode<Object> = {
            rt::temp!(t, function_2<TNode<Context>>);
            rt::temp!(t_2, function_2<TNode<HeapObject>>);
            function_2::<TNode<Context>>::construct::<GenerateAddLhsIsStringConstantInternalizeWithFeedbackImplClosure>(
                t.p(),
                GenerateAddLhsIsStringConstantInternalizeWithFeedbackImplClosure { context: &raw mut context },
            );
            BinaryOpAssembler::generate_add_lhs_is_string_constant_internalize_with_feedback(
                binop_asm,
                t.live(),
                lhs,
                rhs,
                slot,
                {
                    function_2::<TNode<HeapObject>>::construct::<
                        GenerateAddLhsIsStringConstantInternalizeWithFeedbackImplClosure_2,
                    >(
                        t_2.p(),
                        GenerateAddLhsIsStringConstantInternalizeWithFeedbackImplClosure_2 {
                            feedback_vector: &raw mut feedback_vector,
                        },
                    );
                    t_2.live()
                },
                UpdateFeedbackMode::GuaranteedFeedback,
                false,
            )
        };
        CodeAssembler::return_(&raw mut (*this).base.base_code_assembler, result);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { CodeStubAssembler::destroy(this as *mut CodeStubAssembler); }
}

impl Generate {
    pub unsafe fn Add_LhsIsStringConstant_Internalize_WithFeedback(state: *mut CodeAssemblerState) {
        rt::object!(assembler = AddLhsIsStringConstantInternalizeWithFeedbackAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"Add_LhsIsStringConstant_Internalize_WithFeedback".as_ptr(),
            c"../../src/builtins/builtins-number-gen.cc".as_ptr(),
            37,
        );
        CodeStubAssembler::emit_builtin_prolog(
            assembler as *mut CodeStubAssembler,
            builtin::Add_LhsIsStringConstant_Internalize_WithFeedback,
        );
        AddLhsIsStringConstantInternalizeWithFeedbackAssembler::generate_add_lhs_is_string_constant_internalize_with_feedback_impl(assembler);
    }
}

impl Call<TNode<FeedbackVector>, 0> for GenerateAddLhsIsStringConstantInternalizeWithFeedbackImplClosure_2 {
    #[inline(always)]
    unsafe fn call(this: *const Self) -> TNode<FeedbackVector> {
        GenerateAddLhsIsStringConstantInternalizeWithFeedbackImplClosure_2::call(this)
    }
}

impl Call<TNode<Context>, 0> for GenerateAddLhsIsStringConstantInternalizeWithFeedbackImplClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self) -> TNode<Context> {
        GenerateAddLhsIsStringConstantInternalizeWithFeedbackImplClosure::call(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GenerateAddLhsIsStringConstantInternalizeWithFeedbackImplClosure {
    pub context: *mut TNode<Context>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GenerateAddLhsIsStringConstantInternalizeWithFeedbackImplClosure_2 {
    pub feedback_vector: *mut TNode<FeedbackVector>,
}

impl GenerateAddLhsIsStringConstantInternalizeWithFeedbackImplClosure_2 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode<FeedbackVector> { *(*this).feedback_vector }
}

impl GenerateAddLhsIsStringConstantInternalizeWithFeedbackImplClosure {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode<Context> { *(*this).context }
}

impl AddLhsIsStringConstantInternalizeWithFeedbackAssembler {
    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::construct(this as *mut CodeStubAssembler, state);
    }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        this: *mut Self,
        index: BinaryOpWithFeedbackDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<T>
    where
        CodeAssembler: Parameter<T>,
    {
        <CodeAssembler as Parameter<T>>::parameter(&raw mut (*this).base.base_code_assembler, index as i32, loc)
    }

    #[inline]
    pub unsafe fn unchecked_parameter(
        this: *mut Self,
        index: BinaryOpWithFeedbackDescriptorParameterIndices,
    ) -> TNode<UintPtrT> {
        CodeAssembler::unchecked_parameter::<UintPtrT>(&raw mut (*this).base.base_code_assembler, index as i32)
    }
}

impl rt::Destroy for AddLhsIsStringConstantInternalizeWithFeedbackAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut AddLhsIsStringConstantInternalizeWithFeedbackAssembler) {
        AddLhsIsStringConstantInternalizeWithFeedbackAssembler::destroy(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AddRhsIsStringConstantInternalizeWithFeedbackAssembler {
    pub base: CodeStubAssembler,
}

impl AddRhsIsStringConstantInternalizeWithFeedbackAssembler {
    pub unsafe fn generate_add_rhs_is_string_constant_internalize_with_feedback_impl(this: *mut Self) {
        let lhs = Self::parameter::<Object>(
            this,
            BinaryOpWithFeedbackDescriptorParameterIndices::Left,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1824_VALUE.p() }),
        );
        let rhs = Self::parameter::<Object>(
            this,
            BinaryOpWithFeedbackDescriptorParameterIndices::Right,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1824_VALUE.p() }),
        );
        let mut context = Self::parameter::<Context>(
            this,
            BinaryOpWithFeedbackDescriptorParameterIndices::Context,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1824_VALUE.p() }),
        );
        let mut feedback_vector = Self::parameter::<FeedbackVector>(
            this,
            BinaryOpWithFeedbackDescriptorParameterIndices::FeedbackVector,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1824_VALUE.p() }),
        );
        let slot = Self::unchecked_parameter(this, BinaryOpWithFeedbackDescriptorParameterIndices::Slot);
        rt::object!(
            binop_asm = BinaryOpAssembler::construct(CodeAssembler::state(&raw mut (*this).base.base_code_assembler))
        );
        let result: TNode<Object> = {
            rt::temp!(t, function_2<TNode<Context>>);
            rt::temp!(t_2, function_2<TNode<HeapObject>>);
            function_2::<TNode<Context>>::construct::<GenerateAddRhsIsStringConstantInternalizeWithFeedbackImplClosure>(
                t.p(),
                GenerateAddRhsIsStringConstantInternalizeWithFeedbackImplClosure { context: &raw mut context },
            );
            BinaryOpAssembler::generate_add_rhs_is_string_constant_internalize_with_feedback(
                binop_asm,
                t.live(),
                lhs,
                rhs,
                slot,
                {
                    function_2::<TNode<HeapObject>>::construct::<
                        GenerateAddRhsIsStringConstantInternalizeWithFeedbackImplClosure_2,
                    >(
                        t_2.p(),
                        GenerateAddRhsIsStringConstantInternalizeWithFeedbackImplClosure_2 {
                            feedback_vector: &raw mut feedback_vector,
                        },
                    );
                    t_2.live()
                },
                UpdateFeedbackMode::GuaranteedFeedback,
                false,
            )
        };
        CodeAssembler::return_(&raw mut (*this).base.base_code_assembler, result);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { CodeStubAssembler::destroy(this as *mut CodeStubAssembler); }
}

impl Generate {
    pub unsafe fn Add_RhsIsStringConstant_Internalize_WithFeedback(state: *mut CodeAssemblerState) {
        rt::object!(assembler = AddRhsIsStringConstantInternalizeWithFeedbackAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"Add_RhsIsStringConstant_Internalize_WithFeedback".as_ptr(),
            c"../../src/builtins/builtins-number-gen.cc".as_ptr(),
            39,
        );
        CodeStubAssembler::emit_builtin_prolog(
            assembler as *mut CodeStubAssembler,
            builtin::Add_RhsIsStringConstant_Internalize_WithFeedback,
        );
        AddRhsIsStringConstantInternalizeWithFeedbackAssembler::generate_add_rhs_is_string_constant_internalize_with_feedback_impl(assembler);
    }
}

impl Call<TNode<FeedbackVector>, 0> for GenerateAddRhsIsStringConstantInternalizeWithFeedbackImplClosure_2 {
    #[inline(always)]
    unsafe fn call(this: *const Self) -> TNode<FeedbackVector> {
        GenerateAddRhsIsStringConstantInternalizeWithFeedbackImplClosure_2::call(this)
    }
}

impl Call<TNode<Context>, 0> for GenerateAddRhsIsStringConstantInternalizeWithFeedbackImplClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self) -> TNode<Context> {
        GenerateAddRhsIsStringConstantInternalizeWithFeedbackImplClosure::call(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GenerateAddRhsIsStringConstantInternalizeWithFeedbackImplClosure {
    pub context: *mut TNode<Context>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GenerateAddRhsIsStringConstantInternalizeWithFeedbackImplClosure_2 {
    pub feedback_vector: *mut TNode<FeedbackVector>,
}

impl GenerateAddRhsIsStringConstantInternalizeWithFeedbackImplClosure_2 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode<FeedbackVector> { *(*this).feedback_vector }
}

impl GenerateAddRhsIsStringConstantInternalizeWithFeedbackImplClosure {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode<Context> { *(*this).context }
}

impl AddRhsIsStringConstantInternalizeWithFeedbackAssembler {
    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::construct(this as *mut CodeStubAssembler, state);
    }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        this: *mut Self,
        index: BinaryOpWithFeedbackDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<T>
    where
        CodeAssembler: Parameter<T>,
    {
        <CodeAssembler as Parameter<T>>::parameter(&raw mut (*this).base.base_code_assembler, index as i32, loc)
    }

    #[inline]
    pub unsafe fn unchecked_parameter(
        this: *mut Self,
        index: BinaryOpWithFeedbackDescriptorParameterIndices,
    ) -> TNode<UintPtrT> {
        CodeAssembler::unchecked_parameter::<UintPtrT>(&raw mut (*this).base.base_code_assembler, index as i32)
    }
}

impl rt::Destroy for AddRhsIsStringConstantInternalizeWithFeedbackAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut AddRhsIsStringConstantInternalizeWithFeedbackAssembler) {
        AddRhsIsStringConstantInternalizeWithFeedbackAssembler::destroy(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AddLhsIsStringConstantInternalizeBaselineAssembler {
    pub base: CodeStubAssembler,
}

impl AddLhsIsStringConstantInternalizeBaselineAssembler {
    pub unsafe fn generate_add_lhs_is_string_constant_internalize_baseline_impl(this: *mut Self) {
        let lhs = Self::parameter(
            this,
            BinaryOpBaselineDescriptorParameterIndices::Left,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1446_VALUE.p() }),
        );
        let rhs = Self::parameter(
            this,
            BinaryOpBaselineDescriptorParameterIndices::Right,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1446_VALUE.p() }),
        );
        let slot = Self::unchecked_parameter(this, BinaryOpBaselineDescriptorParameterIndices::Slot);
        rt::object!(
            binop_asm = BinaryOpAssembler::construct(CodeAssembler::state(&raw mut (*this).base.base_code_assembler))
        );
        let result: TNode<Object> = {
            rt::temp!(t, function_2<TNode<Context>>);
            rt::temp!(t_2, function_2<TNode<HeapObject>>);
            function_2::<TNode<Context>>::construct::<GenerateAddLhsIsStringConstantInternalizeBaselineImplClosure>(
                t.p(),
                GenerateAddLhsIsStringConstantInternalizeBaselineImplClosure { this_: this },
            );
            BinaryOpAssembler::generate_add_lhs_is_string_constant_internalize_with_feedback(
                binop_asm,
                t.live(),
                lhs,
                rhs,
                slot,
                {
                    function_2::<TNode<HeapObject>>::construct::<
                        GenerateAddLhsIsStringConstantInternalizeBaselineImplClosure_2,
                    >(
                        t_2.p(), GenerateAddLhsIsStringConstantInternalizeBaselineImplClosure_2 { this_: this }
                    );
                    t_2.live()
                },
                UpdateFeedbackMode::GuaranteedFeedback,
                false,
            )
        };
        CodeAssembler::return_(&raw mut (*this).base.base_code_assembler, result);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { CodeStubAssembler::destroy(this as *mut CodeStubAssembler); }
}

impl Generate {
    pub unsafe fn Add_LhsIsStringConstant_Internalize_Baseline(state: *mut CodeAssemblerState) {
        rt::object!(assembler = AddLhsIsStringConstantInternalizeBaselineAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"Add_LhsIsStringConstant_Internalize_Baseline".as_ptr(),
            c"../../src/builtins/builtins-number-gen.cc".as_ptr(),
            57,
        );
        CodeStubAssembler::emit_builtin_prolog(
            assembler as *mut CodeStubAssembler,
            builtin::Add_LhsIsStringConstant_Internalize_Baseline,
        );
        AddLhsIsStringConstantInternalizeBaselineAssembler::generate_add_lhs_is_string_constant_internalize_baseline_impl(assembler);
    }
}

impl Call<TNode<Context>, 0> for GenerateAddLhsIsStringConstantInternalizeBaselineImplClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self) -> TNode<Context> {
        GenerateAddLhsIsStringConstantInternalizeBaselineImplClosure::call(this)
    }
}

impl Call<TNode<FeedbackVector>, 0> for GenerateAddLhsIsStringConstantInternalizeBaselineImplClosure_2 {
    #[inline(always)]
    unsafe fn call(this: *const Self) -> TNode<FeedbackVector> {
        GenerateAddLhsIsStringConstantInternalizeBaselineImplClosure_2::call(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GenerateAddLhsIsStringConstantInternalizeBaselineImplClosure {
    pub this_: *mut AddLhsIsStringConstantInternalizeBaselineAssembler,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GenerateAddLhsIsStringConstantInternalizeBaselineImplClosure_2 {
    pub this_: *mut AddLhsIsStringConstantInternalizeBaselineAssembler,
}

impl GenerateAddLhsIsStringConstantInternalizeBaselineImplClosure {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode<Context> {
        CodeStubAssembler::load_context_from_baseline((*this).this_ as *mut CodeStubAssembler)
    }
}

impl GenerateAddLhsIsStringConstantInternalizeBaselineImplClosure_2 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode<FeedbackVector> {
        CodeStubAssembler::load_feedback_vector_from_baseline((*this).this_ as *mut CodeStubAssembler)
    }
}

impl AddLhsIsStringConstantInternalizeBaselineAssembler {
    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::construct(this as *mut CodeStubAssembler, state);
    }

    #[inline]
    pub unsafe fn parameter(
        this: *mut Self,
        index: BinaryOpBaselineDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Object> {
        CodeAssembler::parameter_object(&raw mut (*this).base.base_code_assembler, index as i32, loc)
    }

    #[inline]
    pub unsafe fn unchecked_parameter(
        this: *mut Self,
        index: BinaryOpBaselineDescriptorParameterIndices,
    ) -> TNode<UintPtrT> {
        CodeAssembler::unchecked_parameter::<UintPtrT>(&raw mut (*this).base.base_code_assembler, index as i32)
    }
}

impl rt::Destroy for AddLhsIsStringConstantInternalizeBaselineAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut AddLhsIsStringConstantInternalizeBaselineAssembler) {
        AddLhsIsStringConstantInternalizeBaselineAssembler::destroy(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AddRhsIsStringConstantInternalizeBaselineAssembler {
    pub base: CodeStubAssembler,
}

impl AddRhsIsStringConstantInternalizeBaselineAssembler {
    pub unsafe fn generate_add_rhs_is_string_constant_internalize_baseline_impl(this: *mut Self) {
        let lhs = Self::parameter(
            this,
            BinaryOpBaselineDescriptorParameterIndices::Left,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1575_VALUE.p() }),
        );
        let rhs = Self::parameter(
            this,
            BinaryOpBaselineDescriptorParameterIndices::Right,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1575_VALUE.p() }),
        );
        let slot = Self::unchecked_parameter(this, BinaryOpBaselineDescriptorParameterIndices::Slot);
        rt::object!(
            binop_asm = BinaryOpAssembler::construct(CodeAssembler::state(&raw mut (*this).base.base_code_assembler))
        );
        let result: TNode<Object> = {
            rt::temp!(t, function_2<TNode<Context>>);
            rt::temp!(t_2, function_2<TNode<HeapObject>>);
            function_2::<TNode<Context>>::construct::<GenerateAddRhsIsStringConstantInternalizeBaselineImplClosure>(
                t.p(),
                GenerateAddRhsIsStringConstantInternalizeBaselineImplClosure { this_: this },
            );
            BinaryOpAssembler::generate_add_rhs_is_string_constant_internalize_with_feedback(
                binop_asm,
                t.live(),
                lhs,
                rhs,
                slot,
                {
                    function_2::<TNode<HeapObject>>::construct::<
                        GenerateAddRhsIsStringConstantInternalizeBaselineImplClosure_2,
                    >(
                        t_2.p(), GenerateAddRhsIsStringConstantInternalizeBaselineImplClosure_2 { this_: this }
                    );
                    t_2.live()
                },
                UpdateFeedbackMode::GuaranteedFeedback,
                false,
            )
        };
        CodeAssembler::return_(&raw mut (*this).base.base_code_assembler, result);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { CodeStubAssembler::destroy(this as *mut CodeStubAssembler); }
}

impl Generate {
    pub unsafe fn Add_RhsIsStringConstant_Internalize_Baseline(state: *mut CodeAssemblerState) {
        rt::object!(assembler = AddRhsIsStringConstantInternalizeBaselineAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"Add_RhsIsStringConstant_Internalize_Baseline".as_ptr(),
            c"../../src/builtins/builtins-number-gen.cc".as_ptr(),
            59,
        );
        CodeStubAssembler::emit_builtin_prolog(
            assembler as *mut CodeStubAssembler,
            builtin::Add_RhsIsStringConstant_Internalize_Baseline,
        );
        AddRhsIsStringConstantInternalizeBaselineAssembler::generate_add_rhs_is_string_constant_internalize_baseline_impl(assembler);
    }
}

impl Call<TNode<Context>, 0> for GenerateAddRhsIsStringConstantInternalizeBaselineImplClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self) -> TNode<Context> {
        GenerateAddRhsIsStringConstantInternalizeBaselineImplClosure::call(this)
    }
}

impl Call<TNode<FeedbackVector>, 0> for GenerateAddRhsIsStringConstantInternalizeBaselineImplClosure_2 {
    #[inline(always)]
    unsafe fn call(this: *const Self) -> TNode<FeedbackVector> {
        GenerateAddRhsIsStringConstantInternalizeBaselineImplClosure_2::call(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GenerateAddRhsIsStringConstantInternalizeBaselineImplClosure {
    pub this_: *mut AddRhsIsStringConstantInternalizeBaselineAssembler,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GenerateAddRhsIsStringConstantInternalizeBaselineImplClosure_2 {
    pub this_: *mut AddRhsIsStringConstantInternalizeBaselineAssembler,
}

impl GenerateAddRhsIsStringConstantInternalizeBaselineImplClosure {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode<Context> {
        CodeStubAssembler::load_context_from_baseline((*this).this_ as *mut CodeStubAssembler)
    }
}

impl GenerateAddRhsIsStringConstantInternalizeBaselineImplClosure_2 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode<FeedbackVector> {
        CodeStubAssembler::load_feedback_vector_from_baseline((*this).this_ as *mut CodeStubAssembler)
    }
}

impl AddRhsIsStringConstantInternalizeBaselineAssembler {
    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::construct(this as *mut CodeStubAssembler, state);
    }

    #[inline]
    pub unsafe fn parameter(
        this: *mut Self,
        index: BinaryOpBaselineDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Object> {
        CodeAssembler::parameter_object(&raw mut (*this).base.base_code_assembler, index as i32, loc)
    }

    #[inline]
    pub unsafe fn unchecked_parameter(
        this: *mut Self,
        index: BinaryOpBaselineDescriptorParameterIndices,
    ) -> TNode<UintPtrT> {
        CodeAssembler::unchecked_parameter::<UintPtrT>(&raw mut (*this).base.base_code_assembler, index as i32)
    }
}

impl rt::Destroy for AddRhsIsStringConstantInternalizeBaselineAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut AddRhsIsStringConstantInternalizeBaselineAssembler) {
        AddRhsIsStringConstantInternalizeBaselineAssembler::destroy(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AddWithFeedbackAssembler {
    pub base: CodeStubAssembler,
}

impl AddWithFeedbackAssembler {
    pub unsafe fn generate_add_with_feedback_impl(this: *mut Self) {
        let lhs = Self::parameter::<Object>(
            this,
            BinaryOpWithEmbeddedFeedbackDescriptorParameterIndices::Left,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1469_VALUE.p() }),
        );
        let rhs = Self::parameter::<Object>(
            this,
            BinaryOpWithEmbeddedFeedbackDescriptorParameterIndices::Right,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1469_VALUE.p() }),
        );
        let mut context = Self::parameter::<Context>(
            this,
            BinaryOpWithEmbeddedFeedbackDescriptorParameterIndices::Context,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1469_VALUE.p() }),
        );
        let bytecode_array = Self::parameter::<BytecodeArray>(
            this,
            BinaryOpWithEmbeddedFeedbackDescriptorParameterIndices::BytecodeArray,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1469_VALUE.p() }),
        );
        let feedback_offset =
            Self::unchecked_parameter(this, BinaryOpWithEmbeddedFeedbackDescriptorParameterIndices::FeedbackOffset);
        rt::object!(
            binop_asm = BinaryOpAssembler::construct(CodeAssembler::state(&raw mut (*this).base.base_code_assembler))
        );
        let result: TNode<Object> = {
            rt::temp!(t, function_2<TNode<Context>>);
            rt::temp!(t_2, function_102);
            function_2::<TNode<Context>>::construct::<GenerateAddWithFeedbackImplClosure>(
                t.p(),
                GenerateAddWithFeedbackImplClosure { context: &raw mut context },
            );
            BinaryOpAssembler::generate_add_with_feedback(
                binop_asm,
                t.live(),
                lhs,
                rhs,
                {
                    BinaryOpAssembler::make_embedded_feedback_updater(
                        t_2.p(),
                        binop_asm,
                        bytecode_array,
                        feedback_offset,
                    );
                    t_2.live()
                },
                false,
            )
        };
        CodeAssembler::return_(&raw mut (*this).base.base_code_assembler, result);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { CodeStubAssembler::destroy(this as *mut CodeStubAssembler); }
}

impl Generate {
    pub unsafe fn Add_WithFeedback(state: *mut CodeAssemblerState) {
        rt::object!(assembler = AddWithFeedbackAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"Add_WithFeedback".as_ptr(),
            c"../../src/builtins/builtins-number-gen.cc".as_ptr(),
            82,
        );
        CodeStubAssembler::emit_builtin_prolog(assembler as *mut CodeStubAssembler, builtin::Add_WithFeedback);
        AddWithFeedbackAssembler::generate_add_with_feedback_impl(assembler);
    }
}

impl Call<TNode<Context>, 0> for GenerateAddWithFeedbackImplClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self) -> TNode<Context> { GenerateAddWithFeedbackImplClosure::call(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GenerateAddWithFeedbackImplClosure {
    pub context: *mut TNode<Context>,
}

impl GenerateAddWithFeedbackImplClosure {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode<Context> { *(*this).context }
}

impl AddWithFeedbackAssembler {
    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::construct(this as *mut CodeStubAssembler, state);
    }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        this: *mut Self,
        index: BinaryOpWithEmbeddedFeedbackDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<T>
    where
        CodeAssembler: Parameter<T>,
    {
        <CodeAssembler as Parameter<T>>::parameter(&raw mut (*this).base.base_code_assembler, index as i32, loc)
    }

    #[inline]
    pub unsafe fn unchecked_parameter(
        this: *mut Self,
        index: BinaryOpWithEmbeddedFeedbackDescriptorParameterIndices,
    ) -> TNode<IntPtrT> {
        CodeAssembler::unchecked_parameter::<IntPtrT>(&raw mut (*this).base.base_code_assembler, index as i32)
    }
}

impl rt::Destroy for AddWithFeedbackAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut AddWithFeedbackAssembler) { AddWithFeedbackAssembler::destroy(this) }
}

impl Generate {
    pub unsafe fn Subtract_WithFeedback(state: *mut CodeAssemblerState) {
        rt::object!(assembler = SubtractWithFeedbackAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"Subtract_WithFeedback".as_ptr(),
            c"../../src/builtins/builtins-number-gen.cc".as_ptr(),
            84,
        );
        CodeStubAssembler::emit_builtin_prolog(assembler as *mut CodeStubAssembler, builtin::Subtract_WithFeedback);
        SubtractWithFeedbackAssembler::generate_subtract_with_feedback_impl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SubtractWithFeedbackAssembler {
    pub base: CodeStubAssembler,
}

impl SubtractWithFeedbackAssembler {
    pub unsafe fn generate_subtract_with_feedback_impl(this: *mut Self) {
        let lhs = Self::parameter::<Object>(
            this,
            BinaryOpWithEmbeddedFeedbackDescriptorParameterIndices::Left,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1075_VALUE.p() }),
        );
        let rhs = Self::parameter::<Object>(
            this,
            BinaryOpWithEmbeddedFeedbackDescriptorParameterIndices::Right,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1075_VALUE.p() }),
        );
        let mut context = Self::parameter::<Context>(
            this,
            BinaryOpWithEmbeddedFeedbackDescriptorParameterIndices::Context,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1075_VALUE.p() }),
        );
        let bytecode_array = Self::parameter::<BytecodeArray>(
            this,
            BinaryOpWithEmbeddedFeedbackDescriptorParameterIndices::BytecodeArray,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1075_VALUE.p() }),
        );
        let feedback_offset =
            Self::unchecked_parameter(this, BinaryOpWithEmbeddedFeedbackDescriptorParameterIndices::FeedbackOffset);
        rt::object!(
            binop_asm = BinaryOpAssembler::construct(CodeAssembler::state(&raw mut (*this).base.base_code_assembler))
        );
        let result: TNode<Object> = {
            rt::temp!(t, function_2<TNode<Context>>);
            rt::temp!(t_2, function_102);
            function_2::<TNode<Context>>::construct::<GenerateSubtractWithFeedbackImplClosure>(
                t.p(),
                GenerateSubtractWithFeedbackImplClosure { context: &raw mut context },
            );
            BinaryOpAssembler::generate_subtract_with_feedback(
                binop_asm,
                t.live(),
                lhs,
                rhs,
                {
                    BinaryOpAssembler::make_embedded_feedback_updater(
                        t_2.p(),
                        binop_asm,
                        bytecode_array,
                        feedback_offset,
                    );
                    t_2.live()
                },
                false,
            )
        };
        CodeAssembler::return_(&raw mut (*this).base.base_code_assembler, result);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { CodeStubAssembler::destroy(this as *mut CodeStubAssembler); }
}

impl Call<TNode<Context>, 0> for GenerateSubtractWithFeedbackImplClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self) -> TNode<Context> { GenerateSubtractWithFeedbackImplClosure::call(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GenerateSubtractWithFeedbackImplClosure {
    pub context: *mut TNode<Context>,
}

impl GenerateSubtractWithFeedbackImplClosure {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode<Context> { *(*this).context }
}

impl SubtractWithFeedbackAssembler {
    #[inline]
    pub unsafe fn parameter<T: Copy>(
        this: *mut Self,
        index: BinaryOpWithEmbeddedFeedbackDescriptorParameterIndices,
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

    #[inline]
    pub unsafe fn unchecked_parameter(
        this: *mut Self,
        index: BinaryOpWithEmbeddedFeedbackDescriptorParameterIndices,
    ) -> TNode<IntPtrT> {
        CodeAssembler::unchecked_parameter::<IntPtrT>(&raw mut (*this).base.base_code_assembler, index as i32)
    }
}

impl rt::Destroy for SubtractWithFeedbackAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut SubtractWithFeedbackAssembler) { SubtractWithFeedbackAssembler::destroy(this) }
}

impl Generate {
    pub unsafe fn Multiply_WithFeedback(state: *mut CodeAssemblerState) {
        rt::object!(assembler = MultiplyWithFeedbackAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"Multiply_WithFeedback".as_ptr(),
            c"../../src/builtins/builtins-number-gen.cc".as_ptr(),
            85,
        );
        CodeStubAssembler::emit_builtin_prolog(assembler as *mut CodeStubAssembler, builtin::Multiply_WithFeedback);
        MultiplyWithFeedbackAssembler::generate_multiply_with_feedback_impl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MultiplyWithFeedbackAssembler {
    pub base: CodeStubAssembler,
}

impl MultiplyWithFeedbackAssembler {
    pub unsafe fn generate_multiply_with_feedback_impl(this: *mut Self) {
        let lhs = Self::parameter::<Object>(
            this,
            BinaryOpWithEmbeddedFeedbackDescriptorParameterIndices::Left,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_101_VALUE.p() }),
        );
        let rhs = Self::parameter::<Object>(
            this,
            BinaryOpWithEmbeddedFeedbackDescriptorParameterIndices::Right,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_101_VALUE.p() }),
        );
        let mut context = Self::parameter::<Context>(
            this,
            BinaryOpWithEmbeddedFeedbackDescriptorParameterIndices::Context,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_101_VALUE.p() }),
        );
        let bytecode_array = Self::parameter::<BytecodeArray>(
            this,
            BinaryOpWithEmbeddedFeedbackDescriptorParameterIndices::BytecodeArray,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_101_VALUE.p() }),
        );
        let feedback_offset =
            Self::unchecked_parameter(this, BinaryOpWithEmbeddedFeedbackDescriptorParameterIndices::FeedbackOffset);
        rt::object!(
            binop_asm = BinaryOpAssembler::construct(CodeAssembler::state(&raw mut (*this).base.base_code_assembler))
        );
        let result: TNode<Object> = {
            rt::temp!(t, function_2<TNode<Context>>);
            rt::temp!(t_2, function_102);
            function_2::<TNode<Context>>::construct::<GenerateMultiplyWithFeedbackImplClosure>(
                t.p(),
                GenerateMultiplyWithFeedbackImplClosure { context: &raw mut context },
            );
            BinaryOpAssembler::generate_multiply_with_feedback(
                binop_asm,
                t.live(),
                lhs,
                rhs,
                {
                    BinaryOpAssembler::make_embedded_feedback_updater(
                        t_2.p(),
                        binop_asm,
                        bytecode_array,
                        feedback_offset,
                    );
                    t_2.live()
                },
                false,
            )
        };
        CodeAssembler::return_(&raw mut (*this).base.base_code_assembler, result);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { CodeStubAssembler::destroy(this as *mut CodeStubAssembler); }
}

impl Call<TNode<Context>, 0> for GenerateMultiplyWithFeedbackImplClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self) -> TNode<Context> { GenerateMultiplyWithFeedbackImplClosure::call(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GenerateMultiplyWithFeedbackImplClosure {
    pub context: *mut TNode<Context>,
}

impl GenerateMultiplyWithFeedbackImplClosure {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode<Context> { *(*this).context }
}

impl MultiplyWithFeedbackAssembler {
    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::construct(this as *mut CodeStubAssembler, state);
    }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        this: *mut Self,
        index: BinaryOpWithEmbeddedFeedbackDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<T>
    where
        CodeAssembler: Parameter<T>,
    {
        <CodeAssembler as Parameter<T>>::parameter(&raw mut (*this).base.base_code_assembler, index as i32, loc)
    }

    #[inline]
    pub unsafe fn unchecked_parameter(
        this: *mut Self,
        index: BinaryOpWithEmbeddedFeedbackDescriptorParameterIndices,
    ) -> TNode<IntPtrT> {
        CodeAssembler::unchecked_parameter::<IntPtrT>(&raw mut (*this).base.base_code_assembler, index as i32)
    }
}

impl rt::Destroy for MultiplyWithFeedbackAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut MultiplyWithFeedbackAssembler) { MultiplyWithFeedbackAssembler::destroy(this) }
}

impl Generate {
    pub unsafe fn Divide_WithFeedback(state: *mut CodeAssemblerState) {
        rt::object!(assembler = DivideWithFeedbackAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"Divide_WithFeedback".as_ptr(),
            c"../../src/builtins/builtins-number-gen.cc".as_ptr(),
            86,
        );
        CodeStubAssembler::emit_builtin_prolog(assembler as *mut CodeStubAssembler, builtin::Divide_WithFeedback);
        DivideWithFeedbackAssembler::generate_divide_with_feedback_impl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DivideWithFeedbackAssembler {
    pub base: CodeStubAssembler,
}

impl DivideWithFeedbackAssembler {
    pub unsafe fn generate_divide_with_feedback_impl(this: *mut Self) {
        let lhs = Self::parameter::<Object>(
            this,
            BinaryOpWithEmbeddedFeedbackDescriptorParameterIndices::Left,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_47_VALUE.p() }),
        );
        let rhs = Self::parameter::<Object>(
            this,
            BinaryOpWithEmbeddedFeedbackDescriptorParameterIndices::Right,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_47_VALUE.p() }),
        );
        let mut context = Self::parameter::<Context>(
            this,
            BinaryOpWithEmbeddedFeedbackDescriptorParameterIndices::Context,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_47_VALUE.p() }),
        );
        let bytecode_array = Self::parameter::<BytecodeArray>(
            this,
            BinaryOpWithEmbeddedFeedbackDescriptorParameterIndices::BytecodeArray,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_47_VALUE.p() }),
        );
        let feedback_offset =
            Self::unchecked_parameter(this, BinaryOpWithEmbeddedFeedbackDescriptorParameterIndices::FeedbackOffset);
        rt::object!(
            binop_asm = BinaryOpAssembler::construct(CodeAssembler::state(&raw mut (*this).base.base_code_assembler))
        );
        let result: TNode<Object> = {
            rt::temp!(t, function_2<TNode<Context>>);
            rt::temp!(t_2, function_102);
            function_2::<TNode<Context>>::construct::<GenerateDivideWithFeedbackImplClosure>(
                t.p(),
                GenerateDivideWithFeedbackImplClosure { context: &raw mut context },
            );
            BinaryOpAssembler::generate_divide_with_feedback(
                binop_asm,
                t.live(),
                lhs,
                rhs,
                {
                    BinaryOpAssembler::make_embedded_feedback_updater(
                        t_2.p(),
                        binop_asm,
                        bytecode_array,
                        feedback_offset,
                    );
                    t_2.live()
                },
                false,
            )
        };
        CodeAssembler::return_(&raw mut (*this).base.base_code_assembler, result);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { CodeStubAssembler::destroy(this as *mut CodeStubAssembler); }
}

impl Call<TNode<Context>, 0> for GenerateDivideWithFeedbackImplClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self) -> TNode<Context> { GenerateDivideWithFeedbackImplClosure::call(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GenerateDivideWithFeedbackImplClosure {
    pub context: *mut TNode<Context>,
}

impl GenerateDivideWithFeedbackImplClosure {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode<Context> { *(*this).context }
}

impl DivideWithFeedbackAssembler {
    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::construct(this as *mut CodeStubAssembler, state);
    }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        this: *mut Self,
        index: BinaryOpWithEmbeddedFeedbackDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<T>
    where
        CodeAssembler: Parameter<T>,
    {
        <CodeAssembler as Parameter<T>>::parameter(&raw mut (*this).base.base_code_assembler, index as i32, loc)
    }

    #[inline]
    pub unsafe fn unchecked_parameter(
        this: *mut Self,
        index: BinaryOpWithEmbeddedFeedbackDescriptorParameterIndices,
    ) -> TNode<IntPtrT> {
        CodeAssembler::unchecked_parameter::<IntPtrT>(&raw mut (*this).base.base_code_assembler, index as i32)
    }
}

impl rt::Destroy for DivideWithFeedbackAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut DivideWithFeedbackAssembler) { DivideWithFeedbackAssembler::destroy(this) }
}

impl Generate {
    pub unsafe fn Modulus_WithFeedback(state: *mut CodeAssemblerState) {
        rt::object!(assembler = ModulusWithFeedbackAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"Modulus_WithFeedback".as_ptr(),
            c"../../src/builtins/builtins-number-gen.cc".as_ptr(),
            87,
        );
        CodeStubAssembler::emit_builtin_prolog(assembler as *mut CodeStubAssembler, builtin::Modulus_WithFeedback);
        ModulusWithFeedbackAssembler::generate_modulus_with_feedback_impl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ModulusWithFeedbackAssembler {
    pub base: CodeStubAssembler,
}

impl ModulusWithFeedbackAssembler {
    pub unsafe fn generate_modulus_with_feedback_impl(this: *mut Self) {
        let lhs = Self::parameter::<Object>(
            this,
            BinaryOpWithEmbeddedFeedbackDescriptorParameterIndices::Left,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1933_VALUE.p() }),
        );
        let rhs = Self::parameter::<Object>(
            this,
            BinaryOpWithEmbeddedFeedbackDescriptorParameterIndices::Right,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1933_VALUE.p() }),
        );
        let mut context = Self::parameter::<Context>(
            this,
            BinaryOpWithEmbeddedFeedbackDescriptorParameterIndices::Context,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1933_VALUE.p() }),
        );
        let bytecode_array = Self::parameter::<BytecodeArray>(
            this,
            BinaryOpWithEmbeddedFeedbackDescriptorParameterIndices::BytecodeArray,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1933_VALUE.p() }),
        );
        let feedback_offset =
            Self::unchecked_parameter(this, BinaryOpWithEmbeddedFeedbackDescriptorParameterIndices::FeedbackOffset);
        rt::object!(
            binop_asm = BinaryOpAssembler::construct(CodeAssembler::state(&raw mut (*this).base.base_code_assembler))
        );
        let result: TNode<Object> = {
            rt::temp!(t, function_2<TNode<Context>>);
            rt::temp!(t_2, function_102);
            function_2::<TNode<Context>>::construct::<GenerateModulusWithFeedbackImplClosure>(
                t.p(),
                GenerateModulusWithFeedbackImplClosure { context: &raw mut context },
            );
            BinaryOpAssembler::generate_modulus_with_feedback(
                binop_asm,
                t.live(),
                lhs,
                rhs,
                {
                    BinaryOpAssembler::make_embedded_feedback_updater(
                        t_2.p(),
                        binop_asm,
                        bytecode_array,
                        feedback_offset,
                    );
                    t_2.live()
                },
                false,
            )
        };
        CodeAssembler::return_(&raw mut (*this).base.base_code_assembler, result);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { CodeStubAssembler::destroy(this as *mut CodeStubAssembler); }
}

impl Call<TNode<Context>, 0> for GenerateModulusWithFeedbackImplClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self) -> TNode<Context> { GenerateModulusWithFeedbackImplClosure::call(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GenerateModulusWithFeedbackImplClosure {
    pub context: *mut TNode<Context>,
}

impl GenerateModulusWithFeedbackImplClosure {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode<Context> { *(*this).context }
}

impl ModulusWithFeedbackAssembler {
    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::construct(this as *mut CodeStubAssembler, state);
    }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        this: *mut Self,
        index: BinaryOpWithEmbeddedFeedbackDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<T>
    where
        CodeAssembler: Parameter<T>,
    {
        <CodeAssembler as Parameter<T>>::parameter(&raw mut (*this).base.base_code_assembler, index as i32, loc)
    }

    #[inline]
    pub unsafe fn unchecked_parameter(
        this: *mut Self,
        index: BinaryOpWithEmbeddedFeedbackDescriptorParameterIndices,
    ) -> TNode<IntPtrT> {
        CodeAssembler::unchecked_parameter::<IntPtrT>(&raw mut (*this).base.base_code_assembler, index as i32)
    }
}

impl rt::Destroy for ModulusWithFeedbackAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ModulusWithFeedbackAssembler) { ModulusWithFeedbackAssembler::destroy(this) }
}

impl Generate {
    pub unsafe fn Exponentiate_WithFeedback(state: *mut CodeAssemblerState) {
        rt::object!(assembler = ExponentiateWithFeedbackAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"Exponentiate_WithFeedback".as_ptr(),
            c"../../src/builtins/builtins-number-gen.cc".as_ptr(),
            88,
        );
        CodeStubAssembler::emit_builtin_prolog(assembler as *mut CodeStubAssembler, builtin::Exponentiate_WithFeedback);
        ExponentiateWithFeedbackAssembler::generate_exponentiate_with_feedback_impl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExponentiateWithFeedbackAssembler {
    pub base: CodeStubAssembler,
}

impl ExponentiateWithFeedbackAssembler {
    pub unsafe fn generate_exponentiate_with_feedback_impl(this: *mut Self) {
        let lhs = Self::parameter::<Object>(
            this,
            BinaryOpWithEmbeddedFeedbackDescriptorParameterIndices::Left,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1096_VALUE.p() }),
        );
        let rhs = Self::parameter::<Object>(
            this,
            BinaryOpWithEmbeddedFeedbackDescriptorParameterIndices::Right,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1096_VALUE.p() }),
        );
        let mut context = Self::parameter::<Context>(
            this,
            BinaryOpWithEmbeddedFeedbackDescriptorParameterIndices::Context,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1096_VALUE.p() }),
        );
        let bytecode_array = Self::parameter::<BytecodeArray>(
            this,
            BinaryOpWithEmbeddedFeedbackDescriptorParameterIndices::BytecodeArray,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1096_VALUE.p() }),
        );
        let feedback_offset =
            Self::unchecked_parameter(this, BinaryOpWithEmbeddedFeedbackDescriptorParameterIndices::FeedbackOffset);
        rt::object!(
            binop_asm = BinaryOpAssembler::construct(CodeAssembler::state(&raw mut (*this).base.base_code_assembler))
        );
        let result: TNode<Object> = {
            rt::temp!(t, function_2<TNode<Context>>);
            rt::temp!(t_2, function_102);
            function_2::<TNode<Context>>::construct::<GenerateExponentiateWithFeedbackImplClosure>(
                t.p(),
                GenerateExponentiateWithFeedbackImplClosure { context: &raw mut context },
            );
            BinaryOpAssembler::generate_exponentiate_with_feedback(
                binop_asm,
                t.live(),
                lhs,
                rhs,
                {
                    BinaryOpAssembler::make_embedded_feedback_updater(
                        t_2.p(),
                        binop_asm,
                        bytecode_array,
                        feedback_offset,
                    );
                    t_2.live()
                },
                false,
            )
        };
        CodeAssembler::return_(&raw mut (*this).base.base_code_assembler, result);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { CodeStubAssembler::destroy(this as *mut CodeStubAssembler); }
}

impl Call<TNode<Context>, 0> for GenerateExponentiateWithFeedbackImplClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self) -> TNode<Context> { GenerateExponentiateWithFeedbackImplClosure::call(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GenerateExponentiateWithFeedbackImplClosure {
    pub context: *mut TNode<Context>,
}

impl GenerateExponentiateWithFeedbackImplClosure {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode<Context> { *(*this).context }
}

impl ExponentiateWithFeedbackAssembler {
    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::construct(this as *mut CodeStubAssembler, state);
    }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        this: *mut Self,
        index: BinaryOpWithEmbeddedFeedbackDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<T>
    where
        CodeAssembler: Parameter<T>,
    {
        <CodeAssembler as Parameter<T>>::parameter(&raw mut (*this).base.base_code_assembler, index as i32, loc)
    }

    #[inline]
    pub unsafe fn unchecked_parameter(
        this: *mut Self,
        index: BinaryOpWithEmbeddedFeedbackDescriptorParameterIndices,
    ) -> TNode<IntPtrT> {
        CodeAssembler::unchecked_parameter::<IntPtrT>(&raw mut (*this).base.base_code_assembler, index as i32)
    }
}

impl rt::Destroy for ExponentiateWithFeedbackAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ExponentiateWithFeedbackAssembler) { ExponentiateWithFeedbackAssembler::destroy(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitwiseOrWithFeedbackAssembler {
    pub base: CodeStubAssembler,
}

impl BitwiseOrWithFeedbackAssembler {
    pub unsafe fn generate_bitwise_or_with_feedback_impl(this: *mut Self) {
        let lhs = Self::parameter::<Object>(
            this,
            BinaryOpWithEmbeddedFeedbackDescriptorParameterIndices::Left,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1426_VALUE.p() }),
        );
        let rhs = Self::parameter::<Object>(
            this,
            BinaryOpWithEmbeddedFeedbackDescriptorParameterIndices::Right,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1426_VALUE.p() }),
        );
        let mut context = Self::parameter::<Context>(
            this,
            BinaryOpWithEmbeddedFeedbackDescriptorParameterIndices::Context,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1426_VALUE.p() }),
        );
        let bytecode_array = Self::parameter::<BytecodeArray>(
            this,
            BinaryOpWithEmbeddedFeedbackDescriptorParameterIndices::BytecodeArray,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1426_VALUE.p() }),
        );
        let feedback_offset =
            Self::unchecked_parameter(this, BinaryOpWithEmbeddedFeedbackDescriptorParameterIndices::FeedbackOffset);
        rt::object!(
            binop_asm = BinaryOpAssembler::construct(CodeAssembler::state(&raw mut (*this).base.base_code_assembler))
        );
        let result: TNode<Object> = {
            rt::temp!(t, function_2<TNode<Context>>);
            rt::temp!(t_2, function_102);
            function_2::<TNode<Context>>::construct::<GenerateBitwiseOrWithFeedbackImplClosure>(
                t.p(),
                GenerateBitwiseOrWithFeedbackImplClosure { context: &raw mut context },
            );
            BinaryOpAssembler::generate_bitwise_or_with_feedback(
                binop_asm,
                t.live(),
                lhs,
                rhs,
                {
                    BinaryOpAssembler::make_embedded_feedback_updater(
                        t_2.p(),
                        binop_asm,
                        bytecode_array,
                        feedback_offset,
                    );
                    t_2.live()
                },
                false,
            )
        };
        CodeAssembler::return_(&raw mut (*this).base.base_code_assembler, result);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { CodeStubAssembler::destroy(this as *mut CodeStubAssembler); }
}

impl Generate {
    pub unsafe fn BitwiseOr_WithFeedback(state: *mut CodeAssemblerState) {
        rt::object!(assembler = BitwiseOrWithFeedbackAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"BitwiseOr_WithFeedback".as_ptr(),
            c"../../src/builtins/builtins-number-gen.cc".as_ptr(),
            89,
        );
        CodeStubAssembler::emit_builtin_prolog(assembler as *mut CodeStubAssembler, builtin::BitwiseOr_WithFeedback);
        BitwiseOrWithFeedbackAssembler::generate_bitwise_or_with_feedback_impl(assembler);
    }
}

impl Call<TNode<Context>, 0> for GenerateBitwiseOrWithFeedbackImplClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self) -> TNode<Context> { GenerateBitwiseOrWithFeedbackImplClosure::call(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GenerateBitwiseOrWithFeedbackImplClosure {
    pub context: *mut TNode<Context>,
}

impl GenerateBitwiseOrWithFeedbackImplClosure {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode<Context> { *(*this).context }
}

impl BitwiseOrWithFeedbackAssembler {
    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::construct(this as *mut CodeStubAssembler, state);
    }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        this: *mut Self,
        index: BinaryOpWithEmbeddedFeedbackDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<T>
    where
        CodeAssembler: Parameter<T>,
    {
        <CodeAssembler as Parameter<T>>::parameter(&raw mut (*this).base.base_code_assembler, index as i32, loc)
    }

    #[inline]
    pub unsafe fn unchecked_parameter(
        this: *mut Self,
        index: BinaryOpWithEmbeddedFeedbackDescriptorParameterIndices,
    ) -> TNode<IntPtrT> {
        CodeAssembler::unchecked_parameter::<IntPtrT>(&raw mut (*this).base.base_code_assembler, index as i32)
    }
}

impl rt::Destroy for BitwiseOrWithFeedbackAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut BitwiseOrWithFeedbackAssembler) { BitwiseOrWithFeedbackAssembler::destroy(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitwiseXorWithFeedbackAssembler {
    pub base: CodeStubAssembler,
}

impl BitwiseXorWithFeedbackAssembler {
    pub unsafe fn generate_bitwise_xor_with_feedback_impl(this: *mut Self) {
        let lhs = Self::parameter::<Object>(
            this,
            BinaryOpWithEmbeddedFeedbackDescriptorParameterIndices::Left,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_421_VALUE.p() }),
        );
        let rhs = Self::parameter::<Object>(
            this,
            BinaryOpWithEmbeddedFeedbackDescriptorParameterIndices::Right,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_421_VALUE.p() }),
        );
        let mut context = Self::parameter::<Context>(
            this,
            BinaryOpWithEmbeddedFeedbackDescriptorParameterIndices::Context,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_421_VALUE.p() }),
        );
        let bytecode_array = Self::parameter::<BytecodeArray>(
            this,
            BinaryOpWithEmbeddedFeedbackDescriptorParameterIndices::BytecodeArray,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_421_VALUE.p() }),
        );
        let feedback_offset =
            Self::unchecked_parameter(this, BinaryOpWithEmbeddedFeedbackDescriptorParameterIndices::FeedbackOffset);
        rt::object!(
            binop_asm = BinaryOpAssembler::construct(CodeAssembler::state(&raw mut (*this).base.base_code_assembler))
        );
        let result: TNode<Object> = {
            rt::temp!(t, function_2<TNode<Context>>);
            rt::temp!(t_2, function_102);
            function_2::<TNode<Context>>::construct::<GenerateBitwiseXorWithFeedbackImplClosure>(
                t.p(),
                GenerateBitwiseXorWithFeedbackImplClosure { context: &raw mut context },
            );
            BinaryOpAssembler::generate_bitwise_xor_with_feedback(
                binop_asm,
                t.live(),
                lhs,
                rhs,
                {
                    BinaryOpAssembler::make_embedded_feedback_updater(
                        t_2.p(),
                        binop_asm,
                        bytecode_array,
                        feedback_offset,
                    );
                    t_2.live()
                },
                false,
            )
        };
        CodeAssembler::return_(&raw mut (*this).base.base_code_assembler, result);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { CodeStubAssembler::destroy(this as *mut CodeStubAssembler); }
}

impl Generate {
    pub unsafe fn BitwiseXor_WithFeedback(state: *mut CodeAssemblerState) {
        rt::object!(assembler = BitwiseXorWithFeedbackAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"BitwiseXor_WithFeedback".as_ptr(),
            c"../../src/builtins/builtins-number-gen.cc".as_ptr(),
            90,
        );
        CodeStubAssembler::emit_builtin_prolog(assembler as *mut CodeStubAssembler, builtin::BitwiseXor_WithFeedback);
        BitwiseXorWithFeedbackAssembler::generate_bitwise_xor_with_feedback_impl(assembler);
    }
}

impl Call<TNode<Context>, 0> for GenerateBitwiseXorWithFeedbackImplClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self) -> TNode<Context> { GenerateBitwiseXorWithFeedbackImplClosure::call(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GenerateBitwiseXorWithFeedbackImplClosure {
    pub context: *mut TNode<Context>,
}

impl GenerateBitwiseXorWithFeedbackImplClosure {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode<Context> { *(*this).context }
}

impl BitwiseXorWithFeedbackAssembler {
    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::construct(this as *mut CodeStubAssembler, state);
    }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        this: *mut Self,
        index: BinaryOpWithEmbeddedFeedbackDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<T>
    where
        CodeAssembler: Parameter<T>,
    {
        <CodeAssembler as Parameter<T>>::parameter(&raw mut (*this).base.base_code_assembler, index as i32, loc)
    }

    #[inline]
    pub unsafe fn unchecked_parameter(
        this: *mut Self,
        index: BinaryOpWithEmbeddedFeedbackDescriptorParameterIndices,
    ) -> TNode<IntPtrT> {
        CodeAssembler::unchecked_parameter::<IntPtrT>(&raw mut (*this).base.base_code_assembler, index as i32)
    }
}

impl rt::Destroy for BitwiseXorWithFeedbackAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut BitwiseXorWithFeedbackAssembler) { BitwiseXorWithFeedbackAssembler::destroy(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitwiseAndWithFeedbackAssembler {
    pub base: CodeStubAssembler,
}

impl BitwiseAndWithFeedbackAssembler {
    pub unsafe fn generate_bitwise_and_with_feedback_impl(this: *mut Self) {
        let lhs = Self::parameter::<Object>(
            this,
            BinaryOpWithEmbeddedFeedbackDescriptorParameterIndices::Left,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_978_VALUE.p() }),
        );
        let rhs = Self::parameter::<Object>(
            this,
            BinaryOpWithEmbeddedFeedbackDescriptorParameterIndices::Right,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_978_VALUE.p() }),
        );
        let mut context = Self::parameter::<Context>(
            this,
            BinaryOpWithEmbeddedFeedbackDescriptorParameterIndices::Context,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_978_VALUE.p() }),
        );
        let bytecode_array = Self::parameter::<BytecodeArray>(
            this,
            BinaryOpWithEmbeddedFeedbackDescriptorParameterIndices::BytecodeArray,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_978_VALUE.p() }),
        );
        let feedback_offset =
            Self::unchecked_parameter(this, BinaryOpWithEmbeddedFeedbackDescriptorParameterIndices::FeedbackOffset);
        rt::object!(
            binop_asm = BinaryOpAssembler::construct(CodeAssembler::state(&raw mut (*this).base.base_code_assembler))
        );
        let result: TNode<Object> = {
            rt::temp!(t, function_2<TNode<Context>>);
            rt::temp!(t_2, function_102);
            function_2::<TNode<Context>>::construct::<GenerateBitwiseAndWithFeedbackImplClosure>(
                t.p(),
                GenerateBitwiseAndWithFeedbackImplClosure { context: &raw mut context },
            );
            BinaryOpAssembler::generate_bitwise_and_with_feedback(
                binop_asm,
                t.live(),
                lhs,
                rhs,
                {
                    BinaryOpAssembler::make_embedded_feedback_updater(
                        t_2.p(),
                        binop_asm,
                        bytecode_array,
                        feedback_offset,
                    );
                    t_2.live()
                },
                false,
            )
        };
        CodeAssembler::return_(&raw mut (*this).base.base_code_assembler, result);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { CodeStubAssembler::destroy(this as *mut CodeStubAssembler); }
}

impl Generate {
    pub unsafe fn BitwiseAnd_WithFeedback(state: *mut CodeAssemblerState) {
        rt::object!(assembler = BitwiseAndWithFeedbackAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"BitwiseAnd_WithFeedback".as_ptr(),
            c"../../src/builtins/builtins-number-gen.cc".as_ptr(),
            91,
        );
        CodeStubAssembler::emit_builtin_prolog(assembler as *mut CodeStubAssembler, builtin::BitwiseAnd_WithFeedback);
        BitwiseAndWithFeedbackAssembler::generate_bitwise_and_with_feedback_impl(assembler);
    }
}

impl Call<TNode<Context>, 0> for GenerateBitwiseAndWithFeedbackImplClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self) -> TNode<Context> { GenerateBitwiseAndWithFeedbackImplClosure::call(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GenerateBitwiseAndWithFeedbackImplClosure {
    pub context: *mut TNode<Context>,
}

impl GenerateBitwiseAndWithFeedbackImplClosure {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode<Context> { *(*this).context }
}

impl BitwiseAndWithFeedbackAssembler {
    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::construct(this as *mut CodeStubAssembler, state);
    }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        this: *mut Self,
        index: BinaryOpWithEmbeddedFeedbackDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<T>
    where
        CodeAssembler: Parameter<T>,
    {
        <CodeAssembler as Parameter<T>>::parameter(&raw mut (*this).base.base_code_assembler, index as i32, loc)
    }

    #[inline]
    pub unsafe fn unchecked_parameter(
        this: *mut Self,
        index: BinaryOpWithEmbeddedFeedbackDescriptorParameterIndices,
    ) -> TNode<IntPtrT> {
        CodeAssembler::unchecked_parameter::<IntPtrT>(&raw mut (*this).base.base_code_assembler, index as i32)
    }
}

impl rt::Destroy for BitwiseAndWithFeedbackAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut BitwiseAndWithFeedbackAssembler) { BitwiseAndWithFeedbackAssembler::destroy(this) }
}

impl Generate {
    pub unsafe fn ShiftLeft_WithFeedback(state: *mut CodeAssemblerState) {
        rt::object!(assembler = ShiftLeftWithFeedbackAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"ShiftLeft_WithFeedback".as_ptr(),
            c"../../src/builtins/builtins-number-gen.cc".as_ptr(),
            92,
        );
        CodeStubAssembler::emit_builtin_prolog(assembler as *mut CodeStubAssembler, builtin::ShiftLeft_WithFeedback);
        ShiftLeftWithFeedbackAssembler::generate_shift_left_with_feedback_impl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ShiftLeftWithFeedbackAssembler {
    pub base: CodeStubAssembler,
}

impl ShiftLeftWithFeedbackAssembler {
    pub unsafe fn generate_shift_left_with_feedback_impl(this: *mut Self) {
        let lhs = Self::parameter::<Object>(
            this,
            BinaryOpWithEmbeddedFeedbackDescriptorParameterIndices::Left,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1496_VALUE.p() }),
        );
        let rhs = Self::parameter::<Object>(
            this,
            BinaryOpWithEmbeddedFeedbackDescriptorParameterIndices::Right,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1496_VALUE.p() }),
        );
        let mut context = Self::parameter::<Context>(
            this,
            BinaryOpWithEmbeddedFeedbackDescriptorParameterIndices::Context,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1496_VALUE.p() }),
        );
        let bytecode_array = Self::parameter::<BytecodeArray>(
            this,
            BinaryOpWithEmbeddedFeedbackDescriptorParameterIndices::BytecodeArray,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1496_VALUE.p() }),
        );
        let feedback_offset =
            Self::unchecked_parameter(this, BinaryOpWithEmbeddedFeedbackDescriptorParameterIndices::FeedbackOffset);
        rt::object!(
            binop_asm = BinaryOpAssembler::construct(CodeAssembler::state(&raw mut (*this).base.base_code_assembler))
        );
        let result: TNode<Object> = {
            rt::temp!(t, function_2<TNode<Context>>);
            rt::temp!(t_2, function_102);
            function_2::<TNode<Context>>::construct::<GenerateShiftLeftWithFeedbackImplClosure>(
                t.p(),
                GenerateShiftLeftWithFeedbackImplClosure { context: &raw mut context },
            );
            BinaryOpAssembler::generate_shift_left_with_feedback(
                binop_asm,
                t.live(),
                lhs,
                rhs,
                {
                    BinaryOpAssembler::make_embedded_feedback_updater(
                        t_2.p(),
                        binop_asm,
                        bytecode_array,
                        feedback_offset,
                    );
                    t_2.live()
                },
                false,
            )
        };
        CodeAssembler::return_(&raw mut (*this).base.base_code_assembler, result);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { CodeStubAssembler::destroy(this as *mut CodeStubAssembler); }
}

impl Call<TNode<Context>, 0> for GenerateShiftLeftWithFeedbackImplClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self) -> TNode<Context> { GenerateShiftLeftWithFeedbackImplClosure::call(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GenerateShiftLeftWithFeedbackImplClosure {
    pub context: *mut TNode<Context>,
}

impl GenerateShiftLeftWithFeedbackImplClosure {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode<Context> { *(*this).context }
}

impl ShiftLeftWithFeedbackAssembler {
    #[inline]
    pub unsafe fn parameter<T: Copy>(
        this: *mut Self,
        index: BinaryOpWithEmbeddedFeedbackDescriptorParameterIndices,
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

    #[inline]
    pub unsafe fn unchecked_parameter(
        this: *mut Self,
        index: BinaryOpWithEmbeddedFeedbackDescriptorParameterIndices,
    ) -> TNode<IntPtrT> {
        CodeAssembler::unchecked_parameter::<IntPtrT>(&raw mut (*this).base.base_code_assembler, index as i32)
    }
}

impl rt::Destroy for ShiftLeftWithFeedbackAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ShiftLeftWithFeedbackAssembler) { ShiftLeftWithFeedbackAssembler::destroy(this) }
}

impl Generate {
    pub unsafe fn ShiftRight_WithFeedback(state: *mut CodeAssemblerState) {
        rt::object!(assembler = ShiftRightWithFeedbackAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"ShiftRight_WithFeedback".as_ptr(),
            c"../../src/builtins/builtins-number-gen.cc".as_ptr(),
            93,
        );
        CodeStubAssembler::emit_builtin_prolog(assembler as *mut CodeStubAssembler, builtin::ShiftRight_WithFeedback);
        ShiftRightWithFeedbackAssembler::generate_shift_right_with_feedback_impl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ShiftRightWithFeedbackAssembler {
    pub base: CodeStubAssembler,
}

impl ShiftRightWithFeedbackAssembler {
    pub unsafe fn generate_shift_right_with_feedback_impl(this: *mut Self) {
        let lhs = Self::parameter::<Object>(
            this,
            BinaryOpWithEmbeddedFeedbackDescriptorParameterIndices::Left,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_338_VALUE.p() }),
        );
        let rhs = Self::parameter::<Object>(
            this,
            BinaryOpWithEmbeddedFeedbackDescriptorParameterIndices::Right,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_338_VALUE.p() }),
        );
        let mut context = Self::parameter::<Context>(
            this,
            BinaryOpWithEmbeddedFeedbackDescriptorParameterIndices::Context,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_338_VALUE.p() }),
        );
        let bytecode_array = Self::parameter::<BytecodeArray>(
            this,
            BinaryOpWithEmbeddedFeedbackDescriptorParameterIndices::BytecodeArray,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_338_VALUE.p() }),
        );
        let feedback_offset =
            Self::unchecked_parameter(this, BinaryOpWithEmbeddedFeedbackDescriptorParameterIndices::FeedbackOffset);
        rt::object!(
            binop_asm = BinaryOpAssembler::construct(CodeAssembler::state(&raw mut (*this).base.base_code_assembler))
        );
        let result: TNode<Object> = {
            rt::temp!(t, function_2<TNode<Context>>);
            rt::temp!(t_2, function_102);
            function_2::<TNode<Context>>::construct::<GenerateShiftRightWithFeedbackImplClosure>(
                t.p(),
                GenerateShiftRightWithFeedbackImplClosure { context: &raw mut context },
            );
            BinaryOpAssembler::generate_shift_right_with_feedback(
                binop_asm,
                t.live(),
                lhs,
                rhs,
                {
                    BinaryOpAssembler::make_embedded_feedback_updater(
                        t_2.p(),
                        binop_asm,
                        bytecode_array,
                        feedback_offset,
                    );
                    t_2.live()
                },
                false,
            )
        };
        CodeAssembler::return_(&raw mut (*this).base.base_code_assembler, result);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { CodeStubAssembler::destroy(this as *mut CodeStubAssembler); }
}

impl Call<TNode<Context>, 0> for GenerateShiftRightWithFeedbackImplClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self) -> TNode<Context> { GenerateShiftRightWithFeedbackImplClosure::call(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GenerateShiftRightWithFeedbackImplClosure {
    pub context: *mut TNode<Context>,
}

impl GenerateShiftRightWithFeedbackImplClosure {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode<Context> { *(*this).context }
}

impl ShiftRightWithFeedbackAssembler {
    #[inline]
    pub unsafe fn parameter<T: Copy>(
        this: *mut Self,
        index: BinaryOpWithEmbeddedFeedbackDescriptorParameterIndices,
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

    #[inline]
    pub unsafe fn unchecked_parameter(
        this: *mut Self,
        index: BinaryOpWithEmbeddedFeedbackDescriptorParameterIndices,
    ) -> TNode<IntPtrT> {
        CodeAssembler::unchecked_parameter::<IntPtrT>(&raw mut (*this).base.base_code_assembler, index as i32)
    }
}

impl rt::Destroy for ShiftRightWithFeedbackAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ShiftRightWithFeedbackAssembler) { ShiftRightWithFeedbackAssembler::destroy(this) }
}

impl Generate {
    pub unsafe fn ShiftRightLogical_WithFeedback(state: *mut CodeAssemblerState) {
        rt::object!(assembler = ShiftRightLogicalWithFeedbackAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"ShiftRightLogical_WithFeedback".as_ptr(),
            c"../../src/builtins/builtins-number-gen.cc".as_ptr(),
            95,
        );
        CodeStubAssembler::emit_builtin_prolog(
            assembler as *mut CodeStubAssembler,
            builtin::ShiftRightLogical_WithFeedback,
        );
        ShiftRightLogicalWithFeedbackAssembler::generate_shift_right_logical_with_feedback_impl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ShiftRightLogicalWithFeedbackAssembler {
    pub base: CodeStubAssembler,
}

impl ShiftRightLogicalWithFeedbackAssembler {
    pub unsafe fn generate_shift_right_logical_with_feedback_impl(this: *mut Self) {
        let lhs = Self::parameter::<Object>(
            this,
            BinaryOpWithEmbeddedFeedbackDescriptorParameterIndices::Left,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1752_VALUE.p() }),
        );
        let rhs = Self::parameter::<Object>(
            this,
            BinaryOpWithEmbeddedFeedbackDescriptorParameterIndices::Right,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1752_VALUE.p() }),
        );
        let mut context = Self::parameter::<Context>(
            this,
            BinaryOpWithEmbeddedFeedbackDescriptorParameterIndices::Context,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1752_VALUE.p() }),
        );
        let bytecode_array = Self::parameter::<BytecodeArray>(
            this,
            BinaryOpWithEmbeddedFeedbackDescriptorParameterIndices::BytecodeArray,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1752_VALUE.p() }),
        );
        let feedback_offset =
            Self::unchecked_parameter(this, BinaryOpWithEmbeddedFeedbackDescriptorParameterIndices::FeedbackOffset);
        rt::object!(
            binop_asm = BinaryOpAssembler::construct(CodeAssembler::state(&raw mut (*this).base.base_code_assembler))
        );
        let result: TNode<Object> = {
            rt::temp!(t, function_2<TNode<Context>>);
            rt::temp!(t_2, function_102);
            function_2::<TNode<Context>>::construct::<GenerateShiftRightLogicalWithFeedbackImplClosure>(
                t.p(),
                GenerateShiftRightLogicalWithFeedbackImplClosure { context: &raw mut context },
            );
            BinaryOpAssembler::generate_shift_right_logical_with_feedback(
                binop_asm,
                t.live(),
                lhs,
                rhs,
                {
                    BinaryOpAssembler::make_embedded_feedback_updater(
                        t_2.p(),
                        binop_asm,
                        bytecode_array,
                        feedback_offset,
                    );
                    t_2.live()
                },
                false,
            )
        };
        CodeAssembler::return_(&raw mut (*this).base.base_code_assembler, result);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { CodeStubAssembler::destroy(this as *mut CodeStubAssembler); }
}

impl Call<TNode<Context>, 0> for GenerateShiftRightLogicalWithFeedbackImplClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self) -> TNode<Context> { GenerateShiftRightLogicalWithFeedbackImplClosure::call(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GenerateShiftRightLogicalWithFeedbackImplClosure {
    pub context: *mut TNode<Context>,
}

impl GenerateShiftRightLogicalWithFeedbackImplClosure {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode<Context> { *(*this).context }
}

impl ShiftRightLogicalWithFeedbackAssembler {
    #[inline]
    pub unsafe fn parameter<T: Copy>(
        this: *mut Self,
        index: BinaryOpWithEmbeddedFeedbackDescriptorParameterIndices,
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

    #[inline]
    pub unsafe fn unchecked_parameter(
        this: *mut Self,
        index: BinaryOpWithEmbeddedFeedbackDescriptorParameterIndices,
    ) -> TNode<IntPtrT> {
        CodeAssembler::unchecked_parameter::<IntPtrT>(&raw mut (*this).base.base_code_assembler, index as i32)
    }
}

impl rt::Destroy for ShiftRightLogicalWithFeedbackAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ShiftRightLogicalWithFeedbackAssembler) {
        ShiftRightLogicalWithFeedbackAssembler::destroy(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AddGenericBaselineAssembler {
    pub base: CodeStubAssembler,
}

impl AddGenericBaselineAssembler {
    pub unsafe fn generate_add_generic_baseline_impl(this: *mut Self) {
        let lhs = Self::parameter(
            this,
            BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices::Left,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1065_VALUE.p() }),
        );
        let rhs = Self::parameter(
            this,
            BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices::Right,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1065_VALUE.p() }),
        );
        let feedback_offset = Self::unchecked_parameter(
            this,
            BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices::FeedbackOffset,
        );
        rt::object!(
            binop_asm = BinaryOpAssembler::construct(CodeAssembler::state(&raw mut (*this).base.base_code_assembler))
        );
        let result: TNode<Object> = {
            rt::temp!(t, function_2<TNode<Context>>);
            rt::temp!(t_2, function_102);
            function_2::<TNode<Context>>::construct::<GenerateAddGenericBaselineImplClosure>(
                t.p(),
                GenerateAddGenericBaselineImplClosure { this_: this },
            );
            BinaryOpAssembler::generate_add_with_feedback(
                binop_asm,
                t.live(),
                lhs,
                rhs,
                {
                    BinaryOpAssembler::make_embedded_feedback_updater(
                        t_2.p(),
                        binop_asm,
                        CodeStubAssembler::load_bytecode_array_from_baseline(this as *mut CodeStubAssembler),
                        feedback_offset,
                    );
                    t_2.live()
                },
                false,
            )
        };
        CodeAssembler::return_(&raw mut (*this).base.base_code_assembler, result);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { CodeStubAssembler::destroy(this as *mut CodeStubAssembler); }
}

impl Generate {
    pub unsafe fn Add_Generic_Baseline(state: *mut CodeAssemblerState) {
        rt::object!(assembler = AddGenericBaselineAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"Add_Generic_Baseline".as_ptr(),
            c"../../src/builtins/builtins-number-gen.cc".as_ptr(),
            114,
        );
        CodeStubAssembler::emit_builtin_prolog(assembler as *mut CodeStubAssembler, builtin::Add_Generic_Baseline);
        AddGenericBaselineAssembler::generate_add_generic_baseline_impl(assembler);
    }
}

impl Call<TNode<Context>, 0> for GenerateAddGenericBaselineImplClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self) -> TNode<Context> { GenerateAddGenericBaselineImplClosure::call(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GenerateAddGenericBaselineImplClosure {
    pub this_: *mut AddGenericBaselineAssembler,
}

impl GenerateAddGenericBaselineImplClosure {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode<Context> {
        CodeStubAssembler::load_context_from_baseline((*this).this_ as *mut CodeStubAssembler)
    }
}

impl AddGenericBaselineAssembler {
    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::construct(this as *mut CodeStubAssembler, state);
    }

    #[inline]
    pub unsafe fn parameter(
        this: *mut Self,
        index: BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Object> {
        CodeAssembler::parameter_object(&raw mut (*this).base.base_code_assembler, index as i32, loc)
    }

    #[inline]
    pub unsafe fn unchecked_parameter(
        this: *mut Self,
        index: BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices,
    ) -> TNode<IntPtrT> {
        CodeAssembler::unchecked_parameter::<IntPtrT>(&raw mut (*this).base.base_code_assembler, index as i32)
    }
}

impl rt::Destroy for AddGenericBaselineAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut AddGenericBaselineAssembler) { AddGenericBaselineAssembler::destroy(this) }
}

impl Generate {
    pub unsafe fn Subtract_Generic_Baseline(state: *mut CodeAssemblerState) {
        rt::object!(assembler = SubtractGenericBaselineAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"Subtract_Generic_Baseline".as_ptr(),
            c"../../src/builtins/builtins-number-gen.cc".as_ptr(),
            115,
        );
        CodeStubAssembler::emit_builtin_prolog(assembler as *mut CodeStubAssembler, builtin::Subtract_Generic_Baseline);
        SubtractGenericBaselineAssembler::generate_subtract_generic_baseline_impl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SubtractGenericBaselineAssembler {
    pub base: CodeStubAssembler,
}

impl SubtractGenericBaselineAssembler {
    pub unsafe fn generate_subtract_generic_baseline_impl(this: *mut Self) {
        let lhs = Self::parameter(
            this,
            BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices::Left,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_586_VALUE.p() }),
        );
        let rhs = Self::parameter(
            this,
            BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices::Right,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_586_VALUE.p() }),
        );
        let feedback_offset = Self::unchecked_parameter(
            this,
            BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices::FeedbackOffset,
        );
        rt::object!(
            binop_asm = BinaryOpAssembler::construct(CodeAssembler::state(&raw mut (*this).base.base_code_assembler))
        );
        let result: TNode<Object> = {
            rt::temp!(t, function_2<TNode<Context>>);
            rt::temp!(t_2, function_102);
            function_2::<TNode<Context>>::construct::<GenerateSubtractGenericBaselineImplClosure>(
                t.p(),
                GenerateSubtractGenericBaselineImplClosure { this_: this },
            );
            BinaryOpAssembler::generate_subtract_with_feedback(
                binop_asm,
                t.live(),
                lhs,
                rhs,
                {
                    BinaryOpAssembler::make_embedded_feedback_updater(
                        t_2.p(),
                        binop_asm,
                        CodeStubAssembler::load_bytecode_array_from_baseline(this as *mut CodeStubAssembler),
                        feedback_offset,
                    );
                    t_2.live()
                },
                false,
            )
        };
        CodeAssembler::return_(&raw mut (*this).base.base_code_assembler, result);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { CodeStubAssembler::destroy(this as *mut CodeStubAssembler); }
}

impl Call<TNode<Context>, 0> for GenerateSubtractGenericBaselineImplClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self) -> TNode<Context> { GenerateSubtractGenericBaselineImplClosure::call(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GenerateSubtractGenericBaselineImplClosure {
    pub this_: *mut SubtractGenericBaselineAssembler,
}

impl GenerateSubtractGenericBaselineImplClosure {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode<Context> {
        CodeStubAssembler::load_context_from_baseline((*this).this_ as *mut CodeStubAssembler)
    }
}

impl SubtractGenericBaselineAssembler {
    #[inline]
    pub unsafe fn parameter(
        this: *mut Self,
        index: BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices,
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
        index: BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices,
    ) -> TNode<IntPtrT> {
        CodeAssembler::unchecked_parameter::<IntPtrT>(&raw mut (*this).base.base_code_assembler, index as i32)
    }
}

impl rt::Destroy for SubtractGenericBaselineAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut SubtractGenericBaselineAssembler) { SubtractGenericBaselineAssembler::destroy(this) }
}

impl Generate {
    pub unsafe fn Multiply_Generic_Baseline(state: *mut CodeAssemblerState) {
        rt::object!(assembler = MultiplyGenericBaselineAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"Multiply_Generic_Baseline".as_ptr(),
            c"../../src/builtins/builtins-number-gen.cc".as_ptr(),
            116,
        );
        CodeStubAssembler::emit_builtin_prolog(assembler as *mut CodeStubAssembler, builtin::Multiply_Generic_Baseline);
        MultiplyGenericBaselineAssembler::generate_multiply_generic_baseline_impl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MultiplyGenericBaselineAssembler {
    pub base: CodeStubAssembler,
}

impl MultiplyGenericBaselineAssembler {
    pub unsafe fn generate_multiply_generic_baseline_impl(this: *mut Self) {
        let lhs = Self::parameter(
            this,
            BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices::Left,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_380_VALUE.p() }),
        );
        let rhs = Self::parameter(
            this,
            BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices::Right,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_380_VALUE.p() }),
        );
        let feedback_offset = Self::unchecked_parameter(
            this,
            BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices::FeedbackOffset,
        );
        rt::object!(
            binop_asm = BinaryOpAssembler::construct(CodeAssembler::state(&raw mut (*this).base.base_code_assembler))
        );
        let result: TNode<Object> = {
            rt::temp!(t, function_2<TNode<Context>>);
            rt::temp!(t_2, function_102);
            function_2::<TNode<Context>>::construct::<GenerateMultiplyGenericBaselineImplClosure>(
                t.p(),
                GenerateMultiplyGenericBaselineImplClosure { this_: this },
            );
            BinaryOpAssembler::generate_multiply_with_feedback(
                binop_asm,
                t.live(),
                lhs,
                rhs,
                {
                    BinaryOpAssembler::make_embedded_feedback_updater(
                        t_2.p(),
                        binop_asm,
                        CodeStubAssembler::load_bytecode_array_from_baseline(this as *mut CodeStubAssembler),
                        feedback_offset,
                    );
                    t_2.live()
                },
                false,
            )
        };
        CodeAssembler::return_(&raw mut (*this).base.base_code_assembler, result);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { CodeStubAssembler::destroy(this as *mut CodeStubAssembler); }
}

impl Call<TNode<Context>, 0> for GenerateMultiplyGenericBaselineImplClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self) -> TNode<Context> { GenerateMultiplyGenericBaselineImplClosure::call(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GenerateMultiplyGenericBaselineImplClosure {
    pub this_: *mut MultiplyGenericBaselineAssembler,
}

impl GenerateMultiplyGenericBaselineImplClosure {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode<Context> {
        CodeStubAssembler::load_context_from_baseline((*this).this_ as *mut CodeStubAssembler)
    }
}

impl MultiplyGenericBaselineAssembler {
    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::construct(this as *mut CodeStubAssembler, state);
    }

    #[inline]
    pub unsafe fn parameter(
        this: *mut Self,
        index: BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Object> {
        CodeAssembler::parameter_object(&raw mut (*this).base.base_code_assembler, index as i32, loc)
    }

    #[inline]
    pub unsafe fn unchecked_parameter(
        this: *mut Self,
        index: BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices,
    ) -> TNode<IntPtrT> {
        CodeAssembler::unchecked_parameter::<IntPtrT>(&raw mut (*this).base.base_code_assembler, index as i32)
    }
}

impl rt::Destroy for MultiplyGenericBaselineAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut MultiplyGenericBaselineAssembler) { MultiplyGenericBaselineAssembler::destroy(this) }
}

impl Generate {
    pub unsafe fn Divide_Generic_Baseline(state: *mut CodeAssemblerState) {
        rt::object!(assembler = DivideGenericBaselineAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"Divide_Generic_Baseline".as_ptr(),
            c"../../src/builtins/builtins-number-gen.cc".as_ptr(),
            117,
        );
        CodeStubAssembler::emit_builtin_prolog(assembler as *mut CodeStubAssembler, builtin::Divide_Generic_Baseline);
        DivideGenericBaselineAssembler::generate_divide_generic_baseline_impl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DivideGenericBaselineAssembler {
    pub base: CodeStubAssembler,
}

impl DivideGenericBaselineAssembler {
    pub unsafe fn generate_divide_generic_baseline_impl(this: *mut Self) {
        let lhs = Self::parameter(
            this,
            BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices::Left,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_424_VALUE.p() }),
        );
        let rhs = Self::parameter(
            this,
            BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices::Right,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_424_VALUE.p() }),
        );
        let feedback_offset = Self::unchecked_parameter(
            this,
            BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices::FeedbackOffset,
        );
        rt::object!(
            binop_asm = BinaryOpAssembler::construct(CodeAssembler::state(&raw mut (*this).base.base_code_assembler))
        );
        let result: TNode<Object> = {
            rt::temp!(t, function_2<TNode<Context>>);
            rt::temp!(t_2, function_102);
            function_2::<TNode<Context>>::construct::<GenerateDivideGenericBaselineImplClosure>(
                t.p(),
                GenerateDivideGenericBaselineImplClosure { this_: this },
            );
            BinaryOpAssembler::generate_divide_with_feedback(
                binop_asm,
                t.live(),
                lhs,
                rhs,
                {
                    BinaryOpAssembler::make_embedded_feedback_updater(
                        t_2.p(),
                        binop_asm,
                        CodeStubAssembler::load_bytecode_array_from_baseline(this as *mut CodeStubAssembler),
                        feedback_offset,
                    );
                    t_2.live()
                },
                false,
            )
        };
        CodeAssembler::return_(&raw mut (*this).base.base_code_assembler, result);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { CodeStubAssembler::destroy(this as *mut CodeStubAssembler); }
}

impl Call<TNode<Context>, 0> for GenerateDivideGenericBaselineImplClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self) -> TNode<Context> { GenerateDivideGenericBaselineImplClosure::call(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GenerateDivideGenericBaselineImplClosure {
    pub this_: *mut DivideGenericBaselineAssembler,
}

impl GenerateDivideGenericBaselineImplClosure {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode<Context> {
        CodeStubAssembler::load_context_from_baseline((*this).this_ as *mut CodeStubAssembler)
    }
}

impl DivideGenericBaselineAssembler {
    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::construct(this as *mut CodeStubAssembler, state);
    }

    #[inline]
    pub unsafe fn parameter(
        this: *mut Self,
        index: BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Object> {
        CodeAssembler::parameter_object(&raw mut (*this).base.base_code_assembler, index as i32, loc)
    }

    #[inline]
    pub unsafe fn unchecked_parameter(
        this: *mut Self,
        index: BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices,
    ) -> TNode<IntPtrT> {
        CodeAssembler::unchecked_parameter::<IntPtrT>(&raw mut (*this).base.base_code_assembler, index as i32)
    }
}

impl rt::Destroy for DivideGenericBaselineAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut DivideGenericBaselineAssembler) { DivideGenericBaselineAssembler::destroy(this) }
}

impl Generate {
    pub unsafe fn Modulus_Generic_Baseline(state: *mut CodeAssemblerState) {
        rt::object!(assembler = ModulusGenericBaselineAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"Modulus_Generic_Baseline".as_ptr(),
            c"../../src/builtins/builtins-number-gen.cc".as_ptr(),
            118,
        );
        CodeStubAssembler::emit_builtin_prolog(assembler as *mut CodeStubAssembler, builtin::Modulus_Generic_Baseline);
        ModulusGenericBaselineAssembler::generate_modulus_generic_baseline_impl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ModulusGenericBaselineAssembler {
    pub base: CodeStubAssembler,
}

impl ModulusGenericBaselineAssembler {
    pub unsafe fn generate_modulus_generic_baseline_impl(this: *mut Self) {
        let lhs = Self::parameter(
            this,
            BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices::Left,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_547_VALUE.p() }),
        );
        let rhs = Self::parameter(
            this,
            BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices::Right,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_547_VALUE.p() }),
        );
        let feedback_offset = Self::unchecked_parameter(
            this,
            BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices::FeedbackOffset,
        );
        rt::object!(
            binop_asm = BinaryOpAssembler::construct(CodeAssembler::state(&raw mut (*this).base.base_code_assembler))
        );
        let result: TNode<Object> = {
            rt::temp!(t, function_2<TNode<Context>>);
            rt::temp!(t_2, function_102);
            function_2::<TNode<Context>>::construct::<GenerateModulusGenericBaselineImplClosure>(
                t.p(),
                GenerateModulusGenericBaselineImplClosure { this_: this },
            );
            BinaryOpAssembler::generate_modulus_with_feedback(
                binop_asm,
                t.live(),
                lhs,
                rhs,
                {
                    BinaryOpAssembler::make_embedded_feedback_updater(
                        t_2.p(),
                        binop_asm,
                        CodeStubAssembler::load_bytecode_array_from_baseline(this as *mut CodeStubAssembler),
                        feedback_offset,
                    );
                    t_2.live()
                },
                false,
            )
        };
        CodeAssembler::return_(&raw mut (*this).base.base_code_assembler, result);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { CodeStubAssembler::destroy(this as *mut CodeStubAssembler); }
}

impl Call<TNode<Context>, 0> for GenerateModulusGenericBaselineImplClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self) -> TNode<Context> { GenerateModulusGenericBaselineImplClosure::call(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GenerateModulusGenericBaselineImplClosure {
    pub this_: *mut ModulusGenericBaselineAssembler,
}

impl GenerateModulusGenericBaselineImplClosure {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode<Context> {
        CodeStubAssembler::load_context_from_baseline((*this).this_ as *mut CodeStubAssembler)
    }
}

impl ModulusGenericBaselineAssembler {
    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::construct(this as *mut CodeStubAssembler, state);
    }

    #[inline]
    pub unsafe fn parameter(
        this: *mut Self,
        index: BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Object> {
        CodeAssembler::parameter_object(&raw mut (*this).base.base_code_assembler, index as i32, loc)
    }

    #[inline]
    pub unsafe fn unchecked_parameter(
        this: *mut Self,
        index: BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices,
    ) -> TNode<IntPtrT> {
        CodeAssembler::unchecked_parameter::<IntPtrT>(&raw mut (*this).base.base_code_assembler, index as i32)
    }
}

impl rt::Destroy for ModulusGenericBaselineAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ModulusGenericBaselineAssembler) { ModulusGenericBaselineAssembler::destroy(this) }
}

impl Generate {
    pub unsafe fn Exponentiate_Generic_Baseline(state: *mut CodeAssemblerState) {
        rt::object!(assembler = ExponentiateGenericBaselineAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"Exponentiate_Generic_Baseline".as_ptr(),
            c"../../src/builtins/builtins-number-gen.cc".as_ptr(),
            119,
        );
        CodeStubAssembler::emit_builtin_prolog(
            assembler as *mut CodeStubAssembler,
            builtin::Exponentiate_Generic_Baseline,
        );
        ExponentiateGenericBaselineAssembler::generate_exponentiate_generic_baseline_impl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExponentiateGenericBaselineAssembler {
    pub base: CodeStubAssembler,
}

impl ExponentiateGenericBaselineAssembler {
    pub unsafe fn generate_exponentiate_generic_baseline_impl(this: *mut Self) {
        let lhs = Self::parameter(
            this,
            BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices::Left,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_791_VALUE.p() }),
        );
        let rhs = Self::parameter(
            this,
            BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices::Right,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_791_VALUE.p() }),
        );
        let feedback_offset = Self::unchecked_parameter(
            this,
            BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices::FeedbackOffset,
        );
        rt::object!(
            binop_asm = BinaryOpAssembler::construct(CodeAssembler::state(&raw mut (*this).base.base_code_assembler))
        );
        let result: TNode<Object> = {
            rt::temp!(t, function_2<TNode<Context>>);
            rt::temp!(t_2, function_102);
            function_2::<TNode<Context>>::construct::<GenerateExponentiateGenericBaselineImplClosure>(
                t.p(),
                GenerateExponentiateGenericBaselineImplClosure { this_: this },
            );
            BinaryOpAssembler::generate_exponentiate_with_feedback(
                binop_asm,
                t.live(),
                lhs,
                rhs,
                {
                    BinaryOpAssembler::make_embedded_feedback_updater(
                        t_2.p(),
                        binop_asm,
                        CodeStubAssembler::load_bytecode_array_from_baseline(this as *mut CodeStubAssembler),
                        feedback_offset,
                    );
                    t_2.live()
                },
                false,
            )
        };
        CodeAssembler::return_(&raw mut (*this).base.base_code_assembler, result);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { CodeStubAssembler::destroy(this as *mut CodeStubAssembler); }
}

impl Call<TNode<Context>, 0> for GenerateExponentiateGenericBaselineImplClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self) -> TNode<Context> { GenerateExponentiateGenericBaselineImplClosure::call(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GenerateExponentiateGenericBaselineImplClosure {
    pub this_: *mut ExponentiateGenericBaselineAssembler,
}

impl GenerateExponentiateGenericBaselineImplClosure {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode<Context> {
        CodeStubAssembler::load_context_from_baseline((*this).this_ as *mut CodeStubAssembler)
    }
}

impl ExponentiateGenericBaselineAssembler {
    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::construct(this as *mut CodeStubAssembler, state);
    }

    #[inline]
    pub unsafe fn parameter(
        this: *mut Self,
        index: BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Object> {
        CodeAssembler::parameter_object(&raw mut (*this).base.base_code_assembler, index as i32, loc)
    }

    #[inline]
    pub unsafe fn unchecked_parameter(
        this: *mut Self,
        index: BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices,
    ) -> TNode<IntPtrT> {
        CodeAssembler::unchecked_parameter::<IntPtrT>(&raw mut (*this).base.base_code_assembler, index as i32)
    }
}

impl rt::Destroy for ExponentiateGenericBaselineAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ExponentiateGenericBaselineAssembler) {
        ExponentiateGenericBaselineAssembler::destroy(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitwiseOrGenericBaselineAssembler {
    pub base: CodeStubAssembler,
}

impl BitwiseOrGenericBaselineAssembler {
    pub unsafe fn generate_bitwise_or_generic_baseline_impl(this: *mut Self) {
        let lhs = Self::parameter(
            this,
            BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices::Left,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_102_VALUE.p() }),
        );
        let rhs = Self::parameter(
            this,
            BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices::Right,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_102_VALUE.p() }),
        );
        let feedback_offset = Self::unchecked_parameter(
            this,
            BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices::FeedbackOffset,
        );
        rt::object!(
            binop_asm = BinaryOpAssembler::construct(CodeAssembler::state(&raw mut (*this).base.base_code_assembler))
        );
        let result: TNode<Object> = {
            rt::temp!(t, function_2<TNode<Context>>);
            rt::temp!(t_2, function_102);
            function_2::<TNode<Context>>::construct::<GenerateBitwiseOrGenericBaselineImplClosure>(
                t.p(),
                GenerateBitwiseOrGenericBaselineImplClosure { this_: this },
            );
            BinaryOpAssembler::generate_bitwise_or_with_feedback(
                binop_asm,
                t.live(),
                lhs,
                rhs,
                {
                    BinaryOpAssembler::make_embedded_feedback_updater(
                        t_2.p(),
                        binop_asm,
                        CodeStubAssembler::load_bytecode_array_from_baseline(this as *mut CodeStubAssembler),
                        feedback_offset,
                    );
                    t_2.live()
                },
                false,
            )
        };
        CodeAssembler::return_(&raw mut (*this).base.base_code_assembler, result);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { CodeStubAssembler::destroy(this as *mut CodeStubAssembler); }
}

impl Generate {
    pub unsafe fn BitwiseOr_Generic_Baseline(state: *mut CodeAssemblerState) {
        rt::object!(assembler = BitwiseOrGenericBaselineAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"BitwiseOr_Generic_Baseline".as_ptr(),
            c"../../src/builtins/builtins-number-gen.cc".as_ptr(),
            120,
        );
        CodeStubAssembler::emit_builtin_prolog(
            assembler as *mut CodeStubAssembler,
            builtin::BitwiseOr_Generic_Baseline,
        );
        BitwiseOrGenericBaselineAssembler::generate_bitwise_or_generic_baseline_impl(assembler);
    }
}

impl Call<TNode<Context>, 0> for GenerateBitwiseOrGenericBaselineImplClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self) -> TNode<Context> { GenerateBitwiseOrGenericBaselineImplClosure::call(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GenerateBitwiseOrGenericBaselineImplClosure {
    pub this_: *mut BitwiseOrGenericBaselineAssembler,
}

impl GenerateBitwiseOrGenericBaselineImplClosure {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode<Context> {
        CodeStubAssembler::load_context_from_baseline((*this).this_ as *mut CodeStubAssembler)
    }
}

impl BitwiseOrGenericBaselineAssembler {
    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::construct(this as *mut CodeStubAssembler, state);
    }

    #[inline]
    pub unsafe fn parameter(
        this: *mut Self,
        index: BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Object> {
        CodeAssembler::parameter_object(&raw mut (*this).base.base_code_assembler, index as i32, loc)
    }

    #[inline]
    pub unsafe fn unchecked_parameter(
        this: *mut Self,
        index: BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices,
    ) -> TNode<IntPtrT> {
        CodeAssembler::unchecked_parameter::<IntPtrT>(&raw mut (*this).base.base_code_assembler, index as i32)
    }
}

impl rt::Destroy for BitwiseOrGenericBaselineAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut BitwiseOrGenericBaselineAssembler) { BitwiseOrGenericBaselineAssembler::destroy(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitwiseXorGenericBaselineAssembler {
    pub base: CodeStubAssembler,
}

impl BitwiseXorGenericBaselineAssembler {
    pub unsafe fn generate_bitwise_xor_generic_baseline_impl(this: *mut Self) {
        let lhs = Self::parameter(
            this,
            BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices::Left,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1690_VALUE.p() }),
        );
        let rhs = Self::parameter(
            this,
            BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices::Right,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1690_VALUE.p() }),
        );
        let feedback_offset = Self::unchecked_parameter(
            this,
            BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices::FeedbackOffset,
        );
        rt::object!(
            binop_asm = BinaryOpAssembler::construct(CodeAssembler::state(&raw mut (*this).base.base_code_assembler))
        );
        let result: TNode<Object> = {
            rt::temp!(t, function_2<TNode<Context>>);
            rt::temp!(t_2, function_102);
            function_2::<TNode<Context>>::construct::<GenerateBitwiseXorGenericBaselineImplClosure>(
                t.p(),
                GenerateBitwiseXorGenericBaselineImplClosure { this_: this },
            );
            BinaryOpAssembler::generate_bitwise_xor_with_feedback(
                binop_asm,
                t.live(),
                lhs,
                rhs,
                {
                    BinaryOpAssembler::make_embedded_feedback_updater(
                        t_2.p(),
                        binop_asm,
                        CodeStubAssembler::load_bytecode_array_from_baseline(this as *mut CodeStubAssembler),
                        feedback_offset,
                    );
                    t_2.live()
                },
                false,
            )
        };
        CodeAssembler::return_(&raw mut (*this).base.base_code_assembler, result);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { CodeStubAssembler::destroy(this as *mut CodeStubAssembler); }
}

impl Generate {
    pub unsafe fn BitwiseXor_Generic_Baseline(state: *mut CodeAssemblerState) {
        rt::object!(assembler = BitwiseXorGenericBaselineAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"BitwiseXor_Generic_Baseline".as_ptr(),
            c"../../src/builtins/builtins-number-gen.cc".as_ptr(),
            121,
        );
        CodeStubAssembler::emit_builtin_prolog(
            assembler as *mut CodeStubAssembler,
            builtin::BitwiseXor_Generic_Baseline,
        );
        BitwiseXorGenericBaselineAssembler::generate_bitwise_xor_generic_baseline_impl(assembler);
    }
}

impl Call<TNode<Context>, 0> for GenerateBitwiseXorGenericBaselineImplClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self) -> TNode<Context> { GenerateBitwiseXorGenericBaselineImplClosure::call(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GenerateBitwiseXorGenericBaselineImplClosure {
    pub this_: *mut BitwiseXorGenericBaselineAssembler,
}

impl GenerateBitwiseXorGenericBaselineImplClosure {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode<Context> {
        CodeStubAssembler::load_context_from_baseline((*this).this_ as *mut CodeStubAssembler)
    }
}

impl BitwiseXorGenericBaselineAssembler {
    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::construct(this as *mut CodeStubAssembler, state);
    }

    #[inline]
    pub unsafe fn parameter(
        this: *mut Self,
        index: BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Object> {
        CodeAssembler::parameter_object(&raw mut (*this).base.base_code_assembler, index as i32, loc)
    }

    #[inline]
    pub unsafe fn unchecked_parameter(
        this: *mut Self,
        index: BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices,
    ) -> TNode<IntPtrT> {
        CodeAssembler::unchecked_parameter::<IntPtrT>(&raw mut (*this).base.base_code_assembler, index as i32)
    }
}

impl rt::Destroy for BitwiseXorGenericBaselineAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut BitwiseXorGenericBaselineAssembler) {
        BitwiseXorGenericBaselineAssembler::destroy(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitwiseAndGenericBaselineAssembler {
    pub base: CodeStubAssembler,
}

impl BitwiseAndGenericBaselineAssembler {
    pub unsafe fn generate_bitwise_and_generic_baseline_impl(this: *mut Self) {
        let lhs = Self::parameter(
            this,
            BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices::Left,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1887_VALUE.p() }),
        );
        let rhs = Self::parameter(
            this,
            BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices::Right,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1887_VALUE.p() }),
        );
        let feedback_offset = Self::unchecked_parameter(
            this,
            BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices::FeedbackOffset,
        );
        rt::object!(
            binop_asm = BinaryOpAssembler::construct(CodeAssembler::state(&raw mut (*this).base.base_code_assembler))
        );
        let result: TNode<Object> = {
            rt::temp!(t, function_2<TNode<Context>>);
            rt::temp!(t_2, function_102);
            function_2::<TNode<Context>>::construct::<GenerateBitwiseAndGenericBaselineImplClosure>(
                t.p(),
                GenerateBitwiseAndGenericBaselineImplClosure { this_: this },
            );
            BinaryOpAssembler::generate_bitwise_and_with_feedback(
                binop_asm,
                t.live(),
                lhs,
                rhs,
                {
                    BinaryOpAssembler::make_embedded_feedback_updater(
                        t_2.p(),
                        binop_asm,
                        CodeStubAssembler::load_bytecode_array_from_baseline(this as *mut CodeStubAssembler),
                        feedback_offset,
                    );
                    t_2.live()
                },
                false,
            )
        };
        CodeAssembler::return_(&raw mut (*this).base.base_code_assembler, result);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { CodeStubAssembler::destroy(this as *mut CodeStubAssembler); }
}

impl Generate {
    pub unsafe fn BitwiseAnd_Generic_Baseline(state: *mut CodeAssemblerState) {
        rt::object!(assembler = BitwiseAndGenericBaselineAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"BitwiseAnd_Generic_Baseline".as_ptr(),
            c"../../src/builtins/builtins-number-gen.cc".as_ptr(),
            122,
        );
        CodeStubAssembler::emit_builtin_prolog(
            assembler as *mut CodeStubAssembler,
            builtin::BitwiseAnd_Generic_Baseline,
        );
        BitwiseAndGenericBaselineAssembler::generate_bitwise_and_generic_baseline_impl(assembler);
    }
}

impl Call<TNode<Context>, 0> for GenerateBitwiseAndGenericBaselineImplClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self) -> TNode<Context> { GenerateBitwiseAndGenericBaselineImplClosure::call(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GenerateBitwiseAndGenericBaselineImplClosure {
    pub this_: *mut BitwiseAndGenericBaselineAssembler,
}

impl GenerateBitwiseAndGenericBaselineImplClosure {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode<Context> {
        CodeStubAssembler::load_context_from_baseline((*this).this_ as *mut CodeStubAssembler)
    }
}

impl BitwiseAndGenericBaselineAssembler {
    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::construct(this as *mut CodeStubAssembler, state);
    }

    #[inline]
    pub unsafe fn parameter(
        this: *mut Self,
        index: BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Object> {
        CodeAssembler::parameter_object(&raw mut (*this).base.base_code_assembler, index as i32, loc)
    }

    #[inline]
    pub unsafe fn unchecked_parameter(
        this: *mut Self,
        index: BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices,
    ) -> TNode<IntPtrT> {
        CodeAssembler::unchecked_parameter::<IntPtrT>(&raw mut (*this).base.base_code_assembler, index as i32)
    }
}

impl rt::Destroy for BitwiseAndGenericBaselineAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut BitwiseAndGenericBaselineAssembler) {
        BitwiseAndGenericBaselineAssembler::destroy(this)
    }
}

impl Generate {
    pub unsafe fn ShiftLeft_Generic_Baseline(state: *mut CodeAssemblerState) {
        rt::object!(assembler = ShiftLeftGenericBaselineAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"ShiftLeft_Generic_Baseline".as_ptr(),
            c"../../src/builtins/builtins-number-gen.cc".as_ptr(),
            123,
        );
        CodeStubAssembler::emit_builtin_prolog(
            assembler as *mut CodeStubAssembler,
            builtin::ShiftLeft_Generic_Baseline,
        );
        ShiftLeftGenericBaselineAssembler::generate_shift_left_generic_baseline_impl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ShiftLeftGenericBaselineAssembler {
    pub base: CodeStubAssembler,
}

impl ShiftLeftGenericBaselineAssembler {
    pub unsafe fn generate_shift_left_generic_baseline_impl(this: *mut Self) {
        let lhs = Self::parameter(
            this,
            BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices::Left,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_271_VALUE.p() }),
        );
        let rhs = Self::parameter(
            this,
            BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices::Right,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_271_VALUE.p() }),
        );
        let feedback_offset = Self::unchecked_parameter(
            this,
            BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices::FeedbackOffset,
        );
        rt::object!(
            binop_asm = BinaryOpAssembler::construct(CodeAssembler::state(&raw mut (*this).base.base_code_assembler))
        );
        let result: TNode<Object> = {
            rt::temp!(t, function_2<TNode<Context>>);
            rt::temp!(t_2, function_102);
            function_2::<TNode<Context>>::construct::<GenerateShiftLeftGenericBaselineImplClosure>(
                t.p(),
                GenerateShiftLeftGenericBaselineImplClosure { this_: this },
            );
            BinaryOpAssembler::generate_shift_left_with_feedback(
                binop_asm,
                t.live(),
                lhs,
                rhs,
                {
                    BinaryOpAssembler::make_embedded_feedback_updater(
                        t_2.p(),
                        binop_asm,
                        CodeStubAssembler::load_bytecode_array_from_baseline(this as *mut CodeStubAssembler),
                        feedback_offset,
                    );
                    t_2.live()
                },
                false,
            )
        };
        CodeAssembler::return_(&raw mut (*this).base.base_code_assembler, result);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { CodeStubAssembler::destroy(this as *mut CodeStubAssembler); }
}

impl Call<TNode<Context>, 0> for GenerateShiftLeftGenericBaselineImplClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self) -> TNode<Context> { GenerateShiftLeftGenericBaselineImplClosure::call(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GenerateShiftLeftGenericBaselineImplClosure {
    pub this_: *mut ShiftLeftGenericBaselineAssembler,
}

impl GenerateShiftLeftGenericBaselineImplClosure {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode<Context> {
        CodeStubAssembler::load_context_from_baseline((*this).this_ as *mut CodeStubAssembler)
    }
}

impl ShiftLeftGenericBaselineAssembler {
    #[inline]
    pub unsafe fn parameter(
        this: *mut Self,
        index: BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices,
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
        index: BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices,
    ) -> TNode<IntPtrT> {
        CodeAssembler::unchecked_parameter::<IntPtrT>(&raw mut (*this).base.base_code_assembler, index as i32)
    }
}

impl rt::Destroy for ShiftLeftGenericBaselineAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ShiftLeftGenericBaselineAssembler) { ShiftLeftGenericBaselineAssembler::destroy(this) }
}

impl Generate {
    pub unsafe fn ShiftRight_Generic_Baseline(state: *mut CodeAssemblerState) {
        rt::object!(assembler = ShiftRightGenericBaselineAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"ShiftRight_Generic_Baseline".as_ptr(),
            c"../../src/builtins/builtins-number-gen.cc".as_ptr(),
            124,
        );
        CodeStubAssembler::emit_builtin_prolog(
            assembler as *mut CodeStubAssembler,
            builtin::ShiftRight_Generic_Baseline,
        );
        ShiftRightGenericBaselineAssembler::generate_shift_right_generic_baseline_impl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ShiftRightGenericBaselineAssembler {
    pub base: CodeStubAssembler,
}

impl ShiftRightGenericBaselineAssembler {
    pub unsafe fn generate_shift_right_generic_baseline_impl(this: *mut Self) {
        let lhs = Self::parameter(
            this,
            BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices::Left,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1473_VALUE.p() }),
        );
        let rhs = Self::parameter(
            this,
            BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices::Right,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1473_VALUE.p() }),
        );
        let feedback_offset = Self::unchecked_parameter(
            this,
            BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices::FeedbackOffset,
        );
        rt::object!(
            binop_asm = BinaryOpAssembler::construct(CodeAssembler::state(&raw mut (*this).base.base_code_assembler))
        );
        let result: TNode<Object> = {
            rt::temp!(t, function_2<TNode<Context>>);
            rt::temp!(t_2, function_102);
            function_2::<TNode<Context>>::construct::<GenerateShiftRightGenericBaselineImplClosure>(
                t.p(),
                GenerateShiftRightGenericBaselineImplClosure { this_: this },
            );
            BinaryOpAssembler::generate_shift_right_with_feedback(
                binop_asm,
                t.live(),
                lhs,
                rhs,
                {
                    BinaryOpAssembler::make_embedded_feedback_updater(
                        t_2.p(),
                        binop_asm,
                        CodeStubAssembler::load_bytecode_array_from_baseline(this as *mut CodeStubAssembler),
                        feedback_offset,
                    );
                    t_2.live()
                },
                false,
            )
        };
        CodeAssembler::return_(&raw mut (*this).base.base_code_assembler, result);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { CodeStubAssembler::destroy(this as *mut CodeStubAssembler); }
}

impl Call<TNode<Context>, 0> for GenerateShiftRightGenericBaselineImplClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self) -> TNode<Context> { GenerateShiftRightGenericBaselineImplClosure::call(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GenerateShiftRightGenericBaselineImplClosure {
    pub this_: *mut ShiftRightGenericBaselineAssembler,
}

impl GenerateShiftRightGenericBaselineImplClosure {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode<Context> {
        CodeStubAssembler::load_context_from_baseline((*this).this_ as *mut CodeStubAssembler)
    }
}

impl ShiftRightGenericBaselineAssembler {
    #[inline]
    pub unsafe fn parameter(
        this: *mut Self,
        index: BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices,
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
        index: BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices,
    ) -> TNode<IntPtrT> {
        CodeAssembler::unchecked_parameter::<IntPtrT>(&raw mut (*this).base.base_code_assembler, index as i32)
    }
}

impl rt::Destroy for ShiftRightGenericBaselineAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ShiftRightGenericBaselineAssembler) {
        ShiftRightGenericBaselineAssembler::destroy(this)
    }
}

impl Generate {
    pub unsafe fn ShiftRightLogical_Generic_Baseline(state: *mut CodeAssemblerState) {
        rt::object!(assembler = ShiftRightLogicalGenericBaselineAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"ShiftRightLogical_Generic_Baseline".as_ptr(),
            c"../../src/builtins/builtins-number-gen.cc".as_ptr(),
            125,
        );
        CodeStubAssembler::emit_builtin_prolog(
            assembler as *mut CodeStubAssembler,
            builtin::ShiftRightLogical_Generic_Baseline,
        );
        ShiftRightLogicalGenericBaselineAssembler::generate_shift_right_logical_generic_baseline_impl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ShiftRightLogicalGenericBaselineAssembler {
    pub base: CodeStubAssembler,
}

impl ShiftRightLogicalGenericBaselineAssembler {
    pub unsafe fn generate_shift_right_logical_generic_baseline_impl(this: *mut Self) {
        let lhs = Self::parameter(
            this,
            BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices::Left,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_2029_VALUE.p() }),
        );
        let rhs = Self::parameter(
            this,
            BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices::Right,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_2029_VALUE.p() }),
        );
        let feedback_offset = Self::unchecked_parameter(
            this,
            BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices::FeedbackOffset,
        );
        rt::object!(
            binop_asm = BinaryOpAssembler::construct(CodeAssembler::state(&raw mut (*this).base.base_code_assembler))
        );
        let result: TNode<Object> = {
            rt::temp!(t, function_2<TNode<Context>>);
            rt::temp!(t_2, function_102);
            function_2::<TNode<Context>>::construct::<GenerateShiftRightLogicalGenericBaselineImplClosure>(
                t.p(),
                GenerateShiftRightLogicalGenericBaselineImplClosure { this_: this },
            );
            BinaryOpAssembler::generate_shift_right_logical_with_feedback(
                binop_asm,
                t.live(),
                lhs,
                rhs,
                {
                    BinaryOpAssembler::make_embedded_feedback_updater(
                        t_2.p(),
                        binop_asm,
                        CodeStubAssembler::load_bytecode_array_from_baseline(this as *mut CodeStubAssembler),
                        feedback_offset,
                    );
                    t_2.live()
                },
                false,
            )
        };
        CodeAssembler::return_(&raw mut (*this).base.base_code_assembler, result);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { CodeStubAssembler::destroy(this as *mut CodeStubAssembler); }
}

impl Call<TNode<Context>, 0> for GenerateShiftRightLogicalGenericBaselineImplClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self) -> TNode<Context> {
        GenerateShiftRightLogicalGenericBaselineImplClosure::call(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GenerateShiftRightLogicalGenericBaselineImplClosure {
    pub this_: *mut ShiftRightLogicalGenericBaselineAssembler,
}

impl GenerateShiftRightLogicalGenericBaselineImplClosure {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode<Context> {
        CodeStubAssembler::load_context_from_baseline((*this).this_ as *mut CodeStubAssembler)
    }
}

impl ShiftRightLogicalGenericBaselineAssembler {
    #[inline]
    pub unsafe fn parameter(
        this: *mut Self,
        index: BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices,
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
        index: BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices,
    ) -> TNode<IntPtrT> {
        CodeAssembler::unchecked_parameter::<IntPtrT>(&raw mut (*this).base.base_code_assembler, index as i32)
    }
}

impl rt::Destroy for ShiftRightLogicalGenericBaselineAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ShiftRightLogicalGenericBaselineAssembler) {
        ShiftRightLogicalGenericBaselineAssembler::destroy(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AddSmiGenericBaselineAssembler {
    pub base: CodeStubAssembler,
}

impl AddSmiGenericBaselineAssembler {
    pub unsafe fn generate_add_smi_generic_baseline_impl(this: *mut Self) {
        let lhs = Self::parameter(
            this,
            BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices::Left,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_69_VALUE.p() }),
        );
        let rhs = Self::parameter(
            this,
            BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices::Right,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_69_VALUE.p() }),
        );
        let feedback_offset = Self::unchecked_parameter(
            this,
            BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices::FeedbackOffset,
        );
        rt::object!(
            binop_asm = BinaryOpAssembler::construct(CodeAssembler::state(&raw mut (*this).base.base_code_assembler))
        );
        let result: TNode<Object> = {
            rt::temp!(t, function_2<TNode<Context>>);
            rt::temp!(t_2, function_102);
            function_2::<TNode<Context>>::construct::<GenerateAddSmiGenericBaselineImplClosure>(
                t.p(),
                GenerateAddSmiGenericBaselineImplClosure { this_: this },
            );
            BinaryOpAssembler::generate_add_with_feedback(
                binop_asm,
                t.live(),
                lhs,
                rhs,
                {
                    BinaryOpAssembler::make_embedded_feedback_updater(
                        t_2.p(),
                        binop_asm,
                        CodeStubAssembler::load_bytecode_array_from_baseline(this as *mut CodeStubAssembler),
                        feedback_offset,
                    );
                    t_2.live()
                },
                true,
            )
        };
        CodeAssembler::return_(&raw mut (*this).base.base_code_assembler, result);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { CodeStubAssembler::destroy(this as *mut CodeStubAssembler); }
}

impl Generate {
    pub unsafe fn AddSmi_Generic_Baseline(state: *mut CodeAssemblerState) {
        rt::object!(assembler = AddSmiGenericBaselineAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"AddSmi_Generic_Baseline".as_ptr(),
            c"../../src/builtins/builtins-number-gen.cc".as_ptr(),
            126,
        );
        CodeStubAssembler::emit_builtin_prolog(assembler as *mut CodeStubAssembler, builtin::AddSmi_Generic_Baseline);
        AddSmiGenericBaselineAssembler::generate_add_smi_generic_baseline_impl(assembler);
    }
}

impl Call<TNode<Context>, 0> for GenerateAddSmiGenericBaselineImplClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self) -> TNode<Context> { GenerateAddSmiGenericBaselineImplClosure::call(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GenerateAddSmiGenericBaselineImplClosure {
    pub this_: *mut AddSmiGenericBaselineAssembler,
}

impl GenerateAddSmiGenericBaselineImplClosure {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode<Context> {
        CodeStubAssembler::load_context_from_baseline((*this).this_ as *mut CodeStubAssembler)
    }
}

impl AddSmiGenericBaselineAssembler {
    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::construct(this as *mut CodeStubAssembler, state);
    }

    #[inline]
    pub unsafe fn parameter(
        this: *mut Self,
        index: BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Object> {
        CodeAssembler::parameter_object(&raw mut (*this).base.base_code_assembler, index as i32, loc)
    }

    #[inline]
    pub unsafe fn unchecked_parameter(
        this: *mut Self,
        index: BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices,
    ) -> TNode<IntPtrT> {
        CodeAssembler::unchecked_parameter::<IntPtrT>(&raw mut (*this).base.base_code_assembler, index as i32)
    }
}

impl rt::Destroy for AddSmiGenericBaselineAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut AddSmiGenericBaselineAssembler) { AddSmiGenericBaselineAssembler::destroy(this) }
}

impl Generate {
    pub unsafe fn SubtractSmi_Generic_Baseline(state: *mut CodeAssemblerState) {
        rt::object!(assembler = SubtractSmiGenericBaselineAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"SubtractSmi_Generic_Baseline".as_ptr(),
            c"../../src/builtins/builtins-number-gen.cc".as_ptr(),
            127,
        );
        CodeStubAssembler::emit_builtin_prolog(
            assembler as *mut CodeStubAssembler,
            builtin::SubtractSmi_Generic_Baseline,
        );
        SubtractSmiGenericBaselineAssembler::generate_subtract_smi_generic_baseline_impl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SubtractSmiGenericBaselineAssembler {
    pub base: CodeStubAssembler,
}

impl SubtractSmiGenericBaselineAssembler {
    pub unsafe fn generate_subtract_smi_generic_baseline_impl(this: *mut Self) {
        let lhs = Self::parameter(
            this,
            BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices::Left,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_415_VALUE.p() }),
        );
        let rhs = Self::parameter(
            this,
            BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices::Right,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_415_VALUE.p() }),
        );
        let feedback_offset = Self::unchecked_parameter(
            this,
            BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices::FeedbackOffset,
        );
        rt::object!(
            binop_asm = BinaryOpAssembler::construct(CodeAssembler::state(&raw mut (*this).base.base_code_assembler))
        );
        let result: TNode<Object> = {
            rt::temp!(t, function_2<TNode<Context>>);
            rt::temp!(t_2, function_102);
            function_2::<TNode<Context>>::construct::<GenerateSubtractSmiGenericBaselineImplClosure>(
                t.p(),
                GenerateSubtractSmiGenericBaselineImplClosure { this_: this },
            );
            BinaryOpAssembler::generate_subtract_with_feedback(
                binop_asm,
                t.live(),
                lhs,
                rhs,
                {
                    BinaryOpAssembler::make_embedded_feedback_updater(
                        t_2.p(),
                        binop_asm,
                        CodeStubAssembler::load_bytecode_array_from_baseline(this as *mut CodeStubAssembler),
                        feedback_offset,
                    );
                    t_2.live()
                },
                true,
            )
        };
        CodeAssembler::return_(&raw mut (*this).base.base_code_assembler, result);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { CodeStubAssembler::destroy(this as *mut CodeStubAssembler); }
}

impl Call<TNode<Context>, 0> for GenerateSubtractSmiGenericBaselineImplClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self) -> TNode<Context> { GenerateSubtractSmiGenericBaselineImplClosure::call(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GenerateSubtractSmiGenericBaselineImplClosure {
    pub this_: *mut SubtractSmiGenericBaselineAssembler,
}

impl GenerateSubtractSmiGenericBaselineImplClosure {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode<Context> {
        CodeStubAssembler::load_context_from_baseline((*this).this_ as *mut CodeStubAssembler)
    }
}

impl SubtractSmiGenericBaselineAssembler {
    #[inline]
    pub unsafe fn parameter(
        this: *mut Self,
        index: BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices,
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
        index: BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices,
    ) -> TNode<IntPtrT> {
        CodeAssembler::unchecked_parameter::<IntPtrT>(&raw mut (*this).base.base_code_assembler, index as i32)
    }
}

impl rt::Destroy for SubtractSmiGenericBaselineAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut SubtractSmiGenericBaselineAssembler) {
        SubtractSmiGenericBaselineAssembler::destroy(this)
    }
}

impl Generate {
    pub unsafe fn MultiplySmi_Generic_Baseline(state: *mut CodeAssemblerState) {
        rt::object!(assembler = MultiplySmiGenericBaselineAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"MultiplySmi_Generic_Baseline".as_ptr(),
            c"../../src/builtins/builtins-number-gen.cc".as_ptr(),
            128,
        );
        CodeStubAssembler::emit_builtin_prolog(
            assembler as *mut CodeStubAssembler,
            builtin::MultiplySmi_Generic_Baseline,
        );
        MultiplySmiGenericBaselineAssembler::generate_multiply_smi_generic_baseline_impl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MultiplySmiGenericBaselineAssembler {
    pub base: CodeStubAssembler,
}

impl MultiplySmiGenericBaselineAssembler {
    pub unsafe fn generate_multiply_smi_generic_baseline_impl(this: *mut Self) {
        let lhs = Self::parameter(
            this,
            BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices::Left,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_660_VALUE.p() }),
        );
        let rhs = Self::parameter(
            this,
            BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices::Right,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_660_VALUE.p() }),
        );
        let feedback_offset = Self::unchecked_parameter(
            this,
            BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices::FeedbackOffset,
        );
        rt::object!(
            binop_asm = BinaryOpAssembler::construct(CodeAssembler::state(&raw mut (*this).base.base_code_assembler))
        );
        let result: TNode<Object> = {
            rt::temp!(t, function_2<TNode<Context>>);
            rt::temp!(t_2, function_102);
            function_2::<TNode<Context>>::construct::<GenerateMultiplySmiGenericBaselineImplClosure>(
                t.p(),
                GenerateMultiplySmiGenericBaselineImplClosure { this_: this },
            );
            BinaryOpAssembler::generate_multiply_with_feedback(
                binop_asm,
                t.live(),
                lhs,
                rhs,
                {
                    BinaryOpAssembler::make_embedded_feedback_updater(
                        t_2.p(),
                        binop_asm,
                        CodeStubAssembler::load_bytecode_array_from_baseline(this as *mut CodeStubAssembler),
                        feedback_offset,
                    );
                    t_2.live()
                },
                true,
            )
        };
        CodeAssembler::return_(&raw mut (*this).base.base_code_assembler, result);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { CodeStubAssembler::destroy(this as *mut CodeStubAssembler); }
}

impl Call<TNode<Context>, 0> for GenerateMultiplySmiGenericBaselineImplClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self) -> TNode<Context> { GenerateMultiplySmiGenericBaselineImplClosure::call(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GenerateMultiplySmiGenericBaselineImplClosure {
    pub this_: *mut MultiplySmiGenericBaselineAssembler,
}

impl GenerateMultiplySmiGenericBaselineImplClosure {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode<Context> {
        CodeStubAssembler::load_context_from_baseline((*this).this_ as *mut CodeStubAssembler)
    }
}

impl MultiplySmiGenericBaselineAssembler {
    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::construct(this as *mut CodeStubAssembler, state);
    }

    #[inline]
    pub unsafe fn parameter(
        this: *mut Self,
        index: BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Object> {
        CodeAssembler::parameter_object(&raw mut (*this).base.base_code_assembler, index as i32, loc)
    }

    #[inline]
    pub unsafe fn unchecked_parameter(
        this: *mut Self,
        index: BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices,
    ) -> TNode<IntPtrT> {
        CodeAssembler::unchecked_parameter::<IntPtrT>(&raw mut (*this).base.base_code_assembler, index as i32)
    }
}

impl rt::Destroy for MultiplySmiGenericBaselineAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut MultiplySmiGenericBaselineAssembler) {
        MultiplySmiGenericBaselineAssembler::destroy(this)
    }
}

impl Generate {
    pub unsafe fn DivideSmi_Generic_Baseline(state: *mut CodeAssemblerState) {
        rt::object!(assembler = DivideSmiGenericBaselineAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"DivideSmi_Generic_Baseline".as_ptr(),
            c"../../src/builtins/builtins-number-gen.cc".as_ptr(),
            129,
        );
        CodeStubAssembler::emit_builtin_prolog(
            assembler as *mut CodeStubAssembler,
            builtin::DivideSmi_Generic_Baseline,
        );
        DivideSmiGenericBaselineAssembler::generate_divide_smi_generic_baseline_impl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DivideSmiGenericBaselineAssembler {
    pub base: CodeStubAssembler,
}

impl DivideSmiGenericBaselineAssembler {
    pub unsafe fn generate_divide_smi_generic_baseline_impl(this: *mut Self) {
        let lhs = Self::parameter(
            this,
            BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices::Left,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1363_VALUE.p() }),
        );
        let rhs = Self::parameter(
            this,
            BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices::Right,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1363_VALUE.p() }),
        );
        let feedback_offset = Self::unchecked_parameter(
            this,
            BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices::FeedbackOffset,
        );
        rt::object!(
            binop_asm = BinaryOpAssembler::construct(CodeAssembler::state(&raw mut (*this).base.base_code_assembler))
        );
        let result: TNode<Object> = {
            rt::temp!(t, function_2<TNode<Context>>);
            rt::temp!(t_2, function_102);
            function_2::<TNode<Context>>::construct::<GenerateDivideSmiGenericBaselineImplClosure>(
                t.p(),
                GenerateDivideSmiGenericBaselineImplClosure { this_: this },
            );
            BinaryOpAssembler::generate_divide_with_feedback(
                binop_asm,
                t.live(),
                lhs,
                rhs,
                {
                    BinaryOpAssembler::make_embedded_feedback_updater(
                        t_2.p(),
                        binop_asm,
                        CodeStubAssembler::load_bytecode_array_from_baseline(this as *mut CodeStubAssembler),
                        feedback_offset,
                    );
                    t_2.live()
                },
                true,
            )
        };
        CodeAssembler::return_(&raw mut (*this).base.base_code_assembler, result);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { CodeStubAssembler::destroy(this as *mut CodeStubAssembler); }
}

impl Call<TNode<Context>, 0> for GenerateDivideSmiGenericBaselineImplClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self) -> TNode<Context> { GenerateDivideSmiGenericBaselineImplClosure::call(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GenerateDivideSmiGenericBaselineImplClosure {
    pub this_: *mut DivideSmiGenericBaselineAssembler,
}

impl GenerateDivideSmiGenericBaselineImplClosure {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode<Context> {
        CodeStubAssembler::load_context_from_baseline((*this).this_ as *mut CodeStubAssembler)
    }
}

impl DivideSmiGenericBaselineAssembler {
    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::construct(this as *mut CodeStubAssembler, state);
    }

    #[inline]
    pub unsafe fn parameter(
        this: *mut Self,
        index: BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Object> {
        CodeAssembler::parameter_object(&raw mut (*this).base.base_code_assembler, index as i32, loc)
    }

    #[inline]
    pub unsafe fn unchecked_parameter(
        this: *mut Self,
        index: BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices,
    ) -> TNode<IntPtrT> {
        CodeAssembler::unchecked_parameter::<IntPtrT>(&raw mut (*this).base.base_code_assembler, index as i32)
    }
}

impl rt::Destroy for DivideSmiGenericBaselineAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut DivideSmiGenericBaselineAssembler) { DivideSmiGenericBaselineAssembler::destroy(this) }
}

impl Generate {
    pub unsafe fn ModulusSmi_Generic_Baseline(state: *mut CodeAssemblerState) {
        rt::object!(assembler = ModulusSmiGenericBaselineAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"ModulusSmi_Generic_Baseline".as_ptr(),
            c"../../src/builtins/builtins-number-gen.cc".as_ptr(),
            130,
        );
        CodeStubAssembler::emit_builtin_prolog(
            assembler as *mut CodeStubAssembler,
            builtin::ModulusSmi_Generic_Baseline,
        );
        ModulusSmiGenericBaselineAssembler::generate_modulus_smi_generic_baseline_impl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ModulusSmiGenericBaselineAssembler {
    pub base: CodeStubAssembler,
}

impl ModulusSmiGenericBaselineAssembler {
    pub unsafe fn generate_modulus_smi_generic_baseline_impl(this: *mut Self) {
        let lhs = Self::parameter(
            this,
            BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices::Left,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1459_VALUE.p() }),
        );
        let rhs = Self::parameter(
            this,
            BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices::Right,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1459_VALUE.p() }),
        );
        let feedback_offset = Self::unchecked_parameter(
            this,
            BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices::FeedbackOffset,
        );
        rt::object!(
            binop_asm = BinaryOpAssembler::construct(CodeAssembler::state(&raw mut (*this).base.base_code_assembler))
        );
        let result: TNode<Object> = {
            rt::temp!(t, function_2<TNode<Context>>);
            rt::temp!(t_2, function_102);
            function_2::<TNode<Context>>::construct::<GenerateModulusSmiGenericBaselineImplClosure>(
                t.p(),
                GenerateModulusSmiGenericBaselineImplClosure { this_: this },
            );
            BinaryOpAssembler::generate_modulus_with_feedback(
                binop_asm,
                t.live(),
                lhs,
                rhs,
                {
                    BinaryOpAssembler::make_embedded_feedback_updater(
                        t_2.p(),
                        binop_asm,
                        CodeStubAssembler::load_bytecode_array_from_baseline(this as *mut CodeStubAssembler),
                        feedback_offset,
                    );
                    t_2.live()
                },
                true,
            )
        };
        CodeAssembler::return_(&raw mut (*this).base.base_code_assembler, result);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { CodeStubAssembler::destroy(this as *mut CodeStubAssembler); }
}

impl Call<TNode<Context>, 0> for GenerateModulusSmiGenericBaselineImplClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self) -> TNode<Context> { GenerateModulusSmiGenericBaselineImplClosure::call(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GenerateModulusSmiGenericBaselineImplClosure {
    pub this_: *mut ModulusSmiGenericBaselineAssembler,
}

impl GenerateModulusSmiGenericBaselineImplClosure {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode<Context> {
        CodeStubAssembler::load_context_from_baseline((*this).this_ as *mut CodeStubAssembler)
    }
}

impl ModulusSmiGenericBaselineAssembler {
    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::construct(this as *mut CodeStubAssembler, state);
    }

    #[inline]
    pub unsafe fn parameter(
        this: *mut Self,
        index: BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Object> {
        CodeAssembler::parameter_object(&raw mut (*this).base.base_code_assembler, index as i32, loc)
    }

    #[inline]
    pub unsafe fn unchecked_parameter(
        this: *mut Self,
        index: BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices,
    ) -> TNode<IntPtrT> {
        CodeAssembler::unchecked_parameter::<IntPtrT>(&raw mut (*this).base.base_code_assembler, index as i32)
    }
}

impl rt::Destroy for ModulusSmiGenericBaselineAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ModulusSmiGenericBaselineAssembler) {
        ModulusSmiGenericBaselineAssembler::destroy(this)
    }
}

impl Generate {
    pub unsafe fn ExponentiateSmi_Generic_Baseline(state: *mut CodeAssemblerState) {
        rt::object!(assembler = ExponentiateSmiGenericBaselineAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"ExponentiateSmi_Generic_Baseline".as_ptr(),
            c"../../src/builtins/builtins-number-gen.cc".as_ptr(),
            131,
        );
        CodeStubAssembler::emit_builtin_prolog(
            assembler as *mut CodeStubAssembler,
            builtin::ExponentiateSmi_Generic_Baseline,
        );
        ExponentiateSmiGenericBaselineAssembler::generate_exponentiate_smi_generic_baseline_impl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExponentiateSmiGenericBaselineAssembler {
    pub base: CodeStubAssembler,
}

impl ExponentiateSmiGenericBaselineAssembler {
    pub unsafe fn generate_exponentiate_smi_generic_baseline_impl(this: *mut Self) {
        let lhs = Self::parameter(
            this,
            BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices::Left,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_117_VALUE.p() }),
        );
        let rhs = Self::parameter(
            this,
            BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices::Right,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_117_VALUE.p() }),
        );
        let feedback_offset = Self::unchecked_parameter(
            this,
            BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices::FeedbackOffset,
        );
        rt::object!(
            binop_asm = BinaryOpAssembler::construct(CodeAssembler::state(&raw mut (*this).base.base_code_assembler))
        );
        let result: TNode<Object> = {
            rt::temp!(t, function_2<TNode<Context>>);
            rt::temp!(t_2, function_102);
            function_2::<TNode<Context>>::construct::<GenerateExponentiateSmiGenericBaselineImplClosure>(
                t.p(),
                GenerateExponentiateSmiGenericBaselineImplClosure { this_: this },
            );
            BinaryOpAssembler::generate_exponentiate_with_feedback(
                binop_asm,
                t.live(),
                lhs,
                rhs,
                {
                    BinaryOpAssembler::make_embedded_feedback_updater(
                        t_2.p(),
                        binop_asm,
                        CodeStubAssembler::load_bytecode_array_from_baseline(this as *mut CodeStubAssembler),
                        feedback_offset,
                    );
                    t_2.live()
                },
                true,
            )
        };
        CodeAssembler::return_(&raw mut (*this).base.base_code_assembler, result);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { CodeStubAssembler::destroy(this as *mut CodeStubAssembler); }
}

impl Call<TNode<Context>, 0> for GenerateExponentiateSmiGenericBaselineImplClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self) -> TNode<Context> {
        GenerateExponentiateSmiGenericBaselineImplClosure::call(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GenerateExponentiateSmiGenericBaselineImplClosure {
    pub this_: *mut ExponentiateSmiGenericBaselineAssembler,
}

impl GenerateExponentiateSmiGenericBaselineImplClosure {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode<Context> {
        CodeStubAssembler::load_context_from_baseline((*this).this_ as *mut CodeStubAssembler)
    }
}

impl ExponentiateSmiGenericBaselineAssembler {
    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::construct(this as *mut CodeStubAssembler, state);
    }

    #[inline]
    pub unsafe fn parameter(
        this: *mut Self,
        index: BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Object> {
        CodeAssembler::parameter_object(&raw mut (*this).base.base_code_assembler, index as i32, loc)
    }

    #[inline]
    pub unsafe fn unchecked_parameter(
        this: *mut Self,
        index: BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices,
    ) -> TNode<IntPtrT> {
        CodeAssembler::unchecked_parameter::<IntPtrT>(&raw mut (*this).base.base_code_assembler, index as i32)
    }
}

impl rt::Destroy for ExponentiateSmiGenericBaselineAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ExponentiateSmiGenericBaselineAssembler) {
        ExponentiateSmiGenericBaselineAssembler::destroy(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitwiseOrSmiGenericBaselineAssembler {
    pub base: CodeStubAssembler,
}

impl BitwiseOrSmiGenericBaselineAssembler {
    pub unsafe fn generate_bitwise_or_smi_generic_baseline_impl(this: *mut Self) {
        let lhs = Self::parameter(
            this,
            BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices::Left,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_176_VALUE.p() }),
        );
        let rhs = Self::parameter(
            this,
            BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices::Right,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_176_VALUE.p() }),
        );
        let feedback_offset = Self::unchecked_parameter(
            this,
            BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices::FeedbackOffset,
        );
        rt::object!(
            binop_asm = BinaryOpAssembler::construct(CodeAssembler::state(&raw mut (*this).base.base_code_assembler))
        );
        let result: TNode<Object> = {
            rt::temp!(t, function_2<TNode<Context>>);
            rt::temp!(t_2, function_102);
            function_2::<TNode<Context>>::construct::<GenerateBitwiseOrSmiGenericBaselineImplClosure>(
                t.p(),
                GenerateBitwiseOrSmiGenericBaselineImplClosure { this_: this },
            );
            BinaryOpAssembler::generate_bitwise_or_with_feedback(
                binop_asm,
                t.live(),
                lhs,
                rhs,
                {
                    BinaryOpAssembler::make_embedded_feedback_updater(
                        t_2.p(),
                        binop_asm,
                        CodeStubAssembler::load_bytecode_array_from_baseline(this as *mut CodeStubAssembler),
                        feedback_offset,
                    );
                    t_2.live()
                },
                true,
            )
        };
        CodeAssembler::return_(&raw mut (*this).base.base_code_assembler, result);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { CodeStubAssembler::destroy(this as *mut CodeStubAssembler); }
}

impl Generate {
    pub unsafe fn BitwiseOrSmi_Generic_Baseline(state: *mut CodeAssemblerState) {
        rt::object!(assembler = BitwiseOrSmiGenericBaselineAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"BitwiseOrSmi_Generic_Baseline".as_ptr(),
            c"../../src/builtins/builtins-number-gen.cc".as_ptr(),
            132,
        );
        CodeStubAssembler::emit_builtin_prolog(
            assembler as *mut CodeStubAssembler,
            builtin::BitwiseOrSmi_Generic_Baseline,
        );
        BitwiseOrSmiGenericBaselineAssembler::generate_bitwise_or_smi_generic_baseline_impl(assembler);
    }
}

impl Call<TNode<Context>, 0> for GenerateBitwiseOrSmiGenericBaselineImplClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self) -> TNode<Context> { GenerateBitwiseOrSmiGenericBaselineImplClosure::call(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GenerateBitwiseOrSmiGenericBaselineImplClosure {
    pub this_: *mut BitwiseOrSmiGenericBaselineAssembler,
}

impl GenerateBitwiseOrSmiGenericBaselineImplClosure {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode<Context> {
        CodeStubAssembler::load_context_from_baseline((*this).this_ as *mut CodeStubAssembler)
    }
}

impl BitwiseOrSmiGenericBaselineAssembler {
    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::construct(this as *mut CodeStubAssembler, state);
    }

    #[inline]
    pub unsafe fn parameter(
        this: *mut Self,
        index: BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Object> {
        CodeAssembler::parameter_object(&raw mut (*this).base.base_code_assembler, index as i32, loc)
    }

    #[inline]
    pub unsafe fn unchecked_parameter(
        this: *mut Self,
        index: BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices,
    ) -> TNode<IntPtrT> {
        CodeAssembler::unchecked_parameter::<IntPtrT>(&raw mut (*this).base.base_code_assembler, index as i32)
    }
}

impl rt::Destroy for BitwiseOrSmiGenericBaselineAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut BitwiseOrSmiGenericBaselineAssembler) {
        BitwiseOrSmiGenericBaselineAssembler::destroy(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitwiseXorSmiGenericBaselineAssembler {
    pub base: CodeStubAssembler,
}

impl BitwiseXorSmiGenericBaselineAssembler {
    pub unsafe fn generate_bitwise_xor_smi_generic_baseline_impl(this: *mut Self) {
        let lhs = Self::parameter(
            this,
            BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices::Left,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_829_VALUE.p() }),
        );
        let rhs = Self::parameter(
            this,
            BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices::Right,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_829_VALUE.p() }),
        );
        let feedback_offset = Self::unchecked_parameter(
            this,
            BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices::FeedbackOffset,
        );
        rt::object!(
            binop_asm = BinaryOpAssembler::construct(CodeAssembler::state(&raw mut (*this).base.base_code_assembler))
        );
        let result: TNode<Object> = {
            rt::temp!(t, function_2<TNode<Context>>);
            rt::temp!(t_2, function_102);
            function_2::<TNode<Context>>::construct::<GenerateBitwiseXorSmiGenericBaselineImplClosure>(
                t.p(),
                GenerateBitwiseXorSmiGenericBaselineImplClosure { this_: this },
            );
            BinaryOpAssembler::generate_bitwise_xor_with_feedback(
                binop_asm,
                t.live(),
                lhs,
                rhs,
                {
                    BinaryOpAssembler::make_embedded_feedback_updater(
                        t_2.p(),
                        binop_asm,
                        CodeStubAssembler::load_bytecode_array_from_baseline(this as *mut CodeStubAssembler),
                        feedback_offset,
                    );
                    t_2.live()
                },
                true,
            )
        };
        CodeAssembler::return_(&raw mut (*this).base.base_code_assembler, result);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { CodeStubAssembler::destroy(this as *mut CodeStubAssembler); }
}

impl Generate {
    pub unsafe fn BitwiseXorSmi_Generic_Baseline(state: *mut CodeAssemblerState) {
        rt::object!(assembler = BitwiseXorSmiGenericBaselineAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"BitwiseXorSmi_Generic_Baseline".as_ptr(),
            c"../../src/builtins/builtins-number-gen.cc".as_ptr(),
            133,
        );
        CodeStubAssembler::emit_builtin_prolog(
            assembler as *mut CodeStubAssembler,
            builtin::BitwiseXorSmi_Generic_Baseline,
        );
        BitwiseXorSmiGenericBaselineAssembler::generate_bitwise_xor_smi_generic_baseline_impl(assembler);
    }
}

impl Call<TNode<Context>, 0> for GenerateBitwiseXorSmiGenericBaselineImplClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self) -> TNode<Context> { GenerateBitwiseXorSmiGenericBaselineImplClosure::call(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GenerateBitwiseXorSmiGenericBaselineImplClosure {
    pub this_: *mut BitwiseXorSmiGenericBaselineAssembler,
}

impl GenerateBitwiseXorSmiGenericBaselineImplClosure {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode<Context> {
        CodeStubAssembler::load_context_from_baseline((*this).this_ as *mut CodeStubAssembler)
    }
}

impl BitwiseXorSmiGenericBaselineAssembler {
    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::construct(this as *mut CodeStubAssembler, state);
    }

    #[inline]
    pub unsafe fn parameter(
        this: *mut Self,
        index: BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Object> {
        CodeAssembler::parameter_object(&raw mut (*this).base.base_code_assembler, index as i32, loc)
    }

    #[inline]
    pub unsafe fn unchecked_parameter(
        this: *mut Self,
        index: BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices,
    ) -> TNode<IntPtrT> {
        CodeAssembler::unchecked_parameter::<IntPtrT>(&raw mut (*this).base.base_code_assembler, index as i32)
    }
}

impl rt::Destroy for BitwiseXorSmiGenericBaselineAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut BitwiseXorSmiGenericBaselineAssembler) {
        BitwiseXorSmiGenericBaselineAssembler::destroy(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitwiseAndSmiGenericBaselineAssembler {
    pub base: CodeStubAssembler,
}

impl BitwiseAndSmiGenericBaselineAssembler {
    pub unsafe fn generate_bitwise_and_smi_generic_baseline_impl(this: *mut Self) {
        let lhs = Self::parameter(
            this,
            BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices::Left,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1072_VALUE.p() }),
        );
        let rhs = Self::parameter(
            this,
            BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices::Right,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1072_VALUE.p() }),
        );
        let feedback_offset = Self::unchecked_parameter(
            this,
            BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices::FeedbackOffset,
        );
        rt::object!(
            binop_asm = BinaryOpAssembler::construct(CodeAssembler::state(&raw mut (*this).base.base_code_assembler))
        );
        let result: TNode<Object> = {
            rt::temp!(t, function_2<TNode<Context>>);
            rt::temp!(t_2, function_102);
            function_2::<TNode<Context>>::construct::<GenerateBitwiseAndSmiGenericBaselineImplClosure>(
                t.p(),
                GenerateBitwiseAndSmiGenericBaselineImplClosure { this_: this },
            );
            BinaryOpAssembler::generate_bitwise_and_with_feedback(
                binop_asm,
                t.live(),
                lhs,
                rhs,
                {
                    BinaryOpAssembler::make_embedded_feedback_updater(
                        t_2.p(),
                        binop_asm,
                        CodeStubAssembler::load_bytecode_array_from_baseline(this as *mut CodeStubAssembler),
                        feedback_offset,
                    );
                    t_2.live()
                },
                true,
            )
        };
        CodeAssembler::return_(&raw mut (*this).base.base_code_assembler, result);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { CodeStubAssembler::destroy(this as *mut CodeStubAssembler); }
}

impl Generate {
    pub unsafe fn BitwiseAndSmi_Generic_Baseline(state: *mut CodeAssemblerState) {
        rt::object!(assembler = BitwiseAndSmiGenericBaselineAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"BitwiseAndSmi_Generic_Baseline".as_ptr(),
            c"../../src/builtins/builtins-number-gen.cc".as_ptr(),
            134,
        );
        CodeStubAssembler::emit_builtin_prolog(
            assembler as *mut CodeStubAssembler,
            builtin::BitwiseAndSmi_Generic_Baseline,
        );
        BitwiseAndSmiGenericBaselineAssembler::generate_bitwise_and_smi_generic_baseline_impl(assembler);
    }
}

impl Call<TNode<Context>, 0> for GenerateBitwiseAndSmiGenericBaselineImplClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self) -> TNode<Context> { GenerateBitwiseAndSmiGenericBaselineImplClosure::call(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GenerateBitwiseAndSmiGenericBaselineImplClosure {
    pub this_: *mut BitwiseAndSmiGenericBaselineAssembler,
}

impl GenerateBitwiseAndSmiGenericBaselineImplClosure {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode<Context> {
        CodeStubAssembler::load_context_from_baseline((*this).this_ as *mut CodeStubAssembler)
    }
}

impl BitwiseAndSmiGenericBaselineAssembler {
    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::construct(this as *mut CodeStubAssembler, state);
    }

    #[inline]
    pub unsafe fn parameter(
        this: *mut Self,
        index: BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Object> {
        CodeAssembler::parameter_object(&raw mut (*this).base.base_code_assembler, index as i32, loc)
    }

    #[inline]
    pub unsafe fn unchecked_parameter(
        this: *mut Self,
        index: BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices,
    ) -> TNode<IntPtrT> {
        CodeAssembler::unchecked_parameter::<IntPtrT>(&raw mut (*this).base.base_code_assembler, index as i32)
    }
}

impl rt::Destroy for BitwiseAndSmiGenericBaselineAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut BitwiseAndSmiGenericBaselineAssembler) {
        BitwiseAndSmiGenericBaselineAssembler::destroy(this)
    }
}

impl Generate {
    pub unsafe fn ShiftLeftSmi_Generic_Baseline(state: *mut CodeAssemblerState) {
        rt::object!(assembler = ShiftLeftSmiGenericBaselineAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"ShiftLeftSmi_Generic_Baseline".as_ptr(),
            c"../../src/builtins/builtins-number-gen.cc".as_ptr(),
            135,
        );
        CodeStubAssembler::emit_builtin_prolog(
            assembler as *mut CodeStubAssembler,
            builtin::ShiftLeftSmi_Generic_Baseline,
        );
        ShiftLeftSmiGenericBaselineAssembler::generate_shift_left_smi_generic_baseline_impl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ShiftLeftSmiGenericBaselineAssembler {
    pub base: CodeStubAssembler,
}

impl ShiftLeftSmiGenericBaselineAssembler {
    pub unsafe fn generate_shift_left_smi_generic_baseline_impl(this: *mut Self) {
        let lhs = Self::parameter(
            this,
            BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices::Left,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_325_VALUE.p() }),
        );
        let rhs = Self::parameter(
            this,
            BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices::Right,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_325_VALUE.p() }),
        );
        let feedback_offset = Self::unchecked_parameter(
            this,
            BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices::FeedbackOffset,
        );
        rt::object!(
            binop_asm = BinaryOpAssembler::construct(CodeAssembler::state(&raw mut (*this).base.base_code_assembler))
        );
        let result: TNode<Object> = {
            rt::temp!(t, function_2<TNode<Context>>);
            rt::temp!(t_2, function_102);
            function_2::<TNode<Context>>::construct::<GenerateShiftLeftSmiGenericBaselineImplClosure>(
                t.p(),
                GenerateShiftLeftSmiGenericBaselineImplClosure { this_: this },
            );
            BinaryOpAssembler::generate_shift_left_with_feedback(
                binop_asm,
                t.live(),
                lhs,
                rhs,
                {
                    BinaryOpAssembler::make_embedded_feedback_updater(
                        t_2.p(),
                        binop_asm,
                        CodeStubAssembler::load_bytecode_array_from_baseline(this as *mut CodeStubAssembler),
                        feedback_offset,
                    );
                    t_2.live()
                },
                true,
            )
        };
        CodeAssembler::return_(&raw mut (*this).base.base_code_assembler, result);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { CodeStubAssembler::destroy(this as *mut CodeStubAssembler); }
}

impl Call<TNode<Context>, 0> for GenerateShiftLeftSmiGenericBaselineImplClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self) -> TNode<Context> { GenerateShiftLeftSmiGenericBaselineImplClosure::call(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GenerateShiftLeftSmiGenericBaselineImplClosure {
    pub this_: *mut ShiftLeftSmiGenericBaselineAssembler,
}

impl GenerateShiftLeftSmiGenericBaselineImplClosure {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode<Context> {
        CodeStubAssembler::load_context_from_baseline((*this).this_ as *mut CodeStubAssembler)
    }
}

impl ShiftLeftSmiGenericBaselineAssembler {
    #[inline]
    pub unsafe fn parameter(
        this: *mut Self,
        index: BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices,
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
        index: BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices,
    ) -> TNode<IntPtrT> {
        CodeAssembler::unchecked_parameter::<IntPtrT>(&raw mut (*this).base.base_code_assembler, index as i32)
    }
}

impl rt::Destroy for ShiftLeftSmiGenericBaselineAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ShiftLeftSmiGenericBaselineAssembler) {
        ShiftLeftSmiGenericBaselineAssembler::destroy(this)
    }
}

impl Generate {
    pub unsafe fn ShiftRightSmi_Generic_Baseline(state: *mut CodeAssemblerState) {
        rt::object!(assembler = ShiftRightSmiGenericBaselineAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"ShiftRightSmi_Generic_Baseline".as_ptr(),
            c"../../src/builtins/builtins-number-gen.cc".as_ptr(),
            136,
        );
        CodeStubAssembler::emit_builtin_prolog(
            assembler as *mut CodeStubAssembler,
            builtin::ShiftRightSmi_Generic_Baseline,
        );
        ShiftRightSmiGenericBaselineAssembler::generate_shift_right_smi_generic_baseline_impl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ShiftRightSmiGenericBaselineAssembler {
    pub base: CodeStubAssembler,
}

impl ShiftRightSmiGenericBaselineAssembler {
    pub unsafe fn generate_shift_right_smi_generic_baseline_impl(this: *mut Self) {
        let lhs = Self::parameter(
            this,
            BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices::Left,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1412_VALUE.p() }),
        );
        let rhs = Self::parameter(
            this,
            BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices::Right,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1412_VALUE.p() }),
        );
        let feedback_offset = Self::unchecked_parameter(
            this,
            BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices::FeedbackOffset,
        );
        rt::object!(
            binop_asm = BinaryOpAssembler::construct(CodeAssembler::state(&raw mut (*this).base.base_code_assembler))
        );
        let result: TNode<Object> = {
            rt::temp!(t, function_2<TNode<Context>>);
            rt::temp!(t_2, function_102);
            function_2::<TNode<Context>>::construct::<GenerateShiftRightSmiGenericBaselineImplClosure>(
                t.p(),
                GenerateShiftRightSmiGenericBaselineImplClosure { this_: this },
            );
            BinaryOpAssembler::generate_shift_right_with_feedback(
                binop_asm,
                t.live(),
                lhs,
                rhs,
                {
                    BinaryOpAssembler::make_embedded_feedback_updater(
                        t_2.p(),
                        binop_asm,
                        CodeStubAssembler::load_bytecode_array_from_baseline(this as *mut CodeStubAssembler),
                        feedback_offset,
                    );
                    t_2.live()
                },
                true,
            )
        };
        CodeAssembler::return_(&raw mut (*this).base.base_code_assembler, result);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { CodeStubAssembler::destroy(this as *mut CodeStubAssembler); }
}

impl Call<TNode<Context>, 0> for GenerateShiftRightSmiGenericBaselineImplClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self) -> TNode<Context> { GenerateShiftRightSmiGenericBaselineImplClosure::call(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GenerateShiftRightSmiGenericBaselineImplClosure {
    pub this_: *mut ShiftRightSmiGenericBaselineAssembler,
}

impl GenerateShiftRightSmiGenericBaselineImplClosure {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode<Context> {
        CodeStubAssembler::load_context_from_baseline((*this).this_ as *mut CodeStubAssembler)
    }
}

impl ShiftRightSmiGenericBaselineAssembler {
    #[inline]
    pub unsafe fn parameter(
        this: *mut Self,
        index: BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices,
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
        index: BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices,
    ) -> TNode<IntPtrT> {
        CodeAssembler::unchecked_parameter::<IntPtrT>(&raw mut (*this).base.base_code_assembler, index as i32)
    }
}

impl rt::Destroy for ShiftRightSmiGenericBaselineAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ShiftRightSmiGenericBaselineAssembler) {
        ShiftRightSmiGenericBaselineAssembler::destroy(this)
    }
}

impl Generate {
    pub unsafe fn ShiftRightLogicalSmi_Generic_Baseline(state: *mut CodeAssemblerState) {
        rt::object!(assembler = ShiftRightLogicalSmiGenericBaselineAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"ShiftRightLogicalSmi_Generic_Baseline".as_ptr(),
            c"../../src/builtins/builtins-number-gen.cc".as_ptr(),
            137,
        );
        CodeStubAssembler::emit_builtin_prolog(
            assembler as *mut CodeStubAssembler,
            builtin::ShiftRightLogicalSmi_Generic_Baseline,
        );
        ShiftRightLogicalSmiGenericBaselineAssembler::generate_shift_right_logical_smi_generic_baseline_impl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ShiftRightLogicalSmiGenericBaselineAssembler {
    pub base: CodeStubAssembler,
}

impl ShiftRightLogicalSmiGenericBaselineAssembler {
    pub unsafe fn generate_shift_right_logical_smi_generic_baseline_impl(this: *mut Self) {
        let lhs = Self::parameter(
            this,
            BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices::Left,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_991_VALUE.p() }),
        );
        let rhs = Self::parameter(
            this,
            BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices::Right,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_991_VALUE.p() }),
        );
        let feedback_offset = Self::unchecked_parameter(
            this,
            BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices::FeedbackOffset,
        );
        rt::object!(
            binop_asm = BinaryOpAssembler::construct(CodeAssembler::state(&raw mut (*this).base.base_code_assembler))
        );
        let result: TNode<Object> = {
            rt::temp!(t, function_2<TNode<Context>>);
            rt::temp!(t_2, function_102);
            function_2::<TNode<Context>>::construct::<GenerateShiftRightLogicalSmiGenericBaselineImplClosure>(
                t.p(),
                GenerateShiftRightLogicalSmiGenericBaselineImplClosure { this_: this },
            );
            BinaryOpAssembler::generate_shift_right_logical_with_feedback(
                binop_asm,
                t.live(),
                lhs,
                rhs,
                {
                    BinaryOpAssembler::make_embedded_feedback_updater(
                        t_2.p(),
                        binop_asm,
                        CodeStubAssembler::load_bytecode_array_from_baseline(this as *mut CodeStubAssembler),
                        feedback_offset,
                    );
                    t_2.live()
                },
                true,
            )
        };
        CodeAssembler::return_(&raw mut (*this).base.base_code_assembler, result);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { CodeStubAssembler::destroy(this as *mut CodeStubAssembler); }
}

impl Call<TNode<Context>, 0> for GenerateShiftRightLogicalSmiGenericBaselineImplClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self) -> TNode<Context> {
        GenerateShiftRightLogicalSmiGenericBaselineImplClosure::call(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GenerateShiftRightLogicalSmiGenericBaselineImplClosure {
    pub this_: *mut ShiftRightLogicalSmiGenericBaselineAssembler,
}

impl GenerateShiftRightLogicalSmiGenericBaselineImplClosure {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode<Context> {
        CodeStubAssembler::load_context_from_baseline((*this).this_ as *mut CodeStubAssembler)
    }
}

impl ShiftRightLogicalSmiGenericBaselineAssembler {
    #[inline]
    pub unsafe fn parameter(
        this: *mut Self,
        index: BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices,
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
        index: BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices,
    ) -> TNode<IntPtrT> {
        CodeAssembler::unchecked_parameter::<IntPtrT>(&raw mut (*this).base.base_code_assembler, index as i32)
    }
}

impl rt::Destroy for ShiftRightLogicalSmiGenericBaselineAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ShiftRightLogicalSmiGenericBaselineAssembler) {
        ShiftRightLogicalSmiGenericBaselineAssembler::destroy(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitwiseNotWithFeedbackAssembler {
    pub base: CodeStubAssembler,
}

impl BitwiseNotWithFeedbackAssembler {
    pub unsafe fn generate_bitwise_not_with_feedback_impl(this: *mut Self) {
        let value = Self::parameter::<Object>(
            this,
            UnaryOpWithEmbeddedFeedbackDescriptorParameterIndices::Value,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_225_VALUE.p() }),
        );
        let context = Self::parameter::<Context>(
            this,
            UnaryOpWithEmbeddedFeedbackDescriptorParameterIndices::Context,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_225_VALUE.p() }),
        );
        let bytecode_array = Self::parameter::<BytecodeArray>(
            this,
            UnaryOpWithEmbeddedFeedbackDescriptorParameterIndices::BytecodeArray,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_225_VALUE.p() }),
        );
        let feedback_offset =
            Self::unchecked_parameter(this, UnaryOpWithEmbeddedFeedbackDescriptorParameterIndices::FeedbackOffset);
        rt::object!(a = UnaryOpAssembler::construct(CodeAssembler::state(&raw mut (*this).base.base_code_assembler)));
        let result: TNode<Object> = {
            rt::temp!(t, function_102);
            UnaryOpAssembler::make_embedded_feedback_updater(t.p(), a, bytecode_array, feedback_offset);
            UnaryOpAssembler::generate_bitwise_not_with_feedback(a, context, value, t.live())
        };
        CodeAssembler::return_(&raw mut (*this).base.base_code_assembler, result);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { CodeStubAssembler::destroy(this as *mut CodeStubAssembler); }
}

impl Generate {
    pub unsafe fn BitwiseNot_WithFeedback(state: *mut CodeAssemblerState) {
        rt::object!(assembler = BitwiseNotWithFeedbackAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"BitwiseNot_WithFeedback".as_ptr(),
            c"../../src/builtins/builtins-number-gen.cc".as_ptr(),
            157,
        );
        CodeStubAssembler::emit_builtin_prolog(assembler as *mut CodeStubAssembler, builtin::BitwiseNot_WithFeedback);
        BitwiseNotWithFeedbackAssembler::generate_bitwise_not_with_feedback_impl(assembler);
    }
}

impl BitwiseNotWithFeedbackAssembler {
    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::construct(this as *mut CodeStubAssembler, state);
    }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        this: *mut Self,
        index: UnaryOpWithEmbeddedFeedbackDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<T>
    where
        CodeAssembler: Parameter<T>,
    {
        <CodeAssembler as Parameter<T>>::parameter(&raw mut (*this).base.base_code_assembler, index as i32, loc)
    }

    #[inline]
    pub unsafe fn unchecked_parameter(
        this: *mut Self,
        index: UnaryOpWithEmbeddedFeedbackDescriptorParameterIndices,
    ) -> TNode<IntPtrT> {
        CodeAssembler::unchecked_parameter::<IntPtrT>(&raw mut (*this).base.base_code_assembler, index as i32)
    }
}

impl rt::Destroy for BitwiseNotWithFeedbackAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut BitwiseNotWithFeedbackAssembler) { BitwiseNotWithFeedbackAssembler::destroy(this) }
}

impl Generate {
    pub unsafe fn Decrement_WithFeedback(state: *mut CodeAssemblerState) {
        rt::object!(assembler = DecrementWithFeedbackAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"Decrement_WithFeedback".as_ptr(),
            c"../../src/builtins/builtins-number-gen.cc".as_ptr(),
            159,
        );
        CodeStubAssembler::emit_builtin_prolog(assembler as *mut CodeStubAssembler, builtin::Decrement_WithFeedback);
        DecrementWithFeedbackAssembler::generate_decrement_with_feedback_impl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DecrementWithFeedbackAssembler {
    pub base: CodeStubAssembler,
}

impl DecrementWithFeedbackAssembler {
    pub unsafe fn generate_decrement_with_feedback_impl(this: *mut Self) {
        let value = Self::parameter::<Object>(
            this,
            UnaryOpWithEmbeddedFeedbackDescriptorParameterIndices::Value,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1978_VALUE.p() }),
        );
        let context = Self::parameter::<Context>(
            this,
            UnaryOpWithEmbeddedFeedbackDescriptorParameterIndices::Context,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1978_VALUE.p() }),
        );
        let bytecode_array = Self::parameter::<BytecodeArray>(
            this,
            UnaryOpWithEmbeddedFeedbackDescriptorParameterIndices::BytecodeArray,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1978_VALUE.p() }),
        );
        let feedback_offset =
            Self::unchecked_parameter(this, UnaryOpWithEmbeddedFeedbackDescriptorParameterIndices::FeedbackOffset);
        rt::object!(a = UnaryOpAssembler::construct(CodeAssembler::state(&raw mut (*this).base.base_code_assembler)));
        let result: TNode<Object> = {
            rt::temp!(t, function_102);
            UnaryOpAssembler::make_embedded_feedback_updater(t.p(), a, bytecode_array, feedback_offset);
            UnaryOpAssembler::generate_decrement_with_feedback(a, context, value, t.live())
        };
        CodeAssembler::return_(&raw mut (*this).base.base_code_assembler, result);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { CodeStubAssembler::destroy(this as *mut CodeStubAssembler); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::construct(this as *mut CodeStubAssembler, state);
    }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        this: *mut Self,
        index: UnaryOpWithEmbeddedFeedbackDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<T>
    where
        CodeAssembler: Parameter<T>,
    {
        <CodeAssembler as Parameter<T>>::parameter(&raw mut (*this).base.base_code_assembler, index as i32, loc)
    }

    #[inline]
    pub unsafe fn unchecked_parameter(
        this: *mut Self,
        index: UnaryOpWithEmbeddedFeedbackDescriptorParameterIndices,
    ) -> TNode<IntPtrT> {
        CodeAssembler::unchecked_parameter::<IntPtrT>(&raw mut (*this).base.base_code_assembler, index as i32)
    }
}

impl rt::Destroy for DecrementWithFeedbackAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut DecrementWithFeedbackAssembler) { DecrementWithFeedbackAssembler::destroy(this) }
}

impl Generate {
    pub unsafe fn Increment_WithFeedback(state: *mut CodeAssemblerState) {
        rt::object!(assembler = IncrementWithFeedbackAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"Increment_WithFeedback".as_ptr(),
            c"../../src/builtins/builtins-number-gen.cc".as_ptr(),
            160,
        );
        CodeStubAssembler::emit_builtin_prolog(assembler as *mut CodeStubAssembler, builtin::Increment_WithFeedback);
        IncrementWithFeedbackAssembler::generate_increment_with_feedback_impl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IncrementWithFeedbackAssembler {
    pub base: CodeStubAssembler,
}

impl IncrementWithFeedbackAssembler {
    pub unsafe fn generate_increment_with_feedback_impl(this: *mut Self) {
        let value = Self::parameter::<Object>(
            this,
            UnaryOpWithEmbeddedFeedbackDescriptorParameterIndices::Value,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1891_VALUE.p() }),
        );
        let context = Self::parameter::<Context>(
            this,
            UnaryOpWithEmbeddedFeedbackDescriptorParameterIndices::Context,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1891_VALUE.p() }),
        );
        let bytecode_array = Self::parameter::<BytecodeArray>(
            this,
            UnaryOpWithEmbeddedFeedbackDescriptorParameterIndices::BytecodeArray,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1891_VALUE.p() }),
        );
        let feedback_offset =
            Self::unchecked_parameter(this, UnaryOpWithEmbeddedFeedbackDescriptorParameterIndices::FeedbackOffset);
        rt::object!(a = UnaryOpAssembler::construct(CodeAssembler::state(&raw mut (*this).base.base_code_assembler)));
        let result: TNode<Object> = {
            rt::temp!(t, function_102);
            UnaryOpAssembler::make_embedded_feedback_updater(t.p(), a, bytecode_array, feedback_offset);
            UnaryOpAssembler::generate_increment_with_feedback(a, context, value, t.live())
        };
        CodeAssembler::return_(&raw mut (*this).base.base_code_assembler, result);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { CodeStubAssembler::destroy(this as *mut CodeStubAssembler); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::construct(this as *mut CodeStubAssembler, state);
    }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        this: *mut Self,
        index: UnaryOpWithEmbeddedFeedbackDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<T>
    where
        CodeAssembler: Parameter<T>,
    {
        <CodeAssembler as Parameter<T>>::parameter(&raw mut (*this).base.base_code_assembler, index as i32, loc)
    }

    #[inline]
    pub unsafe fn unchecked_parameter(
        this: *mut Self,
        index: UnaryOpWithEmbeddedFeedbackDescriptorParameterIndices,
    ) -> TNode<IntPtrT> {
        CodeAssembler::unchecked_parameter::<IntPtrT>(&raw mut (*this).base.base_code_assembler, index as i32)
    }
}

impl rt::Destroy for IncrementWithFeedbackAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut IncrementWithFeedbackAssembler) { IncrementWithFeedbackAssembler::destroy(this) }
}

impl Generate {
    pub unsafe fn Negate_WithFeedback(state: *mut CodeAssemblerState) {
        rt::object!(assembler = NegateWithFeedbackAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"Negate_WithFeedback".as_ptr(),
            c"../../src/builtins/builtins-number-gen.cc".as_ptr(),
            161,
        );
        CodeStubAssembler::emit_builtin_prolog(assembler as *mut CodeStubAssembler, builtin::Negate_WithFeedback);
        NegateWithFeedbackAssembler::generate_negate_with_feedback_impl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NegateWithFeedbackAssembler {
    pub base: CodeStubAssembler,
}

impl NegateWithFeedbackAssembler {
    pub unsafe fn generate_negate_with_feedback_impl(this: *mut Self) {
        let value = Self::parameter::<Object>(
            this,
            UnaryOpWithEmbeddedFeedbackDescriptorParameterIndices::Value,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_216_VALUE.p() }),
        );
        let context = Self::parameter::<Context>(
            this,
            UnaryOpWithEmbeddedFeedbackDescriptorParameterIndices::Context,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_216_VALUE.p() }),
        );
        let bytecode_array = Self::parameter::<BytecodeArray>(
            this,
            UnaryOpWithEmbeddedFeedbackDescriptorParameterIndices::BytecodeArray,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_216_VALUE.p() }),
        );
        let feedback_offset =
            Self::unchecked_parameter(this, UnaryOpWithEmbeddedFeedbackDescriptorParameterIndices::FeedbackOffset);
        rt::object!(a = UnaryOpAssembler::construct(CodeAssembler::state(&raw mut (*this).base.base_code_assembler)));
        let result: TNode<Object> = {
            rt::temp!(t, function_102);
            UnaryOpAssembler::make_embedded_feedback_updater(t.p(), a, bytecode_array, feedback_offset);
            UnaryOpAssembler::generate_negate_with_feedback(a, context, value, t.live())
        };
        CodeAssembler::return_(&raw mut (*this).base.base_code_assembler, result);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { CodeStubAssembler::destroy(this as *mut CodeStubAssembler); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::construct(this as *mut CodeStubAssembler, state);
    }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        this: *mut Self,
        index: UnaryOpWithEmbeddedFeedbackDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<T>
    where
        CodeAssembler: Parameter<T>,
    {
        <CodeAssembler as Parameter<T>>::parameter(&raw mut (*this).base.base_code_assembler, index as i32, loc)
    }

    #[inline]
    pub unsafe fn unchecked_parameter(
        this: *mut Self,
        index: UnaryOpWithEmbeddedFeedbackDescriptorParameterIndices,
    ) -> TNode<IntPtrT> {
        CodeAssembler::unchecked_parameter::<IntPtrT>(&raw mut (*this).base.base_code_assembler, index as i32)
    }
}

impl rt::Destroy for NegateWithFeedbackAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut NegateWithFeedbackAssembler) { NegateWithFeedbackAssembler::destroy(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitwiseNotGenericBaselineAssembler {
    pub base: CodeStubAssembler,
}

impl BitwiseNotGenericBaselineAssembler {
    pub unsafe fn generate_bitwise_not_generic_baseline_impl(this: *mut Self) {
        let value = Self::parameter(
            this,
            UnaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices::Value,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_583_VALUE.p() }),
        );
        let feedback_offset = Self::unchecked_parameter(
            this,
            UnaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices::FeedbackOffset,
        );
        rt::object!(a = UnaryOpAssembler::construct(CodeAssembler::state(&raw mut (*this).base.base_code_assembler)));
        let result: TNode<Object> = {
            rt::temp!(t, function_102);
            UnaryOpAssembler::generate_bitwise_not_with_feedback(
                a,
                CodeStubAssembler::load_context_from_baseline(this as *mut CodeStubAssembler),
                value,
                {
                    UnaryOpAssembler::make_embedded_feedback_updater(
                        t.p(),
                        a,
                        CodeStubAssembler::load_bytecode_array_from_baseline(this as *mut CodeStubAssembler),
                        feedback_offset,
                    );
                    t.live()
                },
            )
        };
        CodeAssembler::return_(&raw mut (*this).base.base_code_assembler, result);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { CodeStubAssembler::destroy(this as *mut CodeStubAssembler); }
}

impl Generate {
    pub unsafe fn BitwiseNot_Generic_Baseline(state: *mut CodeAssemblerState) {
        rt::object!(assembler = BitwiseNotGenericBaselineAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"BitwiseNot_Generic_Baseline".as_ptr(),
            c"../../src/builtins/builtins-number-gen.cc".as_ptr(),
            176,
        );
        CodeStubAssembler::emit_builtin_prolog(
            assembler as *mut CodeStubAssembler,
            builtin::BitwiseNot_Generic_Baseline,
        );
        BitwiseNotGenericBaselineAssembler::generate_bitwise_not_generic_baseline_impl(assembler);
    }
}

impl BitwiseNotGenericBaselineAssembler {
    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::construct(this as *mut CodeStubAssembler, state);
    }

    #[inline]
    pub unsafe fn parameter(
        this: *mut Self,
        index: UnaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Object> {
        CodeAssembler::parameter_object(&raw mut (*this).base.base_code_assembler, index as i32, loc)
    }

    #[inline]
    pub unsafe fn unchecked_parameter(
        this: *mut Self,
        index: UnaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices,
    ) -> TNode<IntPtrT> {
        CodeAssembler::unchecked_parameter::<IntPtrT>(&raw mut (*this).base.base_code_assembler, index as i32)
    }
}

impl rt::Destroy for BitwiseNotGenericBaselineAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut BitwiseNotGenericBaselineAssembler) {
        BitwiseNotGenericBaselineAssembler::destroy(this)
    }
}

impl Generate {
    pub unsafe fn Decrement_Generic_Baseline(state: *mut CodeAssemblerState) {
        rt::object!(assembler = DecrementGenericBaselineAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"Decrement_Generic_Baseline".as_ptr(),
            c"../../src/builtins/builtins-number-gen.cc".as_ptr(),
            177,
        );
        CodeStubAssembler::emit_builtin_prolog(
            assembler as *mut CodeStubAssembler,
            builtin::Decrement_Generic_Baseline,
        );
        DecrementGenericBaselineAssembler::generate_decrement_generic_baseline_impl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DecrementGenericBaselineAssembler {
    pub base: CodeStubAssembler,
}

impl DecrementGenericBaselineAssembler {
    pub unsafe fn generate_decrement_generic_baseline_impl(this: *mut Self) {
        let value = Self::parameter(
            this,
            UnaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices::Value,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1984_VALUE.p() }),
        );
        let feedback_offset = Self::unchecked_parameter(
            this,
            UnaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices::FeedbackOffset,
        );
        rt::object!(a = UnaryOpAssembler::construct(CodeAssembler::state(&raw mut (*this).base.base_code_assembler)));
        let result: TNode<Object> = {
            rt::temp!(t, function_102);
            UnaryOpAssembler::generate_decrement_with_feedback(
                a,
                CodeStubAssembler::load_context_from_baseline(this as *mut CodeStubAssembler),
                value,
                {
                    UnaryOpAssembler::make_embedded_feedback_updater(
                        t.p(),
                        a,
                        CodeStubAssembler::load_bytecode_array_from_baseline(this as *mut CodeStubAssembler),
                        feedback_offset,
                    );
                    t.live()
                },
            )
        };
        CodeAssembler::return_(&raw mut (*this).base.base_code_assembler, result);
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
        index: UnaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Object> {
        CodeAssembler::parameter_object(&raw mut (*this).base.base_code_assembler, index as i32, loc)
    }

    #[inline]
    pub unsafe fn unchecked_parameter(
        this: *mut Self,
        index: UnaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices,
    ) -> TNode<IntPtrT> {
        CodeAssembler::unchecked_parameter::<IntPtrT>(&raw mut (*this).base.base_code_assembler, index as i32)
    }
}

impl rt::Destroy for DecrementGenericBaselineAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut DecrementGenericBaselineAssembler) { DecrementGenericBaselineAssembler::destroy(this) }
}

impl Generate {
    pub unsafe fn Increment_Generic_Baseline(state: *mut CodeAssemblerState) {
        rt::object!(assembler = IncrementGenericBaselineAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"Increment_Generic_Baseline".as_ptr(),
            c"../../src/builtins/builtins-number-gen.cc".as_ptr(),
            178,
        );
        CodeStubAssembler::emit_builtin_prolog(
            assembler as *mut CodeStubAssembler,
            builtin::Increment_Generic_Baseline,
        );
        IncrementGenericBaselineAssembler::generate_increment_generic_baseline_impl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IncrementGenericBaselineAssembler {
    pub base: CodeStubAssembler,
}

impl IncrementGenericBaselineAssembler {
    pub unsafe fn generate_increment_generic_baseline_impl(this: *mut Self) {
        let value = Self::parameter(
            this,
            UnaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices::Value,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_805_VALUE.p() }),
        );
        let feedback_offset = Self::unchecked_parameter(
            this,
            UnaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices::FeedbackOffset,
        );
        rt::object!(a = UnaryOpAssembler::construct(CodeAssembler::state(&raw mut (*this).base.base_code_assembler)));
        let result: TNode<Object> = {
            rt::temp!(t, function_102);
            UnaryOpAssembler::generate_increment_with_feedback(
                a,
                CodeStubAssembler::load_context_from_baseline(this as *mut CodeStubAssembler),
                value,
                {
                    UnaryOpAssembler::make_embedded_feedback_updater(
                        t.p(),
                        a,
                        CodeStubAssembler::load_bytecode_array_from_baseline(this as *mut CodeStubAssembler),
                        feedback_offset,
                    );
                    t.live()
                },
            )
        };
        CodeAssembler::return_(&raw mut (*this).base.base_code_assembler, result);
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
        index: UnaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Object> {
        CodeAssembler::parameter_object(&raw mut (*this).base.base_code_assembler, index as i32, loc)
    }

    #[inline]
    pub unsafe fn unchecked_parameter(
        this: *mut Self,
        index: UnaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices,
    ) -> TNode<IntPtrT> {
        CodeAssembler::unchecked_parameter::<IntPtrT>(&raw mut (*this).base.base_code_assembler, index as i32)
    }
}

impl rt::Destroy for IncrementGenericBaselineAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut IncrementGenericBaselineAssembler) { IncrementGenericBaselineAssembler::destroy(this) }
}

impl Generate {
    pub unsafe fn Negate_Generic_Baseline(state: *mut CodeAssemblerState) {
        rt::object!(assembler = NegateGenericBaselineAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"Negate_Generic_Baseline".as_ptr(),
            c"../../src/builtins/builtins-number-gen.cc".as_ptr(),
            179,
        );
        CodeStubAssembler::emit_builtin_prolog(assembler as *mut CodeStubAssembler, builtin::Negate_Generic_Baseline);
        NegateGenericBaselineAssembler::generate_negate_generic_baseline_impl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NegateGenericBaselineAssembler {
    pub base: CodeStubAssembler,
}

impl NegateGenericBaselineAssembler {
    pub unsafe fn generate_negate_generic_baseline_impl(this: *mut Self) {
        let value = Self::parameter(
            this,
            UnaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices::Value,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_78_VALUE.p() }),
        );
        let feedback_offset = Self::unchecked_parameter(
            this,
            UnaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices::FeedbackOffset,
        );
        rt::object!(a = UnaryOpAssembler::construct(CodeAssembler::state(&raw mut (*this).base.base_code_assembler)));
        let result: TNode<Object> = {
            rt::temp!(t, function_102);
            UnaryOpAssembler::generate_negate_with_feedback(
                a,
                CodeStubAssembler::load_context_from_baseline(this as *mut CodeStubAssembler),
                value,
                {
                    UnaryOpAssembler::make_embedded_feedback_updater(
                        t.p(),
                        a,
                        CodeStubAssembler::load_bytecode_array_from_baseline(this as *mut CodeStubAssembler),
                        feedback_offset,
                    );
                    t.live()
                },
            )
        };
        CodeAssembler::return_(&raw mut (*this).base.base_code_assembler, result);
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
        index: UnaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Object> {
        CodeAssembler::parameter_object(&raw mut (*this).base.base_code_assembler, index as i32, loc)
    }

    #[inline]
    pub unsafe fn unchecked_parameter(
        this: *mut Self,
        index: UnaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices,
    ) -> TNode<IntPtrT> {
        CodeAssembler::unchecked_parameter::<IntPtrT>(&raw mut (*this).base.base_code_assembler, index as i32)
    }
}

impl rt::Destroy for NegateGenericBaselineAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut NegateGenericBaselineAssembler) { NegateGenericBaselineAssembler::destroy(this) }
}

impl Generate {
    pub unsafe fn LessThan_WithEmbeddedFeedback(state: *mut CodeAssemblerState) {
        rt::object!(assembler = LessThanWithEmbeddedFeedbackAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"LessThan_WithEmbeddedFeedback".as_ptr(),
            c"../../src/builtins/builtins-number-gen.cc".as_ptr(),
            213,
        );
        CodeStubAssembler::emit_builtin_prolog(
            assembler as *mut CodeStubAssembler,
            builtin::LessThan_WithEmbeddedFeedback,
        );
        LessThanWithEmbeddedFeedbackAssembler::generate_less_than_with_embedded_feedback_impl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LessThanWithEmbeddedFeedbackAssembler {
    pub base: CodeStubAssembler,
}

impl LessThanWithEmbeddedFeedbackAssembler {
    pub unsafe fn generate_less_than_with_embedded_feedback_impl(this: *mut Self) {
        let lhs = Self::parameter::<Object>(
            this,
            CompareWithEmbeddedFeedbackDescriptorParameterIndices::Left,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_896_VALUE.p() }),
        );
        let rhs = Self::parameter::<Object>(
            this,
            CompareWithEmbeddedFeedbackDescriptorParameterIndices::Right,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_896_VALUE.p() }),
        );
        let context = Self::parameter::<Context>(
            this,
            CompareWithEmbeddedFeedbackDescriptorParameterIndices::Context,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_896_VALUE.p() }),
        );
        let bytecode_array = Self::parameter::<BytecodeArray>(
            this,
            CompareWithEmbeddedFeedbackDescriptorParameterIndices::BytecodeArray,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_896_VALUE.p() }),
        );
        let feedback_offset =
            Self::unchecked_parameter(this, CompareWithEmbeddedFeedbackDescriptorParameterIndices::FeedbackOffset);
        rt::object!(
            TypedCodeAssemblerVariable<Smi>,
            var_type_feedback = TypedCodeAssemblerVariable::<Smi>::construct::<
                { PHI_MACHINE_REPRESENTATION_OF_SMI as u8 },
            >(&raw mut (*this).base.base_code_assembler)
        );
        rt::object!(
            TypedCodeAssemblerVariable<Object>,
            var_exception = TypedCodeAssemblerVariable::<Object>::construct::<
                { PHI_MACHINE_REPRESENTATION_OF_OBJECT as u8 },
            >(&raw mut (*this).base.base_code_assembler)
        );
        rt::object!(
            if_exception = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::Deferred
            )
        );
        let result: TNode<Boolean> = {
            rt::object!(
                handler = ScopedExceptionHandler::construct_code_assembler_label(
                    &raw mut (*this).base.base_code_assembler,
                    if_exception,
                    var_exception
                )
            );
            CodeStubAssembler::relational_comparison(
                this as *mut CodeStubAssembler,
                Operation::LessThan,
                lhs,
                rhs,
                context,
                var_type_feedback,
            )
        };
        CodeStubAssembler::update_embedded_feedback::<EmbeddedFeedbackTraitsCompareOperationFeedback, 5>(
            this as *mut CodeStubAssembler,
            TypedCodeAssemblerVariable::<Smi>::value(var_type_feedback),
            bytecode_array,
            feedback_offset,
        );
        CodeAssembler::return_(&raw mut (*this).base.base_code_assembler, TNode::<Object>::from_t_node_boolean(result));
        CodeStubAssembler::bind(this as *mut CodeStubAssembler, if_exception);
        CodeStubAssembler::update_embedded_feedback::<EmbeddedFeedbackTraitsCompareOperationFeedback, 5>(
            this as *mut CodeStubAssembler,
            TypedCodeAssemblerVariable::<Smi>::value(var_type_feedback),
            bytecode_array,
            feedback_offset,
        );
        CodeAssembler::call_runtime_object_function_id_2::<Object>(
            &raw mut (*this).base.base_code_assembler,
            FunctionId::ReThrow,
            TNode::<Object>::from_t_node_context(context),
            TypedCodeAssemblerVariable::<Object>::value(var_exception),
        );
        CodeAssembler::unreachable(&raw mut (*this).base.base_code_assembler);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { CodeStubAssembler::destroy(this as *mut CodeStubAssembler); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::construct(this as *mut CodeStubAssembler, state);
    }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        this: *mut Self,
        index: CompareWithEmbeddedFeedbackDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<T>
    where
        CodeAssembler: Parameter<T>,
    {
        <CodeAssembler as Parameter<T>>::parameter(&raw mut (*this).base.base_code_assembler, index as i32, loc)
    }

    #[inline]
    pub unsafe fn unchecked_parameter(
        this: *mut Self,
        index: CompareWithEmbeddedFeedbackDescriptorParameterIndices,
    ) -> TNode<IntPtrT> {
        CodeAssembler::unchecked_parameter::<IntPtrT>(&raw mut (*this).base.base_code_assembler, index as i32)
    }
}

impl rt::Destroy for LessThanWithEmbeddedFeedbackAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut LessThanWithEmbeddedFeedbackAssembler) {
        LessThanWithEmbeddedFeedbackAssembler::destroy(this)
    }
}

impl Generate {
    pub unsafe fn LessThanOrEqual_WithEmbeddedFeedback(state: *mut CodeAssemblerState) {
        rt::object!(assembler = LessThanOrEqualWithEmbeddedFeedbackAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"LessThanOrEqual_WithEmbeddedFeedback".as_ptr(),
            c"../../src/builtins/builtins-number-gen.cc".as_ptr(),
            214,
        );
        CodeStubAssembler::emit_builtin_prolog(
            assembler as *mut CodeStubAssembler,
            builtin::LessThanOrEqual_WithEmbeddedFeedback,
        );
        LessThanOrEqualWithEmbeddedFeedbackAssembler::generate_less_than_or_equal_with_embedded_feedback_impl(
            assembler,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LessThanOrEqualWithEmbeddedFeedbackAssembler {
    pub base: CodeStubAssembler,
}

impl LessThanOrEqualWithEmbeddedFeedbackAssembler {
    pub unsafe fn generate_less_than_or_equal_with_embedded_feedback_impl(this: *mut Self) {
        let lhs = Self::parameter::<Object>(
            this,
            CompareWithEmbeddedFeedbackDescriptorParameterIndices::Left,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1761_VALUE.p() }),
        );
        let rhs = Self::parameter::<Object>(
            this,
            CompareWithEmbeddedFeedbackDescriptorParameterIndices::Right,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1761_VALUE.p() }),
        );
        let context = Self::parameter::<Context>(
            this,
            CompareWithEmbeddedFeedbackDescriptorParameterIndices::Context,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1761_VALUE.p() }),
        );
        let bytecode_array = Self::parameter::<BytecodeArray>(
            this,
            CompareWithEmbeddedFeedbackDescriptorParameterIndices::BytecodeArray,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1761_VALUE.p() }),
        );
        let feedback_offset =
            Self::unchecked_parameter(this, CompareWithEmbeddedFeedbackDescriptorParameterIndices::FeedbackOffset);
        rt::object!(
            TypedCodeAssemblerVariable<Smi>,
            var_type_feedback = TypedCodeAssemblerVariable::<Smi>::construct::<
                { PHI_MACHINE_REPRESENTATION_OF_SMI as u8 },
            >(&raw mut (*this).base.base_code_assembler)
        );
        rt::object!(
            TypedCodeAssemblerVariable<Object>,
            var_exception = TypedCodeAssemblerVariable::<Object>::construct::<
                { PHI_MACHINE_REPRESENTATION_OF_OBJECT as u8 },
            >(&raw mut (*this).base.base_code_assembler)
        );
        rt::object!(
            if_exception = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::Deferred
            )
        );
        let result: TNode<Boolean> = {
            rt::object!(
                handler = ScopedExceptionHandler::construct_code_assembler_label(
                    &raw mut (*this).base.base_code_assembler,
                    if_exception,
                    var_exception
                )
            );
            CodeStubAssembler::relational_comparison(
                this as *mut CodeStubAssembler,
                Operation::LessThanOrEqual,
                lhs,
                rhs,
                context,
                var_type_feedback,
            )
        };
        CodeStubAssembler::update_embedded_feedback::<EmbeddedFeedbackTraitsCompareOperationFeedback, 5>(
            this as *mut CodeStubAssembler,
            TypedCodeAssemblerVariable::<Smi>::value(var_type_feedback),
            bytecode_array,
            feedback_offset,
        );
        CodeAssembler::return_(&raw mut (*this).base.base_code_assembler, TNode::<Object>::from_t_node_boolean(result));
        CodeStubAssembler::bind(this as *mut CodeStubAssembler, if_exception);
        CodeStubAssembler::update_embedded_feedback::<EmbeddedFeedbackTraitsCompareOperationFeedback, 5>(
            this as *mut CodeStubAssembler,
            TypedCodeAssemblerVariable::<Smi>::value(var_type_feedback),
            bytecode_array,
            feedback_offset,
        );
        CodeAssembler::call_runtime_object_function_id_2::<Object>(
            &raw mut (*this).base.base_code_assembler,
            FunctionId::ReThrow,
            TNode::<Object>::from_t_node_context(context),
            TypedCodeAssemblerVariable::<Object>::value(var_exception),
        );
        CodeAssembler::unreachable(&raw mut (*this).base.base_code_assembler);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { CodeStubAssembler::destroy(this as *mut CodeStubAssembler); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::construct(this as *mut CodeStubAssembler, state);
    }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        this: *mut Self,
        index: CompareWithEmbeddedFeedbackDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<T>
    where
        CodeAssembler: Parameter<T>,
    {
        <CodeAssembler as Parameter<T>>::parameter(&raw mut (*this).base.base_code_assembler, index as i32, loc)
    }

    #[inline]
    pub unsafe fn unchecked_parameter(
        this: *mut Self,
        index: CompareWithEmbeddedFeedbackDescriptorParameterIndices,
    ) -> TNode<IntPtrT> {
        CodeAssembler::unchecked_parameter::<IntPtrT>(&raw mut (*this).base.base_code_assembler, index as i32)
    }
}

impl rt::Destroy for LessThanOrEqualWithEmbeddedFeedbackAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut LessThanOrEqualWithEmbeddedFeedbackAssembler) {
        LessThanOrEqualWithEmbeddedFeedbackAssembler::destroy(this)
    }
}

impl Generate {
    pub unsafe fn GreaterThan_WithEmbeddedFeedback(state: *mut CodeAssemblerState) {
        rt::object!(assembler = GreaterThanWithEmbeddedFeedbackAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"GreaterThan_WithEmbeddedFeedback".as_ptr(),
            c"../../src/builtins/builtins-number-gen.cc".as_ptr(),
            215,
        );
        CodeStubAssembler::emit_builtin_prolog(
            assembler as *mut CodeStubAssembler,
            builtin::GreaterThan_WithEmbeddedFeedback,
        );
        GreaterThanWithEmbeddedFeedbackAssembler::generate_greater_than_with_embedded_feedback_impl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GreaterThanWithEmbeddedFeedbackAssembler {
    pub base: CodeStubAssembler,
}

impl GreaterThanWithEmbeddedFeedbackAssembler {
    pub unsafe fn generate_greater_than_with_embedded_feedback_impl(this: *mut Self) {
        let lhs = Self::parameter::<Object>(
            this,
            CompareWithEmbeddedFeedbackDescriptorParameterIndices::Left,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_309_VALUE.p() }),
        );
        let rhs = Self::parameter::<Object>(
            this,
            CompareWithEmbeddedFeedbackDescriptorParameterIndices::Right,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_309_VALUE.p() }),
        );
        let context = Self::parameter::<Context>(
            this,
            CompareWithEmbeddedFeedbackDescriptorParameterIndices::Context,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_309_VALUE.p() }),
        );
        let bytecode_array = Self::parameter::<BytecodeArray>(
            this,
            CompareWithEmbeddedFeedbackDescriptorParameterIndices::BytecodeArray,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_309_VALUE.p() }),
        );
        let feedback_offset =
            Self::unchecked_parameter(this, CompareWithEmbeddedFeedbackDescriptorParameterIndices::FeedbackOffset);
        rt::object!(
            TypedCodeAssemblerVariable<Smi>,
            var_type_feedback = TypedCodeAssemblerVariable::<Smi>::construct::<
                { PHI_MACHINE_REPRESENTATION_OF_SMI as u8 },
            >(&raw mut (*this).base.base_code_assembler)
        );
        rt::object!(
            TypedCodeAssemblerVariable<Object>,
            var_exception = TypedCodeAssemblerVariable::<Object>::construct::<
                { PHI_MACHINE_REPRESENTATION_OF_OBJECT as u8 },
            >(&raw mut (*this).base.base_code_assembler)
        );
        rt::object!(
            if_exception = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::Deferred
            )
        );
        let result: TNode<Boolean> = {
            rt::object!(
                handler = ScopedExceptionHandler::construct_code_assembler_label(
                    &raw mut (*this).base.base_code_assembler,
                    if_exception,
                    var_exception
                )
            );
            CodeStubAssembler::relational_comparison(
                this as *mut CodeStubAssembler,
                Operation::GreaterThan,
                lhs,
                rhs,
                context,
                var_type_feedback,
            )
        };
        CodeStubAssembler::update_embedded_feedback::<EmbeddedFeedbackTraitsCompareOperationFeedback, 5>(
            this as *mut CodeStubAssembler,
            TypedCodeAssemblerVariable::<Smi>::value(var_type_feedback),
            bytecode_array,
            feedback_offset,
        );
        CodeAssembler::return_(&raw mut (*this).base.base_code_assembler, TNode::<Object>::from_t_node_boolean(result));
        CodeStubAssembler::bind(this as *mut CodeStubAssembler, if_exception);
        CodeStubAssembler::update_embedded_feedback::<EmbeddedFeedbackTraitsCompareOperationFeedback, 5>(
            this as *mut CodeStubAssembler,
            TypedCodeAssemblerVariable::<Smi>::value(var_type_feedback),
            bytecode_array,
            feedback_offset,
        );
        CodeAssembler::call_runtime_object_function_id_2::<Object>(
            &raw mut (*this).base.base_code_assembler,
            FunctionId::ReThrow,
            TNode::<Object>::from_t_node_context(context),
            TypedCodeAssemblerVariable::<Object>::value(var_exception),
        );
        CodeAssembler::unreachable(&raw mut (*this).base.base_code_assembler);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { CodeStubAssembler::destroy(this as *mut CodeStubAssembler); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::construct(this as *mut CodeStubAssembler, state);
    }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        this: *mut Self,
        index: CompareWithEmbeddedFeedbackDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<T>
    where
        CodeAssembler: Parameter<T>,
    {
        <CodeAssembler as Parameter<T>>::parameter(&raw mut (*this).base.base_code_assembler, index as i32, loc)
    }

    #[inline]
    pub unsafe fn unchecked_parameter(
        this: *mut Self,
        index: CompareWithEmbeddedFeedbackDescriptorParameterIndices,
    ) -> TNode<IntPtrT> {
        CodeAssembler::unchecked_parameter::<IntPtrT>(&raw mut (*this).base.base_code_assembler, index as i32)
    }
}

impl rt::Destroy for GreaterThanWithEmbeddedFeedbackAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut GreaterThanWithEmbeddedFeedbackAssembler) {
        GreaterThanWithEmbeddedFeedbackAssembler::destroy(this)
    }
}

impl Generate {
    pub unsafe fn GreaterThanOrEqual_WithEmbeddedFeedback(state: *mut CodeAssemblerState) {
        rt::object!(assembler = GreaterThanOrEqualWithEmbeddedFeedbackAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"GreaterThanOrEqual_WithEmbeddedFeedback".as_ptr(),
            c"../../src/builtins/builtins-number-gen.cc".as_ptr(),
            216,
        );
        CodeStubAssembler::emit_builtin_prolog(
            assembler as *mut CodeStubAssembler,
            builtin::GreaterThanOrEqual_WithEmbeddedFeedback,
        );
        GreaterThanOrEqualWithEmbeddedFeedbackAssembler::generate_greater_than_or_equal_with_embedded_feedback_impl(
            assembler,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GreaterThanOrEqualWithEmbeddedFeedbackAssembler {
    pub base: CodeStubAssembler,
}

impl GreaterThanOrEqualWithEmbeddedFeedbackAssembler {
    pub unsafe fn generate_greater_than_or_equal_with_embedded_feedback_impl(this: *mut Self) {
        let lhs = Self::parameter::<Object>(
            this,
            CompareWithEmbeddedFeedbackDescriptorParameterIndices::Left,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_139_VALUE.p() }),
        );
        let rhs = Self::parameter::<Object>(
            this,
            CompareWithEmbeddedFeedbackDescriptorParameterIndices::Right,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_139_VALUE.p() }),
        );
        let context = Self::parameter::<Context>(
            this,
            CompareWithEmbeddedFeedbackDescriptorParameterIndices::Context,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_139_VALUE.p() }),
        );
        let bytecode_array = Self::parameter::<BytecodeArray>(
            this,
            CompareWithEmbeddedFeedbackDescriptorParameterIndices::BytecodeArray,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_139_VALUE.p() }),
        );
        let feedback_offset =
            Self::unchecked_parameter(this, CompareWithEmbeddedFeedbackDescriptorParameterIndices::FeedbackOffset);
        rt::object!(
            TypedCodeAssemblerVariable<Smi>,
            var_type_feedback = TypedCodeAssemblerVariable::<Smi>::construct::<
                { PHI_MACHINE_REPRESENTATION_OF_SMI as u8 },
            >(&raw mut (*this).base.base_code_assembler)
        );
        rt::object!(
            TypedCodeAssemblerVariable<Object>,
            var_exception = TypedCodeAssemblerVariable::<Object>::construct::<
                { PHI_MACHINE_REPRESENTATION_OF_OBJECT as u8 },
            >(&raw mut (*this).base.base_code_assembler)
        );
        rt::object!(
            if_exception = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::Deferred
            )
        );
        let result: TNode<Boolean> = {
            rt::object!(
                handler = ScopedExceptionHandler::construct_code_assembler_label(
                    &raw mut (*this).base.base_code_assembler,
                    if_exception,
                    var_exception
                )
            );
            CodeStubAssembler::relational_comparison(
                this as *mut CodeStubAssembler,
                Operation::GreaterThanOrEqual,
                lhs,
                rhs,
                context,
                var_type_feedback,
            )
        };
        CodeStubAssembler::update_embedded_feedback::<EmbeddedFeedbackTraitsCompareOperationFeedback, 5>(
            this as *mut CodeStubAssembler,
            TypedCodeAssemblerVariable::<Smi>::value(var_type_feedback),
            bytecode_array,
            feedback_offset,
        );
        CodeAssembler::return_(&raw mut (*this).base.base_code_assembler, TNode::<Object>::from_t_node_boolean(result));
        CodeStubAssembler::bind(this as *mut CodeStubAssembler, if_exception);
        CodeStubAssembler::update_embedded_feedback::<EmbeddedFeedbackTraitsCompareOperationFeedback, 5>(
            this as *mut CodeStubAssembler,
            TypedCodeAssemblerVariable::<Smi>::value(var_type_feedback),
            bytecode_array,
            feedback_offset,
        );
        CodeAssembler::call_runtime_object_function_id_2::<Object>(
            &raw mut (*this).base.base_code_assembler,
            FunctionId::ReThrow,
            TNode::<Object>::from_t_node_context(context),
            TypedCodeAssemblerVariable::<Object>::value(var_exception),
        );
        CodeAssembler::unreachable(&raw mut (*this).base.base_code_assembler);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { CodeStubAssembler::destroy(this as *mut CodeStubAssembler); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::construct(this as *mut CodeStubAssembler, state);
    }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        this: *mut Self,
        index: CompareWithEmbeddedFeedbackDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<T>
    where
        CodeAssembler: Parameter<T>,
    {
        <CodeAssembler as Parameter<T>>::parameter(&raw mut (*this).base.base_code_assembler, index as i32, loc)
    }

    #[inline]
    pub unsafe fn unchecked_parameter(
        this: *mut Self,
        index: CompareWithEmbeddedFeedbackDescriptorParameterIndices,
    ) -> TNode<IntPtrT> {
        CodeAssembler::unchecked_parameter::<IntPtrT>(&raw mut (*this).base.base_code_assembler, index as i32)
    }
}

impl rt::Destroy for GreaterThanOrEqualWithEmbeddedFeedbackAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut GreaterThanOrEqualWithEmbeddedFeedbackAssembler) {
        GreaterThanOrEqualWithEmbeddedFeedbackAssembler::destroy(this)
    }
}

impl Generate {
    pub unsafe fn LessThan_Generic_Baseline(state: *mut CodeAssemblerState) {
        rt::object!(assembler = LessThanGenericBaselineAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"LessThan_Generic_Baseline".as_ptr(),
            c"../../src/builtins/builtins-number-gen.cc".as_ptr(),
            251,
        );
        CodeStubAssembler::emit_builtin_prolog(assembler as *mut CodeStubAssembler, builtin::LessThan_Generic_Baseline);
        LessThanGenericBaselineAssembler::generate_less_than_generic_baseline_impl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LessThanGenericBaselineAssembler {
    pub base: CodeStubAssembler,
}

impl LessThanGenericBaselineAssembler {
    pub unsafe fn generate_less_than_generic_baseline_impl(this: *mut Self) {
        let lhs = Self::parameter(
            this,
            CompareWithEmbeddedFeedbackOffsetDescriptorParameterIndices::Left,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_436_VALUE.p() }),
        );
        let rhs = Self::parameter(
            this,
            CompareWithEmbeddedFeedbackOffsetDescriptorParameterIndices::Right,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_436_VALUE.p() }),
        );
        let feedback_offset = Self::unchecked_parameter(
            this,
            CompareWithEmbeddedFeedbackOffsetDescriptorParameterIndices::FeedbackOffset,
        );
        rt::object!(
            TypedCodeAssemblerVariable<Smi>,
            var_type_feedback = TypedCodeAssemblerVariable::<Smi>::construct::<
                { PHI_MACHINE_REPRESENTATION_OF_SMI as u8 },
            >(&raw mut (*this).base.base_code_assembler)
        );
        rt::object!(
            TypedCodeAssemblerVariable<Object>,
            var_exception = TypedCodeAssemblerVariable::<Object>::construct::<
                { PHI_MACHINE_REPRESENTATION_OF_OBJECT as u8 },
            >(&raw mut (*this).base.base_code_assembler)
        );
        rt::object!(
            if_exception = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::Deferred
            )
        );
        let result: TNode<Boolean> = {
            rt::object!(
                handler = ScopedExceptionHandler::construct_code_assembler_label(
                    &raw mut (*this).base.base_code_assembler,
                    if_exception,
                    var_exception
                )
            );
            {
                rt::temp!(t, function_2<TNode<Context>>);
                function_2::<TNode<Context>>::construct::<GenerateLessThanGenericBaselineImplClosure>(
                    t.p(),
                    GenerateLessThanGenericBaselineImplClosure { this_: this },
                );
                CodeStubAssembler::relational_comparison_fn(
                    this as *mut CodeStubAssembler,
                    Operation::LessThan,
                    lhs,
                    rhs,
                    t.live(),
                    var_type_feedback,
                )
            }
        };
        let mut bytecode_array = CodeStubAssembler::load_bytecode_array_from_baseline(this as *mut CodeStubAssembler);
        CodeStubAssembler::update_embedded_feedback::<EmbeddedFeedbackTraitsCompareOperationFeedback, 5>(
            this as *mut CodeStubAssembler,
            TypedCodeAssemblerVariable::<Smi>::value(var_type_feedback),
            bytecode_array,
            feedback_offset,
        );
        CodeAssembler::return_(&raw mut (*this).base.base_code_assembler, TNode::<Object>::from_t_node_boolean(result));
        CodeStubAssembler::bind(this as *mut CodeStubAssembler, if_exception);
        bytecode_array = CodeStubAssembler::load_bytecode_array_from_baseline(this as *mut CodeStubAssembler);
        CodeStubAssembler::update_embedded_feedback::<EmbeddedFeedbackTraitsCompareOperationFeedback, 5>(
            this as *mut CodeStubAssembler,
            TypedCodeAssemblerVariable::<Smi>::value(var_type_feedback),
            bytecode_array,
            feedback_offset,
        );
        CodeAssembler::call_runtime_object_function_id_2::<Object>(
            &raw mut (*this).base.base_code_assembler,
            FunctionId::ReThrow,
            TNode::<Object>::from_t_node_context(CodeStubAssembler::load_context_from_baseline(
                this as *mut CodeStubAssembler,
            )),
            TypedCodeAssemblerVariable::<Object>::value(var_exception),
        );
        CodeAssembler::unreachable(&raw mut (*this).base.base_code_assembler);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { CodeStubAssembler::destroy(this as *mut CodeStubAssembler); }
}

impl Call<TNode<Context>, 0> for GenerateLessThanGenericBaselineImplClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self) -> TNode<Context> { GenerateLessThanGenericBaselineImplClosure::call(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GenerateLessThanGenericBaselineImplClosure {
    pub this_: *mut LessThanGenericBaselineAssembler,
}

impl GenerateLessThanGenericBaselineImplClosure {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode<Context> {
        CodeStubAssembler::load_context_from_baseline((*this).this_ as *mut CodeStubAssembler)
    }
}

impl LessThanGenericBaselineAssembler {
    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::construct(this as *mut CodeStubAssembler, state);
    }

    #[inline]
    pub unsafe fn parameter(
        this: *mut Self,
        index: CompareWithEmbeddedFeedbackOffsetDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Object> {
        CodeAssembler::parameter_object(&raw mut (*this).base.base_code_assembler, index as i32, loc)
    }

    #[inline]
    pub unsafe fn unchecked_parameter(
        this: *mut Self,
        index: CompareWithEmbeddedFeedbackOffsetDescriptorParameterIndices,
    ) -> TNode<IntPtrT> {
        CodeAssembler::unchecked_parameter::<IntPtrT>(&raw mut (*this).base.base_code_assembler, index as i32)
    }
}

impl rt::Destroy for LessThanGenericBaselineAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut LessThanGenericBaselineAssembler) { LessThanGenericBaselineAssembler::destroy(this) }
}

impl Generate {
    pub unsafe fn LessThanOrEqual_Generic_Baseline(state: *mut CodeAssemblerState) {
        rt::object!(assembler = LessThanOrEqualGenericBaselineAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"LessThanOrEqual_Generic_Baseline".as_ptr(),
            c"../../src/builtins/builtins-number-gen.cc".as_ptr(),
            252,
        );
        CodeStubAssembler::emit_builtin_prolog(
            assembler as *mut CodeStubAssembler,
            builtin::LessThanOrEqual_Generic_Baseline,
        );
        LessThanOrEqualGenericBaselineAssembler::generate_less_than_or_equal_generic_baseline_impl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LessThanOrEqualGenericBaselineAssembler {
    pub base: CodeStubAssembler,
}

impl LessThanOrEqualGenericBaselineAssembler {
    pub unsafe fn generate_less_than_or_equal_generic_baseline_impl(this: *mut Self) {
        let lhs = Self::parameter(
            this,
            CompareWithEmbeddedFeedbackOffsetDescriptorParameterIndices::Left,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1444_VALUE.p() }),
        );
        let rhs = Self::parameter(
            this,
            CompareWithEmbeddedFeedbackOffsetDescriptorParameterIndices::Right,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1444_VALUE.p() }),
        );
        let feedback_offset = Self::unchecked_parameter(
            this,
            CompareWithEmbeddedFeedbackOffsetDescriptorParameterIndices::FeedbackOffset,
        );
        rt::object!(
            TypedCodeAssemblerVariable<Smi>,
            var_type_feedback = TypedCodeAssemblerVariable::<Smi>::construct::<
                { PHI_MACHINE_REPRESENTATION_OF_SMI as u8 },
            >(&raw mut (*this).base.base_code_assembler)
        );
        rt::object!(
            TypedCodeAssemblerVariable<Object>,
            var_exception = TypedCodeAssemblerVariable::<Object>::construct::<
                { PHI_MACHINE_REPRESENTATION_OF_OBJECT as u8 },
            >(&raw mut (*this).base.base_code_assembler)
        );
        rt::object!(
            if_exception = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::Deferred
            )
        );
        let result: TNode<Boolean> = {
            rt::object!(
                handler = ScopedExceptionHandler::construct_code_assembler_label(
                    &raw mut (*this).base.base_code_assembler,
                    if_exception,
                    var_exception
                )
            );
            {
                rt::temp!(t, function_2<TNode<Context>>);
                function_2::<TNode<Context>>::construct::<GenerateLessThanOrEqualGenericBaselineImplClosure>(
                    t.p(),
                    GenerateLessThanOrEqualGenericBaselineImplClosure { this_: this },
                );
                CodeStubAssembler::relational_comparison_fn(
                    this as *mut CodeStubAssembler,
                    Operation::LessThanOrEqual,
                    lhs,
                    rhs,
                    t.live(),
                    var_type_feedback,
                )
            }
        };
        let mut bytecode_array = CodeStubAssembler::load_bytecode_array_from_baseline(this as *mut CodeStubAssembler);
        CodeStubAssembler::update_embedded_feedback::<EmbeddedFeedbackTraitsCompareOperationFeedback, 5>(
            this as *mut CodeStubAssembler,
            TypedCodeAssemblerVariable::<Smi>::value(var_type_feedback),
            bytecode_array,
            feedback_offset,
        );
        CodeAssembler::return_(&raw mut (*this).base.base_code_assembler, TNode::<Object>::from_t_node_boolean(result));
        CodeStubAssembler::bind(this as *mut CodeStubAssembler, if_exception);
        bytecode_array = CodeStubAssembler::load_bytecode_array_from_baseline(this as *mut CodeStubAssembler);
        CodeStubAssembler::update_embedded_feedback::<EmbeddedFeedbackTraitsCompareOperationFeedback, 5>(
            this as *mut CodeStubAssembler,
            TypedCodeAssemblerVariable::<Smi>::value(var_type_feedback),
            bytecode_array,
            feedback_offset,
        );
        CodeAssembler::call_runtime_object_function_id_2::<Object>(
            &raw mut (*this).base.base_code_assembler,
            FunctionId::ReThrow,
            TNode::<Object>::from_t_node_context(CodeStubAssembler::load_context_from_baseline(
                this as *mut CodeStubAssembler,
            )),
            TypedCodeAssemblerVariable::<Object>::value(var_exception),
        );
        CodeAssembler::unreachable(&raw mut (*this).base.base_code_assembler);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { CodeStubAssembler::destroy(this as *mut CodeStubAssembler); }
}

impl Call<TNode<Context>, 0> for GenerateLessThanOrEqualGenericBaselineImplClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self) -> TNode<Context> {
        GenerateLessThanOrEqualGenericBaselineImplClosure::call(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GenerateLessThanOrEqualGenericBaselineImplClosure {
    pub this_: *mut LessThanOrEqualGenericBaselineAssembler,
}

impl GenerateLessThanOrEqualGenericBaselineImplClosure {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode<Context> {
        CodeStubAssembler::load_context_from_baseline((*this).this_ as *mut CodeStubAssembler)
    }
}

impl LessThanOrEqualGenericBaselineAssembler {
    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::construct(this as *mut CodeStubAssembler, state);
    }

    #[inline]
    pub unsafe fn parameter(
        this: *mut Self,
        index: CompareWithEmbeddedFeedbackOffsetDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Object> {
        CodeAssembler::parameter_object(&raw mut (*this).base.base_code_assembler, index as i32, loc)
    }

    #[inline]
    pub unsafe fn unchecked_parameter(
        this: *mut Self,
        index: CompareWithEmbeddedFeedbackOffsetDescriptorParameterIndices,
    ) -> TNode<IntPtrT> {
        CodeAssembler::unchecked_parameter::<IntPtrT>(&raw mut (*this).base.base_code_assembler, index as i32)
    }
}

impl rt::Destroy for LessThanOrEqualGenericBaselineAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut LessThanOrEqualGenericBaselineAssembler) {
        LessThanOrEqualGenericBaselineAssembler::destroy(this)
    }
}

impl Generate {
    pub unsafe fn GreaterThan_Generic_Baseline(state: *mut CodeAssemblerState) {
        rt::object!(assembler = GreaterThanGenericBaselineAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"GreaterThan_Generic_Baseline".as_ptr(),
            c"../../src/builtins/builtins-number-gen.cc".as_ptr(),
            253,
        );
        CodeStubAssembler::emit_builtin_prolog(
            assembler as *mut CodeStubAssembler,
            builtin::GreaterThan_Generic_Baseline,
        );
        GreaterThanGenericBaselineAssembler::generate_greater_than_generic_baseline_impl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GreaterThanGenericBaselineAssembler {
    pub base: CodeStubAssembler,
}

impl GreaterThanGenericBaselineAssembler {
    pub unsafe fn generate_greater_than_generic_baseline_impl(this: *mut Self) {
        let lhs = Self::parameter(
            this,
            CompareWithEmbeddedFeedbackOffsetDescriptorParameterIndices::Left,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1850_VALUE.p() }),
        );
        let rhs = Self::parameter(
            this,
            CompareWithEmbeddedFeedbackOffsetDescriptorParameterIndices::Right,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1850_VALUE.p() }),
        );
        let feedback_offset = Self::unchecked_parameter(
            this,
            CompareWithEmbeddedFeedbackOffsetDescriptorParameterIndices::FeedbackOffset,
        );
        rt::object!(
            TypedCodeAssemblerVariable<Smi>,
            var_type_feedback = TypedCodeAssemblerVariable::<Smi>::construct::<
                { PHI_MACHINE_REPRESENTATION_OF_SMI as u8 },
            >(&raw mut (*this).base.base_code_assembler)
        );
        rt::object!(
            TypedCodeAssemblerVariable<Object>,
            var_exception = TypedCodeAssemblerVariable::<Object>::construct::<
                { PHI_MACHINE_REPRESENTATION_OF_OBJECT as u8 },
            >(&raw mut (*this).base.base_code_assembler)
        );
        rt::object!(
            if_exception = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::Deferred
            )
        );
        let result: TNode<Boolean> = {
            rt::object!(
                handler = ScopedExceptionHandler::construct_code_assembler_label(
                    &raw mut (*this).base.base_code_assembler,
                    if_exception,
                    var_exception
                )
            );
            {
                rt::temp!(t, function_2<TNode<Context>>);
                function_2::<TNode<Context>>::construct::<GenerateGreaterThanGenericBaselineImplClosure>(
                    t.p(),
                    GenerateGreaterThanGenericBaselineImplClosure { this_: this },
                );
                CodeStubAssembler::relational_comparison_fn(
                    this as *mut CodeStubAssembler,
                    Operation::GreaterThan,
                    lhs,
                    rhs,
                    t.live(),
                    var_type_feedback,
                )
            }
        };
        let mut bytecode_array = CodeStubAssembler::load_bytecode_array_from_baseline(this as *mut CodeStubAssembler);
        CodeStubAssembler::update_embedded_feedback::<EmbeddedFeedbackTraitsCompareOperationFeedback, 5>(
            this as *mut CodeStubAssembler,
            TypedCodeAssemblerVariable::<Smi>::value(var_type_feedback),
            bytecode_array,
            feedback_offset,
        );
        CodeAssembler::return_(&raw mut (*this).base.base_code_assembler, TNode::<Object>::from_t_node_boolean(result));
        CodeStubAssembler::bind(this as *mut CodeStubAssembler, if_exception);
        bytecode_array = CodeStubAssembler::load_bytecode_array_from_baseline(this as *mut CodeStubAssembler);
        CodeStubAssembler::update_embedded_feedback::<EmbeddedFeedbackTraitsCompareOperationFeedback, 5>(
            this as *mut CodeStubAssembler,
            TypedCodeAssemblerVariable::<Smi>::value(var_type_feedback),
            bytecode_array,
            feedback_offset,
        );
        CodeAssembler::call_runtime_object_function_id_2::<Object>(
            &raw mut (*this).base.base_code_assembler,
            FunctionId::ReThrow,
            TNode::<Object>::from_t_node_context(CodeStubAssembler::load_context_from_baseline(
                this as *mut CodeStubAssembler,
            )),
            TypedCodeAssemblerVariable::<Object>::value(var_exception),
        );
        CodeAssembler::unreachable(&raw mut (*this).base.base_code_assembler);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { CodeStubAssembler::destroy(this as *mut CodeStubAssembler); }
}

impl Call<TNode<Context>, 0> for GenerateGreaterThanGenericBaselineImplClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self) -> TNode<Context> { GenerateGreaterThanGenericBaselineImplClosure::call(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GenerateGreaterThanGenericBaselineImplClosure {
    pub this_: *mut GreaterThanGenericBaselineAssembler,
}

impl GenerateGreaterThanGenericBaselineImplClosure {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode<Context> {
        CodeStubAssembler::load_context_from_baseline((*this).this_ as *mut CodeStubAssembler)
    }
}

impl GreaterThanGenericBaselineAssembler {
    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::construct(this as *mut CodeStubAssembler, state);
    }

    #[inline]
    pub unsafe fn parameter(
        this: *mut Self,
        index: CompareWithEmbeddedFeedbackOffsetDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Object> {
        CodeAssembler::parameter_object(&raw mut (*this).base.base_code_assembler, index as i32, loc)
    }

    #[inline]
    pub unsafe fn unchecked_parameter(
        this: *mut Self,
        index: CompareWithEmbeddedFeedbackOffsetDescriptorParameterIndices,
    ) -> TNode<IntPtrT> {
        CodeAssembler::unchecked_parameter::<IntPtrT>(&raw mut (*this).base.base_code_assembler, index as i32)
    }
}

impl rt::Destroy for GreaterThanGenericBaselineAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut GreaterThanGenericBaselineAssembler) {
        GreaterThanGenericBaselineAssembler::destroy(this)
    }
}

impl Generate {
    pub unsafe fn GreaterThanOrEqual_Generic_Baseline(state: *mut CodeAssemblerState) {
        rt::object!(assembler = GreaterThanOrEqualGenericBaselineAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"GreaterThanOrEqual_Generic_Baseline".as_ptr(),
            c"../../src/builtins/builtins-number-gen.cc".as_ptr(),
            254,
        );
        CodeStubAssembler::emit_builtin_prolog(
            assembler as *mut CodeStubAssembler,
            builtin::GreaterThanOrEqual_Generic_Baseline,
        );
        GreaterThanOrEqualGenericBaselineAssembler::generate_greater_than_or_equal_generic_baseline_impl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GreaterThanOrEqualGenericBaselineAssembler {
    pub base: CodeStubAssembler,
}

impl GreaterThanOrEqualGenericBaselineAssembler {
    pub unsafe fn generate_greater_than_or_equal_generic_baseline_impl(this: *mut Self) {
        let lhs = Self::parameter(
            this,
            CompareWithEmbeddedFeedbackOffsetDescriptorParameterIndices::Left,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1498_VALUE.p() }),
        );
        let rhs = Self::parameter(
            this,
            CompareWithEmbeddedFeedbackOffsetDescriptorParameterIndices::Right,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1498_VALUE.p() }),
        );
        let feedback_offset = Self::unchecked_parameter(
            this,
            CompareWithEmbeddedFeedbackOffsetDescriptorParameterIndices::FeedbackOffset,
        );
        rt::object!(
            TypedCodeAssemblerVariable<Smi>,
            var_type_feedback = TypedCodeAssemblerVariable::<Smi>::construct::<
                { PHI_MACHINE_REPRESENTATION_OF_SMI as u8 },
            >(&raw mut (*this).base.base_code_assembler)
        );
        rt::object!(
            TypedCodeAssemblerVariable<Object>,
            var_exception = TypedCodeAssemblerVariable::<Object>::construct::<
                { PHI_MACHINE_REPRESENTATION_OF_OBJECT as u8 },
            >(&raw mut (*this).base.base_code_assembler)
        );
        rt::object!(
            if_exception = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::Deferred
            )
        );
        let result: TNode<Boolean> = {
            rt::object!(
                handler = ScopedExceptionHandler::construct_code_assembler_label(
                    &raw mut (*this).base.base_code_assembler,
                    if_exception,
                    var_exception
                )
            );
            {
                rt::temp!(t, function_2<TNode<Context>>);
                function_2::<TNode<Context>>::construct::<GenerateGreaterThanOrEqualGenericBaselineImplClosure>(
                    t.p(),
                    GenerateGreaterThanOrEqualGenericBaselineImplClosure { this_: this },
                );
                CodeStubAssembler::relational_comparison_fn(
                    this as *mut CodeStubAssembler,
                    Operation::GreaterThanOrEqual,
                    lhs,
                    rhs,
                    t.live(),
                    var_type_feedback,
                )
            }
        };
        let mut bytecode_array = CodeStubAssembler::load_bytecode_array_from_baseline(this as *mut CodeStubAssembler);
        CodeStubAssembler::update_embedded_feedback::<EmbeddedFeedbackTraitsCompareOperationFeedback, 5>(
            this as *mut CodeStubAssembler,
            TypedCodeAssemblerVariable::<Smi>::value(var_type_feedback),
            bytecode_array,
            feedback_offset,
        );
        CodeAssembler::return_(&raw mut (*this).base.base_code_assembler, TNode::<Object>::from_t_node_boolean(result));
        CodeStubAssembler::bind(this as *mut CodeStubAssembler, if_exception);
        bytecode_array = CodeStubAssembler::load_bytecode_array_from_baseline(this as *mut CodeStubAssembler);
        CodeStubAssembler::update_embedded_feedback::<EmbeddedFeedbackTraitsCompareOperationFeedback, 5>(
            this as *mut CodeStubAssembler,
            TypedCodeAssemblerVariable::<Smi>::value(var_type_feedback),
            bytecode_array,
            feedback_offset,
        );
        CodeAssembler::call_runtime_object_function_id_2::<Object>(
            &raw mut (*this).base.base_code_assembler,
            FunctionId::ReThrow,
            TNode::<Object>::from_t_node_context(CodeStubAssembler::load_context_from_baseline(
                this as *mut CodeStubAssembler,
            )),
            TypedCodeAssemblerVariable::<Object>::value(var_exception),
        );
        CodeAssembler::unreachable(&raw mut (*this).base.base_code_assembler);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { CodeStubAssembler::destroy(this as *mut CodeStubAssembler); }
}

impl Call<TNode<Context>, 0> for GenerateGreaterThanOrEqualGenericBaselineImplClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self) -> TNode<Context> {
        GenerateGreaterThanOrEqualGenericBaselineImplClosure::call(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GenerateGreaterThanOrEqualGenericBaselineImplClosure {
    pub this_: *mut GreaterThanOrEqualGenericBaselineAssembler,
}

impl GenerateGreaterThanOrEqualGenericBaselineImplClosure {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode<Context> {
        CodeStubAssembler::load_context_from_baseline((*this).this_ as *mut CodeStubAssembler)
    }
}

impl GreaterThanOrEqualGenericBaselineAssembler {
    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::construct(this as *mut CodeStubAssembler, state);
    }

    #[inline]
    pub unsafe fn parameter(
        this: *mut Self,
        index: CompareWithEmbeddedFeedbackOffsetDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Object> {
        CodeAssembler::parameter_object(&raw mut (*this).base.base_code_assembler, index as i32, loc)
    }

    #[inline]
    pub unsafe fn unchecked_parameter(
        this: *mut Self,
        index: CompareWithEmbeddedFeedbackOffsetDescriptorParameterIndices,
    ) -> TNode<IntPtrT> {
        CodeAssembler::unchecked_parameter::<IntPtrT>(&raw mut (*this).base.base_code_assembler, index as i32)
    }
}

impl rt::Destroy for GreaterThanOrEqualGenericBaselineAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut GreaterThanOrEqualGenericBaselineAssembler) {
        GreaterThanOrEqualGenericBaselineAssembler::destroy(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AddLhsIsStringConstantInternalizeWithVectorAssembler {
    pub base: CodeStubAssembler,
}

impl AddLhsIsStringConstantInternalizeWithVectorAssembler {
    pub unsafe fn generate_add_lhs_is_string_constant_internalize_with_vector_impl(this: *mut Self) {
        let left = Self::parameter::<String>(
            this,
            AddStringConstantInternalizeWithVectorDescriptorParameterIndices::Left,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_888_VALUE.p() }),
        );
        let right = Self::parameter::<Object>(
            this,
            AddStringConstantInternalizeWithVectorDescriptorParameterIndices::Right,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1847_VALUE.p() }),
        );
        let slot = Self::parameter::<Smi>(
            this,
            AddStringConstantInternalizeWithVectorDescriptorParameterIndices::Slot,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_268_VALUE.p() }),
        );
        let mut vector = Self::parameter::<HeapObject>(
            this,
            AddStringConstantInternalizeWithVectorDescriptorParameterIndices::Vector,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1409_VALUE.p() }),
        );
        let mut context = Self::parameter::<Context>(
            this,
            AddStringConstantInternalizeWithVectorDescriptorParameterIndices::Context,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1184_VALUE.p() }),
        );
        rt::object!(
            binop_asm = BinaryOpAssembler::construct(CodeAssembler::state(&raw mut (*this).base.base_code_assembler))
        );
        let result: TNode<Object> = {
            rt::temp!(t, function_2<TNode<Context>>);
            rt::temp!(t_2, function_2<TNode<HeapObject>>);
            function_2::<TNode<Context>>::construct::<AddLhsIsStringConstantInternalizeWithVectorAssemblerGenerateAddLhsIsStringConstantInternalizeWithVectorImplClosure>(t.p(), AddLhsIsStringConstantInternalizeWithVectorAssemblerGenerateAddLhsIsStringConstantInternalizeWithVectorImplClosure { context: &raw mut context });
            BinaryOpAssembler::generate_add_lhs_is_string_constant_internalize_with_feedback(
                binop_asm,
                t.live(),
                TNode::<Object>::from_t_node_string(left),
                right,
                CodeAssembler::unsigned_word_t(
                    &raw mut (*this).base.base_code_assembler,
                    TNode::<WordT>::from_t_node_int_ptr_t(CodeStubAssembler::smi_untag(
                        this as *mut CodeStubAssembler,
                        slot,
                    )),
                ),
                {
                    function_2::<TNode<HeapObject>>::construct::<AddLhsIsStringConstantInternalizeWithVectorAssemblerGenerateAddLhsIsStringConstantInternalizeWithVectorImplClosure_2>(t_2.p(), AddLhsIsStringConstantInternalizeWithVectorAssemblerGenerateAddLhsIsStringConstantInternalizeWithVectorImplClosure_2 { vector: &raw mut vector });
                    t_2.live()
                },
                UpdateFeedbackMode::GuaranteedFeedback,
                false,
            )
        };
        CodeAssembler::return_(&raw mut (*this).base.base_code_assembler, result);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { CodeStubAssembler::destroy(this as *mut CodeStubAssembler); }
}

impl Generate {
    pub unsafe fn AddLhsIsStringConstantInternalizeWithVector(state: *mut CodeAssemblerState) {
        rt::object!(assembler = AddLhsIsStringConstantInternalizeWithVectorAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"AddLhsIsStringConstantInternalizeWithVector".as_ptr(),
            c"../../src/builtins/builtins-number-gen.cc".as_ptr(),
            257,
        );
        CodeStubAssembler::emit_builtin_prolog(
            assembler as *mut CodeStubAssembler,
            builtin::AddLhsIsStringConstantInternalizeWithVector,
        );
        AddLhsIsStringConstantInternalizeWithVectorAssembler::generate_add_lhs_is_string_constant_internalize_with_vector_impl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AddLhsIsStringConstantInternalizeWithVectorAssemblerGenerateAddLhsIsStringConstantInternalizeWithVectorImplClosure
{
    pub context: *mut TNode<Context>,
}

impl
    AddLhsIsStringConstantInternalizeWithVectorAssemblerGenerateAddLhsIsStringConstantInternalizeWithVectorImplClosure
{
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode<Context> { *(*this).context }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AddLhsIsStringConstantInternalizeWithVectorAssemblerGenerateAddLhsIsStringConstantInternalizeWithVectorImplClosure_2
{
    pub vector: *mut TNode<HeapObject>,
}

impl
    AddLhsIsStringConstantInternalizeWithVectorAssemblerGenerateAddLhsIsStringConstantInternalizeWithVectorImplClosure_2
{
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode<HeapObject> { *(*this).vector }
}

impl AddLhsIsStringConstantInternalizeWithVectorAssembler {
    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::construct(this as *mut CodeStubAssembler, state);
    }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        this: *mut Self,
        index: AddStringConstantInternalizeWithVectorDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<T>
    where
        CodeAssembler: Parameter<T>,
    {
        <CodeAssembler as Parameter<T>>::parameter(&raw mut (*this).base.base_code_assembler, index as i32, loc)
    }
}

impl rt::Destroy for AddLhsIsStringConstantInternalizeWithVectorAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut AddLhsIsStringConstantInternalizeWithVectorAssembler) {
        AddLhsIsStringConstantInternalizeWithVectorAssembler::destroy(this)
    }
}

impl Call<TNode<Context>, 0> for AddLhsIsStringConstantInternalizeWithVectorAssemblerGenerateAddLhsIsStringConstantInternalizeWithVectorImplClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self) -> TNode<Context> { AddLhsIsStringConstantInternalizeWithVectorAssemblerGenerateAddLhsIsStringConstantInternalizeWithVectorImplClosure::call(this) }
}

impl Call<TNode<HeapObject>, 0> for AddLhsIsStringConstantInternalizeWithVectorAssemblerGenerateAddLhsIsStringConstantInternalizeWithVectorImplClosure_2 {
    #[inline(always)]
    unsafe fn call(this: *const Self) -> TNode<HeapObject> { AddLhsIsStringConstantInternalizeWithVectorAssemblerGenerateAddLhsIsStringConstantInternalizeWithVectorImplClosure_2::call(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AddLhsIsStringConstantInternalizeTrampolineAssembler {
    pub base: CodeStubAssembler,
}

impl AddLhsIsStringConstantInternalizeTrampolineAssembler {
    pub unsafe fn generate_add_lhs_is_string_constant_internalize_trampoline_impl(this: *mut Self) {
        let left = Self::parameter::<String>(
            this,
            AddStringConstantInternalizeTrampolineDescriptorParameterIndices::Left,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1667_VALUE.p() }),
        );
        let right = Self::parameter::<Object>(
            this,
            AddStringConstantInternalizeTrampolineDescriptorParameterIndices::Right,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1964_VALUE.p() }),
        );
        let slot = Self::parameter::<Smi>(
            this,
            AddStringConstantInternalizeTrampolineDescriptorParameterIndices::Slot,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1309_VALUE.p() }),
        );
        let mut context = Self::parameter::<Context>(
            this,
            AddStringConstantInternalizeTrampolineDescriptorParameterIndices::Context,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_228_VALUE.p() }),
        );
        rt::object!(
            binop_asm = BinaryOpAssembler::construct(CodeAssembler::state(&raw mut (*this).base.base_code_assembler))
        );
        let result: TNode<Object> = {
            rt::temp!(t, function_2<TNode<Context>>);
            rt::temp!(t_2, function_2<TNode<HeapObject>>);
            function_2::<TNode<Context>>::construct::<AddLhsIsStringConstantInternalizeTrampolineAssemblerGenerateAddLhsIsStringConstantInternalizeTrampolineImplClosure>(t.p(), AddLhsIsStringConstantInternalizeTrampolineAssemblerGenerateAddLhsIsStringConstantInternalizeTrampolineImplClosure { context: &raw mut context });
            BinaryOpAssembler::generate_add_lhs_is_string_constant_internalize_with_feedback(
                binop_asm,
                t.live(),
                TNode::<Object>::from_t_node_string(left),
                right,
                CodeAssembler::unsigned_word_t(
                    &raw mut (*this).base.base_code_assembler,
                    TNode::<WordT>::from_t_node_int_ptr_t(CodeStubAssembler::smi_untag(
                        this as *mut CodeStubAssembler,
                        slot,
                    )),
                ),
                {
                    function_2::<TNode<HeapObject>>::construct::<AddLhsIsStringConstantInternalizeTrampolineAssemblerGenerateAddLhsIsStringConstantInternalizeTrampolineImplClosure_2>(t_2.p(), AddLhsIsStringConstantInternalizeTrampolineAssemblerGenerateAddLhsIsStringConstantInternalizeTrampolineImplClosure_2 { this_: this });
                    t_2.live()
                },
                UpdateFeedbackMode::GuaranteedFeedback,
                false,
            )
        };
        CodeAssembler::return_(&raw mut (*this).base.base_code_assembler, result);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { CodeStubAssembler::destroy(this as *mut CodeStubAssembler); }
}

impl Generate {
    pub unsafe fn AddLhsIsStringConstantInternalizeTrampoline(state: *mut CodeAssemblerState) {
        rt::object!(assembler = AddLhsIsStringConstantInternalizeTrampolineAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"AddLhsIsStringConstantInternalizeTrampoline".as_ptr(),
            c"../../src/builtins/builtins-number-gen.cc".as_ptr(),
            272,
        );
        CodeStubAssembler::emit_builtin_prolog(
            assembler as *mut CodeStubAssembler,
            builtin::AddLhsIsStringConstantInternalizeTrampoline,
        );
        AddLhsIsStringConstantInternalizeTrampolineAssembler::generate_add_lhs_is_string_constant_internalize_trampoline_impl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AddLhsIsStringConstantInternalizeTrampolineAssemblerGenerateAddLhsIsStringConstantInternalizeTrampolineImplClosure
{
    pub context: *mut TNode<Context>,
}

impl
    AddLhsIsStringConstantInternalizeTrampolineAssemblerGenerateAddLhsIsStringConstantInternalizeTrampolineImplClosure
{
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode<Context> { *(*this).context }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AddLhsIsStringConstantInternalizeTrampolineAssemblerGenerateAddLhsIsStringConstantInternalizeTrampolineImplClosure_2
{
    pub this_: *mut AddLhsIsStringConstantInternalizeTrampolineAssembler,
}

impl
    AddLhsIsStringConstantInternalizeTrampolineAssemblerGenerateAddLhsIsStringConstantInternalizeTrampolineImplClosure_2
{
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode<FeedbackVector> {
        CodeStubAssembler::load_feedback_vector_for_stub((*this).this_ as *mut CodeStubAssembler)
    }
}

impl AddLhsIsStringConstantInternalizeTrampolineAssembler {
    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::construct(this as *mut CodeStubAssembler, state);
    }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        this: *mut Self,
        index: AddStringConstantInternalizeTrampolineDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<T>
    where
        CodeAssembler: Parameter<T>,
    {
        <CodeAssembler as Parameter<T>>::parameter(&raw mut (*this).base.base_code_assembler, index as i32, loc)
    }
}

impl rt::Destroy for AddLhsIsStringConstantInternalizeTrampolineAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut AddLhsIsStringConstantInternalizeTrampolineAssembler) {
        AddLhsIsStringConstantInternalizeTrampolineAssembler::destroy(this)
    }
}

impl Call<TNode<Context>, 0> for AddLhsIsStringConstantInternalizeTrampolineAssemblerGenerateAddLhsIsStringConstantInternalizeTrampolineImplClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self) -> TNode<Context> { AddLhsIsStringConstantInternalizeTrampolineAssemblerGenerateAddLhsIsStringConstantInternalizeTrampolineImplClosure::call(this) }
}

impl Call<TNode<FeedbackVector>, 0> for AddLhsIsStringConstantInternalizeTrampolineAssemblerGenerateAddLhsIsStringConstantInternalizeTrampolineImplClosure_2 {
    #[inline(always)]
    unsafe fn call(this: *const Self) -> TNode<FeedbackVector> { AddLhsIsStringConstantInternalizeTrampolineAssemblerGenerateAddLhsIsStringConstantInternalizeTrampolineImplClosure_2::call(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AddRhsIsStringConstantInternalizeWithVectorAssembler {
    pub base: CodeStubAssembler,
}

impl AddRhsIsStringConstantInternalizeWithVectorAssembler {
    pub unsafe fn generate_add_rhs_is_string_constant_internalize_with_vector_impl(this: *mut Self) {
        let left = Self::parameter::<Object>(
            this,
            AddStringConstantInternalizeWithVectorDescriptorParameterIndices::Left,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_869_VALUE.p() }),
        );
        let right = Self::parameter::<String>(
            this,
            AddStringConstantInternalizeWithVectorDescriptorParameterIndices::Right,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1888_VALUE.p() }),
        );
        let slot = Self::parameter::<Smi>(
            this,
            AddStringConstantInternalizeWithVectorDescriptorParameterIndices::Slot,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_849_VALUE.p() }),
        );
        let mut vector = Self::parameter::<HeapObject>(
            this,
            AddStringConstantInternalizeWithVectorDescriptorParameterIndices::Vector,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_148_VALUE.p() }),
        );
        let mut context = Self::parameter::<Context>(
            this,
            AddStringConstantInternalizeWithVectorDescriptorParameterIndices::Context,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_222_VALUE.p() }),
        );
        rt::object!(
            binop_asm = BinaryOpAssembler::construct(CodeAssembler::state(&raw mut (*this).base.base_code_assembler))
        );
        let result: TNode<Object> = {
            rt::temp!(t, function_2<TNode<Context>>);
            rt::temp!(t_2, function_2<TNode<HeapObject>>);
            function_2::<TNode<Context>>::construct::<AddRhsIsStringConstantInternalizeWithVectorAssemblerGenerateAddRhsIsStringConstantInternalizeWithVectorImplClosure>(t.p(), AddRhsIsStringConstantInternalizeWithVectorAssemblerGenerateAddRhsIsStringConstantInternalizeWithVectorImplClosure { context: &raw mut context });
            BinaryOpAssembler::generate_add_rhs_is_string_constant_internalize_with_feedback(
                binop_asm,
                t.live(),
                left,
                TNode::<Object>::from_t_node_string(right),
                CodeAssembler::unsigned_word_t(
                    &raw mut (*this).base.base_code_assembler,
                    TNode::<WordT>::from_t_node_int_ptr_t(CodeStubAssembler::smi_untag(
                        this as *mut CodeStubAssembler,
                        slot,
                    )),
                ),
                {
                    function_2::<TNode<HeapObject>>::construct::<AddRhsIsStringConstantInternalizeWithVectorAssemblerGenerateAddRhsIsStringConstantInternalizeWithVectorImplClosure_2>(t_2.p(), AddRhsIsStringConstantInternalizeWithVectorAssemblerGenerateAddRhsIsStringConstantInternalizeWithVectorImplClosure_2 { vector: &raw mut vector });
                    t_2.live()
                },
                UpdateFeedbackMode::GuaranteedFeedback,
                false,
            )
        };
        CodeAssembler::return_(&raw mut (*this).base.base_code_assembler, result);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { CodeStubAssembler::destroy(this as *mut CodeStubAssembler); }
}

impl Generate {
    pub unsafe fn AddRhsIsStringConstantInternalizeWithVector(state: *mut CodeAssemblerState) {
        rt::object!(assembler = AddRhsIsStringConstantInternalizeWithVectorAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"AddRhsIsStringConstantInternalizeWithVector".as_ptr(),
            c"../../src/builtins/builtins-number-gen.cc".as_ptr(),
            286,
        );
        CodeStubAssembler::emit_builtin_prolog(
            assembler as *mut CodeStubAssembler,
            builtin::AddRhsIsStringConstantInternalizeWithVector,
        );
        AddRhsIsStringConstantInternalizeWithVectorAssembler::generate_add_rhs_is_string_constant_internalize_with_vector_impl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AddRhsIsStringConstantInternalizeWithVectorAssemblerGenerateAddRhsIsStringConstantInternalizeWithVectorImplClosure
{
    pub context: *mut TNode<Context>,
}

impl
    AddRhsIsStringConstantInternalizeWithVectorAssemblerGenerateAddRhsIsStringConstantInternalizeWithVectorImplClosure
{
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode<Context> { *(*this).context }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AddRhsIsStringConstantInternalizeWithVectorAssemblerGenerateAddRhsIsStringConstantInternalizeWithVectorImplClosure_2
{
    pub vector: *mut TNode<HeapObject>,
}

impl
    AddRhsIsStringConstantInternalizeWithVectorAssemblerGenerateAddRhsIsStringConstantInternalizeWithVectorImplClosure_2
{
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode<HeapObject> { *(*this).vector }
}

impl AddRhsIsStringConstantInternalizeWithVectorAssembler {
    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::construct(this as *mut CodeStubAssembler, state);
    }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        this: *mut Self,
        index: AddStringConstantInternalizeWithVectorDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<T>
    where
        CodeAssembler: Parameter<T>,
    {
        <CodeAssembler as Parameter<T>>::parameter(&raw mut (*this).base.base_code_assembler, index as i32, loc)
    }
}

impl rt::Destroy for AddRhsIsStringConstantInternalizeWithVectorAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut AddRhsIsStringConstantInternalizeWithVectorAssembler) {
        AddRhsIsStringConstantInternalizeWithVectorAssembler::destroy(this)
    }
}

impl Call<TNode<Context>, 0> for AddRhsIsStringConstantInternalizeWithVectorAssemblerGenerateAddRhsIsStringConstantInternalizeWithVectorImplClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self) -> TNode<Context> { AddRhsIsStringConstantInternalizeWithVectorAssemblerGenerateAddRhsIsStringConstantInternalizeWithVectorImplClosure::call(this) }
}

impl Call<TNode<HeapObject>, 0> for AddRhsIsStringConstantInternalizeWithVectorAssemblerGenerateAddRhsIsStringConstantInternalizeWithVectorImplClosure_2 {
    #[inline(always)]
    unsafe fn call(this: *const Self) -> TNode<HeapObject> { AddRhsIsStringConstantInternalizeWithVectorAssemblerGenerateAddRhsIsStringConstantInternalizeWithVectorImplClosure_2::call(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AddRhsIsStringConstantInternalizeTrampolineAssembler {
    pub base: CodeStubAssembler,
}

impl AddRhsIsStringConstantInternalizeTrampolineAssembler {
    pub unsafe fn generate_add_rhs_is_string_constant_internalize_trampoline_impl(this: *mut Self) {
        let left = Self::parameter::<Object>(
            this,
            AddStringConstantInternalizeTrampolineDescriptorParameterIndices::Left,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1954_VALUE.p() }),
        );
        let right = Self::parameter::<String>(
            this,
            AddStringConstantInternalizeTrampolineDescriptorParameterIndices::Right,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1069_VALUE.p() }),
        );
        let slot = Self::parameter::<Smi>(
            this,
            AddStringConstantInternalizeTrampolineDescriptorParameterIndices::Slot,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1395_VALUE.p() }),
        );
        let mut context = Self::parameter::<Context>(
            this,
            AddStringConstantInternalizeTrampolineDescriptorParameterIndices::Context,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1123_VALUE.p() }),
        );
        rt::object!(
            binop_asm = BinaryOpAssembler::construct(CodeAssembler::state(&raw mut (*this).base.base_code_assembler))
        );
        let result: TNode<Object> = {
            rt::temp!(t, function_2<TNode<Context>>);
            rt::temp!(t_2, function_2<TNode<HeapObject>>);
            function_2::<TNode<Context>>::construct::<AddRhsIsStringConstantInternalizeTrampolineAssemblerGenerateAddRhsIsStringConstantInternalizeTrampolineImplClosure>(t.p(), AddRhsIsStringConstantInternalizeTrampolineAssemblerGenerateAddRhsIsStringConstantInternalizeTrampolineImplClosure { context: &raw mut context });
            BinaryOpAssembler::generate_add_rhs_is_string_constant_internalize_with_feedback(
                binop_asm,
                t.live(),
                left,
                TNode::<Object>::from_t_node_string(right),
                CodeAssembler::unsigned_word_t(
                    &raw mut (*this).base.base_code_assembler,
                    TNode::<WordT>::from_t_node_int_ptr_t(CodeStubAssembler::smi_untag(
                        this as *mut CodeStubAssembler,
                        slot,
                    )),
                ),
                {
                    function_2::<TNode<HeapObject>>::construct::<AddRhsIsStringConstantInternalizeTrampolineAssemblerGenerateAddRhsIsStringConstantInternalizeTrampolineImplClosure_2>(t_2.p(), AddRhsIsStringConstantInternalizeTrampolineAssemblerGenerateAddRhsIsStringConstantInternalizeTrampolineImplClosure_2 { this_: this });
                    t_2.live()
                },
                UpdateFeedbackMode::GuaranteedFeedback,
                false,
            )
        };
        CodeAssembler::return_(&raw mut (*this).base.base_code_assembler, result);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { CodeStubAssembler::destroy(this as *mut CodeStubAssembler); }
}

impl Generate {
    pub unsafe fn AddRhsIsStringConstantInternalizeTrampoline(state: *mut CodeAssemblerState) {
        rt::object!(assembler = AddRhsIsStringConstantInternalizeTrampolineAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"AddRhsIsStringConstantInternalizeTrampoline".as_ptr(),
            c"../../src/builtins/builtins-number-gen.cc".as_ptr(),
            301,
        );
        CodeStubAssembler::emit_builtin_prolog(
            assembler as *mut CodeStubAssembler,
            builtin::AddRhsIsStringConstantInternalizeTrampoline,
        );
        AddRhsIsStringConstantInternalizeTrampolineAssembler::generate_add_rhs_is_string_constant_internalize_trampoline_impl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AddRhsIsStringConstantInternalizeTrampolineAssemblerGenerateAddRhsIsStringConstantInternalizeTrampolineImplClosure
{
    pub context: *mut TNode<Context>,
}

impl
    AddRhsIsStringConstantInternalizeTrampolineAssemblerGenerateAddRhsIsStringConstantInternalizeTrampolineImplClosure
{
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode<Context> { *(*this).context }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AddRhsIsStringConstantInternalizeTrampolineAssemblerGenerateAddRhsIsStringConstantInternalizeTrampolineImplClosure_2
{
    pub this_: *mut AddRhsIsStringConstantInternalizeTrampolineAssembler,
}

impl
    AddRhsIsStringConstantInternalizeTrampolineAssemblerGenerateAddRhsIsStringConstantInternalizeTrampolineImplClosure_2
{
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode<FeedbackVector> {
        CodeStubAssembler::load_feedback_vector_for_stub((*this).this_ as *mut CodeStubAssembler)
    }
}

impl AddRhsIsStringConstantInternalizeTrampolineAssembler {
    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::construct(this as *mut CodeStubAssembler, state);
    }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        this: *mut Self,
        index: AddStringConstantInternalizeTrampolineDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<T>
    where
        CodeAssembler: Parameter<T>,
    {
        <CodeAssembler as Parameter<T>>::parameter(&raw mut (*this).base.base_code_assembler, index as i32, loc)
    }
}

impl rt::Destroy for AddRhsIsStringConstantInternalizeTrampolineAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut AddRhsIsStringConstantInternalizeTrampolineAssembler) {
        AddRhsIsStringConstantInternalizeTrampolineAssembler::destroy(this)
    }
}

impl Call<TNode<Context>, 0> for AddRhsIsStringConstantInternalizeTrampolineAssemblerGenerateAddRhsIsStringConstantInternalizeTrampolineImplClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self) -> TNode<Context> { AddRhsIsStringConstantInternalizeTrampolineAssemblerGenerateAddRhsIsStringConstantInternalizeTrampolineImplClosure::call(this) }
}

impl Call<TNode<FeedbackVector>, 0> for AddRhsIsStringConstantInternalizeTrampolineAssemblerGenerateAddRhsIsStringConstantInternalizeTrampolineImplClosure_2 {
    #[inline(always)]
    unsafe fn call(this: *const Self) -> TNode<FeedbackVector> { AddRhsIsStringConstantInternalizeTrampolineAssemblerGenerateAddRhsIsStringConstantInternalizeTrampolineImplClosure_2::call(this) }
}

impl Generate {
    pub unsafe fn Equal_WithEmbeddedFeedback(state: *mut CodeAssemblerState) {
        rt::object!(assembler = EqualWithEmbeddedFeedbackAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"Equal_WithEmbeddedFeedback".as_ptr(),
            c"../../src/builtins/builtins-number-gen.cc".as_ptr(),
            315,
        );
        CodeStubAssembler::emit_builtin_prolog(
            assembler as *mut CodeStubAssembler,
            builtin::Equal_WithEmbeddedFeedback,
        );
        EqualWithEmbeddedFeedbackAssembler::generate_equal_with_embedded_feedback_impl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EqualWithEmbeddedFeedbackAssembler {
    pub base: CodeStubAssembler,
}

impl EqualWithEmbeddedFeedbackAssembler {
    pub unsafe fn generate_equal_with_embedded_feedback_impl(this: *mut Self) {
        let lhs = Self::parameter::<Object>(
            this,
            CompareWithEmbeddedFeedbackDescriptorParameterIndices::Left,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_469_VALUE.p() }),
        );
        let rhs = Self::parameter::<Object>(
            this,
            CompareWithEmbeddedFeedbackDescriptorParameterIndices::Right,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1132_VALUE.p() }),
        );
        let mut context = Self::parameter::<Context>(
            this,
            CompareWithEmbeddedFeedbackDescriptorParameterIndices::Context,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_812_VALUE.p() }),
        );
        let bytecode_array = Self::parameter::<BytecodeArray>(
            this,
            CompareWithEmbeddedFeedbackDescriptorParameterIndices::BytecodeArray,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1171_VALUE.p() }),
        );
        let feedback_offset =
            Self::unchecked_parameter(this, CompareWithEmbeddedFeedbackDescriptorParameterIndices::FeedbackOffset);
        rt::object!(
            TypedCodeAssemblerVariable<Smi>,
            var_type_feedback = TypedCodeAssemblerVariable::<Smi>::construct::<
                { PHI_MACHINE_REPRESENTATION_OF_SMI as u8 },
            >(&raw mut (*this).base.base_code_assembler)
        );
        rt::object!(
            TypedCodeAssemblerVariable<Object>,
            var_exception = TypedCodeAssemblerVariable::<Object>::construct::<
                { PHI_MACHINE_REPRESENTATION_OF_OBJECT as u8 },
            >(&raw mut (*this).base.base_code_assembler)
        );
        rt::object!(
            if_exception = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::Deferred
            )
        );
        let result: TNode<Boolean> = {
            rt::object!(
                handler = ScopedExceptionHandler::construct_code_assembler_label(
                    &raw mut (*this).base.base_code_assembler,
                    if_exception,
                    var_exception
                )
            );
            {
                rt::temp!(t, function_2<TNode<Context>>);
                function_2::<TNode<Context>>::construct::<GenerateEqualWithEmbeddedFeedbackImplClosure>(
                    t.p(),
                    GenerateEqualWithEmbeddedFeedbackImplClosure { context: &raw mut context },
                );
                CodeStubAssembler::equal_fn(this as *mut CodeStubAssembler, lhs, rhs, t.live(), var_type_feedback)
            }
        };
        CodeStubAssembler::update_embedded_feedback::<EmbeddedFeedbackTraitsCompareOperationFeedback, 5>(
            this as *mut CodeStubAssembler,
            TypedCodeAssemblerVariable::<Smi>::value(var_type_feedback),
            bytecode_array,
            feedback_offset,
        );
        CodeAssembler::return_(&raw mut (*this).base.base_code_assembler, TNode::<Object>::from_t_node_boolean(result));
        bind!(this, if_exception);
        CodeStubAssembler::update_embedded_feedback::<EmbeddedFeedbackTraitsCompareOperationFeedback, 5>(
            this as *mut CodeStubAssembler,
            TypedCodeAssemblerVariable::<Smi>::value(var_type_feedback),
            bytecode_array,
            feedback_offset,
        );
        CodeAssembler::call_runtime_object_function_id_2::<Object>(
            &raw mut (*this).base.base_code_assembler,
            FunctionId::ReThrow,
            TNode::<Object>::from_t_node_context(CodeStubAssembler::load_context_from_baseline(
                this as *mut CodeStubAssembler,
            )),
            TypedCodeAssemblerVariable::<Object>::value(var_exception),
        );
        CodeAssembler::unreachable(&raw mut (*this).base.base_code_assembler);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { CodeStubAssembler::destroy(this as *mut CodeStubAssembler); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GenerateEqualWithEmbeddedFeedbackImplClosure {
    pub context: *mut TNode<Context>,
}

impl GenerateEqualWithEmbeddedFeedbackImplClosure {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode<Context> { *(*this).context }
}

impl EqualWithEmbeddedFeedbackAssembler {
    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::construct(this as *mut CodeStubAssembler, state);
    }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        this: *mut Self,
        index: CompareWithEmbeddedFeedbackDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<T>
    where
        CodeAssembler: Parameter<T>,
    {
        <CodeAssembler as Parameter<T>>::parameter(&raw mut (*this).base.base_code_assembler, index as i32, loc)
    }

    #[inline]
    pub unsafe fn unchecked_parameter(
        this: *mut Self,
        index: CompareWithEmbeddedFeedbackDescriptorParameterIndices,
    ) -> TNode<IntPtrT> {
        CodeAssembler::unchecked_parameter::<IntPtrT>(&raw mut (*this).base.base_code_assembler, index as i32)
    }
}

impl rt::Destroy for EqualWithEmbeddedFeedbackAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut EqualWithEmbeddedFeedbackAssembler) {
        EqualWithEmbeddedFeedbackAssembler::destroy(this)
    }
}

impl Call<TNode<Context>, 0> for GenerateEqualWithEmbeddedFeedbackImplClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self) -> TNode<Context> { GenerateEqualWithEmbeddedFeedbackImplClosure::call(this) }
}

impl Generate {
    pub unsafe fn StrictEqual_WithEmbeddedFeedback(state: *mut CodeAssemblerState) {
        rt::object!(assembler = StrictEqualWithEmbeddedFeedbackAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"StrictEqual_WithEmbeddedFeedback".as_ptr(),
            c"../../src/builtins/builtins-number-gen.cc".as_ptr(),
            343,
        );
        CodeStubAssembler::emit_builtin_prolog(
            assembler as *mut CodeStubAssembler,
            builtin::StrictEqual_WithEmbeddedFeedback,
        );
        StrictEqualWithEmbeddedFeedbackAssembler::generate_strict_equal_with_embedded_feedback_impl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StrictEqualWithEmbeddedFeedbackAssembler {
    pub base: CodeStubAssembler,
}

impl StrictEqualWithEmbeddedFeedbackAssembler {
    pub unsafe fn generate_strict_equal_with_embedded_feedback_impl(this: *mut Self) {
        let lhs = Self::parameter::<Object>(
            this,
            CompareWithEmbeddedFeedbackDescriptorParameterIndices::Left,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_924_VALUE.p() }),
        );
        let rhs = Self::parameter::<Object>(
            this,
            CompareWithEmbeddedFeedbackDescriptorParameterIndices::Right,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1929_VALUE.p() }),
        );
        let bytecode_array = Self::parameter::<BytecodeArray>(
            this,
            CompareWithEmbeddedFeedbackDescriptorParameterIndices::BytecodeArray,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_844_VALUE.p() }),
        );
        let feedback_offset =
            Self::unchecked_parameter(this, CompareWithEmbeddedFeedbackDescriptorParameterIndices::FeedbackOffset);
        rt::object!(
            TypedCodeAssemblerVariable<Smi>,
            var_type_feedback = TypedCodeAssemblerVariable::<Smi>::construct::<
                { PHI_MACHINE_REPRESENTATION_OF_SMI as u8 },
            >(&raw mut (*this).base.base_code_assembler)
        );
        let result = CodeStubAssembler::strict_equal(this as *mut CodeStubAssembler, lhs, rhs, var_type_feedback);
        CodeStubAssembler::update_embedded_feedback::<EmbeddedFeedbackTraitsCompareOperationFeedback, 5>(
            this as *mut CodeStubAssembler,
            TypedCodeAssemblerVariable::<Smi>::value(var_type_feedback),
            bytecode_array,
            feedback_offset,
        );
        CodeAssembler::return_(&raw mut (*this).base.base_code_assembler, TNode::<Object>::from_t_node_boolean(result));
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { CodeStubAssembler::destroy(this as *mut CodeStubAssembler); }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        this: *mut Self,
        index: CompareWithEmbeddedFeedbackDescriptorParameterIndices,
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

    #[inline]
    pub unsafe fn unchecked_parameter(
        this: *mut Self,
        index: CompareWithEmbeddedFeedbackDescriptorParameterIndices,
    ) -> TNode<IntPtrT> {
        CodeAssembler::unchecked_parameter::<IntPtrT>(&raw mut (*this).base.base_code_assembler, index as i32)
    }
}

impl rt::Destroy for StrictEqualWithEmbeddedFeedbackAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut StrictEqualWithEmbeddedFeedbackAssembler) {
        StrictEqualWithEmbeddedFeedbackAssembler::destroy(this)
    }
}

impl Generate {
    pub unsafe fn Equal_Generic_Baseline(state: *mut CodeAssemblerState) {
        rt::object!(assembler = EqualGenericBaselineAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"Equal_Generic_Baseline".as_ptr(),
            c"../../src/builtins/builtins-number-gen.cc".as_ptr(),
            358,
        );
        CodeStubAssembler::emit_builtin_prolog(assembler as *mut CodeStubAssembler, builtin::Equal_Generic_Baseline);
        EqualGenericBaselineAssembler::generate_equal_generic_baseline_impl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EqualGenericBaselineAssembler {
    pub base: CodeStubAssembler,
}

impl EqualGenericBaselineAssembler {
    pub unsafe fn generate_equal_generic_baseline_impl(this: *mut Self) {
        let lhs = Self::parameter(
            this,
            CompareWithEmbeddedFeedbackOffsetDescriptorParameterIndices::Left,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1210_VALUE.p() }),
        );
        let rhs = Self::parameter(
            this,
            CompareWithEmbeddedFeedbackOffsetDescriptorParameterIndices::Right,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1014_VALUE.p() }),
        );
        let feedback_offset = Self::unchecked_parameter(
            this,
            CompareWithEmbeddedFeedbackOffsetDescriptorParameterIndices::FeedbackOffset,
        );
        rt::object!(
            TypedCodeAssemblerVariable<Smi>,
            var_type_feedback = TypedCodeAssemblerVariable::<Smi>::construct::<
                { PHI_MACHINE_REPRESENTATION_OF_SMI as u8 },
            >(&raw mut (*this).base.base_code_assembler)
        );
        rt::object!(
            TypedCodeAssemblerVariable<Object>,
            var_exception = TypedCodeAssemblerVariable::<Object>::construct::<
                { PHI_MACHINE_REPRESENTATION_OF_OBJECT as u8 },
            >(&raw mut (*this).base.base_code_assembler)
        );
        rt::object!(
            if_exception = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::Deferred
            )
        );
        let result: TNode<Boolean> = {
            rt::object!(
                handler = ScopedExceptionHandler::construct_code_assembler_label(
                    &raw mut (*this).base.base_code_assembler,
                    if_exception,
                    var_exception
                )
            );
            {
                rt::temp!(t, function_2<TNode<Context>>);
                function_2::<TNode<Context>>::construct::<GenerateEqualGenericBaselineImplClosure>(
                    t.p(),
                    GenerateEqualGenericBaselineImplClosure { this_: this },
                );
                CodeStubAssembler::equal_fn(this as *mut CodeStubAssembler, lhs, rhs, t.live(), var_type_feedback)
            }
        };
        let mut bytecode_array = CodeStubAssembler::load_bytecode_array_from_baseline(this as *mut CodeStubAssembler);
        CodeStubAssembler::update_embedded_feedback::<EmbeddedFeedbackTraitsCompareOperationFeedback, 5>(
            this as *mut CodeStubAssembler,
            TypedCodeAssemblerVariable::<Smi>::value(var_type_feedback),
            bytecode_array,
            feedback_offset,
        );
        CodeAssembler::return_(&raw mut (*this).base.base_code_assembler, TNode::<Object>::from_t_node_boolean(result));
        bind!(this, if_exception);
        bytecode_array = CodeStubAssembler::load_bytecode_array_from_baseline(this as *mut CodeStubAssembler);
        CodeStubAssembler::update_embedded_feedback::<EmbeddedFeedbackTraitsCompareOperationFeedback, 5>(
            this as *mut CodeStubAssembler,
            TypedCodeAssemblerVariable::<Smi>::value(var_type_feedback),
            bytecode_array,
            feedback_offset,
        );
        CodeAssembler::call_runtime_object_function_id_2::<Object>(
            &raw mut (*this).base.base_code_assembler,
            FunctionId::ReThrow,
            TNode::<Object>::from_t_node_context(CodeStubAssembler::load_context_from_baseline(
                this as *mut CodeStubAssembler,
            )),
            TypedCodeAssemblerVariable::<Object>::value(var_exception),
        );
        CodeAssembler::unreachable(&raw mut (*this).base.base_code_assembler);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { CodeStubAssembler::destroy(this as *mut CodeStubAssembler); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GenerateEqualGenericBaselineImplClosure {
    pub this_: *mut EqualGenericBaselineAssembler,
}

impl GenerateEqualGenericBaselineImplClosure {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode<Context> {
        CodeStubAssembler::load_context_from_baseline((*this).this_ as *mut CodeStubAssembler)
    }
}

impl EqualGenericBaselineAssembler {
    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::construct(this as *mut CodeStubAssembler, state);
    }

    #[inline]
    pub unsafe fn parameter(
        this: *mut Self,
        index: CompareWithEmbeddedFeedbackOffsetDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Object> {
        CodeAssembler::parameter_object(&raw mut (*this).base.base_code_assembler, index as i32, loc)
    }

    #[inline]
    pub unsafe fn unchecked_parameter(
        this: *mut Self,
        index: CompareWithEmbeddedFeedbackOffsetDescriptorParameterIndices,
    ) -> TNode<IntPtrT> {
        CodeAssembler::unchecked_parameter::<IntPtrT>(&raw mut (*this).base.base_code_assembler, index as i32)
    }
}

impl rt::Destroy for EqualGenericBaselineAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut EqualGenericBaselineAssembler) { EqualGenericBaselineAssembler::destroy(this) }
}

impl Call<TNode<Context>, 0> for GenerateEqualGenericBaselineImplClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self) -> TNode<Context> { GenerateEqualGenericBaselineImplClosure::call(this) }
}

impl Generate {
    pub unsafe fn StrictEqual_Generic_Baseline(state: *mut CodeAssemblerState) {
        rt::object!(assembler = StrictEqualGenericBaselineAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"StrictEqual_Generic_Baseline".as_ptr(),
            c"../../src/builtins/builtins-number-gen.cc".as_ptr(),
            390,
        );
        CodeStubAssembler::emit_builtin_prolog(
            assembler as *mut CodeStubAssembler,
            builtin::StrictEqual_Generic_Baseline,
        );
        StrictEqualGenericBaselineAssembler::generate_strict_equal_generic_baseline_impl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StrictEqualGenericBaselineAssembler {
    pub base: CodeStubAssembler,
}

impl StrictEqualGenericBaselineAssembler {
    pub unsafe fn generate_strict_equal_generic_baseline_impl(this: *mut Self) {
        let lhs = Self::parameter(
            this,
            CompareWithEmbeddedFeedbackOffsetDescriptorParameterIndices::Left,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_815_VALUE.p() }),
        );
        let rhs = Self::parameter(
            this,
            CompareWithEmbeddedFeedbackOffsetDescriptorParameterIndices::Right,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_154_VALUE.p() }),
        );
        let feedback_offset = Self::unchecked_parameter(
            this,
            CompareWithEmbeddedFeedbackOffsetDescriptorParameterIndices::FeedbackOffset,
        );
        rt::object!(
            TypedCodeAssemblerVariable<Smi>,
            var_type_feedback = TypedCodeAssemblerVariable::<Smi>::construct::<
                { PHI_MACHINE_REPRESENTATION_OF_SMI as u8 },
            >(&raw mut (*this).base.base_code_assembler)
        );
        let result = CodeStubAssembler::strict_equal(this as *mut CodeStubAssembler, lhs, rhs, var_type_feedback);
        CodeStubAssembler::update_embedded_feedback::<EmbeddedFeedbackTraitsCompareOperationFeedback, 5>(
            this as *mut CodeStubAssembler,
            TypedCodeAssemblerVariable::<Smi>::value(var_type_feedback),
            CodeStubAssembler::load_bytecode_array_from_baseline(this as *mut CodeStubAssembler),
            feedback_offset,
        );
        CodeAssembler::return_(&raw mut (*this).base.base_code_assembler, TNode::<Object>::from_t_node_boolean(result));
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { CodeStubAssembler::destroy(this as *mut CodeStubAssembler); }

    #[inline]
    pub unsafe fn parameter(
        this: *mut Self,
        index: CompareWithEmbeddedFeedbackOffsetDescriptorParameterIndices,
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
        index: CompareWithEmbeddedFeedbackOffsetDescriptorParameterIndices,
    ) -> TNode<IntPtrT> {
        CodeAssembler::unchecked_parameter::<IntPtrT>(&raw mut (*this).base.base_code_assembler, index as i32)
    }
}

impl rt::Destroy for StrictEqualGenericBaselineAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut StrictEqualGenericBaselineAssembler) {
        StrictEqualGenericBaselineAssembler::destroy(this)
    }
}

impl Generate {
    pub unsafe fn IncrementAndTryPatchCode(state: *mut CodeAssemblerState) {
        rt::object!(assembler = IncrementAndTryPatchCodeAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"IncrementAndTryPatchCode".as_ptr(),
            c"../../src/builtins/builtins-number-gen.cc".as_ptr(),
            433,
        );
        CodeStubAssembler::emit_builtin_prolog(assembler as *mut CodeStubAssembler, builtin::IncrementAndTryPatchCode);
        IncrementAndTryPatchCodeAssembler::generate_increment_and_try_patch_code_impl(assembler);
    }

    pub unsafe fn Increment_None_Baseline(state: *mut CodeAssemblerState) {
        rt::object!(assembler = IncrementNoneBaselineAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"Increment_None_Baseline".as_ptr(),
            c"../../src/builtins/builtins-number-gen.cc".as_ptr(),
            433,
        );
        CodeStubAssembler::emit_builtin_prolog(assembler as *mut CodeStubAssembler, builtin::Increment_None_Baseline);
        IncrementNoneBaselineAssembler::generate_increment_none_baseline_impl(assembler);
    }

    pub unsafe fn Increment_SignedSmall_Baseline(state: *mut CodeAssemblerState) {
        rt::object!(assembler = IncrementSignedSmallBaselineAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"Increment_SignedSmall_Baseline".as_ptr(),
            c"../../src/builtins/builtins-number-gen.cc".as_ptr(),
            433,
        );
        CodeStubAssembler::emit_builtin_prolog(
            assembler as *mut CodeStubAssembler,
            builtin::Increment_SignedSmall_Baseline,
        );
        IncrementSignedSmallBaselineAssembler::generate_increment_signed_small_baseline_impl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IncrementAndTryPatchCodeAssembler {
    pub base: CodeStubAssembler,
}

impl IncrementAndTryPatchCodeAssembler {
    pub unsafe fn generate_increment_and_try_patch_code_impl(this: *mut Self) {
        let value = Self::parameter(
            this,
            UnaryOpAndTryPatchCodeDescriptorParameterIndices::Value,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_804_VALUE.p() }),
        );
        let current_feedback = Self::unchecked_parameter::<Int32T>(
            this,
            UnaryOpAndTryPatchCodeDescriptorParameterIndices::CurrentFeedback,
        );
        let feedback_offset = Self::unchecked_parameter::<UintPtrT>(
            this,
            UnaryOpAndTryPatchCodeDescriptorParameterIndices::FeedbackOffset,
        );
        CodeStubAssembler::generate_unary_op_and_try_patch_code(
            this as *mut CodeStubAssembler,
            Operation::Increment,
            value,
            current_feedback,
            feedback_offset,
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { CodeStubAssembler::destroy(this as *mut CodeStubAssembler); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IncrementNoneBaselineAssembler {
    pub base: CodeStubAssembler,
}

impl IncrementNoneBaselineAssembler {
    pub unsafe fn generate_increment_none_baseline_impl(this: *mut Self) {
        let value = Self::parameter(
            this,
            UnaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices::Value,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_293_VALUE.p() }),
        );
        let feedback_offset = Self::unchecked_parameter(
            this,
            UnaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices::FeedbackOffset,
        );
        CodeAssembler::tail_call_builtin_t_node_t_node::<Object, Int32T, UintPtrT>(
            &raw mut (*this).base.base_code_assembler,
            builtin::IncrementAndTryPatchCode,
            TNode::<Object>::from_t_node_context(CodeStubAssembler::load_context_from_baseline(
                this as *mut CodeStubAssembler,
            )),
            value,
            CodeAssembler::int32_constant(
                &raw mut (*this).base.base_code_assembler,
                BinaryOperationFeedbackTypeIndex::None as i32,
            ),
            feedback_offset,
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { CodeStubAssembler::destroy(this as *mut CodeStubAssembler); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IncrementSignedSmallBaselineAssembler {
    pub base: CodeStubAssembler,
}

impl IncrementSignedSmallBaselineAssembler {
    pub unsafe fn generate_increment_signed_small_baseline_impl(this: *mut Self) {
        let value = Self::parameter(
            this,
            UnaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices::Value,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_431_VALUE.p() }),
        );
        let feedback_offset = Self::unchecked_parameter(
            this,
            UnaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices::FeedbackOffset,
        );
        CodeStubAssembler::generate_smi_unary_op(
            this as *mut CodeStubAssembler,
            Operation::Increment,
            value,
            feedback_offset,
            builtin::IncrementAndTryPatchCode,
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { CodeStubAssembler::destroy(this as *mut CodeStubAssembler); }
}

impl IncrementAndTryPatchCodeAssembler {
    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::construct(this as *mut CodeStubAssembler, state);
    }

    #[inline]
    pub unsafe fn parameter(
        this: *mut Self,
        index: UnaryOpAndTryPatchCodeDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Object> {
        CodeAssembler::parameter_object(&raw mut (*this).base.base_code_assembler, index as i32, loc)
    }

    #[inline]
    pub unsafe fn unchecked_parameter<T: Copy>(
        this: *mut Self,
        index: UnaryOpAndTryPatchCodeDescriptorParameterIndices,
    ) -> TNode<T> {
        CodeAssembler::unchecked_parameter::<T>(&raw mut (*this).base.base_code_assembler, index as i32)
    }
}

impl IncrementNoneBaselineAssembler {
    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::construct(this as *mut CodeStubAssembler, state);
    }

    #[inline]
    pub unsafe fn parameter(
        this: *mut Self,
        index: UnaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Object> {
        CodeAssembler::parameter_object(&raw mut (*this).base.base_code_assembler, index as i32, loc)
    }

    #[inline]
    pub unsafe fn unchecked_parameter(
        this: *mut Self,
        index: UnaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices,
    ) -> TNode<UintPtrT> {
        CodeAssembler::unchecked_parameter::<UintPtrT>(&raw mut (*this).base.base_code_assembler, index as i32)
    }
}

impl IncrementSignedSmallBaselineAssembler {
    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::construct(this as *mut CodeStubAssembler, state);
    }

    #[inline]
    pub unsafe fn parameter(
        this: *mut Self,
        index: UnaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Object> {
        CodeAssembler::parameter_object(&raw mut (*this).base.base_code_assembler, index as i32, loc)
    }

    #[inline]
    pub unsafe fn unchecked_parameter(
        this: *mut Self,
        index: UnaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices,
    ) -> TNode<UintPtrT> {
        CodeAssembler::unchecked_parameter::<UintPtrT>(&raw mut (*this).base.base_code_assembler, index as i32)
    }
}

impl rt::Destroy for IncrementAndTryPatchCodeAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut IncrementAndTryPatchCodeAssembler) { IncrementAndTryPatchCodeAssembler::destroy(this) }
}

impl rt::Destroy for IncrementNoneBaselineAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut IncrementNoneBaselineAssembler) { IncrementNoneBaselineAssembler::destroy(this) }
}

impl rt::Destroy for IncrementSignedSmallBaselineAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut IncrementSignedSmallBaselineAssembler) {
        IncrementSignedSmallBaselineAssembler::destroy(this)
    }
}

impl Generate {
    pub unsafe fn DecrementAndTryPatchCode(state: *mut CodeAssemblerState) {
        rt::object!(assembler = DecrementAndTryPatchCodeAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"DecrementAndTryPatchCode".as_ptr(),
            c"../../src/builtins/builtins-number-gen.cc".as_ptr(),
            434,
        );
        CodeStubAssembler::emit_builtin_prolog(assembler as *mut CodeStubAssembler, builtin::DecrementAndTryPatchCode);
        DecrementAndTryPatchCodeAssembler::generate_decrement_and_try_patch_code_impl(assembler);
    }

    pub unsafe fn Decrement_None_Baseline(state: *mut CodeAssemblerState) {
        rt::object!(assembler = DecrementNoneBaselineAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"Decrement_None_Baseline".as_ptr(),
            c"../../src/builtins/builtins-number-gen.cc".as_ptr(),
            434,
        );
        CodeStubAssembler::emit_builtin_prolog(assembler as *mut CodeStubAssembler, builtin::Decrement_None_Baseline);
        DecrementNoneBaselineAssembler::generate_decrement_none_baseline_impl(assembler);
    }

    pub unsafe fn Decrement_SignedSmall_Baseline(state: *mut CodeAssemblerState) {
        rt::object!(assembler = DecrementSignedSmallBaselineAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"Decrement_SignedSmall_Baseline".as_ptr(),
            c"../../src/builtins/builtins-number-gen.cc".as_ptr(),
            434,
        );
        CodeStubAssembler::emit_builtin_prolog(
            assembler as *mut CodeStubAssembler,
            builtin::Decrement_SignedSmall_Baseline,
        );
        DecrementSignedSmallBaselineAssembler::generate_decrement_signed_small_baseline_impl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DecrementAndTryPatchCodeAssembler {
    pub base: CodeStubAssembler,
}

impl DecrementAndTryPatchCodeAssembler {
    pub unsafe fn generate_decrement_and_try_patch_code_impl(this: *mut Self) {
        let value = Self::parameter(
            this,
            UnaryOpAndTryPatchCodeDescriptorParameterIndices::Value,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1448_VALUE.p() }),
        );
        let current_feedback = Self::unchecked_parameter::<Int32T>(
            this,
            UnaryOpAndTryPatchCodeDescriptorParameterIndices::CurrentFeedback,
        );
        let feedback_offset = Self::unchecked_parameter::<UintPtrT>(
            this,
            UnaryOpAndTryPatchCodeDescriptorParameterIndices::FeedbackOffset,
        );
        CodeStubAssembler::generate_unary_op_and_try_patch_code(
            this as *mut CodeStubAssembler,
            Operation::Decrement,
            value,
            current_feedback,
            feedback_offset,
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { CodeStubAssembler::destroy(this as *mut CodeStubAssembler); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DecrementNoneBaselineAssembler {
    pub base: CodeStubAssembler,
}

impl DecrementNoneBaselineAssembler {
    pub unsafe fn generate_decrement_none_baseline_impl(this: *mut Self) {
        let value = Self::parameter(
            this,
            UnaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices::Value,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_152_VALUE.p() }),
        );
        let feedback_offset = Self::unchecked_parameter(
            this,
            UnaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices::FeedbackOffset,
        );
        CodeAssembler::tail_call_builtin_t_node_t_node::<Object, Int32T, UintPtrT>(
            &raw mut (*this).base.base_code_assembler,
            builtin::DecrementAndTryPatchCode,
            TNode::<Object>::from_t_node_context(CodeStubAssembler::load_context_from_baseline(
                this as *mut CodeStubAssembler,
            )),
            value,
            CodeAssembler::int32_constant(
                &raw mut (*this).base.base_code_assembler,
                BinaryOperationFeedbackTypeIndex::None as i32,
            ),
            feedback_offset,
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { CodeStubAssembler::destroy(this as *mut CodeStubAssembler); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DecrementSignedSmallBaselineAssembler {
    pub base: CodeStubAssembler,
}

impl DecrementSignedSmallBaselineAssembler {
    pub unsafe fn generate_decrement_signed_small_baseline_impl(this: *mut Self) {
        let value = Self::parameter(
            this,
            UnaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices::Value,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1054_VALUE.p() }),
        );
        let feedback_offset = Self::unchecked_parameter(
            this,
            UnaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices::FeedbackOffset,
        );
        CodeStubAssembler::generate_smi_unary_op(
            this as *mut CodeStubAssembler,
            Operation::Decrement,
            value,
            feedback_offset,
            builtin::DecrementAndTryPatchCode,
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { CodeStubAssembler::destroy(this as *mut CodeStubAssembler); }
}

impl DecrementAndTryPatchCodeAssembler {
    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::construct(this as *mut CodeStubAssembler, state);
    }

    #[inline]
    pub unsafe fn parameter(
        this: *mut Self,
        index: UnaryOpAndTryPatchCodeDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Object> {
        CodeAssembler::parameter_object(&raw mut (*this).base.base_code_assembler, index as i32, loc)
    }

    #[inline]
    pub unsafe fn unchecked_parameter<T: Copy>(
        this: *mut Self,
        index: UnaryOpAndTryPatchCodeDescriptorParameterIndices,
    ) -> TNode<T> {
        CodeAssembler::unchecked_parameter::<T>(&raw mut (*this).base.base_code_assembler, index as i32)
    }
}

impl DecrementNoneBaselineAssembler {
    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::construct(this as *mut CodeStubAssembler, state);
    }

    #[inline]
    pub unsafe fn parameter(
        this: *mut Self,
        index: UnaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Object> {
        CodeAssembler::parameter_object(&raw mut (*this).base.base_code_assembler, index as i32, loc)
    }

    #[inline]
    pub unsafe fn unchecked_parameter(
        this: *mut Self,
        index: UnaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices,
    ) -> TNode<UintPtrT> {
        CodeAssembler::unchecked_parameter::<UintPtrT>(&raw mut (*this).base.base_code_assembler, index as i32)
    }
}

impl DecrementSignedSmallBaselineAssembler {
    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::construct(this as *mut CodeStubAssembler, state);
    }

    #[inline]
    pub unsafe fn parameter(
        this: *mut Self,
        index: UnaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Object> {
        CodeAssembler::parameter_object(&raw mut (*this).base.base_code_assembler, index as i32, loc)
    }

    #[inline]
    pub unsafe fn unchecked_parameter(
        this: *mut Self,
        index: UnaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices,
    ) -> TNode<UintPtrT> {
        CodeAssembler::unchecked_parameter::<UintPtrT>(&raw mut (*this).base.base_code_assembler, index as i32)
    }
}

impl rt::Destroy for DecrementAndTryPatchCodeAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut DecrementAndTryPatchCodeAssembler) { DecrementAndTryPatchCodeAssembler::destroy(this) }
}

impl rt::Destroy for DecrementNoneBaselineAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut DecrementNoneBaselineAssembler) { DecrementNoneBaselineAssembler::destroy(this) }
}

impl rt::Destroy for DecrementSignedSmallBaselineAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut DecrementSignedSmallBaselineAssembler) {
        DecrementSignedSmallBaselineAssembler::destroy(this)
    }
}

impl Generate {
    pub unsafe fn NegateAndTryPatchCode(state: *mut CodeAssemblerState) {
        rt::object!(assembler = NegateAndTryPatchCodeAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"NegateAndTryPatchCode".as_ptr(),
            c"../../src/builtins/builtins-number-gen.cc".as_ptr(),
            435,
        );
        CodeStubAssembler::emit_builtin_prolog(assembler as *mut CodeStubAssembler, builtin::NegateAndTryPatchCode);
        NegateAndTryPatchCodeAssembler::generate_negate_and_try_patch_code_impl(assembler);
    }

    pub unsafe fn Negate_None_Baseline(state: *mut CodeAssemblerState) {
        rt::object!(assembler = NegateNoneBaselineAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"Negate_None_Baseline".as_ptr(),
            c"../../src/builtins/builtins-number-gen.cc".as_ptr(),
            435,
        );
        CodeStubAssembler::emit_builtin_prolog(assembler as *mut CodeStubAssembler, builtin::Negate_None_Baseline);
        NegateNoneBaselineAssembler::generate_negate_none_baseline_impl(assembler);
    }

    pub unsafe fn Negate_SignedSmall_Baseline(state: *mut CodeAssemblerState) {
        rt::object!(assembler = NegateSignedSmallBaselineAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"Negate_SignedSmall_Baseline".as_ptr(),
            c"../../src/builtins/builtins-number-gen.cc".as_ptr(),
            435,
        );
        CodeStubAssembler::emit_builtin_prolog(
            assembler as *mut CodeStubAssembler,
            builtin::Negate_SignedSmall_Baseline,
        );
        NegateSignedSmallBaselineAssembler::generate_negate_signed_small_baseline_impl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NegateAndTryPatchCodeAssembler {
    pub base: CodeStubAssembler,
}

impl NegateAndTryPatchCodeAssembler {
    pub unsafe fn generate_negate_and_try_patch_code_impl(this: *mut Self) {
        let value = Self::parameter(
            this,
            UnaryOpAndTryPatchCodeDescriptorParameterIndices::Value,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_626_VALUE.p() }),
        );
        let current_feedback = Self::unchecked_parameter::<Int32T>(
            this,
            UnaryOpAndTryPatchCodeDescriptorParameterIndices::CurrentFeedback,
        );
        let feedback_offset = Self::unchecked_parameter::<UintPtrT>(
            this,
            UnaryOpAndTryPatchCodeDescriptorParameterIndices::FeedbackOffset,
        );
        CodeStubAssembler::generate_unary_op_and_try_patch_code(
            this as *mut CodeStubAssembler,
            Operation::Negate,
            value,
            current_feedback,
            feedback_offset,
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { CodeStubAssembler::destroy(this as *mut CodeStubAssembler); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NegateNoneBaselineAssembler {
    pub base: CodeStubAssembler,
}

impl NegateNoneBaselineAssembler {
    pub unsafe fn generate_negate_none_baseline_impl(this: *mut Self) {
        let value = Self::parameter(
            this,
            UnaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices::Value,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_392_VALUE.p() }),
        );
        let feedback_offset = Self::unchecked_parameter(
            this,
            UnaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices::FeedbackOffset,
        );
        CodeAssembler::tail_call_builtin_t_node_t_node::<Object, Int32T, UintPtrT>(
            &raw mut (*this).base.base_code_assembler,
            builtin::NegateAndTryPatchCode,
            TNode::<Object>::from_t_node_context(CodeStubAssembler::load_context_from_baseline(
                this as *mut CodeStubAssembler,
            )),
            value,
            CodeAssembler::int32_constant(
                &raw mut (*this).base.base_code_assembler,
                BinaryOperationFeedbackTypeIndex::None as i32,
            ),
            feedback_offset,
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { CodeStubAssembler::destroy(this as *mut CodeStubAssembler); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NegateSignedSmallBaselineAssembler {
    pub base: CodeStubAssembler,
}

impl NegateSignedSmallBaselineAssembler {
    pub unsafe fn generate_negate_signed_small_baseline_impl(this: *mut Self) {
        let value = Self::parameter(
            this,
            UnaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices::Value,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1829_VALUE.p() }),
        );
        let feedback_offset = Self::unchecked_parameter(
            this,
            UnaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices::FeedbackOffset,
        );
        CodeStubAssembler::generate_smi_unary_op(
            this as *mut CodeStubAssembler,
            Operation::Negate,
            value,
            feedback_offset,
            builtin::NegateAndTryPatchCode,
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { CodeStubAssembler::destroy(this as *mut CodeStubAssembler); }
}

impl NegateAndTryPatchCodeAssembler {
    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::construct(this as *mut CodeStubAssembler, state);
    }

    #[inline]
    pub unsafe fn parameter(
        this: *mut Self,
        index: UnaryOpAndTryPatchCodeDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Object> {
        CodeAssembler::parameter_object(&raw mut (*this).base.base_code_assembler, index as i32, loc)
    }

    #[inline]
    pub unsafe fn unchecked_parameter<T: Copy>(
        this: *mut Self,
        index: UnaryOpAndTryPatchCodeDescriptorParameterIndices,
    ) -> TNode<T> {
        CodeAssembler::unchecked_parameter::<T>(&raw mut (*this).base.base_code_assembler, index as i32)
    }
}

impl NegateNoneBaselineAssembler {
    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::construct(this as *mut CodeStubAssembler, state);
    }

    #[inline]
    pub unsafe fn parameter(
        this: *mut Self,
        index: UnaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Object> {
        CodeAssembler::parameter_object(&raw mut (*this).base.base_code_assembler, index as i32, loc)
    }

    #[inline]
    pub unsafe fn unchecked_parameter(
        this: *mut Self,
        index: UnaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices,
    ) -> TNode<UintPtrT> {
        CodeAssembler::unchecked_parameter::<UintPtrT>(&raw mut (*this).base.base_code_assembler, index as i32)
    }
}

impl NegateSignedSmallBaselineAssembler {
    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::construct(this as *mut CodeStubAssembler, state);
    }

    #[inline]
    pub unsafe fn parameter(
        this: *mut Self,
        index: UnaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Object> {
        CodeAssembler::parameter_object(&raw mut (*this).base.base_code_assembler, index as i32, loc)
    }

    #[inline]
    pub unsafe fn unchecked_parameter(
        this: *mut Self,
        index: UnaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices,
    ) -> TNode<UintPtrT> {
        CodeAssembler::unchecked_parameter::<UintPtrT>(&raw mut (*this).base.base_code_assembler, index as i32)
    }
}

impl rt::Destroy for NegateAndTryPatchCodeAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut NegateAndTryPatchCodeAssembler) { NegateAndTryPatchCodeAssembler::destroy(this) }
}

impl rt::Destroy for NegateNoneBaselineAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut NegateNoneBaselineAssembler) { NegateNoneBaselineAssembler::destroy(this) }
}

impl rt::Destroy for NegateSignedSmallBaselineAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut NegateSignedSmallBaselineAssembler) {
        NegateSignedSmallBaselineAssembler::destroy(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitwiseNotAndTryPatchCodeAssembler {
    pub base: CodeStubAssembler,
}

impl BitwiseNotAndTryPatchCodeAssembler {
    pub unsafe fn generate_bitwise_not_and_try_patch_code_impl(this: *mut Self) {
        let value = Self::parameter(
            this,
            UnaryOpAndTryPatchCodeDescriptorParameterIndices::Value,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_98_VALUE.p() }),
        );
        let current_feedback = Self::unchecked_parameter::<Int32T>(
            this,
            UnaryOpAndTryPatchCodeDescriptorParameterIndices::CurrentFeedback,
        );
        let feedback_offset = Self::unchecked_parameter::<UintPtrT>(
            this,
            UnaryOpAndTryPatchCodeDescriptorParameterIndices::FeedbackOffset,
        );
        CodeStubAssembler::generate_unary_op_and_try_patch_code(
            this as *mut CodeStubAssembler,
            Operation::BitwiseNot,
            value,
            current_feedback,
            feedback_offset,
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { CodeStubAssembler::destroy(this as *mut CodeStubAssembler); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitwiseNotNoneBaselineAssembler {
    pub base: CodeStubAssembler,
}

impl BitwiseNotNoneBaselineAssembler {
    pub unsafe fn generate_bitwise_not_none_baseline_impl(this: *mut Self) {
        let value = Self::parameter(
            this,
            UnaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices::Value,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1002_VALUE.p() }),
        );
        let feedback_offset = Self::unchecked_parameter(
            this,
            UnaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices::FeedbackOffset,
        );
        CodeAssembler::tail_call_builtin_t_node_t_node::<Object, Int32T, UintPtrT>(
            &raw mut (*this).base.base_code_assembler,
            builtin::BitwiseNotAndTryPatchCode,
            TNode::<Object>::from_t_node_context(CodeStubAssembler::load_context_from_baseline(
                this as *mut CodeStubAssembler,
            )),
            value,
            CodeAssembler::int32_constant(
                &raw mut (*this).base.base_code_assembler,
                BinaryOperationFeedbackTypeIndex::None as i32,
            ),
            feedback_offset,
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { CodeStubAssembler::destroy(this as *mut CodeStubAssembler); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitwiseNotSignedSmallBaselineAssembler {
    pub base: CodeStubAssembler,
}

impl BitwiseNotSignedSmallBaselineAssembler {
    pub unsafe fn generate_bitwise_not_signed_small_baseline_impl(this: *mut Self) {
        let value = Self::parameter(
            this,
            UnaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices::Value,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1843_VALUE.p() }),
        );
        let feedback_offset = Self::unchecked_parameter(
            this,
            UnaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices::FeedbackOffset,
        );
        CodeStubAssembler::generate_smi_unary_op(
            this as *mut CodeStubAssembler,
            Operation::BitwiseNot,
            value,
            feedback_offset,
            builtin::BitwiseNotAndTryPatchCode,
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { CodeStubAssembler::destroy(this as *mut CodeStubAssembler); }
}

impl Generate {
    pub unsafe fn BitwiseNotAndTryPatchCode(state: *mut CodeAssemblerState) {
        rt::object!(assembler = BitwiseNotAndTryPatchCodeAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"BitwiseNotAndTryPatchCode".as_ptr(),
            c"../../src/builtins/builtins-number-gen.cc".as_ptr(),
            436,
        );
        CodeStubAssembler::emit_builtin_prolog(assembler as *mut CodeStubAssembler, builtin::BitwiseNotAndTryPatchCode);
        BitwiseNotAndTryPatchCodeAssembler::generate_bitwise_not_and_try_patch_code_impl(assembler);
    }

    pub unsafe fn BitwiseNot_None_Baseline(state: *mut CodeAssemblerState) {
        rt::object!(assembler = BitwiseNotNoneBaselineAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"BitwiseNot_None_Baseline".as_ptr(),
            c"../../src/builtins/builtins-number-gen.cc".as_ptr(),
            436,
        );
        CodeStubAssembler::emit_builtin_prolog(assembler as *mut CodeStubAssembler, builtin::BitwiseNot_None_Baseline);
        BitwiseNotNoneBaselineAssembler::generate_bitwise_not_none_baseline_impl(assembler);
    }

    pub unsafe fn BitwiseNot_SignedSmall_Baseline(state: *mut CodeAssemblerState) {
        rt::object!(assembler = BitwiseNotSignedSmallBaselineAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"BitwiseNot_SignedSmall_Baseline".as_ptr(),
            c"../../src/builtins/builtins-number-gen.cc".as_ptr(),
            436,
        );
        CodeStubAssembler::emit_builtin_prolog(
            assembler as *mut CodeStubAssembler,
            builtin::BitwiseNot_SignedSmall_Baseline,
        );
        BitwiseNotSignedSmallBaselineAssembler::generate_bitwise_not_signed_small_baseline_impl(assembler);
    }
}

impl BitwiseNotAndTryPatchCodeAssembler {
    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::construct(this as *mut CodeStubAssembler, state);
    }

    #[inline]
    pub unsafe fn parameter(
        this: *mut Self,
        index: UnaryOpAndTryPatchCodeDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Object> {
        CodeAssembler::parameter_object(&raw mut (*this).base.base_code_assembler, index as i32, loc)
    }

    #[inline]
    pub unsafe fn unchecked_parameter<T: Copy>(
        this: *mut Self,
        index: UnaryOpAndTryPatchCodeDescriptorParameterIndices,
    ) -> TNode<T> {
        CodeAssembler::unchecked_parameter::<T>(&raw mut (*this).base.base_code_assembler, index as i32)
    }
}

impl BitwiseNotNoneBaselineAssembler {
    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::construct(this as *mut CodeStubAssembler, state);
    }

    #[inline]
    pub unsafe fn parameter(
        this: *mut Self,
        index: UnaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Object> {
        CodeAssembler::parameter_object(&raw mut (*this).base.base_code_assembler, index as i32, loc)
    }

    #[inline]
    pub unsafe fn unchecked_parameter(
        this: *mut Self,
        index: UnaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices,
    ) -> TNode<UintPtrT> {
        CodeAssembler::unchecked_parameter::<UintPtrT>(&raw mut (*this).base.base_code_assembler, index as i32)
    }
}

impl BitwiseNotSignedSmallBaselineAssembler {
    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::construct(this as *mut CodeStubAssembler, state);
    }

    #[inline]
    pub unsafe fn parameter(
        this: *mut Self,
        index: UnaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Object> {
        CodeAssembler::parameter_object(&raw mut (*this).base.base_code_assembler, index as i32, loc)
    }

    #[inline]
    pub unsafe fn unchecked_parameter(
        this: *mut Self,
        index: UnaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices,
    ) -> TNode<UintPtrT> {
        CodeAssembler::unchecked_parameter::<UintPtrT>(&raw mut (*this).base.base_code_assembler, index as i32)
    }
}

impl rt::Destroy for BitwiseNotAndTryPatchCodeAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut BitwiseNotAndTryPatchCodeAssembler) {
        BitwiseNotAndTryPatchCodeAssembler::destroy(this)
    }
}

impl rt::Destroy for BitwiseNotNoneBaselineAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut BitwiseNotNoneBaselineAssembler) { BitwiseNotNoneBaselineAssembler::destroy(this) }
}

impl rt::Destroy for BitwiseNotSignedSmallBaselineAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut BitwiseNotSignedSmallBaselineAssembler) {
        BitwiseNotSignedSmallBaselineAssembler::destroy(this)
    }
}

impl Generate {
    /// Negate-only Number stub.
    pub unsafe fn Negate_Number_Baseline(state: *mut CodeAssemblerState) {
        // Negate-only Number stub.
        rt::object!(assembler = NegateNumberBaselineAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"Negate_Number_Baseline".as_ptr(),
            c"../../src/builtins/builtins-number-gen.cc".as_ptr(),
            440,
        );
        CodeStubAssembler::emit_builtin_prolog(assembler as *mut CodeStubAssembler, builtin::Negate_Number_Baseline);
        NegateNumberBaselineAssembler::generate_negate_number_baseline_impl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NegateNumberBaselineAssembler {
    pub base: CodeStubAssembler,
}

impl NegateNumberBaselineAssembler {
    pub unsafe fn generate_negate_number_baseline_impl(this: *mut Self) {
        let value = Self::parameter(
            this,
            UnaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices::Value,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1343_VALUE.p() }),
        );
        let feedback_offset = Self::unchecked_parameter(
            this,
            UnaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices::FeedbackOffset,
        );
        CodeStubAssembler::generate_number_negate(this as *mut CodeStubAssembler, value, feedback_offset);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { CodeStubAssembler::destroy(this as *mut CodeStubAssembler); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::construct(this as *mut CodeStubAssembler, state);
        // Negate-only Number stub.
    }

    #[inline]
    pub unsafe fn parameter(
        this: *mut Self,
        index: UnaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Object> {
        // Negate-only Number stub.
        CodeAssembler::parameter_object(&raw mut (*this).base.base_code_assembler, index as i32, loc)
    }

    #[inline]
    pub unsafe fn unchecked_parameter(
        this: *mut Self,
        index: UnaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices,
    ) -> TNode<UintPtrT> {
        // Negate-only Number stub.
        CodeAssembler::unchecked_parameter::<UintPtrT>(&raw mut (*this).base.base_code_assembler, index as i32)
    }
}

impl rt::Destroy for NegateNumberBaselineAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut NegateNumberBaselineAssembler) { NegateNumberBaselineAssembler::destroy(this) }
}

impl Generate {
    pub unsafe fn StrictEqualAndTryPatchCode(state: *mut CodeAssemblerState) {
        rt::object!(assembler = StrictEqualAndTryPatchCodeAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"StrictEqualAndTryPatchCode".as_ptr(),
            c"../../src/builtins/builtins-number-gen.cc".as_ptr(),
            503,
        );
        CodeStubAssembler::emit_builtin_prolog(
            assembler as *mut CodeStubAssembler,
            builtin::StrictEqualAndTryPatchCode,
        );
        StrictEqualAndTryPatchCodeAssembler::generate_strict_equal_and_try_patch_code_impl(assembler);
    }

    pub unsafe fn StrictEqual_None_Baseline(state: *mut CodeAssemblerState) {
        rt::object!(assembler = StrictEqualNoneBaselineAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"StrictEqual_None_Baseline".as_ptr(),
            c"../../src/builtins/builtins-number-gen.cc".as_ptr(),
            503,
        );
        CodeStubAssembler::emit_builtin_prolog(assembler as *mut CodeStubAssembler, builtin::StrictEqual_None_Baseline);
        StrictEqualNoneBaselineAssembler::generate_strict_equal_none_baseline_impl(assembler);
    }

    pub unsafe fn StrictEqual_Number_Baseline(state: *mut CodeAssemblerState) {
        rt::object!(assembler = StrictEqualNumberBaselineAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"StrictEqual_Number_Baseline".as_ptr(),
            c"../../src/builtins/builtins-number-gen.cc".as_ptr(),
            503,
        );
        CodeStubAssembler::emit_builtin_prolog(
            assembler as *mut CodeStubAssembler,
            builtin::StrictEqual_Number_Baseline,
        );
        StrictEqualNumberBaselineAssembler::generate_strict_equal_number_baseline_impl(assembler);
    }

    pub unsafe fn StrictEqual_SignedSmall_Baseline(state: *mut CodeAssemblerState) {
        rt::object!(assembler = StrictEqualSignedSmallBaselineAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"StrictEqual_SignedSmall_Baseline".as_ptr(),
            c"../../src/builtins/builtins-number-gen.cc".as_ptr(),
            503,
        );
        CodeStubAssembler::emit_builtin_prolog(
            assembler as *mut CodeStubAssembler,
            builtin::StrictEqual_SignedSmall_Baseline,
        );
        StrictEqualSignedSmallBaselineAssembler::generate_strict_equal_signed_small_baseline_impl(assembler);
    }

    pub unsafe fn StrictEqual_String_Baseline(state: *mut CodeAssemblerState) {
        rt::object!(assembler = StrictEqualStringBaselineAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"StrictEqual_String_Baseline".as_ptr(),
            c"../../src/builtins/builtins-number-gen.cc".as_ptr(),
            503,
        );
        CodeStubAssembler::emit_builtin_prolog(
            assembler as *mut CodeStubAssembler,
            builtin::StrictEqual_String_Baseline,
        );
        StrictEqualStringBaselineAssembler::generate_strict_equal_string_baseline_impl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StrictEqualAndTryPatchCodeAssembler {
    pub base: CodeStubAssembler,
}

impl StrictEqualAndTryPatchCodeAssembler {
    pub unsafe fn generate_strict_equal_and_try_patch_code_impl(this: *mut Self) {
        let lhs = Self::parameter(
            this,
            CompareAndTryPatchCodeDescriptorParameterIndices::Left,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_259_VALUE.p() }),
        );
        let rhs = Self::parameter(
            this,
            CompareAndTryPatchCodeDescriptorParameterIndices::Right,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_259_VALUE.p() }),
        );
        let current_feedback = Self::unchecked_parameter::<Int32T>(
            this,
            CompareAndTryPatchCodeDescriptorParameterIndices::CurrentFeedback,
        );
        let feedback_offset = Self::unchecked_parameter::<UintPtrT>(
            this,
            CompareAndTryPatchCodeDescriptorParameterIndices::FeedbackOffset,
        );
        CodeStubAssembler::generate_strict_equal_and_try_patch_code(
            this as *mut CodeStubAssembler,
            lhs,
            rhs,
            current_feedback,
            feedback_offset,
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { CodeStubAssembler::destroy(this as *mut CodeStubAssembler); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StrictEqualNoneBaselineAssembler {
    pub base: CodeStubAssembler,
}

impl StrictEqualNoneBaselineAssembler {
    pub unsafe fn generate_strict_equal_none_baseline_impl(this: *mut Self) {
        let lhs = Self::parameter(
            this,
            CompareWithEmbeddedFeedbackOffsetDescriptorParameterIndices::Left,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1679_VALUE.p() }),
        );
        let rhs = Self::parameter(
            this,
            CompareWithEmbeddedFeedbackOffsetDescriptorParameterIndices::Right,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1679_VALUE.p() }),
        );
        let feedback_offset = Self::unchecked_parameter(
            this,
            CompareWithEmbeddedFeedbackOffsetDescriptorParameterIndices::FeedbackOffset,
        );
        CodeAssembler::tail_call_builtin::<Object, Object, Int32T, UintPtrT>(
            &raw mut (*this).base.base_code_assembler,
            builtin::StrictEqualAndTryPatchCode,
            TNode::<Object>::from_t_node_context(CodeStubAssembler::load_context_from_baseline(
                this as *mut CodeStubAssembler,
            )),
            lhs,
            rhs,
            CodeAssembler::int32_constant(
                &raw mut (*this).base.base_code_assembler,
                CompareOperationFeedbackType::None as i32,
            ),
            feedback_offset,
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { CodeStubAssembler::destroy(this as *mut CodeStubAssembler); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StrictEqualNumberBaselineAssembler {
    pub base: CodeStubAssembler,
}

impl StrictEqualNumberBaselineAssembler {
    pub unsafe fn generate_strict_equal_number_baseline_impl(this: *mut Self) {
        let lhs = Self::parameter(
            this,
            CompareWithEmbeddedFeedbackOffsetDescriptorParameterIndices::Left,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_427_VALUE.p() }),
        );
        let rhs = Self::parameter(
            this,
            CompareWithEmbeddedFeedbackOffsetDescriptorParameterIndices::Right,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_427_VALUE.p() }),
        );
        let feedback_offset = Self::unchecked_parameter(
            this,
            CompareWithEmbeddedFeedbackOffsetDescriptorParameterIndices::FeedbackOffset,
        );
        CodeStubAssembler::generate_number_equal(
            this as *mut CodeStubAssembler,
            lhs,
            rhs,
            feedback_offset,
            builtin::StrictEqualAndTryPatchCode,
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { CodeStubAssembler::destroy(this as *mut CodeStubAssembler); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StrictEqualSignedSmallBaselineAssembler {
    pub base: CodeStubAssembler,
}

impl StrictEqualSignedSmallBaselineAssembler {
    pub unsafe fn generate_strict_equal_signed_small_baseline_impl(this: *mut Self) {
        let lhs = Self::parameter(
            this,
            CompareWithEmbeddedFeedbackOffsetDescriptorParameterIndices::Left,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_2012_VALUE.p() }),
        );
        let rhs = Self::parameter(
            this,
            CompareWithEmbeddedFeedbackOffsetDescriptorParameterIndices::Right,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_2012_VALUE.p() }),
        );
        let feedback_offset = Self::unchecked_parameter(
            this,
            CompareWithEmbeddedFeedbackOffsetDescriptorParameterIndices::FeedbackOffset,
        );
        CodeStubAssembler::generate_smi_equal(
            this as *mut CodeStubAssembler,
            lhs,
            rhs,
            feedback_offset,
            builtin::StrictEqualAndTryPatchCode,
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { CodeStubAssembler::destroy(this as *mut CodeStubAssembler); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StrictEqualStringBaselineAssembler {
    pub base: CodeStubAssembler,
}

impl StrictEqualStringBaselineAssembler {
    pub unsafe fn generate_strict_equal_string_baseline_impl(this: *mut Self) {
        let lhs = Self::parameter(
            this,
            CompareWithEmbeddedFeedbackOffsetDescriptorParameterIndices::Left,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1151_VALUE.p() }),
        );
        let rhs = Self::parameter(
            this,
            CompareWithEmbeddedFeedbackOffsetDescriptorParameterIndices::Right,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1151_VALUE.p() }),
        );
        let feedback_offset = Self::unchecked_parameter(
            this,
            CompareWithEmbeddedFeedbackOffsetDescriptorParameterIndices::FeedbackOffset,
        );
        CodeStubAssembler::generate_string_equal(
            this as *mut CodeStubAssembler,
            lhs,
            rhs,
            feedback_offset,
            builtin::StrictEqualAndTryPatchCode,
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { CodeStubAssembler::destroy(this as *mut CodeStubAssembler); }
}

impl StrictEqualAndTryPatchCodeAssembler {
    #[inline]
    pub unsafe fn parameter(
        this: *mut Self,
        index: CompareAndTryPatchCodeDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Object> {
        CodeAssembler::parameter_object(&raw mut (*this).base.base_code_assembler, index as i32, loc)
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::construct(this as *mut CodeStubAssembler, state);
    }

    #[inline]
    pub unsafe fn unchecked_parameter<T: Copy>(
        this: *mut Self,
        index: CompareAndTryPatchCodeDescriptorParameterIndices,
    ) -> TNode<T> {
        CodeAssembler::unchecked_parameter::<T>(&raw mut (*this).base.base_code_assembler, index as i32)
    }
}

impl StrictEqualNoneBaselineAssembler {
    #[inline]
    pub unsafe fn parameter(
        this: *mut Self,
        index: CompareWithEmbeddedFeedbackOffsetDescriptorParameterIndices,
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
        index: CompareWithEmbeddedFeedbackOffsetDescriptorParameterIndices,
    ) -> TNode<UintPtrT> {
        CodeAssembler::unchecked_parameter::<UintPtrT>(&raw mut (*this).base.base_code_assembler, index as i32)
    }
}

impl StrictEqualNumberBaselineAssembler {
    #[inline]
    pub unsafe fn parameter(
        this: *mut Self,
        index: CompareWithEmbeddedFeedbackOffsetDescriptorParameterIndices,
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
        index: CompareWithEmbeddedFeedbackOffsetDescriptorParameterIndices,
    ) -> TNode<UintPtrT> {
        CodeAssembler::unchecked_parameter::<UintPtrT>(&raw mut (*this).base.base_code_assembler, index as i32)
    }
}

impl StrictEqualSignedSmallBaselineAssembler {
    #[inline]
    pub unsafe fn parameter(
        this: *mut Self,
        index: CompareWithEmbeddedFeedbackOffsetDescriptorParameterIndices,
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
        index: CompareWithEmbeddedFeedbackOffsetDescriptorParameterIndices,
    ) -> TNode<UintPtrT> {
        CodeAssembler::unchecked_parameter::<UintPtrT>(&raw mut (*this).base.base_code_assembler, index as i32)
    }
}

impl StrictEqualStringBaselineAssembler {
    #[inline]
    pub unsafe fn parameter(
        this: *mut Self,
        index: CompareWithEmbeddedFeedbackOffsetDescriptorParameterIndices,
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
        index: CompareWithEmbeddedFeedbackOffsetDescriptorParameterIndices,
    ) -> TNode<UintPtrT> {
        CodeAssembler::unchecked_parameter::<UintPtrT>(&raw mut (*this).base.base_code_assembler, index as i32)
    }
}

impl rt::Destroy for StrictEqualAndTryPatchCodeAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut StrictEqualAndTryPatchCodeAssembler) {
        StrictEqualAndTryPatchCodeAssembler::destroy(this)
    }
}

impl rt::Destroy for StrictEqualNoneBaselineAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut StrictEqualNoneBaselineAssembler) { StrictEqualNoneBaselineAssembler::destroy(this) }
}

impl rt::Destroy for StrictEqualNumberBaselineAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut StrictEqualNumberBaselineAssembler) {
        StrictEqualNumberBaselineAssembler::destroy(this)
    }
}

impl rt::Destroy for StrictEqualSignedSmallBaselineAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut StrictEqualSignedSmallBaselineAssembler) {
        StrictEqualSignedSmallBaselineAssembler::destroy(this)
    }
}

impl rt::Destroy for StrictEqualStringBaselineAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut StrictEqualStringBaselineAssembler) {
        StrictEqualStringBaselineAssembler::destroy(this)
    }
}

impl Generate {
    pub unsafe fn EqualAndTryPatchCode(state: *mut CodeAssemblerState) {
        rt::object!(assembler = EqualAndTryPatchCodeAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"EqualAndTryPatchCode".as_ptr(),
            c"../../src/builtins/builtins-number-gen.cc".as_ptr(),
            504,
        );
        CodeStubAssembler::emit_builtin_prolog(assembler as *mut CodeStubAssembler, builtin::EqualAndTryPatchCode);
        EqualAndTryPatchCodeAssembler::generate_equal_and_try_patch_code_impl(assembler);
    }

    pub unsafe fn Equal_None_Baseline(state: *mut CodeAssemblerState) {
        rt::object!(assembler = EqualNoneBaselineAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"Equal_None_Baseline".as_ptr(),
            c"../../src/builtins/builtins-number-gen.cc".as_ptr(),
            504,
        );
        CodeStubAssembler::emit_builtin_prolog(assembler as *mut CodeStubAssembler, builtin::Equal_None_Baseline);
        EqualNoneBaselineAssembler::generate_equal_none_baseline_impl(assembler);
    }

    pub unsafe fn Equal_Number_Baseline(state: *mut CodeAssemblerState) {
        rt::object!(assembler = EqualNumberBaselineAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"Equal_Number_Baseline".as_ptr(),
            c"../../src/builtins/builtins-number-gen.cc".as_ptr(),
            504,
        );
        CodeStubAssembler::emit_builtin_prolog(assembler as *mut CodeStubAssembler, builtin::Equal_Number_Baseline);
        EqualNumberBaselineAssembler::generate_equal_number_baseline_impl(assembler);
    }

    pub unsafe fn Equal_SignedSmall_Baseline(state: *mut CodeAssemblerState) {
        rt::object!(assembler = EqualSignedSmallBaselineAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"Equal_SignedSmall_Baseline".as_ptr(),
            c"../../src/builtins/builtins-number-gen.cc".as_ptr(),
            504,
        );
        CodeStubAssembler::emit_builtin_prolog(
            assembler as *mut CodeStubAssembler,
            builtin::Equal_SignedSmall_Baseline,
        );
        EqualSignedSmallBaselineAssembler::generate_equal_signed_small_baseline_impl(assembler);
    }

    pub unsafe fn Equal_String_Baseline(state: *mut CodeAssemblerState) {
        rt::object!(assembler = EqualStringBaselineAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"Equal_String_Baseline".as_ptr(),
            c"../../src/builtins/builtins-number-gen.cc".as_ptr(),
            504,
        );
        CodeStubAssembler::emit_builtin_prolog(assembler as *mut CodeStubAssembler, builtin::Equal_String_Baseline);
        EqualStringBaselineAssembler::generate_equal_string_baseline_impl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EqualAndTryPatchCodeAssembler {
    pub base: CodeStubAssembler,
}

impl EqualAndTryPatchCodeAssembler {
    pub unsafe fn generate_equal_and_try_patch_code_impl(this: *mut Self) {
        let lhs = Self::parameter(
            this,
            CompareAndTryPatchCodeDescriptorParameterIndices::Left,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_324_VALUE.p() }),
        );
        let rhs = Self::parameter(
            this,
            CompareAndTryPatchCodeDescriptorParameterIndices::Right,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_324_VALUE.p() }),
        );
        let current_feedback = Self::unchecked_parameter::<Int32T>(
            this,
            CompareAndTryPatchCodeDescriptorParameterIndices::CurrentFeedback,
        );
        let feedback_offset = Self::unchecked_parameter::<UintPtrT>(
            this,
            CompareAndTryPatchCodeDescriptorParameterIndices::FeedbackOffset,
        );
        CodeStubAssembler::generate_equal_and_try_patch_code(
            this as *mut CodeStubAssembler,
            lhs,
            rhs,
            current_feedback,
            feedback_offset,
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { CodeStubAssembler::destroy(this as *mut CodeStubAssembler); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EqualNoneBaselineAssembler {
    pub base: CodeStubAssembler,
}

impl EqualNoneBaselineAssembler {
    pub unsafe fn generate_equal_none_baseline_impl(this: *mut Self) {
        let lhs = Self::parameter(
            this,
            CompareWithEmbeddedFeedbackOffsetDescriptorParameterIndices::Left,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_443_VALUE.p() }),
        );
        let rhs = Self::parameter(
            this,
            CompareWithEmbeddedFeedbackOffsetDescriptorParameterIndices::Right,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_443_VALUE.p() }),
        );
        let feedback_offset = Self::unchecked_parameter(
            this,
            CompareWithEmbeddedFeedbackOffsetDescriptorParameterIndices::FeedbackOffset,
        );
        CodeAssembler::tail_call_builtin::<Object, Object, Int32T, UintPtrT>(
            &raw mut (*this).base.base_code_assembler,
            builtin::EqualAndTryPatchCode,
            TNode::<Object>::from_t_node_context(CodeStubAssembler::load_context_from_baseline(
                this as *mut CodeStubAssembler,
            )),
            lhs,
            rhs,
            CodeAssembler::int32_constant(
                &raw mut (*this).base.base_code_assembler,
                CompareOperationFeedbackType::None as i32,
            ),
            feedback_offset,
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { CodeStubAssembler::destroy(this as *mut CodeStubAssembler); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EqualNumberBaselineAssembler {
    pub base: CodeStubAssembler,
}

impl EqualNumberBaselineAssembler {
    pub unsafe fn generate_equal_number_baseline_impl(this: *mut Self) {
        let lhs = Self::parameter(
            this,
            CompareWithEmbeddedFeedbackOffsetDescriptorParameterIndices::Left,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1637_VALUE.p() }),
        );
        let rhs = Self::parameter(
            this,
            CompareWithEmbeddedFeedbackOffsetDescriptorParameterIndices::Right,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1637_VALUE.p() }),
        );
        let feedback_offset = Self::unchecked_parameter(
            this,
            CompareWithEmbeddedFeedbackOffsetDescriptorParameterIndices::FeedbackOffset,
        );
        CodeStubAssembler::generate_number_equal(
            this as *mut CodeStubAssembler,
            lhs,
            rhs,
            feedback_offset,
            builtin::EqualAndTryPatchCode,
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { CodeStubAssembler::destroy(this as *mut CodeStubAssembler); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EqualSignedSmallBaselineAssembler {
    pub base: CodeStubAssembler,
}

impl EqualSignedSmallBaselineAssembler {
    pub unsafe fn generate_equal_signed_small_baseline_impl(this: *mut Self) {
        let lhs = Self::parameter(
            this,
            CompareWithEmbeddedFeedbackOffsetDescriptorParameterIndices::Left,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_751_VALUE.p() }),
        );
        let rhs = Self::parameter(
            this,
            CompareWithEmbeddedFeedbackOffsetDescriptorParameterIndices::Right,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_751_VALUE.p() }),
        );
        let feedback_offset = Self::unchecked_parameter(
            this,
            CompareWithEmbeddedFeedbackOffsetDescriptorParameterIndices::FeedbackOffset,
        );
        CodeStubAssembler::generate_smi_equal(
            this as *mut CodeStubAssembler,
            lhs,
            rhs,
            feedback_offset,
            builtin::EqualAndTryPatchCode,
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { CodeStubAssembler::destroy(this as *mut CodeStubAssembler); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EqualStringBaselineAssembler {
    pub base: CodeStubAssembler,
}

impl EqualStringBaselineAssembler {
    pub unsafe fn generate_equal_string_baseline_impl(this: *mut Self) {
        let lhs = Self::parameter(
            this,
            CompareWithEmbeddedFeedbackOffsetDescriptorParameterIndices::Left,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_395_VALUE.p() }),
        );
        let rhs = Self::parameter(
            this,
            CompareWithEmbeddedFeedbackOffsetDescriptorParameterIndices::Right,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_395_VALUE.p() }),
        );
        let feedback_offset = Self::unchecked_parameter(
            this,
            CompareWithEmbeddedFeedbackOffsetDescriptorParameterIndices::FeedbackOffset,
        );
        CodeStubAssembler::generate_string_equal(
            this as *mut CodeStubAssembler,
            lhs,
            rhs,
            feedback_offset,
            builtin::EqualAndTryPatchCode,
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { CodeStubAssembler::destroy(this as *mut CodeStubAssembler); }
}

impl EqualAndTryPatchCodeAssembler {
    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::construct(this as *mut CodeStubAssembler, state);
    }

    #[inline]
    pub unsafe fn parameter(
        this: *mut Self,
        index: CompareAndTryPatchCodeDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Object> {
        CodeAssembler::parameter_object(&raw mut (*this).base.base_code_assembler, index as i32, loc)
    }

    #[inline]
    pub unsafe fn unchecked_parameter<T: Copy>(
        this: *mut Self,
        index: CompareAndTryPatchCodeDescriptorParameterIndices,
    ) -> TNode<T> {
        CodeAssembler::unchecked_parameter::<T>(&raw mut (*this).base.base_code_assembler, index as i32)
    }
}

impl EqualNoneBaselineAssembler {
    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::construct(this as *mut CodeStubAssembler, state);
    }

    #[inline]
    pub unsafe fn parameter(
        this: *mut Self,
        index: CompareWithEmbeddedFeedbackOffsetDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Object> {
        CodeAssembler::parameter_object(&raw mut (*this).base.base_code_assembler, index as i32, loc)
    }

    #[inline]
    pub unsafe fn unchecked_parameter(
        this: *mut Self,
        index: CompareWithEmbeddedFeedbackOffsetDescriptorParameterIndices,
    ) -> TNode<UintPtrT> {
        CodeAssembler::unchecked_parameter::<UintPtrT>(&raw mut (*this).base.base_code_assembler, index as i32)
    }
}

impl EqualNumberBaselineAssembler {
    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::construct(this as *mut CodeStubAssembler, state);
    }

    #[inline]
    pub unsafe fn parameter(
        this: *mut Self,
        index: CompareWithEmbeddedFeedbackOffsetDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Object> {
        CodeAssembler::parameter_object(&raw mut (*this).base.base_code_assembler, index as i32, loc)
    }

    #[inline]
    pub unsafe fn unchecked_parameter(
        this: *mut Self,
        index: CompareWithEmbeddedFeedbackOffsetDescriptorParameterIndices,
    ) -> TNode<UintPtrT> {
        CodeAssembler::unchecked_parameter::<UintPtrT>(&raw mut (*this).base.base_code_assembler, index as i32)
    }
}

impl EqualSignedSmallBaselineAssembler {
    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::construct(this as *mut CodeStubAssembler, state);
    }

    #[inline]
    pub unsafe fn parameter(
        this: *mut Self,
        index: CompareWithEmbeddedFeedbackOffsetDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Object> {
        CodeAssembler::parameter_object(&raw mut (*this).base.base_code_assembler, index as i32, loc)
    }

    #[inline]
    pub unsafe fn unchecked_parameter(
        this: *mut Self,
        index: CompareWithEmbeddedFeedbackOffsetDescriptorParameterIndices,
    ) -> TNode<UintPtrT> {
        CodeAssembler::unchecked_parameter::<UintPtrT>(&raw mut (*this).base.base_code_assembler, index as i32)
    }
}

impl EqualStringBaselineAssembler {
    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::construct(this as *mut CodeStubAssembler, state);
    }

    #[inline]
    pub unsafe fn parameter(
        this: *mut Self,
        index: CompareWithEmbeddedFeedbackOffsetDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Object> {
        CodeAssembler::parameter_object(&raw mut (*this).base.base_code_assembler, index as i32, loc)
    }

    #[inline]
    pub unsafe fn unchecked_parameter(
        this: *mut Self,
        index: CompareWithEmbeddedFeedbackOffsetDescriptorParameterIndices,
    ) -> TNode<UintPtrT> {
        CodeAssembler::unchecked_parameter::<UintPtrT>(&raw mut (*this).base.base_code_assembler, index as i32)
    }
}

impl rt::Destroy for EqualAndTryPatchCodeAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut EqualAndTryPatchCodeAssembler) { EqualAndTryPatchCodeAssembler::destroy(this) }
}

impl rt::Destroy for EqualNoneBaselineAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut EqualNoneBaselineAssembler) { EqualNoneBaselineAssembler::destroy(this) }
}

impl rt::Destroy for EqualNumberBaselineAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut EqualNumberBaselineAssembler) { EqualNumberBaselineAssembler::destroy(this) }
}

impl rt::Destroy for EqualSignedSmallBaselineAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut EqualSignedSmallBaselineAssembler) { EqualSignedSmallBaselineAssembler::destroy(this) }
}

impl rt::Destroy for EqualStringBaselineAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut EqualStringBaselineAssembler) { EqualStringBaselineAssembler::destroy(this) }
}

impl Generate {
    pub unsafe fn StrictEqual_Symbol_Baseline(state: *mut CodeAssemblerState) {
        rt::object!(assembler = StrictEqualSymbolBaselineAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"StrictEqual_Symbol_Baseline".as_ptr(),
            c"../../src/builtins/builtins-number-gen.cc".as_ptr(),
            522,
        );
        CodeStubAssembler::emit_builtin_prolog(
            assembler as *mut CodeStubAssembler,
            builtin::StrictEqual_Symbol_Baseline,
        );
        StrictEqualSymbolBaselineAssembler::generate_strict_equal_symbol_baseline_impl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StrictEqualSymbolBaselineAssembler {
    pub base: CodeStubAssembler,
}

impl StrictEqualSymbolBaselineAssembler {
    pub unsafe fn generate_strict_equal_symbol_baseline_impl(this: *mut Self) {
        let lhs = Self::parameter(
            this,
            CompareWithEmbeddedFeedbackOffsetDescriptorParameterIndices::Left,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_627_VALUE.p() }),
        );
        let rhs = Self::parameter(
            this,
            CompareWithEmbeddedFeedbackOffsetDescriptorParameterIndices::Right,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_627_VALUE.p() }),
        );
        let feedback_offset = Self::unchecked_parameter(
            this,
            CompareWithEmbeddedFeedbackOffsetDescriptorParameterIndices::FeedbackOffset,
        );
        {
            rt::temp!(t, function_52);
            function_52::construct_2::<GenerateStrictEqualSymbolBaselineImplClosure>(
                t.p(),
                GenerateStrictEqualSymbolBaselineImplClosure { this_: this },
            );
            CodeStubAssembler::generate_typed_tagged_equal(
                this as *mut CodeStubAssembler,
                lhs,
                rhs,
                feedback_offset,
                t.live(),
                builtin::StrictEqualAndTryPatchCode,
                CodeAssembler::int32_constant(
                    &raw mut (*this).base.base_code_assembler,
                    CompareOperationFeedbackTypeIndex::Symbol as i32,
                ),
            );
        }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { CodeStubAssembler::destroy(this as *mut CodeStubAssembler); }
}

impl minimize_command::Call<TNode<HeapObject>, TNode<BoolT>, 0, (), 0>
    for GenerateStrictEqualSymbolBaselineImplClosure
{
    #[inline(always)]
    unsafe fn call(this: *const Self, o: TNode<HeapObject>) -> TNode<BoolT> {
        GenerateStrictEqualSymbolBaselineImplClosure::call(this, o)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GenerateStrictEqualSymbolBaselineImplClosure {
    pub this_: *mut StrictEqualSymbolBaselineAssembler,
}

impl GenerateStrictEqualSymbolBaselineImplClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, o: TNode<HeapObject>) -> TNode<BoolT> {
        TorqueGeneratedExportedMacrosAssembler::IsSymbol(
            &raw mut (*(*this).this_).base.base_torque_generated_exported_macros_assembler,
            o,
        )
    }
}

impl StrictEqualSymbolBaselineAssembler {
    #[inline]
    pub unsafe fn parameter(
        this: *mut Self,
        index: CompareWithEmbeddedFeedbackOffsetDescriptorParameterIndices,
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
        index: CompareWithEmbeddedFeedbackOffsetDescriptorParameterIndices,
    ) -> TNode<UintPtrT> {
        CodeAssembler::unchecked_parameter::<UintPtrT>(&raw mut (*this).base.base_code_assembler, index as i32)
    }
}

impl rt::Destroy for StrictEqualSymbolBaselineAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut StrictEqualSymbolBaselineAssembler) {
        StrictEqualSymbolBaselineAssembler::destroy(this)
    }
}

impl Generate {
    pub unsafe fn StrictEqual_Receiver_Baseline(state: *mut CodeAssemblerState) {
        rt::object!(assembler = StrictEqualReceiverBaselineAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"StrictEqual_Receiver_Baseline".as_ptr(),
            c"../../src/builtins/builtins-number-gen.cc".as_ptr(),
            523,
        );
        CodeStubAssembler::emit_builtin_prolog(
            assembler as *mut CodeStubAssembler,
            builtin::StrictEqual_Receiver_Baseline,
        );
        StrictEqualReceiverBaselineAssembler::generate_strict_equal_receiver_baseline_impl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StrictEqualReceiverBaselineAssembler {
    pub base: CodeStubAssembler,
}

impl StrictEqualReceiverBaselineAssembler {
    pub unsafe fn generate_strict_equal_receiver_baseline_impl(this: *mut Self) {
        let lhs = Self::parameter(
            this,
            CompareWithEmbeddedFeedbackOffsetDescriptorParameterIndices::Left,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_127_VALUE.p() }),
        );
        let rhs = Self::parameter(
            this,
            CompareWithEmbeddedFeedbackOffsetDescriptorParameterIndices::Right,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_127_VALUE.p() }),
        );
        let feedback_offset = Self::unchecked_parameter(
            this,
            CompareWithEmbeddedFeedbackOffsetDescriptorParameterIndices::FeedbackOffset,
        );
        {
            rt::temp!(t, function_52);
            function_52::construct_2::<GenerateStrictEqualReceiverBaselineImplClosure>(
                t.p(),
                GenerateStrictEqualReceiverBaselineImplClosure { this_: this },
            );
            CodeStubAssembler::generate_typed_tagged_equal(
                this as *mut CodeStubAssembler,
                lhs,
                rhs,
                feedback_offset,
                t.live(),
                builtin::StrictEqualAndTryPatchCode,
                CodeAssembler::int32_constant(
                    &raw mut (*this).base.base_code_assembler,
                    CompareOperationFeedbackTypeIndex::Receiver as i32,
                ),
            );
        }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { CodeStubAssembler::destroy(this as *mut CodeStubAssembler); }
}

impl minimize_command::Call<TNode<HeapObject>, TNode<BoolT>, 0, (), 0>
    for GenerateStrictEqualReceiverBaselineImplClosure
{
    #[inline(always)]
    unsafe fn call(this: *const Self, o: TNode<HeapObject>) -> TNode<BoolT> {
        GenerateStrictEqualReceiverBaselineImplClosure::call(this, o)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GenerateStrictEqualReceiverBaselineImplClosure {
    pub this_: *mut StrictEqualReceiverBaselineAssembler,
}

impl GenerateStrictEqualReceiverBaselineImplClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, o: TNode<HeapObject>) -> TNode<BoolT> {
        CodeStubAssembler::is_js_receiver((*this).this_ as *mut CodeStubAssembler, o)
    }
}

impl StrictEqualReceiverBaselineAssembler {
    #[inline]
    pub unsafe fn parameter(
        this: *mut Self,
        index: CompareWithEmbeddedFeedbackOffsetDescriptorParameterIndices,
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
        index: CompareWithEmbeddedFeedbackOffsetDescriptorParameterIndices,
    ) -> TNode<UintPtrT> {
        CodeAssembler::unchecked_parameter::<UintPtrT>(&raw mut (*this).base.base_code_assembler, index as i32)
    }
}

impl rt::Destroy for StrictEqualReceiverBaselineAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut StrictEqualReceiverBaselineAssembler) {
        StrictEqualReceiverBaselineAssembler::destroy(this)
    }
}

impl Generate {
    pub unsafe fn StrictEqual_InternalizedString_Baseline(state: *mut CodeAssemblerState) {
        rt::object!(assembler = StrictEqualInternalizedStringBaselineAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"StrictEqual_InternalizedString_Baseline".as_ptr(),
            c"../../src/builtins/builtins-number-gen.cc".as_ptr(),
            524,
        );
        CodeStubAssembler::emit_builtin_prolog(
            assembler as *mut CodeStubAssembler,
            builtin::StrictEqual_InternalizedString_Baseline,
        );
        StrictEqualInternalizedStringBaselineAssembler::generate_strict_equal_internalized_string_baseline_impl(
            assembler,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StrictEqualInternalizedStringBaselineAssembler {
    pub base: CodeStubAssembler,
}

impl StrictEqualInternalizedStringBaselineAssembler {
    pub unsafe fn generate_strict_equal_internalized_string_baseline_impl(this: *mut Self) {
        let lhs = Self::parameter(
            this,
            CompareWithEmbeddedFeedbackOffsetDescriptorParameterIndices::Left,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_49_VALUE.p() }),
        );
        let rhs = Self::parameter(
            this,
            CompareWithEmbeddedFeedbackOffsetDescriptorParameterIndices::Right,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_49_VALUE.p() }),
        );
        let feedback_offset = Self::unchecked_parameter(
            this,
            CompareWithEmbeddedFeedbackOffsetDescriptorParameterIndices::FeedbackOffset,
        );
        {
            rt::temp!(t, function_52);
            function_52::construct_2::<GenerateStrictEqualInternalizedStringBaselineImplClosure>(
                t.p(),
                GenerateStrictEqualInternalizedStringBaselineImplClosure { this_: this },
            );
            CodeStubAssembler::generate_typed_tagged_equal(
                this as *mut CodeStubAssembler,
                lhs,
                rhs,
                feedback_offset,
                t.live(),
                builtin::StrictEqualAndTryPatchCode,
                CodeAssembler::int32_constant(
                    &raw mut (*this).base.base_code_assembler,
                    CompareOperationFeedbackTypeIndex::InternalizedString as i32,
                ),
            );
        }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { CodeStubAssembler::destroy(this as *mut CodeStubAssembler); }
}

impl minimize_command::Call<TNode<HeapObject>, TNode<BoolT>, 0, (), 0>
    for GenerateStrictEqualInternalizedStringBaselineImplClosure
{
    #[inline(always)]
    unsafe fn call(this: *const Self, o: TNode<HeapObject>) -> TNode<BoolT> {
        GenerateStrictEqualInternalizedStringBaselineImplClosure::call(this, o)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GenerateStrictEqualInternalizedStringBaselineImplClosure {
    pub this_: *mut StrictEqualInternalizedStringBaselineAssembler,
}

impl GenerateStrictEqualInternalizedStringBaselineImplClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, o: TNode<HeapObject>) -> TNode<BoolT> {
        CodeStubAssembler::is_internalized_string((*this).this_ as *mut CodeStubAssembler, o)
    }
}

impl StrictEqualInternalizedStringBaselineAssembler {
    #[inline]
    pub unsafe fn parameter(
        this: *mut Self,
        index: CompareWithEmbeddedFeedbackOffsetDescriptorParameterIndices,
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
        index: CompareWithEmbeddedFeedbackOffsetDescriptorParameterIndices,
    ) -> TNode<UintPtrT> {
        CodeAssembler::unchecked_parameter::<UintPtrT>(&raw mut (*this).base.base_code_assembler, index as i32)
    }
}

impl rt::Destroy for StrictEqualInternalizedStringBaselineAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut StrictEqualInternalizedStringBaselineAssembler) {
        StrictEqualInternalizedStringBaselineAssembler::destroy(this)
    }
}

impl Generate {
    pub unsafe fn Equal_Receiver_Baseline(state: *mut CodeAssemblerState) {
        rt::object!(assembler = EqualReceiverBaselineAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"Equal_Receiver_Baseline".as_ptr(),
            c"../../src/builtins/builtins-number-gen.cc".as_ptr(),
            525,
        );
        CodeStubAssembler::emit_builtin_prolog(assembler as *mut CodeStubAssembler, builtin::Equal_Receiver_Baseline);
        EqualReceiverBaselineAssembler::generate_equal_receiver_baseline_impl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EqualReceiverBaselineAssembler {
    pub base: CodeStubAssembler,
}

impl EqualReceiverBaselineAssembler {
    pub unsafe fn generate_equal_receiver_baseline_impl(this: *mut Self) {
        let lhs = Self::parameter(
            this,
            CompareWithEmbeddedFeedbackOffsetDescriptorParameterIndices::Left,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_515_VALUE.p() }),
        );
        let rhs = Self::parameter(
            this,
            CompareWithEmbeddedFeedbackOffsetDescriptorParameterIndices::Right,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_515_VALUE.p() }),
        );
        let feedback_offset = Self::unchecked_parameter(
            this,
            CompareWithEmbeddedFeedbackOffsetDescriptorParameterIndices::FeedbackOffset,
        );
        {
            rt::temp!(t, function_52);
            function_52::construct_2::<GenerateEqualReceiverBaselineImplClosure>(
                t.p(),
                GenerateEqualReceiverBaselineImplClosure { this_: this },
            );
            CodeStubAssembler::generate_typed_tagged_equal(
                this as *mut CodeStubAssembler,
                lhs,
                rhs,
                feedback_offset,
                t.live(),
                builtin::EqualAndTryPatchCode,
                CodeAssembler::int32_constant(
                    &raw mut (*this).base.base_code_assembler,
                    CompareOperationFeedbackTypeIndex::Receiver as i32,
                ),
            );
        }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { CodeStubAssembler::destroy(this as *mut CodeStubAssembler); }
}

impl minimize_command::Call<TNode<HeapObject>, TNode<BoolT>, 0, (), 0> for GenerateEqualReceiverBaselineImplClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, o: TNode<HeapObject>) -> TNode<BoolT> {
        GenerateEqualReceiverBaselineImplClosure::call(this, o)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GenerateEqualReceiverBaselineImplClosure {
    pub this_: *mut EqualReceiverBaselineAssembler,
}

impl GenerateEqualReceiverBaselineImplClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, o: TNode<HeapObject>) -> TNode<BoolT> {
        CodeStubAssembler::is_js_receiver((*this).this_ as *mut CodeStubAssembler, o)
    }
}

impl EqualReceiverBaselineAssembler {
    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::construct(this as *mut CodeStubAssembler, state);
    }

    #[inline]
    pub unsafe fn parameter(
        this: *mut Self,
        index: CompareWithEmbeddedFeedbackOffsetDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Object> {
        CodeAssembler::parameter_object(&raw mut (*this).base.base_code_assembler, index as i32, loc)
    }

    #[inline]
    pub unsafe fn unchecked_parameter(
        this: *mut Self,
        index: CompareWithEmbeddedFeedbackOffsetDescriptorParameterIndices,
    ) -> TNode<UintPtrT> {
        CodeAssembler::unchecked_parameter::<UintPtrT>(&raw mut (*this).base.base_code_assembler, index as i32)
    }
}

impl rt::Destroy for EqualReceiverBaselineAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut EqualReceiverBaselineAssembler) { EqualReceiverBaselineAssembler::destroy(this) }
}

impl Generate {
    pub unsafe fn Equal_InternalizedString_Baseline(state: *mut CodeAssemblerState) {
        rt::object!(assembler = EqualInternalizedStringBaselineAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"Equal_InternalizedString_Baseline".as_ptr(),
            c"../../src/builtins/builtins-number-gen.cc".as_ptr(),
            526,
        );
        CodeStubAssembler::emit_builtin_prolog(
            assembler as *mut CodeStubAssembler,
            builtin::Equal_InternalizedString_Baseline,
        );
        EqualInternalizedStringBaselineAssembler::generate_equal_internalized_string_baseline_impl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EqualInternalizedStringBaselineAssembler {
    pub base: CodeStubAssembler,
}

impl EqualInternalizedStringBaselineAssembler {
    pub unsafe fn generate_equal_internalized_string_baseline_impl(this: *mut Self) {
        let lhs = Self::parameter(
            this,
            CompareWithEmbeddedFeedbackOffsetDescriptorParameterIndices::Left,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1662_VALUE.p() }),
        );
        let rhs = Self::parameter(
            this,
            CompareWithEmbeddedFeedbackOffsetDescriptorParameterIndices::Right,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1662_VALUE.p() }),
        );
        let feedback_offset = Self::unchecked_parameter(
            this,
            CompareWithEmbeddedFeedbackOffsetDescriptorParameterIndices::FeedbackOffset,
        );
        {
            rt::temp!(t, function_52);
            function_52::construct_2::<GenerateEqualInternalizedStringBaselineImplClosure>(
                t.p(),
                GenerateEqualInternalizedStringBaselineImplClosure { this_: this },
            );
            CodeStubAssembler::generate_typed_tagged_equal(
                this as *mut CodeStubAssembler,
                lhs,
                rhs,
                feedback_offset,
                t.live(),
                builtin::EqualAndTryPatchCode,
                CodeAssembler::int32_constant(
                    &raw mut (*this).base.base_code_assembler,
                    CompareOperationFeedbackTypeIndex::InternalizedString as i32,
                ),
            );
        }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { CodeStubAssembler::destroy(this as *mut CodeStubAssembler); }
}

impl minimize_command::Call<TNode<HeapObject>, TNode<BoolT>, 0, (), 0>
    for GenerateEqualInternalizedStringBaselineImplClosure
{
    #[inline(always)]
    unsafe fn call(this: *const Self, o: TNode<HeapObject>) -> TNode<BoolT> {
        GenerateEqualInternalizedStringBaselineImplClosure::call(this, o)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GenerateEqualInternalizedStringBaselineImplClosure {
    pub this_: *mut EqualInternalizedStringBaselineAssembler,
}

impl GenerateEqualInternalizedStringBaselineImplClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, o: TNode<HeapObject>) -> TNode<BoolT> {
        CodeStubAssembler::is_internalized_string((*this).this_ as *mut CodeStubAssembler, o)
    }
}

impl EqualInternalizedStringBaselineAssembler {
    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::construct(this as *mut CodeStubAssembler, state);
    }

    #[inline]
    pub unsafe fn parameter(
        this: *mut Self,
        index: CompareWithEmbeddedFeedbackOffsetDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Object> {
        CodeAssembler::parameter_object(&raw mut (*this).base.base_code_assembler, index as i32, loc)
    }

    #[inline]
    pub unsafe fn unchecked_parameter(
        this: *mut Self,
        index: CompareWithEmbeddedFeedbackOffsetDescriptorParameterIndices,
    ) -> TNode<UintPtrT> {
        CodeAssembler::unchecked_parameter::<UintPtrT>(&raw mut (*this).base.base_code_assembler, index as i32)
    }
}

impl rt::Destroy for EqualInternalizedStringBaselineAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut EqualInternalizedStringBaselineAssembler) {
        EqualInternalizedStringBaselineAssembler::destroy(this)
    }
}

impl Generate {
    pub unsafe fn StrictEqual_Any_Baseline(state: *mut CodeAssemblerState) {
        rt::object!(assembler = StrictEqualAnyBaselineAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"StrictEqual_Any_Baseline".as_ptr(),
            c"../../src/builtins/builtins-number-gen.cc".as_ptr(),
            529,
        );
        CodeStubAssembler::emit_builtin_prolog(assembler as *mut CodeStubAssembler, builtin::StrictEqual_Any_Baseline);
        StrictEqualAnyBaselineAssembler::generate_strict_equal_any_baseline_impl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StrictEqualAnyBaselineAssembler {
    pub base: CodeStubAssembler,
}

impl StrictEqualAnyBaselineAssembler {
    pub unsafe fn generate_strict_equal_any_baseline_impl(this: *mut Self) {
        let lhs = Self::parameter(
            this,
            CompareWithEmbeddedFeedbackOffsetDescriptorParameterIndices::Left,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_868_VALUE.p() }),
        );
        let rhs = Self::parameter(
            this,
            CompareWithEmbeddedFeedbackOffsetDescriptorParameterIndices::Right,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1899_VALUE.p() }),
        );
        let result = CodeStubAssembler::strict_equal(
            this as *mut CodeStubAssembler,
            lhs,
            rhs,
            std::ptr::null_mut::<TypedCodeAssemblerVariable<Smi>>(),
        );
        CodeAssembler::return_(&raw mut (*this).base.base_code_assembler, TNode::<Object>::from_t_node_boolean(result));
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { CodeStubAssembler::destroy(this as *mut CodeStubAssembler); }

    #[inline]
    pub unsafe fn parameter(
        this: *mut Self,
        index: CompareWithEmbeddedFeedbackOffsetDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Object> {
        CodeAssembler::parameter_object(&raw mut (*this).base.base_code_assembler, index as i32, loc)
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::construct(this as *mut CodeStubAssembler, state);
    }
}

impl rt::Destroy for StrictEqualAnyBaselineAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut StrictEqualAnyBaselineAssembler) { StrictEqualAnyBaselineAssembler::destroy(this) }
}

impl Generate {
    pub unsafe fn Equal_Any_Baseline(state: *mut CodeAssemblerState) {
        rt::object!(assembler = EqualAnyBaselineAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"Equal_Any_Baseline".as_ptr(),
            c"../../src/builtins/builtins-number-gen.cc".as_ptr(),
            537,
        );
        CodeStubAssembler::emit_builtin_prolog(assembler as *mut CodeStubAssembler, builtin::Equal_Any_Baseline);
        EqualAnyBaselineAssembler::generate_equal_any_baseline_impl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EqualAnyBaselineAssembler {
    pub base: CodeStubAssembler,
}

impl EqualAnyBaselineAssembler {
    pub unsafe fn generate_equal_any_baseline_impl(this: *mut Self) {
        let lhs = Self::parameter(
            this,
            CompareWithEmbeddedFeedbackOffsetDescriptorParameterIndices::Left,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1406_VALUE.p() }),
        );
        let rhs = Self::parameter(
            this,
            CompareWithEmbeddedFeedbackOffsetDescriptorParameterIndices::Right,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_694_VALUE.p() }),
        );
        rt::object!(
            TypedCodeAssemblerVariable<Object>,
            var_exception = TypedCodeAssemblerVariable::<Object>::construct::<
                { PHI_MACHINE_REPRESENTATION_OF_OBJECT as u8 },
            >(&raw mut (*this).base.base_code_assembler)
        );
        rt::object!(
            if_exception = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::Deferred
            )
        );
        let result: TNode<Boolean> = {
            rt::object!(
                handler = ScopedExceptionHandler::construct_code_assembler_label(
                    &raw mut (*this).base.base_code_assembler,
                    if_exception,
                    var_exception
                )
            );
            {
                rt::temp!(t, function_2<TNode<Context>>);
                function_2::<TNode<Context>>::construct::<GenerateEqualAnyBaselineImplClosure>(
                    t.p(),
                    GenerateEqualAnyBaselineImplClosure { this_: this },
                );
                CodeStubAssembler::equal_fn(
                    this as *mut CodeStubAssembler,
                    lhs,
                    rhs,
                    t.live(),
                    std::ptr::null_mut::<TypedCodeAssemblerVariable<Smi>>(),
                )
            }
        };
        CodeAssembler::return_(&raw mut (*this).base.base_code_assembler, TNode::<Object>::from_t_node_boolean(result));
        bind!(this, if_exception);
        CodeAssembler::call_runtime_object_function_id_2::<Object>(
            &raw mut (*this).base.base_code_assembler,
            FunctionId::ReThrow,
            TNode::<Object>::from_t_node_context(CodeStubAssembler::load_context_from_baseline(
                this as *mut CodeStubAssembler,
            )),
            TypedCodeAssemblerVariable::<Object>::value(var_exception),
        );
        CodeAssembler::unreachable(&raw mut (*this).base.base_code_assembler);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { CodeStubAssembler::destroy(this as *mut CodeStubAssembler); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GenerateEqualAnyBaselineImplClosure {
    pub this_: *mut EqualAnyBaselineAssembler,
}

impl GenerateEqualAnyBaselineImplClosure {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode<Context> {
        CodeStubAssembler::load_context_from_baseline((*this).this_ as *mut CodeStubAssembler)
    }
}

impl EqualAnyBaselineAssembler {
    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::construct(this as *mut CodeStubAssembler, state);
    }

    #[inline]
    pub unsafe fn parameter(
        this: *mut Self,
        index: CompareWithEmbeddedFeedbackOffsetDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Object> {
        CodeAssembler::parameter_object(&raw mut (*this).base.base_code_assembler, index as i32, loc)
    }
}

impl rt::Destroy for EqualAnyBaselineAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut EqualAnyBaselineAssembler) { EqualAnyBaselineAssembler::destroy(this) }
}

impl Call<TNode<Context>, 0> for GenerateEqualAnyBaselineImplClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self) -> TNode<Context> { GenerateEqualAnyBaselineImplClosure::call(this) }
}

impl Generate {
    pub unsafe fn LessThanAndTryPatchCode(state: *mut CodeAssemblerState) {
        rt::object!(assembler = LessThanAndTryPatchCodeAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"LessThanAndTryPatchCode".as_ptr(),
            c"../../src/builtins/builtins-number-gen.cc".as_ptr(),
            606,
        );
        CodeStubAssembler::emit_builtin_prolog(assembler as *mut CodeStubAssembler, builtin::LessThanAndTryPatchCode);
        LessThanAndTryPatchCodeAssembler::generate_less_than_and_try_patch_code_impl(assembler);
    }

    pub unsafe fn LessThan_None_Baseline(state: *mut CodeAssemblerState) {
        rt::object!(assembler = LessThanNoneBaselineAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"LessThan_None_Baseline".as_ptr(),
            c"../../src/builtins/builtins-number-gen.cc".as_ptr(),
            606,
        );
        CodeStubAssembler::emit_builtin_prolog(assembler as *mut CodeStubAssembler, builtin::LessThan_None_Baseline);
        LessThanNoneBaselineAssembler::generate_less_than_none_baseline_impl(assembler);
    }

    pub unsafe fn LessThan_Number_Baseline(state: *mut CodeAssemblerState) {
        rt::object!(assembler = LessThanNumberBaselineAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"LessThan_Number_Baseline".as_ptr(),
            c"../../src/builtins/builtins-number-gen.cc".as_ptr(),
            606,
        );
        CodeStubAssembler::emit_builtin_prolog(assembler as *mut CodeStubAssembler, builtin::LessThan_Number_Baseline);
        LessThanNumberBaselineAssembler::generate_less_than_number_baseline_impl(assembler);
    }

    pub unsafe fn LessThan_SignedSmall_Baseline(state: *mut CodeAssemblerState) {
        rt::object!(assembler = LessThanSignedSmallBaselineAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"LessThan_SignedSmall_Baseline".as_ptr(),
            c"../../src/builtins/builtins-number-gen.cc".as_ptr(),
            606,
        );
        CodeStubAssembler::emit_builtin_prolog(
            assembler as *mut CodeStubAssembler,
            builtin::LessThan_SignedSmall_Baseline,
        );
        LessThanSignedSmallBaselineAssembler::generate_less_than_signed_small_baseline_impl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LessThanAndTryPatchCodeAssembler {
    pub base: CodeStubAssembler,
}

impl LessThanAndTryPatchCodeAssembler {
    pub unsafe fn generate_less_than_and_try_patch_code_impl(this: *mut Self) {
        let lhs = Self::parameter(
            this,
            CompareAndTryPatchCodeDescriptorParameterIndices::Left,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_94_VALUE.p() }),
        );
        let rhs = Self::parameter(
            this,
            CompareAndTryPatchCodeDescriptorParameterIndices::Right,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_94_VALUE.p() }),
        );
        let current_feedback = Self::unchecked_parameter::<Int32T>(
            this,
            CompareAndTryPatchCodeDescriptorParameterIndices::CurrentFeedback,
        );
        let feedback_offset = Self::unchecked_parameter::<UintPtrT>(
            this,
            CompareAndTryPatchCodeDescriptorParameterIndices::FeedbackOffset,
        );
        CodeStubAssembler::generate_less_than_and_try_patch_code(
            this as *mut CodeStubAssembler,
            lhs,
            rhs,
            current_feedback,
            feedback_offset,
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { CodeStubAssembler::destroy(this as *mut CodeStubAssembler); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LessThanNoneBaselineAssembler {
    pub base: CodeStubAssembler,
}

impl LessThanNoneBaselineAssembler {
    pub unsafe fn generate_less_than_none_baseline_impl(this: *mut Self) {
        let lhs = Self::parameter(
            this,
            CompareWithEmbeddedFeedbackOffsetDescriptorParameterIndices::Left,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_835_VALUE.p() }),
        );
        let rhs = Self::parameter(
            this,
            CompareWithEmbeddedFeedbackOffsetDescriptorParameterIndices::Right,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_835_VALUE.p() }),
        );
        let feedback_offset = Self::unchecked_parameter(
            this,
            CompareWithEmbeddedFeedbackOffsetDescriptorParameterIndices::FeedbackOffset,
        );
        CodeAssembler::tail_call_builtin::<Object, Object, Int32T, IntPtrT>(
            &raw mut (*this).base.base_code_assembler,
            builtin::LessThanAndTryPatchCode,
            TNode::<Object>::from_t_node_context(CodeStubAssembler::load_context_from_baseline(
                this as *mut CodeStubAssembler,
            )),
            lhs,
            rhs,
            CodeAssembler::int32_constant(
                &raw mut (*this).base.base_code_assembler,
                CompareOperationFeedbackTypeIndex::None as i32,
            ),
            feedback_offset,
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { CodeStubAssembler::destroy(this as *mut CodeStubAssembler); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LessThanNumberBaselineAssembler {
    pub base: CodeStubAssembler,
}

impl LessThanNumberBaselineAssembler {
    pub unsafe fn generate_less_than_number_baseline_impl(this: *mut Self) {
        let lhs = Self::parameter(
            this,
            CompareWithEmbeddedFeedbackOffsetDescriptorParameterIndices::Left,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_364_VALUE.p() }),
        );
        let rhs = Self::parameter(
            this,
            CompareWithEmbeddedFeedbackOffsetDescriptorParameterIndices::Right,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_364_VALUE.p() }),
        );
        let feedback_offset = Self::unchecked_parameter(
            this,
            CompareWithEmbeddedFeedbackOffsetDescriptorParameterIndices::FeedbackOffset,
        );
        CodeStubAssembler::generate_number_relational_compare(
            this as *mut CodeStubAssembler,
            Operation::LessThan,
            lhs,
            rhs,
            feedback_offset,
            builtin::LessThanAndTryPatchCode,
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { CodeStubAssembler::destroy(this as *mut CodeStubAssembler); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LessThanSignedSmallBaselineAssembler {
    pub base: CodeStubAssembler,
}

impl LessThanSignedSmallBaselineAssembler {
    pub unsafe fn generate_less_than_signed_small_baseline_impl(this: *mut Self) {
        let lhs = Self::parameter(
            this,
            CompareWithEmbeddedFeedbackOffsetDescriptorParameterIndices::Left,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_705_VALUE.p() }),
        );
        let rhs = Self::parameter(
            this,
            CompareWithEmbeddedFeedbackOffsetDescriptorParameterIndices::Right,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_705_VALUE.p() }),
        );
        let feedback_offset = Self::unchecked_parameter(
            this,
            CompareWithEmbeddedFeedbackOffsetDescriptorParameterIndices::FeedbackOffset,
        );
        CodeStubAssembler::generate_smi_relational_compare(
            this as *mut CodeStubAssembler,
            Operation::LessThan,
            lhs,
            rhs,
            feedback_offset,
            builtin::LessThanAndTryPatchCode,
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { CodeStubAssembler::destroy(this as *mut CodeStubAssembler); }
}

impl LessThanAndTryPatchCodeAssembler {
    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::construct(this as *mut CodeStubAssembler, state);
    }

    #[inline]
    pub unsafe fn parameter(
        this: *mut Self,
        index: CompareAndTryPatchCodeDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Object> {
        CodeAssembler::parameter_object(&raw mut (*this).base.base_code_assembler, index as i32, loc)
    }

    #[inline]
    pub unsafe fn unchecked_parameter<T: Copy>(
        this: *mut Self,
        index: CompareAndTryPatchCodeDescriptorParameterIndices,
    ) -> TNode<T> {
        CodeAssembler::unchecked_parameter::<T>(&raw mut (*this).base.base_code_assembler, index as i32)
    }
}

impl LessThanNoneBaselineAssembler {
    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::construct(this as *mut CodeStubAssembler, state);
    }

    #[inline]
    pub unsafe fn parameter(
        this: *mut Self,
        index: CompareWithEmbeddedFeedbackOffsetDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Object> {
        CodeAssembler::parameter_object(&raw mut (*this).base.base_code_assembler, index as i32, loc)
    }

    #[inline]
    pub unsafe fn unchecked_parameter(
        this: *mut Self,
        index: CompareWithEmbeddedFeedbackOffsetDescriptorParameterIndices,
    ) -> TNode<IntPtrT> {
        CodeAssembler::unchecked_parameter::<IntPtrT>(&raw mut (*this).base.base_code_assembler, index as i32)
    }
}

impl LessThanNumberBaselineAssembler {
    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::construct(this as *mut CodeStubAssembler, state);
    }

    #[inline]
    pub unsafe fn parameter(
        this: *mut Self,
        index: CompareWithEmbeddedFeedbackOffsetDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Object> {
        CodeAssembler::parameter_object(&raw mut (*this).base.base_code_assembler, index as i32, loc)
    }

    #[inline]
    pub unsafe fn unchecked_parameter(
        this: *mut Self,
        index: CompareWithEmbeddedFeedbackOffsetDescriptorParameterIndices,
    ) -> TNode<UintPtrT> {
        CodeAssembler::unchecked_parameter::<UintPtrT>(&raw mut (*this).base.base_code_assembler, index as i32)
    }
}

impl LessThanSignedSmallBaselineAssembler {
    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::construct(this as *mut CodeStubAssembler, state);
    }

    #[inline]
    pub unsafe fn parameter(
        this: *mut Self,
        index: CompareWithEmbeddedFeedbackOffsetDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Object> {
        CodeAssembler::parameter_object(&raw mut (*this).base.base_code_assembler, index as i32, loc)
    }

    #[inline]
    pub unsafe fn unchecked_parameter(
        this: *mut Self,
        index: CompareWithEmbeddedFeedbackOffsetDescriptorParameterIndices,
    ) -> TNode<UintPtrT> {
        CodeAssembler::unchecked_parameter::<UintPtrT>(&raw mut (*this).base.base_code_assembler, index as i32)
    }
}

impl rt::Destroy for LessThanAndTryPatchCodeAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut LessThanAndTryPatchCodeAssembler) { LessThanAndTryPatchCodeAssembler::destroy(this) }
}

impl rt::Destroy for LessThanNoneBaselineAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut LessThanNoneBaselineAssembler) { LessThanNoneBaselineAssembler::destroy(this) }
}

impl rt::Destroy for LessThanNumberBaselineAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut LessThanNumberBaselineAssembler) { LessThanNumberBaselineAssembler::destroy(this) }
}

impl rt::Destroy for LessThanSignedSmallBaselineAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut LessThanSignedSmallBaselineAssembler) {
        LessThanSignedSmallBaselineAssembler::destroy(this)
    }
}

impl Generate {
    pub unsafe fn LessThanOrEqualAndTryPatchCode(state: *mut CodeAssemblerState) {
        rt::object!(assembler = LessThanOrEqualAndTryPatchCodeAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"LessThanOrEqualAndTryPatchCode".as_ptr(),
            c"../../src/builtins/builtins-number-gen.cc".as_ptr(),
            607,
        );
        CodeStubAssembler::emit_builtin_prolog(
            assembler as *mut CodeStubAssembler,
            builtin::LessThanOrEqualAndTryPatchCode,
        );
        LessThanOrEqualAndTryPatchCodeAssembler::generate_less_than_or_equal_and_try_patch_code_impl(assembler);
    }

    pub unsafe fn LessThanOrEqual_None_Baseline(state: *mut CodeAssemblerState) {
        rt::object!(assembler = LessThanOrEqualNoneBaselineAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"LessThanOrEqual_None_Baseline".as_ptr(),
            c"../../src/builtins/builtins-number-gen.cc".as_ptr(),
            607,
        );
        CodeStubAssembler::emit_builtin_prolog(
            assembler as *mut CodeStubAssembler,
            builtin::LessThanOrEqual_None_Baseline,
        );
        LessThanOrEqualNoneBaselineAssembler::generate_less_than_or_equal_none_baseline_impl(assembler);
    }

    pub unsafe fn LessThanOrEqual_Number_Baseline(state: *mut CodeAssemblerState) {
        rt::object!(assembler = LessThanOrEqualNumberBaselineAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"LessThanOrEqual_Number_Baseline".as_ptr(),
            c"../../src/builtins/builtins-number-gen.cc".as_ptr(),
            607,
        );
        CodeStubAssembler::emit_builtin_prolog(
            assembler as *mut CodeStubAssembler,
            builtin::LessThanOrEqual_Number_Baseline,
        );
        LessThanOrEqualNumberBaselineAssembler::generate_less_than_or_equal_number_baseline_impl(assembler);
    }

    pub unsafe fn LessThanOrEqual_SignedSmall_Baseline(state: *mut CodeAssemblerState) {
        rt::object!(assembler = LessThanOrEqualSignedSmallBaselineAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"LessThanOrEqual_SignedSmall_Baseline".as_ptr(),
            c"../../src/builtins/builtins-number-gen.cc".as_ptr(),
            607,
        );
        CodeStubAssembler::emit_builtin_prolog(
            assembler as *mut CodeStubAssembler,
            builtin::LessThanOrEqual_SignedSmall_Baseline,
        );
        LessThanOrEqualSignedSmallBaselineAssembler::generate_less_than_or_equal_signed_small_baseline_impl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LessThanOrEqualAndTryPatchCodeAssembler {
    pub base: CodeStubAssembler,
}

impl LessThanOrEqualAndTryPatchCodeAssembler {
    pub unsafe fn generate_less_than_or_equal_and_try_patch_code_impl(this: *mut Self) {
        let lhs = Self::parameter(
            this,
            CompareAndTryPatchCodeDescriptorParameterIndices::Left,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1276_VALUE.p() }),
        );
        let rhs = Self::parameter(
            this,
            CompareAndTryPatchCodeDescriptorParameterIndices::Right,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1276_VALUE.p() }),
        );
        let current_feedback = Self::unchecked_parameter::<Int32T>(
            this,
            CompareAndTryPatchCodeDescriptorParameterIndices::CurrentFeedback,
        );
        let feedback_offset = Self::unchecked_parameter::<UintPtrT>(
            this,
            CompareAndTryPatchCodeDescriptorParameterIndices::FeedbackOffset,
        );
        CodeStubAssembler::generate_less_than_or_equal_and_try_patch_code(
            this as *mut CodeStubAssembler,
            lhs,
            rhs,
            current_feedback,
            feedback_offset,
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { CodeStubAssembler::destroy(this as *mut CodeStubAssembler); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LessThanOrEqualNoneBaselineAssembler {
    pub base: CodeStubAssembler,
}

impl LessThanOrEqualNoneBaselineAssembler {
    pub unsafe fn generate_less_than_or_equal_none_baseline_impl(this: *mut Self) {
        let lhs = Self::parameter(
            this,
            CompareWithEmbeddedFeedbackOffsetDescriptorParameterIndices::Left,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1353_VALUE.p() }),
        );
        let rhs = Self::parameter(
            this,
            CompareWithEmbeddedFeedbackOffsetDescriptorParameterIndices::Right,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1353_VALUE.p() }),
        );
        let feedback_offset = Self::unchecked_parameter(
            this,
            CompareWithEmbeddedFeedbackOffsetDescriptorParameterIndices::FeedbackOffset,
        );
        CodeAssembler::tail_call_builtin::<Object, Object, Int32T, IntPtrT>(
            &raw mut (*this).base.base_code_assembler,
            builtin::LessThanOrEqualAndTryPatchCode,
            TNode::<Object>::from_t_node_context(CodeStubAssembler::load_context_from_baseline(
                this as *mut CodeStubAssembler,
            )),
            lhs,
            rhs,
            CodeAssembler::int32_constant(
                &raw mut (*this).base.base_code_assembler,
                CompareOperationFeedbackTypeIndex::None as i32,
            ),
            feedback_offset,
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { CodeStubAssembler::destroy(this as *mut CodeStubAssembler); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LessThanOrEqualNumberBaselineAssembler {
    pub base: CodeStubAssembler,
}

impl LessThanOrEqualNumberBaselineAssembler {
    pub unsafe fn generate_less_than_or_equal_number_baseline_impl(this: *mut Self) {
        let lhs = Self::parameter(
            this,
            CompareWithEmbeddedFeedbackOffsetDescriptorParameterIndices::Left,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_130_VALUE.p() }),
        );
        let rhs = Self::parameter(
            this,
            CompareWithEmbeddedFeedbackOffsetDescriptorParameterIndices::Right,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_130_VALUE.p() }),
        );
        let feedback_offset = Self::unchecked_parameter(
            this,
            CompareWithEmbeddedFeedbackOffsetDescriptorParameterIndices::FeedbackOffset,
        );
        CodeStubAssembler::generate_number_relational_compare(
            this as *mut CodeStubAssembler,
            Operation::LessThanOrEqual,
            lhs,
            rhs,
            feedback_offset,
            builtin::LessThanOrEqualAndTryPatchCode,
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { CodeStubAssembler::destroy(this as *mut CodeStubAssembler); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LessThanOrEqualSignedSmallBaselineAssembler {
    pub base: CodeStubAssembler,
}

impl LessThanOrEqualSignedSmallBaselineAssembler {
    pub unsafe fn generate_less_than_or_equal_signed_small_baseline_impl(this: *mut Self) {
        let lhs = Self::parameter(
            this,
            CompareWithEmbeddedFeedbackOffsetDescriptorParameterIndices::Left,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1900_VALUE.p() }),
        );
        let rhs = Self::parameter(
            this,
            CompareWithEmbeddedFeedbackOffsetDescriptorParameterIndices::Right,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1900_VALUE.p() }),
        );
        let feedback_offset = Self::unchecked_parameter(
            this,
            CompareWithEmbeddedFeedbackOffsetDescriptorParameterIndices::FeedbackOffset,
        );
        CodeStubAssembler::generate_smi_relational_compare(
            this as *mut CodeStubAssembler,
            Operation::LessThanOrEqual,
            lhs,
            rhs,
            feedback_offset,
            builtin::LessThanOrEqualAndTryPatchCode,
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { CodeStubAssembler::destroy(this as *mut CodeStubAssembler); }
}

impl LessThanOrEqualAndTryPatchCodeAssembler {
    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::construct(this as *mut CodeStubAssembler, state);
    }

    #[inline]
    pub unsafe fn parameter(
        this: *mut Self,
        index: CompareAndTryPatchCodeDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Object> {
        CodeAssembler::parameter_object(&raw mut (*this).base.base_code_assembler, index as i32, loc)
    }

    #[inline]
    pub unsafe fn unchecked_parameter<T: Copy>(
        this: *mut Self,
        index: CompareAndTryPatchCodeDescriptorParameterIndices,
    ) -> TNode<T> {
        CodeAssembler::unchecked_parameter::<T>(&raw mut (*this).base.base_code_assembler, index as i32)
    }
}

impl LessThanOrEqualNoneBaselineAssembler {
    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::construct(this as *mut CodeStubAssembler, state);
    }

    #[inline]
    pub unsafe fn parameter(
        this: *mut Self,
        index: CompareWithEmbeddedFeedbackOffsetDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Object> {
        CodeAssembler::parameter_object(&raw mut (*this).base.base_code_assembler, index as i32, loc)
    }

    #[inline]
    pub unsafe fn unchecked_parameter(
        this: *mut Self,
        index: CompareWithEmbeddedFeedbackOffsetDescriptorParameterIndices,
    ) -> TNode<IntPtrT> {
        CodeAssembler::unchecked_parameter::<IntPtrT>(&raw mut (*this).base.base_code_assembler, index as i32)
    }
}

impl LessThanOrEqualNumberBaselineAssembler {
    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::construct(this as *mut CodeStubAssembler, state);
    }

    #[inline]
    pub unsafe fn parameter(
        this: *mut Self,
        index: CompareWithEmbeddedFeedbackOffsetDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Object> {
        CodeAssembler::parameter_object(&raw mut (*this).base.base_code_assembler, index as i32, loc)
    }

    #[inline]
    pub unsafe fn unchecked_parameter(
        this: *mut Self,
        index: CompareWithEmbeddedFeedbackOffsetDescriptorParameterIndices,
    ) -> TNode<UintPtrT> {
        CodeAssembler::unchecked_parameter::<UintPtrT>(&raw mut (*this).base.base_code_assembler, index as i32)
    }
}

impl LessThanOrEqualSignedSmallBaselineAssembler {
    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::construct(this as *mut CodeStubAssembler, state);
    }

    #[inline]
    pub unsafe fn parameter(
        this: *mut Self,
        index: CompareWithEmbeddedFeedbackOffsetDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Object> {
        CodeAssembler::parameter_object(&raw mut (*this).base.base_code_assembler, index as i32, loc)
    }

    #[inline]
    pub unsafe fn unchecked_parameter(
        this: *mut Self,
        index: CompareWithEmbeddedFeedbackOffsetDescriptorParameterIndices,
    ) -> TNode<UintPtrT> {
        CodeAssembler::unchecked_parameter::<UintPtrT>(&raw mut (*this).base.base_code_assembler, index as i32)
    }
}

impl rt::Destroy for LessThanOrEqualAndTryPatchCodeAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut LessThanOrEqualAndTryPatchCodeAssembler) {
        LessThanOrEqualAndTryPatchCodeAssembler::destroy(this)
    }
}

impl rt::Destroy for LessThanOrEqualNoneBaselineAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut LessThanOrEqualNoneBaselineAssembler) {
        LessThanOrEqualNoneBaselineAssembler::destroy(this)
    }
}

impl rt::Destroy for LessThanOrEqualNumberBaselineAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut LessThanOrEqualNumberBaselineAssembler) {
        LessThanOrEqualNumberBaselineAssembler::destroy(this)
    }
}

impl rt::Destroy for LessThanOrEqualSignedSmallBaselineAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut LessThanOrEqualSignedSmallBaselineAssembler) {
        LessThanOrEqualSignedSmallBaselineAssembler::destroy(this)
    }
}

impl Generate {
    pub unsafe fn GreaterThanAndTryPatchCode(state: *mut CodeAssemblerState) {
        rt::object!(assembler = GreaterThanAndTryPatchCodeAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"GreaterThanAndTryPatchCode".as_ptr(),
            c"../../src/builtins/builtins-number-gen.cc".as_ptr(),
            608,
        );
        CodeStubAssembler::emit_builtin_prolog(
            assembler as *mut CodeStubAssembler,
            builtin::GreaterThanAndTryPatchCode,
        );
        GreaterThanAndTryPatchCodeAssembler::generate_greater_than_and_try_patch_code_impl(assembler);
    }

    pub unsafe fn GreaterThan_None_Baseline(state: *mut CodeAssemblerState) {
        rt::object!(assembler = GreaterThanNoneBaselineAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"GreaterThan_None_Baseline".as_ptr(),
            c"../../src/builtins/builtins-number-gen.cc".as_ptr(),
            608,
        );
        CodeStubAssembler::emit_builtin_prolog(assembler as *mut CodeStubAssembler, builtin::GreaterThan_None_Baseline);
        GreaterThanNoneBaselineAssembler::generate_greater_than_none_baseline_impl(assembler);
    }

    pub unsafe fn GreaterThan_Number_Baseline(state: *mut CodeAssemblerState) {
        rt::object!(assembler = GreaterThanNumberBaselineAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"GreaterThan_Number_Baseline".as_ptr(),
            c"../../src/builtins/builtins-number-gen.cc".as_ptr(),
            608,
        );
        CodeStubAssembler::emit_builtin_prolog(
            assembler as *mut CodeStubAssembler,
            builtin::GreaterThan_Number_Baseline,
        );
        GreaterThanNumberBaselineAssembler::generate_greater_than_number_baseline_impl(assembler);
    }

    pub unsafe fn GreaterThan_SignedSmall_Baseline(state: *mut CodeAssemblerState) {
        rt::object!(assembler = GreaterThanSignedSmallBaselineAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"GreaterThan_SignedSmall_Baseline".as_ptr(),
            c"../../src/builtins/builtins-number-gen.cc".as_ptr(),
            608,
        );
        CodeStubAssembler::emit_builtin_prolog(
            assembler as *mut CodeStubAssembler,
            builtin::GreaterThan_SignedSmall_Baseline,
        );
        GreaterThanSignedSmallBaselineAssembler::generate_greater_than_signed_small_baseline_impl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GreaterThanAndTryPatchCodeAssembler {
    pub base: CodeStubAssembler,
}

impl GreaterThanAndTryPatchCodeAssembler {
    pub unsafe fn generate_greater_than_and_try_patch_code_impl(this: *mut Self) {
        let lhs = Self::parameter(
            this,
            CompareAndTryPatchCodeDescriptorParameterIndices::Left,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_952_VALUE.p() }),
        );
        let rhs = Self::parameter(
            this,
            CompareAndTryPatchCodeDescriptorParameterIndices::Right,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_952_VALUE.p() }),
        );
        let current_feedback = Self::unchecked_parameter::<Int32T>(
            this,
            CompareAndTryPatchCodeDescriptorParameterIndices::CurrentFeedback,
        );
        let feedback_offset = Self::unchecked_parameter::<UintPtrT>(
            this,
            CompareAndTryPatchCodeDescriptorParameterIndices::FeedbackOffset,
        );
        CodeStubAssembler::generate_greater_than_and_try_patch_code(
            this as *mut CodeStubAssembler,
            lhs,
            rhs,
            current_feedback,
            feedback_offset,
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { CodeStubAssembler::destroy(this as *mut CodeStubAssembler); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GreaterThanNoneBaselineAssembler {
    pub base: CodeStubAssembler,
}

impl GreaterThanNoneBaselineAssembler {
    pub unsafe fn generate_greater_than_none_baseline_impl(this: *mut Self) {
        let lhs = Self::parameter(
            this,
            CompareWithEmbeddedFeedbackOffsetDescriptorParameterIndices::Left,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1699_VALUE.p() }),
        );
        let rhs = Self::parameter(
            this,
            CompareWithEmbeddedFeedbackOffsetDescriptorParameterIndices::Right,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1699_VALUE.p() }),
        );
        let feedback_offset = Self::unchecked_parameter(
            this,
            CompareWithEmbeddedFeedbackOffsetDescriptorParameterIndices::FeedbackOffset,
        );
        CodeAssembler::tail_call_builtin::<Object, Object, Int32T, IntPtrT>(
            &raw mut (*this).base.base_code_assembler,
            builtin::GreaterThanAndTryPatchCode,
            TNode::<Object>::from_t_node_context(CodeStubAssembler::load_context_from_baseline(
                this as *mut CodeStubAssembler,
            )),
            lhs,
            rhs,
            CodeAssembler::int32_constant(
                &raw mut (*this).base.base_code_assembler,
                CompareOperationFeedbackTypeIndex::None as i32,
            ),
            feedback_offset,
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { CodeStubAssembler::destroy(this as *mut CodeStubAssembler); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GreaterThanNumberBaselineAssembler {
    pub base: CodeStubAssembler,
}

impl GreaterThanNumberBaselineAssembler {
    pub unsafe fn generate_greater_than_number_baseline_impl(this: *mut Self) {
        let lhs = Self::parameter(
            this,
            CompareWithEmbeddedFeedbackOffsetDescriptorParameterIndices::Left,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1415_VALUE.p() }),
        );
        let rhs = Self::parameter(
            this,
            CompareWithEmbeddedFeedbackOffsetDescriptorParameterIndices::Right,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1415_VALUE.p() }),
        );
        let feedback_offset = Self::unchecked_parameter(
            this,
            CompareWithEmbeddedFeedbackOffsetDescriptorParameterIndices::FeedbackOffset,
        );
        CodeStubAssembler::generate_number_relational_compare(
            this as *mut CodeStubAssembler,
            Operation::GreaterThan,
            lhs,
            rhs,
            feedback_offset,
            builtin::GreaterThanAndTryPatchCode,
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { CodeStubAssembler::destroy(this as *mut CodeStubAssembler); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GreaterThanSignedSmallBaselineAssembler {
    pub base: CodeStubAssembler,
}

impl GreaterThanSignedSmallBaselineAssembler {
    pub unsafe fn generate_greater_than_signed_small_baseline_impl(this: *mut Self) {
        let lhs = Self::parameter(
            this,
            CompareWithEmbeddedFeedbackOffsetDescriptorParameterIndices::Left,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1786_VALUE.p() }),
        );
        let rhs = Self::parameter(
            this,
            CompareWithEmbeddedFeedbackOffsetDescriptorParameterIndices::Right,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1786_VALUE.p() }),
        );
        let feedback_offset = Self::unchecked_parameter(
            this,
            CompareWithEmbeddedFeedbackOffsetDescriptorParameterIndices::FeedbackOffset,
        );
        CodeStubAssembler::generate_smi_relational_compare(
            this as *mut CodeStubAssembler,
            Operation::GreaterThan,
            lhs,
            rhs,
            feedback_offset,
            builtin::GreaterThanAndTryPatchCode,
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { CodeStubAssembler::destroy(this as *mut CodeStubAssembler); }
}

impl GreaterThanAndTryPatchCodeAssembler {
    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::construct(this as *mut CodeStubAssembler, state);
    }

    #[inline]
    pub unsafe fn parameter(
        this: *mut Self,
        index: CompareAndTryPatchCodeDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Object> {
        CodeAssembler::parameter_object(&raw mut (*this).base.base_code_assembler, index as i32, loc)
    }

    #[inline]
    pub unsafe fn unchecked_parameter<T: Copy>(
        this: *mut Self,
        index: CompareAndTryPatchCodeDescriptorParameterIndices,
    ) -> TNode<T> {
        CodeAssembler::unchecked_parameter::<T>(&raw mut (*this).base.base_code_assembler, index as i32)
    }
}

impl GreaterThanNoneBaselineAssembler {
    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::construct(this as *mut CodeStubAssembler, state);
    }

    #[inline]
    pub unsafe fn parameter(
        this: *mut Self,
        index: CompareWithEmbeddedFeedbackOffsetDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Object> {
        CodeAssembler::parameter_object(&raw mut (*this).base.base_code_assembler, index as i32, loc)
    }

    #[inline]
    pub unsafe fn unchecked_parameter(
        this: *mut Self,
        index: CompareWithEmbeddedFeedbackOffsetDescriptorParameterIndices,
    ) -> TNode<IntPtrT> {
        CodeAssembler::unchecked_parameter::<IntPtrT>(&raw mut (*this).base.base_code_assembler, index as i32)
    }
}

impl GreaterThanNumberBaselineAssembler {
    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::construct(this as *mut CodeStubAssembler, state);
    }

    #[inline]
    pub unsafe fn parameter(
        this: *mut Self,
        index: CompareWithEmbeddedFeedbackOffsetDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Object> {
        CodeAssembler::parameter_object(&raw mut (*this).base.base_code_assembler, index as i32, loc)
    }

    #[inline]
    pub unsafe fn unchecked_parameter(
        this: *mut Self,
        index: CompareWithEmbeddedFeedbackOffsetDescriptorParameterIndices,
    ) -> TNode<UintPtrT> {
        CodeAssembler::unchecked_parameter::<UintPtrT>(&raw mut (*this).base.base_code_assembler, index as i32)
    }
}

impl GreaterThanSignedSmallBaselineAssembler {
    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::construct(this as *mut CodeStubAssembler, state);
    }

    #[inline]
    pub unsafe fn parameter(
        this: *mut Self,
        index: CompareWithEmbeddedFeedbackOffsetDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Object> {
        CodeAssembler::parameter_object(&raw mut (*this).base.base_code_assembler, index as i32, loc)
    }

    #[inline]
    pub unsafe fn unchecked_parameter(
        this: *mut Self,
        index: CompareWithEmbeddedFeedbackOffsetDescriptorParameterIndices,
    ) -> TNode<UintPtrT> {
        CodeAssembler::unchecked_parameter::<UintPtrT>(&raw mut (*this).base.base_code_assembler, index as i32)
    }
}

impl rt::Destroy for GreaterThanAndTryPatchCodeAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut GreaterThanAndTryPatchCodeAssembler) {
        GreaterThanAndTryPatchCodeAssembler::destroy(this)
    }
}

impl rt::Destroy for GreaterThanNoneBaselineAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut GreaterThanNoneBaselineAssembler) { GreaterThanNoneBaselineAssembler::destroy(this) }
}

impl rt::Destroy for GreaterThanNumberBaselineAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut GreaterThanNumberBaselineAssembler) {
        GreaterThanNumberBaselineAssembler::destroy(this)
    }
}

impl rt::Destroy for GreaterThanSignedSmallBaselineAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut GreaterThanSignedSmallBaselineAssembler) {
        GreaterThanSignedSmallBaselineAssembler::destroy(this)
    }
}

impl Generate {
    pub unsafe fn GreaterThanOrEqualAndTryPatchCode(state: *mut CodeAssemblerState) {
        rt::object!(assembler = GreaterThanOrEqualAndTryPatchCodeAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"GreaterThanOrEqualAndTryPatchCode".as_ptr(),
            c"../../src/builtins/builtins-number-gen.cc".as_ptr(),
            609,
        );
        CodeStubAssembler::emit_builtin_prolog(
            assembler as *mut CodeStubAssembler,
            builtin::GreaterThanOrEqualAndTryPatchCode,
        );
        GreaterThanOrEqualAndTryPatchCodeAssembler::generate_greater_than_or_equal_and_try_patch_code_impl(assembler);
    }

    pub unsafe fn GreaterThanOrEqual_None_Baseline(state: *mut CodeAssemblerState) {
        rt::object!(assembler = GreaterThanOrEqualNoneBaselineAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"GreaterThanOrEqual_None_Baseline".as_ptr(),
            c"../../src/builtins/builtins-number-gen.cc".as_ptr(),
            609,
        );
        CodeStubAssembler::emit_builtin_prolog(
            assembler as *mut CodeStubAssembler,
            builtin::GreaterThanOrEqual_None_Baseline,
        );
        GreaterThanOrEqualNoneBaselineAssembler::generate_greater_than_or_equal_none_baseline_impl(assembler);
    }

    pub unsafe fn GreaterThanOrEqual_Number_Baseline(state: *mut CodeAssemblerState) {
        rt::object!(assembler = GreaterThanOrEqualNumberBaselineAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"GreaterThanOrEqual_Number_Baseline".as_ptr(),
            c"../../src/builtins/builtins-number-gen.cc".as_ptr(),
            609,
        );
        CodeStubAssembler::emit_builtin_prolog(
            assembler as *mut CodeStubAssembler,
            builtin::GreaterThanOrEqual_Number_Baseline,
        );
        GreaterThanOrEqualNumberBaselineAssembler::generate_greater_than_or_equal_number_baseline_impl(assembler);
    }

    pub unsafe fn GreaterThanOrEqual_SignedSmall_Baseline(state: *mut CodeAssemblerState) {
        rt::object!(assembler = GreaterThanOrEqualSignedSmallBaselineAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"GreaterThanOrEqual_SignedSmall_Baseline".as_ptr(),
            c"../../src/builtins/builtins-number-gen.cc".as_ptr(),
            609,
        );
        CodeStubAssembler::emit_builtin_prolog(
            assembler as *mut CodeStubAssembler,
            builtin::GreaterThanOrEqual_SignedSmall_Baseline,
        );
        GreaterThanOrEqualSignedSmallBaselineAssembler::generate_greater_than_or_equal_signed_small_baseline_impl(
            assembler,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GreaterThanOrEqualAndTryPatchCodeAssembler {
    pub base: CodeStubAssembler,
}

impl GreaterThanOrEqualAndTryPatchCodeAssembler {
    pub unsafe fn generate_greater_than_or_equal_and_try_patch_code_impl(this: *mut Self) {
        let lhs = Self::parameter(
            this,
            CompareAndTryPatchCodeDescriptorParameterIndices::Left,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1440_VALUE.p() }),
        );
        let rhs = Self::parameter(
            this,
            CompareAndTryPatchCodeDescriptorParameterIndices::Right,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1440_VALUE.p() }),
        );
        let current_feedback = Self::unchecked_parameter::<Int32T>(
            this,
            CompareAndTryPatchCodeDescriptorParameterIndices::CurrentFeedback,
        );
        let feedback_offset = Self::unchecked_parameter::<UintPtrT>(
            this,
            CompareAndTryPatchCodeDescriptorParameterIndices::FeedbackOffset,
        );
        CodeStubAssembler::generate_greater_than_or_equal_and_try_patch_code(
            this as *mut CodeStubAssembler,
            lhs,
            rhs,
            current_feedback,
            feedback_offset,
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { CodeStubAssembler::destroy(this as *mut CodeStubAssembler); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GreaterThanOrEqualNoneBaselineAssembler {
    pub base: CodeStubAssembler,
}

impl GreaterThanOrEqualNoneBaselineAssembler {
    pub unsafe fn generate_greater_than_or_equal_none_baseline_impl(this: *mut Self) {
        let lhs = Self::parameter(
            this,
            CompareWithEmbeddedFeedbackOffsetDescriptorParameterIndices::Left,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_910_VALUE.p() }),
        );
        let rhs = Self::parameter(
            this,
            CompareWithEmbeddedFeedbackOffsetDescriptorParameterIndices::Right,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_910_VALUE.p() }),
        );
        let feedback_offset = Self::unchecked_parameter(
            this,
            CompareWithEmbeddedFeedbackOffsetDescriptorParameterIndices::FeedbackOffset,
        );
        CodeAssembler::tail_call_builtin::<Object, Object, Int32T, IntPtrT>(
            &raw mut (*this).base.base_code_assembler,
            builtin::GreaterThanOrEqualAndTryPatchCode,
            TNode::<Object>::from_t_node_context(CodeStubAssembler::load_context_from_baseline(
                this as *mut CodeStubAssembler,
            )),
            lhs,
            rhs,
            CodeAssembler::int32_constant(
                &raw mut (*this).base.base_code_assembler,
                CompareOperationFeedbackTypeIndex::None as i32,
            ),
            feedback_offset,
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { CodeStubAssembler::destroy(this as *mut CodeStubAssembler); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GreaterThanOrEqualNumberBaselineAssembler {
    pub base: CodeStubAssembler,
}

impl GreaterThanOrEqualNumberBaselineAssembler {
    pub unsafe fn generate_greater_than_or_equal_number_baseline_impl(this: *mut Self) {
        let lhs = Self::parameter(
            this,
            CompareWithEmbeddedFeedbackOffsetDescriptorParameterIndices::Left,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_520_VALUE.p() }),
        );
        let rhs = Self::parameter(
            this,
            CompareWithEmbeddedFeedbackOffsetDescriptorParameterIndices::Right,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_520_VALUE.p() }),
        );
        let feedback_offset = Self::unchecked_parameter(
            this,
            CompareWithEmbeddedFeedbackOffsetDescriptorParameterIndices::FeedbackOffset,
        );
        CodeStubAssembler::generate_number_relational_compare(
            this as *mut CodeStubAssembler,
            Operation::GreaterThanOrEqual,
            lhs,
            rhs,
            feedback_offset,
            builtin::GreaterThanOrEqualAndTryPatchCode,
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { CodeStubAssembler::destroy(this as *mut CodeStubAssembler); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GreaterThanOrEqualSignedSmallBaselineAssembler {
    pub base: CodeStubAssembler,
}

impl GreaterThanOrEqualSignedSmallBaselineAssembler {
    pub unsafe fn generate_greater_than_or_equal_signed_small_baseline_impl(this: *mut Self) {
        let lhs = Self::parameter(
            this,
            CompareWithEmbeddedFeedbackOffsetDescriptorParameterIndices::Left,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1026_VALUE.p() }),
        );
        let rhs = Self::parameter(
            this,
            CompareWithEmbeddedFeedbackOffsetDescriptorParameterIndices::Right,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1026_VALUE.p() }),
        );
        let feedback_offset = Self::unchecked_parameter(
            this,
            CompareWithEmbeddedFeedbackOffsetDescriptorParameterIndices::FeedbackOffset,
        );
        CodeStubAssembler::generate_smi_relational_compare(
            this as *mut CodeStubAssembler,
            Operation::GreaterThanOrEqual,
            lhs,
            rhs,
            feedback_offset,
            builtin::GreaterThanOrEqualAndTryPatchCode,
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { CodeStubAssembler::destroy(this as *mut CodeStubAssembler); }
}

impl GreaterThanOrEqualAndTryPatchCodeAssembler {
    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::construct(this as *mut CodeStubAssembler, state);
    }

    #[inline]
    pub unsafe fn parameter(
        this: *mut Self,
        index: CompareAndTryPatchCodeDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Object> {
        CodeAssembler::parameter_object(&raw mut (*this).base.base_code_assembler, index as i32, loc)
    }

    #[inline]
    pub unsafe fn unchecked_parameter<T: Copy>(
        this: *mut Self,
        index: CompareAndTryPatchCodeDescriptorParameterIndices,
    ) -> TNode<T> {
        CodeAssembler::unchecked_parameter::<T>(&raw mut (*this).base.base_code_assembler, index as i32)
    }
}

impl GreaterThanOrEqualNoneBaselineAssembler {
    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::construct(this as *mut CodeStubAssembler, state);
    }

    #[inline]
    pub unsafe fn parameter(
        this: *mut Self,
        index: CompareWithEmbeddedFeedbackOffsetDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Object> {
        CodeAssembler::parameter_object(&raw mut (*this).base.base_code_assembler, index as i32, loc)
    }

    #[inline]
    pub unsafe fn unchecked_parameter(
        this: *mut Self,
        index: CompareWithEmbeddedFeedbackOffsetDescriptorParameterIndices,
    ) -> TNode<IntPtrT> {
        CodeAssembler::unchecked_parameter::<IntPtrT>(&raw mut (*this).base.base_code_assembler, index as i32)
    }
}

impl GreaterThanOrEqualNumberBaselineAssembler {
    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::construct(this as *mut CodeStubAssembler, state);
    }

    #[inline]
    pub unsafe fn parameter(
        this: *mut Self,
        index: CompareWithEmbeddedFeedbackOffsetDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Object> {
        CodeAssembler::parameter_object(&raw mut (*this).base.base_code_assembler, index as i32, loc)
    }

    #[inline]
    pub unsafe fn unchecked_parameter(
        this: *mut Self,
        index: CompareWithEmbeddedFeedbackOffsetDescriptorParameterIndices,
    ) -> TNode<UintPtrT> {
        CodeAssembler::unchecked_parameter::<UintPtrT>(&raw mut (*this).base.base_code_assembler, index as i32)
    }
}

impl GreaterThanOrEqualSignedSmallBaselineAssembler {
    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::construct(this as *mut CodeStubAssembler, state);
    }

    #[inline]
    pub unsafe fn parameter(
        this: *mut Self,
        index: CompareWithEmbeddedFeedbackOffsetDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Object> {
        CodeAssembler::parameter_object(&raw mut (*this).base.base_code_assembler, index as i32, loc)
    }

    #[inline]
    pub unsafe fn unchecked_parameter(
        this: *mut Self,
        index: CompareWithEmbeddedFeedbackOffsetDescriptorParameterIndices,
    ) -> TNode<UintPtrT> {
        CodeAssembler::unchecked_parameter::<UintPtrT>(&raw mut (*this).base.base_code_assembler, index as i32)
    }
}

impl rt::Destroy for GreaterThanOrEqualAndTryPatchCodeAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut GreaterThanOrEqualAndTryPatchCodeAssembler) {
        GreaterThanOrEqualAndTryPatchCodeAssembler::destroy(this)
    }
}

impl rt::Destroy for GreaterThanOrEqualNoneBaselineAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut GreaterThanOrEqualNoneBaselineAssembler) {
        GreaterThanOrEqualNoneBaselineAssembler::destroy(this)
    }
}

impl rt::Destroy for GreaterThanOrEqualNumberBaselineAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut GreaterThanOrEqualNumberBaselineAssembler) {
        GreaterThanOrEqualNumberBaselineAssembler::destroy(this)
    }
}

impl rt::Destroy for GreaterThanOrEqualSignedSmallBaselineAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut GreaterThanOrEqualSignedSmallBaselineAssembler) {
        GreaterThanOrEqualSignedSmallBaselineAssembler::destroy(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AddAndTryPatchCodeAssembler {
    pub base: CodeStubAssembler,
}

impl AddAndTryPatchCodeAssembler {
    pub unsafe fn generate_add_and_try_patch_code_impl(this: *mut Self) {
        let lhs = Self::parameter(
            this,
            BinaryOpAndTryPatchCodeDescriptorParameterIndices::Left,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1506_VALUE.p() }),
        );
        let rhs = Self::parameter(
            this,
            BinaryOpAndTryPatchCodeDescriptorParameterIndices::Right,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1506_VALUE.p() }),
        );
        let current_feedback = Self::unchecked_parameter::<Int32T>(
            this,
            BinaryOpAndTryPatchCodeDescriptorParameterIndices::CurrentFeedback,
        );
        let feedback_offset = Self::unchecked_parameter::<UintPtrT>(
            this,
            BinaryOpAndTryPatchCodeDescriptorParameterIndices::FeedbackOffset,
        );
        CodeStubAssembler::generate_binary_op_and_try_patch_code(
            this as *mut CodeStubAssembler,
            Operation::Add,
            lhs,
            rhs,
            current_feedback,
            feedback_offset,
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { CodeStubAssembler::destroy(this as *mut CodeStubAssembler); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AddNoneBaselineAssembler {
    pub base: CodeStubAssembler,
}

impl AddNoneBaselineAssembler {
    pub unsafe fn generate_add_none_baseline_impl(this: *mut Self) {
        let lhs = Self::parameter(
            this,
            BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices::Left,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_545_VALUE.p() }),
        );
        let rhs = Self::parameter(
            this,
            BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices::Right,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_545_VALUE.p() }),
        );
        let feedback_offset = Self::unchecked_parameter(
            this,
            BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices::FeedbackOffset,
        );
        CodeAssembler::tail_call_builtin::<Object, Object, Int32T, UintPtrT>(
            &raw mut (*this).base.base_code_assembler,
            builtin::AddAndTryPatchCode,
            TNode::<Object>::from_t_node_context(CodeStubAssembler::load_context_from_baseline(
                this as *mut CodeStubAssembler,
            )),
            lhs,
            rhs,
            CodeAssembler::int32_constant(
                &raw mut (*this).base.base_code_assembler,
                BinaryOperationFeedbackTypeIndex::None as i32,
            ),
            feedback_offset,
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { CodeStubAssembler::destroy(this as *mut CodeStubAssembler); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AddNumberBaselineAssembler {
    pub base: CodeStubAssembler,
}

impl AddNumberBaselineAssembler {
    pub unsafe fn generate_add_number_baseline_impl(this: *mut Self) {
        let lhs = Self::parameter(
            this,
            BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices::Left,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1525_VALUE.p() }),
        );
        let rhs = Self::parameter(
            this,
            BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices::Right,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1525_VALUE.p() }),
        );
        let feedback_offset = Self::unchecked_parameter(
            this,
            BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices::FeedbackOffset,
        );
        CodeStubAssembler::generate_number_binary_op(
            this as *mut CodeStubAssembler,
            Operation::Add,
            lhs,
            rhs,
            feedback_offset,
            builtin::AddAndTryPatchCode,
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { CodeStubAssembler::destroy(this as *mut CodeStubAssembler); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AddSignedSmallBaselineAssembler {
    pub base: CodeStubAssembler,
}

impl AddSignedSmallBaselineAssembler {
    pub unsafe fn generate_add_signed_small_baseline_impl(this: *mut Self) {
        let lhs = Self::parameter(
            this,
            BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices::Left,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_388_VALUE.p() }),
        );
        let rhs = Self::parameter(
            this,
            BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices::Right,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_388_VALUE.p() }),
        );
        let feedback_offset = Self::unchecked_parameter(
            this,
            BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices::FeedbackOffset,
        );
        CodeStubAssembler::generate_smi_binary_op(
            this as *mut CodeStubAssembler,
            Operation::Add,
            lhs,
            rhs,
            feedback_offset,
            builtin::AddAndTryPatchCode,
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { CodeStubAssembler::destroy(this as *mut CodeStubAssembler); }
}

impl Generate {
    pub unsafe fn AddAndTryPatchCode(state: *mut CodeAssemblerState) {
        rt::object!(assembler = AddAndTryPatchCodeAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"AddAndTryPatchCode".as_ptr(),
            c"../../src/builtins/builtins-number-gen.cc".as_ptr(),
            657,
        );
        CodeStubAssembler::emit_builtin_prolog(assembler as *mut CodeStubAssembler, builtin::AddAndTryPatchCode);
        AddAndTryPatchCodeAssembler::generate_add_and_try_patch_code_impl(assembler);
    }

    pub unsafe fn Add_None_Baseline(state: *mut CodeAssemblerState) {
        rt::object!(assembler = AddNoneBaselineAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"Add_None_Baseline".as_ptr(),
            c"../../src/builtins/builtins-number-gen.cc".as_ptr(),
            657,
        );
        CodeStubAssembler::emit_builtin_prolog(assembler as *mut CodeStubAssembler, builtin::Add_None_Baseline);
        AddNoneBaselineAssembler::generate_add_none_baseline_impl(assembler);
    }

    pub unsafe fn Add_Number_Baseline(state: *mut CodeAssemblerState) {
        rt::object!(assembler = AddNumberBaselineAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"Add_Number_Baseline".as_ptr(),
            c"../../src/builtins/builtins-number-gen.cc".as_ptr(),
            657,
        );
        CodeStubAssembler::emit_builtin_prolog(assembler as *mut CodeStubAssembler, builtin::Add_Number_Baseline);
        AddNumberBaselineAssembler::generate_add_number_baseline_impl(assembler);
    }

    pub unsafe fn Add_SignedSmall_Baseline(state: *mut CodeAssemblerState) {
        rt::object!(assembler = AddSignedSmallBaselineAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"Add_SignedSmall_Baseline".as_ptr(),
            c"../../src/builtins/builtins-number-gen.cc".as_ptr(),
            657,
        );
        CodeStubAssembler::emit_builtin_prolog(assembler as *mut CodeStubAssembler, builtin::Add_SignedSmall_Baseline);
        AddSignedSmallBaselineAssembler::generate_add_signed_small_baseline_impl(assembler);
    }
}

impl AddAndTryPatchCodeAssembler {
    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::construct(this as *mut CodeStubAssembler, state);
    }

    #[inline]
    pub unsafe fn parameter(
        this: *mut Self,
        index: BinaryOpAndTryPatchCodeDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Object> {
        CodeAssembler::parameter_object(&raw mut (*this).base.base_code_assembler, index as i32, loc)
    }

    #[inline]
    pub unsafe fn unchecked_parameter<T: Copy>(
        this: *mut Self,
        index: BinaryOpAndTryPatchCodeDescriptorParameterIndices,
    ) -> TNode<T> {
        CodeAssembler::unchecked_parameter::<T>(&raw mut (*this).base.base_code_assembler, index as i32)
    }
}

impl AddNoneBaselineAssembler {
    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::construct(this as *mut CodeStubAssembler, state);
    }

    #[inline]
    pub unsafe fn parameter(
        this: *mut Self,
        index: BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Object> {
        CodeAssembler::parameter_object(&raw mut (*this).base.base_code_assembler, index as i32, loc)
    }

    #[inline]
    pub unsafe fn unchecked_parameter(
        this: *mut Self,
        index: BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices,
    ) -> TNode<UintPtrT> {
        CodeAssembler::unchecked_parameter::<UintPtrT>(&raw mut (*this).base.base_code_assembler, index as i32)
    }
}

impl AddNumberBaselineAssembler {
    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::construct(this as *mut CodeStubAssembler, state);
    }

    #[inline]
    pub unsafe fn parameter(
        this: *mut Self,
        index: BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Object> {
        CodeAssembler::parameter_object(&raw mut (*this).base.base_code_assembler, index as i32, loc)
    }

    #[inline]
    pub unsafe fn unchecked_parameter(
        this: *mut Self,
        index: BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices,
    ) -> TNode<UintPtrT> {
        CodeAssembler::unchecked_parameter::<UintPtrT>(&raw mut (*this).base.base_code_assembler, index as i32)
    }
}

impl AddSignedSmallBaselineAssembler {
    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::construct(this as *mut CodeStubAssembler, state);
    }

    #[inline]
    pub unsafe fn parameter(
        this: *mut Self,
        index: BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Object> {
        CodeAssembler::parameter_object(&raw mut (*this).base.base_code_assembler, index as i32, loc)
    }

    #[inline]
    pub unsafe fn unchecked_parameter(
        this: *mut Self,
        index: BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices,
    ) -> TNode<UintPtrT> {
        CodeAssembler::unchecked_parameter::<UintPtrT>(&raw mut (*this).base.base_code_assembler, index as i32)
    }
}

impl rt::Destroy for AddAndTryPatchCodeAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut AddAndTryPatchCodeAssembler) { AddAndTryPatchCodeAssembler::destroy(this) }
}

impl rt::Destroy for AddNoneBaselineAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut AddNoneBaselineAssembler) { AddNoneBaselineAssembler::destroy(this) }
}

impl rt::Destroy for AddNumberBaselineAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut AddNumberBaselineAssembler) { AddNumberBaselineAssembler::destroy(this) }
}

impl rt::Destroy for AddSignedSmallBaselineAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut AddSignedSmallBaselineAssembler) { AddSignedSmallBaselineAssembler::destroy(this) }
}

impl Generate {
    pub unsafe fn SubtractAndTryPatchCode(state: *mut CodeAssemblerState) {
        rt::object!(assembler = SubtractAndTryPatchCodeAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"SubtractAndTryPatchCode".as_ptr(),
            c"../../src/builtins/builtins-number-gen.cc".as_ptr(),
            658,
        );
        CodeStubAssembler::emit_builtin_prolog(assembler as *mut CodeStubAssembler, builtin::SubtractAndTryPatchCode);
        SubtractAndTryPatchCodeAssembler::generate_subtract_and_try_patch_code_impl(assembler);
    }

    pub unsafe fn Subtract_None_Baseline(state: *mut CodeAssemblerState) {
        rt::object!(assembler = SubtractNoneBaselineAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"Subtract_None_Baseline".as_ptr(),
            c"../../src/builtins/builtins-number-gen.cc".as_ptr(),
            658,
        );
        CodeStubAssembler::emit_builtin_prolog(assembler as *mut CodeStubAssembler, builtin::Subtract_None_Baseline);
        SubtractNoneBaselineAssembler::generate_subtract_none_baseline_impl(assembler);
    }

    pub unsafe fn Subtract_Number_Baseline(state: *mut CodeAssemblerState) {
        rt::object!(assembler = SubtractNumberBaselineAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"Subtract_Number_Baseline".as_ptr(),
            c"../../src/builtins/builtins-number-gen.cc".as_ptr(),
            658,
        );
        CodeStubAssembler::emit_builtin_prolog(assembler as *mut CodeStubAssembler, builtin::Subtract_Number_Baseline);
        SubtractNumberBaselineAssembler::generate_subtract_number_baseline_impl(assembler);
    }

    pub unsafe fn Subtract_SignedSmall_Baseline(state: *mut CodeAssemblerState) {
        rt::object!(assembler = SubtractSignedSmallBaselineAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"Subtract_SignedSmall_Baseline".as_ptr(),
            c"../../src/builtins/builtins-number-gen.cc".as_ptr(),
            658,
        );
        CodeStubAssembler::emit_builtin_prolog(
            assembler as *mut CodeStubAssembler,
            builtin::Subtract_SignedSmall_Baseline,
        );
        SubtractSignedSmallBaselineAssembler::generate_subtract_signed_small_baseline_impl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SubtractAndTryPatchCodeAssembler {
    pub base: CodeStubAssembler,
}

impl SubtractAndTryPatchCodeAssembler {
    pub unsafe fn generate_subtract_and_try_patch_code_impl(this: *mut Self) {
        let lhs = Self::parameter(
            this,
            BinaryOpAndTryPatchCodeDescriptorParameterIndices::Left,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_321_VALUE.p() }),
        );
        let rhs = Self::parameter(
            this,
            BinaryOpAndTryPatchCodeDescriptorParameterIndices::Right,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_321_VALUE.p() }),
        );
        let current_feedback = Self::unchecked_parameter::<Int32T>(
            this,
            BinaryOpAndTryPatchCodeDescriptorParameterIndices::CurrentFeedback,
        );
        let feedback_offset = Self::unchecked_parameter::<UintPtrT>(
            this,
            BinaryOpAndTryPatchCodeDescriptorParameterIndices::FeedbackOffset,
        );
        CodeStubAssembler::generate_binary_op_and_try_patch_code(
            this as *mut CodeStubAssembler,
            Operation::Subtract,
            lhs,
            rhs,
            current_feedback,
            feedback_offset,
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { CodeStubAssembler::destroy(this as *mut CodeStubAssembler); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SubtractNoneBaselineAssembler {
    pub base: CodeStubAssembler,
}

impl SubtractNoneBaselineAssembler {
    pub unsafe fn generate_subtract_none_baseline_impl(this: *mut Self) {
        let lhs = Self::parameter(
            this,
            BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices::Left,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_404_VALUE.p() }),
        );
        let rhs = Self::parameter(
            this,
            BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices::Right,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_404_VALUE.p() }),
        );
        let feedback_offset = Self::unchecked_parameter(
            this,
            BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices::FeedbackOffset,
        );
        CodeAssembler::tail_call_builtin::<Object, Object, Int32T, UintPtrT>(
            &raw mut (*this).base.base_code_assembler,
            builtin::SubtractAndTryPatchCode,
            TNode::<Object>::from_t_node_context(CodeStubAssembler::load_context_from_baseline(
                this as *mut CodeStubAssembler,
            )),
            lhs,
            rhs,
            CodeAssembler::int32_constant(
                &raw mut (*this).base.base_code_assembler,
                BinaryOperationFeedbackTypeIndex::None as i32,
            ),
            feedback_offset,
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { CodeStubAssembler::destroy(this as *mut CodeStubAssembler); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SubtractNumberBaselineAssembler {
    pub base: CodeStubAssembler,
}

impl SubtractNumberBaselineAssembler {
    pub unsafe fn generate_subtract_number_baseline_impl(this: *mut Self) {
        let lhs = Self::parameter(
            this,
            BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices::Left,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1884_VALUE.p() }),
        );
        let rhs = Self::parameter(
            this,
            BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices::Right,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1884_VALUE.p() }),
        );
        let feedback_offset = Self::unchecked_parameter(
            this,
            BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices::FeedbackOffset,
        );
        CodeStubAssembler::generate_number_binary_op(
            this as *mut CodeStubAssembler,
            Operation::Subtract,
            lhs,
            rhs,
            feedback_offset,
            builtin::SubtractAndTryPatchCode,
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { CodeStubAssembler::destroy(this as *mut CodeStubAssembler); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SubtractSignedSmallBaselineAssembler {
    pub base: CodeStubAssembler,
}

impl SubtractSignedSmallBaselineAssembler {
    pub unsafe fn generate_subtract_signed_small_baseline_impl(this: *mut Self) {
        let lhs = Self::parameter(
            this,
            BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices::Left,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1633_VALUE.p() }),
        );
        let rhs = Self::parameter(
            this,
            BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices::Right,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1633_VALUE.p() }),
        );
        let feedback_offset = Self::unchecked_parameter(
            this,
            BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices::FeedbackOffset,
        );
        CodeStubAssembler::generate_smi_binary_op(
            this as *mut CodeStubAssembler,
            Operation::Subtract,
            lhs,
            rhs,
            feedback_offset,
            builtin::SubtractAndTryPatchCode,
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { CodeStubAssembler::destroy(this as *mut CodeStubAssembler); }
}

impl SubtractAndTryPatchCodeAssembler {
    #[inline]
    pub unsafe fn parameter(
        this: *mut Self,
        index: BinaryOpAndTryPatchCodeDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Object> {
        CodeAssembler::parameter_object(&raw mut (*this).base.base_code_assembler, index as i32, loc)
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::construct(this as *mut CodeStubAssembler, state);
    }

    #[inline]
    pub unsafe fn unchecked_parameter<T: Copy>(
        this: *mut Self,
        index: BinaryOpAndTryPatchCodeDescriptorParameterIndices,
    ) -> TNode<T> {
        CodeAssembler::unchecked_parameter::<T>(&raw mut (*this).base.base_code_assembler, index as i32)
    }
}

impl SubtractNoneBaselineAssembler {
    #[inline]
    pub unsafe fn parameter(
        this: *mut Self,
        index: BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices,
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
        index: BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices,
    ) -> TNode<UintPtrT> {
        CodeAssembler::unchecked_parameter::<UintPtrT>(&raw mut (*this).base.base_code_assembler, index as i32)
    }
}

impl SubtractNumberBaselineAssembler {
    #[inline]
    pub unsafe fn parameter(
        this: *mut Self,
        index: BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices,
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
        index: BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices,
    ) -> TNode<UintPtrT> {
        CodeAssembler::unchecked_parameter::<UintPtrT>(&raw mut (*this).base.base_code_assembler, index as i32)
    }
}

impl SubtractSignedSmallBaselineAssembler {
    #[inline]
    pub unsafe fn parameter(
        this: *mut Self,
        index: BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices,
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
        index: BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices,
    ) -> TNode<UintPtrT> {
        CodeAssembler::unchecked_parameter::<UintPtrT>(&raw mut (*this).base.base_code_assembler, index as i32)
    }
}

impl rt::Destroy for SubtractAndTryPatchCodeAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut SubtractAndTryPatchCodeAssembler) { SubtractAndTryPatchCodeAssembler::destroy(this) }
}

impl rt::Destroy for SubtractNoneBaselineAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut SubtractNoneBaselineAssembler) { SubtractNoneBaselineAssembler::destroy(this) }
}

impl rt::Destroy for SubtractNumberBaselineAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut SubtractNumberBaselineAssembler) { SubtractNumberBaselineAssembler::destroy(this) }
}

impl rt::Destroy for SubtractSignedSmallBaselineAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut SubtractSignedSmallBaselineAssembler) {
        SubtractSignedSmallBaselineAssembler::destroy(this)
    }
}

impl Generate {
    pub unsafe fn MultiplyAndTryPatchCode(state: *mut CodeAssemblerState) {
        rt::object!(assembler = MultiplyAndTryPatchCodeAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"MultiplyAndTryPatchCode".as_ptr(),
            c"../../src/builtins/builtins-number-gen.cc".as_ptr(),
            659,
        );
        CodeStubAssembler::emit_builtin_prolog(assembler as *mut CodeStubAssembler, builtin::MultiplyAndTryPatchCode);
        MultiplyAndTryPatchCodeAssembler::generate_multiply_and_try_patch_code_impl(assembler);
    }

    pub unsafe fn Multiply_None_Baseline(state: *mut CodeAssemblerState) {
        rt::object!(assembler = MultiplyNoneBaselineAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"Multiply_None_Baseline".as_ptr(),
            c"../../src/builtins/builtins-number-gen.cc".as_ptr(),
            659,
        );
        CodeStubAssembler::emit_builtin_prolog(assembler as *mut CodeStubAssembler, builtin::Multiply_None_Baseline);
        MultiplyNoneBaselineAssembler::generate_multiply_none_baseline_impl(assembler);
    }

    pub unsafe fn Multiply_Number_Baseline(state: *mut CodeAssemblerState) {
        rt::object!(assembler = MultiplyNumberBaselineAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"Multiply_Number_Baseline".as_ptr(),
            c"../../src/builtins/builtins-number-gen.cc".as_ptr(),
            659,
        );
        CodeStubAssembler::emit_builtin_prolog(assembler as *mut CodeStubAssembler, builtin::Multiply_Number_Baseline);
        MultiplyNumberBaselineAssembler::generate_multiply_number_baseline_impl(assembler);
    }

    pub unsafe fn Multiply_SignedSmall_Baseline(state: *mut CodeAssemblerState) {
        rt::object!(assembler = MultiplySignedSmallBaselineAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"Multiply_SignedSmall_Baseline".as_ptr(),
            c"../../src/builtins/builtins-number-gen.cc".as_ptr(),
            659,
        );
        CodeStubAssembler::emit_builtin_prolog(
            assembler as *mut CodeStubAssembler,
            builtin::Multiply_SignedSmall_Baseline,
        );
        MultiplySignedSmallBaselineAssembler::generate_multiply_signed_small_baseline_impl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MultiplyAndTryPatchCodeAssembler {
    pub base: CodeStubAssembler,
}

impl MultiplyAndTryPatchCodeAssembler {
    pub unsafe fn generate_multiply_and_try_patch_code_impl(this: *mut Self) {
        let lhs = Self::parameter(
            this,
            BinaryOpAndTryPatchCodeDescriptorParameterIndices::Left,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1371_VALUE.p() }),
        );
        let rhs = Self::parameter(
            this,
            BinaryOpAndTryPatchCodeDescriptorParameterIndices::Right,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1371_VALUE.p() }),
        );
        let current_feedback = Self::unchecked_parameter::<Int32T>(
            this,
            BinaryOpAndTryPatchCodeDescriptorParameterIndices::CurrentFeedback,
        );
        let feedback_offset = Self::unchecked_parameter::<UintPtrT>(
            this,
            BinaryOpAndTryPatchCodeDescriptorParameterIndices::FeedbackOffset,
        );
        CodeStubAssembler::generate_binary_op_and_try_patch_code(
            this as *mut CodeStubAssembler,
            Operation::Multiply,
            lhs,
            rhs,
            current_feedback,
            feedback_offset,
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { CodeStubAssembler::destroy(this as *mut CodeStubAssembler); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MultiplyNoneBaselineAssembler {
    pub base: CodeStubAssembler,
}

impl MultiplyNoneBaselineAssembler {
    pub unsafe fn generate_multiply_none_baseline_impl(this: *mut Self) {
        let lhs = Self::parameter(
            this,
            BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices::Left,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1256_VALUE.p() }),
        );
        let rhs = Self::parameter(
            this,
            BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices::Right,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1256_VALUE.p() }),
        );
        let feedback_offset = Self::unchecked_parameter(
            this,
            BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices::FeedbackOffset,
        );
        CodeAssembler::tail_call_builtin::<Object, Object, Int32T, UintPtrT>(
            &raw mut (*this).base.base_code_assembler,
            builtin::MultiplyAndTryPatchCode,
            TNode::<Object>::from_t_node_context(CodeStubAssembler::load_context_from_baseline(
                this as *mut CodeStubAssembler,
            )),
            lhs,
            rhs,
            CodeAssembler::int32_constant(
                &raw mut (*this).base.base_code_assembler,
                BinaryOperationFeedbackTypeIndex::None as i32,
            ),
            feedback_offset,
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { CodeStubAssembler::destroy(this as *mut CodeStubAssembler); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MultiplyNumberBaselineAssembler {
    pub base: CodeStubAssembler,
}

impl MultiplyNumberBaselineAssembler {
    pub unsafe fn generate_multiply_number_baseline_impl(this: *mut Self) {
        let lhs = Self::parameter(
            this,
            BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices::Left,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_793_VALUE.p() }),
        );
        let rhs = Self::parameter(
            this,
            BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices::Right,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_793_VALUE.p() }),
        );
        let feedback_offset = Self::unchecked_parameter(
            this,
            BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices::FeedbackOffset,
        );
        CodeStubAssembler::generate_number_binary_op(
            this as *mut CodeStubAssembler,
            Operation::Multiply,
            lhs,
            rhs,
            feedback_offset,
            builtin::MultiplyAndTryPatchCode,
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { CodeStubAssembler::destroy(this as *mut CodeStubAssembler); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MultiplySignedSmallBaselineAssembler {
    pub base: CodeStubAssembler,
}

impl MultiplySignedSmallBaselineAssembler {
    pub unsafe fn generate_multiply_signed_small_baseline_impl(this: *mut Self) {
        let lhs = Self::parameter(
            this,
            BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices::Left,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1170_VALUE.p() }),
        );
        let rhs = Self::parameter(
            this,
            BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices::Right,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1170_VALUE.p() }),
        );
        let feedback_offset = Self::unchecked_parameter(
            this,
            BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices::FeedbackOffset,
        );
        CodeStubAssembler::generate_smi_binary_op(
            this as *mut CodeStubAssembler,
            Operation::Multiply,
            lhs,
            rhs,
            feedback_offset,
            builtin::MultiplyAndTryPatchCode,
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { CodeStubAssembler::destroy(this as *mut CodeStubAssembler); }
}

impl MultiplyAndTryPatchCodeAssembler {
    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::construct(this as *mut CodeStubAssembler, state);
    }

    #[inline]
    pub unsafe fn parameter(
        this: *mut Self,
        index: BinaryOpAndTryPatchCodeDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Object> {
        CodeAssembler::parameter_object(&raw mut (*this).base.base_code_assembler, index as i32, loc)
    }

    #[inline]
    pub unsafe fn unchecked_parameter<T: Copy>(
        this: *mut Self,
        index: BinaryOpAndTryPatchCodeDescriptorParameterIndices,
    ) -> TNode<T> {
        CodeAssembler::unchecked_parameter::<T>(&raw mut (*this).base.base_code_assembler, index as i32)
    }
}

impl MultiplyNoneBaselineAssembler {
    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::construct(this as *mut CodeStubAssembler, state);
    }

    #[inline]
    pub unsafe fn parameter(
        this: *mut Self,
        index: BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Object> {
        CodeAssembler::parameter_object(&raw mut (*this).base.base_code_assembler, index as i32, loc)
    }

    #[inline]
    pub unsafe fn unchecked_parameter(
        this: *mut Self,
        index: BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices,
    ) -> TNode<UintPtrT> {
        CodeAssembler::unchecked_parameter::<UintPtrT>(&raw mut (*this).base.base_code_assembler, index as i32)
    }
}

impl MultiplyNumberBaselineAssembler {
    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::construct(this as *mut CodeStubAssembler, state);
    }

    #[inline]
    pub unsafe fn parameter(
        this: *mut Self,
        index: BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Object> {
        CodeAssembler::parameter_object(&raw mut (*this).base.base_code_assembler, index as i32, loc)
    }

    #[inline]
    pub unsafe fn unchecked_parameter(
        this: *mut Self,
        index: BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices,
    ) -> TNode<UintPtrT> {
        CodeAssembler::unchecked_parameter::<UintPtrT>(&raw mut (*this).base.base_code_assembler, index as i32)
    }
}

impl MultiplySignedSmallBaselineAssembler {
    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::construct(this as *mut CodeStubAssembler, state);
    }

    #[inline]
    pub unsafe fn parameter(
        this: *mut Self,
        index: BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Object> {
        CodeAssembler::parameter_object(&raw mut (*this).base.base_code_assembler, index as i32, loc)
    }

    #[inline]
    pub unsafe fn unchecked_parameter(
        this: *mut Self,
        index: BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices,
    ) -> TNode<UintPtrT> {
        CodeAssembler::unchecked_parameter::<UintPtrT>(&raw mut (*this).base.base_code_assembler, index as i32)
    }
}

impl rt::Destroy for MultiplyAndTryPatchCodeAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut MultiplyAndTryPatchCodeAssembler) { MultiplyAndTryPatchCodeAssembler::destroy(this) }
}

impl rt::Destroy for MultiplyNoneBaselineAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut MultiplyNoneBaselineAssembler) { MultiplyNoneBaselineAssembler::destroy(this) }
}

impl rt::Destroy for MultiplyNumberBaselineAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut MultiplyNumberBaselineAssembler) { MultiplyNumberBaselineAssembler::destroy(this) }
}

impl rt::Destroy for MultiplySignedSmallBaselineAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut MultiplySignedSmallBaselineAssembler) {
        MultiplySignedSmallBaselineAssembler::destroy(this)
    }
}

impl Generate {
    pub unsafe fn DivideAndTryPatchCode(state: *mut CodeAssemblerState) {
        rt::object!(assembler = DivideAndTryPatchCodeAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"DivideAndTryPatchCode".as_ptr(),
            c"../../src/builtins/builtins-number-gen.cc".as_ptr(),
            660,
        );
        CodeStubAssembler::emit_builtin_prolog(assembler as *mut CodeStubAssembler, builtin::DivideAndTryPatchCode);
        DivideAndTryPatchCodeAssembler::generate_divide_and_try_patch_code_impl(assembler);
    }

    pub unsafe fn Divide_None_Baseline(state: *mut CodeAssemblerState) {
        rt::object!(assembler = DivideNoneBaselineAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"Divide_None_Baseline".as_ptr(),
            c"../../src/builtins/builtins-number-gen.cc".as_ptr(),
            660,
        );
        CodeStubAssembler::emit_builtin_prolog(assembler as *mut CodeStubAssembler, builtin::Divide_None_Baseline);
        DivideNoneBaselineAssembler::generate_divide_none_baseline_impl(assembler);
    }

    pub unsafe fn Divide_Number_Baseline(state: *mut CodeAssemblerState) {
        rt::object!(assembler = DivideNumberBaselineAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"Divide_Number_Baseline".as_ptr(),
            c"../../src/builtins/builtins-number-gen.cc".as_ptr(),
            660,
        );
        CodeStubAssembler::emit_builtin_prolog(assembler as *mut CodeStubAssembler, builtin::Divide_Number_Baseline);
        DivideNumberBaselineAssembler::generate_divide_number_baseline_impl(assembler);
    }

    pub unsafe fn Divide_SignedSmall_Baseline(state: *mut CodeAssemblerState) {
        rt::object!(assembler = DivideSignedSmallBaselineAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"Divide_SignedSmall_Baseline".as_ptr(),
            c"../../src/builtins/builtins-number-gen.cc".as_ptr(),
            660,
        );
        CodeStubAssembler::emit_builtin_prolog(
            assembler as *mut CodeStubAssembler,
            builtin::Divide_SignedSmall_Baseline,
        );
        DivideSignedSmallBaselineAssembler::generate_divide_signed_small_baseline_impl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DivideAndTryPatchCodeAssembler {
    pub base: CodeStubAssembler,
}

impl DivideAndTryPatchCodeAssembler {
    pub unsafe fn generate_divide_and_try_patch_code_impl(this: *mut Self) {
        let lhs = Self::parameter(
            this,
            BinaryOpAndTryPatchCodeDescriptorParameterIndices::Left,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_505_VALUE.p() }),
        );
        let rhs = Self::parameter(
            this,
            BinaryOpAndTryPatchCodeDescriptorParameterIndices::Right,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_505_VALUE.p() }),
        );
        let current_feedback = Self::unchecked_parameter::<Int32T>(
            this,
            BinaryOpAndTryPatchCodeDescriptorParameterIndices::CurrentFeedback,
        );
        let feedback_offset = Self::unchecked_parameter::<UintPtrT>(
            this,
            BinaryOpAndTryPatchCodeDescriptorParameterIndices::FeedbackOffset,
        );
        CodeStubAssembler::generate_binary_op_and_try_patch_code(
            this as *mut CodeStubAssembler,
            Operation::Divide,
            lhs,
            rhs,
            current_feedback,
            feedback_offset,
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { CodeStubAssembler::destroy(this as *mut CodeStubAssembler); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DivideNoneBaselineAssembler {
    pub base: CodeStubAssembler,
}

impl DivideNoneBaselineAssembler {
    pub unsafe fn generate_divide_none_baseline_impl(this: *mut Self) {
        let lhs = Self::parameter(
            this,
            BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices::Left,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1472_VALUE.p() }),
        );
        let rhs = Self::parameter(
            this,
            BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices::Right,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1472_VALUE.p() }),
        );
        let feedback_offset = Self::unchecked_parameter(
            this,
            BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices::FeedbackOffset,
        );
        CodeAssembler::tail_call_builtin::<Object, Object, Int32T, UintPtrT>(
            &raw mut (*this).base.base_code_assembler,
            builtin::DivideAndTryPatchCode,
            TNode::<Object>::from_t_node_context(CodeStubAssembler::load_context_from_baseline(
                this as *mut CodeStubAssembler,
            )),
            lhs,
            rhs,
            CodeAssembler::int32_constant(
                &raw mut (*this).base.base_code_assembler,
                BinaryOperationFeedbackTypeIndex::None as i32,
            ),
            feedback_offset,
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { CodeStubAssembler::destroy(this as *mut CodeStubAssembler); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DivideNumberBaselineAssembler {
    pub base: CodeStubAssembler,
}

impl DivideNumberBaselineAssembler {
    pub unsafe fn generate_divide_number_baseline_impl(this: *mut Self) {
        let lhs = Self::parameter(
            this,
            BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices::Left,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_413_VALUE.p() }),
        );
        let rhs = Self::parameter(
            this,
            BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices::Right,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_413_VALUE.p() }),
        );
        let feedback_offset = Self::unchecked_parameter(
            this,
            BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices::FeedbackOffset,
        );
        CodeStubAssembler::generate_number_binary_op(
            this as *mut CodeStubAssembler,
            Operation::Divide,
            lhs,
            rhs,
            feedback_offset,
            builtin::DivideAndTryPatchCode,
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { CodeStubAssembler::destroy(this as *mut CodeStubAssembler); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DivideSignedSmallBaselineAssembler {
    pub base: CodeStubAssembler,
}

impl DivideSignedSmallBaselineAssembler {
    pub unsafe fn generate_divide_signed_small_baseline_impl(this: *mut Self) {
        let lhs = Self::parameter(
            this,
            BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices::Left,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1316_VALUE.p() }),
        );
        let rhs = Self::parameter(
            this,
            BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices::Right,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1316_VALUE.p() }),
        );
        let feedback_offset = Self::unchecked_parameter(
            this,
            BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices::FeedbackOffset,
        );
        CodeStubAssembler::generate_smi_binary_op(
            this as *mut CodeStubAssembler,
            Operation::Divide,
            lhs,
            rhs,
            feedback_offset,
            builtin::DivideAndTryPatchCode,
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { CodeStubAssembler::destroy(this as *mut CodeStubAssembler); }
}

impl DivideAndTryPatchCodeAssembler {
    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::construct(this as *mut CodeStubAssembler, state);
    }

    #[inline]
    pub unsafe fn parameter(
        this: *mut Self,
        index: BinaryOpAndTryPatchCodeDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Object> {
        CodeAssembler::parameter_object(&raw mut (*this).base.base_code_assembler, index as i32, loc)
    }

    #[inline]
    pub unsafe fn unchecked_parameter<T: Copy>(
        this: *mut Self,
        index: BinaryOpAndTryPatchCodeDescriptorParameterIndices,
    ) -> TNode<T> {
        CodeAssembler::unchecked_parameter::<T>(&raw mut (*this).base.base_code_assembler, index as i32)
    }
}

impl DivideNoneBaselineAssembler {
    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::construct(this as *mut CodeStubAssembler, state);
    }

    #[inline]
    pub unsafe fn parameter(
        this: *mut Self,
        index: BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Object> {
        CodeAssembler::parameter_object(&raw mut (*this).base.base_code_assembler, index as i32, loc)
    }

    #[inline]
    pub unsafe fn unchecked_parameter(
        this: *mut Self,
        index: BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices,
    ) -> TNode<UintPtrT> {
        CodeAssembler::unchecked_parameter::<UintPtrT>(&raw mut (*this).base.base_code_assembler, index as i32)
    }
}

impl DivideNumberBaselineAssembler {
    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::construct(this as *mut CodeStubAssembler, state);
    }

    #[inline]
    pub unsafe fn parameter(
        this: *mut Self,
        index: BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Object> {
        CodeAssembler::parameter_object(&raw mut (*this).base.base_code_assembler, index as i32, loc)
    }

    #[inline]
    pub unsafe fn unchecked_parameter(
        this: *mut Self,
        index: BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices,
    ) -> TNode<UintPtrT> {
        CodeAssembler::unchecked_parameter::<UintPtrT>(&raw mut (*this).base.base_code_assembler, index as i32)
    }
}

impl DivideSignedSmallBaselineAssembler {
    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::construct(this as *mut CodeStubAssembler, state);
    }

    #[inline]
    pub unsafe fn parameter(
        this: *mut Self,
        index: BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Object> {
        CodeAssembler::parameter_object(&raw mut (*this).base.base_code_assembler, index as i32, loc)
    }

    #[inline]
    pub unsafe fn unchecked_parameter(
        this: *mut Self,
        index: BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices,
    ) -> TNode<UintPtrT> {
        CodeAssembler::unchecked_parameter::<UintPtrT>(&raw mut (*this).base.base_code_assembler, index as i32)
    }
}

impl rt::Destroy for DivideAndTryPatchCodeAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut DivideAndTryPatchCodeAssembler) { DivideAndTryPatchCodeAssembler::destroy(this) }
}

impl rt::Destroy for DivideNoneBaselineAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut DivideNoneBaselineAssembler) { DivideNoneBaselineAssembler::destroy(this) }
}

impl rt::Destroy for DivideNumberBaselineAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut DivideNumberBaselineAssembler) { DivideNumberBaselineAssembler::destroy(this) }
}

impl rt::Destroy for DivideSignedSmallBaselineAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut DivideSignedSmallBaselineAssembler) {
        DivideSignedSmallBaselineAssembler::destroy(this)
    }
}

impl Generate {
    pub unsafe fn ModulusAndTryPatchCode(state: *mut CodeAssemblerState) {
        rt::object!(assembler = ModulusAndTryPatchCodeAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"ModulusAndTryPatchCode".as_ptr(),
            c"../../src/builtins/builtins-number-gen.cc".as_ptr(),
            661,
        );
        CodeStubAssembler::emit_builtin_prolog(assembler as *mut CodeStubAssembler, builtin::ModulusAndTryPatchCode);
        ModulusAndTryPatchCodeAssembler::generate_modulus_and_try_patch_code_impl(assembler);
    }

    pub unsafe fn Modulus_None_Baseline(state: *mut CodeAssemblerState) {
        rt::object!(assembler = ModulusNoneBaselineAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"Modulus_None_Baseline".as_ptr(),
            c"../../src/builtins/builtins-number-gen.cc".as_ptr(),
            661,
        );
        CodeStubAssembler::emit_builtin_prolog(assembler as *mut CodeStubAssembler, builtin::Modulus_None_Baseline);
        ModulusNoneBaselineAssembler::generate_modulus_none_baseline_impl(assembler);
    }

    pub unsafe fn Modulus_Number_Baseline(state: *mut CodeAssemblerState) {
        rt::object!(assembler = ModulusNumberBaselineAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"Modulus_Number_Baseline".as_ptr(),
            c"../../src/builtins/builtins-number-gen.cc".as_ptr(),
            661,
        );
        CodeStubAssembler::emit_builtin_prolog(assembler as *mut CodeStubAssembler, builtin::Modulus_Number_Baseline);
        ModulusNumberBaselineAssembler::generate_modulus_number_baseline_impl(assembler);
    }

    pub unsafe fn Modulus_SignedSmall_Baseline(state: *mut CodeAssemblerState) {
        rt::object!(assembler = ModulusSignedSmallBaselineAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"Modulus_SignedSmall_Baseline".as_ptr(),
            c"../../src/builtins/builtins-number-gen.cc".as_ptr(),
            661,
        );
        CodeStubAssembler::emit_builtin_prolog(
            assembler as *mut CodeStubAssembler,
            builtin::Modulus_SignedSmall_Baseline,
        );
        ModulusSignedSmallBaselineAssembler::generate_modulus_signed_small_baseline_impl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ModulusAndTryPatchCodeAssembler {
    pub base: CodeStubAssembler,
}

impl ModulusAndTryPatchCodeAssembler {
    pub unsafe fn generate_modulus_and_try_patch_code_impl(this: *mut Self) {
        let lhs = Self::parameter(
            this,
            BinaryOpAndTryPatchCodeDescriptorParameterIndices::Left,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_267_VALUE.p() }),
        );
        let rhs = Self::parameter(
            this,
            BinaryOpAndTryPatchCodeDescriptorParameterIndices::Right,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_267_VALUE.p() }),
        );
        let current_feedback = Self::unchecked_parameter::<Int32T>(
            this,
            BinaryOpAndTryPatchCodeDescriptorParameterIndices::CurrentFeedback,
        );
        let feedback_offset = Self::unchecked_parameter::<UintPtrT>(
            this,
            BinaryOpAndTryPatchCodeDescriptorParameterIndices::FeedbackOffset,
        );
        CodeStubAssembler::generate_binary_op_and_try_patch_code(
            this as *mut CodeStubAssembler,
            Operation::Modulus,
            lhs,
            rhs,
            current_feedback,
            feedback_offset,
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { CodeStubAssembler::destroy(this as *mut CodeStubAssembler); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ModulusNoneBaselineAssembler {
    pub base: CodeStubAssembler,
}

impl ModulusNoneBaselineAssembler {
    pub unsafe fn generate_modulus_none_baseline_impl(this: *mut Self) {
        let lhs = Self::parameter(
            this,
            BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices::Left,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_247_VALUE.p() }),
        );
        let rhs = Self::parameter(
            this,
            BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices::Right,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_247_VALUE.p() }),
        );
        let feedback_offset = Self::unchecked_parameter(
            this,
            BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices::FeedbackOffset,
        );
        CodeAssembler::tail_call_builtin::<Object, Object, Int32T, UintPtrT>(
            &raw mut (*this).base.base_code_assembler,
            builtin::ModulusAndTryPatchCode,
            TNode::<Object>::from_t_node_context(CodeStubAssembler::load_context_from_baseline(
                this as *mut CodeStubAssembler,
            )),
            lhs,
            rhs,
            CodeAssembler::int32_constant(
                &raw mut (*this).base.base_code_assembler,
                BinaryOperationFeedbackTypeIndex::None as i32,
            ),
            feedback_offset,
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { CodeStubAssembler::destroy(this as *mut CodeStubAssembler); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ModulusNumberBaselineAssembler {
    pub base: CodeStubAssembler,
}

impl ModulusNumberBaselineAssembler {
    pub unsafe fn generate_modulus_number_baseline_impl(this: *mut Self) {
        let lhs = Self::parameter(
            this,
            BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices::Left,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1317_VALUE.p() }),
        );
        let rhs = Self::parameter(
            this,
            BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices::Right,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1317_VALUE.p() }),
        );
        let feedback_offset = Self::unchecked_parameter(
            this,
            BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices::FeedbackOffset,
        );
        CodeStubAssembler::generate_number_binary_op(
            this as *mut CodeStubAssembler,
            Operation::Modulus,
            lhs,
            rhs,
            feedback_offset,
            builtin::ModulusAndTryPatchCode,
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { CodeStubAssembler::destroy(this as *mut CodeStubAssembler); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ModulusSignedSmallBaselineAssembler {
    pub base: CodeStubAssembler,
}

impl ModulusSignedSmallBaselineAssembler {
    pub unsafe fn generate_modulus_signed_small_baseline_impl(this: *mut Self) {
        let lhs = Self::parameter(
            this,
            BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices::Left,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_378_VALUE.p() }),
        );
        let rhs = Self::parameter(
            this,
            BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices::Right,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_378_VALUE.p() }),
        );
        let feedback_offset = Self::unchecked_parameter(
            this,
            BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices::FeedbackOffset,
        );
        CodeStubAssembler::generate_smi_binary_op(
            this as *mut CodeStubAssembler,
            Operation::Modulus,
            lhs,
            rhs,
            feedback_offset,
            builtin::ModulusAndTryPatchCode,
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { CodeStubAssembler::destroy(this as *mut CodeStubAssembler); }
}

impl ModulusAndTryPatchCodeAssembler {
    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::construct(this as *mut CodeStubAssembler, state);
    }

    #[inline]
    pub unsafe fn parameter(
        this: *mut Self,
        index: BinaryOpAndTryPatchCodeDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Object> {
        CodeAssembler::parameter_object(&raw mut (*this).base.base_code_assembler, index as i32, loc)
    }

    #[inline]
    pub unsafe fn unchecked_parameter<T: Copy>(
        this: *mut Self,
        index: BinaryOpAndTryPatchCodeDescriptorParameterIndices,
    ) -> TNode<T> {
        CodeAssembler::unchecked_parameter::<T>(&raw mut (*this).base.base_code_assembler, index as i32)
    }
}

impl ModulusNoneBaselineAssembler {
    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::construct(this as *mut CodeStubAssembler, state);
    }

    #[inline]
    pub unsafe fn parameter(
        this: *mut Self,
        index: BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Object> {
        CodeAssembler::parameter_object(&raw mut (*this).base.base_code_assembler, index as i32, loc)
    }

    #[inline]
    pub unsafe fn unchecked_parameter(
        this: *mut Self,
        index: BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices,
    ) -> TNode<UintPtrT> {
        CodeAssembler::unchecked_parameter::<UintPtrT>(&raw mut (*this).base.base_code_assembler, index as i32)
    }
}

impl ModulusNumberBaselineAssembler {
    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::construct(this as *mut CodeStubAssembler, state);
    }

    #[inline]
    pub unsafe fn parameter(
        this: *mut Self,
        index: BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Object> {
        CodeAssembler::parameter_object(&raw mut (*this).base.base_code_assembler, index as i32, loc)
    }

    #[inline]
    pub unsafe fn unchecked_parameter(
        this: *mut Self,
        index: BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices,
    ) -> TNode<UintPtrT> {
        CodeAssembler::unchecked_parameter::<UintPtrT>(&raw mut (*this).base.base_code_assembler, index as i32)
    }
}

impl ModulusSignedSmallBaselineAssembler {
    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::construct(this as *mut CodeStubAssembler, state);
    }

    #[inline]
    pub unsafe fn parameter(
        this: *mut Self,
        index: BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Object> {
        CodeAssembler::parameter_object(&raw mut (*this).base.base_code_assembler, index as i32, loc)
    }

    #[inline]
    pub unsafe fn unchecked_parameter(
        this: *mut Self,
        index: BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices,
    ) -> TNode<UintPtrT> {
        CodeAssembler::unchecked_parameter::<UintPtrT>(&raw mut (*this).base.base_code_assembler, index as i32)
    }
}

impl rt::Destroy for ModulusAndTryPatchCodeAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ModulusAndTryPatchCodeAssembler) { ModulusAndTryPatchCodeAssembler::destroy(this) }
}

impl rt::Destroy for ModulusNoneBaselineAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ModulusNoneBaselineAssembler) { ModulusNoneBaselineAssembler::destroy(this) }
}

impl rt::Destroy for ModulusNumberBaselineAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ModulusNumberBaselineAssembler) { ModulusNumberBaselineAssembler::destroy(this) }
}

impl rt::Destroy for ModulusSignedSmallBaselineAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ModulusSignedSmallBaselineAssembler) {
        ModulusSignedSmallBaselineAssembler::destroy(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AddStringBaselineAssembler {
    pub base: CodeStubAssembler,
}

impl AddStringBaselineAssembler {
    pub unsafe fn generate_add_string_baseline_impl(this: *mut Self) {
        let lhs = Self::parameter(
            this,
            BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices::Left,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1499_VALUE.p() }),
        );
        let rhs = Self::parameter(
            this,
            BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices::Right,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1078_VALUE.p() }),
        );
        let feedback_offset = Self::unchecked_parameter(
            this,
            BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices::FeedbackOffset,
        );
        CodeStubAssembler::generate_string_add(this as *mut CodeStubAssembler, lhs, rhs, feedback_offset);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { CodeStubAssembler::destroy(this as *mut CodeStubAssembler); }
}

impl Generate {
    pub unsafe fn Add_String_Baseline(state: *mut CodeAssemblerState) {
        rt::object!(assembler = AddStringBaselineAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"Add_String_Baseline".as_ptr(),
            c"../../src/builtins/builtins-number-gen.cc".as_ptr(),
            664,
        );
        CodeStubAssembler::emit_builtin_prolog(assembler as *mut CodeStubAssembler, builtin::Add_String_Baseline);
        AddStringBaselineAssembler::generate_add_string_baseline_impl(assembler);
    }
}

impl AddStringBaselineAssembler {
    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::construct(this as *mut CodeStubAssembler, state);
    }

    #[inline]
    pub unsafe fn parameter(
        this: *mut Self,
        index: BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Object> {
        CodeAssembler::parameter_object(&raw mut (*this).base.base_code_assembler, index as i32, loc)
    }

    #[inline]
    pub unsafe fn unchecked_parameter(
        this: *mut Self,
        index: BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices,
    ) -> TNode<UintPtrT> {
        CodeAssembler::unchecked_parameter::<UintPtrT>(&raw mut (*this).base.base_code_assembler, index as i32)
    }
}

impl rt::Destroy for AddStringBaselineAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut AddStringBaselineAssembler) { AddStringBaselineAssembler::destroy(this) }
}

impl Generate {
    pub unsafe fn ExponentiateAndTryPatchCode(state: *mut CodeAssemblerState) {
        rt::object!(assembler = ExponentiateAndTryPatchCodeAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"ExponentiateAndTryPatchCode".as_ptr(),
            c"../../src/builtins/builtins-number-gen.cc".as_ptr(),
            672,
        );
        CodeStubAssembler::emit_builtin_prolog(
            assembler as *mut CodeStubAssembler,
            builtin::ExponentiateAndTryPatchCode,
        );
        ExponentiateAndTryPatchCodeAssembler::generate_exponentiate_and_try_patch_code_impl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExponentiateAndTryPatchCodeAssembler {
    pub base: CodeStubAssembler,
}

impl ExponentiateAndTryPatchCodeAssembler {
    pub unsafe fn generate_exponentiate_and_try_patch_code_impl(this: *mut Self) {
        let lhs = Self::parameter(
            this,
            BinaryOpAndTryPatchCodeDescriptorParameterIndices::Left,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1605_VALUE.p() }),
        );
        let rhs = Self::parameter(
            this,
            BinaryOpAndTryPatchCodeDescriptorParameterIndices::Right,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1715_VALUE.p() }),
        );
        let current_feedback = Self::unchecked_parameter::<Int32T>(
            this,
            BinaryOpAndTryPatchCodeDescriptorParameterIndices::CurrentFeedback,
        );
        let feedback_offset = Self::unchecked_parameter::<UintPtrT>(
            this,
            BinaryOpAndTryPatchCodeDescriptorParameterIndices::FeedbackOffset,
        );
        CodeStubAssembler::generate_binary_op_and_try_patch_code(
            this as *mut CodeStubAssembler,
            Operation::Exponentiate,
            lhs,
            rhs,
            current_feedback,
            feedback_offset,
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
        index: BinaryOpAndTryPatchCodeDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Object> {
        CodeAssembler::parameter_object(&raw mut (*this).base.base_code_assembler, index as i32, loc)
    }

    #[inline]
    pub unsafe fn unchecked_parameter<T: Copy>(
        this: *mut Self,
        index: BinaryOpAndTryPatchCodeDescriptorParameterIndices,
    ) -> TNode<T> {
        CodeAssembler::unchecked_parameter::<T>(&raw mut (*this).base.base_code_assembler, index as i32)
    }
}

impl rt::Destroy for ExponentiateAndTryPatchCodeAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ExponentiateAndTryPatchCodeAssembler) {
        ExponentiateAndTryPatchCodeAssembler::destroy(this)
    }
}

impl Generate {
    pub unsafe fn Exponentiate_None_Baseline(state: *mut CodeAssemblerState) {
        rt::object!(assembler = ExponentiateNoneBaselineAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"Exponentiate_None_Baseline".as_ptr(),
            c"../../src/builtins/builtins-number-gen.cc".as_ptr(),
            683,
        );
        CodeStubAssembler::emit_builtin_prolog(
            assembler as *mut CodeStubAssembler,
            builtin::Exponentiate_None_Baseline,
        );
        ExponentiateNoneBaselineAssembler::generate_exponentiate_none_baseline_impl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExponentiateNoneBaselineAssembler {
    pub base: CodeStubAssembler,
}

impl ExponentiateNoneBaselineAssembler {
    pub unsafe fn generate_exponentiate_none_baseline_impl(this: *mut Self) {
        let lhs = Self::parameter(
            this,
            BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices::Left,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1477_VALUE.p() }),
        );
        let rhs = Self::parameter(
            this,
            BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices::Right,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1654_VALUE.p() }),
        );
        let feedback_offset = Self::unchecked_parameter(
            this,
            BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices::FeedbackOffset,
        );
        CodeAssembler::tail_call_builtin::<Object, Object, Int32T, UintPtrT>(
            &raw mut (*this).base.base_code_assembler,
            builtin::ExponentiateAndTryPatchCode,
            TNode::<Object>::from_t_node_context(CodeStubAssembler::load_context_from_baseline(
                this as *mut CodeStubAssembler,
            )),
            lhs,
            rhs,
            CodeAssembler::int32_constant(
                &raw mut (*this).base.base_code_assembler,
                BinaryOperationFeedbackTypeIndex::None as i32,
            ),
            feedback_offset,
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
        index: BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Object> {
        CodeAssembler::parameter_object(&raw mut (*this).base.base_code_assembler, index as i32, loc)
    }

    #[inline]
    pub unsafe fn unchecked_parameter(
        this: *mut Self,
        index: BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices,
    ) -> TNode<UintPtrT> {
        CodeAssembler::unchecked_parameter::<UintPtrT>(&raw mut (*this).base.base_code_assembler, index as i32)
    }
}

impl rt::Destroy for ExponentiateNoneBaselineAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ExponentiateNoneBaselineAssembler) { ExponentiateNoneBaselineAssembler::destroy(this) }
}

impl Generate {
    pub unsafe fn Exponentiate_Number_Baseline(state: *mut CodeAssemblerState) {
        rt::object!(assembler = ExponentiateNumberBaselineAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"Exponentiate_Number_Baseline".as_ptr(),
            c"../../src/builtins/builtins-number-gen.cc".as_ptr(),
            695,
        );
        CodeStubAssembler::emit_builtin_prolog(
            assembler as *mut CodeStubAssembler,
            builtin::Exponentiate_Number_Baseline,
        );
        ExponentiateNumberBaselineAssembler::generate_exponentiate_number_baseline_impl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExponentiateNumberBaselineAssembler {
    pub base: CodeStubAssembler,
}

impl ExponentiateNumberBaselineAssembler {
    pub unsafe fn generate_exponentiate_number_baseline_impl(this: *mut Self) {
        let lhs = Self::parameter(
            this,
            BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices::Left,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_529_VALUE.p() }),
        );
        let rhs = Self::parameter(
            this,
            BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices::Right,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_261_VALUE.p() }),
        );
        let feedback_offset = Self::unchecked_parameter(
            this,
            BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices::FeedbackOffset,
        );
        CodeStubAssembler::generate_number_binary_op(
            this as *mut CodeStubAssembler,
            Operation::Exponentiate,
            lhs,
            rhs,
            feedback_offset,
            builtin::ExponentiateAndTryPatchCode,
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
        index: BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Object> {
        CodeAssembler::parameter_object(&raw mut (*this).base.base_code_assembler, index as i32, loc)
    }

    #[inline]
    pub unsafe fn unchecked_parameter(
        this: *mut Self,
        index: BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices,
    ) -> TNode<UintPtrT> {
        CodeAssembler::unchecked_parameter::<UintPtrT>(&raw mut (*this).base.base_code_assembler, index as i32)
    }
}

impl rt::Destroy for ExponentiateNumberBaselineAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ExponentiateNumberBaselineAssembler) {
        ExponentiateNumberBaselineAssembler::destroy(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitwiseOrAndTryPatchCodeAssembler {
    pub base: CodeStubAssembler,
}

impl BitwiseOrAndTryPatchCodeAssembler {
    pub unsafe fn generate_bitwise_or_and_try_patch_code_impl(this: *mut Self) {
        let lhs = Self::parameter(
            this,
            BinaryOpAndTryPatchCodeDescriptorParameterIndices::Left,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1770_VALUE.p() }),
        );
        let rhs = Self::parameter(
            this,
            BinaryOpAndTryPatchCodeDescriptorParameterIndices::Right,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1770_VALUE.p() }),
        );
        let current_feedback = Self::unchecked_parameter::<Int32T>(
            this,
            BinaryOpAndTryPatchCodeDescriptorParameterIndices::CurrentFeedback,
        );
        let feedback_offset = Self::unchecked_parameter::<UintPtrT>(
            this,
            BinaryOpAndTryPatchCodeDescriptorParameterIndices::FeedbackOffset,
        );
        CodeStubAssembler::generate_binary_op_and_try_patch_code(
            this as *mut CodeStubAssembler,
            Operation::BitwiseOr,
            lhs,
            rhs,
            current_feedback,
            feedback_offset,
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { CodeStubAssembler::destroy(this as *mut CodeStubAssembler); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitwiseOrNoneBaselineAssembler {
    pub base: CodeStubAssembler,
}

impl BitwiseOrNoneBaselineAssembler {
    pub unsafe fn generate_bitwise_or_none_baseline_impl(this: *mut Self) {
        let lhs = Self::parameter(
            this,
            BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices::Left,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_704_VALUE.p() }),
        );
        let rhs = Self::parameter(
            this,
            BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices::Right,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_704_VALUE.p() }),
        );
        let feedback_offset = Self::unchecked_parameter(
            this,
            BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices::FeedbackOffset,
        );
        CodeAssembler::tail_call_builtin::<Object, Object, Int32T, UintPtrT>(
            &raw mut (*this).base.base_code_assembler,
            builtin::BitwiseOrAndTryPatchCode,
            TNode::<Object>::from_t_node_context(CodeStubAssembler::load_context_from_baseline(
                this as *mut CodeStubAssembler,
            )),
            lhs,
            rhs,
            CodeAssembler::int32_constant(
                &raw mut (*this).base.base_code_assembler,
                BinaryOperationFeedbackTypeIndex::None as i32,
            ),
            feedback_offset,
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { CodeStubAssembler::destroy(this as *mut CodeStubAssembler); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitwiseOrSignedSmallBaselineAssembler {
    pub base: CodeStubAssembler,
}

impl BitwiseOrSignedSmallBaselineAssembler {
    pub unsafe fn generate_bitwise_or_signed_small_baseline_impl(this: *mut Self) {
        let lhs = Self::parameter(
            this,
            BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices::Left,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1435_VALUE.p() }),
        );
        let rhs = Self::parameter(
            this,
            BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices::Right,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1435_VALUE.p() }),
        );
        let feedback_offset = Self::unchecked_parameter(
            this,
            BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices::FeedbackOffset,
        );
        CodeStubAssembler::generate_smi_binary_op(
            this as *mut CodeStubAssembler,
            Operation::BitwiseOr,
            lhs,
            rhs,
            feedback_offset,
            builtin::BitwiseOrAndTryPatchCode,
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { CodeStubAssembler::destroy(this as *mut CodeStubAssembler); }
}

impl Generate {
    pub unsafe fn BitwiseOrAndTryPatchCode(state: *mut CodeAssemblerState) {
        rt::object!(assembler = BitwiseOrAndTryPatchCodeAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"BitwiseOrAndTryPatchCode".as_ptr(),
            c"../../src/builtins/builtins-number-gen.cc".as_ptr(),
            736,
        );
        CodeStubAssembler::emit_builtin_prolog(assembler as *mut CodeStubAssembler, builtin::BitwiseOrAndTryPatchCode);
        BitwiseOrAndTryPatchCodeAssembler::generate_bitwise_or_and_try_patch_code_impl(assembler);
    }

    pub unsafe fn BitwiseOr_None_Baseline(state: *mut CodeAssemblerState) {
        rt::object!(assembler = BitwiseOrNoneBaselineAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"BitwiseOr_None_Baseline".as_ptr(),
            c"../../src/builtins/builtins-number-gen.cc".as_ptr(),
            736,
        );
        CodeStubAssembler::emit_builtin_prolog(assembler as *mut CodeStubAssembler, builtin::BitwiseOr_None_Baseline);
        BitwiseOrNoneBaselineAssembler::generate_bitwise_or_none_baseline_impl(assembler);
    }

    pub unsafe fn BitwiseOr_SignedSmall_Baseline(state: *mut CodeAssemblerState) {
        rt::object!(assembler = BitwiseOrSignedSmallBaselineAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"BitwiseOr_SignedSmall_Baseline".as_ptr(),
            c"../../src/builtins/builtins-number-gen.cc".as_ptr(),
            736,
        );
        CodeStubAssembler::emit_builtin_prolog(
            assembler as *mut CodeStubAssembler,
            builtin::BitwiseOr_SignedSmall_Baseline,
        );
        BitwiseOrSignedSmallBaselineAssembler::generate_bitwise_or_signed_small_baseline_impl(assembler);
    }
}

impl BitwiseOrAndTryPatchCodeAssembler {
    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::construct(this as *mut CodeStubAssembler, state);
    }

    #[inline]
    pub unsafe fn parameter(
        this: *mut Self,
        index: BinaryOpAndTryPatchCodeDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Object> {
        CodeAssembler::parameter_object(&raw mut (*this).base.base_code_assembler, index as i32, loc)
    }

    #[inline]
    pub unsafe fn unchecked_parameter<T: Copy>(
        this: *mut Self,
        index: BinaryOpAndTryPatchCodeDescriptorParameterIndices,
    ) -> TNode<T> {
        CodeAssembler::unchecked_parameter::<T>(&raw mut (*this).base.base_code_assembler, index as i32)
    }
}

impl BitwiseOrNoneBaselineAssembler {
    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::construct(this as *mut CodeStubAssembler, state);
    }

    #[inline]
    pub unsafe fn parameter(
        this: *mut Self,
        index: BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Object> {
        CodeAssembler::parameter_object(&raw mut (*this).base.base_code_assembler, index as i32, loc)
    }

    #[inline]
    pub unsafe fn unchecked_parameter(
        this: *mut Self,
        index: BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices,
    ) -> TNode<UintPtrT> {
        CodeAssembler::unchecked_parameter::<UintPtrT>(&raw mut (*this).base.base_code_assembler, index as i32)
    }
}

impl BitwiseOrSignedSmallBaselineAssembler {
    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::construct(this as *mut CodeStubAssembler, state);
    }

    #[inline]
    pub unsafe fn parameter(
        this: *mut Self,
        index: BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Object> {
        CodeAssembler::parameter_object(&raw mut (*this).base.base_code_assembler, index as i32, loc)
    }

    #[inline]
    pub unsafe fn unchecked_parameter(
        this: *mut Self,
        index: BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices,
    ) -> TNode<UintPtrT> {
        CodeAssembler::unchecked_parameter::<UintPtrT>(&raw mut (*this).base.base_code_assembler, index as i32)
    }
}

impl rt::Destroy for BitwiseOrAndTryPatchCodeAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut BitwiseOrAndTryPatchCodeAssembler) { BitwiseOrAndTryPatchCodeAssembler::destroy(this) }
}

impl rt::Destroy for BitwiseOrNoneBaselineAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut BitwiseOrNoneBaselineAssembler) { BitwiseOrNoneBaselineAssembler::destroy(this) }
}

impl rt::Destroy for BitwiseOrSignedSmallBaselineAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut BitwiseOrSignedSmallBaselineAssembler) {
        BitwiseOrSignedSmallBaselineAssembler::destroy(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitwiseXorAndTryPatchCodeAssembler {
    pub base: CodeStubAssembler,
}

impl BitwiseXorAndTryPatchCodeAssembler {
    pub unsafe fn generate_bitwise_xor_and_try_patch_code_impl(this: *mut Self) {
        let lhs = Self::parameter(
            this,
            BinaryOpAndTryPatchCodeDescriptorParameterIndices::Left,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_588_VALUE.p() }),
        );
        let rhs = Self::parameter(
            this,
            BinaryOpAndTryPatchCodeDescriptorParameterIndices::Right,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_588_VALUE.p() }),
        );
        let current_feedback = Self::unchecked_parameter::<Int32T>(
            this,
            BinaryOpAndTryPatchCodeDescriptorParameterIndices::CurrentFeedback,
        );
        let feedback_offset = Self::unchecked_parameter::<UintPtrT>(
            this,
            BinaryOpAndTryPatchCodeDescriptorParameterIndices::FeedbackOffset,
        );
        CodeStubAssembler::generate_binary_op_and_try_patch_code(
            this as *mut CodeStubAssembler,
            Operation::BitwiseXor,
            lhs,
            rhs,
            current_feedback,
            feedback_offset,
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { CodeStubAssembler::destroy(this as *mut CodeStubAssembler); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitwiseXorNoneBaselineAssembler {
    pub base: CodeStubAssembler,
}

impl BitwiseXorNoneBaselineAssembler {
    pub unsafe fn generate_bitwise_xor_none_baseline_impl(this: *mut Self) {
        let lhs = Self::parameter(
            this,
            BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices::Left,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1585_VALUE.p() }),
        );
        let rhs = Self::parameter(
            this,
            BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices::Right,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1585_VALUE.p() }),
        );
        let feedback_offset = Self::unchecked_parameter(
            this,
            BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices::FeedbackOffset,
        );
        CodeAssembler::tail_call_builtin::<Object, Object, Int32T, UintPtrT>(
            &raw mut (*this).base.base_code_assembler,
            builtin::BitwiseXorAndTryPatchCode,
            TNode::<Object>::from_t_node_context(CodeStubAssembler::load_context_from_baseline(
                this as *mut CodeStubAssembler,
            )),
            lhs,
            rhs,
            CodeAssembler::int32_constant(
                &raw mut (*this).base.base_code_assembler,
                BinaryOperationFeedbackTypeIndex::None as i32,
            ),
            feedback_offset,
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { CodeStubAssembler::destroy(this as *mut CodeStubAssembler); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitwiseXorSignedSmallBaselineAssembler {
    pub base: CodeStubAssembler,
}

impl BitwiseXorSignedSmallBaselineAssembler {
    pub unsafe fn generate_bitwise_xor_signed_small_baseline_impl(this: *mut Self) {
        let lhs = Self::parameter(
            this,
            BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices::Left,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_609_VALUE.p() }),
        );
        let rhs = Self::parameter(
            this,
            BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices::Right,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_609_VALUE.p() }),
        );
        let feedback_offset = Self::unchecked_parameter(
            this,
            BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices::FeedbackOffset,
        );
        CodeStubAssembler::generate_smi_binary_op(
            this as *mut CodeStubAssembler,
            Operation::BitwiseXor,
            lhs,
            rhs,
            feedback_offset,
            builtin::BitwiseXorAndTryPatchCode,
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { CodeStubAssembler::destroy(this as *mut CodeStubAssembler); }
}

impl Generate {
    pub unsafe fn BitwiseXorAndTryPatchCode(state: *mut CodeAssemblerState) {
        rt::object!(assembler = BitwiseXorAndTryPatchCodeAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"BitwiseXorAndTryPatchCode".as_ptr(),
            c"../../src/builtins/builtins-number-gen.cc".as_ptr(),
            737,
        );
        CodeStubAssembler::emit_builtin_prolog(assembler as *mut CodeStubAssembler, builtin::BitwiseXorAndTryPatchCode);
        BitwiseXorAndTryPatchCodeAssembler::generate_bitwise_xor_and_try_patch_code_impl(assembler);
    }

    pub unsafe fn BitwiseXor_None_Baseline(state: *mut CodeAssemblerState) {
        rt::object!(assembler = BitwiseXorNoneBaselineAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"BitwiseXor_None_Baseline".as_ptr(),
            c"../../src/builtins/builtins-number-gen.cc".as_ptr(),
            737,
        );
        CodeStubAssembler::emit_builtin_prolog(assembler as *mut CodeStubAssembler, builtin::BitwiseXor_None_Baseline);
        BitwiseXorNoneBaselineAssembler::generate_bitwise_xor_none_baseline_impl(assembler);
    }

    pub unsafe fn BitwiseXor_SignedSmall_Baseline(state: *mut CodeAssemblerState) {
        rt::object!(assembler = BitwiseXorSignedSmallBaselineAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"BitwiseXor_SignedSmall_Baseline".as_ptr(),
            c"../../src/builtins/builtins-number-gen.cc".as_ptr(),
            737,
        );
        CodeStubAssembler::emit_builtin_prolog(
            assembler as *mut CodeStubAssembler,
            builtin::BitwiseXor_SignedSmall_Baseline,
        );
        BitwiseXorSignedSmallBaselineAssembler::generate_bitwise_xor_signed_small_baseline_impl(assembler);
    }
}

impl BitwiseXorAndTryPatchCodeAssembler {
    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::construct(this as *mut CodeStubAssembler, state);
    }

    #[inline]
    pub unsafe fn parameter(
        this: *mut Self,
        index: BinaryOpAndTryPatchCodeDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Object> {
        CodeAssembler::parameter_object(&raw mut (*this).base.base_code_assembler, index as i32, loc)
    }

    #[inline]
    pub unsafe fn unchecked_parameter<T: Copy>(
        this: *mut Self,
        index: BinaryOpAndTryPatchCodeDescriptorParameterIndices,
    ) -> TNode<T> {
        CodeAssembler::unchecked_parameter::<T>(&raw mut (*this).base.base_code_assembler, index as i32)
    }
}

impl BitwiseXorNoneBaselineAssembler {
    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::construct(this as *mut CodeStubAssembler, state);
    }

    #[inline]
    pub unsafe fn parameter(
        this: *mut Self,
        index: BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Object> {
        CodeAssembler::parameter_object(&raw mut (*this).base.base_code_assembler, index as i32, loc)
    }

    #[inline]
    pub unsafe fn unchecked_parameter(
        this: *mut Self,
        index: BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices,
    ) -> TNode<UintPtrT> {
        CodeAssembler::unchecked_parameter::<UintPtrT>(&raw mut (*this).base.base_code_assembler, index as i32)
    }
}

impl BitwiseXorSignedSmallBaselineAssembler {
    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::construct(this as *mut CodeStubAssembler, state);
    }

    #[inline]
    pub unsafe fn parameter(
        this: *mut Self,
        index: BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Object> {
        CodeAssembler::parameter_object(&raw mut (*this).base.base_code_assembler, index as i32, loc)
    }

    #[inline]
    pub unsafe fn unchecked_parameter(
        this: *mut Self,
        index: BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices,
    ) -> TNode<UintPtrT> {
        CodeAssembler::unchecked_parameter::<UintPtrT>(&raw mut (*this).base.base_code_assembler, index as i32)
    }
}

impl rt::Destroy for BitwiseXorAndTryPatchCodeAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut BitwiseXorAndTryPatchCodeAssembler) {
        BitwiseXorAndTryPatchCodeAssembler::destroy(this)
    }
}

impl rt::Destroy for BitwiseXorNoneBaselineAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut BitwiseXorNoneBaselineAssembler) { BitwiseXorNoneBaselineAssembler::destroy(this) }
}

impl rt::Destroy for BitwiseXorSignedSmallBaselineAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut BitwiseXorSignedSmallBaselineAssembler) {
        BitwiseXorSignedSmallBaselineAssembler::destroy(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitwiseAndAndTryPatchCodeAssembler {
    pub base: CodeStubAssembler,
}

impl BitwiseAndAndTryPatchCodeAssembler {
    pub unsafe fn generate_bitwise_and_and_try_patch_code_impl(this: *mut Self) {
        let lhs = Self::parameter(
            this,
            BinaryOpAndTryPatchCodeDescriptorParameterIndices::Left,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1762_VALUE.p() }),
        );
        let rhs = Self::parameter(
            this,
            BinaryOpAndTryPatchCodeDescriptorParameterIndices::Right,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1762_VALUE.p() }),
        );
        let current_feedback = Self::unchecked_parameter::<Int32T>(
            this,
            BinaryOpAndTryPatchCodeDescriptorParameterIndices::CurrentFeedback,
        );
        let feedback_offset = Self::unchecked_parameter::<UintPtrT>(
            this,
            BinaryOpAndTryPatchCodeDescriptorParameterIndices::FeedbackOffset,
        );
        CodeStubAssembler::generate_binary_op_and_try_patch_code(
            this as *mut CodeStubAssembler,
            Operation::BitwiseAnd,
            lhs,
            rhs,
            current_feedback,
            feedback_offset,
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { CodeStubAssembler::destroy(this as *mut CodeStubAssembler); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitwiseAndNoneBaselineAssembler {
    pub base: CodeStubAssembler,
}

impl BitwiseAndNoneBaselineAssembler {
    pub unsafe fn generate_bitwise_and_none_baseline_impl(this: *mut Self) {
        let lhs = Self::parameter(
            this,
            BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices::Left,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1867_VALUE.p() }),
        );
        let rhs = Self::parameter(
            this,
            BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices::Right,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1867_VALUE.p() }),
        );
        let feedback_offset = Self::unchecked_parameter(
            this,
            BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices::FeedbackOffset,
        );
        CodeAssembler::tail_call_builtin::<Object, Object, Int32T, UintPtrT>(
            &raw mut (*this).base.base_code_assembler,
            builtin::BitwiseAndAndTryPatchCode,
            TNode::<Object>::from_t_node_context(CodeStubAssembler::load_context_from_baseline(
                this as *mut CodeStubAssembler,
            )),
            lhs,
            rhs,
            CodeAssembler::int32_constant(
                &raw mut (*this).base.base_code_assembler,
                BinaryOperationFeedbackTypeIndex::None as i32,
            ),
            feedback_offset,
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { CodeStubAssembler::destroy(this as *mut CodeStubAssembler); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitwiseAndSignedSmallBaselineAssembler {
    pub base: CodeStubAssembler,
}

impl BitwiseAndSignedSmallBaselineAssembler {
    pub unsafe fn generate_bitwise_and_signed_small_baseline_impl(this: *mut Self) {
        let lhs = Self::parameter(
            this,
            BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices::Left,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1097_VALUE.p() }),
        );
        let rhs = Self::parameter(
            this,
            BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices::Right,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1097_VALUE.p() }),
        );
        let feedback_offset = Self::unchecked_parameter(
            this,
            BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices::FeedbackOffset,
        );
        CodeStubAssembler::generate_smi_binary_op(
            this as *mut CodeStubAssembler,
            Operation::BitwiseAnd,
            lhs,
            rhs,
            feedback_offset,
            builtin::BitwiseAndAndTryPatchCode,
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { CodeStubAssembler::destroy(this as *mut CodeStubAssembler); }
}

impl Generate {
    pub unsafe fn BitwiseAndAndTryPatchCode(state: *mut CodeAssemblerState) {
        rt::object!(assembler = BitwiseAndAndTryPatchCodeAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"BitwiseAndAndTryPatchCode".as_ptr(),
            c"../../src/builtins/builtins-number-gen.cc".as_ptr(),
            738,
        );
        CodeStubAssembler::emit_builtin_prolog(assembler as *mut CodeStubAssembler, builtin::BitwiseAndAndTryPatchCode);
        BitwiseAndAndTryPatchCodeAssembler::generate_bitwise_and_and_try_patch_code_impl(assembler);
    }

    pub unsafe fn BitwiseAnd_None_Baseline(state: *mut CodeAssemblerState) {
        rt::object!(assembler = BitwiseAndNoneBaselineAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"BitwiseAnd_None_Baseline".as_ptr(),
            c"../../src/builtins/builtins-number-gen.cc".as_ptr(),
            738,
        );
        CodeStubAssembler::emit_builtin_prolog(assembler as *mut CodeStubAssembler, builtin::BitwiseAnd_None_Baseline);
        BitwiseAndNoneBaselineAssembler::generate_bitwise_and_none_baseline_impl(assembler);
    }

    pub unsafe fn BitwiseAnd_SignedSmall_Baseline(state: *mut CodeAssemblerState) {
        rt::object!(assembler = BitwiseAndSignedSmallBaselineAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"BitwiseAnd_SignedSmall_Baseline".as_ptr(),
            c"../../src/builtins/builtins-number-gen.cc".as_ptr(),
            738,
        );
        CodeStubAssembler::emit_builtin_prolog(
            assembler as *mut CodeStubAssembler,
            builtin::BitwiseAnd_SignedSmall_Baseline,
        );
        BitwiseAndSignedSmallBaselineAssembler::generate_bitwise_and_signed_small_baseline_impl(assembler);
    }
}

impl BitwiseAndAndTryPatchCodeAssembler {
    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::construct(this as *mut CodeStubAssembler, state);
    }

    #[inline]
    pub unsafe fn parameter(
        this: *mut Self,
        index: BinaryOpAndTryPatchCodeDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Object> {
        CodeAssembler::parameter_object(&raw mut (*this).base.base_code_assembler, index as i32, loc)
    }

    #[inline]
    pub unsafe fn unchecked_parameter<T: Copy>(
        this: *mut Self,
        index: BinaryOpAndTryPatchCodeDescriptorParameterIndices,
    ) -> TNode<T> {
        CodeAssembler::unchecked_parameter::<T>(&raw mut (*this).base.base_code_assembler, index as i32)
    }
}

impl BitwiseAndNoneBaselineAssembler {
    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::construct(this as *mut CodeStubAssembler, state);
    }

    #[inline]
    pub unsafe fn parameter(
        this: *mut Self,
        index: BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Object> {
        CodeAssembler::parameter_object(&raw mut (*this).base.base_code_assembler, index as i32, loc)
    }

    #[inline]
    pub unsafe fn unchecked_parameter(
        this: *mut Self,
        index: BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices,
    ) -> TNode<UintPtrT> {
        CodeAssembler::unchecked_parameter::<UintPtrT>(&raw mut (*this).base.base_code_assembler, index as i32)
    }
}

impl BitwiseAndSignedSmallBaselineAssembler {
    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::construct(this as *mut CodeStubAssembler, state);
    }

    #[inline]
    pub unsafe fn parameter(
        this: *mut Self,
        index: BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Object> {
        CodeAssembler::parameter_object(&raw mut (*this).base.base_code_assembler, index as i32, loc)
    }

    #[inline]
    pub unsafe fn unchecked_parameter(
        this: *mut Self,
        index: BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices,
    ) -> TNode<UintPtrT> {
        CodeAssembler::unchecked_parameter::<UintPtrT>(&raw mut (*this).base.base_code_assembler, index as i32)
    }
}

impl rt::Destroy for BitwiseAndAndTryPatchCodeAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut BitwiseAndAndTryPatchCodeAssembler) {
        BitwiseAndAndTryPatchCodeAssembler::destroy(this)
    }
}

impl rt::Destroy for BitwiseAndNoneBaselineAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut BitwiseAndNoneBaselineAssembler) { BitwiseAndNoneBaselineAssembler::destroy(this) }
}

impl rt::Destroy for BitwiseAndSignedSmallBaselineAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut BitwiseAndSignedSmallBaselineAssembler) {
        BitwiseAndSignedSmallBaselineAssembler::destroy(this)
    }
}

impl Generate {
    pub unsafe fn ShiftLeftAndTryPatchCode(state: *mut CodeAssemblerState) {
        rt::object!(assembler = ShiftLeftAndTryPatchCodeAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"ShiftLeftAndTryPatchCode".as_ptr(),
            c"../../src/builtins/builtins-number-gen.cc".as_ptr(),
            739,
        );
        CodeStubAssembler::emit_builtin_prolog(assembler as *mut CodeStubAssembler, builtin::ShiftLeftAndTryPatchCode);
        ShiftLeftAndTryPatchCodeAssembler::generate_shift_left_and_try_patch_code_impl(assembler);
    }

    pub unsafe fn ShiftLeft_None_Baseline(state: *mut CodeAssemblerState) {
        rt::object!(assembler = ShiftLeftNoneBaselineAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"ShiftLeft_None_Baseline".as_ptr(),
            c"../../src/builtins/builtins-number-gen.cc".as_ptr(),
            739,
        );
        CodeStubAssembler::emit_builtin_prolog(assembler as *mut CodeStubAssembler, builtin::ShiftLeft_None_Baseline);
        ShiftLeftNoneBaselineAssembler::generate_shift_left_none_baseline_impl(assembler);
    }

    pub unsafe fn ShiftLeft_SignedSmall_Baseline(state: *mut CodeAssemblerState) {
        rt::object!(assembler = ShiftLeftSignedSmallBaselineAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"ShiftLeft_SignedSmall_Baseline".as_ptr(),
            c"../../src/builtins/builtins-number-gen.cc".as_ptr(),
            739,
        );
        CodeStubAssembler::emit_builtin_prolog(
            assembler as *mut CodeStubAssembler,
            builtin::ShiftLeft_SignedSmall_Baseline,
        );
        ShiftLeftSignedSmallBaselineAssembler::generate_shift_left_signed_small_baseline_impl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ShiftLeftAndTryPatchCodeAssembler {
    pub base: CodeStubAssembler,
}

impl ShiftLeftAndTryPatchCodeAssembler {
    pub unsafe fn generate_shift_left_and_try_patch_code_impl(this: *mut Self) {
        let lhs = Self::parameter(
            this,
            BinaryOpAndTryPatchCodeDescriptorParameterIndices::Left,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_54_VALUE.p() }),
        );
        let rhs = Self::parameter(
            this,
            BinaryOpAndTryPatchCodeDescriptorParameterIndices::Right,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_54_VALUE.p() }),
        );
        let current_feedback = Self::unchecked_parameter::<Int32T>(
            this,
            BinaryOpAndTryPatchCodeDescriptorParameterIndices::CurrentFeedback,
        );
        let feedback_offset = Self::unchecked_parameter::<UintPtrT>(
            this,
            BinaryOpAndTryPatchCodeDescriptorParameterIndices::FeedbackOffset,
        );
        CodeStubAssembler::generate_binary_op_and_try_patch_code(
            this as *mut CodeStubAssembler,
            Operation::ShiftLeft,
            lhs,
            rhs,
            current_feedback,
            feedback_offset,
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { CodeStubAssembler::destroy(this as *mut CodeStubAssembler); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ShiftLeftNoneBaselineAssembler {
    pub base: CodeStubAssembler,
}

impl ShiftLeftNoneBaselineAssembler {
    pub unsafe fn generate_shift_left_none_baseline_impl(this: *mut Self) {
        let lhs = Self::parameter(
            this,
            BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices::Left,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_371_VALUE.p() }),
        );
        let rhs = Self::parameter(
            this,
            BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices::Right,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_371_VALUE.p() }),
        );
        let feedback_offset = Self::unchecked_parameter(
            this,
            BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices::FeedbackOffset,
        );
        CodeAssembler::tail_call_builtin::<Object, Object, Int32T, UintPtrT>(
            &raw mut (*this).base.base_code_assembler,
            builtin::ShiftLeftAndTryPatchCode,
            TNode::<Object>::from_t_node_context(CodeStubAssembler::load_context_from_baseline(
                this as *mut CodeStubAssembler,
            )),
            lhs,
            rhs,
            CodeAssembler::int32_constant(
                &raw mut (*this).base.base_code_assembler,
                BinaryOperationFeedbackTypeIndex::None as i32,
            ),
            feedback_offset,
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { CodeStubAssembler::destroy(this as *mut CodeStubAssembler); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ShiftLeftSignedSmallBaselineAssembler {
    pub base: CodeStubAssembler,
}

impl ShiftLeftSignedSmallBaselineAssembler {
    pub unsafe fn generate_shift_left_signed_small_baseline_impl(this: *mut Self) {
        let lhs = Self::parameter(
            this,
            BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices::Left,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_433_VALUE.p() }),
        );
        let rhs = Self::parameter(
            this,
            BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices::Right,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_433_VALUE.p() }),
        );
        let feedback_offset = Self::unchecked_parameter(
            this,
            BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices::FeedbackOffset,
        );
        CodeStubAssembler::generate_smi_binary_op(
            this as *mut CodeStubAssembler,
            Operation::ShiftLeft,
            lhs,
            rhs,
            feedback_offset,
            builtin::ShiftLeftAndTryPatchCode,
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { CodeStubAssembler::destroy(this as *mut CodeStubAssembler); }
}

impl ShiftLeftAndTryPatchCodeAssembler {
    #[inline]
    pub unsafe fn parameter(
        this: *mut Self,
        index: BinaryOpAndTryPatchCodeDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Object> {
        CodeAssembler::parameter_object(&raw mut (*this).base.base_code_assembler, index as i32, loc)
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::construct(this as *mut CodeStubAssembler, state);
    }

    #[inline]
    pub unsafe fn unchecked_parameter<T: Copy>(
        this: *mut Self,
        index: BinaryOpAndTryPatchCodeDescriptorParameterIndices,
    ) -> TNode<T> {
        CodeAssembler::unchecked_parameter::<T>(&raw mut (*this).base.base_code_assembler, index as i32)
    }
}

impl ShiftLeftNoneBaselineAssembler {
    #[inline]
    pub unsafe fn parameter(
        this: *mut Self,
        index: BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices,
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
        index: BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices,
    ) -> TNode<UintPtrT> {
        CodeAssembler::unchecked_parameter::<UintPtrT>(&raw mut (*this).base.base_code_assembler, index as i32)
    }
}

impl ShiftLeftSignedSmallBaselineAssembler {
    #[inline]
    pub unsafe fn parameter(
        this: *mut Self,
        index: BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices,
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
        index: BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices,
    ) -> TNode<UintPtrT> {
        CodeAssembler::unchecked_parameter::<UintPtrT>(&raw mut (*this).base.base_code_assembler, index as i32)
    }
}

impl rt::Destroy for ShiftLeftAndTryPatchCodeAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ShiftLeftAndTryPatchCodeAssembler) { ShiftLeftAndTryPatchCodeAssembler::destroy(this) }
}

impl rt::Destroy for ShiftLeftNoneBaselineAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ShiftLeftNoneBaselineAssembler) { ShiftLeftNoneBaselineAssembler::destroy(this) }
}

impl rt::Destroy for ShiftLeftSignedSmallBaselineAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ShiftLeftSignedSmallBaselineAssembler) {
        ShiftLeftSignedSmallBaselineAssembler::destroy(this)
    }
}

impl Generate {
    pub unsafe fn ShiftRightAndTryPatchCode(state: *mut CodeAssemblerState) {
        rt::object!(assembler = ShiftRightAndTryPatchCodeAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"ShiftRightAndTryPatchCode".as_ptr(),
            c"../../src/builtins/builtins-number-gen.cc".as_ptr(),
            740,
        );
        CodeStubAssembler::emit_builtin_prolog(assembler as *mut CodeStubAssembler, builtin::ShiftRightAndTryPatchCode);
        ShiftRightAndTryPatchCodeAssembler::generate_shift_right_and_try_patch_code_impl(assembler);
    }

    pub unsafe fn ShiftRight_None_Baseline(state: *mut CodeAssemblerState) {
        rt::object!(assembler = ShiftRightNoneBaselineAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"ShiftRight_None_Baseline".as_ptr(),
            c"../../src/builtins/builtins-number-gen.cc".as_ptr(),
            740,
        );
        CodeStubAssembler::emit_builtin_prolog(assembler as *mut CodeStubAssembler, builtin::ShiftRight_None_Baseline);
        ShiftRightNoneBaselineAssembler::generate_shift_right_none_baseline_impl(assembler);
    }

    pub unsafe fn ShiftRight_SignedSmall_Baseline(state: *mut CodeAssemblerState) {
        rt::object!(assembler = ShiftRightSignedSmallBaselineAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"ShiftRight_SignedSmall_Baseline".as_ptr(),
            c"../../src/builtins/builtins-number-gen.cc".as_ptr(),
            740,
        );
        CodeStubAssembler::emit_builtin_prolog(
            assembler as *mut CodeStubAssembler,
            builtin::ShiftRight_SignedSmall_Baseline,
        );
        ShiftRightSignedSmallBaselineAssembler::generate_shift_right_signed_small_baseline_impl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ShiftRightAndTryPatchCodeAssembler {
    pub base: CodeStubAssembler,
}

impl ShiftRightAndTryPatchCodeAssembler {
    pub unsafe fn generate_shift_right_and_try_patch_code_impl(this: *mut Self) {
        let lhs = Self::parameter(
            this,
            BinaryOpAndTryPatchCodeDescriptorParameterIndices::Left,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_964_VALUE.p() }),
        );
        let rhs = Self::parameter(
            this,
            BinaryOpAndTryPatchCodeDescriptorParameterIndices::Right,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_964_VALUE.p() }),
        );
        let current_feedback = Self::unchecked_parameter::<Int32T>(
            this,
            BinaryOpAndTryPatchCodeDescriptorParameterIndices::CurrentFeedback,
        );
        let feedback_offset = Self::unchecked_parameter::<UintPtrT>(
            this,
            BinaryOpAndTryPatchCodeDescriptorParameterIndices::FeedbackOffset,
        );
        CodeStubAssembler::generate_binary_op_and_try_patch_code(
            this as *mut CodeStubAssembler,
            Operation::ShiftRight,
            lhs,
            rhs,
            current_feedback,
            feedback_offset,
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { CodeStubAssembler::destroy(this as *mut CodeStubAssembler); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ShiftRightNoneBaselineAssembler {
    pub base: CodeStubAssembler,
}

impl ShiftRightNoneBaselineAssembler {
    pub unsafe fn generate_shift_right_none_baseline_impl(this: *mut Self) {
        let lhs = Self::parameter(
            this,
            BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices::Left,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1050_VALUE.p() }),
        );
        let rhs = Self::parameter(
            this,
            BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices::Right,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1050_VALUE.p() }),
        );
        let feedback_offset = Self::unchecked_parameter(
            this,
            BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices::FeedbackOffset,
        );
        CodeAssembler::tail_call_builtin::<Object, Object, Int32T, UintPtrT>(
            &raw mut (*this).base.base_code_assembler,
            builtin::ShiftRightAndTryPatchCode,
            TNode::<Object>::from_t_node_context(CodeStubAssembler::load_context_from_baseline(
                this as *mut CodeStubAssembler,
            )),
            lhs,
            rhs,
            CodeAssembler::int32_constant(
                &raw mut (*this).base.base_code_assembler,
                BinaryOperationFeedbackTypeIndex::None as i32,
            ),
            feedback_offset,
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { CodeStubAssembler::destroy(this as *mut CodeStubAssembler); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ShiftRightSignedSmallBaselineAssembler {
    pub base: CodeStubAssembler,
}

impl ShiftRightSignedSmallBaselineAssembler {
    pub unsafe fn generate_shift_right_signed_small_baseline_impl(this: *mut Self) {
        let lhs = Self::parameter(
            this,
            BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices::Left,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1990_VALUE.p() }),
        );
        let rhs = Self::parameter(
            this,
            BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices::Right,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1990_VALUE.p() }),
        );
        let feedback_offset = Self::unchecked_parameter(
            this,
            BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices::FeedbackOffset,
        );
        CodeStubAssembler::generate_smi_binary_op(
            this as *mut CodeStubAssembler,
            Operation::ShiftRight,
            lhs,
            rhs,
            feedback_offset,
            builtin::ShiftRightAndTryPatchCode,
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { CodeStubAssembler::destroy(this as *mut CodeStubAssembler); }
}

impl ShiftRightAndTryPatchCodeAssembler {
    #[inline]
    pub unsafe fn parameter(
        this: *mut Self,
        index: BinaryOpAndTryPatchCodeDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Object> {
        CodeAssembler::parameter_object(&raw mut (*this).base.base_code_assembler, index as i32, loc)
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::construct(this as *mut CodeStubAssembler, state);
    }

    #[inline]
    pub unsafe fn unchecked_parameter<T: Copy>(
        this: *mut Self,
        index: BinaryOpAndTryPatchCodeDescriptorParameterIndices,
    ) -> TNode<T> {
        CodeAssembler::unchecked_parameter::<T>(&raw mut (*this).base.base_code_assembler, index as i32)
    }
}

impl ShiftRightNoneBaselineAssembler {
    #[inline]
    pub unsafe fn parameter(
        this: *mut Self,
        index: BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices,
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
        index: BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices,
    ) -> TNode<UintPtrT> {
        CodeAssembler::unchecked_parameter::<UintPtrT>(&raw mut (*this).base.base_code_assembler, index as i32)
    }
}

impl ShiftRightSignedSmallBaselineAssembler {
    #[inline]
    pub unsafe fn parameter(
        this: *mut Self,
        index: BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices,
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
        index: BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices,
    ) -> TNode<UintPtrT> {
        CodeAssembler::unchecked_parameter::<UintPtrT>(&raw mut (*this).base.base_code_assembler, index as i32)
    }
}

impl rt::Destroy for ShiftRightAndTryPatchCodeAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ShiftRightAndTryPatchCodeAssembler) {
        ShiftRightAndTryPatchCodeAssembler::destroy(this)
    }
}

impl rt::Destroy for ShiftRightNoneBaselineAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ShiftRightNoneBaselineAssembler) { ShiftRightNoneBaselineAssembler::destroy(this) }
}

impl rt::Destroy for ShiftRightSignedSmallBaselineAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ShiftRightSignedSmallBaselineAssembler) {
        ShiftRightSignedSmallBaselineAssembler::destroy(this)
    }
}

impl Generate {
    pub unsafe fn ShiftRightLogicalAndTryPatchCode(state: *mut CodeAssemblerState) {
        rt::object!(assembler = ShiftRightLogicalAndTryPatchCodeAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"ShiftRightLogicalAndTryPatchCode".as_ptr(),
            c"../../src/builtins/builtins-number-gen.cc".as_ptr(),
            741,
        );
        CodeStubAssembler::emit_builtin_prolog(
            assembler as *mut CodeStubAssembler,
            builtin::ShiftRightLogicalAndTryPatchCode,
        );
        ShiftRightLogicalAndTryPatchCodeAssembler::generate_shift_right_logical_and_try_patch_code_impl(assembler);
    }

    pub unsafe fn ShiftRightLogical_None_Baseline(state: *mut CodeAssemblerState) {
        rt::object!(assembler = ShiftRightLogicalNoneBaselineAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"ShiftRightLogical_None_Baseline".as_ptr(),
            c"../../src/builtins/builtins-number-gen.cc".as_ptr(),
            741,
        );
        CodeStubAssembler::emit_builtin_prolog(
            assembler as *mut CodeStubAssembler,
            builtin::ShiftRightLogical_None_Baseline,
        );
        ShiftRightLogicalNoneBaselineAssembler::generate_shift_right_logical_none_baseline_impl(assembler);
    }

    pub unsafe fn ShiftRightLogical_SignedSmall_Baseline(state: *mut CodeAssemblerState) {
        rt::object!(assembler = ShiftRightLogicalSignedSmallBaselineAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"ShiftRightLogical_SignedSmall_Baseline".as_ptr(),
            c"../../src/builtins/builtins-number-gen.cc".as_ptr(),
            741,
        );
        CodeStubAssembler::emit_builtin_prolog(
            assembler as *mut CodeStubAssembler,
            builtin::ShiftRightLogical_SignedSmall_Baseline,
        );
        ShiftRightLogicalSignedSmallBaselineAssembler::generate_shift_right_logical_signed_small_baseline_impl(
            assembler,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ShiftRightLogicalAndTryPatchCodeAssembler {
    pub base: CodeStubAssembler,
}

impl ShiftRightLogicalAndTryPatchCodeAssembler {
    pub unsafe fn generate_shift_right_logical_and_try_patch_code_impl(this: *mut Self) {
        let lhs = Self::parameter(
            this,
            BinaryOpAndTryPatchCodeDescriptorParameterIndices::Left,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1007_VALUE.p() }),
        );
        let rhs = Self::parameter(
            this,
            BinaryOpAndTryPatchCodeDescriptorParameterIndices::Right,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1007_VALUE.p() }),
        );
        let current_feedback = Self::unchecked_parameter::<Int32T>(
            this,
            BinaryOpAndTryPatchCodeDescriptorParameterIndices::CurrentFeedback,
        );
        let feedback_offset = Self::unchecked_parameter::<UintPtrT>(
            this,
            BinaryOpAndTryPatchCodeDescriptorParameterIndices::FeedbackOffset,
        );
        CodeStubAssembler::generate_binary_op_and_try_patch_code(
            this as *mut CodeStubAssembler,
            Operation::ShiftRightLogical,
            lhs,
            rhs,
            current_feedback,
            feedback_offset,
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { CodeStubAssembler::destroy(this as *mut CodeStubAssembler); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ShiftRightLogicalNoneBaselineAssembler {
    pub base: CodeStubAssembler,
}

impl ShiftRightLogicalNoneBaselineAssembler {
    pub unsafe fn generate_shift_right_logical_none_baseline_impl(this: *mut Self) {
        let lhs = Self::parameter(
            this,
            BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices::Left,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_296_VALUE.p() }),
        );
        let rhs = Self::parameter(
            this,
            BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices::Right,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_296_VALUE.p() }),
        );
        let feedback_offset = Self::unchecked_parameter(
            this,
            BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices::FeedbackOffset,
        );
        CodeAssembler::tail_call_builtin::<Object, Object, Int32T, UintPtrT>(
            &raw mut (*this).base.base_code_assembler,
            builtin::ShiftRightLogicalAndTryPatchCode,
            TNode::<Object>::from_t_node_context(CodeStubAssembler::load_context_from_baseline(
                this as *mut CodeStubAssembler,
            )),
            lhs,
            rhs,
            CodeAssembler::int32_constant(
                &raw mut (*this).base.base_code_assembler,
                BinaryOperationFeedbackTypeIndex::None as i32,
            ),
            feedback_offset,
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { CodeStubAssembler::destroy(this as *mut CodeStubAssembler); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ShiftRightLogicalSignedSmallBaselineAssembler {
    pub base: CodeStubAssembler,
}

impl ShiftRightLogicalSignedSmallBaselineAssembler {
    pub unsafe fn generate_shift_right_logical_signed_small_baseline_impl(this: *mut Self) {
        let lhs = Self::parameter(
            this,
            BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices::Left,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_653_VALUE.p() }),
        );
        let rhs = Self::parameter(
            this,
            BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices::Right,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_653_VALUE.p() }),
        );
        let feedback_offset = Self::unchecked_parameter(
            this,
            BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices::FeedbackOffset,
        );
        CodeStubAssembler::generate_smi_binary_op(
            this as *mut CodeStubAssembler,
            Operation::ShiftRightLogical,
            lhs,
            rhs,
            feedback_offset,
            builtin::ShiftRightLogicalAndTryPatchCode,
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { CodeStubAssembler::destroy(this as *mut CodeStubAssembler); }
}

impl ShiftRightLogicalAndTryPatchCodeAssembler {
    #[inline]
    pub unsafe fn parameter(
        this: *mut Self,
        index: BinaryOpAndTryPatchCodeDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Object> {
        CodeAssembler::parameter_object(&raw mut (*this).base.base_code_assembler, index as i32, loc)
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::construct(this as *mut CodeStubAssembler, state);
    }

    #[inline]
    pub unsafe fn unchecked_parameter<T: Copy>(
        this: *mut Self,
        index: BinaryOpAndTryPatchCodeDescriptorParameterIndices,
    ) -> TNode<T> {
        CodeAssembler::unchecked_parameter::<T>(&raw mut (*this).base.base_code_assembler, index as i32)
    }
}

impl ShiftRightLogicalNoneBaselineAssembler {
    #[inline]
    pub unsafe fn parameter(
        this: *mut Self,
        index: BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices,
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
        index: BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices,
    ) -> TNode<UintPtrT> {
        CodeAssembler::unchecked_parameter::<UintPtrT>(&raw mut (*this).base.base_code_assembler, index as i32)
    }
}

impl ShiftRightLogicalSignedSmallBaselineAssembler {
    #[inline]
    pub unsafe fn parameter(
        this: *mut Self,
        index: BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices,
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
        index: BinaryOpWithEmbeddedFeedbackOffsetDescriptorParameterIndices,
    ) -> TNode<UintPtrT> {
        CodeAssembler::unchecked_parameter::<UintPtrT>(&raw mut (*this).base.base_code_assembler, index as i32)
    }
}

impl rt::Destroy for ShiftRightLogicalAndTryPatchCodeAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ShiftRightLogicalAndTryPatchCodeAssembler) {
        ShiftRightLogicalAndTryPatchCodeAssembler::destroy(this)
    }
}

impl rt::Destroy for ShiftRightLogicalNoneBaselineAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ShiftRightLogicalNoneBaselineAssembler) {
        ShiftRightLogicalNoneBaselineAssembler::destroy(this)
    }
}

impl rt::Destroy for ShiftRightLogicalSignedSmallBaselineAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ShiftRightLogicalSignedSmallBaselineAssembler) {
        ShiftRightLogicalSignedSmallBaselineAssembler::destroy(this)
    }
}
