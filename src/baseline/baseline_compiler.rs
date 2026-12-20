// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/baseline/baseline-compiler.cc, src/baseline/baseline-compiler.h

use crate::include::v8_internal::KB;
use crate::include::v8_source_location::SourceLocation;
use crate::lib::__bit::bit_ceil::bit_ceil_usize;
use crate::lib::__optional::nullopt_t::nullopt;
use crate::lib::variant::variant_Zone_ptr_AccountingAllocator_ptr;
use crate::src::base::bit_field::{
    BitField_LanguageMode_0_1_u8, BitField_bool_0_1_u8, BitField_bool_1_1_u8, BitField_bool_5_1_u8, BitField_i32_0_5_u8,
};
use crate::src::base::logging::V8_Fatal;
use crate::src::base::numerics::checked_math::{CheckedNumeric_i32, op_mul_CheckedNumeric_i32_i32};
use crate::src::base::numerics::clamped_math::ClampMul_i32_u32;
use crate::src::base::strong_alias::{CodeObjectRequired, StrongAlias_MarkAsIndirectJumpTargetTag_bool};
use crate::src::base::vlq::VLQEncodeUnsigned_allocator_u8;
use crate::src::baseline::baseline_assembler::{BaselineAssembler, baseline_assembler_compression_mode};
use crate::src::baseline::x64::baseline_assembler_x64::BaselineAssembler_ScratchRegisterScope;
use crate::src::baseline::x64::baseline_compiler_x64::kFallbackBuiltinCallJumpModeForBaseline;
use crate::src::builtins::builtins_constructor::ConstructorBuiltins;
use crate::src::codegen::assembler::{AssemblerBase, AssemblerOptions, NewAssemblerBuffer, builtin_call_jump_mode};
use crate::src::codegen::bailout_reason::abort_reason;
use crate::src::codegen::code_desc::CodeDesc;
use crate::src::codegen::external_reference::ExternalReference;
use crate::src::codegen::handler_table::HandlerTable;
use crate::src::codegen::interface_descriptors::{
    CallInterfaceDescriptor, CallTrampolineDescriptor, CallTrampoline_BaselineDescriptor,
    CallTrampoline_Baseline_CompactDescriptor, CallWithSpread_BaselineDescriptor, Compare_BaselineDescriptor,
    ConstructForwardAllArgs_BaselineDescriptor, ConstructWithSpread_BaselineDescriptor, Construct_BaselineDescriptor,
    LoadWithReceiverAndVectorDescriptor, OnStackReplacementDescriptor, StaticCallInterfaceDescriptor_0c3f,
    StaticCallInterfaceDescriptor_0cc7, StaticCallInterfaceDescriptor_0e4a, StaticCallInterfaceDescriptor_131b,
    StaticCallInterfaceDescriptor_1a87, StaticCallInterfaceDescriptor_2533, StaticCallInterfaceDescriptor_32f0,
    StaticCallInterfaceDescriptor_3c23, StaticCallInterfaceDescriptor_3e34, StaticCallInterfaceDescriptor_73c3,
    StaticCallInterfaceDescriptor_796c, StaticCallInterfaceDescriptor_9093, StaticCallInterfaceDescriptor_90a0,
    StaticCallInterfaceDescriptor_9ea0, StaticCallInterfaceDescriptor_ArrayDestructureDescriptor,
    StaticCallInterfaceDescriptor_AsyncFunctionAwaitDescriptor,
    StaticCallInterfaceDescriptor_AsyncFunctionEnterDescriptor,
    StaticCallInterfaceDescriptor_AsyncFunctionRejectDescriptor,
    StaticCallInterfaceDescriptor_AsyncFunctionResolveDescriptor,
    StaticCallInterfaceDescriptor_AsyncGeneratorAwaitDescriptor,
    StaticCallInterfaceDescriptor_AsyncGeneratorRejectDescriptor,
    StaticCallInterfaceDescriptor_AsyncGeneratorResolveDescriptor,
    StaticCallInterfaceDescriptor_BaselineLeaveFrameDescriptor,
    StaticCallInterfaceDescriptor_BinaryOp_BaselineDescriptor, StaticCallInterfaceDescriptor_CallTrampolineDescriptor,
    StaticCallInterfaceDescriptor_CloneObjectBaselineDescriptor,
    StaticCallInterfaceDescriptor_Compare_BaselineDescriptor,
    StaticCallInterfaceDescriptor_Construct_BaselineDescriptor,
    StaticCallInterfaceDescriptor_CopyDataPropertiesDescriptor,
    StaticCallInterfaceDescriptor_CreateGeneratorObjectDescriptor,
    StaticCallInterfaceDescriptor_CreateIterResultObjectDescriptor,
    StaticCallInterfaceDescriptor_CreateRegExpLiteralDescriptor,
    StaticCallInterfaceDescriptor_DefineKeyedOwnBaselineDescriptor,
    StaticCallInterfaceDescriptor_DeletePropertyDescriptor,
    StaticCallInterfaceDescriptor_FastNewClosureBaselineDescriptor,
    StaticCallInterfaceDescriptor_FastNewRestArgumentsDescriptor,
    StaticCallInterfaceDescriptor_FastNewSloppyArgumentsDescriptor,
    StaticCallInterfaceDescriptor_FastNewStrictArgumentsDescriptor,
    StaticCallInterfaceDescriptor_ForInEnumerateDescriptor, StaticCallInterfaceDescriptor_ForInNextDescriptor,
    StaticCallInterfaceDescriptor_ForInPrepareDescriptor, StaticCallInterfaceDescriptor_ForOfNextBaselineDescriptor,
    StaticCallInterfaceDescriptor_GetIteratorBaselineDescriptor,
    StaticCallInterfaceDescriptor_GetTemplateObjectDescriptor, StaticCallInterfaceDescriptor_IncBlockCounterDescriptor,
    StaticCallInterfaceDescriptor_KeyedHasICBaselineDescriptor,
    StaticCallInterfaceDescriptor_KeyedLoadBaselineDescriptor, StaticCallInterfaceDescriptor_LoadBaselineDescriptor,
    StaticCallInterfaceDescriptor_LoadFromContextCellDescriptor,
    StaticCallInterfaceDescriptor_LoadGlobalBaselineDescriptor, StaticCallInterfaceDescriptor_LookupBaselineDescriptor,
    StaticCallInterfaceDescriptor_OnStackReplacementDescriptor, StaticCallInterfaceDescriptor_StoreBaselineDescriptor,
    StaticCallInterfaceDescriptor_StoreGlobalBaselineDescriptor, StaticCallInterfaceDescriptor_ToBooleanDescriptor,
    StaticCallInterfaceDescriptor_ToNameDescriptor, StaticCallInterfaceDescriptor_ToObjectDescriptor,
    StaticCallInterfaceDescriptor_ToStringDescriptor, StaticCallInterfaceDescriptor_UnaryOp_BaselineDescriptor,
    StaticCallInterfaceDescriptor_a0fa, StaticCallInterfaceDescriptor_a9ec, StaticCallInterfaceDescriptor_ab56,
    StaticCallInterfaceDescriptor_b773, StaticCallInterfaceDescriptor_c14f, StaticCallInterfaceDescriptor_c4c6,
    StaticCallInterfaceDescriptor_c91d, StaticCallInterfaceDescriptor_ca09, StaticCallInterfaceDescriptor_d1c3,
    StaticCallInterfaceDescriptor_d798, StaticCallInterfaceDescriptor_d8d1, StaticCallInterfaceDescriptor_dcd0,
    StaticCallInterfaceDescriptor_df21, StaticCallInterfaceDescriptor_dffe, StaticCallInterfaceDescriptor_e559,
    StaticCallInterfaceDescriptor_e73c, StaticCallInterfaceDescriptor_fcdb, StaticCallInterfaceDescriptor_ffb2,
    WriteBarrierDescriptor, stack_argument_order,
};
use crate::src::codegen::label::{Label, Label_Distance};
use crate::src::codegen::register_base::RegisterBase_Register_16;
use crate::src::codegen::x64::assembler_x64::{
    Operand, kEqual, kGreaterThanEqual, kLessThan, kLessThanEqual, kNotEqual, kNotZero, kUnsignedGreaterThan,
    kUnsignedLessThanEqual, kZero,
};
use crate::src::codegen::x64::macro_assembler_x64::MacroAssembler;
use crate::src::codegen::x64::register_x64::{
    Register, kContextRegister, kInterpreterAccumulatorRegister, kJavaScriptCallTargetRegister, kReturnRegister0,
    kReturnRegister1,
};
use crate::src::common::assert_scope::DisallowGarbageCollection;
use crate::src::common::globals::{
    BinaryOperationFeedback, BinaryOperationFeedback_Type, CompareOperationFeedback, CompareOperationFeedback_Type,
    JSParameterCount, add_string_constant_and_internalize_variant, allocation_type, kEmbeddedFeedbackOperandIndex,
    kUnaryEmbeddedFeedbackOperandIndex, language_mode,
};
use crate::src::common::operation::operation;
use crate::src::copies::base::logging::CmpEQImpl_fae9;
use crate::src::copies::base::macros::RoundUp_i32;
use crate::src::copies::lib::__functional::function::__Cr_function_fn_be4d5;
use crate::src::copies::lib::__memory::unique_ptr::{make_unique_Label_ptr_array_0, unique_ptr_AssemblerBuffer};
use crate::src::copies::lib::__optional::optional::{optional_CompareBranchCandidate, optional_DisallowSandboxAccess};
use crate::src::copies::lib::__utility::pair::pair_Register_Register;
use crate::src::copies::lib::__vector::vector::vector_u8;
use crate::src::copies::lib::tuple::{__Cr_tuple_Register_ref_Register_ref_bc214, tie_Register_Register};
use crate::src::execution::isolate::Isolate;
use crate::src::execution::local_isolate::LocalIsolate;
use crate::src::flags::flags::{FlagValues, v8_flags};
use crate::src::gen_::intl_wasm::interface_descriptors::FastNewClosureBaselineDescriptor;
use crate::src::handles::handles::{
    DirectHandle_BytecodeArray, Handle_30dd, Handle_BytecodeArray, Handle_HeapObject, Handle_InterpreterData,
    Handle_Name, Handle_ObjectBoilerplateDescription, Handle_ScopeInfo, Handle_SharedFunctionInfo,
    Handle_TrustedByteArray,
};
use crate::src::handles::maybe_handles::MaybeHandle_Code;
use crate::src::heap::factory::Factory_CodeBuilder;
use crate::src::heap::factory_base::FactoryBase_LocalFactory;
use crate::src::init::v8::{V8, V8_kNoOOMDetails};
use crate::src::interpreter::bytecode_array_iterator::{
    BytecodeArrayIterator, JumpTableTargetOffsets, JumpTableTargetOffsets_iterator,
};
use crate::src::interpreter::bytecode_flags_and_tokens::{TestTypeOfFlags_LiteralFlag, test_type_of_flags_literal_flag};
use crate::src::interpreter::bytecode_register::RegisterList;
use crate::src::interpreter::bytecodes::bytecode;
use crate::src::logging::runtime_call_stats::RuntimeCallStats;
use crate::src::objects::bytecode_array::BytecodeArray;
use crate::src::objects::casting::{
    Cast_HeapObject_Object_Handle, Cast_Name_Object_Handle, Cast_ScopeInfo_Object_Handle,
    Cast_SharedFunctionInfo_Object_Handle, Cast_c983,
};
use crate::src::objects::code_kind::code_kind;
use crate::src::objects::contexts::Context;
use crate::src::objects::feedback_vector::FeedbackVector;
use crate::src::objects::fixed_primitive_array::PrimitiveArrayBase_TrustedByteArray_4388;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::instance_type::{
    BIGINT_TYPE, CONTEXT_CELL_TYPE, FEEDBACK_VECTOR_TYPE, FIRST_JS_RECEIVER_TYPE, FIRST_NONSTRING_TYPE,
    HEAP_NUMBER_TYPE, SYMBOL_TYPE,
};
use crate::src::objects::js_generator::JSGeneratorObject;
use crate::src::objects::map::Map;
use crate::src::objects::shared_function_info::{InterpreterData, SharedFunctionInfo};
use crate::src::objects::smi::Smi;
use crate::src::objects::tagged::{Tagged_BytecodeArray, Tagged_Smi, Tagged_TaggedIndex};
use crate::src::objects::tagged_index::TaggedIndex;
use crate::src::roots::roots::{RootIndex, root_index};
use crate::src::runtime::runtime::{Runtime, Runtime_FunctionId};
use crate::src::sandbox::isolate::IsolateForSandbox;
use crate::src::utils::bit_vector::BitVector;
use crate::src::utils::memcopy::MemCopy;
use crate::src::zone::zone::Zone;
use std::mem::offset_of;

impl BytecodeOffsetTableBuilder {
    pub unsafe fn ToBytecodeOffsetTable_LocalIsolate(
        this: *mut Self,
        isolate: *mut LocalIsolate,
    ) -> Handle_TrustedByteArray {
        if vector_u8::empty(&raw const (*this).bytes_) {
            return FactoryBase_LocalFactory::empty_trusted_byte_array(
                LocalIsolate::factory(isolate) as *mut FactoryBase_LocalFactory
            );
        }
        let bytes_size = vector_u8::size(&raw const (*this).bytes_) as u32;
        let table = FactoryBase_LocalFactory::NewTrustedByteArray(
            LocalIsolate::factory(isolate) as *mut FactoryBase_LocalFactory,
            bytes_size,
            allocation_type::kTrusted,
        );
        MemCopy(
            PrimitiveArrayBase_TrustedByteArray_4388::begin(
                table.op_arrow().op_arrow() as *mut PrimitiveArrayBase_TrustedByteArray_4388
            ) as *mut rt::c_void,
            vector_u8::data(&raw mut (*this).bytes_) as *const rt::c_void,
            bytes_size as usize,
        );
        table
    }
}

pub unsafe fn CheckArgs_b6e8(args: *mut BaselineAssembler, args_2: Register, args_3: i32, args_4: Register) {}

pub unsafe fn CheckArgs_f298(args: *mut BaselineAssembler, args_2: RegisterList) {}

pub unsafe fn CheckArgs_2452(args: *mut BaselineAssembler, args_2: RegisterList) {}

pub unsafe fn CheckArgs_fb4d(args: *mut BaselineAssembler, args_2: RegisterList) {}

pub unsafe fn CheckArgs_59bd(args: *mut BaselineAssembler, args_2: RegisterList) {}

pub unsafe fn CheckArgs_f17b(args: *mut BaselineAssembler, args_2: RegisterList) {}

pub unsafe fn CheckArgs_d5ac(args: *mut BaselineAssembler, args_2: RegisterList) {}

pub unsafe fn CheckArgs_80d6(args: *mut BaselineAssembler, args_2: RegisterList) {}

pub unsafe fn CheckArgs_e03c(args: *mut BaselineAssembler, args_2: RegisterList) {}

pub unsafe fn CheckArgs_e7db(args: *mut BaselineAssembler, args_2: i32, args_3: i32) {}

pub unsafe fn CheckArgs_cdfc(
    args: *mut BaselineAssembler,
    args_2: Register,
    args_3: Register,
    args_4: Register,
    args_5: i32,
    args_6: Register,
    args_7: Handle_BytecodeArray,
) {
}

pub unsafe fn CheckArgs_23cc(
    args: *mut BaselineAssembler,
    args_2: crate::src::interpreter::bytecode_register::Register,
    args_3: Register,
    args_4: u32,
) {
}

pub unsafe fn CheckArgs_da0b(args: *mut BaselineAssembler, args_2: Register, args_3: Tagged_Smi, args_4: i32) {}

pub unsafe fn CheckArgs_62bf(
    args: *mut BaselineAssembler,
    args_2: crate::src::interpreter::bytecode_register::Register,
    args_3: Register,
    args_4: i32,
) {
}

pub unsafe fn CheckArgs_88d5(
    args: *mut BaselineAssembler,
    args_2: Register,
    args_3: u32,
    args_4: RootIndex,
    args_5: RegisterList,
) {
}

pub unsafe fn CheckArgs_eb94(
    args: *mut BaselineAssembler,
    args_2: crate::src::interpreter::bytecode_register::Register,
    args_3: u32,
    args_4: u32,
    args_5: RootIndex,
    args_6: crate::src::interpreter::bytecode_register::Register,
    args_7: crate::src::interpreter::bytecode_register::Register,
) {
}

pub unsafe fn CheckArgs_6272(
    args: *mut BaselineAssembler,
    args_2: crate::src::interpreter::bytecode_register::Register,
    args_3: u32,
    args_4: u32,
    args_5: RootIndex,
    args_6: crate::src::interpreter::bytecode_register::Register,
) {
}

pub unsafe fn CheckArgs_55e3(
    args: *mut BaselineAssembler,
    args_2: crate::src::interpreter::bytecode_register::Register,
    args_3: u32,
    args_4: u32,
    args_5: RootIndex,
    args_6: RegisterList,
) {
}

pub unsafe fn CheckArgs_fc6e(
    args: *mut BaselineAssembler,
    args_2: crate::src::interpreter::bytecode_register::Register,
    args_3: u32,
    args_4: u32,
    args_5: RootIndex,
) {
}

pub unsafe fn CheckArgs_99b1(
    args: *mut BaselineAssembler,
    args_2: crate::src::interpreter::bytecode_register::Register,
    args_3: u32,
    args_4: u32,
    args_5: crate::src::interpreter::bytecode_register::Register,
    args_6: crate::src::interpreter::bytecode_register::Register,
    args_7: crate::src::interpreter::bytecode_register::Register,
) {
}

pub unsafe fn CheckArgs_63df(
    args: *mut BaselineAssembler,
    args_2: crate::src::interpreter::bytecode_register::Register,
    args_3: u32,
    args_4: u32,
    args_5: crate::src::interpreter::bytecode_register::Register,
    args_6: crate::src::interpreter::bytecode_register::Register,
) {
}

pub unsafe fn CheckArgs_ce82(
    args: *mut BaselineAssembler,
    args_2: crate::src::interpreter::bytecode_register::Register,
    args_3: u32,
    args_4: u32,
    args_5: crate::src::interpreter::bytecode_register::Register,
) {
}

pub unsafe fn CheckArgs_b02e(
    args: *mut BaselineAssembler,
    args_2: crate::src::interpreter::bytecode_register::Register,
    args_3: u32,
    args_4: u32,
    args_5: RegisterList,
) {
}

pub unsafe fn CheckArgs_7f2e(
    args: *mut BaselineAssembler,
    args_2: crate::src::interpreter::bytecode_register::Register,
    args_3: u32,
    args_4: RootIndex,
    args_5: crate::src::interpreter::bytecode_register::Register,
    args_6: crate::src::interpreter::bytecode_register::Register,
) {
}

pub unsafe fn CheckArgs_e5b9(
    args: *mut BaselineAssembler,
    args_2: crate::src::interpreter::bytecode_register::Register,
    args_3: u32,
    args_4: RootIndex,
    args_5: crate::src::interpreter::bytecode_register::Register,
) {
}

pub unsafe fn CheckArgs_dcf4(
    args: *mut BaselineAssembler,
    args_2: crate::src::interpreter::bytecode_register::Register,
    args_3: u32,
    args_4: RootIndex,
    args_5: RegisterList,
) {
}

pub unsafe fn CheckArgs_71dd(
    args: *mut BaselineAssembler,
    args_2: crate::src::interpreter::bytecode_register::Register,
    args_3: u32,
    args_4: RootIndex,
) {
}

pub unsafe fn CheckArgs_02fe(
    args: *mut BaselineAssembler,
    args_2: crate::src::interpreter::bytecode_register::Register,
    args_3: u32,
    args_4: crate::src::interpreter::bytecode_register::Register,
    args_5: crate::src::interpreter::bytecode_register::Register,
    args_6: crate::src::interpreter::bytecode_register::Register,
) {
}

pub unsafe fn CheckArgs_e59a(
    args: *mut BaselineAssembler,
    args_2: crate::src::interpreter::bytecode_register::Register,
    args_3: u32,
    args_4: crate::src::interpreter::bytecode_register::Register,
    args_5: crate::src::interpreter::bytecode_register::Register,
) {
}

pub unsafe fn CheckArgs_fab0(
    args: *mut BaselineAssembler,
    args_2: crate::src::interpreter::bytecode_register::Register,
    args_3: u32,
    args_4: crate::src::interpreter::bytecode_register::Register,
) {
}

pub unsafe fn CheckArgs_d570(
    args: *mut BaselineAssembler,
    args_2: crate::src::interpreter::bytecode_register::Register,
    args_3: u32,
    args_4: RegisterList,
) {
}

pub unsafe fn CheckArgs_7c47(
    args: *mut BaselineAssembler,
    args_2: crate::src::interpreter::bytecode_register::Register,
    args_3: u32,
    args_4: crate::src::interpreter::bytecode_register::Register,
    args_5: u32,
    args_6: RegisterList,
) {
}

pub unsafe fn CheckArgs_365b(
    args: *mut BaselineAssembler,
    args_2: crate::src::interpreter::bytecode_register::Register,
    args_3: Tagged_Smi,
    args_4: Tagged_TaggedIndex,
) {
}

pub unsafe fn CheckArgs_3cbd(
    args: *mut BaselineAssembler,
    args_2: crate::src::interpreter::bytecode_register::Register,
    args_3: Register,
    args_4: u32,
) {
}

pub unsafe fn CheckArgs_4b68(
    args: *mut BaselineAssembler,
    args_2: crate::src::interpreter::bytecode_register::Register,
    args_3: Register,
    args_4: i32,
) {
}

pub unsafe fn CheckArgs_c5ea(
    args: *mut BaselineAssembler,
    args_2: crate::src::interpreter::bytecode_register::Register,
    args_3: Register,
    args_4: Tagged_TaggedIndex,
) {
}

pub unsafe fn CheckArgs_fea1(
    args: *mut BaselineAssembler,
    args_2: crate::src::interpreter::bytecode_register::Register,
    args_3: Register,
    args_4: u32,
    args_5: crate::src::interpreter::bytecode_register::Register,
    args_6: Tagged_TaggedIndex,
    args_7: RootIndex,
    args_8: RegisterList,
) {
}

pub unsafe fn CheckArgs_4e16(
    args: *mut BaselineAssembler,
    args_2: crate::src::interpreter::bytecode_register::Register,
    args_3: Register,
    args_4: u32,
    args_5: u32,
    args_6: RootIndex,
    args_7: RegisterList,
) {
}

pub unsafe fn CheckArgs_74c1(args: *mut BaselineAssembler, args_2: RegisterList) {}

pub unsafe fn CheckArgs_7ea6(
    args: *mut BaselineAssembler,
    args_2: crate::src::interpreter::bytecode_register::Register,
    args_3: i32,
    args_4: Register,
) {
}

pub unsafe fn CheckArgs_c81a(
    args: *mut BaselineAssembler,
    args_2: Operand,
    args_3: Tagged_TaggedIndex,
    args_4: Handle_HeapObject,
    args_5: Tagged_Smi,
) {
}

pub unsafe fn CheckArgs_b2a0(
    args: *mut BaselineAssembler,
    args_2: crate::src::interpreter::bytecode_register::Register,
) {
}

pub unsafe fn CheckArgs_8eb1(args: *mut BaselineAssembler, args_2: Operand, args_3: Tagged_TaggedIndex) {}

pub unsafe fn CheckArgs_b67a(args: *mut BaselineAssembler) {}

pub unsafe fn CheckArgs_bef4(args: *mut BaselineAssembler, args_2: RegisterList) {}

pub unsafe fn CheckArgs_e81f(
    args: *mut BaselineAssembler,
    args_2: crate::src::interpreter::bytecode_register::Register,
    args_3: RootIndex,
) {
}

pub unsafe fn CheckArgs_f565(args: *mut BaselineAssembler, args_2: RegisterList) {}

pub unsafe fn CheckArgs_7fee(
    args: *mut BaselineAssembler,
    args_2: Operand,
    args_3: Tagged_TaggedIndex,
    args_4: Handle_ObjectBoilerplateDescription,
    args_5: Tagged_Smi,
) {
}

pub unsafe fn CheckArgs_0d78(
    args: *mut BaselineAssembler,
    args_2: Operand,
    args_3: Tagged_TaggedIndex,
    args_4: Handle_HeapObject,
    args_5: Tagged_Smi,
) {
}

pub unsafe fn CheckArgs_69e7(
    args: *mut BaselineAssembler,
    args_2: Operand,
    args_3: Tagged_TaggedIndex,
    args_4: Handle_HeapObject,
    args_5: Tagged_Smi,
) {
}

pub unsafe fn CheckArgs_866a(
    args: *mut BaselineAssembler,
    args_2: Operand,
    args_3: Tagged_TaggedIndex,
    args_4: Handle_ObjectBoilerplateDescription,
    args_5: Tagged_Smi,
) {
}

pub unsafe fn CheckArgs_fecf(
    args: *mut BaselineAssembler,
    args_2: crate::src::interpreter::bytecode_register::Register,
    args_3: crate::src::interpreter::bytecode_register::Register,
    args_4: Register,
    args_5: Tagged_Smi,
    args_6: Tagged_TaggedIndex,
) {
}

pub unsafe fn CheckArgs_6796(
    args: *mut BaselineAssembler,
    args_2: crate::src::interpreter::bytecode_register::Register,
    args_3: Register,
    args_4: Tagged_Smi,
) {
}

pub unsafe fn CheckArgs_02f0(
    args: *mut BaselineAssembler,
    args_2: crate::src::interpreter::bytecode_register::Register,
    args_3: Register,
    args_4: crate::src::interpreter::bytecode_register::Register,
    args_5: crate::src::interpreter::bytecode_register::Register,
    args_6: Tagged_TaggedIndex,
) {
}

pub unsafe fn CheckArgs_1053(args: *mut BaselineAssembler, args_2: Handle_SharedFunctionInfo, args_3: Register) {}

pub unsafe fn CheckArgs_ab74(args: *mut BaselineAssembler, args_2: Handle_ScopeInfo, args_3: u32) {}

pub unsafe fn CheckArgs_704d(args: *mut BaselineAssembler, args_2: Handle_ScopeInfo, args_3: u32) {}

pub unsafe fn CheckArgs_7468(args: *mut BaselineAssembler, args_2: Handle_ScopeInfo, args_3: u32) {}

pub unsafe fn CheckArgs_bc2d(args: *mut BaselineAssembler, args_2: Operand) {}

pub unsafe fn CheckArgs_cd30(args: *mut BaselineAssembler, args_2: Operand) {}

pub unsafe fn CheckArgs_990d(args: *mut BaselineAssembler, args_2: Operand) {}

pub unsafe fn CheckArgs_cab1(
    args: *mut BaselineAssembler,
    args_2: crate::src::interpreter::bytecode_register::Register,
    args_3: crate::src::interpreter::bytecode_register::Register,
) {
}

pub unsafe fn CheckArgs_855d(
    args: *mut BaselineAssembler,
    args_2: crate::src::interpreter::bytecode_register::Register,
) {
}

pub unsafe fn CheckArgs_d95f(
    args: *mut BaselineAssembler,
    args_2: u32,
    args_3: crate::src::interpreter::bytecode_register::Register,
    args_4: crate::src::interpreter::bytecode_register::Register,
    args_5: crate::src::interpreter::bytecode_register::Register,
    args_6: crate::src::interpreter::bytecode_register::Register,
    args_7: Operand,
) {
}

pub unsafe fn CheckArgs_12c6(
    args: *mut BaselineAssembler,
    args_2: Register,
    args_3: Tagged_TaggedIndex,
    args_4: Operand,
) {
}

pub unsafe fn CheckArgs_bfa1(args: *mut BaselineAssembler, args_2: Register, args_3: Register, args_4: Tagged_Smi) {}

pub unsafe fn CheckArgs_d390(args: *mut BaselineAssembler) {}

pub unsafe fn CheckArgs_7219(
    args: *mut BaselineAssembler,
    args_2: crate::src::interpreter::bytecode_register::Register,
    args_3: Tagged_TaggedIndex,
    args_4: Tagged_TaggedIndex,
) {
}

pub unsafe fn CheckArgs_2c9a(
    args: *mut BaselineAssembler,
    args_2: Handle_SharedFunctionInfo,
    args_3: Handle_HeapObject,
    args_4: u32,
    args_5: Operand,
) {
}

pub unsafe fn CheckArgs_a8ea(args: *mut BaselineAssembler, args_2: Operand, args_3: Tagged_Smi) {}

pub unsafe fn CheckArgs_ed80(args: *mut BaselineAssembler, args_2: Register) {}

pub unsafe fn CheckArgs_8c49(
    args: *mut BaselineAssembler,
    args_2: Register,
    args_3: crate::src::interpreter::bytecode_register::Register,
    args_4: Tagged_TaggedIndex,
) {
}

pub unsafe fn CheckArgs_129a(
    args: *mut BaselineAssembler,
    args_2: crate::src::interpreter::bytecode_register::Register,
    args_3: Register,
    args_4: Tagged_TaggedIndex,
) {
}

pub unsafe fn CheckArgs_bbde(
    args: *mut BaselineAssembler,
    args_2: crate::src::interpreter::bytecode_register::Register,
    args_3: Handle_Name,
    args_4: Tagged_TaggedIndex,
) {
}

pub unsafe fn CheckArgs_0811(args: *mut BaselineAssembler, args_2: Register, args_3: Register, args_4: Tagged_Smi) {}

pub unsafe fn CheckArgs_cbc4(args: *mut BaselineAssembler, args_2: Handle_Name, args_3: Tagged_TaggedIndex) {}

pub unsafe fn CheckArgs_30e7(
    args: *mut BaselineAssembler,
    args_2: crate::src::interpreter::bytecode_register::Register,
    args_3: Register,
    args_4: Handle_Name,
    args_5: Tagged_TaggedIndex,
) {
}

pub unsafe fn CheckArgs_3883(
    args: *mut BaselineAssembler,
    args_2: Handle_Name,
    args_3: Tagged_TaggedIndex,
    args_4: Tagged_TaggedIndex,
) {
}

pub unsafe fn CheckArgs_d894(args: *mut BaselineAssembler, args_2: Register, args_3: Register) {}

pub unsafe fn CheckArgs_0f7f(args: *mut BaselineAssembler, args_2: Register, args_3: i32) {}

pub unsafe fn CheckArgs_ba21(
    args: *mut BaselineAssembler,
    args_2: crate::src::interpreter::bytecode_register::Register,
    args_3: Handle_Name,
    args_4: Register,
    args_5: Tagged_TaggedIndex,
) {
}

pub unsafe fn CheckArgs_94b9(
    args: *mut BaselineAssembler,
    args_2: crate::src::interpreter::bytecode_register::Register,
    args_3: Register,
    args_4: Register,
    args_5: Tagged_TaggedIndex,
) {
}

pub unsafe fn CheckArgs_9e9b(
    args: *mut BaselineAssembler,
    args_2: crate::src::interpreter::bytecode_register::Register,
    args_3: crate::src::interpreter::bytecode_register::Register,
    args_4: Register,
    args_5: Tagged_TaggedIndex,
) {
}

pub unsafe fn CheckArgs_cd3c(
    args: *mut BaselineAssembler,
    args_2: Register,
    args_3: Register,
    args_4: Tagged_Smi,
    args_5: Tagged_TaggedIndex,
) {
}

pub unsafe fn CheckArgs_4689(args: *mut BaselineAssembler, args_2: Register, args_3: Tagged_Smi) {}

pub unsafe fn CheckArgs_b46a(
    args: *mut BaselineAssembler,
    args_2: Handle_Name,
    args_3: Register,
    args_4: Tagged_TaggedIndex,
) {
}

pub unsafe fn CheckArgs_10a1(args: *mut BaselineAssembler, args_2: Register, args_3: i32, args_4: i32, args_5: i32) {}

pub unsafe fn CheckArgs_a7d3(args: *mut BaselineAssembler, args_2: Register) {}

pub unsafe fn CheckArgs_bf19(args: *mut BaselineAssembler, args_2: Register) {}

pub unsafe fn CheckArgs_ToNameDescriptor_fd28(args: *mut BaselineAssembler, args_2: Register) {}

pub unsafe fn CheckArgs_cbc8(args: *mut BaselineAssembler, args_2: Register) {}

pub unsafe fn CheckArgs_d01c(args: *mut BaselineAssembler, args_2: Register) {}

pub unsafe fn CheckArgs_af4b(args: *mut BaselineAssembler, args_2: Register, args_3: u32) {}

pub unsafe fn CheckArgs_a240(args: *mut BaselineAssembler, args_2: Register, args_3: u32) {}

pub unsafe fn CheckArgs_cc63(args: *mut BaselineAssembler, args_2: Register, args_3: i32) {}

pub unsafe fn CheckSettingDoesntClobber(target: Register) {}

pub unsafe fn CheckSettingDoesntClobber_i32_i32_i32(target: Register, args: i32, args_3: i32, args_4: i32) {}

pub unsafe fn CheckSettingDoesntClobber_i32_i32(target: Register, args: i32, args_3: i32) {}

pub unsafe fn CheckSettingDoesntClobber_i32_Register_1da3(
    target: Register,
    args: i32,
    args_3: Register,
    args_4: Handle_BytecodeArray,
) {
}

pub unsafe fn CheckSettingDoesntClobber_i32_Register(target: Register, args: i32, args_3: Register) {}

pub unsafe fn CheckSettingDoesntClobber_i32(target: Register, args: i32) {}

pub unsafe fn CheckSettingDoesntClobber_u32_u32_781d(
    target: Register,
    args: u32,
    args_3: u32,
    args_4: RootIndex,
    args_5: crate::src::interpreter::bytecode_register::Register,
    args_6: crate::src::interpreter::bytecode_register::Register,
) {
}

pub unsafe fn CheckSettingDoesntClobber_u32_u32_RootIndex_Register(
    target: Register,
    args: u32,
    args_3: u32,
    args_4: RootIndex,
    args_5: crate::src::interpreter::bytecode_register::Register,
) {
}

pub unsafe fn CheckSettingDoesntClobber_u32_u32_RootIndex_RegisterList(
    target: Register,
    args: u32,
    args_3: u32,
    args_4: RootIndex,
    args_5: RegisterList,
) {
}

pub unsafe fn CheckSettingDoesntClobber_u32_u32_RootIndex(target: Register, args: u32, args_3: u32, args_4: RootIndex) {
}

pub unsafe fn CheckSettingDoesntClobber_u32_u32_Register_7e8c(
    target: Register,
    args: u32,
    args_3: u32,
    args_4: crate::src::interpreter::bytecode_register::Register,
    args_5: crate::src::interpreter::bytecode_register::Register,
    args_6: crate::src::interpreter::bytecode_register::Register,
) {
}

pub unsafe fn CheckSettingDoesntClobber_u32_u32_Register_Register(
    target: Register,
    args: u32,
    args_3: u32,
    args_4: crate::src::interpreter::bytecode_register::Register,
    args_5: crate::src::interpreter::bytecode_register::Register,
) {
}

pub unsafe fn CheckSettingDoesntClobber_u32_u32_Register(
    target: Register,
    args: u32,
    args_3: u32,
    args_4: crate::src::interpreter::bytecode_register::Register,
) {
}

pub unsafe fn CheckSettingDoesntClobber_u32_u32_RegisterList(
    target: Register,
    args: u32,
    args_3: u32,
    args_4: RegisterList,
) {
}

pub unsafe fn CheckSettingDoesntClobber_u32_Operand(target: Register, args: u32, args_3: Operand) {}

pub unsafe fn CheckSettingDoesntClobber_u32_RootIndex_Register_Register(
    target: Register,
    args: u32,
    args_3: RootIndex,
    args_4: crate::src::interpreter::bytecode_register::Register,
    args_5: crate::src::interpreter::bytecode_register::Register,
) {
}

pub unsafe fn CheckSettingDoesntClobber_u32_RootIndex_Register(
    target: Register,
    args: u32,
    args_3: RootIndex,
    args_4: crate::src::interpreter::bytecode_register::Register,
) {
}

pub unsafe fn CheckSettingDoesntClobber_u32_RootIndex_RegisterList(
    target: Register,
    args: u32,
    args_3: RootIndex,
    args_4: RegisterList,
) {
}

pub unsafe fn CheckSettingDoesntClobber_u32_RootIndex(target: Register, args: u32, args_3: RootIndex) {}

pub unsafe fn CheckSettingDoesntClobber_u32_Register_u32_RegisterList(
    target: Register,
    args: u32,
    args_3: crate::src::interpreter::bytecode_register::Register,
    args_4: u32,
    args_5: RegisterList,
) {
}

pub unsafe fn CheckSettingDoesntClobber_u32_Register_4b0c(
    target: Register,
    args: u32,
    args_3: crate::src::interpreter::bytecode_register::Register,
    args_4: Tagged_TaggedIndex,
    args_5: RootIndex,
    args_6: RegisterList,
) {
}

pub unsafe fn CheckSettingDoesntClobber_u32_Register_Register_Register(
    target: Register,
    args: u32,
    args_3: crate::src::interpreter::bytecode_register::Register,
    args_4: crate::src::interpreter::bytecode_register::Register,
    args_5: crate::src::interpreter::bytecode_register::Register,
) {
}

pub unsafe fn CheckSettingDoesntClobber_u32_Register_Register(
    target: Register,
    args: u32,
    args_3: crate::src::interpreter::bytecode_register::Register,
    args_4: crate::src::interpreter::bytecode_register::Register,
) {
}

pub unsafe fn CheckSettingDoesntClobber_u32_Register(
    target: Register,
    args: u32,
    args_3: crate::src::interpreter::bytecode_register::Register,
) {
}

pub unsafe fn CheckSettingDoesntClobber_u32_RegisterList(target: Register, args: u32, args_3: RegisterList) {}

pub unsafe fn CheckSettingDoesntClobber_u32(target: Register, args: u32) {}

pub unsafe fn CheckSettingDoesntClobber_Handle_BytecodeArray(target: Register, args: Handle_BytecodeArray) {}

pub unsafe fn CheckSettingDoesntClobber_Handle_HeapObject_u32_Operand(
    target: Register,
    args: Handle_HeapObject,
    args_3: u32,
    args_4: Operand,
) {
}

pub unsafe fn CheckSettingDoesntClobber_Handle_HeapObject_Tagged_Smi(
    target: Register,
    args: Handle_HeapObject,
    args_3: Tagged_Smi,
) {
}

pub unsafe fn CheckSettingDoesntClobber_Handle_Name_f369(
    target: Register,
    args: Handle_Name,
    args_3: Register,
    args_4: Tagged_TaggedIndex,
) {
}

pub unsafe fn CheckSettingDoesntClobber_Handle_Name_Tagged_TaggedIndex(
    target: Register,
    args: Handle_Name,
    args_3: Tagged_TaggedIndex,
) {
}

pub unsafe fn CheckSettingDoesntClobber_41c2(
    target: Register,
    args: Handle_ObjectBoilerplateDescription,
    args_3: Tagged_Smi,
) {
}

pub unsafe fn CheckSettingDoesntClobber_Operand(target: Register, args: Operand) {}

pub unsafe fn CheckSettingDoesntClobber_Register_i32_ef96(
    target: Register,
    args: Register,
    args_3: i32,
    args_4: Register,
    args_5: Handle_BytecodeArray,
) {
}

pub unsafe fn CheckSettingDoesntClobber_Register_i32(target: Register, args: Register, args_3: i32) {}

pub unsafe fn CheckSettingDoesntClobber_Register_u32_u32_291d(
    target: Register,
    args: Register,
    args_3: u32,
    args_4: u32,
    args_5: RootIndex,
    args_6: RegisterList,
) {
}

pub unsafe fn CheckSettingDoesntClobber_Register_u32_1adf(
    target: Register,
    args: Register,
    args_3: u32,
    args_4: crate::src::interpreter::bytecode_register::Register,
    args_5: Tagged_TaggedIndex,
    args_6: RootIndex,
    args_7: RegisterList,
) {
}

pub unsafe fn CheckSettingDoesntClobber_Register_u32(target: Register, args: Register, args_3: u32) {}

pub unsafe fn CheckSettingDoesntClobber_Register_Handle_BytecodeArray(
    target: Register,
    args: Register,
    args_3: Handle_BytecodeArray,
) {
}

pub unsafe fn CheckSettingDoesntClobber_Register_f65f(
    target: Register,
    args: Register,
    args_3: Handle_Name,
    args_4: Tagged_TaggedIndex,
) {
}

pub unsafe fn CheckSettingDoesntClobber_Register_7a9c(
    target: Register,
    args: Register,
    args_3: Register,
    args_4: i32,
    args_5: Register,
    args_6: Handle_BytecodeArray,
) {
}

pub unsafe fn CheckSettingDoesntClobber_Register_9ed2(
    target: Register,
    args: Register,
    args_3: Register,
    args_4: Tagged_TaggedIndex,
) {
}

pub unsafe fn CheckSettingDoesntClobber_Register_9cfe(
    target: Register,
    args: Register,
    args_3: Tagged_Smi,
    args_4: Tagged_TaggedIndex,
) {
}

pub unsafe fn CheckSettingDoesntClobber_Register_Tagged_Smi(target: Register, args: Register, args_3: Tagged_Smi) {}

pub unsafe fn detail_CheckSettingDoesntClobber_Register_Tagged_TaggedIndex_Register_Register_Tagged_TaggedIndex_189_d3c2a(
    target: Register,
    args: Register,
    args_3: Tagged_TaggedIndex,
) {
}

pub unsafe fn CheckSettingDoesntClobber_Register_7d85(
    target: Register,
    args: Register,
    args_3: crate::src::interpreter::bytecode_register::Register,
    args_4: crate::src::interpreter::bytecode_register::Register,
    args_5: Tagged_TaggedIndex,
) {
}

pub unsafe fn detail_CheckSettingDoesntClobber_Register_Register_Register_189_41442(target: Register, args: Register) {}

pub unsafe fn CheckSettingDoesntClobber_RootIndex_Register_Register(
    target: Register,
    args: RootIndex,
    args_3: crate::src::interpreter::bytecode_register::Register,
    args_4: crate::src::interpreter::bytecode_register::Register,
) {
}

pub unsafe fn CheckSettingDoesntClobber_RootIndex_Register(
    target: Register,
    args: RootIndex,
    args_3: crate::src::interpreter::bytecode_register::Register,
) {
}

pub unsafe fn CheckSettingDoesntClobber_RootIndex_RegisterList(
    target: Register,
    args: RootIndex,
    args_3: RegisterList,
) {
}

pub unsafe fn CheckSettingDoesntClobber_RootIndex(target: Register, args: RootIndex) {}

pub unsafe fn CheckSettingDoesntClobber_Tagged_Smi_i32(target: Register, args: Tagged_Smi, args_3: i32) {}

pub unsafe fn CheckSettingDoesntClobber_Tagged_Smi_Tagged_TaggedIndex(
    target: Register,
    args: Tagged_Smi,
    args_3: Tagged_TaggedIndex,
) {
}

pub unsafe fn CheckSettingDoesntClobber_Tagged_Smi(target: Register, args: Tagged_Smi) {}

pub unsafe fn CheckSettingDoesntClobber_0f5a(
    target: Register,
    args: Tagged_TaggedIndex,
    args_3: Handle_HeapObject,
    args_4: Tagged_Smi,
) {
}

pub unsafe fn CheckSettingDoesntClobber_0382(
    target: Register,
    args: Tagged_TaggedIndex,
    args_3: Handle_ObjectBoilerplateDescription,
    args_4: Tagged_Smi,
) {
}

pub unsafe fn CheckSettingDoesntClobber_Tagged_TaggedIndex_Operand(
    target: Register,
    args: Tagged_TaggedIndex,
    args_3: Operand,
) {
}

pub unsafe fn CheckSettingDoesntClobber_9814(
    target: Register,
    args: Tagged_TaggedIndex,
    args_3: RootIndex,
    args_4: RegisterList,
) {
}

pub unsafe fn CheckSettingDoesntClobber_5c35(target: Register, args: Tagged_TaggedIndex, args_3: Tagged_TaggedIndex) {}

pub unsafe fn CheckSettingDoesntClobber_Tagged_TaggedIndex(target: Register, args: Tagged_TaggedIndex) {}

pub unsafe fn CheckSettingDoesntClobber_Register_u32_RegisterList(
    target: Register,
    args: crate::src::interpreter::bytecode_register::Register,
    args_3: u32,
    args_4: RegisterList,
) {
}

pub unsafe fn CheckSettingDoesntClobber_Register_Operand(
    target: Register,
    args: crate::src::interpreter::bytecode_register::Register,
    args_3: Operand,
) {
}

pub unsafe fn CheckSettingDoesntClobber_Register_9662(
    target: Register,
    args: crate::src::interpreter::bytecode_register::Register,
    args_3: Register,
    args_4: Tagged_Smi,
    args_5: Tagged_TaggedIndex,
) {
}

pub unsafe fn CheckSettingDoesntClobber_Register_de5d(
    target: Register,
    args: crate::src::interpreter::bytecode_register::Register,
    args_3: Register,
    args_4: Tagged_TaggedIndex,
) {
}

pub unsafe fn CheckSettingDoesntClobber_Register_9724(
    target: Register,
    args: crate::src::interpreter::bytecode_register::Register,
    args_3: Tagged_TaggedIndex,
    args_4: RootIndex,
    args_5: RegisterList,
) {
}

pub unsafe fn detail_CheckSettingDoesntClobber_Register_Tagged_TaggedIndex_Register_Register_Tagged_TaggedIndex_189_62019(
    target: Register,
    args: crate::src::interpreter::bytecode_register::Register,
    args_3: Tagged_TaggedIndex,
) {
}

pub unsafe fn CheckSettingDoesntClobber_Register_Register_Operand(
    target: Register,
    args: crate::src::interpreter::bytecode_register::Register,
    args_3: crate::src::interpreter::bytecode_register::Register,
    args_4: Operand,
) {
}

pub unsafe fn CheckSettingDoesntClobber_Register_9f28(
    target: Register,
    args: crate::src::interpreter::bytecode_register::Register,
    args_3: crate::src::interpreter::bytecode_register::Register,
    args_4: Tagged_TaggedIndex,
) {
}

pub unsafe fn CheckSettingDoesntClobber_Register_5e9c(
    target: Register,
    args: crate::src::interpreter::bytecode_register::Register,
    args_3: crate::src::interpreter::bytecode_register::Register,
    args_4: crate::src::interpreter::bytecode_register::Register,
    args_5: Operand,
) {
}

pub unsafe fn CheckSettingDoesntClobber_Register_0bad(
    target: Register,
    args: crate::src::interpreter::bytecode_register::Register,
    args_3: crate::src::interpreter::bytecode_register::Register,
    args_4: crate::src::interpreter::bytecode_register::Register,
    args_5: crate::src::interpreter::bytecode_register::Register,
    args_6: Operand,
) {
}

pub unsafe fn CheckSettingDoesntClobber_Register_Register_Register(
    target: Register,
    args: crate::src::interpreter::bytecode_register::Register,
    args_3: crate::src::interpreter::bytecode_register::Register,
    args_4: crate::src::interpreter::bytecode_register::Register,
) {
}

pub unsafe fn CheckSettingDoesntClobber_Register_Register(
    target: Register,
    args: crate::src::interpreter::bytecode_register::Register,
    args_3: crate::src::interpreter::bytecode_register::Register,
) {
}

pub unsafe fn detail_CheckSettingDoesntClobber_Register_Register_Register_189_7cab9(
    target: Register,
    args: crate::src::interpreter::bytecode_register::Register,
) {
}

pub unsafe fn CheckSettingDoesntClobber_RegisterList(target: Register, args: RegisterList) {}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArgumentSettingHelper_95c9 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArgumentSettingHelper_c21b {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArgumentSettingHelper_6b14 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArgumentSettingHelper_2850 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArgumentSettingHelper_6add {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArgumentSettingHelper_54c6 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArgumentSettingHelper_34a1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArgumentSettingHelper_2f08 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArgumentSettingHelper_2dec {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArgumentSettingHelper_77ab {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArgumentSettingHelper_812b {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArgumentSettingHelper_87b4 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArgumentSettingHelper_ba36 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArgumentSettingHelper_00c5 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArgumentSettingHelper_1fe9 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArgumentSettingHelper_8b12 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArgumentSettingHelper_b318 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArgumentSettingHelper_fa3f {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArgumentSettingHelper_fa92 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArgumentSettingHelper_9ed3 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArgumentSettingHelper_24c6 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArgumentSettingHelper_9818 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArgumentSettingHelper_dfdb {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArgumentSettingHelper_2471 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArgumentSettingHelper_c6c5 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArgumentSettingHelper_9d0b {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArgumentSettingHelper_2e92 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArgumentSettingHelper_6716 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArgumentSettingHelper_7b60 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArgumentSettingHelper_3df2 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArgumentSettingHelper_65a6 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArgumentSettingHelper_832d {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArgumentSettingHelper_0a27 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArgumentSettingHelper_061b {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArgumentSettingHelper_84b9 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArgumentSettingHelper_fa37 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArgumentSettingHelper_613f {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArgumentSettingHelper_e3da {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArgumentSettingHelper_0477 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArgumentSettingHelper_184f {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArgumentSettingHelper_8331 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArgumentSettingHelper_06b6 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArgumentSettingHelper_d272 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArgumentSettingHelper_97d6 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArgumentSettingHelper_b16b {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArgumentSettingHelper_e5ef {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArgumentSettingHelper_ae64 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArgumentSettingHelper_009d {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArgumentSettingHelper_5493 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArgumentSettingHelper_8e6b {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArgumentSettingHelper_db74 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArgumentSettingHelper_bff7 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArgumentSettingHelper_5e31 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArgumentSettingHelper_4c66 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArgumentSettingHelper_a1ef {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArgumentSettingHelper_4316 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArgumentSettingHelper_1e3a {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArgumentSettingHelper_e570 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArgumentSettingHelper_da2a {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArgumentSettingHelper_4997 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArgumentSettingHelper_bd68 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArgumentSettingHelper_c252 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArgumentSettingHelper_97c8 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArgumentSettingHelper_4ca2 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArgumentSettingHelper_4ef8 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArgumentSettingHelper_9699 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArgumentSettingHelper_7955 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArgumentSettingHelper_20bf {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArgumentSettingHelper_5a78 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArgumentSettingHelper_a30a {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArgumentSettingHelper_feb6 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArgumentSettingHelper_9af4 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArgumentSettingHelper_bdca {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArgumentSettingHelper_9e3d {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArgumentSettingHelper_931c {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArgumentSettingHelper_ad74 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArgumentSettingHelper_c70b {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArgumentSettingHelper_79fc {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArgumentSettingHelper_b41f {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArgumentSettingHelper_5912 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArgumentSettingHelper_066d {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArgumentSettingHelper_422b {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArgumentSettingHelper_3511 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArgumentSettingHelper_1b30 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArgumentSettingHelper_10dd {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArgumentSettingHelper_fc4d {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArgumentSettingHelper_3ab3 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArgumentSettingHelper_4141 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArgumentSettingHelper_e0bc {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArgumentSettingHelper_8895 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArgumentSettingHelper_e878 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArgumentSettingHelper_d346 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArgumentSettingHelper_4553 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArgumentSettingHelper_74bc {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArgumentSettingHelper_b379 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArgumentSettingHelper_577b {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArgumentSettingHelper_bbb7 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArgumentSettingHelper_df8e {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArgumentSettingHelper_5d1b {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArgumentSettingHelper_c125 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArgumentSettingHelper_dc86 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArgumentSettingHelper_71f7 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArgumentSettingHelper_3b73 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArgumentSettingHelper_a8c6 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArgumentSettingHelper_1858 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArgumentSettingHelper_e8ce {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArgumentSettingHelper_dac8 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArgumentSettingHelper_eac9 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArgumentSettingHelper_48b4 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArgumentSettingHelper_5644 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArgumentSettingHelper_3b78 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArgumentSettingHelper_3254 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArgumentSettingHelper_2e45 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArgumentSettingHelper_6640 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArgumentSettingHelper_68ea {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArgumentSettingHelper_ff1a {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArgumentSettingHelper_5ea3 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArgumentSettingHelper_4044 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArgumentSettingHelper_896a {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArgumentSettingHelper_8668 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArgumentSettingHelper_3581 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArgumentSettingHelper_cda6 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArgumentSettingHelper_82f4 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArgumentSettingHelper_fe43 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArgumentSettingHelper_8ce4 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArgumentSettingHelper_c4af {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArgumentSettingHelper_bb57 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArgumentSettingHelper_fe85 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArgumentSettingHelper_27ee {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArgumentSettingHelper_819b {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArgumentSettingHelper_ef49 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArgumentSettingHelper_7950 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArgumentSettingHelper_1dd0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArgumentSettingHelper_c9bc {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArgumentSettingHelper_a172 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArgumentSettingHelper_fa64 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArgumentSettingHelper_a0f4 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArgumentSettingHelper_d54f {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArgumentSettingHelper_562d {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArgumentSettingHelper_91ed {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArgumentSettingHelper_c1df {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArgumentSettingHelper_9661 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArgumentSettingHelper_ea35 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArgumentSettingHelper_58d9 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArgumentSettingHelper_456a {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArgumentSettingHelper_7aa0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArgumentSettingHelper_4265 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArgumentSettingHelper_3c1b {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArgumentSettingHelper_71f5 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArgumentSettingHelper_ba38 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArgumentSettingHelper_abf7 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArgumentSettingHelper_5221 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArgumentSettingHelper_fa53 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArgumentSettingHelper_6f04 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArgumentSettingHelper_627e {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArgumentSettingHelper_0571 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArgumentSettingHelper_51a0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArgumentSettingHelper_d5a8 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArgumentSettingHelper_7fd8 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArgumentSettingHelper_fc26 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArgumentSettingHelper_4c0f {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArgumentSettingHelper_1069 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArgumentSettingHelper_7232 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArgumentSettingHelper_e521 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArgumentSettingHelper_bf6b {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArgumentSettingHelper_ec43 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArgumentSettingHelper_cdec {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArgumentSettingHelper_dbcd {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArgumentSettingHelper_04fe {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArgumentSettingHelper_ef54 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArgumentSettingHelper_279a {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArgumentSettingHelper_49f4 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArgumentSettingHelper_418c {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArgumentSettingHelper_14f0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArgumentSettingHelper_403b {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArgumentSettingHelper_cc46 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArgumentSettingHelper_a048 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArgumentSettingHelper_e656 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArgumentSettingHelper_ac20 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArgumentSettingHelper_7659 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArgumentSettingHelper_19ac {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArgumentSettingHelper_a8e5 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArgumentSettingHelper_a1bf {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArgumentSettingHelper_63fb {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArgumentSettingHelper_288a {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArgumentSettingHelper_0235 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArgumentSettingHelper_156c {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArgumentSettingHelper_5cc3 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArgumentSettingHelper_40fc {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArgumentSettingHelper_19a2 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArgumentSettingHelper_2cfd {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArgumentSettingHelper_0749 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArgumentSettingHelper_75a9 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArgumentSettingHelper_49d9 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArgumentSettingHelper_2dcd {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArgumentSettingHelper_15a0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArgumentSettingHelper_f8b2 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArgumentSettingHelper_1af8 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArgumentSettingHelper_bb3d {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArgumentSettingHelper_b78e {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArgumentSettingHelper_eddb {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArgumentSettingHelper_2731 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArgumentSettingHelper_7174 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArgumentSettingHelper_03b4 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArgumentSettingHelper_378e {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArgumentSettingHelper_bf3e {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArgumentSettingHelper_10ca {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArgumentSettingHelper_1e60 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArgumentSettingHelper_ToBooleanDescriptor_0_1_Register {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArgumentSettingHelper_6ad6 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArgumentSettingHelper_ToNameDescriptor_0_1_Register {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArgumentSettingHelper_ToObjectDescriptor_0_1_Register {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArgumentSettingHelper_ToStringDescriptor_0_1_Register {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArgumentSettingHelper_b47f {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArgumentSettingHelper_96d1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArgumentSettingHelper_3734 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArgumentSettingHelper_5010 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArgumentSettingHelper_8ec1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArgumentSettingHelper_4fb9 {
    pub _empty: u8,
}

impl ArgumentSettingHelper_95c9 {
    #[inline]
    pub unsafe fn Set(masm: *mut BaselineAssembler, arg: Register, args: i32, args_4: Register) {
        let target = StaticCallInterfaceDescriptor_ArrayDestructureDescriptor::GetRegisterParameter(0);
        CheckSettingDoesntClobber_i32_Register(target, args, args_4);
        BaselineAssembler::baseline_Move_Register_Register_d40a7(masm, target, arg);
        ArgumentSettingHelper_c21b::Set(masm, args, args_4);
    }
}

impl ArgumentSettingHelper_c21b {
    #[inline]
    pub unsafe fn Set(masm: *mut BaselineAssembler, arg: i32, args: Register) {
        let target = StaticCallInterfaceDescriptor_ArrayDestructureDescriptor::GetRegisterParameter(1);
        detail_CheckSettingDoesntClobber_Register_Register_Register_189_41442(target, args);
        BaselineAssembler::Move(masm, target, arg);
        ArgumentSettingHelper_6b14::Set(masm, args);
    }
}

impl ArgumentSettingHelper_6b14 {
    #[inline]
    pub unsafe fn Set(masm: *mut BaselineAssembler, arg: Register) {
        let target = StaticCallInterfaceDescriptor_ArrayDestructureDescriptor::GetRegisterParameter(2);
        CheckSettingDoesntClobber(target);
        BaselineAssembler::baseline_Move_Register_Register_d40a7(masm, target, arg);
    }
}

impl ArgumentSettingHelper_2850 {
    #[inline]
    pub unsafe fn Set(masm: *mut BaselineAssembler, arg: i32, args: i32) {
        let target = StaticCallInterfaceDescriptor_BaselineLeaveFrameDescriptor::GetRegisterParameter(0);
        CheckSettingDoesntClobber_i32(target, args);
        BaselineAssembler::Move(masm, target, arg);
        ArgumentSettingHelper_6add::Set(masm, args);
    }
}

impl ArgumentSettingHelper_6add {
    #[inline]
    pub unsafe fn Set(masm: *mut BaselineAssembler, arg: i32) {
        let target = StaticCallInterfaceDescriptor_BaselineLeaveFrameDescriptor::GetRegisterParameter(1);
        CheckSettingDoesntClobber(target);
        BaselineAssembler::Move(masm, target, arg);
    }
}

impl ArgumentSettingHelper_54c6 {
    #[inline]
    pub unsafe fn Set(
        masm: *mut BaselineAssembler,
        arg: Register,
        args: Register,
        args_4: Register,
        args_5: i32,
        args_6: Register,
        args_7: Handle_BytecodeArray,
    ) {
        let target = StaticCallInterfaceDescriptor_90a0::GetRegisterParameter(0);
        CheckSettingDoesntClobber_Register_7a9c(target, args, args_4, args_5, args_6, args_7);
        BaselineAssembler::baseline_Move_Register_Register_d40a7(masm, target, arg);
        ArgumentSettingHelper_34a1::Set(masm, args, args_4, args_5, args_6, args_7);
    }
}

impl ArgumentSettingHelper_34a1 {
    #[inline]
    pub unsafe fn Set(
        masm: *mut BaselineAssembler,
        arg: Register,
        args: Register,
        args_4: i32,
        args_5: Register,
        args_6: Handle_BytecodeArray,
    ) {
        let target = StaticCallInterfaceDescriptor_90a0::GetRegisterParameter(1);
        CheckSettingDoesntClobber_Register_i32_ef96(target, args, args_4, args_5, args_6);
        BaselineAssembler::baseline_Move_Register_Register_d40a7(masm, target, arg);
        ArgumentSettingHelper_2f08::Set(masm, args, args_4, args_5, args_6);
    }
}

impl ArgumentSettingHelper_2f08 {
    #[inline]
    pub unsafe fn Set(
        masm: *mut BaselineAssembler,
        arg: Register,
        args: i32,
        args_4: Register,
        args_5: Handle_BytecodeArray,
    ) {
        let target = StaticCallInterfaceDescriptor_90a0::GetRegisterParameter(2);
        CheckSettingDoesntClobber_i32_Register_1da3(target, args, args_4, args_5);
        BaselineAssembler::baseline_Move_Register_Register_d40a7(masm, target, arg);
        ArgumentSettingHelper_2dec::Set(masm, args, args_4, args_5);
    }
}

impl ArgumentSettingHelper_2dec {
    #[inline]
    pub unsafe fn Set(masm: *mut BaselineAssembler, arg: i32, args: Register, args_4: Handle_BytecodeArray) {
        let target = StaticCallInterfaceDescriptor_90a0::GetRegisterParameter(3);
        CheckSettingDoesntClobber_Register_Handle_BytecodeArray(target, args, args_4);
        BaselineAssembler::Move(masm, target, arg);
        ArgumentSettingHelper_77ab::Set(masm, args, args_4);
    }
}

impl ArgumentSettingHelper_77ab {
    #[inline]
    pub unsafe fn Set(masm: *mut BaselineAssembler, arg: Register, args: Handle_BytecodeArray) {
        let target = StaticCallInterfaceDescriptor_90a0::GetRegisterParameter(4);
        CheckSettingDoesntClobber_Handle_BytecodeArray(target, args);
        BaselineAssembler::baseline_Move_Register_Register_d40a7(masm, target, arg);
        ArgumentSettingHelper_812b::Set(masm, args);
    }
}

impl ArgumentSettingHelper_812b {
    #[inline]
    pub unsafe fn Set(masm: *mut BaselineAssembler, arg: Handle_BytecodeArray) {
        let target = StaticCallInterfaceDescriptor_90a0::GetRegisterParameter(5);
        CheckSettingDoesntClobber(target);
        BaselineAssembler::Move_Handle_HeapObject(masm, target, Handle_HeapObject::new_BytecodeArray(arg));
    }
}

impl ArgumentSettingHelper_87b4 {
    #[inline]
    pub unsafe fn Set(
        masm: *mut BaselineAssembler,
        arg: crate::src::interpreter::bytecode_register::Register,
        args: Register,
        args_4: u32,
    ) {
        let target = StaticCallInterfaceDescriptor_BinaryOp_BaselineDescriptor::GetRegisterParameter(0);
        CheckSettingDoesntClobber_Register_u32(target, args, args_4);
        BaselineAssembler::baseline_Move_Register_Register_46cee(masm, target, arg);
        ArgumentSettingHelper_ba36::Set(masm, args, args_4);
    }
}

impl ArgumentSettingHelper_ba36 {
    #[inline]
    pub unsafe fn Set(masm: *mut BaselineAssembler, arg: Register, args: u32) {
        let target = StaticCallInterfaceDescriptor_BinaryOp_BaselineDescriptor::GetRegisterParameter(1);
        CheckSettingDoesntClobber_u32(target, args);
        BaselineAssembler::baseline_Move_Register_Register_d40a7(masm, target, arg);
        ArgumentSettingHelper_00c5::Set(masm, args);
    }
}

impl ArgumentSettingHelper_00c5 {
    #[inline]
    pub unsafe fn Set(masm: *mut BaselineAssembler, arg: u32) {
        let target = StaticCallInterfaceDescriptor_BinaryOp_BaselineDescriptor::GetRegisterParameter(2);
        CheckSettingDoesntClobber(target);
        BaselineAssembler::Move(masm, target, arg as i32);
    }
}

impl ArgumentSettingHelper_1fe9 {
    #[inline]
    pub unsafe fn Set(masm: *mut BaselineAssembler, arg: Register, args: Tagged_Smi, args_4: i32) {
        let target = StaticCallInterfaceDescriptor_a0fa::GetRegisterParameter(0);
        CheckSettingDoesntClobber_Tagged_Smi_i32(target, args, args_4);
        BaselineAssembler::baseline_Move_Register_Register_d40a7(masm, target, arg);
        ArgumentSettingHelper_fa3f::Set(masm, args, args_4);
    }
}

impl ArgumentSettingHelper_8b12 {
    #[inline]
    pub unsafe fn Set(
        masm: *mut BaselineAssembler,
        arg: crate::src::interpreter::bytecode_register::Register,
        args: Register,
        args_4: i32,
    ) {
        let target = StaticCallInterfaceDescriptor_a0fa::GetRegisterParameter(0);
        CheckSettingDoesntClobber_Register_i32(target, args, args_4);
        BaselineAssembler::baseline_Move_Register_Register_46cee(masm, target, arg);
        ArgumentSettingHelper_b318::Set(masm, args, args_4);
    }
}

impl ArgumentSettingHelper_b318 {
    #[inline]
    pub unsafe fn Set(masm: *mut BaselineAssembler, arg: Register, args: i32) {
        let target = StaticCallInterfaceDescriptor_a0fa::GetRegisterParameter(1);
        CheckSettingDoesntClobber_i32(target, args);
        BaselineAssembler::baseline_Move_Register_Register_d40a7(masm, target, arg);
        ArgumentSettingHelper_fa92::Set(masm, args);
    }
}

impl ArgumentSettingHelper_fa3f {
    #[inline]
    pub unsafe fn Set(masm: *mut BaselineAssembler, arg: Tagged_Smi, args: i32) {
        let target = StaticCallInterfaceDescriptor_a0fa::GetRegisterParameter(1);
        CheckSettingDoesntClobber_i32(target, args);
        BaselineAssembler::Move_Tagged_Smi(masm, target, arg);
        ArgumentSettingHelper_fa92::Set(masm, args);
    }
}

impl ArgumentSettingHelper_fa92 {
    #[inline]
    pub unsafe fn Set(masm: *mut BaselineAssembler, arg: i32) {
        let target = StaticCallInterfaceDescriptor_a0fa::GetRegisterParameter(2);
        CheckSettingDoesntClobber(target);
        BaselineAssembler::Move(masm, target, arg);
    }
}

impl ArgumentSettingHelper_9ed3 {
    #[inline]
    pub unsafe fn Set(masm: *mut BaselineAssembler, arg: Register, args: u32, args_4: RootIndex, args_5: RegisterList) {
        let target = StaticCallInterfaceDescriptor_CallTrampolineDescriptor::GetRegisterParameter(0);
        CheckSettingDoesntClobber_u32_RootIndex_RegisterList(target, args, args_4, args_5);
        BaselineAssembler::baseline_Move_Register_Register_d40a7(masm, target, arg);
        ArgumentSettingHelper_24c6::Set(masm, args, args_4, args_5);
    }
}

impl ArgumentSettingHelper_24c6 {
    #[inline]
    pub unsafe fn Set(masm: *mut BaselineAssembler, arg: u32, args: RootIndex, args_4: RegisterList) {
        let target = StaticCallInterfaceDescriptor_CallTrampolineDescriptor::GetRegisterParameter(1);
        CheckSettingDoesntClobber_RootIndex_RegisterList(target, args, args_4);
        BaselineAssembler::Move(masm, target, arg as i32);
        ArgumentSettingHelper_43d1::Set(masm, args, args_4);
    }
}

impl ArgumentSettingHelper_9818 {
    #[inline]
    pub unsafe fn Set(
        masm: *mut BaselineAssembler,
        arg: crate::src::interpreter::bytecode_register::Register,
        args: u32,
        args_4: u32,
        args_5: RootIndex,
        args_6: crate::src::interpreter::bytecode_register::Register,
        args_7: crate::src::interpreter::bytecode_register::Register,
    ) {
        let target = StaticCallInterfaceDescriptor_1a87::GetRegisterParameter(0);
        CheckSettingDoesntClobber_u32_u32_781d(target, args, args_4, args_5, args_6, args_7);
        BaselineAssembler::baseline_Move_Register_Register_46cee(masm, target, arg);
        ArgumentSettingHelper_3df2::Set(masm, args, args_4, args_5, args_6, args_7);
    }
}

impl ArgumentSettingHelper_dfdb {
    #[inline]
    pub unsafe fn Set(
        masm: *mut BaselineAssembler,
        arg: crate::src::interpreter::bytecode_register::Register,
        args: u32,
        args_4: u32,
        args_5: RootIndex,
        args_6: crate::src::interpreter::bytecode_register::Register,
    ) {
        let target = StaticCallInterfaceDescriptor_1a87::GetRegisterParameter(0);
        CheckSettingDoesntClobber_u32_u32_RootIndex_Register(target, args, args_4, args_5, args_6);
        BaselineAssembler::baseline_Move_Register_Register_46cee(masm, target, arg);
        ArgumentSettingHelper_65a6::Set(masm, args, args_4, args_5, args_6);
    }
}

impl ArgumentSettingHelper_2471 {
    #[inline]
    pub unsafe fn Set(
        masm: *mut BaselineAssembler,
        arg: crate::src::interpreter::bytecode_register::Register,
        args: u32,
        args_4: u32,
        args_5: RootIndex,
        args_6: RegisterList,
    ) {
        let target = StaticCallInterfaceDescriptor_1a87::GetRegisterParameter(0);
        CheckSettingDoesntClobber_u32_u32_RootIndex_RegisterList(target, args, args_4, args_5, args_6);
        BaselineAssembler::baseline_Move_Register_Register_46cee(masm, target, arg);
        ArgumentSettingHelper_832d::Set(masm, args, args_4, args_5, args_6);
    }
}

impl ArgumentSettingHelper_c6c5 {
    #[inline]
    pub unsafe fn Set(
        masm: *mut BaselineAssembler,
        arg: crate::src::interpreter::bytecode_register::Register,
        args: u32,
        args_4: u32,
        args_5: RootIndex,
    ) {
        let target = StaticCallInterfaceDescriptor_1a87::GetRegisterParameter(0);
        CheckSettingDoesntClobber_u32_u32_RootIndex(target, args, args_4, args_5);
        BaselineAssembler::baseline_Move_Register_Register_46cee(masm, target, arg);
        ArgumentSettingHelper_0a27::Set(masm, args, args_4, args_5);
    }
}

impl ArgumentSettingHelper_9d0b {
    #[inline]
    pub unsafe fn Set(
        masm: *mut BaselineAssembler,
        arg: crate::src::interpreter::bytecode_register::Register,
        args: u32,
        args_4: u32,
        args_5: crate::src::interpreter::bytecode_register::Register,
        args_6: crate::src::interpreter::bytecode_register::Register,
        args_7: crate::src::interpreter::bytecode_register::Register,
    ) {
        let target = StaticCallInterfaceDescriptor_1a87::GetRegisterParameter(0);
        CheckSettingDoesntClobber_u32_u32_Register_7e8c(target, args, args_4, args_5, args_6, args_7);
        BaselineAssembler::baseline_Move_Register_Register_46cee(masm, target, arg);
        ArgumentSettingHelper_061b::Set(masm, args, args_4, args_5, args_6, args_7);
    }
}

impl ArgumentSettingHelper_2e92 {
    #[inline]
    pub unsafe fn Set(
        masm: *mut BaselineAssembler,
        arg: crate::src::interpreter::bytecode_register::Register,
        args: u32,
        args_4: u32,
        args_5: crate::src::interpreter::bytecode_register::Register,
        args_6: crate::src::interpreter::bytecode_register::Register,
    ) {
        let target = StaticCallInterfaceDescriptor_1a87::GetRegisterParameter(0);
        CheckSettingDoesntClobber_u32_u32_Register_Register(target, args, args_4, args_5, args_6);
        BaselineAssembler::baseline_Move_Register_Register_46cee(masm, target, arg);
        ArgumentSettingHelper_84b9::Set(masm, args, args_4, args_5, args_6);
    }
}

impl ArgumentSettingHelper_6716 {
    #[inline]
    pub unsafe fn Set(
        masm: *mut BaselineAssembler,
        arg: crate::src::interpreter::bytecode_register::Register,
        args: u32,
        args_4: u32,
        args_5: crate::src::interpreter::bytecode_register::Register,
    ) {
        let target = StaticCallInterfaceDescriptor_1a87::GetRegisterParameter(0);
        CheckSettingDoesntClobber_u32_u32_Register(target, args, args_4, args_5);
        BaselineAssembler::baseline_Move_Register_Register_46cee(masm, target, arg);
        ArgumentSettingHelper_fa37::Set(masm, args, args_4, args_5);
    }
}

impl ArgumentSettingHelper_7b60 {
    #[inline]
    pub unsafe fn Set(
        masm: *mut BaselineAssembler,
        arg: crate::src::interpreter::bytecode_register::Register,
        args: u32,
        args_4: u32,
        args_5: RegisterList,
    ) {
        let target = StaticCallInterfaceDescriptor_1a87::GetRegisterParameter(0);
        CheckSettingDoesntClobber_u32_u32_RegisterList(target, args, args_4, args_5);
        BaselineAssembler::baseline_Move_Register_Register_46cee(masm, target, arg);
        ArgumentSettingHelper_613f::Set(masm, args, args_4, args_5);
    }
}

impl ArgumentSettingHelper_3df2 {
    #[inline]
    pub unsafe fn Set(
        masm: *mut BaselineAssembler,
        arg: u32,
        args: u32,
        args_4: RootIndex,
        args_5: crate::src::interpreter::bytecode_register::Register,
        args_6: crate::src::interpreter::bytecode_register::Register,
    ) {
        let target = StaticCallInterfaceDescriptor_1a87::GetRegisterParameter(1);
        CheckSettingDoesntClobber_u32_RootIndex_Register_Register(target, args, args_4, args_5, args_6);
        BaselineAssembler::Move(masm, target, arg as i32);
        ArgumentSettingHelper_e3da::Set(masm, args, args_4, args_5, args_6);
    }
}

impl ArgumentSettingHelper_65a6 {
    #[inline]
    pub unsafe fn Set(
        masm: *mut BaselineAssembler,
        arg: u32,
        args: u32,
        args_4: RootIndex,
        args_5: crate::src::interpreter::bytecode_register::Register,
    ) {
        let target = StaticCallInterfaceDescriptor_1a87::GetRegisterParameter(1);
        CheckSettingDoesntClobber_u32_RootIndex_Register(target, args, args_4, args_5);
        BaselineAssembler::Move(masm, target, arg as i32);
        ArgumentSettingHelper_0477::Set(masm, args, args_4, args_5);
    }
}

impl ArgumentSettingHelper_832d {
    #[inline]
    pub unsafe fn Set(masm: *mut BaselineAssembler, arg: u32, args: u32, args_4: RootIndex, args_5: RegisterList) {
        let target = StaticCallInterfaceDescriptor_1a87::GetRegisterParameter(1);
        CheckSettingDoesntClobber_u32_RootIndex_RegisterList(target, args, args_4, args_5);
        BaselineAssembler::Move(masm, target, arg as i32);
        ArgumentSettingHelper_184f::Set(masm, args, args_4, args_5);
    }
}

impl ArgumentSettingHelper_0a27 {
    #[inline]
    pub unsafe fn Set(masm: *mut BaselineAssembler, arg: u32, args: u32, args_4: RootIndex) {
        let target = StaticCallInterfaceDescriptor_1a87::GetRegisterParameter(1);
        CheckSettingDoesntClobber_u32_RootIndex(target, args, args_4);
        BaselineAssembler::Move(masm, target, arg as i32);
        ArgumentSettingHelper_8331::Set(masm, args, args_4);
    }
}

impl ArgumentSettingHelper_061b {
    #[inline]
    pub unsafe fn Set(
        masm: *mut BaselineAssembler,
        arg: u32,
        args: u32,
        args_4: crate::src::interpreter::bytecode_register::Register,
        args_5: crate::src::interpreter::bytecode_register::Register,
        args_6: crate::src::interpreter::bytecode_register::Register,
    ) {
        let target = StaticCallInterfaceDescriptor_1a87::GetRegisterParameter(1);
        CheckSettingDoesntClobber_u32_Register_Register_Register(target, args, args_4, args_5, args_6);
        BaselineAssembler::Move(masm, target, arg as i32);
        ArgumentSettingHelper_06b6::Set(masm, args, args_4, args_5, args_6);
    }
}

impl ArgumentSettingHelper_84b9 {
    #[inline]
    pub unsafe fn Set(
        masm: *mut BaselineAssembler,
        arg: u32,
        args: u32,
        args_4: crate::src::interpreter::bytecode_register::Register,
        args_5: crate::src::interpreter::bytecode_register::Register,
    ) {
        let target = StaticCallInterfaceDescriptor_1a87::GetRegisterParameter(1);
        CheckSettingDoesntClobber_u32_Register_Register(target, args, args_4, args_5);
        BaselineAssembler::Move(masm, target, arg as i32);
        ArgumentSettingHelper_d272::Set(masm, args, args_4, args_5);
    }
}

impl ArgumentSettingHelper_fa37 {
    #[inline]
    pub unsafe fn Set(
        masm: *mut BaselineAssembler,
        arg: u32,
        args: u32,
        args_4: crate::src::interpreter::bytecode_register::Register,
    ) {
        let target = StaticCallInterfaceDescriptor_1a87::GetRegisterParameter(1);
        CheckSettingDoesntClobber_u32_Register(target, args, args_4);
        BaselineAssembler::Move(masm, target, arg as i32);
        ArgumentSettingHelper_97d6::Set(masm, args, args_4);
    }
}

impl ArgumentSettingHelper_613f {
    #[inline]
    pub unsafe fn Set(masm: *mut BaselineAssembler, arg: u32, args: u32, args_4: RegisterList) {
        let target = StaticCallInterfaceDescriptor_1a87::GetRegisterParameter(1);
        CheckSettingDoesntClobber_u32_RegisterList(target, args, args_4);
        BaselineAssembler::Move(masm, target, arg as i32);
        ArgumentSettingHelper_b16b::Set(masm, args, args_4);
    }
}

impl ArgumentSettingHelper_e3da {
    #[inline]
    pub unsafe fn Set(
        masm: *mut BaselineAssembler,
        arg: u32,
        args: RootIndex,
        args_4: crate::src::interpreter::bytecode_register::Register,
        args_5: crate::src::interpreter::bytecode_register::Register,
    ) {
        let target = StaticCallInterfaceDescriptor_1a87::GetRegisterParameter(2);
        CheckSettingDoesntClobber_RootIndex_Register_Register(target, args, args_4, args_5);
        BaselineAssembler::Move(masm, target, arg as i32);
        ArgumentSettingHelper_923c::Set(masm, args, args_4, args_5);
    }
}

impl ArgumentSettingHelper_0477 {
    #[inline]
    pub unsafe fn Set(
        masm: *mut BaselineAssembler,
        arg: u32,
        args: RootIndex,
        args_4: crate::src::interpreter::bytecode_register::Register,
    ) {
        let target = StaticCallInterfaceDescriptor_1a87::GetRegisterParameter(2);
        CheckSettingDoesntClobber_RootIndex_Register(target, args, args_4);
        BaselineAssembler::Move(masm, target, arg as i32);
        ArgumentSettingHelper_5376::Set(masm, args, args_4);
    }
}

impl ArgumentSettingHelper_184f {
    #[inline]
    pub unsafe fn Set(masm: *mut BaselineAssembler, arg: u32, args: RootIndex, args_4: RegisterList) {
        let target = StaticCallInterfaceDescriptor_1a87::GetRegisterParameter(2);
        CheckSettingDoesntClobber_RootIndex_RegisterList(target, args, args_4);
        BaselineAssembler::Move(masm, target, arg as i32);
        ArgumentSettingHelper_6dee::Set(masm, args, args_4);
    }
}

impl ArgumentSettingHelper_8331 {
    #[inline]
    pub unsafe fn Set(masm: *mut BaselineAssembler, arg: u32, args: RootIndex) {
        let target = StaticCallInterfaceDescriptor_1a87::GetRegisterParameter(2);
        CheckSettingDoesntClobber_RootIndex(target, args);
        BaselineAssembler::Move(masm, target, arg as i32);
        ArgumentSettingHelper_8702::Set(masm, args);
    }
}

impl ArgumentSettingHelper_06b6 {
    #[inline]
    pub unsafe fn Set(
        masm: *mut BaselineAssembler,
        arg: u32,
        args: crate::src::interpreter::bytecode_register::Register,
        args_4: crate::src::interpreter::bytecode_register::Register,
        args_5: crate::src::interpreter::bytecode_register::Register,
    ) {
        let target = StaticCallInterfaceDescriptor_1a87::GetRegisterParameter(2);
        CheckSettingDoesntClobber_Register_Register_Register(target, args, args_4, args_5);
        BaselineAssembler::Move(masm, target, arg as i32);
        ArgumentSettingHelper_df63::Set(masm, args, args_4, args_5);
    }
}

impl ArgumentSettingHelper_d272 {
    #[inline]
    pub unsafe fn Set(
        masm: *mut BaselineAssembler,
        arg: u32,
        args: crate::src::interpreter::bytecode_register::Register,
        args_4: crate::src::interpreter::bytecode_register::Register,
    ) {
        let target = StaticCallInterfaceDescriptor_1a87::GetRegisterParameter(2);
        CheckSettingDoesntClobber_Register_Register(target, args, args_4);
        BaselineAssembler::Move(masm, target, arg as i32);
        ArgumentSettingHelper_9143::Set(masm, args, args_4);
    }
}

impl ArgumentSettingHelper_97d6 {
    #[inline]
    pub unsafe fn Set(
        masm: *mut BaselineAssembler,
        arg: u32,
        args: crate::src::interpreter::bytecode_register::Register,
    ) {
        let target = StaticCallInterfaceDescriptor_1a87::GetRegisterParameter(2);
        detail_CheckSettingDoesntClobber_Register_Register_Register_189_7cab9(target, args);
        BaselineAssembler::Move(masm, target, arg as i32);
        ArgumentSettingHelper_cf26::Set(masm, args);
    }
}

impl ArgumentSettingHelper_b16b {
    #[inline]
    pub unsafe fn Set(masm: *mut BaselineAssembler, arg: u32, args: RegisterList) {
        let target = StaticCallInterfaceDescriptor_1a87::GetRegisterParameter(2);
        CheckSettingDoesntClobber_RegisterList(target, args);
        BaselineAssembler::Move(masm, target, arg as i32);
        ArgumentSettingHelper_9c56::Set(masm, args);
    }
}

impl ArgumentSettingHelper_e5ef {
    #[inline]
    pub unsafe fn Set(
        masm: *mut BaselineAssembler,
        arg: crate::src::interpreter::bytecode_register::Register,
        args: u32,
        args_4: RootIndex,
        args_5: crate::src::interpreter::bytecode_register::Register,
        args_6: crate::src::interpreter::bytecode_register::Register,
    ) {
        let target = StaticCallInterfaceDescriptor_ab56::GetRegisterParameter(0);
        CheckSettingDoesntClobber_u32_RootIndex_Register_Register(target, args, args_4, args_5, args_6);
        BaselineAssembler::baseline_Move_Register_Register_46cee(masm, target, arg);
        ArgumentSettingHelper_4c66::Set(masm, args, args_4, args_5, args_6);
    }
}

impl ArgumentSettingHelper_ae64 {
    #[inline]
    pub unsafe fn Set(
        masm: *mut BaselineAssembler,
        arg: crate::src::interpreter::bytecode_register::Register,
        args: u32,
        args_4: RootIndex,
        args_5: crate::src::interpreter::bytecode_register::Register,
    ) {
        let target = StaticCallInterfaceDescriptor_ab56::GetRegisterParameter(0);
        CheckSettingDoesntClobber_u32_RootIndex_Register(target, args, args_4, args_5);
        BaselineAssembler::baseline_Move_Register_Register_46cee(masm, target, arg);
        ArgumentSettingHelper_a1ef::Set(masm, args, args_4, args_5);
    }
}

impl ArgumentSettingHelper_009d {
    #[inline]
    pub unsafe fn Set(
        masm: *mut BaselineAssembler,
        arg: crate::src::interpreter::bytecode_register::Register,
        args: u32,
        args_4: RootIndex,
        args_5: RegisterList,
    ) {
        let target = StaticCallInterfaceDescriptor_ab56::GetRegisterParameter(0);
        CheckSettingDoesntClobber_u32_RootIndex_RegisterList(target, args, args_4, args_5);
        BaselineAssembler::baseline_Move_Register_Register_46cee(masm, target, arg);
        ArgumentSettingHelper_4316::Set(masm, args, args_4, args_5);
    }
}

impl ArgumentSettingHelper_5493 {
    #[inline]
    pub unsafe fn Set(
        masm: *mut BaselineAssembler,
        arg: crate::src::interpreter::bytecode_register::Register,
        args: u32,
        args_4: RootIndex,
    ) {
        let target = StaticCallInterfaceDescriptor_ab56::GetRegisterParameter(0);
        CheckSettingDoesntClobber_u32_RootIndex(target, args, args_4);
        BaselineAssembler::baseline_Move_Register_Register_46cee(masm, target, arg);
        ArgumentSettingHelper_1e3a::Set(masm, args, args_4);
    }
}

impl ArgumentSettingHelper_8e6b {
    #[inline]
    pub unsafe fn Set(
        masm: *mut BaselineAssembler,
        arg: crate::src::interpreter::bytecode_register::Register,
        args: u32,
        args_4: crate::src::interpreter::bytecode_register::Register,
        args_5: crate::src::interpreter::bytecode_register::Register,
        args_6: crate::src::interpreter::bytecode_register::Register,
    ) {
        let target = StaticCallInterfaceDescriptor_ab56::GetRegisterParameter(0);
        CheckSettingDoesntClobber_u32_Register_Register_Register(target, args, args_4, args_5, args_6);
        BaselineAssembler::baseline_Move_Register_Register_46cee(masm, target, arg);
        ArgumentSettingHelper_e570::Set(masm, args, args_4, args_5, args_6);
    }
}

impl ArgumentSettingHelper_db74 {
    #[inline]
    pub unsafe fn Set(
        masm: *mut BaselineAssembler,
        arg: crate::src::interpreter::bytecode_register::Register,
        args: u32,
        args_4: crate::src::interpreter::bytecode_register::Register,
        args_5: crate::src::interpreter::bytecode_register::Register,
    ) {
        let target = StaticCallInterfaceDescriptor_ab56::GetRegisterParameter(0);
        CheckSettingDoesntClobber_u32_Register_Register(target, args, args_4, args_5);
        BaselineAssembler::baseline_Move_Register_Register_46cee(masm, target, arg);
        ArgumentSettingHelper_da2a::Set(masm, args, args_4, args_5);
    }
}

impl ArgumentSettingHelper_bff7 {
    #[inline]
    pub unsafe fn Set(
        masm: *mut BaselineAssembler,
        arg: crate::src::interpreter::bytecode_register::Register,
        args: u32,
        args_4: crate::src::interpreter::bytecode_register::Register,
    ) {
        let target = StaticCallInterfaceDescriptor_ab56::GetRegisterParameter(0);
        CheckSettingDoesntClobber_u32_Register(target, args, args_4);
        BaselineAssembler::baseline_Move_Register_Register_46cee(masm, target, arg);
        ArgumentSettingHelper_4997::Set(masm, args, args_4);
    }
}

impl ArgumentSettingHelper_5e31 {
    #[inline]
    pub unsafe fn Set(
        masm: *mut BaselineAssembler,
        arg: crate::src::interpreter::bytecode_register::Register,
        args: u32,
        args_4: RegisterList,
    ) {
        let target = StaticCallInterfaceDescriptor_ab56::GetRegisterParameter(0);
        CheckSettingDoesntClobber_u32_RegisterList(target, args, args_4);
        BaselineAssembler::baseline_Move_Register_Register_46cee(masm, target, arg);
        ArgumentSettingHelper_bd68::Set(masm, args, args_4);
    }
}

impl ArgumentSettingHelper_4c66 {
    #[inline]
    pub unsafe fn Set(
        masm: *mut BaselineAssembler,
        arg: u32,
        args: RootIndex,
        args_4: crate::src::interpreter::bytecode_register::Register,
        args_5: crate::src::interpreter::bytecode_register::Register,
    ) {
        let target = StaticCallInterfaceDescriptor_ab56::GetRegisterParameter(1);
        CheckSettingDoesntClobber_RootIndex_Register_Register(target, args, args_4, args_5);
        BaselineAssembler::Move(masm, target, arg as i32);
        ArgumentSettingHelper_cc8a::Set(masm, args, args_4, args_5);
    }
}

impl ArgumentSettingHelper_a1ef {
    #[inline]
    pub unsafe fn Set(
        masm: *mut BaselineAssembler,
        arg: u32,
        args: RootIndex,
        args_4: crate::src::interpreter::bytecode_register::Register,
    ) {
        let target = StaticCallInterfaceDescriptor_ab56::GetRegisterParameter(1);
        CheckSettingDoesntClobber_RootIndex_Register(target, args, args_4);
        BaselineAssembler::Move(masm, target, arg as i32);
        ArgumentSettingHelper_4d04::Set(masm, args, args_4);
    }
}

impl ArgumentSettingHelper_4316 {
    #[inline]
    pub unsafe fn Set(masm: *mut BaselineAssembler, arg: u32, args: RootIndex, args_4: RegisterList) {
        let target = StaticCallInterfaceDescriptor_ab56::GetRegisterParameter(1);
        CheckSettingDoesntClobber_RootIndex_RegisterList(target, args, args_4);
        BaselineAssembler::Move(masm, target, arg as i32);
        ArgumentSettingHelper_667c::Set(masm, args, args_4);
    }
}

impl ArgumentSettingHelper_1e3a {
    #[inline]
    pub unsafe fn Set(masm: *mut BaselineAssembler, arg: u32, args: RootIndex) {
        let target = StaticCallInterfaceDescriptor_ab56::GetRegisterParameter(1);
        CheckSettingDoesntClobber_RootIndex(target, args);
        BaselineAssembler::Move(masm, target, arg as i32);
        ArgumentSettingHelper_8ac9::Set(masm, args);
    }
}

impl ArgumentSettingHelper_e570 {
    #[inline]
    pub unsafe fn Set(
        masm: *mut BaselineAssembler,
        arg: u32,
        args: crate::src::interpreter::bytecode_register::Register,
        args_4: crate::src::interpreter::bytecode_register::Register,
        args_5: crate::src::interpreter::bytecode_register::Register,
    ) {
        let target = StaticCallInterfaceDescriptor_ab56::GetRegisterParameter(1);
        CheckSettingDoesntClobber_Register_Register_Register(target, args, args_4, args_5);
        BaselineAssembler::Move(masm, target, arg as i32);
        ArgumentSettingHelper_550e::Set(masm, args, args_4, args_5);
    }
}

impl ArgumentSettingHelper_da2a {
    #[inline]
    pub unsafe fn Set(
        masm: *mut BaselineAssembler,
        arg: u32,
        args: crate::src::interpreter::bytecode_register::Register,
        args_4: crate::src::interpreter::bytecode_register::Register,
    ) {
        let target = StaticCallInterfaceDescriptor_ab56::GetRegisterParameter(1);
        CheckSettingDoesntClobber_Register_Register(target, args, args_4);
        BaselineAssembler::Move(masm, target, arg as i32);
        ArgumentSettingHelper_4cfd::Set(masm, args, args_4);
    }
}

impl ArgumentSettingHelper_4997 {
    #[inline]
    pub unsafe fn Set(
        masm: *mut BaselineAssembler,
        arg: u32,
        args: crate::src::interpreter::bytecode_register::Register,
    ) {
        let target = StaticCallInterfaceDescriptor_ab56::GetRegisterParameter(1);
        detail_CheckSettingDoesntClobber_Register_Register_Register_189_7cab9(target, args);
        BaselineAssembler::Move(masm, target, arg as i32);
        ArgumentSettingHelper_1709::Set(masm, args);
    }
}

impl ArgumentSettingHelper_bd68 {
    #[inline]
    pub unsafe fn Set(masm: *mut BaselineAssembler, arg: u32, args: RegisterList) {
        let target = StaticCallInterfaceDescriptor_ab56::GetRegisterParameter(1);
        CheckSettingDoesntClobber_RegisterList(target, args);
        BaselineAssembler::Move(masm, target, arg as i32);
        ArgumentSettingHelper_5d04::Set(masm, args);
    }
}

impl ArgumentSettingHelper_c252 {
    #[inline]
    pub unsafe fn Set(
        masm: *mut BaselineAssembler,
        arg: crate::src::interpreter::bytecode_register::Register,
        args: u32,
        args_4: crate::src::interpreter::bytecode_register::Register,
        args_5: u32,
        args_6: RegisterList,
    ) {
        let target = StaticCallInterfaceDescriptor_d1c3::GetRegisterParameter(0);
        CheckSettingDoesntClobber_u32_Register_u32_RegisterList(target, args, args_4, args_5, args_6);
        BaselineAssembler::baseline_Move_Register_Register_46cee(masm, target, arg);
        ArgumentSettingHelper_97c8::Set(masm, args, args_4, args_5, args_6);
    }
}

impl ArgumentSettingHelper_97c8 {
    #[inline]
    pub unsafe fn Set(
        masm: *mut BaselineAssembler,
        arg: u32,
        args: crate::src::interpreter::bytecode_register::Register,
        args_4: u32,
        args_5: RegisterList,
    ) {
        let target = StaticCallInterfaceDescriptor_d1c3::GetRegisterParameter(1);
        CheckSettingDoesntClobber_Register_u32_RegisterList(target, args, args_4, args_5);
        BaselineAssembler::Move(masm, target, arg as i32);
        ArgumentSettingHelper_4ca2::Set(masm, args, args_4, args_5);
    }
}

impl ArgumentSettingHelper_4ca2 {
    #[inline]
    pub unsafe fn Set(
        masm: *mut BaselineAssembler,
        arg: crate::src::interpreter::bytecode_register::Register,
        args: u32,
        args_4: RegisterList,
    ) {
        let target = StaticCallInterfaceDescriptor_d1c3::GetRegisterParameter(2);
        CheckSettingDoesntClobber_u32_RegisterList(target, args, args_4);
        BaselineAssembler::baseline_Move_Register_Register_46cee(masm, target, arg);
        ArgumentSettingHelper_4ef8::Set(masm, args, args_4);
    }
}

impl ArgumentSettingHelper_4ef8 {
    #[inline]
    pub unsafe fn Set(masm: *mut BaselineAssembler, arg: u32, args: RegisterList) {
        let target = StaticCallInterfaceDescriptor_d1c3::GetRegisterParameter(3);
        CheckSettingDoesntClobber_RegisterList(target, args);
        BaselineAssembler::Move(masm, target, arg as i32);
        ArgumentSettingHelper_6c3c::Set(masm, args);
    }
}

impl ArgumentSettingHelper_9699 {
    #[inline]
    pub unsafe fn Set(
        masm: *mut BaselineAssembler,
        arg: crate::src::interpreter::bytecode_register::Register,
        args: Tagged_Smi,
        args_4: Tagged_TaggedIndex,
    ) {
        let target = StaticCallInterfaceDescriptor_CloneObjectBaselineDescriptor::GetRegisterParameter(0);
        CheckSettingDoesntClobber_Tagged_Smi_Tagged_TaggedIndex(target, args, args_4);
        BaselineAssembler::baseline_Move_Register_Register_46cee(masm, target, arg);
        ArgumentSettingHelper_7955::Set(masm, args, args_4);
    }
}

impl ArgumentSettingHelper_7955 {
    #[inline]
    pub unsafe fn Set(masm: *mut BaselineAssembler, arg: Tagged_Smi, args: Tagged_TaggedIndex) {
        let target = StaticCallInterfaceDescriptor_CloneObjectBaselineDescriptor::GetRegisterParameter(1);
        CheckSettingDoesntClobber_Tagged_TaggedIndex(target, args);
        BaselineAssembler::Move_Tagged_Smi(masm, target, arg);
        ArgumentSettingHelper_20bf::Set(masm, args);
    }
}

impl ArgumentSettingHelper_20bf {
    #[inline]
    pub unsafe fn Set(masm: *mut BaselineAssembler, arg: Tagged_TaggedIndex) {
        let target = StaticCallInterfaceDescriptor_CloneObjectBaselineDescriptor::GetRegisterParameter(2);
        CheckSettingDoesntClobber(target);
        BaselineAssembler::Move_Tagged_TaggedIndex(masm, target, arg);
    }
}

impl ArgumentSettingHelper_5a78 {
    #[inline]
    pub unsafe fn Set(
        masm: *mut BaselineAssembler,
        arg: crate::src::interpreter::bytecode_register::Register,
        args: Register,
        args_4: u32,
    ) {
        let target = StaticCallInterfaceDescriptor_Compare_BaselineDescriptor::GetRegisterParameter(0);
        CheckSettingDoesntClobber_Register_u32(target, args, args_4);
        BaselineAssembler::baseline_Move_Register_Register_46cee(masm, target, arg);
        ArgumentSettingHelper_a30a::Set(masm, args, args_4);
    }
}

impl ArgumentSettingHelper_a30a {
    #[inline]
    pub unsafe fn Set(masm: *mut BaselineAssembler, arg: Register, args: u32) {
        let target = StaticCallInterfaceDescriptor_Compare_BaselineDescriptor::GetRegisterParameter(1);
        CheckSettingDoesntClobber_u32(target, args);
        BaselineAssembler::baseline_Move_Register_Register_d40a7(masm, target, arg);
        ArgumentSettingHelper_feb6::Set(masm, args);
    }
}

impl ArgumentSettingHelper_feb6 {
    #[inline]
    pub unsafe fn Set(masm: *mut BaselineAssembler, arg: u32) {
        let target = StaticCallInterfaceDescriptor_Compare_BaselineDescriptor::GetRegisterParameter(2);
        CheckSettingDoesntClobber(target);
        BaselineAssembler::Move(masm, target, arg as i32);
    }
}

impl ArgumentSettingHelper_9af4 {
    #[inline]
    pub unsafe fn Set(
        masm: *mut BaselineAssembler,
        arg: crate::src::interpreter::bytecode_register::Register,
        args: Register,
        args_4: i32,
    ) {
        let target = StaticCallInterfaceDescriptor_dcd0::GetRegisterParameter(0);
        CheckSettingDoesntClobber_Register_i32(target, args, args_4);
        BaselineAssembler::baseline_Move_Register_Register_46cee(masm, target, arg);
        ArgumentSettingHelper_bdca::Set(masm, args, args_4);
    }
}

impl ArgumentSettingHelper_bdca {
    #[inline]
    pub unsafe fn Set(masm: *mut BaselineAssembler, arg: Register, args: i32) {
        let target = StaticCallInterfaceDescriptor_dcd0::GetRegisterParameter(1);
        CheckSettingDoesntClobber_i32(target, args);
        BaselineAssembler::baseline_Move_Register_Register_d40a7(masm, target, arg);
        ArgumentSettingHelper_9e3d::Set(masm, args);
    }
}

impl ArgumentSettingHelper_9e3d {
    #[inline]
    pub unsafe fn Set(masm: *mut BaselineAssembler, arg: i32) {
        let target = StaticCallInterfaceDescriptor_dcd0::GetRegisterParameter(2);
        CheckSettingDoesntClobber(target);
        BaselineAssembler::Move(masm, target, arg);
    }
}

impl ArgumentSettingHelper_931c {
    #[inline]
    pub unsafe fn Set(
        masm: *mut BaselineAssembler,
        arg: crate::src::interpreter::bytecode_register::Register,
        args: Register,
        args_4: Tagged_TaggedIndex,
    ) {
        let target = StaticCallInterfaceDescriptor_df21::GetRegisterParameter(0);
        detail_CheckSettingDoesntClobber_Register_Tagged_TaggedIndex_Register_Register_Tagged_TaggedIndex_189_d3c2a(
            target, args, args_4,
        );
        BaselineAssembler::baseline_Move_Register_Register_46cee(masm, target, arg);
        ArgumentSettingHelper_ad74::Set(masm, args, args_4);
    }
}

impl ArgumentSettingHelper_ad74 {
    #[inline]
    pub unsafe fn Set(masm: *mut BaselineAssembler, arg: Register, args: Tagged_TaggedIndex) {
        let target = StaticCallInterfaceDescriptor_df21::GetRegisterParameter(1);
        CheckSettingDoesntClobber_Tagged_TaggedIndex(target, args);
        BaselineAssembler::baseline_Move_Register_Register_d40a7(masm, target, arg);
        ArgumentSettingHelper_c70b::Set(masm, args);
    }
}

impl ArgumentSettingHelper_c70b {
    #[inline]
    pub unsafe fn Set(masm: *mut BaselineAssembler, arg: Tagged_TaggedIndex) {
        let target = StaticCallInterfaceDescriptor_df21::GetRegisterParameter(2);
        CheckSettingDoesntClobber(target);
        BaselineAssembler::Move_Tagged_TaggedIndex(masm, target, arg);
    }
}

impl ArgumentSettingHelper_79fc {
    #[inline]
    pub unsafe fn Set(
        masm: *mut BaselineAssembler,
        arg: crate::src::interpreter::bytecode_register::Register,
        args: Register,
        args_4: u32,
        args_5: crate::src::interpreter::bytecode_register::Register,
        args_6: Tagged_TaggedIndex,
        args_7: RootIndex,
        args_8: RegisterList,
    ) {
        let target = StaticCallInterfaceDescriptor_d798::GetRegisterParameter(0);
        CheckSettingDoesntClobber_Register_u32_1adf(target, args, args_4, args_5, args_6, args_7, args_8);
        BaselineAssembler::baseline_Move_Register_Register_46cee(masm, target, arg);
        ArgumentSettingHelper_b41f::Set(masm, args, args_4, args_5, args_6, args_7, args_8);
    }
}

impl ArgumentSettingHelper_b41f {
    #[inline]
    pub unsafe fn Set(
        masm: *mut BaselineAssembler,
        arg: Register,
        args: u32,
        args_4: crate::src::interpreter::bytecode_register::Register,
        args_5: Tagged_TaggedIndex,
        args_6: RootIndex,
        args_7: RegisterList,
    ) {
        let target = StaticCallInterfaceDescriptor_d798::GetRegisterParameter(1);
        CheckSettingDoesntClobber_u32_Register_4b0c(target, args, args_4, args_5, args_6, args_7);
        BaselineAssembler::baseline_Move_Register_Register_d40a7(masm, target, arg);
        ArgumentSettingHelper_5912::Set(masm, args, args_4, args_5, args_6, args_7);
    }
}

impl ArgumentSettingHelper_5912 {
    #[inline]
    pub unsafe fn Set(
        masm: *mut BaselineAssembler,
        arg: u32,
        args: crate::src::interpreter::bytecode_register::Register,
        args_4: Tagged_TaggedIndex,
        args_5: RootIndex,
        args_6: RegisterList,
    ) {
        let target = StaticCallInterfaceDescriptor_d798::GetRegisterParameter(2);
        CheckSettingDoesntClobber_Register_9724(target, args, args_4, args_5, args_6);
        BaselineAssembler::Move(masm, target, arg as i32);
        ArgumentSettingHelper_066d::Set(masm, args, args_4, args_5, args_6);
    }
}

impl ArgumentSettingHelper_066d {
    #[inline]
    pub unsafe fn Set(
        masm: *mut BaselineAssembler,
        arg: crate::src::interpreter::bytecode_register::Register,
        args: Tagged_TaggedIndex,
        args_4: RootIndex,
        args_5: RegisterList,
    ) {
        let target = StaticCallInterfaceDescriptor_d798::GetRegisterParameter(3);
        CheckSettingDoesntClobber_9814(target, args, args_4, args_5);
        BaselineAssembler::baseline_Move_Register_Register_46cee(masm, target, arg);
        ArgumentSettingHelper_422b::Set(masm, args, args_4, args_5);
    }
}

impl ArgumentSettingHelper_422b {
    #[inline]
    pub unsafe fn Set(masm: *mut BaselineAssembler, arg: Tagged_TaggedIndex, args: RootIndex, args_4: RegisterList) {
        let target = StaticCallInterfaceDescriptor_d798::GetRegisterParameter(4);
        CheckSettingDoesntClobber_RootIndex_RegisterList(target, args, args_4);
        BaselineAssembler::Move_Tagged_TaggedIndex(masm, target, arg);
        ArgumentSettingHelper_d55d::Set(masm, args, args_4);
    }
}

impl ArgumentSettingHelper_3511 {
    #[inline]
    pub unsafe fn Set(
        masm: *mut BaselineAssembler,
        arg: crate::src::interpreter::bytecode_register::Register,
        args: Register,
        args_4: u32,
        args_5: u32,
        args_6: RootIndex,
        args_7: RegisterList,
    ) {
        let target = StaticCallInterfaceDescriptor_Construct_BaselineDescriptor::GetRegisterParameter(0);
        CheckSettingDoesntClobber_Register_u32_u32_291d(target, args, args_4, args_5, args_6, args_7);
        BaselineAssembler::baseline_Move_Register_Register_46cee(masm, target, arg);
        ArgumentSettingHelper_1b30::Set(masm, args, args_4, args_5, args_6, args_7);
    }
}

impl ArgumentSettingHelper_1b30 {
    #[inline]
    pub unsafe fn Set(
        masm: *mut BaselineAssembler,
        arg: Register,
        args: u32,
        args_4: u32,
        args_5: RootIndex,
        args_6: RegisterList,
    ) {
        let target = StaticCallInterfaceDescriptor_Construct_BaselineDescriptor::GetRegisterParameter(1);
        CheckSettingDoesntClobber_u32_u32_RootIndex_RegisterList(target, args, args_4, args_5, args_6);
        BaselineAssembler::baseline_Move_Register_Register_d40a7(masm, target, arg);
        ArgumentSettingHelper_10dd::Set(masm, args, args_4, args_5, args_6);
    }
}

impl ArgumentSettingHelper_10dd {
    #[inline]
    pub unsafe fn Set(masm: *mut BaselineAssembler, arg: u32, args: u32, args_4: RootIndex, args_5: RegisterList) {
        let target = StaticCallInterfaceDescriptor_Construct_BaselineDescriptor::GetRegisterParameter(2);
        CheckSettingDoesntClobber_u32_RootIndex_RegisterList(target, args, args_4, args_5);
        BaselineAssembler::Move(masm, target, arg as i32);
        ArgumentSettingHelper_fc4d::Set(masm, args, args_4, args_5);
    }
}

impl ArgumentSettingHelper_fc4d {
    #[inline]
    pub unsafe fn Set(masm: *mut BaselineAssembler, arg: u32, args: RootIndex, args_4: RegisterList) {
        let target = StaticCallInterfaceDescriptor_Construct_BaselineDescriptor::GetRegisterParameter(3);
        CheckSettingDoesntClobber_RootIndex_RegisterList(target, args, args_4);
        BaselineAssembler::Move(masm, target, arg as i32);
        ArgumentSettingHelper_7187::Set(masm, args, args_4);
    }
}

impl ArgumentSettingHelper_3ab3 {
    #[inline]
    pub unsafe fn Set(
        masm: *mut BaselineAssembler,
        arg: crate::src::interpreter::bytecode_register::Register,
        args: i32,
        args_4: Register,
    ) {
        let target = StaticCallInterfaceDescriptor_0cc7::GetRegisterParameter(0);
        CheckSettingDoesntClobber_i32_Register(target, args, args_4);
        BaselineAssembler::baseline_Move_Register_Register_46cee(masm, target, arg);
        ArgumentSettingHelper_4141::Set(masm, args, args_4);
    }
}

impl ArgumentSettingHelper_4141 {
    #[inline]
    pub unsafe fn Set(masm: *mut BaselineAssembler, arg: i32, args: Register) {
        let target = StaticCallInterfaceDescriptor_0cc7::GetRegisterParameter(1);
        detail_CheckSettingDoesntClobber_Register_Register_Register_189_41442(target, args);
        BaselineAssembler::Move(masm, target, arg);
        ArgumentSettingHelper_e0bc::Set(masm, args);
    }
}

impl ArgumentSettingHelper_e0bc {
    #[inline]
    pub unsafe fn Set(masm: *mut BaselineAssembler, arg: Register) {
        let target = StaticCallInterfaceDescriptor_0cc7::GetRegisterParameter(2);
        CheckSettingDoesntClobber(target);
        BaselineAssembler::baseline_Move_Register_Register_d40a7(masm, target, arg);
    }
}

impl ArgumentSettingHelper_8895 {
    #[inline]
    pub unsafe fn Set(
        masm: *mut BaselineAssembler,
        arg: Operand,
        args: Tagged_TaggedIndex,
        args_4: Handle_HeapObject,
        args_5: Tagged_Smi,
    ) {
        let target = StaticCallInterfaceDescriptor_e559::GetRegisterParameter(0);
        CheckSettingDoesntClobber_0f5a(target, args, args_4, args_5);
        BaselineAssembler::Move_Register_Operand(masm, target, arg);
        ArgumentSettingHelper_e878::Set(masm, args, args_4, args_5);
    }
}

impl ArgumentSettingHelper_e878 {
    #[inline]
    pub unsafe fn Set(
        masm: *mut BaselineAssembler,
        arg: Tagged_TaggedIndex,
        args: Handle_HeapObject,
        args_4: Tagged_Smi,
    ) {
        let target = StaticCallInterfaceDescriptor_e559::GetRegisterParameter(1);
        CheckSettingDoesntClobber_Handle_HeapObject_Tagged_Smi(target, args, args_4);
        BaselineAssembler::Move_Tagged_TaggedIndex(masm, target, arg);
        ArgumentSettingHelper_d346::Set(masm, args, args_4);
    }
}

impl ArgumentSettingHelper_d346 {
    #[inline]
    pub unsafe fn Set(masm: *mut BaselineAssembler, arg: Handle_HeapObject, args: Tagged_Smi) {
        let target = StaticCallInterfaceDescriptor_e559::GetRegisterParameter(2);
        CheckSettingDoesntClobber_Tagged_Smi(target, args);
        BaselineAssembler::Move_Handle_HeapObject(masm, target, arg);
        ArgumentSettingHelper_4553::Set(masm, args);
    }
}

impl ArgumentSettingHelper_4553 {
    #[inline]
    pub unsafe fn Set(masm: *mut BaselineAssembler, arg: Tagged_Smi) {
        let target = StaticCallInterfaceDescriptor_e559::GetRegisterParameter(3);
        CheckSettingDoesntClobber(target);
        BaselineAssembler::Move_Tagged_Smi(masm, target, arg);
    }
}

impl ArgumentSettingHelper_74bc {
    #[inline]
    pub unsafe fn Set(masm: *mut BaselineAssembler, arg: crate::src::interpreter::bytecode_register::Register) {
        let target = StaticCallInterfaceDescriptor_fcdb::GetRegisterParameter(0);
        CheckSettingDoesntClobber(target);
        BaselineAssembler::baseline_Move_Register_Register_46cee(masm, target, arg);
    }
}

impl ArgumentSettingHelper_b379 {
    #[inline]
    pub unsafe fn Set(masm: *mut BaselineAssembler, arg: Operand, args: Tagged_TaggedIndex) {
        let target = StaticCallInterfaceDescriptor_0e4a::GetRegisterParameter(0);
        CheckSettingDoesntClobber_Tagged_TaggedIndex(target, args);
        BaselineAssembler::Move_Register_Operand(masm, target, arg);
        ArgumentSettingHelper_577b::Set(masm, args);
    }
}

impl ArgumentSettingHelper_577b {
    #[inline]
    pub unsafe fn Set(masm: *mut BaselineAssembler, arg: Tagged_TaggedIndex) {
        let target = StaticCallInterfaceDescriptor_0e4a::GetRegisterParameter(1);
        CheckSettingDoesntClobber(target);
        BaselineAssembler::Move_Tagged_TaggedIndex(masm, target, arg);
    }
}

impl ArgumentSettingHelper_bbb7 {
    #[inline]
    pub unsafe fn Set(
        masm: *mut BaselineAssembler,
        arg: crate::src::interpreter::bytecode_register::Register,
        args: RootIndex,
    ) {
        let target = StaticCallInterfaceDescriptor_CreateIterResultObjectDescriptor::GetRegisterParameter(0);
        CheckSettingDoesntClobber_RootIndex(target, args);
        BaselineAssembler::baseline_Move_Register_Register_46cee(masm, target, arg);
        ArgumentSettingHelper_df8e::Set(masm, args);
    }
}

impl ArgumentSettingHelper_df8e {
    #[inline]
    pub unsafe fn Set(masm: *mut BaselineAssembler, arg: RootIndex) {
        let target = StaticCallInterfaceDescriptor_CreateIterResultObjectDescriptor::GetRegisterParameter(1);
        CheckSettingDoesntClobber(target);
        BaselineAssembler::Move_RootIndex(masm, target, arg);
    }
}

impl ArgumentSettingHelper_5d1b {
    #[inline]
    pub unsafe fn Set(
        masm: *mut BaselineAssembler,
        arg: Operand,
        args: Tagged_TaggedIndex,
        args_4: Handle_ObjectBoilerplateDescription,
        args_5: Tagged_Smi,
    ) {
        let target = StaticCallInterfaceDescriptor_ffb2::GetRegisterParameter(0);
        CheckSettingDoesntClobber_0382(target, args, args_4, args_5);
        BaselineAssembler::Move_Register_Operand(masm, target, arg);
        ArgumentSettingHelper_c125::Set(masm, args, args_4, args_5);
    }
}

impl ArgumentSettingHelper_c125 {
    #[inline]
    pub unsafe fn Set(
        masm: *mut BaselineAssembler,
        arg: Tagged_TaggedIndex,
        args: Handle_ObjectBoilerplateDescription,
        args_4: Tagged_Smi,
    ) {
        let target = StaticCallInterfaceDescriptor_ffb2::GetRegisterParameter(1);
        CheckSettingDoesntClobber_41c2(target, args, args_4);
        BaselineAssembler::Move_Tagged_TaggedIndex(masm, target, arg);
        ArgumentSettingHelper_dc86::Set(masm, args, args_4);
    }
}

impl ArgumentSettingHelper_dc86 {
    #[inline]
    pub unsafe fn Set(masm: *mut BaselineAssembler, arg: Handle_ObjectBoilerplateDescription, args: Tagged_Smi) {
        let target = StaticCallInterfaceDescriptor_ffb2::GetRegisterParameter(2);
        CheckSettingDoesntClobber_Tagged_Smi(target, args);
        BaselineAssembler::Move_Handle_HeapObject(
            masm,
            target,
            Handle_HeapObject::new_ObjectBoilerplateDescription(arg),
        );
        ArgumentSettingHelper_71f7::Set(masm, args);
    }
}

impl ArgumentSettingHelper_71f7 {
    #[inline]
    pub unsafe fn Set(masm: *mut BaselineAssembler, arg: Tagged_Smi) {
        let target = StaticCallInterfaceDescriptor_ffb2::GetRegisterParameter(3);
        CheckSettingDoesntClobber(target);
        BaselineAssembler::Move_Tagged_Smi(masm, target, arg);
    }
}

impl ArgumentSettingHelper_3b73 {
    #[inline]
    pub unsafe fn Set(
        masm: *mut BaselineAssembler,
        arg: Operand,
        args: Tagged_TaggedIndex,
        args_4: Handle_HeapObject,
        args_5: Tagged_Smi,
    ) {
        let target = StaticCallInterfaceDescriptor_CreateRegExpLiteralDescriptor::GetRegisterParameter(0);
        CheckSettingDoesntClobber_0f5a(target, args, args_4, args_5);
        BaselineAssembler::Move_Register_Operand(masm, target, arg);
        ArgumentSettingHelper_a8c6::Set(masm, args, args_4, args_5);
    }
}

impl ArgumentSettingHelper_a8c6 {
    #[inline]
    pub unsafe fn Set(
        masm: *mut BaselineAssembler,
        arg: Tagged_TaggedIndex,
        args: Handle_HeapObject,
        args_4: Tagged_Smi,
    ) {
        let target = StaticCallInterfaceDescriptor_CreateRegExpLiteralDescriptor::GetRegisterParameter(1);
        CheckSettingDoesntClobber_Handle_HeapObject_Tagged_Smi(target, args, args_4);
        BaselineAssembler::Move_Tagged_TaggedIndex(masm, target, arg);
        ArgumentSettingHelper_1858::Set(masm, args, args_4);
    }
}

impl ArgumentSettingHelper_1858 {
    #[inline]
    pub unsafe fn Set(masm: *mut BaselineAssembler, arg: Handle_HeapObject, args: Tagged_Smi) {
        let target = StaticCallInterfaceDescriptor_CreateRegExpLiteralDescriptor::GetRegisterParameter(2);
        CheckSettingDoesntClobber_Tagged_Smi(target, args);
        BaselineAssembler::Move_Handle_HeapObject(masm, target, arg);
        ArgumentSettingHelper_e8ce::Set(masm, args);
    }
}

impl ArgumentSettingHelper_e8ce {
    #[inline]
    pub unsafe fn Set(masm: *mut BaselineAssembler, arg: Tagged_Smi) {
        let target = StaticCallInterfaceDescriptor_CreateRegExpLiteralDescriptor::GetRegisterParameter(3);
        CheckSettingDoesntClobber(target);
        BaselineAssembler::Move_Tagged_Smi(masm, target, arg);
    }
}

impl ArgumentSettingHelper_dac8 {
    #[inline]
    pub unsafe fn Set(
        masm: *mut BaselineAssembler,
        arg: Operand,
        args: Tagged_TaggedIndex,
        args_4: Handle_HeapObject,
        args_5: Tagged_Smi,
    ) {
        let target = StaticCallInterfaceDescriptor_796c::GetRegisterParameter(0);
        CheckSettingDoesntClobber_0f5a(target, args, args_4, args_5);
        BaselineAssembler::Move_Register_Operand(masm, target, arg);
        ArgumentSettingHelper_eac9::Set(masm, args, args_4, args_5);
    }
}

impl ArgumentSettingHelper_eac9 {
    #[inline]
    pub unsafe fn Set(
        masm: *mut BaselineAssembler,
        arg: Tagged_TaggedIndex,
        args: Handle_HeapObject,
        args_4: Tagged_Smi,
    ) {
        let target = StaticCallInterfaceDescriptor_796c::GetRegisterParameter(1);
        CheckSettingDoesntClobber_Handle_HeapObject_Tagged_Smi(target, args, args_4);
        BaselineAssembler::Move_Tagged_TaggedIndex(masm, target, arg);
        ArgumentSettingHelper_48b4::Set(masm, args, args_4);
    }
}

impl ArgumentSettingHelper_48b4 {
    #[inline]
    pub unsafe fn Set(masm: *mut BaselineAssembler, arg: Handle_HeapObject, args: Tagged_Smi) {
        let target = StaticCallInterfaceDescriptor_796c::GetRegisterParameter(2);
        CheckSettingDoesntClobber_Tagged_Smi(target, args);
        BaselineAssembler::Move_Handle_HeapObject(masm, target, arg);
        ArgumentSettingHelper_5644::Set(masm, args);
    }
}

impl ArgumentSettingHelper_5644 {
    #[inline]
    pub unsafe fn Set(masm: *mut BaselineAssembler, arg: Tagged_Smi) {
        let target = StaticCallInterfaceDescriptor_796c::GetRegisterParameter(3);
        CheckSettingDoesntClobber(target);
        BaselineAssembler::Move_Tagged_Smi(masm, target, arg);
    }
}

impl ArgumentSettingHelper_3b78 {
    #[inline]
    pub unsafe fn Set(
        masm: *mut BaselineAssembler,
        arg: Operand,
        args: Tagged_TaggedIndex,
        args_4: Handle_ObjectBoilerplateDescription,
        args_5: Tagged_Smi,
    ) {
        let target = StaticCallInterfaceDescriptor_3c23::GetRegisterParameter(0);
        CheckSettingDoesntClobber_0382(target, args, args_4, args_5);
        BaselineAssembler::Move_Register_Operand(masm, target, arg);
        ArgumentSettingHelper_3254::Set(masm, args, args_4, args_5);
    }
}

impl ArgumentSettingHelper_3254 {
    #[inline]
    pub unsafe fn Set(
        masm: *mut BaselineAssembler,
        arg: Tagged_TaggedIndex,
        args: Handle_ObjectBoilerplateDescription,
        args_4: Tagged_Smi,
    ) {
        let target = StaticCallInterfaceDescriptor_3c23::GetRegisterParameter(1);
        CheckSettingDoesntClobber_41c2(target, args, args_4);
        BaselineAssembler::Move_Tagged_TaggedIndex(masm, target, arg);
        ArgumentSettingHelper_2e45::Set(masm, args, args_4);
    }
}

impl ArgumentSettingHelper_2e45 {
    #[inline]
    pub unsafe fn Set(masm: *mut BaselineAssembler, arg: Handle_ObjectBoilerplateDescription, args: Tagged_Smi) {
        let target = StaticCallInterfaceDescriptor_3c23::GetRegisterParameter(2);
        CheckSettingDoesntClobber_Tagged_Smi(target, args);
        BaselineAssembler::Move_Handle_HeapObject(
            masm,
            target,
            Handle_HeapObject::new_ObjectBoilerplateDescription(arg),
        );
        ArgumentSettingHelper_6640::Set(masm, args);
    }
}

impl ArgumentSettingHelper_6640 {
    #[inline]
    pub unsafe fn Set(masm: *mut BaselineAssembler, arg: Tagged_Smi) {
        let target = StaticCallInterfaceDescriptor_3c23::GetRegisterParameter(3);
        CheckSettingDoesntClobber(target);
        BaselineAssembler::Move_Tagged_Smi(masm, target, arg);
    }
}

impl ArgumentSettingHelper_68ea {
    #[inline]
    pub unsafe fn Set(
        masm: *mut BaselineAssembler,
        arg: crate::src::interpreter::bytecode_register::Register,
        args: crate::src::interpreter::bytecode_register::Register,
        args_4: Register,
        args_5: Tagged_Smi,
        args_6: Tagged_TaggedIndex,
    ) {
        let target = StaticCallInterfaceDescriptor_DefineKeyedOwnBaselineDescriptor::GetRegisterParameter(0);
        CheckSettingDoesntClobber_Register_9662(target, args, args_4, args_5, args_6);
        BaselineAssembler::baseline_Move_Register_Register_46cee(masm, target, arg);
        ArgumentSettingHelper_ff1a::Set(masm, args, args_4, args_5, args_6);
    }
}

impl ArgumentSettingHelper_ff1a {
    #[inline]
    pub unsafe fn Set(
        masm: *mut BaselineAssembler,
        arg: crate::src::interpreter::bytecode_register::Register,
        args: Register,
        args_4: Tagged_Smi,
        args_5: Tagged_TaggedIndex,
    ) {
        let target = StaticCallInterfaceDescriptor_DefineKeyedOwnBaselineDescriptor::GetRegisterParameter(1);
        CheckSettingDoesntClobber_Register_9cfe(target, args, args_4, args_5);
        BaselineAssembler::baseline_Move_Register_Register_46cee(masm, target, arg);
        ArgumentSettingHelper_5ea3::Set(masm, args, args_4, args_5);
    }
}

impl ArgumentSettingHelper_5ea3 {
    #[inline]
    pub unsafe fn Set(masm: *mut BaselineAssembler, arg: Register, args: Tagged_Smi, args_4: Tagged_TaggedIndex) {
        let target = StaticCallInterfaceDescriptor_DefineKeyedOwnBaselineDescriptor::GetRegisterParameter(2);
        CheckSettingDoesntClobber_Tagged_Smi_Tagged_TaggedIndex(target, args, args_4);
        BaselineAssembler::baseline_Move_Register_Register_d40a7(masm, target, arg);
        ArgumentSettingHelper_4044::Set(masm, args, args_4);
    }
}

impl ArgumentSettingHelper_4044 {
    #[inline]
    pub unsafe fn Set(masm: *mut BaselineAssembler, arg: Tagged_Smi, args: Tagged_TaggedIndex) {
        let target = StaticCallInterfaceDescriptor_DefineKeyedOwnBaselineDescriptor::GetRegisterParameter(3);
        CheckSettingDoesntClobber_Tagged_TaggedIndex(target, args);
        BaselineAssembler::Move_Tagged_Smi(masm, target, arg);
        ArgumentSettingHelper_896a::Set(masm, args);
    }
}

impl ArgumentSettingHelper_896a {
    #[inline]
    pub unsafe fn Set(masm: *mut BaselineAssembler, arg: Tagged_TaggedIndex) {
        let target = StaticCallInterfaceDescriptor_DefineKeyedOwnBaselineDescriptor::GetRegisterParameter(4);
        CheckSettingDoesntClobber(target);
        BaselineAssembler::Move_Tagged_TaggedIndex(masm, target, arg);
    }
}

impl ArgumentSettingHelper_8668 {
    #[inline]
    pub unsafe fn Set(
        masm: *mut BaselineAssembler,
        arg: crate::src::interpreter::bytecode_register::Register,
        args: Register,
        args_4: Tagged_Smi,
    ) {
        let target = StaticCallInterfaceDescriptor_DeletePropertyDescriptor::GetRegisterParameter(0);
        CheckSettingDoesntClobber_Register_Tagged_Smi(target, args, args_4);
        BaselineAssembler::baseline_Move_Register_Register_46cee(masm, target, arg);
        ArgumentSettingHelper_3581::Set(masm, args, args_4);
    }
}

impl ArgumentSettingHelper_3581 {
    #[inline]
    pub unsafe fn Set(masm: *mut BaselineAssembler, arg: Register, args: Tagged_Smi) {
        let target = StaticCallInterfaceDescriptor_DeletePropertyDescriptor::GetRegisterParameter(1);
        CheckSettingDoesntClobber_Tagged_Smi(target, args);
        BaselineAssembler::baseline_Move_Register_Register_d40a7(masm, target, arg);
        ArgumentSettingHelper_cda6::Set(masm, args);
    }
}

impl ArgumentSettingHelper_cda6 {
    #[inline]
    pub unsafe fn Set(masm: *mut BaselineAssembler, arg: Tagged_Smi) {
        let target = StaticCallInterfaceDescriptor_DeletePropertyDescriptor::GetRegisterParameter(2);
        CheckSettingDoesntClobber(target);
        BaselineAssembler::Move_Tagged_Smi(masm, target, arg);
    }
}

impl ArgumentSettingHelper_82f4 {
    #[inline]
    pub unsafe fn Set(
        masm: *mut BaselineAssembler,
        arg: crate::src::interpreter::bytecode_register::Register,
        args: Register,
        args_4: crate::src::interpreter::bytecode_register::Register,
        args_5: crate::src::interpreter::bytecode_register::Register,
        args_6: Tagged_TaggedIndex,
    ) {
        let target = StaticCallInterfaceDescriptor_b773::GetRegisterParameter(0);
        CheckSettingDoesntClobber_Register_7d85(target, args, args_4, args_5, args_6);
        BaselineAssembler::baseline_Move_Register_Register_46cee(masm, target, arg);
        ArgumentSettingHelper_fe43::Set(masm, args, args_4, args_5, args_6);
    }
}

impl ArgumentSettingHelper_fe43 {
    #[inline]
    pub unsafe fn Set(
        masm: *mut BaselineAssembler,
        arg: Register,
        args: crate::src::interpreter::bytecode_register::Register,
        args_4: crate::src::interpreter::bytecode_register::Register,
        args_5: Tagged_TaggedIndex,
    ) {
        let target = StaticCallInterfaceDescriptor_b773::GetRegisterParameter(1);
        CheckSettingDoesntClobber_Register_9f28(target, args, args_4, args_5);
        BaselineAssembler::baseline_Move_Register_Register_d40a7(masm, target, arg);
        ArgumentSettingHelper_8ce4::Set(masm, args, args_4, args_5);
    }
}

impl ArgumentSettingHelper_8ce4 {
    #[inline]
    pub unsafe fn Set(
        masm: *mut BaselineAssembler,
        arg: crate::src::interpreter::bytecode_register::Register,
        args: crate::src::interpreter::bytecode_register::Register,
        args_4: Tagged_TaggedIndex,
    ) {
        let target = StaticCallInterfaceDescriptor_b773::GetRegisterParameter(2);
        detail_CheckSettingDoesntClobber_Register_Tagged_TaggedIndex_Register_Register_Tagged_TaggedIndex_189_62019(
            target, args, args_4,
        );
        BaselineAssembler::baseline_Move_Register_Register_46cee(masm, target, arg);
        ArgumentSettingHelper_c4af::Set(masm, args, args_4);
    }
}

impl ArgumentSettingHelper_c4af {
    #[inline]
    pub unsafe fn Set(
        masm: *mut BaselineAssembler,
        arg: crate::src::interpreter::bytecode_register::Register,
        args: Tagged_TaggedIndex,
    ) {
        let target = StaticCallInterfaceDescriptor_b773::GetRegisterParameter(3);
        CheckSettingDoesntClobber_Tagged_TaggedIndex(target, args);
        BaselineAssembler::baseline_Move_Register_Register_46cee(masm, target, arg);
        ArgumentSettingHelper_bb57::Set(masm, args);
    }
}

impl ArgumentSettingHelper_bb57 {
    #[inline]
    pub unsafe fn Set(masm: *mut BaselineAssembler, arg: Tagged_TaggedIndex) {
        let target = StaticCallInterfaceDescriptor_b773::GetRegisterParameter(4);
        CheckSettingDoesntClobber(target);
        BaselineAssembler::Move_Tagged_TaggedIndex(masm, target, arg);
    }
}

impl ArgumentSettingHelper_fe85 {
    #[inline]
    pub unsafe fn Set(masm: *mut BaselineAssembler, arg: Handle_SharedFunctionInfo, args: Register) {
        let target = StaticCallInterfaceDescriptor_FastNewClosureBaselineDescriptor::GetRegisterParameter(0);
        detail_CheckSettingDoesntClobber_Register_Register_Register_189_41442(target, args);
        BaselineAssembler::Move_Handle_HeapObject(masm, target, Handle_HeapObject::new_SharedFunctionInfo(arg));
        ArgumentSettingHelper_27ee::Set(masm, args);
    }
}

impl ArgumentSettingHelper_27ee {
    #[inline]
    pub unsafe fn Set(masm: *mut BaselineAssembler, arg: Register) {
        let target = StaticCallInterfaceDescriptor_FastNewClosureBaselineDescriptor::GetRegisterParameter(1);
        CheckSettingDoesntClobber(target);
        BaselineAssembler::baseline_Move_Register_Register_d40a7(masm, target, arg);
    }
}

impl ArgumentSettingHelper_819b {
    #[inline]
    pub unsafe fn Set(masm: *mut BaselineAssembler, arg: Handle_ScopeInfo, args: u32) {
        let target = StaticCallInterfaceDescriptor_d8d1::GetRegisterParameter(0);
        CheckSettingDoesntClobber_u32(target, args);
        BaselineAssembler::Move_Handle_HeapObject(masm, target, Handle_HeapObject::new_ScopeInfo(arg));
        ArgumentSettingHelper_ef49::Set(masm, args);
    }
}

impl ArgumentSettingHelper_ef49 {
    #[inline]
    pub unsafe fn Set(masm: *mut BaselineAssembler, arg: u32) {
        let target = StaticCallInterfaceDescriptor_d8d1::GetRegisterParameter(1);
        CheckSettingDoesntClobber(target);
        BaselineAssembler::Move(masm, target, arg as i32);
    }
}

impl ArgumentSettingHelper_7950 {
    #[inline]
    pub unsafe fn Set(masm: *mut BaselineAssembler, arg: Handle_ScopeInfo, args: u32) {
        let target = StaticCallInterfaceDescriptor_2533::GetRegisterParameter(0);
        CheckSettingDoesntClobber_u32(target, args);
        BaselineAssembler::Move_Handle_HeapObject(masm, target, Handle_HeapObject::new_ScopeInfo(arg));
        ArgumentSettingHelper_1dd0::Set(masm, args);
    }
}

impl ArgumentSettingHelper_1dd0 {
    #[inline]
    pub unsafe fn Set(masm: *mut BaselineAssembler, arg: u32) {
        let target = StaticCallInterfaceDescriptor_2533::GetRegisterParameter(1);
        CheckSettingDoesntClobber(target);
        BaselineAssembler::Move(masm, target, arg as i32);
    }
}

impl ArgumentSettingHelper_c9bc {
    #[inline]
    pub unsafe fn Set(masm: *mut BaselineAssembler, arg: Handle_ScopeInfo, args: u32) {
        let target = StaticCallInterfaceDescriptor_9ea0::GetRegisterParameter(0);
        CheckSettingDoesntClobber_u32(target, args);
        BaselineAssembler::Move_Handle_HeapObject(masm, target, Handle_HeapObject::new_ScopeInfo(arg));
        ArgumentSettingHelper_a172::Set(masm, args);
    }
}

impl ArgumentSettingHelper_a172 {
    #[inline]
    pub unsafe fn Set(masm: *mut BaselineAssembler, arg: u32) {
        let target = StaticCallInterfaceDescriptor_9ea0::GetRegisterParameter(1);
        CheckSettingDoesntClobber(target);
        BaselineAssembler::Move(masm, target, arg as i32);
    }
}

impl ArgumentSettingHelper_fa64 {
    #[inline]
    pub unsafe fn Set(masm: *mut BaselineAssembler, arg: Operand) {
        let target = StaticCallInterfaceDescriptor_FastNewRestArgumentsDescriptor::GetRegisterParameter(0);
        CheckSettingDoesntClobber(target);
        BaselineAssembler::Move_Register_Operand(masm, target, arg);
    }
}

impl ArgumentSettingHelper_a0f4 {
    #[inline]
    pub unsafe fn Set(masm: *mut BaselineAssembler, arg: Operand) {
        let target = StaticCallInterfaceDescriptor_FastNewSloppyArgumentsDescriptor::GetRegisterParameter(0);
        CheckSettingDoesntClobber(target);
        BaselineAssembler::Move_Register_Operand(masm, target, arg);
    }
}

impl ArgumentSettingHelper_d54f {
    #[inline]
    pub unsafe fn Set(masm: *mut BaselineAssembler, arg: Operand) {
        let target = StaticCallInterfaceDescriptor_FastNewStrictArgumentsDescriptor::GetRegisterParameter(0);
        CheckSettingDoesntClobber(target);
        BaselineAssembler::Move_Register_Operand(masm, target, arg);
    }
}

impl ArgumentSettingHelper_562d {
    #[inline]
    pub unsafe fn Set(
        masm: *mut BaselineAssembler,
        arg: crate::src::interpreter::bytecode_register::Register,
        args: crate::src::interpreter::bytecode_register::Register,
    ) {
        let target = StaticCallInterfaceDescriptor_a9ec::GetRegisterParameter(0);
        detail_CheckSettingDoesntClobber_Register_Register_Register_189_7cab9(target, args);
        BaselineAssembler::baseline_Move_Register_Register_46cee(masm, target, arg);
        ArgumentSettingHelper_91ed::Set(masm, args);
    }
}

impl ArgumentSettingHelper_91ed {
    #[inline]
    pub unsafe fn Set(masm: *mut BaselineAssembler, arg: crate::src::interpreter::bytecode_register::Register) {
        let target = StaticCallInterfaceDescriptor_a9ec::GetRegisterParameter(1);
        CheckSettingDoesntClobber(target);
        BaselineAssembler::baseline_Move_Register_Register_46cee(masm, target, arg);
    }
}

impl ArgumentSettingHelper_c1df {
    #[inline]
    pub unsafe fn Set(masm: *mut BaselineAssembler, arg: crate::src::interpreter::bytecode_register::Register) {
        let target = StaticCallInterfaceDescriptor_ForInEnumerateDescriptor::GetRegisterParameter(0);
        CheckSettingDoesntClobber(target);
        BaselineAssembler::baseline_Move_Register_Register_46cee(masm, target, arg);
    }
}

impl ArgumentSettingHelper_9661 {
    #[inline]
    pub unsafe fn Set(
        masm: *mut BaselineAssembler,
        arg: u32,
        args: crate::src::interpreter::bytecode_register::Register,
        args_4: crate::src::interpreter::bytecode_register::Register,
        args_5: crate::src::interpreter::bytecode_register::Register,
        args_6: crate::src::interpreter::bytecode_register::Register,
        args_7: Operand,
    ) {
        let target = StaticCallInterfaceDescriptor_ForInNextDescriptor::GetRegisterParameter(0);
        CheckSettingDoesntClobber_Register_0bad(target, args, args_4, args_5, args_6, args_7);
        BaselineAssembler::Move(masm, target, arg as i32);
        ArgumentSettingHelper_ea35::Set(masm, args, args_4, args_5, args_6, args_7);
    }
}

impl ArgumentSettingHelper_ea35 {
    #[inline]
    pub unsafe fn Set(
        masm: *mut BaselineAssembler,
        arg: crate::src::interpreter::bytecode_register::Register,
        args: crate::src::interpreter::bytecode_register::Register,
        args_4: crate::src::interpreter::bytecode_register::Register,
        args_5: crate::src::interpreter::bytecode_register::Register,
        args_6: Operand,
    ) {
        let target = StaticCallInterfaceDescriptor_ForInNextDescriptor::GetRegisterParameter(1);
        CheckSettingDoesntClobber_Register_5e9c(target, args, args_4, args_5, args_6);
        BaselineAssembler::baseline_Move_Register_Register_46cee(masm, target, arg);
        ArgumentSettingHelper_58d9::Set(masm, args, args_4, args_5, args_6);
    }
}

impl ArgumentSettingHelper_58d9 {
    #[inline]
    pub unsafe fn Set(
        masm: *mut BaselineAssembler,
        arg: crate::src::interpreter::bytecode_register::Register,
        args: crate::src::interpreter::bytecode_register::Register,
        args_4: crate::src::interpreter::bytecode_register::Register,
        args_5: Operand,
    ) {
        let target = StaticCallInterfaceDescriptor_ForInNextDescriptor::GetRegisterParameter(2);
        CheckSettingDoesntClobber_Register_Register_Operand(target, args, args_4, args_5);
        BaselineAssembler::baseline_Move_Register_Register_46cee(masm, target, arg);
        ArgumentSettingHelper_456a::Set(masm, args, args_4, args_5);
    }
}

impl ArgumentSettingHelper_456a {
    #[inline]
    pub unsafe fn Set(
        masm: *mut BaselineAssembler,
        arg: crate::src::interpreter::bytecode_register::Register,
        args: crate::src::interpreter::bytecode_register::Register,
        args_4: Operand,
    ) {
        let target = StaticCallInterfaceDescriptor_ForInNextDescriptor::GetRegisterParameter(3);
        CheckSettingDoesntClobber_Register_Operand(target, args, args_4);
        BaselineAssembler::baseline_Move_Register_Register_46cee(masm, target, arg);
        ArgumentSettingHelper_7aa0::Set(masm, args, args_4);
    }
}

impl ArgumentSettingHelper_7aa0 {
    #[inline]
    pub unsafe fn Set(
        masm: *mut BaselineAssembler,
        arg: crate::src::interpreter::bytecode_register::Register,
        args: Operand,
    ) {
        let target = StaticCallInterfaceDescriptor_ForInNextDescriptor::GetRegisterParameter(4);
        CheckSettingDoesntClobber_Operand(target, args);
        BaselineAssembler::baseline_Move_Register_Register_46cee(masm, target, arg);
        ArgumentSettingHelper_ForInNextDescriptor_5_0_Operand::Set(masm, args);
    }
}

impl ArgumentSettingHelper_4265 {
    #[inline]
    pub unsafe fn Set(masm: *mut BaselineAssembler, arg: Register, args: Tagged_TaggedIndex, args_4: Operand) {
        let target = StaticCallInterfaceDescriptor_ForInPrepareDescriptor::GetRegisterParameter(0);
        CheckSettingDoesntClobber_Tagged_TaggedIndex_Operand(target, args, args_4);
        BaselineAssembler::baseline_Move_Register_Register_d40a7(masm, target, arg);
        ArgumentSettingHelper_3c1b::Set(masm, args, args_4);
    }
}

impl ArgumentSettingHelper_3c1b {
    #[inline]
    pub unsafe fn Set(masm: *mut BaselineAssembler, arg: Tagged_TaggedIndex, args: Operand) {
        let target = StaticCallInterfaceDescriptor_ForInPrepareDescriptor::GetRegisterParameter(1);
        CheckSettingDoesntClobber_Operand(target, args);
        BaselineAssembler::Move_Tagged_TaggedIndex(masm, target, arg);
        ArgumentSettingHelper_71f5::Set(masm, args);
    }
}

impl ArgumentSettingHelper_71f5 {
    #[inline]
    pub unsafe fn Set(masm: *mut BaselineAssembler, arg: Operand) {
        let target = StaticCallInterfaceDescriptor_ForInPrepareDescriptor::GetRegisterParameter(2);
        CheckSettingDoesntClobber(target);
        BaselineAssembler::Move_Register_Operand(masm, target, arg);
    }
}

impl ArgumentSettingHelper_ba38 {
    #[inline]
    pub unsafe fn Set(masm: *mut BaselineAssembler, arg: Register, args: Register, args_4: Tagged_Smi) {
        let target = StaticCallInterfaceDescriptor_ForOfNextBaselineDescriptor::GetRegisterParameter(0);
        CheckSettingDoesntClobber_Register_Tagged_Smi(target, args, args_4);
        BaselineAssembler::baseline_Move_Register_Register_d40a7(masm, target, arg);
        ArgumentSettingHelper_abf7::Set(masm, args, args_4);
    }
}

impl ArgumentSettingHelper_abf7 {
    #[inline]
    pub unsafe fn Set(masm: *mut BaselineAssembler, arg: Register, args: Tagged_Smi) {
        let target = StaticCallInterfaceDescriptor_ForOfNextBaselineDescriptor::GetRegisterParameter(1);
        CheckSettingDoesntClobber_Tagged_Smi(target, args);
        BaselineAssembler::baseline_Move_Register_Register_d40a7(masm, target, arg);
        ArgumentSettingHelper_5221::Set(masm, args);
    }
}

impl ArgumentSettingHelper_5221 {
    #[inline]
    pub unsafe fn Set(masm: *mut BaselineAssembler, arg: Tagged_Smi) {
        let target = StaticCallInterfaceDescriptor_ForOfNextBaselineDescriptor::GetRegisterParameter(2);
        CheckSettingDoesntClobber(target);
        BaselineAssembler::Move_Tagged_Smi(masm, target, arg);
    }
}

impl ArgumentSettingHelper_fa53 {
    #[inline]
    pub unsafe fn Set(
        masm: *mut BaselineAssembler,
        arg: crate::src::interpreter::bytecode_register::Register,
        args: Tagged_TaggedIndex,
        args_4: Tagged_TaggedIndex,
    ) {
        let target = StaticCallInterfaceDescriptor_GetIteratorBaselineDescriptor::GetRegisterParameter(0);
        CheckSettingDoesntClobber_5c35(target, args, args_4);
        BaselineAssembler::baseline_Move_Register_Register_46cee(masm, target, arg);
        ArgumentSettingHelper_6f04::Set(masm, args, args_4);
    }
}

impl ArgumentSettingHelper_6f04 {
    #[inline]
    pub unsafe fn Set(masm: *mut BaselineAssembler, arg: Tagged_TaggedIndex, args: Tagged_TaggedIndex) {
        let target = StaticCallInterfaceDescriptor_GetIteratorBaselineDescriptor::GetRegisterParameter(1);
        CheckSettingDoesntClobber_Tagged_TaggedIndex(target, args);
        BaselineAssembler::Move_Tagged_TaggedIndex(masm, target, arg);
        ArgumentSettingHelper_627e::Set(masm, args);
    }
}

impl ArgumentSettingHelper_627e {
    #[inline]
    pub unsafe fn Set(masm: *mut BaselineAssembler, arg: Tagged_TaggedIndex) {
        let target = StaticCallInterfaceDescriptor_GetIteratorBaselineDescriptor::GetRegisterParameter(2);
        CheckSettingDoesntClobber(target);
        BaselineAssembler::Move_Tagged_TaggedIndex(masm, target, arg);
    }
}

impl ArgumentSettingHelper_0571 {
    #[inline]
    pub unsafe fn Set(
        masm: *mut BaselineAssembler,
        arg: Handle_SharedFunctionInfo,
        args: Handle_HeapObject,
        args_4: u32,
        args_5: Operand,
    ) {
        let target = StaticCallInterfaceDescriptor_GetTemplateObjectDescriptor::GetRegisterParameter(0);
        CheckSettingDoesntClobber_Handle_HeapObject_u32_Operand(target, args, args_4, args_5);
        BaselineAssembler::Move_Handle_HeapObject(masm, target, Handle_HeapObject::new_SharedFunctionInfo(arg));
        ArgumentSettingHelper_51a0::Set(masm, args, args_4, args_5);
    }
}

impl ArgumentSettingHelper_51a0 {
    #[inline]
    pub unsafe fn Set(masm: *mut BaselineAssembler, arg: Handle_HeapObject, args: u32, args_4: Operand) {
        let target = StaticCallInterfaceDescriptor_GetTemplateObjectDescriptor::GetRegisterParameter(1);
        CheckSettingDoesntClobber_u32_Operand(target, args, args_4);
        BaselineAssembler::Move_Handle_HeapObject(masm, target, arg);
        ArgumentSettingHelper_d5a8::Set(masm, args, args_4);
    }
}

impl ArgumentSettingHelper_d5a8 {
    #[inline]
    pub unsafe fn Set(masm: *mut BaselineAssembler, arg: u32, args: Operand) {
        let target = StaticCallInterfaceDescriptor_GetTemplateObjectDescriptor::GetRegisterParameter(2);
        CheckSettingDoesntClobber_Operand(target, args);
        BaselineAssembler::Move(masm, target, arg as i32);
        ArgumentSettingHelper_7fd8::Set(masm, args);
    }
}

impl ArgumentSettingHelper_7fd8 {
    #[inline]
    pub unsafe fn Set(masm: *mut BaselineAssembler, arg: Operand) {
        let target = StaticCallInterfaceDescriptor_GetTemplateObjectDescriptor::GetRegisterParameter(3);
        CheckSettingDoesntClobber(target);
        BaselineAssembler::Move_Register_Operand(masm, target, arg);
    }
}

impl ArgumentSettingHelper_fc26 {
    #[inline]
    pub unsafe fn Set(masm: *mut BaselineAssembler, arg: Operand, args: Tagged_Smi) {
        let target = StaticCallInterfaceDescriptor_IncBlockCounterDescriptor::GetRegisterParameter(0);
        CheckSettingDoesntClobber_Tagged_Smi(target, args);
        BaselineAssembler::Move_Register_Operand(masm, target, arg);
        ArgumentSettingHelper_4c0f::Set(masm, args);
    }
}

impl ArgumentSettingHelper_4c0f {
    #[inline]
    pub unsafe fn Set(masm: *mut BaselineAssembler, arg: Tagged_Smi) {
        let target = StaticCallInterfaceDescriptor_IncBlockCounterDescriptor::GetRegisterParameter(1);
        CheckSettingDoesntClobber(target);
        BaselineAssembler::Move_Tagged_Smi(masm, target, arg);
    }
}

impl ArgumentSettingHelper_1069 {
    #[inline]
    pub unsafe fn Set(masm: *mut BaselineAssembler, arg: Register) {
        let target = StaticCallInterfaceDescriptor_c14f::GetRegisterParameter(0);
        CheckSettingDoesntClobber(target);
        BaselineAssembler::baseline_Move_Register_Register_d40a7(masm, target, arg);
    }
}

impl ArgumentSettingHelper_7232 {
    #[inline]
    pub unsafe fn Set(
        masm: *mut BaselineAssembler,
        arg: Register,
        args: crate::src::interpreter::bytecode_register::Register,
        args_4: Tagged_TaggedIndex,
    ) {
        let target = StaticCallInterfaceDescriptor_KeyedHasICBaselineDescriptor::GetRegisterParameter(0);
        detail_CheckSettingDoesntClobber_Register_Tagged_TaggedIndex_Register_Register_Tagged_TaggedIndex_189_62019(
            target, args, args_4,
        );
        BaselineAssembler::baseline_Move_Register_Register_d40a7(masm, target, arg);
        ArgumentSettingHelper_e521::Set(masm, args, args_4);
    }
}

impl ArgumentSettingHelper_e521 {
    #[inline]
    pub unsafe fn Set(
        masm: *mut BaselineAssembler,
        arg: crate::src::interpreter::bytecode_register::Register,
        args: Tagged_TaggedIndex,
    ) {
        let target = StaticCallInterfaceDescriptor_KeyedHasICBaselineDescriptor::GetRegisterParameter(1);
        CheckSettingDoesntClobber_Tagged_TaggedIndex(target, args);
        BaselineAssembler::baseline_Move_Register_Register_46cee(masm, target, arg);
        ArgumentSettingHelper_bf6b::Set(masm, args);
    }
}

impl ArgumentSettingHelper_bf6b {
    #[inline]
    pub unsafe fn Set(masm: *mut BaselineAssembler, arg: Tagged_TaggedIndex) {
        let target = StaticCallInterfaceDescriptor_KeyedHasICBaselineDescriptor::GetRegisterParameter(2);
        CheckSettingDoesntClobber(target);
        BaselineAssembler::Move_Tagged_TaggedIndex(masm, target, arg);
    }
}

impl ArgumentSettingHelper_ec43 {
    #[inline]
    pub unsafe fn Set(
        masm: *mut BaselineAssembler,
        arg: crate::src::interpreter::bytecode_register::Register,
        args: Register,
        args_4: Tagged_TaggedIndex,
    ) {
        let target = StaticCallInterfaceDescriptor_KeyedLoadBaselineDescriptor::GetRegisterParameter(0);
        detail_CheckSettingDoesntClobber_Register_Tagged_TaggedIndex_Register_Register_Tagged_TaggedIndex_189_d3c2a(
            target, args, args_4,
        );
        BaselineAssembler::baseline_Move_Register_Register_46cee(masm, target, arg);
        ArgumentSettingHelper_cdec::Set(masm, args, args_4);
    }
}

impl ArgumentSettingHelper_cdec {
    #[inline]
    pub unsafe fn Set(masm: *mut BaselineAssembler, arg: Register, args: Tagged_TaggedIndex) {
        let target = StaticCallInterfaceDescriptor_KeyedLoadBaselineDescriptor::GetRegisterParameter(1);
        CheckSettingDoesntClobber_Tagged_TaggedIndex(target, args);
        BaselineAssembler::baseline_Move_Register_Register_d40a7(masm, target, arg);
        ArgumentSettingHelper_dbcd::Set(masm, args);
    }
}

impl ArgumentSettingHelper_dbcd {
    #[inline]
    pub unsafe fn Set(masm: *mut BaselineAssembler, arg: Tagged_TaggedIndex) {
        let target = StaticCallInterfaceDescriptor_KeyedLoadBaselineDescriptor::GetRegisterParameter(2);
        CheckSettingDoesntClobber(target);
        BaselineAssembler::Move_Tagged_TaggedIndex(masm, target, arg);
    }
}

impl ArgumentSettingHelper_04fe {
    #[inline]
    pub unsafe fn Set(
        masm: *mut BaselineAssembler,
        arg: crate::src::interpreter::bytecode_register::Register,
        args: Handle_Name,
        args_4: Tagged_TaggedIndex,
    ) {
        let target = StaticCallInterfaceDescriptor_LoadBaselineDescriptor::GetRegisterParameter(0);
        CheckSettingDoesntClobber_Handle_Name_Tagged_TaggedIndex(target, args, args_4);
        BaselineAssembler::baseline_Move_Register_Register_46cee(masm, target, arg);
        ArgumentSettingHelper_ef54::Set(masm, args, args_4);
    }
}

impl ArgumentSettingHelper_ef54 {
    #[inline]
    pub unsafe fn Set(masm: *mut BaselineAssembler, arg: Handle_Name, args: Tagged_TaggedIndex) {
        let target = StaticCallInterfaceDescriptor_LoadBaselineDescriptor::GetRegisterParameter(1);
        CheckSettingDoesntClobber_Tagged_TaggedIndex(target, args);
        BaselineAssembler::Move_Handle_HeapObject(masm, target, Handle_HeapObject::new_Name(arg));
        ArgumentSettingHelper_279a::Set(masm, args);
    }
}

impl ArgumentSettingHelper_279a {
    #[inline]
    pub unsafe fn Set(masm: *mut BaselineAssembler, arg: Tagged_TaggedIndex) {
        let target = StaticCallInterfaceDescriptor_LoadBaselineDescriptor::GetRegisterParameter(2);
        CheckSettingDoesntClobber(target);
        BaselineAssembler::Move_Tagged_TaggedIndex(masm, target, arg);
    }
}

impl ArgumentSettingHelper_49f4 {
    #[inline]
    pub unsafe fn Set(masm: *mut BaselineAssembler, arg: Register, args: Register, args_4: Tagged_Smi) {
        let target = StaticCallInterfaceDescriptor_LoadFromContextCellDescriptor::GetRegisterParameter(0);
        CheckSettingDoesntClobber_Register_Tagged_Smi(target, args, args_4);
        BaselineAssembler::baseline_Move_Register_Register_d40a7(masm, target, arg);
        ArgumentSettingHelper_418c::Set(masm, args, args_4);
    }
}

impl ArgumentSettingHelper_418c {
    #[inline]
    pub unsafe fn Set(masm: *mut BaselineAssembler, arg: Register, args: Tagged_Smi) {
        let target = StaticCallInterfaceDescriptor_LoadFromContextCellDescriptor::GetRegisterParameter(1);
        CheckSettingDoesntClobber_Tagged_Smi(target, args);
        BaselineAssembler::baseline_Move_Register_Register_d40a7(masm, target, arg);
        ArgumentSettingHelper_14f0::Set(masm, args);
    }
}

impl ArgumentSettingHelper_14f0 {
    #[inline]
    pub unsafe fn Set(masm: *mut BaselineAssembler, arg: Tagged_Smi) {
        let target = StaticCallInterfaceDescriptor_LoadFromContextCellDescriptor::GetRegisterParameter(2);
        CheckSettingDoesntClobber(target);
        BaselineAssembler::Move_Tagged_Smi(masm, target, arg);
    }
}

impl ArgumentSettingHelper_403b {
    #[inline]
    pub unsafe fn Set(masm: *mut BaselineAssembler, arg: Handle_Name, args: Tagged_TaggedIndex) {
        let target = StaticCallInterfaceDescriptor_LoadGlobalBaselineDescriptor::GetRegisterParameter(0);
        CheckSettingDoesntClobber_Tagged_TaggedIndex(target, args);
        BaselineAssembler::Move_Handle_HeapObject(masm, target, Handle_HeapObject::new_Name(arg));
        ArgumentSettingHelper_cc46::Set(masm, args);
    }
}

impl ArgumentSettingHelper_cc46 {
    #[inline]
    pub unsafe fn Set(masm: *mut BaselineAssembler, arg: Tagged_TaggedIndex) {
        let target = StaticCallInterfaceDescriptor_LoadGlobalBaselineDescriptor::GetRegisterParameter(1);
        CheckSettingDoesntClobber(target);
        BaselineAssembler::Move_Tagged_TaggedIndex(masm, target, arg);
    }
}

impl ArgumentSettingHelper_a048 {
    #[inline]
    pub unsafe fn Set(
        masm: *mut BaselineAssembler,
        arg: crate::src::interpreter::bytecode_register::Register,
        args: Register,
        args_4: Handle_Name,
        args_5: Tagged_TaggedIndex,
    ) {
        let target = StaticCallInterfaceDescriptor_3e34::GetRegisterParameter(0);
        CheckSettingDoesntClobber_Register_f65f(target, args, args_4, args_5);
        BaselineAssembler::baseline_Move_Register_Register_46cee(masm, target, arg);
        ArgumentSettingHelper_e656::Set(masm, args, args_4, args_5);
    }
}

impl ArgumentSettingHelper_e656 {
    #[inline]
    pub unsafe fn Set(masm: *mut BaselineAssembler, arg: Register, args: Handle_Name, args_4: Tagged_TaggedIndex) {
        let target = StaticCallInterfaceDescriptor_3e34::GetRegisterParameter(1);
        CheckSettingDoesntClobber_Handle_Name_Tagged_TaggedIndex(target, args, args_4);
        BaselineAssembler::baseline_Move_Register_Register_d40a7(masm, target, arg);
        ArgumentSettingHelper_ac20::Set(masm, args, args_4);
    }
}

impl ArgumentSettingHelper_ac20 {
    #[inline]
    pub unsafe fn Set(masm: *mut BaselineAssembler, arg: Handle_Name, args: Tagged_TaggedIndex) {
        let target = StaticCallInterfaceDescriptor_3e34::GetRegisterParameter(2);
        CheckSettingDoesntClobber_Tagged_TaggedIndex(target, args);
        BaselineAssembler::Move_Handle_HeapObject(masm, target, Handle_HeapObject::new_Name(arg));
        ArgumentSettingHelper_7659::Set(masm, args);
    }
}

impl ArgumentSettingHelper_7659 {
    #[inline]
    pub unsafe fn Set(masm: *mut BaselineAssembler, arg: Tagged_TaggedIndex) {
        let target = StaticCallInterfaceDescriptor_3e34::GetRegisterParameter(3);
        CheckSettingDoesntClobber(target);
        BaselineAssembler::Move_Tagged_TaggedIndex(masm, target, arg);
    }
}

impl ArgumentSettingHelper_19ac {
    #[inline]
    pub unsafe fn Set(
        masm: *mut BaselineAssembler,
        arg: Handle_Name,
        args: Tagged_TaggedIndex,
        args_4: Tagged_TaggedIndex,
    ) {
        let target = StaticCallInterfaceDescriptor_LookupBaselineDescriptor::GetRegisterParameter(0);
        CheckSettingDoesntClobber_5c35(target, args, args_4);
        BaselineAssembler::Move_Handle_HeapObject(masm, target, Handle_HeapObject::new_Name(arg));
        ArgumentSettingHelper_a8e5::Set(masm, args, args_4);
    }
}

impl ArgumentSettingHelper_a8e5 {
    #[inline]
    pub unsafe fn Set(masm: *mut BaselineAssembler, arg: Tagged_TaggedIndex, args: Tagged_TaggedIndex) {
        let target = StaticCallInterfaceDescriptor_LookupBaselineDescriptor::GetRegisterParameter(1);
        CheckSettingDoesntClobber_Tagged_TaggedIndex(target, args);
        BaselineAssembler::Move_Tagged_TaggedIndex(masm, target, arg);
        ArgumentSettingHelper_a1bf::Set(masm, args);
    }
}

impl ArgumentSettingHelper_a1bf {
    #[inline]
    pub unsafe fn Set(masm: *mut BaselineAssembler, arg: Tagged_TaggedIndex) {
        let target = StaticCallInterfaceDescriptor_LookupBaselineDescriptor::GetRegisterParameter(2);
        CheckSettingDoesntClobber(target);
        BaselineAssembler::Move_Tagged_TaggedIndex(masm, target, arg);
    }
}

impl ArgumentSettingHelper_63fb {
    #[inline]
    pub unsafe fn Set(masm: *mut BaselineAssembler, arg: Register, args: Register) {
        let target = StaticCallInterfaceDescriptor_OnStackReplacementDescriptor::GetRegisterParameter(0);
        detail_CheckSettingDoesntClobber_Register_Register_Register_189_41442(target, args);
        BaselineAssembler::baseline_Move_Register_Register_d40a7(masm, target, arg);
        ArgumentSettingHelper_288a::Set(masm, args);
    }
}

impl ArgumentSettingHelper_288a {
    #[inline]
    pub unsafe fn Set(masm: *mut BaselineAssembler, arg: Register) {
        let target = StaticCallInterfaceDescriptor_OnStackReplacementDescriptor::GetRegisterParameter(1);
        CheckSettingDoesntClobber(target);
        BaselineAssembler::baseline_Move_Register_Register_d40a7(masm, target, arg);
    }
}

impl ArgumentSettingHelper_0235 {
    #[inline]
    pub unsafe fn Set(masm: *mut BaselineAssembler, arg: Register, args: i32) {
        let target = StaticCallInterfaceDescriptor_9093::GetRegisterParameter(0);
        CheckSettingDoesntClobber_i32(target, args);
        BaselineAssembler::baseline_Move_Register_Register_d40a7(masm, target, arg);
        ArgumentSettingHelper_156c::Set(masm, args);
    }
}

impl ArgumentSettingHelper_156c {
    #[inline]
    pub unsafe fn Set(masm: *mut BaselineAssembler, arg: i32) {
        let target = StaticCallInterfaceDescriptor_9093::GetRegisterParameter(1);
        CheckSettingDoesntClobber(target);
        BaselineAssembler::Move(masm, target, arg);
    }
}

impl ArgumentSettingHelper_5cc3 {
    #[inline]
    pub unsafe fn Set(
        masm: *mut BaselineAssembler,
        arg: crate::src::interpreter::bytecode_register::Register,
        args: Handle_Name,
        args_4: Register,
        args_5: Tagged_TaggedIndex,
    ) {
        let target = StaticCallInterfaceDescriptor_StoreBaselineDescriptor::GetRegisterParameter(0);
        CheckSettingDoesntClobber_Handle_Name_f369(target, args, args_4, args_5);
        BaselineAssembler::baseline_Move_Register_Register_46cee(masm, target, arg);
        ArgumentSettingHelper_2cfd::Set(masm, args, args_4, args_5);
    }
}

impl ArgumentSettingHelper_40fc {
    #[inline]
    pub unsafe fn Set(
        masm: *mut BaselineAssembler,
        arg: crate::src::interpreter::bytecode_register::Register,
        args: Register,
        args_4: Register,
        args_5: Tagged_TaggedIndex,
    ) {
        let target = StaticCallInterfaceDescriptor_StoreBaselineDescriptor::GetRegisterParameter(0);
        CheckSettingDoesntClobber_Register_9ed2(target, args, args_4, args_5);
        BaselineAssembler::baseline_Move_Register_Register_46cee(masm, target, arg);
        ArgumentSettingHelper_0749::Set(masm, args, args_4, args_5);
    }
}

impl ArgumentSettingHelper_19a2 {
    #[inline]
    pub unsafe fn Set(
        masm: *mut BaselineAssembler,
        arg: crate::src::interpreter::bytecode_register::Register,
        args: crate::src::interpreter::bytecode_register::Register,
        args_4: Register,
        args_5: Tagged_TaggedIndex,
    ) {
        let target = StaticCallInterfaceDescriptor_StoreBaselineDescriptor::GetRegisterParameter(0);
        CheckSettingDoesntClobber_Register_de5d(target, args, args_4, args_5);
        BaselineAssembler::baseline_Move_Register_Register_46cee(masm, target, arg);
        ArgumentSettingHelper_75a9::Set(masm, args, args_4, args_5);
    }
}

impl ArgumentSettingHelper_2cfd {
    #[inline]
    pub unsafe fn Set(masm: *mut BaselineAssembler, arg: Handle_Name, args: Register, args_4: Tagged_TaggedIndex) {
        let target = StaticCallInterfaceDescriptor_StoreBaselineDescriptor::GetRegisterParameter(1);
        detail_CheckSettingDoesntClobber_Register_Tagged_TaggedIndex_Register_Register_Tagged_TaggedIndex_189_d3c2a(
            target, args, args_4,
        );
        BaselineAssembler::Move_Handle_HeapObject(masm, target, Handle_HeapObject::new_Name(arg));
        ArgumentSettingHelper_49d9::Set(masm, args, args_4);
    }
}

impl ArgumentSettingHelper_0749 {
    #[inline]
    pub unsafe fn Set(masm: *mut BaselineAssembler, arg: Register, args: Register, args_4: Tagged_TaggedIndex) {
        let target = StaticCallInterfaceDescriptor_StoreBaselineDescriptor::GetRegisterParameter(1);
        detail_CheckSettingDoesntClobber_Register_Tagged_TaggedIndex_Register_Register_Tagged_TaggedIndex_189_d3c2a(
            target, args, args_4,
        );
        BaselineAssembler::baseline_Move_Register_Register_d40a7(masm, target, arg);
        ArgumentSettingHelper_49d9::Set(masm, args, args_4);
    }
}

impl ArgumentSettingHelper_75a9 {
    #[inline]
    pub unsafe fn Set(
        masm: *mut BaselineAssembler,
        arg: crate::src::interpreter::bytecode_register::Register,
        args: Register,
        args_4: Tagged_TaggedIndex,
    ) {
        let target = StaticCallInterfaceDescriptor_StoreBaselineDescriptor::GetRegisterParameter(1);
        detail_CheckSettingDoesntClobber_Register_Tagged_TaggedIndex_Register_Register_Tagged_TaggedIndex_189_d3c2a(
            target, args, args_4,
        );
        BaselineAssembler::baseline_Move_Register_Register_46cee(masm, target, arg);
        ArgumentSettingHelper_49d9::Set(masm, args, args_4);
    }
}

impl ArgumentSettingHelper_49d9 {
    #[inline]
    pub unsafe fn Set(masm: *mut BaselineAssembler, arg: Register, args: Tagged_TaggedIndex) {
        let target = StaticCallInterfaceDescriptor_StoreBaselineDescriptor::GetRegisterParameter(2);
        CheckSettingDoesntClobber_Tagged_TaggedIndex(target, args);
        BaselineAssembler::baseline_Move_Register_Register_d40a7(masm, target, arg);
        ArgumentSettingHelper_2dcd::Set(masm, args);
    }
}

impl ArgumentSettingHelper_2dcd {
    #[inline]
    pub unsafe fn Set(masm: *mut BaselineAssembler, arg: Tagged_TaggedIndex) {
        let target = StaticCallInterfaceDescriptor_StoreBaselineDescriptor::GetRegisterParameter(3);
        CheckSettingDoesntClobber(target);
        BaselineAssembler::Move_Tagged_TaggedIndex(masm, target, arg);
    }
}

impl ArgumentSettingHelper_15a0 {
    #[inline]
    pub unsafe fn Set(
        masm: *mut BaselineAssembler,
        arg: Register,
        args: Register,
        args_4: Tagged_Smi,
        args_5: Tagged_TaggedIndex,
    ) {
        let target = StaticCallInterfaceDescriptor_e73c::GetRegisterParameter(0);
        CheckSettingDoesntClobber_Register_9cfe(target, args, args_4, args_5);
        BaselineAssembler::baseline_Move_Register_Register_d40a7(masm, target, arg);
        ArgumentSettingHelper_f8b2::Set(masm, args, args_4, args_5);
    }
}

impl ArgumentSettingHelper_f8b2 {
    #[inline]
    pub unsafe fn Set(masm: *mut BaselineAssembler, arg: Register, args: Tagged_Smi, args_4: Tagged_TaggedIndex) {
        let target = StaticCallInterfaceDescriptor_e73c::GetRegisterParameter(1);
        CheckSettingDoesntClobber_Tagged_Smi_Tagged_TaggedIndex(target, args, args_4);
        BaselineAssembler::baseline_Move_Register_Register_d40a7(masm, target, arg);
        ArgumentSettingHelper_1af8::Set(masm, args, args_4);
    }
}

impl ArgumentSettingHelper_1af8 {
    #[inline]
    pub unsafe fn Set(masm: *mut BaselineAssembler, arg: Tagged_Smi, args: Tagged_TaggedIndex) {
        let target = StaticCallInterfaceDescriptor_e73c::GetRegisterParameter(2);
        CheckSettingDoesntClobber_Tagged_TaggedIndex(target, args);
        BaselineAssembler::Move_Tagged_Smi(masm, target, arg);
        ArgumentSettingHelper_bb3d::Set(masm, args);
    }
}

impl ArgumentSettingHelper_bb3d {
    #[inline]
    pub unsafe fn Set(masm: *mut BaselineAssembler, arg: Tagged_TaggedIndex) {
        let target = StaticCallInterfaceDescriptor_e73c::GetRegisterParameter(3);
        CheckSettingDoesntClobber(target);
        BaselineAssembler::Move_Tagged_TaggedIndex(masm, target, arg);
    }
}

impl ArgumentSettingHelper_b78e {
    #[inline]
    pub unsafe fn Set(masm: *mut BaselineAssembler, arg: Register, args: Tagged_Smi) {
        let target = StaticCallInterfaceDescriptor_32f0::GetRegisterParameter(0);
        CheckSettingDoesntClobber_Tagged_Smi(target, args);
        BaselineAssembler::baseline_Move_Register_Register_d40a7(masm, target, arg);
        ArgumentSettingHelper_eddb::Set(masm, args);
    }
}

impl ArgumentSettingHelper_eddb {
    #[inline]
    pub unsafe fn Set(masm: *mut BaselineAssembler, arg: Tagged_Smi) {
        let target = StaticCallInterfaceDescriptor_32f0::GetRegisterParameter(1);
        CheckSettingDoesntClobber(target);
        BaselineAssembler::Move_Tagged_Smi(masm, target, arg);
    }
}

impl ArgumentSettingHelper_2731 {
    #[inline]
    pub unsafe fn Set(masm: *mut BaselineAssembler, arg: Handle_Name, args: Register, args_4: Tagged_TaggedIndex) {
        let target = StaticCallInterfaceDescriptor_StoreGlobalBaselineDescriptor::GetRegisterParameter(0);
        detail_CheckSettingDoesntClobber_Register_Tagged_TaggedIndex_Register_Register_Tagged_TaggedIndex_189_d3c2a(
            target, args, args_4,
        );
        BaselineAssembler::Move_Handle_HeapObject(masm, target, Handle_HeapObject::new_Name(arg));
        ArgumentSettingHelper_7174::Set(masm, args, args_4);
    }
}

impl ArgumentSettingHelper_7174 {
    #[inline]
    pub unsafe fn Set(masm: *mut BaselineAssembler, arg: Register, args: Tagged_TaggedIndex) {
        let target = StaticCallInterfaceDescriptor_StoreGlobalBaselineDescriptor::GetRegisterParameter(1);
        CheckSettingDoesntClobber_Tagged_TaggedIndex(target, args);
        BaselineAssembler::baseline_Move_Register_Register_d40a7(masm, target, arg);
        ArgumentSettingHelper_03b4::Set(masm, args);
    }
}

impl ArgumentSettingHelper_03b4 {
    #[inline]
    pub unsafe fn Set(masm: *mut BaselineAssembler, arg: Tagged_TaggedIndex) {
        let target = StaticCallInterfaceDescriptor_StoreGlobalBaselineDescriptor::GetRegisterParameter(2);
        CheckSettingDoesntClobber(target);
        BaselineAssembler::Move_Tagged_TaggedIndex(masm, target, arg);
    }
}

impl ArgumentSettingHelper_378e {
    #[inline]
    pub unsafe fn Set(masm: *mut BaselineAssembler, arg: Register, args: i32, args_4: i32, args_5: i32) {
        let target = StaticCallInterfaceDescriptor_0c3f::GetRegisterParameter(0);
        CheckSettingDoesntClobber_i32_i32_i32(target, args, args_4, args_5);
        BaselineAssembler::baseline_Move_Register_Register_d40a7(masm, target, arg);
        ArgumentSettingHelper_bf3e::Set(masm, args, args_4, args_5);
    }
}

impl ArgumentSettingHelper_bf3e {
    #[inline]
    pub unsafe fn Set(masm: *mut BaselineAssembler, arg: i32, args: i32, args_4: i32) {
        let target = StaticCallInterfaceDescriptor_0c3f::GetRegisterParameter(1);
        CheckSettingDoesntClobber_i32_i32(target, args, args_4);
        BaselineAssembler::Move(masm, target, arg);
        ArgumentSettingHelper_10ca::Set(masm, args, args_4);
    }
}

impl ArgumentSettingHelper_10ca {
    #[inline]
    pub unsafe fn Set(masm: *mut BaselineAssembler, arg: i32, args: i32) {
        let target = StaticCallInterfaceDescriptor_0c3f::GetRegisterParameter(2);
        CheckSettingDoesntClobber_i32(target, args);
        BaselineAssembler::Move(masm, target, arg);
        ArgumentSettingHelper_1e60::Set(masm, args);
    }
}

impl ArgumentSettingHelper_1e60 {
    #[inline]
    pub unsafe fn Set(masm: *mut BaselineAssembler, arg: i32) {
        let target = StaticCallInterfaceDescriptor_0c3f::GetRegisterParameter(3);
        CheckSettingDoesntClobber(target);
        BaselineAssembler::Move(masm, target, arg);
    }
}

impl ArgumentSettingHelper_ToBooleanDescriptor_0_1_Register {
    #[inline]
    pub unsafe fn Set(masm: *mut BaselineAssembler, arg: Register) {
        let target = StaticCallInterfaceDescriptor_ToBooleanDescriptor::GetRegisterParameter(0);
        CheckSettingDoesntClobber(target);
        BaselineAssembler::baseline_Move_Register_Register_d40a7(masm, target, arg);
    }
}

impl ArgumentSettingHelper_6ad6 {
    #[inline]
    pub unsafe fn Set(masm: *mut BaselineAssembler, arg: Register) {
        let target = StaticCallInterfaceDescriptor_ca09::GetRegisterParameter(0);
        CheckSettingDoesntClobber(target);
        BaselineAssembler::baseline_Move_Register_Register_d40a7(masm, target, arg);
    }
}

impl ArgumentSettingHelper_ToNameDescriptor_0_1_Register {
    #[inline]
    pub unsafe fn Set(masm: *mut BaselineAssembler, arg: Register) {
        let target = StaticCallInterfaceDescriptor_ToNameDescriptor::GetRegisterParameter(0);
        CheckSettingDoesntClobber(target);
        BaselineAssembler::baseline_Move_Register_Register_d40a7(masm, target, arg);
    }
}

impl ArgumentSettingHelper_ToObjectDescriptor_0_1_Register {
    #[inline]
    pub unsafe fn Set(masm: *mut BaselineAssembler, arg: Register) {
        let target = StaticCallInterfaceDescriptor_ToObjectDescriptor::GetRegisterParameter(0);
        CheckSettingDoesntClobber(target);
        BaselineAssembler::baseline_Move_Register_Register_d40a7(masm, target, arg);
    }
}

impl ArgumentSettingHelper_ToStringDescriptor_0_1_Register {
    #[inline]
    pub unsafe fn Set(masm: *mut BaselineAssembler, arg: Register) {
        let target = StaticCallInterfaceDescriptor_ToStringDescriptor::GetRegisterParameter(0);
        CheckSettingDoesntClobber(target);
        BaselineAssembler::baseline_Move_Register_Register_d40a7(masm, target, arg);
    }
}

impl ArgumentSettingHelper_b47f {
    #[inline]
    pub unsafe fn Set(masm: *mut BaselineAssembler, arg: Register, args: u32) {
        let target = StaticCallInterfaceDescriptor_73c3::GetRegisterParameter(0);
        CheckSettingDoesntClobber_u32(target, args);
        BaselineAssembler::baseline_Move_Register_Register_d40a7(masm, target, arg);
        ArgumentSettingHelper_96d1::Set(masm, args);
    }
}

impl ArgumentSettingHelper_96d1 {
    #[inline]
    pub unsafe fn Set(masm: *mut BaselineAssembler, arg: u32) {
        let target = StaticCallInterfaceDescriptor_73c3::GetRegisterParameter(1);
        CheckSettingDoesntClobber(target);
        BaselineAssembler::Move(masm, target, arg as i32);
    }
}

impl ArgumentSettingHelper_3734 {
    #[inline]
    pub unsafe fn Set(masm: *mut BaselineAssembler, arg: Register, args: u32) {
        let target = StaticCallInterfaceDescriptor_UnaryOp_BaselineDescriptor::GetRegisterParameter(0);
        CheckSettingDoesntClobber_u32(target, args);
        BaselineAssembler::baseline_Move_Register_Register_d40a7(masm, target, arg);
        ArgumentSettingHelper_5010::Set(masm, args);
    }
}

impl ArgumentSettingHelper_5010 {
    #[inline]
    pub unsafe fn Set(masm: *mut BaselineAssembler, arg: u32) {
        let target = StaticCallInterfaceDescriptor_UnaryOp_BaselineDescriptor::GetRegisterParameter(1);
        CheckSettingDoesntClobber(target);
        BaselineAssembler::Move(masm, target, arg as i32);
    }
}

impl ArgumentSettingHelper_8ec1 {
    #[inline]
    pub unsafe fn Set(masm: *mut BaselineAssembler, arg: Register, args: i32) {
        let target = StaticCallInterfaceDescriptor_131b::GetRegisterParameter(0);
        CheckSettingDoesntClobber_i32(target, args);
        BaselineAssembler::baseline_Move_Register_Register_d40a7(masm, target, arg);
        ArgumentSettingHelper_4fb9::Set(masm, args);
    }
}

impl ArgumentSettingHelper_4fb9 {
    #[inline]
    pub unsafe fn Set(masm: *mut BaselineAssembler, arg: i32) {
        let target = StaticCallInterfaceDescriptor_131b::GetRegisterParameter(1);
        CheckSettingDoesntClobber(target);
        BaselineAssembler::Move(masm, target, arg);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArgumentSettingHelper_258c {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArgumentSettingHelper_8add {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArgumentSettingHelper_9dbf {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArgumentSettingHelper_2173 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArgumentSettingHelper_e700 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArgumentSettingHelper_5536 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArgumentSettingHelper_2aaa {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArgumentSettingHelper_9938 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArgumentSettingHelper_1fb4 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArgumentSettingHelper_4f06 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArgumentSettingHelper_d078 {
    pub _empty: u8,
}

impl ArgumentSettingHelper_258c {
    #[inline]
    pub unsafe fn Set(masm: *mut BaselineAssembler, list: RegisterList) {
        let mut i: i32 = 0;
        while i < StaticCallInterfaceDescriptor_AsyncFunctionAwaitDescriptor::GetRegisterParameterCount() {
            let target = StaticCallInterfaceDescriptor_AsyncFunctionAwaitDescriptor::GetRegisterParameter(i);
            BaselineAssembler::Move_Register_Operand(
                masm,
                target,
                BaselineAssembler::RegisterFrameOperand(list.op_index(i as usize)),
            );
            i = i.wrapping_add(1);
        }
    }
}

impl ArgumentSettingHelper_8add {
    #[inline]
    pub unsafe fn Set(masm: *mut BaselineAssembler, list: RegisterList) {
        let mut i: i32 = 0;
        while i < StaticCallInterfaceDescriptor_AsyncFunctionEnterDescriptor::GetRegisterParameterCount() {
            let target = StaticCallInterfaceDescriptor_AsyncFunctionEnterDescriptor::GetRegisterParameter(i);
            BaselineAssembler::Move_Register_Operand(
                masm,
                target,
                BaselineAssembler::RegisterFrameOperand(list.op_index(i as usize)),
            );
            i = i.wrapping_add(1);
        }
    }
}

impl ArgumentSettingHelper_9dbf {
    #[inline]
    pub unsafe fn Set(masm: *mut BaselineAssembler, list: RegisterList) {
        let mut i: i32 = 0;
        while i < StaticCallInterfaceDescriptor_AsyncFunctionRejectDescriptor::GetRegisterParameterCount() {
            let target = StaticCallInterfaceDescriptor_AsyncFunctionRejectDescriptor::GetRegisterParameter(i);
            BaselineAssembler::Move_Register_Operand(
                masm,
                target,
                BaselineAssembler::RegisterFrameOperand(list.op_index(i as usize)),
            );
            i = i.wrapping_add(1);
        }
    }
}

impl ArgumentSettingHelper_2173 {
    #[inline]
    pub unsafe fn Set(masm: *mut BaselineAssembler, list: RegisterList) {
        let mut i: i32 = 0;
        while i < StaticCallInterfaceDescriptor_AsyncFunctionResolveDescriptor::GetRegisterParameterCount() {
            let target = StaticCallInterfaceDescriptor_AsyncFunctionResolveDescriptor::GetRegisterParameter(i);
            BaselineAssembler::Move_Register_Operand(
                masm,
                target,
                BaselineAssembler::RegisterFrameOperand(list.op_index(i as usize)),
            );
            i = i.wrapping_add(1);
        }
    }
}

impl ArgumentSettingHelper_e700 {
    #[inline]
    pub unsafe fn Set(masm: *mut BaselineAssembler, list: RegisterList) {
        let mut i: i32 = 0;
        while i < StaticCallInterfaceDescriptor_AsyncGeneratorAwaitDescriptor::GetRegisterParameterCount() {
            let target = StaticCallInterfaceDescriptor_AsyncGeneratorAwaitDescriptor::GetRegisterParameter(i);
            BaselineAssembler::Move_Register_Operand(
                masm,
                target,
                BaselineAssembler::RegisterFrameOperand(list.op_index(i as usize)),
            );
            i = i.wrapping_add(1);
        }
    }
}

impl ArgumentSettingHelper_5536 {
    #[inline]
    pub unsafe fn Set(masm: *mut BaselineAssembler, list: RegisterList) {
        let mut i: i32 = 0;
        while i < StaticCallInterfaceDescriptor_AsyncGeneratorRejectDescriptor::GetRegisterParameterCount() {
            let target = StaticCallInterfaceDescriptor_AsyncGeneratorRejectDescriptor::GetRegisterParameter(i);
            BaselineAssembler::Move_Register_Operand(
                masm,
                target,
                BaselineAssembler::RegisterFrameOperand(list.op_index(i as usize)),
            );
            i = i.wrapping_add(1);
        }
    }
}

impl ArgumentSettingHelper_2aaa {
    #[inline]
    pub unsafe fn Set(masm: *mut BaselineAssembler, list: RegisterList) {
        let mut i: i32 = 0;
        while i < StaticCallInterfaceDescriptor_AsyncGeneratorResolveDescriptor::GetRegisterParameterCount() {
            let target = StaticCallInterfaceDescriptor_AsyncGeneratorResolveDescriptor::GetRegisterParameter(i);
            BaselineAssembler::Move_Register_Operand(
                masm,
                target,
                BaselineAssembler::RegisterFrameOperand(list.op_index(i as usize)),
            );
            i = i.wrapping_add(1);
        }
    }
}

impl ArgumentSettingHelper_9938 {
    #[inline]
    pub unsafe fn Set(masm: *mut BaselineAssembler, list: RegisterList) {
        let mut i: i32 = 0;
        while i < StaticCallInterfaceDescriptor_c91d::GetRegisterParameterCount() {
            let target = StaticCallInterfaceDescriptor_c91d::GetRegisterParameter(i);
            BaselineAssembler::Move_Register_Operand(
                masm,
                target,
                BaselineAssembler::RegisterFrameOperand(list.op_index(i as usize)),
            );
            i = i.wrapping_add(1);
        }
    }
}

impl ArgumentSettingHelper_1fb4 {
    #[inline]
    pub unsafe fn Set(masm: *mut BaselineAssembler, list: RegisterList) {
        let mut i: i32 = 0;
        while i < StaticCallInterfaceDescriptor_CopyDataPropertiesDescriptor::GetRegisterParameterCount() {
            let target = StaticCallInterfaceDescriptor_CopyDataPropertiesDescriptor::GetRegisterParameter(i);
            BaselineAssembler::Move_Register_Operand(
                masm,
                target,
                BaselineAssembler::RegisterFrameOperand(list.op_index(i as usize)),
            );
            i = i.wrapping_add(1);
        }
    }
}

impl ArgumentSettingHelper_4f06 {
    #[inline]
    pub unsafe fn Set(masm: *mut BaselineAssembler, list: RegisterList) {
        let mut i: i32 = 0;
        while i < StaticCallInterfaceDescriptor_CreateGeneratorObjectDescriptor::GetRegisterParameterCount() {
            let target = StaticCallInterfaceDescriptor_CreateGeneratorObjectDescriptor::GetRegisterParameter(i);
            BaselineAssembler::Move_Register_Operand(
                masm,
                target,
                BaselineAssembler::RegisterFrameOperand(list.op_index(i as usize)),
            );
            i = i.wrapping_add(1);
        }
    }
}

impl ArgumentSettingHelper_d078 {
    #[inline]
    pub unsafe fn Set(masm: *mut BaselineAssembler, list: RegisterList) {
        let mut i: i32 = 0;
        while i < StaticCallInterfaceDescriptor_CreateIterResultObjectDescriptor::GetRegisterParameterCount() {
            let target = StaticCallInterfaceDescriptor_CreateIterResultObjectDescriptor::GetRegisterParameter(i);
            BaselineAssembler::Move_Register_Operand(
                masm,
                target,
                BaselineAssembler::RegisterFrameOperand(list.op_index(i as usize)),
            );
            i = i.wrapping_add(1);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArgumentSettingHelper_43d1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArgumentSettingHelper_923c {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArgumentSettingHelper_5376 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArgumentSettingHelper_6dee {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArgumentSettingHelper_8702 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArgumentSettingHelper_df63 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArgumentSettingHelper_9143 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArgumentSettingHelper_cf26 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArgumentSettingHelper_9c56 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArgumentSettingHelper_cc8a {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArgumentSettingHelper_4d04 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArgumentSettingHelper_667c {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArgumentSettingHelper_8ac9 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArgumentSettingHelper_550e {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArgumentSettingHelper_4cfd {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArgumentSettingHelper_1709 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArgumentSettingHelper_5d04 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArgumentSettingHelper_6c3c {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArgumentSettingHelper_d55d {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArgumentSettingHelper_7187 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArgumentSettingHelper_ForInNextDescriptor_5_0_Operand {
    pub _empty: u8,
}

impl ArgumentSettingHelper_43d1 {
    #[inline]
    pub unsafe fn Set(masm: *mut BaselineAssembler, arg: RootIndex, args: RegisterList) {
        if CallTrampolineDescriptor::kStackArgumentOrder == stack_argument_order::kDefault {
            BaselineAssembler::Push_RootIndex_RegisterList(masm, arg, args);
        } else {
            BaselineAssembler::PushReverse_RootIndex_RegisterList(masm, arg, args);
        }
    }
}

impl ArgumentSettingHelper_923c {
    #[inline]
    pub unsafe fn Set(
        masm: *mut BaselineAssembler,
        arg: RootIndex,
        args: crate::src::interpreter::bytecode_register::Register,
        args_4: crate::src::interpreter::bytecode_register::Register,
    ) {
        if CallTrampoline_BaselineDescriptor::kStackArgumentOrder == stack_argument_order::kDefault {
            BaselineAssembler::Push_RootIndex_Register_Register(masm, arg, args, args_4);
        } else {
            BaselineAssembler::PushReverse_RootIndex_Register_Register(masm, arg, args, args_4);
        }
    }
}

impl ArgumentSettingHelper_5376 {
    #[inline]
    pub unsafe fn Set(
        masm: *mut BaselineAssembler,
        arg: RootIndex,
        args: crate::src::interpreter::bytecode_register::Register,
    ) {
        if CallTrampoline_BaselineDescriptor::kStackArgumentOrder == stack_argument_order::kDefault {
            BaselineAssembler::Push_RootIndex_Register(masm, arg, args);
        } else {
            BaselineAssembler::PushReverse_RootIndex_Register(masm, arg, args);
        }
    }
}

impl ArgumentSettingHelper_6dee {
    #[inline]
    pub unsafe fn Set(masm: *mut BaselineAssembler, arg: RootIndex, args: RegisterList) {
        if CallTrampoline_BaselineDescriptor::kStackArgumentOrder == stack_argument_order::kDefault {
            BaselineAssembler::Push_RootIndex_RegisterList(masm, arg, args);
        } else {
            BaselineAssembler::PushReverse_RootIndex_RegisterList(masm, arg, args);
        }
    }
}

impl ArgumentSettingHelper_8702 {
    #[inline]
    pub unsafe fn Set(masm: *mut BaselineAssembler, arg: RootIndex) {
        if CallTrampoline_BaselineDescriptor::kStackArgumentOrder == stack_argument_order::kDefault {
            BaselineAssembler::Push_RootIndex(masm, arg);
        } else {
            BaselineAssembler::PushReverse_RootIndex(masm, arg);
        }
    }
}

impl ArgumentSettingHelper_df63 {
    #[inline]
    pub unsafe fn Set(
        masm: *mut BaselineAssembler,
        arg: crate::src::interpreter::bytecode_register::Register,
        args: crate::src::interpreter::bytecode_register::Register,
        args_4: crate::src::interpreter::bytecode_register::Register,
    ) {
        if CallTrampoline_BaselineDescriptor::kStackArgumentOrder == stack_argument_order::kDefault {
            BaselineAssembler::Push_Register_Register_Register(masm, arg, args, args_4);
        } else {
            BaselineAssembler::PushReverse_Register_Register_Register(masm, arg, args, args_4);
        }
    }
}

impl ArgumentSettingHelper_9143 {
    #[inline]
    pub unsafe fn Set(
        masm: *mut BaselineAssembler,
        arg: crate::src::interpreter::bytecode_register::Register,
        args: crate::src::interpreter::bytecode_register::Register,
    ) {
        if CallTrampoline_BaselineDescriptor::kStackArgumentOrder == stack_argument_order::kDefault {
            BaselineAssembler::baseline_Push_Register_Register_Register_Register_482_54f68(masm, arg, args);
        } else {
            BaselineAssembler::PushReverse_Register_Register(masm, arg, args);
        }
    }
}

impl ArgumentSettingHelper_cf26 {
    #[inline]
    pub unsafe fn Set(masm: *mut BaselineAssembler, arg: crate::src::interpreter::bytecode_register::Register) {
        if CallTrampoline_BaselineDescriptor::kStackArgumentOrder == stack_argument_order::kDefault {
            BaselineAssembler::baseline_Push_Register_Register_482_5cb59(masm, arg);
        } else {
            BaselineAssembler::PushReverse_Register(masm, arg);
        }
    }
}

impl ArgumentSettingHelper_9c56 {
    #[inline]
    pub unsafe fn Set(masm: *mut BaselineAssembler, arg: RegisterList) {
        if CallTrampoline_BaselineDescriptor::kStackArgumentOrder == stack_argument_order::kDefault {
            BaselineAssembler::Push_RegisterList(masm, arg);
        } else {
            BaselineAssembler::PushReverse_RegisterList(masm, arg);
        }
    }
}

impl ArgumentSettingHelper_cc8a {
    #[inline]
    pub unsafe fn Set(
        masm: *mut BaselineAssembler,
        arg: RootIndex,
        args: crate::src::interpreter::bytecode_register::Register,
        args_4: crate::src::interpreter::bytecode_register::Register,
    ) {
        if CallTrampoline_Baseline_CompactDescriptor::kStackArgumentOrder == stack_argument_order::kDefault {
            BaselineAssembler::Push_RootIndex_Register_Register(masm, arg, args, args_4);
        } else {
            BaselineAssembler::PushReverse_RootIndex_Register_Register(masm, arg, args, args_4);
        }
    }
}

impl ArgumentSettingHelper_4d04 {
    #[inline]
    pub unsafe fn Set(
        masm: *mut BaselineAssembler,
        arg: RootIndex,
        args: crate::src::interpreter::bytecode_register::Register,
    ) {
        if CallTrampoline_Baseline_CompactDescriptor::kStackArgumentOrder == stack_argument_order::kDefault {
            BaselineAssembler::Push_RootIndex_Register(masm, arg, args);
        } else {
            BaselineAssembler::PushReverse_RootIndex_Register(masm, arg, args);
        }
    }
}

impl ArgumentSettingHelper_667c {
    #[inline]
    pub unsafe fn Set(masm: *mut BaselineAssembler, arg: RootIndex, args: RegisterList) {
        if CallTrampoline_Baseline_CompactDescriptor::kStackArgumentOrder == stack_argument_order::kDefault {
            BaselineAssembler::Push_RootIndex_RegisterList(masm, arg, args);
        } else {
            BaselineAssembler::PushReverse_RootIndex_RegisterList(masm, arg, args);
        }
    }
}

impl ArgumentSettingHelper_8ac9 {
    #[inline]
    pub unsafe fn Set(masm: *mut BaselineAssembler, arg: RootIndex) {
        if CallTrampoline_Baseline_CompactDescriptor::kStackArgumentOrder == stack_argument_order::kDefault {
            BaselineAssembler::Push_RootIndex(masm, arg);
        } else {
            BaselineAssembler::PushReverse_RootIndex(masm, arg);
        }
    }
}

impl ArgumentSettingHelper_550e {
    #[inline]
    pub unsafe fn Set(
        masm: *mut BaselineAssembler,
        arg: crate::src::interpreter::bytecode_register::Register,
        args: crate::src::interpreter::bytecode_register::Register,
        args_4: crate::src::interpreter::bytecode_register::Register,
    ) {
        if CallTrampoline_Baseline_CompactDescriptor::kStackArgumentOrder == stack_argument_order::kDefault {
            BaselineAssembler::Push_Register_Register_Register(masm, arg, args, args_4);
        } else {
            BaselineAssembler::PushReverse_Register_Register_Register(masm, arg, args, args_4);
        }
    }
}

impl ArgumentSettingHelper_4cfd {
    #[inline]
    pub unsafe fn Set(
        masm: *mut BaselineAssembler,
        arg: crate::src::interpreter::bytecode_register::Register,
        args: crate::src::interpreter::bytecode_register::Register,
    ) {
        if CallTrampoline_Baseline_CompactDescriptor::kStackArgumentOrder == stack_argument_order::kDefault {
            BaselineAssembler::baseline_Push_Register_Register_Register_Register_482_54f68(masm, arg, args);
        } else {
            BaselineAssembler::PushReverse_Register_Register(masm, arg, args);
        }
    }
}

impl ArgumentSettingHelper_1709 {
    #[inline]
    pub unsafe fn Set(masm: *mut BaselineAssembler, arg: crate::src::interpreter::bytecode_register::Register) {
        if CallTrampoline_Baseline_CompactDescriptor::kStackArgumentOrder == stack_argument_order::kDefault {
            BaselineAssembler::baseline_Push_Register_Register_482_5cb59(masm, arg);
        } else {
            BaselineAssembler::PushReverse_Register(masm, arg);
        }
    }
}

impl ArgumentSettingHelper_5d04 {
    #[inline]
    pub unsafe fn Set(masm: *mut BaselineAssembler, arg: RegisterList) {
        if CallTrampoline_Baseline_CompactDescriptor::kStackArgumentOrder == stack_argument_order::kDefault {
            BaselineAssembler::Push_RegisterList(masm, arg);
        } else {
            BaselineAssembler::PushReverse_RegisterList(masm, arg);
        }
    }
}

impl ArgumentSettingHelper_6c3c {
    #[inline]
    pub unsafe fn Set(masm: *mut BaselineAssembler, arg: RegisterList) {
        if CallWithSpread_BaselineDescriptor::kStackArgumentOrder == stack_argument_order::kDefault {
            BaselineAssembler::Push_RegisterList(masm, arg);
        } else {
            BaselineAssembler::PushReverse_RegisterList(masm, arg);
        }
    }
}

impl ArgumentSettingHelper_d55d {
    #[inline]
    pub unsafe fn Set(masm: *mut BaselineAssembler, arg: RootIndex, args: RegisterList) {
        if ConstructWithSpread_BaselineDescriptor::kStackArgumentOrder == stack_argument_order::kDefault {
            BaselineAssembler::Push_RootIndex_RegisterList(masm, arg, args);
        } else {
            BaselineAssembler::PushReverse_RootIndex_RegisterList(masm, arg, args);
        }
    }
}

impl ArgumentSettingHelper_7187 {
    #[inline]
    pub unsafe fn Set(masm: *mut BaselineAssembler, arg: RootIndex, args: RegisterList) {
        if Construct_BaselineDescriptor::kStackArgumentOrder == stack_argument_order::kDefault {
            BaselineAssembler::Push_RootIndex_RegisterList(masm, arg, args);
        } else {
            BaselineAssembler::PushReverse_RootIndex_RegisterList(masm, arg, args);
        }
    }
}

impl ArgumentSettingHelper_ForInNextDescriptor_5_0_Operand {
    #[inline]
    pub unsafe fn Set(masm: *mut BaselineAssembler, arg: Operand) {
        if StaticCallInterfaceDescriptor_ForInNextDescriptor::kStackArgumentOrder == stack_argument_order::kDefault {
            BaselineAssembler::Push_Operand(masm, arg);
        } else {
            BaselineAssembler::PushReverse_Operand(masm, arg);
        }
    }
}

pub unsafe fn MoveArgumentsForBuiltin_608_Register_Tagged_Smi_i32(
    masm: *mut BaselineAssembler,
    args: Register,
    args_3: Tagged_Smi,
    args_4: i32,
) {
    CheckArgs_da0b(masm, args, args_3, args_4);
    ArgumentSettingHelper_1fe9::Set(masm, args, args_3, args_4);
    if StaticCallInterfaceDescriptor_a0fa::HasContextParameter() {
        BaselineAssembler::LoadContext(masm, CallInterfaceDescriptor::ContextRegister());
    }
}

pub unsafe fn MoveArgumentsForBuiltin_554_Register_Register_i32(
    masm: *mut BaselineAssembler,
    args: crate::src::interpreter::bytecode_register::Register,
    args_3: Register,
    args_4: i32,
) {
    CheckArgs_62bf(masm, args, args_3, args_4);
    ArgumentSettingHelper_8b12::Set(masm, args, args_3, args_4);
    if StaticCallInterfaceDescriptor_a0fa::HasContextParameter() {
        BaselineAssembler::LoadContext(masm, CallInterfaceDescriptor::ContextRegister());
    }
}

pub unsafe fn MoveArgumentsForBuiltin_633_Register_Register_u32(
    masm: *mut BaselineAssembler,
    args: crate::src::interpreter::bytecode_register::Register,
    args_3: Register,
    args_4: u32,
) {
    CheckArgs_23cc(masm, args, args_3, args_4);
    ArgumentSettingHelper_87b4::Set(masm, args, args_3, args_4);
    if StaticCallInterfaceDescriptor_BinaryOp_BaselineDescriptor::HasContextParameter() {
        BaselineAssembler::LoadContext(masm, CallInterfaceDescriptor::ContextRegister());
    }
}

pub unsafe fn MoveArgumentsForBuiltin_555_Register_Tagged_Smi_i32(
    masm: *mut BaselineAssembler,
    args: Register,
    args_3: Tagged_Smi,
    args_4: i32,
) {
    CheckArgs_da0b(masm, args, args_3, args_4);
    ArgumentSettingHelper_1fe9::Set(masm, args, args_3, args_4);
    if StaticCallInterfaceDescriptor_a0fa::HasContextParameter() {
        BaselineAssembler::LoadContext(masm, CallInterfaceDescriptor::ContextRegister());
    }
}

pub unsafe fn MoveArgumentsForBuiltin_555_Register_Register_i32(
    masm: *mut BaselineAssembler,
    args: crate::src::interpreter::bytecode_register::Register,
    args_3: Register,
    args_4: i32,
) {
    CheckArgs_62bf(masm, args, args_3, args_4);
    ArgumentSettingHelper_8b12::Set(masm, args, args_3, args_4);
    if StaticCallInterfaceDescriptor_a0fa::HasContextParameter() {
        BaselineAssembler::LoadContext(masm, CallInterfaceDescriptor::ContextRegister());
    }
}

pub unsafe fn MoveArgumentsForBuiltin_557_Register_Tagged_Smi_i32(
    masm: *mut BaselineAssembler,
    args: Register,
    args_3: Tagged_Smi,
    args_4: i32,
) {
    CheckArgs_da0b(masm, args, args_3, args_4);
    ArgumentSettingHelper_1fe9::Set(masm, args, args_3, args_4);
    if StaticCallInterfaceDescriptor_a0fa::HasContextParameter() {
        BaselineAssembler::LoadContext(masm, CallInterfaceDescriptor::ContextRegister());
    }
}

pub unsafe fn MoveArgumentsForBuiltin_557_Register_Register_i32(
    masm: *mut BaselineAssembler,
    args: crate::src::interpreter::bytecode_register::Register,
    args_3: Register,
    args_4: i32,
) {
    CheckArgs_62bf(masm, args, args_3, args_4);
    ArgumentSettingHelper_8b12::Set(masm, args, args_3, args_4);
    if StaticCallInterfaceDescriptor_a0fa::HasContextParameter() {
        BaselineAssembler::LoadContext(masm, CallInterfaceDescriptor::ContextRegister());
    }
}

pub unsafe fn MoveArgumentsForBuiltin_635_Register_Register_u32(
    masm: *mut BaselineAssembler,
    args: crate::src::interpreter::bytecode_register::Register,
    args_3: Register,
    args_4: u32,
) {
    CheckArgs_23cc(masm, args, args_3, args_4);
    ArgumentSettingHelper_87b4::Set(masm, args, args_3, args_4);
    if StaticCallInterfaceDescriptor_BinaryOp_BaselineDescriptor::HasContextParameter() {
        BaselineAssembler::LoadContext(masm, CallInterfaceDescriptor::ContextRegister());
    }
}

pub unsafe fn MoveArgumentsForBuiltin_556_Register_Tagged_Smi_i32(
    masm: *mut BaselineAssembler,
    args: Register,
    args_3: Tagged_Smi,
    args_4: i32,
) {
    CheckArgs_da0b(masm, args, args_3, args_4);
    ArgumentSettingHelper_1fe9::Set(masm, args, args_3, args_4);
    if StaticCallInterfaceDescriptor_a0fa::HasContextParameter() {
        BaselineAssembler::LoadContext(masm, CallInterfaceDescriptor::ContextRegister());
    }
}

pub unsafe fn MoveArgumentsForBuiltin_556_Register_Register_i32(
    masm: *mut BaselineAssembler,
    args: crate::src::interpreter::bytecode_register::Register,
    args_3: Register,
    args_4: i32,
) {
    CheckArgs_62bf(masm, args, args_3, args_4);
    ArgumentSettingHelper_8b12::Set(masm, args, args_3, args_4);
    if StaticCallInterfaceDescriptor_a0fa::HasContextParameter() {
        BaselineAssembler::LoadContext(masm, CallInterfaceDescriptor::ContextRegister());
    }
}

pub unsafe fn MoveArgumentsForBuiltin_558_Register_Tagged_Smi_i32(
    masm: *mut BaselineAssembler,
    args: Register,
    args_3: Tagged_Smi,
    args_4: i32,
) {
    CheckArgs_da0b(masm, args, args_3, args_4);
    ArgumentSettingHelper_1fe9::Set(masm, args, args_3, args_4);
    if StaticCallInterfaceDescriptor_a0fa::HasContextParameter() {
        BaselineAssembler::LoadContext(masm, CallInterfaceDescriptor::ContextRegister());
    }
}

pub unsafe fn MoveArgumentsForBuiltin_558_Register_Register_i32(
    masm: *mut BaselineAssembler,
    args: crate::src::interpreter::bytecode_register::Register,
    args_3: Register,
    args_4: i32,
) {
    CheckArgs_62bf(masm, args, args_3, args_4);
    ArgumentSettingHelper_8b12::Set(masm, args, args_3, args_4);
    if StaticCallInterfaceDescriptor_a0fa::HasContextParameter() {
        BaselineAssembler::LoadContext(masm, CallInterfaceDescriptor::ContextRegister());
    }
}

pub unsafe fn MoveArgumentsForBuiltin_1146_Register_i32_Register(
    masm: *mut BaselineAssembler,
    args: Register,
    args_3: i32,
    args_4: Register,
) {
    CheckArgs_b6e8(masm, args, args_3, args_4);
    ArgumentSettingHelper_95c9::Set(masm, args, args_3, args_4);
    if StaticCallInterfaceDescriptor_ArrayDestructureDescriptor::HasContextParameter() {
        BaselineAssembler::LoadContext(masm, CallInterfaceDescriptor::ContextRegister());
    }
}

pub unsafe fn MoveArgumentsForBuiltin_275_RegisterList(masm: *mut BaselineAssembler, args: RegisterList) {
    CheckArgs_f298(masm, args);
    ArgumentSettingHelper_258c::Set(masm, args);
    if StaticCallInterfaceDescriptor_AsyncFunctionAwaitDescriptor::HasContextParameter() {
        BaselineAssembler::LoadContext(masm, CallInterfaceDescriptor::ContextRegister());
    }
}

pub unsafe fn MoveArgumentsForBuiltin_271_RegisterList(masm: *mut BaselineAssembler, args: RegisterList) {
    CheckArgs_2452(masm, args);
    ArgumentSettingHelper_8add::Set(masm, args);
    if StaticCallInterfaceDescriptor_AsyncFunctionEnterDescriptor::HasContextParameter() {
        BaselineAssembler::LoadContext(masm, CallInterfaceDescriptor::ContextRegister());
    }
}

pub unsafe fn MoveArgumentsForBuiltin_272_RegisterList(masm: *mut BaselineAssembler, args: RegisterList) {
    CheckArgs_fb4d(masm, args);
    ArgumentSettingHelper_9dbf::Set(masm, args);
    if StaticCallInterfaceDescriptor_AsyncFunctionRejectDescriptor::HasContextParameter() {
        BaselineAssembler::LoadContext(masm, CallInterfaceDescriptor::ContextRegister());
    }
}

pub unsafe fn MoveArgumentsForBuiltin_273_RegisterList(masm: *mut BaselineAssembler, args: RegisterList) {
    CheckArgs_59bd(masm, args);
    ArgumentSettingHelper_2173::Set(masm, args);
    if StaticCallInterfaceDescriptor_AsyncFunctionResolveDescriptor::HasContextParameter() {
        BaselineAssembler::LoadContext(masm, CallInterfaceDescriptor::ContextRegister());
    }
}

pub unsafe fn MoveArgumentsForBuiltin_887_RegisterList(masm: *mut BaselineAssembler, args: RegisterList) {
    CheckArgs_f17b(masm, args);
    ArgumentSettingHelper_e700::Set(masm, args);
    if StaticCallInterfaceDescriptor_AsyncGeneratorAwaitDescriptor::HasContextParameter() {
        BaselineAssembler::LoadContext(masm, CallInterfaceDescriptor::ContextRegister());
    }
}

pub unsafe fn MoveArgumentsForBuiltin_879_RegisterList(masm: *mut BaselineAssembler, args: RegisterList) {
    CheckArgs_d5ac(masm, args);
    ArgumentSettingHelper_5536::Set(masm, args);
    if StaticCallInterfaceDescriptor_AsyncGeneratorRejectDescriptor::HasContextParameter() {
        BaselineAssembler::LoadContext(masm, CallInterfaceDescriptor::ContextRegister());
    }
}

pub unsafe fn MoveArgumentsForBuiltin_878_RegisterList(masm: *mut BaselineAssembler, args: RegisterList) {
    CheckArgs_80d6(masm, args);
    ArgumentSettingHelper_2aaa::Set(masm, args);
    if StaticCallInterfaceDescriptor_AsyncGeneratorResolveDescriptor::HasContextParameter() {
        BaselineAssembler::LoadContext(masm, CallInterfaceDescriptor::ContextRegister());
    }
}

pub unsafe fn MoveArgumentsForBuiltin_880_RegisterList(masm: *mut BaselineAssembler, args: RegisterList) {
    CheckArgs_e03c(masm, args);
    ArgumentSettingHelper_9938::Set(masm, args);
    if StaticCallInterfaceDescriptor_c91d::HasContextParameter() {
        BaselineAssembler::LoadContext(masm, CallInterfaceDescriptor::ContextRegister());
    }
}

pub unsafe fn MoveArgumentsForBuiltin_100_i32_i32(masm: *mut BaselineAssembler, args: i32, args_3: i32) {
    CheckArgs_e7db(masm, args, args_3);
    ArgumentSettingHelper_2850::Set(masm, args, args_3);
    if StaticCallInterfaceDescriptor_BaselineLeaveFrameDescriptor::HasContextParameter() {
        BaselineAssembler::LoadContext(masm, CallInterfaceDescriptor::ContextRegister());
    }
}

pub unsafe fn MoveArgumentsForBuiltin_99_Register_Register(
    masm: *mut BaselineAssembler,
    args: Register,
    args_3: Register,
) {
    CheckArgs_d894(masm, args, args_3);
    ArgumentSettingHelper_63fb::Set(masm, args, args_3);
    if StaticCallInterfaceDescriptor_OnStackReplacementDescriptor::HasContextParameter() {
        BaselineAssembler::LoadContext(masm, CallInterfaceDescriptor::ContextRegister());
    }
}

pub unsafe fn MoveArgumentsForBuiltin_97_Register_3700(
    masm: *mut BaselineAssembler,
    args: Register,
    args_3: Register,
    args_4: Register,
    args_5: i32,
    args_6: Register,
    args_7: Handle_BytecodeArray,
) {
    CheckArgs_cdfc(masm, args, args_3, args_4, args_5, args_6, args_7);
    ArgumentSettingHelper_54c6::Set(masm, args, args_3, args_4, args_5, args_6, args_7);
    if StaticCallInterfaceDescriptor_90a0::HasContextParameter() {
        BaselineAssembler::LoadContext(masm, CallInterfaceDescriptor::ContextRegister());
    }
}

pub unsafe fn MoveArgumentsForBuiltin_614_Register_Tagged_Smi_i32(
    masm: *mut BaselineAssembler,
    args: Register,
    args_3: Tagged_Smi,
    args_4: i32,
) {
    CheckArgs_da0b(masm, args, args_3, args_4);
    ArgumentSettingHelper_1fe9::Set(masm, args, args_3, args_4);
    if StaticCallInterfaceDescriptor_a0fa::HasContextParameter() {
        BaselineAssembler::LoadContext(masm, CallInterfaceDescriptor::ContextRegister());
    }
}

pub unsafe fn MoveArgumentsForBuiltin_584_Register_Register_i32(
    masm: *mut BaselineAssembler,
    args: crate::src::interpreter::bytecode_register::Register,
    args_3: Register,
    args_4: i32,
) {
    CheckArgs_62bf(masm, args, args_3, args_4);
    ArgumentSettingHelper_8b12::Set(masm, args, args_3, args_4);
    if StaticCallInterfaceDescriptor_a0fa::HasContextParameter() {
        BaselineAssembler::LoadContext(masm, CallInterfaceDescriptor::ContextRegister());
    }
}

pub unsafe fn MoveArgumentsForBuiltin_585_Register_Tagged_Smi_i32(
    masm: *mut BaselineAssembler,
    args: Register,
    args_3: Tagged_Smi,
    args_4: i32,
) {
    CheckArgs_da0b(masm, args, args_3, args_4);
    ArgumentSettingHelper_1fe9::Set(masm, args, args_3, args_4);
    if StaticCallInterfaceDescriptor_a0fa::HasContextParameter() {
        BaselineAssembler::LoadContext(masm, CallInterfaceDescriptor::ContextRegister());
    }
}

pub unsafe fn MoveArgumentsForBuiltin_585_Register_Register_i32(
    masm: *mut BaselineAssembler,
    args: crate::src::interpreter::bytecode_register::Register,
    args_3: Register,
    args_4: i32,
) {
    CheckArgs_62bf(masm, args, args_3, args_4);
    ArgumentSettingHelper_8b12::Set(masm, args, args_3, args_4);
    if StaticCallInterfaceDescriptor_a0fa::HasContextParameter() {
        BaselineAssembler::LoadContext(masm, CallInterfaceDescriptor::ContextRegister());
    }
}

pub unsafe fn MoveArgumentsForBuiltin_586_Register_Tagged_Smi_i32(
    masm: *mut BaselineAssembler,
    args: Register,
    args_3: Tagged_Smi,
    args_4: i32,
) {
    CheckArgs_da0b(masm, args, args_3, args_4);
    ArgumentSettingHelper_1fe9::Set(masm, args, args_3, args_4);
    if StaticCallInterfaceDescriptor_a0fa::HasContextParameter() {
        BaselineAssembler::LoadContext(masm, CallInterfaceDescriptor::ContextRegister());
    }
}

pub unsafe fn MoveArgumentsForBuiltin_586_Register_Register_i32(
    masm: *mut BaselineAssembler,
    args: crate::src::interpreter::bytecode_register::Register,
    args_3: Register,
    args_4: i32,
) {
    CheckArgs_62bf(masm, args, args_3, args_4);
    ArgumentSettingHelper_8b12::Set(masm, args, args_3, args_4);
    if StaticCallInterfaceDescriptor_a0fa::HasContextParameter() {
        BaselineAssembler::LoadContext(masm, CallInterfaceDescriptor::ContextRegister());
    }
}

pub unsafe fn MoveArgumentsForBuiltin_681_Register_i32(masm: *mut BaselineAssembler, args: Register, args_3: i32) {
    CheckArgs_cc63(masm, args, args_3);
    ArgumentSettingHelper_8ec1::Set(masm, args, args_3);
    if StaticCallInterfaceDescriptor_131b::HasContextParameter() {
        BaselineAssembler::LoadContext(masm, CallInterfaceDescriptor::ContextRegister());
    }
}

pub unsafe fn MoveArgumentsForBuiltin_682_Register_i32(masm: *mut BaselineAssembler, args: Register, args_3: i32) {
    CheckArgs_cc63(masm, args, args_3);
    ArgumentSettingHelper_8ec1::Set(masm, args, args_3);
    if StaticCallInterfaceDescriptor_131b::HasContextParameter() {
        BaselineAssembler::LoadContext(masm, CallInterfaceDescriptor::ContextRegister());
    }
}

pub unsafe fn MoveArgumentsForBuiltin_683_Register_i32(masm: *mut BaselineAssembler, args: Register, args_3: i32) {
    CheckArgs_cc63(masm, args, args_3);
    ArgumentSettingHelper_8ec1::Set(masm, args, args_3);
    if StaticCallInterfaceDescriptor_131b::HasContextParameter() {
        BaselineAssembler::LoadContext(masm, CallInterfaceDescriptor::ContextRegister());
    }
}

pub unsafe fn MoveArgumentsForBuiltin_615_Register_Tagged_Smi_i32(
    masm: *mut BaselineAssembler,
    args: Register,
    args_3: Tagged_Smi,
    args_4: i32,
) {
    CheckArgs_da0b(masm, args, args_3, args_4);
    ArgumentSettingHelper_1fe9::Set(masm, args, args_3, args_4);
    if StaticCallInterfaceDescriptor_a0fa::HasContextParameter() {
        BaselineAssembler::LoadContext(masm, CallInterfaceDescriptor::ContextRegister());
    }
}

pub unsafe fn MoveArgumentsForBuiltin_588_Register_Register_i32(
    masm: *mut BaselineAssembler,
    args: crate::src::interpreter::bytecode_register::Register,
    args_3: Register,
    args_4: i32,
) {
    CheckArgs_62bf(masm, args, args_3, args_4);
    ArgumentSettingHelper_8b12::Set(masm, args, args_3, args_4);
    if StaticCallInterfaceDescriptor_a0fa::HasContextParameter() {
        BaselineAssembler::LoadContext(masm, CallInterfaceDescriptor::ContextRegister());
    }
}

pub unsafe fn MoveArgumentsForBuiltin_589_Register_Tagged_Smi_i32(
    masm: *mut BaselineAssembler,
    args: Register,
    args_3: Tagged_Smi,
    args_4: i32,
) {
    CheckArgs_da0b(masm, args, args_3, args_4);
    ArgumentSettingHelper_1fe9::Set(masm, args, args_3, args_4);
    if StaticCallInterfaceDescriptor_a0fa::HasContextParameter() {
        BaselineAssembler::LoadContext(masm, CallInterfaceDescriptor::ContextRegister());
    }
}

pub unsafe fn MoveArgumentsForBuiltin_589_Register_Register_i32(
    masm: *mut BaselineAssembler,
    args: crate::src::interpreter::bytecode_register::Register,
    args_3: Register,
    args_4: i32,
) {
    CheckArgs_62bf(masm, args, args_3, args_4);
    ArgumentSettingHelper_8b12::Set(masm, args, args_3, args_4);
    if StaticCallInterfaceDescriptor_a0fa::HasContextParameter() {
        BaselineAssembler::LoadContext(masm, CallInterfaceDescriptor::ContextRegister());
    }
}

pub unsafe fn MoveArgumentsForBuiltin_590_Register_Tagged_Smi_i32(
    masm: *mut BaselineAssembler,
    args: Register,
    args_3: Tagged_Smi,
    args_4: i32,
) {
    CheckArgs_da0b(masm, args, args_3, args_4);
    ArgumentSettingHelper_1fe9::Set(masm, args, args_3, args_4);
    if StaticCallInterfaceDescriptor_a0fa::HasContextParameter() {
        BaselineAssembler::LoadContext(masm, CallInterfaceDescriptor::ContextRegister());
    }
}

pub unsafe fn MoveArgumentsForBuiltin_590_Register_Register_i32(
    masm: *mut BaselineAssembler,
    args: crate::src::interpreter::bytecode_register::Register,
    args_3: Register,
    args_4: i32,
) {
    CheckArgs_62bf(masm, args, args_3, args_4);
    ArgumentSettingHelper_8b12::Set(masm, args, args_3, args_4);
    if StaticCallInterfaceDescriptor_a0fa::HasContextParameter() {
        BaselineAssembler::LoadContext(masm, CallInterfaceDescriptor::ContextRegister());
    }
}

pub unsafe fn MoveArgumentsForBuiltin_616_Register_Tagged_Smi_i32(
    masm: *mut BaselineAssembler,
    args: Register,
    args_3: Tagged_Smi,
    args_4: i32,
) {
    CheckArgs_da0b(masm, args, args_3, args_4);
    ArgumentSettingHelper_1fe9::Set(masm, args, args_3, args_4);
    if StaticCallInterfaceDescriptor_a0fa::HasContextParameter() {
        BaselineAssembler::LoadContext(masm, CallInterfaceDescriptor::ContextRegister());
    }
}

pub unsafe fn MoveArgumentsForBuiltin_592_Register_Register_i32(
    masm: *mut BaselineAssembler,
    args: crate::src::interpreter::bytecode_register::Register,
    args_3: Register,
    args_4: i32,
) {
    CheckArgs_62bf(masm, args, args_3, args_4);
    ArgumentSettingHelper_8b12::Set(masm, args, args_3, args_4);
    if StaticCallInterfaceDescriptor_a0fa::HasContextParameter() {
        BaselineAssembler::LoadContext(masm, CallInterfaceDescriptor::ContextRegister());
    }
}

pub unsafe fn MoveArgumentsForBuiltin_593_Register_Tagged_Smi_i32(
    masm: *mut BaselineAssembler,
    args: Register,
    args_3: Tagged_Smi,
    args_4: i32,
) {
    CheckArgs_da0b(masm, args, args_3, args_4);
    ArgumentSettingHelper_1fe9::Set(masm, args, args_3, args_4);
    if StaticCallInterfaceDescriptor_a0fa::HasContextParameter() {
        BaselineAssembler::LoadContext(masm, CallInterfaceDescriptor::ContextRegister());
    }
}

pub unsafe fn MoveArgumentsForBuiltin_593_Register_Register_i32(
    masm: *mut BaselineAssembler,
    args: crate::src::interpreter::bytecode_register::Register,
    args_3: Register,
    args_4: i32,
) {
    CheckArgs_62bf(masm, args, args_3, args_4);
    ArgumentSettingHelper_8b12::Set(masm, args, args_3, args_4);
    if StaticCallInterfaceDescriptor_a0fa::HasContextParameter() {
        BaselineAssembler::LoadContext(masm, CallInterfaceDescriptor::ContextRegister());
    }
}

pub unsafe fn MoveArgumentsForBuiltin_594_Register_Tagged_Smi_i32(
    masm: *mut BaselineAssembler,
    args: Register,
    args_3: Tagged_Smi,
    args_4: i32,
) {
    CheckArgs_da0b(masm, args, args_3, args_4);
    ArgumentSettingHelper_1fe9::Set(masm, args, args_3, args_4);
    if StaticCallInterfaceDescriptor_a0fa::HasContextParameter() {
        BaselineAssembler::LoadContext(masm, CallInterfaceDescriptor::ContextRegister());
    }
}

pub unsafe fn MoveArgumentsForBuiltin_594_Register_Register_i32(
    masm: *mut BaselineAssembler,
    args: crate::src::interpreter::bytecode_register::Register,
    args_3: Register,
    args_4: i32,
) {
    CheckArgs_62bf(masm, args, args_3, args_4);
    ArgumentSettingHelper_8b12::Set(masm, args, args_3, args_4);
    if StaticCallInterfaceDescriptor_a0fa::HasContextParameter() {
        BaselineAssembler::LoadContext(masm, CallInterfaceDescriptor::ContextRegister());
    }
}

pub unsafe fn MoveArgumentsForBuiltin_35_Register_u32_b349(
    masm: *mut BaselineAssembler,
    args: crate::src::interpreter::bytecode_register::Register,
    args_3: u32,
    args_4: crate::src::interpreter::bytecode_register::Register,
    args_5: u32,
    args_6: RegisterList,
) {
    CheckArgs_7c47(masm, args, args_3, args_4, args_5, args_6);
    ArgumentSettingHelper_c252::Set(masm, args, args_3, args_4, args_5, args_6);
    if StaticCallInterfaceDescriptor_d1c3::HasContextParameter() {
        BaselineAssembler::LoadContext(masm, CallInterfaceDescriptor::ContextRegister());
    }
}

pub unsafe fn MoveArgumentsForBuiltin_28_Register_u32_u32_RegisterList(
    masm: *mut BaselineAssembler,
    args: crate::src::interpreter::bytecode_register::Register,
    args_3: u32,
    args_4: u32,
    args_5: RegisterList,
) {
    CheckArgs_b02e(masm, args, args_3, args_4, args_5);
    ArgumentSettingHelper_7b60::Set(masm, args, args_3, args_4, args_5);
    if StaticCallInterfaceDescriptor_1a87::HasContextParameter() {
        BaselineAssembler::LoadContext(masm, CallInterfaceDescriptor::ContextRegister());
    }
}

pub unsafe fn MoveArgumentsForBuiltin_27_Register_u32_RegisterList(
    masm: *mut BaselineAssembler,
    args: crate::src::interpreter::bytecode_register::Register,
    args_3: u32,
    args_4: RegisterList,
) {
    CheckArgs_d570(masm, args, args_3, args_4);
    ArgumentSettingHelper_5e31::Set(masm, args, args_3, args_4);
    if StaticCallInterfaceDescriptor_ab56::HasContextParameter() {
        BaselineAssembler::LoadContext(masm, CallInterfaceDescriptor::ContextRegister());
    }
}

pub unsafe fn MoveArgumentsForBuiltin_26_Register_u32_c331(
    masm: *mut BaselineAssembler,
    args: crate::src::interpreter::bytecode_register::Register,
    args_3: u32,
    args_4: u32,
    args_5: crate::src::interpreter::bytecode_register::Register,
    args_6: crate::src::interpreter::bytecode_register::Register,
    args_7: crate::src::interpreter::bytecode_register::Register,
) {
    CheckArgs_99b1(masm, args, args_3, args_4, args_5, args_6, args_7);
    ArgumentSettingHelper_9d0b::Set(masm, args, args_3, args_4, args_5, args_6, args_7);
    if StaticCallInterfaceDescriptor_1a87::HasContextParameter() {
        BaselineAssembler::LoadContext(masm, CallInterfaceDescriptor::ContextRegister());
    }
}

pub unsafe fn MoveArgumentsForBuiltin_26_Register_u32_c7a3(
    masm: *mut BaselineAssembler,
    args: crate::src::interpreter::bytecode_register::Register,
    args_3: u32,
    args_4: u32,
    args_5: crate::src::interpreter::bytecode_register::Register,
    args_6: crate::src::interpreter::bytecode_register::Register,
) {
    CheckArgs_63df(masm, args, args_3, args_4, args_5, args_6);
    ArgumentSettingHelper_2e92::Set(masm, args, args_3, args_4, args_5, args_6);
    if StaticCallInterfaceDescriptor_1a87::HasContextParameter() {
        BaselineAssembler::LoadContext(masm, CallInterfaceDescriptor::ContextRegister());
    }
}

pub unsafe fn MoveArgumentsForBuiltin_26_Register_u32_u32_Register(
    masm: *mut BaselineAssembler,
    args: crate::src::interpreter::bytecode_register::Register,
    args_3: u32,
    args_4: u32,
    args_5: crate::src::interpreter::bytecode_register::Register,
) {
    CheckArgs_ce82(masm, args, args_3, args_4, args_5);
    ArgumentSettingHelper_6716::Set(masm, args, args_3, args_4, args_5);
    if StaticCallInterfaceDescriptor_1a87::HasContextParameter() {
        BaselineAssembler::LoadContext(masm, CallInterfaceDescriptor::ContextRegister());
    }
}

pub unsafe fn MoveArgumentsForBuiltin_26_Register_u32_u32_RegisterList(
    masm: *mut BaselineAssembler,
    args: crate::src::interpreter::bytecode_register::Register,
    args_3: u32,
    args_4: u32,
    args_5: RegisterList,
) {
    CheckArgs_b02e(masm, args, args_3, args_4, args_5);
    ArgumentSettingHelper_7b60::Set(masm, args, args_3, args_4, args_5);
    if StaticCallInterfaceDescriptor_1a87::HasContextParameter() {
        BaselineAssembler::LoadContext(masm, CallInterfaceDescriptor::ContextRegister());
    }
}

pub unsafe fn MoveArgumentsForBuiltin_25_Register_u32_1cdd(
    masm: *mut BaselineAssembler,
    args: crate::src::interpreter::bytecode_register::Register,
    args_3: u32,
    args_4: crate::src::interpreter::bytecode_register::Register,
    args_5: crate::src::interpreter::bytecode_register::Register,
    args_6: crate::src::interpreter::bytecode_register::Register,
) {
    CheckArgs_02fe(masm, args, args_3, args_4, args_5, args_6);
    ArgumentSettingHelper_8e6b::Set(masm, args, args_3, args_4, args_5, args_6);
    if StaticCallInterfaceDescriptor_ab56::HasContextParameter() {
        BaselineAssembler::LoadContext(masm, CallInterfaceDescriptor::ContextRegister());
    }
}

pub unsafe fn MoveArgumentsForBuiltin_25_Register_u32_3c93(
    masm: *mut BaselineAssembler,
    args: crate::src::interpreter::bytecode_register::Register,
    args_3: u32,
    args_4: crate::src::interpreter::bytecode_register::Register,
    args_5: crate::src::interpreter::bytecode_register::Register,
) {
    CheckArgs_e59a(masm, args, args_3, args_4, args_5);
    ArgumentSettingHelper_db74::Set(masm, args, args_3, args_4, args_5);
    if StaticCallInterfaceDescriptor_ab56::HasContextParameter() {
        BaselineAssembler::LoadContext(masm, CallInterfaceDescriptor::ContextRegister());
    }
}

pub unsafe fn MoveArgumentsForBuiltin_25_Register_u32_Register(
    masm: *mut BaselineAssembler,
    args: crate::src::interpreter::bytecode_register::Register,
    args_3: u32,
    args_4: crate::src::interpreter::bytecode_register::Register,
) {
    CheckArgs_fab0(masm, args, args_3, args_4);
    ArgumentSettingHelper_bff7::Set(masm, args, args_3, args_4);
    if StaticCallInterfaceDescriptor_ab56::HasContextParameter() {
        BaselineAssembler::LoadContext(masm, CallInterfaceDescriptor::ContextRegister());
    }
}

pub unsafe fn MoveArgumentsForBuiltin_25_Register_u32_RegisterList(
    masm: *mut BaselineAssembler,
    args: crate::src::interpreter::bytecode_register::Register,
    args_3: u32,
    args_4: RegisterList,
) {
    CheckArgs_d570(masm, args, args_3, args_4);
    ArgumentSettingHelper_5e31::Set(masm, args, args_3, args_4);
    if StaticCallInterfaceDescriptor_ab56::HasContextParameter() {
        BaselineAssembler::LoadContext(masm, CallInterfaceDescriptor::ContextRegister());
    }
}

pub unsafe fn MoveArgumentsForBuiltin_20_Register_u32_4792(
    masm: *mut BaselineAssembler,
    args: Register,
    args_3: u32,
    args_4: RootIndex,
    args_5: RegisterList,
) {
    CheckArgs_88d5(masm, args, args_3, args_4, args_5);
    ArgumentSettingHelper_9ed3::Set(masm, args, args_3, args_4, args_5);
    if StaticCallInterfaceDescriptor_CallTrampolineDescriptor::HasContextParameter() {
        BaselineAssembler::LoadContext(masm, CallInterfaceDescriptor::ContextRegister());
    }
}

pub unsafe fn MoveArgumentsForBuiltin_24_Register_u32_4e62(
    masm: *mut BaselineAssembler,
    args: crate::src::interpreter::bytecode_register::Register,
    args_3: u32,
    args_4: u32,
    args_5: RootIndex,
    args_6: crate::src::interpreter::bytecode_register::Register,
    args_7: crate::src::interpreter::bytecode_register::Register,
) {
    CheckArgs_eb94(masm, args, args_3, args_4, args_5, args_6, args_7);
    ArgumentSettingHelper_9818::Set(masm, args, args_3, args_4, args_5, args_6, args_7);
    if StaticCallInterfaceDescriptor_1a87::HasContextParameter() {
        BaselineAssembler::LoadContext(masm, CallInterfaceDescriptor::ContextRegister());
    }
}

pub unsafe fn MoveArgumentsForBuiltin_24_Register_u32_092e(
    masm: *mut BaselineAssembler,
    args: crate::src::interpreter::bytecode_register::Register,
    args_3: u32,
    args_4: u32,
    args_5: RootIndex,
    args_6: crate::src::interpreter::bytecode_register::Register,
) {
    CheckArgs_6272(masm, args, args_3, args_4, args_5, args_6);
    ArgumentSettingHelper_dfdb::Set(masm, args, args_3, args_4, args_5, args_6);
    if StaticCallInterfaceDescriptor_1a87::HasContextParameter() {
        BaselineAssembler::LoadContext(masm, CallInterfaceDescriptor::ContextRegister());
    }
}

pub unsafe fn MoveArgumentsForBuiltin_24_Register_u32_4d2a(
    masm: *mut BaselineAssembler,
    args: crate::src::interpreter::bytecode_register::Register,
    args_3: u32,
    args_4: u32,
    args_5: RootIndex,
    args_6: RegisterList,
) {
    CheckArgs_55e3(masm, args, args_3, args_4, args_5, args_6);
    ArgumentSettingHelper_2471::Set(masm, args, args_3, args_4, args_5, args_6);
    if StaticCallInterfaceDescriptor_1a87::HasContextParameter() {
        BaselineAssembler::LoadContext(masm, CallInterfaceDescriptor::ContextRegister());
    }
}

pub unsafe fn MoveArgumentsForBuiltin_24_Register_u32_u32_RootIndex(
    masm: *mut BaselineAssembler,
    args: crate::src::interpreter::bytecode_register::Register,
    args_3: u32,
    args_4: u32,
    args_5: RootIndex,
) {
    CheckArgs_fc6e(masm, args, args_3, args_4, args_5);
    ArgumentSettingHelper_c6c5::Set(masm, args, args_3, args_4, args_5);
    if StaticCallInterfaceDescriptor_1a87::HasContextParameter() {
        BaselineAssembler::LoadContext(masm, CallInterfaceDescriptor::ContextRegister());
    }
}

pub unsafe fn MoveArgumentsForBuiltin_23_Register_u32_f096(
    masm: *mut BaselineAssembler,
    args: crate::src::interpreter::bytecode_register::Register,
    args_3: u32,
    args_4: RootIndex,
    args_5: crate::src::interpreter::bytecode_register::Register,
    args_6: crate::src::interpreter::bytecode_register::Register,
) {
    CheckArgs_7f2e(masm, args, args_3, args_4, args_5, args_6);
    ArgumentSettingHelper_e5ef::Set(masm, args, args_3, args_4, args_5, args_6);
    if StaticCallInterfaceDescriptor_ab56::HasContextParameter() {
        BaselineAssembler::LoadContext(masm, CallInterfaceDescriptor::ContextRegister());
    }
}

pub unsafe fn MoveArgumentsForBuiltin_23_Register_u32_3822(
    masm: *mut BaselineAssembler,
    args: crate::src::interpreter::bytecode_register::Register,
    args_3: u32,
    args_4: RootIndex,
    args_5: crate::src::interpreter::bytecode_register::Register,
) {
    CheckArgs_e5b9(masm, args, args_3, args_4, args_5);
    ArgumentSettingHelper_ae64::Set(masm, args, args_3, args_4, args_5);
    if StaticCallInterfaceDescriptor_ab56::HasContextParameter() {
        BaselineAssembler::LoadContext(masm, CallInterfaceDescriptor::ContextRegister());
    }
}

pub unsafe fn MoveArgumentsForBuiltin_23_Register_u32_f31e(
    masm: *mut BaselineAssembler,
    args: crate::src::interpreter::bytecode_register::Register,
    args_3: u32,
    args_4: RootIndex,
    args_5: RegisterList,
) {
    CheckArgs_dcf4(masm, args, args_3, args_4, args_5);
    ArgumentSettingHelper_009d::Set(masm, args, args_3, args_4, args_5);
    if StaticCallInterfaceDescriptor_ab56::HasContextParameter() {
        BaselineAssembler::LoadContext(masm, CallInterfaceDescriptor::ContextRegister());
    }
}

pub unsafe fn MoveArgumentsForBuiltin_23_Register_u32_RootIndex(
    masm: *mut BaselineAssembler,
    args: crate::src::interpreter::bytecode_register::Register,
    args_3: u32,
    args_4: RootIndex,
) {
    CheckArgs_71dd(masm, args, args_3, args_4);
    ArgumentSettingHelper_5493::Set(masm, args, args_3, args_4);
    if StaticCallInterfaceDescriptor_ab56::HasContextParameter() {
        BaselineAssembler::LoadContext(masm, CallInterfaceDescriptor::ContextRegister());
    }
}

pub unsafe fn MoveArgumentsForBuiltin_514_Register_a5e4(
    masm: *mut BaselineAssembler,
    args: crate::src::interpreter::bytecode_register::Register,
    args_3: Tagged_Smi,
    args_4: Tagged_TaggedIndex,
) {
    CheckArgs_365b(masm, args, args_3, args_4);
    ArgumentSettingHelper_9699::Set(masm, args, args_3, args_4);
    if StaticCallInterfaceDescriptor_CloneObjectBaselineDescriptor::HasContextParameter() {
        BaselineAssembler::LoadContext(masm, CallInterfaceDescriptor::ContextRegister());
    }
}

pub unsafe fn MoveArgumentsForBuiltin_56_Register_25e2(
    masm: *mut BaselineAssembler,
    args: crate::src::interpreter::bytecode_register::Register,
    args_3: Register,
    args_4: Tagged_TaggedIndex,
) {
    CheckArgs_c5ea(masm, args, args_3, args_4);
    ArgumentSettingHelper_931c::Set(masm, args, args_3, args_4);
    if StaticCallInterfaceDescriptor_df21::HasContextParameter() {
        BaselineAssembler::LoadContext(masm, CallInterfaceDescriptor::ContextRegister());
    }
}

pub unsafe fn MoveArgumentsForBuiltin_51_Register_1da7(
    masm: *mut BaselineAssembler,
    args: crate::src::interpreter::bytecode_register::Register,
    args_3: Register,
    args_4: u32,
    args_5: crate::src::interpreter::bytecode_register::Register,
    args_6: Tagged_TaggedIndex,
    args_7: RootIndex,
    args_8: RegisterList,
) {
    CheckArgs_fea1(masm, args, args_3, args_4, args_5, args_6, args_7, args_8);
    ArgumentSettingHelper_79fc::Set(masm, args, args_3, args_4, args_5, args_6, args_7, args_8);
    if StaticCallInterfaceDescriptor_d798::HasContextParameter() {
        BaselineAssembler::LoadContext(masm, CallInterfaceDescriptor::ContextRegister());
    }
}

pub unsafe fn MoveArgumentsForBuiltin_59_Register_d058(
    masm: *mut BaselineAssembler,
    args: crate::src::interpreter::bytecode_register::Register,
    args_3: Register,
    args_4: u32,
    args_5: u32,
    args_6: RootIndex,
    args_7: RegisterList,
) {
    CheckArgs_4e16(masm, args, args_3, args_4, args_5, args_6, args_7);
    ArgumentSettingHelper_3511::Set(masm, args, args_3, args_4, args_5, args_6, args_7);
    if StaticCallInterfaceDescriptor_Construct_BaselineDescriptor::HasContextParameter() {
        BaselineAssembler::LoadContext(masm, CallInterfaceDescriptor::ContextRegister());
    }
}

pub unsafe fn MoveArgumentsForBuiltin_192_RegisterList(masm: *mut BaselineAssembler, args: RegisterList) {
    CheckArgs_74c1(masm, args);
    ArgumentSettingHelper_1fb4::Set(masm, args);
    if StaticCallInterfaceDescriptor_CopyDataPropertiesDescriptor::HasContextParameter() {
        BaselineAssembler::LoadContext(masm, CallInterfaceDescriptor::ContextRegister());
    }
}

pub unsafe fn MoveArgumentsForBuiltin_197_Register_i32_Register(
    masm: *mut BaselineAssembler,
    args: crate::src::interpreter::bytecode_register::Register,
    args_3: i32,
    args_4: Register,
) {
    CheckArgs_7ea6(masm, args, args_3, args_4);
    ArgumentSettingHelper_3ab3::Set(masm, args, args_3, args_4);
    if StaticCallInterfaceDescriptor_0cc7::HasContextParameter() {
        BaselineAssembler::LoadContext(masm, CallInterfaceDescriptor::ContextRegister());
    }
}

pub unsafe fn MoveArgumentsForBuiltin_255_Operand_fd19(
    masm: *mut BaselineAssembler,
    args: Operand,
    args_3: Tagged_TaggedIndex,
    args_4: Handle_HeapObject,
    args_5: Tagged_Smi,
) {
    CheckArgs_c81a(masm, args, args_3, args_4, args_5);
    ArgumentSettingHelper_8895::Set(masm, args, args_3, args_4, args_5);
    if StaticCallInterfaceDescriptor_e559::HasContextParameter() {
        BaselineAssembler::LoadContext(masm, CallInterfaceDescriptor::ContextRegister());
    }
}

pub unsafe fn MoveArgumentsForBuiltin_1133_Register(
    masm: *mut BaselineAssembler,
    args: crate::src::interpreter::bytecode_register::Register,
) {
    CheckArgs_b2a0(masm, args);
    ArgumentSettingHelper_74bc::Set(masm, args);
    if StaticCallInterfaceDescriptor_fcdb::HasContextParameter() {
        BaselineAssembler::LoadContext(masm, CallInterfaceDescriptor::ContextRegister());
    }
}

pub unsafe fn MoveArgumentsForBuiltin_1071_Operand_Tagged_TaggedIndex(
    masm: *mut BaselineAssembler,
    args: Operand,
    args_3: Tagged_TaggedIndex,
) {
    CheckArgs_8eb1(masm, args, args_3);
    ArgumentSettingHelper_b379::Set(masm, args, args_3);
    if StaticCallInterfaceDescriptor_0e4a::HasContextParameter() {
        BaselineAssembler::LoadContext(masm, CallInterfaceDescriptor::ContextRegister());
    }
}

pub unsafe fn MoveArgumentsForBuiltin_1074(masm: *mut BaselineAssembler) {
    CheckArgs_b67a(masm);
    if StaticCallInterfaceDescriptor_c4c6::HasContextParameter() {
        BaselineAssembler::LoadContext(masm, CallInterfaceDescriptor::ContextRegister());
    }
}

pub unsafe fn MoveArgumentsForBuiltin_410_RegisterList(masm: *mut BaselineAssembler, args: RegisterList) {
    CheckArgs_bef4(masm, args);
    ArgumentSettingHelper_4f06::Set(masm, args);
    if StaticCallInterfaceDescriptor_CreateGeneratorObjectDescriptor::HasContextParameter() {
        BaselineAssembler::LoadContext(masm, CallInterfaceDescriptor::ContextRegister());
    }
}

pub unsafe fn MoveArgumentsForBuiltin_409_Register_RootIndex(
    masm: *mut BaselineAssembler,
    args: crate::src::interpreter::bytecode_register::Register,
    args_3: RootIndex,
) {
    CheckArgs_e81f(masm, args, args_3);
    ArgumentSettingHelper_bbb7::Set(masm, args, args_3);
    if StaticCallInterfaceDescriptor_CreateIterResultObjectDescriptor::HasContextParameter() {
        BaselineAssembler::LoadContext(masm, CallInterfaceDescriptor::ContextRegister());
    }
}

pub unsafe fn MoveArgumentsForBuiltin_409_RegisterList(masm: *mut BaselineAssembler, args: RegisterList) {
    CheckArgs_f565(masm, args);
    ArgumentSettingHelper_d078::Set(masm, args);
    if StaticCallInterfaceDescriptor_CreateIterResultObjectDescriptor::HasContextParameter() {
        BaselineAssembler::LoadContext(masm, CallInterfaceDescriptor::ContextRegister());
    }
}

pub unsafe fn MoveArgumentsForBuiltin_256_Operand_3d0d(
    masm: *mut BaselineAssembler,
    args: Operand,
    args_3: Tagged_TaggedIndex,
    args_4: Handle_ObjectBoilerplateDescription,
    args_5: Tagged_Smi,
) {
    CheckArgs_7fee(masm, args, args_3, args_4, args_5);
    ArgumentSettingHelper_5d1b::Set(masm, args, args_3, args_4, args_5);
    if StaticCallInterfaceDescriptor_ffb2::HasContextParameter() {
        BaselineAssembler::LoadContext(masm, CallInterfaceDescriptor::ContextRegister());
    }
}

pub unsafe fn MoveArgumentsForBuiltin_1069_Operand_2446(
    masm: *mut BaselineAssembler,
    args: Operand,
    args_3: Tagged_TaggedIndex,
    args_4: Handle_HeapObject,
    args_5: Tagged_Smi,
) {
    CheckArgs_0d78(masm, args, args_3, args_4, args_5);
    ArgumentSettingHelper_3b73::Set(masm, args, args_3, args_4, args_5);
    if StaticCallInterfaceDescriptor_CreateRegExpLiteralDescriptor::HasContextParameter() {
        BaselineAssembler::LoadContext(masm, CallInterfaceDescriptor::ContextRegister());
    }
}

pub unsafe fn MoveArgumentsForBuiltin_1070_Operand_3c98(
    masm: *mut BaselineAssembler,
    args: Operand,
    args_3: Tagged_TaggedIndex,
    args_4: Handle_HeapObject,
    args_5: Tagged_Smi,
) {
    CheckArgs_69e7(masm, args, args_3, args_4, args_5);
    ArgumentSettingHelper_dac8::Set(masm, args, args_3, args_4, args_5);
    if StaticCallInterfaceDescriptor_796c::HasContextParameter() {
        BaselineAssembler::LoadContext(masm, CallInterfaceDescriptor::ContextRegister());
    }
}

pub unsafe fn MoveArgumentsForBuiltin_1072_Operand_eb04(
    masm: *mut BaselineAssembler,
    args: Operand,
    args_3: Tagged_TaggedIndex,
    args_4: Handle_ObjectBoilerplateDescription,
    args_5: Tagged_Smi,
) {
    CheckArgs_866a(masm, args, args_3, args_4, args_5);
    ArgumentSettingHelper_3b78::Set(masm, args, args_3, args_4, args_5);
    if StaticCallInterfaceDescriptor_3c23::HasContextParameter() {
        BaselineAssembler::LoadContext(masm, CallInterfaceDescriptor::ContextRegister());
    }
}

pub unsafe fn MoveArgumentsForBuiltin_685_Register_i32(masm: *mut BaselineAssembler, args: Register, args_3: i32) {
    CheckArgs_cc63(masm, args, args_3);
    ArgumentSettingHelper_8ec1::Set(masm, args, args_3);
    if StaticCallInterfaceDescriptor_131b::HasContextParameter() {
        BaselineAssembler::LoadContext(masm, CallInterfaceDescriptor::ContextRegister());
    }
}

pub unsafe fn MoveArgumentsForBuiltin_686_Register_i32(masm: *mut BaselineAssembler, args: Register, args_3: i32) {
    CheckArgs_cc63(masm, args, args_3);
    ArgumentSettingHelper_8ec1::Set(masm, args, args_3);
    if StaticCallInterfaceDescriptor_131b::HasContextParameter() {
        BaselineAssembler::LoadContext(masm, CallInterfaceDescriptor::ContextRegister());
    }
}

pub unsafe fn MoveArgumentsForBuiltin_687_Register_i32(masm: *mut BaselineAssembler, args: Register, args_3: i32) {
    CheckArgs_cc63(masm, args, args_3);
    ArgumentSettingHelper_8ec1::Set(masm, args, args_3);
    if StaticCallInterfaceDescriptor_131b::HasContextParameter() {
        BaselineAssembler::LoadContext(masm, CallInterfaceDescriptor::ContextRegister());
    }
}

pub unsafe fn MoveArgumentsForBuiltin_490_Register_a312(
    masm: *mut BaselineAssembler,
    args: crate::src::interpreter::bytecode_register::Register,
    args_3: crate::src::interpreter::bytecode_register::Register,
    args_4: Register,
    args_5: Tagged_Smi,
    args_6: Tagged_TaggedIndex,
) {
    CheckArgs_fecf(masm, args, args_3, args_4, args_5, args_6);
    ArgumentSettingHelper_68ea::Set(masm, args, args_3, args_4, args_5, args_6);
    if StaticCallInterfaceDescriptor_DefineKeyedOwnBaselineDescriptor::HasContextParameter() {
        BaselineAssembler::LoadContext(masm, CallInterfaceDescriptor::ContextRegister());
    }
}

pub unsafe fn MoveArgumentsForBuiltin_480_Register_5015(
    masm: *mut BaselineAssembler,
    args: crate::src::interpreter::bytecode_register::Register,
    args_3: Handle_Name,
    args_4: Register,
    args_5: Tagged_TaggedIndex,
) {
    CheckArgs_ba21(masm, args, args_3, args_4, args_5);
    ArgumentSettingHelper_5cc3::Set(masm, args, args_3, args_4, args_5);
    if StaticCallInterfaceDescriptor_StoreBaselineDescriptor::HasContextParameter() {
        BaselineAssembler::LoadContext(masm, CallInterfaceDescriptor::ContextRegister());
    }
}

pub unsafe fn MoveArgumentsForBuiltin_483_Register_de2d(
    masm: *mut BaselineAssembler,
    args: crate::src::interpreter::bytecode_register::Register,
    args_3: Handle_Name,
    args_4: Register,
    args_5: Tagged_TaggedIndex,
) {
    CheckArgs_ba21(masm, args, args_3, args_4, args_5);
    ArgumentSettingHelper_5cc3::Set(masm, args, args_3, args_4, args_5);
    if StaticCallInterfaceDescriptor_StoreBaselineDescriptor::HasContextParameter() {
        BaselineAssembler::LoadContext(masm, CallInterfaceDescriptor::ContextRegister());
    }
}

pub unsafe fn MoveArgumentsForBuiltin_191_Register_Register_Tagged_Smi(
    masm: *mut BaselineAssembler,
    args: crate::src::interpreter::bytecode_register::Register,
    args_3: Register,
    args_4: Tagged_Smi,
) {
    CheckArgs_6796(masm, args, args_3, args_4);
    ArgumentSettingHelper_8668::Set(masm, args, args_3, args_4);
    if StaticCallInterfaceDescriptor_DeletePropertyDescriptor::HasContextParameter() {
        BaselineAssembler::LoadContext(masm, CallInterfaceDescriptor::ContextRegister());
    }
}

pub unsafe fn MoveArgumentsForBuiltin_611_Register_Tagged_Smi_i32(
    masm: *mut BaselineAssembler,
    args: Register,
    args_3: Tagged_Smi,
    args_4: i32,
) {
    CheckArgs_da0b(masm, args, args_3, args_4);
    ArgumentSettingHelper_1fe9::Set(masm, args, args_3, args_4);
    if StaticCallInterfaceDescriptor_a0fa::HasContextParameter() {
        BaselineAssembler::LoadContext(masm, CallInterfaceDescriptor::ContextRegister());
    }
}

pub unsafe fn MoveArgumentsForBuiltin_570_Register_Register_i32(
    masm: *mut BaselineAssembler,
    args: crate::src::interpreter::bytecode_register::Register,
    args_3: Register,
    args_4: i32,
) {
    CheckArgs_62bf(masm, args, args_3, args_4);
    ArgumentSettingHelper_8b12::Set(masm, args, args_3, args_4);
    if StaticCallInterfaceDescriptor_a0fa::HasContextParameter() {
        BaselineAssembler::LoadContext(masm, CallInterfaceDescriptor::ContextRegister());
    }
}

pub unsafe fn MoveArgumentsForBuiltin_571_Register_Tagged_Smi_i32(
    masm: *mut BaselineAssembler,
    args: Register,
    args_3: Tagged_Smi,
    args_4: i32,
) {
    CheckArgs_da0b(masm, args, args_3, args_4);
    ArgumentSettingHelper_1fe9::Set(masm, args, args_3, args_4);
    if StaticCallInterfaceDescriptor_a0fa::HasContextParameter() {
        BaselineAssembler::LoadContext(masm, CallInterfaceDescriptor::ContextRegister());
    }
}

pub unsafe fn MoveArgumentsForBuiltin_571_Register_Register_i32(
    masm: *mut BaselineAssembler,
    args: crate::src::interpreter::bytecode_register::Register,
    args_3: Register,
    args_4: i32,
) {
    CheckArgs_62bf(masm, args, args_3, args_4);
    ArgumentSettingHelper_8b12::Set(masm, args, args_3, args_4);
    if StaticCallInterfaceDescriptor_a0fa::HasContextParameter() {
        BaselineAssembler::LoadContext(masm, CallInterfaceDescriptor::ContextRegister());
    }
}

pub unsafe fn MoveArgumentsForBuiltin_573_Register_Tagged_Smi_i32(
    masm: *mut BaselineAssembler,
    args: Register,
    args_3: Tagged_Smi,
    args_4: i32,
) {
    CheckArgs_da0b(masm, args, args_3, args_4);
    ArgumentSettingHelper_1fe9::Set(masm, args, args_3, args_4);
    if StaticCallInterfaceDescriptor_a0fa::HasContextParameter() {
        BaselineAssembler::LoadContext(masm, CallInterfaceDescriptor::ContextRegister());
    }
}

pub unsafe fn MoveArgumentsForBuiltin_573_Register_Register_i32(
    masm: *mut BaselineAssembler,
    args: crate::src::interpreter::bytecode_register::Register,
    args_3: Register,
    args_4: i32,
) {
    CheckArgs_62bf(masm, args, args_3, args_4);
    ArgumentSettingHelper_8b12::Set(masm, args, args_3, args_4);
    if StaticCallInterfaceDescriptor_a0fa::HasContextParameter() {
        BaselineAssembler::LoadContext(masm, CallInterfaceDescriptor::ContextRegister());
    }
}

pub unsafe fn MoveArgumentsForBuiltin_572_Register_Tagged_Smi_i32(
    masm: *mut BaselineAssembler,
    args: Register,
    args_3: Tagged_Smi,
    args_4: i32,
) {
    CheckArgs_da0b(masm, args, args_3, args_4);
    ArgumentSettingHelper_1fe9::Set(masm, args, args_3, args_4);
    if StaticCallInterfaceDescriptor_a0fa::HasContextParameter() {
        BaselineAssembler::LoadContext(masm, CallInterfaceDescriptor::ContextRegister());
    }
}

pub unsafe fn MoveArgumentsForBuiltin_572_Register_Register_i32(
    masm: *mut BaselineAssembler,
    args: crate::src::interpreter::bytecode_register::Register,
    args_3: Register,
    args_4: i32,
) {
    CheckArgs_62bf(masm, args, args_3, args_4);
    ArgumentSettingHelper_8b12::Set(masm, args, args_3, args_4);
    if StaticCallInterfaceDescriptor_a0fa::HasContextParameter() {
        BaselineAssembler::LoadContext(masm, CallInterfaceDescriptor::ContextRegister());
    }
}

pub unsafe fn MoveArgumentsForBuiltin_468_Register_93bd(
    masm: *mut BaselineAssembler,
    args: crate::src::interpreter::bytecode_register::Register,
    args_3: Register,
    args_4: crate::src::interpreter::bytecode_register::Register,
    args_5: crate::src::interpreter::bytecode_register::Register,
    args_6: Tagged_TaggedIndex,
) {
    CheckArgs_02f0(masm, args, args_3, args_4, args_5, args_6);
    ArgumentSettingHelper_82f4::Set(masm, args, args_3, args_4, args_5, args_6);
    if StaticCallInterfaceDescriptor_b773::HasContextParameter() {
        BaselineAssembler::LoadContext(masm, CallInterfaceDescriptor::ContextRegister());
    }
}

pub unsafe fn MoveArgumentsForBuiltin_637_Register_Register_i32(
    masm: *mut BaselineAssembler,
    args: crate::src::interpreter::bytecode_register::Register,
    args_3: Register,
    args_4: i32,
) {
    CheckArgs_4b68(masm, args, args_3, args_4);
    ArgumentSettingHelper_9af4::Set(masm, args, args_3, args_4);
    if StaticCallInterfaceDescriptor_dcd0::HasContextParameter() {
        BaselineAssembler::LoadContext(masm, CallInterfaceDescriptor::ContextRegister());
    }
}

pub unsafe fn MoveArgumentsForBuiltin_636_Register_Register_i32(
    masm: *mut BaselineAssembler,
    args: crate::src::interpreter::bytecode_register::Register,
    args_3: Register,
    args_4: i32,
) {
    CheckArgs_4b68(masm, args, args_3, args_4);
    ArgumentSettingHelper_9af4::Set(masm, args, args_3, args_4);
    if StaticCallInterfaceDescriptor_dcd0::HasContextParameter() {
        BaselineAssembler::LoadContext(masm, CallInterfaceDescriptor::ContextRegister());
    }
}

pub unsafe fn MoveArgumentsForBuiltin_640_Register_Register_i32(
    masm: *mut BaselineAssembler,
    args: crate::src::interpreter::bytecode_register::Register,
    args_3: Register,
    args_4: i32,
) {
    CheckArgs_4b68(masm, args, args_3, args_4);
    ArgumentSettingHelper_9af4::Set(masm, args, args_3, args_4);
    if StaticCallInterfaceDescriptor_dcd0::HasContextParameter() {
        BaselineAssembler::LoadContext(masm, CallInterfaceDescriptor::ContextRegister());
    }
}

pub unsafe fn MoveArgumentsForBuiltin_643_Register_Register_i32(
    masm: *mut BaselineAssembler,
    args: crate::src::interpreter::bytecode_register::Register,
    args_3: Register,
    args_4: i32,
) {
    CheckArgs_4b68(masm, args, args_3, args_4);
    ArgumentSettingHelper_9af4::Set(masm, args, args_3, args_4);
    if StaticCallInterfaceDescriptor_dcd0::HasContextParameter() {
        BaselineAssembler::LoadContext(masm, CallInterfaceDescriptor::ContextRegister());
    }
}

pub unsafe fn MoveArgumentsForBuiltin_638_Register_Register_i32(
    masm: *mut BaselineAssembler,
    args: crate::src::interpreter::bytecode_register::Register,
    args_3: Register,
    args_4: i32,
) {
    CheckArgs_4b68(masm, args, args_3, args_4);
    ArgumentSettingHelper_9af4::Set(masm, args, args_3, args_4);
    if StaticCallInterfaceDescriptor_dcd0::HasContextParameter() {
        BaselineAssembler::LoadContext(masm, CallInterfaceDescriptor::ContextRegister());
    }
}

pub unsafe fn MoveArgumentsForBuiltin_641_Register_Register_i32(
    masm: *mut BaselineAssembler,
    args: crate::src::interpreter::bytecode_register::Register,
    args_3: Register,
    args_4: i32,
) {
    CheckArgs_4b68(masm, args, args_3, args_4);
    ArgumentSettingHelper_9af4::Set(masm, args, args_3, args_4);
    if StaticCallInterfaceDescriptor_dcd0::HasContextParameter() {
        BaselineAssembler::LoadContext(masm, CallInterfaceDescriptor::ContextRegister());
    }
}

pub unsafe fn MoveArgumentsForBuiltin_642_Register_Register_i32(
    masm: *mut BaselineAssembler,
    args: crate::src::interpreter::bytecode_register::Register,
    args_3: Register,
    args_4: i32,
) {
    CheckArgs_4b68(masm, args, args_3, args_4);
    ArgumentSettingHelper_9af4::Set(masm, args, args_3, args_4);
    if StaticCallInterfaceDescriptor_dcd0::HasContextParameter() {
        BaselineAssembler::LoadContext(masm, CallInterfaceDescriptor::ContextRegister());
    }
}

pub unsafe fn MoveArgumentsForBuiltin_639_Register_Register_i32(
    masm: *mut BaselineAssembler,
    args: crate::src::interpreter::bytecode_register::Register,
    args_3: Register,
    args_4: i32,
) {
    CheckArgs_4b68(masm, args, args_3, args_4);
    ArgumentSettingHelper_9af4::Set(masm, args, args_3, args_4);
    if StaticCallInterfaceDescriptor_dcd0::HasContextParameter() {
        BaselineAssembler::LoadContext(masm, CallInterfaceDescriptor::ContextRegister());
    }
}

pub unsafe fn MoveArgumentsForBuiltin_613_Register_Tagged_Smi_i32(
    masm: *mut BaselineAssembler,
    args: Register,
    args_3: Tagged_Smi,
    args_4: i32,
) {
    CheckArgs_da0b(masm, args, args_3, args_4);
    ArgumentSettingHelper_1fe9::Set(masm, args, args_3, args_4);
    if StaticCallInterfaceDescriptor_a0fa::HasContextParameter() {
        BaselineAssembler::LoadContext(masm, CallInterfaceDescriptor::ContextRegister());
    }
}

pub unsafe fn MoveArgumentsForBuiltin_580_Register_Register_i32(
    masm: *mut BaselineAssembler,
    args: crate::src::interpreter::bytecode_register::Register,
    args_3: Register,
    args_4: i32,
) {
    CheckArgs_62bf(masm, args, args_3, args_4);
    ArgumentSettingHelper_8b12::Set(masm, args, args_3, args_4);
    if StaticCallInterfaceDescriptor_a0fa::HasContextParameter() {
        BaselineAssembler::LoadContext(masm, CallInterfaceDescriptor::ContextRegister());
    }
}

pub unsafe fn MoveArgumentsForBuiltin_581_Register_Tagged_Smi_i32(
    masm: *mut BaselineAssembler,
    args: Register,
    args_3: Tagged_Smi,
    args_4: i32,
) {
    CheckArgs_da0b(masm, args, args_3, args_4);
    ArgumentSettingHelper_1fe9::Set(masm, args, args_3, args_4);
    if StaticCallInterfaceDescriptor_a0fa::HasContextParameter() {
        BaselineAssembler::LoadContext(masm, CallInterfaceDescriptor::ContextRegister());
    }
}

pub unsafe fn MoveArgumentsForBuiltin_581_Register_Register_i32(
    masm: *mut BaselineAssembler,
    args: crate::src::interpreter::bytecode_register::Register,
    args_3: Register,
    args_4: i32,
) {
    CheckArgs_62bf(masm, args, args_3, args_4);
    ArgumentSettingHelper_8b12::Set(masm, args, args_3, args_4);
    if StaticCallInterfaceDescriptor_a0fa::HasContextParameter() {
        BaselineAssembler::LoadContext(masm, CallInterfaceDescriptor::ContextRegister());
    }
}

pub unsafe fn MoveArgumentsForBuiltin_582_Register_Tagged_Smi_i32(
    masm: *mut BaselineAssembler,
    args: Register,
    args_3: Tagged_Smi,
    args_4: i32,
) {
    CheckArgs_da0b(masm, args, args_3, args_4);
    ArgumentSettingHelper_1fe9::Set(masm, args, args_3, args_4);
    if StaticCallInterfaceDescriptor_a0fa::HasContextParameter() {
        BaselineAssembler::LoadContext(masm, CallInterfaceDescriptor::ContextRegister());
    }
}

pub unsafe fn MoveArgumentsForBuiltin_582_Register_Register_i32(
    masm: *mut BaselineAssembler,
    args: crate::src::interpreter::bytecode_register::Register,
    args_3: Register,
    args_4: i32,
) {
    CheckArgs_62bf(masm, args, args_3, args_4);
    ArgumentSettingHelper_8b12::Set(masm, args, args_3, args_4);
    if StaticCallInterfaceDescriptor_a0fa::HasContextParameter() {
        BaselineAssembler::LoadContext(masm, CallInterfaceDescriptor::ContextRegister());
    }
}

pub unsafe fn MoveArgumentsForBuiltin_1065_1dd3(
    masm: *mut BaselineAssembler,
    args: Handle_SharedFunctionInfo,
    args_3: Register,
) {
    CheckArgs_1053(masm, args, args_3);
    ArgumentSettingHelper_fe85::Set(masm, args, args_3);
    if StaticCallInterfaceDescriptor_FastNewClosureBaselineDescriptor::HasContextParameter() {
        BaselineAssembler::LoadContext(masm, CallInterfaceDescriptor::ContextRegister());
    }
}

pub unsafe fn MoveArgumentsForBuiltin_1066_Handle_ScopeInfo_u32(
    masm: *mut BaselineAssembler,
    args: Handle_ScopeInfo,
    args_3: u32,
) {
    CheckArgs_ab74(masm, args, args_3);
    ArgumentSettingHelper_819b::Set(masm, args, args_3);
    if StaticCallInterfaceDescriptor_d8d1::HasContextParameter() {
        BaselineAssembler::LoadContext(masm, CallInterfaceDescriptor::ContextRegister());
    }
}

pub unsafe fn MoveArgumentsForBuiltin_1067_Handle_ScopeInfo_u32(
    masm: *mut BaselineAssembler,
    args: Handle_ScopeInfo,
    args_3: u32,
) {
    CheckArgs_704d(masm, args, args_3);
    ArgumentSettingHelper_7950::Set(masm, args, args_3);
    if StaticCallInterfaceDescriptor_2533::HasContextParameter() {
        BaselineAssembler::LoadContext(masm, CallInterfaceDescriptor::ContextRegister());
    }
}

pub unsafe fn MoveArgumentsForBuiltin_1068_Handle_ScopeInfo_u32(
    masm: *mut BaselineAssembler,
    args: Handle_ScopeInfo,
    args_3: u32,
) {
    CheckArgs_7468(masm, args, args_3);
    ArgumentSettingHelper_c9bc::Set(masm, args, args_3);
    if StaticCallInterfaceDescriptor_9ea0::HasContextParameter() {
        BaselineAssembler::LoadContext(masm, CallInterfaceDescriptor::ContextRegister());
    }
}

pub unsafe fn MoveArgumentsForBuiltin_1417_Operand(masm: *mut BaselineAssembler, args: Operand) {
    CheckArgs_bc2d(masm, args);
    ArgumentSettingHelper_fa64::Set(masm, args);
    if StaticCallInterfaceDescriptor_FastNewRestArgumentsDescriptor::HasContextParameter() {
        BaselineAssembler::LoadContext(masm, CallInterfaceDescriptor::ContextRegister());
    }
}

pub unsafe fn MoveArgumentsForBuiltin_1415_Operand(masm: *mut BaselineAssembler, args: Operand) {
    CheckArgs_cd30(masm, args);
    ArgumentSettingHelper_a0f4::Set(masm, args);
    if StaticCallInterfaceDescriptor_FastNewSloppyArgumentsDescriptor::HasContextParameter() {
        BaselineAssembler::LoadContext(masm, CallInterfaceDescriptor::ContextRegister());
    }
}

pub unsafe fn MoveArgumentsForBuiltin_1416_Operand(masm: *mut BaselineAssembler, args: Operand) {
    CheckArgs_990d(masm, args);
    ArgumentSettingHelper_d54f::Set(masm, args);
    if StaticCallInterfaceDescriptor_FastNewStrictArgumentsDescriptor::HasContextParameter() {
        BaselineAssembler::LoadContext(masm, CallInterfaceDescriptor::ContextRegister());
    }
}

pub unsafe fn MoveArgumentsForBuiltin_915_Register_Register(
    masm: *mut BaselineAssembler,
    args: crate::src::interpreter::bytecode_register::Register,
    args_3: crate::src::interpreter::bytecode_register::Register,
) {
    CheckArgs_cab1(masm, args, args_3);
    ArgumentSettingHelper_562d::Set(masm, args, args_3);
    if StaticCallInterfaceDescriptor_a9ec::HasContextParameter() {
        BaselineAssembler::LoadContext(masm, CallInterfaceDescriptor::ContextRegister());
    }
}

pub unsafe fn MoveArgumentsForBuiltin_733_Register(
    masm: *mut BaselineAssembler,
    args: crate::src::interpreter::bytecode_register::Register,
) {
    CheckArgs_855d(masm, args);
    ArgumentSettingHelper_c1df::Set(masm, args);
    if StaticCallInterfaceDescriptor_ForInEnumerateDescriptor::HasContextParameter() {
        BaselineAssembler::LoadContext(masm, CallInterfaceDescriptor::ContextRegister());
    }
}

pub unsafe fn MoveArgumentsForBuiltin_1129_u32_2d46(
    masm: *mut BaselineAssembler,
    args: u32,
    args_3: crate::src::interpreter::bytecode_register::Register,
    args_4: crate::src::interpreter::bytecode_register::Register,
    args_5: crate::src::interpreter::bytecode_register::Register,
    args_6: crate::src::interpreter::bytecode_register::Register,
    args_7: Operand,
) {
    CheckArgs_d95f(masm, args, args_3, args_4, args_5, args_6, args_7);
    ArgumentSettingHelper_9661::Set(masm, args, args_3, args_4, args_5, args_6, args_7);
    if StaticCallInterfaceDescriptor_ForInNextDescriptor::HasContextParameter() {
        BaselineAssembler::LoadContext(masm, CallInterfaceDescriptor::ContextRegister());
    }
}

pub unsafe fn MoveArgumentsForBuiltin_734_Register_f62a(
    masm: *mut BaselineAssembler,
    args: Register,
    args_3: Tagged_TaggedIndex,
    args_4: Operand,
) {
    CheckArgs_12c6(masm, args, args_3, args_4);
    ArgumentSettingHelper_4265::Set(masm, args, args_3, args_4);
    if StaticCallInterfaceDescriptor_ForInPrepareDescriptor::HasContextParameter() {
        BaselineAssembler::LoadContext(masm, CallInterfaceDescriptor::ContextRegister());
    }
}

pub unsafe fn MoveArgumentsForBuiltin_1135_Register_1d48(
    masm: *mut BaselineAssembler,
    args: Register,
    args_3: Register,
    args_4: Tagged_Smi,
) {
    CheckArgs_bfa1(masm, args, args_3, args_4);
    ArgumentSettingHelper_ba38::Set(masm, args, args_3, args_4);
    if StaticCallInterfaceDescriptor_ForOfNextBaselineDescriptor::HasContextParameter() {
        BaselineAssembler::LoadContext(masm, CallInterfaceDescriptor::ContextRegister());
    }
}

pub unsafe fn MoveArgumentsForBuiltin_1130(masm: *mut BaselineAssembler) {
    CheckArgs_d390(masm);
    if StaticCallInterfaceDescriptor_dffe::HasContextParameter() {
        BaselineAssembler::LoadContext(masm, CallInterfaceDescriptor::ContextRegister());
    }
}

pub unsafe fn MoveArgumentsForBuiltin_1132_Register_8b18(
    masm: *mut BaselineAssembler,
    args: crate::src::interpreter::bytecode_register::Register,
    args_3: Tagged_TaggedIndex,
    args_4: Tagged_TaggedIndex,
) {
    CheckArgs_7219(masm, args, args_3, args_4);
    ArgumentSettingHelper_fa53::Set(masm, args, args_3, args_4);
    if StaticCallInterfaceDescriptor_GetIteratorBaselineDescriptor::HasContextParameter() {
        BaselineAssembler::LoadContext(masm, CallInterfaceDescriptor::ContextRegister());
    }
}

pub unsafe fn MoveArgumentsForBuiltin_1128_dc01(
    masm: *mut BaselineAssembler,
    args: Handle_SharedFunctionInfo,
    args_3: Handle_HeapObject,
    args_4: u32,
    args_5: Operand,
) {
    CheckArgs_2c9a(masm, args, args_3, args_4, args_5);
    ArgumentSettingHelper_0571::Set(masm, args, args_3, args_4, args_5);
    if StaticCallInterfaceDescriptor_GetTemplateObjectDescriptor::HasContextParameter() {
        BaselineAssembler::LoadContext(masm, CallInterfaceDescriptor::ContextRegister());
    }
}

pub unsafe fn MoveArgumentsForBuiltin_658_Register_Register_i32(
    masm: *mut BaselineAssembler,
    args: crate::src::interpreter::bytecode_register::Register,
    args_3: Register,
    args_4: i32,
) {
    CheckArgs_4b68(masm, args, args_3, args_4);
    ArgumentSettingHelper_9af4::Set(masm, args, args_3, args_4);
    if StaticCallInterfaceDescriptor_dcd0::HasContextParameter() {
        BaselineAssembler::LoadContext(masm, CallInterfaceDescriptor::ContextRegister());
    }
}

pub unsafe fn MoveArgumentsForBuiltin_673_Register_Register_i32(
    masm: *mut BaselineAssembler,
    args: crate::src::interpreter::bytecode_register::Register,
    args_3: Register,
    args_4: i32,
) {
    CheckArgs_4b68(masm, args, args_3, args_4);
    ArgumentSettingHelper_9af4::Set(masm, args, args_3, args_4);
    if StaticCallInterfaceDescriptor_dcd0::HasContextParameter() {
        BaselineAssembler::LoadContext(masm, CallInterfaceDescriptor::ContextRegister());
    }
}

pub unsafe fn MoveArgumentsForBuiltin_671_Register_Register_i32(
    masm: *mut BaselineAssembler,
    args: crate::src::interpreter::bytecode_register::Register,
    args_3: Register,
    args_4: i32,
) {
    CheckArgs_4b68(masm, args, args_3, args_4);
    ArgumentSettingHelper_9af4::Set(masm, args, args_3, args_4);
    if StaticCallInterfaceDescriptor_dcd0::HasContextParameter() {
        BaselineAssembler::LoadContext(masm, CallInterfaceDescriptor::ContextRegister());
    }
}

pub unsafe fn MoveArgumentsForBuiltin_672_Register_Register_i32(
    masm: *mut BaselineAssembler,
    args: crate::src::interpreter::bytecode_register::Register,
    args_3: Register,
    args_4: i32,
) {
    CheckArgs_4b68(masm, args, args_3, args_4);
    ArgumentSettingHelper_9af4::Set(masm, args, args_3, args_4);
    if StaticCallInterfaceDescriptor_dcd0::HasContextParameter() {
        BaselineAssembler::LoadContext(masm, CallInterfaceDescriptor::ContextRegister());
    }
}

pub unsafe fn MoveArgumentsForBuiltin_656_Register_Register_i32(
    masm: *mut BaselineAssembler,
    args: crate::src::interpreter::bytecode_register::Register,
    args_3: Register,
    args_4: i32,
) {
    CheckArgs_4b68(masm, args, args_3, args_4);
    ArgumentSettingHelper_9af4::Set(masm, args, args_3, args_4);
    if StaticCallInterfaceDescriptor_dcd0::HasContextParameter() {
        BaselineAssembler::LoadContext(masm, CallInterfaceDescriptor::ContextRegister());
    }
}

pub unsafe fn MoveArgumentsForBuiltin_665_Register_Register_i32(
    masm: *mut BaselineAssembler,
    args: crate::src::interpreter::bytecode_register::Register,
    args_3: Register,
    args_4: i32,
) {
    CheckArgs_4b68(masm, args, args_3, args_4);
    ArgumentSettingHelper_9af4::Set(masm, args, args_3, args_4);
    if StaticCallInterfaceDescriptor_dcd0::HasContextParameter() {
        BaselineAssembler::LoadContext(masm, CallInterfaceDescriptor::ContextRegister());
    }
}

pub unsafe fn MoveArgumentsForBuiltin_663_Register_Register_i32(
    masm: *mut BaselineAssembler,
    args: crate::src::interpreter::bytecode_register::Register,
    args_3: Register,
    args_4: i32,
) {
    CheckArgs_4b68(masm, args, args_3, args_4);
    ArgumentSettingHelper_9af4::Set(masm, args, args_3, args_4);
    if StaticCallInterfaceDescriptor_dcd0::HasContextParameter() {
        BaselineAssembler::LoadContext(masm, CallInterfaceDescriptor::ContextRegister());
    }
}

pub unsafe fn MoveArgumentsForBuiltin_664_Register_Register_i32(
    masm: *mut BaselineAssembler,
    args: crate::src::interpreter::bytecode_register::Register,
    args_3: Register,
    args_4: i32,
) {
    CheckArgs_4b68(masm, args, args_3, args_4);
    ArgumentSettingHelper_9af4::Set(masm, args, args_3, args_4);
    if StaticCallInterfaceDescriptor_dcd0::HasContextParameter() {
        BaselineAssembler::LoadContext(masm, CallInterfaceDescriptor::ContextRegister());
    }
}

pub unsafe fn MoveArgumentsForBuiltin_1127_Operand_Tagged_Smi(
    masm: *mut BaselineAssembler,
    args: Operand,
    args_3: Tagged_Smi,
) {
    CheckArgs_a8ea(masm, args, args_3);
    ArgumentSettingHelper_fc26::Set(masm, args, args_3);
    if StaticCallInterfaceDescriptor_IncBlockCounterDescriptor::HasContextParameter() {
        BaselineAssembler::LoadContext(masm, CallInterfaceDescriptor::ContextRegister());
    }
}

pub unsafe fn MoveArgumentsForBuiltin_689_Register_i32(masm: *mut BaselineAssembler, args: Register, args_3: i32) {
    CheckArgs_cc63(masm, args, args_3);
    ArgumentSettingHelper_8ec1::Set(masm, args, args_3);
    if StaticCallInterfaceDescriptor_131b::HasContextParameter() {
        BaselineAssembler::LoadContext(masm, CallInterfaceDescriptor::ContextRegister());
    }
}

pub unsafe fn MoveArgumentsForBuiltin_690_Register_i32(masm: *mut BaselineAssembler, args: Register, args_3: i32) {
    CheckArgs_cc63(masm, args, args_3);
    ArgumentSettingHelper_8ec1::Set(masm, args, args_3);
    if StaticCallInterfaceDescriptor_131b::HasContextParameter() {
        BaselineAssembler::LoadContext(masm, CallInterfaceDescriptor::ContextRegister());
    }
}

pub unsafe fn MoveArgumentsForBuiltin_691_Register_i32(masm: *mut BaselineAssembler, args: Register, args_3: i32) {
    CheckArgs_cc63(masm, args, args_3);
    ArgumentSettingHelper_8ec1::Set(masm, args, args_3);
    if StaticCallInterfaceDescriptor_131b::HasContextParameter() {
        BaselineAssembler::LoadContext(masm, CallInterfaceDescriptor::ContextRegister());
    }
}

pub unsafe fn MoveArgumentsForBuiltin_732_Register_Register_u32(
    masm: *mut BaselineAssembler,
    args: crate::src::interpreter::bytecode_register::Register,
    args_3: Register,
    args_4: u32,
) {
    CheckArgs_3cbd(masm, args, args_3, args_4);
    ArgumentSettingHelper_5a78::Set(masm, args, args_3, args_4);
    if StaticCallInterfaceDescriptor_Compare_BaselineDescriptor::HasContextParameter() {
        BaselineAssembler::LoadContext(masm, CallInterfaceDescriptor::ContextRegister());
    }
}

pub unsafe fn MoveArgumentsForBuiltin_525_Register(masm: *mut BaselineAssembler, args: Register) {
    CheckArgs_ed80(masm, args);
    ArgumentSettingHelper_1069::Set(masm, args);
    if StaticCallInterfaceDescriptor_c14f::HasContextParameter() {
        BaselineAssembler::LoadContext(masm, CallInterfaceDescriptor::ContextRegister());
    }
}

pub unsafe fn MoveArgumentsForBuiltin_517_Register_c2aa(
    masm: *mut BaselineAssembler,
    args: Register,
    args_3: crate::src::interpreter::bytecode_register::Register,
    args_4: Tagged_TaggedIndex,
) {
    CheckArgs_8c49(masm, args, args_3, args_4);
    ArgumentSettingHelper_7232::Set(masm, args, args_3, args_4);
    if StaticCallInterfaceDescriptor_KeyedHasICBaselineDescriptor::HasContextParameter() {
        BaselineAssembler::LoadContext(masm, CallInterfaceDescriptor::ContextRegister());
    }
}

pub unsafe fn MoveArgumentsForBuiltin_467_Register_6fd7(
    masm: *mut BaselineAssembler,
    args: crate::src::interpreter::bytecode_register::Register,
    args_3: Register,
    args_4: Tagged_TaggedIndex,
) {
    CheckArgs_129a(masm, args, args_3, args_4);
    ArgumentSettingHelper_ec43::Set(masm, args, args_3, args_4);
    if StaticCallInterfaceDescriptor_KeyedLoadBaselineDescriptor::HasContextParameter() {
        BaselineAssembler::LoadContext(masm, CallInterfaceDescriptor::ContextRegister());
    }
}

pub unsafe fn MoveArgumentsForBuiltin_487_Register_459a(
    masm: *mut BaselineAssembler,
    args: crate::src::interpreter::bytecode_register::Register,
    args_3: Register,
    args_4: Register,
    args_5: Tagged_TaggedIndex,
) {
    CheckArgs_94b9(masm, args, args_3, args_4, args_5);
    ArgumentSettingHelper_40fc::Set(masm, args, args_3, args_4, args_5);
    if StaticCallInterfaceDescriptor_StoreBaselineDescriptor::HasContextParameter() {
        BaselineAssembler::LoadContext(masm, CallInterfaceDescriptor::ContextRegister());
    }
}

pub unsafe fn MoveArgumentsForBuiltin_487_Register_473b(
    masm: *mut BaselineAssembler,
    args: crate::src::interpreter::bytecode_register::Register,
    args_3: crate::src::interpreter::bytecode_register::Register,
    args_4: Register,
    args_5: Tagged_TaggedIndex,
) {
    CheckArgs_9e9b(masm, args, args_3, args_4, args_5);
    ArgumentSettingHelper_19a2::Set(masm, args, args_3, args_4, args_5);
    if StaticCallInterfaceDescriptor_StoreBaselineDescriptor::HasContextParameter() {
        BaselineAssembler::LoadContext(masm, CallInterfaceDescriptor::ContextRegister());
    }
}

pub unsafe fn MoveArgumentsForBuiltin_657_Register_Register_i32(
    masm: *mut BaselineAssembler,
    args: crate::src::interpreter::bytecode_register::Register,
    args_3: Register,
    args_4: i32,
) {
    CheckArgs_4b68(masm, args, args_3, args_4);
    ArgumentSettingHelper_9af4::Set(masm, args, args_3, args_4);
    if StaticCallInterfaceDescriptor_dcd0::HasContextParameter() {
        BaselineAssembler::LoadContext(masm, CallInterfaceDescriptor::ContextRegister());
    }
}

pub unsafe fn MoveArgumentsForBuiltin_669_Register_Register_i32(
    masm: *mut BaselineAssembler,
    args: crate::src::interpreter::bytecode_register::Register,
    args_3: Register,
    args_4: i32,
) {
    CheckArgs_4b68(masm, args, args_3, args_4);
    ArgumentSettingHelper_9af4::Set(masm, args, args_3, args_4);
    if StaticCallInterfaceDescriptor_dcd0::HasContextParameter() {
        BaselineAssembler::LoadContext(masm, CallInterfaceDescriptor::ContextRegister());
    }
}

pub unsafe fn MoveArgumentsForBuiltin_667_Register_Register_i32(
    masm: *mut BaselineAssembler,
    args: crate::src::interpreter::bytecode_register::Register,
    args_3: Register,
    args_4: i32,
) {
    CheckArgs_4b68(masm, args, args_3, args_4);
    ArgumentSettingHelper_9af4::Set(masm, args, args_3, args_4);
    if StaticCallInterfaceDescriptor_dcd0::HasContextParameter() {
        BaselineAssembler::LoadContext(masm, CallInterfaceDescriptor::ContextRegister());
    }
}

pub unsafe fn MoveArgumentsForBuiltin_668_Register_Register_i32(
    masm: *mut BaselineAssembler,
    args: crate::src::interpreter::bytecode_register::Register,
    args_3: Register,
    args_4: i32,
) {
    CheckArgs_4b68(masm, args, args_3, args_4);
    ArgumentSettingHelper_9af4::Set(masm, args, args_3, args_4);
    if StaticCallInterfaceDescriptor_dcd0::HasContextParameter() {
        BaselineAssembler::LoadContext(masm, CallInterfaceDescriptor::ContextRegister());
    }
}

pub unsafe fn MoveArgumentsForBuiltin_655_Register_Register_i32(
    masm: *mut BaselineAssembler,
    args: crate::src::interpreter::bytecode_register::Register,
    args_3: Register,
    args_4: i32,
) {
    CheckArgs_4b68(masm, args, args_3, args_4);
    ArgumentSettingHelper_9af4::Set(masm, args, args_3, args_4);
    if StaticCallInterfaceDescriptor_dcd0::HasContextParameter() {
        BaselineAssembler::LoadContext(masm, CallInterfaceDescriptor::ContextRegister());
    }
}

pub unsafe fn MoveArgumentsForBuiltin_661_Register_Register_i32(
    masm: *mut BaselineAssembler,
    args: crate::src::interpreter::bytecode_register::Register,
    args_3: Register,
    args_4: i32,
) {
    CheckArgs_4b68(masm, args, args_3, args_4);
    ArgumentSettingHelper_9af4::Set(masm, args, args_3, args_4);
    if StaticCallInterfaceDescriptor_dcd0::HasContextParameter() {
        BaselineAssembler::LoadContext(masm, CallInterfaceDescriptor::ContextRegister());
    }
}

pub unsafe fn MoveArgumentsForBuiltin_659_Register_Register_i32(
    masm: *mut BaselineAssembler,
    args: crate::src::interpreter::bytecode_register::Register,
    args_3: Register,
    args_4: i32,
) {
    CheckArgs_4b68(masm, args, args_3, args_4);
    ArgumentSettingHelper_9af4::Set(masm, args, args_3, args_4);
    if StaticCallInterfaceDescriptor_dcd0::HasContextParameter() {
        BaselineAssembler::LoadContext(masm, CallInterfaceDescriptor::ContextRegister());
    }
}

pub unsafe fn MoveArgumentsForBuiltin_660_Register_Register_i32(
    masm: *mut BaselineAssembler,
    args: crate::src::interpreter::bytecode_register::Register,
    args_3: Register,
    args_4: i32,
) {
    CheckArgs_4b68(masm, args, args_3, args_4);
    ArgumentSettingHelper_9af4::Set(masm, args, args_3, args_4);
    if StaticCallInterfaceDescriptor_dcd0::HasContextParameter() {
        BaselineAssembler::LoadContext(masm, CallInterfaceDescriptor::ContextRegister());
    }
}

pub unsafe fn MoveArgumentsForBuiltin_1418_Register_3e04(
    masm: *mut BaselineAssembler,
    args: Register,
    args_3: Register,
    args_4: Tagged_Smi,
) {
    CheckArgs_0811(masm, args, args_3, args_4);
    ArgumentSettingHelper_49f4::Set(masm, args, args_3, args_4);
    if StaticCallInterfaceDescriptor_LoadFromContextCellDescriptor::HasContextParameter() {
        BaselineAssembler::LoadContext(masm, CallInterfaceDescriptor::ContextRegister());
    }
}

pub unsafe fn MoveArgumentsForBuiltin_504_Handle_Name_4982(
    masm: *mut BaselineAssembler,
    args: Handle_Name,
    args_3: Tagged_TaggedIndex,
) {
    CheckArgs_cbc4(masm, args, args_3);
    ArgumentSettingHelper_403b::Set(masm, args, args_3);
    if StaticCallInterfaceDescriptor_LoadGlobalBaselineDescriptor::HasContextParameter() {
        BaselineAssembler::LoadContext(masm, CallInterfaceDescriptor::ContextRegister());
    }
}

pub unsafe fn MoveArgumentsForBuiltin_506_Handle_Name_86ea(
    masm: *mut BaselineAssembler,
    args: Handle_Name,
    args_3: Tagged_TaggedIndex,
) {
    CheckArgs_cbc4(masm, args, args_3);
    ArgumentSettingHelper_403b::Set(masm, args, args_3);
    if StaticCallInterfaceDescriptor_LoadGlobalBaselineDescriptor::HasContextParameter() {
        BaselineAssembler::LoadContext(masm, CallInterfaceDescriptor::ContextRegister());
    }
}

pub unsafe fn MoveArgumentsForBuiltin_459_Register_c14d(
    masm: *mut BaselineAssembler,
    args: crate::src::interpreter::bytecode_register::Register,
    args_3: Handle_Name,
    args_4: Tagged_TaggedIndex,
) {
    CheckArgs_bbde(masm, args, args_3, args_4);
    ArgumentSettingHelper_04fe::Set(masm, args, args_3, args_4);
    if StaticCallInterfaceDescriptor_LoadBaselineDescriptor::HasContextParameter() {
        BaselineAssembler::LoadContext(masm, CallInterfaceDescriptor::ContextRegister());
    }
}

pub unsafe fn MoveArgumentsForBuiltin_441_Register_7a0d(
    masm: *mut BaselineAssembler,
    args: crate::src::interpreter::bytecode_register::Register,
    args_3: Handle_Name,
    args_4: Tagged_TaggedIndex,
) {
    CheckArgs_bbde(masm, args, args_3, args_4);
    ArgumentSettingHelper_04fe::Set(masm, args, args_3, args_4);
    if StaticCallInterfaceDescriptor_LoadBaselineDescriptor::HasContextParameter() {
        BaselineAssembler::LoadContext(masm, CallInterfaceDescriptor::ContextRegister());
    }
}

pub unsafe fn MoveArgumentsForBuiltin_462_Register_a32d(
    masm: *mut BaselineAssembler,
    args: crate::src::interpreter::bytecode_register::Register,
    args_3: Register,
    args_4: Handle_Name,
    args_5: Tagged_TaggedIndex,
) {
    CheckArgs_30e7(masm, args, args_3, args_4, args_5);
    ArgumentSettingHelper_a048::Set(masm, args, args_3, args_4, args_5);
    if StaticCallInterfaceDescriptor_3e34::HasContextParameter() {
        BaselineAssembler::LoadContext(masm, CallInterfaceDescriptor::ContextRegister());
    }
}

pub unsafe fn MoveArgumentsForBuiltin_500_Handle_Name_51de(
    masm: *mut BaselineAssembler,
    args: Handle_Name,
    args_3: Tagged_TaggedIndex,
    args_4: Tagged_TaggedIndex,
) {
    CheckArgs_3883(masm, args, args_3, args_4);
    ArgumentSettingHelper_19ac::Set(masm, args, args_3, args_4);
    if StaticCallInterfaceDescriptor_LookupBaselineDescriptor::HasContextParameter() {
        BaselineAssembler::LoadContext(masm, CallInterfaceDescriptor::ContextRegister());
    }
}

pub unsafe fn MoveArgumentsForBuiltin_495_Handle_Name_e1c1(
    masm: *mut BaselineAssembler,
    args: Handle_Name,
    args_3: Tagged_TaggedIndex,
    args_4: Tagged_TaggedIndex,
) {
    CheckArgs_3883(masm, args, args_3, args_4);
    ArgumentSettingHelper_19ac::Set(masm, args, args_3, args_4);
    if StaticCallInterfaceDescriptor_LookupBaselineDescriptor::HasContextParameter() {
        BaselineAssembler::LoadContext(masm, CallInterfaceDescriptor::ContextRegister());
    }
}

pub unsafe fn MoveArgumentsForBuiltin_499_Handle_Name_8b79(
    masm: *mut BaselineAssembler,
    args: Handle_Name,
    args_3: Tagged_TaggedIndex,
    args_4: Tagged_TaggedIndex,
) {
    CheckArgs_3883(masm, args, args_3, args_4);
    ArgumentSettingHelper_19ac::Set(masm, args, args_3, args_4);
    if StaticCallInterfaceDescriptor_LookupBaselineDescriptor::HasContextParameter() {
        BaselineAssembler::LoadContext(masm, CallInterfaceDescriptor::ContextRegister());
    }
}

pub unsafe fn MoveArgumentsForBuiltin_509_Handle_Name_6f8f(
    masm: *mut BaselineAssembler,
    args: Handle_Name,
    args_3: Tagged_TaggedIndex,
    args_4: Tagged_TaggedIndex,
) {
    CheckArgs_3883(masm, args, args_3, args_4);
    ArgumentSettingHelper_19ac::Set(masm, args, args_3, args_4);
    if StaticCallInterfaceDescriptor_LookupBaselineDescriptor::HasContextParameter() {
        BaselineAssembler::LoadContext(masm, CallInterfaceDescriptor::ContextRegister());
    }
}

pub unsafe fn MoveArgumentsForBuiltin_512_Handle_Name_f89a(
    masm: *mut BaselineAssembler,
    args: Handle_Name,
    args_3: Tagged_TaggedIndex,
    args_4: Tagged_TaggedIndex,
) {
    CheckArgs_3883(masm, args, args_3, args_4);
    ArgumentSettingHelper_19ac::Set(masm, args, args_3, args_4);
    if StaticCallInterfaceDescriptor_LookupBaselineDescriptor::HasContextParameter() {
        BaselineAssembler::LoadContext(masm, CallInterfaceDescriptor::ContextRegister());
    }
}

pub unsafe fn MoveArgumentsForBuiltin_496_Handle_Name_40d6(
    masm: *mut BaselineAssembler,
    args: Handle_Name,
    args_3: Tagged_TaggedIndex,
    args_4: Tagged_TaggedIndex,
) {
    CheckArgs_3883(masm, args, args_3, args_4);
    ArgumentSettingHelper_19ac::Set(masm, args, args_3, args_4);
    if StaticCallInterfaceDescriptor_LookupBaselineDescriptor::HasContextParameter() {
        BaselineAssembler::LoadContext(masm, CallInterfaceDescriptor::ContextRegister());
    }
}

pub unsafe fn MoveArgumentsForBuiltin_612_Register_Tagged_Smi_i32(
    masm: *mut BaselineAssembler,
    args: Register,
    args_3: Tagged_Smi,
    args_4: i32,
) {
    CheckArgs_da0b(masm, args, args_3, args_4);
    ArgumentSettingHelper_1fe9::Set(masm, args, args_3, args_4);
    if StaticCallInterfaceDescriptor_a0fa::HasContextParameter() {
        BaselineAssembler::LoadContext(masm, CallInterfaceDescriptor::ContextRegister());
    }
}

pub unsafe fn MoveArgumentsForBuiltin_575_Register_Register_i32(
    masm: *mut BaselineAssembler,
    args: crate::src::interpreter::bytecode_register::Register,
    args_3: Register,
    args_4: i32,
) {
    CheckArgs_62bf(masm, args, args_3, args_4);
    ArgumentSettingHelper_8b12::Set(masm, args, args_3, args_4);
    if StaticCallInterfaceDescriptor_a0fa::HasContextParameter() {
        BaselineAssembler::LoadContext(masm, CallInterfaceDescriptor::ContextRegister());
    }
}

pub unsafe fn MoveArgumentsForBuiltin_576_Register_Tagged_Smi_i32(
    masm: *mut BaselineAssembler,
    args: Register,
    args_3: Tagged_Smi,
    args_4: i32,
) {
    CheckArgs_da0b(masm, args, args_3, args_4);
    ArgumentSettingHelper_1fe9::Set(masm, args, args_3, args_4);
    if StaticCallInterfaceDescriptor_a0fa::HasContextParameter() {
        BaselineAssembler::LoadContext(masm, CallInterfaceDescriptor::ContextRegister());
    }
}

pub unsafe fn MoveArgumentsForBuiltin_576_Register_Register_i32(
    masm: *mut BaselineAssembler,
    args: crate::src::interpreter::bytecode_register::Register,
    args_3: Register,
    args_4: i32,
) {
    CheckArgs_62bf(masm, args, args_3, args_4);
    ArgumentSettingHelper_8b12::Set(masm, args, args_3, args_4);
    if StaticCallInterfaceDescriptor_a0fa::HasContextParameter() {
        BaselineAssembler::LoadContext(masm, CallInterfaceDescriptor::ContextRegister());
    }
}

pub unsafe fn MoveArgumentsForBuiltin_578_Register_Tagged_Smi_i32(
    masm: *mut BaselineAssembler,
    args: Register,
    args_3: Tagged_Smi,
    args_4: i32,
) {
    CheckArgs_da0b(masm, args, args_3, args_4);
    ArgumentSettingHelper_1fe9::Set(masm, args, args_3, args_4);
    if StaticCallInterfaceDescriptor_a0fa::HasContextParameter() {
        BaselineAssembler::LoadContext(masm, CallInterfaceDescriptor::ContextRegister());
    }
}

pub unsafe fn MoveArgumentsForBuiltin_578_Register_Register_i32(
    masm: *mut BaselineAssembler,
    args: crate::src::interpreter::bytecode_register::Register,
    args_3: Register,
    args_4: i32,
) {
    CheckArgs_62bf(masm, args, args_3, args_4);
    ArgumentSettingHelper_8b12::Set(masm, args, args_3, args_4);
    if StaticCallInterfaceDescriptor_a0fa::HasContextParameter() {
        BaselineAssembler::LoadContext(masm, CallInterfaceDescriptor::ContextRegister());
    }
}

pub unsafe fn MoveArgumentsForBuiltin_577_Register_Tagged_Smi_i32(
    masm: *mut BaselineAssembler,
    args: Register,
    args_3: Tagged_Smi,
    args_4: i32,
) {
    CheckArgs_da0b(masm, args, args_3, args_4);
    ArgumentSettingHelper_1fe9::Set(masm, args, args_3, args_4);
    if StaticCallInterfaceDescriptor_a0fa::HasContextParameter() {
        BaselineAssembler::LoadContext(masm, CallInterfaceDescriptor::ContextRegister());
    }
}

pub unsafe fn MoveArgumentsForBuiltin_577_Register_Register_i32(
    masm: *mut BaselineAssembler,
    args: crate::src::interpreter::bytecode_register::Register,
    args_3: Register,
    args_4: i32,
) {
    CheckArgs_62bf(masm, args, args_3, args_4);
    ArgumentSettingHelper_8b12::Set(masm, args, args_3, args_4);
    if StaticCallInterfaceDescriptor_a0fa::HasContextParameter() {
        BaselineAssembler::LoadContext(masm, CallInterfaceDescriptor::ContextRegister());
    }
}

pub unsafe fn MoveArgumentsForBuiltin_610_Register_Tagged_Smi_i32(
    masm: *mut BaselineAssembler,
    args: Register,
    args_3: Tagged_Smi,
    args_4: i32,
) {
    CheckArgs_da0b(masm, args, args_3, args_4);
    ArgumentSettingHelper_1fe9::Set(masm, args, args_3, args_4);
    if StaticCallInterfaceDescriptor_a0fa::HasContextParameter() {
        BaselineAssembler::LoadContext(masm, CallInterfaceDescriptor::ContextRegister());
    }
}

pub unsafe fn MoveArgumentsForBuiltin_565_Register_Register_i32(
    masm: *mut BaselineAssembler,
    args: crate::src::interpreter::bytecode_register::Register,
    args_3: Register,
    args_4: i32,
) {
    CheckArgs_62bf(masm, args, args_3, args_4);
    ArgumentSettingHelper_8b12::Set(masm, args, args_3, args_4);
    if StaticCallInterfaceDescriptor_a0fa::HasContextParameter() {
        BaselineAssembler::LoadContext(masm, CallInterfaceDescriptor::ContextRegister());
    }
}

pub unsafe fn MoveArgumentsForBuiltin_566_Register_Tagged_Smi_i32(
    masm: *mut BaselineAssembler,
    args: Register,
    args_3: Tagged_Smi,
    args_4: i32,
) {
    CheckArgs_da0b(masm, args, args_3, args_4);
    ArgumentSettingHelper_1fe9::Set(masm, args, args_3, args_4);
    if StaticCallInterfaceDescriptor_a0fa::HasContextParameter() {
        BaselineAssembler::LoadContext(masm, CallInterfaceDescriptor::ContextRegister());
    }
}

pub unsafe fn MoveArgumentsForBuiltin_566_Register_Register_i32(
    masm: *mut BaselineAssembler,
    args: crate::src::interpreter::bytecode_register::Register,
    args_3: Register,
    args_4: i32,
) {
    CheckArgs_62bf(masm, args, args_3, args_4);
    ArgumentSettingHelper_8b12::Set(masm, args, args_3, args_4);
    if StaticCallInterfaceDescriptor_a0fa::HasContextParameter() {
        BaselineAssembler::LoadContext(masm, CallInterfaceDescriptor::ContextRegister());
    }
}

pub unsafe fn MoveArgumentsForBuiltin_568_Register_Tagged_Smi_i32(
    masm: *mut BaselineAssembler,
    args: Register,
    args_3: Tagged_Smi,
    args_4: i32,
) {
    CheckArgs_da0b(masm, args, args_3, args_4);
    ArgumentSettingHelper_1fe9::Set(masm, args, args_3, args_4);
    if StaticCallInterfaceDescriptor_a0fa::HasContextParameter() {
        BaselineAssembler::LoadContext(masm, CallInterfaceDescriptor::ContextRegister());
    }
}

pub unsafe fn MoveArgumentsForBuiltin_568_Register_Register_i32(
    masm: *mut BaselineAssembler,
    args: crate::src::interpreter::bytecode_register::Register,
    args_3: Register,
    args_4: i32,
) {
    CheckArgs_62bf(masm, args, args_3, args_4);
    ArgumentSettingHelper_8b12::Set(masm, args, args_3, args_4);
    if StaticCallInterfaceDescriptor_a0fa::HasContextParameter() {
        BaselineAssembler::LoadContext(masm, CallInterfaceDescriptor::ContextRegister());
    }
}

pub unsafe fn MoveArgumentsForBuiltin_567_Register_Tagged_Smi_i32(
    masm: *mut BaselineAssembler,
    args: Register,
    args_3: Tagged_Smi,
    args_4: i32,
) {
    CheckArgs_da0b(masm, args, args_3, args_4);
    ArgumentSettingHelper_1fe9::Set(masm, args, args_3, args_4);
    if StaticCallInterfaceDescriptor_a0fa::HasContextParameter() {
        BaselineAssembler::LoadContext(masm, CallInterfaceDescriptor::ContextRegister());
    }
}

pub unsafe fn MoveArgumentsForBuiltin_567_Register_Register_i32(
    masm: *mut BaselineAssembler,
    args: crate::src::interpreter::bytecode_register::Register,
    args_3: Register,
    args_4: i32,
) {
    CheckArgs_62bf(masm, args, args_3, args_4);
    ArgumentSettingHelper_8b12::Set(masm, args, args_3, args_4);
    if StaticCallInterfaceDescriptor_a0fa::HasContextParameter() {
        BaselineAssembler::LoadContext(masm, CallInterfaceDescriptor::ContextRegister());
    }
}

pub unsafe fn MoveArgumentsForBuiltin_693_Register_i32(masm: *mut BaselineAssembler, args: Register, args_3: i32) {
    CheckArgs_cc63(masm, args, args_3);
    ArgumentSettingHelper_8ec1::Set(masm, args, args_3);
    if StaticCallInterfaceDescriptor_131b::HasContextParameter() {
        BaselineAssembler::LoadContext(masm, CallInterfaceDescriptor::ContextRegister());
    }
}

pub unsafe fn MoveArgumentsForBuiltin_694_Register_i32(masm: *mut BaselineAssembler, args: Register, args_3: i32) {
    CheckArgs_cc63(masm, args, args_3);
    ArgumentSettingHelper_8ec1::Set(masm, args, args_3);
    if StaticCallInterfaceDescriptor_131b::HasContextParameter() {
        BaselineAssembler::LoadContext(masm, CallInterfaceDescriptor::ContextRegister());
    }
}

pub unsafe fn MoveArgumentsForBuiltin_696_Register_i32(masm: *mut BaselineAssembler, args: Register, args_3: i32) {
    CheckArgs_cc63(masm, args, args_3);
    ArgumentSettingHelper_8ec1::Set(masm, args, args_3);
    if StaticCallInterfaceDescriptor_131b::HasContextParameter() {
        BaselineAssembler::LoadContext(masm, CallInterfaceDescriptor::ContextRegister());
    }
}

pub unsafe fn MoveArgumentsForBuiltin_695_Register_i32(masm: *mut BaselineAssembler, args: Register, args_3: i32) {
    CheckArgs_cc63(masm, args, args_3);
    ArgumentSettingHelper_8ec1::Set(masm, args, args_3);
    if StaticCallInterfaceDescriptor_131b::HasContextParameter() {
        BaselineAssembler::LoadContext(masm, CallInterfaceDescriptor::ContextRegister());
    }
}

pub unsafe fn MoveArgumentsForBuiltin_417_Register_i32(masm: *mut BaselineAssembler, args: Register, args_3: i32) {
    CheckArgs_0f7f(masm, args, args_3);
    ArgumentSettingHelper_0235::Set(masm, args, args_3);
    if StaticCallInterfaceDescriptor_9093::HasContextParameter() {
        BaselineAssembler::LoadContext(masm, CallInterfaceDescriptor::ContextRegister());
    }
}

pub unsafe fn MoveArgumentsForBuiltin_617_Register_Tagged_Smi_i32(
    masm: *mut BaselineAssembler,
    args: Register,
    args_3: Tagged_Smi,
    args_4: i32,
) {
    CheckArgs_da0b(masm, args, args_3, args_4);
    ArgumentSettingHelper_1fe9::Set(masm, args, args_3, args_4);
    if StaticCallInterfaceDescriptor_a0fa::HasContextParameter() {
        BaselineAssembler::LoadContext(masm, CallInterfaceDescriptor::ContextRegister());
    }
}

pub unsafe fn MoveArgumentsForBuiltin_596_Register_Register_i32(
    masm: *mut BaselineAssembler,
    args: crate::src::interpreter::bytecode_register::Register,
    args_3: Register,
    args_4: i32,
) {
    CheckArgs_62bf(masm, args, args_3, args_4);
    ArgumentSettingHelper_8b12::Set(masm, args, args_3, args_4);
    if StaticCallInterfaceDescriptor_a0fa::HasContextParameter() {
        BaselineAssembler::LoadContext(masm, CallInterfaceDescriptor::ContextRegister());
    }
}

pub unsafe fn MoveArgumentsForBuiltin_597_Register_Tagged_Smi_i32(
    masm: *mut BaselineAssembler,
    args: Register,
    args_3: Tagged_Smi,
    args_4: i32,
) {
    CheckArgs_da0b(masm, args, args_3, args_4);
    ArgumentSettingHelper_1fe9::Set(masm, args, args_3, args_4);
    if StaticCallInterfaceDescriptor_a0fa::HasContextParameter() {
        BaselineAssembler::LoadContext(masm, CallInterfaceDescriptor::ContextRegister());
    }
}

pub unsafe fn MoveArgumentsForBuiltin_597_Register_Register_i32(
    masm: *mut BaselineAssembler,
    args: crate::src::interpreter::bytecode_register::Register,
    args_3: Register,
    args_4: i32,
) {
    CheckArgs_62bf(masm, args, args_3, args_4);
    ArgumentSettingHelper_8b12::Set(masm, args, args_3, args_4);
    if StaticCallInterfaceDescriptor_a0fa::HasContextParameter() {
        BaselineAssembler::LoadContext(masm, CallInterfaceDescriptor::ContextRegister());
    }
}

pub unsafe fn MoveArgumentsForBuiltin_598_Register_Tagged_Smi_i32(
    masm: *mut BaselineAssembler,
    args: Register,
    args_3: Tagged_Smi,
    args_4: i32,
) {
    CheckArgs_da0b(masm, args, args_3, args_4);
    ArgumentSettingHelper_1fe9::Set(masm, args, args_3, args_4);
    if StaticCallInterfaceDescriptor_a0fa::HasContextParameter() {
        BaselineAssembler::LoadContext(masm, CallInterfaceDescriptor::ContextRegister());
    }
}

pub unsafe fn MoveArgumentsForBuiltin_598_Register_Register_i32(
    masm: *mut BaselineAssembler,
    args: crate::src::interpreter::bytecode_register::Register,
    args_3: Register,
    args_4: i32,
) {
    CheckArgs_62bf(masm, args, args_3, args_4);
    ArgumentSettingHelper_8b12::Set(masm, args, args_3, args_4);
    if StaticCallInterfaceDescriptor_a0fa::HasContextParameter() {
        BaselineAssembler::LoadContext(masm, CallInterfaceDescriptor::ContextRegister());
    }
}

pub unsafe fn MoveArgumentsForBuiltin_619_Register_Tagged_Smi_i32(
    masm: *mut BaselineAssembler,
    args: Register,
    args_3: Tagged_Smi,
    args_4: i32,
) {
    CheckArgs_da0b(masm, args, args_3, args_4);
    ArgumentSettingHelper_1fe9::Set(masm, args, args_3, args_4);
    if StaticCallInterfaceDescriptor_a0fa::HasContextParameter() {
        BaselineAssembler::LoadContext(masm, CallInterfaceDescriptor::ContextRegister());
    }
}

pub unsafe fn MoveArgumentsForBuiltin_604_Register_Register_i32(
    masm: *mut BaselineAssembler,
    args: crate::src::interpreter::bytecode_register::Register,
    args_3: Register,
    args_4: i32,
) {
    CheckArgs_62bf(masm, args, args_3, args_4);
    ArgumentSettingHelper_8b12::Set(masm, args, args_3, args_4);
    if StaticCallInterfaceDescriptor_a0fa::HasContextParameter() {
        BaselineAssembler::LoadContext(masm, CallInterfaceDescriptor::ContextRegister());
    }
}

pub unsafe fn MoveArgumentsForBuiltin_605_Register_Tagged_Smi_i32(
    masm: *mut BaselineAssembler,
    args: Register,
    args_3: Tagged_Smi,
    args_4: i32,
) {
    CheckArgs_da0b(masm, args, args_3, args_4);
    ArgumentSettingHelper_1fe9::Set(masm, args, args_3, args_4);
    if StaticCallInterfaceDescriptor_a0fa::HasContextParameter() {
        BaselineAssembler::LoadContext(masm, CallInterfaceDescriptor::ContextRegister());
    }
}

pub unsafe fn MoveArgumentsForBuiltin_605_Register_Register_i32(
    masm: *mut BaselineAssembler,
    args: crate::src::interpreter::bytecode_register::Register,
    args_3: Register,
    args_4: i32,
) {
    CheckArgs_62bf(masm, args, args_3, args_4);
    ArgumentSettingHelper_8b12::Set(masm, args, args_3, args_4);
    if StaticCallInterfaceDescriptor_a0fa::HasContextParameter() {
        BaselineAssembler::LoadContext(masm, CallInterfaceDescriptor::ContextRegister());
    }
}

pub unsafe fn MoveArgumentsForBuiltin_606_Register_Tagged_Smi_i32(
    masm: *mut BaselineAssembler,
    args: Register,
    args_3: Tagged_Smi,
    args_4: i32,
) {
    CheckArgs_da0b(masm, args, args_3, args_4);
    ArgumentSettingHelper_1fe9::Set(masm, args, args_3, args_4);
    if StaticCallInterfaceDescriptor_a0fa::HasContextParameter() {
        BaselineAssembler::LoadContext(masm, CallInterfaceDescriptor::ContextRegister());
    }
}

pub unsafe fn MoveArgumentsForBuiltin_606_Register_Register_i32(
    masm: *mut BaselineAssembler,
    args: crate::src::interpreter::bytecode_register::Register,
    args_3: Register,
    args_4: i32,
) {
    CheckArgs_62bf(masm, args, args_3, args_4);
    ArgumentSettingHelper_8b12::Set(masm, args, args_3, args_4);
    if StaticCallInterfaceDescriptor_a0fa::HasContextParameter() {
        BaselineAssembler::LoadContext(masm, CallInterfaceDescriptor::ContextRegister());
    }
}

pub unsafe fn MoveArgumentsForBuiltin_618_Register_Tagged_Smi_i32(
    masm: *mut BaselineAssembler,
    args: Register,
    args_3: Tagged_Smi,
    args_4: i32,
) {
    CheckArgs_da0b(masm, args, args_3, args_4);
    ArgumentSettingHelper_1fe9::Set(masm, args, args_3, args_4);
    if StaticCallInterfaceDescriptor_a0fa::HasContextParameter() {
        BaselineAssembler::LoadContext(masm, CallInterfaceDescriptor::ContextRegister());
    }
}

pub unsafe fn MoveArgumentsForBuiltin_600_Register_Register_i32(
    masm: *mut BaselineAssembler,
    args: crate::src::interpreter::bytecode_register::Register,
    args_3: Register,
    args_4: i32,
) {
    CheckArgs_62bf(masm, args, args_3, args_4);
    ArgumentSettingHelper_8b12::Set(masm, args, args_3, args_4);
    if StaticCallInterfaceDescriptor_a0fa::HasContextParameter() {
        BaselineAssembler::LoadContext(masm, CallInterfaceDescriptor::ContextRegister());
    }
}

pub unsafe fn MoveArgumentsForBuiltin_601_Register_Tagged_Smi_i32(
    masm: *mut BaselineAssembler,
    args: Register,
    args_3: Tagged_Smi,
    args_4: i32,
) {
    CheckArgs_da0b(masm, args, args_3, args_4);
    ArgumentSettingHelper_1fe9::Set(masm, args, args_3, args_4);
    if StaticCallInterfaceDescriptor_a0fa::HasContextParameter() {
        BaselineAssembler::LoadContext(masm, CallInterfaceDescriptor::ContextRegister());
    }
}

pub unsafe fn MoveArgumentsForBuiltin_601_Register_Register_i32(
    masm: *mut BaselineAssembler,
    args: crate::src::interpreter::bytecode_register::Register,
    args_3: Register,
    args_4: i32,
) {
    CheckArgs_62bf(masm, args, args_3, args_4);
    ArgumentSettingHelper_8b12::Set(masm, args, args_3, args_4);
    if StaticCallInterfaceDescriptor_a0fa::HasContextParameter() {
        BaselineAssembler::LoadContext(masm, CallInterfaceDescriptor::ContextRegister());
    }
}

pub unsafe fn MoveArgumentsForBuiltin_602_Register_Tagged_Smi_i32(
    masm: *mut BaselineAssembler,
    args: Register,
    args_3: Tagged_Smi,
    args_4: i32,
) {
    CheckArgs_da0b(masm, args, args_3, args_4);
    ArgumentSettingHelper_1fe9::Set(masm, args, args_3, args_4);
    if StaticCallInterfaceDescriptor_a0fa::HasContextParameter() {
        BaselineAssembler::LoadContext(masm, CallInterfaceDescriptor::ContextRegister());
    }
}

pub unsafe fn MoveArgumentsForBuiltin_602_Register_Register_i32(
    masm: *mut BaselineAssembler,
    args: crate::src::interpreter::bytecode_register::Register,
    args_3: Register,
    args_4: i32,
) {
    CheckArgs_62bf(masm, args, args_3, args_4);
    ArgumentSettingHelper_8b12::Set(masm, args, args_3, args_4);
    if StaticCallInterfaceDescriptor_a0fa::HasContextParameter() {
        BaselineAssembler::LoadContext(masm, CallInterfaceDescriptor::ContextRegister());
    }
}

pub unsafe fn MoveArgumentsForBuiltin_1420_Register_d9b5(
    masm: *mut BaselineAssembler,
    args: Register,
    args_3: Register,
    args_4: Tagged_Smi,
    args_5: Tagged_TaggedIndex,
) {
    CheckArgs_cd3c(masm, args, args_3, args_4, args_5);
    ArgumentSettingHelper_15a0::Set(masm, args, args_3, args_4, args_5);
    if StaticCallInterfaceDescriptor_e73c::HasContextParameter() {
        BaselineAssembler::LoadContext(masm, CallInterfaceDescriptor::ContextRegister());
    }
}

pub unsafe fn MoveArgumentsForBuiltin_1419_Register_Tagged_Smi(
    masm: *mut BaselineAssembler,
    args: Register,
    args_3: Tagged_Smi,
) {
    CheckArgs_4689(masm, args, args_3);
    ArgumentSettingHelper_b78e::Set(masm, args, args_3);
    if StaticCallInterfaceDescriptor_32f0::HasContextParameter() {
        BaselineAssembler::LoadContext(masm, CallInterfaceDescriptor::ContextRegister());
    }
}

pub unsafe fn MoveArgumentsForBuiltin_472_Handle_Name_7185(
    masm: *mut BaselineAssembler,
    args: Handle_Name,
    args_3: Register,
    args_4: Tagged_TaggedIndex,
) {
    CheckArgs_b46a(masm, args, args_3, args_4);
    ArgumentSettingHelper_2731::Set(masm, args, args_3, args_4);
    if StaticCallInterfaceDescriptor_StoreGlobalBaselineDescriptor::HasContextParameter() {
        BaselineAssembler::LoadContext(masm, CallInterfaceDescriptor::ContextRegister());
    }
}

pub unsafe fn MoveArgumentsForBuiltin_477_Register_0bd9(
    masm: *mut BaselineAssembler,
    args: crate::src::interpreter::bytecode_register::Register,
    args_3: Handle_Name,
    args_4: Register,
    args_5: Tagged_TaggedIndex,
) {
    CheckArgs_ba21(masm, args, args_3, args_4, args_5);
    ArgumentSettingHelper_5cc3::Set(masm, args, args_3, args_4, args_5);
    if StaticCallInterfaceDescriptor_StoreBaselineDescriptor::HasContextParameter() {
        BaselineAssembler::LoadContext(masm, CallInterfaceDescriptor::ContextRegister());
    }
}

pub unsafe fn MoveArgumentsForBuiltin_492_Register_7ac5(
    masm: *mut BaselineAssembler,
    args: crate::src::interpreter::bytecode_register::Register,
    args_3: crate::src::interpreter::bytecode_register::Register,
    args_4: Register,
    args_5: Tagged_TaggedIndex,
) {
    CheckArgs_9e9b(masm, args, args_3, args_4, args_5);
    ArgumentSettingHelper_19a2::Set(masm, args, args_3, args_4, args_5);
    if StaticCallInterfaceDescriptor_StoreBaselineDescriptor::HasContextParameter() {
        BaselineAssembler::LoadContext(masm, CallInterfaceDescriptor::ContextRegister());
    }
}

pub unsafe fn MoveArgumentsForBuiltin_646_Register_Register_i32(
    masm: *mut BaselineAssembler,
    args: crate::src::interpreter::bytecode_register::Register,
    args_3: Register,
    args_4: i32,
) {
    CheckArgs_4b68(masm, args, args_3, args_4);
    ArgumentSettingHelper_9af4::Set(masm, args, args_3, args_4);
    if StaticCallInterfaceDescriptor_dcd0::HasContextParameter() {
        BaselineAssembler::LoadContext(masm, CallInterfaceDescriptor::ContextRegister());
    }
}

pub unsafe fn MoveArgumentsForBuiltin_645_Register_Register_i32(
    masm: *mut BaselineAssembler,
    args: crate::src::interpreter::bytecode_register::Register,
    args_3: Register,
    args_4: i32,
) {
    CheckArgs_4b68(masm, args, args_3, args_4);
    ArgumentSettingHelper_9af4::Set(masm, args, args_3, args_4);
    if StaticCallInterfaceDescriptor_dcd0::HasContextParameter() {
        BaselineAssembler::LoadContext(masm, CallInterfaceDescriptor::ContextRegister());
    }
}

pub unsafe fn MoveArgumentsForBuiltin_651_Register_Register_i32(
    masm: *mut BaselineAssembler,
    args: crate::src::interpreter::bytecode_register::Register,
    args_3: Register,
    args_4: i32,
) {
    CheckArgs_4b68(masm, args, args_3, args_4);
    ArgumentSettingHelper_9af4::Set(masm, args, args_3, args_4);
    if StaticCallInterfaceDescriptor_dcd0::HasContextParameter() {
        BaselineAssembler::LoadContext(masm, CallInterfaceDescriptor::ContextRegister());
    }
}

pub unsafe fn MoveArgumentsForBuiltin_653_Register_Register_i32(
    masm: *mut BaselineAssembler,
    args: crate::src::interpreter::bytecode_register::Register,
    args_3: Register,
    args_4: i32,
) {
    CheckArgs_4b68(masm, args, args_3, args_4);
    ArgumentSettingHelper_9af4::Set(masm, args, args_3, args_4);
    if StaticCallInterfaceDescriptor_dcd0::HasContextParameter() {
        BaselineAssembler::LoadContext(masm, CallInterfaceDescriptor::ContextRegister());
    }
}

pub unsafe fn MoveArgumentsForBuiltin_648_Register_Register_i32(
    masm: *mut BaselineAssembler,
    args: crate::src::interpreter::bytecode_register::Register,
    args_3: Register,
    args_4: i32,
) {
    CheckArgs_4b68(masm, args, args_3, args_4);
    ArgumentSettingHelper_9af4::Set(masm, args, args_3, args_4);
    if StaticCallInterfaceDescriptor_dcd0::HasContextParameter() {
        BaselineAssembler::LoadContext(masm, CallInterfaceDescriptor::ContextRegister());
    }
}

pub unsafe fn MoveArgumentsForBuiltin_649_Register_Register_i32(
    masm: *mut BaselineAssembler,
    args: crate::src::interpreter::bytecode_register::Register,
    args_3: Register,
    args_4: i32,
) {
    CheckArgs_4b68(masm, args, args_3, args_4);
    ArgumentSettingHelper_9af4::Set(masm, args, args_3, args_4);
    if StaticCallInterfaceDescriptor_dcd0::HasContextParameter() {
        BaselineAssembler::LoadContext(masm, CallInterfaceDescriptor::ContextRegister());
    }
}

pub unsafe fn MoveArgumentsForBuiltin_652_Register_Register_i32(
    masm: *mut BaselineAssembler,
    args: crate::src::interpreter::bytecode_register::Register,
    args_3: Register,
    args_4: i32,
) {
    CheckArgs_4b68(masm, args, args_3, args_4);
    ArgumentSettingHelper_9af4::Set(masm, args, args_3, args_4);
    if StaticCallInterfaceDescriptor_dcd0::HasContextParameter() {
        BaselineAssembler::LoadContext(masm, CallInterfaceDescriptor::ContextRegister());
    }
}

pub unsafe fn MoveArgumentsForBuiltin_650_Register_Register_i32(
    masm: *mut BaselineAssembler,
    args: crate::src::interpreter::bytecode_register::Register,
    args_3: Register,
    args_4: i32,
) {
    CheckArgs_4b68(masm, args, args_3, args_4);
    ArgumentSettingHelper_9af4::Set(masm, args, args_3, args_4);
    if StaticCallInterfaceDescriptor_dcd0::HasContextParameter() {
        BaselineAssembler::LoadContext(masm, CallInterfaceDescriptor::ContextRegister());
    }
}

pub unsafe fn MoveArgumentsForBuiltin_647_Register_Register_i32(
    masm: *mut BaselineAssembler,
    args: crate::src::interpreter::bytecode_register::Register,
    args_3: Register,
    args_4: i32,
) {
    CheckArgs_4b68(masm, args, args_3, args_4);
    ArgumentSettingHelper_9af4::Set(masm, args, args_3, args_4);
    if StaticCallInterfaceDescriptor_dcd0::HasContextParameter() {
        BaselineAssembler::LoadContext(masm, CallInterfaceDescriptor::ContextRegister());
    }
}

pub unsafe fn MoveArgumentsForBuiltin_609_Register_Tagged_Smi_i32(
    masm: *mut BaselineAssembler,
    args: Register,
    args_3: Tagged_Smi,
    args_4: i32,
) {
    CheckArgs_da0b(masm, args, args_3, args_4);
    ArgumentSettingHelper_1fe9::Set(masm, args, args_3, args_4);
    if StaticCallInterfaceDescriptor_a0fa::HasContextParameter() {
        BaselineAssembler::LoadContext(masm, CallInterfaceDescriptor::ContextRegister());
    }
}

pub unsafe fn MoveArgumentsForBuiltin_560_Register_Register_i32(
    masm: *mut BaselineAssembler,
    args: crate::src::interpreter::bytecode_register::Register,
    args_3: Register,
    args_4: i32,
) {
    CheckArgs_62bf(masm, args, args_3, args_4);
    ArgumentSettingHelper_8b12::Set(masm, args, args_3, args_4);
    if StaticCallInterfaceDescriptor_a0fa::HasContextParameter() {
        BaselineAssembler::LoadContext(masm, CallInterfaceDescriptor::ContextRegister());
    }
}

pub unsafe fn MoveArgumentsForBuiltin_561_Register_Tagged_Smi_i32(
    masm: *mut BaselineAssembler,
    args: Register,
    args_3: Tagged_Smi,
    args_4: i32,
) {
    CheckArgs_da0b(masm, args, args_3, args_4);
    ArgumentSettingHelper_1fe9::Set(masm, args, args_3, args_4);
    if StaticCallInterfaceDescriptor_a0fa::HasContextParameter() {
        BaselineAssembler::LoadContext(masm, CallInterfaceDescriptor::ContextRegister());
    }
}

pub unsafe fn MoveArgumentsForBuiltin_561_Register_Register_i32(
    masm: *mut BaselineAssembler,
    args: crate::src::interpreter::bytecode_register::Register,
    args_3: Register,
    args_4: i32,
) {
    CheckArgs_62bf(masm, args, args_3, args_4);
    ArgumentSettingHelper_8b12::Set(masm, args, args_3, args_4);
    if StaticCallInterfaceDescriptor_a0fa::HasContextParameter() {
        BaselineAssembler::LoadContext(masm, CallInterfaceDescriptor::ContextRegister());
    }
}

pub unsafe fn MoveArgumentsForBuiltin_563_Register_Tagged_Smi_i32(
    masm: *mut BaselineAssembler,
    args: Register,
    args_3: Tagged_Smi,
    args_4: i32,
) {
    CheckArgs_da0b(masm, args, args_3, args_4);
    ArgumentSettingHelper_1fe9::Set(masm, args, args_3, args_4);
    if StaticCallInterfaceDescriptor_a0fa::HasContextParameter() {
        BaselineAssembler::LoadContext(masm, CallInterfaceDescriptor::ContextRegister());
    }
}

pub unsafe fn MoveArgumentsForBuiltin_563_Register_Register_i32(
    masm: *mut BaselineAssembler,
    args: crate::src::interpreter::bytecode_register::Register,
    args_3: Register,
    args_4: i32,
) {
    CheckArgs_62bf(masm, args, args_3, args_4);
    ArgumentSettingHelper_8b12::Set(masm, args, args_3, args_4);
    if StaticCallInterfaceDescriptor_a0fa::HasContextParameter() {
        BaselineAssembler::LoadContext(masm, CallInterfaceDescriptor::ContextRegister());
    }
}

pub unsafe fn MoveArgumentsForBuiltin_562_Register_Tagged_Smi_i32(
    masm: *mut BaselineAssembler,
    args: Register,
    args_3: Tagged_Smi,
    args_4: i32,
) {
    CheckArgs_da0b(masm, args, args_3, args_4);
    ArgumentSettingHelper_1fe9::Set(masm, args, args_3, args_4);
    if StaticCallInterfaceDescriptor_a0fa::HasContextParameter() {
        BaselineAssembler::LoadContext(masm, CallInterfaceDescriptor::ContextRegister());
    }
}

pub unsafe fn MoveArgumentsForBuiltin_562_Register_Register_i32(
    masm: *mut BaselineAssembler,
    args: crate::src::interpreter::bytecode_register::Register,
    args_3: Register,
    args_4: i32,
) {
    CheckArgs_62bf(masm, args, args_3, args_4);
    ArgumentSettingHelper_8b12::Set(masm, args, args_3, args_4);
    if StaticCallInterfaceDescriptor_a0fa::HasContextParameter() {
        BaselineAssembler::LoadContext(masm, CallInterfaceDescriptor::ContextRegister());
    }
}

pub unsafe fn MoveArgumentsForBuiltin_416_Register_i32_i32_i32(
    masm: *mut BaselineAssembler,
    args: Register,
    args_3: i32,
    args_4: i32,
    args_5: i32,
) {
    CheckArgs_10a1(masm, args, args_3, args_4, args_5);
    ArgumentSettingHelper_378e::Set(masm, args, args_3, args_4, args_5);
    if StaticCallInterfaceDescriptor_0c3f::HasContextParameter() {
        BaselineAssembler::LoadContext(masm, CallInterfaceDescriptor::ContextRegister());
    }
}

pub unsafe fn MoveArgumentsForBuiltin_1085_Register(masm: *mut BaselineAssembler, args: Register) {
    CheckArgs_a7d3(masm, args);
    ArgumentSettingHelper_ToBooleanDescriptor_0_1_Register::Set(masm, args);
    if StaticCallInterfaceDescriptor_ToBooleanDescriptor::HasContextParameter() {
        BaselineAssembler::LoadContext(masm, CallInterfaceDescriptor::ContextRegister());
    }
}

pub unsafe fn MoveArgumentsForBuiltin_1086_Register(masm: *mut BaselineAssembler, args: Register) {
    CheckArgs_bf19(masm, args);
    ArgumentSettingHelper_6ad6::Set(masm, args);
    if StaticCallInterfaceDescriptor_ca09::HasContextParameter() {
        BaselineAssembler::LoadContext(masm, CallInterfaceDescriptor::ContextRegister());
    }
}

pub unsafe fn MoveArgumentsForBuiltin_1088_Register(masm: *mut BaselineAssembler, args: Register) {
    CheckArgs_ToNameDescriptor_fd28(masm, args);
    ArgumentSettingHelper_ToNameDescriptor_0_1_Register::Set(masm, args);
    if StaticCallInterfaceDescriptor_ToNameDescriptor::HasContextParameter() {
        BaselineAssembler::LoadContext(masm, CallInterfaceDescriptor::ContextRegister());
    }
}

pub unsafe fn MoveArgumentsForBuiltin_142_Register_u32(masm: *mut BaselineAssembler, args: Register, args_3: u32) {
    CheckArgs_af4b(masm, args, args_3);
    ArgumentSettingHelper_b47f::Set(masm, args, args_3);
    if StaticCallInterfaceDescriptor_73c3::HasContextParameter() {
        BaselineAssembler::LoadContext(masm, CallInterfaceDescriptor::ContextRegister());
    }
}

pub unsafe fn MoveArgumentsForBuiltin_143_Register_u32(masm: *mut BaselineAssembler, args: Register, args_3: u32) {
    CheckArgs_af4b(masm, args, args_3);
    ArgumentSettingHelper_b47f::Set(masm, args, args_3);
    if StaticCallInterfaceDescriptor_73c3::HasContextParameter() {
        BaselineAssembler::LoadContext(masm, CallInterfaceDescriptor::ContextRegister());
    }
}

pub unsafe fn MoveArgumentsForBuiltin_1089_Register(masm: *mut BaselineAssembler, args: Register) {
    CheckArgs_cbc8(masm, args);
    ArgumentSettingHelper_ToObjectDescriptor_0_1_Register::Set(masm, args);
    if StaticCallInterfaceDescriptor_ToObjectDescriptor::HasContextParameter() {
        BaselineAssembler::LoadContext(masm, CallInterfaceDescriptor::ContextRegister());
    }
}

pub unsafe fn MoveArgumentsForBuiltin_1051_Register(masm: *mut BaselineAssembler, args: Register) {
    CheckArgs_d01c(masm, args);
    ArgumentSettingHelper_ToStringDescriptor_0_1_Register::Set(masm, args);
    if StaticCallInterfaceDescriptor_ToStringDescriptor::HasContextParameter() {
        BaselineAssembler::LoadContext(masm, CallInterfaceDescriptor::ContextRegister());
    }
}

pub unsafe fn MoveArgumentsForBuiltin_148_Register_u32(masm: *mut BaselineAssembler, args: Register, args_3: u32) {
    CheckArgs_a240(masm, args, args_3);
    ArgumentSettingHelper_3734::Set(masm, args, args_3);
    if StaticCallInterfaceDescriptor_UnaryOp_BaselineDescriptor::HasContextParameter() {
        BaselineAssembler::LoadContext(masm, CallInterfaceDescriptor::ContextRegister());
    }
}

pub unsafe fn BaselineAssemblerOptions(isolate: *mut Isolate) -> AssemblerOptions {
    let mut options = AssemblerOptions::Default_(isolate);
    options.builtin_call_jump_mode = if Isolate::is_short_builtin_calls_enabled(isolate) {
        builtin_call_jump_mode::kPCRelative
    } else {
        kFallbackBuiltinCallJumpModeForBaseline
    };
    options
}

pub const kAverageBytecodeToInstructionRatio: i32 = 7;

pub unsafe fn AllocateBuffer(bytecodes: DirectHandle_BytecodeArray) -> unique_ptr_AssemblerBuffer {
    let mut estimated_size = CheckedNumeric_i32::new();
    estimated_size = BaselineCompiler::EstimateInstructionSize(bytecodes.op_deref());
    let mut raw_estimated_size: i32 = 0;
    if !estimated_size.AssignIfValid_i32(&raw mut raw_estimated_size)
        || raw_estimated_size > AssemblerBase::kMaximalBufferSize
    {
        V8::FatalProcessOutOfMemory(
            std::ptr::null_mut::<Isolate>(),
            c"BaselineCompiler::AllocateBuffer".as_ptr(),
            V8_kNoOOMDetails.p(),
        );
    }
    let rounded_size = RoundUp_i32(raw_estimated_size, (4 * KB) as isize);
    if rounded_size > AssemblerBase::kMaximalBufferSize {
        V8::FatalProcessOutOfMemory(
            std::ptr::null_mut::<Isolate>(),
            c"BaselineCompiler::AllocateBuffer".as_ptr(),
            V8_kNoOOMDetails.p(),
        );
    }
    NewAssemblerBuffer(rounded_size)
}

impl BaselineCompiler {
    pub unsafe fn ctor(
        this: *mut Self,
        local_isolate: *mut LocalIsolate,
        shared_function_info: Handle_SharedFunctionInfo,
        bytecode: Handle_BytecodeArray,
    ) {
        (*this).local_isolate_ = local_isolate;
        (*this).stats_ = LocalIsolate::runtime_call_stats(local_isolate);
        (*this).shared_function_info_ = shared_function_info;
        (*this).interpreter_data_ = Handle_HeapObject::new();
        (*this).bytecode_ = bytecode;
        Zone::ctor(&raw mut (*this).zone_, LocalIsolate::allocator(local_isolate), c"BaselineCompiler".as_ptr());
        MacroAssembler::internal_ctor_Isolate_ptr_variant_Zone_ptr_AccountingAllocato_79d6d(
            &raw mut (*this).masm_,
            LocalIsolate::GetMainThreadIsolateUnsafe(local_isolate),
            variant_Zone_ptr_AccountingAllocator_ptr::new_Zone_ptr_0_0_0_Zone_ptr_0_0(&raw mut (*this).zone_),
            BaselineAssemblerOptions(LocalIsolate::GetMainThreadIsolateUnsafe(local_isolate)),
            CodeObjectRequired::new(false),
            AllocateBuffer(DirectHandle_BytecodeArray::new_BytecodeArray(bytecode)),
        );
        (*this).basm_ = BaselineAssembler::new(&raw mut (*this).masm_);
        BytecodeArrayIterator::ctor(&raw mut (*this).iterator_, (*this).bytecode_, 0);
        (*this).bytecode_offset_table_builder_ = BytecodeOffsetTableBuilder::new();
        (*this).allow_sparkplug_plus_ =
            (*v8_flags.p()).sparkplug_plus.to_bool() && LocalIsolate::is_short_builtin_calls_enabled(local_isolate);
        (*this).labels_ = Zone::AllocateArray_Label_Label_array(
            &raw mut (*this).zone_,
            BytecodeArray::length((*this).bytecode_.op_arrow().op_arrow()) as usize,
        );
        BitVector::ctor_i32(
            &raw mut (*this).label_tags_,
            2i32.wrapping_mul(BytecodeArray::length((*this).bytecode_.op_arrow().op_arrow())),
            &raw mut (*this).zone_,
        );
        // Empirically determined expected size of the offset table at the 95th %ile,
        // based on the size of the bytecode, to be:
        //
        //   16 + (bytecode size) / 4
        BytecodeOffsetTableBuilder::Reserve(
            &raw mut (*this).bytecode_offset_table_builder_,
            bit_ceil_usize(16i32.wrapping_add(
                HeapObject::Size(&raw const (*(*this).bytecode_.op_arrow().op_arrow()).base.base.base) / 4,
            ) as usize),
        );
    }

    pub unsafe fn GenerateCode(this: *mut Self) {
        {
            // Mark exception handlers as valid indirect jump targets. This is required
            // when CFI is enabled, to allow indirect jumps into baseline code.
            let mut table = rt::room!(HandlerTable);
            HandlerTable::ctor_Tagged_BytecodeArray(&raw mut table, (*this).bytecode_.op_deref());
            let mut i: u32 = 0;
            while i < HandlerTable::NumberOfRangeEntries(&raw const table) {
                Self::MarkIndirectJumpTarget(this, HandlerTable::GetRangeHandler(&raw const table, i));
                i = i.wrapping_add(1);
            }
            while !BytecodeArrayIterator::done(&raw const (*this).iterator_) {
                Self::PreVisitSingleBytecode(this);
                BytecodeArrayIterator::Advance(&raw mut (*this).iterator_);
            }
            BytecodeArrayIterator::Reset(&raw mut (*this).iterator_);
        }
        (*this).basm_.CodeEntry();
        Self::Prologue(this);
        Self::AddPosition(this);
        while !BytecodeArrayIterator::done(&raw const (*this).iterator_) {
            Self::VisitSingleBytecode(this);
            Self::AddPosition(this);
            BytecodeArrayIterator::Advance(&raw mut (*this).iterator_);
        }
    }

    pub unsafe fn Build(this: *mut Self) -> MaybeHandle_Code {
        let mut desc = CodeDesc::new();
        BaselineAssembler::GetCode(&raw mut (*this).basm_, (*this).local_isolate_, &raw mut desc);
        // Allocate the bytecode offset table.
        let bytecode_offset_table = BytecodeOffsetTableBuilder::ToBytecodeOffsetTable_LocalIsolate(
            &raw mut (*this).bytecode_offset_table_builder_,
            (*this).local_isolate_,
        );
        let mut code_builder = rt::room!(Factory_CodeBuilder);
        Factory_CodeBuilder::ctor_LocalIsolate_ptr(
            &raw mut code_builder,
            (*this).local_isolate_,
            &raw const desc,
            code_kind::BASELINE,
        );
        Factory_CodeBuilder::set_bytecode_offset_table(&raw mut code_builder, bytecode_offset_table);
        if SharedFunctionInfo::HasInterpreterData(
            (*this).shared_function_info_.op_arrow().op_arrow(),
            IsolateForSandbox::new_LocalIsolate((*this).local_isolate_),
        ) {
            // The SFI lives inside the sandbox and may have been mutated between the
            // main-thread snapshot of |bytecode_| and this background-thread re-read.
            // Refuse to bake a foreign InterpreterData (whose bytecode_array() does
            // not match the snapshot) into the trusted Code object.
            let interpreter_data = Handle_InterpreterData::new_Tagged_InterpreterData_LocalIsolate_ptr(
                SharedFunctionInfo::interpreter_data(
                    (*this).shared_function_info_.op_arrow().op_arrow(),
                    IsolateForSandbox::new_LocalIsolate((*this).local_isolate_),
                ),
                (*this).local_isolate_,
            );
            let mut no_sandbox_access = optional_DisallowSandboxAccess::new();
            optional_DisallowSandboxAccess::__Cr_emplace_i8_array_ref_0_i8_array_ref_467_946bd(
                &raw mut no_sandbox_access,
                c"No sandbox access during SBXCHECK".as_ptr() as *const [i8; 34],
            );
            let _cmp = CmpEQImpl_fae9(
                InterpreterData::bytecode_array(interpreter_data.op_arrow().op_arrow()),
                (*this).bytecode_.op_deref(),
            );
            rt::check!(_cmp, V8_Fatal, c"interpreter_data->bytecode_array() == *bytecode_");
            Factory_CodeBuilder::set_interpreter_data(
                &raw mut code_builder,
                Handle_30dd::new_InterpreterData(interpreter_data),
            );
        } else {
            Factory_CodeBuilder::set_interpreter_data(
                &raw mut code_builder,
                Handle_30dd::new_BytecodeArray((*this).bytecode_),
            );
        }
        Factory_CodeBuilder::set_parameter_count(
            &raw mut code_builder,
            BytecodeArray::parameter_count((*this).bytecode_.op_arrow().op_arrow()),
        );
        Factory_CodeBuilder::TryBuild(&raw mut code_builder)
    }

    pub unsafe fn EstimateInstructionSize(bytecode: Tagged_BytecodeArray) -> CheckedNumeric_i32 {
        op_mul_CheckedNumeric_i32_i32(
            CheckedNumeric_i32::new_i32(BytecodeArray::length(bytecode.op_arrow())),
            kAverageBytecodeToInstructionRatio,
        )
    }

    pub unsafe fn RegisterOperand(
        this: *mut Self,
        operand_index: i32,
    ) -> crate::src::interpreter::bytecode_register::Register {
        BytecodeArrayIterator::GetRegisterOperand(Self::iterator(this), operand_index)
    }

    pub unsafe fn LoadRegister(this: *mut Self, output: Register, operand_index: i32) {
        BaselineAssembler::LoadRegister(&raw mut (*this).basm_, output, Self::RegisterOperand(this, operand_index));
    }

    pub unsafe fn StoreRegister(this: *mut Self, operand_index: i32, value: Register) {
        BaselineAssembler::baseline_Move_Register_Register_98329(
            &raw mut (*this).basm_,
            Self::RegisterOperand(this, operand_index),
            value,
        );
    }

    pub unsafe fn StoreRegisterPair(this: *mut Self, operand_index: i32, val0: Register, val1: Register) {
        let mut reg0 = crate::src::interpreter::bytecode_register::Register::new(
            crate::src::interpreter::bytecode_register::Register::kInvalidIndex,
        );
        let mut reg1 = crate::src::interpreter::bytecode_register::Register::new(
            crate::src::interpreter::bytecode_register::Register::kInvalidIndex,
        );
        let mut t_2: pair_Register_Register =
            BytecodeArrayIterator::GetRegisterPairOperand(Self::iterator(this), operand_index);
        __Cr_tuple_Register_ref_Register_ref_bc214::op_assign_Register_Register_0(
            &mut tie_Register_Register(&raw mut reg0, &raw mut reg1),
            &raw mut t_2,
        );
        BaselineAssembler::StoreRegister(&raw mut (*this).basm_, reg0, val0);
        BaselineAssembler::StoreRegister(&raw mut (*this).basm_, reg1, val1);
    }

    pub unsafe fn Constant_HeapObject(this: *mut Self, operand_index: i32) -> Handle_HeapObject {
        Cast_HeapObject_Object_Handle(
            BytecodeArrayIterator::GetConstantForOperand_LocalIsolate_ptr(
                Self::iterator(this),
                operand_index,
                (*this).local_isolate_,
            ),
            SourceLocation::CurrentIfDebug(),
        )
    }

    pub unsafe fn Constant_Name(this: *mut Self, operand_index: i32) -> Handle_Name {
        Cast_Name_Object_Handle(
            BytecodeArrayIterator::GetConstantForOperand_LocalIsolate_ptr(
                Self::iterator(this),
                operand_index,
                (*this).local_isolate_,
            ),
            SourceLocation::CurrentIfDebug(),
        )
    }

    pub unsafe fn Constant_ObjectBoilerplateDescription(
        this: *mut Self,
        operand_index: i32,
    ) -> Handle_ObjectBoilerplateDescription {
        Cast_c983(
            BytecodeArrayIterator::GetConstantForOperand_LocalIsolate_ptr(
                Self::iterator(this),
                operand_index,
                (*this).local_isolate_,
            ),
            SourceLocation::CurrentIfDebug(),
        )
    }

    pub unsafe fn Constant_ScopeInfo(this: *mut Self, operand_index: i32) -> Handle_ScopeInfo {
        Cast_ScopeInfo_Object_Handle(
            BytecodeArrayIterator::GetConstantForOperand_LocalIsolate_ptr(
                Self::iterator(this),
                operand_index,
                (*this).local_isolate_,
            ),
            SourceLocation::CurrentIfDebug(),
        )
    }

    pub unsafe fn Constant_SharedFunctionInfo(this: *mut Self, operand_index: i32) -> Handle_SharedFunctionInfo {
        Cast_SharedFunctionInfo_Object_Handle(
            BytecodeArrayIterator::GetConstantForOperand_LocalIsolate_ptr(
                Self::iterator(this),
                operand_index,
                (*this).local_isolate_,
            ),
            SourceLocation::CurrentIfDebug(),
        )
    }

    pub unsafe fn ConstantSmi(this: *mut Self, operand_index: i32) -> Tagged_Smi {
        BytecodeArrayIterator::GetConstantAtIndexAsSmi(Self::iterator(this), operand_index)
    }

    pub unsafe fn LoadConstant_HeapObject(this: *mut Self, output: Register, operand_index: i32) {
        BaselineAssembler::Move_Handle_HeapObject(
            &raw mut (*this).basm_,
            output,
            Self::Constant_HeapObject(this, operand_index),
        );
    }

    pub unsafe fn Uint(this: *mut Self, operand_index: i32) -> u32 {
        BytecodeArrayIterator::GetUnsignedImmediateOperand(Self::iterator(this), operand_index)
    }

    pub unsafe fn Int(this: *mut Self, operand_index: i32) -> i32 {
        BytecodeArrayIterator::GetImmediateOperand(Self::iterator(this), operand_index)
    }

    pub unsafe fn ConstantPoolIndex(this: *mut Self, operand_index: i32) -> u32 {
        BytecodeArrayIterator::GetConstantPoolIndexOperand(Self::iterator(this), operand_index)
    }

    pub unsafe fn FeedbackSlot(this: *mut Self, operand_index: i32) -> u32 {
        BytecodeArrayIterator::GetFeedbackSlotOperand(Self::iterator(this), operand_index)
    }

    pub unsafe fn ContextSlot(this: *mut Self, operand_index: i32) -> u32 {
        BytecodeArrayIterator::GetContextSlotOperand(Self::iterator(this), operand_index)
    }

    pub unsafe fn CoverageSlot(this: *mut Self, operand_index: i32) -> u32 {
        BytecodeArrayIterator::GetCoverageSlotOperand(Self::iterator(this), operand_index)
    }

    pub unsafe fn Flag8(this: *mut Self, operand_index: i32) -> u32 {
        BytecodeArrayIterator::GetFlag8Operand(Self::iterator(this), operand_index)
    }

    pub unsafe fn Flag16(this: *mut Self, operand_index: i32) -> u32 {
        BytecodeArrayIterator::GetFlag16Operand(Self::iterator(this), operand_index)
    }

    pub unsafe fn EmbeddedFeedback(this: *mut Self, operand_index: i32) -> u8 {
        BytecodeArrayIterator::GetEmbeddedFeedback(Self::iterator(this), operand_index)
    }

    pub unsafe fn RegisterCount(this: *mut Self, operand_index: i32) -> u32 {
        BytecodeArrayIterator::GetRegisterCountOperand(Self::iterator(this), operand_index)
    }

    pub unsafe fn ConstantPoolIndexAsTagged(this: *mut Self, operand_index: i32) -> Tagged_TaggedIndex {
        TaggedIndex::FromIntptr(Self::ConstantPoolIndex(this, operand_index) as isize)
    }

    pub unsafe fn FeedbackSlotAsTagged(this: *mut Self, operand_index: i32) -> Tagged_TaggedIndex {
        TaggedIndex::FromIntptr(Self::FeedbackSlot(this, operand_index) as isize)
    }

    pub unsafe fn ContextSlotAsTagged(this: *mut Self, operand_index: i32) -> Tagged_TaggedIndex {
        TaggedIndex::FromIntptr(Self::ContextSlot(this, operand_index) as isize)
    }

    pub unsafe fn CoverageSlotAsTagged(this: *mut Self, operand_index: i32) -> Tagged_TaggedIndex {
        TaggedIndex::FromIntptr(Self::CoverageSlot(this, operand_index) as isize)
    }

    pub unsafe fn UintAsTagged(this: *mut Self, operand_index: i32) -> Tagged_TaggedIndex {
        TaggedIndex::FromIntptr(Self::Uint(this, operand_index) as isize)
    }

    pub unsafe fn ConstantPoolIndexAsSmi(this: *mut Self, operand_index: i32) -> Tagged_Smi {
        Smi::FromInt(Self::ConstantPoolIndex(this, operand_index) as i32)
    }

    pub unsafe fn FeedbackSlotAsSmi(this: *mut Self, operand_index: i32) -> Tagged_Smi {
        Smi::FromInt(Self::FeedbackSlot(this, operand_index) as i32)
    }

    pub unsafe fn ContextSlotAsSmi(this: *mut Self, operand_index: i32) -> Tagged_Smi {
        Smi::FromInt(Self::ContextSlot(this, operand_index) as i32)
    }

    pub unsafe fn CoverageSlotAsSmi(this: *mut Self, operand_index: i32) -> Tagged_Smi {
        Smi::FromInt(Self::CoverageSlot(this, operand_index) as i32)
    }

    pub unsafe fn AbortReasonAsSmi(this: *mut Self, operand_index: i32) -> Tagged_Smi {
        Smi::FromEnum_AbortReason(BytecodeArrayIterator::GetAbortReasonOperand(Self::iterator(this), operand_index))
    }

    pub unsafe fn IntAsSmi(this: *mut Self, operand_index: i32) -> Tagged_Smi {
        Smi::FromInt(Self::Int(this, operand_index))
    }

    pub unsafe fn UintAsSmi(this: *mut Self, operand_index: i32) -> Tagged_Smi {
        Smi::FromInt(Self::Uint(this, operand_index) as i32)
    }

    pub unsafe fn Flag8AsSmi(this: *mut Self, operand_index: i32) -> Tagged_Smi {
        Smi::FromInt(Self::Flag8(this, operand_index) as i32)
    }

    pub unsafe fn Flag16AsSmi(this: *mut Self, operand_index: i32) -> Tagged_Smi {
        Smi::FromInt(Self::Flag16(this, operand_index) as i32)
    }

    pub unsafe fn FeedbackVector(this: *mut Self) -> Operand {
        BaselineAssembler::FeedbackVectorOperand(&raw mut (*this).basm_)
    }

    pub unsafe fn LoadFeedbackVector(this: *mut Self, output: Register) {
        BaselineAssembler::Move_Register_Operand(
            &raw mut (*this).basm_,
            output,
            BaselineAssembler::FeedbackVectorOperand(&raw mut (*this).basm_),
        );
    }

    pub unsafe fn LoadClosureFeedbackArray(this: *mut Self, output: Register) {
        Self::LoadFeedbackVector(this, output);
        BaselineAssembler::LoadTaggedField(
            &raw mut (*this).basm_,
            output,
            output,
            offset_of!(FeedbackVector, closure_feedback_cell_array_) as i32,
        );
    }

    pub unsafe fn SelectBooleanConstant(this: *mut Self, output: Register, jump_func: *mut __Cr_function_fn_be4d5) {
        let mut done = Label::new();
        let mut set_true = Label::new();
        __Cr_function_fn_be4d5::call(jump_func, &raw mut set_true, Label::kNear);
        BaselineAssembler::LoadRoot(&raw mut (*this).basm_, output, root_index::kFalseValue);
        BaselineAssembler::Jump(&raw mut (*this).basm_, &raw mut done, Label::kNear);
        BaselineAssembler::Bind(&raw mut (*this).basm_, &raw mut set_true);
        BaselineAssembler::LoadRoot(&raw mut (*this).basm_, output, root_index::kTrueValue);
        BaselineAssembler::Bind(&raw mut (*this).basm_, &raw mut done);
    }

    pub unsafe fn AddPosition(this: *mut Self) {
        BytecodeOffsetTableBuilder::AddPosition(
            &raw mut (*this).bytecode_offset_table_builder_,
            (*this).basm_.pc_offset() as usize,
        );
    }

    pub unsafe fn PreVisitSingleBytecode(this: *mut Self) {
        match BytecodeArrayIterator::current_bytecode(Self::iterator(this)) {
            bytecode::kJumpLoop => {
                Self::EnsureLabel(
                    this,
                    BytecodeArrayIterator::GetJumpTargetOffset(Self::iterator(this)),
                    StrongAlias_MarkAsIndirectJumpTargetTag_bool::new(true),
                );
            }
            _ => {}
        }
    }

    pub unsafe fn VisitSingleBytecode(this: *mut Self) {
        let offset = BytecodeArrayIterator::current_offset(Self::iterator(this));
        if Self::IsJumpTarget(this, offset) {
            BaselineAssembler::Bind(&raw mut (*this).basm_, (*this).labels_.offset(offset as isize));
        }
        // This is required when CFI is enabled.
        if Self::IsIndirectJumpTarget(this, offset) {
            BaselineAssembler::JumpTarget(&raw mut (*this).basm_);
        }
        Self::VerifyFrame(this);
        let bytecode = BytecodeArrayIterator::current_bytecode(Self::iterator(this));
        match bytecode {
            bytecode::kWide => {
                Self::VisitWide(this);
            }
            bytecode::kExtraWide => {
                Self::VisitExtraWide(this);
            }
            bytecode::kDebugBreakWide => {
                Self::VisitDebugBreakWide(this);
            }
            bytecode::kDebugBreakExtraWide => {
                Self::VisitDebugBreakExtraWide(this);
            }
            bytecode::kDebugBreak0 => {
                Self::VisitDebugBreak0(this);
            }
            bytecode::kDebugBreak1 => {
                Self::VisitDebugBreak1(this);
            }
            bytecode::kDebugBreak2 => {
                Self::VisitDebugBreak2(this);
            }
            bytecode::kDebugBreak3 => {
                Self::VisitDebugBreak3(this);
            }
            bytecode::kDebugBreak4 => {
                Self::VisitDebugBreak4(this);
            }
            bytecode::kDebugBreak5 => {
                Self::VisitDebugBreak5(this);
            }
            bytecode::kDebugBreak6 => {
                Self::VisitDebugBreak6(this);
            }
            bytecode::kLdar => {
                Self::VisitLdar(this);
            }
            bytecode::kLdaZero => {
                Self::VisitLdaZero(this);
            }
            bytecode::kLdaSmi => {
                Self::VisitLdaSmi(this);
            }
            bytecode::kLdaUndefined => {
                Self::VisitLdaUndefined(this);
            }
            bytecode::kLdaNull => {
                Self::VisitLdaNull(this);
            }
            bytecode::kLdaTheHole => {
                Self::VisitLdaTheHole(this);
            }
            bytecode::kLdaTdzHole => {
                Self::VisitLdaTdzHole(this);
            }
            bytecode::kLdaTrue => {
                Self::VisitLdaTrue(this);
            }
            bytecode::kLdaFalse => {
                Self::VisitLdaFalse(this);
            }
            bytecode::kLdaConstant => {
                Self::VisitLdaConstant(this);
            }
            bytecode::kLdaContextSlotNoCell => {
                Self::VisitLdaContextSlotNoCell(this);
            }
            bytecode::kLdaContextSlot => {
                Self::VisitLdaContextSlot(this);
            }
            bytecode::kLdaImmutableContextSlot => {
                Self::VisitLdaImmutableContextSlot(this);
            }
            bytecode::kLdaCurrentContextSlotNoCell => {
                Self::VisitLdaCurrentContextSlotNoCell(this);
            }
            bytecode::kLdaCurrentContextSlot => {
                Self::VisitLdaCurrentContextSlot(this);
            }
            bytecode::kLdaImmutableCurrentContextSlot => {
                Self::VisitLdaImmutableCurrentContextSlot(this);
            }
            bytecode::kStar => {
                Self::VisitStar(this);
            }
            bytecode::kMov => {
                Self::VisitMov(this);
            }
            bytecode::kPushContext => {
                Self::VisitPushContext(this);
            }
            bytecode::kPopContext => {
                Self::VisitPopContext(this);
            }
            bytecode::kTestReferenceEqual => {
                Self::VisitTestReferenceEqual(this);
            }
            bytecode::kTestUndetectable => {
                Self::VisitTestUndetectable(this);
            }
            bytecode::kTestNull => {
                Self::VisitTestNull(this);
            }
            bytecode::kTestUndefined => {
                Self::VisitTestUndefined(this);
            }
            bytecode::kTestTypeOf => {
                Self::VisitTestTypeOf(this);
            }
            bytecode::kLdaGlobal => {
                Self::VisitLdaGlobal(this);
            }
            bytecode::kLdaGlobalInsideTypeof => {
                Self::VisitLdaGlobalInsideTypeof(this);
            }
            bytecode::kStaGlobal => {
                Self::VisitStaGlobal(this);
            }
            bytecode::kStaContextSlotNoCell => {
                Self::VisitStaContextSlotNoCell(this);
            }
            bytecode::kStaCurrentContextSlotNoCell => {
                Self::VisitStaCurrentContextSlotNoCell(this);
            }
            bytecode::kStaContextSlot => {
                Self::VisitStaContextSlot(this);
            }
            bytecode::kStaCurrentContextSlot => {
                Self::VisitStaCurrentContextSlot(this);
            }
            bytecode::kLdaLookupSlot => {
                Self::VisitLdaLookupSlot(this);
            }
            bytecode::kLdaLookupContextSlotNoCell => {
                Self::VisitLdaLookupContextSlotNoCell(this);
            }
            bytecode::kLdaLookupContextSlot => {
                Self::VisitLdaLookupContextSlot(this);
            }
            bytecode::kLdaLookupGlobalSlot => {
                Self::VisitLdaLookupGlobalSlot(this);
            }
            bytecode::kLdaLookupSlotInsideTypeof => {
                Self::VisitLdaLookupSlotInsideTypeof(this);
            }
            bytecode::kLdaLookupContextSlotNoCellInsideTypeof => {
                Self::VisitLdaLookupContextSlotNoCellInsideTypeof(this);
            }
            bytecode::kLdaLookupContextSlotInsideTypeof => {
                Self::VisitLdaLookupContextSlotInsideTypeof(this);
            }
            bytecode::kLdaLookupGlobalSlotInsideTypeof => {
                Self::VisitLdaLookupGlobalSlotInsideTypeof(this);
            }
            bytecode::kStaLookupSlot => {
                Self::VisitStaLookupSlot(this);
            }
            bytecode::kGetNamedProperty => {
                Self::VisitGetNamedProperty(this);
            }
            bytecode::kGetNamedPropertyFromSuper => {
                Self::VisitGetNamedPropertyFromSuper(this);
            }
            bytecode::kGetKeyedProperty => {
                Self::VisitGetKeyedProperty(this);
            }
            bytecode::kGetEnumeratedKeyedProperty => {
                Self::VisitGetEnumeratedKeyedProperty(this);
            }
            bytecode::kGetPrivateField => {
                Self::VisitGetPrivateField(this);
            }
            bytecode::kLdaModuleVariable => {
                Self::VisitLdaModuleVariable(this);
            }
            bytecode::kStaModuleVariable => {
                Self::VisitStaModuleVariable(this);
            }
            bytecode::kSetNamedProperty => {
                Self::VisitSetNamedProperty(this);
            }
            bytecode::kDefineNamedOwnProperty => {
                Self::VisitDefineNamedOwnProperty(this);
            }
            bytecode::kDefineNamedOwnPropertyInLiteral => {
                Self::VisitDefineNamedOwnPropertyInLiteral(this);
            }
            bytecode::kSetKeyedProperty => {
                Self::VisitSetKeyedProperty(this);
            }
            bytecode::kDefineKeyedOwnProperty => {
                Self::VisitDefineKeyedOwnProperty(this);
            }
            bytecode::kStaInArrayLiteral => {
                Self::VisitStaInArrayLiteral(this);
            }
            bytecode::kDefineKeyedOwnPropertyInLiteral => {
                Self::VisitDefineKeyedOwnPropertyInLiteral(this);
            }
            bytecode::kSetPrototypeProperties => {
                Self::VisitSetPrototypeProperties(this);
            }
            bytecode::kSetPrivateField => {
                Self::VisitSetPrivateField(this);
            }
            bytecode::kAdd => {
                Self::VisitAdd(this);
            }
            bytecode::kSub => {
                Self::VisitSub(this);
            }
            bytecode::kMul => {
                Self::VisitMul(this);
            }
            bytecode::kDiv => {
                Self::VisitDiv(this);
            }
            bytecode::kMod => {
                Self::VisitMod(this);
            }
            bytecode::kExp => {
                Self::VisitExp(this);
            }
            bytecode::kBitwiseOr => {
                Self::VisitBitwiseOr(this);
            }
            bytecode::kBitwiseXor => {
                Self::VisitBitwiseXor(this);
            }
            bytecode::kBitwiseAnd => {
                Self::VisitBitwiseAnd(this);
            }
            bytecode::kShiftLeft => {
                Self::VisitShiftLeft(this);
            }
            bytecode::kShiftRight => {
                Self::VisitShiftRight(this);
            }
            bytecode::kShiftRightLogical => {
                Self::VisitShiftRightLogical(this);
            }
            bytecode::kAdd_StringConstant_Internalize => {
                Self::VisitAdd_StringConstant_Internalize(this);
            }
            bytecode::kAddSmi => {
                Self::VisitAddSmi(this);
            }
            bytecode::kSubSmi => {
                Self::VisitSubSmi(this);
            }
            bytecode::kMulSmi => {
                Self::VisitMulSmi(this);
            }
            bytecode::kDivSmi => {
                Self::VisitDivSmi(this);
            }
            bytecode::kModSmi => {
                Self::VisitModSmi(this);
            }
            bytecode::kExpSmi => {
                Self::VisitExpSmi(this);
            }
            bytecode::kBitwiseOrSmi => {
                Self::VisitBitwiseOrSmi(this);
            }
            bytecode::kBitwiseXorSmi => {
                Self::VisitBitwiseXorSmi(this);
            }
            bytecode::kBitwiseAndSmi => {
                Self::VisitBitwiseAndSmi(this);
            }
            bytecode::kShiftLeftSmi => {
                Self::VisitShiftLeftSmi(this);
            }
            bytecode::kShiftRightSmi => {
                Self::VisitShiftRightSmi(this);
            }
            bytecode::kShiftRightLogicalSmi => {
                Self::VisitShiftRightLogicalSmi(this);
            }
            bytecode::kInc => {
                Self::VisitInc(this);
            }
            bytecode::kDec => {
                Self::VisitDec(this);
            }
            bytecode::kNegate => {
                Self::VisitNegate(this);
            }
            bytecode::kBitwiseNot => {
                Self::VisitBitwiseNot(this);
            }
            bytecode::kToBooleanLogicalNot => {
                Self::VisitToBooleanLogicalNot(this);
            }
            bytecode::kLogicalNot => {
                Self::VisitLogicalNot(this);
            }
            bytecode::kTypeOf => {
                Self::VisitTypeOf(this);
            }
            bytecode::kDeletePropertyStrict => {
                Self::VisitDeletePropertyStrict(this);
            }
            bytecode::kDeletePropertySloppy => {
                Self::VisitDeletePropertySloppy(this);
            }
            bytecode::kGetSuperConstructor => {
                Self::VisitGetSuperConstructor(this);
            }
            bytecode::kFindNonDefaultConstructorOrConstruct => {
                Self::VisitFindNonDefaultConstructorOrConstruct(this);
            }
            bytecode::kCallAnyReceiver => {
                Self::VisitCallAnyReceiver(this);
            }
            bytecode::kCallProperty => {
                Self::VisitCallProperty(this);
            }
            bytecode::kCallProperty0 => {
                Self::VisitCallProperty0(this);
            }
            bytecode::kCallProperty1 => {
                Self::VisitCallProperty1(this);
            }
            bytecode::kCallProperty2 => {
                Self::VisitCallProperty2(this);
            }
            bytecode::kCallUndefinedReceiver => {
                Self::VisitCallUndefinedReceiver(this);
            }
            bytecode::kCallUndefinedReceiver0 => {
                Self::VisitCallUndefinedReceiver0(this);
            }
            bytecode::kCallUndefinedReceiver1 => {
                Self::VisitCallUndefinedReceiver1(this);
            }
            bytecode::kCallUndefinedReceiver2 => {
                Self::VisitCallUndefinedReceiver2(this);
            }
            bytecode::kCallWithSpread => {
                Self::VisitCallWithSpread(this);
            }
            bytecode::kCallRuntime => {
                Self::VisitCallRuntime(this);
            }
            bytecode::kCallRuntimeForPair => {
                Self::VisitCallRuntimeForPair(this);
            }
            bytecode::kCallJSRuntime => {
                Self::VisitCallJSRuntime(this);
            }
            bytecode::kInvokeIntrinsic => {
                Self::VisitInvokeIntrinsic(this);
            }
            bytecode::kConstruct => {
                Self::VisitConstruct(this);
            }
            bytecode::kConstructWithSpread => {
                Self::VisitConstructWithSpread(this);
            }
            bytecode::kConstructForwardAllArgs => {
                Self::VisitConstructForwardAllArgs(this);
            }
            bytecode::kTestEqual => {
                Self::VisitTestEqual(this);
            }
            bytecode::kTestEqualStrict => {
                Self::VisitTestEqualStrict(this);
            }
            bytecode::kTestLessThan => {
                Self::VisitTestLessThan(this);
            }
            bytecode::kTestGreaterThan => {
                Self::VisitTestGreaterThan(this);
            }
            bytecode::kTestLessThanOrEqual => {
                Self::VisitTestLessThanOrEqual(this);
            }
            bytecode::kTestGreaterThanOrEqual => {
                Self::VisitTestGreaterThanOrEqual(this);
            }
            bytecode::kTestInstanceOf => {
                Self::VisitTestInstanceOf(this);
            }
            bytecode::kTestIn => {
                Self::VisitTestIn(this);
            }
            bytecode::kToName => {
                Self::VisitToName(this);
            }
            bytecode::kToNumber => {
                Self::VisitToNumber(this);
            }
            bytecode::kToNumeric => {
                Self::VisitToNumeric(this);
            }
            bytecode::kToObject => {
                Self::VisitToObject(this);
            }
            bytecode::kToString => {
                Self::VisitToString(this);
            }
            bytecode::kToBoolean => {
                Self::VisitToBoolean(this);
            }
            bytecode::kCreateRegExpLiteral => {
                Self::VisitCreateRegExpLiteral(this);
            }
            bytecode::kCreateArrayLiteral => {
                Self::VisitCreateArrayLiteral(this);
            }
            bytecode::kCreateArrayFromIterable => {
                Self::VisitCreateArrayFromIterable(this);
            }
            bytecode::kCreateEmptyArrayLiteral => {
                Self::VisitCreateEmptyArrayLiteral(this);
            }
            bytecode::kCreateObjectLiteral => {
                Self::VisitCreateObjectLiteral(this);
            }
            bytecode::kCreateEmptyObjectLiteral => {
                Self::VisitCreateEmptyObjectLiteral(this);
            }
            bytecode::kCloneObject => {
                Self::VisitCloneObject(this);
            }
            bytecode::kGetTemplateObject => {
                Self::VisitGetTemplateObject(this);
            }
            bytecode::kCreateClosure => {
                Self::VisitCreateClosure(this);
            }
            bytecode::kCreateBlockContext => {
                Self::VisitCreateBlockContext(this);
            }
            bytecode::kCreateCatchContext => {
                Self::VisitCreateCatchContext(this);
            }
            bytecode::kCreateFunctionContext => {
                Self::VisitCreateFunctionContext(this);
            }
            bytecode::kCreateFunctionContextWithCells => {
                Self::VisitCreateFunctionContextWithCells(this);
            }
            bytecode::kCreateEvalContext => {
                Self::VisitCreateEvalContext(this);
            }
            bytecode::kCreateWithContext => {
                Self::VisitCreateWithContext(this);
            }
            bytecode::kCreateMappedArguments => {
                Self::VisitCreateMappedArguments(this);
            }
            bytecode::kCreateUnmappedArguments => {
                Self::VisitCreateUnmappedArguments(this);
            }
            bytecode::kCreateRestParameter => {
                Self::VisitCreateRestParameter(this);
            }
            bytecode::kJumpLoop => {
                Self::VisitJumpLoop(this);
            }
            bytecode::kJump => {
                Self::VisitJump(this);
            }
            bytecode::kJumpConstant => {
                Self::VisitJumpConstant(this);
            }
            bytecode::kJumpIfNullConstant => {
                Self::VisitJumpIfNullConstant(this);
            }
            bytecode::kJumpIfNotNullConstant => {
                Self::VisitJumpIfNotNullConstant(this);
            }
            bytecode::kJumpIfUndefinedConstant => {
                Self::VisitJumpIfUndefinedConstant(this);
            }
            bytecode::kJumpIfNotUndefinedConstant => {
                Self::VisitJumpIfNotUndefinedConstant(this);
            }
            bytecode::kJumpIfUndefinedOrNullConstant => {
                Self::VisitJumpIfUndefinedOrNullConstant(this);
            }
            bytecode::kJumpIfTrueConstant => {
                Self::VisitJumpIfTrueConstant(this);
            }
            bytecode::kJumpIfFalseConstant => {
                Self::VisitJumpIfFalseConstant(this);
            }
            bytecode::kJumpIfJSReceiverConstant => {
                Self::VisitJumpIfJSReceiverConstant(this);
            }
            bytecode::kJumpIfForInDoneConstant => {
                Self::VisitJumpIfForInDoneConstant(this);
            }
            bytecode::kJumpIfToBooleanTrueConstant => {
                Self::VisitJumpIfToBooleanTrueConstant(this);
            }
            bytecode::kJumpIfToBooleanFalseConstant => {
                Self::VisitJumpIfToBooleanFalseConstant(this);
            }
            bytecode::kJumpIfToBooleanTrue => {
                Self::VisitJumpIfToBooleanTrue(this);
            }
            bytecode::kJumpIfToBooleanFalse => {
                Self::VisitJumpIfToBooleanFalse(this);
            }
            bytecode::kJumpIfTrue => {
                Self::VisitJumpIfTrue(this);
            }
            bytecode::kJumpIfFalse => {
                Self::VisitJumpIfFalse(this);
            }
            bytecode::kJumpIfNull => {
                Self::VisitJumpIfNull(this);
            }
            bytecode::kJumpIfNotNull => {
                Self::VisitJumpIfNotNull(this);
            }
            bytecode::kJumpIfUndefined => {
                Self::VisitJumpIfUndefined(this);
            }
            bytecode::kJumpIfNotUndefined => {
                Self::VisitJumpIfNotUndefined(this);
            }
            bytecode::kJumpIfUndefinedOrNull => {
                Self::VisitJumpIfUndefinedOrNull(this);
            }
            bytecode::kJumpIfJSReceiver => {
                Self::VisitJumpIfJSReceiver(this);
            }
            bytecode::kJumpIfForInDone => {
                Self::VisitJumpIfForInDone(this);
            }
            bytecode::kSwitchOnSmiNoFeedback => {
                Self::VisitSwitchOnSmiNoFeedback(this);
            }
            bytecode::kForInEnumerate => {
                Self::VisitForInEnumerate(this);
            }
            bytecode::kForInPrepare => {
                Self::VisitForInPrepare(this);
            }
            bytecode::kForInNext => {
                Self::VisitForInNext(this);
            }
            bytecode::kForInStep => {
                Self::VisitForInStep(this);
            }
            bytecode::kForOfNext => {
                Self::VisitForOfNext(this);
            }
            bytecode::kSetPendingMessage => {
                Self::VisitSetPendingMessage(this);
            }
            bytecode::kThrow => {
                Self::VisitThrow(this);
            }
            bytecode::kReThrow => {
                Self::VisitReThrow(this);
            }
            bytecode::kReturn => {
                Self::VisitReturn(this);
            }
            bytecode::kThrowReferenceErrorIfTdzHole => {
                Self::VisitThrowReferenceErrorIfTdzHole(this);
            }
            bytecode::kThrowSuperNotCalledIfTdzHole => {
                Self::VisitThrowSuperNotCalledIfTdzHole(this);
            }
            bytecode::kThrowSuperAlreadyCalledIfNotTdzHole => {
                Self::VisitThrowSuperAlreadyCalledIfNotTdzHole(this);
            }
            bytecode::kThrowIfNotSuperConstructor => {
                Self::VisitThrowIfNotSuperConstructor(this);
            }
            bytecode::kSwitchOnGeneratorState => {
                Self::VisitSwitchOnGeneratorState(this);
            }
            bytecode::kSuspendGenerator => {
                Self::VisitSuspendGenerator(this);
            }
            bytecode::kResumeGenerator => {
                Self::VisitResumeGenerator(this);
            }
            bytecode::kGetIterator => {
                Self::VisitGetIterator(this);
            }
            bytecode::kArrayDestructure => {
                Self::VisitArrayDestructure(this);
            }
            bytecode::kDebugger => {
                Self::VisitDebugger(this);
            }
            bytecode::kIncBlockCounter => {
                Self::VisitIncBlockCounter(this);
            }
            bytecode::kAbort => {
                Self::VisitAbort(this);
            }
            bytecode::kStar15 => {
                Self::VisitStar15(this);
            }
            bytecode::kStar14 => {
                Self::VisitStar14(this);
            }
            bytecode::kStar13 => {
                Self::VisitStar13(this);
            }
            bytecode::kStar12 => {
                Self::VisitStar12(this);
            }
            bytecode::kStar11 => {
                Self::VisitStar11(this);
            }
            bytecode::kStar10 => {
                Self::VisitStar10(this);
            }
            bytecode::kStar9 => {
                Self::VisitStar9(this);
            }
            bytecode::kStar8 => {
                Self::VisitStar8(this);
            }
            bytecode::kStar7 => {
                Self::VisitStar7(this);
            }
            bytecode::kStar6 => {
                Self::VisitStar6(this);
            }
            bytecode::kStar5 => {
                Self::VisitStar5(this);
            }
            bytecode::kStar4 => {
                Self::VisitStar4(this);
            }
            bytecode::kStar3 => {
                Self::VisitStar3(this);
            }
            bytecode::kStar2 => {
                Self::VisitStar2(this);
            }
            bytecode::kStar1 => {
                Self::VisitStar1(this);
            }
            bytecode::kStar0 => {
                Self::VisitStar0(this);
            }
            bytecode::kIllegal => {
                Self::VisitIllegal(this);
            }
            _ => {}
        }
    }

    pub unsafe fn VerifyFrame(this: *mut Self) {
        if FlagValues::slow_debug_code.to_bool() {
            BaselineAssembler::RecordComment(&raw mut (*this).basm_, c" -- Verify frame size".as_ptr());
            Self::VerifyFrameSize(this);
            BaselineAssembler::RecordComment(&raw mut (*this).basm_, c" -- Verify feedback vector".as_ptr());
            {
                let mut temps = rt::room!(BaselineAssembler_ScratchRegisterScope);
                BaselineAssembler_ScratchRegisterScope::ctor(&raw mut temps, &raw mut (*this).basm_);
                let _temps = rt::guard(&raw mut temps);
                let scratch = BaselineAssembler_ScratchRegisterScope::AcquireScratch(&raw mut temps);
                BaselineAssembler::Move_Register_Operand(
                    &raw mut (*this).basm_,
                    scratch,
                    BaselineAssembler::FeedbackVectorOperand(&raw mut (*this).basm_),
                );
                let mut is_smi = Label::new();
                let mut is_ok = Label::new();
                BaselineAssembler::JumpIfSmi(&raw mut (*this).basm_, scratch, &raw mut is_smi, Label::kFar);
                BaselineAssembler::JumpIfObjectTypeFast(
                    &raw mut (*this).basm_,
                    kEqual,
                    scratch,
                    FEEDBACK_VECTOR_TYPE,
                    &raw mut is_ok,
                    Label::kFar,
                );
                BaselineAssembler::Bind(&raw mut (*this).basm_, &raw mut is_smi);
                MacroAssembler::Abort(
                    BaselineAssembler::masm(&raw mut (*this).basm_),
                    abort_reason::kExpectedFeedbackVector,
                );
                BaselineAssembler::Bind(&raw mut (*this).basm_, &raw mut is_ok);
            }
        }
    }

    pub unsafe fn UpdateInterruptBudgetAndJumpToLabel(
        this: *mut Self,
        weight: i32,
        label: *mut Label,
        skip_interrupt_label: *mut Label,
        stack_check_behavior: BaselineCompiler_StackCheckBehavior,
    ) {
        if weight != 0 {
            BaselineAssembler::AddToInterruptBudgetAndJumpIfNotExceeded(
                &raw mut (*this).basm_,
                weight,
                skip_interrupt_label,
            );
            Self::CallRuntime_Operand(
                this,
                if stack_check_behavior as i32 == Self::kEnableStackCheck as i32 {
                    Runtime::kBytecodeBudgetInterruptWithStackCheck_Sparkplug
                } else {
                    Runtime::kBytecodeBudgetInterrupt_Sparkplug
                },
                BaselineAssembler::FunctionOperand(&raw mut (*this).basm_),
            );
        }
        if !label.is_null() {
            BaselineAssembler::Jump(&raw mut (*this).basm_, label, Label::kFar);
        }
    }

    pub unsafe fn JumpIfRoot(this: *mut Self, root: RootIndex) {
        BaselineAssembler::JumpIfRoot(
            &raw mut (*this).basm_,
            kInterpreterAccumulatorRegister,
            root,
            Self::BuildForwardJumpLabel(this),
            Label::kFar,
        );
    }

    pub unsafe fn JumpIfNotRoot(this: *mut Self, root: RootIndex) {
        BaselineAssembler::JumpIfNotRoot(
            &raw mut (*this).basm_,
            kInterpreterAccumulatorRegister,
            root,
            Self::BuildForwardJumpLabel(this),
            Label::kFar,
        );
    }

    pub unsafe fn BuildForwardJumpLabel(this: *mut Self) -> *mut Label {
        let target_offset = BytecodeArrayIterator::GetJumpTargetOffset(Self::iterator(this));
        Self::EnsureLabel(this, target_offset, StrongAlias_MarkAsIndirectJumpTargetTag_bool::new(false))
    }

    pub unsafe fn CallBuiltin_608_Register_Tagged_Smi_i32(
        this: *mut Self,
        args: Register,
        args_2: Tagged_Smi,
        args_3: i32,
    ) {
        MoveArgumentsForBuiltin_608_Register_Tagged_Smi_i32(&raw mut (*this).basm_, args, args_2, args_3);
        BaselineAssembler::CallBuiltin(&raw mut (*this).basm_, 608);
    }

    pub unsafe fn CallBuiltin_554_Register_Register_i32(
        this: *mut Self,
        args: crate::src::interpreter::bytecode_register::Register,
        args_2: Register,
        args_3: i32,
    ) {
        MoveArgumentsForBuiltin_554_Register_Register_i32(&raw mut (*this).basm_, args, args_2, args_3);
        BaselineAssembler::CallBuiltin(&raw mut (*this).basm_, 554);
    }

    pub unsafe fn CallBuiltin_633_Register_Register_u32(
        this: *mut Self,
        args: crate::src::interpreter::bytecode_register::Register,
        args_2: Register,
        args_3: u32,
    ) {
        MoveArgumentsForBuiltin_633_Register_Register_u32(&raw mut (*this).basm_, args, args_2, args_3);
        BaselineAssembler::CallBuiltin(&raw mut (*this).basm_, 633);
    }

    pub unsafe fn CallBuiltin_555_Register_Tagged_Smi_i32(
        this: *mut Self,
        args: Register,
        args_2: Tagged_Smi,
        args_3: i32,
    ) {
        MoveArgumentsForBuiltin_555_Register_Tagged_Smi_i32(&raw mut (*this).basm_, args, args_2, args_3);
        BaselineAssembler::CallBuiltin(&raw mut (*this).basm_, 555);
    }

    pub unsafe fn CallBuiltin_555_Register_Register_i32(
        this: *mut Self,
        args: crate::src::interpreter::bytecode_register::Register,
        args_2: Register,
        args_3: i32,
    ) {
        MoveArgumentsForBuiltin_555_Register_Register_i32(&raw mut (*this).basm_, args, args_2, args_3);
        BaselineAssembler::CallBuiltin(&raw mut (*this).basm_, 555);
    }

    pub unsafe fn CallBuiltin_557_Register_Tagged_Smi_i32(
        this: *mut Self,
        args: Register,
        args_2: Tagged_Smi,
        args_3: i32,
    ) {
        MoveArgumentsForBuiltin_557_Register_Tagged_Smi_i32(&raw mut (*this).basm_, args, args_2, args_3);
        BaselineAssembler::CallBuiltin(&raw mut (*this).basm_, 557);
    }

    pub unsafe fn CallBuiltin_557_Register_Register_i32(
        this: *mut Self,
        args: crate::src::interpreter::bytecode_register::Register,
        args_2: Register,
        args_3: i32,
    ) {
        MoveArgumentsForBuiltin_557_Register_Register_i32(&raw mut (*this).basm_, args, args_2, args_3);
        BaselineAssembler::CallBuiltin(&raw mut (*this).basm_, 557);
    }

    pub unsafe fn CallBuiltin_635_Register_Register_u32(
        this: *mut Self,
        args: crate::src::interpreter::bytecode_register::Register,
        args_2: Register,
        args_3: u32,
    ) {
        MoveArgumentsForBuiltin_635_Register_Register_u32(&raw mut (*this).basm_, args, args_2, args_3);
        BaselineAssembler::CallBuiltin(&raw mut (*this).basm_, 635);
    }

    pub unsafe fn CallBuiltin_556_Register_Tagged_Smi_i32(
        this: *mut Self,
        args: Register,
        args_2: Tagged_Smi,
        args_3: i32,
    ) {
        MoveArgumentsForBuiltin_556_Register_Tagged_Smi_i32(&raw mut (*this).basm_, args, args_2, args_3);
        BaselineAssembler::CallBuiltin(&raw mut (*this).basm_, 556);
    }

    pub unsafe fn CallBuiltin_556_Register_Register_i32(
        this: *mut Self,
        args: crate::src::interpreter::bytecode_register::Register,
        args_2: Register,
        args_3: i32,
    ) {
        MoveArgumentsForBuiltin_556_Register_Register_i32(&raw mut (*this).basm_, args, args_2, args_3);
        BaselineAssembler::CallBuiltin(&raw mut (*this).basm_, 556);
    }

    pub unsafe fn CallBuiltin_558_Register_Tagged_Smi_i32(
        this: *mut Self,
        args: Register,
        args_2: Tagged_Smi,
        args_3: i32,
    ) {
        MoveArgumentsForBuiltin_558_Register_Tagged_Smi_i32(&raw mut (*this).basm_, args, args_2, args_3);
        BaselineAssembler::CallBuiltin(&raw mut (*this).basm_, 558);
    }

    pub unsafe fn CallBuiltin_558_Register_Register_i32(
        this: *mut Self,
        args: crate::src::interpreter::bytecode_register::Register,
        args_2: Register,
        args_3: i32,
    ) {
        MoveArgumentsForBuiltin_558_Register_Register_i32(&raw mut (*this).basm_, args, args_2, args_3);
        BaselineAssembler::CallBuiltin(&raw mut (*this).basm_, 558);
    }

    pub unsafe fn CallBuiltin_1146_Register_i32_Register(
        this: *mut Self,
        args: Register,
        args_2: i32,
        args_3: Register,
    ) {
        MoveArgumentsForBuiltin_1146_Register_i32_Register(&raw mut (*this).basm_, args, args_2, args_3);
        BaselineAssembler::CallBuiltin(&raw mut (*this).basm_, 1146);
    }

    pub unsafe fn CallBuiltin_275_RegisterList(this: *mut Self, args: RegisterList) {
        MoveArgumentsForBuiltin_275_RegisterList(&raw mut (*this).basm_, args);
        BaselineAssembler::CallBuiltin(&raw mut (*this).basm_, 275);
    }

    pub unsafe fn CallBuiltin_271_RegisterList(this: *mut Self, args: RegisterList) {
        MoveArgumentsForBuiltin_271_RegisterList(&raw mut (*this).basm_, args);
        BaselineAssembler::CallBuiltin(&raw mut (*this).basm_, 271);
    }

    pub unsafe fn CallBuiltin_272_RegisterList(this: *mut Self, args: RegisterList) {
        MoveArgumentsForBuiltin_272_RegisterList(&raw mut (*this).basm_, args);
        BaselineAssembler::CallBuiltin(&raw mut (*this).basm_, 272);
    }

    pub unsafe fn CallBuiltin_273_RegisterList(this: *mut Self, args: RegisterList) {
        MoveArgumentsForBuiltin_273_RegisterList(&raw mut (*this).basm_, args);
        BaselineAssembler::CallBuiltin(&raw mut (*this).basm_, 273);
    }

    pub unsafe fn CallBuiltin_887_RegisterList(this: *mut Self, args: RegisterList) {
        MoveArgumentsForBuiltin_887_RegisterList(&raw mut (*this).basm_, args);
        BaselineAssembler::CallBuiltin(&raw mut (*this).basm_, 887);
    }

    pub unsafe fn CallBuiltin_879_RegisterList(this: *mut Self, args: RegisterList) {
        MoveArgumentsForBuiltin_879_RegisterList(&raw mut (*this).basm_, args);
        BaselineAssembler::CallBuiltin(&raw mut (*this).basm_, 879);
    }

    pub unsafe fn CallBuiltin_878_RegisterList(this: *mut Self, args: RegisterList) {
        MoveArgumentsForBuiltin_878_RegisterList(&raw mut (*this).basm_, args);
        BaselineAssembler::CallBuiltin(&raw mut (*this).basm_, 878);
    }

    pub unsafe fn CallBuiltin_880_RegisterList(this: *mut Self, args: RegisterList) {
        MoveArgumentsForBuiltin_880_RegisterList(&raw mut (*this).basm_, args);
        BaselineAssembler::CallBuiltin(&raw mut (*this).basm_, 880);
    }

    pub unsafe fn CallBuiltin_99_Register_Register(this: *mut Self, args: Register, args_2: Register) {
        MoveArgumentsForBuiltin_99_Register_Register(&raw mut (*this).basm_, args, args_2);
        BaselineAssembler::CallBuiltin(&raw mut (*this).basm_, 99);
    }

    pub unsafe fn CallBuiltin_97_Register_e015(
        this: *mut Self,
        args: Register,
        args_2: Register,
        args_3: Register,
        args_4: i32,
        args_5: Register,
        args_6: Handle_BytecodeArray,
    ) {
        MoveArgumentsForBuiltin_97_Register_3700(&raw mut (*this).basm_, args, args_2, args_3, args_4, args_5, args_6);
        BaselineAssembler::CallBuiltin(&raw mut (*this).basm_, 97);
    }

    pub unsafe fn CallBuiltin_614_Register_Tagged_Smi_i32(
        this: *mut Self,
        args: Register,
        args_2: Tagged_Smi,
        args_3: i32,
    ) {
        MoveArgumentsForBuiltin_614_Register_Tagged_Smi_i32(&raw mut (*this).basm_, args, args_2, args_3);
        BaselineAssembler::CallBuiltin(&raw mut (*this).basm_, 614);
    }

    pub unsafe fn CallBuiltin_584_Register_Register_i32(
        this: *mut Self,
        args: crate::src::interpreter::bytecode_register::Register,
        args_2: Register,
        args_3: i32,
    ) {
        MoveArgumentsForBuiltin_584_Register_Register_i32(&raw mut (*this).basm_, args, args_2, args_3);
        BaselineAssembler::CallBuiltin(&raw mut (*this).basm_, 584);
    }

    pub unsafe fn CallBuiltin_585_Register_Tagged_Smi_i32(
        this: *mut Self,
        args: Register,
        args_2: Tagged_Smi,
        args_3: i32,
    ) {
        MoveArgumentsForBuiltin_585_Register_Tagged_Smi_i32(&raw mut (*this).basm_, args, args_2, args_3);
        BaselineAssembler::CallBuiltin(&raw mut (*this).basm_, 585);
    }

    pub unsafe fn CallBuiltin_585_Register_Register_i32(
        this: *mut Self,
        args: crate::src::interpreter::bytecode_register::Register,
        args_2: Register,
        args_3: i32,
    ) {
        MoveArgumentsForBuiltin_585_Register_Register_i32(&raw mut (*this).basm_, args, args_2, args_3);
        BaselineAssembler::CallBuiltin(&raw mut (*this).basm_, 585);
    }

    pub unsafe fn CallBuiltin_586_Register_Tagged_Smi_i32(
        this: *mut Self,
        args: Register,
        args_2: Tagged_Smi,
        args_3: i32,
    ) {
        MoveArgumentsForBuiltin_586_Register_Tagged_Smi_i32(&raw mut (*this).basm_, args, args_2, args_3);
        BaselineAssembler::CallBuiltin(&raw mut (*this).basm_, 586);
    }

    pub unsafe fn CallBuiltin_586_Register_Register_i32(
        this: *mut Self,
        args: crate::src::interpreter::bytecode_register::Register,
        args_2: Register,
        args_3: i32,
    ) {
        MoveArgumentsForBuiltin_586_Register_Register_i32(&raw mut (*this).basm_, args, args_2, args_3);
        BaselineAssembler::CallBuiltin(&raw mut (*this).basm_, 586);
    }

    pub unsafe fn CallBuiltin_681_Register_i32(this: *mut Self, args: Register, args_2: i32) {
        MoveArgumentsForBuiltin_681_Register_i32(&raw mut (*this).basm_, args, args_2);
        BaselineAssembler::CallBuiltin(&raw mut (*this).basm_, 681);
    }

    pub unsafe fn CallBuiltin_682_Register_i32(this: *mut Self, args: Register, args_2: i32) {
        MoveArgumentsForBuiltin_682_Register_i32(&raw mut (*this).basm_, args, args_2);
        BaselineAssembler::CallBuiltin(&raw mut (*this).basm_, 682);
    }

    pub unsafe fn CallBuiltin_683_Register_i32(this: *mut Self, args: Register, args_2: i32) {
        MoveArgumentsForBuiltin_683_Register_i32(&raw mut (*this).basm_, args, args_2);
        BaselineAssembler::CallBuiltin(&raw mut (*this).basm_, 683);
    }

    pub unsafe fn CallBuiltin_615_Register_Tagged_Smi_i32(
        this: *mut Self,
        args: Register,
        args_2: Tagged_Smi,
        args_3: i32,
    ) {
        MoveArgumentsForBuiltin_615_Register_Tagged_Smi_i32(&raw mut (*this).basm_, args, args_2, args_3);
        BaselineAssembler::CallBuiltin(&raw mut (*this).basm_, 615);
    }

    pub unsafe fn CallBuiltin_588_Register_Register_i32(
        this: *mut Self,
        args: crate::src::interpreter::bytecode_register::Register,
        args_2: Register,
        args_3: i32,
    ) {
        MoveArgumentsForBuiltin_588_Register_Register_i32(&raw mut (*this).basm_, args, args_2, args_3);
        BaselineAssembler::CallBuiltin(&raw mut (*this).basm_, 588);
    }

    pub unsafe fn CallBuiltin_589_Register_Tagged_Smi_i32(
        this: *mut Self,
        args: Register,
        args_2: Tagged_Smi,
        args_3: i32,
    ) {
        MoveArgumentsForBuiltin_589_Register_Tagged_Smi_i32(&raw mut (*this).basm_, args, args_2, args_3);
        BaselineAssembler::CallBuiltin(&raw mut (*this).basm_, 589);
    }

    pub unsafe fn CallBuiltin_589_Register_Register_i32(
        this: *mut Self,
        args: crate::src::interpreter::bytecode_register::Register,
        args_2: Register,
        args_3: i32,
    ) {
        MoveArgumentsForBuiltin_589_Register_Register_i32(&raw mut (*this).basm_, args, args_2, args_3);
        BaselineAssembler::CallBuiltin(&raw mut (*this).basm_, 589);
    }

    pub unsafe fn CallBuiltin_590_Register_Tagged_Smi_i32(
        this: *mut Self,
        args: Register,
        args_2: Tagged_Smi,
        args_3: i32,
    ) {
        MoveArgumentsForBuiltin_590_Register_Tagged_Smi_i32(&raw mut (*this).basm_, args, args_2, args_3);
        BaselineAssembler::CallBuiltin(&raw mut (*this).basm_, 590);
    }

    pub unsafe fn CallBuiltin_590_Register_Register_i32(
        this: *mut Self,
        args: crate::src::interpreter::bytecode_register::Register,
        args_2: Register,
        args_3: i32,
    ) {
        MoveArgumentsForBuiltin_590_Register_Register_i32(&raw mut (*this).basm_, args, args_2, args_3);
        BaselineAssembler::CallBuiltin(&raw mut (*this).basm_, 590);
    }

    pub unsafe fn CallBuiltin_616_Register_Tagged_Smi_i32(
        this: *mut Self,
        args: Register,
        args_2: Tagged_Smi,
        args_3: i32,
    ) {
        MoveArgumentsForBuiltin_616_Register_Tagged_Smi_i32(&raw mut (*this).basm_, args, args_2, args_3);
        BaselineAssembler::CallBuiltin(&raw mut (*this).basm_, 616);
    }

    pub unsafe fn CallBuiltin_592_Register_Register_i32(
        this: *mut Self,
        args: crate::src::interpreter::bytecode_register::Register,
        args_2: Register,
        args_3: i32,
    ) {
        MoveArgumentsForBuiltin_592_Register_Register_i32(&raw mut (*this).basm_, args, args_2, args_3);
        BaselineAssembler::CallBuiltin(&raw mut (*this).basm_, 592);
    }

    pub unsafe fn CallBuiltin_593_Register_Tagged_Smi_i32(
        this: *mut Self,
        args: Register,
        args_2: Tagged_Smi,
        args_3: i32,
    ) {
        MoveArgumentsForBuiltin_593_Register_Tagged_Smi_i32(&raw mut (*this).basm_, args, args_2, args_3);
        BaselineAssembler::CallBuiltin(&raw mut (*this).basm_, 593);
    }

    pub unsafe fn CallBuiltin_593_Register_Register_i32(
        this: *mut Self,
        args: crate::src::interpreter::bytecode_register::Register,
        args_2: Register,
        args_3: i32,
    ) {
        MoveArgumentsForBuiltin_593_Register_Register_i32(&raw mut (*this).basm_, args, args_2, args_3);
        BaselineAssembler::CallBuiltin(&raw mut (*this).basm_, 593);
    }

    pub unsafe fn CallBuiltin_594_Register_Tagged_Smi_i32(
        this: *mut Self,
        args: Register,
        args_2: Tagged_Smi,
        args_3: i32,
    ) {
        MoveArgumentsForBuiltin_594_Register_Tagged_Smi_i32(&raw mut (*this).basm_, args, args_2, args_3);
        BaselineAssembler::CallBuiltin(&raw mut (*this).basm_, 594);
    }

    pub unsafe fn CallBuiltin_594_Register_Register_i32(
        this: *mut Self,
        args: crate::src::interpreter::bytecode_register::Register,
        args_2: Register,
        args_3: i32,
    ) {
        MoveArgumentsForBuiltin_594_Register_Register_i32(&raw mut (*this).basm_, args, args_2, args_3);
        BaselineAssembler::CallBuiltin(&raw mut (*this).basm_, 594);
    }

    pub unsafe fn CallBuiltin_35_Register_u32_1491(
        this: *mut Self,
        args: crate::src::interpreter::bytecode_register::Register,
        args_2: u32,
        args_3: crate::src::interpreter::bytecode_register::Register,
        args_4: u32,
        args_5: RegisterList,
    ) {
        MoveArgumentsForBuiltin_35_Register_u32_b349(&raw mut (*this).basm_, args, args_2, args_3, args_4, args_5);
        BaselineAssembler::CallBuiltin(&raw mut (*this).basm_, 35);
    }

    pub unsafe fn CallBuiltin_28_Register_u32_u32_RegisterList(
        this: *mut Self,
        args: crate::src::interpreter::bytecode_register::Register,
        args_2: u32,
        args_3: u32,
        args_4: RegisterList,
    ) {
        MoveArgumentsForBuiltin_28_Register_u32_u32_RegisterList(&raw mut (*this).basm_, args, args_2, args_3, args_4);
        BaselineAssembler::CallBuiltin(&raw mut (*this).basm_, 28);
    }

    pub unsafe fn CallBuiltin_27_Register_u32_RegisterList(
        this: *mut Self,
        args: crate::src::interpreter::bytecode_register::Register,
        args_2: u32,
        args_3: RegisterList,
    ) {
        MoveArgumentsForBuiltin_27_Register_u32_RegisterList(&raw mut (*this).basm_, args, args_2, args_3);
        BaselineAssembler::CallBuiltin(&raw mut (*this).basm_, 27);
    }

    pub unsafe fn CallBuiltin_26_Register_u32_9150(
        this: *mut Self,
        args: crate::src::interpreter::bytecode_register::Register,
        args_2: u32,
        args_3: u32,
        args_4: crate::src::interpreter::bytecode_register::Register,
        args_5: crate::src::interpreter::bytecode_register::Register,
        args_6: crate::src::interpreter::bytecode_register::Register,
    ) {
        MoveArgumentsForBuiltin_26_Register_u32_c331(
            &raw mut (*this).basm_,
            args,
            args_2,
            args_3,
            args_4,
            args_5,
            args_6,
        );
        BaselineAssembler::CallBuiltin(&raw mut (*this).basm_, 26);
    }

    pub unsafe fn CallBuiltin_26_Register_u32_7118(
        this: *mut Self,
        args: crate::src::interpreter::bytecode_register::Register,
        args_2: u32,
        args_3: u32,
        args_4: crate::src::interpreter::bytecode_register::Register,
        args_5: crate::src::interpreter::bytecode_register::Register,
    ) {
        MoveArgumentsForBuiltin_26_Register_u32_c7a3(&raw mut (*this).basm_, args, args_2, args_3, args_4, args_5);
        BaselineAssembler::CallBuiltin(&raw mut (*this).basm_, 26);
    }

    pub unsafe fn CallBuiltin_26_Register_u32_u32_Register(
        this: *mut Self,
        args: crate::src::interpreter::bytecode_register::Register,
        args_2: u32,
        args_3: u32,
        args_4: crate::src::interpreter::bytecode_register::Register,
    ) {
        MoveArgumentsForBuiltin_26_Register_u32_u32_Register(&raw mut (*this).basm_, args, args_2, args_3, args_4);
        BaselineAssembler::CallBuiltin(&raw mut (*this).basm_, 26);
    }

    pub unsafe fn CallBuiltin_26_Register_u32_u32_RegisterList(
        this: *mut Self,
        args: crate::src::interpreter::bytecode_register::Register,
        args_2: u32,
        args_3: u32,
        args_4: RegisterList,
    ) {
        MoveArgumentsForBuiltin_26_Register_u32_u32_RegisterList(&raw mut (*this).basm_, args, args_2, args_3, args_4);
        BaselineAssembler::CallBuiltin(&raw mut (*this).basm_, 26);
    }

    pub unsafe fn CallBuiltin_25_Register_u32_89d5(
        this: *mut Self,
        args: crate::src::interpreter::bytecode_register::Register,
        args_2: u32,
        args_3: crate::src::interpreter::bytecode_register::Register,
        args_4: crate::src::interpreter::bytecode_register::Register,
        args_5: crate::src::interpreter::bytecode_register::Register,
    ) {
        MoveArgumentsForBuiltin_25_Register_u32_1cdd(&raw mut (*this).basm_, args, args_2, args_3, args_4, args_5);
        BaselineAssembler::CallBuiltin(&raw mut (*this).basm_, 25);
    }

    pub unsafe fn CallBuiltin_25_Register_u32_13ea(
        this: *mut Self,
        args: crate::src::interpreter::bytecode_register::Register,
        args_2: u32,
        args_3: crate::src::interpreter::bytecode_register::Register,
        args_4: crate::src::interpreter::bytecode_register::Register,
    ) {
        MoveArgumentsForBuiltin_25_Register_u32_3c93(&raw mut (*this).basm_, args, args_2, args_3, args_4);
        BaselineAssembler::CallBuiltin(&raw mut (*this).basm_, 25);
    }

    pub unsafe fn CallBuiltin_25_Register_u32_Register(
        this: *mut Self,
        args: crate::src::interpreter::bytecode_register::Register,
        args_2: u32,
        args_3: crate::src::interpreter::bytecode_register::Register,
    ) {
        MoveArgumentsForBuiltin_25_Register_u32_Register(&raw mut (*this).basm_, args, args_2, args_3);
        BaselineAssembler::CallBuiltin(&raw mut (*this).basm_, 25);
    }

    pub unsafe fn CallBuiltin_25_Register_u32_RegisterList(
        this: *mut Self,
        args: crate::src::interpreter::bytecode_register::Register,
        args_2: u32,
        args_3: RegisterList,
    ) {
        MoveArgumentsForBuiltin_25_Register_u32_RegisterList(&raw mut (*this).basm_, args, args_2, args_3);
        BaselineAssembler::CallBuiltin(&raw mut (*this).basm_, 25);
    }

    pub unsafe fn CallBuiltin_20_Register_u32_6753(
        this: *mut Self,
        args: Register,
        args_2: u32,
        args_3: RootIndex,
        args_4: RegisterList,
    ) {
        MoveArgumentsForBuiltin_20_Register_u32_4792(&raw mut (*this).basm_, args, args_2, args_3, args_4);
        BaselineAssembler::CallBuiltin(&raw mut (*this).basm_, 20);
    }

    pub unsafe fn CallBuiltin_24_Register_u32_744b(
        this: *mut Self,
        args: crate::src::interpreter::bytecode_register::Register,
        args_2: u32,
        args_3: u32,
        args_4: RootIndex,
        args_5: crate::src::interpreter::bytecode_register::Register,
        args_6: crate::src::interpreter::bytecode_register::Register,
    ) {
        MoveArgumentsForBuiltin_24_Register_u32_4e62(
            &raw mut (*this).basm_,
            args,
            args_2,
            args_3,
            args_4,
            args_5,
            args_6,
        );
        BaselineAssembler::CallBuiltin(&raw mut (*this).basm_, 24);
    }

    pub unsafe fn CallBuiltin_24_Register_u32_65be(
        this: *mut Self,
        args: crate::src::interpreter::bytecode_register::Register,
        args_2: u32,
        args_3: u32,
        args_4: RootIndex,
        args_5: crate::src::interpreter::bytecode_register::Register,
    ) {
        MoveArgumentsForBuiltin_24_Register_u32_092e(&raw mut (*this).basm_, args, args_2, args_3, args_4, args_5);
        BaselineAssembler::CallBuiltin(&raw mut (*this).basm_, 24);
    }

    pub unsafe fn CallBuiltin_24_Register_u32_c9a1(
        this: *mut Self,
        args: crate::src::interpreter::bytecode_register::Register,
        args_2: u32,
        args_3: u32,
        args_4: RootIndex,
        args_5: RegisterList,
    ) {
        MoveArgumentsForBuiltin_24_Register_u32_4d2a(&raw mut (*this).basm_, args, args_2, args_3, args_4, args_5);
        BaselineAssembler::CallBuiltin(&raw mut (*this).basm_, 24);
    }

    pub unsafe fn CallBuiltin_24_Register_u32_u32_RootIndex(
        this: *mut Self,
        args: crate::src::interpreter::bytecode_register::Register,
        args_2: u32,
        args_3: u32,
        args_4: RootIndex,
    ) {
        MoveArgumentsForBuiltin_24_Register_u32_u32_RootIndex(&raw mut (*this).basm_, args, args_2, args_3, args_4);
        BaselineAssembler::CallBuiltin(&raw mut (*this).basm_, 24);
    }

    pub unsafe fn CallBuiltin_23_Register_u32_6721(
        this: *mut Self,
        args: crate::src::interpreter::bytecode_register::Register,
        args_2: u32,
        args_3: RootIndex,
        args_4: crate::src::interpreter::bytecode_register::Register,
        args_5: crate::src::interpreter::bytecode_register::Register,
    ) {
        MoveArgumentsForBuiltin_23_Register_u32_f096(&raw mut (*this).basm_, args, args_2, args_3, args_4, args_5);
        BaselineAssembler::CallBuiltin(&raw mut (*this).basm_, 23);
    }

    pub unsafe fn CallBuiltin_23_Register_u32_0606(
        this: *mut Self,
        args: crate::src::interpreter::bytecode_register::Register,
        args_2: u32,
        args_3: RootIndex,
        args_4: crate::src::interpreter::bytecode_register::Register,
    ) {
        MoveArgumentsForBuiltin_23_Register_u32_3822(&raw mut (*this).basm_, args, args_2, args_3, args_4);
        BaselineAssembler::CallBuiltin(&raw mut (*this).basm_, 23);
    }

    pub unsafe fn CallBuiltin_23_Register_u32_0e7c(
        this: *mut Self,
        args: crate::src::interpreter::bytecode_register::Register,
        args_2: u32,
        args_3: RootIndex,
        args_4: RegisterList,
    ) {
        MoveArgumentsForBuiltin_23_Register_u32_f31e(&raw mut (*this).basm_, args, args_2, args_3, args_4);
        BaselineAssembler::CallBuiltin(&raw mut (*this).basm_, 23);
    }

    pub unsafe fn CallBuiltin_23_Register_u32_RootIndex(
        this: *mut Self,
        args: crate::src::interpreter::bytecode_register::Register,
        args_2: u32,
        args_3: RootIndex,
    ) {
        MoveArgumentsForBuiltin_23_Register_u32_RootIndex(&raw mut (*this).basm_, args, args_2, args_3);
        BaselineAssembler::CallBuiltin(&raw mut (*this).basm_, 23);
    }

    pub unsafe fn CallBuiltin_514_Register_5a06(
        this: *mut Self,
        args: crate::src::interpreter::bytecode_register::Register,
        args_2: Tagged_Smi,
        args_3: Tagged_TaggedIndex,
    ) {
        MoveArgumentsForBuiltin_514_Register_a5e4(&raw mut (*this).basm_, args, args_2, args_3);
        BaselineAssembler::CallBuiltin(&raw mut (*this).basm_, 514);
    }

    pub unsafe fn CallBuiltin_56_Register_5713(
        this: *mut Self,
        args: crate::src::interpreter::bytecode_register::Register,
        args_2: Register,
        args_3: Tagged_TaggedIndex,
    ) {
        MoveArgumentsForBuiltin_56_Register_25e2(&raw mut (*this).basm_, args, args_2, args_3);
        BaselineAssembler::CallBuiltin(&raw mut (*this).basm_, 56);
    }

    pub unsafe fn CallBuiltin_51_Register_1c90(
        this: *mut Self,
        args: crate::src::interpreter::bytecode_register::Register,
        args_2: Register,
        args_3: u32,
        args_4: crate::src::interpreter::bytecode_register::Register,
        args_5: Tagged_TaggedIndex,
        args_6: RootIndex,
        args_7: RegisterList,
    ) {
        MoveArgumentsForBuiltin_51_Register_1da7(
            &raw mut (*this).basm_,
            args,
            args_2,
            args_3,
            args_4,
            args_5,
            args_6,
            args_7,
        );
        BaselineAssembler::CallBuiltin(&raw mut (*this).basm_, 51);
    }

    pub unsafe fn CallBuiltin_59_Register_5dea(
        this: *mut Self,
        args: crate::src::interpreter::bytecode_register::Register,
        args_2: Register,
        args_3: u32,
        args_4: u32,
        args_5: RootIndex,
        args_6: RegisterList,
    ) {
        MoveArgumentsForBuiltin_59_Register_d058(&raw mut (*this).basm_, args, args_2, args_3, args_4, args_5, args_6);
        BaselineAssembler::CallBuiltin(&raw mut (*this).basm_, 59);
    }

    pub unsafe fn CallBuiltin_192_RegisterList(this: *mut Self, args: RegisterList) {
        MoveArgumentsForBuiltin_192_RegisterList(&raw mut (*this).basm_, args);
        BaselineAssembler::CallBuiltin(&raw mut (*this).basm_, 192);
    }

    pub unsafe fn CallBuiltin_197_Register_i32_Register(
        this: *mut Self,
        args: crate::src::interpreter::bytecode_register::Register,
        args_2: i32,
        args_3: Register,
    ) {
        MoveArgumentsForBuiltin_197_Register_i32_Register(&raw mut (*this).basm_, args, args_2, args_3);
        BaselineAssembler::CallBuiltin(&raw mut (*this).basm_, 197);
    }

    pub unsafe fn CallBuiltin_255_Operand_2cc6(
        this: *mut Self,
        args: Operand,
        args_2: Tagged_TaggedIndex,
        args_3: Handle_HeapObject,
        args_4: Tagged_Smi,
    ) {
        MoveArgumentsForBuiltin_255_Operand_fd19(&raw mut (*this).basm_, args, args_2, args_3, args_4);
        BaselineAssembler::CallBuiltin(&raw mut (*this).basm_, 255);
    }

    pub unsafe fn CallBuiltin_1133_Register(
        this: *mut Self,
        args: crate::src::interpreter::bytecode_register::Register,
    ) {
        MoveArgumentsForBuiltin_1133_Register(&raw mut (*this).basm_, args);
        BaselineAssembler::CallBuiltin(&raw mut (*this).basm_, 1133);
    }

    pub unsafe fn CallBuiltin_1071_Operand_Tagged_TaggedIndex(
        this: *mut Self,
        args: Operand,
        args_2: Tagged_TaggedIndex,
    ) {
        MoveArgumentsForBuiltin_1071_Operand_Tagged_TaggedIndex(&raw mut (*this).basm_, args, args_2);
        BaselineAssembler::CallBuiltin(&raw mut (*this).basm_, 1071);
    }

    pub unsafe fn CallBuiltin_1074(this: *mut Self) {
        MoveArgumentsForBuiltin_1074(&raw mut (*this).basm_);
        BaselineAssembler::CallBuiltin(&raw mut (*this).basm_, 1074);
    }

    pub unsafe fn CallBuiltin_410_RegisterList(this: *mut Self, args: RegisterList) {
        MoveArgumentsForBuiltin_410_RegisterList(&raw mut (*this).basm_, args);
        BaselineAssembler::CallBuiltin(&raw mut (*this).basm_, 410);
    }

    pub unsafe fn CallBuiltin_409_Register_RootIndex(
        this: *mut Self,
        args: crate::src::interpreter::bytecode_register::Register,
        args_2: RootIndex,
    ) {
        MoveArgumentsForBuiltin_409_Register_RootIndex(&raw mut (*this).basm_, args, args_2);
        BaselineAssembler::CallBuiltin(&raw mut (*this).basm_, 409);
    }

    pub unsafe fn CallBuiltin_409_RegisterList(this: *mut Self, args: RegisterList) {
        MoveArgumentsForBuiltin_409_RegisterList(&raw mut (*this).basm_, args);
        BaselineAssembler::CallBuiltin(&raw mut (*this).basm_, 409);
    }

    pub unsafe fn CallBuiltin_256_Operand_8fe9(
        this: *mut Self,
        args: Operand,
        args_2: Tagged_TaggedIndex,
        args_3: Handle_ObjectBoilerplateDescription,
        args_4: Tagged_Smi,
    ) {
        MoveArgumentsForBuiltin_256_Operand_3d0d(&raw mut (*this).basm_, args, args_2, args_3, args_4);
        BaselineAssembler::CallBuiltin(&raw mut (*this).basm_, 256);
    }

    pub unsafe fn CallBuiltin_1069_Operand_540f(
        this: *mut Self,
        args: Operand,
        args_2: Tagged_TaggedIndex,
        args_3: Handle_HeapObject,
        args_4: Tagged_Smi,
    ) {
        MoveArgumentsForBuiltin_1069_Operand_2446(&raw mut (*this).basm_, args, args_2, args_3, args_4);
        BaselineAssembler::CallBuiltin(&raw mut (*this).basm_, 1069);
    }

    pub unsafe fn CallBuiltin_1070_Operand_7556(
        this: *mut Self,
        args: Operand,
        args_2: Tagged_TaggedIndex,
        args_3: Handle_HeapObject,
        args_4: Tagged_Smi,
    ) {
        MoveArgumentsForBuiltin_1070_Operand_3c98(&raw mut (*this).basm_, args, args_2, args_3, args_4);
        BaselineAssembler::CallBuiltin(&raw mut (*this).basm_, 1070);
    }

    pub unsafe fn CallBuiltin_1072_Operand_734d(
        this: *mut Self,
        args: Operand,
        args_2: Tagged_TaggedIndex,
        args_3: Handle_ObjectBoilerplateDescription,
        args_4: Tagged_Smi,
    ) {
        MoveArgumentsForBuiltin_1072_Operand_eb04(&raw mut (*this).basm_, args, args_2, args_3, args_4);
        BaselineAssembler::CallBuiltin(&raw mut (*this).basm_, 1072);
    }

    pub unsafe fn CallBuiltin_685_Register_i32(this: *mut Self, args: Register, args_2: i32) {
        MoveArgumentsForBuiltin_685_Register_i32(&raw mut (*this).basm_, args, args_2);
        BaselineAssembler::CallBuiltin(&raw mut (*this).basm_, 685);
    }

    pub unsafe fn CallBuiltin_686_Register_i32(this: *mut Self, args: Register, args_2: i32) {
        MoveArgumentsForBuiltin_686_Register_i32(&raw mut (*this).basm_, args, args_2);
        BaselineAssembler::CallBuiltin(&raw mut (*this).basm_, 686);
    }

    pub unsafe fn CallBuiltin_687_Register_i32(this: *mut Self, args: Register, args_2: i32) {
        MoveArgumentsForBuiltin_687_Register_i32(&raw mut (*this).basm_, args, args_2);
        BaselineAssembler::CallBuiltin(&raw mut (*this).basm_, 687);
    }

    pub unsafe fn CallBuiltin_490_Register_fce1(
        this: *mut Self,
        args: crate::src::interpreter::bytecode_register::Register,
        args_2: crate::src::interpreter::bytecode_register::Register,
        args_3: Register,
        args_4: Tagged_Smi,
        args_5: Tagged_TaggedIndex,
    ) {
        MoveArgumentsForBuiltin_490_Register_a312(&raw mut (*this).basm_, args, args_2, args_3, args_4, args_5);
        BaselineAssembler::CallBuiltin(&raw mut (*this).basm_, 490);
    }

    pub unsafe fn CallBuiltin_480_Register_e016(
        this: *mut Self,
        args: crate::src::interpreter::bytecode_register::Register,
        args_2: Handle_Name,
        args_3: Register,
        args_4: Tagged_TaggedIndex,
    ) {
        MoveArgumentsForBuiltin_480_Register_5015(&raw mut (*this).basm_, args, args_2, args_3, args_4);
        BaselineAssembler::CallBuiltin(&raw mut (*this).basm_, 480);
    }

    pub unsafe fn CallBuiltin_483_Register_67bc(
        this: *mut Self,
        args: crate::src::interpreter::bytecode_register::Register,
        args_2: Handle_Name,
        args_3: Register,
        args_4: Tagged_TaggedIndex,
    ) {
        MoveArgumentsForBuiltin_483_Register_de2d(&raw mut (*this).basm_, args, args_2, args_3, args_4);
        BaselineAssembler::CallBuiltin(&raw mut (*this).basm_, 483);
    }

    pub unsafe fn CallBuiltin_191_Register_Register_Tagged_Smi(
        this: *mut Self,
        args: crate::src::interpreter::bytecode_register::Register,
        args_2: Register,
        args_3: Tagged_Smi,
    ) {
        MoveArgumentsForBuiltin_191_Register_Register_Tagged_Smi(&raw mut (*this).basm_, args, args_2, args_3);
        BaselineAssembler::CallBuiltin(&raw mut (*this).basm_, 191);
    }

    pub unsafe fn CallBuiltin_611_Register_Tagged_Smi_i32(
        this: *mut Self,
        args: Register,
        args_2: Tagged_Smi,
        args_3: i32,
    ) {
        MoveArgumentsForBuiltin_611_Register_Tagged_Smi_i32(&raw mut (*this).basm_, args, args_2, args_3);
        BaselineAssembler::CallBuiltin(&raw mut (*this).basm_, 611);
    }

    pub unsafe fn CallBuiltin_570_Register_Register_i32(
        this: *mut Self,
        args: crate::src::interpreter::bytecode_register::Register,
        args_2: Register,
        args_3: i32,
    ) {
        MoveArgumentsForBuiltin_570_Register_Register_i32(&raw mut (*this).basm_, args, args_2, args_3);
        BaselineAssembler::CallBuiltin(&raw mut (*this).basm_, 570);
    }

    pub unsafe fn CallBuiltin_571_Register_Tagged_Smi_i32(
        this: *mut Self,
        args: Register,
        args_2: Tagged_Smi,
        args_3: i32,
    ) {
        MoveArgumentsForBuiltin_571_Register_Tagged_Smi_i32(&raw mut (*this).basm_, args, args_2, args_3);
        BaselineAssembler::CallBuiltin(&raw mut (*this).basm_, 571);
    }

    pub unsafe fn CallBuiltin_571_Register_Register_i32(
        this: *mut Self,
        args: crate::src::interpreter::bytecode_register::Register,
        args_2: Register,
        args_3: i32,
    ) {
        MoveArgumentsForBuiltin_571_Register_Register_i32(&raw mut (*this).basm_, args, args_2, args_3);
        BaselineAssembler::CallBuiltin(&raw mut (*this).basm_, 571);
    }

    pub unsafe fn CallBuiltin_573_Register_Tagged_Smi_i32(
        this: *mut Self,
        args: Register,
        args_2: Tagged_Smi,
        args_3: i32,
    ) {
        MoveArgumentsForBuiltin_573_Register_Tagged_Smi_i32(&raw mut (*this).basm_, args, args_2, args_3);
        BaselineAssembler::CallBuiltin(&raw mut (*this).basm_, 573);
    }

    pub unsafe fn CallBuiltin_573_Register_Register_i32(
        this: *mut Self,
        args: crate::src::interpreter::bytecode_register::Register,
        args_2: Register,
        args_3: i32,
    ) {
        MoveArgumentsForBuiltin_573_Register_Register_i32(&raw mut (*this).basm_, args, args_2, args_3);
        BaselineAssembler::CallBuiltin(&raw mut (*this).basm_, 573);
    }

    pub unsafe fn CallBuiltin_572_Register_Tagged_Smi_i32(
        this: *mut Self,
        args: Register,
        args_2: Tagged_Smi,
        args_3: i32,
    ) {
        MoveArgumentsForBuiltin_572_Register_Tagged_Smi_i32(&raw mut (*this).basm_, args, args_2, args_3);
        BaselineAssembler::CallBuiltin(&raw mut (*this).basm_, 572);
    }

    pub unsafe fn CallBuiltin_572_Register_Register_i32(
        this: *mut Self,
        args: crate::src::interpreter::bytecode_register::Register,
        args_2: Register,
        args_3: i32,
    ) {
        MoveArgumentsForBuiltin_572_Register_Register_i32(&raw mut (*this).basm_, args, args_2, args_3);
        BaselineAssembler::CallBuiltin(&raw mut (*this).basm_, 572);
    }

    pub unsafe fn CallBuiltin_468_Register_fb8c(
        this: *mut Self,
        args: crate::src::interpreter::bytecode_register::Register,
        args_2: Register,
        args_3: crate::src::interpreter::bytecode_register::Register,
        args_4: crate::src::interpreter::bytecode_register::Register,
        args_5: Tagged_TaggedIndex,
    ) {
        MoveArgumentsForBuiltin_468_Register_93bd(&raw mut (*this).basm_, args, args_2, args_3, args_4, args_5);
        BaselineAssembler::CallBuiltin(&raw mut (*this).basm_, 468);
    }

    pub unsafe fn CallBuiltin_637_Register_Register_i32(
        this: *mut Self,
        args: crate::src::interpreter::bytecode_register::Register,
        args_2: Register,
        args_3: i32,
    ) {
        MoveArgumentsForBuiltin_637_Register_Register_i32(&raw mut (*this).basm_, args, args_2, args_3);
        BaselineAssembler::CallBuiltin(&raw mut (*this).basm_, 637);
    }

    pub unsafe fn CallBuiltin_636_Register_Register_i32(
        this: *mut Self,
        args: crate::src::interpreter::bytecode_register::Register,
        args_2: Register,
        args_3: i32,
    ) {
        MoveArgumentsForBuiltin_636_Register_Register_i32(&raw mut (*this).basm_, args, args_2, args_3);
        BaselineAssembler::CallBuiltin(&raw mut (*this).basm_, 636);
    }

    pub unsafe fn CallBuiltin_640_Register_Register_i32(
        this: *mut Self,
        args: crate::src::interpreter::bytecode_register::Register,
        args_2: Register,
        args_3: i32,
    ) {
        MoveArgumentsForBuiltin_640_Register_Register_i32(&raw mut (*this).basm_, args, args_2, args_3);
        BaselineAssembler::CallBuiltin(&raw mut (*this).basm_, 640);
    }

    pub unsafe fn CallBuiltin_643_Register_Register_i32(
        this: *mut Self,
        args: crate::src::interpreter::bytecode_register::Register,
        args_2: Register,
        args_3: i32,
    ) {
        MoveArgumentsForBuiltin_643_Register_Register_i32(&raw mut (*this).basm_, args, args_2, args_3);
        BaselineAssembler::CallBuiltin(&raw mut (*this).basm_, 643);
    }

    pub unsafe fn CallBuiltin_638_Register_Register_i32(
        this: *mut Self,
        args: crate::src::interpreter::bytecode_register::Register,
        args_2: Register,
        args_3: i32,
    ) {
        MoveArgumentsForBuiltin_638_Register_Register_i32(&raw mut (*this).basm_, args, args_2, args_3);
        BaselineAssembler::CallBuiltin(&raw mut (*this).basm_, 638);
    }

    pub unsafe fn CallBuiltin_641_Register_Register_i32(
        this: *mut Self,
        args: crate::src::interpreter::bytecode_register::Register,
        args_2: Register,
        args_3: i32,
    ) {
        MoveArgumentsForBuiltin_641_Register_Register_i32(&raw mut (*this).basm_, args, args_2, args_3);
        BaselineAssembler::CallBuiltin(&raw mut (*this).basm_, 641);
    }

    pub unsafe fn CallBuiltin_642_Register_Register_i32(
        this: *mut Self,
        args: crate::src::interpreter::bytecode_register::Register,
        args_2: Register,
        args_3: i32,
    ) {
        MoveArgumentsForBuiltin_642_Register_Register_i32(&raw mut (*this).basm_, args, args_2, args_3);
        BaselineAssembler::CallBuiltin(&raw mut (*this).basm_, 642);
    }

    pub unsafe fn CallBuiltin_639_Register_Register_i32(
        this: *mut Self,
        args: crate::src::interpreter::bytecode_register::Register,
        args_2: Register,
        args_3: i32,
    ) {
        MoveArgumentsForBuiltin_639_Register_Register_i32(&raw mut (*this).basm_, args, args_2, args_3);
        BaselineAssembler::CallBuiltin(&raw mut (*this).basm_, 639);
    }

    pub unsafe fn CallBuiltin_613_Register_Tagged_Smi_i32(
        this: *mut Self,
        args: Register,
        args_2: Tagged_Smi,
        args_3: i32,
    ) {
        MoveArgumentsForBuiltin_613_Register_Tagged_Smi_i32(&raw mut (*this).basm_, args, args_2, args_3);
        BaselineAssembler::CallBuiltin(&raw mut (*this).basm_, 613);
    }

    pub unsafe fn CallBuiltin_580_Register_Register_i32(
        this: *mut Self,
        args: crate::src::interpreter::bytecode_register::Register,
        args_2: Register,
        args_3: i32,
    ) {
        MoveArgumentsForBuiltin_580_Register_Register_i32(&raw mut (*this).basm_, args, args_2, args_3);
        BaselineAssembler::CallBuiltin(&raw mut (*this).basm_, 580);
    }

    pub unsafe fn CallBuiltin_581_Register_Tagged_Smi_i32(
        this: *mut Self,
        args: Register,
        args_2: Tagged_Smi,
        args_3: i32,
    ) {
        MoveArgumentsForBuiltin_581_Register_Tagged_Smi_i32(&raw mut (*this).basm_, args, args_2, args_3);
        BaselineAssembler::CallBuiltin(&raw mut (*this).basm_, 581);
    }

    pub unsafe fn CallBuiltin_581_Register_Register_i32(
        this: *mut Self,
        args: crate::src::interpreter::bytecode_register::Register,
        args_2: Register,
        args_3: i32,
    ) {
        MoveArgumentsForBuiltin_581_Register_Register_i32(&raw mut (*this).basm_, args, args_2, args_3);
        BaselineAssembler::CallBuiltin(&raw mut (*this).basm_, 581);
    }

    pub unsafe fn CallBuiltin_582_Register_Tagged_Smi_i32(
        this: *mut Self,
        args: Register,
        args_2: Tagged_Smi,
        args_3: i32,
    ) {
        MoveArgumentsForBuiltin_582_Register_Tagged_Smi_i32(&raw mut (*this).basm_, args, args_2, args_3);
        BaselineAssembler::CallBuiltin(&raw mut (*this).basm_, 582);
    }

    pub unsafe fn CallBuiltin_582_Register_Register_i32(
        this: *mut Self,
        args: crate::src::interpreter::bytecode_register::Register,
        args_2: Register,
        args_3: i32,
    ) {
        MoveArgumentsForBuiltin_582_Register_Register_i32(&raw mut (*this).basm_, args, args_2, args_3);
        BaselineAssembler::CallBuiltin(&raw mut (*this).basm_, 582);
    }

    pub unsafe fn CallBuiltin_1065_3605(this: *mut Self, args: Handle_SharedFunctionInfo, args_2: Register) {
        MoveArgumentsForBuiltin_1065_1dd3(&raw mut (*this).basm_, args, args_2);
        BaselineAssembler::CallBuiltin(&raw mut (*this).basm_, 1065);
    }

    pub unsafe fn CallBuiltin_1066_Handle_ScopeInfo_u32(this: *mut Self, args: Handle_ScopeInfo, args_2: u32) {
        MoveArgumentsForBuiltin_1066_Handle_ScopeInfo_u32(&raw mut (*this).basm_, args, args_2);
        BaselineAssembler::CallBuiltin(&raw mut (*this).basm_, 1066);
    }

    pub unsafe fn CallBuiltin_1067_Handle_ScopeInfo_u32(this: *mut Self, args: Handle_ScopeInfo, args_2: u32) {
        MoveArgumentsForBuiltin_1067_Handle_ScopeInfo_u32(&raw mut (*this).basm_, args, args_2);
        BaselineAssembler::CallBuiltin(&raw mut (*this).basm_, 1067);
    }

    pub unsafe fn CallBuiltin_1068_Handle_ScopeInfo_u32(this: *mut Self, args: Handle_ScopeInfo, args_2: u32) {
        MoveArgumentsForBuiltin_1068_Handle_ScopeInfo_u32(&raw mut (*this).basm_, args, args_2);
        BaselineAssembler::CallBuiltin(&raw mut (*this).basm_, 1068);
    }

    pub unsafe fn CallBuiltin_1417_Operand(this: *mut Self, args: Operand) {
        MoveArgumentsForBuiltin_1417_Operand(&raw mut (*this).basm_, args);
        BaselineAssembler::CallBuiltin(&raw mut (*this).basm_, 1417);
    }

    pub unsafe fn CallBuiltin_1415_Operand(this: *mut Self, args: Operand) {
        MoveArgumentsForBuiltin_1415_Operand(&raw mut (*this).basm_, args);
        BaselineAssembler::CallBuiltin(&raw mut (*this).basm_, 1415);
    }

    pub unsafe fn CallBuiltin_1416_Operand(this: *mut Self, args: Operand) {
        MoveArgumentsForBuiltin_1416_Operand(&raw mut (*this).basm_, args);
        BaselineAssembler::CallBuiltin(&raw mut (*this).basm_, 1416);
    }

    pub unsafe fn CallBuiltin_915_Register_Register(
        this: *mut Self,
        args: crate::src::interpreter::bytecode_register::Register,
        args_2: crate::src::interpreter::bytecode_register::Register,
    ) {
        MoveArgumentsForBuiltin_915_Register_Register(&raw mut (*this).basm_, args, args_2);
        BaselineAssembler::CallBuiltin(&raw mut (*this).basm_, 915);
    }

    pub unsafe fn CallBuiltin_733_Register(
        this: *mut Self,
        args: crate::src::interpreter::bytecode_register::Register,
    ) {
        MoveArgumentsForBuiltin_733_Register(&raw mut (*this).basm_, args);
        BaselineAssembler::CallBuiltin(&raw mut (*this).basm_, 733);
    }

    pub unsafe fn CallBuiltin_1129_u32_68d9(
        this: *mut Self,
        args: u32,
        args_2: crate::src::interpreter::bytecode_register::Register,
        args_3: crate::src::interpreter::bytecode_register::Register,
        args_4: crate::src::interpreter::bytecode_register::Register,
        args_5: crate::src::interpreter::bytecode_register::Register,
        args_6: Operand,
    ) {
        MoveArgumentsForBuiltin_1129_u32_2d46(&raw mut (*this).basm_, args, args_2, args_3, args_4, args_5, args_6);
        BaselineAssembler::CallBuiltin(&raw mut (*this).basm_, 1129);
    }

    pub unsafe fn CallBuiltin_734_Register_329d(
        this: *mut Self,
        args: Register,
        args_2: Tagged_TaggedIndex,
        args_3: Operand,
    ) {
        MoveArgumentsForBuiltin_734_Register_f62a(&raw mut (*this).basm_, args, args_2, args_3);
        BaselineAssembler::CallBuiltin(&raw mut (*this).basm_, 734);
    }

    pub unsafe fn CallBuiltin_1135_Register_38f1(
        this: *mut Self,
        args: Register,
        args_2: Register,
        args_3: Tagged_Smi,
    ) {
        MoveArgumentsForBuiltin_1135_Register_1d48(&raw mut (*this).basm_, args, args_2, args_3);
        BaselineAssembler::CallBuiltin(&raw mut (*this).basm_, 1135);
    }

    pub unsafe fn CallBuiltin_1130(this: *mut Self) {
        MoveArgumentsForBuiltin_1130(&raw mut (*this).basm_);
        BaselineAssembler::CallBuiltin(&raw mut (*this).basm_, 1130);
    }

    pub unsafe fn CallBuiltin_1132_Register_b8bf(
        this: *mut Self,
        args: crate::src::interpreter::bytecode_register::Register,
        args_2: Tagged_TaggedIndex,
        args_3: Tagged_TaggedIndex,
    ) {
        MoveArgumentsForBuiltin_1132_Register_8b18(&raw mut (*this).basm_, args, args_2, args_3);
        BaselineAssembler::CallBuiltin(&raw mut (*this).basm_, 1132);
    }

    pub unsafe fn CallBuiltin_1128_87a7(
        this: *mut Self,
        args: Handle_SharedFunctionInfo,
        args_2: Handle_HeapObject,
        args_3: u32,
        args_4: Operand,
    ) {
        MoveArgumentsForBuiltin_1128_dc01(&raw mut (*this).basm_, args, args_2, args_3, args_4);
        BaselineAssembler::CallBuiltin(&raw mut (*this).basm_, 1128);
    }

    pub unsafe fn CallBuiltin_658_Register_Register_i32(
        this: *mut Self,
        args: crate::src::interpreter::bytecode_register::Register,
        args_2: Register,
        args_3: i32,
    ) {
        MoveArgumentsForBuiltin_658_Register_Register_i32(&raw mut (*this).basm_, args, args_2, args_3);
        BaselineAssembler::CallBuiltin(&raw mut (*this).basm_, 658);
    }

    pub unsafe fn CallBuiltin_673_Register_Register_i32(
        this: *mut Self,
        args: crate::src::interpreter::bytecode_register::Register,
        args_2: Register,
        args_3: i32,
    ) {
        MoveArgumentsForBuiltin_673_Register_Register_i32(&raw mut (*this).basm_, args, args_2, args_3);
        BaselineAssembler::CallBuiltin(&raw mut (*this).basm_, 673);
    }

    pub unsafe fn CallBuiltin_671_Register_Register_i32(
        this: *mut Self,
        args: crate::src::interpreter::bytecode_register::Register,
        args_2: Register,
        args_3: i32,
    ) {
        MoveArgumentsForBuiltin_671_Register_Register_i32(&raw mut (*this).basm_, args, args_2, args_3);
        BaselineAssembler::CallBuiltin(&raw mut (*this).basm_, 671);
    }

    pub unsafe fn CallBuiltin_672_Register_Register_i32(
        this: *mut Self,
        args: crate::src::interpreter::bytecode_register::Register,
        args_2: Register,
        args_3: i32,
    ) {
        MoveArgumentsForBuiltin_672_Register_Register_i32(&raw mut (*this).basm_, args, args_2, args_3);
        BaselineAssembler::CallBuiltin(&raw mut (*this).basm_, 672);
    }

    pub unsafe fn CallBuiltin_656_Register_Register_i32(
        this: *mut Self,
        args: crate::src::interpreter::bytecode_register::Register,
        args_2: Register,
        args_3: i32,
    ) {
        MoveArgumentsForBuiltin_656_Register_Register_i32(&raw mut (*this).basm_, args, args_2, args_3);
        BaselineAssembler::CallBuiltin(&raw mut (*this).basm_, 656);
    }

    pub unsafe fn CallBuiltin_665_Register_Register_i32(
        this: *mut Self,
        args: crate::src::interpreter::bytecode_register::Register,
        args_2: Register,
        args_3: i32,
    ) {
        MoveArgumentsForBuiltin_665_Register_Register_i32(&raw mut (*this).basm_, args, args_2, args_3);
        BaselineAssembler::CallBuiltin(&raw mut (*this).basm_, 665);
    }

    pub unsafe fn CallBuiltin_663_Register_Register_i32(
        this: *mut Self,
        args: crate::src::interpreter::bytecode_register::Register,
        args_2: Register,
        args_3: i32,
    ) {
        MoveArgumentsForBuiltin_663_Register_Register_i32(&raw mut (*this).basm_, args, args_2, args_3);
        BaselineAssembler::CallBuiltin(&raw mut (*this).basm_, 663);
    }

    pub unsafe fn CallBuiltin_664_Register_Register_i32(
        this: *mut Self,
        args: crate::src::interpreter::bytecode_register::Register,
        args_2: Register,
        args_3: i32,
    ) {
        MoveArgumentsForBuiltin_664_Register_Register_i32(&raw mut (*this).basm_, args, args_2, args_3);
        BaselineAssembler::CallBuiltin(&raw mut (*this).basm_, 664);
    }

    pub unsafe fn CallBuiltin_1127_Operand_Tagged_Smi(this: *mut Self, args: Operand, args_2: Tagged_Smi) {
        MoveArgumentsForBuiltin_1127_Operand_Tagged_Smi(&raw mut (*this).basm_, args, args_2);
        BaselineAssembler::CallBuiltin(&raw mut (*this).basm_, 1127);
    }

    pub unsafe fn CallBuiltin_689_Register_i32(this: *mut Self, args: Register, args_2: i32) {
        MoveArgumentsForBuiltin_689_Register_i32(&raw mut (*this).basm_, args, args_2);
        BaselineAssembler::CallBuiltin(&raw mut (*this).basm_, 689);
    }

    pub unsafe fn CallBuiltin_690_Register_i32(this: *mut Self, args: Register, args_2: i32) {
        MoveArgumentsForBuiltin_690_Register_i32(&raw mut (*this).basm_, args, args_2);
        BaselineAssembler::CallBuiltin(&raw mut (*this).basm_, 690);
    }

    pub unsafe fn CallBuiltin_691_Register_i32(this: *mut Self, args: Register, args_2: i32) {
        MoveArgumentsForBuiltin_691_Register_i32(&raw mut (*this).basm_, args, args_2);
        BaselineAssembler::CallBuiltin(&raw mut (*this).basm_, 691);
    }

    pub unsafe fn CallBuiltin_732_Register_Register_u32(
        this: *mut Self,
        args: crate::src::interpreter::bytecode_register::Register,
        args_2: Register,
        args_3: u32,
    ) {
        MoveArgumentsForBuiltin_732_Register_Register_u32(&raw mut (*this).basm_, args, args_2, args_3);
        BaselineAssembler::CallBuiltin(&raw mut (*this).basm_, 732);
    }

    pub unsafe fn CallBuiltin_525_Register(this: *mut Self, args: Register) {
        MoveArgumentsForBuiltin_525_Register(&raw mut (*this).basm_, args);
        BaselineAssembler::CallBuiltin(&raw mut (*this).basm_, 525);
    }

    pub unsafe fn CallBuiltin_517_Register_4219(
        this: *mut Self,
        args: Register,
        args_2: crate::src::interpreter::bytecode_register::Register,
        args_3: Tagged_TaggedIndex,
    ) {
        MoveArgumentsForBuiltin_517_Register_c2aa(&raw mut (*this).basm_, args, args_2, args_3);
        BaselineAssembler::CallBuiltin(&raw mut (*this).basm_, 517);
    }

    pub unsafe fn CallBuiltin_467_Register_efe8(
        this: *mut Self,
        args: crate::src::interpreter::bytecode_register::Register,
        args_2: Register,
        args_3: Tagged_TaggedIndex,
    ) {
        MoveArgumentsForBuiltin_467_Register_6fd7(&raw mut (*this).basm_, args, args_2, args_3);
        BaselineAssembler::CallBuiltin(&raw mut (*this).basm_, 467);
    }

    pub unsafe fn CallBuiltin_487_Register_2b3a(
        this: *mut Self,
        args: crate::src::interpreter::bytecode_register::Register,
        args_2: Register,
        args_3: Register,
        args_4: Tagged_TaggedIndex,
    ) {
        MoveArgumentsForBuiltin_487_Register_459a(&raw mut (*this).basm_, args, args_2, args_3, args_4);
        BaselineAssembler::CallBuiltin(&raw mut (*this).basm_, 487);
    }

    pub unsafe fn CallBuiltin_487_Register_c78b(
        this: *mut Self,
        args: crate::src::interpreter::bytecode_register::Register,
        args_2: crate::src::interpreter::bytecode_register::Register,
        args_3: Register,
        args_4: Tagged_TaggedIndex,
    ) {
        MoveArgumentsForBuiltin_487_Register_473b(&raw mut (*this).basm_, args, args_2, args_3, args_4);
        BaselineAssembler::CallBuiltin(&raw mut (*this).basm_, 487);
    }

    pub unsafe fn CallBuiltin_657_Register_Register_i32(
        this: *mut Self,
        args: crate::src::interpreter::bytecode_register::Register,
        args_2: Register,
        args_3: i32,
    ) {
        MoveArgumentsForBuiltin_657_Register_Register_i32(&raw mut (*this).basm_, args, args_2, args_3);
        BaselineAssembler::CallBuiltin(&raw mut (*this).basm_, 657);
    }

    pub unsafe fn CallBuiltin_669_Register_Register_i32(
        this: *mut Self,
        args: crate::src::interpreter::bytecode_register::Register,
        args_2: Register,
        args_3: i32,
    ) {
        MoveArgumentsForBuiltin_669_Register_Register_i32(&raw mut (*this).basm_, args, args_2, args_3);
        BaselineAssembler::CallBuiltin(&raw mut (*this).basm_, 669);
    }

    pub unsafe fn CallBuiltin_667_Register_Register_i32(
        this: *mut Self,
        args: crate::src::interpreter::bytecode_register::Register,
        args_2: Register,
        args_3: i32,
    ) {
        MoveArgumentsForBuiltin_667_Register_Register_i32(&raw mut (*this).basm_, args, args_2, args_3);
        BaselineAssembler::CallBuiltin(&raw mut (*this).basm_, 667);
    }

    pub unsafe fn CallBuiltin_668_Register_Register_i32(
        this: *mut Self,
        args: crate::src::interpreter::bytecode_register::Register,
        args_2: Register,
        args_3: i32,
    ) {
        MoveArgumentsForBuiltin_668_Register_Register_i32(&raw mut (*this).basm_, args, args_2, args_3);
        BaselineAssembler::CallBuiltin(&raw mut (*this).basm_, 668);
    }

    pub unsafe fn CallBuiltin_655_Register_Register_i32(
        this: *mut Self,
        args: crate::src::interpreter::bytecode_register::Register,
        args_2: Register,
        args_3: i32,
    ) {
        MoveArgumentsForBuiltin_655_Register_Register_i32(&raw mut (*this).basm_, args, args_2, args_3);
        BaselineAssembler::CallBuiltin(&raw mut (*this).basm_, 655);
    }

    pub unsafe fn CallBuiltin_661_Register_Register_i32(
        this: *mut Self,
        args: crate::src::interpreter::bytecode_register::Register,
        args_2: Register,
        args_3: i32,
    ) {
        MoveArgumentsForBuiltin_661_Register_Register_i32(&raw mut (*this).basm_, args, args_2, args_3);
        BaselineAssembler::CallBuiltin(&raw mut (*this).basm_, 661);
    }

    pub unsafe fn CallBuiltin_659_Register_Register_i32(
        this: *mut Self,
        args: crate::src::interpreter::bytecode_register::Register,
        args_2: Register,
        args_3: i32,
    ) {
        MoveArgumentsForBuiltin_659_Register_Register_i32(&raw mut (*this).basm_, args, args_2, args_3);
        BaselineAssembler::CallBuiltin(&raw mut (*this).basm_, 659);
    }

    pub unsafe fn CallBuiltin_660_Register_Register_i32(
        this: *mut Self,
        args: crate::src::interpreter::bytecode_register::Register,
        args_2: Register,
        args_3: i32,
    ) {
        MoveArgumentsForBuiltin_660_Register_Register_i32(&raw mut (*this).basm_, args, args_2, args_3);
        BaselineAssembler::CallBuiltin(&raw mut (*this).basm_, 660);
    }

    pub unsafe fn CallBuiltin_1418_Register_a943(
        this: *mut Self,
        args: Register,
        args_2: Register,
        args_3: Tagged_Smi,
    ) {
        MoveArgumentsForBuiltin_1418_Register_3e04(&raw mut (*this).basm_, args, args_2, args_3);
        BaselineAssembler::CallBuiltin(&raw mut (*this).basm_, 1418);
    }

    pub unsafe fn CallBuiltin_504_Handle_Name_a149(this: *mut Self, args: Handle_Name, args_2: Tagged_TaggedIndex) {
        MoveArgumentsForBuiltin_504_Handle_Name_4982(&raw mut (*this).basm_, args, args_2);
        BaselineAssembler::CallBuiltin(&raw mut (*this).basm_, 504);
    }

    pub unsafe fn CallBuiltin_506_Handle_Name_4e09(this: *mut Self, args: Handle_Name, args_2: Tagged_TaggedIndex) {
        MoveArgumentsForBuiltin_506_Handle_Name_86ea(&raw mut (*this).basm_, args, args_2);
        BaselineAssembler::CallBuiltin(&raw mut (*this).basm_, 506);
    }

    pub unsafe fn CallBuiltin_459_Register_f2e7(
        this: *mut Self,
        args: crate::src::interpreter::bytecode_register::Register,
        args_2: Handle_Name,
        args_3: Tagged_TaggedIndex,
    ) {
        MoveArgumentsForBuiltin_459_Register_c14d(&raw mut (*this).basm_, args, args_2, args_3);
        BaselineAssembler::CallBuiltin(&raw mut (*this).basm_, 459);
    }

    pub unsafe fn CallBuiltin_441_Register_7b33(
        this: *mut Self,
        args: crate::src::interpreter::bytecode_register::Register,
        args_2: Handle_Name,
        args_3: Tagged_TaggedIndex,
    ) {
        MoveArgumentsForBuiltin_441_Register_7a0d(&raw mut (*this).basm_, args, args_2, args_3);
        BaselineAssembler::CallBuiltin(&raw mut (*this).basm_, 441);
    }

    pub unsafe fn CallBuiltin_462_Register_d697(
        this: *mut Self,
        args: crate::src::interpreter::bytecode_register::Register,
        args_2: Register,
        args_3: Handle_Name,
        args_4: Tagged_TaggedIndex,
    ) {
        MoveArgumentsForBuiltin_462_Register_a32d(&raw mut (*this).basm_, args, args_2, args_3, args_4);
        BaselineAssembler::CallBuiltin(&raw mut (*this).basm_, 462);
    }

    pub unsafe fn CallBuiltin_500_Handle_Name_5529(
        this: *mut Self,
        args: Handle_Name,
        args_2: Tagged_TaggedIndex,
        args_3: Tagged_TaggedIndex,
    ) {
        MoveArgumentsForBuiltin_500_Handle_Name_51de(&raw mut (*this).basm_, args, args_2, args_3);
        BaselineAssembler::CallBuiltin(&raw mut (*this).basm_, 500);
    }

    pub unsafe fn CallBuiltin_495_Handle_Name_b907(
        this: *mut Self,
        args: Handle_Name,
        args_2: Tagged_TaggedIndex,
        args_3: Tagged_TaggedIndex,
    ) {
        MoveArgumentsForBuiltin_495_Handle_Name_e1c1(&raw mut (*this).basm_, args, args_2, args_3);
        BaselineAssembler::CallBuiltin(&raw mut (*this).basm_, 495);
    }

    pub unsafe fn CallBuiltin_499_Handle_Name_7c36(
        this: *mut Self,
        args: Handle_Name,
        args_2: Tagged_TaggedIndex,
        args_3: Tagged_TaggedIndex,
    ) {
        MoveArgumentsForBuiltin_499_Handle_Name_8b79(&raw mut (*this).basm_, args, args_2, args_3);
        BaselineAssembler::CallBuiltin(&raw mut (*this).basm_, 499);
    }

    pub unsafe fn CallBuiltin_509_Handle_Name_b456(
        this: *mut Self,
        args: Handle_Name,
        args_2: Tagged_TaggedIndex,
        args_3: Tagged_TaggedIndex,
    ) {
        MoveArgumentsForBuiltin_509_Handle_Name_6f8f(&raw mut (*this).basm_, args, args_2, args_3);
        BaselineAssembler::CallBuiltin(&raw mut (*this).basm_, 509);
    }

    pub unsafe fn CallBuiltin_512_Handle_Name_0c7c(
        this: *mut Self,
        args: Handle_Name,
        args_2: Tagged_TaggedIndex,
        args_3: Tagged_TaggedIndex,
    ) {
        MoveArgumentsForBuiltin_512_Handle_Name_f89a(&raw mut (*this).basm_, args, args_2, args_3);
        BaselineAssembler::CallBuiltin(&raw mut (*this).basm_, 512);
    }

    pub unsafe fn CallBuiltin_496_Handle_Name_977c(
        this: *mut Self,
        args: Handle_Name,
        args_2: Tagged_TaggedIndex,
        args_3: Tagged_TaggedIndex,
    ) {
        MoveArgumentsForBuiltin_496_Handle_Name_40d6(&raw mut (*this).basm_, args, args_2, args_3);
        BaselineAssembler::CallBuiltin(&raw mut (*this).basm_, 496);
    }

    pub unsafe fn CallBuiltin_612_Register_Tagged_Smi_i32(
        this: *mut Self,
        args: Register,
        args_2: Tagged_Smi,
        args_3: i32,
    ) {
        MoveArgumentsForBuiltin_612_Register_Tagged_Smi_i32(&raw mut (*this).basm_, args, args_2, args_3);
        BaselineAssembler::CallBuiltin(&raw mut (*this).basm_, 612);
    }

    pub unsafe fn CallBuiltin_575_Register_Register_i32(
        this: *mut Self,
        args: crate::src::interpreter::bytecode_register::Register,
        args_2: Register,
        args_3: i32,
    ) {
        MoveArgumentsForBuiltin_575_Register_Register_i32(&raw mut (*this).basm_, args, args_2, args_3);
        BaselineAssembler::CallBuiltin(&raw mut (*this).basm_, 575);
    }

    pub unsafe fn CallBuiltin_576_Register_Tagged_Smi_i32(
        this: *mut Self,
        args: Register,
        args_2: Tagged_Smi,
        args_3: i32,
    ) {
        MoveArgumentsForBuiltin_576_Register_Tagged_Smi_i32(&raw mut (*this).basm_, args, args_2, args_3);
        BaselineAssembler::CallBuiltin(&raw mut (*this).basm_, 576);
    }

    pub unsafe fn CallBuiltin_576_Register_Register_i32(
        this: *mut Self,
        args: crate::src::interpreter::bytecode_register::Register,
        args_2: Register,
        args_3: i32,
    ) {
        MoveArgumentsForBuiltin_576_Register_Register_i32(&raw mut (*this).basm_, args, args_2, args_3);
        BaselineAssembler::CallBuiltin(&raw mut (*this).basm_, 576);
    }

    pub unsafe fn CallBuiltin_578_Register_Tagged_Smi_i32(
        this: *mut Self,
        args: Register,
        args_2: Tagged_Smi,
        args_3: i32,
    ) {
        MoveArgumentsForBuiltin_578_Register_Tagged_Smi_i32(&raw mut (*this).basm_, args, args_2, args_3);
        BaselineAssembler::CallBuiltin(&raw mut (*this).basm_, 578);
    }

    pub unsafe fn CallBuiltin_578_Register_Register_i32(
        this: *mut Self,
        args: crate::src::interpreter::bytecode_register::Register,
        args_2: Register,
        args_3: i32,
    ) {
        MoveArgumentsForBuiltin_578_Register_Register_i32(&raw mut (*this).basm_, args, args_2, args_3);
        BaselineAssembler::CallBuiltin(&raw mut (*this).basm_, 578);
    }

    pub unsafe fn CallBuiltin_577_Register_Tagged_Smi_i32(
        this: *mut Self,
        args: Register,
        args_2: Tagged_Smi,
        args_3: i32,
    ) {
        MoveArgumentsForBuiltin_577_Register_Tagged_Smi_i32(&raw mut (*this).basm_, args, args_2, args_3);
        BaselineAssembler::CallBuiltin(&raw mut (*this).basm_, 577);
    }

    pub unsafe fn CallBuiltin_577_Register_Register_i32(
        this: *mut Self,
        args: crate::src::interpreter::bytecode_register::Register,
        args_2: Register,
        args_3: i32,
    ) {
        MoveArgumentsForBuiltin_577_Register_Register_i32(&raw mut (*this).basm_, args, args_2, args_3);
        BaselineAssembler::CallBuiltin(&raw mut (*this).basm_, 577);
    }

    pub unsafe fn CallBuiltin_610_Register_Tagged_Smi_i32(
        this: *mut Self,
        args: Register,
        args_2: Tagged_Smi,
        args_3: i32,
    ) {
        MoveArgumentsForBuiltin_610_Register_Tagged_Smi_i32(&raw mut (*this).basm_, args, args_2, args_3);
        BaselineAssembler::CallBuiltin(&raw mut (*this).basm_, 610);
    }

    pub unsafe fn CallBuiltin_565_Register_Register_i32(
        this: *mut Self,
        args: crate::src::interpreter::bytecode_register::Register,
        args_2: Register,
        args_3: i32,
    ) {
        MoveArgumentsForBuiltin_565_Register_Register_i32(&raw mut (*this).basm_, args, args_2, args_3);
        BaselineAssembler::CallBuiltin(&raw mut (*this).basm_, 565);
    }

    pub unsafe fn CallBuiltin_566_Register_Tagged_Smi_i32(
        this: *mut Self,
        args: Register,
        args_2: Tagged_Smi,
        args_3: i32,
    ) {
        MoveArgumentsForBuiltin_566_Register_Tagged_Smi_i32(&raw mut (*this).basm_, args, args_2, args_3);
        BaselineAssembler::CallBuiltin(&raw mut (*this).basm_, 566);
    }

    pub unsafe fn CallBuiltin_566_Register_Register_i32(
        this: *mut Self,
        args: crate::src::interpreter::bytecode_register::Register,
        args_2: Register,
        args_3: i32,
    ) {
        MoveArgumentsForBuiltin_566_Register_Register_i32(&raw mut (*this).basm_, args, args_2, args_3);
        BaselineAssembler::CallBuiltin(&raw mut (*this).basm_, 566);
    }

    pub unsafe fn CallBuiltin_568_Register_Tagged_Smi_i32(
        this: *mut Self,
        args: Register,
        args_2: Tagged_Smi,
        args_3: i32,
    ) {
        MoveArgumentsForBuiltin_568_Register_Tagged_Smi_i32(&raw mut (*this).basm_, args, args_2, args_3);
        BaselineAssembler::CallBuiltin(&raw mut (*this).basm_, 568);
    }

    pub unsafe fn CallBuiltin_568_Register_Register_i32(
        this: *mut Self,
        args: crate::src::interpreter::bytecode_register::Register,
        args_2: Register,
        args_3: i32,
    ) {
        MoveArgumentsForBuiltin_568_Register_Register_i32(&raw mut (*this).basm_, args, args_2, args_3);
        BaselineAssembler::CallBuiltin(&raw mut (*this).basm_, 568);
    }

    pub unsafe fn CallBuiltin_567_Register_Tagged_Smi_i32(
        this: *mut Self,
        args: Register,
        args_2: Tagged_Smi,
        args_3: i32,
    ) {
        MoveArgumentsForBuiltin_567_Register_Tagged_Smi_i32(&raw mut (*this).basm_, args, args_2, args_3);
        BaselineAssembler::CallBuiltin(&raw mut (*this).basm_, 567);
    }

    pub unsafe fn CallBuiltin_567_Register_Register_i32(
        this: *mut Self,
        args: crate::src::interpreter::bytecode_register::Register,
        args_2: Register,
        args_3: i32,
    ) {
        MoveArgumentsForBuiltin_567_Register_Register_i32(&raw mut (*this).basm_, args, args_2, args_3);
        BaselineAssembler::CallBuiltin(&raw mut (*this).basm_, 567);
    }

    pub unsafe fn CallBuiltin_693_Register_i32(this: *mut Self, args: Register, args_2: i32) {
        MoveArgumentsForBuiltin_693_Register_i32(&raw mut (*this).basm_, args, args_2);
        BaselineAssembler::CallBuiltin(&raw mut (*this).basm_, 693);
    }

    pub unsafe fn CallBuiltin_694_Register_i32(this: *mut Self, args: Register, args_2: i32) {
        MoveArgumentsForBuiltin_694_Register_i32(&raw mut (*this).basm_, args, args_2);
        BaselineAssembler::CallBuiltin(&raw mut (*this).basm_, 694);
    }

    pub unsafe fn CallBuiltin_696_Register_i32(this: *mut Self, args: Register, args_2: i32) {
        MoveArgumentsForBuiltin_696_Register_i32(&raw mut (*this).basm_, args, args_2);
        BaselineAssembler::CallBuiltin(&raw mut (*this).basm_, 696);
    }

    pub unsafe fn CallBuiltin_695_Register_i32(this: *mut Self, args: Register, args_2: i32) {
        MoveArgumentsForBuiltin_695_Register_i32(&raw mut (*this).basm_, args, args_2);
        BaselineAssembler::CallBuiltin(&raw mut (*this).basm_, 695);
    }

    pub unsafe fn CallBuiltin_417_Register_i32(this: *mut Self, args: Register, args_2: i32) {
        MoveArgumentsForBuiltin_417_Register_i32(&raw mut (*this).basm_, args, args_2);
        BaselineAssembler::CallBuiltin(&raw mut (*this).basm_, 417);
    }

    pub unsafe fn CallBuiltin_617_Register_Tagged_Smi_i32(
        this: *mut Self,
        args: Register,
        args_2: Tagged_Smi,
        args_3: i32,
    ) {
        MoveArgumentsForBuiltin_617_Register_Tagged_Smi_i32(&raw mut (*this).basm_, args, args_2, args_3);
        BaselineAssembler::CallBuiltin(&raw mut (*this).basm_, 617);
    }

    pub unsafe fn CallBuiltin_596_Register_Register_i32(
        this: *mut Self,
        args: crate::src::interpreter::bytecode_register::Register,
        args_2: Register,
        args_3: i32,
    ) {
        MoveArgumentsForBuiltin_596_Register_Register_i32(&raw mut (*this).basm_, args, args_2, args_3);
        BaselineAssembler::CallBuiltin(&raw mut (*this).basm_, 596);
    }

    pub unsafe fn CallBuiltin_597_Register_Tagged_Smi_i32(
        this: *mut Self,
        args: Register,
        args_2: Tagged_Smi,
        args_3: i32,
    ) {
        MoveArgumentsForBuiltin_597_Register_Tagged_Smi_i32(&raw mut (*this).basm_, args, args_2, args_3);
        BaselineAssembler::CallBuiltin(&raw mut (*this).basm_, 597);
    }

    pub unsafe fn CallBuiltin_597_Register_Register_i32(
        this: *mut Self,
        args: crate::src::interpreter::bytecode_register::Register,
        args_2: Register,
        args_3: i32,
    ) {
        MoveArgumentsForBuiltin_597_Register_Register_i32(&raw mut (*this).basm_, args, args_2, args_3);
        BaselineAssembler::CallBuiltin(&raw mut (*this).basm_, 597);
    }

    pub unsafe fn CallBuiltin_598_Register_Tagged_Smi_i32(
        this: *mut Self,
        args: Register,
        args_2: Tagged_Smi,
        args_3: i32,
    ) {
        MoveArgumentsForBuiltin_598_Register_Tagged_Smi_i32(&raw mut (*this).basm_, args, args_2, args_3);
        BaselineAssembler::CallBuiltin(&raw mut (*this).basm_, 598);
    }

    pub unsafe fn CallBuiltin_598_Register_Register_i32(
        this: *mut Self,
        args: crate::src::interpreter::bytecode_register::Register,
        args_2: Register,
        args_3: i32,
    ) {
        MoveArgumentsForBuiltin_598_Register_Register_i32(&raw mut (*this).basm_, args, args_2, args_3);
        BaselineAssembler::CallBuiltin(&raw mut (*this).basm_, 598);
    }

    pub unsafe fn CallBuiltin_619_Register_Tagged_Smi_i32(
        this: *mut Self,
        args: Register,
        args_2: Tagged_Smi,
        args_3: i32,
    ) {
        MoveArgumentsForBuiltin_619_Register_Tagged_Smi_i32(&raw mut (*this).basm_, args, args_2, args_3);
        BaselineAssembler::CallBuiltin(&raw mut (*this).basm_, 619);
    }

    pub unsafe fn CallBuiltin_604_Register_Register_i32(
        this: *mut Self,
        args: crate::src::interpreter::bytecode_register::Register,
        args_2: Register,
        args_3: i32,
    ) {
        MoveArgumentsForBuiltin_604_Register_Register_i32(&raw mut (*this).basm_, args, args_2, args_3);
        BaselineAssembler::CallBuiltin(&raw mut (*this).basm_, 604);
    }

    pub unsafe fn CallBuiltin_605_Register_Tagged_Smi_i32(
        this: *mut Self,
        args: Register,
        args_2: Tagged_Smi,
        args_3: i32,
    ) {
        MoveArgumentsForBuiltin_605_Register_Tagged_Smi_i32(&raw mut (*this).basm_, args, args_2, args_3);
        BaselineAssembler::CallBuiltin(&raw mut (*this).basm_, 605);
    }

    pub unsafe fn CallBuiltin_605_Register_Register_i32(
        this: *mut Self,
        args: crate::src::interpreter::bytecode_register::Register,
        args_2: Register,
        args_3: i32,
    ) {
        MoveArgumentsForBuiltin_605_Register_Register_i32(&raw mut (*this).basm_, args, args_2, args_3);
        BaselineAssembler::CallBuiltin(&raw mut (*this).basm_, 605);
    }

    pub unsafe fn CallBuiltin_606_Register_Tagged_Smi_i32(
        this: *mut Self,
        args: Register,
        args_2: Tagged_Smi,
        args_3: i32,
    ) {
        MoveArgumentsForBuiltin_606_Register_Tagged_Smi_i32(&raw mut (*this).basm_, args, args_2, args_3);
        BaselineAssembler::CallBuiltin(&raw mut (*this).basm_, 606);
    }

    pub unsafe fn CallBuiltin_606_Register_Register_i32(
        this: *mut Self,
        args: crate::src::interpreter::bytecode_register::Register,
        args_2: Register,
        args_3: i32,
    ) {
        MoveArgumentsForBuiltin_606_Register_Register_i32(&raw mut (*this).basm_, args, args_2, args_3);
        BaselineAssembler::CallBuiltin(&raw mut (*this).basm_, 606);
    }

    pub unsafe fn CallBuiltin_618_Register_Tagged_Smi_i32(
        this: *mut Self,
        args: Register,
        args_2: Tagged_Smi,
        args_3: i32,
    ) {
        MoveArgumentsForBuiltin_618_Register_Tagged_Smi_i32(&raw mut (*this).basm_, args, args_2, args_3);
        BaselineAssembler::CallBuiltin(&raw mut (*this).basm_, 618);
    }

    pub unsafe fn CallBuiltin_600_Register_Register_i32(
        this: *mut Self,
        args: crate::src::interpreter::bytecode_register::Register,
        args_2: Register,
        args_3: i32,
    ) {
        MoveArgumentsForBuiltin_600_Register_Register_i32(&raw mut (*this).basm_, args, args_2, args_3);
        BaselineAssembler::CallBuiltin(&raw mut (*this).basm_, 600);
    }

    pub unsafe fn CallBuiltin_601_Register_Tagged_Smi_i32(
        this: *mut Self,
        args: Register,
        args_2: Tagged_Smi,
        args_3: i32,
    ) {
        MoveArgumentsForBuiltin_601_Register_Tagged_Smi_i32(&raw mut (*this).basm_, args, args_2, args_3);
        BaselineAssembler::CallBuiltin(&raw mut (*this).basm_, 601);
    }

    pub unsafe fn CallBuiltin_601_Register_Register_i32(
        this: *mut Self,
        args: crate::src::interpreter::bytecode_register::Register,
        args_2: Register,
        args_3: i32,
    ) {
        MoveArgumentsForBuiltin_601_Register_Register_i32(&raw mut (*this).basm_, args, args_2, args_3);
        BaselineAssembler::CallBuiltin(&raw mut (*this).basm_, 601);
    }

    pub unsafe fn CallBuiltin_602_Register_Tagged_Smi_i32(
        this: *mut Self,
        args: Register,
        args_2: Tagged_Smi,
        args_3: i32,
    ) {
        MoveArgumentsForBuiltin_602_Register_Tagged_Smi_i32(&raw mut (*this).basm_, args, args_2, args_3);
        BaselineAssembler::CallBuiltin(&raw mut (*this).basm_, 602);
    }

    pub unsafe fn CallBuiltin_602_Register_Register_i32(
        this: *mut Self,
        args: crate::src::interpreter::bytecode_register::Register,
        args_2: Register,
        args_3: i32,
    ) {
        MoveArgumentsForBuiltin_602_Register_Register_i32(&raw mut (*this).basm_, args, args_2, args_3);
        BaselineAssembler::CallBuiltin(&raw mut (*this).basm_, 602);
    }

    pub unsafe fn CallBuiltin_1420_Register_8d5b(
        this: *mut Self,
        args: Register,
        args_2: Register,
        args_3: Tagged_Smi,
        args_4: Tagged_TaggedIndex,
    ) {
        MoveArgumentsForBuiltin_1420_Register_d9b5(&raw mut (*this).basm_, args, args_2, args_3, args_4);
        BaselineAssembler::CallBuiltin(&raw mut (*this).basm_, 1420);
    }

    pub unsafe fn CallBuiltin_1419_Register_Tagged_Smi(this: *mut Self, args: Register, args_2: Tagged_Smi) {
        MoveArgumentsForBuiltin_1419_Register_Tagged_Smi(&raw mut (*this).basm_, args, args_2);
        BaselineAssembler::CallBuiltin(&raw mut (*this).basm_, 1419);
    }

    pub unsafe fn CallBuiltin_472_Handle_Name_24be(
        this: *mut Self,
        args: Handle_Name,
        args_2: Register,
        args_3: Tagged_TaggedIndex,
    ) {
        MoveArgumentsForBuiltin_472_Handle_Name_7185(&raw mut (*this).basm_, args, args_2, args_3);
        BaselineAssembler::CallBuiltin(&raw mut (*this).basm_, 472);
    }

    pub unsafe fn CallBuiltin_477_Register_2bf0(
        this: *mut Self,
        args: crate::src::interpreter::bytecode_register::Register,
        args_2: Handle_Name,
        args_3: Register,
        args_4: Tagged_TaggedIndex,
    ) {
        MoveArgumentsForBuiltin_477_Register_0bd9(&raw mut (*this).basm_, args, args_2, args_3, args_4);
        BaselineAssembler::CallBuiltin(&raw mut (*this).basm_, 477);
    }

    pub unsafe fn CallBuiltin_492_Register_fafd(
        this: *mut Self,
        args: crate::src::interpreter::bytecode_register::Register,
        args_2: crate::src::interpreter::bytecode_register::Register,
        args_3: Register,
        args_4: Tagged_TaggedIndex,
    ) {
        MoveArgumentsForBuiltin_492_Register_7ac5(&raw mut (*this).basm_, args, args_2, args_3, args_4);
        BaselineAssembler::CallBuiltin(&raw mut (*this).basm_, 492);
    }

    pub unsafe fn CallBuiltin_646_Register_Register_i32(
        this: *mut Self,
        args: crate::src::interpreter::bytecode_register::Register,
        args_2: Register,
        args_3: i32,
    ) {
        MoveArgumentsForBuiltin_646_Register_Register_i32(&raw mut (*this).basm_, args, args_2, args_3);
        BaselineAssembler::CallBuiltin(&raw mut (*this).basm_, 646);
    }

    pub unsafe fn CallBuiltin_645_Register_Register_i32(
        this: *mut Self,
        args: crate::src::interpreter::bytecode_register::Register,
        args_2: Register,
        args_3: i32,
    ) {
        MoveArgumentsForBuiltin_645_Register_Register_i32(&raw mut (*this).basm_, args, args_2, args_3);
        BaselineAssembler::CallBuiltin(&raw mut (*this).basm_, 645);
    }

    pub unsafe fn CallBuiltin_651_Register_Register_i32(
        this: *mut Self,
        args: crate::src::interpreter::bytecode_register::Register,
        args_2: Register,
        args_3: i32,
    ) {
        MoveArgumentsForBuiltin_651_Register_Register_i32(&raw mut (*this).basm_, args, args_2, args_3);
        BaselineAssembler::CallBuiltin(&raw mut (*this).basm_, 651);
    }

    pub unsafe fn CallBuiltin_653_Register_Register_i32(
        this: *mut Self,
        args: crate::src::interpreter::bytecode_register::Register,
        args_2: Register,
        args_3: i32,
    ) {
        MoveArgumentsForBuiltin_653_Register_Register_i32(&raw mut (*this).basm_, args, args_2, args_3);
        BaselineAssembler::CallBuiltin(&raw mut (*this).basm_, 653);
    }

    pub unsafe fn CallBuiltin_648_Register_Register_i32(
        this: *mut Self,
        args: crate::src::interpreter::bytecode_register::Register,
        args_2: Register,
        args_3: i32,
    ) {
        MoveArgumentsForBuiltin_648_Register_Register_i32(&raw mut (*this).basm_, args, args_2, args_3);
        BaselineAssembler::CallBuiltin(&raw mut (*this).basm_, 648);
    }

    pub unsafe fn CallBuiltin_649_Register_Register_i32(
        this: *mut Self,
        args: crate::src::interpreter::bytecode_register::Register,
        args_2: Register,
        args_3: i32,
    ) {
        MoveArgumentsForBuiltin_649_Register_Register_i32(&raw mut (*this).basm_, args, args_2, args_3);
        BaselineAssembler::CallBuiltin(&raw mut (*this).basm_, 649);
    }

    pub unsafe fn CallBuiltin_652_Register_Register_i32(
        this: *mut Self,
        args: crate::src::interpreter::bytecode_register::Register,
        args_2: Register,
        args_3: i32,
    ) {
        MoveArgumentsForBuiltin_652_Register_Register_i32(&raw mut (*this).basm_, args, args_2, args_3);
        BaselineAssembler::CallBuiltin(&raw mut (*this).basm_, 652);
    }

    pub unsafe fn CallBuiltin_650_Register_Register_i32(
        this: *mut Self,
        args: crate::src::interpreter::bytecode_register::Register,
        args_2: Register,
        args_3: i32,
    ) {
        MoveArgumentsForBuiltin_650_Register_Register_i32(&raw mut (*this).basm_, args, args_2, args_3);
        BaselineAssembler::CallBuiltin(&raw mut (*this).basm_, 650);
    }

    pub unsafe fn CallBuiltin_647_Register_Register_i32(
        this: *mut Self,
        args: crate::src::interpreter::bytecode_register::Register,
        args_2: Register,
        args_3: i32,
    ) {
        MoveArgumentsForBuiltin_647_Register_Register_i32(&raw mut (*this).basm_, args, args_2, args_3);
        BaselineAssembler::CallBuiltin(&raw mut (*this).basm_, 647);
    }

    pub unsafe fn CallBuiltin_609_Register_Tagged_Smi_i32(
        this: *mut Self,
        args: Register,
        args_2: Tagged_Smi,
        args_3: i32,
    ) {
        MoveArgumentsForBuiltin_609_Register_Tagged_Smi_i32(&raw mut (*this).basm_, args, args_2, args_3);
        BaselineAssembler::CallBuiltin(&raw mut (*this).basm_, 609);
    }

    pub unsafe fn CallBuiltin_560_Register_Register_i32(
        this: *mut Self,
        args: crate::src::interpreter::bytecode_register::Register,
        args_2: Register,
        args_3: i32,
    ) {
        MoveArgumentsForBuiltin_560_Register_Register_i32(&raw mut (*this).basm_, args, args_2, args_3);
        BaselineAssembler::CallBuiltin(&raw mut (*this).basm_, 560);
    }

    pub unsafe fn CallBuiltin_561_Register_Tagged_Smi_i32(
        this: *mut Self,
        args: Register,
        args_2: Tagged_Smi,
        args_3: i32,
    ) {
        MoveArgumentsForBuiltin_561_Register_Tagged_Smi_i32(&raw mut (*this).basm_, args, args_2, args_3);
        BaselineAssembler::CallBuiltin(&raw mut (*this).basm_, 561);
    }

    pub unsafe fn CallBuiltin_561_Register_Register_i32(
        this: *mut Self,
        args: crate::src::interpreter::bytecode_register::Register,
        args_2: Register,
        args_3: i32,
    ) {
        MoveArgumentsForBuiltin_561_Register_Register_i32(&raw mut (*this).basm_, args, args_2, args_3);
        BaselineAssembler::CallBuiltin(&raw mut (*this).basm_, 561);
    }

    pub unsafe fn CallBuiltin_563_Register_Tagged_Smi_i32(
        this: *mut Self,
        args: Register,
        args_2: Tagged_Smi,
        args_3: i32,
    ) {
        MoveArgumentsForBuiltin_563_Register_Tagged_Smi_i32(&raw mut (*this).basm_, args, args_2, args_3);
        BaselineAssembler::CallBuiltin(&raw mut (*this).basm_, 563);
    }

    pub unsafe fn CallBuiltin_563_Register_Register_i32(
        this: *mut Self,
        args: crate::src::interpreter::bytecode_register::Register,
        args_2: Register,
        args_3: i32,
    ) {
        MoveArgumentsForBuiltin_563_Register_Register_i32(&raw mut (*this).basm_, args, args_2, args_3);
        BaselineAssembler::CallBuiltin(&raw mut (*this).basm_, 563);
    }

    pub unsafe fn CallBuiltin_562_Register_Tagged_Smi_i32(
        this: *mut Self,
        args: Register,
        args_2: Tagged_Smi,
        args_3: i32,
    ) {
        MoveArgumentsForBuiltin_562_Register_Tagged_Smi_i32(&raw mut (*this).basm_, args, args_2, args_3);
        BaselineAssembler::CallBuiltin(&raw mut (*this).basm_, 562);
    }

    pub unsafe fn CallBuiltin_562_Register_Register_i32(
        this: *mut Self,
        args: crate::src::interpreter::bytecode_register::Register,
        args_2: Register,
        args_3: i32,
    ) {
        MoveArgumentsForBuiltin_562_Register_Register_i32(&raw mut (*this).basm_, args, args_2, args_3);
        BaselineAssembler::CallBuiltin(&raw mut (*this).basm_, 562);
    }

    pub unsafe fn CallBuiltin_416_Register_i32_i32_i32(
        this: *mut Self,
        args: Register,
        args_2: i32,
        args_3: i32,
        args_4: i32,
    ) {
        MoveArgumentsForBuiltin_416_Register_i32_i32_i32(&raw mut (*this).basm_, args, args_2, args_3, args_4);
        BaselineAssembler::CallBuiltin(&raw mut (*this).basm_, 416);
    }

    pub unsafe fn CallBuiltin_1085_Register(this: *mut Self, args: Register) {
        MoveArgumentsForBuiltin_1085_Register(&raw mut (*this).basm_, args);
        BaselineAssembler::CallBuiltin(&raw mut (*this).basm_, 1085);
    }

    pub unsafe fn CallBuiltin_1086_Register(this: *mut Self, args: Register) {
        MoveArgumentsForBuiltin_1086_Register(&raw mut (*this).basm_, args);
        BaselineAssembler::CallBuiltin(&raw mut (*this).basm_, 1086);
    }

    pub unsafe fn CallBuiltin_1088_Register(this: *mut Self, args: Register) {
        MoveArgumentsForBuiltin_1088_Register(&raw mut (*this).basm_, args);
        BaselineAssembler::CallBuiltin(&raw mut (*this).basm_, 1088);
    }

    pub unsafe fn CallBuiltin_142_Register_u32(this: *mut Self, args: Register, args_2: u32) {
        MoveArgumentsForBuiltin_142_Register_u32(&raw mut (*this).basm_, args, args_2);
        BaselineAssembler::CallBuiltin(&raw mut (*this).basm_, 142);
    }

    pub unsafe fn CallBuiltin_143_Register_u32(this: *mut Self, args: Register, args_2: u32) {
        MoveArgumentsForBuiltin_143_Register_u32(&raw mut (*this).basm_, args, args_2);
        BaselineAssembler::CallBuiltin(&raw mut (*this).basm_, 143);
    }

    pub unsafe fn CallBuiltin_1089_Register(this: *mut Self, args: Register) {
        MoveArgumentsForBuiltin_1089_Register(&raw mut (*this).basm_, args);
        BaselineAssembler::CallBuiltin(&raw mut (*this).basm_, 1089);
    }

    pub unsafe fn CallBuiltin_1051_Register(this: *mut Self, args: Register) {
        MoveArgumentsForBuiltin_1051_Register(&raw mut (*this).basm_, args);
        BaselineAssembler::CallBuiltin(&raw mut (*this).basm_, 1051);
    }

    pub unsafe fn CallBuiltin_148_Register_u32(this: *mut Self, args: Register, args_2: u32) {
        MoveArgumentsForBuiltin_148_Register_u32(&raw mut (*this).basm_, args, args_2);
        BaselineAssembler::CallBuiltin(&raw mut (*this).basm_, 148);
    }

    pub unsafe fn TailCallBuiltin_100_i32_i32(this: *mut Self, args: i32, args_2: i32) {
        MoveArgumentsForBuiltin_100_i32_i32(&raw mut (*this).basm_, args, args_2);
        BaselineAssembler::TailCallBuiltin(&raw mut (*this).basm_, 100);
    }

    pub unsafe fn CallRuntime(this: *mut Self, function: Runtime_FunctionId) {
        BaselineAssembler::LoadContext(&raw mut (*this).basm_, kContextRegister);
        let nargs = BaselineAssembler::Push(&raw mut (*this).basm_);
        BaselineAssembler::CallRuntime(&raw mut (*this).basm_, function, nargs);
    }

    pub unsafe fn CallRuntime_Handle_Name_Register(
        this: *mut Self,
        function: Runtime_FunctionId,
        args: Handle_Name,
        args_3: Register,
    ) {
        BaselineAssembler::LoadContext(&raw mut (*this).basm_, kContextRegister);
        let nargs = BaselineAssembler::Push_Handle_Name_Register(&raw mut (*this).basm_, args, args_3);
        BaselineAssembler::CallRuntime(&raw mut (*this).basm_, function, nargs);
    }

    pub unsafe fn CallRuntime_Handle_Name(this: *mut Self, function: Runtime_FunctionId, args: Handle_Name) {
        BaselineAssembler::LoadContext(&raw mut (*this).basm_, kContextRegister);
        let nargs = BaselineAssembler::Push_Handle_Name(&raw mut (*this).basm_, args);
        BaselineAssembler::CallRuntime(&raw mut (*this).basm_, function, nargs);
    }

    pub unsafe fn CallRuntime_Handle_ScopeInfo(this: *mut Self, function: Runtime_FunctionId, args: Handle_ScopeInfo) {
        BaselineAssembler::LoadContext(&raw mut (*this).basm_, kContextRegister);
        let nargs = BaselineAssembler::Push_Handle_ScopeInfo(&raw mut (*this).basm_, args);
        BaselineAssembler::CallRuntime(&raw mut (*this).basm_, function, nargs);
    }

    pub unsafe fn CallRuntime_bde0(
        this: *mut Self,
        function: Runtime_FunctionId,
        args: Handle_SharedFunctionInfo,
        args_3: Register,
    ) {
        BaselineAssembler::LoadContext(&raw mut (*this).basm_, kContextRegister);
        let nargs = BaselineAssembler::Push_ccee(&raw mut (*this).basm_, args, args_3);
        BaselineAssembler::CallRuntime(&raw mut (*this).basm_, function, nargs);
    }

    pub unsafe fn CallRuntime_Operand(this: *mut Self, function: Runtime_FunctionId, args: Operand) {
        BaselineAssembler::LoadContext(&raw mut (*this).basm_, kContextRegister);
        let nargs = BaselineAssembler::Push_Operand(&raw mut (*this).basm_, args);
        BaselineAssembler::CallRuntime(&raw mut (*this).basm_, function, nargs);
    }

    pub unsafe fn CallRuntime_Register_09ac(
        this: *mut Self,
        function: Runtime_FunctionId,
        args: Register,
        args_3: Handle_ObjectBoilerplateDescription,
        args_4: Register,
        args_5: Tagged_Smi,
    ) {
        BaselineAssembler::LoadContext(&raw mut (*this).basm_, kContextRegister);
        let nargs = BaselineAssembler::Push_Register_6d1c(&raw mut (*this).basm_, args, args_3, args_4, args_5);
        BaselineAssembler::CallRuntime(&raw mut (*this).basm_, function, nargs);
    }

    pub unsafe fn CallRuntime_Register_Operand(
        this: *mut Self,
        function: Runtime_FunctionId,
        args: Register,
        args_3: Operand,
    ) {
        BaselineAssembler::LoadContext(&raw mut (*this).basm_, kContextRegister);
        let nargs = BaselineAssembler::Push_Register_Operand(&raw mut (*this).basm_, args, args_3);
        BaselineAssembler::CallRuntime(&raw mut (*this).basm_, function, nargs);
    }

    pub unsafe fn CallRuntime_Register(this: *mut Self, function: Runtime_FunctionId, args: Register) {
        BaselineAssembler::LoadContext(&raw mut (*this).basm_, kContextRegister);
        let nargs = BaselineAssembler::baseline_Push_Register_Register_482_1706e(&raw mut (*this).basm_, args);
        BaselineAssembler::CallRuntime(&raw mut (*this).basm_, function, nargs);
    }

    pub unsafe fn CallRuntime_Tagged_Smi(this: *mut Self, function: Runtime_FunctionId, args: Tagged_Smi) {
        BaselineAssembler::LoadContext(&raw mut (*this).basm_, kContextRegister);
        let nargs = BaselineAssembler::Push_Tagged_Smi(&raw mut (*this).basm_, args);
        BaselineAssembler::CallRuntime(&raw mut (*this).basm_, function, nargs);
    }

    pub unsafe fn CallRuntime_Register_Handle_ScopeInfo(
        this: *mut Self,
        function: Runtime_FunctionId,
        args: crate::src::interpreter::bytecode_register::Register,
        args_3: Handle_ScopeInfo,
    ) {
        BaselineAssembler::LoadContext(&raw mut (*this).basm_, kContextRegister);
        let nargs = BaselineAssembler::Push_Register_Handle_ScopeInfo(&raw mut (*this).basm_, args, args_3);
        BaselineAssembler::CallRuntime(&raw mut (*this).basm_, function, nargs);
    }

    pub unsafe fn CallRuntime_Register_Register(
        this: *mut Self,
        function: Runtime_FunctionId,
        args: crate::src::interpreter::bytecode_register::Register,
        args_3: Register,
    ) {
        BaselineAssembler::LoadContext(&raw mut (*this).basm_, kContextRegister);
        let nargs = BaselineAssembler::baseline_Push_Register_Register_Register_Register_482_be191(
            &raw mut (*this).basm_,
            args,
            args_3,
        );
        BaselineAssembler::CallRuntime(&raw mut (*this).basm_, function, nargs);
    }

    pub unsafe fn CallRuntime_Register_0593(
        this: *mut Self,
        function: Runtime_FunctionId,
        args: crate::src::interpreter::bytecode_register::Register,
        args_3: crate::src::interpreter::bytecode_register::Register,
        args_4: Register,
        args_5: Tagged_Smi,
        args_6: Operand,
        args_7: Tagged_TaggedIndex,
    ) {
        BaselineAssembler::LoadContext(&raw mut (*this).basm_, kContextRegister);
        let nargs =
            BaselineAssembler::Push_Register_b20f(&raw mut (*this).basm_, args, args_3, args_4, args_5, args_6, args_7);
        BaselineAssembler::CallRuntime(&raw mut (*this).basm_, function, nargs);
    }

    pub unsafe fn CallRuntime_RegisterList(this: *mut Self, function: Runtime_FunctionId, args: RegisterList) {
        BaselineAssembler::LoadContext(&raw mut (*this).basm_, kContextRegister);
        let nargs = BaselineAssembler::Push_RegisterList(&raw mut (*this).basm_, args);
        BaselineAssembler::CallRuntime(&raw mut (*this).basm_, function, nargs);
    }

    // Returns into kInterpreterAccumulatorRegister
    pub unsafe fn JumpIfToBoolean(this: *mut Self, do_jump_if_true: bool, label: *mut Label, distance: Label_Distance) {
        let mut no_jump = Label::new();
        if do_jump_if_true {
            BaselineAssembler::JumpIfStaticRootToBoolean(
                &raw mut (*this).basm_,
                kInterpreterAccumulatorRegister,
                label,
                distance,
                &raw mut no_jump,
                Label::kNear,
            );
        } else {
            BaselineAssembler::JumpIfStaticRootToBoolean(
                &raw mut (*this).basm_,
                kInterpreterAccumulatorRegister,
                &raw mut no_jump,
                Label::kNear,
                label,
                distance,
            );
        }
        Self::CallBuiltin_1086_Register(this, kInterpreterAccumulatorRegister);
        // ToBooleanForBaselineJump returns the ToBoolean value into return reg 1, and
        // the original value into kInterpreterAccumulatorRegister, so we don't have
        // to worry about it getting clobbered.
        BaselineAssembler::JumpIfSmi_Condition(
            &raw mut (*this).basm_,
            if do_jump_if_true { kNotEqual } else { kEqual },
            kReturnRegister1,
            Smi::FromInt(0),
            label,
            distance,
        );
        BaselineAssembler::Bind(&raw mut (*this).basm_, &raw mut no_jump);
    }

    pub unsafe fn VisitLdaZero(this: *mut Self) {
        BaselineAssembler::Move_Tagged_Smi(&raw mut (*this).basm_, kInterpreterAccumulatorRegister, Smi::FromInt(0));
    }

    pub unsafe fn VisitLdaSmi(this: *mut Self) {
        let constant = Smi::FromInt(BytecodeArrayIterator::GetImmediateOperand(Self::iterator(this), 0));
        BaselineAssembler::Move_Tagged_Smi(&raw mut (*this).basm_, kInterpreterAccumulatorRegister, constant);
    }

    pub unsafe fn VisitLdaUndefined(this: *mut Self) {
        BaselineAssembler::LoadRoot(
            &raw mut (*this).basm_,
            kInterpreterAccumulatorRegister,
            root_index::kUndefinedValue,
        );
    }

    pub unsafe fn VisitLdaNull(this: *mut Self) {
        BaselineAssembler::LoadRoot(&raw mut (*this).basm_, kInterpreterAccumulatorRegister, root_index::kNullValue);
    }

    pub unsafe fn VisitLdaTheHole(this: *mut Self) {
        BaselineAssembler::LoadRoot(&raw mut (*this).basm_, kInterpreterAccumulatorRegister, root_index::kTheHoleValue);
    }

    pub unsafe fn VisitLdaTdzHole(this: *mut Self) {
        BaselineAssembler::LoadRoot(&raw mut (*this).basm_, kInterpreterAccumulatorRegister, root_index::kTdzHoleValue);
    }

    pub unsafe fn VisitLdaTrue(this: *mut Self) {
        BaselineAssembler::LoadRoot(&raw mut (*this).basm_, kInterpreterAccumulatorRegister, root_index::kTrueValue);
    }

    pub unsafe fn VisitLdaFalse(this: *mut Self) {
        BaselineAssembler::LoadRoot(&raw mut (*this).basm_, kInterpreterAccumulatorRegister, root_index::kFalseValue);
    }

    pub unsafe fn VisitLdaConstant(this: *mut Self) {
        Self::LoadConstant_HeapObject(this, kInterpreterAccumulatorRegister, 0);
    }

    pub unsafe fn VisitLdaGlobal(this: *mut Self) {
        Self::CallBuiltin_504_Handle_Name_a149(this, Self::Constant_Name(this, 0), Self::FeedbackSlotAsTagged(this, 1));
    }

    pub unsafe fn VisitLdaGlobalInsideTypeof(this: *mut Self) {
        Self::CallBuiltin_506_Handle_Name_4e09(this, Self::Constant_Name(this, 0), Self::FeedbackSlotAsTagged(this, 1));
    }

    pub unsafe fn VisitStaGlobal(this: *mut Self) {
        Self::CallBuiltin_472_Handle_Name_24be(
            this,
            Self::Constant_Name(this, 0),
            kInterpreterAccumulatorRegister,
            Self::FeedbackSlotAsTagged(this, 1),
        );
    }

    pub unsafe fn VisitPushContext(this: *mut Self) {
        let mut scratch_scope = rt::room!(BaselineAssembler_ScratchRegisterScope);
        BaselineAssembler_ScratchRegisterScope::ctor(&raw mut scratch_scope, &raw mut (*this).basm_);
        let _scratch_scope = rt::guard(&raw mut scratch_scope);
        let context = BaselineAssembler_ScratchRegisterScope::AcquireScratch(&raw mut scratch_scope);
        BaselineAssembler::LoadContext(&raw mut (*this).basm_, context);
        BaselineAssembler::StoreContext(&raw mut (*this).basm_, kInterpreterAccumulatorRegister);
        Self::StoreRegister(this, 0, context);
    }

    pub unsafe fn VisitPopContext(this: *mut Self) {
        let mut scratch_scope = rt::room!(BaselineAssembler_ScratchRegisterScope);
        BaselineAssembler_ScratchRegisterScope::ctor(&raw mut scratch_scope, &raw mut (*this).basm_);
        let _scratch_scope = rt::guard(&raw mut scratch_scope);
        let context = BaselineAssembler_ScratchRegisterScope::AcquireScratch(&raw mut scratch_scope);
        Self::LoadRegister(this, context, 0);
        BaselineAssembler::StoreContext(&raw mut (*this).basm_, context);
    }

    pub unsafe fn VisitLdaContextSlotNoCell(this: *mut Self) {
        let mut scratch_scope = rt::room!(BaselineAssembler_ScratchRegisterScope);
        BaselineAssembler_ScratchRegisterScope::ctor(&raw mut scratch_scope, &raw mut (*this).basm_);
        let _scratch_scope = rt::guard(&raw mut scratch_scope);
        let context = BaselineAssembler_ScratchRegisterScope::AcquireScratch(&raw mut scratch_scope);
        Self::LoadRegister(this, context, 0);
        let index = Self::ContextSlot(this, 1);
        let depth = Self::Uint(this, 2);
        BaselineAssembler::LdaContextSlotNoCell(
            &raw mut (*this).basm_,
            context,
            index,
            depth,
            baseline_assembler_compression_mode::kDefault,
            kInterpreterAccumulatorRegister,
        );
    }

    pub unsafe fn VisitLdaContextSlot(this: *mut Self) {
        let mut scratch_scope = rt::room!(BaselineAssembler_ScratchRegisterScope);
        BaselineAssembler_ScratchRegisterScope::ctor(&raw mut scratch_scope, &raw mut (*this).basm_);
        let _scratch_scope = rt::guard(&raw mut scratch_scope);
        let context = BaselineAssembler_ScratchRegisterScope::AcquireScratch(&raw mut scratch_scope);
        let mut done = Label::new();
        Self::LoadRegister(this, context, 0);
        let index = Self::ContextSlot(this, 1);
        let depth = Self::Uint(this, 2);
        BaselineAssembler::LdaContextSlotNoCell(
            &raw mut (*this).basm_,
            context,
            index,
            depth,
            baseline_assembler_compression_mode::kForceDecompression,
            kInterpreterAccumulatorRegister,
        );
        BaselineAssembler::JumpIfSmi(
            &raw mut (*this).basm_,
            kInterpreterAccumulatorRegister,
            &raw mut done,
            Label::kFar,
        );
        BaselineAssembler::JumpIfObjectTypeFast(
            &raw mut (*this).basm_,
            kNotEqual,
            kInterpreterAccumulatorRegister,
            CONTEXT_CELL_TYPE,
            &raw mut done,
            Label::kNear,
        );
        // TODO(victorgomes): inline trivial constant value read from context cell.
        Self::CallBuiltin_1418_Register_a943(
            this,
            kInterpreterAccumulatorRegister,
            context,
            Smi::FromInt(index as i32),
        );
        BaselineAssembler::Bind(&raw mut (*this).basm_, &raw mut done);
    }

    pub unsafe fn VisitLdaImmutableContextSlot(this: *mut Self) { Self::VisitLdaContextSlotNoCell(this); }

    pub unsafe fn VisitLdaCurrentContextSlotNoCell(this: *mut Self) {
        let mut scratch_scope = rt::room!(BaselineAssembler_ScratchRegisterScope);
        BaselineAssembler_ScratchRegisterScope::ctor(&raw mut scratch_scope, &raw mut (*this).basm_);
        let _scratch_scope = rt::guard(&raw mut scratch_scope);
        let context = BaselineAssembler_ScratchRegisterScope::AcquireScratch(&raw mut scratch_scope);
        BaselineAssembler::LoadContext(&raw mut (*this).basm_, context);
        BaselineAssembler::LoadTaggedField(
            &raw mut (*this).basm_,
            kInterpreterAccumulatorRegister,
            context,
            Context::OffsetOfElementAt(Self::ContextSlot(this, 0) as i32),
        );
    }

    pub unsafe fn VisitLdaCurrentContextSlot(this: *mut Self) {
        let mut scratch_scope = rt::room!(BaselineAssembler_ScratchRegisterScope);
        BaselineAssembler_ScratchRegisterScope::ctor(&raw mut scratch_scope, &raw mut (*this).basm_);
        let _scratch_scope = rt::guard(&raw mut scratch_scope);
        let context = BaselineAssembler_ScratchRegisterScope::AcquireScratch(&raw mut scratch_scope);
        let mut done = Label::new();
        let index = Self::ContextSlot(this, 0);
        BaselineAssembler::LoadContext(&raw mut (*this).basm_, context);
        BaselineAssembler::LoadTaggedField(
            &raw mut (*this).basm_,
            kInterpreterAccumulatorRegister,
            context,
            Context::OffsetOfElementAt(index as i32),
        );
        BaselineAssembler::JumpIfSmi(
            &raw mut (*this).basm_,
            kInterpreterAccumulatorRegister,
            &raw mut done,
            Label::kFar,
        );
        BaselineAssembler::JumpIfObjectTypeFast(
            &raw mut (*this).basm_,
            kNotEqual,
            kInterpreterAccumulatorRegister,
            CONTEXT_CELL_TYPE,
            &raw mut done,
            Label::kNear,
        );
        // TODO(victorgomes): inline trivial constant value read from context cell.
        Self::CallBuiltin_1418_Register_a943(
            this,
            kInterpreterAccumulatorRegister,
            context,
            Smi::FromInt(index as i32),
        );
        BaselineAssembler::Bind(&raw mut (*this).basm_, &raw mut done);
    }

    pub unsafe fn VisitLdaImmutableCurrentContextSlot(this: *mut Self) { Self::VisitLdaCurrentContextSlotNoCell(this); }

    pub unsafe fn VisitStaContextSlotNoCell(this: *mut Self) {
        let value = WriteBarrierDescriptor::ValueRegister();
        let context = WriteBarrierDescriptor::ObjectRegister();
        BaselineAssembler::baseline_Move_Register_Register_d40a7(
            &raw mut (*this).basm_,
            value,
            kInterpreterAccumulatorRegister,
        );
        Self::LoadRegister(this, context, 0);
        let index = Self::ContextSlot(this, 1);
        let depth = Self::Uint(this, 2);
        BaselineAssembler::StaContextSlotNoCell(&raw mut (*this).basm_, context, value, index, depth);
    }

    pub unsafe fn VisitStaCurrentContextSlotNoCell(this: *mut Self) {
        let value = WriteBarrierDescriptor::ValueRegister();
        let context = WriteBarrierDescriptor::ObjectRegister();
        BaselineAssembler::baseline_Move_Register_Register_d40a7(
            &raw mut (*this).basm_,
            value,
            kInterpreterAccumulatorRegister,
        );
        BaselineAssembler::LoadContext(&raw mut (*this).basm_, context);
        BaselineAssembler::StoreTaggedFieldWithWriteBarrier(
            &raw mut (*this).basm_,
            context,
            Context::OffsetOfElementAt(Self::ContextSlot(this, 0) as i32),
            value,
        );
    }

    pub unsafe fn VisitStaContextSlot(this: *mut Self) {
        let value = WriteBarrierDescriptor::ValueRegister();
        let context = WriteBarrierDescriptor::ObjectRegister();
        BaselineAssembler::baseline_Move_Register_Register_d40a7(
            &raw mut (*this).basm_,
            value,
            kInterpreterAccumulatorRegister,
        );
        Self::LoadRegister(this, context, 0);
        let mut accumulator_scope = rt::room!(SaveAccumulatorScope);
        SaveAccumulatorScope::ctor(&raw mut accumulator_scope, this, &raw mut (*this).basm_);
        let _accumulator_scope = rt::guard(&raw mut accumulator_scope);
        Self::CallBuiltin_1420_Register_8d5b(
            this,
            context,
            value,
            Self::ContextSlotAsSmi(this, 1),
            Self::UintAsTagged(this, 2),
        );
    }

    pub unsafe fn VisitStaCurrentContextSlot(this: *mut Self) {
        let value = WriteBarrierDescriptor::ValueRegister();
        let mut accumulator_scope = rt::room!(SaveAccumulatorScope);
        SaveAccumulatorScope::ctor(&raw mut accumulator_scope, this, &raw mut (*this).basm_);
        let _accumulator_scope = rt::guard(&raw mut accumulator_scope);
        BaselineAssembler::baseline_Move_Register_Register_d40a7(
            &raw mut (*this).basm_,
            value,
            kInterpreterAccumulatorRegister,
        );
        Self::CallBuiltin_1419_Register_Tagged_Smi(this, value, Self::ContextSlotAsSmi(this, 0));
    }

    pub unsafe fn VisitLdaLookupSlot(this: *mut Self) {
        Self::CallRuntime_Handle_Name(this, Runtime::kLoadLookupSlot, Self::Constant_Name(this, 0));
    }

    pub unsafe fn VisitLdaLookupContextSlotNoCell(this: *mut Self) {
        Self::CallBuiltin_495_Handle_Name_b907(
            this,
            Self::Constant_Name(this, 0),
            Self::UintAsTagged(this, 2),
            Self::ContextSlotAsTagged(this, 1),
        );
    }

    pub unsafe fn VisitLdaLookupContextSlot(this: *mut Self) {
        Self::CallBuiltin_496_Handle_Name_977c(
            this,
            Self::Constant_Name(this, 0),
            Self::UintAsTagged(this, 2),
            Self::ContextSlotAsTagged(this, 1),
        );
    }

    pub unsafe fn VisitLdaLookupGlobalSlot(this: *mut Self) {
        Self::CallBuiltin_509_Handle_Name_b456(
            this,
            Self::Constant_Name(this, 0),
            Self::UintAsTagged(this, 2),
            Self::FeedbackSlotAsTagged(this, 1),
        );
    }

    pub unsafe fn VisitLdaLookupSlotInsideTypeof(this: *mut Self) {
        Self::CallRuntime_Handle_Name(this, Runtime::kLoadLookupSlotInsideTypeof, Self::Constant_Name(this, 0));
    }

    pub unsafe fn VisitLdaLookupContextSlotNoCellInsideTypeof(this: *mut Self) {
        Self::CallBuiltin_499_Handle_Name_7c36(
            this,
            Self::Constant_Name(this, 0),
            Self::UintAsTagged(this, 2),
            Self::ContextSlotAsTagged(this, 1),
        );
    }

    pub unsafe fn VisitLdaLookupContextSlotInsideTypeof(this: *mut Self) {
        Self::CallBuiltin_500_Handle_Name_5529(
            this,
            Self::Constant_Name(this, 0),
            Self::UintAsTagged(this, 2),
            Self::ContextSlotAsTagged(this, 1),
        );
    }

    pub unsafe fn VisitLdaLookupGlobalSlotInsideTypeof(this: *mut Self) {
        Self::CallBuiltin_512_Handle_Name_0c7c(
            this,
            Self::Constant_Name(this, 0),
            Self::UintAsTagged(this, 2),
            Self::FeedbackSlotAsTagged(this, 1),
        );
    }

    pub unsafe fn VisitStaLookupSlot(this: *mut Self) {
        let flags = Self::Flag8(this, 1);
        let mut function_id: Runtime_FunctionId = 0;
        if (flags & BitField_LanguageMode_0_1_u8::kMask as u32) != 0 {
            function_id = Runtime::kStoreLookupSlot_Strict;
        } else if (flags & BitField_bool_1_1_u8::kMask as u32) != 0 {
            function_id = Runtime::kStoreLookupSlot_SloppyHoisting;
        } else {
            function_id = Runtime::kStoreLookupSlot_Sloppy;
        }
        Self::CallRuntime_Handle_Name_Register(
            this,
            function_id,
            Self::Constant_Name(this, 0),
            kInterpreterAccumulatorRegister,
        );
    }

    pub unsafe fn VisitLdar(this: *mut Self) { Self::LoadRegister(this, kInterpreterAccumulatorRegister, 0); }

    pub unsafe fn VisitStar(this: *mut Self) { Self::StoreRegister(this, 0, kInterpreterAccumulatorRegister); }

    pub unsafe fn VisitStar0(this: *mut Self) {
        BaselineAssembler::StoreRegister(
            &raw mut (*this).basm_,
            crate::src::interpreter::bytecode_register::Register::FromShortStar(bytecode::kStar0),
            kInterpreterAccumulatorRegister,
        );
    }

    pub unsafe fn VisitStar1(this: *mut Self) {
        BaselineAssembler::StoreRegister(
            &raw mut (*this).basm_,
            crate::src::interpreter::bytecode_register::Register::FromShortStar(bytecode::kStar1),
            kInterpreterAccumulatorRegister,
        );
    }

    pub unsafe fn VisitStar10(this: *mut Self) {
        BaselineAssembler::StoreRegister(
            &raw mut (*this).basm_,
            crate::src::interpreter::bytecode_register::Register::FromShortStar(bytecode::kStar10),
            kInterpreterAccumulatorRegister,
        );
    }

    pub unsafe fn VisitStar11(this: *mut Self) {
        BaselineAssembler::StoreRegister(
            &raw mut (*this).basm_,
            crate::src::interpreter::bytecode_register::Register::FromShortStar(bytecode::kStar11),
            kInterpreterAccumulatorRegister,
        );
    }

    pub unsafe fn VisitStar12(this: *mut Self) {
        BaselineAssembler::StoreRegister(
            &raw mut (*this).basm_,
            crate::src::interpreter::bytecode_register::Register::FromShortStar(bytecode::kStar12),
            kInterpreterAccumulatorRegister,
        );
    }

    pub unsafe fn VisitStar13(this: *mut Self) {
        BaselineAssembler::StoreRegister(
            &raw mut (*this).basm_,
            crate::src::interpreter::bytecode_register::Register::FromShortStar(bytecode::kStar13),
            kInterpreterAccumulatorRegister,
        );
    }

    pub unsafe fn VisitStar14(this: *mut Self) {
        BaselineAssembler::StoreRegister(
            &raw mut (*this).basm_,
            crate::src::interpreter::bytecode_register::Register::FromShortStar(bytecode::kStar14),
            kInterpreterAccumulatorRegister,
        );
    }

    pub unsafe fn VisitStar15(this: *mut Self) {
        BaselineAssembler::StoreRegister(
            &raw mut (*this).basm_,
            crate::src::interpreter::bytecode_register::Register::FromShortStar(bytecode::kStar15),
            kInterpreterAccumulatorRegister,
        );
    }

    pub unsafe fn VisitStar2(this: *mut Self) {
        BaselineAssembler::StoreRegister(
            &raw mut (*this).basm_,
            crate::src::interpreter::bytecode_register::Register::FromShortStar(bytecode::kStar2),
            kInterpreterAccumulatorRegister,
        );
    }

    pub unsafe fn VisitStar3(this: *mut Self) {
        BaselineAssembler::StoreRegister(
            &raw mut (*this).basm_,
            crate::src::interpreter::bytecode_register::Register::FromShortStar(bytecode::kStar3),
            kInterpreterAccumulatorRegister,
        );
    }

    pub unsafe fn VisitStar4(this: *mut Self) {
        BaselineAssembler::StoreRegister(
            &raw mut (*this).basm_,
            crate::src::interpreter::bytecode_register::Register::FromShortStar(bytecode::kStar4),
            kInterpreterAccumulatorRegister,
        );
    }

    pub unsafe fn VisitStar5(this: *mut Self) {
        BaselineAssembler::StoreRegister(
            &raw mut (*this).basm_,
            crate::src::interpreter::bytecode_register::Register::FromShortStar(bytecode::kStar5),
            kInterpreterAccumulatorRegister,
        );
    }

    pub unsafe fn VisitStar6(this: *mut Self) {
        BaselineAssembler::StoreRegister(
            &raw mut (*this).basm_,
            crate::src::interpreter::bytecode_register::Register::FromShortStar(bytecode::kStar6),
            kInterpreterAccumulatorRegister,
        );
    }

    pub unsafe fn VisitStar7(this: *mut Self) {
        BaselineAssembler::StoreRegister(
            &raw mut (*this).basm_,
            crate::src::interpreter::bytecode_register::Register::FromShortStar(bytecode::kStar7),
            kInterpreterAccumulatorRegister,
        );
    }

    pub unsafe fn VisitStar8(this: *mut Self) {
        BaselineAssembler::StoreRegister(
            &raw mut (*this).basm_,
            crate::src::interpreter::bytecode_register::Register::FromShortStar(bytecode::kStar8),
            kInterpreterAccumulatorRegister,
        );
    }

    pub unsafe fn VisitStar9(this: *mut Self) {
        BaselineAssembler::StoreRegister(
            &raw mut (*this).basm_,
            crate::src::interpreter::bytecode_register::Register::FromShortStar(bytecode::kStar9),
            kInterpreterAccumulatorRegister,
        );
    }

    pub unsafe fn VisitMov(this: *mut Self) {
        let mut scratch_scope = rt::room!(BaselineAssembler_ScratchRegisterScope);
        BaselineAssembler_ScratchRegisterScope::ctor(&raw mut scratch_scope, &raw mut (*this).basm_);
        let _scratch_scope = rt::guard(&raw mut scratch_scope);
        let scratch = BaselineAssembler_ScratchRegisterScope::AcquireScratch(&raw mut scratch_scope);
        Self::LoadRegister(this, scratch, 0);
        Self::StoreRegister(this, 1, scratch);
    }

    pub unsafe fn VisitGetNamedProperty(this: *mut Self) {
        if (*this).allow_sparkplug_plus_ {
            Self::CallBuiltin_441_Register_7b33(
                this,
                Self::RegisterOperand(this, 0),
                Self::Constant_Name(this, 1),
                Self::FeedbackSlotAsTagged(this, 2),
            );
        } else {
            Self::CallBuiltin_459_Register_f2e7(
                this,
                Self::RegisterOperand(this, 0),
                Self::Constant_Name(this, 1),
                Self::FeedbackSlotAsTagged(this, 2),
            );
        }
    }

    pub unsafe fn VisitGetNamedPropertyFromSuper(this: *mut Self) {
        BaselineAssembler::LoadPrototype(
            &raw mut (*this).basm_,
            LoadWithReceiverAndVectorDescriptor::LookupStartObjectRegister(),
            kInterpreterAccumulatorRegister,
        );
        Self::CallBuiltin_462_Register_d697(
            this,
            Self::RegisterOperand(this, 0),
            LoadWithReceiverAndVectorDescriptor::LookupStartObjectRegister(),
            Self::Constant_Name(this, 1),
            Self::FeedbackSlotAsTagged(this, 2),
        );
    }

    pub unsafe fn VisitGetKeyedProperty(this: *mut Self) {
        Self::CallBuiltin_467_Register_efe8(
            this,
            Self::RegisterOperand(this, 0),
            kInterpreterAccumulatorRegister,
            Self::FeedbackSlotAsTagged(this, 1),
        );
    }

    pub unsafe fn VisitGetEnumeratedKeyedProperty(this: *mut Self) {
        Self::CallBuiltin_468_Register_fb8c(
            this,
            Self::RegisterOperand(this, 0),
            kInterpreterAccumulatorRegister,
            Self::RegisterOperand(this, 1),
            Self::RegisterOperand(this, 2),
            Self::FeedbackSlotAsTagged(this, 3),
        );
    }

    pub unsafe fn VisitLdaModuleVariable(this: *mut Self) {
        let mut scratch_scope = rt::room!(BaselineAssembler_ScratchRegisterScope);
        BaselineAssembler_ScratchRegisterScope::ctor(&raw mut scratch_scope, &raw mut (*this).basm_);
        let _scratch_scope = rt::guard(&raw mut scratch_scope);
        let scratch = BaselineAssembler_ScratchRegisterScope::AcquireScratch(&raw mut scratch_scope);
        BaselineAssembler::LoadContext(&raw mut (*this).basm_, scratch);
        let cell_index = Self::Int(this, 0);
        let depth = Self::Uint(this, 1) as i32;
        BaselineAssembler::LdaModuleVariable(&raw mut (*this).basm_, scratch, cell_index, depth as u32);
    }

    pub unsafe fn VisitStaModuleVariable(this: *mut Self) {
        let cell_index = Self::Int(this, 0);
        if cell_index < 0 {
            // Not supported (probably never).
            Self::CallRuntime_Tagged_Smi(
                this,
                Runtime::kAbort,
                Smi::FromEnum_AbortReason(abort_reason::kUnsupportedModuleOperation),
            );
            BaselineAssembler::Trap(&raw mut (*this).basm_);
        }
        let value = WriteBarrierDescriptor::ValueRegister();
        let scratch = WriteBarrierDescriptor::ObjectRegister();
        BaselineAssembler::baseline_Move_Register_Register_d40a7(
            &raw mut (*this).basm_,
            value,
            kInterpreterAccumulatorRegister,
        );
        BaselineAssembler::LoadContext(&raw mut (*this).basm_, scratch);
        let depth = Self::Uint(this, 1) as i32;
        BaselineAssembler::StaModuleVariable(&raw mut (*this).basm_, scratch, value, cell_index, depth as u32);
    }

    pub unsafe fn VisitGetPrivateField(this: *mut Self) {
        let mut scratch_scope = rt::room!(BaselineAssembler_ScratchRegisterScope);
        BaselineAssembler_ScratchRegisterScope::ctor(&raw mut scratch_scope, &raw mut (*this).basm_);
        let _scratch_scope = rt::guard(&raw mut scratch_scope);
        let context = BaselineAssembler_ScratchRegisterScope::AcquireScratch(&raw mut scratch_scope);
        Self::LoadRegister(this, context, 0);
        BaselineAssembler::LdaContextSlotNoCell(
            &raw mut (*this).basm_,
            context,
            Self::ContextSlot(this, 1),
            Self::Uint(this, 2),
            baseline_assembler_compression_mode::kDefault,
            kInterpreterAccumulatorRegister,
        );
        Self::CallBuiltin_467_Register_efe8(
            this,
            Self::RegisterOperand(this, 3),
            kInterpreterAccumulatorRegister,
            Self::FeedbackSlotAsTagged(this, 4),
        );
    }

    pub unsafe fn VisitSetPrivateField(this: *mut Self) {
        let mut scratch_scope = rt::room!(BaselineAssembler_ScratchRegisterScope);
        BaselineAssembler_ScratchRegisterScope::ctor(&raw mut scratch_scope, &raw mut (*this).basm_);
        let _scratch_scope = rt::guard(&raw mut scratch_scope);
        let context = BaselineAssembler_ScratchRegisterScope::AcquireScratch(&raw mut scratch_scope);
        Self::LoadRegister(this, context, 0);
        let reg = context;
        BaselineAssembler::LdaContextSlotNoCell(
            &raw mut (*this).basm_,
            context,
            Self::ContextSlot(this, 1),
            Self::Uint(this, 2),
            baseline_assembler_compression_mode::kDefault,
            reg,
        );
        Self::CallBuiltin_487_Register_2b3a(
            this,
            Self::RegisterOperand(this, 3),
            reg,
            kInterpreterAccumulatorRegister,
            Self::FeedbackSlotAsTagged(this, 4),
        );
    }

    pub unsafe fn VisitSetPrototypeProperties(this: *mut Self) {
        let mut scratch_scope = rt::room!(BaselineAssembler_ScratchRegisterScope);
        BaselineAssembler_ScratchRegisterScope::ctor(&raw mut scratch_scope, &raw mut (*this).basm_);
        let _scratch_scope = rt::guard(&raw mut scratch_scope);
        let feedback_array = BaselineAssembler_ScratchRegisterScope::AcquireScratch(&raw mut scratch_scope);
        Self::LoadClosureFeedbackArray(this, feedback_array);
        Self::CallRuntime_Register_09ac(
            this,
            Runtime::kSetPrototypeProperties,
            kInterpreterAccumulatorRegister,
            Self::Constant_ObjectBoilerplateDescription(this, 0),
            feedback_array,
            Self::FeedbackSlotAsSmi(this, 1),
        );
    }

    pub unsafe fn VisitSetNamedProperty(this: *mut Self) {
        // StoreIC is currently a base class for multiple property store operations
        // and contains mixed logic for named and keyed, set and define operations,
        // the paths are controlled by feedback.
        // TODO(v8:12548): refactor SetNamedIC as a subclass of StoreIC, which can be
        // called here.
        Self::CallBuiltin_477_Register_2bf0(
            this,
            Self::RegisterOperand(this, 0),
            Self::Constant_Name(this, 1),
            kInterpreterAccumulatorRegister,
            Self::FeedbackSlotAsTagged(this, 2),
        );
    }

    pub unsafe fn VisitDefineNamedOwnProperty(this: *mut Self) {
        Self::CallBuiltin_480_Register_e016(
            this,
            Self::RegisterOperand(this, 0),
            Self::Constant_Name(this, 1),
            kInterpreterAccumulatorRegister,
            Self::FeedbackSlotAsTagged(this, 2),
        );
    }

    pub unsafe fn VisitDefineNamedOwnPropertyInLiteral(this: *mut Self) {
        Self::CallBuiltin_483_Register_67bc(
            this,
            Self::RegisterOperand(this, 0),
            Self::Constant_Name(this, 1),
            kInterpreterAccumulatorRegister,
            Self::FeedbackSlotAsTagged(this, 2),
        );
    }

    pub unsafe fn VisitSetKeyedProperty(this: *mut Self) {
        // KeyedStoreIC is currently a base class for multiple keyed property store
        // operations and contains mixed logic for set and define operations,
        // the paths are controlled by feedback.
        // TODO(v8:12548): refactor SetKeyedIC as a subclass of KeyedStoreIC, which
        // can be called here.
        Self::CallBuiltin_487_Register_c78b(
            this,
            Self::RegisterOperand(this, 0),
            Self::RegisterOperand(this, 1),
            kInterpreterAccumulatorRegister,
            Self::FeedbackSlotAsTagged(this, 2),
        );
    }

    pub unsafe fn VisitDefineKeyedOwnProperty(this: *mut Self) {
        Self::CallBuiltin_490_Register_fce1(
            this,
            Self::RegisterOperand(this, 0),
            Self::RegisterOperand(this, 1),
            kInterpreterAccumulatorRegister,
            Self::Flag8AsSmi(this, 2),
            Self::FeedbackSlotAsTagged(this, 3),
        );
    }

    pub unsafe fn VisitStaInArrayLiteral(this: *mut Self) {
        Self::CallBuiltin_492_Register_fafd(
            this,
            Self::RegisterOperand(this, 0),
            Self::RegisterOperand(this, 1),
            kInterpreterAccumulatorRegister,
            Self::FeedbackSlotAsTagged(this, 2),
        );
    }

    pub unsafe fn VisitDefineKeyedOwnPropertyInLiteral(this: *mut Self) {
        // Here we should save the accumulator, since
        // DefineKeyedOwnPropertyInLiteral doesn't write the accumulator, but
        // Runtime::kDefineKeyedOwnPropertyInLiteral returns the value that we got
        // from the accumulator so this still works.
        Self::CallRuntime_Register_0593(
            this,
            Runtime::kDefineKeyedOwnPropertyInLiteral,
            Self::RegisterOperand(this, 0),
            Self::RegisterOperand(this, 1),
            kInterpreterAccumulatorRegister,
            Self::Flag8AsSmi(this, 2),
            Self::FeedbackVector(this),
            Self::FeedbackSlotAsTagged(this, 3),
        );
    }

    pub unsafe fn VisitAdd(this: *mut Self) {
        let mut feedback_index_offset =
            BytecodeArrayIterator::GetEmbeddedFeedbackOffset(Self::iterator(this), kEmbeddedFeedbackOperandIndex);
        let mut feedback_type =
            BinaryOperationFeedback::DecodeTypeIndex(Self::EmbeddedFeedback(this, kEmbeddedFeedbackOperandIndex));
        if BaselineCompiler_VisitAdd_Lambda::call_Register_Register(
            &BaselineCompiler_VisitAdd_Lambda {
                this_: this,
                feedback_type: &raw mut feedback_type,
                feedback_index_offset: &raw mut feedback_index_offset,
            },
            Self::RegisterOperand(this, 0),
            kInterpreterAccumulatorRegister,
        ) {
            return;
        }
        if (*this).allow_sparkplug_plus_ {
            match feedback_type {
                BinaryOperationFeedback::kNone => {
                    Self::CallBuiltin_555_Register_Register_i32(
                        this,
                        Self::RegisterOperand(this, 0),
                        kInterpreterAccumulatorRegister,
                        feedback_index_offset,
                    );
                }
                BinaryOperationFeedback::kSignedSmall => {
                    Self::CallBuiltin_556_Register_Register_i32(
                        this,
                        Self::RegisterOperand(this, 0),
                        kInterpreterAccumulatorRegister,
                        feedback_index_offset,
                    );
                }
                BinaryOperationFeedback::kNumber => {
                    Self::CallBuiltin_557_Register_Register_i32(
                        this,
                        Self::RegisterOperand(this, 0),
                        kInterpreterAccumulatorRegister,
                        feedback_index_offset,
                    );
                }
                BinaryOperationFeedback::kString => {
                    Self::CallBuiltin_558_Register_Register_i32(
                        this,
                        Self::RegisterOperand(this, 0),
                        kInterpreterAccumulatorRegister,
                        feedback_index_offset,
                    );
                }
                _ => {
                    Self::CallBuiltin_554_Register_Register_i32(
                        this,
                        Self::RegisterOperand(this, 0),
                        kInterpreterAccumulatorRegister,
                        feedback_index_offset,
                    );
                }
            }
        } else {
            Self::CallBuiltin_554_Register_Register_i32(
                this,
                Self::RegisterOperand(this, 0),
                kInterpreterAccumulatorRegister,
                feedback_index_offset,
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BaselineCompiler_VisitAdd_Lambda {
    pub this_: *mut BaselineCompiler,
    pub feedback_type: *mut BinaryOperationFeedback_Type,
    pub feedback_index_offset: *mut i32,
}

impl BaselineCompiler_VisitAdd_Lambda {
    #[inline]
    pub unsafe fn call_Register_Register(
        this: *const Self,
        lhs: crate::src::interpreter::bytecode_register::Register,
        rhs: Register,
    ) -> bool {
        false
    }
}

impl BaselineCompiler {
    pub unsafe fn VisitAdd_StringConstant_Internalize(this: *mut Self) {
        let flags = Self::Flag8(this, 2) as u8;
        let as_variant = flags;
        if as_variant == add_string_constant_and_internalize_variant::kLhsIsStringConstant {
            Self::CallBuiltin_633_Register_Register_u32(
                this,
                Self::RegisterOperand(this, 0),
                kInterpreterAccumulatorRegister,
                Self::FeedbackSlot(this, 1),
            );
        } else {
            Self::CallBuiltin_635_Register_Register_u32(
                this,
                Self::RegisterOperand(this, 0),
                kInterpreterAccumulatorRegister,
                Self::FeedbackSlot(this, 1),
            );
        }
    }

    pub unsafe fn VisitSub(this: *mut Self) {
        let mut feedback_index_offset =
            BytecodeArrayIterator::GetEmbeddedFeedbackOffset(Self::iterator(this), kEmbeddedFeedbackOperandIndex);
        let mut feedback_type =
            BinaryOperationFeedback::DecodeTypeIndex(Self::EmbeddedFeedback(this, kEmbeddedFeedbackOperandIndex));
        if BaselineCompiler_VisitSub_Lambda::call_Register_Register(
            &BaselineCompiler_VisitSub_Lambda {
                this_: this,
                feedback_type: &raw mut feedback_type,
                feedback_index_offset: &raw mut feedback_index_offset,
            },
            Self::RegisterOperand(this, 0),
            kInterpreterAccumulatorRegister,
        ) {
            return;
        }
        if (*this).allow_sparkplug_plus_ {
            match feedback_type {
                BinaryOperationFeedback::kNone => {
                    Self::CallBuiltin_561_Register_Register_i32(
                        this,
                        Self::RegisterOperand(this, 0),
                        kInterpreterAccumulatorRegister,
                        feedback_index_offset,
                    );
                }
                BinaryOperationFeedback::kSignedSmall => {
                    Self::CallBuiltin_562_Register_Register_i32(
                        this,
                        Self::RegisterOperand(this, 0),
                        kInterpreterAccumulatorRegister,
                        feedback_index_offset,
                    );
                }
                BinaryOperationFeedback::kNumber => {
                    Self::CallBuiltin_563_Register_Register_i32(
                        this,
                        Self::RegisterOperand(this, 0),
                        kInterpreterAccumulatorRegister,
                        feedback_index_offset,
                    );
                }
                _ => {
                    Self::CallBuiltin_560_Register_Register_i32(
                        this,
                        Self::RegisterOperand(this, 0),
                        kInterpreterAccumulatorRegister,
                        feedback_index_offset,
                    );
                }
            }
        } else {
            Self::CallBuiltin_560_Register_Register_i32(
                this,
                Self::RegisterOperand(this, 0),
                kInterpreterAccumulatorRegister,
                feedback_index_offset,
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BaselineCompiler_VisitSub_Lambda {
    pub this_: *mut BaselineCompiler,
    pub feedback_type: *mut BinaryOperationFeedback_Type,
    pub feedback_index_offset: *mut i32,
}

impl BaselineCompiler_VisitSub_Lambda {
    #[inline]
    pub unsafe fn call_Register_Register(
        this: *const Self,
        lhs: crate::src::interpreter::bytecode_register::Register,
        rhs: Register,
    ) -> bool {
        false
    }
}

impl BaselineCompiler {
    pub unsafe fn VisitMul(this: *mut Self) {
        let mut feedback_index_offset =
            BytecodeArrayIterator::GetEmbeddedFeedbackOffset(Self::iterator(this), kEmbeddedFeedbackOperandIndex);
        let mut feedback_type =
            BinaryOperationFeedback::DecodeTypeIndex(Self::EmbeddedFeedback(this, kEmbeddedFeedbackOperandIndex));
        if BaselineCompiler_VisitMul_Lambda::call_Register_Register(
            &BaselineCompiler_VisitMul_Lambda {
                this_: this,
                feedback_type: &raw mut feedback_type,
                feedback_index_offset: &raw mut feedback_index_offset,
            },
            Self::RegisterOperand(this, 0),
            kInterpreterAccumulatorRegister,
        ) {
            return;
        }
        if (*this).allow_sparkplug_plus_ {
            match feedback_type {
                BinaryOperationFeedback::kNone => {
                    Self::CallBuiltin_566_Register_Register_i32(
                        this,
                        Self::RegisterOperand(this, 0),
                        kInterpreterAccumulatorRegister,
                        feedback_index_offset,
                    );
                }
                BinaryOperationFeedback::kSignedSmall => {
                    Self::CallBuiltin_567_Register_Register_i32(
                        this,
                        Self::RegisterOperand(this, 0),
                        kInterpreterAccumulatorRegister,
                        feedback_index_offset,
                    );
                }
                BinaryOperationFeedback::kNumber => {
                    Self::CallBuiltin_568_Register_Register_i32(
                        this,
                        Self::RegisterOperand(this, 0),
                        kInterpreterAccumulatorRegister,
                        feedback_index_offset,
                    );
                }
                _ => {
                    Self::CallBuiltin_565_Register_Register_i32(
                        this,
                        Self::RegisterOperand(this, 0),
                        kInterpreterAccumulatorRegister,
                        feedback_index_offset,
                    );
                }
            }
        } else {
            Self::CallBuiltin_565_Register_Register_i32(
                this,
                Self::RegisterOperand(this, 0),
                kInterpreterAccumulatorRegister,
                feedback_index_offset,
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BaselineCompiler_VisitMul_Lambda {
    pub this_: *mut BaselineCompiler,
    pub feedback_type: *mut BinaryOperationFeedback_Type,
    pub feedback_index_offset: *mut i32,
}

impl BaselineCompiler_VisitMul_Lambda {
    #[inline]
    pub unsafe fn call_Register_Register(
        this: *const Self,
        lhs: crate::src::interpreter::bytecode_register::Register,
        rhs: Register,
    ) -> bool {
        false
    }
}

impl BaselineCompiler {
    pub unsafe fn VisitDiv(this: *mut Self) {
        let mut feedback_index_offset =
            BytecodeArrayIterator::GetEmbeddedFeedbackOffset(Self::iterator(this), kEmbeddedFeedbackOperandIndex);
        let mut feedback_type =
            BinaryOperationFeedback::DecodeTypeIndex(Self::EmbeddedFeedback(this, kEmbeddedFeedbackOperandIndex));
        if BaselineCompiler_VisitDiv_Lambda::call_Register_Register(
            &BaselineCompiler_VisitDiv_Lambda {
                this_: this,
                feedback_type: &raw mut feedback_type,
                feedback_index_offset: &raw mut feedback_index_offset,
            },
            Self::RegisterOperand(this, 0),
            kInterpreterAccumulatorRegister,
        ) {
            return;
        }
        if (*this).allow_sparkplug_plus_ {
            match feedback_type {
                BinaryOperationFeedback::kNone => {
                    Self::CallBuiltin_571_Register_Register_i32(
                        this,
                        Self::RegisterOperand(this, 0),
                        kInterpreterAccumulatorRegister,
                        feedback_index_offset,
                    );
                }
                BinaryOperationFeedback::kSignedSmall => {
                    Self::CallBuiltin_572_Register_Register_i32(
                        this,
                        Self::RegisterOperand(this, 0),
                        kInterpreterAccumulatorRegister,
                        feedback_index_offset,
                    );
                }
                BinaryOperationFeedback::kNumber => {
                    Self::CallBuiltin_573_Register_Register_i32(
                        this,
                        Self::RegisterOperand(this, 0),
                        kInterpreterAccumulatorRegister,
                        feedback_index_offset,
                    );
                }
                _ => {
                    Self::CallBuiltin_570_Register_Register_i32(
                        this,
                        Self::RegisterOperand(this, 0),
                        kInterpreterAccumulatorRegister,
                        feedback_index_offset,
                    );
                }
            }
        } else {
            Self::CallBuiltin_570_Register_Register_i32(
                this,
                Self::RegisterOperand(this, 0),
                kInterpreterAccumulatorRegister,
                feedback_index_offset,
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BaselineCompiler_VisitDiv_Lambda {
    pub this_: *mut BaselineCompiler,
    pub feedback_type: *mut BinaryOperationFeedback_Type,
    pub feedback_index_offset: *mut i32,
}

impl BaselineCompiler_VisitDiv_Lambda {
    #[inline]
    pub unsafe fn call_Register_Register(
        this: *const Self,
        lhs: crate::src::interpreter::bytecode_register::Register,
        rhs: Register,
    ) -> bool {
        false
    }
}

impl BaselineCompiler {
    pub unsafe fn VisitMod(this: *mut Self) {
        let mut feedback_index_offset =
            BytecodeArrayIterator::GetEmbeddedFeedbackOffset(Self::iterator(this), kEmbeddedFeedbackOperandIndex);
        let mut feedback_type =
            BinaryOperationFeedback::DecodeTypeIndex(Self::EmbeddedFeedback(this, kEmbeddedFeedbackOperandIndex));
        if BaselineCompiler_VisitMod_Lambda::call_Register_Register(
            &BaselineCompiler_VisitMod_Lambda {
                this_: this,
                feedback_type: &raw mut feedback_type,
                feedback_index_offset: &raw mut feedback_index_offset,
            },
            Self::RegisterOperand(this, 0),
            kInterpreterAccumulatorRegister,
        ) {
            return;
        }
        if (*this).allow_sparkplug_plus_ {
            match feedback_type {
                BinaryOperationFeedback::kNone => {
                    Self::CallBuiltin_576_Register_Register_i32(
                        this,
                        Self::RegisterOperand(this, 0),
                        kInterpreterAccumulatorRegister,
                        feedback_index_offset,
                    );
                }
                BinaryOperationFeedback::kSignedSmall => {
                    Self::CallBuiltin_577_Register_Register_i32(
                        this,
                        Self::RegisterOperand(this, 0),
                        kInterpreterAccumulatorRegister,
                        feedback_index_offset,
                    );
                }
                BinaryOperationFeedback::kNumber => {
                    Self::CallBuiltin_578_Register_Register_i32(
                        this,
                        Self::RegisterOperand(this, 0),
                        kInterpreterAccumulatorRegister,
                        feedback_index_offset,
                    );
                }
                _ => {
                    Self::CallBuiltin_575_Register_Register_i32(
                        this,
                        Self::RegisterOperand(this, 0),
                        kInterpreterAccumulatorRegister,
                        feedback_index_offset,
                    );
                }
            }
        } else {
            Self::CallBuiltin_575_Register_Register_i32(
                this,
                Self::RegisterOperand(this, 0),
                kInterpreterAccumulatorRegister,
                feedback_index_offset,
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BaselineCompiler_VisitMod_Lambda {
    pub this_: *mut BaselineCompiler,
    pub feedback_type: *mut BinaryOperationFeedback_Type,
    pub feedback_index_offset: *mut i32,
}

impl BaselineCompiler_VisitMod_Lambda {
    #[inline]
    pub unsafe fn call_Register_Register(
        this: *const Self,
        lhs: crate::src::interpreter::bytecode_register::Register,
        rhs: Register,
    ) -> bool {
        false
    }
}

impl BaselineCompiler {
    pub unsafe fn BuildExponentiate_613_Register_Tagged_Smi(this: *mut Self, lhs: Register, rhs: Tagged_Smi) {
        let feedback_index_offset =
            BytecodeArrayIterator::GetEmbeddedFeedbackOffset(Self::iterator(this), kEmbeddedFeedbackOperandIndex);
        if (*this).allow_sparkplug_plus_ {
            match BinaryOperationFeedback::DecodeTypeIndex(Self::EmbeddedFeedback(this, kEmbeddedFeedbackOperandIndex))
            {
                BinaryOperationFeedback::kNone => {
                    Self::CallBuiltin_581_Register_Tagged_Smi_i32(this, lhs, rhs, feedback_index_offset);
                    return;
                }
                BinaryOperationFeedback::kSignedSmall | BinaryOperationFeedback::kNumber => {
                    Self::CallBuiltin_582_Register_Tagged_Smi_i32(this, lhs, rhs, feedback_index_offset);
                    return;
                }
                _ => {}
            }
        }
        Self::CallBuiltin_613_Register_Tagged_Smi_i32(this, lhs, rhs, feedback_index_offset);
    }

    pub unsafe fn BuildExponentiate_580_Register_Register(
        this: *mut Self,
        lhs: crate::src::interpreter::bytecode_register::Register,
        rhs: Register,
    ) {
        let feedback_index_offset =
            BytecodeArrayIterator::GetEmbeddedFeedbackOffset(Self::iterator(this), kEmbeddedFeedbackOperandIndex);
        if (*this).allow_sparkplug_plus_ {
            match BinaryOperationFeedback::DecodeTypeIndex(Self::EmbeddedFeedback(this, kEmbeddedFeedbackOperandIndex))
            {
                BinaryOperationFeedback::kNone => {
                    Self::CallBuiltin_581_Register_Register_i32(this, lhs, rhs, feedback_index_offset);
                    return;
                }
                BinaryOperationFeedback::kSignedSmall | BinaryOperationFeedback::kNumber => {
                    Self::CallBuiltin_582_Register_Register_i32(this, lhs, rhs, feedback_index_offset);
                    return;
                }
                _ => {}
            }
        }
        Self::CallBuiltin_580_Register_Register_i32(this, lhs, rhs, feedback_index_offset);
    }

    pub unsafe fn VisitExp(this: *mut Self) {
        Self::BuildExponentiate_580_Register_Register(
            this,
            Self::RegisterOperand(this, 0),
            kInterpreterAccumulatorRegister,
        );
    }

    pub unsafe fn VisitBitwiseOr(this: *mut Self) {
        let mut feedback_index_offset =
            BytecodeArrayIterator::GetEmbeddedFeedbackOffset(Self::iterator(this), kEmbeddedFeedbackOperandIndex);
        let mut feedback_type =
            BinaryOperationFeedback::DecodeTypeIndex(Self::EmbeddedFeedback(this, kEmbeddedFeedbackOperandIndex));
        if BaselineCompiler_VisitBitwiseOr_Lambda::call_Register_Register(
            &BaselineCompiler_VisitBitwiseOr_Lambda {
                this_: this,
                feedback_type: &raw mut feedback_type,
                feedback_index_offset: &raw mut feedback_index_offset,
            },
            Self::RegisterOperand(this, 0),
            kInterpreterAccumulatorRegister,
        ) {
            return;
        }
        if (*this).allow_sparkplug_plus_ {
            match feedback_type {
                BinaryOperationFeedback::kNone => {
                    Self::CallBuiltin_589_Register_Register_i32(
                        this,
                        Self::RegisterOperand(this, 0),
                        kInterpreterAccumulatorRegister,
                        feedback_index_offset,
                    );
                }
                BinaryOperationFeedback::kSignedSmall => {
                    Self::CallBuiltin_590_Register_Register_i32(
                        this,
                        Self::RegisterOperand(this, 0),
                        kInterpreterAccumulatorRegister,
                        feedback_index_offset,
                    );
                }
                _ => {
                    Self::CallBuiltin_588_Register_Register_i32(
                        this,
                        Self::RegisterOperand(this, 0),
                        kInterpreterAccumulatorRegister,
                        feedback_index_offset,
                    );
                }
            }
        } else {
            Self::CallBuiltin_588_Register_Register_i32(
                this,
                Self::RegisterOperand(this, 0),
                kInterpreterAccumulatorRegister,
                feedback_index_offset,
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BaselineCompiler_VisitBitwiseOr_Lambda {
    pub this_: *mut BaselineCompiler,
    pub feedback_type: *mut BinaryOperationFeedback_Type,
    pub feedback_index_offset: *mut i32,
}

impl BaselineCompiler_VisitBitwiseOr_Lambda {
    #[inline]
    pub unsafe fn call_Register_Register(
        this: *const Self,
        lhs: crate::src::interpreter::bytecode_register::Register,
        rhs: Register,
    ) -> bool {
        false
    }
}

impl BaselineCompiler {
    pub unsafe fn VisitBitwiseXor(this: *mut Self) {
        let mut feedback_index_offset =
            BytecodeArrayIterator::GetEmbeddedFeedbackOffset(Self::iterator(this), kEmbeddedFeedbackOperandIndex);
        let mut feedback_type =
            BinaryOperationFeedback::DecodeTypeIndex(Self::EmbeddedFeedback(this, kEmbeddedFeedbackOperandIndex));
        if BaselineCompiler_VisitBitwiseXor_Lambda::call_Register_Register(
            &BaselineCompiler_VisitBitwiseXor_Lambda {
                this_: this,
                feedback_type: &raw mut feedback_type,
                feedback_index_offset: &raw mut feedback_index_offset,
            },
            Self::RegisterOperand(this, 0),
            kInterpreterAccumulatorRegister,
        ) {
            return;
        }
        if (*this).allow_sparkplug_plus_ {
            match feedback_type {
                BinaryOperationFeedback::kNone => {
                    Self::CallBuiltin_593_Register_Register_i32(
                        this,
                        Self::RegisterOperand(this, 0),
                        kInterpreterAccumulatorRegister,
                        feedback_index_offset,
                    );
                }
                BinaryOperationFeedback::kSignedSmall => {
                    Self::CallBuiltin_594_Register_Register_i32(
                        this,
                        Self::RegisterOperand(this, 0),
                        kInterpreterAccumulatorRegister,
                        feedback_index_offset,
                    );
                }
                _ => {
                    Self::CallBuiltin_592_Register_Register_i32(
                        this,
                        Self::RegisterOperand(this, 0),
                        kInterpreterAccumulatorRegister,
                        feedback_index_offset,
                    );
                }
            }
        } else {
            Self::CallBuiltin_592_Register_Register_i32(
                this,
                Self::RegisterOperand(this, 0),
                kInterpreterAccumulatorRegister,
                feedback_index_offset,
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BaselineCompiler_VisitBitwiseXor_Lambda {
    pub this_: *mut BaselineCompiler,
    pub feedback_type: *mut BinaryOperationFeedback_Type,
    pub feedback_index_offset: *mut i32,
}

impl BaselineCompiler_VisitBitwiseXor_Lambda {
    #[inline]
    pub unsafe fn call_Register_Register(
        this: *const Self,
        lhs: crate::src::interpreter::bytecode_register::Register,
        rhs: Register,
    ) -> bool {
        false
    }
}

impl BaselineCompiler {
    pub unsafe fn VisitBitwiseAnd(this: *mut Self) {
        let mut feedback_index_offset =
            BytecodeArrayIterator::GetEmbeddedFeedbackOffset(Self::iterator(this), kEmbeddedFeedbackOperandIndex);
        let mut feedback_type =
            BinaryOperationFeedback::DecodeTypeIndex(Self::EmbeddedFeedback(this, kEmbeddedFeedbackOperandIndex));
        if BaselineCompiler_VisitBitwiseAnd_Lambda::call_Register_Register(
            &BaselineCompiler_VisitBitwiseAnd_Lambda {
                this_: this,
                feedback_type: &raw mut feedback_type,
                feedback_index_offset: &raw mut feedback_index_offset,
            },
            Self::RegisterOperand(this, 0),
            kInterpreterAccumulatorRegister,
        ) {
            return;
        }
        if (*this).allow_sparkplug_plus_ {
            match feedback_type {
                BinaryOperationFeedback::kNone => {
                    Self::CallBuiltin_585_Register_Register_i32(
                        this,
                        Self::RegisterOperand(this, 0),
                        kInterpreterAccumulatorRegister,
                        feedback_index_offset,
                    );
                }
                BinaryOperationFeedback::kSignedSmall => {
                    Self::CallBuiltin_586_Register_Register_i32(
                        this,
                        Self::RegisterOperand(this, 0),
                        kInterpreterAccumulatorRegister,
                        feedback_index_offset,
                    );
                }
                _ => {
                    Self::CallBuiltin_584_Register_Register_i32(
                        this,
                        Self::RegisterOperand(this, 0),
                        kInterpreterAccumulatorRegister,
                        feedback_index_offset,
                    );
                }
            }
        } else {
            Self::CallBuiltin_584_Register_Register_i32(
                this,
                Self::RegisterOperand(this, 0),
                kInterpreterAccumulatorRegister,
                feedback_index_offset,
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BaselineCompiler_VisitBitwiseAnd_Lambda {
    pub this_: *mut BaselineCompiler,
    pub feedback_type: *mut BinaryOperationFeedback_Type,
    pub feedback_index_offset: *mut i32,
}

impl BaselineCompiler_VisitBitwiseAnd_Lambda {
    #[inline]
    pub unsafe fn call_Register_Register(
        this: *const Self,
        lhs: crate::src::interpreter::bytecode_register::Register,
        rhs: Register,
    ) -> bool {
        false
    }
}

impl BaselineCompiler {
    pub unsafe fn VisitShiftLeft(this: *mut Self) {
        let mut feedback_index_offset =
            BytecodeArrayIterator::GetEmbeddedFeedbackOffset(Self::iterator(this), kEmbeddedFeedbackOperandIndex);
        let mut feedback_type =
            BinaryOperationFeedback::DecodeTypeIndex(Self::EmbeddedFeedback(this, kEmbeddedFeedbackOperandIndex));
        if BaselineCompiler_VisitShiftLeft_Lambda::call_Register_Register(
            &BaselineCompiler_VisitShiftLeft_Lambda {
                this_: this,
                feedback_type: &raw mut feedback_type,
                feedback_index_offset: &raw mut feedback_index_offset,
            },
            Self::RegisterOperand(this, 0),
            kInterpreterAccumulatorRegister,
        ) {
            return;
        }
        if (*this).allow_sparkplug_plus_ {
            match feedback_type {
                BinaryOperationFeedback::kNone => {
                    Self::CallBuiltin_597_Register_Register_i32(
                        this,
                        Self::RegisterOperand(this, 0),
                        kInterpreterAccumulatorRegister,
                        feedback_index_offset,
                    );
                }
                BinaryOperationFeedback::kSignedSmall => {
                    Self::CallBuiltin_598_Register_Register_i32(
                        this,
                        Self::RegisterOperand(this, 0),
                        kInterpreterAccumulatorRegister,
                        feedback_index_offset,
                    );
                }
                _ => {
                    Self::CallBuiltin_596_Register_Register_i32(
                        this,
                        Self::RegisterOperand(this, 0),
                        kInterpreterAccumulatorRegister,
                        feedback_index_offset,
                    );
                }
            }
        } else {
            Self::CallBuiltin_596_Register_Register_i32(
                this,
                Self::RegisterOperand(this, 0),
                kInterpreterAccumulatorRegister,
                feedback_index_offset,
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BaselineCompiler_VisitShiftLeft_Lambda {
    pub this_: *mut BaselineCompiler,
    pub feedback_type: *mut BinaryOperationFeedback_Type,
    pub feedback_index_offset: *mut i32,
}

impl BaselineCompiler_VisitShiftLeft_Lambda {
    #[inline]
    pub unsafe fn call_Register_Register(
        this: *const Self,
        lhs: crate::src::interpreter::bytecode_register::Register,
        rhs: Register,
    ) -> bool {
        false
    }
}

impl BaselineCompiler {
    pub unsafe fn VisitShiftRight(this: *mut Self) {
        let mut feedback_index_offset =
            BytecodeArrayIterator::GetEmbeddedFeedbackOffset(Self::iterator(this), kEmbeddedFeedbackOperandIndex);
        let mut feedback_type =
            BinaryOperationFeedback::DecodeTypeIndex(Self::EmbeddedFeedback(this, kEmbeddedFeedbackOperandIndex));
        if BaselineCompiler_VisitShiftRight_Lambda::call_Register_Register(
            &BaselineCompiler_VisitShiftRight_Lambda {
                this_: this,
                feedback_type: &raw mut feedback_type,
                feedback_index_offset: &raw mut feedback_index_offset,
            },
            Self::RegisterOperand(this, 0),
            kInterpreterAccumulatorRegister,
        ) {
            return;
        }
        if (*this).allow_sparkplug_plus_ {
            match feedback_type {
                BinaryOperationFeedback::kNone => {
                    Self::CallBuiltin_601_Register_Register_i32(
                        this,
                        Self::RegisterOperand(this, 0),
                        kInterpreterAccumulatorRegister,
                        feedback_index_offset,
                    );
                }
                BinaryOperationFeedback::kSignedSmall => {
                    Self::CallBuiltin_602_Register_Register_i32(
                        this,
                        Self::RegisterOperand(this, 0),
                        kInterpreterAccumulatorRegister,
                        feedback_index_offset,
                    );
                }
                _ => {
                    Self::CallBuiltin_600_Register_Register_i32(
                        this,
                        Self::RegisterOperand(this, 0),
                        kInterpreterAccumulatorRegister,
                        feedback_index_offset,
                    );
                }
            }
        } else {
            Self::CallBuiltin_600_Register_Register_i32(
                this,
                Self::RegisterOperand(this, 0),
                kInterpreterAccumulatorRegister,
                feedback_index_offset,
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BaselineCompiler_VisitShiftRight_Lambda {
    pub this_: *mut BaselineCompiler,
    pub feedback_type: *mut BinaryOperationFeedback_Type,
    pub feedback_index_offset: *mut i32,
}

impl BaselineCompiler_VisitShiftRight_Lambda {
    #[inline]
    pub unsafe fn call_Register_Register(
        this: *const Self,
        lhs: crate::src::interpreter::bytecode_register::Register,
        rhs: Register,
    ) -> bool {
        false
    }
}

impl BaselineCompiler {
    pub unsafe fn VisitShiftRightLogical(this: *mut Self) {
        let mut feedback_index_offset =
            BytecodeArrayIterator::GetEmbeddedFeedbackOffset(Self::iterator(this), kEmbeddedFeedbackOperandIndex);
        let mut feedback_type =
            BinaryOperationFeedback::DecodeTypeIndex(Self::EmbeddedFeedback(this, kEmbeddedFeedbackOperandIndex));
        if BaselineCompiler_VisitShiftRightLogical_Lambda::call_Register_Register(
            &BaselineCompiler_VisitShiftRightLogical_Lambda {
                this_: this,
                feedback_type: &raw mut feedback_type,
                feedback_index_offset: &raw mut feedback_index_offset,
            },
            Self::RegisterOperand(this, 0),
            kInterpreterAccumulatorRegister,
        ) {
            return;
        }
        if (*this).allow_sparkplug_plus_ {
            match feedback_type {
                BinaryOperationFeedback::kNone => {
                    Self::CallBuiltin_605_Register_Register_i32(
                        this,
                        Self::RegisterOperand(this, 0),
                        kInterpreterAccumulatorRegister,
                        feedback_index_offset,
                    );
                }
                BinaryOperationFeedback::kSignedSmall => {
                    Self::CallBuiltin_606_Register_Register_i32(
                        this,
                        Self::RegisterOperand(this, 0),
                        kInterpreterAccumulatorRegister,
                        feedback_index_offset,
                    );
                }
                _ => {
                    Self::CallBuiltin_604_Register_Register_i32(
                        this,
                        Self::RegisterOperand(this, 0),
                        kInterpreterAccumulatorRegister,
                        feedback_index_offset,
                    );
                }
            }
        } else {
            Self::CallBuiltin_604_Register_Register_i32(
                this,
                Self::RegisterOperand(this, 0),
                kInterpreterAccumulatorRegister,
                feedback_index_offset,
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BaselineCompiler_VisitShiftRightLogical_Lambda {
    pub this_: *mut BaselineCompiler,
    pub feedback_type: *mut BinaryOperationFeedback_Type,
    pub feedback_index_offset: *mut i32,
}

impl BaselineCompiler_VisitShiftRightLogical_Lambda {
    #[inline]
    pub unsafe fn call_Register_Register(
        this: *const Self,
        lhs: crate::src::interpreter::bytecode_register::Register,
        rhs: Register,
    ) -> bool {
        false
    }
}

impl BaselineCompiler {
    pub unsafe fn VisitAddSmi(this: *mut Self) {
        let mut feedback_index_offset =
            BytecodeArrayIterator::GetEmbeddedFeedbackOffset(Self::iterator(this), kEmbeddedFeedbackOperandIndex);
        let mut feedback_type =
            BinaryOperationFeedback::DecodeTypeIndex(Self::EmbeddedFeedback(this, kEmbeddedFeedbackOperandIndex));
        if BaselineCompiler_VisitAddSmi_Lambda::call_Register_Tagged_Smi(
            &BaselineCompiler_VisitAddSmi_Lambda {
                this_: this,
                feedback_type: &raw mut feedback_type,
                feedback_index_offset: &raw mut feedback_index_offset,
            },
            kInterpreterAccumulatorRegister,
            Self::IntAsSmi(this, 0),
        ) {
            return;
        }
        if (*this).allow_sparkplug_plus_ {
            match feedback_type {
                BinaryOperationFeedback::kNone => {
                    Self::CallBuiltin_555_Register_Tagged_Smi_i32(
                        this,
                        kInterpreterAccumulatorRegister,
                        Self::IntAsSmi(this, 0),
                        feedback_index_offset,
                    );
                }
                BinaryOperationFeedback::kSignedSmall => {
                    Self::CallBuiltin_556_Register_Tagged_Smi_i32(
                        this,
                        kInterpreterAccumulatorRegister,
                        Self::IntAsSmi(this, 0),
                        feedback_index_offset,
                    );
                }
                BinaryOperationFeedback::kNumber => {
                    Self::CallBuiltin_557_Register_Tagged_Smi_i32(
                        this,
                        kInterpreterAccumulatorRegister,
                        Self::IntAsSmi(this, 0),
                        feedback_index_offset,
                    );
                }
                BinaryOperationFeedback::kString => {
                    Self::CallBuiltin_558_Register_Tagged_Smi_i32(
                        this,
                        kInterpreterAccumulatorRegister,
                        Self::IntAsSmi(this, 0),
                        feedback_index_offset,
                    );
                }
                _ => {
                    Self::CallBuiltin_608_Register_Tagged_Smi_i32(
                        this,
                        kInterpreterAccumulatorRegister,
                        Self::IntAsSmi(this, 0),
                        feedback_index_offset,
                    );
                }
            }
        } else {
            Self::CallBuiltin_608_Register_Tagged_Smi_i32(
                this,
                kInterpreterAccumulatorRegister,
                Self::IntAsSmi(this, 0),
                feedback_index_offset,
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BaselineCompiler_VisitAddSmi_Lambda {
    pub this_: *mut BaselineCompiler,
    pub feedback_type: *mut BinaryOperationFeedback_Type,
    pub feedback_index_offset: *mut i32,
}

impl BaselineCompiler_VisitAddSmi_Lambda {
    #[inline]
    pub unsafe fn call_Register_Tagged_Smi(this: *const Self, lhs: Register, rhs: Tagged_Smi) -> bool {
        BaselineCompiler::TryEmitInlineSmiBinaryOperation_0_556_608(
            (*this).this_,
            *(*this).feedback_type,
            *(*this).feedback_index_offset,
            lhs,
            rhs,
        )
    }
}

impl BaselineCompiler {
    pub unsafe fn VisitSubSmi(this: *mut Self) {
        let mut feedback_index_offset =
            BytecodeArrayIterator::GetEmbeddedFeedbackOffset(Self::iterator(this), kEmbeddedFeedbackOperandIndex);
        let mut feedback_type =
            BinaryOperationFeedback::DecodeTypeIndex(Self::EmbeddedFeedback(this, kEmbeddedFeedbackOperandIndex));
        if BaselineCompiler_VisitSubSmi_Lambda::call_Register_Tagged_Smi(
            &BaselineCompiler_VisitSubSmi_Lambda {
                this_: this,
                feedback_type: &raw mut feedback_type,
                feedback_index_offset: &raw mut feedback_index_offset,
            },
            kInterpreterAccumulatorRegister,
            Self::IntAsSmi(this, 0),
        ) {
            return;
        }
        if (*this).allow_sparkplug_plus_ {
            match feedback_type {
                BinaryOperationFeedback::kNone => {
                    Self::CallBuiltin_561_Register_Tagged_Smi_i32(
                        this,
                        kInterpreterAccumulatorRegister,
                        Self::IntAsSmi(this, 0),
                        feedback_index_offset,
                    );
                }
                BinaryOperationFeedback::kSignedSmall => {
                    Self::CallBuiltin_562_Register_Tagged_Smi_i32(
                        this,
                        kInterpreterAccumulatorRegister,
                        Self::IntAsSmi(this, 0),
                        feedback_index_offset,
                    );
                }
                BinaryOperationFeedback::kNumber => {
                    Self::CallBuiltin_563_Register_Tagged_Smi_i32(
                        this,
                        kInterpreterAccumulatorRegister,
                        Self::IntAsSmi(this, 0),
                        feedback_index_offset,
                    );
                }
                _ => {
                    Self::CallBuiltin_609_Register_Tagged_Smi_i32(
                        this,
                        kInterpreterAccumulatorRegister,
                        Self::IntAsSmi(this, 0),
                        feedback_index_offset,
                    );
                }
            }
        } else {
            Self::CallBuiltin_609_Register_Tagged_Smi_i32(
                this,
                kInterpreterAccumulatorRegister,
                Self::IntAsSmi(this, 0),
                feedback_index_offset,
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BaselineCompiler_VisitSubSmi_Lambda {
    pub this_: *mut BaselineCompiler,
    pub feedback_type: *mut BinaryOperationFeedback_Type,
    pub feedback_index_offset: *mut i32,
}

impl BaselineCompiler_VisitSubSmi_Lambda {
    #[inline]
    pub unsafe fn call_Register_Tagged_Smi(this: *const Self, lhs: Register, rhs: Tagged_Smi) -> bool {
        BaselineCompiler::TryEmitInlineSmiBinaryOperation_1_562_609(
            (*this).this_,
            *(*this).feedback_type,
            *(*this).feedback_index_offset,
            lhs,
            rhs,
        )
    }
}

impl BaselineCompiler {
    pub unsafe fn VisitMulSmi(this: *mut Self) {
        let mut feedback_index_offset =
            BytecodeArrayIterator::GetEmbeddedFeedbackOffset(Self::iterator(this), kEmbeddedFeedbackOperandIndex);
        let mut feedback_type =
            BinaryOperationFeedback::DecodeTypeIndex(Self::EmbeddedFeedback(this, kEmbeddedFeedbackOperandIndex));
        if BaselineCompiler_VisitMulSmi_Lambda::call_Register_Tagged_Smi(
            &BaselineCompiler_VisitMulSmi_Lambda {
                this_: this,
                feedback_type: &raw mut feedback_type,
                feedback_index_offset: &raw mut feedback_index_offset,
            },
            kInterpreterAccumulatorRegister,
            Self::IntAsSmi(this, 0),
        ) {
            return;
        }
        if (*this).allow_sparkplug_plus_ {
            match feedback_type {
                BinaryOperationFeedback::kNone => {
                    Self::CallBuiltin_566_Register_Tagged_Smi_i32(
                        this,
                        kInterpreterAccumulatorRegister,
                        Self::IntAsSmi(this, 0),
                        feedback_index_offset,
                    );
                }
                BinaryOperationFeedback::kSignedSmall => {
                    Self::CallBuiltin_567_Register_Tagged_Smi_i32(
                        this,
                        kInterpreterAccumulatorRegister,
                        Self::IntAsSmi(this, 0),
                        feedback_index_offset,
                    );
                }
                BinaryOperationFeedback::kNumber => {
                    Self::CallBuiltin_568_Register_Tagged_Smi_i32(
                        this,
                        kInterpreterAccumulatorRegister,
                        Self::IntAsSmi(this, 0),
                        feedback_index_offset,
                    );
                }
                _ => {
                    Self::CallBuiltin_610_Register_Tagged_Smi_i32(
                        this,
                        kInterpreterAccumulatorRegister,
                        Self::IntAsSmi(this, 0),
                        feedback_index_offset,
                    );
                }
            }
        } else {
            Self::CallBuiltin_610_Register_Tagged_Smi_i32(
                this,
                kInterpreterAccumulatorRegister,
                Self::IntAsSmi(this, 0),
                feedback_index_offset,
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BaselineCompiler_VisitMulSmi_Lambda {
    pub this_: *mut BaselineCompiler,
    pub feedback_type: *mut BinaryOperationFeedback_Type,
    pub feedback_index_offset: *mut i32,
}

impl BaselineCompiler_VisitMulSmi_Lambda {
    #[inline]
    pub unsafe fn call_Register_Tagged_Smi(this: *const Self, lhs: Register, rhs: Tagged_Smi) -> bool { false }
}

impl BaselineCompiler {
    pub unsafe fn VisitDivSmi(this: *mut Self) {
        let mut feedback_index_offset =
            BytecodeArrayIterator::GetEmbeddedFeedbackOffset(Self::iterator(this), kEmbeddedFeedbackOperandIndex);
        let mut feedback_type =
            BinaryOperationFeedback::DecodeTypeIndex(Self::EmbeddedFeedback(this, kEmbeddedFeedbackOperandIndex));
        if BaselineCompiler_VisitDivSmi_Lambda::call_Register_Tagged_Smi(
            &BaselineCompiler_VisitDivSmi_Lambda {
                this_: this,
                feedback_type: &raw mut feedback_type,
                feedback_index_offset: &raw mut feedback_index_offset,
            },
            kInterpreterAccumulatorRegister,
            Self::IntAsSmi(this, 0),
        ) {
            return;
        }
        if (*this).allow_sparkplug_plus_ {
            match feedback_type {
                BinaryOperationFeedback::kNone => {
                    Self::CallBuiltin_571_Register_Tagged_Smi_i32(
                        this,
                        kInterpreterAccumulatorRegister,
                        Self::IntAsSmi(this, 0),
                        feedback_index_offset,
                    );
                }
                BinaryOperationFeedback::kSignedSmall => {
                    Self::CallBuiltin_572_Register_Tagged_Smi_i32(
                        this,
                        kInterpreterAccumulatorRegister,
                        Self::IntAsSmi(this, 0),
                        feedback_index_offset,
                    );
                }
                BinaryOperationFeedback::kNumber => {
                    Self::CallBuiltin_573_Register_Tagged_Smi_i32(
                        this,
                        kInterpreterAccumulatorRegister,
                        Self::IntAsSmi(this, 0),
                        feedback_index_offset,
                    );
                }
                _ => {
                    Self::CallBuiltin_611_Register_Tagged_Smi_i32(
                        this,
                        kInterpreterAccumulatorRegister,
                        Self::IntAsSmi(this, 0),
                        feedback_index_offset,
                    );
                }
            }
        } else {
            Self::CallBuiltin_611_Register_Tagged_Smi_i32(
                this,
                kInterpreterAccumulatorRegister,
                Self::IntAsSmi(this, 0),
                feedback_index_offset,
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BaselineCompiler_VisitDivSmi_Lambda {
    pub this_: *mut BaselineCompiler,
    pub feedback_type: *mut BinaryOperationFeedback_Type,
    pub feedback_index_offset: *mut i32,
}

impl BaselineCompiler_VisitDivSmi_Lambda {
    #[inline]
    pub unsafe fn call_Register_Tagged_Smi(this: *const Self, lhs: Register, rhs: Tagged_Smi) -> bool { false }
}

impl BaselineCompiler {
    pub unsafe fn VisitModSmi(this: *mut Self) {
        let mut feedback_index_offset =
            BytecodeArrayIterator::GetEmbeddedFeedbackOffset(Self::iterator(this), kEmbeddedFeedbackOperandIndex);
        let mut feedback_type =
            BinaryOperationFeedback::DecodeTypeIndex(Self::EmbeddedFeedback(this, kEmbeddedFeedbackOperandIndex));
        if BaselineCompiler_VisitModSmi_Lambda::call_Register_Tagged_Smi(
            &BaselineCompiler_VisitModSmi_Lambda {
                this_: this,
                feedback_type: &raw mut feedback_type,
                feedback_index_offset: &raw mut feedback_index_offset,
            },
            kInterpreterAccumulatorRegister,
            Self::IntAsSmi(this, 0),
        ) {
            return;
        }
        if (*this).allow_sparkplug_plus_ {
            match feedback_type {
                BinaryOperationFeedback::kNone => {
                    Self::CallBuiltin_576_Register_Tagged_Smi_i32(
                        this,
                        kInterpreterAccumulatorRegister,
                        Self::IntAsSmi(this, 0),
                        feedback_index_offset,
                    );
                }
                BinaryOperationFeedback::kSignedSmall => {
                    Self::CallBuiltin_577_Register_Tagged_Smi_i32(
                        this,
                        kInterpreterAccumulatorRegister,
                        Self::IntAsSmi(this, 0),
                        feedback_index_offset,
                    );
                }
                BinaryOperationFeedback::kNumber => {
                    Self::CallBuiltin_578_Register_Tagged_Smi_i32(
                        this,
                        kInterpreterAccumulatorRegister,
                        Self::IntAsSmi(this, 0),
                        feedback_index_offset,
                    );
                }
                _ => {
                    Self::CallBuiltin_612_Register_Tagged_Smi_i32(
                        this,
                        kInterpreterAccumulatorRegister,
                        Self::IntAsSmi(this, 0),
                        feedback_index_offset,
                    );
                }
            }
        } else {
            Self::CallBuiltin_612_Register_Tagged_Smi_i32(
                this,
                kInterpreterAccumulatorRegister,
                Self::IntAsSmi(this, 0),
                feedback_index_offset,
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BaselineCompiler_VisitModSmi_Lambda {
    pub this_: *mut BaselineCompiler,
    pub feedback_type: *mut BinaryOperationFeedback_Type,
    pub feedback_index_offset: *mut i32,
}

impl BaselineCompiler_VisitModSmi_Lambda {
    #[inline]
    pub unsafe fn call_Register_Tagged_Smi(this: *const Self, lhs: Register, rhs: Tagged_Smi) -> bool { false }
}

impl BaselineCompiler {
    pub unsafe fn VisitExpSmi(this: *mut Self) {
        Self::BuildExponentiate_613_Register_Tagged_Smi(this, kInterpreterAccumulatorRegister, Self::IntAsSmi(this, 0));
    }

    pub unsafe fn VisitBitwiseOrSmi(this: *mut Self) {
        let mut feedback_index_offset =
            BytecodeArrayIterator::GetEmbeddedFeedbackOffset(Self::iterator(this), kEmbeddedFeedbackOperandIndex);
        let mut feedback_type =
            BinaryOperationFeedback::DecodeTypeIndex(Self::EmbeddedFeedback(this, kEmbeddedFeedbackOperandIndex));
        if BaselineCompiler_VisitBitwiseOrSmi_Lambda::call_Register_Tagged_Smi(
            &BaselineCompiler_VisitBitwiseOrSmi_Lambda {
                this_: this,
                feedback_type: &raw mut feedback_type,
                feedback_index_offset: &raw mut feedback_index_offset,
            },
            kInterpreterAccumulatorRegister,
            Self::IntAsSmi(this, 0),
        ) {
            return;
        }
        if (*this).allow_sparkplug_plus_ {
            match feedback_type {
                BinaryOperationFeedback::kNone => {
                    Self::CallBuiltin_589_Register_Tagged_Smi_i32(
                        this,
                        kInterpreterAccumulatorRegister,
                        Self::IntAsSmi(this, 0),
                        feedback_index_offset,
                    );
                }
                BinaryOperationFeedback::kSignedSmall => {
                    Self::CallBuiltin_590_Register_Tagged_Smi_i32(
                        this,
                        kInterpreterAccumulatorRegister,
                        Self::IntAsSmi(this, 0),
                        feedback_index_offset,
                    );
                }
                _ => {
                    Self::CallBuiltin_615_Register_Tagged_Smi_i32(
                        this,
                        kInterpreterAccumulatorRegister,
                        Self::IntAsSmi(this, 0),
                        feedback_index_offset,
                    );
                }
            }
        } else {
            Self::CallBuiltin_615_Register_Tagged_Smi_i32(
                this,
                kInterpreterAccumulatorRegister,
                Self::IntAsSmi(this, 0),
                feedback_index_offset,
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BaselineCompiler_VisitBitwiseOrSmi_Lambda {
    pub this_: *mut BaselineCompiler,
    pub feedback_type: *mut BinaryOperationFeedback_Type,
    pub feedback_index_offset: *mut i32,
}

impl BaselineCompiler_VisitBitwiseOrSmi_Lambda {
    #[inline]
    pub unsafe fn call_Register_Tagged_Smi(this: *const Self, lhs: Register, rhs: Tagged_Smi) -> bool {
        BaselineCompiler::TryEmitInlineSmiBinaryOperation_7_590_615(
            (*this).this_,
            *(*this).feedback_type,
            *(*this).feedback_index_offset,
            lhs,
            rhs,
        )
    }
}

impl BaselineCompiler {
    pub unsafe fn VisitBitwiseXorSmi(this: *mut Self) {
        let mut feedback_index_offset =
            BytecodeArrayIterator::GetEmbeddedFeedbackOffset(Self::iterator(this), kEmbeddedFeedbackOperandIndex);
        let mut feedback_type =
            BinaryOperationFeedback::DecodeTypeIndex(Self::EmbeddedFeedback(this, kEmbeddedFeedbackOperandIndex));
        if BaselineCompiler_VisitBitwiseXorSmi_Lambda::call_Register_Tagged_Smi(
            &BaselineCompiler_VisitBitwiseXorSmi_Lambda {
                this_: this,
                feedback_type: &raw mut feedback_type,
                feedback_index_offset: &raw mut feedback_index_offset,
            },
            kInterpreterAccumulatorRegister,
            Self::IntAsSmi(this, 0),
        ) {
            return;
        }
        if (*this).allow_sparkplug_plus_ {
            match feedback_type {
                BinaryOperationFeedback::kNone => {
                    Self::CallBuiltin_593_Register_Tagged_Smi_i32(
                        this,
                        kInterpreterAccumulatorRegister,
                        Self::IntAsSmi(this, 0),
                        feedback_index_offset,
                    );
                }
                BinaryOperationFeedback::kSignedSmall => {
                    Self::CallBuiltin_594_Register_Tagged_Smi_i32(
                        this,
                        kInterpreterAccumulatorRegister,
                        Self::IntAsSmi(this, 0),
                        feedback_index_offset,
                    );
                }
                _ => {
                    Self::CallBuiltin_616_Register_Tagged_Smi_i32(
                        this,
                        kInterpreterAccumulatorRegister,
                        Self::IntAsSmi(this, 0),
                        feedback_index_offset,
                    );
                }
            }
        } else {
            Self::CallBuiltin_616_Register_Tagged_Smi_i32(
                this,
                kInterpreterAccumulatorRegister,
                Self::IntAsSmi(this, 0),
                feedback_index_offset,
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BaselineCompiler_VisitBitwiseXorSmi_Lambda {
    pub this_: *mut BaselineCompiler,
    pub feedback_type: *mut BinaryOperationFeedback_Type,
    pub feedback_index_offset: *mut i32,
}

impl BaselineCompiler_VisitBitwiseXorSmi_Lambda {
    #[inline]
    pub unsafe fn call_Register_Tagged_Smi(this: *const Self, lhs: Register, rhs: Tagged_Smi) -> bool {
        BaselineCompiler::TryEmitInlineSmiBinaryOperation_8_594_616(
            (*this).this_,
            *(*this).feedback_type,
            *(*this).feedback_index_offset,
            lhs,
            rhs,
        )
    }
}

impl BaselineCompiler {
    pub unsafe fn VisitBitwiseAndSmi(this: *mut Self) {
        let mut feedback_index_offset =
            BytecodeArrayIterator::GetEmbeddedFeedbackOffset(Self::iterator(this), kEmbeddedFeedbackOperandIndex);
        let mut feedback_type =
            BinaryOperationFeedback::DecodeTypeIndex(Self::EmbeddedFeedback(this, kEmbeddedFeedbackOperandIndex));
        if BaselineCompiler_VisitBitwiseAndSmi_Lambda::call_Register_Tagged_Smi(
            &BaselineCompiler_VisitBitwiseAndSmi_Lambda {
                this_: this,
                feedback_type: &raw mut feedback_type,
                feedback_index_offset: &raw mut feedback_index_offset,
            },
            kInterpreterAccumulatorRegister,
            Self::IntAsSmi(this, 0),
        ) {
            return;
        }
        if (*this).allow_sparkplug_plus_ {
            match feedback_type {
                BinaryOperationFeedback::kNone => {
                    Self::CallBuiltin_585_Register_Tagged_Smi_i32(
                        this,
                        kInterpreterAccumulatorRegister,
                        Self::IntAsSmi(this, 0),
                        feedback_index_offset,
                    );
                }
                BinaryOperationFeedback::kSignedSmall => {
                    Self::CallBuiltin_586_Register_Tagged_Smi_i32(
                        this,
                        kInterpreterAccumulatorRegister,
                        Self::IntAsSmi(this, 0),
                        feedback_index_offset,
                    );
                }
                _ => {
                    Self::CallBuiltin_614_Register_Tagged_Smi_i32(
                        this,
                        kInterpreterAccumulatorRegister,
                        Self::IntAsSmi(this, 0),
                        feedback_index_offset,
                    );
                }
            }
        } else {
            Self::CallBuiltin_614_Register_Tagged_Smi_i32(
                this,
                kInterpreterAccumulatorRegister,
                Self::IntAsSmi(this, 0),
                feedback_index_offset,
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BaselineCompiler_VisitBitwiseAndSmi_Lambda {
    pub this_: *mut BaselineCompiler,
    pub feedback_type: *mut BinaryOperationFeedback_Type,
    pub feedback_index_offset: *mut i32,
}

impl BaselineCompiler_VisitBitwiseAndSmi_Lambda {
    #[inline]
    pub unsafe fn call_Register_Tagged_Smi(this: *const Self, lhs: Register, rhs: Tagged_Smi) -> bool {
        BaselineCompiler::TryEmitInlineSmiBinaryOperation_6_586_614(
            (*this).this_,
            *(*this).feedback_type,
            *(*this).feedback_index_offset,
            lhs,
            rhs,
        )
    }
}

impl BaselineCompiler {
    pub unsafe fn VisitShiftLeftSmi(this: *mut Self) {
        let mut feedback_index_offset =
            BytecodeArrayIterator::GetEmbeddedFeedbackOffset(Self::iterator(this), kEmbeddedFeedbackOperandIndex);
        let mut feedback_type =
            BinaryOperationFeedback::DecodeTypeIndex(Self::EmbeddedFeedback(this, kEmbeddedFeedbackOperandIndex));
        if BaselineCompiler_VisitShiftLeftSmi_Lambda::call_Register_Tagged_Smi(
            &BaselineCompiler_VisitShiftLeftSmi_Lambda {
                this_: this,
                feedback_type: &raw mut feedback_type,
                feedback_index_offset: &raw mut feedback_index_offset,
            },
            kInterpreterAccumulatorRegister,
            Self::IntAsSmi(this, 0),
        ) {
            return;
        }
        if (*this).allow_sparkplug_plus_ {
            match feedback_type {
                BinaryOperationFeedback::kNone => {
                    Self::CallBuiltin_597_Register_Tagged_Smi_i32(
                        this,
                        kInterpreterAccumulatorRegister,
                        Self::IntAsSmi(this, 0),
                        feedback_index_offset,
                    );
                }
                BinaryOperationFeedback::kSignedSmall => {
                    Self::CallBuiltin_598_Register_Tagged_Smi_i32(
                        this,
                        kInterpreterAccumulatorRegister,
                        Self::IntAsSmi(this, 0),
                        feedback_index_offset,
                    );
                }
                _ => {
                    Self::CallBuiltin_617_Register_Tagged_Smi_i32(
                        this,
                        kInterpreterAccumulatorRegister,
                        Self::IntAsSmi(this, 0),
                        feedback_index_offset,
                    );
                }
            }
        } else {
            Self::CallBuiltin_617_Register_Tagged_Smi_i32(
                this,
                kInterpreterAccumulatorRegister,
                Self::IntAsSmi(this, 0),
                feedback_index_offset,
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BaselineCompiler_VisitShiftLeftSmi_Lambda {
    pub this_: *mut BaselineCompiler,
    pub feedback_type: *mut BinaryOperationFeedback_Type,
    pub feedback_index_offset: *mut i32,
}

impl BaselineCompiler_VisitShiftLeftSmi_Lambda {
    #[inline]
    pub unsafe fn call_Register_Tagged_Smi(this: *const Self, lhs: Register, rhs: Tagged_Smi) -> bool { false }
}

impl BaselineCompiler {
    pub unsafe fn VisitShiftRightSmi(this: *mut Self) {
        let mut feedback_index_offset =
            BytecodeArrayIterator::GetEmbeddedFeedbackOffset(Self::iterator(this), kEmbeddedFeedbackOperandIndex);
        let mut feedback_type =
            BinaryOperationFeedback::DecodeTypeIndex(Self::EmbeddedFeedback(this, kEmbeddedFeedbackOperandIndex));
        if BaselineCompiler_VisitShiftRightSmi_Lambda::call_Register_Tagged_Smi(
            &BaselineCompiler_VisitShiftRightSmi_Lambda {
                this_: this,
                feedback_type: &raw mut feedback_type,
                feedback_index_offset: &raw mut feedback_index_offset,
            },
            kInterpreterAccumulatorRegister,
            Self::IntAsSmi(this, 0),
        ) {
            return;
        }
        if (*this).allow_sparkplug_plus_ {
            match feedback_type {
                BinaryOperationFeedback::kNone => {
                    Self::CallBuiltin_601_Register_Tagged_Smi_i32(
                        this,
                        kInterpreterAccumulatorRegister,
                        Self::IntAsSmi(this, 0),
                        feedback_index_offset,
                    );
                }
                BinaryOperationFeedback::kSignedSmall => {
                    Self::CallBuiltin_602_Register_Tagged_Smi_i32(
                        this,
                        kInterpreterAccumulatorRegister,
                        Self::IntAsSmi(this, 0),
                        feedback_index_offset,
                    );
                }
                _ => {
                    Self::CallBuiltin_618_Register_Tagged_Smi_i32(
                        this,
                        kInterpreterAccumulatorRegister,
                        Self::IntAsSmi(this, 0),
                        feedback_index_offset,
                    );
                }
            }
        } else {
            Self::CallBuiltin_618_Register_Tagged_Smi_i32(
                this,
                kInterpreterAccumulatorRegister,
                Self::IntAsSmi(this, 0),
                feedback_index_offset,
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BaselineCompiler_VisitShiftRightSmi_Lambda {
    pub this_: *mut BaselineCompiler,
    pub feedback_type: *mut BinaryOperationFeedback_Type,
    pub feedback_index_offset: *mut i32,
}

impl BaselineCompiler_VisitShiftRightSmi_Lambda {
    #[inline]
    pub unsafe fn call_Register_Tagged_Smi(this: *const Self, lhs: Register, rhs: Tagged_Smi) -> bool {
        BaselineCompiler::TryEmitInlineSmiBinaryOperation_10_602_618(
            (*this).this_,
            *(*this).feedback_type,
            *(*this).feedback_index_offset,
            lhs,
            rhs,
        )
    }
}

impl BaselineCompiler {
    pub unsafe fn VisitShiftRightLogicalSmi(this: *mut Self) {
        let mut feedback_index_offset =
            BytecodeArrayIterator::GetEmbeddedFeedbackOffset(Self::iterator(this), kEmbeddedFeedbackOperandIndex);
        let mut feedback_type =
            BinaryOperationFeedback::DecodeTypeIndex(Self::EmbeddedFeedback(this, kEmbeddedFeedbackOperandIndex));
        if BaselineCompiler_VisitShiftRightLogicalSmi_Lambda::call_Register_Tagged_Smi(
            &BaselineCompiler_VisitShiftRightLogicalSmi_Lambda {
                this_: this,
                feedback_type: &raw mut feedback_type,
                feedback_index_offset: &raw mut feedback_index_offset,
            },
            kInterpreterAccumulatorRegister,
            Self::IntAsSmi(this, 0),
        ) {
            return;
        }
        if (*this).allow_sparkplug_plus_ {
            match feedback_type {
                BinaryOperationFeedback::kNone => {
                    Self::CallBuiltin_605_Register_Tagged_Smi_i32(
                        this,
                        kInterpreterAccumulatorRegister,
                        Self::IntAsSmi(this, 0),
                        feedback_index_offset,
                    );
                }
                BinaryOperationFeedback::kSignedSmall => {
                    Self::CallBuiltin_606_Register_Tagged_Smi_i32(
                        this,
                        kInterpreterAccumulatorRegister,
                        Self::IntAsSmi(this, 0),
                        feedback_index_offset,
                    );
                }
                _ => {
                    Self::CallBuiltin_619_Register_Tagged_Smi_i32(
                        this,
                        kInterpreterAccumulatorRegister,
                        Self::IntAsSmi(this, 0),
                        feedback_index_offset,
                    );
                }
            }
        } else {
            Self::CallBuiltin_619_Register_Tagged_Smi_i32(
                this,
                kInterpreterAccumulatorRegister,
                Self::IntAsSmi(this, 0),
                feedback_index_offset,
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BaselineCompiler_VisitShiftRightLogicalSmi_Lambda {
    pub this_: *mut BaselineCompiler,
    pub feedback_type: *mut BinaryOperationFeedback_Type,
    pub feedback_index_offset: *mut i32,
}

impl BaselineCompiler_VisitShiftRightLogicalSmi_Lambda {
    #[inline]
    pub unsafe fn call_Register_Tagged_Smi(this: *const Self, lhs: Register, rhs: Tagged_Smi) -> bool { false }
}

impl BaselineCompiler {
    pub unsafe fn TryEmitInlineSmiBinaryOperation_0_556_608(
        this: *mut Self,
        feedback_type: BinaryOperationFeedback_Type,
        feedback_index_offset: i32,
        lhs: Register,
        rhs: Tagged_Smi,
    ) -> bool {
        if !(*v8_flags.p()).sparkplug_inline_smi.to_bool()
            || feedback_type as i32 != BinaryOperationFeedback::kSignedSmall as i32
        {
            return false;
        }
        let mut slow = Label::new();
        let mut done = Label::new();
        BaselineAssembler::JumpIfNotSmi(&raw mut (*this).basm_, lhs, &raw mut slow, Label::kNear);
        BaselineAssembler::SmiAddSubAndJumpIfOverflow(
            &raw mut (*this).basm_,
            kInterpreterAccumulatorRegister,
            lhs,
            rhs,
            0,
            &raw mut slow,
            Label::kNear,
        );
        BaselineAssembler::Jump(&raw mut (*this).basm_, &raw mut done, Label::kNear);
        BaselineAssembler::Bind(&raw mut (*this).basm_, &raw mut slow);
        if (*this).allow_sparkplug_plus_ {
            Self::CallBuiltin_556_Register_Tagged_Smi_i32(this, lhs, rhs, feedback_index_offset);
        } else {
            Self::CallBuiltin_608_Register_Tagged_Smi_i32(this, lhs, rhs, feedback_index_offset);
        }
        BaselineAssembler::Bind(&raw mut (*this).basm_, &raw mut done);
        true
    }

    pub unsafe fn TryEmitInlineSmiBinaryOperation_6_586_614(
        this: *mut Self,
        feedback_type: BinaryOperationFeedback_Type,
        feedback_index_offset: i32,
        lhs: Register,
        rhs: Tagged_Smi,
    ) -> bool {
        if !(*v8_flags.p()).sparkplug_inline_smi.to_bool()
            || feedback_type as i32 != BinaryOperationFeedback::kSignedSmall as i32
        {
            return false;
        }
        let mut slow = Label::new();
        let mut done = Label::new();
        BaselineAssembler::JumpIfNotSmi(&raw mut (*this).basm_, lhs, &raw mut slow, Label::kNear);
        BaselineAssembler::SmiBitwiseOp(&raw mut (*this).basm_, lhs, rhs, 6);
        BaselineAssembler::Jump(&raw mut (*this).basm_, &raw mut done, Label::kNear);
        BaselineAssembler::Bind(&raw mut (*this).basm_, &raw mut slow);
        if (*this).allow_sparkplug_plus_ {
            Self::CallBuiltin_586_Register_Tagged_Smi_i32(this, lhs, rhs, feedback_index_offset);
        } else {
            Self::CallBuiltin_614_Register_Tagged_Smi_i32(this, lhs, rhs, feedback_index_offset);
        }
        BaselineAssembler::Bind(&raw mut (*this).basm_, &raw mut done);
        true
    }

    pub unsafe fn TryEmitInlineSmiBinaryOperation_7_590_615(
        this: *mut Self,
        feedback_type: BinaryOperationFeedback_Type,
        feedback_index_offset: i32,
        lhs: Register,
        rhs: Tagged_Smi,
    ) -> bool {
        if !(*v8_flags.p()).sparkplug_inline_smi.to_bool()
            || feedback_type as i32 != BinaryOperationFeedback::kSignedSmall as i32
        {
            return false;
        }
        let mut slow = Label::new();
        let mut done = Label::new();
        BaselineAssembler::JumpIfNotSmi(&raw mut (*this).basm_, lhs, &raw mut slow, Label::kNear);
        BaselineAssembler::SmiBitwiseOp(&raw mut (*this).basm_, lhs, rhs, 7);
        BaselineAssembler::Jump(&raw mut (*this).basm_, &raw mut done, Label::kNear);
        BaselineAssembler::Bind(&raw mut (*this).basm_, &raw mut slow);
        if (*this).allow_sparkplug_plus_ {
            Self::CallBuiltin_590_Register_Tagged_Smi_i32(this, lhs, rhs, feedback_index_offset);
        } else {
            Self::CallBuiltin_615_Register_Tagged_Smi_i32(this, lhs, rhs, feedback_index_offset);
        }
        BaselineAssembler::Bind(&raw mut (*this).basm_, &raw mut done);
        true
    }

    pub unsafe fn TryEmitInlineSmiBinaryOperation_8_594_616(
        this: *mut Self,
        feedback_type: BinaryOperationFeedback_Type,
        feedback_index_offset: i32,
        lhs: Register,
        rhs: Tagged_Smi,
    ) -> bool {
        if !(*v8_flags.p()).sparkplug_inline_smi.to_bool()
            || feedback_type as i32 != BinaryOperationFeedback::kSignedSmall as i32
        {
            return false;
        }
        let mut slow = Label::new();
        let mut done = Label::new();
        BaselineAssembler::JumpIfNotSmi(&raw mut (*this).basm_, lhs, &raw mut slow, Label::kNear);
        BaselineAssembler::SmiBitwiseOp(&raw mut (*this).basm_, lhs, rhs, 8);
        BaselineAssembler::Jump(&raw mut (*this).basm_, &raw mut done, Label::kNear);
        BaselineAssembler::Bind(&raw mut (*this).basm_, &raw mut slow);
        if (*this).allow_sparkplug_plus_ {
            Self::CallBuiltin_594_Register_Tagged_Smi_i32(this, lhs, rhs, feedback_index_offset);
        } else {
            Self::CallBuiltin_616_Register_Tagged_Smi_i32(this, lhs, rhs, feedback_index_offset);
        }
        BaselineAssembler::Bind(&raw mut (*this).basm_, &raw mut done);
        true
    }

    pub unsafe fn TryEmitInlineSmiBinaryOperation_10_602_618(
        this: *mut Self,
        feedback_type: BinaryOperationFeedback_Type,
        feedback_index_offset: i32,
        lhs: Register,
        rhs: Tagged_Smi,
    ) -> bool {
        if !(*v8_flags.p()).sparkplug_inline_smi.to_bool()
            || feedback_type as i32 != BinaryOperationFeedback::kSignedSmall as i32
        {
            return false;
        }
        let mut slow = Label::new();
        let mut done = Label::new();
        BaselineAssembler::JumpIfNotSmi(&raw mut (*this).basm_, lhs, &raw mut slow, Label::kNear);
        BaselineAssembler::SmiBitwiseOp(&raw mut (*this).basm_, lhs, rhs, 10);
        BaselineAssembler::Jump(&raw mut (*this).basm_, &raw mut done, Label::kNear);
        BaselineAssembler::Bind(&raw mut (*this).basm_, &raw mut slow);
        if (*this).allow_sparkplug_plus_ {
            Self::CallBuiltin_602_Register_Tagged_Smi_i32(this, lhs, rhs, feedback_index_offset);
        } else {
            Self::CallBuiltin_618_Register_Tagged_Smi_i32(this, lhs, rhs, feedback_index_offset);
        }
        BaselineAssembler::Bind(&raw mut (*this).basm_, &raw mut done);
        true
    }

    pub unsafe fn TryEmitInlineSmiBinaryOperation_1_562_609(
        this: *mut Self,
        feedback_type: BinaryOperationFeedback_Type,
        feedback_index_offset: i32,
        lhs: Register,
        rhs: Tagged_Smi,
    ) -> bool {
        if !(*v8_flags.p()).sparkplug_inline_smi.to_bool()
            || feedback_type as i32 != BinaryOperationFeedback::kSignedSmall as i32
        {
            return false;
        }
        let mut slow = Label::new();
        let mut done = Label::new();
        BaselineAssembler::JumpIfNotSmi(&raw mut (*this).basm_, lhs, &raw mut slow, Label::kNear);
        BaselineAssembler::SmiAddSubAndJumpIfOverflow(
            &raw mut (*this).basm_,
            kInterpreterAccumulatorRegister,
            lhs,
            rhs,
            1,
            &raw mut slow,
            Label::kNear,
        );
        BaselineAssembler::Jump(&raw mut (*this).basm_, &raw mut done, Label::kNear);
        BaselineAssembler::Bind(&raw mut (*this).basm_, &raw mut slow);
        if (*this).allow_sparkplug_plus_ {
            Self::CallBuiltin_562_Register_Tagged_Smi_i32(this, lhs, rhs, feedback_index_offset);
        } else {
            Self::CallBuiltin_609_Register_Tagged_Smi_i32(this, lhs, rhs, feedback_index_offset);
        }
        BaselineAssembler::Bind(&raw mut (*this).basm_, &raw mut done);
        true
    }

    pub unsafe fn TryEmitInlineSmiUnary_15_687_685(
        this: *mut Self,
        feedback_type: BinaryOperationFeedback_Type,
        feedback_index_offset: i32,
    ) -> bool {
        if !(*v8_flags.p()).sparkplug_inline_smi.to_bool() {
            return false;
        }
        if feedback_type as i32 != BinaryOperationFeedback::kSignedSmall as i32 {
            return false;
        }
        let kDelta: i32 = if 15 == operation::kIncrement { 1 } else { -1 };
        let mut slow = Label::new();
        let mut done = Label::new();
        BaselineAssembler::JumpIfNotSmi(
            &raw mut (*this).basm_,
            kInterpreterAccumulatorRegister,
            &raw mut slow,
            Label::kNear,
        );
        BaselineAssembler::SmiAddConstantAndJumpIfOverflow(
            &raw mut (*this).basm_,
            kInterpreterAccumulatorRegister,
            kDelta,
            &raw mut slow,
            Label::kNear,
        );
        BaselineAssembler::Jump(&raw mut (*this).basm_, &raw mut done, Label::kFar);
        BaselineAssembler::Bind(&raw mut (*this).basm_, &raw mut slow);
        if (*this).allow_sparkplug_plus_ {
            Self::CallBuiltin_687_Register_i32(this, kInterpreterAccumulatorRegister, feedback_index_offset);
        } else {
            Self::CallBuiltin_685_Register_i32(this, kInterpreterAccumulatorRegister, feedback_index_offset);
        }
        BaselineAssembler::Bind(&raw mut (*this).basm_, &raw mut done);
        true
    }

    pub unsafe fn TryEmitInlineSmiUnary_14_691_689(
        this: *mut Self,
        feedback_type: BinaryOperationFeedback_Type,
        feedback_index_offset: i32,
    ) -> bool {
        if !(*v8_flags.p()).sparkplug_inline_smi.to_bool() {
            return false;
        }
        if feedback_type as i32 != BinaryOperationFeedback::kSignedSmall as i32 {
            return false;
        }
        let kDelta: i32 = if 14 == operation::kIncrement { 1 } else { -1 };
        let mut slow = Label::new();
        let mut done = Label::new();
        BaselineAssembler::JumpIfNotSmi(
            &raw mut (*this).basm_,
            kInterpreterAccumulatorRegister,
            &raw mut slow,
            Label::kNear,
        );
        BaselineAssembler::SmiAddConstantAndJumpIfOverflow(
            &raw mut (*this).basm_,
            kInterpreterAccumulatorRegister,
            kDelta,
            &raw mut slow,
            Label::kNear,
        );
        BaselineAssembler::Jump(&raw mut (*this).basm_, &raw mut done, Label::kFar);
        BaselineAssembler::Bind(&raw mut (*this).basm_, &raw mut slow);
        if (*this).allow_sparkplug_plus_ {
            Self::CallBuiltin_691_Register_i32(this, kInterpreterAccumulatorRegister, feedback_index_offset);
        } else {
            Self::CallBuiltin_689_Register_i32(this, kInterpreterAccumulatorRegister, feedback_index_offset);
        }
        BaselineAssembler::Bind(&raw mut (*this).basm_, &raw mut done);
        true
    }

    pub unsafe fn VisitInc(this: *mut Self) {
        let feedback_index_offset =
            BytecodeArrayIterator::GetEmbeddedFeedbackOffset(Self::iterator(this), kUnaryEmbeddedFeedbackOperandIndex);
        let feedback_type =
            BinaryOperationFeedback::DecodeTypeIndex(Self::EmbeddedFeedback(this, kUnaryEmbeddedFeedbackOperandIndex));
        if Self::TryEmitInlineSmiUnary_14_691_689(this, feedback_type, feedback_index_offset) {
            return;
        }
        if (*this).allow_sparkplug_plus_ {
            match feedback_type {
                BinaryOperationFeedback::kNone => {
                    Self::CallBuiltin_690_Register_i32(this, kInterpreterAccumulatorRegister, feedback_index_offset);
                }
                BinaryOperationFeedback::kSignedSmall => {
                    Self::CallBuiltin_691_Register_i32(this, kInterpreterAccumulatorRegister, feedback_index_offset);
                }
                _ => {
                    Self::CallBuiltin_689_Register_i32(this, kInterpreterAccumulatorRegister, feedback_index_offset);
                }
            }
        } else {
            Self::CallBuiltin_689_Register_i32(this, kInterpreterAccumulatorRegister, feedback_index_offset);
        }
    }

    pub unsafe fn VisitDec(this: *mut Self) {
        let feedback_index_offset =
            BytecodeArrayIterator::GetEmbeddedFeedbackOffset(Self::iterator(this), kUnaryEmbeddedFeedbackOperandIndex);
        let feedback_type =
            BinaryOperationFeedback::DecodeTypeIndex(Self::EmbeddedFeedback(this, kUnaryEmbeddedFeedbackOperandIndex));
        if Self::TryEmitInlineSmiUnary_15_687_685(this, feedback_type, feedback_index_offset) {
            return;
        }
        if (*this).allow_sparkplug_plus_ {
            match feedback_type {
                BinaryOperationFeedback::kNone => {
                    Self::CallBuiltin_686_Register_i32(this, kInterpreterAccumulatorRegister, feedback_index_offset);
                }
                BinaryOperationFeedback::kSignedSmall => {
                    Self::CallBuiltin_687_Register_i32(this, kInterpreterAccumulatorRegister, feedback_index_offset);
                }
                _ => {
                    Self::CallBuiltin_685_Register_i32(this, kInterpreterAccumulatorRegister, feedback_index_offset);
                }
            }
        } else {
            Self::CallBuiltin_685_Register_i32(this, kInterpreterAccumulatorRegister, feedback_index_offset);
        }
    }

    pub unsafe fn VisitNegate(this: *mut Self) {
        let feedback_index_offset =
            BytecodeArrayIterator::GetEmbeddedFeedbackOffset(Self::iterator(this), kUnaryEmbeddedFeedbackOperandIndex);
        let feedback_type =
            BinaryOperationFeedback::DecodeTypeIndex(Self::EmbeddedFeedback(this, kUnaryEmbeddedFeedbackOperandIndex));
        if (*this).allow_sparkplug_plus_ {
            match feedback_type {
                BinaryOperationFeedback::kNone => {
                    Self::CallBuiltin_694_Register_i32(this, kInterpreterAccumulatorRegister, feedback_index_offset);
                }
                BinaryOperationFeedback::kSignedSmall => {
                    Self::CallBuiltin_695_Register_i32(this, kInterpreterAccumulatorRegister, feedback_index_offset);
                }
                BinaryOperationFeedback::kNumber => {
                    Self::CallBuiltin_696_Register_i32(this, kInterpreterAccumulatorRegister, feedback_index_offset);
                }
                _ => {
                    Self::CallBuiltin_693_Register_i32(this, kInterpreterAccumulatorRegister, feedback_index_offset);
                }
            }
        } else {
            Self::CallBuiltin_693_Register_i32(this, kInterpreterAccumulatorRegister, feedback_index_offset);
        }
    }

    pub unsafe fn VisitBitwiseNot(this: *mut Self) {
        let feedback_index_offset =
            BytecodeArrayIterator::GetEmbeddedFeedbackOffset(Self::iterator(this), kUnaryEmbeddedFeedbackOperandIndex);
        let feedback_type =
            BinaryOperationFeedback::DecodeTypeIndex(Self::EmbeddedFeedback(this, kUnaryEmbeddedFeedbackOperandIndex));
        if (*this).allow_sparkplug_plus_ {
            match feedback_type {
                BinaryOperationFeedback::kNone => {
                    Self::CallBuiltin_682_Register_i32(this, kInterpreterAccumulatorRegister, feedback_index_offset);
                }
                BinaryOperationFeedback::kSignedSmall => {
                    Self::CallBuiltin_683_Register_i32(this, kInterpreterAccumulatorRegister, feedback_index_offset);
                }
                _ => {
                    Self::CallBuiltin_681_Register_i32(this, kInterpreterAccumulatorRegister, feedback_index_offset);
                }
            }
        } else {
            Self::CallBuiltin_681_Register_i32(this, kInterpreterAccumulatorRegister, feedback_index_offset);
        }
    }

    pub unsafe fn VisitToBooleanLogicalNot(this: *mut Self) {
        {
            rt::large_temp!(t_1, __Cr_function_fn_be4d5);
            __Cr_function_fn_be4d5::__Cr_ctor_Lambda_void_Lambda_647_27b48(
                t_1.p(),
                BaselineCompiler_VisitToBooleanLogicalNot_Lambda { this_: this },
            );
            Self::SelectBooleanConstant(this, kInterpreterAccumulatorRegister, t_1.live());
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BaselineCompiler_VisitToBooleanLogicalNot_Lambda {
    pub this_: *mut BaselineCompiler,
}

impl BaselineCompiler_VisitToBooleanLogicalNot_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, if_true: *mut Label, distance: Label_Distance) {
        BaselineCompiler::JumpIfToBoolean((*this).this_, false, if_true, distance);
    }
}

impl BaselineCompiler {
    pub unsafe fn VisitLogicalNot(this: *mut Self) {
        {
            rt::large_temp!(t_1, __Cr_function_fn_be4d5);
            __Cr_function_fn_be4d5::__Cr_ctor_Lambda_void_Lambda_647_a8be3(
                t_1.p(),
                BaselineCompiler_VisitLogicalNot_Lambda { this_: this },
            );
            Self::SelectBooleanConstant(this, kInterpreterAccumulatorRegister, t_1.live());
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BaselineCompiler_VisitLogicalNot_Lambda {
    pub this_: *mut BaselineCompiler,
}

impl BaselineCompiler_VisitLogicalNot_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, if_true: *mut Label, distance: Label_Distance) {
        BaselineAssembler::JumpIfRoot(
            &raw mut (*(*this).this_).basm_,
            kInterpreterAccumulatorRegister,
            root_index::kFalseValue,
            if_true,
            distance,
        );
    }
}

impl BaselineCompiler {
    pub unsafe fn VisitTypeOf(this: *mut Self) {
        Self::CallBuiltin_148_Register_u32(this, kInterpreterAccumulatorRegister, Self::FeedbackSlot(this, 0));
    }

    pub unsafe fn VisitDeletePropertyStrict(this: *mut Self) {
        let mut scratch_scope = rt::room!(BaselineAssembler_ScratchRegisterScope);
        BaselineAssembler_ScratchRegisterScope::ctor(&raw mut scratch_scope, &raw mut (*this).basm_);
        let _scratch_scope = rt::guard(&raw mut scratch_scope);
        let scratch = BaselineAssembler_ScratchRegisterScope::AcquireScratch(&raw mut scratch_scope);
        BaselineAssembler::baseline_Move_Register_Register_d40a7(
            &raw mut (*this).basm_,
            scratch,
            kInterpreterAccumulatorRegister,
        );
        Self::CallBuiltin_191_Register_Register_Tagged_Smi(
            this,
            Self::RegisterOperand(this, 0),
            scratch,
            Smi::FromEnum_LanguageMode(language_mode::kStrict),
        );
    }

    pub unsafe fn VisitDeletePropertySloppy(this: *mut Self) {
        let mut scratch_scope = rt::room!(BaselineAssembler_ScratchRegisterScope);
        BaselineAssembler_ScratchRegisterScope::ctor(&raw mut scratch_scope, &raw mut (*this).basm_);
        let _scratch_scope = rt::guard(&raw mut scratch_scope);
        let scratch = BaselineAssembler_ScratchRegisterScope::AcquireScratch(&raw mut scratch_scope);
        BaselineAssembler::baseline_Move_Register_Register_d40a7(
            &raw mut (*this).basm_,
            scratch,
            kInterpreterAccumulatorRegister,
        );
        Self::CallBuiltin_191_Register_Register_Tagged_Smi(
            this,
            Self::RegisterOperand(this, 0),
            scratch,
            Smi::FromEnum_LanguageMode(language_mode::kSloppy),
        );
    }

    pub unsafe fn VisitGetSuperConstructor(this: *mut Self) {
        let mut scratch_scope = rt::room!(BaselineAssembler_ScratchRegisterScope);
        BaselineAssembler_ScratchRegisterScope::ctor(&raw mut scratch_scope, &raw mut (*this).basm_);
        let _scratch_scope = rt::guard(&raw mut scratch_scope);
        let prototype = BaselineAssembler_ScratchRegisterScope::AcquireScratch(&raw mut scratch_scope);
        BaselineAssembler::LoadPrototype(&raw mut (*this).basm_, prototype, kInterpreterAccumulatorRegister);
        Self::StoreRegister(this, 0, prototype);
    }

    pub unsafe fn VisitFindNonDefaultConstructorOrConstruct(this: *mut Self) {
        let mut accumulator_scope = rt::room!(SaveAccumulatorScope);
        SaveAccumulatorScope::ctor(&raw mut accumulator_scope, this, &raw mut (*this).basm_);
        let _accumulator_scope = rt::guard(&raw mut accumulator_scope);
        Self::CallBuiltin_915_Register_Register(this, Self::RegisterOperand(this, 0), Self::RegisterOperand(this, 1));
        Self::StoreRegisterPair(this, 2, kReturnRegister0, kReturnRegister1);
    }

    pub unsafe fn BuildCall_2_RegisterList(this: *mut Self, slot: u32, arg_count: u32, args: RegisterList) {
        let mut bitfield: u32 = 0;
        if CallTrampoline_Baseline_CompactDescriptor::EncodeBitField(arg_count, slot as usize, &raw mut bitfield) {
            Self::CallBuiltin_27_Register_u32_RegisterList(this, Self::RegisterOperand(this, 0), bitfield, args);
        } else {
            Self::CallBuiltin_28_Register_u32_u32_RegisterList(
                this,
                Self::RegisterOperand(this, 0),
                arg_count,
                slot,
                args,
            );
        }
    }

    pub unsafe fn BuildCall_1_Register_Register_Register(
        this: *mut Self,
        slot: u32,
        arg_count: u32,
        args: crate::src::interpreter::bytecode_register::Register,
        args_4: crate::src::interpreter::bytecode_register::Register,
        args_5: crate::src::interpreter::bytecode_register::Register,
    ) {
        let mut bitfield: u32 = 0;
        if CallTrampoline_Baseline_CompactDescriptor::EncodeBitField(arg_count, slot as usize, &raw mut bitfield) {
            Self::CallBuiltin_25_Register_u32_89d5(
                this,
                Self::RegisterOperand(this, 0),
                bitfield,
                args,
                args_4,
                args_5,
            );
        } else {
            Self::CallBuiltin_26_Register_u32_9150(
                this,
                Self::RegisterOperand(this, 0),
                arg_count,
                slot,
                args,
                args_4,
                args_5,
            );
        }
    }

    pub unsafe fn BuildCall_1_Register_Register(
        this: *mut Self,
        slot: u32,
        arg_count: u32,
        args: crate::src::interpreter::bytecode_register::Register,
        args_4: crate::src::interpreter::bytecode_register::Register,
    ) {
        let mut bitfield: u32 = 0;
        if CallTrampoline_Baseline_CompactDescriptor::EncodeBitField(arg_count, slot as usize, &raw mut bitfield) {
            Self::CallBuiltin_25_Register_u32_13ea(this, Self::RegisterOperand(this, 0), bitfield, args, args_4);
        } else {
            Self::CallBuiltin_26_Register_u32_7118(this, Self::RegisterOperand(this, 0), arg_count, slot, args, args_4);
        }
    }

    pub unsafe fn BuildCall_1_Register(
        this: *mut Self,
        slot: u32,
        arg_count: u32,
        args: crate::src::interpreter::bytecode_register::Register,
    ) {
        let mut bitfield: u32 = 0;
        if CallTrampoline_Baseline_CompactDescriptor::EncodeBitField(arg_count, slot as usize, &raw mut bitfield) {
            Self::CallBuiltin_25_Register_u32_Register(this, Self::RegisterOperand(this, 0), bitfield, args);
        } else {
            Self::CallBuiltin_26_Register_u32_u32_Register(this, Self::RegisterOperand(this, 0), arg_count, slot, args);
        }
    }

    pub unsafe fn BuildCall_1_RegisterList(this: *mut Self, slot: u32, arg_count: u32, args: RegisterList) {
        let mut bitfield: u32 = 0;
        if CallTrampoline_Baseline_CompactDescriptor::EncodeBitField(arg_count, slot as usize, &raw mut bitfield) {
            Self::CallBuiltin_25_Register_u32_RegisterList(this, Self::RegisterOperand(this, 0), bitfield, args);
        } else {
            Self::CallBuiltin_26_Register_u32_u32_RegisterList(
                this,
                Self::RegisterOperand(this, 0),
                arg_count,
                slot,
                args,
            );
        }
    }

    pub unsafe fn BuildCall_0_RootIndex_Register_Register(
        this: *mut Self,
        slot: u32,
        arg_count: u32,
        args: RootIndex,
        args_4: crate::src::interpreter::bytecode_register::Register,
        args_5: crate::src::interpreter::bytecode_register::Register,
    ) {
        let mut bitfield: u32 = 0;
        if CallTrampoline_Baseline_CompactDescriptor::EncodeBitField(arg_count, slot as usize, &raw mut bitfield) {
            Self::CallBuiltin_23_Register_u32_6721(
                this,
                Self::RegisterOperand(this, 0),
                bitfield,
                args,
                args_4,
                args_5,
            );
        } else {
            Self::CallBuiltin_24_Register_u32_744b(
                this,
                Self::RegisterOperand(this, 0),
                arg_count,
                slot,
                args,
                args_4,
                args_5,
            );
        }
    }

    pub unsafe fn BuildCall_0_RootIndex_Register(
        this: *mut Self,
        slot: u32,
        arg_count: u32,
        args: RootIndex,
        args_4: crate::src::interpreter::bytecode_register::Register,
    ) {
        let mut bitfield: u32 = 0;
        if CallTrampoline_Baseline_CompactDescriptor::EncodeBitField(arg_count, slot as usize, &raw mut bitfield) {
            Self::CallBuiltin_23_Register_u32_0606(this, Self::RegisterOperand(this, 0), bitfield, args, args_4);
        } else {
            Self::CallBuiltin_24_Register_u32_65be(this, Self::RegisterOperand(this, 0), arg_count, slot, args, args_4);
        }
    }

    pub unsafe fn BuildCall_0_RootIndex_RegisterList(
        this: *mut Self,
        slot: u32,
        arg_count: u32,
        args: RootIndex,
        args_4: RegisterList,
    ) {
        let mut bitfield: u32 = 0;
        if CallTrampoline_Baseline_CompactDescriptor::EncodeBitField(arg_count, slot as usize, &raw mut bitfield) {
            Self::CallBuiltin_23_Register_u32_0e7c(this, Self::RegisterOperand(this, 0), bitfield, args, args_4);
        } else {
            Self::CallBuiltin_24_Register_u32_c9a1(this, Self::RegisterOperand(this, 0), arg_count, slot, args, args_4);
        }
    }

    pub unsafe fn BuildCall_0_RootIndex(this: *mut Self, slot: u32, arg_count: u32, args: RootIndex) {
        let mut bitfield: u32 = 0;
        if CallTrampoline_Baseline_CompactDescriptor::EncodeBitField(arg_count, slot as usize, &raw mut bitfield) {
            Self::CallBuiltin_23_Register_u32_RootIndex(this, Self::RegisterOperand(this, 0), bitfield, args);
        } else {
            Self::CallBuiltin_24_Register_u32_u32_RootIndex(
                this,
                Self::RegisterOperand(this, 0),
                arg_count,
                slot,
                args,
            );
        }
    }

    pub unsafe fn VisitCallAnyReceiver(this: *mut Self) {
        let args = BytecodeArrayIterator::GetRegisterListOperand(Self::iterator(this), 1);
        let arg_count = args.register_count() as u32;
        Self::BuildCall_2_RegisterList(this, Self::FeedbackSlot(this, 3), arg_count, args);
    }

    pub unsafe fn VisitCallProperty(this: *mut Self) {
        let args = BytecodeArrayIterator::GetRegisterListOperand(Self::iterator(this), 1);
        let arg_count = args.register_count() as u32;
        Self::BuildCall_1_RegisterList(this, Self::FeedbackSlot(this, 3), arg_count, args);
    }

    pub unsafe fn VisitCallProperty0(this: *mut Self) {
        Self::BuildCall_1_Register(
            this,
            Self::FeedbackSlot(this, 2),
            JSParameterCount(0) as u32,
            Self::RegisterOperand(this, 1),
        );
    }

    pub unsafe fn VisitCallProperty1(this: *mut Self) {
        Self::BuildCall_1_Register_Register(
            this,
            Self::FeedbackSlot(this, 3),
            JSParameterCount(1) as u32,
            Self::RegisterOperand(this, 1),
            Self::RegisterOperand(this, 2),
        );
    }

    pub unsafe fn VisitCallProperty2(this: *mut Self) {
        Self::BuildCall_1_Register_Register_Register(
            this,
            Self::FeedbackSlot(this, 4),
            JSParameterCount(2) as u32,
            Self::RegisterOperand(this, 1),
            Self::RegisterOperand(this, 2),
            Self::RegisterOperand(this, 3),
        );
    }

    pub unsafe fn VisitCallUndefinedReceiver(this: *mut Self) {
        let args = BytecodeArrayIterator::GetRegisterListOperand(Self::iterator(this), 1);
        let arg_count = JSParameterCount(args.register_count()) as u32;
        Self::BuildCall_0_RootIndex_RegisterList(
            this,
            Self::FeedbackSlot(this, 3),
            arg_count,
            root_index::kUndefinedValue,
            args,
        );
    }

    pub unsafe fn VisitCallUndefinedReceiver0(this: *mut Self) {
        Self::BuildCall_0_RootIndex(
            this,
            Self::FeedbackSlot(this, 1),
            JSParameterCount(0) as u32,
            root_index::kUndefinedValue,
        );
    }

    pub unsafe fn VisitCallUndefinedReceiver1(this: *mut Self) {
        Self::BuildCall_0_RootIndex_Register(
            this,
            Self::FeedbackSlot(this, 2),
            JSParameterCount(1) as u32,
            root_index::kUndefinedValue,
            Self::RegisterOperand(this, 1),
        );
    }

    pub unsafe fn VisitCallUndefinedReceiver2(this: *mut Self) {
        Self::BuildCall_0_RootIndex_Register_Register(
            this,
            Self::FeedbackSlot(this, 3),
            JSParameterCount(2) as u32,
            root_index::kUndefinedValue,
            Self::RegisterOperand(this, 1),
            Self::RegisterOperand(this, 2),
        );
    }

    pub unsafe fn VisitCallWithSpread(this: *mut Self) {
        let mut args = BytecodeArrayIterator::GetRegisterListOperand(Self::iterator(this), 1);
        // Do not push the spread argument
        let spread_register: crate::src::interpreter::bytecode_register::Register = args.last_register();
        args = RegisterList::Truncate(&raw mut args, args.register_count().wrapping_sub(1));
        let arg_count = args.register_count() as u32;
        Self::CallBuiltin_35_Register_u32_1491(
            this,
            Self::RegisterOperand(this, 0),
            arg_count,
            spread_register,
            Self::FeedbackSlot(this, 3),
            args,
        );
    }

    pub unsafe fn VisitCallRuntime(this: *mut Self) {
        Self::CallRuntime_RegisterList(
            this,
            BytecodeArrayIterator::GetRuntimeIdOperand(Self::iterator(this), 0),
            BytecodeArrayIterator::GetRegisterListOperand(Self::iterator(this), 1),
        );
    }

    pub unsafe fn VisitCallRuntimeForPair(this: *mut Self) {
        let builtin = BytecodeArrayIterator::GetRuntimeIdOperand(Self::iterator(this), 0);
        match builtin {
            Runtime::kLoadLookupSlotForCall => {
                // TODO(olivf) Once we have more builtins to support here we should find
                // out how to do this generically.
                let in_ = BytecodeArrayIterator::GetRegisterListOperand(Self::iterator(this), 1);
                let out = BytecodeArrayIterator::GetRegisterPairOperand(Self::iterator(this), 3);
                let mut scratch_scope = rt::room!(BaselineAssembler_ScratchRegisterScope);
                BaselineAssembler_ScratchRegisterScope::ctor(&raw mut scratch_scope, &raw mut (*this).basm_);
                let _scratch_scope = rt::guard(&raw mut scratch_scope);
                let out_reg = BaselineAssembler_ScratchRegisterScope::AcquireScratch(&raw mut scratch_scope);
                BaselineAssembler::RegisterFrameAddress(&raw mut (*this).basm_, out.first, out_reg);
                Self::CallRuntime_Register_Register(
                    this,
                    Runtime::kLoadLookupSlotForCall_Baseline,
                    in_.first_register(),
                    out_reg,
                );
            }
            _ => {
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
        }
    }

    pub unsafe fn VisitCallJSRuntime(this: *mut Self) {
        let args = BytecodeArrayIterator::GetRegisterListOperand(Self::iterator(this), 1);
        let arg_count = JSParameterCount(args.register_count()) as u32;
        BaselineAssembler::LoadContext(&raw mut (*this).basm_, kContextRegister);
        BaselineAssembler::LoadNativeContextSlot(
            &raw mut (*this).basm_,
            kJavaScriptCallTargetRegister,
            BytecodeArrayIterator::GetNativeContextIndexOperand(Self::iterator(this), 0),
        );
        Self::CallBuiltin_20_Register_u32_6753(
            this,
            kJavaScriptCallTargetRegister,
            arg_count,
            root_index::kUndefinedValue,
            args,
        );
    }

    pub unsafe fn VisitInvokeIntrinsic(this: *mut Self) {
        let intrinsic_id = BytecodeArrayIterator::GetIntrinsicIdOperand(Self::iterator(this), 0);
        let args = BytecodeArrayIterator::GetRegisterListOperand(Self::iterator(this), 1);
        match intrinsic_id {
            Runtime::kInlineAsyncFunctionAwait => {
                Self::VisitIntrinsicAsyncFunctionAwait(this, args);
            }
            Runtime::kInlineAsyncFunctionEnter => {
                Self::VisitIntrinsicAsyncFunctionEnter(this, args);
            }
            Runtime::kInlineAsyncFunctionReject => {
                Self::VisitIntrinsicAsyncFunctionReject(this, args);
            }
            Runtime::kInlineAsyncFunctionResolve => {
                Self::VisitIntrinsicAsyncFunctionResolve(this, args);
            }
            Runtime::kInlineAsyncGeneratorAwait => {
                Self::VisitIntrinsicAsyncGeneratorAwait(this, args);
            }
            Runtime::kInlineAsyncGeneratorReject => {
                Self::VisitIntrinsicAsyncGeneratorReject(this, args);
            }
            Runtime::kInlineAsyncGeneratorResolve => {
                Self::VisitIntrinsicAsyncGeneratorResolve(this, args);
            }
            Runtime::kInlineAsyncGeneratorYieldWithAwait => {
                Self::VisitIntrinsicAsyncGeneratorYieldWithAwait(this, args);
            }
            Runtime::kInlineCreateJSGeneratorObject => {
                Self::VisitIntrinsicCreateJSGeneratorObject(this, args);
            }
            Runtime::kInlineGeneratorGetResumeMode => {
                Self::VisitIntrinsicGeneratorGetResumeMode(this, args);
            }
            Runtime::kInlineGeneratorClose => {
                Self::VisitIntrinsicGeneratorClose(this, args);
            }
            Runtime::kInlineGetImportMetaObject => {
                Self::VisitIntrinsicGetImportMetaObject(this, args);
            }
            Runtime::kInlineCopyDataProperties => {
                Self::VisitIntrinsicCopyDataProperties(this, args);
            }
            Runtime::kInlineCopyDataPropertiesWithExcludedPropertiesOnStack => {
                Self::VisitIntrinsicCopyDataPropertiesWithExcludedPropertiesOnStack(this, args);
            }
            Runtime::kInlineCreateIterResultObject => {
                Self::VisitIntrinsicCreateIterResultObject(this, args);
            }
            Runtime::kInlineGeneratorYieldResult => {
                Self::VisitIntrinsicGeneratorYieldResult(this, args);
            }
            Runtime::kInlineCreateAsyncFromSyncIterator => {
                Self::VisitIntrinsicCreateAsyncFromSyncIterator(this, args);
            }
            _ => {
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
        }
    }

    pub unsafe fn VisitIntrinsicCopyDataProperties(this: *mut Self, args: RegisterList) {
        Self::CallBuiltin_192_RegisterList(this, args);
    }

    pub unsafe fn VisitIntrinsicCopyDataPropertiesWithExcludedPropertiesOnStack(this: *mut Self, args: RegisterList) {
        let mut scratch_scope = rt::room!(BaselineAssembler_ScratchRegisterScope);
        BaselineAssembler_ScratchRegisterScope::ctor(&raw mut scratch_scope, &raw mut (*this).basm_);
        let _scratch_scope = rt::guard(&raw mut scratch_scope);
        let rscratch = BaselineAssembler_ScratchRegisterScope::AcquireScratch(&raw mut scratch_scope);
        // Use an offset from args[0] instead of args[1] to pass a valid "end of"
        // pointer in the case where args.register_count() == 1.
        BaselineAssembler::RegisterFrameAddress(
            &raw mut (*this).basm_,
            crate::src::interpreter::bytecode_register::Register::new(args.op_index(0).index().wrapping_add(1)),
            rscratch,
        );
        Self::CallBuiltin_197_Register_i32_Register(
            this,
            args.op_index(0),
            args.register_count().wrapping_sub(1),
            rscratch,
        );
    }

    pub unsafe fn VisitIntrinsicCreateIterResultObject(this: *mut Self, args: RegisterList) {
        Self::CallBuiltin_409_RegisterList(this, args);
    }

    pub unsafe fn VisitIntrinsicCreateAsyncFromSyncIterator(this: *mut Self, args: RegisterList) {
        Self::CallBuiltin_1133_Register(this, args.op_index(0));
    }

    pub unsafe fn VisitIntrinsicCreateJSGeneratorObject(this: *mut Self, args: RegisterList) {
        Self::CallBuiltin_410_RegisterList(this, args);
    }

    pub unsafe fn VisitIntrinsicGeneratorGetResumeMode(this: *mut Self, args: RegisterList) {
        BaselineAssembler::LoadRegister(&raw mut (*this).basm_, kInterpreterAccumulatorRegister, args.op_index(0));
        BaselineAssembler::LoadTaggedField(
            &raw mut (*this).basm_,
            kInterpreterAccumulatorRegister,
            kInterpreterAccumulatorRegister,
            offset_of!(JSGeneratorObject, resume_mode_) as i32,
        );
    }

    pub unsafe fn VisitIntrinsicGeneratorClose(this: *mut Self, args: RegisterList) {
        BaselineAssembler::LoadRegister(&raw mut (*this).basm_, kInterpreterAccumulatorRegister, args.op_index(0));
        BaselineAssembler::StoreTaggedSignedField(
            &raw mut (*this).basm_,
            kInterpreterAccumulatorRegister,
            offset_of!(JSGeneratorObject, continuation_) as i32,
            Smi::FromInt(JSGeneratorObject::kGeneratorClosed),
        );
        BaselineAssembler::LoadRoot(
            &raw mut (*this).basm_,
            kInterpreterAccumulatorRegister,
            root_index::kUndefinedValue,
        );
    }

    pub unsafe fn VisitIntrinsicGetImportMetaObject(this: *mut Self, args: RegisterList) {
        Self::CallBuiltin_1130(this);
    }

    pub unsafe fn VisitIntrinsicAsyncFunctionAwait(this: *mut Self, args: RegisterList) {
        Self::CallBuiltin_275_RegisterList(this, args);
    }

    pub unsafe fn VisitIntrinsicAsyncFunctionEnter(this: *mut Self, args: RegisterList) {
        Self::CallBuiltin_271_RegisterList(this, args);
    }

    pub unsafe fn VisitIntrinsicAsyncFunctionReject(this: *mut Self, args: RegisterList) {
        Self::CallBuiltin_272_RegisterList(this, args);
    }

    pub unsafe fn VisitIntrinsicAsyncFunctionResolve(this: *mut Self, args: RegisterList) {
        Self::CallBuiltin_273_RegisterList(this, args);
    }

    pub unsafe fn VisitIntrinsicGeneratorYieldResult(this: *mut Self, args: RegisterList) {
        let generator = WriteBarrierDescriptor::ObjectRegister();
        let mut allocate = Label::new();
        let mut done = Label::new();
        BaselineAssembler::LoadRegister(&raw mut (*this).basm_, generator, args.op_index(1));
        BaselineAssembler::LoadTaggedField(
            &raw mut (*this).basm_,
            kInterpreterAccumulatorRegister,
            generator,
            offset_of!(JSGeneratorObject, resume_mode_) as i32,
        );
        BaselineAssembler::JumpIfSmi_Condition(
            &raw mut (*this).basm_,
            kNotEqual,
            kInterpreterAccumulatorRegister,
            Smi::FromInt(JSGeneratorObject::kNextTrySkipAlloc as i32),
            &raw mut allocate,
            Label::kFar,
        );
        BaselineAssembler::StoreTaggedSignedField(
            &raw mut (*this).basm_,
            generator,
            offset_of!(JSGeneratorObject, resume_mode_) as i32,
            Smi::FromInt(JSGeneratorObject::kNextAllocSkipped as i32),
        );
        BaselineAssembler::LoadRegister(&raw mut (*this).basm_, kInterpreterAccumulatorRegister, args.op_index(0));
        BaselineAssembler::Jump(&raw mut (*this).basm_, &raw mut done, Label::kFar);
        BaselineAssembler::Bind(&raw mut (*this).basm_, &raw mut allocate);
        Self::CallBuiltin_409_Register_RootIndex(this, args.op_index(0), root_index::kFalseValue);
        BaselineAssembler::Bind(&raw mut (*this).basm_, &raw mut done);
    }

    pub unsafe fn VisitIntrinsicAsyncGeneratorAwait(this: *mut Self, args: RegisterList) {
        Self::CallBuiltin_887_RegisterList(this, args);
    }

    pub unsafe fn VisitIntrinsicAsyncGeneratorReject(this: *mut Self, args: RegisterList) {
        Self::CallBuiltin_879_RegisterList(this, args);
    }

    pub unsafe fn VisitIntrinsicAsyncGeneratorResolve(this: *mut Self, args: RegisterList) {
        Self::CallBuiltin_878_RegisterList(this, args);
    }

    pub unsafe fn VisitIntrinsicAsyncGeneratorYieldWithAwait(this: *mut Self, args: RegisterList) {
        Self::CallBuiltin_880_RegisterList(this, args);
    }

    pub unsafe fn VisitConstruct(this: *mut Self) {
        let args = BytecodeArrayIterator::GetRegisterListOperand(Self::iterator(this), 1);
        let arg_count = JSParameterCount(args.register_count()) as u32;
        Self::CallBuiltin_59_Register_5dea(
            this,
            Self::RegisterOperand(this, 0),
            kInterpreterAccumulatorRegister,
            arg_count,
            Self::FeedbackSlot(this, 3),
            root_index::kUndefinedValue,
            args,
        );
    }

    pub unsafe fn VisitConstructWithSpread(this: *mut Self) {
        let mut args = BytecodeArrayIterator::GetRegisterListOperand(Self::iterator(this), 1);
        // Do not push the spread argument
        let spread_register: crate::src::interpreter::bytecode_register::Register = args.last_register();
        args = RegisterList::Truncate(&raw mut args, args.register_count().wrapping_sub(1));
        let arg_count = JSParameterCount(args.register_count()) as u32;
        let new_target = StaticCallInterfaceDescriptor_d798::GetRegisterParameter(
            ConstructWithSpread_BaselineDescriptor::kNewTarget as i32,
        );
        BaselineAssembler::baseline_Move_Register_Register_d40a7(
            &raw mut (*this).basm_,
            new_target,
            kInterpreterAccumulatorRegister,
        );
        Self::CallBuiltin_51_Register_1c90(
            this,
            Self::RegisterOperand(this, 0),
            new_target,
            arg_count,
            spread_register,
            Self::FeedbackSlotAsTagged(this, 3),
            root_index::kUndefinedValue,
            args,
        );
    }

    pub unsafe fn VisitConstructForwardAllArgs(this: *mut Self) {
        let new_target = StaticCallInterfaceDescriptor_df21::GetRegisterParameter(
            ConstructForwardAllArgs_BaselineDescriptor::kNewTarget,
        );
        BaselineAssembler::baseline_Move_Register_Register_d40a7(
            &raw mut (*this).basm_,
            new_target,
            kInterpreterAccumulatorRegister,
        );
        Self::CallBuiltin_56_Register_5713(
            this,
            Self::RegisterOperand(this, 0),
            new_target,
            Self::FeedbackSlotAsTagged(this, 1),
        );
    }

    pub unsafe fn GetCompareBranchCandidate(this: *mut Self) -> optional_CompareBranchCandidate {
        if FlagValues::slow_debug_code.to_bool() {
            return optional_CompareBranchCandidate::new(nullopt);
        }
        let no_gc = DisallowGarbageCollection::new();
        let mut next_iterator = rt::room!(BytecodeArrayIterator);
        BytecodeArrayIterator::Clone_(&raw mut next_iterator, Self::iterator(this), no_gc);
        let _next_iterator = rt::guard(&raw mut next_iterator);
        BytecodeArrayIterator::Advance(&raw mut next_iterator);
        match BytecodeArrayIterator::current_bytecode(&raw const next_iterator) {
            bytecode::kJumpIfTrue | bytecode::kJumpIfTrueConstant => {
                optional_CompareBranchCandidate::new_CompareBranchCandidate_0(BaselineCompiler_CompareBranchCandidate {
                    true_offset: BytecodeArrayIterator::GetJumpTargetOffset(&raw const next_iterator),
                    false_offset: BytecodeArrayIterator::next_offset(&raw const next_iterator),
                })
            }
            bytecode::kJumpIfFalse | bytecode::kJumpIfFalseConstant => {
                optional_CompareBranchCandidate::new_CompareBranchCandidate_0(BaselineCompiler_CompareBranchCandidate {
                    true_offset: BytecodeArrayIterator::next_offset(&raw const next_iterator),
                    false_offset: BytecodeArrayIterator::GetJumpTargetOffset(&raw const next_iterator),
                })
            }
            _ => optional_CompareBranchCandidate::new(nullopt),
        }
    }

    pub unsafe fn TryEmitInlineSmiCompare_16_642_636(
        this: *mut Self,
        feedback_type: CompareOperationFeedback_Type,
        feedback_index_offset: i32,
    ) -> bool {
        if !(*v8_flags.p()).sparkplug_inline_smi.to_bool() {
            return false;
        }
        if feedback_type as i32 != CompareOperationFeedback::kSignedSmall as i32 {
            return false;
        }
        let mut slow = Label::new();
        let mut done = Label::new();
        let mut if_true = Label::new();
        let mut candidate = Self::GetCompareBranchCandidate(this);
        let mut scratch_scope = rt::room!(BaselineAssembler_ScratchRegisterScope);
        BaselineAssembler_ScratchRegisterScope::ctor(&raw mut scratch_scope, &raw mut (*this).basm_);
        let _scratch_scope = rt::guard(&raw mut scratch_scope);
        let mut lhs = BaselineAssembler_ScratchRegisterScope::AcquireScratch(&raw mut scratch_scope);
        BaselineAssembler::baseline_Move_Register_Register_46cee(
            &raw mut (*this).basm_,
            lhs,
            Self::RegisterOperand(this, 0),
        );
        BaselineAssembler::JumpIfNotSmi(&raw mut (*this).basm_, lhs, &raw mut slow, Label::kNear);
        let jump_if_true = BaselineCompiler_TryEmitInlineSmiCompare_16_642_636_Lambda {
            this_: this,
            lhs: &raw mut lhs,
            slow: &raw mut slow,
        };
        if candidate.to_bool() {
            BaselineCompiler_TryEmitInlineSmiCompare_16_642_636_Lambda::call(
                &raw const jump_if_true,
                &raw mut if_true,
                Label::kNear,
            );
            BaselineAssembler::LoadRoot(
                &raw mut (*this).basm_,
                kInterpreterAccumulatorRegister,
                root_index::kFalseValue,
            );
            BaselineAssembler::Jump(
                &raw mut (*this).basm_,
                Self::EnsureLabel(
                    this,
                    (*optional_CompareBranchCandidate::op_arrow(&raw mut candidate)).false_offset,
                    StrongAlias_MarkAsIndirectJumpTargetTag_bool::new(false),
                ),
                Label::kFar,
            );
            BaselineAssembler::Bind(&raw mut (*this).basm_, &raw mut if_true);
            BaselineAssembler::LoadRoot(
                &raw mut (*this).basm_,
                kInterpreterAccumulatorRegister,
                root_index::kTrueValue,
            );
            BaselineAssembler::Jump(
                &raw mut (*this).basm_,
                Self::EnsureLabel(
                    this,
                    (*optional_CompareBranchCandidate::op_arrow(&raw mut candidate)).true_offset,
                    StrongAlias_MarkAsIndirectJumpTargetTag_bool::new(false),
                ),
                Label::kFar,
            );
        } else {
            {
                rt::large_temp!(t_1, __Cr_function_fn_be4d5);
                __Cr_function_fn_be4d5::__Cr_ctor_Lambda_void_Lambda_647_041f1(t_1.p(), jump_if_true);
                Self::SelectBooleanConstant(this, kInterpreterAccumulatorRegister, t_1.live());
            }
            BaselineAssembler::Jump(&raw mut (*this).basm_, &raw mut done, Label::kFar);
        }
        BaselineAssembler::Bind(&raw mut (*this).basm_, &raw mut slow);
        if (*this).allow_sparkplug_plus_ {
            Self::CallBuiltin_642_Register_Register_i32(
                this,
                Self::RegisterOperand(this, 0),
                kInterpreterAccumulatorRegister,
                feedback_index_offset,
            );
        } else {
            Self::CallBuiltin_636_Register_Register_i32(
                this,
                Self::RegisterOperand(this, 0),
                kInterpreterAccumulatorRegister,
                feedback_index_offset,
            );
        }
        BaselineAssembler::Bind(&raw mut (*this).basm_, &raw mut done);
        true
    }

    pub unsafe fn TryEmitInlineSmiCompare_20_664_656(
        this: *mut Self,
        feedback_type: CompareOperationFeedback_Type,
        feedback_index_offset: i32,
    ) -> bool {
        if !(*v8_flags.p()).sparkplug_inline_smi.to_bool() {
            return false;
        }
        if feedback_type as i32 != CompareOperationFeedback::kSignedSmall as i32 {
            return false;
        }
        let mut slow = Label::new();
        let mut done = Label::new();
        let mut if_true = Label::new();
        let mut candidate = Self::GetCompareBranchCandidate(this);
        let mut scratch_scope = rt::room!(BaselineAssembler_ScratchRegisterScope);
        BaselineAssembler_ScratchRegisterScope::ctor(&raw mut scratch_scope, &raw mut (*this).basm_);
        let _scratch_scope = rt::guard(&raw mut scratch_scope);
        let mut lhs = BaselineAssembler_ScratchRegisterScope::AcquireScratch(&raw mut scratch_scope);
        BaselineAssembler::baseline_Move_Register_Register_46cee(
            &raw mut (*this).basm_,
            lhs,
            Self::RegisterOperand(this, 0),
        );
        BaselineAssembler::JumpIfNotBothSmi(
            &raw mut (*this).basm_,
            lhs,
            kInterpreterAccumulatorRegister,
            &raw mut slow,
            Label::kNear,
        );
        let jump_if_true =
            BaselineCompiler_TryEmitInlineSmiCompare_20_664_656_Lambda { this_: this, lhs: &raw mut lhs };
        if candidate.to_bool() {
            BaselineCompiler_TryEmitInlineSmiCompare_20_664_656_Lambda::call(
                &raw const jump_if_true,
                &raw mut if_true,
                Label::kNear,
            );
            BaselineAssembler::LoadRoot(
                &raw mut (*this).basm_,
                kInterpreterAccumulatorRegister,
                root_index::kFalseValue,
            );
            BaselineAssembler::Jump(
                &raw mut (*this).basm_,
                Self::EnsureLabel(
                    this,
                    (*optional_CompareBranchCandidate::op_arrow(&raw mut candidate)).false_offset,
                    StrongAlias_MarkAsIndirectJumpTargetTag_bool::new(false),
                ),
                Label::kFar,
            );
            BaselineAssembler::Bind(&raw mut (*this).basm_, &raw mut if_true);
            BaselineAssembler::LoadRoot(
                &raw mut (*this).basm_,
                kInterpreterAccumulatorRegister,
                root_index::kTrueValue,
            );
            BaselineAssembler::Jump(
                &raw mut (*this).basm_,
                Self::EnsureLabel(
                    this,
                    (*optional_CompareBranchCandidate::op_arrow(&raw mut candidate)).true_offset,
                    StrongAlias_MarkAsIndirectJumpTargetTag_bool::new(false),
                ),
                Label::kFar,
            );
        } else {
            {
                rt::large_temp!(t_1, __Cr_function_fn_be4d5);
                __Cr_function_fn_be4d5::__Cr_ctor_Lambda_void_Lambda_647_6a286(t_1.p(), jump_if_true);
                Self::SelectBooleanConstant(this, kInterpreterAccumulatorRegister, t_1.live());
            }
            BaselineAssembler::Jump(&raw mut (*this).basm_, &raw mut done, Label::kFar);
        }
        BaselineAssembler::Bind(&raw mut (*this).basm_, &raw mut slow);
        if (*this).allow_sparkplug_plus_ {
            Self::CallBuiltin_664_Register_Register_i32(
                this,
                Self::RegisterOperand(this, 0),
                kInterpreterAccumulatorRegister,
                feedback_index_offset,
            );
        } else {
            Self::CallBuiltin_656_Register_Register_i32(
                this,
                Self::RegisterOperand(this, 0),
                kInterpreterAccumulatorRegister,
                feedback_index_offset,
            );
        }
        BaselineAssembler::Bind(&raw mut (*this).basm_, &raw mut done);
        true
    }

    pub unsafe fn TryEmitInlineSmiCompare_21_672_658(
        this: *mut Self,
        feedback_type: CompareOperationFeedback_Type,
        feedback_index_offset: i32,
    ) -> bool {
        if !(*v8_flags.p()).sparkplug_inline_smi.to_bool() {
            return false;
        }
        if feedback_type as i32 != CompareOperationFeedback::kSignedSmall as i32 {
            return false;
        }
        let mut slow = Label::new();
        let mut done = Label::new();
        let mut if_true = Label::new();
        let mut candidate = Self::GetCompareBranchCandidate(this);
        let mut scratch_scope = rt::room!(BaselineAssembler_ScratchRegisterScope);
        BaselineAssembler_ScratchRegisterScope::ctor(&raw mut scratch_scope, &raw mut (*this).basm_);
        let _scratch_scope = rt::guard(&raw mut scratch_scope);
        let mut lhs = BaselineAssembler_ScratchRegisterScope::AcquireScratch(&raw mut scratch_scope);
        BaselineAssembler::baseline_Move_Register_Register_46cee(
            &raw mut (*this).basm_,
            lhs,
            Self::RegisterOperand(this, 0),
        );
        BaselineAssembler::JumpIfNotBothSmi(
            &raw mut (*this).basm_,
            lhs,
            kInterpreterAccumulatorRegister,
            &raw mut slow,
            Label::kNear,
        );
        let jump_if_true =
            BaselineCompiler_TryEmitInlineSmiCompare_21_672_658_Lambda { this_: this, lhs: &raw mut lhs };
        if candidate.to_bool() {
            BaselineCompiler_TryEmitInlineSmiCompare_21_672_658_Lambda::call(
                &raw const jump_if_true,
                &raw mut if_true,
                Label::kNear,
            );
            BaselineAssembler::LoadRoot(
                &raw mut (*this).basm_,
                kInterpreterAccumulatorRegister,
                root_index::kFalseValue,
            );
            BaselineAssembler::Jump(
                &raw mut (*this).basm_,
                Self::EnsureLabel(
                    this,
                    (*optional_CompareBranchCandidate::op_arrow(&raw mut candidate)).false_offset,
                    StrongAlias_MarkAsIndirectJumpTargetTag_bool::new(false),
                ),
                Label::kFar,
            );
            BaselineAssembler::Bind(&raw mut (*this).basm_, &raw mut if_true);
            BaselineAssembler::LoadRoot(
                &raw mut (*this).basm_,
                kInterpreterAccumulatorRegister,
                root_index::kTrueValue,
            );
            BaselineAssembler::Jump(
                &raw mut (*this).basm_,
                Self::EnsureLabel(
                    this,
                    (*optional_CompareBranchCandidate::op_arrow(&raw mut candidate)).true_offset,
                    StrongAlias_MarkAsIndirectJumpTargetTag_bool::new(false),
                ),
                Label::kFar,
            );
        } else {
            {
                rt::large_temp!(t_1, __Cr_function_fn_be4d5);
                __Cr_function_fn_be4d5::__Cr_ctor_Lambda_void_Lambda_647_21efa(t_1.p(), jump_if_true);
                Self::SelectBooleanConstant(this, kInterpreterAccumulatorRegister, t_1.live());
            }
            BaselineAssembler::Jump(&raw mut (*this).basm_, &raw mut done, Label::kFar);
        }
        BaselineAssembler::Bind(&raw mut (*this).basm_, &raw mut slow);
        if (*this).allow_sparkplug_plus_ {
            Self::CallBuiltin_672_Register_Register_i32(
                this,
                Self::RegisterOperand(this, 0),
                kInterpreterAccumulatorRegister,
                feedback_index_offset,
            );
        } else {
            Self::CallBuiltin_658_Register_Register_i32(
                this,
                Self::RegisterOperand(this, 0),
                kInterpreterAccumulatorRegister,
                feedback_index_offset,
            );
        }
        BaselineAssembler::Bind(&raw mut (*this).basm_, &raw mut done);
        true
    }

    pub unsafe fn TryEmitInlineSmiCompare_18_660_655(
        this: *mut Self,
        feedback_type: CompareOperationFeedback_Type,
        feedback_index_offset: i32,
    ) -> bool {
        if !(*v8_flags.p()).sparkplug_inline_smi.to_bool() {
            return false;
        }
        if feedback_type as i32 != CompareOperationFeedback::kSignedSmall as i32 {
            return false;
        }
        let mut slow = Label::new();
        let mut done = Label::new();
        let mut if_true = Label::new();
        let mut candidate = Self::GetCompareBranchCandidate(this);
        let mut scratch_scope = rt::room!(BaselineAssembler_ScratchRegisterScope);
        BaselineAssembler_ScratchRegisterScope::ctor(&raw mut scratch_scope, &raw mut (*this).basm_);
        let _scratch_scope = rt::guard(&raw mut scratch_scope);
        let mut lhs = BaselineAssembler_ScratchRegisterScope::AcquireScratch(&raw mut scratch_scope);
        BaselineAssembler::baseline_Move_Register_Register_46cee(
            &raw mut (*this).basm_,
            lhs,
            Self::RegisterOperand(this, 0),
        );
        BaselineAssembler::JumpIfNotBothSmi(
            &raw mut (*this).basm_,
            lhs,
            kInterpreterAccumulatorRegister,
            &raw mut slow,
            Label::kNear,
        );
        let jump_if_true =
            BaselineCompiler_TryEmitInlineSmiCompare_18_660_655_Lambda { this_: this, lhs: &raw mut lhs };
        if candidate.to_bool() {
            BaselineCompiler_TryEmitInlineSmiCompare_18_660_655_Lambda::call(
                &raw const jump_if_true,
                &raw mut if_true,
                Label::kNear,
            );
            BaselineAssembler::LoadRoot(
                &raw mut (*this).basm_,
                kInterpreterAccumulatorRegister,
                root_index::kFalseValue,
            );
            BaselineAssembler::Jump(
                &raw mut (*this).basm_,
                Self::EnsureLabel(
                    this,
                    (*optional_CompareBranchCandidate::op_arrow(&raw mut candidate)).false_offset,
                    StrongAlias_MarkAsIndirectJumpTargetTag_bool::new(false),
                ),
                Label::kFar,
            );
            BaselineAssembler::Bind(&raw mut (*this).basm_, &raw mut if_true);
            BaselineAssembler::LoadRoot(
                &raw mut (*this).basm_,
                kInterpreterAccumulatorRegister,
                root_index::kTrueValue,
            );
            BaselineAssembler::Jump(
                &raw mut (*this).basm_,
                Self::EnsureLabel(
                    this,
                    (*optional_CompareBranchCandidate::op_arrow(&raw mut candidate)).true_offset,
                    StrongAlias_MarkAsIndirectJumpTargetTag_bool::new(false),
                ),
                Label::kFar,
            );
        } else {
            {
                rt::large_temp!(t_1, __Cr_function_fn_be4d5);
                __Cr_function_fn_be4d5::__Cr_ctor_Lambda_void_Lambda_647_89acd(t_1.p(), jump_if_true);
                Self::SelectBooleanConstant(this, kInterpreterAccumulatorRegister, t_1.live());
            }
            BaselineAssembler::Jump(&raw mut (*this).basm_, &raw mut done, Label::kFar);
        }
        BaselineAssembler::Bind(&raw mut (*this).basm_, &raw mut slow);
        if (*this).allow_sparkplug_plus_ {
            Self::CallBuiltin_660_Register_Register_i32(
                this,
                Self::RegisterOperand(this, 0),
                kInterpreterAccumulatorRegister,
                feedback_index_offset,
            );
        } else {
            Self::CallBuiltin_655_Register_Register_i32(
                this,
                Self::RegisterOperand(this, 0),
                kInterpreterAccumulatorRegister,
                feedback_index_offset,
            );
        }
        BaselineAssembler::Bind(&raw mut (*this).basm_, &raw mut done);
        true
    }

    pub unsafe fn TryEmitInlineSmiCompare_19_668_657(
        this: *mut Self,
        feedback_type: CompareOperationFeedback_Type,
        feedback_index_offset: i32,
    ) -> bool {
        if !(*v8_flags.p()).sparkplug_inline_smi.to_bool() {
            return false;
        }
        if feedback_type as i32 != CompareOperationFeedback::kSignedSmall as i32 {
            return false;
        }
        let mut slow = Label::new();
        let mut done = Label::new();
        let mut if_true = Label::new();
        let mut candidate = Self::GetCompareBranchCandidate(this);
        let mut scratch_scope = rt::room!(BaselineAssembler_ScratchRegisterScope);
        BaselineAssembler_ScratchRegisterScope::ctor(&raw mut scratch_scope, &raw mut (*this).basm_);
        let _scratch_scope = rt::guard(&raw mut scratch_scope);
        let mut lhs = BaselineAssembler_ScratchRegisterScope::AcquireScratch(&raw mut scratch_scope);
        BaselineAssembler::baseline_Move_Register_Register_46cee(
            &raw mut (*this).basm_,
            lhs,
            Self::RegisterOperand(this, 0),
        );
        BaselineAssembler::JumpIfNotBothSmi(
            &raw mut (*this).basm_,
            lhs,
            kInterpreterAccumulatorRegister,
            &raw mut slow,
            Label::kNear,
        );
        let jump_if_true =
            BaselineCompiler_TryEmitInlineSmiCompare_19_668_657_Lambda { this_: this, lhs: &raw mut lhs };
        if candidate.to_bool() {
            BaselineCompiler_TryEmitInlineSmiCompare_19_668_657_Lambda::call(
                &raw const jump_if_true,
                &raw mut if_true,
                Label::kNear,
            );
            BaselineAssembler::LoadRoot(
                &raw mut (*this).basm_,
                kInterpreterAccumulatorRegister,
                root_index::kFalseValue,
            );
            BaselineAssembler::Jump(
                &raw mut (*this).basm_,
                Self::EnsureLabel(
                    this,
                    (*optional_CompareBranchCandidate::op_arrow(&raw mut candidate)).false_offset,
                    StrongAlias_MarkAsIndirectJumpTargetTag_bool::new(false),
                ),
                Label::kFar,
            );
            BaselineAssembler::Bind(&raw mut (*this).basm_, &raw mut if_true);
            BaselineAssembler::LoadRoot(
                &raw mut (*this).basm_,
                kInterpreterAccumulatorRegister,
                root_index::kTrueValue,
            );
            BaselineAssembler::Jump(
                &raw mut (*this).basm_,
                Self::EnsureLabel(
                    this,
                    (*optional_CompareBranchCandidate::op_arrow(&raw mut candidate)).true_offset,
                    StrongAlias_MarkAsIndirectJumpTargetTag_bool::new(false),
                ),
                Label::kFar,
            );
        } else {
            {
                rt::large_temp!(t_1, __Cr_function_fn_be4d5);
                __Cr_function_fn_be4d5::__Cr_ctor_Lambda_void_Lambda_647_79502(t_1.p(), jump_if_true);
                Self::SelectBooleanConstant(this, kInterpreterAccumulatorRegister, t_1.live());
            }
            BaselineAssembler::Jump(&raw mut (*this).basm_, &raw mut done, Label::kFar);
        }
        BaselineAssembler::Bind(&raw mut (*this).basm_, &raw mut slow);
        if (*this).allow_sparkplug_plus_ {
            Self::CallBuiltin_668_Register_Register_i32(
                this,
                Self::RegisterOperand(this, 0),
                kInterpreterAccumulatorRegister,
                feedback_index_offset,
            );
        } else {
            Self::CallBuiltin_657_Register_Register_i32(
                this,
                Self::RegisterOperand(this, 0),
                kInterpreterAccumulatorRegister,
                feedback_index_offset,
            );
        }
        BaselineAssembler::Bind(&raw mut (*this).basm_, &raw mut done);
        true
    }

    pub unsafe fn TryEmitInlineSmiCompare_17_652_645(
        this: *mut Self,
        feedback_type: CompareOperationFeedback_Type,
        feedback_index_offset: i32,
    ) -> bool {
        if !(*v8_flags.p()).sparkplug_inline_smi.to_bool() {
            return false;
        }
        if feedback_type as i32 != CompareOperationFeedback::kSignedSmall as i32 {
            return false;
        }
        let mut slow = Label::new();
        let mut done = Label::new();
        let mut if_true = Label::new();
        let mut candidate = Self::GetCompareBranchCandidate(this);
        let mut scratch_scope = rt::room!(BaselineAssembler_ScratchRegisterScope);
        BaselineAssembler_ScratchRegisterScope::ctor(&raw mut scratch_scope, &raw mut (*this).basm_);
        let _scratch_scope = rt::guard(&raw mut scratch_scope);
        let mut lhs = BaselineAssembler_ScratchRegisterScope::AcquireScratch(&raw mut scratch_scope);
        BaselineAssembler::baseline_Move_Register_Register_46cee(
            &raw mut (*this).basm_,
            lhs,
            Self::RegisterOperand(this, 0),
        );
        BaselineAssembler::JumpIfNotSmi(&raw mut (*this).basm_, lhs, &raw mut slow, Label::kNear);
        let jump_if_true = BaselineCompiler_TryEmitInlineSmiCompare_17_652_645_Lambda {
            this_: this,
            lhs: &raw mut lhs,
            slow: &raw mut slow,
        };
        if candidate.to_bool() {
            BaselineCompiler_TryEmitInlineSmiCompare_17_652_645_Lambda::call(
                &raw const jump_if_true,
                &raw mut if_true,
                Label::kNear,
            );
            BaselineAssembler::LoadRoot(
                &raw mut (*this).basm_,
                kInterpreterAccumulatorRegister,
                root_index::kFalseValue,
            );
            BaselineAssembler::Jump(
                &raw mut (*this).basm_,
                Self::EnsureLabel(
                    this,
                    (*optional_CompareBranchCandidate::op_arrow(&raw mut candidate)).false_offset,
                    StrongAlias_MarkAsIndirectJumpTargetTag_bool::new(false),
                ),
                Label::kFar,
            );
            BaselineAssembler::Bind(&raw mut (*this).basm_, &raw mut if_true);
            BaselineAssembler::LoadRoot(
                &raw mut (*this).basm_,
                kInterpreterAccumulatorRegister,
                root_index::kTrueValue,
            );
            BaselineAssembler::Jump(
                &raw mut (*this).basm_,
                Self::EnsureLabel(
                    this,
                    (*optional_CompareBranchCandidate::op_arrow(&raw mut candidate)).true_offset,
                    StrongAlias_MarkAsIndirectJumpTargetTag_bool::new(false),
                ),
                Label::kFar,
            );
        } else {
            {
                rt::large_temp!(t_1, __Cr_function_fn_be4d5);
                __Cr_function_fn_be4d5::__Cr_ctor_Lambda_void_Lambda_647_2a47a(t_1.p(), jump_if_true);
                Self::SelectBooleanConstant(this, kInterpreterAccumulatorRegister, t_1.live());
            }
            BaselineAssembler::Jump(&raw mut (*this).basm_, &raw mut done, Label::kFar);
        }
        BaselineAssembler::Bind(&raw mut (*this).basm_, &raw mut slow);
        if (*this).allow_sparkplug_plus_ {
            Self::CallBuiltin_652_Register_Register_i32(
                this,
                Self::RegisterOperand(this, 0),
                kInterpreterAccumulatorRegister,
                feedback_index_offset,
            );
        } else {
            Self::CallBuiltin_645_Register_Register_i32(
                this,
                Self::RegisterOperand(this, 0),
                kInterpreterAccumulatorRegister,
                feedback_index_offset,
            );
        }
        BaselineAssembler::Bind(&raw mut (*this).basm_, &raw mut done);
        true
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BaselineCompiler_TryEmitInlineSmiCompare_16_642_636_Lambda {
    pub this_: *mut BaselineCompiler,
    pub lhs: *mut Register,
    pub slow: *mut Label,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BaselineCompiler_TryEmitInlineSmiCompare_17_652_645_Lambda {
    pub this_: *mut BaselineCompiler,
    pub lhs: *mut Register,
    pub slow: *mut Label,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BaselineCompiler_TryEmitInlineSmiCompare_19_668_657_Lambda {
    pub this_: *mut BaselineCompiler,
    pub lhs: *mut Register,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BaselineCompiler_TryEmitInlineSmiCompare_18_660_655_Lambda {
    pub this_: *mut BaselineCompiler,
    pub lhs: *mut Register,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BaselineCompiler_TryEmitInlineSmiCompare_21_672_658_Lambda {
    pub this_: *mut BaselineCompiler,
    pub lhs: *mut Register,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BaselineCompiler_TryEmitInlineSmiCompare_20_664_656_Lambda {
    pub this_: *mut BaselineCompiler,
    pub lhs: *mut Register,
}

impl BaselineCompiler_TryEmitInlineSmiCompare_16_642_636_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, true_target: *mut Label, distance: Label_Distance) {
        BaselineAssembler::JumpIfTagged_Condition_Register_Register_Label_ptr_Distance(
            &raw mut (*(*this).this_).basm_,
            kEqual,
            *(*this).lhs,
            kInterpreterAccumulatorRegister,
            true_target,
            distance,
        );
        BaselineAssembler::JumpIfNotSmi(
            &raw mut (*(*this).this_).basm_,
            kInterpreterAccumulatorRegister,
            (*this).slow,
            Label::kNear,
        );
    }
}

impl BaselineCompiler_TryEmitInlineSmiCompare_19_668_657_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, true_target: *mut Label, distance: Label_Distance) {
        BaselineAssembler::JumpIfTagged_Condition_Register_Register_Label_ptr_Distance(
            &raw mut (*(*this).this_).basm_,
            kLessThanEqual,
            *(*this).lhs,
            kInterpreterAccumulatorRegister,
            true_target,
            distance,
        );
    }
}

impl BaselineCompiler_TryEmitInlineSmiCompare_18_660_655_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, true_target: *mut Label, distance: Label_Distance) {
        BaselineAssembler::JumpIfTagged_Condition_Register_Register_Label_ptr_Distance(
            &raw mut (*(*this).this_).basm_,
            kLessThan,
            *(*this).lhs,
            kInterpreterAccumulatorRegister,
            true_target,
            distance,
        );
    }
}

impl BaselineCompiler_TryEmitInlineSmiCompare_21_672_658_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, true_target: *mut Label, distance: Label_Distance) {
        BaselineAssembler::JumpIfTagged_Condition_Register_Register_Label_ptr_Distance(
            &raw mut (*(*this).this_).basm_,
            kLessThanEqual,
            kInterpreterAccumulatorRegister,
            *(*this).lhs,
            true_target,
            distance,
        );
    }
}

impl BaselineCompiler_TryEmitInlineSmiCompare_17_652_645_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, true_target: *mut Label, distance: Label_Distance) {
        BaselineAssembler::JumpIfTagged_Condition_Register_Register_Label_ptr_Distance(
            &raw mut (*(*this).this_).basm_,
            kEqual,
            *(*this).lhs,
            kInterpreterAccumulatorRegister,
            true_target,
            distance,
        );
        BaselineAssembler::JumpIfNotSmi(
            &raw mut (*(*this).this_).basm_,
            kInterpreterAccumulatorRegister,
            (*this).slow,
            Label::kNear,
        );
    }
}

impl BaselineCompiler_TryEmitInlineSmiCompare_20_664_656_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, true_target: *mut Label, distance: Label_Distance) {
        BaselineAssembler::JumpIfTagged_Condition_Register_Register_Label_ptr_Distance(
            &raw mut (*(*this).this_).basm_,
            kLessThan,
            kInterpreterAccumulatorRegister,
            *(*this).lhs,
            true_target,
            distance,
        );
    }
}

impl BaselineCompiler {
    pub unsafe fn VisitTestEqual(this: *mut Self) {
        let feedback_index_offset =
            BytecodeArrayIterator::GetEmbeddedFeedbackOffset(Self::iterator(this), kEmbeddedFeedbackOperandIndex);
        let feedback_type =
            CompareOperationFeedback::DecodeTypeIndex(Self::EmbeddedFeedback(this, kEmbeddedFeedbackOperandIndex));
        if Self::TryEmitInlineSmiCompare_16_642_636(this, feedback_type, feedback_index_offset) {
            return;
        }
        if (*this).allow_sparkplug_plus_ {
            match feedback_type {
                CompareOperationFeedback::kNone => {
                    Self::CallBuiltin_643_Register_Register_i32(
                        this,
                        Self::RegisterOperand(this, 0),
                        kInterpreterAccumulatorRegister,
                        feedback_index_offset,
                    );
                }
                CompareOperationFeedback::kSignedSmall => {
                    Self::CallBuiltin_642_Register_Register_i32(
                        this,
                        Self::RegisterOperand(this, 0),
                        kInterpreterAccumulatorRegister,
                        feedback_index_offset,
                    );
                }
                CompareOperationFeedback::kNumber => {
                    Self::CallBuiltin_638_Register_Register_i32(
                        this,
                        Self::RegisterOperand(this, 0),
                        kInterpreterAccumulatorRegister,
                        feedback_index_offset,
                    );
                }
                CompareOperationFeedback::kInternalizedString => {
                    Self::CallBuiltin_640_Register_Register_i32(
                        this,
                        Self::RegisterOperand(this, 0),
                        kInterpreterAccumulatorRegister,
                        feedback_index_offset,
                    );
                }
                CompareOperationFeedback::kString => {
                    Self::CallBuiltin_639_Register_Register_i32(
                        this,
                        Self::RegisterOperand(this, 0),
                        kInterpreterAccumulatorRegister,
                        feedback_index_offset,
                    );
                }
                CompareOperationFeedback::kReceiver => {
                    Self::CallBuiltin_641_Register_Register_i32(
                        this,
                        Self::RegisterOperand(this, 0),
                        kInterpreterAccumulatorRegister,
                        feedback_index_offset,
                    );
                }
                CompareOperationFeedback::kAny => {
                    Self::CallBuiltin_637_Register_Register_i32(
                        this,
                        Self::RegisterOperand(this, 0),
                        kInterpreterAccumulatorRegister,
                        feedback_index_offset,
                    );
                }
                _ => {
                    Self::CallBuiltin_636_Register_Register_i32(
                        this,
                        Self::RegisterOperand(this, 0),
                        kInterpreterAccumulatorRegister,
                        feedback_index_offset,
                    );
                }
            }
        } else {
            Self::CallBuiltin_636_Register_Register_i32(
                this,
                Self::RegisterOperand(this, 0),
                kInterpreterAccumulatorRegister,
                feedback_index_offset,
            );
        }
    }

    pub unsafe fn VisitTestEqualStrict(this: *mut Self) {
        let feedback_index_offset =
            BytecodeArrayIterator::GetEmbeddedFeedbackOffset(Self::iterator(this), kEmbeddedFeedbackOperandIndex);
        let feedback_type =
            CompareOperationFeedback::DecodeTypeIndex(Self::EmbeddedFeedback(this, kEmbeddedFeedbackOperandIndex));
        if Self::TryEmitInlineSmiCompare_17_652_645(this, feedback_type, feedback_index_offset) {
            return;
        }
        if (*this).allow_sparkplug_plus_ {
            match feedback_type {
                CompareOperationFeedback::kNone => {
                    Self::CallBuiltin_653_Register_Register_i32(
                        this,
                        Self::RegisterOperand(this, 0),
                        kInterpreterAccumulatorRegister,
                        feedback_index_offset,
                    );
                }
                CompareOperationFeedback::kSignedSmall => {
                    Self::CallBuiltin_652_Register_Register_i32(
                        this,
                        Self::RegisterOperand(this, 0),
                        kInterpreterAccumulatorRegister,
                        feedback_index_offset,
                    );
                }
                CompareOperationFeedback::kNumber => {
                    Self::CallBuiltin_648_Register_Register_i32(
                        this,
                        Self::RegisterOperand(this, 0),
                        kInterpreterAccumulatorRegister,
                        feedback_index_offset,
                    );
                }
                CompareOperationFeedback::kInternalizedString => {
                    Self::CallBuiltin_651_Register_Register_i32(
                        this,
                        Self::RegisterOperand(this, 0),
                        kInterpreterAccumulatorRegister,
                        feedback_index_offset,
                    );
                }
                CompareOperationFeedback::kString => {
                    Self::CallBuiltin_650_Register_Register_i32(
                        this,
                        Self::RegisterOperand(this, 0),
                        kInterpreterAccumulatorRegister,
                        feedback_index_offset,
                    );
                }
                CompareOperationFeedback::kReceiver => {
                    Self::CallBuiltin_649_Register_Register_i32(
                        this,
                        Self::RegisterOperand(this, 0),
                        kInterpreterAccumulatorRegister,
                        feedback_index_offset,
                    );
                }
                CompareOperationFeedback::kAny => {
                    Self::CallBuiltin_646_Register_Register_i32(
                        this,
                        Self::RegisterOperand(this, 0),
                        kInterpreterAccumulatorRegister,
                        feedback_index_offset,
                    );
                }
                CompareOperationFeedback::kSymbol => {
                    Self::CallBuiltin_647_Register_Register_i32(
                        this,
                        Self::RegisterOperand(this, 0),
                        kInterpreterAccumulatorRegister,
                        feedback_index_offset,
                    );
                }
                _ => {
                    Self::CallBuiltin_645_Register_Register_i32(
                        this,
                        Self::RegisterOperand(this, 0),
                        kInterpreterAccumulatorRegister,
                        feedback_index_offset,
                    );
                }
            }
        } else {
            Self::CallBuiltin_645_Register_Register_i32(
                this,
                Self::RegisterOperand(this, 0),
                kInterpreterAccumulatorRegister,
                feedback_index_offset,
            );
        }
    }

    pub unsafe fn VisitTestLessThan(this: *mut Self) {
        let feedback_index_offset =
            BytecodeArrayIterator::GetEmbeddedFeedbackOffset(Self::iterator(this), kEmbeddedFeedbackOperandIndex);
        let feedback_type =
            CompareOperationFeedback::DecodeTypeIndex(Self::EmbeddedFeedback(this, kEmbeddedFeedbackOperandIndex));
        if Self::TryEmitInlineSmiCompare_18_660_655(this, feedback_type, feedback_index_offset) {
            return;
        }
        if (*this).allow_sparkplug_plus_ {
            match feedback_type {
                CompareOperationFeedback::kNone => {
                    Self::CallBuiltin_661_Register_Register_i32(
                        this,
                        Self::RegisterOperand(this, 0),
                        kInterpreterAccumulatorRegister,
                        feedback_index_offset,
                    );
                }
                CompareOperationFeedback::kSignedSmall => {
                    Self::CallBuiltin_660_Register_Register_i32(
                        this,
                        Self::RegisterOperand(this, 0),
                        kInterpreterAccumulatorRegister,
                        feedback_index_offset,
                    );
                }
                CompareOperationFeedback::kNumber => {
                    Self::CallBuiltin_659_Register_Register_i32(
                        this,
                        Self::RegisterOperand(this, 0),
                        kInterpreterAccumulatorRegister,
                        feedback_index_offset,
                    );
                }
                _ => {
                    Self::CallBuiltin_655_Register_Register_i32(
                        this,
                        Self::RegisterOperand(this, 0),
                        kInterpreterAccumulatorRegister,
                        feedback_index_offset,
                    );
                }
            }
        } else {
            Self::CallBuiltin_655_Register_Register_i32(
                this,
                Self::RegisterOperand(this, 0),
                kInterpreterAccumulatorRegister,
                feedback_index_offset,
            );
        }
    }

    pub unsafe fn VisitTestGreaterThan(this: *mut Self) {
        let feedback_index_offset =
            BytecodeArrayIterator::GetEmbeddedFeedbackOffset(Self::iterator(this), kEmbeddedFeedbackOperandIndex);
        let feedback_type =
            CompareOperationFeedback::DecodeTypeIndex(Self::EmbeddedFeedback(this, kEmbeddedFeedbackOperandIndex));
        if Self::TryEmitInlineSmiCompare_20_664_656(this, feedback_type, feedback_index_offset) {
            return;
        }
        if (*this).allow_sparkplug_plus_ {
            match feedback_type {
                CompareOperationFeedback::kNone => {
                    Self::CallBuiltin_665_Register_Register_i32(
                        this,
                        Self::RegisterOperand(this, 0),
                        kInterpreterAccumulatorRegister,
                        feedback_index_offset,
                    );
                }
                CompareOperationFeedback::kSignedSmall => {
                    Self::CallBuiltin_664_Register_Register_i32(
                        this,
                        Self::RegisterOperand(this, 0),
                        kInterpreterAccumulatorRegister,
                        feedback_index_offset,
                    );
                }
                CompareOperationFeedback::kNumber => {
                    Self::CallBuiltin_663_Register_Register_i32(
                        this,
                        Self::RegisterOperand(this, 0),
                        kInterpreterAccumulatorRegister,
                        feedback_index_offset,
                    );
                }
                _ => {
                    Self::CallBuiltin_656_Register_Register_i32(
                        this,
                        Self::RegisterOperand(this, 0),
                        kInterpreterAccumulatorRegister,
                        feedback_index_offset,
                    );
                }
            }
        } else {
            Self::CallBuiltin_656_Register_Register_i32(
                this,
                Self::RegisterOperand(this, 0),
                kInterpreterAccumulatorRegister,
                feedback_index_offset,
            );
        }
    }

    pub unsafe fn VisitTestLessThanOrEqual(this: *mut Self) {
        let feedback_index_offset =
            BytecodeArrayIterator::GetEmbeddedFeedbackOffset(Self::iterator(this), kEmbeddedFeedbackOperandIndex);
        let feedback_type =
            CompareOperationFeedback::DecodeTypeIndex(Self::EmbeddedFeedback(this, kEmbeddedFeedbackOperandIndex));
        if Self::TryEmitInlineSmiCompare_19_668_657(this, feedback_type, feedback_index_offset) {
            return;
        }
        if (*this).allow_sparkplug_plus_ {
            match feedback_type {
                CompareOperationFeedback::kNone => {
                    Self::CallBuiltin_669_Register_Register_i32(
                        this,
                        Self::RegisterOperand(this, 0),
                        kInterpreterAccumulatorRegister,
                        feedback_index_offset,
                    );
                }
                CompareOperationFeedback::kSignedSmall => {
                    Self::CallBuiltin_668_Register_Register_i32(
                        this,
                        Self::RegisterOperand(this, 0),
                        kInterpreterAccumulatorRegister,
                        feedback_index_offset,
                    );
                }
                CompareOperationFeedback::kNumber => {
                    Self::CallBuiltin_667_Register_Register_i32(
                        this,
                        Self::RegisterOperand(this, 0),
                        kInterpreterAccumulatorRegister,
                        feedback_index_offset,
                    );
                }
                _ => {
                    Self::CallBuiltin_657_Register_Register_i32(
                        this,
                        Self::RegisterOperand(this, 0),
                        kInterpreterAccumulatorRegister,
                        feedback_index_offset,
                    );
                }
            }
        } else {
            Self::CallBuiltin_657_Register_Register_i32(
                this,
                Self::RegisterOperand(this, 0),
                kInterpreterAccumulatorRegister,
                feedback_index_offset,
            );
        }
    }

    pub unsafe fn VisitTestGreaterThanOrEqual(this: *mut Self) {
        let feedback_index_offset =
            BytecodeArrayIterator::GetEmbeddedFeedbackOffset(Self::iterator(this), kEmbeddedFeedbackOperandIndex);
        let feedback_type =
            CompareOperationFeedback::DecodeTypeIndex(Self::EmbeddedFeedback(this, kEmbeddedFeedbackOperandIndex));
        if Self::TryEmitInlineSmiCompare_21_672_658(this, feedback_type, feedback_index_offset) {
            return;
        }
        if (*this).allow_sparkplug_plus_ {
            match feedback_type {
                CompareOperationFeedback::kNone => {
                    Self::CallBuiltin_673_Register_Register_i32(
                        this,
                        Self::RegisterOperand(this, 0),
                        kInterpreterAccumulatorRegister,
                        feedback_index_offset,
                    );
                }
                CompareOperationFeedback::kSignedSmall => {
                    Self::CallBuiltin_672_Register_Register_i32(
                        this,
                        Self::RegisterOperand(this, 0),
                        kInterpreterAccumulatorRegister,
                        feedback_index_offset,
                    );
                }
                CompareOperationFeedback::kNumber => {
                    Self::CallBuiltin_671_Register_Register_i32(
                        this,
                        Self::RegisterOperand(this, 0),
                        kInterpreterAccumulatorRegister,
                        feedback_index_offset,
                    );
                }
                _ => {
                    Self::CallBuiltin_658_Register_Register_i32(
                        this,
                        Self::RegisterOperand(this, 0),
                        kInterpreterAccumulatorRegister,
                        feedback_index_offset,
                    );
                }
            }
        } else {
            Self::CallBuiltin_658_Register_Register_i32(
                this,
                Self::RegisterOperand(this, 0),
                kInterpreterAccumulatorRegister,
                feedback_index_offset,
            );
        }
    }

    pub unsafe fn VisitTestReferenceEqual(this: *mut Self) {
        {
            rt::large_temp!(t_1, __Cr_function_fn_be4d5);
            __Cr_function_fn_be4d5::__Cr_ctor_Lambda_void_Lambda_647_ed906(
                t_1.p(),
                BaselineCompiler_VisitTestReferenceEqual_Lambda { this_: this },
            );
            Self::SelectBooleanConstant(this, kInterpreterAccumulatorRegister, t_1.live());
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BaselineCompiler_VisitTestReferenceEqual_Lambda {
    pub this_: *mut BaselineCompiler,
}

impl BaselineCompiler_VisitTestReferenceEqual_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, is_true: *mut Label, distance: Label_Distance) {
        BaselineAssembler::JumpIfTagged(
            &raw mut (*(*this).this_).basm_,
            kEqual,
            BaselineAssembler::RegisterFrameOperand(BaselineCompiler::RegisterOperand((*this).this_, 0)),
            kInterpreterAccumulatorRegister,
            is_true,
            distance,
        );
    }
}

impl BaselineCompiler {
    pub unsafe fn VisitTestInstanceOf(this: *mut Self) {
        let callable = StaticCallInterfaceDescriptor_Compare_BaselineDescriptor::GetRegisterParameter(
            Compare_BaselineDescriptor::kRight,
        );
        BaselineAssembler::baseline_Move_Register_Register_d40a7(
            &raw mut (*this).basm_,
            callable,
            kInterpreterAccumulatorRegister,
        );
        Self::CallBuiltin_732_Register_Register_u32(
            this,
            Self::RegisterOperand(this, 0),
            callable,
            Self::FeedbackSlot(this, 1),
        );
    }

    pub unsafe fn VisitTestIn(this: *mut Self) {
        Self::CallBuiltin_517_Register_4219(
            this,
            kInterpreterAccumulatorRegister,
            Self::RegisterOperand(this, 0),
            Self::FeedbackSlotAsTagged(this, 1),
        );
    }

    pub unsafe fn VisitTestUndetectable(this: *mut Self) {
        let mut done = Label::new();
        let mut is_smi = Label::new();
        let mut not_undetectable = Label::new();
        BaselineAssembler::JumpIfSmi(
            &raw mut (*this).basm_,
            kInterpreterAccumulatorRegister,
            &raw mut is_smi,
            Label::kNear,
        );
        let map_bit_field: Register = kInterpreterAccumulatorRegister;
        BaselineAssembler::LoadMap(&raw mut (*this).basm_, map_bit_field, kInterpreterAccumulatorRegister);
        BaselineAssembler::LoadWord8Field(
            &raw mut (*this).basm_,
            map_bit_field,
            map_bit_field,
            offset_of!(Map, bit_field_) as i32,
        );
        BaselineAssembler::TestAndBranch(
            &raw mut (*this).basm_,
            map_bit_field,
            BitField_bool_1_1_u8::kMask as i32,
            kZero,
            &raw mut not_undetectable,
            Label::kNear,
        );
        BaselineAssembler::LoadRoot(&raw mut (*this).basm_, kInterpreterAccumulatorRegister, root_index::kTrueValue);
        BaselineAssembler::Jump(&raw mut (*this).basm_, &raw mut done, Label::kNear);
        BaselineAssembler::Bind(&raw mut (*this).basm_, &raw mut is_smi);
        BaselineAssembler::Bind(&raw mut (*this).basm_, &raw mut not_undetectable);
        BaselineAssembler::LoadRoot(&raw mut (*this).basm_, kInterpreterAccumulatorRegister, root_index::kFalseValue);
        BaselineAssembler::Bind(&raw mut (*this).basm_, &raw mut done);
    }

    pub unsafe fn VisitTestNull(this: *mut Self) {
        {
            rt::large_temp!(t_1, __Cr_function_fn_be4d5);
            __Cr_function_fn_be4d5::__Cr_ctor_Lambda_void_Lambda_647_50275(
                t_1.p(),
                BaselineCompiler_VisitTestNull_Lambda { this_: this },
            );
            Self::SelectBooleanConstant(this, kInterpreterAccumulatorRegister, t_1.live());
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BaselineCompiler_VisitTestNull_Lambda {
    pub this_: *mut BaselineCompiler,
}

impl BaselineCompiler_VisitTestNull_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, is_true: *mut Label, distance: Label_Distance) {
        BaselineAssembler::JumpIfRoot(
            &raw mut (*(*this).this_).basm_,
            kInterpreterAccumulatorRegister,
            root_index::kNullValue,
            is_true,
            distance,
        );
    }
}

impl BaselineCompiler {
    pub unsafe fn VisitTestUndefined(this: *mut Self) {
        {
            rt::large_temp!(t_1, __Cr_function_fn_be4d5);
            __Cr_function_fn_be4d5::__Cr_ctor_Lambda_void_Lambda_647_45cef(
                t_1.p(),
                BaselineCompiler_VisitTestUndefined_Lambda { this_: this },
            );
            Self::SelectBooleanConstant(this, kInterpreterAccumulatorRegister, t_1.live());
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BaselineCompiler_VisitTestUndefined_Lambda {
    pub this_: *mut BaselineCompiler,
}

impl BaselineCompiler_VisitTestUndefined_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, is_true: *mut Label, distance: Label_Distance) {
        BaselineAssembler::JumpIfRoot(
            &raw mut (*(*this).this_).basm_,
            kInterpreterAccumulatorRegister,
            root_index::kUndefinedValue,
            is_true,
            distance,
        );
    }
}

impl BaselineCompiler {
    pub unsafe fn VisitTestTypeOf(this: *mut Self) {
        let mut scratch_scope = rt::room!(BaselineAssembler_ScratchRegisterScope);
        BaselineAssembler_ScratchRegisterScope::ctor(&raw mut scratch_scope, &raw mut (*this).basm_);
        let _scratch_scope = rt::guard(&raw mut scratch_scope);
        let literal_flag = Self::Flag8(this, 0) as TestTypeOfFlags_LiteralFlag;
        let mut done = Label::new();
        match literal_flag {
            test_type_of_flags_literal_flag::kNumber => {
                let mut is_smi = Label::new();
                let mut is_heap_number = Label::new();
                BaselineAssembler::JumpIfSmi(
                    &raw mut (*this).basm_,
                    kInterpreterAccumulatorRegister,
                    &raw mut is_smi,
                    Label::kNear,
                );
                BaselineAssembler::JumpIfObjectTypeFast(
                    &raw mut (*this).basm_,
                    kEqual,
                    kInterpreterAccumulatorRegister,
                    HEAP_NUMBER_TYPE,
                    &raw mut is_heap_number,
                    Label::kNear,
                );
                BaselineAssembler::LoadRoot(
                    &raw mut (*this).basm_,
                    kInterpreterAccumulatorRegister,
                    root_index::kFalseValue,
                );
                BaselineAssembler::Jump(&raw mut (*this).basm_, &raw mut done, Label::kNear);
                BaselineAssembler::Bind(&raw mut (*this).basm_, &raw mut is_smi);
                BaselineAssembler::Bind(&raw mut (*this).basm_, &raw mut is_heap_number);
                BaselineAssembler::LoadRoot(
                    &raw mut (*this).basm_,
                    kInterpreterAccumulatorRegister,
                    root_index::kTrueValue,
                );
            }
            test_type_of_flags_literal_flag::kString => {
                let mut is_smi = Label::new();
                let mut bad_instance_type = Label::new();
                BaselineAssembler::JumpIfSmi(
                    &raw mut (*this).basm_,
                    kInterpreterAccumulatorRegister,
                    &raw mut is_smi,
                    Label::kNear,
                );
                BaselineAssembler::JumpIfObjectType(
                    &raw mut (*this).basm_,
                    kGreaterThanEqual,
                    kInterpreterAccumulatorRegister,
                    FIRST_NONSTRING_TYPE,
                    BaselineAssembler_ScratchRegisterScope::AcquireScratch(&raw mut scratch_scope),
                    &raw mut bad_instance_type,
                    Label::kNear,
                );
                BaselineAssembler::LoadRoot(
                    &raw mut (*this).basm_,
                    kInterpreterAccumulatorRegister,
                    root_index::kTrueValue,
                );
                BaselineAssembler::Jump(&raw mut (*this).basm_, &raw mut done, Label::kNear);
                BaselineAssembler::Bind(&raw mut (*this).basm_, &raw mut is_smi);
                BaselineAssembler::Bind(&raw mut (*this).basm_, &raw mut bad_instance_type);
                BaselineAssembler::LoadRoot(
                    &raw mut (*this).basm_,
                    kInterpreterAccumulatorRegister,
                    root_index::kFalseValue,
                );
            }
            test_type_of_flags_literal_flag::kSymbol => {
                let mut is_smi = Label::new();
                let mut bad_instance_type = Label::new();
                BaselineAssembler::JumpIfSmi(
                    &raw mut (*this).basm_,
                    kInterpreterAccumulatorRegister,
                    &raw mut is_smi,
                    Label::kNear,
                );
                BaselineAssembler::JumpIfObjectTypeFast(
                    &raw mut (*this).basm_,
                    kNotEqual,
                    kInterpreterAccumulatorRegister,
                    SYMBOL_TYPE,
                    &raw mut bad_instance_type,
                    Label::kNear,
                );
                BaselineAssembler::LoadRoot(
                    &raw mut (*this).basm_,
                    kInterpreterAccumulatorRegister,
                    root_index::kTrueValue,
                );
                BaselineAssembler::Jump(&raw mut (*this).basm_, &raw mut done, Label::kNear);
                BaselineAssembler::Bind(&raw mut (*this).basm_, &raw mut is_smi);
                BaselineAssembler::Bind(&raw mut (*this).basm_, &raw mut bad_instance_type);
                BaselineAssembler::LoadRoot(
                    &raw mut (*this).basm_,
                    kInterpreterAccumulatorRegister,
                    root_index::kFalseValue,
                );
            }
            test_type_of_flags_literal_flag::kBoolean => {
                let mut is_true = Label::new();
                let mut is_false = Label::new();
                BaselineAssembler::JumpIfRoot(
                    &raw mut (*this).basm_,
                    kInterpreterAccumulatorRegister,
                    root_index::kTrueValue,
                    &raw mut is_true,
                    Label::kNear,
                );
                BaselineAssembler::JumpIfRoot(
                    &raw mut (*this).basm_,
                    kInterpreterAccumulatorRegister,
                    root_index::kFalseValue,
                    &raw mut is_false,
                    Label::kNear,
                );
                BaselineAssembler::LoadRoot(
                    &raw mut (*this).basm_,
                    kInterpreterAccumulatorRegister,
                    root_index::kFalseValue,
                );
                BaselineAssembler::Jump(&raw mut (*this).basm_, &raw mut done, Label::kNear);
                BaselineAssembler::Bind(&raw mut (*this).basm_, &raw mut is_true);
                BaselineAssembler::Bind(&raw mut (*this).basm_, &raw mut is_false);
                BaselineAssembler::LoadRoot(
                    &raw mut (*this).basm_,
                    kInterpreterAccumulatorRegister,
                    root_index::kTrueValue,
                );
            }
            test_type_of_flags_literal_flag::kBigInt => {
                let mut is_smi = Label::new();
                let mut bad_instance_type = Label::new();
                BaselineAssembler::JumpIfSmi(
                    &raw mut (*this).basm_,
                    kInterpreterAccumulatorRegister,
                    &raw mut is_smi,
                    Label::kNear,
                );
                BaselineAssembler::JumpIfObjectTypeFast(
                    &raw mut (*this).basm_,
                    kNotEqual,
                    kInterpreterAccumulatorRegister,
                    BIGINT_TYPE,
                    &raw mut bad_instance_type,
                    Label::kNear,
                );
                BaselineAssembler::LoadRoot(
                    &raw mut (*this).basm_,
                    kInterpreterAccumulatorRegister,
                    root_index::kTrueValue,
                );
                BaselineAssembler::Jump(&raw mut (*this).basm_, &raw mut done, Label::kNear);
                BaselineAssembler::Bind(&raw mut (*this).basm_, &raw mut is_smi);
                BaselineAssembler::Bind(&raw mut (*this).basm_, &raw mut bad_instance_type);
                BaselineAssembler::LoadRoot(
                    &raw mut (*this).basm_,
                    kInterpreterAccumulatorRegister,
                    root_index::kFalseValue,
                );
            }
            test_type_of_flags_literal_flag::kUndefined => {
                let mut is_smi = Label::new();
                let mut is_null = Label::new();
                let mut not_undetectable = Label::new();
                BaselineAssembler::JumpIfSmi(
                    &raw mut (*this).basm_,
                    kInterpreterAccumulatorRegister,
                    &raw mut is_smi,
                    Label::kNear,
                );
                BaselineAssembler::JumpIfRoot(
                    &raw mut (*this).basm_,
                    kInterpreterAccumulatorRegister,
                    root_index::kNullValue,
                    &raw mut is_null,
                    Label::kNear,
                );
                // All other undetectable maps are typeof undefined.
                let map_bit_field: Register = kInterpreterAccumulatorRegister;
                BaselineAssembler::LoadMap(&raw mut (*this).basm_, map_bit_field, kInterpreterAccumulatorRegister);
                BaselineAssembler::LoadWord8Field(
                    &raw mut (*this).basm_,
                    map_bit_field,
                    map_bit_field,
                    offset_of!(Map, bit_field_) as i32,
                );
                BaselineAssembler::TestAndBranch(
                    &raw mut (*this).basm_,
                    map_bit_field,
                    BitField_bool_1_1_u8::kMask as i32,
                    kZero,
                    &raw mut not_undetectable,
                    Label::kNear,
                );
                BaselineAssembler::LoadRoot(
                    &raw mut (*this).basm_,
                    kInterpreterAccumulatorRegister,
                    root_index::kTrueValue,
                );
                BaselineAssembler::Jump(&raw mut (*this).basm_, &raw mut done, Label::kNear);
                BaselineAssembler::Bind(&raw mut (*this).basm_, &raw mut is_smi);
                BaselineAssembler::Bind(&raw mut (*this).basm_, &raw mut is_null);
                BaselineAssembler::Bind(&raw mut (*this).basm_, &raw mut not_undetectable);
                BaselineAssembler::LoadRoot(
                    &raw mut (*this).basm_,
                    kInterpreterAccumulatorRegister,
                    root_index::kFalseValue,
                );
            }
            test_type_of_flags_literal_flag::kFunction => {
                let mut is_smi = Label::new();
                let mut not_callable = Label::new();
                let mut undetectable = Label::new();
                BaselineAssembler::JumpIfSmi(
                    &raw mut (*this).basm_,
                    kInterpreterAccumulatorRegister,
                    &raw mut is_smi,
                    Label::kNear,
                );
                // Check if the map is callable but not undetectable.
                let map_bit_field: Register = kInterpreterAccumulatorRegister;
                BaselineAssembler::LoadMap(&raw mut (*this).basm_, map_bit_field, kInterpreterAccumulatorRegister);
                BaselineAssembler::LoadWord8Field(
                    &raw mut (*this).basm_,
                    map_bit_field,
                    map_bit_field,
                    offset_of!(Map, bit_field_) as i32,
                );
                BaselineAssembler::TestAndBranch(
                    &raw mut (*this).basm_,
                    map_bit_field,
                    BitField_bool_0_1_u8::kMask as i32,
                    kZero,
                    &raw mut not_callable,
                    Label::kNear,
                );
                BaselineAssembler::TestAndBranch(
                    &raw mut (*this).basm_,
                    map_bit_field,
                    BitField_bool_1_1_u8::kMask as i32,
                    kNotZero,
                    &raw mut undetectable,
                    Label::kNear,
                );
                BaselineAssembler::LoadRoot(
                    &raw mut (*this).basm_,
                    kInterpreterAccumulatorRegister,
                    root_index::kTrueValue,
                );
                BaselineAssembler::Jump(&raw mut (*this).basm_, &raw mut done, Label::kNear);
                BaselineAssembler::Bind(&raw mut (*this).basm_, &raw mut is_smi);
                BaselineAssembler::Bind(&raw mut (*this).basm_, &raw mut not_callable);
                BaselineAssembler::Bind(&raw mut (*this).basm_, &raw mut undetectable);
                BaselineAssembler::LoadRoot(
                    &raw mut (*this).basm_,
                    kInterpreterAccumulatorRegister,
                    root_index::kFalseValue,
                );
            }
            test_type_of_flags_literal_flag::kObject => {
                let mut is_smi = Label::new();
                let mut is_null = Label::new();
                let mut bad_instance_type = Label::new();
                let mut undetectable_or_callable = Label::new();
                BaselineAssembler::JumpIfSmi(
                    &raw mut (*this).basm_,
                    kInterpreterAccumulatorRegister,
                    &raw mut is_smi,
                    Label::kNear,
                );
                BaselineAssembler::JumpIfRoot(
                    &raw mut (*this).basm_,
                    kInterpreterAccumulatorRegister,
                    root_index::kNullValue,
                    &raw mut is_null,
                    Label::kNear,
                );
                // If the object's instance type isn't within the range, return false.
                let map = BaselineAssembler_ScratchRegisterScope::AcquireScratch(&raw mut scratch_scope);
                BaselineAssembler::JumpIfObjectType(
                    &raw mut (*this).basm_,
                    kLessThan,
                    kInterpreterAccumulatorRegister,
                    FIRST_JS_RECEIVER_TYPE,
                    map,
                    &raw mut bad_instance_type,
                    Label::kNear,
                );
                // If the map is undetectable or callable, return false.
                let map_bit_field: Register = kInterpreterAccumulatorRegister;
                BaselineAssembler::LoadWord8Field(
                    &raw mut (*this).basm_,
                    map_bit_field,
                    map,
                    offset_of!(Map, bit_field_) as i32,
                );
                BaselineAssembler::TestAndBranch(
                    &raw mut (*this).basm_,
                    map_bit_field,
                    BitField_bool_1_1_u8::kMask as i32 | BitField_bool_0_1_u8::kMask as i32,
                    kNotZero,
                    &raw mut undetectable_or_callable,
                    Label::kNear,
                );
                BaselineAssembler::Bind(&raw mut (*this).basm_, &raw mut is_null);
                BaselineAssembler::LoadRoot(
                    &raw mut (*this).basm_,
                    kInterpreterAccumulatorRegister,
                    root_index::kTrueValue,
                );
                BaselineAssembler::Jump(&raw mut (*this).basm_, &raw mut done, Label::kNear);
                BaselineAssembler::Bind(&raw mut (*this).basm_, &raw mut is_smi);
                BaselineAssembler::Bind(&raw mut (*this).basm_, &raw mut bad_instance_type);
                BaselineAssembler::Bind(&raw mut (*this).basm_, &raw mut undetectable_or_callable);
                BaselineAssembler::LoadRoot(
                    &raw mut (*this).basm_,
                    kInterpreterAccumulatorRegister,
                    root_index::kFalseValue,
                );
            }
            _ => {
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
        }
        BaselineAssembler::Bind(&raw mut (*this).basm_, &raw mut done);
    }

    pub unsafe fn VisitToName(this: *mut Self) {
        Self::CallBuiltin_1088_Register(this, kInterpreterAccumulatorRegister);
    }

    pub unsafe fn VisitToNumber(this: *mut Self) {
        Self::CallBuiltin_142_Register_u32(this, kInterpreterAccumulatorRegister, Self::FeedbackSlot(this, 0));
    }

    pub unsafe fn VisitToNumeric(this: *mut Self) {
        Self::CallBuiltin_143_Register_u32(this, kInterpreterAccumulatorRegister, Self::FeedbackSlot(this, 0));
    }

    pub unsafe fn VisitToObject(this: *mut Self) {
        let mut save_accumulator = rt::room!(SaveAccumulatorScope);
        SaveAccumulatorScope::ctor(&raw mut save_accumulator, this, &raw mut (*this).basm_);
        let _save_accumulator = rt::guard(&raw mut save_accumulator);
        Self::CallBuiltin_1089_Register(this, kInterpreterAccumulatorRegister);
        Self::StoreRegister(this, 0, kInterpreterAccumulatorRegister);
    }

    pub unsafe fn VisitToString(this: *mut Self) {
        Self::CallBuiltin_1051_Register(this, kInterpreterAccumulatorRegister);
    }

    pub unsafe fn VisitToBoolean(this: *mut Self) {
        Self::CallBuiltin_1085_Register(this, kInterpreterAccumulatorRegister);
    }

    pub unsafe fn VisitCreateRegExpLiteral(this: *mut Self) {
        Self::CallBuiltin_1069_Operand_540f(
            this,
            Self::FeedbackVector(this),
            Self::FeedbackSlotAsTagged(this, 1),
            Self::Constant_HeapObject(this, 0),
            Self::Flag16AsSmi(this, 2),
        );
    }

    pub unsafe fn VisitCreateArrayLiteral(this: *mut Self) {
        let flags = Self::Flag8(this, 2);
        let flags_raw = BitField_i32_0_5_u8::decode(flags as u8);
        if (flags & BitField_bool_5_1_u8::kMask as u32) != 0 {
            Self::CallBuiltin_1070_Operand_7556(
                this,
                Self::FeedbackVector(this),
                Self::FeedbackSlotAsTagged(this, 1),
                Self::Constant_HeapObject(this, 0),
                Smi::FromInt(flags_raw),
            );
        } else {
            Self::CallBuiltin_255_Operand_2cc6(
                this,
                Self::FeedbackVector(this),
                Self::FeedbackSlotAsTagged(this, 1),
                Self::Constant_HeapObject(this, 0),
                Smi::FromInt(flags_raw),
            );
        }
    }

    pub unsafe fn VisitCreateArrayFromIterable(this: *mut Self) {
        Self::CallBuiltin_525_Register(this, kInterpreterAccumulatorRegister);
    }

    pub unsafe fn VisitCreateEmptyArrayLiteral(this: *mut Self) {
        Self::CallBuiltin_1071_Operand_Tagged_TaggedIndex(
            this,
            Self::FeedbackVector(this),
            Self::FeedbackSlotAsTagged(this, 0),
        );
    }

    pub unsafe fn VisitCreateObjectLiteral(this: *mut Self) {
        let flags = Self::Flag8(this, 2);
        let flags_raw = BitField_i32_0_5_u8::decode(flags as u8);
        if (flags & BitField_bool_5_1_u8::kMask as u32) != 0 {
            Self::CallBuiltin_1072_Operand_734d(
                this,
                Self::FeedbackVector(this),
                Self::FeedbackSlotAsTagged(this, 1),
                Self::Constant_ObjectBoilerplateDescription(this, 0),
                Smi::FromInt(flags_raw),
            );
        } else {
            Self::CallBuiltin_256_Operand_8fe9(
                this,
                Self::FeedbackVector(this),
                Self::FeedbackSlotAsTagged(this, 1),
                Self::Constant_ObjectBoilerplateDescription(this, 0),
                Smi::FromInt(flags_raw),
            );
        }
    }

    pub unsafe fn VisitCreateEmptyObjectLiteral(this: *mut Self) { Self::CallBuiltin_1074(this); }

    pub unsafe fn VisitCloneObject(this: *mut Self) {
        let flags = Self::Flag8(this, 1);
        let raw_flags = BitField_i32_0_5_u8::decode(flags as u8);
        Self::CallBuiltin_514_Register_5a06(
            this,
            Self::RegisterOperand(this, 0),
            Smi::FromInt(raw_flags),
            Self::FeedbackSlotAsTagged(this, 2),
        );
    }

    pub unsafe fn VisitGetTemplateObject(this: *mut Self) {
        let mut scratch_scope = rt::room!(BaselineAssembler_ScratchRegisterScope);
        BaselineAssembler_ScratchRegisterScope::ctor(&raw mut scratch_scope, &raw mut (*this).basm_);
        let _scratch_scope = rt::guard(&raw mut scratch_scope);
        Self::CallBuiltin_1128_87a7(
            this,
            (*this).shared_function_info_,
            Self::Constant_HeapObject(this, 0),
            Self::FeedbackSlot(this, 1),
            Self::FeedbackVector(this),
        );
    }

    pub unsafe fn VisitCreateClosure(this: *mut Self) {
        let feedback_cell = StaticCallInterfaceDescriptor_FastNewClosureBaselineDescriptor::GetRegisterParameter(
            FastNewClosureBaselineDescriptor::kFeedbackCell,
        );
        Self::LoadClosureFeedbackArray(this, feedback_cell);
        BaselineAssembler::LoadFixedArrayElement(
            &raw mut (*this).basm_,
            feedback_cell,
            feedback_cell,
            Self::FeedbackSlot(this, 1) as i32,
        );
        let flags = Self::Flag8(this, 2);
        if BitField_bool_0_1_u8::decode(flags as u8) {
            Self::CallBuiltin_1065_3605(this, Self::Constant_SharedFunctionInfo(this, 0), feedback_cell);
        } else {
            Self::CallRuntime_bde0(
                this,
                Runtime::kNewClosure,
                Self::Constant_SharedFunctionInfo(this, 0),
                feedback_cell,
            );
        }
    }

    pub unsafe fn VisitCreateBlockContext(this: *mut Self) {
        Self::CallRuntime_Handle_ScopeInfo(this, Runtime::kPushBlockContext, Self::Constant_ScopeInfo(this, 0));
    }

    pub unsafe fn VisitCreateCatchContext(this: *mut Self) {
        Self::CallRuntime_Register_Handle_ScopeInfo(
            this,
            Runtime::kPushCatchContext,
            Self::RegisterOperand(this, 0),
            Self::Constant_ScopeInfo(this, 1),
        );
    }

    pub unsafe fn VisitCreateFunctionContext(this: *mut Self) {
        let info = Self::Constant_ScopeInfo(this, 0);
        let slot_count = Self::Uint(this, 1);
        Self::CallBuiltin_1067_Handle_ScopeInfo_u32(this, info, slot_count);
    }

    pub unsafe fn VisitCreateFunctionContextWithCells(this: *mut Self) {
        let info = Self::Constant_ScopeInfo(this, 0);
        let slot_count = Self::Uint(this, 1);
        Self::CallBuiltin_1068_Handle_ScopeInfo_u32(this, info, slot_count);
    }

    pub unsafe fn VisitCreateEvalContext(this: *mut Self) {
        let info = Self::Constant_ScopeInfo(this, 0);
        let slot_count = Self::Uint(this, 1);
        if slot_count < ConstructorBuiltins::MaximumFunctionContextSlots() as u32 {
            Self::CallBuiltin_1066_Handle_ScopeInfo_u32(this, info, slot_count);
        } else {
            Self::CallRuntime_Handle_ScopeInfo(this, Runtime::kNewFunctionContext, Self::Constant_ScopeInfo(this, 0));
        }
    }

    pub unsafe fn VisitCreateWithContext(this: *mut Self) {
        Self::CallRuntime_Register_Handle_ScopeInfo(
            this,
            Runtime::kPushWithContext,
            Self::RegisterOperand(this, 0),
            Self::Constant_ScopeInfo(this, 1),
        );
    }

    pub unsafe fn VisitCreateMappedArguments(this: *mut Self) {
        if SharedFunctionInfo::has_duplicate_parameters((*this).shared_function_info_.op_arrow().op_arrow()) {
            Self::CallRuntime_Operand(
                this,
                Runtime::kNewSloppyArguments,
                BaselineAssembler::FunctionOperand(&raw mut (*this).basm_),
            );
        } else {
            Self::CallBuiltin_1415_Operand(this, BaselineAssembler::FunctionOperand(&raw mut (*this).basm_));
        }
    }

    pub unsafe fn VisitCreateUnmappedArguments(this: *mut Self) {
        Self::CallBuiltin_1416_Operand(this, BaselineAssembler::FunctionOperand(&raw mut (*this).basm_));
    }

    pub unsafe fn VisitCreateRestParameter(this: *mut Self) {
        Self::CallBuiltin_1417_Operand(this, BaselineAssembler::FunctionOperand(&raw mut (*this).basm_));
    }

    pub unsafe fn VisitJumpLoop(this: *mut Self) {
        let mut osr_armed = Label::new();
        let mut osr_not_armed = Label::new();
        let mut feedback_vector = RegisterBase_Register_16::no_reg();
        let mut osr_state = RegisterBase_Register_16::no_reg();
        let loop_depth = BytecodeArrayIterator::GetImmediateOperand(Self::iterator(this), 1);
        {
            let mut temps = rt::room!(BaselineAssembler_ScratchRegisterScope);
            BaselineAssembler_ScratchRegisterScope::ctor(&raw mut temps, &raw mut (*this).basm_);
            let _temps = rt::guard(&raw mut temps);
            feedback_vector = BaselineAssembler_ScratchRegisterScope::AcquireScratch(&raw mut temps);
            osr_state = BaselineAssembler_ScratchRegisterScope::AcquireScratch(&raw mut temps);
            Self::LoadFeedbackVector(this, feedback_vector);
            BaselineAssembler::LoadWord8Field(
                &raw mut (*this).basm_,
                osr_state,
                feedback_vector,
                offset_of!(FeedbackVector, osr_state_) as i32,
            );
            BaselineAssembler::JumpIfByte(
                &raw mut (*this).basm_,
                kUnsignedGreaterThan,
                osr_state,
                loop_depth,
                &raw mut osr_armed,
                Label::kNear,
            );
        }
        BaselineAssembler::Bind(&raw mut (*this).basm_, &raw mut osr_not_armed);
        let label: *mut Label =
            (*this).labels_.offset(BytecodeArrayIterator::GetJumpTargetOffset(Self::iterator(this)) as isize);
        let mut weight: i32 = BytecodeArrayIterator::GetRelativeJumpTargetOffset(Self::iterator(this))
            .wrapping_sub(BytecodeArrayIterator::current_bytecode_size_without_prefix(Self::iterator(this)));
        Self::UpdateInterruptBudgetAndJumpToLabel(this, weight, label, label, Self::kEnableStackCheck);
        BaselineAssembler::Bind(&raw mut (*this).basm_, &raw mut osr_armed);
        let maybe_target_code = OnStackReplacementDescriptor::MaybeTargetCodeRegister();
        let mut osr = Label::new();
        {
            let mut temps = rt::room!(BaselineAssembler_ScratchRegisterScope);
            BaselineAssembler_ScratchRegisterScope::ctor(&raw mut temps, &raw mut (*this).basm_);
            let _temps_2 = rt::guard(&raw mut temps);
            let scratch0 = BaselineAssembler_ScratchRegisterScope::AcquireScratch(&raw mut temps);
            let scratch1 = BaselineAssembler_ScratchRegisterScope::AcquireScratch(&raw mut temps);
            BaselineAssembler::TryLoadOptimizedOsrCode(
                &raw mut (*this).basm_,
                maybe_target_code,
                scratch0,
                BytecodeArrayIterator::GetSlotOperand(Self::iterator(this), 2),
                &raw mut osr,
                Label::kNear,
            );
            BaselineAssembler::DecodeField_BitField_u32_0_3_u8(&raw mut (*this).basm_, scratch1);
            BaselineAssembler::JumpIfByte(
                &raw mut (*this).basm_,
                kUnsignedLessThanEqual,
                scratch1,
                loop_depth,
                &raw mut osr_not_armed,
                Label::kNear,
            );
        }
        BaselineAssembler::Bind(&raw mut (*this).basm_, &raw mut osr);
        let mut do_osr = Label::new();
        weight = ClampMul_i32_u32(
            BytecodeArray::length((*this).bytecode_.op_arrow().op_arrow()),
            (*v8_flags.p()).osr_to_tierup.value(),
        )
        .to_i32_i32();
        BaselineAssembler::baseline_Push_Register_Register_482_1706e(&raw mut (*this).basm_, maybe_target_code);
        Self::UpdateInterruptBudgetAndJumpToLabel(
            this,
            weight.wrapping_neg(),
            std::ptr::null_mut::<Label>(),
            &raw mut do_osr,
            Self::kDisableStackCheck,
        );
        BaselineAssembler::Bind(&raw mut (*this).basm_, &raw mut do_osr);
        let expected_param_count = OnStackReplacementDescriptor::ExpectedParameterCountRegister();
        BaselineAssembler::Move_Tagged_Smi(
            &raw mut (*this).basm_,
            expected_param_count,
            Smi::FromInt(BytecodeArray::parameter_count((*this).bytecode_.op_arrow().op_arrow()) as i32),
        );
        BaselineAssembler::Pop_Register(&raw mut (*this).basm_, maybe_target_code);
        Self::CallBuiltin_99_Register_Register(this, maybe_target_code, expected_param_count);
        BaselineAssembler::AddToInterruptBudgetAndJumpIfNotExceeded(
            &raw mut (*this).basm_,
            weight,
            std::ptr::null_mut::<Label>(),
        );
        BaselineAssembler::Jump(&raw mut (*this).basm_, &raw mut osr_not_armed, Label::kNear);
    }

    pub unsafe fn VisitJump(this: *mut Self) {
        BaselineAssembler::Jump(&raw mut (*this).basm_, Self::BuildForwardJumpLabel(this), Label::kFar);
    }

    pub unsafe fn VisitJumpConstant(this: *mut Self) { Self::VisitJump(this); }

    pub unsafe fn VisitJumpIfNullConstant(this: *mut Self) { Self::VisitJumpIfNull(this); }

    pub unsafe fn VisitJumpIfNotNullConstant(this: *mut Self) { Self::VisitJumpIfNotNull(this); }

    pub unsafe fn VisitJumpIfUndefinedConstant(this: *mut Self) { Self::VisitJumpIfUndefined(this); }

    pub unsafe fn VisitJumpIfNotUndefinedConstant(this: *mut Self) { Self::VisitJumpIfNotUndefined(this); }

    pub unsafe fn VisitJumpIfUndefinedOrNullConstant(this: *mut Self) { Self::VisitJumpIfUndefinedOrNull(this); }

    pub unsafe fn VisitJumpIfTrueConstant(this: *mut Self) { Self::VisitJumpIfTrue(this); }

    pub unsafe fn VisitJumpIfFalseConstant(this: *mut Self) { Self::VisitJumpIfFalse(this); }

    pub unsafe fn VisitJumpIfJSReceiverConstant(this: *mut Self) { Self::VisitJumpIfJSReceiver(this); }

    pub unsafe fn VisitJumpIfForInDoneConstant(this: *mut Self) { Self::VisitJumpIfForInDone(this); }

    pub unsafe fn VisitJumpIfToBooleanTrueConstant(this: *mut Self) { Self::VisitJumpIfToBooleanTrue(this); }

    pub unsafe fn VisitJumpIfToBooleanFalseConstant(this: *mut Self) { Self::VisitJumpIfToBooleanFalse(this); }

    pub unsafe fn VisitJumpIfToBooleanTrue(this: *mut Self) {
        let mut dont_jump = Label::new();
        Self::JumpIfToBoolean(this, false, &raw mut dont_jump, Label::kNear);
        BaselineAssembler::Jump(&raw mut (*this).basm_, Self::BuildForwardJumpLabel(this), Label::kFar);
        BaselineAssembler::Bind(&raw mut (*this).basm_, &raw mut dont_jump);
    }

    pub unsafe fn VisitJumpIfToBooleanFalse(this: *mut Self) {
        let mut dont_jump = Label::new();
        Self::JumpIfToBoolean(this, true, &raw mut dont_jump, Label::kNear);
        BaselineAssembler::Jump(&raw mut (*this).basm_, Self::BuildForwardJumpLabel(this), Label::kFar);
        BaselineAssembler::Bind(&raw mut (*this).basm_, &raw mut dont_jump);
    }

    pub unsafe fn VisitJumpIfTrue(this: *mut Self) { Self::JumpIfRoot(this, root_index::kTrueValue); }

    pub unsafe fn VisitJumpIfFalse(this: *mut Self) { Self::JumpIfRoot(this, root_index::kFalseValue); }

    pub unsafe fn VisitJumpIfNull(this: *mut Self) { Self::JumpIfRoot(this, root_index::kNullValue); }

    pub unsafe fn VisitJumpIfNotNull(this: *mut Self) { Self::JumpIfNotRoot(this, root_index::kNullValue); }

    pub unsafe fn VisitJumpIfUndefined(this: *mut Self) { Self::JumpIfRoot(this, root_index::kUndefinedValue); }

    pub unsafe fn VisitJumpIfNotUndefined(this: *mut Self) { Self::JumpIfNotRoot(this, root_index::kUndefinedValue); }

    pub unsafe fn VisitJumpIfUndefinedOrNull(this: *mut Self) {
        let mut do_jump = Label::new();
        let mut dont_jump = Label::new();
        BaselineAssembler::JumpIfRoot(
            &raw mut (*this).basm_,
            kInterpreterAccumulatorRegister,
            root_index::kUndefinedValue,
            &raw mut do_jump,
            Label::kFar,
        );
        BaselineAssembler::JumpIfNotRoot(
            &raw mut (*this).basm_,
            kInterpreterAccumulatorRegister,
            root_index::kNullValue,
            &raw mut dont_jump,
            Label::kNear,
        );
        BaselineAssembler::Bind(&raw mut (*this).basm_, &raw mut do_jump);
        BaselineAssembler::Jump(&raw mut (*this).basm_, Self::BuildForwardJumpLabel(this), Label::kFar);
        BaselineAssembler::Bind(&raw mut (*this).basm_, &raw mut dont_jump);
    }

    pub unsafe fn VisitJumpIfJSReceiver(this: *mut Self) {
        let mut is_smi = Label::new();
        let mut dont_jump = Label::new();
        BaselineAssembler::JumpIfSmi(
            &raw mut (*this).basm_,
            kInterpreterAccumulatorRegister,
            &raw mut is_smi,
            Label::kNear,
        );
        BaselineAssembler::JumpIfJSAnyIsPrimitive(
            &raw mut (*this).basm_,
            kInterpreterAccumulatorRegister,
            &raw mut dont_jump,
            Label::kNear,
        );
        BaselineAssembler::Jump(&raw mut (*this).basm_, Self::BuildForwardJumpLabel(this), Label::kFar);
        BaselineAssembler::Bind(&raw mut (*this).basm_, &raw mut is_smi);
        BaselineAssembler::Bind(&raw mut (*this).basm_, &raw mut dont_jump);
    }

    pub unsafe fn VisitJumpIfForInDone(this: *mut Self) {
        let mut scratch_scope = rt::room!(BaselineAssembler_ScratchRegisterScope);
        BaselineAssembler_ScratchRegisterScope::ctor(&raw mut scratch_scope, &raw mut (*this).basm_);
        let _scratch_scope = rt::guard(&raw mut scratch_scope);
        let index = BaselineAssembler_ScratchRegisterScope::AcquireScratch(&raw mut scratch_scope);
        Self::LoadRegister(this, index, 1);
        BaselineAssembler::JumpIfTagged_Condition_Register_Operand_Label_ptr_Distance(
            &raw mut (*this).basm_,
            kEqual,
            index,
            BaselineAssembler::RegisterFrameOperand(Self::RegisterOperand(this, 2)),
            Self::BuildForwardJumpLabel(this),
            Label::kFar,
        );
    }

    pub unsafe fn VisitSwitchOnSmiNoFeedback(this: *mut Self) {
        let mut scratch_scope = rt::room!(BaselineAssembler_ScratchRegisterScope);
        BaselineAssembler_ScratchRegisterScope::ctor(&raw mut scratch_scope, &raw mut (*this).basm_);
        let _scratch_scope = rt::guard(&raw mut scratch_scope);
        let offsets = BytecodeArrayIterator::GetJumpTableTargetOffsets(Self::iterator(this));
        if JumpTableTargetOffsets::size(&raw const offsets) == 0 {
            return;
        }
        let case_value_base =
            JumpTableTargetOffsets_iterator::op_deref(&mut JumpTableTargetOffsets::begin(&raw const offsets))
                .case_value;
        let mut labels = make_unique_Label_ptr_array_0(JumpTableTargetOffsets::size(&raw const offsets) as usize);
        let _labels = rt::guard(&raw mut labels);
        let mut begin_1 = JumpTableTargetOffsets::begin(&raw const offsets);
        let end_1 = JumpTableTargetOffsets::end(&raw const offsets);
        while JumpTableTargetOffsets_iterator::op_ne(&raw mut begin_1, &raw const end_1) {
            let offset = JumpTableTargetOffsets_iterator::op_deref(&raw mut begin_1);
            *labels.op_index(offset.case_value.wrapping_sub(case_value_base) as usize) =
                Self::EnsureLabel(this, offset.target_offset, StrongAlias_MarkAsIndirectJumpTargetTag_bool::new(false));
            JumpTableTargetOffsets_iterator::op_inc(&raw mut begin_1);
        }
        let case_value = BaselineAssembler_ScratchRegisterScope::AcquireScratch(&raw mut scratch_scope);
        BaselineAssembler::SmiUntag(&raw mut (*this).basm_, case_value, kInterpreterAccumulatorRegister);
        BaselineAssembler::Switch(
            &raw mut (*this).basm_,
            case_value,
            case_value_base,
            labels.get(),
            JumpTableTargetOffsets::size(&raw const offsets),
        );
    }

    pub unsafe fn VisitForInEnumerate(this: *mut Self) {
        Self::CallBuiltin_733_Register(this, Self::RegisterOperand(this, 0));
    }

    pub unsafe fn VisitForInPrepare(this: *mut Self) {
        Self::StoreRegister(this, 0, kInterpreterAccumulatorRegister);
        Self::CallBuiltin_734_Register_329d(
            this,
            kInterpreterAccumulatorRegister,
            Self::FeedbackSlotAsTagged(this, 1),
            Self::FeedbackVector(this),
        );
        let first = BytecodeArrayIterator::GetRegisterOperand(Self::iterator(this), 0);
        let second = crate::src::interpreter::bytecode_register::Register::new(first.index().wrapping_add(1));
        let third = crate::src::interpreter::bytecode_register::Register::new(first.index().wrapping_add(2));
        BaselineAssembler::StoreRegister(&raw mut (*this).basm_, second, kReturnRegister0);
        BaselineAssembler::StoreRegister(&raw mut (*this).basm_, third, kReturnRegister1);
    }

    pub unsafe fn VisitForInNext(this: *mut Self) {
        let mut cache_type = crate::src::interpreter::bytecode_register::Register::new(
            crate::src::interpreter::bytecode_register::Register::kInvalidIndex,
        );
        let mut cache_array = crate::src::interpreter::bytecode_register::Register::new(
            crate::src::interpreter::bytecode_register::Register::kInvalidIndex,
        );
        let mut t_2: pair_Register_Register = BytecodeArrayIterator::GetRegisterPairOperand(Self::iterator(this), 2);
        __Cr_tuple_Register_ref_Register_ref_bc214::op_assign_Register_Register_0(
            &mut tie_Register_Register(&raw mut cache_type, &raw mut cache_array),
            &raw mut t_2,
        );
        Self::CallBuiltin_1129_u32_68d9(
            this,
            Self::FeedbackSlot(this, 3),
            Self::RegisterOperand(this, 0),
            cache_array,
            cache_type,
            Self::RegisterOperand(this, 1),
            Self::FeedbackVector(this),
        );
    }

    pub unsafe fn VisitForInStep(this: *mut Self) {
        BaselineAssembler::IncrementSmi(
            &raw mut (*this).basm_,
            BaselineAssembler::RegisterFrameOperand(Self::RegisterOperand(this, 0)),
        );
    }

    pub unsafe fn VisitSetPendingMessage(this: *mut Self) {
        let mut scratch_scope = rt::room!(BaselineAssembler_ScratchRegisterScope);
        BaselineAssembler_ScratchRegisterScope::ctor(&raw mut scratch_scope, &raw mut (*this).basm_);
        let _scratch_scope = rt::guard(&raw mut scratch_scope);
        let pending_message = BaselineAssembler_ScratchRegisterScope::AcquireScratch(&raw mut scratch_scope);
        BaselineAssembler::Move_ExternalReference(
            &raw mut (*this).basm_,
            pending_message,
            ExternalReference::address_of_pending_message_LocalIsolate_ptr((*this).local_isolate_),
        );
        let tmp = BaselineAssembler_ScratchRegisterScope::AcquireScratch(&raw mut scratch_scope);
        BaselineAssembler::baseline_Move_Register_Register_d40a7(
            &raw mut (*this).basm_,
            tmp,
            kInterpreterAccumulatorRegister,
        );
        BaselineAssembler::Move_Register_Operand(&raw mut (*this).basm_, kInterpreterAccumulatorRegister, {
            rt::large!(v_1, Operand);
            Operand::ctor_Register_i32(v_1, pending_message, 0);
            *v_1
        });
        BaselineAssembler::Move_Operand_Register(
            &raw mut (*this).basm_,
            {
                rt::large!(v_2, Operand);
                Operand::ctor_Register_i32(v_2, pending_message, 0);
                *v_2
            },
            tmp,
        );
    }

    pub unsafe fn VisitThrow(this: *mut Self) {
        Self::CallRuntime_Register(this, Runtime::kThrow, kInterpreterAccumulatorRegister);
        BaselineAssembler::Trap(&raw mut (*this).basm_);
    }

    pub unsafe fn VisitReThrow(this: *mut Self) {
        Self::CallRuntime_Register(this, Runtime::kReThrow, kInterpreterAccumulatorRegister);
        BaselineAssembler::Trap(&raw mut (*this).basm_);
    }

    pub unsafe fn VisitReturn(this: *mut Self) {
        let profiling_weight: i32 = BytecodeArrayIterator::current_offset(Self::iterator(this))
            .wrapping_add(BytecodeArrayIterator::current_bytecode_size_without_prefix(Self::iterator(this)));
        let parameter_count = BytecodeArray::parameter_count((*this).bytecode_.op_arrow().op_arrow()) as i32;
        Self::TailCallBuiltin_100_i32_i32(this, parameter_count, profiling_weight.wrapping_neg());
    }

    pub unsafe fn VisitThrowReferenceErrorIfTdzHole(this: *mut Self) {
        let mut done = Label::new();
        BaselineAssembler::JumpIfNotRoot(
            &raw mut (*this).basm_,
            kInterpreterAccumulatorRegister,
            root_index::kTdzHoleValue,
            &raw mut done,
            Label::kFar,
        );
        Self::CallRuntime_Handle_Name(this, Runtime::kThrowAccessedUninitializedVariable, Self::Constant_Name(this, 0));
        BaselineAssembler::Trap(&raw mut (*this).basm_);
        BaselineAssembler::Bind(&raw mut (*this).basm_, &raw mut done);
    }

    pub unsafe fn VisitThrowSuperNotCalledIfTdzHole(this: *mut Self) {
        let mut done = Label::new();
        BaselineAssembler::JumpIfNotRoot(
            &raw mut (*this).basm_,
            kInterpreterAccumulatorRegister,
            root_index::kTdzHoleValue,
            &raw mut done,
            Label::kFar,
        );
        Self::CallRuntime(this, Runtime::kThrowSuperNotCalled);
        BaselineAssembler::Trap(&raw mut (*this).basm_);
        BaselineAssembler::Bind(&raw mut (*this).basm_, &raw mut done);
    }

    pub unsafe fn VisitThrowSuperAlreadyCalledIfNotTdzHole(this: *mut Self) {
        let mut done = Label::new();
        BaselineAssembler::JumpIfRoot(
            &raw mut (*this).basm_,
            kInterpreterAccumulatorRegister,
            root_index::kTdzHoleValue,
            &raw mut done,
            Label::kFar,
        );
        Self::CallRuntime(this, Runtime::kThrowSuperAlreadyCalledError);
        BaselineAssembler::Trap(&raw mut (*this).basm_);
        BaselineAssembler::Bind(&raw mut (*this).basm_, &raw mut done);
    }

    pub unsafe fn VisitThrowIfNotSuperConstructor(this: *mut Self) {
        let mut done = Label::new();
        let mut scratch_scope = rt::room!(BaselineAssembler_ScratchRegisterScope);
        BaselineAssembler_ScratchRegisterScope::ctor(&raw mut scratch_scope, &raw mut (*this).basm_);
        let _scratch_scope = rt::guard(&raw mut scratch_scope);
        let reg = BaselineAssembler_ScratchRegisterScope::AcquireScratch(&raw mut scratch_scope);
        Self::LoadRegister(this, reg, 0);
        let map_bit_field = BaselineAssembler_ScratchRegisterScope::AcquireScratch(&raw mut scratch_scope);
        BaselineAssembler::LoadMap(&raw mut (*this).basm_, map_bit_field, reg);
        BaselineAssembler::LoadWord8Field(
            &raw mut (*this).basm_,
            map_bit_field,
            map_bit_field,
            offset_of!(Map, bit_field_) as i32,
        );
        BaselineAssembler::TestAndBranch(
            &raw mut (*this).basm_,
            map_bit_field,
            BitField_bool_5_1_u8::kMask as i32,
            kNotZero,
            &raw mut done,
            Label::kNear,
        );
        Self::CallRuntime_Register_Operand(
            this,
            Runtime::kThrowNotSuperConstructor,
            reg,
            BaselineAssembler::FunctionOperand(&raw mut (*this).basm_),
        );
        BaselineAssembler::Bind(&raw mut (*this).basm_, &raw mut done);
    }

    pub unsafe fn VisitSwitchOnGeneratorState(this: *mut Self) {
        let mut scratch_scope = rt::room!(BaselineAssembler_ScratchRegisterScope);
        BaselineAssembler_ScratchRegisterScope::ctor(&raw mut scratch_scope, &raw mut (*this).basm_);
        let _scratch_scope = rt::guard(&raw mut scratch_scope);
        let mut fallthrough = Label::new();
        let generator_object = BaselineAssembler_ScratchRegisterScope::AcquireScratch(&raw mut scratch_scope);
        Self::LoadRegister(this, generator_object, 0);
        BaselineAssembler::JumpIfRoot(
            &raw mut (*this).basm_,
            generator_object,
            root_index::kUndefinedValue,
            &raw mut fallthrough,
            Label::kFar,
        );
        let continuation = BaselineAssembler_ScratchRegisterScope::AcquireScratch(&raw mut scratch_scope);
        BaselineAssembler::LoadTaggedSignedFieldAndUntag(
            &raw mut (*this).basm_,
            continuation,
            generator_object,
            offset_of!(JSGeneratorObject, continuation_) as i32,
        );
        BaselineAssembler::StoreTaggedSignedField(
            &raw mut (*this).basm_,
            generator_object,
            offset_of!(JSGeneratorObject, continuation_) as i32,
            Smi::FromInt(JSGeneratorObject::kGeneratorExecuting),
        );
        let context = BaselineAssembler_ScratchRegisterScope::AcquireScratch(&raw mut scratch_scope);
        BaselineAssembler::LoadTaggedField(
            &raw mut (*this).basm_,
            context,
            generator_object,
            offset_of!(JSGeneratorObject, context_) as i32,
        );
        BaselineAssembler::StoreContext(&raw mut (*this).basm_, context);
        let offsets = BytecodeArrayIterator::GetJumpTableTargetOffsets(Self::iterator(this));
        if 0 < JumpTableTargetOffsets::size(&raw const offsets) {
            let mut labels = make_unique_Label_ptr_array_0(JumpTableTargetOffsets::size(&raw const offsets) as usize);
            let _labels = rt::guard(&raw mut labels);
            let mut begin_1 = JumpTableTargetOffsets::begin(&raw const offsets);
            let end_1 = JumpTableTargetOffsets::end(&raw const offsets);
            while JumpTableTargetOffsets_iterator::op_ne(&raw mut begin_1, &raw const end_1) {
                let offset = JumpTableTargetOffsets_iterator::op_deref(&raw mut begin_1);
                *labels.op_index(offset.case_value as usize) = Self::EnsureLabel(
                    this,
                    offset.target_offset,
                    StrongAlias_MarkAsIndirectJumpTargetTag_bool::new(false),
                );
                JumpTableTargetOffsets_iterator::op_inc(&raw mut begin_1);
            }
            BaselineAssembler::Switch(
                &raw mut (*this).basm_,
                continuation,
                0,
                labels.get(),
                JumpTableTargetOffsets::size(&raw const offsets),
            );
            BaselineAssembler::Trap(&raw mut (*this).basm_);
        }
        BaselineAssembler::Bind(&raw mut (*this).basm_, &raw mut fallthrough);
    }

    pub unsafe fn VisitSuspendGenerator(this: *mut Self) {
        let mut scratch_scope = rt::room!(BaselineAssembler_ScratchRegisterScope);
        BaselineAssembler_ScratchRegisterScope::ctor(&raw mut scratch_scope, &raw mut (*this).basm_);
        let _scratch_scope = rt::guard(&raw mut scratch_scope);
        let generator_object = BaselineAssembler_ScratchRegisterScope::AcquireScratch(&raw mut scratch_scope);
        Self::LoadRegister(this, generator_object, 0);
        {
            let mut accumulator_scope = rt::room!(SaveAccumulatorScope);
            SaveAccumulatorScope::ctor(&raw mut accumulator_scope, this, &raw mut (*this).basm_);
            let _accumulator_scope = rt::guard(&raw mut accumulator_scope);
            let bytecode_offset: i32 =
                BytecodeArray::kHeaderSize.wrapping_add(BytecodeArrayIterator::current_offset(Self::iterator(this)));
            Self::CallBuiltin_416_Register_i32_i32_i32(
                this,
                generator_object,
                Self::Uint(this, 3) as i32,
                bytecode_offset,
                Self::RegisterCount(this, 2) as i32,
            );
        }
        let parameter_count = BytecodeArray::parameter_count((*this).bytecode_.op_arrow().op_arrow()) as i32;
        Self::TailCallBuiltin_100_i32_i32(this, parameter_count, 0);
    }

    pub unsafe fn VisitResumeGenerator(this: *mut Self) {
        let mut scratch_scope = rt::room!(BaselineAssembler_ScratchRegisterScope);
        BaselineAssembler_ScratchRegisterScope::ctor(&raw mut scratch_scope, &raw mut (*this).basm_);
        let _scratch_scope = rt::guard(&raw mut scratch_scope);
        let generator_object = BaselineAssembler_ScratchRegisterScope::AcquireScratch(&raw mut scratch_scope);
        Self::LoadRegister(this, generator_object, 0);
        Self::CallBuiltin_417_Register_i32(this, generator_object, Self::RegisterCount(this, 2) as i32);
    }

    pub unsafe fn VisitForOfNext(this: *mut Self) {
        let mut scratch_scope = rt::room!(BaselineAssembler_ScratchRegisterScope);
        BaselineAssembler_ScratchRegisterScope::ctor(&raw mut scratch_scope, &raw mut (*this).basm_);
        let _scratch_scope = rt::guard(&raw mut scratch_scope);
        let object = BaselineAssembler_ScratchRegisterScope::AcquireScratch(&raw mut scratch_scope);
        let next = BaselineAssembler_ScratchRegisterScope::AcquireScratch(&raw mut scratch_scope);
        BaselineAssembler::LoadRegister(&raw mut (*this).basm_, object, Self::RegisterOperand(this, 0));
        BaselineAssembler::LoadRegister(&raw mut (*this).basm_, next, Self::RegisterOperand(this, 1));
        Self::CallBuiltin_1135_Register_38f1(this, object, next, Self::FeedbackSlotAsSmi(this, 2));
    }

    pub unsafe fn VisitGetIterator(this: *mut Self) {
        Self::CallBuiltin_1132_Register_b8bf(
            this,
            Self::RegisterOperand(this, 0),
            Self::FeedbackSlotAsTagged(this, 1),
            Self::FeedbackSlotAsTagged(this, 2),
        );
    }

    pub unsafe fn VisitArrayDestructure(this: *mut Self) {
        let first_reg = Self::RegisterOperand(this, 0);
        let count = Self::RegisterCount(this, 1);
        let first_reg_addr = StaticCallInterfaceDescriptor_ArrayDestructureDescriptor::GetRegisterParameter(2);
        BaselineAssembler::RegisterFrameAddress(&raw mut (*this).basm_, first_reg, first_reg_addr);
        Self::CallBuiltin_1146_Register_i32_Register(
            this,
            kInterpreterAccumulatorRegister,
            count as i32,
            first_reg_addr,
        );
    }

    pub unsafe fn VisitDebugger(this: *mut Self) { Self::CallRuntime(this, Runtime::kHandleDebuggerStatement); }

    pub unsafe fn VisitIncBlockCounter(this: *mut Self) {
        let mut accumulator_scope = rt::room!(SaveAccumulatorScope);
        SaveAccumulatorScope::ctor(&raw mut accumulator_scope, this, &raw mut (*this).basm_);
        let _accumulator_scope = rt::guard(&raw mut accumulator_scope);
        Self::CallBuiltin_1127_Operand_Tagged_Smi(
            this,
            BaselineAssembler::FunctionOperand(&raw mut (*this).basm_),
            Self::CoverageSlotAsSmi(this, 0),
        );
    }

    pub unsafe fn VisitAbort(this: *mut Self) {
        Self::CallRuntime_Tagged_Smi(this, Runtime::kAbort, Self::AbortReasonAsSmi(this, 0));
        BaselineAssembler::Trap(&raw mut (*this).basm_);
    }

    pub unsafe fn VisitWide(this: *mut Self) { rt::fatal!(V8_Fatal, c"unreachable code") }

    pub unsafe fn VisitExtraWide(this: *mut Self) { rt::fatal!(V8_Fatal, c"unreachable code") }

    pub unsafe fn VisitIllegal(this: *mut Self) { rt::fatal!(V8_Fatal, c"unreachable code") }

    pub unsafe fn VisitDebugBreak0(this: *mut Self) { rt::fatal!(V8_Fatal, c"unreachable code") }

    pub unsafe fn VisitDebugBreak1(this: *mut Self) { rt::fatal!(V8_Fatal, c"unreachable code") }

    pub unsafe fn VisitDebugBreak2(this: *mut Self) { rt::fatal!(V8_Fatal, c"unreachable code") }

    pub unsafe fn VisitDebugBreak3(this: *mut Self) { rt::fatal!(V8_Fatal, c"unreachable code") }

    pub unsafe fn VisitDebugBreak4(this: *mut Self) { rt::fatal!(V8_Fatal, c"unreachable code") }

    pub unsafe fn VisitDebugBreak5(this: *mut Self) { rt::fatal!(V8_Fatal, c"unreachable code") }

    pub unsafe fn VisitDebugBreak6(this: *mut Self) { rt::fatal!(V8_Fatal, c"unreachable code") }

    pub unsafe fn VisitDebugBreakExtraWide(this: *mut Self) { rt::fatal!(V8_Fatal, c"unreachable code") }

    pub unsafe fn VisitDebugBreakWide(this: *mut Self) { rt::fatal!(V8_Fatal, c"unreachable code") }
}

impl SaveAccumulatorScope {
    pub unsafe fn ctor(this: *mut Self, compiler: *mut BaselineCompiler, assembler: *mut BaselineAssembler) {
        (*this).assembler_ = assembler;
        BaselineAssembler::baseline_Push_Register_Register_482_1706e(
            (*this).assembler_,
            kInterpreterAccumulatorRegister,
        );
    }

    pub unsafe fn dtor(this: *mut Self) {
        BaselineAssembler::Pop_Register((*this).assembler_, kInterpreterAccumulatorRegister);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOffsetTableBuilder {
    pub previous_pc_: usize,
    pub bytes_: vector_u8,
}

impl BytecodeOffsetTableBuilder {
    #[inline]
    pub unsafe fn new() -> Self { Self { previous_pc_: 0, bytes_: vector_u8::new() } }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { vector_u8::dtor(&raw mut (*this).bytes_); }

    #[inline]
    pub unsafe fn AddPosition(this: *mut Self, pc_offset: usize) {
        let pc_diff: usize = pc_offset.wrapping_sub((*this).previous_pc_);
        VLQEncodeUnsigned_allocator_u8(&raw mut (*this).bytes_, pc_diff as u32);
        (*this).previous_pc_ = pc_offset;
    }

    #[inline]
    pub unsafe fn Reserve(this: *mut Self, size: usize) { vector_u8::reserve(&raw mut (*this).bytes_, size); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BaselineCompiler {
    pub local_isolate_: *mut LocalIsolate,
    pub stats_: *mut RuntimeCallStats,
    pub shared_function_info_: Handle_SharedFunctionInfo,
    pub interpreter_data_: Handle_HeapObject,
    pub bytecode_: Handle_BytecodeArray,
    pub zone_: Zone,
    pub masm_: MacroAssembler,
    pub basm_: BaselineAssembler,
    pub iterator_: BytecodeArrayIterator,
    pub bytecode_offset_table_builder_: BytecodeOffsetTableBuilder,
    pub allow_sparkplug_plus_: bool,
    pub labels_: *mut Label,
    pub label_tags_: BitVector,
}

impl rt::Destroy for BaselineCompiler {
    #[inline(always)]
    unsafe fn destroy(this: *mut BaselineCompiler) { BaselineCompiler::dtor(this) }
}

impl BaselineCompiler {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        BytecodeOffsetTableBuilder::dtor(&raw mut (*this).bytecode_offset_table_builder_);
        BytecodeArrayIterator::dtor(&raw mut (*this).iterator_);
        MacroAssembler::dtor(&raw mut (*this).masm_);
        Zone::dtor(&raw mut (*this).zone_);
    }
}

pub type BaselineCompiler_StackCheckBehavior = u32;
impl BaselineCompiler {
    pub const kEnableStackCheck: BaselineCompiler_StackCheckBehavior = 0;
    pub const kDisableStackCheck: BaselineCompiler_StackCheckBehavior = 1;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BaselineCompiler_CompareBranchCandidate {
    pub true_offset: i32,
    pub false_offset: i32,
}

impl BaselineCompiler {
    #[inline]
    pub unsafe fn iterator(this: *mut Self) -> *const BytecodeArrayIterator { &raw const (*this).iterator_ }

    #[inline]
    pub unsafe fn EnsureLabel(
        this: *mut Self,
        offset: i32,
        mark: StrongAlias_MarkAsIndirectJumpTargetTag_bool,
    ) -> *mut Label {
        let label: *mut Label = (*this).labels_.offset(offset as isize);
        if !BitVector::Contains(&raw const (*this).label_tags_, offset.wrapping_mul(2)) {
            BitVector::Add(&raw mut (*this).label_tags_, offset.wrapping_mul(2));
            rt::new_at(label, Label::new());
        }
        if *StrongAlias_MarkAsIndirectJumpTargetTag_bool::to_bool_ref(&raw const mark) {
            Self::MarkIndirectJumpTarget(this, offset);
        }
        label
    }

    #[inline]
    pub unsafe fn IsJumpTarget(this: *const Self, offset: i32) -> bool {
        BitVector::Contains(&raw const (*this).label_tags_, offset.wrapping_mul(2))
    }

    #[inline]
    pub unsafe fn IsIndirectJumpTarget(this: *const Self, offset: i32) -> bool {
        BitVector::Contains(&raw const (*this).label_tags_, offset.wrapping_mul(2).wrapping_add(1))
    }

    #[inline]
    pub unsafe fn MarkIndirectJumpTarget(this: *mut Self, offset: i32) {
        BitVector::Add(&raw mut (*this).label_tags_, offset.wrapping_mul(2).wrapping_add(1));
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SaveAccumulatorScope {
    pub assembler_: *mut BaselineAssembler,
}

impl rt::Destroy for SaveAccumulatorScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut SaveAccumulatorScope) { SaveAccumulatorScope::dtor(this) }
}
