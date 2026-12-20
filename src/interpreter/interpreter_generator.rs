// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/interpreter/interpreter-generator.cc

use crate::builtin_definitions::builtin;
use crate::gen_::torque_generated::exported_macros_assembler::TorqueGeneratedExportedMacrosAssembler;
use crate::include::v8_source_location::SourceLocation;
use crate::lib::__optional::nullopt_t::nullopt;
use crate::lib::source_location::source_location;
use crate::src::base::bit_field::{BitField_bool_0_1_u8, BitField_bool_1_1_u8};
use crate::src::base::logging::V8_Fatal;
use crate::src::builtins::builtins::Builtin;
use crate::src::builtins::builtins_constructor_gen::ConstructorBuiltinsAssembler;
use crate::src::builtins::copies::lib::__functional::function::{
    __Cr_function_fn_049ba, __Cr_function_fn_07a3a, __Cr_function_fn_73995, __Cr_function_fn_964f8,
    __Cr_function_fn_a1118, __Cr_function_fn_baa93,
};
use crate::src::builtins::copies::lib::__optional::optional::{
    optional_TNode_HeapObject, optional_TNode_JSAny, optional_TNode_UintPtrT,
};
use crate::src::builtins::copies::lib::__utility::pair::pair_TNode_Object_TNode_Object;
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
use crate::src::builtins::copies::lib::tuple::{tie_TNode_Object_TNode_Object, tuple_TNode_Object_ref_0e94};
use crate::src::builtins::copies::src::base::flags::Flags_AllocationFlag_u8;
use crate::src::builtins::copies::src::codegen::tnode::{
    TNode_51b6, TNode_741b, TNode_Name, TNode_Union_FeedbackVector_Undefined,
};
use crate::src::builtins::copies::src::compiler::code_assembler::{
    CodeAssembler_CheckedNode_HeapObject_1, CodeAssembler_CheckedNode_Object_1,
    CodeAssembler_CheckedNode_Union_FeedbackVector_Undefined_1, TypedCodeAssemblerVariable_Boolean,
    TypedCodeAssemblerVariable_HeapObject, TypedCodeAssemblerVariable_JSAny, TypedCodeAssemblerVariable_JSArray,
    TypedCodeAssemblerVariable_JSRegExp, TypedCodeAssemblerVariable_Smi,
};
use crate::src::codegen::bailout_reason::abort_reason;
use crate::src::codegen::code_stub_assembler::{CodeStubAssembler, code_stub_assembler_allocation_flag};
use crate::src::codegen::tnode::{
    TNode_0ae0, TNode_Boolean, TNode_Context, TNode_False, TNode_FixedArray, TNode_HeapObject, TNode_Int32T,
    TNode_IntegralT, TNode_JSAny, TNode_JSObject, TNode_MaybeObject, TNode_Number, TNode_Object, TNode_Smi,
    TNode_TaggedIndex, TNode_True, TNode_Word32T, TNode_WordT,
};
use crate::src::common::globals::{
    ContextMode, ConvertReceiverMode, EVAL_SCOPE, FUNCTION_SCOPE, TRACK_ALLOCATION_SITE, TypeofMode,
    add_string_constant_and_internalize_variant, branch_hint, context_mode, convert_receiver_mode, for_in_feedback,
    goto_hint, kEmbeddedFeedbackOperandIndex, kUnaryEmbeddedFeedbackOperandIndex, language_mode, typeof_mode,
};
use crate::src::common::operation::{Operation, operation};
use crate::src::compiler::code_assembler::{
    CodeAssembler, CodeAssemblerLabel, CodeAssemblerState, CodeAssemblerVariable,
    CodeAssembler_MessageWithSourceLocation, ScopedExceptionHandler, TypedCodeAssemblerVariable_Object, check_bounds,
};
use crate::src::compiler::turboshaft::graph::Graph;
use crate::src::compiler::turboshaft::phase::PipelineData;
use crate::src::copies::lib::__functional::function::{__Cr_function_fn_64ad2, __Cr_function_fn_b4b16};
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
use crate::src::objects::cell::Cell;
use crate::src::objects::contexts::Context;
use crate::src::objects::elements_kind::GetInitialFastElementsKind;
use crate::src::objects::feedback_vector::{UpdateFeedbackMode, update_feedback_mode};
use crate::src::objects::instance_type::FOR_IN_ENUMERATOR_HOLDER_TYPE;
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_generator::JSGeneratorObject;
use crate::src::objects::objects::object_conversion;
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::objects::smi::Smi;
use crate::src::objects::source_text_module::SourceTextModule;
use crate::src::objects::struct_::ObjectTraits_ForInEnumeratorHolder;
use crate::src::runtime::runtime::{Runtime, Runtime_FunctionId};
use crate::src::zone::zone::Zone;
use std::mem::offset_of;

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
        let mut assembler = rt::room!(Self);
        Self::ctor(&raw mut assembler, state, bytecode::kLdaZero, scale);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"LdaZero".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            71,
        );
        Self::GenerateImpl(&raw mut assembler);
    }

    pub unsafe fn GenerateImpl(this: *mut Self) {
        let zero_value = CodeAssembler::NumberConstant(this as *mut CodeAssembler, 0.0);
        InterpreterAssembler::SetAccumulator(this as *mut InterpreterAssembler, TNode_Object::new_Number(zero_value));
        InterpreterAssembler::Dispatch(this as *mut InterpreterAssembler);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::ctor(this as *mut InterpreterAssembler, state, bytecode, scale);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { InterpreterAssembler::dtor(this as *mut InterpreterAssembler); }
}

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
        let mut assembler = rt::room!(Self);
        Self::ctor(&raw mut assembler, state, bytecode::kLdaSmi, scale);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"LdaSmi".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            80,
        );
        Self::GenerateImpl(&raw mut assembler);
    }

    pub unsafe fn GenerateImpl(this: *mut Self) {
        let smi_int = InterpreterAssembler::BytecodeOperandImmSmi(this as *mut InterpreterAssembler, 0);
        InterpreterAssembler::SetAccumulator(this as *mut InterpreterAssembler, TNode_Object::new_Smi(smi_int));
        InterpreterAssembler::Dispatch(this as *mut InterpreterAssembler);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::ctor(this as *mut InterpreterAssembler, state, bytecode, scale);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { InterpreterAssembler::dtor(this as *mut InterpreterAssembler); }
}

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
        let mut assembler = rt::room!(Self);
        Self::ctor(&raw mut assembler, state, bytecode::kLdaConstant, scale);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"LdaConstant".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            89,
        );
        Self::GenerateImpl(&raw mut assembler);
    }

    pub unsafe fn GenerateImpl(this: *mut Self) {
        let constant = InterpreterAssembler::LoadConstantPoolEntryAtOperandIndex(this as *mut InterpreterAssembler, 0);
        InterpreterAssembler::SetAccumulator(this as *mut InterpreterAssembler, constant);
        InterpreterAssembler::Dispatch(this as *mut InterpreterAssembler);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::ctor(this as *mut InterpreterAssembler, state, bytecode, scale);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { InterpreterAssembler::dtor(this as *mut InterpreterAssembler); }
}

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
        let mut assembler = rt::room!(Self);
        Self::ctor(&raw mut assembler, state, bytecode::kLdaUndefined, scale);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"LdaUndefined".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            98,
        );
        Self::GenerateImpl(&raw mut assembler);
    }

    pub unsafe fn GenerateImpl(this: *mut Self) {
        InterpreterAssembler::SetAccumulator(
            this as *mut InterpreterAssembler,
            TNode_Object::new_ReadOnly_Undefined(CodeStubAssembler::UndefinedConstant(this as *mut CodeStubAssembler)),
        );
        InterpreterAssembler::Dispatch(this as *mut InterpreterAssembler);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::ctor(this as *mut InterpreterAssembler, state, bytecode, scale);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { InterpreterAssembler::dtor(this as *mut InterpreterAssembler); }
}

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
        let mut assembler = rt::room!(Self);
        Self::ctor(&raw mut assembler, state, bytecode::kLdaNull, scale);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"LdaNull".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            106,
        );
        Self::GenerateImpl(&raw mut assembler);
    }

    pub unsafe fn GenerateImpl(this: *mut Self) {
        InterpreterAssembler::SetAccumulator(
            this as *mut InterpreterAssembler,
            TNode_Object::new_ReadOnly_Null(CodeStubAssembler::NullConstant(this as *mut CodeStubAssembler)),
        );
        InterpreterAssembler::Dispatch(this as *mut InterpreterAssembler);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::ctor(this as *mut InterpreterAssembler, state, bytecode, scale);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { InterpreterAssembler::dtor(this as *mut InterpreterAssembler); }
}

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
        let mut assembler = rt::room!(Self);
        Self::ctor(&raw mut assembler, state, bytecode::kLdaTheHole, scale);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"LdaTheHole".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            114,
        );
        Self::GenerateImpl(&raw mut assembler);
    }

    pub unsafe fn GenerateImpl(this: *mut Self) {
        InterpreterAssembler::SetAccumulator(
            this as *mut InterpreterAssembler,
            TNode_Object::new_ReadOnly_TheHole(CodeStubAssembler::TheHoleConstant(this as *mut CodeStubAssembler)),
        );
        InterpreterAssembler::Dispatch(this as *mut InterpreterAssembler);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::ctor(this as *mut InterpreterAssembler, state, bytecode, scale);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { InterpreterAssembler::dtor(this as *mut InterpreterAssembler); }
}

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
        let mut assembler = rt::room!(Self);
        Self::ctor(&raw mut assembler, state, bytecode::kLdaTdzHole, scale);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"LdaTdzHole".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            122,
        );
        Self::GenerateImpl(&raw mut assembler);
    }

    pub unsafe fn GenerateImpl(this: *mut Self) {
        InterpreterAssembler::SetAccumulator(
            this as *mut InterpreterAssembler,
            TNode_Object::new_ReadOnly_TdzHole(CodeStubAssembler::TdzHoleConstant(this as *mut CodeStubAssembler)),
        );
        InterpreterAssembler::Dispatch(this as *mut InterpreterAssembler);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::ctor(this as *mut InterpreterAssembler, state, bytecode, scale);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { InterpreterAssembler::dtor(this as *mut InterpreterAssembler); }
}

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
        let mut assembler = rt::room!(Self);
        Self::ctor(&raw mut assembler, state, bytecode::kLdaTrue, scale);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"LdaTrue".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            130,
        );
        Self::GenerateImpl(&raw mut assembler);
    }

    pub unsafe fn GenerateImpl(this: *mut Self) {
        InterpreterAssembler::SetAccumulator(
            this as *mut InterpreterAssembler,
            TNode_Object::new_ReadOnly_True(CodeStubAssembler::TrueConstant(this as *mut CodeStubAssembler)),
        );
        InterpreterAssembler::Dispatch(this as *mut InterpreterAssembler);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::ctor(this as *mut InterpreterAssembler, state, bytecode, scale);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { InterpreterAssembler::dtor(this as *mut InterpreterAssembler); }
}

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
        let mut assembler = rt::room!(Self);
        Self::ctor(&raw mut assembler, state, bytecode::kLdaFalse, scale);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"LdaFalse".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            138,
        );
        Self::GenerateImpl(&raw mut assembler);
    }

    pub unsafe fn GenerateImpl(this: *mut Self) {
        InterpreterAssembler::SetAccumulator(
            this as *mut InterpreterAssembler,
            TNode_Object::new_ReadOnly_False(CodeStubAssembler::FalseConstant(this as *mut CodeStubAssembler)),
        );
        InterpreterAssembler::Dispatch(this as *mut InterpreterAssembler);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::ctor(this as *mut InterpreterAssembler, state, bytecode, scale);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { InterpreterAssembler::dtor(this as *mut InterpreterAssembler); }
}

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
        let mut assembler = rt::room!(Self);
        Self::ctor(&raw mut assembler, state, bytecode::kLdar, scale);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"Ldar".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            146,
        );
        Self::GenerateImpl(&raw mut assembler);
    }

    pub unsafe fn GenerateImpl(this: *mut Self) {
        let value = InterpreterAssembler::LoadRegisterAtOperandIndex(this as *mut InterpreterAssembler, 0);
        InterpreterAssembler::SetAccumulator(this as *mut InterpreterAssembler, value);
        InterpreterAssembler::Dispatch(this as *mut InterpreterAssembler);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::ctor(this as *mut InterpreterAssembler, state, bytecode, scale);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { InterpreterAssembler::dtor(this as *mut InterpreterAssembler); }
}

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
        let mut assembler = rt::room!(Self);
        Self::ctor(&raw mut assembler, state, bytecode::kStar, scale);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"Star".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            155,
        );
        Self::GenerateImpl(&raw mut assembler);
    }

    pub unsafe fn GenerateImpl(this: *mut Self) {
        let accumulator = InterpreterAssembler::GetAccumulator(this as *mut InterpreterAssembler);
        InterpreterAssembler::StoreRegisterAtOperandIndex(this as *mut InterpreterAssembler, accumulator, 0);
        InterpreterAssembler::Dispatch(this as *mut InterpreterAssembler);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::ctor(this as *mut InterpreterAssembler, state, bytecode, scale);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { InterpreterAssembler::dtor(this as *mut InterpreterAssembler); }
}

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
        let mut assembler = rt::room!(Self);
        Self::ctor(&raw mut assembler, state, bytecode::kStar0, scale);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"Star0".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            168,
        );
        Self::GenerateImpl(&raw mut assembler);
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
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { InterpreterAssembler::dtor(this as *mut InterpreterAssembler); }
}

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
        let mut assembler = rt::room!(Self);
        Self::ctor(&raw mut assembler, state, bytecode::kMov, scale);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"Mov".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            178,
        );
        Self::GenerateImpl(&raw mut assembler);
    }

    pub unsafe fn GenerateImpl(this: *mut Self) {
        let src_value = InterpreterAssembler::LoadRegisterAtOperandIndex(this as *mut InterpreterAssembler, 0);
        InterpreterAssembler::StoreRegisterAtOperandIndex(this as *mut InterpreterAssembler, src_value, 1);
        InterpreterAssembler::Dispatch(this as *mut InterpreterAssembler);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::ctor(this as *mut InterpreterAssembler, state, bytecode, scale);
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
        let mut accessor_asm = rt::room!(AccessorAssembler);
        AccessorAssembler::ctor(&raw mut accessor_asm, CodeAssembler::state(this as *mut CodeAssembler));
        let _accessor_asm = rt::guard(&raw mut accessor_asm);
        let mut exit_point: ExitPoint = {
            rt::large_temp!(t_1, __Cr_function_fn_b4b16);
            __Cr_function_fn_b4b16::__Cr_ctor_Lambda_void_Lambda_647_5976c(
                t_1.p(),
                InterpreterLoadGlobalAssembler_LdaGlobal_Lambda_196 { this_: this },
            );
            ExitPoint::new_function_fn_ref(this as *mut CodeStubAssembler, t_1.live())
        };
        let _exit_point = rt::guard(&raw mut exit_point);
        rt::large!(lazy_slot, __Cr_function_fn_049ba);
        __Cr_function_fn_049ba::__Cr_ctor_Lambda_void_Lambda_647_daf2c(
            lazy_slot,
            InterpreterLoadGlobalAssembler_LdaGlobal_Lambda_201 { this_: this, slot_operand_index },
        );
        let _lazy_slot = rt::guard(lazy_slot);
        rt::large!(lazy_context, __Cr_function_fn_baa93);
        __Cr_function_fn_baa93::__Cr_ctor_Lambda_void_Lambda_647_10d50(
            lazy_context,
            InterpreterLoadGlobalAssembler_LdaGlobal_Lambda_205 { this_: this },
        );
        let _lazy_context = rt::guard(lazy_context);
        rt::large!(lazy_name, __Cr_function_fn_07a3a);
        __Cr_function_fn_07a3a::__Cr_ctor_Lambda_void_Lambda_647_31ba3(
            lazy_name,
            InterpreterLoadGlobalAssembler_LdaGlobal_Lambda_207 { this_: this, name_operand_index },
        );
        let _lazy_name = rt::guard(lazy_name);
        AccessorAssembler::LoadGlobalIC(
            &raw mut accessor_asm,
            TNode_HeapObject::new_Union_FeedbackVector_Undefined(maybe_feedback_vector),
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
    pub unsafe fn call(this: *const Self, result: TNode_Object) {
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
    pub unsafe fn call(this: *const Self) -> TNode_TaggedIndex {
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
    pub unsafe fn call(this: *const Self) -> TNode_Context {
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
    pub unsafe fn call(this: *const Self) -> TNode_Name {
        let name = CodeAssembler_CheckedNode_Object_1::to_TNode_Name_Name(&mut CodeAssembler::Cast_Object(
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
        let mut assembler = rt::room!(Self);
        Self::ctor(&raw mut assembler, state, bytecode::kLdaGlobal, scale);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"LdaGlobal".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            222,
        );
        Self::GenerateImpl(&raw mut assembler);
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
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        InterpreterLoadGlobalAssembler::dtor(this as *mut InterpreterLoadGlobalAssembler);
    }
}

pub const LdaGlobalAssembler_GenerateImpl_kNameOperandIndex: i32 = 0;

pub const LdaGlobalAssembler_GenerateImpl_kSlotOperandIndex: i32 = 1;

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
        let mut assembler = rt::room!(Self);
        Self::ctor(&raw mut assembler, state, bytecode::kLdaGlobalInsideTypeof, scale);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"LdaGlobalInsideTypeof".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            233,
        );
        Self::GenerateImpl(&raw mut assembler);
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
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        InterpreterLoadGlobalAssembler::dtor(this as *mut InterpreterLoadGlobalAssembler);
    }
}

pub const LdaGlobalInsideTypeofAssembler_GenerateImpl_kNameOperandIndex: i32 = 0;

pub const LdaGlobalInsideTypeofAssembler_GenerateImpl_kSlotOperandIndex: i32 = 1;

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
        let mut assembler = rt::room!(Self);
        Self::ctor(&raw mut assembler, state, bytecode::kStaGlobal, scale);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"StaGlobal".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            244,
        );
        Self::GenerateImpl(&raw mut assembler);
    }

    pub unsafe fn GenerateImpl(this: *mut Self) {
        let context = InterpreterAssembler::GetContext(this as *mut InterpreterAssembler);
        // Store the global via the StoreGlobalIC.
        let name = CodeAssembler_CheckedNode_Object_1::to_TNode_Name_Name(&mut CodeAssembler::Cast_Object(
            this as *mut CodeAssembler,
            InterpreterAssembler::LoadConstantPoolEntryAtOperandIndex(this as *mut InterpreterAssembler, 0),
            rt::EMPTY.as_ptr(),
        ));
        let value = InterpreterAssembler::GetAccumulator(this as *mut InterpreterAssembler);
        let slot = InterpreterAssembler::BytecodeOperandFeedbackSlotTaggedIndex(this as *mut InterpreterAssembler, 1);
        let maybe_vector = TNode_HeapObject::new_Union_FeedbackVector_Undefined(
            InterpreterAssembler::LoadFeedbackVector(this as *mut InterpreterAssembler),
        );
        let result = CodeAssembler::CallBuiltin_Object_8286(
            this as *mut CodeAssembler,
            builtin::StoreGlobalIC,
            TNode_Object::new_Context(context),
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
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { InterpreterAssembler::dtor(this as *mut InterpreterAssembler); }
}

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
        let mut assembler = rt::room!(Self);
        Self::ctor(&raw mut assembler, state, bytecode::kLdaContextSlotNoCell, scale);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"LdaContextSlotNoCell".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            269,
        );
        Self::GenerateImpl(&raw mut assembler);
    }

    pub unsafe fn GenerateImpl(this: *mut Self) {
        let context = CodeAssembler_CheckedNode_Object_1::to_TNode_Context_Context(&mut CodeAssembler::Cast_Object(
            this as *mut CodeAssembler,
            InterpreterAssembler::LoadRegisterAtOperandIndex(this as *mut InterpreterAssembler, 0),
            rt::EMPTY.as_ptr(),
        ));
        let slot_index = CodeAssembler::Signed(
            this as *mut CodeAssembler,
            TNode_WordT::new_UintPtrT(InterpreterAssembler::BytecodeOperandContextSlot(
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
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { InterpreterAssembler::dtor(this as *mut InterpreterAssembler); }
}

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
        let mut assembler = rt::room!(Self);
        Self::ctor(&raw mut assembler, state, bytecode::kLdaContextSlot, scale);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"LdaContextSlot".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            283,
        );
        Self::GenerateImpl(&raw mut assembler);
    }

    pub unsafe fn GenerateImpl(this: *mut Self) {
        let context = CodeAssembler_CheckedNode_Object_1::to_TNode_Context_Context(&mut CodeAssembler::Cast_Object(
            this as *mut CodeAssembler,
            InterpreterAssembler::LoadRegisterAtOperandIndex(this as *mut InterpreterAssembler, 0),
            rt::EMPTY.as_ptr(),
        ));
        let slot_index = CodeAssembler::Signed(
            this as *mut CodeAssembler,
            TNode_WordT::new_UintPtrT(InterpreterAssembler::BytecodeOperandContextSlot(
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
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { InterpreterAssembler::dtor(this as *mut InterpreterAssembler); }
}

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
        let mut assembler = rt::room!(Self);
        Self::ctor(&raw mut assembler, state, bytecode::kLdaImmutableContextSlot, scale);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"LdaImmutableContextSlot".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            297,
        );
        Self::GenerateImpl(&raw mut assembler);
    }

    pub unsafe fn GenerateImpl(this: *mut Self) {
        let context = CodeAssembler_CheckedNode_Object_1::to_TNode_Context_Context(&mut CodeAssembler::Cast_Object(
            this as *mut CodeAssembler,
            InterpreterAssembler::LoadRegisterAtOperandIndex(this as *mut InterpreterAssembler, 0),
            rt::EMPTY.as_ptr(),
        ));
        let slot_index = CodeAssembler::Signed(
            this as *mut CodeAssembler,
            TNode_WordT::new_UintPtrT(InterpreterAssembler::BytecodeOperandContextSlot(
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
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { InterpreterAssembler::dtor(this as *mut InterpreterAssembler); }
}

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
        let mut assembler = rt::room!(Self);
        Self::ctor(&raw mut assembler, state, bytecode::kLdaCurrentContextSlotNoCell, scale);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"LdaCurrentContextSlotNoCell".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            310,
        );
        Self::GenerateImpl(&raw mut assembler);
    }

    pub unsafe fn GenerateImpl(this: *mut Self) {
        let slot_index = CodeAssembler::Signed(
            this as *mut CodeAssembler,
            TNode_WordT::new_UintPtrT(InterpreterAssembler::BytecodeOperandContextSlot(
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
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { InterpreterAssembler::dtor(this as *mut InterpreterAssembler); }
}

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
        let mut assembler = rt::room!(Self);
        Self::ctor(&raw mut assembler, state, bytecode::kLdaCurrentContextSlot, scale);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"LdaCurrentContextSlot".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            321,
        );
        Self::GenerateImpl(&raw mut assembler);
    }

    pub unsafe fn GenerateImpl(this: *mut Self) {
        let slot_index = CodeAssembler::Signed(
            this as *mut CodeAssembler,
            TNode_WordT::new_UintPtrT(InterpreterAssembler::BytecodeOperandContextSlot(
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
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { InterpreterAssembler::dtor(this as *mut InterpreterAssembler); }
}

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
        let mut assembler = rt::room!(Self);
        Self::ctor(&raw mut assembler, state, bytecode::kLdaImmutableCurrentContextSlot, scale);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"LdaImmutableCurrentContextSlot".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            332,
        );
        Self::GenerateImpl(&raw mut assembler);
    }

    pub unsafe fn GenerateImpl(this: *mut Self) {
        let slot_index = CodeAssembler::Signed(
            this as *mut CodeAssembler,
            TNode_WordT::new_UintPtrT(InterpreterAssembler::BytecodeOperandContextSlot(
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
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { InterpreterAssembler::dtor(this as *mut InterpreterAssembler); }
}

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
        let mut assembler = rt::room!(Self);
        Self::ctor(&raw mut assembler, state, bytecode::kStaContextSlotNoCell, scale);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"StaContextSlotNoCell".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            344,
        );
        Self::GenerateImpl(&raw mut assembler);
    }

    pub unsafe fn GenerateImpl(this: *mut Self) {
        let value = InterpreterAssembler::GetAccumulator(this as *mut InterpreterAssembler);
        let context = CodeAssembler_CheckedNode_Object_1::to_TNode_Context_Context(&mut CodeAssembler::Cast_Object(
            this as *mut CodeAssembler,
            InterpreterAssembler::LoadRegisterAtOperandIndex(this as *mut InterpreterAssembler, 0),
            rt::EMPTY.as_ptr(),
        ));
        let slot_index = CodeAssembler::Signed(
            this as *mut CodeAssembler,
            TNode_WordT::new_UintPtrT(InterpreterAssembler::BytecodeOperandContextSlot(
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
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { InterpreterAssembler::dtor(this as *mut InterpreterAssembler); }
}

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
        let mut assembler = rt::room!(Self);
        Self::ctor(&raw mut assembler, state, bytecode::kStaCurrentContextSlotNoCell, scale);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"StaCurrentContextSlotNoCell".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            358,
        );
        Self::GenerateImpl(&raw mut assembler);
    }

    pub unsafe fn GenerateImpl(this: *mut Self) {
        let value = InterpreterAssembler::GetAccumulator(this as *mut InterpreterAssembler);
        let slot_index = CodeAssembler::Signed(
            this as *mut CodeAssembler,
            TNode_WordT::new_UintPtrT(InterpreterAssembler::BytecodeOperandContextSlot(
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
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { InterpreterAssembler::dtor(this as *mut InterpreterAssembler); }
}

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
        let mut assembler = rt::room!(Self);
        Self::ctor(&raw mut assembler, state, bytecode::kStaContextSlot, scale);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"StaContextSlot".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            370,
        );
        Self::GenerateImpl(&raw mut assembler);
    }

    pub unsafe fn GenerateImpl(this: *mut Self) {
        let value = InterpreterAssembler::GetAccumulator(this as *mut InterpreterAssembler);
        let context = CodeAssembler_CheckedNode_Object_1::to_TNode_Context_Context(&mut CodeAssembler::Cast_Object(
            this as *mut CodeAssembler,
            InterpreterAssembler::LoadRegisterAtOperandIndex(this as *mut InterpreterAssembler, 0),
            rt::EMPTY.as_ptr(),
        ));
        let slot_index = CodeAssembler::Signed(
            this as *mut CodeAssembler,
            TNode_WordT::new_UintPtrT(InterpreterAssembler::BytecodeOperandContextSlot(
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
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { InterpreterAssembler::dtor(this as *mut InterpreterAssembler); }
}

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
        let mut assembler = rt::room!(Self);
        Self::ctor(&raw mut assembler, state, bytecode::kStaCurrentContextSlot, scale);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"StaCurrentContextSlot".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            384,
        );
        Self::GenerateImpl(&raw mut assembler);
    }

    pub unsafe fn GenerateImpl(this: *mut Self) {
        let value = InterpreterAssembler::GetAccumulator(this as *mut InterpreterAssembler);
        let slot_index = CodeAssembler::Signed(
            this as *mut CodeAssembler,
            TNode_WordT::new_UintPtrT(InterpreterAssembler::BytecodeOperandContextSlot(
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
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { InterpreterAssembler::dtor(this as *mut InterpreterAssembler); }
}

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
        let mut assembler = rt::room!(Self);
        Self::ctor(&raw mut assembler, state, bytecode::kLdaLookupSlot, scale);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"LdaLookupSlot".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            396,
        );
        Self::GenerateImpl(&raw mut assembler);
    }

    pub unsafe fn GenerateImpl(this: *mut Self) {
        let name = CodeAssembler_CheckedNode_Object_1::to_TNode_Name_Name(&mut CodeAssembler::Cast_Object(
            this as *mut CodeAssembler,
            InterpreterAssembler::LoadConstantPoolEntryAtOperandIndex(this as *mut InterpreterAssembler, 0),
            rt::EMPTY.as_ptr(),
        ));
        let context = InterpreterAssembler::GetContext(this as *mut InterpreterAssembler);
        let result = CodeAssembler::CallRuntime_Object_TNode_Name(
            this as *mut CodeAssembler,
            Runtime::kLoadLookupSlot,
            TNode_Object::new_Context(context),
            name,
        );
        InterpreterAssembler::SetAccumulator(this as *mut InterpreterAssembler, result);
        InterpreterAssembler::Dispatch(this as *mut InterpreterAssembler);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::ctor(this as *mut InterpreterAssembler, state, bytecode, scale);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { InterpreterAssembler::dtor(this as *mut InterpreterAssembler); }
}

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
        let mut assembler = rt::room!(Self);
        Self::ctor(&raw mut assembler, state, bytecode::kLdaLookupSlotInsideTypeof, scale);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"LdaLookupSlotInsideTypeof".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            408,
        );
        Self::GenerateImpl(&raw mut assembler);
    }

    pub unsafe fn GenerateImpl(this: *mut Self) {
        let name = CodeAssembler_CheckedNode_Object_1::to_TNode_Name_Name(&mut CodeAssembler::Cast_Object(
            this as *mut CodeAssembler,
            InterpreterAssembler::LoadConstantPoolEntryAtOperandIndex(this as *mut InterpreterAssembler, 0),
            rt::EMPTY.as_ptr(),
        ));
        let context = InterpreterAssembler::GetContext(this as *mut InterpreterAssembler);
        let result = CodeAssembler::CallRuntime_Object_TNode_Name(
            this as *mut CodeAssembler,
            Runtime::kLoadLookupSlotInsideTypeof,
            TNode_Object::new_Context(context),
            name,
        );
        InterpreterAssembler::SetAccumulator(this as *mut InterpreterAssembler, result);
        InterpreterAssembler::Dispatch(this as *mut InterpreterAssembler);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::ctor(this as *mut InterpreterAssembler, state, bytecode, scale);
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
            TNode_WordT::new_UintPtrT(InterpreterAssembler::BytecodeOperandContextSlot(
                this as *mut InterpreterAssembler,
                1,
            )),
        );
        let depth = InterpreterAssembler::BytecodeOperandUImm(this as *mut InterpreterAssembler, 2);
        let mut slowpath = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(&raw mut slowpath, this as *mut CodeAssembler, CodeAssemblerLabel::kDeferred);
        let _slowpath = rt::guard(&raw mut slowpath);
        // Check for context extensions to allow the fast path.
        let slot_context = CodeStubAssembler::GotoIfHasContextExtensionUpToDepth(
            this as *mut CodeStubAssembler,
            context,
            depth,
            &raw mut slowpath,
        );
        // Fast path does a normal load context.
        let result: TNode_Object = if kind == context_mode::kHasContextCells {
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
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut slowpath);
        let name = CodeAssembler_CheckedNode_Object_1::to_TNode_Name_Name(&mut CodeAssembler::Cast_Object(
            this as *mut CodeAssembler,
            InterpreterAssembler::LoadConstantPoolEntryAtOperandIndex(this as *mut InterpreterAssembler, 0),
            rt::EMPTY.as_ptr(),
        ));
        let result = CodeAssembler::CallRuntime_Object_TNode_Name(
            this as *mut CodeAssembler,
            function_id,
            TNode_Object::new_Context(context),
            name,
        );
        InterpreterAssembler::SetAccumulator(this as *mut InterpreterAssembler, result);
        InterpreterAssembler::Dispatch(this as *mut InterpreterAssembler);
    }
}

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
        let mut assembler = rt::room!(Self);
        Self::ctor(&raw mut assembler, state, bytecode::kLdaLookupContextSlotNoCell, scale);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"LdaLookupContextSlotNoCell".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            461,
        );
        Self::GenerateImpl(&raw mut assembler);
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
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        InterpreterLookupContextSlotAssembler::dtor(this as *mut InterpreterLookupContextSlotAssembler);
    }
}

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
        let mut assembler = rt::room!(Self);
        Self::ctor(&raw mut assembler, state, bytecode::kLdaLookupContextSlot, scale);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"LdaLookupContextSlot".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            469,
        );
        Self::GenerateImpl(&raw mut assembler);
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
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        InterpreterLookupContextSlotAssembler::dtor(this as *mut InterpreterLookupContextSlotAssembler);
    }
}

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
        let mut assembler = rt::room!(Self);
        Self::ctor(&raw mut assembler, state, bytecode::kLdaLookupContextSlotNoCellInsideTypeof, scale);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"LdaLookupContextSlotNoCellInsideTypeof".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            478,
        );
        Self::GenerateImpl(&raw mut assembler);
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
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        InterpreterLookupContextSlotAssembler::dtor(this as *mut InterpreterLookupContextSlotAssembler);
    }
}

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
        let mut assembler = rt::room!(Self);
        Self::ctor(&raw mut assembler, state, bytecode::kLdaLookupContextSlotInsideTypeof, scale);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"LdaLookupContextSlotInsideTypeof".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            488,
        );
        Self::GenerateImpl(&raw mut assembler);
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
        let mut slowpath = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(&raw mut slowpath, this as *mut CodeAssembler, CodeAssemblerLabel::kDeferred);
        let _slowpath = rt::guard(&raw mut slowpath);
        // Check for context extensions to allow the fast path
        CodeStubAssembler::GotoIfHasContextExtensionUpToDepth(
            this as *mut CodeStubAssembler,
            context,
            depth,
            &raw mut slowpath,
        );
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
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut slowpath);
        let name = CodeAssembler_CheckedNode_Object_1::to_TNode_Name_Name(&mut CodeAssembler::Cast_Object(
            this as *mut CodeAssembler,
            InterpreterAssembler::LoadConstantPoolEntryAtOperandIndex(this as *mut InterpreterAssembler, 0),
            rt::EMPTY.as_ptr(),
        ));
        let result = CodeAssembler::CallRuntime_Object_TNode_Name(
            this as *mut CodeAssembler,
            function_id,
            TNode_Object::new_Context(context),
            name,
        );
        InterpreterAssembler::SetAccumulator(this as *mut InterpreterAssembler, result);
        InterpreterAssembler::Dispatch(this as *mut InterpreterAssembler);
    }
}

pub const InterpreterLookupGlobalAssembler_LookupGlobalSlot_kNameOperandIndex: i32 = 0;

