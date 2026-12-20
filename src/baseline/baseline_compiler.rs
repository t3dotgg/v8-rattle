// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/baseline/baseline-compiler.cc, src/baseline/baseline-compiler.h

use crate::instance_types;
use crate::include::v8_internal::KB;
use crate::include::v8_source_location::SourceLocation;
use crate::lib::__bit::bit_ceil::bit_ceil_usize;
use crate::lib::__functional::function::__Cr_function_fn_be4d5;
use crate::lib::__memory::unique_ptr::{make_unique_usize, unique_ptr_AssemblerBuffer};
use crate::lib::__optional::nullopt_t::nullopt;
use crate::lib::__optional::optional::__Cr_optional_15d95;
use crate::lib::__vector::vector::vector_JsType;
use crate::lib::tuple::__Cr_tuple_Register_ref_Register_ref_bc214;
use crate::lib::variant::variant_Zone_ptr_AccountingAllocator_ptr;
use crate::opaque::{CodeObjectRequiredTag, MarkAsIndirectJumpTargetTag};
use crate::src::base::bit_field::{
    BitField_bool_0_1_u8, BitField_bool_1_1_u8, BitField_bool_5_1_u8, BitField_i32_0_5_u8, base_kShift_185f4,
};
use crate::src::base::logging::{V8_Fatal, base_CmpEQImpl_T_T_424_f7a63};
use crate::src::base::numerics::checked_math::{CheckedNumeric, op_mul_CheckedNumeric_i32_i32};
use crate::src::base::numerics::clamped_math::ClampMul_i32_u32;
use crate::src::base::strong_alias::StrongAlias;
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
    AsyncFunctionAwaitDescriptor, AsyncFunctionEnterDescriptor, AsyncFunctionRejectDescriptor,
    AsyncFunctionResolveDescriptor, AsyncGeneratorAwaitDescriptor, AsyncGeneratorRejectDescriptor,
    AsyncGeneratorResolveDescriptor, AsyncGeneratorYieldWithAwaitDescriptor, BaselineLeaveFrameDescriptor,
    BaselineOutOfLinePrologueDescriptor, BinaryOp_BaselineDescriptor, BinaryOp_WithEmbeddedFeedbackOffsetDescriptor,
    CallInterfaceDescriptor, CallTrampolineDescriptor, CallTrampoline_BaselineDescriptor,
    CallTrampoline_Baseline_CompactDescriptor, CallWithSpread_BaselineDescriptor, CloneObjectBaselineDescriptor,
    Compare_BaselineDescriptor, Compare_WithEmbeddedFeedbackOffsetDescriptor,
    ConstructForwardAllArgs_BaselineDescriptor, ConstructWithSpread_BaselineDescriptor, Construct_BaselineDescriptor,
    CopyDataPropertiesDescriptor, CopyDataPropertiesWithExcludedPropertiesOnStackDescriptor,
    CreateArrayFromSlowBoilerplateDescriptor, CreateGeneratorObjectDescriptor, CreateIterResultObjectDescriptor,
    CreateObjectFromSlowBoilerplateDescriptor, DefineKeyedOwnBaselineDescriptor, DeletePropertyDescriptor,
    EnumeratedKeyedLoadBaselineDescriptor, FindNonDefaultConstructorOrConstructDescriptor, ForInEnumerateDescriptor,
    ForInPrepareDescriptor, IterableToListWithSymbolLookupDescriptor, KeyedHasICBaselineDescriptor,
    KeyedLoadBaselineDescriptor, LoadBaselineDescriptor, LoadGlobalBaselineDescriptor,
    LoadWithReceiverAndVectorDescriptor, LoadWithReceiverBaselineDescriptor, LookupBaselineDescriptor,
    OnStackReplacementDescriptor, ResumeGeneratorBaselineDescriptor, StaticCallInterfaceDescriptor,
    StoreBaselineDescriptor, StoreGlobalBaselineDescriptor, SuspendGeneratorBaselineDescriptor,
    TypeConversion_BaselineDescriptor, UnaryOp_BaselineDescriptor, UnaryOp_WithEmbeddedFeedbackOffsetDescriptor,
    WriteBarrierDescriptor, kNoContext, kStackArgumentOrder, stack_argument_order,
};
use crate::src::codegen::label::{Label, Label_Distance};
use crate::src::codegen::x64::assembler_x64::{
    Operand, kEqual, kGreaterThanEqual, kLessThan, kLessThanEqual, kNotEqual, kNotZero, kUnsignedGreaterThan,
    kUnsignedLessThanEqual, kZero,
};
use crate::src::codegen::x64::macro_assembler_x64::MacroAssembler;
use crate::src::codegen::x64::register_x64::{
    kContextRegister, kInterpreterAccumulatorRegister, kJavaScriptCallTargetRegister, kReturnRegister0,
    kReturnRegister1,
};
use crate::src::common::assert_scope::internal_PerThreadAssertScopeEmpty_a2f5d;
use crate::src::common::globals::{
    BinaryOperationFeedback, BinaryOperationFeedback_Type, CompareOperationFeedback, CompareOperationFeedback_Type,
    JSParameterCount, add_string_constant_and_internalize_variant, allocation_type, kEmbeddedFeedbackOperandIndex,
    kUnaryEmbeddedFeedbackOperandIndex, language_mode,
};
use crate::src::common::operation::operation;
use crate::src::copies::base::macros::RoundUp_i32;
use crate::src::copies::lib::tuple::tie_Register_Register;
use crate::src::execution::isolate::Isolate;
use crate::src::execution::local_isolate::LocalIsolate;
use crate::src::flags::flags::{FlagValues, v8_flags};
use crate::src::gen_::intl_wasm::interface_descriptors::{
    ArrayDestructureDescriptor, CreateAsyncFromSyncIteratorBaselineDescriptor, CreateEmptyArrayLiteralDescriptor,
    CreateEmptyLiteralObjectDescriptor, CreateRegExpLiteralDescriptor, CreateShallowArrayLiteralDescriptor,
    CreateShallowObjectLiteralDescriptor, FastNewClosureBaselineDescriptor, FastNewFunctionContextEvalDescriptor,
    FastNewFunctionContextFunctionDescriptor, FastNewFunctionContextFunctionWithCellsDescriptor,
    FastNewRestArgumentsDescriptor, FastNewSloppyArgumentsDescriptor, FastNewStrictArgumentsDescriptor,
    ForInNextDescriptor, ForOfNextBaselineDescriptor, GetImportMetaObjectBaselineDescriptor,
    GetIteratorBaselineDescriptor, GetTemplateObjectDescriptor, IncBlockCounterDescriptor,
    LoadFromContextCellDescriptor, StoreContextElementBaselineDescriptor, StoreCurrentContextElementBaselineDescriptor,
    ToBooleanDescriptor, ToBooleanForBaselineJumpDescriptor, ToNameDescriptor, ToObjectDescriptor, ToStringDescriptor,
};
use crate::src::handles::handles::{DirectHandle, Handle, Handle_30dd};
use crate::src::handles::maybe_handles::MaybeHandle;
use crate::src::heap::factory::Factory_CodeBuilder;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::heap::local_factory::LocalFactory;
use crate::src::init::v8::{V8, V8_kNoOOMDetails};
use crate::src::interpreter::bytecode_array_iterator::{
    BytecodeArrayIterator, JumpTableTargetOffsets, JumpTableTargetOffsets_iterator,
};
use crate::src::interpreter::bytecode_flags_and_tokens::{TestTypeOfFlags_LiteralFlag, test_type_of_flags_literal_flag};
use crate::src::interpreter::bytecode_register::{Register, RegisterList};
use crate::src::interpreter::bytecodes::bytecode;
use crate::src::logging::runtime_call_stats::RuntimeCallStats;
use crate::src::objects::bytecode_array::BytecodeArray;
use crate::src::objects::casting::internal_Cast_T_SourceLocation_520_d4b93;
use crate::src::objects::code::Code;
use crate::src::objects::code_kind::code_kind;
use crate::src::objects::contexts::Context;
use crate::src::objects::feedback_vector::FeedbackVector;
use crate::src::objects::fixed_primitive_array::{PrimitiveArrayBase_TrustedByteArray_4388, TrustedByteArray};
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::js_generator::JSGeneratorObject;
use crate::src::objects::literal_objects::ObjectBoilerplateDescription;
use crate::src::objects::map::Map;
use crate::src::objects::name::Name;
use crate::src::objects::objects::Object;
use crate::src::objects::scope_info::ScopeInfo;
use crate::src::objects::shared_function_info::{InterpreterData, SharedFunctionInfo};
use crate::src::objects::smi::Smi;
use crate::src::objects::tagged::{Tagged_Smi, Tagged_TaggedIndex, internal_Tagged_c3d49};
use crate::src::objects::tagged_index::TaggedIndex;
use crate::src::roots::roots::{RootIndex, root_index};
use crate::src::runtime::runtime::{Runtime, Runtime_FunctionId};
use crate::src::sandbox::isolate::IsolateForSandbox;
use crate::src::utils::bit_vector::BitVector;
use crate::src::utils::memcopy::MemCopy;
use crate::src::zone::zone::Zone;
use rt::offset_of;

impl BytecodeOffsetTableBuilder {
    pub unsafe fn ToBytecodeOffsetTable_LocalIsolate(
        this: *mut Self,
        isolate: *mut LocalIsolate,
    ) -> Handle<TrustedByteArray> {
        if vector_JsType::empty(&raw const (*this).bytes_) {
            return FactoryBase::<LocalFactory>::internal_empty_trusted_byte_array_224bf(
                LocalIsolate::factory(isolate) as *mut FactoryBase<LocalFactory>,
            );
        }
        let bytes_size = vector_JsType::size(&raw const (*this).bytes_) as u32;
        let table = FactoryBase::<LocalFactory>::internal_NewTrustedByteArray_u32_AllocationType_dcfcd(
            LocalIsolate::factory(isolate) as *mut FactoryBase<LocalFactory>,
            bytes_size,
            allocation_type::kTrusted,
        );
        MemCopy(
            PrimitiveArrayBase_TrustedByteArray_4388::internal_begin_61dbb(
                table.internal_op_arrow_const_e867b().op_arrow() as *mut PrimitiveArrayBase_TrustedByteArray_4388,
            ) as *mut rt::c_void,
            vector_JsType::data(&raw mut (*this).bytes_) as *const rt::c_void,
            bytes_size as usize,
        );
        table
    }
}

pub unsafe fn CheckArgs_BaselineAssembler_ptr_T_T_T_186<Args1: Copy, Args2: Copy, Args3: Copy>(
    args: *mut BaselineAssembler,
    args_2: Args1,
    args_3: Args2,
    args_4: Args3,
) {
}

pub unsafe fn CheckArgs_BaselineAssembler_ptr_T_186<Args1: Copy>(args: *mut BaselineAssembler, args_2: Args1) {}

pub unsafe fn CheckArgs_BaselineAssembler_ptr_T_T_186<Args1: Copy, Args2: Copy>(
    args: *mut BaselineAssembler,
    args_2: Args1,
    args_3: Args2,
) {
}

pub unsafe fn CheckArgs_BaselineAssembler_ptr_T_T_T_T_T_T_186<
    Args1: Copy,
    Args2: Copy,
    Args3: Copy,
    Args4: Copy,
    Args5: Copy,
    Args6: Copy,
>(
    args: *mut BaselineAssembler,
    args_2: Args1,
    args_3: Args2,
    args_4: Args3,
    args_5: Args4,
    args_6: Args5,
    args_7: Args6,
) {
}

pub unsafe fn CheckArgs_BaselineAssembler_ptr_T_T_T_T_186<Args1: Copy, Args2: Copy, Args3: Copy, Args4: Copy>(
    args: *mut BaselineAssembler,
    args_2: Args1,
    args_3: Args2,
    args_4: Args3,
    args_5: Args4,
) {
}

pub unsafe fn CheckArgs_Register<Args2: Copy, Args3: Copy, Args4: Copy, Args5: Copy>(
    args: *mut BaselineAssembler,
    args_2: Register,
    args_3: Args2,
    args_4: Args3,
    args_5: Args4,
    args_6: Args5,
) {
}

pub unsafe fn CheckArgs_fea1(
    args: *mut BaselineAssembler,
    args_2: Register,
    args_3: crate::src::codegen::x64::register_x64::Register,
    args_4: u32,
    args_5: Register,
    args_6: Tagged_TaggedIndex,
    args_7: RootIndex,
    args_8: RegisterList,
) {
}

pub unsafe fn CheckArgs(args: *mut BaselineAssembler) {}

pub unsafe fn CheckSettingDoesntClobber(target: crate::src::codegen::x64::register_x64::Register) {}

pub unsafe fn CheckSettingDoesntClobber_Register_T_T_T_189<Args0: Copy, Args1: Copy, Args2: Copy>(
    target: crate::src::codegen::x64::register_x64::Register,
    args: Args0,
    args_3: Args1,
    args_4: Args2,
) {
}

pub unsafe fn CheckSettingDoesntClobber_Register_T_T_189<Args0: Copy, Args1: Copy>(
    target: crate::src::codegen::x64::register_x64::Register,
    args: Args0,
    args_3: Args1,
) {
}

pub unsafe fn CheckSettingDoesntClobber_Register_T_189<Args0: Copy>(
    target: crate::src::codegen::x64::register_x64::Register,
    args: Args0,
) {
}

pub unsafe fn CheckSettingDoesntClobber_Register_T_T_T_T_T_189<
    Args0: Copy,
    Args1: Copy,
    Args2: Copy,
    Args3: Copy,
    Args4: Copy,
>(
    target: crate::src::codegen::x64::register_x64::Register,
    args: Args0,
    args_3: Args1,
    args_4: Args2,
    args_5: Args3,
    args_6: Args4,
) {
}

pub unsafe fn CheckSettingDoesntClobber_Register_T_T_T_T_189<Args0: Copy, Args1: Copy, Args2: Copy, Args3: Copy>(
    target: crate::src::codegen::x64::register_x64::Register,
    args: Args0,
    args_3: Args1,
    args_4: Args2,
    args_5: Args3,
) {
}

pub unsafe fn CheckSettingDoesntClobber_Register_u32_1adf(
    target: crate::src::codegen::x64::register_x64::Register,
    args: crate::src::codegen::x64::register_x64::Register,
    args_3: u32,
    args_4: Register,
    args_5: Tagged_TaggedIndex,
    args_6: RootIndex,
    args_7: RegisterList,
) {
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct detail_ArgumentSettingHelper_b735d<Descriptor, const ArgIndex: i32, Args0, Args1, Args2> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<(Descriptor, Args0, Args1, Args2)>,
}

pub type ArgumentSettingHelper_95c9 = detail_ArgumentSettingHelper_b735d<
    ArrayDestructureDescriptor,
    0,
    crate::src::codegen::x64::register_x64::Register,
    i32,
    crate::src::codegen::x64::register_x64::Register,
>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct detail_ArgumentSettingHelper_48959<Descriptor, const ArgIndex: i32, Args0, Args1> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<(Descriptor, Args0, Args1)>,
}

pub type ArgumentSettingHelper_c21b = detail_ArgumentSettingHelper_48959<
    ArrayDestructureDescriptor,
    1,
    i32,
    crate::src::codegen::x64::register_x64::Register,
>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct detail_ArgumentSettingHelper_cdebb<Descriptor, const ArgIndex: i32, Args0> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<(Descriptor, Args0)>,
}

pub type ArgumentSettingHelper_6b14 =
    detail_ArgumentSettingHelper_cdebb<ArrayDestructureDescriptor, 2, crate::src::codegen::x64::register_x64::Register>;

pub type ArgumentSettingHelper_2850 = detail_ArgumentSettingHelper_48959<BaselineLeaveFrameDescriptor, 0, i32, i32>;

pub type ArgumentSettingHelper_6add = detail_ArgumentSettingHelper_cdebb<BaselineLeaveFrameDescriptor, 1, i32>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct detail_ArgumentSettingHelper_dd5b7<Descriptor, const ArgIndex: i32, Args0, Args1, Args2, Args3, Args4, Args5>
{
    pub _empty: u8,
    pub _of: std::marker::PhantomData<(Descriptor, Args0, Args1, Args2, Args3, Args4, Args5)>,
}

pub type ArgumentSettingHelper_54c6 = detail_ArgumentSettingHelper_dd5b7<
    BaselineOutOfLinePrologueDescriptor,
    0,
    crate::src::codegen::x64::register_x64::Register,
    crate::src::codegen::x64::register_x64::Register,
    crate::src::codegen::x64::register_x64::Register,
    i32,
    crate::src::codegen::x64::register_x64::Register,
    Handle<BytecodeArray>,
>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct detail_ArgumentSettingHelper_c7361<Descriptor, const ArgIndex: i32, Args0, Args1, Args2, Args3, Args4> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<(Descriptor, Args0, Args1, Args2, Args3, Args4)>,
}

pub type ArgumentSettingHelper_34a1 = detail_ArgumentSettingHelper_c7361<
    BaselineOutOfLinePrologueDescriptor,
    1,
    crate::src::codegen::x64::register_x64::Register,
    crate::src::codegen::x64::register_x64::Register,
    i32,
    crate::src::codegen::x64::register_x64::Register,
    Handle<BytecodeArray>,
>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct detail_ArgumentSettingHelper_533f9<Descriptor, const ArgIndex: i32, Args0, Args1, Args2, Args3> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<(Descriptor, Args0, Args1, Args2, Args3)>,
}

pub type ArgumentSettingHelper_2f08 = detail_ArgumentSettingHelper_533f9<
    BaselineOutOfLinePrologueDescriptor,
    2,
    crate::src::codegen::x64::register_x64::Register,
    i32,
    crate::src::codegen::x64::register_x64::Register,
    Handle<BytecodeArray>,
>;

pub type ArgumentSettingHelper_2dec = detail_ArgumentSettingHelper_b735d<
    BaselineOutOfLinePrologueDescriptor,
    3,
    i32,
    crate::src::codegen::x64::register_x64::Register,
    Handle<BytecodeArray>,
>;

pub type ArgumentSettingHelper_77ab = detail_ArgumentSettingHelper_48959<
    BaselineOutOfLinePrologueDescriptor,
    4,
    crate::src::codegen::x64::register_x64::Register,
    Handle<BytecodeArray>,
>;

pub type ArgumentSettingHelper_812b =
    detail_ArgumentSettingHelper_cdebb<BaselineOutOfLinePrologueDescriptor, 5, Handle<BytecodeArray>>;

pub type ArgumentSettingHelper_87b4 = detail_ArgumentSettingHelper_b735d<
    BinaryOp_BaselineDescriptor,
    0,
    Register,
    crate::src::codegen::x64::register_x64::Register,
    u32,
>;

pub type ArgumentSettingHelper_ba36 = detail_ArgumentSettingHelper_48959<
    BinaryOp_BaselineDescriptor,
    1,
    crate::src::codegen::x64::register_x64::Register,
    u32,
>;

pub type ArgumentSettingHelper_00c5 = detail_ArgumentSettingHelper_cdebb<BinaryOp_BaselineDescriptor, 2, u32>;

pub type ArgumentSettingHelper_1fe9 = detail_ArgumentSettingHelper_b735d<
    BinaryOp_WithEmbeddedFeedbackOffsetDescriptor,
    0,
    crate::src::codegen::x64::register_x64::Register,
    Tagged_Smi,
    i32,
>;

pub type ArgumentSettingHelper_8b12 = detail_ArgumentSettingHelper_b735d<
    BinaryOp_WithEmbeddedFeedbackOffsetDescriptor,
    0,
    Register,
    crate::src::codegen::x64::register_x64::Register,
    i32,
>;

pub type ArgumentSettingHelper_b318 = detail_ArgumentSettingHelper_48959<
    BinaryOp_WithEmbeddedFeedbackOffsetDescriptor,
    1,
    crate::src::codegen::x64::register_x64::Register,
    i32,
>;

pub type ArgumentSettingHelper_fa3f =
    detail_ArgumentSettingHelper_48959<BinaryOp_WithEmbeddedFeedbackOffsetDescriptor, 1, Tagged_Smi, i32>;

pub type ArgumentSettingHelper_fa92 =
    detail_ArgumentSettingHelper_cdebb<BinaryOp_WithEmbeddedFeedbackOffsetDescriptor, 2, i32>;

pub type ArgumentSettingHelper_9ed3 = detail_ArgumentSettingHelper_533f9<
    CallTrampolineDescriptor,
    0,
    crate::src::codegen::x64::register_x64::Register,
    u32,
    RootIndex,
    RegisterList,
>;

pub type ArgumentSettingHelper_24c6 =
    detail_ArgumentSettingHelper_b735d<CallTrampolineDescriptor, 1, u32, RootIndex, RegisterList>;

pub type ArgumentSettingHelper_9818 = detail_ArgumentSettingHelper_dd5b7<
    CallTrampoline_BaselineDescriptor,
    0,
    Register,
    u32,
    u32,
    RootIndex,
    Register,
    Register,
>;

pub type ArgumentSettingHelper_dfdb =
    detail_ArgumentSettingHelper_c7361<CallTrampoline_BaselineDescriptor, 0, Register, u32, u32, RootIndex, Register>;

pub type ArgumentSettingHelper_2471 = detail_ArgumentSettingHelper_c7361<
    CallTrampoline_BaselineDescriptor,
    0,
    Register,
    u32,
    u32,
    RootIndex,
    RegisterList,
>;

pub type ArgumentSettingHelper_c6c5 =
    detail_ArgumentSettingHelper_533f9<CallTrampoline_BaselineDescriptor, 0, Register, u32, u32, RootIndex>;

pub type ArgumentSettingHelper_9d0b = detail_ArgumentSettingHelper_dd5b7<
    CallTrampoline_BaselineDescriptor,
    0,
    Register,
    u32,
    u32,
    Register,
    Register,
    Register,
>;

pub type ArgumentSettingHelper_2e92 =
    detail_ArgumentSettingHelper_c7361<CallTrampoline_BaselineDescriptor, 0, Register, u32, u32, Register, Register>;

pub type ArgumentSettingHelper_6716 =
    detail_ArgumentSettingHelper_533f9<CallTrampoline_BaselineDescriptor, 0, Register, u32, u32, Register>;

pub type ArgumentSettingHelper_7b60 =
    detail_ArgumentSettingHelper_533f9<CallTrampoline_BaselineDescriptor, 0, Register, u32, u32, RegisterList>;

pub type ArgumentSettingHelper_3df2 =
    detail_ArgumentSettingHelper_c7361<CallTrampoline_BaselineDescriptor, 1, u32, u32, RootIndex, Register, Register>;

pub type ArgumentSettingHelper_65a6 =
    detail_ArgumentSettingHelper_533f9<CallTrampoline_BaselineDescriptor, 1, u32, u32, RootIndex, Register>;

pub type ArgumentSettingHelper_832d =
    detail_ArgumentSettingHelper_533f9<CallTrampoline_BaselineDescriptor, 1, u32, u32, RootIndex, RegisterList>;

pub type ArgumentSettingHelper_0a27 =
    detail_ArgumentSettingHelper_b735d<CallTrampoline_BaselineDescriptor, 1, u32, u32, RootIndex>;

pub type ArgumentSettingHelper_061b =
    detail_ArgumentSettingHelper_c7361<CallTrampoline_BaselineDescriptor, 1, u32, u32, Register, Register, Register>;

pub type ArgumentSettingHelper_84b9 =
    detail_ArgumentSettingHelper_533f9<CallTrampoline_BaselineDescriptor, 1, u32, u32, Register, Register>;

pub type ArgumentSettingHelper_fa37 =
    detail_ArgumentSettingHelper_b735d<CallTrampoline_BaselineDescriptor, 1, u32, u32, Register>;

pub type ArgumentSettingHelper_613f =
    detail_ArgumentSettingHelper_b735d<CallTrampoline_BaselineDescriptor, 1, u32, u32, RegisterList>;

pub type ArgumentSettingHelper_e3da =
    detail_ArgumentSettingHelper_533f9<CallTrampoline_BaselineDescriptor, 2, u32, RootIndex, Register, Register>;

pub type ArgumentSettingHelper_0477 =
    detail_ArgumentSettingHelper_b735d<CallTrampoline_BaselineDescriptor, 2, u32, RootIndex, Register>;

pub type ArgumentSettingHelper_184f =
    detail_ArgumentSettingHelper_b735d<CallTrampoline_BaselineDescriptor, 2, u32, RootIndex, RegisterList>;

pub type ArgumentSettingHelper_8331 =
    detail_ArgumentSettingHelper_48959<CallTrampoline_BaselineDescriptor, 2, u32, RootIndex>;

pub type ArgumentSettingHelper_06b6 =
    detail_ArgumentSettingHelper_533f9<CallTrampoline_BaselineDescriptor, 2, u32, Register, Register, Register>;

pub type ArgumentSettingHelper_d272 =
    detail_ArgumentSettingHelper_b735d<CallTrampoline_BaselineDescriptor, 2, u32, Register, Register>;

pub type ArgumentSettingHelper_97d6 =
    detail_ArgumentSettingHelper_48959<CallTrampoline_BaselineDescriptor, 2, u32, Register>;

pub type ArgumentSettingHelper_b16b =
    detail_ArgumentSettingHelper_48959<CallTrampoline_BaselineDescriptor, 2, u32, RegisterList>;

pub type ArgumentSettingHelper_e5ef = detail_ArgumentSettingHelper_c7361<
    CallTrampoline_Baseline_CompactDescriptor,
    0,
    Register,
    u32,
    RootIndex,
    Register,
    Register,
>;

pub type ArgumentSettingHelper_ae64 = detail_ArgumentSettingHelper_533f9<
    CallTrampoline_Baseline_CompactDescriptor,
    0,
    Register,
    u32,
    RootIndex,
    Register,
>;

pub type ArgumentSettingHelper_009d = detail_ArgumentSettingHelper_533f9<
    CallTrampoline_Baseline_CompactDescriptor,
    0,
    Register,
    u32,
    RootIndex,
    RegisterList,
>;

pub type ArgumentSettingHelper_5493 =
    detail_ArgumentSettingHelper_b735d<CallTrampoline_Baseline_CompactDescriptor, 0, Register, u32, RootIndex>;

pub type ArgumentSettingHelper_8e6b = detail_ArgumentSettingHelper_c7361<
    CallTrampoline_Baseline_CompactDescriptor,
    0,
    Register,
    u32,
    Register,
    Register,
    Register,
>;

pub type ArgumentSettingHelper_db74 =
    detail_ArgumentSettingHelper_533f9<CallTrampoline_Baseline_CompactDescriptor, 0, Register, u32, Register, Register>;

pub type ArgumentSettingHelper_bff7 =
    detail_ArgumentSettingHelper_b735d<CallTrampoline_Baseline_CompactDescriptor, 0, Register, u32, Register>;

pub type ArgumentSettingHelper_5e31 =
    detail_ArgumentSettingHelper_b735d<CallTrampoline_Baseline_CompactDescriptor, 0, Register, u32, RegisterList>;

pub type ArgumentSettingHelper_4c66 = detail_ArgumentSettingHelper_533f9<
    CallTrampoline_Baseline_CompactDescriptor,
    1,
    u32,
    RootIndex,
    Register,
    Register,
>;

pub type ArgumentSettingHelper_a1ef =
    detail_ArgumentSettingHelper_b735d<CallTrampoline_Baseline_CompactDescriptor, 1, u32, RootIndex, Register>;

pub type ArgumentSettingHelper_4316 =
    detail_ArgumentSettingHelper_b735d<CallTrampoline_Baseline_CompactDescriptor, 1, u32, RootIndex, RegisterList>;

pub type ArgumentSettingHelper_1e3a =
    detail_ArgumentSettingHelper_48959<CallTrampoline_Baseline_CompactDescriptor, 1, u32, RootIndex>;

pub type ArgumentSettingHelper_e570 =
    detail_ArgumentSettingHelper_533f9<CallTrampoline_Baseline_CompactDescriptor, 1, u32, Register, Register, Register>;

pub type ArgumentSettingHelper_da2a =
    detail_ArgumentSettingHelper_b735d<CallTrampoline_Baseline_CompactDescriptor, 1, u32, Register, Register>;

pub type ArgumentSettingHelper_4997 =
    detail_ArgumentSettingHelper_48959<CallTrampoline_Baseline_CompactDescriptor, 1, u32, Register>;

pub type ArgumentSettingHelper_bd68 =
    detail_ArgumentSettingHelper_48959<CallTrampoline_Baseline_CompactDescriptor, 1, u32, RegisterList>;

pub type ArgumentSettingHelper_c252 = detail_ArgumentSettingHelper_c7361<
    CallWithSpread_BaselineDescriptor,
    0,
    Register,
    u32,
    Register,
    u32,
    RegisterList,
>;

pub type ArgumentSettingHelper_97c8 =
    detail_ArgumentSettingHelper_533f9<CallWithSpread_BaselineDescriptor, 1, u32, Register, u32, RegisterList>;

pub type ArgumentSettingHelper_4ca2 =
    detail_ArgumentSettingHelper_b735d<CallWithSpread_BaselineDescriptor, 2, Register, u32, RegisterList>;

pub type ArgumentSettingHelper_4ef8 =
    detail_ArgumentSettingHelper_48959<CallWithSpread_BaselineDescriptor, 3, u32, RegisterList>;

pub type ArgumentSettingHelper_9699 =
    detail_ArgumentSettingHelper_b735d<CloneObjectBaselineDescriptor, 0, Register, Tagged_Smi, Tagged_TaggedIndex>;

pub type ArgumentSettingHelper_7955 =
    detail_ArgumentSettingHelper_48959<CloneObjectBaselineDescriptor, 1, Tagged_Smi, Tagged_TaggedIndex>;

pub type ArgumentSettingHelper_20bf =
    detail_ArgumentSettingHelper_cdebb<CloneObjectBaselineDescriptor, 2, Tagged_TaggedIndex>;

pub type ArgumentSettingHelper_5a78 = detail_ArgumentSettingHelper_b735d<
    Compare_BaselineDescriptor,
    0,
    Register,
    crate::src::codegen::x64::register_x64::Register,
    u32,
>;

pub type ArgumentSettingHelper_a30a = detail_ArgumentSettingHelper_48959<
    Compare_BaselineDescriptor,
    1,
    crate::src::codegen::x64::register_x64::Register,
    u32,
>;

pub type ArgumentSettingHelper_feb6 = detail_ArgumentSettingHelper_cdebb<Compare_BaselineDescriptor, 2, u32>;

pub type ArgumentSettingHelper_9af4 = detail_ArgumentSettingHelper_b735d<
    Compare_WithEmbeddedFeedbackOffsetDescriptor,
    0,
    Register,
    crate::src::codegen::x64::register_x64::Register,
    i32,
>;

pub type ArgumentSettingHelper_bdca = detail_ArgumentSettingHelper_48959<
    Compare_WithEmbeddedFeedbackOffsetDescriptor,
    1,
    crate::src::codegen::x64::register_x64::Register,
    i32,
>;

pub type ArgumentSettingHelper_9e3d =
    detail_ArgumentSettingHelper_cdebb<Compare_WithEmbeddedFeedbackOffsetDescriptor, 2, i32>;

pub type ArgumentSettingHelper_931c = detail_ArgumentSettingHelper_b735d<
    ConstructForwardAllArgs_BaselineDescriptor,
    0,
    Register,
    crate::src::codegen::x64::register_x64::Register,
    Tagged_TaggedIndex,
>;

pub type ArgumentSettingHelper_ad74 = detail_ArgumentSettingHelper_48959<
    ConstructForwardAllArgs_BaselineDescriptor,
    1,
    crate::src::codegen::x64::register_x64::Register,
    Tagged_TaggedIndex,
>;

pub type ArgumentSettingHelper_c70b =
    detail_ArgumentSettingHelper_cdebb<ConstructForwardAllArgs_BaselineDescriptor, 2, Tagged_TaggedIndex>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArgumentSettingHelper_79fc {
    pub _empty: u8,
}

pub type ArgumentSettingHelper_b41f = detail_ArgumentSettingHelper_dd5b7<
    ConstructWithSpread_BaselineDescriptor,
    1,
    crate::src::codegen::x64::register_x64::Register,
    u32,
    Register,
    Tagged_TaggedIndex,
    RootIndex,
    RegisterList,
>;

pub type ArgumentSettingHelper_5912 = detail_ArgumentSettingHelper_c7361<
    ConstructWithSpread_BaselineDescriptor,
    2,
    u32,
    Register,
    Tagged_TaggedIndex,
    RootIndex,
    RegisterList,
>;

pub type ArgumentSettingHelper_066d = detail_ArgumentSettingHelper_533f9<
    ConstructWithSpread_BaselineDescriptor,
    3,
    Register,
    Tagged_TaggedIndex,
    RootIndex,
    RegisterList,
>;

pub type ArgumentSettingHelper_422b = detail_ArgumentSettingHelper_b735d<
    ConstructWithSpread_BaselineDescriptor,
    4,
    Tagged_TaggedIndex,
    RootIndex,
    RegisterList,
>;

pub type ArgumentSettingHelper_3511 = detail_ArgumentSettingHelper_dd5b7<
    Construct_BaselineDescriptor,
    0,
    Register,
    crate::src::codegen::x64::register_x64::Register,
    u32,
    u32,
    RootIndex,
    RegisterList,
>;

pub type ArgumentSettingHelper_1b30 = detail_ArgumentSettingHelper_c7361<
    Construct_BaselineDescriptor,
    1,
    crate::src::codegen::x64::register_x64::Register,
    u32,
    u32,
    RootIndex,
    RegisterList,
>;

pub type ArgumentSettingHelper_10dd =
    detail_ArgumentSettingHelper_533f9<Construct_BaselineDescriptor, 2, u32, u32, RootIndex, RegisterList>;

pub type ArgumentSettingHelper_fc4d =
    detail_ArgumentSettingHelper_b735d<Construct_BaselineDescriptor, 3, u32, RootIndex, RegisterList>;

pub type ArgumentSettingHelper_3ab3 = detail_ArgumentSettingHelper_b735d<
    CopyDataPropertiesWithExcludedPropertiesOnStackDescriptor,
    0,
    Register,
    i32,
    crate::src::codegen::x64::register_x64::Register,
>;

pub type ArgumentSettingHelper_4141 = detail_ArgumentSettingHelper_48959<
    CopyDataPropertiesWithExcludedPropertiesOnStackDescriptor,
    1,
    i32,
    crate::src::codegen::x64::register_x64::Register,
>;

pub type ArgumentSettingHelper_e0bc = detail_ArgumentSettingHelper_cdebb<
    CopyDataPropertiesWithExcludedPropertiesOnStackDescriptor,
    2,
    crate::src::codegen::x64::register_x64::Register,
>;

pub type ArgumentSettingHelper_8895 = detail_ArgumentSettingHelper_533f9<
    CreateArrayFromSlowBoilerplateDescriptor,
    0,
    Operand,
    Tagged_TaggedIndex,
    Handle<HeapObject>,
    Tagged_Smi,
>;

pub type ArgumentSettingHelper_e878 = detail_ArgumentSettingHelper_b735d<
    CreateArrayFromSlowBoilerplateDescriptor,
    1,
    Tagged_TaggedIndex,
    Handle<HeapObject>,
    Tagged_Smi,
>;

pub type ArgumentSettingHelper_d346 =
    detail_ArgumentSettingHelper_48959<CreateArrayFromSlowBoilerplateDescriptor, 2, Handle<HeapObject>, Tagged_Smi>;

pub type ArgumentSettingHelper_4553 =
    detail_ArgumentSettingHelper_cdebb<CreateArrayFromSlowBoilerplateDescriptor, 3, Tagged_Smi>;

pub type ArgumentSettingHelper_74bc =
    detail_ArgumentSettingHelper_cdebb<CreateAsyncFromSyncIteratorBaselineDescriptor, 0, Register>;

pub type ArgumentSettingHelper_b379 =
    detail_ArgumentSettingHelper_48959<CreateEmptyArrayLiteralDescriptor, 0, Operand, Tagged_TaggedIndex>;

pub type ArgumentSettingHelper_577b =
    detail_ArgumentSettingHelper_cdebb<CreateEmptyArrayLiteralDescriptor, 1, Tagged_TaggedIndex>;

pub type ArgumentSettingHelper_bbb7 =
    detail_ArgumentSettingHelper_48959<CreateIterResultObjectDescriptor, 0, Register, RootIndex>;

pub type ArgumentSettingHelper_df8e =
    detail_ArgumentSettingHelper_cdebb<CreateIterResultObjectDescriptor, 1, RootIndex>;

pub type ArgumentSettingHelper_5d1b = detail_ArgumentSettingHelper_533f9<
    CreateObjectFromSlowBoilerplateDescriptor,
    0,
    Operand,
    Tagged_TaggedIndex,
    Handle<ObjectBoilerplateDescription>,
    Tagged_Smi,
>;

pub type ArgumentSettingHelper_c125 = detail_ArgumentSettingHelper_b735d<
    CreateObjectFromSlowBoilerplateDescriptor,
    1,
    Tagged_TaggedIndex,
    Handle<ObjectBoilerplateDescription>,
    Tagged_Smi,
>;

pub type ArgumentSettingHelper_dc86 = detail_ArgumentSettingHelper_48959<
    CreateObjectFromSlowBoilerplateDescriptor,
    2,
    Handle<ObjectBoilerplateDescription>,
    Tagged_Smi,
>;

pub type ArgumentSettingHelper_71f7 =
    detail_ArgumentSettingHelper_cdebb<CreateObjectFromSlowBoilerplateDescriptor, 3, Tagged_Smi>;

pub type ArgumentSettingHelper_3b73 = detail_ArgumentSettingHelper_533f9<
    CreateRegExpLiteralDescriptor,
    0,
    Operand,
    Tagged_TaggedIndex,
    Handle<HeapObject>,
    Tagged_Smi,
>;

pub type ArgumentSettingHelper_a8c6 = detail_ArgumentSettingHelper_b735d<
    CreateRegExpLiteralDescriptor,
    1,
    Tagged_TaggedIndex,
    Handle<HeapObject>,
    Tagged_Smi,
>;

pub type ArgumentSettingHelper_1858 =
    detail_ArgumentSettingHelper_48959<CreateRegExpLiteralDescriptor, 2, Handle<HeapObject>, Tagged_Smi>;

pub type ArgumentSettingHelper_e8ce = detail_ArgumentSettingHelper_cdebb<CreateRegExpLiteralDescriptor, 3, Tagged_Smi>;

pub type ArgumentSettingHelper_dac8 = detail_ArgumentSettingHelper_533f9<
    CreateShallowArrayLiteralDescriptor,
    0,
    Operand,
    Tagged_TaggedIndex,
    Handle<HeapObject>,
    Tagged_Smi,
>;

pub type ArgumentSettingHelper_eac9 = detail_ArgumentSettingHelper_b735d<
    CreateShallowArrayLiteralDescriptor,
    1,
    Tagged_TaggedIndex,
    Handle<HeapObject>,
    Tagged_Smi,
>;

pub type ArgumentSettingHelper_48b4 =
    detail_ArgumentSettingHelper_48959<CreateShallowArrayLiteralDescriptor, 2, Handle<HeapObject>, Tagged_Smi>;

pub type ArgumentSettingHelper_5644 =
    detail_ArgumentSettingHelper_cdebb<CreateShallowArrayLiteralDescriptor, 3, Tagged_Smi>;

pub type ArgumentSettingHelper_3b78 = detail_ArgumentSettingHelper_533f9<
    CreateShallowObjectLiteralDescriptor,
    0,
    Operand,
    Tagged_TaggedIndex,
    Handle<ObjectBoilerplateDescription>,
    Tagged_Smi,
>;

pub type ArgumentSettingHelper_3254 = detail_ArgumentSettingHelper_b735d<
    CreateShallowObjectLiteralDescriptor,
    1,
    Tagged_TaggedIndex,
    Handle<ObjectBoilerplateDescription>,
    Tagged_Smi,
>;

pub type ArgumentSettingHelper_2e45 = detail_ArgumentSettingHelper_48959<
    CreateShallowObjectLiteralDescriptor,
    2,
    Handle<ObjectBoilerplateDescription>,
    Tagged_Smi,
>;

pub type ArgumentSettingHelper_6640 =
    detail_ArgumentSettingHelper_cdebb<CreateShallowObjectLiteralDescriptor, 3, Tagged_Smi>;

pub type ArgumentSettingHelper_68ea = detail_ArgumentSettingHelper_c7361<
    DefineKeyedOwnBaselineDescriptor,
    0,
    Register,
    Register,
    crate::src::codegen::x64::register_x64::Register,
    Tagged_Smi,
    Tagged_TaggedIndex,
>;

pub type ArgumentSettingHelper_ff1a = detail_ArgumentSettingHelper_533f9<
    DefineKeyedOwnBaselineDescriptor,
    1,
    Register,
    crate::src::codegen::x64::register_x64::Register,
    Tagged_Smi,
    Tagged_TaggedIndex,
>;

pub type ArgumentSettingHelper_5ea3 = detail_ArgumentSettingHelper_b735d<
    DefineKeyedOwnBaselineDescriptor,
    2,
    crate::src::codegen::x64::register_x64::Register,
    Tagged_Smi,
    Tagged_TaggedIndex,
>;

pub type ArgumentSettingHelper_4044 =
    detail_ArgumentSettingHelper_48959<DefineKeyedOwnBaselineDescriptor, 3, Tagged_Smi, Tagged_TaggedIndex>;

pub type ArgumentSettingHelper_896a =
    detail_ArgumentSettingHelper_cdebb<DefineKeyedOwnBaselineDescriptor, 4, Tagged_TaggedIndex>;

pub type ArgumentSettingHelper_8668 = detail_ArgumentSettingHelper_b735d<
    DeletePropertyDescriptor,
    0,
    Register,
    crate::src::codegen::x64::register_x64::Register,
    Tagged_Smi,
>;

pub type ArgumentSettingHelper_3581 = detail_ArgumentSettingHelper_48959<
    DeletePropertyDescriptor,
    1,
    crate::src::codegen::x64::register_x64::Register,
    Tagged_Smi,
>;

pub type ArgumentSettingHelper_cda6 = detail_ArgumentSettingHelper_cdebb<DeletePropertyDescriptor, 2, Tagged_Smi>;

pub type ArgumentSettingHelper_82f4 = detail_ArgumentSettingHelper_c7361<
    EnumeratedKeyedLoadBaselineDescriptor,
    0,
    Register,
    crate::src::codegen::x64::register_x64::Register,
    Register,
    Register,
    Tagged_TaggedIndex,
>;

pub type ArgumentSettingHelper_fe43 = detail_ArgumentSettingHelper_533f9<
    EnumeratedKeyedLoadBaselineDescriptor,
    1,
    crate::src::codegen::x64::register_x64::Register,
    Register,
    Register,
    Tagged_TaggedIndex,
>;

pub type ArgumentSettingHelper_8ce4 = detail_ArgumentSettingHelper_b735d<
    EnumeratedKeyedLoadBaselineDescriptor,
    2,
    Register,
    Register,
    Tagged_TaggedIndex,
>;

pub type ArgumentSettingHelper_c4af =
    detail_ArgumentSettingHelper_48959<EnumeratedKeyedLoadBaselineDescriptor, 3, Register, Tagged_TaggedIndex>;

pub type ArgumentSettingHelper_bb57 =
    detail_ArgumentSettingHelper_cdebb<EnumeratedKeyedLoadBaselineDescriptor, 4, Tagged_TaggedIndex>;

pub type ArgumentSettingHelper_fe85 = detail_ArgumentSettingHelper_48959<
    FastNewClosureBaselineDescriptor,
    0,
    Handle<SharedFunctionInfo>,
    crate::src::codegen::x64::register_x64::Register,
>;

pub type ArgumentSettingHelper_27ee = detail_ArgumentSettingHelper_cdebb<
    FastNewClosureBaselineDescriptor,
    1,
    crate::src::codegen::x64::register_x64::Register,
>;

pub type ArgumentSettingHelper_819b =
    detail_ArgumentSettingHelper_48959<FastNewFunctionContextEvalDescriptor, 0, Handle<ScopeInfo>, u32>;

pub type ArgumentSettingHelper_ef49 = detail_ArgumentSettingHelper_cdebb<FastNewFunctionContextEvalDescriptor, 1, u32>;

pub type ArgumentSettingHelper_7950 =
    detail_ArgumentSettingHelper_48959<FastNewFunctionContextFunctionDescriptor, 0, Handle<ScopeInfo>, u32>;

pub type ArgumentSettingHelper_1dd0 =
    detail_ArgumentSettingHelper_cdebb<FastNewFunctionContextFunctionDescriptor, 1, u32>;

pub type ArgumentSettingHelper_c9bc =
    detail_ArgumentSettingHelper_48959<FastNewFunctionContextFunctionWithCellsDescriptor, 0, Handle<ScopeInfo>, u32>;

pub type ArgumentSettingHelper_a172 =
    detail_ArgumentSettingHelper_cdebb<FastNewFunctionContextFunctionWithCellsDescriptor, 1, u32>;

pub type ArgumentSettingHelper_fa64 = detail_ArgumentSettingHelper_cdebb<FastNewRestArgumentsDescriptor, 0, Operand>;

pub type ArgumentSettingHelper_a0f4 = detail_ArgumentSettingHelper_cdebb<FastNewSloppyArgumentsDescriptor, 0, Operand>;

pub type ArgumentSettingHelper_d54f = detail_ArgumentSettingHelper_cdebb<FastNewStrictArgumentsDescriptor, 0, Operand>;

pub type ArgumentSettingHelper_562d =
    detail_ArgumentSettingHelper_48959<FindNonDefaultConstructorOrConstructDescriptor, 0, Register, Register>;

pub type ArgumentSettingHelper_91ed =
    detail_ArgumentSettingHelper_cdebb<FindNonDefaultConstructorOrConstructDescriptor, 1, Register>;

pub type ArgumentSettingHelper_c1df = detail_ArgumentSettingHelper_cdebb<ForInEnumerateDescriptor, 0, Register>;

pub type ArgumentSettingHelper_9661 =
    detail_ArgumentSettingHelper_dd5b7<ForInNextDescriptor, 0, u32, Register, Register, Register, Register, Operand>;

pub type ArgumentSettingHelper_ea35 =
    detail_ArgumentSettingHelper_c7361<ForInNextDescriptor, 1, Register, Register, Register, Register, Operand>;

pub type ArgumentSettingHelper_58d9 =
    detail_ArgumentSettingHelper_533f9<ForInNextDescriptor, 2, Register, Register, Register, Operand>;

pub type ArgumentSettingHelper_456a =
    detail_ArgumentSettingHelper_b735d<ForInNextDescriptor, 3, Register, Register, Operand>;

pub type ArgumentSettingHelper_7aa0 = detail_ArgumentSettingHelper_48959<ForInNextDescriptor, 4, Register, Operand>;

pub type ArgumentSettingHelper_4265 = detail_ArgumentSettingHelper_b735d<
    ForInPrepareDescriptor,
    0,
    crate::src::codegen::x64::register_x64::Register,
    Tagged_TaggedIndex,
    Operand,
>;

pub type ArgumentSettingHelper_3c1b =
    detail_ArgumentSettingHelper_48959<ForInPrepareDescriptor, 1, Tagged_TaggedIndex, Operand>;

pub type ArgumentSettingHelper_71f5 = detail_ArgumentSettingHelper_cdebb<ForInPrepareDescriptor, 2, Operand>;

pub type ArgumentSettingHelper_ba38 = detail_ArgumentSettingHelper_b735d<
    ForOfNextBaselineDescriptor,
    0,
    crate::src::codegen::x64::register_x64::Register,
    crate::src::codegen::x64::register_x64::Register,
    Tagged_Smi,
>;

pub type ArgumentSettingHelper_abf7 = detail_ArgumentSettingHelper_48959<
    ForOfNextBaselineDescriptor,
    1,
    crate::src::codegen::x64::register_x64::Register,
    Tagged_Smi,
>;

pub type ArgumentSettingHelper_5221 = detail_ArgumentSettingHelper_cdebb<ForOfNextBaselineDescriptor, 2, Tagged_Smi>;

pub type ArgumentSettingHelper_fa53 = detail_ArgumentSettingHelper_b735d<
    GetIteratorBaselineDescriptor,
    0,
    Register,
    Tagged_TaggedIndex,
    Tagged_TaggedIndex,
>;

pub type ArgumentSettingHelper_6f04 =
    detail_ArgumentSettingHelper_48959<GetIteratorBaselineDescriptor, 1, Tagged_TaggedIndex, Tagged_TaggedIndex>;

pub type ArgumentSettingHelper_627e =
    detail_ArgumentSettingHelper_cdebb<GetIteratorBaselineDescriptor, 2, Tagged_TaggedIndex>;

pub type ArgumentSettingHelper_0571 = detail_ArgumentSettingHelper_533f9<
    GetTemplateObjectDescriptor,
    0,
    Handle<SharedFunctionInfo>,
    Handle<HeapObject>,
    u32,
    Operand,
>;

pub type ArgumentSettingHelper_51a0 =
    detail_ArgumentSettingHelper_b735d<GetTemplateObjectDescriptor, 1, Handle<HeapObject>, u32, Operand>;

pub type ArgumentSettingHelper_d5a8 = detail_ArgumentSettingHelper_48959<GetTemplateObjectDescriptor, 2, u32, Operand>;

pub type ArgumentSettingHelper_7fd8 = detail_ArgumentSettingHelper_cdebb<GetTemplateObjectDescriptor, 3, Operand>;

pub type ArgumentSettingHelper_fc26 =
    detail_ArgumentSettingHelper_48959<IncBlockCounterDescriptor, 0, Operand, Tagged_Smi>;

pub type ArgumentSettingHelper_4c0f = detail_ArgumentSettingHelper_cdebb<IncBlockCounterDescriptor, 1, Tagged_Smi>;

pub type ArgumentSettingHelper_1069 = detail_ArgumentSettingHelper_cdebb<
    IterableToListWithSymbolLookupDescriptor,
    0,
    crate::src::codegen::x64::register_x64::Register,
>;

pub type ArgumentSettingHelper_7232 = detail_ArgumentSettingHelper_b735d<
    KeyedHasICBaselineDescriptor,
    0,
    crate::src::codegen::x64::register_x64::Register,
    Register,
    Tagged_TaggedIndex,
>;

pub type ArgumentSettingHelper_e521 =
    detail_ArgumentSettingHelper_48959<KeyedHasICBaselineDescriptor, 1, Register, Tagged_TaggedIndex>;

pub type ArgumentSettingHelper_bf6b =
    detail_ArgumentSettingHelper_cdebb<KeyedHasICBaselineDescriptor, 2, Tagged_TaggedIndex>;

pub type ArgumentSettingHelper_ec43 = detail_ArgumentSettingHelper_b735d<
    KeyedLoadBaselineDescriptor,
    0,
    Register,
    crate::src::codegen::x64::register_x64::Register,
    Tagged_TaggedIndex,
>;

pub type ArgumentSettingHelper_cdec = detail_ArgumentSettingHelper_48959<
    KeyedLoadBaselineDescriptor,
    1,
    crate::src::codegen::x64::register_x64::Register,
    Tagged_TaggedIndex,
>;

pub type ArgumentSettingHelper_dbcd =
    detail_ArgumentSettingHelper_cdebb<KeyedLoadBaselineDescriptor, 2, Tagged_TaggedIndex>;

pub type ArgumentSettingHelper_04fe =
    detail_ArgumentSettingHelper_b735d<LoadBaselineDescriptor, 0, Register, Handle<Name>, Tagged_TaggedIndex>;

pub type ArgumentSettingHelper_ef54 =
    detail_ArgumentSettingHelper_48959<LoadBaselineDescriptor, 1, Handle<Name>, Tagged_TaggedIndex>;

pub type ArgumentSettingHelper_279a = detail_ArgumentSettingHelper_cdebb<LoadBaselineDescriptor, 2, Tagged_TaggedIndex>;

pub type ArgumentSettingHelper_49f4 = detail_ArgumentSettingHelper_b735d<
    LoadFromContextCellDescriptor,
    0,
    crate::src::codegen::x64::register_x64::Register,
    crate::src::codegen::x64::register_x64::Register,
    Tagged_Smi,
>;

pub type ArgumentSettingHelper_418c = detail_ArgumentSettingHelper_48959<
    LoadFromContextCellDescriptor,
    1,
    crate::src::codegen::x64::register_x64::Register,
    Tagged_Smi,
>;

pub type ArgumentSettingHelper_14f0 = detail_ArgumentSettingHelper_cdebb<LoadFromContextCellDescriptor, 2, Tagged_Smi>;

pub type ArgumentSettingHelper_403b =
    detail_ArgumentSettingHelper_48959<LoadGlobalBaselineDescriptor, 0, Handle<Name>, Tagged_TaggedIndex>;

pub type ArgumentSettingHelper_cc46 =
    detail_ArgumentSettingHelper_cdebb<LoadGlobalBaselineDescriptor, 1, Tagged_TaggedIndex>;

pub type ArgumentSettingHelper_a048 = detail_ArgumentSettingHelper_533f9<
    LoadWithReceiverBaselineDescriptor,
    0,
    Register,
    crate::src::codegen::x64::register_x64::Register,
    Handle<Name>,
    Tagged_TaggedIndex,
>;

pub type ArgumentSettingHelper_e656 = detail_ArgumentSettingHelper_b735d<
    LoadWithReceiverBaselineDescriptor,
    1,
    crate::src::codegen::x64::register_x64::Register,
    Handle<Name>,
    Tagged_TaggedIndex,
>;

pub type ArgumentSettingHelper_ac20 =
    detail_ArgumentSettingHelper_48959<LoadWithReceiverBaselineDescriptor, 2, Handle<Name>, Tagged_TaggedIndex>;

pub type ArgumentSettingHelper_7659 =
    detail_ArgumentSettingHelper_cdebb<LoadWithReceiverBaselineDescriptor, 3, Tagged_TaggedIndex>;

pub type ArgumentSettingHelper_19ac = detail_ArgumentSettingHelper_b735d<
    LookupBaselineDescriptor,
    0,
    Handle<Name>,
    Tagged_TaggedIndex,
    Tagged_TaggedIndex,
>;

pub type ArgumentSettingHelper_a8e5 =
    detail_ArgumentSettingHelper_48959<LookupBaselineDescriptor, 1, Tagged_TaggedIndex, Tagged_TaggedIndex>;

pub type ArgumentSettingHelper_a1bf =
    detail_ArgumentSettingHelper_cdebb<LookupBaselineDescriptor, 2, Tagged_TaggedIndex>;

pub type ArgumentSettingHelper_63fb = detail_ArgumentSettingHelper_48959<
    OnStackReplacementDescriptor,
    0,
    crate::src::codegen::x64::register_x64::Register,
    crate::src::codegen::x64::register_x64::Register,
>;

pub type ArgumentSettingHelper_288a = detail_ArgumentSettingHelper_cdebb<
    OnStackReplacementDescriptor,
    1,
    crate::src::codegen::x64::register_x64::Register,
>;

pub type ArgumentSettingHelper_0235 = detail_ArgumentSettingHelper_48959<
    ResumeGeneratorBaselineDescriptor,
    0,
    crate::src::codegen::x64::register_x64::Register,
    i32,
>;

pub type ArgumentSettingHelper_156c = detail_ArgumentSettingHelper_cdebb<ResumeGeneratorBaselineDescriptor, 1, i32>;

pub type ArgumentSettingHelper_5cc3 = detail_ArgumentSettingHelper_533f9<
    StoreBaselineDescriptor,
    0,
    Register,
    Handle<Name>,
    crate::src::codegen::x64::register_x64::Register,
    Tagged_TaggedIndex,
>;

pub type ArgumentSettingHelper_40fc = detail_ArgumentSettingHelper_533f9<
    StoreBaselineDescriptor,
    0,
    Register,
    crate::src::codegen::x64::register_x64::Register,
    crate::src::codegen::x64::register_x64::Register,
    Tagged_TaggedIndex,
>;

pub type ArgumentSettingHelper_19a2 = detail_ArgumentSettingHelper_533f9<
    StoreBaselineDescriptor,
    0,
    Register,
    Register,
    crate::src::codegen::x64::register_x64::Register,
    Tagged_TaggedIndex,
>;

pub type ArgumentSettingHelper_2cfd = detail_ArgumentSettingHelper_b735d<
    StoreBaselineDescriptor,
    1,
    Handle<Name>,
    crate::src::codegen::x64::register_x64::Register,
    Tagged_TaggedIndex,
>;

pub type ArgumentSettingHelper_0749 = detail_ArgumentSettingHelper_b735d<
    StoreBaselineDescriptor,
    1,
    crate::src::codegen::x64::register_x64::Register,
    crate::src::codegen::x64::register_x64::Register,
    Tagged_TaggedIndex,
>;

pub type ArgumentSettingHelper_75a9 = detail_ArgumentSettingHelper_b735d<
    StoreBaselineDescriptor,
    1,
    Register,
    crate::src::codegen::x64::register_x64::Register,
    Tagged_TaggedIndex,
>;

pub type ArgumentSettingHelper_49d9 = detail_ArgumentSettingHelper_48959<
    StoreBaselineDescriptor,
    2,
    crate::src::codegen::x64::register_x64::Register,
    Tagged_TaggedIndex,
>;

pub type ArgumentSettingHelper_2dcd =
    detail_ArgumentSettingHelper_cdebb<StoreBaselineDescriptor, 3, Tagged_TaggedIndex>;

pub type ArgumentSettingHelper_15a0 = detail_ArgumentSettingHelper_533f9<
    StoreContextElementBaselineDescriptor,
    0,
    crate::src::codegen::x64::register_x64::Register,
    crate::src::codegen::x64::register_x64::Register,
    Tagged_Smi,
    Tagged_TaggedIndex,
>;

pub type ArgumentSettingHelper_f8b2 = detail_ArgumentSettingHelper_b735d<
    StoreContextElementBaselineDescriptor,
    1,
    crate::src::codegen::x64::register_x64::Register,
    Tagged_Smi,
    Tagged_TaggedIndex,
>;

pub type ArgumentSettingHelper_1af8 =
    detail_ArgumentSettingHelper_48959<StoreContextElementBaselineDescriptor, 2, Tagged_Smi, Tagged_TaggedIndex>;

pub type ArgumentSettingHelper_bb3d =
    detail_ArgumentSettingHelper_cdebb<StoreContextElementBaselineDescriptor, 3, Tagged_TaggedIndex>;

pub type ArgumentSettingHelper_b78e = detail_ArgumentSettingHelper_48959<
    StoreCurrentContextElementBaselineDescriptor,
    0,
    crate::src::codegen::x64::register_x64::Register,
    Tagged_Smi,
>;

pub type ArgumentSettingHelper_eddb =
    detail_ArgumentSettingHelper_cdebb<StoreCurrentContextElementBaselineDescriptor, 1, Tagged_Smi>;

pub type ArgumentSettingHelper_2731 = detail_ArgumentSettingHelper_b735d<
    StoreGlobalBaselineDescriptor,
    0,
    Handle<Name>,
    crate::src::codegen::x64::register_x64::Register,
    Tagged_TaggedIndex,
>;

pub type ArgumentSettingHelper_7174 = detail_ArgumentSettingHelper_48959<
    StoreGlobalBaselineDescriptor,
    1,
    crate::src::codegen::x64::register_x64::Register,
    Tagged_TaggedIndex,
>;

pub type ArgumentSettingHelper_03b4 =
    detail_ArgumentSettingHelper_cdebb<StoreGlobalBaselineDescriptor, 2, Tagged_TaggedIndex>;

pub type ArgumentSettingHelper_378e = detail_ArgumentSettingHelper_533f9<
    SuspendGeneratorBaselineDescriptor,
    0,
    crate::src::codegen::x64::register_x64::Register,
    i32,
    i32,
    i32,
>;

pub type ArgumentSettingHelper_bf3e =
    detail_ArgumentSettingHelper_b735d<SuspendGeneratorBaselineDescriptor, 1, i32, i32, i32>;

pub type ArgumentSettingHelper_10ca =
    detail_ArgumentSettingHelper_48959<SuspendGeneratorBaselineDescriptor, 2, i32, i32>;

pub type ArgumentSettingHelper_1e60 = detail_ArgumentSettingHelper_cdebb<SuspendGeneratorBaselineDescriptor, 3, i32>;

pub type ArgumentSettingHelper_ToBooleanDescriptor_0_1_Register =
    detail_ArgumentSettingHelper_cdebb<ToBooleanDescriptor, 0, crate::src::codegen::x64::register_x64::Register>;

pub type ArgumentSettingHelper_6ad6 = detail_ArgumentSettingHelper_cdebb<
    ToBooleanForBaselineJumpDescriptor,
    0,
    crate::src::codegen::x64::register_x64::Register,
>;

pub type ArgumentSettingHelper_ToNameDescriptor_0_1_Register =
    detail_ArgumentSettingHelper_cdebb<ToNameDescriptor, 0, crate::src::codegen::x64::register_x64::Register>;

pub type ArgumentSettingHelper_ToObjectDescriptor_0_1_Register =
    detail_ArgumentSettingHelper_cdebb<ToObjectDescriptor, 0, crate::src::codegen::x64::register_x64::Register>;

pub type ArgumentSettingHelper_ToStringDescriptor_0_1_Register =
    detail_ArgumentSettingHelper_cdebb<ToStringDescriptor, 0, crate::src::codegen::x64::register_x64::Register>;

pub type ArgumentSettingHelper_b47f = detail_ArgumentSettingHelper_48959<
    TypeConversion_BaselineDescriptor,
    0,
    crate::src::codegen::x64::register_x64::Register,
    u32,
>;

pub type ArgumentSettingHelper_96d1 = detail_ArgumentSettingHelper_cdebb<TypeConversion_BaselineDescriptor, 1, u32>;

pub type ArgumentSettingHelper_3734 = detail_ArgumentSettingHelper_48959<
    UnaryOp_BaselineDescriptor,
    0,
    crate::src::codegen::x64::register_x64::Register,
    u32,
>;

pub type ArgumentSettingHelper_5010 = detail_ArgumentSettingHelper_cdebb<UnaryOp_BaselineDescriptor, 1, u32>;

pub type ArgumentSettingHelper_8ec1 = detail_ArgumentSettingHelper_48959<
    UnaryOp_WithEmbeddedFeedbackOffsetDescriptor,
    0,
    crate::src::codegen::x64::register_x64::Register,
    i32,
>;

pub type ArgumentSettingHelper_4fb9 =
    detail_ArgumentSettingHelper_cdebb<UnaryOp_WithEmbeddedFeedbackOffsetDescriptor, 1, i32>;

impl ArgumentSettingHelper_95c9 {
    #[inline]
    pub unsafe fn detail_Set_BaselineAssembler_ptr_Register_i32_Register_70592(
        masm: *mut BaselineAssembler,
        arg: crate::src::codegen::x64::register_x64::Register,
        args: i32,
        args_4: crate::src::codegen::x64::register_x64::Register,
    ) {
        let target =
            StaticCallInterfaceDescriptor::<ArrayDestructureDescriptor>::internal_GetRegisterParameter_i32_ac0f9(0);
        CheckSettingDoesntClobber_Register_T_T_189::<i32, crate::src::codegen::x64::register_x64::Register>(
            target, args, args_4,
        );
        BaselineAssembler::baseline_Move_Register_Register_d40a7(masm, target, arg);
        ArgumentSettingHelper_c21b::detail_Set_BaselineAssembler_ptr_i32_Register_d91e0(masm, args, args_4);
    }
}

impl ArgumentSettingHelper_c21b {
    #[inline]
    pub unsafe fn detail_Set_BaselineAssembler_ptr_i32_Register_d91e0(
        masm: *mut BaselineAssembler,
        arg: i32,
        args: crate::src::codegen::x64::register_x64::Register,
    ) {
        let target =
            StaticCallInterfaceDescriptor::<ArrayDestructureDescriptor>::internal_GetRegisterParameter_i32_ac0f9(1);
        CheckSettingDoesntClobber_Register_T_189::<crate::src::codegen::x64::register_x64::Register>(target, args);
        BaselineAssembler::Move(masm, target, arg);
        ArgumentSettingHelper_6b14::detail_Set_BaselineAssembler_ptr_Register_f451d(masm, args);
    }
}

impl<Descriptor: Copy, const ArgIndex: i32>
    detail_ArgumentSettingHelper_cdebb<Descriptor, ArgIndex, crate::src::codegen::x64::register_x64::Register>
{
    #[inline]
    pub unsafe fn detail_Set_BaselineAssembler_ptr_Register_f451d(
        masm: *mut BaselineAssembler,
        arg: crate::src::codegen::x64::register_x64::Register,
    ) {
        let target = StaticCallInterfaceDescriptor::<Descriptor>::internal_GetRegisterParameter_i32_ac0f9(ArgIndex);
        CheckSettingDoesntClobber(target);
        BaselineAssembler::baseline_Move_Register_Register_d40a7(masm, target, arg);
    }
}

impl ArgumentSettingHelper_2850 {
    #[inline]
    pub unsafe fn detail_Set_BaselineAssembler_ptr_i32_i32_76be1(masm: *mut BaselineAssembler, arg: i32, args: i32) {
        let target =
            StaticCallInterfaceDescriptor::<BaselineLeaveFrameDescriptor>::internal_GetRegisterParameter_i32_98864(0);
        CheckSettingDoesntClobber_Register_T_189::<i32>(target, args);
        BaselineAssembler::Move(masm, target, arg);
        ArgumentSettingHelper_6add::detail_Set_BaselineAssembler_ptr_i32_b2d78(masm, args);
    }
}

impl ArgumentSettingHelper_6add {
    #[inline]
    pub unsafe fn detail_Set_BaselineAssembler_ptr_i32_b2d78(masm: *mut BaselineAssembler, arg: i32) {
        let target =
            StaticCallInterfaceDescriptor::<BaselineLeaveFrameDescriptor>::internal_GetRegisterParameter_i32_98864(1);
        CheckSettingDoesntClobber(target);
        BaselineAssembler::Move(masm, target, arg);
    }
}

impl ArgumentSettingHelper_54c6 {
    #[inline]
    pub unsafe fn Set_BaselineAssembler_ptr_Register_Register_Registe(
        masm: *mut BaselineAssembler,
        arg: crate::src::codegen::x64::register_x64::Register,
        args: crate::src::codegen::x64::register_x64::Register,
        args_4: crate::src::codegen::x64::register_x64::Register,
        args_5: i32,
        args_6: crate::src::codegen::x64::register_x64::Register,
        args_7: Handle<BytecodeArray>,
    ) {
        let target = StaticCallInterfaceDescriptor::<BaselineOutOfLinePrologueDescriptor>::internal_GetRegisterParameter_i32_d37c7(0);
        CheckSettingDoesntClobber_Register_T_T_T_T_T_189::<
            crate::src::codegen::x64::register_x64::Register,
            crate::src::codegen::x64::register_x64::Register,
            i32,
            crate::src::codegen::x64::register_x64::Register,
            Handle<BytecodeArray>,
        >(target, args, args_4, args_5, args_6, args_7);
        BaselineAssembler::baseline_Move_Register_Register_d40a7(masm, target, arg);
        ArgumentSettingHelper_34a1::Set_BaselineAssembler_ptr_Register_Register_i32_Reg(
            masm, args, args_4, args_5, args_6, args_7,
        );
    }
}

impl ArgumentSettingHelper_34a1 {
    #[inline]
    pub unsafe fn Set_BaselineAssembler_ptr_Register_Register_i32_Reg(
        masm: *mut BaselineAssembler,
        arg: crate::src::codegen::x64::register_x64::Register,
        args: crate::src::codegen::x64::register_x64::Register,
        args_4: i32,
        args_5: crate::src::codegen::x64::register_x64::Register,
        args_6: Handle<BytecodeArray>,
    ) {
        let target = StaticCallInterfaceDescriptor::<BaselineOutOfLinePrologueDescriptor>::internal_GetRegisterParameter_i32_d37c7(1);
        CheckSettingDoesntClobber_Register_T_T_T_T_189::<
            crate::src::codegen::x64::register_x64::Register,
            i32,
            crate::src::codegen::x64::register_x64::Register,
            Handle<BytecodeArray>,
        >(target, args, args_4, args_5, args_6);
        BaselineAssembler::baseline_Move_Register_Register_d40a7(masm, target, arg);
        ArgumentSettingHelper_2f08::Set_BaselineAssembler_ptr_Register_i32_Register_Han(
            masm, args, args_4, args_5, args_6,
        );
    }
}

impl ArgumentSettingHelper_2f08 {
    #[inline]
    pub unsafe fn Set_BaselineAssembler_ptr_Register_i32_Register_Han(
        masm: *mut BaselineAssembler,
        arg: crate::src::codegen::x64::register_x64::Register,
        args: i32,
        args_4: crate::src::codegen::x64::register_x64::Register,
        args_5: Handle<BytecodeArray>,
    ) {
        let target = StaticCallInterfaceDescriptor::<BaselineOutOfLinePrologueDescriptor>::internal_GetRegisterParameter_i32_d37c7(2);
        CheckSettingDoesntClobber_Register_T_T_T_189::<
            i32,
            crate::src::codegen::x64::register_x64::Register,
            Handle<BytecodeArray>,
        >(target, args, args_4, args_5);
        BaselineAssembler::baseline_Move_Register_Register_d40a7(masm, target, arg);
        ArgumentSettingHelper_2dec::Set_BaselineAssembler_ptr_i32_Register_Handle_Bytec(masm, args, args_4, args_5);
    }
}

impl ArgumentSettingHelper_2dec {
    #[inline]
    pub unsafe fn Set_BaselineAssembler_ptr_i32_Register_Handle_Bytec(
        masm: *mut BaselineAssembler,
        arg: i32,
        args: crate::src::codegen::x64::register_x64::Register,
        args_4: Handle<BytecodeArray>,
    ) {
        let target = StaticCallInterfaceDescriptor::<BaselineOutOfLinePrologueDescriptor>::internal_GetRegisterParameter_i32_d37c7(3);
        CheckSettingDoesntClobber_Register_T_T_189::<
            crate::src::codegen::x64::register_x64::Register,
            Handle<BytecodeArray>,
        >(target, args, args_4);
        BaselineAssembler::Move(masm, target, arg);
        ArgumentSettingHelper_77ab::Set_BaselineAssembler_ptr_Register_Handle_BytecodeA(masm, args, args_4);
    }
}

impl ArgumentSettingHelper_77ab {
    #[inline]
    pub unsafe fn Set_BaselineAssembler_ptr_Register_Handle_BytecodeA(
        masm: *mut BaselineAssembler,
        arg: crate::src::codegen::x64::register_x64::Register,
        args: Handle<BytecodeArray>,
    ) {
        let target = StaticCallInterfaceDescriptor::<BaselineOutOfLinePrologueDescriptor>::internal_GetRegisterParameter_i32_d37c7(4);
        CheckSettingDoesntClobber_Register_T_189::<Handle<BytecodeArray>>(target, args);
        BaselineAssembler::baseline_Move_Register_Register_d40a7(masm, target, arg);
        ArgumentSettingHelper_812b::Set_Handle_BytecodeArray(masm, args);
    }
}

impl ArgumentSettingHelper_812b {
    #[inline]
    pub unsafe fn Set_Handle_BytecodeArray(masm: *mut BaselineAssembler, arg: Handle<BytecodeArray>) {
        let target = StaticCallInterfaceDescriptor::<BaselineOutOfLinePrologueDescriptor>::internal_GetRegisterParameter_i32_d37c7(5);
        CheckSettingDoesntClobber(target);
        BaselineAssembler::Move_Handle_HeapObject(masm, target, Handle::<HeapObject>::new_T_172::<BytecodeArray>(arg));
    }
}

impl ArgumentSettingHelper_87b4 {
    #[inline]
    pub unsafe fn detail_Set_BaselineAssembler_ptr_Register_Register_u32_98171(
        masm: *mut BaselineAssembler,
        arg: Register,
        args: crate::src::codegen::x64::register_x64::Register,
        args_4: u32,
    ) {
        let target =
            StaticCallInterfaceDescriptor::<BinaryOp_BaselineDescriptor>::internal_GetRegisterParameter_i32_01a03(0);
        CheckSettingDoesntClobber_Register_T_T_189::<crate::src::codegen::x64::register_x64::Register, u32>(
            target, args, args_4,
        );
        BaselineAssembler::baseline_Move_Register_Register_46cee(masm, target, arg);
        ArgumentSettingHelper_ba36::detail_Set_BaselineAssembler_ptr_Register_u32_78b45(masm, args, args_4);
    }
}

impl ArgumentSettingHelper_ba36 {
    #[inline]
    pub unsafe fn detail_Set_BaselineAssembler_ptr_Register_u32_78b45(
        masm: *mut BaselineAssembler,
        arg: crate::src::codegen::x64::register_x64::Register,
        args: u32,
    ) {
        let target =
            StaticCallInterfaceDescriptor::<BinaryOp_BaselineDescriptor>::internal_GetRegisterParameter_i32_01a03(1);
        CheckSettingDoesntClobber_Register_T_189::<u32>(target, args);
        BaselineAssembler::baseline_Move_Register_Register_d40a7(masm, target, arg);
        ArgumentSettingHelper_00c5::detail_Set_BaselineAssembler_ptr_u32_3ccd1(masm, args);
    }
}

impl ArgumentSettingHelper_00c5 {
    #[inline]
    pub unsafe fn detail_Set_BaselineAssembler_ptr_u32_3ccd1(masm: *mut BaselineAssembler, arg: u32) {
        let target =
            StaticCallInterfaceDescriptor::<BinaryOp_BaselineDescriptor>::internal_GetRegisterParameter_i32_01a03(2);
        CheckSettingDoesntClobber(target);
        BaselineAssembler::Move(masm, target, arg as i32);
    }
}

impl ArgumentSettingHelper_1fe9 {
    #[inline]
    pub unsafe fn Set_BaselineAssembler_ptr_Register_Tagged_Smi_i32(
        masm: *mut BaselineAssembler,
        arg: crate::src::codegen::x64::register_x64::Register,
        args: Tagged_Smi,
        args_4: i32,
    ) {
        let target = StaticCallInterfaceDescriptor::<BinaryOp_WithEmbeddedFeedbackOffsetDescriptor>::internal_GetRegisterParameter_i32_88315(0);
        CheckSettingDoesntClobber_Register_T_T_189::<Tagged_Smi, i32>(target, args, args_4);
        BaselineAssembler::baseline_Move_Register_Register_d40a7(masm, target, arg);
        ArgumentSettingHelper_fa3f::Set_BaselineAssembler_ptr_Tagged_Smi_i32(masm, args, args_4);
    }
}

impl ArgumentSettingHelper_8b12 {
    #[inline]
    pub unsafe fn detail_Set_BaselineAssembler_ptr_Register_Register_i32_0eab1(
        masm: *mut BaselineAssembler,
        arg: Register,
        args: crate::src::codegen::x64::register_x64::Register,
        args_4: i32,
    ) {
        let target = StaticCallInterfaceDescriptor::<BinaryOp_WithEmbeddedFeedbackOffsetDescriptor>::internal_GetRegisterParameter_i32_88315(0);
        CheckSettingDoesntClobber_Register_T_T_189::<crate::src::codegen::x64::register_x64::Register, i32>(
            target, args, args_4,
        );
        BaselineAssembler::baseline_Move_Register_Register_46cee(masm, target, arg);
        ArgumentSettingHelper_b318::detail_Set_BaselineAssembler_ptr_Register_i32_91a50(masm, args, args_4);
    }
}

impl ArgumentSettingHelper_b318 {
    #[inline]
    pub unsafe fn detail_Set_BaselineAssembler_ptr_Register_i32_91a50(
        masm: *mut BaselineAssembler,
        arg: crate::src::codegen::x64::register_x64::Register,
        args: i32,
    ) {
        let target = StaticCallInterfaceDescriptor::<BinaryOp_WithEmbeddedFeedbackOffsetDescriptor>::internal_GetRegisterParameter_i32_88315(1);
        CheckSettingDoesntClobber_Register_T_189::<i32>(target, args);
        BaselineAssembler::baseline_Move_Register_Register_d40a7(masm, target, arg);
        ArgumentSettingHelper_fa92::detail_Set_BaselineAssembler_ptr_i32_d73d0(masm, args);
    }
}

impl ArgumentSettingHelper_fa3f {
    #[inline]
    pub unsafe fn Set_BaselineAssembler_ptr_Tagged_Smi_i32(masm: *mut BaselineAssembler, arg: Tagged_Smi, args: i32) {
        let target = StaticCallInterfaceDescriptor::<BinaryOp_WithEmbeddedFeedbackOffsetDescriptor>::internal_GetRegisterParameter_i32_88315(1);
        CheckSettingDoesntClobber_Register_T_189::<i32>(target, args);
        BaselineAssembler::Move_Tagged_Smi(masm, target, arg);
        ArgumentSettingHelper_fa92::detail_Set_BaselineAssembler_ptr_i32_d73d0(masm, args);
    }
}

impl ArgumentSettingHelper_fa92 {
    #[inline]
    pub unsafe fn detail_Set_BaselineAssembler_ptr_i32_d73d0(masm: *mut BaselineAssembler, arg: i32) {
        let target = StaticCallInterfaceDescriptor::<BinaryOp_WithEmbeddedFeedbackOffsetDescriptor>::internal_GetRegisterParameter_i32_88315(2);
        CheckSettingDoesntClobber(target);
        BaselineAssembler::Move(masm, target, arg);
    }
}

impl ArgumentSettingHelper_9ed3 {
    #[inline]
    pub unsafe fn detail_Set_BaselineAssembler_ptr_Register_u32_RootIndex_Re_7362d(
        masm: *mut BaselineAssembler,
        arg: crate::src::codegen::x64::register_x64::Register,
        args: u32,
        args_4: RootIndex,
        args_5: RegisterList,
    ) {
        let target =
            StaticCallInterfaceDescriptor::<CallTrampolineDescriptor>::internal_GetRegisterParameter_i32_7db55(0);
        CheckSettingDoesntClobber_Register_T_T_T_189::<u32, RootIndex, RegisterList>(target, args, args_4, args_5);
        BaselineAssembler::baseline_Move_Register_Register_d40a7(masm, target, arg);
        ArgumentSettingHelper_24c6::detail_Set_BaselineAssembler_ptr_u32_RootIndex_RegisterLis_a7cbd(
            masm, args, args_4, args_5,
        );
    }
}

impl ArgumentSettingHelper_24c6 {
    #[inline]
    pub unsafe fn detail_Set_BaselineAssembler_ptr_u32_RootIndex_RegisterLis_a7cbd(
        masm: *mut BaselineAssembler,
        arg: u32,
        args: RootIndex,
        args_4: RegisterList,
    ) {
        let target =
            StaticCallInterfaceDescriptor::<CallTrampolineDescriptor>::internal_GetRegisterParameter_i32_7db55(1);
        CheckSettingDoesntClobber_Register_T_T_189::<RootIndex, RegisterList>(target, args, args_4);
        BaselineAssembler::Move(masm, target, arg as i32);
        ArgumentSettingHelper_43d1::Set_BaselineAssembler_ptr_RootIndex_RegisterList::<
            { CallTrampolineDescriptor::kStackArgumentOrder },
        >(masm, args, args_4);
    }
}

impl ArgumentSettingHelper_9818 {
    #[inline]
    pub unsafe fn Set_RootIndex(
        masm: *mut BaselineAssembler,
        arg: Register,
        args: u32,
        args_4: u32,
        args_5: RootIndex,
        args_6: Register,
        args_7: Register,
    ) {
        let target =
            StaticCallInterfaceDescriptor::<CallTrampoline_BaselineDescriptor>::internal_GetRegisterParameter_i32_ac0f9(
                0,
            );
        CheckSettingDoesntClobber_Register_T_T_T_T_T_189::<u32, u32, RootIndex, Register, Register>(
            target, args, args_4, args_5, args_6, args_7,
        );
        BaselineAssembler::baseline_Move_Register_Register_46cee(masm, target, arg);
        ArgumentSettingHelper_3df2::Set_BaselineAssembler_ptr_u32_u32_RootIndex_Registe(
            masm, args, args_4, args_5, args_6, args_7,
        );
    }
}

impl ArgumentSettingHelper_dfdb {
    #[inline]
    pub unsafe fn detail_Set_BaselineAssembler_ptr_Register_u32_u32_RootInde_6ff42(
        masm: *mut BaselineAssembler,
        arg: Register,
        args: u32,
        args_4: u32,
        args_5: RootIndex,
        args_6: Register,
    ) {
        let target =
            StaticCallInterfaceDescriptor::<CallTrampoline_BaselineDescriptor>::internal_GetRegisterParameter_i32_ac0f9(
                0,
            );
        CheckSettingDoesntClobber_Register_T_T_T_T_189::<u32, u32, RootIndex, Register>(
            target, args, args_4, args_5, args_6,
        );
        BaselineAssembler::baseline_Move_Register_Register_46cee(masm, target, arg);
        ArgumentSettingHelper_65a6::detail_Set_BaselineAssembler_ptr_u32_u32_RootIndex_Registe_7a254(
            masm, args, args_4, args_5, args_6,
        );
    }
}

impl ArgumentSettingHelper_2471 {
    #[inline]
    pub unsafe fn detail_Set_BaselineAssembler_ptr_Register_u32_u32_RootInde_16bfd(
        masm: *mut BaselineAssembler,
        arg: Register,
        args: u32,
        args_4: u32,
        args_5: RootIndex,
        args_6: RegisterList,
    ) {
        let target =
            StaticCallInterfaceDescriptor::<CallTrampoline_BaselineDescriptor>::internal_GetRegisterParameter_i32_ac0f9(
                0,
            );
        CheckSettingDoesntClobber_Register_T_T_T_T_189::<u32, u32, RootIndex, RegisterList>(
            target, args, args_4, args_5, args_6,
        );
        BaselineAssembler::baseline_Move_Register_Register_46cee(masm, target, arg);
        ArgumentSettingHelper_832d::detail_Set_BaselineAssembler_ptr_u32_u32_RootIndex_Registe_c8e0e(
            masm, args, args_4, args_5, args_6,
        );
    }
}

impl ArgumentSettingHelper_c6c5 {
    #[inline]
    pub unsafe fn Set_BaselineAssembler_ptr_Register_u32_u32_RootInde(
        masm: *mut BaselineAssembler,
        arg: Register,
        args: u32,
        args_4: u32,
        args_5: RootIndex,
    ) {
        let target =
            StaticCallInterfaceDescriptor::<CallTrampoline_BaselineDescriptor>::internal_GetRegisterParameter_i32_ac0f9(
                0,
            );
        CheckSettingDoesntClobber_Register_T_T_T_189::<u32, u32, RootIndex>(target, args, args_4, args_5);
        BaselineAssembler::baseline_Move_Register_Register_46cee(masm, target, arg);
        ArgumentSettingHelper_0a27::Set_BaselineAssembler_ptr_u32_u32_RootIndex(masm, args, args_4, args_5);
    }
}

impl ArgumentSettingHelper_9d0b {
    #[inline]
    pub unsafe fn Set(
        masm: *mut BaselineAssembler,
        arg: Register,
        args: u32,
        args_4: u32,
        args_5: Register,
        args_6: Register,
        args_7: Register,
    ) {
        let target =
            StaticCallInterfaceDescriptor::<CallTrampoline_BaselineDescriptor>::internal_GetRegisterParameter_i32_ac0f9(
                0,
            );
        CheckSettingDoesntClobber_Register_T_T_T_T_T_189::<u32, u32, Register, Register, Register>(
            target, args, args_4, args_5, args_6, args_7,
        );
        BaselineAssembler::baseline_Move_Register_Register_46cee(masm, target, arg);
        ArgumentSettingHelper_061b::Set_BaselineAssembler_ptr_u32_u32_Register_Register(
            masm, args, args_4, args_5, args_6, args_7,
        );
    }
}

impl ArgumentSettingHelper_2e92 {
    #[inline]
    pub unsafe fn Set(
        masm: *mut BaselineAssembler,
        arg: Register,
        args: u32,
        args_4: u32,
        args_5: Register,
        args_6: Register,
    ) {
        let target =
            StaticCallInterfaceDescriptor::<CallTrampoline_BaselineDescriptor>::internal_GetRegisterParameter_i32_ac0f9(
                0,
            );
        CheckSettingDoesntClobber_Register_T_T_T_T_189::<u32, u32, Register, Register>(
            target, args, args_4, args_5, args_6,
        );
        BaselineAssembler::baseline_Move_Register_Register_46cee(masm, target, arg);
        ArgumentSettingHelper_84b9::Set_BaselineAssembler_ptr_u32_u32_Register_Register(
            masm, args, args_4, args_5, args_6,
        );
    }
}

impl ArgumentSettingHelper_6716 {
    #[inline]
    pub unsafe fn detail_Set_BaselineAssembler_ptr_Register_u32_u32_Register_16793(
        masm: *mut BaselineAssembler,
        arg: Register,
        args: u32,
        args_4: u32,
        args_5: Register,
    ) {
        let target =
            StaticCallInterfaceDescriptor::<CallTrampoline_BaselineDescriptor>::internal_GetRegisterParameter_i32_ac0f9(
                0,
            );
        CheckSettingDoesntClobber_Register_T_T_T_189::<u32, u32, Register>(target, args, args_4, args_5);
        BaselineAssembler::baseline_Move_Register_Register_46cee(masm, target, arg);
        ArgumentSettingHelper_fa37::Set_BaselineAssembler_ptr_u32_u32_Register(masm, args, args_4, args_5);
    }
}

impl ArgumentSettingHelper_7b60 {
    #[inline]
    pub unsafe fn detail_Set_BaselineAssembler_ptr_Register_u32_u32_Register_f6c5e(
        masm: *mut BaselineAssembler,
        arg: Register,
        args: u32,
        args_4: u32,
        args_5: RegisterList,
    ) {
        let target =
            StaticCallInterfaceDescriptor::<CallTrampoline_BaselineDescriptor>::internal_GetRegisterParameter_i32_ac0f9(
                0,
            );
        CheckSettingDoesntClobber_Register_T_T_T_189::<u32, u32, RegisterList>(target, args, args_4, args_5);
        BaselineAssembler::baseline_Move_Register_Register_46cee(masm, target, arg);
        ArgumentSettingHelper_613f::Set_BaselineAssembler_ptr_u32_u32_RegisterList(masm, args, args_4, args_5);
    }
}

impl ArgumentSettingHelper_3df2 {
    #[inline]
    pub unsafe fn Set_BaselineAssembler_ptr_u32_u32_RootIndex_Registe(
        masm: *mut BaselineAssembler,
        arg: u32,
        args: u32,
        args_4: RootIndex,
        args_5: Register,
        args_6: Register,
    ) {
        let target =
            StaticCallInterfaceDescriptor::<CallTrampoline_BaselineDescriptor>::internal_GetRegisterParameter_i32_ac0f9(
                1,
            );
        CheckSettingDoesntClobber_Register_T_T_T_T_189::<u32, RootIndex, Register, Register>(
            target, args, args_4, args_5, args_6,
        );
        BaselineAssembler::Move(masm, target, arg as i32);
        ArgumentSettingHelper_e3da::Set_BaselineAssembler_ptr_u32_RootIndex_Register_Re::<
            3,
            { CallTrampoline_BaselineDescriptor::kStackArgumentOrder },
        >(masm, args, args_4, args_5, args_6);
    }
}

impl ArgumentSettingHelper_65a6 {
    #[inline]
    pub unsafe fn detail_Set_BaselineAssembler_ptr_u32_u32_RootIndex_Registe_7a254(
        masm: *mut BaselineAssembler,
        arg: u32,
        args: u32,
        args_4: RootIndex,
        args_5: Register,
    ) {
        let target =
            StaticCallInterfaceDescriptor::<CallTrampoline_BaselineDescriptor>::internal_GetRegisterParameter_i32_ac0f9(
                1,
            );
        CheckSettingDoesntClobber_Register_T_T_T_189::<u32, RootIndex, Register>(target, args, args_4, args_5);
        BaselineAssembler::Move(masm, target, arg as i32);
        ArgumentSettingHelper_0477::Set_BaselineAssembler_ptr_u32_RootIndex_Register::<
            3,
            { CallTrampoline_BaselineDescriptor::kStackArgumentOrder },
        >(masm, args, args_4, args_5);
    }
}

impl ArgumentSettingHelper_832d {
    #[inline]
    pub unsafe fn detail_Set_BaselineAssembler_ptr_u32_u32_RootIndex_Registe_c8e0e(
        masm: *mut BaselineAssembler,
        arg: u32,
        args: u32,
        args_4: RootIndex,
        args_5: RegisterList,
    ) {
        let target =
            StaticCallInterfaceDescriptor::<CallTrampoline_BaselineDescriptor>::internal_GetRegisterParameter_i32_ac0f9(
                1,
            );
        CheckSettingDoesntClobber_Register_T_T_T_189::<u32, RootIndex, RegisterList>(target, args, args_4, args_5);
        BaselineAssembler::Move(masm, target, arg as i32);
        ArgumentSettingHelper_184f::detail_Set_BaselineAssembler_ptr_u32_RootIndex_RegisterLis_6cd1f::<
            3,
            { CallTrampoline_BaselineDescriptor::kStackArgumentOrder },
        >(masm, args, args_4, args_5);
    }
}

impl ArgumentSettingHelper_0a27 {
    #[inline]
    pub unsafe fn Set_BaselineAssembler_ptr_u32_u32_RootIndex(
        masm: *mut BaselineAssembler,
        arg: u32,
        args: u32,
        args_4: RootIndex,
    ) {
        let target =
            StaticCallInterfaceDescriptor::<CallTrampoline_BaselineDescriptor>::internal_GetRegisterParameter_i32_ac0f9(
                1,
            );
        CheckSettingDoesntClobber_Register_T_T_189::<u32, RootIndex>(target, args, args_4);
        BaselineAssembler::Move(masm, target, arg as i32);
        ArgumentSettingHelper_8331::Set_BaselineAssembler_ptr_u32_RootIndex::<
            3,
            { CallTrampoline_BaselineDescriptor::kStackArgumentOrder },
        >(masm, args, args_4);
    }
}

impl ArgumentSettingHelper_061b {
    #[inline]
    pub unsafe fn Set_BaselineAssembler_ptr_u32_u32_Register_Register(
        masm: *mut BaselineAssembler,
        arg: u32,
        args: u32,
        args_4: Register,
        args_5: Register,
        args_6: Register,
    ) {
        let target =
            StaticCallInterfaceDescriptor::<CallTrampoline_BaselineDescriptor>::internal_GetRegisterParameter_i32_ac0f9(
                1,
            );
        CheckSettingDoesntClobber_Register_T_T_T_T_189::<u32, Register, Register, Register>(
            target, args, args_4, args_5, args_6,
        );
        BaselineAssembler::Move(masm, target, arg as i32);
        ArgumentSettingHelper_06b6::Set_BaselineAssembler_ptr_u32_Register_Register_Reg::<
            3,
            { CallTrampoline_BaselineDescriptor::kStackArgumentOrder },
        >(masm, args, args_4, args_5, args_6);
    }
}

impl ArgumentSettingHelper_84b9 {
    #[inline]
    pub unsafe fn Set_BaselineAssembler_ptr_u32_u32_Register_Register(
        masm: *mut BaselineAssembler,
        arg: u32,
        args: u32,
        args_4: Register,
        args_5: Register,
    ) {
        let target =
            StaticCallInterfaceDescriptor::<CallTrampoline_BaselineDescriptor>::internal_GetRegisterParameter_i32_ac0f9(
                1,
            );
        CheckSettingDoesntClobber_Register_T_T_T_189::<u32, Register, Register>(target, args, args_4, args_5);
        BaselineAssembler::Move(masm, target, arg as i32);
        ArgumentSettingHelper_d272::Set_BaselineAssembler_ptr_u32_Register_Register::<
            3,
            { CallTrampoline_BaselineDescriptor::kStackArgumentOrder },
        >(masm, args, args_4, args_5);
    }
}

impl ArgumentSettingHelper_fa37 {
    #[inline]
    pub unsafe fn Set_BaselineAssembler_ptr_u32_u32_Register(
        masm: *mut BaselineAssembler,
        arg: u32,
        args: u32,
        args_4: Register,
    ) {
        let target =
            StaticCallInterfaceDescriptor::<CallTrampoline_BaselineDescriptor>::internal_GetRegisterParameter_i32_ac0f9(
                1,
            );
        CheckSettingDoesntClobber_Register_T_T_189::<u32, Register>(target, args, args_4);
        BaselineAssembler::Move(masm, target, arg as i32);
        ArgumentSettingHelper_97d6::Set_BaselineAssembler_ptr_u32_Register::<
            3,
            { CallTrampoline_BaselineDescriptor::kStackArgumentOrder },
        >(masm, args, args_4);
    }
}

impl ArgumentSettingHelper_613f {
    #[inline]
    pub unsafe fn Set_BaselineAssembler_ptr_u32_u32_RegisterList(
        masm: *mut BaselineAssembler,
        arg: u32,
        args: u32,
        args_4: RegisterList,
    ) {
        let target =
            StaticCallInterfaceDescriptor::<CallTrampoline_BaselineDescriptor>::internal_GetRegisterParameter_i32_ac0f9(
                1,
            );
        CheckSettingDoesntClobber_Register_T_T_189::<u32, RegisterList>(target, args, args_4);
        BaselineAssembler::Move(masm, target, arg as i32);
        ArgumentSettingHelper_b16b::Set_BaselineAssembler_ptr_u32_RegisterList::<
            3,
            { CallTrampoline_BaselineDescriptor::kStackArgumentOrder },
        >(masm, args, args_4);
    }
}

impl<Descriptor: Copy, const ArgIndex: i32>
    detail_ArgumentSettingHelper_533f9<Descriptor, ArgIndex, u32, RootIndex, Register, Register>
{
    #[inline]
    pub unsafe fn Set_BaselineAssembler_ptr_u32_RootIndex_Register_Re<const N: i32, const M: i32>(
        masm: *mut BaselineAssembler,
        arg: u32,
        args: RootIndex,
        args_4: Register,
        args_5: Register,
    ) {
        let target = StaticCallInterfaceDescriptor::<Descriptor>::internal_GetRegisterParameter_i32_ac0f9(ArgIndex);
        CheckSettingDoesntClobber_Register_T_T_T_189::<RootIndex, Register, Register>(target, args, args_4, args_5);
        BaselineAssembler::Move(masm, target, arg as i32);
        detail_ArgumentSettingHelper_529f3::<Descriptor, N, RootIndex>::Set_RootIndex::<M>(masm, args, args_4, args_5);
    }
}

impl<Descriptor: Copy, const ArgIndex: i32>
    detail_ArgumentSettingHelper_b735d<Descriptor, ArgIndex, u32, RootIndex, Register>
{
    #[inline]
    pub unsafe fn Set_BaselineAssembler_ptr_u32_RootIndex_Register<const N: i32, const M: i32>(
        masm: *mut BaselineAssembler,
        arg: u32,
        args: RootIndex,
        args_4: Register,
    ) {
        let target = StaticCallInterfaceDescriptor::<Descriptor>::internal_GetRegisterParameter_i32_ac0f9(ArgIndex);
        CheckSettingDoesntClobber_Register_T_T_189::<RootIndex, Register>(target, args, args_4);
        BaselineAssembler::Move(masm, target, arg as i32);
        detail_ArgumentSettingHelper_73e3d::<Descriptor, N, RootIndex, Register>::Set_BaselineAssembler_ptr_RootIndex_Register::<M>(masm, args, args_4);
    }
}

impl<Descriptor: Copy, const ArgIndex: i32>
    detail_ArgumentSettingHelper_b735d<Descriptor, ArgIndex, u32, RootIndex, RegisterList>
{
    #[inline]
    pub unsafe fn detail_Set_BaselineAssembler_ptr_u32_RootIndex_RegisterLis_6cd1f<const N: i32, const M: i32>(
        masm: *mut BaselineAssembler,
        arg: u32,
        args: RootIndex,
        args_4: RegisterList,
    ) {
        let target = StaticCallInterfaceDescriptor::<Descriptor>::internal_GetRegisterParameter_i32_ac0f9(ArgIndex);
        CheckSettingDoesntClobber_Register_T_T_189::<RootIndex, RegisterList>(target, args, args_4);
        BaselineAssembler::Move(masm, target, arg as i32);
        detail_ArgumentSettingHelper_73e3d::<Descriptor, N, RootIndex, RegisterList>::Set_BaselineAssembler_ptr_RootIndex_RegisterList::<M>(masm, args, args_4);
    }
}

impl<Descriptor: Copy, const ArgIndex: i32> detail_ArgumentSettingHelper_48959<Descriptor, ArgIndex, u32, RootIndex> {
    #[inline]
    pub unsafe fn Set_BaselineAssembler_ptr_u32_RootIndex<const N: i32, const M: i32>(
        masm: *mut BaselineAssembler,
        arg: u32,
        args: RootIndex,
    ) {
        let target = StaticCallInterfaceDescriptor::<Descriptor>::internal_GetRegisterParameter_i32_ac0f9(ArgIndex);
        CheckSettingDoesntClobber_Register_T_189::<RootIndex>(target, args);
        BaselineAssembler::Move(masm, target, arg as i32);
        detail_ArgumentSettingHelper_55ad9::<Descriptor, N, RootIndex>::Set_RootIndex::<M>(masm, args);
    }
}

impl<Descriptor: Copy, const ArgIndex: i32>
    detail_ArgumentSettingHelper_533f9<Descriptor, ArgIndex, u32, Register, Register, Register>
{
    #[inline]
    pub unsafe fn Set_BaselineAssembler_ptr_u32_Register_Register_Reg<const N: i32, const M: i32>(
        masm: *mut BaselineAssembler,
        arg: u32,
        args: Register,
        args_4: Register,
        args_5: Register,
    ) {
        let target = StaticCallInterfaceDescriptor::<Descriptor>::internal_GetRegisterParameter_i32_ac0f9(ArgIndex);
        CheckSettingDoesntClobber_Register_T_T_T_189::<Register, Register, Register>(target, args, args_4, args_5);
        BaselineAssembler::Move(masm, target, arg as i32);
        detail_ArgumentSettingHelper_529f3::<Descriptor, N, Register>::Set::<M>(masm, args, args_4, args_5);
    }
}

impl<Descriptor: Copy, const ArgIndex: i32>
    detail_ArgumentSettingHelper_b735d<Descriptor, ArgIndex, u32, Register, Register>
{
    #[inline]
    pub unsafe fn Set_BaselineAssembler_ptr_u32_Register_Register<const N: i32, const M: i32>(
        masm: *mut BaselineAssembler,
        arg: u32,
        args: Register,
        args_4: Register,
    ) {
        let target = StaticCallInterfaceDescriptor::<Descriptor>::internal_GetRegisterParameter_i32_ac0f9(ArgIndex);
        CheckSettingDoesntClobber_Register_T_T_189::<Register, Register>(target, args, args_4);
        BaselineAssembler::Move(masm, target, arg as i32);
        detail_ArgumentSettingHelper_73e3d::<Descriptor, N, Register, Register>::Set::<M>(masm, args, args_4);
    }
}

impl<Descriptor: Copy, const ArgIndex: i32> detail_ArgumentSettingHelper_48959<Descriptor, ArgIndex, u32, Register> {
    #[inline]
    pub unsafe fn Set_BaselineAssembler_ptr_u32_Register<const N: i32, const M: i32>(
        masm: *mut BaselineAssembler,
        arg: u32,
        args: Register,
    ) {
        let target = StaticCallInterfaceDescriptor::<Descriptor>::internal_GetRegisterParameter_i32_ac0f9(ArgIndex);
        CheckSettingDoesntClobber_Register_T_189::<Register>(target, args);
        BaselineAssembler::Move(masm, target, arg as i32);
        detail_ArgumentSettingHelper_55ad9::<Descriptor, N, Register>::Set_Register::<M>(masm, args);
    }
}

impl<Descriptor: Copy, const ArgIndex: i32>
    detail_ArgumentSettingHelper_48959<Descriptor, ArgIndex, u32, RegisterList>
{
    #[inline]
    pub unsafe fn Set_BaselineAssembler_ptr_u32_RegisterList<const N: i32, const M: i32>(
        masm: *mut BaselineAssembler,
        arg: u32,
        args: RegisterList,
    ) {
        let target = StaticCallInterfaceDescriptor::<Descriptor>::internal_GetRegisterParameter_i32_ac0f9(ArgIndex);
        CheckSettingDoesntClobber_Register_T_189::<RegisterList>(target, args);
        BaselineAssembler::Move(masm, target, arg as i32);
        detail_ArgumentSettingHelper_55ad9::<Descriptor, N, RegisterList>::Set_RegisterList::<M>(masm, args);
    }
}

impl ArgumentSettingHelper_e5ef {
    #[inline]
    pub unsafe fn Set_BaselineAssembler_ptr_Register_u32_RootIndex_Re(
        masm: *mut BaselineAssembler,
        arg: Register,
        args: u32,
        args_4: RootIndex,
        args_5: Register,
        args_6: Register,
    ) {
        let target = StaticCallInterfaceDescriptor::<CallTrampoline_Baseline_CompactDescriptor>::internal_GetRegisterParameter_i32_ac0f9(0);
        CheckSettingDoesntClobber_Register_T_T_T_T_189::<u32, RootIndex, Register, Register>(
            target, args, args_4, args_5, args_6,
        );
        BaselineAssembler::baseline_Move_Register_Register_46cee(masm, target, arg);
        ArgumentSettingHelper_4c66::Set_BaselineAssembler_ptr_u32_RootIndex_Register_Re::<
            2,
            { CallTrampoline_Baseline_CompactDescriptor::kStackArgumentOrder },
        >(masm, args, args_4, args_5, args_6);
    }
}

impl ArgumentSettingHelper_ae64 {
    #[inline]
    pub unsafe fn detail_Set_BaselineAssembler_ptr_Register_u32_RootIndex_Re_391fc(
        masm: *mut BaselineAssembler,
        arg: Register,
        args: u32,
        args_4: RootIndex,
        args_5: Register,
    ) {
        let target = StaticCallInterfaceDescriptor::<CallTrampoline_Baseline_CompactDescriptor>::internal_GetRegisterParameter_i32_ac0f9(0);
        CheckSettingDoesntClobber_Register_T_T_T_189::<u32, RootIndex, Register>(target, args, args_4, args_5);
        BaselineAssembler::baseline_Move_Register_Register_46cee(masm, target, arg);
        ArgumentSettingHelper_a1ef::Set_BaselineAssembler_ptr_u32_RootIndex_Register::<
            2,
            { CallTrampoline_Baseline_CompactDescriptor::kStackArgumentOrder },
        >(masm, args, args_4, args_5);
    }
}

impl ArgumentSettingHelper_009d {
    #[inline]
    pub unsafe fn detail_Set_BaselineAssembler_ptr_Register_u32_RootIndex_Re_cf02f(
        masm: *mut BaselineAssembler,
        arg: Register,
        args: u32,
        args_4: RootIndex,
        args_5: RegisterList,
    ) {
        let target = StaticCallInterfaceDescriptor::<CallTrampoline_Baseline_CompactDescriptor>::internal_GetRegisterParameter_i32_ac0f9(0);
        CheckSettingDoesntClobber_Register_T_T_T_189::<u32, RootIndex, RegisterList>(target, args, args_4, args_5);
        BaselineAssembler::baseline_Move_Register_Register_46cee(masm, target, arg);
        ArgumentSettingHelper_4316::detail_Set_BaselineAssembler_ptr_u32_RootIndex_RegisterLis_6cd1f::<
            2,
            { CallTrampoline_Baseline_CompactDescriptor::kStackArgumentOrder },
        >(masm, args, args_4, args_5);
    }
}

impl ArgumentSettingHelper_5493 {
    #[inline]
    pub unsafe fn Set_BaselineAssembler_ptr_Register_u32_RootIndex(
        masm: *mut BaselineAssembler,
        arg: Register,
        args: u32,
        args_4: RootIndex,
    ) {
        let target = StaticCallInterfaceDescriptor::<CallTrampoline_Baseline_CompactDescriptor>::internal_GetRegisterParameter_i32_ac0f9(0);
        CheckSettingDoesntClobber_Register_T_T_189::<u32, RootIndex>(target, args, args_4);
        BaselineAssembler::baseline_Move_Register_Register_46cee(masm, target, arg);
        ArgumentSettingHelper_1e3a::Set_BaselineAssembler_ptr_u32_RootIndex::<
            2,
            { CallTrampoline_Baseline_CompactDescriptor::kStackArgumentOrder },
        >(masm, args, args_4);
    }
}

impl ArgumentSettingHelper_8e6b {
    #[inline]
    pub unsafe fn Set_BaselineAssembler_ptr_Register_u32_Register_Reg(
        masm: *mut BaselineAssembler,
        arg: Register,
        args: u32,
        args_4: Register,
        args_5: Register,
        args_6: Register,
    ) {
        let target = StaticCallInterfaceDescriptor::<CallTrampoline_Baseline_CompactDescriptor>::internal_GetRegisterParameter_i32_ac0f9(0);
        CheckSettingDoesntClobber_Register_T_T_T_T_189::<u32, Register, Register, Register>(
            target, args, args_4, args_5, args_6,
        );
        BaselineAssembler::baseline_Move_Register_Register_46cee(masm, target, arg);
        ArgumentSettingHelper_e570::Set_BaselineAssembler_ptr_u32_Register_Register_Reg::<
            2,
            { CallTrampoline_Baseline_CompactDescriptor::kStackArgumentOrder },
        >(masm, args, args_4, args_5, args_6);
    }
}

impl ArgumentSettingHelper_db74 {
    #[inline]
    pub unsafe fn Set_BaselineAssembler_ptr_Register_u32_Register_Reg(
        masm: *mut BaselineAssembler,
        arg: Register,
        args: u32,
        args_4: Register,
        args_5: Register,
    ) {
        let target = StaticCallInterfaceDescriptor::<CallTrampoline_Baseline_CompactDescriptor>::internal_GetRegisterParameter_i32_ac0f9(0);
        CheckSettingDoesntClobber_Register_T_T_T_189::<u32, Register, Register>(target, args, args_4, args_5);
        BaselineAssembler::baseline_Move_Register_Register_46cee(masm, target, arg);
        ArgumentSettingHelper_da2a::Set_BaselineAssembler_ptr_u32_Register_Register::<
            2,
            { CallTrampoline_Baseline_CompactDescriptor::kStackArgumentOrder },
        >(masm, args, args_4, args_5);
    }
}

impl ArgumentSettingHelper_bff7 {
    #[inline]
    pub unsafe fn Set_BaselineAssembler_ptr_Register_u32_Register(
        masm: *mut BaselineAssembler,
        arg: Register,
        args: u32,
        args_4: Register,
    ) {
        let target = StaticCallInterfaceDescriptor::<CallTrampoline_Baseline_CompactDescriptor>::internal_GetRegisterParameter_i32_ac0f9(0);
        CheckSettingDoesntClobber_Register_T_T_189::<u32, Register>(target, args, args_4);
        BaselineAssembler::baseline_Move_Register_Register_46cee(masm, target, arg);
        ArgumentSettingHelper_4997::Set_BaselineAssembler_ptr_u32_Register::<
            2,
            { CallTrampoline_Baseline_CompactDescriptor::kStackArgumentOrder },
        >(masm, args, args_4);
    }
}

impl<Descriptor: Copy, const ArgIndex: i32>
    detail_ArgumentSettingHelper_b735d<Descriptor, ArgIndex, Register, u32, RegisterList>
{
    #[inline]
    pub unsafe fn Set_BaselineAssembler_ptr_Register_u32_RegisterList<const N: i32, const M: i32, const K: i32>(
        masm: *mut BaselineAssembler,
        arg: Register,
        args: u32,
        args_4: RegisterList,
    ) {
        let target = StaticCallInterfaceDescriptor::<Descriptor>::internal_GetRegisterParameter_i32_ac0f9(ArgIndex);
        CheckSettingDoesntClobber_Register_T_T_189::<u32, RegisterList>(target, args, args_4);
        BaselineAssembler::baseline_Move_Register_Register_46cee(masm, target, arg);
        detail_ArgumentSettingHelper_48959::<Descriptor, N, u32, RegisterList>::Set_BaselineAssembler_ptr_u32_RegisterList::<M, K>(masm, args, args_4);
    }
}

impl ArgumentSettingHelper_c252 {
    #[inline]
    pub unsafe fn Set_BaselineAssembler_ptr_Register_u32_Register_u32(
        masm: *mut BaselineAssembler,
        arg: Register,
        args: u32,
        args_4: Register,
        args_5: u32,
        args_6: RegisterList,
    ) {
        let target =
            StaticCallInterfaceDescriptor::<CallWithSpread_BaselineDescriptor>::internal_GetRegisterParameter_i32_ac0f9(
                0,
            );
        CheckSettingDoesntClobber_Register_T_T_T_T_189::<u32, Register, u32, RegisterList>(
            target, args, args_4, args_5, args_6,
        );
        BaselineAssembler::baseline_Move_Register_Register_46cee(masm, target, arg);
        ArgumentSettingHelper_97c8::Set_BaselineAssembler_ptr_u32_Register_u32_Register(
            masm, args, args_4, args_5, args_6,
        );
    }
}

impl ArgumentSettingHelper_97c8 {
    #[inline]
    pub unsafe fn Set_BaselineAssembler_ptr_u32_Register_u32_Register(
        masm: *mut BaselineAssembler,
        arg: u32,
        args: Register,
        args_4: u32,
        args_5: RegisterList,
    ) {
        let target =
            StaticCallInterfaceDescriptor::<CallWithSpread_BaselineDescriptor>::internal_GetRegisterParameter_i32_ac0f9(
                1,
            );
        CheckSettingDoesntClobber_Register_T_T_T_189::<Register, u32, RegisterList>(target, args, args_4, args_5);
        BaselineAssembler::Move(masm, target, arg as i32);
        ArgumentSettingHelper_4ca2::Set_BaselineAssembler_ptr_Register_u32_RegisterList::<
            3,
            4,
            { CallWithSpread_BaselineDescriptor::kStackArgumentOrder },
        >(masm, args, args_4, args_5);
    }
}

impl ArgumentSettingHelper_9699 {
    #[inline]
    pub unsafe fn detail_Set_BaselineAssembler_ptr_Register_Tagged_Smi_Tagge_11c93(
        masm: *mut BaselineAssembler,
        arg: Register,
        args: Tagged_Smi,
        args_4: Tagged_TaggedIndex,
    ) {
        let target =
            StaticCallInterfaceDescriptor::<CloneObjectBaselineDescriptor>::internal_GetRegisterParameter_i32_ac0f9(0);
        CheckSettingDoesntClobber_Register_T_T_189::<Tagged_Smi, Tagged_TaggedIndex>(target, args, args_4);
        BaselineAssembler::baseline_Move_Register_Register_46cee(masm, target, arg);
        ArgumentSettingHelper_7955::detail_Set_BaselineAssembler_ptr_Tagged_Smi_Tagged_TaggedI_47ccf::<2>(
            masm, args, args_4,
        );
    }
}

impl<Descriptor: Copy, const ArgIndex: i32>
    detail_ArgumentSettingHelper_48959<Descriptor, ArgIndex, Tagged_Smi, Tagged_TaggedIndex>
{
    #[inline]
    pub unsafe fn detail_Set_BaselineAssembler_ptr_Tagged_Smi_Tagged_TaggedI_47ccf<const N: i32>(
        masm: *mut BaselineAssembler,
        arg: Tagged_Smi,
        args: Tagged_TaggedIndex,
    ) {
        let target = StaticCallInterfaceDescriptor::<Descriptor>::internal_GetRegisterParameter_i32_ac0f9(ArgIndex);
        CheckSettingDoesntClobber_Register_T_189::<Tagged_TaggedIndex>(target, args);
        BaselineAssembler::Move_Tagged_Smi(masm, target, arg);
        detail_ArgumentSettingHelper_cdebb::<Descriptor, N, Tagged_TaggedIndex>::detail_Set_BaselineAssembler_ptr_Tagged_TaggedIndex_ca5b7(masm, args);
    }
}

impl<Descriptor: Copy, const ArgIndex: i32>
    detail_ArgumentSettingHelper_cdebb<Descriptor, ArgIndex, Tagged_TaggedIndex>
{
    #[inline]
    pub unsafe fn detail_Set_BaselineAssembler_ptr_Tagged_TaggedIndex_ca5b7(
        masm: *mut BaselineAssembler,
        arg: Tagged_TaggedIndex,
    ) {
        let target = StaticCallInterfaceDescriptor::<Descriptor>::internal_GetRegisterParameter_i32_ac0f9(ArgIndex);
        CheckSettingDoesntClobber(target);
        BaselineAssembler::Move_Tagged_TaggedIndex(masm, target, arg);
    }
}

impl ArgumentSettingHelper_5a78 {
    #[inline]
    pub unsafe fn detail_Set_BaselineAssembler_ptr_Register_Register_u32_445a9(
        masm: *mut BaselineAssembler,
        arg: Register,
        args: crate::src::codegen::x64::register_x64::Register,
        args_4: u32,
    ) {
        let target =
            StaticCallInterfaceDescriptor::<Compare_BaselineDescriptor>::internal_GetRegisterParameter_i32_78065(0);
        CheckSettingDoesntClobber_Register_T_T_189::<crate::src::codegen::x64::register_x64::Register, u32>(
            target, args, args_4,
        );
        BaselineAssembler::baseline_Move_Register_Register_46cee(masm, target, arg);
        ArgumentSettingHelper_a30a::detail_Set_BaselineAssembler_ptr_Register_u32_61b9e(masm, args, args_4);
    }
}

impl ArgumentSettingHelper_a30a {
    #[inline]
    pub unsafe fn detail_Set_BaselineAssembler_ptr_Register_u32_61b9e(
        masm: *mut BaselineAssembler,
        arg: crate::src::codegen::x64::register_x64::Register,
        args: u32,
    ) {
        let target =
            StaticCallInterfaceDescriptor::<Compare_BaselineDescriptor>::internal_GetRegisterParameter_i32_78065(1);
        CheckSettingDoesntClobber_Register_T_189::<u32>(target, args);
        BaselineAssembler::baseline_Move_Register_Register_d40a7(masm, target, arg);
        ArgumentSettingHelper_feb6::detail_Set_BaselineAssembler_ptr_u32_2e08b(masm, args);
    }
}

impl ArgumentSettingHelper_feb6 {
    #[inline]
    pub unsafe fn detail_Set_BaselineAssembler_ptr_u32_2e08b(masm: *mut BaselineAssembler, arg: u32) {
        let target =
            StaticCallInterfaceDescriptor::<Compare_BaselineDescriptor>::internal_GetRegisterParameter_i32_78065(2);
        CheckSettingDoesntClobber(target);
        BaselineAssembler::Move(masm, target, arg as i32);
    }
}

impl ArgumentSettingHelper_9af4 {
    #[inline]
    pub unsafe fn detail_Set_BaselineAssembler_ptr_Register_Register_i32_e52d2(
        masm: *mut BaselineAssembler,
        arg: Register,
        args: crate::src::codegen::x64::register_x64::Register,
        args_4: i32,
    ) {
        let target = StaticCallInterfaceDescriptor::<Compare_WithEmbeddedFeedbackOffsetDescriptor>::internal_GetRegisterParameter_i32_4f2ee(0);
        CheckSettingDoesntClobber_Register_T_T_189::<crate::src::codegen::x64::register_x64::Register, i32>(
            target, args, args_4,
        );
        BaselineAssembler::baseline_Move_Register_Register_46cee(masm, target, arg);
        ArgumentSettingHelper_bdca::detail_Set_BaselineAssembler_ptr_Register_i32_6953e(masm, args, args_4);
    }
}

impl ArgumentSettingHelper_bdca {
    #[inline]
    pub unsafe fn detail_Set_BaselineAssembler_ptr_Register_i32_6953e(
        masm: *mut BaselineAssembler,
        arg: crate::src::codegen::x64::register_x64::Register,
        args: i32,
    ) {
        let target = StaticCallInterfaceDescriptor::<Compare_WithEmbeddedFeedbackOffsetDescriptor>::internal_GetRegisterParameter_i32_4f2ee(1);
        CheckSettingDoesntClobber_Register_T_189::<i32>(target, args);
        BaselineAssembler::baseline_Move_Register_Register_d40a7(masm, target, arg);
        ArgumentSettingHelper_9e3d::detail_Set_BaselineAssembler_ptr_i32_e4642(masm, args);
    }
}

impl ArgumentSettingHelper_9e3d {
    #[inline]
    pub unsafe fn detail_Set_BaselineAssembler_ptr_i32_e4642(masm: *mut BaselineAssembler, arg: i32) {
        let target = StaticCallInterfaceDescriptor::<Compare_WithEmbeddedFeedbackOffsetDescriptor>::internal_GetRegisterParameter_i32_4f2ee(2);
        CheckSettingDoesntClobber(target);
        BaselineAssembler::Move(masm, target, arg);
    }
}

impl ArgumentSettingHelper_931c {
    #[inline]
    pub unsafe fn detail_Set_BaselineAssembler_ptr_Register_Register_Tagged__f7aa7(
        masm: *mut BaselineAssembler,
        arg: Register,
        args: crate::src::codegen::x64::register_x64::Register,
        args_4: Tagged_TaggedIndex,
    ) {
        let target = StaticCallInterfaceDescriptor::<ConstructForwardAllArgs_BaselineDescriptor>::internal_GetRegisterParameter_i32_ac0f9(0);
        CheckSettingDoesntClobber_Register_T_T_189::<
            crate::src::codegen::x64::register_x64::Register,
            Tagged_TaggedIndex,
        >(target, args, args_4);
        BaselineAssembler::baseline_Move_Register_Register_46cee(masm, target, arg);
        ArgumentSettingHelper_ad74::detail_Set_BaselineAssembler_ptr_Register_Tagged_TaggedInd_e2c94(
            masm, args, args_4,
        );
    }
}

impl ArgumentSettingHelper_ad74 {
    #[inline]
    pub unsafe fn detail_Set_BaselineAssembler_ptr_Register_Tagged_TaggedInd_e2c94(
        masm: *mut BaselineAssembler,
        arg: crate::src::codegen::x64::register_x64::Register,
        args: Tagged_TaggedIndex,
    ) {
        let target = StaticCallInterfaceDescriptor::<ConstructForwardAllArgs_BaselineDescriptor>::internal_GetRegisterParameter_i32_ac0f9(1);
        CheckSettingDoesntClobber_Register_T_189::<Tagged_TaggedIndex>(target, args);
        BaselineAssembler::baseline_Move_Register_Register_d40a7(masm, target, arg);
        ArgumentSettingHelper_c70b::detail_Set_BaselineAssembler_ptr_Tagged_TaggedIndex_ca5b7(masm, args);
    }
}

impl ArgumentSettingHelper_79fc {
    #[inline]
    pub unsafe fn Set(
        masm: *mut BaselineAssembler,
        arg: Register,
        args: crate::src::codegen::x64::register_x64::Register,
        args_4: u32,
        args_5: Register,
        args_6: Tagged_TaggedIndex,
        args_7: RootIndex,
        args_8: RegisterList,
    ) {
        let target = StaticCallInterfaceDescriptor::<ConstructWithSpread_BaselineDescriptor>::internal_GetRegisterParameter_i32_ac0f9(0);
        CheckSettingDoesntClobber_Register_u32_1adf(target, args, args_4, args_5, args_6, args_7, args_8);
        BaselineAssembler::baseline_Move_Register_Register_46cee(masm, target, arg);
        ArgumentSettingHelper_b41f::Set_BaselineAssembler_ptr_Register_u32_Register_Tag(
            masm, args, args_4, args_5, args_6, args_7, args_8,
        );
    }
}

impl ArgumentSettingHelper_b41f {
    #[inline]
    pub unsafe fn Set_BaselineAssembler_ptr_Register_u32_Register_Tag(
        masm: *mut BaselineAssembler,
        arg: crate::src::codegen::x64::register_x64::Register,
        args: u32,
        args_4: Register,
        args_5: Tagged_TaggedIndex,
        args_6: RootIndex,
        args_7: RegisterList,
    ) {
        let target = StaticCallInterfaceDescriptor::<ConstructWithSpread_BaselineDescriptor>::internal_GetRegisterParameter_i32_ac0f9(1);
        CheckSettingDoesntClobber_Register_T_T_T_T_T_189::<u32, Register, Tagged_TaggedIndex, RootIndex, RegisterList>(
            target, args, args_4, args_5, args_6, args_7,
        );
        BaselineAssembler::baseline_Move_Register_Register_d40a7(masm, target, arg);
        ArgumentSettingHelper_5912::Set_BaselineAssembler_ptr_u32_Register_Tagged_Tagge(
            masm, args, args_4, args_5, args_6, args_7,
        );
    }
}

impl ArgumentSettingHelper_5912 {
    #[inline]
    pub unsafe fn Set_BaselineAssembler_ptr_u32_Register_Tagged_Tagge(
        masm: *mut BaselineAssembler,
        arg: u32,
        args: Register,
        args_4: Tagged_TaggedIndex,
        args_5: RootIndex,
        args_6: RegisterList,
    ) {
        let target = StaticCallInterfaceDescriptor::<ConstructWithSpread_BaselineDescriptor>::internal_GetRegisterParameter_i32_ac0f9(2);
        CheckSettingDoesntClobber_Register_T_T_T_T_189::<Register, Tagged_TaggedIndex, RootIndex, RegisterList>(
            target, args, args_4, args_5, args_6,
        );
        BaselineAssembler::Move(masm, target, arg as i32);
        ArgumentSettingHelper_066d::Set_Tagged_TaggedIndex(masm, args, args_4, args_5, args_6);
    }
}

impl ArgumentSettingHelper_066d {
    #[inline]
    pub unsafe fn Set_Tagged_TaggedIndex(
        masm: *mut BaselineAssembler,
        arg: Register,
        args: Tagged_TaggedIndex,
        args_4: RootIndex,
        args_5: RegisterList,
    ) {
        let target = StaticCallInterfaceDescriptor::<ConstructWithSpread_BaselineDescriptor>::internal_GetRegisterParameter_i32_ac0f9(3);
        CheckSettingDoesntClobber_Register_T_T_T_189::<Tagged_TaggedIndex, RootIndex, RegisterList>(
            target, args, args_4, args_5,
        );
        BaselineAssembler::baseline_Move_Register_Register_46cee(masm, target, arg);
        ArgumentSettingHelper_422b::Set_BaselineAssembler_ptr_Tagged_TaggedIndex_RootIn(masm, args, args_4, args_5);
    }
}

impl ArgumentSettingHelper_422b {
    #[inline]
    pub unsafe fn Set_BaselineAssembler_ptr_Tagged_TaggedIndex_RootIn(
        masm: *mut BaselineAssembler,
        arg: Tagged_TaggedIndex,
        args: RootIndex,
        args_4: RegisterList,
    ) {
        let target = StaticCallInterfaceDescriptor::<ConstructWithSpread_BaselineDescriptor>::internal_GetRegisterParameter_i32_ac0f9(4);
        CheckSettingDoesntClobber_Register_T_T_189::<RootIndex, RegisterList>(target, args, args_4);
        BaselineAssembler::Move_Tagged_TaggedIndex(masm, target, arg);
        ArgumentSettingHelper_d55d::Set_BaselineAssembler_ptr_RootIndex_RegisterList::<
            { ConstructWithSpread_BaselineDescriptor::kStackArgumentOrder },
        >(masm, args, args_4);
    }
}

impl ArgumentSettingHelper_3511 {
    #[inline]
    pub unsafe fn Set_BaselineAssembler_ptr_Register_Register_u32_u32(
        masm: *mut BaselineAssembler,
        arg: Register,
        args: crate::src::codegen::x64::register_x64::Register,
        args_4: u32,
        args_5: u32,
        args_6: RootIndex,
        args_7: RegisterList,
    ) {
        let target =
            StaticCallInterfaceDescriptor::<Construct_BaselineDescriptor>::internal_GetRegisterParameter_i32_59269(0);
        CheckSettingDoesntClobber_Register_T_T_T_T_T_189::<
            crate::src::codegen::x64::register_x64::Register,
            u32,
            u32,
            RootIndex,
            RegisterList,
        >(target, args, args_4, args_5, args_6, args_7);
        BaselineAssembler::baseline_Move_Register_Register_46cee(masm, target, arg);
        ArgumentSettingHelper_1b30::detail_Set_BaselineAssembler_ptr_Register_u32_u32_RootInde_90cc7(
            masm, args, args_4, args_5, args_6, args_7,
        );
    }
}

impl ArgumentSettingHelper_1b30 {
    #[inline]
    pub unsafe fn detail_Set_BaselineAssembler_ptr_Register_u32_u32_RootInde_90cc7(
        masm: *mut BaselineAssembler,
        arg: crate::src::codegen::x64::register_x64::Register,
        args: u32,
        args_4: u32,
        args_5: RootIndex,
        args_6: RegisterList,
    ) {
        let target =
            StaticCallInterfaceDescriptor::<Construct_BaselineDescriptor>::internal_GetRegisterParameter_i32_59269(1);
        CheckSettingDoesntClobber_Register_T_T_T_T_189::<u32, u32, RootIndex, RegisterList>(
            target, args, args_4, args_5, args_6,
        );
        BaselineAssembler::baseline_Move_Register_Register_d40a7(masm, target, arg);
        ArgumentSettingHelper_10dd::detail_Set_BaselineAssembler_ptr_u32_u32_RootIndex_Registe_d8e0b(
            masm, args, args_4, args_5, args_6,
        );
    }
}

impl ArgumentSettingHelper_10dd {
    #[inline]
    pub unsafe fn detail_Set_BaselineAssembler_ptr_u32_u32_RootIndex_Registe_d8e0b(
        masm: *mut BaselineAssembler,
        arg: u32,
        args: u32,
        args_4: RootIndex,
        args_5: RegisterList,
    ) {
        let target =
            StaticCallInterfaceDescriptor::<Construct_BaselineDescriptor>::internal_GetRegisterParameter_i32_59269(2);
        CheckSettingDoesntClobber_Register_T_T_T_189::<u32, RootIndex, RegisterList>(target, args, args_4, args_5);
        BaselineAssembler::Move(masm, target, arg as i32);
        ArgumentSettingHelper_fc4d::detail_Set_BaselineAssembler_ptr_u32_RootIndex_RegisterLis_cfbca(
            masm, args, args_4, args_5,
        );
    }
}

impl ArgumentSettingHelper_fc4d {
    #[inline]
    pub unsafe fn detail_Set_BaselineAssembler_ptr_u32_RootIndex_RegisterLis_cfbca(
        masm: *mut BaselineAssembler,
        arg: u32,
        args: RootIndex,
        args_4: RegisterList,
    ) {
        let target =
            StaticCallInterfaceDescriptor::<Construct_BaselineDescriptor>::internal_GetRegisterParameter_i32_59269(3);
        CheckSettingDoesntClobber_Register_T_T_189::<RootIndex, RegisterList>(target, args, args_4);
        BaselineAssembler::Move(masm, target, arg as i32);
        ArgumentSettingHelper_7187::Set_BaselineAssembler_ptr_RootIndex_RegisterList::<
            { Construct_BaselineDescriptor::kStackArgumentOrder },
        >(masm, args, args_4);
    }
}

impl ArgumentSettingHelper_3ab3 {
    #[inline]
    pub unsafe fn detail_Set_BaselineAssembler_ptr_Register_i32_Register_730ed(
        masm: *mut BaselineAssembler,
        arg: Register,
        args: i32,
        args_4: crate::src::codegen::x64::register_x64::Register,
    ) {
        let target = StaticCallInterfaceDescriptor::<CopyDataPropertiesWithExcludedPropertiesOnStackDescriptor>::internal_GetRegisterParameter_i32_d7246(0);
        CheckSettingDoesntClobber_Register_T_T_189::<i32, crate::src::codegen::x64::register_x64::Register>(
            target, args, args_4,
        );
        BaselineAssembler::baseline_Move_Register_Register_46cee(masm, target, arg);
        ArgumentSettingHelper_4141::detail_Set_BaselineAssembler_ptr_i32_Register_0ef80(masm, args, args_4);
    }
}

impl ArgumentSettingHelper_4141 {
    #[inline]
    pub unsafe fn detail_Set_BaselineAssembler_ptr_i32_Register_0ef80(
        masm: *mut BaselineAssembler,
        arg: i32,
        args: crate::src::codegen::x64::register_x64::Register,
    ) {
        let target = StaticCallInterfaceDescriptor::<CopyDataPropertiesWithExcludedPropertiesOnStackDescriptor>::internal_GetRegisterParameter_i32_d7246(1);
        CheckSettingDoesntClobber_Register_T_189::<crate::src::codegen::x64::register_x64::Register>(target, args);
        BaselineAssembler::Move(masm, target, arg);
        ArgumentSettingHelper_e0bc::detail_Set_BaselineAssembler_ptr_Register_b246a(masm, args);
    }
}

impl ArgumentSettingHelper_e0bc {
    #[inline]
    pub unsafe fn detail_Set_BaselineAssembler_ptr_Register_b246a(
        masm: *mut BaselineAssembler,
        arg: crate::src::codegen::x64::register_x64::Register,
    ) {
        let target = StaticCallInterfaceDescriptor::<CopyDataPropertiesWithExcludedPropertiesOnStackDescriptor>::internal_GetRegisterParameter_i32_d7246(2);
        CheckSettingDoesntClobber(target);
        BaselineAssembler::baseline_Move_Register_Register_d40a7(masm, target, arg);
    }
}

impl<Descriptor: Copy>
    detail_ArgumentSettingHelper_533f9<Descriptor, 0, Operand, Tagged_TaggedIndex, Handle<HeapObject>, Tagged_Smi>
{
    #[inline]
    pub unsafe fn detail_Set_BaselineAssembler_ptr_Operand_Tagged_TaggedInde_dfba7(
        masm: *mut BaselineAssembler,
        arg: Operand,
        args: Tagged_TaggedIndex,
        args_4: Handle<HeapObject>,
        args_5: Tagged_Smi,
    ) {
        let target = StaticCallInterfaceDescriptor::<Descriptor>::internal_GetRegisterParameter_i32_ac0f9(0);
        CheckSettingDoesntClobber_Register_T_T_T_189::<Tagged_TaggedIndex, Handle<HeapObject>, Tagged_Smi>(
            target, args, args_4, args_5,
        );
        BaselineAssembler::Move_Register_Operand(masm, target, arg);
        detail_ArgumentSettingHelper_b735d::<Descriptor, 1, Tagged_TaggedIndex, Handle<HeapObject>, Tagged_Smi>::detail_Set_BaselineAssembler_ptr_Tagged_TaggedIndex_Handle_63edb(masm, args, args_4, args_5);
    }
}

impl<Descriptor: Copy>
    detail_ArgumentSettingHelper_b735d<Descriptor, 1, Tagged_TaggedIndex, Handle<HeapObject>, Tagged_Smi>
{
    #[inline]
    pub unsafe fn detail_Set_BaselineAssembler_ptr_Tagged_TaggedIndex_Handle_63edb(
        masm: *mut BaselineAssembler,
        arg: Tagged_TaggedIndex,
        args: Handle<HeapObject>,
        args_4: Tagged_Smi,
    ) {
        let target = StaticCallInterfaceDescriptor::<Descriptor>::internal_GetRegisterParameter_i32_ac0f9(1);
        CheckSettingDoesntClobber_Register_T_T_189::<Handle<HeapObject>, Tagged_Smi>(target, args, args_4);
        BaselineAssembler::Move_Tagged_TaggedIndex(masm, target, arg);
        detail_ArgumentSettingHelper_48959::<Descriptor, 2, Handle<HeapObject>, Tagged_Smi>::Set_Handle_HeapObject(
            masm, args, args_4,
        );
    }
}

impl<Descriptor: Copy> detail_ArgumentSettingHelper_48959<Descriptor, 2, Handle<HeapObject>, Tagged_Smi> {
    #[inline]
    pub unsafe fn Set_Handle_HeapObject(masm: *mut BaselineAssembler, arg: Handle<HeapObject>, args: Tagged_Smi) {
        let target = StaticCallInterfaceDescriptor::<Descriptor>::internal_GetRegisterParameter_i32_ac0f9(2);
        CheckSettingDoesntClobber_Register_T_189::<Tagged_Smi>(target, args);
        BaselineAssembler::Move_Handle_HeapObject(masm, target, arg);
        detail_ArgumentSettingHelper_cdebb::<Descriptor, 3, Tagged_Smi>::Set_Tagged_Smi(masm, args);
    }
}

impl<Descriptor: Copy, const ArgIndex: i32> detail_ArgumentSettingHelper_cdebb<Descriptor, ArgIndex, Tagged_Smi> {
    #[inline]
    pub unsafe fn Set_Tagged_Smi(masm: *mut BaselineAssembler, arg: Tagged_Smi) {
        let target = StaticCallInterfaceDescriptor::<Descriptor>::internal_GetRegisterParameter_i32_ac0f9(ArgIndex);
        CheckSettingDoesntClobber(target);
        BaselineAssembler::Move_Tagged_Smi(masm, target, arg);
    }
}

impl<Descriptor: Copy, const ArgIndex: i32> detail_ArgumentSettingHelper_cdebb<Descriptor, ArgIndex, Register> {
    #[inline]
    pub unsafe fn detail_Set_BaselineAssembler_ptr_Register_75faf(masm: *mut BaselineAssembler, arg: Register) {
        let target = StaticCallInterfaceDescriptor::<Descriptor>::internal_GetRegisterParameter_i32_ac0f9(ArgIndex);
        CheckSettingDoesntClobber(target);
        BaselineAssembler::baseline_Move_Register_Register_46cee(masm, target, arg);
    }
}

impl ArgumentSettingHelper_b379 {
    #[inline]
    pub unsafe fn Set_BaselineAssembler_ptr_Operand_Tagged_TaggedInde(
        masm: *mut BaselineAssembler,
        arg: Operand,
        args: Tagged_TaggedIndex,
    ) {
        let target =
            StaticCallInterfaceDescriptor::<CreateEmptyArrayLiteralDescriptor>::internal_GetRegisterParameter_i32_ac0f9(
                0,
            );
        CheckSettingDoesntClobber_Register_T_189::<Tagged_TaggedIndex>(target, args);
        BaselineAssembler::Move_Register_Operand(masm, target, arg);
        ArgumentSettingHelper_577b::detail_Set_BaselineAssembler_ptr_Tagged_TaggedIndex_ca5b7(masm, args);
    }
}

impl ArgumentSettingHelper_bbb7 {
    #[inline]
    pub unsafe fn Set_BaselineAssembler_ptr_Register_RootIndex(
        masm: *mut BaselineAssembler,
        arg: Register,
        args: RootIndex,
    ) {
        let target =
            StaticCallInterfaceDescriptor::<CreateIterResultObjectDescriptor>::internal_GetRegisterParameter_i32_ac0f9(
                0,
            );
        CheckSettingDoesntClobber_Register_T_189::<RootIndex>(target, args);
        BaselineAssembler::baseline_Move_Register_Register_46cee(masm, target, arg);
        ArgumentSettingHelper_df8e::Set_RootIndex(masm, args);
    }
}

impl ArgumentSettingHelper_df8e {
    #[inline]
    pub unsafe fn Set_RootIndex(masm: *mut BaselineAssembler, arg: RootIndex) {
        let target =
            StaticCallInterfaceDescriptor::<CreateIterResultObjectDescriptor>::internal_GetRegisterParameter_i32_ac0f9(
                1,
            );
        CheckSettingDoesntClobber(target);
        BaselineAssembler::Move_RootIndex(masm, target, arg);
    }
}

impl<Descriptor: Copy>
    detail_ArgumentSettingHelper_533f9<
        Descriptor,
        0,
        Operand,
        Tagged_TaggedIndex,
        Handle<ObjectBoilerplateDescription>,
        Tagged_Smi,
    >
{
    #[inline]
    pub unsafe fn detail_Set_BaselineAssembler_ptr_Operand_Tagged_TaggedInde_4286b(
        masm: *mut BaselineAssembler,
        arg: Operand,
        args: Tagged_TaggedIndex,
        args_4: Handle<ObjectBoilerplateDescription>,
        args_5: Tagged_Smi,
    ) {
        let target = StaticCallInterfaceDescriptor::<Descriptor>::internal_GetRegisterParameter_i32_ac0f9(0);
        CheckSettingDoesntClobber_Register_T_T_T_189::<
            Tagged_TaggedIndex,
            Handle<ObjectBoilerplateDescription>,
            Tagged_Smi,
        >(target, args, args_4, args_5);
        BaselineAssembler::Move_Register_Operand(masm, target, arg);
        detail_ArgumentSettingHelper_b735d::<
            Descriptor,
            1,
            Tagged_TaggedIndex,
            Handle<ObjectBoilerplateDescription>,
            Tagged_Smi,
        >::detail_Set_BaselineAssembler_ptr_Tagged_TaggedIndex_Handle_9b931(masm, args, args_4, args_5);
    }
}

impl<Descriptor: Copy>
    detail_ArgumentSettingHelper_b735d<
        Descriptor,
        1,
        Tagged_TaggedIndex,
        Handle<ObjectBoilerplateDescription>,
        Tagged_Smi,
    >
{
    #[inline]
    pub unsafe fn detail_Set_BaselineAssembler_ptr_Tagged_TaggedIndex_Handle_9b931(
        masm: *mut BaselineAssembler,
        arg: Tagged_TaggedIndex,
        args: Handle<ObjectBoilerplateDescription>,
        args_4: Tagged_Smi,
    ) {
        let target = StaticCallInterfaceDescriptor::<Descriptor>::internal_GetRegisterParameter_i32_ac0f9(1);
        CheckSettingDoesntClobber_Register_T_T_189::<Handle<ObjectBoilerplateDescription>, Tagged_Smi>(
            target, args, args_4,
        );
        BaselineAssembler::Move_Tagged_TaggedIndex(masm, target, arg);
        detail_ArgumentSettingHelper_48959::<Descriptor, 2, Handle<ObjectBoilerplateDescription>, Tagged_Smi>::Set_Handle_ObjectBoilerplateDescription(masm, args, args_4);
    }
}

impl<Descriptor: Copy>
    detail_ArgumentSettingHelper_48959<Descriptor, 2, Handle<ObjectBoilerplateDescription>, Tagged_Smi>
{
    #[inline]
    pub unsafe fn Set_Handle_ObjectBoilerplateDescription(
        masm: *mut BaselineAssembler,
        arg: Handle<ObjectBoilerplateDescription>,
        args: Tagged_Smi,
    ) {
        let target = StaticCallInterfaceDescriptor::<Descriptor>::internal_GetRegisterParameter_i32_ac0f9(2);
        CheckSettingDoesntClobber_Register_T_189::<Tagged_Smi>(target, args);
        BaselineAssembler::Move_Handle_HeapObject(
            masm,
            target,
            Handle::<HeapObject>::new_T_172::<ObjectBoilerplateDescription>(arg),
        );
        detail_ArgumentSettingHelper_cdebb::<Descriptor, 3, Tagged_Smi>::Set_Tagged_Smi(masm, args);
    }
}

impl ArgumentSettingHelper_68ea {
    #[inline]
    pub unsafe fn detail_Set_BaselineAssembler_ptr_Register_Register_Registe_650fb(
        masm: *mut BaselineAssembler,
        arg: Register,
        args: Register,
        args_4: crate::src::codegen::x64::register_x64::Register,
        args_5: Tagged_Smi,
        args_6: Tagged_TaggedIndex,
    ) {
        let target =
            StaticCallInterfaceDescriptor::<DefineKeyedOwnBaselineDescriptor>::internal_GetRegisterParameter_i32_e8c15(
                0,
            );
        CheckSettingDoesntClobber_Register_T_T_T_T_189::<
            Register,
            crate::src::codegen::x64::register_x64::Register,
            Tagged_Smi,
            Tagged_TaggedIndex,
        >(target, args, args_4, args_5, args_6);
        BaselineAssembler::baseline_Move_Register_Register_46cee(masm, target, arg);
        ArgumentSettingHelper_ff1a::detail_Set_BaselineAssembler_ptr_Register_Register_Tagged__97447(
            masm, args, args_4, args_5, args_6,
        );
    }
}

impl ArgumentSettingHelper_ff1a {
    #[inline]
    pub unsafe fn detail_Set_BaselineAssembler_ptr_Register_Register_Tagged__97447(
        masm: *mut BaselineAssembler,
        arg: Register,
        args: crate::src::codegen::x64::register_x64::Register,
        args_4: Tagged_Smi,
        args_5: Tagged_TaggedIndex,
    ) {
        let target =
            StaticCallInterfaceDescriptor::<DefineKeyedOwnBaselineDescriptor>::internal_GetRegisterParameter_i32_e8c15(
                1,
            );
        CheckSettingDoesntClobber_Register_T_T_T_189::<
            crate::src::codegen::x64::register_x64::Register,
            Tagged_Smi,
            Tagged_TaggedIndex,
        >(target, args, args_4, args_5);
        BaselineAssembler::baseline_Move_Register_Register_46cee(masm, target, arg);
        ArgumentSettingHelper_5ea3::detail_Set_BaselineAssembler_ptr_Register_Tagged_Smi_Tagge_2851d(
            masm, args, args_4, args_5,
        );
    }
}

impl ArgumentSettingHelper_5ea3 {
    #[inline]
    pub unsafe fn detail_Set_BaselineAssembler_ptr_Register_Tagged_Smi_Tagge_2851d(
        masm: *mut BaselineAssembler,
        arg: crate::src::codegen::x64::register_x64::Register,
        args: Tagged_Smi,
        args_4: Tagged_TaggedIndex,
    ) {
        let target =
            StaticCallInterfaceDescriptor::<DefineKeyedOwnBaselineDescriptor>::internal_GetRegisterParameter_i32_e8c15(
                2,
            );
        CheckSettingDoesntClobber_Register_T_T_189::<Tagged_Smi, Tagged_TaggedIndex>(target, args, args_4);
        BaselineAssembler::baseline_Move_Register_Register_d40a7(masm, target, arg);
        ArgumentSettingHelper_4044::detail_Set_BaselineAssembler_ptr_Tagged_Smi_Tagged_TaggedI_c79fc(
            masm, args, args_4,
        );
    }
}

impl ArgumentSettingHelper_4044 {
    #[inline]
    pub unsafe fn detail_Set_BaselineAssembler_ptr_Tagged_Smi_Tagged_TaggedI_c79fc(
        masm: *mut BaselineAssembler,
        arg: Tagged_Smi,
        args: Tagged_TaggedIndex,
    ) {
        let target =
            StaticCallInterfaceDescriptor::<DefineKeyedOwnBaselineDescriptor>::internal_GetRegisterParameter_i32_e8c15(
                3,
            );
        CheckSettingDoesntClobber_Register_T_189::<Tagged_TaggedIndex>(target, args);
        BaselineAssembler::Move_Tagged_Smi(masm, target, arg);
        ArgumentSettingHelper_896a::detail_Set_BaselineAssembler_ptr_Tagged_TaggedIndex_edfe2(masm, args);
    }
}

impl ArgumentSettingHelper_896a {
    #[inline]
    pub unsafe fn detail_Set_BaselineAssembler_ptr_Tagged_TaggedIndex_edfe2(
        masm: *mut BaselineAssembler,
        arg: Tagged_TaggedIndex,
    ) {
        let target =
            StaticCallInterfaceDescriptor::<DefineKeyedOwnBaselineDescriptor>::internal_GetRegisterParameter_i32_e8c15(
                4,
            );
        CheckSettingDoesntClobber(target);
        BaselineAssembler::Move_Tagged_TaggedIndex(masm, target, arg);
    }
}

impl ArgumentSettingHelper_8668 {
    #[inline]
    pub unsafe fn detail_Set_BaselineAssembler_ptr_Register_Register_Tagged__65277(
        masm: *mut BaselineAssembler,
        arg: Register,
        args: crate::src::codegen::x64::register_x64::Register,
        args_4: Tagged_Smi,
    ) {
        let target =
            StaticCallInterfaceDescriptor::<DeletePropertyDescriptor>::internal_GetRegisterParameter_i32_ac0f9(0);
        CheckSettingDoesntClobber_Register_T_T_189::<crate::src::codegen::x64::register_x64::Register, Tagged_Smi>(
            target, args, args_4,
        );
        BaselineAssembler::baseline_Move_Register_Register_46cee(masm, target, arg);
        ArgumentSettingHelper_3581::Set_BaselineAssembler_ptr_Register_Tagged_Smi::<2>(masm, args, args_4);
    }
}

impl<Descriptor: Copy, const ArgIndex: i32>
    detail_ArgumentSettingHelper_48959<
        Descriptor,
        ArgIndex,
        crate::src::codegen::x64::register_x64::Register,
        Tagged_Smi,
    >
{
    #[inline]
    pub unsafe fn Set_BaselineAssembler_ptr_Register_Tagged_Smi<const N: i32>(
        masm: *mut BaselineAssembler,
        arg: crate::src::codegen::x64::register_x64::Register,
        args: Tagged_Smi,
    ) {
        let target = StaticCallInterfaceDescriptor::<Descriptor>::internal_GetRegisterParameter_i32_ac0f9(ArgIndex);
        CheckSettingDoesntClobber_Register_T_189::<Tagged_Smi>(target, args);
        BaselineAssembler::baseline_Move_Register_Register_d40a7(masm, target, arg);
        detail_ArgumentSettingHelper_cdebb::<Descriptor, N, Tagged_Smi>::Set_Tagged_Smi(masm, args);
    }
}

impl ArgumentSettingHelper_82f4 {
    #[inline]
    pub unsafe fn detail_Set_BaselineAssembler_ptr_Register_Register_Registe_6ae87(
        masm: *mut BaselineAssembler,
        arg: Register,
        args: crate::src::codegen::x64::register_x64::Register,
        args_4: Register,
        args_5: Register,
        args_6: Tagged_TaggedIndex,
    ) {
        let target = StaticCallInterfaceDescriptor::<EnumeratedKeyedLoadBaselineDescriptor>::internal_GetRegisterParameter_i32_e1896(0);
        CheckSettingDoesntClobber_Register_T_T_T_T_189::<
            crate::src::codegen::x64::register_x64::Register,
            Register,
            Register,
            Tagged_TaggedIndex,
        >(target, args, args_4, args_5, args_6);
        BaselineAssembler::baseline_Move_Register_Register_46cee(masm, target, arg);
        ArgumentSettingHelper_fe43::detail_Set_BaselineAssembler_ptr_Register_Register_Registe_817a4(
            masm, args, args_4, args_5, args_6,
        );
    }
}

impl ArgumentSettingHelper_fe43 {
    #[inline]
    pub unsafe fn detail_Set_BaselineAssembler_ptr_Register_Register_Registe_817a4(
        masm: *mut BaselineAssembler,
        arg: crate::src::codegen::x64::register_x64::Register,
        args: Register,
        args_4: Register,
        args_5: Tagged_TaggedIndex,
    ) {
        let target = StaticCallInterfaceDescriptor::<EnumeratedKeyedLoadBaselineDescriptor>::internal_GetRegisterParameter_i32_e1896(1);
        CheckSettingDoesntClobber_Register_T_T_T_189::<Register, Register, Tagged_TaggedIndex>(
            target, args, args_4, args_5,
        );
        BaselineAssembler::baseline_Move_Register_Register_d40a7(masm, target, arg);
        ArgumentSettingHelper_8ce4::detail_Set_BaselineAssembler_ptr_Register_Register_Tagged__92410(
            masm, args, args_4, args_5,
        );
    }
}

impl ArgumentSettingHelper_8ce4 {
    #[inline]
    pub unsafe fn detail_Set_BaselineAssembler_ptr_Register_Register_Tagged__92410(
        masm: *mut BaselineAssembler,
        arg: Register,
        args: Register,
        args_4: Tagged_TaggedIndex,
    ) {
        let target = StaticCallInterfaceDescriptor::<EnumeratedKeyedLoadBaselineDescriptor>::internal_GetRegisterParameter_i32_e1896(2);
        CheckSettingDoesntClobber_Register_T_T_189::<Register, Tagged_TaggedIndex>(target, args, args_4);
        BaselineAssembler::baseline_Move_Register_Register_46cee(masm, target, arg);
        ArgumentSettingHelper_c4af::detail_Set_BaselineAssembler_ptr_Register_Tagged_TaggedInd_309c4(
            masm, args, args_4,
        );
    }
}

impl ArgumentSettingHelper_c4af {
    #[inline]
    pub unsafe fn detail_Set_BaselineAssembler_ptr_Register_Tagged_TaggedInd_309c4(
        masm: *mut BaselineAssembler,
        arg: Register,
        args: Tagged_TaggedIndex,
    ) {
        let target = StaticCallInterfaceDescriptor::<EnumeratedKeyedLoadBaselineDescriptor>::internal_GetRegisterParameter_i32_e1896(3);
        CheckSettingDoesntClobber_Register_T_189::<Tagged_TaggedIndex>(target, args);
        BaselineAssembler::baseline_Move_Register_Register_46cee(masm, target, arg);
        ArgumentSettingHelper_bb57::detail_Set_BaselineAssembler_ptr_Tagged_TaggedIndex_a1314(masm, args);
    }
}

impl ArgumentSettingHelper_bb57 {
    #[inline]
    pub unsafe fn detail_Set_BaselineAssembler_ptr_Tagged_TaggedIndex_a1314(
        masm: *mut BaselineAssembler,
        arg: Tagged_TaggedIndex,
    ) {
        let target = StaticCallInterfaceDescriptor::<EnumeratedKeyedLoadBaselineDescriptor>::internal_GetRegisterParameter_i32_e1896(4);
        CheckSettingDoesntClobber(target);
        BaselineAssembler::Move_Tagged_TaggedIndex(masm, target, arg);
    }
}

impl ArgumentSettingHelper_fe85 {
    #[inline]
    pub unsafe fn Set_Handle_SharedFunctionInfo(
        masm: *mut BaselineAssembler,
        arg: Handle<SharedFunctionInfo>,
        args: crate::src::codegen::x64::register_x64::Register,
    ) {
        let target =
            StaticCallInterfaceDescriptor::<FastNewClosureBaselineDescriptor>::internal_GetRegisterParameter_i32_ac0f9(
                0,
            );
        CheckSettingDoesntClobber_Register_T_189::<crate::src::codegen::x64::register_x64::Register>(target, args);
        BaselineAssembler::Move_Handle_HeapObject(
            masm,
            target,
            Handle::<HeapObject>::new_T_172::<SharedFunctionInfo>(arg),
        );
        ArgumentSettingHelper_27ee::detail_Set_BaselineAssembler_ptr_Register_f451d(masm, args);
    }
}

impl<Descriptor: Copy> detail_ArgumentSettingHelper_48959<Descriptor, 0, Handle<ScopeInfo>, u32> {
    #[inline]
    pub unsafe fn Set_Handle_ScopeInfo(masm: *mut BaselineAssembler, arg: Handle<ScopeInfo>, args: u32) {
        let target = StaticCallInterfaceDescriptor::<Descriptor>::internal_GetRegisterParameter_i32_ac0f9(0);
        CheckSettingDoesntClobber_Register_T_189::<u32>(target, args);
        BaselineAssembler::Move_Handle_HeapObject(masm, target, Handle::<HeapObject>::new_T_172::<ScopeInfo>(arg));
        detail_ArgumentSettingHelper_cdebb::<Descriptor, 1, u32>::detail_Set_BaselineAssembler_ptr_u32_48209(
            masm, args,
        );
    }
}

impl<Descriptor: Copy> detail_ArgumentSettingHelper_cdebb<Descriptor, 1, u32> {
    #[inline]
    pub unsafe fn detail_Set_BaselineAssembler_ptr_u32_48209(masm: *mut BaselineAssembler, arg: u32) {
        let target = StaticCallInterfaceDescriptor::<Descriptor>::internal_GetRegisterParameter_i32_ac0f9(1);
        CheckSettingDoesntClobber(target);
        BaselineAssembler::Move(masm, target, arg as i32);
    }
}

impl<Descriptor: Copy, const ArgIndex: i32> detail_ArgumentSettingHelper_cdebb<Descriptor, ArgIndex, Operand> {
    #[inline]
    pub unsafe fn Set_Operand(masm: *mut BaselineAssembler, arg: Operand) {
        let target = StaticCallInterfaceDescriptor::<Descriptor>::internal_GetRegisterParameter_i32_ac0f9(ArgIndex);
        CheckSettingDoesntClobber(target);
        BaselineAssembler::Move_Register_Operand(masm, target, arg);
    }
}

impl ArgumentSettingHelper_562d {
    #[inline]
    pub unsafe fn detail_Set_BaselineAssembler_ptr_Register_Register_49d15(
        masm: *mut BaselineAssembler,
        arg: Register,
        args: Register,
    ) {
        let target = StaticCallInterfaceDescriptor::<FindNonDefaultConstructorOrConstructDescriptor>::internal_GetRegisterParameter_i32_ac0f9(0);
        CheckSettingDoesntClobber_Register_T_189::<Register>(target, args);
        BaselineAssembler::baseline_Move_Register_Register_46cee(masm, target, arg);
        ArgumentSettingHelper_91ed::detail_Set_BaselineAssembler_ptr_Register_75faf(masm, args);
    }
}

impl ArgumentSettingHelper_9661 {
    #[inline]
    pub unsafe fn Set_u32(
        masm: *mut BaselineAssembler,
        arg: u32,
        args: Register,
        args_4: Register,
        args_5: Register,
        args_6: Register,
        args_7: Operand,
    ) {
        let target = StaticCallInterfaceDescriptor::<ForInNextDescriptor>::internal_GetRegisterParameter_i32_ac0f9(0);
        CheckSettingDoesntClobber_Register_T_T_T_T_T_189::<Register, Register, Register, Register, Operand>(
            target, args, args_4, args_5, args_6, args_7,
        );
        BaselineAssembler::Move(masm, target, arg as i32);
        ArgumentSettingHelper_ea35::detail_Set_BaselineAssembler_ptr_Register_Register_Registe_11901(
            masm, args, args_4, args_5, args_6, args_7,
        );
    }
}

impl ArgumentSettingHelper_ea35 {
    #[inline]
    pub unsafe fn detail_Set_BaselineAssembler_ptr_Register_Register_Registe_11901(
        masm: *mut BaselineAssembler,
        arg: Register,
        args: Register,
        args_4: Register,
        args_5: Register,
        args_6: Operand,
    ) {
        let target = StaticCallInterfaceDescriptor::<ForInNextDescriptor>::internal_GetRegisterParameter_i32_ac0f9(1);
        CheckSettingDoesntClobber_Register_T_T_T_T_189::<Register, Register, Register, Operand>(
            target, args, args_4, args_5, args_6,
        );
        BaselineAssembler::baseline_Move_Register_Register_46cee(masm, target, arg);
        ArgumentSettingHelper_58d9::detail_Set_BaselineAssembler_ptr_Register_Register_Registe_15ad1(
            masm, args, args_4, args_5, args_6,
        );
    }
}

impl ArgumentSettingHelper_58d9 {
    #[inline]
    pub unsafe fn detail_Set_BaselineAssembler_ptr_Register_Register_Registe_15ad1(
        masm: *mut BaselineAssembler,
        arg: Register,
        args: Register,
        args_4: Register,
        args_5: Operand,
    ) {
        let target = StaticCallInterfaceDescriptor::<ForInNextDescriptor>::internal_GetRegisterParameter_i32_ac0f9(2);
        CheckSettingDoesntClobber_Register_T_T_T_189::<Register, Register, Operand>(target, args, args_4, args_5);
        BaselineAssembler::baseline_Move_Register_Register_46cee(masm, target, arg);
        ArgumentSettingHelper_456a::Set_BaselineAssembler_ptr_Register_Register_Operand(masm, args, args_4, args_5);
    }
}

impl ArgumentSettingHelper_456a {
    #[inline]
    pub unsafe fn Set_BaselineAssembler_ptr_Register_Register_Operand(
        masm: *mut BaselineAssembler,
        arg: Register,
        args: Register,
        args_4: Operand,
    ) {
        let target = StaticCallInterfaceDescriptor::<ForInNextDescriptor>::internal_GetRegisterParameter_i32_ac0f9(3);
        CheckSettingDoesntClobber_Register_T_T_189::<Register, Operand>(target, args, args_4);
        BaselineAssembler::baseline_Move_Register_Register_46cee(masm, target, arg);
        ArgumentSettingHelper_7aa0::Set_BaselineAssembler_ptr_Register_Operand(masm, args, args_4);
    }
}

impl ArgumentSettingHelper_7aa0 {
    #[inline]
    pub unsafe fn Set_BaselineAssembler_ptr_Register_Operand(
        masm: *mut BaselineAssembler,
        arg: Register,
        args: Operand,
    ) {
        let target = StaticCallInterfaceDescriptor::<ForInNextDescriptor>::internal_GetRegisterParameter_i32_ac0f9(4);
        CheckSettingDoesntClobber_Register_T_189::<Operand>(target, args);
        BaselineAssembler::baseline_Move_Register_Register_46cee(masm, target, arg);
        ArgumentSettingHelper_ForInNextDescriptor_5_0_Operand::Set(masm, args);
    }
}

impl ArgumentSettingHelper_4265 {
    #[inline]
    pub unsafe fn detail_Set_BaselineAssembler_ptr_Register_Tagged_TaggedInd_cb2ce(
        masm: *mut BaselineAssembler,
        arg: crate::src::codegen::x64::register_x64::Register,
        args: Tagged_TaggedIndex,
        args_4: Operand,
    ) {
        let target =
            StaticCallInterfaceDescriptor::<ForInPrepareDescriptor>::internal_GetRegisterParameter_i32_ac0f9(0);
        CheckSettingDoesntClobber_Register_T_T_189::<Tagged_TaggedIndex, Operand>(target, args, args_4);
        BaselineAssembler::baseline_Move_Register_Register_d40a7(masm, target, arg);
        ArgumentSettingHelper_3c1b::Set_BaselineAssembler_ptr_Tagged_TaggedIndex_Operan(masm, args, args_4);
    }
}

impl ArgumentSettingHelper_3c1b {
    #[inline]
    pub unsafe fn Set_BaselineAssembler_ptr_Tagged_TaggedIndex_Operan(
        masm: *mut BaselineAssembler,
        arg: Tagged_TaggedIndex,
        args: Operand,
    ) {
        let target =
            StaticCallInterfaceDescriptor::<ForInPrepareDescriptor>::internal_GetRegisterParameter_i32_ac0f9(1);
        CheckSettingDoesntClobber_Register_T_189::<Operand>(target, args);
        BaselineAssembler::Move_Tagged_TaggedIndex(masm, target, arg);
        ArgumentSettingHelper_71f5::Set_Operand(masm, args);
    }
}

impl<Descriptor: Copy>
    detail_ArgumentSettingHelper_b735d<
        Descriptor,
        0,
        crate::src::codegen::x64::register_x64::Register,
        crate::src::codegen::x64::register_x64::Register,
        Tagged_Smi,
    >
{
    #[inline]
    pub unsafe fn detail_Set_BaselineAssembler_ptr_Register_Register_Tagged__7c49d(
        masm: *mut BaselineAssembler,
        arg: crate::src::codegen::x64::register_x64::Register,
        args: crate::src::codegen::x64::register_x64::Register,
        args_4: Tagged_Smi,
    ) {
        let target = StaticCallInterfaceDescriptor::<Descriptor>::internal_GetRegisterParameter_i32_ac0f9(0);
        CheckSettingDoesntClobber_Register_T_T_189::<crate::src::codegen::x64::register_x64::Register, Tagged_Smi>(
            target, args, args_4,
        );
        BaselineAssembler::baseline_Move_Register_Register_d40a7(masm, target, arg);
        detail_ArgumentSettingHelper_48959::<Descriptor, 1, crate::src::codegen::x64::register_x64::Register, Tagged_Smi>::Set_BaselineAssembler_ptr_Register_Tagged_Smi::<2>(masm, args, args_4);
    }
}

impl ArgumentSettingHelper_fa53 {
    #[inline]
    pub unsafe fn detail_Set_BaselineAssembler_ptr_Register_Tagged_TaggedInd_86152(
        masm: *mut BaselineAssembler,
        arg: Register,
        args: Tagged_TaggedIndex,
        args_4: Tagged_TaggedIndex,
    ) {
        let target =
            StaticCallInterfaceDescriptor::<GetIteratorBaselineDescriptor>::internal_GetRegisterParameter_i32_ac0f9(0);
        CheckSettingDoesntClobber_Register_T_T_189::<Tagged_TaggedIndex, Tagged_TaggedIndex>(target, args, args_4);
        BaselineAssembler::baseline_Move_Register_Register_46cee(masm, target, arg);
        ArgumentSettingHelper_6f04::Set_BaselineAssembler_ptr_Tagged_TaggedIndex_Tagged(masm, args, args_4);
    }
}

impl<Descriptor: Copy> detail_ArgumentSettingHelper_48959<Descriptor, 1, Tagged_TaggedIndex, Tagged_TaggedIndex> {
    #[inline]
    pub unsafe fn Set_BaselineAssembler_ptr_Tagged_TaggedIndex_Tagged(
        masm: *mut BaselineAssembler,
        arg: Tagged_TaggedIndex,
        args: Tagged_TaggedIndex,
    ) {
        let target = StaticCallInterfaceDescriptor::<Descriptor>::internal_GetRegisterParameter_i32_ac0f9(1);
        CheckSettingDoesntClobber_Register_T_189::<Tagged_TaggedIndex>(target, args);
        BaselineAssembler::Move_Tagged_TaggedIndex(masm, target, arg);
        detail_ArgumentSettingHelper_cdebb::<Descriptor, 2, Tagged_TaggedIndex>::detail_Set_BaselineAssembler_ptr_Tagged_TaggedIndex_ca5b7(masm, args);
    }
}

impl ArgumentSettingHelper_0571 {
    #[inline]
    pub unsafe fn Set_Handle_SharedFunctionInfo(
        masm: *mut BaselineAssembler,
        arg: Handle<SharedFunctionInfo>,
        args: Handle<HeapObject>,
        args_4: u32,
        args_5: Operand,
    ) {
        let target =
            StaticCallInterfaceDescriptor::<GetTemplateObjectDescriptor>::internal_GetRegisterParameter_i32_ac0f9(0);
        CheckSettingDoesntClobber_Register_T_T_T_189::<Handle<HeapObject>, u32, Operand>(target, args, args_4, args_5);
        BaselineAssembler::Move_Handle_HeapObject(
            masm,
            target,
            Handle::<HeapObject>::new_T_172::<SharedFunctionInfo>(arg),
        );
        ArgumentSettingHelper_51a0::Set_Handle_HeapObject(masm, args, args_4, args_5);
    }
}

impl ArgumentSettingHelper_51a0 {
    #[inline]
    pub unsafe fn Set_Handle_HeapObject(
        masm: *mut BaselineAssembler,
        arg: Handle<HeapObject>,
        args: u32,
        args_4: Operand,
    ) {
        let target =
            StaticCallInterfaceDescriptor::<GetTemplateObjectDescriptor>::internal_GetRegisterParameter_i32_ac0f9(1);
        CheckSettingDoesntClobber_Register_T_T_189::<u32, Operand>(target, args, args_4);
        BaselineAssembler::Move_Handle_HeapObject(masm, target, arg);
        ArgumentSettingHelper_d5a8::Set_BaselineAssembler_ptr_u32_Operand(masm, args, args_4);
    }
}

impl ArgumentSettingHelper_d5a8 {
    #[inline]
    pub unsafe fn Set_BaselineAssembler_ptr_u32_Operand(masm: *mut BaselineAssembler, arg: u32, args: Operand) {
        let target =
            StaticCallInterfaceDescriptor::<GetTemplateObjectDescriptor>::internal_GetRegisterParameter_i32_ac0f9(2);
        CheckSettingDoesntClobber_Register_T_189::<Operand>(target, args);
        BaselineAssembler::Move(masm, target, arg as i32);
        ArgumentSettingHelper_7fd8::Set_Operand(masm, args);
    }
}

impl ArgumentSettingHelper_fc26 {
    #[inline]
    pub unsafe fn Set_BaselineAssembler_ptr_Operand_Tagged_Smi(
        masm: *mut BaselineAssembler,
        arg: Operand,
        args: Tagged_Smi,
    ) {
        let target =
            StaticCallInterfaceDescriptor::<IncBlockCounterDescriptor>::internal_GetRegisterParameter_i32_ac0f9(0);
        CheckSettingDoesntClobber_Register_T_189::<Tagged_Smi>(target, args);
        BaselineAssembler::Move_Register_Operand(masm, target, arg);
        ArgumentSettingHelper_4c0f::Set_Tagged_Smi(masm, args);
    }
}

impl ArgumentSettingHelper_7232 {
    #[inline]
    pub unsafe fn detail_Set_BaselineAssembler_ptr_Register_Register_Tagged__15a81(
        masm: *mut BaselineAssembler,
        arg: crate::src::codegen::x64::register_x64::Register,
        args: Register,
        args_4: Tagged_TaggedIndex,
    ) {
        let target =
            StaticCallInterfaceDescriptor::<KeyedHasICBaselineDescriptor>::internal_GetRegisterParameter_i32_2ced8(0);
        CheckSettingDoesntClobber_Register_T_T_189::<Register, Tagged_TaggedIndex>(target, args, args_4);
        BaselineAssembler::baseline_Move_Register_Register_d40a7(masm, target, arg);
        ArgumentSettingHelper_e521::detail_Set_BaselineAssembler_ptr_Register_Tagged_TaggedInd_8611c(
            masm, args, args_4,
        );
    }
}

impl ArgumentSettingHelper_e521 {
    #[inline]
    pub unsafe fn detail_Set_BaselineAssembler_ptr_Register_Tagged_TaggedInd_8611c(
        masm: *mut BaselineAssembler,
        arg: Register,
        args: Tagged_TaggedIndex,
    ) {
        let target =
            StaticCallInterfaceDescriptor::<KeyedHasICBaselineDescriptor>::internal_GetRegisterParameter_i32_2ced8(1);
        CheckSettingDoesntClobber_Register_T_189::<Tagged_TaggedIndex>(target, args);
        BaselineAssembler::baseline_Move_Register_Register_46cee(masm, target, arg);
        ArgumentSettingHelper_bf6b::detail_Set_BaselineAssembler_ptr_Tagged_TaggedIndex_7ce8f(masm, args);
    }
}

impl ArgumentSettingHelper_bf6b {
    #[inline]
    pub unsafe fn detail_Set_BaselineAssembler_ptr_Tagged_TaggedIndex_7ce8f(
        masm: *mut BaselineAssembler,
        arg: Tagged_TaggedIndex,
    ) {
        let target =
            StaticCallInterfaceDescriptor::<KeyedHasICBaselineDescriptor>::internal_GetRegisterParameter_i32_2ced8(2);
        CheckSettingDoesntClobber(target);
        BaselineAssembler::Move_Tagged_TaggedIndex(masm, target, arg);
    }
}

impl ArgumentSettingHelper_ec43 {
    #[inline]
    pub unsafe fn detail_Set_BaselineAssembler_ptr_Register_Register_Tagged__73b41(
        masm: *mut BaselineAssembler,
        arg: Register,
        args: crate::src::codegen::x64::register_x64::Register,
        args_4: Tagged_TaggedIndex,
    ) {
        let target =
            StaticCallInterfaceDescriptor::<KeyedLoadBaselineDescriptor>::internal_GetRegisterParameter_i32_3fbd8(0);
        CheckSettingDoesntClobber_Register_T_T_189::<
            crate::src::codegen::x64::register_x64::Register,
            Tagged_TaggedIndex,
        >(target, args, args_4);
        BaselineAssembler::baseline_Move_Register_Register_46cee(masm, target, arg);
        ArgumentSettingHelper_cdec::detail_Set_BaselineAssembler_ptr_Register_Tagged_TaggedInd_2a3bb(
            masm, args, args_4,
        );
    }
}

impl ArgumentSettingHelper_cdec {
    #[inline]
    pub unsafe fn detail_Set_BaselineAssembler_ptr_Register_Tagged_TaggedInd_2a3bb(
        masm: *mut BaselineAssembler,
        arg: crate::src::codegen::x64::register_x64::Register,
        args: Tagged_TaggedIndex,
    ) {
        let target =
            StaticCallInterfaceDescriptor::<KeyedLoadBaselineDescriptor>::internal_GetRegisterParameter_i32_3fbd8(1);
        CheckSettingDoesntClobber_Register_T_189::<Tagged_TaggedIndex>(target, args);
        BaselineAssembler::baseline_Move_Register_Register_d40a7(masm, target, arg);
        ArgumentSettingHelper_dbcd::detail_Set_BaselineAssembler_ptr_Tagged_TaggedIndex_25503(masm, args);
    }
}

impl ArgumentSettingHelper_dbcd {
    #[inline]
    pub unsafe fn detail_Set_BaselineAssembler_ptr_Tagged_TaggedIndex_25503(
        masm: *mut BaselineAssembler,
        arg: Tagged_TaggedIndex,
    ) {
        let target =
            StaticCallInterfaceDescriptor::<KeyedLoadBaselineDescriptor>::internal_GetRegisterParameter_i32_3fbd8(2);
        CheckSettingDoesntClobber(target);
        BaselineAssembler::Move_Tagged_TaggedIndex(masm, target, arg);
    }
}

impl ArgumentSettingHelper_04fe {
    #[inline]
    pub unsafe fn detail_Set_BaselineAssembler_ptr_Register_Handle_Name_Tagg_8ded7(
        masm: *mut BaselineAssembler,
        arg: Register,
        args: Handle<Name>,
        args_4: Tagged_TaggedIndex,
    ) {
        let target =
            StaticCallInterfaceDescriptor::<LoadBaselineDescriptor>::internal_GetRegisterParameter_i32_85bd8(0);
        CheckSettingDoesntClobber_Register_T_T_189::<Handle<Name>, Tagged_TaggedIndex>(target, args, args_4);
        BaselineAssembler::baseline_Move_Register_Register_46cee(masm, target, arg);
        ArgumentSettingHelper_ef54::detail_Set_BaselineAssembler_ptr_Handle_Name_Tagged_Tagged_9b445(
            masm, args, args_4,
        );
    }
}

impl ArgumentSettingHelper_ef54 {
    #[inline]
    pub unsafe fn detail_Set_BaselineAssembler_ptr_Handle_Name_Tagged_Tagged_9b445(
        masm: *mut BaselineAssembler,
        arg: Handle<Name>,
        args: Tagged_TaggedIndex,
    ) {
        let target =
            StaticCallInterfaceDescriptor::<LoadBaselineDescriptor>::internal_GetRegisterParameter_i32_85bd8(1);
        CheckSettingDoesntClobber_Register_T_189::<Tagged_TaggedIndex>(target, args);
        BaselineAssembler::Move_Handle_HeapObject(masm, target, Handle::<HeapObject>::new_T_172::<Name>(arg));
        ArgumentSettingHelper_279a::detail_Set_BaselineAssembler_ptr_Tagged_TaggedIndex_5a5c1(masm, args);
    }
}

impl ArgumentSettingHelper_279a {
    #[inline]
    pub unsafe fn detail_Set_BaselineAssembler_ptr_Tagged_TaggedIndex_5a5c1(
        masm: *mut BaselineAssembler,
        arg: Tagged_TaggedIndex,
    ) {
        let target =
            StaticCallInterfaceDescriptor::<LoadBaselineDescriptor>::internal_GetRegisterParameter_i32_85bd8(2);
        CheckSettingDoesntClobber(target);
        BaselineAssembler::Move_Tagged_TaggedIndex(masm, target, arg);
    }
}

impl ArgumentSettingHelper_403b {
    #[inline]
    pub unsafe fn detail_Set_BaselineAssembler_ptr_Handle_Name_Tagged_Tagged_8dab2(
        masm: *mut BaselineAssembler,
        arg: Handle<Name>,
        args: Tagged_TaggedIndex,
    ) {
        let target =
            StaticCallInterfaceDescriptor::<LoadGlobalBaselineDescriptor>::internal_GetRegisterParameter_i32_07e51(0);
        CheckSettingDoesntClobber_Register_T_189::<Tagged_TaggedIndex>(target, args);
        BaselineAssembler::Move_Handle_HeapObject(masm, target, Handle::<HeapObject>::new_T_172::<Name>(arg));
        ArgumentSettingHelper_cc46::detail_Set_BaselineAssembler_ptr_Tagged_TaggedIndex_43ca7(masm, args);
    }
}

impl ArgumentSettingHelper_cc46 {
    #[inline]
    pub unsafe fn detail_Set_BaselineAssembler_ptr_Tagged_TaggedIndex_43ca7(
        masm: *mut BaselineAssembler,
        arg: Tagged_TaggedIndex,
    ) {
        let target =
            StaticCallInterfaceDescriptor::<LoadGlobalBaselineDescriptor>::internal_GetRegisterParameter_i32_07e51(1);
        CheckSettingDoesntClobber(target);
        BaselineAssembler::Move_Tagged_TaggedIndex(masm, target, arg);
    }
}

impl ArgumentSettingHelper_a048 {
    #[inline]
    pub unsafe fn Set_BaselineAssembler_ptr_Register_Register_Handle_(
        masm: *mut BaselineAssembler,
        arg: Register,
        args: crate::src::codegen::x64::register_x64::Register,
        args_4: Handle<Name>,
        args_5: Tagged_TaggedIndex,
    ) {
        let target = StaticCallInterfaceDescriptor::<LoadWithReceiverBaselineDescriptor>::internal_GetRegisterParameter_i32_9a8af(0);
        CheckSettingDoesntClobber_Register_T_T_T_189::<
            crate::src::codegen::x64::register_x64::Register,
            Handle<Name>,
            Tagged_TaggedIndex,
        >(target, args, args_4, args_5);
        BaselineAssembler::baseline_Move_Register_Register_46cee(masm, target, arg);
        ArgumentSettingHelper_e656::detail_Set_BaselineAssembler_ptr_Register_Handle_Name_Tagg_cf907(
            masm, args, args_4, args_5,
        );
    }
}

impl ArgumentSettingHelper_e656 {
    #[inline]
    pub unsafe fn detail_Set_BaselineAssembler_ptr_Register_Handle_Name_Tagg_cf907(
        masm: *mut BaselineAssembler,
        arg: crate::src::codegen::x64::register_x64::Register,
        args: Handle<Name>,
        args_4: Tagged_TaggedIndex,
    ) {
        let target = StaticCallInterfaceDescriptor::<LoadWithReceiverBaselineDescriptor>::internal_GetRegisterParameter_i32_9a8af(1);
        CheckSettingDoesntClobber_Register_T_T_189::<Handle<Name>, Tagged_TaggedIndex>(target, args, args_4);
        BaselineAssembler::baseline_Move_Register_Register_d40a7(masm, target, arg);
        ArgumentSettingHelper_ac20::detail_Set_BaselineAssembler_ptr_Handle_Name_Tagged_Tagged_58f6c(
            masm, args, args_4,
        );
    }
}

impl ArgumentSettingHelper_ac20 {
    #[inline]
    pub unsafe fn detail_Set_BaselineAssembler_ptr_Handle_Name_Tagged_Tagged_58f6c(
        masm: *mut BaselineAssembler,
        arg: Handle<Name>,
        args: Tagged_TaggedIndex,
    ) {
        let target = StaticCallInterfaceDescriptor::<LoadWithReceiverBaselineDescriptor>::internal_GetRegisterParameter_i32_9a8af(2);
        CheckSettingDoesntClobber_Register_T_189::<Tagged_TaggedIndex>(target, args);
        BaselineAssembler::Move_Handle_HeapObject(masm, target, Handle::<HeapObject>::new_T_172::<Name>(arg));
        ArgumentSettingHelper_7659::detail_Set_BaselineAssembler_ptr_Tagged_TaggedIndex_03c44(masm, args);
    }
}

impl ArgumentSettingHelper_7659 {
    #[inline]
    pub unsafe fn detail_Set_BaselineAssembler_ptr_Tagged_TaggedIndex_03c44(
        masm: *mut BaselineAssembler,
        arg: Tagged_TaggedIndex,
    ) {
        let target = StaticCallInterfaceDescriptor::<LoadWithReceiverBaselineDescriptor>::internal_GetRegisterParameter_i32_9a8af(3);
        CheckSettingDoesntClobber(target);
        BaselineAssembler::Move_Tagged_TaggedIndex(masm, target, arg);
    }
}

impl ArgumentSettingHelper_19ac {
    #[inline]
    pub unsafe fn Set_BaselineAssembler_ptr_Handle_Name_Tagged_Tagged(
        masm: *mut BaselineAssembler,
        arg: Handle<Name>,
        args: Tagged_TaggedIndex,
        args_4: Tagged_TaggedIndex,
    ) {
        let target =
            StaticCallInterfaceDescriptor::<LookupBaselineDescriptor>::internal_GetRegisterParameter_i32_ac0f9(0);
        CheckSettingDoesntClobber_Register_T_T_189::<Tagged_TaggedIndex, Tagged_TaggedIndex>(target, args, args_4);
        BaselineAssembler::Move_Handle_HeapObject(masm, target, Handle::<HeapObject>::new_T_172::<Name>(arg));
        ArgumentSettingHelper_a8e5::Set_BaselineAssembler_ptr_Tagged_TaggedIndex_Tagged(masm, args, args_4);
    }
}

impl ArgumentSettingHelper_63fb {
    #[inline]
    pub unsafe fn detail_Set_BaselineAssembler_ptr_Register_Register_90fd0(
        masm: *mut BaselineAssembler,
        arg: crate::src::codegen::x64::register_x64::Register,
        args: crate::src::codegen::x64::register_x64::Register,
    ) {
        let target =
            StaticCallInterfaceDescriptor::<OnStackReplacementDescriptor>::internal_GetRegisterParameter_i32_6bf9a(0);
        CheckSettingDoesntClobber_Register_T_189::<crate::src::codegen::x64::register_x64::Register>(target, args);
        BaselineAssembler::baseline_Move_Register_Register_d40a7(masm, target, arg);
        ArgumentSettingHelper_288a::detail_Set_BaselineAssembler_ptr_Register_75e66(masm, args);
    }
}

impl ArgumentSettingHelper_288a {
    #[inline]
    pub unsafe fn detail_Set_BaselineAssembler_ptr_Register_75e66(
        masm: *mut BaselineAssembler,
        arg: crate::src::codegen::x64::register_x64::Register,
    ) {
        let target =
            StaticCallInterfaceDescriptor::<OnStackReplacementDescriptor>::internal_GetRegisterParameter_i32_6bf9a(1);
        CheckSettingDoesntClobber(target);
        BaselineAssembler::baseline_Move_Register_Register_d40a7(masm, target, arg);
    }
}

impl<Descriptor: Copy>
    detail_ArgumentSettingHelper_48959<Descriptor, 0, crate::src::codegen::x64::register_x64::Register, i32>
{
    #[inline]
    pub unsafe fn detail_Set_BaselineAssembler_ptr_Register_i32_a2e53(
        masm: *mut BaselineAssembler,
        arg: crate::src::codegen::x64::register_x64::Register,
        args: i32,
    ) {
        let target = StaticCallInterfaceDescriptor::<Descriptor>::internal_GetRegisterParameter_i32_ac0f9(0);
        CheckSettingDoesntClobber_Register_T_189::<i32>(target, args);
        BaselineAssembler::baseline_Move_Register_Register_d40a7(masm, target, arg);
        detail_ArgumentSettingHelper_cdebb::<Descriptor, 1, i32>::detail_Set_BaselineAssembler_ptr_i32_5a737(
            masm, args,
        );
    }
}

impl<Descriptor: Copy, const ArgIndex: i32> detail_ArgumentSettingHelper_cdebb<Descriptor, ArgIndex, i32> {
    #[inline]
    pub unsafe fn detail_Set_BaselineAssembler_ptr_i32_5a737(masm: *mut BaselineAssembler, arg: i32) {
        let target = StaticCallInterfaceDescriptor::<Descriptor>::internal_GetRegisterParameter_i32_ac0f9(ArgIndex);
        CheckSettingDoesntClobber(target);
        BaselineAssembler::Move(masm, target, arg);
    }
}

impl ArgumentSettingHelper_5cc3 {
    #[inline]
    pub unsafe fn Set_Handle_Name(
        masm: *mut BaselineAssembler,
        arg: Register,
        args: Handle<Name>,
        args_4: crate::src::codegen::x64::register_x64::Register,
        args_5: Tagged_TaggedIndex,
    ) {
        let target =
            StaticCallInterfaceDescriptor::<StoreBaselineDescriptor>::internal_GetRegisterParameter_i32_7f287(0);
        CheckSettingDoesntClobber_Register_T_T_T_189::<
            Handle<Name>,
            crate::src::codegen::x64::register_x64::Register,
            Tagged_TaggedIndex,
        >(target, args, args_4, args_5);
        BaselineAssembler::baseline_Move_Register_Register_46cee(masm, target, arg);
        ArgumentSettingHelper_2cfd::detail_Set_BaselineAssembler_ptr_Handle_Name_Register_Tagg_4e835(
            masm, args, args_4, args_5,
        );
    }
}

impl ArgumentSettingHelper_40fc {
    #[inline]
    pub unsafe fn detail_Set_BaselineAssembler_ptr_Register_Register_Registe_1bc9d(
        masm: *mut BaselineAssembler,
        arg: Register,
        args: crate::src::codegen::x64::register_x64::Register,
        args_4: crate::src::codegen::x64::register_x64::Register,
        args_5: Tagged_TaggedIndex,
    ) {
        let target =
            StaticCallInterfaceDescriptor::<StoreBaselineDescriptor>::internal_GetRegisterParameter_i32_7f287(0);
        CheckSettingDoesntClobber_Register_T_T_T_189::<
            crate::src::codegen::x64::register_x64::Register,
            crate::src::codegen::x64::register_x64::Register,
            Tagged_TaggedIndex,
        >(target, args, args_4, args_5);
        BaselineAssembler::baseline_Move_Register_Register_46cee(masm, target, arg);
        ArgumentSettingHelper_0749::detail_Set_BaselineAssembler_ptr_Register_Register_Tagged__742af(
            masm, args, args_4, args_5,
        );
    }
}

impl ArgumentSettingHelper_19a2 {
    #[inline]
    pub unsafe fn detail_Set_BaselineAssembler_ptr_Register_Register_Registe_d04f6(
        masm: *mut BaselineAssembler,
        arg: Register,
        args: Register,
        args_4: crate::src::codegen::x64::register_x64::Register,
        args_5: Tagged_TaggedIndex,
    ) {
        let target =
            StaticCallInterfaceDescriptor::<StoreBaselineDescriptor>::internal_GetRegisterParameter_i32_7f287(0);
        CheckSettingDoesntClobber_Register_T_T_T_189::<
            Register,
            crate::src::codegen::x64::register_x64::Register,
            Tagged_TaggedIndex,
        >(target, args, args_4, args_5);
        BaselineAssembler::baseline_Move_Register_Register_46cee(masm, target, arg);
        ArgumentSettingHelper_75a9::detail_Set_BaselineAssembler_ptr_Register_Register_Tagged__fed16(
            masm, args, args_4, args_5,
        );
    }
}

impl ArgumentSettingHelper_2cfd {
    #[inline]
    pub unsafe fn detail_Set_BaselineAssembler_ptr_Handle_Name_Register_Tagg_4e835(
        masm: *mut BaselineAssembler,
        arg: Handle<Name>,
        args: crate::src::codegen::x64::register_x64::Register,
        args_4: Tagged_TaggedIndex,
    ) {
        let target =
            StaticCallInterfaceDescriptor::<StoreBaselineDescriptor>::internal_GetRegisterParameter_i32_7f287(1);
        CheckSettingDoesntClobber_Register_T_T_189::<
            crate::src::codegen::x64::register_x64::Register,
            Tagged_TaggedIndex,
        >(target, args, args_4);
        BaselineAssembler::Move_Handle_HeapObject(masm, target, Handle::<HeapObject>::new_T_172::<Name>(arg));
        ArgumentSettingHelper_49d9::detail_Set_BaselineAssembler_ptr_Register_Tagged_TaggedInd_4f9ec(
            masm, args, args_4,
        );
    }
}

impl ArgumentSettingHelper_0749 {
    #[inline]
    pub unsafe fn detail_Set_BaselineAssembler_ptr_Register_Register_Tagged__742af(
        masm: *mut BaselineAssembler,
        arg: crate::src::codegen::x64::register_x64::Register,
        args: crate::src::codegen::x64::register_x64::Register,
        args_4: Tagged_TaggedIndex,
    ) {
        let target =
            StaticCallInterfaceDescriptor::<StoreBaselineDescriptor>::internal_GetRegisterParameter_i32_7f287(1);
        CheckSettingDoesntClobber_Register_T_T_189::<
            crate::src::codegen::x64::register_x64::Register,
            Tagged_TaggedIndex,
        >(target, args, args_4);
        BaselineAssembler::baseline_Move_Register_Register_d40a7(masm, target, arg);
        ArgumentSettingHelper_49d9::detail_Set_BaselineAssembler_ptr_Register_Tagged_TaggedInd_4f9ec(
            masm, args, args_4,
        );
    }
}

impl ArgumentSettingHelper_75a9 {
    #[inline]
    pub unsafe fn detail_Set_BaselineAssembler_ptr_Register_Register_Tagged__fed16(
        masm: *mut BaselineAssembler,
        arg: Register,
        args: crate::src::codegen::x64::register_x64::Register,
        args_4: Tagged_TaggedIndex,
    ) {
        let target =
            StaticCallInterfaceDescriptor::<StoreBaselineDescriptor>::internal_GetRegisterParameter_i32_7f287(1);
        CheckSettingDoesntClobber_Register_T_T_189::<
            crate::src::codegen::x64::register_x64::Register,
            Tagged_TaggedIndex,
        >(target, args, args_4);
        BaselineAssembler::baseline_Move_Register_Register_46cee(masm, target, arg);
        ArgumentSettingHelper_49d9::detail_Set_BaselineAssembler_ptr_Register_Tagged_TaggedInd_4f9ec(
            masm, args, args_4,
        );
    }
}

impl ArgumentSettingHelper_49d9 {
    #[inline]
    pub unsafe fn detail_Set_BaselineAssembler_ptr_Register_Tagged_TaggedInd_4f9ec(
        masm: *mut BaselineAssembler,
        arg: crate::src::codegen::x64::register_x64::Register,
        args: Tagged_TaggedIndex,
    ) {
        let target =
            StaticCallInterfaceDescriptor::<StoreBaselineDescriptor>::internal_GetRegisterParameter_i32_7f287(2);
        CheckSettingDoesntClobber_Register_T_189::<Tagged_TaggedIndex>(target, args);
        BaselineAssembler::baseline_Move_Register_Register_d40a7(masm, target, arg);
        ArgumentSettingHelper_2dcd::detail_Set_BaselineAssembler_ptr_Tagged_TaggedIndex_d6f98(masm, args);
    }
}

impl ArgumentSettingHelper_2dcd {
    #[inline]
    pub unsafe fn detail_Set_BaselineAssembler_ptr_Tagged_TaggedIndex_d6f98(
        masm: *mut BaselineAssembler,
        arg: Tagged_TaggedIndex,
    ) {
        let target =
            StaticCallInterfaceDescriptor::<StoreBaselineDescriptor>::internal_GetRegisterParameter_i32_7f287(3);
        CheckSettingDoesntClobber(target);
        BaselineAssembler::Move_Tagged_TaggedIndex(masm, target, arg);
    }
}

impl ArgumentSettingHelper_15a0 {
    #[inline]
    pub unsafe fn detail_Set_BaselineAssembler_ptr_Register_Register_Tagged__d4fee(
        masm: *mut BaselineAssembler,
        arg: crate::src::codegen::x64::register_x64::Register,
        args: crate::src::codegen::x64::register_x64::Register,
        args_4: Tagged_Smi,
        args_5: Tagged_TaggedIndex,
    ) {
        let target = StaticCallInterfaceDescriptor::<StoreContextElementBaselineDescriptor>::internal_GetRegisterParameter_i32_ac0f9(0);
        CheckSettingDoesntClobber_Register_T_T_T_189::<
            crate::src::codegen::x64::register_x64::Register,
            Tagged_Smi,
            Tagged_TaggedIndex,
        >(target, args, args_4, args_5);
        BaselineAssembler::baseline_Move_Register_Register_d40a7(masm, target, arg);
        ArgumentSettingHelper_f8b2::detail_Set_BaselineAssembler_ptr_Register_Tagged_Smi_Tagge_56c6c(
            masm, args, args_4, args_5,
        );
    }
}

impl ArgumentSettingHelper_f8b2 {
    #[inline]
    pub unsafe fn detail_Set_BaselineAssembler_ptr_Register_Tagged_Smi_Tagge_56c6c(
        masm: *mut BaselineAssembler,
        arg: crate::src::codegen::x64::register_x64::Register,
        args: Tagged_Smi,
        args_4: Tagged_TaggedIndex,
    ) {
        let target = StaticCallInterfaceDescriptor::<StoreContextElementBaselineDescriptor>::internal_GetRegisterParameter_i32_ac0f9(1);
        CheckSettingDoesntClobber_Register_T_T_189::<Tagged_Smi, Tagged_TaggedIndex>(target, args, args_4);
        BaselineAssembler::baseline_Move_Register_Register_d40a7(masm, target, arg);
        ArgumentSettingHelper_1af8::detail_Set_BaselineAssembler_ptr_Tagged_Smi_Tagged_TaggedI_47ccf::<3>(
            masm, args, args_4,
        );
    }
}

impl ArgumentSettingHelper_2731 {
    #[inline]
    pub unsafe fn detail_Set_BaselineAssembler_ptr_Handle_Name_Register_Tagg_a8053(
        masm: *mut BaselineAssembler,
        arg: Handle<Name>,
        args: crate::src::codegen::x64::register_x64::Register,
        args_4: Tagged_TaggedIndex,
    ) {
        let target =
            StaticCallInterfaceDescriptor::<StoreGlobalBaselineDescriptor>::internal_GetRegisterParameter_i32_c9cc8(0);
        CheckSettingDoesntClobber_Register_T_T_189::<
            crate::src::codegen::x64::register_x64::Register,
            Tagged_TaggedIndex,
        >(target, args, args_4);
        BaselineAssembler::Move_Handle_HeapObject(masm, target, Handle::<HeapObject>::new_T_172::<Name>(arg));
        ArgumentSettingHelper_7174::detail_Set_BaselineAssembler_ptr_Register_Tagged_TaggedInd_22c85(
            masm, args, args_4,
        );
    }
}

impl ArgumentSettingHelper_7174 {
    #[inline]
    pub unsafe fn detail_Set_BaselineAssembler_ptr_Register_Tagged_TaggedInd_22c85(
        masm: *mut BaselineAssembler,
        arg: crate::src::codegen::x64::register_x64::Register,
        args: Tagged_TaggedIndex,
    ) {
        let target =
            StaticCallInterfaceDescriptor::<StoreGlobalBaselineDescriptor>::internal_GetRegisterParameter_i32_c9cc8(1);
        CheckSettingDoesntClobber_Register_T_189::<Tagged_TaggedIndex>(target, args);
        BaselineAssembler::baseline_Move_Register_Register_d40a7(masm, target, arg);
        ArgumentSettingHelper_03b4::detail_Set_BaselineAssembler_ptr_Tagged_TaggedIndex_41987(masm, args);
    }
}

impl ArgumentSettingHelper_03b4 {
    #[inline]
    pub unsafe fn detail_Set_BaselineAssembler_ptr_Tagged_TaggedIndex_41987(
        masm: *mut BaselineAssembler,
        arg: Tagged_TaggedIndex,
    ) {
        let target =
            StaticCallInterfaceDescriptor::<StoreGlobalBaselineDescriptor>::internal_GetRegisterParameter_i32_c9cc8(2);
        CheckSettingDoesntClobber(target);
        BaselineAssembler::Move_Tagged_TaggedIndex(masm, target, arg);
    }
}

impl ArgumentSettingHelper_378e {
    #[inline]
    pub unsafe fn Set(
        masm: *mut BaselineAssembler,
        arg: crate::src::codegen::x64::register_x64::Register,
        args: i32,
        args_4: i32,
        args_5: i32,
    ) {
        let target = StaticCallInterfaceDescriptor::<SuspendGeneratorBaselineDescriptor>::internal_GetRegisterParameter_i32_ac0f9(0);
        CheckSettingDoesntClobber_Register_T_T_T_189::<i32, i32, i32>(target, args, args_4, args_5);
        BaselineAssembler::baseline_Move_Register_Register_d40a7(masm, target, arg);
        ArgumentSettingHelper_bf3e::Set(masm, args, args_4, args_5);
    }
}

impl ArgumentSettingHelper_bf3e {
    #[inline]
    pub unsafe fn Set(masm: *mut BaselineAssembler, arg: i32, args: i32, args_4: i32) {
        let target = StaticCallInterfaceDescriptor::<SuspendGeneratorBaselineDescriptor>::internal_GetRegisterParameter_i32_ac0f9(1);
        CheckSettingDoesntClobber_Register_T_T_189::<i32, i32>(target, args, args_4);
        BaselineAssembler::Move(masm, target, arg);
        ArgumentSettingHelper_10ca::detail_Set_BaselineAssembler_ptr_i32_i32_40e37(masm, args, args_4);
    }
}

impl ArgumentSettingHelper_10ca {
    #[inline]
    pub unsafe fn detail_Set_BaselineAssembler_ptr_i32_i32_40e37(masm: *mut BaselineAssembler, arg: i32, args: i32) {
        let target = StaticCallInterfaceDescriptor::<SuspendGeneratorBaselineDescriptor>::internal_GetRegisterParameter_i32_ac0f9(2);
        CheckSettingDoesntClobber_Register_T_189::<i32>(target, args);
        BaselineAssembler::Move(masm, target, arg);
        ArgumentSettingHelper_1e60::detail_Set_BaselineAssembler_ptr_i32_5a737(masm, args);
    }
}

impl<Descriptor: Copy>
    detail_ArgumentSettingHelper_48959<Descriptor, 0, crate::src::codegen::x64::register_x64::Register, u32>
{
    #[inline]
    pub unsafe fn detail_Set_BaselineAssembler_ptr_Register_u32_7f881(
        masm: *mut BaselineAssembler,
        arg: crate::src::codegen::x64::register_x64::Register,
        args: u32,
    ) {
        let target = StaticCallInterfaceDescriptor::<Descriptor>::internal_GetRegisterParameter_i32_ac0f9(0);
        CheckSettingDoesntClobber_Register_T_189::<u32>(target, args);
        BaselineAssembler::baseline_Move_Register_Register_d40a7(masm, target, arg);
        detail_ArgumentSettingHelper_cdebb::<Descriptor, 1, u32>::detail_Set_BaselineAssembler_ptr_u32_48209(
            masm, args,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct detail_ArgumentSettingHelper_af91f<Descriptor> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<Descriptor>,
}

impl<Descriptor: Copy> detail_ArgumentSettingHelper_af91f<Descriptor> {
    #[inline]
    pub unsafe fn Set<const N: i32, const M: i32>(masm: *mut BaselineAssembler, list: RegisterList) {
        let mut i: i32 = 0;
        while i < StaticCallInterfaceDescriptor::<Descriptor>::internal_GetRegisterParameterCount_106d3::<N, M>() {
            let target = StaticCallInterfaceDescriptor::<Descriptor>::internal_GetRegisterParameter_i32_ac0f9(i);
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
pub struct detail_ArgumentSettingHelper_73e3d<Descriptor, const ArgIndex: i32, Args0, Args1> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<(Descriptor, Args0, Args1)>,
}

pub type ArgumentSettingHelper_43d1 =
    detail_ArgumentSettingHelper_73e3d<CallTrampolineDescriptor, 2, RootIndex, RegisterList>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct detail_ArgumentSettingHelper_529f3<Descriptor, const ArgIndex: i32, Args0> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<(Descriptor, Args0)>,
}

pub type ArgumentSettingHelper_923c =
    detail_ArgumentSettingHelper_529f3<CallTrampoline_BaselineDescriptor, 3, RootIndex>;

pub type ArgumentSettingHelper_5376 =
    detail_ArgumentSettingHelper_73e3d<CallTrampoline_BaselineDescriptor, 3, RootIndex, Register>;

pub type ArgumentSettingHelper_6dee =
    detail_ArgumentSettingHelper_73e3d<CallTrampoline_BaselineDescriptor, 3, RootIndex, RegisterList>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct detail_ArgumentSettingHelper_55ad9<Descriptor, const ArgIndex: i32, Args0> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<(Descriptor, Args0)>,
}

pub type ArgumentSettingHelper_8702 =
    detail_ArgumentSettingHelper_55ad9<CallTrampoline_BaselineDescriptor, 3, RootIndex>;

pub type ArgumentSettingHelper_df63 =
    detail_ArgumentSettingHelper_529f3<CallTrampoline_BaselineDescriptor, 3, Register>;

pub type ArgumentSettingHelper_9143 =
    detail_ArgumentSettingHelper_73e3d<CallTrampoline_BaselineDescriptor, 3, Register, Register>;

pub type ArgumentSettingHelper_cf26 =
    detail_ArgumentSettingHelper_55ad9<CallTrampoline_BaselineDescriptor, 3, Register>;

pub type ArgumentSettingHelper_9c56 =
    detail_ArgumentSettingHelper_55ad9<CallTrampoline_BaselineDescriptor, 3, RegisterList>;

pub type ArgumentSettingHelper_cc8a =
    detail_ArgumentSettingHelper_529f3<CallTrampoline_Baseline_CompactDescriptor, 2, RootIndex>;

pub type ArgumentSettingHelper_4d04 =
    detail_ArgumentSettingHelper_73e3d<CallTrampoline_Baseline_CompactDescriptor, 2, RootIndex, Register>;

pub type ArgumentSettingHelper_667c =
    detail_ArgumentSettingHelper_73e3d<CallTrampoline_Baseline_CompactDescriptor, 2, RootIndex, RegisterList>;

pub type ArgumentSettingHelper_8ac9 =
    detail_ArgumentSettingHelper_55ad9<CallTrampoline_Baseline_CompactDescriptor, 2, RootIndex>;

pub type ArgumentSettingHelper_550e =
    detail_ArgumentSettingHelper_529f3<CallTrampoline_Baseline_CompactDescriptor, 2, Register>;

pub type ArgumentSettingHelper_4cfd =
    detail_ArgumentSettingHelper_73e3d<CallTrampoline_Baseline_CompactDescriptor, 2, Register, Register>;

pub type ArgumentSettingHelper_1709 =
    detail_ArgumentSettingHelper_55ad9<CallTrampoline_Baseline_CompactDescriptor, 2, Register>;

pub type ArgumentSettingHelper_5d04 =
    detail_ArgumentSettingHelper_55ad9<CallTrampoline_Baseline_CompactDescriptor, 2, RegisterList>;

pub type ArgumentSettingHelper_6c3c =
    detail_ArgumentSettingHelper_55ad9<CallWithSpread_BaselineDescriptor, 4, RegisterList>;

pub type ArgumentSettingHelper_d55d =
    detail_ArgumentSettingHelper_73e3d<ConstructWithSpread_BaselineDescriptor, 5, RootIndex, RegisterList>;

pub type ArgumentSettingHelper_7187 =
    detail_ArgumentSettingHelper_73e3d<Construct_BaselineDescriptor, 4, RootIndex, RegisterList>;

pub type ArgumentSettingHelper_ForInNextDescriptor_5_0_Operand =
    detail_ArgumentSettingHelper_55ad9<ForInNextDescriptor, 5, Operand>;

impl<Descriptor: Copy, const ArgIndex: i32>
    detail_ArgumentSettingHelper_73e3d<Descriptor, ArgIndex, RootIndex, RegisterList>
{
    #[inline]
    pub unsafe fn Set_BaselineAssembler_ptr_RootIndex_RegisterList<const N: i32>(
        masm: *mut BaselineAssembler,
        arg: RootIndex,
        args: RegisterList,
    ) {
        if N == stack_argument_order::kDefault {
            BaselineAssembler::Push_RootIndex_RegisterList(masm, arg, args);
        } else {
            BaselineAssembler::PushReverse_RootIndex_RegisterList(masm, arg, args);
        }
    }
}

impl<Descriptor: Copy, const ArgIndex: i32> detail_ArgumentSettingHelper_529f3<Descriptor, ArgIndex, RootIndex> {
    #[inline]
    pub unsafe fn Set_RootIndex<const N: i32>(
        masm: *mut BaselineAssembler,
        arg: RootIndex,
        args: Register,
        args_4: Register,
    ) {
        if N == stack_argument_order::kDefault {
            BaselineAssembler::Push_RootIndex_Register_Register(masm, arg, args, args_4);
        } else {
            BaselineAssembler::PushReverse_RootIndex_Register_Register(masm, arg, args, args_4);
        }
    }
}

impl<Descriptor: Copy, const ArgIndex: i32>
    detail_ArgumentSettingHelper_73e3d<Descriptor, ArgIndex, RootIndex, Register>
{
    #[inline]
    pub unsafe fn Set_BaselineAssembler_ptr_RootIndex_Register<const N: i32>(
        masm: *mut BaselineAssembler,
        arg: RootIndex,
        args: Register,
    ) {
        if N == stack_argument_order::kDefault {
            BaselineAssembler::Push_RootIndex_Register(masm, arg, args);
        } else {
            BaselineAssembler::PushReverse_RootIndex_Register(masm, arg, args);
        }
    }
}

impl<Descriptor: Copy, const ArgIndex: i32> detail_ArgumentSettingHelper_55ad9<Descriptor, ArgIndex, RootIndex> {
    #[inline]
    pub unsafe fn Set_RootIndex<const N: i32>(masm: *mut BaselineAssembler, arg: RootIndex) {
        if N == stack_argument_order::kDefault {
            BaselineAssembler::Push_RootIndex(masm, arg);
        } else {
            BaselineAssembler::PushReverse_RootIndex(masm, arg);
        }
    }
}

impl<Descriptor: Copy, const ArgIndex: i32> detail_ArgumentSettingHelper_529f3<Descriptor, ArgIndex, Register> {
    #[inline]
    pub unsafe fn Set<const N: i32>(masm: *mut BaselineAssembler, arg: Register, args: Register, args_4: Register) {
        if N == stack_argument_order::kDefault {
            BaselineAssembler::Push_Register_Register_Register(masm, arg, args, args_4);
        } else {
            BaselineAssembler::PushReverse_Register_Register_Register(masm, arg, args, args_4);
        }
    }
}

impl<Descriptor: Copy, const ArgIndex: i32>
    detail_ArgumentSettingHelper_73e3d<Descriptor, ArgIndex, Register, Register>
{
    #[inline]
    pub unsafe fn Set<const N: i32>(masm: *mut BaselineAssembler, arg: Register, args: Register) {
        if N == stack_argument_order::kDefault {
            BaselineAssembler::baseline_Push_Register_Register_Register_Register_482_54f68(masm, arg, args);
        } else {
            BaselineAssembler::PushReverse_Register_Register(masm, arg, args);
        }
    }
}

impl<Descriptor: Copy, const ArgIndex: i32> detail_ArgumentSettingHelper_55ad9<Descriptor, ArgIndex, Register> {
    #[inline]
    pub unsafe fn Set_Register<const N: i32>(masm: *mut BaselineAssembler, arg: Register) {
        if N == stack_argument_order::kDefault {
            BaselineAssembler::baseline_Push_Register_Register_482_5cb59(masm, arg);
        } else {
            BaselineAssembler::PushReverse_Register(masm, arg);
        }
    }
}

impl<Descriptor: Copy, const ArgIndex: i32> detail_ArgumentSettingHelper_55ad9<Descriptor, ArgIndex, RegisterList> {
    #[inline]
    pub unsafe fn Set_RegisterList<const N: i32>(masm: *mut BaselineAssembler, arg: RegisterList) {
        if N == stack_argument_order::kDefault {
            BaselineAssembler::Push_RegisterList(masm, arg);
        } else {
            BaselineAssembler::PushReverse_RegisterList(masm, arg);
        }
    }
}

impl ArgumentSettingHelper_ForInNextDescriptor_5_0_Operand {
    #[inline]
    pub unsafe fn Set(masm: *mut BaselineAssembler, arg: Operand) {
        if kStackArgumentOrder == stack_argument_order::kDefault {
            BaselineAssembler::Push_Operand(masm, arg);
        } else {
            BaselineAssembler::PushReverse_Operand(masm, arg);
        }
    }
}

pub unsafe fn MoveArgumentsForBuiltin_BaselineAssembler_ptr_Register_Tagged_Smi_i32_2(
    masm: *mut BaselineAssembler,
    args: crate::src::codegen::x64::register_x64::Register,
    args_3: Tagged_Smi,
    args_4: i32,
) {
    CheckArgs_BaselineAssembler_ptr_T_T_T_186::<crate::src::codegen::x64::register_x64::Register, Tagged_Smi, i32>(
        masm, args, args_3, args_4,
    );
    ArgumentSettingHelper_1fe9::Set_BaselineAssembler_ptr_Register_Tagged_Smi_i32(masm, args, args_3, args_4);
    if StaticCallInterfaceDescriptor::<BinaryOp_WithEmbeddedFeedbackOffsetDescriptor>::HasContextParameter::<
        { BinaryOp_WithEmbeddedFeedbackOffsetDescriptor::kNoContext },
    >() {
        BaselineAssembler::LoadContext(masm, CallInterfaceDescriptor::ContextRegister());
    }
}

pub unsafe fn detail_MoveArgumentsForBuiltin_BaselineAssembler_ptr_Register_Register_i32_245_1f90d(
    masm: *mut BaselineAssembler,
    args: Register,
    args_3: crate::src::codegen::x64::register_x64::Register,
    args_4: i32,
) {
    CheckArgs_BaselineAssembler_ptr_T_T_T_186::<Register, crate::src::codegen::x64::register_x64::Register, i32>(
        masm, args, args_3, args_4,
    );
    ArgumentSettingHelper_8b12::detail_Set_BaselineAssembler_ptr_Register_Register_i32_0eab1(
        masm, args, args_3, args_4,
    );
    if StaticCallInterfaceDescriptor::<BinaryOp_WithEmbeddedFeedbackOffsetDescriptor>::HasContextParameter::<
        { BinaryOp_WithEmbeddedFeedbackOffsetDescriptor::kNoContext },
    >() {
        BaselineAssembler::LoadContext(masm, CallInterfaceDescriptor::ContextRegister());
    }
}

pub unsafe fn MoveArgumentsForBuiltin_BaselineAssembler_ptr_Register_Register_u32_245(
    masm: *mut BaselineAssembler,
    args: Register,
    args_3: crate::src::codegen::x64::register_x64::Register,
    args_4: u32,
) {
    CheckArgs_BaselineAssembler_ptr_T_T_T_186::<Register, crate::src::codegen::x64::register_x64::Register, u32>(
        masm, args, args_3, args_4,
    );
    ArgumentSettingHelper_87b4::detail_Set_BaselineAssembler_ptr_Register_Register_u32_98171(
        masm, args, args_3, args_4,
    );
    if StaticCallInterfaceDescriptor::<BinaryOp_BaselineDescriptor>::HasContextParameter::<
        { BinaryOp_BaselineDescriptor::kNoContext },
    >() {
        BaselineAssembler::LoadContext(masm, CallInterfaceDescriptor::ContextRegister());
    }
}

pub unsafe fn MoveArgumentsForBuiltin_1146_Register_i32_Register(
    masm: *mut BaselineAssembler,
    args: crate::src::codegen::x64::register_x64::Register,
    args_3: i32,
    args_4: crate::src::codegen::x64::register_x64::Register,
) {
    CheckArgs_BaselineAssembler_ptr_T_T_T_186::<
        crate::src::codegen::x64::register_x64::Register,
        i32,
        crate::src::codegen::x64::register_x64::Register,
    >(masm, args, args_3, args_4);
    ArgumentSettingHelper_95c9::detail_Set_BaselineAssembler_ptr_Register_i32_Register_70592(
        masm, args, args_3, args_4,
    );
    if StaticCallInterfaceDescriptor::<ArrayDestructureDescriptor>::HasContextParameter::<{ kNoContext }>() {
        BaselineAssembler::LoadContext(masm, CallInterfaceDescriptor::ContextRegister());
    }
}

pub unsafe fn MoveArgumentsForBuiltin_RegisterList<T: Copy, const N: i32, const M: i32, const K: bool>(
    masm: *mut BaselineAssembler,
    args: RegisterList,
) {
    CheckArgs_BaselineAssembler_ptr_T_186::<RegisterList>(masm, args);
    detail_ArgumentSettingHelper_af91f::<T>::Set::<N, M>(masm, args);
    if StaticCallInterfaceDescriptor::<T>::HasContextParameter::<K>() {
        BaselineAssembler::LoadContext(masm, CallInterfaceDescriptor::ContextRegister());
    }
}

pub unsafe fn MoveArgumentsForBuiltin_100_i32_i32(masm: *mut BaselineAssembler, args: i32, args_3: i32) {
    CheckArgs_BaselineAssembler_ptr_T_T_186::<i32, i32>(masm, args, args_3);
    ArgumentSettingHelper_2850::detail_Set_BaselineAssembler_ptr_i32_i32_76be1(masm, args, args_3);
    if StaticCallInterfaceDescriptor::<BaselineLeaveFrameDescriptor>::HasContextParameter::<
        { BaselineLeaveFrameDescriptor::kNoContext },
    >() {
        BaselineAssembler::LoadContext(masm, CallInterfaceDescriptor::ContextRegister());
    }
}

pub unsafe fn MoveArgumentsForBuiltin_99_Register_Register(
    masm: *mut BaselineAssembler,
    args: crate::src::codegen::x64::register_x64::Register,
    args_3: crate::src::codegen::x64::register_x64::Register,
) {
    CheckArgs_BaselineAssembler_ptr_T_T_186::<
        crate::src::codegen::x64::register_x64::Register,
        crate::src::codegen::x64::register_x64::Register,
    >(masm, args, args_3);
    ArgumentSettingHelper_63fb::detail_Set_BaselineAssembler_ptr_Register_Register_90fd0(masm, args, args_3);
    if StaticCallInterfaceDescriptor::<OnStackReplacementDescriptor>::HasContextParameter::<{ kNoContext }>() {
        BaselineAssembler::LoadContext(masm, CallInterfaceDescriptor::ContextRegister());
    }
}

pub unsafe fn MoveArgumentsForBuiltin_97_Register_3700(
    masm: *mut BaselineAssembler,
    args: crate::src::codegen::x64::register_x64::Register,
    args_3: crate::src::codegen::x64::register_x64::Register,
    args_4: crate::src::codegen::x64::register_x64::Register,
    args_5: i32,
    args_6: crate::src::codegen::x64::register_x64::Register,
    args_7: Handle<BytecodeArray>,
) {
    CheckArgs_BaselineAssembler_ptr_T_T_T_T_T_T_186::<
        crate::src::codegen::x64::register_x64::Register,
        crate::src::codegen::x64::register_x64::Register,
        crate::src::codegen::x64::register_x64::Register,
        i32,
        crate::src::codegen::x64::register_x64::Register,
        Handle<BytecodeArray>,
    >(masm, args, args_3, args_4, args_5, args_6, args_7);
    ArgumentSettingHelper_54c6::Set_BaselineAssembler_ptr_Register_Register_Registe(
        masm, args, args_3, args_4, args_5, args_6, args_7,
    );
    if StaticCallInterfaceDescriptor::<BaselineOutOfLinePrologueDescriptor>::HasContextParameter::<
        { BaselineOutOfLinePrologueDescriptor::kNoContext },
    >() {
        BaselineAssembler::LoadContext(masm, CallInterfaceDescriptor::ContextRegister());
    }
}

pub unsafe fn MoveArgumentsForBuiltin_BaselineAssembler_ptr_Register_i32_245<T: Copy, const N: bool>(
    masm: *mut BaselineAssembler,
    args: crate::src::codegen::x64::register_x64::Register,
    args_3: i32,
) {
    CheckArgs_BaselineAssembler_ptr_T_T_186::<crate::src::codegen::x64::register_x64::Register, i32>(
        masm, args, args_3,
    );
    detail_ArgumentSettingHelper_48959::<T, 0, crate::src::codegen::x64::register_x64::Register, i32>::detail_Set_BaselineAssembler_ptr_Register_i32_a2e53(masm, args, args_3);
    if StaticCallInterfaceDescriptor::<T>::HasContextParameter::<N>() {
        BaselineAssembler::LoadContext(masm, CallInterfaceDescriptor::ContextRegister());
    }
}

pub unsafe fn MoveArgumentsForBuiltin_35_Register_u32_b349(
    masm: *mut BaselineAssembler,
    args: Register,
    args_3: u32,
    args_4: Register,
    args_5: u32,
    args_6: RegisterList,
) {
    CheckArgs_Register::<u32, Register, u32, RegisterList>(masm, args, args_3, args_4, args_5, args_6);
    ArgumentSettingHelper_c252::Set_BaselineAssembler_ptr_Register_u32_Register_u32(
        masm, args, args_3, args_4, args_5, args_6,
    );
    if StaticCallInterfaceDescriptor::<CallWithSpread_BaselineDescriptor>::HasContextParameter::<
        { CallWithSpread_BaselineDescriptor::kNoContext },
    >() {
        BaselineAssembler::LoadContext(masm, CallInterfaceDescriptor::ContextRegister());
    }
}

pub unsafe fn MoveArgumentsForBuiltin_BaselineAssembler_ptr_Register_u32_u32_Register(
    masm: *mut BaselineAssembler,
    args: Register,
    args_3: u32,
    args_4: u32,
    args_5: RegisterList,
) {
    CheckArgs_BaselineAssembler_ptr_T_T_T_T_186::<Register, u32, u32, RegisterList>(masm, args, args_3, args_4, args_5);
    ArgumentSettingHelper_7b60::detail_Set_BaselineAssembler_ptr_Register_u32_u32_Register_f6c5e(
        masm, args, args_3, args_4, args_5,
    );
    if StaticCallInterfaceDescriptor::<CallTrampoline_BaselineDescriptor>::HasContextParameter::<
        { CallTrampoline_BaselineDescriptor::kNoContext },
    >() {
        BaselineAssembler::LoadContext(masm, CallInterfaceDescriptor::ContextRegister());
    }
}

pub unsafe fn MoveArgumentsForBuiltin_BaselineAssembler_ptr_Register_u32_RegisterList(
    masm: *mut BaselineAssembler,
    args: Register,
    args_3: u32,
    args_4: RegisterList,
) {
    CheckArgs_BaselineAssembler_ptr_T_T_T_186::<Register, u32, RegisterList>(masm, args, args_3, args_4);
    ArgumentSettingHelper_5e31::Set_BaselineAssembler_ptr_Register_u32_RegisterList::<
        1,
        2,
        { CallTrampoline_Baseline_CompactDescriptor::kStackArgumentOrder },
    >(masm, args, args_3, args_4);
    if StaticCallInterfaceDescriptor::<CallTrampoline_Baseline_CompactDescriptor>::HasContextParameter::<
        { CallTrampoline_Baseline_CompactDescriptor::kNoContext },
    >() {
        BaselineAssembler::LoadContext(masm, CallInterfaceDescriptor::ContextRegister());
    }
}

pub unsafe fn MoveArgumentsForBuiltin_26_Register_u32_c331(
    masm: *mut BaselineAssembler,
    args: Register,
    args_3: u32,
    args_4: u32,
    args_5: Register,
    args_6: Register,
    args_7: Register,
) {
    CheckArgs_BaselineAssembler_ptr_T_T_T_T_T_T_186::<Register, u32, u32, Register, Register, Register>(
        masm, args, args_3, args_4, args_5, args_6, args_7,
    );
    ArgumentSettingHelper_9d0b::Set(masm, args, args_3, args_4, args_5, args_6, args_7);
    if StaticCallInterfaceDescriptor::<CallTrampoline_BaselineDescriptor>::HasContextParameter::<
        { CallTrampoline_BaselineDescriptor::kNoContext },
    >() {
        BaselineAssembler::LoadContext(masm, CallInterfaceDescriptor::ContextRegister());
    }
}

pub unsafe fn MoveArgumentsForBuiltin_26_Register_u32_c7a3(
    masm: *mut BaselineAssembler,
    args: Register,
    args_3: u32,
    args_4: u32,
    args_5: Register,
    args_6: Register,
) {
    CheckArgs_Register::<u32, u32, Register, Register>(masm, args, args_3, args_4, args_5, args_6);
    ArgumentSettingHelper_2e92::Set(masm, args, args_3, args_4, args_5, args_6);
    if StaticCallInterfaceDescriptor::<CallTrampoline_BaselineDescriptor>::HasContextParameter::<
        { CallTrampoline_BaselineDescriptor::kNoContext },
    >() {
        BaselineAssembler::LoadContext(masm, CallInterfaceDescriptor::ContextRegister());
    }
}

pub unsafe fn MoveArgumentsForBuiltin_26_Register_u32_u32_Register(
    masm: *mut BaselineAssembler,
    args: Register,
    args_3: u32,
    args_4: u32,
    args_5: Register,
) {
    CheckArgs_BaselineAssembler_ptr_T_T_T_T_186::<Register, u32, u32, Register>(masm, args, args_3, args_4, args_5);
    ArgumentSettingHelper_6716::detail_Set_BaselineAssembler_ptr_Register_u32_u32_Register_16793(
        masm, args, args_3, args_4, args_5,
    );
    if StaticCallInterfaceDescriptor::<CallTrampoline_BaselineDescriptor>::HasContextParameter::<
        { CallTrampoline_BaselineDescriptor::kNoContext },
    >() {
        BaselineAssembler::LoadContext(masm, CallInterfaceDescriptor::ContextRegister());
    }
}

pub unsafe fn MoveArgumentsForBuiltin_25_Register_u32_1cdd(
    masm: *mut BaselineAssembler,
    args: Register,
    args_3: u32,
    args_4: Register,
    args_5: Register,
    args_6: Register,
) {
    CheckArgs_Register::<u32, Register, Register, Register>(masm, args, args_3, args_4, args_5, args_6);
    ArgumentSettingHelper_8e6b::Set_BaselineAssembler_ptr_Register_u32_Register_Reg(
        masm, args, args_3, args_4, args_5, args_6,
    );
    if StaticCallInterfaceDescriptor::<CallTrampoline_Baseline_CompactDescriptor>::HasContextParameter::<
        { CallTrampoline_Baseline_CompactDescriptor::kNoContext },
    >() {
        BaselineAssembler::LoadContext(masm, CallInterfaceDescriptor::ContextRegister());
    }
}

pub unsafe fn MoveArgumentsForBuiltin_25_Register_u32_3c93(
    masm: *mut BaselineAssembler,
    args: Register,
    args_3: u32,
    args_4: Register,
    args_5: Register,
) {
    CheckArgs_BaselineAssembler_ptr_T_T_T_T_186::<Register, u32, Register, Register>(
        masm, args, args_3, args_4, args_5,
    );
    ArgumentSettingHelper_db74::Set_BaselineAssembler_ptr_Register_u32_Register_Reg(masm, args, args_3, args_4, args_5);
    if StaticCallInterfaceDescriptor::<CallTrampoline_Baseline_CompactDescriptor>::HasContextParameter::<
        { CallTrampoline_Baseline_CompactDescriptor::kNoContext },
    >() {
        BaselineAssembler::LoadContext(masm, CallInterfaceDescriptor::ContextRegister());
    }
}

pub unsafe fn MoveArgumentsForBuiltin_25_Register_u32_Register(
    masm: *mut BaselineAssembler,
    args: Register,
    args_3: u32,
    args_4: Register,
) {
    CheckArgs_BaselineAssembler_ptr_T_T_T_186::<Register, u32, Register>(masm, args, args_3, args_4);
    ArgumentSettingHelper_bff7::Set_BaselineAssembler_ptr_Register_u32_Register(masm, args, args_3, args_4);
    if StaticCallInterfaceDescriptor::<CallTrampoline_Baseline_CompactDescriptor>::HasContextParameter::<
        { CallTrampoline_Baseline_CompactDescriptor::kNoContext },
    >() {
        BaselineAssembler::LoadContext(masm, CallInterfaceDescriptor::ContextRegister());
    }
}

pub unsafe fn MoveArgumentsForBuiltin_20_Register_u32_4792(
    masm: *mut BaselineAssembler,
    args: crate::src::codegen::x64::register_x64::Register,
    args_3: u32,
    args_4: RootIndex,
    args_5: RegisterList,
) {
    CheckArgs_BaselineAssembler_ptr_T_T_T_T_186::<
        crate::src::codegen::x64::register_x64::Register,
        u32,
        RootIndex,
        RegisterList,
    >(masm, args, args_3, args_4, args_5);
    ArgumentSettingHelper_9ed3::detail_Set_BaselineAssembler_ptr_Register_u32_RootIndex_Re_7362d(
        masm, args, args_3, args_4, args_5,
    );
    if StaticCallInterfaceDescriptor::<CallTrampolineDescriptor>::HasContextParameter::<{ kNoContext }>() {
        BaselineAssembler::LoadContext(masm, CallInterfaceDescriptor::ContextRegister());
    }
}

pub unsafe fn MoveArgumentsForBuiltin_24_Register_u32_4e62(
    masm: *mut BaselineAssembler,
    args: Register,
    args_3: u32,
    args_4: u32,
    args_5: RootIndex,
    args_6: Register,
    args_7: Register,
) {
    CheckArgs_BaselineAssembler_ptr_T_T_T_T_T_T_186::<Register, u32, u32, RootIndex, Register, Register>(
        masm, args, args_3, args_4, args_5, args_6, args_7,
    );
    ArgumentSettingHelper_9818::Set_RootIndex(masm, args, args_3, args_4, args_5, args_6, args_7);
    if StaticCallInterfaceDescriptor::<CallTrampoline_BaselineDescriptor>::HasContextParameter::<
        { CallTrampoline_BaselineDescriptor::kNoContext },
    >() {
        BaselineAssembler::LoadContext(masm, CallInterfaceDescriptor::ContextRegister());
    }
}

pub unsafe fn MoveArgumentsForBuiltin_24_Register_u32_092e(
    masm: *mut BaselineAssembler,
    args: Register,
    args_3: u32,
    args_4: u32,
    args_5: RootIndex,
    args_6: Register,
) {
    CheckArgs_Register::<u32, u32, RootIndex, Register>(masm, args, args_3, args_4, args_5, args_6);
    ArgumentSettingHelper_dfdb::detail_Set_BaselineAssembler_ptr_Register_u32_u32_RootInde_6ff42(
        masm, args, args_3, args_4, args_5, args_6,
    );
    if StaticCallInterfaceDescriptor::<CallTrampoline_BaselineDescriptor>::HasContextParameter::<
        { CallTrampoline_BaselineDescriptor::kNoContext },
    >() {
        BaselineAssembler::LoadContext(masm, CallInterfaceDescriptor::ContextRegister());
    }
}

pub unsafe fn MoveArgumentsForBuiltin_24_Register_u32_4d2a(
    masm: *mut BaselineAssembler,
    args: Register,
    args_3: u32,
    args_4: u32,
    args_5: RootIndex,
    args_6: RegisterList,
) {
    CheckArgs_Register::<u32, u32, RootIndex, RegisterList>(masm, args, args_3, args_4, args_5, args_6);
    ArgumentSettingHelper_2471::detail_Set_BaselineAssembler_ptr_Register_u32_u32_RootInde_16bfd(
        masm, args, args_3, args_4, args_5, args_6,
    );
    if StaticCallInterfaceDescriptor::<CallTrampoline_BaselineDescriptor>::HasContextParameter::<
        { CallTrampoline_BaselineDescriptor::kNoContext },
    >() {
        BaselineAssembler::LoadContext(masm, CallInterfaceDescriptor::ContextRegister());
    }
}

pub unsafe fn MoveArgumentsForBuiltin_24_Register_u32_u32_RootIndex(
    masm: *mut BaselineAssembler,
    args: Register,
    args_3: u32,
    args_4: u32,
    args_5: RootIndex,
) {
    CheckArgs_BaselineAssembler_ptr_T_T_T_T_186::<Register, u32, u32, RootIndex>(masm, args, args_3, args_4, args_5);
    ArgumentSettingHelper_c6c5::Set_BaselineAssembler_ptr_Register_u32_u32_RootInde(masm, args, args_3, args_4, args_5);
    if StaticCallInterfaceDescriptor::<CallTrampoline_BaselineDescriptor>::HasContextParameter::<
        { CallTrampoline_BaselineDescriptor::kNoContext },
    >() {
        BaselineAssembler::LoadContext(masm, CallInterfaceDescriptor::ContextRegister());
    }
}

pub unsafe fn MoveArgumentsForBuiltin_23_Register_u32_f096(
    masm: *mut BaselineAssembler,
    args: Register,
    args_3: u32,
    args_4: RootIndex,
    args_5: Register,
    args_6: Register,
) {
    CheckArgs_Register::<u32, RootIndex, Register, Register>(masm, args, args_3, args_4, args_5, args_6);
    ArgumentSettingHelper_e5ef::Set_BaselineAssembler_ptr_Register_u32_RootIndex_Re(
        masm, args, args_3, args_4, args_5, args_6,
    );
    if StaticCallInterfaceDescriptor::<CallTrampoline_Baseline_CompactDescriptor>::HasContextParameter::<
        { CallTrampoline_Baseline_CompactDescriptor::kNoContext },
    >() {
        BaselineAssembler::LoadContext(masm, CallInterfaceDescriptor::ContextRegister());
    }
}

pub unsafe fn MoveArgumentsForBuiltin_23_Register_u32_3822(
    masm: *mut BaselineAssembler,
    args: Register,
    args_3: u32,
    args_4: RootIndex,
    args_5: Register,
) {
    CheckArgs_BaselineAssembler_ptr_T_T_T_T_186::<Register, u32, RootIndex, Register>(
        masm, args, args_3, args_4, args_5,
    );
    ArgumentSettingHelper_ae64::detail_Set_BaselineAssembler_ptr_Register_u32_RootIndex_Re_391fc(
        masm, args, args_3, args_4, args_5,
    );
    if StaticCallInterfaceDescriptor::<CallTrampoline_Baseline_CompactDescriptor>::HasContextParameter::<
        { CallTrampoline_Baseline_CompactDescriptor::kNoContext },
    >() {
        BaselineAssembler::LoadContext(masm, CallInterfaceDescriptor::ContextRegister());
    }
}

pub unsafe fn MoveArgumentsForBuiltin_23_Register_u32_f31e(
    masm: *mut BaselineAssembler,
    args: Register,
    args_3: u32,
    args_4: RootIndex,
    args_5: RegisterList,
) {
    CheckArgs_BaselineAssembler_ptr_T_T_T_T_186::<Register, u32, RootIndex, RegisterList>(
        masm, args, args_3, args_4, args_5,
    );
    ArgumentSettingHelper_009d::detail_Set_BaselineAssembler_ptr_Register_u32_RootIndex_Re_cf02f(
        masm, args, args_3, args_4, args_5,
    );
    if StaticCallInterfaceDescriptor::<CallTrampoline_Baseline_CompactDescriptor>::HasContextParameter::<
        { CallTrampoline_Baseline_CompactDescriptor::kNoContext },
    >() {
        BaselineAssembler::LoadContext(masm, CallInterfaceDescriptor::ContextRegister());
    }
}

pub unsafe fn MoveArgumentsForBuiltin_23_Register_u32_RootIndex(
    masm: *mut BaselineAssembler,
    args: Register,
    args_3: u32,
    args_4: RootIndex,
) {
    CheckArgs_BaselineAssembler_ptr_T_T_T_186::<Register, u32, RootIndex>(masm, args, args_3, args_4);
    ArgumentSettingHelper_5493::Set_BaselineAssembler_ptr_Register_u32_RootIndex(masm, args, args_3, args_4);
    if StaticCallInterfaceDescriptor::<CallTrampoline_Baseline_CompactDescriptor>::HasContextParameter::<
        { CallTrampoline_Baseline_CompactDescriptor::kNoContext },
    >() {
        BaselineAssembler::LoadContext(masm, CallInterfaceDescriptor::ContextRegister());
    }
}

pub unsafe fn MoveArgumentsForBuiltin_514_Register_a5e4(
    masm: *mut BaselineAssembler,
    args: Register,
    args_3: Tagged_Smi,
    args_4: Tagged_TaggedIndex,
) {
    CheckArgs_BaselineAssembler_ptr_T_T_T_186::<Register, Tagged_Smi, Tagged_TaggedIndex>(masm, args, args_3, args_4);
    ArgumentSettingHelper_9699::detail_Set_BaselineAssembler_ptr_Register_Tagged_Smi_Tagge_11c93(
        masm, args, args_3, args_4,
    );
    if StaticCallInterfaceDescriptor::<CloneObjectBaselineDescriptor>::HasContextParameter::<
        { CloneObjectBaselineDescriptor::kNoContext },
    >() {
        BaselineAssembler::LoadContext(masm, CallInterfaceDescriptor::ContextRegister());
    }
}

pub unsafe fn MoveArgumentsForBuiltin_56_Register_25e2(
    masm: *mut BaselineAssembler,
    args: Register,
    args_3: crate::src::codegen::x64::register_x64::Register,
    args_4: Tagged_TaggedIndex,
) {
    CheckArgs_BaselineAssembler_ptr_T_T_T_186::<
        Register,
        crate::src::codegen::x64::register_x64::Register,
        Tagged_TaggedIndex,
    >(masm, args, args_3, args_4);
    ArgumentSettingHelper_931c::detail_Set_BaselineAssembler_ptr_Register_Register_Tagged__f7aa7(
        masm, args, args_3, args_4,
    );
    if StaticCallInterfaceDescriptor::<ConstructForwardAllArgs_BaselineDescriptor>::HasContextParameter::<{ kNoContext }>(
    ) {
        BaselineAssembler::LoadContext(masm, CallInterfaceDescriptor::ContextRegister());
    }
}

pub unsafe fn MoveArgumentsForBuiltin_51_Register_1da7(
    masm: *mut BaselineAssembler,
    args: Register,
    args_3: crate::src::codegen::x64::register_x64::Register,
    args_4: u32,
    args_5: Register,
    args_6: Tagged_TaggedIndex,
    args_7: RootIndex,
    args_8: RegisterList,
) {
    CheckArgs_fea1(masm, args, args_3, args_4, args_5, args_6, args_7, args_8);
    ArgumentSettingHelper_79fc::Set(masm, args, args_3, args_4, args_5, args_6, args_7, args_8);
    if StaticCallInterfaceDescriptor::<ConstructWithSpread_BaselineDescriptor>::HasContextParameter::<
        { ConstructWithSpread_BaselineDescriptor::kNoContext },
    >() {
        BaselineAssembler::LoadContext(masm, CallInterfaceDescriptor::ContextRegister());
    }
}

pub unsafe fn MoveArgumentsForBuiltin_59_Register_d058(
    masm: *mut BaselineAssembler,
    args: Register,
    args_3: crate::src::codegen::x64::register_x64::Register,
    args_4: u32,
    args_5: u32,
    args_6: RootIndex,
    args_7: RegisterList,
) {
    CheckArgs_BaselineAssembler_ptr_T_T_T_T_T_T_186::<
        Register,
        crate::src::codegen::x64::register_x64::Register,
        u32,
        u32,
        RootIndex,
        RegisterList,
    >(masm, args, args_3, args_4, args_5, args_6, args_7);
    ArgumentSettingHelper_3511::Set_BaselineAssembler_ptr_Register_Register_u32_u32(
        masm, args, args_3, args_4, args_5, args_6, args_7,
    );
    if StaticCallInterfaceDescriptor::<Construct_BaselineDescriptor>::HasContextParameter::<
        { Construct_BaselineDescriptor::kNoContext },
    >() {
        BaselineAssembler::LoadContext(masm, CallInterfaceDescriptor::ContextRegister());
    }
}

pub unsafe fn MoveArgumentsForBuiltin_197_Register_i32_Register(
    masm: *mut BaselineAssembler,
    args: Register,
    args_3: i32,
    args_4: crate::src::codegen::x64::register_x64::Register,
) {
    CheckArgs_BaselineAssembler_ptr_T_T_T_186::<Register, i32, crate::src::codegen::x64::register_x64::Register>(
        masm, args, args_3, args_4,
    );
    ArgumentSettingHelper_3ab3::detail_Set_BaselineAssembler_ptr_Register_i32_Register_730ed(
        masm, args, args_3, args_4,
    );
    if StaticCallInterfaceDescriptor::<CopyDataPropertiesWithExcludedPropertiesOnStackDescriptor>::HasContextParameter::<
        { kNoContext },
    >() {
        BaselineAssembler::LoadContext(masm, CallInterfaceDescriptor::ContextRegister());
    }
}

pub unsafe fn detail_MoveArgumentsForBuiltin_BaselineAssembler_ptr_Operand_Tagged_TaggedInde_be89b<
    T: Copy,
    const N: bool,
>(
    masm: *mut BaselineAssembler,
    args: Operand,
    args_3: Tagged_TaggedIndex,
    args_4: Handle<HeapObject>,
    args_5: Tagged_Smi,
) {
    CheckArgs_BaselineAssembler_ptr_T_T_T_T_186::<Operand, Tagged_TaggedIndex, Handle<HeapObject>, Tagged_Smi>(
        masm, args, args_3, args_4, args_5,
    );
    detail_ArgumentSettingHelper_533f9::<T, 0, Operand, Tagged_TaggedIndex, Handle<HeapObject>, Tagged_Smi>::detail_Set_BaselineAssembler_ptr_Operand_Tagged_TaggedInde_dfba7(masm, args, args_3, args_4, args_5);
    if StaticCallInterfaceDescriptor::<T>::HasContextParameter::<N>() {
        BaselineAssembler::LoadContext(masm, CallInterfaceDescriptor::ContextRegister());
    }
}

pub unsafe fn detail_MoveArgumentsForBuiltin_BaselineAssembler_ptr_Register_245_8e307<T: Copy, const N: bool>(
    masm: *mut BaselineAssembler,
    args: Register,
) {
    CheckArgs_BaselineAssembler_ptr_T_186::<Register>(masm, args);
    detail_ArgumentSettingHelper_cdebb::<T, 0, Register>::detail_Set_BaselineAssembler_ptr_Register_75faf(masm, args);
    if StaticCallInterfaceDescriptor::<T>::HasContextParameter::<N>() {
        BaselineAssembler::LoadContext(masm, CallInterfaceDescriptor::ContextRegister());
    }
}

pub unsafe fn MoveArgumentsForBuiltin_1071_Operand_Tagged_TaggedIndex(
    masm: *mut BaselineAssembler,
    args: Operand,
    args_3: Tagged_TaggedIndex,
) {
    CheckArgs_BaselineAssembler_ptr_T_T_186::<Operand, Tagged_TaggedIndex>(masm, args, args_3);
    ArgumentSettingHelper_b379::Set_BaselineAssembler_ptr_Operand_Tagged_TaggedInde(masm, args, args_3);
    if StaticCallInterfaceDescriptor::<CreateEmptyArrayLiteralDescriptor>::HasContextParameter::<{ kNoContext }>() {
        BaselineAssembler::LoadContext(masm, CallInterfaceDescriptor::ContextRegister());
    }
}

pub unsafe fn MoveArgumentsForBuiltin<T: Copy, const N: bool>(masm: *mut BaselineAssembler) {
    CheckArgs(masm);
    if StaticCallInterfaceDescriptor::<T>::HasContextParameter::<N>() {
        BaselineAssembler::LoadContext(masm, CallInterfaceDescriptor::ContextRegister());
    }
}

pub unsafe fn MoveArgumentsForBuiltin_409_Register_RootIndex(
    masm: *mut BaselineAssembler,
    args: Register,
    args_3: RootIndex,
) {
    CheckArgs_BaselineAssembler_ptr_T_T_186::<Register, RootIndex>(masm, args, args_3);
    ArgumentSettingHelper_bbb7::Set_BaselineAssembler_ptr_Register_RootIndex(masm, args, args_3);
    if StaticCallInterfaceDescriptor::<CreateIterResultObjectDescriptor>::HasContextParameter::<
        { CreateIterResultObjectDescriptor::kNoContext },
    >() {
        BaselineAssembler::LoadContext(masm, CallInterfaceDescriptor::ContextRegister());
    }
}

pub unsafe fn detail_MoveArgumentsForBuiltin_BaselineAssembler_ptr_Operand_Tagged_TaggedInde_52773<
    T: Copy,
    const N: bool,
>(
    masm: *mut BaselineAssembler,
    args: Operand,
    args_3: Tagged_TaggedIndex,
    args_4: Handle<ObjectBoilerplateDescription>,
    args_5: Tagged_Smi,
) {
    CheckArgs_BaselineAssembler_ptr_T_T_T_T_186::<
        Operand,
        Tagged_TaggedIndex,
        Handle<ObjectBoilerplateDescription>,
        Tagged_Smi,
    >(masm, args, args_3, args_4, args_5);
    detail_ArgumentSettingHelper_533f9::<
        T,
        0,
        Operand,
        Tagged_TaggedIndex,
        Handle<ObjectBoilerplateDescription>,
        Tagged_Smi,
    >::detail_Set_BaselineAssembler_ptr_Operand_Tagged_TaggedInde_4286b(masm, args, args_3, args_4, args_5);
    if StaticCallInterfaceDescriptor::<T>::HasContextParameter::<N>() {
        BaselineAssembler::LoadContext(masm, CallInterfaceDescriptor::ContextRegister());
    }
}

pub unsafe fn MoveArgumentsForBuiltin_490_Register_a312(
    masm: *mut BaselineAssembler,
    args: Register,
    args_3: Register,
    args_4: crate::src::codegen::x64::register_x64::Register,
    args_5: Tagged_Smi,
    args_6: Tagged_TaggedIndex,
) {
    CheckArgs_Register::<Register, crate::src::codegen::x64::register_x64::Register, Tagged_Smi, Tagged_TaggedIndex>(
        masm, args, args_3, args_4, args_5, args_6,
    );
    ArgumentSettingHelper_68ea::detail_Set_BaselineAssembler_ptr_Register_Register_Registe_650fb(
        masm, args, args_3, args_4, args_5, args_6,
    );
    if StaticCallInterfaceDescriptor::<DefineKeyedOwnBaselineDescriptor>::HasContextParameter::<
        { DefineKeyedOwnBaselineDescriptor::kNoContext },
    >() {
        BaselineAssembler::LoadContext(masm, CallInterfaceDescriptor::ContextRegister());
    }
}

pub unsafe fn MoveArgumentsForBuiltin_BaselineAssembler_ptr_Register_Handle_Name_Regi(
    masm: *mut BaselineAssembler,
    args: Register,
    args_3: Handle<Name>,
    args_4: crate::src::codegen::x64::register_x64::Register,
    args_5: Tagged_TaggedIndex,
) {
    CheckArgs_BaselineAssembler_ptr_T_T_T_T_186::<
        Register,
        Handle<Name>,
        crate::src::codegen::x64::register_x64::Register,
        Tagged_TaggedIndex,
    >(masm, args, args_3, args_4, args_5);
    ArgumentSettingHelper_5cc3::Set_Handle_Name(masm, args, args_3, args_4, args_5);
    if StaticCallInterfaceDescriptor::<StoreBaselineDescriptor>::HasContextParameter::<
        { StoreBaselineDescriptor::kNoContext },
    >() {
        BaselineAssembler::LoadContext(masm, CallInterfaceDescriptor::ContextRegister());
    }
}

pub unsafe fn MoveArgumentsForBuiltin_191_Register_Register_Tagged_Smi(
    masm: *mut BaselineAssembler,
    args: Register,
    args_3: crate::src::codegen::x64::register_x64::Register,
    args_4: Tagged_Smi,
) {
    CheckArgs_BaselineAssembler_ptr_T_T_T_186::<Register, crate::src::codegen::x64::register_x64::Register, Tagged_Smi>(
        masm, args, args_3, args_4,
    );
    ArgumentSettingHelper_8668::detail_Set_BaselineAssembler_ptr_Register_Register_Tagged__65277(
        masm, args, args_3, args_4,
    );
    if StaticCallInterfaceDescriptor::<DeletePropertyDescriptor>::HasContextParameter::<
        { DeletePropertyDescriptor::kNoContext },
    >() {
        BaselineAssembler::LoadContext(masm, CallInterfaceDescriptor::ContextRegister());
    }
}

pub unsafe fn MoveArgumentsForBuiltin_468_Register_93bd(
    masm: *mut BaselineAssembler,
    args: Register,
    args_3: crate::src::codegen::x64::register_x64::Register,
    args_4: Register,
    args_5: Register,
    args_6: Tagged_TaggedIndex,
) {
    CheckArgs_Register::<crate::src::codegen::x64::register_x64::Register, Register, Register, Tagged_TaggedIndex>(
        masm, args, args_3, args_4, args_5, args_6,
    );
    ArgumentSettingHelper_82f4::detail_Set_BaselineAssembler_ptr_Register_Register_Registe_6ae87(
        masm, args, args_3, args_4, args_5, args_6,
    );
    if StaticCallInterfaceDescriptor::<EnumeratedKeyedLoadBaselineDescriptor>::HasContextParameter::<
        { EnumeratedKeyedLoadBaselineDescriptor::kNoContext },
    >() {
        BaselineAssembler::LoadContext(masm, CallInterfaceDescriptor::ContextRegister());
    }
}

pub unsafe fn detail_MoveArgumentsForBuiltin_BaselineAssembler_ptr_Register_Register_i32_245_ad8f9(
    masm: *mut BaselineAssembler,
    args: Register,
    args_3: crate::src::codegen::x64::register_x64::Register,
    args_4: i32,
) {
    CheckArgs_BaselineAssembler_ptr_T_T_T_186::<Register, crate::src::codegen::x64::register_x64::Register, i32>(
        masm, args, args_3, args_4,
    );
    ArgumentSettingHelper_9af4::detail_Set_BaselineAssembler_ptr_Register_Register_i32_e52d2(
        masm, args, args_3, args_4,
    );
    if StaticCallInterfaceDescriptor::<Compare_WithEmbeddedFeedbackOffsetDescriptor>::HasContextParameter::<
        { Compare_WithEmbeddedFeedbackOffsetDescriptor::kNoContext },
    >() {
        BaselineAssembler::LoadContext(masm, CallInterfaceDescriptor::ContextRegister());
    }
}

pub unsafe fn MoveArgumentsForBuiltin_1065_1dd3(
    masm: *mut BaselineAssembler,
    args: Handle<SharedFunctionInfo>,
    args_3: crate::src::codegen::x64::register_x64::Register,
) {
    CheckArgs_BaselineAssembler_ptr_T_T_186::<
        Handle<SharedFunctionInfo>,
        crate::src::codegen::x64::register_x64::Register,
    >(masm, args, args_3);
    ArgumentSettingHelper_fe85::Set_Handle_SharedFunctionInfo(masm, args, args_3);
    if StaticCallInterfaceDescriptor::<FastNewClosureBaselineDescriptor>::HasContextParameter::<
        { FastNewClosureBaselineDescriptor::kNoContext },
    >() {
        BaselineAssembler::LoadContext(masm, CallInterfaceDescriptor::ContextRegister());
    }
}

pub unsafe fn MoveArgumentsForBuiltin_Handle_ScopeInfo<T: Copy>(
    masm: *mut BaselineAssembler,
    args: Handle<ScopeInfo>,
    args_3: u32,
) {
    CheckArgs_BaselineAssembler_ptr_T_T_186::<Handle<ScopeInfo>, u32>(masm, args, args_3);
    detail_ArgumentSettingHelper_48959::<T, 0, Handle<ScopeInfo>, u32>::Set_Handle_ScopeInfo(masm, args, args_3);
    if StaticCallInterfaceDescriptor::<T>::HasContextParameter::<{ kNoContext }>() {
        BaselineAssembler::LoadContext(masm, CallInterfaceDescriptor::ContextRegister());
    }
}

pub unsafe fn MoveArgumentsForBuiltin_BaselineAssembler_ptr_Operand_245<T: Copy>(
    masm: *mut BaselineAssembler,
    args: Operand,
) {
    CheckArgs_BaselineAssembler_ptr_T_186::<Operand>(masm, args);
    detail_ArgumentSettingHelper_cdebb::<T, 0, Operand>::Set_Operand(masm, args);
    if StaticCallInterfaceDescriptor::<T>::HasContextParameter::<{ kNoContext }>() {
        BaselineAssembler::LoadContext(masm, CallInterfaceDescriptor::ContextRegister());
    }
}

pub unsafe fn MoveArgumentsForBuiltin_915_Register_Register(
    masm: *mut BaselineAssembler,
    args: Register,
    args_3: Register,
) {
    CheckArgs_BaselineAssembler_ptr_T_T_186::<Register, Register>(masm, args, args_3);
    ArgumentSettingHelper_562d::detail_Set_BaselineAssembler_ptr_Register_Register_49d15(masm, args, args_3);
    if StaticCallInterfaceDescriptor::<FindNonDefaultConstructorOrConstructDescriptor>::HasContextParameter::<
        { kNoContext },
    >() {
        BaselineAssembler::LoadContext(masm, CallInterfaceDescriptor::ContextRegister());
    }
}

pub unsafe fn MoveArgumentsForBuiltin_1129_u32_2d46(
    masm: *mut BaselineAssembler,
    args: u32,
    args_3: Register,
    args_4: Register,
    args_5: Register,
    args_6: Register,
    args_7: Operand,
) {
    CheckArgs_BaselineAssembler_ptr_T_T_T_T_T_T_186::<u32, Register, Register, Register, Register, Operand>(
        masm, args, args_3, args_4, args_5, args_6, args_7,
    );
    ArgumentSettingHelper_9661::Set_u32(masm, args, args_3, args_4, args_5, args_6, args_7);
    if StaticCallInterfaceDescriptor::<ForInNextDescriptor>::HasContextParameter::<{ kNoContext }>() {
        BaselineAssembler::LoadContext(masm, CallInterfaceDescriptor::ContextRegister());
    }
}

pub unsafe fn MoveArgumentsForBuiltin_734_Register_f62a(
    masm: *mut BaselineAssembler,
    args: crate::src::codegen::x64::register_x64::Register,
    args_3: Tagged_TaggedIndex,
    args_4: Operand,
) {
    CheckArgs_BaselineAssembler_ptr_T_T_T_186::<
        crate::src::codegen::x64::register_x64::Register,
        Tagged_TaggedIndex,
        Operand,
    >(masm, args, args_3, args_4);
    ArgumentSettingHelper_4265::detail_Set_BaselineAssembler_ptr_Register_Tagged_TaggedInd_cb2ce(
        masm, args, args_3, args_4,
    );
    if StaticCallInterfaceDescriptor::<ForInPrepareDescriptor>::HasContextParameter::<{ kNoContext }>() {
        BaselineAssembler::LoadContext(masm, CallInterfaceDescriptor::ContextRegister());
    }
}

pub unsafe fn MoveArgumentsForBuiltin_BaselineAssembler_ptr_Register_Register_Tagged_<T: Copy, const N: bool>(
    masm: *mut BaselineAssembler,
    args: crate::src::codegen::x64::register_x64::Register,
    args_3: crate::src::codegen::x64::register_x64::Register,
    args_4: Tagged_Smi,
) {
    CheckArgs_BaselineAssembler_ptr_T_T_T_186::<
        crate::src::codegen::x64::register_x64::Register,
        crate::src::codegen::x64::register_x64::Register,
        Tagged_Smi,
    >(masm, args, args_3, args_4);
    detail_ArgumentSettingHelper_b735d::<
        T,
        0,
        crate::src::codegen::x64::register_x64::Register,
        crate::src::codegen::x64::register_x64::Register,
        Tagged_Smi,
    >::detail_Set_BaselineAssembler_ptr_Register_Register_Tagged__7c49d(masm, args, args_3, args_4);
    if StaticCallInterfaceDescriptor::<T>::HasContextParameter::<N>() {
        BaselineAssembler::LoadContext(masm, CallInterfaceDescriptor::ContextRegister());
    }
}

pub unsafe fn MoveArgumentsForBuiltin_1132_Register_8b18(
    masm: *mut BaselineAssembler,
    args: Register,
    args_3: Tagged_TaggedIndex,
    args_4: Tagged_TaggedIndex,
) {
    CheckArgs_BaselineAssembler_ptr_T_T_T_186::<Register, Tagged_TaggedIndex, Tagged_TaggedIndex>(
        masm, args, args_3, args_4,
    );
    ArgumentSettingHelper_fa53::detail_Set_BaselineAssembler_ptr_Register_Tagged_TaggedInd_86152(
        masm, args, args_3, args_4,
    );
    if StaticCallInterfaceDescriptor::<GetIteratorBaselineDescriptor>::HasContextParameter::<
        { GetIteratorBaselineDescriptor::kNoContext },
    >() {
        BaselineAssembler::LoadContext(masm, CallInterfaceDescriptor::ContextRegister());
    }
}

pub unsafe fn MoveArgumentsForBuiltin_1128_dc01(
    masm: *mut BaselineAssembler,
    args: Handle<SharedFunctionInfo>,
    args_3: Handle<HeapObject>,
    args_4: u32,
    args_5: Operand,
) {
    CheckArgs_BaselineAssembler_ptr_T_T_T_T_186::<Handle<SharedFunctionInfo>, Handle<HeapObject>, u32, Operand>(
        masm, args, args_3, args_4, args_5,
    );
    ArgumentSettingHelper_0571::Set_Handle_SharedFunctionInfo(masm, args, args_3, args_4, args_5);
    if StaticCallInterfaceDescriptor::<GetTemplateObjectDescriptor>::HasContextParameter::<{ kNoContext }>() {
        BaselineAssembler::LoadContext(masm, CallInterfaceDescriptor::ContextRegister());
    }
}

pub unsafe fn MoveArgumentsForBuiltin_1127_Operand_Tagged_Smi(
    masm: *mut BaselineAssembler,
    args: Operand,
    args_3: Tagged_Smi,
) {
    CheckArgs_BaselineAssembler_ptr_T_T_186::<Operand, Tagged_Smi>(masm, args, args_3);
    ArgumentSettingHelper_fc26::Set_BaselineAssembler_ptr_Operand_Tagged_Smi(masm, args, args_3);
    if StaticCallInterfaceDescriptor::<IncBlockCounterDescriptor>::HasContextParameter::<{ kNoContext }>() {
        BaselineAssembler::LoadContext(masm, CallInterfaceDescriptor::ContextRegister());
    }
}

pub unsafe fn MoveArgumentsForBuiltin_732_Register_Register_u32(
    masm: *mut BaselineAssembler,
    args: Register,
    args_3: crate::src::codegen::x64::register_x64::Register,
    args_4: u32,
) {
    CheckArgs_BaselineAssembler_ptr_T_T_T_186::<Register, crate::src::codegen::x64::register_x64::Register, u32>(
        masm, args, args_3, args_4,
    );
    ArgumentSettingHelper_5a78::detail_Set_BaselineAssembler_ptr_Register_Register_u32_445a9(
        masm, args, args_3, args_4,
    );
    if StaticCallInterfaceDescriptor::<Compare_BaselineDescriptor>::HasContextParameter::<
        { Compare_BaselineDescriptor::kNoContext },
    >() {
        BaselineAssembler::LoadContext(masm, CallInterfaceDescriptor::ContextRegister());
    }
}

pub unsafe fn detail_MoveArgumentsForBuiltin_BaselineAssembler_ptr_Register_245_48ec5<T: Copy, const N: bool>(
    masm: *mut BaselineAssembler,
    args: crate::src::codegen::x64::register_x64::Register,
) {
    CheckArgs_BaselineAssembler_ptr_T_186::<crate::src::codegen::x64::register_x64::Register>(masm, args);
    detail_ArgumentSettingHelper_cdebb::<T, 0, crate::src::codegen::x64::register_x64::Register>::detail_Set_BaselineAssembler_ptr_Register_f451d(masm, args);
    if StaticCallInterfaceDescriptor::<T>::HasContextParameter::<N>() {
        BaselineAssembler::LoadContext(masm, CallInterfaceDescriptor::ContextRegister());
    }
}

pub unsafe fn MoveArgumentsForBuiltin_517_Register_c2aa(
    masm: *mut BaselineAssembler,
    args: crate::src::codegen::x64::register_x64::Register,
    args_3: Register,
    args_4: Tagged_TaggedIndex,
) {
    CheckArgs_BaselineAssembler_ptr_T_T_T_186::<
        crate::src::codegen::x64::register_x64::Register,
        Register,
        Tagged_TaggedIndex,
    >(masm, args, args_3, args_4);
    ArgumentSettingHelper_7232::detail_Set_BaselineAssembler_ptr_Register_Register_Tagged__15a81(
        masm, args, args_3, args_4,
    );
    if StaticCallInterfaceDescriptor::<KeyedHasICBaselineDescriptor>::HasContextParameter::<
        { KeyedHasICBaselineDescriptor::kNoContext },
    >() {
        BaselineAssembler::LoadContext(masm, CallInterfaceDescriptor::ContextRegister());
    }
}

pub unsafe fn MoveArgumentsForBuiltin_467_Register_6fd7(
    masm: *mut BaselineAssembler,
    args: Register,
    args_3: crate::src::codegen::x64::register_x64::Register,
    args_4: Tagged_TaggedIndex,
) {
    CheckArgs_BaselineAssembler_ptr_T_T_T_186::<
        Register,
        crate::src::codegen::x64::register_x64::Register,
        Tagged_TaggedIndex,
    >(masm, args, args_3, args_4);
    ArgumentSettingHelper_ec43::detail_Set_BaselineAssembler_ptr_Register_Register_Tagged__73b41(
        masm, args, args_3, args_4,
    );
    if StaticCallInterfaceDescriptor::<KeyedLoadBaselineDescriptor>::HasContextParameter::<
        { KeyedLoadBaselineDescriptor::kNoContext },
    >() {
        BaselineAssembler::LoadContext(masm, CallInterfaceDescriptor::ContextRegister());
    }
}

pub unsafe fn MoveArgumentsForBuiltin_487_Register_459a(
    masm: *mut BaselineAssembler,
    args: Register,
    args_3: crate::src::codegen::x64::register_x64::Register,
    args_4: crate::src::codegen::x64::register_x64::Register,
    args_5: Tagged_TaggedIndex,
) {
    CheckArgs_BaselineAssembler_ptr_T_T_T_T_186::<
        Register,
        crate::src::codegen::x64::register_x64::Register,
        crate::src::codegen::x64::register_x64::Register,
        Tagged_TaggedIndex,
    >(masm, args, args_3, args_4, args_5);
    ArgumentSettingHelper_40fc::detail_Set_BaselineAssembler_ptr_Register_Register_Registe_1bc9d(
        masm, args, args_3, args_4, args_5,
    );
    if StaticCallInterfaceDescriptor::<StoreBaselineDescriptor>::HasContextParameter::<
        { StoreBaselineDescriptor::kNoContext },
    >() {
        BaselineAssembler::LoadContext(masm, CallInterfaceDescriptor::ContextRegister());
    }
}

pub unsafe fn MoveArgumentsForBuiltin_BaselineAssembler_ptr_Register_Register_Registe(
    masm: *mut BaselineAssembler,
    args: Register,
    args_3: Register,
    args_4: crate::src::codegen::x64::register_x64::Register,
    args_5: Tagged_TaggedIndex,
) {
    CheckArgs_BaselineAssembler_ptr_T_T_T_T_186::<
        Register,
        Register,
        crate::src::codegen::x64::register_x64::Register,
        Tagged_TaggedIndex,
    >(masm, args, args_3, args_4, args_5);
    ArgumentSettingHelper_19a2::detail_Set_BaselineAssembler_ptr_Register_Register_Registe_d04f6(
        masm, args, args_3, args_4, args_5,
    );
    if StaticCallInterfaceDescriptor::<StoreBaselineDescriptor>::HasContextParameter::<
        { StoreBaselineDescriptor::kNoContext },
    >() {
        BaselineAssembler::LoadContext(masm, CallInterfaceDescriptor::ContextRegister());
    }
}

pub unsafe fn detail_MoveArgumentsForBuiltin_BaselineAssembler_ptr_Handle_Name_Tagged_Tagged_54be1(
    masm: *mut BaselineAssembler,
    args: Handle<Name>,
    args_3: Tagged_TaggedIndex,
) {
    CheckArgs_BaselineAssembler_ptr_T_T_186::<Handle<Name>, Tagged_TaggedIndex>(masm, args, args_3);
    ArgumentSettingHelper_403b::detail_Set_BaselineAssembler_ptr_Handle_Name_Tagged_Tagged_8dab2(masm, args, args_3);
    if StaticCallInterfaceDescriptor::<LoadGlobalBaselineDescriptor>::HasContextParameter::<
        { LoadGlobalBaselineDescriptor::kNoContext },
    >() {
        BaselineAssembler::LoadContext(masm, CallInterfaceDescriptor::ContextRegister());
    }
}

pub unsafe fn MoveArgumentsForBuiltin_BaselineAssembler_ptr_Register_Handle_Name_Tagg(
    masm: *mut BaselineAssembler,
    args: Register,
    args_3: Handle<Name>,
    args_4: Tagged_TaggedIndex,
) {
    CheckArgs_BaselineAssembler_ptr_T_T_T_186::<Register, Handle<Name>, Tagged_TaggedIndex>(masm, args, args_3, args_4);
    ArgumentSettingHelper_04fe::detail_Set_BaselineAssembler_ptr_Register_Handle_Name_Tagg_8ded7(
        masm, args, args_3, args_4,
    );
    if StaticCallInterfaceDescriptor::<LoadBaselineDescriptor>::HasContextParameter::<
        { LoadBaselineDescriptor::kNoContext },
    >() {
        BaselineAssembler::LoadContext(masm, CallInterfaceDescriptor::ContextRegister());
    }
}

pub unsafe fn MoveArgumentsForBuiltin_462_Register_a32d(
    masm: *mut BaselineAssembler,
    args: Register,
    args_3: crate::src::codegen::x64::register_x64::Register,
    args_4: Handle<Name>,
    args_5: Tagged_TaggedIndex,
) {
    CheckArgs_BaselineAssembler_ptr_T_T_T_T_186::<
        Register,
        crate::src::codegen::x64::register_x64::Register,
        Handle<Name>,
        Tagged_TaggedIndex,
    >(masm, args, args_3, args_4, args_5);
    ArgumentSettingHelper_a048::Set_BaselineAssembler_ptr_Register_Register_Handle_(masm, args, args_3, args_4, args_5);
    if StaticCallInterfaceDescriptor::<LoadWithReceiverBaselineDescriptor>::HasContextParameter::<
        { LoadWithReceiverBaselineDescriptor::kNoContext },
    >() {
        BaselineAssembler::LoadContext(masm, CallInterfaceDescriptor::ContextRegister());
    }
}

pub unsafe fn detail_MoveArgumentsForBuiltin_BaselineAssembler_ptr_Handle_Name_Tagged_Tagged_e4747(
    masm: *mut BaselineAssembler,
    args: Handle<Name>,
    args_3: Tagged_TaggedIndex,
    args_4: Tagged_TaggedIndex,
) {
    CheckArgs_BaselineAssembler_ptr_T_T_T_186::<Handle<Name>, Tagged_TaggedIndex, Tagged_TaggedIndex>(
        masm, args, args_3, args_4,
    );
    ArgumentSettingHelper_19ac::Set_BaselineAssembler_ptr_Handle_Name_Tagged_Tagged(masm, args, args_3, args_4);
    if StaticCallInterfaceDescriptor::<LookupBaselineDescriptor>::HasContextParameter::<
        { LookupBaselineDescriptor::kNoContext },
    >() {
        BaselineAssembler::LoadContext(masm, CallInterfaceDescriptor::ContextRegister());
    }
}

pub unsafe fn MoveArgumentsForBuiltin_1420_Register_d9b5(
    masm: *mut BaselineAssembler,
    args: crate::src::codegen::x64::register_x64::Register,
    args_3: crate::src::codegen::x64::register_x64::Register,
    args_4: Tagged_Smi,
    args_5: Tagged_TaggedIndex,
) {
    CheckArgs_BaselineAssembler_ptr_T_T_T_T_186::<
        crate::src::codegen::x64::register_x64::Register,
        crate::src::codegen::x64::register_x64::Register,
        Tagged_Smi,
        Tagged_TaggedIndex,
    >(masm, args, args_3, args_4, args_5);
    ArgumentSettingHelper_15a0::detail_Set_BaselineAssembler_ptr_Register_Register_Tagged__d4fee(
        masm, args, args_3, args_4, args_5,
    );
    if StaticCallInterfaceDescriptor::<StoreContextElementBaselineDescriptor>::HasContextParameter::<
        { StoreContextElementBaselineDescriptor::kNoContext },
    >() {
        BaselineAssembler::LoadContext(masm, CallInterfaceDescriptor::ContextRegister());
    }
}

pub unsafe fn MoveArgumentsForBuiltin_1419_Register_Tagged_Smi(
    masm: *mut BaselineAssembler,
    args: crate::src::codegen::x64::register_x64::Register,
    args_3: Tagged_Smi,
) {
    CheckArgs_BaselineAssembler_ptr_T_T_186::<crate::src::codegen::x64::register_x64::Register, Tagged_Smi>(
        masm, args, args_3,
    );
    ArgumentSettingHelper_b78e::Set_BaselineAssembler_ptr_Register_Tagged_Smi::<1>(masm, args, args_3);
    if StaticCallInterfaceDescriptor::<StoreCurrentContextElementBaselineDescriptor>::HasContextParameter::<
        { StoreCurrentContextElementBaselineDescriptor::kNoContext },
    >() {
        BaselineAssembler::LoadContext(masm, CallInterfaceDescriptor::ContextRegister());
    }
}

pub unsafe fn MoveArgumentsForBuiltin_472_Handle_Name_7185(
    masm: *mut BaselineAssembler,
    args: Handle<Name>,
    args_3: crate::src::codegen::x64::register_x64::Register,
    args_4: Tagged_TaggedIndex,
) {
    CheckArgs_BaselineAssembler_ptr_T_T_T_186::<
        Handle<Name>,
        crate::src::codegen::x64::register_x64::Register,
        Tagged_TaggedIndex,
    >(masm, args, args_3, args_4);
    ArgumentSettingHelper_2731::detail_Set_BaselineAssembler_ptr_Handle_Name_Register_Tagg_a8053(
        masm, args, args_3, args_4,
    );
    if StaticCallInterfaceDescriptor::<StoreGlobalBaselineDescriptor>::HasContextParameter::<
        { StoreGlobalBaselineDescriptor::kNoContext },
    >() {
        BaselineAssembler::LoadContext(masm, CallInterfaceDescriptor::ContextRegister());
    }
}

pub unsafe fn MoveArgumentsForBuiltin_416_Register_i32_i32_i32(
    masm: *mut BaselineAssembler,
    args: crate::src::codegen::x64::register_x64::Register,
    args_3: i32,
    args_4: i32,
    args_5: i32,
) {
    CheckArgs_BaselineAssembler_ptr_T_T_T_T_186::<crate::src::codegen::x64::register_x64::Register, i32, i32, i32>(
        masm, args, args_3, args_4, args_5,
    );
    ArgumentSettingHelper_378e::Set(masm, args, args_3, args_4, args_5);
    if StaticCallInterfaceDescriptor::<SuspendGeneratorBaselineDescriptor>::HasContextParameter::<
        { SuspendGeneratorBaselineDescriptor::kNoContext },
    >() {
        BaselineAssembler::LoadContext(masm, CallInterfaceDescriptor::ContextRegister());
    }
}

pub unsafe fn MoveArgumentsForBuiltin_BaselineAssembler_ptr_Register_u32_245<T: Copy, const N: bool>(
    masm: *mut BaselineAssembler,
    args: crate::src::codegen::x64::register_x64::Register,
    args_3: u32,
) {
    CheckArgs_BaselineAssembler_ptr_T_T_186::<crate::src::codegen::x64::register_x64::Register, u32>(
        masm, args, args_3,
    );
    detail_ArgumentSettingHelper_48959::<T, 0, crate::src::codegen::x64::register_x64::Register, u32>::detail_Set_BaselineAssembler_ptr_Register_u32_7f881(masm, args, args_3);
    if StaticCallInterfaceDescriptor::<T>::HasContextParameter::<N>() {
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

pub unsafe fn AllocateBuffer(bytecodes: DirectHandle<BytecodeArray>) -> unique_ptr_AssemblerBuffer {
    let mut estimated_size = CheckedNumeric::<i32>::new();
    estimated_size = BaselineCompiler::EstimateInstructionSize(bytecodes.internal_op_deref_const_6bcd5());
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
        shared_function_info: Handle<SharedFunctionInfo>,
        bytecode: Handle<BytecodeArray>,
    ) {
        (*this).local_isolate_ = local_isolate;
        (*this).stats_ = LocalIsolate::runtime_call_stats(local_isolate);
        (*this).shared_function_info_ = shared_function_info;
        (*this).interpreter_data_ = Handle::<HeapObject>::new();
        (*this).bytecode_ = bytecode;
        Zone::ctor(&raw mut (*this).zone_, LocalIsolate::allocator(local_isolate), c"BaselineCompiler".as_ptr());
        MacroAssembler::internal_ctor_Isolate_ptr_variant_Zone_ptr_AccountingAllocato_79d6d(
            &raw mut (*this).masm_,
            LocalIsolate::GetMainThreadIsolateUnsafe(local_isolate),
            variant_Zone_ptr_AccountingAllocator_ptr::__Cr_new_T_1199_190ad(&raw mut (*this).zone_),
            BaselineAssemblerOptions(LocalIsolate::GetMainThreadIsolateUnsafe(local_isolate)),
            StrongAlias::<CodeObjectRequiredTag, bool>::base_new_T_68e01(false),
            AllocateBuffer(DirectHandle::<BytecodeArray>::internal_new_T_674_f08ef(bytecode)),
        );
        (*this).basm_ = BaselineAssembler::new(&raw mut (*this).masm_);
        BytecodeArrayIterator::ctor(&raw mut (*this).iterator_, (*this).bytecode_, 0);
        (*this).bytecode_offset_table_builder_ = BytecodeOffsetTableBuilder::new();
        (*this).allow_sparkplug_plus_ =
            (*v8_flags.p()).sparkplug_plus.to_bool() && LocalIsolate::is_short_builtin_calls_enabled(local_isolate);
        (*this).labels_ = Zone::AllocateArray::<Label>(
            &raw mut (*this).zone_,
            BytecodeArray::length((*this).bytecode_.internal_op_arrow_const_e867b().op_arrow()) as usize,
        );
        BitVector::ctor_i32(
            &raw mut (*this).label_tags_,
            2i32.wrapping_mul(BytecodeArray::length((*this).bytecode_.internal_op_arrow_const_e867b().op_arrow())),
            &raw mut (*this).zone_,
        );
        // Empirically determined expected size of the offset table at the 95th %ile,
        // based on the size of the bytecode, to be:
        //
        //   16 + (bytecode size) / 4
        BytecodeOffsetTableBuilder::Reserve(
            &raw mut (*this).bytecode_offset_table_builder_,
            bit_ceil_usize(16i32.wrapping_add(
                HeapObject::Size((*this).bytecode_.internal_op_arrow_const_e867b().op_arrow() as *const HeapObject) / 4,
            ) as usize),
        );
    }

    pub unsafe fn GenerateCode(this: *mut Self) {
        {
            // Mark exception handlers as valid indirect jump targets. This is required
            // when CFI is enabled, to allow indirect jumps into baseline code.
            rt::local!(table, HandlerTable);
            HandlerTable::ctor_Tagged_BytecodeArray(table, (*this).bytecode_.internal_op_deref_const_a21ff());
            let mut i: u32 = 0;
            while i < HandlerTable::NumberOfRangeEntries(table) {
                Self::MarkIndirectJumpTarget(this, HandlerTable::GetRangeHandler(table, i));
                i = i.wrapping_add(1);
            }
            while !BytecodeArrayIterator::done(&raw const (*this).iterator_) {
                Self::PreVisitSingleBytecode(this);
                BytecodeArrayIterator::Advance(&raw mut (*this).iterator_);
            }
            BytecodeArrayIterator::Reset(&raw mut (*this).iterator_);
        }
        // No code generated yet.
        (*this).basm_.CodeEntry();
        Self::Prologue(this);
        Self::AddPosition(this);
        while !BytecodeArrayIterator::done(&raw const (*this).iterator_) {
            Self::VisitSingleBytecode(this);
            Self::AddPosition(this);
            BytecodeArrayIterator::Advance(&raw mut (*this).iterator_);
        }
    }

    pub unsafe fn Build(this: *mut Self) -> MaybeHandle<Code> {
        let mut desc = CodeDesc::new();
        BaselineAssembler::GetCode(&raw mut (*this).basm_, (*this).local_isolate_, &raw mut desc);
        // Allocate the bytecode offset table.
        let bytecode_offset_table = BytecodeOffsetTableBuilder::ToBytecodeOffsetTable_LocalIsolate(
            &raw mut (*this).bytecode_offset_table_builder_,
            (*this).local_isolate_,
        );
        rt::local!(code_builder, Factory_CodeBuilder);
        Factory_CodeBuilder::ctor_LocalIsolate_ptr(
            code_builder,
            (*this).local_isolate_,
            &raw const desc,
            code_kind::BASELINE,
        );
        Factory_CodeBuilder::set_bytecode_offset_table(code_builder, bytecode_offset_table);
        if SharedFunctionInfo::HasInterpreterData(
            (*this).shared_function_info_.internal_op_arrow_const_e867b().op_arrow(),
            IsolateForSandbox::new_LocalIsolate((*this).local_isolate_),
        ) {
            // The SFI lives inside the sandbox and may have been mutated between the
            // main-thread snapshot of |bytecode_| and this background-thread re-read.
            // Refuse to bake a foreign InterpreterData (whose bytecode_array() does
            // not match the snapshot) into the trusted Code object.
            let interpreter_data = Handle::<InterpreterData>::new_T_LocalIsolate_ptr(
                SharedFunctionInfo::interpreter_data(
                    (*this).shared_function_info_.internal_op_arrow_const_e867b().op_arrow(),
                    IsolateForSandbox::new_LocalIsolate((*this).local_isolate_),
                ),
                (*this).local_isolate_,
            );
            let _cmp = base_CmpEQImpl_T_T_424_f7a63::<BytecodeArray, BytecodeArray>(
                InterpreterData::bytecode_array(interpreter_data.internal_op_arrow_const_e867b().op_arrow()),
                (*this).bytecode_.internal_op_deref_const_a21ff(),
            );
            rt::check!(_cmp, V8_Fatal, c"interpreter_data->bytecode_array() == *bytecode_");
            Factory_CodeBuilder::set_interpreter_data(
                code_builder,
                Handle_30dd::new_T_172::<InterpreterData>(interpreter_data),
            );
        } else {
            Factory_CodeBuilder::set_interpreter_data(
                code_builder,
                Handle_30dd::new_T_172::<BytecodeArray>((*this).bytecode_),
            );
        }
        Factory_CodeBuilder::set_parameter_count(
            code_builder,
            BytecodeArray::parameter_count((*this).bytecode_.internal_op_arrow_const_e867b().op_arrow()),
        );
        Factory_CodeBuilder::TryBuild(code_builder)
    }

    pub unsafe fn EstimateInstructionSize(bytecode: internal_Tagged_c3d49<BytecodeArray>) -> CheckedNumeric<i32> {
        op_mul_CheckedNumeric_i32_i32(
            CheckedNumeric::<i32>::new_i32(BytecodeArray::length(bytecode.op_arrow())),
            kAverageBytecodeToInstructionRatio,
        )
    }

    /// Register operands.
    pub unsafe fn RegisterOperand(this: *mut Self, operand_index: i32) -> Register {
        BytecodeArrayIterator::GetRegisterOperand(Self::iterator(this), operand_index)
    }

    pub unsafe fn LoadRegister(
        this: *mut Self,
        output: crate::src::codegen::x64::register_x64::Register,
        operand_index: i32,
    ) {
        BaselineAssembler::LoadRegister(&raw mut (*this).basm_, output, Self::RegisterOperand(this, operand_index));
    }

    pub unsafe fn StoreRegister(
        this: *mut Self,
        operand_index: i32,
        value: crate::src::codegen::x64::register_x64::Register,
    ) {
        BaselineAssembler::baseline_Move_Register_Register_98329(
            &raw mut (*this).basm_,
            Self::RegisterOperand(this, operand_index),
            value,
        );
    }

    pub unsafe fn StoreRegisterPair(
        this: *mut Self,
        operand_index: i32,
        val0: crate::src::codegen::x64::register_x64::Register,
        val1: crate::src::codegen::x64::register_x64::Register,
    ) {
        let mut reg0 = Register::new(Register::kInvalidIndex);
        let mut reg1 = Register::new(Register::kInvalidIndex);
        let mut t_2 = BytecodeArrayIterator::GetRegisterPairOperand(Self::iterator(this), operand_index);
        __Cr_tuple_Register_ref_Register_ref_bc214::op_assign_Register_Register_0(
            &mut tie_Register_Register(&raw mut reg0, &raw mut reg1),
            &raw mut t_2,
        );
        BaselineAssembler::StoreRegister(&raw mut (*this).basm_, reg0, val0);
        BaselineAssembler::StoreRegister(&raw mut (*this).basm_, reg1, val1);
    }

    /// Constant pool operands.
    pub unsafe fn Constant<Type: Copy>(this: *mut Self, operand_index: i32) -> Handle<Type> {
        internal_Cast_T_SourceLocation_520_d4b93::<Object, Type>(
            BytecodeArrayIterator::GetConstantForOperand_LocalIsolate_ptr(
                Self::iterator(this),
                operand_index,
                (*this).local_isolate_,
            ),
            SourceLocation::CurrentIfDebug(),
        )
    }

    /// Call helpers.
    pub unsafe fn CallBuiltin_Register_Tagged_Smi_i32_743<const kBuiltin: i32>(
        this: *mut Self,
        args: crate::src::codegen::x64::register_x64::Register,
        args_2: Tagged_Smi,
        args_3: i32,
    ) {
        MoveArgumentsForBuiltin_BaselineAssembler_ptr_Register_Tagged_Smi_i32_2(
            &raw mut (*this).basm_,
            args,
            args_2,
            args_3,
        );
        BaselineAssembler::CallBuiltin(&raw mut (*this).basm_, kBuiltin);
    }

    pub unsafe fn baseline_CallBuiltin_Register_Register_i32_743_99c59<const kBuiltin: i32>(
        this: *mut Self,
        args: Register,
        args_2: crate::src::codegen::x64::register_x64::Register,
        args_3: i32,
    ) {
        detail_MoveArgumentsForBuiltin_BaselineAssembler_ptr_Register_Register_i32_245_1f90d(
            &raw mut (*this).basm_,
            args,
            args_2,
            args_3,
        );
        BaselineAssembler::CallBuiltin(&raw mut (*this).basm_, kBuiltin);
    }

    pub unsafe fn CallBuiltin_Register_Register_u32_743<const kBuiltin: i32>(
        this: *mut Self,
        args: Register,
        args_2: crate::src::codegen::x64::register_x64::Register,
        args_3: u32,
    ) {
        MoveArgumentsForBuiltin_BaselineAssembler_ptr_Register_Register_u32_245(
            &raw mut (*this).basm_,
            args,
            args_2,
            args_3,
        );
        BaselineAssembler::CallBuiltin(&raw mut (*this).basm_, kBuiltin);
    }

    pub unsafe fn CallBuiltin_RegisterList<T: Copy, const kBuiltin: i32, const N: i32, const M: i32, const K: bool>(
        this: *mut Self,
        args: RegisterList,
    ) {
        MoveArgumentsForBuiltin_RegisterList::<T, N, M, K>(&raw mut (*this).basm_, args);
        BaselineAssembler::CallBuiltin(&raw mut (*this).basm_, kBuiltin);
    }

    pub unsafe fn CallBuiltin_Register_i32_743<T: Copy, const kBuiltin: i32, const N: bool>(
        this: *mut Self,
        args: crate::src::codegen::x64::register_x64::Register,
        args_2: i32,
    ) {
        MoveArgumentsForBuiltin_BaselineAssembler_ptr_Register_i32_245::<T, N>(&raw mut (*this).basm_, args, args_2);
        BaselineAssembler::CallBuiltin(&raw mut (*this).basm_, kBuiltin);
    }

    pub unsafe fn CallBuiltin_Register_u32_u32_RegisterList_743<const kBuiltin: i32>(
        this: *mut Self,
        args: Register,
        args_2: u32,
        args_3: u32,
        args_4: RegisterList,
    ) {
        MoveArgumentsForBuiltin_BaselineAssembler_ptr_Register_u32_u32_Register(
            &raw mut (*this).basm_,
            args,
            args_2,
            args_3,
            args_4,
        );
        BaselineAssembler::CallBuiltin(&raw mut (*this).basm_, kBuiltin);
    }

    pub unsafe fn CallBuiltin_Register_u32_RegisterList_743<const kBuiltin: i32>(
        this: *mut Self,
        args: Register,
        args_2: u32,
        args_3: RegisterList,
    ) {
        MoveArgumentsForBuiltin_BaselineAssembler_ptr_Register_u32_RegisterList(
            &raw mut (*this).basm_,
            args,
            args_2,
            args_3,
        );
        BaselineAssembler::CallBuiltin(&raw mut (*this).basm_, kBuiltin);
    }

    pub unsafe fn CallBuiltin_Operand_Tagged_TaggedIndex_Handle_HeapObject_Ta<
        T: Copy,
        const kBuiltin: i32,
        const N: bool,
    >(
        this: *mut Self,
        args: Operand,
        args_2: Tagged_TaggedIndex,
        args_3: Handle<HeapObject>,
        args_4: Tagged_Smi,
    ) {
        detail_MoveArgumentsForBuiltin_BaselineAssembler_ptr_Operand_Tagged_TaggedInde_be89b::<T, N>(
            &raw mut (*this).basm_,
            args,
            args_2,
            args_3,
            args_4,
        );
        BaselineAssembler::CallBuiltin(&raw mut (*this).basm_, kBuiltin);
    }

    pub unsafe fn baseline_CallBuiltin_Register_743_835f3<T: Copy, const kBuiltin: i32, const N: bool>(
        this: *mut Self,
        args: Register,
    ) {
        detail_MoveArgumentsForBuiltin_BaselineAssembler_ptr_Register_245_8e307::<T, N>(&raw mut (*this).basm_, args);
        BaselineAssembler::CallBuiltin(&raw mut (*this).basm_, kBuiltin);
    }

    pub unsafe fn CallBuiltin<T: Copy, const kBuiltin: i32, const N: bool>(this: *mut Self) {
        MoveArgumentsForBuiltin::<T, N>(&raw mut (*this).basm_);
        BaselineAssembler::CallBuiltin(&raw mut (*this).basm_, kBuiltin);
    }

    pub unsafe fn CallBuiltin_Operand_Tagged_TaggedIndex_Handle_ObjectBoilerp<
        T: Copy,
        const kBuiltin: i32,
        const N: bool,
    >(
        this: *mut Self,
        args: Operand,
        args_2: Tagged_TaggedIndex,
        args_3: Handle<ObjectBoilerplateDescription>,
        args_4: Tagged_Smi,
    ) {
        detail_MoveArgumentsForBuiltin_BaselineAssembler_ptr_Operand_Tagged_TaggedInde_52773::<T, N>(
            &raw mut (*this).basm_,
            args,
            args_2,
            args_3,
            args_4,
        );
        BaselineAssembler::CallBuiltin(&raw mut (*this).basm_, kBuiltin);
    }

    pub unsafe fn CallBuiltin_Register_Handle_Name_Register_Tagged_TaggedInde<const kBuiltin: i32>(
        this: *mut Self,
        args: Register,
        args_2: Handle<Name>,
        args_3: crate::src::codegen::x64::register_x64::Register,
        args_4: Tagged_TaggedIndex,
    ) {
        MoveArgumentsForBuiltin_BaselineAssembler_ptr_Register_Handle_Name_Regi(
            &raw mut (*this).basm_,
            args,
            args_2,
            args_3,
            args_4,
        );
        BaselineAssembler::CallBuiltin(&raw mut (*this).basm_, kBuiltin);
    }

    pub unsafe fn baseline_CallBuiltin_Register_Register_i32_743_298db<const kBuiltin: i32>(
        this: *mut Self,
        args: Register,
        args_2: crate::src::codegen::x64::register_x64::Register,
        args_3: i32,
    ) {
        detail_MoveArgumentsForBuiltin_BaselineAssembler_ptr_Register_Register_i32_245_ad8f9(
            &raw mut (*this).basm_,
            args,
            args_2,
            args_3,
        );
        BaselineAssembler::CallBuiltin(&raw mut (*this).basm_, kBuiltin);
    }

    pub unsafe fn CallBuiltin_Handle_ScopeInfo<T: Copy, const kBuiltin: i32>(
        this: *mut Self,
        args: Handle<ScopeInfo>,
        args_2: u32,
    ) {
        MoveArgumentsForBuiltin_Handle_ScopeInfo::<T>(&raw mut (*this).basm_, args, args_2);
        BaselineAssembler::CallBuiltin(&raw mut (*this).basm_, kBuiltin);
    }

    pub unsafe fn CallBuiltin_Operand_743<T: Copy, const kBuiltin: i32>(this: *mut Self, args: Operand) {
        MoveArgumentsForBuiltin_BaselineAssembler_ptr_Operand_245::<T>(&raw mut (*this).basm_, args);
        BaselineAssembler::CallBuiltin(&raw mut (*this).basm_, kBuiltin);
    }

    pub unsafe fn CallBuiltin_Register_Register_Tagged_Smi_743<T: Copy, const kBuiltin: i32, const N: bool>(
        this: *mut Self,
        args: crate::src::codegen::x64::register_x64::Register,
        args_2: crate::src::codegen::x64::register_x64::Register,
        args_3: Tagged_Smi,
    ) {
        MoveArgumentsForBuiltin_BaselineAssembler_ptr_Register_Register_Tagged_::<T, N>(
            &raw mut (*this).basm_,
            args,
            args_2,
            args_3,
        );
        BaselineAssembler::CallBuiltin(&raw mut (*this).basm_, kBuiltin);
    }

    pub unsafe fn baseline_CallBuiltin_Register_743_98e3d<T: Copy, const kBuiltin: i32, const N: bool>(
        this: *mut Self,
        args: crate::src::codegen::x64::register_x64::Register,
    ) {
        detail_MoveArgumentsForBuiltin_BaselineAssembler_ptr_Register_245_48ec5::<T, N>(&raw mut (*this).basm_, args);
        BaselineAssembler::CallBuiltin(&raw mut (*this).basm_, kBuiltin);
    }

    pub unsafe fn CallBuiltin_Register_Register_Register_Tagged_TaggedIndex_7<const kBuiltin: i32>(
        this: *mut Self,
        args: Register,
        args_2: Register,
        args_3: crate::src::codegen::x64::register_x64::Register,
        args_4: Tagged_TaggedIndex,
    ) {
        MoveArgumentsForBuiltin_BaselineAssembler_ptr_Register_Register_Registe(
            &raw mut (*this).basm_,
            args,
            args_2,
            args_3,
            args_4,
        );
        BaselineAssembler::CallBuiltin(&raw mut (*this).basm_, kBuiltin);
    }

    pub unsafe fn CallBuiltin_Handle_Name_Tagged_TaggedIndex_743<const kBuiltin: i32>(
        this: *mut Self,
        args: Handle<Name>,
        args_2: Tagged_TaggedIndex,
    ) {
        detail_MoveArgumentsForBuiltin_BaselineAssembler_ptr_Handle_Name_Tagged_Tagged_54be1(
            &raw mut (*this).basm_,
            args,
            args_2,
        );
        BaselineAssembler::CallBuiltin(&raw mut (*this).basm_, kBuiltin);
    }

    pub unsafe fn CallBuiltin_Register_Handle_Name_Tagged_TaggedIndex_743<const kBuiltin: i32>(
        this: *mut Self,
        args: Register,
        args_2: Handle<Name>,
        args_3: Tagged_TaggedIndex,
    ) {
        MoveArgumentsForBuiltin_BaselineAssembler_ptr_Register_Handle_Name_Tagg(
            &raw mut (*this).basm_,
            args,
            args_2,
            args_3,
        );
        BaselineAssembler::CallBuiltin(&raw mut (*this).basm_, kBuiltin);
    }

    pub unsafe fn CallBuiltin_Handle_Name_Tagged_TaggedIndex_Tagged_TaggedInd<const kBuiltin: i32>(
        this: *mut Self,
        args: Handle<Name>,
        args_2: Tagged_TaggedIndex,
        args_3: Tagged_TaggedIndex,
    ) {
        detail_MoveArgumentsForBuiltin_BaselineAssembler_ptr_Handle_Name_Tagged_Tagged_e4747(
            &raw mut (*this).basm_,
            args,
            args_2,
            args_3,
        );
        BaselineAssembler::CallBuiltin(&raw mut (*this).basm_, kBuiltin);
    }

    pub unsafe fn CallBuiltin_Register_u32_743<T: Copy, const kBuiltin: i32, const N: bool>(
        this: *mut Self,
        args: crate::src::codegen::x64::register_x64::Register,
        args_2: u32,
    ) {
        MoveArgumentsForBuiltin_BaselineAssembler_ptr_Register_u32_245::<T, N>(&raw mut (*this).basm_, args, args_2);
        BaselineAssembler::CallBuiltin(&raw mut (*this).basm_, kBuiltin);
    }

    pub unsafe fn CallRuntime_FunctionId_T_Register_770<T: Copy>(
        this: *mut Self,
        function: Runtime_FunctionId,
        args: Handle<T>,
        args_3: crate::src::codegen::x64::register_x64::Register,
    ) {
        BaselineAssembler::LoadContext(&raw mut (*this).basm_, kContextRegister);
        let nargs = BaselineAssembler::Push_T_Register_482::<T>(&raw mut (*this).basm_, args, args_3);
        BaselineAssembler::CallRuntime(&raw mut (*this).basm_, function, nargs);
    }

    pub unsafe fn CallRuntime_FunctionId_T_770<T: Copy>(
        this: *mut Self,
        function: Runtime_FunctionId,
        args: Handle<T>,
    ) {
        BaselineAssembler::LoadContext(&raw mut (*this).basm_, kContextRegister);
        let nargs = BaselineAssembler::Push_T_482::<T>(&raw mut (*this).basm_, args);
        BaselineAssembler::CallRuntime(&raw mut (*this).basm_, function, nargs);
    }

    /// Emits an inlined Smi Add/Sub/And/Or/Xor/ShiftRight followed by a slow-path
    /// call to |kSmiBuiltin|.
    pub unsafe fn baseline_TryEmitInlineSmiBinaryOperation_Type_i32_Register_Tagged_Smi_1502_c9c65<
        const kOperation: u8,
        const kSmiBuiltin: i32,
        const kGenericBuiltin: i32,
    >(
        this: *mut Self,
        feedback_type: BinaryOperationFeedback_Type,
        feedback_index_offset: i32,
        lhs: crate::src::codegen::x64::register_x64::Register,
        rhs: Tagged_Smi,
    ) -> bool {
        if !(*v8_flags.p()).sparkplug_inline_smi.to_bool() || feedback_type != BinaryOperationFeedback::kSignedSmall {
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
            kOperation,
            &raw mut slow,
            Label::kNear,
        );
        BaselineAssembler::Jump(&raw mut (*this).basm_, &raw mut done, Label::kNear);
        BaselineAssembler::Bind(&raw mut (*this).basm_, &raw mut slow);
        if (*this).allow_sparkplug_plus_ {
            Self::CallBuiltin_Register_Tagged_Smi_i32_743::<kSmiBuiltin>(this, lhs, rhs, feedback_index_offset);
        } else {
            Self::CallBuiltin_Register_Tagged_Smi_i32_743::<kGenericBuiltin>(this, lhs, rhs, feedback_index_offset);
        }
        BaselineAssembler::Bind(&raw mut (*this).basm_, &raw mut done);
        true
    }

    pub unsafe fn baseline_TryEmitInlineSmiBinaryOperation_Type_i32_Register_Tagged_Smi_1502_302df<
        const kOperation: u8,
        const kSmiBuiltin: i32,
        const kGenericBuiltin: i32,
    >(
        this: *mut Self,
        feedback_type: BinaryOperationFeedback_Type,
        feedback_index_offset: i32,
        lhs: crate::src::codegen::x64::register_x64::Register,
        rhs: Tagged_Smi,
    ) -> bool {
        if !(*v8_flags.p()).sparkplug_inline_smi.to_bool() || feedback_type != BinaryOperationFeedback::kSignedSmall {
            return false;
        }
        let mut slow = Label::new();
        let mut done = Label::new();
        BaselineAssembler::JumpIfNotSmi(&raw mut (*this).basm_, lhs, &raw mut slow, Label::kNear);
        BaselineAssembler::SmiBitwiseOp(&raw mut (*this).basm_, lhs, rhs, kOperation);
        BaselineAssembler::Jump(&raw mut (*this).basm_, &raw mut done, Label::kNear);
        BaselineAssembler::Bind(&raw mut (*this).basm_, &raw mut slow);
        if (*this).allow_sparkplug_plus_ {
            Self::CallBuiltin_Register_Tagged_Smi_i32_743::<kSmiBuiltin>(this, lhs, rhs, feedback_index_offset);
        } else {
            Self::CallBuiltin_Register_Tagged_Smi_i32_743::<kGenericBuiltin>(this, lhs, rhs, feedback_index_offset);
        }
        BaselineAssembler::Bind(&raw mut (*this).basm_, &raw mut done);
        true
    }

    /// Emits an inlined Smi Inc/Dec for |kOperation|, followed by a slow-path
    /// call to |kSmiBuiltin|. Returns false without emitting anything when
    /// inlining is disabled or when the compile-time embedded feedback hint is not
    /// exactly kSignedSmall.
    pub unsafe fn TryEmitInlineSmiUnary<const kOperation: u8, const kSmiBuiltin: i32, const kGenericBuiltin: i32>(
        this: *mut Self,
        feedback_type: BinaryOperationFeedback_Type,
        feedback_index_offset: i32,
    ) -> bool {
        if !(*v8_flags.p()).sparkplug_inline_smi.to_bool() {
            return false;
        }
        if feedback_type != BinaryOperationFeedback::kSignedSmall {
            return false;
        }
        let kDelta: i32 = if kOperation == operation::kIncrement { 1 } else { -1 };
        let mut slow = Label::new();
        let mut done = Label::new();
        BaselineAssembler::JumpIfNotSmi(
            &raw mut (*this).basm_,
            kInterpreterAccumulatorRegister,
            &raw mut slow,
            Label::kNear,
        );
        // Smi overflow bails out so that the stub records kNumber for the patcher.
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
            Self::CallBuiltin_Register_i32_743::<
                UnaryOp_WithEmbeddedFeedbackOffsetDescriptor,
                kSmiBuiltin,
                { UnaryOp_WithEmbeddedFeedbackOffsetDescriptor::kNoContext },
            >(this, kInterpreterAccumulatorRegister, feedback_index_offset);
        } else {
            Self::CallBuiltin_Register_i32_743::<
                UnaryOp_WithEmbeddedFeedbackOffsetDescriptor,
                kGenericBuiltin,
                { UnaryOp_WithEmbeddedFeedbackOffsetDescriptor::kNoContext },
            >(this, kInterpreterAccumulatorRegister, feedback_index_offset);
        }
        BaselineAssembler::Bind(&raw mut (*this).basm_, &raw mut done);
        true
    }

    pub unsafe fn BuildCall<const N: i32, const M: i32>(
        this: *mut Self,
        slot: u32,
        arg_count: u32,
        args: RegisterList,
    ) {
        let mut bitfield: u32 = 0;
        if CallTrampoline_Baseline_CompactDescriptor::EncodeBitField(arg_count, slot as usize, &raw mut bitfield) {
            Self::CallBuiltin_Register_u32_RegisterList_743::<N>(
                this,
                /* kFunction */ Self::RegisterOperand(this, 0),
                /* kActualArgumentsCount | kSlot */ bitfield,
                args,
            ); // Arguments
        } else {
            Self::CallBuiltin_Register_u32_u32_RegisterList_743::<M>(
                this,
                /* kFunction */ Self::RegisterOperand(this, 0),
                /* kActualArgumentsCount */ arg_count,
                /* kSlot */ slot,
                args,
            ); // Arguments
        }
    }

    pub unsafe fn ConstantSmi(this: *mut Self, operand_index: i32) -> Tagged_Smi {
        BytecodeArrayIterator::GetConstantAtIndexAsSmi(Self::iterator(this), operand_index)
    }

    pub unsafe fn LoadConstant_HeapObject(
        this: *mut Self,
        output: crate::src::codegen::x64::register_x64::Register,
        operand_index: i32,
    ) {
        BaselineAssembler::Move_Handle_HeapObject(
            &raw mut (*this).basm_,
            output,
            Self::Constant::<HeapObject>(this, operand_index),
        );
    }

    /// Immediate value operands.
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
        Smi::internal_FromEnum_T_92_1a48d(BytecodeArrayIterator::GetAbortReasonOperand(
            Self::iterator(this),
            operand_index,
        ))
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

    /// Feedback vector.
    pub unsafe fn FeedbackVector(this: *mut Self) -> Operand {
        BaselineAssembler::FeedbackVectorOperand(&raw mut (*this).basm_)
    }

    pub unsafe fn LoadFeedbackVector(this: *mut Self, output: crate::src::codegen::x64::register_x64::Register) {
        BaselineAssembler::Move_Register_Operand(
            &raw mut (*this).basm_,
            output,
            BaselineAssembler::FeedbackVectorOperand(&raw mut (*this).basm_),
        );
    }

    pub unsafe fn LoadClosureFeedbackArray(this: *mut Self, output: crate::src::codegen::x64::register_x64::Register) {
        Self::LoadFeedbackVector(this, output);
        BaselineAssembler::LoadTaggedField(
            &raw mut (*this).basm_,
            output,
            output,
            offset_of!(FeedbackVector, closure_feedback_cell_array_) as i32,
        );
    }

    // Misc. helpers.

    /// Select the root boolean constant based on the jump in the given
    /// `jump_func` -- the function should jump to the given label if we want to
    /// select "true", otherwise it should fall through.
    pub unsafe fn SelectBooleanConstant(
        this: *mut Self,
        output: crate::src::codegen::x64::register_x64::Register,
        jump_func: *mut __Cr_function_fn_be4d5,
    ) {
        let mut done = Label::new();
        let mut set_true = Label::new();
        __Cr_function_fn_be4d5::__Cr_call_T_T_const_0e045(jump_func, &raw mut set_true, Label::kNear);
        BaselineAssembler::LoadRoot(&raw mut (*this).basm_, output, root_index::kFalseValue);
        BaselineAssembler::Jump(&raw mut (*this).basm_, &raw mut done, Label::kNear);
        BaselineAssembler::Bind(&raw mut (*this).basm_, &raw mut set_true);
        BaselineAssembler::LoadRoot(&raw mut (*this).basm_, output, root_index::kTrueValue);
        BaselineAssembler::Bind(&raw mut (*this).basm_, &raw mut done);
    }

    /// Position mapping.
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
                    StrongAlias::<MarkAsIndirectJumpTargetTag, bool>::base_new_T_68e01(true),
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
                rt::local!(temps, BaselineAssembler_ScratchRegisterScope);
                BaselineAssembler_ScratchRegisterScope::ctor(temps, &raw mut (*this).basm_);
                let _temps = rt::guard(temps);
                let scratch = BaselineAssembler_ScratchRegisterScope::AcquireScratch(temps);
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
                    instance_types::FEEDBACK_VECTOR_TYPE,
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
            // TODO(leszeks): More verification.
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
                if stack_check_behavior == Self::kEnableStackCheck {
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
        Self::EnsureLabel(
            this,
            target_offset,
            StrongAlias::<MarkAsIndirectJumpTargetTag, bool>::base_new_T_68e01(false),
        )
    }

    pub unsafe fn CallBuiltin_1146_Register_i32_Register(
        this: *mut Self,
        args: crate::src::codegen::x64::register_x64::Register,
        args_2: i32,
        args_3: crate::src::codegen::x64::register_x64::Register,
    ) {
        MoveArgumentsForBuiltin_1146_Register_i32_Register(&raw mut (*this).basm_, args, args_2, args_3);
        BaselineAssembler::CallBuiltin(&raw mut (*this).basm_, 1146);
    }

    pub unsafe fn CallBuiltin_99_Register_Register(
        this: *mut Self,
        args: crate::src::codegen::x64::register_x64::Register,
        args_2: crate::src::codegen::x64::register_x64::Register,
    ) {
        MoveArgumentsForBuiltin_99_Register_Register(&raw mut (*this).basm_, args, args_2);
        BaselineAssembler::CallBuiltin(&raw mut (*this).basm_, 99);
    }

    pub unsafe fn CallBuiltin_97_Register_e015(
        this: *mut Self,
        args: crate::src::codegen::x64::register_x64::Register,
        args_2: crate::src::codegen::x64::register_x64::Register,
        args_3: crate::src::codegen::x64::register_x64::Register,
        args_4: i32,
        args_5: crate::src::codegen::x64::register_x64::Register,
        args_6: Handle<BytecodeArray>,
    ) {
        MoveArgumentsForBuiltin_97_Register_3700(&raw mut (*this).basm_, args, args_2, args_3, args_4, args_5, args_6);
        BaselineAssembler::CallBuiltin(&raw mut (*this).basm_, 97);
    }

    pub unsafe fn CallBuiltin_35_Register_u32_1491(
        this: *mut Self,
        args: Register,
        args_2: u32,
        args_3: Register,
        args_4: u32,
        args_5: RegisterList,
    ) {
        MoveArgumentsForBuiltin_35_Register_u32_b349(&raw mut (*this).basm_, args, args_2, args_3, args_4, args_5);
        BaselineAssembler::CallBuiltin(&raw mut (*this).basm_, 35);
    }

    pub unsafe fn CallBuiltin_26_Register_u32_9150(
        this: *mut Self,
        args: Register,
        args_2: u32,
        args_3: u32,
        args_4: Register,
        args_5: Register,
        args_6: Register,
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
        args: Register,
        args_2: u32,
        args_3: u32,
        args_4: Register,
        args_5: Register,
    ) {
        MoveArgumentsForBuiltin_26_Register_u32_c7a3(&raw mut (*this).basm_, args, args_2, args_3, args_4, args_5);
        BaselineAssembler::CallBuiltin(&raw mut (*this).basm_, 26);
    }

    pub unsafe fn CallBuiltin_26_Register_u32_u32_Register(
        this: *mut Self,
        args: Register,
        args_2: u32,
        args_3: u32,
        args_4: Register,
    ) {
        MoveArgumentsForBuiltin_26_Register_u32_u32_Register(&raw mut (*this).basm_, args, args_2, args_3, args_4);
        BaselineAssembler::CallBuiltin(&raw mut (*this).basm_, 26);
    }

    pub unsafe fn CallBuiltin_25_Register_u32_89d5(
        this: *mut Self,
        args: Register,
        args_2: u32,
        args_3: Register,
        args_4: Register,
        args_5: Register,
    ) {
        MoveArgumentsForBuiltin_25_Register_u32_1cdd(&raw mut (*this).basm_, args, args_2, args_3, args_4, args_5);
        BaselineAssembler::CallBuiltin(&raw mut (*this).basm_, 25);
    }

    pub unsafe fn CallBuiltin_25_Register_u32_13ea(
        this: *mut Self,
        args: Register,
        args_2: u32,
        args_3: Register,
        args_4: Register,
    ) {
        MoveArgumentsForBuiltin_25_Register_u32_3c93(&raw mut (*this).basm_, args, args_2, args_3, args_4);
        BaselineAssembler::CallBuiltin(&raw mut (*this).basm_, 25);
    }

    pub unsafe fn CallBuiltin_25_Register_u32_Register(this: *mut Self, args: Register, args_2: u32, args_3: Register) {
        MoveArgumentsForBuiltin_25_Register_u32_Register(&raw mut (*this).basm_, args, args_2, args_3);
        BaselineAssembler::CallBuiltin(&raw mut (*this).basm_, 25);
    }

    pub unsafe fn CallBuiltin_20_Register_u32_6753(
        this: *mut Self,
        args: crate::src::codegen::x64::register_x64::Register,
        args_2: u32,
        args_3: RootIndex,
        args_4: RegisterList,
    ) {
        MoveArgumentsForBuiltin_20_Register_u32_4792(&raw mut (*this).basm_, args, args_2, args_3, args_4);
        BaselineAssembler::CallBuiltin(&raw mut (*this).basm_, 20);
    }

    pub unsafe fn CallBuiltin_24_Register_u32_744b(
        this: *mut Self,
        args: Register,
        args_2: u32,
        args_3: u32,
        args_4: RootIndex,
        args_5: Register,
        args_6: Register,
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
        args: Register,
        args_2: u32,
        args_3: u32,
        args_4: RootIndex,
        args_5: Register,
    ) {
        MoveArgumentsForBuiltin_24_Register_u32_092e(&raw mut (*this).basm_, args, args_2, args_3, args_4, args_5);
        BaselineAssembler::CallBuiltin(&raw mut (*this).basm_, 24);
    }

    pub unsafe fn CallBuiltin_24_Register_u32_c9a1(
        this: *mut Self,
        args: Register,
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
        args: Register,
        args_2: u32,
        args_3: u32,
        args_4: RootIndex,
    ) {
        MoveArgumentsForBuiltin_24_Register_u32_u32_RootIndex(&raw mut (*this).basm_, args, args_2, args_3, args_4);
        BaselineAssembler::CallBuiltin(&raw mut (*this).basm_, 24);
    }

    pub unsafe fn CallBuiltin_23_Register_u32_6721(
        this: *mut Self,
        args: Register,
        args_2: u32,
        args_3: RootIndex,
        args_4: Register,
        args_5: Register,
    ) {
        MoveArgumentsForBuiltin_23_Register_u32_f096(&raw mut (*this).basm_, args, args_2, args_3, args_4, args_5);
        BaselineAssembler::CallBuiltin(&raw mut (*this).basm_, 23);
    }

    pub unsafe fn CallBuiltin_23_Register_u32_0606(
        this: *mut Self,
        args: Register,
        args_2: u32,
        args_3: RootIndex,
        args_4: Register,
    ) {
        MoveArgumentsForBuiltin_23_Register_u32_3822(&raw mut (*this).basm_, args, args_2, args_3, args_4);
        BaselineAssembler::CallBuiltin(&raw mut (*this).basm_, 23);
    }

    pub unsafe fn CallBuiltin_23_Register_u32_0e7c(
        this: *mut Self,
        args: Register,
        args_2: u32,
        args_3: RootIndex,
        args_4: RegisterList,
    ) {
        MoveArgumentsForBuiltin_23_Register_u32_f31e(&raw mut (*this).basm_, args, args_2, args_3, args_4);
        BaselineAssembler::CallBuiltin(&raw mut (*this).basm_, 23);
    }

    pub unsafe fn CallBuiltin_23_Register_u32_RootIndex(
        this: *mut Self,
        args: Register,
        args_2: u32,
        args_3: RootIndex,
    ) {
        MoveArgumentsForBuiltin_23_Register_u32_RootIndex(&raw mut (*this).basm_, args, args_2, args_3);
        BaselineAssembler::CallBuiltin(&raw mut (*this).basm_, 23);
    }

    pub unsafe fn CallBuiltin_514_Register_5a06(
        this: *mut Self,
        args: Register,
        args_2: Tagged_Smi,
        args_3: Tagged_TaggedIndex,
    ) {
        MoveArgumentsForBuiltin_514_Register_a5e4(&raw mut (*this).basm_, args, args_2, args_3);
        BaselineAssembler::CallBuiltin(&raw mut (*this).basm_, 514);
    }

    pub unsafe fn CallBuiltin_56_Register_5713(
        this: *mut Self,
        args: Register,
        args_2: crate::src::codegen::x64::register_x64::Register,
        args_3: Tagged_TaggedIndex,
    ) {
        MoveArgumentsForBuiltin_56_Register_25e2(&raw mut (*this).basm_, args, args_2, args_3);
        BaselineAssembler::CallBuiltin(&raw mut (*this).basm_, 56);
    }

    pub unsafe fn CallBuiltin_51_Register_1c90(
        this: *mut Self,
        args: Register,
        args_2: crate::src::codegen::x64::register_x64::Register,
        args_3: u32,
        args_4: Register,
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
        args: Register,
        args_2: crate::src::codegen::x64::register_x64::Register,
        args_3: u32,
        args_4: u32,
        args_5: RootIndex,
        args_6: RegisterList,
    ) {
        MoveArgumentsForBuiltin_59_Register_d058(&raw mut (*this).basm_, args, args_2, args_3, args_4, args_5, args_6);
        BaselineAssembler::CallBuiltin(&raw mut (*this).basm_, 59);
    }

    pub unsafe fn CallBuiltin_197_Register_i32_Register(
        this: *mut Self,
        args: Register,
        args_2: i32,
        args_3: crate::src::codegen::x64::register_x64::Register,
    ) {
        MoveArgumentsForBuiltin_197_Register_i32_Register(&raw mut (*this).basm_, args, args_2, args_3);
        BaselineAssembler::CallBuiltin(&raw mut (*this).basm_, 197);
    }

    pub unsafe fn CallBuiltin_1071_Operand_Tagged_TaggedIndex(
        this: *mut Self,
        args: Operand,
        args_2: Tagged_TaggedIndex,
    ) {
        MoveArgumentsForBuiltin_1071_Operand_Tagged_TaggedIndex(&raw mut (*this).basm_, args, args_2);
        BaselineAssembler::CallBuiltin(&raw mut (*this).basm_, 1071);
    }

    pub unsafe fn CallBuiltin_409_Register_RootIndex(this: *mut Self, args: Register, args_2: RootIndex) {
        MoveArgumentsForBuiltin_409_Register_RootIndex(&raw mut (*this).basm_, args, args_2);
        BaselineAssembler::CallBuiltin(&raw mut (*this).basm_, 409);
    }

    pub unsafe fn CallBuiltin_490_Register_fce1(
        this: *mut Self,
        args: Register,
        args_2: Register,
        args_3: crate::src::codegen::x64::register_x64::Register,
        args_4: Tagged_Smi,
        args_5: Tagged_TaggedIndex,
    ) {
        MoveArgumentsForBuiltin_490_Register_a312(&raw mut (*this).basm_, args, args_2, args_3, args_4, args_5);
        BaselineAssembler::CallBuiltin(&raw mut (*this).basm_, 490);
    }

    pub unsafe fn CallBuiltin_191_Register_Register_Tagged_Smi(
        this: *mut Self,
        args: Register,
        args_2: crate::src::codegen::x64::register_x64::Register,
        args_3: Tagged_Smi,
    ) {
        MoveArgumentsForBuiltin_191_Register_Register_Tagged_Smi(&raw mut (*this).basm_, args, args_2, args_3);
        BaselineAssembler::CallBuiltin(&raw mut (*this).basm_, 191);
    }

    pub unsafe fn CallBuiltin_468_Register_fb8c(
        this: *mut Self,
        args: Register,
        args_2: crate::src::codegen::x64::register_x64::Register,
        args_3: Register,
        args_4: Register,
        args_5: Tagged_TaggedIndex,
    ) {
        MoveArgumentsForBuiltin_468_Register_93bd(&raw mut (*this).basm_, args, args_2, args_3, args_4, args_5);
        BaselineAssembler::CallBuiltin(&raw mut (*this).basm_, 468);
    }

    pub unsafe fn CallBuiltin_1065_3605(
        this: *mut Self,
        args: Handle<SharedFunctionInfo>,
        args_2: crate::src::codegen::x64::register_x64::Register,
    ) {
        MoveArgumentsForBuiltin_1065_1dd3(&raw mut (*this).basm_, args, args_2);
        BaselineAssembler::CallBuiltin(&raw mut (*this).basm_, 1065);
    }

    pub unsafe fn CallBuiltin_915_Register_Register(this: *mut Self, args: Register, args_2: Register) {
        MoveArgumentsForBuiltin_915_Register_Register(&raw mut (*this).basm_, args, args_2);
        BaselineAssembler::CallBuiltin(&raw mut (*this).basm_, 915);
    }

    pub unsafe fn CallBuiltin_1129_u32_68d9(
        this: *mut Self,
        args: u32,
        args_2: Register,
        args_3: Register,
        args_4: Register,
        args_5: Register,
        args_6: Operand,
    ) {
        MoveArgumentsForBuiltin_1129_u32_2d46(&raw mut (*this).basm_, args, args_2, args_3, args_4, args_5, args_6);
        BaselineAssembler::CallBuiltin(&raw mut (*this).basm_, 1129);
    }

    pub unsafe fn CallBuiltin_734_Register_329d(
        this: *mut Self,
        args: crate::src::codegen::x64::register_x64::Register,
        args_2: Tagged_TaggedIndex,
        args_3: Operand,
    ) {
        MoveArgumentsForBuiltin_734_Register_f62a(&raw mut (*this).basm_, args, args_2, args_3);
        BaselineAssembler::CallBuiltin(&raw mut (*this).basm_, 734);
    }

    pub unsafe fn CallBuiltin_1132_Register_b8bf(
        this: *mut Self,
        args: Register,
        args_2: Tagged_TaggedIndex,
        args_3: Tagged_TaggedIndex,
    ) {
        MoveArgumentsForBuiltin_1132_Register_8b18(&raw mut (*this).basm_, args, args_2, args_3);
        BaselineAssembler::CallBuiltin(&raw mut (*this).basm_, 1132);
    }

    pub unsafe fn CallBuiltin_1128_87a7(
        this: *mut Self,
        args: Handle<SharedFunctionInfo>,
        args_2: Handle<HeapObject>,
        args_3: u32,
        args_4: Operand,
    ) {
        MoveArgumentsForBuiltin_1128_dc01(&raw mut (*this).basm_, args, args_2, args_3, args_4);
        BaselineAssembler::CallBuiltin(&raw mut (*this).basm_, 1128);
    }

    pub unsafe fn CallBuiltin_1127_Operand_Tagged_Smi(this: *mut Self, args: Operand, args_2: Tagged_Smi) {
        MoveArgumentsForBuiltin_1127_Operand_Tagged_Smi(&raw mut (*this).basm_, args, args_2);
        BaselineAssembler::CallBuiltin(&raw mut (*this).basm_, 1127);
    }

    pub unsafe fn CallBuiltin_732_Register_Register_u32(
        this: *mut Self,
        args: Register,
        args_2: crate::src::codegen::x64::register_x64::Register,
        args_3: u32,
    ) {
        MoveArgumentsForBuiltin_732_Register_Register_u32(&raw mut (*this).basm_, args, args_2, args_3);
        BaselineAssembler::CallBuiltin(&raw mut (*this).basm_, 732);
    }

    pub unsafe fn CallBuiltin_517_Register_4219(
        this: *mut Self,
        args: crate::src::codegen::x64::register_x64::Register,
        args_2: Register,
        args_3: Tagged_TaggedIndex,
    ) {
        MoveArgumentsForBuiltin_517_Register_c2aa(&raw mut (*this).basm_, args, args_2, args_3);
        BaselineAssembler::CallBuiltin(&raw mut (*this).basm_, 517);
    }

    pub unsafe fn CallBuiltin_467_Register_efe8(
        this: *mut Self,
        args: Register,
        args_2: crate::src::codegen::x64::register_x64::Register,
        args_3: Tagged_TaggedIndex,
    ) {
        MoveArgumentsForBuiltin_467_Register_6fd7(&raw mut (*this).basm_, args, args_2, args_3);
        BaselineAssembler::CallBuiltin(&raw mut (*this).basm_, 467);
    }

    pub unsafe fn CallBuiltin_487_Register_2b3a(
        this: *mut Self,
        args: Register,
        args_2: crate::src::codegen::x64::register_x64::Register,
        args_3: crate::src::codegen::x64::register_x64::Register,
        args_4: Tagged_TaggedIndex,
    ) {
        MoveArgumentsForBuiltin_487_Register_459a(&raw mut (*this).basm_, args, args_2, args_3, args_4);
        BaselineAssembler::CallBuiltin(&raw mut (*this).basm_, 487);
    }

    pub unsafe fn CallBuiltin_462_Register_d697(
        this: *mut Self,
        args: Register,
        args_2: crate::src::codegen::x64::register_x64::Register,
        args_3: Handle<Name>,
        args_4: Tagged_TaggedIndex,
    ) {
        MoveArgumentsForBuiltin_462_Register_a32d(&raw mut (*this).basm_, args, args_2, args_3, args_4);
        BaselineAssembler::CallBuiltin(&raw mut (*this).basm_, 462);
    }

    pub unsafe fn CallBuiltin_1420_Register_8d5b(
        this: *mut Self,
        args: crate::src::codegen::x64::register_x64::Register,
        args_2: crate::src::codegen::x64::register_x64::Register,
        args_3: Tagged_Smi,
        args_4: Tagged_TaggedIndex,
    ) {
        MoveArgumentsForBuiltin_1420_Register_d9b5(&raw mut (*this).basm_, args, args_2, args_3, args_4);
        BaselineAssembler::CallBuiltin(&raw mut (*this).basm_, 1420);
    }

    pub unsafe fn CallBuiltin_1419_Register_Tagged_Smi(
        this: *mut Self,
        args: crate::src::codegen::x64::register_x64::Register,
        args_2: Tagged_Smi,
    ) {
        MoveArgumentsForBuiltin_1419_Register_Tagged_Smi(&raw mut (*this).basm_, args, args_2);
        BaselineAssembler::CallBuiltin(&raw mut (*this).basm_, 1419);
    }

    pub unsafe fn CallBuiltin_472_Handle_Name_24be(
        this: *mut Self,
        args: Handle<Name>,
        args_2: crate::src::codegen::x64::register_x64::Register,
        args_3: Tagged_TaggedIndex,
    ) {
        MoveArgumentsForBuiltin_472_Handle_Name_7185(&raw mut (*this).basm_, args, args_2, args_3);
        BaselineAssembler::CallBuiltin(&raw mut (*this).basm_, 472);
    }

    pub unsafe fn CallBuiltin_416_Register_i32_i32_i32(
        this: *mut Self,
        args: crate::src::codegen::x64::register_x64::Register,
        args_2: i32,
        args_3: i32,
        args_4: i32,
    ) {
        MoveArgumentsForBuiltin_416_Register_i32_i32_i32(&raw mut (*this).basm_, args, args_2, args_3, args_4);
        BaselineAssembler::CallBuiltin(&raw mut (*this).basm_, 416);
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

    pub unsafe fn CallRuntime_Operand(this: *mut Self, function: Runtime_FunctionId, args: Operand) {
        BaselineAssembler::LoadContext(&raw mut (*this).basm_, kContextRegister);
        let nargs = BaselineAssembler::Push_Operand(&raw mut (*this).basm_, args);
        BaselineAssembler::CallRuntime(&raw mut (*this).basm_, function, nargs);
    }

    pub unsafe fn CallRuntime_Register_09ac(
        this: *mut Self,
        function: Runtime_FunctionId,
        args: crate::src::codegen::x64::register_x64::Register,
        args_3: Handle<ObjectBoilerplateDescription>,
        args_4: crate::src::codegen::x64::register_x64::Register,
        args_5: Tagged_Smi,
    ) {
        BaselineAssembler::LoadContext(&raw mut (*this).basm_, kContextRegister);
        let nargs = BaselineAssembler::Push_Register_6d1c(&raw mut (*this).basm_, args, args_3, args_4, args_5);
        BaselineAssembler::CallRuntime(&raw mut (*this).basm_, function, nargs);
    }

    pub unsafe fn CallRuntime_Register_Operand(
        this: *mut Self,
        function: Runtime_FunctionId,
        args: crate::src::codegen::x64::register_x64::Register,
        args_3: Operand,
    ) {
        BaselineAssembler::LoadContext(&raw mut (*this).basm_, kContextRegister);
        let nargs = BaselineAssembler::Push_Register_Operand(&raw mut (*this).basm_, args, args_3);
        BaselineAssembler::CallRuntime(&raw mut (*this).basm_, function, nargs);
    }

    pub unsafe fn CallRuntime_Register(
        this: *mut Self,
        function: Runtime_FunctionId,
        args: crate::src::codegen::x64::register_x64::Register,
    ) {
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
        args: Register,
        args_3: Handle<ScopeInfo>,
    ) {
        BaselineAssembler::LoadContext(&raw mut (*this).basm_, kContextRegister);
        let nargs = BaselineAssembler::Push_Register_Handle_ScopeInfo(&raw mut (*this).basm_, args, args_3);
        BaselineAssembler::CallRuntime(&raw mut (*this).basm_, function, nargs);
    }

    pub unsafe fn CallRuntime_Register_Register(
        this: *mut Self,
        function: Runtime_FunctionId,
        args: Register,
        args_3: crate::src::codegen::x64::register_x64::Register,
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
        args: Register,
        args_3: Register,
        args_4: crate::src::codegen::x64::register_x64::Register,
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

    /// Jumps based on calling ToBoolean on kInterpreterAccumulatorRegister.
    /// Returns into kInterpreterAccumulatorRegister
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
        Self::baseline_CallBuiltin_Register_743_98e3d::<
            ToBooleanForBaselineJumpDescriptor,
            1086,
            { ToBooleanForBaselineJumpDescriptor::kNoContext },
        >(this, kInterpreterAccumulatorRegister);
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
        Self::CallBuiltin_Handle_Name_Tagged_TaggedIndex_743::<504>(
            this,
            /* name */ Self::Constant::<Name>(this, 0),
            Self::FeedbackSlotAsTagged(this, 1),
        ); // slot
    }

    pub unsafe fn VisitLdaGlobalInsideTypeof(this: *mut Self) {
        Self::CallBuiltin_Handle_Name_Tagged_TaggedIndex_743::<506>(
            this,
            /* name */ Self::Constant::<Name>(this, 0),
            Self::FeedbackSlotAsTagged(this, 1),
        ); // slot
    }

    pub unsafe fn VisitStaGlobal(this: *mut Self) {
        Self::CallBuiltin_472_Handle_Name_24be(
            this,
            /* name */ Self::Constant::<Name>(this, 0),
            /* value */ kInterpreterAccumulatorRegister,
            Self::FeedbackSlotAsTagged(this, 1),
        ); // slot
    }

    pub unsafe fn VisitPushContext(this: *mut Self) {
        rt::local!(scratch_scope, BaselineAssembler_ScratchRegisterScope);
        BaselineAssembler_ScratchRegisterScope::ctor(scratch_scope, &raw mut (*this).basm_);
        let _scratch_scope = rt::guard(scratch_scope);
        let context = BaselineAssembler_ScratchRegisterScope::AcquireScratch(scratch_scope);
        BaselineAssembler::LoadContext(&raw mut (*this).basm_, context);
        BaselineAssembler::StoreContext(&raw mut (*this).basm_, kInterpreterAccumulatorRegister);
        Self::StoreRegister(this, 0, context);
    }

    pub unsafe fn VisitPopContext(this: *mut Self) {
        rt::local!(scratch_scope, BaselineAssembler_ScratchRegisterScope);
        BaselineAssembler_ScratchRegisterScope::ctor(scratch_scope, &raw mut (*this).basm_);
        let _scratch_scope = rt::guard(scratch_scope);
        let context = BaselineAssembler_ScratchRegisterScope::AcquireScratch(scratch_scope);
        Self::LoadRegister(this, context, 0);
        BaselineAssembler::StoreContext(&raw mut (*this).basm_, context);
    }

    pub unsafe fn VisitLdaContextSlotNoCell(this: *mut Self) {
        rt::local!(scratch_scope, BaselineAssembler_ScratchRegisterScope);
        BaselineAssembler_ScratchRegisterScope::ctor(scratch_scope, &raw mut (*this).basm_);
        let _scratch_scope = rt::guard(scratch_scope);
        let context = BaselineAssembler_ScratchRegisterScope::AcquireScratch(scratch_scope);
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
        rt::local!(scratch_scope, BaselineAssembler_ScratchRegisterScope);
        BaselineAssembler_ScratchRegisterScope::ctor(scratch_scope, &raw mut (*this).basm_);
        let _scratch_scope = rt::guard(scratch_scope);
        let context = BaselineAssembler_ScratchRegisterScope::AcquireScratch(scratch_scope);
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
            instance_types::CONTEXT_CELL_TYPE,
            &raw mut done,
            Label::kNear,
        );
        // TODO(victorgomes): inline trivial constant value read from context cell.
        Self::CallBuiltin_Register_Register_Tagged_Smi_743::<
            LoadFromContextCellDescriptor,
            1418,
            { LoadFromContextCellDescriptor::kNoContext },
        >(
            this,
            /* heap number */ kInterpreterAccumulatorRegister,
            /* context */ context,
            Smi::FromInt(index as i32),
        ); // slot
        BaselineAssembler::Bind(&raw mut (*this).basm_, &raw mut done);
    }

    pub unsafe fn VisitLdaImmutableContextSlot(this: *mut Self) { Self::VisitLdaContextSlotNoCell(this); }

    pub unsafe fn VisitLdaCurrentContextSlotNoCell(this: *mut Self) {
        rt::local!(scratch_scope, BaselineAssembler_ScratchRegisterScope);
        BaselineAssembler_ScratchRegisterScope::ctor(scratch_scope, &raw mut (*this).basm_);
        let _scratch_scope = rt::guard(scratch_scope);
        let context = BaselineAssembler_ScratchRegisterScope::AcquireScratch(scratch_scope);
        BaselineAssembler::LoadContext(&raw mut (*this).basm_, context);
        BaselineAssembler::LoadTaggedField(
            &raw mut (*this).basm_,
            kInterpreterAccumulatorRegister,
            context,
            Context::OffsetOfElementAt(Self::ContextSlot(this, 0) as i32),
        );
    }

    pub unsafe fn VisitLdaCurrentContextSlot(this: *mut Self) {
        rt::local!(scratch_scope, BaselineAssembler_ScratchRegisterScope);
        BaselineAssembler_ScratchRegisterScope::ctor(scratch_scope, &raw mut (*this).basm_);
        let _scratch_scope = rt::guard(scratch_scope);
        let context = BaselineAssembler_ScratchRegisterScope::AcquireScratch(scratch_scope);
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
            instance_types::CONTEXT_CELL_TYPE,
            &raw mut done,
            Label::kNear,
        );
        // TODO(victorgomes): inline trivial constant value read from context cell.
        Self::CallBuiltin_Register_Register_Tagged_Smi_743::<
            LoadFromContextCellDescriptor,
            1418,
            { LoadFromContextCellDescriptor::kNoContext },
        >(
            this,
            /* heap number */ kInterpreterAccumulatorRegister,
            /* context */ context,
            Smi::FromInt(index as i32),
        ); // slot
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
        rt::local!(accumulator_scope, SaveAccumulatorScope);
        SaveAccumulatorScope::ctor(accumulator_scope, this, &raw mut (*this).basm_);
        let _accumulator_scope = rt::guard(accumulator_scope);
        Self::CallBuiltin_1420_Register_8d5b(
            this,
            /* context */ context,
            /* value */ value,
            /* slot */ Self::ContextSlotAsSmi(this, 1),
            Self::UintAsTagged(this, 2),
        ); // depth
    }

    pub unsafe fn VisitStaCurrentContextSlot(this: *mut Self) {
        let value = WriteBarrierDescriptor::ValueRegister();
        rt::local!(accumulator_scope, SaveAccumulatorScope);
        SaveAccumulatorScope::ctor(accumulator_scope, this, &raw mut (*this).basm_);
        let _accumulator_scope = rt::guard(accumulator_scope);
        BaselineAssembler::baseline_Move_Register_Register_d40a7(
            &raw mut (*this).basm_,
            value,
            kInterpreterAccumulatorRegister,
        );
        Self::CallBuiltin_1419_Register_Tagged_Smi(this, /* value */ value, Self::ContextSlotAsSmi(this, 0)); // slot
    }

    pub unsafe fn VisitLdaLookupSlot(this: *mut Self) {
        Self::CallRuntime_FunctionId_T_770::<Name>(this, Runtime::kLoadLookupSlot, Self::Constant::<Name>(this, 0));
    }

    pub unsafe fn VisitLdaLookupContextSlotNoCell(this: *mut Self) {
        Self::CallBuiltin_Handle_Name_Tagged_TaggedIndex_Tagged_TaggedInd::<495>(
            this,
            Self::Constant::<Name>(this, 0),
            Self::UintAsTagged(this, 2),
            Self::ContextSlotAsTagged(this, 1),
        );
    }

    pub unsafe fn VisitLdaLookupContextSlot(this: *mut Self) {
        Self::CallBuiltin_Handle_Name_Tagged_TaggedIndex_Tagged_TaggedInd::<496>(
            this,
            Self::Constant::<Name>(this, 0),
            Self::UintAsTagged(this, 2),
            Self::ContextSlotAsTagged(this, 1),
        );
    }

    pub unsafe fn VisitLdaLookupGlobalSlot(this: *mut Self) {
        Self::CallBuiltin_Handle_Name_Tagged_TaggedIndex_Tagged_TaggedInd::<509>(
            this,
            Self::Constant::<Name>(this, 0),
            Self::UintAsTagged(this, 2),
            Self::FeedbackSlotAsTagged(this, 1),
        );
    }

    pub unsafe fn VisitLdaLookupSlotInsideTypeof(this: *mut Self) {
        Self::CallRuntime_FunctionId_T_770::<Name>(
            this,
            Runtime::kLoadLookupSlotInsideTypeof,
            Self::Constant::<Name>(this, 0),
        );
    }

    pub unsafe fn VisitLdaLookupContextSlotNoCellInsideTypeof(this: *mut Self) {
        Self::CallBuiltin_Handle_Name_Tagged_TaggedIndex_Tagged_TaggedInd::<499>(
            this,
            Self::Constant::<Name>(this, 0),
            Self::UintAsTagged(this, 2),
            Self::ContextSlotAsTagged(this, 1),
        );
    }

    pub unsafe fn VisitLdaLookupContextSlotInsideTypeof(this: *mut Self) {
        Self::CallBuiltin_Handle_Name_Tagged_TaggedIndex_Tagged_TaggedInd::<500>(
            this,
            Self::Constant::<Name>(this, 0),
            Self::UintAsTagged(this, 2),
            Self::ContextSlotAsTagged(this, 1),
        );
    }

    pub unsafe fn VisitLdaLookupGlobalSlotInsideTypeof(this: *mut Self) {
        Self::CallBuiltin_Handle_Name_Tagged_TaggedIndex_Tagged_TaggedInd::<512>(
            this,
            Self::Constant::<Name>(this, 0),
            Self::UintAsTagged(this, 2),
            Self::FeedbackSlotAsTagged(this, 1),
        );
    }

    pub unsafe fn VisitStaLookupSlot(this: *mut Self) {
        let flags = Self::Flag8(this, 1);
        let function_id: Runtime_FunctionId = if (flags & BitField_bool_0_1_u8::base_kMask_78c06 as u32) != 0 {
            Runtime::kStoreLookupSlot_Strict
        } else if (flags & BitField_bool_1_1_u8::base_kMask_66d35 as u32) != 0 {
            Runtime::kStoreLookupSlot_SloppyHoisting
        } else {
            Runtime::kStoreLookupSlot_Sloppy
        };
        Self::CallRuntime_FunctionId_T_Register_770::<Name>(
            this,
            function_id,
            /* name */ Self::Constant::<Name>(this, 0),
            kInterpreterAccumulatorRegister,
        ); // value
    }

    pub unsafe fn VisitLdar(this: *mut Self) { Self::LoadRegister(this, kInterpreterAccumulatorRegister, 0); }

    pub unsafe fn VisitStar(this: *mut Self) { Self::StoreRegister(this, 0, kInterpreterAccumulatorRegister); }

    pub unsafe fn VisitStar0(this: *mut Self) {
        BaselineAssembler::StoreRegister(
            &raw mut (*this).basm_,
            Register::FromShortStar(bytecode::kStar0),
            kInterpreterAccumulatorRegister,
        );
    }

    pub unsafe fn VisitStar1(this: *mut Self) {
        BaselineAssembler::StoreRegister(
            &raw mut (*this).basm_,
            Register::FromShortStar(bytecode::kStar1),
            kInterpreterAccumulatorRegister,
        );
    }

    pub unsafe fn VisitStar10(this: *mut Self) {
        BaselineAssembler::StoreRegister(
            &raw mut (*this).basm_,
            Register::FromShortStar(bytecode::kStar10),
            kInterpreterAccumulatorRegister,
        );
    }

    pub unsafe fn VisitStar11(this: *mut Self) {
        BaselineAssembler::StoreRegister(
            &raw mut (*this).basm_,
            Register::FromShortStar(bytecode::kStar11),
            kInterpreterAccumulatorRegister,
        );
    }

    pub unsafe fn VisitStar12(this: *mut Self) {
        BaselineAssembler::StoreRegister(
            &raw mut (*this).basm_,
            Register::FromShortStar(bytecode::kStar12),
            kInterpreterAccumulatorRegister,
        );
    }

    pub unsafe fn VisitStar13(this: *mut Self) {
        BaselineAssembler::StoreRegister(
            &raw mut (*this).basm_,
            Register::FromShortStar(bytecode::kStar13),
            kInterpreterAccumulatorRegister,
        );
    }

    pub unsafe fn VisitStar14(this: *mut Self) {
        BaselineAssembler::StoreRegister(
            &raw mut (*this).basm_,
            Register::FromShortStar(bytecode::kStar14),
            kInterpreterAccumulatorRegister,
        );
    }

    pub unsafe fn VisitStar15(this: *mut Self) {
        BaselineAssembler::StoreRegister(
            &raw mut (*this).basm_,
            Register::FromShortStar(bytecode::kStar15),
            kInterpreterAccumulatorRegister,
        );
    }

    pub unsafe fn VisitStar2(this: *mut Self) {
        BaselineAssembler::StoreRegister(
            &raw mut (*this).basm_,
            Register::FromShortStar(bytecode::kStar2),
            kInterpreterAccumulatorRegister,
        );
    }

    pub unsafe fn VisitStar3(this: *mut Self) {
        BaselineAssembler::StoreRegister(
            &raw mut (*this).basm_,
            Register::FromShortStar(bytecode::kStar3),
            kInterpreterAccumulatorRegister,
        );
    }

    pub unsafe fn VisitStar4(this: *mut Self) {
        BaselineAssembler::StoreRegister(
            &raw mut (*this).basm_,
            Register::FromShortStar(bytecode::kStar4),
            kInterpreterAccumulatorRegister,
        );
    }

    pub unsafe fn VisitStar5(this: *mut Self) {
        BaselineAssembler::StoreRegister(
            &raw mut (*this).basm_,
            Register::FromShortStar(bytecode::kStar5),
            kInterpreterAccumulatorRegister,
        );
    }

    pub unsafe fn VisitStar6(this: *mut Self) {
        BaselineAssembler::StoreRegister(
            &raw mut (*this).basm_,
            Register::FromShortStar(bytecode::kStar6),
            kInterpreterAccumulatorRegister,
        );
    }

    pub unsafe fn VisitStar7(this: *mut Self) {
        BaselineAssembler::StoreRegister(
            &raw mut (*this).basm_,
            Register::FromShortStar(bytecode::kStar7),
            kInterpreterAccumulatorRegister,
        );
    }

    pub unsafe fn VisitStar8(this: *mut Self) {
        BaselineAssembler::StoreRegister(
            &raw mut (*this).basm_,
            Register::FromShortStar(bytecode::kStar8),
            kInterpreterAccumulatorRegister,
        );
    }

    pub unsafe fn VisitStar9(this: *mut Self) {
        BaselineAssembler::StoreRegister(
            &raw mut (*this).basm_,
            Register::FromShortStar(bytecode::kStar9),
            kInterpreterAccumulatorRegister,
        );
    }

    pub unsafe fn VisitMov(this: *mut Self) {
        rt::local!(scratch_scope, BaselineAssembler_ScratchRegisterScope);
        BaselineAssembler_ScratchRegisterScope::ctor(scratch_scope, &raw mut (*this).basm_);
        let _scratch_scope = rt::guard(scratch_scope);
        let scratch = BaselineAssembler_ScratchRegisterScope::AcquireScratch(scratch_scope);
        Self::LoadRegister(this, scratch, 0);
        Self::StoreRegister(this, 1, scratch);
    }

    pub unsafe fn VisitGetNamedProperty(this: *mut Self) {
        if (*this).allow_sparkplug_plus_ {
            Self::CallBuiltin_Register_Handle_Name_Tagged_TaggedIndex_743::<441>(
                this,
                /* object */ Self::RegisterOperand(this, 0),
                /* name */ Self::Constant::<Name>(this, 1),
                Self::FeedbackSlotAsTagged(this, 2),
            ); // slot
        } else {
            Self::CallBuiltin_Register_Handle_Name_Tagged_TaggedIndex_743::<459>(
                this,
                /* object */ Self::RegisterOperand(this, 0),
                /* name */ Self::Constant::<Name>(this, 1),
                Self::FeedbackSlotAsTagged(this, 2),
            ); // slot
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
            /* object */ Self::RegisterOperand(this, 0),
            /* lookup start */ LoadWithReceiverAndVectorDescriptor::LookupStartObjectRegister(),
            /* name */ Self::Constant::<Name>(this, 1),
            Self::FeedbackSlotAsTagged(this, 2),
        ); // slot
    }

    pub unsafe fn VisitGetKeyedProperty(this: *mut Self) {
        Self::CallBuiltin_467_Register_efe8(
            this,
            /* object */ Self::RegisterOperand(this, 0),
            /* key */ kInterpreterAccumulatorRegister,
            Self::FeedbackSlotAsTagged(this, 1),
        ); // slot
    }

    pub unsafe fn VisitGetEnumeratedKeyedProperty(this: *mut Self) {
        Self::CallBuiltin_468_Register_fb8c(
            this,
            /* object */ Self::RegisterOperand(this, 0),
            /* key */ kInterpreterAccumulatorRegister,
            /* enum index */ Self::RegisterOperand(this, 1),
            /* cache type */ Self::RegisterOperand(this, 2),
            Self::FeedbackSlotAsTagged(this, 3),
        ); // slot
    }

    pub unsafe fn VisitLdaModuleVariable(this: *mut Self) {
        rt::local!(scratch_scope, BaselineAssembler_ScratchRegisterScope);
        BaselineAssembler_ScratchRegisterScope::ctor(scratch_scope, &raw mut (*this).basm_);
        let _scratch_scope = rt::guard(scratch_scope);
        let scratch = BaselineAssembler_ScratchRegisterScope::AcquireScratch(scratch_scope);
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
                Smi::internal_FromEnum_T_92_1a48d(abort_reason::kUnsupportedModuleOperation),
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
        rt::local!(scratch_scope, BaselineAssembler_ScratchRegisterScope);
        BaselineAssembler_ScratchRegisterScope::ctor(scratch_scope, &raw mut (*this).basm_);
        let _scratch_scope = rt::guard(scratch_scope);
        let context = BaselineAssembler_ScratchRegisterScope::AcquireScratch(scratch_scope);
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
            /* object */ Self::RegisterOperand(this, 3),
            /* name */ kInterpreterAccumulatorRegister,
            Self::FeedbackSlotAsTagged(this, 4),
        ); // slot
    }

    pub unsafe fn VisitSetPrivateField(this: *mut Self) {
        rt::local!(scratch_scope, BaselineAssembler_ScratchRegisterScope);
        BaselineAssembler_ScratchRegisterScope::ctor(scratch_scope, &raw mut (*this).basm_);
        let _scratch_scope = rt::guard(scratch_scope);
        let context = BaselineAssembler_ScratchRegisterScope::AcquireScratch(scratch_scope);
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
            /* object */ Self::RegisterOperand(this, 3),
            /* symbol */ reg,
            /* value */ kInterpreterAccumulatorRegister,
            Self::FeedbackSlotAsTagged(this, 4),
        ); // slot
    }

    pub unsafe fn VisitSetPrototypeProperties(this: *mut Self) {
        rt::local!(scratch_scope, BaselineAssembler_ScratchRegisterScope);
        BaselineAssembler_ScratchRegisterScope::ctor(scratch_scope, &raw mut (*this).basm_);
        let _scratch_scope = rt::guard(scratch_scope);
        let feedback_array = BaselineAssembler_ScratchRegisterScope::AcquireScratch(scratch_scope);
        Self::LoadClosureFeedbackArray(this, feedback_array);
        // The object upon whose prototype boilerplate shall be applied
        // ObjectBoilerplateDescription whose properties will be merged in
        // to the above object
        // Array of feedback cells. Needed to instantiate
        // ShareFunctionInfo(s) from the boilerplate
        // Index of the feedback cell of the first ShareFunctionInfo. We
        // may assume all other SFI to be tightly packed.
        Self::CallRuntime_Register_09ac(
            this,
            Runtime::kSetPrototypeProperties,
            kInterpreterAccumulatorRegister,
            Self::Constant::<ObjectBoilerplateDescription>(this, 0),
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
        Self::CallBuiltin_Register_Handle_Name_Register_Tagged_TaggedInde::<477>(
            this,
            /* object */ Self::RegisterOperand(this, 0),
            /* name */ Self::Constant::<Name>(this, 1),
            /* value */ kInterpreterAccumulatorRegister,
            Self::FeedbackSlotAsTagged(this, 2),
        ); // slot
    }

    pub unsafe fn VisitDefineNamedOwnProperty(this: *mut Self) {
        Self::CallBuiltin_Register_Handle_Name_Register_Tagged_TaggedInde::<480>(
            this,
            /* object */ Self::RegisterOperand(this, 0),
            /* name */ Self::Constant::<Name>(this, 1),
            /* value */ kInterpreterAccumulatorRegister,
            Self::FeedbackSlotAsTagged(this, 2),
        ); // slot
    }

    pub unsafe fn VisitDefineNamedOwnPropertyInLiteral(this: *mut Self) {
        Self::CallBuiltin_Register_Handle_Name_Register_Tagged_TaggedInde::<483>(
            this,
            /* object */ Self::RegisterOperand(this, 0),
            /* name */ Self::Constant::<Name>(this, 1),
            /* value */ kInterpreterAccumulatorRegister,
            Self::FeedbackSlotAsTagged(this, 2),
        ); // slot
    }

    pub unsafe fn VisitSetKeyedProperty(this: *mut Self) {
        // KeyedStoreIC is currently a base class for multiple keyed property store
        // operations and contains mixed logic for set and define operations,
        // the paths are controlled by feedback.
        // TODO(v8:12548): refactor SetKeyedIC as a subclass of KeyedStoreIC, which
        // can be called here.
        Self::CallBuiltin_Register_Register_Register_Tagged_TaggedIndex_7::<487>(
            this,
            /* object */ Self::RegisterOperand(this, 0),
            /* key */ Self::RegisterOperand(this, 1),
            /* value */ kInterpreterAccumulatorRegister,
            Self::FeedbackSlotAsTagged(this, 2),
        ); // slot
    }

    pub unsafe fn VisitDefineKeyedOwnProperty(this: *mut Self) {
        Self::CallBuiltin_490_Register_fce1(
            this,
            /* object */ Self::RegisterOperand(this, 0),
            /* key */ Self::RegisterOperand(this, 1),
            /* value */ kInterpreterAccumulatorRegister,
            /* flags */ Self::Flag8AsSmi(this, 2),
            Self::FeedbackSlotAsTagged(this, 3),
        ); // slot
    }

    pub unsafe fn VisitStaInArrayLiteral(this: *mut Self) {
        Self::CallBuiltin_Register_Register_Register_Tagged_TaggedIndex_7::<492>(
            this,
            /* object */ Self::RegisterOperand(this, 0),
            /* name */ Self::RegisterOperand(this, 1),
            /* value */ kInterpreterAccumulatorRegister,
            Self::FeedbackSlotAsTagged(this, 2),
        ); // slot
    }

    pub unsafe fn VisitDefineKeyedOwnPropertyInLiteral(this: *mut Self) {
        // Here we should save the accumulator, since
        // DefineKeyedOwnPropertyInLiteral doesn't write the accumulator, but
        // Runtime::kDefineKeyedOwnPropertyInLiteral returns the value that we got
        // from the accumulator so this still works.
        Self::CallRuntime_Register_0593(
            this,
            Runtime::kDefineKeyedOwnPropertyInLiteral,
            /* object */ Self::RegisterOperand(this, 0),
            /* name */ Self::RegisterOperand(this, 1),
            /* value */ kInterpreterAccumulatorRegister,
            /* flags */ Self::Flag8AsSmi(this, 2),
            /* feedback vector */ Self::FeedbackVector(this),
            Self::FeedbackSlotAsTagged(this, 3),
        ); // slot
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
                    Self::baseline_CallBuiltin_Register_Register_i32_743_99c59::<555>(
                        this,
                        Self::RegisterOperand(this, 0),
                        kInterpreterAccumulatorRegister,
                        feedback_index_offset,
                    );
                }
                BinaryOperationFeedback::kSignedSmall => {
                    Self::baseline_CallBuiltin_Register_Register_i32_743_99c59::<556>(
                        this,
                        Self::RegisterOperand(this, 0),
                        kInterpreterAccumulatorRegister,
                        feedback_index_offset,
                    );
                }
                BinaryOperationFeedback::kNumber => {
                    Self::baseline_CallBuiltin_Register_Register_i32_743_99c59::<557>(
                        this,
                        Self::RegisterOperand(this, 0),
                        kInterpreterAccumulatorRegister,
                        feedback_index_offset,
                    );
                }
                BinaryOperationFeedback::kString => {
                    Self::baseline_CallBuiltin_Register_Register_i32_743_99c59::<558>(
                        this,
                        Self::RegisterOperand(this, 0),
                        kInterpreterAccumulatorRegister,
                        feedback_index_offset,
                    );
                }
                _ => {
                    Self::baseline_CallBuiltin_Register_Register_i32_743_99c59::<554>(
                        this,
                        Self::RegisterOperand(this, 0),
                        kInterpreterAccumulatorRegister,
                        feedback_index_offset,
                    );
                }
            }
        } else {
            Self::baseline_CallBuiltin_Register_Register_i32_743_99c59::<554>(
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
        lhs: Register,
        rhs: crate::src::codegen::x64::register_x64::Register,
    ) -> bool {
        false
    }
}

impl BaselineCompiler {
    pub unsafe fn VisitAdd_StringConstant_Internalize(this: *mut Self) {
        let flags = Self::Flag8(this, 2) as u8;
        let as_variant = flags;
        if as_variant == add_string_constant_and_internalize_variant::kLhsIsStringConstant {
            Self::CallBuiltin_Register_Register_u32_743::<633>(
                this,
                Self::RegisterOperand(this, 0),
                kInterpreterAccumulatorRegister,
                Self::FeedbackSlot(this, 1),
            );
        } else {
            Self::CallBuiltin_Register_Register_u32_743::<635>(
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
                    Self::baseline_CallBuiltin_Register_Register_i32_743_99c59::<561>(
                        this,
                        Self::RegisterOperand(this, 0),
                        kInterpreterAccumulatorRegister,
                        feedback_index_offset,
                    );
                }
                BinaryOperationFeedback::kSignedSmall => {
                    Self::baseline_CallBuiltin_Register_Register_i32_743_99c59::<562>(
                        this,
                        Self::RegisterOperand(this, 0),
                        kInterpreterAccumulatorRegister,
                        feedback_index_offset,
                    );
                }
                BinaryOperationFeedback::kNumber => {
                    Self::baseline_CallBuiltin_Register_Register_i32_743_99c59::<563>(
                        this,
                        Self::RegisterOperand(this, 0),
                        kInterpreterAccumulatorRegister,
                        feedback_index_offset,
                    );
                }
                _ => {
                    Self::baseline_CallBuiltin_Register_Register_i32_743_99c59::<560>(
                        this,
                        Self::RegisterOperand(this, 0),
                        kInterpreterAccumulatorRegister,
                        feedback_index_offset,
                    );
                }
            }
        } else {
            Self::baseline_CallBuiltin_Register_Register_i32_743_99c59::<560>(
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
        lhs: Register,
        rhs: crate::src::codegen::x64::register_x64::Register,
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
                    Self::baseline_CallBuiltin_Register_Register_i32_743_99c59::<566>(
                        this,
                        Self::RegisterOperand(this, 0),
                        kInterpreterAccumulatorRegister,
                        feedback_index_offset,
                    );
                }
                BinaryOperationFeedback::kSignedSmall => {
                    Self::baseline_CallBuiltin_Register_Register_i32_743_99c59::<567>(
                        this,
                        Self::RegisterOperand(this, 0),
                        kInterpreterAccumulatorRegister,
                        feedback_index_offset,
                    );
                }
                BinaryOperationFeedback::kNumber => {
                    Self::baseline_CallBuiltin_Register_Register_i32_743_99c59::<568>(
                        this,
                        Self::RegisterOperand(this, 0),
                        kInterpreterAccumulatorRegister,
                        feedback_index_offset,
                    );
                }
                _ => {
                    Self::baseline_CallBuiltin_Register_Register_i32_743_99c59::<565>(
                        this,
                        Self::RegisterOperand(this, 0),
                        kInterpreterAccumulatorRegister,
                        feedback_index_offset,
                    );
                }
            }
        } else {
            Self::baseline_CallBuiltin_Register_Register_i32_743_99c59::<565>(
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
        lhs: Register,
        rhs: crate::src::codegen::x64::register_x64::Register,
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
                    Self::baseline_CallBuiltin_Register_Register_i32_743_99c59::<571>(
                        this,
                        Self::RegisterOperand(this, 0),
                        kInterpreterAccumulatorRegister,
                        feedback_index_offset,
                    );
                }
                BinaryOperationFeedback::kSignedSmall => {
                    Self::baseline_CallBuiltin_Register_Register_i32_743_99c59::<572>(
                        this,
                        Self::RegisterOperand(this, 0),
                        kInterpreterAccumulatorRegister,
                        feedback_index_offset,
                    );
                }
                BinaryOperationFeedback::kNumber => {
                    Self::baseline_CallBuiltin_Register_Register_i32_743_99c59::<573>(
                        this,
                        Self::RegisterOperand(this, 0),
                        kInterpreterAccumulatorRegister,
                        feedback_index_offset,
                    );
                }
                _ => {
                    Self::baseline_CallBuiltin_Register_Register_i32_743_99c59::<570>(
                        this,
                        Self::RegisterOperand(this, 0),
                        kInterpreterAccumulatorRegister,
                        feedback_index_offset,
                    );
                }
            }
        } else {
            Self::baseline_CallBuiltin_Register_Register_i32_743_99c59::<570>(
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
        lhs: Register,
        rhs: crate::src::codegen::x64::register_x64::Register,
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
                    Self::baseline_CallBuiltin_Register_Register_i32_743_99c59::<576>(
                        this,
                        Self::RegisterOperand(this, 0),
                        kInterpreterAccumulatorRegister,
                        feedback_index_offset,
                    );
                }
                BinaryOperationFeedback::kSignedSmall => {
                    Self::baseline_CallBuiltin_Register_Register_i32_743_99c59::<577>(
                        this,
                        Self::RegisterOperand(this, 0),
                        kInterpreterAccumulatorRegister,
                        feedback_index_offset,
                    );
                }
                BinaryOperationFeedback::kNumber => {
                    Self::baseline_CallBuiltin_Register_Register_i32_743_99c59::<578>(
                        this,
                        Self::RegisterOperand(this, 0),
                        kInterpreterAccumulatorRegister,
                        feedback_index_offset,
                    );
                }
                _ => {
                    Self::baseline_CallBuiltin_Register_Register_i32_743_99c59::<575>(
                        this,
                        Self::RegisterOperand(this, 0),
                        kInterpreterAccumulatorRegister,
                        feedback_index_offset,
                    );
                }
            }
        } else {
            Self::baseline_CallBuiltin_Register_Register_i32_743_99c59::<575>(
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
        lhs: Register,
        rhs: crate::src::codegen::x64::register_x64::Register,
    ) -> bool {
        false
    }
}

impl BaselineCompiler {
    pub unsafe fn BuildExponentiate_613_Register_Tagged_Smi(
        this: *mut Self,
        lhs: crate::src::codegen::x64::register_x64::Register,
        rhs: Tagged_Smi,
    ) {
        let feedback_index_offset =
            BytecodeArrayIterator::GetEmbeddedFeedbackOffset(Self::iterator(this), kEmbeddedFeedbackOperandIndex);
        if (*this).allow_sparkplug_plus_ {
            match BinaryOperationFeedback::DecodeTypeIndex(Self::EmbeddedFeedback(this, kEmbeddedFeedbackOperandIndex))
            {
                BinaryOperationFeedback::kNone => {
                    Self::CallBuiltin_Register_Tagged_Smi_i32_743::<581>(this, lhs, rhs, feedback_index_offset);
                    return;
                }
                BinaryOperationFeedback::kSignedSmall | BinaryOperationFeedback::kNumber => {
                    Self::CallBuiltin_Register_Tagged_Smi_i32_743::<582>(this, lhs, rhs, feedback_index_offset);
                    return;
                }
                _ => {}
            }
        }
        Self::CallBuiltin_Register_Tagged_Smi_i32_743::<613>(this, lhs, rhs, feedback_index_offset);
    }

    pub unsafe fn BuildExponentiate_580_Register_Register(
        this: *mut Self,
        lhs: Register,
        rhs: crate::src::codegen::x64::register_x64::Register,
    ) {
        let feedback_index_offset =
            BytecodeArrayIterator::GetEmbeddedFeedbackOffset(Self::iterator(this), kEmbeddedFeedbackOperandIndex);
        if (*this).allow_sparkplug_plus_ {
            match BinaryOperationFeedback::DecodeTypeIndex(Self::EmbeddedFeedback(this, kEmbeddedFeedbackOperandIndex))
            {
                BinaryOperationFeedback::kNone => {
                    Self::baseline_CallBuiltin_Register_Register_i32_743_99c59::<581>(
                        this,
                        lhs,
                        rhs,
                        feedback_index_offset,
                    );
                    return;
                }
                BinaryOperationFeedback::kSignedSmall | BinaryOperationFeedback::kNumber => {
                    Self::baseline_CallBuiltin_Register_Register_i32_743_99c59::<582>(
                        this,
                        lhs,
                        rhs,
                        feedback_index_offset,
                    );
                    return;
                }
                _ => {}
            }
        }
        Self::baseline_CallBuiltin_Register_Register_i32_743_99c59::<580>(this, lhs, rhs, feedback_index_offset);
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
                    Self::baseline_CallBuiltin_Register_Register_i32_743_99c59::<589>(
                        this,
                        Self::RegisterOperand(this, 0),
                        kInterpreterAccumulatorRegister,
                        feedback_index_offset,
                    );
                }
                BinaryOperationFeedback::kSignedSmall => {
                    Self::baseline_CallBuiltin_Register_Register_i32_743_99c59::<590>(
                        this,
                        Self::RegisterOperand(this, 0),
                        kInterpreterAccumulatorRegister,
                        feedback_index_offset,
                    );
                }
                _ => {
                    Self::baseline_CallBuiltin_Register_Register_i32_743_99c59::<588>(
                        this,
                        Self::RegisterOperand(this, 0),
                        kInterpreterAccumulatorRegister,
                        feedback_index_offset,
                    );
                }
            }
        } else {
            Self::baseline_CallBuiltin_Register_Register_i32_743_99c59::<588>(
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
        lhs: Register,
        rhs: crate::src::codegen::x64::register_x64::Register,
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
                    Self::baseline_CallBuiltin_Register_Register_i32_743_99c59::<593>(
                        this,
                        Self::RegisterOperand(this, 0),
                        kInterpreterAccumulatorRegister,
                        feedback_index_offset,
                    );
                }
                BinaryOperationFeedback::kSignedSmall => {
                    Self::baseline_CallBuiltin_Register_Register_i32_743_99c59::<594>(
                        this,
                        Self::RegisterOperand(this, 0),
                        kInterpreterAccumulatorRegister,
                        feedback_index_offset,
                    );
                }
                _ => {
                    Self::baseline_CallBuiltin_Register_Register_i32_743_99c59::<592>(
                        this,
                        Self::RegisterOperand(this, 0),
                        kInterpreterAccumulatorRegister,
                        feedback_index_offset,
                    );
                }
            }
        } else {
            Self::baseline_CallBuiltin_Register_Register_i32_743_99c59::<592>(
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
        lhs: Register,
        rhs: crate::src::codegen::x64::register_x64::Register,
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
                    Self::baseline_CallBuiltin_Register_Register_i32_743_99c59::<585>(
                        this,
                        Self::RegisterOperand(this, 0),
                        kInterpreterAccumulatorRegister,
                        feedback_index_offset,
                    );
                }
                BinaryOperationFeedback::kSignedSmall => {
                    Self::baseline_CallBuiltin_Register_Register_i32_743_99c59::<586>(
                        this,
                        Self::RegisterOperand(this, 0),
                        kInterpreterAccumulatorRegister,
                        feedback_index_offset,
                    );
                }
                _ => {
                    Self::baseline_CallBuiltin_Register_Register_i32_743_99c59::<584>(
                        this,
                        Self::RegisterOperand(this, 0),
                        kInterpreterAccumulatorRegister,
                        feedback_index_offset,
                    );
                }
            }
        } else {
            Self::baseline_CallBuiltin_Register_Register_i32_743_99c59::<584>(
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
        lhs: Register,
        rhs: crate::src::codegen::x64::register_x64::Register,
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
                    Self::baseline_CallBuiltin_Register_Register_i32_743_99c59::<597>(
                        this,
                        Self::RegisterOperand(this, 0),
                        kInterpreterAccumulatorRegister,
                        feedback_index_offset,
                    );
                }
                BinaryOperationFeedback::kSignedSmall => {
                    Self::baseline_CallBuiltin_Register_Register_i32_743_99c59::<598>(
                        this,
                        Self::RegisterOperand(this, 0),
                        kInterpreterAccumulatorRegister,
                        feedback_index_offset,
                    );
                }
                _ => {
                    Self::baseline_CallBuiltin_Register_Register_i32_743_99c59::<596>(
                        this,
                        Self::RegisterOperand(this, 0),
                        kInterpreterAccumulatorRegister,
                        feedback_index_offset,
                    );
                }
            }
        } else {
            Self::baseline_CallBuiltin_Register_Register_i32_743_99c59::<596>(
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
        lhs: Register,
        rhs: crate::src::codegen::x64::register_x64::Register,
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
                    Self::baseline_CallBuiltin_Register_Register_i32_743_99c59::<601>(
                        this,
                        Self::RegisterOperand(this, 0),
                        kInterpreterAccumulatorRegister,
                        feedback_index_offset,
                    );
                }
                BinaryOperationFeedback::kSignedSmall => {
                    Self::baseline_CallBuiltin_Register_Register_i32_743_99c59::<602>(
                        this,
                        Self::RegisterOperand(this, 0),
                        kInterpreterAccumulatorRegister,
                        feedback_index_offset,
                    );
                }
                _ => {
                    Self::baseline_CallBuiltin_Register_Register_i32_743_99c59::<600>(
                        this,
                        Self::RegisterOperand(this, 0),
                        kInterpreterAccumulatorRegister,
                        feedback_index_offset,
                    );
                }
            }
        } else {
            Self::baseline_CallBuiltin_Register_Register_i32_743_99c59::<600>(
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
        lhs: Register,
        rhs: crate::src::codegen::x64::register_x64::Register,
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
                    Self::baseline_CallBuiltin_Register_Register_i32_743_99c59::<605>(
                        this,
                        Self::RegisterOperand(this, 0),
                        kInterpreterAccumulatorRegister,
                        feedback_index_offset,
                    );
                }
                BinaryOperationFeedback::kSignedSmall => {
                    Self::baseline_CallBuiltin_Register_Register_i32_743_99c59::<606>(
                        this,
                        Self::RegisterOperand(this, 0),
                        kInterpreterAccumulatorRegister,
                        feedback_index_offset,
                    );
                }
                _ => {
                    Self::baseline_CallBuiltin_Register_Register_i32_743_99c59::<604>(
                        this,
                        Self::RegisterOperand(this, 0),
                        kInterpreterAccumulatorRegister,
                        feedback_index_offset,
                    );
                }
            }
        } else {
            Self::baseline_CallBuiltin_Register_Register_i32_743_99c59::<604>(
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
        lhs: Register,
        rhs: crate::src::codegen::x64::register_x64::Register,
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
                    Self::CallBuiltin_Register_Tagged_Smi_i32_743::<555>(
                        this,
                        kInterpreterAccumulatorRegister,
                        Self::IntAsSmi(this, 0),
                        feedback_index_offset,
                    );
                }
                BinaryOperationFeedback::kSignedSmall => {
                    Self::CallBuiltin_Register_Tagged_Smi_i32_743::<556>(
                        this,
                        kInterpreterAccumulatorRegister,
                        Self::IntAsSmi(this, 0),
                        feedback_index_offset,
                    );
                }
                BinaryOperationFeedback::kNumber => {
                    Self::CallBuiltin_Register_Tagged_Smi_i32_743::<557>(
                        this,
                        kInterpreterAccumulatorRegister,
                        Self::IntAsSmi(this, 0),
                        feedback_index_offset,
                    );
                }
                BinaryOperationFeedback::kString => {
                    Self::CallBuiltin_Register_Tagged_Smi_i32_743::<558>(
                        this,
                        kInterpreterAccumulatorRegister,
                        Self::IntAsSmi(this, 0),
                        feedback_index_offset,
                    );
                }
                _ => {
                    Self::CallBuiltin_Register_Tagged_Smi_i32_743::<608>(
                        this,
                        kInterpreterAccumulatorRegister,
                        Self::IntAsSmi(this, 0),
                        feedback_index_offset,
                    );
                }
            }
        } else {
            Self::CallBuiltin_Register_Tagged_Smi_i32_743::<608>(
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
    pub unsafe fn call_Register_Tagged_Smi(
        this: *const Self,
        lhs: crate::src::codegen::x64::register_x64::Register,
        rhs: Tagged_Smi,
    ) -> bool {
        BaselineCompiler::baseline_TryEmitInlineSmiBinaryOperation_Type_i32_Register_Tagged_Smi_1502_c9c65::<0, 556, 608>(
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
                    Self::CallBuiltin_Register_Tagged_Smi_i32_743::<561>(
                        this,
                        kInterpreterAccumulatorRegister,
                        Self::IntAsSmi(this, 0),
                        feedback_index_offset,
                    );
                }
                BinaryOperationFeedback::kSignedSmall => {
                    Self::CallBuiltin_Register_Tagged_Smi_i32_743::<562>(
                        this,
                        kInterpreterAccumulatorRegister,
                        Self::IntAsSmi(this, 0),
                        feedback_index_offset,
                    );
                }
                BinaryOperationFeedback::kNumber => {
                    Self::CallBuiltin_Register_Tagged_Smi_i32_743::<563>(
                        this,
                        kInterpreterAccumulatorRegister,
                        Self::IntAsSmi(this, 0),
                        feedback_index_offset,
                    );
                }
                _ => {
                    Self::CallBuiltin_Register_Tagged_Smi_i32_743::<609>(
                        this,
                        kInterpreterAccumulatorRegister,
                        Self::IntAsSmi(this, 0),
                        feedback_index_offset,
                    );
                }
            }
        } else {
            Self::CallBuiltin_Register_Tagged_Smi_i32_743::<609>(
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
    pub unsafe fn call_Register_Tagged_Smi(
        this: *const Self,
        lhs: crate::src::codegen::x64::register_x64::Register,
        rhs: Tagged_Smi,
    ) -> bool {
        BaselineCompiler::baseline_TryEmitInlineSmiBinaryOperation_Type_i32_Register_Tagged_Smi_1502_c9c65::<1, 562, 609>(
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
                    Self::CallBuiltin_Register_Tagged_Smi_i32_743::<566>(
                        this,
                        kInterpreterAccumulatorRegister,
                        Self::IntAsSmi(this, 0),
                        feedback_index_offset,
                    );
                }
                BinaryOperationFeedback::kSignedSmall => {
                    Self::CallBuiltin_Register_Tagged_Smi_i32_743::<567>(
                        this,
                        kInterpreterAccumulatorRegister,
                        Self::IntAsSmi(this, 0),
                        feedback_index_offset,
                    );
                }
                BinaryOperationFeedback::kNumber => {
                    Self::CallBuiltin_Register_Tagged_Smi_i32_743::<568>(
                        this,
                        kInterpreterAccumulatorRegister,
                        Self::IntAsSmi(this, 0),
                        feedback_index_offset,
                    );
                }
                _ => {
                    Self::CallBuiltin_Register_Tagged_Smi_i32_743::<610>(
                        this,
                        kInterpreterAccumulatorRegister,
                        Self::IntAsSmi(this, 0),
                        feedback_index_offset,
                    );
                }
            }
        } else {
            Self::CallBuiltin_Register_Tagged_Smi_i32_743::<610>(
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
    pub unsafe fn call_Register_Tagged_Smi(
        this: *const Self,
        lhs: crate::src::codegen::x64::register_x64::Register,
        rhs: Tagged_Smi,
    ) -> bool {
        false
    }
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
                    Self::CallBuiltin_Register_Tagged_Smi_i32_743::<571>(
                        this,
                        kInterpreterAccumulatorRegister,
                        Self::IntAsSmi(this, 0),
                        feedback_index_offset,
                    );
                }
                BinaryOperationFeedback::kSignedSmall => {
                    Self::CallBuiltin_Register_Tagged_Smi_i32_743::<572>(
                        this,
                        kInterpreterAccumulatorRegister,
                        Self::IntAsSmi(this, 0),
                        feedback_index_offset,
                    );
                }
                BinaryOperationFeedback::kNumber => {
                    Self::CallBuiltin_Register_Tagged_Smi_i32_743::<573>(
                        this,
                        kInterpreterAccumulatorRegister,
                        Self::IntAsSmi(this, 0),
                        feedback_index_offset,
                    );
                }
                _ => {
                    Self::CallBuiltin_Register_Tagged_Smi_i32_743::<611>(
                        this,
                        kInterpreterAccumulatorRegister,
                        Self::IntAsSmi(this, 0),
                        feedback_index_offset,
                    );
                }
            }
        } else {
            Self::CallBuiltin_Register_Tagged_Smi_i32_743::<611>(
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
    pub unsafe fn call_Register_Tagged_Smi(
        this: *const Self,
        lhs: crate::src::codegen::x64::register_x64::Register,
        rhs: Tagged_Smi,
    ) -> bool {
        false
    }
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
                    Self::CallBuiltin_Register_Tagged_Smi_i32_743::<576>(
                        this,
                        kInterpreterAccumulatorRegister,
                        Self::IntAsSmi(this, 0),
                        feedback_index_offset,
                    );
                }
                BinaryOperationFeedback::kSignedSmall => {
                    Self::CallBuiltin_Register_Tagged_Smi_i32_743::<577>(
                        this,
                        kInterpreterAccumulatorRegister,
                        Self::IntAsSmi(this, 0),
                        feedback_index_offset,
                    );
                }
                BinaryOperationFeedback::kNumber => {
                    Self::CallBuiltin_Register_Tagged_Smi_i32_743::<578>(
                        this,
                        kInterpreterAccumulatorRegister,
                        Self::IntAsSmi(this, 0),
                        feedback_index_offset,
                    );
                }
                _ => {
                    Self::CallBuiltin_Register_Tagged_Smi_i32_743::<612>(
                        this,
                        kInterpreterAccumulatorRegister,
                        Self::IntAsSmi(this, 0),
                        feedback_index_offset,
                    );
                }
            }
        } else {
            Self::CallBuiltin_Register_Tagged_Smi_i32_743::<612>(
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
    pub unsafe fn call_Register_Tagged_Smi(
        this: *const Self,
        lhs: crate::src::codegen::x64::register_x64::Register,
        rhs: Tagged_Smi,
    ) -> bool {
        false
    }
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
                    Self::CallBuiltin_Register_Tagged_Smi_i32_743::<589>(
                        this,
                        kInterpreterAccumulatorRegister,
                        Self::IntAsSmi(this, 0),
                        feedback_index_offset,
                    );
                }
                BinaryOperationFeedback::kSignedSmall => {
                    Self::CallBuiltin_Register_Tagged_Smi_i32_743::<590>(
                        this,
                        kInterpreterAccumulatorRegister,
                        Self::IntAsSmi(this, 0),
                        feedback_index_offset,
                    );
                }
                _ => {
                    Self::CallBuiltin_Register_Tagged_Smi_i32_743::<615>(
                        this,
                        kInterpreterAccumulatorRegister,
                        Self::IntAsSmi(this, 0),
                        feedback_index_offset,
                    );
                }
            }
        } else {
            Self::CallBuiltin_Register_Tagged_Smi_i32_743::<615>(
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
    pub unsafe fn call_Register_Tagged_Smi(
        this: *const Self,
        lhs: crate::src::codegen::x64::register_x64::Register,
        rhs: Tagged_Smi,
    ) -> bool {
        BaselineCompiler::baseline_TryEmitInlineSmiBinaryOperation_Type_i32_Register_Tagged_Smi_1502_302df::<7, 590, 615>(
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
                    Self::CallBuiltin_Register_Tagged_Smi_i32_743::<593>(
                        this,
                        kInterpreterAccumulatorRegister,
                        Self::IntAsSmi(this, 0),
                        feedback_index_offset,
                    );
                }
                BinaryOperationFeedback::kSignedSmall => {
                    Self::CallBuiltin_Register_Tagged_Smi_i32_743::<594>(
                        this,
                        kInterpreterAccumulatorRegister,
                        Self::IntAsSmi(this, 0),
                        feedback_index_offset,
                    );
                }
                _ => {
                    Self::CallBuiltin_Register_Tagged_Smi_i32_743::<616>(
                        this,
                        kInterpreterAccumulatorRegister,
                        Self::IntAsSmi(this, 0),
                        feedback_index_offset,
                    );
                }
            }
        } else {
            Self::CallBuiltin_Register_Tagged_Smi_i32_743::<616>(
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
    pub unsafe fn call_Register_Tagged_Smi(
        this: *const Self,
        lhs: crate::src::codegen::x64::register_x64::Register,
        rhs: Tagged_Smi,
    ) -> bool {
        BaselineCompiler::baseline_TryEmitInlineSmiBinaryOperation_Type_i32_Register_Tagged_Smi_1502_302df::<8, 594, 616>(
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
                    Self::CallBuiltin_Register_Tagged_Smi_i32_743::<585>(
                        this,
                        kInterpreterAccumulatorRegister,
                        Self::IntAsSmi(this, 0),
                        feedback_index_offset,
                    );
                }
                BinaryOperationFeedback::kSignedSmall => {
                    Self::CallBuiltin_Register_Tagged_Smi_i32_743::<586>(
                        this,
                        kInterpreterAccumulatorRegister,
                        Self::IntAsSmi(this, 0),
                        feedback_index_offset,
                    );
                }
                _ => {
                    Self::CallBuiltin_Register_Tagged_Smi_i32_743::<614>(
                        this,
                        kInterpreterAccumulatorRegister,
                        Self::IntAsSmi(this, 0),
                        feedback_index_offset,
                    );
                }
            }
        } else {
            Self::CallBuiltin_Register_Tagged_Smi_i32_743::<614>(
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
    pub unsafe fn call_Register_Tagged_Smi(
        this: *const Self,
        lhs: crate::src::codegen::x64::register_x64::Register,
        rhs: Tagged_Smi,
    ) -> bool {
        BaselineCompiler::baseline_TryEmitInlineSmiBinaryOperation_Type_i32_Register_Tagged_Smi_1502_302df::<6, 586, 614>(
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
                    Self::CallBuiltin_Register_Tagged_Smi_i32_743::<597>(
                        this,
                        kInterpreterAccumulatorRegister,
                        Self::IntAsSmi(this, 0),
                        feedback_index_offset,
                    );
                }
                BinaryOperationFeedback::kSignedSmall => {
                    Self::CallBuiltin_Register_Tagged_Smi_i32_743::<598>(
                        this,
                        kInterpreterAccumulatorRegister,
                        Self::IntAsSmi(this, 0),
                        feedback_index_offset,
                    );
                }
                _ => {
                    Self::CallBuiltin_Register_Tagged_Smi_i32_743::<617>(
                        this,
                        kInterpreterAccumulatorRegister,
                        Self::IntAsSmi(this, 0),
                        feedback_index_offset,
                    );
                }
            }
        } else {
            Self::CallBuiltin_Register_Tagged_Smi_i32_743::<617>(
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
    pub unsafe fn call_Register_Tagged_Smi(
        this: *const Self,
        lhs: crate::src::codegen::x64::register_x64::Register,
        rhs: Tagged_Smi,
    ) -> bool {
        false
    }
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
                    Self::CallBuiltin_Register_Tagged_Smi_i32_743::<601>(
                        this,
                        kInterpreterAccumulatorRegister,
                        Self::IntAsSmi(this, 0),
                        feedback_index_offset,
                    );
                }
                BinaryOperationFeedback::kSignedSmall => {
                    Self::CallBuiltin_Register_Tagged_Smi_i32_743::<602>(
                        this,
                        kInterpreterAccumulatorRegister,
                        Self::IntAsSmi(this, 0),
                        feedback_index_offset,
                    );
                }
                _ => {
                    Self::CallBuiltin_Register_Tagged_Smi_i32_743::<618>(
                        this,
                        kInterpreterAccumulatorRegister,
                        Self::IntAsSmi(this, 0),
                        feedback_index_offset,
                    );
                }
            }
        } else {
            Self::CallBuiltin_Register_Tagged_Smi_i32_743::<618>(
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
    pub unsafe fn call_Register_Tagged_Smi(
        this: *const Self,
        lhs: crate::src::codegen::x64::register_x64::Register,
        rhs: Tagged_Smi,
    ) -> bool {
        BaselineCompiler::baseline_TryEmitInlineSmiBinaryOperation_Type_i32_Register_Tagged_Smi_1502_302df::<10, 602, 618>(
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
                    Self::CallBuiltin_Register_Tagged_Smi_i32_743::<605>(
                        this,
                        kInterpreterAccumulatorRegister,
                        Self::IntAsSmi(this, 0),
                        feedback_index_offset,
                    );
                }
                BinaryOperationFeedback::kSignedSmall => {
                    Self::CallBuiltin_Register_Tagged_Smi_i32_743::<606>(
                        this,
                        kInterpreterAccumulatorRegister,
                        Self::IntAsSmi(this, 0),
                        feedback_index_offset,
                    );
                }
                _ => {
                    Self::CallBuiltin_Register_Tagged_Smi_i32_743::<619>(
                        this,
                        kInterpreterAccumulatorRegister,
                        Self::IntAsSmi(this, 0),
                        feedback_index_offset,
                    );
                }
            }
        } else {
            Self::CallBuiltin_Register_Tagged_Smi_i32_743::<619>(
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
    pub unsafe fn call_Register_Tagged_Smi(
        this: *const Self,
        lhs: crate::src::codegen::x64::register_x64::Register,
        rhs: Tagged_Smi,
    ) -> bool {
        false
    }
}

impl BaselineCompiler {
    pub unsafe fn VisitInc(this: *mut Self) {
        let feedback_index_offset =
            BytecodeArrayIterator::GetEmbeddedFeedbackOffset(Self::iterator(this), kUnaryEmbeddedFeedbackOperandIndex);
        let feedback_type =
            BinaryOperationFeedback::DecodeTypeIndex(Self::EmbeddedFeedback(this, kUnaryEmbeddedFeedbackOperandIndex));
        if Self::TryEmitInlineSmiUnary::<14, 691, 689>(this, feedback_type, feedback_index_offset) {
            return;
        }
        if (*this).allow_sparkplug_plus_ {
            match feedback_type {
                BinaryOperationFeedback::kNone => {
                    Self::CallBuiltin_Register_i32_743::<
                        UnaryOp_WithEmbeddedFeedbackOffsetDescriptor,
                        690,
                        { UnaryOp_WithEmbeddedFeedbackOffsetDescriptor::kNoContext },
                    >(this, kInterpreterAccumulatorRegister, feedback_index_offset);
                }
                BinaryOperationFeedback::kSignedSmall => {
                    Self::CallBuiltin_Register_i32_743::<
                        UnaryOp_WithEmbeddedFeedbackOffsetDescriptor,
                        691,
                        { UnaryOp_WithEmbeddedFeedbackOffsetDescriptor::kNoContext },
                    >(this, kInterpreterAccumulatorRegister, feedback_index_offset);
                }
                _ => {
                    Self::CallBuiltin_Register_i32_743::<
                        UnaryOp_WithEmbeddedFeedbackOffsetDescriptor,
                        689,
                        { UnaryOp_WithEmbeddedFeedbackOffsetDescriptor::kNoContext },
                    >(this, kInterpreterAccumulatorRegister, feedback_index_offset);
                }
            }
        } else {
            Self::CallBuiltin_Register_i32_743::<
                UnaryOp_WithEmbeddedFeedbackOffsetDescriptor,
                689,
                { UnaryOp_WithEmbeddedFeedbackOffsetDescriptor::kNoContext },
            >(this, kInterpreterAccumulatorRegister, feedback_index_offset);
        }
    }

    pub unsafe fn VisitDec(this: *mut Self) {
        let feedback_index_offset =
            BytecodeArrayIterator::GetEmbeddedFeedbackOffset(Self::iterator(this), kUnaryEmbeddedFeedbackOperandIndex);
        let feedback_type =
            BinaryOperationFeedback::DecodeTypeIndex(Self::EmbeddedFeedback(this, kUnaryEmbeddedFeedbackOperandIndex));
        if Self::TryEmitInlineSmiUnary::<15, 687, 685>(this, feedback_type, feedback_index_offset) {
            return;
        }
        if (*this).allow_sparkplug_plus_ {
            match feedback_type {
                BinaryOperationFeedback::kNone => {
                    Self::CallBuiltin_Register_i32_743::<
                        UnaryOp_WithEmbeddedFeedbackOffsetDescriptor,
                        686,
                        { UnaryOp_WithEmbeddedFeedbackOffsetDescriptor::kNoContext },
                    >(this, kInterpreterAccumulatorRegister, feedback_index_offset);
                }
                BinaryOperationFeedback::kSignedSmall => {
                    Self::CallBuiltin_Register_i32_743::<
                        UnaryOp_WithEmbeddedFeedbackOffsetDescriptor,
                        687,
                        { UnaryOp_WithEmbeddedFeedbackOffsetDescriptor::kNoContext },
                    >(this, kInterpreterAccumulatorRegister, feedback_index_offset);
                }
                _ => {
                    Self::CallBuiltin_Register_i32_743::<
                        UnaryOp_WithEmbeddedFeedbackOffsetDescriptor,
                        685,
                        { UnaryOp_WithEmbeddedFeedbackOffsetDescriptor::kNoContext },
                    >(this, kInterpreterAccumulatorRegister, feedback_index_offset);
                }
            }
        } else {
            Self::CallBuiltin_Register_i32_743::<
                UnaryOp_WithEmbeddedFeedbackOffsetDescriptor,
                685,
                { UnaryOp_WithEmbeddedFeedbackOffsetDescriptor::kNoContext },
            >(this, kInterpreterAccumulatorRegister, feedback_index_offset);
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
                    Self::CallBuiltin_Register_i32_743::<
                        UnaryOp_WithEmbeddedFeedbackOffsetDescriptor,
                        694,
                        { UnaryOp_WithEmbeddedFeedbackOffsetDescriptor::kNoContext },
                    >(this, kInterpreterAccumulatorRegister, feedback_index_offset);
                }
                BinaryOperationFeedback::kSignedSmall => {
                    Self::CallBuiltin_Register_i32_743::<
                        UnaryOp_WithEmbeddedFeedbackOffsetDescriptor,
                        695,
                        { UnaryOp_WithEmbeddedFeedbackOffsetDescriptor::kNoContext },
                    >(this, kInterpreterAccumulatorRegister, feedback_index_offset);
                }
                BinaryOperationFeedback::kNumber => {
                    Self::CallBuiltin_Register_i32_743::<
                        UnaryOp_WithEmbeddedFeedbackOffsetDescriptor,
                        696,
                        { UnaryOp_WithEmbeddedFeedbackOffsetDescriptor::kNoContext },
                    >(this, kInterpreterAccumulatorRegister, feedback_index_offset);
                }
                _ => {
                    Self::CallBuiltin_Register_i32_743::<
                        UnaryOp_WithEmbeddedFeedbackOffsetDescriptor,
                        693,
                        { UnaryOp_WithEmbeddedFeedbackOffsetDescriptor::kNoContext },
                    >(this, kInterpreterAccumulatorRegister, feedback_index_offset);
                }
            }
        } else {
            Self::CallBuiltin_Register_i32_743::<
                UnaryOp_WithEmbeddedFeedbackOffsetDescriptor,
                693,
                { UnaryOp_WithEmbeddedFeedbackOffsetDescriptor::kNoContext },
            >(this, kInterpreterAccumulatorRegister, feedback_index_offset);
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
                    Self::CallBuiltin_Register_i32_743::<
                        UnaryOp_WithEmbeddedFeedbackOffsetDescriptor,
                        682,
                        { UnaryOp_WithEmbeddedFeedbackOffsetDescriptor::kNoContext },
                    >(this, kInterpreterAccumulatorRegister, feedback_index_offset);
                }
                BinaryOperationFeedback::kSignedSmall => {
                    Self::CallBuiltin_Register_i32_743::<
                        UnaryOp_WithEmbeddedFeedbackOffsetDescriptor,
                        683,
                        { UnaryOp_WithEmbeddedFeedbackOffsetDescriptor::kNoContext },
                    >(this, kInterpreterAccumulatorRegister, feedback_index_offset);
                }
                _ => {
                    Self::CallBuiltin_Register_i32_743::<
                        UnaryOp_WithEmbeddedFeedbackOffsetDescriptor,
                        681,
                        { UnaryOp_WithEmbeddedFeedbackOffsetDescriptor::kNoContext },
                    >(this, kInterpreterAccumulatorRegister, feedback_index_offset);
                }
            }
        } else {
            Self::CallBuiltin_Register_i32_743::<
                UnaryOp_WithEmbeddedFeedbackOffsetDescriptor,
                681,
                { UnaryOp_WithEmbeddedFeedbackOffsetDescriptor::kNoContext },
            >(this, kInterpreterAccumulatorRegister, feedback_index_offset);
        }
    }

    pub unsafe fn VisitToBooleanLogicalNot(this: *mut Self) {
        {
            rt::temp!(t_1, __Cr_function_fn_be4d5);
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
            rt::temp!(t_1, __Cr_function_fn_be4d5);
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
        Self::CallBuiltin_Register_u32_743::<UnaryOp_BaselineDescriptor, 148, { UnaryOp_BaselineDescriptor::kNoContext }>(
            this,
            kInterpreterAccumulatorRegister,
            Self::FeedbackSlot(this, 0),
        );
    }

    pub unsafe fn VisitDeletePropertyStrict(this: *mut Self) {
        rt::local!(scratch_scope, BaselineAssembler_ScratchRegisterScope);
        BaselineAssembler_ScratchRegisterScope::ctor(scratch_scope, &raw mut (*this).basm_);
        let _scratch_scope = rt::guard(scratch_scope);
        let scratch = BaselineAssembler_ScratchRegisterScope::AcquireScratch(scratch_scope);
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
        rt::local!(scratch_scope, BaselineAssembler_ScratchRegisterScope);
        BaselineAssembler_ScratchRegisterScope::ctor(scratch_scope, &raw mut (*this).basm_);
        let _scratch_scope = rt::guard(scratch_scope);
        let scratch = BaselineAssembler_ScratchRegisterScope::AcquireScratch(scratch_scope);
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
        rt::local!(scratch_scope, BaselineAssembler_ScratchRegisterScope);
        BaselineAssembler_ScratchRegisterScope::ctor(scratch_scope, &raw mut (*this).basm_);
        let _scratch_scope = rt::guard(scratch_scope);
        let prototype = BaselineAssembler_ScratchRegisterScope::AcquireScratch(scratch_scope);
        BaselineAssembler::LoadPrototype(&raw mut (*this).basm_, prototype, kInterpreterAccumulatorRegister);
        Self::StoreRegister(this, 0, prototype);
    }

    pub unsafe fn VisitFindNonDefaultConstructorOrConstruct(this: *mut Self) {
        rt::local!(accumulator_scope, SaveAccumulatorScope);
        SaveAccumulatorScope::ctor(accumulator_scope, this, &raw mut (*this).basm_);
        let _accumulator_scope = rt::guard(accumulator_scope);
        Self::CallBuiltin_915_Register_Register(this, Self::RegisterOperand(this, 0), Self::RegisterOperand(this, 1));
        Self::StoreRegisterPair(this, 2, kReturnRegister0, kReturnRegister1);
    }

    pub unsafe fn BuildCall_1_Register_Register_Register(
        this: *mut Self,
        slot: u32,
        arg_count: u32,
        args: Register,
        args_4: Register,
        args_5: Register,
    ) {
        let mut bitfield: u32 = 0;
        if CallTrampoline_Baseline_CompactDescriptor::EncodeBitField(arg_count, slot as usize, &raw mut bitfield) {
            Self::CallBuiltin_25_Register_u32_89d5(
                this,
                /* kFunction */ Self::RegisterOperand(this, 0),
                /* kActualArgumentsCount | kSlot */ bitfield,
                args,
                args_4,
                args_5,
            ); // Arguments
        } else {
            Self::CallBuiltin_26_Register_u32_9150(
                this,
                /* kFunction */ Self::RegisterOperand(this, 0),
                /* kActualArgumentsCount */ arg_count,
                /* kSlot */ slot,
                args,
                args_4,
                args_5,
            ); // Arguments
        }
    }

    pub unsafe fn BuildCall_1_Register_Register(
        this: *mut Self,
        slot: u32,
        arg_count: u32,
        args: Register,
        args_4: Register,
    ) {
        let mut bitfield: u32 = 0;
        if CallTrampoline_Baseline_CompactDescriptor::EncodeBitField(arg_count, slot as usize, &raw mut bitfield) {
            Self::CallBuiltin_25_Register_u32_13ea(
                this,
                /* kFunction */ Self::RegisterOperand(this, 0),
                /* kActualArgumentsCount | kSlot */ bitfield,
                args,
                args_4,
            ); // Arguments
        } else {
            Self::CallBuiltin_26_Register_u32_7118(
                this,
                /* kFunction */ Self::RegisterOperand(this, 0),
                /* kActualArgumentsCount */ arg_count,
                /* kSlot */ slot,
                args,
                args_4,
            ); // Arguments
        }
    }

    pub unsafe fn BuildCall_1_Register(this: *mut Self, slot: u32, arg_count: u32, args: Register) {
        let mut bitfield: u32 = 0;
        if CallTrampoline_Baseline_CompactDescriptor::EncodeBitField(arg_count, slot as usize, &raw mut bitfield) {
            Self::CallBuiltin_25_Register_u32_Register(
                this,
                /* kFunction */ Self::RegisterOperand(this, 0),
                /* kActualArgumentsCount | kSlot */ bitfield,
                args,
            ); // Arguments
        } else {
            Self::CallBuiltin_26_Register_u32_u32_Register(
                this,
                /* kFunction */ Self::RegisterOperand(this, 0),
                /* kActualArgumentsCount */ arg_count,
                /* kSlot */ slot,
                args,
            ); // Arguments
        }
    }

    pub unsafe fn BuildCall_0_RootIndex_Register_Register(
        this: *mut Self,
        slot: u32,
        arg_count: u32,
        args: RootIndex,
        args_4: Register,
        args_5: Register,
    ) {
        let mut bitfield: u32 = 0;
        if CallTrampoline_Baseline_CompactDescriptor::EncodeBitField(arg_count, slot as usize, &raw mut bitfield) {
            Self::CallBuiltin_23_Register_u32_6721(
                this,
                /* kFunction */ Self::RegisterOperand(this, 0),
                /* kActualArgumentsCount | kSlot */ bitfield,
                args,
                args_4,
                args_5,
            ); // Arguments
        } else {
            Self::CallBuiltin_24_Register_u32_744b(
                this,
                /* kFunction */ Self::RegisterOperand(this, 0),
                /* kActualArgumentsCount */ arg_count,
                /* kSlot */ slot,
                args,
                args_4,
                args_5,
            ); // Arguments
        }
    }

    pub unsafe fn BuildCall_0_RootIndex_Register(
        this: *mut Self,
        slot: u32,
        arg_count: u32,
        args: RootIndex,
        args_4: Register,
    ) {
        let mut bitfield: u32 = 0;
        if CallTrampoline_Baseline_CompactDescriptor::EncodeBitField(arg_count, slot as usize, &raw mut bitfield) {
            Self::CallBuiltin_23_Register_u32_0606(
                this,
                /* kFunction */ Self::RegisterOperand(this, 0),
                /* kActualArgumentsCount | kSlot */ bitfield,
                args,
                args_4,
            ); // Arguments
        } else {
            Self::CallBuiltin_24_Register_u32_65be(
                this,
                /* kFunction */ Self::RegisterOperand(this, 0),
                /* kActualArgumentsCount */ arg_count,
                /* kSlot */ slot,
                args,
                args_4,
            ); // Arguments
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
            Self::CallBuiltin_23_Register_u32_0e7c(
                this,
                /* kFunction */ Self::RegisterOperand(this, 0),
                /* kActualArgumentsCount | kSlot */ bitfield,
                args,
                args_4,
            ); // Arguments
        } else {
            Self::CallBuiltin_24_Register_u32_c9a1(
                this,
                /* kFunction */ Self::RegisterOperand(this, 0),
                /* kActualArgumentsCount */ arg_count,
                /* kSlot */ slot,
                args,
                args_4,
            ); // Arguments
        }
    }

    pub unsafe fn BuildCall_0_RootIndex(this: *mut Self, slot: u32, arg_count: u32, args: RootIndex) {
        let mut bitfield: u32 = 0;
        if CallTrampoline_Baseline_CompactDescriptor::EncodeBitField(arg_count, slot as usize, &raw mut bitfield) {
            Self::CallBuiltin_23_Register_u32_RootIndex(
                this,
                /* kFunction */ Self::RegisterOperand(this, 0),
                /* kActualArgumentsCount | kSlot */ bitfield,
                args,
            ); // Arguments
        } else {
            Self::CallBuiltin_24_Register_u32_u32_RootIndex(
                this,
                /* kFunction */ Self::RegisterOperand(this, 0),
                /* kActualArgumentsCount */ arg_count,
                /* kSlot */ slot,
                args,
            ); // Arguments
        }
    }

    pub unsafe fn VisitCallAnyReceiver(this: *mut Self) {
        let args = BytecodeArrayIterator::GetRegisterListOperand(Self::iterator(this), 1);
        let arg_count = args.register_count() as u32;
        Self::BuildCall::<27, 28>(this, Self::FeedbackSlot(this, 3), arg_count, args);
    }

    pub unsafe fn VisitCallProperty(this: *mut Self) {
        let args = BytecodeArrayIterator::GetRegisterListOperand(Self::iterator(this), 1);
        let arg_count = args.register_count() as u32;
        Self::BuildCall::<25, 26>(this, Self::FeedbackSlot(this, 3), arg_count, args);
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
        let spread_register = args.last_register();
        args = RegisterList::Truncate(&raw mut args, args.register_count().wrapping_sub(1));
        let arg_count = args.register_count() as u32;
        Self::CallBuiltin_35_Register_u32_1491(
            this,
            /* kFunction */ Self::RegisterOperand(this, 0),
            /* kActualArgumentsCount */ arg_count,
            /* kSpread */ spread_register,
            /* kSlot */ Self::FeedbackSlot(this, 3),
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
                rt::local!(scratch_scope, BaselineAssembler_ScratchRegisterScope);
                BaselineAssembler_ScratchRegisterScope::ctor(scratch_scope, &raw mut (*this).basm_);
                let _scratch_scope = rt::guard(scratch_scope);
                let out_reg = BaselineAssembler_ScratchRegisterScope::AcquireScratch(scratch_scope);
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
        // Load context for LoadNativeContextSlot.
        BaselineAssembler::LoadContext(&raw mut (*this).basm_, kContextRegister);
        BaselineAssembler::LoadNativeContextSlot(
            &raw mut (*this).basm_,
            kJavaScriptCallTargetRegister,
            BytecodeArrayIterator::GetNativeContextIndexOperand(Self::iterator(this), 0),
        );
        Self::CallBuiltin_20_Register_u32_6753(
            this,
            /* kFunction */ kJavaScriptCallTargetRegister,
            /* kActualArgumentsCount */ arg_count,
            /* kReceiver */ root_index::kUndefinedValue,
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
        Self::CallBuiltin_RegisterList::<
            CopyDataPropertiesDescriptor,
            192,
            { CopyDataPropertiesDescriptor::kParameterCount },
            { CopyDataPropertiesDescriptor::kMaxRegisterParams },
            { CopyDataPropertiesDescriptor::kNoContext },
        >(this, args);
    }

    pub unsafe fn VisitIntrinsicCopyDataPropertiesWithExcludedPropertiesOnStack(this: *mut Self, args: RegisterList) {
        rt::local!(scratch_scope, BaselineAssembler_ScratchRegisterScope);
        BaselineAssembler_ScratchRegisterScope::ctor(scratch_scope, &raw mut (*this).basm_);
        let _scratch_scope = rt::guard(scratch_scope);
        let rscratch = BaselineAssembler_ScratchRegisterScope::AcquireScratch(scratch_scope);
        // Use an offset from args[0] instead of args[1] to pass a valid "end of"
        // pointer in the case where args.register_count() == 1.
        BaselineAssembler::RegisterFrameAddress(
            &raw mut (*this).basm_,
            Register::new(args.op_index(0).index().wrapping_add(1)),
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
        Self::CallBuiltin_RegisterList::<
            CreateIterResultObjectDescriptor,
            409,
            { CreateIterResultObjectDescriptor::kParameterCount },
            { CreateIterResultObjectDescriptor::kMaxRegisterParams },
            { CreateIterResultObjectDescriptor::kNoContext },
        >(this, args);
    }

    pub unsafe fn VisitIntrinsicCreateAsyncFromSyncIterator(this: *mut Self, args: RegisterList) {
        Self::baseline_CallBuiltin_Register_743_835f3::<
            CreateAsyncFromSyncIteratorBaselineDescriptor,
            1133,
            { CreateAsyncFromSyncIteratorBaselineDescriptor::kNoContext },
        >(this, args.op_index(0));
    }

    pub unsafe fn VisitIntrinsicCreateJSGeneratorObject(this: *mut Self, args: RegisterList) {
        Self::CallBuiltin_RegisterList::<
            CreateGeneratorObjectDescriptor,
            410,
            { CreateGeneratorObjectDescriptor::kParameterCount },
            { CreateGeneratorObjectDescriptor::kMaxRegisterParams },
            { CreateGeneratorObjectDescriptor::kNoContext },
        >(this, args);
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
        Self::CallBuiltin::<
            GetImportMetaObjectBaselineDescriptor,
            1130,
            { GetImportMetaObjectBaselineDescriptor::kNoContext },
        >(this);
    }

    pub unsafe fn VisitIntrinsicAsyncFunctionAwait(this: *mut Self, args: RegisterList) {
        Self::CallBuiltin_RegisterList::<
            AsyncFunctionAwaitDescriptor,
            275,
            { AsyncFunctionAwaitDescriptor::kParameterCount },
            { AsyncFunctionAwaitDescriptor::kMaxRegisterParams },
            { AsyncFunctionAwaitDescriptor::kNoContext },
        >(this, args);
    }

    pub unsafe fn VisitIntrinsicAsyncFunctionEnter(this: *mut Self, args: RegisterList) {
        Self::CallBuiltin_RegisterList::<
            AsyncFunctionEnterDescriptor,
            271,
            { AsyncFunctionEnterDescriptor::kParameterCount },
            { AsyncFunctionEnterDescriptor::kMaxRegisterParams },
            { AsyncFunctionEnterDescriptor::kNoContext },
        >(this, args);
    }

    pub unsafe fn VisitIntrinsicAsyncFunctionReject(this: *mut Self, args: RegisterList) {
        Self::CallBuiltin_RegisterList::<
            AsyncFunctionRejectDescriptor,
            272,
            { AsyncFunctionRejectDescriptor::kParameterCount },
            { AsyncFunctionRejectDescriptor::kMaxRegisterParams },
            { AsyncFunctionRejectDescriptor::kNoContext },
        >(this, args);
    }

    pub unsafe fn VisitIntrinsicAsyncFunctionResolve(this: *mut Self, args: RegisterList) {
        Self::CallBuiltin_RegisterList::<
            AsyncFunctionResolveDescriptor,
            273,
            { AsyncFunctionResolveDescriptor::kParameterCount },
            { AsyncFunctionResolveDescriptor::kMaxRegisterParams },
            { AsyncFunctionResolveDescriptor::kNoContext },
        >(this, args);
    }

    pub unsafe fn VisitIntrinsicGeneratorYieldResult(this: *mut Self, args: RegisterList) {
        let generator = WriteBarrierDescriptor::ObjectRegister();
        let mut allocate = Label::new();
        let mut done = Label::new();
        BaselineAssembler::LoadRegister(&raw mut (*this).basm_, generator, args.op_index(1)); // generator
        // Check whether the caller asked to skip result allocation
        // (resume_mode_ == kNextTrySkipAlloc).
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
        // Skip allocation: ack handshake and return bare value.
        BaselineAssembler::StoreTaggedSignedField(
            &raw mut (*this).basm_,
            generator,
            offset_of!(JSGeneratorObject, resume_mode_) as i32,
            Smi::FromInt(JSGeneratorObject::kNextAllocSkipped as i32),
        );
        BaselineAssembler::LoadRegister(&raw mut (*this).basm_, kInterpreterAccumulatorRegister, args.op_index(0)); // value
        BaselineAssembler::Jump(&raw mut (*this).basm_, &raw mut done, Label::kFar);
        BaselineAssembler::Bind(&raw mut (*this).basm_, &raw mut allocate);
        Self::CallBuiltin_409_Register_RootIndex(this, args.op_index(0), root_index::kFalseValue);
        BaselineAssembler::Bind(&raw mut (*this).basm_, &raw mut done);
    }

    pub unsafe fn VisitIntrinsicAsyncGeneratorAwait(this: *mut Self, args: RegisterList) {
        Self::CallBuiltin_RegisterList::<
            AsyncGeneratorAwaitDescriptor,
            887,
            { AsyncGeneratorAwaitDescriptor::kParameterCount },
            { AsyncGeneratorAwaitDescriptor::kMaxRegisterParams },
            { AsyncGeneratorAwaitDescriptor::kNoContext },
        >(this, args);
    }

    pub unsafe fn VisitIntrinsicAsyncGeneratorReject(this: *mut Self, args: RegisterList) {
        Self::CallBuiltin_RegisterList::<
            AsyncGeneratorRejectDescriptor,
            879,
            { AsyncGeneratorRejectDescriptor::kParameterCount },
            { AsyncGeneratorRejectDescriptor::kMaxRegisterParams },
            { AsyncGeneratorRejectDescriptor::kNoContext },
        >(this, args);
    }

    pub unsafe fn VisitIntrinsicAsyncGeneratorResolve(this: *mut Self, args: RegisterList) {
        Self::CallBuiltin_RegisterList::<
            AsyncGeneratorResolveDescriptor,
            878,
            { AsyncGeneratorResolveDescriptor::kParameterCount },
            { AsyncGeneratorResolveDescriptor::kMaxRegisterParams },
            { AsyncGeneratorResolveDescriptor::kNoContext },
        >(this, args);
    }

    pub unsafe fn VisitIntrinsicAsyncGeneratorYieldWithAwait(this: *mut Self, args: RegisterList) {
        Self::CallBuiltin_RegisterList::<
            AsyncGeneratorYieldWithAwaitDescriptor,
            880,
            { AsyncGeneratorYieldWithAwaitDescriptor::kParameterCount },
            { AsyncGeneratorYieldWithAwaitDescriptor::kMaxRegisterParams },
            { AsyncGeneratorYieldWithAwaitDescriptor::kNoContext },
        >(this, args);
    }

    pub unsafe fn VisitConstruct(this: *mut Self) {
        let args = BytecodeArrayIterator::GetRegisterListOperand(Self::iterator(this), 1);
        let arg_count = JSParameterCount(args.register_count()) as u32;
        Self::CallBuiltin_59_Register_5dea(
            this,
            /* kFunction */ Self::RegisterOperand(this, 0),
            /* kNewTarget */ kInterpreterAccumulatorRegister,
            /* kActualArgumentsCount */ arg_count,
            /* kSlot */ Self::FeedbackSlot(this, 3),
            /* kReceiver */ root_index::kUndefinedValue,
            args,
        );
    }

    pub unsafe fn VisitConstructWithSpread(this: *mut Self) {
        let mut args = BytecodeArrayIterator::GetRegisterListOperand(Self::iterator(this), 1);
        // Do not push the spread argument
        let spread_register = args.last_register();
        args = RegisterList::Truncate(&raw mut args, args.register_count().wrapping_sub(1));
        let arg_count = JSParameterCount(args.register_count()) as u32;
        let new_target = StaticCallInterfaceDescriptor::<ConstructWithSpread_BaselineDescriptor>::internal_GetRegisterParameter_i32_ac0f9(ConstructWithSpread_BaselineDescriptor::kNewTarget as i32);
        BaselineAssembler::baseline_Move_Register_Register_d40a7(
            &raw mut (*this).basm_,
            new_target,
            kInterpreterAccumulatorRegister,
        );
        Self::CallBuiltin_51_Register_1c90(
            this,
            /* kFunction */ Self::RegisterOperand(this, 0),
            /* kNewTarget */ new_target,
            /* kActualArgumentsCount */ arg_count,
            /* kSpread */ spread_register,
            /* kSlot */ Self::FeedbackSlotAsTagged(this, 3),
            /* kReceiver */ root_index::kUndefinedValue,
            args,
        );
    }

    pub unsafe fn VisitConstructForwardAllArgs(this: *mut Self) {
        let new_target = StaticCallInterfaceDescriptor::<ConstructForwardAllArgs_BaselineDescriptor>::internal_GetRegisterParameter_i32_ac0f9(ConstructForwardAllArgs_BaselineDescriptor::kNewTarget);
        BaselineAssembler::baseline_Move_Register_Register_d40a7(
            &raw mut (*this).basm_,
            new_target,
            kInterpreterAccumulatorRegister,
        );
        Self::CallBuiltin_56_Register_5713(
            this,
            /* kFunction */ Self::RegisterOperand(this, 0),
            /* kNewTarget */ new_target,
            Self::FeedbackSlotAsTagged(this, 1),
        ); // kSlot
    }

    pub unsafe fn GetCompareBranchCandidate(
        this: *mut Self,
    ) -> __Cr_optional_15d95<BaselineCompiler_CompareBranchCandidate> {
        if FlagValues::slow_debug_code.to_bool() {
            return __Cr_optional_15d95::<BaselineCompiler_CompareBranchCandidate>::__Cr_new_nullopt_t_7c9c5(nullopt);
        }
        let no_gc = internal_PerThreadAssertScopeEmpty_a2f5d::<false>::new();
        let mut next_iterator = rt::room!(BytecodeArrayIterator);
        BytecodeArrayIterator::Clone_(&raw mut next_iterator, Self::iterator(this), no_gc);
        let _next_iterator = rt::guard(&raw mut next_iterator);
        BytecodeArrayIterator::Advance(&raw mut next_iterator);
        match BytecodeArrayIterator::current_bytecode(&raw const next_iterator) {
            bytecode::kJumpIfTrue | bytecode::kJumpIfTrueConstant => {
                __Cr_optional_15d95::<BaselineCompiler_CompareBranchCandidate>::__Cr_new_T_389_124fd(
                    BaselineCompiler_CompareBranchCandidate {
                        true_offset: BytecodeArrayIterator::GetJumpTargetOffset(&raw const next_iterator),
                        false_offset: BytecodeArrayIterator::next_offset(&raw const next_iterator),
                    },
                )
            }
            bytecode::kJumpIfFalse | bytecode::kJumpIfFalseConstant => {
                __Cr_optional_15d95::<BaselineCompiler_CompareBranchCandidate>::__Cr_new_T_389_124fd(
                    BaselineCompiler_CompareBranchCandidate {
                        true_offset: BytecodeArrayIterator::next_offset(&raw const next_iterator),
                        false_offset: BytecodeArrayIterator::GetJumpTargetOffset(&raw const next_iterator),
                    },
                )
            }
            _ => __Cr_optional_15d95::<BaselineCompiler_CompareBranchCandidate>::__Cr_new_nullopt_t_7c9c5(nullopt),
        }
    }

    /// Emits an inlined Smi compare for |kOperation|, followed by a slow-path
    /// call to |kSmiBuiltin|. Returns false without emitting anything when
    /// inlining is disabled or when the compile-time embedded feedback hint is not
    /// exactly kSignedSmall.
    pub unsafe fn TryEmitInlineSmiCompare_16_642_636(
        this: *mut Self,
        feedback_type: CompareOperationFeedback_Type,
        feedback_index_offset: i32,
    ) -> bool {
        if !(*v8_flags.p()).sparkplug_inline_smi.to_bool() {
            return false;
        }
        if feedback_type != CompareOperationFeedback::kSignedSmall {
            return false;
        }
        let mut slow = Label::new();
        let mut done = Label::new();
        let mut if_true = Label::new();
        let mut candidate = Self::GetCompareBranchCandidate(this);
        rt::local!(scratch_scope, BaselineAssembler_ScratchRegisterScope);
        BaselineAssembler_ScratchRegisterScope::ctor(scratch_scope, &raw mut (*this).basm_);
        let _scratch_scope = rt::guard(scratch_scope);
        let mut lhs = BaselineAssembler_ScratchRegisterScope::AcquireScratch(scratch_scope);
        BaselineAssembler::baseline_Move_Register_Register_46cee(
            &raw mut (*this).basm_,
            lhs,
            Self::RegisterOperand(this, 0),
        );
        // Equal Smis have identical tagged values, so check lhs first and let a
        // tagged-equal hit return true without checking rhs. Only the not-equal
        // edge needs to verify rhs before returning false.
        BaselineAssembler::JumpIfNotSmi(&raw mut (*this).basm_, lhs, &raw mut slow, Label::kNear);
        let jump_if_true = BaselineCompiler_TryEmitInlineSmiCompare_16_642_636_Lambda {
            this_: this,
            lhs: &raw mut lhs,
            slow: &raw mut slow,
        };
        if candidate.__Cr_to_bool_const_b2e93() {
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
                    (*__Cr_optional_15d95::<BaselineCompiler_CompareBranchCandidate>::__Cr_op_arrow_020a9(
                        &raw mut candidate,
                    ))
                    .false_offset,
                    StrongAlias::<MarkAsIndirectJumpTargetTag, bool>::base_new_T_68e01(false),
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
                    (*__Cr_optional_15d95::<BaselineCompiler_CompareBranchCandidate>::__Cr_op_arrow_020a9(
                        &raw mut candidate,
                    ))
                    .true_offset,
                    StrongAlias::<MarkAsIndirectJumpTargetTag, bool>::base_new_T_68e01(false),
                ),
                Label::kFar,
            );
        } else {
            {
                rt::temp!(t_1, __Cr_function_fn_be4d5);
                __Cr_function_fn_be4d5::__Cr_ctor_Lambda_void_Lambda_647_041f1(t_1.p(), jump_if_true);
                Self::SelectBooleanConstant(this, kInterpreterAccumulatorRegister, t_1.live());
            }
            BaselineAssembler::Jump(&raw mut (*this).basm_, &raw mut done, Label::kFar);
        }
        BaselineAssembler::Bind(&raw mut (*this).basm_, &raw mut slow);
        if (*this).allow_sparkplug_plus_ {
            Self::baseline_CallBuiltin_Register_Register_i32_743_298db::<642>(
                this,
                Self::RegisterOperand(this, 0),
                kInterpreterAccumulatorRegister,
                feedback_index_offset,
            );
        } else {
            Self::baseline_CallBuiltin_Register_Register_i32_743_298db::<636>(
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
        if feedback_type != CompareOperationFeedback::kSignedSmall {
            return false;
        }
        let mut slow = Label::new();
        let mut done = Label::new();
        let mut if_true = Label::new();
        let mut candidate = Self::GetCompareBranchCandidate(this);
        rt::local!(scratch_scope, BaselineAssembler_ScratchRegisterScope);
        BaselineAssembler_ScratchRegisterScope::ctor(scratch_scope, &raw mut (*this).basm_);
        let _scratch_scope = rt::guard(scratch_scope);
        let mut lhs = BaselineAssembler_ScratchRegisterScope::AcquireScratch(scratch_scope);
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
        if candidate.__Cr_to_bool_const_b2e93() {
            BaselineCompiler_TryEmitInlineSmiCompare_20_664_656_Lambda::baseline_call_Label_ptr_Distance_const_58df3::<
                { kLessThan },
            >(&raw const jump_if_true, &raw mut if_true, Label::kNear);
            BaselineAssembler::LoadRoot(
                &raw mut (*this).basm_,
                kInterpreterAccumulatorRegister,
                root_index::kFalseValue,
            );
            BaselineAssembler::Jump(
                &raw mut (*this).basm_,
                Self::EnsureLabel(
                    this,
                    (*__Cr_optional_15d95::<BaselineCompiler_CompareBranchCandidate>::__Cr_op_arrow_020a9(
                        &raw mut candidate,
                    ))
                    .false_offset,
                    StrongAlias::<MarkAsIndirectJumpTargetTag, bool>::base_new_T_68e01(false),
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
                    (*__Cr_optional_15d95::<BaselineCompiler_CompareBranchCandidate>::__Cr_op_arrow_020a9(
                        &raw mut candidate,
                    ))
                    .true_offset,
                    StrongAlias::<MarkAsIndirectJumpTargetTag, bool>::base_new_T_68e01(false),
                ),
                Label::kFar,
            );
        } else {
            {
                rt::temp!(t_1, __Cr_function_fn_be4d5);
                __Cr_function_fn_be4d5::__Cr_ctor_Lambda_void_Lambda_647_6a286(t_1.p(), jump_if_true);
                Self::SelectBooleanConstant(this, kInterpreterAccumulatorRegister, t_1.live());
            }
            BaselineAssembler::Jump(&raw mut (*this).basm_, &raw mut done, Label::kFar);
        }
        BaselineAssembler::Bind(&raw mut (*this).basm_, &raw mut slow);
        if (*this).allow_sparkplug_plus_ {
            Self::baseline_CallBuiltin_Register_Register_i32_743_298db::<664>(
                this,
                Self::RegisterOperand(this, 0),
                kInterpreterAccumulatorRegister,
                feedback_index_offset,
            );
        } else {
            Self::baseline_CallBuiltin_Register_Register_i32_743_298db::<656>(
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
        if feedback_type != CompareOperationFeedback::kSignedSmall {
            return false;
        }
        let mut slow = Label::new();
        let mut done = Label::new();
        let mut if_true = Label::new();
        let mut candidate = Self::GetCompareBranchCandidate(this);
        rt::local!(scratch_scope, BaselineAssembler_ScratchRegisterScope);
        BaselineAssembler_ScratchRegisterScope::ctor(scratch_scope, &raw mut (*this).basm_);
        let _scratch_scope = rt::guard(scratch_scope);
        let mut lhs = BaselineAssembler_ScratchRegisterScope::AcquireScratch(scratch_scope);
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
        if candidate.__Cr_to_bool_const_b2e93() {
            BaselineCompiler_TryEmitInlineSmiCompare_21_672_658_Lambda::baseline_call_Label_ptr_Distance_const_58df3::<
                { kLessThanEqual },
            >(&raw const jump_if_true, &raw mut if_true, Label::kNear);
            BaselineAssembler::LoadRoot(
                &raw mut (*this).basm_,
                kInterpreterAccumulatorRegister,
                root_index::kFalseValue,
            );
            BaselineAssembler::Jump(
                &raw mut (*this).basm_,
                Self::EnsureLabel(
                    this,
                    (*__Cr_optional_15d95::<BaselineCompiler_CompareBranchCandidate>::__Cr_op_arrow_020a9(
                        &raw mut candidate,
                    ))
                    .false_offset,
                    StrongAlias::<MarkAsIndirectJumpTargetTag, bool>::base_new_T_68e01(false),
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
                    (*__Cr_optional_15d95::<BaselineCompiler_CompareBranchCandidate>::__Cr_op_arrow_020a9(
                        &raw mut candidate,
                    ))
                    .true_offset,
                    StrongAlias::<MarkAsIndirectJumpTargetTag, bool>::base_new_T_68e01(false),
                ),
                Label::kFar,
            );
        } else {
            {
                rt::temp!(t_1, __Cr_function_fn_be4d5);
                __Cr_function_fn_be4d5::__Cr_ctor_Lambda_void_Lambda_647_21efa(t_1.p(), jump_if_true);
                Self::SelectBooleanConstant(this, kInterpreterAccumulatorRegister, t_1.live());
            }
            BaselineAssembler::Jump(&raw mut (*this).basm_, &raw mut done, Label::kFar);
        }
        BaselineAssembler::Bind(&raw mut (*this).basm_, &raw mut slow);
        if (*this).allow_sparkplug_plus_ {
            Self::baseline_CallBuiltin_Register_Register_i32_743_298db::<672>(
                this,
                Self::RegisterOperand(this, 0),
                kInterpreterAccumulatorRegister,
                feedback_index_offset,
            );
        } else {
            Self::baseline_CallBuiltin_Register_Register_i32_743_298db::<658>(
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
        if feedback_type != CompareOperationFeedback::kSignedSmall {
            return false;
        }
        let mut slow = Label::new();
        let mut done = Label::new();
        let mut if_true = Label::new();
        let mut candidate = Self::GetCompareBranchCandidate(this);
        rt::local!(scratch_scope, BaselineAssembler_ScratchRegisterScope);
        BaselineAssembler_ScratchRegisterScope::ctor(scratch_scope, &raw mut (*this).basm_);
        let _scratch_scope = rt::guard(scratch_scope);
        let mut lhs = BaselineAssembler_ScratchRegisterScope::AcquireScratch(scratch_scope);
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
        if candidate.__Cr_to_bool_const_b2e93() {
            BaselineCompiler_TryEmitInlineSmiCompare_18_660_655_Lambda::baseline_call_Label_ptr_Distance_const_cf455::<
                { kLessThan },
            >(&raw const jump_if_true, &raw mut if_true, Label::kNear);
            BaselineAssembler::LoadRoot(
                &raw mut (*this).basm_,
                kInterpreterAccumulatorRegister,
                root_index::kFalseValue,
            );
            BaselineAssembler::Jump(
                &raw mut (*this).basm_,
                Self::EnsureLabel(
                    this,
                    (*__Cr_optional_15d95::<BaselineCompiler_CompareBranchCandidate>::__Cr_op_arrow_020a9(
                        &raw mut candidate,
                    ))
                    .false_offset,
                    StrongAlias::<MarkAsIndirectJumpTargetTag, bool>::base_new_T_68e01(false),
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
                    (*__Cr_optional_15d95::<BaselineCompiler_CompareBranchCandidate>::__Cr_op_arrow_020a9(
                        &raw mut candidate,
                    ))
                    .true_offset,
                    StrongAlias::<MarkAsIndirectJumpTargetTag, bool>::base_new_T_68e01(false),
                ),
                Label::kFar,
            );
        } else {
            {
                rt::temp!(t_1, __Cr_function_fn_be4d5);
                __Cr_function_fn_be4d5::__Cr_ctor_Lambda_void_Lambda_647_89acd(t_1.p(), jump_if_true);
                Self::SelectBooleanConstant(this, kInterpreterAccumulatorRegister, t_1.live());
            }
            BaselineAssembler::Jump(&raw mut (*this).basm_, &raw mut done, Label::kFar);
        }
        BaselineAssembler::Bind(&raw mut (*this).basm_, &raw mut slow);
        if (*this).allow_sparkplug_plus_ {
            Self::baseline_CallBuiltin_Register_Register_i32_743_298db::<660>(
                this,
                Self::RegisterOperand(this, 0),
                kInterpreterAccumulatorRegister,
                feedback_index_offset,
            );
        } else {
            Self::baseline_CallBuiltin_Register_Register_i32_743_298db::<655>(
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
        if feedback_type != CompareOperationFeedback::kSignedSmall {
            return false;
        }
        let mut slow = Label::new();
        let mut done = Label::new();
        let mut if_true = Label::new();
        let mut candidate = Self::GetCompareBranchCandidate(this);
        rt::local!(scratch_scope, BaselineAssembler_ScratchRegisterScope);
        BaselineAssembler_ScratchRegisterScope::ctor(scratch_scope, &raw mut (*this).basm_);
        let _scratch_scope = rt::guard(scratch_scope);
        let mut lhs = BaselineAssembler_ScratchRegisterScope::AcquireScratch(scratch_scope);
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
        if candidate.__Cr_to_bool_const_b2e93() {
            BaselineCompiler_TryEmitInlineSmiCompare_19_668_657_Lambda::baseline_call_Label_ptr_Distance_const_cf455::<
                { kLessThanEqual },
            >(&raw const jump_if_true, &raw mut if_true, Label::kNear);
            BaselineAssembler::LoadRoot(
                &raw mut (*this).basm_,
                kInterpreterAccumulatorRegister,
                root_index::kFalseValue,
            );
            BaselineAssembler::Jump(
                &raw mut (*this).basm_,
                Self::EnsureLabel(
                    this,
                    (*__Cr_optional_15d95::<BaselineCompiler_CompareBranchCandidate>::__Cr_op_arrow_020a9(
                        &raw mut candidate,
                    ))
                    .false_offset,
                    StrongAlias::<MarkAsIndirectJumpTargetTag, bool>::base_new_T_68e01(false),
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
                    (*__Cr_optional_15d95::<BaselineCompiler_CompareBranchCandidate>::__Cr_op_arrow_020a9(
                        &raw mut candidate,
                    ))
                    .true_offset,
                    StrongAlias::<MarkAsIndirectJumpTargetTag, bool>::base_new_T_68e01(false),
                ),
                Label::kFar,
            );
        } else {
            {
                rt::temp!(t_1, __Cr_function_fn_be4d5);
                __Cr_function_fn_be4d5::__Cr_ctor_Lambda_void_Lambda_647_79502(t_1.p(), jump_if_true);
                Self::SelectBooleanConstant(this, kInterpreterAccumulatorRegister, t_1.live());
            }
            BaselineAssembler::Jump(&raw mut (*this).basm_, &raw mut done, Label::kFar);
        }
        BaselineAssembler::Bind(&raw mut (*this).basm_, &raw mut slow);
        if (*this).allow_sparkplug_plus_ {
            Self::baseline_CallBuiltin_Register_Register_i32_743_298db::<668>(
                this,
                Self::RegisterOperand(this, 0),
                kInterpreterAccumulatorRegister,
                feedback_index_offset,
            );
        } else {
            Self::baseline_CallBuiltin_Register_Register_i32_743_298db::<657>(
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
        if feedback_type != CompareOperationFeedback::kSignedSmall {
            return false;
        }
        let mut slow = Label::new();
        let mut done = Label::new();
        let mut if_true = Label::new();
        let mut candidate = Self::GetCompareBranchCandidate(this);
        rt::local!(scratch_scope, BaselineAssembler_ScratchRegisterScope);
        BaselineAssembler_ScratchRegisterScope::ctor(scratch_scope, &raw mut (*this).basm_);
        let _scratch_scope = rt::guard(scratch_scope);
        let mut lhs = BaselineAssembler_ScratchRegisterScope::AcquireScratch(scratch_scope);
        BaselineAssembler::baseline_Move_Register_Register_46cee(
            &raw mut (*this).basm_,
            lhs,
            Self::RegisterOperand(this, 0),
        );
        // Equal Smis have identical tagged values, so check lhs first and let a
        // tagged-equal hit return true without checking rhs. Only the not-equal
        // edge needs to verify rhs before returning false.
        BaselineAssembler::JumpIfNotSmi(&raw mut (*this).basm_, lhs, &raw mut slow, Label::kNear);
        let jump_if_true = BaselineCompiler_TryEmitInlineSmiCompare_17_652_645_Lambda {
            this_: this,
            lhs: &raw mut lhs,
            slow: &raw mut slow,
        };
        if candidate.__Cr_to_bool_const_b2e93() {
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
                    (*__Cr_optional_15d95::<BaselineCompiler_CompareBranchCandidate>::__Cr_op_arrow_020a9(
                        &raw mut candidate,
                    ))
                    .false_offset,
                    StrongAlias::<MarkAsIndirectJumpTargetTag, bool>::base_new_T_68e01(false),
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
                    (*__Cr_optional_15d95::<BaselineCompiler_CompareBranchCandidate>::__Cr_op_arrow_020a9(
                        &raw mut candidate,
                    ))
                    .true_offset,
                    StrongAlias::<MarkAsIndirectJumpTargetTag, bool>::base_new_T_68e01(false),
                ),
                Label::kFar,
            );
        } else {
            {
                rt::temp!(t_1, __Cr_function_fn_be4d5);
                __Cr_function_fn_be4d5::__Cr_ctor_Lambda_void_Lambda_647_2a47a(t_1.p(), jump_if_true);
                Self::SelectBooleanConstant(this, kInterpreterAccumulatorRegister, t_1.live());
            }
            BaselineAssembler::Jump(&raw mut (*this).basm_, &raw mut done, Label::kFar);
        }
        BaselineAssembler::Bind(&raw mut (*this).basm_, &raw mut slow);
        if (*this).allow_sparkplug_plus_ {
            Self::baseline_CallBuiltin_Register_Register_i32_743_298db::<652>(
                this,
                Self::RegisterOperand(this, 0),
                kInterpreterAccumulatorRegister,
                feedback_index_offset,
            );
        } else {
            Self::baseline_CallBuiltin_Register_Register_i32_743_298db::<645>(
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
pub struct baseline_BaselineCompiler_TryEmitInlineSmiCompare_Lambda_2095_d2ef3<
    const kOperation: u8,
    const kSmiBuiltin: i32,
    const kGenericBuiltin: i32,
> {
    pub this_: *mut BaselineCompiler,
    pub lhs: *mut crate::src::codegen::x64::register_x64::Register,
    pub slow: *mut Label,
}

pub type BaselineCompiler_TryEmitInlineSmiCompare_16_642_636_Lambda =
    baseline_BaselineCompiler_TryEmitInlineSmiCompare_Lambda_2095_d2ef3<16, 642, 636>;

pub type BaselineCompiler_TryEmitInlineSmiCompare_17_652_645_Lambda =
    baseline_BaselineCompiler_TryEmitInlineSmiCompare_Lambda_2095_d2ef3<17, 652, 645>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct baseline_BaselineCompiler_TryEmitInlineSmiCompare_Lambda_2095_9d7d3<
    const kOperation: u8,
    const kSmiBuiltin: i32,
    const kGenericBuiltin: i32,
> {
    pub this_: *mut BaselineCompiler,
    pub lhs: *mut crate::src::codegen::x64::register_x64::Register,
}

pub type BaselineCompiler_TryEmitInlineSmiCompare_19_668_657_Lambda =
    baseline_BaselineCompiler_TryEmitInlineSmiCompare_Lambda_2095_9d7d3<19, 668, 657>;

pub type BaselineCompiler_TryEmitInlineSmiCompare_18_660_655_Lambda =
    baseline_BaselineCompiler_TryEmitInlineSmiCompare_Lambda_2095_9d7d3<18, 660, 655>;

pub type BaselineCompiler_TryEmitInlineSmiCompare_21_672_658_Lambda =
    baseline_BaselineCompiler_TryEmitInlineSmiCompare_Lambda_2095_9d7d3<21, 672, 658>;

pub type BaselineCompiler_TryEmitInlineSmiCompare_20_664_656_Lambda =
    baseline_BaselineCompiler_TryEmitInlineSmiCompare_Lambda_2095_9d7d3<20, 664, 656>;

impl<const kOperation: u8, const kSmiBuiltin: i32, const kGenericBuiltin: i32>
    baseline_BaselineCompiler_TryEmitInlineSmiCompare_Lambda_2095_d2ef3<kOperation, kSmiBuiltin, kGenericBuiltin>
{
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
        // Neither path writes the boolean result before this check, so the
        // accumulator still holds the rhs on the path to `slow`.
        BaselineAssembler::JumpIfNotSmi(
            &raw mut (*(*this).this_).basm_,
            kInterpreterAccumulatorRegister,
            (*this).slow,
            Label::kNear,
        );
    }
}

impl<const kOperation: u8, const kSmiBuiltin: i32, const kGenericBuiltin: i32>
    baseline_BaselineCompiler_TryEmitInlineSmiCompare_Lambda_2095_9d7d3<kOperation, kSmiBuiltin, kGenericBuiltin>
{
    #[inline]
    pub unsafe fn baseline_call_Label_ptr_Distance_const_cf455<const N: i32>(
        this: *const Self,
        true_target: *mut Label,
        distance: Label_Distance,
    ) {
        BaselineAssembler::JumpIfTagged_Condition_Register_Register_Label_ptr_Distance(
            &raw mut (*(*this).this_).basm_,
            N,
            *(*this).lhs,
            kInterpreterAccumulatorRegister,
            true_target,
            distance,
        );
    }

    #[inline]
    pub unsafe fn baseline_call_Label_ptr_Distance_const_58df3<const N: i32>(
        this: *const Self,
        true_target: *mut Label,
        distance: Label_Distance,
    ) {
        BaselineAssembler::JumpIfTagged_Condition_Register_Register_Label_ptr_Distance(
            &raw mut (*(*this).this_).basm_,
            N,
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
                    Self::baseline_CallBuiltin_Register_Register_i32_743_298db::<643>(
                        this,
                        Self::RegisterOperand(this, 0),
                        kInterpreterAccumulatorRegister,
                        feedback_index_offset,
                    );
                }
                CompareOperationFeedback::kSignedSmall => {
                    Self::baseline_CallBuiltin_Register_Register_i32_743_298db::<642>(
                        this,
                        Self::RegisterOperand(this, 0),
                        kInterpreterAccumulatorRegister,
                        feedback_index_offset,
                    );
                }
                CompareOperationFeedback::kNumber => {
                    Self::baseline_CallBuiltin_Register_Register_i32_743_298db::<638>(
                        this,
                        Self::RegisterOperand(this, 0),
                        kInterpreterAccumulatorRegister,
                        feedback_index_offset,
                    );
                }
                CompareOperationFeedback::kInternalizedString => {
                    Self::baseline_CallBuiltin_Register_Register_i32_743_298db::<640>(
                        this,
                        Self::RegisterOperand(this, 0),
                        kInterpreterAccumulatorRegister,
                        feedback_index_offset,
                    );
                }
                CompareOperationFeedback::kString => {
                    Self::baseline_CallBuiltin_Register_Register_i32_743_298db::<639>(
                        this,
                        Self::RegisterOperand(this, 0),
                        kInterpreterAccumulatorRegister,
                        feedback_index_offset,
                    );
                }
                CompareOperationFeedback::kReceiver => {
                    Self::baseline_CallBuiltin_Register_Register_i32_743_298db::<641>(
                        this,
                        Self::RegisterOperand(this, 0),
                        kInterpreterAccumulatorRegister,
                        feedback_index_offset,
                    );
                }
                CompareOperationFeedback::kAny => {
                    Self::baseline_CallBuiltin_Register_Register_i32_743_298db::<637>(
                        this,
                        Self::RegisterOperand(this, 0),
                        kInterpreterAccumulatorRegister,
                        feedback_index_offset,
                    );
                }
                _ => {
                    Self::baseline_CallBuiltin_Register_Register_i32_743_298db::<636>(
                        this,
                        Self::RegisterOperand(this, 0),
                        kInterpreterAccumulatorRegister,
                        feedback_index_offset,
                    );
                }
            }
        } else {
            Self::baseline_CallBuiltin_Register_Register_i32_743_298db::<636>(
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
                    Self::baseline_CallBuiltin_Register_Register_i32_743_298db::<653>(
                        this,
                        Self::RegisterOperand(this, 0),
                        kInterpreterAccumulatorRegister,
                        feedback_index_offset,
                    );
                }
                CompareOperationFeedback::kSignedSmall => {
                    Self::baseline_CallBuiltin_Register_Register_i32_743_298db::<652>(
                        this,
                        Self::RegisterOperand(this, 0),
                        kInterpreterAccumulatorRegister,
                        feedback_index_offset,
                    );
                }
                CompareOperationFeedback::kNumber => {
                    Self::baseline_CallBuiltin_Register_Register_i32_743_298db::<648>(
                        this,
                        Self::RegisterOperand(this, 0),
                        kInterpreterAccumulatorRegister,
                        feedback_index_offset,
                    );
                }
                CompareOperationFeedback::kInternalizedString => {
                    Self::baseline_CallBuiltin_Register_Register_i32_743_298db::<651>(
                        this,
                        Self::RegisterOperand(this, 0),
                        kInterpreterAccumulatorRegister,
                        feedback_index_offset,
                    );
                }
                CompareOperationFeedback::kString => {
                    Self::baseline_CallBuiltin_Register_Register_i32_743_298db::<650>(
                        this,
                        Self::RegisterOperand(this, 0),
                        kInterpreterAccumulatorRegister,
                        feedback_index_offset,
                    );
                }
                CompareOperationFeedback::kReceiver => {
                    Self::baseline_CallBuiltin_Register_Register_i32_743_298db::<649>(
                        this,
                        Self::RegisterOperand(this, 0),
                        kInterpreterAccumulatorRegister,
                        feedback_index_offset,
                    );
                }
                CompareOperationFeedback::kAny => {
                    Self::baseline_CallBuiltin_Register_Register_i32_743_298db::<646>(
                        this,
                        Self::RegisterOperand(this, 0),
                        kInterpreterAccumulatorRegister,
                        feedback_index_offset,
                    );
                }
                CompareOperationFeedback::kSymbol => {
                    Self::baseline_CallBuiltin_Register_Register_i32_743_298db::<647>(
                        this,
                        Self::RegisterOperand(this, 0),
                        kInterpreterAccumulatorRegister,
                        feedback_index_offset,
                    );
                }
                _ => {
                    Self::baseline_CallBuiltin_Register_Register_i32_743_298db::<645>(
                        this,
                        Self::RegisterOperand(this, 0),
                        kInterpreterAccumulatorRegister,
                        feedback_index_offset,
                    );
                }
            }
        } else {
            Self::baseline_CallBuiltin_Register_Register_i32_743_298db::<645>(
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
                    Self::baseline_CallBuiltin_Register_Register_i32_743_298db::<661>(
                        this,
                        Self::RegisterOperand(this, 0),
                        kInterpreterAccumulatorRegister,
                        feedback_index_offset,
                    );
                }
                CompareOperationFeedback::kSignedSmall => {
                    Self::baseline_CallBuiltin_Register_Register_i32_743_298db::<660>(
                        this,
                        Self::RegisterOperand(this, 0),
                        kInterpreterAccumulatorRegister,
                        feedback_index_offset,
                    );
                }
                CompareOperationFeedback::kNumber => {
                    Self::baseline_CallBuiltin_Register_Register_i32_743_298db::<659>(
                        this,
                        Self::RegisterOperand(this, 0),
                        kInterpreterAccumulatorRegister,
                        feedback_index_offset,
                    );
                }
                _ => {
                    Self::baseline_CallBuiltin_Register_Register_i32_743_298db::<655>(
                        this,
                        Self::RegisterOperand(this, 0),
                        kInterpreterAccumulatorRegister,
                        feedback_index_offset,
                    );
                }
            }
        } else {
            Self::baseline_CallBuiltin_Register_Register_i32_743_298db::<655>(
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
                    Self::baseline_CallBuiltin_Register_Register_i32_743_298db::<665>(
                        this,
                        Self::RegisterOperand(this, 0),
                        kInterpreterAccumulatorRegister,
                        feedback_index_offset,
                    );
                }
                CompareOperationFeedback::kSignedSmall => {
                    Self::baseline_CallBuiltin_Register_Register_i32_743_298db::<664>(
                        this,
                        Self::RegisterOperand(this, 0),
                        kInterpreterAccumulatorRegister,
                        feedback_index_offset,
                    );
                }
                CompareOperationFeedback::kNumber => {
                    Self::baseline_CallBuiltin_Register_Register_i32_743_298db::<663>(
                        this,
                        Self::RegisterOperand(this, 0),
                        kInterpreterAccumulatorRegister,
                        feedback_index_offset,
                    );
                }
                _ => {
                    Self::baseline_CallBuiltin_Register_Register_i32_743_298db::<656>(
                        this,
                        Self::RegisterOperand(this, 0),
                        kInterpreterAccumulatorRegister,
                        feedback_index_offset,
                    );
                }
            }
        } else {
            Self::baseline_CallBuiltin_Register_Register_i32_743_298db::<656>(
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
                    Self::baseline_CallBuiltin_Register_Register_i32_743_298db::<669>(
                        this,
                        Self::RegisterOperand(this, 0),
                        kInterpreterAccumulatorRegister,
                        feedback_index_offset,
                    );
                }
                CompareOperationFeedback::kSignedSmall => {
                    Self::baseline_CallBuiltin_Register_Register_i32_743_298db::<668>(
                        this,
                        Self::RegisterOperand(this, 0),
                        kInterpreterAccumulatorRegister,
                        feedback_index_offset,
                    );
                }
                CompareOperationFeedback::kNumber => {
                    Self::baseline_CallBuiltin_Register_Register_i32_743_298db::<667>(
                        this,
                        Self::RegisterOperand(this, 0),
                        kInterpreterAccumulatorRegister,
                        feedback_index_offset,
                    );
                }
                _ => {
                    Self::baseline_CallBuiltin_Register_Register_i32_743_298db::<657>(
                        this,
                        Self::RegisterOperand(this, 0),
                        kInterpreterAccumulatorRegister,
                        feedback_index_offset,
                    );
                }
            }
        } else {
            Self::baseline_CallBuiltin_Register_Register_i32_743_298db::<657>(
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
                    Self::baseline_CallBuiltin_Register_Register_i32_743_298db::<673>(
                        this,
                        Self::RegisterOperand(this, 0),
                        kInterpreterAccumulatorRegister,
                        feedback_index_offset,
                    );
                }
                CompareOperationFeedback::kSignedSmall => {
                    Self::baseline_CallBuiltin_Register_Register_i32_743_298db::<672>(
                        this,
                        Self::RegisterOperand(this, 0),
                        kInterpreterAccumulatorRegister,
                        feedback_index_offset,
                    );
                }
                CompareOperationFeedback::kNumber => {
                    Self::baseline_CallBuiltin_Register_Register_i32_743_298db::<671>(
                        this,
                        Self::RegisterOperand(this, 0),
                        kInterpreterAccumulatorRegister,
                        feedback_index_offset,
                    );
                }
                _ => {
                    Self::baseline_CallBuiltin_Register_Register_i32_743_298db::<658>(
                        this,
                        Self::RegisterOperand(this, 0),
                        kInterpreterAccumulatorRegister,
                        feedback_index_offset,
                    );
                }
            }
        } else {
            Self::baseline_CallBuiltin_Register_Register_i32_743_298db::<658>(
                this,
                Self::RegisterOperand(this, 0),
                kInterpreterAccumulatorRegister,
                feedback_index_offset,
            );
        }
    }

    pub unsafe fn VisitTestReferenceEqual(this: *mut Self) {
        {
            rt::temp!(t_1, __Cr_function_fn_be4d5);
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
        let callable =
            StaticCallInterfaceDescriptor::<Compare_BaselineDescriptor>::internal_GetRegisterParameter_i32_78065(
                Compare_BaselineDescriptor::kRight,
            );
        BaselineAssembler::baseline_Move_Register_Register_d40a7(
            &raw mut (*this).basm_,
            callable,
            kInterpreterAccumulatorRegister,
        );
        Self::CallBuiltin_732_Register_Register_u32(
            this,
            /* object */ Self::RegisterOperand(this, 0),
            /* callable */ callable,
            Self::FeedbackSlot(this, 1),
        ); // slot
    }

    pub unsafe fn VisitTestIn(this: *mut Self) {
        Self::CallBuiltin_517_Register_4219(
            this,
            /* object */ kInterpreterAccumulatorRegister,
            /* name */ Self::RegisterOperand(this, 0),
            Self::FeedbackSlotAsTagged(this, 1),
        ); // slot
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
        let map_bit_field = kInterpreterAccumulatorRegister;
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
            BitField_bool_1_1_u8::base_kMask_66d35 as i32,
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
            rt::temp!(t_1, __Cr_function_fn_be4d5);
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
            rt::temp!(t_1, __Cr_function_fn_be4d5);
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
        rt::local!(scratch_scope, BaselineAssembler_ScratchRegisterScope);
        BaselineAssembler_ScratchRegisterScope::ctor(scratch_scope, &raw mut (*this).basm_);
        let _scratch_scope = rt::guard(scratch_scope);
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
                    instance_types::HEAP_NUMBER_TYPE,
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
                const {
                    assert!(
                        instance_types::INTERNALIZED_TWO_BYTE_STRING_TYPE as i32 == instance_types::FIRST_TYPE as i32
                    )
                };
                BaselineAssembler::JumpIfObjectType(
                    &raw mut (*this).basm_,
                    kGreaterThanEqual,
                    kInterpreterAccumulatorRegister,
                    instance_types::FIRST_NONSTRING_TYPE,
                    BaselineAssembler_ScratchRegisterScope::AcquireScratch(scratch_scope),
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
                    instance_types::SYMBOL_TYPE,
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
                    instance_types::BIGINT_TYPE,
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
                // null is undetectable, so test it explicitly, and return false.
                BaselineAssembler::JumpIfRoot(
                    &raw mut (*this).basm_,
                    kInterpreterAccumulatorRegister,
                    root_index::kNullValue,
                    &raw mut is_null,
                    Label::kNear,
                );
                // All other undetectable maps are typeof undefined.
                let map_bit_field = kInterpreterAccumulatorRegister;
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
                    BitField_bool_1_1_u8::base_kMask_66d35 as i32,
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
                let map_bit_field = kInterpreterAccumulatorRegister;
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
                    BitField_bool_0_1_u8::base_kMask_b9260 as i32,
                    kZero,
                    &raw mut not_callable,
                    Label::kNear,
                );
                BaselineAssembler::TestAndBranch(
                    &raw mut (*this).basm_,
                    map_bit_field,
                    BitField_bool_1_1_u8::base_kMask_66d35 as i32,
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
                // If the object is null, return true.
                BaselineAssembler::JumpIfRoot(
                    &raw mut (*this).basm_,
                    kInterpreterAccumulatorRegister,
                    root_index::kNullValue,
                    &raw mut is_null,
                    Label::kNear,
                );
                // If the object's instance type isn't within the range, return false.
                const { assert!(instance_types::LAST_JS_RECEIVER_TYPE as i32 == instance_types::LAST_TYPE as i32) };
                let map = BaselineAssembler_ScratchRegisterScope::AcquireScratch(scratch_scope);
                BaselineAssembler::JumpIfObjectType(
                    &raw mut (*this).basm_,
                    kLessThan,
                    kInterpreterAccumulatorRegister,
                    instance_types::FIRST_JS_RECEIVER_TYPE,
                    map,
                    &raw mut bad_instance_type,
                    Label::kNear,
                );
                // If the map is undetectable or callable, return false.
                let map_bit_field = kInterpreterAccumulatorRegister;
                BaselineAssembler::LoadWord8Field(
                    &raw mut (*this).basm_,
                    map_bit_field,
                    map,
                    offset_of!(Map, bit_field_) as i32,
                );
                BaselineAssembler::TestAndBranch(
                    &raw mut (*this).basm_,
                    map_bit_field,
                    BitField_bool_1_1_u8::base_kMask_66d35 as i32 | BitField_bool_0_1_u8::base_kMask_b9260 as i32,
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
        Self::baseline_CallBuiltin_Register_743_98e3d::<ToNameDescriptor, 1088, { kNoContext }>(
            this,
            kInterpreterAccumulatorRegister,
        );
    }

    pub unsafe fn VisitToNumber(this: *mut Self) {
        Self::CallBuiltin_Register_u32_743::<
            TypeConversion_BaselineDescriptor,
            142,
            { TypeConversion_BaselineDescriptor::kNoContext },
        >(this, kInterpreterAccumulatorRegister, Self::FeedbackSlot(this, 0));
    }

    pub unsafe fn VisitToNumeric(this: *mut Self) {
        Self::CallBuiltin_Register_u32_743::<
            TypeConversion_BaselineDescriptor,
            143,
            { TypeConversion_BaselineDescriptor::kNoContext },
        >(this, kInterpreterAccumulatorRegister, Self::FeedbackSlot(this, 0));
    }

    pub unsafe fn VisitToObject(this: *mut Self) {
        rt::local!(save_accumulator, SaveAccumulatorScope);
        SaveAccumulatorScope::ctor(save_accumulator, this, &raw mut (*this).basm_);
        let _save_accumulator = rt::guard(save_accumulator);
        Self::baseline_CallBuiltin_Register_743_98e3d::<ToObjectDescriptor, 1089, { kNoContext }>(
            this,
            kInterpreterAccumulatorRegister,
        );
        Self::StoreRegister(this, 0, kInterpreterAccumulatorRegister);
    }

    pub unsafe fn VisitToString(this: *mut Self) {
        Self::baseline_CallBuiltin_Register_743_98e3d::<ToStringDescriptor, 1051, { kNoContext }>(
            this,
            kInterpreterAccumulatorRegister,
        );
    }

    pub unsafe fn VisitToBoolean(this: *mut Self) {
        Self::baseline_CallBuiltin_Register_743_98e3d::<ToBooleanDescriptor, 1085, { ToBooleanDescriptor::kNoContext }>(
            this,
            kInterpreterAccumulatorRegister,
        );
    }

    pub unsafe fn VisitCreateRegExpLiteral(this: *mut Self) {
        Self::CallBuiltin_Operand_Tagged_TaggedIndex_Handle_HeapObject_Ta::<
            CreateRegExpLiteralDescriptor,
            1069,
            { kNoContext },
        >(
            this,
            /* feedback vector */ Self::FeedbackVector(this),
            /* slot */ Self::FeedbackSlotAsTagged(this, 1),
            /* pattern */ Self::Constant::<HeapObject>(this, 0),
            Self::Flag16AsSmi(this, 2),
        ); // flags
    }

    pub unsafe fn VisitCreateArrayLiteral(this: *mut Self) {
        let flags = Self::Flag8(this, 2);
        let flags_raw = BitField_i32_0_5_u8::base_decode_u8_e2b2f::<
            { BitField_i32_0_5_u8::base_kMask_37cc6 },
            { base_kShift_185f4 },
        >(flags as u8);
        if (flags & BitField_bool_5_1_u8::base_kMask_a00a7 as u32) != 0 {
            Self::CallBuiltin_Operand_Tagged_TaggedIndex_Handle_HeapObject_Ta::<
                CreateShallowArrayLiteralDescriptor,
                1070,
                { kNoContext },
            >(
                this,
                /* feedback vector */ Self::FeedbackVector(this),
                /* slot */ Self::FeedbackSlotAsTagged(this, 1),
                /* constant elements */ Self::Constant::<HeapObject>(this, 0),
                Smi::FromInt(flags_raw),
            ); // flags
        } else {
            Self::CallBuiltin_Operand_Tagged_TaggedIndex_Handle_HeapObject_Ta::<
                CreateArrayFromSlowBoilerplateDescriptor,
                255,
                { CreateArrayFromSlowBoilerplateDescriptor::kNoContext },
            >(
                this,
                /* feedback vector */ Self::FeedbackVector(this),
                /* slot */ Self::FeedbackSlotAsTagged(this, 1),
                /* constant elements */ Self::Constant::<HeapObject>(this, 0),
                Smi::FromInt(flags_raw),
            ); // flags
        }
    }

    pub unsafe fn VisitCreateArrayFromIterable(this: *mut Self) {
        Self::baseline_CallBuiltin_Register_743_98e3d::<
            IterableToListWithSymbolLookupDescriptor,
            525,
            { IterableToListWithSymbolLookupDescriptor::kNoContext },
        >(this, kInterpreterAccumulatorRegister); // iterable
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
        let flags_raw = BitField_i32_0_5_u8::base_decode_u8_e2b2f::<
            { BitField_i32_0_5_u8::base_kMask_37cc6 },
            { base_kShift_185f4 },
        >(flags as u8);
        if (flags & BitField_bool_5_1_u8::base_kMask_a00a7 as u32) != 0 {
            Self::CallBuiltin_Operand_Tagged_TaggedIndex_Handle_ObjectBoilerp::<
                CreateShallowObjectLiteralDescriptor,
                1072,
                { kNoContext },
            >(
                this,
                /* feedback vector */ Self::FeedbackVector(this),
                /* slot */ Self::FeedbackSlotAsTagged(this, 1),
                /* boilerplate */ Self::Constant::<ObjectBoilerplateDescription>(this, 0),
                Smi::FromInt(flags_raw),
            ); // flags
        } else {
            Self::CallBuiltin_Operand_Tagged_TaggedIndex_Handle_ObjectBoilerp::<
                CreateObjectFromSlowBoilerplateDescriptor,
                256,
                { CreateObjectFromSlowBoilerplateDescriptor::kNoContext },
            >(
                this,
                /* feedback vector */ Self::FeedbackVector(this),
                /* slot */ Self::FeedbackSlotAsTagged(this, 1),
                /* boilerplate */ Self::Constant::<ObjectBoilerplateDescription>(this, 0),
                Smi::FromInt(flags_raw),
            ); // flags
        }
    }

    pub unsafe fn VisitCreateEmptyObjectLiteral(this: *mut Self) {
        Self::CallBuiltin::<CreateEmptyLiteralObjectDescriptor, 1074, { kNoContext }>(this);
    }

    pub unsafe fn VisitCloneObject(this: *mut Self) {
        let flags = Self::Flag8(this, 1);
        let raw_flags = BitField_i32_0_5_u8::base_decode_u8_e2b2f::<
            { BitField_i32_0_5_u8::base_kMask_37cc6 },
            { base_kShift_185f4 },
        >(flags as u8);
        Self::CallBuiltin_514_Register_5a06(
            this,
            /* source */ Self::RegisterOperand(this, 0),
            /* flags */ Smi::FromInt(raw_flags),
            Self::FeedbackSlotAsTagged(this, 2),
        ); // slot
    }

    pub unsafe fn VisitGetTemplateObject(this: *mut Self) {
        rt::local!(scratch_scope, BaselineAssembler_ScratchRegisterScope);
        BaselineAssembler_ScratchRegisterScope::ctor(scratch_scope, &raw mut (*this).basm_);
        let _scratch_scope = rt::guard(scratch_scope);
        Self::CallBuiltin_1128_87a7(
            this,
            /* shared function info */ (*this).shared_function_info_,
            /* description */ Self::Constant::<HeapObject>(this, 0),
            /* slot */ Self::FeedbackSlot(this, 1),
            Self::FeedbackVector(this),
        ); // feedback_vector
    }

    pub unsafe fn VisitCreateClosure(this: *mut Self) {
        let feedback_cell =
            StaticCallInterfaceDescriptor::<FastNewClosureBaselineDescriptor>::internal_GetRegisterParameter_i32_ac0f9(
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
        if BitField_bool_0_1_u8::base_decode_u8_9a98b::<{ BitField_bool_0_1_u8::base_kMask_b9260 }>(flags as u8) {
            Self::CallBuiltin_1065_3605(this, Self::Constant::<SharedFunctionInfo>(this, 0), feedback_cell);
        } else {
            Self::CallRuntime_FunctionId_T_Register_770::<SharedFunctionInfo>(
                this,
                Runtime::kNewClosure,
                Self::Constant::<SharedFunctionInfo>(this, 0),
                feedback_cell,
            );
        }
    }

    pub unsafe fn VisitCreateBlockContext(this: *mut Self) {
        Self::CallRuntime_FunctionId_T_770::<ScopeInfo>(
            this,
            Runtime::kPushBlockContext,
            Self::Constant::<ScopeInfo>(this, 0),
        );
    }

    pub unsafe fn VisitCreateCatchContext(this: *mut Self) {
        Self::CallRuntime_Register_Handle_ScopeInfo(
            this,
            Runtime::kPushCatchContext,
            /* exception */ Self::RegisterOperand(this, 0),
            Self::Constant::<ScopeInfo>(this, 1),
        );
    }

    pub unsafe fn VisitCreateFunctionContext(this: *mut Self) {
        let info = Self::Constant::<ScopeInfo>(this, 0);
        let slot_count = Self::Uint(this, 1);
        Self::CallBuiltin_Handle_ScopeInfo::<FastNewFunctionContextFunctionDescriptor, 1067>(this, info, slot_count);
    }

    pub unsafe fn VisitCreateFunctionContextWithCells(this: *mut Self) {
        let info = Self::Constant::<ScopeInfo>(this, 0);
        let slot_count = Self::Uint(this, 1);
        Self::CallBuiltin_Handle_ScopeInfo::<FastNewFunctionContextFunctionWithCellsDescriptor, 1068>(
            this, info, slot_count,
        );
    }

    pub unsafe fn VisitCreateEvalContext(this: *mut Self) {
        let info = Self::Constant::<ScopeInfo>(this, 0);
        let slot_count = Self::Uint(this, 1);
        if slot_count < ConstructorBuiltins::MaximumFunctionContextSlots() as u32 {
            Self::CallBuiltin_Handle_ScopeInfo::<FastNewFunctionContextEvalDescriptor, 1066>(this, info, slot_count);
        } else {
            Self::CallRuntime_FunctionId_T_770::<ScopeInfo>(
                this,
                Runtime::kNewFunctionContext,
                Self::Constant::<ScopeInfo>(this, 0),
            );
        }
    }

    pub unsafe fn VisitCreateWithContext(this: *mut Self) {
        Self::CallRuntime_Register_Handle_ScopeInfo(
            this,
            Runtime::kPushWithContext,
            /* object */ Self::RegisterOperand(this, 0),
            Self::Constant::<ScopeInfo>(this, 1),
        );
    }

    pub unsafe fn VisitCreateMappedArguments(this: *mut Self) {
        if SharedFunctionInfo::has_duplicate_parameters(
            (*this).shared_function_info_.internal_op_arrow_const_e867b().op_arrow(),
        ) {
            Self::CallRuntime_Operand(
                this,
                Runtime::kNewSloppyArguments,
                BaselineAssembler::FunctionOperand(&raw mut (*this).basm_),
            );
        } else {
            Self::CallBuiltin_Operand_743::<FastNewSloppyArgumentsDescriptor, 1415>(
                this,
                BaselineAssembler::FunctionOperand(&raw mut (*this).basm_),
            );
        }
    }

    pub unsafe fn VisitCreateUnmappedArguments(this: *mut Self) {
        Self::CallBuiltin_Operand_743::<FastNewStrictArgumentsDescriptor, 1416>(
            this,
            BaselineAssembler::FunctionOperand(&raw mut (*this).basm_),
        );
    }

    pub unsafe fn VisitCreateRestParameter(this: *mut Self) {
        Self::CallBuiltin_Operand_743::<FastNewRestArgumentsDescriptor, 1417>(
            this,
            BaselineAssembler::FunctionOperand(&raw mut (*this).basm_),
        );
    }

    pub unsafe fn VisitJumpLoop(this: *mut Self) {
        let mut osr_armed = Label::new();
        let mut osr_not_armed = Label::new();
        let loop_depth = BytecodeArrayIterator::GetImmediateOperand(Self::iterator(this), 1);
        let feedback_vector: crate::src::codegen::x64::register_x64::Register;
        let osr_state: crate::src::codegen::x64::register_x64::Register;
        {
            rt::local!(temps, BaselineAssembler_ScratchRegisterScope);
            BaselineAssembler_ScratchRegisterScope::ctor(temps, &raw mut (*this).basm_);
            let _temps = rt::guard(temps);
            feedback_vector = BaselineAssembler_ScratchRegisterScope::AcquireScratch(temps);
            osr_state = BaselineAssembler_ScratchRegisterScope::AcquireScratch(temps);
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
        let label = (*this).labels_.offset(BytecodeArrayIterator::GetJumpTargetOffset(Self::iterator(this)) as isize);
        let mut weight = BytecodeArrayIterator::GetRelativeJumpTargetOffset(Self::iterator(this))
            .wrapping_sub(BytecodeArrayIterator::current_bytecode_size_without_prefix(Self::iterator(this)));
        // We can pass in the same label twice since it's a back edge and thus already
        // bound.
        Self::UpdateInterruptBudgetAndJumpToLabel(this, weight, label, label, Self::kEnableStackCheck);
        BaselineAssembler::Bind(&raw mut (*this).basm_, &raw mut osr_armed);
        let maybe_target_code = OnStackReplacementDescriptor::MaybeTargetCodeRegister();
        let mut osr = Label::new();
        {
            rt::local!(temps, BaselineAssembler_ScratchRegisterScope);
            BaselineAssembler_ScratchRegisterScope::ctor(temps, &raw mut (*this).basm_);
            let _temps_2 = rt::guard(temps);
            let scratch0 = BaselineAssembler_ScratchRegisterScope::AcquireScratch(temps);
            let scratch1 = BaselineAssembler_ScratchRegisterScope::AcquireScratch(temps);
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
            BytecodeArray::length((*this).bytecode_.internal_op_arrow_const_e867b().op_arrow()),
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
            Smi::FromInt(
                BytecodeArray::parameter_count((*this).bytecode_.internal_op_arrow_const_e867b().op_arrow()) as i32
            ),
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
        rt::local!(scratch_scope, BaselineAssembler_ScratchRegisterScope);
        BaselineAssembler_ScratchRegisterScope::ctor(scratch_scope, &raw mut (*this).basm_);
        let _scratch_scope = rt::guard(scratch_scope);
        let index = BaselineAssembler_ScratchRegisterScope::AcquireScratch(scratch_scope);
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
        rt::local!(scratch_scope, BaselineAssembler_ScratchRegisterScope);
        BaselineAssembler_ScratchRegisterScope::ctor(scratch_scope, &raw mut (*this).basm_);
        let _scratch_scope = rt::guard(scratch_scope);
        let offsets = BytecodeArrayIterator::GetJumpTableTargetOffsets(Self::iterator(this));
        if JumpTableTargetOffsets::size(&raw const offsets) == 0 {
            return;
        }
        let case_value_base =
            JumpTableTargetOffsets_iterator::op_deref(&mut JumpTableTargetOffsets::begin(&raw const offsets))
                .case_value;
        let mut labels = make_unique_usize::<*mut Label>(JumpTableTargetOffsets::size(&raw const offsets) as usize);
        let _labels = rt::guard(&raw mut labels);
        let mut begin_1 = JumpTableTargetOffsets::begin(&raw const offsets);
        let end_1 = JumpTableTargetOffsets::end(&raw const offsets);
        while JumpTableTargetOffsets_iterator::op_ne(&raw mut begin_1, &raw const end_1) {
            let offset = JumpTableTargetOffsets_iterator::op_deref(&raw mut begin_1);
            *labels.__Cr_op_index_usize_const_49957(offset.case_value.wrapping_sub(case_value_base) as usize) =
                Self::EnsureLabel(
                    this,
                    offset.target_offset,
                    StrongAlias::<MarkAsIndirectJumpTargetTag, bool>::base_new_T_68e01(false),
                );
            JumpTableTargetOffsets_iterator::op_inc(&raw mut begin_1);
        }
        let case_value = BaselineAssembler_ScratchRegisterScope::AcquireScratch(scratch_scope);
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
        Self::baseline_CallBuiltin_Register_743_835f3::<
            ForInEnumerateDescriptor,
            733,
            { ForInEnumerateDescriptor::kNoContext },
        >(this, Self::RegisterOperand(this, 0));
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
        let second = Register::new(first.index().wrapping_add(1));
        let third = Register::new(first.index().wrapping_add(2));
        BaselineAssembler::StoreRegister(&raw mut (*this).basm_, second, kReturnRegister0);
        BaselineAssembler::StoreRegister(&raw mut (*this).basm_, third, kReturnRegister1);
    }

    pub unsafe fn VisitForInNext(this: *mut Self) {
        let mut cache_type = Register::new(Register::kInvalidIndex);
        let mut cache_array = Register::new(Register::kInvalidIndex);
        let mut t_2 = BytecodeArrayIterator::GetRegisterPairOperand(Self::iterator(this), 2);
        __Cr_tuple_Register_ref_Register_ref_bc214::op_assign_Register_Register_0(
            &mut tie_Register_Register(&raw mut cache_type, &raw mut cache_array),
            &raw mut t_2,
        );
        Self::CallBuiltin_1129_u32_68d9(
            this,
            /* vector slot */ Self::FeedbackSlot(this, 3),
            /* object */ Self::RegisterOperand(this, 0),
            /* cache array */ cache_array,
            /* cache type */ cache_type,
            /* index */ Self::RegisterOperand(this, 1),
            Self::FeedbackVector(this),
        ); // feedback vector
    }

    pub unsafe fn VisitForInStep(this: *mut Self) {
        BaselineAssembler::IncrementSmi(
            &raw mut (*this).basm_,
            BaselineAssembler::RegisterFrameOperand(Self::RegisterOperand(this, 0)),
        );
    }

    pub unsafe fn VisitSetPendingMessage(this: *mut Self) {
        rt::local!(scratch_scope, BaselineAssembler_ScratchRegisterScope);
        BaselineAssembler_ScratchRegisterScope::ctor(scratch_scope, &raw mut (*this).basm_);
        let _scratch_scope = rt::guard(scratch_scope);
        let pending_message = BaselineAssembler_ScratchRegisterScope::AcquireScratch(scratch_scope);
        BaselineAssembler::Move_ExternalReference(
            &raw mut (*this).basm_,
            pending_message,
            ExternalReference::address_of_pending_message_LocalIsolate_ptr((*this).local_isolate_),
        );
        let tmp = BaselineAssembler_ScratchRegisterScope::AcquireScratch(scratch_scope);
        BaselineAssembler::baseline_Move_Register_Register_d40a7(
            &raw mut (*this).basm_,
            tmp,
            kInterpreterAccumulatorRegister,
        );
        BaselineAssembler::Move_Register_Operand(&raw mut (*this).basm_, kInterpreterAccumulatorRegister, {
            rt::local!(v_1, Operand);
            Operand::ctor_Register_i32(v_1, pending_message, 0);
            *v_1
        });
        BaselineAssembler::Move_Operand_Register(
            &raw mut (*this).basm_,
            {
                rt::local!(v_2, Operand);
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
        let profiling_weight = BytecodeArrayIterator::current_offset(Self::iterator(this))
            .wrapping_add(BytecodeArrayIterator::current_bytecode_size_without_prefix(Self::iterator(this)));
        let parameter_count =
            BytecodeArray::parameter_count((*this).bytecode_.internal_op_arrow_const_e867b().op_arrow()) as i32;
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
        Self::CallRuntime_FunctionId_T_770::<Name>(
            this,
            Runtime::kThrowAccessedUninitializedVariable,
            Self::Constant::<Name>(this, 0),
        );
        // Unreachable.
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
        // Unreachable.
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
        // Unreachable.
        BaselineAssembler::Trap(&raw mut (*this).basm_);
        BaselineAssembler::Bind(&raw mut (*this).basm_, &raw mut done);
    }

    pub unsafe fn VisitThrowIfNotSuperConstructor(this: *mut Self) {
        let mut done = Label::new();
        rt::local!(scratch_scope, BaselineAssembler_ScratchRegisterScope);
        BaselineAssembler_ScratchRegisterScope::ctor(scratch_scope, &raw mut (*this).basm_);
        let _scratch_scope = rt::guard(scratch_scope);
        let reg = BaselineAssembler_ScratchRegisterScope::AcquireScratch(scratch_scope);
        Self::LoadRegister(this, reg, 0);
        let map_bit_field = BaselineAssembler_ScratchRegisterScope::AcquireScratch(scratch_scope);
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
            BitField_bool_5_1_u8::base_kMask_a00a7 as i32,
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
        rt::local!(scratch_scope, BaselineAssembler_ScratchRegisterScope);
        BaselineAssembler_ScratchRegisterScope::ctor(scratch_scope, &raw mut (*this).basm_);
        let _scratch_scope = rt::guard(scratch_scope);
        let mut fallthrough = Label::new();
        let generator_object = BaselineAssembler_ScratchRegisterScope::AcquireScratch(scratch_scope);
        Self::LoadRegister(this, generator_object, 0);
        BaselineAssembler::JumpIfRoot(
            &raw mut (*this).basm_,
            generator_object,
            root_index::kUndefinedValue,
            &raw mut fallthrough,
            Label::kFar,
        );
        let continuation = BaselineAssembler_ScratchRegisterScope::AcquireScratch(scratch_scope);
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
        let context = BaselineAssembler_ScratchRegisterScope::AcquireScratch(scratch_scope);
        BaselineAssembler::LoadTaggedField(
            &raw mut (*this).basm_,
            context,
            generator_object,
            offset_of!(JSGeneratorObject, context_) as i32,
        );
        BaselineAssembler::StoreContext(&raw mut (*this).basm_, context);
        let offsets = BytecodeArrayIterator::GetJumpTableTargetOffsets(Self::iterator(this));
        if 0 < JumpTableTargetOffsets::size(&raw const offsets) {
            let mut labels = make_unique_usize::<*mut Label>(JumpTableTargetOffsets::size(&raw const offsets) as usize);
            let _labels = rt::guard(&raw mut labels);
            let mut begin_1 = JumpTableTargetOffsets::begin(&raw const offsets);
            let end_1 = JumpTableTargetOffsets::end(&raw const offsets);
            while JumpTableTargetOffsets_iterator::op_ne(&raw mut begin_1, &raw const end_1) {
                let offset = JumpTableTargetOffsets_iterator::op_deref(&raw mut begin_1);
                *labels.__Cr_op_index_usize_const_49957(offset.case_value as usize) = Self::EnsureLabel(
                    this,
                    offset.target_offset,
                    StrongAlias::<MarkAsIndirectJumpTargetTag, bool>::base_new_T_68e01(false),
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
            // We should never fall through this switch.
            // TODO(v8:11429,leszeks): Maybe remove the fallthrough check in the Switch?
            BaselineAssembler::Trap(&raw mut (*this).basm_);
        }
        BaselineAssembler::Bind(&raw mut (*this).basm_, &raw mut fallthrough);
    }

    pub unsafe fn VisitSuspendGenerator(this: *mut Self) {
        rt::local!(scratch_scope, BaselineAssembler_ScratchRegisterScope);
        BaselineAssembler_ScratchRegisterScope::ctor(scratch_scope, &raw mut (*this).basm_);
        let _scratch_scope = rt::guard(scratch_scope);
        let generator_object = BaselineAssembler_ScratchRegisterScope::AcquireScratch(scratch_scope);
        Self::LoadRegister(this, generator_object, 0);
        {
            rt::local!(accumulator_scope, SaveAccumulatorScope);
            SaveAccumulatorScope::ctor(accumulator_scope, this, &raw mut (*this).basm_);
            let _accumulator_scope = rt::guard(accumulator_scope);
            let bytecode_offset =
                BytecodeArray::kHeaderSize.wrapping_add(BytecodeArrayIterator::current_offset(Self::iterator(this)));
            Self::CallBuiltin_416_Register_i32_i32_i32(
                this,
                generator_object,
                /* suspend_id */ Self::Uint(this, 3) as i32,
                bytecode_offset,
                Self::RegisterCount(this, 2) as i32,
            ); // register_count
        }
        let parameter_count =
            BytecodeArray::parameter_count((*this).bytecode_.internal_op_arrow_const_e867b().op_arrow()) as i32;
        Self::TailCallBuiltin_100_i32_i32(this, parameter_count, 0);
    }

    pub unsafe fn VisitResumeGenerator(this: *mut Self) {
        rt::local!(scratch_scope, BaselineAssembler_ScratchRegisterScope);
        BaselineAssembler_ScratchRegisterScope::ctor(scratch_scope, &raw mut (*this).basm_);
        let _scratch_scope = rt::guard(scratch_scope);
        let generator_object = BaselineAssembler_ScratchRegisterScope::AcquireScratch(scratch_scope);
        Self::LoadRegister(this, generator_object, 0);
        Self::CallBuiltin_Register_i32_743::<
            ResumeGeneratorBaselineDescriptor,
            417,
            { ResumeGeneratorBaselineDescriptor::kNoContext },
        >(this, generator_object, Self::RegisterCount(this, 2) as i32); // register_count
    }

    pub unsafe fn VisitForOfNext(this: *mut Self) {
        rt::local!(scratch_scope, BaselineAssembler_ScratchRegisterScope);
        BaselineAssembler_ScratchRegisterScope::ctor(scratch_scope, &raw mut (*this).basm_);
        let _scratch_scope = rt::guard(scratch_scope);
        let object = BaselineAssembler_ScratchRegisterScope::AcquireScratch(scratch_scope);
        let next = BaselineAssembler_ScratchRegisterScope::AcquireScratch(scratch_scope);
        BaselineAssembler::LoadRegister(&raw mut (*this).basm_, object, Self::RegisterOperand(this, 0));
        BaselineAssembler::LoadRegister(&raw mut (*this).basm_, next, Self::RegisterOperand(this, 1));
        Self::CallBuiltin_Register_Register_Tagged_Smi_743::<ForOfNextBaselineDescriptor, 1135, { kNoContext }>(
            this,
            /* object */ object,
            /* next */ next,
            Self::FeedbackSlotAsSmi(this, 2),
        ); // call_slot
    }

    pub unsafe fn VisitGetIterator(this: *mut Self) {
        Self::CallBuiltin_1132_Register_b8bf(
            this,
            /* receiver */ Self::RegisterOperand(this, 0),
            /* load_slot */ Self::FeedbackSlotAsTagged(this, 1),
            Self::FeedbackSlotAsTagged(this, 2),
        ); // call_slot
    }

    pub unsafe fn VisitArrayDestructure(this: *mut Self) {
        let first_reg = Self::RegisterOperand(this, 0);
        let count = Self::RegisterCount(this, 1);
        let first_reg_addr =
            StaticCallInterfaceDescriptor::<ArrayDestructureDescriptor>::internal_GetRegisterParameter_i32_ac0f9(2);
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
        rt::local!(accumulator_scope, SaveAccumulatorScope);
        SaveAccumulatorScope::ctor(accumulator_scope, this, &raw mut (*this).basm_);
        let _accumulator_scope = rt::guard(accumulator_scope);
        Self::CallBuiltin_1127_Operand_Tagged_Smi(
            this,
            BaselineAssembler::FunctionOperand(&raw mut (*this).basm_),
            Self::CoverageSlotAsSmi(this, 0),
        ); // coverage array slot
    }

    pub unsafe fn VisitAbort(this: *mut Self) {
        Self::CallRuntime_Tagged_Smi(this, Runtime::kAbort, Self::AbortReasonAsSmi(this, 0));
        BaselineAssembler::Trap(&raw mut (*this).basm_);
    }

    pub unsafe fn VisitWide(this: *mut Self) {
        // Consumed by the BytecodeArrayIterator.
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    pub unsafe fn VisitExtraWide(this: *mut Self) {
        // Consumed by the BytecodeArrayIterator.
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    pub unsafe fn VisitIllegal(this: *mut Self) {
        // Not emitted in valid bytecode.
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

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
    pub bytes_: vector_JsType,
}

impl BytecodeOffsetTableBuilder {
    #[inline]
    pub unsafe fn new() -> Self { Self { previous_pc_: 0, bytes_: vector_JsType::new() } }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { vector_JsType::__Cr_dtor_6810b(&raw mut (*this).bytes_); }

    #[inline]
    pub unsafe fn AddPosition(this: *mut Self, pc_offset: usize) {
        let pc_diff = pc_offset.wrapping_sub((*this).previous_pc_);
        VLQEncodeUnsigned_allocator_u8(&raw mut (*this).bytes_, pc_diff as u32);
        (*this).previous_pc_ = pc_offset;
    }

    #[inline]
    pub unsafe fn Reserve(this: *mut Self, size: usize) {
        vector_JsType::__Cr_reserve_usize_4df19(&raw mut (*this).bytes_, size);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BaselineCompiler {
    pub local_isolate_: *mut LocalIsolate,
    pub stats_: *mut RuntimeCallStats,
    pub shared_function_info_: Handle<SharedFunctionInfo>,
    pub interpreter_data_: Handle<HeapObject>,
    pub bytecode_: Handle<BytecodeArray>,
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
        mark: StrongAlias<MarkAsIndirectJumpTargetTag, bool>,
    ) -> *mut Label {
        let label = (*this).labels_.offset(offset as isize);
        if !BitVector::Contains(&raw const (*this).label_tags_, offset.wrapping_mul(2)) {
            BitVector::Add(&raw mut (*this).label_tags_, offset.wrapping_mul(2));
            rt::new_at(label, Label::new());
        }
        if *StrongAlias::<MarkAsIndirectJumpTargetTag, bool>::to_bool_ref(&raw const mark) {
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
