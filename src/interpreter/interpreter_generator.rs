// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/interpreter/interpreter-generator.cc

use crate::instance_types;
use crate::builtin_definitions::builtin;
use crate::gen_::torque_generated::exported_macros_assembler::TorqueGeneratedExportedMacrosAssembler;
use crate::include::v8_source_location::SourceLocation;
use crate::lib::__functional::function::{__Cr_function_7c2b3, __Cr_function_fn_964f8, __Cr_function_fn_b4b16};
use crate::lib::__optional::nullopt_t::nullopt;
use crate::lib::__optional::optional::__Cr_optional_15d95;
use crate::lib::source_location::source_location;
use crate::lib::tuple::tuple_TNode_Object_ref_0e94;
use crate::src::base::bit_field::{BitField_bool_0_1_u8, BitField_bool_11_1, BitField_bool_1_1_u8, BitField_bool_5_1_u8};
use crate::src::base::flags::Flags;
use crate::src::base::logging::V8_Fatal;
use crate::src::builtins::builtins::Builtin;
use crate::src::builtins::builtins_constructor_gen::ConstructorBuiltinsAssembler;
use crate::src::builtins::copies::lib::source_location::{
    __Cr_source_location___impl_value_013e7, __Cr_source_location___impl_value_10368,
    __Cr_source_location___impl_value_10e6a, __Cr_source_location___impl_value_13935,
    __Cr_source_location___impl_value_17f86, __Cr_source_location___impl_value_2cebf,
    __Cr_source_location___impl_value_35ce4, __Cr_source_location___impl_value_44097,
    __Cr_source_location___impl_value_464c6, __Cr_source_location___impl_value_476a9,
    __Cr_source_location___impl_value_5bc6b, __Cr_source_location___impl_value_5dfc3,
    __Cr_source_location___impl_value_65913, __Cr_source_location___impl_value_6bd27,
    __Cr_source_location___impl_value_6e17e, __Cr_source_location___impl_value_7282b,
    __Cr_source_location___impl_value_754c1, __Cr_source_location___impl_value_7bd1d,
    __Cr_source_location___impl_value_82f15, __Cr_source_location___impl_value_9587a,
    __Cr_source_location___impl_value_9f928, __Cr_source_location___impl_value_a1d0b,
    __Cr_source_location___impl_value_a45f2, __Cr_source_location___impl_value_b88fb,
    __Cr_source_location___impl_value_b93cc, __Cr_source_location___impl_value_caf0e,
    __Cr_source_location___impl_value_cd5a9, __Cr_source_location___impl_value_d35cd,
    __Cr_source_location___impl_value_d69ca, __Cr_source_location___impl_value_f5d29,
    __Cr_source_location___impl_value_fa4ca,
};
use crate::src::builtins::copies::lib::tuple::tie_TNode_Object_TNode_Object;
use crate::src::builtins::copies::src::codegen::tnode::{
    PhiMachineRepresentationOf_HeapObject, PhiMachineRepresentationOf_JSArray, PhiMachineRepresentationOf_JSRegExp,
    PhiMachineRepresentationOf_Smi,
};
use crate::src::codegen::bailout_reason::abort_reason;
use crate::src::codegen::code_stub_assembler::{CodeStubAssembler, code_stub_assembler_allocation_flag};
use crate::src::codegen::tnode::{
    BoolT, Int32T, Int8T, IntPtrT, IntegralT, PairT, PhiMachineRepresentationOf_Boolean,
    PhiMachineRepresentationOf_JSAny, PhiMachineRepresentationOf_Object, TNode, TNode_51b6, TNode_Number,
    TNode_Union_FeedbackVector_Undefined, Uint16T, Uint32T, UintPtrT, Word32T, WordT,
};
use crate::src::common::globals::{
    ContextMode, ConvertReceiverMode, EVAL_SCOPE, FUNCTION_SCOPE, TRACK_ALLOCATION_SITE, TypeofMode,
    add_string_constant_and_internalize_variant, branch_hint, context_mode, convert_receiver_mode, for_in_feedback,
    goto_hint, kEmbeddedFeedbackOperandIndex, kUnaryEmbeddedFeedbackOperandIndex, language_mode, typeof_mode,
};
use crate::src::common::operation::{Operation, operation};
use crate::src::compiler::code_assembler::{
    CodeAssembler, CodeAssemblerLabel, CodeAssemblerState, CodeAssemblerVariable, CodeAssembler_CheckedNode,
    CodeAssembler_CheckedNode_Union_FeedbackVector_Undefined_1, CodeAssembler_MessageWithSourceLocation,
    ScopedExceptionHandler, TypedCodeAssemblerVariable, check_bounds,
};
use crate::src::compiler::turboshaft::graph::Graph;
use crate::src::compiler::turboshaft::phase::PipelineData;
use crate::src::execution::isolate::Isolate;
use crate::src::ic::accessor_assembler::{AccessorAssembler, AccessorAssembler_LazyLoadICParameters, ExitPoint};
use crate::src::ic::binary_op_assembler::BinaryOpAssembler;
use crate::src::ic::ic::{NamedPropertyType, named_property_type};
use crate::src::ic::unary_op_assembler::UnaryOpAssembler;
use crate::src::interpreter::bytecode_flags_and_tokens::test_type_of_flags_literal_flag;
use crate::src::interpreter::bytecode_operands::{OperandScale, operand_scale};
use crate::src::interpreter::bytecode_register::Register;
use crate::src::interpreter::bytecodes::{Bytecode, bytecode};
use crate::src::interpreter::interpreter_assembler::InterpreterAssembler;
use crate::src::interpreter::interpreter_intrinsics_generator::GenerateInvokeIntrinsic;
use crate::src::objects::arguments::JSArgumentsObject;
use crate::src::objects::cell::Cell;
use crate::src::objects::contexts::{Context, NativeContext};
use crate::src::objects::elements_kind::GetInitialFastElementsKind;
use crate::src::objects::feedback_cell::FeedbackCell;
use crate::src::objects::feedback_vector::{FeedbackVector, UpdateFeedbackMode, update_feedback_mode};
use crate::src::objects::fixed_array::FixedArray;
use crate::src::objects::heap_number::HeapNumber;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::hole::{TdzHole, TheHole};
use crate::src::objects::js_array::JSArray;
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_generator::JSGeneratorObject;
use crate::src::objects::js_objects::{JSMessageObject, JSObject, JSReceiver};
use crate::src::objects::js_regexp::JSRegExp;
use crate::src::objects::literal_objects::ObjectBoilerplateDescription;
use crate::src::objects::map::Map;
use crate::src::objects::name::Name;
use crate::src::objects::objects::{Object, object_conversion};
use crate::src::objects::oddball::{Boolean, False, Null, True, Undefined};
use crate::src::objects::scope_info::ScopeInfo;
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::objects::smi::Smi;
use crate::src::objects::source_text_module::SourceTextModule;
use crate::src::objects::string::String_;
use crate::src::objects::struct_::{ForInEnumeratorHolder, ObjectTraits_ForInEnumeratorHolder};
use crate::src::objects::tagged::ReadOnly;
use crate::src::objects::tagged_index::TaggedIndex;
use crate::src::objects::union::{
    JSAny, JSAnyNotSmi, MaybeObject, Union_BigInt_Boolean_4a05, Union_Smi_HeapNumber_912c, Union_Smi_Object_aab6,
    internal_Union_e13b5,
};
use crate::src::runtime::runtime::{Runtime, Runtime_FunctionId};
use crate::src::zone::zone::Zone;
use rt::offset_of;

/// LdaZero
///
/// Load literal '0' into the accumulator.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct LdaZeroAssembler {
    pub base: InterpreterAssembler,
}

impl rt::Destroy for LdaZeroAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut LdaZeroAssembler) { LdaZeroAssembler::dtor(this) }
}

impl LdaZeroAssembler {
    pub unsafe fn Generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        // LdaZero
        //
        // Load literal '0' into the accumulator.
        rt::local!(assembler, Self);
        Self::ctor(assembler, state, bytecode::kLdaZero, scale);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"LdaZero".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            71,
        );
        Self::GenerateImpl(assembler);
    }

    pub unsafe fn GenerateImpl(this: *mut Self) {
        let zero_value = CodeAssembler::NumberConstant(this as *mut CodeAssembler, 0.0);
        InterpreterAssembler::SetAccumulator(
            this as *mut InterpreterAssembler,
            TNode::<Object>::new_T::<internal_Union_e13b5<Smi, HeapNumber>>(zero_value),
        );
        InterpreterAssembler::Dispatch(this as *mut InterpreterAssembler);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::ctor(this as *mut InterpreterAssembler, state, bytecode, scale);
        // LdaZero
        //
        // Load literal '0' into the accumulator.
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { InterpreterAssembler::dtor(this as *mut InterpreterAssembler); }
}

/// LdaSmi <imm>
///
/// Load an integer literal into the accumulator as a Smi.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct LdaSmiAssembler {
    pub base: InterpreterAssembler,
}

impl rt::Destroy for LdaSmiAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut LdaSmiAssembler) { LdaSmiAssembler::dtor(this) }
}

impl LdaSmiAssembler {
    pub unsafe fn Generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        // LdaSmi <imm>
        //
        // Load an integer literal into the accumulator as a Smi.
        rt::local!(assembler, Self);
        Self::ctor(assembler, state, bytecode::kLdaSmi, scale);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"LdaSmi".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            80,
        );
        Self::GenerateImpl(assembler);
    }

    pub unsafe fn GenerateImpl(this: *mut Self) {
        let smi_int = InterpreterAssembler::BytecodeOperandImmSmi(this as *mut InterpreterAssembler, 0);
        InterpreterAssembler::SetAccumulator(this as *mut InterpreterAssembler, TNode::<Object>::new_T::<Smi>(smi_int));
        InterpreterAssembler::Dispatch(this as *mut InterpreterAssembler);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::ctor(this as *mut InterpreterAssembler, state, bytecode, scale);
        // LdaSmi <imm>
        //
        // Load an integer literal into the accumulator as a Smi.
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { InterpreterAssembler::dtor(this as *mut InterpreterAssembler); }
}

/// LdaConstant <idx>
///
/// Load constant literal at |idx| in the constant pool into the accumulator.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct LdaConstantAssembler {
    pub base: InterpreterAssembler,
}

impl rt::Destroy for LdaConstantAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut LdaConstantAssembler) { LdaConstantAssembler::dtor(this) }
}

impl LdaConstantAssembler {
    pub unsafe fn Generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        // LdaConstant <idx>
        //
        // Load constant literal at |idx| in the constant pool into the accumulator.
        rt::local!(assembler, Self);
        Self::ctor(assembler, state, bytecode::kLdaConstant, scale);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"LdaConstant".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            89,
        );
        Self::GenerateImpl(assembler);
    }

    pub unsafe fn GenerateImpl(this: *mut Self) {
        let constant = InterpreterAssembler::LoadConstantPoolEntryAtOperandIndex(this as *mut InterpreterAssembler, 0);
        InterpreterAssembler::SetAccumulator(this as *mut InterpreterAssembler, constant);
        InterpreterAssembler::Dispatch(this as *mut InterpreterAssembler);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::ctor(this as *mut InterpreterAssembler, state, bytecode, scale);
        // LdaConstant <idx>
        //
        // Load constant literal at |idx| in the constant pool into the accumulator.
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { InterpreterAssembler::dtor(this as *mut InterpreterAssembler); }
}

/// LdaUndefined
///
/// Load Undefined into the accumulator.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct LdaUndefinedAssembler {
    pub base: InterpreterAssembler,
}

impl rt::Destroy for LdaUndefinedAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut LdaUndefinedAssembler) { LdaUndefinedAssembler::dtor(this) }
}

impl LdaUndefinedAssembler {
    pub unsafe fn Generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        // LdaUndefined
        //
        // Load Undefined into the accumulator.
        rt::local!(assembler, Self);
        Self::ctor(assembler, state, bytecode::kLdaUndefined, scale);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"LdaUndefined".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            98,
        );
        Self::GenerateImpl(assembler);
    }

    pub unsafe fn GenerateImpl(this: *mut Self) {
        InterpreterAssembler::SetAccumulator(
            this as *mut InterpreterAssembler,
            TNode::<Object>::new_T::<ReadOnly<Undefined>>(CodeStubAssembler::UndefinedConstant(
                this as *mut CodeStubAssembler,
            )),
        );
        InterpreterAssembler::Dispatch(this as *mut InterpreterAssembler);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::ctor(this as *mut InterpreterAssembler, state, bytecode, scale);
        // LdaUndefined
        //
        // Load Undefined into the accumulator.
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { InterpreterAssembler::dtor(this as *mut InterpreterAssembler); }
}

/// LdaNull
///
/// Load Null into the accumulator.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct LdaNullAssembler {
    pub base: InterpreterAssembler,
}

impl rt::Destroy for LdaNullAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut LdaNullAssembler) { LdaNullAssembler::dtor(this) }
}

impl LdaNullAssembler {
    pub unsafe fn Generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        // LdaNull
        //
        // Load Null into the accumulator.
        rt::local!(assembler, Self);
        Self::ctor(assembler, state, bytecode::kLdaNull, scale);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"LdaNull".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            106,
        );
        Self::GenerateImpl(assembler);
    }

    pub unsafe fn GenerateImpl(this: *mut Self) {
        InterpreterAssembler::SetAccumulator(
            this as *mut InterpreterAssembler,
            TNode::<Object>::new_T::<ReadOnly<Null>>(CodeStubAssembler::NullConstant(this as *mut CodeStubAssembler)),
        );
        InterpreterAssembler::Dispatch(this as *mut InterpreterAssembler);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::ctor(this as *mut InterpreterAssembler, state, bytecode, scale);
        // LdaNull
        //
        // Load Null into the accumulator.
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { InterpreterAssembler::dtor(this as *mut InterpreterAssembler); }
}

/// LdaTheHole
///
/// Load TheHole into the accumulator.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct LdaTheHoleAssembler {
    pub base: InterpreterAssembler,
}

impl rt::Destroy for LdaTheHoleAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut LdaTheHoleAssembler) { LdaTheHoleAssembler::dtor(this) }
}

impl LdaTheHoleAssembler {
    pub unsafe fn Generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        // LdaTheHole
        //
        // Load TheHole into the accumulator.
        rt::local!(assembler, Self);
        Self::ctor(assembler, state, bytecode::kLdaTheHole, scale);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"LdaTheHole".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            114,
        );
        Self::GenerateImpl(assembler);
    }

    pub unsafe fn GenerateImpl(this: *mut Self) {
        InterpreterAssembler::SetAccumulator(
            this as *mut InterpreterAssembler,
            TNode::<Object>::new_T::<ReadOnly<TheHole>>(CodeStubAssembler::TheHoleConstant(
                this as *mut CodeStubAssembler,
            )),
        );
        InterpreterAssembler::Dispatch(this as *mut InterpreterAssembler);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::ctor(this as *mut InterpreterAssembler, state, bytecode, scale);
        // LdaTheHole
        //
        // Load TheHole into the accumulator.
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { InterpreterAssembler::dtor(this as *mut InterpreterAssembler); }
}

/// LdaTdzHole
///
/// Load TdzHole into the accumulator.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct LdaTdzHoleAssembler {
    pub base: InterpreterAssembler,
}

impl rt::Destroy for LdaTdzHoleAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut LdaTdzHoleAssembler) { LdaTdzHoleAssembler::dtor(this) }
}

impl LdaTdzHoleAssembler {
    pub unsafe fn Generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        // LdaTdzHole
        //
        // Load TdzHole into the accumulator.
        rt::local!(assembler, Self);
        Self::ctor(assembler, state, bytecode::kLdaTdzHole, scale);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"LdaTdzHole".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            122,
        );
        Self::GenerateImpl(assembler);
    }

    pub unsafe fn GenerateImpl(this: *mut Self) {
        InterpreterAssembler::SetAccumulator(
            this as *mut InterpreterAssembler,
            TNode::<Object>::new_T::<ReadOnly<TdzHole>>(CodeStubAssembler::TdzHoleConstant(
                this as *mut CodeStubAssembler,
            )),
        );
        InterpreterAssembler::Dispatch(this as *mut InterpreterAssembler);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::ctor(this as *mut InterpreterAssembler, state, bytecode, scale);
        // LdaTdzHole
        //
        // Load TdzHole into the accumulator.
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { InterpreterAssembler::dtor(this as *mut InterpreterAssembler); }
}

/// LdaTrue
///
/// Load True into the accumulator.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct LdaTrueAssembler {
    pub base: InterpreterAssembler,
}

impl rt::Destroy for LdaTrueAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut LdaTrueAssembler) { LdaTrueAssembler::dtor(this) }
}

impl LdaTrueAssembler {
    pub unsafe fn Generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        // LdaTrue
        //
        // Load True into the accumulator.
        rt::local!(assembler, Self);
        Self::ctor(assembler, state, bytecode::kLdaTrue, scale);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"LdaTrue".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            130,
        );
        Self::GenerateImpl(assembler);
    }

    pub unsafe fn GenerateImpl(this: *mut Self) {
        InterpreterAssembler::SetAccumulator(
            this as *mut InterpreterAssembler,
            TNode::<Object>::new_T::<ReadOnly<True>>(CodeStubAssembler::TrueConstant(this as *mut CodeStubAssembler)),
        );
        InterpreterAssembler::Dispatch(this as *mut InterpreterAssembler);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::ctor(this as *mut InterpreterAssembler, state, bytecode, scale);
        // LdaTrue
        //
        // Load True into the accumulator.
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { InterpreterAssembler::dtor(this as *mut InterpreterAssembler); }
}

/// LdaFalse
///
/// Load False into the accumulator.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct LdaFalseAssembler {
    pub base: InterpreterAssembler,
}

impl rt::Destroy for LdaFalseAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut LdaFalseAssembler) { LdaFalseAssembler::dtor(this) }
}

impl LdaFalseAssembler {
    pub unsafe fn Generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        // LdaFalse
        //
        // Load False into the accumulator.
        rt::local!(assembler, Self);
        Self::ctor(assembler, state, bytecode::kLdaFalse, scale);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"LdaFalse".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            138,
        );
        Self::GenerateImpl(assembler);
    }

    pub unsafe fn GenerateImpl(this: *mut Self) {
        InterpreterAssembler::SetAccumulator(
            this as *mut InterpreterAssembler,
            TNode::<Object>::new_T::<ReadOnly<False>>(CodeStubAssembler::FalseConstant(this as *mut CodeStubAssembler)),
        );
        InterpreterAssembler::Dispatch(this as *mut InterpreterAssembler);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::ctor(this as *mut InterpreterAssembler, state, bytecode, scale);
        // LdaFalse
        //
        // Load False into the accumulator.
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { InterpreterAssembler::dtor(this as *mut InterpreterAssembler); }
}

/// Ldar <src>
///
/// Load accumulator with value from register <src>.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct LdarAssembler {
    pub base: InterpreterAssembler,
}

impl rt::Destroy for LdarAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut LdarAssembler) { LdarAssembler::dtor(this) }
}

impl LdarAssembler {
    pub unsafe fn Generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        // Ldar <src>
        //
        // Load accumulator with value from register <src>.
        rt::local!(assembler, Self);
        Self::ctor(assembler, state, bytecode::kLdar, scale);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"Ldar".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            146,
        );
        Self::GenerateImpl(assembler);
    }

    pub unsafe fn GenerateImpl(this: *mut Self) {
        let value = InterpreterAssembler::LoadRegisterAtOperandIndex(this as *mut InterpreterAssembler, 0);
        InterpreterAssembler::SetAccumulator(this as *mut InterpreterAssembler, value);
        InterpreterAssembler::Dispatch(this as *mut InterpreterAssembler);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::ctor(this as *mut InterpreterAssembler, state, bytecode, scale);
        // Ldar <src>
        //
        // Load accumulator with value from register <src>.
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { InterpreterAssembler::dtor(this as *mut InterpreterAssembler); }
}

/// Star <dst>
///
/// Store accumulator to register <dst>.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct StarAssembler {
    pub base: InterpreterAssembler,
}

impl rt::Destroy for StarAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut StarAssembler) { StarAssembler::dtor(this) }
}

impl StarAssembler {
    pub unsafe fn Generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        // Star <dst>
        //
        // Store accumulator to register <dst>.
        rt::local!(assembler, Self);
        Self::ctor(assembler, state, bytecode::kStar, scale);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"Star".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            155,
        );
        Self::GenerateImpl(assembler);
    }

    pub unsafe fn GenerateImpl(this: *mut Self) {
        let accumulator = InterpreterAssembler::GetAccumulator(this as *mut InterpreterAssembler);
        InterpreterAssembler::StoreRegisterAtOperandIndex(this as *mut InterpreterAssembler, accumulator, 0);
        InterpreterAssembler::Dispatch(this as *mut InterpreterAssembler);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::ctor(this as *mut InterpreterAssembler, state, bytecode, scale);
        // Star <dst>
        //
        // Store accumulator to register <dst>.
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { InterpreterAssembler::dtor(this as *mut InterpreterAssembler); }
}

/// Star0 - StarN
///
/// Store accumulator to one of a special batch of registers, without using a
/// second byte to specify the destination.
///
/// Even though this handler is declared as Star0, multiple entries in
/// the jump table point to this handler.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Star0Assembler {
    pub base: InterpreterAssembler,
}

impl rt::Destroy for Star0Assembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut Star0Assembler) { Star0Assembler::dtor(this) }
}

impl Star0Assembler {
    pub unsafe fn Generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        // Star0 - StarN
        //
        // Store accumulator to one of a special batch of registers, without using a
        // second byte to specify the destination.
        //
        // Even though this handler is declared as Star0, multiple entries in
        // the jump table point to this handler.
        rt::local!(assembler, Self);
        Self::ctor(assembler, state, bytecode::kStar0, scale);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"Star0".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            168,
        );
        Self::GenerateImpl(assembler);
    }

    pub unsafe fn GenerateImpl(this: *mut Self) {
        let accumulator = InterpreterAssembler::GetAccumulator(this as *mut InterpreterAssembler);
        let opcode = InterpreterAssembler::LoadBytecode(
            this as *mut InterpreterAssembler,
            InterpreterAssembler::BytecodeOffset(this as *mut InterpreterAssembler),
        );
        InterpreterAssembler::StoreRegisterForShortStar(this as *mut InterpreterAssembler, accumulator, opcode);
        InterpreterAssembler::Dispatch(this as *mut InterpreterAssembler);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::ctor(this as *mut InterpreterAssembler, state, bytecode, scale);
        // Star0 - StarN
        //
        // Store accumulator to one of a special batch of registers, without using a
        // second byte to specify the destination.
        //
        // Even though this handler is declared as Star0, multiple entries in
        // the jump table point to this handler.
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { InterpreterAssembler::dtor(this as *mut InterpreterAssembler); }
}

/// Mov <src> <dst>
///
/// Stores the value of register <src> to register <dst>.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MovAssembler {
    pub base: InterpreterAssembler,
}

impl rt::Destroy for MovAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut MovAssembler) { MovAssembler::dtor(this) }
}

impl MovAssembler {
    pub unsafe fn Generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        // Mov <src> <dst>
        //
        // Stores the value of register <src> to register <dst>.
        rt::local!(assembler, Self);
        Self::ctor(assembler, state, bytecode::kMov, scale);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"Mov".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            178,
        );
        Self::GenerateImpl(assembler);
    }

    pub unsafe fn GenerateImpl(this: *mut Self) {
        let src_value = InterpreterAssembler::LoadRegisterAtOperandIndex(this as *mut InterpreterAssembler, 0);
        InterpreterAssembler::StoreRegisterAtOperandIndex(this as *mut InterpreterAssembler, src_value, 1);
        InterpreterAssembler::Dispatch(this as *mut InterpreterAssembler);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::ctor(this as *mut InterpreterAssembler, state, bytecode, scale);
        // Mov <src> <dst>
        //
        // Stores the value of register <src> to register <dst>.
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { InterpreterAssembler::dtor(this as *mut InterpreterAssembler); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterLoadGlobalAssembler {
    pub base: InterpreterAssembler,
}

impl InterpreterLoadGlobalAssembler {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { InterpreterAssembler::dtor(this as *mut InterpreterAssembler); }

    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        state: *mut CodeAssemblerState,
        bytecode: Bytecode,
        operand_scale: OperandScale,
    ) {
        InterpreterAssembler::ctor(this as *mut InterpreterAssembler, state, bytecode, operand_scale);
    }

    #[inline]
    pub unsafe fn LdaGlobal(
        this: *mut Self,
        slot_operand_index: i32,
        name_operand_index: i32,
        typeof_mode: TypeofMode,
    ) {
        let maybe_feedback_vector = InterpreterAssembler::LoadFeedbackVector(this as *mut InterpreterAssembler);
        rt::local!(accessor_asm, AccessorAssembler);
        AccessorAssembler::ctor(accessor_asm, CodeAssembler::state(this as *mut CodeAssembler));
        let _accessor_asm = rt::guard(accessor_asm);
        let mut exit_point: ExitPoint = {
            rt::temp!(t_1, __Cr_function_fn_b4b16);
            __Cr_function_fn_b4b16::__Cr_ctor_Lambda_void_Lambda_647_5976c(
                t_1.p(),
                InterpreterLoadGlobalAssembler_LdaGlobal_Lambda_196 { this_: this },
            );
            ExitPoint::new_function_fn_ref(this as *mut CodeStubAssembler, t_1.live())
        };
        let _exit_point = rt::guard(&raw mut exit_point);
        rt::local!(lazy_slot, __Cr_function_7c2b3<TNode<TaggedIndex>>);
        __Cr_function_7c2b3::<TNode<TaggedIndex>>::__Cr_ctor_Lambda_void_Lambda_647_daf2c(
            lazy_slot,
            InterpreterLoadGlobalAssembler_LdaGlobal_Lambda_201 { this_: this, slot_operand_index },
        );
        let _lazy_slot = rt::guard(lazy_slot);
        rt::local!(lazy_context, __Cr_function_7c2b3<TNode<Context>>);
        __Cr_function_7c2b3::<TNode<Context>>::__Cr_ctor_Lambda_void_Lambda_647_10d50(
            lazy_context,
            InterpreterLoadGlobalAssembler_LdaGlobal_Lambda_205 { this_: this },
        );
        let _lazy_context = rt::guard(lazy_context);
        rt::local!(lazy_name, __Cr_function_7c2b3<TNode<Name>>);
        __Cr_function_7c2b3::<TNode<Name>>::__Cr_ctor_Lambda_void_Lambda_647_31ba3(
            lazy_name,
            InterpreterLoadGlobalAssembler_LdaGlobal_Lambda_207 { this_: this, name_operand_index },
        );
        let _lazy_name = rt::guard(lazy_name);
        AccessorAssembler::LoadGlobalIC(
            accessor_asm,
            TNode::<HeapObject>::new_T::<internal_Union_e13b5<FeedbackVector, Undefined>>(maybe_feedback_vector),
            lazy_slot,
            lazy_context,
            lazy_name,
            typeof_mode,
            &raw mut exit_point,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterLoadGlobalAssembler_LdaGlobal_Lambda_196 {
    pub this_: *mut InterpreterLoadGlobalAssembler,
}

impl InterpreterLoadGlobalAssembler_LdaGlobal_Lambda_196 {
    #[inline]
    pub unsafe fn call(this: *const Self, result: TNode<Object>) {
        InterpreterAssembler::SetAccumulator((*this).this_ as *mut InterpreterAssembler, result);
        InterpreterAssembler::Dispatch((*this).this_ as *mut InterpreterAssembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterLoadGlobalAssembler_LdaGlobal_Lambda_201 {
    pub this_: *mut InterpreterLoadGlobalAssembler,
    pub slot_operand_index: i32,
}

impl InterpreterLoadGlobalAssembler_LdaGlobal_Lambda_201 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode<TaggedIndex> {
        InterpreterAssembler::BytecodeOperandFeedbackSlotTaggedIndex(
            (*this).this_ as *mut InterpreterAssembler,
            (*this).slot_operand_index,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterLoadGlobalAssembler_LdaGlobal_Lambda_205 {
    pub this_: *mut InterpreterLoadGlobalAssembler,
}

impl InterpreterLoadGlobalAssembler_LdaGlobal_Lambda_205 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode<Context> {
        InterpreterAssembler::GetContext((*this).this_ as *mut InterpreterAssembler)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterLoadGlobalAssembler_LdaGlobal_Lambda_207 {
    pub this_: *mut InterpreterLoadGlobalAssembler,
    pub name_operand_index: i32,
}

impl InterpreterLoadGlobalAssembler_LdaGlobal_Lambda_207 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode<Name> {
        let name = <CodeAssembler_CheckedNode<Object, true>>::to_TNode_Name(&mut CodeAssembler::Cast_T::<Object>(
            (*this).this_ as *mut CodeAssembler,
            InterpreterAssembler::LoadConstantPoolEntryAtOperandIndex(
                (*this).this_ as *mut InterpreterAssembler,
                (*this).name_operand_index,
            ),
            rt::EMPTY.as_ptr(),
        ));
        name
    }
}

/// LdaGlobal <name_index> <slot>
///
/// Load the global with name in constant pool entry <name_index> into the
/// accumulator using FeedBackVector slot <slot> outside of a typeof.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct LdaGlobalAssembler {
    pub base: InterpreterLoadGlobalAssembler,
}

impl rt::Destroy for LdaGlobalAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut LdaGlobalAssembler) { LdaGlobalAssembler::dtor(this) }
}

impl LdaGlobalAssembler {
    pub unsafe fn Generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        // LdaGlobal <name_index> <slot>
        //
        // Load the global with name in constant pool entry <name_index> into the
        // accumulator using FeedBackVector slot <slot> outside of a typeof.
        rt::local!(assembler, Self);
        Self::ctor(assembler, state, bytecode::kLdaGlobal, scale);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"LdaGlobal".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            222,
        );
        Self::GenerateImpl(assembler);
    }

    pub unsafe fn GenerateImpl(this: *mut Self) {
        InterpreterLoadGlobalAssembler::LdaGlobal(
            this as *mut InterpreterLoadGlobalAssembler,
            LdaGlobalAssembler_GenerateImpl_kSlotOperandIndex,
            LdaGlobalAssembler_GenerateImpl_kNameOperandIndex,
            typeof_mode::kNotInside,
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterLoadGlobalAssembler::ctor(this as *mut InterpreterLoadGlobalAssembler, state, bytecode, scale);
        // LdaGlobal <name_index> <slot>
        //
        // Load the global with name in constant pool entry <name_index> into the
        // accumulator using FeedBackVector slot <slot> outside of a typeof.
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        InterpreterLoadGlobalAssembler::dtor(this as *mut InterpreterLoadGlobalAssembler);
    }
}

pub const LdaGlobalAssembler_GenerateImpl_kNameOperandIndex: i32 = 0;

pub const LdaGlobalAssembler_GenerateImpl_kSlotOperandIndex: i32 = 1;

/// LdaGlobalInsideTypeof <name_index> <slot>
///
/// Load the global with name in constant pool entry <name_index> into the
/// accumulator using FeedBackVector slot <slot> inside of a typeof.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct LdaGlobalInsideTypeofAssembler {
    pub base: InterpreterLoadGlobalAssembler,
}

impl rt::Destroy for LdaGlobalInsideTypeofAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut LdaGlobalInsideTypeofAssembler) { LdaGlobalInsideTypeofAssembler::dtor(this) }
}

impl LdaGlobalInsideTypeofAssembler {
    pub unsafe fn Generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        // LdaGlobalInsideTypeof <name_index> <slot>
        //
        // Load the global with name in constant pool entry <name_index> into the
        // accumulator using FeedBackVector slot <slot> inside of a typeof.
        rt::local!(assembler, Self);
        Self::ctor(assembler, state, bytecode::kLdaGlobalInsideTypeof, scale);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"LdaGlobalInsideTypeof".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            233,
        );
        Self::GenerateImpl(assembler);
    }

    pub unsafe fn GenerateImpl(this: *mut Self) {
        InterpreterLoadGlobalAssembler::LdaGlobal(
            this as *mut InterpreterLoadGlobalAssembler,
            LdaGlobalInsideTypeofAssembler_GenerateImpl_kSlotOperandIndex,
            LdaGlobalInsideTypeofAssembler_GenerateImpl_kNameOperandIndex,
            typeof_mode::kInside,
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterLoadGlobalAssembler::ctor(this as *mut InterpreterLoadGlobalAssembler, state, bytecode, scale);
        // LdaGlobalInsideTypeof <name_index> <slot>
        //
        // Load the global with name in constant pool entry <name_index> into the
        // accumulator using FeedBackVector slot <slot> inside of a typeof.
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        InterpreterLoadGlobalAssembler::dtor(this as *mut InterpreterLoadGlobalAssembler);
    }
}

pub const LdaGlobalInsideTypeofAssembler_GenerateImpl_kNameOperandIndex: i32 = 0;

pub const LdaGlobalInsideTypeofAssembler_GenerateImpl_kSlotOperandIndex: i32 = 1;

/// StaGlobal <name_index> <slot>
///
/// Store the value in the accumulator into the global with name in constant pool
/// entry <name_index> using FeedBackVector slot <slot>.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct StaGlobalAssembler {
    pub base: InterpreterAssembler,
}

impl rt::Destroy for StaGlobalAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut StaGlobalAssembler) { StaGlobalAssembler::dtor(this) }
}

impl StaGlobalAssembler {
    pub unsafe fn Generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        // StaGlobal <name_index> <slot>
        //
        // Store the value in the accumulator into the global with name in constant pool
        // entry <name_index> using FeedBackVector slot <slot>.
        rt::local!(assembler, Self);
        Self::ctor(assembler, state, bytecode::kStaGlobal, scale);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"StaGlobal".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            244,
        );
        Self::GenerateImpl(assembler);
    }

    pub unsafe fn GenerateImpl(this: *mut Self) {
        let context = InterpreterAssembler::GetContext(this as *mut InterpreterAssembler);
        // Store the global via the StoreGlobalIC.
        let name = <CodeAssembler_CheckedNode<Object, true>>::to_TNode_Name(&mut CodeAssembler::Cast_T::<Object>(
            this as *mut CodeAssembler,
            InterpreterAssembler::LoadConstantPoolEntryAtOperandIndex(this as *mut InterpreterAssembler, 0),
            rt::EMPTY.as_ptr(),
        ));
        let value = InterpreterAssembler::GetAccumulator(this as *mut InterpreterAssembler);
        let slot = InterpreterAssembler::BytecodeOperandFeedbackSlotTaggedIndex(this as *mut InterpreterAssembler, 1);
        let maybe_vector = TNode::<HeapObject>::new_T::<internal_Union_e13b5<FeedbackVector, Undefined>>(
            InterpreterAssembler::LoadFeedbackVector(this as *mut InterpreterAssembler),
        );
        let result = CodeAssembler::CallBuiltin_Builtin_TNode_Object_T_T_T_T_1449::<
            Name,
            Object,
            TaggedIndex,
            HeapObject,
            Object,
        >(
            this as *mut CodeAssembler,
            builtin::StoreGlobalIC,
            TNode::<Object>::new_T::<Context>(context),
            name,
            value,
            slot,
            maybe_vector,
        );
        // To avoid special logic in the deoptimizer to re-materialize the value in
        // the accumulator, we clobber the accumulator after the IC call. It
        // doesn't really matter what we write to the accumulator here, since we
        // restore to the correct value on the outside. Storing the result means we
        // don't need to keep unnecessary state alive across the callstub.
        InterpreterAssembler::ClobberAccumulator(this as *mut InterpreterAssembler, result);
        InterpreterAssembler::Dispatch(this as *mut InterpreterAssembler);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::ctor(this as *mut InterpreterAssembler, state, bytecode, scale);
        // StaGlobal <name_index> <slot>
        //
        // Store the value in the accumulator into the global with name in constant pool
        // entry <name_index> using FeedBackVector slot <slot>.
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { InterpreterAssembler::dtor(this as *mut InterpreterAssembler); }
}

/// LdaContextSlotNoCell <context> <slot_index> <depth>
///
/// Load the object in |slot_index| of the context at |depth| in the context
/// chain starting at |context| into the accumulator.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct LdaContextSlotNoCellAssembler {
    pub base: InterpreterAssembler,
}

impl rt::Destroy for LdaContextSlotNoCellAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut LdaContextSlotNoCellAssembler) { LdaContextSlotNoCellAssembler::dtor(this) }
}

impl LdaContextSlotNoCellAssembler {
    pub unsafe fn Generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        // LdaContextSlotNoCell <context> <slot_index> <depth>
        //
        // Load the object in |slot_index| of the context at |depth| in the context
        // chain starting at |context| into the accumulator.
        rt::local!(assembler, Self);
        Self::ctor(assembler, state, bytecode::kLdaContextSlotNoCell, scale);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"LdaContextSlotNoCell".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            269,
        );
        Self::GenerateImpl(assembler);
    }

    pub unsafe fn GenerateImpl(this: *mut Self) {
        let context =
            <CodeAssembler_CheckedNode<Object, true>>::to_TNode_Context(&mut CodeAssembler::Cast_T::<Object>(
                this as *mut CodeAssembler,
                InterpreterAssembler::LoadRegisterAtOperandIndex(this as *mut InterpreterAssembler, 0),
                rt::EMPTY.as_ptr(),
            ));
        let slot_index = CodeAssembler::Signed(
            this as *mut CodeAssembler,
            TNode::<WordT>::new_T::<UintPtrT>(InterpreterAssembler::BytecodeOperandContextSlot(
                this as *mut InterpreterAssembler,
                1,
            )),
        );
        let depth = InterpreterAssembler::BytecodeOperandUImm(this as *mut InterpreterAssembler, 2);
        let slot_context = InterpreterAssembler::GetContextAtDepth(this as *mut InterpreterAssembler, context, depth);
        let result = TorqueGeneratedExportedMacrosAssembler::LoadContextElementNoCell_TNode_IntPtrT(
            &raw mut (*this).base.base.base_TorqueGeneratedExportedMacrosAssembler,
            slot_context,
            slot_index,
        );
        InterpreterAssembler::SetAccumulator(this as *mut InterpreterAssembler, result);
        InterpreterAssembler::Dispatch(this as *mut InterpreterAssembler);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::ctor(this as *mut InterpreterAssembler, state, bytecode, scale);
        // LdaContextSlotNoCell <context> <slot_index> <depth>
        //
        // Load the object in |slot_index| of the context at |depth| in the context
        // chain starting at |context| into the accumulator.
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { InterpreterAssembler::dtor(this as *mut InterpreterAssembler); }
}

/// LdaContextSlot <context> <slot_index> <depth>
///
/// Load the object in |slot_index| of the context at |depth| in the context
/// chain starting at |context| into the accumulator.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct LdaContextSlotAssembler {
    pub base: InterpreterAssembler,
}

impl rt::Destroy for LdaContextSlotAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut LdaContextSlotAssembler) { LdaContextSlotAssembler::dtor(this) }
}

impl LdaContextSlotAssembler {
    pub unsafe fn Generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        // LdaContextSlot <context> <slot_index> <depth>
        //
        // Load the object in |slot_index| of the context at |depth| in the context
        // chain starting at |context| into the accumulator.
        rt::local!(assembler, Self);
        Self::ctor(assembler, state, bytecode::kLdaContextSlot, scale);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"LdaContextSlot".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            283,
        );
        Self::GenerateImpl(assembler);
    }

    pub unsafe fn GenerateImpl(this: *mut Self) {
        let context =
            <CodeAssembler_CheckedNode<Object, true>>::to_TNode_Context(&mut CodeAssembler::Cast_T::<Object>(
                this as *mut CodeAssembler,
                InterpreterAssembler::LoadRegisterAtOperandIndex(this as *mut InterpreterAssembler, 0),
                rt::EMPTY.as_ptr(),
            ));
        let slot_index = CodeAssembler::Signed(
            this as *mut CodeAssembler,
            TNode::<WordT>::new_T::<UintPtrT>(InterpreterAssembler::BytecodeOperandContextSlot(
                this as *mut InterpreterAssembler,
                1,
            )),
        );
        let depth = InterpreterAssembler::BytecodeOperandUImm(this as *mut InterpreterAssembler, 2);
        let slot_context = InterpreterAssembler::GetContextAtDepth(this as *mut InterpreterAssembler, context, depth);
        let result = TorqueGeneratedExportedMacrosAssembler::LoadContextElement_TNode_IntPtrT(
            &raw mut (*this).base.base.base_TorqueGeneratedExportedMacrosAssembler,
            slot_context,
            slot_index,
        );
        InterpreterAssembler::SetAccumulator(this as *mut InterpreterAssembler, result);
        InterpreterAssembler::Dispatch(this as *mut InterpreterAssembler);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::ctor(this as *mut InterpreterAssembler, state, bytecode, scale);
        // LdaContextSlot <context> <slot_index> <depth>
        //
        // Load the object in |slot_index| of the context at |depth| in the context
        // chain starting at |context| into the accumulator.
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { InterpreterAssembler::dtor(this as *mut InterpreterAssembler); }
}

/// LdaImmutableContextSlot <context> <slot_index> <depth>
///
/// Load the object in |slot_index| of the context at |depth| in the context
/// chain starting at |context| into the accumulator.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct LdaImmutableContextSlotAssembler {
    pub base: InterpreterAssembler,
}

impl rt::Destroy for LdaImmutableContextSlotAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut LdaImmutableContextSlotAssembler) { LdaImmutableContextSlotAssembler::dtor(this) }
}

impl LdaImmutableContextSlotAssembler {
    pub unsafe fn Generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        // LdaImmutableContextSlot <context> <slot_index> <depth>
        //
        // Load the object in |slot_index| of the context at |depth| in the context
        // chain starting at |context| into the accumulator.
        rt::local!(assembler, Self);
        Self::ctor(assembler, state, bytecode::kLdaImmutableContextSlot, scale);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"LdaImmutableContextSlot".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            297,
        );
        Self::GenerateImpl(assembler);
    }

    pub unsafe fn GenerateImpl(this: *mut Self) {
        let context =
            <CodeAssembler_CheckedNode<Object, true>>::to_TNode_Context(&mut CodeAssembler::Cast_T::<Object>(
                this as *mut CodeAssembler,
                InterpreterAssembler::LoadRegisterAtOperandIndex(this as *mut InterpreterAssembler, 0),
                rt::EMPTY.as_ptr(),
            ));
        let slot_index = CodeAssembler::Signed(
            this as *mut CodeAssembler,
            TNode::<WordT>::new_T::<UintPtrT>(InterpreterAssembler::BytecodeOperandContextSlot(
                this as *mut InterpreterAssembler,
                1,
            )),
        );
        let depth = InterpreterAssembler::BytecodeOperandUImm(this as *mut InterpreterAssembler, 2);
        let slot_context = InterpreterAssembler::GetContextAtDepth(this as *mut InterpreterAssembler, context, depth);
        let result = TorqueGeneratedExportedMacrosAssembler::LoadContextElementNoCell_TNode_IntPtrT(
            &raw mut (*this).base.base.base_TorqueGeneratedExportedMacrosAssembler,
            slot_context,
            slot_index,
        );
        InterpreterAssembler::SetAccumulator(this as *mut InterpreterAssembler, result);
        InterpreterAssembler::Dispatch(this as *mut InterpreterAssembler);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::ctor(this as *mut InterpreterAssembler, state, bytecode, scale);
        // LdaImmutableContextSlot <context> <slot_index> <depth>
        //
        // Load the object in |slot_index| of the context at |depth| in the context
        // chain starting at |context| into the accumulator.
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { InterpreterAssembler::dtor(this as *mut InterpreterAssembler); }
}

/// LdaCurrentContextSlotNoCell <slot_index>
///
/// Load the object in |slot_index| of the current context into the accumulator.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct LdaCurrentContextSlotNoCellAssembler {
    pub base: InterpreterAssembler,
}

impl rt::Destroy for LdaCurrentContextSlotNoCellAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut LdaCurrentContextSlotNoCellAssembler) {
        LdaCurrentContextSlotNoCellAssembler::dtor(this)
    }
}

impl LdaCurrentContextSlotNoCellAssembler {
    pub unsafe fn Generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        // LdaCurrentContextSlotNoCell <slot_index>
        //
        // Load the object in |slot_index| of the current context into the accumulator.
        rt::local!(assembler, Self);
        Self::ctor(assembler, state, bytecode::kLdaCurrentContextSlotNoCell, scale);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"LdaCurrentContextSlotNoCell".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            310,
        );
        Self::GenerateImpl(assembler);
    }

    pub unsafe fn GenerateImpl(this: *mut Self) {
        let slot_index = CodeAssembler::Signed(
            this as *mut CodeAssembler,
            TNode::<WordT>::new_T::<UintPtrT>(InterpreterAssembler::BytecodeOperandContextSlot(
                this as *mut InterpreterAssembler,
                0,
            )),
        );
        let slot_context = InterpreterAssembler::GetContext(this as *mut InterpreterAssembler);
        let result = TorqueGeneratedExportedMacrosAssembler::LoadContextElementNoCell_TNode_IntPtrT(
            &raw mut (*this).base.base.base_TorqueGeneratedExportedMacrosAssembler,
            slot_context,
            slot_index,
        );
        InterpreterAssembler::SetAccumulator(this as *mut InterpreterAssembler, result);
        InterpreterAssembler::Dispatch(this as *mut InterpreterAssembler);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::ctor(this as *mut InterpreterAssembler, state, bytecode, scale);
        // LdaCurrentContextSlotNoCell <slot_index>
        //
        // Load the object in |slot_index| of the current context into the accumulator.
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { InterpreterAssembler::dtor(this as *mut InterpreterAssembler); }
}

/// LdaCurrentContextSlot <slot_index>
///
/// Load the object in |slot_index| of the current context into the accumulator.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct LdaCurrentContextSlotAssembler {
    pub base: InterpreterAssembler,
}

impl rt::Destroy for LdaCurrentContextSlotAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut LdaCurrentContextSlotAssembler) { LdaCurrentContextSlotAssembler::dtor(this) }
}

impl LdaCurrentContextSlotAssembler {
    pub unsafe fn Generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        // LdaCurrentContextSlot <slot_index>
        //
        // Load the object in |slot_index| of the current context into the accumulator.
        rt::local!(assembler, Self);
        Self::ctor(assembler, state, bytecode::kLdaCurrentContextSlot, scale);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"LdaCurrentContextSlot".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            321,
        );
        Self::GenerateImpl(assembler);
    }

    pub unsafe fn GenerateImpl(this: *mut Self) {
        let slot_index = CodeAssembler::Signed(
            this as *mut CodeAssembler,
            TNode::<WordT>::new_T::<UintPtrT>(InterpreterAssembler::BytecodeOperandContextSlot(
                this as *mut InterpreterAssembler,
                0,
            )),
        );
        let slot_context = InterpreterAssembler::GetContext(this as *mut InterpreterAssembler);
        let result = TorqueGeneratedExportedMacrosAssembler::LoadContextElement_TNode_IntPtrT(
            &raw mut (*this).base.base.base_TorqueGeneratedExportedMacrosAssembler,
            slot_context,
            slot_index,
        );
        InterpreterAssembler::SetAccumulator(this as *mut InterpreterAssembler, result);
        InterpreterAssembler::Dispatch(this as *mut InterpreterAssembler);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::ctor(this as *mut InterpreterAssembler, state, bytecode, scale);
        // LdaCurrentContextSlot <slot_index>
        //
        // Load the object in |slot_index| of the current context into the accumulator.
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { InterpreterAssembler::dtor(this as *mut InterpreterAssembler); }
}

/// LdaImmutableCurrentContextSlot <slot_index>
///
/// Load the object in |slot_index| of the current context into the accumulator.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct LdaImmutableCurrentContextSlotAssembler {
    pub base: InterpreterAssembler,
}

impl rt::Destroy for LdaImmutableCurrentContextSlotAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut LdaImmutableCurrentContextSlotAssembler) {
        LdaImmutableCurrentContextSlotAssembler::dtor(this)
    }
}

impl LdaImmutableCurrentContextSlotAssembler {
    pub unsafe fn Generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        // LdaImmutableCurrentContextSlot <slot_index>
        //
        // Load the object in |slot_index| of the current context into the accumulator.
        rt::local!(assembler, Self);
        Self::ctor(assembler, state, bytecode::kLdaImmutableCurrentContextSlot, scale);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"LdaImmutableCurrentContextSlot".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            332,
        );
        Self::GenerateImpl(assembler);
    }

    pub unsafe fn GenerateImpl(this: *mut Self) {
        let slot_index = CodeAssembler::Signed(
            this as *mut CodeAssembler,
            TNode::<WordT>::new_T::<UintPtrT>(InterpreterAssembler::BytecodeOperandContextSlot(
                this as *mut InterpreterAssembler,
                0,
            )),
        );
        let slot_context = InterpreterAssembler::GetContext(this as *mut InterpreterAssembler);
        let result = TorqueGeneratedExportedMacrosAssembler::LoadContextElementNoCell_TNode_IntPtrT(
            &raw mut (*this).base.base.base_TorqueGeneratedExportedMacrosAssembler,
            slot_context,
            slot_index,
        );
        InterpreterAssembler::SetAccumulator(this as *mut InterpreterAssembler, result);
        InterpreterAssembler::Dispatch(this as *mut InterpreterAssembler);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::ctor(this as *mut InterpreterAssembler, state, bytecode, scale);
        // LdaImmutableCurrentContextSlot <slot_index>
        //
        // Load the object in |slot_index| of the current context into the accumulator.
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { InterpreterAssembler::dtor(this as *mut InterpreterAssembler); }
}

/// StaContextSlotNoCell <context> <slot_index> <depth>
///
/// Stores the object in the accumulator into |slot_index| of the context at
/// |depth| in the context chain starting at |context|.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct StaContextSlotNoCellAssembler {
    pub base: InterpreterAssembler,
}

impl rt::Destroy for StaContextSlotNoCellAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut StaContextSlotNoCellAssembler) { StaContextSlotNoCellAssembler::dtor(this) }
}

impl StaContextSlotNoCellAssembler {
    pub unsafe fn Generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        // StaContextSlotNoCell <context> <slot_index> <depth>
        //
        // Stores the object in the accumulator into |slot_index| of the context at
        // |depth| in the context chain starting at |context|.
        rt::local!(assembler, Self);
        Self::ctor(assembler, state, bytecode::kStaContextSlotNoCell, scale);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"StaContextSlotNoCell".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            344,
        );
        Self::GenerateImpl(assembler);
    }

    pub unsafe fn GenerateImpl(this: *mut Self) {
        let value = InterpreterAssembler::GetAccumulator(this as *mut InterpreterAssembler);
        let context =
            <CodeAssembler_CheckedNode<Object, true>>::to_TNode_Context(&mut CodeAssembler::Cast_T::<Object>(
                this as *mut CodeAssembler,
                InterpreterAssembler::LoadRegisterAtOperandIndex(this as *mut InterpreterAssembler, 0),
                rt::EMPTY.as_ptr(),
            ));
        let slot_index = CodeAssembler::Signed(
            this as *mut CodeAssembler,
            TNode::<WordT>::new_T::<UintPtrT>(InterpreterAssembler::BytecodeOperandContextSlot(
                this as *mut InterpreterAssembler,
                1,
            )),
        );
        let depth = InterpreterAssembler::BytecodeOperandUImm(this as *mut InterpreterAssembler, 2);
        let slot_context = InterpreterAssembler::GetContextAtDepth(this as *mut InterpreterAssembler, context, depth);
        TorqueGeneratedExportedMacrosAssembler::StoreContextElementNoCell_TNode_IntPtrT(
            &raw mut (*this).base.base.base_TorqueGeneratedExportedMacrosAssembler,
            slot_context,
            slot_index,
            value,
        );
        InterpreterAssembler::Dispatch(this as *mut InterpreterAssembler);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::ctor(this as *mut InterpreterAssembler, state, bytecode, scale);
        // StaContextSlotNoCell <context> <slot_index> <depth>
        //
        // Stores the object in the accumulator into |slot_index| of the context at
        // |depth| in the context chain starting at |context|.
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { InterpreterAssembler::dtor(this as *mut InterpreterAssembler); }
}

/// StaCurrentContextSlotNoCell <slot_index>
///
/// Stores the object in the accumulator into |slot_index| of the current
/// context.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct StaCurrentContextSlotNoCellAssembler {
    pub base: InterpreterAssembler,
}

impl rt::Destroy for StaCurrentContextSlotNoCellAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut StaCurrentContextSlotNoCellAssembler) {
        StaCurrentContextSlotNoCellAssembler::dtor(this)
    }
}

impl StaCurrentContextSlotNoCellAssembler {
    pub unsafe fn Generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        // StaCurrentContextSlotNoCell <slot_index>
        //
        // Stores the object in the accumulator into |slot_index| of the current
        // context.
        rt::local!(assembler, Self);
        Self::ctor(assembler, state, bytecode::kStaCurrentContextSlotNoCell, scale);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"StaCurrentContextSlotNoCell".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            358,
        );
        Self::GenerateImpl(assembler);
    }

    pub unsafe fn GenerateImpl(this: *mut Self) {
        let value = InterpreterAssembler::GetAccumulator(this as *mut InterpreterAssembler);
        let slot_index = CodeAssembler::Signed(
            this as *mut CodeAssembler,
            TNode::<WordT>::new_T::<UintPtrT>(InterpreterAssembler::BytecodeOperandContextSlot(
                this as *mut InterpreterAssembler,
                0,
            )),
        );
        let slot_context = InterpreterAssembler::GetContext(this as *mut InterpreterAssembler);
        TorqueGeneratedExportedMacrosAssembler::StoreContextElementNoCell_TNode_IntPtrT(
            &raw mut (*this).base.base.base_TorqueGeneratedExportedMacrosAssembler,
            slot_context,
            slot_index,
            value,
        );
        InterpreterAssembler::Dispatch(this as *mut InterpreterAssembler);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::ctor(this as *mut InterpreterAssembler, state, bytecode, scale);
        // StaCurrentContextSlotNoCell <slot_index>
        //
        // Stores the object in the accumulator into |slot_index| of the current
        // context.
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { InterpreterAssembler::dtor(this as *mut InterpreterAssembler); }
}

/// StaContextSlot <context> <slot_index> <depth>
///
/// Stores the object in the accumulator into |slot_index| of the script context
/// at |depth| in the context chain starting at |context|.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct StaContextSlotAssembler {
    pub base: InterpreterAssembler,
}

impl rt::Destroy for StaContextSlotAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut StaContextSlotAssembler) { StaContextSlotAssembler::dtor(this) }
}

impl StaContextSlotAssembler {
    pub unsafe fn Generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        // StaContextSlot <context> <slot_index> <depth>
        //
        // Stores the object in the accumulator into |slot_index| of the script context
        // at |depth| in the context chain starting at |context|.
        rt::local!(assembler, Self);
        Self::ctor(assembler, state, bytecode::kStaContextSlot, scale);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"StaContextSlot".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            370,
        );
        Self::GenerateImpl(assembler);
    }

    pub unsafe fn GenerateImpl(this: *mut Self) {
        let value = InterpreterAssembler::GetAccumulator(this as *mut InterpreterAssembler);
        let context =
            <CodeAssembler_CheckedNode<Object, true>>::to_TNode_Context(&mut CodeAssembler::Cast_T::<Object>(
                this as *mut CodeAssembler,
                InterpreterAssembler::LoadRegisterAtOperandIndex(this as *mut InterpreterAssembler, 0),
                rt::EMPTY.as_ptr(),
            ));
        let slot_index = CodeAssembler::Signed(
            this as *mut CodeAssembler,
            TNode::<WordT>::new_T::<UintPtrT>(InterpreterAssembler::BytecodeOperandContextSlot(
                this as *mut InterpreterAssembler,
                1,
            )),
        );
        let depth = InterpreterAssembler::BytecodeOperandUImm(this as *mut InterpreterAssembler, 2);
        let slot_context = InterpreterAssembler::GetContextAtDepth(this as *mut InterpreterAssembler, context, depth);
        TorqueGeneratedExportedMacrosAssembler::StoreContextElement_TNode_IntPtrT(
            &raw mut (*this).base.base.base_TorqueGeneratedExportedMacrosAssembler,
            slot_context,
            slot_index,
            value,
        );
        InterpreterAssembler::Dispatch(this as *mut InterpreterAssembler);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::ctor(this as *mut InterpreterAssembler, state, bytecode, scale);
        // StaContextSlot <context> <slot_index> <depth>
        //
        // Stores the object in the accumulator into |slot_index| of the script context
        // at |depth| in the context chain starting at |context|.
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { InterpreterAssembler::dtor(this as *mut InterpreterAssembler); }
}

/// StaCurrentContextSlot <slot_index>
///
/// Stores the object in the accumulator into |slot_index| of the current
/// context (which has to be a script context).
#[repr(C)]
#[derive(Clone, Copy)]
pub struct StaCurrentContextSlotAssembler {
    pub base: InterpreterAssembler,
}

impl rt::Destroy for StaCurrentContextSlotAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut StaCurrentContextSlotAssembler) { StaCurrentContextSlotAssembler::dtor(this) }
}

impl StaCurrentContextSlotAssembler {
    pub unsafe fn Generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        // StaCurrentContextSlot <slot_index>
        //
        // Stores the object in the accumulator into |slot_index| of the current
        // context (which has to be a script context).
        rt::local!(assembler, Self);
        Self::ctor(assembler, state, bytecode::kStaCurrentContextSlot, scale);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"StaCurrentContextSlot".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            384,
        );
        Self::GenerateImpl(assembler);
    }

    pub unsafe fn GenerateImpl(this: *mut Self) {
        let value = InterpreterAssembler::GetAccumulator(this as *mut InterpreterAssembler);
        let slot_index = CodeAssembler::Signed(
            this as *mut CodeAssembler,
            TNode::<WordT>::new_T::<UintPtrT>(InterpreterAssembler::BytecodeOperandContextSlot(
                this as *mut InterpreterAssembler,
                0,
            )),
        );
        let slot_context = InterpreterAssembler::GetContext(this as *mut InterpreterAssembler);
        TorqueGeneratedExportedMacrosAssembler::StoreContextElement_TNode_IntPtrT(
            &raw mut (*this).base.base.base_TorqueGeneratedExportedMacrosAssembler,
            slot_context,
            slot_index,
            value,
        );
        InterpreterAssembler::Dispatch(this as *mut InterpreterAssembler);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::ctor(this as *mut InterpreterAssembler, state, bytecode, scale);
        // StaCurrentContextSlot <slot_index>
        //
        // Stores the object in the accumulator into |slot_index| of the current
        // context (which has to be a script context).
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { InterpreterAssembler::dtor(this as *mut InterpreterAssembler); }
}

/// LdaLookupSlot <name_index>
///
/// Lookup the object with the name in constant pool entry |name_index|
/// dynamically.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct LdaLookupSlotAssembler {
    pub base: InterpreterAssembler,
}

impl rt::Destroy for LdaLookupSlotAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut LdaLookupSlotAssembler) { LdaLookupSlotAssembler::dtor(this) }
}

impl LdaLookupSlotAssembler {
    pub unsafe fn Generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        // LdaLookupSlot <name_index>
        //
        // Lookup the object with the name in constant pool entry |name_index|
        // dynamically.
        rt::local!(assembler, Self);
        Self::ctor(assembler, state, bytecode::kLdaLookupSlot, scale);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"LdaLookupSlot".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            396,
        );
        Self::GenerateImpl(assembler);
    }

    pub unsafe fn GenerateImpl(this: *mut Self) {
        let name = <CodeAssembler_CheckedNode<Object, true>>::to_TNode_Name(&mut CodeAssembler::Cast_T::<Object>(
            this as *mut CodeAssembler,
            InterpreterAssembler::LoadConstantPoolEntryAtOperandIndex(this as *mut InterpreterAssembler, 0),
            rt::EMPTY.as_ptr(),
        ));
        let context = InterpreterAssembler::GetContext(this as *mut InterpreterAssembler);
        let result = CodeAssembler::CallRuntime_FunctionId_TNode_Object_T_1410::<Name, Object>(
            this as *mut CodeAssembler,
            Runtime::kLoadLookupSlot,
            TNode::<Object>::new_T::<Context>(context),
            name,
        );
        InterpreterAssembler::SetAccumulator(this as *mut InterpreterAssembler, result);
        InterpreterAssembler::Dispatch(this as *mut InterpreterAssembler);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::ctor(this as *mut InterpreterAssembler, state, bytecode, scale);
        // LdaLookupSlot <name_index>
        //
        // Lookup the object with the name in constant pool entry |name_index|
        // dynamically.
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { InterpreterAssembler::dtor(this as *mut InterpreterAssembler); }
}

/// LdaLookupSlotInsideTypeof <name_index>
///
/// Lookup the object with the name in constant pool entry |name_index|
/// dynamically without causing a NoReferenceError.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct LdaLookupSlotInsideTypeofAssembler {
    pub base: InterpreterAssembler,
}

impl rt::Destroy for LdaLookupSlotInsideTypeofAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut LdaLookupSlotInsideTypeofAssembler) { LdaLookupSlotInsideTypeofAssembler::dtor(this) }
}

impl LdaLookupSlotInsideTypeofAssembler {
    pub unsafe fn Generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        // LdaLookupSlotInsideTypeof <name_index>
        //
        // Lookup the object with the name in constant pool entry |name_index|
        // dynamically without causing a NoReferenceError.
        rt::local!(assembler, Self);
        Self::ctor(assembler, state, bytecode::kLdaLookupSlotInsideTypeof, scale);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"LdaLookupSlotInsideTypeof".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            408,
        );
        Self::GenerateImpl(assembler);
    }

    pub unsafe fn GenerateImpl(this: *mut Self) {
        let name = <CodeAssembler_CheckedNode<Object, true>>::to_TNode_Name(&mut CodeAssembler::Cast_T::<Object>(
            this as *mut CodeAssembler,
            InterpreterAssembler::LoadConstantPoolEntryAtOperandIndex(this as *mut InterpreterAssembler, 0),
            rt::EMPTY.as_ptr(),
        ));
        let context = InterpreterAssembler::GetContext(this as *mut InterpreterAssembler);
        let result = CodeAssembler::CallRuntime_FunctionId_TNode_Object_T_1410::<Name, Object>(
            this as *mut CodeAssembler,
            Runtime::kLoadLookupSlotInsideTypeof,
            TNode::<Object>::new_T::<Context>(context),
            name,
        );
        InterpreterAssembler::SetAccumulator(this as *mut InterpreterAssembler, result);
        InterpreterAssembler::Dispatch(this as *mut InterpreterAssembler);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::ctor(this as *mut InterpreterAssembler, state, bytecode, scale);
        // LdaLookupSlotInsideTypeof <name_index>
        //
        // Lookup the object with the name in constant pool entry |name_index|
        // dynamically without causing a NoReferenceError.
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { InterpreterAssembler::dtor(this as *mut InterpreterAssembler); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterLookupContextSlotAssembler {
    pub base: InterpreterAssembler,
}

impl InterpreterLookupContextSlotAssembler {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { InterpreterAssembler::dtor(this as *mut InterpreterAssembler); }

    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        state: *mut CodeAssemblerState,
        bytecode: Bytecode,
        operand_scale: OperandScale,
    ) {
        InterpreterAssembler::ctor(this as *mut InterpreterAssembler, state, bytecode, operand_scale);
    }

    #[inline]
    pub unsafe fn LookupContextSlot(this: *mut Self, function_id: Runtime_FunctionId, kind: ContextMode) {
        let context = InterpreterAssembler::GetContext(this as *mut InterpreterAssembler);
        let slot_index = CodeAssembler::Signed(
            this as *mut CodeAssembler,
            TNode::<WordT>::new_T::<UintPtrT>(InterpreterAssembler::BytecodeOperandContextSlot(
                this as *mut InterpreterAssembler,
                1,
            )),
        );
        let depth = InterpreterAssembler::BytecodeOperandUImm(this as *mut InterpreterAssembler, 2);
        rt::local!(slowpath, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(slowpath, this as *mut CodeAssembler, CodeAssemblerLabel::kDeferred);
        let _slowpath = rt::guard(slowpath);
        // Check for context extensions to allow the fast path.
        let slot_context = CodeStubAssembler::GotoIfHasContextExtensionUpToDepth(
            this as *mut CodeStubAssembler,
            context,
            depth,
            slowpath,
        );
        // Fast path does a normal load context.
        let result: TNode<Object> = if kind == context_mode::kHasContextCells {
            TorqueGeneratedExportedMacrosAssembler::LoadContextElement_TNode_IntPtrT(
                &raw mut (*this).base.base.base_TorqueGeneratedExportedMacrosAssembler,
                slot_context,
                slot_index,
            )
        } else {
            TorqueGeneratedExportedMacrosAssembler::LoadContextElementNoCell_TNode_IntPtrT(
                &raw mut (*this).base.base.base_TorqueGeneratedExportedMacrosAssembler,
                slot_context,
                slot_index,
            )
        };
        InterpreterAssembler::SetAccumulator(this as *mut InterpreterAssembler, result);
        InterpreterAssembler::Dispatch(this as *mut InterpreterAssembler);
        // Slow path when we have to call out to the runtime.
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, slowpath);
        let name = <CodeAssembler_CheckedNode<Object, true>>::to_TNode_Name(&mut CodeAssembler::Cast_T::<Object>(
            this as *mut CodeAssembler,
            InterpreterAssembler::LoadConstantPoolEntryAtOperandIndex(this as *mut InterpreterAssembler, 0),
            rt::EMPTY.as_ptr(),
        ));
        let result = CodeAssembler::CallRuntime_FunctionId_TNode_Object_T_1410::<Name, Object>(
            this as *mut CodeAssembler,
            function_id,
            TNode::<Object>::new_T::<Context>(context),
            name,
        );
        InterpreterAssembler::SetAccumulator(this as *mut InterpreterAssembler, result);
        InterpreterAssembler::Dispatch(this as *mut InterpreterAssembler);
    }
}

/// LdaLookupContextSlot <name_index>
///
/// Lookup the object with the name in constant pool entry |name_index|
/// dynamically.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct LdaLookupContextSlotNoCellAssembler {
    pub base: InterpreterLookupContextSlotAssembler,
}

impl rt::Destroy for LdaLookupContextSlotNoCellAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut LdaLookupContextSlotNoCellAssembler) {
        LdaLookupContextSlotNoCellAssembler::dtor(this)
    }
}

impl LdaLookupContextSlotNoCellAssembler {
    pub unsafe fn Generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        // LdaLookupContextSlot <name_index>
        //
        // Lookup the object with the name in constant pool entry |name_index|
        // dynamically.
        rt::local!(assembler, Self);
        Self::ctor(assembler, state, bytecode::kLdaLookupContextSlotNoCell, scale);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"LdaLookupContextSlotNoCell".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            461,
        );
        Self::GenerateImpl(assembler);
    }

    pub unsafe fn GenerateImpl(this: *mut Self) {
        InterpreterLookupContextSlotAssembler::LookupContextSlot(
            this as *mut InterpreterLookupContextSlotAssembler,
            Runtime::kLoadLookupSlot,
            context_mode::kNoContextCells,
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterLookupContextSlotAssembler::ctor(
            this as *mut InterpreterLookupContextSlotAssembler,
            state,
            bytecode,
            scale,
        );
        // LdaLookupContextSlot <name_index>
        //
        // Lookup the object with the name in constant pool entry |name_index|
        // dynamically.
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        InterpreterLookupContextSlotAssembler::dtor(this as *mut InterpreterLookupContextSlotAssembler);
    }
}

/// LdaLookupContextSlot <name_index>
///
/// Lookup the object with the name in constant pool entry |name_index|
/// dynamically.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct LdaLookupContextSlotAssembler {
    pub base: InterpreterLookupContextSlotAssembler,
}

impl rt::Destroy for LdaLookupContextSlotAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut LdaLookupContextSlotAssembler) { LdaLookupContextSlotAssembler::dtor(this) }
}

impl LdaLookupContextSlotAssembler {
    pub unsafe fn Generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        // LdaLookupContextSlot <name_index>
        //
        // Lookup the object with the name in constant pool entry |name_index|
        // dynamically.
        rt::local!(assembler, Self);
        Self::ctor(assembler, state, bytecode::kLdaLookupContextSlot, scale);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"LdaLookupContextSlot".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            469,
        );
        Self::GenerateImpl(assembler);
    }

    pub unsafe fn GenerateImpl(this: *mut Self) {
        InterpreterLookupContextSlotAssembler::LookupContextSlot(
            this as *mut InterpreterLookupContextSlotAssembler,
            Runtime::kLoadLookupSlot,
            context_mode::kHasContextCells,
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterLookupContextSlotAssembler::ctor(
            this as *mut InterpreterLookupContextSlotAssembler,
            state,
            bytecode,
            scale,
        );
        // LdaLookupContextSlot <name_index>
        //
        // Lookup the object with the name in constant pool entry |name_index|
        // dynamically.
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        InterpreterLookupContextSlotAssembler::dtor(this as *mut InterpreterLookupContextSlotAssembler);
    }
}

/// LdaLookupContextSlotInsideTypeof <name_index>
///
/// Lookup the object with the name in constant pool entry |name_index|
/// dynamically without causing a NoReferenceError.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct LdaLookupContextSlotNoCellInsideTypeofAssembler {
    pub base: InterpreterLookupContextSlotAssembler,
}

impl rt::Destroy for LdaLookupContextSlotNoCellInsideTypeofAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut LdaLookupContextSlotNoCellInsideTypeofAssembler) {
        LdaLookupContextSlotNoCellInsideTypeofAssembler::dtor(this)
    }
}

impl LdaLookupContextSlotNoCellInsideTypeofAssembler {
    pub unsafe fn Generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        // LdaLookupContextSlotInsideTypeof <name_index>
        //
        // Lookup the object with the name in constant pool entry |name_index|
        // dynamically without causing a NoReferenceError.
        rt::local!(assembler, Self);
        Self::ctor(assembler, state, bytecode::kLdaLookupContextSlotNoCellInsideTypeof, scale);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"LdaLookupContextSlotNoCellInsideTypeof".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            478,
        );
        Self::GenerateImpl(assembler);
    }

    pub unsafe fn GenerateImpl(this: *mut Self) {
        InterpreterLookupContextSlotAssembler::LookupContextSlot(
            this as *mut InterpreterLookupContextSlotAssembler,
            Runtime::kLoadLookupSlotInsideTypeof,
            context_mode::kNoContextCells,
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterLookupContextSlotAssembler::ctor(
            this as *mut InterpreterLookupContextSlotAssembler,
            state,
            bytecode,
            scale,
        );
        // LdaLookupContextSlotInsideTypeof <name_index>
        //
        // Lookup the object with the name in constant pool entry |name_index|
        // dynamically without causing a NoReferenceError.
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        InterpreterLookupContextSlotAssembler::dtor(this as *mut InterpreterLookupContextSlotAssembler);
    }
}

/// LdaLookupContextSlotInsideTypeof <name_index>
///
/// Lookup the object with the name in constant pool entry |name_index|
/// dynamically without causing a NoReferenceError.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct LdaLookupContextSlotInsideTypeofAssembler {
    pub base: InterpreterLookupContextSlotAssembler,
}

impl rt::Destroy for LdaLookupContextSlotInsideTypeofAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut LdaLookupContextSlotInsideTypeofAssembler) {
        LdaLookupContextSlotInsideTypeofAssembler::dtor(this)
    }
}

impl LdaLookupContextSlotInsideTypeofAssembler {
    pub unsafe fn Generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        // LdaLookupContextSlotInsideTypeof <name_index>
        //
        // Lookup the object with the name in constant pool entry |name_index|
        // dynamically without causing a NoReferenceError.
        rt::local!(assembler, Self);
        Self::ctor(assembler, state, bytecode::kLdaLookupContextSlotInsideTypeof, scale);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"LdaLookupContextSlotInsideTypeof".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            488,
        );
        Self::GenerateImpl(assembler);
    }

    pub unsafe fn GenerateImpl(this: *mut Self) {
        InterpreterLookupContextSlotAssembler::LookupContextSlot(
            this as *mut InterpreterLookupContextSlotAssembler,
            Runtime::kLoadLookupSlotInsideTypeof,
            context_mode::kHasContextCells,
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterLookupContextSlotAssembler::ctor(
            this as *mut InterpreterLookupContextSlotAssembler,
            state,
            bytecode,
            scale,
        );
        // LdaLookupContextSlotInsideTypeof <name_index>
        //
        // Lookup the object with the name in constant pool entry |name_index|
        // dynamically without causing a NoReferenceError.
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        InterpreterLookupContextSlotAssembler::dtor(this as *mut InterpreterLookupContextSlotAssembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterLookupGlobalAssembler {
    pub base: InterpreterLoadGlobalAssembler,
}

impl InterpreterLookupGlobalAssembler {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        InterpreterLoadGlobalAssembler::dtor(this as *mut InterpreterLoadGlobalAssembler);
    }

    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        state: *mut CodeAssemblerState,
        bytecode: Bytecode,
        operand_scale: OperandScale,
    ) {
        InterpreterLoadGlobalAssembler::ctor(
            this as *mut InterpreterLoadGlobalAssembler,
            state,
            bytecode,
            operand_scale,
        );
    }

    #[inline]
    pub unsafe fn LookupGlobalSlot(this: *mut Self, function_id: Runtime_FunctionId) {
        let context = InterpreterAssembler::GetContext(this as *mut InterpreterAssembler);
        let depth = InterpreterAssembler::BytecodeOperandUImm(this as *mut InterpreterAssembler, 2);
        rt::local!(slowpath, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(slowpath, this as *mut CodeAssembler, CodeAssemblerLabel::kDeferred);
        let _slowpath = rt::guard(slowpath);
        // Check for context extensions to allow the fast path
        CodeStubAssembler::GotoIfHasContextExtensionUpToDepth(this as *mut CodeStubAssembler, context, depth, slowpath);
        // Fast path does a normal load global
        let typeof_mode: TypeofMode = if function_id == Runtime::kLoadLookupSlotInsideTypeof {
            typeof_mode::kInside
        } else {
            typeof_mode::kNotInside
        };
        InterpreterLoadGlobalAssembler::LdaGlobal(
            this as *mut InterpreterLoadGlobalAssembler,
            InterpreterLookupGlobalAssembler_LookupGlobalSlot_kSlotOperandIndex,
            InterpreterLookupGlobalAssembler_LookupGlobalSlot_kNameOperandIndex,
            typeof_mode,
        );
        // Slow path when we have to call out to the runtime
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, slowpath);
        let name = <CodeAssembler_CheckedNode<Object, true>>::to_TNode_Name(&mut CodeAssembler::Cast_T::<Object>(
            this as *mut CodeAssembler,
            InterpreterAssembler::LoadConstantPoolEntryAtOperandIndex(this as *mut InterpreterAssembler, 0),
            rt::EMPTY.as_ptr(),
        ));
        let result = CodeAssembler::CallRuntime_FunctionId_TNode_Object_T_1410::<Name, Object>(
            this as *mut CodeAssembler,
            function_id,
            TNode::<Object>::new_T::<Context>(context),
            name,
        );
        InterpreterAssembler::SetAccumulator(this as *mut InterpreterAssembler, result);
        InterpreterAssembler::Dispatch(this as *mut InterpreterAssembler);
    }
}

pub const InterpreterLookupGlobalAssembler_LookupGlobalSlot_kNameOperandIndex: i32 = 0;

pub const InterpreterLookupGlobalAssembler_LookupGlobalSlot_kSlotOperandIndex: i32 = 1;

/// LdaLookupGlobalSlot <name_index> <feedback_slot> <depth>
///
/// Lookup the object with the name in constant pool entry |name_index|
/// dynamically.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct LdaLookupGlobalSlotAssembler {
    pub base: InterpreterLookupGlobalAssembler,
}

impl rt::Destroy for LdaLookupGlobalSlotAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut LdaLookupGlobalSlotAssembler) { LdaLookupGlobalSlotAssembler::dtor(this) }
}

impl LdaLookupGlobalSlotAssembler {
    pub unsafe fn Generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        // LdaLookupGlobalSlot <name_index> <feedback_slot> <depth>
        //
        // Lookup the object with the name in constant pool entry |name_index|
        // dynamically.
        rt::local!(assembler, Self);
        Self::ctor(assembler, state, bytecode::kLdaLookupGlobalSlot, scale);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"LdaLookupGlobalSlot".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            536,
        );
        Self::GenerateImpl(assembler);
    }

    pub unsafe fn GenerateImpl(this: *mut Self) {
        InterpreterLookupGlobalAssembler::LookupGlobalSlot(
            this as *mut InterpreterLookupGlobalAssembler,
            Runtime::kLoadLookupSlot,
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterLookupGlobalAssembler::ctor(this as *mut InterpreterLookupGlobalAssembler, state, bytecode, scale);
        // LdaLookupGlobalSlot <name_index> <feedback_slot> <depth>
        //
        // Lookup the object with the name in constant pool entry |name_index|
        // dynamically.
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        InterpreterLookupGlobalAssembler::dtor(this as *mut InterpreterLookupGlobalAssembler);
    }
}

/// LdaLookupGlobalSlotInsideTypeof <name_index> <feedback_slot> <depth>
///
/// Lookup the object with the name in constant pool entry |name_index|
/// dynamically without causing a NoReferenceError.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct LdaLookupGlobalSlotInsideTypeofAssembler {
    pub base: InterpreterLookupGlobalAssembler,
}

impl rt::Destroy for LdaLookupGlobalSlotInsideTypeofAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut LdaLookupGlobalSlotInsideTypeofAssembler) {
        LdaLookupGlobalSlotInsideTypeofAssembler::dtor(this)
    }
}

impl LdaLookupGlobalSlotInsideTypeofAssembler {
    pub unsafe fn Generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        // LdaLookupGlobalSlotInsideTypeof <name_index> <feedback_slot> <depth>
        //
        // Lookup the object with the name in constant pool entry |name_index|
        // dynamically without causing a NoReferenceError.
        rt::local!(assembler, Self);
        Self::ctor(assembler, state, bytecode::kLdaLookupGlobalSlotInsideTypeof, scale);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"LdaLookupGlobalSlotInsideTypeof".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            545,
        );
        Self::GenerateImpl(assembler);
    }

    pub unsafe fn GenerateImpl(this: *mut Self) {
        InterpreterLookupGlobalAssembler::LookupGlobalSlot(
            this as *mut InterpreterLookupGlobalAssembler,
            Runtime::kLoadLookupSlotInsideTypeof,
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterLookupGlobalAssembler::ctor(this as *mut InterpreterLookupGlobalAssembler, state, bytecode, scale);
        // LdaLookupGlobalSlotInsideTypeof <name_index> <feedback_slot> <depth>
        //
        // Lookup the object with the name in constant pool entry |name_index|
        // dynamically without causing a NoReferenceError.
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        InterpreterLookupGlobalAssembler::dtor(this as *mut InterpreterLookupGlobalAssembler);
    }
}

/// StaLookupSlot <name_index> <flags>
///
/// Store the object in accumulator to the object with the name in constant
/// pool entry |name_index|.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct StaLookupSlotAssembler {
    pub base: InterpreterAssembler,
}

impl rt::Destroy for StaLookupSlotAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut StaLookupSlotAssembler) { StaLookupSlotAssembler::dtor(this) }
}

impl StaLookupSlotAssembler {
    pub unsafe fn Generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        // StaLookupSlot <name_index> <flags>
        //
        // Store the object in accumulator to the object with the name in constant
        // pool entry |name_index|.
        rt::local!(assembler, Self);
        Self::ctor(assembler, state, bytecode::kStaLookupSlot, scale);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"StaLookupSlot".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            553,
        );
        Self::GenerateImpl(assembler);
    }

    pub unsafe fn GenerateImpl(this: *mut Self) {
        let value = InterpreterAssembler::GetAccumulator(this as *mut InterpreterAssembler);
        let name = <CodeAssembler_CheckedNode<Object, true>>::to_TNode_Name(&mut CodeAssembler::Cast_T::<Object>(
            this as *mut CodeAssembler,
            InterpreterAssembler::LoadConstantPoolEntryAtOperandIndex(this as *mut InterpreterAssembler, 0),
            rt::EMPTY.as_ptr(),
        ));
        let bytecode_flags = InterpreterAssembler::BytecodeOperandFlag8(this as *mut InterpreterAssembler, 1);
        let context = InterpreterAssembler::GetContext(this as *mut InterpreterAssembler);
        rt::local!(var_result, TypedCodeAssemblerVariable<Object>);
        TypedCodeAssemblerVariable::<Object>::ctor::<{ PhiMachineRepresentationOf_Object }>(
            var_result,
            this as *mut CodeAssembler,
        );
        let _var_result = rt::guard(var_result);
        rt::local!(sloppy, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(sloppy, this as *mut CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _sloppy = rt::guard(sloppy);
        rt::local!(strict, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(strict, this as *mut CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _strict = rt::guard(strict);
        rt::local!(end, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(end, this as *mut CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _end = rt::guard(end);
        CodeAssembler::Branch_TNode_IntegralT(
            this as *mut CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::internal_IsSetWord32_TNode_Word32T_3401_592cf::<
                { BitField_bool_0_1_u8::base_kMask_78c06 },
            >(
                this as *mut CodeStubAssembler,
                TNode::<Word32T>::new_T::<Uint32T>(bytecode_flags),
            )),
            strict,
            sloppy,
            branch_hint::kNone,
        );
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, strict);
        TypedCodeAssemblerVariable::<Object>::op_assign(
            var_result,
            CodeAssembler::CallRuntime_FunctionId_TNode_Object_T_TNode_Object_1410::<Name, Object>(
                this as *mut CodeAssembler,
                Runtime::kStoreLookupSlot_Strict,
                TNode::<Object>::new_T::<Context>(context),
                name,
                value,
            ),
        );
        CodeAssembler::Goto(this as *mut CodeAssembler, end);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, sloppy);
        {
            rt::local!(hoisting, CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(hoisting, this as *mut CodeAssembler, CodeAssemblerLabel::kNonDeferred);
            let _hoisting = rt::guard(hoisting);
            rt::local!(ordinary, CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(ordinary, this as *mut CodeAssembler, CodeAssemblerLabel::kNonDeferred);
            let _ordinary = rt::guard(ordinary);
            CodeAssembler::Branch_TNode_IntegralT(
                this as *mut CodeAssembler,
                TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::internal_IsSetWord32_TNode_Word32T_3401_592cf::<
                    { BitField_bool_1_1_u8::base_kMask_66d35 },
                >(
                    this as *mut CodeStubAssembler,
                    TNode::<Word32T>::new_T::<Uint32T>(bytecode_flags),
                )),
                hoisting,
                ordinary,
                branch_hint::kNone,
            );
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, hoisting);
            TypedCodeAssemblerVariable::<Object>::op_assign(
                var_result,
                CodeAssembler::CallRuntime_FunctionId_TNode_Object_T_TNode_Object_1410::<Name, Object>(
                    this as *mut CodeAssembler,
                    Runtime::kStoreLookupSlot_SloppyHoisting,
                    TNode::<Object>::new_T::<Context>(context),
                    name,
                    value,
                ),
            );
            CodeAssembler::Goto(this as *mut CodeAssembler, end);
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, ordinary);
            TypedCodeAssemblerVariable::<Object>::op_assign(
                var_result,
                CodeAssembler::CallRuntime_FunctionId_TNode_Object_T_TNode_Object_1410::<Name, Object>(
                    this as *mut CodeAssembler,
                    Runtime::kStoreLookupSlot_Sloppy,
                    TNode::<Object>::new_T::<Context>(context),
                    name,
                    value,
                ),
            );
            CodeAssembler::Goto(this as *mut CodeAssembler, end);
        }
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, end);
        InterpreterAssembler::SetAccumulator(
            this as *mut InterpreterAssembler,
            TypedCodeAssemblerVariable::<Object>::value(var_result),
        );
        InterpreterAssembler::Dispatch(this as *mut InterpreterAssembler);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::ctor(this as *mut InterpreterAssembler, state, bytecode, scale);
        // StaLookupSlot <name_index> <flags>
        //
        // Store the object in accumulator to the object with the name in constant
        // pool entry |name_index|.
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { InterpreterAssembler::dtor(this as *mut InterpreterAssembler); }
}

/// GetNamedProperty <object> <name_index> <slot>
///
/// Calls the LoadIC at FeedBackVector slot <slot> for <object> and the name at
/// constant pool entry <name_index>.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct GetNamedPropertyAssembler {
    pub base: InterpreterAssembler,
}

impl rt::Destroy for GetNamedPropertyAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut GetNamedPropertyAssembler) { GetNamedPropertyAssembler::dtor(this) }
}

impl GetNamedPropertyAssembler {
    pub unsafe fn Generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        // GetNamedProperty <object> <name_index> <slot>
        //
        // Calls the LoadIC at FeedBackVector slot <slot> for <object> and the name at
        // constant pool entry <name_index>.
        rt::local!(assembler, Self);
        Self::ctor(assembler, state, bytecode::kGetNamedProperty, scale);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"GetNamedProperty".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            610,
        );
        Self::GenerateImpl(assembler);
    }

    pub unsafe fn GenerateImpl(this: *mut Self) {
        let feedback_vector = TNode::<HeapObject>::new_T::<internal_Union_e13b5<FeedbackVector, Undefined>>(
            InterpreterAssembler::LoadFeedbackVector(this as *mut InterpreterAssembler),
        );
        // Load receiver.
        let recv = <CodeAssembler_CheckedNode<Object, true>>::to_TNode_JSAny(&mut CodeAssembler::Cast_T::<Object>(
            this as *mut CodeAssembler,
            InterpreterAssembler::LoadRegisterAtOperandIndex(this as *mut InterpreterAssembler, 0),
            rt::EMPTY.as_ptr(),
        ));
        // Load the name and context lazily.
        rt::local!(lazy_slot, __Cr_function_7c2b3<TNode<TaggedIndex>>);
        __Cr_function_7c2b3::<TNode<TaggedIndex>>::__Cr_ctor_Lambda_void_Lambda_647_15487(
            lazy_slot,
            GetNamedPropertyAssembler_GenerateImpl_Lambda_617 { this_: this },
        );
        let _lazy_slot = rt::guard(lazy_slot);
        rt::local!(lazy_name, __Cr_function_7c2b3<TNode<Name>>);
        __Cr_function_7c2b3::<TNode<Name>>::__Cr_ctor_Lambda_void_Lambda_647_828aa(
            lazy_name,
            GetNamedPropertyAssembler_GenerateImpl_Lambda_620 { this_: this },
        );
        let _lazy_name = rt::guard(lazy_name);
        rt::local!(lazy_context, __Cr_function_7c2b3<TNode<Context>>);
        __Cr_function_7c2b3::<TNode<Context>>::__Cr_ctor_Lambda_void_Lambda_647_c11ca(
            lazy_context,
            GetNamedPropertyAssembler_GenerateImpl_Lambda_623 { this_: this },
        );
        let _lazy_context = rt::guard(lazy_context);
        rt::local!(done, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(done, this as *mut CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _done = rt::guard(done);
        rt::local!(var_result, TypedCodeAssemblerVariable<Object>);
        TypedCodeAssemblerVariable::<Object>::ctor::<{ PhiMachineRepresentationOf_Object }>(
            var_result,
            this as *mut CodeAssembler,
        );
        let _var_result = rt::guard(var_result);
        let mut exit_point = ExitPoint::new_CodeAssemblerLabel_ptr(this as *mut CodeStubAssembler, done, var_result);
        let _exit_point = rt::guard(&raw mut exit_point);
        rt::local!(accessor_asm, AccessorAssembler);
        AccessorAssembler::ctor(accessor_asm, CodeAssembler::state(this as *mut CodeAssembler));
        let _accessor_asm = rt::guard(accessor_asm);
        rt::local!(lazy_p, AccessorAssembler_LazyLoadICParameters);
        {
            rt::temp!(t_2, __Cr_function_7c2b3<TNode<Context>>);
            rt::temp!(t_3, __Cr_function_7c2b3<TNode<Name>>);
            rt::temp!(t_1, __Cr_function_7c2b3<TNode<Object>>);
            rt::temp!(t_4, __Cr_function_7c2b3<TNode<TaggedIndex>>);
            *t_2.p() = __Cr_function_7c2b3::<TNode<Context>>::__Cr_new_function_fn_ref_f9823(lazy_context);
            AccessorAssembler::MakeLazyLoadICParameters(
                lazy_p,
                accessor_asm,
                t_2.live(),
                recv,
                {
                    __Cr_function_7c2b3::<TNode<Object>>::ctor_function_fn_void(t_1.p(), {
                        *t_3.p() = __Cr_function_7c2b3::<TNode<Name>>::__Cr_new_function_fn_ref_44b63(lazy_name);
                        t_3.live()
                    });
                    t_1.live()
                },
                {
                    *t_4.p() = __Cr_function_7c2b3::<TNode<TaggedIndex>>::__Cr_new_function_fn_ref_183c5(lazy_slot);
                    t_4.live()
                },
                feedback_vector,
                __Cr_optional_15d95::<TNode<JSAny>>::__Cr_new_nullopt_t_7c9c5(nullopt),
            );
        }
        let _lazy_p = rt::guard(lazy_p);
        AccessorAssembler::LoadIC_BytecodeHandler(accessor_asm, lazy_p, &raw mut exit_point);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, done);
        InterpreterAssembler::SetAccumulator(
            this as *mut InterpreterAssembler,
            TypedCodeAssemblerVariable::<Object>::value(var_result),
        );
        InterpreterAssembler::Dispatch(this as *mut InterpreterAssembler);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::ctor(this as *mut InterpreterAssembler, state, bytecode, scale);
        // GetNamedProperty <object> <name_index> <slot>
        //
        // Calls the LoadIC at FeedBackVector slot <slot> for <object> and the name at
        // constant pool entry <name_index>.
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { InterpreterAssembler::dtor(this as *mut InterpreterAssembler); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GetNamedPropertyAssembler_GenerateImpl_Lambda_617 {
    pub this_: *mut GetNamedPropertyAssembler,
}

impl GetNamedPropertyAssembler_GenerateImpl_Lambda_617 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode<TaggedIndex> {
        InterpreterAssembler::BytecodeOperandFeedbackSlotTaggedIndex((*this).this_ as *mut InterpreterAssembler, 2)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GetNamedPropertyAssembler_GenerateImpl_Lambda_620 {
    pub this_: *mut GetNamedPropertyAssembler,
}

impl GetNamedPropertyAssembler_GenerateImpl_Lambda_620 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> CodeAssembler_CheckedNode<Object, true> {
        CodeAssembler::Cast_T::<Object>(
            (*this).this_ as *mut CodeAssembler,
            InterpreterAssembler::LoadConstantPoolEntryAtOperandIndex((*this).this_ as *mut InterpreterAssembler, 1),
            rt::EMPTY.as_ptr(),
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GetNamedPropertyAssembler_GenerateImpl_Lambda_623 {
    pub this_: *mut GetNamedPropertyAssembler,
}

impl GetNamedPropertyAssembler_GenerateImpl_Lambda_623 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode<Context> {
        InterpreterAssembler::GetContext((*this).this_ as *mut InterpreterAssembler)
    }
}

/// GetNamedPropertyFromSuper <receiver> <name_index> <slot>
///
/// Calls the LoadSuperIC at FeedBackVector slot <slot> for <receiver>, home
/// object's prototype (home object in the accumulator) and the name at constant
/// pool entry <name_index>.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct GetNamedPropertyFromSuperAssembler {
    pub base: InterpreterAssembler,
}

impl rt::Destroy for GetNamedPropertyFromSuperAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut GetNamedPropertyFromSuperAssembler) { GetNamedPropertyFromSuperAssembler::dtor(this) }
}

impl GetNamedPropertyFromSuperAssembler {
    pub unsafe fn Generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        // GetNamedPropertyFromSuper <receiver> <name_index> <slot>
        //
        // Calls the LoadSuperIC at FeedBackVector slot <slot> for <receiver>, home
        // object's prototype (home object in the accumulator) and the name at constant
        // pool entry <name_index>.
        rt::local!(assembler, Self);
        Self::ctor(assembler, state, bytecode::kGetNamedPropertyFromSuper, scale);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"GetNamedPropertyFromSuper".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            646,
        );
        Self::GenerateImpl(assembler);
    }

    pub unsafe fn GenerateImpl(this: *mut Self) {
        let receiver = InterpreterAssembler::LoadRegisterAtOperandIndex(this as *mut InterpreterAssembler, 0);
        let home_object =
            <CodeAssembler_CheckedNode<Object, true>>::to_TNode_HeapObject(&mut CodeAssembler::Cast_T::<Object>(
                this as *mut CodeAssembler,
                InterpreterAssembler::GetAccumulator(this as *mut InterpreterAssembler),
                rt::EMPTY.as_ptr(),
            ));
        let home_object_prototype =
            TNode::<Object>::new_T::<internal_Union_e13b5<JSReceiver, Null>>(CodeStubAssembler::LoadMapPrototype(
                this as *mut CodeStubAssembler,
                CodeStubAssembler::LoadMap(this as *mut CodeStubAssembler, home_object),
            ));
        let name = InterpreterAssembler::LoadConstantPoolEntryAtOperandIndex(this as *mut InterpreterAssembler, 1);
        let slot = InterpreterAssembler::BytecodeOperandFeedbackSlotTaggedIndex(this as *mut InterpreterAssembler, 2);
        let feedback_vector = TNode::<HeapObject>::new_T::<internal_Union_e13b5<FeedbackVector, Undefined>>(
            InterpreterAssembler::LoadFeedbackVector(this as *mut InterpreterAssembler),
        );
        let context = InterpreterAssembler::GetContext(this as *mut InterpreterAssembler);
        let result = CodeAssembler::CallBuiltin_Builtin_TNode_Object_T_T_T_T_T_1449::<
            Object,
            Object,
            Object,
            TaggedIndex,
            HeapObject,
            Object,
        >(
            this as *mut CodeAssembler,
            builtin::LoadSuperIC,
            TNode::<Object>::new_T::<Context>(context),
            receiver,
            home_object_prototype,
            name,
            slot,
            feedback_vector,
        );
        InterpreterAssembler::SetAccumulator(this as *mut InterpreterAssembler, result);
        InterpreterAssembler::Dispatch(this as *mut InterpreterAssembler);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::ctor(this as *mut InterpreterAssembler, state, bytecode, scale);
        // GetNamedPropertyFromSuper <receiver> <name_index> <slot>
        //
        // Calls the LoadSuperIC at FeedBackVector slot <slot> for <receiver>, home
        // object's prototype (home object in the accumulator) and the name at constant
        // pool entry <name_index>.
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { InterpreterAssembler::dtor(this as *mut InterpreterAssembler); }
}

/// GetKeyedProperty <object> <slot>
///
/// Calls the KeyedLoadIC at FeedBackVector slot <slot> for <object> and the key
/// in the accumulator.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct GetKeyedPropertyAssembler {
    pub base: InterpreterAssembler,
}

impl rt::Destroy for GetKeyedPropertyAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut GetKeyedPropertyAssembler) { GetKeyedPropertyAssembler::dtor(this) }
}

impl GetKeyedPropertyAssembler {
    pub unsafe fn Generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        // GetKeyedProperty <object> <slot>
        //
        // Calls the KeyedLoadIC at FeedBackVector slot <slot> for <object> and the key
        // in the accumulator.
        rt::local!(assembler, Self);
        Self::ctor(assembler, state, bytecode::kGetKeyedProperty, scale);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"GetKeyedProperty".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            666,
        );
        Self::GenerateImpl(assembler);
    }

    pub unsafe fn GenerateImpl(this: *mut Self) {
        let object = InterpreterAssembler::LoadRegisterAtOperandIndex(this as *mut InterpreterAssembler, 0);
        let name = InterpreterAssembler::GetAccumulator(this as *mut InterpreterAssembler);
        let slot = InterpreterAssembler::BytecodeOperandFeedbackSlotTaggedIndex(this as *mut InterpreterAssembler, 1);
        let feedback_vector = TNode::<HeapObject>::new_T::<internal_Union_e13b5<FeedbackVector, Undefined>>(
            InterpreterAssembler::LoadFeedbackVector(this as *mut InterpreterAssembler),
        );
        let context = InterpreterAssembler::GetContext(this as *mut InterpreterAssembler);
        rt::local!(var_result, TypedCodeAssemblerVariable<Object>);
        TypedCodeAssemblerVariable::<Object>::ctor::<{ PhiMachineRepresentationOf_Object }>(
            var_result,
            this as *mut CodeAssembler,
        );
        let _var_result = rt::guard(var_result);
        TypedCodeAssemblerVariable::<Object>::op_assign(
            var_result,
            CodeAssembler::CallBuiltin_Builtin_TNode_Object_T_T_T_T_1449::<
                Object,
                Object,
                TaggedIndex,
                HeapObject,
                Object,
            >(
                this as *mut CodeAssembler,
                builtin::KeyedLoadIC,
                TNode::<Object>::new_T::<Context>(context),
                object,
                name,
                slot,
                feedback_vector,
            ),
        );
        InterpreterAssembler::SetAccumulator(
            this as *mut InterpreterAssembler,
            TypedCodeAssemblerVariable::<Object>::value(var_result),
        );
        InterpreterAssembler::Dispatch(this as *mut InterpreterAssembler);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::ctor(this as *mut InterpreterAssembler, state, bytecode, scale);
        // GetKeyedProperty <object> <slot>
        //
        // Calls the KeyedLoadIC at FeedBackVector slot <slot> for <object> and the key
        // in the accumulator.
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { InterpreterAssembler::dtor(this as *mut InterpreterAssembler); }
}

/// GetEnumeratedKeyedProperty <object> <enum_index> <cache_type> <slot>
///
/// Calls the EnumeratedKeyedLoadIC at FeedBackVector slot <slot> for <object>
/// and the key in the accumulator. The key is coming from the each target of a
/// for-in loop.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct GetEnumeratedKeyedPropertyAssembler {
    pub base: InterpreterAssembler,
}

impl rt::Destroy for GetEnumeratedKeyedPropertyAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut GetEnumeratedKeyedPropertyAssembler) {
        GetEnumeratedKeyedPropertyAssembler::dtor(this)
    }
}

impl GetEnumeratedKeyedPropertyAssembler {
    pub unsafe fn Generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        // GetEnumeratedKeyedProperty <object> <enum_index> <cache_type> <slot>
        //
        // Calls the EnumeratedKeyedLoadIC at FeedBackVector slot <slot> for <object>
        // and the key in the accumulator. The key is coming from the each target of a
        // for-in loop.
        rt::local!(assembler, Self);
        Self::ctor(assembler, state, bytecode::kGetEnumeratedKeyedProperty, scale);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"GetEnumeratedKeyedProperty".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            685,
        );
        Self::GenerateImpl(assembler);
    }

    pub unsafe fn GenerateImpl(this: *mut Self) {
        let object = InterpreterAssembler::LoadRegisterAtOperandIndex(this as *mut InterpreterAssembler, 0);
        let name = InterpreterAssembler::GetAccumulator(this as *mut InterpreterAssembler);
        let enum_index = <CodeAssembler_CheckedNode<Object, true>>::to_TNode_Smi(&mut CodeAssembler::Cast_T::<Object>(
            this as *mut CodeAssembler,
            InterpreterAssembler::LoadRegisterAtOperandIndex(this as *mut InterpreterAssembler, 1),
            rt::EMPTY.as_ptr(),
        ));
        let cache_type = InterpreterAssembler::LoadRegisterAtOperandIndex(this as *mut InterpreterAssembler, 2);
        let slot = InterpreterAssembler::BytecodeOperandFeedbackSlotTaggedIndex(this as *mut InterpreterAssembler, 3);
        let feedback_vector = TNode::<HeapObject>::new_T::<internal_Union_e13b5<FeedbackVector, Undefined>>(
            InterpreterAssembler::LoadFeedbackVector(this as *mut InterpreterAssembler),
        );
        let context = InterpreterAssembler::GetContext(this as *mut InterpreterAssembler);
        rt::local!(var_result, TypedCodeAssemblerVariable<Object>);
        TypedCodeAssemblerVariable::<Object>::ctor::<{ PhiMachineRepresentationOf_Object }>(
            var_result,
            this as *mut CodeAssembler,
        );
        let _var_result = rt::guard(var_result);
        TypedCodeAssemblerVariable::<Object>::op_assign(
            var_result,
            CodeAssembler::CallBuiltin_TNode_Object::<Smi, Object, TaggedIndex, HeapObject>(
                this as *mut CodeAssembler,
                builtin::EnumeratedKeyedLoadIC,
                TNode::<Object>::new_T::<Context>(context),
                object,
                name,
                enum_index,
                cache_type,
                slot,
                feedback_vector,
            ),
        );
        InterpreterAssembler::SetAccumulator(
            this as *mut InterpreterAssembler,
            TypedCodeAssemblerVariable::<Object>::value(var_result),
        );
        InterpreterAssembler::Dispatch(this as *mut InterpreterAssembler);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::ctor(this as *mut InterpreterAssembler, state, bytecode, scale);
        // GetEnumeratedKeyedProperty <object> <enum_index> <cache_type> <slot>
        //
        // Calls the EnumeratedKeyedLoadIC at FeedBackVector slot <slot> for <object>
        // and the key in the accumulator. The key is coming from the each target of a
        // for-in loop.
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { InterpreterAssembler::dtor(this as *mut InterpreterAssembler); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterSetNamedPropertyAssembler {
    pub base: InterpreterAssembler,
}

impl InterpreterSetNamedPropertyAssembler {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { InterpreterAssembler::dtor(this as *mut InterpreterAssembler); }

    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        state: *mut CodeAssemblerState,
        bytecode: Bytecode,
        operand_scale: OperandScale,
    ) {
        InterpreterAssembler::ctor(this as *mut InterpreterAssembler, state, bytecode, operand_scale);
    }

    #[inline]
    pub unsafe fn SetNamedProperty(this: *mut Self, ic_builtin: Builtin, property_type: NamedPropertyType) {
        let object = InterpreterAssembler::LoadRegisterAtOperandIndex(this as *mut InterpreterAssembler, 0);
        let name = <CodeAssembler_CheckedNode<Object, true>>::to_TNode_Name(&mut CodeAssembler::Cast_T::<Object>(
            this as *mut CodeAssembler,
            InterpreterAssembler::LoadConstantPoolEntryAtOperandIndex(this as *mut InterpreterAssembler, 1),
            rt::EMPTY.as_ptr(),
        ));
        let value = InterpreterAssembler::GetAccumulator(this as *mut InterpreterAssembler);
        let slot = InterpreterAssembler::BytecodeOperandFeedbackSlotTaggedIndex(this as *mut InterpreterAssembler, 2);
        let maybe_vector = TNode::<HeapObject>::new_T::<internal_Union_e13b5<FeedbackVector, Undefined>>(
            InterpreterAssembler::LoadFeedbackVector(this as *mut InterpreterAssembler),
        );
        let context = InterpreterAssembler::GetContext(this as *mut InterpreterAssembler);
        let result = CodeAssembler::CallBuiltin_Builtin_TNode_Object_T_T_T_T_T_1449::<
            Object,
            Name,
            Object,
            TaggedIndex,
            HeapObject,
            Object,
        >(
            this as *mut CodeAssembler,
            ic_builtin,
            TNode::<Object>::new_T::<Context>(context),
            object,
            name,
            value,
            slot,
            maybe_vector,
        );
        // To avoid special logic in the deoptimizer to re-materialize the value in
        // the accumulator, we clobber the accumulator after the IC call. It
        // doesn't really matter what we write to the accumulator here, since we
        // restore to the correct value on the outside. Storing the result means we
        // don't need to keep unnecessary state alive across the callstub.
        InterpreterAssembler::ClobberAccumulator(this as *mut InterpreterAssembler, result);
        InterpreterAssembler::Dispatch(this as *mut InterpreterAssembler);
    }
}

/// SetNamedProperty <object> <name_index> <slot>
///
/// Calls the StoreIC at FeedBackVector slot <slot> for <object> and
/// the name in constant pool entry <name_index> with the value in the
/// accumulator.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SetNamedPropertyAssembler {
    pub base: InterpreterSetNamedPropertyAssembler,
}

impl rt::Destroy for SetNamedPropertyAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut SetNamedPropertyAssembler) { SetNamedPropertyAssembler::dtor(this) }
}

impl SetNamedPropertyAssembler {
    pub unsafe fn Generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        // SetNamedProperty <object> <name_index> <slot>
        //
        // Calls the StoreIC at FeedBackVector slot <slot> for <object> and
        // the name in constant pool entry <name_index> with the value in the
        // accumulator.
        rt::local!(assembler, Self);
        Self::ctor(assembler, state, bytecode::kSetNamedProperty, scale);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"SetNamedProperty".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            733,
        );
        Self::GenerateImpl(assembler);
    }

    pub unsafe fn GenerateImpl(this: *mut Self) {
        // StoreIC is currently a base class for multiple property store operations
        // and contains mixed logic for named and keyed, set and define operations,
        // the paths are controlled by feedback.
        // TODO(v8:12548): refactor SetNamedIC as a subclass of StoreIC, which can be
        // called here.
        InterpreterSetNamedPropertyAssembler::SetNamedProperty(
            this as *mut InterpreterSetNamedPropertyAssembler,
            builtin::StoreIC,
            named_property_type::kNotOwn,
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterSetNamedPropertyAssembler::ctor(
            this as *mut InterpreterSetNamedPropertyAssembler,
            state,
            bytecode,
            scale,
        );
        // SetNamedProperty <object> <name_index> <slot>
        //
        // Calls the StoreIC at FeedBackVector slot <slot> for <object> and
        // the name in constant pool entry <name_index> with the value in the
        // accumulator.
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        InterpreterSetNamedPropertyAssembler::dtor(this as *mut InterpreterSetNamedPropertyAssembler);
    }
}

/// DefineNamedOwnProperty <object> <name_index> <slot>
///
/// Calls the DefineNamedOwnIC at FeedBackVector slot <slot> for <object> and
/// the name in constant pool entry <name_index> with the value in the
/// accumulator.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DefineNamedOwnPropertyAssembler {
    pub base: InterpreterSetNamedPropertyAssembler,
}

impl rt::Destroy for DefineNamedOwnPropertyAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut DefineNamedOwnPropertyAssembler) { DefineNamedOwnPropertyAssembler::dtor(this) }
}

impl DefineNamedOwnPropertyAssembler {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterSetNamedPropertyAssembler::ctor(
            this as *mut InterpreterSetNamedPropertyAssembler,
            state,
            bytecode,
            scale,
        );
        // DefineNamedOwnProperty <object> <name_index> <slot>
        //
        // Calls the DefineNamedOwnIC at FeedBackVector slot <slot> for <object> and
        // the name in constant pool entry <name_index> with the value in the
        // accumulator.
    }

    pub unsafe fn Generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        // DefineNamedOwnProperty <object> <name_index> <slot>
        //
        // Calls the DefineNamedOwnIC at FeedBackVector slot <slot> for <object> and
        // the name in constant pool entry <name_index> with the value in the
        // accumulator.
        rt::local!(assembler, Self);
        Self::ctor(assembler, state, bytecode::kDefineNamedOwnProperty, scale);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"DefineNamedOwnProperty".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            747,
        );
        Self::GenerateImpl(assembler);
    }

    pub unsafe fn GenerateImpl(this: *mut Self) {
        InterpreterSetNamedPropertyAssembler::SetNamedProperty(
            this as *mut InterpreterSetNamedPropertyAssembler,
            builtin::DefineNamedOwnIC,
            named_property_type::kOwn,
        );
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        InterpreterSetNamedPropertyAssembler::dtor(this as *mut InterpreterSetNamedPropertyAssembler);
    }
}

/// DefineNamedOwnPropertyInLiteral <object> <name_index> <slot>
///
/// Same as DefineNamedOwnProperty, but only used for the initializing store of
/// a property of an object literal created from a boilerplate, where the
/// property still holds the uninitialized value. Optimizing compilers rely on
/// this.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DefineNamedOwnPropertyInLiteralAssembler {
    pub base: InterpreterSetNamedPropertyAssembler,
}

impl rt::Destroy for DefineNamedOwnPropertyInLiteralAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut DefineNamedOwnPropertyInLiteralAssembler) {
        DefineNamedOwnPropertyInLiteralAssembler::dtor(this)
    }
}

impl DefineNamedOwnPropertyInLiteralAssembler {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterSetNamedPropertyAssembler::ctor(
            this as *mut InterpreterSetNamedPropertyAssembler,
            state,
            bytecode,
            scale,
        );
        // DefineNamedOwnPropertyInLiteral <object> <name_index> <slot>
        //
        // Same as DefineNamedOwnProperty, but only used for the initializing store of
        // a property of an object literal created from a boilerplate, where the
        // property still holds the uninitialized value. Optimizing compilers rely on
        // this.
    }

    pub unsafe fn Generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        // DefineNamedOwnPropertyInLiteral <object> <name_index> <slot>
        //
        // Same as DefineNamedOwnProperty, but only used for the initializing store of
        // a property of an object literal created from a boilerplate, where the
        // property still holds the uninitialized value. Optimizing compilers rely on
        // this.
        rt::local!(assembler, Self);
        Self::ctor(assembler, state, bytecode::kDefineNamedOwnPropertyInLiteral, scale);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"DefineNamedOwnPropertyInLiteral".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            758,
        );
        Self::GenerateImpl(assembler);
    }

    pub unsafe fn GenerateImpl(this: *mut Self) {
        InterpreterSetNamedPropertyAssembler::SetNamedProperty(
            this as *mut InterpreterSetNamedPropertyAssembler,
            builtin::DefineNamedOwnInLiteralIC,
            named_property_type::kOwn,
        );
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        InterpreterSetNamedPropertyAssembler::dtor(this as *mut InterpreterSetNamedPropertyAssembler);
    }
}

/// SetKeyedProperty <object> <key> <slot>
///
/// Calls the KeyedStoreIC at FeedbackVector slot <slot> for <object> and
/// the key <key> with the value in the accumulator. This could trigger
/// the setter and the set traps if necessary.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SetKeyedPropertyAssembler {
    pub base: InterpreterAssembler,
}

impl rt::Destroy for SetKeyedPropertyAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut SetKeyedPropertyAssembler) { SetKeyedPropertyAssembler::dtor(this) }
}

impl SetKeyedPropertyAssembler {
    pub unsafe fn Generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        // SetKeyedProperty <object> <key> <slot>
        //
        // Calls the KeyedStoreIC at FeedbackVector slot <slot> for <object> and
        // the key <key> with the value in the accumulator. This could trigger
        // the setter and the set traps if necessary.
        rt::local!(assembler, Self);
        Self::ctor(assembler, state, bytecode::kSetKeyedProperty, scale);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"SetKeyedProperty".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            768,
        );
        Self::GenerateImpl(assembler);
    }

    pub unsafe fn GenerateImpl(this: *mut Self) {
        let object = InterpreterAssembler::LoadRegisterAtOperandIndex(this as *mut InterpreterAssembler, 0);
        let name = InterpreterAssembler::LoadRegisterAtOperandIndex(this as *mut InterpreterAssembler, 1);
        let value = InterpreterAssembler::GetAccumulator(this as *mut InterpreterAssembler);
        let slot = InterpreterAssembler::BytecodeOperandFeedbackSlotTaggedIndex(this as *mut InterpreterAssembler, 2);
        let maybe_vector = TNode::<HeapObject>::new_T::<internal_Union_e13b5<FeedbackVector, Undefined>>(
            InterpreterAssembler::LoadFeedbackVector(this as *mut InterpreterAssembler),
        );
        let context = InterpreterAssembler::GetContext(this as *mut InterpreterAssembler);
        // KeyedStoreIC is currently a base class for multiple keyed property store
        // operations and contains mixed logic for set and define operations,
        // the paths are controlled by feedback.
        // TODO(v8:12548): refactor SetKeyedIC as a subclass of KeyedStoreIC, which
        // can be called here.
        let result = CodeAssembler::CallBuiltin_Builtin_TNode_Object_T_T_T_T_T_1449::<
            Object,
            Object,
            Object,
            TaggedIndex,
            HeapObject,
            Object,
        >(
            this as *mut CodeAssembler,
            builtin::KeyedStoreIC,
            TNode::<Object>::new_T::<Context>(context),
            object,
            name,
            value,
            slot,
            maybe_vector,
        );
        // To avoid special logic in the deoptimizer to re-materialize the value in
        // the accumulator, we clobber the accumulator after the IC call. It
        // doesn't really matter what we write to the accumulator here, since we
        // restore to the correct value on the outside. Storing the result means we
        // don't need to keep unnecessary state alive across the callstub.
        InterpreterAssembler::ClobberAccumulator(this as *mut InterpreterAssembler, result);
        InterpreterAssembler::Dispatch(this as *mut InterpreterAssembler);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::ctor(this as *mut InterpreterAssembler, state, bytecode, scale);
        // SetKeyedProperty <object> <key> <slot>
        //
        // Calls the KeyedStoreIC at FeedbackVector slot <slot> for <object> and
        // the key <key> with the value in the accumulator. This could trigger
        // the setter and the set traps if necessary.
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { InterpreterAssembler::dtor(this as *mut InterpreterAssembler); }
}

/// DefineKeyedOwnProperty <object> <key> <flags> <slot>
///
/// Calls the DefineKeyedOwnIC at FeedbackVector slot <slot> for <object> and
/// the key <key> with the value in the accumulator. Whether set_function_name
/// is stored in DefineKeyedOwnPropertyFlags <flags>.
///
/// This is similar to SetKeyedProperty, but avoids checking the prototype
/// chain, and in the case of private names, throws if the private name already
/// exists.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DefineKeyedOwnPropertyAssembler {
    pub base: InterpreterAssembler,
}

impl rt::Destroy for DefineKeyedOwnPropertyAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut DefineKeyedOwnPropertyAssembler) { DefineKeyedOwnPropertyAssembler::dtor(this) }
}

impl DefineKeyedOwnPropertyAssembler {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::ctor(this as *mut InterpreterAssembler, state, bytecode, scale);
        // DefineKeyedOwnProperty <object> <key> <flags> <slot>
        //
        // Calls the DefineKeyedOwnIC at FeedbackVector slot <slot> for <object> and
        // the key <key> with the value in the accumulator. Whether set_function_name
        // is stored in DefineKeyedOwnPropertyFlags <flags>.
        //
        // This is similar to SetKeyedProperty, but avoids checking the prototype
        // chain, and in the case of private names, throws if the private name already
        // exists.
    }

    pub unsafe fn Generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        // DefineKeyedOwnProperty <object> <key> <flags> <slot>
        //
        // Calls the DefineKeyedOwnIC at FeedbackVector slot <slot> for <object> and
        // the key <key> with the value in the accumulator. Whether set_function_name
        // is stored in DefineKeyedOwnPropertyFlags <flags>.
        //
        // This is similar to SetKeyedProperty, but avoids checking the prototype
        // chain, and in the case of private names, throws if the private name already
        // exists.
        rt::local!(assembler, Self);
        Self::ctor(assembler, state, bytecode::kDefineKeyedOwnProperty, scale);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"DefineKeyedOwnProperty".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            801,
        );
        Self::GenerateImpl(assembler);
    }

    pub unsafe fn GenerateImpl(this: *mut Self) {
        let object = InterpreterAssembler::LoadRegisterAtOperandIndex(this as *mut InterpreterAssembler, 0);
        let name = InterpreterAssembler::LoadRegisterAtOperandIndex(this as *mut InterpreterAssembler, 1);
        let value = InterpreterAssembler::GetAccumulator(this as *mut InterpreterAssembler);
        let flags = CodeStubAssembler::SmiFromInt32(
            this as *mut CodeStubAssembler,
            CodeAssembler::UncheckedCast::<Uint32T, Int32T>(
                this as *mut CodeAssembler,
                InterpreterAssembler::BytecodeOperandFlag8(this as *mut InterpreterAssembler, 2),
            ),
        );
        let slot = InterpreterAssembler::BytecodeOperandFeedbackSlotTaggedIndex(this as *mut InterpreterAssembler, 3);
        let maybe_vector = TNode::<HeapObject>::new_T::<internal_Union_e13b5<FeedbackVector, Undefined>>(
            InterpreterAssembler::LoadFeedbackVector(this as *mut InterpreterAssembler),
        );
        let context = InterpreterAssembler::GetContext(this as *mut InterpreterAssembler);
        let result = CodeAssembler::CallBuiltin_TNode_Object::<Object, Smi, TaggedIndex, HeapObject>(
            this as *mut CodeAssembler,
            builtin::DefineKeyedOwnIC,
            TNode::<Object>::new_T::<Context>(context),
            object,
            name,
            value,
            flags,
            slot,
            maybe_vector,
        );
        // To avoid special logic in the deoptimizer to re-materialize the value in
        // the accumulator, we clobber the accumulator after the IC call. It
        // doesn't really matter what we write to the accumulator here, since we
        // restore to the correct value on the outside. Storing the result means we
        // don't need to keep unnecessary state alive across the callstub.
        InterpreterAssembler::ClobberAccumulator(this as *mut InterpreterAssembler, result);
        InterpreterAssembler::Dispatch(this as *mut InterpreterAssembler);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { InterpreterAssembler::dtor(this as *mut InterpreterAssembler); }
}

/// StaInArrayLiteral <array> <index> <slot>
///
/// Calls the StoreInArrayLiteralIC at FeedbackVector slot <slot> for <array> and
/// the key <index> with the value in the accumulator.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct StaInArrayLiteralAssembler {
    pub base: InterpreterAssembler,
}

impl rt::Destroy for StaInArrayLiteralAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut StaInArrayLiteralAssembler) { StaInArrayLiteralAssembler::dtor(this) }
}

impl StaInArrayLiteralAssembler {
    pub unsafe fn Generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        // StaInArrayLiteral <array> <index> <slot>
        //
        // Calls the StoreInArrayLiteralIC at FeedbackVector slot <slot> for <array> and
        // the key <index> with the value in the accumulator.
        rt::local!(assembler, Self);
        Self::ctor(assembler, state, bytecode::kStaInArrayLiteral, scale);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"StaInArrayLiteral".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            827,
        );
        Self::GenerateImpl(assembler);
    }

    pub unsafe fn GenerateImpl(this: *mut Self) {
        let array = InterpreterAssembler::LoadRegisterAtOperandIndex(this as *mut InterpreterAssembler, 0);
        let index = InterpreterAssembler::LoadRegisterAtOperandIndex(this as *mut InterpreterAssembler, 1);
        let value = InterpreterAssembler::GetAccumulator(this as *mut InterpreterAssembler);
        let slot = InterpreterAssembler::BytecodeOperandFeedbackSlotTaggedIndex(this as *mut InterpreterAssembler, 2);
        let feedback_vector = TNode::<HeapObject>::new_T::<internal_Union_e13b5<FeedbackVector, Undefined>>(
            InterpreterAssembler::LoadFeedbackVector(this as *mut InterpreterAssembler),
        );
        let context = InterpreterAssembler::GetContext(this as *mut InterpreterAssembler);
        let result = CodeAssembler::CallBuiltin_Builtin_TNode_Object_T_T_T_T_T_1449::<
            Object,
            Object,
            Object,
            TaggedIndex,
            HeapObject,
            Object,
        >(
            this as *mut CodeAssembler,
            builtin::StoreInArrayLiteralIC,
            TNode::<Object>::new_T::<Context>(context),
            array,
            index,
            value,
            slot,
            feedback_vector,
        );
        // To avoid special logic in the deoptimizer to re-materialize the value in
        // the accumulator, we clobber the accumulator after the IC call. It
        // doesn't really matter what we write to the accumulator here, since we
        // restore to the correct value on the outside. Storing the result means we
        // don't need to keep unnecessary state alive across the callstub.
        InterpreterAssembler::ClobberAccumulator(this as *mut InterpreterAssembler, result);
        InterpreterAssembler::Dispatch(this as *mut InterpreterAssembler);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::ctor(this as *mut InterpreterAssembler, state, bytecode, scale);
        // StaInArrayLiteral <array> <index> <slot>
        //
        // Calls the StoreInArrayLiteralIC at FeedbackVector slot <slot> for <array> and
        // the key <index> with the value in the accumulator.
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { InterpreterAssembler::dtor(this as *mut InterpreterAssembler); }
}

/// DefineKeyedOwnPropertyInLiteral <object> <name> <flags> <slot>
///
/// Define a property <name> with value from the accumulator in <object>.
/// Property attributes and whether set_function_name are stored in
/// DefineKeyedOwnPropertyInLiteralFlags <flags>.
///
/// This definition is not observable and is used only for definitions
/// in object or class literals.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DefineKeyedOwnPropertyInLiteralAssembler {
    pub base: InterpreterAssembler,
}

impl rt::Destroy for DefineKeyedOwnPropertyInLiteralAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut DefineKeyedOwnPropertyInLiteralAssembler) {
        DefineKeyedOwnPropertyInLiteralAssembler::dtor(this)
    }
}

impl DefineKeyedOwnPropertyInLiteralAssembler {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::ctor(this as *mut InterpreterAssembler, state, bytecode, scale);
        // DefineKeyedOwnPropertyInLiteral <object> <name> <flags> <slot>
        //
        // Define a property <name> with value from the accumulator in <object>.
        // Property attributes and whether set_function_name are stored in
        // DefineKeyedOwnPropertyInLiteralFlags <flags>.
        //
        // This definition is not observable and is used only for definitions
        // in object or class literals.
    }

    pub unsafe fn Generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        // DefineKeyedOwnPropertyInLiteral <object> <name> <flags> <slot>
        //
        // Define a property <name> with value from the accumulator in <object>.
        // Property attributes and whether set_function_name are stored in
        // DefineKeyedOwnPropertyInLiteralFlags <flags>.
        //
        // This definition is not observable and is used only for definitions
        // in object or class literals.
        rt::local!(assembler, Self);
        Self::ctor(assembler, state, bytecode::kDefineKeyedOwnPropertyInLiteral, scale);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"DefineKeyedOwnPropertyInLiteral".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            855,
        );
        Self::GenerateImpl(assembler);
    }

    pub unsafe fn GenerateImpl(this: *mut Self) {
        let object = InterpreterAssembler::LoadRegisterAtOperandIndex(this as *mut InterpreterAssembler, 0);
        let name = InterpreterAssembler::LoadRegisterAtOperandIndex(this as *mut InterpreterAssembler, 1);
        let value = InterpreterAssembler::GetAccumulator(this as *mut InterpreterAssembler);
        let flags = CodeStubAssembler::SmiFromInt32(
            this as *mut CodeStubAssembler,
            CodeAssembler::UncheckedCast::<Uint32T, Int32T>(
                this as *mut CodeAssembler,
                InterpreterAssembler::BytecodeOperandFlag8(this as *mut InterpreterAssembler, 2),
            ),
        );
        let slot = InterpreterAssembler::BytecodeOperandFeedbackSlotTaggedIndex(this as *mut InterpreterAssembler, 3);
        let feedback_vector = TNode::<HeapObject>::new_T::<internal_Union_e13b5<FeedbackVector, Undefined>>(
            InterpreterAssembler::LoadFeedbackVector(this as *mut InterpreterAssembler),
        );
        let context = InterpreterAssembler::GetContext(this as *mut InterpreterAssembler);
        CodeAssembler::CallRuntime_Object_30b2(
            this as *mut CodeAssembler,
            Runtime::kDefineKeyedOwnPropertyInLiteral,
            TNode::<Object>::new_T::<Context>(context),
            object,
            name,
            value,
            flags,
            feedback_vector,
            slot,
        );
        InterpreterAssembler::Dispatch(this as *mut InterpreterAssembler);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { InterpreterAssembler::dtor(this as *mut InterpreterAssembler); }
}

/// LdaModuleVariable <cell_index> <depth>
///
/// Load the contents of a module variable into the accumulator.  The variable is
/// identified by <cell_index>.  <depth> is the depth of the current context
/// relative to the module context.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct LdaModuleVariableAssembler {
    pub base: InterpreterAssembler,
}

impl rt::Destroy for LdaModuleVariableAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut LdaModuleVariableAssembler) { LdaModuleVariableAssembler::dtor(this) }
}

impl LdaModuleVariableAssembler {
    pub unsafe fn Generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        // LdaModuleVariable <cell_index> <depth>
        //
        // Load the contents of a module variable into the accumulator.  The variable is
        // identified by <cell_index>.  <depth> is the depth of the current context
        // relative to the module context.
        rt::local!(assembler, Self);
        Self::ctor(assembler, state, bytecode::kLdaModuleVariable, scale);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"LdaModuleVariable".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            876,
        );
        Self::GenerateImpl(assembler);
    }

    pub unsafe fn GenerateImpl(this: *mut Self) {
        let cell_index = InterpreterAssembler::BytecodeOperandImmIntPtr(this as *mut InterpreterAssembler, 0);
        let depth = InterpreterAssembler::BytecodeOperandUImm(this as *mut InterpreterAssembler, 1);
        let module_context = InterpreterAssembler::GetContextAtDepth(
            this as *mut InterpreterAssembler,
            InterpreterAssembler::GetContext(this as *mut InterpreterAssembler),
            depth,
        );
        let module = <CodeAssembler_CheckedNode<Object, true>>::to_TNode_SourceTextModule_SourceTextModule(
            &mut CodeAssembler::Cast_T::<Object>(
                this as *mut CodeAssembler,
                TorqueGeneratedExportedMacrosAssembler::LoadContextElementNoCell(
                    &raw mut (*this).base.base.base_TorqueGeneratedExportedMacrosAssembler,
                    module_context,
                    Context::EXTENSION_INDEX as i32,
                ),
                rt::EMPTY.as_ptr(),
            ),
        );
        rt::local!(if_export, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(if_export, this as *mut CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _if_export = rt::guard(if_export);
        rt::local!(if_import, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(if_import, this as *mut CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _if_import = rt::guard(if_import);
        rt::local!(end, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(end, this as *mut CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _end = rt::guard(end);
        CodeAssembler::Branch_TNode_IntegralT(
            this as *mut CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeAssembler::IntPtrGreaterThan(
                this as *mut CodeAssembler,
                TNode::<WordT>::new_T::<IntPtrT>(cell_index),
                TNode::<WordT>::new_T::<IntPtrT>(CodeAssembler::IntPtrConstant(this as *mut CodeAssembler, 0)),
            )),
            if_export,
            if_import,
            branch_hint::kNone,
        );
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, if_export);
        let regular_exports = CodeStubAssembler::LoadObjectField_FixedArray(
            this as *mut CodeStubAssembler,
            TNode::<HeapObject>::new_T::<SourceTextModule>(module),
            offset_of!(SourceTextModule, regular_exports_) as i32,
        );
        // The actual array index is (cell_index - 1).
        let export_index = CodeAssembler::IntPtrSub_TNode_IntPtrT(
            this as *mut CodeAssembler,
            cell_index,
            CodeAssembler::IntPtrConstant(this as *mut CodeAssembler, 1),
        );
        let cell = <CodeAssembler_CheckedNode<Object, true>>::to_TNode_Cell(&mut CodeAssembler::Cast_T::<Object>(
            this as *mut CodeAssembler,
            CodeStubAssembler::LoadFixedArrayElement_IntPtrT(
                this as *mut CodeStubAssembler,
                regular_exports,
                export_index,
                0,
                check_bounds::kAlways,
            ),
            rt::EMPTY.as_ptr(),
        ));
        InterpreterAssembler::SetAccumulator(
            this as *mut InterpreterAssembler,
            CodeStubAssembler::LoadObjectField(
                this as *mut CodeStubAssembler,
                TNode::<HeapObject>::new_T::<Cell>(cell),
                offset_of!(Cell, maybe_value_) as i32,
            ),
        );
        CodeAssembler::Goto(this as *mut CodeAssembler, end);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, if_import);
        let regular_imports = CodeStubAssembler::LoadObjectField_FixedArray(
            this as *mut CodeStubAssembler,
            TNode::<HeapObject>::new_T::<SourceTextModule>(module),
            offset_of!(SourceTextModule, regular_imports_) as i32,
        );
        // The actual array index is (-cell_index - 1).
        let import_index = CodeAssembler::IntPtrSub_TNode_IntPtrT(
            this as *mut CodeAssembler,
            CodeAssembler::IntPtrConstant(this as *mut CodeAssembler, -1),
            cell_index,
        );
        let cell = <CodeAssembler_CheckedNode<Object, true>>::to_TNode_Cell(&mut CodeAssembler::Cast_T::<Object>(
            this as *mut CodeAssembler,
            CodeStubAssembler::LoadFixedArrayElement_IntPtrT(
                this as *mut CodeStubAssembler,
                regular_imports,
                import_index,
                0,
                check_bounds::kAlways,
            ),
            rt::EMPTY.as_ptr(),
        ));
        InterpreterAssembler::SetAccumulator(
            this as *mut InterpreterAssembler,
            CodeStubAssembler::LoadObjectField(
                this as *mut CodeStubAssembler,
                TNode::<HeapObject>::new_T::<Cell>(cell),
                offset_of!(Cell, maybe_value_) as i32,
            ),
        );
        CodeAssembler::Goto(this as *mut CodeAssembler, end);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, end);
        InterpreterAssembler::Dispatch(this as *mut InterpreterAssembler);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::ctor(this as *mut InterpreterAssembler, state, bytecode, scale);
        // LdaModuleVariable <cell_index> <depth>
        //
        // Load the contents of a module variable into the accumulator.  The variable is
        // identified by <cell_index>.  <depth> is the depth of the current context
        // relative to the module context.
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { InterpreterAssembler::dtor(this as *mut InterpreterAssembler); }
}

/// StaModuleVariable <cell_index> <depth>
///
/// Store accumulator to the module variable identified by <cell_index>.
/// <depth> is the depth of the current context relative to the module context.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct StaModuleVariableAssembler {
    pub base: InterpreterAssembler,
}

impl rt::Destroy for StaModuleVariableAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut StaModuleVariableAssembler) { StaModuleVariableAssembler::dtor(this) }
}

impl StaModuleVariableAssembler {
    pub unsafe fn Generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        // StaModuleVariable <cell_index> <depth>
        //
        // Store accumulator to the module variable identified by <cell_index>.
        // <depth> is the depth of the current context relative to the module context.
        rt::local!(assembler, Self);
        Self::ctor(assembler, state, bytecode::kStaModuleVariable, scale);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"StaModuleVariable".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            920,
        );
        Self::GenerateImpl(assembler);
    }

    pub unsafe fn GenerateImpl(this: *mut Self) {
        let value = InterpreterAssembler::GetAccumulator(this as *mut InterpreterAssembler);
        let cell_index = InterpreterAssembler::BytecodeOperandImmIntPtr(this as *mut InterpreterAssembler, 0);
        let depth = InterpreterAssembler::BytecodeOperandUImm(this as *mut InterpreterAssembler, 1);
        let module_context = InterpreterAssembler::GetContextAtDepth(
            this as *mut InterpreterAssembler,
            InterpreterAssembler::GetContext(this as *mut InterpreterAssembler),
            depth,
        );
        let module = <CodeAssembler_CheckedNode<Object, true>>::to_TNode_SourceTextModule_SourceTextModule(
            &mut CodeAssembler::Cast_T::<Object>(
                this as *mut CodeAssembler,
                TorqueGeneratedExportedMacrosAssembler::LoadContextElementNoCell(
                    &raw mut (*this).base.base.base_TorqueGeneratedExportedMacrosAssembler,
                    module_context,
                    Context::EXTENSION_INDEX as i32,
                ),
                rt::EMPTY.as_ptr(),
            ),
        );
        rt::local!(if_export, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(if_export, this as *mut CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _if_export = rt::guard(if_export);
        rt::local!(if_import, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(if_import, this as *mut CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _if_import = rt::guard(if_import);
        rt::local!(end, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(end, this as *mut CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _end = rt::guard(end);
        CodeAssembler::Branch_TNode_IntegralT(
            this as *mut CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeAssembler::IntPtrGreaterThan(
                this as *mut CodeAssembler,
                TNode::<WordT>::new_T::<IntPtrT>(cell_index),
                TNode::<WordT>::new_T::<IntPtrT>(CodeAssembler::IntPtrConstant(this as *mut CodeAssembler, 0)),
            )),
            if_export,
            if_import,
            branch_hint::kNone,
        );
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, if_export);
        let regular_exports = CodeStubAssembler::LoadObjectField_FixedArray(
            this as *mut CodeStubAssembler,
            TNode::<HeapObject>::new_T::<SourceTextModule>(module),
            offset_of!(SourceTextModule, regular_exports_) as i32,
        );
        // The actual array index is (cell_index - 1).
        let export_index = CodeAssembler::IntPtrSub_TNode_IntPtrT(
            this as *mut CodeAssembler,
            cell_index,
            CodeAssembler::IntPtrConstant(this as *mut CodeAssembler, 1),
        );
        let cell =
            <CodeAssembler_CheckedNode<Object, true>>::to_TNode_HeapObject(&mut CodeAssembler::Cast_T::<Object>(
                this as *mut CodeAssembler,
                CodeStubAssembler::LoadFixedArrayElement_IntPtrT(
                    this as *mut CodeStubAssembler,
                    regular_exports,
                    export_index,
                    0,
                    check_bounds::kAlways,
                ),
                rt::EMPTY.as_ptr(),
            ));
        CodeStubAssembler::StoreObjectField_TNode_Object(
            this as *mut CodeStubAssembler,
            cell,
            offset_of!(Cell, maybe_value_) as i32,
            value,
        );
        CodeAssembler::Goto(this as *mut CodeAssembler, end);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, if_import);
        // Not supported (probably never).
        InterpreterAssembler::Abort(this as *mut InterpreterAssembler, abort_reason::kUnsupportedModuleOperation);
        CodeAssembler::Goto(this as *mut CodeAssembler, end);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, end);
        InterpreterAssembler::Dispatch(this as *mut InterpreterAssembler);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::ctor(this as *mut InterpreterAssembler, state, bytecode, scale);
        // StaModuleVariable <cell_index> <depth>
        //
        // Store accumulator to the module variable identified by <cell_index>.
        // <depth> is the depth of the current context relative to the module context.
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { InterpreterAssembler::dtor(this as *mut InterpreterAssembler); }
}

/// PushContext <context>
///
/// Saves the current context in <context>, and pushes the accumulator as the
/// new current context.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct PushContextAssembler {
    pub base: InterpreterAssembler,
}

impl rt::Destroy for PushContextAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut PushContextAssembler) { PushContextAssembler::dtor(this) }
}

impl PushContextAssembler {
    pub unsafe fn Generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        // PushContext <context>
        //
        // Saves the current context in <context>, and pushes the accumulator as the
        // new current context.
        rt::local!(assembler, Self);
        Self::ctor(assembler, state, bytecode::kPushContext, scale);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"PushContext".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            960,
        );
        Self::GenerateImpl(assembler);
    }

    pub unsafe fn GenerateImpl(this: *mut Self) {
        let new_context =
            <CodeAssembler_CheckedNode<Object, true>>::to_TNode_Context(&mut CodeAssembler::Cast_T::<Object>(
                this as *mut CodeAssembler,
                InterpreterAssembler::GetAccumulator(this as *mut InterpreterAssembler),
                rt::EMPTY.as_ptr(),
            ));
        let old_context = InterpreterAssembler::GetContext(this as *mut InterpreterAssembler);
        InterpreterAssembler::StoreRegisterAtOperandIndex(
            this as *mut InterpreterAssembler,
            TNode::<Object>::new_T::<Context>(old_context),
            0,
        );
        InterpreterAssembler::SetContext(this as *mut InterpreterAssembler, new_context);
        InterpreterAssembler::Dispatch(this as *mut InterpreterAssembler);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::ctor(this as *mut InterpreterAssembler, state, bytecode, scale);
        // PushContext <context>
        //
        // Saves the current context in <context>, and pushes the accumulator as the
        // new current context.
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { InterpreterAssembler::dtor(this as *mut InterpreterAssembler); }
}

/// PopContext <context>
///
/// Pops the current context and sets <context> as the new context.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct PopContextAssembler {
    pub base: InterpreterAssembler,
}

impl rt::Destroy for PopContextAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut PopContextAssembler) { PopContextAssembler::dtor(this) }
}

impl PopContextAssembler {
    pub unsafe fn Generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        // PopContext <context>
        //
        // Pops the current context and sets <context> as the new context.
        rt::local!(assembler, Self);
        Self::ctor(assembler, state, bytecode::kPopContext, scale);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"PopContext".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            971,
        );
        Self::GenerateImpl(assembler);
    }

    pub unsafe fn GenerateImpl(this: *mut Self) {
        let context =
            <CodeAssembler_CheckedNode<Object, true>>::to_TNode_Context(&mut CodeAssembler::Cast_T::<Object>(
                this as *mut CodeAssembler,
                InterpreterAssembler::LoadRegisterAtOperandIndex(this as *mut InterpreterAssembler, 0),
                rt::EMPTY.as_ptr(),
            ));
        InterpreterAssembler::SetContext(this as *mut InterpreterAssembler, context);
        InterpreterAssembler::Dispatch(this as *mut InterpreterAssembler);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::ctor(this as *mut InterpreterAssembler, state, bytecode, scale);
        // PopContext <context>
        //
        // Pops the current context and sets <context> as the new context.
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { InterpreterAssembler::dtor(this as *mut InterpreterAssembler); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterBinaryOpAssembler {
    pub base: InterpreterAssembler,
}

impl InterpreterBinaryOpAssembler {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { InterpreterAssembler::dtor(this as *mut InterpreterAssembler); }

    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        state: *mut CodeAssemblerState,
        bytecode: Bytecode,
        operand_scale: OperandScale,
    ) {
        InterpreterAssembler::ctor(this as *mut InterpreterAssembler, state, bytecode, operand_scale);
    }

    #[inline]
    pub unsafe fn BinaryOpWithEmbeddedFeedback_WithoutDispatch(this: *mut Self, generator: rt::MemberFn) {
        let lhs = InterpreterAssembler::LoadRegisterAtOperandIndex(this as *mut InterpreterAssembler, 0);
        let rhs = InterpreterAssembler::GetAccumulator(this as *mut InterpreterAssembler);
        let context = InterpreterAssembler::GetContext(this as *mut InterpreterAssembler);
        let bytecode_array = InterpreterAssembler::BytecodeArrayTaggedPointer(this as *mut InterpreterAssembler);
        let feedback_offset = InterpreterAssembler::BytecodeOperandOffset(
            this as *mut InterpreterAssembler,
            kEmbeddedFeedbackOperandIndex,
        );
        rt::local!(binop_asm, BinaryOpAssembler);
        BinaryOpAssembler::ctor(binop_asm, CodeAssembler::state(this as *mut CodeAssembler));
        let _binop_asm = rt::guard(binop_asm);
        let result: TNode<Object> = {
            rt::temp!(t_1, __Cr_function_7c2b3<TNode<Context>>);
            rt::temp!(t_2, __Cr_function_fn_964f8);
            generator.get::<unsafe fn(
                *mut BinaryOpAssembler,
                *const __Cr_function_7c2b3<TNode<Context>>,
                usize,
                usize,
                *const __Cr_function_fn_964f8,
                bool,
            ) -> TNode<Object>, _>(binop_asm)(
                generator.adjust(binop_asm),
                {
                    __Cr_function_7c2b3::<TNode<Context>>::__Cr_ctor_Lambda_void_Lambda_647_80220(
                        t_1.p(),
                        InterpreterBinaryOpAssembler_BinaryOpWithEmbeddedFeedback_WithoutDispatch_Lambda { context },
                    );
                    t_1.live()
                },
                rt::same_bytes(lhs),
                rt::same_bytes(rhs),
                {
                    BinaryOpAssembler::MakeEmbeddedFeedbackUpdater(t_2.p(), binop_asm, bytecode_array, feedback_offset);
                    t_2.live()
                },
                /* rhs_known_smi= */ false,
            )
        };
        InterpreterAssembler::SetAccumulator(this as *mut InterpreterAssembler, result);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterBinaryOpAssembler_BinaryOpWithEmbeddedFeedback_WithoutDispatch_Lambda {
    pub context: TNode<Context>,
}

impl InterpreterBinaryOpAssembler_BinaryOpWithEmbeddedFeedback_WithoutDispatch_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode<Context> { (*this).context }
}

impl InterpreterBinaryOpAssembler {
    #[inline]
    pub unsafe fn BinaryOpWithEmbeddedFeedback(this: *mut Self, generator: rt::MemberFn) {
        Self::BinaryOpWithEmbeddedFeedback_WithoutDispatch(this, generator);
        InterpreterAssembler::Dispatch(this as *mut InterpreterAssembler);
    }

    #[inline]
    pub unsafe fn BinaryOpWithFeedback_WithoutDispatch(this: *mut Self, generator: rt::MemberFn) {
        let lhs = InterpreterAssembler::LoadRegisterAtOperandIndex(this as *mut InterpreterAssembler, 0);
        let rhs = InterpreterAssembler::GetAccumulator(this as *mut InterpreterAssembler);
        let context = InterpreterAssembler::GetContext(this as *mut InterpreterAssembler);
        let slot_index = InterpreterAssembler::BytecodeOperandFeedbackSlot(this as *mut InterpreterAssembler, 1);
        let maybe_feedback_vector =
            InterpreterAssembler::LoadFeedbackVectorOrUndefinedIfJitless(this as *mut InterpreterAssembler);
        rt::local!(binop_asm, BinaryOpAssembler);
        BinaryOpAssembler::ctor(binop_asm, CodeAssembler::state(this as *mut CodeAssembler));
        let _binop_asm = rt::guard(binop_asm);
        let result: TNode<Object> = {
            rt::temp!(t_1, __Cr_function_7c2b3<TNode<Context>>);
            rt::temp!(t_2, __Cr_function_7c2b3<TNode<HeapObject>>);
            generator.get::<unsafe fn(
                *mut BinaryOpAssembler,
                *const __Cr_function_7c2b3<TNode<Context>>,
                usize,
                usize,
                usize,
                *const __Cr_function_7c2b3<TNode<HeapObject>>,
                UpdateFeedbackMode,
                bool,
            ) -> TNode<Object>, _>(binop_asm)(
                generator.adjust(binop_asm),
                {
                    __Cr_function_7c2b3::<TNode<Context>>::__Cr_ctor_Lambda_void_Lambda_647_4113a(
                        t_1.p(),
                        InterpreterBinaryOpAssembler_BinaryOpWithFeedback_WithoutDispatch_Lambda_1026 { context },
                    );
                    t_1.live()
                },
                rt::same_bytes(lhs),
                rt::same_bytes(rhs),
                rt::same_bytes(slot_index),
                {
                    __Cr_function_7c2b3::<TNode<HeapObject>>::__Cr_ctor_Lambda_void_Lambda_647_8ddcb(
                        t_2.p(),
                        InterpreterBinaryOpAssembler_BinaryOpWithFeedback_WithoutDispatch_Lambda_1027 {
                            maybe_feedback_vector,
                        },
                    );
                    t_2.live()
                },
                InterpreterBinaryOpAssembler_BinaryOpWithFeedback_WithoutDispatch_mode,
                false,
            )
        };
        InterpreterAssembler::SetAccumulator(this as *mut InterpreterAssembler, result);
    }
}

pub const InterpreterBinaryOpAssembler_BinaryOpWithFeedback_WithoutDispatch_mode: UpdateFeedbackMode =
    update_feedback_mode::kOptionalFeedback;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterBinaryOpAssembler_BinaryOpWithFeedback_WithoutDispatch_Lambda_1026 {
    pub context: TNode<Context>,
}

impl InterpreterBinaryOpAssembler_BinaryOpWithFeedback_WithoutDispatch_Lambda_1026 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode<Context> { (*this).context }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterBinaryOpAssembler_BinaryOpWithFeedback_WithoutDispatch_Lambda_1027 {
    pub maybe_feedback_vector: TNode_Union_FeedbackVector_Undefined,
}

impl InterpreterBinaryOpAssembler_BinaryOpWithFeedback_WithoutDispatch_Lambda_1027 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode_Union_FeedbackVector_Undefined { (*this).maybe_feedback_vector }
}

impl InterpreterBinaryOpAssembler {
    #[inline]
    pub unsafe fn BinaryOpSmiWithEmbeddedFeedback(this: *mut Self, generator: rt::MemberFn) {
        let lhs = InterpreterAssembler::GetAccumulator(this as *mut InterpreterAssembler);
        let rhs = InterpreterAssembler::BytecodeOperandImmSmi(this as *mut InterpreterAssembler, 0);
        let context = InterpreterAssembler::GetContext(this as *mut InterpreterAssembler);
        let bytecode_array = InterpreterAssembler::BytecodeArrayTaggedPointer(this as *mut InterpreterAssembler);
        let feedback_offset = InterpreterAssembler::BytecodeOperandOffset(
            this as *mut InterpreterAssembler,
            kEmbeddedFeedbackOperandIndex,
        );
        rt::local!(binop_asm, BinaryOpAssembler);
        BinaryOpAssembler::ctor(binop_asm, CodeAssembler::state(this as *mut CodeAssembler));
        let _binop_asm = rt::guard(binop_asm);
        let result: TNode<Object> = {
            rt::temp!(t_1, __Cr_function_7c2b3<TNode<Context>>);
            rt::temp!(t_2, __Cr_function_fn_964f8);
            generator.get::<unsafe fn(
                *mut BinaryOpAssembler,
                *const __Cr_function_7c2b3<TNode<Context>>,
                usize,
                usize,
                *const __Cr_function_fn_964f8,
                bool,
            ) -> TNode<Object>, _>(binop_asm)(
                generator.adjust(binop_asm),
                {
                    __Cr_function_7c2b3::<TNode<Context>>::__Cr_ctor_Lambda_void_Lambda_647_7d029(
                        t_1.p(),
                        InterpreterBinaryOpAssembler_BinaryOpSmiWithEmbeddedFeedback_Lambda { context },
                    );
                    t_1.live()
                },
                rt::same_bytes(lhs),
                rt::same_bytes(TNode::<Object>::new_T::<Smi>(rhs)),
                {
                    BinaryOpAssembler::MakeEmbeddedFeedbackUpdater(t_2.p(), binop_asm, bytecode_array, feedback_offset);
                    t_2.live()
                },
                /* rhs_known_smi= */ true,
            )
        };
        InterpreterAssembler::SetAccumulator(this as *mut InterpreterAssembler, result);
        InterpreterAssembler::Dispatch(this as *mut InterpreterAssembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterBinaryOpAssembler_BinaryOpSmiWithEmbeddedFeedback_Lambda {
    pub context: TNode<Context>,
}

impl InterpreterBinaryOpAssembler_BinaryOpSmiWithEmbeddedFeedback_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode<Context> { (*this).context }
}

/// Add <src>
///
/// Add register <src> to accumulator.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct AddAssembler {
    pub base: InterpreterBinaryOpAssembler,
}

impl rt::Destroy for AddAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut AddAssembler) { AddAssembler::dtor(this) }
}

impl AddAssembler {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterBinaryOpAssembler::ctor(this as *mut InterpreterBinaryOpAssembler, state, bytecode, scale);
        // Add <src>
        //
        // Add register <src> to accumulator.
    }

    pub unsafe fn Generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        // Add <src>
        //
        // Add register <src> to accumulator.
        rt::local!(assembler, Self);
        Self::ctor(assembler, state, bytecode::kAdd, scale);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"Add".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            1053,
        );
        Self::GenerateImpl(assembler);
    }

    pub unsafe fn GenerateImpl(this: *mut Self) {
        InterpreterBinaryOpAssembler::BinaryOpWithEmbeddedFeedback(
            this as *mut InterpreterBinaryOpAssembler,
            rt::MemberFn::new(
                BinaryOpAssembler::Generate_AddWithFeedback_plain
                    as unsafe fn(
                        *mut BinaryOpAssembler,
                        *const __Cr_function_7c2b3<TNode<Context>>,
                        usize,
                        usize,
                        *const __Cr_function_fn_964f8,
                        bool,
                    ) -> TNode<Object>,
            ),
        );
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        InterpreterBinaryOpAssembler::dtor(this as *mut InterpreterBinaryOpAssembler);
    }
}

/// Add_StringConstant_Internalize <src>
///
/// Add register <src> to accumulator.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Add_StringConstant_InternalizeAssembler {
    pub base: InterpreterBinaryOpAssembler,
}

impl rt::Destroy for Add_StringConstant_InternalizeAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut Add_StringConstant_InternalizeAssembler) {
        Add_StringConstant_InternalizeAssembler::dtor(this)
    }
}

impl Add_StringConstant_InternalizeAssembler {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterBinaryOpAssembler::ctor(this as *mut InterpreterBinaryOpAssembler, state, bytecode, scale);
        // Add_StringConstant_Internalize <src>
        //
        // Add register <src> to accumulator.
    }

    pub unsafe fn Generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        // Add_StringConstant_Internalize <src>
        //
        // Add register <src> to accumulator.
        rt::local!(assembler, Self);
        Self::ctor(assembler, state, bytecode::kAdd_StringConstant_Internalize, scale);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"Add_StringConstant_Internalize".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            1060,
        );
        Self::GenerateImpl(assembler);
    }

    pub unsafe fn GenerateImpl(this: *mut Self) {
        let as_variant = CodeAssembler::UncheckedCast::<Uint32T, Int32T>(
            this as *mut CodeAssembler,
            InterpreterAssembler::BytecodeOperandFlag8(this as *mut InterpreterAssembler, 2),
        );
        let lhs_is_sc = CodeAssembler::Int32Constant(
            this as *mut CodeAssembler,
            add_string_constant_and_internalize_variant::kLhsIsStringConstant as i32,
        );
        rt::local!(if_lhs_is_string_constant, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            if_lhs_is_string_constant,
            this as *mut CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_lhs_is_string_constant = rt::guard(if_lhs_is_string_constant);
        rt::local!(if_rhs_is_string_constant, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            if_rhs_is_string_constant,
            this as *mut CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_rhs_is_string_constant = rt::guard(if_rhs_is_string_constant);
        rt::local!(done, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(done, this as *mut CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _done = rt::guard(done);
        CodeAssembler::Branch_TNode_IntegralT(
            this as *mut CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeAssembler::Word32Equal_TNode_Word32T(
                this as *mut CodeAssembler,
                TNode::<Word32T>::new_T::<Int32T>(as_variant),
                TNode::<Word32T>::new_T::<Int32T>(lhs_is_sc),
            )),
            if_lhs_is_string_constant,
            if_rhs_is_string_constant,
            branch_hint::kNone,
        );
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, if_lhs_is_string_constant);
        InterpreterBinaryOpAssembler::BinaryOpWithFeedback_WithoutDispatch(
            this as *mut InterpreterBinaryOpAssembler,
            rt::MemberFn::new(
                BinaryOpAssembler::Generate_AddLhsIsStringConstantInternalizeWithFeedback_plain
                    as unsafe fn(
                        *mut BinaryOpAssembler,
                        *const __Cr_function_7c2b3<TNode<Context>>,
                        usize,
                        usize,
                        usize,
                        *const __Cr_function_7c2b3<TNode<HeapObject>>,
                        UpdateFeedbackMode,
                        bool,
                    ) -> TNode<Object>,
            ),
        );
        CodeAssembler::Goto(this as *mut CodeAssembler, done);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, if_rhs_is_string_constant);
        InterpreterBinaryOpAssembler::BinaryOpWithFeedback_WithoutDispatch(
            this as *mut InterpreterBinaryOpAssembler,
            rt::MemberFn::new(
                BinaryOpAssembler::Generate_AddRhsIsStringConstantInternalizeWithFeedback_plain
                    as unsafe fn(
                        *mut BinaryOpAssembler,
                        *const __Cr_function_7c2b3<TNode<Context>>,
                        usize,
                        usize,
                        usize,
                        *const __Cr_function_7c2b3<TNode<HeapObject>>,
                        UpdateFeedbackMode,
                        bool,
                    ) -> TNode<Object>,
            ),
        );
        CodeAssembler::Goto(this as *mut CodeAssembler, done);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, done);
        InterpreterAssembler::Dispatch(this as *mut InterpreterAssembler);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        InterpreterBinaryOpAssembler::dtor(this as *mut InterpreterBinaryOpAssembler);
    }
}

/// Sub <src>
///
/// Subtract register <src> from accumulator.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SubAssembler {
    pub base: InterpreterBinaryOpAssembler,
}

impl rt::Destroy for SubAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut SubAssembler) { SubAssembler::dtor(this) }
}

impl SubAssembler {
    pub unsafe fn Generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        // Sub <src>
        //
        // Subtract register <src> from accumulator.
        rt::local!(assembler, Self);
        Self::ctor(assembler, state, bytecode::kSub, scale);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"Sub".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            1096,
        );
        Self::GenerateImpl(assembler);
    }

    pub unsafe fn GenerateImpl(this: *mut Self) {
        InterpreterBinaryOpAssembler::BinaryOpWithEmbeddedFeedback(
            this as *mut InterpreterBinaryOpAssembler,
            rt::MemberFn::new(
                BinaryOpAssembler::Generate_SubtractWithFeedback_plain
                    as unsafe fn(
                        *mut BinaryOpAssembler,
                        *const __Cr_function_7c2b3<TNode<Context>>,
                        usize,
                        usize,
                        *const __Cr_function_fn_964f8,
                        bool,
                    ) -> TNode<Object>,
            ),
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterBinaryOpAssembler::ctor(this as *mut InterpreterBinaryOpAssembler, state, bytecode, scale);
        // Sub <src>
        //
        // Subtract register <src> from accumulator.
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        InterpreterBinaryOpAssembler::dtor(this as *mut InterpreterBinaryOpAssembler);
    }
}

/// Mul <src>
///
/// Multiply accumulator by register <src>.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MulAssembler {
    pub base: InterpreterBinaryOpAssembler,
}

impl rt::Destroy for MulAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut MulAssembler) { MulAssembler::dtor(this) }
}

impl MulAssembler {
    pub unsafe fn Generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        // Mul <src>
        //
        // Multiply accumulator by register <src>.
        rt::local!(assembler, Self);
        Self::ctor(assembler, state, bytecode::kMul, scale);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"Mul".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            1104,
        );
        Self::GenerateImpl(assembler);
    }

    pub unsafe fn GenerateImpl(this: *mut Self) {
        InterpreterBinaryOpAssembler::BinaryOpWithEmbeddedFeedback(
            this as *mut InterpreterBinaryOpAssembler,
            rt::MemberFn::new(
                BinaryOpAssembler::Generate_MultiplyWithFeedback_plain
                    as unsafe fn(
                        *mut BinaryOpAssembler,
                        *const __Cr_function_7c2b3<TNode<Context>>,
                        usize,
                        usize,
                        *const __Cr_function_fn_964f8,
                        bool,
                    ) -> TNode<Object>,
            ),
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterBinaryOpAssembler::ctor(this as *mut InterpreterBinaryOpAssembler, state, bytecode, scale);
        // Mul <src>
        //
        // Multiply accumulator by register <src>.
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        InterpreterBinaryOpAssembler::dtor(this as *mut InterpreterBinaryOpAssembler);
    }
}

/// Div <src>
///
/// Divide register <src> by accumulator.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DivAssembler {
    pub base: InterpreterBinaryOpAssembler,
}

impl rt::Destroy for DivAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut DivAssembler) { DivAssembler::dtor(this) }
}

impl DivAssembler {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterBinaryOpAssembler::ctor(this as *mut InterpreterBinaryOpAssembler, state, bytecode, scale);
        // Div <src>
        //
        // Divide register <src> by accumulator.
    }

    pub unsafe fn Generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        // Div <src>
        //
        // Divide register <src> by accumulator.
        rt::local!(assembler, Self);
        Self::ctor(assembler, state, bytecode::kDiv, scale);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"Div".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            1112,
        );
        Self::GenerateImpl(assembler);
    }

    pub unsafe fn GenerateImpl(this: *mut Self) {
        InterpreterBinaryOpAssembler::BinaryOpWithEmbeddedFeedback(
            this as *mut InterpreterBinaryOpAssembler,
            rt::MemberFn::new(
                BinaryOpAssembler::Generate_DivideWithFeedback_plain
                    as unsafe fn(
                        *mut BinaryOpAssembler,
                        *const __Cr_function_7c2b3<TNode<Context>>,
                        usize,
                        usize,
                        *const __Cr_function_fn_964f8,
                        bool,
                    ) -> TNode<Object>,
            ),
        );
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        InterpreterBinaryOpAssembler::dtor(this as *mut InterpreterBinaryOpAssembler);
    }
}

/// Mod <src>
///
/// Modulo register <src> by accumulator.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ModAssembler {
    pub base: InterpreterBinaryOpAssembler,
}

impl rt::Destroy for ModAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ModAssembler) { ModAssembler::dtor(this) }
}

impl ModAssembler {
    pub unsafe fn Generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        // Mod <src>
        //
        // Modulo register <src> by accumulator.
        rt::local!(assembler, Self);
        Self::ctor(assembler, state, bytecode::kMod, scale);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"Mod".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            1119,
        );
        Self::GenerateImpl(assembler);
    }

    pub unsafe fn GenerateImpl(this: *mut Self) {
        InterpreterBinaryOpAssembler::BinaryOpWithEmbeddedFeedback(
            this as *mut InterpreterBinaryOpAssembler,
            rt::MemberFn::new(
                BinaryOpAssembler::Generate_ModulusWithFeedback_plain
                    as unsafe fn(
                        *mut BinaryOpAssembler,
                        *const __Cr_function_7c2b3<TNode<Context>>,
                        usize,
                        usize,
                        *const __Cr_function_fn_964f8,
                        bool,
                    ) -> TNode<Object>,
            ),
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterBinaryOpAssembler::ctor(this as *mut InterpreterBinaryOpAssembler, state, bytecode, scale);
        // Mod <src>
        //
        // Modulo register <src> by accumulator.
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        InterpreterBinaryOpAssembler::dtor(this as *mut InterpreterBinaryOpAssembler);
    }
}

/// Exp <src>
///
/// Exponentiate register <src> (base) with accumulator (exponent).
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExpAssembler {
    pub base: InterpreterBinaryOpAssembler,
}

impl rt::Destroy for ExpAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ExpAssembler) { ExpAssembler::dtor(this) }
}

impl ExpAssembler {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterBinaryOpAssembler::ctor(this as *mut InterpreterBinaryOpAssembler, state, bytecode, scale);
        // Exp <src>
        //
        // Exponentiate register <src> (base) with accumulator (exponent).
    }

    pub unsafe fn Generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        // Exp <src>
        //
        // Exponentiate register <src> (base) with accumulator (exponent).
        rt::local!(assembler, Self);
        Self::ctor(assembler, state, bytecode::kExp, scale);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"Exp".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            1127,
        );
        Self::GenerateImpl(assembler);
    }

    pub unsafe fn GenerateImpl(this: *mut Self) {
        InterpreterBinaryOpAssembler::BinaryOpWithEmbeddedFeedback(
            this as *mut InterpreterBinaryOpAssembler,
            rt::MemberFn::new(
                BinaryOpAssembler::Generate_ExponentiateWithFeedback_plain
                    as unsafe fn(
                        *mut BinaryOpAssembler,
                        *const __Cr_function_7c2b3<TNode<Context>>,
                        usize,
                        usize,
                        *const __Cr_function_fn_964f8,
                        bool,
                    ) -> TNode<Object>,
            ),
        );
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        InterpreterBinaryOpAssembler::dtor(this as *mut InterpreterBinaryOpAssembler);
    }
}

/// AddSmi <imm>
///
/// Adds an immediate value <imm> to the value in the accumulator.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct AddSmiAssembler {
    pub base: InterpreterBinaryOpAssembler,
}

impl rt::Destroy for AddSmiAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut AddSmiAssembler) { AddSmiAssembler::dtor(this) }
}

impl AddSmiAssembler {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterBinaryOpAssembler::ctor(this as *mut InterpreterBinaryOpAssembler, state, bytecode, scale);
        // AddSmi <imm>
        //
        // Adds an immediate value <imm> to the value in the accumulator.
    }

    pub unsafe fn Generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        // AddSmi <imm>
        //
        // Adds an immediate value <imm> to the value in the accumulator.
        rt::local!(assembler, Self);
        Self::ctor(assembler, state, bytecode::kAddSmi, scale);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"AddSmi".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            1135,
        );
        Self::GenerateImpl(assembler);
    }

    pub unsafe fn GenerateImpl(this: *mut Self) {
        InterpreterBinaryOpAssembler::BinaryOpSmiWithEmbeddedFeedback(
            this as *mut InterpreterBinaryOpAssembler,
            rt::MemberFn::new(
                BinaryOpAssembler::Generate_AddWithFeedback_plain
                    as unsafe fn(
                        *mut BinaryOpAssembler,
                        *const __Cr_function_7c2b3<TNode<Context>>,
                        usize,
                        usize,
                        *const __Cr_function_fn_964f8,
                        bool,
                    ) -> TNode<Object>,
            ),
        );
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        InterpreterBinaryOpAssembler::dtor(this as *mut InterpreterBinaryOpAssembler);
    }
}

/// SubSmi <imm>
///
/// Subtracts an immediate value <imm> from the value in the accumulator.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SubSmiAssembler {
    pub base: InterpreterBinaryOpAssembler,
}

impl rt::Destroy for SubSmiAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut SubSmiAssembler) { SubSmiAssembler::dtor(this) }
}

impl SubSmiAssembler {
    pub unsafe fn Generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        // SubSmi <imm>
        //
        // Subtracts an immediate value <imm> from the value in the accumulator.
        rt::local!(assembler, Self);
        Self::ctor(assembler, state, bytecode::kSubSmi, scale);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"SubSmi".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            1142,
        );
        Self::GenerateImpl(assembler);
    }

    pub unsafe fn GenerateImpl(this: *mut Self) {
        InterpreterBinaryOpAssembler::BinaryOpSmiWithEmbeddedFeedback(
            this as *mut InterpreterBinaryOpAssembler,
            rt::MemberFn::new(
                BinaryOpAssembler::Generate_SubtractWithFeedback_plain
                    as unsafe fn(
                        *mut BinaryOpAssembler,
                        *const __Cr_function_7c2b3<TNode<Context>>,
                        usize,
                        usize,
                        *const __Cr_function_fn_964f8,
                        bool,
                    ) -> TNode<Object>,
            ),
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterBinaryOpAssembler::ctor(this as *mut InterpreterBinaryOpAssembler, state, bytecode, scale);
        // SubSmi <imm>
        //
        // Subtracts an immediate value <imm> from the value in the accumulator.
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        InterpreterBinaryOpAssembler::dtor(this as *mut InterpreterBinaryOpAssembler);
    }
}

/// MulSmi <imm>
///
/// Multiplies an immediate value <imm> to the value in the accumulator.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MulSmiAssembler {
    pub base: InterpreterBinaryOpAssembler,
}

impl rt::Destroy for MulSmiAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut MulSmiAssembler) { MulSmiAssembler::dtor(this) }
}

impl MulSmiAssembler {
    pub unsafe fn Generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        // MulSmi <imm>
        //
        // Multiplies an immediate value <imm> to the value in the accumulator.
        rt::local!(assembler, Self);
        Self::ctor(assembler, state, bytecode::kMulSmi, scale);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"MulSmi".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            1150,
        );
        Self::GenerateImpl(assembler);
    }

    pub unsafe fn GenerateImpl(this: *mut Self) {
        InterpreterBinaryOpAssembler::BinaryOpSmiWithEmbeddedFeedback(
            this as *mut InterpreterBinaryOpAssembler,
            rt::MemberFn::new(
                BinaryOpAssembler::Generate_MultiplyWithFeedback_plain
                    as unsafe fn(
                        *mut BinaryOpAssembler,
                        *const __Cr_function_7c2b3<TNode<Context>>,
                        usize,
                        usize,
                        *const __Cr_function_fn_964f8,
                        bool,
                    ) -> TNode<Object>,
            ),
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterBinaryOpAssembler::ctor(this as *mut InterpreterBinaryOpAssembler, state, bytecode, scale);
        // MulSmi <imm>
        //
        // Multiplies an immediate value <imm> to the value in the accumulator.
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        InterpreterBinaryOpAssembler::dtor(this as *mut InterpreterBinaryOpAssembler);
    }
}

/// DivSmi <imm>
///
/// Divides the value in the accumulator by immediate value <imm>.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DivSmiAssembler {
    pub base: InterpreterBinaryOpAssembler,
}

impl rt::Destroy for DivSmiAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut DivSmiAssembler) { DivSmiAssembler::dtor(this) }
}

impl DivSmiAssembler {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterBinaryOpAssembler::ctor(this as *mut InterpreterBinaryOpAssembler, state, bytecode, scale);
        // DivSmi <imm>
        //
        // Divides the value in the accumulator by immediate value <imm>.
    }

    pub unsafe fn Generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        // DivSmi <imm>
        //
        // Divides the value in the accumulator by immediate value <imm>.
        rt::local!(assembler, Self);
        Self::ctor(assembler, state, bytecode::kDivSmi, scale);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"DivSmi".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            1158,
        );
        Self::GenerateImpl(assembler);
    }

    pub unsafe fn GenerateImpl(this: *mut Self) {
        InterpreterBinaryOpAssembler::BinaryOpSmiWithEmbeddedFeedback(
            this as *mut InterpreterBinaryOpAssembler,
            rt::MemberFn::new(
                BinaryOpAssembler::Generate_DivideWithFeedback_plain
                    as unsafe fn(
                        *mut BinaryOpAssembler,
                        *const __Cr_function_7c2b3<TNode<Context>>,
                        usize,
                        usize,
                        *const __Cr_function_fn_964f8,
                        bool,
                    ) -> TNode<Object>,
            ),
        );
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        InterpreterBinaryOpAssembler::dtor(this as *mut InterpreterBinaryOpAssembler);
    }
}

/// ModSmi <imm>
///
/// Modulo accumulator by immediate value <imm>.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ModSmiAssembler {
    pub base: InterpreterBinaryOpAssembler,
}

impl rt::Destroy for ModSmiAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ModSmiAssembler) { ModSmiAssembler::dtor(this) }
}

impl ModSmiAssembler {
    pub unsafe fn Generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        // ModSmi <imm>
        //
        // Modulo accumulator by immediate value <imm>.
        rt::local!(assembler, Self);
        Self::ctor(assembler, state, bytecode::kModSmi, scale);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"ModSmi".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            1166,
        );
        Self::GenerateImpl(assembler);
    }

    pub unsafe fn GenerateImpl(this: *mut Self) {
        InterpreterBinaryOpAssembler::BinaryOpSmiWithEmbeddedFeedback(
            this as *mut InterpreterBinaryOpAssembler,
            rt::MemberFn::new(
                BinaryOpAssembler::Generate_ModulusWithFeedback_plain
                    as unsafe fn(
                        *mut BinaryOpAssembler,
                        *const __Cr_function_7c2b3<TNode<Context>>,
                        usize,
                        usize,
                        *const __Cr_function_fn_964f8,
                        bool,
                    ) -> TNode<Object>,
            ),
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterBinaryOpAssembler::ctor(this as *mut InterpreterBinaryOpAssembler, state, bytecode, scale);
        // ModSmi <imm>
        //
        // Modulo accumulator by immediate value <imm>.
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        InterpreterBinaryOpAssembler::dtor(this as *mut InterpreterBinaryOpAssembler);
    }
}

/// ExpSmi <imm>
///
/// Exponentiate accumulator (base) with immediate value <imm> (exponent).
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExpSmiAssembler {
    pub base: InterpreterBinaryOpAssembler,
}

impl rt::Destroy for ExpSmiAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ExpSmiAssembler) { ExpSmiAssembler::dtor(this) }
}

impl ExpSmiAssembler {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterBinaryOpAssembler::ctor(this as *mut InterpreterBinaryOpAssembler, state, bytecode, scale);
        // ExpSmi <imm>
        //
        // Exponentiate accumulator (base) with immediate value <imm> (exponent).
    }

    pub unsafe fn Generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        // ExpSmi <imm>
        //
        // Exponentiate accumulator (base) with immediate value <imm> (exponent).
        rt::local!(assembler, Self);
        Self::ctor(assembler, state, bytecode::kExpSmi, scale);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"ExpSmi".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            1174,
        );
        Self::GenerateImpl(assembler);
    }

    pub unsafe fn GenerateImpl(this: *mut Self) {
        InterpreterBinaryOpAssembler::BinaryOpSmiWithEmbeddedFeedback(
            this as *mut InterpreterBinaryOpAssembler,
            rt::MemberFn::new(
                BinaryOpAssembler::Generate_ExponentiateWithFeedback_plain
                    as unsafe fn(
                        *mut BinaryOpAssembler,
                        *const __Cr_function_7c2b3<TNode<Context>>,
                        usize,
                        usize,
                        *const __Cr_function_fn_964f8,
                        bool,
                    ) -> TNode<Object>,
            ),
        );
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        InterpreterBinaryOpAssembler::dtor(this as *mut InterpreterBinaryOpAssembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterBitwiseBinaryOpAssembler {
    pub base: InterpreterAssembler,
}

impl InterpreterBitwiseBinaryOpAssembler {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { InterpreterAssembler::dtor(this as *mut InterpreterAssembler); }

    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        state: *mut CodeAssemblerState,
        bytecode: Bytecode,
        operand_scale: OperandScale,
    ) {
        InterpreterAssembler::ctor(this as *mut InterpreterAssembler, state, bytecode, operand_scale);
    }

    #[inline]
    pub unsafe fn BitwiseBinaryOpWithEmbeddedFeedback(this: *mut Self, bitwise_op: Operation) {
        let left = InterpreterAssembler::LoadRegisterAtOperandIndex(this as *mut InterpreterAssembler, 0);
        let right = InterpreterAssembler::GetAccumulator(this as *mut InterpreterAssembler);
        let context = InterpreterAssembler::GetContext(this as *mut InterpreterAssembler);
        let bytecode_array = InterpreterAssembler::BytecodeArrayTaggedPointer(this as *mut InterpreterAssembler);
        let feedback_offset = InterpreterAssembler::BytecodeOperandOffset(
            this as *mut InterpreterAssembler,
            kEmbeddedFeedbackOperandIndex,
        );
        rt::local!(binop_asm, BinaryOpAssembler);
        BinaryOpAssembler::ctor(binop_asm, CodeAssembler::state(this as *mut CodeAssembler));
        let _binop_asm = rt::guard(binop_asm);
        let result: TNode<Object> = {
            rt::temp!(t_1, __Cr_function_7c2b3<TNode<Context>>);
            rt::temp!(t_2, __Cr_function_fn_964f8);
            __Cr_function_7c2b3::<TNode<Context>>::__Cr_ctor_Lambda_void_Lambda_647_fab96(
                t_1.p(),
                InterpreterBitwiseBinaryOpAssembler_BitwiseBinaryOpWithEmbeddedFeedback_Lambda { context },
            );
            BinaryOpAssembler::Generate_BitwiseBinaryOpWithFeedback(
                binop_asm,
                bitwise_op,
                left,
                right,
                t_1.live(),
                {
                    BinaryOpAssembler::MakeEmbeddedFeedbackUpdater(t_2.p(), binop_asm, bytecode_array, feedback_offset);
                    t_2.live()
                },
                /* rhs_known_smi= */ false,
            )
        };
        InterpreterAssembler::SetAccumulator(this as *mut InterpreterAssembler, result);
        InterpreterAssembler::Dispatch(this as *mut InterpreterAssembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterBitwiseBinaryOpAssembler_BitwiseBinaryOpWithEmbeddedFeedback_Lambda {
    pub context: TNode<Context>,
}

impl InterpreterBitwiseBinaryOpAssembler_BitwiseBinaryOpWithEmbeddedFeedback_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode<Context> { (*this).context }
}

impl InterpreterBitwiseBinaryOpAssembler {
    #[inline]
    pub unsafe fn BitwiseBinarySmiOpWithEmbeddedFeedback(this: *mut Self, bitwise_op: Operation) {
        let left = InterpreterAssembler::GetAccumulator(this as *mut InterpreterAssembler);
        let right = InterpreterAssembler::BytecodeOperandImmSmi(this as *mut InterpreterAssembler, 0);
        let context = InterpreterAssembler::GetContext(this as *mut InterpreterAssembler);
        let bytecode_array = InterpreterAssembler::BytecodeArrayTaggedPointer(this as *mut InterpreterAssembler);
        let feedback_offset = InterpreterAssembler::BytecodeOperandOffset(
            this as *mut InterpreterAssembler,
            kEmbeddedFeedbackOperandIndex,
        );
        rt::local!(binop_asm, BinaryOpAssembler);
        BinaryOpAssembler::ctor(binop_asm, CodeAssembler::state(this as *mut CodeAssembler));
        let _binop_asm = rt::guard(binop_asm);
        let result: TNode<Object> = {
            rt::temp!(t_1, __Cr_function_7c2b3<TNode<Context>>);
            rt::temp!(t_2, __Cr_function_fn_964f8);
            BinaryOpAssembler::Generate_BitwiseBinaryOpWithFeedback(
                binop_asm,
                bitwise_op,
                left,
                TNode::<Object>::new_T::<Smi>(right),
                {
                    __Cr_function_7c2b3::<TNode<Context>>::__Cr_ctor_Lambda_void_Lambda_647_478e1(
                        t_1.p(),
                        InterpreterBitwiseBinaryOpAssembler_BitwiseBinarySmiOpWithEmbeddedFeedback_Lambda { context },
                    );
                    t_1.live()
                },
                {
                    BinaryOpAssembler::MakeEmbeddedFeedbackUpdater(t_2.p(), binop_asm, bytecode_array, feedback_offset);
                    t_2.live()
                },
                /* rhs_known_smi= */ true,
            )
        };
        InterpreterAssembler::SetAccumulator(this as *mut InterpreterAssembler, result);
        InterpreterAssembler::Dispatch(this as *mut InterpreterAssembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterBitwiseBinaryOpAssembler_BitwiseBinarySmiOpWithEmbeddedFeedback_Lambda {
    pub context: TNode<Context>,
}

impl InterpreterBitwiseBinaryOpAssembler_BitwiseBinarySmiOpWithEmbeddedFeedback_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode<Context> { (*this).context }
}

/// BitwiseOr <src>
///
/// BitwiseOr register <src> to accumulator.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitwiseOrAssembler {
    pub base: InterpreterBitwiseBinaryOpAssembler,
}

impl rt::Destroy for BitwiseOrAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut BitwiseOrAssembler) { BitwiseOrAssembler::dtor(this) }
}

impl BitwiseOrAssembler {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterBitwiseBinaryOpAssembler::ctor(
            this as *mut InterpreterBitwiseBinaryOpAssembler,
            state,
            bytecode,
            scale,
        );
        // BitwiseOr <src>
        //
        // BitwiseOr register <src> to accumulator.
    }

    pub unsafe fn Generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        // BitwiseOr <src>
        //
        // BitwiseOr register <src> to accumulator.
        rt::local!(assembler, Self);
        Self::ctor(assembler, state, bytecode::kBitwiseOr, scale);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"BitwiseOr".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            1228,
        );
        Self::GenerateImpl(assembler);
    }

    pub unsafe fn GenerateImpl(this: *mut Self) {
        InterpreterBitwiseBinaryOpAssembler::BitwiseBinaryOpWithEmbeddedFeedback(
            this as *mut InterpreterBitwiseBinaryOpAssembler,
            operation::kBitwiseOr,
        );
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        InterpreterBitwiseBinaryOpAssembler::dtor(this as *mut InterpreterBitwiseBinaryOpAssembler);
    }
}

/// BitwiseXor <src>
///
/// BitwiseXor register <src> to accumulator.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitwiseXorAssembler {
    pub base: InterpreterBitwiseBinaryOpAssembler,
}

impl rt::Destroy for BitwiseXorAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut BitwiseXorAssembler) { BitwiseXorAssembler::dtor(this) }
}

impl BitwiseXorAssembler {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterBitwiseBinaryOpAssembler::ctor(
            this as *mut InterpreterBitwiseBinaryOpAssembler,
            state,
            bytecode,
            scale,
        );
        // BitwiseXor <src>
        //
        // BitwiseXor register <src> to accumulator.
    }

    pub unsafe fn Generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        // BitwiseXor <src>
        //
        // BitwiseXor register <src> to accumulator.
        rt::local!(assembler, Self);
        Self::ctor(assembler, state, bytecode::kBitwiseXor, scale);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"BitwiseXor".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            1235,
        );
        Self::GenerateImpl(assembler);
    }

    pub unsafe fn GenerateImpl(this: *mut Self) {
        InterpreterBitwiseBinaryOpAssembler::BitwiseBinaryOpWithEmbeddedFeedback(
            this as *mut InterpreterBitwiseBinaryOpAssembler,
            operation::kBitwiseXor,
        );
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        InterpreterBitwiseBinaryOpAssembler::dtor(this as *mut InterpreterBitwiseBinaryOpAssembler);
    }
}

/// BitwiseAnd <src>
///
/// BitwiseAnd register <src> to accumulator.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitwiseAndAssembler {
    pub base: InterpreterBitwiseBinaryOpAssembler,
}

impl rt::Destroy for BitwiseAndAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut BitwiseAndAssembler) { BitwiseAndAssembler::dtor(this) }
}

impl BitwiseAndAssembler {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterBitwiseBinaryOpAssembler::ctor(
            this as *mut InterpreterBitwiseBinaryOpAssembler,
            state,
            bytecode,
            scale,
        );
        // BitwiseAnd <src>
        //
        // BitwiseAnd register <src> to accumulator.
    }

    pub unsafe fn Generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        // BitwiseAnd <src>
        //
        // BitwiseAnd register <src> to accumulator.
        rt::local!(assembler, Self);
        Self::ctor(assembler, state, bytecode::kBitwiseAnd, scale);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"BitwiseAnd".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            1242,
        );
        Self::GenerateImpl(assembler);
    }

    pub unsafe fn GenerateImpl(this: *mut Self) {
        InterpreterBitwiseBinaryOpAssembler::BitwiseBinaryOpWithEmbeddedFeedback(
            this as *mut InterpreterBitwiseBinaryOpAssembler,
            operation::kBitwiseAnd,
        );
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        InterpreterBitwiseBinaryOpAssembler::dtor(this as *mut InterpreterBitwiseBinaryOpAssembler);
    }
}

/// ShiftLeft <src>
///
/// Left shifts register <src> by the count specified in the accumulator.
/// Register <src> is converted to an int32 and the accumulator to uint32
/// before the operation. 5 lsb bits from the accumulator are used as count
/// i.e. <src> << (accumulator & 0x1F).
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ShiftLeftAssembler {
    pub base: InterpreterBitwiseBinaryOpAssembler,
}

impl rt::Destroy for ShiftLeftAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ShiftLeftAssembler) { ShiftLeftAssembler::dtor(this) }
}

impl ShiftLeftAssembler {
    pub unsafe fn Generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        // ShiftLeft <src>
        //
        // Left shifts register <src> by the count specified in the accumulator.
        // Register <src> is converted to an int32 and the accumulator to uint32
        // before the operation. 5 lsb bits from the accumulator are used as count
        // i.e. <src> << (accumulator & 0x1F).
        rt::local!(assembler, Self);
        Self::ctor(assembler, state, bytecode::kShiftLeft, scale);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"ShiftLeft".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            1252,
        );
        Self::GenerateImpl(assembler);
    }

    pub unsafe fn GenerateImpl(this: *mut Self) {
        InterpreterBitwiseBinaryOpAssembler::BitwiseBinaryOpWithEmbeddedFeedback(
            this as *mut InterpreterBitwiseBinaryOpAssembler,
            operation::kShiftLeft,
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterBitwiseBinaryOpAssembler::ctor(
            this as *mut InterpreterBitwiseBinaryOpAssembler,
            state,
            bytecode,
            scale,
        );
        // ShiftLeft <src>
        //
        // Left shifts register <src> by the count specified in the accumulator.
        // Register <src> is converted to an int32 and the accumulator to uint32
        // before the operation. 5 lsb bits from the accumulator are used as count
        // i.e. <src> << (accumulator & 0x1F).
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        InterpreterBitwiseBinaryOpAssembler::dtor(this as *mut InterpreterBitwiseBinaryOpAssembler);
    }
}

/// ShiftRight <src>
///
/// Right shifts register <src> by the count specified in the accumulator.
/// Result is sign extended. Register <src> is converted to an int32 and the
/// accumulator to uint32 before the operation. 5 lsb bits from the accumulator
/// are used as count i.e. <src> >> (accumulator & 0x1F).
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ShiftRightAssembler {
    pub base: InterpreterBitwiseBinaryOpAssembler,
}

impl rt::Destroy for ShiftRightAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ShiftRightAssembler) { ShiftRightAssembler::dtor(this) }
}

impl ShiftRightAssembler {
    pub unsafe fn Generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        // ShiftRight <src>
        //
        // Right shifts register <src> by the count specified in the accumulator.
        // Result is sign extended. Register <src> is converted to an int32 and the
        // accumulator to uint32 before the operation. 5 lsb bits from the accumulator
        // are used as count i.e. <src> >> (accumulator & 0x1F).
        rt::local!(assembler, Self);
        Self::ctor(assembler, state, bytecode::kShiftRight, scale);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"ShiftRight".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            1262,
        );
        Self::GenerateImpl(assembler);
    }

    pub unsafe fn GenerateImpl(this: *mut Self) {
        InterpreterBitwiseBinaryOpAssembler::BitwiseBinaryOpWithEmbeddedFeedback(
            this as *mut InterpreterBitwiseBinaryOpAssembler,
            operation::kShiftRight,
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterBitwiseBinaryOpAssembler::ctor(
            this as *mut InterpreterBitwiseBinaryOpAssembler,
            state,
            bytecode,
            scale,
        );
        // ShiftRight <src>
        //
        // Right shifts register <src> by the count specified in the accumulator.
        // Result is sign extended. Register <src> is converted to an int32 and the
        // accumulator to uint32 before the operation. 5 lsb bits from the accumulator
        // are used as count i.e. <src> >> (accumulator & 0x1F).
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        InterpreterBitwiseBinaryOpAssembler::dtor(this as *mut InterpreterBitwiseBinaryOpAssembler);
    }
}

/// ShiftRightLogical <src>
///
/// Right Shifts register <src> by the count specified in the accumulator.
/// Result is zero-filled. The accumulator and register <src> are converted to
/// uint32 before the operation 5 lsb bits from the accumulator are used as
/// count i.e. <src> << (accumulator & 0x1F).
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ShiftRightLogicalAssembler {
    pub base: InterpreterBitwiseBinaryOpAssembler,
}

impl rt::Destroy for ShiftRightLogicalAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ShiftRightLogicalAssembler) { ShiftRightLogicalAssembler::dtor(this) }
}

impl ShiftRightLogicalAssembler {
    pub unsafe fn Generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        // ShiftRightLogical <src>
        //
        // Right Shifts register <src> by the count specified in the accumulator.
        // Result is zero-filled. The accumulator and register <src> are converted to
        // uint32 before the operation 5 lsb bits from the accumulator are used as
        // count i.e. <src> << (accumulator & 0x1F).
        rt::local!(assembler, Self);
        Self::ctor(assembler, state, bytecode::kShiftRightLogical, scale);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"ShiftRightLogical".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            1272,
        );
        Self::GenerateImpl(assembler);
    }

    pub unsafe fn GenerateImpl(this: *mut Self) {
        InterpreterBitwiseBinaryOpAssembler::BitwiseBinaryOpWithEmbeddedFeedback(
            this as *mut InterpreterBitwiseBinaryOpAssembler,
            operation::kShiftRightLogical,
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterBitwiseBinaryOpAssembler::ctor(
            this as *mut InterpreterBitwiseBinaryOpAssembler,
            state,
            bytecode,
            scale,
        );
        // ShiftRightLogical <src>
        //
        // Right Shifts register <src> by the count specified in the accumulator.
        // Result is zero-filled. The accumulator and register <src> are converted to
        // uint32 before the operation 5 lsb bits from the accumulator are used as
        // count i.e. <src> << (accumulator & 0x1F).
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        InterpreterBitwiseBinaryOpAssembler::dtor(this as *mut InterpreterBitwiseBinaryOpAssembler);
    }
}

/// BitwiseOrSmi <imm>
///
/// BitwiseOrSmi accumulator with <imm>.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitwiseOrSmiAssembler {
    pub base: InterpreterBitwiseBinaryOpAssembler,
}

impl rt::Destroy for BitwiseOrSmiAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut BitwiseOrSmiAssembler) { BitwiseOrSmiAssembler::dtor(this) }
}

impl BitwiseOrSmiAssembler {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterBitwiseBinaryOpAssembler::ctor(
            this as *mut InterpreterBitwiseBinaryOpAssembler,
            state,
            bytecode,
            scale,
        );
        // BitwiseOrSmi <imm>
        //
        // BitwiseOrSmi accumulator with <imm>.
    }

    pub unsafe fn Generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        // BitwiseOrSmi <imm>
        //
        // BitwiseOrSmi accumulator with <imm>.
        rt::local!(assembler, Self);
        Self::ctor(assembler, state, bytecode::kBitwiseOrSmi, scale);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"BitwiseOrSmi".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            1279,
        );
        Self::GenerateImpl(assembler);
    }

    pub unsafe fn GenerateImpl(this: *mut Self) {
        InterpreterBitwiseBinaryOpAssembler::BitwiseBinarySmiOpWithEmbeddedFeedback(
            this as *mut InterpreterBitwiseBinaryOpAssembler,
            operation::kBitwiseOr,
        );
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        InterpreterBitwiseBinaryOpAssembler::dtor(this as *mut InterpreterBitwiseBinaryOpAssembler);
    }
}

/// BitwiseXorSmi <imm>
///
/// BitwiseXorSmi accumulator with <imm>.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitwiseXorSmiAssembler {
    pub base: InterpreterBitwiseBinaryOpAssembler,
}

impl rt::Destroy for BitwiseXorSmiAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut BitwiseXorSmiAssembler) { BitwiseXorSmiAssembler::dtor(this) }
}

impl BitwiseXorSmiAssembler {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterBitwiseBinaryOpAssembler::ctor(
            this as *mut InterpreterBitwiseBinaryOpAssembler,
            state,
            bytecode,
            scale,
        );
        // BitwiseXorSmi <imm>
        //
        // BitwiseXorSmi accumulator with <imm>.
    }

    pub unsafe fn Generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        // BitwiseXorSmi <imm>
        //
        // BitwiseXorSmi accumulator with <imm>.
        rt::local!(assembler, Self);
        Self::ctor(assembler, state, bytecode::kBitwiseXorSmi, scale);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"BitwiseXorSmi".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            1286,
        );
        Self::GenerateImpl(assembler);
    }

    pub unsafe fn GenerateImpl(this: *mut Self) {
        InterpreterBitwiseBinaryOpAssembler::BitwiseBinarySmiOpWithEmbeddedFeedback(
            this as *mut InterpreterBitwiseBinaryOpAssembler,
            operation::kBitwiseXor,
        );
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        InterpreterBitwiseBinaryOpAssembler::dtor(this as *mut InterpreterBitwiseBinaryOpAssembler);
    }
}

/// BitwiseAndSmi <imm>
///
/// BitwiseAndSmi accumulator with <imm>.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitwiseAndSmiAssembler {
    pub base: InterpreterBitwiseBinaryOpAssembler,
}

impl rt::Destroy for BitwiseAndSmiAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut BitwiseAndSmiAssembler) { BitwiseAndSmiAssembler::dtor(this) }
}

impl BitwiseAndSmiAssembler {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterBitwiseBinaryOpAssembler::ctor(
            this as *mut InterpreterBitwiseBinaryOpAssembler,
            state,
            bytecode,
            scale,
        );
        // BitwiseAndSmi <imm>
        //
        // BitwiseAndSmi accumulator with <imm>.
    }

    pub unsafe fn Generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        // BitwiseAndSmi <imm>
        //
        // BitwiseAndSmi accumulator with <imm>.
        rt::local!(assembler, Self);
        Self::ctor(assembler, state, bytecode::kBitwiseAndSmi, scale);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"BitwiseAndSmi".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            1293,
        );
        Self::GenerateImpl(assembler);
    }

    pub unsafe fn GenerateImpl(this: *mut Self) {
        InterpreterBitwiseBinaryOpAssembler::BitwiseBinarySmiOpWithEmbeddedFeedback(
            this as *mut InterpreterBitwiseBinaryOpAssembler,
            operation::kBitwiseAnd,
        );
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        InterpreterBitwiseBinaryOpAssembler::dtor(this as *mut InterpreterBitwiseBinaryOpAssembler);
    }
}

/// BitwiseNot <feedback_index>
///
/// Perform bitwise-not on the accumulator.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitwiseNotAssembler {
    pub base: InterpreterAssembler,
}

impl rt::Destroy for BitwiseNotAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut BitwiseNotAssembler) { BitwiseNotAssembler::dtor(this) }
}

impl BitwiseNotAssembler {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::ctor(this as *mut InterpreterAssembler, state, bytecode, scale);
        // BitwiseNot <feedback_index>
        //
        // Perform bitwise-not on the accumulator.
    }

    pub unsafe fn Generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        // BitwiseNot <feedback_index>
        //
        // Perform bitwise-not on the accumulator.
        rt::local!(assembler, Self);
        Self::ctor(assembler, state, bytecode::kBitwiseNot, scale);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"BitwiseNot".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            1302,
        );
        Self::GenerateImpl(assembler);
    }

    pub unsafe fn GenerateImpl(this: *mut Self) {
        let value = InterpreterAssembler::GetAccumulator(this as *mut InterpreterAssembler);
        let context = InterpreterAssembler::GetContext(this as *mut InterpreterAssembler);
        let bytecode_array = InterpreterAssembler::BytecodeArrayTaggedPointer(this as *mut InterpreterAssembler);
        let feedback_offset = InterpreterAssembler::BytecodeOperandOffset(
            this as *mut InterpreterAssembler,
            kUnaryEmbeddedFeedbackOperandIndex,
        );
        rt::local!(unary_op_asm, UnaryOpAssembler);
        UnaryOpAssembler::ctor(unary_op_asm, CodeAssembler::state(this as *mut CodeAssembler));
        let _unary_op_asm = rt::guard(unary_op_asm);
        let result: TNode<Object> = {
            rt::temp!(t_1, __Cr_function_fn_964f8);
            UnaryOpAssembler::MakeEmbeddedFeedbackUpdater(t_1.p(), unary_op_asm, bytecode_array, feedback_offset);
            UnaryOpAssembler::Generate_BitwiseNotWithFeedback(unary_op_asm, context, value, t_1.live())
        };
        InterpreterAssembler::SetAccumulator(this as *mut InterpreterAssembler, result);
        InterpreterAssembler::Dispatch(this as *mut InterpreterAssembler);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { InterpreterAssembler::dtor(this as *mut InterpreterAssembler); }
}

/// ShiftLeftSmi <imm>
///
/// Left shifts accumulator by the count specified in <imm>.
/// The accumulator is converted to an int32 before the operation. The 5
/// lsb bits from <imm> are used as count i.e. <src> << (<imm> & 0x1F).
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ShiftLeftSmiAssembler {
    pub base: InterpreterBitwiseBinaryOpAssembler,
}

impl rt::Destroy for ShiftLeftSmiAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ShiftLeftSmiAssembler) { ShiftLeftSmiAssembler::dtor(this) }
}

impl ShiftLeftSmiAssembler {
    pub unsafe fn Generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        // ShiftLeftSmi <imm>
        //
        // Left shifts accumulator by the count specified in <imm>.
        // The accumulator is converted to an int32 before the operation. The 5
        // lsb bits from <imm> are used as count i.e. <src> << (<imm> & 0x1F).
        rt::local!(assembler, Self);
        Self::ctor(assembler, state, bytecode::kShiftLeftSmi, scale);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"ShiftLeftSmi".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            1326,
        );
        Self::GenerateImpl(assembler);
    }

    pub unsafe fn GenerateImpl(this: *mut Self) {
        InterpreterBitwiseBinaryOpAssembler::BitwiseBinarySmiOpWithEmbeddedFeedback(
            this as *mut InterpreterBitwiseBinaryOpAssembler,
            operation::kShiftLeft,
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterBitwiseBinaryOpAssembler::ctor(
            this as *mut InterpreterBitwiseBinaryOpAssembler,
            state,
            bytecode,
            scale,
        );
        // ShiftLeftSmi <imm>
        //
        // Left shifts accumulator by the count specified in <imm>.
        // The accumulator is converted to an int32 before the operation. The 5
        // lsb bits from <imm> are used as count i.e. <src> << (<imm> & 0x1F).
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        InterpreterBitwiseBinaryOpAssembler::dtor(this as *mut InterpreterBitwiseBinaryOpAssembler);
    }
}

/// ShiftRightSmi <imm>
///
/// Right shifts accumulator by the count specified in <imm>. Result is sign
/// extended. The accumulator is converted to an int32 before the operation. The
/// 5 lsb bits from <imm> are used as count i.e. <src> >> (<imm> & 0x1F).
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ShiftRightSmiAssembler {
    pub base: InterpreterBitwiseBinaryOpAssembler,
}

impl rt::Destroy for ShiftRightSmiAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ShiftRightSmiAssembler) { ShiftRightSmiAssembler::dtor(this) }
}

impl ShiftRightSmiAssembler {
    pub unsafe fn Generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        // ShiftRightSmi <imm>
        //
        // Right shifts accumulator by the count specified in <imm>. Result is sign
        // extended. The accumulator is converted to an int32 before the operation. The
        // 5 lsb bits from <imm> are used as count i.e. <src> >> (<imm> & 0x1F).
        rt::local!(assembler, Self);
        Self::ctor(assembler, state, bytecode::kShiftRightSmi, scale);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"ShiftRightSmi".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            1335,
        );
        Self::GenerateImpl(assembler);
    }

    pub unsafe fn GenerateImpl(this: *mut Self) {
        InterpreterBitwiseBinaryOpAssembler::BitwiseBinarySmiOpWithEmbeddedFeedback(
            this as *mut InterpreterBitwiseBinaryOpAssembler,
            operation::kShiftRight,
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterBitwiseBinaryOpAssembler::ctor(
            this as *mut InterpreterBitwiseBinaryOpAssembler,
            state,
            bytecode,
            scale,
        );
        // ShiftRightSmi <imm>
        //
        // Right shifts accumulator by the count specified in <imm>. Result is sign
        // extended. The accumulator is converted to an int32 before the operation. The
        // 5 lsb bits from <imm> are used as count i.e. <src> >> (<imm> & 0x1F).
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        InterpreterBitwiseBinaryOpAssembler::dtor(this as *mut InterpreterBitwiseBinaryOpAssembler);
    }
}

/// ShiftRightLogicalSmi <imm>
///
/// Right shifts accumulator by the count specified in <imm>. Result is zero
/// extended. The accumulator is converted to an int32 before the operation. The
/// 5 lsb bits from <imm> are used as count i.e. <src> >>> (<imm> & 0x1F).
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ShiftRightLogicalSmiAssembler {
    pub base: InterpreterBitwiseBinaryOpAssembler,
}

impl rt::Destroy for ShiftRightLogicalSmiAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ShiftRightLogicalSmiAssembler) { ShiftRightLogicalSmiAssembler::dtor(this) }
}

impl ShiftRightLogicalSmiAssembler {
    pub unsafe fn Generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        // ShiftRightLogicalSmi <imm>
        //
        // Right shifts accumulator by the count specified in <imm>. Result is zero
        // extended. The accumulator is converted to an int32 before the operation. The
        // 5 lsb bits from <imm> are used as count i.e. <src> >>> (<imm> & 0x1F).
        rt::local!(assembler, Self);
        Self::ctor(assembler, state, bytecode::kShiftRightLogicalSmi, scale);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"ShiftRightLogicalSmi".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            1344,
        );
        Self::GenerateImpl(assembler);
    }

    pub unsafe fn GenerateImpl(this: *mut Self) {
        InterpreterBitwiseBinaryOpAssembler::BitwiseBinarySmiOpWithEmbeddedFeedback(
            this as *mut InterpreterBitwiseBinaryOpAssembler,
            operation::kShiftRightLogical,
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterBitwiseBinaryOpAssembler::ctor(
            this as *mut InterpreterBitwiseBinaryOpAssembler,
            state,
            bytecode,
            scale,
        );
        // ShiftRightLogicalSmi <imm>
        //
        // Right shifts accumulator by the count specified in <imm>. Result is zero
        // extended. The accumulator is converted to an int32 before the operation. The
        // 5 lsb bits from <imm> are used as count i.e. <src> >>> (<imm> & 0x1F).
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        InterpreterBitwiseBinaryOpAssembler::dtor(this as *mut InterpreterBitwiseBinaryOpAssembler);
    }
}

/// Negate <feedback_index>
///
/// Perform arithmetic negation on the accumulator.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct NegateAssembler {
    pub base: InterpreterAssembler,
}

impl rt::Destroy for NegateAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut NegateAssembler) { NegateAssembler::dtor(this) }
}

impl NegateAssembler {
    pub unsafe fn Generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        // Negate <feedback_index>
        //
        // Perform arithmetic negation on the accumulator.
        rt::local!(assembler, Self);
        Self::ctor(assembler, state, bytecode::kNegate, scale);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"Negate".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            1351,
        );
        Self::GenerateImpl(assembler);
    }

    pub unsafe fn GenerateImpl(this: *mut Self) {
        let value = InterpreterAssembler::GetAccumulator(this as *mut InterpreterAssembler);
        let context = InterpreterAssembler::GetContext(this as *mut InterpreterAssembler);
        let bytecode_array = InterpreterAssembler::BytecodeArrayTaggedPointer(this as *mut InterpreterAssembler);
        let feedback_offset = InterpreterAssembler::BytecodeOperandOffset(
            this as *mut InterpreterAssembler,
            kUnaryEmbeddedFeedbackOperandIndex,
        );
        rt::local!(unary_op_asm, UnaryOpAssembler);
        UnaryOpAssembler::ctor(unary_op_asm, CodeAssembler::state(this as *mut CodeAssembler));
        let _unary_op_asm = rt::guard(unary_op_asm);
        let result: TNode<Object> = {
            rt::temp!(t_1, __Cr_function_fn_964f8);
            UnaryOpAssembler::MakeEmbeddedFeedbackUpdater(t_1.p(), unary_op_asm, bytecode_array, feedback_offset);
            UnaryOpAssembler::Generate_NegateWithFeedback(unary_op_asm, context, value, t_1.live())
        };
        InterpreterAssembler::SetAccumulator(this as *mut InterpreterAssembler, result);
        InterpreterAssembler::Dispatch(this as *mut InterpreterAssembler);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::ctor(this as *mut InterpreterAssembler, state, bytecode, scale);
        // Negate <feedback_index>
        //
        // Perform arithmetic negation on the accumulator.
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { InterpreterAssembler::dtor(this as *mut InterpreterAssembler); }
}

/// ToName <dst>
///
/// Convert the object referenced by the accumulator to a name.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ToNameAssembler {
    pub base: InterpreterAssembler,
}

impl rt::Destroy for ToNameAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ToNameAssembler) { ToNameAssembler::dtor(this) }
}

impl ToNameAssembler {
    pub unsafe fn Generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        // ToName <dst>
        //
        // Convert the object referenced by the accumulator to a name.
        rt::local!(assembler, Self);
        Self::ctor(assembler, state, bytecode::kToName, scale);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"ToName".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            1371,
        );
        Self::GenerateImpl(assembler);
    }

    pub unsafe fn GenerateImpl(this: *mut Self) {
        let object = InterpreterAssembler::GetAccumulator(this as *mut InterpreterAssembler);
        let context = InterpreterAssembler::GetContext(this as *mut InterpreterAssembler);
        let result = CodeAssembler::CallBuiltin::<Object>(
            this as *mut CodeAssembler,
            builtin::ToName,
            TNode::<Object>::new_T::<Context>(context),
            object,
        );
        InterpreterAssembler::SetAccumulator(this as *mut InterpreterAssembler, result);
        InterpreterAssembler::Dispatch(this as *mut InterpreterAssembler);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::ctor(this as *mut InterpreterAssembler, state, bytecode, scale);
        // ToName <dst>
        //
        // Convert the object referenced by the accumulator to a name.
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { InterpreterAssembler::dtor(this as *mut InterpreterAssembler); }
}

/// ToNumber <slot>
///
/// Convert the object referenced by the accumulator to a number.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ToNumberAssembler {
    pub base: InterpreterAssembler,
}

impl rt::Destroy for ToNumberAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ToNumberAssembler) { ToNumberAssembler::dtor(this) }
}

impl ToNumberAssembler {
    pub unsafe fn Generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        // ToNumber <slot>
        //
        // Convert the object referenced by the accumulator to a number.
        rt::local!(assembler, Self);
        Self::ctor(assembler, state, bytecode::kToNumber, scale);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"ToNumber".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            1382,
        );
        Self::GenerateImpl(assembler);
    }

    pub unsafe fn GenerateImpl(this: *mut Self) {
        InterpreterAssembler::ToNumberOrNumeric(this as *mut InterpreterAssembler, object_conversion::kToNumber);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::ctor(this as *mut InterpreterAssembler, state, bytecode, scale);
        // ToNumber <slot>
        //
        // Convert the object referenced by the accumulator to a number.
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { InterpreterAssembler::dtor(this as *mut InterpreterAssembler); }
}

/// ToNumeric <slot>
///
/// Convert the object referenced by the accumulator to a numeric.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ToNumericAssembler {
    pub base: InterpreterAssembler,
}

impl rt::Destroy for ToNumericAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ToNumericAssembler) { ToNumericAssembler::dtor(this) }
}

impl ToNumericAssembler {
    pub unsafe fn Generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        // ToNumeric <slot>
        //
        // Convert the object referenced by the accumulator to a numeric.
        rt::local!(assembler, Self);
        Self::ctor(assembler, state, bytecode::kToNumeric, scale);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"ToNumeric".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            1389,
        );
        Self::GenerateImpl(assembler);
    }

    pub unsafe fn GenerateImpl(this: *mut Self) {
        InterpreterAssembler::ToNumberOrNumeric(this as *mut InterpreterAssembler, object_conversion::kToNumeric);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::ctor(this as *mut InterpreterAssembler, state, bytecode, scale);
        // ToNumeric <slot>
        //
        // Convert the object referenced by the accumulator to a numeric.
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { InterpreterAssembler::dtor(this as *mut InterpreterAssembler); }
}

/// ToObject <dst>
///
/// Convert the object referenced by the accumulator to a JSReceiver.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ToObjectAssembler {
    pub base: InterpreterAssembler,
}

impl rt::Destroy for ToObjectAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ToObjectAssembler) { ToObjectAssembler::dtor(this) }
}

impl ToObjectAssembler {
    pub unsafe fn Generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        // ToObject <dst>
        //
        // Convert the object referenced by the accumulator to a JSReceiver.
        rt::local!(assembler, Self);
        Self::ctor(assembler, state, bytecode::kToObject, scale);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"ToObject".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            1396,
        );
        Self::GenerateImpl(assembler);
    }

    pub unsafe fn GenerateImpl(this: *mut Self) {
        let accumulator = InterpreterAssembler::GetAccumulator(this as *mut InterpreterAssembler);
        let context = InterpreterAssembler::GetContext(this as *mut InterpreterAssembler);
        let result = CodeAssembler::CallBuiltin::<Object>(
            this as *mut CodeAssembler,
            builtin::ToObject,
            TNode::<Object>::new_T::<Context>(context),
            accumulator,
        );
        InterpreterAssembler::StoreRegisterAtOperandIndex(this as *mut InterpreterAssembler, result, 0);
        InterpreterAssembler::Dispatch(this as *mut InterpreterAssembler);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::ctor(this as *mut InterpreterAssembler, state, bytecode, scale);
        // ToObject <dst>
        //
        // Convert the object referenced by the accumulator to a JSReceiver.
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { InterpreterAssembler::dtor(this as *mut InterpreterAssembler); }
}

/// ToString
///
/// Convert the accumulator to a String.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ToStringAssembler {
    pub base: InterpreterAssembler,
}

impl rt::Destroy for ToStringAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ToStringAssembler) { ToStringAssembler::dtor(this) }
}

impl ToStringAssembler {
    pub unsafe fn Generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        // ToString
        //
        // Convert the accumulator to a String.
        rt::local!(assembler, Self);
        Self::ctor(assembler, state, bytecode::kToString, scale);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"ToString".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            1407,
        );
        Self::GenerateImpl(assembler);
    }

    pub unsafe fn GenerateImpl(this: *mut Self) {
        InterpreterAssembler::SetAccumulator(
            this as *mut InterpreterAssembler,
            TNode::<Object>::new_T::<String_>(CodeStubAssembler::ToString_Inline(
                this as *mut CodeStubAssembler,
                InterpreterAssembler::GetContext(this as *mut InterpreterAssembler),
                InterpreterAssembler::GetAccumulator(this as *mut InterpreterAssembler),
            )),
        );
        InterpreterAssembler::Dispatch(this as *mut InterpreterAssembler);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::ctor(this as *mut InterpreterAssembler, state, bytecode, scale);
        // ToString
        //
        // Convert the accumulator to a String.
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { InterpreterAssembler::dtor(this as *mut InterpreterAssembler); }
}

/// ToString
///
/// Convert the accumulator to a String.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ToBooleanAssembler {
    pub base: InterpreterAssembler,
}

impl rt::Destroy for ToBooleanAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ToBooleanAssembler) { ToBooleanAssembler::dtor(this) }
}

impl ToBooleanAssembler {
    pub unsafe fn Generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        // ToString
        //
        // Convert the accumulator to a String.
        rt::local!(assembler, Self);
        Self::ctor(assembler, state, bytecode::kToBoolean, scale);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"ToBoolean".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            1415,
        );
        Self::GenerateImpl(assembler);
    }

    pub unsafe fn GenerateImpl(this: *mut Self) {
        let value = InterpreterAssembler::GetAccumulator(this as *mut InterpreterAssembler);
        rt::local!(result, TypedCodeAssemblerVariable<Boolean>);
        TypedCodeAssemblerVariable::<Boolean>::ctor::<{ PhiMachineRepresentationOf_Boolean }>(
            result,
            this as *mut CodeAssembler,
        );
        let _result = rt::guard(result);
        rt::local!(if_true, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(if_true, this as *mut CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _if_true = rt::guard(if_true);
        rt::local!(if_false, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(if_false, this as *mut CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _if_false = rt::guard(if_false);
        rt::local!(end, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(end, this as *mut CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _end = rt::guard(end);
        CodeStubAssembler::BranchIfToBooleanIsTrue(this as *mut CodeStubAssembler, value, if_true, if_false);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, if_true);
        TypedCodeAssemblerVariable::<Boolean>::op_assign(
            result,
            TNode::<Boolean>::new_T::<ReadOnly<True>>(CodeStubAssembler::TrueConstant(this as *mut CodeStubAssembler)),
        );
        CodeAssembler::Goto(this as *mut CodeAssembler, end);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, if_false);
        TypedCodeAssemblerVariable::<Boolean>::op_assign(
            result,
            TNode::<Boolean>::new_T::<ReadOnly<False>>(CodeStubAssembler::FalseConstant(
                this as *mut CodeStubAssembler,
            )),
        );
        CodeAssembler::Goto(this as *mut CodeAssembler, end);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, end);
        InterpreterAssembler::SetAccumulator(
            this as *mut InterpreterAssembler,
            TNode::<Object>::new_T::<Boolean>(TypedCodeAssemblerVariable::<Boolean>::value(result)),
        );
        InterpreterAssembler::Dispatch(this as *mut InterpreterAssembler);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::ctor(this as *mut InterpreterAssembler, state, bytecode, scale);
        // ToString
        //
        // Convert the accumulator to a String.
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { InterpreterAssembler::dtor(this as *mut InterpreterAssembler); }
}

/// Inc <feedback_index>
///
/// Increments value in the accumulator by one.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct IncAssembler {
    pub base: InterpreterAssembler,
}

impl rt::Destroy for IncAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut IncAssembler) { IncAssembler::dtor(this) }
}

impl IncAssembler {
    pub unsafe fn Generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        // Inc <feedback_index>
        //
        // Increments value in the accumulator by one.
        rt::local!(assembler, Self);
        Self::ctor(assembler, state, bytecode::kInc, scale);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"Inc".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            1438,
        );
        Self::GenerateImpl(assembler);
    }

    pub unsafe fn GenerateImpl(this: *mut Self) {
        let value = InterpreterAssembler::GetAccumulator(this as *mut InterpreterAssembler);
        let context = InterpreterAssembler::GetContext(this as *mut InterpreterAssembler);
        let bytecode_array = InterpreterAssembler::BytecodeArrayTaggedPointer(this as *mut InterpreterAssembler);
        let feedback_offset = InterpreterAssembler::BytecodeOperandOffset(
            this as *mut InterpreterAssembler,
            kUnaryEmbeddedFeedbackOperandIndex,
        );
        rt::local!(unary_op_asm, UnaryOpAssembler);
        UnaryOpAssembler::ctor(unary_op_asm, CodeAssembler::state(this as *mut CodeAssembler));
        let _unary_op_asm = rt::guard(unary_op_asm);
        let result: TNode<Object> = {
            rt::temp!(t_1, __Cr_function_fn_964f8);
            UnaryOpAssembler::MakeEmbeddedFeedbackUpdater(t_1.p(), unary_op_asm, bytecode_array, feedback_offset);
            UnaryOpAssembler::Generate_IncrementWithFeedback(unary_op_asm, context, value, t_1.live())
        };
        InterpreterAssembler::SetAccumulator(this as *mut InterpreterAssembler, result);
        InterpreterAssembler::Dispatch(this as *mut InterpreterAssembler);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::ctor(this as *mut InterpreterAssembler, state, bytecode, scale);
        // Inc <feedback_index>
        //
        // Increments value in the accumulator by one.
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { InterpreterAssembler::dtor(this as *mut InterpreterAssembler); }
}

/// Dec <feedback_index>
///
/// Decrements value in the accumulator by one.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DecAssembler {
    pub base: InterpreterAssembler,
}

impl rt::Destroy for DecAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut DecAssembler) { DecAssembler::dtor(this) }
}

impl DecAssembler {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::ctor(this as *mut InterpreterAssembler, state, bytecode, scale);
        // Dec <feedback_index>
        //
        // Decrements value in the accumulator by one.
    }

    pub unsafe fn Generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        // Dec <feedback_index>
        //
        // Decrements value in the accumulator by one.
        rt::local!(assembler, Self);
        Self::ctor(assembler, state, bytecode::kDec, scale);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"Dec".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            1458,
        );
        Self::GenerateImpl(assembler);
    }

    pub unsafe fn GenerateImpl(this: *mut Self) {
        let value = InterpreterAssembler::GetAccumulator(this as *mut InterpreterAssembler);
        let context = InterpreterAssembler::GetContext(this as *mut InterpreterAssembler);
        let bytecode_array = InterpreterAssembler::BytecodeArrayTaggedPointer(this as *mut InterpreterAssembler);
        let feedback_offset = InterpreterAssembler::BytecodeOperandOffset(
            this as *mut InterpreterAssembler,
            kUnaryEmbeddedFeedbackOperandIndex,
        );
        rt::local!(unary_op_asm, UnaryOpAssembler);
        UnaryOpAssembler::ctor(unary_op_asm, CodeAssembler::state(this as *mut CodeAssembler));
        let _unary_op_asm = rt::guard(unary_op_asm);
        let result: TNode<Object> = {
            rt::temp!(t_1, __Cr_function_fn_964f8);
            UnaryOpAssembler::MakeEmbeddedFeedbackUpdater(t_1.p(), unary_op_asm, bytecode_array, feedback_offset);
            UnaryOpAssembler::Generate_DecrementWithFeedback(unary_op_asm, context, value, t_1.live())
        };
        InterpreterAssembler::SetAccumulator(this as *mut InterpreterAssembler, result);
        InterpreterAssembler::Dispatch(this as *mut InterpreterAssembler);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { InterpreterAssembler::dtor(this as *mut InterpreterAssembler); }
}

/// ToBooleanLogicalNot
///
/// Perform logical-not on the accumulator, first casting the
/// accumulator to a boolean value if required.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ToBooleanLogicalNotAssembler {
    pub base: InterpreterAssembler,
}

impl rt::Destroy for ToBooleanLogicalNotAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ToBooleanLogicalNotAssembler) { ToBooleanLogicalNotAssembler::dtor(this) }
}

impl ToBooleanLogicalNotAssembler {
    pub unsafe fn Generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        // ToBooleanLogicalNot
        //
        // Perform logical-not on the accumulator, first casting the
        // accumulator to a boolean value if required.
        rt::local!(assembler, Self);
        Self::ctor(assembler, state, bytecode::kToBooleanLogicalNot, scale);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"ToBooleanLogicalNot".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            1479,
        );
        Self::GenerateImpl(assembler);
    }

    pub unsafe fn GenerateImpl(this: *mut Self) {
        let value = InterpreterAssembler::GetAccumulator(this as *mut InterpreterAssembler);
        rt::local!(result, TypedCodeAssemblerVariable<Boolean>);
        TypedCodeAssemblerVariable::<Boolean>::ctor::<{ PhiMachineRepresentationOf_Boolean }>(
            result,
            this as *mut CodeAssembler,
        );
        let _result = rt::guard(result);
        rt::local!(if_true, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(if_true, this as *mut CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _if_true = rt::guard(if_true);
        rt::local!(if_false, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(if_false, this as *mut CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _if_false = rt::guard(if_false);
        rt::local!(end, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(end, this as *mut CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _end = rt::guard(end);
        CodeStubAssembler::BranchIfToBooleanIsTrue(this as *mut CodeStubAssembler, value, if_true, if_false);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, if_true);
        TypedCodeAssemblerVariable::<Boolean>::op_assign(
            result,
            TNode::<Boolean>::new_T::<ReadOnly<False>>(CodeStubAssembler::FalseConstant(
                this as *mut CodeStubAssembler,
            )),
        );
        CodeAssembler::Goto(this as *mut CodeAssembler, end);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, if_false);
        TypedCodeAssemblerVariable::<Boolean>::op_assign(
            result,
            TNode::<Boolean>::new_T::<ReadOnly<True>>(CodeStubAssembler::TrueConstant(this as *mut CodeStubAssembler)),
        );
        CodeAssembler::Goto(this as *mut CodeAssembler, end);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, end);
        InterpreterAssembler::SetAccumulator(
            this as *mut InterpreterAssembler,
            TNode::<Object>::new_T::<Boolean>(TypedCodeAssemblerVariable::<Boolean>::value(result)),
        );
        InterpreterAssembler::Dispatch(this as *mut InterpreterAssembler);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::ctor(this as *mut InterpreterAssembler, state, bytecode, scale);
        // ToBooleanLogicalNot
        //
        // Perform logical-not on the accumulator, first casting the
        // accumulator to a boolean value if required.
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { InterpreterAssembler::dtor(this as *mut InterpreterAssembler); }
}

/// LogicalNot
///
/// Perform logical-not on the accumulator, which must already be a boolean
/// value.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct LogicalNotAssembler {
    pub base: InterpreterAssembler,
}

impl rt::Destroy for LogicalNotAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut LogicalNotAssembler) { LogicalNotAssembler::dtor(this) }
}

impl LogicalNotAssembler {
    pub unsafe fn Generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        // LogicalNot
        //
        // Perform logical-not on the accumulator, which must already be a boolean
        // value.
        rt::local!(assembler, Self);
        Self::ctor(assembler, state, bytecode::kLogicalNot, scale);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"LogicalNot".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            1503,
        );
        Self::GenerateImpl(assembler);
    }

    pub unsafe fn GenerateImpl(this: *mut Self) {
        let value = InterpreterAssembler::GetAccumulator(this as *mut InterpreterAssembler);
        rt::local!(result, TypedCodeAssemblerVariable<Boolean>);
        TypedCodeAssemblerVariable::<Boolean>::ctor::<{ PhiMachineRepresentationOf_Boolean }>(
            result,
            this as *mut CodeAssembler,
        );
        let _result = rt::guard(result);
        rt::local!(if_true, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(if_true, this as *mut CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _if_true = rt::guard(if_true);
        rt::local!(if_false, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(if_false, this as *mut CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _if_false = rt::guard(if_false);
        rt::local!(end, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(end, this as *mut CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _end = rt::guard(end);
        let true_value =
            TNode::<True>::new_T::<ReadOnly<True>>(CodeStubAssembler::TrueConstant(this as *mut CodeStubAssembler));
        let false_value =
            TNode::<False>::new_T::<ReadOnly<False>>(CodeStubAssembler::FalseConstant(this as *mut CodeStubAssembler));
        CodeAssembler::Branch_TNode_IntegralT(
            this as *mut CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::TaggedEqual(
                this as *mut CodeStubAssembler,
                TNode::<Union_Smi_Object_aab6>::new_T::<Object>(value),
                TNode::<Union_Smi_Object_aab6>::new_T::<True>(true_value),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_13935.p() }),
            )),
            if_true,
            if_false,
            branch_hint::kNone,
        );
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, if_true);
        TypedCodeAssemblerVariable::<Boolean>::op_assign(result, TNode::<Boolean>::new_T::<False>(false_value));
        CodeAssembler::Goto(this as *mut CodeAssembler, end);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, if_false);
        TypedCodeAssemblerVariable::<Boolean>::op_assign(result, TNode::<Boolean>::new_T::<True>(true_value));
        CodeAssembler::Goto(this as *mut CodeAssembler, end);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, end);
        InterpreterAssembler::SetAccumulator(
            this as *mut InterpreterAssembler,
            TNode::<Object>::new_T::<Boolean>(TypedCodeAssemblerVariable::<Boolean>::value(result)),
        );
        InterpreterAssembler::Dispatch(this as *mut InterpreterAssembler);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::ctor(this as *mut InterpreterAssembler, state, bytecode, scale);
        // LogicalNot
        //
        // Perform logical-not on the accumulator, which must already be a boolean
        // value.
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { InterpreterAssembler::dtor(this as *mut InterpreterAssembler); }
}

/// TypeOf
///
/// Load the accumulator with the string representating type of the
/// object in the accumulator.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypeOfAssembler {
    pub base: InterpreterAssembler,
}

impl rt::Destroy for TypeOfAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut TypeOfAssembler) { TypeOfAssembler::dtor(this) }
}

impl TypeOfAssembler {
    pub unsafe fn Generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        // TypeOf
        //
        // Load the accumulator with the string representating type of the
        // object in the accumulator.
        rt::local!(assembler, Self);
        Self::ctor(assembler, state, bytecode::kTypeOf, scale);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"TypeOf".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            1530,
        );
        Self::GenerateImpl(assembler);
    }

    pub unsafe fn GenerateImpl(this: *mut Self) {
        let value = InterpreterAssembler::GetAccumulator(this as *mut InterpreterAssembler);
        let slot_id = InterpreterAssembler::BytecodeOperandFeedbackSlot(this as *mut InterpreterAssembler, 0);
        let maybe_feedback_vector = InterpreterAssembler::LoadFeedbackVector(this as *mut InterpreterAssembler);
        let result = CodeStubAssembler::Typeof(
            this as *mut CodeStubAssembler,
            value,
            __Cr_optional_15d95::<TNode<UintPtrT>>::__Cr_new_T_389_124fd(slot_id),
            __Cr_optional_15d95::<TNode<HeapObject>>::__Cr_new_T_389_224b1::<
                internal_Union_e13b5<FeedbackVector, Undefined>,
            >(maybe_feedback_vector),
        );
        InterpreterAssembler::SetAccumulator(
            this as *mut InterpreterAssembler,
            TNode::<Object>::new_T::<String_>(result),
        );
        InterpreterAssembler::Dispatch(this as *mut InterpreterAssembler);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::ctor(this as *mut InterpreterAssembler, state, bytecode, scale);
        // TypeOf
        //
        // Load the accumulator with the string representating type of the
        // object in the accumulator.
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { InterpreterAssembler::dtor(this as *mut InterpreterAssembler); }
}

/// DeletePropertyStrict
///
/// Delete the property specified in the accumulator from the object
/// referenced by the register operand following strict mode semantics.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeletePropertyStrictAssembler {
    pub base: InterpreterAssembler,
}

impl rt::Destroy for DeletePropertyStrictAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut DeletePropertyStrictAssembler) { DeletePropertyStrictAssembler::dtor(this) }
}

impl DeletePropertyStrictAssembler {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::ctor(this as *mut InterpreterAssembler, state, bytecode, scale);
        // DeletePropertyStrict
        //
        // Delete the property specified in the accumulator from the object
        // referenced by the register operand following strict mode semantics.
    }

    pub unsafe fn Generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        // DeletePropertyStrict
        //
        // Delete the property specified in the accumulator from the object
        // referenced by the register operand following strict mode semantics.
        rt::local!(assembler, Self);
        Self::ctor(assembler, state, bytecode::kDeletePropertyStrict, scale);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"DeletePropertyStrict".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            1544,
        );
        Self::GenerateImpl(assembler);
    }

    pub unsafe fn GenerateImpl(this: *mut Self) {
        let object = InterpreterAssembler::LoadRegisterAtOperandIndex(this as *mut InterpreterAssembler, 0);
        let key = InterpreterAssembler::GetAccumulator(this as *mut InterpreterAssembler);
        let context = InterpreterAssembler::GetContext(this as *mut InterpreterAssembler);
        let result = CodeAssembler::CallBuiltin_Builtin_TNode_Object_T_T_T_1449::<Object, Object, Smi, Object>(
            this as *mut CodeAssembler,
            builtin::DeleteProperty,
            TNode::<Object>::new_T::<Context>(context),
            object,
            key,
            CodeAssembler::SmiConstant_Tagged_Smi(
                this as *mut CodeAssembler,
                Smi::FromEnum_LanguageMode(language_mode::kStrict),
            ),
        );
        InterpreterAssembler::SetAccumulator(this as *mut InterpreterAssembler, result);
        InterpreterAssembler::Dispatch(this as *mut InterpreterAssembler);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { InterpreterAssembler::dtor(this as *mut InterpreterAssembler); }
}

/// DeletePropertySloppy
///
/// Delete the property specified in the accumulator from the object
/// referenced by the register operand following sloppy mode semantics.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeletePropertySloppyAssembler {
    pub base: InterpreterAssembler,
}

impl rt::Destroy for DeletePropertySloppyAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut DeletePropertySloppyAssembler) { DeletePropertySloppyAssembler::dtor(this) }
}

impl DeletePropertySloppyAssembler {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::ctor(this as *mut InterpreterAssembler, state, bytecode, scale);
        // DeletePropertySloppy
        //
        // Delete the property specified in the accumulator from the object
        // referenced by the register operand following sloppy mode semantics.
    }

    pub unsafe fn Generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        // DeletePropertySloppy
        //
        // Delete the property specified in the accumulator from the object
        // referenced by the register operand following sloppy mode semantics.
        rt::local!(assembler, Self);
        Self::ctor(assembler, state, bytecode::kDeletePropertySloppy, scale);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"DeletePropertySloppy".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            1559,
        );
        Self::GenerateImpl(assembler);
    }

    pub unsafe fn GenerateImpl(this: *mut Self) {
        let object = InterpreterAssembler::LoadRegisterAtOperandIndex(this as *mut InterpreterAssembler, 0);
        let key = InterpreterAssembler::GetAccumulator(this as *mut InterpreterAssembler);
        let context = InterpreterAssembler::GetContext(this as *mut InterpreterAssembler);
        let result = CodeAssembler::CallBuiltin_Builtin_TNode_Object_T_T_T_1449::<Object, Object, Smi, Object>(
            this as *mut CodeAssembler,
            builtin::DeleteProperty,
            TNode::<Object>::new_T::<Context>(context),
            object,
            key,
            CodeAssembler::SmiConstant_Tagged_Smi(
                this as *mut CodeAssembler,
                Smi::FromEnum_LanguageMode(language_mode::kSloppy),
            ),
        );
        InterpreterAssembler::SetAccumulator(this as *mut InterpreterAssembler, result);
        InterpreterAssembler::Dispatch(this as *mut InterpreterAssembler);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { InterpreterAssembler::dtor(this as *mut InterpreterAssembler); }
}

/// GetSuperConstructor
///
/// Get the super constructor from the object referenced by the accumulator.
/// The result is stored in register |reg|.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct GetSuperConstructorAssembler {
    pub base: InterpreterAssembler,
}

impl rt::Destroy for GetSuperConstructorAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut GetSuperConstructorAssembler) { GetSuperConstructorAssembler::dtor(this) }
}

impl GetSuperConstructorAssembler {
    pub unsafe fn Generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        // GetSuperConstructor
        //
        // Get the super constructor from the object referenced by the accumulator.
        // The result is stored in register |reg|.
        rt::local!(assembler, Self);
        Self::ctor(assembler, state, bytecode::kGetSuperConstructor, scale);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"GetSuperConstructor".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            1574,
        );
        Self::GenerateImpl(assembler);
    }

    pub unsafe fn GenerateImpl(this: *mut Self) {
        let active_function =
            <CodeAssembler_CheckedNode<Object, true>>::to_TNode_JSFunction(&mut CodeAssembler::Cast_T::<Object>(
                this as *mut CodeAssembler,
                InterpreterAssembler::GetAccumulator(this as *mut InterpreterAssembler),
                rt::EMPTY.as_ptr(),
            ));
        let result = TNode::<Object>::new_T::<HeapObject>(CodeStubAssembler::GetSuperConstructor(
            this as *mut CodeStubAssembler,
            active_function,
        ));
        InterpreterAssembler::StoreRegisterAtOperandIndex(this as *mut InterpreterAssembler, result, 0);
        InterpreterAssembler::Dispatch(this as *mut InterpreterAssembler);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::ctor(this as *mut InterpreterAssembler, state, bytecode, scale);
        // GetSuperConstructor
        //
        // Get the super constructor from the object referenced by the accumulator.
        // The result is stored in register |reg|.
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { InterpreterAssembler::dtor(this as *mut InterpreterAssembler); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterJSCallAssembler {
    pub base: InterpreterAssembler,
}

impl InterpreterJSCallAssembler {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { InterpreterAssembler::dtor(this as *mut InterpreterAssembler); }

    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        state: *mut CodeAssemblerState,
        bytecode: Bytecode,
        operand_scale: OperandScale,
    ) {
        InterpreterAssembler::ctor(this as *mut InterpreterAssembler, state, bytecode, operand_scale);
    }

    /// Generates code to perform a JS call that collects type feedback.
    #[inline]
    pub unsafe fn JSCall(this: *mut Self, receiver_mode: ConvertReceiverMode) {
        let function = <CodeAssembler_CheckedNode<Object, true>>::to_TNode_JSAny(&mut CodeAssembler::Cast_T::<Object>(
            this as *mut CodeAssembler,
            InterpreterAssembler::LoadRegisterAtOperandIndex(this as *mut InterpreterAssembler, 0),
            rt::EMPTY.as_ptr(),
        ));
        let args = InterpreterAssembler::GetRegisterListAtOperandIndex(this as *mut InterpreterAssembler, 1);
        let context = InterpreterAssembler::GetContext(this as *mut InterpreterAssembler);
        // Collect the {function} feedback.
        rt::local!(receiver, __Cr_function_7c2b3<TNode<JSAny>>);
        __Cr_function_7c2b3::<TNode<JSAny>>::__Cr_ctor_Lambda_void_Lambda_647_393d1(
            receiver,
            InterpreterJSCallAssembler_JSCall_Lambda { this_: this, receiver_mode },
        );
        let _receiver = rt::guard(receiver);
        let slot_id = InterpreterAssembler::BytecodeOperandFeedbackSlot(this as *mut InterpreterAssembler, 3);
        let maybe_feedback_vector = InterpreterAssembler::LoadFeedbackVector(this as *mut InterpreterAssembler);
        TorqueGeneratedExportedMacrosAssembler::CollectCallFeedback(
            &raw mut (*this).base.base.base_TorqueGeneratedExportedMacrosAssembler,
            function,
            &mut rt::scoped(__Cr_function_7c2b3::<TNode<JSAny>>::__Cr_new_function_fn_ref_28cb7(receiver)).0,
            context,
            maybe_feedback_vector,
            slot_id,
        );
        // Call the function and dispatch to the next handler.
        InterpreterAssembler::CallJSAndDispatch(
            this as *mut InterpreterAssembler,
            function,
            context,
            &raw const args,
            receiver_mode,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterJSCallAssembler_JSCall_Lambda {
    pub this_: *mut InterpreterJSCallAssembler,
    pub receiver_mode: ConvertReceiverMode,
}

impl InterpreterJSCallAssembler_JSCall_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode<JSAny> {
        if (*this).receiver_mode == convert_receiver_mode::kNullOrUndefined {
            TNode::<JSAny>::new_T::<ReadOnly<Undefined>>(CodeStubAssembler::UndefinedConstant(
                (*this).this_ as *mut CodeStubAssembler,
            ))
        } else {
            <CodeAssembler_CheckedNode<Object, true>>::to_TNode_JSAny(&mut CodeAssembler::Cast_T::<Object>(
                (*this).this_ as *mut CodeAssembler,
                InterpreterAssembler::LoadRegisterAtOperandIndex((*this).this_ as *mut InterpreterAssembler, 1),
                rt::EMPTY.as_ptr(),
            ))
        }
    }
}

impl InterpreterJSCallAssembler {
    /// Generates code to perform a JS call with a known number of arguments that
    /// collects type feedback.
    #[inline]
    pub unsafe fn JSCallN(this: *mut Self, arg_count: i32, receiver_mode: ConvertReceiverMode) {
        // Indices and counts of operands on the bytecode.
        let kFirstArgumentOperandIndex: i32 = 1;
        let kReceiverOperandCount: i32 = if receiver_mode == convert_receiver_mode::kNullOrUndefined { 0 } else { 1 };
        let kReceiverAndArgOperandCount = kReceiverOperandCount.wrapping_add(arg_count);
        let function = <CodeAssembler_CheckedNode<Object, true>>::to_TNode_JSAny(&mut CodeAssembler::Cast_T::<Object>(
            this as *mut CodeAssembler,
            InterpreterAssembler::LoadRegisterAtOperandIndex(this as *mut InterpreterAssembler, 0),
            rt::EMPTY.as_ptr(),
        ));
        let context = InterpreterAssembler::GetContext(this as *mut InterpreterAssembler);
        // Collect the {function} feedback.
        rt::local!(receiver, __Cr_function_7c2b3<TNode<JSAny>>);
        __Cr_function_7c2b3::<TNode<JSAny>>::__Cr_ctor_Lambda_void_Lambda_647_2fa61(
            receiver,
            InterpreterJSCallAssembler_JSCallN_Lambda { this_: this, receiver_mode },
        );
        let _receiver = rt::guard(receiver);
        let kSlotOperandIndex = kFirstArgumentOperandIndex.wrapping_add(kReceiverAndArgOperandCount);
        let slot_id =
            InterpreterAssembler::BytecodeOperandFeedbackSlot(this as *mut InterpreterAssembler, kSlotOperandIndex);
        let maybe_feedback_vector = InterpreterAssembler::LoadFeedbackVector(this as *mut InterpreterAssembler);
        TorqueGeneratedExportedMacrosAssembler::CollectCallFeedback(
            &raw mut (*this).base.base.base_TorqueGeneratedExportedMacrosAssembler,
            function,
            &mut rt::scoped(__Cr_function_7c2b3::<TNode<JSAny>>::__Cr_new_function_fn_ref_28cb7(receiver)).0,
            context,
            maybe_feedback_vector,
            slot_id,
        );
        match kReceiverAndArgOperandCount {
            0 => {
                InterpreterAssembler::CallJSAndDispatch_TNode_Word32T(
                    this as *mut InterpreterAssembler,
                    function,
                    context,
                    TNode::<Word32T>::new_T::<Int32T>(CodeAssembler::Int32Constant(
                        this as *mut CodeAssembler,
                        arg_count,
                    )),
                    receiver_mode,
                );
            }
            1 => {
                InterpreterAssembler::CallJSAndDispatch_TNode_Object(
                    this as *mut InterpreterAssembler,
                    function,
                    context,
                    TNode::<Word32T>::new_T::<Int32T>(CodeAssembler::Int32Constant(
                        this as *mut CodeAssembler,
                        arg_count,
                    )),
                    receiver_mode,
                    InterpreterAssembler::LoadRegisterAtOperandIndex(
                        this as *mut InterpreterAssembler,
                        kFirstArgumentOperandIndex,
                    ),
                );
            }
            2 => {
                InterpreterAssembler::CallJSAndDispatch_TNode_Object_TNode_Object(
                    this as *mut InterpreterAssembler,
                    function,
                    context,
                    TNode::<Word32T>::new_T::<Int32T>(CodeAssembler::Int32Constant(
                        this as *mut CodeAssembler,
                        arg_count,
                    )),
                    receiver_mode,
                    InterpreterAssembler::LoadRegisterAtOperandIndex(
                        this as *mut InterpreterAssembler,
                        kFirstArgumentOperandIndex,
                    ),
                    InterpreterAssembler::LoadRegisterAtOperandIndex(
                        this as *mut InterpreterAssembler,
                        kFirstArgumentOperandIndex.wrapping_add(1),
                    ),
                );
            }
            3 => {
                InterpreterAssembler::CallJSAndDispatch_TNode_Object_ad62(
                    this as *mut InterpreterAssembler,
                    function,
                    context,
                    TNode::<Word32T>::new_T::<Int32T>(CodeAssembler::Int32Constant(
                        this as *mut CodeAssembler,
                        arg_count,
                    )),
                    receiver_mode,
                    InterpreterAssembler::LoadRegisterAtOperandIndex(
                        this as *mut InterpreterAssembler,
                        kFirstArgumentOperandIndex,
                    ),
                    InterpreterAssembler::LoadRegisterAtOperandIndex(
                        this as *mut InterpreterAssembler,
                        kFirstArgumentOperandIndex.wrapping_add(1),
                    ),
                    InterpreterAssembler::LoadRegisterAtOperandIndex(
                        this as *mut InterpreterAssembler,
                        kFirstArgumentOperandIndex.wrapping_add(2),
                    ),
                );
            }
            _ => {
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterJSCallAssembler_JSCallN_Lambda {
    pub this_: *mut InterpreterJSCallAssembler,
    pub receiver_mode: ConvertReceiverMode,
}

impl InterpreterJSCallAssembler_JSCallN_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode<JSAny> {
        if (*this).receiver_mode == convert_receiver_mode::kNullOrUndefined {
            TNode::<JSAny>::new_T::<ReadOnly<Undefined>>(CodeStubAssembler::UndefinedConstant(
                (*this).this_ as *mut CodeStubAssembler,
            ))
        } else {
            <CodeAssembler_CheckedNode<Object, true>>::to_TNode_JSAny(&mut CodeAssembler::Cast_T::<Object>(
                (*this).this_ as *mut CodeAssembler,
                InterpreterAssembler::LoadRegisterAtOperandIndex((*this).this_ as *mut InterpreterAssembler, 1),
                rt::EMPTY.as_ptr(),
            ))
        }
    }
}

/// Call <callable> <receiver> <arg_count> <feedback_slot_id>
///
/// Call a JSfunction or Callable in |callable| with the |receiver| and
/// |arg_count| arguments in subsequent registers. Collect type feedback
/// into |feedback_slot_id|
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallAnyReceiverAssembler {
    pub base: InterpreterJSCallAssembler,
}

impl rt::Destroy for CallAnyReceiverAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut CallAnyReceiverAssembler) { CallAnyReceiverAssembler::dtor(this) }
}

impl CallAnyReceiverAssembler {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterJSCallAssembler::ctor(this as *mut InterpreterJSCallAssembler, state, bytecode, scale);
        // Call <callable> <receiver> <arg_count> <feedback_slot_id>
        //
        // Call a JSfunction or Callable in |callable| with the |receiver| and
        // |arg_count| arguments in subsequent registers. Collect type feedback
        // into |feedback_slot_id|
    }

    pub unsafe fn Generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        // Call <callable> <receiver> <arg_count> <feedback_slot_id>
        //
        // Call a JSfunction or Callable in |callable| with the |receiver| and
        // |arg_count| arguments in subsequent registers. Collect type feedback
        // into |feedback_slot_id|
        rt::local!(assembler, Self);
        Self::ctor(assembler, state, bytecode::kCallAnyReceiver, scale);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"CallAnyReceiver".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            1673,
        );
        Self::GenerateImpl(assembler);
    }

    pub unsafe fn GenerateImpl(this: *mut Self) {
        InterpreterJSCallAssembler::JSCall(this as *mut InterpreterJSCallAssembler, convert_receiver_mode::kAny);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { InterpreterJSCallAssembler::dtor(this as *mut InterpreterJSCallAssembler); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallPropertyAssembler {
    pub base: InterpreterJSCallAssembler,
}

impl rt::Destroy for CallPropertyAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut CallPropertyAssembler) { CallPropertyAssembler::dtor(this) }
}

impl CallPropertyAssembler {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterJSCallAssembler::ctor(this as *mut InterpreterJSCallAssembler, state, bytecode, scale);
    }

    pub unsafe fn Generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        rt::local!(assembler, Self);
        Self::ctor(assembler, state, bytecode::kCallProperty, scale);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"CallProperty".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            1677,
        );
        Self::GenerateImpl(assembler);
    }

    pub unsafe fn GenerateImpl(this: *mut Self) {
        InterpreterJSCallAssembler::JSCall(
            this as *mut InterpreterJSCallAssembler,
            convert_receiver_mode::kNotNullOrUndefined,
        );
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { InterpreterJSCallAssembler::dtor(this as *mut InterpreterJSCallAssembler); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallProperty0Assembler {
    pub base: InterpreterJSCallAssembler,
}

impl rt::Destroy for CallProperty0Assembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut CallProperty0Assembler) { CallProperty0Assembler::dtor(this) }
}

impl CallProperty0Assembler {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterJSCallAssembler::ctor(this as *mut InterpreterJSCallAssembler, state, bytecode, scale);
    }

    pub unsafe fn Generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        rt::local!(assembler, Self);
        Self::ctor(assembler, state, bytecode::kCallProperty0, scale);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"CallProperty0".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            1681,
        );
        Self::GenerateImpl(assembler);
    }

    pub unsafe fn GenerateImpl(this: *mut Self) {
        InterpreterJSCallAssembler::JSCallN(
            this as *mut InterpreterJSCallAssembler,
            0,
            convert_receiver_mode::kNotNullOrUndefined,
        );
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { InterpreterJSCallAssembler::dtor(this as *mut InterpreterJSCallAssembler); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallProperty1Assembler {
    pub base: InterpreterJSCallAssembler,
}

impl rt::Destroy for CallProperty1Assembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut CallProperty1Assembler) { CallProperty1Assembler::dtor(this) }
}

impl CallProperty1Assembler {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterJSCallAssembler::ctor(this as *mut InterpreterJSCallAssembler, state, bytecode, scale);
    }

    pub unsafe fn Generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        rt::local!(assembler, Self);
        Self::ctor(assembler, state, bytecode::kCallProperty1, scale);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"CallProperty1".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            1685,
        );
        Self::GenerateImpl(assembler);
    }

    pub unsafe fn GenerateImpl(this: *mut Self) {
        InterpreterJSCallAssembler::JSCallN(
            this as *mut InterpreterJSCallAssembler,
            1,
            convert_receiver_mode::kNotNullOrUndefined,
        );
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { InterpreterJSCallAssembler::dtor(this as *mut InterpreterJSCallAssembler); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallProperty2Assembler {
    pub base: InterpreterJSCallAssembler,
}

impl rt::Destroy for CallProperty2Assembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut CallProperty2Assembler) { CallProperty2Assembler::dtor(this) }
}

impl CallProperty2Assembler {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterJSCallAssembler::ctor(this as *mut InterpreterJSCallAssembler, state, bytecode, scale);
    }

    pub unsafe fn Generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        rt::local!(assembler, Self);
        Self::ctor(assembler, state, bytecode::kCallProperty2, scale);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"CallProperty2".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            1689,
        );
        Self::GenerateImpl(assembler);
    }

    pub unsafe fn GenerateImpl(this: *mut Self) {
        InterpreterJSCallAssembler::JSCallN(
            this as *mut InterpreterJSCallAssembler,
            2,
            convert_receiver_mode::kNotNullOrUndefined,
        );
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { InterpreterJSCallAssembler::dtor(this as *mut InterpreterJSCallAssembler); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallUndefinedReceiverAssembler {
    pub base: InterpreterJSCallAssembler,
}

impl rt::Destroy for CallUndefinedReceiverAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut CallUndefinedReceiverAssembler) { CallUndefinedReceiverAssembler::dtor(this) }
}

impl CallUndefinedReceiverAssembler {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterJSCallAssembler::ctor(this as *mut InterpreterJSCallAssembler, state, bytecode, scale);
    }

    pub unsafe fn Generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        rt::local!(assembler, Self);
        Self::ctor(assembler, state, bytecode::kCallUndefinedReceiver, scale);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"CallUndefinedReceiver".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            1693,
        );
        Self::GenerateImpl(assembler);
    }

    pub unsafe fn GenerateImpl(this: *mut Self) {
        InterpreterJSCallAssembler::JSCall(
            this as *mut InterpreterJSCallAssembler,
            convert_receiver_mode::kNullOrUndefined,
        );
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { InterpreterJSCallAssembler::dtor(this as *mut InterpreterJSCallAssembler); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallUndefinedReceiver0Assembler {
    pub base: InterpreterJSCallAssembler,
}

impl rt::Destroy for CallUndefinedReceiver0Assembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut CallUndefinedReceiver0Assembler) { CallUndefinedReceiver0Assembler::dtor(this) }
}

impl CallUndefinedReceiver0Assembler {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterJSCallAssembler::ctor(this as *mut InterpreterJSCallAssembler, state, bytecode, scale);
    }

    pub unsafe fn Generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        rt::local!(assembler, Self);
        Self::ctor(assembler, state, bytecode::kCallUndefinedReceiver0, scale);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"CallUndefinedReceiver0".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            1697,
        );
        Self::GenerateImpl(assembler);
    }

    pub unsafe fn GenerateImpl(this: *mut Self) {
        InterpreterJSCallAssembler::JSCallN(
            this as *mut InterpreterJSCallAssembler,
            0,
            convert_receiver_mode::kNullOrUndefined,
        );
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { InterpreterJSCallAssembler::dtor(this as *mut InterpreterJSCallAssembler); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallUndefinedReceiver1Assembler {
    pub base: InterpreterJSCallAssembler,
}

impl rt::Destroy for CallUndefinedReceiver1Assembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut CallUndefinedReceiver1Assembler) { CallUndefinedReceiver1Assembler::dtor(this) }
}

impl CallUndefinedReceiver1Assembler {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterJSCallAssembler::ctor(this as *mut InterpreterJSCallAssembler, state, bytecode, scale);
    }

    pub unsafe fn Generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        rt::local!(assembler, Self);
        Self::ctor(assembler, state, bytecode::kCallUndefinedReceiver1, scale);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"CallUndefinedReceiver1".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            1701,
        );
        Self::GenerateImpl(assembler);
    }

    pub unsafe fn GenerateImpl(this: *mut Self) {
        InterpreterJSCallAssembler::JSCallN(
            this as *mut InterpreterJSCallAssembler,
            1,
            convert_receiver_mode::kNullOrUndefined,
        );
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { InterpreterJSCallAssembler::dtor(this as *mut InterpreterJSCallAssembler); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallUndefinedReceiver2Assembler {
    pub base: InterpreterJSCallAssembler,
}

impl rt::Destroy for CallUndefinedReceiver2Assembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut CallUndefinedReceiver2Assembler) { CallUndefinedReceiver2Assembler::dtor(this) }
}

impl CallUndefinedReceiver2Assembler {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterJSCallAssembler::ctor(this as *mut InterpreterJSCallAssembler, state, bytecode, scale);
    }

    pub unsafe fn Generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        rt::local!(assembler, Self);
        Self::ctor(assembler, state, bytecode::kCallUndefinedReceiver2, scale);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"CallUndefinedReceiver2".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            1705,
        );
        Self::GenerateImpl(assembler);
    }

    pub unsafe fn GenerateImpl(this: *mut Self) {
        InterpreterJSCallAssembler::JSCallN(
            this as *mut InterpreterJSCallAssembler,
            2,
            convert_receiver_mode::kNullOrUndefined,
        );
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { InterpreterJSCallAssembler::dtor(this as *mut InterpreterJSCallAssembler); }
}

/// CallRuntime <function_id> <first_arg> <arg_count>
///
/// Call the runtime function |function_id| with the first argument in
/// register |first_arg| and |arg_count| arguments in subsequent
/// registers.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallRuntimeAssembler {
    pub base: InterpreterAssembler,
}

impl rt::Destroy for CallRuntimeAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut CallRuntimeAssembler) { CallRuntimeAssembler::dtor(this) }
}

impl CallRuntimeAssembler {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::ctor(this as *mut InterpreterAssembler, state, bytecode, scale);
        // CallRuntime <function_id> <first_arg> <arg_count>
        //
        // Call the runtime function |function_id| with the first argument in
        // register |first_arg| and |arg_count| arguments in subsequent
        // registers.
    }

    pub unsafe fn Generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        // CallRuntime <function_id> <first_arg> <arg_count>
        //
        // Call the runtime function |function_id| with the first argument in
        // register |first_arg| and |arg_count| arguments in subsequent
        // registers.
        rt::local!(assembler, Self);
        Self::ctor(assembler, state, bytecode::kCallRuntime, scale);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"CallRuntime".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            1714,
        );
        Self::GenerateImpl(assembler);
    }

    pub unsafe fn GenerateImpl(this: *mut Self) {
        let function_id = InterpreterAssembler::BytecodeOperandRuntimeId(this as *mut InterpreterAssembler, 0);
        let args = InterpreterAssembler::GetRegisterListAtOperandIndex(this as *mut InterpreterAssembler, 1);
        let context = InterpreterAssembler::GetContext(this as *mut InterpreterAssembler);
        let result = InterpreterAssembler::CallRuntimeN::<Object>(
            this as *mut InterpreterAssembler,
            function_id,
            context,
            &raw const args,
            1,
        );
        InterpreterAssembler::SetAccumulator(this as *mut InterpreterAssembler, result);
        InterpreterAssembler::Dispatch(this as *mut InterpreterAssembler);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { InterpreterAssembler::dtor(this as *mut InterpreterAssembler); }
}

/// InvokeIntrinsic <function_id> <first_arg> <arg_count>
///
/// Implements the semantic equivalent of calling the runtime function
/// |function_id| with the first argument in |first_arg| and |arg_count|
/// arguments in subsequent registers.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct InvokeIntrinsicAssembler {
    pub base: InterpreterAssembler,
}

impl rt::Destroy for InvokeIntrinsicAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut InvokeIntrinsicAssembler) { InvokeIntrinsicAssembler::dtor(this) }
}

impl InvokeIntrinsicAssembler {
    pub unsafe fn Generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        // InvokeIntrinsic <function_id> <first_arg> <arg_count>
        //
        // Implements the semantic equivalent of calling the runtime function
        // |function_id| with the first argument in |first_arg| and |arg_count|
        // arguments in subsequent registers.
        rt::local!(assembler, Self);
        Self::ctor(assembler, state, bytecode::kInvokeIntrinsic, scale);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"InvokeIntrinsic".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            1728,
        );
        Self::GenerateImpl(assembler);
    }

    pub unsafe fn GenerateImpl(this: *mut Self) {
        let function_id = InterpreterAssembler::BytecodeOperandIntrinsicId(this as *mut InterpreterAssembler, 0);
        let args = InterpreterAssembler::GetRegisterListAtOperandIndex(this as *mut InterpreterAssembler, 1);
        let context = InterpreterAssembler::GetContext(this as *mut InterpreterAssembler);
        let result = GenerateInvokeIntrinsic(this as *mut InterpreterAssembler, function_id, context, &raw const args);
        InterpreterAssembler::SetAccumulator(this as *mut InterpreterAssembler, result);
        InterpreterAssembler::Dispatch(this as *mut InterpreterAssembler);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::ctor(this as *mut InterpreterAssembler, state, bytecode, scale);
        // InvokeIntrinsic <function_id> <first_arg> <arg_count>
        //
        // Implements the semantic equivalent of calling the runtime function
        // |function_id| with the first argument in |first_arg| and |arg_count|
        // arguments in subsequent registers.
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { InterpreterAssembler::dtor(this as *mut InterpreterAssembler); }
}

/// CallRuntimeForPair <function_id> <first_arg> <arg_count> <first_return>
///
/// Call the runtime function |function_id| which returns a pair, with the
/// first argument in register |first_arg| and |arg_count| arguments in
/// subsequent registers. Returns the result in <first_return> and
/// <first_return + 1>
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallRuntimeForPairAssembler {
    pub base: InterpreterAssembler,
}

impl rt::Destroy for CallRuntimeForPairAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut CallRuntimeForPairAssembler) { CallRuntimeForPairAssembler::dtor(this) }
}

impl CallRuntimeForPairAssembler {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::ctor(this as *mut InterpreterAssembler, state, bytecode, scale);
        // CallRuntimeForPair <function_id> <first_arg> <arg_count> <first_return>
        //
        // Call the runtime function |function_id| which returns a pair, with the
        // first argument in register |first_arg| and |arg_count| arguments in
        // subsequent registers. Returns the result in <first_return> and
        // <first_return + 1>
    }

    pub unsafe fn Generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        // CallRuntimeForPair <function_id> <first_arg> <arg_count> <first_return>
        //
        // Call the runtime function |function_id| which returns a pair, with the
        // first argument in register |first_arg| and |arg_count| arguments in
        // subsequent registers. Returns the result in <first_return> and
        // <first_return + 1>
        rt::local!(assembler, Self);
        Self::ctor(assembler, state, bytecode::kCallRuntimeForPair, scale);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"CallRuntimeForPair".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            1744,
        );
        Self::GenerateImpl(assembler);
    }

    pub unsafe fn GenerateImpl(this: *mut Self) {
        // Call the runtime function.
        let function_id = InterpreterAssembler::BytecodeOperandRuntimeId(this as *mut InterpreterAssembler, 0);
        let args = InterpreterAssembler::GetRegisterListAtOperandIndex(this as *mut InterpreterAssembler, 1);
        let context = InterpreterAssembler::GetContext(this as *mut InterpreterAssembler);
        let result_pair = InterpreterAssembler::CallRuntimeN::<PairT<Object, Object>>(
            this as *mut InterpreterAssembler,
            function_id,
            context,
            &raw const args,
            2,
        );
        // Store the results in <first_return> and <first_return + 1>
        let result0 = CodeAssembler::Projection::<Object, Object, Object, 0>(this as *mut CodeAssembler, result_pair);
        let result1 = CodeAssembler::Projection::<Object, Object, Object, 1>(this as *mut CodeAssembler, result_pair);
        InterpreterAssembler::StoreRegisterPairAtOperandIndex(this as *mut InterpreterAssembler, result0, result1, 3);
        InterpreterAssembler::ClobberAccumulator(this as *mut InterpreterAssembler, result0);
        InterpreterAssembler::Dispatch(this as *mut InterpreterAssembler);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { InterpreterAssembler::dtor(this as *mut InterpreterAssembler); }
}

/// CallJSRuntime <context_index> <receiver> <arg_count>
///
/// Call the JS runtime function that has the |context_index| with the receiver
/// in register |receiver| and |arg_count| arguments in subsequent registers.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallJSRuntimeAssembler {
    pub base: InterpreterAssembler,
}

impl rt::Destroy for CallJSRuntimeAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut CallJSRuntimeAssembler) { CallJSRuntimeAssembler::dtor(this) }
}

impl CallJSRuntimeAssembler {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::ctor(this as *mut InterpreterAssembler, state, bytecode, scale);
        // CallJSRuntime <context_index> <receiver> <arg_count>
        //
        // Call the JS runtime function that has the |context_index| with the receiver
        // in register |receiver| and |arg_count| arguments in subsequent registers.
    }

    pub unsafe fn Generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        // CallJSRuntime <context_index> <receiver> <arg_count>
        //
        // Call the JS runtime function that has the |context_index| with the receiver
        // in register |receiver| and |arg_count| arguments in subsequent registers.
        rt::local!(assembler, Self);
        Self::ctor(assembler, state, bytecode::kCallJSRuntime, scale);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"CallJSRuntime".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            1763,
        );
        Self::GenerateImpl(assembler);
    }

    pub unsafe fn GenerateImpl(this: *mut Self) {
        let context_index = CodeAssembler::Signed(
            this as *mut CodeAssembler,
            TNode::<WordT>::new_T::<UintPtrT>(InterpreterAssembler::BytecodeOperandNativeContextIndex(
                this as *mut InterpreterAssembler,
                0,
            )),
        );
        let args = InterpreterAssembler::GetRegisterListAtOperandIndex(this as *mut InterpreterAssembler, 1);
        // Get the function to call from the native context.
        let context = InterpreterAssembler::GetContext(this as *mut InterpreterAssembler);
        let native_context = CodeStubAssembler::LoadNativeContext(this as *mut CodeStubAssembler, context);
        let function = <CodeAssembler_CheckedNode<Object, true>>::to_TNode_JSAny(&mut CodeAssembler::Cast_T::<Object>(
            this as *mut CodeAssembler,
            TorqueGeneratedExportedMacrosAssembler::LoadContextElementNoCell_TNode_IntPtrT(
                &raw mut (*this).base.base.base_TorqueGeneratedExportedMacrosAssembler,
                TNode::<Context>::new_T::<NativeContext>(native_context),
                context_index,
            ),
            rt::EMPTY.as_ptr(),
        ));
        // Call the function.
        InterpreterAssembler::CallJSAndDispatch(
            this as *mut InterpreterAssembler,
            function,
            context,
            &raw const args,
            convert_receiver_mode::kNullOrUndefined,
        );
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { InterpreterAssembler::dtor(this as *mut InterpreterAssembler); }
}

/// CallWithSpread <callable> <first_arg> <arg_count>
///
/// Call a JSfunction or Callable in |callable| with the receiver in
/// |first_arg| and |arg_count - 1| arguments in subsequent registers. The
/// final argument is always a spread.
///
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallWithSpreadAssembler {
    pub base: InterpreterAssembler,
}

impl rt::Destroy for CallWithSpreadAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut CallWithSpreadAssembler) { CallWithSpreadAssembler::dtor(this) }
}

impl CallWithSpreadAssembler {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::ctor(this as *mut InterpreterAssembler, state, bytecode, scale);
        // CallWithSpread <callable> <first_arg> <arg_count>
        //
        // Call a JSfunction or Callable in |callable| with the receiver in
        // |first_arg| and |arg_count - 1| arguments in subsequent registers. The
        // final argument is always a spread.
        //
    }

    pub unsafe fn Generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        // CallWithSpread <callable> <first_arg> <arg_count>
        //
        // Call a JSfunction or Callable in |callable| with the receiver in
        // |first_arg| and |arg_count - 1| arguments in subsequent registers. The
        // final argument is always a spread.
        //
        rt::local!(assembler, Self);
        Self::ctor(assembler, state, bytecode::kCallWithSpread, scale);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"CallWithSpread".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            1784,
        );
        Self::GenerateImpl(assembler);
    }

    pub unsafe fn GenerateImpl(this: *mut Self) {
        let callable = <CodeAssembler_CheckedNode<Object, true>>::to_TNode_JSAny(&mut CodeAssembler::Cast_T::<Object>(
            this as *mut CodeAssembler,
            InterpreterAssembler::LoadRegisterAtOperandIndex(this as *mut InterpreterAssembler, 0),
            rt::EMPTY.as_ptr(),
        ));
        let args = InterpreterAssembler::GetRegisterListAtOperandIndex(this as *mut InterpreterAssembler, 1);
        let slot_id = InterpreterAssembler::BytecodeOperandFeedbackSlot(this as *mut InterpreterAssembler, 3);
        let context = InterpreterAssembler::GetContext(this as *mut InterpreterAssembler);
        // Call into Runtime function CallWithSpread which does everything.
        InterpreterAssembler::CallJSWithSpreadAndDispatch(
            this as *mut InterpreterAssembler,
            callable,
            context,
            &raw const args,
            slot_id,
        );
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { InterpreterAssembler::dtor(this as *mut InterpreterAssembler); }
}

/// ConstructWithSpread <constructor> <first_arg> <arg_count>
///
/// Call the constructor in |constructor| with the first argument in register
/// |first_arg| and |arg_count| arguments in subsequent registers. The final
/// argument is always a spread. The new.target is in the accumulator.
///
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConstructWithSpreadAssembler {
    pub base: InterpreterAssembler,
}

impl rt::Destroy for ConstructWithSpreadAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ConstructWithSpreadAssembler) { ConstructWithSpreadAssembler::dtor(this) }
}

impl ConstructWithSpreadAssembler {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::ctor(this as *mut InterpreterAssembler, state, bytecode, scale);
        // ConstructWithSpread <constructor> <first_arg> <arg_count>
        //
        // Call the constructor in |constructor| with the first argument in register
        // |first_arg| and |arg_count| arguments in subsequent registers. The final
        // argument is always a spread. The new.target is in the accumulator.
        //
    }

    pub unsafe fn Generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        // ConstructWithSpread <constructor> <first_arg> <arg_count>
        //
        // Call the constructor in |constructor| with the first argument in register
        // |first_arg| and |arg_count| arguments in subsequent registers. The final
        // argument is always a spread. The new.target is in the accumulator.
        //
        rt::local!(assembler, Self);
        Self::ctor(assembler, state, bytecode::kConstructWithSpread, scale);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"ConstructWithSpread".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            1800,
        );
        Self::GenerateImpl(assembler);
    }

    pub unsafe fn GenerateImpl(this: *mut Self) {
        let new_target =
            <CodeAssembler_CheckedNode<Object, true>>::to_TNode_JSAny(&mut CodeAssembler::Cast_T::<Object>(
                this as *mut CodeAssembler,
                InterpreterAssembler::GetAccumulator(this as *mut InterpreterAssembler),
                rt::EMPTY.as_ptr(),
            ));
        let constructor =
            <CodeAssembler_CheckedNode<Object, true>>::to_TNode_JSAny(&mut CodeAssembler::Cast_T::<Object>(
                this as *mut CodeAssembler,
                InterpreterAssembler::LoadRegisterAtOperandIndex(this as *mut InterpreterAssembler, 0),
                rt::EMPTY.as_ptr(),
            ));
        let args = InterpreterAssembler::GetRegisterListAtOperandIndex(this as *mut InterpreterAssembler, 1);
        let slot_id = InterpreterAssembler::BytecodeOperandFeedbackSlot(this as *mut InterpreterAssembler, 3);
        let context = InterpreterAssembler::GetContext(this as *mut InterpreterAssembler);
        let result = InterpreterAssembler::ConstructWithSpread(
            this as *mut InterpreterAssembler,
            constructor,
            context,
            new_target,
            &raw const args,
            slot_id,
        );
        InterpreterAssembler::SetAccumulator(this as *mut InterpreterAssembler, result);
        InterpreterAssembler::Dispatch(this as *mut InterpreterAssembler);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { InterpreterAssembler::dtor(this as *mut InterpreterAssembler); }
}

/// ConstructForwardAllArgs <constructor>
///
/// Call the constructor in |constructor|, forwarding all arguments in the
/// current frame. The new.target is in the accumulator.
///
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConstructForwardAllArgsAssembler {
    pub base: InterpreterAssembler,
}

impl rt::Destroy for ConstructForwardAllArgsAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ConstructForwardAllArgsAssembler) { ConstructForwardAllArgsAssembler::dtor(this) }
}

impl ConstructForwardAllArgsAssembler {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::ctor(this as *mut InterpreterAssembler, state, bytecode, scale);
        // ConstructForwardAllArgs <constructor>
        //
        // Call the constructor in |constructor|, forwarding all arguments in the
        // current frame. The new.target is in the accumulator.
        //
    }

    pub unsafe fn Generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        // ConstructForwardAllArgs <constructor>
        //
        // Call the constructor in |constructor|, forwarding all arguments in the
        // current frame. The new.target is in the accumulator.
        //
        rt::local!(assembler, Self);
        Self::ctor(assembler, state, bytecode::kConstructForwardAllArgs, scale);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"ConstructForwardAllArgs".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            1817,
        );
        Self::GenerateImpl(assembler);
    }

    pub unsafe fn GenerateImpl(this: *mut Self) {
        let new_target =
            <CodeAssembler_CheckedNode<Object, true>>::to_TNode_JSAny(&mut CodeAssembler::Cast_T::<Object>(
                this as *mut CodeAssembler,
                InterpreterAssembler::GetAccumulator(this as *mut InterpreterAssembler),
                rt::EMPTY.as_ptr(),
            ));
        let constructor =
            <CodeAssembler_CheckedNode<Object, true>>::to_TNode_JSAny(&mut CodeAssembler::Cast_T::<Object>(
                this as *mut CodeAssembler,
                InterpreterAssembler::LoadRegisterAtOperandIndex(this as *mut InterpreterAssembler, 0),
                rt::EMPTY.as_ptr(),
            ));
        let slot_id =
            InterpreterAssembler::BytecodeOperandFeedbackSlotTaggedIndex(this as *mut InterpreterAssembler, 1);
        let context = InterpreterAssembler::GetContext(this as *mut InterpreterAssembler);
        let result = InterpreterAssembler::ConstructForwardAllArgs(
            this as *mut InterpreterAssembler,
            constructor,
            context,
            new_target,
            slot_id,
        );
        InterpreterAssembler::SetAccumulator(this as *mut InterpreterAssembler, result);
        InterpreterAssembler::Dispatch(this as *mut InterpreterAssembler);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { InterpreterAssembler::dtor(this as *mut InterpreterAssembler); }
}

/// Construct <constructor> <first_arg> <arg_count>
///
/// Call operator construct with |constructor| and the first argument in
/// register |first_arg| and |arg_count| arguments in subsequent
/// registers. The new.target is in the accumulator.
///
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConstructAssembler {
    pub base: InterpreterAssembler,
}

impl rt::Destroy for ConstructAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ConstructAssembler) { ConstructAssembler::dtor(this) }
}

impl ConstructAssembler {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::ctor(this as *mut InterpreterAssembler, state, bytecode, scale);
        // Construct <constructor> <first_arg> <arg_count>
        //
        // Call operator construct with |constructor| and the first argument in
        // register |first_arg| and |arg_count| arguments in subsequent
        // registers. The new.target is in the accumulator.
        //
    }

    pub unsafe fn Generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        // Construct <constructor> <first_arg> <arg_count>
        //
        // Call operator construct with |constructor| and the first argument in
        // register |first_arg| and |arg_count| arguments in subsequent
        // registers. The new.target is in the accumulator.
        //
        rt::local!(assembler, Self);
        Self::ctor(assembler, state, bytecode::kConstruct, scale);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"Construct".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            1834,
        );
        Self::GenerateImpl(assembler);
    }

    pub unsafe fn GenerateImpl(this: *mut Self) {
        let new_target =
            <CodeAssembler_CheckedNode<Object, true>>::to_TNode_JSAny(&mut CodeAssembler::Cast_T::<Object>(
                this as *mut CodeAssembler,
                InterpreterAssembler::GetAccumulator(this as *mut InterpreterAssembler),
                rt::EMPTY.as_ptr(),
            ));
        let constructor =
            <CodeAssembler_CheckedNode<Object, true>>::to_TNode_JSAny(&mut CodeAssembler::Cast_T::<Object>(
                this as *mut CodeAssembler,
                InterpreterAssembler::LoadRegisterAtOperandIndex(this as *mut InterpreterAssembler, 0),
                rt::EMPTY.as_ptr(),
            ));
        let args = InterpreterAssembler::GetRegisterListAtOperandIndex(this as *mut InterpreterAssembler, 1);
        let slot_id = InterpreterAssembler::BytecodeOperandFeedbackSlot(this as *mut InterpreterAssembler, 3);
        let maybe_feedback_vector = InterpreterAssembler::LoadFeedbackVector(this as *mut InterpreterAssembler);
        let context = InterpreterAssembler::GetContext(this as *mut InterpreterAssembler);
        let result = InterpreterAssembler::Construct(
            this as *mut InterpreterAssembler,
            constructor,
            context,
            new_target,
            &raw const args,
            slot_id,
            maybe_feedback_vector,
        );
        InterpreterAssembler::SetAccumulator(this as *mut InterpreterAssembler, result);
        InterpreterAssembler::Dispatch(this as *mut InterpreterAssembler);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { InterpreterAssembler::dtor(this as *mut InterpreterAssembler); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterCompareOpAssembler {
    pub base: InterpreterAssembler,
}

impl InterpreterCompareOpAssembler {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { InterpreterAssembler::dtor(this as *mut InterpreterAssembler); }

    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        state: *mut CodeAssemblerState,
        bytecode: Bytecode,
        operand_scale: OperandScale,
    ) {
        InterpreterAssembler::ctor(this as *mut InterpreterAssembler, state, bytecode, operand_scale);
    }

    #[inline]
    pub unsafe fn CompareOpWithEmbeddedFeedback(this: *mut Self, compare_op: Operation) {
        let lhs = InterpreterAssembler::LoadRegisterAtOperandIndex(this as *mut InterpreterAssembler, 0);
        let rhs = InterpreterAssembler::GetAccumulator(this as *mut InterpreterAssembler);
        let context = InterpreterAssembler::GetContext(this as *mut InterpreterAssembler);
        rt::local!(var_type_feedback, TypedCodeAssemblerVariable<Smi>);
        TypedCodeAssemblerVariable::<Smi>::ctor::<{ PhiMachineRepresentationOf_Smi }>(
            var_type_feedback,
            this as *mut CodeAssembler,
        );
        let _var_type_feedback = rt::guard(var_type_feedback);
        rt::local!(var_exception, TypedCodeAssemblerVariable<Object>);
        TypedCodeAssemblerVariable::<Object>::ctor::<{ PhiMachineRepresentationOf_Object }>(
            var_exception,
            this as *mut CodeAssembler,
        );
        let _var_exception = rt::guard(var_exception);
        rt::local!(if_exception, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(if_exception, this as *mut CodeAssembler, CodeAssemblerLabel::kDeferred);
        let _if_exception = rt::guard(if_exception);
        let result: TNode<Boolean> = {
            rt::local!(handler, ScopedExceptionHandler);
            ScopedExceptionHandler::ctor_CodeAssemblerLabel_ptr(
                handler,
                this as *mut CodeAssembler,
                if_exception,
                var_exception,
            );
            let _handler = rt::guard(handler);
            match compare_op {
                operation::kStrictEqual => {
                    CodeStubAssembler::StrictEqual(this as *mut CodeStubAssembler, lhs, rhs, var_type_feedback)
                }
                operation::kEqual => {
                    CodeStubAssembler::Equal(this as *mut CodeStubAssembler, lhs, rhs, context, var_type_feedback)
                }
                operation::kLessThan
                | operation::kGreaterThan
                | operation::kLessThanOrEqual
                | operation::kGreaterThanOrEqual => CodeStubAssembler::RelationalComparison(
                    this as *mut CodeStubAssembler,
                    compare_op,
                    lhs,
                    rhs,
                    context,
                    var_type_feedback,
                ),
                _ => rt::fatal!(V8_Fatal, c"unreachable code"),
            }
        };
        InterpreterAssembler::UpdateEmbeddedFeedback_CompareOperationFeedback(
            this as *mut InterpreterAssembler,
            TypedCodeAssemblerVariable::<Smi>::value(var_type_feedback),
            kEmbeddedFeedbackOperandIndex,
        );
        InterpreterAssembler::SetAccumulator(
            this as *mut InterpreterAssembler,
            TNode::<Object>::new_T::<Boolean>(result),
        );
        InterpreterAssembler::Dispatch(this as *mut InterpreterAssembler);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, if_exception);
        InterpreterAssembler::UpdateEmbeddedFeedback_CompareOperationFeedback(
            this as *mut InterpreterAssembler,
            TypedCodeAssemblerVariable::<Smi>::value(var_type_feedback),
            kEmbeddedFeedbackOperandIndex,
        );
        CodeAssembler::CallRuntime_FunctionId_TNode_Object_TNode_Object_1410::<Object>(
            this as *mut CodeAssembler,
            Runtime::kReThrow,
            TNode::<Object>::new_T::<Context>(context),
            TypedCodeAssemblerVariable::<Object>::value(var_exception),
        );
        CodeAssembler::Unreachable(this as *mut CodeAssembler);
    }
}

/// TestEqual <src> <feedback_index>
///
/// Test if the value in the <src> register equals the accumulator.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestEqualAssembler {
    pub base: InterpreterCompareOpAssembler,
}

impl rt::Destroy for TestEqualAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut TestEqualAssembler) { TestEqualAssembler::dtor(this) }
}

impl TestEqualAssembler {
    pub unsafe fn Generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        // TestEqual <src> <feedback_index>
        //
        // Test if the value in the <src> register equals the accumulator.
        rt::local!(assembler, Self);
        Self::ctor(assembler, state, bytecode::kTestEqual, scale);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"TestEqual".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            1903,
        );
        Self::GenerateImpl(assembler);
    }

    pub unsafe fn GenerateImpl(this: *mut Self) {
        InterpreterCompareOpAssembler::CompareOpWithEmbeddedFeedback(
            this as *mut InterpreterCompareOpAssembler,
            operation::kEqual,
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterCompareOpAssembler::ctor(this as *mut InterpreterCompareOpAssembler, state, bytecode, scale);
        // TestEqual <src> <feedback_index>
        //
        // Test if the value in the <src> register equals the accumulator.
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        InterpreterCompareOpAssembler::dtor(this as *mut InterpreterCompareOpAssembler);
    }
}

/// TestEqualStrict <src> <feedback_index>
///
/// Test if the value in the <src> register is strictly equal to the accumulator.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestEqualStrictAssembler {
    pub base: InterpreterCompareOpAssembler,
}

impl rt::Destroy for TestEqualStrictAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut TestEqualStrictAssembler) { TestEqualStrictAssembler::dtor(this) }
}

impl TestEqualStrictAssembler {
    pub unsafe fn Generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        // TestEqualStrict <src> <feedback_index>
        //
        // Test if the value in the <src> register is strictly equal to the accumulator.
        rt::local!(assembler, Self);
        Self::ctor(assembler, state, bytecode::kTestEqualStrict, scale);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"TestEqualStrict".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            1910,
        );
        Self::GenerateImpl(assembler);
    }

    pub unsafe fn GenerateImpl(this: *mut Self) {
        InterpreterCompareOpAssembler::CompareOpWithEmbeddedFeedback(
            this as *mut InterpreterCompareOpAssembler,
            operation::kStrictEqual,
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterCompareOpAssembler::ctor(this as *mut InterpreterCompareOpAssembler, state, bytecode, scale);
        // TestEqualStrict <src> <feedback_index>
        //
        // Test if the value in the <src> register is strictly equal to the accumulator.
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        InterpreterCompareOpAssembler::dtor(this as *mut InterpreterCompareOpAssembler);
    }
}

/// TestLessThan <src> <feedback_index>
///
/// Test if the value in the <src> register is less than the accumulator.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestLessThanAssembler {
    pub base: InterpreterCompareOpAssembler,
}

impl rt::Destroy for TestLessThanAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut TestLessThanAssembler) { TestLessThanAssembler::dtor(this) }
}

impl TestLessThanAssembler {
    pub unsafe fn Generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        // TestLessThan <src> <feedback_index>
        //
        // Test if the value in the <src> register is less than the accumulator.
        rt::local!(assembler, Self);
        Self::ctor(assembler, state, bytecode::kTestLessThan, scale);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"TestLessThan".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            1917,
        );
        Self::GenerateImpl(assembler);
    }

    pub unsafe fn GenerateImpl(this: *mut Self) {
        InterpreterCompareOpAssembler::CompareOpWithEmbeddedFeedback(
            this as *mut InterpreterCompareOpAssembler,
            operation::kLessThan,
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterCompareOpAssembler::ctor(this as *mut InterpreterCompareOpAssembler, state, bytecode, scale);
        // TestLessThan <src> <feedback_index>
        //
        // Test if the value in the <src> register is less than the accumulator.
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        InterpreterCompareOpAssembler::dtor(this as *mut InterpreterCompareOpAssembler);
    }
}

/// TestGreaterThan <src> <feedback_index>
///
/// Test if the value in the <src> register is greater than the accumulator.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestGreaterThanAssembler {
    pub base: InterpreterCompareOpAssembler,
}

impl rt::Destroy for TestGreaterThanAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut TestGreaterThanAssembler) { TestGreaterThanAssembler::dtor(this) }
}

impl TestGreaterThanAssembler {
    pub unsafe fn Generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        // TestGreaterThan <src> <feedback_index>
        //
        // Test if the value in the <src> register is greater than the accumulator.
        rt::local!(assembler, Self);
        Self::ctor(assembler, state, bytecode::kTestGreaterThan, scale);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"TestGreaterThan".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            1924,
        );
        Self::GenerateImpl(assembler);
    }

    pub unsafe fn GenerateImpl(this: *mut Self) {
        InterpreterCompareOpAssembler::CompareOpWithEmbeddedFeedback(
            this as *mut InterpreterCompareOpAssembler,
            operation::kGreaterThan,
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterCompareOpAssembler::ctor(this as *mut InterpreterCompareOpAssembler, state, bytecode, scale);
        // TestGreaterThan <src> <feedback_index>
        //
        // Test if the value in the <src> register is greater than the accumulator.
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        InterpreterCompareOpAssembler::dtor(this as *mut InterpreterCompareOpAssembler);
    }
}

/// TestLessThanOrEqual <src> <feedback_index>
///
/// Test if the value in the <src> register is less than or equal to the
/// accumulator.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestLessThanOrEqualAssembler {
    pub base: InterpreterCompareOpAssembler,
}

impl rt::Destroy for TestLessThanOrEqualAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut TestLessThanOrEqualAssembler) { TestLessThanOrEqualAssembler::dtor(this) }
}

impl TestLessThanOrEqualAssembler {
    pub unsafe fn Generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        // TestLessThanOrEqual <src> <feedback_index>
        //
        // Test if the value in the <src> register is less than or equal to the
        // accumulator.
        rt::local!(assembler, Self);
        Self::ctor(assembler, state, bytecode::kTestLessThanOrEqual, scale);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"TestLessThanOrEqual".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            1932,
        );
        Self::GenerateImpl(assembler);
    }

    pub unsafe fn GenerateImpl(this: *mut Self) {
        InterpreterCompareOpAssembler::CompareOpWithEmbeddedFeedback(
            this as *mut InterpreterCompareOpAssembler,
            operation::kLessThanOrEqual,
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterCompareOpAssembler::ctor(this as *mut InterpreterCompareOpAssembler, state, bytecode, scale);
        // TestLessThanOrEqual <src> <feedback_index>
        //
        // Test if the value in the <src> register is less than or equal to the
        // accumulator.
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        InterpreterCompareOpAssembler::dtor(this as *mut InterpreterCompareOpAssembler);
    }
}

/// TestGreaterThanOrEqual <src> <feedback_index>
///
/// Test if the value in the <src> register is greater than or equal to the
/// accumulator.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestGreaterThanOrEqualAssembler {
    pub base: InterpreterCompareOpAssembler,
}

impl rt::Destroy for TestGreaterThanOrEqualAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut TestGreaterThanOrEqualAssembler) { TestGreaterThanOrEqualAssembler::dtor(this) }
}

impl TestGreaterThanOrEqualAssembler {
    pub unsafe fn Generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        // TestGreaterThanOrEqual <src> <feedback_index>
        //
        // Test if the value in the <src> register is greater than or equal to the
        // accumulator.
        rt::local!(assembler, Self);
        Self::ctor(assembler, state, bytecode::kTestGreaterThanOrEqual, scale);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"TestGreaterThanOrEqual".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            1940,
        );
        Self::GenerateImpl(assembler);
    }

    pub unsafe fn GenerateImpl(this: *mut Self) {
        InterpreterCompareOpAssembler::CompareOpWithEmbeddedFeedback(
            this as *mut InterpreterCompareOpAssembler,
            operation::kGreaterThanOrEqual,
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterCompareOpAssembler::ctor(this as *mut InterpreterCompareOpAssembler, state, bytecode, scale);
        // TestGreaterThanOrEqual <src> <feedback_index>
        //
        // Test if the value in the <src> register is greater than or equal to the
        // accumulator.
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        InterpreterCompareOpAssembler::dtor(this as *mut InterpreterCompareOpAssembler);
    }
}

/// TestReferenceEqual <src>
///
/// Test if the value in the <src> register is equal to the accumulator
/// by means of simple comparison. For SMIs and simple reference comparisons.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestReferenceEqualAssembler {
    pub base: InterpreterAssembler,
}

impl rt::Destroy for TestReferenceEqualAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut TestReferenceEqualAssembler) { TestReferenceEqualAssembler::dtor(this) }
}

impl TestReferenceEqualAssembler {
    pub unsafe fn Generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        // TestReferenceEqual <src>
        //
        // Test if the value in the <src> register is equal to the accumulator
        // by means of simple comparison. For SMIs and simple reference comparisons.
        rt::local!(assembler, Self);
        Self::ctor(assembler, state, bytecode::kTestReferenceEqual, scale);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"TestReferenceEqual".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            1948,
        );
        Self::GenerateImpl(assembler);
    }

    pub unsafe fn GenerateImpl(this: *mut Self) {
        let lhs = InterpreterAssembler::LoadRegisterAtOperandIndex(this as *mut InterpreterAssembler, 0);
        let rhs = InterpreterAssembler::GetAccumulator(this as *mut InterpreterAssembler);
        let result = CodeStubAssembler::SelectBooleanConstant(
            this as *mut CodeStubAssembler,
            CodeStubAssembler::TaggedEqual(
                this as *mut CodeStubAssembler,
                TNode::<Union_Smi_Object_aab6>::new_T::<Object>(lhs),
                TNode::<Union_Smi_Object_aab6>::new_T::<Object>(rhs),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_caf0e.p() }),
            ),
        );
        InterpreterAssembler::SetAccumulator(
            this as *mut InterpreterAssembler,
            TNode::<Object>::new_T::<Boolean>(result),
        );
        InterpreterAssembler::Dispatch(this as *mut InterpreterAssembler);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::ctor(this as *mut InterpreterAssembler, state, bytecode, scale);
        // TestReferenceEqual <src>
        //
        // Test if the value in the <src> register is equal to the accumulator
        // by means of simple comparison. For SMIs and simple reference comparisons.
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { InterpreterAssembler::dtor(this as *mut InterpreterAssembler); }
}

/// TestIn <src> <feedback_slot>
///
/// Test if the object referenced by the register operand is a property of the
/// object referenced by the accumulator.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestInAssembler {
    pub base: InterpreterAssembler,
}

impl rt::Destroy for TestInAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut TestInAssembler) { TestInAssembler::dtor(this) }
}

impl TestInAssembler {
    pub unsafe fn Generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        // TestIn <src> <feedback_slot>
        //
        // Test if the object referenced by the register operand is a property of the
        // object referenced by the accumulator.
        rt::local!(assembler, Self);
        Self::ctor(assembler, state, bytecode::kTestIn, scale);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"TestIn".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            1960,
        );
        Self::GenerateImpl(assembler);
    }

    pub unsafe fn GenerateImpl(this: *mut Self) {
        let name = InterpreterAssembler::LoadRegisterAtOperandIndex(this as *mut InterpreterAssembler, 0);
        let object = InterpreterAssembler::GetAccumulator(this as *mut InterpreterAssembler);
        let slot = InterpreterAssembler::BytecodeOperandFeedbackSlotTaggedIndex(this as *mut InterpreterAssembler, 1);
        let feedback_vector = TNode::<HeapObject>::new_T::<internal_Union_e13b5<FeedbackVector, Undefined>>(
            InterpreterAssembler::LoadFeedbackVector(this as *mut InterpreterAssembler),
        );
        let context = InterpreterAssembler::GetContext(this as *mut InterpreterAssembler);
        rt::local!(var_result, TypedCodeAssemblerVariable<Object>);
        TypedCodeAssemblerVariable::<Object>::ctor::<{ PhiMachineRepresentationOf_Object }>(
            var_result,
            this as *mut CodeAssembler,
        );
        let _var_result = rt::guard(var_result);
        TypedCodeAssemblerVariable::<Object>::op_assign(
            var_result,
            CodeAssembler::CallBuiltin_Builtin_TNode_Object_T_T_T_T_1449::<
                Object,
                Object,
                TaggedIndex,
                HeapObject,
                Object,
            >(
                this as *mut CodeAssembler,
                builtin::KeyedHasIC,
                TNode::<Object>::new_T::<Context>(context),
                object,
                name,
                slot,
                feedback_vector,
            ),
        );
        InterpreterAssembler::SetAccumulator(
            this as *mut InterpreterAssembler,
            TypedCodeAssemblerVariable::<Object>::value(var_result),
        );
        InterpreterAssembler::Dispatch(this as *mut InterpreterAssembler);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::ctor(this as *mut InterpreterAssembler, state, bytecode, scale);
        // TestIn <src> <feedback_slot>
        //
        // Test if the object referenced by the register operand is a property of the
        // object referenced by the accumulator.
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { InterpreterAssembler::dtor(this as *mut InterpreterAssembler); }
}

/// TestInstanceOf <src> <feedback_slot>
///
/// Test if the object referenced by the <src> register is an an instance of type
/// referenced by the accumulator.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestInstanceOfAssembler {
    pub base: InterpreterAssembler,
}

impl rt::Destroy for TestInstanceOfAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut TestInstanceOfAssembler) { TestInstanceOfAssembler::dtor(this) }
}

impl TestInstanceOfAssembler {
    pub unsafe fn Generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        // TestInstanceOf <src> <feedback_slot>
        //
        // Test if the object referenced by the <src> register is an an instance of type
        // referenced by the accumulator.
        rt::local!(assembler, Self);
        Self::ctor(assembler, state, bytecode::kTestInstanceOf, scale);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"TestInstanceOf".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            1978,
        );
        Self::GenerateImpl(assembler);
    }

    pub unsafe fn GenerateImpl(this: *mut Self) {
        let object = InterpreterAssembler::LoadRegisterAtOperandIndex(this as *mut InterpreterAssembler, 0);
        let callable = <CodeAssembler_CheckedNode<Object, true>>::to_TNode_JSAny(&mut CodeAssembler::Cast_T::<Object>(
            this as *mut CodeAssembler,
            InterpreterAssembler::GetAccumulator(this as *mut InterpreterAssembler),
            rt::EMPTY.as_ptr(),
        ));
        let context = InterpreterAssembler::GetContext(this as *mut InterpreterAssembler);
        let maybe_feedback_vector = InterpreterAssembler::LoadFeedbackVector(this as *mut InterpreterAssembler);
        let slot_id = InterpreterAssembler::BytecodeOperandFeedbackSlot(this as *mut InterpreterAssembler, 1);
        TorqueGeneratedExportedMacrosAssembler::CollectInstanceOfFeedback(
            &raw mut (*this).base.base.base_TorqueGeneratedExportedMacrosAssembler,
            callable,
            context,
            maybe_feedback_vector,
            slot_id,
        );
        InterpreterAssembler::SetAccumulator(
            this as *mut InterpreterAssembler,
            TNode::<Object>::new_T::<Boolean>(CodeStubAssembler::InstanceOf(
                this as *mut CodeStubAssembler,
                object,
                callable,
                context,
            )),
        );
        InterpreterAssembler::Dispatch(this as *mut InterpreterAssembler);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::ctor(this as *mut InterpreterAssembler, state, bytecode, scale);
        // TestInstanceOf <src> <feedback_slot>
        //
        // Test if the object referenced by the <src> register is an an instance of type
        // referenced by the accumulator.
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { InterpreterAssembler::dtor(this as *mut InterpreterAssembler); }
}

/// TestUndetectable
///
/// Test if the value in the accumulator is undetectable (null, undefined or
/// document.all).
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestUndetectableAssembler {
    pub base: InterpreterAssembler,
}

impl rt::Destroy for TestUndetectableAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut TestUndetectableAssembler) { TestUndetectableAssembler::dtor(this) }
}

impl TestUndetectableAssembler {
    pub unsafe fn Generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        // TestUndetectable
        //
        // Test if the value in the accumulator is undetectable (null, undefined or
        // document.all).
        rt::local!(assembler, Self);
        Self::ctor(assembler, state, bytecode::kTestUndetectable, scale);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"TestUndetectable".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            1998,
        );
        Self::GenerateImpl(assembler);
    }

    pub unsafe fn GenerateImpl(this: *mut Self) {
        rt::local!(return_false, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(return_false, this as *mut CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _return_false = rt::guard(return_false);
        rt::local!(end, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(end, this as *mut CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _end = rt::guard(end);
        let object = InterpreterAssembler::GetAccumulator(this as *mut InterpreterAssembler);
        // If the object is an Smi then return false.
        InterpreterAssembler::SetAccumulator(
            this as *mut InterpreterAssembler,
            TNode::<Object>::new_T::<ReadOnly<False>>(CodeStubAssembler::FalseConstant(this as *mut CodeStubAssembler)),
        );
        CodeAssembler::GotoIf(
            this as *mut CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::TaggedIsSmi(
                this as *mut CodeStubAssembler,
                TNode::<MaybeObject>::new_T::<Object>(object),
            )),
            end,
            goto_hint::kNone,
        );
        // If it is a HeapObject, load the map and check for undetectable bit.
        let result = CodeStubAssembler::SelectBooleanConstant(
            this as *mut CodeStubAssembler,
            CodeStubAssembler::IsUndetectableMap(
                this as *mut CodeStubAssembler,
                CodeStubAssembler::LoadMap(
                    this as *mut CodeStubAssembler,
                    <CodeAssembler_CheckedNode<Object, true>>::to_TNode_HeapObject(
                        &mut CodeAssembler::Cast_T::<Object>(this as *mut CodeAssembler, object, rt::EMPTY.as_ptr()),
                    ),
                ),
            ),
        );
        InterpreterAssembler::SetAccumulator(
            this as *mut InterpreterAssembler,
            TNode::<Object>::new_T::<Boolean>(result),
        );
        CodeAssembler::Goto(this as *mut CodeAssembler, end);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, end);
        InterpreterAssembler::Dispatch(this as *mut InterpreterAssembler);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::ctor(this as *mut InterpreterAssembler, state, bytecode, scale);
        // TestUndetectable
        //
        // Test if the value in the accumulator is undetectable (null, undefined or
        // document.all).
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { InterpreterAssembler::dtor(this as *mut InterpreterAssembler); }
}

/// TestNull
///
/// Test if the value in accumulator is strictly equal to null.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestNullAssembler {
    pub base: InterpreterAssembler,
}

impl rt::Destroy for TestNullAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut TestNullAssembler) { TestNullAssembler::dtor(this) }
}

impl TestNullAssembler {
    pub unsafe fn Generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        // TestNull
        //
        // Test if the value in accumulator is strictly equal to null.
        rt::local!(assembler, Self);
        Self::ctor(assembler, state, bytecode::kTestNull, scale);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"TestNull".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            2019,
        );
        Self::GenerateImpl(assembler);
    }

    pub unsafe fn GenerateImpl(this: *mut Self) {
        let object = InterpreterAssembler::GetAccumulator(this as *mut InterpreterAssembler);
        let result = CodeStubAssembler::SelectBooleanConstant(
            this as *mut CodeStubAssembler,
            CodeStubAssembler::TaggedEqual(
                this as *mut CodeStubAssembler,
                TNode::<Union_Smi_Object_aab6>::new_T::<Object>(object),
                TNode::<Union_Smi_Object_aab6>::new_T::<ReadOnly<Null>>(CodeStubAssembler::NullConstant(
                    this as *mut CodeStubAssembler,
                )),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_82f15.p() }),
            ),
        );
        InterpreterAssembler::SetAccumulator(
            this as *mut InterpreterAssembler,
            TNode::<Object>::new_T::<Boolean>(result),
        );
        InterpreterAssembler::Dispatch(this as *mut InterpreterAssembler);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::ctor(this as *mut InterpreterAssembler, state, bytecode, scale);
        // TestNull
        //
        // Test if the value in accumulator is strictly equal to null.
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { InterpreterAssembler::dtor(this as *mut InterpreterAssembler); }
}

/// TestUndefined
///
/// Test if the value in the accumulator is strictly equal to undefined.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestUndefinedAssembler {
    pub base: InterpreterAssembler,
}

impl rt::Destroy for TestUndefinedAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut TestUndefinedAssembler) { TestUndefinedAssembler::dtor(this) }
}

impl TestUndefinedAssembler {
    pub unsafe fn Generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        // TestUndefined
        //
        // Test if the value in the accumulator is strictly equal to undefined.
        rt::local!(assembler, Self);
        Self::ctor(assembler, state, bytecode::kTestUndefined, scale);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"TestUndefined".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            2030,
        );
        Self::GenerateImpl(assembler);
    }

    pub unsafe fn GenerateImpl(this: *mut Self) {
        let object = InterpreterAssembler::GetAccumulator(this as *mut InterpreterAssembler);
        let result = CodeStubAssembler::SelectBooleanConstant(
            this as *mut CodeStubAssembler,
            CodeStubAssembler::TaggedEqual(
                this as *mut CodeStubAssembler,
                TNode::<Union_Smi_Object_aab6>::new_T::<Object>(object),
                TNode::<Union_Smi_Object_aab6>::new_T::<ReadOnly<Undefined>>(CodeStubAssembler::UndefinedConstant(
                    this as *mut CodeStubAssembler,
                )),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_35ce4.p() }),
            ),
        );
        InterpreterAssembler::SetAccumulator(
            this as *mut InterpreterAssembler,
            TNode::<Object>::new_T::<Boolean>(result),
        );
        InterpreterAssembler::Dispatch(this as *mut InterpreterAssembler);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::ctor(this as *mut InterpreterAssembler, state, bytecode, scale);
        // TestUndefined
        //
        // Test if the value in the accumulator is strictly equal to undefined.
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { InterpreterAssembler::dtor(this as *mut InterpreterAssembler); }
}

/// TestTypeOf <literal_flag>
///
/// Tests if the object in the <accumulator> is typeof the literal represented
/// by |literal_flag|.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestTypeOfAssembler {
    pub base: InterpreterAssembler,
}

impl rt::Destroy for TestTypeOfAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut TestTypeOfAssembler) { TestTypeOfAssembler::dtor(this) }
}

impl TestTypeOfAssembler {
    pub unsafe fn Generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        // TestTypeOf <literal_flag>
        //
        // Tests if the object in the <accumulator> is typeof the literal represented
        // by |literal_flag|.
        rt::local!(assembler, Self);
        Self::ctor(assembler, state, bytecode::kTestTypeOf, scale);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"TestTypeOf".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            2042,
        );
        Self::GenerateImpl(assembler);
    }

    pub unsafe fn GenerateImpl(this: *mut Self) {
        let object = InterpreterAssembler::GetAccumulator(this as *mut InterpreterAssembler);
        let literal_flag = InterpreterAssembler::BytecodeOperandFlag8(this as *mut InterpreterAssembler, 0);
        rt::local!(if_number, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(if_number, this as *mut CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _if_number = rt::guard(if_number);
        rt::local!(if_string, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(if_string, this as *mut CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _if_string = rt::guard(if_string);
        rt::local!(if_symbol, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(if_symbol, this as *mut CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _if_symbol = rt::guard(if_symbol);
        rt::local!(if_boolean, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(if_boolean, this as *mut CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _if_boolean = rt::guard(if_boolean);
        rt::local!(if_bigint, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(if_bigint, this as *mut CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _if_bigint = rt::guard(if_bigint);
        rt::local!(if_undefined, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(if_undefined, this as *mut CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _if_undefined = rt::guard(if_undefined);
        rt::local!(if_function, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(if_function, this as *mut CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _if_function = rt::guard(if_function);
        rt::local!(if_object, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(if_object, this as *mut CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _if_object = rt::guard(if_object);
        rt::local!(if_other, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(if_other, this as *mut CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _if_other = rt::guard(if_other);
        let mut labels: [*mut CodeAssemblerLabel; 9] =
            [if_number, if_string, if_symbol, if_boolean, if_bigint, if_undefined, if_function, if_object, if_other];
        let mut cases: [i32; 9] = [
            test_type_of_flags_literal_flag::kNumber as i32,
            test_type_of_flags_literal_flag::kString as i32,
            test_type_of_flags_literal_flag::kSymbol as i32,
            test_type_of_flags_literal_flag::kBoolean as i32,
            test_type_of_flags_literal_flag::kBigInt as i32,
            test_type_of_flags_literal_flag::kUndefined as i32,
            test_type_of_flags_literal_flag::kFunction as i32,
            test_type_of_flags_literal_flag::kObject as i32,
            test_type_of_flags_literal_flag::kOther as i32,
        ];
        rt::local!(if_true, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(if_true, this as *mut CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _if_true = rt::guard(if_true);
        rt::local!(if_false, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(if_false, this as *mut CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _if_false = rt::guard(if_false);
        rt::local!(end, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(end, this as *mut CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _end = rt::guard(end);
        // We just use the final label as the default and properly CSA_DCHECK
        // that the {literal_flag} is valid here; this significantly improves
        // the generated code (compared to having a default label that aborts).
        let num_cases = rt::len(&raw const cases) as u32;
        CodeAssembler::Switch(
            this as *mut CodeAssembler,
            literal_flag.to_Node_ptr(),
            labels[8],
            &raw mut cases as *const i32,
            &raw mut labels as *mut *mut CodeAssemblerLabel,
            num_cases.wrapping_sub(1) as usize,
        );
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, if_number);
        CodeAssembler::Comment(
            this as *mut CodeAssembler,
            CodeAssembler_MessageWithSourceLocation::new(
                c"IfNumber".as_ptr(),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_a1d0b.p() }),
            ),
        );
        CodeStubAssembler::GotoIfNumber(this as *mut CodeStubAssembler, object, if_true);
        CodeAssembler::Goto(this as *mut CodeAssembler, if_false);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, if_string);
        CodeAssembler::Comment(
            this as *mut CodeAssembler,
            CodeAssembler_MessageWithSourceLocation::new(
                c"IfString".as_ptr(),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_9587a.p() }),
            ),
        );
        CodeAssembler::GotoIf(
            this as *mut CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::TaggedIsSmi(
                this as *mut CodeStubAssembler,
                TNode::<MaybeObject>::new_T::<Object>(object),
            )),
            if_false,
            goto_hint::kNone,
        );
        CodeAssembler::Branch_TNode_IntegralT(
            this as *mut CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::IsString(
                this as *mut CodeStubAssembler,
                <CodeAssembler_CheckedNode<Object, true>>::to_TNode_HeapObject(&mut CodeAssembler::Cast_T::<Object>(
                    this as *mut CodeAssembler,
                    object,
                    rt::EMPTY.as_ptr(),
                )),
            )),
            if_true,
            if_false,
            branch_hint::kNone,
        );
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, if_symbol);
        CodeAssembler::Comment(
            this as *mut CodeAssembler,
            CodeAssembler_MessageWithSourceLocation::new(
                c"IfSymbol".as_ptr(),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_a45f2.p() }),
            ),
        );
        CodeAssembler::GotoIf(
            this as *mut CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::TaggedIsSmi(
                this as *mut CodeStubAssembler,
                TNode::<MaybeObject>::new_T::<Object>(object),
            )),
            if_false,
            goto_hint::kNone,
        );
        CodeAssembler::Branch_TNode_IntegralT(
            this as *mut CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(TorqueGeneratedExportedMacrosAssembler::IsSymbol(
                &raw mut (*this).base.base.base_TorqueGeneratedExportedMacrosAssembler,
                <CodeAssembler_CheckedNode<Object, true>>::to_TNode_HeapObject(&mut CodeAssembler::Cast_T::<Object>(
                    this as *mut CodeAssembler,
                    object,
                    rt::EMPTY.as_ptr(),
                )),
            )),
            if_true,
            if_false,
            branch_hint::kNone,
        );
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, if_boolean);
        CodeAssembler::Comment(
            this as *mut CodeAssembler,
            CodeAssembler_MessageWithSourceLocation::new(
                c"IfBoolean".as_ptr(),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_476a9.p() }),
            ),
        );
        CodeAssembler::GotoIf(
            this as *mut CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::TaggedEqual(
                this as *mut CodeStubAssembler,
                TNode::<Union_Smi_Object_aab6>::new_T::<Object>(object),
                TNode::<Union_Smi_Object_aab6>::new_T::<ReadOnly<True>>(CodeStubAssembler::TrueConstant(
                    this as *mut CodeStubAssembler,
                )),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_17f86.p() }),
            )),
            if_true,
            goto_hint::kNone,
        );
        CodeAssembler::Branch_TNode_IntegralT(
            this as *mut CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::TaggedEqual(
                this as *mut CodeStubAssembler,
                TNode::<Union_Smi_Object_aab6>::new_T::<Object>(object),
                TNode::<Union_Smi_Object_aab6>::new_T::<ReadOnly<False>>(CodeStubAssembler::FalseConstant(
                    this as *mut CodeStubAssembler,
                )),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_10368.p() }),
            )),
            if_true,
            if_false,
            branch_hint::kNone,
        );
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, if_bigint);
        CodeAssembler::Comment(
            this as *mut CodeAssembler,
            CodeAssembler_MessageWithSourceLocation::new(
                c"IfBigInt".as_ptr(),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_013e7.p() }),
            ),
        );
        CodeAssembler::GotoIf(
            this as *mut CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::TaggedIsSmi(
                this as *mut CodeStubAssembler,
                TNode::<MaybeObject>::new_T::<Object>(object),
            )),
            if_false,
            goto_hint::kNone,
        );
        CodeAssembler::Branch_TNode_IntegralT(
            this as *mut CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::IsBigInt(
                this as *mut CodeStubAssembler,
                <CodeAssembler_CheckedNode<Object, true>>::to_TNode_HeapObject(&mut CodeAssembler::Cast_T::<Object>(
                    this as *mut CodeAssembler,
                    object,
                    rt::EMPTY.as_ptr(),
                )),
            )),
            if_true,
            if_false,
            branch_hint::kNone,
        );
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, if_undefined);
        CodeAssembler::Comment(
            this as *mut CodeAssembler,
            CodeAssembler_MessageWithSourceLocation::new(
                c"IfUndefined".as_ptr(),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_6e17e.p() }),
            ),
        );
        CodeAssembler::GotoIf(
            this as *mut CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::TaggedIsSmi(
                this as *mut CodeStubAssembler,
                TNode::<MaybeObject>::new_T::<Object>(object),
            )),
            if_false,
            goto_hint::kNone,
        );
        // Check it is not null and the map has the undetectable bit set.
        CodeAssembler::GotoIf(
            this as *mut CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::IsNull(
                this as *mut CodeStubAssembler,
                object,
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_5bc6b.p() }),
            )),
            if_false,
            goto_hint::kNone,
        );
        CodeAssembler::Branch_TNode_IntegralT(
            this as *mut CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::IsUndetectableMap(
                this as *mut CodeStubAssembler,
                CodeStubAssembler::LoadMap(
                    this as *mut CodeStubAssembler,
                    <CodeAssembler_CheckedNode<Object, true>>::to_TNode_HeapObject(
                        &mut CodeAssembler::Cast_T::<Object>(this as *mut CodeAssembler, object, rt::EMPTY.as_ptr()),
                    ),
                ),
            )),
            if_true,
            if_false,
            branch_hint::kNone,
        );
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, if_function);
        CodeAssembler::Comment(
            this as *mut CodeAssembler,
            CodeAssembler_MessageWithSourceLocation::new(
                c"IfFunction".as_ptr(),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_9f928.p() }),
            ),
        );
        CodeAssembler::GotoIf(
            this as *mut CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::TaggedIsSmi(
                this as *mut CodeStubAssembler,
                TNode::<MaybeObject>::new_T::<Object>(object),
            )),
            if_false,
            goto_hint::kNone,
        );
        // Check if callable bit is set and not undetectable.
        let map_bitfield =
            CodeStubAssembler::LoadMapBitField(
                this as *mut CodeStubAssembler,
                CodeStubAssembler::LoadMap(
                    this as *mut CodeStubAssembler,
                    <CodeAssembler_CheckedNode<Object, true>>::to_TNode_HeapObject(
                        &mut CodeAssembler::Cast_T::<Object>(this as *mut CodeAssembler, object, rt::EMPTY.as_ptr()),
                    ),
                ),
            );
        let callable_undetectable = CodeAssembler::Word32And_TNode_Int32T(
            this as *mut CodeAssembler,
            map_bitfield,
            CodeAssembler::Int32Constant(
                this as *mut CodeAssembler,
                BitField_bool_1_1_u8::base_kMask_66d35 as i32 | BitField_bool_0_1_u8::base_kMask_b9260 as i32,
            ),
        );
        CodeAssembler::Branch_TNode_IntegralT(
            this as *mut CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeAssembler::Word32Equal_TNode_Word32T(
                this as *mut CodeAssembler,
                TNode::<Word32T>::new_T::<Int32T>(callable_undetectable),
                TNode::<Word32T>::new_T::<Int32T>(CodeAssembler::Int32Constant(
                    this as *mut CodeAssembler,
                    BitField_bool_0_1_u8::base_kMask_b9260 as i32,
                )),
            )),
            if_true,
            if_false,
            branch_hint::kNone,
        );
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, if_object);
        CodeAssembler::Comment(
            this as *mut CodeAssembler,
            CodeAssembler_MessageWithSourceLocation::new(
                c"IfObject".as_ptr(),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_65913.p() }),
            ),
        );
        CodeAssembler::GotoIf(
            this as *mut CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::TaggedIsSmi(
                this as *mut CodeStubAssembler,
                TNode::<MaybeObject>::new_T::<Object>(object),
            )),
            if_false,
            goto_hint::kNone,
        );
        // If the object is null then return true.
        CodeAssembler::GotoIf(
            this as *mut CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::IsNull(
                this as *mut CodeStubAssembler,
                object,
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_cd5a9.p() }),
            )),
            if_true,
            goto_hint::kNone,
        );
        // Check if the object is a receiver type and is not undefined or callable.
        let map = CodeStubAssembler::LoadMap(
            this as *mut CodeStubAssembler,
            <CodeAssembler_CheckedNode<Object, true>>::to_TNode_HeapObject(&mut CodeAssembler::Cast_T::<Object>(
                this as *mut CodeAssembler,
                object,
                rt::EMPTY.as_ptr(),
            )),
        );
        CodeAssembler::GotoIfNot(
            this as *mut CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::IsJSReceiverMap(this as *mut CodeStubAssembler, map)),
            if_false,
            goto_hint::kNone,
        );
        let map_bitfield = CodeStubAssembler::LoadMapBitField(this as *mut CodeStubAssembler, map);
        let callable_undetectable = CodeAssembler::Word32And_TNode_Int32T(
            this as *mut CodeAssembler,
            map_bitfield,
            CodeAssembler::Int32Constant(
                this as *mut CodeAssembler,
                BitField_bool_1_1_u8::base_kMask_66d35 as i32 | BitField_bool_0_1_u8::base_kMask_b9260 as i32,
            ),
        );
        CodeAssembler::Branch_TNode_IntegralT(
            this as *mut CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeAssembler::Word32Equal_TNode_Word32T(
                this as *mut CodeAssembler,
                TNode::<Word32T>::new_T::<Int32T>(callable_undetectable),
                TNode::<Word32T>::new_T::<Int32T>(CodeAssembler::Int32Constant(this as *mut CodeAssembler, 0)),
            )),
            if_true,
            if_false,
            branch_hint::kNone,
        );
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, if_other);
        // Typeof doesn't return any other string value.
        CodeAssembler::Goto(this as *mut CodeAssembler, if_false);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, if_false);
        InterpreterAssembler::SetAccumulator(
            this as *mut InterpreterAssembler,
            TNode::<Object>::new_T::<ReadOnly<False>>(CodeStubAssembler::FalseConstant(this as *mut CodeStubAssembler)),
        );
        CodeAssembler::Goto(this as *mut CodeAssembler, end);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, if_true);
        InterpreterAssembler::SetAccumulator(
            this as *mut InterpreterAssembler,
            TNode::<Object>::new_T::<ReadOnly<True>>(CodeStubAssembler::TrueConstant(this as *mut CodeStubAssembler)),
        );
        CodeAssembler::Goto(this as *mut CodeAssembler, end);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, end);
        InterpreterAssembler::Dispatch(this as *mut InterpreterAssembler);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::ctor(this as *mut InterpreterAssembler, state, bytecode, scale);
        // TestTypeOf <literal_flag>
        //
        // Tests if the object in the <accumulator> is typeof the literal represented
        // by |literal_flag|.
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { InterpreterAssembler::dtor(this as *mut InterpreterAssembler); }
}

/// Jump <imm>
///
/// Jump by the number of bytes represented by the immediate operand |imm|.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct JumpAssembler {
    pub base: InterpreterAssembler,
}

impl rt::Destroy for JumpAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut JumpAssembler) { JumpAssembler::dtor(this) }
}

impl JumpAssembler {
    pub unsafe fn Generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        // Jump <imm>
        //
        // Jump by the number of bytes represented by the immediate operand |imm|.
        rt::local!(assembler, Self);
        Self::ctor(assembler, state, bytecode::kJump, scale);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"Jump".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            2160,
        );
        Self::GenerateImpl(assembler);
    }

    pub unsafe fn GenerateImpl(this: *mut Self) {
        let relative_jump = CodeAssembler::Signed(
            this as *mut CodeAssembler,
            TNode::<WordT>::new_T::<UintPtrT>(InterpreterAssembler::BytecodeOperandUImmWord(
                this as *mut InterpreterAssembler,
                0,
            )),
        );
        InterpreterAssembler::Jump(this as *mut InterpreterAssembler, relative_jump);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::ctor(this as *mut InterpreterAssembler, state, bytecode, scale);
        // Jump <imm>
        //
        // Jump by the number of bytes represented by the immediate operand |imm|.
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { InterpreterAssembler::dtor(this as *mut InterpreterAssembler); }
}

/// JumpConstant <idx>
///
/// Jump by the number of bytes in the Smi in the |idx| entry in the constant
/// pool.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct JumpConstantAssembler {
    pub base: InterpreterAssembler,
}

impl rt::Destroy for JumpConstantAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut JumpConstantAssembler) { JumpConstantAssembler::dtor(this) }
}

impl JumpConstantAssembler {
    pub unsafe fn Generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        // JumpConstant <idx>
        //
        // Jump by the number of bytes in the Smi in the |idx| entry in the constant
        // pool.
        rt::local!(assembler, Self);
        Self::ctor(assembler, state, bytecode::kJumpConstant, scale);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"JumpConstant".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            2169,
        );
        Self::GenerateImpl(assembler);
    }

    pub unsafe fn GenerateImpl(this: *mut Self) {
        let relative_jump =
            InterpreterAssembler::LoadAndUntagConstantPoolEntryAtOperandIndex(this as *mut InterpreterAssembler, 0);
        InterpreterAssembler::Jump(this as *mut InterpreterAssembler, relative_jump);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::ctor(this as *mut InterpreterAssembler, state, bytecode, scale);
        // JumpConstant <idx>
        //
        // Jump by the number of bytes in the Smi in the |idx| entry in the constant
        // pool.
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { InterpreterAssembler::dtor(this as *mut InterpreterAssembler); }
}

/// JumpIfTrue <imm>
///
/// Jump by the number of bytes represented by an immediate operand if the
/// accumulator contains true. This only works for boolean inputs, and
/// will misbehave if passed arbitrary input values.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct JumpIfTrueAssembler {
    pub base: InterpreterAssembler,
}

impl rt::Destroy for JumpIfTrueAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut JumpIfTrueAssembler) { JumpIfTrueAssembler::dtor(this) }
}

impl JumpIfTrueAssembler {
    pub unsafe fn Generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        // JumpIfTrue <imm>
        //
        // Jump by the number of bytes represented by an immediate operand if the
        // accumulator contains true. This only works for boolean inputs, and
        // will misbehave if passed arbitrary input values.
        rt::local!(assembler, Self);
        Self::ctor(assembler, state, bytecode::kJumpIfTrue, scale);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"JumpIfTrue".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            2179,
        );
        Self::GenerateImpl(assembler);
    }

    pub unsafe fn GenerateImpl(this: *mut Self) {
        let accumulator = InterpreterAssembler::GetAccumulator(this as *mut InterpreterAssembler);
        InterpreterAssembler::JumpIfTaggedEqual(
            this as *mut InterpreterAssembler,
            accumulator,
            TNode::<Object>::new_T::<ReadOnly<True>>(CodeStubAssembler::TrueConstant(this as *mut CodeStubAssembler)),
            0,
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::ctor(this as *mut InterpreterAssembler, state, bytecode, scale);
        // JumpIfTrue <imm>
        //
        // Jump by the number of bytes represented by an immediate operand if the
        // accumulator contains true. This only works for boolean inputs, and
        // will misbehave if passed arbitrary input values.
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { InterpreterAssembler::dtor(this as *mut InterpreterAssembler); }
}

/// JumpIfTrueConstant <idx>
///
/// Jump by the number of bytes in the Smi in the |idx| entry in the constant
/// pool if the accumulator contains true. This only works for boolean inputs,
/// and will misbehave if passed arbitrary input values.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct JumpIfTrueConstantAssembler {
    pub base: InterpreterAssembler,
}

impl rt::Destroy for JumpIfTrueConstantAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut JumpIfTrueConstantAssembler) { JumpIfTrueConstantAssembler::dtor(this) }
}

impl JumpIfTrueConstantAssembler {
    pub unsafe fn Generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        // JumpIfTrueConstant <idx>
        //
        // Jump by the number of bytes in the Smi in the |idx| entry in the constant
        // pool if the accumulator contains true. This only works for boolean inputs,
        // and will misbehave if passed arbitrary input values.
        rt::local!(assembler, Self);
        Self::ctor(assembler, state, bytecode::kJumpIfTrueConstant, scale);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"JumpIfTrueConstant".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            2190,
        );
        Self::GenerateImpl(assembler);
    }

    pub unsafe fn GenerateImpl(this: *mut Self) {
        let accumulator = InterpreterAssembler::GetAccumulator(this as *mut InterpreterAssembler);
        InterpreterAssembler::JumpIfTaggedEqualConstant(
            this as *mut InterpreterAssembler,
            accumulator,
            TNode::<Object>::new_T::<ReadOnly<True>>(CodeStubAssembler::TrueConstant(this as *mut CodeStubAssembler)),
            0,
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::ctor(this as *mut InterpreterAssembler, state, bytecode, scale);
        // JumpIfTrueConstant <idx>
        //
        // Jump by the number of bytes in the Smi in the |idx| entry in the constant
        // pool if the accumulator contains true. This only works for boolean inputs,
        // and will misbehave if passed arbitrary input values.
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { InterpreterAssembler::dtor(this as *mut InterpreterAssembler); }
}

/// JumpIfFalse <imm>
///
/// Jump by the number of bytes represented by an immediate operand if the
/// accumulator contains false. This only works for boolean inputs, and
/// will misbehave if passed arbitrary input values.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct JumpIfFalseAssembler {
    pub base: InterpreterAssembler,
}

impl rt::Destroy for JumpIfFalseAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut JumpIfFalseAssembler) { JumpIfFalseAssembler::dtor(this) }
}

impl JumpIfFalseAssembler {
    pub unsafe fn Generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        // JumpIfFalse <imm>
        //
        // Jump by the number of bytes represented by an immediate operand if the
        // accumulator contains false. This only works for boolean inputs, and
        // will misbehave if passed arbitrary input values.
        rt::local!(assembler, Self);
        Self::ctor(assembler, state, bytecode::kJumpIfFalse, scale);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"JumpIfFalse".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            2201,
        );
        Self::GenerateImpl(assembler);
    }

    pub unsafe fn GenerateImpl(this: *mut Self) {
        let accumulator = InterpreterAssembler::GetAccumulator(this as *mut InterpreterAssembler);
        InterpreterAssembler::JumpIfTaggedEqual(
            this as *mut InterpreterAssembler,
            accumulator,
            TNode::<Object>::new_T::<ReadOnly<False>>(CodeStubAssembler::FalseConstant(this as *mut CodeStubAssembler)),
            0,
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::ctor(this as *mut InterpreterAssembler, state, bytecode, scale);
        // JumpIfFalse <imm>
        //
        // Jump by the number of bytes represented by an immediate operand if the
        // accumulator contains false. This only works for boolean inputs, and
        // will misbehave if passed arbitrary input values.
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { InterpreterAssembler::dtor(this as *mut InterpreterAssembler); }
}

/// JumpIfFalseConstant <idx>
///
/// Jump by the number of bytes in the Smi in the |idx| entry in the constant
/// pool if the accumulator contains false. This only works for boolean inputs,
/// and will misbehave if passed arbitrary input values.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct JumpIfFalseConstantAssembler {
    pub base: InterpreterAssembler,
}

impl rt::Destroy for JumpIfFalseConstantAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut JumpIfFalseConstantAssembler) { JumpIfFalseConstantAssembler::dtor(this) }
}

impl JumpIfFalseConstantAssembler {
    pub unsafe fn Generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        // JumpIfFalseConstant <idx>
        //
        // Jump by the number of bytes in the Smi in the |idx| entry in the constant
        // pool if the accumulator contains false. This only works for boolean inputs,
        // and will misbehave if passed arbitrary input values.
        rt::local!(assembler, Self);
        Self::ctor(assembler, state, bytecode::kJumpIfFalseConstant, scale);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"JumpIfFalseConstant".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            2212,
        );
        Self::GenerateImpl(assembler);
    }

    pub unsafe fn GenerateImpl(this: *mut Self) {
        let accumulator = InterpreterAssembler::GetAccumulator(this as *mut InterpreterAssembler);
        InterpreterAssembler::JumpIfTaggedEqualConstant(
            this as *mut InterpreterAssembler,
            accumulator,
            TNode::<Object>::new_T::<ReadOnly<False>>(CodeStubAssembler::FalseConstant(this as *mut CodeStubAssembler)),
            0,
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::ctor(this as *mut InterpreterAssembler, state, bytecode, scale);
        // JumpIfFalseConstant <idx>
        //
        // Jump by the number of bytes in the Smi in the |idx| entry in the constant
        // pool if the accumulator contains false. This only works for boolean inputs,
        // and will misbehave if passed arbitrary input values.
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { InterpreterAssembler::dtor(this as *mut InterpreterAssembler); }
}

/// JumpIfToBooleanTrue <imm>
///
/// Jump by the number of bytes represented by an immediate operand if the object
/// referenced by the accumulator is true when the object is cast to boolean.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct JumpIfToBooleanTrueAssembler {
    pub base: InterpreterAssembler,
}

impl rt::Destroy for JumpIfToBooleanTrueAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut JumpIfToBooleanTrueAssembler) { JumpIfToBooleanTrueAssembler::dtor(this) }
}

impl JumpIfToBooleanTrueAssembler {
    pub unsafe fn Generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        // JumpIfToBooleanTrue <imm>
        //
        // Jump by the number of bytes represented by an immediate operand if the object
        // referenced by the accumulator is true when the object is cast to boolean.
        rt::local!(assembler, Self);
        Self::ctor(assembler, state, bytecode::kJumpIfToBooleanTrue, scale);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"JumpIfToBooleanTrue".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            2222,
        );
        Self::GenerateImpl(assembler);
    }

    pub unsafe fn GenerateImpl(this: *mut Self) {
        let value = InterpreterAssembler::GetAccumulator(this as *mut InterpreterAssembler);
        rt::local!(if_true, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(if_true, this as *mut CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _if_true = rt::guard(if_true);
        rt::local!(if_false, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(if_false, this as *mut CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _if_false = rt::guard(if_false);
        CodeStubAssembler::BranchIfToBooleanIsTrue(this as *mut CodeStubAssembler, value, if_true, if_false);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, if_true);
        let relative_jump = CodeAssembler::Signed(
            this as *mut CodeAssembler,
            TNode::<WordT>::new_T::<UintPtrT>(InterpreterAssembler::BytecodeOperandUImmWord(
                this as *mut InterpreterAssembler,
                0,
            )),
        );
        InterpreterAssembler::Jump(this as *mut InterpreterAssembler, relative_jump);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, if_false);
        InterpreterAssembler::Dispatch(this as *mut InterpreterAssembler);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::ctor(this as *mut InterpreterAssembler, state, bytecode, scale);
        // JumpIfToBooleanTrue <imm>
        //
        // Jump by the number of bytes represented by an immediate operand if the object
        // referenced by the accumulator is true when the object is cast to boolean.
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { InterpreterAssembler::dtor(this as *mut InterpreterAssembler); }
}

/// JumpIfToBooleanTrueConstant <idx>
///
/// Jump by the number of bytes in the Smi in the |idx| entry in the constant
/// pool if the object referenced by the accumulator is true when the object is
/// cast to boolean.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct JumpIfToBooleanTrueConstantAssembler {
    pub base: InterpreterAssembler,
}

impl rt::Destroy for JumpIfToBooleanTrueConstantAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut JumpIfToBooleanTrueConstantAssembler) {
        JumpIfToBooleanTrueConstantAssembler::dtor(this)
    }
}

impl JumpIfToBooleanTrueConstantAssembler {
    pub unsafe fn Generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        // JumpIfToBooleanTrueConstant <idx>
        //
        // Jump by the number of bytes in the Smi in the |idx| entry in the constant
        // pool if the object referenced by the accumulator is true when the object is
        // cast to boolean.
        rt::local!(assembler, Self);
        Self::ctor(assembler, state, bytecode::kJumpIfToBooleanTrueConstant, scale);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"JumpIfToBooleanTrueConstant".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            2238,
        );
        Self::GenerateImpl(assembler);
    }

    pub unsafe fn GenerateImpl(this: *mut Self) {
        let value = InterpreterAssembler::GetAccumulator(this as *mut InterpreterAssembler);
        rt::local!(if_true, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(if_true, this as *mut CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _if_true = rt::guard(if_true);
        rt::local!(if_false, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(if_false, this as *mut CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _if_false = rt::guard(if_false);
        CodeStubAssembler::BranchIfToBooleanIsTrue(this as *mut CodeStubAssembler, value, if_true, if_false);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, if_true);
        let relative_jump =
            InterpreterAssembler::LoadAndUntagConstantPoolEntryAtOperandIndex(this as *mut InterpreterAssembler, 0);
        InterpreterAssembler::Jump(this as *mut InterpreterAssembler, relative_jump);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, if_false);
        InterpreterAssembler::Dispatch(this as *mut InterpreterAssembler);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::ctor(this as *mut InterpreterAssembler, state, bytecode, scale);
        // JumpIfToBooleanTrueConstant <idx>
        //
        // Jump by the number of bytes in the Smi in the |idx| entry in the constant
        // pool if the object referenced by the accumulator is true when the object is
        // cast to boolean.
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { InterpreterAssembler::dtor(this as *mut InterpreterAssembler); }
}

/// JumpIfToBooleanFalse <imm>
///
/// Jump by the number of bytes represented by an immediate operand if the object
/// referenced by the accumulator is false when the object is cast to boolean.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct JumpIfToBooleanFalseAssembler {
    pub base: InterpreterAssembler,
}

impl rt::Destroy for JumpIfToBooleanFalseAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut JumpIfToBooleanFalseAssembler) { JumpIfToBooleanFalseAssembler::dtor(this) }
}

impl JumpIfToBooleanFalseAssembler {
    pub unsafe fn Generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        // JumpIfToBooleanFalse <imm>
        //
        // Jump by the number of bytes represented by an immediate operand if the object
        // referenced by the accumulator is false when the object is cast to boolean.
        rt::local!(assembler, Self);
        Self::ctor(assembler, state, bytecode::kJumpIfToBooleanFalse, scale);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"JumpIfToBooleanFalse".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            2253,
        );
        Self::GenerateImpl(assembler);
    }

    pub unsafe fn GenerateImpl(this: *mut Self) {
        let value = InterpreterAssembler::GetAccumulator(this as *mut InterpreterAssembler);
        rt::local!(if_true, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(if_true, this as *mut CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _if_true = rt::guard(if_true);
        rt::local!(if_false, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(if_false, this as *mut CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _if_false = rt::guard(if_false);
        CodeStubAssembler::BranchIfToBooleanIsTrue(this as *mut CodeStubAssembler, value, if_true, if_false);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, if_true);
        InterpreterAssembler::Dispatch(this as *mut InterpreterAssembler);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, if_false);
        let relative_jump = CodeAssembler::Signed(
            this as *mut CodeAssembler,
            TNode::<WordT>::new_T::<UintPtrT>(InterpreterAssembler::BytecodeOperandUImmWord(
                this as *mut InterpreterAssembler,
                0,
            )),
        );
        InterpreterAssembler::Jump(this as *mut InterpreterAssembler, relative_jump);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::ctor(this as *mut InterpreterAssembler, state, bytecode, scale);
        // JumpIfToBooleanFalse <imm>
        //
        // Jump by the number of bytes represented by an immediate operand if the object
        // referenced by the accumulator is false when the object is cast to boolean.
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { InterpreterAssembler::dtor(this as *mut InterpreterAssembler); }
}

/// JumpIfToBooleanFalseConstant <idx>
///
/// Jump by the number of bytes in the Smi in the |idx| entry in the constant
/// pool if the object referenced by the accumulator is false when the object is
/// cast to boolean.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct JumpIfToBooleanFalseConstantAssembler {
    pub base: InterpreterAssembler,
}

impl rt::Destroy for JumpIfToBooleanFalseConstantAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut JumpIfToBooleanFalseConstantAssembler) {
        JumpIfToBooleanFalseConstantAssembler::dtor(this)
    }
}

impl JumpIfToBooleanFalseConstantAssembler {
    pub unsafe fn Generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        // JumpIfToBooleanFalseConstant <idx>
        //
        // Jump by the number of bytes in the Smi in the |idx| entry in the constant
        // pool if the object referenced by the accumulator is false when the object is
        // cast to boolean.
        rt::local!(assembler, Self);
        Self::ctor(assembler, state, bytecode::kJumpIfToBooleanFalseConstant, scale);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"JumpIfToBooleanFalseConstant".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            2269,
        );
        Self::GenerateImpl(assembler);
    }

    pub unsafe fn GenerateImpl(this: *mut Self) {
        let value = InterpreterAssembler::GetAccumulator(this as *mut InterpreterAssembler);
        rt::local!(if_true, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(if_true, this as *mut CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _if_true = rt::guard(if_true);
        rt::local!(if_false, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(if_false, this as *mut CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _if_false = rt::guard(if_false);
        CodeStubAssembler::BranchIfToBooleanIsTrue(this as *mut CodeStubAssembler, value, if_true, if_false);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, if_true);
        InterpreterAssembler::Dispatch(this as *mut InterpreterAssembler);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, if_false);
        let relative_jump =
            InterpreterAssembler::LoadAndUntagConstantPoolEntryAtOperandIndex(this as *mut InterpreterAssembler, 0);
        InterpreterAssembler::Jump(this as *mut InterpreterAssembler, relative_jump);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::ctor(this as *mut InterpreterAssembler, state, bytecode, scale);
        // JumpIfToBooleanFalseConstant <idx>
        //
        // Jump by the number of bytes in the Smi in the |idx| entry in the constant
        // pool if the object referenced by the accumulator is false when the object is
        // cast to boolean.
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { InterpreterAssembler::dtor(this as *mut InterpreterAssembler); }
}

/// JumpIfNull <imm>
///
/// Jump by the number of bytes represented by an immediate operand if the object
/// referenced by the accumulator is the null constant.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct JumpIfNullAssembler {
    pub base: InterpreterAssembler,
}

impl rt::Destroy for JumpIfNullAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut JumpIfNullAssembler) { JumpIfNullAssembler::dtor(this) }
}

impl JumpIfNullAssembler {
    pub unsafe fn Generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        // JumpIfNull <imm>
        //
        // Jump by the number of bytes represented by an immediate operand if the object
        // referenced by the accumulator is the null constant.
        rt::local!(assembler, Self);
        Self::ctor(assembler, state, bytecode::kJumpIfNull, scale);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"JumpIfNull".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            2284,
        );
        Self::GenerateImpl(assembler);
    }

    pub unsafe fn GenerateImpl(this: *mut Self) {
        let accumulator = InterpreterAssembler::GetAccumulator(this as *mut InterpreterAssembler);
        InterpreterAssembler::JumpIfTaggedEqual(
            this as *mut InterpreterAssembler,
            accumulator,
            TNode::<Object>::new_T::<ReadOnly<Null>>(CodeStubAssembler::NullConstant(this as *mut CodeStubAssembler)),
            0,
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::ctor(this as *mut InterpreterAssembler, state, bytecode, scale);
        // JumpIfNull <imm>
        //
        // Jump by the number of bytes represented by an immediate operand if the object
        // referenced by the accumulator is the null constant.
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { InterpreterAssembler::dtor(this as *mut InterpreterAssembler); }
}

/// JumpIfNullConstant <idx>
///
/// Jump by the number of bytes in the Smi in the |idx| entry in the constant
/// pool if the object referenced by the accumulator is the null constant.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct JumpIfNullConstantAssembler {
    pub base: InterpreterAssembler,
}

impl rt::Destroy for JumpIfNullConstantAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut JumpIfNullConstantAssembler) { JumpIfNullConstantAssembler::dtor(this) }
}

impl JumpIfNullConstantAssembler {
    pub unsafe fn Generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        // JumpIfNullConstant <idx>
        //
        // Jump by the number of bytes in the Smi in the |idx| entry in the constant
        // pool if the object referenced by the accumulator is the null constant.
        rt::local!(assembler, Self);
        Self::ctor(assembler, state, bytecode::kJumpIfNullConstant, scale);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"JumpIfNullConstant".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            2293,
        );
        Self::GenerateImpl(assembler);
    }

    pub unsafe fn GenerateImpl(this: *mut Self) {
        let accumulator = InterpreterAssembler::GetAccumulator(this as *mut InterpreterAssembler);
        InterpreterAssembler::JumpIfTaggedEqualConstant(
            this as *mut InterpreterAssembler,
            accumulator,
            TNode::<Object>::new_T::<ReadOnly<Null>>(CodeStubAssembler::NullConstant(this as *mut CodeStubAssembler)),
            0,
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::ctor(this as *mut InterpreterAssembler, state, bytecode, scale);
        // JumpIfNullConstant <idx>
        //
        // Jump by the number of bytes in the Smi in the |idx| entry in the constant
        // pool if the object referenced by the accumulator is the null constant.
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { InterpreterAssembler::dtor(this as *mut InterpreterAssembler); }
}

/// JumpIfNotNull <imm>
///
/// Jump by the number of bytes represented by an immediate operand if the object
/// referenced by the accumulator is not the null constant.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct JumpIfNotNullAssembler {
    pub base: InterpreterAssembler,
}

impl rt::Destroy for JumpIfNotNullAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut JumpIfNotNullAssembler) { JumpIfNotNullAssembler::dtor(this) }
}

impl JumpIfNotNullAssembler {
    pub unsafe fn Generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        // JumpIfNotNull <imm>
        //
        // Jump by the number of bytes represented by an immediate operand if the object
        // referenced by the accumulator is not the null constant.
        rt::local!(assembler, Self);
        Self::ctor(assembler, state, bytecode::kJumpIfNotNull, scale);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"JumpIfNotNull".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            2302,
        );
        Self::GenerateImpl(assembler);
    }

    pub unsafe fn GenerateImpl(this: *mut Self) {
        let accumulator = InterpreterAssembler::GetAccumulator(this as *mut InterpreterAssembler);
        InterpreterAssembler::JumpIfTaggedNotEqual(
            this as *mut InterpreterAssembler,
            accumulator,
            TNode::<Object>::new_T::<ReadOnly<Null>>(CodeStubAssembler::NullConstant(this as *mut CodeStubAssembler)),
            0,
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::ctor(this as *mut InterpreterAssembler, state, bytecode, scale);
        // JumpIfNotNull <imm>
        //
        // Jump by the number of bytes represented by an immediate operand if the object
        // referenced by the accumulator is not the null constant.
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { InterpreterAssembler::dtor(this as *mut InterpreterAssembler); }
}

/// JumpIfNotNullConstant <idx>
///
/// Jump by the number of bytes in the Smi in the |idx| entry in the constant
/// pool if the object referenced by the accumulator is not the null constant.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct JumpIfNotNullConstantAssembler {
    pub base: InterpreterAssembler,
}

impl rt::Destroy for JumpIfNotNullConstantAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut JumpIfNotNullConstantAssembler) { JumpIfNotNullConstantAssembler::dtor(this) }
}

impl JumpIfNotNullConstantAssembler {
    pub unsafe fn Generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        // JumpIfNotNullConstant <idx>
        //
        // Jump by the number of bytes in the Smi in the |idx| entry in the constant
        // pool if the object referenced by the accumulator is not the null constant.
        rt::local!(assembler, Self);
        Self::ctor(assembler, state, bytecode::kJumpIfNotNullConstant, scale);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"JumpIfNotNullConstant".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            2311,
        );
        Self::GenerateImpl(assembler);
    }

    pub unsafe fn GenerateImpl(this: *mut Self) {
        let accumulator = InterpreterAssembler::GetAccumulator(this as *mut InterpreterAssembler);
        InterpreterAssembler::JumpIfTaggedNotEqualConstant(
            this as *mut InterpreterAssembler,
            accumulator,
            TNode::<Object>::new_T::<ReadOnly<Null>>(CodeStubAssembler::NullConstant(this as *mut CodeStubAssembler)),
            0,
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::ctor(this as *mut InterpreterAssembler, state, bytecode, scale);
        // JumpIfNotNullConstant <idx>
        //
        // Jump by the number of bytes in the Smi in the |idx| entry in the constant
        // pool if the object referenced by the accumulator is not the null constant.
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { InterpreterAssembler::dtor(this as *mut InterpreterAssembler); }
}

/// JumpIfUndefined <imm>
///
/// Jump by the number of bytes represented by an immediate operand if the object
/// referenced by the accumulator is the undefined constant.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct JumpIfUndefinedAssembler {
    pub base: InterpreterAssembler,
}

impl rt::Destroy for JumpIfUndefinedAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut JumpIfUndefinedAssembler) { JumpIfUndefinedAssembler::dtor(this) }
}

impl JumpIfUndefinedAssembler {
    pub unsafe fn Generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        // JumpIfUndefined <imm>
        //
        // Jump by the number of bytes represented by an immediate operand if the object
        // referenced by the accumulator is the undefined constant.
        rt::local!(assembler, Self);
        Self::ctor(assembler, state, bytecode::kJumpIfUndefined, scale);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"JumpIfUndefined".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            2320,
        );
        Self::GenerateImpl(assembler);
    }

    pub unsafe fn GenerateImpl(this: *mut Self) {
        let accumulator = InterpreterAssembler::GetAccumulator(this as *mut InterpreterAssembler);
        InterpreterAssembler::JumpIfTaggedEqual(
            this as *mut InterpreterAssembler,
            accumulator,
            TNode::<Object>::new_T::<ReadOnly<Undefined>>(CodeStubAssembler::UndefinedConstant(
                this as *mut CodeStubAssembler,
            )),
            0,
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::ctor(this as *mut InterpreterAssembler, state, bytecode, scale);
        // JumpIfUndefined <imm>
        //
        // Jump by the number of bytes represented by an immediate operand if the object
        // referenced by the accumulator is the undefined constant.
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { InterpreterAssembler::dtor(this as *mut InterpreterAssembler); }
}

/// JumpIfUndefinedConstant <idx>
///
/// Jump by the number of bytes in the Smi in the |idx| entry in the constant
/// pool if the object referenced by the accumulator is the undefined constant.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct JumpIfUndefinedConstantAssembler {
    pub base: InterpreterAssembler,
}

impl rt::Destroy for JumpIfUndefinedConstantAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut JumpIfUndefinedConstantAssembler) { JumpIfUndefinedConstantAssembler::dtor(this) }
}

impl JumpIfUndefinedConstantAssembler {
    pub unsafe fn Generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        // JumpIfUndefinedConstant <idx>
        //
        // Jump by the number of bytes in the Smi in the |idx| entry in the constant
        // pool if the object referenced by the accumulator is the undefined constant.
        rt::local!(assembler, Self);
        Self::ctor(assembler, state, bytecode::kJumpIfUndefinedConstant, scale);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"JumpIfUndefinedConstant".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            2329,
        );
        Self::GenerateImpl(assembler);
    }

    pub unsafe fn GenerateImpl(this: *mut Self) {
        let accumulator = InterpreterAssembler::GetAccumulator(this as *mut InterpreterAssembler);
        InterpreterAssembler::JumpIfTaggedEqualConstant(
            this as *mut InterpreterAssembler,
            accumulator,
            TNode::<Object>::new_T::<ReadOnly<Undefined>>(CodeStubAssembler::UndefinedConstant(
                this as *mut CodeStubAssembler,
            )),
            0,
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::ctor(this as *mut InterpreterAssembler, state, bytecode, scale);
        // JumpIfUndefinedConstant <idx>
        //
        // Jump by the number of bytes in the Smi in the |idx| entry in the constant
        // pool if the object referenced by the accumulator is the undefined constant.
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { InterpreterAssembler::dtor(this as *mut InterpreterAssembler); }
}

/// JumpIfNotUndefined <imm>
///
/// Jump by the number of bytes represented by an immediate operand if the object
/// referenced by the accumulator is not the undefined constant.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct JumpIfNotUndefinedAssembler {
    pub base: InterpreterAssembler,
}

impl rt::Destroy for JumpIfNotUndefinedAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut JumpIfNotUndefinedAssembler) { JumpIfNotUndefinedAssembler::dtor(this) }
}

impl JumpIfNotUndefinedAssembler {
    pub unsafe fn Generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        // JumpIfNotUndefined <imm>
        //
        // Jump by the number of bytes represented by an immediate operand if the object
        // referenced by the accumulator is not the undefined constant.
        rt::local!(assembler, Self);
        Self::ctor(assembler, state, bytecode::kJumpIfNotUndefined, scale);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"JumpIfNotUndefined".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            2338,
        );
        Self::GenerateImpl(assembler);
    }

    pub unsafe fn GenerateImpl(this: *mut Self) {
        let accumulator = InterpreterAssembler::GetAccumulator(this as *mut InterpreterAssembler);
        InterpreterAssembler::JumpIfTaggedNotEqual(
            this as *mut InterpreterAssembler,
            accumulator,
            TNode::<Object>::new_T::<ReadOnly<Undefined>>(CodeStubAssembler::UndefinedConstant(
                this as *mut CodeStubAssembler,
            )),
            0,
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::ctor(this as *mut InterpreterAssembler, state, bytecode, scale);
        // JumpIfNotUndefined <imm>
        //
        // Jump by the number of bytes represented by an immediate operand if the object
        // referenced by the accumulator is not the undefined constant.
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { InterpreterAssembler::dtor(this as *mut InterpreterAssembler); }
}

/// JumpIfNotUndefinedConstant <idx>
///
/// Jump by the number of bytes in the Smi in the |idx| entry in the constant
/// pool if the object referenced by the accumulator is not the undefined
/// constant.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct JumpIfNotUndefinedConstantAssembler {
    pub base: InterpreterAssembler,
}

impl rt::Destroy for JumpIfNotUndefinedConstantAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut JumpIfNotUndefinedConstantAssembler) {
        JumpIfNotUndefinedConstantAssembler::dtor(this)
    }
}

impl JumpIfNotUndefinedConstantAssembler {
    pub unsafe fn Generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        // JumpIfNotUndefinedConstant <idx>
        //
        // Jump by the number of bytes in the Smi in the |idx| entry in the constant
        // pool if the object referenced by the accumulator is not the undefined
        // constant.
        rt::local!(assembler, Self);
        Self::ctor(assembler, state, bytecode::kJumpIfNotUndefinedConstant, scale);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"JumpIfNotUndefinedConstant".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            2348,
        );
        Self::GenerateImpl(assembler);
    }

    pub unsafe fn GenerateImpl(this: *mut Self) {
        let accumulator = InterpreterAssembler::GetAccumulator(this as *mut InterpreterAssembler);
        InterpreterAssembler::JumpIfTaggedNotEqualConstant(
            this as *mut InterpreterAssembler,
            accumulator,
            TNode::<Object>::new_T::<ReadOnly<Undefined>>(CodeStubAssembler::UndefinedConstant(
                this as *mut CodeStubAssembler,
            )),
            0,
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::ctor(this as *mut InterpreterAssembler, state, bytecode, scale);
        // JumpIfNotUndefinedConstant <idx>
        //
        // Jump by the number of bytes in the Smi in the |idx| entry in the constant
        // pool if the object referenced by the accumulator is not the undefined
        // constant.
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { InterpreterAssembler::dtor(this as *mut InterpreterAssembler); }
}

/// JumpIfUndefinedOrNull <imm>
///
/// Jump by the number of bytes represented by an immediate operand if the object
/// referenced by the accumulator is the undefined constant or the null constant.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct JumpIfUndefinedOrNullAssembler {
    pub base: InterpreterAssembler,
}

impl rt::Destroy for JumpIfUndefinedOrNullAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut JumpIfUndefinedOrNullAssembler) { JumpIfUndefinedOrNullAssembler::dtor(this) }
}

impl JumpIfUndefinedOrNullAssembler {
    pub unsafe fn Generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        // JumpIfUndefinedOrNull <imm>
        //
        // Jump by the number of bytes represented by an immediate operand if the object
        // referenced by the accumulator is the undefined constant or the null constant.
        rt::local!(assembler, Self);
        Self::ctor(assembler, state, bytecode::kJumpIfUndefinedOrNull, scale);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"JumpIfUndefinedOrNull".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            2357,
        );
        Self::GenerateImpl(assembler);
    }

    pub unsafe fn GenerateImpl(this: *mut Self) {
        let accumulator = InterpreterAssembler::GetAccumulator(this as *mut InterpreterAssembler);
        rt::local!(do_jump, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(do_jump, this as *mut CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _do_jump = rt::guard(do_jump);
        CodeAssembler::GotoIf(
            this as *mut CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::IsUndefined(
                this as *mut CodeStubAssembler,
                accumulator,
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_b88fb.p() }),
            )),
            do_jump,
            goto_hint::kNone,
        );
        CodeAssembler::GotoIf(
            this as *mut CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::IsNull(
                this as *mut CodeStubAssembler,
                accumulator,
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_2cebf.p() }),
            )),
            do_jump,
            goto_hint::kNone,
        );
        InterpreterAssembler::Dispatch(this as *mut InterpreterAssembler);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, do_jump);
        let relative_jump = CodeAssembler::Signed(
            this as *mut CodeAssembler,
            TNode::<WordT>::new_T::<UintPtrT>(InterpreterAssembler::BytecodeOperandUImmWord(
                this as *mut InterpreterAssembler,
                0,
            )),
        );
        InterpreterAssembler::Jump(this as *mut InterpreterAssembler, relative_jump);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::ctor(this as *mut InterpreterAssembler, state, bytecode, scale);
        // JumpIfUndefinedOrNull <imm>
        //
        // Jump by the number of bytes represented by an immediate operand if the object
        // referenced by the accumulator is the undefined constant or the null constant.
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { InterpreterAssembler::dtor(this as *mut InterpreterAssembler); }
}

/// JumpIfUndefinedOrNullConstant <idx>
///
/// Jump by the number of bytes in the Smi in the |idx| entry in the constant
/// pool if the object referenced by the accumulator is the undefined constant or
/// the null constant.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct JumpIfUndefinedOrNullConstantAssembler {
    pub base: InterpreterAssembler,
}

impl rt::Destroy for JumpIfUndefinedOrNullConstantAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut JumpIfUndefinedOrNullConstantAssembler) {
        JumpIfUndefinedOrNullConstantAssembler::dtor(this)
    }
}

impl JumpIfUndefinedOrNullConstantAssembler {
    pub unsafe fn Generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        // JumpIfUndefinedOrNullConstant <idx>
        //
        // Jump by the number of bytes in the Smi in the |idx| entry in the constant
        // pool if the object referenced by the accumulator is the undefined constant or
        // the null constant.
        rt::local!(assembler, Self);
        Self::ctor(assembler, state, bytecode::kJumpIfUndefinedOrNullConstant, scale);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"JumpIfUndefinedOrNullConstant".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            2375,
        );
        Self::GenerateImpl(assembler);
    }

    pub unsafe fn GenerateImpl(this: *mut Self) {
        let accumulator = InterpreterAssembler::GetAccumulator(this as *mut InterpreterAssembler);
        rt::local!(do_jump, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(do_jump, this as *mut CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _do_jump = rt::guard(do_jump);
        CodeAssembler::GotoIf(
            this as *mut CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::IsUndefined(
                this as *mut CodeStubAssembler,
                accumulator,
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_754c1.p() }),
            )),
            do_jump,
            goto_hint::kNone,
        );
        CodeAssembler::GotoIf(
            this as *mut CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::IsNull(
                this as *mut CodeStubAssembler,
                accumulator,
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_d69ca.p() }),
            )),
            do_jump,
            goto_hint::kNone,
        );
        InterpreterAssembler::Dispatch(this as *mut InterpreterAssembler);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, do_jump);
        let relative_jump =
            InterpreterAssembler::LoadAndUntagConstantPoolEntryAtOperandIndex(this as *mut InterpreterAssembler, 0);
        InterpreterAssembler::Jump(this as *mut InterpreterAssembler, relative_jump);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::ctor(this as *mut InterpreterAssembler, state, bytecode, scale);
        // JumpIfUndefinedOrNullConstant <idx>
        //
        // Jump by the number of bytes in the Smi in the |idx| entry in the constant
        // pool if the object referenced by the accumulator is the undefined constant or
        // the null constant.
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { InterpreterAssembler::dtor(this as *mut InterpreterAssembler); }
}

/// JumpIfJSReceiver <imm>
///
/// Jump by the number of bytes represented by an immediate operand if the object
/// referenced by the accumulator is a JSReceiver.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct JumpIfJSReceiverAssembler {
    pub base: InterpreterAssembler,
}

impl rt::Destroy for JumpIfJSReceiverAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut JumpIfJSReceiverAssembler) { JumpIfJSReceiverAssembler::dtor(this) }
}

impl JumpIfJSReceiverAssembler {
    pub unsafe fn Generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        // JumpIfJSReceiver <imm>
        //
        // Jump by the number of bytes represented by an immediate operand if the object
        // referenced by the accumulator is a JSReceiver.
        rt::local!(assembler, Self);
        Self::ctor(assembler, state, bytecode::kJumpIfJSReceiver, scale);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"JumpIfJSReceiver".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            2392,
        );
        Self::GenerateImpl(assembler);
    }

    pub unsafe fn GenerateImpl(this: *mut Self) {
        let accumulator = InterpreterAssembler::GetAccumulator(this as *mut InterpreterAssembler);
        rt::local!(if_object, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(if_object, this as *mut CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _if_object = rt::guard(if_object);
        rt::local!(if_notobject, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(if_notobject, this as *mut CodeAssembler, CodeAssemblerLabel::kDeferred);
        let _if_notobject = rt::guard(if_notobject);
        rt::local!(if_notsmi, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(if_notsmi, this as *mut CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _if_notsmi = rt::guard(if_notsmi);
        CodeAssembler::Branch_TNode_IntegralT(
            this as *mut CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::TaggedIsSmi(
                this as *mut CodeStubAssembler,
                TNode::<MaybeObject>::new_T::<Object>(accumulator),
            )),
            if_notobject,
            if_notsmi,
            branch_hint::kNone,
        );
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, if_notsmi);
        CodeAssembler::Branch_TNode_IntegralT(
            this as *mut CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::IsJSReceiver(
                this as *mut CodeStubAssembler,
                <CodeAssembler_CheckedNode<Object, true>>::to_TNode_HeapObject(&mut CodeAssembler::Cast_T::<Object>(
                    this as *mut CodeAssembler,
                    accumulator,
                    rt::EMPTY.as_ptr(),
                )),
            )),
            if_object,
            if_notobject,
            branch_hint::kNone,
        );
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, if_object);
        let relative_jump = CodeAssembler::Signed(
            this as *mut CodeAssembler,
            TNode::<WordT>::new_T::<UintPtrT>(InterpreterAssembler::BytecodeOperandUImmWord(
                this as *mut InterpreterAssembler,
                0,
            )),
        );
        InterpreterAssembler::Jump(this as *mut InterpreterAssembler, relative_jump);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, if_notobject);
        InterpreterAssembler::Dispatch(this as *mut InterpreterAssembler);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::ctor(this as *mut InterpreterAssembler, state, bytecode, scale);
        // JumpIfJSReceiver <imm>
        //
        // Jump by the number of bytes represented by an immediate operand if the object
        // referenced by the accumulator is a JSReceiver.
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { InterpreterAssembler::dtor(this as *mut InterpreterAssembler); }
}

/// JumpIfJSReceiverConstant <idx>
///
/// Jump by the number of bytes in the Smi in the |idx| entry in the constant
/// pool if the object referenced by the accumulator is a JSReceiver.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct JumpIfJSReceiverConstantAssembler {
    pub base: InterpreterAssembler,
}

impl rt::Destroy for JumpIfJSReceiverConstantAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut JumpIfJSReceiverConstantAssembler) { JumpIfJSReceiverConstantAssembler::dtor(this) }
}

impl JumpIfJSReceiverConstantAssembler {
    pub unsafe fn Generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        // JumpIfJSReceiverConstant <idx>
        //
        // Jump by the number of bytes in the Smi in the |idx| entry in the constant
        // pool if the object referenced by the accumulator is a JSReceiver.
        rt::local!(assembler, Self);
        Self::ctor(assembler, state, bytecode::kJumpIfJSReceiverConstant, scale);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"JumpIfJSReceiverConstant".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            2412,
        );
        Self::GenerateImpl(assembler);
    }

    pub unsafe fn GenerateImpl(this: *mut Self) {
        let accumulator = InterpreterAssembler::GetAccumulator(this as *mut InterpreterAssembler);
        rt::local!(if_object, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(if_object, this as *mut CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _if_object = rt::guard(if_object);
        rt::local!(if_notobject, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(if_notobject, this as *mut CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _if_notobject = rt::guard(if_notobject);
        rt::local!(if_notsmi, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(if_notsmi, this as *mut CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _if_notsmi = rt::guard(if_notsmi);
        CodeAssembler::Branch_TNode_IntegralT(
            this as *mut CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::TaggedIsSmi(
                this as *mut CodeStubAssembler,
                TNode::<MaybeObject>::new_T::<Object>(accumulator),
            )),
            if_notobject,
            if_notsmi,
            branch_hint::kNone,
        );
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, if_notsmi);
        CodeAssembler::Branch_TNode_IntegralT(
            this as *mut CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::IsJSReceiver(
                this as *mut CodeStubAssembler,
                <CodeAssembler_CheckedNode<Object, true>>::to_TNode_HeapObject(&mut CodeAssembler::Cast_T::<Object>(
                    this as *mut CodeAssembler,
                    accumulator,
                    rt::EMPTY.as_ptr(),
                )),
            )),
            if_object,
            if_notobject,
            branch_hint::kNone,
        );
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, if_object);
        let relative_jump =
            InterpreterAssembler::LoadAndUntagConstantPoolEntryAtOperandIndex(this as *mut InterpreterAssembler, 0);
        InterpreterAssembler::Jump(this as *mut InterpreterAssembler, relative_jump);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, if_notobject);
        InterpreterAssembler::Dispatch(this as *mut InterpreterAssembler);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::ctor(this as *mut InterpreterAssembler, state, bytecode, scale);
        // JumpIfJSReceiverConstant <idx>
        //
        // Jump by the number of bytes in the Smi in the |idx| entry in the constant
        // pool if the object referenced by the accumulator is a JSReceiver.
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { InterpreterAssembler::dtor(this as *mut InterpreterAssembler); }
}

/// JumpIfForInDone <imm> <index> <cache_length>
///
/// Jump by the number of bytes represented by an immediate operand if the end of
/// the enumerable properties has been reached.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct JumpIfForInDoneAssembler {
    pub base: InterpreterAssembler,
}

impl rt::Destroy for JumpIfForInDoneAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut JumpIfForInDoneAssembler) { JumpIfForInDoneAssembler::dtor(this) }
}

impl JumpIfForInDoneAssembler {
    pub unsafe fn Generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        // JumpIfForInDone <imm> <index> <cache_length>
        //
        // Jump by the number of bytes represented by an immediate operand if the end of
        // the enumerable properties has been reached.
        rt::local!(assembler, Self);
        Self::ctor(assembler, state, bytecode::kJumpIfForInDone, scale);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"JumpIfForInDone".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            2433,
        );
        Self::GenerateImpl(assembler);
    }

    pub unsafe fn GenerateImpl(this: *mut Self) {
        let index = InterpreterAssembler::LoadRegisterAtOperandIndex(this as *mut InterpreterAssembler, 1);
        let cache_length = InterpreterAssembler::LoadRegisterAtOperandIndex(this as *mut InterpreterAssembler, 2);
        // Check if {index} is at {cache_length} already.
        rt::local!(if_done, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(if_done, this as *mut CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _if_done = rt::guard(if_done);
        rt::local!(if_not_done, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(if_not_done, this as *mut CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _if_not_done = rt::guard(if_not_done);
        rt::local!(end, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(end, this as *mut CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _end = rt::guard(end);
        CodeAssembler::Branch_TNode_IntegralT(
            this as *mut CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::TaggedEqual(
                this as *mut CodeStubAssembler,
                TNode::<Union_Smi_Object_aab6>::new_T::<Object>(index),
                TNode::<Union_Smi_Object_aab6>::new_T::<Object>(cache_length),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_44097.p() }),
            )),
            if_done,
            if_not_done,
            branch_hint::kNone,
        );
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, if_done);
        let relative_jump = CodeAssembler::Signed(
            this as *mut CodeAssembler,
            TNode::<WordT>::new_T::<UintPtrT>(InterpreterAssembler::BytecodeOperandUImmWord(
                this as *mut InterpreterAssembler,
                0,
            )),
        );
        InterpreterAssembler::Jump(this as *mut InterpreterAssembler, relative_jump);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, if_not_done);
        InterpreterAssembler::Dispatch(this as *mut InterpreterAssembler);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::ctor(this as *mut InterpreterAssembler, state, bytecode, scale);
        // JumpIfForInDone <imm> <index> <cache_length>
        //
        // Jump by the number of bytes represented by an immediate operand if the end of
        // the enumerable properties has been reached.
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { InterpreterAssembler::dtor(this as *mut InterpreterAssembler); }
}

/// JumpIfForInDoneConstant <idx> <index> <cache_length>
///
/// Jump by the number of bytes in the Smi in the |idx| entry in the constant
/// pool if the end of the enumerable properties has been reached.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct JumpIfForInDoneConstantAssembler {
    pub base: InterpreterAssembler,
}

impl rt::Destroy for JumpIfForInDoneConstantAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut JumpIfForInDoneConstantAssembler) { JumpIfForInDoneConstantAssembler::dtor(this) }
}

impl JumpIfForInDoneConstantAssembler {
    pub unsafe fn Generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        // JumpIfForInDoneConstant <idx> <index> <cache_length>
        //
        // Jump by the number of bytes in the Smi in the |idx| entry in the constant
        // pool if the end of the enumerable properties has been reached.
        rt::local!(assembler, Self);
        Self::ctor(assembler, state, bytecode::kJumpIfForInDoneConstant, scale);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"JumpIfForInDoneConstant".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            2453,
        );
        Self::GenerateImpl(assembler);
    }

    pub unsafe fn GenerateImpl(this: *mut Self) {
        let index = InterpreterAssembler::LoadRegisterAtOperandIndex(this as *mut InterpreterAssembler, 1);
        let cache_length = InterpreterAssembler::LoadRegisterAtOperandIndex(this as *mut InterpreterAssembler, 2);
        // Check if {index} is at {cache_length} already.
        rt::local!(if_done, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(if_done, this as *mut CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _if_done = rt::guard(if_done);
        rt::local!(if_not_done, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(if_not_done, this as *mut CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _if_not_done = rt::guard(if_not_done);
        rt::local!(end, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(end, this as *mut CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _end = rt::guard(end);
        CodeAssembler::Branch_TNode_IntegralT(
            this as *mut CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::TaggedEqual(
                this as *mut CodeStubAssembler,
                TNode::<Union_Smi_Object_aab6>::new_T::<Object>(index),
                TNode::<Union_Smi_Object_aab6>::new_T::<Object>(cache_length),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_d35cd.p() }),
            )),
            if_done,
            if_not_done,
            branch_hint::kNone,
        );
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, if_done);
        let relative_jump =
            InterpreterAssembler::LoadAndUntagConstantPoolEntryAtOperandIndex(this as *mut InterpreterAssembler, 0);
        InterpreterAssembler::Jump(this as *mut InterpreterAssembler, relative_jump);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, if_not_done);
        InterpreterAssembler::Dispatch(this as *mut InterpreterAssembler);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::ctor(this as *mut InterpreterAssembler, state, bytecode, scale);
        // JumpIfForInDoneConstant <idx> <index> <cache_length>
        //
        // Jump by the number of bytes in the Smi in the |idx| entry in the constant
        // pool if the end of the enumerable properties has been reached.
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { InterpreterAssembler::dtor(this as *mut InterpreterAssembler); }
}

/// JumpLoop <imm> <loop_depth>
///
/// Jump by the number of bytes represented by the immediate operand |imm|. Also
/// performs a loop nesting check, a stack check, and potentially triggers OSR.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct JumpLoopAssembler {
    pub base: InterpreterAssembler,
}

impl rt::Destroy for JumpLoopAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut JumpLoopAssembler) { JumpLoopAssembler::dtor(this) }
}

impl JumpLoopAssembler {
    pub unsafe fn Generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        // JumpLoop <imm> <loop_depth>
        //
        // Jump by the number of bytes represented by the immediate operand |imm|. Also
        // performs a loop nesting check, a stack check, and potentially triggers OSR.
        rt::local!(assembler, Self);
        Self::ctor(assembler, state, bytecode::kJumpLoop, scale);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"JumpLoop".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            2473,
        );
        Self::GenerateImpl(assembler);
    }

    pub unsafe fn GenerateImpl(this: *mut Self) {
        let relative_jump = CodeAssembler::ChangeInt32ToIntPtr(
            this as *mut CodeAssembler,
            TNode::<Word32T>::new_T::<Int32T>(CodeAssembler::Signed_TNode_Word32T(
                this as *mut CodeAssembler,
                TNode::<Word32T>::new_T::<Uint32T>(InterpreterAssembler::BytecodeOperandUImm(
                    this as *mut InterpreterAssembler,
                    0,
                )),
            )),
        );
        InterpreterAssembler::ClobberAccumulator(
            this as *mut InterpreterAssembler,
            TNode::<Object>::new_T::<ReadOnly<Undefined>>(CodeStubAssembler::UndefinedConstant(
                this as *mut CodeStubAssembler,
            )),
        );
        rt::local!(maybe_feedback_vector, TypedCodeAssemblerVariable<HeapObject>);
        TypedCodeAssemblerVariable::<HeapObject>::ctor::<{ PhiMachineRepresentationOf_HeapObject }>(
            maybe_feedback_vector,
            this as *mut CodeAssembler,
        );
        let _maybe_feedback_vector = rt::guard(maybe_feedback_vector);
        rt::local!(ok, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(ok, this as *mut CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _ok = rt::guard(ok);
        rt::local!(fbv_loaded, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(fbv_loaded, this as *mut CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _fbv_loaded = rt::guard(fbv_loaded);
        // Load FeedbackVector from Cache.
        TypedCodeAssemblerVariable::<HeapObject>::op_assign(
            maybe_feedback_vector,
            TNode::<HeapObject>::new_T::<internal_Union_e13b5<FeedbackVector, Undefined>>(
                InterpreterAssembler::LoadFeedbackVector(this as *mut InterpreterAssembler),
            ),
        );
        // If cache is empty, try to load from function closure.
        CodeAssembler::GotoIfNot(
            this as *mut CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::IsUndefined(
                this as *mut CodeStubAssembler,
                TNode::<Object>::new_T::<HeapObject>(TypedCodeAssemblerVariable::<HeapObject>::value(
                    maybe_feedback_vector,
                )),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_5dfc3.p() }),
            )),
            fbv_loaded,
            goto_hint::kNone,
        );
        TypedCodeAssemblerVariable::<HeapObject>::op_assign(
            maybe_feedback_vector,
            TNode::<HeapObject>::new_T::<FeedbackVector>(CodeStubAssembler::LoadFeedbackVector_CodeAssemblerLabel_ptr(
                this as *mut CodeStubAssembler,
                InterpreterAssembler::LoadFunctionClosure(this as *mut InterpreterAssembler),
                ok,
            )),
        );
        // Update feedback vector stack cache.
        InterpreterAssembler::StoreRegister(
            this as *mut InterpreterAssembler,
            TNode::<Object>::new_T::<HeapObject>(TypedCodeAssemblerVariable::<HeapObject>::value(
                maybe_feedback_vector,
            )),
            Register::feedback_vector(),
        );
        CodeAssembler::Goto(this as *mut CodeAssembler, fbv_loaded);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, fbv_loaded);
        let feedback_vector =
            <CodeAssembler_CheckedNode<HeapObject, true>>::to_TNode_FeedbackVector(&mut CodeAssembler::Cast_T::<
                HeapObject,
            >(
                this as *mut CodeAssembler,
                TypedCodeAssemblerVariable::<HeapObject>::value(maybe_feedback_vector),
                rt::EMPTY.as_ptr(),
            ));
        let osr_state = InterpreterAssembler::LoadOsrState(this as *mut InterpreterAssembler, feedback_vector);
        let loop_depth = InterpreterAssembler::BytecodeOperandImm(this as *mut InterpreterAssembler, 1);
        rt::local!(maybe_osr_because_osr_state, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            maybe_osr_because_osr_state,
            this as *mut CodeAssembler,
            CodeAssemblerLabel::kDeferred,
        );
        let _maybe_osr_because_osr_state = rt::guard(maybe_osr_because_osr_state);
        // The quick initial OSR check. If it passes, we proceed on to more expensive
        // OSR logic.
        CodeAssembler::GotoIfNot(
            this as *mut CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeAssembler::Uint32GreaterThanOrEqual(
                this as *mut CodeAssembler,
                TNode::<Word32T>::new_T::<Int32T>(loop_depth),
                TNode::<Word32T>::new_T::<Int8T>(osr_state),
            )),
            maybe_osr_because_osr_state,
            goto_hint::kNone,
        );
        // Perhaps we've got cached baseline code?
        rt::local!(maybe_osr_because_baseline, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            maybe_osr_because_baseline,
            this as *mut CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _maybe_osr_because_baseline = rt::guard(maybe_osr_because_baseline);
        let sfi = CodeStubAssembler::LoadObjectField_SharedFunctionInfo(
            this as *mut CodeStubAssembler,
            TNode::<HeapObject>::new_T::<JSFunction>(InterpreterAssembler::LoadFunctionClosure(
                this as *mut InterpreterAssembler,
            )),
            offset_of!(JSFunction, shared_function_info_) as i32,
        );
        CodeStubAssembler::GotoIfSharedFunctionInfoHasBaselineCode(
            this as *mut CodeStubAssembler,
            sfi,
            maybe_osr_because_baseline,
        );
        CodeAssembler::Goto(this as *mut CodeAssembler, ok);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, ok);
        // The backward jump can trigger a budget interrupt, which can handle stack
        // interrupts, so we don't need to explicitly handle them here.
        InterpreterAssembler::JumpBackward(this as *mut InterpreterAssembler, relative_jump);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, maybe_osr_because_baseline);
        let context = InterpreterAssembler::GetContext(this as *mut InterpreterAssembler);
        let slot_index = CodeAssembler::Signed(
            this as *mut CodeAssembler,
            TNode::<WordT>::new_T::<UintPtrT>(InterpreterAssembler::BytecodeOperandFeedbackSlot(
                this as *mut InterpreterAssembler,
                2,
            )),
        );
        InterpreterAssembler::OnStackReplacement(
            this as *mut InterpreterAssembler,
            context,
            feedback_vector,
            relative_jump,
            loop_depth,
            slot_index,
            osr_state,
            InterpreterAssembler::kBaselineCodeIsCached,
        );
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, maybe_osr_because_osr_state);
        let context = InterpreterAssembler::GetContext(this as *mut InterpreterAssembler);
        let slot_index = CodeAssembler::Signed(
            this as *mut CodeAssembler,
            TNode::<WordT>::new_T::<UintPtrT>(InterpreterAssembler::BytecodeOperandFeedbackSlot(
                this as *mut InterpreterAssembler,
                2,
            )),
        );
        InterpreterAssembler::OnStackReplacement(
            this as *mut InterpreterAssembler,
            context,
            feedback_vector,
            relative_jump,
            loop_depth,
            slot_index,
            osr_state,
            InterpreterAssembler::kDefault,
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::ctor(this as *mut InterpreterAssembler, state, bytecode, scale);
        // JumpLoop <imm> <loop_depth>
        //
        // Jump by the number of bytes represented by the immediate operand |imm|. Also
        // performs a loop nesting check, a stack check, and potentially triggers OSR.
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { InterpreterAssembler::dtor(this as *mut InterpreterAssembler); }
}

/// SwitchOnSmiNoFeedback <table_start> <table_length> <case_value_base>
///
/// Jump by the number of bytes defined by a Smi in a table in the constant pool,
/// where the table starts at |table_start| and has |table_length| entries.
/// The table is indexed by the accumulator, minus |case_value_base|. If the
/// case_value falls outside of the table |table_length|, fall-through to the
/// next bytecode.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SwitchOnSmiNoFeedbackAssembler {
    pub base: InterpreterAssembler,
}

impl rt::Destroy for SwitchOnSmiNoFeedbackAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut SwitchOnSmiNoFeedbackAssembler) { SwitchOnSmiNoFeedbackAssembler::dtor(this) }
}

impl SwitchOnSmiNoFeedbackAssembler {
    pub unsafe fn Generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        // SwitchOnSmiNoFeedback <table_start> <table_length> <case_value_base>
        //
        // Jump by the number of bytes defined by a Smi in a table in the constant pool,
        // where the table starts at |table_start| and has |table_length| entries.
        // The table is indexed by the accumulator, minus |case_value_base|. If the
        // case_value falls outside of the table |table_length|, fall-through to the
        // next bytecode.
        rt::local!(assembler, Self);
        Self::ctor(assembler, state, bytecode::kSwitchOnSmiNoFeedback, scale);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"SwitchOnSmiNoFeedback".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            2553,
        );
        Self::GenerateImpl(assembler);
    }

    pub unsafe fn GenerateImpl(this: *mut Self) {
        // The accumulator must be a Smi.
        let acc = InterpreterAssembler::GetAccumulator(this as *mut InterpreterAssembler);
        let table_start = InterpreterAssembler::BytecodeOperandConstantPoolIndex(this as *mut InterpreterAssembler, 0);
        let table_length = InterpreterAssembler::BytecodeOperandUImmWord(this as *mut InterpreterAssembler, 1);
        let case_value_base = InterpreterAssembler::BytecodeOperandImmIntPtr(this as *mut InterpreterAssembler, 2);
        rt::local!(fall_through, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(fall_through, this as *mut CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _fall_through = rt::guard(fall_through);
        // TODO(leszeks): Use this as an alternative to adding extra bytecodes ahead
        // of a jump-table optimized switch statement, using this code, in lieu of the
        // current case_value line.
        // TNode<IntPtrT> acc_intptr = TryTaggedToInt32AsIntPtr(acc, &fall_through);
        // TNode<IntPtrT> case_value = IntPtrSub(acc_intptr, case_value_base);

        let case_value = CodeAssembler::IntPtrSub_TNode_IntPtrT(
            this as *mut CodeAssembler,
            CodeStubAssembler::SmiUntag(
                this as *mut CodeStubAssembler,
                <CodeAssembler_CheckedNode<Object, true>>::to_TNode_Smi(&mut CodeAssembler::Cast_T::<Object>(
                    this as *mut CodeAssembler,
                    acc,
                    rt::EMPTY.as_ptr(),
                )),
            ),
            case_value_base,
        );
        CodeAssembler::GotoIf(
            this as *mut CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeAssembler::IntPtrLessThan(
                this as *mut CodeAssembler,
                TNode::<WordT>::new_T::<IntPtrT>(case_value),
                TNode::<WordT>::new_T::<IntPtrT>(CodeAssembler::IntPtrConstant(this as *mut CodeAssembler, 0)),
            )),
            fall_through,
            goto_hint::kNone,
        );
        CodeAssembler::GotoIf(
            this as *mut CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeAssembler::IntPtrGreaterThanOrEqual(
                this as *mut CodeAssembler,
                TNode::<WordT>::new_T::<IntPtrT>(case_value),
                TNode::<WordT>::new_T::<UintPtrT>(table_length),
            )),
            fall_through,
            goto_hint::kNone,
        );
        let entry = CodeAssembler::IntPtrAdd(
            this as *mut CodeAssembler,
            TNode::<WordT>::new_T::<UintPtrT>(table_start),
            TNode::<WordT>::new_T::<IntPtrT>(case_value),
        );
        let constant_entry = InterpreterAssembler::LoadConstantPoolEntry(this as *mut InterpreterAssembler, entry);
        CodeStubAssembler::FastCheck(
            this as *mut CodeStubAssembler,
            CodeStubAssembler::TaggedIsSmi(
                this as *mut CodeStubAssembler,
                TNode::<MaybeObject>::new_T::<Object>(constant_entry),
            ),
        );
        let relative_jump = CodeStubAssembler::SmiUntag(
            this as *mut CodeStubAssembler,
            <CodeAssembler_CheckedNode<Object, true>>::to_TNode_Smi(&mut CodeAssembler::Cast_T::<Object>(
                this as *mut CodeAssembler,
                constant_entry,
                rt::EMPTY.as_ptr(),
            )),
        );
        InterpreterAssembler::Jump(this as *mut InterpreterAssembler, relative_jump);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, fall_through);
        InterpreterAssembler::Dispatch(this as *mut InterpreterAssembler);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::ctor(this as *mut InterpreterAssembler, state, bytecode, scale);
        // SwitchOnSmiNoFeedback <table_start> <table_length> <case_value_base>
        //
        // Jump by the number of bytes defined by a Smi in a table in the constant pool,
        // where the table starts at |table_start| and has |table_length| entries.
        // The table is indexed by the accumulator, minus |case_value_base|. If the
        // case_value falls outside of the table |table_length|, fall-through to the
        // next bytecode.
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { InterpreterAssembler::dtor(this as *mut InterpreterAssembler); }
}

/// CreateRegExpLiteral <pattern_idx> <literal_idx> <flags>
///
/// Creates a regular expression literal for literal index <literal_idx> with
/// <flags> and the pattern in <pattern_idx>.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CreateRegExpLiteralAssembler {
    pub base: InterpreterAssembler,
}

impl rt::Destroy for CreateRegExpLiteralAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut CreateRegExpLiteralAssembler) { CreateRegExpLiteralAssembler::dtor(this) }
}

impl CreateRegExpLiteralAssembler {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::ctor(this as *mut InterpreterAssembler, state, bytecode, scale);
        // CreateRegExpLiteral <pattern_idx> <literal_idx> <flags>
        //
        // Creates a regular expression literal for literal index <literal_idx> with
        // <flags> and the pattern in <pattern_idx>.
    }

    pub unsafe fn Generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        // CreateRegExpLiteral <pattern_idx> <literal_idx> <flags>
        //
        // Creates a regular expression literal for literal index <literal_idx> with
        // <flags> and the pattern in <pattern_idx>.
        rt::local!(assembler, Self);
        Self::ctor(assembler, state, bytecode::kCreateRegExpLiteral, scale);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"CreateRegExpLiteral".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            2589,
        );
        Self::GenerateImpl(assembler);
    }

    pub unsafe fn GenerateImpl(this: *mut Self) {
        let pattern =
            <CodeAssembler_CheckedNode<Object, true>>::to_TNode_String_(&mut CodeAssembler::Cast_T::<Object>(
                this as *mut CodeAssembler,
                InterpreterAssembler::LoadConstantPoolEntryAtOperandIndex(this as *mut InterpreterAssembler, 0),
                rt::EMPTY.as_ptr(),
            ));
        let feedback_vector = TNode::<HeapObject>::new_T::<internal_Union_e13b5<FeedbackVector, Undefined>>(
            InterpreterAssembler::LoadFeedbackVector(this as *mut InterpreterAssembler),
        );
        let slot = InterpreterAssembler::BytecodeOperandFeedbackSlotTaggedIndex(this as *mut InterpreterAssembler, 1);
        let flags = CodeStubAssembler::SmiFromInt32(
            this as *mut CodeStubAssembler,
            CodeAssembler::UncheckedCast::<Uint32T, Int32T>(
                this as *mut CodeAssembler,
                InterpreterAssembler::BytecodeOperandFlag16(this as *mut InterpreterAssembler, 2),
            ),
        );
        let context = InterpreterAssembler::GetContext(this as *mut InterpreterAssembler);
        rt::local!(result, TypedCodeAssemblerVariable<JSRegExp>);
        TypedCodeAssemblerVariable::<JSRegExp>::ctor::<{ PhiMachineRepresentationOf_JSRegExp }>(
            result,
            this as *mut CodeAssembler,
        );
        let _result = rt::guard(result);
        rt::local!(constructor_assembler, ConstructorBuiltinsAssembler);
        ConstructorBuiltinsAssembler::ctor(constructor_assembler, CodeAssembler::state(this as *mut CodeAssembler));
        let _constructor_assembler = rt::guard(constructor_assembler);
        TypedCodeAssemblerVariable::<JSRegExp>::op_assign(
            result,
            ConstructorBuiltinsAssembler::CreateRegExpLiteral(
                constructor_assembler,
                feedback_vector,
                slot,
                TNode::<Object>::new_T::<String_>(pattern),
                flags,
                context,
            ),
        );
        InterpreterAssembler::SetAccumulator(
            this as *mut InterpreterAssembler,
            TNode::<Object>::new_T::<JSRegExp>(TypedCodeAssemblerVariable::<JSRegExp>::value(result)),
        );
        InterpreterAssembler::Dispatch(this as *mut InterpreterAssembler);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { InterpreterAssembler::dtor(this as *mut InterpreterAssembler); }
}

/// CreateArrayLiteral <element_idx> <literal_idx> <flags>
///
/// Creates an array literal for literal index <literal_idx> with
/// CreateArrayLiteral flags <flags> and constant elements in <element_idx>.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CreateArrayLiteralAssembler {
    pub base: InterpreterAssembler,
}

impl rt::Destroy for CreateArrayLiteralAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut CreateArrayLiteralAssembler) { CreateArrayLiteralAssembler::dtor(this) }
}

impl CreateArrayLiteralAssembler {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::ctor(this as *mut InterpreterAssembler, state, bytecode, scale);
        // CreateArrayLiteral <element_idx> <literal_idx> <flags>
        //
        // Creates an array literal for literal index <literal_idx> with
        // CreateArrayLiteral flags <flags> and constant elements in <element_idx>.
    }

    pub unsafe fn Generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        // CreateArrayLiteral <element_idx> <literal_idx> <flags>
        //
        // Creates an array literal for literal index <literal_idx> with
        // CreateArrayLiteral flags <flags> and constant elements in <element_idx>.
        rt::local!(assembler, Self);
        Self::ctor(assembler, state, bytecode::kCreateArrayLiteral, scale);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"CreateArrayLiteral".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            2610,
        );
        Self::GenerateImpl(assembler);
    }

    pub unsafe fn GenerateImpl(this: *mut Self) {
        let feedback_vector = TNode::<HeapObject>::new_T::<internal_Union_e13b5<FeedbackVector, Undefined>>(
            InterpreterAssembler::LoadFeedbackVector(this as *mut InterpreterAssembler),
        );
        let slot = InterpreterAssembler::BytecodeOperandFeedbackSlotTaggedIndex(this as *mut InterpreterAssembler, 1);
        let context = InterpreterAssembler::GetContext(this as *mut InterpreterAssembler);
        let bytecode_flags = InterpreterAssembler::BytecodeOperandFlag8(this as *mut InterpreterAssembler, 2);
        rt::local!(fast_shallow_clone, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(fast_shallow_clone, this as *mut CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _fast_shallow_clone = rt::guard(fast_shallow_clone);
        rt::local!(slow_clone, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(slow_clone, this as *mut CodeAssembler, CodeAssemblerLabel::kDeferred);
        let _slow_clone = rt::guard(slow_clone);
        rt::local!(call_runtime, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(call_runtime, this as *mut CodeAssembler, CodeAssemblerLabel::kDeferred);
        let _call_runtime = rt::guard(call_runtime);
        let flags_raw = CodeStubAssembler::DecodeWordFromWord32_BitField_i32_0_5_u8(
            this as *mut CodeStubAssembler,
            TNode::<Word32T>::new_T::<Uint32T>(bytecode_flags),
        );
        let flags = CodeStubAssembler::SmiTag(
            this as *mut CodeStubAssembler,
            CodeAssembler::Signed(this as *mut CodeAssembler, TNode::<WordT>::new_T::<UintPtrT>(flags_raw)),
        );
        let array_boilerplate_description =
            InterpreterAssembler::LoadConstantPoolEntryAtOperandIndex(this as *mut InterpreterAssembler, 0);
        //  No feedback, so handle it as a slow case.
        CodeAssembler::GotoIf(
            this as *mut CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::IsUndefined(
                this as *mut CodeStubAssembler,
                TNode::<Object>::new_T::<HeapObject>(feedback_vector),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_7282b.p() }),
            )),
            call_runtime,
            goto_hint::kNone,
        );
        CodeAssembler::Branch_TNode_IntegralT(
            this as *mut CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::internal_IsSetWord32_TNode_Word32T_3401_592cf::<
                { BitField_bool_5_1_u8::base_kMask_a00a7 },
            >(
                this as *mut CodeStubAssembler,
                TNode::<Word32T>::new_T::<Uint32T>(bytecode_flags),
            )),
            fast_shallow_clone,
            slow_clone,
            branch_hint::kNone,
        );
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, fast_shallow_clone);
        {
            rt::local!(constructor_assembler, ConstructorBuiltinsAssembler);
            ConstructorBuiltinsAssembler::ctor(constructor_assembler, CodeAssembler::state(this as *mut CodeAssembler));
            let _constructor_assembler = rt::guard(constructor_assembler);
            let result = ConstructorBuiltinsAssembler::CreateShallowArrayLiteral(
                constructor_assembler,
                <CodeAssembler_CheckedNode<HeapObject, true>>::to_TNode_FeedbackVector(&mut CodeAssembler::Cast_T::<
                    HeapObject,
                >(
                    this as *mut CodeAssembler,
                    feedback_vector,
                    rt::EMPTY.as_ptr(),
                )),
                slot,
                context,
                TRACK_ALLOCATION_SITE,
                call_runtime,
            );
            InterpreterAssembler::SetAccumulator(
                this as *mut InterpreterAssembler,
                TNode::<Object>::new_T::<JSArray>(result),
            );
            InterpreterAssembler::Dispatch(this as *mut InterpreterAssembler);
        }
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, slow_clone);
        let result = <CodeAssembler_CheckedNode<Object, true>>::to_TNode_JSArray(&mut CodeAssembler::Cast_T::<Object>(
            this as *mut CodeAssembler,
            CodeAssembler::CallBuiltin_Builtin_TNode_Object_T_T_T_T_1449::<HeapObject, TaggedIndex, Object, Smi, Object>(
                this as *mut CodeAssembler,
                builtin::CreateArrayFromSlowBoilerplate,
                TNode::<Object>::new_T::<Context>(context),
                feedback_vector,
                slot,
                array_boilerplate_description,
                flags,
            ),
            rt::EMPTY.as_ptr(),
        ));
        InterpreterAssembler::SetAccumulator(
            this as *mut InterpreterAssembler,
            TNode::<Object>::new_T::<JSArray>(result),
        );
        InterpreterAssembler::Dispatch(this as *mut InterpreterAssembler);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, call_runtime);
        let result =
            CodeAssembler::CallRuntime_FunctionId_TNode_Object_T_T_TNode_Object_T_1410::<HeapObject, TaggedIndex, Smi>(
                this as *mut CodeAssembler,
                Runtime::kCreateArrayLiteral,
                TNode::<Object>::new_T::<Context>(context),
                feedback_vector,
                slot,
                array_boilerplate_description,
                flags,
            );
        InterpreterAssembler::SetAccumulator(this as *mut InterpreterAssembler, result);
        InterpreterAssembler::Dispatch(this as *mut InterpreterAssembler);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { InterpreterAssembler::dtor(this as *mut InterpreterAssembler); }
}

/// CreateEmptyArrayLiteral <literal_idx>
///
/// Creates an empty JSArray literal for literal index <literal_idx>.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CreateEmptyArrayLiteralAssembler {
    pub base: InterpreterAssembler,
}

impl rt::Destroy for CreateEmptyArrayLiteralAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut CreateEmptyArrayLiteralAssembler) { CreateEmptyArrayLiteralAssembler::dtor(this) }
}

impl CreateEmptyArrayLiteralAssembler {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::ctor(this as *mut InterpreterAssembler, state, bytecode, scale);
        // CreateEmptyArrayLiteral <literal_idx>
        //
        // Creates an empty JSArray literal for literal index <literal_idx>.
    }

    pub unsafe fn Generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        // CreateEmptyArrayLiteral <literal_idx>
        //
        // Creates an empty JSArray literal for literal index <literal_idx>.
        rt::local!(assembler, Self);
        Self::ctor(assembler, state, bytecode::kCreateEmptyArrayLiteral, scale);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"CreateEmptyArrayLiteral".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            2665,
        );
        Self::GenerateImpl(assembler);
    }

    pub unsafe fn GenerateImpl(this: *mut Self) {
        let maybe_feedback_vector = InterpreterAssembler::LoadFeedbackVector(this as *mut InterpreterAssembler);
        let slot = InterpreterAssembler::BytecodeOperandFeedbackSlotTaggedIndex(this as *mut InterpreterAssembler, 0);
        let context = InterpreterAssembler::GetContext(this as *mut InterpreterAssembler);
        rt::local!(no_feedback, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(no_feedback, this as *mut CodeAssembler, CodeAssemblerLabel::kDeferred);
        let _no_feedback = rt::guard(no_feedback);
        rt::local!(end, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(end, this as *mut CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _end = rt::guard(end);
        rt::local!(result, TypedCodeAssemblerVariable<JSArray>);
        TypedCodeAssemblerVariable::<JSArray>::ctor::<{ PhiMachineRepresentationOf_JSArray }>(
            result,
            this as *mut CodeAssembler,
        );
        let _result = rt::guard(result);
        CodeAssembler::GotoIf(
            this as *mut CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::IsUndefined(
                this as *mut CodeStubAssembler,
                TNode::<Object>::new_T::<internal_Union_e13b5<FeedbackVector, Undefined>>(maybe_feedback_vector),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_6bd27.p() }),
            )),
            no_feedback,
            goto_hint::kNone,
        );
        rt::local!(constructor_assembler, ConstructorBuiltinsAssembler);
        ConstructorBuiltinsAssembler::ctor(constructor_assembler, CodeAssembler::state(this as *mut CodeAssembler));
        let _constructor_assembler = rt::guard(constructor_assembler);
        TypedCodeAssemblerVariable::<JSArray>::op_assign(
            result,
            ConstructorBuiltinsAssembler::CreateEmptyArrayLiteral(
                constructor_assembler,
                CodeAssembler_CheckedNode_Union_FeedbackVector_Undefined_1::to_TNode_FeedbackVector(
                    &mut CodeAssembler::Cast_T::<internal_Union_e13b5<FeedbackVector, Undefined>>(
                        this as *mut CodeAssembler,
                        maybe_feedback_vector,
                        rt::EMPTY.as_ptr(),
                    ),
                ),
                slot,
                context,
            ),
        );
        CodeAssembler::Goto(this as *mut CodeAssembler, end);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, no_feedback);
        let array_map = CodeStubAssembler::LoadJSArrayElementsMap(
            this as *mut CodeStubAssembler,
            GetInitialFastElementsKind(),
            CodeStubAssembler::LoadNativeContext(this as *mut CodeStubAssembler, context),
        );
        let length = CodeAssembler::SmiConstant(this as *mut CodeAssembler, 0);
        let capacity = CodeAssembler::IntPtrConstant(this as *mut CodeAssembler, 0);
        TypedCodeAssemblerVariable::<JSArray>::op_assign(
            result,
            CodeStubAssembler::internal_AllocateJSArray_ElementsKind_TNode_Map_TNode_IntPtrT_TNode_Smi__cac9a(
                this as *mut CodeStubAssembler,
                GetInitialFastElementsKind(),
                array_map,
                capacity,
                length,
                <Flags<u8>>::base_new_T_a7beb(code_stub_assembler_allocation_flag::kNone),
            ),
        );
        CodeAssembler::Goto(this as *mut CodeAssembler, end);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, end);
        InterpreterAssembler::SetAccumulator(
            this as *mut InterpreterAssembler,
            TNode::<Object>::new_T::<JSArray>(TypedCodeAssemblerVariable::<JSArray>::value(result)),
        );
        InterpreterAssembler::Dispatch(this as *mut InterpreterAssembler);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { InterpreterAssembler::dtor(this as *mut InterpreterAssembler); }
}

/// CreateArrayFromIterable
///
/// Spread the given iterable from the accumulator into a new JSArray.
/// TODO(neis): Turn this into an intrinsic when we're running out of bytecodes.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CreateArrayFromIterableAssembler {
    pub base: InterpreterAssembler,
}

impl rt::Destroy for CreateArrayFromIterableAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut CreateArrayFromIterableAssembler) { CreateArrayFromIterableAssembler::dtor(this) }
}

impl CreateArrayFromIterableAssembler {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::ctor(this as *mut InterpreterAssembler, state, bytecode, scale);
        // CreateArrayFromIterable
        //
        // Spread the given iterable from the accumulator into a new JSArray.
        // TODO(neis): Turn this into an intrinsic when we're running out of bytecodes.
    }

    pub unsafe fn Generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        // CreateArrayFromIterable
        //
        // Spread the given iterable from the accumulator into a new JSArray.
        // TODO(neis): Turn this into an intrinsic when we're running out of bytecodes.
        rt::local!(assembler, Self);
        Self::ctor(assembler, state, bytecode::kCreateArrayFromIterable, scale);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"CreateArrayFromIterable".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            2700,
        );
        Self::GenerateImpl(assembler);
    }

    pub unsafe fn GenerateImpl(this: *mut Self) {
        let iterable = InterpreterAssembler::GetAccumulator(this as *mut InterpreterAssembler);
        let context = InterpreterAssembler::GetContext(this as *mut InterpreterAssembler);
        let result = CodeAssembler::CallBuiltin::<Object>(
            this as *mut CodeAssembler,
            builtin::IterableToListWithSymbolLookup,
            TNode::<Object>::new_T::<Context>(context),
            iterable,
        );
        InterpreterAssembler::SetAccumulator(this as *mut InterpreterAssembler, result);
        InterpreterAssembler::Dispatch(this as *mut InterpreterAssembler);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { InterpreterAssembler::dtor(this as *mut InterpreterAssembler); }
}

/// CreateObjectLiteral <element_idx> <literal_idx> <flags>
///
/// Creates an object literal for literal index <literal_idx> with
/// CreateObjectLiteralFlags <flags> and constant elements in <element_idx>.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CreateObjectLiteralAssembler {
    pub base: InterpreterAssembler,
}

impl rt::Destroy for CreateObjectLiteralAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut CreateObjectLiteralAssembler) { CreateObjectLiteralAssembler::dtor(this) }
}

impl CreateObjectLiteralAssembler {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::ctor(this as *mut InterpreterAssembler, state, bytecode, scale);
        // CreateObjectLiteral <element_idx> <literal_idx> <flags>
        //
        // Creates an object literal for literal index <literal_idx> with
        // CreateObjectLiteralFlags <flags> and constant elements in <element_idx>.
    }

    pub unsafe fn Generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        // CreateObjectLiteral <element_idx> <literal_idx> <flags>
        //
        // Creates an object literal for literal index <literal_idx> with
        // CreateObjectLiteralFlags <flags> and constant elements in <element_idx>.
        rt::local!(assembler, Self);
        Self::ctor(assembler, state, bytecode::kCreateObjectLiteral, scale);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"CreateObjectLiteral".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            2713,
        );
        Self::GenerateImpl(assembler);
    }

    pub unsafe fn GenerateImpl(this: *mut Self) {
        let feedback_vector = TNode::<HeapObject>::new_T::<internal_Union_e13b5<FeedbackVector, Undefined>>(
            InterpreterAssembler::LoadFeedbackVector(this as *mut InterpreterAssembler),
        );
        let context = InterpreterAssembler::GetContext(this as *mut InterpreterAssembler);
        let slot = InterpreterAssembler::BytecodeOperandFeedbackSlotTaggedIndex(this as *mut InterpreterAssembler, 1);
        let bytecode_flags = InterpreterAssembler::BytecodeOperandFlag8(this as *mut InterpreterAssembler, 2);
        let object_boilerplate_description =
            <CodeAssembler_CheckedNode<Object, true>>::to_TNode_ObjectBoilerplateDescription(
                &mut CodeAssembler::Cast_T::<Object>(
                    this as *mut CodeAssembler,
                    InterpreterAssembler::LoadConstantPoolEntryAtOperandIndex(this as *mut InterpreterAssembler, 0),
                    rt::EMPTY.as_ptr(),
                ),
            );
        let flags_raw = CodeStubAssembler::DecodeWordFromWord32_BitField_i32_0_5_u8(
            this as *mut CodeStubAssembler,
            TNode::<Word32T>::new_T::<Uint32T>(bytecode_flags),
        );
        let flags = CodeStubAssembler::SmiTag(
            this as *mut CodeStubAssembler,
            CodeAssembler::Signed(this as *mut CodeAssembler, TNode::<WordT>::new_T::<UintPtrT>(flags_raw)),
        );
        rt::local!(fast_shallow_clone, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(fast_shallow_clone, this as *mut CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _fast_shallow_clone = rt::guard(fast_shallow_clone);
        rt::local!(Slow_clone, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(Slow_clone, this as *mut CodeAssembler, CodeAssemblerLabel::kDeferred);
        let _Slow_clone = rt::guard(Slow_clone);
        rt::local!(call_runtime, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(call_runtime, this as *mut CodeAssembler, CodeAssemblerLabel::kDeferred);
        let _call_runtime = rt::guard(call_runtime);
        // No feedback, so handle it as a slow case.

        CodeAssembler::GotoIf(
            this as *mut CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::IsUndefined(
                this as *mut CodeStubAssembler,
                TNode::<Object>::new_T::<HeapObject>(feedback_vector),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_464c6.p() }),
            )),
            call_runtime,
            goto_hint::kNone,
        );
        // Check if we can do a fast clone or have to call the runtime.
        CodeAssembler::Branch_TNode_IntegralT(
            this as *mut CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::internal_IsSetWord32_TNode_Word32T_3401_592cf::<
                { BitField_bool_5_1_u8::base_kMask_a00a7 },
            >(
                this as *mut CodeStubAssembler,
                TNode::<Word32T>::new_T::<Uint32T>(bytecode_flags),
            )),
            fast_shallow_clone,
            Slow_clone,
            branch_hint::kNone,
        );
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, fast_shallow_clone);
        {
            // If we can do a fast clone do the fast-path in CreateShallowObjectLiteral.
            rt::local!(constructor_assembler, ConstructorBuiltinsAssembler);
            ConstructorBuiltinsAssembler::ctor(constructor_assembler, CodeAssembler::state(this as *mut CodeAssembler));
            let _constructor_assembler = rt::guard(constructor_assembler);
            let result = ConstructorBuiltinsAssembler::CreateShallowObjectLiteral_TNode_FeedbackVector(
                constructor_assembler,
                <CodeAssembler_CheckedNode<HeapObject, true>>::to_TNode_FeedbackVector(&mut CodeAssembler::Cast_T::<
                    HeapObject,
                >(
                    this as *mut CodeAssembler,
                    feedback_vector,
                    rt::EMPTY.as_ptr(),
                )),
                slot,
                call_runtime,
            );
            InterpreterAssembler::SetAccumulator(
                this as *mut InterpreterAssembler,
                TNode::<Object>::new_T::<HeapObject>(result),
            );
            InterpreterAssembler::Dispatch(this as *mut InterpreterAssembler);
        }
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, Slow_clone);
        let result =
            <CodeAssembler_CheckedNode<Object, true>>::to_TNode_JSObject(&mut CodeAssembler::Cast_T::<Object>(
                this as *mut CodeAssembler,
                CodeAssembler::CallBuiltin_Builtin_TNode_Object_T_T_T_T_1449::<
                    HeapObject,
                    TaggedIndex,
                    ObjectBoilerplateDescription,
                    Smi,
                    Object,
                >(
                    this as *mut CodeAssembler,
                    builtin::CreateObjectFromSlowBoilerplate,
                    TNode::<Object>::new_T::<Context>(context),
                    feedback_vector,
                    slot,
                    object_boilerplate_description,
                    flags,
                ),
                rt::EMPTY.as_ptr(),
            ));
        InterpreterAssembler::SetAccumulator(
            this as *mut InterpreterAssembler,
            TNode::<Object>::new_T::<JSObject>(result),
        );
        InterpreterAssembler::Dispatch(this as *mut InterpreterAssembler);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, call_runtime);
        let result = CodeAssembler::CallRuntime_FunctionId_TNode_Object_T_T_T_T_1410::<
            HeapObject,
            TaggedIndex,
            ObjectBoilerplateDescription,
            Smi,
            Object,
        >(
            this as *mut CodeAssembler,
            Runtime::kCreateObjectLiteral,
            TNode::<Object>::new_T::<Context>(context),
            feedback_vector,
            slot,
            object_boilerplate_description,
            flags,
        );
        InterpreterAssembler::SetAccumulator(this as *mut InterpreterAssembler, result);
        // TODO(klaasb) build a single dispatch once the call is inlined
        InterpreterAssembler::Dispatch(this as *mut InterpreterAssembler);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { InterpreterAssembler::dtor(this as *mut InterpreterAssembler); }
}

/// CreateEmptyObjectLiteral
///
/// Creates an empty JSObject literal.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CreateEmptyObjectLiteralAssembler {
    pub base: InterpreterAssembler,
}

impl rt::Destroy for CreateEmptyObjectLiteralAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut CreateEmptyObjectLiteralAssembler) { CreateEmptyObjectLiteralAssembler::dtor(this) }
}

impl CreateEmptyObjectLiteralAssembler {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::ctor(this as *mut InterpreterAssembler, state, bytecode, scale);
        // CreateEmptyObjectLiteral
        //
        // Creates an empty JSObject literal.
    }

    pub unsafe fn Generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        // CreateEmptyObjectLiteral
        //
        // Creates an empty JSObject literal.
        rt::local!(assembler, Self);
        Self::ctor(assembler, state, bytecode::kCreateEmptyObjectLiteral, scale);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"CreateEmptyObjectLiteral".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            2769,
        );
        Self::GenerateImpl(assembler);
    }

    pub unsafe fn GenerateImpl(this: *mut Self) {
        let context = InterpreterAssembler::GetContext(this as *mut InterpreterAssembler);
        rt::local!(constructor_assembler, ConstructorBuiltinsAssembler);
        ConstructorBuiltinsAssembler::ctor(constructor_assembler, CodeAssembler::state(this as *mut CodeAssembler));
        let _constructor_assembler = rt::guard(constructor_assembler);
        let result = ConstructorBuiltinsAssembler::CreateEmptyObjectLiteral(constructor_assembler, context);
        InterpreterAssembler::SetAccumulator(
            this as *mut InterpreterAssembler,
            TNode::<Object>::new_T::<JSObject>(result),
        );
        InterpreterAssembler::Dispatch(this as *mut InterpreterAssembler);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { InterpreterAssembler::dtor(this as *mut InterpreterAssembler); }
}

/// GetPrivateField <context> <slot_index> <depth> <object> <slot>
#[repr(C)]
#[derive(Clone, Copy)]
pub struct GetPrivateFieldAssembler {
    pub base: InterpreterAssembler,
}

impl rt::Destroy for GetPrivateFieldAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut GetPrivateFieldAssembler) { GetPrivateFieldAssembler::dtor(this) }
}

impl GetPrivateFieldAssembler {
    pub unsafe fn Generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        // GetPrivateField <context> <slot_index> <depth> <object> <slot>
        rt::local!(assembler, Self);
        Self::ctor(assembler, state, bytecode::kGetPrivateField, scale);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"GetPrivateField".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            2779,
        );
        Self::GenerateImpl(assembler);
    }

    pub unsafe fn GenerateImpl(this: *mut Self) {
        let context =
            <CodeAssembler_CheckedNode<Object, true>>::to_TNode_Context(&mut CodeAssembler::Cast_T::<Object>(
                this as *mut CodeAssembler,
                InterpreterAssembler::LoadRegisterAtOperandIndex(this as *mut InterpreterAssembler, 0),
                rt::EMPTY.as_ptr(),
            ));
        let slot_index = CodeAssembler::Signed(
            this as *mut CodeAssembler,
            TNode::<WordT>::new_T::<UintPtrT>(InterpreterAssembler::BytecodeOperandContextSlot(
                this as *mut InterpreterAssembler,
                1,
            )),
        );
        let depth = InterpreterAssembler::BytecodeOperandUImm(this as *mut InterpreterAssembler, 2);
        let symbol_context = InterpreterAssembler::GetContextAtDepth(this as *mut InterpreterAssembler, context, depth);
        let symbol = TorqueGeneratedExportedMacrosAssembler::LoadContextElementNoCell_TNode_IntPtrT(
            &raw mut (*this).base.base.base_TorqueGeneratedExportedMacrosAssembler,
            symbol_context,
            slot_index,
        );
        let object = InterpreterAssembler::LoadRegisterAtOperandIndex(this as *mut InterpreterAssembler, 3);
        let feedback_slot =
            InterpreterAssembler::BytecodeOperandFeedbackSlotTaggedIndex(this as *mut InterpreterAssembler, 4);
        let feedback_vector = TNode::<HeapObject>::new_T::<internal_Union_e13b5<FeedbackVector, Undefined>>(
            InterpreterAssembler::LoadFeedbackVector(this as *mut InterpreterAssembler),
        );
        let result = CodeAssembler::CallBuiltin_Builtin_TNode_Object_T_T_T_T_1449::<
            Object,
            Object,
            TaggedIndex,
            HeapObject,
            Object,
        >(
            this as *mut CodeAssembler,
            builtin::KeyedLoadIC,
            TNode::<Object>::new_T::<Context>(context),
            object,
            symbol,
            feedback_slot,
            feedback_vector,
        );
        InterpreterAssembler::SetAccumulator(this as *mut InterpreterAssembler, result);
        InterpreterAssembler::Dispatch(this as *mut InterpreterAssembler);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::ctor(this as *mut InterpreterAssembler, state, bytecode, scale);
        // GetPrivateField <context> <slot_index> <depth> <object> <slot>
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { InterpreterAssembler::dtor(this as *mut InterpreterAssembler); }
}

/// SetPrivateField <context> <slot_index> <depth> <object> <value> <slot>
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SetPrivateFieldAssembler {
    pub base: InterpreterAssembler,
}

impl rt::Destroy for SetPrivateFieldAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut SetPrivateFieldAssembler) { SetPrivateFieldAssembler::dtor(this) }
}

impl SetPrivateFieldAssembler {
    pub unsafe fn Generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        // SetPrivateField <context> <slot_index> <depth> <object> <value> <slot>
        rt::local!(assembler, Self);
        Self::ctor(assembler, state, bytecode::kSetPrivateField, scale);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"SetPrivateField".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            2796,
        );
        Self::GenerateImpl(assembler);
    }

    pub unsafe fn GenerateImpl(this: *mut Self) {
        let context =
            <CodeAssembler_CheckedNode<Object, true>>::to_TNode_Context(&mut CodeAssembler::Cast_T::<Object>(
                this as *mut CodeAssembler,
                InterpreterAssembler::LoadRegisterAtOperandIndex(this as *mut InterpreterAssembler, 0),
                rt::EMPTY.as_ptr(),
            ));
        let slot_index = CodeAssembler::Signed(
            this as *mut CodeAssembler,
            TNode::<WordT>::new_T::<UintPtrT>(InterpreterAssembler::BytecodeOperandContextSlot(
                this as *mut InterpreterAssembler,
                1,
            )),
        );
        let depth = InterpreterAssembler::BytecodeOperandUImm(this as *mut InterpreterAssembler, 2);
        let symbol_context = InterpreterAssembler::GetContextAtDepth(this as *mut InterpreterAssembler, context, depth);
        let symbol = TorqueGeneratedExportedMacrosAssembler::LoadContextElementNoCell_TNode_IntPtrT(
            &raw mut (*this).base.base.base_TorqueGeneratedExportedMacrosAssembler,
            symbol_context,
            slot_index,
        );
        let object = InterpreterAssembler::LoadRegisterAtOperandIndex(this as *mut InterpreterAssembler, 3);
        let feedback_slot =
            InterpreterAssembler::BytecodeOperandFeedbackSlotTaggedIndex(this as *mut InterpreterAssembler, 4);
        let feedback_vector = TNode::<HeapObject>::new_T::<internal_Union_e13b5<FeedbackVector, Undefined>>(
            InterpreterAssembler::LoadFeedbackVector(this as *mut InterpreterAssembler),
        );
        let result = CodeAssembler::CallBuiltin_Builtin_TNode_Object_T_T_T_T_T_1449::<
            Object,
            Object,
            Object,
            TaggedIndex,
            HeapObject,
            Object,
        >(
            this as *mut CodeAssembler,
            builtin::KeyedStoreIC,
            TNode::<Object>::new_T::<Context>(context),
            object,
            symbol,
            InterpreterAssembler::GetAccumulator(this as *mut InterpreterAssembler),
            feedback_slot,
            feedback_vector,
        );
        InterpreterAssembler::ClobberAccumulator(this as *mut InterpreterAssembler, result);
        InterpreterAssembler::Dispatch(this as *mut InterpreterAssembler);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::ctor(this as *mut InterpreterAssembler, state, bytecode, scale);
        // SetPrivateField <context> <slot_index> <depth> <object> <value> <slot>
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { InterpreterAssembler::dtor(this as *mut InterpreterAssembler); }
}

/// SetPrototypeProperties <name_index>
///
/// Merges the boilerpateObject at <name_index> into the prototype of the object
/// currently in accumulator
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SetPrototypePropertiesAssembler {
    pub base: InterpreterLoadGlobalAssembler,
}

impl rt::Destroy for SetPrototypePropertiesAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut SetPrototypePropertiesAssembler) { SetPrototypePropertiesAssembler::dtor(this) }
}

impl SetPrototypePropertiesAssembler {
    pub unsafe fn Generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        // SetPrototypeProperties <name_index>
        //
        // Merges the boilerpateObject at <name_index> into the prototype of the object
        // currently in accumulator
        rt::local!(assembler, Self);
        Self::ctor(assembler, state, bytecode::kSetPrototypeProperties, scale);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"SetPrototypeProperties".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            2817,
        );
        Self::GenerateImpl(assembler);
    }

    pub unsafe fn GenerateImpl(this: *mut Self) {
        let object = InterpreterAssembler::GetAccumulator(this as *mut InterpreterAssembler);
        let context = InterpreterAssembler::GetContext(this as *mut InterpreterAssembler);
        let proto_boilerplate_description =
            <CodeAssembler_CheckedNode<Object, true>>::to_TNode_ObjectBoilerplateDescription(
                &mut CodeAssembler::Cast_T::<Object>(
                    this as *mut CodeAssembler,
                    InterpreterAssembler::LoadConstantPoolEntryAtOperandIndex(this as *mut InterpreterAssembler, 0),
                    rt::EMPTY.as_ptr(),
                ),
            );
        let start_slot = InterpreterAssembler::BytecodeOperandFeedbackSlotSmi(this as *mut InterpreterAssembler, 1);
        let feedback_cell_array = CodeStubAssembler::LoadClosureFeedbackArray(
            this as *mut CodeStubAssembler,
            InterpreterAssembler::LoadFunctionClosure(this as *mut InterpreterAssembler),
        );
        // The object (in accumulator) upon whose prototype
        // boilerplate shall be applied
        // ObjectBoilerplateDescription whose properties will be
        // merged in to the above object
        // Array of feedback cells. Needed to instantiate
        // ShareFunctionInfo(s) from the boilerplate
        // Index of the feedback cell of the first ShareFunctionInfo.
        // We may assume all other SFI to be tightly packed.
        let result = CodeAssembler::CallRuntime_Object_547e(
            this as *mut CodeAssembler,
            Runtime::kSetPrototypeProperties,
            TNode::<Object>::new_T::<Context>(context),
            object,
            proto_boilerplate_description,
            feedback_cell_array,
            start_slot,
        );
        InterpreterAssembler::ClobberAccumulator(this as *mut InterpreterAssembler, result);
        InterpreterAssembler::Dispatch(this as *mut InterpreterAssembler);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterLoadGlobalAssembler::ctor(this as *mut InterpreterLoadGlobalAssembler, state, bytecode, scale);
        // SetPrototypeProperties <name_index>
        //
        // Merges the boilerpateObject at <name_index> into the prototype of the object
        // currently in accumulator
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        InterpreterLoadGlobalAssembler::dtor(this as *mut InterpreterLoadGlobalAssembler);
    }
}

/// CloneObject <source_idx> <flags> <feedback_slot>
///
/// Allocates a new JSObject with each enumerable own property copied from
/// {source}, converting getters into data properties.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CloneObjectAssembler {
    pub base: InterpreterAssembler,
}

impl rt::Destroy for CloneObjectAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut CloneObjectAssembler) { CloneObjectAssembler::dtor(this) }
}

impl CloneObjectAssembler {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::ctor(this as *mut InterpreterAssembler, state, bytecode, scale);
        // CloneObject <source_idx> <flags> <feedback_slot>
        //
        // Allocates a new JSObject with each enumerable own property copied from
        // {source}, converting getters into data properties.
    }

    pub unsafe fn Generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        // CloneObject <source_idx> <flags> <feedback_slot>
        //
        // Allocates a new JSObject with each enumerable own property copied from
        // {source}, converting getters into data properties.
        rt::local!(assembler, Self);
        Self::ctor(assembler, state, bytecode::kCloneObject, scale);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"CloneObject".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            2850,
        );
        Self::GenerateImpl(assembler);
    }

    pub unsafe fn GenerateImpl(this: *mut Self) {
        let source = InterpreterAssembler::LoadRegisterAtOperandIndex(this as *mut InterpreterAssembler, 0);
        let bytecode_flags = InterpreterAssembler::BytecodeOperandFlag8(this as *mut InterpreterAssembler, 1);
        let raw_flags = CodeStubAssembler::DecodeWordFromWord32_BitField_i32_0_5_u8(
            this as *mut CodeStubAssembler,
            TNode::<Word32T>::new_T::<Uint32T>(bytecode_flags),
        );
        let smi_flags = CodeStubAssembler::SmiTag(
            this as *mut CodeStubAssembler,
            CodeAssembler::Signed(this as *mut CodeAssembler, TNode::<WordT>::new_T::<UintPtrT>(raw_flags)),
        );
        let slot = InterpreterAssembler::BytecodeOperandFeedbackSlotTaggedIndex(this as *mut InterpreterAssembler, 2);
        let maybe_feedback_vector = InterpreterAssembler::LoadFeedbackVector(this as *mut InterpreterAssembler);
        let context = InterpreterAssembler::GetContext(this as *mut InterpreterAssembler);
        let result = CodeAssembler::CallBuiltin_Builtin_TNode_Object_T_T_T_T_1449::<
            Object,
            Smi,
            TaggedIndex,
            internal_Union_e13b5<FeedbackVector, Undefined>,
            Object,
        >(
            this as *mut CodeAssembler,
            builtin::CloneObjectIC,
            TNode::<Object>::new_T::<Context>(context),
            source,
            smi_flags,
            slot,
            maybe_feedback_vector,
        );
        InterpreterAssembler::SetAccumulator(this as *mut InterpreterAssembler, result);
        InterpreterAssembler::Dispatch(this as *mut InterpreterAssembler);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { InterpreterAssembler::dtor(this as *mut InterpreterAssembler); }
}

/// GetTemplateObject <descriptor_idx> <literal_idx>
///
/// Creates the template to pass for tagged templates and returns it in the
/// accumulator, creating and caching the site object on-demand as per the
/// specification.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct GetTemplateObjectAssembler {
    pub base: InterpreterAssembler,
}

impl rt::Destroy for GetTemplateObjectAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut GetTemplateObjectAssembler) { GetTemplateObjectAssembler::dtor(this) }
}

impl GetTemplateObjectAssembler {
    pub unsafe fn Generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        // GetTemplateObject <descriptor_idx> <literal_idx>
        //
        // Creates the template to pass for tagged templates and returns it in the
        // accumulator, creating and caching the site object on-demand as per the
        // specification.
        rt::local!(assembler, Self);
        Self::ctor(assembler, state, bytecode::kGetTemplateObject, scale);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"GetTemplateObject".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            2872,
        );
        Self::GenerateImpl(assembler);
    }

    pub unsafe fn GenerateImpl(this: *mut Self) {
        let context = InterpreterAssembler::GetContext(this as *mut InterpreterAssembler);
        let closure = InterpreterAssembler::LoadFunctionClosure(this as *mut InterpreterAssembler);
        let shared_info = CodeStubAssembler::LoadObjectField_SharedFunctionInfo(
            this as *mut CodeStubAssembler,
            TNode::<HeapObject>::new_T::<JSFunction>(closure),
            offset_of!(JSFunction, shared_function_info_) as i32,
        );
        let description =
            InterpreterAssembler::LoadConstantPoolEntryAtOperandIndex(this as *mut InterpreterAssembler, 0);
        let slot = InterpreterAssembler::BytecodeOperandFeedbackSlot(this as *mut InterpreterAssembler, 1);
        let maybe_feedback_vector = InterpreterAssembler::LoadFeedbackVector(this as *mut InterpreterAssembler);
        let result = CodeAssembler::CallBuiltin_Builtin_TNode_Object_T_T_T_T_1449::<
            SharedFunctionInfo,
            Object,
            UintPtrT,
            internal_Union_e13b5<FeedbackVector, Undefined>,
            Object,
        >(
            this as *mut CodeAssembler,
            builtin::GetTemplateObject,
            TNode::<Object>::new_T::<Context>(context),
            shared_info,
            description,
            slot,
            maybe_feedback_vector,
        );
        InterpreterAssembler::SetAccumulator(this as *mut InterpreterAssembler, result);
        InterpreterAssembler::Dispatch(this as *mut InterpreterAssembler);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::ctor(this as *mut InterpreterAssembler, state, bytecode, scale);
        // GetTemplateObject <descriptor_idx> <literal_idx>
        //
        // Creates the template to pass for tagged templates and returns it in the
        // accumulator, creating and caching the site object on-demand as per the
        // specification.
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { InterpreterAssembler::dtor(this as *mut InterpreterAssembler); }
}

/// CreateClosure <index> <slot> <flags>
///
/// Creates a new closure for SharedFunctionInfo at position |index| in the
/// constant pool. Uses the FastNewClosure builtin if FastNewClosureBit is set
/// in |flags|, otherwise calls the runtime.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CreateClosureAssembler {
    pub base: InterpreterAssembler,
}

impl rt::Destroy for CreateClosureAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut CreateClosureAssembler) { CreateClosureAssembler::dtor(this) }
}

impl CreateClosureAssembler {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::ctor(this as *mut InterpreterAssembler, state, bytecode, scale);
        // CreateClosure <index> <slot> <flags>
        //
        // Creates a new closure for SharedFunctionInfo at position |index| in the
        // constant pool. Uses the FastNewClosure builtin if FastNewClosureBit is set
        // in |flags|, otherwise calls the runtime.
    }

    pub unsafe fn Generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        // CreateClosure <index> <slot> <flags>
        //
        // Creates a new closure for SharedFunctionInfo at position |index| in the
        // constant pool. Uses the FastNewClosure builtin if FastNewClosureBit is set
        // in |flags|, otherwise calls the runtime.
        rt::local!(assembler, Self);
        Self::ctor(assembler, state, bytecode::kCreateClosure, scale);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"CreateClosure".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            2893,
        );
        Self::GenerateImpl(assembler);
    }

    pub unsafe fn GenerateImpl(this: *mut Self) {
        let shared = InterpreterAssembler::LoadConstantPoolEntryAtOperandIndex(this as *mut InterpreterAssembler, 0);
        let flags = InterpreterAssembler::BytecodeOperandFlag8(this as *mut InterpreterAssembler, 2);
        let context = InterpreterAssembler::GetContext(this as *mut InterpreterAssembler);
        let slot = InterpreterAssembler::BytecodeOperandFeedbackSlot(this as *mut InterpreterAssembler, 1);
        let feedback_cell_array = CodeStubAssembler::LoadClosureFeedbackArray(
            this as *mut CodeStubAssembler,
            InterpreterAssembler::LoadFunctionClosure(this as *mut InterpreterAssembler),
        );
        let feedback_cell =
            CodeStubAssembler::LoadArrayElement_4a84(this as *mut CodeStubAssembler, feedback_cell_array, slot, 0);
        rt::local!(if_fast, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(if_fast, this as *mut CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _if_fast = rt::guard(if_fast);
        rt::local!(if_slow, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(if_slow, this as *mut CodeAssembler, CodeAssemblerLabel::kDeferred);
        let _if_slow = rt::guard(if_slow);
        CodeAssembler::Branch_TNode_IntegralT(
            this as *mut CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::internal_IsSetWord32_TNode_Word32T_3401_592cf::<
                { BitField_bool_0_1_u8::base_kMask_b9260 },
            >(
                this as *mut CodeStubAssembler,
                TNode::<Word32T>::new_T::<Uint32T>(flags),
            )),
            if_fast,
            if_slow,
            branch_hint::kNone,
        );
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, if_fast);
        let result = CodeAssembler::CallBuiltin_Builtin_TNode_Object_T_T_1449::<Object, FeedbackCell, Object>(
            this as *mut CodeAssembler,
            builtin::FastNewClosure,
            TNode::<Object>::new_T::<Context>(context),
            shared,
            feedback_cell,
        );
        InterpreterAssembler::SetAccumulator(this as *mut InterpreterAssembler, result);
        InterpreterAssembler::Dispatch(this as *mut InterpreterAssembler);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, if_slow);
        let result = CodeAssembler::CallRuntime_FunctionId_TNode_Object_TNode_Object_T_1410::<FeedbackCell>(
            this as *mut CodeAssembler,
            Runtime::kNewClosure,
            TNode::<Object>::new_T::<Context>(context),
            shared,
            feedback_cell,
        );
        InterpreterAssembler::SetAccumulator(this as *mut InterpreterAssembler, result);
        InterpreterAssembler::Dispatch(this as *mut InterpreterAssembler);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { InterpreterAssembler::dtor(this as *mut InterpreterAssembler); }
}

/// CreateBlockContext <index>
///
/// Creates a new block context with the scope info constant at |index|.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CreateBlockContextAssembler {
    pub base: InterpreterAssembler,
}

impl rt::Destroy for CreateBlockContextAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut CreateBlockContextAssembler) { CreateBlockContextAssembler::dtor(this) }
}

impl CreateBlockContextAssembler {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::ctor(this as *mut InterpreterAssembler, state, bytecode, scale);
        // CreateBlockContext <index>
        //
        // Creates a new block context with the scope info constant at |index|.
    }

    pub unsafe fn Generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        // CreateBlockContext <index>
        //
        // Creates a new block context with the scope info constant at |index|.
        rt::local!(assembler, Self);
        Self::ctor(assembler, state, bytecode::kCreateBlockContext, scale);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"CreateBlockContext".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            2928,
        );
        Self::GenerateImpl(assembler);
    }

    pub unsafe fn GenerateImpl(this: *mut Self) {
        let scope_info =
            <CodeAssembler_CheckedNode<Object, true>>::to_TNode_ScopeInfo(&mut CodeAssembler::Cast_T::<Object>(
                this as *mut CodeAssembler,
                InterpreterAssembler::LoadConstantPoolEntryAtOperandIndex(this as *mut InterpreterAssembler, 0),
                rt::EMPTY.as_ptr(),
            ));
        let context = InterpreterAssembler::GetContext(this as *mut InterpreterAssembler);
        InterpreterAssembler::SetAccumulator(
            this as *mut InterpreterAssembler,
            CodeAssembler::CallRuntime_FunctionId_TNode_Object_T_1410::<ScopeInfo, Object>(
                this as *mut CodeAssembler,
                Runtime::kPushBlockContext,
                TNode::<Object>::new_T::<Context>(context),
                scope_info,
            ),
        );
        InterpreterAssembler::Dispatch(this as *mut InterpreterAssembler);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { InterpreterAssembler::dtor(this as *mut InterpreterAssembler); }
}

/// CreateCatchContext <exception> <scope_info_idx>
///
/// Creates a new context for a catch block with the |exception| in a register
/// and the ScopeInfo at |scope_info_idx|.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CreateCatchContextAssembler {
    pub base: InterpreterAssembler,
}

impl rt::Destroy for CreateCatchContextAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut CreateCatchContextAssembler) { CreateCatchContextAssembler::dtor(this) }
}

impl CreateCatchContextAssembler {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::ctor(this as *mut InterpreterAssembler, state, bytecode, scale);
        // CreateCatchContext <exception> <scope_info_idx>
        //
        // Creates a new context for a catch block with the |exception| in a register
        // and the ScopeInfo at |scope_info_idx|.
    }

    pub unsafe fn Generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        // CreateCatchContext <exception> <scope_info_idx>
        //
        // Creates a new context for a catch block with the |exception| in a register
        // and the ScopeInfo at |scope_info_idx|.
        rt::local!(assembler, Self);
        Self::ctor(assembler, state, bytecode::kCreateCatchContext, scale);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"CreateCatchContext".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            2939,
        );
        Self::GenerateImpl(assembler);
    }

    pub unsafe fn GenerateImpl(this: *mut Self) {
        let exception = InterpreterAssembler::LoadRegisterAtOperandIndex(this as *mut InterpreterAssembler, 0);
        let scope_info =
            <CodeAssembler_CheckedNode<Object, true>>::to_TNode_ScopeInfo(&mut CodeAssembler::Cast_T::<Object>(
                this as *mut CodeAssembler,
                InterpreterAssembler::LoadConstantPoolEntryAtOperandIndex(this as *mut InterpreterAssembler, 1),
                rt::EMPTY.as_ptr(),
            ));
        let context = InterpreterAssembler::GetContext(this as *mut InterpreterAssembler);
        InterpreterAssembler::SetAccumulator(
            this as *mut InterpreterAssembler,
            CodeAssembler::CallRuntime_FunctionId_TNode_Object_TNode_Object_T_1410::<ScopeInfo>(
                this as *mut CodeAssembler,
                Runtime::kPushCatchContext,
                TNode::<Object>::new_T::<Context>(context),
                exception,
                scope_info,
            ),
        );
        InterpreterAssembler::Dispatch(this as *mut InterpreterAssembler);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { InterpreterAssembler::dtor(this as *mut InterpreterAssembler); }
}

/// CreateFunctionContext <scope_info_idx> <slots>
///
/// Creates a new context with number of |slots| for the function closure.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CreateFunctionContextAssembler {
    pub base: InterpreterAssembler,
}

impl rt::Destroy for CreateFunctionContextAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut CreateFunctionContextAssembler) { CreateFunctionContextAssembler::dtor(this) }
}

impl CreateFunctionContextAssembler {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::ctor(this as *mut InterpreterAssembler, state, bytecode, scale);
        // CreateFunctionContext <scope_info_idx> <slots>
        //
        // Creates a new context with number of |slots| for the function closure.
    }

    pub unsafe fn Generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        // CreateFunctionContext <scope_info_idx> <slots>
        //
        // Creates a new context with number of |slots| for the function closure.
        rt::local!(assembler, Self);
        Self::ctor(assembler, state, bytecode::kCreateFunctionContext, scale);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"CreateFunctionContext".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            2951,
        );
        Self::GenerateImpl(assembler);
    }

    pub unsafe fn GenerateImpl(this: *mut Self) {
        let scope_info_idx =
            InterpreterAssembler::BytecodeOperandConstantPoolIndex(this as *mut InterpreterAssembler, 0);
        let scope_info =
            <CodeAssembler_CheckedNode<Object, true>>::to_TNode_ScopeInfo(&mut CodeAssembler::Cast_T::<Object>(
                this as *mut CodeAssembler,
                InterpreterAssembler::LoadConstantPoolEntry(
                    this as *mut InterpreterAssembler,
                    TNode::<WordT>::new_T::<UintPtrT>(scope_info_idx),
                ),
                rt::EMPTY.as_ptr(),
            ));
        let slots = InterpreterAssembler::BytecodeOperandUImm(this as *mut InterpreterAssembler, 1);
        let context = InterpreterAssembler::GetContext(this as *mut InterpreterAssembler);
        rt::local!(constructor_assembler, ConstructorBuiltinsAssembler);
        ConstructorBuiltinsAssembler::ctor(constructor_assembler, CodeAssembler::state(this as *mut CodeAssembler));
        let _constructor_assembler = rt::guard(constructor_assembler);
        InterpreterAssembler::SetAccumulator(
            this as *mut InterpreterAssembler,
            TNode::<Object>::new_T::<Context>(ConstructorBuiltinsAssembler::FastNewFunctionContext(
                constructor_assembler,
                scope_info,
                slots,
                context,
                FUNCTION_SCOPE,
                context_mode::kNoContextCells,
            )),
        );
        InterpreterAssembler::Dispatch(this as *mut InterpreterAssembler);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { InterpreterAssembler::dtor(this as *mut InterpreterAssembler); }
}

/// CreateFunctionContext <scope_info_idx> <slots>
///
/// Creates a new context with number of |slots| for the function closure.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CreateFunctionContextWithCellsAssembler {
    pub base: InterpreterAssembler,
}

impl rt::Destroy for CreateFunctionContextWithCellsAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut CreateFunctionContextWithCellsAssembler) {
        CreateFunctionContextWithCellsAssembler::dtor(this)
    }
}

impl CreateFunctionContextWithCellsAssembler {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::ctor(this as *mut InterpreterAssembler, state, bytecode, scale);
        // CreateFunctionContext <scope_info_idx> <slots>
        //
        // Creates a new context with number of |slots| for the function closure.
    }

    pub unsafe fn Generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        // CreateFunctionContext <scope_info_idx> <slots>
        //
        // Creates a new context with number of |slots| for the function closure.
        rt::local!(assembler, Self);
        Self::ctor(assembler, state, bytecode::kCreateFunctionContextWithCells, scale);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"CreateFunctionContextWithCells".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            2966,
        );
        Self::GenerateImpl(assembler);
    }

    pub unsafe fn GenerateImpl(this: *mut Self) {
        let scope_info_idx =
            InterpreterAssembler::BytecodeOperandConstantPoolIndex(this as *mut InterpreterAssembler, 0);
        let scope_info =
            <CodeAssembler_CheckedNode<Object, true>>::to_TNode_ScopeInfo(&mut CodeAssembler::Cast_T::<Object>(
                this as *mut CodeAssembler,
                InterpreterAssembler::LoadConstantPoolEntry(
                    this as *mut InterpreterAssembler,
                    TNode::<WordT>::new_T::<UintPtrT>(scope_info_idx),
                ),
                rt::EMPTY.as_ptr(),
            ));
        let slots = InterpreterAssembler::BytecodeOperandUImm(this as *mut InterpreterAssembler, 1);
        let context = InterpreterAssembler::GetContext(this as *mut InterpreterAssembler);
        rt::local!(constructor_assembler, ConstructorBuiltinsAssembler);
        ConstructorBuiltinsAssembler::ctor(constructor_assembler, CodeAssembler::state(this as *mut CodeAssembler));
        let _constructor_assembler = rt::guard(constructor_assembler);
        InterpreterAssembler::SetAccumulator(
            this as *mut InterpreterAssembler,
            TNode::<Object>::new_T::<Context>(ConstructorBuiltinsAssembler::FastNewFunctionContext(
                constructor_assembler,
                scope_info,
                slots,
                context,
                FUNCTION_SCOPE,
                context_mode::kHasContextCells,
            )),
        );
        InterpreterAssembler::Dispatch(this as *mut InterpreterAssembler);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { InterpreterAssembler::dtor(this as *mut InterpreterAssembler); }
}

/// CreateEvalContext <scope_info_idx> <slots>
///
/// Creates a new context with number of |slots| for an eval closure.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CreateEvalContextAssembler {
    pub base: InterpreterAssembler,
}

impl rt::Destroy for CreateEvalContextAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut CreateEvalContextAssembler) { CreateEvalContextAssembler::dtor(this) }
}

impl CreateEvalContextAssembler {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::ctor(this as *mut InterpreterAssembler, state, bytecode, scale);
        // CreateEvalContext <scope_info_idx> <slots>
        //
        // Creates a new context with number of |slots| for an eval closure.
    }

    pub unsafe fn Generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        // CreateEvalContext <scope_info_idx> <slots>
        //
        // Creates a new context with number of |slots| for an eval closure.
        rt::local!(assembler, Self);
        Self::ctor(assembler, state, bytecode::kCreateEvalContext, scale);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"CreateEvalContext".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            2981,
        );
        Self::GenerateImpl(assembler);
    }

    pub unsafe fn GenerateImpl(this: *mut Self) {
        let scope_info_idx =
            InterpreterAssembler::BytecodeOperandConstantPoolIndex(this as *mut InterpreterAssembler, 0);
        let scope_info =
            <CodeAssembler_CheckedNode<Object, true>>::to_TNode_ScopeInfo(&mut CodeAssembler::Cast_T::<Object>(
                this as *mut CodeAssembler,
                InterpreterAssembler::LoadConstantPoolEntry(
                    this as *mut InterpreterAssembler,
                    TNode::<WordT>::new_T::<UintPtrT>(scope_info_idx),
                ),
                rt::EMPTY.as_ptr(),
            ));
        let slots = InterpreterAssembler::BytecodeOperandUImm(this as *mut InterpreterAssembler, 1);
        let context = InterpreterAssembler::GetContext(this as *mut InterpreterAssembler);
        rt::local!(constructor_assembler, ConstructorBuiltinsAssembler);
        ConstructorBuiltinsAssembler::ctor(constructor_assembler, CodeAssembler::state(this as *mut CodeAssembler));
        let _constructor_assembler = rt::guard(constructor_assembler);
        InterpreterAssembler::SetAccumulator(
            this as *mut InterpreterAssembler,
            TNode::<Object>::new_T::<Context>(ConstructorBuiltinsAssembler::FastNewFunctionContext(
                constructor_assembler,
                scope_info,
                slots,
                context,
                EVAL_SCOPE,
                context_mode::kNoContextCells,
            )),
        );
        InterpreterAssembler::Dispatch(this as *mut InterpreterAssembler);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { InterpreterAssembler::dtor(this as *mut InterpreterAssembler); }
}

/// CreateWithContext <register> <scope_info_idx>
///
/// Creates a new context with the ScopeInfo at |scope_info_idx| for a
/// with-statement with the object in |register|.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CreateWithContextAssembler {
    pub base: InterpreterAssembler,
}

impl rt::Destroy for CreateWithContextAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut CreateWithContextAssembler) { CreateWithContextAssembler::dtor(this) }
}

impl CreateWithContextAssembler {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::ctor(this as *mut InterpreterAssembler, state, bytecode, scale);
        // CreateWithContext <register> <scope_info_idx>
        //
        // Creates a new context with the ScopeInfo at |scope_info_idx| for a
        // with-statement with the object in |register|.
    }

    pub unsafe fn Generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        // CreateWithContext <register> <scope_info_idx>
        //
        // Creates a new context with the ScopeInfo at |scope_info_idx| for a
        // with-statement with the object in |register|.
        rt::local!(assembler, Self);
        Self::ctor(assembler, state, bytecode::kCreateWithContext, scale);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"CreateWithContext".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            2996,
        );
        Self::GenerateImpl(assembler);
    }

    pub unsafe fn GenerateImpl(this: *mut Self) {
        let object = InterpreterAssembler::LoadRegisterAtOperandIndex(this as *mut InterpreterAssembler, 0);
        let scope_info =
            <CodeAssembler_CheckedNode<Object, true>>::to_TNode_ScopeInfo(&mut CodeAssembler::Cast_T::<Object>(
                this as *mut CodeAssembler,
                InterpreterAssembler::LoadConstantPoolEntryAtOperandIndex(this as *mut InterpreterAssembler, 1),
                rt::EMPTY.as_ptr(),
            ));
        let context = InterpreterAssembler::GetContext(this as *mut InterpreterAssembler);
        InterpreterAssembler::SetAccumulator(
            this as *mut InterpreterAssembler,
            CodeAssembler::CallRuntime_FunctionId_TNode_Object_TNode_Object_T_1410::<ScopeInfo>(
                this as *mut CodeAssembler,
                Runtime::kPushWithContext,
                TNode::<Object>::new_T::<Context>(context),
                object,
                scope_info,
            ),
        );
        InterpreterAssembler::Dispatch(this as *mut InterpreterAssembler);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { InterpreterAssembler::dtor(this as *mut InterpreterAssembler); }
}

/// CreateMappedArguments
///
/// Creates a new mapped arguments object.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CreateMappedArgumentsAssembler {
    pub base: InterpreterAssembler,
}

impl rt::Destroy for CreateMappedArgumentsAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut CreateMappedArgumentsAssembler) { CreateMappedArgumentsAssembler::dtor(this) }
}

impl CreateMappedArgumentsAssembler {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::ctor(this as *mut InterpreterAssembler, state, bytecode, scale);
        // CreateMappedArguments
        //
        // Creates a new mapped arguments object.
    }

    pub unsafe fn Generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        // CreateMappedArguments
        //
        // Creates a new mapped arguments object.
        rt::local!(assembler, Self);
        Self::ctor(assembler, state, bytecode::kCreateMappedArguments, scale);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"CreateMappedArguments".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            3008,
        );
        Self::GenerateImpl(assembler);
    }

    pub unsafe fn GenerateImpl(this: *mut Self) {
        let closure = InterpreterAssembler::LoadFunctionClosure(this as *mut InterpreterAssembler);
        let context = InterpreterAssembler::GetContext(this as *mut InterpreterAssembler);
        rt::local!(if_duplicate_parameters, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(if_duplicate_parameters, this as *mut CodeAssembler, CodeAssemblerLabel::kDeferred);
        let _if_duplicate_parameters = rt::guard(if_duplicate_parameters);
        rt::local!(if_not_duplicate_parameters, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            if_not_duplicate_parameters,
            this as *mut CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_not_duplicate_parameters = rt::guard(if_not_duplicate_parameters);
        // Check if function has duplicate parameters.
        // TODO(rmcilroy): Remove this check when FastNewSloppyArgumentsStub supports
        // duplicate parameters.
        let shared_info = CodeStubAssembler::LoadObjectField_SharedFunctionInfo(
            this as *mut CodeStubAssembler,
            TNode::<HeapObject>::new_T::<JSFunction>(closure),
            offset_of!(JSFunction, shared_function_info_) as i32,
        );
        let flags = CodeStubAssembler::LoadObjectField_Uint32T(
            this as *mut CodeStubAssembler,
            TNode::<HeapObject>::new_T::<SharedFunctionInfo>(shared_info),
            offset_of!(SharedFunctionInfo, flags_) as i32,
        );
        let has_duplicate_parameters = CodeStubAssembler::internal_IsSetWord32_TNode_Word32T_3401_342b1::<
            { BitField_bool_11_1::base_kMask_6d536 },
        >(
            this as *mut CodeStubAssembler, TNode::<Word32T>::new_T::<Uint32T>(flags)
        );
        CodeAssembler::Branch_TNode_IntegralT(
            this as *mut CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(has_duplicate_parameters),
            if_duplicate_parameters,
            if_not_duplicate_parameters,
            branch_hint::kNone,
        );
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, if_not_duplicate_parameters);
        let result = TNode::<JSObject>::new_T::<JSArgumentsObject>(
            TorqueGeneratedExportedMacrosAssembler::EmitFastNewSloppyArguments(
                &raw mut (*this).base.base.base_TorqueGeneratedExportedMacrosAssembler,
                context,
                closure,
            ),
        );
        InterpreterAssembler::SetAccumulator(
            this as *mut InterpreterAssembler,
            TNode::<Object>::new_T::<JSObject>(result),
        );
        InterpreterAssembler::Dispatch(this as *mut InterpreterAssembler);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, if_duplicate_parameters);
        let result = CodeAssembler::CallRuntime_FunctionId_TNode_Object_T_1410::<JSFunction, Object>(
            this as *mut CodeAssembler,
            Runtime::kNewSloppyArguments,
            TNode::<Object>::new_T::<Context>(context),
            closure,
        );
        InterpreterAssembler::SetAccumulator(this as *mut InterpreterAssembler, result);
        InterpreterAssembler::Dispatch(this as *mut InterpreterAssembler);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { InterpreterAssembler::dtor(this as *mut InterpreterAssembler); }
}

/// CreateUnmappedArguments
///
/// Creates a new unmapped arguments object.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CreateUnmappedArgumentsAssembler {
    pub base: InterpreterAssembler,
}

impl rt::Destroy for CreateUnmappedArgumentsAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut CreateUnmappedArgumentsAssembler) { CreateUnmappedArgumentsAssembler::dtor(this) }
}

impl CreateUnmappedArgumentsAssembler {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::ctor(this as *mut InterpreterAssembler, state, bytecode, scale);
        // CreateUnmappedArguments
        //
        // Creates a new unmapped arguments object.
    }

    pub unsafe fn Generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        // CreateUnmappedArguments
        //
        // Creates a new unmapped arguments object.
        rt::local!(assembler, Self);
        Self::ctor(assembler, state, bytecode::kCreateUnmappedArguments, scale);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"CreateUnmappedArguments".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            3046,
        );
        Self::GenerateImpl(assembler);
    }

    pub unsafe fn GenerateImpl(this: *mut Self) {
        let context = InterpreterAssembler::GetContext(this as *mut InterpreterAssembler);
        let closure = InterpreterAssembler::LoadFunctionClosure(this as *mut InterpreterAssembler);
        rt::local!(builtins_assembler, TorqueGeneratedExportedMacrosAssembler);
        TorqueGeneratedExportedMacrosAssembler::ctor(
            builtins_assembler,
            CodeAssembler::state(this as *mut CodeAssembler),
        );
        let result = TNode::<JSObject>::new_T::<JSArgumentsObject>(
            TorqueGeneratedExportedMacrosAssembler::EmitFastNewStrictArguments(builtins_assembler, context, closure),
        );
        InterpreterAssembler::SetAccumulator(
            this as *mut InterpreterAssembler,
            TNode::<Object>::new_T::<JSObject>(result),
        );
        InterpreterAssembler::Dispatch(this as *mut InterpreterAssembler);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { InterpreterAssembler::dtor(this as *mut InterpreterAssembler); }
}

/// CreateRestParameter
///
/// Creates a new rest parameter array.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CreateRestParameterAssembler {
    pub base: InterpreterAssembler,
}

impl rt::Destroy for CreateRestParameterAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut CreateRestParameterAssembler) { CreateRestParameterAssembler::dtor(this) }
}

impl CreateRestParameterAssembler {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::ctor(this as *mut InterpreterAssembler, state, bytecode, scale);
        // CreateRestParameter
        //
        // Creates a new rest parameter array.
    }

    pub unsafe fn Generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        // CreateRestParameter
        //
        // Creates a new rest parameter array.
        rt::local!(assembler, Self);
        Self::ctor(assembler, state, bytecode::kCreateRestParameter, scale);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"CreateRestParameter".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            3059,
        );
        Self::GenerateImpl(assembler);
    }

    pub unsafe fn GenerateImpl(this: *mut Self) {
        let closure = InterpreterAssembler::LoadFunctionClosure(this as *mut InterpreterAssembler);
        let context = InterpreterAssembler::GetContext(this as *mut InterpreterAssembler);
        rt::local!(builtins_assembler, TorqueGeneratedExportedMacrosAssembler);
        TorqueGeneratedExportedMacrosAssembler::ctor(
            builtins_assembler,
            CodeAssembler::state(this as *mut CodeAssembler),
        );
        let result = TNode::<JSObject>::new_T::<JSArray>(
            TorqueGeneratedExportedMacrosAssembler::EmitFastNewRestArguments(builtins_assembler, context, closure),
        );
        InterpreterAssembler::SetAccumulator(
            this as *mut InterpreterAssembler,
            TNode::<Object>::new_T::<JSObject>(result),
        );
        InterpreterAssembler::Dispatch(this as *mut InterpreterAssembler);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { InterpreterAssembler::dtor(this as *mut InterpreterAssembler); }
}

/// SetPendingMessage
///
/// Sets the pending message to the value in the accumulator, and returns the
/// previous pending message in the accumulator.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SetPendingMessageAssembler {
    pub base: InterpreterAssembler,
}

impl rt::Destroy for SetPendingMessageAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut SetPendingMessageAssembler) { SetPendingMessageAssembler::dtor(this) }
}

impl SetPendingMessageAssembler {
    pub unsafe fn Generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        // SetPendingMessage
        //
        // Sets the pending message to the value in the accumulator, and returns the
        // previous pending message in the accumulator.
        rt::local!(assembler, Self);
        Self::ctor(assembler, state, bytecode::kSetPendingMessage, scale);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"SetPendingMessage".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            3073,
        );
        Self::GenerateImpl(assembler);
    }

    pub unsafe fn GenerateImpl(this: *mut Self) {
        let previous_message = TNode::<HeapObject>::new_T::<internal_Union_e13b5<TheHole, JSMessageObject>>(
            CodeStubAssembler::GetPendingMessage(this as *mut CodeStubAssembler),
        );
        CodeStubAssembler::SetPendingMessage(this as *mut CodeStubAssembler, <CodeAssembler_CheckedNode<Object, true>>::to_TNode_Union_TheHole_JSMessageObject_Union_TheHole_JSMessageObject(&mut CodeAssembler::Cast_T::<Object>(this as *mut CodeAssembler, InterpreterAssembler::GetAccumulator(this as *mut InterpreterAssembler), rt::EMPTY.as_ptr())));
        InterpreterAssembler::SetAccumulator(
            this as *mut InterpreterAssembler,
            TNode::<Object>::new_T::<HeapObject>(previous_message),
        );
        InterpreterAssembler::Dispatch(this as *mut InterpreterAssembler);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::ctor(this as *mut InterpreterAssembler, state, bytecode, scale);
        // SetPendingMessage
        //
        // Sets the pending message to the value in the accumulator, and returns the
        // previous pending message in the accumulator.
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { InterpreterAssembler::dtor(this as *mut InterpreterAssembler); }
}

/// Throw
///
/// Throws the exception in the accumulator.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThrowAssembler {
    pub base: InterpreterAssembler,
}

impl rt::Destroy for ThrowAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ThrowAssembler) { ThrowAssembler::dtor(this) }
}

impl ThrowAssembler {
    pub unsafe fn Generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        // Throw
        //
        // Throws the exception in the accumulator.
        rt::local!(assembler, Self);
        Self::ctor(assembler, state, bytecode::kThrow, scale);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"Throw".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            3083,
        );
        Self::GenerateImpl(assembler);
    }

    pub unsafe fn GenerateImpl(this: *mut Self) {
        let exception = InterpreterAssembler::GetAccumulator(this as *mut InterpreterAssembler);
        let context = InterpreterAssembler::GetContext(this as *mut InterpreterAssembler);
        CodeAssembler::CallRuntime_FunctionId_TNode_Object_TNode_Object_1410::<Object>(
            this as *mut CodeAssembler,
            Runtime::kThrow,
            TNode::<Object>::new_T::<Context>(context),
            exception,
        );
        // We shouldn't ever return from a throw.
        InterpreterAssembler::Abort(this as *mut InterpreterAssembler, abort_reason::kUnexpectedReturnFromThrow);
        CodeAssembler::Unreachable(this as *mut CodeAssembler);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::ctor(this as *mut InterpreterAssembler, state, bytecode, scale);
        // Throw
        //
        // Throws the exception in the accumulator.
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { InterpreterAssembler::dtor(this as *mut InterpreterAssembler); }
}

/// ReThrow
///
/// Re-throws the exception in the accumulator.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ReThrowAssembler {
    pub base: InterpreterAssembler,
}

impl rt::Destroy for ReThrowAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ReThrowAssembler) { ReThrowAssembler::dtor(this) }
}

impl ReThrowAssembler {
    pub unsafe fn Generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        // ReThrow
        //
        // Re-throws the exception in the accumulator.
        rt::local!(assembler, Self);
        Self::ctor(assembler, state, bytecode::kReThrow, scale);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"ReThrow".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            3095,
        );
        Self::GenerateImpl(assembler);
    }

    pub unsafe fn GenerateImpl(this: *mut Self) {
        let exception = InterpreterAssembler::GetAccumulator(this as *mut InterpreterAssembler);
        let context = InterpreterAssembler::GetContext(this as *mut InterpreterAssembler);
        CodeAssembler::CallRuntime_FunctionId_TNode_Object_TNode_Object_1410::<Object>(
            this as *mut CodeAssembler,
            Runtime::kReThrow,
            TNode::<Object>::new_T::<Context>(context),
            exception,
        );
        // We shouldn't ever return from a throw.
        InterpreterAssembler::Abort(this as *mut InterpreterAssembler, abort_reason::kUnexpectedReturnFromThrow);
        CodeAssembler::Unreachable(this as *mut CodeAssembler);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::ctor(this as *mut InterpreterAssembler, state, bytecode, scale);
        // ReThrow
        //
        // Re-throws the exception in the accumulator.
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { InterpreterAssembler::dtor(this as *mut InterpreterAssembler); }
}

/// Abort <abort_reason>
///
/// Aborts execution (via a call to the runtime function).
#[repr(C)]
#[derive(Clone, Copy)]
pub struct AbortAssembler {
    pub base: InterpreterAssembler,
}

impl rt::Destroy for AbortAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut AbortAssembler) { AbortAssembler::dtor(this) }
}

impl AbortAssembler {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::ctor(this as *mut InterpreterAssembler, state, bytecode, scale);
        // Abort <abort_reason>
        //
        // Aborts execution (via a call to the runtime function).
    }

    pub unsafe fn Generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        // Abort <abort_reason>
        //
        // Aborts execution (via a call to the runtime function).
        rt::local!(assembler, Self);
        Self::ctor(assembler, state, bytecode::kAbort, scale);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"Abort".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            3107,
        );
        Self::GenerateImpl(assembler);
    }

    pub unsafe fn GenerateImpl(this: *mut Self) {
        let reason = InterpreterAssembler::BytecodeOperandAbortReason(this as *mut InterpreterAssembler, 0);
        CodeAssembler::CallRuntime_FunctionId_TNode_Object_T_1410::<Smi, Object>(
            this as *mut CodeAssembler,
            Runtime::kAbort,
            TNode::<Object>::new_T::<Smi>(CodeStubAssembler::NoContextConstant(this as *mut CodeStubAssembler)),
            CodeStubAssembler::SmiFromUint32(this as *mut CodeStubAssembler, reason),
        );
        CodeAssembler::Unreachable(this as *mut CodeAssembler);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { InterpreterAssembler::dtor(this as *mut InterpreterAssembler); }
}

/// Return
///
/// Return the value in the accumulator.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ReturnAssembler {
    pub base: InterpreterAssembler,
}

impl rt::Destroy for ReturnAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ReturnAssembler) { ReturnAssembler::dtor(this) }
}

impl ReturnAssembler {
    pub unsafe fn Generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        // Return
        //
        // Return the value in the accumulator.
        rt::local!(assembler, Self);
        Self::ctor(assembler, state, bytecode::kReturn, scale);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"Return".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            3116,
        );
        Self::GenerateImpl(assembler);
    }

    pub unsafe fn GenerateImpl(this: *mut Self) {
        let accumulator = InterpreterAssembler::GetAccumulator(this as *mut InterpreterAssembler);
        CodeAssembler::Return_TNode_Object(this as *mut CodeAssembler, accumulator);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::ctor(this as *mut InterpreterAssembler, state, bytecode, scale);
        // Return
        //
        // Return the value in the accumulator.
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { InterpreterAssembler::dtor(this as *mut InterpreterAssembler); }
}

/// ThrowReferenceErrorIfTdzHole <variable_name>
///
/// Throws an exception if the value in the accumulator is TdzHole.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThrowReferenceErrorIfTdzHoleAssembler {
    pub base: InterpreterAssembler,
}

impl rt::Destroy for ThrowReferenceErrorIfTdzHoleAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ThrowReferenceErrorIfTdzHoleAssembler) {
        ThrowReferenceErrorIfTdzHoleAssembler::dtor(this)
    }
}

impl ThrowReferenceErrorIfTdzHoleAssembler {
    pub unsafe fn Generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        // ThrowReferenceErrorIfTdzHole <variable_name>
        //
        // Throws an exception if the value in the accumulator is TdzHole.
        rt::local!(assembler, Self);
        Self::ctor(assembler, state, bytecode::kThrowReferenceErrorIfTdzHole, scale);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"ThrowReferenceErrorIfTdzHole".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            3124,
        );
        Self::GenerateImpl(assembler);
    }

    pub unsafe fn GenerateImpl(this: *mut Self) {
        let value = InterpreterAssembler::GetAccumulator(this as *mut InterpreterAssembler);
        rt::local!(throw_error, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(throw_error, this as *mut CodeAssembler, CodeAssemblerLabel::kDeferred);
        let _throw_error = rt::guard(throw_error);
        CodeAssembler::GotoIf(
            this as *mut CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::TaggedEqual(
                this as *mut CodeStubAssembler,
                TNode::<Union_Smi_Object_aab6>::new_T::<Object>(value),
                TNode::<Union_Smi_Object_aab6>::new_T::<ReadOnly<TdzHole>>(CodeStubAssembler::TdzHoleConstant(
                    this as *mut CodeStubAssembler,
                )),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_7bd1d.p() }),
            )),
            throw_error,
            goto_hint::kNone,
        );
        InterpreterAssembler::Dispatch(this as *mut InterpreterAssembler);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, throw_error);
        let name = <CodeAssembler_CheckedNode<Object, true>>::to_TNode_Name(&mut CodeAssembler::Cast_T::<Object>(
            this as *mut CodeAssembler,
            InterpreterAssembler::LoadConstantPoolEntryAtOperandIndex(this as *mut InterpreterAssembler, 0),
            rt::EMPTY.as_ptr(),
        ));
        CodeAssembler::CallRuntime_FunctionId_TNode_Object_T_1410::<Name, Object>(
            this as *mut CodeAssembler,
            Runtime::kThrowAccessedUninitializedVariable,
            TNode::<Object>::new_T::<Context>(InterpreterAssembler::GetContext(this as *mut InterpreterAssembler)),
            name,
        );
        // We shouldn't ever return from a throw.
        InterpreterAssembler::Abort(this as *mut InterpreterAssembler, abort_reason::kUnexpectedReturnFromThrow);
        CodeAssembler::Unreachable(this as *mut CodeAssembler);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::ctor(this as *mut InterpreterAssembler, state, bytecode, scale);
        // ThrowReferenceErrorIfTdzHole <variable_name>
        //
        // Throws an exception if the value in the accumulator is TdzHole.
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { InterpreterAssembler::dtor(this as *mut InterpreterAssembler); }
}

/// ThrowSuperNotCalledIfTdzHole
///
/// Throws an exception if the value in the accumulator is TdzHole.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThrowSuperNotCalledIfTdzHoleAssembler {
    pub base: InterpreterAssembler,
}

impl rt::Destroy for ThrowSuperNotCalledIfTdzHoleAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ThrowSuperNotCalledIfTdzHoleAssembler) {
        ThrowSuperNotCalledIfTdzHoleAssembler::dtor(this)
    }
}

impl ThrowSuperNotCalledIfTdzHoleAssembler {
    pub unsafe fn Generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        // ThrowSuperNotCalledIfTdzHole
        //
        // Throws an exception if the value in the accumulator is TdzHole.
        rt::local!(assembler, Self);
        Self::ctor(assembler, state, bytecode::kThrowSuperNotCalledIfTdzHole, scale);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"ThrowSuperNotCalledIfTdzHole".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            3148,
        );
        Self::GenerateImpl(assembler);
    }

    pub unsafe fn GenerateImpl(this: *mut Self) {
        let value = InterpreterAssembler::GetAccumulator(this as *mut InterpreterAssembler);
        rt::local!(throw_error, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(throw_error, this as *mut CodeAssembler, CodeAssemblerLabel::kDeferred);
        let _throw_error = rt::guard(throw_error);
        CodeAssembler::GotoIf(
            this as *mut CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::TaggedEqual(
                this as *mut CodeStubAssembler,
                TNode::<Union_Smi_Object_aab6>::new_T::<Object>(value),
                TNode::<Union_Smi_Object_aab6>::new_T::<ReadOnly<TdzHole>>(CodeStubAssembler::TdzHoleConstant(
                    this as *mut CodeStubAssembler,
                )),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_10e6a.p() }),
            )),
            throw_error,
            goto_hint::kNone,
        );
        InterpreterAssembler::Dispatch(this as *mut InterpreterAssembler);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, throw_error);
        CodeAssembler::CallRuntime::<Object>(
            this as *mut CodeAssembler,
            Runtime::kThrowSuperNotCalled,
            TNode::<Object>::new_T::<Context>(InterpreterAssembler::GetContext(this as *mut InterpreterAssembler)),
        );
        // We shouldn't ever return from a throw.
        InterpreterAssembler::Abort(this as *mut InterpreterAssembler, abort_reason::kUnexpectedReturnFromThrow);
        CodeAssembler::Unreachable(this as *mut CodeAssembler);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::ctor(this as *mut InterpreterAssembler, state, bytecode, scale);
        // ThrowSuperNotCalledIfTdzHole
        //
        // Throws an exception if the value in the accumulator is TdzHole.
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { InterpreterAssembler::dtor(this as *mut InterpreterAssembler); }
}

/// ThrowSuperAlreadyCalledIfNotTdzHole
///
/// Throws SuperAlreadyCalled exception if the value in the accumulator is not
/// TdzHole.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThrowSuperAlreadyCalledIfNotTdzHoleAssembler {
    pub base: InterpreterAssembler,
}

impl rt::Destroy for ThrowSuperAlreadyCalledIfNotTdzHoleAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ThrowSuperAlreadyCalledIfNotTdzHoleAssembler) {
        ThrowSuperAlreadyCalledIfNotTdzHoleAssembler::dtor(this)
    }
}

impl ThrowSuperAlreadyCalledIfNotTdzHoleAssembler {
    pub unsafe fn Generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        // ThrowSuperAlreadyCalledIfNotTdzHole
        //
        // Throws SuperAlreadyCalled exception if the value in the accumulator is not
        // TdzHole.
        rt::local!(assembler, Self);
        Self::ctor(assembler, state, bytecode::kThrowSuperAlreadyCalledIfNotTdzHole, scale);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"ThrowSuperAlreadyCalledIfNotTdzHole".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            3171,
        );
        Self::GenerateImpl(assembler);
    }

    pub unsafe fn GenerateImpl(this: *mut Self) {
        let value = InterpreterAssembler::GetAccumulator(this as *mut InterpreterAssembler);
        rt::local!(throw_error, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(throw_error, this as *mut CodeAssembler, CodeAssemblerLabel::kDeferred);
        let _throw_error = rt::guard(throw_error);
        CodeAssembler::GotoIf(
            this as *mut CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::TaggedNotEqual(
                this as *mut CodeStubAssembler,
                TNode::<Union_Smi_Object_aab6>::new_T::<Object>(value),
                TNode::<Union_Smi_Object_aab6>::new_T::<ReadOnly<TdzHole>>(CodeStubAssembler::TdzHoleConstant(
                    this as *mut CodeStubAssembler,
                )),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_b93cc.p() }),
            )),
            throw_error,
            goto_hint::kNone,
        );
        InterpreterAssembler::Dispatch(this as *mut InterpreterAssembler);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, throw_error);
        CodeAssembler::CallRuntime::<Object>(
            this as *mut CodeAssembler,
            Runtime::kThrowSuperAlreadyCalledError,
            TNode::<Object>::new_T::<Context>(InterpreterAssembler::GetContext(this as *mut InterpreterAssembler)),
        );
        // We shouldn't ever return from a throw.
        InterpreterAssembler::Abort(this as *mut InterpreterAssembler, abort_reason::kUnexpectedReturnFromThrow);
        CodeAssembler::Unreachable(this as *mut CodeAssembler);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::ctor(this as *mut InterpreterAssembler, state, bytecode, scale);
        // ThrowSuperAlreadyCalledIfNotTdzHole
        //
        // Throws SuperAlreadyCalled exception if the value in the accumulator is not
        // TdzHole.
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { InterpreterAssembler::dtor(this as *mut InterpreterAssembler); }
}

/// ThrowIfNotSuperConstructor <constructor>
///
/// Throws an exception if the value in |constructor| is not in fact a
/// constructor.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThrowIfNotSuperConstructorAssembler {
    pub base: InterpreterAssembler,
}

impl rt::Destroy for ThrowIfNotSuperConstructorAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ThrowIfNotSuperConstructorAssembler) {
        ThrowIfNotSuperConstructorAssembler::dtor(this)
    }
}

impl ThrowIfNotSuperConstructorAssembler {
    pub unsafe fn Generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        // ThrowIfNotSuperConstructor <constructor>
        //
        // Throws an exception if the value in |constructor| is not in fact a
        // constructor.
        rt::local!(assembler, Self);
        Self::ctor(assembler, state, bytecode::kThrowIfNotSuperConstructor, scale);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"ThrowIfNotSuperConstructor".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            3194,
        );
        Self::GenerateImpl(assembler);
    }

    pub unsafe fn GenerateImpl(this: *mut Self) {
        let constructor =
            <CodeAssembler_CheckedNode<Object, true>>::to_TNode_HeapObject(&mut CodeAssembler::Cast_T::<Object>(
                this as *mut CodeAssembler,
                InterpreterAssembler::LoadRegisterAtOperandIndex(this as *mut InterpreterAssembler, 0),
                rt::EMPTY.as_ptr(),
            ));
        let context = InterpreterAssembler::GetContext(this as *mut InterpreterAssembler);
        rt::local!(is_not_constructor, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(is_not_constructor, this as *mut CodeAssembler, CodeAssemblerLabel::kDeferred);
        let _is_not_constructor = rt::guard(is_not_constructor);
        let constructor_map = CodeStubAssembler::LoadMap(this as *mut CodeStubAssembler, constructor);
        CodeAssembler::GotoIfNot(
            this as *mut CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::IsConstructorMap(
                this as *mut CodeStubAssembler,
                constructor_map,
            )),
            is_not_constructor,
            goto_hint::kNone,
        );
        InterpreterAssembler::Dispatch(this as *mut InterpreterAssembler);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, is_not_constructor);
        let function = InterpreterAssembler::LoadFunctionClosure(this as *mut InterpreterAssembler);
        CodeAssembler::CallRuntime_FunctionId_TNode_Object_T_T_1410::<HeapObject, JSFunction, Object>(
            this as *mut CodeAssembler,
            Runtime::kThrowNotSuperConstructor,
            TNode::<Object>::new_T::<Context>(context),
            constructor,
            function,
        );
        // We shouldn't ever return from a throw.
        InterpreterAssembler::Abort(this as *mut InterpreterAssembler, abort_reason::kUnexpectedReturnFromThrow);
        CodeAssembler::Unreachable(this as *mut CodeAssembler);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::ctor(this as *mut InterpreterAssembler, state, bytecode, scale);
        // ThrowIfNotSuperConstructor <constructor>
        //
        // Throws an exception if the value in |constructor| is not in fact a
        // constructor.
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { InterpreterAssembler::dtor(this as *mut InterpreterAssembler); }
}

/// FindNonDefaultConstructorOrConstruct <this_function> <new_target> <output>
///
/// Walks the prototype chain from <this_function>'s super ctor until we see a
/// non-default ctor. If the walk ends at a default base ctor, creates an
/// instance and stores it in <output[1]> and stores true into output[0].
/// Otherwise, stores the first non-default ctor into <output[1]> and false into
/// <output[0]>.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FindNonDefaultConstructorOrConstructAssembler {
    pub base: InterpreterAssembler,
}

impl rt::Destroy for FindNonDefaultConstructorOrConstructAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut FindNonDefaultConstructorOrConstructAssembler) {
        FindNonDefaultConstructorOrConstructAssembler::dtor(this)
    }
}

impl FindNonDefaultConstructorOrConstructAssembler {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::ctor(this as *mut InterpreterAssembler, state, bytecode, scale);
        // FindNonDefaultConstructorOrConstruct <this_function> <new_target> <output>
        //
        // Walks the prototype chain from <this_function>'s super ctor until we see a
        // non-default ctor. If the walk ends at a default base ctor, creates an
        // instance and stores it in <output[1]> and stores true into output[0].
        // Otherwise, stores the first non-default ctor into <output[1]> and false into
        // <output[0]>.
    }

    pub unsafe fn Generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        // FindNonDefaultConstructorOrConstruct <this_function> <new_target> <output>
        //
        // Walks the prototype chain from <this_function>'s super ctor until we see a
        // non-default ctor. If the walk ends at a default base ctor, creates an
        // instance and stores it in <output[1]> and stores true into output[0].
        // Otherwise, stores the first non-default ctor into <output[1]> and false into
        // <output[0]>.
        rt::local!(assembler, Self);
        Self::ctor(assembler, state, bytecode::kFindNonDefaultConstructorOrConstruct, scale);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"FindNonDefaultConstructorOrConstruct".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            3221,
        );
        Self::GenerateImpl(assembler);
    }

    pub unsafe fn GenerateImpl(this: *mut Self) {
        let context = InterpreterAssembler::GetContext(this as *mut InterpreterAssembler);
        rt::local!(constructor, TypedCodeAssemblerVariable<Object>);
        TypedCodeAssemblerVariable::<Object>::ctor::<{ PhiMachineRepresentationOf_Object }>(
            constructor,
            this as *mut CodeAssembler,
        );
        let _constructor = rt::guard(constructor);
        rt::local!(found_default_base_ctor, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor_CodeAssemblerVariable_ptr(
            found_default_base_ctor,
            this as *mut CodeAssembler,
            constructor as *mut CodeAssemblerVariable,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _found_default_base_ctor = rt::guard(found_default_base_ctor);
        rt::local!(found_something_else, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor_CodeAssemblerVariable_ptr(
            found_something_else,
            this as *mut CodeAssembler,
            constructor as *mut CodeAssemblerVariable,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _found_something_else = rt::guard(found_something_else);
        let this_function =
            <CodeAssembler_CheckedNode<Object, true>>::to_TNode_JSFunction(&mut CodeAssembler::Cast_T::<Object>(
                this as *mut CodeAssembler,
                InterpreterAssembler::LoadRegisterAtOperandIndex(this as *mut InterpreterAssembler, 0),
                rt::EMPTY.as_ptr(),
            ));
        CodeStubAssembler::FindNonDefaultConstructor(
            this as *mut CodeStubAssembler,
            this_function,
            constructor,
            found_default_base_ctor,
            found_something_else,
        );
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, found_default_base_ctor);
        // Create an object directly, without calling the default base ctor.
        let new_target = InterpreterAssembler::LoadRegisterAtOperandIndex(this as *mut InterpreterAssembler, 1);
        let instance = CodeAssembler::CallBuiltin_Builtin_TNode_Object_T_T_1449::<Object, Object, Object>(
            this as *mut CodeAssembler,
            builtin::FastNewObject,
            TNode::<Object>::new_T::<Context>(context),
            TypedCodeAssemblerVariable::<Object>::value(constructor),
            new_target,
        );
        InterpreterAssembler::StoreRegisterPairAtOperandIndex(
            this as *mut InterpreterAssembler,
            TNode::<Object>::new_T::<ReadOnly<True>>(CodeStubAssembler::TrueConstant(this as *mut CodeStubAssembler)),
            instance,
            2,
        );
        InterpreterAssembler::Dispatch(this as *mut InterpreterAssembler);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, found_something_else);
        // Not a base ctor (or bailed out).
        InterpreterAssembler::StoreRegisterPairAtOperandIndex(
            this as *mut InterpreterAssembler,
            TNode::<Object>::new_T::<ReadOnly<False>>(CodeStubAssembler::FalseConstant(this as *mut CodeStubAssembler)),
            TypedCodeAssemblerVariable::<Object>::value(constructor),
            2,
        );
        InterpreterAssembler::Dispatch(this as *mut InterpreterAssembler);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { InterpreterAssembler::dtor(this as *mut InterpreterAssembler); }
}

/// Debugger
///
/// Call runtime to handle debugger statement.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DebuggerAssembler {
    pub base: InterpreterAssembler,
}

impl rt::Destroy for DebuggerAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut DebuggerAssembler) { DebuggerAssembler::dtor(this) }
}

impl DebuggerAssembler {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::ctor(this as *mut InterpreterAssembler, state, bytecode, scale);
        // Debugger
        //
        // Call runtime to handle debugger statement.
    }

    pub unsafe fn Generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        // Debugger
        //
        // Call runtime to handle debugger statement.
        rt::local!(assembler, Self);
        Self::ctor(assembler, state, bytecode::kDebugger, scale);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"Debugger".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            3254,
        );
        Self::GenerateImpl(assembler);
    }

    pub unsafe fn GenerateImpl(this: *mut Self) {
        let context = InterpreterAssembler::GetContext(this as *mut InterpreterAssembler);
        let result = CodeAssembler::CallRuntime::<Object>(
            this as *mut CodeAssembler,
            Runtime::kHandleDebuggerStatement,
            TNode::<Object>::new_T::<Context>(context),
        );
        InterpreterAssembler::ClobberAccumulator(this as *mut InterpreterAssembler, result);
        InterpreterAssembler::Dispatch(this as *mut InterpreterAssembler);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { InterpreterAssembler::dtor(this as *mut InterpreterAssembler); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DebugBreak0Assembler {
    pub base: InterpreterAssembler,
}

impl rt::Destroy for DebugBreak0Assembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut DebugBreak0Assembler) { DebugBreak0Assembler::dtor(this) }
}

impl DebugBreak0Assembler {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::ctor(this as *mut InterpreterAssembler, state, bytecode, scale);
    }

    pub unsafe fn Generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        rt::local!(assembler, Self);
        Self::ctor(assembler, state, bytecode::kDebugBreak0, scale);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"DebugBreak0".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            3276,
        );
        Self::GenerateImpl(assembler);
    }

    pub unsafe fn GenerateImpl(this: *mut Self) {
        let context = InterpreterAssembler::GetContext(this as *mut InterpreterAssembler);
        let accumulator = InterpreterAssembler::GetAccumulator(this as *mut InterpreterAssembler);
        let result_pair = CodeAssembler::CallRuntime_FunctionId_TNode_Object_TNode_Object_1410::<PairT<Object, Smi>>(
            this as *mut CodeAssembler,
            Runtime::kDebugBreakOnBytecode,
            TNode::<Object>::new_T::<Context>(context),
            accumulator,
        );
        let return_value = CodeAssembler::Projection::<Object, Smi, Object, 0>(this as *mut CodeAssembler, result_pair);
        let original_bytecode = CodeStubAssembler::SmiUntag(
            this as *mut CodeStubAssembler,
            CodeAssembler::Projection::<Object, Smi, Smi, 1>(this as *mut CodeAssembler, result_pair),
        );
        InterpreterAssembler::SetAccumulator(this as *mut InterpreterAssembler, return_value);
        InterpreterAssembler::DispatchToBytecodeWithOptionalStarLookahead(
            this as *mut InterpreterAssembler,
            TNode::<WordT>::new_T::<IntPtrT>(original_bytecode),
        );
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { InterpreterAssembler::dtor(this as *mut InterpreterAssembler); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DebugBreak1Assembler {
    pub base: InterpreterAssembler,
}

impl rt::Destroy for DebugBreak1Assembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut DebugBreak1Assembler) { DebugBreak1Assembler::dtor(this) }
}

impl DebugBreak1Assembler {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::ctor(this as *mut InterpreterAssembler, state, bytecode, scale);
    }

    pub unsafe fn Generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        rt::local!(assembler, Self);
        Self::ctor(assembler, state, bytecode::kDebugBreak1, scale);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"DebugBreak1".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            3276,
        );
        Self::GenerateImpl(assembler);
    }

    pub unsafe fn GenerateImpl(this: *mut Self) {
        let context = InterpreterAssembler::GetContext(this as *mut InterpreterAssembler);
        let accumulator = InterpreterAssembler::GetAccumulator(this as *mut InterpreterAssembler);
        let result_pair = CodeAssembler::CallRuntime_FunctionId_TNode_Object_TNode_Object_1410::<PairT<Object, Smi>>(
            this as *mut CodeAssembler,
            Runtime::kDebugBreakOnBytecode,
            TNode::<Object>::new_T::<Context>(context),
            accumulator,
        );
        let return_value = CodeAssembler::Projection::<Object, Smi, Object, 0>(this as *mut CodeAssembler, result_pair);
        let original_bytecode = CodeStubAssembler::SmiUntag(
            this as *mut CodeStubAssembler,
            CodeAssembler::Projection::<Object, Smi, Smi, 1>(this as *mut CodeAssembler, result_pair),
        );
        InterpreterAssembler::SetAccumulator(this as *mut InterpreterAssembler, return_value);
        InterpreterAssembler::DispatchToBytecodeWithOptionalStarLookahead(
            this as *mut InterpreterAssembler,
            TNode::<WordT>::new_T::<IntPtrT>(original_bytecode),
        );
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { InterpreterAssembler::dtor(this as *mut InterpreterAssembler); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DebugBreak2Assembler {
    pub base: InterpreterAssembler,
}

impl rt::Destroy for DebugBreak2Assembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut DebugBreak2Assembler) { DebugBreak2Assembler::dtor(this) }
}

impl DebugBreak2Assembler {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::ctor(this as *mut InterpreterAssembler, state, bytecode, scale);
    }

    pub unsafe fn Generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        rt::local!(assembler, Self);
        Self::ctor(assembler, state, bytecode::kDebugBreak2, scale);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"DebugBreak2".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            3276,
        );
        Self::GenerateImpl(assembler);
    }

    pub unsafe fn GenerateImpl(this: *mut Self) {
        let context = InterpreterAssembler::GetContext(this as *mut InterpreterAssembler);
        let accumulator = InterpreterAssembler::GetAccumulator(this as *mut InterpreterAssembler);
        let result_pair = CodeAssembler::CallRuntime_FunctionId_TNode_Object_TNode_Object_1410::<PairT<Object, Smi>>(
            this as *mut CodeAssembler,
            Runtime::kDebugBreakOnBytecode,
            TNode::<Object>::new_T::<Context>(context),
            accumulator,
        );
        let return_value = CodeAssembler::Projection::<Object, Smi, Object, 0>(this as *mut CodeAssembler, result_pair);
        let original_bytecode = CodeStubAssembler::SmiUntag(
            this as *mut CodeStubAssembler,
            CodeAssembler::Projection::<Object, Smi, Smi, 1>(this as *mut CodeAssembler, result_pair),
        );
        InterpreterAssembler::SetAccumulator(this as *mut InterpreterAssembler, return_value);
        InterpreterAssembler::DispatchToBytecodeWithOptionalStarLookahead(
            this as *mut InterpreterAssembler,
            TNode::<WordT>::new_T::<IntPtrT>(original_bytecode),
        );
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { InterpreterAssembler::dtor(this as *mut InterpreterAssembler); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DebugBreak3Assembler {
    pub base: InterpreterAssembler,
}

impl rt::Destroy for DebugBreak3Assembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut DebugBreak3Assembler) { DebugBreak3Assembler::dtor(this) }
}

impl DebugBreak3Assembler {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::ctor(this as *mut InterpreterAssembler, state, bytecode, scale);
    }

    pub unsafe fn Generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        rt::local!(assembler, Self);
        Self::ctor(assembler, state, bytecode::kDebugBreak3, scale);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"DebugBreak3".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            3276,
        );
        Self::GenerateImpl(assembler);
    }

    pub unsafe fn GenerateImpl(this: *mut Self) {
        let context = InterpreterAssembler::GetContext(this as *mut InterpreterAssembler);
        let accumulator = InterpreterAssembler::GetAccumulator(this as *mut InterpreterAssembler);
        let result_pair = CodeAssembler::CallRuntime_FunctionId_TNode_Object_TNode_Object_1410::<PairT<Object, Smi>>(
            this as *mut CodeAssembler,
            Runtime::kDebugBreakOnBytecode,
            TNode::<Object>::new_T::<Context>(context),
            accumulator,
        );
        let return_value = CodeAssembler::Projection::<Object, Smi, Object, 0>(this as *mut CodeAssembler, result_pair);
        let original_bytecode = CodeStubAssembler::SmiUntag(
            this as *mut CodeStubAssembler,
            CodeAssembler::Projection::<Object, Smi, Smi, 1>(this as *mut CodeAssembler, result_pair),
        );
        InterpreterAssembler::SetAccumulator(this as *mut InterpreterAssembler, return_value);
        InterpreterAssembler::DispatchToBytecodeWithOptionalStarLookahead(
            this as *mut InterpreterAssembler,
            TNode::<WordT>::new_T::<IntPtrT>(original_bytecode),
        );
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { InterpreterAssembler::dtor(this as *mut InterpreterAssembler); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DebugBreak4Assembler {
    pub base: InterpreterAssembler,
}

impl rt::Destroy for DebugBreak4Assembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut DebugBreak4Assembler) { DebugBreak4Assembler::dtor(this) }
}

impl DebugBreak4Assembler {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::ctor(this as *mut InterpreterAssembler, state, bytecode, scale);
    }

    pub unsafe fn Generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        rt::local!(assembler, Self);
        Self::ctor(assembler, state, bytecode::kDebugBreak4, scale);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"DebugBreak4".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            3276,
        );
        Self::GenerateImpl(assembler);
    }

    pub unsafe fn GenerateImpl(this: *mut Self) {
        let context = InterpreterAssembler::GetContext(this as *mut InterpreterAssembler);
        let accumulator = InterpreterAssembler::GetAccumulator(this as *mut InterpreterAssembler);
        let result_pair = CodeAssembler::CallRuntime_FunctionId_TNode_Object_TNode_Object_1410::<PairT<Object, Smi>>(
            this as *mut CodeAssembler,
            Runtime::kDebugBreakOnBytecode,
            TNode::<Object>::new_T::<Context>(context),
            accumulator,
        );
        let return_value = CodeAssembler::Projection::<Object, Smi, Object, 0>(this as *mut CodeAssembler, result_pair);
        let original_bytecode = CodeStubAssembler::SmiUntag(
            this as *mut CodeStubAssembler,
            CodeAssembler::Projection::<Object, Smi, Smi, 1>(this as *mut CodeAssembler, result_pair),
        );
        InterpreterAssembler::SetAccumulator(this as *mut InterpreterAssembler, return_value);
        InterpreterAssembler::DispatchToBytecodeWithOptionalStarLookahead(
            this as *mut InterpreterAssembler,
            TNode::<WordT>::new_T::<IntPtrT>(original_bytecode),
        );
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { InterpreterAssembler::dtor(this as *mut InterpreterAssembler); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DebugBreak5Assembler {
    pub base: InterpreterAssembler,
}

impl rt::Destroy for DebugBreak5Assembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut DebugBreak5Assembler) { DebugBreak5Assembler::dtor(this) }
}

impl DebugBreak5Assembler {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::ctor(this as *mut InterpreterAssembler, state, bytecode, scale);
    }

    pub unsafe fn Generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        rt::local!(assembler, Self);
        Self::ctor(assembler, state, bytecode::kDebugBreak5, scale);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"DebugBreak5".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            3276,
        );
        Self::GenerateImpl(assembler);
    }

    pub unsafe fn GenerateImpl(this: *mut Self) {
        let context = InterpreterAssembler::GetContext(this as *mut InterpreterAssembler);
        let accumulator = InterpreterAssembler::GetAccumulator(this as *mut InterpreterAssembler);
        let result_pair = CodeAssembler::CallRuntime_FunctionId_TNode_Object_TNode_Object_1410::<PairT<Object, Smi>>(
            this as *mut CodeAssembler,
            Runtime::kDebugBreakOnBytecode,
            TNode::<Object>::new_T::<Context>(context),
            accumulator,
        );
        let return_value = CodeAssembler::Projection::<Object, Smi, Object, 0>(this as *mut CodeAssembler, result_pair);
        let original_bytecode = CodeStubAssembler::SmiUntag(
            this as *mut CodeStubAssembler,
            CodeAssembler::Projection::<Object, Smi, Smi, 1>(this as *mut CodeAssembler, result_pair),
        );
        InterpreterAssembler::SetAccumulator(this as *mut InterpreterAssembler, return_value);
        InterpreterAssembler::DispatchToBytecodeWithOptionalStarLookahead(
            this as *mut InterpreterAssembler,
            TNode::<WordT>::new_T::<IntPtrT>(original_bytecode),
        );
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { InterpreterAssembler::dtor(this as *mut InterpreterAssembler); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DebugBreak6Assembler {
    pub base: InterpreterAssembler,
}

impl rt::Destroy for DebugBreak6Assembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut DebugBreak6Assembler) { DebugBreak6Assembler::dtor(this) }
}

impl DebugBreak6Assembler {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::ctor(this as *mut InterpreterAssembler, state, bytecode, scale);
    }

    pub unsafe fn Generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        rt::local!(assembler, Self);
        Self::ctor(assembler, state, bytecode::kDebugBreak6, scale);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"DebugBreak6".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            3276,
        );
        Self::GenerateImpl(assembler);
    }

    pub unsafe fn GenerateImpl(this: *mut Self) {
        let context = InterpreterAssembler::GetContext(this as *mut InterpreterAssembler);
        let accumulator = InterpreterAssembler::GetAccumulator(this as *mut InterpreterAssembler);
        let result_pair = CodeAssembler::CallRuntime_FunctionId_TNode_Object_TNode_Object_1410::<PairT<Object, Smi>>(
            this as *mut CodeAssembler,
            Runtime::kDebugBreakOnBytecode,
            TNode::<Object>::new_T::<Context>(context),
            accumulator,
        );
        let return_value = CodeAssembler::Projection::<Object, Smi, Object, 0>(this as *mut CodeAssembler, result_pair);
        let original_bytecode = CodeStubAssembler::SmiUntag(
            this as *mut CodeStubAssembler,
            CodeAssembler::Projection::<Object, Smi, Smi, 1>(this as *mut CodeAssembler, result_pair),
        );
        InterpreterAssembler::SetAccumulator(this as *mut InterpreterAssembler, return_value);
        InterpreterAssembler::DispatchToBytecodeWithOptionalStarLookahead(
            this as *mut InterpreterAssembler,
            TNode::<WordT>::new_T::<IntPtrT>(original_bytecode),
        );
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { InterpreterAssembler::dtor(this as *mut InterpreterAssembler); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DebugBreakExtraWideAssembler {
    pub base: InterpreterAssembler,
}

impl rt::Destroy for DebugBreakExtraWideAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut DebugBreakExtraWideAssembler) { DebugBreakExtraWideAssembler::dtor(this) }
}

impl DebugBreakExtraWideAssembler {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::ctor(this as *mut InterpreterAssembler, state, bytecode, scale);
    }

    pub unsafe fn Generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        rt::local!(assembler, Self);
        Self::ctor(assembler, state, bytecode::kDebugBreakExtraWide, scale);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"DebugBreakExtraWide".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            3276,
        );
        Self::GenerateImpl(assembler);
    }

    pub unsafe fn GenerateImpl(this: *mut Self) {
        let context = InterpreterAssembler::GetContext(this as *mut InterpreterAssembler);
        let accumulator = InterpreterAssembler::GetAccumulator(this as *mut InterpreterAssembler);
        let result_pair = CodeAssembler::CallRuntime_FunctionId_TNode_Object_TNode_Object_1410::<PairT<Object, Smi>>(
            this as *mut CodeAssembler,
            Runtime::kDebugBreakOnBytecode,
            TNode::<Object>::new_T::<Context>(context),
            accumulator,
        );
        let return_value = CodeAssembler::Projection::<Object, Smi, Object, 0>(this as *mut CodeAssembler, result_pair);
        let original_bytecode = CodeStubAssembler::SmiUntag(
            this as *mut CodeStubAssembler,
            CodeAssembler::Projection::<Object, Smi, Smi, 1>(this as *mut CodeAssembler, result_pair),
        );
        InterpreterAssembler::SetAccumulator(this as *mut InterpreterAssembler, return_value);
        InterpreterAssembler::DispatchToBytecodeWithOptionalStarLookahead(
            this as *mut InterpreterAssembler,
            TNode::<WordT>::new_T::<IntPtrT>(original_bytecode),
        );
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { InterpreterAssembler::dtor(this as *mut InterpreterAssembler); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DebugBreakWideAssembler {
    pub base: InterpreterAssembler,
}

impl rt::Destroy for DebugBreakWideAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut DebugBreakWideAssembler) { DebugBreakWideAssembler::dtor(this) }
}

impl DebugBreakWideAssembler {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::ctor(this as *mut InterpreterAssembler, state, bytecode, scale);
    }

    pub unsafe fn Generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        rt::local!(assembler, Self);
        Self::ctor(assembler, state, bytecode::kDebugBreakWide, scale);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"DebugBreakWide".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            3276,
        );
        Self::GenerateImpl(assembler);
    }

    pub unsafe fn GenerateImpl(this: *mut Self) {
        let context = InterpreterAssembler::GetContext(this as *mut InterpreterAssembler);
        let accumulator = InterpreterAssembler::GetAccumulator(this as *mut InterpreterAssembler);
        let result_pair = CodeAssembler::CallRuntime_FunctionId_TNode_Object_TNode_Object_1410::<PairT<Object, Smi>>(
            this as *mut CodeAssembler,
            Runtime::kDebugBreakOnBytecode,
            TNode::<Object>::new_T::<Context>(context),
            accumulator,
        );
        let return_value = CodeAssembler::Projection::<Object, Smi, Object, 0>(this as *mut CodeAssembler, result_pair);
        let original_bytecode = CodeStubAssembler::SmiUntag(
            this as *mut CodeStubAssembler,
            CodeAssembler::Projection::<Object, Smi, Smi, 1>(this as *mut CodeAssembler, result_pair),
        );
        InterpreterAssembler::SetAccumulator(this as *mut InterpreterAssembler, return_value);
        InterpreterAssembler::DispatchToBytecodeWithOptionalStarLookahead(
            this as *mut InterpreterAssembler,
            TNode::<WordT>::new_T::<IntPtrT>(original_bytecode),
        );
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { InterpreterAssembler::dtor(this as *mut InterpreterAssembler); }
}

/// IncBlockCounter <slot>
///
/// Increment the execution count for the given slot. Used for block code
/// coverage.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct IncBlockCounterAssembler {
    pub base: InterpreterAssembler,
}

impl rt::Destroy for IncBlockCounterAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut IncBlockCounterAssembler) { IncBlockCounterAssembler::dtor(this) }
}

impl IncBlockCounterAssembler {
    pub unsafe fn Generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        // IncBlockCounter <slot>
        //
        // Increment the execution count for the given slot. Used for block code
        // coverage.
        rt::local!(assembler, Self);
        Self::ctor(assembler, state, bytecode::kIncBlockCounter, scale);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"IncBlockCounter".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            3283,
        );
        Self::GenerateImpl(assembler);
    }

    pub unsafe fn GenerateImpl(this: *mut Self) {
        let closure = InterpreterAssembler::LoadFunctionClosure(this as *mut InterpreterAssembler);
        let coverage_array_slot =
            InterpreterAssembler::BytecodeOperandCoverageSlotSmi(this as *mut InterpreterAssembler, 0);
        let context = InterpreterAssembler::GetContext(this as *mut InterpreterAssembler);
        CodeAssembler::CallBuiltin_Builtin_TNode_Object_T_T_1449::<JSFunction, Smi, Object>(
            this as *mut CodeAssembler,
            builtin::IncBlockCounter,
            TNode::<Object>::new_T::<Context>(context),
            closure,
            coverage_array_slot,
        );
        InterpreterAssembler::Dispatch(this as *mut InterpreterAssembler);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::ctor(this as *mut InterpreterAssembler, state, bytecode, scale);
        // IncBlockCounter <slot>
        //
        // Increment the execution count for the given slot. Used for block code
        // coverage.
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { InterpreterAssembler::dtor(this as *mut InterpreterAssembler); }
}

/// ForInEnumerate <receiver>
///
/// Enumerates the enumerable keys of the |receiver| and either returns the
/// map of the |receiver| if it has a usable enum cache or a fixed array
/// with the keys to enumerate in the accumulator.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ForInEnumerateAssembler {
    pub base: InterpreterAssembler,
}

impl rt::Destroy for ForInEnumerateAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ForInEnumerateAssembler) { ForInEnumerateAssembler::dtor(this) }
}

impl ForInEnumerateAssembler {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::ctor(this as *mut InterpreterAssembler, state, bytecode, scale);
        // ForInEnumerate <receiver>
        //
        // Enumerates the enumerable keys of the |receiver| and either returns the
        // map of the |receiver| if it has a usable enum cache or a fixed array
        // with the keys to enumerate in the accumulator.
    }

    pub unsafe fn Generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        // ForInEnumerate <receiver>
        //
        // Enumerates the enumerable keys of the |receiver| and either returns the
        // map of the |receiver| if it has a usable enum cache or a fixed array
        // with the keys to enumerate in the accumulator.
        rt::local!(assembler, Self);
        Self::ctor(assembler, state, bytecode::kForInEnumerate, scale);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"ForInEnumerate".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            3298,
        );
        Self::GenerateImpl(assembler);
    }

    pub unsafe fn GenerateImpl(this: *mut Self) {
        let receiver =
            <CodeAssembler_CheckedNode<Object, true>>::to_TNode_JSReceiver(&mut CodeAssembler::Cast_T::<Object>(
                this as *mut CodeAssembler,
                InterpreterAssembler::LoadRegisterAtOperandIndex(this as *mut InterpreterAssembler, 0),
                rt::EMPTY.as_ptr(),
            ));
        let context = InterpreterAssembler::GetContext(this as *mut InterpreterAssembler);
        rt::local!(if_empty, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(if_empty, this as *mut CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _if_empty = rt::guard(if_empty);
        rt::local!(if_runtime, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(if_runtime, this as *mut CodeAssembler, CodeAssemblerLabel::kDeferred);
        let _if_runtime = rt::guard(if_runtime);
        let receiver_map =
            CodeStubAssembler::CheckEnumCache(this as *mut CodeStubAssembler, receiver, if_empty, if_runtime);
        InterpreterAssembler::SetAccumulator(
            this as *mut InterpreterAssembler,
            TNode::<Object>::new_T::<Map>(receiver_map),
        );
        InterpreterAssembler::Dispatch(this as *mut InterpreterAssembler);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, if_empty);
        let result = TNode::<FixedArray>::new_T::<ReadOnly<FixedArray>>(CodeStubAssembler::EmptyFixedArrayConstant(
            this as *mut CodeStubAssembler,
        ));
        InterpreterAssembler::SetAccumulator(
            this as *mut InterpreterAssembler,
            TNode::<Object>::new_T::<FixedArray>(result),
        );
        InterpreterAssembler::Dispatch(this as *mut InterpreterAssembler);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, if_runtime);
        let result = CodeAssembler::CallRuntime_FunctionId_TNode_Object_T_1410::<JSReceiver, Object>(
            this as *mut CodeAssembler,
            Runtime::kForInEnumerate,
            TNode::<Object>::new_T::<Context>(context),
            receiver,
        );
        InterpreterAssembler::SetAccumulator(this as *mut InterpreterAssembler, result);
        InterpreterAssembler::Dispatch(this as *mut InterpreterAssembler);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { InterpreterAssembler::dtor(this as *mut InterpreterAssembler); }
}

/// ForInPrepare <cache_info_triple>
///
/// Returns state for for..in loop execution based on the enumerator in
/// the accumulator register, which is the result of calling ForInEnumerate
/// on a JSReceiver object.
/// The result is output in registers |cache_info_triple| to
/// |cache_info_triple + 2|, with the registers holding cache_type, cache_array,
/// and cache_length respectively.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ForInPrepareAssembler {
    pub base: InterpreterAssembler,
}

impl rt::Destroy for ForInPrepareAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ForInPrepareAssembler) { ForInPrepareAssembler::dtor(this) }
}

impl ForInPrepareAssembler {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::ctor(this as *mut InterpreterAssembler, state, bytecode, scale);
        // ForInPrepare <cache_info_triple>
        //
        // Returns state for for..in loop execution based on the enumerator in
        // the accumulator register, which is the result of calling ForInEnumerate
        // on a JSReceiver object.
        // The result is output in registers |cache_info_triple| to
        // |cache_info_triple + 2|, with the registers holding cache_type, cache_array,
        // and cache_length respectively.
    }

    pub unsafe fn Generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        // ForInPrepare <cache_info_triple>
        //
        // Returns state for for..in loop execution based on the enumerator in
        // the accumulator register, which is the result of calling ForInEnumerate
        // on a JSReceiver object.
        // The result is output in registers |cache_info_triple| to
        // |cache_info_triple + 2|, with the registers holding cache_type, cache_array,
        // and cache_length respectively.
        rt::local!(assembler, Self);
        Self::ctor(assembler, state, bytecode::kForInPrepare, scale);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"ForInPrepare".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            3331,
        );
        Self::GenerateImpl(assembler);
    }

    pub unsafe fn GenerateImpl(this: *mut Self) {
        // The {enumerator} is either a Map, a FixedArray, or a ForInEnumeratorHolder.
        let enumerator =
            <CodeAssembler_CheckedNode<Object, true>>::to_TNode_HeapObject(&mut CodeAssembler::Cast_T::<Object>(
                this as *mut CodeAssembler,
                InterpreterAssembler::GetAccumulator(this as *mut InterpreterAssembler),
                rt::EMPTY.as_ptr(),
            ));
        let vector_index = InterpreterAssembler::BytecodeOperandFeedbackSlot(this as *mut InterpreterAssembler, 1);
        let maybe_feedback_vector = InterpreterAssembler::LoadFeedbackVector(this as *mut InterpreterAssembler);
        let cache_type = enumerator; // Just to clarify the rename.
        let mut cache_array = TNode_51b6::new();
        let mut cache_length = TNode::<Smi>::new();
        CodeStubAssembler::ForInPrepare(
            this as *mut CodeStubAssembler,
            enumerator,
            vector_index,
            TNode::<HeapObject>::new_T::<internal_Union_e13b5<FeedbackVector, Undefined>>(maybe_feedback_vector),
            &raw mut cache_array,
            &raw mut cache_length,
            update_feedback_mode::kOptionalFeedback,
        );
        InterpreterAssembler::ClobberAccumulator(
            this as *mut InterpreterAssembler,
            TNode::<Object>::new_T::<Smi>(CodeAssembler::SmiConstant(this as *mut CodeAssembler, 0)),
        );
        InterpreterAssembler::StoreRegisterTripleAtOperandIndex(
            this as *mut InterpreterAssembler,
            TNode::<Object>::new_T::<HeapObject>(cache_type),
            TNode::<Object>::new_T::<internal_Union_e13b5<FixedArray, ForInEnumeratorHolder>>(cache_array),
            TNode::<Object>::new_T::<Smi>(cache_length),
            0,
        );
        InterpreterAssembler::Dispatch(this as *mut InterpreterAssembler);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { InterpreterAssembler::dtor(this as *mut InterpreterAssembler); }
}

/// ForInNext <receiver> <index> <cache_info_pair>
///
/// Returns the next enumerable property in the accumulator.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ForInNextAssembler {
    pub base: InterpreterAssembler,
}

impl rt::Destroy for ForInNextAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ForInNextAssembler) { ForInNextAssembler::dtor(this) }
}

impl ForInNextAssembler {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::ctor(this as *mut InterpreterAssembler, state, bytecode, scale);
        // ForInNext <receiver> <index> <cache_info_pair>
        //
        // Returns the next enumerable property in the accumulator.
    }

    pub unsafe fn Generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        // ForInNext <receiver> <index> <cache_info_pair>
        //
        // Returns the next enumerable property in the accumulator.
        rt::local!(assembler, Self);
        Self::ctor(assembler, state, bytecode::kForInNext, scale);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"ForInNext".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            3353,
        );
        Self::GenerateImpl(assembler);
    }

    pub unsafe fn GenerateImpl(this: *mut Self) {
        let receiver =
            <CodeAssembler_CheckedNode<Object, true>>::to_TNode_JSAnyNotSmi(&mut CodeAssembler::Cast_T::<Object>(
                this as *mut CodeAssembler,
                InterpreterAssembler::LoadRegisterAtOperandIndex(this as *mut InterpreterAssembler, 0),
                rt::EMPTY.as_ptr(),
            ));
        let index = <CodeAssembler_CheckedNode<Object, true>>::to_TNode_Smi(&mut CodeAssembler::Cast_T::<Object>(
            this as *mut CodeAssembler,
            InterpreterAssembler::LoadRegisterAtOperandIndex(this as *mut InterpreterAssembler, 1),
            rt::EMPTY.as_ptr(),
        ));
        let mut cache_type = TNode::<Object>::new();
        let mut cache_array = TNode::<Object>::new();
        let mut t_2 = InterpreterAssembler::LoadRegisterPairAtOperandIndex(this as *mut InterpreterAssembler, 2);
        tuple_TNode_Object_ref_0e94::op_assign_TNode_Object_TNode_Object_0(
            &mut tie_TNode_Object_TNode_Object(&raw mut cache_type, &raw mut cache_array),
            &raw mut t_2,
        );
        let vector_index = InterpreterAssembler::BytecodeOperandFeedbackSlot(this as *mut InterpreterAssembler, 3);
        let maybe_feedback_vector = InterpreterAssembler::LoadFeedbackVector(this as *mut InterpreterAssembler);
        // Check if the expected map still matches that of the {receiver}. If so,
        // {cache_array} is the enum cache keys FixedArray.
        rt::local!(if_fast_enum_cache, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(if_fast_enum_cache, this as *mut CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _if_fast_enum_cache = rt::guard(if_fast_enum_cache);
        rt::local!(if_not_fast_enum_cache, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(if_not_fast_enum_cache, this as *mut CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _if_not_fast_enum_cache = rt::guard(if_not_fast_enum_cache);
        let receiver_map = CodeStubAssembler::LoadMap(
            this as *mut CodeStubAssembler,
            TNode::<HeapObject>::new_T::<JSAnyNotSmi>(receiver),
        );
        CodeAssembler::Branch_TNode_IntegralT(
            this as *mut CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::TaggedEqual(
                this as *mut CodeStubAssembler,
                TNode::<Union_Smi_Object_aab6>::new_T::<Map>(receiver_map),
                TNode::<Union_Smi_Object_aab6>::new_T::<Object>(cache_type),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_f5d29.p() }),
            )),
            if_fast_enum_cache,
            if_not_fast_enum_cache,
            branch_hint::kNone,
        );
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, if_fast_enum_cache);
        InterpreterAssembler::SetAccumulator(
            this as *mut InterpreterAssembler,
            CodeStubAssembler::LoadFixedArrayElement_Smi(
                this as *mut CodeStubAssembler,
                <CodeAssembler_CheckedNode<Object, true>>::to_TNode_FixedArray(&mut CodeAssembler::Cast_T::<Object>(
                    this as *mut CodeAssembler,
                    cache_array,
                    rt::EMPTY.as_ptr(),
                )),
                index,
                0,
                check_bounds::kAlways,
            ),
        );
        InterpreterAssembler::Dispatch(this as *mut InterpreterAssembler);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, if_not_fast_enum_cache);
        {
            rt::local!(var_key, TypedCodeAssemblerVariable<JSAny>);
            TypedCodeAssemblerVariable::<JSAny>::ctor::<{ PhiMachineRepresentationOf_JSAny }>(
                var_key,
                this as *mut CodeAssembler,
            );
            let _var_key = rt::guard(var_key);
            rt::local!(if_holder, CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(if_holder, this as *mut CodeAssembler, CodeAssemblerLabel::kNonDeferred);
            let _if_holder = rt::guard(if_holder);
            rt::local!(if_fixed_array, CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(if_fixed_array, this as *mut CodeAssembler, CodeAssemblerLabel::kNonDeferred);
            let _if_fixed_array = rt::guard(if_fixed_array);
            rt::local!(if_slow, CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(if_slow, this as *mut CodeAssembler, CodeAssemblerLabel::kDeferred);
            let _if_slow = rt::guard(if_slow);
            let instance_type = CodeStubAssembler::LoadInstanceType(
                this as *mut CodeStubAssembler,
                <CodeAssembler_CheckedNode<Object, true>>::to_TNode_HeapObject(&mut CodeAssembler::Cast_T::<Object>(
                    this as *mut CodeAssembler,
                    cache_array,
                    rt::EMPTY.as_ptr(),
                )),
            );
            CodeAssembler::Branch_TNode_IntegralT(
                this as *mut CodeAssembler,
                TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::InstanceTypeEqual(
                    this as *mut CodeStubAssembler,
                    TNode::<Int32T>::new_T::<Uint16T>(instance_type),
                    instance_types::FOR_IN_ENUMERATOR_HOLDER_TYPE as i32,
                )),
                if_holder,
                if_fixed_array,
                branch_hint::kNone,
            );
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, if_holder);
            {
                let holder = <CodeAssembler_CheckedNode<Object, true>>::to_TNode_ForInEnumeratorHolder(
                    &mut CodeAssembler::Cast_T::<Object>(this as *mut CodeAssembler, cache_array, rt::EMPTY.as_ptr()),
                );
                let elements_length = CodeStubAssembler::LoadObjectField_Smi(
                    this as *mut CodeStubAssembler,
                    TNode::<HeapObject>::new_T::<ForInEnumeratorHolder>(holder),
                    ObjectTraits_ForInEnumeratorHolder::kElementsLengthOffset,
                );
                rt::local!(if_elements, CodeAssemblerLabel);
                CodeAssemblerLabel::ctor(if_elements, this as *mut CodeAssembler, CodeAssemblerLabel::kNonDeferred);
                let _if_elements = rt::guard(if_elements);
                rt::local!(if_named, CodeAssemblerLabel);
                CodeAssemblerLabel::ctor(if_named, this as *mut CodeAssembler, CodeAssemblerLabel::kNonDeferred);
                let _if_named = rt::guard(if_named);
                rt::local!(check_validity, CodeAssemblerLabel);
                CodeAssemblerLabel::ctor(check_validity, this as *mut CodeAssembler, CodeAssemblerLabel::kNonDeferred);
                let _check_validity = rt::guard(check_validity);
                CodeAssembler::Branch_TNode_IntegralT(
                    this as *mut CodeAssembler,
                    TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::SmiLessThan(
                        this as *mut CodeStubAssembler,
                        index,
                        elements_length,
                    )),
                    if_elements,
                    if_named,
                    branch_hint::kNone,
                );
                CodeStubAssembler::Bind(this as *mut CodeStubAssembler, if_elements);
                TypedCodeAssemblerVariable::<JSAny>::op_assign(
                    var_key,
                    TNode::<JSAny>::new_T::<String_>(CodeStubAssembler::NumberToString(
                        this as *mut CodeStubAssembler,
                        TNode_Number::new_T::<Smi>(index),
                    )),
                );
                CodeAssembler::Goto(this as *mut CodeAssembler, check_validity);
                CodeStubAssembler::Bind(this as *mut CodeStubAssembler, if_named);
                let named_keys = CodeStubAssembler::LoadObjectField_FixedArray(
                    this as *mut CodeStubAssembler,
                    TNode::<HeapObject>::new_T::<ForInEnumeratorHolder>(holder),
                    ObjectTraits_ForInEnumeratorHolder::kNamedKeysOffset,
                );
                let named_index = CodeStubAssembler::SmiSub(this as *mut CodeStubAssembler, index, elements_length);
                TypedCodeAssemblerVariable::<JSAny>::op_assign(
                    var_key,
                    <CodeAssembler_CheckedNode<Object, true>>::to_TNode_JSAny(&mut CodeAssembler::Cast_T::<Object>(
                        this as *mut CodeAssembler,
                        CodeStubAssembler::LoadFixedArrayElement_Smi(
                            this as *mut CodeStubAssembler,
                            named_keys,
                            named_index,
                            0,
                            check_bounds::kAlways,
                        ),
                        rt::EMPTY.as_ptr(),
                    )),
                );
                CodeAssembler::Goto(this as *mut CodeAssembler, check_validity);
                CodeStubAssembler::Bind(this as *mut CodeStubAssembler, check_validity);
                {
                    rt::local!(if_holder_valid, CodeAssemblerLabel);
                    CodeAssemblerLabel::ctor(
                        if_holder_valid,
                        this as *mut CodeAssembler,
                        CodeAssemblerLabel::kNonDeferred,
                    );
                    let _if_holder_valid = rt::guard(if_holder_valid);
                    CodeAssembler::Branch_TNode_IntegralT(
                        this as *mut CodeAssembler,
                        TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::CheckHolderValidity(
                            this as *mut CodeStubAssembler,
                            TNode::<HeapObject>::new_T::<JSAnyNotSmi>(receiver),
                            holder,
                        )),
                        if_holder_valid,
                        if_slow,
                        branch_hint::kNone,
                    );
                    CodeStubAssembler::Bind(this as *mut CodeStubAssembler, if_holder_valid);
                    // Record feedback in case the FeedbackVector was lazily allocated
                    // inside the loop (after ForInPrepare). This avoids a deopt on OSR
                    // or subsequent optimization, because Maglev assumes
                    // kEnumCacheKeys/kEnumCacheKeysAndIndices when feedback is missing
                    // (kNone). UpdateFeedback only writes to the slot if the feedback
                    // value actually changes.
                    CodeStubAssembler::UpdateFeedback_TNode_HeapObject(
                        this as *mut CodeStubAssembler,
                        CodeAssembler::compiler_SmiConstant_T_668_e27d9(
                            this as *mut CodeAssembler,
                            for_in_feedback::kEnumeratorHolder,
                        ),
                        TNode::<HeapObject>::new_T::<internal_Union_e13b5<FeedbackVector, Undefined>>(
                            maybe_feedback_vector,
                        ),
                        vector_index,
                        update_feedback_mode::kOptionalFeedback,
                    );
                    InterpreterAssembler::SetAccumulator(
                        this as *mut InterpreterAssembler,
                        TNode::<Object>::new_T::<JSAny>(TypedCodeAssemblerVariable::<JSAny>::value(var_key)),
                    );
                    InterpreterAssembler::Dispatch(this as *mut InterpreterAssembler);
                }
            }
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, if_fixed_array);
            TypedCodeAssemblerVariable::<JSAny>::op_assign(
                var_key,
                <CodeAssembler_CheckedNode<Object, true>>::to_TNode_JSAny(&mut CodeAssembler::Cast_T::<Object>(
                    this as *mut CodeAssembler,
                    CodeStubAssembler::LoadFixedArrayElement_Smi(
                        this as *mut CodeStubAssembler,
                        <CodeAssembler_CheckedNode<Object, true>>::to_TNode_FixedArray(&mut CodeAssembler::Cast_T::<
                            Object,
                        >(
                            this as *mut CodeAssembler,
                            cache_array,
                            rt::EMPTY.as_ptr(),
                        )),
                        index,
                        0,
                        check_bounds::kAlways,
                    ),
                    rt::EMPTY.as_ptr(),
                )),
            );
            CodeAssembler::Goto(this as *mut CodeAssembler, if_slow);
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, if_slow);
            let result = TNode::<Object>::new_T::<JSAny>(TorqueGeneratedExportedMacrosAssembler::ForInNextSlow(
                &raw mut (*this).base.base.base_TorqueGeneratedExportedMacrosAssembler,
                InterpreterAssembler::GetContext(this as *mut InterpreterAssembler),
                vector_index,
                TNode::<Union_BigInt_Boolean_4a05>::new_T::<JSAnyNotSmi>(receiver),
                TypedCodeAssemblerVariable::<JSAny>::value(var_key),
                cache_type,
                maybe_feedback_vector,
                update_feedback_mode::kOptionalFeedback,
            ));
            InterpreterAssembler::SetAccumulator(this as *mut InterpreterAssembler, result);
            InterpreterAssembler::Dispatch(this as *mut InterpreterAssembler);
        }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { InterpreterAssembler::dtor(this as *mut InterpreterAssembler); }
}

/// ForInStep <index>
///
/// Increments the loop counter in register |index| and stores the result
/// back into the same register.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ForInStepAssembler {
    pub base: InterpreterAssembler,
}

impl rt::Destroy for ForInStepAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ForInStepAssembler) { ForInStepAssembler::dtor(this) }
}

impl ForInStepAssembler {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::ctor(this as *mut InterpreterAssembler, state, bytecode, scale);
        // ForInStep <index>
        //
        // Increments the loop counter in register |index| and stores the result
        // back into the same register.
    }

    pub unsafe fn Generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        // ForInStep <index>
        //
        // Increments the loop counter in register |index| and stores the result
        // back into the same register.
        rt::local!(assembler, Self);
        Self::ctor(assembler, state, bytecode::kForInStep, scale);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"ForInStep".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            3454,
        );
        Self::GenerateImpl(assembler);
    }

    pub unsafe fn GenerateImpl(this: *mut Self) {
        let index = <CodeAssembler_CheckedNode<Object, true>>::to_TNode_Smi(&mut CodeAssembler::Cast_T::<Object>(
            this as *mut CodeAssembler,
            InterpreterAssembler::LoadRegisterAtOperandIndex(this as *mut InterpreterAssembler, 0),
            rt::EMPTY.as_ptr(),
        ));
        let one = CodeAssembler::SmiConstant(this as *mut CodeAssembler, 1);
        let result = CodeStubAssembler::SmiAdd(this as *mut CodeStubAssembler, index, one);
        InterpreterAssembler::StoreRegisterAtOperandIndex(
            this as *mut InterpreterAssembler,
            TNode::<Object>::new_T::<Smi>(result),
            0,
        );
        InterpreterAssembler::Dispatch(this as *mut InterpreterAssembler);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { InterpreterAssembler::dtor(this as *mut InterpreterAssembler); }
}

/// ForOfNext <object> <next> <value_done> <call_slot>
///
/// Get the next value of the iterable, or TheHole if done.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ForOfNextAssembler {
    pub base: InterpreterAssembler,
}

impl rt::Destroy for ForOfNextAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ForOfNextAssembler) { ForOfNextAssembler::dtor(this) }
}

impl ForOfNextAssembler {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::ctor(this as *mut InterpreterAssembler, state, bytecode, scale);
        // ForOfNext <object> <next> <value_done> <call_slot>
        //
        // Get the next value of the iterable, or TheHole if done.
    }

    pub unsafe fn Generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        // ForOfNext <object> <next> <value_done> <call_slot>
        //
        // Get the next value of the iterable, or TheHole if done.
        rt::local!(assembler, Self);
        Self::ctor(assembler, state, bytecode::kForOfNext, scale);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"ForOfNext".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            3465,
        );
        Self::GenerateImpl(assembler);
    }

    pub unsafe fn GenerateImpl(this: *mut Self) {
        let object = InterpreterAssembler::LoadRegisterAtOperandIndex(this as *mut InterpreterAssembler, 0);
        let next = InterpreterAssembler::LoadRegisterAtOperandIndex(this as *mut InterpreterAssembler, 1);
        let context = InterpreterAssembler::GetContext(this as *mut InterpreterAssembler);
        let feedback_vector = InterpreterAssembler::LoadFeedbackVector(this as *mut InterpreterAssembler);
        let call_slot = InterpreterAssembler::BytecodeOperandFeedbackSlot(this as *mut InterpreterAssembler, 2);
        InterpreterAssembler::SetAccumulator(
            this as *mut InterpreterAssembler,
            TNode::<Object>::new_T::<Union_Smi_HeapNumber_912c>(CodeStubAssembler::ForOfNextHelper(
                this as *mut CodeStubAssembler,
                context,
                object,
                next,
                feedback_vector,
                call_slot,
            )),
        );
        InterpreterAssembler::Dispatch(this as *mut InterpreterAssembler);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { InterpreterAssembler::dtor(this as *mut InterpreterAssembler); }
}

/// GetIterator <object>
///
/// Retrieves the object[Symbol.iterator] method, calls it and stores
/// the result in the accumulator. If the result is not JSReceiver,
/// throw SymbolIteratorInvalid runtime exception.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct GetIteratorAssembler {
    pub base: InterpreterAssembler,
}

impl rt::Destroy for GetIteratorAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut GetIteratorAssembler) { GetIteratorAssembler::dtor(this) }
}

impl GetIteratorAssembler {
    pub unsafe fn Generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        // GetIterator <object>
        //
        // Retrieves the object[Symbol.iterator] method, calls it and stores
        // the result in the accumulator. If the result is not JSReceiver,
        // throw SymbolIteratorInvalid runtime exception.
        rt::local!(assembler, Self);
        Self::ctor(assembler, state, bytecode::kGetIterator, scale);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"GetIterator".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            3483,
        );
        Self::GenerateImpl(assembler);
    }

    pub unsafe fn GenerateImpl(this: *mut Self) {
        let receiver = InterpreterAssembler::LoadRegisterAtOperandIndex(this as *mut InterpreterAssembler, 0);
        let context = InterpreterAssembler::GetContext(this as *mut InterpreterAssembler);
        let feedback_vector = TNode::<HeapObject>::new_T::<internal_Union_e13b5<FeedbackVector, Undefined>>(
            InterpreterAssembler::LoadFeedbackVector(this as *mut InterpreterAssembler),
        );
        let load_slot =
            InterpreterAssembler::BytecodeOperandFeedbackSlotTaggedIndex(this as *mut InterpreterAssembler, 1);
        let call_slot =
            InterpreterAssembler::BytecodeOperandFeedbackSlotTaggedIndex(this as *mut InterpreterAssembler, 2);
        let iterator = CodeAssembler::CallBuiltin_Builtin_TNode_Object_T_T_T_T_1449::<
            Object,
            TaggedIndex,
            TaggedIndex,
            HeapObject,
            Object,
        >(
            this as *mut CodeAssembler,
            builtin::GetIteratorWithFeedback,
            TNode::<Object>::new_T::<Context>(context),
            receiver,
            load_slot,
            call_slot,
            feedback_vector,
        );
        InterpreterAssembler::SetAccumulator(this as *mut InterpreterAssembler, iterator);
        InterpreterAssembler::Dispatch(this as *mut InterpreterAssembler);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::ctor(this as *mut InterpreterAssembler, state, bytecode, scale);
        // GetIterator <object>
        //
        // Retrieves the object[Symbol.iterator] method, calls it and stores
        // the result in the accumulator. If the result is not JSReceiver,
        // throw SymbolIteratorInvalid runtime exception.
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { InterpreterAssembler::dtor(this as *mut InterpreterAssembler); }
}

/// ArrayDestructure <reglist> <regcount>
///
/// Destructures the object in the accumulator into registers starting at
/// <reglist>.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArrayDestructureAssembler {
    pub base: InterpreterAssembler,
}

impl rt::Destroy for ArrayDestructureAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ArrayDestructureAssembler) { ArrayDestructureAssembler::dtor(this) }
}

impl ArrayDestructureAssembler {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::ctor(this as *mut InterpreterAssembler, state, bytecode, scale);
        // ArrayDestructure <reglist> <regcount>
        //
        // Destructures the object in the accumulator into registers starting at
        // <reglist>.
    }

    pub unsafe fn Generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        // ArrayDestructure <reglist> <regcount>
        //
        // Destructures the object in the accumulator into registers starting at
        // <reglist>.
        rt::local!(assembler, Self);
        Self::ctor(assembler, state, bytecode::kArrayDestructure, scale);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"ArrayDestructure".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            3501,
        );
        Self::GenerateImpl(assembler);
    }

    pub unsafe fn GenerateImpl(this: *mut Self) {
        let receiver = InterpreterAssembler::GetAccumulator(this as *mut InterpreterAssembler);
        let context = InterpreterAssembler::GetContext(this as *mut InterpreterAssembler);
        let outputs = InterpreterAssembler::GetRegisterListAtOperandIndex(this as *mut InterpreterAssembler, 0);
        CodeAssembler::CallBuiltin_Builtin_TNode_Object_T_T_T_1449::<Object, Word32T, IntPtrT, Object>(
            this as *mut CodeAssembler,
            builtin::ArrayDestructure,
            TNode::<Object>::new_T::<Context>(context),
            receiver,
            outputs.reg_count(),
            outputs.base_reg_location(),
        );
        InterpreterAssembler::ClobberAccumulator(
            this as *mut InterpreterAssembler,
            TNode::<Object>::new_T::<ReadOnly<Undefined>>(CodeStubAssembler::UndefinedConstant(
                this as *mut CodeStubAssembler,
            )),
        );
        InterpreterAssembler::Dispatch(this as *mut InterpreterAssembler);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { InterpreterAssembler::dtor(this as *mut InterpreterAssembler); }
}

/// Wide
///
/// Prefix bytecode indicating next bytecode has wide (16-bit) operands.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WideAssembler {
    pub base: InterpreterAssembler,
}

impl rt::Destroy for WideAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut WideAssembler) { WideAssembler::dtor(this) }
}

impl WideAssembler {
    pub unsafe fn Generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        // Wide
        //
        // Prefix bytecode indicating next bytecode has wide (16-bit) operands.
        rt::local!(assembler, Self);
        Self::ctor(assembler, state, bytecode::kWide, scale);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"Wide".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            3515,
        );
        Self::GenerateImpl(assembler);
    }

    pub unsafe fn GenerateImpl(this: *mut Self) {
        InterpreterAssembler::DispatchWide(this as *mut InterpreterAssembler, operand_scale::kDouble);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::ctor(this as *mut InterpreterAssembler, state, bytecode, scale);
        // Wide
        //
        // Prefix bytecode indicating next bytecode has wide (16-bit) operands.
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { InterpreterAssembler::dtor(this as *mut InterpreterAssembler); }
}

/// ExtraWide
///
/// Prefix bytecode indicating next bytecode has extra-wide (32-bit) operands.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExtraWideAssembler {
    pub base: InterpreterAssembler,
}

impl rt::Destroy for ExtraWideAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ExtraWideAssembler) { ExtraWideAssembler::dtor(this) }
}

impl ExtraWideAssembler {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::ctor(this as *mut InterpreterAssembler, state, bytecode, scale);
        // ExtraWide
        //
        // Prefix bytecode indicating next bytecode has extra-wide (32-bit) operands.
    }

    pub unsafe fn Generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        // ExtraWide
        //
        // Prefix bytecode indicating next bytecode has extra-wide (32-bit) operands.
        rt::local!(assembler, Self);
        Self::ctor(assembler, state, bytecode::kExtraWide, scale);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"ExtraWide".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            3522,
        );
        Self::GenerateImpl(assembler);
    }

    pub unsafe fn GenerateImpl(this: *mut Self) {
        InterpreterAssembler::DispatchWide(this as *mut InterpreterAssembler, operand_scale::kQuadruple);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { InterpreterAssembler::dtor(this as *mut InterpreterAssembler); }
}

/// Illegal
///
/// An invalid bytecode aborting execution if dispatched.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct IllegalAssembler {
    pub base: InterpreterAssembler,
}

impl rt::Destroy for IllegalAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut IllegalAssembler) { IllegalAssembler::dtor(this) }
}

impl IllegalAssembler {
    pub unsafe fn Generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        // Illegal
        //
        // An invalid bytecode aborting execution if dispatched.
        rt::local!(assembler, Self);
        Self::ctor(assembler, state, bytecode::kIllegal, scale);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"Illegal".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            3529,
        );
        Self::GenerateImpl(assembler);
    }

    pub unsafe fn GenerateImpl(this: *mut Self) {
        CodeStubAssembler::AbortWithSandboxViolation(this as *mut CodeStubAssembler);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::ctor(this as *mut InterpreterAssembler, state, bytecode, scale);
        // Illegal
        //
        // An invalid bytecode aborting execution if dispatched.
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { InterpreterAssembler::dtor(this as *mut InterpreterAssembler); }
}

/// SuspendGenerator <generator> <first input register> <register count>
/// <suspend_id>
///
/// Stores the parameters and the register file in the generator. Also stores
/// the current context, |suspend_id|, and the current bytecode offset
/// (for debugging purposes) into the generator. Then, returns the value
/// in the accumulator.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SuspendGeneratorAssembler {
    pub base: InterpreterAssembler,
}

impl rt::Destroy for SuspendGeneratorAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut SuspendGeneratorAssembler) { SuspendGeneratorAssembler::dtor(this) }
}

impl SuspendGeneratorAssembler {
    pub unsafe fn Generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        // SuspendGenerator <generator> <first input register> <register count>
        // <suspend_id>
        //
        // Stores the parameters and the register file in the generator. Also stores
        // the current context, |suspend_id|, and the current bytecode offset
        // (for debugging purposes) into the generator. Then, returns the value
        // in the accumulator.
        rt::local!(assembler, Self);
        Self::ctor(assembler, state, bytecode::kSuspendGenerator, scale);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"SuspendGenerator".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            3538,
        );
        Self::GenerateImpl(assembler);
    }

    pub unsafe fn GenerateImpl(this: *mut Self) {
        let generator = <CodeAssembler_CheckedNode<Object, true>>::to_TNode_JSGeneratorObject(
            &mut CodeAssembler::Cast_T::<Object>(
                this as *mut CodeAssembler,
                InterpreterAssembler::LoadRegisterAtOperandIndex(this as *mut InterpreterAssembler, 0),
                rt::EMPTY.as_ptr(),
            ),
        );
        let array =
            <CodeAssembler_CheckedNode<Object, true>>::to_TNode_FixedArray(&mut CodeAssembler::Cast_T::<Object>(
                this as *mut CodeAssembler,
                CodeStubAssembler::LoadObjectField(
                    this as *mut CodeStubAssembler,
                    TNode::<HeapObject>::new_T::<JSGeneratorObject>(generator),
                    offset_of!(JSGeneratorObject, parameters_and_registers_) as i32,
                ),
                rt::EMPTY.as_ptr(),
            ));
        let context = InterpreterAssembler::GetContext(this as *mut InterpreterAssembler);
        let registers = InterpreterAssembler::GetRegisterListAtOperandIndex(this as *mut InterpreterAssembler, 1);
        let suspend_id = InterpreterAssembler::BytecodeOperandUImmSmi(this as *mut InterpreterAssembler, 3);
        InterpreterAssembler::ExportParametersAndRegisterFile(
            this as *mut InterpreterAssembler,
            array,
            &raw const registers,
        );
        CodeStubAssembler::StoreObjectField_TNode_Object(
            this as *mut CodeStubAssembler,
            TNode::<HeapObject>::new_T::<JSGeneratorObject>(generator),
            offset_of!(JSGeneratorObject, context_) as i32,
            TNode::<Object>::new_T::<Context>(context),
        );
        CodeStubAssembler::StoreObjectField(
            this as *mut CodeStubAssembler,
            TNode::<HeapObject>::new_T::<JSGeneratorObject>(generator),
            offset_of!(JSGeneratorObject, continuation_) as i32,
            suspend_id,
        );
        // Store the bytecode offset in the [input_or_debug_pos] field, to be used by
        // the inspector.
        let offset = CodeStubAssembler::SmiTag(
            this as *mut CodeStubAssembler,
            InterpreterAssembler::BytecodeOffset(this as *mut InterpreterAssembler),
        );
        CodeStubAssembler::StoreObjectField(
            this as *mut CodeStubAssembler,
            TNode::<HeapObject>::new_T::<JSGeneratorObject>(generator),
            offset_of!(JSGeneratorObject, input_or_debug_pos_) as i32,
            offset,
        );
        CodeAssembler::Return_TNode_Object(
            this as *mut CodeAssembler,
            InterpreterAssembler::GetAccumulator(this as *mut InterpreterAssembler),
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::ctor(this as *mut InterpreterAssembler, state, bytecode, scale);
        // SuspendGenerator <generator> <first input register> <register count>
        // <suspend_id>
        //
        // Stores the parameters and the register file in the generator. Also stores
        // the current context, |suspend_id|, and the current bytecode offset
        // (for debugging purposes) into the generator. Then, returns the value
        // in the accumulator.
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { InterpreterAssembler::dtor(this as *mut InterpreterAssembler); }
}

/// SwitchOnGeneratorState <generator> <table_start> <table_length>
///
/// If |generator| is undefined, falls through. Otherwise, loads the
/// generator's state (overwriting it with kGeneratorExecuting), sets the context
/// to the generator's resume context, and performs state dispatch on the
/// generator's state by looking up the generator state in a jump table in the
/// constant pool, starting at |table_start|, and of length |table_length|.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SwitchOnGeneratorStateAssembler {
    pub base: InterpreterAssembler,
}

impl rt::Destroy for SwitchOnGeneratorStateAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut SwitchOnGeneratorStateAssembler) { SwitchOnGeneratorStateAssembler::dtor(this) }
}

impl SwitchOnGeneratorStateAssembler {
    pub unsafe fn Generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        // SwitchOnGeneratorState <generator> <table_start> <table_length>
        //
        // If |generator| is undefined, falls through. Otherwise, loads the
        // generator's state (overwriting it with kGeneratorExecuting), sets the context
        // to the generator's resume context, and performs state dispatch on the
        // generator's state by looking up the generator state in a jump table in the
        // constant pool, starting at |table_start|, and of length |table_length|.
        rt::local!(assembler, Self);
        Self::ctor(assembler, state, bytecode::kSwitchOnGeneratorState, scale);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"SwitchOnGeneratorState".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            3567,
        );
        Self::GenerateImpl(assembler);
    }

    pub unsafe fn GenerateImpl(this: *mut Self) {
        let maybe_generator = InterpreterAssembler::LoadRegisterAtOperandIndex(this as *mut InterpreterAssembler, 0);
        rt::local!(fallthrough, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(fallthrough, this as *mut CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _fallthrough = rt::guard(fallthrough);
        CodeAssembler::GotoIf(
            this as *mut CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::TaggedEqual(
                this as *mut CodeStubAssembler,
                TNode::<Union_Smi_Object_aab6>::new_T::<Object>(maybe_generator),
                TNode::<Union_Smi_Object_aab6>::new_T::<ReadOnly<Undefined>>(CodeStubAssembler::UndefinedConstant(
                    this as *mut CodeStubAssembler,
                )),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_fa4ca.p() }),
            )),
            fallthrough,
            goto_hint::kNone,
        );
        let generator = <CodeAssembler_CheckedNode<Object, true>>::to_TNode_JSGeneratorObject(
            &mut CodeAssembler::Cast_T::<Object>(this as *mut CodeAssembler, maybe_generator, rt::EMPTY.as_ptr()),
        );
        let state = <CodeAssembler_CheckedNode<Object, true>>::to_TNode_Smi(&mut CodeAssembler::Cast_T::<Object>(
            this as *mut CodeAssembler,
            CodeStubAssembler::LoadObjectField(
                this as *mut CodeStubAssembler,
                TNode::<HeapObject>::new_T::<JSGeneratorObject>(generator),
                offset_of!(JSGeneratorObject, continuation_) as i32,
            ),
            rt::EMPTY.as_ptr(),
        ));
        let new_state = CodeAssembler::SmiConstant(this as *mut CodeAssembler, JSGeneratorObject::kGeneratorExecuting);
        CodeStubAssembler::StoreObjectField(
            this as *mut CodeStubAssembler,
            TNode::<HeapObject>::new_T::<JSGeneratorObject>(generator),
            offset_of!(JSGeneratorObject, continuation_) as i32,
            new_state,
        );
        let context =
            <CodeAssembler_CheckedNode<Object, true>>::to_TNode_Context(&mut CodeAssembler::Cast_T::<Object>(
                this as *mut CodeAssembler,
                CodeStubAssembler::LoadObjectField(
                    this as *mut CodeStubAssembler,
                    TNode::<HeapObject>::new_T::<JSGeneratorObject>(generator),
                    offset_of!(JSGeneratorObject, context_) as i32,
                ),
                rt::EMPTY.as_ptr(),
            ));
        InterpreterAssembler::SetContext(this as *mut InterpreterAssembler, context);
        let table_start = InterpreterAssembler::BytecodeOperandConstantPoolIndex(this as *mut InterpreterAssembler, 1);
        let table_length = InterpreterAssembler::BytecodeOperandUImmWord(this as *mut InterpreterAssembler, 2);
        // The state must be a Smi.
        let case_value = CodeStubAssembler::SmiUntag(this as *mut CodeStubAssembler, state);
        // When the sandbox is enabled, the generator state must be assumed to be
        // untrusted as it is located inside the sandbox, so validate it here.
        CodeStubAssembler::FastCheck(
            this as *mut CodeStubAssembler,
            CodeAssembler::UintPtrLessThan(
                this as *mut CodeAssembler,
                TNode::<WordT>::new_T::<IntPtrT>(case_value),
                TNode::<WordT>::new_T::<UintPtrT>(table_length),
            ),
        );
        let entry = CodeAssembler::IntPtrAdd(
            this as *mut CodeAssembler,
            TNode::<WordT>::new_T::<UintPtrT>(table_start),
            TNode::<WordT>::new_T::<IntPtrT>(case_value),
        );
        let constant_entry = InterpreterAssembler::LoadConstantPoolEntry(this as *mut InterpreterAssembler, entry);
        CodeStubAssembler::FastCheck(
            this as *mut CodeStubAssembler,
            CodeStubAssembler::TaggedIsSmi(
                this as *mut CodeStubAssembler,
                TNode::<MaybeObject>::new_T::<Object>(constant_entry),
            ),
        );
        let relative_jump = CodeStubAssembler::SmiUntag(
            this as *mut CodeStubAssembler,
            <CodeAssembler_CheckedNode<Object, true>>::to_TNode_Smi(&mut CodeAssembler::Cast_T::<Object>(
                this as *mut CodeAssembler,
                constant_entry,
                rt::EMPTY.as_ptr(),
            )),
        );
        InterpreterAssembler::Jump(this as *mut InterpreterAssembler, relative_jump);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, fallthrough);
        InterpreterAssembler::Dispatch(this as *mut InterpreterAssembler);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::ctor(this as *mut InterpreterAssembler, state, bytecode, scale);
        // SwitchOnGeneratorState <generator> <table_start> <table_length>
        //
        // If |generator| is undefined, falls through. Otherwise, loads the
        // generator's state (overwriting it with kGeneratorExecuting), sets the context
        // to the generator's resume context, and performs state dispatch on the
        // generator's state by looking up the generator state in a jump table in the
        // constant pool, starting at |table_start|, and of length |table_length|.
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { InterpreterAssembler::dtor(this as *mut InterpreterAssembler); }
}

/// ResumeGenerator <generator> <first output register> <register count>
///
/// Imports the register file stored in the generator and marks the generator
/// state as executing.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ResumeGeneratorAssembler {
    pub base: InterpreterAssembler,
}

impl rt::Destroy for ResumeGeneratorAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ResumeGeneratorAssembler) { ResumeGeneratorAssembler::dtor(this) }
}

impl ResumeGeneratorAssembler {
    pub unsafe fn Generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        // ResumeGenerator <generator> <first output register> <register count>
        //
        // Imports the register file stored in the generator and marks the generator
        // state as executing.
        rt::local!(assembler, Self);
        Self::ctor(assembler, state, bytecode::kResumeGenerator, scale);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"ResumeGenerator".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            3611,
        );
        Self::GenerateImpl(assembler);
    }

    pub unsafe fn GenerateImpl(this: *mut Self) {
        let generator = <CodeAssembler_CheckedNode<Object, true>>::to_TNode_JSGeneratorObject(
            &mut CodeAssembler::Cast_T::<Object>(
                this as *mut CodeAssembler,
                InterpreterAssembler::LoadRegisterAtOperandIndex(this as *mut InterpreterAssembler, 0),
                rt::EMPTY.as_ptr(),
            ),
        );
        let registers = InterpreterAssembler::GetRegisterListAtOperandIndex(this as *mut InterpreterAssembler, 1);
        InterpreterAssembler::ImportRegisterFile(
            this as *mut InterpreterAssembler,
            <CodeAssembler_CheckedNode<Object, true>>::to_TNode_FixedArray(&mut CodeAssembler::Cast_T::<Object>(
                this as *mut CodeAssembler,
                CodeStubAssembler::LoadObjectField(
                    this as *mut CodeStubAssembler,
                    TNode::<HeapObject>::new_T::<JSGeneratorObject>(generator),
                    offset_of!(JSGeneratorObject, parameters_and_registers_) as i32,
                ),
                rt::EMPTY.as_ptr(),
            )),
            &raw const registers,
        );
        // Return the generator's input_or_debug_pos in the accumulator.
        InterpreterAssembler::SetAccumulator(
            this as *mut InterpreterAssembler,
            CodeStubAssembler::LoadObjectField(
                this as *mut CodeStubAssembler,
                TNode::<HeapObject>::new_T::<JSGeneratorObject>(generator),
                offset_of!(JSGeneratorObject, input_or_debug_pos_) as i32,
            ),
        );
        InterpreterAssembler::Dispatch(this as *mut InterpreterAssembler);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::ctor(this as *mut InterpreterAssembler, state, bytecode, scale);
        // ResumeGenerator <generator> <first output register> <register count>
        //
        // Imports the register file stored in the generator and marks the generator
        // state as executing.
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { InterpreterAssembler::dtor(this as *mut InterpreterAssembler); }
}

pub unsafe fn GenerateBytecodeHandlerTSA(
    data: *mut PipelineData,
    isolate: *mut Isolate,
    graph: *mut Graph,
    zone: *mut Zone,
    bytecode: Bytecode,
    operand_scale: OperandScale,
) {
    match bytecode {
        bytecode::kWide => rt::fatal!(V8_Fatal, c"unreachable code"),
        bytecode::kExtraWide => rt::fatal!(V8_Fatal, c"unreachable code"),
        bytecode::kDebugBreakWide => rt::fatal!(V8_Fatal, c"unreachable code"),
        bytecode::kDebugBreakExtraWide => rt::fatal!(V8_Fatal, c"unreachable code"),
        bytecode::kDebugBreak0 => rt::fatal!(V8_Fatal, c"unreachable code"),
        bytecode::kDebugBreak1 => rt::fatal!(V8_Fatal, c"unreachable code"),
        bytecode::kDebugBreak2 => rt::fatal!(V8_Fatal, c"unreachable code"),
        bytecode::kDebugBreak3 => rt::fatal!(V8_Fatal, c"unreachable code"),
        bytecode::kDebugBreak4 => rt::fatal!(V8_Fatal, c"unreachable code"),
        bytecode::kDebugBreak5 => rt::fatal!(V8_Fatal, c"unreachable code"),
        bytecode::kDebugBreak6 => rt::fatal!(V8_Fatal, c"unreachable code"),
        bytecode::kLdar => rt::fatal!(V8_Fatal, c"unreachable code"),
        bytecode::kLdaZero => rt::fatal!(V8_Fatal, c"unreachable code"),
        bytecode::kLdaSmi => rt::fatal!(V8_Fatal, c"unreachable code"),
        bytecode::kLdaUndefined => rt::fatal!(V8_Fatal, c"unreachable code"),
        bytecode::kLdaNull => rt::fatal!(V8_Fatal, c"unreachable code"),
        bytecode::kLdaTheHole => rt::fatal!(V8_Fatal, c"unreachable code"),
        bytecode::kLdaTdzHole => rt::fatal!(V8_Fatal, c"unreachable code"),
        bytecode::kLdaTrue => rt::fatal!(V8_Fatal, c"unreachable code"),
        bytecode::kLdaFalse => rt::fatal!(V8_Fatal, c"unreachable code"),
        bytecode::kLdaConstant => rt::fatal!(V8_Fatal, c"unreachable code"),
        bytecode::kLdaContextSlotNoCell => rt::fatal!(V8_Fatal, c"unreachable code"),
        bytecode::kLdaContextSlot => rt::fatal!(V8_Fatal, c"unreachable code"),
        bytecode::kLdaImmutableContextSlot => rt::fatal!(V8_Fatal, c"unreachable code"),
        bytecode::kLdaCurrentContextSlotNoCell => rt::fatal!(V8_Fatal, c"unreachable code"),
        bytecode::kLdaCurrentContextSlot => rt::fatal!(V8_Fatal, c"unreachable code"),
        bytecode::kLdaImmutableCurrentContextSlot => rt::fatal!(V8_Fatal, c"unreachable code"),
        bytecode::kStar => rt::fatal!(V8_Fatal, c"unreachable code"),
        bytecode::kMov => rt::fatal!(V8_Fatal, c"unreachable code"),
        bytecode::kPushContext => rt::fatal!(V8_Fatal, c"unreachable code"),
        bytecode::kPopContext => rt::fatal!(V8_Fatal, c"unreachable code"),
        bytecode::kTestReferenceEqual => rt::fatal!(V8_Fatal, c"unreachable code"),
        bytecode::kTestUndetectable => rt::fatal!(V8_Fatal, c"unreachable code"),
        bytecode::kTestNull => rt::fatal!(V8_Fatal, c"unreachable code"),
        bytecode::kTestUndefined => rt::fatal!(V8_Fatal, c"unreachable code"),
        bytecode::kTestTypeOf => rt::fatal!(V8_Fatal, c"unreachable code"),
        bytecode::kLdaGlobal => rt::fatal!(V8_Fatal, c"unreachable code"),
        bytecode::kLdaGlobalInsideTypeof => rt::fatal!(V8_Fatal, c"unreachable code"),
        bytecode::kStaGlobal => rt::fatal!(V8_Fatal, c"unreachable code"),
        bytecode::kStaContextSlotNoCell => rt::fatal!(V8_Fatal, c"unreachable code"),
        bytecode::kStaCurrentContextSlotNoCell => rt::fatal!(V8_Fatal, c"unreachable code"),
        bytecode::kStaContextSlot => rt::fatal!(V8_Fatal, c"unreachable code"),
        bytecode::kStaCurrentContextSlot => rt::fatal!(V8_Fatal, c"unreachable code"),
        bytecode::kLdaLookupSlot => rt::fatal!(V8_Fatal, c"unreachable code"),
        bytecode::kLdaLookupContextSlotNoCell => rt::fatal!(V8_Fatal, c"unreachable code"),
        bytecode::kLdaLookupContextSlot => rt::fatal!(V8_Fatal, c"unreachable code"),
        bytecode::kLdaLookupGlobalSlot => rt::fatal!(V8_Fatal, c"unreachable code"),
        bytecode::kLdaLookupSlotInsideTypeof => rt::fatal!(V8_Fatal, c"unreachable code"),
        bytecode::kLdaLookupContextSlotNoCellInsideTypeof => rt::fatal!(V8_Fatal, c"unreachable code"),
        bytecode::kLdaLookupContextSlotInsideTypeof => rt::fatal!(V8_Fatal, c"unreachable code"),
        bytecode::kLdaLookupGlobalSlotInsideTypeof => rt::fatal!(V8_Fatal, c"unreachable code"),
        bytecode::kStaLookupSlot => rt::fatal!(V8_Fatal, c"unreachable code"),
        bytecode::kGetNamedProperty => rt::fatal!(V8_Fatal, c"unreachable code"),
        bytecode::kGetNamedPropertyFromSuper => rt::fatal!(V8_Fatal, c"unreachable code"),
        bytecode::kGetKeyedProperty => rt::fatal!(V8_Fatal, c"unreachable code"),
        bytecode::kGetEnumeratedKeyedProperty => rt::fatal!(V8_Fatal, c"unreachable code"),
        bytecode::kGetPrivateField => rt::fatal!(V8_Fatal, c"unreachable code"),
        bytecode::kLdaModuleVariable => rt::fatal!(V8_Fatal, c"unreachable code"),
        bytecode::kStaModuleVariable => rt::fatal!(V8_Fatal, c"unreachable code"),
        bytecode::kSetNamedProperty => rt::fatal!(V8_Fatal, c"unreachable code"),
        bytecode::kDefineNamedOwnProperty => rt::fatal!(V8_Fatal, c"unreachable code"),
        bytecode::kDefineNamedOwnPropertyInLiteral => rt::fatal!(V8_Fatal, c"unreachable code"),
        bytecode::kSetKeyedProperty => rt::fatal!(V8_Fatal, c"unreachable code"),
        bytecode::kDefineKeyedOwnProperty => rt::fatal!(V8_Fatal, c"unreachable code"),
        bytecode::kStaInArrayLiteral => rt::fatal!(V8_Fatal, c"unreachable code"),
        bytecode::kDefineKeyedOwnPropertyInLiteral => rt::fatal!(V8_Fatal, c"unreachable code"),
        bytecode::kSetPrototypeProperties => rt::fatal!(V8_Fatal, c"unreachable code"),
        bytecode::kSetPrivateField => rt::fatal!(V8_Fatal, c"unreachable code"),
        bytecode::kAdd => rt::fatal!(V8_Fatal, c"unreachable code"),
        bytecode::kSub => rt::fatal!(V8_Fatal, c"unreachable code"),
        bytecode::kMul => rt::fatal!(V8_Fatal, c"unreachable code"),
        bytecode::kDiv => rt::fatal!(V8_Fatal, c"unreachable code"),
        bytecode::kMod => rt::fatal!(V8_Fatal, c"unreachable code"),
        bytecode::kExp => rt::fatal!(V8_Fatal, c"unreachable code"),
        bytecode::kBitwiseOr => rt::fatal!(V8_Fatal, c"unreachable code"),
        bytecode::kBitwiseXor => rt::fatal!(V8_Fatal, c"unreachable code"),
        bytecode::kBitwiseAnd => rt::fatal!(V8_Fatal, c"unreachable code"),
        bytecode::kShiftLeft => rt::fatal!(V8_Fatal, c"unreachable code"),
        bytecode::kShiftRight => rt::fatal!(V8_Fatal, c"unreachable code"),
        bytecode::kShiftRightLogical => rt::fatal!(V8_Fatal, c"unreachable code"),
        bytecode::kAdd_StringConstant_Internalize => rt::fatal!(V8_Fatal, c"unreachable code"),
        bytecode::kAddSmi => rt::fatal!(V8_Fatal, c"unreachable code"),
        bytecode::kSubSmi => rt::fatal!(V8_Fatal, c"unreachable code"),
        bytecode::kMulSmi => rt::fatal!(V8_Fatal, c"unreachable code"),
        bytecode::kDivSmi => rt::fatal!(V8_Fatal, c"unreachable code"),
        bytecode::kModSmi => rt::fatal!(V8_Fatal, c"unreachable code"),
        bytecode::kExpSmi => rt::fatal!(V8_Fatal, c"unreachable code"),
        bytecode::kBitwiseOrSmi => rt::fatal!(V8_Fatal, c"unreachable code"),
        bytecode::kBitwiseXorSmi => rt::fatal!(V8_Fatal, c"unreachable code"),
        bytecode::kBitwiseAndSmi => rt::fatal!(V8_Fatal, c"unreachable code"),
        bytecode::kShiftLeftSmi => rt::fatal!(V8_Fatal, c"unreachable code"),
        bytecode::kShiftRightSmi => rt::fatal!(V8_Fatal, c"unreachable code"),
        bytecode::kShiftRightLogicalSmi => rt::fatal!(V8_Fatal, c"unreachable code"),
        bytecode::kInc => rt::fatal!(V8_Fatal, c"unreachable code"),
        bytecode::kDec => rt::fatal!(V8_Fatal, c"unreachable code"),
        bytecode::kNegate => rt::fatal!(V8_Fatal, c"unreachable code"),
        bytecode::kBitwiseNot => rt::fatal!(V8_Fatal, c"unreachable code"),
        bytecode::kToBooleanLogicalNot => rt::fatal!(V8_Fatal, c"unreachable code"),
        bytecode::kLogicalNot => rt::fatal!(V8_Fatal, c"unreachable code"),
        bytecode::kTypeOf => rt::fatal!(V8_Fatal, c"unreachable code"),
        bytecode::kDeletePropertyStrict => rt::fatal!(V8_Fatal, c"unreachable code"),
        bytecode::kDeletePropertySloppy => rt::fatal!(V8_Fatal, c"unreachable code"),
        bytecode::kGetSuperConstructor => rt::fatal!(V8_Fatal, c"unreachable code"),
        bytecode::kFindNonDefaultConstructorOrConstruct => rt::fatal!(V8_Fatal, c"unreachable code"),
        bytecode::kCallAnyReceiver => rt::fatal!(V8_Fatal, c"unreachable code"),
        bytecode::kCallProperty => rt::fatal!(V8_Fatal, c"unreachable code"),
        bytecode::kCallProperty0 => rt::fatal!(V8_Fatal, c"unreachable code"),
        bytecode::kCallProperty1 => rt::fatal!(V8_Fatal, c"unreachable code"),
        bytecode::kCallProperty2 => rt::fatal!(V8_Fatal, c"unreachable code"),
        bytecode::kCallUndefinedReceiver => rt::fatal!(V8_Fatal, c"unreachable code"),
        bytecode::kCallUndefinedReceiver0 => rt::fatal!(V8_Fatal, c"unreachable code"),
        bytecode::kCallUndefinedReceiver1 => rt::fatal!(V8_Fatal, c"unreachable code"),
        bytecode::kCallUndefinedReceiver2 => rt::fatal!(V8_Fatal, c"unreachable code"),
        bytecode::kCallWithSpread => rt::fatal!(V8_Fatal, c"unreachable code"),
        bytecode::kCallRuntime => rt::fatal!(V8_Fatal, c"unreachable code"),
        bytecode::kCallRuntimeForPair => rt::fatal!(V8_Fatal, c"unreachable code"),
        bytecode::kCallJSRuntime => rt::fatal!(V8_Fatal, c"unreachable code"),
        bytecode::kInvokeIntrinsic => rt::fatal!(V8_Fatal, c"unreachable code"),
        bytecode::kConstruct => rt::fatal!(V8_Fatal, c"unreachable code"),
        bytecode::kConstructWithSpread => rt::fatal!(V8_Fatal, c"unreachable code"),
        bytecode::kConstructForwardAllArgs => rt::fatal!(V8_Fatal, c"unreachable code"),
        bytecode::kTestEqual => rt::fatal!(V8_Fatal, c"unreachable code"),
        bytecode::kTestEqualStrict => rt::fatal!(V8_Fatal, c"unreachable code"),
        bytecode::kTestLessThan => rt::fatal!(V8_Fatal, c"unreachable code"),
        bytecode::kTestGreaterThan => rt::fatal!(V8_Fatal, c"unreachable code"),
        bytecode::kTestLessThanOrEqual => rt::fatal!(V8_Fatal, c"unreachable code"),
        bytecode::kTestGreaterThanOrEqual => rt::fatal!(V8_Fatal, c"unreachable code"),
        bytecode::kTestInstanceOf => rt::fatal!(V8_Fatal, c"unreachable code"),
        bytecode::kTestIn => rt::fatal!(V8_Fatal, c"unreachable code"),
        bytecode::kToName => rt::fatal!(V8_Fatal, c"unreachable code"),
        bytecode::kToNumber => rt::fatal!(V8_Fatal, c"unreachable code"),
        bytecode::kToNumeric => rt::fatal!(V8_Fatal, c"unreachable code"),
        bytecode::kToObject => rt::fatal!(V8_Fatal, c"unreachable code"),
        bytecode::kToString => rt::fatal!(V8_Fatal, c"unreachable code"),
        bytecode::kToBoolean => rt::fatal!(V8_Fatal, c"unreachable code"),
        bytecode::kCreateRegExpLiteral => rt::fatal!(V8_Fatal, c"unreachable code"),
        bytecode::kCreateArrayLiteral => rt::fatal!(V8_Fatal, c"unreachable code"),
        bytecode::kCreateArrayFromIterable => rt::fatal!(V8_Fatal, c"unreachable code"),
        bytecode::kCreateEmptyArrayLiteral => rt::fatal!(V8_Fatal, c"unreachable code"),
        bytecode::kCreateObjectLiteral => rt::fatal!(V8_Fatal, c"unreachable code"),
        bytecode::kCreateEmptyObjectLiteral => rt::fatal!(V8_Fatal, c"unreachable code"),
        bytecode::kCloneObject => rt::fatal!(V8_Fatal, c"unreachable code"),
        bytecode::kGetTemplateObject => rt::fatal!(V8_Fatal, c"unreachable code"),
        bytecode::kCreateClosure => rt::fatal!(V8_Fatal, c"unreachable code"),
        bytecode::kCreateBlockContext => rt::fatal!(V8_Fatal, c"unreachable code"),
        bytecode::kCreateCatchContext => rt::fatal!(V8_Fatal, c"unreachable code"),
        bytecode::kCreateFunctionContext => rt::fatal!(V8_Fatal, c"unreachable code"),
        bytecode::kCreateFunctionContextWithCells => rt::fatal!(V8_Fatal, c"unreachable code"),
        bytecode::kCreateEvalContext => rt::fatal!(V8_Fatal, c"unreachable code"),
        bytecode::kCreateWithContext => rt::fatal!(V8_Fatal, c"unreachable code"),
        bytecode::kCreateMappedArguments => rt::fatal!(V8_Fatal, c"unreachable code"),
        bytecode::kCreateUnmappedArguments => rt::fatal!(V8_Fatal, c"unreachable code"),
        bytecode::kCreateRestParameter => rt::fatal!(V8_Fatal, c"unreachable code"),
        bytecode::kJumpLoop => rt::fatal!(V8_Fatal, c"unreachable code"),
        bytecode::kJump => rt::fatal!(V8_Fatal, c"unreachable code"),
        bytecode::kJumpConstant => rt::fatal!(V8_Fatal, c"unreachable code"),
        bytecode::kJumpIfNullConstant => rt::fatal!(V8_Fatal, c"unreachable code"),
        bytecode::kJumpIfNotNullConstant => rt::fatal!(V8_Fatal, c"unreachable code"),
        bytecode::kJumpIfUndefinedConstant => rt::fatal!(V8_Fatal, c"unreachable code"),
        bytecode::kJumpIfNotUndefinedConstant => rt::fatal!(V8_Fatal, c"unreachable code"),
        bytecode::kJumpIfUndefinedOrNullConstant => rt::fatal!(V8_Fatal, c"unreachable code"),
        bytecode::kJumpIfTrueConstant => rt::fatal!(V8_Fatal, c"unreachable code"),
        bytecode::kJumpIfFalseConstant => rt::fatal!(V8_Fatal, c"unreachable code"),
        bytecode::kJumpIfJSReceiverConstant => rt::fatal!(V8_Fatal, c"unreachable code"),
        bytecode::kJumpIfForInDoneConstant => rt::fatal!(V8_Fatal, c"unreachable code"),
        bytecode::kJumpIfToBooleanTrueConstant => rt::fatal!(V8_Fatal, c"unreachable code"),
        bytecode::kJumpIfToBooleanFalseConstant => rt::fatal!(V8_Fatal, c"unreachable code"),
        bytecode::kJumpIfToBooleanTrue => rt::fatal!(V8_Fatal, c"unreachable code"),
        bytecode::kJumpIfToBooleanFalse => rt::fatal!(V8_Fatal, c"unreachable code"),
        bytecode::kJumpIfTrue => rt::fatal!(V8_Fatal, c"unreachable code"),
        bytecode::kJumpIfFalse => rt::fatal!(V8_Fatal, c"unreachable code"),
        bytecode::kJumpIfNull => rt::fatal!(V8_Fatal, c"unreachable code"),
        bytecode::kJumpIfNotNull => rt::fatal!(V8_Fatal, c"unreachable code"),
        bytecode::kJumpIfUndefined => rt::fatal!(V8_Fatal, c"unreachable code"),
        bytecode::kJumpIfNotUndefined => rt::fatal!(V8_Fatal, c"unreachable code"),
        bytecode::kJumpIfUndefinedOrNull => rt::fatal!(V8_Fatal, c"unreachable code"),
        bytecode::kJumpIfJSReceiver => rt::fatal!(V8_Fatal, c"unreachable code"),
        bytecode::kJumpIfForInDone => rt::fatal!(V8_Fatal, c"unreachable code"),
        bytecode::kSwitchOnSmiNoFeedback => rt::fatal!(V8_Fatal, c"unreachable code"),
        bytecode::kForInEnumerate => rt::fatal!(V8_Fatal, c"unreachable code"),
        bytecode::kForInPrepare => rt::fatal!(V8_Fatal, c"unreachable code"),
        bytecode::kForInNext => rt::fatal!(V8_Fatal, c"unreachable code"),
        bytecode::kForInStep => rt::fatal!(V8_Fatal, c"unreachable code"),
        bytecode::kForOfNext => rt::fatal!(V8_Fatal, c"unreachable code"),
        bytecode::kSetPendingMessage => rt::fatal!(V8_Fatal, c"unreachable code"),
        bytecode::kThrow => rt::fatal!(V8_Fatal, c"unreachable code"),
        bytecode::kReThrow => rt::fatal!(V8_Fatal, c"unreachable code"),
        bytecode::kReturn => rt::fatal!(V8_Fatal, c"unreachable code"),
        bytecode::kThrowReferenceErrorIfTdzHole => rt::fatal!(V8_Fatal, c"unreachable code"),
        bytecode::kThrowSuperNotCalledIfTdzHole => rt::fatal!(V8_Fatal, c"unreachable code"),
        bytecode::kThrowSuperAlreadyCalledIfNotTdzHole => rt::fatal!(V8_Fatal, c"unreachable code"),
        bytecode::kThrowIfNotSuperConstructor => rt::fatal!(V8_Fatal, c"unreachable code"),
        bytecode::kSwitchOnGeneratorState => rt::fatal!(V8_Fatal, c"unreachable code"),
        bytecode::kSuspendGenerator => rt::fatal!(V8_Fatal, c"unreachable code"),
        bytecode::kResumeGenerator => rt::fatal!(V8_Fatal, c"unreachable code"),
        bytecode::kGetIterator => rt::fatal!(V8_Fatal, c"unreachable code"),
        bytecode::kArrayDestructure => rt::fatal!(V8_Fatal, c"unreachable code"),
        bytecode::kDebugger => rt::fatal!(V8_Fatal, c"unreachable code"),
        bytecode::kIncBlockCounter => rt::fatal!(V8_Fatal, c"unreachable code"),
        bytecode::kAbort => rt::fatal!(V8_Fatal, c"unreachable code"),
        _ => {
            // Others (the rest of the short stars, and the rest of the illegal range)
            // must not get their own handler generated. Rather, multiple entries in
            // the jump table point to those handlers.
            rt::fatal!(V8_Fatal, c"unreachable code")
        }
    }
}

pub unsafe fn GenerateBytecodeHandler(state: *mut CodeAssemblerState, bytecode: Bytecode, operand_scale: OperandScale) {
    match bytecode {
        bytecode::kWide => {
            WideAssembler::Generate(state, operand_scale);
        }
        bytecode::kExtraWide => {
            ExtraWideAssembler::Generate(state, operand_scale);
        }
        bytecode::kDebugBreakWide => {
            DebugBreakWideAssembler::Generate(state, operand_scale);
        }
        bytecode::kDebugBreakExtraWide => {
            DebugBreakExtraWideAssembler::Generate(state, operand_scale);
        }
        bytecode::kDebugBreak0 => {
            DebugBreak0Assembler::Generate(state, operand_scale);
        }
        bytecode::kDebugBreak1 => {
            DebugBreak1Assembler::Generate(state, operand_scale);
        }
        bytecode::kDebugBreak2 => {
            DebugBreak2Assembler::Generate(state, operand_scale);
        }
        bytecode::kDebugBreak3 => {
            DebugBreak3Assembler::Generate(state, operand_scale);
        }
        bytecode::kDebugBreak4 => {
            DebugBreak4Assembler::Generate(state, operand_scale);
        }
        bytecode::kDebugBreak5 => {
            DebugBreak5Assembler::Generate(state, operand_scale);
        }
        bytecode::kDebugBreak6 => {
            DebugBreak6Assembler::Generate(state, operand_scale);
        }
        bytecode::kLdar => {
            LdarAssembler::Generate(state, operand_scale);
        }
        bytecode::kLdaZero => {
            LdaZeroAssembler::Generate(state, operand_scale);
        }
        bytecode::kLdaSmi => {
            LdaSmiAssembler::Generate(state, operand_scale);
        }
        bytecode::kLdaUndefined => {
            LdaUndefinedAssembler::Generate(state, operand_scale);
        }
        bytecode::kLdaNull => {
            LdaNullAssembler::Generate(state, operand_scale);
        }
        bytecode::kLdaTheHole => {
            LdaTheHoleAssembler::Generate(state, operand_scale);
        }
        bytecode::kLdaTdzHole => {
            LdaTdzHoleAssembler::Generate(state, operand_scale);
        }
        bytecode::kLdaTrue => {
            LdaTrueAssembler::Generate(state, operand_scale);
        }
        bytecode::kLdaFalse => {
            LdaFalseAssembler::Generate(state, operand_scale);
        }
        bytecode::kLdaConstant => {
            LdaConstantAssembler::Generate(state, operand_scale);
        }
        bytecode::kLdaContextSlotNoCell => {
            LdaContextSlotNoCellAssembler::Generate(state, operand_scale);
        }
        bytecode::kLdaContextSlot => {
            LdaContextSlotAssembler::Generate(state, operand_scale);
        }
        bytecode::kLdaImmutableContextSlot => {
            LdaImmutableContextSlotAssembler::Generate(state, operand_scale);
        }
        bytecode::kLdaCurrentContextSlotNoCell => {
            LdaCurrentContextSlotNoCellAssembler::Generate(state, operand_scale);
        }
        bytecode::kLdaCurrentContextSlot => {
            LdaCurrentContextSlotAssembler::Generate(state, operand_scale);
        }
        bytecode::kLdaImmutableCurrentContextSlot => {
            LdaImmutableCurrentContextSlotAssembler::Generate(state, operand_scale);
        }
        bytecode::kStar => {
            StarAssembler::Generate(state, operand_scale);
        }
        bytecode::kMov => {
            MovAssembler::Generate(state, operand_scale);
        }
        bytecode::kPushContext => {
            PushContextAssembler::Generate(state, operand_scale);
        }
        bytecode::kPopContext => {
            PopContextAssembler::Generate(state, operand_scale);
        }
        bytecode::kTestReferenceEqual => {
            TestReferenceEqualAssembler::Generate(state, operand_scale);
        }
        bytecode::kTestUndetectable => {
            TestUndetectableAssembler::Generate(state, operand_scale);
        }
        bytecode::kTestNull => {
            TestNullAssembler::Generate(state, operand_scale);
        }
        bytecode::kTestUndefined => {
            TestUndefinedAssembler::Generate(state, operand_scale);
        }
        bytecode::kTestTypeOf => {
            TestTypeOfAssembler::Generate(state, operand_scale);
        }
        bytecode::kLdaGlobal => {
            LdaGlobalAssembler::Generate(state, operand_scale);
        }
        bytecode::kLdaGlobalInsideTypeof => {
            LdaGlobalInsideTypeofAssembler::Generate(state, operand_scale);
        }
        bytecode::kStaGlobal => {
            StaGlobalAssembler::Generate(state, operand_scale);
        }
        bytecode::kStaContextSlotNoCell => {
            StaContextSlotNoCellAssembler::Generate(state, operand_scale);
        }
        bytecode::kStaCurrentContextSlotNoCell => {
            StaCurrentContextSlotNoCellAssembler::Generate(state, operand_scale);
        }
        bytecode::kStaContextSlot => {
            StaContextSlotAssembler::Generate(state, operand_scale);
        }
        bytecode::kStaCurrentContextSlot => {
            StaCurrentContextSlotAssembler::Generate(state, operand_scale);
        }
        bytecode::kLdaLookupSlot => {
            LdaLookupSlotAssembler::Generate(state, operand_scale);
        }
        bytecode::kLdaLookupContextSlotNoCell => {
            LdaLookupContextSlotNoCellAssembler::Generate(state, operand_scale);
        }
        bytecode::kLdaLookupContextSlot => {
            LdaLookupContextSlotAssembler::Generate(state, operand_scale);
        }
        bytecode::kLdaLookupGlobalSlot => {
            LdaLookupGlobalSlotAssembler::Generate(state, operand_scale);
        }
        bytecode::kLdaLookupSlotInsideTypeof => {
            LdaLookupSlotInsideTypeofAssembler::Generate(state, operand_scale);
        }
        bytecode::kLdaLookupContextSlotNoCellInsideTypeof => {
            LdaLookupContextSlotNoCellInsideTypeofAssembler::Generate(state, operand_scale);
        }
        bytecode::kLdaLookupContextSlotInsideTypeof => {
            LdaLookupContextSlotInsideTypeofAssembler::Generate(state, operand_scale);
        }
        bytecode::kLdaLookupGlobalSlotInsideTypeof => {
            LdaLookupGlobalSlotInsideTypeofAssembler::Generate(state, operand_scale);
        }
        bytecode::kStaLookupSlot => {
            StaLookupSlotAssembler::Generate(state, operand_scale);
        }
        bytecode::kGetNamedProperty => {
            GetNamedPropertyAssembler::Generate(state, operand_scale);
        }
        bytecode::kGetNamedPropertyFromSuper => {
            GetNamedPropertyFromSuperAssembler::Generate(state, operand_scale);
        }
        bytecode::kGetKeyedProperty => {
            GetKeyedPropertyAssembler::Generate(state, operand_scale);
        }
        bytecode::kGetEnumeratedKeyedProperty => {
            GetEnumeratedKeyedPropertyAssembler::Generate(state, operand_scale);
        }
        bytecode::kGetPrivateField => {
            GetPrivateFieldAssembler::Generate(state, operand_scale);
        }
        bytecode::kLdaModuleVariable => {
            LdaModuleVariableAssembler::Generate(state, operand_scale);
        }
        bytecode::kStaModuleVariable => {
            StaModuleVariableAssembler::Generate(state, operand_scale);
        }
        bytecode::kSetNamedProperty => {
            SetNamedPropertyAssembler::Generate(state, operand_scale);
        }
        bytecode::kDefineNamedOwnProperty => {
            DefineNamedOwnPropertyAssembler::Generate(state, operand_scale);
        }
        bytecode::kDefineNamedOwnPropertyInLiteral => {
            DefineNamedOwnPropertyInLiteralAssembler::Generate(state, operand_scale);
        }
        bytecode::kSetKeyedProperty => {
            SetKeyedPropertyAssembler::Generate(state, operand_scale);
        }
        bytecode::kDefineKeyedOwnProperty => {
            DefineKeyedOwnPropertyAssembler::Generate(state, operand_scale);
        }
        bytecode::kStaInArrayLiteral => {
            StaInArrayLiteralAssembler::Generate(state, operand_scale);
        }
        bytecode::kDefineKeyedOwnPropertyInLiteral => {
            DefineKeyedOwnPropertyInLiteralAssembler::Generate(state, operand_scale);
        }
        bytecode::kSetPrototypeProperties => {
            SetPrototypePropertiesAssembler::Generate(state, operand_scale);
        }
        bytecode::kSetPrivateField => {
            SetPrivateFieldAssembler::Generate(state, operand_scale);
        }
        bytecode::kAdd => {
            AddAssembler::Generate(state, operand_scale);
        }
        bytecode::kSub => {
            SubAssembler::Generate(state, operand_scale);
        }
        bytecode::kMul => {
            MulAssembler::Generate(state, operand_scale);
        }
        bytecode::kDiv => {
            DivAssembler::Generate(state, operand_scale);
        }
        bytecode::kMod => {
            ModAssembler::Generate(state, operand_scale);
        }
        bytecode::kExp => {
            ExpAssembler::Generate(state, operand_scale);
        }
        bytecode::kBitwiseOr => {
            BitwiseOrAssembler::Generate(state, operand_scale);
        }
        bytecode::kBitwiseXor => {
            BitwiseXorAssembler::Generate(state, operand_scale);
        }
        bytecode::kBitwiseAnd => {
            BitwiseAndAssembler::Generate(state, operand_scale);
        }
        bytecode::kShiftLeft => {
            ShiftLeftAssembler::Generate(state, operand_scale);
        }
        bytecode::kShiftRight => {
            ShiftRightAssembler::Generate(state, operand_scale);
        }
        bytecode::kShiftRightLogical => {
            ShiftRightLogicalAssembler::Generate(state, operand_scale);
        }
        bytecode::kAdd_StringConstant_Internalize => {
            Add_StringConstant_InternalizeAssembler::Generate(state, operand_scale);
        }
        bytecode::kAddSmi => {
            AddSmiAssembler::Generate(state, operand_scale);
        }
        bytecode::kSubSmi => {
            SubSmiAssembler::Generate(state, operand_scale);
        }
        bytecode::kMulSmi => {
            MulSmiAssembler::Generate(state, operand_scale);
        }
        bytecode::kDivSmi => {
            DivSmiAssembler::Generate(state, operand_scale);
        }
        bytecode::kModSmi => {
            ModSmiAssembler::Generate(state, operand_scale);
        }
        bytecode::kExpSmi => {
            ExpSmiAssembler::Generate(state, operand_scale);
        }
        bytecode::kBitwiseOrSmi => {
            BitwiseOrSmiAssembler::Generate(state, operand_scale);
        }
        bytecode::kBitwiseXorSmi => {
            BitwiseXorSmiAssembler::Generate(state, operand_scale);
        }
        bytecode::kBitwiseAndSmi => {
            BitwiseAndSmiAssembler::Generate(state, operand_scale);
        }
        bytecode::kShiftLeftSmi => {
            ShiftLeftSmiAssembler::Generate(state, operand_scale);
        }
        bytecode::kShiftRightSmi => {
            ShiftRightSmiAssembler::Generate(state, operand_scale);
        }
        bytecode::kShiftRightLogicalSmi => {
            ShiftRightLogicalSmiAssembler::Generate(state, operand_scale);
        }
        bytecode::kInc => {
            IncAssembler::Generate(state, operand_scale);
        }
        bytecode::kDec => {
            DecAssembler::Generate(state, operand_scale);
        }
        bytecode::kNegate => {
            NegateAssembler::Generate(state, operand_scale);
        }
        bytecode::kBitwiseNot => {
            BitwiseNotAssembler::Generate(state, operand_scale);
        }
        bytecode::kToBooleanLogicalNot => {
            ToBooleanLogicalNotAssembler::Generate(state, operand_scale);
        }
        bytecode::kLogicalNot => {
            LogicalNotAssembler::Generate(state, operand_scale);
        }
        bytecode::kTypeOf => {
            TypeOfAssembler::Generate(state, operand_scale);
        }
        bytecode::kDeletePropertyStrict => {
            DeletePropertyStrictAssembler::Generate(state, operand_scale);
        }
        bytecode::kDeletePropertySloppy => {
            DeletePropertySloppyAssembler::Generate(state, operand_scale);
        }
        bytecode::kGetSuperConstructor => {
            GetSuperConstructorAssembler::Generate(state, operand_scale);
        }
        bytecode::kFindNonDefaultConstructorOrConstruct => {
            FindNonDefaultConstructorOrConstructAssembler::Generate(state, operand_scale);
        }
        bytecode::kCallAnyReceiver => {
            CallAnyReceiverAssembler::Generate(state, operand_scale);
        }
        bytecode::kCallProperty => {
            CallPropertyAssembler::Generate(state, operand_scale);
        }
        bytecode::kCallProperty0 => {
            CallProperty0Assembler::Generate(state, operand_scale);
        }
        bytecode::kCallProperty1 => {
            CallProperty1Assembler::Generate(state, operand_scale);
        }
        bytecode::kCallProperty2 => {
            CallProperty2Assembler::Generate(state, operand_scale);
        }
        bytecode::kCallUndefinedReceiver => {
            CallUndefinedReceiverAssembler::Generate(state, operand_scale);
        }
        bytecode::kCallUndefinedReceiver0 => {
            CallUndefinedReceiver0Assembler::Generate(state, operand_scale);
        }
        bytecode::kCallUndefinedReceiver1 => {
            CallUndefinedReceiver1Assembler::Generate(state, operand_scale);
        }
        bytecode::kCallUndefinedReceiver2 => {
            CallUndefinedReceiver2Assembler::Generate(state, operand_scale);
        }
        bytecode::kCallWithSpread => {
            CallWithSpreadAssembler::Generate(state, operand_scale);
        }
        bytecode::kCallRuntime => {
            CallRuntimeAssembler::Generate(state, operand_scale);
        }
        bytecode::kCallRuntimeForPair => {
            CallRuntimeForPairAssembler::Generate(state, operand_scale);
        }
        bytecode::kCallJSRuntime => {
            CallJSRuntimeAssembler::Generate(state, operand_scale);
        }
        bytecode::kInvokeIntrinsic => {
            InvokeIntrinsicAssembler::Generate(state, operand_scale);
        }
        bytecode::kConstruct => {
            ConstructAssembler::Generate(state, operand_scale);
        }
        bytecode::kConstructWithSpread => {
            ConstructWithSpreadAssembler::Generate(state, operand_scale);
        }
        bytecode::kConstructForwardAllArgs => {
            ConstructForwardAllArgsAssembler::Generate(state, operand_scale);
        }
        bytecode::kTestEqual => {
            TestEqualAssembler::Generate(state, operand_scale);
        }
        bytecode::kTestEqualStrict => {
            TestEqualStrictAssembler::Generate(state, operand_scale);
        }
        bytecode::kTestLessThan => {
            TestLessThanAssembler::Generate(state, operand_scale);
        }
        bytecode::kTestGreaterThan => {
            TestGreaterThanAssembler::Generate(state, operand_scale);
        }
        bytecode::kTestLessThanOrEqual => {
            TestLessThanOrEqualAssembler::Generate(state, operand_scale);
        }
        bytecode::kTestGreaterThanOrEqual => {
            TestGreaterThanOrEqualAssembler::Generate(state, operand_scale);
        }
        bytecode::kTestInstanceOf => {
            TestInstanceOfAssembler::Generate(state, operand_scale);
        }
        bytecode::kTestIn => {
            TestInAssembler::Generate(state, operand_scale);
        }
        bytecode::kToName => {
            ToNameAssembler::Generate(state, operand_scale);
        }
        bytecode::kToNumber => {
            ToNumberAssembler::Generate(state, operand_scale);
        }
        bytecode::kToNumeric => {
            ToNumericAssembler::Generate(state, operand_scale);
        }
        bytecode::kToObject => {
            ToObjectAssembler::Generate(state, operand_scale);
        }
        bytecode::kToString => {
            ToStringAssembler::Generate(state, operand_scale);
        }
        bytecode::kToBoolean => {
            ToBooleanAssembler::Generate(state, operand_scale);
        }
        bytecode::kCreateRegExpLiteral => {
            CreateRegExpLiteralAssembler::Generate(state, operand_scale);
        }
        bytecode::kCreateArrayLiteral => {
            CreateArrayLiteralAssembler::Generate(state, operand_scale);
        }
        bytecode::kCreateArrayFromIterable => {
            CreateArrayFromIterableAssembler::Generate(state, operand_scale);
        }
        bytecode::kCreateEmptyArrayLiteral => {
            CreateEmptyArrayLiteralAssembler::Generate(state, operand_scale);
        }
        bytecode::kCreateObjectLiteral => {
            CreateObjectLiteralAssembler::Generate(state, operand_scale);
        }
        bytecode::kCreateEmptyObjectLiteral => {
            CreateEmptyObjectLiteralAssembler::Generate(state, operand_scale);
        }
        bytecode::kCloneObject => {
            CloneObjectAssembler::Generate(state, operand_scale);
        }
        bytecode::kGetTemplateObject => {
            GetTemplateObjectAssembler::Generate(state, operand_scale);
        }
        bytecode::kCreateClosure => {
            CreateClosureAssembler::Generate(state, operand_scale);
        }
        bytecode::kCreateBlockContext => {
            CreateBlockContextAssembler::Generate(state, operand_scale);
        }
        bytecode::kCreateCatchContext => {
            CreateCatchContextAssembler::Generate(state, operand_scale);
        }
        bytecode::kCreateFunctionContext => {
            CreateFunctionContextAssembler::Generate(state, operand_scale);
        }
        bytecode::kCreateFunctionContextWithCells => {
            CreateFunctionContextWithCellsAssembler::Generate(state, operand_scale);
        }
        bytecode::kCreateEvalContext => {
            CreateEvalContextAssembler::Generate(state, operand_scale);
        }
        bytecode::kCreateWithContext => {
            CreateWithContextAssembler::Generate(state, operand_scale);
        }
        bytecode::kCreateMappedArguments => {
            CreateMappedArgumentsAssembler::Generate(state, operand_scale);
        }
        bytecode::kCreateUnmappedArguments => {
            CreateUnmappedArgumentsAssembler::Generate(state, operand_scale);
        }
        bytecode::kCreateRestParameter => {
            CreateRestParameterAssembler::Generate(state, operand_scale);
        }
        bytecode::kJumpLoop => {
            JumpLoopAssembler::Generate(state, operand_scale);
        }
        bytecode::kJump => {
            JumpAssembler::Generate(state, operand_scale);
        }
        bytecode::kJumpConstant => {
            JumpConstantAssembler::Generate(state, operand_scale);
        }
        bytecode::kJumpIfNullConstant => {
            JumpIfNullConstantAssembler::Generate(state, operand_scale);
        }
        bytecode::kJumpIfNotNullConstant => {
            JumpIfNotNullConstantAssembler::Generate(state, operand_scale);
        }
        bytecode::kJumpIfUndefinedConstant => {
            JumpIfUndefinedConstantAssembler::Generate(state, operand_scale);
        }
        bytecode::kJumpIfNotUndefinedConstant => {
            JumpIfNotUndefinedConstantAssembler::Generate(state, operand_scale);
        }
        bytecode::kJumpIfUndefinedOrNullConstant => {
            JumpIfUndefinedOrNullConstantAssembler::Generate(state, operand_scale);
        }
        bytecode::kJumpIfTrueConstant => {
            JumpIfTrueConstantAssembler::Generate(state, operand_scale);
        }
        bytecode::kJumpIfFalseConstant => {
            JumpIfFalseConstantAssembler::Generate(state, operand_scale);
        }
        bytecode::kJumpIfJSReceiverConstant => {
            JumpIfJSReceiverConstantAssembler::Generate(state, operand_scale);
        }
        bytecode::kJumpIfForInDoneConstant => {
            JumpIfForInDoneConstantAssembler::Generate(state, operand_scale);
        }
        bytecode::kJumpIfToBooleanTrueConstant => {
            JumpIfToBooleanTrueConstantAssembler::Generate(state, operand_scale);
        }
        bytecode::kJumpIfToBooleanFalseConstant => {
            JumpIfToBooleanFalseConstantAssembler::Generate(state, operand_scale);
        }
        bytecode::kJumpIfToBooleanTrue => {
            JumpIfToBooleanTrueAssembler::Generate(state, operand_scale);
        }
        bytecode::kJumpIfToBooleanFalse => {
            JumpIfToBooleanFalseAssembler::Generate(state, operand_scale);
        }
        bytecode::kJumpIfTrue => {
            JumpIfTrueAssembler::Generate(state, operand_scale);
        }
        bytecode::kJumpIfFalse => {
            JumpIfFalseAssembler::Generate(state, operand_scale);
        }
        bytecode::kJumpIfNull => {
            JumpIfNullAssembler::Generate(state, operand_scale);
        }
        bytecode::kJumpIfNotNull => {
            JumpIfNotNullAssembler::Generate(state, operand_scale);
        }
        bytecode::kJumpIfUndefined => {
            JumpIfUndefinedAssembler::Generate(state, operand_scale);
        }
        bytecode::kJumpIfNotUndefined => {
            JumpIfNotUndefinedAssembler::Generate(state, operand_scale);
        }
        bytecode::kJumpIfUndefinedOrNull => {
            JumpIfUndefinedOrNullAssembler::Generate(state, operand_scale);
        }
        bytecode::kJumpIfJSReceiver => {
            JumpIfJSReceiverAssembler::Generate(state, operand_scale);
        }
        bytecode::kJumpIfForInDone => {
            JumpIfForInDoneAssembler::Generate(state, operand_scale);
        }
        bytecode::kSwitchOnSmiNoFeedback => {
            SwitchOnSmiNoFeedbackAssembler::Generate(state, operand_scale);
        }
        bytecode::kForInEnumerate => {
            ForInEnumerateAssembler::Generate(state, operand_scale);
        }
        bytecode::kForInPrepare => {
            ForInPrepareAssembler::Generate(state, operand_scale);
        }
        bytecode::kForInNext => {
            ForInNextAssembler::Generate(state, operand_scale);
        }
        bytecode::kForInStep => {
            ForInStepAssembler::Generate(state, operand_scale);
        }
        bytecode::kForOfNext => {
            ForOfNextAssembler::Generate(state, operand_scale);
        }
        bytecode::kSetPendingMessage => {
            SetPendingMessageAssembler::Generate(state, operand_scale);
        }
        bytecode::kThrow => {
            ThrowAssembler::Generate(state, operand_scale);
        }
        bytecode::kReThrow => {
            ReThrowAssembler::Generate(state, operand_scale);
        }
        bytecode::kReturn => {
            ReturnAssembler::Generate(state, operand_scale);
        }
        bytecode::kThrowReferenceErrorIfTdzHole => {
            ThrowReferenceErrorIfTdzHoleAssembler::Generate(state, operand_scale);
        }
        bytecode::kThrowSuperNotCalledIfTdzHole => {
            ThrowSuperNotCalledIfTdzHoleAssembler::Generate(state, operand_scale);
        }
        bytecode::kThrowSuperAlreadyCalledIfNotTdzHole => {
            ThrowSuperAlreadyCalledIfNotTdzHoleAssembler::Generate(state, operand_scale);
        }
        bytecode::kThrowIfNotSuperConstructor => {
            ThrowIfNotSuperConstructorAssembler::Generate(state, operand_scale);
        }
        bytecode::kSwitchOnGeneratorState => {
            SwitchOnGeneratorStateAssembler::Generate(state, operand_scale);
        }
        bytecode::kSuspendGenerator => {
            SuspendGeneratorAssembler::Generate(state, operand_scale);
        }
        bytecode::kResumeGenerator => {
            ResumeGeneratorAssembler::Generate(state, operand_scale);
        }
        bytecode::kGetIterator => {
            GetIteratorAssembler::Generate(state, operand_scale);
        }
        bytecode::kArrayDestructure => {
            ArrayDestructureAssembler::Generate(state, operand_scale);
        }
        bytecode::kDebugger => {
            DebuggerAssembler::Generate(state, operand_scale);
        }
        bytecode::kIncBlockCounter => {
            IncBlockCounterAssembler::Generate(state, operand_scale);
        }
        bytecode::kAbort => {
            AbortAssembler::Generate(state, operand_scale);
        }
        bytecode::kIllegal => {
            IllegalAssembler::Generate(state, operand_scale);
        }
        bytecode::kStar0 => {
            Star0Assembler::Generate(state, operand_scale);
        }
        _ => {
            // Others (the rest of the short stars, and the rest of the illegal range)
            // must not get their own handler generated. Rather, multiple entries in
            // the jump table point to those handlers.
            rt::fatal!(V8_Fatal, c"unreachable code");
        }
    }
}