pub const InterpreterLookupGlobalAssembler_LookupGlobalSlot_kSlotOperandIndex: i32 = 1;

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
        let mut assembler = rt::room!(Self);
        Self::ctor(&raw mut assembler, state, bytecode::kLdaLookupGlobalSlot, scale);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"LdaLookupGlobalSlot".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            536,
        );
        Self::GenerateImpl(&raw mut assembler);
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
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        InterpreterLookupGlobalAssembler::dtor(this as *mut InterpreterLookupGlobalAssembler);
    }
}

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
        let mut assembler = rt::room!(Self);
        Self::ctor(&raw mut assembler, state, bytecode::kLdaLookupGlobalSlotInsideTypeof, scale);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"LdaLookupGlobalSlotInsideTypeof".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            545,
        );
        Self::GenerateImpl(&raw mut assembler);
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
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        InterpreterLookupGlobalAssembler::dtor(this as *mut InterpreterLookupGlobalAssembler);
    }
}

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
        let mut assembler = rt::room!(Self);
        Self::ctor(&raw mut assembler, state, bytecode::kStaLookupSlot, scale);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"StaLookupSlot".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            553,
        );
        Self::GenerateImpl(&raw mut assembler);
    }

    pub unsafe fn GenerateImpl(this: *mut Self) {
        let value = InterpreterAssembler::GetAccumulator(this as *mut InterpreterAssembler);
        let name = CodeAssembler_CheckedNode_Object_1::to_TNode_Name_Name(&mut CodeAssembler::Cast_Object(
            this as *mut CodeAssembler,
            InterpreterAssembler::LoadConstantPoolEntryAtOperandIndex(this as *mut InterpreterAssembler, 0),
            rt::EMPTY.as_ptr(),
        ));
        let bytecode_flags = InterpreterAssembler::BytecodeOperandFlag8(this as *mut InterpreterAssembler, 1);
        let context = InterpreterAssembler::GetContext(this as *mut InterpreterAssembler);
        let mut var_result = rt::room!(TypedCodeAssemblerVariable_Object);
        TypedCodeAssemblerVariable_Object::ctor(&raw mut var_result, this as *mut CodeAssembler);
        let _var_result = rt::guard(&raw mut var_result);
        let mut sloppy = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(&raw mut sloppy, this as *mut CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _sloppy = rt::guard(&raw mut sloppy);
        let mut strict = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(&raw mut strict, this as *mut CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _strict = rt::guard(&raw mut strict);
        let mut end = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(&raw mut end, this as *mut CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _end = rt::guard(&raw mut end);
        CodeAssembler::Branch_TNode_IntegralT(
            this as *mut CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeStubAssembler::IsSetWord32_BitField_LanguageMode_0_1_u8(
                this as *mut CodeStubAssembler,
                TNode_Word32T::new_Uint32T(bytecode_flags),
            )),
            &raw mut strict,
            &raw mut sloppy,
            branch_hint::kNone,
        );
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut strict);
        TypedCodeAssemblerVariable_Object::op_assign(
            &raw mut var_result,
            CodeAssembler::CallRuntime_Object_TNode_Name_TNode_Object(
                this as *mut CodeAssembler,
                Runtime::kStoreLookupSlot_Strict,
                TNode_Object::new_Context(context),
                name,
                value,
            ),
        );
        CodeAssembler::Goto(this as *mut CodeAssembler, &raw mut end);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut sloppy);
        {
            let mut hoisting = rt::room!(CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(&raw mut hoisting, this as *mut CodeAssembler, CodeAssemblerLabel::kNonDeferred);
            let _hoisting = rt::guard(&raw mut hoisting);
            let mut ordinary = rt::room!(CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(&raw mut ordinary, this as *mut CodeAssembler, CodeAssemblerLabel::kNonDeferred);
            let _ordinary = rt::guard(&raw mut ordinary);
            CodeAssembler::Branch_TNode_IntegralT(
                this as *mut CodeAssembler,
                TNode_IntegralT::new_BoolT(CodeStubAssembler::IsSetWord32_BitField_bool_1_1_u8(
                    this as *mut CodeStubAssembler,
                    TNode_Word32T::new_Uint32T(bytecode_flags),
                )),
                &raw mut hoisting,
                &raw mut ordinary,
                branch_hint::kNone,
            );
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut hoisting);
            TypedCodeAssemblerVariable_Object::op_assign(
                &raw mut var_result,
                CodeAssembler::CallRuntime_Object_TNode_Name_TNode_Object(
                    this as *mut CodeAssembler,
                    Runtime::kStoreLookupSlot_SloppyHoisting,
                    TNode_Object::new_Context(context),
                    name,
                    value,
                ),
            );
            CodeAssembler::Goto(this as *mut CodeAssembler, &raw mut end);
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut ordinary);
            TypedCodeAssemblerVariable_Object::op_assign(
                &raw mut var_result,
                CodeAssembler::CallRuntime_Object_TNode_Name_TNode_Object(
                    this as *mut CodeAssembler,
                    Runtime::kStoreLookupSlot_Sloppy,
                    TNode_Object::new_Context(context),
                    name,
                    value,
                ),
            );
            CodeAssembler::Goto(this as *mut CodeAssembler, &raw mut end);
        }
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut end);
        InterpreterAssembler::SetAccumulator(
            this as *mut InterpreterAssembler,
            TypedCodeAssemblerVariable_Object::value(&raw const var_result),
        );
        InterpreterAssembler::Dispatch(this as *mut InterpreterAssembler);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::ctor(this as *mut InterpreterAssembler, state, bytecode, scale);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { InterpreterAssembler::dtor(this as *mut InterpreterAssembler); }
}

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
        let mut assembler = rt::room!(Self);
        Self::ctor(&raw mut assembler, state, bytecode::kGetNamedProperty, scale);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"GetNamedProperty".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            610,
        );
        Self::GenerateImpl(&raw mut assembler);
    }

    pub unsafe fn GenerateImpl(this: *mut Self) {
        let feedback_vector = TNode_HeapObject::new_Union_FeedbackVector_Undefined(
            InterpreterAssembler::LoadFeedbackVector(this as *mut InterpreterAssembler),
        );
        // Load receiver.
        let recv = CodeAssembler_CheckedNode_Object_1::to_TNode_JSAny_JSAny(&mut CodeAssembler::Cast_Object(
            this as *mut CodeAssembler,
            InterpreterAssembler::LoadRegisterAtOperandIndex(this as *mut InterpreterAssembler, 0),
            rt::EMPTY.as_ptr(),
        ));
        // Load the name and context lazily.
        rt::large!(lazy_slot, __Cr_function_fn_049ba);
        __Cr_function_fn_049ba::__Cr_ctor_Lambda_void_Lambda_647_15487(
            lazy_slot,
            GetNamedPropertyAssembler_GenerateImpl_Lambda_617 { this_: this },
        );
        let _lazy_slot = rt::guard(lazy_slot);
        rt::large!(lazy_name, __Cr_function_fn_07a3a);
        __Cr_function_fn_07a3a::__Cr_ctor_Lambda_void_Lambda_647_828aa(
            lazy_name,
            GetNamedPropertyAssembler_GenerateImpl_Lambda_620 { this_: this },
        );
        let _lazy_name = rt::guard(lazy_name);
        rt::large!(lazy_context, __Cr_function_fn_baa93);
        __Cr_function_fn_baa93::__Cr_ctor_Lambda_void_Lambda_647_c11ca(
            lazy_context,
            GetNamedPropertyAssembler_GenerateImpl_Lambda_623 { this_: this },
        );
        let _lazy_context = rt::guard(lazy_context);
        let mut done = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(&raw mut done, this as *mut CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _done = rt::guard(&raw mut done);
        let mut var_result = rt::room!(TypedCodeAssemblerVariable_Object);
        TypedCodeAssemblerVariable_Object::ctor(&raw mut var_result, this as *mut CodeAssembler);
        let _var_result = rt::guard(&raw mut var_result);
        let mut exit_point =
            ExitPoint::new_CodeAssemblerLabel_ptr(this as *mut CodeStubAssembler, &raw mut done, &raw mut var_result);
        let _exit_point = rt::guard(&raw mut exit_point);
        let mut accessor_asm = rt::room!(AccessorAssembler);
        AccessorAssembler::ctor(&raw mut accessor_asm, CodeAssembler::state(this as *mut CodeAssembler));
        let _accessor_asm = rt::guard(&raw mut accessor_asm);
        rt::large!(lazy_p, AccessorAssembler_LazyLoadICParameters);
        {
            rt::temp!(t_2, __Cr_function_fn_baa93);
            rt::temp!(t_3, __Cr_function_fn_07a3a);
            rt::large_temp!(t_1, __Cr_function_fn_64ad2);
            rt::temp!(t_4, __Cr_function_fn_049ba);
            *t_2.p() = __Cr_function_fn_baa93::new_function_fn_ref(lazy_context);
            AccessorAssembler::MakeLazyLoadICParameters(
                lazy_p,
                &raw mut accessor_asm,
                t_2.live(),
                recv,
                {
                    __Cr_function_fn_64ad2::ctor_function_fn_void(t_1.p(), {
                        *t_3.p() = __Cr_function_fn_07a3a::__Cr_new_function_fn_ref_44b63(lazy_name);
                        t_3.live()
                    });
                    t_1.live()
                },
                {
                    *t_4.p() = __Cr_function_fn_049ba::new_function_fn_ref(lazy_slot);
                    t_4.live()
                },
                feedback_vector,
                optional_TNode_JSAny::new(nullopt),
            );
        }
        let _lazy_p = rt::guard(lazy_p);
        AccessorAssembler::LoadIC_BytecodeHandler(&raw mut accessor_asm, lazy_p, &raw mut exit_point);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut done);
        InterpreterAssembler::SetAccumulator(
            this as *mut InterpreterAssembler,
            TypedCodeAssemblerVariable_Object::value(&raw const var_result),
        );
        InterpreterAssembler::Dispatch(this as *mut InterpreterAssembler);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::ctor(this as *mut InterpreterAssembler, state, bytecode, scale);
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
    pub unsafe fn call(this: *const Self) -> TNode_TaggedIndex {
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
    pub unsafe fn call(this: *const Self) -> CodeAssembler_CheckedNode_Object_1 {
        CodeAssembler::Cast_Object(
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
    pub unsafe fn call(this: *const Self) -> TNode_Context {
        InterpreterAssembler::GetContext((*this).this_ as *mut InterpreterAssembler)
    }
}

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
        let mut assembler = rt::room!(Self);
        Self::ctor(&raw mut assembler, state, bytecode::kGetNamedPropertyFromSuper, scale);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"GetNamedPropertyFromSuper".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            646,
        );
        Self::GenerateImpl(&raw mut assembler);
    }

    pub unsafe fn GenerateImpl(this: *mut Self) {
        let receiver = InterpreterAssembler::LoadRegisterAtOperandIndex(this as *mut InterpreterAssembler, 0);
        let home_object =
            CodeAssembler_CheckedNode_Object_1::to_TNode_HeapObject_HeapObject(&mut CodeAssembler::Cast_Object(
                this as *mut CodeAssembler,
                InterpreterAssembler::GetAccumulator(this as *mut InterpreterAssembler),
                rt::EMPTY.as_ptr(),
            ));
        let home_object_prototype = TNode_Object::new_JSPrototype(CodeStubAssembler::LoadMapPrototype(
            this as *mut CodeStubAssembler,
            CodeStubAssembler::LoadMap(this as *mut CodeStubAssembler, home_object),
        ));
        let name = InterpreterAssembler::LoadConstantPoolEntryAtOperandIndex(this as *mut InterpreterAssembler, 1);
        let slot = InterpreterAssembler::BytecodeOperandFeedbackSlotTaggedIndex(this as *mut InterpreterAssembler, 2);
        let feedback_vector = TNode_HeapObject::new_Union_FeedbackVector_Undefined(
            InterpreterAssembler::LoadFeedbackVector(this as *mut InterpreterAssembler),
        );
        let context = InterpreterAssembler::GetContext(this as *mut InterpreterAssembler);
        let result = CodeAssembler::CallBuiltin_Object_2e1d(
            this as *mut CodeAssembler,
            builtin::LoadSuperIC,
            TNode_Object::new_Context(context),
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
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { InterpreterAssembler::dtor(this as *mut InterpreterAssembler); }
}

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
        let mut assembler = rt::room!(Self);
        Self::ctor(&raw mut assembler, state, bytecode::kGetKeyedProperty, scale);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"GetKeyedProperty".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            666,
        );
        Self::GenerateImpl(&raw mut assembler);
    }

    pub unsafe fn GenerateImpl(this: *mut Self) {
        let object = InterpreterAssembler::LoadRegisterAtOperandIndex(this as *mut InterpreterAssembler, 0);
        let name = InterpreterAssembler::GetAccumulator(this as *mut InterpreterAssembler);
        let slot = InterpreterAssembler::BytecodeOperandFeedbackSlotTaggedIndex(this as *mut InterpreterAssembler, 1);
        let feedback_vector = TNode_HeapObject::new_Union_FeedbackVector_Undefined(
            InterpreterAssembler::LoadFeedbackVector(this as *mut InterpreterAssembler),
        );
        let context = InterpreterAssembler::GetContext(this as *mut InterpreterAssembler);
        let mut var_result = rt::room!(TypedCodeAssemblerVariable_Object);
        TypedCodeAssemblerVariable_Object::ctor(&raw mut var_result, this as *mut CodeAssembler);
        let _var_result = rt::guard(&raw mut var_result);
        TypedCodeAssemblerVariable_Object::op_assign(
            &raw mut var_result,
            CodeAssembler::CallBuiltin_Object_0ef1(
                this as *mut CodeAssembler,
                builtin::KeyedLoadIC,
                TNode_Object::new_Context(context),
                object,
                name,
                slot,
                feedback_vector,
            ),
        );
        InterpreterAssembler::SetAccumulator(
            this as *mut InterpreterAssembler,
            TypedCodeAssemblerVariable_Object::value(&raw const var_result),
        );
        InterpreterAssembler::Dispatch(this as *mut InterpreterAssembler);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::ctor(this as *mut InterpreterAssembler, state, bytecode, scale);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { InterpreterAssembler::dtor(this as *mut InterpreterAssembler); }
}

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
        let mut assembler = rt::room!(Self);
        Self::ctor(&raw mut assembler, state, bytecode::kGetEnumeratedKeyedProperty, scale);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"GetEnumeratedKeyedProperty".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            685,
        );
        Self::GenerateImpl(&raw mut assembler);
    }

    pub unsafe fn GenerateImpl(this: *mut Self) {
        let object = InterpreterAssembler::LoadRegisterAtOperandIndex(this as *mut InterpreterAssembler, 0);
        let name = InterpreterAssembler::GetAccumulator(this as *mut InterpreterAssembler);
        let enum_index = CodeAssembler_CheckedNode_Object_1::to_TNode_Smi_Smi(&mut CodeAssembler::Cast_Object(
            this as *mut CodeAssembler,
            InterpreterAssembler::LoadRegisterAtOperandIndex(this as *mut InterpreterAssembler, 1),
            rt::EMPTY.as_ptr(),
        ));
        let cache_type = InterpreterAssembler::LoadRegisterAtOperandIndex(this as *mut InterpreterAssembler, 2);
        let slot = InterpreterAssembler::BytecodeOperandFeedbackSlotTaggedIndex(this as *mut InterpreterAssembler, 3);
        let feedback_vector = TNode_HeapObject::new_Union_FeedbackVector_Undefined(
            InterpreterAssembler::LoadFeedbackVector(this as *mut InterpreterAssembler),
        );
        let context = InterpreterAssembler::GetContext(this as *mut InterpreterAssembler);
        let mut var_result = rt::room!(TypedCodeAssemblerVariable_Object);
        TypedCodeAssemblerVariable_Object::ctor(&raw mut var_result, this as *mut CodeAssembler);
        let _var_result = rt::guard(&raw mut var_result);
        TypedCodeAssemblerVariable_Object::op_assign(
            &raw mut var_result,
            CodeAssembler::CallBuiltin_Object_015b(
                this as *mut CodeAssembler,
                builtin::EnumeratedKeyedLoadIC,
                TNode_Object::new_Context(context),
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
            TypedCodeAssemblerVariable_Object::value(&raw const var_result),
        );
        InterpreterAssembler::Dispatch(this as *mut InterpreterAssembler);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::ctor(this as *mut InterpreterAssembler, state, bytecode, scale);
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
        let name = CodeAssembler_CheckedNode_Object_1::to_TNode_Name_Name(&mut CodeAssembler::Cast_Object(
            this as *mut CodeAssembler,
            InterpreterAssembler::LoadConstantPoolEntryAtOperandIndex(this as *mut InterpreterAssembler, 1),
            rt::EMPTY.as_ptr(),
        ));
        let value = InterpreterAssembler::GetAccumulator(this as *mut InterpreterAssembler);
        let slot = InterpreterAssembler::BytecodeOperandFeedbackSlotTaggedIndex(this as *mut InterpreterAssembler, 2);
        let maybe_vector = TNode_HeapObject::new_Union_FeedbackVector_Undefined(
            InterpreterAssembler::LoadFeedbackVector(this as *mut InterpreterAssembler),
        );
        let context = InterpreterAssembler::GetContext(this as *mut InterpreterAssembler);
        let result = CodeAssembler::CallBuiltin_Object_8666(
            this as *mut CodeAssembler,
            ic_builtin,
            TNode_Object::new_Context(context),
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
        let mut assembler = rt::room!(Self);
        Self::ctor(&raw mut assembler, state, bytecode::kSetNamedProperty, scale);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"SetNamedProperty".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            733,
        );
        Self::GenerateImpl(&raw mut assembler);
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
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        InterpreterSetNamedPropertyAssembler::dtor(this as *mut InterpreterSetNamedPropertyAssembler);
    }
}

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
    }

    pub unsafe fn Generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        let mut assembler = rt::room!(Self);
        Self::ctor(&raw mut assembler, state, bytecode::kDefineNamedOwnProperty, scale);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"DefineNamedOwnProperty".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            747,
        );
        Self::GenerateImpl(&raw mut assembler);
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
    }

    pub unsafe fn Generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        let mut assembler = rt::room!(Self);
        Self::ctor(&raw mut assembler, state, bytecode::kDefineNamedOwnPropertyInLiteral, scale);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"DefineNamedOwnPropertyInLiteral".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            758,
        );
        Self::GenerateImpl(&raw mut assembler);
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
        let mut assembler = rt::room!(Self);
        Self::ctor(&raw mut assembler, state, bytecode::kSetKeyedProperty, scale);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"SetKeyedProperty".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            768,
        );
        Self::GenerateImpl(&raw mut assembler);
    }

    pub unsafe fn GenerateImpl(this: *mut Self) {
        let object = InterpreterAssembler::LoadRegisterAtOperandIndex(this as *mut InterpreterAssembler, 0);
        let name = InterpreterAssembler::LoadRegisterAtOperandIndex(this as *mut InterpreterAssembler, 1);
        let value = InterpreterAssembler::GetAccumulator(this as *mut InterpreterAssembler);
        let slot = InterpreterAssembler::BytecodeOperandFeedbackSlotTaggedIndex(this as *mut InterpreterAssembler, 2);
        let maybe_vector = TNode_HeapObject::new_Union_FeedbackVector_Undefined(
            InterpreterAssembler::LoadFeedbackVector(this as *mut InterpreterAssembler),
        );
        let context = InterpreterAssembler::GetContext(this as *mut InterpreterAssembler);
        // KeyedStoreIC is currently a base class for multiple keyed property store
        // operations and contains mixed logic for set and define operations,
        // the paths are controlled by feedback.
        // TODO(v8:12548): refactor SetKeyedIC as a subclass of KeyedStoreIC, which
        // can be called here.
        let result = CodeAssembler::CallBuiltin_Object_2e1d(
            this as *mut CodeAssembler,
            builtin::KeyedStoreIC,
            TNode_Object::new_Context(context),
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
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { InterpreterAssembler::dtor(this as *mut InterpreterAssembler); }
}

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
    }

    pub unsafe fn Generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        let mut assembler = rt::room!(Self);
        Self::ctor(&raw mut assembler, state, bytecode::kDefineKeyedOwnProperty, scale);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"DefineKeyedOwnProperty".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            801,
        );
        Self::GenerateImpl(&raw mut assembler);
    }

    pub unsafe fn GenerateImpl(this: *mut Self) {
        let object = InterpreterAssembler::LoadRegisterAtOperandIndex(this as *mut InterpreterAssembler, 0);
        let name = InterpreterAssembler::LoadRegisterAtOperandIndex(this as *mut InterpreterAssembler, 1);
        let value = InterpreterAssembler::GetAccumulator(this as *mut InterpreterAssembler);
        let flags = CodeStubAssembler::SmiFromInt32(
            this as *mut CodeStubAssembler,
            CodeAssembler::UncheckedCast_Int32T_Uint32T(
                this as *mut CodeAssembler,
                InterpreterAssembler::BytecodeOperandFlag8(this as *mut InterpreterAssembler, 2),
            ),
        );
        let slot = InterpreterAssembler::BytecodeOperandFeedbackSlotTaggedIndex(this as *mut InterpreterAssembler, 3);
        let maybe_vector = TNode_HeapObject::new_Union_FeedbackVector_Undefined(
            InterpreterAssembler::LoadFeedbackVector(this as *mut InterpreterAssembler),
        );
        let context = InterpreterAssembler::GetContext(this as *mut InterpreterAssembler);
        let result = CodeAssembler::CallBuiltin_Object_41ba(
            this as *mut CodeAssembler,
            builtin::DefineKeyedOwnIC,
            TNode_Object::new_Context(context),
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
        let mut assembler = rt::room!(Self);
        Self::ctor(&raw mut assembler, state, bytecode::kStaInArrayLiteral, scale);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"StaInArrayLiteral".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            827,
        );
        Self::GenerateImpl(&raw mut assembler);
    }

    pub unsafe fn GenerateImpl(this: *mut Self) {
        let array = InterpreterAssembler::LoadRegisterAtOperandIndex(this as *mut InterpreterAssembler, 0);
        let index = InterpreterAssembler::LoadRegisterAtOperandIndex(this as *mut InterpreterAssembler, 1);
        let value = InterpreterAssembler::GetAccumulator(this as *mut InterpreterAssembler);
        let slot = InterpreterAssembler::BytecodeOperandFeedbackSlotTaggedIndex(this as *mut InterpreterAssembler, 2);
        let feedback_vector = TNode_HeapObject::new_Union_FeedbackVector_Undefined(
            InterpreterAssembler::LoadFeedbackVector(this as *mut InterpreterAssembler),
        );
        let context = InterpreterAssembler::GetContext(this as *mut InterpreterAssembler);
        let result = CodeAssembler::CallBuiltin_Object_2e1d(
            this as *mut CodeAssembler,
            builtin::StoreInArrayLiteralIC,
            TNode_Object::new_Context(context),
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
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { InterpreterAssembler::dtor(this as *mut InterpreterAssembler); }
}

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
    }

    pub unsafe fn Generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        let mut assembler = rt::room!(Self);
        Self::ctor(&raw mut assembler, state, bytecode::kDefineKeyedOwnPropertyInLiteral, scale);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"DefineKeyedOwnPropertyInLiteral".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            855,
        );
        Self::GenerateImpl(&raw mut assembler);
    }

    pub unsafe fn GenerateImpl(this: *mut Self) {
        let object = InterpreterAssembler::LoadRegisterAtOperandIndex(this as *mut InterpreterAssembler, 0);
        let name = InterpreterAssembler::LoadRegisterAtOperandIndex(this as *mut InterpreterAssembler, 1);
        let value = InterpreterAssembler::GetAccumulator(this as *mut InterpreterAssembler);
        let flags = CodeStubAssembler::SmiFromInt32(
            this as *mut CodeStubAssembler,
            CodeAssembler::UncheckedCast_Int32T_Uint32T(
                this as *mut CodeAssembler,
                InterpreterAssembler::BytecodeOperandFlag8(this as *mut InterpreterAssembler, 2),
            ),
        );
        let slot = InterpreterAssembler::BytecodeOperandFeedbackSlotTaggedIndex(this as *mut InterpreterAssembler, 3);
        let feedback_vector = TNode_HeapObject::new_Union_FeedbackVector_Undefined(
            InterpreterAssembler::LoadFeedbackVector(this as *mut InterpreterAssembler),
        );
        let context = InterpreterAssembler::GetContext(this as *mut InterpreterAssembler);
        CodeAssembler::CallRuntime_Object_30b2(
            this as *mut CodeAssembler,
            Runtime::kDefineKeyedOwnPropertyInLiteral,
            TNode_Object::new_Context(context),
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
        let mut assembler = rt::room!(Self);
        Self::ctor(&raw mut assembler, state, bytecode::kLdaModuleVariable, scale);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"LdaModuleVariable".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            876,
        );
        Self::GenerateImpl(&raw mut assembler);
    }

    pub unsafe fn GenerateImpl(this: *mut Self) {
        let cell_index = InterpreterAssembler::BytecodeOperandImmIntPtr(this as *mut InterpreterAssembler, 0);
        let depth = InterpreterAssembler::BytecodeOperandUImm(this as *mut InterpreterAssembler, 1);
        let module_context = InterpreterAssembler::GetContextAtDepth(
            this as *mut InterpreterAssembler,
            InterpreterAssembler::GetContext(this as *mut InterpreterAssembler),
            depth,
        );
        let module = CodeAssembler_CheckedNode_Object_1::to_TNode_SourceTextModule_SourceTextModule(
            &mut CodeAssembler::Cast_Object(
                this as *mut CodeAssembler,
                TorqueGeneratedExportedMacrosAssembler::LoadContextElementNoCell(
                    &raw mut (*this).base.base.base_TorqueGeneratedExportedMacrosAssembler,
                    module_context,
                    Context::EXTENSION_INDEX as i32,
                ),
                rt::EMPTY.as_ptr(),
            ),
        );
        let mut if_export = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(&raw mut if_export, this as *mut CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _if_export = rt::guard(&raw mut if_export);
        let mut if_import = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(&raw mut if_import, this as *mut CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _if_import = rt::guard(&raw mut if_import);
        let mut end = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(&raw mut end, this as *mut CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _end = rt::guard(&raw mut end);
        CodeAssembler::Branch_TNode_IntegralT(
            this as *mut CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeAssembler::IntPtrGreaterThan(
                this as *mut CodeAssembler,
                TNode_WordT::new_IntPtrT(cell_index),
                TNode_WordT::new_IntPtrT(CodeAssembler::IntPtrConstant(this as *mut CodeAssembler, 0)),
            )),
            &raw mut if_export,
            &raw mut if_import,
            branch_hint::kNone,
        );
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut if_export);
        let regular_exports = CodeStubAssembler::LoadObjectField_FixedArray(
            this as *mut CodeStubAssembler,
            TNode_HeapObject::new_SourceTextModule(module),
            offset_of!(SourceTextModule, regular_exports_) as i32,
        );
        // The actual array index is (cell_index - 1).
        let export_index = CodeAssembler::IntPtrSub_TNode_IntPtrT(
            this as *mut CodeAssembler,
            cell_index,
            CodeAssembler::IntPtrConstant(this as *mut CodeAssembler, 1),
        );
        let cell = CodeAssembler_CheckedNode_Object_1::to_TNode_Cell_Cell(&mut CodeAssembler::Cast_Object(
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
                TNode_HeapObject::new_Cell(cell),
                offset_of!(Cell, maybe_value_) as i32,
            ),
        );
        CodeAssembler::Goto(this as *mut CodeAssembler, &raw mut end);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut if_import);
        let regular_imports = CodeStubAssembler::LoadObjectField_FixedArray(
            this as *mut CodeStubAssembler,
            TNode_HeapObject::new_SourceTextModule(module),
            offset_of!(SourceTextModule, regular_imports_) as i32,
        );
        // The actual array index is (-cell_index - 1).
        let import_index = CodeAssembler::IntPtrSub_TNode_IntPtrT(
            this as *mut CodeAssembler,
            CodeAssembler::IntPtrConstant(this as *mut CodeAssembler, -1),
            cell_index,
        );
        let cell = CodeAssembler_CheckedNode_Object_1::to_TNode_Cell_Cell(&mut CodeAssembler::Cast_Object(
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
                TNode_HeapObject::new_Cell(cell),
                offset_of!(Cell, maybe_value_) as i32,
            ),
        );
        CodeAssembler::Goto(this as *mut CodeAssembler, &raw mut end);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut end);
        InterpreterAssembler::Dispatch(this as *mut InterpreterAssembler);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::ctor(this as *mut InterpreterAssembler, state, bytecode, scale);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { InterpreterAssembler::dtor(this as *mut InterpreterAssembler); }
}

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
        let mut assembler = rt::room!(Self);
        Self::ctor(&raw mut assembler, state, bytecode::kStaModuleVariable, scale);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"StaModuleVariable".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            920,
        );
        Self::GenerateImpl(&raw mut assembler);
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
        let module = CodeAssembler_CheckedNode_Object_1::to_TNode_SourceTextModule_SourceTextModule(
            &mut CodeAssembler::Cast_Object(
                this as *mut CodeAssembler,
                TorqueGeneratedExportedMacrosAssembler::LoadContextElementNoCell(
                    &raw mut (*this).base.base.base_TorqueGeneratedExportedMacrosAssembler,
                    module_context,
                    Context::EXTENSION_INDEX as i32,
                ),
                rt::EMPTY.as_ptr(),
            ),
        );
        let mut if_export = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(&raw mut if_export, this as *mut CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _if_export = rt::guard(&raw mut if_export);
        let mut if_import = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(&raw mut if_import, this as *mut CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _if_import = rt::guard(&raw mut if_import);
        let mut end = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(&raw mut end, this as *mut CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _end = rt::guard(&raw mut end);
        CodeAssembler::Branch_TNode_IntegralT(
            this as *mut CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeAssembler::IntPtrGreaterThan(
                this as *mut CodeAssembler,
                TNode_WordT::new_IntPtrT(cell_index),
                TNode_WordT::new_IntPtrT(CodeAssembler::IntPtrConstant(this as *mut CodeAssembler, 0)),
            )),
            &raw mut if_export,
            &raw mut if_import,
            branch_hint::kNone,
        );
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut if_export);
        let regular_exports = CodeStubAssembler::LoadObjectField_FixedArray(
            this as *mut CodeStubAssembler,
            TNode_HeapObject::new_SourceTextModule(module),
            offset_of!(SourceTextModule, regular_exports_) as i32,
        );
        // The actual array index is (cell_index - 1).
        let export_index = CodeAssembler::IntPtrSub_TNode_IntPtrT(
            this as *mut CodeAssembler,
            cell_index,
            CodeAssembler::IntPtrConstant(this as *mut CodeAssembler, 1),
        );
        let cell = CodeAssembler_CheckedNode_Object_1::to_TNode_HeapObject_HeapObject(&mut CodeAssembler::Cast_Object(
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
        CodeAssembler::Goto(this as *mut CodeAssembler, &raw mut end);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut if_import);
        // Not supported (probably never).
        InterpreterAssembler::Abort(this as *mut InterpreterAssembler, abort_reason::kUnsupportedModuleOperation);
        CodeAssembler::Goto(this as *mut CodeAssembler, &raw mut end);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut end);
        InterpreterAssembler::Dispatch(this as *mut InterpreterAssembler);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::ctor(this as *mut InterpreterAssembler, state, bytecode, scale);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { InterpreterAssembler::dtor(this as *mut InterpreterAssembler); }
}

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
        let mut assembler = rt::room!(Self);
        Self::ctor(&raw mut assembler, state, bytecode::kPushContext, scale);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"PushContext".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            960,
        );
        Self::GenerateImpl(&raw mut assembler);
    }

    pub unsafe fn GenerateImpl(this: *mut Self) {
        let new_context =
            CodeAssembler_CheckedNode_Object_1::to_TNode_Context_Context(&mut CodeAssembler::Cast_Object(
                this as *mut CodeAssembler,
                InterpreterAssembler::GetAccumulator(this as *mut InterpreterAssembler),
                rt::EMPTY.as_ptr(),
            ));
        let old_context = InterpreterAssembler::GetContext(this as *mut InterpreterAssembler);
        InterpreterAssembler::StoreRegisterAtOperandIndex(
            this as *mut InterpreterAssembler,
            TNode_Object::new_Context(old_context),
            0,
        );
        InterpreterAssembler::SetContext(this as *mut InterpreterAssembler, new_context);
        InterpreterAssembler::Dispatch(this as *mut InterpreterAssembler);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::ctor(this as *mut InterpreterAssembler, state, bytecode, scale);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { InterpreterAssembler::dtor(this as *mut InterpreterAssembler); }
}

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
        let mut assembler = rt::room!(Self);
        Self::ctor(&raw mut assembler, state, bytecode::kPopContext, scale);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"PopContext".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            971,
        );
        Self::GenerateImpl(&raw mut assembler);
    }

    pub unsafe fn GenerateImpl(this: *mut Self) {
        let context = CodeAssembler_CheckedNode_Object_1::to_TNode_Context_Context(&mut CodeAssembler::Cast_Object(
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
        let mut binop_asm = rt::room!(BinaryOpAssembler);
        BinaryOpAssembler::ctor(&raw mut binop_asm, CodeAssembler::state(this as *mut CodeAssembler));
        let _binop_asm = rt::guard(&raw mut binop_asm);
        let result: TNode_Object = {
            rt::large_temp!(t_1, __Cr_function_fn_baa93);
            rt::large_temp!(t_2, __Cr_function_fn_964f8);
            generator.get::<unsafe fn(
                *mut BinaryOpAssembler,
                *const __Cr_function_fn_baa93,
                usize,
                usize,
                *const __Cr_function_fn_964f8,
                bool,
            ) -> TNode_Object, _>(&raw mut binop_asm)(
                generator.adjust(&raw mut binop_asm),
                {
                    __Cr_function_fn_baa93::__Cr_ctor_Lambda_void_Lambda_647_80220(
                        t_1.p(),
                        InterpreterBinaryOpAssembler_BinaryOpWithEmbeddedFeedback_WithoutDispatch_Lambda { context },
                    );
                    t_1.live()
                },
                rt::same_bytes(lhs),
                rt::same_bytes(rhs),
                {
                    BinaryOpAssembler::MakeEmbeddedFeedbackUpdater(
                        t_2.p(),
                        &raw mut binop_asm,
                        bytecode_array,
                        feedback_offset,
                    );
                    t_2.live()
                },
                false,
            )
        };
        InterpreterAssembler::SetAccumulator(this as *mut InterpreterAssembler, result);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterBinaryOpAssembler_BinaryOpWithEmbeddedFeedback_WithoutDispatch_Lambda {
    pub context: TNode_Context,
}

impl InterpreterBinaryOpAssembler_BinaryOpWithEmbeddedFeedback_WithoutDispatch_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode_Context { (*this).context }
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
        let mut binop_asm = rt::room!(BinaryOpAssembler);
        BinaryOpAssembler::ctor(&raw mut binop_asm, CodeAssembler::state(this as *mut CodeAssembler));
        let _binop_asm = rt::guard(&raw mut binop_asm);
        let result: TNode_Object = {
            rt::large_temp!(t_1, __Cr_function_fn_baa93);
            rt::large_temp!(t_2, __Cr_function_fn_73995);
            generator.get::<unsafe fn(
                *mut BinaryOpAssembler,
                *const __Cr_function_fn_baa93,
                usize,
                usize,
                usize,
                *const __Cr_function_fn_73995,
                UpdateFeedbackMode,
                bool,
            ) -> TNode_Object, _>(&raw mut binop_asm)(
                generator.adjust(&raw mut binop_asm),
                {
                    __Cr_function_fn_baa93::__Cr_ctor_Lambda_void_Lambda_647_4113a(
                        t_1.p(),
                        InterpreterBinaryOpAssembler_BinaryOpWithFeedback_WithoutDispatch_Lambda_1026 { context },
                    );
                    t_1.live()
                },
                rt::same_bytes(lhs),
                rt::same_bytes(rhs),
                rt::same_bytes(slot_index),
                {
                    __Cr_function_fn_73995::__Cr_ctor_Lambda_void_Lambda_647_8ddcb(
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
    pub context: TNode_Context,
}

impl InterpreterBinaryOpAssembler_BinaryOpWithFeedback_WithoutDispatch_Lambda_1026 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode_Context { (*this).context }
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
        let mut binop_asm = rt::room!(BinaryOpAssembler);
        BinaryOpAssembler::ctor(&raw mut binop_asm, CodeAssembler::state(this as *mut CodeAssembler));
        let _binop_asm = rt::guard(&raw mut binop_asm);
        let result: TNode_Object = {
            rt::large_temp!(t_1, __Cr_function_fn_baa93);
            rt::large_temp!(t_2, __Cr_function_fn_964f8);
            generator.get::<unsafe fn(
                *mut BinaryOpAssembler,
                *const __Cr_function_fn_baa93,
                usize,
                usize,
                *const __Cr_function_fn_964f8,
                bool,
            ) -> TNode_Object, _>(&raw mut binop_asm)(
                generator.adjust(&raw mut binop_asm),
                {
                    __Cr_function_fn_baa93::__Cr_ctor_Lambda_void_Lambda_647_7d029(
                        t_1.p(),
                        InterpreterBinaryOpAssembler_BinaryOpSmiWithEmbeddedFeedback_Lambda { context },
                    );
                    t_1.live()
                },
                rt::same_bytes(lhs),
                rt::same_bytes(TNode_Object::new_Smi(rhs)),
                {
                    BinaryOpAssembler::MakeEmbeddedFeedbackUpdater(
                        t_2.p(),
                        &raw mut binop_asm,
                        bytecode_array,
                        feedback_offset,
                    );
                    t_2.live()
                },
                true,
            )
        };
        InterpreterAssembler::SetAccumulator(this as *mut InterpreterAssembler, result);
        InterpreterAssembler::Dispatch(this as *mut InterpreterAssembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterBinaryOpAssembler_BinaryOpSmiWithEmbeddedFeedback_Lambda {
    pub context: TNode_Context,
}

impl InterpreterBinaryOpAssembler_BinaryOpSmiWithEmbeddedFeedback_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode_Context { (*this).context }
}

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
    }

    pub unsafe fn Generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        let mut assembler = rt::room!(Self);
        Self::ctor(&raw mut assembler, state, bytecode::kAdd, scale);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"Add".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            1053,
        );
        Self::GenerateImpl(&raw mut assembler);
    }

    pub unsafe fn GenerateImpl(this: *mut Self) {
        InterpreterBinaryOpAssembler::BinaryOpWithEmbeddedFeedback(
            this as *mut InterpreterBinaryOpAssembler,
            rt::MemberFn::new(
                BinaryOpAssembler::Generate_AddWithFeedback_plain
                    as unsafe fn(
                        *mut BinaryOpAssembler,
                        *const __Cr_function_fn_baa93,
                        usize,
                        usize,
                        *const __Cr_function_fn_964f8,
                        bool,
                    ) -> TNode_Object,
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
    }

    pub unsafe fn Generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        let mut assembler = rt::room!(Self);
        Self::ctor(&raw mut assembler, state, bytecode::kAdd_StringConstant_Internalize, scale);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"Add_StringConstant_Internalize".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            1060,
        );
        Self::GenerateImpl(&raw mut assembler);
    }

    pub unsafe fn GenerateImpl(this: *mut Self) {
        let as_variant = CodeAssembler::UncheckedCast_Int32T_Uint32T(
            this as *mut CodeAssembler,
            InterpreterAssembler::BytecodeOperandFlag8(this as *mut InterpreterAssembler, 2),
        );
        let lhs_is_sc = CodeAssembler::Int32Constant(
            this as *mut CodeAssembler,
            add_string_constant_and_internalize_variant::kLhsIsStringConstant as i32,
        );
        let mut if_lhs_is_string_constant = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut if_lhs_is_string_constant,
            this as *mut CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_lhs_is_string_constant = rt::guard(&raw mut if_lhs_is_string_constant);
        let mut if_rhs_is_string_constant = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut if_rhs_is_string_constant,
            this as *mut CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_rhs_is_string_constant = rt::guard(&raw mut if_rhs_is_string_constant);
        let mut done = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(&raw mut done, this as *mut CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _done = rt::guard(&raw mut done);
        CodeAssembler::Branch_TNode_IntegralT(
            this as *mut CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeAssembler::Word32Equal_TNode_Word32T(
                this as *mut CodeAssembler,
                TNode_Word32T::new_Int32T(as_variant),
                TNode_Word32T::new_Int32T(lhs_is_sc),
            )),
            &raw mut if_lhs_is_string_constant,
            &raw mut if_rhs_is_string_constant,
            branch_hint::kNone,
        );
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut if_lhs_is_string_constant);
        InterpreterBinaryOpAssembler::BinaryOpWithFeedback_WithoutDispatch(
            this as *mut InterpreterBinaryOpAssembler,
            rt::MemberFn::new(
                BinaryOpAssembler::Generate_AddLhsIsStringConstantInternalizeWithFeedback_plain
                    as unsafe fn(
                        *mut BinaryOpAssembler,
                        *const __Cr_function_fn_baa93,
                        usize,
                        usize,
                        usize,
                        *const __Cr_function_fn_73995,
                        UpdateFeedbackMode,
                        bool,
                    ) -> TNode_Object,
            ),
        );
        CodeAssembler::Goto(this as *mut CodeAssembler, &raw mut done);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut if_rhs_is_string_constant);
        InterpreterBinaryOpAssembler::BinaryOpWithFeedback_WithoutDispatch(
            this as *mut InterpreterBinaryOpAssembler,
            rt::MemberFn::new(
                BinaryOpAssembler::Generate_AddRhsIsStringConstantInternalizeWithFeedback_plain
                    as unsafe fn(
                        *mut BinaryOpAssembler,
                        *const __Cr_function_fn_baa93,
                        usize,
                        usize,
                        usize,
                        *const __Cr_function_fn_73995,
                        UpdateFeedbackMode,
                        bool,
                    ) -> TNode_Object,
            ),
        );
        CodeAssembler::Goto(this as *mut CodeAssembler, &raw mut done);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut done);
        InterpreterAssembler::Dispatch(this as *mut InterpreterAssembler);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        InterpreterBinaryOpAssembler::dtor(this as *mut InterpreterBinaryOpAssembler);
    }
}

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
        let mut assembler = rt::room!(Self);
        Self::ctor(&raw mut assembler, state, bytecode::kSub, scale);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"Sub".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            1096,
        );
        Self::GenerateImpl(&raw mut assembler);
    }

    pub unsafe fn GenerateImpl(this: *mut Self) {
        InterpreterBinaryOpAssembler::BinaryOpWithEmbeddedFeedback(
            this as *mut InterpreterBinaryOpAssembler,
            rt::MemberFn::new(
                BinaryOpAssembler::Generate_SubtractWithFeedback_plain
                    as unsafe fn(
                        *mut BinaryOpAssembler,
                        *const __Cr_function_fn_baa93,
                        usize,
                        usize,
                        *const __Cr_function_fn_964f8,
                        bool,
                    ) -> TNode_Object,
            ),
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterBinaryOpAssembler::ctor(this as *mut InterpreterBinaryOpAssembler, state, bytecode, scale);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        InterpreterBinaryOpAssembler::dtor(this as *mut InterpreterBinaryOpAssembler);
    }
}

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
        let mut assembler = rt::room!(Self);
        Self::ctor(&raw mut assembler, state, bytecode::kMul, scale);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"Mul".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            1104,
        );
        Self::GenerateImpl(&raw mut assembler);
    }

    pub unsafe fn GenerateImpl(this: *mut Self) {
        InterpreterBinaryOpAssembler::BinaryOpWithEmbeddedFeedback(
            this as *mut InterpreterBinaryOpAssembler,
            rt::MemberFn::new(
                BinaryOpAssembler::Generate_MultiplyWithFeedback_plain
                    as unsafe fn(
                        *mut BinaryOpAssembler,
                        *const __Cr_function_fn_baa93,
                        usize,
                        usize,
                        *const __Cr_function_fn_964f8,
                        bool,
                    ) -> TNode_Object,
            ),
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterBinaryOpAssembler::ctor(this as *mut InterpreterBinaryOpAssembler, state, bytecode, scale);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        InterpreterBinaryOpAssembler::dtor(this as *mut InterpreterBinaryOpAssembler);
    }
}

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
    }

    pub unsafe fn Generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        let mut assembler = rt::room!(Self);
        Self::ctor(&raw mut assembler, state, bytecode::kDiv, scale);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"Div".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            1112,
        );
        Self::GenerateImpl(&raw mut assembler);
    }

    pub unsafe fn GenerateImpl(this: *mut Self) {
        InterpreterBinaryOpAssembler::BinaryOpWithEmbeddedFeedback(
            this as *mut InterpreterBinaryOpAssembler,
            rt::MemberFn::new(
                BinaryOpAssembler::Generate_DivideWithFeedback_plain
                    as unsafe fn(
                        *mut BinaryOpAssembler,
                        *const __Cr_function_fn_baa93,
                        usize,
                        usize,
                        *const __Cr_function_fn_964f8,
                        bool,
                    ) -> TNode_Object,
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
pub struct ModAssembler {
    pub base: InterpreterBinaryOpAssembler,
}

impl rt::Destroy for ModAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ModAssembler) { ModAssembler::dtor(this) }
}

impl ModAssembler {
    pub unsafe fn Generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        let mut assembler = rt::room!(Self);
        Self::ctor(&raw mut assembler, state, bytecode::kMod, scale);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"Mod".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            1119,
        );
        Self::GenerateImpl(&raw mut assembler);
    }

    pub unsafe fn GenerateImpl(this: *mut Self) {
        InterpreterBinaryOpAssembler::BinaryOpWithEmbeddedFeedback(
            this as *mut InterpreterBinaryOpAssembler,
            rt::MemberFn::new(
                BinaryOpAssembler::Generate_ModulusWithFeedback_plain
                    as unsafe fn(
                        *mut BinaryOpAssembler,
                        *const __Cr_function_fn_baa93,
                        usize,
                        usize,
                        *const __Cr_function_fn_964f8,
                        bool,
                    ) -> TNode_Object,
            ),
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterBinaryOpAssembler::ctor(this as *mut InterpreterBinaryOpAssembler, state, bytecode, scale);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        InterpreterBinaryOpAssembler::dtor(this as *mut InterpreterBinaryOpAssembler);
    }
}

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
    }

    pub unsafe fn Generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        let mut assembler = rt::room!(Self);
        Self::ctor(&raw mut assembler, state, bytecode::kExp, scale);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"Exp".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            1127,
        );
        Self::GenerateImpl(&raw mut assembler);
    }

    pub unsafe fn GenerateImpl(this: *mut Self) {
        InterpreterBinaryOpAssembler::BinaryOpWithEmbeddedFeedback(
            this as *mut InterpreterBinaryOpAssembler,
            rt::MemberFn::new(
                BinaryOpAssembler::Generate_ExponentiateWithFeedback_plain
                    as unsafe fn(
                        *mut BinaryOpAssembler,
                        *const __Cr_function_fn_baa93,
                        usize,
                        usize,
                        *const __Cr_function_fn_964f8,
                        bool,
                    ) -> TNode_Object,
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
    }

    pub unsafe fn Generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        let mut assembler = rt::room!(Self);
        Self::ctor(&raw mut assembler, state, bytecode::kAddSmi, scale);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"AddSmi".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            1135,
        );
        Self::GenerateImpl(&raw mut assembler);
    }

    pub unsafe fn GenerateImpl(this: *mut Self) {
        InterpreterBinaryOpAssembler::BinaryOpSmiWithEmbeddedFeedback(
            this as *mut InterpreterBinaryOpAssembler,
            rt::MemberFn::new(
                BinaryOpAssembler::Generate_AddWithFeedback_plain
                    as unsafe fn(
                        *mut BinaryOpAssembler,
                        *const __Cr_function_fn_baa93,
                        usize,
                        usize,
                        *const __Cr_function_fn_964f8,
                        bool,
                    ) -> TNode_Object,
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
pub struct SubSmiAssembler {
    pub base: InterpreterBinaryOpAssembler,
}

impl rt::Destroy for SubSmiAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut SubSmiAssembler) { SubSmiAssembler::dtor(this) }
}

impl SubSmiAssembler {
    pub unsafe fn Generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        let mut assembler = rt::room!(Self);
        Self::ctor(&raw mut assembler, state, bytecode::kSubSmi, scale);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"SubSmi".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            1142,
        );
        Self::GenerateImpl(&raw mut assembler);
    }

    pub unsafe fn GenerateImpl(this: *mut Self) {
        InterpreterBinaryOpAssembler::BinaryOpSmiWithEmbeddedFeedback(
            this as *mut InterpreterBinaryOpAssembler,
            rt::MemberFn::new(
                BinaryOpAssembler::Generate_SubtractWithFeedback_plain
                    as unsafe fn(
                        *mut BinaryOpAssembler,
                        *const __Cr_function_fn_baa93,
                        usize,
                        usize,
                        *const __Cr_function_fn_964f8,
                        bool,
                    ) -> TNode_Object,
            ),
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterBinaryOpAssembler::ctor(this as *mut InterpreterBinaryOpAssembler, state, bytecode, scale);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        InterpreterBinaryOpAssembler::dtor(this as *mut InterpreterBinaryOpAssembler);
    }
}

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
        let mut assembler = rt::room!(Self);
        Self::ctor(&raw mut assembler, state, bytecode::kMulSmi, scale);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"MulSmi".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            1150,
        );
        Self::GenerateImpl(&raw mut assembler);
    }

    pub unsafe fn GenerateImpl(this: *mut Self) {
        InterpreterBinaryOpAssembler::BinaryOpSmiWithEmbeddedFeedback(
            this as *mut InterpreterBinaryOpAssembler,
            rt::MemberFn::new(
                BinaryOpAssembler::Generate_MultiplyWithFeedback_plain
                    as unsafe fn(
                        *mut BinaryOpAssembler,
                        *const __Cr_function_fn_baa93,
                        usize,
                        usize,
                        *const __Cr_function_fn_964f8,
                        bool,
                    ) -> TNode_Object,
            ),
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterBinaryOpAssembler::ctor(this as *mut InterpreterBinaryOpAssembler, state, bytecode, scale);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        InterpreterBinaryOpAssembler::dtor(this as *mut InterpreterBinaryOpAssembler);
    }
}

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
    }

    pub unsafe fn Generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        let mut assembler = rt::room!(Self);
        Self::ctor(&raw mut assembler, state, bytecode::kDivSmi, scale);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"DivSmi".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            1158,
        );
        Self::GenerateImpl(&raw mut assembler);
    }

    pub unsafe fn GenerateImpl(this: *mut Self) {
        InterpreterBinaryOpAssembler::BinaryOpSmiWithEmbeddedFeedback(
            this as *mut InterpreterBinaryOpAssembler,
            rt::MemberFn::new(
                BinaryOpAssembler::Generate_DivideWithFeedback_plain
                    as unsafe fn(
                        *mut BinaryOpAssembler,
                        *const __Cr_function_fn_baa93,
                        usize,
                        usize,
                        *const __Cr_function_fn_964f8,
                        bool,
                    ) -> TNode_Object,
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
pub struct ModSmiAssembler {
    pub base: InterpreterBinaryOpAssembler,
}

impl rt::Destroy for ModSmiAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ModSmiAssembler) { ModSmiAssembler::dtor(this) }
}

impl ModSmiAssembler {
    pub unsafe fn Generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        let mut assembler = rt::room!(Self);
        Self::ctor(&raw mut assembler, state, bytecode::kModSmi, scale);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"ModSmi".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            1166,
        );
        Self::GenerateImpl(&raw mut assembler);
    }

    pub unsafe fn GenerateImpl(this: *mut Self) {
        InterpreterBinaryOpAssembler::BinaryOpSmiWithEmbeddedFeedback(
            this as *mut InterpreterBinaryOpAssembler,
            rt::MemberFn::new(
                BinaryOpAssembler::Generate_ModulusWithFeedback_plain
                    as unsafe fn(
                        *mut BinaryOpAssembler,
                        *const __Cr_function_fn_baa93,
                        usize,
                        usize,
                        *const __Cr_function_fn_964f8,
                        bool,
                    ) -> TNode_Object,
            ),
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterBinaryOpAssembler::ctor(this as *mut InterpreterBinaryOpAssembler, state, bytecode, scale);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        InterpreterBinaryOpAssembler::dtor(this as *mut InterpreterBinaryOpAssembler);
    }
}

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
    }

    pub unsafe fn Generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        let mut assembler = rt::room!(Self);
        Self::ctor(&raw mut assembler, state, bytecode::kExpSmi, scale);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"ExpSmi".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            1174,
        );
        Self::GenerateImpl(&raw mut assembler);
    }

    pub unsafe fn GenerateImpl(this: *mut Self) {
        InterpreterBinaryOpAssembler::BinaryOpSmiWithEmbeddedFeedback(
            this as *mut InterpreterBinaryOpAssembler,
            rt::MemberFn::new(
                BinaryOpAssembler::Generate_ExponentiateWithFeedback_plain
                    as unsafe fn(
                        *mut BinaryOpAssembler,
                        *const __Cr_function_fn_baa93,
                        usize,
                        usize,
                        *const __Cr_function_fn_964f8,
                        bool,
                    ) -> TNode_Object,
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
        let mut binop_asm = rt::room!(BinaryOpAssembler);
        BinaryOpAssembler::ctor(&raw mut binop_asm, CodeAssembler::state(this as *mut CodeAssembler));
        let _binop_asm = rt::guard(&raw mut binop_asm);
        let result: TNode_Object = {
            rt::large_temp!(t_1, __Cr_function_fn_baa93);
            rt::large_temp!(t_2, __Cr_function_fn_964f8);
            __Cr_function_fn_baa93::__Cr_ctor_Lambda_void_Lambda_647_fab96(
                t_1.p(),
                InterpreterBitwiseBinaryOpAssembler_BitwiseBinaryOpWithEmbeddedFeedback_Lambda { context },
            );
            BinaryOpAssembler::Generate_BitwiseBinaryOpWithFeedback(
                &raw mut binop_asm,
                bitwise_op,
                left,
                right,
                t_1.live(),
                {
                    BinaryOpAssembler::MakeEmbeddedFeedbackUpdater(
                        t_2.p(),
                        &raw mut binop_asm,
                        bytecode_array,
                        feedback_offset,
                    );
                    t_2.live()
                },
                false,
            )
        };
        InterpreterAssembler::SetAccumulator(this as *mut InterpreterAssembler, result);
        InterpreterAssembler::Dispatch(this as *mut InterpreterAssembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterBitwiseBinaryOpAssembler_BitwiseBinaryOpWithEmbeddedFeedback_Lambda {
    pub context: TNode_Context,
}

impl InterpreterBitwiseBinaryOpAssembler_BitwiseBinaryOpWithEmbeddedFeedback_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode_Context { (*this).context }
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
        let mut binop_asm = rt::room!(BinaryOpAssembler);
        BinaryOpAssembler::ctor(&raw mut binop_asm, CodeAssembler::state(this as *mut CodeAssembler));
        let _binop_asm = rt::guard(&raw mut binop_asm);
        let result: TNode_Object = {
            rt::large_temp!(t_1, __Cr_function_fn_baa93);
            rt::large_temp!(t_2, __Cr_function_fn_964f8);
            BinaryOpAssembler::Generate_BitwiseBinaryOpWithFeedback(
                &raw mut binop_asm,
                bitwise_op,
                left,
                TNode_Object::new_Smi(right),
                {
                    __Cr_function_fn_baa93::__Cr_ctor_Lambda_void_Lambda_647_478e1(
                        t_1.p(),
                        InterpreterBitwiseBinaryOpAssembler_BitwiseBinarySmiOpWithEmbeddedFeedback_Lambda { context },
                    );
                    t_1.live()
                },
                {
                    BinaryOpAssembler::MakeEmbeddedFeedbackUpdater(
                        t_2.p(),
                        &raw mut binop_asm,
                        bytecode_array,
                        feedback_offset,
                    );
                    t_2.live()
                },
                true,
            )
        };
        InterpreterAssembler::SetAccumulator(this as *mut InterpreterAssembler, result);
        InterpreterAssembler::Dispatch(this as *mut InterpreterAssembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterBitwiseBinaryOpAssembler_BitwiseBinarySmiOpWithEmbeddedFeedback_Lambda {
    pub context: TNode_Context,
}

impl InterpreterBitwiseBinaryOpAssembler_BitwiseBinarySmiOpWithEmbeddedFeedback_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode_Context { (*this).context }
}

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
    }

    pub unsafe fn Generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        let mut assembler = rt::room!(Self);
        Self::ctor(&raw mut assembler, state, bytecode::kBitwiseOr, scale);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"BitwiseOr".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            1228,
        );
        Self::GenerateImpl(&raw mut assembler);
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
    }

    pub unsafe fn Generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        let mut assembler = rt::room!(Self);
        Self::ctor(&raw mut assembler, state, bytecode::kBitwiseXor, scale);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"BitwiseXor".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            1235,
        );
        Self::GenerateImpl(&raw mut assembler);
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
    }

    pub unsafe fn Generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        let mut assembler = rt::room!(Self);
        Self::ctor(&raw mut assembler, state, bytecode::kBitwiseAnd, scale);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"BitwiseAnd".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            1242,
        );
        Self::GenerateImpl(&raw mut assembler);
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
        let mut assembler = rt::room!(Self);
        Self::ctor(&raw mut assembler, state, bytecode::kShiftLeft, scale);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"ShiftLeft".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            1252,
        );
        Self::GenerateImpl(&raw mut assembler);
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
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        InterpreterBitwiseBinaryOpAssembler::dtor(this as *mut InterpreterBitwiseBinaryOpAssembler);
    }
}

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
        let mut assembler = rt::room!(Self);
        Self::ctor(&raw mut assembler, state, bytecode::kShiftRight, scale);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"ShiftRight".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            1262,
        );
        Self::GenerateImpl(&raw mut assembler);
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
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        InterpreterBitwiseBinaryOpAssembler::dtor(this as *mut InterpreterBitwiseBinaryOpAssembler);
    }
}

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
        let mut assembler = rt::room!(Self);
        Self::ctor(&raw mut assembler, state, bytecode::kShiftRightLogical, scale);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"ShiftRightLogical".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            1272,
        );
        Self::GenerateImpl(&raw mut assembler);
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
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        InterpreterBitwiseBinaryOpAssembler::dtor(this as *mut InterpreterBitwiseBinaryOpAssembler);
    }
}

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
    }

    pub unsafe fn Generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        let mut assembler = rt::room!(Self);
        Self::ctor(&raw mut assembler, state, bytecode::kBitwiseOrSmi, scale);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"BitwiseOrSmi".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            1279,
        );
        Self::GenerateImpl(&raw mut assembler);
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
    }

    pub unsafe fn Generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        let mut assembler = rt::room!(Self);
        Self::ctor(&raw mut assembler, state, bytecode::kBitwiseXorSmi, scale);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"BitwiseXorSmi".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            1286,
        );
        Self::GenerateImpl(&raw mut assembler);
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
    }

    pub unsafe fn Generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        let mut assembler = rt::room!(Self);
        Self::ctor(&raw mut assembler, state, bytecode::kBitwiseAndSmi, scale);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"BitwiseAndSmi".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            1293,
        );
        Self::GenerateImpl(&raw mut assembler);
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
    }

    pub unsafe fn Generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        let mut assembler = rt::room!(Self);
        Self::ctor(&raw mut assembler, state, bytecode::kBitwiseNot, scale);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"BitwiseNot".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            1302,
        );
        Self::GenerateImpl(&raw mut assembler);
    }

    pub unsafe fn GenerateImpl(this: *mut Self) {
        let value = InterpreterAssembler::GetAccumulator(this as *mut InterpreterAssembler);
        let context = InterpreterAssembler::GetContext(this as *mut InterpreterAssembler);
        let bytecode_array = InterpreterAssembler::BytecodeArrayTaggedPointer(this as *mut InterpreterAssembler);
        let feedback_offset = InterpreterAssembler::BytecodeOperandOffset(
            this as *mut InterpreterAssembler,
            kUnaryEmbeddedFeedbackOperandIndex,
        );
        let mut unary_op_asm = rt::room!(UnaryOpAssembler);
        UnaryOpAssembler::ctor(&raw mut unary_op_asm, CodeAssembler::state(this as *mut CodeAssembler));
        let _unary_op_asm = rt::guard(&raw mut unary_op_asm);
        let result: TNode_Object = {
            rt::large_temp!(t_1, __Cr_function_fn_964f8);
            UnaryOpAssembler::MakeEmbeddedFeedbackUpdater(
                t_1.p(),
                &raw mut unary_op_asm,
                bytecode_array,
                feedback_offset,
            );
            UnaryOpAssembler::Generate_BitwiseNotWithFeedback(&raw mut unary_op_asm, context, value, t_1.live())
        };
        InterpreterAssembler::SetAccumulator(this as *mut InterpreterAssembler, result);
        InterpreterAssembler::Dispatch(this as *mut InterpreterAssembler);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { InterpreterAssembler::dtor(this as *mut InterpreterAssembler); }
}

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
        let mut assembler = rt::room!(Self);
        Self::ctor(&raw mut assembler, state, bytecode::kShiftLeftSmi, scale);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"ShiftLeftSmi".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            1326,
        );
        Self::GenerateImpl(&raw mut assembler);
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
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        InterpreterBitwiseBinaryOpAssembler::dtor(this as *mut InterpreterBitwiseBinaryOpAssembler);
    }
}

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
        let mut assembler = rt::room!(Self);
        Self::ctor(&raw mut assembler, state, bytecode::kShiftRightSmi, scale);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"ShiftRightSmi".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            1335,
        );
        Self::GenerateImpl(&raw mut assembler);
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
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        InterpreterBitwiseBinaryOpAssembler::dtor(this as *mut InterpreterBitwiseBinaryOpAssembler);
    }
}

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
        let mut assembler = rt::room!(Self);
        Self::ctor(&raw mut assembler, state, bytecode::kShiftRightLogicalSmi, scale);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"ShiftRightLogicalSmi".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            1344,
        );
        Self::GenerateImpl(&raw mut assembler);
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
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        InterpreterBitwiseBinaryOpAssembler::dtor(this as *mut InterpreterBitwiseBinaryOpAssembler);
    }
}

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
        let mut assembler = rt::room!(Self);
        Self::ctor(&raw mut assembler, state, bytecode::kNegate, scale);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"Negate".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            1351,
        );
        Self::GenerateImpl(&raw mut assembler);
    }

    pub unsafe fn GenerateImpl(this: *mut Self) {
        let value = InterpreterAssembler::GetAccumulator(this as *mut InterpreterAssembler);
        let context = InterpreterAssembler::GetContext(this as *mut InterpreterAssembler);
        let bytecode_array = InterpreterAssembler::BytecodeArrayTaggedPointer(this as *mut InterpreterAssembler);
        let feedback_offset = InterpreterAssembler::BytecodeOperandOffset(
            this as *mut InterpreterAssembler,
            kUnaryEmbeddedFeedbackOperandIndex,
        );
        let mut unary_op_asm = rt::room!(UnaryOpAssembler);
        UnaryOpAssembler::ctor(&raw mut unary_op_asm, CodeAssembler::state(this as *mut CodeAssembler));
        let _unary_op_asm = rt::guard(&raw mut unary_op_asm);
        let result: TNode_Object = {
            rt::large_temp!(t_1, __Cr_function_fn_964f8);
            UnaryOpAssembler::MakeEmbeddedFeedbackUpdater(
                t_1.p(),
                &raw mut unary_op_asm,
                bytecode_array,
                feedback_offset,
            );
            UnaryOpAssembler::Generate_NegateWithFeedback(&raw mut unary_op_asm, context, value, t_1.live())
        };
        InterpreterAssembler::SetAccumulator(this as *mut InterpreterAssembler, result);
        InterpreterAssembler::Dispatch(this as *mut InterpreterAssembler);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::ctor(this as *mut InterpreterAssembler, state, bytecode, scale);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { InterpreterAssembler::dtor(this as *mut InterpreterAssembler); }
}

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
        let mut assembler = rt::room!(Self);
        Self::ctor(&raw mut assembler, state, bytecode::kToName, scale);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"ToName".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            1371,
        );
        Self::GenerateImpl(&raw mut assembler);
    }

    pub unsafe fn GenerateImpl(this: *mut Self) {
        let object = InterpreterAssembler::GetAccumulator(this as *mut InterpreterAssembler);
        let context = InterpreterAssembler::GetContext(this as *mut InterpreterAssembler);
        let result = CodeAssembler::CallBuiltin_Object_TNode_Object(
            this as *mut CodeAssembler,
            builtin::ToName,
            TNode_Object::new_Context(context),
            object,
        );
        InterpreterAssembler::SetAccumulator(this as *mut InterpreterAssembler, result);
        InterpreterAssembler::Dispatch(this as *mut InterpreterAssembler);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::ctor(this as *mut InterpreterAssembler, state, bytecode, scale);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { InterpreterAssembler::dtor(this as *mut InterpreterAssembler); }
}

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
        let mut assembler = rt::room!(Self);
        Self::ctor(&raw mut assembler, state, bytecode::kToNumber, scale);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"ToNumber".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            1382,
        );
        Self::GenerateImpl(&raw mut assembler);
    }

    pub unsafe fn GenerateImpl(this: *mut Self) {
        InterpreterAssembler::ToNumberOrNumeric(this as *mut InterpreterAssembler, object_conversion::kToNumber);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::ctor(this as *mut InterpreterAssembler, state, bytecode, scale);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { InterpreterAssembler::dtor(this as *mut InterpreterAssembler); }
}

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
        let mut assembler = rt::room!(Self);
        Self::ctor(&raw mut assembler, state, bytecode::kToNumeric, scale);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"ToNumeric".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            1389,
        );
        Self::GenerateImpl(&raw mut assembler);
    }

    pub unsafe fn GenerateImpl(this: *mut Self) {
        InterpreterAssembler::ToNumberOrNumeric(this as *mut InterpreterAssembler, object_conversion::kToNumeric);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::ctor(this as *mut InterpreterAssembler, state, bytecode, scale);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { InterpreterAssembler::dtor(this as *mut InterpreterAssembler); }
}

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
        let mut assembler = rt::room!(Self);
        Self::ctor(&raw mut assembler, state, bytecode::kToObject, scale);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"ToObject".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            1396,
        );
        Self::GenerateImpl(&raw mut assembler);
    }

    pub unsafe fn GenerateImpl(this: *mut Self) {
        let accumulator = InterpreterAssembler::GetAccumulator(this as *mut InterpreterAssembler);
        let context = InterpreterAssembler::GetContext(this as *mut InterpreterAssembler);
        let result = CodeAssembler::CallBuiltin_Object_TNode_Object(
            this as *mut CodeAssembler,
            builtin::ToObject,
            TNode_Object::new_Context(context),
            accumulator,
        );
        InterpreterAssembler::StoreRegisterAtOperandIndex(this as *mut InterpreterAssembler, result, 0);
        InterpreterAssembler::Dispatch(this as *mut InterpreterAssembler);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::ctor(this as *mut InterpreterAssembler, state, bytecode, scale);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { InterpreterAssembler::dtor(this as *mut InterpreterAssembler); }
}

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
        let mut assembler = rt::room!(Self);
        Self::ctor(&raw mut assembler, state, bytecode::kToString, scale);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"ToString".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            1407,
        );
        Self::GenerateImpl(&raw mut assembler);
    }

    pub unsafe fn GenerateImpl(this: *mut Self) {
        InterpreterAssembler::SetAccumulator(
            this as *mut InterpreterAssembler,
            TNode_Object::new_String_(CodeStubAssembler::ToString_Inline(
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
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { InterpreterAssembler::dtor(this as *mut InterpreterAssembler); }
}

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
        let mut assembler = rt::room!(Self);
        Self::ctor(&raw mut assembler, state, bytecode::kToBoolean, scale);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"ToBoolean".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            1415,
        );
        Self::GenerateImpl(&raw mut assembler);
    }

    pub unsafe fn GenerateImpl(this: *mut Self) {
        let value = InterpreterAssembler::GetAccumulator(this as *mut InterpreterAssembler);
        let mut result = rt::room!(TypedCodeAssemblerVariable_Boolean);
        TypedCodeAssemblerVariable_Boolean::ctor(&raw mut result, this as *mut CodeAssembler);
        let _result = rt::guard(&raw mut result);
        let mut if_true = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(&raw mut if_true, this as *mut CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _if_true = rt::guard(&raw mut if_true);
        let mut if_false = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(&raw mut if_false, this as *mut CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _if_false = rt::guard(&raw mut if_false);
        let mut end = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(&raw mut end, this as *mut CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _end = rt::guard(&raw mut end);
        CodeStubAssembler::BranchIfToBooleanIsTrue(
            this as *mut CodeStubAssembler,
            value,
            &raw mut if_true,
            &raw mut if_false,
        );
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut if_true);
        TypedCodeAssemblerVariable_Boolean::op_assign(
            &raw mut result,
            TNode_Boolean::new_ReadOnly_True(CodeStubAssembler::TrueConstant(this as *mut CodeStubAssembler)),
        );
        CodeAssembler::Goto(this as *mut CodeAssembler, &raw mut end);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut if_false);
        TypedCodeAssemblerVariable_Boolean::op_assign(
            &raw mut result,
            TNode_Boolean::new_ReadOnly_False(CodeStubAssembler::FalseConstant(this as *mut CodeStubAssembler)),
        );
        CodeAssembler::Goto(this as *mut CodeAssembler, &raw mut end);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut end);
        InterpreterAssembler::SetAccumulator(
            this as *mut InterpreterAssembler,
            TNode_Object::new_Boolean(TypedCodeAssemblerVariable_Boolean::value(&raw const result)),
        );
        InterpreterAssembler::Dispatch(this as *mut InterpreterAssembler);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::ctor(this as *mut InterpreterAssembler, state, bytecode, scale);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { InterpreterAssembler::dtor(this as *mut InterpreterAssembler); }
}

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
        let mut assembler = rt::room!(Self);
        Self::ctor(&raw mut assembler, state, bytecode::kInc, scale);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"Inc".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            1438,
        );
        Self::GenerateImpl(&raw mut assembler);
    }

    pub unsafe fn GenerateImpl(this: *mut Self) {
        let value = InterpreterAssembler::GetAccumulator(this as *mut InterpreterAssembler);
        let context = InterpreterAssembler::GetContext(this as *mut InterpreterAssembler);
        let bytecode_array = InterpreterAssembler::BytecodeArrayTaggedPointer(this as *mut InterpreterAssembler);
        let feedback_offset = InterpreterAssembler::BytecodeOperandOffset(
            this as *mut InterpreterAssembler,
            kUnaryEmbeddedFeedbackOperandIndex,
        );
        let mut unary_op_asm = rt::room!(UnaryOpAssembler);
        UnaryOpAssembler::ctor(&raw mut unary_op_asm, CodeAssembler::state(this as *mut CodeAssembler));
        let _unary_op_asm = rt::guard(&raw mut unary_op_asm);
        let result: TNode_Object = {
            rt::large_temp!(t_1, __Cr_function_fn_964f8);
            UnaryOpAssembler::MakeEmbeddedFeedbackUpdater(
                t_1.p(),
                &raw mut unary_op_asm,
                bytecode_array,
                feedback_offset,
            );
            UnaryOpAssembler::Generate_IncrementWithFeedback(&raw mut unary_op_asm, context, value, t_1.live())
        };
        InterpreterAssembler::SetAccumulator(this as *mut InterpreterAssembler, result);
        InterpreterAssembler::Dispatch(this as *mut InterpreterAssembler);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::ctor(this as *mut InterpreterAssembler, state, bytecode, scale);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { InterpreterAssembler::dtor(this as *mut InterpreterAssembler); }
}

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
    }

    pub unsafe fn Generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        let mut assembler = rt::room!(Self);
        Self::ctor(&raw mut assembler, state, bytecode::kDec, scale);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"Dec".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            1458,
        );
        Self::GenerateImpl(&raw mut assembler);
    }

    pub unsafe fn GenerateImpl(this: *mut Self) {
        let value = InterpreterAssembler::GetAccumulator(this as *mut InterpreterAssembler);
        let context = InterpreterAssembler::GetContext(this as *mut InterpreterAssembler);
        let bytecode_array = InterpreterAssembler::BytecodeArrayTaggedPointer(this as *mut InterpreterAssembler);
        let feedback_offset = InterpreterAssembler::BytecodeOperandOffset(
            this as *mut InterpreterAssembler,
            kUnaryEmbeddedFeedbackOperandIndex,
        );
        let mut unary_op_asm = rt::room!(UnaryOpAssembler);
        UnaryOpAssembler::ctor(&raw mut unary_op_asm, CodeAssembler::state(this as *mut CodeAssembler));
        let _unary_op_asm = rt::guard(&raw mut unary_op_asm);
        let result: TNode_Object = {
            rt::large_temp!(t_1, __Cr_function_fn_964f8);
            UnaryOpAssembler::MakeEmbeddedFeedbackUpdater(
                t_1.p(),
                &raw mut unary_op_asm,
                bytecode_array,
                feedback_offset,
            );
            UnaryOpAssembler::Generate_DecrementWithFeedback(&raw mut unary_op_asm, context, value, t_1.live())
        };
        InterpreterAssembler::SetAccumulator(this as *mut InterpreterAssembler, result);
        InterpreterAssembler::Dispatch(this as *mut InterpreterAssembler);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { InterpreterAssembler::dtor(this as *mut InterpreterAssembler); }
}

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
        let mut assembler = rt::room!(Self);
        Self::ctor(&raw mut assembler, state, bytecode::kToBooleanLogicalNot, scale);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"ToBooleanLogicalNot".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            1479,
        );
        Self::GenerateImpl(&raw mut assembler);
    }

    pub unsafe fn GenerateImpl(this: *mut Self) {
        let value = InterpreterAssembler::GetAccumulator(this as *mut InterpreterAssembler);
        let mut result = rt::room!(TypedCodeAssemblerVariable_Boolean);
        TypedCodeAssemblerVariable_Boolean::ctor(&raw mut result, this as *mut CodeAssembler);
        let _result = rt::guard(&raw mut result);
        let mut if_true = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(&raw mut if_true, this as *mut CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _if_true = rt::guard(&raw mut if_true);
        let mut if_false = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(&raw mut if_false, this as *mut CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _if_false = rt::guard(&raw mut if_false);
        let mut end = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(&raw mut end, this as *mut CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _end = rt::guard(&raw mut end);
        CodeStubAssembler::BranchIfToBooleanIsTrue(
            this as *mut CodeStubAssembler,
            value,
            &raw mut if_true,
            &raw mut if_false,
        );
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut if_true);
        TypedCodeAssemblerVariable_Boolean::op_assign(
            &raw mut result,
            TNode_Boolean::new_ReadOnly_False(CodeStubAssembler::FalseConstant(this as *mut CodeStubAssembler)),
        );
        CodeAssembler::Goto(this as *mut CodeAssembler, &raw mut end);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut if_false);
        TypedCodeAssemblerVariable_Boolean::op_assign(
            &raw mut result,
            TNode_Boolean::new_ReadOnly_True(CodeStubAssembler::TrueConstant(this as *mut CodeStubAssembler)),
        );
        CodeAssembler::Goto(this as *mut CodeAssembler, &raw mut end);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut end);
        InterpreterAssembler::SetAccumulator(
            this as *mut InterpreterAssembler,
            TNode_Object::new_Boolean(TypedCodeAssemblerVariable_Boolean::value(&raw const result)),
        );
        InterpreterAssembler::Dispatch(this as *mut InterpreterAssembler);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::ctor(this as *mut InterpreterAssembler, state, bytecode, scale);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { InterpreterAssembler::dtor(this as *mut InterpreterAssembler); }
}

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
        let mut assembler = rt::room!(Self);
        Self::ctor(&raw mut assembler, state, bytecode::kLogicalNot, scale);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"LogicalNot".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            1503,
        );
        Self::GenerateImpl(&raw mut assembler);
    }

    pub unsafe fn GenerateImpl(this: *mut Self) {
        let value = InterpreterAssembler::GetAccumulator(this as *mut InterpreterAssembler);
        let mut result = rt::room!(TypedCodeAssemblerVariable_Boolean);
        TypedCodeAssemblerVariable_Boolean::ctor(&raw mut result, this as *mut CodeAssembler);
        let _result = rt::guard(&raw mut result);
        let mut if_true = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(&raw mut if_true, this as *mut CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _if_true = rt::guard(&raw mut if_true);
        let mut if_false = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(&raw mut if_false, this as *mut CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _if_false = rt::guard(&raw mut if_false);
        let mut end = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(&raw mut end, this as *mut CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _end = rt::guard(&raw mut end);
        let true_value = TNode_True::new_ReadOnly_True(CodeStubAssembler::TrueConstant(this as *mut CodeStubAssembler));
        let false_value =
            TNode_False::new_ReadOnly_False(CodeStubAssembler::FalseConstant(this as *mut CodeStubAssembler));
        CodeAssembler::Branch_TNode_IntegralT(
            this as *mut CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeStubAssembler::TaggedEqual(
                this as *mut CodeStubAssembler,
                TNode_0ae0::new_Object(value),
                TNode_0ae0::new_True(true_value),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_13935.p() }),
            )),
            &raw mut if_true,
            &raw mut if_false,
            branch_hint::kNone,
        );
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut if_true);
        TypedCodeAssemblerVariable_Boolean::op_assign(&raw mut result, TNode_Boolean::new_False(false_value));
        CodeAssembler::Goto(this as *mut CodeAssembler, &raw mut end);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut if_false);
        TypedCodeAssemblerVariable_Boolean::op_assign(&raw mut result, TNode_Boolean::new_True(true_value));
        CodeAssembler::Goto(this as *mut CodeAssembler, &raw mut end);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut end);
        InterpreterAssembler::SetAccumulator(
            this as *mut InterpreterAssembler,
            TNode_Object::new_Boolean(TypedCodeAssemblerVariable_Boolean::value(&raw const result)),
        );
        InterpreterAssembler::Dispatch(this as *mut InterpreterAssembler);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::ctor(this as *mut InterpreterAssembler, state, bytecode, scale);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { InterpreterAssembler::dtor(this as *mut InterpreterAssembler); }
}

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
        let mut assembler = rt::room!(Self);
        Self::ctor(&raw mut assembler, state, bytecode::kTypeOf, scale);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"TypeOf".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            1530,
        );
        Self::GenerateImpl(&raw mut assembler);
    }

    pub unsafe fn GenerateImpl(this: *mut Self) {
        let value = InterpreterAssembler::GetAccumulator(this as *mut InterpreterAssembler);
        let slot_id = InterpreterAssembler::BytecodeOperandFeedbackSlot(this as *mut InterpreterAssembler, 0);
        let maybe_feedback_vector = InterpreterAssembler::LoadFeedbackVector(this as *mut InterpreterAssembler);
        let result = CodeStubAssembler::Typeof(
            this as *mut CodeStubAssembler,
            value,
            optional_TNode_UintPtrT::new_TNode_UintPtrT_ref_0(slot_id),
            optional_TNode_HeapObject::new_b765(maybe_feedback_vector),
        );
        InterpreterAssembler::SetAccumulator(this as *mut InterpreterAssembler, TNode_Object::new_String_(result));
        InterpreterAssembler::Dispatch(this as *mut InterpreterAssembler);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::ctor(this as *mut InterpreterAssembler, state, bytecode, scale);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { InterpreterAssembler::dtor(this as *mut InterpreterAssembler); }
}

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
    }

    pub unsafe fn Generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        let mut assembler = rt::room!(Self);
        Self::ctor(&raw mut assembler, state, bytecode::kDeletePropertyStrict, scale);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"DeletePropertyStrict".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            1544,
        );
        Self::GenerateImpl(&raw mut assembler);
    }

    pub unsafe fn GenerateImpl(this: *mut Self) {
        let object = InterpreterAssembler::LoadRegisterAtOperandIndex(this as *mut InterpreterAssembler, 0);
        let key = InterpreterAssembler::GetAccumulator(this as *mut InterpreterAssembler);
        let context = InterpreterAssembler::GetContext(this as *mut InterpreterAssembler);
        let result = CodeAssembler::CallBuiltin_Object_8378(
            this as *mut CodeAssembler,
            builtin::DeleteProperty,
            TNode_Object::new_Context(context),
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
    }

    pub unsafe fn Generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        let mut assembler = rt::room!(Self);
        Self::ctor(&raw mut assembler, state, bytecode::kDeletePropertySloppy, scale);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"DeletePropertySloppy".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            1559,
        );
        Self::GenerateImpl(&raw mut assembler);
    }

    pub unsafe fn GenerateImpl(this: *mut Self) {
        let object = InterpreterAssembler::LoadRegisterAtOperandIndex(this as *mut InterpreterAssembler, 0);
        let key = InterpreterAssembler::GetAccumulator(this as *mut InterpreterAssembler);
        let context = InterpreterAssembler::GetContext(this as *mut InterpreterAssembler);
        let result = CodeAssembler::CallBuiltin_Object_8378(
            this as *mut CodeAssembler,
            builtin::DeleteProperty,
            TNode_Object::new_Context(context),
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
        let mut assembler = rt::room!(Self);
        Self::ctor(&raw mut assembler, state, bytecode::kGetSuperConstructor, scale);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"GetSuperConstructor".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            1574,
        );
        Self::GenerateImpl(&raw mut assembler);
    }

    pub unsafe fn GenerateImpl(this: *mut Self) {
        let active_function =
            CodeAssembler_CheckedNode_Object_1::to_TNode_JSFunction_JSFunction(&mut CodeAssembler::Cast_Object(
                this as *mut CodeAssembler,
                InterpreterAssembler::GetAccumulator(this as *mut InterpreterAssembler),
                rt::EMPTY.as_ptr(),
            ));
        let result = TNode_Object::new_HeapObject(CodeStubAssembler::GetSuperConstructor(
            this as *mut CodeStubAssembler,
            active_function,
        ));
        InterpreterAssembler::StoreRegisterAtOperandIndex(this as *mut InterpreterAssembler, result, 0);
        InterpreterAssembler::Dispatch(this as *mut InterpreterAssembler);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::ctor(this as *mut InterpreterAssembler, state, bytecode, scale);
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

    // Generates code to perform a JS call that collects type feedback.
    #[inline]
    pub unsafe fn JSCall(this: *mut Self, receiver_mode: ConvertReceiverMode) {
        let function = CodeAssembler_CheckedNode_Object_1::to_TNode_JSAny_JSAny(&mut CodeAssembler::Cast_Object(
            this as *mut CodeAssembler,
            InterpreterAssembler::LoadRegisterAtOperandIndex(this as *mut InterpreterAssembler, 0),
            rt::EMPTY.as_ptr(),
        ));
        let args = InterpreterAssembler::GetRegisterListAtOperandIndex(this as *mut InterpreterAssembler, 1);
        let context = InterpreterAssembler::GetContext(this as *mut InterpreterAssembler);
        // Collect the {function} feedback.
        rt::large!(receiver, __Cr_function_fn_a1118);
        __Cr_function_fn_a1118::__Cr_ctor_Lambda_void_Lambda_647_393d1(
            receiver,
            InterpreterJSCallAssembler_JSCall_Lambda { this_: this, receiver_mode },
        );
        let _receiver = rt::guard(receiver);
        let slot_id = InterpreterAssembler::BytecodeOperandFeedbackSlot(this as *mut InterpreterAssembler, 3);
        let maybe_feedback_vector = InterpreterAssembler::LoadFeedbackVector(this as *mut InterpreterAssembler);
        TorqueGeneratedExportedMacrosAssembler::CollectCallFeedback(
            &raw mut (*this).base.base.base_TorqueGeneratedExportedMacrosAssembler,
            function,
            &mut rt::scoped(__Cr_function_fn_a1118::__Cr_new_function_fn_ref_28cb7(receiver)).0,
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
    pub unsafe fn call(this: *const Self) -> TNode_JSAny {
        if (*this).receiver_mode == convert_receiver_mode::kNullOrUndefined {
            TNode_JSAny::new_ReadOnly_Undefined(CodeStubAssembler::UndefinedConstant(
                (*this).this_ as *mut CodeStubAssembler,
            ))
        } else {
            CodeAssembler_CheckedNode_Object_1::to_TNode_JSAny_JSAny(&mut CodeAssembler::Cast_Object(
                (*this).this_ as *mut CodeAssembler,
                InterpreterAssembler::LoadRegisterAtOperandIndex((*this).this_ as *mut InterpreterAssembler, 1),
                rt::EMPTY.as_ptr(),
            ))
        }
    }
}

impl InterpreterJSCallAssembler {
    // Generates code to perform a JS call with a known number of arguments that
    // collects type feedback.
    #[inline]
    pub unsafe fn JSCallN(this: *mut Self, arg_count: i32, receiver_mode: ConvertReceiverMode) {
        // Indices and counts of operands on the bytecode.
        let kFirstArgumentOperandIndex: i32 = 1;
        let kReceiverOperandCount: i32 = if receiver_mode == convert_receiver_mode::kNullOrUndefined { 0 } else { 1 };
        let kReceiverAndArgOperandCount: i32 = kReceiverOperandCount.wrapping_add(arg_count);
        let function = CodeAssembler_CheckedNode_Object_1::to_TNode_JSAny_JSAny(&mut CodeAssembler::Cast_Object(
            this as *mut CodeAssembler,
            InterpreterAssembler::LoadRegisterAtOperandIndex(this as *mut InterpreterAssembler, 0),
            rt::EMPTY.as_ptr(),
        ));
        let context = InterpreterAssembler::GetContext(this as *mut InterpreterAssembler);
        // Collect the {function} feedback.
        rt::large!(receiver, __Cr_function_fn_a1118);
        __Cr_function_fn_a1118::__Cr_ctor_Lambda_void_Lambda_647_2fa61(
            receiver,
            InterpreterJSCallAssembler_JSCallN_Lambda { this_: this, receiver_mode },
        );
        let _receiver = rt::guard(receiver);
        let kSlotOperandIndex: i32 = kFirstArgumentOperandIndex.wrapping_add(kReceiverAndArgOperandCount);
        let slot_id =
            InterpreterAssembler::BytecodeOperandFeedbackSlot(this as *mut InterpreterAssembler, kSlotOperandIndex);
        let maybe_feedback_vector = InterpreterAssembler::LoadFeedbackVector(this as *mut InterpreterAssembler);
        TorqueGeneratedExportedMacrosAssembler::CollectCallFeedback(
            &raw mut (*this).base.base.base_TorqueGeneratedExportedMacrosAssembler,
            function,
            &mut rt::scoped(__Cr_function_fn_a1118::__Cr_new_function_fn_ref_28cb7(receiver)).0,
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
                    TNode_Word32T::new_Int32T(CodeAssembler::Int32Constant(this as *mut CodeAssembler, arg_count)),
                    receiver_mode,
                );
            }
            1 => {
                InterpreterAssembler::CallJSAndDispatch_TNode_Object(
                    this as *mut InterpreterAssembler,
                    function,
                    context,
                    TNode_Word32T::new_Int32T(CodeAssembler::Int32Constant(this as *mut CodeAssembler, arg_count)),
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
                    TNode_Word32T::new_Int32T(CodeAssembler::Int32Constant(this as *mut CodeAssembler, arg_count)),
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
                    TNode_Word32T::new_Int32T(CodeAssembler::Int32Constant(this as *mut CodeAssembler, arg_count)),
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
    pub unsafe fn call(this: *const Self) -> TNode_JSAny {
        if (*this).receiver_mode == convert_receiver_mode::kNullOrUndefined {
            TNode_JSAny::new_ReadOnly_Undefined(CodeStubAssembler::UndefinedConstant(
                (*this).this_ as *mut CodeStubAssembler,
            ))
        } else {
            CodeAssembler_CheckedNode_Object_1::to_TNode_JSAny_JSAny(&mut CodeAssembler::Cast_Object(
                (*this).this_ as *mut CodeAssembler,
                InterpreterAssembler::LoadRegisterAtOperandIndex((*this).this_ as *mut InterpreterAssembler, 1),
                rt::EMPTY.as_ptr(),
            ))
        }
    }
}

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
    }

    pub unsafe fn Generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        let mut assembler = rt::room!(Self);
        Self::ctor(&raw mut assembler, state, bytecode::kCallAnyReceiver, scale);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"CallAnyReceiver".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            1673,
        );
        Self::GenerateImpl(&raw mut assembler);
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
        let mut assembler = rt::room!(Self);
        Self::ctor(&raw mut assembler, state, bytecode::kCallProperty, scale);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"CallProperty".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            1677,
        );
        Self::GenerateImpl(&raw mut assembler);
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
        let mut assembler = rt::room!(Self);
        Self::ctor(&raw mut assembler, state, bytecode::kCallProperty0, scale);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"CallProperty0".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            1681,
        );
        Self::GenerateImpl(&raw mut assembler);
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
        let mut assembler = rt::room!(Self);
        Self::ctor(&raw mut assembler, state, bytecode::kCallProperty1, scale);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"CallProperty1".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            1685,
        );
        Self::GenerateImpl(&raw mut assembler);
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
        let mut assembler = rt::room!(Self);
        Self::ctor(&raw mut assembler, state, bytecode::kCallProperty2, scale);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"CallProperty2".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            1689,
        );
        Self::GenerateImpl(&raw mut assembler);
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
        let mut assembler = rt::room!(Self);
        Self::ctor(&raw mut assembler, state, bytecode::kCallUndefinedReceiver, scale);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"CallUndefinedReceiver".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            1693,
        );
        Self::GenerateImpl(&raw mut assembler);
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
        let mut assembler = rt::room!(Self);
        Self::ctor(&raw mut assembler, state, bytecode::kCallUndefinedReceiver0, scale);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"CallUndefinedReceiver0".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            1697,
        );
        Self::GenerateImpl(&raw mut assembler);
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
        let mut assembler = rt::room!(Self);
        Self::ctor(&raw mut assembler, state, bytecode::kCallUndefinedReceiver1, scale);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"CallUndefinedReceiver1".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            1701,
        );
        Self::GenerateImpl(&raw mut assembler);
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
        let mut assembler = rt::room!(Self);
        Self::ctor(&raw mut assembler, state, bytecode::kCallUndefinedReceiver2, scale);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"CallUndefinedReceiver2".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            1705,
        );
        Self::GenerateImpl(&raw mut assembler);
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
    }

    pub unsafe fn Generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        let mut assembler = rt::room!(Self);
        Self::ctor(&raw mut assembler, state, bytecode::kCallRuntime, scale);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"CallRuntime".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            1714,
        );
        Self::GenerateImpl(&raw mut assembler);
    }

    pub unsafe fn GenerateImpl(this: *mut Self) {
        let function_id = InterpreterAssembler::BytecodeOperandRuntimeId(this as *mut InterpreterAssembler, 0);
        let args = InterpreterAssembler::GetRegisterListAtOperandIndex(this as *mut InterpreterAssembler, 1);
        let context = InterpreterAssembler::GetContext(this as *mut InterpreterAssembler);
        let result = InterpreterAssembler::CallRuntimeN_Object(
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
        let mut assembler = rt::room!(Self);
        Self::ctor(&raw mut assembler, state, bytecode::kInvokeIntrinsic, scale);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"InvokeIntrinsic".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            1728,
        );
        Self::GenerateImpl(&raw mut assembler);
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
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { InterpreterAssembler::dtor(this as *mut InterpreterAssembler); }
}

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
    }

    pub unsafe fn Generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        let mut assembler = rt::room!(Self);
        Self::ctor(&raw mut assembler, state, bytecode::kCallRuntimeForPair, scale);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"CallRuntimeForPair".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            1744,
        );
        Self::GenerateImpl(&raw mut assembler);
    }

    pub unsafe fn GenerateImpl(this: *mut Self) {
        // Call the runtime function.
        let function_id = InterpreterAssembler::BytecodeOperandRuntimeId(this as *mut InterpreterAssembler, 0);
        let args = InterpreterAssembler::GetRegisterListAtOperandIndex(this as *mut InterpreterAssembler, 1);
        let context = InterpreterAssembler::GetContext(this as *mut InterpreterAssembler);
        let result_pair = InterpreterAssembler::CallRuntimeN_PairT_Object_Object(
            this as *mut InterpreterAssembler,
            function_id,
            context,
            &raw const args,
            2,
        );
        // Store the results in <first_return> and <first_return + 1>
        let result0 = CodeAssembler::Projection_0_Object_Object(this as *mut CodeAssembler, result_pair);
        let result1 = CodeAssembler::Projection_1_Object_Object(this as *mut CodeAssembler, result_pair);
        InterpreterAssembler::StoreRegisterPairAtOperandIndex(this as *mut InterpreterAssembler, result0, result1, 3);
        InterpreterAssembler::ClobberAccumulator(this as *mut InterpreterAssembler, result0);
        InterpreterAssembler::Dispatch(this as *mut InterpreterAssembler);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { InterpreterAssembler::dtor(this as *mut InterpreterAssembler); }
}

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
    }

    pub unsafe fn Generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        let mut assembler = rt::room!(Self);
        Self::ctor(&raw mut assembler, state, bytecode::kCallJSRuntime, scale);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"CallJSRuntime".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            1763,
        );
        Self::GenerateImpl(&raw mut assembler);
    }

    pub unsafe fn GenerateImpl(this: *mut Self) {
        let context_index = CodeAssembler::Signed(
            this as *mut CodeAssembler,
            TNode_WordT::new_UintPtrT(InterpreterAssembler::BytecodeOperandNativeContextIndex(
                this as *mut InterpreterAssembler,
                0,
            )),
        );
        let args = InterpreterAssembler::GetRegisterListAtOperandIndex(this as *mut InterpreterAssembler, 1);
        // Get the function to call from the native context.
        let context = InterpreterAssembler::GetContext(this as *mut InterpreterAssembler);
        let native_context = CodeStubAssembler::LoadNativeContext(this as *mut CodeStubAssembler, context);
        let function = CodeAssembler_CheckedNode_Object_1::to_TNode_JSAny_JSAny(&mut CodeAssembler::Cast_Object(
            this as *mut CodeAssembler,
            TorqueGeneratedExportedMacrosAssembler::LoadContextElementNoCell_TNode_IntPtrT(
                &raw mut (*this).base.base.base_TorqueGeneratedExportedMacrosAssembler,
                TNode_Context::new_NativeContext(native_context),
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
    }

    pub unsafe fn Generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        let mut assembler = rt::room!(Self);
        Self::ctor(&raw mut assembler, state, bytecode::kCallWithSpread, scale);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"CallWithSpread".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            1784,
        );
        Self::GenerateImpl(&raw mut assembler);
    }

    pub unsafe fn GenerateImpl(this: *mut Self) {
        let callable = CodeAssembler_CheckedNode_Object_1::to_TNode_JSAny_JSAny(&mut CodeAssembler::Cast_Object(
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
    }

    pub unsafe fn Generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        let mut assembler = rt::room!(Self);
        Self::ctor(&raw mut assembler, state, bytecode::kConstructWithSpread, scale);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"ConstructWithSpread".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            1800,
        );
        Self::GenerateImpl(&raw mut assembler);
    }

    pub unsafe fn GenerateImpl(this: *mut Self) {
        let new_target = CodeAssembler_CheckedNode_Object_1::to_TNode_JSAny_JSAny(&mut CodeAssembler::Cast_Object(
            this as *mut CodeAssembler,
            InterpreterAssembler::GetAccumulator(this as *mut InterpreterAssembler),
            rt::EMPTY.as_ptr(),
        ));
        let constructor = CodeAssembler_CheckedNode_Object_1::to_TNode_JSAny_JSAny(&mut CodeAssembler::Cast_Object(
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
    }

    pub unsafe fn Generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        let mut assembler = rt::room!(Self);
        Self::ctor(&raw mut assembler, state, bytecode::kConstructForwardAllArgs, scale);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"ConstructForwardAllArgs".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            1817,
        );
        Self::GenerateImpl(&raw mut assembler);
    }

    pub unsafe fn GenerateImpl(this: *mut Self) {
        let new_target = CodeAssembler_CheckedNode_Object_1::to_TNode_JSAny_JSAny(&mut CodeAssembler::Cast_Object(
            this as *mut CodeAssembler,
            InterpreterAssembler::GetAccumulator(this as *mut InterpreterAssembler),
            rt::EMPTY.as_ptr(),
        ));
        let constructor = CodeAssembler_CheckedNode_Object_1::to_TNode_JSAny_JSAny(&mut CodeAssembler::Cast_Object(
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
    }

    pub unsafe fn Generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        let mut assembler = rt::room!(Self);
        Self::ctor(&raw mut assembler, state, bytecode::kConstruct, scale);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"Construct".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            1834,
        );
        Self::GenerateImpl(&raw mut assembler);
    }

    pub unsafe fn GenerateImpl(this: *mut Self) {
        let new_target = CodeAssembler_CheckedNode_Object_1::to_TNode_JSAny_JSAny(&mut CodeAssembler::Cast_Object(
            this as *mut CodeAssembler,
            InterpreterAssembler::GetAccumulator(this as *mut InterpreterAssembler),
            rt::EMPTY.as_ptr(),
        ));
        let constructor = CodeAssembler_CheckedNode_Object_1::to_TNode_JSAny_JSAny(&mut CodeAssembler::Cast_Object(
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
        let mut var_type_feedback = rt::room!(TypedCodeAssemblerVariable_Smi);
        TypedCodeAssemblerVariable_Smi::ctor(&raw mut var_type_feedback, this as *mut CodeAssembler);
        let _var_type_feedback = rt::guard(&raw mut var_type_feedback);
        let mut var_exception = rt::room!(TypedCodeAssemblerVariable_Object);
        TypedCodeAssemblerVariable_Object::ctor(&raw mut var_exception, this as *mut CodeAssembler);
        let _var_exception = rt::guard(&raw mut var_exception);
        let mut if_exception = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(&raw mut if_exception, this as *mut CodeAssembler, CodeAssemblerLabel::kDeferred);
        let _if_exception = rt::guard(&raw mut if_exception);
        let mut result = TNode_Boolean::new();
        {
            let mut handler = rt::room!(ScopedExceptionHandler);
            ScopedExceptionHandler::ctor_CodeAssemblerLabel_ptr(
                &raw mut handler,
                this as *mut CodeAssembler,
                &raw mut if_exception,
                &raw mut var_exception,
            );
            let _handler = rt::guard(&raw mut handler);
            match compare_op {
                operation::kStrictEqual => {
                    result = CodeStubAssembler::StrictEqual(
                        this as *mut CodeStubAssembler,
                        lhs,
                        rhs,
                        &raw mut var_type_feedback,
                    );
                }
                operation::kEqual => {
                    result = CodeStubAssembler::Equal(
                        this as *mut CodeStubAssembler,
                        lhs,
                        rhs,
                        context,
                        &raw mut var_type_feedback,
                    );
                }
                operation::kLessThan
                | operation::kGreaterThan
                | operation::kLessThanOrEqual
                | operation::kGreaterThanOrEqual => {
                    result = CodeStubAssembler::RelationalComparison(
                        this as *mut CodeStubAssembler,
                        compare_op,
                        lhs,
                        rhs,
                        context,
                        &raw mut var_type_feedback,
                    );
                }
                _ => {
                    rt::fatal!(V8_Fatal, c"unreachable code");
                }
            }
        }
        InterpreterAssembler::UpdateEmbeddedFeedback_CompareOperationFeedback(
            this as *mut InterpreterAssembler,
            TypedCodeAssemblerVariable_Smi::value(&raw const var_type_feedback),
            kEmbeddedFeedbackOperandIndex,
        );
        InterpreterAssembler::SetAccumulator(this as *mut InterpreterAssembler, TNode_Object::new_Boolean(result));
        InterpreterAssembler::Dispatch(this as *mut InterpreterAssembler);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut if_exception);
        InterpreterAssembler::UpdateEmbeddedFeedback_CompareOperationFeedback(
            this as *mut InterpreterAssembler,
            TypedCodeAssemblerVariable_Smi::value(&raw const var_type_feedback),
            kEmbeddedFeedbackOperandIndex,
        );
        CodeAssembler::CallRuntime_Object_TNode_Object(
            this as *mut CodeAssembler,
            Runtime::kReThrow,
            TNode_Object::new_Context(context),
            TypedCodeAssemblerVariable_Object::value(&raw const var_exception),
        );
        CodeAssembler::Unreachable(this as *mut CodeAssembler);
    }
}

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
        let mut assembler = rt::room!(Self);
        Self::ctor(&raw mut assembler, state, bytecode::kTestEqual, scale);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"TestEqual".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            1903,
        );
        Self::GenerateImpl(&raw mut assembler);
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
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        InterpreterCompareOpAssembler::dtor(this as *mut InterpreterCompareOpAssembler);
    }
}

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
        let mut assembler = rt::room!(Self);
        Self::ctor(&raw mut assembler, state, bytecode::kTestEqualStrict, scale);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"TestEqualStrict".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            1910,
        );
        Self::GenerateImpl(&raw mut assembler);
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
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        InterpreterCompareOpAssembler::dtor(this as *mut InterpreterCompareOpAssembler);
    }
}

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
        let mut assembler = rt::room!(Self);
        Self::ctor(&raw mut assembler, state, bytecode::kTestLessThan, scale);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"TestLessThan".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            1917,
        );
        Self::GenerateImpl(&raw mut assembler);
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
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        InterpreterCompareOpAssembler::dtor(this as *mut InterpreterCompareOpAssembler);
    }
}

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
        let mut assembler = rt::room!(Self);
        Self::ctor(&raw mut assembler, state, bytecode::kTestGreaterThan, scale);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"TestGreaterThan".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            1924,
        );
        Self::GenerateImpl(&raw mut assembler);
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
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        InterpreterCompareOpAssembler::dtor(this as *mut InterpreterCompareOpAssembler);
    }
}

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
        let mut assembler = rt::room!(Self);
        Self::ctor(&raw mut assembler, state, bytecode::kTestLessThanOrEqual, scale);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"TestLessThanOrEqual".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            1932,
        );
        Self::GenerateImpl(&raw mut assembler);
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
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        InterpreterCompareOpAssembler::dtor(this as *mut InterpreterCompareOpAssembler);
    }
}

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
        let mut assembler = rt::room!(Self);
        Self::ctor(&raw mut assembler, state, bytecode::kTestGreaterThanOrEqual, scale);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"TestGreaterThanOrEqual".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            1940,
        );
        Self::GenerateImpl(&raw mut assembler);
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
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        InterpreterCompareOpAssembler::dtor(this as *mut InterpreterCompareOpAssembler);
    }
}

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
        let mut assembler = rt::room!(Self);
        Self::ctor(&raw mut assembler, state, bytecode::kTestReferenceEqual, scale);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"TestReferenceEqual".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            1948,
        );
        Self::GenerateImpl(&raw mut assembler);
    }

    pub unsafe fn GenerateImpl(this: *mut Self) {
        let lhs = InterpreterAssembler::LoadRegisterAtOperandIndex(this as *mut InterpreterAssembler, 0);
        let rhs = InterpreterAssembler::GetAccumulator(this as *mut InterpreterAssembler);
        let result = CodeStubAssembler::SelectBooleanConstant(
            this as *mut CodeStubAssembler,
            CodeStubAssembler::TaggedEqual(
                this as *mut CodeStubAssembler,
                TNode_0ae0::new_Object(lhs),
                TNode_0ae0::new_Object(rhs),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_caf0e.p() }),
            ),
        );
        InterpreterAssembler::SetAccumulator(this as *mut InterpreterAssembler, TNode_Object::new_Boolean(result));
        InterpreterAssembler::Dispatch(this as *mut InterpreterAssembler);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::ctor(this as *mut InterpreterAssembler, state, bytecode, scale);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { InterpreterAssembler::dtor(this as *mut InterpreterAssembler); }
}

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
        let mut assembler = rt::room!(Self);
        Self::ctor(&raw mut assembler, state, bytecode::kTestIn, scale);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"TestIn".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            1960,
        );
        Self::GenerateImpl(&raw mut assembler);
    }

    pub unsafe fn GenerateImpl(this: *mut Self) {
        let name = InterpreterAssembler::LoadRegisterAtOperandIndex(this as *mut InterpreterAssembler, 0);
        let object = InterpreterAssembler::GetAccumulator(this as *mut InterpreterAssembler);
        let slot = InterpreterAssembler::BytecodeOperandFeedbackSlotTaggedIndex(this as *mut InterpreterAssembler, 1);
        let feedback_vector = TNode_HeapObject::new_Union_FeedbackVector_Undefined(
            InterpreterAssembler::LoadFeedbackVector(this as *mut InterpreterAssembler),
        );
        let context = InterpreterAssembler::GetContext(this as *mut InterpreterAssembler);
        let mut var_result = rt::room!(TypedCodeAssemblerVariable_Object);
        TypedCodeAssemblerVariable_Object::ctor(&raw mut var_result, this as *mut CodeAssembler);
        let _var_result = rt::guard(&raw mut var_result);
        TypedCodeAssemblerVariable_Object::op_assign(
            &raw mut var_result,
            CodeAssembler::CallBuiltin_Object_0ef1(
                this as *mut CodeAssembler,
                builtin::KeyedHasIC,
                TNode_Object::new_Context(context),
                object,
                name,
                slot,
                feedback_vector,
            ),
        );
        InterpreterAssembler::SetAccumulator(
            this as *mut InterpreterAssembler,
            TypedCodeAssemblerVariable_Object::value(&raw const var_result),
        );
        InterpreterAssembler::Dispatch(this as *mut InterpreterAssembler);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::ctor(this as *mut InterpreterAssembler, state, bytecode, scale);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { InterpreterAssembler::dtor(this as *mut InterpreterAssembler); }
}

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
        let mut assembler = rt::room!(Self);
        Self::ctor(&raw mut assembler, state, bytecode::kTestInstanceOf, scale);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"TestInstanceOf".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            1978,
        );
        Self::GenerateImpl(&raw mut assembler);
    }

    pub unsafe fn GenerateImpl(this: *mut Self) {
        let object = InterpreterAssembler::LoadRegisterAtOperandIndex(this as *mut InterpreterAssembler, 0);
        let callable = CodeAssembler_CheckedNode_Object_1::to_TNode_JSAny_JSAny(&mut CodeAssembler::Cast_Object(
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
            TNode_Object::new_Boolean(CodeStubAssembler::InstanceOf(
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
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { InterpreterAssembler::dtor(this as *mut InterpreterAssembler); }
}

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
        let mut assembler = rt::room!(Self);
        Self::ctor(&raw mut assembler, state, bytecode::kTestUndetectable, scale);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"TestUndetectable".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            1998,
        );
        Self::GenerateImpl(&raw mut assembler);
    }

    pub unsafe fn GenerateImpl(this: *mut Self) {
        let mut return_false = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(&raw mut return_false, this as *mut CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _return_false = rt::guard(&raw mut return_false);
        let mut end = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(&raw mut end, this as *mut CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _end = rt::guard(&raw mut end);
        let object = InterpreterAssembler::GetAccumulator(this as *mut InterpreterAssembler);
        // If the object is an Smi then return false.
        InterpreterAssembler::SetAccumulator(
            this as *mut InterpreterAssembler,
            TNode_Object::new_ReadOnly_False(CodeStubAssembler::FalseConstant(this as *mut CodeStubAssembler)),
        );
        CodeAssembler::GotoIf(
            this as *mut CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeStubAssembler::TaggedIsSmi(
                this as *mut CodeStubAssembler,
                TNode_MaybeObject::new_Object(object),
            )),
            &raw mut end,
            goto_hint::kNone,
        );
        // If it is a HeapObject, load the map and check for undetectable bit.
        let result = CodeStubAssembler::SelectBooleanConstant(
            this as *mut CodeStubAssembler,
            CodeStubAssembler::IsUndetectableMap(
                this as *mut CodeStubAssembler,
                CodeStubAssembler::LoadMap(
                    this as *mut CodeStubAssembler,
                    CodeAssembler_CheckedNode_Object_1::to_TNode_HeapObject_HeapObject(
                        &mut CodeAssembler::Cast_Object(this as *mut CodeAssembler, object, rt::EMPTY.as_ptr()),
                    ),
                ),
            ),
        );
        InterpreterAssembler::SetAccumulator(this as *mut InterpreterAssembler, TNode_Object::new_Boolean(result));
        CodeAssembler::Goto(this as *mut CodeAssembler, &raw mut end);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut end);
        InterpreterAssembler::Dispatch(this as *mut InterpreterAssembler);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::ctor(this as *mut InterpreterAssembler, state, bytecode, scale);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { InterpreterAssembler::dtor(this as *mut InterpreterAssembler); }
}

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
        let mut assembler = rt::room!(Self);
        Self::ctor(&raw mut assembler, state, bytecode::kTestNull, scale);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"TestNull".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            2019,
        );
        Self::GenerateImpl(&raw mut assembler);
    }

    pub unsafe fn GenerateImpl(this: *mut Self) {
        let object = InterpreterAssembler::GetAccumulator(this as *mut InterpreterAssembler);
        let result = CodeStubAssembler::SelectBooleanConstant(
            this as *mut CodeStubAssembler,
            CodeStubAssembler::TaggedEqual(
                this as *mut CodeStubAssembler,
                TNode_0ae0::new_Object(object),
                TNode_0ae0::new_ReadOnly_Null(CodeStubAssembler::NullConstant(this as *mut CodeStubAssembler)),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_82f15.p() }),
            ),
        );
        InterpreterAssembler::SetAccumulator(this as *mut InterpreterAssembler, TNode_Object::new_Boolean(result));
        InterpreterAssembler::Dispatch(this as *mut InterpreterAssembler);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::ctor(this as *mut InterpreterAssembler, state, bytecode, scale);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { InterpreterAssembler::dtor(this as *mut InterpreterAssembler); }
}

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
        let mut assembler = rt::room!(Self);
        Self::ctor(&raw mut assembler, state, bytecode::kTestUndefined, scale);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"TestUndefined".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            2030,
        );
        Self::GenerateImpl(&raw mut assembler);
    }

    pub unsafe fn GenerateImpl(this: *mut Self) {
        let object = InterpreterAssembler::GetAccumulator(this as *mut InterpreterAssembler);
        let result = CodeStubAssembler::SelectBooleanConstant(
            this as *mut CodeStubAssembler,
            CodeStubAssembler::TaggedEqual(
                this as *mut CodeStubAssembler,
                TNode_0ae0::new_Object(object),
                TNode_0ae0::new_ReadOnly_Undefined(CodeStubAssembler::UndefinedConstant(
                    this as *mut CodeStubAssembler,
                )),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_35ce4.p() }),
            ),
        );
        InterpreterAssembler::SetAccumulator(this as *mut InterpreterAssembler, TNode_Object::new_Boolean(result));
        InterpreterAssembler::Dispatch(this as *mut InterpreterAssembler);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::ctor(this as *mut InterpreterAssembler, state, bytecode, scale);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { InterpreterAssembler::dtor(this as *mut InterpreterAssembler); }
}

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
        let mut assembler = rt::room!(Self);
        Self::ctor(&raw mut assembler, state, bytecode::kTestTypeOf, scale);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"TestTypeOf".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            2042,
        );
        Self::GenerateImpl(&raw mut assembler);
    }

    pub unsafe fn GenerateImpl(this: *mut Self) {
        let object = InterpreterAssembler::GetAccumulator(this as *mut InterpreterAssembler);
        let literal_flag = InterpreterAssembler::BytecodeOperandFlag8(this as *mut InterpreterAssembler, 0);
        let mut if_number = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(&raw mut if_number, this as *mut CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _if_number = rt::guard(&raw mut if_number);
        let mut if_string = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(&raw mut if_string, this as *mut CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _if_string = rt::guard(&raw mut if_string);
        let mut if_symbol = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(&raw mut if_symbol, this as *mut CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _if_symbol = rt::guard(&raw mut if_symbol);
        let mut if_boolean = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(&raw mut if_boolean, this as *mut CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _if_boolean = rt::guard(&raw mut if_boolean);
        let mut if_bigint = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(&raw mut if_bigint, this as *mut CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _if_bigint = rt::guard(&raw mut if_bigint);
        let mut if_undefined = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(&raw mut if_undefined, this as *mut CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _if_undefined = rt::guard(&raw mut if_undefined);
        let mut if_function = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(&raw mut if_function, this as *mut CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _if_function = rt::guard(&raw mut if_function);
        let mut if_object = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(&raw mut if_object, this as *mut CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _if_object = rt::guard(&raw mut if_object);
        let mut if_other = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(&raw mut if_other, this as *mut CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _if_other = rt::guard(&raw mut if_other);
        let mut labels: [*mut CodeAssemblerLabel; 9] = [
            &raw mut if_number,
            &raw mut if_string,
            &raw mut if_symbol,
            &raw mut if_boolean,
            &raw mut if_bigint,
            &raw mut if_undefined,
            &raw mut if_function,
            &raw mut if_object,
            &raw mut if_other,
        ];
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
        let mut if_true = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(&raw mut if_true, this as *mut CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _if_true = rt::guard(&raw mut if_true);
        let mut if_false = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(&raw mut if_false, this as *mut CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _if_false = rt::guard(&raw mut if_false);
        let mut end = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(&raw mut end, this as *mut CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _end = rt::guard(&raw mut end);
        // We just use the final label as the default and properly CSA_DCHECK
        // that the {literal_flag} is valid here; this significantly improves
        // the generated code (compared to having a default label that aborts).
        let num_cases = size_of::<[i8; 9]>() as u32;
        CodeAssembler::Switch(
            this as *mut CodeAssembler,
            literal_flag.to_Node_ptr(),
            labels[8],
            &raw mut cases as *const i32,
            &raw mut labels as *mut *mut CodeAssemblerLabel,
            num_cases.wrapping_sub(1) as usize,
        );
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut if_number);
        CodeAssembler::Comment(
            this as *mut CodeAssembler,
            CodeAssembler_MessageWithSourceLocation::new(
                c"IfNumber".as_ptr(),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_a1d0b.p() }),
            ),
        );
        CodeStubAssembler::GotoIfNumber(this as *mut CodeStubAssembler, object, &raw mut if_true);
        CodeAssembler::Goto(this as *mut CodeAssembler, &raw mut if_false);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut if_string);
        CodeAssembler::Comment(
            this as *mut CodeAssembler,
            CodeAssembler_MessageWithSourceLocation::new(
                c"IfString".as_ptr(),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_9587a.p() }),
            ),
        );
        CodeAssembler::GotoIf(
            this as *mut CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeStubAssembler::TaggedIsSmi(
                this as *mut CodeStubAssembler,
                TNode_MaybeObject::new_Object(object),
            )),
            &raw mut if_false,
            goto_hint::kNone,
        );
        CodeAssembler::Branch_TNode_IntegralT(
            this as *mut CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeStubAssembler::IsString(
                this as *mut CodeStubAssembler,
                CodeAssembler_CheckedNode_Object_1::to_TNode_HeapObject_HeapObject(&mut CodeAssembler::Cast_Object(
                    this as *mut CodeAssembler,
                    object,
                    rt::EMPTY.as_ptr(),
                )),
            )),
            &raw mut if_true,
            &raw mut if_false,
            branch_hint::kNone,
        );
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut if_symbol);
        CodeAssembler::Comment(
            this as *mut CodeAssembler,
            CodeAssembler_MessageWithSourceLocation::new(
                c"IfSymbol".as_ptr(),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_a45f2.p() }),
            ),
        );
        CodeAssembler::GotoIf(
            this as *mut CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeStubAssembler::TaggedIsSmi(
                this as *mut CodeStubAssembler,
                TNode_MaybeObject::new_Object(object),
            )),
            &raw mut if_false,
            goto_hint::kNone,
        );
        CodeAssembler::Branch_TNode_IntegralT(
            this as *mut CodeAssembler,
            TNode_IntegralT::new_BoolT(TorqueGeneratedExportedMacrosAssembler::IsSymbol(
                &raw mut (*this).base.base.base_TorqueGeneratedExportedMacrosAssembler,
                CodeAssembler_CheckedNode_Object_1::to_TNode_HeapObject_HeapObject(&mut CodeAssembler::Cast_Object(
                    this as *mut CodeAssembler,
                    object,
                    rt::EMPTY.as_ptr(),
                )),
            )),
            &raw mut if_true,
            &raw mut if_false,
            branch_hint::kNone,
        );
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut if_boolean);
        CodeAssembler::Comment(
            this as *mut CodeAssembler,
            CodeAssembler_MessageWithSourceLocation::new(
                c"IfBoolean".as_ptr(),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_476a9.p() }),
            ),
        );
        CodeAssembler::GotoIf(
            this as *mut CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeStubAssembler::TaggedEqual(
                this as *mut CodeStubAssembler,
                TNode_0ae0::new_Object(object),
                TNode_0ae0::new_ReadOnly_True(CodeStubAssembler::TrueConstant(this as *mut CodeStubAssembler)),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_17f86.p() }),
            )),
            &raw mut if_true,
            goto_hint::kNone,
        );
        CodeAssembler::Branch_TNode_IntegralT(
            this as *mut CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeStubAssembler::TaggedEqual(
                this as *mut CodeStubAssembler,
                TNode_0ae0::new_Object(object),
                TNode_0ae0::new_ReadOnly_False(CodeStubAssembler::FalseConstant(this as *mut CodeStubAssembler)),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_10368.p() }),
            )),
            &raw mut if_true,
            &raw mut if_false,
            branch_hint::kNone,
        );
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut if_bigint);
        CodeAssembler::Comment(
            this as *mut CodeAssembler,
            CodeAssembler_MessageWithSourceLocation::new(
                c"IfBigInt".as_ptr(),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_013e7.p() }),
            ),
        );
        CodeAssembler::GotoIf(
            this as *mut CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeStubAssembler::TaggedIsSmi(
                this as *mut CodeStubAssembler,
                TNode_MaybeObject::new_Object(object),
            )),
            &raw mut if_false,
            goto_hint::kNone,
        );
        CodeAssembler::Branch_TNode_IntegralT(
            this as *mut CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeStubAssembler::IsBigInt(
                this as *mut CodeStubAssembler,
                CodeAssembler_CheckedNode_Object_1::to_TNode_HeapObject_HeapObject(&mut CodeAssembler::Cast_Object(
                    this as *mut CodeAssembler,
                    object,
                    rt::EMPTY.as_ptr(),
                )),
            )),
            &raw mut if_true,
            &raw mut if_false,
            branch_hint::kNone,
        );
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut if_undefined);
        CodeAssembler::Comment(
            this as *mut CodeAssembler,
            CodeAssembler_MessageWithSourceLocation::new(
                c"IfUndefined".as_ptr(),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_6e17e.p() }),
            ),
        );
        CodeAssembler::GotoIf(
            this as *mut CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeStubAssembler::TaggedIsSmi(
                this as *mut CodeStubAssembler,
                TNode_MaybeObject::new_Object(object),
            )),
            &raw mut if_false,
            goto_hint::kNone,
        );
        // Check it is not null and the map has the undetectable bit set.
        CodeAssembler::GotoIf(
            this as *mut CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeStubAssembler::IsNull(
                this as *mut CodeStubAssembler,
                object,
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_5bc6b.p() }),
            )),
            &raw mut if_false,
            goto_hint::kNone,
        );
        CodeAssembler::Branch_TNode_IntegralT(
            this as *mut CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeStubAssembler::IsUndetectableMap(
                this as *mut CodeStubAssembler,
                CodeStubAssembler::LoadMap(
                    this as *mut CodeStubAssembler,
                    CodeAssembler_CheckedNode_Object_1::to_TNode_HeapObject_HeapObject(
                        &mut CodeAssembler::Cast_Object(this as *mut CodeAssembler, object, rt::EMPTY.as_ptr()),
                    ),
                ),
            )),
            &raw mut if_true,
            &raw mut if_false,
            branch_hint::kNone,
        );
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut if_function);
        CodeAssembler::Comment(
            this as *mut CodeAssembler,
            CodeAssembler_MessageWithSourceLocation::new(
                c"IfFunction".as_ptr(),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_9f928.p() }),
            ),
        );
        CodeAssembler::GotoIf(
            this as *mut CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeStubAssembler::TaggedIsSmi(
                this as *mut CodeStubAssembler,
                TNode_MaybeObject::new_Object(object),
            )),
            &raw mut if_false,
            goto_hint::kNone,
        );
        // Check if callable bit is set and not undetectable.
        let map_bitfield =
            CodeStubAssembler::LoadMapBitField(
                this as *mut CodeStubAssembler,
                CodeStubAssembler::LoadMap(
                    this as *mut CodeStubAssembler,
                    CodeAssembler_CheckedNode_Object_1::to_TNode_HeapObject_HeapObject(
                        &mut CodeAssembler::Cast_Object(this as *mut CodeAssembler, object, rt::EMPTY.as_ptr()),
                    ),
                ),
            );
        let callable_undetectable = CodeAssembler::Word32And_TNode_Int32T(
            this as *mut CodeAssembler,
            map_bitfield,
            CodeAssembler::Int32Constant(
                this as *mut CodeAssembler,
                BitField_bool_1_1_u8::kMask as i32 | BitField_bool_0_1_u8::kMask as i32,
            ),
        );
        CodeAssembler::Branch_TNode_IntegralT(
            this as *mut CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeAssembler::Word32Equal_TNode_Word32T(
                this as *mut CodeAssembler,
                TNode_Word32T::new_Int32T(callable_undetectable),
                TNode_Word32T::new_Int32T(CodeAssembler::Int32Constant(
                    this as *mut CodeAssembler,
                    BitField_bool_0_1_u8::kMask as i32,
                )),
            )),
            &raw mut if_true,
            &raw mut if_false,
            branch_hint::kNone,
        );
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut if_object);
        CodeAssembler::Comment(
            this as *mut CodeAssembler,
            CodeAssembler_MessageWithSourceLocation::new(
                c"IfObject".as_ptr(),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_65913.p() }),
            ),
        );
        CodeAssembler::GotoIf(
            this as *mut CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeStubAssembler::TaggedIsSmi(
                this as *mut CodeStubAssembler,
                TNode_MaybeObject::new_Object(object),
            )),
            &raw mut if_false,
            goto_hint::kNone,
        );
        // If the object is null then return true.
        CodeAssembler::GotoIf(
            this as *mut CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeStubAssembler::IsNull(
                this as *mut CodeStubAssembler,
                object,
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_cd5a9.p() }),
            )),
            &raw mut if_true,
            goto_hint::kNone,
        );
        // Check if the object is a receiver type and is not undefined or callable.
        let map = CodeStubAssembler::LoadMap(
            this as *mut CodeStubAssembler,
            CodeAssembler_CheckedNode_Object_1::to_TNode_HeapObject_HeapObject(&mut CodeAssembler::Cast_Object(
                this as *mut CodeAssembler,
                object,
                rt::EMPTY.as_ptr(),
            )),
        );
        CodeAssembler::GotoIfNot(
            this as *mut CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeStubAssembler::IsJSReceiverMap(this as *mut CodeStubAssembler, map)),
            &raw mut if_false,
            goto_hint::kNone,
        );
        let map_bitfield = CodeStubAssembler::LoadMapBitField(this as *mut CodeStubAssembler, map);
        let callable_undetectable = CodeAssembler::Word32And_TNode_Int32T(
            this as *mut CodeAssembler,
            map_bitfield,
            CodeAssembler::Int32Constant(
                this as *mut CodeAssembler,
                BitField_bool_1_1_u8::kMask as i32 | BitField_bool_0_1_u8::kMask as i32,
            ),
        );
        CodeAssembler::Branch_TNode_IntegralT(
            this as *mut CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeAssembler::Word32Equal_TNode_Word32T(
                this as *mut CodeAssembler,
                TNode_Word32T::new_Int32T(callable_undetectable),
                TNode_Word32T::new_Int32T(CodeAssembler::Int32Constant(this as *mut CodeAssembler, 0)),
            )),
            &raw mut if_true,
            &raw mut if_false,
            branch_hint::kNone,
        );
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut if_other);
        // Typeof doesn't return any other string value.
        CodeAssembler::Goto(this as *mut CodeAssembler, &raw mut if_false);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut if_false);
        InterpreterAssembler::SetAccumulator(
            this as *mut InterpreterAssembler,
            TNode_Object::new_ReadOnly_False(CodeStubAssembler::FalseConstant(this as *mut CodeStubAssembler)),
        );
        CodeAssembler::Goto(this as *mut CodeAssembler, &raw mut end);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut if_true);
        InterpreterAssembler::SetAccumulator(
            this as *mut InterpreterAssembler,
            TNode_Object::new_ReadOnly_True(CodeStubAssembler::TrueConstant(this as *mut CodeStubAssembler)),
        );
        CodeAssembler::Goto(this as *mut CodeAssembler, &raw mut end);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut end);
        InterpreterAssembler::Dispatch(this as *mut InterpreterAssembler);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::ctor(this as *mut InterpreterAssembler, state, bytecode, scale);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { InterpreterAssembler::dtor(this as *mut InterpreterAssembler); }
}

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
        let mut assembler = rt::room!(Self);
        Self::ctor(&raw mut assembler, state, bytecode::kJump, scale);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"Jump".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            2160,
        );
        Self::GenerateImpl(&raw mut assembler);
    }

    pub unsafe fn GenerateImpl(this: *mut Self) {
        let relative_jump = CodeAssembler::Signed(
            this as *mut CodeAssembler,
            TNode_WordT::new_UintPtrT(InterpreterAssembler::BytecodeOperandUImmWord(
                this as *mut InterpreterAssembler,
                0,
            )),
        );
        InterpreterAssembler::Jump(this as *mut InterpreterAssembler, relative_jump);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::ctor(this as *mut InterpreterAssembler, state, bytecode, scale);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { InterpreterAssembler::dtor(this as *mut InterpreterAssembler); }
}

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
        let mut assembler = rt::room!(Self);
        Self::ctor(&raw mut assembler, state, bytecode::kJumpConstant, scale);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"JumpConstant".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            2169,
        );
        Self::GenerateImpl(&raw mut assembler);
    }

    pub unsafe fn GenerateImpl(this: *mut Self) {
        let relative_jump =
            InterpreterAssembler::LoadAndUntagConstantPoolEntryAtOperandIndex(this as *mut InterpreterAssembler, 0);
        InterpreterAssembler::Jump(this as *mut InterpreterAssembler, relative_jump);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::ctor(this as *mut InterpreterAssembler, state, bytecode, scale);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { InterpreterAssembler::dtor(this as *mut InterpreterAssembler); }
}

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
        let mut assembler = rt::room!(Self);
        Self::ctor(&raw mut assembler, state, bytecode::kJumpIfTrue, scale);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"JumpIfTrue".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            2179,
        );
        Self::GenerateImpl(&raw mut assembler);
    }

    pub unsafe fn GenerateImpl(this: *mut Self) {
        let accumulator = InterpreterAssembler::GetAccumulator(this as *mut InterpreterAssembler);
        InterpreterAssembler::JumpIfTaggedEqual(
            this as *mut InterpreterAssembler,
            accumulator,
            TNode_Object::new_ReadOnly_True(CodeStubAssembler::TrueConstant(this as *mut CodeStubAssembler)),
            0,
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::ctor(this as *mut InterpreterAssembler, state, bytecode, scale);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { InterpreterAssembler::dtor(this as *mut InterpreterAssembler); }
}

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
        let mut assembler = rt::room!(Self);
        Self::ctor(&raw mut assembler, state, bytecode::kJumpIfTrueConstant, scale);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"JumpIfTrueConstant".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            2190,
        );
        Self::GenerateImpl(&raw mut assembler);
    }

    pub unsafe fn GenerateImpl(this: *mut Self) {
        let accumulator = InterpreterAssembler::GetAccumulator(this as *mut InterpreterAssembler);
        InterpreterAssembler::JumpIfTaggedEqualConstant(
            this as *mut InterpreterAssembler,
            accumulator,
            TNode_Object::new_ReadOnly_True(CodeStubAssembler::TrueConstant(this as *mut CodeStubAssembler)),
            0,
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::ctor(this as *mut InterpreterAssembler, state, bytecode, scale);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { InterpreterAssembler::dtor(this as *mut InterpreterAssembler); }
}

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
        let mut assembler = rt::room!(Self);
        Self::ctor(&raw mut assembler, state, bytecode::kJumpIfFalse, scale);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"JumpIfFalse".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            2201,
        );
        Self::GenerateImpl(&raw mut assembler);
    }

    pub unsafe fn GenerateImpl(this: *mut Self) {
        let accumulator = InterpreterAssembler::GetAccumulator(this as *mut InterpreterAssembler);
        InterpreterAssembler::JumpIfTaggedEqual(
            this as *mut InterpreterAssembler,
            accumulator,
            TNode_Object::new_ReadOnly_False(CodeStubAssembler::FalseConstant(this as *mut CodeStubAssembler)),
            0,
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::ctor(this as *mut InterpreterAssembler, state, bytecode, scale);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { InterpreterAssembler::dtor(this as *mut InterpreterAssembler); }
}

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
        let mut assembler = rt::room!(Self);
        Self::ctor(&raw mut assembler, state, bytecode::kJumpIfFalseConstant, scale);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"JumpIfFalseConstant".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            2212,
        );
        Self::GenerateImpl(&raw mut assembler);
    }

    pub unsafe fn GenerateImpl(this: *mut Self) {
        let accumulator = InterpreterAssembler::GetAccumulator(this as *mut InterpreterAssembler);
        InterpreterAssembler::JumpIfTaggedEqualConstant(
            this as *mut InterpreterAssembler,
            accumulator,
            TNode_Object::new_ReadOnly_False(CodeStubAssembler::FalseConstant(this as *mut CodeStubAssembler)),
            0,
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::ctor(this as *mut InterpreterAssembler, state, bytecode, scale);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { InterpreterAssembler::dtor(this as *mut InterpreterAssembler); }
}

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
        let mut assembler = rt::room!(Self);
        Self::ctor(&raw mut assembler, state, bytecode::kJumpIfToBooleanTrue, scale);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"JumpIfToBooleanTrue".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            2222,
        );
        Self::GenerateImpl(&raw mut assembler);
    }

    pub unsafe fn GenerateImpl(this: *mut Self) {
        let value = InterpreterAssembler::GetAccumulator(this as *mut InterpreterAssembler);
        let mut if_true = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(&raw mut if_true, this as *mut CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _if_true = rt::guard(&raw mut if_true);
        let mut if_false = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(&raw mut if_false, this as *mut CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _if_false = rt::guard(&raw mut if_false);
        CodeStubAssembler::BranchIfToBooleanIsTrue(
            this as *mut CodeStubAssembler,
            value,
            &raw mut if_true,
            &raw mut if_false,
        );
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut if_true);
        let relative_jump = CodeAssembler::Signed(
            this as *mut CodeAssembler,
            TNode_WordT::new_UintPtrT(InterpreterAssembler::BytecodeOperandUImmWord(
                this as *mut InterpreterAssembler,
                0,
            )),
        );
        InterpreterAssembler::Jump(this as *mut InterpreterAssembler, relative_jump);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut if_false);
        InterpreterAssembler::Dispatch(this as *mut InterpreterAssembler);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::ctor(this as *mut InterpreterAssembler, state, bytecode, scale);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { InterpreterAssembler::dtor(this as *mut InterpreterAssembler); }
}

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
        let mut assembler = rt::room!(Self);
        Self::ctor(&raw mut assembler, state, bytecode::kJumpIfToBooleanTrueConstant, scale);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"JumpIfToBooleanTrueConstant".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            2238,
        );
        Self::GenerateImpl(&raw mut assembler);
    }

    pub unsafe fn GenerateImpl(this: *mut Self) {
        let value = InterpreterAssembler::GetAccumulator(this as *mut InterpreterAssembler);
        let mut if_true = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(&raw mut if_true, this as *mut CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _if_true = rt::guard(&raw mut if_true);
        let mut if_false = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(&raw mut if_false, this as *mut CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _if_false = rt::guard(&raw mut if_false);
        CodeStubAssembler::BranchIfToBooleanIsTrue(
            this as *mut CodeStubAssembler,
            value,
            &raw mut if_true,
            &raw mut if_false,
        );
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut if_true);
        let relative_jump =
            InterpreterAssembler::LoadAndUntagConstantPoolEntryAtOperandIndex(this as *mut InterpreterAssembler, 0);
        InterpreterAssembler::Jump(this as *mut InterpreterAssembler, relative_jump);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut if_false);
        InterpreterAssembler::Dispatch(this as *mut InterpreterAssembler);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::ctor(this as *mut InterpreterAssembler, state, bytecode, scale);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { InterpreterAssembler::dtor(this as *mut InterpreterAssembler); }
}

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
        let mut assembler = rt::room!(Self);
        Self::ctor(&raw mut assembler, state, bytecode::kJumpIfToBooleanFalse, scale);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"JumpIfToBooleanFalse".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            2253,
        );
        Self::GenerateImpl(&raw mut assembler);
    }

    pub unsafe fn GenerateImpl(this: *mut Self) {
        let value = InterpreterAssembler::GetAccumulator(this as *mut InterpreterAssembler);
        let mut if_true = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(&raw mut if_true, this as *mut CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _if_true = rt::guard(&raw mut if_true);
        let mut if_false = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(&raw mut if_false, this as *mut CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _if_false = rt::guard(&raw mut if_false);
        CodeStubAssembler::BranchIfToBooleanIsTrue(
            this as *mut CodeStubAssembler,
            value,
            &raw mut if_true,
            &raw mut if_false,
        );
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut if_true);
        InterpreterAssembler::Dispatch(this as *mut InterpreterAssembler);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut if_false);
        let relative_jump = CodeAssembler::Signed(
            this as *mut CodeAssembler,
            TNode_WordT::new_UintPtrT(InterpreterAssembler::BytecodeOperandUImmWord(
                this as *mut InterpreterAssembler,
                0,
            )),
        );
        InterpreterAssembler::Jump(this as *mut InterpreterAssembler, relative_jump);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::ctor(this as *mut InterpreterAssembler, state, bytecode, scale);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { InterpreterAssembler::dtor(this as *mut InterpreterAssembler); }
}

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
        let mut assembler = rt::room!(Self);
        Self::ctor(&raw mut assembler, state, bytecode::kJumpIfToBooleanFalseConstant, scale);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"JumpIfToBooleanFalseConstant".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            2269,
        );
        Self::GenerateImpl(&raw mut assembler);
    }

    pub unsafe fn GenerateImpl(this: *mut Self) {
        let value = InterpreterAssembler::GetAccumulator(this as *mut InterpreterAssembler);
        let mut if_true = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(&raw mut if_true, this as *mut CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _if_true = rt::guard(&raw mut if_true);
        let mut if_false = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(&raw mut if_false, this as *mut CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _if_false = rt::guard(&raw mut if_false);
        CodeStubAssembler::BranchIfToBooleanIsTrue(
            this as *mut CodeStubAssembler,
            value,
            &raw mut if_true,
            &raw mut if_false,
        );
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut if_true);
        InterpreterAssembler::Dispatch(this as *mut InterpreterAssembler);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut if_false);
        let relative_jump =
            InterpreterAssembler::LoadAndUntagConstantPoolEntryAtOperandIndex(this as *mut InterpreterAssembler, 0);
        InterpreterAssembler::Jump(this as *mut InterpreterAssembler, relative_jump);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::ctor(this as *mut InterpreterAssembler, state, bytecode, scale);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { InterpreterAssembler::dtor(this as *mut InterpreterAssembler); }
}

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
        let mut assembler = rt::room!(Self);
        Self::ctor(&raw mut assembler, state, bytecode::kJumpIfNull, scale);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"JumpIfNull".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            2284,
        );
        Self::GenerateImpl(&raw mut assembler);
    }

    pub unsafe fn GenerateImpl(this: *mut Self) {
        let accumulator = InterpreterAssembler::GetAccumulator(this as *mut InterpreterAssembler);
        InterpreterAssembler::JumpIfTaggedEqual(
            this as *mut InterpreterAssembler,
            accumulator,
            TNode_Object::new_ReadOnly_Null(CodeStubAssembler::NullConstant(this as *mut CodeStubAssembler)),
            0,
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::ctor(this as *mut InterpreterAssembler, state, bytecode, scale);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { InterpreterAssembler::dtor(this as *mut InterpreterAssembler); }
}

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
        let mut assembler = rt::room!(Self);
        Self::ctor(&raw mut assembler, state, bytecode::kJumpIfNullConstant, scale);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"JumpIfNullConstant".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            2293,
        );
        Self::GenerateImpl(&raw mut assembler);
    }

    pub unsafe fn GenerateImpl(this: *mut Self) {
        let accumulator = InterpreterAssembler::GetAccumulator(this as *mut InterpreterAssembler);
        InterpreterAssembler::JumpIfTaggedEqualConstant(
            this as *mut InterpreterAssembler,
            accumulator,
            TNode_Object::new_ReadOnly_Null(CodeStubAssembler::NullConstant(this as *mut CodeStubAssembler)),
            0,
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::ctor(this as *mut InterpreterAssembler, state, bytecode, scale);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { InterpreterAssembler::dtor(this as *mut InterpreterAssembler); }
}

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
        let mut assembler = rt::room!(Self);
        Self::ctor(&raw mut assembler, state, bytecode::kJumpIfNotNull, scale);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"JumpIfNotNull".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            2302,
        );
        Self::GenerateImpl(&raw mut assembler);
    }

    pub unsafe fn GenerateImpl(this: *mut Self) {
        let accumulator = InterpreterAssembler::GetAccumulator(this as *mut InterpreterAssembler);
        InterpreterAssembler::JumpIfTaggedNotEqual(
            this as *mut InterpreterAssembler,
            accumulator,
            TNode_Object::new_ReadOnly_Null(CodeStubAssembler::NullConstant(this as *mut CodeStubAssembler)),
            0,
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::ctor(this as *mut InterpreterAssembler, state, bytecode, scale);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { InterpreterAssembler::dtor(this as *mut InterpreterAssembler); }
}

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
        let mut assembler = rt::room!(Self);
        Self::ctor(&raw mut assembler, state, bytecode::kJumpIfNotNullConstant, scale);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"JumpIfNotNullConstant".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            2311,
        );
        Self::GenerateImpl(&raw mut assembler);
    }

    pub unsafe fn GenerateImpl(this: *mut Self) {
        let accumulator = InterpreterAssembler::GetAccumulator(this as *mut InterpreterAssembler);
        InterpreterAssembler::JumpIfTaggedNotEqualConstant(
            this as *mut InterpreterAssembler,
            accumulator,
            TNode_Object::new_ReadOnly_Null(CodeStubAssembler::NullConstant(this as *mut CodeStubAssembler)),
            0,
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::ctor(this as *mut InterpreterAssembler, state, bytecode, scale);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { InterpreterAssembler::dtor(this as *mut InterpreterAssembler); }
}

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
        let mut assembler = rt::room!(Self);
        Self::ctor(&raw mut assembler, state, bytecode::kJumpIfUndefined, scale);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"JumpIfUndefined".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            2320,
        );
        Self::GenerateImpl(&raw mut assembler);
    }

    pub unsafe fn GenerateImpl(this: *mut Self) {
        let accumulator = InterpreterAssembler::GetAccumulator(this as *mut InterpreterAssembler);
        InterpreterAssembler::JumpIfTaggedEqual(
            this as *mut InterpreterAssembler,
            accumulator,
            TNode_Object::new_ReadOnly_Undefined(CodeStubAssembler::UndefinedConstant(this as *mut CodeStubAssembler)),
            0,
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::ctor(this as *mut InterpreterAssembler, state, bytecode, scale);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { InterpreterAssembler::dtor(this as *mut InterpreterAssembler); }
}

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
        let mut assembler = rt::room!(Self);
        Self::ctor(&raw mut assembler, state, bytecode::kJumpIfUndefinedConstant, scale);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"JumpIfUndefinedConstant".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            2329,
        );
        Self::GenerateImpl(&raw mut assembler);
    }

    pub unsafe fn GenerateImpl(this: *mut Self) {
        let accumulator = InterpreterAssembler::GetAccumulator(this as *mut InterpreterAssembler);
        InterpreterAssembler::JumpIfTaggedEqualConstant(
            this as *mut InterpreterAssembler,
            accumulator,
            TNode_Object::new_ReadOnly_Undefined(CodeStubAssembler::UndefinedConstant(this as *mut CodeStubAssembler)),
            0,
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::ctor(this as *mut InterpreterAssembler, state, bytecode, scale);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { InterpreterAssembler::dtor(this as *mut InterpreterAssembler); }
}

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
        let mut assembler = rt::room!(Self);
        Self::ctor(&raw mut assembler, state, bytecode::kJumpIfNotUndefined, scale);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"JumpIfNotUndefined".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            2338,
        );
        Self::GenerateImpl(&raw mut assembler);
    }

    pub unsafe fn GenerateImpl(this: *mut Self) {
        let accumulator = InterpreterAssembler::GetAccumulator(this as *mut InterpreterAssembler);
        InterpreterAssembler::JumpIfTaggedNotEqual(
            this as *mut InterpreterAssembler,
            accumulator,
            TNode_Object::new_ReadOnly_Undefined(CodeStubAssembler::UndefinedConstant(this as *mut CodeStubAssembler)),
            0,
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::ctor(this as *mut InterpreterAssembler, state, bytecode, scale);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { InterpreterAssembler::dtor(this as *mut InterpreterAssembler); }
}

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
        let mut assembler = rt::room!(Self);
        Self::ctor(&raw mut assembler, state, bytecode::kJumpIfNotUndefinedConstant, scale);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"JumpIfNotUndefinedConstant".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            2348,
        );
        Self::GenerateImpl(&raw mut assembler);
    }

    pub unsafe fn GenerateImpl(this: *mut Self) {
        let accumulator = InterpreterAssembler::GetAccumulator(this as *mut InterpreterAssembler);
        InterpreterAssembler::JumpIfTaggedNotEqualConstant(
            this as *mut InterpreterAssembler,
            accumulator,
            TNode_Object::new_ReadOnly_Undefined(CodeStubAssembler::UndefinedConstant(this as *mut CodeStubAssembler)),
            0,
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::ctor(this as *mut InterpreterAssembler, state, bytecode, scale);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { InterpreterAssembler::dtor(this as *mut InterpreterAssembler); }
}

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
        let mut assembler = rt::room!(Self);
        Self::ctor(&raw mut assembler, state, bytecode::kJumpIfUndefinedOrNull, scale);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"JumpIfUndefinedOrNull".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            2357,
        );
        Self::GenerateImpl(&raw mut assembler);
    }

    pub unsafe fn GenerateImpl(this: *mut Self) {
        let accumulator = InterpreterAssembler::GetAccumulator(this as *mut InterpreterAssembler);
        let mut do_jump = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(&raw mut do_jump, this as *mut CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _do_jump = rt::guard(&raw mut do_jump);
        CodeAssembler::GotoIf(
            this as *mut CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeStubAssembler::IsUndefined(
                this as *mut CodeStubAssembler,
                accumulator,
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_b88fb.p() }),
            )),
            &raw mut do_jump,
            goto_hint::kNone,
        );
        CodeAssembler::GotoIf(
            this as *mut CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeStubAssembler::IsNull(
                this as *mut CodeStubAssembler,
                accumulator,
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_2cebf.p() }),
            )),
            &raw mut do_jump,
            goto_hint::kNone,
        );
        InterpreterAssembler::Dispatch(this as *mut InterpreterAssembler);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut do_jump);
        let relative_jump = CodeAssembler::Signed(
            this as *mut CodeAssembler,
            TNode_WordT::new_UintPtrT(InterpreterAssembler::BytecodeOperandUImmWord(
                this as *mut InterpreterAssembler,
                0,
            )),
        );
        InterpreterAssembler::Jump(this as *mut InterpreterAssembler, relative_jump);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::ctor(this as *mut InterpreterAssembler, state, bytecode, scale);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { InterpreterAssembler::dtor(this as *mut InterpreterAssembler); }
}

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
        let mut assembler = rt::room!(Self);
        Self::ctor(&raw mut assembler, state, bytecode::kJumpIfUndefinedOrNullConstant, scale);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"JumpIfUndefinedOrNullConstant".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            2375,
        );
        Self::GenerateImpl(&raw mut assembler);
    }

    pub unsafe fn GenerateImpl(this: *mut Self) {
        let accumulator = InterpreterAssembler::GetAccumulator(this as *mut InterpreterAssembler);
        let mut do_jump = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(&raw mut do_jump, this as *mut CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _do_jump = rt::guard(&raw mut do_jump);
        CodeAssembler::GotoIf(
            this as *mut CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeStubAssembler::IsUndefined(
                this as *mut CodeStubAssembler,
                accumulator,
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_754c1.p() }),
            )),
            &raw mut do_jump,
            goto_hint::kNone,
        );
        CodeAssembler::GotoIf(
            this as *mut CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeStubAssembler::IsNull(
                this as *mut CodeStubAssembler,
                accumulator,
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_d69ca.p() }),
            )),
            &raw mut do_jump,
            goto_hint::kNone,
        );
        InterpreterAssembler::Dispatch(this as *mut InterpreterAssembler);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut do_jump);
        let relative_jump =
            InterpreterAssembler::LoadAndUntagConstantPoolEntryAtOperandIndex(this as *mut InterpreterAssembler, 0);
        InterpreterAssembler::Jump(this as *mut InterpreterAssembler, relative_jump);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::ctor(this as *mut InterpreterAssembler, state, bytecode, scale);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { InterpreterAssembler::dtor(this as *mut InterpreterAssembler); }
}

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
        let mut assembler = rt::room!(Self);
        Self::ctor(&raw mut assembler, state, bytecode::kJumpIfJSReceiver, scale);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"JumpIfJSReceiver".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            2392,
        );
        Self::GenerateImpl(&raw mut assembler);
    }

    pub unsafe fn GenerateImpl(this: *mut Self) {
        let accumulator = InterpreterAssembler::GetAccumulator(this as *mut InterpreterAssembler);
        let mut if_object = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(&raw mut if_object, this as *mut CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _if_object = rt::guard(&raw mut if_object);
        let mut if_notobject = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(&raw mut if_notobject, this as *mut CodeAssembler, CodeAssemblerLabel::kDeferred);
        let _if_notobject = rt::guard(&raw mut if_notobject);
        let mut if_notsmi = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(&raw mut if_notsmi, this as *mut CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _if_notsmi = rt::guard(&raw mut if_notsmi);
        CodeAssembler::Branch_TNode_IntegralT(
            this as *mut CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeStubAssembler::TaggedIsSmi(
                this as *mut CodeStubAssembler,
                TNode_MaybeObject::new_Object(accumulator),
            )),
            &raw mut if_notobject,
            &raw mut if_notsmi,
            branch_hint::kNone,
        );
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut if_notsmi);
        CodeAssembler::Branch_TNode_IntegralT(
            this as *mut CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeStubAssembler::IsJSReceiver(
                this as *mut CodeStubAssembler,
                CodeAssembler_CheckedNode_Object_1::to_TNode_HeapObject_HeapObject(&mut CodeAssembler::Cast_Object(
                    this as *mut CodeAssembler,
                    accumulator,
                    rt::EMPTY.as_ptr(),
                )),
            )),
            &raw mut if_object,
            &raw mut if_notobject,
            branch_hint::kNone,
        );
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut if_object);
        let relative_jump = CodeAssembler::Signed(
            this as *mut CodeAssembler,
            TNode_WordT::new_UintPtrT(InterpreterAssembler::BytecodeOperandUImmWord(
                this as *mut InterpreterAssembler,
                0,
            )),
        );
        InterpreterAssembler::Jump(this as *mut InterpreterAssembler, relative_jump);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut if_notobject);
        InterpreterAssembler::Dispatch(this as *mut InterpreterAssembler);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::ctor(this as *mut InterpreterAssembler, state, bytecode, scale);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { InterpreterAssembler::dtor(this as *mut InterpreterAssembler); }
}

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
        let mut assembler = rt::room!(Self);
        Self::ctor(&raw mut assembler, state, bytecode::kJumpIfJSReceiverConstant, scale);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"JumpIfJSReceiverConstant".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            2412,
        );
        Self::GenerateImpl(&raw mut assembler);
    }

    pub unsafe fn GenerateImpl(this: *mut Self) {
        let accumulator = InterpreterAssembler::GetAccumulator(this as *mut InterpreterAssembler);
        let mut if_object = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(&raw mut if_object, this as *mut CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _if_object = rt::guard(&raw mut if_object);
        let mut if_notobject = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(&raw mut if_notobject, this as *mut CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _if_notobject = rt::guard(&raw mut if_notobject);
        let mut if_notsmi = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(&raw mut if_notsmi, this as *mut CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _if_notsmi = rt::guard(&raw mut if_notsmi);
        CodeAssembler::Branch_TNode_IntegralT(
            this as *mut CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeStubAssembler::TaggedIsSmi(
                this as *mut CodeStubAssembler,
                TNode_MaybeObject::new_Object(accumulator),
            )),
            &raw mut if_notobject,
            &raw mut if_notsmi,
            branch_hint::kNone,
        );
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut if_notsmi);
        CodeAssembler::Branch_TNode_IntegralT(
            this as *mut CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeStubAssembler::IsJSReceiver(
                this as *mut CodeStubAssembler,
                CodeAssembler_CheckedNode_Object_1::to_TNode_HeapObject_HeapObject(&mut CodeAssembler::Cast_Object(
                    this as *mut CodeAssembler,
                    accumulator,
                    rt::EMPTY.as_ptr(),
                )),
            )),
            &raw mut if_object,
            &raw mut if_notobject,
            branch_hint::kNone,
        );
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut if_object);
        let relative_jump =
            InterpreterAssembler::LoadAndUntagConstantPoolEntryAtOperandIndex(this as *mut InterpreterAssembler, 0);
        InterpreterAssembler::Jump(this as *mut InterpreterAssembler, relative_jump);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut if_notobject);
        InterpreterAssembler::Dispatch(this as *mut InterpreterAssembler);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::ctor(this as *mut InterpreterAssembler, state, bytecode, scale);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { InterpreterAssembler::dtor(this as *mut InterpreterAssembler); }
}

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
        let mut assembler = rt::room!(Self);
        Self::ctor(&raw mut assembler, state, bytecode::kJumpIfForInDone, scale);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"JumpIfForInDone".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            2433,
        );
        Self::GenerateImpl(&raw mut assembler);
    }

    pub unsafe fn GenerateImpl(this: *mut Self) {
        let index = InterpreterAssembler::LoadRegisterAtOperandIndex(this as *mut InterpreterAssembler, 1);
        let cache_length = InterpreterAssembler::LoadRegisterAtOperandIndex(this as *mut InterpreterAssembler, 2);
        // Check if {index} is at {cache_length} already.
        let mut if_done = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(&raw mut if_done, this as *mut CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _if_done = rt::guard(&raw mut if_done);
        let mut if_not_done = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(&raw mut if_not_done, this as *mut CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _if_not_done = rt::guard(&raw mut if_not_done);
        let mut end = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(&raw mut end, this as *mut CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _end = rt::guard(&raw mut end);
        CodeAssembler::Branch_TNode_IntegralT(
            this as *mut CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeStubAssembler::TaggedEqual(
                this as *mut CodeStubAssembler,
                TNode_0ae0::new_Object(index),
                TNode_0ae0::new_Object(cache_length),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_44097.p() }),
            )),
            &raw mut if_done,
            &raw mut if_not_done,
            branch_hint::kNone,
        );
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut if_done);
        let relative_jump = CodeAssembler::Signed(
            this as *mut CodeAssembler,
            TNode_WordT::new_UintPtrT(InterpreterAssembler::BytecodeOperandUImmWord(
                this as *mut InterpreterAssembler,
                0,
            )),
        );
        InterpreterAssembler::Jump(this as *mut InterpreterAssembler, relative_jump);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut if_not_done);
        InterpreterAssembler::Dispatch(this as *mut InterpreterAssembler);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::ctor(this as *mut InterpreterAssembler, state, bytecode, scale);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { InterpreterAssembler::dtor(this as *mut InterpreterAssembler); }
}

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
        let mut assembler = rt::room!(Self);
        Self::ctor(&raw mut assembler, state, bytecode::kJumpIfForInDoneConstant, scale);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"JumpIfForInDoneConstant".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            2453,
        );
        Self::GenerateImpl(&raw mut assembler);
    }

    pub unsafe fn GenerateImpl(this: *mut Self) {
        let index = InterpreterAssembler::LoadRegisterAtOperandIndex(this as *mut InterpreterAssembler, 1);
        let cache_length = InterpreterAssembler::LoadRegisterAtOperandIndex(this as *mut InterpreterAssembler, 2);
        // Check if {index} is at {cache_length} already.
        let mut if_done = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(&raw mut if_done, this as *mut CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _if_done = rt::guard(&raw mut if_done);
        let mut if_not_done = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(&raw mut if_not_done, this as *mut CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _if_not_done = rt::guard(&raw mut if_not_done);
        let mut end = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(&raw mut end, this as *mut CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _end = rt::guard(&raw mut end);
        CodeAssembler::Branch_TNode_IntegralT(
            this as *mut CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeStubAssembler::TaggedEqual(
                this as *mut CodeStubAssembler,
                TNode_0ae0::new_Object(index),
                TNode_0ae0::new_Object(cache_length),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_d35cd.p() }),
            )),
            &raw mut if_done,
            &raw mut if_not_done,
            branch_hint::kNone,
        );
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut if_done);
        let relative_jump =
            InterpreterAssembler::LoadAndUntagConstantPoolEntryAtOperandIndex(this as *mut InterpreterAssembler, 0);
        InterpreterAssembler::Jump(this as *mut InterpreterAssembler, relative_jump);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut if_not_done);
        InterpreterAssembler::Dispatch(this as *mut InterpreterAssembler);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::ctor(this as *mut InterpreterAssembler, state, bytecode, scale);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { InterpreterAssembler::dtor(this as *mut InterpreterAssembler); }
}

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
        let mut assembler = rt::room!(Self);
        Self::ctor(&raw mut assembler, state, bytecode::kJumpLoop, scale);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"JumpLoop".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            2473,
        );
        Self::GenerateImpl(&raw mut assembler);
    }

    pub unsafe fn GenerateImpl(this: *mut Self) {
        let relative_jump = CodeAssembler::ChangeInt32ToIntPtr(
            this as *mut CodeAssembler,
            TNode_Word32T::new_Int32T(CodeAssembler::Signed_TNode_Word32T(
                this as *mut CodeAssembler,
                TNode_Word32T::new_Uint32T(InterpreterAssembler::BytecodeOperandUImm(
                    this as *mut InterpreterAssembler,
                    0,
                )),
            )),
        );
        InterpreterAssembler::ClobberAccumulator(
            this as *mut InterpreterAssembler,
            TNode_Object::new_ReadOnly_Undefined(CodeStubAssembler::UndefinedConstant(this as *mut CodeStubAssembler)),
        );
        let mut maybe_feedback_vector = rt::room!(TypedCodeAssemblerVariable_HeapObject);
        TypedCodeAssemblerVariable_HeapObject::ctor(&raw mut maybe_feedback_vector, this as *mut CodeAssembler);
        let _maybe_feedback_vector = rt::guard(&raw mut maybe_feedback_vector);
        let mut ok = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(&raw mut ok, this as *mut CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _ok = rt::guard(&raw mut ok);
        let mut fbv_loaded = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(&raw mut fbv_loaded, this as *mut CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _fbv_loaded = rt::guard(&raw mut fbv_loaded);
        // Load FeedbackVector from Cache.
        TypedCodeAssemblerVariable_HeapObject::op_assign(
            &raw mut maybe_feedback_vector,
            TNode_HeapObject::new_Union_FeedbackVector_Undefined(InterpreterAssembler::LoadFeedbackVector(
                this as *mut InterpreterAssembler,
            )),
        );
        // If cache is empty, try to load from function closure.
        CodeAssembler::GotoIfNot(
            this as *mut CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeStubAssembler::IsUndefined(
                this as *mut CodeStubAssembler,
                TNode_Object::new_HeapObject(TypedCodeAssemblerVariable_HeapObject::value(
                    &raw const maybe_feedback_vector,
                )),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_5dfc3.p() }),
            )),
            &raw mut fbv_loaded,
            goto_hint::kNone,
        );
        TypedCodeAssemblerVariable_HeapObject::op_assign(
            &raw mut maybe_feedback_vector,
            TNode_HeapObject::new_FeedbackVector(CodeStubAssembler::LoadFeedbackVector_CodeAssemblerLabel_ptr(
                this as *mut CodeStubAssembler,
                InterpreterAssembler::LoadFunctionClosure(this as *mut InterpreterAssembler),
                &raw mut ok,
            )),
        );
        // Update feedback vector stack cache.
        InterpreterAssembler::StoreRegister(
            this as *mut InterpreterAssembler,
            TNode_Object::new_HeapObject(TypedCodeAssemblerVariable_HeapObject::value(
                &raw const maybe_feedback_vector,
            )),
            Register::feedback_vector(),
        );
        CodeAssembler::Goto(this as *mut CodeAssembler, &raw mut fbv_loaded);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut fbv_loaded);
        let feedback_vector = CodeAssembler_CheckedNode_HeapObject_1::to_TNode_FeedbackVector_FeedbackVector(
            &mut CodeAssembler::Cast_HeapObject(
                this as *mut CodeAssembler,
                TypedCodeAssemblerVariable_HeapObject::value(&raw const maybe_feedback_vector),
                rt::EMPTY.as_ptr(),
            ),
        );
        let osr_state = InterpreterAssembler::LoadOsrState(this as *mut InterpreterAssembler, feedback_vector);
        let loop_depth = InterpreterAssembler::BytecodeOperandImm(this as *mut InterpreterAssembler, 1);
        let mut maybe_osr_because_osr_state = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut maybe_osr_because_osr_state,
            this as *mut CodeAssembler,
            CodeAssemblerLabel::kDeferred,
        );
        let _maybe_osr_because_osr_state = rt::guard(&raw mut maybe_osr_because_osr_state);
        // The quick initial OSR check. If it passes, we proceed on to more expensive
        // OSR logic.
        CodeAssembler::GotoIfNot(
            this as *mut CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeAssembler::Uint32GreaterThanOrEqual(
                this as *mut CodeAssembler,
                TNode_Word32T::new_Int32T(loop_depth),
                TNode_Word32T::new_Int8T(osr_state),
            )),
            &raw mut maybe_osr_because_osr_state,
            goto_hint::kNone,
        );
        // Perhaps we've got cached baseline code?
        let mut maybe_osr_because_baseline = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut maybe_osr_because_baseline,
            this as *mut CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _maybe_osr_because_baseline = rt::guard(&raw mut maybe_osr_because_baseline);
        let sfi = CodeStubAssembler::LoadObjectField_SharedFunctionInfo(
            this as *mut CodeStubAssembler,
            TNode_HeapObject::new_JSFunction(InterpreterAssembler::LoadFunctionClosure(
                this as *mut InterpreterAssembler,
            )),
            offset_of!(JSFunction, shared_function_info_) as i32,
        );
        CodeStubAssembler::GotoIfSharedFunctionInfoHasBaselineCode(
            this as *mut CodeStubAssembler,
            sfi,
            &raw mut maybe_osr_because_baseline,
        );
        CodeAssembler::Goto(this as *mut CodeAssembler, &raw mut ok);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut ok);
        // The backward jump can trigger a budget interrupt, which can handle stack
        // interrupts, so we don't need to explicitly handle them here.
        InterpreterAssembler::JumpBackward(this as *mut InterpreterAssembler, relative_jump);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut maybe_osr_because_baseline);
        let context = InterpreterAssembler::GetContext(this as *mut InterpreterAssembler);
        let slot_index = CodeAssembler::Signed(
            this as *mut CodeAssembler,
            TNode_WordT::new_UintPtrT(InterpreterAssembler::BytecodeOperandFeedbackSlot(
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
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut maybe_osr_because_osr_state);
        let context = InterpreterAssembler::GetContext(this as *mut InterpreterAssembler);
        let slot_index = CodeAssembler::Signed(
            this as *mut CodeAssembler,
            TNode_WordT::new_UintPtrT(InterpreterAssembler::BytecodeOperandFeedbackSlot(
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
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { InterpreterAssembler::dtor(this as *mut InterpreterAssembler); }
}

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
        let mut assembler = rt::room!(Self);
        Self::ctor(&raw mut assembler, state, bytecode::kSwitchOnSmiNoFeedback, scale);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"SwitchOnSmiNoFeedback".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            2553,
        );
        Self::GenerateImpl(&raw mut assembler);
    }

    pub unsafe fn GenerateImpl(this: *mut Self) {
        // The accumulator must be a Smi.
        let acc = InterpreterAssembler::GetAccumulator(this as *mut InterpreterAssembler);
        let table_start = InterpreterAssembler::BytecodeOperandConstantPoolIndex(this as *mut InterpreterAssembler, 0);
        let table_length = InterpreterAssembler::BytecodeOperandUImmWord(this as *mut InterpreterAssembler, 1);
        let case_value_base = InterpreterAssembler::BytecodeOperandImmIntPtr(this as *mut InterpreterAssembler, 2);
        let mut fall_through = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(&raw mut fall_through, this as *mut CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _fall_through = rt::guard(&raw mut fall_through);
        let case_value = CodeAssembler::IntPtrSub_TNode_IntPtrT(
            this as *mut CodeAssembler,
            CodeStubAssembler::SmiUntag(
                this as *mut CodeStubAssembler,
                CodeAssembler_CheckedNode_Object_1::to_TNode_Smi_Smi(&mut CodeAssembler::Cast_Object(
                    this as *mut CodeAssembler,
                    acc,
                    rt::EMPTY.as_ptr(),
                )),
            ),
            case_value_base,
        );
        CodeAssembler::GotoIf(
            this as *mut CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeAssembler::IntPtrLessThan(
                this as *mut CodeAssembler,
                TNode_WordT::new_IntPtrT(case_value),
                TNode_WordT::new_IntPtrT(CodeAssembler::IntPtrConstant(this as *mut CodeAssembler, 0)),
            )),
            &raw mut fall_through,
            goto_hint::kNone,
        );
        CodeAssembler::GotoIf(
            this as *mut CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeAssembler::IntPtrGreaterThanOrEqual(
                this as *mut CodeAssembler,
                TNode_WordT::new_IntPtrT(case_value),
                TNode_WordT::new_UintPtrT(table_length),
            )),
            &raw mut fall_through,
            goto_hint::kNone,
        );
        let entry = CodeAssembler::IntPtrAdd(
            this as *mut CodeAssembler,
            TNode_WordT::new_UintPtrT(table_start),
            TNode_WordT::new_IntPtrT(case_value),
        );
        let constant_entry = InterpreterAssembler::LoadConstantPoolEntry(this as *mut InterpreterAssembler, entry);
        CodeStubAssembler::FastCheck(
            this as *mut CodeStubAssembler,
            CodeStubAssembler::TaggedIsSmi(
                this as *mut CodeStubAssembler,
                TNode_MaybeObject::new_Object(constant_entry),
            ),
        );
        let relative_jump = CodeStubAssembler::SmiUntag(
            this as *mut CodeStubAssembler,
            CodeAssembler_CheckedNode_Object_1::to_TNode_Smi_Smi(&mut CodeAssembler::Cast_Object(
                this as *mut CodeAssembler,
                constant_entry,
                rt::EMPTY.as_ptr(),
            )),
        );
        InterpreterAssembler::Jump(this as *mut InterpreterAssembler, relative_jump);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut fall_through);
        InterpreterAssembler::Dispatch(this as *mut InterpreterAssembler);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::ctor(this as *mut InterpreterAssembler, state, bytecode, scale);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { InterpreterAssembler::dtor(this as *mut InterpreterAssembler); }
}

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
    }

    pub unsafe fn Generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        let mut assembler = rt::room!(Self);
        Self::ctor(&raw mut assembler, state, bytecode::kCreateRegExpLiteral, scale);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"CreateRegExpLiteral".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            2589,
        );
        Self::GenerateImpl(&raw mut assembler);
    }

    pub unsafe fn GenerateImpl(this: *mut Self) {
        let pattern = CodeAssembler_CheckedNode_Object_1::to_TNode_String__String_(&mut CodeAssembler::Cast_Object(
            this as *mut CodeAssembler,
            InterpreterAssembler::LoadConstantPoolEntryAtOperandIndex(this as *mut InterpreterAssembler, 0),
            rt::EMPTY.as_ptr(),
        ));
        let feedback_vector = TNode_HeapObject::new_Union_FeedbackVector_Undefined(
            InterpreterAssembler::LoadFeedbackVector(this as *mut InterpreterAssembler),
        );
        let slot = InterpreterAssembler::BytecodeOperandFeedbackSlotTaggedIndex(this as *mut InterpreterAssembler, 1);
        let flags = CodeStubAssembler::SmiFromInt32(
            this as *mut CodeStubAssembler,
            CodeAssembler::UncheckedCast_Int32T_Uint32T(
                this as *mut CodeAssembler,
                InterpreterAssembler::BytecodeOperandFlag16(this as *mut InterpreterAssembler, 2),
            ),
        );
        let context = InterpreterAssembler::GetContext(this as *mut InterpreterAssembler);
        let mut result = rt::room!(TypedCodeAssemblerVariable_JSRegExp);
        TypedCodeAssemblerVariable_JSRegExp::ctor(&raw mut result, this as *mut CodeAssembler);
        let _result = rt::guard(&raw mut result);
        let mut constructor_assembler = rt::room!(ConstructorBuiltinsAssembler);
        ConstructorBuiltinsAssembler::ctor(
            &raw mut constructor_assembler,
            CodeAssembler::state(this as *mut CodeAssembler),
        );
        let _constructor_assembler = rt::guard(&raw mut constructor_assembler);
        TypedCodeAssemblerVariable_JSRegExp::op_assign(
            &raw mut result,
            ConstructorBuiltinsAssembler::CreateRegExpLiteral(
                &raw mut constructor_assembler,
                feedback_vector,
                slot,
                TNode_Object::new_String_(pattern),
                flags,
                context,
            ),
        );
        InterpreterAssembler::SetAccumulator(
            this as *mut InterpreterAssembler,
            TNode_Object::new_JSRegExp(TypedCodeAssemblerVariable_JSRegExp::value(&raw const result)),
        );
        InterpreterAssembler::Dispatch(this as *mut InterpreterAssembler);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { InterpreterAssembler::dtor(this as *mut InterpreterAssembler); }
}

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
    }

    pub unsafe fn Generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        let mut assembler = rt::room!(Self);
        Self::ctor(&raw mut assembler, state, bytecode::kCreateArrayLiteral, scale);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"CreateArrayLiteral".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            2610,
        );
        Self::GenerateImpl(&raw mut assembler);
    }

    pub unsafe fn GenerateImpl(this: *mut Self) {
        let feedback_vector = TNode_HeapObject::new_Union_FeedbackVector_Undefined(
            InterpreterAssembler::LoadFeedbackVector(this as *mut InterpreterAssembler),
        );
        let slot = InterpreterAssembler::BytecodeOperandFeedbackSlotTaggedIndex(this as *mut InterpreterAssembler, 1);
        let context = InterpreterAssembler::GetContext(this as *mut InterpreterAssembler);
        let bytecode_flags = InterpreterAssembler::BytecodeOperandFlag8(this as *mut InterpreterAssembler, 2);
        let mut fast_shallow_clone = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut fast_shallow_clone,
            this as *mut CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _fast_shallow_clone = rt::guard(&raw mut fast_shallow_clone);
        let mut slow_clone = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(&raw mut slow_clone, this as *mut CodeAssembler, CodeAssemblerLabel::kDeferred);
        let _slow_clone = rt::guard(&raw mut slow_clone);
        let mut call_runtime = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(&raw mut call_runtime, this as *mut CodeAssembler, CodeAssemblerLabel::kDeferred);
        let _call_runtime = rt::guard(&raw mut call_runtime);
        let flags_raw = CodeStubAssembler::DecodeWordFromWord32_BitField_i32_0_5_u8(
            this as *mut CodeStubAssembler,
            TNode_Word32T::new_Uint32T(bytecode_flags),
        );
        let flags = CodeStubAssembler::SmiTag(
            this as *mut CodeStubAssembler,
            CodeAssembler::Signed(this as *mut CodeAssembler, TNode_WordT::new_UintPtrT(flags_raw)),
        );
        let array_boilerplate_description =
            InterpreterAssembler::LoadConstantPoolEntryAtOperandIndex(this as *mut InterpreterAssembler, 0);
        //  No feedback, so handle it as a slow case.
        CodeAssembler::GotoIf(
            this as *mut CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeStubAssembler::IsUndefined(
                this as *mut CodeStubAssembler,
                TNode_Object::new_HeapObject(feedback_vector),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_7282b.p() }),
            )),
            &raw mut call_runtime,
            goto_hint::kNone,
        );
        CodeAssembler::Branch_TNode_IntegralT(
            this as *mut CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeStubAssembler::IsSetWord32_BitField_bool_5_1_u8(
                this as *mut CodeStubAssembler,
                TNode_Word32T::new_Uint32T(bytecode_flags),
            )),
            &raw mut fast_shallow_clone,
            &raw mut slow_clone,
            branch_hint::kNone,
        );
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut fast_shallow_clone);
        {
            let mut constructor_assembler = rt::room!(ConstructorBuiltinsAssembler);
            ConstructorBuiltinsAssembler::ctor(
                &raw mut constructor_assembler,
                CodeAssembler::state(this as *mut CodeAssembler),
            );
            let _constructor_assembler = rt::guard(&raw mut constructor_assembler);
            let result = ConstructorBuiltinsAssembler::CreateShallowArrayLiteral(
                &raw mut constructor_assembler,
                CodeAssembler_CheckedNode_HeapObject_1::to_TNode_FeedbackVector_FeedbackVector(
                    &mut CodeAssembler::Cast_HeapObject(
                        this as *mut CodeAssembler,
                        feedback_vector,
                        rt::EMPTY.as_ptr(),
                    ),
                ),
                slot,
                context,
                TRACK_ALLOCATION_SITE,
                &raw mut call_runtime,
            );
            InterpreterAssembler::SetAccumulator(this as *mut InterpreterAssembler, TNode_Object::new_JSArray(result));
            InterpreterAssembler::Dispatch(this as *mut InterpreterAssembler);
        }
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut slow_clone);
        let result = CodeAssembler_CheckedNode_Object_1::to_TNode_JSArray_JSArray(&mut CodeAssembler::Cast_Object(
            this as *mut CodeAssembler,
            CodeAssembler::CallBuiltin_Object_300d(
                this as *mut CodeAssembler,
                builtin::CreateArrayFromSlowBoilerplate,
                TNode_Object::new_Context(context),
                feedback_vector,
                slot,
                array_boilerplate_description,
                flags,
            ),
            rt::EMPTY.as_ptr(),
        ));
        InterpreterAssembler::SetAccumulator(this as *mut InterpreterAssembler, TNode_Object::new_JSArray(result));
        InterpreterAssembler::Dispatch(this as *mut InterpreterAssembler);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut call_runtime);
        let result = CodeAssembler::CallRuntime_Object_efb6(
            this as *mut CodeAssembler,
            Runtime::kCreateArrayLiteral,
            TNode_Object::new_Context(context),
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
    }

    pub unsafe fn Generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        let mut assembler = rt::room!(Self);
        Self::ctor(&raw mut assembler, state, bytecode::kCreateEmptyArrayLiteral, scale);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"CreateEmptyArrayLiteral".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            2665,
        );
        Self::GenerateImpl(&raw mut assembler);
    }

    pub unsafe fn GenerateImpl(this: *mut Self) {
        let maybe_feedback_vector = InterpreterAssembler::LoadFeedbackVector(this as *mut InterpreterAssembler);
        let slot = InterpreterAssembler::BytecodeOperandFeedbackSlotTaggedIndex(this as *mut InterpreterAssembler, 0);
        let context = InterpreterAssembler::GetContext(this as *mut InterpreterAssembler);
        let mut no_feedback = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(&raw mut no_feedback, this as *mut CodeAssembler, CodeAssemblerLabel::kDeferred);
        let _no_feedback = rt::guard(&raw mut no_feedback);
        let mut end = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(&raw mut end, this as *mut CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _end = rt::guard(&raw mut end);
        let mut result = rt::room!(TypedCodeAssemblerVariable_JSArray);
        TypedCodeAssemblerVariable_JSArray::ctor(&raw mut result, this as *mut CodeAssembler);
        let _result = rt::guard(&raw mut result);
        CodeAssembler::GotoIf(
            this as *mut CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeStubAssembler::IsUndefined(
                this as *mut CodeStubAssembler,
                TNode_Object::new_Union_FeedbackVector_Undefined(maybe_feedback_vector),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_6bd27.p() }),
            )),
            &raw mut no_feedback,
            goto_hint::kNone,
        );
        let mut constructor_assembler = rt::room!(ConstructorBuiltinsAssembler);
        ConstructorBuiltinsAssembler::ctor(
            &raw mut constructor_assembler,
            CodeAssembler::state(this as *mut CodeAssembler),
        );
        let _constructor_assembler = rt::guard(&raw mut constructor_assembler);
        TypedCodeAssemblerVariable_JSArray::op_assign(
            &raw mut result,
            ConstructorBuiltinsAssembler::CreateEmptyArrayLiteral(
                &raw mut constructor_assembler,
                CodeAssembler_CheckedNode_Union_FeedbackVector_Undefined_1::to_TNode_FeedbackVector_FeedbackVector(
                    &mut CodeAssembler::Cast_Union_FeedbackVector_Undefined(
                        this as *mut CodeAssembler,
                        maybe_feedback_vector,
                        rt::EMPTY.as_ptr(),
                    ),
                ),
                slot,
                context,
            ),
        );
        CodeAssembler::Goto(this as *mut CodeAssembler, &raw mut end);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut no_feedback);
        let array_map = CodeStubAssembler::LoadJSArrayElementsMap(
            this as *mut CodeStubAssembler,
            GetInitialFastElementsKind(),
            CodeStubAssembler::LoadNativeContext(this as *mut CodeStubAssembler, context),
        );
        let length = CodeAssembler::SmiConstant(this as *mut CodeAssembler, 0);
        let capacity = CodeAssembler::IntPtrConstant(this as *mut CodeAssembler, 0);
        TypedCodeAssemblerVariable_JSArray::op_assign(
            &raw mut result,
            CodeStubAssembler::internal_AllocateJSArray_ElementsKind_TNode_Map_TNode_IntPtrT_TNode_Smi__cac9a(
                this as *mut CodeStubAssembler,
                GetInitialFastElementsKind(),
                array_map,
                capacity,
                length,
                Flags_AllocationFlag_u8::new_AllocationFlag(code_stub_assembler_allocation_flag::kNone),
            ),
        );
        CodeAssembler::Goto(this as *mut CodeAssembler, &raw mut end);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut end);
        InterpreterAssembler::SetAccumulator(
            this as *mut InterpreterAssembler,
            TNode_Object::new_JSArray(TypedCodeAssemblerVariable_JSArray::value(&raw const result)),
        );
        InterpreterAssembler::Dispatch(this as *mut InterpreterAssembler);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { InterpreterAssembler::dtor(this as *mut InterpreterAssembler); }
}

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
    }

    pub unsafe fn Generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        let mut assembler = rt::room!(Self);
        Self::ctor(&raw mut assembler, state, bytecode::kCreateArrayFromIterable, scale);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"CreateArrayFromIterable".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            2700,
        );
        Self::GenerateImpl(&raw mut assembler);
    }

    pub unsafe fn GenerateImpl(this: *mut Self) {
        let iterable = InterpreterAssembler::GetAccumulator(this as *mut InterpreterAssembler);
        let context = InterpreterAssembler::GetContext(this as *mut InterpreterAssembler);
        let result = CodeAssembler::CallBuiltin_Object_TNode_Object(
            this as *mut CodeAssembler,
            builtin::IterableToListWithSymbolLookup,
            TNode_Object::new_Context(context),
            iterable,
        );
        InterpreterAssembler::SetAccumulator(this as *mut InterpreterAssembler, result);
        InterpreterAssembler::Dispatch(this as *mut InterpreterAssembler);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { InterpreterAssembler::dtor(this as *mut InterpreterAssembler); }
}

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
    }

    pub unsafe fn Generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        let mut assembler = rt::room!(Self);
        Self::ctor(&raw mut assembler, state, bytecode::kCreateObjectLiteral, scale);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"CreateObjectLiteral".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            2713,
        );
        Self::GenerateImpl(&raw mut assembler);
    }

    pub unsafe fn GenerateImpl(this: *mut Self) {
        let feedback_vector = TNode_HeapObject::new_Union_FeedbackVector_Undefined(
            InterpreterAssembler::LoadFeedbackVector(this as *mut InterpreterAssembler),
        );
        let context = InterpreterAssembler::GetContext(this as *mut InterpreterAssembler);
        let slot = InterpreterAssembler::BytecodeOperandFeedbackSlotTaggedIndex(this as *mut InterpreterAssembler, 1);
        let bytecode_flags = InterpreterAssembler::BytecodeOperandFlag8(this as *mut InterpreterAssembler, 2);
        let object_boilerplate_description =
            CodeAssembler_CheckedNode_Object_1::to_TNode_ObjectBoilerplateDescription_ObjectBoilerplateDescription(
                &mut CodeAssembler::Cast_Object(
                    this as *mut CodeAssembler,
                    InterpreterAssembler::LoadConstantPoolEntryAtOperandIndex(this as *mut InterpreterAssembler, 0),
                    rt::EMPTY.as_ptr(),
                ),
            );
        let flags_raw = CodeStubAssembler::DecodeWordFromWord32_BitField_i32_0_5_u8(
            this as *mut CodeStubAssembler,
            TNode_Word32T::new_Uint32T(bytecode_flags),
        );
        let flags = CodeStubAssembler::SmiTag(
            this as *mut CodeStubAssembler,
            CodeAssembler::Signed(this as *mut CodeAssembler, TNode_WordT::new_UintPtrT(flags_raw)),
        );
        let mut fast_shallow_clone = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut fast_shallow_clone,
            this as *mut CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _fast_shallow_clone = rt::guard(&raw mut fast_shallow_clone);
        let mut Slow_clone = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(&raw mut Slow_clone, this as *mut CodeAssembler, CodeAssemblerLabel::kDeferred);
        let _Slow_clone = rt::guard(&raw mut Slow_clone);
        let mut call_runtime = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(&raw mut call_runtime, this as *mut CodeAssembler, CodeAssemblerLabel::kDeferred);
        let _call_runtime = rt::guard(&raw mut call_runtime);
        CodeAssembler::GotoIf(
            this as *mut CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeStubAssembler::IsUndefined(
                this as *mut CodeStubAssembler,
                TNode_Object::new_HeapObject(feedback_vector),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_464c6.p() }),
            )),
            &raw mut call_runtime,
            goto_hint::kNone,
        );
        // Check if we can do a fast clone or have to call the runtime.
        CodeAssembler::Branch_TNode_IntegralT(
            this as *mut CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeStubAssembler::IsSetWord32_BitField_bool_5_1_u8(
                this as *mut CodeStubAssembler,
                TNode_Word32T::new_Uint32T(bytecode_flags),
            )),
            &raw mut fast_shallow_clone,
            &raw mut Slow_clone,
            branch_hint::kNone,
        );
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut fast_shallow_clone);
        {
            // If we can do a fast clone do the fast-path in CreateShallowObjectLiteral.
            let mut constructor_assembler = rt::room!(ConstructorBuiltinsAssembler);
            ConstructorBuiltinsAssembler::ctor(
                &raw mut constructor_assembler,
                CodeAssembler::state(this as *mut CodeAssembler),
            );
            let _constructor_assembler = rt::guard(&raw mut constructor_assembler);
            let result = ConstructorBuiltinsAssembler::CreateShallowObjectLiteral_TNode_FeedbackVector(
                &raw mut constructor_assembler,
                CodeAssembler_CheckedNode_HeapObject_1::to_TNode_FeedbackVector_FeedbackVector(
                    &mut CodeAssembler::Cast_HeapObject(
                        this as *mut CodeAssembler,
                        feedback_vector,
                        rt::EMPTY.as_ptr(),
                    ),
                ),
                slot,
                &raw mut call_runtime,
            );
            InterpreterAssembler::SetAccumulator(
                this as *mut InterpreterAssembler,
                TNode_Object::new_HeapObject(result),
            );
            InterpreterAssembler::Dispatch(this as *mut InterpreterAssembler);
        }
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut Slow_clone);
        let result = CodeAssembler_CheckedNode_Object_1::to_TNode_JSObject_JSObject(&mut CodeAssembler::Cast_Object(
            this as *mut CodeAssembler,
            CodeAssembler::CallBuiltin_Object_854f(
                this as *mut CodeAssembler,
                builtin::CreateObjectFromSlowBoilerplate,
                TNode_Object::new_Context(context),
                feedback_vector,
                slot,
                object_boilerplate_description,
                flags,
            ),
            rt::EMPTY.as_ptr(),
        ));
        InterpreterAssembler::SetAccumulator(this as *mut InterpreterAssembler, TNode_Object::new_JSObject(result));
        InterpreterAssembler::Dispatch(this as *mut InterpreterAssembler);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut call_runtime);
        let result = CodeAssembler::CallRuntime_Object_7d47(
            this as *mut CodeAssembler,
            Runtime::kCreateObjectLiteral,
            TNode_Object::new_Context(context),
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
    }

    pub unsafe fn Generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        let mut assembler = rt::room!(Self);
        Self::ctor(&raw mut assembler, state, bytecode::kCreateEmptyObjectLiteral, scale);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"CreateEmptyObjectLiteral".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            2769,
        );
        Self::GenerateImpl(&raw mut assembler);
    }

    pub unsafe fn GenerateImpl(this: *mut Self) {
        let context = InterpreterAssembler::GetContext(this as *mut InterpreterAssembler);
        let mut constructor_assembler = rt::room!(ConstructorBuiltinsAssembler);
        ConstructorBuiltinsAssembler::ctor(
            &raw mut constructor_assembler,
            CodeAssembler::state(this as *mut CodeAssembler),
        );
        let _constructor_assembler = rt::guard(&raw mut constructor_assembler);
        let result = ConstructorBuiltinsAssembler::CreateEmptyObjectLiteral(&raw mut constructor_assembler, context);
        InterpreterAssembler::SetAccumulator(this as *mut InterpreterAssembler, TNode_Object::new_JSObject(result));
        InterpreterAssembler::Dispatch(this as *mut InterpreterAssembler);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { InterpreterAssembler::dtor(this as *mut InterpreterAssembler); }
}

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
        let mut assembler = rt::room!(Self);
        Self::ctor(&raw mut assembler, state, bytecode::kGetPrivateField, scale);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"GetPrivateField".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            2779,
        );
        Self::GenerateImpl(&raw mut assembler);
    }

    pub unsafe fn GenerateImpl(this: *mut Self) {
        let context = CodeAssembler_CheckedNode_Object_1::to_TNode_Context_Context(&mut CodeAssembler::Cast_Object(
            this as *mut CodeAssembler,
            InterpreterAssembler::LoadRegisterAtOperandIndex(this as *mut InterpreterAssembler, 0),
            rt::EMPTY.as_ptr(),
        ));
        let slot_index = CodeAssembler::Signed(
            this as *mut CodeAssembler,
            TNode_WordT::new_UintPtrT(InterpreterAssembler::BytecodeOperandContextSlot(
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
        let feedback_vector = TNode_HeapObject::new_Union_FeedbackVector_Undefined(
            InterpreterAssembler::LoadFeedbackVector(this as *mut InterpreterAssembler),
        );
        let result = CodeAssembler::CallBuiltin_Object_0ef1(
            this as *mut CodeAssembler,
            builtin::KeyedLoadIC,
            TNode_Object::new_Context(context),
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
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { InterpreterAssembler::dtor(this as *mut InterpreterAssembler); }
}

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
        let mut assembler = rt::room!(Self);
        Self::ctor(&raw mut assembler, state, bytecode::kSetPrivateField, scale);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"SetPrivateField".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            2796,
        );
        Self::GenerateImpl(&raw mut assembler);
    }

    pub unsafe fn GenerateImpl(this: *mut Self) {
        let context = CodeAssembler_CheckedNode_Object_1::to_TNode_Context_Context(&mut CodeAssembler::Cast_Object(
            this as *mut CodeAssembler,
            InterpreterAssembler::LoadRegisterAtOperandIndex(this as *mut InterpreterAssembler, 0),
            rt::EMPTY.as_ptr(),
        ));
        let slot_index = CodeAssembler::Signed(
            this as *mut CodeAssembler,
            TNode_WordT::new_UintPtrT(InterpreterAssembler::BytecodeOperandContextSlot(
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
        let feedback_vector = TNode_HeapObject::new_Union_FeedbackVector_Undefined(
            InterpreterAssembler::LoadFeedbackVector(this as *mut InterpreterAssembler),
        );
        let result = CodeAssembler::CallBuiltin_Object_2e1d(
            this as *mut CodeAssembler,
            builtin::KeyedStoreIC,
            TNode_Object::new_Context(context),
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
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { InterpreterAssembler::dtor(this as *mut InterpreterAssembler); }
}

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
        let mut assembler = rt::room!(Self);
        Self::ctor(&raw mut assembler, state, bytecode::kSetPrototypeProperties, scale);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"SetPrototypeProperties".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            2817,
        );
        Self::GenerateImpl(&raw mut assembler);
    }

    pub unsafe fn GenerateImpl(this: *mut Self) {
        let object = InterpreterAssembler::GetAccumulator(this as *mut InterpreterAssembler);
        let context = InterpreterAssembler::GetContext(this as *mut InterpreterAssembler);
        let proto_boilerplate_description =
            CodeAssembler_CheckedNode_Object_1::to_TNode_ObjectBoilerplateDescription_ObjectBoilerplateDescription(
                &mut CodeAssembler::Cast_Object(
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
        let result = CodeAssembler::CallRuntime_Object_547e(
            this as *mut CodeAssembler,
            Runtime::kSetPrototypeProperties,
            TNode_Object::new_Context(context),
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
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        InterpreterLoadGlobalAssembler::dtor(this as *mut InterpreterLoadGlobalAssembler);
    }
}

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
    }

    pub unsafe fn Generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        let mut assembler = rt::room!(Self);
        Self::ctor(&raw mut assembler, state, bytecode::kCloneObject, scale);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"CloneObject".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            2850,
        );
        Self::GenerateImpl(&raw mut assembler);
    }

    pub unsafe fn GenerateImpl(this: *mut Self) {
        let source = InterpreterAssembler::LoadRegisterAtOperandIndex(this as *mut InterpreterAssembler, 0);
        let bytecode_flags = InterpreterAssembler::BytecodeOperandFlag8(this as *mut InterpreterAssembler, 1);
        let raw_flags = CodeStubAssembler::DecodeWordFromWord32_BitField_i32_0_5_u8(
            this as *mut CodeStubAssembler,
            TNode_Word32T::new_Uint32T(bytecode_flags),
        );
        let smi_flags = CodeStubAssembler::SmiTag(
            this as *mut CodeStubAssembler,
            CodeAssembler::Signed(this as *mut CodeAssembler, TNode_WordT::new_UintPtrT(raw_flags)),
        );
        let slot = InterpreterAssembler::BytecodeOperandFeedbackSlotTaggedIndex(this as *mut InterpreterAssembler, 2);
        let maybe_feedback_vector = InterpreterAssembler::LoadFeedbackVector(this as *mut InterpreterAssembler);
        let context = InterpreterAssembler::GetContext(this as *mut InterpreterAssembler);
        let result = CodeAssembler::CallBuiltin_Object_9a86(
            this as *mut CodeAssembler,
            builtin::CloneObjectIC,
            TNode_Object::new_Context(context),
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
        let mut assembler = rt::room!(Self);
        Self::ctor(&raw mut assembler, state, bytecode::kGetTemplateObject, scale);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"GetTemplateObject".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            2872,
        );
        Self::GenerateImpl(&raw mut assembler);
    }

    pub unsafe fn GenerateImpl(this: *mut Self) {
        let context = InterpreterAssembler::GetContext(this as *mut InterpreterAssembler);
        let closure = InterpreterAssembler::LoadFunctionClosure(this as *mut InterpreterAssembler);
        let shared_info = CodeStubAssembler::LoadObjectField_SharedFunctionInfo(
            this as *mut CodeStubAssembler,
            TNode_HeapObject::new_JSFunction(closure),
            offset_of!(JSFunction, shared_function_info_) as i32,
        );
        let description =
            InterpreterAssembler::LoadConstantPoolEntryAtOperandIndex(this as *mut InterpreterAssembler, 0);
        let slot = InterpreterAssembler::BytecodeOperandFeedbackSlot(this as *mut InterpreterAssembler, 1);
        let maybe_feedback_vector = InterpreterAssembler::LoadFeedbackVector(this as *mut InterpreterAssembler);
        let result = CodeAssembler::CallBuiltin_Object_98d4(
            this as *mut CodeAssembler,
            builtin::GetTemplateObject,
            TNode_Object::new_Context(context),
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
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { InterpreterAssembler::dtor(this as *mut InterpreterAssembler); }
}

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
    }

    pub unsafe fn Generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        let mut assembler = rt::room!(Self);
        Self::ctor(&raw mut assembler, state, bytecode::kCreateClosure, scale);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"CreateClosure".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            2893,
        );
        Self::GenerateImpl(&raw mut assembler);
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
        let mut if_fast = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(&raw mut if_fast, this as *mut CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _if_fast = rt::guard(&raw mut if_fast);
        let mut if_slow = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(&raw mut if_slow, this as *mut CodeAssembler, CodeAssemblerLabel::kDeferred);
        let _if_slow = rt::guard(&raw mut if_slow);
        CodeAssembler::Branch_TNode_IntegralT(
            this as *mut CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeStubAssembler::IsSetWord32_BitField_bool_0_1_u8(
                this as *mut CodeStubAssembler,
                TNode_Word32T::new_Uint32T(flags),
            )),
            &raw mut if_fast,
            &raw mut if_slow,
            branch_hint::kNone,
        );
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut if_fast);
        let result = CodeAssembler::CallBuiltin_Object_d8de(
            this as *mut CodeAssembler,
            builtin::FastNewClosure,
            TNode_Object::new_Context(context),
            shared,
            feedback_cell,
        );
        InterpreterAssembler::SetAccumulator(this as *mut InterpreterAssembler, result);
        InterpreterAssembler::Dispatch(this as *mut InterpreterAssembler);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut if_slow);
        let result = CodeAssembler::CallRuntime_Object_9d59(
            this as *mut CodeAssembler,
            Runtime::kNewClosure,
            TNode_Object::new_Context(context),
            shared,
            feedback_cell,
        );
        InterpreterAssembler::SetAccumulator(this as *mut InterpreterAssembler, result);
        InterpreterAssembler::Dispatch(this as *mut InterpreterAssembler);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { InterpreterAssembler::dtor(this as *mut InterpreterAssembler); }
}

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
    }

    pub unsafe fn Generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        let mut assembler = rt::room!(Self);
        Self::ctor(&raw mut assembler, state, bytecode::kCreateBlockContext, scale);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"CreateBlockContext".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            2928,
        );
        Self::GenerateImpl(&raw mut assembler);
    }

    pub unsafe fn GenerateImpl(this: *mut Self) {
        let scope_info =
            CodeAssembler_CheckedNode_Object_1::to_TNode_ScopeInfo_ScopeInfo(&mut CodeAssembler::Cast_Object(
                this as *mut CodeAssembler,
                InterpreterAssembler::LoadConstantPoolEntryAtOperandIndex(this as *mut InterpreterAssembler, 0),
                rt::EMPTY.as_ptr(),
            ));
        let context = InterpreterAssembler::GetContext(this as *mut InterpreterAssembler);
        InterpreterAssembler::SetAccumulator(
            this as *mut InterpreterAssembler,
            CodeAssembler::CallRuntime_Object_TNode_ScopeInfo(
                this as *mut CodeAssembler,
                Runtime::kPushBlockContext,
                TNode_Object::new_Context(context),
                scope_info,
            ),
        );
        InterpreterAssembler::Dispatch(this as *mut InterpreterAssembler);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { InterpreterAssembler::dtor(this as *mut InterpreterAssembler); }
}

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
    }

    pub unsafe fn Generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        let mut assembler = rt::room!(Self);
        Self::ctor(&raw mut assembler, state, bytecode::kCreateCatchContext, scale);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"CreateCatchContext".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            2939,
        );
        Self::GenerateImpl(&raw mut assembler);
    }

    pub unsafe fn GenerateImpl(this: *mut Self) {
        let exception = InterpreterAssembler::LoadRegisterAtOperandIndex(this as *mut InterpreterAssembler, 0);
        let scope_info =
            CodeAssembler_CheckedNode_Object_1::to_TNode_ScopeInfo_ScopeInfo(&mut CodeAssembler::Cast_Object(
                this as *mut CodeAssembler,
                InterpreterAssembler::LoadConstantPoolEntryAtOperandIndex(this as *mut InterpreterAssembler, 1),
                rt::EMPTY.as_ptr(),
            ));
        let context = InterpreterAssembler::GetContext(this as *mut InterpreterAssembler);
        InterpreterAssembler::SetAccumulator(
            this as *mut InterpreterAssembler,
            CodeAssembler::CallRuntime_Object_9c35(
                this as *mut CodeAssembler,
                Runtime::kPushCatchContext,
                TNode_Object::new_Context(context),
                exception,
                scope_info,
            ),
        );
        InterpreterAssembler::Dispatch(this as *mut InterpreterAssembler);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { InterpreterAssembler::dtor(this as *mut InterpreterAssembler); }
}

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
    }

    pub unsafe fn Generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        let mut assembler = rt::room!(Self);
        Self::ctor(&raw mut assembler, state, bytecode::kCreateFunctionContext, scale);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"CreateFunctionContext".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            2951,
        );
        Self::GenerateImpl(&raw mut assembler);
    }

    pub unsafe fn GenerateImpl(this: *mut Self) {
        let scope_info_idx =
            InterpreterAssembler::BytecodeOperandConstantPoolIndex(this as *mut InterpreterAssembler, 0);
        let scope_info =
            CodeAssembler_CheckedNode_Object_1::to_TNode_ScopeInfo_ScopeInfo(&mut CodeAssembler::Cast_Object(
                this as *mut CodeAssembler,
                InterpreterAssembler::LoadConstantPoolEntry(
                    this as *mut InterpreterAssembler,
                    TNode_WordT::new_UintPtrT(scope_info_idx),
                ),
                rt::EMPTY.as_ptr(),
            ));
        let slots = InterpreterAssembler::BytecodeOperandUImm(this as *mut InterpreterAssembler, 1);
        let context = InterpreterAssembler::GetContext(this as *mut InterpreterAssembler);
        let mut constructor_assembler = rt::room!(ConstructorBuiltinsAssembler);
        ConstructorBuiltinsAssembler::ctor(
            &raw mut constructor_assembler,
            CodeAssembler::state(this as *mut CodeAssembler),
        );
        let _constructor_assembler = rt::guard(&raw mut constructor_assembler);
        InterpreterAssembler::SetAccumulator(
            this as *mut InterpreterAssembler,
            TNode_Object::new_Context(ConstructorBuiltinsAssembler::FastNewFunctionContext(
                &raw mut constructor_assembler,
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
    }

    pub unsafe fn Generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        let mut assembler = rt::room!(Self);
        Self::ctor(&raw mut assembler, state, bytecode::kCreateFunctionContextWithCells, scale);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"CreateFunctionContextWithCells".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            2966,
        );
        Self::GenerateImpl(&raw mut assembler);
    }

    pub unsafe fn GenerateImpl(this: *mut Self) {
        let scope_info_idx =
            InterpreterAssembler::BytecodeOperandConstantPoolIndex(this as *mut InterpreterAssembler, 0);
        let scope_info =
            CodeAssembler_CheckedNode_Object_1::to_TNode_ScopeInfo_ScopeInfo(&mut CodeAssembler::Cast_Object(
                this as *mut CodeAssembler,
                InterpreterAssembler::LoadConstantPoolEntry(
                    this as *mut InterpreterAssembler,
                    TNode_WordT::new_UintPtrT(scope_info_idx),
                ),
                rt::EMPTY.as_ptr(),
            ));
        let slots = InterpreterAssembler::BytecodeOperandUImm(this as *mut InterpreterAssembler, 1);
        let context = InterpreterAssembler::GetContext(this as *mut InterpreterAssembler);
        let mut constructor_assembler = rt::room!(ConstructorBuiltinsAssembler);
        ConstructorBuiltinsAssembler::ctor(
            &raw mut constructor_assembler,
            CodeAssembler::state(this as *mut CodeAssembler),
        );
        let _constructor_assembler = rt::guard(&raw mut constructor_assembler);
        InterpreterAssembler::SetAccumulator(
            this as *mut InterpreterAssembler,
            TNode_Object::new_Context(ConstructorBuiltinsAssembler::FastNewFunctionContext(
                &raw mut constructor_assembler,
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
    }

    pub unsafe fn Generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        let mut assembler = rt::room!(Self);
        Self::ctor(&raw mut assembler, state, bytecode::kCreateEvalContext, scale);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"CreateEvalContext".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            2981,
        );
        Self::GenerateImpl(&raw mut assembler);
    }

    pub unsafe fn GenerateImpl(this: *mut Self) {
        let scope_info_idx =
            InterpreterAssembler::BytecodeOperandConstantPoolIndex(this as *mut InterpreterAssembler, 0);
        let scope_info =
            CodeAssembler_CheckedNode_Object_1::to_TNode_ScopeInfo_ScopeInfo(&mut CodeAssembler::Cast_Object(
                this as *mut CodeAssembler,
                InterpreterAssembler::LoadConstantPoolEntry(
                    this as *mut InterpreterAssembler,
                    TNode_WordT::new_UintPtrT(scope_info_idx),
                ),
                rt::EMPTY.as_ptr(),
            ));
        let slots = InterpreterAssembler::BytecodeOperandUImm(this as *mut InterpreterAssembler, 1);
        let context = InterpreterAssembler::GetContext(this as *mut InterpreterAssembler);
        let mut constructor_assembler = rt::room!(ConstructorBuiltinsAssembler);
        ConstructorBuiltinsAssembler::ctor(
            &raw mut constructor_assembler,
            CodeAssembler::state(this as *mut CodeAssembler),
        );
        let _constructor_assembler = rt::guard(&raw mut constructor_assembler);
        InterpreterAssembler::SetAccumulator(
            this as *mut InterpreterAssembler,
            TNode_Object::new_Context(ConstructorBuiltinsAssembler::FastNewFunctionContext(
                &raw mut constructor_assembler,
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
    }

    pub unsafe fn Generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        let mut assembler = rt::room!(Self);
        Self::ctor(&raw mut assembler, state, bytecode::kCreateWithContext, scale);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"CreateWithContext".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            2996,
        );
        Self::GenerateImpl(&raw mut assembler);
    }

    pub unsafe fn GenerateImpl(this: *mut Self) {
        let object = InterpreterAssembler::LoadRegisterAtOperandIndex(this as *mut InterpreterAssembler, 0);
        let scope_info =
            CodeAssembler_CheckedNode_Object_1::to_TNode_ScopeInfo_ScopeInfo(&mut CodeAssembler::Cast_Object(
                this as *mut CodeAssembler,
                InterpreterAssembler::LoadConstantPoolEntryAtOperandIndex(this as *mut InterpreterAssembler, 1),
                rt::EMPTY.as_ptr(),
            ));
        let context = InterpreterAssembler::GetContext(this as *mut InterpreterAssembler);
        InterpreterAssembler::SetAccumulator(
            this as *mut InterpreterAssembler,
            CodeAssembler::CallRuntime_Object_9c35(
                this as *mut CodeAssembler,
                Runtime::kPushWithContext,
                TNode_Object::new_Context(context),
                object,
                scope_info,
            ),
        );
        InterpreterAssembler::Dispatch(this as *mut InterpreterAssembler);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { InterpreterAssembler::dtor(this as *mut InterpreterAssembler); }
}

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
    }

    pub unsafe fn Generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        let mut assembler = rt::room!(Self);
        Self::ctor(&raw mut assembler, state, bytecode::kCreateMappedArguments, scale);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"CreateMappedArguments".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            3008,
        );
        Self::GenerateImpl(&raw mut assembler);
    }

    pub unsafe fn GenerateImpl(this: *mut Self) {
        let closure = InterpreterAssembler::LoadFunctionClosure(this as *mut InterpreterAssembler);
        let context = InterpreterAssembler::GetContext(this as *mut InterpreterAssembler);
        let mut if_duplicate_parameters = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut if_duplicate_parameters,
            this as *mut CodeAssembler,
            CodeAssemblerLabel::kDeferred,
        );
        let _if_duplicate_parameters = rt::guard(&raw mut if_duplicate_parameters);
        let mut if_not_duplicate_parameters = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut if_not_duplicate_parameters,
            this as *mut CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_not_duplicate_parameters = rt::guard(&raw mut if_not_duplicate_parameters);
        // Check if function has duplicate parameters.
        // TODO(rmcilroy): Remove this check when FastNewSloppyArgumentsStub supports
        // duplicate parameters.
        let shared_info = CodeStubAssembler::LoadObjectField_SharedFunctionInfo(
            this as *mut CodeStubAssembler,
            TNode_HeapObject::new_JSFunction(closure),
            offset_of!(JSFunction, shared_function_info_) as i32,
        );
        let flags = CodeStubAssembler::LoadObjectField_Uint32T(
            this as *mut CodeStubAssembler,
            TNode_HeapObject::new_SharedFunctionInfo(shared_info),
            offset_of!(SharedFunctionInfo, flags_) as i32,
        );
        let has_duplicate_parameters = CodeStubAssembler::IsSetWord32_BitField_bool_11_1(
            this as *mut CodeStubAssembler,
            TNode_Word32T::new_Uint32T(flags),
        );
        CodeAssembler::Branch_TNode_IntegralT(
            this as *mut CodeAssembler,
            TNode_IntegralT::new_BoolT(has_duplicate_parameters),
            &raw mut if_duplicate_parameters,
            &raw mut if_not_duplicate_parameters,
            branch_hint::kNone,
        );
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut if_not_duplicate_parameters);
        let result =
            TNode_JSObject::new_JSArgumentsObject(TorqueGeneratedExportedMacrosAssembler::EmitFastNewSloppyArguments(
                &raw mut (*this).base.base.base_TorqueGeneratedExportedMacrosAssembler,
                context,
                closure,
            ));
        InterpreterAssembler::SetAccumulator(this as *mut InterpreterAssembler, TNode_Object::new_JSObject(result));
        InterpreterAssembler::Dispatch(this as *mut InterpreterAssembler);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut if_duplicate_parameters);
        let result = CodeAssembler::CallRuntime_Object_TNode_JSFunction(
            this as *mut CodeAssembler,
            Runtime::kNewSloppyArguments,
            TNode_Object::new_Context(context),
            closure,
        );
        InterpreterAssembler::SetAccumulator(this as *mut InterpreterAssembler, result);
        InterpreterAssembler::Dispatch(this as *mut InterpreterAssembler);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { InterpreterAssembler::dtor(this as *mut InterpreterAssembler); }
}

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
    }

    pub unsafe fn Generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        let mut assembler = rt::room!(Self);
        Self::ctor(&raw mut assembler, state, bytecode::kCreateUnmappedArguments, scale);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"CreateUnmappedArguments".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            3046,
        );
        Self::GenerateImpl(&raw mut assembler);
    }

    pub unsafe fn GenerateImpl(this: *mut Self) {
        let context = InterpreterAssembler::GetContext(this as *mut InterpreterAssembler);
        let closure = InterpreterAssembler::LoadFunctionClosure(this as *mut InterpreterAssembler);
        let mut builtins_assembler = rt::room!(TorqueGeneratedExportedMacrosAssembler);
        TorqueGeneratedExportedMacrosAssembler::ctor(
            &raw mut builtins_assembler,
            CodeAssembler::state(this as *mut CodeAssembler),
        );
        let result =
            TNode_JSObject::new_JSArgumentsObject(TorqueGeneratedExportedMacrosAssembler::EmitFastNewStrictArguments(
                &raw mut builtins_assembler,
                context,
                closure,
            ));
        InterpreterAssembler::SetAccumulator(this as *mut InterpreterAssembler, TNode_Object::new_JSObject(result));
        InterpreterAssembler::Dispatch(this as *mut InterpreterAssembler);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { InterpreterAssembler::dtor(this as *mut InterpreterAssembler); }
}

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
    }

    pub unsafe fn Generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        let mut assembler = rt::room!(Self);
        Self::ctor(&raw mut assembler, state, bytecode::kCreateRestParameter, scale);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"CreateRestParameter".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            3059,
        );
        Self::GenerateImpl(&raw mut assembler);
    }

    pub unsafe fn GenerateImpl(this: *mut Self) {
        let closure = InterpreterAssembler::LoadFunctionClosure(this as *mut InterpreterAssembler);
        let context = InterpreterAssembler::GetContext(this as *mut InterpreterAssembler);
        let mut builtins_assembler = rt::room!(TorqueGeneratedExportedMacrosAssembler);
        TorqueGeneratedExportedMacrosAssembler::ctor(
            &raw mut builtins_assembler,
            CodeAssembler::state(this as *mut CodeAssembler),
        );
        let result = TNode_JSObject::new_JSArray(TorqueGeneratedExportedMacrosAssembler::EmitFastNewRestArguments(
            &raw mut builtins_assembler,
            context,
            closure,
        ));
        InterpreterAssembler::SetAccumulator(this as *mut InterpreterAssembler, TNode_Object::new_JSObject(result));
        InterpreterAssembler::Dispatch(this as *mut InterpreterAssembler);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { InterpreterAssembler::dtor(this as *mut InterpreterAssembler); }
}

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
        let mut assembler = rt::room!(Self);
        Self::ctor(&raw mut assembler, state, bytecode::kSetPendingMessage, scale);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"SetPendingMessage".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            3073,
        );
        Self::GenerateImpl(&raw mut assembler);
    }

    pub unsafe fn GenerateImpl(this: *mut Self) {
        let previous_message = TNode_HeapObject::new_Union_TheHole_JSMessageObject(
            CodeStubAssembler::GetPendingMessage(this as *mut CodeStubAssembler),
        );
        CodeStubAssembler::SetPendingMessage(
            this as *mut CodeStubAssembler,
            CodeAssembler_CheckedNode_Object_1::to_TNode_Union_TheHole_JSMessageObject_Union_TheHole_JSMessageObject(
                &mut CodeAssembler::Cast_Object(
                    this as *mut CodeAssembler,
                    InterpreterAssembler::GetAccumulator(this as *mut InterpreterAssembler),
                    rt::EMPTY.as_ptr(),
                ),
            ),
        );
        InterpreterAssembler::SetAccumulator(
            this as *mut InterpreterAssembler,
            TNode_Object::new_HeapObject(previous_message),
        );
        InterpreterAssembler::Dispatch(this as *mut InterpreterAssembler);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::ctor(this as *mut InterpreterAssembler, state, bytecode, scale);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { InterpreterAssembler::dtor(this as *mut InterpreterAssembler); }
}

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
        let mut assembler = rt::room!(Self);
        Self::ctor(&raw mut assembler, state, bytecode::kThrow, scale);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"Throw".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            3083,
        );
        Self::GenerateImpl(&raw mut assembler);
    }

    pub unsafe fn GenerateImpl(this: *mut Self) {
        let exception = InterpreterAssembler::GetAccumulator(this as *mut InterpreterAssembler);
        let context = InterpreterAssembler::GetContext(this as *mut InterpreterAssembler);
        CodeAssembler::CallRuntime_Object_TNode_Object(
            this as *mut CodeAssembler,
            Runtime::kThrow,
            TNode_Object::new_Context(context),
            exception,
        );
        // We shouldn't ever return from a throw.
        InterpreterAssembler::Abort(this as *mut InterpreterAssembler, abort_reason::kUnexpectedReturnFromThrow);
        CodeAssembler::Unreachable(this as *mut CodeAssembler);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::ctor(this as *mut InterpreterAssembler, state, bytecode, scale);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { InterpreterAssembler::dtor(this as *mut InterpreterAssembler); }
}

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
        let mut assembler = rt::room!(Self);
        Self::ctor(&raw mut assembler, state, bytecode::kReThrow, scale);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"ReThrow".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            3095,
        );
        Self::GenerateImpl(&raw mut assembler);
    }

    pub unsafe fn GenerateImpl(this: *mut Self) {
        let exception = InterpreterAssembler::GetAccumulator(this as *mut InterpreterAssembler);
        let context = InterpreterAssembler::GetContext(this as *mut InterpreterAssembler);
        CodeAssembler::CallRuntime_Object_TNode_Object(
            this as *mut CodeAssembler,
            Runtime::kReThrow,
            TNode_Object::new_Context(context),
            exception,
        );
        // We shouldn't ever return from a throw.
        InterpreterAssembler::Abort(this as *mut InterpreterAssembler, abort_reason::kUnexpectedReturnFromThrow);
        CodeAssembler::Unreachable(this as *mut CodeAssembler);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::ctor(this as *mut InterpreterAssembler, state, bytecode, scale);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { InterpreterAssembler::dtor(this as *mut InterpreterAssembler); }
}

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
    }

    pub unsafe fn Generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        let mut assembler = rt::room!(Self);
        Self::ctor(&raw mut assembler, state, bytecode::kAbort, scale);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"Abort".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            3107,
        );
        Self::GenerateImpl(&raw mut assembler);
    }

    pub unsafe fn GenerateImpl(this: *mut Self) {
        let reason = InterpreterAssembler::BytecodeOperandAbortReason(this as *mut InterpreterAssembler, 0);
        CodeAssembler::CallRuntime_Object_TNode_Smi(
            this as *mut CodeAssembler,
            Runtime::kAbort,
            TNode_Object::new_Smi(CodeStubAssembler::NoContextConstant(this as *mut CodeStubAssembler)),
            CodeStubAssembler::SmiFromUint32(this as *mut CodeStubAssembler, reason),
        );
        CodeAssembler::Unreachable(this as *mut CodeAssembler);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { InterpreterAssembler::dtor(this as *mut InterpreterAssembler); }
}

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
        let mut assembler = rt::room!(Self);
        Self::ctor(&raw mut assembler, state, bytecode::kReturn, scale);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"Return".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            3116,
        );
        Self::GenerateImpl(&raw mut assembler);
    }

    pub unsafe fn GenerateImpl(this: *mut Self) {
        let accumulator = InterpreterAssembler::GetAccumulator(this as *mut InterpreterAssembler);
        CodeAssembler::Return_TNode_Object(this as *mut CodeAssembler, accumulator);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::ctor(this as *mut InterpreterAssembler, state, bytecode, scale);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { InterpreterAssembler::dtor(this as *mut InterpreterAssembler); }
}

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
        let mut assembler = rt::room!(Self);
        Self::ctor(&raw mut assembler, state, bytecode::kThrowReferenceErrorIfTdzHole, scale);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"ThrowReferenceErrorIfTdzHole".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            3124,
        );
        Self::GenerateImpl(&raw mut assembler);
    }

    pub unsafe fn GenerateImpl(this: *mut Self) {
        let value = InterpreterAssembler::GetAccumulator(this as *mut InterpreterAssembler);
        let mut throw_error = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(&raw mut throw_error, this as *mut CodeAssembler, CodeAssemblerLabel::kDeferred);
        let _throw_error = rt::guard(&raw mut throw_error);
        CodeAssembler::GotoIf(
            this as *mut CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeStubAssembler::TaggedEqual(
                this as *mut CodeStubAssembler,
                TNode_0ae0::new_Object(value),
                TNode_0ae0::new_ReadOnly_TdzHole(CodeStubAssembler::TdzHoleConstant(this as *mut CodeStubAssembler)),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_7bd1d.p() }),
            )),
            &raw mut throw_error,
            goto_hint::kNone,
        );
        InterpreterAssembler::Dispatch(this as *mut InterpreterAssembler);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut throw_error);
        let name = CodeAssembler_CheckedNode_Object_1::to_TNode_Name_Name(&mut CodeAssembler::Cast_Object(
            this as *mut CodeAssembler,
            InterpreterAssembler::LoadConstantPoolEntryAtOperandIndex(this as *mut InterpreterAssembler, 0),
            rt::EMPTY.as_ptr(),
        ));
        CodeAssembler::CallRuntime_Object_TNode_Name(
            this as *mut CodeAssembler,
            Runtime::kThrowAccessedUninitializedVariable,
            TNode_Object::new_Context(InterpreterAssembler::GetContext(this as *mut InterpreterAssembler)),
            name,
        );
        // We shouldn't ever return from a throw.
        InterpreterAssembler::Abort(this as *mut InterpreterAssembler, abort_reason::kUnexpectedReturnFromThrow);
        CodeAssembler::Unreachable(this as *mut CodeAssembler);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::ctor(this as *mut InterpreterAssembler, state, bytecode, scale);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { InterpreterAssembler::dtor(this as *mut InterpreterAssembler); }
}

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
        let mut assembler = rt::room!(Self);
        Self::ctor(&raw mut assembler, state, bytecode::kThrowSuperNotCalledIfTdzHole, scale);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"ThrowSuperNotCalledIfTdzHole".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            3148,
        );
        Self::GenerateImpl(&raw mut assembler);
    }

    pub unsafe fn GenerateImpl(this: *mut Self) {
        let value = InterpreterAssembler::GetAccumulator(this as *mut InterpreterAssembler);
        let mut throw_error = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(&raw mut throw_error, this as *mut CodeAssembler, CodeAssemblerLabel::kDeferred);
        let _throw_error = rt::guard(&raw mut throw_error);
        CodeAssembler::GotoIf(
            this as *mut CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeStubAssembler::TaggedEqual(
                this as *mut CodeStubAssembler,
                TNode_0ae0::new_Object(value),
                TNode_0ae0::new_ReadOnly_TdzHole(CodeStubAssembler::TdzHoleConstant(this as *mut CodeStubAssembler)),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_10e6a.p() }),
            )),
            &raw mut throw_error,
            goto_hint::kNone,
        );
        InterpreterAssembler::Dispatch(this as *mut InterpreterAssembler);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut throw_error);
        CodeAssembler::CallRuntime_Object(
            this as *mut CodeAssembler,
            Runtime::kThrowSuperNotCalled,
            TNode_Object::new_Context(InterpreterAssembler::GetContext(this as *mut InterpreterAssembler)),
        );
        // We shouldn't ever return from a throw.
        InterpreterAssembler::Abort(this as *mut InterpreterAssembler, abort_reason::kUnexpectedReturnFromThrow);
        CodeAssembler::Unreachable(this as *mut CodeAssembler);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::ctor(this as *mut InterpreterAssembler, state, bytecode, scale);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { InterpreterAssembler::dtor(this as *mut InterpreterAssembler); }
}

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
        let mut assembler = rt::room!(Self);
        Self::ctor(&raw mut assembler, state, bytecode::kThrowSuperAlreadyCalledIfNotTdzHole, scale);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"ThrowSuperAlreadyCalledIfNotTdzHole".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            3171,
        );
        Self::GenerateImpl(&raw mut assembler);
    }

    pub unsafe fn GenerateImpl(this: *mut Self) {
        let value = InterpreterAssembler::GetAccumulator(this as *mut InterpreterAssembler);
        let mut throw_error = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(&raw mut throw_error, this as *mut CodeAssembler, CodeAssemblerLabel::kDeferred);
        let _throw_error = rt::guard(&raw mut throw_error);
        CodeAssembler::GotoIf(
            this as *mut CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeStubAssembler::TaggedNotEqual(
                this as *mut CodeStubAssembler,
                TNode_0ae0::new_Object(value),
                TNode_0ae0::new_ReadOnly_TdzHole(CodeStubAssembler::TdzHoleConstant(this as *mut CodeStubAssembler)),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_b93cc.p() }),
            )),
            &raw mut throw_error,
            goto_hint::kNone,
        );
        InterpreterAssembler::Dispatch(this as *mut InterpreterAssembler);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut throw_error);
        CodeAssembler::CallRuntime_Object(
            this as *mut CodeAssembler,
            Runtime::kThrowSuperAlreadyCalledError,
            TNode_Object::new_Context(InterpreterAssembler::GetContext(this as *mut InterpreterAssembler)),
        );
        // We shouldn't ever return from a throw.
        InterpreterAssembler::Abort(this as *mut InterpreterAssembler, abort_reason::kUnexpectedReturnFromThrow);
        CodeAssembler::Unreachable(this as *mut CodeAssembler);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::ctor(this as *mut InterpreterAssembler, state, bytecode, scale);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { InterpreterAssembler::dtor(this as *mut InterpreterAssembler); }
}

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
        let mut assembler = rt::room!(Self);
        Self::ctor(&raw mut assembler, state, bytecode::kThrowIfNotSuperConstructor, scale);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"ThrowIfNotSuperConstructor".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            3194,
        );
        Self::GenerateImpl(&raw mut assembler);
    }

    pub unsafe fn GenerateImpl(this: *mut Self) {
        let constructor =
            CodeAssembler_CheckedNode_Object_1::to_TNode_HeapObject_HeapObject(&mut CodeAssembler::Cast_Object(
                this as *mut CodeAssembler,
                InterpreterAssembler::LoadRegisterAtOperandIndex(this as *mut InterpreterAssembler, 0),
                rt::EMPTY.as_ptr(),
            ));
        let context = InterpreterAssembler::GetContext(this as *mut InterpreterAssembler);
        let mut is_not_constructor = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut is_not_constructor,
            this as *mut CodeAssembler,
            CodeAssemblerLabel::kDeferred,
        );
        let _is_not_constructor = rt::guard(&raw mut is_not_constructor);
        let constructor_map = CodeStubAssembler::LoadMap(this as *mut CodeStubAssembler, constructor);
        CodeAssembler::GotoIfNot(
            this as *mut CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeStubAssembler::IsConstructorMap(
                this as *mut CodeStubAssembler,
                constructor_map,
            )),
            &raw mut is_not_constructor,
            goto_hint::kNone,
        );
        InterpreterAssembler::Dispatch(this as *mut InterpreterAssembler);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut is_not_constructor);
        let function = InterpreterAssembler::LoadFunctionClosure(this as *mut InterpreterAssembler);
        CodeAssembler::CallRuntime_Object_c3af(
            this as *mut CodeAssembler,
            Runtime::kThrowNotSuperConstructor,
            TNode_Object::new_Context(context),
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
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { InterpreterAssembler::dtor(this as *mut InterpreterAssembler); }
}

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
    }

    pub unsafe fn Generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        let mut assembler = rt::room!(Self);
        Self::ctor(&raw mut assembler, state, bytecode::kFindNonDefaultConstructorOrConstruct, scale);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"FindNonDefaultConstructorOrConstruct".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            3221,
        );
        Self::GenerateImpl(&raw mut assembler);
    }

    pub unsafe fn GenerateImpl(this: *mut Self) {
        let context = InterpreterAssembler::GetContext(this as *mut InterpreterAssembler);
        let mut constructor = rt::room!(TypedCodeAssemblerVariable_Object);
        TypedCodeAssemblerVariable_Object::ctor(&raw mut constructor, this as *mut CodeAssembler);
        let _constructor = rt::guard(&raw mut constructor);
        let mut found_default_base_ctor = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor_CodeAssemblerVariable_ptr(
            &raw mut found_default_base_ctor,
            this as *mut CodeAssembler,
            &raw mut constructor as *mut CodeAssemblerVariable,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _found_default_base_ctor = rt::guard(&raw mut found_default_base_ctor);
        let mut found_something_else = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor_CodeAssemblerVariable_ptr(
            &raw mut found_something_else,
            this as *mut CodeAssembler,
            &raw mut constructor as *mut CodeAssemblerVariable,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _found_something_else = rt::guard(&raw mut found_something_else);
        let this_function =
            CodeAssembler_CheckedNode_Object_1::to_TNode_JSFunction_JSFunction(&mut CodeAssembler::Cast_Object(
                this as *mut CodeAssembler,
                InterpreterAssembler::LoadRegisterAtOperandIndex(this as *mut InterpreterAssembler, 0),
                rt::EMPTY.as_ptr(),
            ));
        CodeStubAssembler::FindNonDefaultConstructor(
            this as *mut CodeStubAssembler,
            this_function,
            &raw mut constructor,
            &raw mut found_default_base_ctor,
            &raw mut found_something_else,
        );
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut found_default_base_ctor);
        // Create an object directly, without calling the default base ctor.
        let new_target = InterpreterAssembler::LoadRegisterAtOperandIndex(this as *mut InterpreterAssembler, 1);
        let instance = CodeAssembler::CallBuiltin_Object_TNode_Object_TNode_Object(
            this as *mut CodeAssembler,
            builtin::FastNewObject,
            TNode_Object::new_Context(context),
            TypedCodeAssemblerVariable_Object::value(&raw const constructor),
            new_target,
        );
        InterpreterAssembler::StoreRegisterPairAtOperandIndex(
            this as *mut InterpreterAssembler,
            TNode_Object::new_ReadOnly_True(CodeStubAssembler::TrueConstant(this as *mut CodeStubAssembler)),
            instance,
            2,
        );
        InterpreterAssembler::Dispatch(this as *mut InterpreterAssembler);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut found_something_else);
        // Not a base ctor (or bailed out).
        InterpreterAssembler::StoreRegisterPairAtOperandIndex(
            this as *mut InterpreterAssembler,
            TNode_Object::new_ReadOnly_False(CodeStubAssembler::FalseConstant(this as *mut CodeStubAssembler)),
            TypedCodeAssemblerVariable_Object::value(&raw const constructor),
            2,
        );
        InterpreterAssembler::Dispatch(this as *mut InterpreterAssembler);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { InterpreterAssembler::dtor(this as *mut InterpreterAssembler); }
}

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
    }

    pub unsafe fn Generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        let mut assembler = rt::room!(Self);
        Self::ctor(&raw mut assembler, state, bytecode::kDebugger, scale);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"Debugger".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            3254,
        );
        Self::GenerateImpl(&raw mut assembler);
    }

    pub unsafe fn GenerateImpl(this: *mut Self) {
        let context = InterpreterAssembler::GetContext(this as *mut InterpreterAssembler);
        let result = CodeAssembler::CallRuntime_Object(
            this as *mut CodeAssembler,
            Runtime::kHandleDebuggerStatement,
            TNode_Object::new_Context(context),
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
        let mut assembler = rt::room!(Self);
        Self::ctor(&raw mut assembler, state, bytecode::kDebugBreak0, scale);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"DebugBreak0".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            3276,
        );
        Self::GenerateImpl(&raw mut assembler);
    }

    pub unsafe fn GenerateImpl(this: *mut Self) {
        let context = InterpreterAssembler::GetContext(this as *mut InterpreterAssembler);
        let accumulator = InterpreterAssembler::GetAccumulator(this as *mut InterpreterAssembler);
        let result_pair = CodeAssembler::CallRuntime_PairT_Object_Smi_TNode_Object(
            this as *mut CodeAssembler,
            Runtime::kDebugBreakOnBytecode,
            TNode_Object::new_Context(context),
            accumulator,
        );
        let return_value = CodeAssembler::Projection_0_Object_Smi(this as *mut CodeAssembler, result_pair);
        let original_bytecode = CodeStubAssembler::SmiUntag(
            this as *mut CodeStubAssembler,
            CodeAssembler::Projection_1_Object_Smi(this as *mut CodeAssembler, result_pair),
        );
        InterpreterAssembler::SetAccumulator(this as *mut InterpreterAssembler, return_value);
        InterpreterAssembler::DispatchToBytecodeWithOptionalStarLookahead(
            this as *mut InterpreterAssembler,
            TNode_WordT::new_IntPtrT(original_bytecode),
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
        let mut assembler = rt::room!(Self);
        Self::ctor(&raw mut assembler, state, bytecode::kDebugBreak1, scale);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"DebugBreak1".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            3276,
        );
        Self::GenerateImpl(&raw mut assembler);
    }

    pub unsafe fn GenerateImpl(this: *mut Self) {
        let context = InterpreterAssembler::GetContext(this as *mut InterpreterAssembler);
        let accumulator = InterpreterAssembler::GetAccumulator(this as *mut InterpreterAssembler);
        let result_pair = CodeAssembler::CallRuntime_PairT_Object_Smi_TNode_Object(
            this as *mut CodeAssembler,
            Runtime::kDebugBreakOnBytecode,
            TNode_Object::new_Context(context),
            accumulator,
        );
        let return_value = CodeAssembler::Projection_0_Object_Smi(this as *mut CodeAssembler, result_pair);
        let original_bytecode = CodeStubAssembler::SmiUntag(
            this as *mut CodeStubAssembler,
            CodeAssembler::Projection_1_Object_Smi(this as *mut CodeAssembler, result_pair),
        );
        InterpreterAssembler::SetAccumulator(this as *mut InterpreterAssembler, return_value);
        InterpreterAssembler::DispatchToBytecodeWithOptionalStarLookahead(
            this as *mut InterpreterAssembler,
            TNode_WordT::new_IntPtrT(original_bytecode),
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
        let mut assembler = rt::room!(Self);
        Self::ctor(&raw mut assembler, state, bytecode::kDebugBreak2, scale);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"DebugBreak2".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            3276,
        );
        Self::GenerateImpl(&raw mut assembler);
    }

    pub unsafe fn GenerateImpl(this: *mut Self) {
        let context = InterpreterAssembler::GetContext(this as *mut InterpreterAssembler);
        let accumulator = InterpreterAssembler::GetAccumulator(this as *mut InterpreterAssembler);
        let result_pair = CodeAssembler::CallRuntime_PairT_Object_Smi_TNode_Object(
            this as *mut CodeAssembler,
            Runtime::kDebugBreakOnBytecode,
            TNode_Object::new_Context(context),
            accumulator,
        );
        let return_value = CodeAssembler::Projection_0_Object_Smi(this as *mut CodeAssembler, result_pair);
        let original_bytecode = CodeStubAssembler::SmiUntag(
            this as *mut CodeStubAssembler,
            CodeAssembler::Projection_1_Object_Smi(this as *mut CodeAssembler, result_pair),
        );
        InterpreterAssembler::SetAccumulator(this as *mut InterpreterAssembler, return_value);
        InterpreterAssembler::DispatchToBytecodeWithOptionalStarLookahead(
            this as *mut InterpreterAssembler,
            TNode_WordT::new_IntPtrT(original_bytecode),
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
        let mut assembler = rt::room!(Self);
        Self::ctor(&raw mut assembler, state, bytecode::kDebugBreak3, scale);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"DebugBreak3".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            3276,
        );
        Self::GenerateImpl(&raw mut assembler);
    }

    pub unsafe fn GenerateImpl(this: *mut Self) {
        let context = InterpreterAssembler::GetContext(this as *mut InterpreterAssembler);
        let accumulator = InterpreterAssembler::GetAccumulator(this as *mut InterpreterAssembler);
        let result_pair = CodeAssembler::CallRuntime_PairT_Object_Smi_TNode_Object(
            this as *mut CodeAssembler,
            Runtime::kDebugBreakOnBytecode,
            TNode_Object::new_Context(context),
            accumulator,
        );
        let return_value = CodeAssembler::Projection_0_Object_Smi(this as *mut CodeAssembler, result_pair);
        let original_bytecode = CodeStubAssembler::SmiUntag(
            this as *mut CodeStubAssembler,
            CodeAssembler::Projection_1_Object_Smi(this as *mut CodeAssembler, result_pair),
        );
        InterpreterAssembler::SetAccumulator(this as *mut InterpreterAssembler, return_value);
        InterpreterAssembler::DispatchToBytecodeWithOptionalStarLookahead(
            this as *mut InterpreterAssembler,
            TNode_WordT::new_IntPtrT(original_bytecode),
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
        let mut assembler = rt::room!(Self);
        Self::ctor(&raw mut assembler, state, bytecode::kDebugBreak4, scale);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"DebugBreak4".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            3276,
        );
        Self::GenerateImpl(&raw mut assembler);
    }

    pub unsafe fn GenerateImpl(this: *mut Self) {
        let context = InterpreterAssembler::GetContext(this as *mut InterpreterAssembler);
        let accumulator = InterpreterAssembler::GetAccumulator(this as *mut InterpreterAssembler);
        let result_pair = CodeAssembler::CallRuntime_PairT_Object_Smi_TNode_Object(
            this as *mut CodeAssembler,
            Runtime::kDebugBreakOnBytecode,
            TNode_Object::new_Context(context),
            accumulator,
        );
        let return_value = CodeAssembler::Projection_0_Object_Smi(this as *mut CodeAssembler, result_pair);
        let original_bytecode = CodeStubAssembler::SmiUntag(
            this as *mut CodeStubAssembler,
            CodeAssembler::Projection_1_Object_Smi(this as *mut CodeAssembler, result_pair),
        );
        InterpreterAssembler::SetAccumulator(this as *mut InterpreterAssembler, return_value);
        InterpreterAssembler::DispatchToBytecodeWithOptionalStarLookahead(
            this as *mut InterpreterAssembler,
            TNode_WordT::new_IntPtrT(original_bytecode),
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
        let mut assembler = rt::room!(Self);
        Self::ctor(&raw mut assembler, state, bytecode::kDebugBreak5, scale);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"DebugBreak5".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            3276,
        );
        Self::GenerateImpl(&raw mut assembler);
    }

    pub unsafe fn GenerateImpl(this: *mut Self) {
        let context = InterpreterAssembler::GetContext(this as *mut InterpreterAssembler);
        let accumulator = InterpreterAssembler::GetAccumulator(this as *mut InterpreterAssembler);
        let result_pair = CodeAssembler::CallRuntime_PairT_Object_Smi_TNode_Object(
            this as *mut CodeAssembler,
            Runtime::kDebugBreakOnBytecode,
            TNode_Object::new_Context(context),
            accumulator,
        );
        let return_value = CodeAssembler::Projection_0_Object_Smi(this as *mut CodeAssembler, result_pair);
        let original_bytecode = CodeStubAssembler::SmiUntag(
            this as *mut CodeStubAssembler,
            CodeAssembler::Projection_1_Object_Smi(this as *mut CodeAssembler, result_pair),
        );
        InterpreterAssembler::SetAccumulator(this as *mut InterpreterAssembler, return_value);
        InterpreterAssembler::DispatchToBytecodeWithOptionalStarLookahead(
            this as *mut InterpreterAssembler,
            TNode_WordT::new_IntPtrT(original_bytecode),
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
        let mut assembler = rt::room!(Self);
        Self::ctor(&raw mut assembler, state, bytecode::kDebugBreak6, scale);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"DebugBreak6".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            3276,
        );
        Self::GenerateImpl(&raw mut assembler);
    }

    pub unsafe fn GenerateImpl(this: *mut Self) {
        let context = InterpreterAssembler::GetContext(this as *mut InterpreterAssembler);
        let accumulator = InterpreterAssembler::GetAccumulator(this as *mut InterpreterAssembler);
        let result_pair = CodeAssembler::CallRuntime_PairT_Object_Smi_TNode_Object(
            this as *mut CodeAssembler,
            Runtime::kDebugBreakOnBytecode,
            TNode_Object::new_Context(context),
            accumulator,
        );
        let return_value = CodeAssembler::Projection_0_Object_Smi(this as *mut CodeAssembler, result_pair);
        let original_bytecode = CodeStubAssembler::SmiUntag(
            this as *mut CodeStubAssembler,
            CodeAssembler::Projection_1_Object_Smi(this as *mut CodeAssembler, result_pair),
        );
        InterpreterAssembler::SetAccumulator(this as *mut InterpreterAssembler, return_value);
        InterpreterAssembler::DispatchToBytecodeWithOptionalStarLookahead(
            this as *mut InterpreterAssembler,
            TNode_WordT::new_IntPtrT(original_bytecode),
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
        let mut assembler = rt::room!(Self);
        Self::ctor(&raw mut assembler, state, bytecode::kDebugBreakExtraWide, scale);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"DebugBreakExtraWide".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            3276,
        );
        Self::GenerateImpl(&raw mut assembler);
    }

    pub unsafe fn GenerateImpl(this: *mut Self) {
        let context = InterpreterAssembler::GetContext(this as *mut InterpreterAssembler);
        let accumulator = InterpreterAssembler::GetAccumulator(this as *mut InterpreterAssembler);
        let result_pair = CodeAssembler::CallRuntime_PairT_Object_Smi_TNode_Object(
            this as *mut CodeAssembler,
            Runtime::kDebugBreakOnBytecode,
            TNode_Object::new_Context(context),
            accumulator,
        );
        let return_value = CodeAssembler::Projection_0_Object_Smi(this as *mut CodeAssembler, result_pair);
        let original_bytecode = CodeStubAssembler::SmiUntag(
            this as *mut CodeStubAssembler,
            CodeAssembler::Projection_1_Object_Smi(this as *mut CodeAssembler, result_pair),
        );
        InterpreterAssembler::SetAccumulator(this as *mut InterpreterAssembler, return_value);
        InterpreterAssembler::DispatchToBytecodeWithOptionalStarLookahead(
            this as *mut InterpreterAssembler,
            TNode_WordT::new_IntPtrT(original_bytecode),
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
        let mut assembler = rt::room!(Self);
        Self::ctor(&raw mut assembler, state, bytecode::kDebugBreakWide, scale);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"DebugBreakWide".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            3276,
        );
        Self::GenerateImpl(&raw mut assembler);
    }

    pub unsafe fn GenerateImpl(this: *mut Self) {
        let context = InterpreterAssembler::GetContext(this as *mut InterpreterAssembler);
        let accumulator = InterpreterAssembler::GetAccumulator(this as *mut InterpreterAssembler);
        let result_pair = CodeAssembler::CallRuntime_PairT_Object_Smi_TNode_Object(
            this as *mut CodeAssembler,
            Runtime::kDebugBreakOnBytecode,
            TNode_Object::new_Context(context),
            accumulator,
        );
        let return_value = CodeAssembler::Projection_0_Object_Smi(this as *mut CodeAssembler, result_pair);
        let original_bytecode = CodeStubAssembler::SmiUntag(
            this as *mut CodeStubAssembler,
            CodeAssembler::Projection_1_Object_Smi(this as *mut CodeAssembler, result_pair),
        );
        InterpreterAssembler::SetAccumulator(this as *mut InterpreterAssembler, return_value);
        InterpreterAssembler::DispatchToBytecodeWithOptionalStarLookahead(
            this as *mut InterpreterAssembler,
            TNode_WordT::new_IntPtrT(original_bytecode),
        );
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { InterpreterAssembler::dtor(this as *mut InterpreterAssembler); }
}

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
        let mut assembler = rt::room!(Self);
        Self::ctor(&raw mut assembler, state, bytecode::kIncBlockCounter, scale);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"IncBlockCounter".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            3283,
        );
        Self::GenerateImpl(&raw mut assembler);
    }

    pub unsafe fn GenerateImpl(this: *mut Self) {
        let closure = InterpreterAssembler::LoadFunctionClosure(this as *mut InterpreterAssembler);
        let coverage_array_slot =
            InterpreterAssembler::BytecodeOperandCoverageSlotSmi(this as *mut InterpreterAssembler, 0);
        let context = InterpreterAssembler::GetContext(this as *mut InterpreterAssembler);
        CodeAssembler::CallBuiltin_Object_59a3(
            this as *mut CodeAssembler,
            builtin::IncBlockCounter,
            TNode_Object::new_Context(context),
            closure,
            coverage_array_slot,
        );
        InterpreterAssembler::Dispatch(this as *mut InterpreterAssembler);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::ctor(this as *mut InterpreterAssembler, state, bytecode, scale);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { InterpreterAssembler::dtor(this as *mut InterpreterAssembler); }
}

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
    }

    pub unsafe fn Generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        let mut assembler = rt::room!(Self);
        Self::ctor(&raw mut assembler, state, bytecode::kForInEnumerate, scale);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"ForInEnumerate".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            3298,
        );
        Self::GenerateImpl(&raw mut assembler);
    }

    pub unsafe fn GenerateImpl(this: *mut Self) {
        let receiver =
            CodeAssembler_CheckedNode_Object_1::to_TNode_JSReceiver_JSReceiver(&mut CodeAssembler::Cast_Object(
                this as *mut CodeAssembler,
                InterpreterAssembler::LoadRegisterAtOperandIndex(this as *mut InterpreterAssembler, 0),
                rt::EMPTY.as_ptr(),
            ));
        let context = InterpreterAssembler::GetContext(this as *mut InterpreterAssembler);
        let mut if_empty = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(&raw mut if_empty, this as *mut CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _if_empty = rt::guard(&raw mut if_empty);
        let mut if_runtime = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(&raw mut if_runtime, this as *mut CodeAssembler, CodeAssemblerLabel::kDeferred);
        let _if_runtime = rt::guard(&raw mut if_runtime);
        let receiver_map = CodeStubAssembler::CheckEnumCache(
            this as *mut CodeStubAssembler,
            receiver,
            &raw mut if_empty,
            &raw mut if_runtime,
        );
        InterpreterAssembler::SetAccumulator(this as *mut InterpreterAssembler, TNode_Object::new_Map(receiver_map));
        InterpreterAssembler::Dispatch(this as *mut InterpreterAssembler);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut if_empty);
        let result = TNode_FixedArray::new_ReadOnly_FixedArray(CodeStubAssembler::EmptyFixedArrayConstant(
            this as *mut CodeStubAssembler,
        ));
        InterpreterAssembler::SetAccumulator(this as *mut InterpreterAssembler, TNode_Object::new_FixedArray(result));
        InterpreterAssembler::Dispatch(this as *mut InterpreterAssembler);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut if_runtime);
        let result = CodeAssembler::CallRuntime_Object_TNode_JSReceiver(
            this as *mut CodeAssembler,
            Runtime::kForInEnumerate,
            TNode_Object::new_Context(context),
            receiver,
        );
        InterpreterAssembler::SetAccumulator(this as *mut InterpreterAssembler, result);
        InterpreterAssembler::Dispatch(this as *mut InterpreterAssembler);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { InterpreterAssembler::dtor(this as *mut InterpreterAssembler); }
}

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
    }

    pub unsafe fn Generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        let mut assembler = rt::room!(Self);
        Self::ctor(&raw mut assembler, state, bytecode::kForInPrepare, scale);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"ForInPrepare".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            3331,
        );
        Self::GenerateImpl(&raw mut assembler);
    }

    pub unsafe fn GenerateImpl(this: *mut Self) {
        // The {enumerator} is either a Map, a FixedArray, or a ForInEnumeratorHolder.
        let enumerator =
            CodeAssembler_CheckedNode_Object_1::to_TNode_HeapObject_HeapObject(&mut CodeAssembler::Cast_Object(
                this as *mut CodeAssembler,
                InterpreterAssembler::GetAccumulator(this as *mut InterpreterAssembler),
                rt::EMPTY.as_ptr(),
            ));
        let vector_index = InterpreterAssembler::BytecodeOperandFeedbackSlot(this as *mut InterpreterAssembler, 1);
        let maybe_feedback_vector = InterpreterAssembler::LoadFeedbackVector(this as *mut InterpreterAssembler);
        let cache_type = enumerator;
        let mut cache_array = TNode_51b6::new();
        let mut cache_length = TNode_Smi::new();
        CodeStubAssembler::ForInPrepare(
            this as *mut CodeStubAssembler,
            enumerator,
            vector_index,
            TNode_HeapObject::new_Union_FeedbackVector_Undefined(maybe_feedback_vector),
            &raw mut cache_array,
            &raw mut cache_length,
            update_feedback_mode::kOptionalFeedback,
        );
        InterpreterAssembler::ClobberAccumulator(
            this as *mut InterpreterAssembler,
            TNode_Object::new_Smi(CodeAssembler::SmiConstant(this as *mut CodeAssembler, 0)),
        );
        InterpreterAssembler::StoreRegisterTripleAtOperandIndex(
            this as *mut InterpreterAssembler,
            TNode_Object::new_HeapObject(cache_type),
            TNode_Object::new_0613(cache_array),
            TNode_Object::new_Smi(cache_length),
            0,
        );
        InterpreterAssembler::Dispatch(this as *mut InterpreterAssembler);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { InterpreterAssembler::dtor(this as *mut InterpreterAssembler); }
}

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
    }

    pub unsafe fn Generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        let mut assembler = rt::room!(Self);
        Self::ctor(&raw mut assembler, state, bytecode::kForInNext, scale);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"ForInNext".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            3353,
        );
        Self::GenerateImpl(&raw mut assembler);
    }

    pub unsafe fn GenerateImpl(this: *mut Self) {
        let receiver =
            CodeAssembler_CheckedNode_Object_1::to_TNode_JSAnyNotSmi_JSAnyNotSmi(&mut CodeAssembler::Cast_Object(
                this as *mut CodeAssembler,
                InterpreterAssembler::LoadRegisterAtOperandIndex(this as *mut InterpreterAssembler, 0),
                rt::EMPTY.as_ptr(),
            ));
        let index = CodeAssembler_CheckedNode_Object_1::to_TNode_Smi_Smi(&mut CodeAssembler::Cast_Object(
            this as *mut CodeAssembler,
            InterpreterAssembler::LoadRegisterAtOperandIndex(this as *mut InterpreterAssembler, 1),
            rt::EMPTY.as_ptr(),
        ));
        let mut cache_type = TNode_Object::new();
        let mut cache_array = TNode_Object::new();
        let mut t_2: pair_TNode_Object_TNode_Object =
            InterpreterAssembler::LoadRegisterPairAtOperandIndex(this as *mut InterpreterAssembler, 2);
        tuple_TNode_Object_ref_0e94::op_assign_TNode_Object_TNode_Object_0(
            &mut tie_TNode_Object_TNode_Object(&raw mut cache_type, &raw mut cache_array),
            &raw mut t_2,
        );
        let vector_index = InterpreterAssembler::BytecodeOperandFeedbackSlot(this as *mut InterpreterAssembler, 3);
        let maybe_feedback_vector = InterpreterAssembler::LoadFeedbackVector(this as *mut InterpreterAssembler);
        // Check if the expected map still matches that of the {receiver}. If so,
        // {cache_array} is the enum cache keys FixedArray.
        let mut if_fast_enum_cache = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut if_fast_enum_cache,
            this as *mut CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_fast_enum_cache = rt::guard(&raw mut if_fast_enum_cache);
        let mut if_not_fast_enum_cache = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut if_not_fast_enum_cache,
            this as *mut CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_not_fast_enum_cache = rt::guard(&raw mut if_not_fast_enum_cache);
        let receiver_map =
            CodeStubAssembler::LoadMap(this as *mut CodeStubAssembler, TNode_HeapObject::new_JSAnyNotSmi(receiver));
        CodeAssembler::Branch_TNode_IntegralT(
            this as *mut CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeStubAssembler::TaggedEqual(
                this as *mut CodeStubAssembler,
                TNode_0ae0::new_Map(receiver_map),
                TNode_0ae0::new_Object(cache_type),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_f5d29.p() }),
            )),
            &raw mut if_fast_enum_cache,
            &raw mut if_not_fast_enum_cache,
            branch_hint::kNone,
        );
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut if_fast_enum_cache);
        InterpreterAssembler::SetAccumulator(
            this as *mut InterpreterAssembler,
            CodeStubAssembler::LoadFixedArrayElement_Smi(
                this as *mut CodeStubAssembler,
                CodeAssembler_CheckedNode_Object_1::to_TNode_FixedArray_FixedArray(&mut CodeAssembler::Cast_Object(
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
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut if_not_fast_enum_cache);
        {
            let mut var_key = rt::room!(TypedCodeAssemblerVariable_JSAny);
            TypedCodeAssemblerVariable_JSAny::ctor(&raw mut var_key, this as *mut CodeAssembler);
            let _var_key = rt::guard(&raw mut var_key);
            let mut if_holder = rt::room!(CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(&raw mut if_holder, this as *mut CodeAssembler, CodeAssemblerLabel::kNonDeferred);
            let _if_holder = rt::guard(&raw mut if_holder);
            let mut if_fixed_array = rt::room!(CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                &raw mut if_fixed_array,
                this as *mut CodeAssembler,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _if_fixed_array = rt::guard(&raw mut if_fixed_array);
            let mut if_slow = rt::room!(CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(&raw mut if_slow, this as *mut CodeAssembler, CodeAssemblerLabel::kDeferred);
            let _if_slow = rt::guard(&raw mut if_slow);
            let instance_type =
                CodeStubAssembler::LoadInstanceType(
                    this as *mut CodeStubAssembler,
                    CodeAssembler_CheckedNode_Object_1::to_TNode_HeapObject_HeapObject(
                        &mut CodeAssembler::Cast_Object(this as *mut CodeAssembler, cache_array, rt::EMPTY.as_ptr()),
                    ),
                );
            CodeAssembler::Branch_TNode_IntegralT(
                this as *mut CodeAssembler,
                TNode_IntegralT::new_BoolT(CodeStubAssembler::InstanceTypeEqual(
                    this as *mut CodeStubAssembler,
                    TNode_Int32T::new_Uint16T(instance_type),
                    FOR_IN_ENUMERATOR_HOLDER_TYPE as i32,
                )),
                &raw mut if_holder,
                &raw mut if_fixed_array,
                branch_hint::kNone,
            );
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut if_holder);
            {
                let holder = CodeAssembler_CheckedNode_Object_1::to_TNode_ForInEnumeratorHolder_ForInEnumeratorHolder(
                    &mut CodeAssembler::Cast_Object(this as *mut CodeAssembler, cache_array, rt::EMPTY.as_ptr()),
                );
                let elements_length = CodeStubAssembler::LoadObjectField_Smi(
                    this as *mut CodeStubAssembler,
                    TNode_HeapObject::new_ForInEnumeratorHolder(holder),
                    ObjectTraits_ForInEnumeratorHolder::kElementsLengthOffset,
                );
                let mut if_elements = rt::room!(CodeAssemblerLabel);
                CodeAssemblerLabel::ctor(
                    &raw mut if_elements,
                    this as *mut CodeAssembler,
                    CodeAssemblerLabel::kNonDeferred,
                );
                let _if_elements = rt::guard(&raw mut if_elements);
                let mut if_named = rt::room!(CodeAssemblerLabel);
                CodeAssemblerLabel::ctor(
                    &raw mut if_named,
                    this as *mut CodeAssembler,
                    CodeAssemblerLabel::kNonDeferred,
                );
                let _if_named = rt::guard(&raw mut if_named);
                let mut check_validity = rt::room!(CodeAssemblerLabel);
                CodeAssemblerLabel::ctor(
                    &raw mut check_validity,
                    this as *mut CodeAssembler,
                    CodeAssemblerLabel::kNonDeferred,
                );
                let _check_validity = rt::guard(&raw mut check_validity);
                CodeAssembler::Branch_TNode_IntegralT(
                    this as *mut CodeAssembler,
                    TNode_IntegralT::new_BoolT(CodeStubAssembler::SmiLessThan(
                        this as *mut CodeStubAssembler,
                        index,
                        elements_length,
                    )),
                    &raw mut if_elements,
                    &raw mut if_named,
                    branch_hint::kNone,
                );
                CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut if_elements);
                TypedCodeAssemblerVariable_JSAny::op_assign(
                    &raw mut var_key,
                    TNode_JSAny::new_String_(CodeStubAssembler::NumberToString(
                        this as *mut CodeStubAssembler,
                        TNode_Number::new_Smi(index),
                    )),
                );
                CodeAssembler::Goto(this as *mut CodeAssembler, &raw mut check_validity);
                CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut if_named);
                let named_keys = CodeStubAssembler::LoadObjectField_FixedArray(
                    this as *mut CodeStubAssembler,
                    TNode_HeapObject::new_ForInEnumeratorHolder(holder),
                    ObjectTraits_ForInEnumeratorHolder::kNamedKeysOffset,
                );
                let named_index = CodeStubAssembler::SmiSub(this as *mut CodeStubAssembler, index, elements_length);
                TypedCodeAssemblerVariable_JSAny::op_assign(
                    &raw mut var_key,
                    CodeAssembler_CheckedNode_Object_1::to_TNode_JSAny_JSAny(&mut CodeAssembler::Cast_Object(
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
                CodeAssembler::Goto(this as *mut CodeAssembler, &raw mut check_validity);
                CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut check_validity);
                {
                    let mut if_holder_valid = rt::room!(CodeAssemblerLabel);
                    CodeAssemblerLabel::ctor(
                        &raw mut if_holder_valid,
                        this as *mut CodeAssembler,
                        CodeAssemblerLabel::kNonDeferred,
                    );
                    let _if_holder_valid = rt::guard(&raw mut if_holder_valid);
                    CodeAssembler::Branch_TNode_IntegralT(
                        this as *mut CodeAssembler,
                        TNode_IntegralT::new_BoolT(CodeStubAssembler::CheckHolderValidity(
                            this as *mut CodeStubAssembler,
                            TNode_HeapObject::new_JSAnyNotSmi(receiver),
                            holder,
                        )),
                        &raw mut if_holder_valid,
                        &raw mut if_slow,
                        branch_hint::kNone,
                    );
                    CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut if_holder_valid);
                    // Record feedback in case the FeedbackVector was lazily allocated
                    // inside the loop (after ForInPrepare). This avoids a deopt on OSR
                    // or subsequent optimization, because Maglev assumes
                    // kEnumCacheKeys/kEnumCacheKeysAndIndices when feedback is missing
                    // (kNone). UpdateFeedback only writes to the slot if the feedback
                    // value actually changes.
                    CodeStubAssembler::UpdateFeedback_TNode_HeapObject(
                        this as *mut CodeStubAssembler,
                        CodeAssembler::SmiConstant_ForInFeedback(
                            this as *mut CodeAssembler,
                            for_in_feedback::kEnumeratorHolder,
                        ),
                        TNode_HeapObject::new_Union_FeedbackVector_Undefined(maybe_feedback_vector),
                        vector_index,
                        update_feedback_mode::kOptionalFeedback,
                    );
                    InterpreterAssembler::SetAccumulator(
                        this as *mut InterpreterAssembler,
                        TNode_Object::new_JSAny(TypedCodeAssemblerVariable_JSAny::value(&raw const var_key)),
                    );
                    InterpreterAssembler::Dispatch(this as *mut InterpreterAssembler);
                }
            }
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut if_fixed_array);
            TypedCodeAssemblerVariable_JSAny::op_assign(
                &raw mut var_key,
                CodeAssembler_CheckedNode_Object_1::to_TNode_JSAny_JSAny(&mut CodeAssembler::Cast_Object(
                    this as *mut CodeAssembler,
                    CodeStubAssembler::LoadFixedArrayElement_Smi(
                        this as *mut CodeStubAssembler,
                        CodeAssembler_CheckedNode_Object_1::to_TNode_FixedArray_FixedArray(
                            &mut CodeAssembler::Cast_Object(
                                this as *mut CodeAssembler,
                                cache_array,
                                rt::EMPTY.as_ptr(),
                            ),
                        ),
                        index,
                        0,
                        check_bounds::kAlways,
                    ),
                    rt::EMPTY.as_ptr(),
                )),
            );
            CodeAssembler::Goto(this as *mut CodeAssembler, &raw mut if_slow);
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut if_slow);
            let result = TNode_Object::new_JSAny(TorqueGeneratedExportedMacrosAssembler::ForInNextSlow(
                &raw mut (*this).base.base.base_TorqueGeneratedExportedMacrosAssembler,
                InterpreterAssembler::GetContext(this as *mut InterpreterAssembler),
                vector_index,
                TNode_741b::new_JSAnyNotSmi(receiver),
                TypedCodeAssemblerVariable_JSAny::value(&raw const var_key),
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
    }

    pub unsafe fn Generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        let mut assembler = rt::room!(Self);
        Self::ctor(&raw mut assembler, state, bytecode::kForInStep, scale);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"ForInStep".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            3454,
        );
        Self::GenerateImpl(&raw mut assembler);
    }

    pub unsafe fn GenerateImpl(this: *mut Self) {
        let index = CodeAssembler_CheckedNode_Object_1::to_TNode_Smi_Smi(&mut CodeAssembler::Cast_Object(
            this as *mut CodeAssembler,
            InterpreterAssembler::LoadRegisterAtOperandIndex(this as *mut InterpreterAssembler, 0),
            rt::EMPTY.as_ptr(),
        ));
        let one = CodeAssembler::SmiConstant(this as *mut CodeAssembler, 1);
        let result = CodeStubAssembler::SmiAdd(this as *mut CodeStubAssembler, index, one);
        InterpreterAssembler::StoreRegisterAtOperandIndex(
            this as *mut InterpreterAssembler,
            TNode_Object::new_Smi(result),
            0,
        );
        InterpreterAssembler::Dispatch(this as *mut InterpreterAssembler);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { InterpreterAssembler::dtor(this as *mut InterpreterAssembler); }
}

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
    }

    pub unsafe fn Generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        let mut assembler = rt::room!(Self);
        Self::ctor(&raw mut assembler, state, bytecode::kForOfNext, scale);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"ForOfNext".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            3465,
        );
        Self::GenerateImpl(&raw mut assembler);
    }

    pub unsafe fn GenerateImpl(this: *mut Self) {
        let object = InterpreterAssembler::LoadRegisterAtOperandIndex(this as *mut InterpreterAssembler, 0);
        let next = InterpreterAssembler::LoadRegisterAtOperandIndex(this as *mut InterpreterAssembler, 1);
        let context = InterpreterAssembler::GetContext(this as *mut InterpreterAssembler);
        let feedback_vector = InterpreterAssembler::LoadFeedbackVector(this as *mut InterpreterAssembler);
        let call_slot = InterpreterAssembler::BytecodeOperandFeedbackSlot(this as *mut InterpreterAssembler, 2);
        InterpreterAssembler::SetAccumulator(
            this as *mut InterpreterAssembler,
            TNode_Object::new_3cff(CodeStubAssembler::ForOfNextHelper(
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
        let mut assembler = rt::room!(Self);
        Self::ctor(&raw mut assembler, state, bytecode::kGetIterator, scale);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"GetIterator".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            3483,
        );
        Self::GenerateImpl(&raw mut assembler);
    }

    pub unsafe fn GenerateImpl(this: *mut Self) {
        let receiver = InterpreterAssembler::LoadRegisterAtOperandIndex(this as *mut InterpreterAssembler, 0);
        let context = InterpreterAssembler::GetContext(this as *mut InterpreterAssembler);
        let feedback_vector = TNode_HeapObject::new_Union_FeedbackVector_Undefined(
            InterpreterAssembler::LoadFeedbackVector(this as *mut InterpreterAssembler),
        );
        let load_slot =
            InterpreterAssembler::BytecodeOperandFeedbackSlotTaggedIndex(this as *mut InterpreterAssembler, 1);
        let call_slot =
            InterpreterAssembler::BytecodeOperandFeedbackSlotTaggedIndex(this as *mut InterpreterAssembler, 2);
        let iterator = CodeAssembler::CallBuiltin_Object_505e(
            this as *mut CodeAssembler,
            builtin::GetIteratorWithFeedback,
            TNode_Object::new_Context(context),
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
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { InterpreterAssembler::dtor(this as *mut InterpreterAssembler); }
}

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
    }

    pub unsafe fn Generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        let mut assembler = rt::room!(Self);
        Self::ctor(&raw mut assembler, state, bytecode::kArrayDestructure, scale);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"ArrayDestructure".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            3501,
        );
        Self::GenerateImpl(&raw mut assembler);
    }

    pub unsafe fn GenerateImpl(this: *mut Self) {
        let receiver = InterpreterAssembler::GetAccumulator(this as *mut InterpreterAssembler);
        let context = InterpreterAssembler::GetContext(this as *mut InterpreterAssembler);
        let outputs = InterpreterAssembler::GetRegisterListAtOperandIndex(this as *mut InterpreterAssembler, 0);
        CodeAssembler::CallBuiltin_Object_1cba(
            this as *mut CodeAssembler,
            builtin::ArrayDestructure,
            TNode_Object::new_Context(context),
            receiver,
            outputs.reg_count(),
            outputs.base_reg_location(),
        );
        InterpreterAssembler::ClobberAccumulator(
            this as *mut InterpreterAssembler,
            TNode_Object::new_ReadOnly_Undefined(CodeStubAssembler::UndefinedConstant(this as *mut CodeStubAssembler)),
        );
        InterpreterAssembler::Dispatch(this as *mut InterpreterAssembler);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { InterpreterAssembler::dtor(this as *mut InterpreterAssembler); }
}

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
        let mut assembler = rt::room!(Self);
        Self::ctor(&raw mut assembler, state, bytecode::kWide, scale);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"Wide".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            3515,
        );
        Self::GenerateImpl(&raw mut assembler);
    }

    pub unsafe fn GenerateImpl(this: *mut Self) {
        InterpreterAssembler::DispatchWide(this as *mut InterpreterAssembler, operand_scale::kDouble);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::ctor(this as *mut InterpreterAssembler, state, bytecode, scale);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { InterpreterAssembler::dtor(this as *mut InterpreterAssembler); }
}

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
    }

    pub unsafe fn Generate(state: *mut CodeAssemblerState, scale: OperandScale) {
        let mut assembler = rt::room!(Self);
        Self::ctor(&raw mut assembler, state, bytecode::kExtraWide, scale);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"ExtraWide".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            3522,
        );
        Self::GenerateImpl(&raw mut assembler);
    }

    pub unsafe fn GenerateImpl(this: *mut Self) {
        InterpreterAssembler::DispatchWide(this as *mut InterpreterAssembler, operand_scale::kQuadruple);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { InterpreterAssembler::dtor(this as *mut InterpreterAssembler); }
}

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
        let mut assembler = rt::room!(Self);
        Self::ctor(&raw mut assembler, state, bytecode::kIllegal, scale);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"Illegal".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            3529,
        );
        Self::GenerateImpl(&raw mut assembler);
    }

    pub unsafe fn GenerateImpl(this: *mut Self) {
        CodeStubAssembler::AbortWithSandboxViolation(this as *mut CodeStubAssembler);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::ctor(this as *mut InterpreterAssembler, state, bytecode, scale);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { InterpreterAssembler::dtor(this as *mut InterpreterAssembler); }
}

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
        let mut assembler = rt::room!(Self);
        Self::ctor(&raw mut assembler, state, bytecode::kSuspendGenerator, scale);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"SuspendGenerator".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            3538,
        );
        Self::GenerateImpl(&raw mut assembler);
    }

    pub unsafe fn GenerateImpl(this: *mut Self) {
        let generator = CodeAssembler_CheckedNode_Object_1::to_TNode_JSGeneratorObject_JSGeneratorObject(
            &mut CodeAssembler::Cast_Object(
                this as *mut CodeAssembler,
                InterpreterAssembler::LoadRegisterAtOperandIndex(this as *mut InterpreterAssembler, 0),
                rt::EMPTY.as_ptr(),
            ),
        );
        let array =
            CodeAssembler_CheckedNode_Object_1::to_TNode_FixedArray_FixedArray(&mut CodeAssembler::Cast_Object(
                this as *mut CodeAssembler,
                CodeStubAssembler::LoadObjectField(
                    this as *mut CodeStubAssembler,
                    TNode_HeapObject::new_JSGeneratorObject(generator),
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
            TNode_HeapObject::new_JSGeneratorObject(generator),
            offset_of!(JSGeneratorObject, context_) as i32,
            TNode_Object::new_Context(context),
        );
        CodeStubAssembler::StoreObjectField(
            this as *mut CodeStubAssembler,
            TNode_HeapObject::new_JSGeneratorObject(generator),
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
            TNode_HeapObject::new_JSGeneratorObject(generator),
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
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { InterpreterAssembler::dtor(this as *mut InterpreterAssembler); }
}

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
        let mut assembler = rt::room!(Self);
        Self::ctor(&raw mut assembler, state, bytecode::kSwitchOnGeneratorState, scale);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"SwitchOnGeneratorState".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            3567,
        );
        Self::GenerateImpl(&raw mut assembler);
    }

    pub unsafe fn GenerateImpl(this: *mut Self) {
        let maybe_generator = InterpreterAssembler::LoadRegisterAtOperandIndex(this as *mut InterpreterAssembler, 0);
        let mut fallthrough = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(&raw mut fallthrough, this as *mut CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _fallthrough = rt::guard(&raw mut fallthrough);
        CodeAssembler::GotoIf(
            this as *mut CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeStubAssembler::TaggedEqual(
                this as *mut CodeStubAssembler,
                TNode_0ae0::new_Object(maybe_generator),
                TNode_0ae0::new_ReadOnly_Undefined(CodeStubAssembler::UndefinedConstant(
                    this as *mut CodeStubAssembler,
                )),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_fa4ca.p() }),
            )),
            &raw mut fallthrough,
            goto_hint::kNone,
        );
        let generator = CodeAssembler_CheckedNode_Object_1::to_TNode_JSGeneratorObject_JSGeneratorObject(
            &mut CodeAssembler::Cast_Object(this as *mut CodeAssembler, maybe_generator, rt::EMPTY.as_ptr()),
        );
        let state = CodeAssembler_CheckedNode_Object_1::to_TNode_Smi_Smi(&mut CodeAssembler::Cast_Object(
            this as *mut CodeAssembler,
            CodeStubAssembler::LoadObjectField(
                this as *mut CodeStubAssembler,
                TNode_HeapObject::new_JSGeneratorObject(generator),
                offset_of!(JSGeneratorObject, continuation_) as i32,
            ),
            rt::EMPTY.as_ptr(),
        ));
        let new_state = CodeAssembler::SmiConstant(this as *mut CodeAssembler, JSGeneratorObject::kGeneratorExecuting);
        CodeStubAssembler::StoreObjectField(
            this as *mut CodeStubAssembler,
            TNode_HeapObject::new_JSGeneratorObject(generator),
            offset_of!(JSGeneratorObject, continuation_) as i32,
            new_state,
        );
        let context = CodeAssembler_CheckedNode_Object_1::to_TNode_Context_Context(&mut CodeAssembler::Cast_Object(
            this as *mut CodeAssembler,
            CodeStubAssembler::LoadObjectField(
                this as *mut CodeStubAssembler,
                TNode_HeapObject::new_JSGeneratorObject(generator),
                offset_of!(JSGeneratorObject, context_) as i32,
            ),
            rt::EMPTY.as_ptr(),
        ));
        InterpreterAssembler::SetContext(this as *mut InterpreterAssembler, context);
        let table_start = InterpreterAssembler::BytecodeOperandConstantPoolIndex(this as *mut InterpreterAssembler, 1);
        let table_length = InterpreterAssembler::BytecodeOperandUImmWord(this as *mut InterpreterAssembler, 2);
        let case_value = CodeStubAssembler::SmiUntag(this as *mut CodeStubAssembler, state);
        CodeStubAssembler::FastCheck(
            this as *mut CodeStubAssembler,
            CodeAssembler::UintPtrLessThan(
                this as *mut CodeAssembler,
                TNode_WordT::new_IntPtrT(case_value),
                TNode_WordT::new_UintPtrT(table_length),
            ),
        );
        let entry = CodeAssembler::IntPtrAdd(
            this as *mut CodeAssembler,
            TNode_WordT::new_UintPtrT(table_start),
            TNode_WordT::new_IntPtrT(case_value),
        );
        let constant_entry = InterpreterAssembler::LoadConstantPoolEntry(this as *mut InterpreterAssembler, entry);
        CodeStubAssembler::FastCheck(
            this as *mut CodeStubAssembler,
            CodeStubAssembler::TaggedIsSmi(
                this as *mut CodeStubAssembler,
                TNode_MaybeObject::new_Object(constant_entry),
            ),
        );
        let relative_jump = CodeStubAssembler::SmiUntag(
            this as *mut CodeStubAssembler,
            CodeAssembler_CheckedNode_Object_1::to_TNode_Smi_Smi(&mut CodeAssembler::Cast_Object(
                this as *mut CodeAssembler,
                constant_entry,
                rt::EMPTY.as_ptr(),
            )),
        );
        InterpreterAssembler::Jump(this as *mut InterpreterAssembler, relative_jump);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut fallthrough);
        InterpreterAssembler::Dispatch(this as *mut InterpreterAssembler);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::ctor(this as *mut InterpreterAssembler, state, bytecode, scale);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { InterpreterAssembler::dtor(this as *mut InterpreterAssembler); }
}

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
        let mut assembler = rt::room!(Self);
        Self::ctor(&raw mut assembler, state, bytecode::kResumeGenerator, scale);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"ResumeGenerator".as_ptr(),
            c"../../src/interpreter/interpreter-generator.cc".as_ptr(),
            3611,
        );
        Self::GenerateImpl(&raw mut assembler);
    }

    pub unsafe fn GenerateImpl(this: *mut Self) {
        let generator = CodeAssembler_CheckedNode_Object_1::to_TNode_JSGeneratorObject_JSGeneratorObject(
            &mut CodeAssembler::Cast_Object(
                this as *mut CodeAssembler,
                InterpreterAssembler::LoadRegisterAtOperandIndex(this as *mut InterpreterAssembler, 0),
                rt::EMPTY.as_ptr(),
            ),
        );
        let registers = InterpreterAssembler::GetRegisterListAtOperandIndex(this as *mut InterpreterAssembler, 1);
        InterpreterAssembler::ImportRegisterFile(
            this as *mut InterpreterAssembler,
            CodeAssembler_CheckedNode_Object_1::to_TNode_FixedArray_FixedArray(&mut CodeAssembler::Cast_Object(
                this as *mut CodeAssembler,
                CodeStubAssembler::LoadObjectField(
                    this as *mut CodeStubAssembler,
                    TNode_HeapObject::new_JSGeneratorObject(generator),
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
                TNode_HeapObject::new_JSGeneratorObject(generator),
                offset_of!(JSGeneratorObject, input_or_debug_pos_) as i32,
            ),
        );
        InterpreterAssembler::Dispatch(this as *mut InterpreterAssembler);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState, bytecode: Bytecode, scale: OperandScale) {
        InterpreterAssembler::ctor(this as *mut InterpreterAssembler, state, bytecode, scale);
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
        _ => rt::fatal!(V8_Fatal, c"unreachable code"),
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
            rt::fatal!(V8_Fatal, c"unreachable code");
        }
    }
}
